//! As peças que o gerenciador manda agir (doc 07 §3.6): a mídia, o toque, os toasts e as janelas
//! da chamada, e o sinal 57 pelo socket. Cada uma é uma *trait*: a de verdade vem nas próximas
//! linhas da Etapa 6 (a mídia na 6.4, o toque e a janela da recebida na 6.7), e os testes usam os
//! falsos de [`crate::falsos`] (nada toca, nada abre o microfone, nenhuma janela aparece).

use std::collections::BTreeSet;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use conversa_rede::RealtimeClient;
use serde_json::{Map, Value};

use crate::estado::{EtapaVideo, MidiaLocal};

/// O futuro das *traits* do gerenciador (sem `async fn` em *trait object*).
pub type Futuro<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Quem acompanha as etapas de ligar o vídeo (FC-728). Pode ser chamado de outra thread.
pub type AoEtapa = Arc<dyn Fn(EtapaVideo) + Send + Sync>;

/// A mídia não fez o que se pediu (a publicação, a assinatura, a câmera). O texto vai ao registro:
/// sem SDP, credencial do TURN nem token (as regras da Etapa 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FalhaDaMidia(pub String);

impl fmt::Display for FalhaDaMidia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FalhaDaMidia {}

/// A mídia de uma chamada pelo MediaMTX (doc 01 §9.9; ≈ K `core/webrtc` `MidiaChamada.kt`):
/// publica a minha (WHIP) e assina a de cada participante (WHEP). Quem decide **quando** é o
/// gerenciador; a mídia só executa.
///
/// O [`encerrar`](Self::encerrar) é idempotente e aborta o que estiver em andamento: um
/// [`abrir_local`](Self::abrir_local) ou um [`publicar`](Self::publicar) que termine depois dele
/// não deixa nada aberto.
pub trait MidiaChamada: Send + Sync {
    /// Abre o microfone e, se `video`, a câmera. Sem câmera, fica só com o áudio; sem microfone,
    /// [`MidiaLocal::Nenhuma`].
    fn abrir_local(&self, video: bool) -> Futuro<'_, MidiaLocal>;

    /// Publica a mídia local em `call-<chamada>-u-<eu>`.
    fn publicar(&self, chamada_id: i64, eu: i64) -> Futuro<'_, Result<(), FalhaDaMidia>>;

    /// Deixa assinados exatamente estes `participantes`: assina quem falta, solta quem saiu e
    /// refaz quem caiu ou está sem trilha.
    fn sincronizar(
        &self,
        chamada_id: i64,
        participantes: BTreeSet<i64>,
        com_video: bool,
    ) -> Futuro<'_, Result<(), FalhaDaMidia>>;

    /// Refaz a assinatura de um participante (ele republicou: ligou o vídeo).
    fn reassinar(&self, usuario_id: i64) -> Futuro<'_, Result<(), FalhaDaMidia>>;

    /// Solta a assinatura de quem saiu.
    fn desconectar(&self, usuario_id: i64);

    /// Passa a chamada para vídeo: abre a câmera e republica. Com `transmitir` falso, a câmera
    /// fica desligada (só assiste). Devolve se conseguiu a câmera; `ao_etapa` conta o andamento.
    fn ativar_video(&self, transmitir: bool, ao_etapa: AoEtapa) -> Futuro<'_, Result<bool, FalhaDaMidia>>;

    fn microfone(&self, ligado: bool);

    fn camera(&self, ligada: bool);

    /// Liga ou desliga o som dos outros (as trilhas de áudio recebidas; TODO 6.15). O padrão não
    /// faz nada: a `MidiaWebRtc` ainda não cala as trilhas remotas (o mudo da saída é da 6.14, com
    /// a saída escolhida), e a [`MidiaAusente`](crate::MidiaAusente) não tem o que calar.
    fn som(&self, _ligado: bool) {}

    /// O `DELETE` dos recursos WHIP e WHEP (pelo `Location` de cada um). Dispara e não espera: a
    /// resposta não muda nada, e o fim da chamada não pode ficar preso na rede. Vem antes do
    /// [`encerrar`](Self::encerrar), que solta as conexões.
    fn apagar_os_recursos(&self);

    /// Solta as trilhas e as conexões (o `dispose`) e fecha o microfone e a câmera.
    fn encerrar(&self);

    /// Não há mídia neste app (a [`MidiaAusente`](crate::MidiaAusente), até a 6.4): o "Ligar" sai
    /// mesmo sem o microfone, só com a sinalização (TODO 6.6), em vez de avisar que o microfone
    /// não abriu. A mídia de verdade e os falsos de sempre dizem `false`.
    fn ausente(&self) -> bool {
        false
    }
}

/// Os dois toques da chamada (os `.mp3` da 5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Toque {
    /// `toque.mp3`: está tocando aqui (a recebida).
    Recebida,
    /// `chamando.mp3`: liguei e está chamando do outro lado.
    Chamando,
}

/// O toque em loop (o de verdade é o [`ToqueDoComputador`](crate::ToqueDoComputador), 6.7, com o
/// "não perturbe" da 5.10). O gerenciador diz qual
/// toca e quando para; tocar o mesmo de novo não recomeça.
pub trait ToqueChamada: Send + Sync {
    fn tocar(&self, toque: Toque);

    /// Para o que estiver tocando (sem toque, nada muda).
    fn parar(&self);
}

/// O toast da chamada recebida (a 6.7, pelo contorno da IR-19).
pub trait ToastsChamada: Send + Sync {
    /// Fecha os toasts da chamada (sem toast, nada muda).
    fn fechar(&self);
}

/// As janelas da chamada: a da recebida (6.7) e a da chamada (6.13). Elas se abrem seguindo o
/// [`EstadoChamada`](crate::EstadoChamada); o gerenciador só as fecha, no fim.
pub trait JanelasChamada: Send + Sync {
    fn fechar(&self);
}

/// O sinal 57 pelo socket (o `vendo` da tela compartilhada).
pub trait SinaisDaChamada: Send + Sync {
    /// `false` se o socket não está aberto.
    fn enviar_sinal(&self, chamada_id: i64, dados: Map<String, Value>) -> bool;
}

impl SinaisDaChamada for RealtimeClient {
    fn enviar_sinal(&self, chamada_id: i64, dados: Map<String, Value>) -> bool {
        RealtimeClient::enviar_sinal(self, chamada_id, dados)
    }
}

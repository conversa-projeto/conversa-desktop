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

use crate::estado::{EtapaVideo, FonteDeTela, MidiaLocal};
use crate::microfone::AudioDoMicrofone;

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

    /// Publica a mídia local em `call-<chamada>-u-<eu>`. Com a mesma publicação no ar ou a
    /// caminho, não publica de novo (S48; a `MidiaWebRtc` já faz assim).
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

    /// Liga ou desliga o som dos outros (as trilhas de áudio recebidas; TODO 6.14, 6.15, CHA-23).
    /// Vale para as assinaturas de agora e para as que vierem (quem entrar depois, a refeita). O som
    /// recebido toca na mídia, no núcleo, e **nunca depende da janela da chamada** (aberta,
    /// minimizada, escondida atrás da faixa "voltar para a chamada" ou com o app na bandeja): só o
    /// gerenciador o liga ou desliga. A `MidiaWebRtc` cala as trilhas (o `set_enabled` das recebidas);
    /// o padrão não faz nada (a [`MidiaAusente`](crate::MidiaAusente) não tem o que calar).
    fn som(&self, _ligado: bool) {}

    /// O áudio que a minha publicação está mandando (as estatísticas da conexão; registro
    /// `2026-11-28-62`): o gerenciador o lê durante a chamada para o registro e para o aviso do
    /// microfone sem som ([`VigiaDoMicrofone`](crate::VigiaDoMicrofone)). `None`: sem publicação
    /// conectada, ou a mídia não sabe dizer (o padrão).
    fn audio_enviado(&self) -> Futuro<'_, Option<AudioDoMicrofone>> {
        Box::pin(async { None })
    }

    /// Põe a imagem da [`CapturaDeTela`] no lugar da câmera, na mesma publicação (`ligada`), ou
    /// volta a câmera (6.31; o `replaceTrack` do web, doc 01 §9.9). Sem vídeo na publicação, a
    /// mídia publica de novo com a tela. O padrão recusa: a `MidiaWebRtc` ainda não leva a trilha
    /// da captura (falta ligar a `CapturaLiveKit` ao `Motor`), e a
    /// [`MidiaAusente`](crate::MidiaAusente) não publica nada.
    fn tela(&self, _ligada: bool) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async {
            Err(FalhaDaMidia(
                "a tela no lugar da câmera ainda não está nesta mídia".into(),
            ))
        })
    }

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

    /// A mídia prepara a chamada enquanto toca (TODO 6.23, CHA-27; doc 03 §5.10): o gerenciador
    /// então pré-assina, com o som dos outros desligado ([`som`](Self::som)), quem já está; abre só
    /// o microfone, desligado ([`microfone`](Self::microfone)), e publica antes de atender; quem
    /// está na chamada assina também quem ainda toca; e, ao entrar, o som de espera toca até o
    /// [`primeiro_audio_remoto`](Self::primeiro_audio_remoto). Só a mídia que cala as trilhas
    /// recebidas e avisa o primeiro áudio diz `true`: o padrão, a `MidiaAusente` e, por enquanto,
    /// a `MidiaWebRtc` (sem o `som` nem o aviso do áudio) dizem `false`, e nada muda nelas. A mídia
    /// que diz `true` volta o som dos outros a ligado no [`encerrar`](Self::encerrar) (a próxima
    /// chamada não pode nascer muda).
    fn pre_conexao(&self) -> bool {
        false
    }

    /// Já chegou som de alguém (alguma trilha de áudio recebida, de assinatura ou de
    /// pré-assinatura, trouxe pacote: o `audioRemotoChegou` do web).
    fn audio_remoto_chegou(&self) -> bool {
        false
    }

    /// Termina no primeiro áudio que chegar de alguém (o `onunmute` do web); logo, se já chegou.
    /// O padrão nunca termina (o gerenciador desiste em [`ESPERA_CONEXAO`](crate::ESPERA_CONEXAO)).
    fn primeiro_audio_remoto(&self) -> Futuro<'_, ()> {
        Box::pin(std::future::pending())
    }
}

/// Os toques da chamada (os `.mp3` da 5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Toque {
    /// `toque.mp3`: está tocando aqui (a recebida).
    Recebida,
    /// `chamando.mp3`: liguei e está chamando do outro lado.
    Chamando,
    /// `aguardando.mp3` (TODO 6.23, CHA-27): atendi, ou alguém atendeu a minha, e ainda não chegou
    /// som de ninguém (até [`ESPERA_CONEXAO`](crate::ESPERA_CONEXAO)).
    Aguardando,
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

/// A captura da tela ou de uma janela (6.31, CHA-02, CHA-15; o `getDisplayMedia` do web). Quem
/// decide **quando** é o gerenciador, e só depois de a pessoa escolher a fonte: o
/// [`fontes`](Self::fontes) só lista (para a escolha que ela abriu), e nada é capturado antes do
/// [`iniciar`](Self::iniciar). A de verdade é a `CapturaLiveKit` do `conversa-webrtc` (o
/// `desktop_capturer` da libwebrtc, atrás da feature `nativa`); os testes usam a
/// [`CapturaFalsa`](crate::falsos::CapturaFalsa), e o app sem a mídia, a
/// [`CapturaAusente`](crate::CapturaAusente).
///
/// A imagem vai **no lugar da câmera**, na mesma publicação (doc 01 §9.9): quem liga a captura à
/// trilha de vídeo publicada é a mídia.
pub trait CapturaDeTela: Send + Sync {
    /// Os monitores e as janelas que dá para compartilhar agora.
    fn fontes(&self) -> Futuro<'_, Vec<FonteDeTela>>;

    /// Começa a capturar `fonte`, com o som do computador se `com_som` (onde a plataforma deixa).
    fn iniciar(&self, fonte: FonteDeTela, com_som: bool) -> Futuro<'_, Result<(), FalhaDaMidia>>;

    /// Para a captura (idempotente: sem captura, nada muda).
    fn parar(&self);

    /// Captura o som do computador com a tela (CHA-15): sem isso, a escolha nem oferece. O padrão
    /// diz que não (a libwebrtc 0.4.0 não tem o *loopback* do WASAPI).
    fn captura_o_som(&self) -> bool {
        false
    }

    /// Não há captura neste app (a [`CapturaAusente`](crate::CapturaAusente)): o "Compartilhar
    /// tela" fica travado. A de verdade e o falso dizem `false`.
    fn ausente(&self) -> bool {
        false
    }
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

//! A mídia de verdade atrás da [`MidiaChamada`] (TODO 6.4): a [`MidiaWebRtc`] do `conversa-webrtc`.
//! A *trait* fica aqui, com o gerenciador, e o `conversa-webrtc` não conhece o `conversa-chamada`
//! (doc 07 §2): esta ponte só troca os tipos (a [`MidiaAberta`] pela [`MidiaLocal`], a
//! [`EtapaDoVideo`] pela [`EtapaVideo`], a [`FalhaWebRtc`] pela [`FalhaDaMidia`]). A assinatura da
//! *trait* não mudou.
//!
//! A `MidiaWebRtc` com o motor da libwebrtc (o `MotorLiveKit`, feature `nativa` do
//! `conversa-webrtc`) ainda não vai para o `main.rs`: o app segue com a [`MidiaAusente`](crate::MidiaAusente)
//! até o `+crt-static` do executável ser decidido (registro `2026-11-26-31`).

use std::collections::BTreeSet;
use std::sync::Arc;

use conversa_dados::QualidadeDasChamadasRepositorio;
use conversa_webrtc::{
    CapturaDaTela, EtapaDoVideo, FalhaWebRtc, FonteDaCaptura, MidiaAberta, MidiaWebRtc, TipoDaFonte,
};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::estado::{EtapaVideo, FonteDeTela, MidiaLocal, TipoDeFonte};
use crate::microfone::AudioDoMicrofone;
use crate::pecas::{AoEtapa, CapturaDeTela, FalhaDaMidia, Futuro, MidiaChamada};

fn falha(falha: FalhaWebRtc) -> FalhaDaMidia {
    FalhaDaMidia(falha.0)
}

fn midia_local(aberta: MidiaAberta) -> MidiaLocal {
    match aberta {
        MidiaAberta::Nenhuma => MidiaLocal::Nenhuma,
        MidiaAberta::Audio => MidiaLocal::Audio,
        MidiaAberta::AudioVideo => MidiaLocal::AudioVideo,
    }
}

fn etapa(etapa: EtapaDoVideo) -> EtapaVideo {
    match etapa {
        EtapaDoVideo::Camera => EtapaVideo::Camera,
        EtapaDoVideo::Enviando => EtapaVideo::Enviando,
        EtapaDoVideo::Recebendo => EtapaVideo::Recebendo,
    }
}

impl MidiaChamada for MidiaWebRtc {
    fn abrir_local(&self, video: bool) -> Futuro<'_, MidiaLocal> {
        Box::pin(async move { midia_local(MidiaWebRtc::abrir_local(self, video).await) })
    }

    fn publicar(&self, chamada_id: i64, eu: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move { MidiaWebRtc::publicar(self, chamada_id, eu).await.map_err(falha) })
    }

    fn sincronizar(
        &self,
        chamada_id: i64,
        participantes: BTreeSet<i64>,
        com_video: bool,
    ) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            MidiaWebRtc::sincronizar(self, chamada_id, participantes, com_video)
                .await
                .map_err(falha)
        })
    }

    fn reassinar(&self, usuario_id: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move { MidiaWebRtc::reassinar(self, usuario_id).await.map_err(falha) })
    }

    fn desconectar(&self, usuario_id: i64) {
        MidiaWebRtc::desconectar(self, usuario_id);
    }

    fn ativar_video(&self, transmitir: bool, ao_etapa: AoEtapa) -> Futuro<'_, Result<bool, FalhaDaMidia>> {
        let ao_etapa: Arc<dyn Fn(EtapaDoVideo) + Send + Sync> = Arc::new(move |e| ao_etapa(etapa(e)));
        Box::pin(async move {
            MidiaWebRtc::ativar_video(self, transmitir, ao_etapa)
                .await
                .map_err(falha)
        })
    }

    fn microfone(&self, ligado: bool) {
        MidiaWebRtc::microfone(self, ligado);
    }

    fn camera(&self, ligada: bool) {
        MidiaWebRtc::camera(self, ligada);
    }

    // O som dos outros (6.14, 6.15, CHA-23): as trilhas recebidas caladas ou de volta, também as
    // de quem entrar depois; o `encerrar` da `MidiaWebRtc` volta ao ligado.
    fn som(&self, ligado: bool) {
        MidiaWebRtc::som(self, ligado);
    }

    // As estatísticas da publicação (registro `2026-11-28-62`), só com ela conectada.
    fn audio_enviado(&self) -> Futuro<'_, Option<AudioDoMicrofone>> {
        Box::pin(async move {
            MidiaWebRtc::audio_enviado(self).await.map(|a| AudioDoMicrofone {
                com_fonte: a.com_fonte,
                nivel: a.nivel,
                energia_total: a.energia_total,
                pacotes: a.pacotes,
                bytes: a.bytes,
            })
        })
    }

    fn apagar_os_recursos(&self) {
        MidiaWebRtc::apagar_os_recursos(self);
    }

    fn encerrar(&self) {
        MidiaWebRtc::encerrar(self);
    }

    // A pré-conexão enquanto toca (TODO 6.23, CHA-27) fica desligada aqui até a `MidiaWebRtc` calar
    // as trilhas recebidas (o `som`, 6.14/6.15) e avisar o primeiro áudio que chega: sem isso, a
    // voz de quem ligou sairia no alto-falante antes do clique, e o `aguardando.mp3` tocaria os
    // 10 s inteiros. Com as duas, esta linha vira `true`, e a regra do gerenciador não muda.
    fn pre_conexao(&self) -> bool {
        false
    }
}

/// A qualidade das chamadas escolhida (TODO 8.14) seguida pela mídia: a de agora logo, e cada troca
/// da aba Chamadas e dispositivos › Qualidade na hora, também com a chamada em andamento (o
/// [`MidiaWebRtc::aplicar_config`]). A *trait* [`MidiaChamada`] não muda: quem monta a
/// `MidiaWebRtc` (o `main.rs`, quando ela trocar a `MidiaAusente`) chama isto com o repositório do
/// núcleo. A tarefa acaba com o núcleo (o canal fecha) ou abortada pela volta.
pub fn seguir_a_qualidade(
    midia: &MidiaWebRtc,
    qualidade: &QualidadeDasChamadasRepositorio,
    rt: &Handle,
) -> JoinHandle<()> {
    let mut mudancas = qualidade.assinar();
    midia.aplicar_config(*mudancas.borrow_and_update());
    let midia = midia.clone();
    rt.spawn(async move {
        while mudancas.changed().await.is_ok() {
            let nova = *mudancas.borrow_and_update();
            midia.aplicar_config(nova);
        }
    })
}

/// A captura da tela do `conversa-webrtc` (a `CapturaLiveKit`, feature `nativa`) atrás da
/// [`CapturaDeTela`] do gerenciador (TODO 6.31): só troca os tipos, como a ponte da mídia acima.
/// Quem montar a mídia de verdade no `main.rs` monta esta também, com a mesma `CapturaLiveKit` que
/// o `Motor` usa para a trilha da tela.
pub struct CapturaWebRtc(pub Arc<dyn CapturaDaTela>);

fn fonte_da_captura(fonte: FonteDeTela) -> FonteDaCaptura {
    FonteDaCaptura {
        tipo: match fonte.tipo {
            TipoDeFonte::Monitor => TipoDaFonte::Monitor,
            TipoDeFonte::Janela => TipoDaFonte::Janela,
        },
        id: fonte.id,
        titulo: fonte.titulo,
    }
}

fn fonte_de_tela(fonte: FonteDaCaptura) -> FonteDeTela {
    FonteDeTela {
        tipo: match fonte.tipo {
            TipoDaFonte::Monitor => TipoDeFonte::Monitor,
            TipoDaFonte::Janela => TipoDeFonte::Janela,
        },
        id: fonte.id,
        titulo: fonte.titulo,
    }
}

impl CapturaDeTela for CapturaWebRtc {
    fn fontes(&self) -> Futuro<'_, Vec<FonteDeTela>> {
        Box::pin(async move { self.0.fontes().await.into_iter().map(fonte_de_tela).collect() })
    }

    fn iniciar(&self, fonte: FonteDeTela, com_som: bool) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move { self.0.iniciar(fonte_da_captura(fonte), com_som).await.map_err(falha) })
    }

    fn parar(&self) {
        self.0.parar();
    }

    fn captura_o_som(&self) -> bool {
        self.0.captura_o_som()
    }
}

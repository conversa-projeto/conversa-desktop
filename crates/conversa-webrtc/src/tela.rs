//! A captura da tela ou de uma janela (TODO 6.31, CHA-02, CHA-15), atrás de uma *trait*, como o
//! [`Motor`](crate::Motor): a de verdade é a `CapturaLiveKit` (feature `nativa`, o
//! `desktop_capturer` da libwebrtc, `src/tela_nativa.rs`); a *trait* `CapturaDeTela` do
//! gerenciador fica no `conversa-chamada`, que faz a ponte (o `conversa-webrtc` não o conhece:
//! doc 07 §2).
//!
//! Quem decide **quando** capturar é o gerenciador, e só depois de a pessoa escolher a fonte: o
//! [`fontes`](CapturaDaTela::fontes) só lista; nada é capturado antes do
//! [`iniciar`](CapturaDaTela::iniciar). O título das janelas não vai ao registro (pode ter o nome de
//! um arquivo aberto).

use crate::midia::FalhaWebRtc;
use crate::motor::Futuro;

/// Um monitor inteiro ou uma janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoDaFonte {
    Monitor,
    Janela,
}

/// Uma fonte da captura: o `id` é o `CaptureSource::id` da libwebrtc (o mesmo da lista).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FonteDaCaptura {
    pub tipo: TipoDaFonte,
    pub id: u64,
    pub titulo: String,
}

/// A captura da tela (o `getDisplayMedia` do web, sem o seletor do navegador: a escolha é do app).
pub trait CapturaDaTela: Send + Sync {
    /// Os monitores e as janelas visíveis agora.
    fn fontes(&self) -> Futuro<'_, Vec<FonteDaCaptura>>;

    /// Começa a capturar `fonte`. O `com_som` (o áudio do computador) ainda não é capturado: a
    /// libwebrtc 0.4.0 não tem o *loopback* do WASAPI (fica registrado, e a tela vai sem o som).
    fn iniciar(&self, fonte: FonteDaCaptura, com_som: bool) -> Futuro<'_, Result<(), FalhaWebRtc>>;

    /// Para a captura (idempotente).
    fn parar(&self);

    /// Captura também o som do computador (o padrão: não).
    fn captura_o_som(&self) -> bool {
        false
    }
}

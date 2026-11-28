//! A mídia do app até a 6.4 (TODO 6.7): sem a libwebrtc (o ADR 0004 ainda é proposta), o
//! computador não tem microfone nem câmera para a chamada. O [`MidiaAusente`] não abre nada: o
//! "Atender" vai até o `POST /chamada/entrar` só recebendo (a `MidiaLocal::Nenhuma`, como o web sem
//! microfone), e o "Ligar" (6.6) vai até o `PUT /chamada/iniciar` do mesmo jeito: a escolha
//! "vídeo" só vai no `tipo` do pedido e no estado, e a câmera nunca abre ([`ausente`]). Nada é
//! publicado nem assinado; a 6.4 troca esta peça pela de verdade.
//!
//! [`ausente`]: MidiaChamada::ausente

use std::collections::BTreeSet;

use crate::estado::{FonteDeTela, MidiaLocal};
use crate::pecas::{AoEtapa, CapturaDeTela, FalhaDaMidia, Futuro, MidiaChamada};

/// A mídia que não há (até a 6.4).
#[derive(Debug, Clone, Copy, Default)]
pub struct MidiaAusente;

fn sem_midia() -> FalhaDaMidia {
    FalhaDaMidia("sem a mídia da chamada até a 6.4".into())
}

impl MidiaChamada for MidiaAusente {
    fn abrir_local(&self, _video: bool) -> Futuro<'_, MidiaLocal> {
        Box::pin(async { MidiaLocal::Nenhuma })
    }

    fn publicar(&self, _chamada_id: i64, _eu: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async { Err(sem_midia()) })
    }

    fn sincronizar(
        &self,
        _chamada_id: i64,
        _participantes: BTreeSet<i64>,
        _com_video: bool,
    ) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        // O monitor chama a cada 4 s: sem nada para assinar, não é falha.
        Box::pin(async { Ok(()) })
    }

    fn reassinar(&self, _usuario_id: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async { Ok(()) })
    }

    fn desconectar(&self, _usuario_id: i64) {}

    fn ativar_video(&self, _transmitir: bool, _ao_etapa: AoEtapa) -> Futuro<'_, Result<bool, FalhaDaMidia>> {
        Box::pin(async { Ok(false) })
    }

    fn microfone(&self, _ligado: bool) {}

    fn camera(&self, _ligada: bool) {}

    fn apagar_os_recursos(&self) {}

    fn encerrar(&self) {}

    fn ausente(&self) -> bool {
        true
    }
}

/// A captura de tela que não há (até a mídia ligar, TODO 6.31): o "Compartilhar tela" fica
/// travado, nenhuma fonte aparece e nada é capturado.
#[derive(Debug, Clone, Copy, Default)]
pub struct CapturaAusente;

impl CapturaDeTela for CapturaAusente {
    fn fontes(&self) -> Futuro<'_, Vec<FonteDeTela>> {
        Box::pin(async { Vec::new() })
    }

    fn iniciar(&self, _fonte: FonteDeTela, _com_som: bool) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async { Err(FalhaDaMidia("sem a captura de tela até a mídia ligar".into())) })
    }

    fn parar(&self) {}

    fn ausente(&self) -> bool {
        true
    }
}

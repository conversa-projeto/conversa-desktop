//! O toque da chamada no computador (TODO 6.7, FC-706; W `composables/useCallPopup.ts`): o
//! [`ToqueChamada`] do app, sobre uma [`SaidaEmLaco`] da `conversa-midia` (no app, o
//! `LacoDoSistema`; nos testes, o `LacoFalso`: nada toca).
//!
//! - **A recebida** toca o `toque.mp3` em laço até o gerenciador mandar parar (atender, recusar,
//!   acabar, atendida em outro aparelho, a pessoa longe). No "Não perturbe" com a escolha de só
//!   piscar (5.10, `NaoPerturbe::aviso_da_chamada_agora`), não sai som: a janela e o piscar saem
//!   pela tela (o `telas::principal::nao_perturbe::chamada_recebida` do app pergunta o mesmo).
//! - **O "chamando"** (`chamando.mp3`) toca sempre: é a resposta ao meu próprio clique.
//! - **O "aguardando"** (`aguardando.mp3`, TODO 6.23, CHA-27) também: atendi, ou atenderam a
//!   minha, e ainda não chegou som de ninguém (até 10 s).
//! - **A saída** é a dos sons do app (a `saida_dos_sons` das preferências, 5.2); o **mudo** dos sons
//!   (o `sons_mudos`) é só das mensagens: a chamada toca mesmo assim (perder uma chamada é pior que
//!   ouvir; o web não tem mudo nenhum).

use std::sync::Arc;

use conversa_midia::{SaidaEmLaco, SomEmLaco};
use conversa_modelo::nao_perturbe::AvisoDaChamada;
use conversa_sessao::{NaoPerturbe, PreferenciasStore};

use crate::pecas::{Toque, ToqueChamada};

/// O toque da chamada no alto-falante (o de verdade no app; nos testes, com o `LacoFalso`).
pub struct ToqueDoComputador {
    saida: Arc<dyn SaidaEmLaco>,
    preferencias: Option<Arc<PreferenciasStore>>,
    nao_perturbe: Option<NaoPerturbe>,
}

impl ToqueDoComputador {
    /// Pela `saida`, na saída de áudio das `preferencias` (sem elas, a padrão) e calado no
    /// `nao_perturbe` com a escolha de só piscar (sem ele, sempre toca).
    pub fn novo(
        saida: Arc<dyn SaidaEmLaco>,
        preferencias: Option<Arc<PreferenciasStore>>,
        nao_perturbe: Option<NaoPerturbe>,
    ) -> Self {
        Self {
            saida,
            preferencias,
            nao_perturbe,
        }
    }

    fn so_piscar(&self) -> bool {
        self.nao_perturbe
            .as_ref()
            .is_some_and(|modo| modo.aviso_da_chamada_agora() == AvisoDaChamada::SoPiscar)
    }
}

impl ToqueChamada for ToqueDoComputador {
    fn tocar(&self, toque: Toque) {
        let som = match toque {
            Toque::Recebida if self.so_piscar() => {
                tracing::debug!("o toque da recebida não sai: não perturbe, só piscar");
                self.saida.parar();
                return;
            }
            Toque::Recebida => SomEmLaco::Toque,
            Toque::Chamando => SomEmLaco::Chamando,
            // Como o "chamando": é a resposta à chamada que acabou de começar (CHA-27).
            Toque::Aguardando => SomEmLaco::Aguardando,
        };
        let saida = self.preferencias.as_ref().and_then(|p| p.ler().saida_dos_sons);
        self.saida.tocar(som, saida.as_deref());
    }

    fn parar(&self) {
        self.saida.parar();
    }
}

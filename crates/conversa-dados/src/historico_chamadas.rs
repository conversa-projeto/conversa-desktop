//! O histórico de chamadas (TODO 6.16, FC-715, CHA-22; ≈ K `ChamadasRepositorio.historico`):
//! o `GET /chamadas` com o período, já no modelo. Não guarda nada: a tela pede de novo a cada vez
//! que a seção Chamadas aparece (como o web ao abrir) e a cada troca do período. Os filtros
//! "Perdidas" e "Buscar contato" são da tela, sobre o que veio
//! (`conversa_modelo::historico_chamadas`).

use conversa_modelo::chamada::ChamadaHistorico;
use conversa_modelo::historico_chamadas::PeriodoDoHistorico;
use conversa_rede::{ConversaApi, ErroApi};
use time::{OffsetDateTime, UtcOffset};

/// As chamadas finalizadas da sessão de agora.
#[derive(Debug, Clone)]
pub struct HistoricoChamadasRepositorio {
    api: ConversaApi,
}

impl HistoricoChamadasRepositorio {
    /// Sobre a `api` do núcleo (`nucleo.api().clone()`): o token é o da sessão de agora.
    pub fn new(api: ConversaApi) -> Self {
        Self { api }
    }

    /// As chamadas do `periodo` (os dias locais no `fuso`), da mais recente para a mais antiga. O
    /// servidor devolve as 25 últimas sem período, e até 250 com ele; o que ele manda além do fim
    /// local do período (o `ate` dele é o dia em UTC, S65) fica de fora.
    pub async fn ler(
        &self,
        periodo: PeriodoDoHistorico,
        fuso: impl Fn(OffsetDateTime) -> UtcOffset,
    ) -> Result<Vec<ChamadaHistorico>, ErroApi> {
        let (de, ate) = periodo.consulta(&fuso);
        let lista = self.api.historico_chamadas(&de, &ate).await?;
        Ok(lista
            .into_iter()
            .map(|dto| dto.para_modelo())
            .filter(|chamada| periodo.contem(chamada.criado_em, &fuso))
            .collect())
    }
}

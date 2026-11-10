//! As atividades (≈ K `core/data` `AtividadesRepositorio.kt`; doc 01 §12). Na 1.15, só o contador
//! da aba (`GET /atividades/novas`), que a ressincronização e o 61 releem; a lista, concluir e a
//! aba aberta entram com a Etapa 8.

use conversa_rede::ConversaApi;

use crate::Estado;

pub struct AtividadesRepositorio {
    api: ConversaApi,
    novas: Estado<i32>,
}

impl AtividadesRepositorio {
    pub fn new(api: ConversaApi) -> Self {
        Self {
            api,
            novas: Estado::new(0),
        }
    }

    /// O contador da aba: as pendentes.
    pub fn novas(&self) -> &Estado<i32> {
        &self.novas
    }

    /// `false` se a busca falhou (o contador fica como estava).
    pub async fn atualizar_novas(&self) -> bool {
        match self.api.atividades_novas().await {
            Ok(quantidade) => {
                self.novas.definir(quantidade.quantidade.max(0));
                true
            }
            Err(erro) => {
                tracing::info!("o contador das atividades não atualizou: {}", erro.para_registro());
                false
            }
        }
    }

    /// O 61: uma atividade nova ou concluída. Na Etapa 8, também relê a primeira página da lista
    /// quando a aba está aberta ou há lista guardada.
    pub async fn ao_receber_aviso(&self) {
        self.atualizar_novas().await;
    }

    /// Saiu da conta (o banco é limpo à parte).
    pub fn limpar(&self) {
        self.novas.definir(0);
    }
}

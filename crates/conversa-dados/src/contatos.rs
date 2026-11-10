//! Os contatos (≈ K `core/data` `ContatosRepositorio.kt`): a cópia local de `GET /usuario/contatos`.
//! Na 1.15, só o que a ressincronização e o 66 usam; a busca e o perfil entram com a Etapa 2.

use std::sync::Arc;

use conversa_banco::Banco;
use conversa_rede::ConversaApi;

use crate::mapeadores::contato_para_entidade;
use crate::no_banco::no_banco;

#[derive(Clone)]
pub struct ContatosRepositorio {
    api: ConversaApi,
    banco: Arc<Banco>,
}

impl ContatosRepositorio {
    pub fn new(api: ConversaApi, banco: Arc<Banco>) -> Self {
        Self { api, banco }
    }

    /// Relê a lista inteira e troca a cópia local (quem não veio saiu). `false` se falhou.
    pub async fn atualizar(&self) -> bool {
        let lista = match self.api.contatos().await {
            Ok(lista) => lista,
            Err(erro) => {
                tracing::info!("os contatos não atualizaram: {}", erro.para_registro());
                return false;
            }
        };
        let entidades: Vec<_> = lista.into_iter().map(contato_para_entidade).collect();
        no_banco(&self.banco, "contatos", move |banco| {
            banco.substituir_contatos(&entidades)
        })
        .await
        .is_some()
    }
}

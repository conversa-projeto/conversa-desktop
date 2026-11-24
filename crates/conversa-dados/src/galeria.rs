//! A galeria dos anexos (TODO 8.15 e 8.26, FC-809, FC-424, ANX-13; ≈ K `AnexosRepositorio.daConversa`;
//! W `getAnexos`; doc 01 §8.5): uma página do `GET /anexos`, já no modelo. Não guarda nada: a tela
//! pede de novo a cada filtro e a cada vez que a seção Anexos aparece, como o web.
//!
//! O item com o identificador que não casa com `^[0-9a-f]{64}$` fica de fora
//! ([`AnexoItemDto::para_modelo`](conversa_rede::dto::AnexoItemDto::para_modelo), S45). O fim da
//! lista é decidido pelo que o **servidor** mandou (menos de 60), não pelo que sobrou depois do
//! filtro: um item recusado não encerra a paginação antes da hora.

use conversa_modelo::anexos_da_conversa::{AnexoDaConversa, ConsultaDeAnexos, acabou_a_pagina};
use conversa_rede::{ConversaApi, ErroApi};

/// Uma página da galeria.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PaginaDaGaleria {
    /// Os itens válidos, na ordem do servidor (o mais novo primeiro).
    pub itens: Vec<AnexoDaConversa>,
    /// O servidor mandou menos que uma página: não há mais o que pedir.
    pub fim: bool,
    /// O `antes` da próxima página: o `anexo_id` do último que o servidor mandou (o recusado
    /// também conta), ou `0` sem nenhum.
    pub proximo_antes: i64,
}

/// Os anexos das conversas da sessão de agora.
#[derive(Debug, Clone)]
pub struct GaleriaRepositorio {
    api: ConversaApi,
}

impl GaleriaRepositorio {
    /// Sobre a `api` do núcleo (`nucleo.api().clone()`): o token é o da sessão de agora.
    pub fn new(api: ConversaApi) -> Self {
        Self { api }
    }

    /// A página da `consulta`.
    pub async fn ler(&self, consulta: ConsultaDeAnexos) -> Result<PaginaDaGaleria, ErroApi> {
        let lista = self.api.anexos(&consulta).await?;
        let recebidos = lista.len();
        let proximo_antes = lista.last().map_or(0, |dto| dto.anexo_id);
        let itens: Vec<AnexoDaConversa> = lista.into_iter().filter_map(|dto| dto.para_modelo()).collect();
        if itens.len() < recebidos {
            tracing::warn!(
                recusados = recebidos - itens.len(),
                "itens da galeria ficaram de fora (identificador ou tipo inválido)"
            );
        }
        Ok(PaginaDaGaleria {
            itens,
            fim: acabou_a_pagina(recebidos),
            proximo_antes,
        })
    }
}

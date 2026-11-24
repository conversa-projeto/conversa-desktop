//! A administração do sistema nas Configurações (TODO 8.11, 8.12 e 8.17; FC-808, FC-813, FC-812;
//! CFG-07, CFG-08; ≈ K `core/data` `SistemaRepositorio`; W `services/conversaApi.ts`):
//!
//! - **Sistema** (permissão `parametros`): o `GET /parametros` e o `PATCH /parametros` só com o que
//!   mudou (quem decide é o `conversa_modelo::parametros::alteracao`). A chave do Firebase e os
//!   tokens só vão: o corpo do pedido nunca vai ao registro, e o servidor nunca os devolve. Depois de
//!   salvar, os recursos do servidor são lidos de novo (a IA e o transcritor podem ter ligado ou
//!   desligado, como o `recarregarRecursos` do web).
//! - **Os testes da IA e dos embeddings** (8.17): o que está na tela, antes de salvar; o token
//!   digitado só vai no corpo (nunca ao registro), e em branco o servidor usa o salvo.
//! - **Pessoas › Usuários** (permissão `permissoes`): o `GET /permissoes`, o `PUT` e o `DELETE
//!   /permissao/usuario`. Depois de cada mudança, as minhas permissões são lidas de novo (mexi nas
//!   próprias, ou acabou o modo aberto, em que eu tinha todas), como o `auth.carregarPermissoes`.

use conversa_modelo::acessos::{AcessosDoSistema, PermissaoDoSistema, PessoaComAcessos};
use conversa_modelo::parametros::{
    AlteracaoDosParametros, ParametrosDoSistema, ResultadoDoTeste, TesteDaIa, TesteDosEmbeddings, segundos,
};
use conversa_rede::dto::{
    AlterarParametrosRequisicao, ParametrosDto, PermissaoUsuarioDto, PermissoesDto, TestarEmbeddingsRequisicao,
    TestarIaRequisicao,
};
use conversa_rede::{ConversaApi, ErroApi};

use crate::{PermissoesRepositorio, RecursosRepositorio};

/// A administração do sistema. Clonar é barato (os mesmos repositórios).
#[derive(Clone)]
pub struct AdministracaoRepositorio {
    api: ConversaApi,
    permissoes: PermissoesRepositorio,
    recursos: RecursosRepositorio,
}

impl AdministracaoRepositorio {
    /// Com as peças do núcleo (`api()`, `permissoes()` e `recursos()`).
    pub fn new(api: ConversaApi, permissoes: PermissoesRepositorio, recursos: RecursosRepositorio) -> Self {
        Self {
            api,
            permissoes,
            recursos,
        }
    }

    /// `GET /parametros`.
    pub async fn parametros(&self) -> Result<ParametrosDoSistema, ErroApi> {
        let dto = self.api.parametros().await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "os parâmetros do sistema não vieram");
        })?;
        Ok(parametros_do_dto(dto))
    }

    /// `PATCH /parametros` com a `alteracao` (vazia, nada vai e volta o `original`). Volta o que o
    /// servidor gravou; os recursos são lidos de novo numa tarefa à parte.
    pub async fn alterar_parametros(&self, alteracao: AlteracaoDosParametros) -> Result<ParametrosDoSistema, ErroApi> {
        let pedido = pedido_da_alteracao(alteracao);
        let resultado = self.api.alterar_parametros(&pedido).await;
        drop(pedido);
        let dto = resultado.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "os parâmetros do sistema não foram salvos");
        })?;
        tracing::info!("os parâmetros do sistema foram salvos");
        let recursos = self.recursos.clone();
        tokio::spawn(async move {
            recursos.recarregar().await;
        });
        Ok(parametros_do_dto(dto))
    }

    /// "Testar conexão": o servidor pergunta à IA com o `teste` (o `ok: false` é o erro dela).
    pub async fn testar_ia(&self, teste: TesteDaIa) -> Result<ResultadoDoTeste, ErroApi> {
        let corpo = TestarIaRequisicao {
            url: teste.url,
            modelo: teste.modelo,
            token: teste.token,
        };
        let dto = self.api.testar_ia(&corpo).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "o teste da IA não foi feito");
        })?;
        tracing::info!(ok = dto.ok, milissegundos = dto.milissegundos, "o teste da IA voltou");
        Ok(if dto.ok {
            ResultadoDoTeste::IaFuncionando {
                segundos: segundos(dto.milissegundos),
                resposta: dto.resposta,
            }
        } else {
            ResultadoDoTeste::Falhou(dto.erro)
        })
    }

    /// "Testar embeddings": o servidor pede um vetor com o `teste`.
    pub async fn testar_embeddings(&self, teste: TesteDosEmbeddings) -> Result<ResultadoDoTeste, ErroApi> {
        let corpo = TestarEmbeddingsRequisicao {
            url: teste.url,
            url_ia: teste.url_ia,
            modelo: teste.modelo,
            token: teste.token,
        };
        let dto = self.api.testar_embeddings(&corpo).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "o teste dos embeddings não foi feito");
        })?;
        tracing::info!(
            ok = dto.ok,
            milissegundos = dto.milissegundos,
            "o teste dos embeddings voltou"
        );
        Ok(if dto.ok {
            ResultadoDoTeste::EmbeddingsFuncionando {
                segundos: segundos(dto.milissegundos),
                dimensoes: dto.dimensoes,
            }
        } else {
            ResultadoDoTeste::Falhou(dto.erro)
        })
    }

    /// `GET /permissoes`.
    pub async fn acessos(&self) -> Result<AcessosDoSistema, ErroApi> {
        let dto = self.api.permissoes_do_sistema().await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "as permissões do sistema não vieram");
        })?;
        Ok(acessos_do_dto(dto))
    }

    /// Concede (`marcar`) ou retira o `codigo` da pessoa `usuario_id`; deu certo, as minhas
    /// permissões são lidas de novo.
    pub async fn alterar_permissao(&self, usuario_id: i64, codigo: &str, marcar: bool) -> Result<(), ErroApi> {
        let resultado = if marcar {
            let corpo = PermissaoUsuarioDto {
                usuario_id,
                codigo: codigo.to_owned(),
            };
            self.api.conceder_permissao(&corpo).await
        } else {
            self.api.retirar_permissao(usuario_id, codigo).await
        };
        resultado.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), usuario_id, codigo, marcar, "a permissão não mudou");
        })?;
        tracing::info!(usuario_id, codigo, marcar, "a permissão mudou");
        self.permissoes.recarregar().await;
        Ok(())
    }
}

/// O DTO com os textos vazios no lugar do `null`.
fn parametros_do_dto(dto: ParametrosDto) -> ParametrosDoSistema {
    ParametrosDoSistema {
        cadastro_aberto: dto.cadastro_aberto,
        fcm_project_id: dto.fcm_project_id.unwrap_or_default(),
        fcm_client_email: dto.fcm_client_email.unwrap_or_default(),
        fcm_chave_configurada: dto.fcm_private_key_configurada,
        turn_forcar_relay: dto.turn_forcar_relay,
        gravacao_dias: dto.gravacao_dias,
        transcritor_url: dto.transcritor_url.unwrap_or_default(),
        transcritor_idioma: dto.transcritor_idioma.unwrap_or_default(),
        s3_bucket: dto.s3_bucket.unwrap_or_default(),
        ia_url: dto.ia_url.unwrap_or_default(),
        ia_modelo: dto.ia_modelo.unwrap_or_default(),
        ia_token_configurado: dto.ia_token_configurado,
        ia_modelo_embeddings: dto.ia_modelo_embeddings.unwrap_or_default(),
        ia_embeddings_url: dto.ia_embeddings_url.unwrap_or_default(),
        ia_embeddings_token_configurado: dto.ia_embeddings_token_configurado,
    }
}

fn pedido_da_alteracao(a: AlteracaoDosParametros) -> AlterarParametrosRequisicao {
    AlterarParametrosRequisicao {
        fcm_project_id: a.fcm_project_id,
        fcm_client_email: a.fcm_client_email,
        fcm_private_key: a.fcm_private_key,
        turn_forcar_relay: a.turn_forcar_relay,
        transcritor_url: a.transcritor_url,
        transcritor_idioma: a.transcritor_idioma,
        gravacao_dias: a.gravacao_dias,
        ia_url: a.ia_url,
        ia_modelo: a.ia_modelo,
        ia_token: a.ia_token,
        cadastro_aberto: a.cadastro_aberto,
        ia_modelo_embeddings: a.ia_modelo_embeddings,
        ia_embeddings_url: a.ia_embeddings_url,
        ia_embeddings_token: a.ia_embeddings_token,
    }
}

fn acessos_do_dto(dto: PermissoesDto) -> AcessosDoSistema {
    AcessosDoSistema {
        permissoes: dto
            .permissoes
            .into_iter()
            .map(|p| PermissaoDoSistema {
                codigo: p.codigo,
                descricao: p.descricao,
                uso: p.uso,
            })
            .collect(),
        pessoas: dto
            .usuarios
            .into_iter()
            .map(|u| PessoaComAcessos {
                id: u.id,
                nome: u.nome,
                login: u.login,
                permissoes: u.permissoes.into_iter().collect(),
                criado_em: u.criado_em,
                bot: u.bot,
                espaco: u.espaco,
            })
            .collect(),
        modo_aberto: dto.modo_aberto,
    }
}

//! O resumo da conversa pela IA (TODO 7.21, FC-811, CON-14; doc 01 §13.5; K `core/data`
//! `ia/ResumosRepositorio.kt`; W `components/ResumoConversaModal.vue` e
//! `services/resumosSalvos.ts`).
//!
//! - **O servidor resume em segundo plano:** o [`pedir`](ResumosRepositorio::pedir) faz o `POST
//!   /conversa/resumo`, e o [`acompanhar`](ResumosRepositorio::acompanhar) consulta o `GET
//!   /conversa/resumo?id=` a cada pausa (no app, 2 s) enquanto ele estiver `processando`.
//! - **O último de cada conversa fica no banco local**, por conta (a tabela `resumo` da versão 1
//!   do esquema, a do Room, com a chave `usuarioId`, `conversaId`; W `chaveResumo`), com a hora do
//!   pedido: a janela que abre de novo o mostra, e o que estava em andamento volta a ser
//!   acompanhado. O "Sair da conta" apaga o banco inteiro (W2, 2.4), com os resumos.
//! - **A consulta sem rede** deixa o guardado como estava (a próxima tenta de novo, K); **outra
//!   falha** (o 404 do resumo perdido num reinício do servidor) vira o status de erro, guardado com
//!   o texto do servidor, como o web.
//! - **Nada depois do "Sair da conta":** a gravação anota a geração do banco **antes** de olhar a
//!   sessão e grava pelo `no_banco_da_conta` (o mesmo cuidado do rascunho, 7.18).
//! - Os assuntos e as pendências são conteúdo de mensagem: nunca vão ao registro.

use std::sync::Arc;
use std::time::Duration;

use conversa_banco::{Banco, ResumoEntidade};
use conversa_modelo::Relogio;
use conversa_modelo::resumo::{PeriodoResumo, ResumoConversa, ResumoSalvo, StatusResumo};
use conversa_rede::dto::{PedirResumoRequisicao, ResumoDto};
use conversa_rede::{ConversaApi, ErroApi};

use crate::no_banco::{no_banco, no_banco_da_conta};
use crate::sessao::SessaoRepositorio;

/// Os resumos da conta da sessão. Clonar é barato (o mesmo repositório).
#[derive(Clone)]
pub struct ResumosRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    banco: Arc<Banco>,
    sessao: SessaoRepositorio,
    relogio: Arc<dyn Relogio>,
}

impl ResumosRepositorio {
    pub(crate) fn new(
        api: ConversaApi,
        banco: Arc<Banco>,
        sessao: SessaoRepositorio,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            interno: Arc::new(Interno {
                api,
                banco,
                sessao,
                relogio,
            }),
        }
    }

    /// O último resumo da conversa `conversa_id` na conta da sessão (`None`: nenhum, sem sessão, o
    /// banco que falhou ou o JSON que não se lê, que vai ao registro só com o tipo).
    pub async fn ler(&self, conversa_id: i64) -> Option<ResumoSalvo> {
        let usuario_id = self.interno.sessao.atual()?.usuario_id;
        let linha = no_banco(&self.interno.banco, "o resumo", move |b| {
            b.resumo(usuario_id, conversa_id)
        })
        .await
        .flatten()?;
        match serde_json::from_str::<ResumoDto>(&linha.json) {
            Ok(dto) => Some(ResumoSalvo {
                resumo: dto.para_modelo(),
                gerado_em: linha.gerado_em,
            }),
            Err(erro) => {
                tracing::warn!(tipo = ?erro.classify(), "o resumo guardado não foi lido: a janela abre sem ele");
                None
            }
        }
    }

    /// "Resumir" (W `resumir`; K `pedir`): o `POST /conversa/resumo` da conversa no `periodo`. O
    /// que volta fica guardado com a hora de agora (a do pedido) e vai a quem chamou; a recusa do
    /// servidor (a IA desligada, quem não é membro) volta como erro e não muda o guardado.
    pub async fn pedir(&self, conversa_id: i64, periodo: PeriodoResumo) -> Result<ResumoSalvo, ErroApi> {
        let corpo = PedirResumoRequisicao {
            conversa_id,
            periodo: periodo.codigo().to_owned(),
        };
        let gerado_em = self.interno.relogio.agora();
        let resumo = self
            .interno
            .api
            .pedir_resumo(&corpo)
            .await
            .inspect_err(|erro| tracing::info!(conversa_id, "o resumo não foi pedido: {}", erro.para_registro()))?
            .para_modelo();
        let salvo = ResumoSalvo { resumo, gerado_em };
        self.guardar(&salvo).await;
        Ok(salvo)
    }

    /// Uma consulta do resumo em andamento `salvo` (W `consultarResumo`; K `consultar`). O que
    /// volta fica guardado com a hora do pedido. Sem rede, nada muda (o erro volta, e a próxima
    /// consulta tenta de novo); outra falha vira o status de erro, com o texto do servidor, e
    /// também fica guardada (a janela que abre de novo não fica esperando um resumo perdido).
    pub async fn consultar(&self, salvo: &ResumoSalvo) -> Result<ResumoSalvo, ErroApi> {
        match self.interno.api.resumo(&salvo.resumo.id).await {
            Ok(dto) => {
                let novo = ResumoSalvo {
                    resumo: dto.para_modelo(),
                    gerado_em: salvo.gerado_em,
                };
                self.guardar(&novo).await;
                Ok(novo)
            }
            Err(erro) => {
                tracing::info!(
                    conversa_id = salvo.resumo.conversa_id,
                    "o resumo não foi consultado: {}",
                    erro.para_registro()
                );
                if !matches!(erro, ErroApi::SemConexao { .. }) {
                    let falhou = ResumoSalvo {
                        resumo: ResumoConversa {
                            status: StatusResumo::Erro,
                            erro: erro.texto_do_servidor().unwrap_or_default().to_owned(),
                            ..salvo.resumo.clone()
                        },
                        gerado_em: salvo.gerado_em,
                    };
                    self.guardar(&falhou).await;
                }
                Err(erro)
            }
        }
    }

    /// Acompanha o resumo `salvo` enquanto ele estiver `processando`: espera o `intervalo` (no app,
    /// [`INTERVALO_CONSULTA_RESUMO`](conversa_modelo::resumo::INTERVALO_CONSULTA_RESUMO)) e
    /// consulta, de novo e de novo. Cada consulta vai a `publicar`, na ordem; a falha também (sem
    /// rede, continua; outra, encerra). Quem chama larga o acompanhamento abortando a tarefa (a
    /// janela que fecha); o servidor guarda o resumo por 30 min, e a janela que abre de novo volta
    /// a acompanhá-lo.
    pub async fn acompanhar(
        &self,
        salvo: ResumoSalvo,
        intervalo: Duration,
        mut publicar: impl FnMut(Result<ResumoSalvo, ErroApi>) + Send,
    ) {
        let mut atual = salvo;
        while atual.resumo.processando() {
            tokio::time::sleep(intervalo).await;
            match self.consultar(&atual).await {
                Ok(novo) => {
                    atual = novo.clone();
                    publicar(Ok(novo));
                }
                Err(erro) => {
                    let sem_rede = matches!(erro, ErroApi::SemConexao { .. });
                    publicar(Err(erro));
                    if !sem_rede {
                        return;
                    }
                }
            }
        }
    }

    /// Guarda `salvo` como o último resumo da conversa dele, na conta da sessão. Sem sessão (ou
    /// com a conta que saiu no meio), nada.
    async fn guardar(&self, salvo: &ResumoSalvo) {
        // A geração antes da sessão: o fim da sessão tira a sessão antes de apagar o banco.
        let geracao = self.interno.banco.geracao();
        let Some(usuario_id) = self.interno.sessao.atual().map(|s| s.usuario_id) else {
            return;
        };
        let json = match serde_json::to_string(&ResumoDto::do_modelo(&salvo.resumo)) {
            Ok(json) => json,
            Err(erro) => {
                tracing::warn!(tipo = ?erro.classify(), "o resumo não virou JSON: não fica guardado");
                return;
            }
        };
        let entidade = ResumoEntidade {
            usuario_id,
            conversa_id: salvo.resumo.conversa_id,
            json,
            gerado_em: salvo.gerado_em,
        };
        let _ = no_banco_da_conta(&self.interno.banco, geracao, "o resumo", move |b| {
            b.salvar_resumo(&entidade)
        })
        .await;
    }
}

//! O painel "Pastas" da conversa direta (TODO 3.21, FC-223, CON-17; W `components/PainelPastas.vue`
//! e `stores/pastas.ts`; doc 03 CON-17): as pastas da conversa, criar, renomear, a cor,
//! compartilhar com a outra pessoa e excluir. Quem abre e fecha é o [`ligacao`], pelo botão "Pastas
//! de mensagens" do cabeçalho do chat.
//!
//! A lista vem do `PastasRepositorio` do núcleo, que a guarda por conversa e a relê com o WS 67.
//! O clique na linha (ou o Enter) abre a pasta por cima do chat (3.22, [`crate::telas::pasta_aberta`]),
//! e a aberta fica marcada; as marcas nas bolhas ficam no [`crate::telas::chat::marcas`]. Pôr
//! mensagens na pasta (arrastar do chat) é da 7.27; as sugestões da IA, da 3.23.

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{Estado, Eventos, Nucleo, PastasPorConversa};
use conversa_modelo::conversa::TipoConversa;
use conversa_modelo::pasta::{Pasta, nome_para_enviar};
use conversa_rede::ErroApi;
use tokio::sync::{broadcast, watch};

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// Uma pasta como a linha da lista mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastaNaTela {
    pub id: i64,
    pub nome: String,
    /// A cor como veio do servidor; vazia ou fora de `#rrggbb`, a linha usa a cor principal do
    /// tema.
    pub cor: String,
    pub compartilhada: bool,
    /// Fui eu que criei: só eu renomeio, mudo a cor, compartilho e excluo (o "⋯").
    pub minha: bool,
    /// O número da linha: o `mensagens` do servidor (S31: conta também as ocultas).
    pub mensagens: i32,
}

impl PastaNaTela {
    fn de(pasta: &Pasta, eu: Option<i64>) -> Self {
        Self {
            id: pasta.id,
            nome: pasta.nome.clone(),
            cor: pasta.cor.clone(),
            compartilhada: pasta.compartilhada,
            minha: eu.is_some_and(|eu| pasta.e_minha(eu)),
            mensagens: pasta.mensagens.max(0),
        }
    }
}

/// A primeira leitura da lista.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CargaDasPastas {
    #[default]
    Carregando,
    /// A primeira leitura falhou: o texto e o "Tentar de novo".
    Erro(String),
    Pronta,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDasPastas {
    pub carga: CargaDasPastas,
    /// Em ordem (pelo nome, sem maiúsculas nem acentos, e pelo id).
    pub pastas: Vec<PastaNaTela>,
    /// O nome da outra pessoa da direta (o nome da conversa) ou "a outra pessoa", como o web.
    pub outra_pessoa: String,
}

/// O que acontece uma vez: o pedido que o servidor recusou vira o diálogo do web, com o título
/// da ação e o texto do servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDasPastas {
    Erro { titulo: String, mensagem: String },
}

/// A dica da linha: o nome, e na pasta da outra pessoa, de quem ela é.
pub fn dica_da_linha(pasta: &PastaNaTela, outra_pessoa: &str) -> String {
    if pasta.minha {
        pasta.nome.clone()
    } else {
        aylis::tr_with("{0} (compartilhada por {1})", &[&pasta.nome, &outra_pessoa])
    }
}

/// A dica do ícone de pessoas da compartilhada.
pub fn dica_da_compartilhada(pasta: &PastaNaTela, outra_pessoa: &str) -> String {
    if pasta.minha {
        aylis::tr_with("Compartilhada com {0}", &[&outra_pessoa])
    } else {
        aylis::tr_with("Compartilhada por {0}", &[&outra_pessoa])
    }
}

/// O item de compartilhar do menu da pasta.
pub fn texto_do_compartilhar(pasta: &PastaNaTela, outra_pessoa: &str) -> String {
    if pasta.compartilhada {
        aylis::tr("Deixar de compartilhar")
    } else {
        aylis::tr_with("Compartilhar com {0}", &[&outra_pessoa])
    }
}

/// O texto da confirmação da exclusão; a compartilhada sai também da outra pessoa.
pub fn texto_da_exclusao(pasta: &PastaNaTela, outra_pessoa: &str) -> String {
    if pasta.compartilhada {
        aylis::tr_with(
            "A pasta \"{0}\" sai daqui e de {1}. As mensagens continuam na conversa.",
            &[&pasta.nome, &outra_pessoa],
        )
    } else {
        aylis::tr_with(
            "A pasta \"{0}\" sai daqui. As mensagens continuam na conversa.",
            &[&pasta.nome],
        )
    }
}

/// O nome da outra pessoa da direta `conversa_id`: o nome da conversa, ou "a outra pessoa".
fn nome_da_outra_pessoa(nucleo: &Nucleo, conversa_id: i64) -> String {
    nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|c| c.id == conversa_id)
        .and_then(|c| c.descricao)
        .filter(|nome| !nome.trim().is_empty())
        .unwrap_or_else(|| aylis::tr("a outra pessoa"))
}

/// A conversa é uma direta (só nela há pastas).
pub fn e_direta(nucleo: &Nucleo, conversa_id: i64) -> bool {
    nucleo
        .conversas()
        .atuais()
        .iter()
        .any(|c| c.id == conversa_id && c.tipo == TipoConversa::Direta)
}

pub struct PastasViewModel {
    nucleo: Nucleo,
    conversa_id: i64,
    carga: Arc<Estado<CargaDasPastas>>,
    estado: Arc<Estado<EstadoDasPastas>>,
    eventos: Arc<Eventos<EventoDasPastas>>,
    tarefas: Vec<tokio::task::AbortHandle>,
}

impl PastasViewModel {
    /// O painel da direta `conversa_id`: as pastas começam a chegar.
    pub fn new(nucleo: Nucleo, conversa_id: i64) -> Self {
        let outra_pessoa = nome_da_outra_pessoa(&nucleo, conversa_id);
        let carga = Arc::new(Estado::new(CargaDasPastas::Carregando));
        let estado = Arc::new(Estado::new(EstadoDasPastas {
            outra_pessoa: outra_pessoa.clone(),
            ..EstadoDasPastas::default()
        }));
        let mut vm = Self {
            nucleo,
            conversa_id,
            carga,
            estado,
            eventos: Arc::new(Eventos::new()),
            tarefas: Vec::new(),
        };
        let juntar = vm.nucleo.rt().spawn(juntar(
            conversa_id,
            outra_pessoa,
            vm.nucleo.pastas().map(|p| p.pastas().assinar()),
            vm.nucleo.usuario(),
            vm.carga.assinar(),
            Arc::clone(&vm.estado),
        ));
        vm.tarefas.push(juntar.abort_handle());
        vm.carregar();
        vm
    }

    pub fn conversa_id(&self) -> i64 {
        self.conversa_id
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDasPastas> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDasPastas> {
        self.eventos.assinar()
    }

    /// A pasta `id` como está agora na lista.
    pub fn pasta(&self, id: i64) -> Option<PastaNaTela> {
        self.estado.atual().pastas.into_iter().find(|p| p.id == id)
    }

    /// Lê a lista (ao abrir, e o "Tentar de novo"). Só a primeira falha aparece; depois, a lista de
    /// antes fica, e o erro vai só ao registro.
    pub fn carregar(&self) {
        let nucleo = self.nucleo.clone();
        let carga = Arc::clone(&self.carga);
        let id = self.conversa_id;
        carga.alterar(|c| {
            if matches!(c, CargaDasPastas::Erro(_)) {
                *c = CargaDasPastas::Carregando;
            }
        });
        self.nucleo.rt().spawn(async move {
            let Some(pastas) = nucleo.pastas() else {
                carga.definir(CargaDasPastas::Pronta);
                return;
            };
            match pastas.carregar(id).await {
                Ok(_) => {
                    carga.definir(CargaDasPastas::Pronta);
                }
                Err(erro) => {
                    let texto = mensagens::erro_api(&erro, &nome_do_servidor(&nucleo));
                    carga.alterar(|c| {
                        if !matches!(c, CargaDasPastas::Pronta) {
                            *c = CargaDasPastas::Erro(texto);
                        }
                    });
                }
            }
        });
    }

    /// O "+" confirmado: cria a pasta, sem cor e só minha. O nome vazio não cria (web).
    pub fn criar(&self, nome: &str) {
        let Some(nome) = nome_para_enviar(nome) else {
            return;
        };
        let id = self.conversa_id;
        self.pedir(aylis::tr("Não foi possível criar a pasta"), move |nucleo| async move {
            let Some(pastas) = nucleo.pastas() else {
                return Ok(());
            };
            pastas.criar(id, &nome).await.map(drop)
        });
    }

    /// O "Renomear" confirmado: o nome vazio, ou o mesmo, não muda nada (web).
    pub fn renomear(&self, pasta_id: i64, nome: &str) {
        let (Some(pasta), Some(nome)) = (self.pasta_do_nucleo(pasta_id), nome_para_enviar(nome)) else {
            return;
        };
        if nome == pasta.nome {
            return;
        }
        self.pedir(
            aylis::tr("Não foi possível renomear a pasta"),
            move |nucleo| async move {
                let Some(pastas) = nucleo.pastas() else {
                    return Ok(());
                };
                pastas.renomear(&pasta, &nome).await.map(drop)
            },
        );
    }

    /// Uma das cores do menu (`""` é a cor do tema).
    pub fn mudar_a_cor(&self, pasta_id: i64, cor: &'static str) {
        let Some(pasta) = self.pasta_do_nucleo(pasta_id) else {
            return;
        };
        self.pedir(aylis::tr("Não foi possível mudar a cor"), move |nucleo| async move {
            let Some(pastas) = nucleo.pastas() else {
                return Ok(());
            };
            pastas.mudar_a_cor(&pasta, cor).await.map(drop)
        });
    }

    /// "Compartilhar com <nome>" ou "Deixar de compartilhar".
    pub fn alternar_compartilhada(&self, pasta_id: i64) {
        let Some(pasta) = self.pasta_do_nucleo(pasta_id) else {
            return;
        };
        let compartilhar = !pasta.compartilhada;
        self.pedir(aylis::tr("Não foi possível mudar a pasta"), move |nucleo| async move {
            let Some(pastas) = nucleo.pastas() else {
                return Ok(());
            };
            pastas.compartilhar(&pasta, compartilhar).await.map(drop)
        });
    }

    /// O "Excluir" da confirmação.
    pub fn excluir(&self, pasta_id: i64) {
        let Some(pasta) = self.pasta_do_nucleo(pasta_id) else {
            return;
        };
        self.pedir(
            aylis::tr("Não foi possível excluir a pasta"),
            move |nucleo| async move {
                let Some(pastas) = nucleo.pastas() else {
                    return Ok(());
                };
                pastas.excluir(&pasta).await
            },
        );
    }

    /// A pasta como o núcleo a guarda (o pedido leva a conversa e o dono dela).
    fn pasta_do_nucleo(&self, pasta_id: i64) -> Option<Pasta> {
        self.nucleo
            .pastas()?
            .da_conversa(self.conversa_id)?
            .into_iter()
            .find(|p| p.id == pasta_id)
    }

    /// Faz o pedido no `tokio`; a recusa vira o [`EventoDasPastas::Erro`] com o `titulo`.
    fn pedir<F, Fut>(&self, titulo: String, pedido: F)
    where
        F: FnOnce(Nucleo) -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), ErroApi>> + Send + 'static,
    {
        let nucleo = self.nucleo.clone();
        let eventos = Arc::clone(&self.eventos);
        self.nucleo.rt().spawn(async move {
            if let Err(erro) = pedido(nucleo.clone()).await {
                let mensagem = mensagens::erro_api(&erro, &nome_do_servidor(&nucleo));
                eventos.enviar(EventoDasPastas::Erro { titulo, mensagem });
            }
        });
    }
}

impl Drop for PastasViewModel {
    fn drop(&mut self) {
        for tarefa in &self.tarefas {
            tarefa.abort();
        }
    }
}

/// Junta a lista do núcleo, quem sou eu e a primeira leitura, e publica o estado a cada mudança.
async fn juntar(
    conversa_id: i64,
    outra_pessoa: String,
    mut pastas: Option<watch::Receiver<PastasPorConversa>>,
    mut usuario: watch::Receiver<Option<i64>>,
    mut carga: watch::Receiver<CargaDasPastas>,
    estado: Arc<Estado<EstadoDasPastas>>,
) {
    loop {
        let eu = *usuario.borrow_and_update();
        let lista: Vec<PastaNaTela> = pastas
            .as_mut()
            .and_then(|p| {
                p.borrow_and_update()
                    .get(&conversa_id)
                    .map(|lista| lista.iter().map(|pasta| PastaNaTela::de(pasta, eu)).collect())
            })
            .unwrap_or_default();
        estado.definir(EstadoDasPastas {
            carga: carga.borrow_and_update().clone(),
            pastas: lista,
            outra_pessoa: outra_pessoa.clone(),
        });
        let mudou = tokio::select! {
            r = usuario.changed() => r,
            r = carga.changed() => r,
            r = crate::telas::mudanca_de(&mut pastas) => r,
        };
        if mudou.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta(minha: bool, compartilhada: bool) -> PastaNaTela {
        PastaNaTela {
            id: 1,
            nome: "Contratos".into(),
            cor: String::new(),
            compartilhada,
            minha,
            mensagens: 2,
        }
    }

    #[test]
    fn os_textos_do_web_para_a_minha_e_para_a_da_outra_pessoa() {
        let minha = pasta(true, false);
        let da_outra = pasta(false, true);
        assert_eq!(dica_da_linha(&minha, "Bruno"), "Contratos");
        assert_eq!(dica_da_linha(&da_outra, "Bruno"), "Contratos (compartilhada por Bruno)");
        assert_eq!(
            dica_da_compartilhada(&pasta(true, true), "Bruno"),
            "Compartilhada com Bruno"
        );
        assert_eq!(dica_da_compartilhada(&da_outra, "Bruno"), "Compartilhada por Bruno");
        assert_eq!(texto_do_compartilhar(&minha, "Bruno"), "Compartilhar com Bruno");
        assert_eq!(
            texto_do_compartilhar(&pasta(true, true), "Bruno"),
            "Deixar de compartilhar"
        );
        assert_eq!(
            texto_da_exclusao(&minha, "Bruno"),
            "A pasta \"Contratos\" sai daqui. As mensagens continuam na conversa."
        );
        assert_eq!(
            texto_da_exclusao(&pasta(true, true), "Bruno"),
            "A pasta \"Contratos\" sai daqui e de Bruno. As mensagens continuam na conversa."
        );
    }
}

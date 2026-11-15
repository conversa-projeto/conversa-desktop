//! O painel "Pastas" da conversa direta (TODO 3.21, FC-223, CON-17; W `components/PainelPastas.vue`
//! e `stores/pastas.ts`; doc 03 CON-17): as pastas da conversa, criar, renomear, a cor,
//! compartilhar com a outra pessoa e excluir. Quem abre e fecha é o [`ligacao`], pelo botão "Pastas
//! de mensagens" do cabeçalho do chat.
//!
//! A lista vem do `PastasRepositorio` do núcleo, que a guarda por conversa e a relê com o WS 67.
//! O clique na linha (ou o Enter) abre a pasta por cima do chat (3.22, [`crate::telas::pasta_aberta`]),
//! e a aberta fica marcada; as marcas nas bolhas ficam no [`crate::telas::chat::marcas`]. Pôr
//! mensagens na pasta (arrastar do chat) é da 7.27.
//!
//! **As sugestões da IA** (3.23, FC-225, CON-18; W `PainelPastas.vue`, a seção "Sugestões da IA"):
//! no pé do painel, só com a IA do servidor ligada (o `GET /recursos`, 4.12) e com alguma pasta.
//! "Sugerir pastas" pede a análise (o `PastasRepositorio::sugerir` consulta a cada 2 s até ficar
//! pronta), e cada sugestão de pasta que ainda existe vira uma linha: o ✓ põe a mensagem na pasta,
//! o ✕ ignora (guardado no banco local da conta, para a próxima análise não a trazer), e o
//! "Aceitar todas" põe todas, uma chamada por pasta. Nada entra na pasta sem a pessoa aceitar. A
//! análise é do painel: fechá-lo (ou ir a outra conversa) a larga, como a troca de conversa do
//! web; o servidor a guarda por 30 min, e o pedido igual volta a mesma.

pub mod ligacao;

use std::sync::{Arc, Mutex, PoisonError};

use conversa_dados::{Estado, Eventos, Nucleo, PastasPorConversa};
use conversa_modelo::conversa::TipoConversa;
use conversa_modelo::pasta::{
    INTERVALO_CONSULTA_SUGESTOES, Pasta, StatusSugestoes, SugestaoPasta, SugestoesPastas, nome_para_enviar,
};
use conversa_modelo::sistema::Recursos;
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
    pub sugestoes: SugestoesDasPastas,
}

/// A última análise pedida (W `analise` e `sugestoes`; K `SugestoesUi`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnaliseDasSugestoes {
    pub status: StatusSugestoes,
    /// Quantas mensagens a IA olhou.
    pub analisadas: i32,
    /// O texto do erro: o da IA, ou o do pedido que falhou.
    pub erro: String,
    /// As que a pessoa ainda não aceitou nem ignorou, na ordem da análise (também as de pastas que
    /// sumiram: a tela mostra só as [`SugestoesDasPastas::pendentes`]).
    pub sugestoes: Vec<SugestaoPasta>,
}

impl AnaliseDasSugestoes {
    /// O "Sugerir pastas" que acabou de sair.
    fn comecando() -> Self {
        Self {
            status: StatusSugestoes::Processando,
            analisadas: 0,
            erro: String::new(),
            sugestoes: Vec::new(),
        }
    }
}

/// Uma sugestão como a linha mostra: quem escreveu, a prévia e a pasta como ela está agora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SugestaoNaTela {
    pub mensagem_id: i64,
    pub pasta_id: i64,
    pub autor: String,
    pub texto: String,
    /// O nome da pasta.
    pub pasta: String,
    /// A cor da pasta como veio do servidor (vazia ou fora de `#rrggbb`, a do tema).
    pub cor: String,
}

/// As sugestões da IA no pé do painel.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SugestoesDasPastas {
    /// A IA do servidor ligada (4.12): sem ela, a seção não aparece.
    pub ia_ligada: bool,
    /// `None`: nada pedido ainda.
    pub analise: Option<AnaliseDasSugestoes>,
    /// As da análise cuja pasta ainda existe, na ordem dela (W `sugestoesPendentes`).
    pub pendentes: Vec<SugestaoNaTela>,
    /// Pondo na pasta: o ✓ e o "Aceitar todas" esperam.
    pub aceitando: bool,
}

impl SugestoesDasPastas {
    /// A análise ainda roda: o botão vira "Analisando..." e espera.
    pub fn analisando(&self) -> bool {
        self.analise
            .as_ref()
            .is_some_and(|a| a.status == StatusSugestoes::Processando)
    }
}

/// A seção das sugestões aparece com a IA ligada e com alguma pasta (W `recursos.ia &&
/// pastas.lista.length`), com a lista já lida.
pub fn mostrar_as_sugestoes(estado: &EstadoDasPastas) -> bool {
    estado.sugestoes.ia_ligada && estado.carga == CargaDasPastas::Pronta && !estado.pastas.is_empty()
}

/// O texto do botão: "Analisando..." enquanto a análise roda.
pub fn texto_do_sugerir(sugestoes: &SugestoesDasPastas) -> String {
    if sugestoes.analisando() {
        aylis::tr("Analisando...")
    } else {
        aylis::tr("Sugerir pastas")
    }
}

/// O texto embaixo do botão e se ele é de erro (W): analisando; o erro; pronta e sem pendentes,
/// se a IA olhou alguma mensagem ou se não havia o que olhar. `None`: nada (ainda não pediu, ou há
/// sugestões na lista).
pub fn texto_das_sugestoes(sugestoes: &SugestoesDasPastas) -> Option<(String, bool)> {
    let analise = sugestoes.analise.as_ref()?;
    match analise.status {
        StatusSugestoes::Processando => Some((
            aylis::tr("Analisando as mensagens que ainda não estão em pasta..."),
            false,
        )),
        StatusSugestoes::Erro => Some((analise.erro.clone(), true)),
        StatusSugestoes::Concluido if sugestoes.pendentes.is_empty() => Some((
            if analise.analisadas > 0 {
                aylis::tr("Nenhuma sugestão pendente.")
            } else {
                aylis::tr("As mensagens recentes já estão em pastas.")
            },
            false,
        )),
        StatusSugestoes::Concluido => None,
    }
}

/// O "Aceitar todas (N)": só com mais de uma pendente.
pub fn texto_do_aceitar_todas(pendentes: usize) -> Option<String> {
    (pendentes > 1).then(|| aylis::tr_with("Aceitar todas ({0})", &[&pendentes]))
}

/// Quantos caracteres da prévia a linha da sugestão mostra (umas três linhas na largura do
/// painel, o `line-clamp-3` do web); a dica tem o texto inteiro.
pub const LIMITE_DA_PREVIA_DA_SUGESTAO: usize = 100;

/// A prévia da sugestão numa linha só (as quebras e os espaços repetidos viram um espaço), cortada
/// no último espaço antes do [`LIMITE_DA_PREVIA_DA_SUGESTAO`] e sem a pontuação do fim, com
/// reticências (sem espaço onde cortar, no limite).
pub fn previa_da_sugestao(texto: &str) -> String {
    let corrido = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if corrido.chars().count() <= LIMITE_DA_PREVIA_DA_SUGESTAO {
        return corrido;
    }
    let ate: String = corrido.chars().take(LIMITE_DA_PREVIA_DA_SUGESTAO).collect();
    let cortado = match ate.rfind(' ') {
        Some(espaco) if espaco > 0 => &ate[..espaco],
        _ => ate.as_str(),
    };
    let sem_pontuacao = cortado.trim_end_matches(|c: char| c.is_whitespace() || ",;:.".contains(c));
    format!(
        "{}…",
        if sem_pontuacao.is_empty() {
            cortado
        } else {
            sem_pontuacao
        }
    )
}

/// A dica do ✓ da sugestão.
pub fn dica_do_aceitar(sugestao: &SugestaoNaTela) -> String {
    aylis::tr_with("Pôr em {0}", &[&sugestao.pasta])
}

/// As pendentes de `analise`: as de pasta que está em `pastas`, com o nome e a cor dela.
fn pendentes(analise: Option<&AnaliseDasSugestoes>, pastas: &[PastaNaTela]) -> Vec<SugestaoNaTela> {
    let Some(analise) = analise else {
        return Vec::new();
    };
    analise
        .sugestoes
        .iter()
        .filter_map(|s| {
            let pasta = pastas.iter().find(|p| p.id == s.pasta_id)?;
            Some(SugestaoNaTela {
                mensagem_id: s.mensagem_id,
                pasta_id: s.pasta_id,
                autor: s.autor.clone(),
                texto: s.texto.clone(),
                pasta: pasta.nome.clone(),
                cor: pasta.cor.clone(),
            })
        })
        .collect()
}

/// Tira da análise as sugestões das `mensagens` (aceitas ou ignoradas).
fn tirar_sugestoes(analise: &Estado<Option<AnaliseDasSugestoes>>, mensagens: &[i64]) {
    analise.alterar(|atual| {
        if let Some(atual) = atual {
            atual.sugestoes.retain(|s| !mensagens.contains(&s.mensagem_id));
        }
    });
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
    /// A última análise das sugestões da IA (3.23).
    analise: Arc<Estado<Option<AnaliseDasSugestoes>>>,
    /// Pondo sugestões na pasta.
    aceitando: Arc<Estado<bool>>,
    /// A análise que roda: o "Sugerir pastas" de novo e o fim do painel a largam.
    consulta: Mutex<Option<tokio::task::AbortHandle>>,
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
            analise: Arc::new(Estado::new(None)),
            aceitando: Arc::new(Estado::new(false)),
            consulta: Mutex::new(None),
        };
        let juntar = vm.nucleo.rt().spawn(juntar(
            Fontes {
                conversa_id,
                outra_pessoa,
                pastas: vm.nucleo.pastas().map(|p| p.pastas().assinar()),
                usuario: vm.nucleo.usuario(),
                carga: vm.carga.assinar(),
                recursos: vm.nucleo.recursos().recursos().assinar(),
                analise: vm.analise.assinar(),
                aceitando: vm.aceitando.assinar(),
            },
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

    // --- Sugestões da IA (3.23) ---

    /// "Sugerir pastas" (W `sugerirPastas`): larga a análise de antes e pede outra, com as
    /// ignoradas da pessoa; a resposta e cada consulta (a cada 2 s, até ficar pronta) mudam o
    /// estado. A falha vira o texto de erro da seção, com o texto do servidor. Enquanto a análise
    /// roda, o botão espera.
    pub fn sugerir(&self) {
        if self.estado.atual().sugestoes.analisando() {
            return;
        }
        let Some(eu) = *self.nucleo.usuario().borrow() else {
            return;
        };
        self.largar_a_analise();
        self.analise.definir(Some(AnaliseDasSugestoes::comecando()));
        let nucleo = self.nucleo.clone();
        let analise = Arc::clone(&self.analise);
        let conversa_id = self.conversa_id;
        let tarefa = self.nucleo.rt().spawn(async move {
            let Some(pastas) = nucleo.pastas() else {
                analise.definir(None);
                return;
            };
            let servidor = nome_do_servidor(&nucleo);
            let publicar = |resposta: Result<SugestoesPastas, ErroApi>| match resposta {
                Ok(nova) => {
                    analise.definir(Some(AnaliseDasSugestoes {
                        status: nova.status,
                        analisadas: nova.analisadas,
                        erro: nova.erro,
                        sugestoes: nova.sugestoes,
                    }));
                }
                // Ex.: o servidor reiniciou e a análise em andamento se perdeu (W).
                Err(erro) => {
                    let texto = mensagens::erro_api(&erro, &servidor);
                    analise.alterar(move |atual| {
                        let antes = atual.take().unwrap_or_else(AnaliseDasSugestoes::comecando);
                        *atual = Some(AnaliseDasSugestoes {
                            status: StatusSugestoes::Erro,
                            erro: texto,
                            ..antes
                        });
                    });
                }
            };
            pastas
                .sugerir(eu, conversa_id, INTERVALO_CONSULTA_SUGESTOES, publicar)
                .await;
        });
        *self.consulta.lock().unwrap_or_else(PoisonError::into_inner) = Some(tarefa.abort_handle());
    }

    /// O ✓ (W `aceitarSugestao`): põe a mensagem na pasta sugerida e tira a sugestão; a recusa vira
    /// o aviso "Não foi possível pôr na pasta", e a sugestão fica.
    pub fn aceitar(&self, mensagem_id: i64) {
        let estado = self.estado.atual();
        let Some(sugestao) = estado.sugestoes.pendentes.iter().find(|s| s.mensagem_id == mensagem_id) else {
            return;
        };
        self.aceitar_por_pasta(vec![(sugestao.pasta_id, vec![mensagem_id])]);
    }

    /// "Aceitar todas" (W `aceitarTodasSugestoes`): as pendentes, uma chamada por pasta, na ordem
    /// em que aparecem; na recusa, o aviso, e a que falhou e as seguintes ficam na lista.
    pub fn aceitar_todas(&self) {
        let mut por_pasta: Vec<(i64, Vec<i64>)> = Vec::new();
        for sugestao in self.estado.atual().sugestoes.pendentes {
            match por_pasta.iter_mut().find(|(pasta, _)| *pasta == sugestao.pasta_id) {
                Some((_, mensagens)) => mensagens.push(sugestao.mensagem_id),
                None => por_pasta.push((sugestao.pasta_id, vec![sugestao.mensagem_id])),
            }
        }
        self.aceitar_por_pasta(por_pasta);
    }

    /// O ✕ (W `ignorarSugestao`): a sugestão some da lista na hora e fica guardada no banco local
    /// da conta, para a próxima análise não a trazer de volta.
    pub fn ignorar(&self, mensagem_id: i64) {
        tirar_sugestoes(&self.analise, &[mensagem_id]);
        let Some(eu) = *self.nucleo.usuario().borrow() else {
            return;
        };
        let nucleo = self.nucleo.clone();
        let conversa_id = self.conversa_id;
        self.nucleo.rt().spawn(async move {
            if let Some(pastas) = nucleo.pastas() {
                pastas.ignorar_sugestoes(eu, conversa_id, &[mensagem_id]).await;
            }
        });
    }

    /// Põe cada grupo (a pasta e as mensagens) na pasta, um de cada vez; o ✓ e o "Aceitar todas"
    /// esperam até o fim.
    fn aceitar_por_pasta(&self, grupos: Vec<(i64, Vec<i64>)>) {
        if grupos.is_empty() || self.aceitando.atual() {
            return;
        }
        let grupos: Vec<(Pasta, Vec<i64>)> = grupos
            .into_iter()
            .filter_map(|(pasta_id, mensagens)| Some((self.pasta_do_nucleo(pasta_id)?, mensagens)))
            .collect();
        let titulo = aylis::tr("Não foi possível pôr na pasta");
        let nucleo = self.nucleo.clone();
        let (analise, aceitando, eventos) = (
            Arc::clone(&self.analise),
            Arc::clone(&self.aceitando),
            Arc::clone(&self.eventos),
        );
        aceitando.definir(true);
        self.nucleo.rt().spawn(async move {
            if let Some(pastas) = nucleo.pastas() {
                for (pasta, mensagens) in grupos {
                    if let Err(erro) = pastas.por(&pasta, &mensagens).await {
                        let mensagem = mensagens::erro_api(&erro, &nome_do_servidor(&nucleo));
                        eventos.enviar(EventoDasPastas::Erro { titulo, mensagem });
                        break;
                    }
                    tirar_sugestoes(&analise, &mensagens);
                }
            }
            aceitando.definir(false);
        });
    }

    fn largar_a_analise(&self) {
        if let Some(consulta) = self.consulta.lock().unwrap_or_else(PoisonError::into_inner).take() {
            consulta.abort();
        }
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
        self.largar_a_analise();
    }
}

/// O que o [`juntar`] acompanha.
struct Fontes {
    conversa_id: i64,
    outra_pessoa: String,
    pastas: Option<watch::Receiver<PastasPorConversa>>,
    usuario: watch::Receiver<Option<i64>>,
    carga: watch::Receiver<CargaDasPastas>,
    /// O que o servidor tem (4.12): a IA ligada mostra as sugestões.
    recursos: watch::Receiver<Option<Recursos>>,
    analise: watch::Receiver<Option<AnaliseDasSugestoes>>,
    aceitando: watch::Receiver<bool>,
}

/// Junta a lista do núcleo, quem sou eu, a primeira leitura, a IA do servidor e as sugestões, e
/// publica o estado a cada mudança.
async fn juntar(fontes: Fontes, estado: Arc<Estado<EstadoDasPastas>>) {
    let Fontes {
        conversa_id,
        outra_pessoa,
        mut pastas,
        mut usuario,
        mut carga,
        mut recursos,
        mut analise,
        mut aceitando,
    } = fontes;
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
        let analise_atual = analise.borrow_and_update().clone();
        let sugestoes = SugestoesDasPastas {
            ia_ligada: recursos.borrow_and_update().is_some_and(|r| r.ia),
            pendentes: pendentes(analise_atual.as_ref(), &lista),
            analise: analise_atual,
            aceitando: *aceitando.borrow_and_update(),
        };
        estado.definir(EstadoDasPastas {
            carga: carga.borrow_and_update().clone(),
            pastas: lista,
            outra_pessoa: outra_pessoa.clone(),
            sugestoes,
        });
        let mudou = tokio::select! {
            r = usuario.changed() => r,
            r = carga.changed() => r,
            r = crate::telas::mudanca_de(&mut pastas) => r,
            r = recursos.changed() => r,
            r = analise.changed() => r,
            r = aceitando.changed() => r,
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

    fn analise(status: StatusSugestoes, analisadas: i32, sugestoes: &[(i64, i64)]) -> AnaliseDasSugestoes {
        AnaliseDasSugestoes {
            status,
            analisadas,
            erro: "A IA não respondeu.".into(),
            sugestoes: sugestoes
                .iter()
                .map(|&(mensagem_id, pasta_id)| SugestaoPasta {
                    mensagem_id,
                    pasta_id,
                    autor: "Bruno".into(),
                    texto: format!("mensagem {mensagem_id}"),
                })
                .collect(),
        }
    }

    #[test]
    fn as_sugestoes_pendentes_sao_as_de_pasta_que_existe_com_o_nome_e_a_cor_de_agora() {
        let mut contratos = pasta(true, false);
        // A vermelha do web (uma cor de pasta é dado do servidor).
        contratos.cor = conversa_modelo::pasta::CORES_PASTA[1].into();
        let a = analise(StatusSugestoes::Concluido, 9, &[(101, 1), (102, 9), (103, 1)]);
        let lista = pendentes(Some(&a), &[contratos]);
        let ids: Vec<i64> = lista.iter().map(|s| s.mensagem_id).collect();
        assert_eq!(ids, [101, 103], "a da pasta que sumiu fica de fora");
        assert_eq!(lista[0].pasta, "Contratos");
        assert_eq!(lista[0].cor, conversa_modelo::pasta::CORES_PASTA[1]);
        assert_eq!(lista[1].texto, "mensagem 103");
        assert!(pendentes(None, &[pasta(true, false)]).is_empty());
        assert_eq!(dica_do_aceitar(&lista[0]), "Pôr em Contratos");
    }

    #[test]
    fn a_previa_da_sugestao_fica_numa_linha_e_corta_no_espaco_com_reticencias() {
        assert_eq!(previa_da_sugestao("  o contrato\n\nnovo  "), "o contrato novo");
        let cem = "a".repeat(LIMITE_DA_PREVIA_DA_SUGESTAO);
        assert_eq!(previa_da_sugestao(&cem), cem, "no limite, inteira");
        let longa = format!("{} fim", "palavra ".repeat(20));
        let previa = previa_da_sugestao(&longa);
        assert!(previa.ends_with("palavra…"), "{previa}");
        assert!(previa.chars().count() <= LIMITE_DA_PREVIA_DA_SUGESTAO + 1);
        let com_virgulas = format!("{}fim", "ab, ".repeat(30));
        assert!(
            previa_da_sugestao(&com_virgulas).ends_with(" ab…"),
            "sem a vírgula antes das reticências"
        );
        let sem_espaco = "ç".repeat(150);
        assert_eq!(
            previa_da_sugestao(&sem_espaco),
            format!("{}…", "ç".repeat(LIMITE_DA_PREVIA_DA_SUGESTAO)),
            "sem espaço, no limite (por caractere, não por byte)"
        );
    }

    #[test]
    fn os_textos_das_sugestoes_sao_os_do_web() {
        let com = |a: Option<AnaliseDasSugestoes>, pendentes: usize| SugestoesDasPastas {
            ia_ligada: true,
            pendentes: vec![
                SugestaoNaTela {
                    mensagem_id: 1,
                    pasta_id: 1,
                    autor: String::new(),
                    texto: String::new(),
                    pasta: String::new(),
                    cor: String::new(),
                };
                pendentes
            ],
            analise: a,
            aceitando: false,
        };
        let nada = com(None, 0);
        assert_eq!(texto_das_sugestoes(&nada), None, "nada pedido");
        assert_eq!(texto_do_sugerir(&nada), "Sugerir pastas");
        let rodando = com(Some(analise(StatusSugestoes::Processando, 0, &[])), 0);
        assert!(rodando.analisando());
        assert_eq!(texto_do_sugerir(&rodando), "Analisando...");
        assert_eq!(
            texto_das_sugestoes(&rodando),
            Some(("Analisando as mensagens que ainda não estão em pasta...".into(), false))
        );
        let erro = com(Some(analise(StatusSugestoes::Erro, 0, &[])), 0);
        assert!(!erro.analisando());
        assert_eq!(texto_das_sugestoes(&erro), Some(("A IA não respondeu.".into(), true)));
        assert_eq!(
            texto_das_sugestoes(&com(Some(analise(StatusSugestoes::Concluido, 4, &[])), 0)),
            Some(("Nenhuma sugestão pendente.".into(), false))
        );
        assert_eq!(
            texto_das_sugestoes(&com(Some(analise(StatusSugestoes::Concluido, 0, &[])), 0)),
            Some(("As mensagens recentes já estão em pastas.".into(), false))
        );
        assert_eq!(
            texto_das_sugestoes(&com(Some(analise(StatusSugestoes::Concluido, 4, &[])), 2)),
            None,
            "com a lista, nenhum texto"
        );
        assert_eq!(texto_do_aceitar_todas(1), None);
        assert_eq!(texto_do_aceitar_todas(3).as_deref(), Some("Aceitar todas (3)"));

        let mut estado = EstadoDasPastas {
            carga: CargaDasPastas::Pronta,
            pastas: vec![pasta(true, false)],
            sugestoes: nada,
            ..EstadoDasPastas::default()
        };
        assert!(mostrar_as_sugestoes(&estado));
        estado.sugestoes.ia_ligada = false;
        assert!(!mostrar_as_sugestoes(&estado), "sem a IA");
        estado.sugestoes.ia_ligada = true;
        estado.pastas.clear();
        assert!(!mostrar_as_sugestoes(&estado), "sem pasta");
        estado.pastas.push(pasta(true, false));
        estado.carga = CargaDasPastas::Carregando;
        assert!(!mostrar_as_sugestoes(&estado), "a lista ainda não veio");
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

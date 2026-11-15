//! "Criar grupo" (TODO 2.13, FC-211, CON-07; ≈ K `feature/conversas` `grupo/CriarGrupo.kt`; W
//! `components/CreateGroupModal.vue`): o nome, o filtro e os contatos para marcar.
//!
//! - **As conferências do web, antes de ir ao servidor:** "Informe o nome do grupo." e "Selecione
//!   ao menos um usuário.". O aviso some quando a pessoa mexe no nome ou na lista (Kotlin).
//! - **O filtro** procura no nome, no login e no e-mail, sem diferenciar acentos
//!   (`conversa_modelo::lista::contato_combina`). Os marcados continuam à vista fora do filtro,
//!   para poder desmarcar (Kotlin).
//! - **Criar** chama o [`ConversasRepositorio::criar_grupo`](conversa_dados::ConversasRepositorio::criar_grupo):
//!   eu e cada marcado, um por vez. Pronto, sai o [`EventoDoGrupo::Criado`]: a tela fecha, e o
//!   grupo abre ao lado da lista (3.2, FC-300).
//! - **A falha parcial (S8):** o grupo já existe, sem todos. O aviso diz quem ficou de fora, o nome
//!   e a lista ficam travados, e o "Criar" vira "Tentar de novo", que só põe os que faltam no
//!   mesmo grupo.
//! - **O emoji do grupo** (2.23, FC-217; como o web): o "Emoji" abre o seletor embaixo do avatar,
//!   escolher fecha o seletor e põe o emoji no avatar (no lugar da inicial do nome, ou do "G"), e o
//!   "Remover" tira. Ele vai com o grupo, depois dos membros (o
//!   [`ConversasRepositorio::criar_grupo`](conversa_dados::ConversasRepositorio::criar_grupo)); com o
//!   grupo incompleto, no "Tentar de novo".
//! - **A imagem do grupo** (2.23 e 4.2; como o web): o "Imagem" abre o diálogo do sistema, e a
//!   escolhida vira, fora da thread da tela, o quadrado do meio com 256×256 em JPEG, a prévia no
//!   avatar (tira o emoji). Ela sobe só ao criar, antes do grupo; sem ela, o grupo não é criado.
//!
//! O que mexe nos componentes do form está no [`ligacao`].

pub mod ligacao;

use std::path::PathBuf;
use std::sync::Arc;

use conversa_dados::{AnexosRepositorio, AvatarDoGrupo, ErroDoGrupo, Estado, Eventos, Nucleo};
use conversa_modelo::conversa::Contato;
use conversa_modelo::lista::contato_combina;
use tokio::sync::{broadcast, watch};

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// O avatar que o "Criar" leva: a imagem sobe primeiro (vira o id do anexo), o emoji vai como é.
enum AvatarPedido {
    Imagem(Arc<[u8]>),
    Emoji(String),
    Nenhum,
}

/// Um contato da lista, como a linha mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContatoParaMarcar {
    pub id: i64,
    pub nome: String,
    pub marcado: bool,
}

/// O aviso acima dos botões.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvisoDoGrupo {
    /// O nome em branco (não foi ao servidor).
    SemNome,
    /// Ninguém marcado (não foi ao servidor).
    SemMembros,
    /// O grupo não foi criado: o texto do erro, para a pessoa.
    NaoCriado(String),
    /// O grupo foi criado, mas nem todos entraram (S8): os nomes de quem ficou de fora (sem mim)
    /// e o texto do erro.
    Incompleto { de_fora: Vec<String>, erro: String },
    /// A imagem escolhida não serve (não se lê): o texto, para a pessoa (2.23).
    Imagem(String),
}

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoGrupo {
    /// Os contatos à vista: os que combinam com o filtro e os marcados.
    pub contatos: Vec<ContatoParaMarcar>,
    pub criando: bool,
    pub aviso: Option<AvisoDoGrupo>,
    /// O grupo já existe, sem todos: o nome e a lista travados, e o "Tentar de novo".
    pub incompleto: bool,
    /// O nome no avatar: o do campo, ou "G" com ele em branco (web e Kotlin).
    pub nome_do_avatar: String,
    /// O emoji escolhido, no lugar da inicial.
    pub emoji: Option<String>,
    /// A prévia da imagem escolhida (o JPEG de 256 px que vai ao criar; 2.23).
    pub foto: Option<Arc<[u8]>>,
    /// A imagem escolhida está sendo lida e recortada.
    pub preparando_imagem: bool,
    /// O seletor de emoji aberto.
    pub escolhendo_emoji: bool,
}

/// O que acontece uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDoGrupo {
    /// O grupo está pronto e na lista: a tela fecha.
    Criado(i64),
}

/// O que a pessoa preencheu e o andamento (só o ViewModel muda).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Formulario {
    pub nome: String,
    pub termo: String,
    /// Os marcados, na ordem em que foram marcados (a ordem dos pedidos).
    pub selecionados: Vec<i64>,
    pub criando: bool,
    pub aviso: Option<AvisoDoGrupo>,
    /// O grupo criado sem todos (S8).
    pub incompleto: Option<GrupoIncompleto>,
    /// O emoji escolhido (2.23).
    pub emoji: Option<String>,
    pub escolhendo_emoji: bool,
    /// A imagem escolhida, já no quadrado de 256 px em JPEG (2.23): sobe só ao criar, como no web.
    /// Um tira o outro com o emoji.
    pub imagem: Option<Arc<[u8]>>,
    pub preparando_imagem: bool,
}

/// O grupo criado sem todos: o "Tentar de novo" põe os que faltam nele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoIncompleto {
    pub conversa_id: i64,
    pub faltam: Vec<i64>,
}

/// As conferências do web, na ordem dele: o nome e, depois, alguém marcado.
pub fn conferir(formulario: &Formulario) -> Option<AvisoDoGrupo> {
    if formulario.nome.trim().is_empty() {
        Some(AvisoDoGrupo::SemNome)
    } else if formulario.selecionados.is_empty() {
        Some(AvisoDoGrupo::SemMembros)
    } else {
        None
    }
}

/// Os contatos à vista, na ordem recebida (por nome): os que combinam com o filtro e os marcados.
pub fn contatos_para_marcar(contatos: &[Contato], formulario: &Formulario) -> Vec<ContatoParaMarcar> {
    contatos
        .iter()
        .filter(|c| formulario.selecionados.contains(&c.id) || contato_combina(c, &formulario.termo))
        .map(|c| ContatoParaMarcar {
            id: c.id,
            nome: c.nome.clone(),
            marcado: formulario.selecionados.contains(&c.id),
        })
        .collect()
}

/// O estado da tela a partir dos contatos e do formulário.
pub fn montar_estado(contatos: &[Contato], formulario: &Formulario) -> EstadoDoGrupo {
    EstadoDoGrupo {
        contatos: contatos_para_marcar(contatos, formulario),
        criando: formulario.criando,
        aviso: formulario.aviso.clone(),
        incompleto: formulario.incompleto.is_some(),
        nome_do_avatar: match formulario.nome.trim() {
            "" => "G".to_owned(),
            nome => nome.to_owned(),
        },
        emoji: formulario.emoji.clone(),
        foto: formulario.imagem.clone(),
        preparando_imagem: formulario.preparando_imagem,
        escolhendo_emoji: formulario.escolhendo_emoji,
    }
}

pub struct CriarGrupoViewModel {
    nucleo: Nucleo,
    formulario: Arc<Estado<Formulario>>,
    estado: Arc<Estado<EstadoDoGrupo>>,
    eventos: Arc<Eventos<EventoDoGrupo>>,
    juntar: tokio::task::AbortHandle,
}

impl CriarGrupoViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        let formulario = Arc::new(Estado::new(Formulario::default()));
        let estado = Arc::new(Estado::new(EstadoDoGrupo::default()));
        // Sem o banco, não há contatos (2.8): a lista fica vazia.
        let contatos = nucleo.contatos().map(|c| c.assinar_outros());
        let juntar = nucleo
            .rt()
            .spawn(juntar(contatos, formulario.assinar(), Arc::clone(&estado)))
            .abort_handle();
        Self {
            nucleo,
            formulario,
            estado,
            eventos: Arc::new(Eventos::new()),
            juntar,
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoGrupo> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDoGrupo> {
        self.eventos.assinar()
    }

    /// O formulário de agora (para os testes).
    pub fn formulario(&self) -> Formulario {
        self.formulario.atual()
    }

    /// O "Nome do grupo" mudou: o aviso das conferências some.
    pub fn alterar_nome(&self, nome: &str) {
        let nome = nome.to_owned();
        self.formulario.alterar(|f| {
            if f.nome != nome {
                f.nome = nome;
                limpar_a_conferencia(f);
            }
        });
    }

    /// O "Filtrar contatos" mudou.
    pub fn alterar_termo(&self, termo: &str) {
        let termo = termo.to_owned();
        self.formulario.alterar(|f| {
            if f.termo != termo {
                f.termo = termo;
            }
        });
    }

    /// Marca ou desmarca o contato. Criando, ou com o grupo já criado sem todos, a lista fica
    /// como está.
    pub fn alternar(&self, id: i64) {
        self.formulario.alterar(|f| {
            if f.criando || f.incompleto.is_some() {
                return;
            }
            if let Some(posicao) = f.selecionados.iter().position(|&s| s == id) {
                f.selecionados.remove(posicao);
            } else {
                f.selecionados.push(id);
            }
            limpar_a_conferencia(f);
        });
    }

    /// "Emoji": abre ou fecha o seletor. Criando, nada.
    pub fn alternar_emoji(&self) {
        self.formulario.alterar(|f| {
            if !f.criando {
                f.escolhendo_emoji = !f.escolhendo_emoji;
            }
        });
    }

    /// O emoji escolhido no seletor: vai no avatar, e o seletor fecha.
    pub fn escolher_emoji(&self, emoji: &str) {
        let emoji = emoji.trim().to_owned();
        self.formulario.alterar(|f| {
            if f.criando || emoji.is_empty() {
                return;
            }
            f.emoji = Some(emoji);
            f.imagem = None;
            f.escolhendo_emoji = false;
        });
    }

    /// A imagem escolhida no computador (2.23, FC-217; W `CreateGroupModal.vue`): recortada no
    /// quadrado do meio, com 256×256 em JPEG, vira a prévia no avatar (no lugar do emoji) e só sobe
    /// ao criar. A que não se lê mostra o aviso, e o avatar fica como estava.
    pub fn escolher_imagem(&self, caminho: PathBuf) {
        let mut vai = false;
        self.formulario.alterar(|f| {
            if !f.criando && !f.preparando_imagem {
                f.preparando_imagem = true;
                f.escolhendo_emoji = false;
                vai = true;
            }
        });
        if !vai {
            return;
        }
        let formulario = Arc::clone(&self.formulario);
        let servidor = nome_do_servidor(&self.nucleo);
        self.nucleo.rt().spawn(async move {
            let preparada = AnexosRepositorio::preparar_a_imagem_do_grupo(&caminho).await;
            formulario.alterar(|f| {
                f.preparando_imagem = false;
                match preparada {
                    Ok(jpeg) => {
                        f.imagem = Some(jpeg);
                        f.emoji = None;
                        if matches!(f.aviso, Some(AvisoDoGrupo::Imagem(_))) {
                            f.aviso = None;
                        }
                    }
                    Err(erro) => f.aviso = Some(AvisoDoGrupo::Imagem(mensagens::erro_do_anexo(&erro, &servidor))),
                }
            });
        });
    }

    /// "Remover": volta a inicial do nome (sem o emoji e sem a imagem).
    pub fn remover_avatar(&self) {
        self.formulario.alterar(|f| {
            if !f.criando {
                f.emoji = None;
                f.imagem = None;
            }
        });
    }

    /// "Criar" (ou "Tentar de novo", com o grupo já criado sem todos). Criando, nada.
    pub fn criar(&self) {
        let mut pedido = None;
        self.formulario.alterar(|f| {
            if f.criando {
                return;
            }
            if f.incompleto.is_none()
                && let Some(aviso) = conferir(f)
            {
                f.aviso = Some(aviso);
                return;
            }
            // A imagem ainda sendo recortada: espera ela (o "Criar" volta a valer).
            if f.preparando_imagem {
                return;
            }
            f.criando = true;
            f.escolhendo_emoji = false;
            let avatar = match (&f.imagem, &f.emoji) {
                (Some(jpeg), _) => AvatarPedido::Imagem(Arc::clone(jpeg)),
                (None, Some(emoji)) => AvatarPedido::Emoji(emoji.clone()),
                (None, None) => AvatarPedido::Nenhum,
            };
            pedido = Some((f.nome.clone(), f.selecionados.clone(), f.incompleto.clone(), avatar));
        });
        let Some((nome, selecionados, incompleto, avatar)) = pedido else {
            return;
        };
        let nucleo = self.nucleo.clone();
        let formulario = Arc::clone(&self.formulario);
        let eventos = Arc::clone(&self.eventos);
        self.nucleo.rt().spawn(async move {
            let servidor = nome_do_servidor(&nucleo);
            // A imagem sobe antes do grupo (W `CreateGroupModal.vue`); sem ela, nada é criado. O
            // mesmo JPEG no "Tentar de novo" não sobe outra vez (o servidor já o tem).
            let avatar = match avatar {
                AvatarPedido::Imagem(jpeg) => match nucleo.anexos().enviar_a_imagem_preparada(jpeg).await {
                    Ok(enviado) => Some(AvatarDoGrupo::Imagem(enviado.id)),
                    Err(erro) => {
                        tracing::info!(erro = %erro.para_registro(), "a imagem do grupo novo não subiu");
                        let texto = mensagens::erro_do_anexo(&erro, &servidor);
                        formulario.alterar(|f| {
                            f.criando = false;
                            f.aviso = Some(AvisoDoGrupo::Imagem(texto));
                        });
                        return;
                    }
                },
                AvatarPedido::Emoji(emoji) => Some(AvatarDoGrupo::Emoji(emoji)),
                AvatarPedido::Nenhum => None,
            };
            let conversas = nucleo.conversas();
            let resultado = match incompleto {
                Some(grupo) => {
                    conversas
                        .completar_grupo(grupo.conversa_id, &grupo.faltam, avatar.as_ref())
                        .await
                }
                None => conversas.criar_grupo(&nome, &selecionados, avatar.as_ref()).await,
            };
            match resultado {
                Ok(id) => {
                    formulario.alterar(|f| {
                        f.criando = false;
                        f.incompleto = None;
                        f.aviso = None;
                    });
                    eventos.enviar(EventoDoGrupo::Criado(id));
                }
                Err(ErroDoGrupo::SemSessao) => formulario.alterar(|f| f.criando = false),
                Err(ErroDoGrupo::Api(erro)) => {
                    let texto = mensagens::erro_api(&erro, &servidor);
                    formulario.alterar(|f| {
                        f.criando = false;
                        f.aviso = Some(AvisoDoGrupo::NaoCriado(texto));
                    });
                }
                Err(ErroDoGrupo::Incompleto {
                    conversa_id,
                    faltam,
                    erro,
                }) => {
                    let outros = nucleo.contatos().map(|c| c.outros()).unwrap_or_default();
                    let de_fora = faltam
                        .iter()
                        .filter_map(|id| outros.iter().find(|c| c.id == *id))
                        .map(|c| c.nome.clone())
                        .collect();
                    let texto = mensagens::erro_api(&erro, &servidor);
                    formulario.alterar(|f| {
                        f.criando = false;
                        f.incompleto = Some(GrupoIncompleto { conversa_id, faltam });
                        f.aviso = Some(AvisoDoGrupo::Incompleto { de_fora, erro: texto });
                    });
                }
            }
        });
    }
}

impl Drop for CriarGrupoViewModel {
    fn drop(&mut self) {
        self.juntar.abort();
    }
}

/// O aviso das conferências some quando a pessoa mexe (o do servidor fica até a próxima
/// tentativa, como o web).
fn limpar_a_conferencia(f: &mut Formulario) {
    if matches!(f.aviso, Some(AvisoDoGrupo::SemNome | AvisoDoGrupo::SemMembros)) {
        f.aviso = None;
    }
}

/// Junta os contatos e o formulário e publica o estado a cada mudança.
async fn juntar(
    mut contatos: Option<watch::Receiver<Vec<Contato>>>,
    mut formulario: watch::Receiver<Formulario>,
    estado: Arc<Estado<EstadoDoGrupo>>,
) {
    loop {
        let lista = contatos
            .as_mut()
            .map(|c| c.borrow_and_update().clone())
            .unwrap_or_default();
        estado.definir(montar_estado(&lista, &formulario.borrow_and_update()));
        let mudou = tokio::select! {
            r = formulario.changed() => r,
            r = async {
                match contatos.as_mut() {
                    Some(c) => c.changed().await,
                    None => std::future::pending().await,
                }
            } => r,
        };
        if mudou.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn contato(id: i64, nome: &str, login: &str) -> Contato {
        Contato {
            id,
            nome: nome.into(),
            login: login.into(),
            email: None,
            telefone: None,
            avatar_url: None,
            bot: false,
            criado_em: None,
        }
    }

    fn contatos() -> Vec<Contato> {
        vec![contato(8, "Bruno", "bruno"), contato(9, "Carla", "carla")]
    }

    #[test]
    fn as_conferencias_do_web_vem_antes_de_criar_na_ordem_dele() {
        let mut f = Formulario::default();
        assert_eq!(conferir(&f), Some(AvisoDoGrupo::SemNome));
        f.nome = "   ".into();
        assert_eq!(conferir(&f), Some(AvisoDoGrupo::SemNome), "só espaços é em branco");
        f.nome = "Projeto".into();
        assert_eq!(conferir(&f), Some(AvisoDoGrupo::SemMembros));
        f.selecionados = vec![8];
        assert_eq!(conferir(&f), None);
    }

    #[test]
    fn o_filtro_mantem_os_marcados_a_vista() {
        let f = Formulario {
            termo: "CÁRLA".into(),
            selecionados: vec![8],
            ..Formulario::default()
        };
        let lista = contatos_para_marcar(&contatos(), &f);
        assert_eq!(
            lista,
            [
                ContatoParaMarcar {
                    id: 8,
                    nome: "Bruno".into(),
                    marcado: true
                },
                ContatoParaMarcar {
                    id: 9,
                    nome: "Carla".into(),
                    marcado: false
                },
            ]
        );
        // Sem marcados, só quem combina; pelo login também.
        let f = Formulario {
            termo: "brun".into(),
            ..Formulario::default()
        };
        let ids: Vec<i64> = contatos_para_marcar(&contatos(), &f).iter().map(|c| c.id).collect();
        assert_eq!(ids, [8]);
    }

    #[test]
    fn o_estado_leva_o_andamento_e_o_incompleto() {
        let f = Formulario {
            criando: true,
            aviso: Some(AvisoDoGrupo::NaoCriado("Acesso negado!".into())),
            incompleto: Some(GrupoIncompleto {
                conversa_id: 77,
                faltam: vec![9],
            }),
            ..Formulario::default()
        };
        let estado = montar_estado(&contatos(), &f);
        assert!(estado.criando);
        assert!(estado.incompleto);
        assert_eq!(estado.aviso, Some(AvisoDoGrupo::NaoCriado("Acesso negado!".into())));
        assert_eq!(estado.contatos.len(), 2);
    }

    #[test]
    fn o_avatar_tem_a_inicial_do_nome_ou_o_g_e_o_emoji_escolhido() {
        let mut f = Formulario::default();
        let estado = montar_estado(&[], &f);
        assert_eq!(estado.nome_do_avatar, "G", "sem nome, o G do web");
        assert_eq!(estado.emoji, None);
        f.nome = "   ".into();
        assert_eq!(montar_estado(&[], &f).nome_do_avatar, "G", "só espaços é em branco");
        f.nome = " projeto ".into();
        f.emoji = Some("🚀".into());
        f.escolhendo_emoji = true;
        let estado = montar_estado(&[], &f);
        assert_eq!(estado.nome_do_avatar, "projeto");
        assert_eq!(estado.emoji.as_deref(), Some("🚀"));
        assert!(estado.escolhendo_emoji);
    }
}

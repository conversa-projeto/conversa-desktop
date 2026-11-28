//! "Dados do grupo" (TODO 2.14, FC-212, CON-08; ≈ K `feature/conversas` `membros/Membros.kt`; W
//! `components/PainelGrupo.vue`): o painel à direita com o nome, os participantes, o "Adicionar
//! pessoas" e o "Sair do grupo".
//!
//! - **Renomear** (como o web e o Kotlin): o botão só vale com o nome mudado e não vazio; manda o
//!   nome sem os espaços e mostra "Grupo renomeado com sucesso.".
//! - **Os participantes** vêm do servidor ao abrir, depois de adicionar e a cada WS 40 do grupo
//!   (o web e o Kotlin só pedem ao abrir: o desktop fica aberto, e quem entrou pelo outro lado
//!   aparece). Pelo nome, com "(você)" no meu.
//! - **Adicionar pessoas** abre, no painel, os contatos que não estão no grupo, com a busca (sem
//!   diferenciar acentos, como as outras buscas daqui); um clique põe a pessoa, e a lista continua
//!   aberta para a próxima (web).
//! - **Remover outra pessoa** (S15, resolvida no servidor em 2026-11-27; W `remover`): só quem
//!   criou o grupo (o `criador` do `GET /conversa/usuarios`, enquanto está no grupo) vê o
//!   "Remover" nos outros. Aqui com a confirmação (o web tira na hora); "Removendo..." na linha, um
//!   por vez, e "Participante removido com sucesso." no fim, com os participantes pedidos de novo.
//!   A recusa do servidor aparece como as outras falhas do painel.
//! - **Sair do grupo** (Kotlin; o web não tem): tira o meu vínculo, e a conversa some da lista. O
//!   painel fecha ([`EventoDoPainel::Saiu`]), como fecha quando o grupo some da lista por outro
//!   caminho ([`EventoDoPainel::Sumiu`]).
//! - As mensagens (de sucesso e de erro) ficam no painel até a próxima ação, como no web.
//! - **A bolinha de cada participante** (2.15, FC-213; como o web), eu também: verde (ativo),
//!   amarela (ausente), nenhuma (offline), da presença do núcleo.
//! - **"nesta conversa"** (2.21, FC-216; o " · nesta conversa" do web) em quem está com o grupo
//!   aberto agora: o `GET /conversa/presentes` ao abrir o painel e os WS 63, pela presença do
//!   núcleo. No meu, nunca. Fica à direita da linha, e não logo depois do nome, como no web: o
//!   painel é estreito, e o nome comprido termina em "…" sem empurrar o aviso para fora.
//! - **O emoji do grupo** (2.23, FC-217; como o web): o "Emoji" abre o seletor embaixo do avatar, e
//!   escolher manda o emoji na hora (o `PATCH /conversa`, que tira a imagem), com "Salvando..." ao
//!   lado e os botões travados; o "Remover" (com a imagem ou o emoji) tira os dois. A lista
//!   recarregada traz o avatar novo, aqui e na lista das conversas; o WS 40 leva aos outros. Os
//!   anexos do grupo esperam o FC-809 (Etapa 8).
//! - **A imagem do grupo** (2.23 com a 4.7): a que eu pus aparece na hora (o JPEG que subiu). A do
//!   `avatar_url` (a de outro membro, a de antes do painel) vem pelo identificador no fim dele
//!   ([`identificador_da_imagem`], só `^[0-9a-f]{64}$`), pelos downloads e pelo cache da 4.5, com a
//!   miniatura da 4.7. O web põe a URL assinada direto na `<img>`.
//!
//! O que mexe nos componentes do form está no [`ligacao`].

pub mod ligacao;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use conversa_dados::{AvatarDoGrupo, Estado, Eventos, Nucleo, PorConversa};
use conversa_modelo::UrlAssinada;
use conversa_modelo::caminho_de_anexo::e_identificador_valido;
use conversa_modelo::conversa::{Contato, Conversa, MembroConversa, meu_vinculo};
use conversa_modelo::lista::contato_combina;
use conversa_modelo::presenca::PresencaContato;
use conversa_rede::tempo_real::EventoSocket;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, watch};

use crate::mensagens;
use crate::telas::conversas::Presenca;
use crate::telas::login::nome_do_servidor;
use crate::telas::mudanca_de;

/// Um participante, como a linha mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MembroNaTela {
    pub usuario_id: i64,
    pub nome: String,
    /// O meu: "(você)" depois do nome.
    pub voce: bool,
    /// A bolinha do avatar (2.15).
    pub presenca: Presenca,
    /// Com o grupo aberto agora (2.21): "nesta conversa". No meu, nunca.
    pub nesta_conversa: bool,
    /// O vínculo `conversa_usuario` (o que o "Remover" tira).
    pub vinculo_id: i64,
    /// O "Remover" da linha (S15).
    pub remover: BotaoRemover,
}

/// O "Remover" na linha de um participante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotaoRemover {
    /// Eu não criei o grupo, ou a linha é a minha.
    Escondido,
    Livre,
    /// Este está saindo: "Removendo...".
    Removendo,
    /// Outro está saindo: um por vez.
    Travado,
}

/// Um contato que pode entrar no grupo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidatoNaTela {
    pub id: i64,
    pub nome: String,
    /// O que está entrando agora ("Adicionando...").
    pub adicionando: bool,
}

/// Os participantes: chegando, a falha da primeira vez, ou já na tela.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CargaDosMembros {
    #[default]
    Carregando,
    /// A primeira carga falhou: o texto do erro, com o "Tentar de novo".
    Erro(String),
    Pronta(Vec<MembroConversa>),
}

/// A mensagem no fim do painel, até a próxima ação (web).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MensagemDoPainel {
    Renomeado,
    Adicionado,
    Removido,
    /// O texto do erro, para a pessoa.
    Erro(String),
}

/// Por que a lista do "Adicionar pessoas" está vazia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemCandidatos {
    /// A busca não achou ninguém.
    NenhumEncontrado,
    /// Sem busca: todos os contatos já estão no grupo.
    TodosNoGrupo,
}

/// O grupo, como a lista das conversas o tem agora (para o avatar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoNaTela {
    pub titulo: String,
    pub emoji: Option<String>,
    /// Com a imagem ou o emoji: o "Remover" aparece.
    pub tem_avatar: bool,
    /// A imagem que eu pus agora (o JPEG que subiu), enquanto ela é a do grupo: aparece sem
    /// esperar o download.
    pub foto: Option<Arc<[u8]>>,
    /// A imagem do grupo pelo `avatar_url` (sem o emoji): o identificador validado
    /// ([`identificador_da_imagem`]), que o avatar baixa quando a [`foto`](Self::foto) não está.
    pub imagem: Option<String>,
}

/// O identificador da imagem do grupo no `avatar_url`: o servidor põe o identificador no fim do
/// nome do objeto (`conversa/<data>/<identificador>`, `src/anexos.ts:111`). Só o que casa com
/// `^[0-9a-f]{64}$` (S45): o resto não vira pedido nem caminho no cache.
pub fn identificador_da_imagem(avatar_url: &UrlAssinada) -> Option<String> {
    let caminho = avatar_url.como_texto().split(['?', '#']).next()?;
    let nome = caminho.rsplit('/').next()?;
    e_identificador_valido(nome).then(|| nome.to_owned())
}

/// A imagem que eu pus no grupo com o painel aberto (2.23): o JPEG e o identificador dele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FotoPosta {
    pub identificador: String,
    pub jpeg: Arc<[u8]>,
}

impl FotoPosta {
    /// A imagem do grupo ainda é esta: o `avatar_url` é a URL assinada do objeto, e o servidor
    /// põe o identificador no fim do nome dele (`conversa/<data>/<identificador>`,
    /// `src/anexos.ts:111`). Outra imagem (de outro membro, pelo web) tem outro nome; o emoji
    /// ou o "Remover" tiram o `avatar_url`.
    pub fn e_a_do_grupo(&self, avatar_url: Option<&UrlAssinada>) -> bool {
        avatar_url
            .and_then(identificador_da_imagem)
            .is_some_and(|identificador| identificador == self.identificador)
    }
}

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoPainel {
    /// `None` antes de a lista das conversas ter o grupo.
    pub grupo: Option<GrupoNaTela>,
    pub pode_renomear: bool,
    pub renomeando: bool,
    /// O seletor de emoji aberto.
    pub escolhendo_emoji: bool,
    /// A imagem ou o emoji indo ao servidor: "Salvando...", e os botões travados.
    pub alterando_avatar: bool,
    pub carga: CargaDosMembros,
    pub membros: Vec<MembroNaTela>,
    pub adicionar_aberto: bool,
    pub candidatos: Vec<CandidatoNaTela>,
    /// Só com a lista do "Adicionar pessoas" vazia.
    pub sem_candidatos: Option<SemCandidatos>,
    /// Alguém entrando: a lista fica travada.
    pub adicionando: bool,
    pub mensagem: Option<MensagemDoPainel>,
    pub saindo: bool,
    /// O meu vínculo já é conhecido (os participantes chegaram, comigo neles).
    pub pode_sair: bool,
}

/// O que acontece uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDoPainel {
    /// O nome que o servidor guardou: o campo passa a mostrá-lo.
    Renomeado(String),
    /// A pessoa entrou: a busca do "Adicionar pessoas" fica vazia (web).
    BuscaLimpa,
    /// Eu saí do grupo: o painel fecha.
    Saiu,
    /// O grupo saiu da lista das conversas (por outro caminho): o painel fecha.
    Sumiu,
}

/// O que a pessoa preencheu, o que chegou do servidor e o andamento (só o ViewModel muda).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Formulario {
    /// O nome no campo.
    pub nome: String,
    /// O nome do grupo de quando o painel abriu (ou do último renomear): o botão só vale com outro.
    pub original: String,
    pub renomeando: bool,
    pub escolhendo_emoji: bool,
    pub alterando_avatar: bool,
    /// A imagem que eu pus no grupo com o painel aberto (2.23).
    pub foto: Option<FotoPosta>,
    pub carga: CargaDosMembros,
    /// Quem criou o grupo, se ainda está nele (vem com os participantes).
    pub criador: Option<i64>,
    /// O vínculo que está saindo pelo "Remover".
    pub removendo: Option<i64>,
    pub adicionar_aberto: bool,
    pub termo: String,
    /// O contato que está entrando.
    pub adicionando: Option<i64>,
    pub mensagem: Option<MensagemDoPainel>,
    pub saindo: bool,
}

/// O "Renomear" vale com o nome mudado e não vazio, fora do salvamento (web e Kotlin).
pub fn pode_renomear(formulario: &Formulario) -> bool {
    let nome = formulario.nome.trim();
    !formulario.renomeando && !nome.is_empty() && nome != formulario.original.trim()
}

/// A regra do servidor (S15): no grupo, quem o criou remove os outros; eu me tiro pelo "Sair do
/// grupo".
pub fn pode_remover(eu: Option<i64>, criador: Option<i64>, usuario_id: i64) -> bool {
    eu.is_some_and(|eu| criador == Some(eu) && usuario_id != eu)
}

/// O "Remover" da linha do participante `membro`.
fn botao_remover(formulario: &Formulario, eu: Option<i64>, membro: &MembroConversa) -> BotaoRemover {
    if !pode_remover(eu, formulario.criador, membro.usuario_id) {
        return BotaoRemover::Escondido;
    }
    match formulario.removendo {
        None => BotaoRemover::Livre,
        Some(vinculo) if vinculo == membro.vinculo_id => BotaoRemover::Removendo,
        Some(_) => BotaoRemover::Travado,
    }
}

/// Os contatos que não estão no grupo e combinam com a busca, na ordem dos contatos.
pub fn candidatos(contatos: &[Contato], membros: &[MembroConversa], formulario: &Formulario) -> Vec<CandidatoNaTela> {
    contatos
        .iter()
        .filter(|c| !membros.iter().any(|m| m.usuario_id == c.id))
        .filter(|c| contato_combina(c, &formulario.termo))
        .map(|c| CandidatoNaTela {
            id: c.id,
            nome: c.nome.clone(),
            adicionando: formulario.adicionando == Some(c.id),
        })
        .collect()
}

/// O estado da tela a partir do grupo na lista, dos contatos, do formulário, de quem sou eu, da
/// presença de cada um e de quem está com o grupo aberto (`presentes`).
pub fn montar_estado(
    grupo: Option<&Conversa>,
    contatos: &[Contato],
    formulario: &Formulario,
    eu: Option<i64>,
    presencas: &HashMap<i64, PresencaContato>,
    presentes: &HashSet<i64>,
) -> EstadoDoPainel {
    let membros: &[MembroConversa] = match &formulario.carga {
        CargaDosMembros::Pronta(membros) => membros,
        _ => &[],
    };
    let candidatos = candidatos(contatos, membros, formulario);
    let sem_candidatos = candidatos.is_empty().then(|| {
        if formulario.termo.trim().is_empty() {
            SemCandidatos::TodosNoGrupo
        } else {
            SemCandidatos::NenhumEncontrado
        }
    });
    EstadoDoPainel {
        grupo: grupo.map(|c| {
            let emoji = c.emoji.clone().filter(|e| !e.trim().is_empty());
            GrupoNaTela {
                titulo: c.titulo(),
                tem_avatar: emoji.is_some() || c.avatar_url.is_some(),
                // Com o emoji, sem a imagem ou com outra imagem, a que eu pus já não vale.
                foto: formulario
                    .foto
                    .as_ref()
                    .filter(|foto| emoji.is_none() && foto.e_a_do_grupo(c.avatar_url.as_ref()))
                    .map(|foto| Arc::clone(&foto.jpeg)),
                // Com o emoji, o avatar não mostra a imagem (o emoji tira a imagem no servidor).
                imagem: c
                    .avatar_url
                    .as_ref()
                    .filter(|_| emoji.is_none())
                    .and_then(identificador_da_imagem),
                emoji,
            }
        }),
        pode_renomear: pode_renomear(formulario),
        renomeando: formulario.renomeando,
        escolhendo_emoji: formulario.escolhendo_emoji,
        alterando_avatar: formulario.alterando_avatar,
        carga: formulario.carga.clone(),
        membros: membros
            .iter()
            .map(|m| {
                let voce = Some(m.usuario_id) == eu;
                MembroNaTela {
                    usuario_id: m.usuario_id,
                    nome: m.nome.clone(),
                    voce,
                    presenca: Presenca::de(presencas.get(&m.usuario_id)),
                    nesta_conversa: !voce && presentes.contains(&m.usuario_id),
                    vinculo_id: m.vinculo_id,
                    remover: botao_remover(formulario, eu, m),
                }
            })
            .collect(),
        adicionar_aberto: formulario.adicionar_aberto,
        candidatos,
        sem_candidatos,
        adicionando: formulario.adicionando.is_some(),
        mensagem: formulario.mensagem.clone(),
        saindo: formulario.saindo,
        pode_sair: eu.is_some_and(|eu| meu_vinculo(membros, eu).is_some()),
    }
}

pub struct DadosDoGrupoViewModel {
    nucleo: Nucleo,
    conversa_id: i64,
    formulario: Arc<Estado<Formulario>>,
    estado: Arc<Estado<EstadoDoPainel>>,
    eventos: Arc<Eventos<EventoDoPainel>>,
    tarefas: Vec<tokio::task::AbortHandle>,
}

impl DadosDoGrupoViewModel {
    /// O painel do grupo `conversa_id`: o nome vem da lista das conversas (uma vez, como o
    /// Kotlin), e os participantes começam a chegar.
    pub fn new(nucleo: Nucleo, conversa_id: i64) -> Self {
        let nome = nucleo
            .conversas()
            .atuais()
            .into_iter()
            .find(|c| c.id == conversa_id)
            .and_then(|c| c.descricao)
            .unwrap_or_default();
        let formulario = Arc::new(Estado::new(Formulario {
            nome: nome.clone(),
            original: nome,
            ..Formulario::default()
        }));
        let estado = Arc::new(Estado::new(EstadoDoPainel::default()));
        let eventos = Arc::new(Eventos::new());
        let mut vm = Self {
            nucleo,
            conversa_id,
            formulario,
            estado,
            eventos,
            tarefas: Vec::new(),
        };
        let juntar = vm.nucleo.rt().spawn(juntar(
            conversa_id,
            vm.nucleo.conversas().assinar(),
            vm.nucleo.contatos().map(|c| c.assinar_outros()),
            vm.formulario.assinar(),
            vm.nucleo.usuario(),
            vm.nucleo.sincronizacao().map(|s| s.presenca().presencas().assinar()),
            vm.nucleo.sincronizacao().map(|s| s.presenca().presentes().assinar()),
            Arc::clone(&vm.estado),
            Arc::clone(&vm.eventos),
        ));
        // Quem está com o grupo aberto agora; depois, os WS 63 (2.21).
        if let Some(sync) = vm.nucleo.sincronizacao() {
            let presenca = sync.presenca().clone();
            vm.nucleo.rt().spawn(async move {
                presenca.carregar_presentes(conversa_id).await;
            });
        }
        let ouvir = vm.nucleo.rt().spawn(ouvir_o_socket(
            vm.nucleo.clone(),
            conversa_id,
            vm.nucleo.tempo_real().assinar(),
            Arc::clone(&vm.formulario),
        ));
        vm.tarefas = vec![juntar.abort_handle(), ouvir.abort_handle()];
        vm.carregar();
        vm
    }

    pub fn conversa_id(&self) -> i64 {
        self.conversa_id
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoPainel> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDoPainel> {
        self.eventos.assinar()
    }

    /// O formulário de agora (o nome do campo ao abrir, e os testes).
    pub fn formulario(&self) -> Formulario {
        self.formulario.atual()
    }

    /// Pede os participantes de novo (o "Tentar de novo" da primeira carga).
    pub fn carregar(&self) {
        carregar_os_membros(&self.nucleo, self.conversa_id, &self.formulario);
    }

    /// O campo do nome mudou.
    pub fn alterar_nome(&self, nome: &str) {
        let nome = nome.to_owned();
        self.formulario.alterar(|f| {
            if f.nome != nome {
                f.nome = nome;
            }
        });
    }

    /// "Renomear": só com o nome mudado e não vazio.
    pub fn renomear(&self) {
        let mut nome = None;
        self.formulario.alterar(|f| {
            if pode_renomear(f) {
                f.renomeando = true;
                f.mensagem = None;
                nome = Some(f.nome.clone());
            }
        });
        let Some(nome) = nome else {
            return;
        };
        let nucleo = self.nucleo.clone();
        let id = self.conversa_id;
        let formulario = Arc::clone(&self.formulario);
        let eventos = Arc::clone(&self.eventos);
        self.nucleo.rt().spawn(async move {
            match nucleo.conversas().renomear_grupo(id, &nome).await {
                Ok(novo) => {
                    formulario.alterar(|f| {
                        f.renomeando = false;
                        f.nome = novo.clone();
                        f.original = novo.clone();
                        f.mensagem = Some(MensagemDoPainel::Renomeado);
                    });
                    eventos.enviar(EventoDoPainel::Renomeado(novo));
                }
                Err(erro) => {
                    let texto = mensagens::erro_api(&erro, &nome_do_servidor(&nucleo));
                    formulario.alterar(|f| {
                        f.renomeando = false;
                        f.mensagem = Some(MensagemDoPainel::Erro(texto));
                    });
                }
            }
        });
    }

    /// "Emoji": abre ou fecha o seletor. Salvando, nada.
    pub fn alternar_emoji(&self) {
        self.formulario.alterar(|f| {
            if !f.alterando_avatar {
                f.escolhendo_emoji = !f.escolhendo_emoji;
            }
        });
    }

    /// O emoji escolhido no seletor: o seletor fecha, e o emoji vai ao servidor na hora (web).
    pub fn escolher_emoji(&self, emoji: &str) {
        let emoji = emoji.trim();
        if !emoji.is_empty() {
            self.alterar_avatar(Some(AvatarDoGrupo::Emoji(emoji.to_owned())));
        }
    }

    /// "Remover": tira a imagem e o emoji (volta a inicial do nome).
    pub fn remover_avatar(&self) {
        self.alterar_avatar(None);
    }

    /// A imagem escolhida no computador (2.23, FC-217; W `escolherImagem`): no quadrado do meio,
    /// com 256×256 em JPEG, sobe como anexo meu e, concluída (S19: só anexo próprio e concluído),
    /// vai ao grupo, que perde o emoji. "Salvando..." do começo ao fim, com os botões travados; a
    /// falha mostra o motivo, e o grupo fica como estava.
    pub fn escolher_imagem(&self, caminho: PathBuf) {
        if !self.comecar_a_alterar() {
            return;
        }
        let nucleo = self.nucleo.clone();
        let id = self.conversa_id;
        let formulario = Arc::clone(&self.formulario);
        self.nucleo.rt().spawn(async move {
            let servidor = nome_do_servidor(&nucleo);
            let (mensagem, foto) = match nucleo.anexos().enviar_imagem_do_grupo(&caminho).await {
                Ok((enviado, jpeg)) => {
                    let avatar = AvatarDoGrupo::Imagem(enviado.id);
                    match nucleo.conversas().alterar_avatar_do_grupo(id, Some(&avatar)).await {
                        Ok(()) => (
                            None,
                            Some(FotoPosta {
                                identificador: enviado.identificador,
                                jpeg,
                            }),
                        ),
                        Err(erro) => (
                            Some(MensagemDoPainel::Erro(mensagens::erro_api(&erro, &servidor))),
                            None,
                        ),
                    }
                }
                Err(erro) => {
                    tracing::info!(erro = %erro.para_registro(), "a imagem do grupo não subiu");
                    (
                        Some(MensagemDoPainel::Erro(mensagens::erro_do_anexo(&erro, &servidor))),
                        None,
                    )
                }
            };
            formulario.alterar(|f| {
                f.alterando_avatar = false;
                f.mensagem = mensagem;
                if foto.is_some() {
                    f.foto = foto;
                }
            });
        });
    }

    /// Começa uma troca do avatar: `false` se outra está no meio. O seletor fecha, e a mensagem de
    /// antes some.
    fn comecar_a_alterar(&self) -> bool {
        let mut vai = false;
        self.formulario.alterar(|f| {
            if !f.alterando_avatar {
                f.alterando_avatar = true;
                f.escolhendo_emoji = false;
                f.mensagem = None;
                vai = true;
            }
        });
        vai
    }

    /// Manda o emoji (`None` tira o emoji e a imagem). Um por vez; a mensagem de antes some, e a
    /// falha mostra a do servidor. A foto que eu tinha posto sai sozinha: o grupo fica sem o
    /// `avatar_url` dela ([`FotoPosta::e_a_do_grupo`]).
    fn alterar_avatar(&self, avatar: Option<AvatarDoGrupo>) {
        if !self.comecar_a_alterar() {
            return;
        }
        let nucleo = self.nucleo.clone();
        let id = self.conversa_id;
        let formulario = Arc::clone(&self.formulario);
        self.nucleo.rt().spawn(async move {
            let resultado = nucleo.conversas().alterar_avatar_do_grupo(id, avatar.as_ref()).await;
            let mensagem = resultado
                .err()
                .map(|erro| MensagemDoPainel::Erro(mensagens::erro_api(&erro, &nome_do_servidor(&nucleo))));
            formulario.alterar(|f| {
                f.alterando_avatar = false;
                f.mensagem = mensagem;
            });
        });
    }

    /// "Adicionar pessoas": abre ou fecha a lista dos contatos, com a busca vazia (web).
    pub fn alternar_adicionar(&self) {
        self.formulario.alterar(|f| {
            f.adicionar_aberto = !f.adicionar_aberto;
            f.termo.clear();
        });
    }

    /// A busca do "Adicionar pessoas" mudou.
    pub fn alterar_termo(&self, termo: &str) {
        let termo = termo.to_owned();
        self.formulario.alterar(|f| {
            if f.termo != termo {
                f.termo = termo;
            }
        });
    }

    /// Põe o contato no grupo. Com outro entrando, nada (um por vez, como o web e o Kotlin).
    pub fn adicionar(&self, usuario_id: i64) {
        let mut vai = false;
        self.formulario.alterar(|f| {
            if f.adicionando.is_none() {
                f.adicionando = Some(usuario_id);
                f.mensagem = None;
                vai = true;
            }
        });
        if !vai {
            return;
        }
        let nucleo = self.nucleo.clone();
        let id = self.conversa_id;
        let formulario = Arc::clone(&self.formulario);
        let eventos = Arc::clone(&self.eventos);
        self.nucleo.rt().spawn(async move {
            match nucleo.conversas().adicionar_membro(id, usuario_id).await {
                Ok(()) => {
                    formulario.alterar(|f| {
                        f.adicionando = None;
                        f.termo.clear();
                        f.mensagem = Some(MensagemDoPainel::Adicionado);
                    });
                    eventos.enviar(EventoDoPainel::BuscaLimpa);
                    carregar_os_membros(&nucleo, id, &formulario);
                }
                Err(erro) => {
                    let texto = mensagens::erro_api(&erro, &nome_do_servidor(&nucleo));
                    formulario.alterar(|f| {
                        f.adicionando = None;
                        f.mensagem = Some(MensagemDoPainel::Erro(texto));
                    });
                }
            }
        });
    }

    /// "Remover" (depois da confirmação; S15): tira o vínculo `vinculo` de outra pessoa. Só quem
    /// criou o grupo, um por vez, e só um participante que está na lista; o resto, nada. Saindo,
    /// "Participante removido com sucesso." e os participantes de novo; a recusa mostra o motivo.
    pub fn remover(&self, vinculo: i64) {
        let eu = *self.nucleo.usuario().borrow();
        let mut vai = false;
        self.formulario.alterar(|f| {
            if f.removendo.is_some() {
                return;
            }
            let CargaDosMembros::Pronta(membros) = &f.carga else {
                return;
            };
            let alvo = membros.iter().find(|m| m.vinculo_id == vinculo).map(|m| m.usuario_id);
            if alvo.is_some_and(|alvo| pode_remover(eu, f.criador, alvo)) {
                f.removendo = Some(vinculo);
                f.mensagem = None;
                vai = true;
            }
        });
        if !vai {
            return;
        }
        let nucleo = self.nucleo.clone();
        let id = self.conversa_id;
        let formulario = Arc::clone(&self.formulario);
        self.nucleo.rt().spawn(async move {
            match nucleo.conversas().remover_membro(id, vinculo).await {
                Ok(()) => {
                    formulario.alterar(|f| {
                        f.removendo = None;
                        f.mensagem = Some(MensagemDoPainel::Removido);
                    });
                    carregar_os_membros(&nucleo, id, &formulario);
                }
                Err(erro) => {
                    let texto = mensagens::erro_api(&erro, &nome_do_servidor(&nucleo));
                    formulario.alterar(|f| {
                        f.removendo = None;
                        f.mensagem = Some(MensagemDoPainel::Erro(texto));
                    });
                }
            }
        });
    }

    /// "Sair do grupo" (depois da confirmação): tira o meu vínculo. Sem ele (os participantes não
    /// chegaram, ou eu não estou neles), nada (Kotlin).
    pub fn sair(&self) {
        let eu = *self.nucleo.usuario().borrow();
        let mut vinculo = None;
        self.formulario.alterar(|f| {
            if f.saindo {
                return;
            }
            let CargaDosMembros::Pronta(membros) = &f.carga else {
                return;
            };
            vinculo = eu.and_then(|eu| meu_vinculo(membros, eu));
            if vinculo.is_some() {
                f.saindo = true;
                f.mensagem = None;
            }
        });
        let Some(vinculo) = vinculo else {
            return;
        };
        let nucleo = self.nucleo.clone();
        let id = self.conversa_id;
        let formulario = Arc::clone(&self.formulario);
        let eventos = Arc::clone(&self.eventos);
        self.nucleo.rt().spawn(async move {
            match nucleo.conversas().sair_do_grupo(id, vinculo).await {
                Ok(()) => eventos.enviar(EventoDoPainel::Saiu),
                Err(erro) => {
                    let texto = mensagens::erro_api(&erro, &nome_do_servidor(&nucleo));
                    formulario.alterar(|f| {
                        f.saindo = false;
                        f.mensagem = Some(MensagemDoPainel::Erro(texto));
                    });
                }
            }
        });
    }
}

impl Drop for DadosDoGrupoViewModel {
    fn drop(&mut self) {
        for tarefa in &self.tarefas {
            tarefa.abort();
        }
    }
}

/// Pede os participantes. Só a primeira falha aparece (com o "Tentar de novo"); depois, a lista
/// de antes fica, e o erro vai só ao registro.
fn carregar_os_membros(nucleo: &Nucleo, conversa_id: i64, formulario: &Arc<Estado<Formulario>>) {
    let nucleo = nucleo.clone();
    let formulario = Arc::clone(formulario);
    nucleo.rt().clone().spawn(async move {
        formulario.alterar(|f| {
            if matches!(f.carga, CargaDosMembros::Erro(_)) {
                f.carga = CargaDosMembros::Carregando;
            }
        });
        let resultado = nucleo.conversas().membros_e_criador(conversa_id).await;
        let texto = resultado
            .as_ref()
            .err()
            .map(|erro| mensagens::erro_api(erro, &nome_do_servidor(&nucleo)));
        formulario.alterar(|f| match (resultado, texto) {
            (Ok((membros, criador)), _) => {
                f.carga = CargaDosMembros::Pronta(membros);
                f.criador = criador;
            }
            (Err(_), Some(texto)) if !matches!(f.carga, CargaDosMembros::Pronta(_)) => {
                f.carga = CargaDosMembros::Erro(texto);
            }
            (Err(_), _) => {}
        });
    });
}

/// O WS 40 do grupo (alguém entrou, saiu, foi removido ou mudou o nome): os participantes de novo.
/// Os eventos perdidos (o canal cheio) também pedem de novo.
async fn ouvir_o_socket(
    nucleo: Nucleo,
    conversa_id: i64,
    mut eventos: broadcast::Receiver<EventoSocket>,
    formulario: Arc<Estado<Formulario>>,
) {
    loop {
        match eventos.recv().await {
            Ok(EventoSocket::ConversaAtualizada { conversa_id: id, .. }) if id == conversa_id => {
                carregar_os_membros(&nucleo, conversa_id, &formulario);
            }
            Ok(_) => {}
            Err(RecvError::Lagged(_)) => carregar_os_membros(&nucleo, conversa_id, &formulario),
            Err(RecvError::Closed) => return,
        }
    }
}

/// Junta o grupo na lista, os contatos, o formulário, quem sou eu, a presença e quem está com o
/// grupo aberto (`None` sem o banco), e publica o estado a cada mudança. O grupo que estava na
/// lista e saiu dela manda o [`EventoDoPainel::Sumiu`], uma vez.
#[allow(clippy::too_many_arguments, reason = "as fontes do estado, cada uma no seu canal")]
async fn juntar(
    conversa_id: i64,
    mut conversas: watch::Receiver<Vec<Conversa>>,
    mut contatos: Option<watch::Receiver<Vec<Contato>>>,
    mut formulario: watch::Receiver<Formulario>,
    mut usuario: watch::Receiver<Option<i64>>,
    mut presencas: Option<watch::Receiver<HashMap<i64, PresencaContato>>>,
    mut presentes: Option<watch::Receiver<PorConversa>>,
    estado: Arc<Estado<EstadoDoPainel>>,
    eventos: Arc<Eventos<EventoDoPainel>>,
) {
    let mut visto = false;
    loop {
        let grupo = conversas
            .borrow_and_update()
            .iter()
            .find(|c| c.id == conversa_id)
            .cloned();
        match (&grupo, visto) {
            (Some(_), _) => visto = true,
            (None, true) => {
                visto = false;
                eventos.enviar(EventoDoPainel::Sumiu);
            }
            (None, false) => {}
        }
        let lista = contatos
            .as_mut()
            .map(|c| c.borrow_and_update().clone())
            .unwrap_or_default();
        let eu = *usuario.borrow_and_update();
        let presenca = presencas
            .as_mut()
            .map(|p| p.borrow_and_update().clone())
            .unwrap_or_default();
        let no_grupo = presentes
            .as_mut()
            .and_then(|p| p.borrow_and_update().get(&conversa_id).cloned())
            .unwrap_or_default();
        estado.definir(montar_estado(
            grupo.as_ref(),
            &lista,
            &formulario.borrow_and_update(),
            eu,
            &presenca,
            &no_grupo,
        ));
        let mudou = tokio::select! {
            r = formulario.changed() => r,
            r = conversas.changed() => r,
            r = usuario.changed() => r,
            r = mudanca_de(&mut contatos) => r,
            r = mudanca_de(&mut presencas) => r,
            r = mudanca_de(&mut presentes) => r,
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

    fn membro(vinculo_id: i64, usuario_id: i64, nome: &str) -> MembroConversa {
        MembroConversa {
            vinculo_id,
            usuario_id,
            nome: nome.into(),
            avatar_url: None,
        }
    }

    #[test]
    fn renomear_so_com_o_nome_mudado_e_nao_vazio() {
        let mut f = Formulario {
            nome: "Projeto".into(),
            original: "Projeto".into(),
            ..Formulario::default()
        };
        assert!(!pode_renomear(&f), "sem mudança");
        f.nome = " Projeto  ".into();
        assert!(!pode_renomear(&f), "só os espaços mudaram");
        f.nome = "   ".into();
        assert!(!pode_renomear(&f), "vazio");
        f.nome = "Time".into();
        assert!(pode_renomear(&f));
        f.renomeando = true;
        assert!(!pode_renomear(&f), "salvando");
    }

    #[test]
    fn os_candidatos_sao_os_contatos_de_fora_com_a_busca() {
        let contatos = [
            contato(8, "Bruno Lima", "bruno"),
            contato(9, "Conceição Dias", "conceicao"),
            contato(10, "Carla Ávila", "carla"),
        ];
        let membros = [membro(301, 7, "Ana"), membro(302, 8, "Bruno Lima")];
        let mut f = Formulario {
            adicionando: Some(10),
            ..Formulario::default()
        };
        let lista = candidatos(&contatos, &membros, &f);
        assert_eq!(
            lista,
            [
                CandidatoNaTela {
                    id: 9,
                    nome: "Conceição Dias".into(),
                    adicionando: false
                },
                CandidatoNaTela {
                    id: 10,
                    nome: "Carla Ávila".into(),
                    adicionando: true
                },
            ]
        );
        f.termo = "CONCEICAO".into();
        let ids: Vec<i64> = candidatos(&contatos, &membros, &f).iter().map(|c| c.id).collect();
        assert_eq!(ids, [9], "sem diferenciar acentos");
    }

    #[test]
    fn o_estado_marca_voce_a_bolinha_o_vinculo_e_por_que_a_lista_esta_vazia() {
        let contatos = [contato(8, "Bruno Lima", "bruno")];
        let mut f = Formulario {
            carga: CargaDosMembros::Pronta(vec![membro(301, 7, "Ana"), membro(302, 8, "Bruno Lima")]),
            ..Formulario::default()
        };
        let presencas = HashMap::from([(
            8,
            PresencaContato {
                estado: conversa_modelo::presenca::EstadoPresenca::Ausente,
                visto_em: None,
            },
        )]);
        // O Bruno e eu (de outro aparelho) com o grupo aberto: o "nesta conversa" só no Bruno.
        let presentes = HashSet::from([7, 8]);
        let estado = montar_estado(None, &contatos, &f, Some(7), &presencas, &presentes);
        let nomes: Vec<_> = estado
            .membros
            .iter()
            .map(|m| (m.nome.as_str(), m.voce, m.presenca, m.nesta_conversa))
            .collect();
        assert_eq!(
            nomes,
            [
                ("Ana", true, Presenca::Nenhuma, false),
                ("Bruno Lima", false, Presenca::Ausente, true)
            ]
        );
        assert!(estado.pode_sair);
        assert_eq!(estado.sem_candidatos, Some(SemCandidatos::TodosNoGrupo));
        let ninguem = HashSet::new();
        let estado = montar_estado(None, &contatos, &f, Some(7), &presencas, &ninguem);
        assert!(
            estado.membros.iter().all(|m| !m.nesta_conversa),
            "ninguém com o grupo aberto"
        );
        f.termo = "zé".into();
        let estado = montar_estado(None, &contatos, &f, Some(7), &presencas, &ninguem);
        assert_eq!(estado.sem_candidatos, Some(SemCandidatos::NenhumEncontrado));
        // Sem mim entre os participantes, não há o que tirar.
        let estado = montar_estado(None, &contatos, &f, Some(99), &presencas, &ninguem);
        assert!(!estado.pode_sair);
        // Antes de os participantes chegarem, também não.
        f.carga = CargaDosMembros::Carregando;
        let estado = montar_estado(None, &contatos, &f, Some(7), &presencas, &ninguem);
        assert!(!estado.pode_sair);
        assert!(estado.membros.is_empty());
    }

    #[test]
    fn so_quem_criou_o_grupo_ve_o_remover_nos_outros_um_por_vez() {
        let mut f = Formulario {
            carga: CargaDosMembros::Pronta(vec![
                membro(301, 7, "Ana"),
                membro(302, 8, "Bruno Lima"),
                membro(303, 9, "Carla"),
            ]),
            criador: Some(7),
            ..Formulario::default()
        };
        let botoes = |f: &Formulario, eu: i64| -> Vec<BotaoRemover> {
            montar_estado(None, &[], f, Some(eu), &HashMap::new(), &HashSet::new())
                .membros
                .iter()
                .map(|m| m.remover)
                .collect()
        };
        use BotaoRemover::{Escondido, Livre, Removendo, Travado};
        assert_eq!(
            botoes(&f, 7),
            [Escondido, Livre, Livre],
            "eu criei: nos outros, não no meu"
        );
        assert_eq!(botoes(&f, 8), [Escondido, Escondido, Escondido], "outro criou");
        f.removendo = Some(302);
        assert_eq!(botoes(&f, 7), [Escondido, Removendo, Travado], "um por vez");
        // Quem criou saiu (o servidor não marca ninguém): ninguém remove.
        f.removendo = None;
        f.criador = None;
        assert_eq!(botoes(&f, 7), [Escondido, Escondido, Escondido]);
        assert!(!pode_remover(None, Some(7), 8), "sem saber quem sou eu");
        assert!(!pode_remover(Some(7), Some(7), 7), "eu saio pelo Sair do grupo");
    }

    #[test]
    fn o_remover_aparece_com_a_imagem_ou_o_emoji_e_o_emoji_em_branco_nao_conta() {
        let grupo = Conversa {
            id: 77,
            tipo: conversa_modelo::conversa::TipoConversa::Grupo,
            descricao: Some("Equipe".into()),
            nome: None,
            destinatario_id: None,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: None,
            emoji: None,
            chamada: false,
        };
        let no_painel = |grupo: &Conversa| {
            let estado = montar_estado(
                Some(grupo),
                &[],
                &Formulario::default(),
                Some(7),
                &HashMap::new(),
                &HashSet::new(),
            );
            estado.grupo.map(|g| (g.titulo, g.emoji, g.tem_avatar))
        };
        assert_eq!(no_painel(&grupo), Some(("Equipe".into(), None, false)), "a inicial");
        let em_branco = Conversa {
            emoji: Some("  ".into()),
            ..grupo.clone()
        };
        assert_eq!(no_painel(&em_branco), Some(("Equipe".into(), None, false)));
        let com_emoji = Conversa {
            emoji: Some("🏠".into()),
            ..grupo.clone()
        };
        assert_eq!(no_painel(&com_emoji), Some(("Equipe".into(), Some("🏠".into()), true)));
        // A imagem também tem o que remover.
        let com_imagem = Conversa {
            avatar_url: Some(conversa_modelo::protegido::UrlAssinada::new("/api/anexo/12")),
            ..grupo
        };
        assert_eq!(no_painel(&com_imagem), Some(("Equipe".into(), None, true)));
    }

    #[test]
    fn a_foto_que_eu_pus_so_aparece_enquanto_ela_e_a_imagem_do_grupo() {
        let minha = "ab".repeat(32);
        let outra = "cd".repeat(32);
        let url = |identificador: &str| {
            Some(UrlAssinada::new(format!(
                "https://servidor.test/storage/conversa/conversa/2026-11-14/{identificador}?X-Amz-Signature=x"
            )))
        };
        let grupo = Conversa {
            id: 77,
            tipo: conversa_modelo::conversa::TipoConversa::Grupo,
            descricao: Some("Equipe".into()),
            nome: None,
            destinatario_id: None,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: url(&minha),
            emoji: None,
            chamada: false,
        };
        let jpeg: Arc<[u8]> = Arc::from(&b"jpeg"[..]);
        let formulario = Formulario {
            foto: Some(FotoPosta {
                identificador: minha.clone(),
                jpeg: Arc::clone(&jpeg),
            }),
            ..Formulario::default()
        };
        let foto = |grupo: &Conversa| {
            montar_estado(Some(grupo), &[], &formulario, Some(7), &HashMap::new(), &HashSet::new())
                .grupo
                .and_then(|g| g.foto)
        };
        assert_eq!(foto(&grupo), Some(Arc::clone(&jpeg)), "a que eu pus");
        // Outro membro pôs outra imagem: a minha não fica no lugar dela.
        let de_outro = Conversa {
            avatar_url: url(&outra),
            ..grupo.clone()
        };
        assert_eq!(foto(&de_outro), None);
        // O identificador só no meio do caminho, ou como parte do nome, não vale.
        let parecida = Conversa {
            avatar_url: url(&format!("x{minha}")),
            ..grupo.clone()
        };
        assert_eq!(foto(&parecida), None);
        // O emoji ou o "Remover" tiram a minha.
        let com_emoji = Conversa {
            emoji: Some("🏠".into()),
            ..grupo.clone()
        };
        assert_eq!(foto(&com_emoji), None);
        let sem_avatar = Conversa {
            avatar_url: None,
            ..grupo.clone()
        };
        assert_eq!(foto(&sem_avatar), None);

        // A imagem pelo `avatar_url` (a que o avatar baixa sem a minha): a de qualquer membro,
        // nunca com o emoji, e só com o identificador válido.
        let imagem = |grupo: &Conversa| {
            montar_estado(
                Some(grupo),
                &[],
                &Formulario::default(),
                Some(7),
                &HashMap::new(),
                &HashSet::new(),
            )
            .grupo
            .and_then(|g| g.imagem)
        };
        assert_eq!(imagem(&grupo), Some(minha.clone()));
        assert_eq!(imagem(&de_outro), Some(outra));
        assert_eq!(imagem(&parecida), None);
        assert_eq!(imagem(&com_emoji), None);
        assert_eq!(imagem(&sem_avatar), None);
    }

    #[test]
    fn o_identificador_da_imagem_e_o_fim_do_avatar_url_validado() {
        let id = "0123456789abcdef".repeat(4);
        let url = |caminho: &str| UrlAssinada::new(format!("https://servidor.test/storage/conversa{caminho}"));
        assert_eq!(
            identificador_da_imagem(&url(&format!("/conversa/2026-11-14/{id}?X-Amz-Signature=x"))),
            Some(id.clone())
        );
        assert_eq!(
            identificador_da_imagem(&url(&format!("/{id}"))),
            Some(id.clone()),
            "sem a consulta"
        );
        assert_eq!(identificador_da_imagem(&url(&format!("/{id}#x"))), Some(id.clone()));
        // Só `^[0-9a-f]{64}$` (S45): o resto não vira pedido nem caminho no cache.
        for ruim in [
            format!("/conversa/2026-11-14/{}", id.to_uppercase()),
            format!("/conversa/2026-11-14/{}", &id[1..]),
            format!("/conversa/2026-11-14/{id}0"),
            format!("/conversa/2026-11-14/{id}/"),
            format!("/conversa/2026-11-14/{id}.jpg"),
            format!("/{id}/..%2F..%2Fsegredo"),
            "/conversa/2026-11-14/..".to_owned(),
            String::new(),
        ] {
            assert_eq!(identificador_da_imagem(&url(&ruim)), None, "{ruim}");
        }
    }
}

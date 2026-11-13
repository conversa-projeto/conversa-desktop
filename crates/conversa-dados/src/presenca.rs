//! A presença dos contatos (≈ K `core/data` `PresencaRepositorio.kt`; doc 01 §15).
//!
//! - **O estado de cada um** (2.15, FC-213, PRE-01): a lista `GET /contatos/presenca` a cada
//!   conexão do socket (a ressincronização) e cada WS 60 `{usuario_id, online, estado, visto_em}`.
//!   O servidor só manda quem tem conversa direta comigo, e o meu próprio estado logo depois do
//!   login no socket (é ele que a barra mostra).
//! - **Sem o socket, o meu estado some** (como o `onclose` do web, `769bd7d`): os outros me veem
//!   offline, e a barra também. O dos outros fica até a próxima lista.
//! - **A minha presença** (2.16, FC-215, PRE-02, DSK-34): o WS 63 `{ativo, conversa_id}`, pela
//!   regra do [`MinhaPresenca::de`] com o uso do app (`crate::uso`), **só quando muda** e de novo
//!   a cada login no socket. Só depois do meu WS 60 **nesta** conexão (o `logado` do Kotlin): o
//!   servidor descarta o 63 que chega antes de ele terminar o login (`websocket.ts`: o 63 sem o
//!   usuário da conexão não faz nada), e o 60 vem depois. Sem isso, o servidor me vê ativo, sem
//!   conversa, enquanto o socket está aberto.
//! - **Quem está com a conversa aberta** (2.21, FC-216, PRE-03): o `GET /conversa/presentes` da
//!   conversa que a tela abre (o painel do grupo; o chat, Etapa 3) e cada WS 63 `aberta`. As
//!   conversas pedidas vêm de novo a cada conexão do socket (o 63 de quem saiu com o socket fora
//!   não chega); as que só o 63 trouxe saem, porque o começo delas nunca veio.
//! - **Quem digita e quem grava** (3.17, FC-312, ENV-15, ENV-16): o WS 4 e o WS 5. Não há
//!   "parei": cada aviso vale a expiração (4 s, a `ConfigSincronizacao`, como o web e o Kotlin), e o
//!   aviso seguinte da mesma pessoa a recomeça (o bot avisa a cada 3 s enquanto pensa). O meu não
//!   conta (como o web). Quando chega mensagem numa conversa, quem digitava ou gravava nela
//!   terminou (1.15).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use conversa_modelo::presenca::{EstadoPresenca, MinhaPresenca, PresencaContato};
use conversa_rede::{ConversaApi, RealtimeClient};
use tokio::runtime::Handle;
use tokio::task::{AbortHandle, JoinHandle};

use crate::Estado;
use crate::uso::UsoDoApp;

/// Conversa → os usuários fazendo algo nela (digitando, gravando).
pub type PorConversa = HashMap<i64, HashSet<i64>>;

/// A presença. Clonar é barato (os clones são o mesmo repositório).
#[derive(Clone)]
pub struct PresencaRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    api: ConversaApi,
    /// O usuário da sessão (o login põe; Etapa 2).
    usuario: Arc<Estado<Option<i64>>>,
    presencas: Estado<HashMap<i64, PresencaContato>>,
    digitando: Estado<PorConversa>,
    gravando: Estado<PorConversa>,
    /// Quanto vale cada WS 4 e 5.
    expiracao: Duration,
    /// A expiração de cada aviso de digitando e de gravando. Quem mexe no `digitando` e no
    /// `gravando` segura esta trava, para a expiração velha não apagar o aviso novo.
    expiracoes: Mutex<Expiracoes>,
    presentes: Estado<PorConversa>,
    /// As conversas cujo `GET /conversa/presentes` a tela pediu: a reconexão pede de novo.
    seguidas: Mutex<HashSet<i64>>,
    /// A conexão do socket em que chegou o meu último WS 60: com ela aberta, o servidor já
    /// aceitou o login, e a minha presença pode ir.
    logado_em: Estado<Option<u64>>,
}

/// O aviso de alguém: se é a gravação, a conversa e o usuário.
type Aviso = (bool, i64, i64);

/// As expirações pendentes: cada aviso com o número dele (o que acorda com um número velho não
/// apaga nada) e a tarefa que espera.
#[derive(Default)]
struct Expiracoes {
    ultimo: u64,
    pendentes: HashMap<Aviso, (u64, AbortHandle)>,
}

impl Expiracoes {
    fn cancelar(&mut self, manter: impl Fn(&Aviso) -> bool) {
        self.pendentes.retain(|aviso, (_, tarefa)| {
            let fica = manter(aviso);
            if !fica {
                tarefa.abort();
            }
            fica
        });
    }
}

impl Drop for Interno {
    fn drop(&mut self) {
        trava(&self.expiracoes).cancelar(|_| false);
    }
}

impl PresencaRepositorio {
    /// Sobre o runtime `rt`, onde esperam as expirações dos WS 4 e 5 (cada um vale `expiracao`).
    pub fn new(rt: Handle, api: ConversaApi, usuario: Arc<Estado<Option<i64>>>, expiracao: Duration) -> Self {
        Self {
            interno: Arc::new(Interno {
                rt,
                api,
                usuario,
                presencas: Estado::default(),
                digitando: Estado::default(),
                gravando: Estado::default(),
                expiracao,
                expiracoes: Mutex::default(),
                presentes: Estado::default(),
                seguidas: Mutex::default(),
                logado_em: Estado::default(),
            }),
        }
    }

    /// Conversa → quem está com ela aberta agora (sem mim).
    pub fn presentes(&self) -> &Estado<PorConversa> {
        &self.interno.presentes
    }

    /// `GET /conversa/presentes` de `conversa_id`, que a tela abriu: o começo, que os WS 63
    /// atualizam depois, e a reconexão pede de novo. `false` se falhou (o que havia continua: só
    /// deixa de mostrar quem chegou, como o web).
    pub async fn carregar_presentes(&self, conversa_id: i64) -> bool {
        let eu = self.interno.usuario.atual();
        trava(&self.interno.seguidas).insert(conversa_id);
        match self.interno.api.presentes(conversa_id).await {
            // A sessão que acabou no meio: a resposta é da conta anterior.
            Ok(_) if self.interno.usuario.atual() != eu => false,
            Ok(ids) => {
                let quem: HashSet<i64> = ids.into_iter().filter(|id| Some(*id) != eu).collect();
                self.interno.presentes.alterar(|mapa| {
                    mapa.insert(conversa_id, quem);
                });
                true
            }
            Err(erro) => {
                tracing::info!(
                    conversa_id,
                    "quem está com a conversa aberta não veio: {}",
                    erro.para_registro()
                );
                false
            }
        }
    }

    /// A reconexão do socket: as conversas pedidas vêm de novo, e as que só o WS 63 trouxe saem.
    pub(crate) async fn recarregar_presentes(&self) {
        let seguidas: Vec<i64> = trava(&self.interno.seguidas).iter().copied().collect();
        if self.interno.presentes.atual().keys().any(|id| !seguidas.contains(id)) {
            self.interno
                .presentes
                .alterar(|mapa| mapa.retain(|id, _| seguidas.contains(id)));
        }
        for conversa_id in seguidas {
            self.carregar_presentes(conversa_id).await;
        }
    }

    /// O WS 63 `{conversa_id, usuario_id, aberta}`: alguém abriu (ou deixou) uma conversa de que
    /// participo. O meu (de outro aparelho) não conta: "nesta conversa" é dos outros.
    pub(crate) fn ao_ver_na_conversa(&self, conversa_id: i64, usuario_id: i64, aberta: bool) {
        if self.interno.usuario.atual() == Some(usuario_id) {
            return;
        }
        let ja_esta = self
            .interno
            .presentes
            .atual()
            .get(&conversa_id)
            .is_some_and(|quem| quem.contains(&usuario_id));
        if ja_esta == aberta {
            return;
        }
        self.interno.presentes.alterar(|mapa| {
            let quem = mapa.entry(conversa_id).or_default();
            if aberta {
                quem.insert(usuario_id);
            } else {
                quem.remove(&usuario_id);
            }
        });
    }

    /// Usuário → estado e "visto por último" (quem não está aqui está offline).
    pub fn presencas(&self) -> &Estado<HashMap<i64, PresencaContato>> {
        &self.interno.presencas
    }

    /// Conversa → quem está digitando nela.
    pub fn digitando(&self) -> &Estado<PorConversa> {
        &self.interno.digitando
    }

    /// Conversa → quem está gravando áudio nela.
    pub fn gravando(&self) -> &Estado<PorConversa> {
        &self.interno.gravando
    }

    /// `GET /contatos/presenca`. A lista não traz o meu estado: ele fica como o socket mandou.
    /// `false` se a busca falhou (o que havia continua).
    pub async fn recarregar_online(&self) -> bool {
        let lista = match self.interno.api.contatos_presenca().await {
            Ok(lista) => lista,
            Err(erro) => {
                tracing::info!("a presença não recarregou: {}", erro.para_registro());
                return false;
            }
        };
        let eu = self.interno.usuario.atual();
        self.interno.presencas.alterar(|atual| {
            let meu = eu.and_then(|eu| atual.get(&eu).map(|p| (eu, *p)));
            *atual = lista
                .into_iter()
                .map(|p| {
                    let estado = EstadoPresenca::de(&p.estado).unwrap_or(EstadoPresenca::Offline);
                    (
                        p.usuario_id,
                        PresencaContato {
                            estado,
                            visto_em: p.visto_em,
                        },
                    )
                })
                .collect();
            if let Some((eu, presenca)) = meu {
                atual.insert(eu, presenca);
            }
        });
        true
    }

    /// O WS 60, que chegou na `conexao` do socket: o estado de alguém (o meu também). O `visto_em`
    /// que não é data conta como se não tivesse vindo. O meu diz que o login dessa conexão entrou.
    pub(crate) fn ao_receber_status(
        &self,
        usuario_id: i64,
        online: bool,
        estado: Option<&str>,
        visto_em: Option<&str>,
        conexao: Option<u64>,
    ) {
        let visto = visto_em.and_then(conversa_rede::json::ler_instante);
        self.interno.presencas.alterar(|atual| {
            let novo = PresencaContato::do_status(estado, online, visto, atual.get(&usuario_id));
            atual.insert(usuario_id, novo);
        });
        if self.interno.usuario.atual() == Some(usuario_id) {
            self.interno.logado_em.definir(conexao);
        }
    }

    /// Manda a minha presença pelo `tempo_real`, com o `uso` do app, até o repositório ser solto
    /// (a tarefa só segura os canais). A conexão nova manda de novo, depois do meu 60 nela: é ele
    /// que acorda a tarefa (o número da conexão muda), sem precisar seguir o estado do socket.
    pub(crate) fn enviar_a_minha(&self, rt: &Handle, tempo_real: RealtimeClient, uso: &UsoDoApp) -> JoinHandle<()> {
        let mut logado = self.interno.logado_em.assinar();
        let mut situacao = uso.situacao().assinar();
        let mut parado = uso.parado().assinar();
        rt.spawn(async move {
            // A última mandada e a conexão em que foi (a de outra conexão não vale para esta).
            let mut enviada: Option<(u64, MinhaPresenca)> = None;
            loop {
                let logado_em = *logado.borrow_and_update();
                let agora = MinhaPresenca::de(&situacao.borrow_and_update(), *parado.borrow_and_update());
                let desejada = tempo_real
                    .conexao()
                    .filter(|conexao| logado_em == Some(*conexao))
                    .map(|conexao| (conexao, agora));
                if desejada != enviada {
                    if let Some((_, presenca)) = desejada {
                        tempo_real.enviar_presenca(presenca.ativo, presenca.conversa_id);
                    }
                    enviada = desejada;
                }
                let mudou = tokio::select! {
                    mudou = logado.changed() => mudou,
                    mudou = situacao.changed() => mudou,
                    mudou = parado.changed() => mudou,
                };
                if mudou.is_err() {
                    break;
                }
            }
        })
    }

    /// O socket caiu ou ainda não entrou: o meu estado fica desconhecido até o 60 do próximo login.
    pub(crate) fn esquecer_o_meu(&self) {
        let Some(eu) = self.interno.usuario.atual() else {
            return;
        };
        if self.interno.presencas.atual().contains_key(&eu) {
            self.interno.presencas.alterar(|atual| {
                atual.remove(&eu);
            });
        }
    }

    /// Chegou mensagem nessa conversa: quem digitava ou gravava terminou (como no web), e as
    /// expirações dela param.
    pub fn limpar_digitando(&self, conversa_id: i64) {
        let mut expiracoes = trava(&self.interno.expiracoes);
        expiracoes.cancelar(|&(_, conversa, _)| conversa != conversa_id);
        for mapa in [&self.interno.digitando, &self.interno.gravando] {
            if mapa.atual().contains_key(&conversa_id) {
                mapa.alterar(|m| {
                    m.remove(&conversa_id);
                });
            }
        }
    }

    /// Alguém digitando (`gravacao` falso) ou gravando numa conversa (o WS 4 e o 5): fica até a
    /// expiração, que o aviso seguinte da mesma pessoa recomeça. O meu não conta.
    pub fn marcar(&self, gravacao: bool, conversa_id: i64, usuario_id: i64) {
        if self.interno.usuario.atual() == Some(usuario_id) {
            return;
        }
        let aviso = (gravacao, conversa_id, usuario_id);
        let mut expiracoes = trava(&self.interno.expiracoes);
        let mapa = self.interno.mapa(gravacao);
        let ja_esta = mapa
            .atual()
            .get(&conversa_id)
            .is_some_and(|quem| quem.contains(&usuario_id));
        if !ja_esta {
            mapa.alterar(|m| {
                m.entry(conversa_id).or_default().insert(usuario_id);
            });
        }
        expiracoes.ultimo += 1;
        let numero = expiracoes.ultimo;
        // A tarefa não segura o repositório: solto, ele cancela as que esperam.
        let interno = Arc::downgrade(&self.interno);
        let espera = self.interno.expiracao;
        let tarefa = self.interno.rt.spawn(async move {
            tokio::time::sleep(espera).await;
            expirar(&interno, aviso, numero);
        });
        if let Some((_, antiga)) = expiracoes.pendentes.insert(aviso, (numero, tarefa.abort_handle())) {
            antiga.abort();
        }
    }

    /// Fim da sessão.
    pub fn limpar(&self) {
        self.interno.logado_em.definir(None);
        self.interno.presencas.definir(HashMap::new());
        {
            let mut expiracoes = trava(&self.interno.expiracoes);
            expiracoes.cancelar(|_| false);
            self.interno.digitando.definir(HashMap::new());
            self.interno.gravando.definir(HashMap::new());
        }
        self.interno.presentes.definir(HashMap::new());
        trava(&self.interno.seguidas).clear();
    }
}

impl Interno {
    fn mapa(&self, gravacao: bool) -> &Estado<PorConversa> {
        if gravacao { &self.gravando } else { &self.digitando }
    }
}

/// O aviso `numero` venceu: a pessoa sai do mapa, a não ser que um aviso dela tenha chegado depois
/// (ou a conversa tenha sido limpa, ou a sessão tenha acabado).
fn expirar(interno: &Weak<Interno>, aviso: Aviso, numero: u64) {
    let Some(interno) = interno.upgrade() else {
        return;
    };
    let mut expiracoes = trava(&interno.expiracoes);
    if expiracoes
        .pendentes
        .get(&aviso)
        .is_none_or(|(atual, _)| *atual != numero)
    {
        return;
    }
    expiracoes.pendentes.remove(&aviso);
    let (gravacao, conversa_id, usuario_id) = aviso;
    interno.mapa(gravacao).alterar(|m| {
        if let Some(quem) = m.get_mut(&conversa_id) {
            quem.remove(&usuario_id);
            if quem.is_empty() {
                m.remove(&conversa_id);
            }
        }
    });
}

fn trava<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

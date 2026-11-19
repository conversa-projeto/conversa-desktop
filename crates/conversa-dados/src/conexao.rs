//! Quando o socket do tempo real fica ligado (≈ K `core/data` `tempoReal/ConexaoTempoReal.kt`; doc
//! 07 §3.2; TODO 2.7 e 2.17, FC-205, FC-609): com sessão e com a pessoa no computador, ou com
//! chamada.
//!
//! - **A sessão** (2.7, até a 2.16 no ciclo da sessão): liga com o token de cada sessão nova, depois
//!   de o ciclo pôr o usuário dela (o meu WS 60 chega logo depois do login no socket, e a presença
//!   precisa saber que é o meu), e desliga quando a sessão acaba. O `RealtimeClient` reabre quando o
//!   token muda (o servidor não aceita outro login na mesma conexão). O fim da sessão já fecha o
//!   socket antes de tudo (`crate::fim`): aqui, fechar de novo não muda nada.
//! - **A regra D14** (2.17; doc 08 §2.2, itens 3 e 4; o [`MotivoDoFechamento`]): enquanto o
//!   servidor não tiver o S2/S18, o socket aberto tira o *push* do celular. Ele fecha com o
//!   computador suspenso (a reação aos eventos do sistema, `crate::sistema`), com a sessão do
//!   Windows bloqueada (o uso do app, `crate::uso`) e depois de 10 min sem entrada
//!   ([`UsoDoApp::longe`]), e reabre ao retomar, ao desbloquear e na primeira entrada: a conexão
//!   nova ressincroniza (1.15) e manda a minha presença depois do meu 60 (2.16). Com chamada
//!   ([`ConexaoTempoReal::definir_chamada_ativa`], que o `GerenciadorChamadas` liga, 6.2), fica aberto.
//!   O mesmo motivo sem contar a chamada é a [`ConexaoTempoReal::pessoa_longe`]: com ela longe, a
//!   chamada recebida não toca nem recusa (6.7).
//! - **Com o socket fechado pela regra**, a cada [`ConfigDaConexao::atualizar_a_cada`] (30 s), as
//!   mensagens novas, as chamadas pendentes e as atividades pelo REST
//!   ([`SyncManager::atualizacao_com_o_socket_fechado`]). O aviso das mensagens que chegam assim é
//!   o toast da Etapa 5; até lá, a lista e o registro.
//! - **O primeiro 401** fecha o socket antes de tudo (1.9 e 1.14, o `antes_de_tudo` do
//!   `AvisoDeSessao`): não passa por aqui.
//! - **O socket fora do ar** (2.18, FC-214, GER-02; W `App.vue` e `stores/chat.ts`): ligado (com
//!   sessão e fora da regra) e sem conectar há [`ConfigDaConexao::faixa_depois`] (5 s, como no
//!   web), a faixa "sem conexão em tempo real" ([`ConexaoTempoReal::sem_tempo_real`]), com o
//!   "Tentar agora" ([`ConexaoTempoReal::tentar_agora`]). Enquanto ele não volta, a cada
//!   [`ConfigDaConexao::atualizar_fora_do_ar_a_cada`] (8 s, o `iniciarPolling` do web), as
//!   mensagens novas e as chamadas pendentes ([`SyncManager::atualizacao_periodica`]). O socket
//!   fechado pela regra não é falta de conexão: sem faixa, e a busca é a de 30 s.

use std::sync::{Arc, Weak};
use std::time::Duration;

use conversa_modelo::conexao::MotivoDoFechamento;
use conversa_rede::tempo_real::EstadoConexao;
use conversa_rede::{RealtimeClient, Token};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::Estado;
use crate::sessao::SessaoRepositorio;
use crate::sincronizacao::SyncManager;
use crate::uso::UsoDoApp;

/// Os tempos da conexão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDaConexao {
    /// Com o socket fechado pela regra D14, de quanto em quanto buscar o que chegou (30 s; o doc
    /// 08 §2.2, item 4, pede de 30 a 60 s).
    pub atualizar_a_cada: Duration,
    /// O socket ligado e sem conectar: depois de quanto tempo a faixa aparece (5 s, como no web).
    pub faixa_depois: Duration,
    /// O socket ligado e sem conectar: de quanto em quanto buscar as mensagens novas e as chamadas
    /// pendentes (8 s, como no web).
    pub atualizar_fora_do_ar_a_cada: Duration,
}

impl Default for ConfigDaConexao {
    fn default() -> Self {
        Self {
            atualizar_a_cada: Duration::from_secs(30),
            faixa_depois: Duration::from_secs(5),
            atualizar_fora_do_ar_a_cada: Duration::from_secs(8),
        }
    }
}

/// A decisão do socket. Clonar é barato (os clones são a mesma).
#[derive(Clone)]
pub struct ConexaoTempoReal {
    interno: Arc<Interno>,
}

struct Interno {
    sessao: SessaoRepositorio,
    tempo_real: RealtimeClient,
    chamada_ativa: Estado<bool>,
    suspenso: Estado<bool>,
    fechado_pela_regra: Estado<Option<MotivoDoFechamento>>,
    /// O socket deveria estar aberto agora (com sessão e fora da regra, ou com chamada).
    ligado: Estado<bool>,
    sem_tempo_real: Estado<bool>,
    /// A pessoa longe do computador agora, com chamada ou sem (6.7).
    pessoa_longe: Estado<Option<MotivoDoFechamento>>,
}

/// O que acordou a decisão do socket.
enum Acordou {
    Mudanca,
    Atualizar,
    Fim,
}

/// O que acordou a vigia do socket fora do ar.
enum NoAr {
    Mudanca,
    Faixa,
    Atualizar,
    Fim,
}

impl ConexaoTempoReal {
    pub(crate) fn new(sessao: SessaoRepositorio, tempo_real: RealtimeClient) -> Self {
        Self {
            interno: Arc::new(Interno {
                sessao,
                tempo_real,
                chamada_ativa: Estado::new(false),
                suspenso: Estado::new(false),
                fechado_pela_regra: Estado::new(None),
                ligado: Estado::new(false),
                sem_tempo_real: Estado::new(false),
                pessoa_longe: Estado::new(None),
            }),
        }
    }

    /// A faixa "sem conexão em tempo real" (2.18): o socket devia estar ligado e não conecta há
    /// mais de [`ConfigDaConexao::faixa_depois`]. Fechado pela regra D14 ou sem sessão, `false`.
    pub fn sem_tempo_real(&self) -> &Estado<bool> {
        &self.interno.sem_tempo_real
    }

    /// O "Tentar agora" da faixa: abre o socket já, sem esperar o *backoff* (≈ K `tentarAgora`).
    /// Conectado, não faz nada (não derruba o socket bom); sem o socket ligado (a regra fechou, sem
    /// sessão), o cliente não tem token e também não.
    pub fn tentar_agora(&self) {
        let tempo_real = &self.interno.tempo_real;
        if tempo_real.estado() == EstadoConexao::Conectado {
            return;
        }
        tracing::info!("a faixa pediu para tentar agora");
        tempo_real.reconectar_agora();
    }

    /// Há chamada: o socket fica aberto, mesmo com a pessoa longe (o `GerenciadorChamadas` liga e
    /// desliga, 6.2).
    pub fn definir_chamada_ativa(&self, ativa: bool) {
        self.interno.chamada_ativa.definir(ativa);
    }

    /// Por que a regra D14 fechou o socket agora (`None`: sem sessão, ou ele está ligado). A faixa
    /// "sem conexão em tempo real" fica fora daí (2.18).
    pub fn fechado_pela_regra(&self) -> &Estado<Option<MotivoDoFechamento>> {
        &self.interno.fechado_pela_regra
    }

    /// Por que a pessoa está longe do computador agora (`None`: está nele), pelas mesmas regras da
    /// D14, mas sem contar a chamada: o motivo com que a regra fecharia o socket sem chamada. Com
    /// ela longe, a chamada recebida não toca nem recusa (6.7; E1, o contorno da S44).
    pub fn pessoa_longe(&self) -> &Estado<Option<MotivoDoFechamento>> {
        &self.interno.pessoa_longe
    }

    /// A regra D14 manda no socket agora: há sessão e não há chamada.
    pub(crate) fn regra_vale(&self) -> bool {
        self.interno.sessao.atual().is_some() && !self.interno.chamada_ativa.atual()
    }

    /// O computador vai dormir (`true`) ou voltou. Devolve se estava suspenso antes.
    pub(crate) fn definir_suspenso(&self, suspenso: bool) -> bool {
        let antes = self.interno.suspenso.atual();
        self.interno.suspenso.definir(suspenso);
        antes
    }

    /// Liga as tarefas da conexão, no runtime `rt`, até ela ser solta: a que decide o socket e a
    /// que vigia o socket fora do ar.
    pub(crate) fn iniciar(
        &self,
        rt: &Handle,
        usuario: &Estado<Option<i64>>,
        uso: &UsoDoApp,
        sincronizacao: Option<SyncManager>,
        config: ConfigDaConexao,
    ) -> [JoinHandle<()>; 2] {
        let vigia = rt.spawn(vigiar_o_ar(
            Arc::downgrade(&self.interno),
            self.interno.ligado.assinar(),
            self.interno.tempo_real.assinar_estado(),
            rt.clone(),
            sincronizacao.clone(),
            config,
        ));
        [self.decidir(rt, usuario, uso, sincronizacao, config), vigia]
    }

    /// A decisão do socket: compara o desejado (a sessão, o usuário dela e a regra D14) com o
    /// ligado a cada mudança, e busca pelo REST com ele fechado pela regra.
    fn decidir(
        &self,
        rt: &Handle,
        usuario: &Estado<Option<i64>>,
        uso: &UsoDoApp,
        sincronizacao: Option<SyncManager>,
        config: ConfigDaConexao,
    ) -> JoinHandle<()> {
        let tempo_real = self.interno.tempo_real.clone();
        let mut sessao = self.interno.sessao.assinar();
        let mut usuario = usuario.assinar();
        let mut situacao = uso.situacao().assinar();
        let mut longe = uso.longe().assinar();
        let mut suspenso = self.interno.suspenso.assinar();
        let mut chamada = self.interno.chamada_ativa.assinar();
        let fraco = Arc::downgrade(&self.interno);
        let rt_da_tarefa = rt.clone();
        rt.spawn(async move {
            let mut ligado: Option<Token> = None;
            let mut fechado_antes: Option<MotivoDoFechamento> = None;
            let mut proxima_atualizacao: Option<Instant> = None;
            loop {
                let usuario_pronto = *usuario.borrow_and_update();
                // Só com o usuário da sessão já posto pelo ciclo (o meu 60 vem logo depois do login).
                let token = sessao
                    .borrow_and_update()
                    .as_ref()
                    .filter(|s| usuario_pronto == Some(s.usuario_id))
                    .map(|s| Token::new(s.token.valor()));
                let suspenso_agora = *suspenso.borrow_and_update();
                let bloqueada = situacao.borrow_and_update().sessao_bloqueada;
                let longe_agora = *longe.borrow_and_update();
                let pessoa_longe = MotivoDoFechamento::de(suspenso_agora, bloqueada, longe_agora, false);
                let motivo =
                    MotivoDoFechamento::de(suspenso_agora, bloqueada, longe_agora, *chamada.borrow_and_update());
                let fechado = token.as_ref().and(motivo);
                let desejado = token.filter(|_| motivo.is_none());
                if desejado != ligado {
                    match (&desejado, fechado) {
                        (Some(token), _) => {
                            if fechado_antes.is_some() {
                                tracing::info!("a regra D14 reabre o socket");
                            }
                            tempo_real.conectar(token.clone());
                        }
                        (None, Some(motivo)) => {
                            tracing::info!(motivo = motivo.nome(), "a regra D14 fecha o socket");
                            tempo_real.desconectar();
                        }
                        (None, None) => tempo_real.desconectar(),
                    }
                    ligado = desejado;
                }
                fechado_antes = fechado;
                {
                    let Some(interno) = fraco.upgrade() else { break };
                    interno.fechado_pela_regra.definir(fechado);
                    interno.ligado.definir(ligado.is_some());
                    interno.pessoa_longe.definir(pessoa_longe);
                }
                // A primeira busca é um período depois de fechar: até ali, o que havia chegou pelo
                // socket.
                proxima_atualizacao = match (fechado, proxima_atualizacao) {
                    (None, _) => None,
                    (Some(_), Some(quando)) => Some(quando),
                    (Some(_), None) => Some(Instant::now() + config.atualizar_a_cada),
                };
                let acordou = tokio::select! {
                    mudou = sessao.changed() => Acordou::de(mudou),
                    mudou = usuario.changed() => Acordou::de(mudou),
                    mudou = situacao.changed() => Acordou::de(mudou),
                    mudou = longe.changed() => Acordou::de(mudou),
                    mudou = suspenso.changed() => Acordou::de(mudou),
                    mudou = chamada.changed() => Acordou::de(mudou),
                    () = dormir_ate(proxima_atualizacao), if proxima_atualizacao.is_some() => Acordou::Atualizar,
                };
                match acordou {
                    Acordou::Mudanca => {}
                    Acordou::Atualizar => {
                        proxima_atualizacao = Some(Instant::now() + config.atualizar_a_cada);
                        // À parte: reabrir não espera a busca terminar.
                        if let Some(sincronizacao) = sincronizacao.clone() {
                            rt_da_tarefa.spawn(async move { sincronizacao.atualizacao_com_o_socket_fechado().await });
                        }
                    }
                    Acordou::Fim => break,
                }
            }
        })
    }
}

impl Acordou {
    fn de<E>(mudou: Result<(), E>) -> Self {
        if mudou.is_ok() { Self::Mudanca } else { Self::Fim }
    }
}

impl NoAr {
    fn de<E>(mudou: Result<(), E>) -> Self {
        if mudou.is_ok() { Self::Mudanca } else { Self::Fim }
    }
}

/// O socket ligado e sem conectar (≈ K o segundo `combine` da `ConexaoTempoReal`): a faixa depois
/// de [`ConfigDaConexao::faixa_depois`] e, enquanto ele não volta, a busca a cada
/// [`ConfigDaConexao::atualizar_fora_do_ar_a_cada`] (a primeira, um período depois de cair). Ao
/// conectar, ou ao deixar de estar ligado (a regra D14 fechou, a sessão acabou), a faixa sai e a
/// busca para.
async fn vigiar_o_ar(
    fraco: Weak<Interno>,
    mut ligado: watch::Receiver<bool>,
    mut estado: watch::Receiver<EstadoConexao>,
    rt: Handle,
    sincronizacao: Option<SyncManager>,
    config: ConfigDaConexao,
) {
    let mut fora_desde: Option<Instant> = None;
    let mut proxima_busca: Option<Instant> = None;
    let mut com_faixa = false;
    loop {
        let fora = *ligado.borrow_and_update() && *estado.borrow_and_update() != EstadoConexao::Conectado;
        match (fora, fora_desde) {
            (true, None) => {
                let agora = Instant::now();
                fora_desde = Some(agora);
                proxima_busca = Some(agora + config.atualizar_fora_do_ar_a_cada);
            }
            (false, Some(_)) => {
                fora_desde = None;
                proxima_busca = None;
                if com_faixa {
                    com_faixa = false;
                    let Some(interno) = fraco.upgrade() else { break };
                    tracing::info!("o tempo real voltou: a faixa sai");
                    interno.sem_tempo_real.definir(false);
                }
            }
            _ => {}
        }
        let faixa = fora_desde
            .filter(|_| !com_faixa)
            .map(|desde| desde + config.faixa_depois);
        let acordou = tokio::select! {
            mudou = ligado.changed() => NoAr::de(mudou),
            mudou = estado.changed() => NoAr::de(mudou),
            () = dormir_ate(faixa), if faixa.is_some() => NoAr::Faixa,
            () = dormir_ate(proxima_busca), if proxima_busca.is_some() => NoAr::Atualizar,
        };
        match acordou {
            NoAr::Mudanca => {}
            NoAr::Faixa => {
                com_faixa = true;
                let Some(interno) = fraco.upgrade() else { break };
                tracing::warn!(
                    segundos = config.faixa_depois.as_secs(),
                    "o tempo real está fora do ar: a faixa aparece"
                );
                interno.sem_tempo_real.definir(true);
            }
            NoAr::Atualizar => {
                proxima_busca = Some(Instant::now() + config.atualizar_fora_do_ar_a_cada);
                // À parte: o socket que volta não espera a busca terminar.
                if let Some(sincronizacao) = sincronizacao.clone() {
                    rt.spawn(async move { sincronizacao.atualizacao_periodica().await });
                }
            }
            NoAr::Fim => break,
        }
    }
}

async fn dormir_ate(quando: Option<Instant>) {
    match quando {
        Some(quando) => tokio::time::sleep_until(quando).await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::Segredo;
    use conversa_modelo::sessao::Sessao;
    use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
    use conversa_rede::{AvisoDeSessao, ServerConfig};
    use conversa_testes::SocketFalso;
    use tokio::sync::watch;

    use super::*;
    use crate::uso::ConfigDoUso;

    /// O bastante para um socket que não devia abrir aparecer.
    const UM_TEMPO: Duration = Duration::from_millis(300);

    /// Uma sessão da Ana (a conta 7).
    fn sessao_da_ana() -> Sessao {
        Sessao {
            token: Segredo::new("tok-da-ana".to_string()),
            usuario_id: 7,
            nome: "Ana Souza".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        }
    }

    /// Sem o ciclo da sessão, o teste põe o usuário: a sessão sozinha não liga o socket (o meu 60
    /// chega logo depois do login, e a presença precisa saber que é o meu), o usuário de outra
    /// sessão também não, e o da sessão, quando chega, acorda a decisão e liga.
    #[tokio::test]
    async fn o_socket_espera_o_usuario_da_sessao() {
        let rt = Handle::current();
        let socket = SocketFalso::novo();
        let (_servidor, servidor) = watch::channel(Some(
            ServerConfig::a_partir_de("https://localhost:3000/").expect("endereço"),
        ));
        let tempo_real = RealtimeClient::novo(
            rt.clone(),
            Arc::clone(&socket) as Arc<dyn AbrirSocket>,
            servidor,
            AvisoDeSessao::new(),
            ConfigTempoReal::default(),
        );
        let sessao = SessaoRepositorio::carregar(None, Arc::new(Estado::new(None)), None);
        let usuario = Estado::new(None);
        let uso = UsoDoApp::new(rt.clone(), ConfigDoUso::default());
        let conexao = ConexaoTempoReal::new(sessao.clone(), tempo_real.clone());
        let tarefas = conexao.iniciar(&rt, &usuario, &uso, None, ConfigDaConexao::default());

        sessao.salvar(sessao_da_ana()).await;
        tokio::time::sleep(UM_TEMPO).await;
        assert_eq!(socket.pedidas(), 0, "sem o usuário da sessão, o socket espera");

        usuario.definir(Some(8));
        tokio::time::sleep(UM_TEMPO).await;
        assert_eq!(socket.pedidas(), 0, "com o usuário de outra sessão, também");

        usuario.definir(Some(7));
        let mut aberta = socket.proxima().await;
        assert_eq!(aberta.texto().await, r#"{"tipo":1,"token":"tok-da-ana"}"#);
        assert_eq!(conexao.fechado_pela_regra().atual(), None);

        for tarefa in tarefas {
            tarefa.abort();
        }
        tempo_real.desconectar();
    }
}

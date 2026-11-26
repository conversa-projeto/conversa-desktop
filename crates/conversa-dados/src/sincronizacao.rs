//! A ressincronização (≈ K `core/data` `SyncManager.kt`; doc 01 §6.7; FC-113).
//!
//! O servidor não guarda fila de eventos: o que acontece com o socket fechado se perde. Por isso,
//! a cada (re)conexão, [`SyncManager::ressincronizar`] busca tudo de novo, em paralelo e de forma
//! incremental:
//! 1. `GET /mensagens/novas?desde=<cursor>` e, por conversa, as mensagens depois da última salva;
//! 2. `GET /conversas`;
//! 3. `GET /contatos/presenca` (no [`PresencaRepositorio`]);
//! 4. `GET /atividades/novas`;
//! 5. `GET /chamadas/pendentes`;
//! 6. `GET /usuario/contatos` (uma conta pode ter sido criada ou renomeada com o socket fora).
//!
//! O WS 66 relê os contatos na hora e de novo um pouco depois (S34: o aviso sai antes de a conta
//! nova estar gravada).
//!
//! O WS 2 não traz a conversa e pode chegar repetido: é só um gatilho, com *debounce*. O WS 60 vai
//! direto à presença (2.15), com a conexão em que chegou (o meu diz que o login dela entrou, e a
//! minha presença vai pelo 63, 2.16), e o socket que cai esquece o meu estado. O 4 e o 5 (quem
//! digita e quem grava) vão à presença, com a expiração (3.17). O 67 vai às pastas (3.21 e 3.22:
//! a lista da conversa e as marcas das mensagens; a pasta aberta relê sozinha). O 62 relê a
//! votação, se ela já foi lida (7.15, [`EnquetesRepositorio`]).

use std::collections::{BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_modelo::chamada::ChamadaPendente;
use conversa_rede::dto::{MensagemDto, NovaMensagemDto};
use conversa_rede::json::ler_instante;
use conversa_rede::tempo_real::EstadoConexao;
use conversa_rede::{ConversaApi, EventoSocket, RealtimeClient};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::atividades::AtividadesRepositorio;
use crate::contatos::ContatosRepositorio;
use crate::enquetes::EnquetesRepositorio;
use crate::mapeadores::{conversa_para_entidade, mensagem_para_entidade, so_as_do_servidor};
use crate::no_banco::{Gravacao, no_banco, no_banco_da_conta};
use crate::pastas::PastasRepositorio;
use crate::presenca::PresencaRepositorio;
use crate::uso::UsoDoApp;
use crate::{Estado, Eventos};

/// A chave do cursor do `GET /mensagens/novas` no `sync_estado` (o `ate` da última vez, como veio).
pub const CURSOR_MENSAGENS: &str = "mensagens_novas_ate";

/// Quantas mensagens o `GET /mensagens` traz por vez (o máximo do servidor, §10.4).
const LOTE: u32 = 100;
/// Sem nada salvo da conversa: as últimas (o resto vem quando a conversa abre, Etapa 3).
const LOTE_INICIAL: u32 = 80;
/// Páginas de [`LOTE`] por conversa numa sincronização (mais que isso, a conversa completa ao abrir).
const MAX_PAGINAS: usize = 10;
/// Os ids do WS 3 fora do fluxo de que o app se lembra (respostas de postagem, §10.15).
const MAX_FORA_DO_FLUXO: usize = 200;

/// Os tempos da sincronização.
#[derive(Debug, Clone)]
pub struct ConfigSincronizacao {
    /// O *debounce* do WS 2: a busca sai depois de tanto tempo sem outro (300 ms, como no Kotlin).
    pub espera_do_gatilho: Duration,
    /// O WS 66 relê os contatos na hora e de novo depois de tanto tempo (1 s): o servidor avisa
    /// antes de gravar a conta nova (S34), e a primeira leitura pode não a trazer.
    pub segunda_leitura_dos_contatos: Duration,
    /// Quanto vale cada WS 4 e 5 (digitando, gravando): não há "parei", e o aviso some sozinho
    /// depois de tanto tempo sem outro (4 s, como o web e o Kotlin; 3.17).
    pub expiracao_da_atividade: Duration,
}

impl Default for ConfigSincronizacao {
    fn default() -> Self {
        Self {
            espera_do_gatilho: Duration::from_millis(300),
            segunda_leitura_dos_contatos: Duration::from_secs(1),
            expiracao_da_atividade: Duration::from_secs(4),
        }
    }
}

/// Resposta de outra pessoa numa postagem (WS 64): a notificação diz quem respondeu (FC-610).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RespostaDePostagem {
    pub conversa_id: i64,
    pub postagem_id: i64,
    pub usuario_id: i64,
}

/// Mantém o banco local em dia com o servidor. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct SyncManager {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    api: ConversaApi,
    tempo_real: RealtimeClient,
    banco: Arc<Banco>,
    /// O usuário da sessão (o login põe; Etapa 2).
    usuario: Arc<Estado<Option<i64>>>,
    presenca: PresencaRepositorio,
    contatos: ContatosRepositorio,
    atividades: AtividadesRepositorio,
    /// As pastas das conversas diretas já lidas (3.21): o WS 67 e a ressincronização releem.
    pastas: PastasRepositorio,
    /// As votações já lidas (7.15): o WS 62 relê.
    enquetes: EnquetesRepositorio,
    config: ConfigSincronizacao,
    /// Uma sincronização de mensagens por vez (a completa, a do WS 2 e a do WS 3: S3, S47).
    trava: tokio::sync::Mutex<()>,
    chamadas_pendentes: Estado<Option<Vec<ChamadaPendente>>>,
    novas_de_outros: Eventos<BTreeSet<i64>>,
    respostas_de_postagem: Eventos<RespostaDePostagem>,
    /// Ids do WS 3 que não estão no fluxo (respostas de postagem): já procurados uma vez, não
    /// disparam outra busca a cada status.
    fora_do_fluxo: Mutex<VecDeque<i64>>,
    /// O WS 2: cabe um só (os outros que chegam juntos se somam a ele).
    gatilho: mpsc::Sender<()>,
    espera_gatilho: Mutex<Option<mpsc::Receiver<()>>>,
    iniciado: AtomicBool,
    /// A minha presença já vai pelo 63 (2.16).
    enviando_a_presenca: AtomicBool,
    tarefas: Mutex<Vec<JoinHandle<()>>>,
    /// A segunda leitura dos contatos depois do WS 66 (S34): uma só, e o 66 seguinte a troca.
    segunda_leitura: Mutex<Option<JoinHandle<()>>>,
}

impl Drop for Interno {
    fn drop(&mut self) {
        for tarefa in self.tarefas.get_mut().unwrap_or_else(PoisonError::into_inner).drain(..) {
            tarefa.abort();
        }
        if let Some(tarefa) = self
            .segunda_leitura
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            tarefa.abort();
        }
    }
}

/// Trava sem pânico: um pânico em outra thread com a trava na mão não apaga o que ela guarda.
fn trava<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl SyncManager {
    /// Monta sobre o runtime do núcleo. Nada roda até o [`iniciar`](Self::iniciar).
    pub fn novo(
        rt: Handle,
        api: ConversaApi,
        tempo_real: RealtimeClient,
        banco: Arc<Banco>,
        usuario: Arc<Estado<Option<i64>>>,
        config: ConfigSincronizacao,
    ) -> Self {
        let (gatilho, espera) = mpsc::channel(1);
        Self {
            interno: Arc::new(Interno {
                presenca: PresencaRepositorio::new(
                    rt.clone(),
                    api.clone(),
                    Arc::clone(&usuario),
                    config.expiracao_da_atividade,
                ),
                contatos: ContatosRepositorio::new(api.clone(), Arc::clone(&banco), Arc::clone(&usuario)),
                atividades: AtividadesRepositorio::new(api.clone()),
                pastas: PastasRepositorio::new(api.clone(), Arc::clone(&banco)),
                enquetes: EnquetesRepositorio::new(api.clone()),
                rt,
                api,
                tempo_real,
                banco,
                usuario,
                config,
                trava: tokio::sync::Mutex::new(()),
                chamadas_pendentes: Estado::new(None),
                novas_de_outros: Eventos::new(),
                respostas_de_postagem: Eventos::new(),
                fora_do_fluxo: Mutex::new(VecDeque::new()),
                gatilho,
                espera_gatilho: Mutex::new(Some(espera)),
                iniciado: AtomicBool::new(false),
                enviando_a_presenca: AtomicBool::new(false),
                tarefas: Mutex::new(Vec::new()),
                segunda_leitura: Mutex::new(None),
            }),
        }
    }

    /// Manda a minha presença pelo WS 63 com o `uso` do app (2.16, `crate::presenca`): só quando
    /// muda e de novo a cada login no socket. O núcleo liga com o uso dele; chamar de novo não faz
    /// nada.
    pub fn enviar_a_minha_presenca(&self, uso: &UsoDoApp) {
        if self.interno.enviando_a_presenca.swap(true, Ordering::SeqCst) {
            return;
        }
        let tarefa = self
            .interno
            .presenca
            .enviar_a_minha(&self.interno.rt, self.interno.tempo_real.clone(), uso);
        trava(&self.interno.tarefas).push(tarefa);
    }

    pub fn presenca(&self) -> &PresencaRepositorio {
        &self.interno.presenca
    }

    pub fn contatos(&self) -> &ContatosRepositorio {
        &self.interno.contatos
    }

    /// O contador da aba Atividades (8.1).
    pub fn atividades(&self) -> &AtividadesRepositorio {
        &self.interno.atividades
    }

    /// As pastas de mensagens das conversas diretas (3.21).
    pub fn pastas(&self) -> &PastasRepositorio {
        &self.interno.pastas
    }

    /// As votações dos grupos (7.15 e 7.16).
    pub fn enquetes(&self) -> &EnquetesRepositorio {
        &self.interno.enquetes
    }

    /// As chamadas tocando para o usuário, a cada sincronização (avisa mesmo quando a lista é a
    /// mesma, como o `SharedFlow` do Kotlin); `None` antes da primeira. Quem consome é o
    /// gerenciador de chamadas (Etapa 6).
    pub fn chamadas_pendentes(&self) -> &Estado<Option<Vec<ChamadaPendente>>> {
        &self.interno.chamadas_pendentes
    }

    /// As conversas que acabaram de receber mensagens de outras pessoas ainda não lidas
    /// (NOT-01/NOT-02). Avisa depois de atualizar a lista, para o contador já estar certo.
    pub fn novas_de_outros(&self) -> &Eventos<BTreeSet<i64>> {
        &self.interno.novas_de_outros
    }

    /// Respostas de outras pessoas nas postagens (WS 64, FC-610). Elas não ficam no banco no
    /// fluxo, então não passam por [`novas_de_outros`](Self::novas_de_outros).
    pub fn respostas_de_postagem(&self) -> &Eventos<RespostaDePostagem> {
        &self.interno.respostas_de_postagem
    }

    /// Liga as tarefas: a ressincronização a cada conexão (também se já está conectado), o
    /// *debounce* do WS 2, os eventos do socket e a lista de contatos do banco, de novo a cada
    /// troca de sessão (sem o próprio usuário, 2.8). Chamar de novo não faz nada.
    pub fn iniciar(&self) {
        if self.interno.iniciado.swap(true, Ordering::SeqCst) {
            return;
        }
        let fraco = Arc::downgrade(&self.interno);
        let mut tarefas = Vec::with_capacity(4);

        let mut usuario = self.interno.usuario.assinar();
        usuario.mark_changed();
        tarefas.push(self.interno.rt.spawn({
            let fraco = Weak::clone(&fraco);
            async move {
                while usuario.changed().await.is_ok() {
                    let Some(sync) = SyncManager::de(&fraco) else { break };
                    sync.interno.contatos.carregar().await;
                }
            }
        }));

        let mut estado = self.interno.tempo_real.assinar_estado();
        estado.mark_changed();
        tarefas.push(self.interno.rt.spawn({
            let fraco = Weak::clone(&fraco);
            async move {
                while estado.changed().await.is_ok() {
                    let Some(sync) = SyncManager::de(&fraco) else { break };
                    // Lido logo antes de esquecer: o 60 do novo login só vem depois do `Conectado`.
                    if *estado.borrow_and_update() != EstadoConexao::Conectado {
                        // Sem o socket, os outros me veem offline (o `onclose` do web).
                        sync.interno.presenca.esquecer_o_meu();
                        continue;
                    }
                    sync.ressincronizar().await;
                }
            }
        }));

        if let Some(mut espera) = trava(&self.interno.espera_gatilho).take() {
            let pausa = self.interno.config.espera_do_gatilho;
            tarefas.push(self.interno.rt.spawn({
                let fraco = Weak::clone(&fraco);
                async move {
                    while espera.recv().await.is_some() {
                        // *Debounce*: a busca sai depois da pausa sem outro WS 2.
                        loop {
                            match tokio::time::timeout(pausa, espera.recv()).await {
                                Ok(Some(())) => continue,
                                Ok(None) => return,
                                Err(_) => break,
                            }
                        }
                        let Some(sync) = SyncManager::de(&fraco) else { break };
                        sync.sincronizar_mensagens_novas().await;
                    }
                }
            }));
        }

        let mut eventos = self.interno.tempo_real.assinar();
        tarefas.push(self.interno.rt.spawn(async move {
            loop {
                let evento = eventos.recv().await;
                let Some(sync) = SyncManager::de(&fraco) else { break };
                match evento {
                    Ok(evento) => sync.tratar_evento(evento),
                    Err(RecvError::Lagged(perdidos)) => {
                        // Eventos perdidos na fila: como se o socket tivesse caído.
                        tracing::warn!(perdidos, "a sincronização perdeu eventos do socket: ressincronizando");
                        let rt = sync.interno.rt.clone();
                        rt.spawn(async move { sync.ressincronizar().await });
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        }));
        trava(&self.interno.tarefas).extend(tarefas);
    }

    fn de(fraco: &Weak<Interno>) -> Option<SyncManager> {
        fraco.upgrade().map(|interno| SyncManager { interno })
    }

    /// A segunda leitura dos contatos depois do WS 66 (S34, doc 08): o servidor avisa de dentro da
    /// transação que grava a conta, e a leitura da hora pode chegar antes da gravação. O 66 seguinte
    /// troca a que estava esperando (uma rajada vira uma leitura só no fim), e a sessão que mudou no
    /// meio não lê.
    fn agendar_a_segunda_leitura_dos_contatos(&self) {
        let fraco = Arc::downgrade(&self.interno);
        let espera = self.interno.config.segunda_leitura_dos_contatos;
        let eu = self.interno.usuario.atual();
        let tarefa = self.interno.rt.spawn(async move {
            tokio::time::sleep(espera).await;
            let Some(sync) = SyncManager::de(&fraco) else { return };
            if eu.is_some() && sync.interno.usuario.atual() == eu {
                sync.interno.contatos.atualizar().await;
            }
        });
        if let Some(anterior) = trava(&self.interno.segunda_leitura).replace(tarefa) {
            anterior.abort();
        }
    }

    /// Sincronização completa (reconexão, desbloqueio, volta da suspensão). Uma por vez.
    pub async fn ressincronizar(&self) {
        let inicio = std::time::Instant::now();
        tracing::debug!("sincronização completa: começando");
        let _vez = self.interno.trava.lock().await;
        tokio::join!(
            self.sincronizar_mensagens_novas_travado(),
            self.sincronizar_conversas(),
            self.interno.presenca.recarregar_online(),
            self.interno.presenca.recarregar_presentes(),
            self.interno.atividades.atualizar_novas(),
            self.sincronizar_chamadas_pendentes(),
            self.interno.contatos.atualizar(),
            self.interno.pastas.recarregar_lidas(),
        );
        tracing::info!(ms = inicio.elapsed().as_millis() as u64, "sincronização completa");
    }

    /// `GET /conversas` → troca a lista local (quem não veio saiu). `false` se falhou, ou se a
    /// conta saiu enquanto a lista vinha (ela não volta ao disco).
    pub async fn sincronizar_conversas(&self) -> bool {
        let geracao = self.interno.banco.geracao();
        let lista = match self.interno.api.conversas().await {
            Ok(lista) => lista,
            Err(erro) => {
                tracing::warn!("as conversas não sincronizaram: {}", erro.para_registro());
                return false;
            }
        };
        let quantas = lista.len();
        let entidades: Vec<_> = lista.into_iter().map(conversa_para_entidade).collect();
        let gravou = no_banco_da_conta(&self.interno.banco, geracao, "conversas", move |banco| {
            banco.substituir_conversas(&entidades)
        })
        .await;
        tracing::debug!(quantas, "conversas");
        matches!(gravou, Gravacao::Feita(()))
    }

    /// Atualização periódica enquanto o socket está fora do ar (2.18, FC-214; o `iniciarPolling`
    /// do web): mensagens novas e chamadas pendentes. Quem chama é a `ConexaoTempoReal`, a cada
    /// 8 s, só com o socket ligado e sem conectar.
    pub async fn atualizacao_periodica(&self) {
        tracing::debug!("atualização periódica (tempo real fora do ar)");
        self.sincronizar_mensagens_novas().await;
        self.sincronizar_chamadas_pendentes().await;
    }

    /// A busca com o socket fechado pela regra D14 (2.17, FC-609; doc 08 §2.2, item 4): as
    /// mensagens novas, as chamadas pendentes e as atividades pelo REST. Quem chama é a
    /// `ConexaoTempoReal`, a cada 30 s; reabrir o socket ressincroniza tudo.
    pub async fn atualizacao_com_o_socket_fechado(&self) {
        tracing::debug!("atualização com o socket fechado pela regra D14");
        tokio::join!(
            self.sincronizar_mensagens_novas(),
            self.sincronizar_chamadas_pendentes(),
            self.interno.atividades.atualizar_novas(),
        );
    }

    /// Fim da sessão: zera o que fica só na memória (o banco é limpo à parte).
    pub fn limpar(&self) {
        self.interno.atividades.limpar();
        self.interno.pastas.limpar();
        self.interno.enquetes.limpar();
        self.interno.presenca.limpar();
        self.interno.chamadas_pendentes.definir(None);
        trava(&self.interno.fora_do_fluxo).clear();
    }

    async fn sincronizar_mensagens_novas(&self) {
        let _vez = self.interno.trava.lock().await;
        self.sincronizar_mensagens_novas_travado().await;
    }

    /// A geração do banco fica anotada antes de tudo: o que chega depois de a conta sair não é
    /// gravado (nem as mensagens, nem o cursor) e não vira aviso.
    async fn sincronizar_mensagens_novas_travado(&self) {
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let Some(desde) = no_banco(banco, "cursor", |b| b.ler_estado(CURSOR_MENSAGENS)).await else {
            return;
        };
        let desde = desde.unwrap_or_default();
        let novas = match self.interno.api.mensagens_novas(&desde).await {
            Ok(novas) => novas,
            Err(erro) => {
                tracing::warn!("mensagens/novas falhou: {}", erro.para_registro());
                return;
            }
        };
        if novas.is_empty() {
            return;
        }
        let conversas: Vec<String> = novas.iter().map(|n| n.conversa_id.to_string()).collect();
        tracing::info!(quantas = novas.len(), conversas = %conversas.join(", "), "mensagens novas");

        let mut com_novas_de_outros = BTreeSet::new();
        let mut todas_salvas = true;
        for nova in &novas {
            if banco.geracao() != geracao {
                break;
            }
            match self.buscar_seguintes(nova.conversa_id, geracao).await {
                Some(true) => {
                    com_novas_de_outros.insert(nova.conversa_id);
                }
                Some(false) => {}
                None => todas_salvas = false,
            }
            // Mensagem nova na conversa: quem estava digitando terminou (como no web).
            self.interno.presenca.limpar_digitando(nova.conversa_id);
        }
        if banco.geracao() != geracao {
            tracing::info!("a conta saiu enquanto as mensagens novas vinham: elas ficam de fora");
            return;
        }
        if todas_salvas {
            self.avancar_cursor(&desde, &novas, geracao).await;
        } else {
            tracing::info!("o cursor das mensagens novas fica: alguma conversa não chegou inteira");
        }
        self.sincronizar_conversas().await;
        if !com_novas_de_outros.is_empty() {
            tracing::debug!(conversas = ?com_novas_de_outros, "para avisar (de outras pessoas, não lidas)");
            self.interno.novas_de_outros.enviar(com_novas_de_outros);
        }
    }

    /// O cursor vira o maior `ate`, guardado como veio (§10.10), e nunca volta: um `ate` que não
    /// é data ou que não passa do de agora não muda nada.
    async fn avancar_cursor(&self, desde: &str, novas: &[NovaMensagemDto], geracao: u64) {
        let Some((instante, ate)) = novas
            .iter()
            .filter_map(|n| ler_instante(&n.ate).map(|i| (i, n.ate.clone())))
            .max_by_key(|(instante, _)| *instante)
        else {
            tracing::warn!("mensagens/novas sem um `ate` legível: o cursor fica");
            return;
        };
        if ler_instante(desde).is_some_and(|atual| instante <= atual) {
            return;
        }
        no_banco_da_conta(&self.interno.banco, geracao, "cursor", move |banco| {
            banco.gravar_estado(CURSOR_MENSAGENS, &ate)
        })
        .await;
    }

    /// As mensagens depois da última salva da conversa (ou as [`LOTE_INICIAL`] últimas, se não há
    /// nenhuma), de [`LOTE`] em [`LOTE`]. `Some(true)` se chegou alguma de outra pessoa ainda não
    /// lida; `None` se alguma busca ou gravação falhou, ou se a conta saiu (a `geracao`, anotada
    /// antes de pedir).
    async fn buscar_seguintes(&self, conversa_id: i64, geracao: u64) -> Option<bool> {
        let banco = &self.interno.banco;
        let ultima = no_banco(banco, "última salva", move |b| b.ultima_salva(conversa_id)).await?;
        let eu = self.interno.usuario.atual();
        let de_outro_nao_lida = |m: &MensagemDto, depois_de: Option<i64>| {
            Some(m.remetente_id) != eu && !m.visualizada && depois_de.is_none_or(|u| m.id > u)
        };
        let Some(ultima) = ultima else {
            let lista = self.buscar(conversa_id, 0, LOTE_INICIAL, 0).await?;
            let tem = lista.iter().any(|m| de_outro_nao_lida(m, None));
            self.salvar(lista, geracao).await?;
            return Some(tem);
        };
        let mut referencia = ultima;
        let mut tem = false;
        for _ in 0..MAX_PAGINAS {
            let lista = self.buscar(conversa_id, referencia, 0, LOTE).await?;
            // A referência vem junto: a página cheia (100) pode ter mais depois.
            let cheia = lista.len() >= LOTE as usize;
            let maior = lista.iter().map(|m| m.id).max();
            tem |= lista.iter().any(|m| de_outro_nao_lida(m, Some(ultima)));
            self.salvar(lista, geracao).await?;
            match maior {
                Some(maior) if cheia && maior > referencia => referencia = maior,
                _ => return Some(tem),
            }
        }
        tracing::info!(conversa_id, "a conversa tem mais mensagens novas: o resto vem ao abrir");
        Some(tem)
    }

    async fn buscar(
        &self,
        conversa_id: i64,
        referencia: i64,
        previas: u32,
        seguintes: u32,
    ) -> Option<Vec<MensagemDto>> {
        match self
            .interno
            .api
            .mensagens(conversa_id, referencia, previas, seguintes)
            .await
        {
            // A com o id ≤ 0 nem conta como nova (o toast e o som): não vai ao banco.
            Ok(lista) => Some(so_as_do_servidor(lista)),
            Err(erro) => {
                tracing::warn!(conversa_id, "as mensagens não vieram: {}", erro.para_registro());
                None
            }
        }
    }

    /// Grava as mensagens que chegaram, só na `geracao` em que foram pedidas. `None` se o banco
    /// falhou ou se a conta saiu.
    async fn salvar(&self, lista: Vec<MensagemDto>, geracao: u64) -> Option<()> {
        if lista.is_empty() {
            return Some(());
        }
        let completas: Vec<_> = lista.into_iter().filter_map(mensagem_para_entidade).collect();
        match no_banco_da_conta(&self.interno.banco, geracao, "mensagens", move |banco| {
            banco.salvar_completas(&completas)
        })
        .await
        {
            Gravacao::Feita(()) => Some(()),
            Gravacao::DeOutraConta | Gravacao::Falhou => None,
        }
    }

    async fn sincronizar_chamadas_pendentes(&self) {
        match self.interno.api.chamadas_pendentes().await {
            Ok(lista) => {
                let lista: Vec<_> = lista.into_iter().map(|c| c.para_modelo()).collect();
                tracing::debug!(quantas = lista.len(), "chamadas pendentes");
                self.interno.chamadas_pendentes.alterar(|atual| *atual = Some(lista));
            }
            Err(erro) => tracing::info!("as chamadas pendentes não vieram: {}", erro.para_registro()),
        }
    }

    /// Relê uma mensagem do servidor, só se ela está no banco local (o 7 não traz o nome de quem
    /// reagiu; o 8 e o 65 mudam a confirmação; o 64, a contagem das respostas).
    async fn reler(&self, conversa_id: i64, mensagem_id: i64) {
        // O id ≤ 0 é o da minha ainda saindo (`-39`): o servidor não tem o que reler.
        if mensagem_id <= 0 {
            return;
        }
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let existe = no_banco(banco, "mensagem", move |b| b.mensagem(mensagem_id)).await;
        if !matches!(existe, Some(Some(_))) {
            return;
        }
        if let Some(lista) = self.buscar(conversa_id, mensagem_id, 0, 0).await {
            self.salvar(lista.into_iter().filter(|m| m.id == mensagem_id).collect(), geracao)
                .await;
        }
    }

    fn tratar_evento(&self, evento: EventoSocket) {
        let sync = self.clone();
        match evento {
            // 2: o gatilho (os que chegam juntos viram uma busca só).
            EventoSocket::NovaMensagem { .. } => {
                let _ = self.interno.gatilho.try_send(());
            }
            EventoSocket::NovaAtividade => {
                self.interno
                    .rt
                    .spawn(async move { sync.interno.atividades.ao_receber_aviso().await });
            }
            EventoSocket::ConversaAtualizada { .. } => {
                self.interno.rt.spawn(async move {
                    sync.sincronizar_conversas().await;
                });
            }
            EventoSocket::StatusMensagens { conversa_id, mensagens } => {
                self.interno
                    .rt
                    .spawn(async move { sync.atualizar_status(conversa_id, mensagens).await });
            }
            EventoSocket::Reacao {
                conversa_id,
                mensagem_id,
                ..
            }
            | EventoSocket::ConfirmacaoLeitura {
                conversa_id,
                mensagem_id,
                ..
            }
            | EventoSocket::ConfirmacaoPedida {
                conversa_id,
                mensagem_id,
            } => {
                self.interno
                    .rt
                    .spawn(async move { sync.reler(conversa_id, mensagem_id).await });
            }
            // 64: resposta nova numa postagem — relê a postagem (contagem e últimas) e a lista.
            EventoSocket::PostagemAtualizada {
                conversa_id,
                postagem_id,
                usuario_id,
            } => {
                self.interno.rt.spawn(async move {
                    sync.reler(conversa_id, postagem_id).await;
                    sync.sincronizar_conversas().await;
                    // A minha resposta (de outro aparelho) não avisa, como no web.
                    if sync.interno.usuario.atual() != Some(usuario_id) {
                        sync.interno.respostas_de_postagem.enviar(RespostaDePostagem {
                            conversa_id,
                            postagem_id,
                            usuario_id,
                        });
                    }
                });
            }
            // 66: uma conta foi criada, renomeada ou excluída (servidor `ac710eb`). Na hora e de
            // novo um pouco depois (S34).
            EventoSocket::ContatosAtualizados => {
                self.interno.rt.spawn(async move {
                    sync.interno.contatos.atualizar().await;
                });
                self.agendar_a_segunda_leitura_dos_contatos();
            }
            // 60: o estado de alguém (2.15); o meu chega logo depois do login no socket.
            EventoSocket::StatusUsuario {
                usuario_id,
                online,
                estado,
                visto_em,
            } => {
                // A conexão de agora: o evento acabou de chegar por ela.
                let conexao = self.interno.tempo_real.conexao();
                self.interno.presenca.ao_receber_status(
                    usuario_id,
                    online,
                    estado.as_deref(),
                    visto_em.as_deref(),
                    conexao,
                );
            }
            // 63: alguém abriu ou deixou uma conversa de que participo (2.21).
            EventoSocket::PresencaConversa {
                conversa_id,
                usuario_id,
                aberta,
            } => self
                .interno
                .presenca
                .ao_ver_na_conversa(conversa_id, usuario_id, aberta),
            // 4 e 5: alguém (ou um bot, a cada 3 s enquanto pensa) digitando ou gravando, até a
            // expiração ou a próxima mensagem da conversa (3.17).
            EventoSocket::Digitando {
                conversa_id,
                usuario_id,
            } => self.interno.presenca.marcar(false, conversa_id, usuario_id),
            EventoSocket::GravandoAudio {
                conversa_id,
                usuario_id,
            } => self.interno.presenca.marcar(true, conversa_id, usuario_id),
            // 67: mexeram numa pasta da conversa (3.21, 3.22). Relê a lista da conversa lida, e o
            // `incluir`/`tirar` muda as marcas das mensagens (`crate::pastas`, a S32).
            EventoSocket::PastasAtualizadas {
                conversa_id,
                pasta_id,
                mensagens,
                acao,
            } => {
                self.interno.rt.spawn(async move {
                    sync.interno
                        .pastas
                        .ao_aviso(conversa_id, pasta_id, &mensagens, acao)
                        .await;
                });
            }
            // 62: alguém votou, tirou o voto, encerrou ou mudou a data final de uma votação (7.15).
            // Relê só a que já foi lida (W `aoAtualizar`).
            EventoSocket::EnqueteAtualizada { enquete_id, .. } => {
                self.interno.rt.spawn(async move {
                    sync.interno.enquetes.ao_atualizar(enquete_id).await;
                });
            }
            // Os de chamada (51–57) não passam por aqui: a fonte única deles é o
            // `GerenciadorChamadas` (6.2), que assina o socket por conta própria.
            _ => {}
        }
    }

    /// WS 3: mudou o status de mensagens da conversa.
    async fn atualizar_status(&self, conversa_id: i64, mut mensagens: Vec<i64>) {
        // O id ≤ 0 não é do servidor (o da minha ainda saindo, `-39`): o status dele não marca a
        // otimista como vista nem como oculta (7.5).
        mensagens.retain(|&id| id > 0);
        if mensagens.is_empty() {
            return;
        }
        let geracao = self.interno.banco.geracao();
        // Id que ainda não está no banco: mensagem nova que chegou sem WS 2 — o resumo de chamada
        // (tipo 6), que só gera WS 3 (§9.8). Busca o que falta.
        let faltando = self.ausentes(&mensagens).await;
        let faltando: Vec<i64> = {
            let fora = trava(&self.interno.fora_do_fluxo);
            faltando.into_iter().filter(|id| !fora.contains(id)).collect()
        };
        if !faltando.is_empty() {
            {
                let _vez = self.interno.trava.lock().await;
                self.buscar_seguintes(conversa_id, geracao).await;
            }
            // O que continua faltando não está no fluxo (resposta de postagem): não procurar de novo.
            let ainda = self.ausentes(&faltando).await;
            self.lembrar_fora_do_fluxo(ainda);
        }
        match self.interno.api.status_mensagens(conversa_id, &mensagens).await {
            Ok(lista) => {
                if let Some(eu) = self.interno.usuario.atual() {
                    no_banco_da_conta(&self.interno.banco, geracao, "status", move |banco| {
                        for s in lista.iter().filter(|s| s.mensagem_id > 0) {
                            // O status desta rota é o agregado de todos: só vale nas minhas
                            // mensagens (§10.5). O oculto vale em todas.
                            banco.atualizar_status_da_minha(
                                s.mensagem_id,
                                eu,
                                s.recebida,
                                s.visualizada,
                                s.reproduzida,
                            )?;
                            banco.atualizar_oculta(s.mensagem_id, s.excluida_em)?;
                        }
                        Ok(())
                    })
                    .await;
                }
            }
            Err(erro) => tracing::info!(conversa_id, "o status não veio: {}", erro.para_registro()),
        }
        self.sincronizar_conversas().await;
    }

    fn lembrar_fora_do_fluxo(&self, ids: Vec<i64>) {
        let mut fora = trava(&self.interno.fora_do_fluxo);
        for id in ids {
            fora.push_back(id);
            while fora.len() > MAX_FORA_DO_FLUXO {
                fora.pop_front();
            }
        }
    }

    /// Os ids que não estão no banco local (`[]` se o banco falhou: nada a buscar).
    async fn ausentes(&self, ids: &[i64]) -> Vec<i64> {
        let ids = ids.to_vec();
        no_banco(&self.interno.banco, "mensagens", move |banco| {
            let mut ausentes = Vec::new();
            for id in ids {
                if banco.mensagem(id)?.is_none() {
                    ausentes.push(id);
                }
            }
            Ok(ausentes)
        })
        .await
        .unwrap_or_default()
    }
}

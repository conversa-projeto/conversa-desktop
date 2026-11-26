//! A chamada recebida na tela (TODO 6.7, FC-706, CHA-03, NOT-05): o gerenciador do núcleo com o
//! toque de verdade (o `ToqueDoComputador`) sobre o `LacoFalso` (nada toca), o piscar falso (nada
//! pisca na barra de quem roda o teste), o serviço de toasts do app sobre o "Windows" falso
//! (nenhum toast de verdade) e o servidor e o socket falsos (nenhuma chamada de verdade).
//!
//! - o 51 busca os dados e abre a janela própria **no topo**, **sem dona** e **sem roubar o
//!   teclado**, com "<nome> está ligando..." e o tipo; o toast sai com "Atender" e "Recusar", o
//!   toque toca em laço e o botão da principal pisca sem parar;
//! - na de vídeo, o "Atender só assistindo" aparece (e a janela cresce para ele);
//! - "Recusar" (da janela) manda **um** `recusar` e fecha tudo: a janela, o toast, o toque e o
//!   piscar; "Atender" (do toast) entra e fecha tudo do mesmo jeito;
//! - 6.8 (FC-707): o "Recusar" é **um** pedido só, mesmo com dois cliques na janela, dois toques no
//!   toast ou os dois juntos;
//! - o "×" só esconde: o toque continua, nada vai ao servidor, e o clique no toast traz a janela,
//!   agora com o foco;
//! - com a principal minimizada ou só na bandeja, a janela aparece e toca do mesmo jeito (a
//!   `janela_escondida` não cala o toque);
//! - no silêncio com a escolha de só piscar, a janela abre e pisca, sem o toque e sem o toast;
//! - o 52 (a chamada acabou) fecha tudo, sem REST;
//! - a pendente da sincronização (6.11, FC-710) chega sozinha ao gerenciador: a de 5 s abre a
//!   janela e toca sem o 51; a de 40 s fica perdida, sem tocar e sem recusar;
//! - a junção da rodada 6: o "Sair da conta" com a recebida tocando e as Chamadas e as
//!   Configurações abertas fecha tudo sem `recusar`, e o histórico aberto lê de novo depois de
//!   cada chamada que acaba (não depois da que acaba com a sessão);
//! - 6.20 (FC-724): recusada pela janela, a mesma chamada volta pelo 51 do "Chamar de novo", com
//!   o meu status pendente outra vez e a recusa registrada: a janela abre e toca de novo; o 51
//!   repetido sem o "Chamar de novo" lê os dados e não toca.
//!
//! As regras de tempo (os 45 s, a pessoa longe, a idade das pendentes) estão no
//! `conversa-chamada`, com o relógio controlado (`tests/longe.rs`, `tests/gerenciador.rs`,
//! `tests/pendentes.rs`).

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui, WindowCommand};
use conversa::generated::{FrmChamadaRecebida, FrmPrincipal};
use conversa::telas::chamada::ligacao::{aberta, ao_mudar};
use conversa::telas::chamada::usar_o_gerenciador;
use conversa::telas::janela_escondida;
use conversa::telas::principal::barra_de_tarefas::usar_o_piscar;
use conversa::telas::principal::ligacao::esconder_na_bandeja;
use conversa::telas::toasts::servico::ToastsEmSilencio;
use conversa_banco::Banco;
use conversa_chamada::falsos::{Diario, MidiaFalsa};
use conversa_chamada::{EstadoChamada, FaseChamada, GerenciadorChamadas, ToqueDoComputador};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::{AcaoDoLaco, LacoFalso, SomEmLaco};
use conversa_modelo::RelogioDoSistema;
use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada};
use conversa_modelo::nao_perturbe::{ChamadaNoSilencio, PrazoDoNaoPerturbe};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::piscar::{Piscada, PiscarJanela};
use conversa_sistema::toast::{AoTocar, CLIQUE, PedidoDeToast, ToastsDoSistema};
use conversa_testes::{
    ConexaoFalsa, PedidoDePiscar, PiscarFalso, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso,
    fixtures, sincronizacao_vazia,
};
use time::UtcOffset;

const PRAZO: Duration = Duration::from_secs(10);
/// O bastante para algo que não devia acontecer aparecer.
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-da-chamada";
/// O `HWND` de mentira da janela principal.
const HWND: isize = 0x5A5A;
/// O número do toast da chamada (o `ntfChamada`).
const TOAST: u32 = 3;
const RECEBIDA_DO_BRUNO: &str = r#"{"tipo":51,"chamada_id":20,"usuario_id":8}"#;
const ACABOU: &str = r#"{"tipo":52,"chamada_id":20,"usuario_id":8}"#;
/// O `GET /chamadas` do histórico (6.16).
const HISTORICO: &str = "/api/chamadas";

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// O que o "Windows" recebeu: cada toast mostrado, os que estão na tela (pela etiqueta), o toque
/// de cada um e os escondidos.
#[derive(Default)]
struct Registro {
    mostrados: Vec<PedidoDeToast>,
    toques: std::collections::BTreeMap<u32, AoTocar>,
    escondidos: Vec<u32>,
}

/// O `ToastsDoSistema` falso: só guarda os pedidos.
#[derive(Clone, Default)]
struct ToastsFalsos(Arc<Mutex<Registro>>);

impl ToastsFalsos {
    /// Os toasts da chamada mostrados até agora (o aviso da bandeja, o 2, fica de fora).
    fn da_chamada(&self) -> Vec<PedidoDeToast> {
        travar(&self.0)
            .mostrados
            .iter()
            .filter(|p| p.etiqueta == TOAST)
            .cloned()
            .collect()
    }

    fn escondidos(&self) -> Vec<u32> {
        travar(&self.0).escondidos.clone()
    }

    /// A pessoa toca no toast da chamada (no corpo, [`CLIQUE`], ou num botão).
    fn tocar(&self, argumentos: &str) {
        let registro = travar(&self.0);
        let tocar = registro
            .toques
            .get(&TOAST)
            .expect("o toast está na tela e ouve o toque");
        tocar(argumentos.to_owned());
    }
}

impl ToastsDoSistema for ToastsFalsos {
    fn mostrar(&mut self, pedido: &PedidoDeToast, ao_tocar: Option<AoTocar>) -> Result<(), String> {
        let mut registro = travar(&self.0);
        registro.mostrados.push(pedido.clone());
        if let Some(ao_tocar) = ao_tocar {
            registro.toques.insert(pedido.etiqueta, ao_tocar);
        }
        Ok(())
    }

    fn esconder(&mut self, etiqueta: u32) -> Result<(), String> {
        let mut registro = travar(&self.0);
        registro.toques.remove(&etiqueta);
        registro.escondidos.push(etiqueta);
        Ok(())
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// Os dados da chamada 20 (a *fixture* do doc 01 §9) com o `tipo` (1 áudio, 2 vídeo).
fn dados_da_chamada(tipo: i64) -> String {
    let mut dados = fixtures::ler_json("chamada-recebida.json");
    dados["tipo"] = tipo.into();
    dados.to_string()
}

/// A lista do `GET /chamadas/pendentes` com a chamada 20 do Bruno criada há `idade`, no relógio de
/// verdade (o gerenciador do app usa o `RelogioDoSistema`).
fn pendente_criada_ha(idade: time::Duration) -> String {
    let criada = (time::OffsetDateTime::now_utc() - idade)
        .format(&time::format_description::well_known::Rfc3339)
        .expect("a hora em RFC 3339");
    serde_json::json!([{
        "id": 20,
        "tipo": 1,
        "status": 1,
        "iniciada": null,
        "finalizada": null,
        "conversa_id": 0,
        "criado_em": criada,
        "criado_por": 8
    }])
    .to_string()
}

/// O servidor falso: a ressincronização vazia, os dados da chamada 20 (o tipo, o teste troca), as
/// pendentes (o teste troca; vazias no começo) e as ações da chamada.
fn servidor(rt: &tokio::runtime::Runtime) -> (ServidorHttpFalso, Arc<Mutex<String>>, Arc<Mutex<String>>) {
    let http = rt.block_on(ServidorHttpFalso::subir());
    let dados = Arc::new(Mutex::new(dados_da_chamada(1)));
    let pendentes = Arc::new(Mutex::new("[]".to_string()));
    http.despachar({
        let dados = Arc::clone(&dados);
        let pendentes = Arc::clone(&pendentes);
        move |r: &RequisicaoRecebida| match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/chamada/dados") => Some(RespostaFalsa::json(200, &travar(&dados))),
            ("GET", "/api/chamadas/pendentes") => Some(RespostaFalsa::json(200, &travar(&pendentes))),
            ("POST", caminho) if caminho.starts_with("/api/chamada/") => {
                Some(RespostaFalsa::json(200, &fixtures::ler("chamada-acao.json")))
            }
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            // O histórico das Chamadas (6.16), vazio: os testes da junção contam as leituras.
            ("GET", HISTORICO) => Some(RespostaFalsa::json(200, "[]")),
            _ => sincronizacao_vazia(r),
        }
    });
    (http, dados, pendentes)
}

/// O núcleo com o banco em memória e a sessão da Ana (7), com o socket conectado.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> (Nucleo, ConexaoFalsa) {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    let conexao = rt.block_on(async {
        let mut conexao = socket.proxima().await;
        let _login_do_socket = conexao.texto().await;
        let mut estado = nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("o socket conectou")
            .expect("o cliente existe");
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
        conexao
    });
    (nucleo, conexao)
}

fn hwnd_de_teste(_form: ComponentId) -> Option<isize> {
    Some(HWND)
}

/// O app de cada teste. A ordem dos campos é a do fim: o app (e o gerenciador dele) sai antes do
/// núcleo e do runtime.
struct Cena {
    app: aylis::Application,
    principal: ComponentId,
    gerenciador: GerenciadorChamadas,
    laco: LacoFalso,
    piscar: Arc<PiscarFalso>,
    toasts: ToastsFalsos,
    conexao: ConexaoFalsa,
    nucleo: Nucleo,
    http: ServidorHttpFalso,
    dados: Arc<Mutex<String>>,
    pendentes: Arc<Mutex<String>>,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    rt: tokio::runtime::Runtime,
}

impl Cena {
    fn montar() -> Self {
        let rt = runtime();
        let (http, dados, pendentes) = servidor(&rt);
        let pasta = tempfile::tempdir().expect("pasta");
        let socket = SocketFalso::novo();
        let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let toasts = ToastsFalsos::default();
        ui.services_mut().notifications = Some(Box::new(ToastsEmSilencio::novo(Box::new(toasts.clone()), ui.poster())));
        let piscar = Arc::new(PiscarFalso::default());
        usar_o_piscar(ui, Arc::clone(&piscar) as Arc<dyn PiscarJanela>, hwnd_de_teste);
        let laco = LacoFalso::default();
        let toque = ToqueDoComputador::novo(Arc::new(laco.clone()), None, Some(nucleo.nao_perturbe().clone()));
        let gerenciador = usar_o_gerenciador(
            ui,
            Arc::new(toque),
            Arc::new(MidiaFalsa::new(Diario::default())),
            Arc::new(RelogioDoSistema),
        )
        .expect("o gerenciador liga");
        let principal = ui.find_path("frmPrincipal").expect("form principal");
        ui.show(principal).expect("abre");
        ui.process_posted();
        // A principal abriu com o foco: daqui em diante, ninguém mais pede o foco.
        let _ = ui.take_activation();
        Self {
            app,
            principal,
            gerenciador,
            laco,
            piscar,
            toasts,
            conexao,
            nucleo,
            http,
            dados,
            pendentes,
            _socket: socket,
            _pasta: pasta,
            rt,
        }
    }

    fn ui(&mut self) -> &mut Ui {
        &mut self.app.ui
    }

    /// A ressincronização (a de cada `Conectado`, da volta da suspensão e do desbloqueio) acha
    /// `lista` no `GET /chamadas/pendentes`.
    fn sincronizar_com_as_pendentes(&mut self, lista: String) {
        *travar(&self.pendentes) = lista;
        let sincronizacao = self.nucleo.sincronizacao().expect("a sincronização").clone();
        self.rt.block_on(sincronizacao.ressincronizar());
    }

    /// O Bruno liga, e a janela abre (o toque e o toast vêm junto).
    fn tocando(&mut self) -> ComponentId {
        self.conexao.enviar(RECEBIDA_DO_BRUNO);
        esperar(self.ui(), "a janela da recebida", |ui| aberta(ui).is_some());
        let laco = self.laco.clone();
        esperar(self.ui(), "o toque", move |_| {
            laco.tocando().is_some() || !laco.acoes().is_empty()
        });
        aberta(self.ui()).map(|(form, _)| form).expect("a janela")
    }

    /// Os `recusar` que chegaram ao servidor.
    fn recusas(&self) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("POST", "/api/chamada/recusar")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().expect("texto")).expect("JSON"))
            .collect()
    }

    /// Espera chegarem ao servidor `quantos` `POST` no `caminho` (o gerenciador avisa o servidor
    /// na thread dele: a janela pode fechar antes de o pedido chegar).
    fn esperar_as_chegadas(&mut self, caminho: &str, quantos: usize) {
        let inicio = Instant::now();
        while self.http.recebidas_em("POST", caminho).len() < quantos {
            self.app.ui.process_posted();
            assert!(
                inicio.elapsed() < PRAZO,
                "não chegaram {quantos} POST {caminho} em 10 s"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A janela, o toast, o toque e o piscar acabaram.
    fn tudo_fechou(&mut self, form: ComponentId) {
        esperar(self.ui(), "a janela fechou", |ui| aberta(ui).is_none());
        assert!(!self.app.ui.contains(form), "o form foi solto");
        let laco = self.laco.clone();
        esperar(self.ui(), "o toque parou", move |_| laco.tocando().is_none());
        assert_eq!(self.laco.acoes().last(), Some(&AcaoDoLaco::Parou));
        assert!(self.toasts.escondidos().contains(&TOAST), "o toast saiu da central");
        assert!(
            self.piscar.tirar().contains(&PedidoDePiscar::Parar(HWND)),
            "o botão da principal parou de piscar"
        );
    }
}

fn esperar(ui: &mut Ui, descricao: &str, pronto: impl Fn(&Ui) -> bool) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.process_events();
        ui.update_layout();
        if pronto(ui) {
            return;
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: {descricao}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`].
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.process_events();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn componentes(ui: &Ui, form: ComponentId) -> conversa::generated::FrmChamadaRecebidaComponents {
    FrmChamadaRecebida::components_of(ui, form).expect("os componentes da janela")
}

#[test]
fn o_51_abre_a_janela_no_topo_sem_roubar_o_teclado_com_o_toast_o_toque_e_o_piscar() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    let ui = cena.ui();

    // A janela própria: aberta, no topo, sem dona e sem pedir o foco.
    assert!(ui.is_open(form));
    let c = componentes(ui, form);
    assert!(c.form.topmost(ui));
    assert!(!c.form.activate_on_show(ui));
    assert_eq!(ui.form_owner(form), None, "independente da principal");
    assert_eq!(ui.take_activation(), None, "nenhuma janela pediu o foco");
    assert_eq!(c.form.caption(ui), "Chamada recebida");
    assert_eq!(c.lblQuemLiga.text(ui), "Bruno Lima está ligando...");
    assert_eq!(
        c.lblQuemLiga.hint(ui),
        "Bruno Lima está ligando...",
        "o nome comprido cortado aparece na dica"
    );
    assert_eq!(c.lblTipoRecebida.text(ui), "Somente Áudio");
    assert_eq!(c.icoTipoRecebida.icon(ui), "material:call-fill");
    assert!(!c.lytSoAssistir.visible(ui), "o só assistir é da de vídeo");
    assert_eq!(c.form.height(ui), 300.0);

    // O toast com os botões, em silêncio (o som é o toque) e fixo.
    let toasts = cena.toasts.da_chamada();
    assert_eq!(toasts.len(), 1);
    let toast = &toasts[0];
    assert_eq!(toast.titulo, "Chamada recebida");
    assert_eq!(toast.corpo, "Bruno Lima está ligando (Áudio)");
    assert_eq!(
        toast.acoes,
        [
            ("atender".to_string(), "Atender".to_string()),
            ("recusar".into(), "Recusar".into())
        ]
    );
    assert_eq!(
        (toast.app_id.as_str(), toast.app_name.as_str()),
        ("Conversa.Desktop", "Conversa")
    );
    assert!(toast.silencioso && toast.fixo);

    // O toque em laço e o piscar sem parar.
    assert_eq!(cena.laco.acoes(), [AcaoDoLaco::Tocou(SomEmLaco::Toque, None)]);
    assert_eq!(cena.piscar.tirar(), [PedidoDePiscar::Piscar(HWND, Piscada::Continua)]);
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Recebendo);
    assert!(cena.recusas().is_empty());
}

#[test]
fn na_de_video_o_atender_so_assistindo_aparece() {
    let mut cena = Cena::montar();
    *travar(&cena.dados) = dados_da_chamada(2);
    let form = cena.tocando();
    let ui = cena.ui();
    let c = componentes(ui, form);
    assert_eq!(c.lblTipoRecebida.text(ui), "Vídeo + Áudio");
    assert_eq!(c.icoTipoRecebida.icon(ui), "material:videocam-fill");
    assert!(c.lytSoAssistir.visible(ui));
    assert_eq!(c.btnSoAssistir.text(ui), "Atender só assistindo");
    assert_eq!(c.form.height(ui), 344.0);
    assert_eq!(cena.toasts.da_chamada()[0].corpo, "Bruno Lima está ligando (Vídeo)");

    // O só assistir entra (o fallback da mídia é da 6.8).
    let botao = c.btnSoAssistir.id;
    assert!(cena.ui().click(botao));
    cena.tudo_fechou(form);
    cena.esperar_as_chegadas("/api/chamada/entrar", 1);
}

#[test]
fn recusar_pela_janela_manda_um_recusar_e_fecha_tudo() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    let botao = componentes(cena.ui(), form).btnRecusar.id;
    assert!(cena.ui().click(botao));
    cena.tudo_fechou(form);
    cena.esperar_as_chegadas("/api/chamada/recusar", 1);
    assert_eq!(cena.recusas(), [serde_json::json!({"id": 20})]);
    sossegar(cena.ui());
    assert_eq!(cena.recusas().len(), 1, "um recusar só");
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Inativo);
}

#[test]
fn atender_pelo_toast_entra_e_fecha_tudo() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    cena.toasts.tocar("atender");
    cena.tudo_fechou(form);
    cena.esperar_as_chegadas("/api/chamada/entrar", 1);
    assert!(cena.recusas().is_empty());
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "a chamada ativa", move |_| {
        gerenciador.atual().fase == FaseChamada::Ativa
    });
}

#[test]
fn recusar_pelo_toast_manda_um_recusar() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    cena.toasts.tocar("recusar");
    cena.tudo_fechou(form);
    cena.esperar_as_chegadas("/api/chamada/recusar", 1);
    assert_eq!(cena.recusas(), [serde_json::json!({"id": 20})]);
}

// --- O "Recusar" é um pedido só (TODO 6.8, FC-707) ---

/// Dois cliques no "Recusar" da janela, o segundo antes de a tela andar: o gerenciador recusa a
/// que toca, e o segundo já não acha a chamada tocando.
#[test]
fn dois_cliques_no_recusar_da_janela_mandam_um_recusar_so() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    let botao = componentes(cena.ui(), form).btnRecusar.id;
    assert!(cena.ui().click(botao));
    assert!(cena.ui().click(botao));
    cena.tudo_fechou(form);
    cena.esperar_as_chegadas("/api/chamada/recusar", 1);
    sossegar(cena.ui());
    assert_eq!(cena.recusas(), [serde_json::json!({"id": 20})], "um recusar só");
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Inativo);
}

/// Dois toques no "Recusar" do toast antes de ele sair da central: um pedido só.
#[test]
fn dois_toques_no_recusar_do_toast_mandam_um_recusar_so() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    cena.toasts.tocar("recusar");
    cena.toasts.tocar("recusar");
    cena.tudo_fechou(form);
    cena.esperar_as_chegadas("/api/chamada/recusar", 1);
    sossegar(cena.ui());
    assert_eq!(cena.recusas(), [serde_json::json!({"id": 20})], "um recusar só");
}

/// O "Recusar" da janela e o do toast quase juntos: um pedido só, e nada de `entrar`.
#[test]
fn recusar_pela_janela_e_pelo_toast_juntos_manda_um_recusar_so() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    let botao = componentes(cena.ui(), form).btnRecusar.id;
    assert!(cena.ui().click(botao));
    cena.toasts.tocar("recusar");
    cena.tudo_fechou(form);
    cena.esperar_as_chegadas("/api/chamada/recusar", 1);
    sossegar(cena.ui());
    assert_eq!(cena.recusas(), [serde_json::json!({"id": 20})], "um recusar só");
    assert!(cena.http.recebidas_em("POST", "/api/chamada/entrar").is_empty());
}

#[test]
fn o_x_so_esconde_o_toque_continua_e_o_toast_traz_a_janela_com_o_foco() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    let _ = cena.piscar.tirar();

    // O "×" (o Windows fecha a janela): ela esconde, e o resto continua.
    assert!(cena.ui().close(form));
    sossegar(cena.ui());
    let ui = cena.ui();
    assert!(!ui.is_open(form), "escondida");
    assert!(ui.contains(form), "não foi solta");
    assert_eq!(aberta(ui), Some((form, 20)));
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Toque), "o toque continua");
    assert!(cena.piscar.tirar().is_empty(), "o piscar continua");
    assert!(cena.toasts.escondidos().is_empty(), "o toast continua");
    assert!(cena.recusas().is_empty());
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Recebendo);
    let _ = cena.ui().take_activation();
    let _ = cena.ui().take_window_commands();

    // O clique no toast: a janela volta, agora com o foco (o `bring_to_front`, sem mexer no
    // `activate_on_show`: a IR-75).
    cena.toasts.tocar(CLIQUE);
    esperar(cena.ui(), "a janela voltou", move |ui| ui.is_open(form));
    let ui = cena.ui();
    assert!(
        ui.take_window_commands().contains(&(form, WindowCommand::BringToFront)),
        "a pessoa pediu a janela: ela vem para a frente com o foco"
    );
    assert_ne!(
        ui.take_activation(),
        Some(form),
        "o show continua sem pedir o foco: quem traz é o bring_to_front"
    );
    assert!(
        !componentes(ui, form).form.activate_on_show(ui),
        "a próxima volta sem o foco"
    );
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Toque));

    // E fecha com a chamada, escondida ou não.
    cena.conexao.enviar(ACABOU);
    cena.tudo_fechou(form);
}

#[test]
fn com_a_principal_minimizada_a_janela_aparece_e_toca() {
    let mut cena = Cena::montar();
    let principal = cena.principal;
    let ui = cena.ui();
    ui.set_form_minimized(principal, true);
    ui.fire(principal, "on_minimize", &EventArgs::None);
    sossegar(ui);
    assert!(janela_escondida::escondida(ui));
    let form = cena.tocando();
    let ui = cena.ui();
    assert!(ui.is_open(form));
    assert!(!ui.is_minimized(form));
    assert_eq!(ui.form_owner(form), None);
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Toque));
    sossegar(cena.ui());
    assert_eq!(
        cena.laco.tocando(),
        Some(SomEmLaco::Toque),
        "a janela escondida não cala o toque"
    );
}

#[test]
fn com_a_principal_na_bandeja_a_janela_aparece_e_toca() {
    let mut cena = Cena::montar();
    let (principal, nucleo) = (cena.principal, cena.nucleo.clone());
    esconder_na_bandeja(cena.ui(), principal, &nucleo);
    sossegar(cena.ui());
    assert!(janela_escondida::escondida(cena.ui()));
    let form = cena.tocando();
    let ui = cena.ui();
    assert!(ui.is_open(form));
    assert!(ui.control(form).is_some_and(|c| c.visible()));
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Toque));
    assert_eq!(cena.toasts.da_chamada().len(), 1);
}

#[test]
fn no_silencio_com_a_escolha_de_so_piscar_a_janela_abre_sem_toque_nem_toast() {
    let mut cena = Cena::montar();
    let modo = cena.nucleo.nao_perturbe().clone();
    modo.ligar(PrazoDoNaoPerturbe::UmaHora, UtcOffset::UTC);
    modo.definir_chamada_no_silencio(ChamadaNoSilencio::SoPiscar);
    let form = cena.tocando();
    sossegar(cena.ui());
    assert!(cena.ui().is_open(form));
    assert_eq!(cena.laco.acoes(), [AcaoDoLaco::Parou], "nenhum som");
    assert!(cena.toasts.da_chamada().is_empty(), "nenhum toast");
    assert_eq!(cena.piscar.tirar(), [PedidoDePiscar::Piscar(HWND, Piscada::Continua)]);
}

#[test]
fn o_52_fecha_a_janela_o_toast_o_toque_e_o_piscar_sem_rest() {
    let mut cena = Cena::montar();
    let form = cena.tocando();
    cena.conexao.enviar(ACABOU);
    cena.tudo_fechou(form);
    assert!(cena.recusas().is_empty());
    assert!(cena.http.recebidas_em("POST", "/api/chamada/entrar").is_empty());
}

// --- A junção da rodada 6 (a recebida do A com as Chamadas e as Configurações do B) ---

impl Cena {
    /// As leituras do histórico que chegaram ao servidor.
    fn leituras_do_historico(&self) -> usize {
        self.http.recebidas_em("GET", HISTORICO).len()
    }

    /// Espera o histórico ter sido lido `quantas` vezes.
    fn esperar_as_leituras(&mut self, quantas: usize) {
        let inicio = Instant::now();
        while self.leituras_do_historico() < quantas {
            let ui = self.ui();
            ui.process_posted();
            ui.process_events();
            ui.update_layout();
            assert!(
                inicio.elapsed() < PRAZO,
                "não chegaram {quantas} leituras do histórico em 10 s"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// O fim da sessão (2.4) com a recebida tocando (6.7) e as Chamadas e as Configurações abertas
/// (6.16, 8.2): o "Sair da conta" do pé das Configurações para o toque, fecha a janela da
/// recebida, o toast e o piscar, sem `recusar` (a chamada acaba aqui, sem avisar o servidor);
/// as duas seções saem com a conta, o login aparece, e o histórico não lê mais nada (a chamada
/// que acabou com a sessão não o faz ler). A janela de encaminhar aberta é do
/// `encaminhar.rs` (`com_a_janela_aberta_o_ctrl_virgula_nao_passa_e_o_sair_da_conta_a_fecha_sem_mandar`).
#[test]
fn o_sair_da_conta_com_a_recebida_tocando_e_as_secoes_abertas_fecha_tudo_sem_recusar() {
    use conversa::telas::chamadas::ESPERA_DEPOIS_DA_CHAMADA;
    use conversa::telas::chamadas::ligacao as historico;
    use conversa::telas::configuracoes::ligacao as configuracoes;
    use conversa::telas::principal::Secao;
    use conversa::telas::principal::ligacao::{mostrar_secao, no_login};

    let mut cena = Cena::montar();
    mostrar_secao(cena.ui(), Secao::Chamadas);
    cena.esperar_as_leituras(1);
    sossegar(cena.ui());
    let antes = cena.leituras_do_historico();
    mostrar_secao(cena.ui(), Secao::Configuracoes);
    esperar(cena.ui(), "as Configurações", |ui| {
        configuracoes::aberto(ui).is_some()
    });
    let form = cena.tocando();
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Toque));
    assert_eq!(cena.toasts.da_chamada().len(), 1);

    let p = FrmPrincipal::components(cena.ui()).expect("principal");
    assert!(p.btnSairDaConta.visible(cena.ui()), "o Sair da conta à mostra");
    cena.ui().fire(p.btnSairDaConta.id, "on_click", &EventArgs::None);
    cena.tudo_fechou(form);
    esperar(cena.ui(), "o login", no_login);
    assert!(cena.nucleo.sessao().atual().is_none());
    assert!(configuracoes::aberto(cena.ui()).is_none(), "as Configurações saem");
    assert!(historico::aberto(cena.ui()).is_none(), "o histórico sai");
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Inativo);

    // Depois da espera do histórico, nada foi ao servidor: nem o recusar, nem uma leitura.
    let fim = Instant::now();
    while fim.elapsed() < ESPERA_DEPOIS_DA_CHAMADA + QUIETO {
        sossegar(cena.ui());
    }
    assert!(cena.recusas().is_empty(), "o fim da sessão não recusa");
    assert_eq!(
        cena.leituras_do_historico(),
        antes,
        "o histórico não lê depois da conta"
    );
    assert!(cena.http.recebidas_em("POST", "/api/chamada/entrar").is_empty());
}

/// A chamada que acaba (o 52, 6.7) com o histórico aberto (6.16): ele lê de novo depois da
/// espera, como o Kotlin (`HistoricoChamadas.kt`, o `delay(1500)` no `INATIVO`); o começo da
/// chamada não lê, e uma leitura só por fim.
#[test]
fn a_chamada_que_acaba_faz_o_historico_aberto_ler_de_novo_depois_da_espera() {
    use conversa::telas::chamadas::ESPERA_DEPOIS_DA_CHAMADA;
    use conversa::telas::principal::Secao;
    use conversa::telas::principal::ligacao::mostrar_secao;

    let mut cena = Cena::montar();
    mostrar_secao(cena.ui(), Secao::Chamadas);
    cena.esperar_as_leituras(1);
    sossegar(cena.ui());
    let antes = cena.leituras_do_historico();
    let form = cena.tocando();
    sossegar(cena.ui());
    assert_eq!(cena.leituras_do_historico(), antes, "o começo da chamada não lê");

    let fim = Instant::now();
    cena.conexao.enviar(ACABOU);
    cena.tudo_fechou(form);
    cena.esperar_as_leituras(antes + 1);
    assert!(
        fim.elapsed() >= ESPERA_DEPOIS_DA_CHAMADA,
        "depois da espera: {:?}",
        fim.elapsed()
    );
    sossegar(cena.ui());
    assert_eq!(cena.leituras_do_historico(), antes + 1, "uma leitura só por fim");
}

// --- As pendentes (6.11) ---

#[test]
fn a_pendente_recente_da_sincronizacao_abre_a_janela_e_toca_sem_o_51() {
    let mut cena = Cena::montar();

    cena.sincronizar_com_as_pendentes(pendente_criada_ha(time::Duration::seconds(5)));

    esperar(cena.ui(), "a janela da recebida", |ui| aberta(ui).is_some());
    let laco = cena.laco.clone();
    esperar(cena.ui(), "o toque", move |_| laco.tocando().is_some());
    assert_eq!(aberta(cena.ui()).map(|(_, id)| id), Some(20));
    assert_eq!(cena.gerenciador.atual().chamada_id, Some(20));
    assert!(cena.recusas().is_empty());
}

#[test]
fn a_pendente_de_mais_de_25_s_nao_abre_nao_toca_e_nao_recusa() {
    let mut cena = Cena::montar();

    cena.sincronizar_com_as_pendentes(pendente_criada_ha(time::Duration::seconds(40)));
    sossegar(cena.ui());

    assert!(aberta(cena.ui()).is_none());
    assert!(cena.laco.acoes().is_empty(), "nada tocou");
    assert!(cena.http.recebidas_em("GET", "/api/chamada/dados").is_empty());
    assert!(cena.recusas().is_empty(), "o desktop não recusa a antiga (E1, S44)");

    // Ficou como perdida: o 51 atrasado dela também não toca.
    cena.conexao.enviar(RECEBIDA_DO_BRUNO);
    sossegar(cena.ui());
    assert!(aberta(cena.ui()).is_none());
    assert!(cena.laco.acoes().is_empty(), "nada tocou");
    assert!(cena.recusas().is_empty());
}

// --- "Chamar de novo" precisa tocar (TODO 6.20, FC-724) ---

/// A data da recusa de antes, nos dados do servidor.
const RECUSEI_EM: &str = "2026-10-08T12:00:20.000Z";

impl Cena {
    /// O Bruno liga, e eu recuso pela janela: tudo fecha, e o `recusar` chega ao servidor.
    fn recusada(&mut self) {
        let form = self.tocando();
        let botao = componentes(self.ui(), form).btnRecusar.id;
        assert!(self.ui().click(botao));
        self.tudo_fechou(form);
        self.esperar_as_chegadas("/api/chamada/recusar", 1);
    }

    /// Os `GET /chamada/dados` que chegaram ao servidor.
    fn leituras_dos_dados(&self) -> usize {
        self.http.recebidas_em("GET", "/api/chamada/dados").len()
    }

    /// Espera os dados terem sido lidos `quantas` vezes.
    fn esperar_os_dados(&mut self, quantas: usize) {
        let inicio = Instant::now();
        while self.leituras_dos_dados() < quantas {
            let ui = self.ui();
            ui.process_posted();
            ui.process_events();
            ui.update_layout();
            assert!(
                inicio.elapsed() < PRAZO,
                "não chegaram {quantas} leituras dos dados em 10 s"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Os dados da chamada 20 com o meu status (`usuarios[1]`, a Ana) e a recusa de antes: com o
/// `status` 1 (pendente) e a chamada em andamento, é o "Chamar de novo" do Bruno (doc 01 §9.14);
/// com o 2, a recusa ainda vale.
fn dados_depois_da_recusa(meu_status: i64) -> String {
    let mut dados = fixtures::ler_json("chamada-recebida.json");
    dados["status"] = 3.into();
    dados["usuarios"][1]["status"] = meu_status.into();
    dados["usuarios"][1]["recusou_em"] = RECUSEI_EM.into();
    dados.to_string()
}

/// Recusada aqui, a mesma chamada volta pelo 51 do "Chamar de novo": o desktop lê os dados e,
/// com o meu status de volta a pendente e a recusa registrada, abre a janela e toca outra vez.
#[test]
fn recusada_e_chamada_de_novo_a_janela_abre_e_toca_outra_vez() {
    let mut cena = Cena::montar();
    cena.recusada();
    let leituras = cena.leituras_dos_dados();

    *travar(&cena.dados) = dados_depois_da_recusa(1);
    cena.conexao.enviar(RECEBIDA_DO_BRUNO);
    esperar(cena.ui(), "a janela de novo", |ui| aberta(ui).is_some());
    let laco = cena.laco.clone();
    esperar(cena.ui(), "o toque de novo", move |_| {
        laco.tocando() == Some(SomEmLaco::Toque)
    });

    let form = aberta(cena.ui()).map(|(form, _)| form).expect("a janela");
    assert!(cena.ui().is_open(form));
    let estado = cena.gerenciador.atual();
    assert_eq!(estado.fase, FaseChamada::Recebendo);
    assert_eq!(estado.chamada_id, Some(20));
    assert!(cena.leituras_dos_dados() > leituras, "o 51 leu os dados");
    assert_eq!(cena.recusas().len(), 1, "nada recusado de novo");
}

/// O 51 repetido da chamada recusada, sem o "Chamar de novo" (o servidor ainda diz que recusei):
/// lê os dados e não abre nem toca.
#[test]
fn recusada_e_o_51_repetido_sem_chamar_de_novo_nao_toca() {
    let mut cena = Cena::montar();
    cena.recusada();
    *travar(&cena.dados) = dados_depois_da_recusa(2);
    let leituras = cena.leituras_dos_dados();
    let acoes = cena.laco.acoes().len();

    cena.conexao.enviar(RECEBIDA_DO_BRUNO);
    cena.esperar_os_dados(leituras + 1);
    sossegar(cena.ui());

    assert!(aberta(cena.ui()).is_none(), "a janela não abriu");
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Inativo);
    assert_eq!(cena.laco.tocando(), None);
    assert_eq!(cena.laco.acoes().len(), acoes, "nada tocou");
    assert_eq!(cena.recusas().len(), 1);
}

// --- As fotos ---

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// O estado de uma chamada tocando, sem o gerenciador (só para a foto).
fn tocando_para_a_foto(tipo: TipoChamada, nome: &str) -> EstadoChamada {
    let participante = |usuario_id: i64, nome: &str| ParticipanteChamada {
        usuario_id,
        nome: nome.into(),
        status: StatusParticipante::Pendente,
        entrou_em: None,
        saiu_em: None,
        recusou_em: None,
    };
    EstadoChamada {
        fase: FaseChamada::Recebendo,
        chamada_id: Some(20),
        dados: Some(Chamada {
            id: 20,
            tipo,
            status: StatusChamada::Pendente,
            criado_em: None,
            criado_por: Some(8),
            iniciada: None,
            finalizada: None,
            conversa_chat_id: None,
            participantes: vec![participante(7, "Ana Souza"), participante(8, nome)],
        }),
        tipo,
        remetente_id: Some(8),
        ..EstadoChamada::default()
    }
}

/// A janela da recebida de `estado`, desenhada fora da tela (o PNG), e o form dela.
fn foto_da_janela(h: &mut aylis::headless::Headless, estado: &EstadoChamada) -> (ComponentId, Vec<u8>) {
    // A da foto anterior fecha (o estado sem chamada), e a nova abre.
    ao_mudar(&mut h.ui, &EstadoChamada::default());
    ao_mudar(&mut h.ui, estado);
    let (form, _) = aberta(&h.ui).expect("a janela da foto");
    h.set_form(form);
    for _ in 0..10 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    (form, h.render_png_scaled(1.5).expect("o renderizador fora da tela"))
}

/// A sombra e a borda que o Windows põe em volta da janela (a foto do Aylis é só o conteúdo):
/// escurece um pouco os pixels em volta do retângulo, mais perto dele, mais escuro.
fn moldura(fundo: &mut image::RgbaImage, (x, y): (u32, u32), (largura, altura): (u32, u32)) {
    const SOMBRA: u32 = 12;
    let (x, y) = (i64::from(x), i64::from(y));
    let (largura, altura) = (i64::from(largura), i64::from(altura));
    for py in 0..fundo.height() {
        for px in 0..fundo.width() {
            let (fx, fy) = (i64::from(px), i64::from(py));
            let dx = (x - fx).max(fx - (x + largura - 1)).max(0);
            let dy = (y - fy).max(fy - (y + altura - 1)).max(0);
            let distancia = dx.max(dy);
            if distancia == 0 || distancia > i64::from(SOMBRA) {
                continue;
            }
            // A borda (1 px) mais escura; a sombra some até os 12 px.
            let escuro = if distancia == 1 {
                0.78
            } else {
                1.0 - 0.18 * (1.0 - distancia as f32 / SOMBRA as f32)
            };
            let pixel = fundo.get_pixel_mut(px, py);
            for canal in 0..3 {
                pixel[canal] = (f32::from(pixel[canal]) * escuro) as u8;
            }
        }
    }
}

/// As fotos da janela: a de voz, a de vídeo, a do nome comprido e a janela por cima da principal.
/// Não rodam com os outros: `cargo test -p conversa --test chamada_recebida foto -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_chamada_recebida() {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let mut h = conversa::app().expect("o app abre").headless();
    let principal = h.ui.find_path("frmPrincipal").expect("form principal");
    let _ = FrmPrincipal::components(&h.ui).expect("a principal");

    let (_, voz) = foto_da_janela(&mut h, &tocando_para_a_foto(TipoChamada::Audio, "Bruno Lima"));
    std::fs::write(fotos.join("chamada-recebida-voz.png"), &voz).expect("a foto");
    let (_, video) = foto_da_janela(&mut h, &tocando_para_a_foto(TipoChamada::Video, "Bruno Lima"));
    std::fs::write(fotos.join("chamada-recebida-video.png"), &video).expect("a foto");
    let comprido = "Maria Aparecida dos Santos Albuquerque de Oliveira Figueiredo";
    let (_, longo) = foto_da_janela(&mut h, &tocando_para_a_foto(TipoChamada::Video, comprido));
    std::fs::write(fotos.join("chamada-recebida-nome-comprido.png"), &longo).expect("a foto");

    // A principal atrás: as duas fotos, a janela no meio da principal (como o `screen_center` a
    // põe numa tela do tamanho da principal).
    h.set_form(principal);
    for _ in 0..10 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    let atras = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    let mut fundo = image::load(Cursor::new(&atras), image::ImageFormat::Png)
        .expect("a foto da principal")
        .to_rgba8();
    let janela = image::load(Cursor::new(&voz), image::ImageFormat::Png)
        .expect("a foto da janela")
        .to_rgba8();
    let x = fundo.width().saturating_sub(janela.width()) / 2;
    let y = fundo.height().saturating_sub(janela.height()) / 2;
    moldura(&mut fundo, (x, y), (janela.width(), janela.height()));
    image::imageops::overlay(&mut fundo, &janela, i64::from(x), i64::from(y));
    fundo
        .save(fotos.join("chamada-recebida-principal-atras.png"))
        .expect("a foto gravada");
}

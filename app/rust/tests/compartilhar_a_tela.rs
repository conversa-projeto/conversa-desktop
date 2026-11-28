//! Compartilhar a tela na janela da chamada (TODO 6.31, FC-902, CHA-15; W `CallWindow.vue`, o
//! `compartilharTela` do `stores/call.ts`), sem janela: o gerenciador do núcleo com a mídia e a
//! captura falsas (nada é capturado nem sai do computador), o toque sobre o `LacoFalso` e o
//! servidor e o socket falsos (nenhuma chamada de verdade).
//!
//! - na chamada de vídeo, a pílula da tela abre a **escolha** (o `frmEscolherTela`) com as fontes
//!   da captura; o "Cancelar" fecha sem capturar nada;
//! - escolhida uma janela, a pílula fica azul ("Compartilhando a tela"), e o meio da janela mostra
//!   o "Vendo sua tela:" com quem ainda está "(conectando...)"; a pílula de novo para;
//! - sem a captura no app (a `CapturaAusente`, até a mídia ligar), a pílula fica travada.
//!
//! As regras (o `escolhendo`, o `tela`, o `vendo`, o fim da chamada) estão no `conversa-chamada`
//! (`tests/tela.rs`); o "Compartilhar tela" do cabeçalho do chat (CHA-02), lá e no teste de unidade
//! do cabeçalho (`telas::chat`).

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, Ui};
use conversa::generated::{ButtonStyle, FrmChamadaRecebida, FrmChamandoComponents, FrmEscolherTela};
use conversa::telas::chamada::{chamando, escolha, ligacao, usar_o_gerenciador, usar_o_gerenciador_com_a_captura};
use conversa_banco::Banco;
use conversa_chamada::falsos::{CapturaFalsa, Diario, MidiaFalsa};
use conversa_chamada::{FaseChamada, GerenciadorChamadas, ToqueDoComputador};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::LacoFalso;
use conversa_modelo::RelogioDoSistema;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-tela";
const RECEBIDA_DO_BRUNO: &str = r#"{"tipo":51,"chamada_id":20,"usuario_id":8}"#;
const EU: i64 = 7;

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

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O servidor falso: a ressincronização vazia, os dados da chamada 20 do Bruno **de vídeo** e as
/// ações da chamada.
fn servidor(rt: &tokio::runtime::Runtime) -> ServidorHttpFalso {
    let http = rt.block_on(ServidorHttpFalso::subir());
    let mut dados = fixtures::ler_json("chamada-recebida.json");
    dados["tipo"] = 2.into();
    let dados = Arc::new(Mutex::new(dados.to_string()));
    http.despachar(move |r: &RequisicaoRecebida| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/chamada/dados") => Some(RespostaFalsa::json(200, &travar(&dados))),
        ("GET", "/api/chamadas/pendentes") => Some(RespostaFalsa::json(200, "[]")),
        ("POST", caminho) if caminho.starts_with("/api/chamada/") => {
            Some(RespostaFalsa::json(200, &fixtures::ler("chamada-acao.json")))
        }
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/chamadas") => Some(RespostaFalsa::json(200, "[]")),
        _ => sincronizacao_vazia(r),
    });
    http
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
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
        conexao
    });
    (nucleo, conexao)
}

/// O app de cada teste. A ordem dos campos é a do fim: o app (e o gerenciador dele) sai antes do
/// núcleo e do runtime.
struct Cena {
    app: aylis::Application,
    gerenciador: GerenciadorChamadas,
    diario: Diario,
    conexao: ConexaoFalsa,
    _nucleo: Nucleo,
    _http: ServidorHttpFalso,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    _rt: tokio::runtime::Runtime,
}

impl Cena {
    /// Com a captura falsa (`com_captura`) ou a `CapturaAusente` do app de hoje.
    fn montar(com_captura: bool) -> Self {
        let rt = runtime();
        let http = servidor(&rt);
        let pasta = tempfile::tempdir().expect("pasta");
        let socket = SocketFalso::novo();
        let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let toque = ToqueDoComputador::novo(
            Arc::new(LacoFalso::default()),
            None,
            Some(nucleo.nao_perturbe().clone()),
        );
        let diario = Diario::default();
        let midia = Arc::new(MidiaFalsa::new(diario.clone()));
        let gerenciador = if com_captura {
            usar_o_gerenciador_com_a_captura(
                ui,
                Arc::new(toque),
                midia,
                Arc::new(CapturaFalsa::new(diario.clone())),
                Arc::new(RelogioDoSistema),
            )
        } else {
            usar_o_gerenciador(ui, Arc::new(toque), midia, Arc::new(RelogioDoSistema))
        }
        .expect("o gerenciador liga");
        let principal = ui.find_path("frmPrincipal").expect("form principal");
        ui.show(principal).expect("abre");
        ui.process_posted();
        Self {
            app,
            gerenciador,
            diario,
            conexao,
            _nucleo: nucleo,
            _http: http,
            _socket: socket,
            _pasta: pasta,
            _rt: rt,
        }
    }

    fn ui(&mut self) -> &mut Ui {
        &mut self.app.ui
    }

    /// O Bruno liga de vídeo, eu atendo pelo botão da recebida, e a chamada fica ativa.
    fn atendida(&mut self) -> FrmChamandoComponents {
        self.conexao.enviar(RECEBIDA_DO_BRUNO);
        esperar(self.ui(), "a janela da recebida", |ui| ligacao::aberta(ui).is_some());
        let form = ligacao::aberta(self.ui()).map(|(form, _)| form).expect("a janela");
        let atender = FrmChamadaRecebida::components_of(self.ui(), form)
            .expect("a recebida")
            .btnAtender
            .id;
        assert!(self.ui().click(atender));
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a chamada ativa com a janela", move |ui| {
            gerenciador.atual().fase == FaseChamada::Ativa
                && chamando::componentes(ui).is_some_and(|c| c.lblEstadoChamando.text(ui) == "Em chamada")
        });
        chamando::componentes(self.ui()).expect("a janela da chamada")
    }

    /// As linhas da captura falsa (`fontes`, `iniciar janela 501 som=false`, `parar`).
    fn captura(&self) -> Vec<String> {
        self.diario.de("captura")
    }

    /// Aperta a pílula da tela, e a escolha abre com as duas fontes.
    fn abrir_a_escolha(&mut self, c: &FrmChamandoComponents) -> ComponentId {
        assert!(c.btnTela.enabled(self.ui()), "a pílula da tela destravada no vídeo");
        assert!(self.ui().click(c.btnTela.id));
        esperar(self.ui(), "a escolha com as fontes", |ui| {
            escolha::aberta(ui)
                .and_then(|form| FrmEscolherTela::components_of(ui, form))
                .is_some_and(|e| e.lstFontes.visible(ui))
        });
        escolha::aberta(self.ui()).expect("a escolha")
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

#[test]
fn a_pilula_abre_a_escolha_e_cancelar_nao_captura_nada() {
    let mut cena = Cena::montar(true);
    let c = cena.atendida();
    assert!(cena.captura().is_empty(), "nada antes do clique");

    let form = cena.abrir_a_escolha(&c);
    let e = FrmEscolherTela::components_of(cena.ui(), form).expect("a escolha");
    let ui = cena.ui();
    assert!(!e.lblProcurandoFontes.visible(ui));
    assert!(!e.lblNenhumaFonte.visible(ui));
    assert_eq!(
        e.lblDicaEscolha.text(ui),
        "Os participantes vão ver a tela ou a janela que você escolher."
    );
    assert!(e.chkSomDaTela.visible(ui), "a captura falsa leva o som");
    assert!(!e.chkSomDaTela.checked(ui), "o som começa desmarcado");

    assert!(ui.click(e.btnCancelarEscolha.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "a escolha fechada", move |ui| {
        escolha::aberta(ui).is_none() && gerenciador.atual().escolha_de_tela.is_none()
    });
    assert_eq!(cena.captura(), ["fontes"], "só listou");
    assert!(!cena.gerenciador.atual().telas.contains(&EU));
    assert_eq!(c.btnTela.style(cena.ui()), ButtonStyle::Pilula);
}

#[test]
fn escolher_a_janela_compartilha_e_a_pilula_de_novo_para() {
    let mut cena = Cena::montar(true);
    let c = cena.atendida();
    let form = cena.abrir_a_escolha(&c);

    // A segunda linha é a janela do Bloco de Notas (a da captura falsa).
    escolha::escolher(cena.ui(), form, 1);
    let gerenciador = cena.gerenciador.clone();
    // O estado do gerenciador chega à janela por um `post`: espera também a pílula.
    esperar(cena.ui(), "compartilhando", move |ui| {
        escolha::aberta(ui).is_none()
            && gerenciador.atual().telas.contains(&EU)
            && c.btnTela.style(ui) == ButtonStyle::PilulaLigada
    });
    assert_eq!(cena.captura(), ["fontes", "iniciar janela 501 som=false"]);
    let ui = cena.ui();
    assert_eq!(c.btnTela.style(ui), ButtonStyle::PilulaLigada, "azul: compartilhando");
    assert_eq!(c.btnTela.accessible_name(ui), "Compartilhando a tela");
    assert_eq!(c.btnTela.hint(ui), "Parar de compartilhar a tela");
    assert!(c.lblVendoSuaTela.visible(ui));
    assert_eq!(
        c.lblVendoSuaTela.text(ui),
        "Vendo sua tela: Bruno Lima (conectando...)",
        "o Bruno ainda não avisou que vê"
    );

    assert!(ui.click(c.btnTela.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "parou", move |ui| {
        !gerenciador.atual().telas.contains(&EU)
            && !chamando::componentes(ui).is_some_and(|c| c.lblVendoSuaTela.visible(ui))
    });
    assert_eq!(cena.captura().last().map(String::as_str), Some("parar"));
    assert!(escolha::aberta(cena.ui()).is_none(), "parar não abre a escolha");
    assert_eq!(c.btnTela.style(cena.ui()), ButtonStyle::Pilula);
}

#[test]
fn sem_a_captura_no_app_a_pilula_fica_travada() {
    let mut cena = Cena::montar(false);
    let c = cena.atendida();
    let ui = cena.ui();
    assert!(c.btnTela.visible(ui), "à mostra na ativa");
    assert!(!c.btnTela.enabled(ui), "travada: não há captura");
    assert!(!cena.gerenciador.pode_compartilhar_tela());
    assert!(escolha::aberta(cena.ui()).is_none());
}

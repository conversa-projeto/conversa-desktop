//! Os controles da chamada (TODO 6.15, FC-714, CHA-11; K `feature/chamada` `TelaChamada.kt`; W
//! `CallWindow.vue`, `CallControlButton.vue`), sem janela: o gerenciador do núcleo com a mídia
//! falsa (o microfone e a câmera "abrem", e nada sai do computador), o toque sobre o `LacoFalso`
//! (nada toca) e o servidor e o socket falsos (nenhuma chamada de verdade).
//!
//! - atendida, a janela da chamada mostra o cabeçalho ("Em chamada", a duração `mm:ss`, o tipo e
//!   as pessoas) e as pílulas;
//! - o microfone, a câmera e o som ficam **vermelhos desligados** (o estilo `pilula_desligada`, o
//!   `chamada_encerrar` da paleta); a tela, o chat e o ponteiro, **azuis ligados** (o
//!   `pilula_ligada`, a `primaria`); cada uma com o nome e o estado para o Narrador;
//! - **atender e desligar só pelo teclado**: o Tab chega ao "Atender" da recebida, o Enter atende;
//!   na janela da chamada, o Tab passa pelas pílulas até o botão vermelho, e o Enter sai;
//! - os atalhos da janela: Ctrl+Shift+O, a câmera; Ctrl+Shift+H, sair; o Ctrl+Shift+M (8.10) muda
//!   o microfone com a tecla vinda da janela da chamada.
//!
//! As regras das pílulas, uma a uma, estão nos testes de unidade do `telas::chamada::chamando`; o
//! som no gerenciador, no `conversa-chamada` (`tests/gerenciador.rs`).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{
    ComponentId, EventArgs, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, PropValue, Ui, WindowCommand,
};
use aylis::prelude::{BorderStyle, FormPosition};
use conversa::generated::{ButtonStyle, FrmChamadaRecebida, FrmChamandoComponents, FrmPrincipal, PanelStyle};
use conversa::telas::chamada::chamando;
use conversa::telas::chamada::ligacao;
use conversa::telas::chamada::miniatura;
use conversa::telas::chamada::usar_o_gerenciador;
use conversa_banco::Banco;
use conversa_chamada::falsos::{Diario, MidiaFalsa};
use conversa_chamada::{EstadoChamada, FaseChamada, GerenciadorChamadas, MidiaLocal, ToqueDoComputador};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::LacoFalso;
use conversa_modelo::RelogioDoSistema;
use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::miniatura::{BarraDaMiniatura, BotaoDaMiniatura};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use regex::Regex;

const PRAZO: Duration = Duration::from_secs(10);
/// O bastante para algo que não devia acontecer aparecer.
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-dos-controles";
const RECEBIDA_DO_BRUNO: &str = r#"{"tipo":51,"chamada_id":20,"usuario_id":8}"#;
const SAIR: &str = "/api/chamada/sair";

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

/// Os dados da chamada 20 do Bruno (a *fixture* do doc 01 §9) com o `tipo` (1 áudio, 2 vídeo).
fn dados_da_chamada(tipo: i64) -> String {
    let mut dados = fixtures::ler_json("chamada-recebida.json");
    dados["tipo"] = tipo.into();
    dados.to_string()
}

/// O servidor falso: a ressincronização vazia, os dados da chamada 20 (o teste troca o tipo) e as
/// ações da chamada.
fn servidor(rt: &tokio::runtime::Runtime) -> (ServidorHttpFalso, Arc<Mutex<String>>) {
    let http = rt.block_on(ServidorHttpFalso::subir());
    let dados = Arc::new(Mutex::new(dados_da_chamada(1)));
    http.despachar({
        let dados = Arc::clone(&dados);
        move |r: &RequisicaoRecebida| match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/chamada/dados") => Some(RespostaFalsa::json(200, &travar(&dados))),
            ("GET", "/api/chamadas/pendentes") => Some(RespostaFalsa::json(200, "[]")),
            ("POST", caminho) if caminho.starts_with("/api/chamada/") => {
                Some(RespostaFalsa::json(200, &fixtures::ler("chamada-acao.json")))
            }
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            ("GET", "/api/chamadas") => Some(RespostaFalsa::json(200, "[]")),
            _ => sincronizacao_vazia(r),
        }
    });
    (http, dados)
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

/// O app de cada teste. A ordem dos campos é a do fim: o app (e o gerenciador dele) sai antes do
/// núcleo e do runtime.
struct Cena {
    app: aylis::Application,
    principal: ComponentId,
    gerenciador: GerenciadorChamadas,
    diario: Diario,
    /// A mídia falsa do gerenciador (o teste muda o áudio enviado).
    midia: Arc<MidiaFalsa>,
    conexao: ConexaoFalsa,
    _nucleo: Nucleo,
    http: ServidorHttpFalso,
    dados: Arc<Mutex<String>>,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    _rt: tokio::runtime::Runtime,
}

impl Cena {
    fn montar() -> Self {
        let rt = runtime();
        let (http, dados) = servidor(&rt);
        let pasta = tempfile::tempdir().expect("pasta");
        let socket = SocketFalso::novo();
        let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let laco = LacoFalso::default();
        let toque = ToqueDoComputador::novo(Arc::new(laco), None, Some(nucleo.nao_perturbe().clone()));
        let diario = Diario::default();
        let midia = Arc::new(MidiaFalsa::new(diario.clone()));
        let gerenciador = usar_o_gerenciador(ui, Arc::new(toque), Arc::clone(&midia) as _, Arc::new(RelogioDoSistema))
            .expect("o gerenciador liga");
        let principal = ui.find_path("frmPrincipal").expect("form principal");
        ui.show(principal).expect("abre");
        ui.process_posted();
        Self {
            app,
            principal,
            gerenciador,
            diario,
            midia,
            conexao,
            _nucleo: nucleo,
            http,
            dados,
            _socket: socket,
            _pasta: pasta,
            _rt: rt,
        }
    }

    fn ui(&mut self) -> &mut Ui {
        &mut self.app.ui
    }

    /// O Bruno liga, e a janela da recebida abre.
    fn tocando(&mut self) -> ComponentId {
        self.conexao.enviar(RECEBIDA_DO_BRUNO);
        esperar(self.ui(), "a janela da recebida", |ui| ligacao::aberta(ui).is_some());
        ligacao::aberta(self.ui()).map(|(form, _)| form).expect("a janela")
    }

    /// Espera a chamada ativa e a janela dela aberta, já na ativa.
    fn na_ativa(&mut self) -> FrmChamandoComponents {
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a chamada ativa com a janela", move |ui| {
            gerenciador.atual().fase == FaseChamada::Ativa
                && chamando::componentes(ui).is_some_and(|c| c.lblEstadoChamando.text(ui) == "Em chamada")
        });
        chamando::componentes(self.ui()).expect("a janela da chamada")
    }

    /// O Bruno liga, e eu atendo pelo botão da recebida.
    fn atendida(&mut self) -> FrmChamandoComponents {
        let form = self.tocando();
        let atender = FrmChamadaRecebida::components_of(self.ui(), form)
            .expect("a recebida")
            .btnAtender
            .id;
        assert!(self.ui().click(atender));
        self.na_ativa()
    }

    /// As linhas do diário da mídia falsa que começam com `comeco`.
    fn midia_com(&self, comeco: &str) -> Vec<String> {
        self.diario
            .linhas()
            .into_iter()
            .filter_map(|l| l.strip_prefix("midia: ").map(str::to_owned))
            .filter(|l| l.starts_with(comeco))
            .collect()
    }

    /// Espera chegarem ao servidor `quantos` `POST` no `caminho`.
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

fn tecla_com(key: Key, ctrl: bool, shift: bool) -> KeyEvent {
    KeyEvent {
        key,
        modifiers: Modifiers {
            ctrl,
            shift,
            ..Modifiers::default()
        },
        ..KeyEvent::default()
    }
}

/// Aperta a tecla na janela e deixa o que ela postou rodar.
fn apertar(ui: &mut Ui, janela: ComponentId, key: Key, ctrl: bool, shift: bool) {
    ui.key_down(janela, tecla_com(key, ctrl, shift));
    ui.key_up(janela, tecla_com(key, ctrl, shift));
    for _ in 0..3 {
        ui.process_posted();
        ui.update_layout();
    }
}

/// O Tab até o foco chegar a `alvo` (no máximo dez vezes): devolve quantos Tabs foram.
fn tab_ate(ui: &mut Ui, janela: ComponentId, alvo: ComponentId) -> usize {
    for vezes in 1..=10 {
        apertar(ui, janela, Key::Tab, false, false);
        if ui.focused(janela) == Some(alvo) {
            return vezes;
        }
    }
    panic!(
        "o Tab não chegou ao controle em dez vezes (foco em {:?})",
        ui.focused(janela)
    );
}

/// O valor de um estilo do tema do projeto (`app/themes/conversa-claro.json`).
fn do_tema(estilo: &str, campo: &str) -> String {
    let caminho = Path::new(env!("CARGO_MANIFEST_DIR")).join("../themes/conversa-claro.json");
    let tema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(caminho).expect("o tema")).expect("o JSON do tema");
    tema["styles"][estilo][campo]
        .as_str()
        .unwrap_or_else(|| panic!("o {campo} do {estilo}"))
        .to_owned()
}

#[test]
fn as_cores_das_pilulas_sao_as_da_paleta() {
    // Desligado (microfone, câmera, som): o vermelho de encerrar; ligado (tela, chat, ponteiro):
    // a cor principal; o resto, o botão da chamada.
    assert_eq!(do_tema("Button.pilula_desligada", "fill"), "chamada_encerrar");
    assert_eq!(do_tema("Button.pilula_ligada", "fill"), "primaria");
    assert_eq!(do_tema("Button.pilula", "fill"), "chamada_botao");
    assert_eq!(do_tema("Button.sair_da_chamada", "fill"), "chamada_encerrar");
}

#[test]
fn atendida_a_janela_mostra_o_cabecalho_a_duracao_e_as_pilulas() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();

    assert_eq!(c.lblEstadoChamando.text(ui), "Em chamada");
    assert_eq!(c.pnlPontoDaFase.style(ui), PanelStyle::PontoEmChamada, "o ponto verde");
    assert_eq!(c.lblSeloDoTipo.text(ui), "Áudio");
    assert!(
        Regex::new(r"^\d+ pessoas?$")
            .expect("regex")
            .is_match(&c.lblPessoasChamada.text(ui)),
        "{}",
        c.lblPessoasChamada.text(ui)
    );
    assert!(c.lblDuracaoChamada.visible(ui), "a duração na ativa");
    assert!(
        Regex::new(r"^\d\d:\d\d$")
            .expect("regex")
            .is_match(&c.lblDuracaoChamada.text(ui)),
        "mm:ss: {}",
        c.lblDuracaoChamada.text(ui)
    );
    assert!(c.tmrDuracaoChamada.enabled(ui), "o relógio de um segundo anda");
    assert_eq!(c.lblParaQuem.text(ui), "Bruno Lima");
    assert_eq!(c.lblTipoChamando.text(ui), "Somente Áudio");

    // As pílulas da chamada de áudio atendida com o microfone.
    assert!(c.btnMicrofone.visible(ui) && c.btnMicrofone.enabled(ui));
    assert_eq!(c.btnMicrofone.style(ui), ButtonStyle::Pilula);
    assert_eq!(c.btnMicrofone.accessible_name(ui), "Microfone ligado");
    assert_eq!(c.btnMicrofone.hint(ui), "Microfone (Ctrl+Shift+M)");
    // Na de áudio, a pílula da câmera é o "Ativar vídeo" (6.18, CHA-16; registro `2026-11-27-D0`).
    assert!(c.btnCamera.visible(ui) && c.btnCamera.enabled(ui), "o Ativar vídeo");
    assert_eq!(c.btnCamera.accessible_name(ui), "Ativar vídeo");
    assert_eq!(c.btnSom.style(ui), ButtonStyle::Pilula);
    assert_eq!(c.btnSom.accessible_name(ui), "Som ligado");
    assert!(
        c.btnTela.visible(ui) && !c.btnTela.enabled(ui),
        "Compartilhar tela: à mostra e travada"
    );
    assert_eq!(c.btnTela.style(ui), ButtonStyle::Pilula);
    assert_eq!(c.btnTela.accessible_name(ui), "Compartilhar tela");
    // O chat (6.21): à mostra e ativa na ativa, neutro com o painel fechado.
    assert!(c.btnChatDaChamada.visible(ui) && c.btnChatDaChamada.enabled(ui));
    assert_eq!(c.btnChatDaChamada.style(ui), ButtonStyle::Pilula);
    assert_eq!(c.btnChatDaChamada.accessible_name(ui), "Abrir o chat da chamada");
    assert!(!c.btnPonteiro.visible(ui), "sem tela de ninguém, sem ponteiro");
    assert_eq!(c.btnDesligar.accessible_name(ui), "Sair da chamada");
    assert_eq!(c.btnDesligar.style(ui), ButtonStyle::SairDaChamada);
}

#[test]
fn o_microfone_e_o_som_ficam_vermelhos_desligados_e_voltam() {
    let mut cena = Cena::montar();
    let c = cena.atendida();

    assert!(cena.ui().click(c.btnMicrofone.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "o microfone desligado", move |ui| {
        !gerenciador.atual().microfone_ligado && c.btnMicrofone.style(ui) == ButtonStyle::PilulaDesligada
    });
    let ui = cena.ui();
    assert_eq!(c.btnMicrofone.accessible_name(ui), "Microfone desligado");
    assert_eq!(c.btnMicrofone.icon(ui), "heroicons:microfone-desligado");

    assert!(cena.ui().click(c.btnSom.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "o som desligado", move |ui| {
        !gerenciador.atual().som_ligado && c.btnSom.style(ui) == ButtonStyle::PilulaDesligada
    });
    let ui = cena.ui();
    assert_eq!(c.btnSom.accessible_name(ui), "Som desligado");
    assert_eq!(c.btnSom.icon(ui), "heroicons:alto-falante-mudo");

    assert!(cena.ui().click(c.btnMicrofone.id));
    assert!(cena.ui().click(c.btnSom.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "os dois de volta", move |ui| {
        let e = gerenciador.atual();
        e.microfone_ligado
            && e.som_ligado
            && c.btnMicrofone.style(ui) == ButtonStyle::Pilula
            && c.btnSom.style(ui) == ButtonStyle::Pilula
    });
    assert_eq!(cena.midia_com("microfone"), ["microfone false", "microfone true"]);
    assert_eq!(cena.midia_com("som"), ["som false", "som true"]);
}

/// O microfone ligado sem som por 5 s (registro `2026-11-28-62`): a mídia falsa diz o nível zero,
/// o gerenciador liga o aviso e a janela o mostra, com a dica; o mudo o tira, e o som que volta
/// também. Leva uns 6 s de relógio de verdade (a regra espera os 5 s).
#[test]
fn o_microfone_sem_som_mostra_o_aviso_na_janela_e_o_mudo_ou_o_som_o_tiram() {
    let mut cena = Cena::montar();
    let silencio = |energia_total: f64, nivel: f64| {
        Some(conversa_chamada::AudioDoMicrofone {
            com_fonte: true,
            nivel,
            energia_total,
            pacotes: 100,
            bytes: 8_000,
        })
    };
    cena.midia.configurar(|m| m.audio = silencio(0.0, 0.0));
    let c = cena.atendida();
    assert!(!c.pnlAvisoDoMicrofone.visible(cena.ui()), "ainda não: menos de 5 s");

    esperar(cena.ui(), "o aviso do microfone sem som", move |ui| {
        c.pnlAvisoDoMicrofone.visible(ui)
    });
    let ui = cena.ui();
    assert_eq!(c.lblAvisoDoMicrofone.text(ui), "Seu microfone não está captando som");
    assert_eq!(
        c.lblDicaDoMicrofone.text(ui),
        "Confira o microfone escolhido em Configurações › Chamadas e dispositivos, ou se outro app está usando o microfone"
    );

    // Mudo de propósito: o aviso sai na hora.
    assert!(cena.ui().click(c.btnMicrofone.id));
    esperar(cena.ui(), "o aviso fora com o mudo", move |ui| {
        !c.pnlAvisoDoMicrofone.visible(ui)
    });

    // Ligado de novo e com som: o aviso não volta.
    cena.midia.configurar(|m| m.audio = silencio(0.4, 0.05));
    assert!(cena.ui().click(c.btnMicrofone.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "o microfone ligado", move |_| {
        gerenciador.atual().microfone_ligado
    });
    let fim = Instant::now() + Duration::from_secs(6);
    while Instant::now() < fim {
        cena.ui().process_posted();
        assert!(!c.pnlAvisoDoMicrofone.visible(cena.ui()), "com som, sem aviso");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// O aviso pelo estado, sem esperar o tempo: o microfone que não abriu ("Não foi possível usar o
/// microfone") e o sem som; o mudo nunca avisa.
#[test]
fn o_aviso_do_microfone_pelo_estado_na_janela() {
    let mut cena = Cena::montar();
    let ui = cena.ui();
    let sem_som = EstadoChamada {
        microfone_sem_som: true,
        ..ativa_de_video(&[])
    };
    chamando::ao_mudar(ui, &sem_som);
    let c = chamando::componentes(ui).expect("a janela");
    assert!(c.pnlAvisoDoMicrofone.visible(ui));
    assert_eq!(c.lblAvisoDoMicrofone.text(ui), "Seu microfone não está captando som");

    let mudo = EstadoChamada {
        microfone_ligado: false,
        ..sem_som.clone()
    };
    chamando::ao_mudar(ui, &mudo);
    assert!(!c.pnlAvisoDoMicrofone.visible(ui), "mudo de propósito");

    let falhou = EstadoChamada {
        midia_local: MidiaLocal::Nenhuma,
        microfone_ligado: false,
        microfone_falhou: true,
        ..ativa_de_video(&[])
    };
    chamando::ao_mudar(ui, &falhou);
    assert!(c.pnlAvisoDoMicrofone.visible(ui));
    assert_eq!(c.lblAvisoDoMicrofone.text(ui), "Não foi possível usar o microfone");
    assert!(c.lblDicaDoMicrofone.visible(ui));

    chamando::ao_mudar(ui, &ativa_de_video(&[]));
    assert!(!c.pnlAvisoDoMicrofone.visible(ui));
    chamando::ao_mudar(ui, &EstadoChamada::default());
}

/// A chamada de vídeo no estado de `quem_compartilha` (eu sou a 7), para a janela sem o servidor.
fn ativa_de_video(telas: &[i64]) -> EstadoChamada {
    let participante = |usuario_id: i64, nome: &str| ParticipanteChamada {
        usuario_id,
        nome: nome.into(),
        status: StatusParticipante::Entrou,
        entrou_em: None,
        saiu_em: None,
        recusou_em: None,
    };
    EstadoChamada {
        fase: FaseChamada::Ativa,
        chamada_id: Some(30),
        dados: Some(Chamada {
            id: 30,
            tipo: TipoChamada::Video,
            status: StatusChamada::Pendente,
            criado_em: None,
            criado_por: Some(8),
            iniciada: None,
            finalizada: None,
            conversa_chat_id: None,
            participantes: vec![
                participante(7, "Ana Souza"),
                participante(8, "Bruno Lima"),
                participante(9, "Conceição Dias"),
            ],
        }),
        tipo: TipoChamada::Video,
        remetente_id: Some(8),
        midia_local: MidiaLocal::AudioVideo,
        microfone_ligado: true,
        camera_ligada: true,
        ativa_desde: Some(time::OffsetDateTime::now_utc() - time::Duration::seconds(3_725)),
        telas: telas.iter().copied().collect(),
        ..EstadoChamada::default()
    }
}

#[test]
fn a_tela_fica_azul_compartilhando_e_o_ponteiro_aparece_com_a_tela_de_outro() {
    let mut cena = Cena::montar();
    let ui = cena.ui();
    chamando::ao_mudar(ui, &ativa_de_video(&[7]));
    let c = chamando::componentes(ui).expect("a janela");
    assert_eq!(
        c.btnTela.style(ui),
        ButtonStyle::PilulaLigada,
        "azul: eu compartilhando"
    );
    assert_eq!(c.btnTela.accessible_name(ui), "Compartilhando a tela");
    assert!(!c.btnPonteiro.visible(ui), "na minha tela não há ponteiro");
    assert_eq!(c.btnCamera.style(ui), ButtonStyle::Pilula, "a câmera ligada");
    assert_eq!(c.lblSeloDoTipo.text(ui), "Vídeo");
    assert_eq!(c.lblPessoasChamada.text(ui), "3 pessoas");
    assert!(
        c.lblDuracaoChamada.text(ui).starts_with("01:02:0"),
        "hh:mm:ss depois de uma hora: {}",
        c.lblDuracaoChamada.text(ui)
    );

    chamando::ao_mudar(ui, &ativa_de_video(&[8]));
    assert_eq!(c.btnTela.style(ui), ButtonStyle::Pilula);
    assert!(c.btnPonteiro.visible(ui), "o Bruno compartilha: o ponteiro aparece");
    assert_eq!(c.btnPonteiro.style(ui), ButtonStyle::Pilula, "desligado");

    // A câmera desligada fica vermelha.
    let sem_camera = EstadoChamada {
        camera_ligada: false,
        ..ativa_de_video(&[])
    };
    chamando::ao_mudar(ui, &sem_camera);
    assert_eq!(c.btnCamera.style(ui), ButtonStyle::PilulaDesligada);
    assert_eq!(c.btnCamera.accessible_name(ui), "Câmera desligada");
    chamando::ao_mudar(ui, &EstadoChamada::default());
    assert!(chamando::aberta(ui).is_none());
}

#[test]
fn atender_e_desligar_so_pelo_teclado() {
    let mut cena = Cena::montar();
    let recebida = cena.tocando();
    let r = FrmChamadaRecebida::components_of(cena.ui(), recebida).expect("a recebida");
    // A pessoa chega à janela (Alt+Tab) e aperta o Tab: o primeiro é o "Atender".
    let ui = cena.ui();
    assert_eq!(tab_ate(ui, recebida, r.btnAtender.id), 1, "o Tab começa no Atender");
    assert_eq!(r.btnAtender.accessible_name(ui), "Atender", "o nome para o Narrador");
    assert_eq!(r.btnRecusar.accessible_name(ui), "Recusar");
    apertar(ui, recebida, Key::Enter, false, false);
    let c = cena.na_ativa();
    cena.esperar_as_chegadas("/api/chamada/entrar", 1);

    // Na janela da chamada, o Tab passa pelas pílulas na ordem e chega ao botão vermelho.
    let janela = c.form.id;
    let ui = cena.ui();
    assert_eq!(tab_ate(ui, janela, c.btnMicrofone.id), 1, "o Tab começa no microfone");
    let tabs = tab_ate(ui, janela, c.btnDesligar.id);
    assert!(
        tabs <= 5,
        "microfone, o Ativar vídeo (6.18), som, o chat (6.21), o adicionar (6.26) e o botão \
         vermelho (as travadas ficam de fora): {tabs}"
    );
    apertar(ui, janela, Key::Enter, false, false);
    cena.esperar_as_chegadas(SAIR, 1);
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "a chamada acabou e a janela fechou", move |ui| {
        gerenciador.atual().fase == FaseChamada::Inativo && chamando::aberta(ui).is_none()
    });
}

#[test]
fn na_janela_da_chamada_o_ctrl_shift_o_muda_a_camera_e_o_ctrl_shift_h_sai() {
    let mut cena = Cena::montar();
    *travar(&cena.dados) = dados_da_chamada(2);
    let c = cena.atendida();
    let janela = c.form.id;
    assert!(c.btnCamera.visible(cena.ui()));
    assert_eq!(
        c.btnCamera.style(cena.ui()),
        ButtonStyle::Pilula,
        "a câmera abriu ligada"
    );

    apertar(cena.ui(), janela, Key::Char('O'), true, true);
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "a câmera desligada", move |ui| {
        !gerenciador.atual().camera_ligada && c.btnCamera.style(ui) == ButtonStyle::PilulaDesligada
    });
    assert_eq!(cena.midia_com("camera"), ["camera false"]);
    assert!(cena.http.recebidas_em("POST", SAIR).is_empty());

    // O Ctrl+Shift+M (8.10) vale com a tecla vinda desta janela.
    apertar(cena.ui(), janela, Key::Char('M'), true, true);
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "o microfone desligado", move |ui| {
        !gerenciador.atual().microfone_ligado && c.btnMicrofone.style(ui) == ButtonStyle::PilulaDesligada
    });

    apertar(cena.ui(), janela, Key::Char('H'), true, true);
    cena.esperar_as_chegadas(SAIR, 1);
    sossegar(cena.ui());
    assert_eq!(cena.http.recebidas_em("POST", SAIR).len(), 1, "um sair só");
}

#[test]
fn o_ctrl_shift_h_na_janela_principal_nao_desliga() {
    let mut cena = Cena::montar();
    cena.atendida();
    let principal = cena.principal;
    apertar(cena.ui(), principal, Key::Char('H'), true, true);
    sossegar(cena.ui());
    assert!(
        cena.http.recebidas_em("POST", SAIR).is_empty(),
        "o sair é só da janela da chamada"
    );
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Ativa);
}

// --- A janela flutuante e a faixa "Voltar para a chamada" (TODO 6.17, FC-717, CHA-13) ---

/// Um clique do botão principal no ponto (`vezes`: 2 é o duplo clique).
fn apertar_o_mouse(ui: &mut Ui, janela: ComponentId, x: f32, y: f32, vezes: u8) {
    let evento = PointerEvent {
        position: PointF::new(x, y),
        button: PointerButton::Primary,
        click_count: vezes,
        ..PointerEvent::default()
    };
    ui.pointer_down(janela, evento);
    ui.pointer_up(janela, evento);
    ui.process_posted();
}

#[test]
fn a_janela_e_sem_borda_no_canto_superior_direito_por_cima_e_com_o_minimo_de_320_por_240() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();
    let form = c.form;
    assert_eq!(
        form.border_style(ui),
        BorderStyle::Custom,
        "sem a barra do sistema, com as bordas"
    );
    assert_eq!(form.position(ui), FormPosition::TopRight);
    assert!(form.topmost(ui), "por cima das outras");
    assert_eq!((form.width(ui), form.height(ui)), (420.0, 350.0));
    assert_eq!((form.min_width(ui), form.min_height(ui)), (320.0, 240.0));
    assert_eq!(ui.form_owner(form.id), None, "independente da principal");
}

#[test]
fn arrastar_pelo_cabecalho_move_a_janela_e_o_duplo_clique_expande() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let janela = c.form.id;
    let ui = cena.ui();
    ui.update_layout();
    let _ = ui.take_window_commands();

    // Sobre o texto do cabeçalho (o rótulo deixa o clique passar): arrasta.
    apertar_o_mouse(ui, janela, 120.0, 20.0, 1);
    assert_eq!(ui.take_window_commands(), [(janela, WindowCommand::StartDrag)]);
    apertar_o_mouse(ui, janela, 120.0, 20.0, 2);
    assert!(
        ui.take_window_commands()
            .contains(&(janela, WindowCommand::ToggleMaximize))
    );
    // No meio da janela, nada.
    apertar_o_mouse(ui, janela, 200.0, 180.0, 1);
    assert!(
        !ui.take_window_commands()
            .iter()
            .any(|(_, comando)| *comando == WindowCommand::StartDrag),
        "só o cabeçalho arrasta"
    );
}

#[test]
fn os_botoes_do_cabecalho_minimizam_expandem_e_tiram_de_cima_sem_desligar() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let janela = c.form.id;
    let ui = cena.ui();
    let _ = ui.take_window_commands();

    assert_eq!(c.btnMinimizarChamada.accessible_name(ui), "Minimizar");
    assert!(ui.click(c.btnMinimizarChamada.id));
    ui.process_posted();
    assert!(ui.take_window_commands().contains(&(janela, WindowCommand::Minimize)));

    assert_eq!(c.btnExpandirChamada.accessible_name(ui), "Expandir");
    assert!(ui.click(c.btnExpandirChamada.id));
    ui.process_posted();
    assert!(
        ui.take_window_commands()
            .contains(&(janela, WindowCommand::ToggleMaximize))
    );

    assert_eq!(c.btnFixarChamada.accessible_name(ui), "Deixar de manter por cima");
    assert!(ui.click(c.btnFixarChamada.id));
    ui.process_posted();
    assert!(!c.form.topmost(ui), "deixou de ficar por cima");
    assert!(
        ui.take_window_commands()
            .contains(&(janela, WindowCommand::UpdateLevel))
    );
    assert_eq!(c.btnFixarChamada.accessible_name(ui), "Manter por cima");
    assert_eq!(c.btnFixarChamada.icon(ui), "material:keep");
    assert!(ui.click(c.btnFixarChamada.id));
    ui.process_posted();
    assert!(c.form.topmost(ui), "por cima de novo");

    sossegar(cena.ui());
    assert!(cena.http.recebidas_em("POST", SAIR).is_empty(), "nada disso desliga");
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Ativa);
    assert_eq!(chamando::aberta(cena.ui()), Some(janela));
}

#[test]
fn a_faixa_aparece_na_principal_durante_a_chamada_traz_a_janela_e_some_no_fim() {
    let mut cena = Cena::montar();
    let p = FrmPrincipal::components(cena.ui()).expect("a principal");
    assert!(!p.pnlFaixaDaChamada.visible(cena.ui()), "sem chamada, sem faixa");

    let c = cena.atendida();
    let janela = c.form.id;
    let ui = cena.ui();
    // A faixa acompanha o estado do gerenciador, que chega à tela pela fila: espera, sem contar com
    // a máquina folgada (falhou uma vez na bateria inteira, com o disco ocupado).
    esperar(ui, "a faixa na ativa", |ui| p.pnlFaixaDaChamada.visible(ui));
    assert_eq!(p.btnVoltarParaAChamada.text(ui), "Voltar para a chamada");
    assert!(p.lblDuracaoNaFaixa.visible(ui), "a duração na ativa");
    let duracao = p.lblDuracaoNaFaixa.text(ui);
    assert!(
        Regex::new(r"^\d\d:\d\d$").expect("regex").is_match(&duracao),
        "{duracao}"
    );
    assert_eq!(
        p.btnVoltarParaAChamada.accessible_name(ui),
        format!("Voltar para a chamada ({duracao})")
    );

    // Minimizada pelo cabeçalho, a faixa a traz de volta para a frente.
    assert!(ui.click(c.btnMinimizarChamada.id));
    ui.process_posted();
    let _ = ui.take_window_commands();
    assert!(ui.click(p.btnVoltarParaAChamada.id));
    ui.process_posted();
    let comandos = ui.take_window_commands();
    assert!(comandos.contains(&(janela, WindowCommand::Show)), "{comandos:?}");
    assert!(
        comandos
            .iter()
            .any(|(form, comando)| *form == janela && *comando != WindowCommand::Show),
        "e vem para a frente: {comandos:?}"
    );

    // O fim da chamada tira a faixa.
    assert!(cena.ui().click(c.btnDesligar.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "o fim, sem a faixa", move |ui| {
        gerenciador.atual().fase == FaseChamada::Inativo && !p.pnlFaixaDaChamada.visible(ui)
    });
}

#[test]
fn os_botoes_da_miniatura_sao_o_microfone_a_camera_e_sair() {
    let mut cena = Cena::montar();
    *travar(&cena.dados) = dados_da_chamada(2);
    let c = cena.atendida();
    let tsk = c.tskChamando;
    // Os botões são do app (o `telas::chamada::miniatura`, o contorno da IR-80): o `buttons` do
    // Aylis fica vazio, para ele não pôr os dele; o evento liga do mesmo jeito.
    assert!(tsk.buttons(cena.ui()).is_empty());

    cena.ui().fire(
        tsk.id,
        "on_button",
        &EventArgs::Value(PropValue::Int(chamando::MINIATURA_MICROFONE)),
    );
    cena.ui().fire(
        tsk.id,
        "on_button",
        &EventArgs::Value(PropValue::Int(chamando::MINIATURA_CAMERA)),
    );
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "o microfone e a câmera desligados", move |_| {
        let e = gerenciador.atual();
        !e.microfone_ligado && !e.camera_ligada
    });
    assert!(cena.http.recebidas_em("POST", SAIR).is_empty());

    cena.ui().fire(
        tsk.id,
        "on_button",
        &EventArgs::Value(PropValue::Int(chamando::MINIATURA_SAIR)),
    );
    cena.esperar_as_chegadas(SAIR, 1);
}

/// A barra da miniatura de mentira (6.17, CHA-13): guarda o que o app pediu, sem o Windows.
#[derive(Default)]
struct BarraFalsa {
    pedidos: Mutex<Vec<String>>,
    postos: Mutex<Vec<Vec<BotaoDaMiniatura>>>,
}

impl BarraFalsa {
    fn pedidos(&self) -> Vec<String> {
        travar(&self.pedidos).clone()
    }

    fn ultimos(&self) -> Option<Vec<BotaoDaMiniatura>> {
        travar(&self.postos).last().cloned()
    }
}

impl BarraDaMiniatura for BarraFalsa {
    fn definir(&self, hwnd: isize, botoes: &[BotaoDaMiniatura]) -> bool {
        travar(&self.pedidos).push(format!("definir {hwnd}"));
        travar(&self.postos).push(botoes.to_vec());
        true
    }

    fn botao_recriado(&self, hwnd: isize) {
        travar(&self.pedidos).push(format!("recriado {hwnd}"));
    }

    fn esquecer(&self, hwnd: isize) {
        travar(&self.pedidos).push(format!("esquecer {hwnd}"));
    }
}

/// O `hwnd` de mentira: o número do form.
fn hwnd_falso(form: ComponentId) -> Option<isize> {
    isize::try_from(form.to_u64()).ok()
}

/// (número, aparece, aperta, a dica) de cada botão.
fn resumo_da_miniatura(botoes: &[BotaoDaMiniatura]) -> Vec<(u32, bool, bool, String)> {
    botoes
        .iter()
        .map(|b| (b.id, b.visivel, b.ativo, b.dica.clone()))
        .collect()
}

#[test]
fn a_miniatura_mostra_os_tres_botoes_com_os_icones_e_segue_o_mudo() {
    let mut cena = Cena::montar();
    let barra = Arc::new(BarraFalsa::default());
    miniatura::usar_a_miniatura(cena.ui(), Arc::clone(&barra) as _, hwnd_falso, None);
    *travar(&cena.dados) = dados_da_chamada(2);
    let c = cena.atendida();
    let janela = hwnd_falso(c.form.id).expect("o hwnd");
    let primeiros = barra.ultimos().expect("os botões foram postos");
    assert_eq!(
        resumo_da_miniatura(&primeiros),
        [
            (0, true, true, "Microfone ligado".to_owned()),
            (1, true, true, "Câmera ligada".to_owned()),
            (2, true, true, "Sair da chamada".to_owned()),
        ]
    );
    assert!(
        primeiros.iter().all(|b| b.icone.as_ref().is_some_and(|i| {
            i.largura == miniatura::LADO_DO_ICONE && i.pixels.iter().skip(3).step_by(4).any(|&a| a > 0)
        })),
        "cada botão com o ícone desenhado"
    );
    assert!(barra.pedidos().iter().all(|p| *p == format!("definir {janela}")));

    // O mudo pelo próprio botão da miniatura: o ícone e a dica mudam.
    let antes = barra.pedidos().len();
    cena.ui().fire(
        c.tskChamando.id,
        "on_button",
        &EventArgs::Value(PropValue::Int(chamando::MINIATURA_MICROFONE)),
    );
    let b = Arc::clone(&barra);
    esperar(cena.ui(), "o microfone desligado na miniatura", move |_| {
        b.ultimos()
            .is_some_and(|botoes| botoes[0].dica == "Microfone desligado")
    });
    let mudo = barra.ultimos().expect("os botões");
    assert_ne!(mudo[0].icone, primeiros[0].icone, "o mic_off no lugar do mic");
    assert_eq!(mudo[2], primeiros[2], "o sair não mudou");
    sossegar(cena.ui());
    let depois = barra.pedidos().len();
    assert!(depois > antes);

    // O mesmo estado de novo não vai ao Windows.
    let estado = cena.gerenciador.atual();
    chamando::ao_mudar(cena.ui(), &estado);
    assert_eq!(barra.pedidos().len(), depois, "nada mudou, nada vai");

    // O botão da janela nasceu de novo (o Explorer reiniciou): tudo vai de novo.
    miniatura::botao_criado(cena.ui(), c.form.id);
    let pedidos = barra.pedidos();
    assert_eq!(
        pedidos[depois..],
        [format!("recriado {janela}"), format!("definir {janela}")]
    );

    // O fim da chamada solta a janela.
    assert!(cena.ui().click(c.btnDesligar.id));
    let b = Arc::clone(&barra);
    esperar(cena.ui(), "a janela esquecida", move |_| {
        b.pedidos().contains(&format!("esquecer {janela}"))
    });
}

#[test]
fn na_chamada_de_audio_a_camera_da_miniatura_e_o_ativar_video() {
    // A miniatura segue a pílula (registro `2026-11-27-E0`), e a pílula da câmera na de áudio é o
    // "Ativar vídeo" (6.18, CHA-16; registro `2026-11-27-D0`).
    let mut cena = Cena::montar();
    let barra = Arc::new(BarraFalsa::default());
    miniatura::usar_a_miniatura(cena.ui(), Arc::clone(&barra) as _, hwnd_falso, None);
    cena.atendida();
    let botoes = barra.ultimos().expect("os botões foram postos");
    let ids: Vec<u32> = botoes.iter().map(|b| b.id).collect();
    assert_eq!(ids, [0, 1, 2], "os três, sempre (o Windows não aceita mais depois)");
    assert!(botoes[1].visivel && botoes[1].ativo, "o Ativar vídeo");
    assert_eq!(botoes[1].dica, "Ativar vídeo");
    assert!(botoes[0].visivel && botoes[2].visivel);
}

/// CHA-23: o som dos outros toca na mídia, no núcleo, e não depende da janela da chamada:
/// minimizar a janela, fechá-la (o Alt+F4 só minimiza: a faixa "Voltar para a chamada" a traz) e
/// esconder a principal na bandeja não calam, não soltam e não encerram nada da mídia.
#[test]
fn minimizar_fechar_a_janela_e_a_principal_na_bandeja_nao_mexem_no_audio_dos_outros() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let janela = c.form.id;
    let principal = cena.principal;
    sossegar(cena.ui());
    cena.diario.limpar();

    let ui = cena.ui();
    assert!(ui.click(c.btnMinimizarChamada.id));
    ui.process_posted();
    ui.window_command(janela, WindowCommand::Minimize);
    // O "×" (o Alt+F4): o `on_close_query` recusa, e a janela só minimiza.
    ui.close(janela);
    ui.window_command(principal, WindowCommand::Hide);
    sossegar(cena.ui());

    for peca in ["som", "desconectar", "encerrar", "apagar_os_recursos"] {
        assert!(
            cena.midia_com(peca).is_empty(),
            "a janela mexeu na mídia ({peca}): {:?}",
            cena.diario.linhas()
        );
    }
    let atual = cena.gerenciador.atual();
    assert_eq!(atual.fase, FaseChamada::Ativa);
    assert!(atual.som_ligado, "o som dos outros continua");
    assert_eq!(
        chamando::aberta(cena.ui()),
        Some(janela),
        "a janela continua (minimizada)"
    );
}
// --- As fotos ---

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

fn assentar(h: &mut aylis::headless::Headless) {
    for _ in 0..10 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela de `estado`, desenhada fora da tela (o PNG).
fn foto_da_janela(h: &mut aylis::headless::Headless, estado: &EstadoChamada) -> Vec<u8> {
    chamando::ao_mudar(&mut h.ui, &EstadoChamada::default());
    // O encerrando só muda a janela aberta: ela abre na ativa antes.
    if estado.fase == FaseChamada::Encerrando {
        let ativa = EstadoChamada {
            fase: FaseChamada::Ativa,
            ..estado.clone()
        };
        chamando::ao_mudar(&mut h.ui, &ativa);
    }
    chamando::ao_mudar(&mut h.ui, estado);
    let form = chamando::aberta(&h.ui).expect("a janela da foto");
    h.set_form(form);
    assentar(h);
    let _ = h.render_png();
    h.render_png_scaled(1.5).expect("o renderizador fora da tela")
}

/// As fotos da janela da chamada: chamando, a ativa de áudio com o microfone e o som desligados,
/// a de vídeo com a minha tela e a de vídeo com a tela do outro (o ponteiro), e o encerrando. Não
/// rodam com os outros: `cargo test -p conversa --test controles_da_chamada fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_controles() {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let cena = Cena::montar();
    let mut h = cena.app.headless();
    let chamando_audio = EstadoChamada {
        fase: FaseChamada::Chamando,
        ativa_desde: None,
        tipo: TipoChamada::Audio,
        midia_local: MidiaLocal::Audio,
        telas: Default::default(),
        ..ativa_de_video(&[])
    };
    let mudo = EstadoChamada {
        fase: FaseChamada::Ativa,
        ativa_desde: Some(time::OffsetDateTime::now_utc() - time::Duration::seconds(65)),
        microfone_ligado: false,
        som_ligado: false,
        ..chamando_audio.clone()
    };
    let encerrando = EstadoChamada {
        fase: FaseChamada::Encerrando,
        ..mudo.clone()
    };
    for (nome, estado) in [
        ("chamada-chamando", chamando_audio),
        ("chamada-mudo-e-sem-som", mudo),
        ("chamada-video-minha-tela", ativa_de_video(&[7])),
        (
            "chamada-video-tela-do-outro-sem-camera",
            EstadoChamada {
                camera_ligada: false,
                ..ativa_de_video(&[8])
            },
        ),
        ("chamada-encerrando", encerrando),
        // Os avisos do microfone (registro `2026-11-28-62`).
        (
            "chamada-microfone-sem-som",
            EstadoChamada {
                microfone_sem_som: true,
                ..ativa_de_video(&[])
            },
        ),
        (
            "chamada-microfone-nao-abriu",
            EstadoChamada {
                midia_local: MidiaLocal::Nenhuma,
                microfone_ligado: false,
                camera_ligada: false,
                microfone_falhou: true,
                ..ativa_de_video(&[])
            },
        ),
    ] {
        let png = foto_da_janela(&mut h, &estado);
        std::fs::write(fotos.join(format!("{nome}.png")), png).expect("a foto");
    }

    // A janela no mínimo (320×240, a vista estreita: sem o selo das pessoas).
    let video = ativa_de_video(&[]);
    let _ = foto_da_janela(&mut h, &video);
    let c = chamando::componentes(&h.ui).expect("a janela");
    c.form.set_width(&mut h.ui, 320.0);
    c.form.set_height(&mut h.ui, 240.0);
    assentar(&mut h);
    let _ = h.render_png();
    let minima = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("chamada-no-minimo.png"), minima).expect("a foto");

    // A faixa "Voltar para a chamada" no alto da principal.
    let principal = h.ui.find_path("frmPrincipal").expect("form principal");
    conversa::telas::chamada::faixa::ao_mudar(&mut h.ui, &video);
    h.set_form(principal);
    assentar(&mut h);
    let _ = h.render_png();
    let faixa = h.render_png_scaled(1.0).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("chamada-faixa-na-principal.png"), faixa).expect("a foto");
    chamando::ao_mudar(&mut h.ui, &EstadoChamada::default());
    conversa::telas::chamada::faixa::ao_mudar(&mut h.ui, &EstadoChamada::default());
}

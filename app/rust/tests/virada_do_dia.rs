//! Teste da 3.8 (`TODO.md`, FC-306, MSG-02; W `MessageList.vue`, K `ChatTela.kt`): o "Hoje" depois
//! da meia-noite, com o chat aberto na virada do dia, sem janela de verdade, com o banco em memória,
//! o servidor e o socket falsos e o relógio da tela controlado (nada espera a meia-noite de
//! verdade).
//! - o `tmrVirada` arma para a meia-noite local, com a folga; o disparo adiantado só arma de novo;
//! - na virada, os rótulos das linhas à mostra passam: o "Hoje" a "Ontem", e o "Ontem" à data;
//! - com a janela escondida, o temporizador para e nada muda; na volta de outro dia, a lista refaz.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa::generated::{FrmChatComponents, Label};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::virada;
use conversa::telas::janela_escondida;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::chat::formatar_dia;
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    RelogioControlado, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::json;
use time::macros::{date, time};
use time::{Date, OffsetDateTime, Time, UtcOffset};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-virada";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

/// O sábado e o domingo das duas mensagens; a virada é a do domingo para a segunda.
const SABADO: Date = date!(2026 - 11 - 14);
const DOMINGO: Date = date!(2026 - 11 - 15);
const SEGUNDA: Date = date!(2026 - 11 - 16);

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

/// `hora` de `dia` no fuso desta máquina (o app mostra o dia no fuso local).
fn local(dia: Date, hora: Time) -> OffsetDateTime {
    let aproximado = dia.with_time(hora).assume_utc();
    dia.with_time(hora)
        .assume_offset(conversa_registro::fuso_local(aproximado))
}

/// `momento` como o servidor manda (ISO-8601 em UTC, com o `Z`).
fn iso(momento: OffsetDateTime) -> String {
    let u = momento.to_offset(UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
        u.year(),
        u.month() as u8,
        u.day(),
        u.hour(),
        u.minute(),
        u.second()
    )
}

/// As duas mensagens do Bruno: uma ao meio-dia do sábado e uma ao meio-dia do domingo.
fn mensagens() -> String {
    let mensagem = |id: i64, dia: Date, texto: &str| {
        json!({
            "id": id, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": DIRETA,
            "inserida": iso(local(dia, time!(12:00))), "recebida": true, "visualizada": true,
            "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
        })
    };
    json!([
        mensagem(500, SABADO, "Bom sábado!"),
        mensagem(501, DOMINGO, "Bom domingo!")
    ])
    .to_string()
}

/// O servidor falso: a lista da *fixture*, os contatos, as permissões e as mensagens da direta.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let conversas = fixtures::ler("conversas-casos.json");
    let permissoes = serde_json::to_string(&[codigo::REAGIR, codigo::RESPONDER]).expect("as permissões");
    let mensagens = mensagens();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens))
        }
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(
            200,
            r#"[{"id":7,"nome":"Ana Souza","login":"ana.souza"},{"id":8,"nome":"Bruno Lima","login":"bruno"}]"#,
        )),
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &permissoes)),
        ("POST", "/api/conversa/gravando" | "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    _servidor: ServidorHttpFalso,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7), com a
/// lista e as permissões já chegadas.
fn cenario() -> Cenario {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(
                pasta.path().join("sessao.dat"),
                CifradorFalso,
            ))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            ler_as_permissoes: true,
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    let inicio = Instant::now();
    while !(nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA)
        && nucleo.permissoes().de_uso().atual().carregou())
    {
        assert!(inicio.elapsed() < PRAZO, "a direta e as permissões");
        std::thread::sleep(Duration::from_millis(5));
    }
    Cenario {
        _rt: rt,
        _servidor: servidor,
        _socket: socket,
        _pasta: pasta,
        nucleo,
    }
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`]: o que tinha de acontecer, aconteceu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da direta abertos, com as duas mensagens à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2
            && VirtualList::visible(ui, c.lstMensagens.id).len() == 2),
        "as duas mensagens à mostra"
    );
    sossegar(ui);
    (principal, c)
}

/// Os rótulos dos separadores de dia à mostra, pela ordem das linhas.
fn rotulos(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    let lista = c.lstMensagens.id;
    let visivel = |id: ComponentId| ui.control(id).is_some_and(|cb| cb.visible());
    (0..usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0))
        .filter_map(|i| {
            let dia = VirtualList::part(ui, lista, i, c.lytDia.id)?;
            let rotulo = VirtualList::part(ui, lista, i, c.lblDia.id)?;
            visivel(dia).then(|| Label { id: rotulo }.text(ui))
        })
        .collect()
}

/// A espera do `tmrVirada`, em milissegundos, com ele ligado (`None`: desligado).
fn armado(ui: &Ui, c: &FrmChatComponents) -> Option<f64> {
    c.tmrVirada.enabled(ui).then(|| c.tmrVirada.interval(ui))
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// Com o chat aberto às 23:59:30 do domingo, os separadores dizem "Ontem" (o sábado) e "Hoje" (o
/// domingo), e o `tmrVirada` espera 31 s. O disparo adiantado (o relógio ainda no domingo) só arma
/// de novo; na meia-noite, os rótulos passam a "sáb., 14/11/2026" e "Ontem", e ele arma para a
/// próxima. Com a janela escondida, ele para e nada muda; na volta, na terça, a lista refaz. O chat
/// aberto com a janela escondida só arma na volta.
#[test]
fn o_rotulo_do_dia_vira_na_meia_noite_e_na_volta_da_janela() {
    let quase = local(DOMINGO, time!(23:59:30));
    let relogio = RelogioControlado::em(quase);
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    virada::usar_o_relogio(ui, Arc::new(relogio.clone()));
    let (_, c) = abrir_o_chat(ui, &cenario.nucleo);
    let (sabado, domingo) = (formatar_dia(SABADO), formatar_dia(DOMINGO));

    assert_eq!(rotulos(ui, &c), ["Ontem", "Hoje"], "antes da meia-noite");
    let espera = f64::from(virada::espera_ate_a_virada(quase, conversa_registro::fuso_local));
    assert_eq!(armado(ui, &c), Some(espera), "armado para a meia-noite");
    assert!((30_000.0..=32_000.0).contains(&espera), "31 s: {espera}");

    // O disparo adiantado: o relógio da tela ainda no domingo. Nada muda, e ele arma de novo.
    relogio.avancar(time::Duration::seconds(20));
    ui.advance(espera / 1000.0);
    sossegar(ui);
    assert_eq!(rotulos(ui, &c), ["Ontem", "Hoje"], "o disparo adiantado não muda nada");
    let resto = armado(ui, &c).expect("armado de novo");
    assert!(
        (10_000.0..=12_000.0).contains(&resto),
        "o resto até a meia-noite: {resto}"
    );

    // A meia-noite.
    relogio.avancar(time::Duration::seconds(11));
    ui.advance(resto / 1000.0);
    assert!(
        esperar(ui, |ui| rotulos(ui, &c) == [sabado.as_str(), "Ontem"]),
        "depois da meia-noite: {:?}",
        rotulos(ui, &c)
    );
    let proxima = armado(ui, &c).expect("armado para a próxima");
    assert!(proxima > 23.0 * 3_600_000.0, "a próxima meia-noite: {proxima}");
    assert_eq!(virada::hoje(ui), SEGUNDA);

    // A janela escondida: o temporizador para, e o dia que vira não muda nada.
    janela_escondida::definir(ui, false);
    assert_eq!(armado(ui, &c), None, "parado com a janela escondida");
    relogio.avancar(time::Duration::hours(24));
    ui.advance(25.0 * 3600.0);
    sossegar(ui);
    assert_eq!(rotulos(ui, &c), [sabado.as_str(), "Ontem"], "escondida, nada muda");

    // A volta, na terça: a lista refaz, e ele arma de novo.
    janela_escondida::definir(ui, true);
    assert!(
        esperar(ui, |ui| rotulos(ui, &c) == [sabado.as_str(), domingo.as_str()]),
        "na volta: {:?}",
        rotulos(ui, &c)
    );
    assert!(armado(ui, &c).is_some(), "armado de novo na volta");

    // A volta no mesmo dia não refaz nada (os rótulos continuam), e ele arma de novo.
    janela_escondida::definir(ui, false);
    janela_escondida::definir(ui, true);
    sossegar(ui);
    assert_eq!(rotulos(ui, &c), [sabado.as_str(), domingo.as_str()]);
    assert!(armado(ui, &c).is_some());

    // O chat aberto com a janela escondida (um `conversa://` com o app na bandeja): parado até a
    // volta.
    chat::fechar(ui);
    janela_escondida::definir(ui, false);
    chat::abrir(ui, &cenario.nucleo, DIRETA).expect("o chat abre de novo");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto de novo");
    assert_eq!(armado(ui, &c), None, "aberto com a janela escondida, parado");
    janela_escondida::definir(ui, true);
    assert!(armado(ui, &c).is_some(), "e arma na volta");
}

/// As fotos da virada (o chat antes e depois da meia-noite), desenhadas pelo renderizador da
/// janela, fora da tela. Não roda com os outros testes: `cargo test -p conversa --test
/// virada_do_dia fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_virada() {
    let quase = local(DOMINGO, time!(23:59:30));
    let relogio = RelogioControlado::em(quase);
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    virada::usar_o_relogio(&mut h.ui, Arc::new(relogio.clone()));
    let (_, c) = abrir_o_chat(&mut h.ui, &cenario.nucleo);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let prefixo = std::env::var("CONVERSA_FOTOS_PREFIXO").unwrap_or_else(|_| "virada".to_owned());
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(format!("{prefixo}-{nome}.png")), png).expect("a foto gravada");
    };

    foto(&mut h, "antes");
    let espera = armado(&h.ui, &c).expect("armado");
    relogio.avancar(time::Duration::seconds(31));
    h.ui.advance(espera / 1000.0);
    let sabado = formatar_dia(SABADO);
    assert!(
        esperar(&mut h.ui, |ui| rotulos(ui, &c) == [sabado.as_str(), "Ontem"]),
        "depois da meia-noite"
    );
    foto(&mut h, "depois");
}

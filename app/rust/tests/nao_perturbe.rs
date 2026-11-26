//! Testes da 5.10 (`TODO.md`, FC-614, DSK-07): o "Não perturbe" no menu da bandeja, com a janela
//! de verdade do app (sem janela do Windows), o relógio controlado do núcleo e o servidor falso
//! (nada sai da máquina, nenhum som toca, nada pisca na barra de quem roda o teste: o
//! `PiscarFalso` só guarda os pedidos).
//!
//! - o "Por 1 hora" do menu (pelo caminho da bandeja: o clique direito abre o menu, e o clique na
//!   linha escolhe) liga o modo: o item diz até quando, com a marca, o "Desligar" aparece, o app
//!   fica calado e as preferências guardam o prazo;
//! - ao acabar o prazo, o modo volta sozinho (sem ninguém desligar), e o menu aberto depois mostra
//!   o de agora e põe o arquivo como antes, sem tique nenhum (o `on_context` do ícone, antes de o
//!   menu abrir: era a IR-64);
//! - o prazo da última abertura volta no menu, o "Desligar" desliga, e o prazo que acabou com o app
//!   fechado sai do arquivo ao abrir;
//! - a chamada recebida (Etapa 6) pisca sempre e, no silêncio, só toca sem a escolha de só piscar.
//!
//! O som calado pelo modo está no `conversa-midia` (`tests/nao_perturbe.rs`).

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration as Espera, Instant};

use aylis::core::{ComponentId, PointF, PointerButton, PointerEvent, TrayEvent, TrayEventKind, Ui};
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::barra_de_tarefas::usar_o_piscar;
use conversa::telas::principal::nao_perturbe::{chamada_recebida, texto_do_item};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::nao_perturbe::{AvisoDaChamada, ChamadaNoSilencio};
use conversa_modelo::sistema::Atencao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::PreferenciasStore;
use conversa_sistema::piscar::{Piscada, PiscarJanela};
use conversa_testes::{
    PedidoDePiscar, PiscarFalso, RelogioControlado, RespostaFalsa, ServidorHttpFalso, sincronizacao_vazia,
};
use time::macros::datetime;
use time::{Duration, OffsetDateTime};

const PRAZO: Espera = Espera::from_secs(10);
/// O `HWND` de mentira da janela principal.
const HWND: isize = 0x5A5A;
/// O meio da linha "Por 1 hora" no menu da bandeja: "Abrir Conversa" (4–36), o separador (36–45),
/// o "Não perturbe" (45–77), o "Por 30 minutos" (77–109) e o "Por 1 hora" (109–141).
const LINHA_DE_UMA_HORA: PointF = PointF { x: 110.0, y: 125.0 };
/// O meio da linha do "Não perturbe" (o cabeçalho: não se escolhe).
const LINHA_DO_CABECALHO: PointF = PointF { x: 110.0, y: 61.0 };

fn hwnd_de_teste(_form: ComponentId) -> Option<isize> {
    Some(HWND)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O servidor falso: o cadastro aberto e o resto vazio (a tela de login fica à mostra).
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com as preferências na `pasta`, o `relogio` e o servidor falso salvo (sem sessão).
fn nucleo(rt: &tokio::runtime::Runtime, pasta: &Path, http: &ServidorHttpFalso, relogio: &RelogioControlado) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            relogio: Some(Arc::new(relogio.clone())),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    nucleo
}

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

/// Os eventos da fila e o layout, como a janela antes de cada quadro.
fn assentar(ui: &mut Ui) {
    for _ in 0..8 {
        ui.process_posted();
        ui.process_events();
        if !ui.needs_layout() {
            break;
        }
        ui.layout();
    }
}

/// O clique direito no ícone: o menu da bandeja abre (uma janela nova, a última da lista).
fn abrir_o_menu_da_bandeja(ui: &mut Ui) -> ComponentId {
    let bandeja = FrmPrincipal::components(ui).expect("principal").trayIcone.id;
    let antes = ui.roots().to_vec();
    let evento = TrayEvent {
        kind: TrayEventKind::RightClick,
        screen: PointF::new(1800.0, 1000.0),
        scale: 1.0,
    };
    assert!(ui.send_message(bandeja, &evento));
    assentar(ui);
    let novas: Vec<ComponentId> = ui.roots().iter().copied().filter(|r| !antes.contains(r)).collect();
    assert_eq!(novas.len(), 1, "o menu da bandeja abre numa janela própria");
    novas[0]
}

/// O clique (do botão principal) no `ponto` da janela `menu`.
fn clicar(ui: &mut Ui, menu: ComponentId, ponto: PointF) {
    let evento = PointerEvent {
        position: ponto,
        button: PointerButton::Primary,
        click_count: 1,
        ..PointerEvent::default()
    };
    ui.pointer_move(menu, evento);
    ui.pointer_down(menu, evento);
    ui.pointer_up(menu, evento);
    assentar(ui);
}

/// O item do menu, a marca e o "Desligar" à mostra.
fn o_menu(ui: &Ui) -> (String, bool, bool) {
    let c = FrmPrincipal::components(ui).expect("principal");
    (
        c.mniNaoPerturbe.text(ui),
        c.mniNaoPerturbe.checked(ui),
        c.mniNaoPerturbeDesligar.visible(ui),
    )
}

/// O menu ligado até `ate` (o texto na hora local da máquina do teste).
fn ligado_ate(ate: OffsetDateTime) -> (String, bool, bool) {
    let texto = texto_do_item(Some(ate), conversa_registro::fuso_local(OffsetDateTime::now_utc()));
    (texto, true, true)
}

fn desligado() -> (String, bool, bool) {
    ("Não perturbe".to_string(), false, false)
}

/// O prazo no arquivo das preferências, quando chegar a `esperado` (o disco é do `spawn_blocking`).
fn no_arquivo(pasta: &Path, esperado: Option<OffsetDateTime>) -> bool {
    let esperado = esperado.map(OffsetDateTime::unix_timestamp);
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        let gravadas = PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências");
        if gravadas.ler().nao_perturbe_ate == esperado {
            return true;
        }
        std::thread::sleep(Espera::from_millis(10));
    }
    false
}

fn gravar_o_prazo(pasta: &Path, ate: OffsetDateTime) {
    PreferenciasStore::abrir(pasta.join("preferencias.json"))
        .expect("preferências")
        .alterar(|p| p.nao_perturbe_ate = Some(ate.unix_timestamp()))
        .expect("grava");
}

#[test]
fn com_o_modo_ligado_pelo_menu_o_app_cala_e_ao_acabar_o_prazo_volta_sozinho() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let relogio = RelogioControlado::em(datetime!(2026-11-15 14:00 UTC));
    let nucleo = nucleo(&rt, pasta.path(), &http, &relogio);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);
    assert_eq!(o_menu(ui), desligado());
    assert!(!nucleo.nao_perturbe().calado_agora());

    // O cabeçalho "Não perturbe" não se escolhe: o menu fica aberto e nada muda.
    let menu = abrir_o_menu_da_bandeja(ui);
    clicar(ui, menu, LINHA_DO_CABECALHO);
    assert!(ui.is_open(menu), "o cabeçalho não fecha o menu");
    assert_eq!(o_menu(ui), desligado());

    // "Por 1 hora": o menu fecha, e o modo liga até as 15:00 UTC.
    clicar(ui, menu, LINHA_DE_UMA_HORA);
    assert!(!ui.is_open(menu), "escolher fecha o menu");
    let fim = datetime!(2026-11-15 15:00 UTC);
    assert_eq!(nucleo.nao_perturbe().ligado_ate(), Some(fim));
    assert!(nucleo.nao_perturbe().calado_agora());
    assert_eq!(o_menu(ui), ligado_ate(fim));
    assert!(o_menu(ui).0.starts_with("Não perturbe até "), "{}", o_menu(ui).0);
    assert!(no_arquivo(pasta.path(), Some(fim)), "o prazo não foi guardado");

    // Meia hora depois, abrir o menu não muda nada.
    relogio.avancar(Duration::minutes(30));
    let menu = abrir_o_menu_da_bandeja(ui);
    assert!(ui.is_open(menu));
    assert!(nucleo.nao_perturbe().calado_agora());
    assert_eq!(o_menu(ui), ligado_ate(fim));

    // No fim do prazo, o modo volta sozinho (com o menu fechado: ninguém desliga)...
    relogio.avancar(Duration::minutes(30));
    assert!(!nucleo.nao_perturbe().calado_agora(), "o prazo acabou");
    assert_eq!(nucleo.nao_perturbe().ligado_ate(), None);
    assentar(ui);
    assert_eq!(
        o_menu(ui),
        ligado_ate(fim),
        "sem tique: o item só muda quando o menu vai abrir"
    );
    // ... e o clique direito no ícone põe o menu em dia antes de abrir, e o arquivo como antes.
    let menu = abrir_o_menu_da_bandeja(ui);
    assert!(ui.is_open(menu));
    assert_eq!(o_menu(ui), desligado());
    assert!(no_arquivo(pasta.path(), None), "o prazo que acabou ficou no arquivo");
}

#[test]
fn o_prazo_da_ultima_abertura_volta_no_menu_e_o_desligar_desliga() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let fim = datetime!(2026-11-15 16:00 UTC);
    gravar_o_prazo(pasta.path(), fim);
    let relogio = RelogioControlado::em(datetime!(2026-11-15 14:00 UTC));
    let nucleo = nucleo(&rt, pasta.path(), &http, &relogio);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);
    assert!(nucleo.nao_perturbe().calado_agora(), "o modo vem do arquivo");
    assert_eq!(o_menu(ui), ligado_ate(fim));

    let desligar = FrmPrincipal::components(ui)
        .expect("principal")
        .mniNaoPerturbeDesligar
        .id;
    assert!(ui.click(desligar));
    assentar(ui);
    assert!(!nucleo.nao_perturbe().calado_agora());
    assert_eq!(o_menu(ui), desligado());
    assert!(no_arquivo(pasta.path(), None), "o desligar não foi guardado");
}

#[test]
fn o_prazo_que_acabou_com_o_app_fechado_nao_cala_e_sai_do_arquivo_ao_abrir() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    gravar_o_prazo(pasta.path(), datetime!(2026-11-15 08:00 UTC));
    let relogio = RelogioControlado::em(datetime!(2026-11-15 14:00 UTC));
    let nucleo = nucleo(&rt, pasta.path(), &http, &relogio);
    assert!(!nucleo.nao_perturbe().calado_agora(), "o prazo vencido não cala");
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);
    assert_eq!(o_menu(ui), desligado());
    assert!(no_arquivo(pasta.path(), None), "o prazo vencido ficou no arquivo");
    assert!(!nucleo.nao_perturbe().acabou_o_prazo());
}

#[test]
fn a_chamada_pisca_sempre_e_no_silencio_so_toca_sem_a_escolha_de_so_piscar() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let relogio = RelogioControlado::em(datetime!(2026-11-15 14:00 UTC));
    let nucleo = nucleo(&rt, pasta.path(), &http, &relogio);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let piscar = Arc::new(PiscarFalso::default());
    usar_o_piscar(ui, Arc::clone(&piscar) as Arc<dyn PiscarJanela>, hwnd_de_teste);
    let _principal = abrir_principal(ui);
    let pisca_sem_parar = [PedidoDePiscar::Piscar(HWND, Piscada::Continua)];
    let modo = nucleo.nao_perturbe();

    // Fora do silêncio: toca e pisca.
    assert_eq!(chamada_recebida(ui), AvisoDaChamada::TocarEPiscar);
    assert_eq!(piscar.tirar(), pisca_sem_parar);

    // No silêncio do app, com o padrão (tocar): toca e pisca.
    let item = FrmPrincipal::components(ui).expect("principal").mniNaoPerturbe30.id;
    assert!(ui.click(item));
    assentar(ui);
    assert!(modo.calado_agora());
    assert_eq!(modo.chamada_no_silencio(), ChamadaNoSilencio::Tocar);
    assert_eq!(chamada_recebida(ui), AvisoDaChamada::TocarEPiscar);
    assert_eq!(piscar.tirar(), pisca_sem_parar);

    // Com a escolha de só piscar: só pisca.
    modo.definir_chamada_no_silencio(ChamadaNoSilencio::SoPiscar);
    assert_eq!(chamada_recebida(ui), AvisoDaChamada::SoPiscar);
    assert_eq!(piscar.tirar(), pisca_sem_parar);

    // O "não incomodar" do Windows também é silêncio; a sessão ausente (bloqueada), não.
    modo.desligar();
    let atencao = Arc::new(std::sync::Mutex::new(Atencao::NaoPerturbe));
    modo.ouvir_o_windows(Arc::new({
        let atencao = Arc::clone(&atencao);
        move || *atencao.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }));
    assert_eq!(chamada_recebida(ui), AvisoDaChamada::SoPiscar);
    assert_eq!(piscar.tirar(), pisca_sem_parar);
    *atencao.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Atencao::Ausente;
    assert_eq!(chamada_recebida(ui), AvisoDaChamada::TocarEPiscar);
    assert_eq!(piscar.tirar(), pisca_sem_parar);
}

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do menu da bandeja com o modo ligado ("Não perturbe até ..." com a marca e o
/// "Desligar"), desenhada pelo renderizador da janela, fora da tela. Não roda com os outros:
/// `cargo test -p conversa --test nao_perturbe foto -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_do_menu_da_bandeja_com_o_nao_perturbe() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    gravar_o_prazo(pasta.path(), datetime!(2026-11-15 23:30 UTC));
    let relogio = RelogioControlado::em(datetime!(2026-11-15 22:00 UTC));
    let nucleo = nucleo(&rt, pasta.path(), &http, &relogio);
    let mut h = conversa::app_com(nucleo).expect("o app abre").headless();
    let _principal = abrir_principal(&mut h.ui);
    let menu = abrir_o_menu_da_bandeja(&mut h.ui);
    h.set_form(menu);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Espera::from_millis(5));
    }
    let _ = h.render_png();
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("bandeja-nao-perturbe.png"), png).expect("a foto gravada");
}

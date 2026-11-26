//! A base da janela (TODO 1.17, FC-115), sem janela: o manifesto no executável, a posição
//! lembrada (e esquecida quando o monitor sumiu), a janela principal trazida para a frente pelo
//! pedido de outra instância e pelo "Abrir Conversa" da bandeja, e os nomes do processo.

use aylis::core::monitors::{Monitor, SavedPlacement, restore_placement};
use aylis::core::{EventArgs, PropValue, Ui, WindowCommand, WindowPlacement};

fn principal(ui: &Ui) -> aylis::core::ComponentId {
    ui.find_path("frmPrincipal").expect("form principal")
}

fn pedidos_de_mostrar(ui: &mut Ui, form: aylis::core::ComponentId) -> usize {
    ui.take_window_commands()
        .into_iter()
        .filter(|&(f, c)| f == form && c == WindowCommand::Show)
        .count()
}

/// O manifesto que o `build.rs` põe no `.exe` (o link.exe o reescreve; o que importa está lá).
#[cfg(windows)]
#[test]
fn o_executavel_tem_o_manifesto_per_monitor_v2_windows_10_e_as_invoker() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_conversa")).expect("o executável do app");
    let texto = String::from_utf8_lossy(&exe);
    let inicio = texto.find("<assembly").expect("o executável tem um manifesto");
    let fim = texto[inicio..].find("</assembly>").expect("o fim do manifesto") + inicio;
    let manifesto = &texto[inicio..fim];
    assert!(manifesto.contains(">PerMonitorV2<"), "{manifesto}");
    assert!(manifesto.contains(">true/pm<"), "{manifesto}");
    assert!(
        manifesto.contains(r#"Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}""#),
        "Windows 10 e 11 no supportedOS: {manifesto}"
    );
    assert!(manifesto.contains(r#"level="asInvoker""#), "{manifesto}");
    assert_eq!(texto.matches("<assembly").count(), 1, "um manifesto só");
}

#[test]
fn a_janela_principal_lembra_a_posicao_e_o_tamanho() {
    let app = conversa::app().expect("o app abre");
    let ui = &app.ui;
    assert_eq!(
        ui.get_prop(principal(ui), "remember_placement").expect("propriedade"),
        PropValue::Bool(true)
    );
}

/// O que o Aylis faz com a posição guardada (o `remember_placement`), conferido aqui porque o app
/// conta com isso: um monitor que sumiu, ou a barra de título fora de todos, abre no principal.
#[test]
fn a_posicao_num_monitor_que_sumiu_ou_fora_da_tela_nao_vale() {
    let monitor = |device: &str, x: i32| Monitor {
        device: device.into(),
        x,
        width: 1920,
        height: 1080,
        work_x: x,
        work_width: 1920,
        work_height: 1040,
        scale: 1.5,
        ..Monitor::default()
    };
    let guardada = |device: &str, x: i32| SavedPlacement {
        monitor: device.into(),
        placement: WindowPlacement {
            x,
            y: 100,
            width: 1100,
            height: 720,
            maximized: false,
            ..WindowPlacement::default()
        },
    };
    let dois = [monitor(r"\\.\DISPLAY1", 0), monitor(r"\\.\DISPLAY2", 1920)];
    let um = [monitor(r"\\.\DISPLAY1", 0)];

    let no_segundo = guardada(r"\\.\DISPLAY2", 2100);
    assert_eq!(restore_placement(&no_segundo, &dois), Some(no_segundo.placement));
    assert_eq!(restore_placement(&no_segundo, &um), None, "o segundo monitor saiu");
    assert_eq!(
        restore_placement(&guardada(r"\\.\DISPLAY1", 5000), &dois),
        None,
        "a barra de título ficaria fora da tela"
    );
}

#[test]
fn outra_instancia_traz_a_janela_principal_escondida_ou_minimizada() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = principal(ui);
    ui.show(form).expect("abre");
    ui.window_command(form, WindowCommand::Hide);
    let _ = ui.take_window_commands();

    conversa::telas::principal::ligacao::abrir_de_novo(ui, vec!["conversa://conversa/8".into()]);
    assert!(ui.is_open(form));
    assert_eq!(
        pedidos_de_mostrar(ui, form),
        1,
        "mostra e passa à frente (o Show do Aylis)"
    );
}

#[test]
fn outra_instancia_abre_a_janela_principal_que_ainda_nao_abriu() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = principal(ui);
    assert!(!ui.is_open(form));
    conversa::telas::principal::ligacao::abrir_de_novo(ui, Vec::new());
    assert!(ui.is_open(form));
    assert_eq!(pedidos_de_mostrar(ui, form), 1);
}

#[test]
fn abrir_conversa_na_bandeja_tambem_restaura_a_minimizada() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = principal(ui);
    ui.show(form).expect("abre");
    let _ = ui.take_window_commands();
    let bandeja = ui.find_path("frmPrincipal.trayIcone").expect("bandeja");
    ui.fire(
        bandeja,
        "on_menu",
        &EventArgs::Text(conversa::telas::principal::ligacao::MENU_ABRIR.into()),
    );
    assert_eq!(pedidos_de_mostrar(ui, form), 1);
    ui.fire(bandeja, "on_click", &EventArgs::None);
    assert_eq!(pedidos_de_mostrar(ui, form), 1);
}

#[test]
fn os_nomes_do_processo() {
    assert!(conversa_sistema::processo::marcar_aumid(conversa::AUMID).is_ok());
    #[cfg(windows)]
    assert_eq!(
        conversa_sistema::processo::aumid_do_processo().as_deref(),
        Some(conversa::AUMID)
    );
    // Sem o `CONVERSA_INSTANCIA` (só os testes o põem), o nome é o fixo.
    if std::env::var_os("CONVERSA_INSTANCIA").is_none() {
        assert_eq!(conversa::nome_da_instancia(), conversa::NOME_DA_INSTANCIA);
    }
}

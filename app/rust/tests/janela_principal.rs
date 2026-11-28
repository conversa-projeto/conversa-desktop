//! Protótipo P1 (TODO 0.5): a janela principal sem janela de verdade (`app()` do Aylis).
//! A paleta do projeto vale no tema, a bandeja tem o menu e a volta de outra thread à tela
//! (`Poster::post_to`, a regra do CLAUDE.md para rede e disco) chega ao form.

use aylis::core::{Color, EventArgs, PropValue, Ui};

fn cor(hex: &str) -> Color {
    Color::from_hex(hex).expect("hex válido")
}

fn texto(ui: &Ui, caminho: &str, prop: &str) -> String {
    let id = ui.find_path(caminho).expect("componente existe");
    match ui.get_prop(id, prop).expect("propriedade existe") {
        PropValue::String(s) => s,
        outro => format!("{outro:?}"),
    }
}

#[test]
fn as_cores_do_tema_vem_da_paleta_do_conversa() {
    let app = conversa::app().expect("o app abre");
    let tema = app.ui.theme();
    // docs/design/cores.md §7.8, claro (as do `style.css` do web, 2026-11-27).
    assert_eq!(tema.color("background"), cor("#F5F6F7"), "background = fundo");
    assert_eq!(tema.color("surface"), cor("#FFFFFF"), "surface = superficie");
    assert_eq!(tema.color("text"), cor("#2C2F30"), "text = texto_primario");
    assert_eq!(
        tema.color("text_muted"),
        cor("#A0A4A7"),
        "text_muted = texto_secundario"
    );
    assert_eq!(tema.color("border"), cor("#E6E8EA"), "border = divisor");
    assert_eq!(tema.color("primary"), cor("#007FFF"), "primary = primaria");
    assert_eq!(tema.color("danger"), cor("#E11D48"), "danger = erro");
    assert_eq!(tema.color("bolha_propria"), cor("#0066CC"));
    assert_eq!(tema.color("hora_bolha"), cor("#A0A4A7"));
    // A presença do avatar e o fundo da faixa de erro (1.6, cores.md §7.8).
    assert_eq!(
        tema.color("presence_online"),
        cor("#10B981"),
        "presence_online = online"
    );
    assert_eq!(tema.color("presence_away"), cor("#F59E0B"), "presence_away = ausente");
    // O offline, só no meu avatar da barra (2.15, como o `com-offline` do web).
    assert_eq!(
        tema.color("presence_offline"),
        cor("#DADDDF"),
        "presence_offline = o surface-400 do web"
    );
    assert_eq!(
        tema.color("danger_soft"),
        cor("#E11D48").with_opacity(0.10),
        "danger_soft = erro/10"
    );
}

#[test]
fn a_janela_principal_tem_o_titulo_e_a_bandeja() {
    let app = conversa::app().expect("o app abre");
    let ui = &app.ui;
    assert_eq!(texto(ui, "frmPrincipal", "caption"), "Conversa");
    assert_eq!(texto(ui, "frmPrincipal.trayIcone", "hint"), "Conversa");
    // O menu do ícone é o `pmnBandeja` (5.10): abrir, o "Não perturbe" com os prazos e sair.
    let c = conversa::generated::FrmPrincipal::components(ui).expect("principal");
    assert_eq!(c.trayIcone.popup_menu(ui), Some(c.pmnBandeja.id));
    let itens = |pai| -> Vec<String> {
        ui.children(pai)
            .iter()
            .map(|&item| match ui.get_prop(item, "text").expect("o texto do item") {
                PropValue::String(s) => s,
                outro => format!("{outro:?}"),
            })
            .collect()
    };
    assert_eq!(
        itens(c.pmnBandeja.id),
        [
            conversa::telas::principal::ligacao::MENU_ABRIR,
            "-",
            "Não perturbe",
            "-",
            conversa::telas::principal::ligacao::MENU_SAIR
        ]
    );
    assert_eq!(
        itens(c.mniNaoPerturbe.id),
        ["Por 30 minutos", "Por 1 hora", "Por 2 horas", "Até as 8h", "Desligar"]
    );
}

#[test]
fn sair_pela_bandeja_fecha_a_janela_principal() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(form).expect("abre");
    assert!(ui.is_open(form));
    let bandeja = ui.find_path("frmPrincipal.trayIcone").expect("bandeja");
    // "Abrir" com a janela aberta não fecha nada.
    ui.fire(
        bandeja,
        "on_menu",
        &EventArgs::Text(conversa::telas::principal::ligacao::MENU_ABRIR.into()),
    );
    assert!(ui.is_open(form));
    ui.fire(
        bandeja,
        "on_menu",
        &EventArgs::Text(conversa::telas::principal::ligacao::MENU_SAIR.into()),
    );
    assert!(
        !ui.is_open(form),
        "Sair do Conversa fecha o form principal (e com ele o app)"
    );
}

#[test]
fn o_resultado_de_outra_thread_chega_a_janela_pelo_poster() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = ui.find_path("frmPrincipal").expect("form principal");
    let poster = ui.poster();
    // Como o runtime do tokio vai fazer: o trabalho fora da thread da tela, a volta pelo post_to.
    std::thread::spawn(move || {
        let resultado = String::from("Conversa — servidor: HTTP 401");
        poster.post_to(form, move |ui| {
            let _ = ui.set_prop(form, "caption", resultado);
        });
    })
    .join()
    .expect("a thread termina");
    assert_eq!(
        texto(ui, "frmPrincipal", "caption"),
        "Conversa",
        "nada muda antes de a tela rodar o que chegou"
    );
    assert_eq!(ui.process_posted(), 1);
    assert_eq!(texto(ui, "frmPrincipal", "caption"), "Conversa — servidor: HTTP 401");
}

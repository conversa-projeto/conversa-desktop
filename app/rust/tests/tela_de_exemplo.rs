//! Teste da 1.5 (`TODO.md`): a tela de exemplo sem janela. O estado muda no núcleo e a tela mostra;
//! fechar o form encerra a tarefa da ponte, sem vazamento nem *panic*.

use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, PropValue, Ui};
use conversa::generated::FrmExemplo;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_registro::{ArquivosDoRegistro, Nivel, Registro, Sigilo};

const PRAZO: Duration = Duration::from_secs(5);

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

fn texto(ui: &Ui, caminho: &str) -> String {
    let id = ui.find_path(caminho).expect("componente existe");
    match ui.get_prop(id, "text").expect("propriedade existe") {
        PropValue::String(s) => s,
        outro => format!("{outro:?}"),
    }
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn anotar(registro: &Registro, mensagem: &str) {
    registro.anotar(registro.linha(Nivel::Informacao, "teste", "main", mensagem));
    registro.descarregar();
}

fn abrir(ui: &mut Ui) -> ComponentId {
    let form = FrmExemplo::create(ui).expect("o form de exemplo existe");
    ui.show(form).expect("abre");
    form
}

#[test]
fn a_tela_mostra_o_registro_e_fechar_encerra_a_ponte() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let registro = Registro::novo(
        ArquivosDoRegistro::do_sistema(pasta.path().to_path_buf()),
        Sigilo::new(),
    )
    .expect("registro");
    anotar(&registro, "primeira");
    anotar(&registro, "segunda");
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            registro: Some(registro.clone()),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    // As tarefas do próprio núcleo, que vivem enquanto ele vive (a do tempo real que vigia a troca
    // de servidor, 1.14).
    let do_nucleo = rt.metrics().num_alive_tasks();
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    let ui = &mut app.ui;

    let form = abrir(ui);
    assert!(
        esperar(ui, |ui| texto(ui, "frmExemplo.lblEstado") == "2 linhas"),
        "{}",
        texto(ui, "frmExemplo.lblEstado")
    );
    let linhas = texto(ui, "frmExemplo.memLinhas");
    assert!(
        linhas.contains("I/teste [main] primeira") && linhas.ends_with("I/teste [main] segunda"),
        "{linhas}"
    );

    // O estado muda no núcleo (uma linha nova no registro) e o "Recarregar" mostra.
    anotar(&registro, "terceira");
    let recarregar = ui.find_path("frmExemplo.btnRecarregar").expect("botão");
    ui.fire(recarregar, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| texto(ui, "frmExemplo.lblEstado") == "3 linhas"));
    assert!(texto(ui, "frmExemplo.memLinhas").ends_with("terceira"));
    assert!(
        esperar(ui, |_| rt.metrics().num_alive_tasks() == do_nucleo + 1),
        "só a tarefa da ponte fica viva com a tela aberta"
    );

    // Fechar libera o form; o Data cai com a ponte, e a tarefa dela termina.
    assert!(ui.close(form));
    assert!(!ui.contains(form), "fechar libera o form de exemplo");
    assert!(
        esperar(ui, |_| rt.metrics().num_alive_tasks() == do_nucleo),
        "a tarefa da ponte não terminou: {} vivas",
        rt.metrics().num_alive_tasks() - do_nucleo
    );
    assert_eq!(ui.process_posted(), 0);

    // Abre de novo: outra instância, outra ponte, o registro de agora.
    let outra = abrir(ui);
    assert_ne!(outra, form);
    assert!(esperar(ui, |ui| texto(ui, "frmExemplo.lblEstado") == "3 linhas"));
}

#[test]
fn sem_o_nucleo_a_tela_avisa_em_vez_de_quebrar() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    abrir(ui);
    assert_eq!(texto(ui, "frmExemplo.lblEstado"), "O app abriu sem o núcleo.");
}

#[test]
fn registro_vazio_mostra_o_vazio() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let registro = Registro::novo(
        ArquivosDoRegistro::do_sistema(pasta.path().to_path_buf()),
        Sigilo::new(),
    )
    .expect("registro");
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            registro: Some(registro),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    let ui = &mut app.ui;
    abrir(ui);
    assert!(esperar(ui, |ui| texto(ui, "frmExemplo.lblEstado") == "O registro está vazio."));
    assert_eq!(texto(ui, "frmExemplo.memLinhas"), "");
}

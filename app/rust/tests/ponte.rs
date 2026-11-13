//! A ponte do núcleo para a tela (TODO 1.5; doc 07 §3.8): sem janela, o `Ui` do `conversa::app()`
//! e um `tokio` de verdade, como no `main`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, PropValue, Ui};
use conversa::telas::Ponte;
use conversa_dados::{Estado, Eventos};

const PRAZO: Duration = Duration::from_secs(5);

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

fn titulo(ui: &Ui, form: ComponentId) -> String {
    match ui.get_prop(form, "caption").expect("o form tem título") {
        PropValue::String(s) => s,
        outro => format!("{outro:?}"),
    }
}

/// Roda o que chegou à tela até `pronto`, ou desiste no prazo (a tarefa do tokio posta quando quer).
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

fn no_titulo(form: ComponentId) -> impl Fn(&mut Ui, String) + Send + Sync + 'static {
    move |ui, valor| {
        let _ = ui.set_prop(form, "caption", valor);
    }
}

#[test]
fn entrega_o_valor_de_agora_e_cada_mudanca() {
    let rt = runtime();
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = ui.find_path("frmPrincipal").expect("form principal");
    let estado = Estado::new(String::from("primeiro"));
    let mut ponte = Ponte::new(ui, form, rt.handle().clone());
    ponte.estado(estado.assinar(), no_titulo(form));
    assert!(
        esperar(ui, |ui| titulo(ui, form) == "primeiro"),
        "o valor de agora chega ao assinar"
    );
    estado.definir("segundo".into());
    assert!(esperar(ui, |ui| titulo(ui, form) == "segundo"), "a mudança chega");
}

#[test]
fn mudancas_seguidas_viram_uma_entrega_com_o_valor_mais_novo() {
    let rt = runtime();
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = ui.find_path("frmPrincipal").expect("form principal");
    let estado = Estado::new(0u32);
    let vistos = Arc::new(Mutex::new(Vec::new()));
    let mut ponte = Ponte::new(ui, form, rt.handle().clone());
    let anotar = Arc::clone(&vistos);
    ponte.estado(estado.assinar(), move |_, valor| {
        anotar.lock().expect("lista").push(valor)
    });
    // A tela não roda enquanto o núcleo muda mil vezes.
    for i in 1..=1000 {
        estado.definir(i);
    }
    assert!(esperar(ui, |_| vistos.lock().expect("lista").last() == Some(&1000)));
    // Uma entrega atrasada (a tarefa viu a última mudança depois da primeira entrega) ainda pode vir.
    let fim = Instant::now() + Duration::from_millis(200);
    while Instant::now() < fim {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }
    let vistos = vistos.lock().expect("lista").clone();
    assert_eq!(vistos.first(), Some(&1000), "a tela não mostra valor velho: {vistos:?}");
    assert!(
        vistos.len() <= 2,
        "{} entregas para mil mudanças: {vistos:?}",
        vistos.len()
    );
}

#[test]
fn eventos_chegam_todos_na_ordem() {
    let rt = runtime();
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = ui.find_path("frmPrincipal").expect("form principal");
    let eventos = Eventos::new();
    let recebidos = Arc::new(Mutex::new(Vec::new()));
    let mut ponte = Ponte::new(ui, form, rt.handle().clone());
    let anotar = Arc::clone(&recebidos);
    ponte.eventos(eventos.assinar(), move |_, evento: u32| {
        anotar.lock().expect("lista").push(evento)
    });
    for i in 0..10 {
        eventos.enviar(i);
    }
    assert!(esperar(ui, |_| recebidos.lock().expect("lista").len() == 10));
    assert_eq!(*recebidos.lock().expect("lista"), (0..10).collect::<Vec<_>>());
}

#[test]
fn soltar_a_ponte_encerra_as_tarefas_e_solta_os_canais() {
    let rt = runtime();
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = ui.find_path("frmPrincipal").expect("form principal");
    let estado = Estado::new(String::from("um"));
    let eventos: Eventos<u32> = Eventos::new();
    let mut ponte = Ponte::new(ui, form, rt.handle().clone());
    ponte.estado(estado.assinar(), no_titulo(form));
    ponte.eventos(eventos.assinar(), |_, _| {});
    assert_eq!(ponte.assinaturas(), 2);
    assert!(esperar(ui, |ui| titulo(ui, form) == "um"));
    assert_eq!(rt.metrics().num_alive_tasks(), 2, "uma tarefa por assinatura");

    drop(ponte);
    let soltou = esperar(ui, |_| {
        rt.metrics().num_alive_tasks() == 0 && estado.assinantes() == 0 && eventos.assinantes() == 0
    });
    assert!(soltou, "tarefas vivas: {}", rt.metrics().num_alive_tasks());
    estado.definir("dois".into());
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(ui.process_posted(), 0, "nada mais chega à tela");
    assert_eq!(titulo(ui, form), "um");
}

#[test]
fn a_entrega_para_um_form_liberado_e_descartada_sem_panic() {
    let rt = runtime();
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let form = ui.find_path("frmPrincipal").expect("form principal");
    let estado = Estado::new(0u32);
    let entregas = Arc::new(AtomicUsize::new(0));
    // A ponte fora do `Data` do form (o que o app não faz): sobra só a proteção do `post_to`.
    let mut ponte = Ponte::new(ui, form, rt.handle().clone());
    let contar = Arc::clone(&entregas);
    ponte.estado(estado.assinar(), move |_, _| {
        contar.fetch_add(1, Ordering::SeqCst);
    });
    assert!(esperar(ui, |_| entregas.load(Ordering::SeqCst) == 1));
    assert!(ui.free(form));
    estado.definir(1);
    std::thread::sleep(Duration::from_millis(50));
    ui.process_posted();
    assert_eq!(entregas.load(Ordering::SeqCst), 1, "o form saiu: a entrega não roda");
}

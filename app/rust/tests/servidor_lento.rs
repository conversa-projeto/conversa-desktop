//! Teste da 1.16 (`TODO.md`, FC-114, DSK-29; critério 3 do doc 07 §8): nenhuma E/S na thread da
//! tela. O assistente do servidor (a única tela com rede até aqui) testa um servidor que aceita a
//! conexão e não responde nada por 30 s, nem o *handshake* do TLS (`ServidorLento`), sem janela:
//!
//! - o clique em "Testar conexão" volta na hora, e a tela mostra "Testando..." com o campo e os
//!   botões esperando;
//! - enquanto o pedido espera, a tela continua respondendo: o que outra thread posta roda logo, e
//!   cada volta do laço da tela é curta;
//! - o prazo do teste (10 s) vence e o aviso aparece, com os botões de volta;
//! - fechar no meio da espera (o Esc) fecha na hora, e a resposta que chega depois não quebra
//!   nada.
//!
//! Aqui o laço da tela é o do teste (`process_posted`): se um handler esperasse a rede, o
//! `ui.click` só voltaria com a resposta.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{FrmServidor, FrmServidorComponents};
use conversa::telas::servidor::ligacao as servidor;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::PRAZO_DO_TESTE;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{DEMORA_DO_SERVIDOR_LENTO, ServidorLento};

/// O que um clique pode levar na thread da tela (sem rede, é coisa de microssegundos; a folga é
/// para a máquina ocupada).
const CLIQUE: Duration = Duration::from_millis(200);
/// O que um pedido postado de outra thread pode esperar para rodar, com a tela girando.
const POSTADO: Duration = Duration::from_millis(200);

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

fn nucleo(rt: &tokio::runtime::Runtime) -> Nucleo {
    Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo")
}

/// Gira a tela até `pronto` ou o prazo.
fn esperar(ui: &mut Ui, prazo: Duration, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > prazo {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn assistente(ui: &Ui) -> Option<(ComponentId, FrmServidorComponents)> {
    let form = FrmServidor::get(ui)?.form.id;
    Some((form, FrmServidor::components_of(ui, form)?))
}

fn abrir(ui: &mut Ui) -> (ComponentId, FrmServidorComponents) {
    servidor::abrir_assistente(ui, |_, _| {}).expect("abre");
    ui.process_posted();
    assistente(ui).expect("o assistente abriu")
}

fn digitar(ui: &mut Ui, c: &FrmServidorComponents, texto: &str) {
    c.edtEndereco.set_text(ui, texto);
    ui.fire(c.edtEndereco.id, "on_change", &EventArgs::None);
    ui.process_posted();
}

/// Clica em "Testar conexão" e confere que o clique voltou na hora.
fn testar(ui: &mut Ui, c: &FrmServidorComponents) {
    let inicio = Instant::now();
    assert!(ui.click(c.btnTestar.id));
    let clique = inicio.elapsed();
    assert!(clique < CLIQUE, "o clique esperou a rede: {clique:?}");
}

/// O servidor lento recebeu o pedido: a rede está mesmo esperando.
fn esperar_a_conexao(rt: &tokio::runtime::Runtime, lento: &ServidorLento) {
    rt.block_on(async {
        tokio::time::timeout(Duration::from_secs(5), async {
            while lento.conexoes() == 0 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("o pedido chegou ao servidor lento");
    });
}

#[test]
fn com_o_servidor_lento_a_tela_continua_respondendo_e_mostra_testando() {
    let rt = runtime();
    let lento = rt.block_on(ServidorLento::subir(DEMORA_DO_SERVIDOR_LENTO));
    let mut app = conversa::app_com(nucleo(&rt)).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir(ui);

    digitar(ui, &c, &format!("127.0.0.1:{}", lento.porta()));
    testar(ui, &c);
    assert!(
        esperar(ui, Duration::from_secs(2), |ui| c.btnTestar.text(ui) == "Testando..."),
        "{}",
        c.btnTestar.text(ui)
    );
    assert!(!c.edtEndereco.enabled(ui) && !c.btnTestar.enabled(ui) && !c.btnSalvar.enabled(ui));
    esperar_a_conexao(&rt, &lento);

    // Com o pedido parado na rede: o que a outra thread posta roda logo, e cada volta é curta.
    let poster = ui.poster();
    let mut maior_atraso = Duration::ZERO;
    let mut maior_volta = Duration::ZERO;
    for _ in 0..20 {
        let rodou: Arc<Mutex<Option<Instant>>> = Arc::default();
        let postado = Instant::now();
        rt.spawn({
            let (poster, rodou) = (poster.clone(), Arc::clone(&rodou));
            async move {
                poster.post(move |_| {
                    *rodou.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
                });
            }
        });
        assert!(
            esperar(ui, POSTADO, |_| rodou
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_some()),
            "o postado não rodou em {POSTADO:?}: a tela está presa"
        );
        let rodou_em = rodou.lock().unwrap_or_else(PoisonError::into_inner).expect("rodou");
        maior_atraso = maior_atraso.max(rodou_em - postado);
        let volta = Instant::now();
        ui.process_posted();
        let _ = c.lblAviso.text(ui);
        maior_volta = maior_volta.max(volta.elapsed());
        std::thread::sleep(Duration::from_millis(25));
    }
    println!("com a rede esperando: maior atraso de um postado {maior_atraso:?}, maior volta {maior_volta:?}");
    assert!(maior_volta < CLIQUE, "uma volta da tela levou {maior_volta:?}");
    assert_eq!(c.btnTestar.text(ui), "Testando...", "a rede ainda espera");

    // O prazo do teste vence: o aviso aparece e os botões voltam.
    assert!(
        esperar(ui, PRAZO_DO_TESTE + Duration::from_secs(5), |ui| {
            c.lblAviso.text(ui) == "O servidor não respondeu a tempo. Verifique a rede e o endereço."
        }),
        "{}",
        c.lblAviso.text(ui)
    );
    assert_eq!(ui.color_name(c.lblAviso.id, "color"), Some("erro"));
    assert_eq!(c.btnTestar.text(ui), "Testar conexão");
    assert!(c.edtEndereco.enabled(ui) && c.btnTestar.enabled(ui) && c.btnSalvar.enabled(ui));
}

#[test]
fn fechar_no_meio_da_espera_fecha_na_hora() {
    let rt = runtime();
    let lento = rt.block_on(ServidorLento::subir(DEMORA_DO_SERVIDOR_LENTO));
    let mut app = conversa::app_com(nucleo(&rt)).expect("o app abre");
    let ui = &mut app.ui;
    let (form, c) = abrir(ui);

    digitar(ui, &c, &format!("127.0.0.1:{}", lento.porta()));
    testar(ui, &c);
    assert!(esperar(ui, Duration::from_secs(2), |ui| c.btnTestar.text(ui) == "Testando..."));
    esperar_a_conexao(&rt, &lento);

    let inicio = Instant::now();
    ui.key_down(
        form,
        KeyEvent {
            key: Key::Escape,
            modifiers: Modifiers::default(),
            repeat: false,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    assert!(
        inicio.elapsed() < CLIQUE,
        "o Esc esperou a rede: {:?}",
        inicio.elapsed()
    );
    assert!(!ui.contains(form), "o assistente fechou e foi liberado");

    // A tarefa do teste continua no tokio; o que ela entregaria vai para um form que não existe.
    assert!(!esperar(ui, Duration::from_millis(300), |_| false));
}

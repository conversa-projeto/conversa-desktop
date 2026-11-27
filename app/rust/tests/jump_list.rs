//! Testes da 9.10 (`TODO.md`, FC-908, DSK-28): a Jump List, o menu do clique direito no botão do
//! app na barra de tarefas. Sem janela de verdade e sem mexer na Jump List de quem roda o teste:
//! as tarefas são conferidas no form, e o clique nelas é o que a instância única entrega (os
//! argumentos repassados ao `abrir_de_novo`, 1.17).
//!
//! - as duas tarefas do form, "Nova conversa" e "Sair do Conversa", com os argumentos que o app lê;
//! - com o app aberto e a lista carregada, a "Nova conversa" traz a janela, mostra o Chat e põe o
//!   foco no "Pesquisar..." (o Ctrl+K); antes da lista, espera ela chegar;
//! - o "Sair do Conversa" fecha o app (como o da bandeja), e não traz a janela.
//!
//! Abrir o executável com o `--sair` sem o app aberto é o teste `instancia_unica`. 👤 Clicar na
//! Jump List de verdade fica com o responsável.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::{FrmConversas, FrmPrincipal};
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::{abrir_de_novo, secao_atual};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::argumentos::{ARGUMENTO_NOVA_CONVERSA, ARGUMENTO_SAIR, ArgumentosDoApp};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-jump-list";
const EU: i64 = 7;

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

async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        _ => sincronizacao_vazia(r),
    });
    http
}

fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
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
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    nucleo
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

fn abrir_a_janela(ui: &mut Ui) -> ComponentId {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 760.0);
    }
    ui.fire(janela, "on_activate", &EventArgs::None);
    ui.process_posted();
    ui.update_layout();
    janela
}

fn lista_carregada(ui: &Ui) -> bool {
    FrmConversas::components(ui).is_some_and(|c| c.lstConversas.item_count(ui) > 0)
}

#[test]
fn as_tarefas_do_form_sao_a_nova_conversa_e_o_sair_com_os_argumentos_do_app() {
    let app = conversa::app().expect("o app abre");
    let c = FrmPrincipal::components(&app.ui).expect("a janela principal");
    let tarefas: Vec<(String, String)> = c
        .tskBarra
        .tasks(&app.ui)
        .into_iter()
        .map(|t| (t.name, t.arguments))
        .collect();
    assert_eq!(
        tarefas,
        [
            ("Nova conversa".to_owned(), ARGUMENTO_NOVA_CONVERSA.to_owned()),
            ("Sair do Conversa".to_owned(), ARGUMENTO_SAIR.to_owned()),
        ]
    );
    for (_, argumento) in &tarefas {
        let lidos = ArgumentosDoApp::ler(std::slice::from_ref(argumento));
        assert_eq!(lidos.ignorados, 0, "{argumento}: o app conhece");
        assert!(lidos.nova_conversa || lidos.sair, "{argumento}");
    }
}

#[test]
fn a_nova_conversa_com_o_app_aberto_traz_a_janela_com_o_pesquisar() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    let janela = abrir_a_janela(ui);
    assert!(esperar(ui, lista_carregada), "a lista de conversas chega");
    let lista = FrmConversas::components(ui).expect("a lista");
    // A pessoa estava nas Configurações, com o foco em outro lugar.
    conversa::telas::principal::ligacao::mostrar_secao(ui, Secao::Configuracoes);
    ui.process_posted();
    assert_eq!(secao_atual(ui), Secao::Configuracoes);

    abrir_de_novo(ui, vec![ARGUMENTO_NOVA_CONVERSA.into()]);
    for _ in 0..3 {
        ui.process_posted();
        ui.update_layout();
    }

    assert_eq!(secao_atual(ui), Secao::Chat, "a seção Chat");
    assert_eq!(
        ui.focused(janela),
        Some(lista.edtBusca.id),
        "o foco no \"Pesquisar...\""
    );
    assert!(ui.is_open(janela));
}

#[test]
fn a_nova_conversa_antes_da_lista_espera_ela_chegar() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    // O começo do app pela tarefa (o app estava fechado): o `main` lê os argumentos antes da janela.
    conversa::telas::principal::inicio::usar_os_argumentos(
        ui,
        &ArgumentosDoApp::ler(&[ARGUMENTO_NOVA_CONVERSA.into()]),
    );
    let janela = abrir_a_janela(ui);
    assert!(esperar(ui, lista_carregada), "a lista de conversas chega");
    let lista = FrmConversas::components(ui).expect("a lista");
    assert!(
        esperar(ui, |ui| ui.focused(janela) == Some(lista.edtBusca.id)),
        "com a lista, o foco vai ao \"Pesquisar...\""
    );
    assert_eq!(secao_atual(ui), Secao::Chat);
}

#[test]
fn o_sair_da_jump_list_fecha_o_app_como_o_da_bandeja() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    assert!(ui.is_open(janela));
    let _ = ui.take_window_commands();

    abrir_de_novo(ui, vec![ARGUMENTO_NOVA_CONVERSA.into(), ARGUMENTO_SAIR.into()]);
    ui.process_posted();

    assert!(
        !ui.is_open(janela),
        "o \"Sair do Conversa\" fecha a janela (e com ela o app)"
    );
}

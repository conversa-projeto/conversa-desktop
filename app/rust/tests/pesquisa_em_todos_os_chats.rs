//! Teste da 8.5 (`TODO.md`, FC-801, PES-02; W `PesquisaAvancada.vue`; K `PesquisaViewModelTest.kt`):
//! a pesquisa em todos os chats, sem janela de verdade, com o banco em memória e o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//!
//! - o botão ao lado do "Pesquisar..." abre a pesquisa no lugar da lista, com o termo dela, e já
//!   pesquisa (o `GET /pesquisar` com a `conversa` 0); os resultados vêm agrupados por conversa,
//!   com o título e a contagem;
//! - um termo dentro de uma mensagem com `<img onerror>` mostra o texto literal: o rótulo sem
//!   marcação, com o destaque do Aylis (o W1 do web);
//! - o clique num resultado abre a conversa dele e pede a mensagem (o salto da 7.8), e a pesquisa
//!   fica aberta, como no web;
//! - sem resultado, o painel de estado; o × fecha, a lista volta e o "Pesquisar..." fica limpo.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Ui};
use conversa::generated::{
    Badge, Edit, FrmConversas, FrmConversasComponents, FrmPesquisa, FrmPesquisaComponents, FrmPrincipal, Label, Panel,
};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-pesquisa";
/// A mensagem com o HTML no texto (a da direta com o Bruno, a 42 da *fixture*).
const COM_HTML: &str = "<img src=x onerror=alert(1)> reunião & café";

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

/// Uma mensagem de texto como o `GET /pesquisar` manda.
fn resultado(id: i64, conversa_id: i64, remetente: &str, texto: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "remetente_id": 8, "remetente": remetente, "conversa_id": conversa_id,
        "inserida": format!("2026-11-20T12:00:{:02}.000Z", id % 60),
        "conteudos": [{"id": 1000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// O servidor falso: a lista da *fixture* (42 Bruno Lima, 43 arquivada, 44 Projeto), o
/// `GET /pesquisar` (com "img", só a do HTML; com "xyz", nada; senão, as três) e as mensagens do
/// chat vazias.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let conversas = fixtures::ler("conversas-casos.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/pesquisar") => {
            let texto = r.parametro("texto").unwrap_or_default();
            let lista = if texto.contains("xyz") {
                Vec::new()
            } else if texto.contains("img") {
                vec![resultado(11, 42, "Bruno", COM_HTML)]
            } else {
                vec![
                    resultado(10, 44, "Bruno", "Reunião de planejamento amanhã"),
                    resultado(11, 42, "Bruno", COM_HTML),
                    resultado(12, 44, "Ana", "a reunião foi adiada"),
                ]
            };
            Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
        }
        _ => None,
    });
    http
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor falso salvo e
/// a sessão aberta (a Ana, da *fixture* do login).
fn nucleo_na_conta(rt: &tokio::runtime::Runtime, pasta: &Path, servidor: &ServidorHttpFalso) -> Nucleo {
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
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
    });
    nucleo
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.layout();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_principal(ui: &mut Ui) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
}

/// A lista de conversas embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// A pesquisa embutida no `pnlLista`.
fn pesquisa(ui: &Ui) -> Option<FrmPesquisaComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmPesquisa::components_of(ui, form))
}

/// O que uma linha mostra: `[Projeto 2]` (o título e a contagem) ou `Bruno: trecho`.
fn linha(ui: &Ui, c: &FrmPesquisaComponents, indice: usize) -> Option<String> {
    let parte = |modelo: ComponentId| VirtualList::part(ui, c.lstResultados.id, indice, modelo);
    if (Panel {
        id: parte(c.pnlGrupoResultado.id)?,
    })
    .visible(ui)
    {
        let titulo = Label {
            id: parte(c.lblTituloGrupo.id)?,
        }
        .text(ui);
        let quantas = Badge {
            id: parte(c.bdgQuantasNoGrupo.id)?,
        }
        .text(ui);
        return Some(format!("[{titulo} {quantas}]"));
    }
    let remetente = Label {
        id: parte(c.lblRemetenteResultado.id)?,
    }
    .text(ui);
    let trecho = Label {
        id: parte(c.lblTrechoResultado.id)?,
    }
    .text(ui);
    Some(format!("{remetente}: {trecho}"))
}

/// Todas as linhas à vista.
fn linhas(ui: &Ui) -> Vec<String> {
    let Some(c) = pesquisa(ui) else {
        return Vec::new();
    };
    if !c.lstResultados.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstResultados.id)
        .into_iter()
        .filter_map(|i| linha(ui, &c, i))
        .collect()
}

/// O índice da linha do resultado com o `trecho`.
fn indice_do_resultado(ui: &Ui, trecho: &str) -> Option<usize> {
    let c = pesquisa(ui)?;
    VirtualList::visible(ui, c.lstResultados.id)
        .into_iter()
        .find(|&i| linha(ui, &c, i).is_some_and(|l| l.ends_with(trecho)))
}

/// Como a pessoa digitando no "Pesquisar..." da lista.
fn digitar_na_lista(ui: &mut Ui, texto: &str) {
    let campo: Edit = lista(ui).expect("lista").edtBusca;
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
}

/// Escreve no campo da pesquisa e aperta o Enter.
fn pesquisar_de_novo(ui: &mut Ui, texto: &str) {
    let campo = pesquisa(ui).expect("a pesquisa").edtPesquisaTodos;
    campo.set_text(ui, texto);
    let enter = KeyEvent {
        key: Key::Enter,
        ..KeyEvent::default()
    };
    ui.fire(campo.id, "on_key_down", &EventArgs::Key(enter));
}

/// A lista na tela (com as conversas da conta) e a pesquisa aberta pelo botão, com o `termo` no
/// "Pesquisar...".
fn abrir_a_pesquisa(ui: &mut Ui, nucleo: &Nucleo, termo: &str) {
    abrir_principal(ui);
    assert!(esperar(ui, |ui| lista(ui).is_some()), "a lista de conversas");
    // Os títulos dos grupos vêm da lista da conta: ela chega antes da pesquisa.
    assert!(
        esperar(ui, |_| nucleo.conversas().atuais().len() >= 3),
        "as conversas da fixture"
    );
    digitar_na_lista(ui, termo);
    let botao = lista(ui).expect("lista").btnPesquisarTodos;
    assert_eq!(botao.hint(ui), "Pesquisar em todos os chats");
    assert!(ui.click(botao.id), "o clique no botão");
    assert!(esperar(ui, |ui| pesquisa(ui).is_some()), "a pesquisa abriu");
}

const AGRUPADAS: [&str; 5] = [
    "[Projeto 2]",
    "Bruno: Reunião de planejamento amanhã",
    "Ana: a reunião foi adiada",
    "[Bruno Lima 1]",
    "Bruno: …onerror=alert(1)> reunião & café",
];

#[test]
fn o_botao_abre_a_pesquisa_com_o_termo_da_lista_e_mostra_os_grupos() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_pesquisa(ui, &nucleo, "  reunião ");

    let c = pesquisa(ui).expect("a pesquisa");
    assert_eq!(c.edtPesquisaTodos.text(ui), "reunião", "o termo da lista, aparado");
    assert_eq!(c.edtPesquisaTodos.placeholder(ui), "Pesquisar em todos os chats...");
    assert!(
        lista(ui).is_some_and(|l| !l.form.visible(ui)),
        "a lista de conversas fica escondida por baixo"
    );
    assert!(esperar(ui, |ui| linhas(ui) == AGRUPADAS), "as linhas: {:?}", linhas(ui));
    let pedidos = servidor.recebidas_em("GET", "/api/pesquisar");
    assert_eq!(pedidos.len(), 1, "uma pesquisa só");
    assert_eq!(pedidos[0].parametro("texto").as_deref(), Some("reunião"));
    assert_eq!(pedidos[0].parametro("conversa").as_deref(), Some("0"));
}

/// A linha "Teste:" da 8.5: o termo dentro de uma mensagem com `<img onerror>` mostra o texto
/// literal (o web põe o HTML no `v-html`: o W1).
#[test]
fn pesquisar_um_termo_numa_mensagem_com_img_onerror_mostra_o_texto_literal() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_pesquisa(ui, &nucleo, "");
    assert!(
        servidor.recebidas_em("GET", "/api/pesquisar").is_empty(),
        "em branco, nada vai"
    );

    pesquisar_de_novo(ui, "img onerror");
    let esperado = format!("Bruno: {COM_HTML}");
    assert!(
        esperar(ui, |ui| linhas(ui) == ["[Bruno Lima 1]", esperado.as_str()]),
        "as linhas: {:?}",
        linhas(ui)
    );
    let c = pesquisa(ui).expect("a pesquisa");
    let indice = indice_do_resultado(ui, COM_HTML).expect("o resultado");
    let trecho = Label {
        id: VirtualList::part(ui, c.lstResultados.id, indice, c.lblTrechoResultado.id).expect("o trecho"),
    };
    assert_eq!(trecho.text(ui), COM_HTML, "o texto como foi escrito, com o & também");
    assert!(!trecho.markup(ui), "sem marcação: nada vira estilo");
    assert_eq!(
        trecho.highlight(ui),
        "onerror",
        "o destaque do Aylis, na palavra mais comprida"
    );
}

#[test]
fn o_clique_num_resultado_abre_a_conversa_dele_na_mensagem_e_a_pesquisa_fica() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_pesquisa(ui, &nucleo, "reunião");
    assert!(esperar(ui, |ui| linhas(ui) == AGRUPADAS), "as linhas: {:?}", linhas(ui));

    let c = pesquisa(ui).expect("a pesquisa");
    let indice = indice_do_resultado(ui, "a reunião foi adiada").expect("o resultado da 44");
    let painel = VirtualList::part(ui, c.lstResultados.id, indice, c.pnlResultado.id).expect("a linha");
    ui.fire(painel, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(_, id)| id == 44)),
        "a conversa do resultado abriu"
    );
    let pediu_a_mensagem = |servidor: &ServidorHttpFalso| {
        servidor.recebidas_em("GET", "/api/mensagens").iter().any(|r| {
            r.parametro("conversa").as_deref() == Some("44")
                && r.parametro("mensagemreferencia").as_deref() == Some("12")
        })
    };
    let inicio = Instant::now();
    while !pediu_a_mensagem(&servidor) && inicio.elapsed() < PRAZO {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(pediu_a_mensagem(&servidor), "o salto pediu a mensagem 12 (7.8)");
    assert!(pesquisa(ui).is_some(), "a pesquisa fica aberta, como no web");

    // A outra conversa, pelo Enter na linha.
    let indice = indice_do_resultado(ui, "reunião & café").expect("o resultado da 42");
    let painel = VirtualList::part(ui, c.lstResultados.id, indice, c.pnlResultado.id).expect("a linha");
    let enter = KeyEvent {
        key: Key::Enter,
        ..KeyEvent::default()
    };
    ui.fire(painel, "on_key_down", &EventArgs::Key(enter));
    assert!(
        esperar(ui, |ui| conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(_, id)| id == 42)),
        "a outra conversa abriu"
    );
}

#[test]
fn sem_resultado_o_painel_de_estado_e_o_x_devolve_a_lista_com_a_busca_limpa() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_pesquisa(ui, &nucleo, "xyz");
    assert!(
        esperar(ui, |ui| pesquisa(ui).is_some_and(|c| {
            c.pnlEstadoPesquisa.visible(ui) && !c.lstResultados.visible(ui)
        }) && !servidor
            .recebidas_em("GET", "/api/pesquisar")
            .is_empty()),
        "o painel de estado, sem a lista"
    );

    let c = pesquisa(ui).expect("a pesquisa");
    assert_eq!(c.btnCancelarPesquisa.hint(ui), "Cancelar");
    assert!(ui.click(c.btnCancelarPesquisa.id));
    assert!(esperar(ui, |ui| pesquisa(ui).is_none()), "a pesquisa fechou");
    let l = lista(ui).expect("a lista");
    assert!(l.form.visible(ui), "a lista de conversas voltou");
    assert_eq!(l.edtBusca.text(ui), "", "o \"Pesquisar...\" limpo, como o web");
}

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da pesquisa em todos os chats (os grupos com o destaque, e a mensagem com o HTML),
/// desenhadas pelo renderizador da janela, fora da tela, com o servidor falso. Não roda com os
/// outros testes: `cargo test -p conversa --test pesquisa_em_todos_os_chats fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_pesquisa() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    abrir_a_pesquisa(&mut h.ui, &nucleo, "reunião");
    assert!(
        esperar(&mut h.ui, |ui| linhas(ui) == AGRUPADAS),
        "as linhas: {:?}",
        linhas(&h.ui)
    );
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    foto(&mut h, "pesquisa-em-todos-os-chats.png");
    pesquisar_de_novo(&mut h.ui, "img onerror");
    assert!(
        esperar(&mut h.ui, |ui| linhas(ui).len() == 2),
        "as linhas: {:?}",
        linhas(&h.ui)
    );
    foto(&mut h, "pesquisa-em-todos-os-chats-html.png");
    pesquisar_de_novo(&mut h.ui, "xyz");
    assert!(esperar(&mut h.ui, |ui| linhas(ui).is_empty()));
    foto(&mut h, "pesquisa-em-todos-os-chats-vazia.png");
}

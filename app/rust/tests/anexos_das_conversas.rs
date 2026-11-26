//! Teste da 8.15 e da 8.26 (`TODO.md`, FC-809, FC-424, ANX-13; W `components/AnexosPage.vue` e
//! `AnexosLista.vue`; K `AnexosDaConversaViewModelTest.kt`): a galeria na seção Anexos da barra,
//! sem janela de verdade, com o banco em memória, o socket falso e um servidor falso (nada sai da
//! máquina).
//!
//! - a seção pede o `GET /anexos?conversa=0` e mostra os anexos de duas conversas diferentes, cada
//!   um com o nome da sua (a descrição do grupo; o nome da direta, da lista da conta);
//! - os filtros pedem de novo com a `direcao` e os `tipos` certos; "Imagens" fica em grade;
//! - o "Ver anexos" do painel do grupo abre a seção já na conversa, com o nome dela em cima, e o
//!   "×" volta a todas;
//! - a lista perto do fim pede a próxima página pelo último `anexo_id`, e a curta encerra;
//! - a falha mostra o "Tentar de novo"; o fim da sessão tira a galeria.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::{ComponentId, Ui};
use conversa::generated::{FrmAnexosComponents, FrmEstado, FrmPrincipal, Label, Panel};
use conversa::telas::anexos::ligacao as galeria;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::secao_atual;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-anexos";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A direta com o Bruno, da *fixture* da lista (sem descrição no `GET /anexos`).
const DIRETA: i64 = 42;
/// O grupo "Projeto" da *fixture*.
const GRUPO: i64 = 44;
const ROTA: &str = "/api/anexos";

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

fn item(anexo_id: i64, tipo: i32, nome: &str, conversa: i64, descricao: Option<&str>, autor: (i64, &str)) -> Value {
    json!({
        "anexo_id": anexo_id,
        "identificador": format!("{anexo_id:064x}"),
        "nome": nome,
        "extensao": nome.rsplit_once('.').map(|(_, e)| e),
        "tamanho": 2048,
        "criado_em": "2026-10-06T12:00:00.000Z",
        "tipo": tipo,
        "mensagem_id": anexo_id * 10,
        "conversa_id": conversa,
        "conversa_descricao": descricao,
        "autor_id": autor.0,
        "autor_nome": autor.1,
        "url": null
    })
}

/// Os anexos do servidor falso, do mais novo ao mais antigo:
/// - 30: o PDF que o Bruno mandou na direta;
/// - 20: a foto que eu mandei no grupo "Projeto";
/// - 10: a gravação que o Bruno mandou na direta.
fn todos() -> Vec<Value> {
    vec![
        item(30, 3, "relatorio.pdf", DIRETA, None, (BRUNO, "Bruno Lima")),
        item(20, 2, "foto.jpg", GRUPO, Some("Projeto"), (EU, "Ana Souza")),
        item(10, 5, "gravacao.ogg", DIRETA, None, (BRUNO, "Bruno Lima")),
    ]
}

/// O que o servidor falso responde no `GET /anexos`.
struct Respostas {
    status: u16,
    /// 65 anexos (60 + 5), para a paginação.
    muitos: bool,
}

struct Servidor {
    http: ServidorHttpFalso,
    respostas: Arc<Mutex<Respostas>>,
}

/// A resposta do `GET /anexos` para os parâmetros do pedido.
fn responder(respostas: &Respostas, conversa: i64, tipos: &str, direcao: &str, antes: i64) -> String {
    if respostas.muitos {
        let (de, quantos) = if antes == 0 { (1000, 60) } else { (antes - 1, 5) };
        let lista: Vec<Value> = (0..quantos)
            .map(|i| {
                let id = de - i;
                item(id, 3, &format!("doc{id}.zip"), DIRETA, None, (BRUNO, "Bruno Lima"))
            })
            .collect();
        return Value::Array(lista).to_string();
    }
    let tipos: Vec<i64> = tipos.split(',').filter_map(|t| t.parse().ok()).collect();
    let lista: Vec<Value> = todos()
        .into_iter()
        .filter(|a| conversa == 0 || a["conversa_id"] == conversa)
        .filter(|a| tipos.is_empty() || tipos.contains(&a["tipo"].as_i64().unwrap_or_default()))
        .filter(|a| match direcao {
            "enviados" => a["autor_id"] == EU,
            "recebidos" => a["autor_id"] != EU,
            _ => true,
        })
        .collect();
    Value::Array(lista).to_string()
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = fixtures::ler("conversas-casos.json");
        let respostas = Arc::new(Mutex::new(Respostas {
            status: 200,
            muitos: false,
        }));
        http.despachar({
            let respostas = Arc::clone(&respostas);
            move |r| {
                let respostas = respostas.lock().expect("as respostas");
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", ROTA) if respostas.status == 200 => {
                        let numero = |nome: &str| r.parametro(nome).and_then(|v| v.parse().ok()).unwrap_or(0);
                        let corpo = responder(
                            &respostas,
                            numero("conversa"),
                            &r.parametro("tipos").unwrap_or_default(),
                            &r.parametro("direcao").unwrap_or_default(),
                            numero("antes"),
                        );
                        Some(RespostaFalsa::json(200, &corpo))
                    }
                    ("GET", ROTA) => Some(RespostaFalsa::json(
                        respostas.status,
                        r#"{"error":"Os anexos não estão disponíveis agora."}"#,
                    )),
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, respostas }
    }

    /// Os pedidos do `GET /anexos`: (conversa, direcao, tipos, antes).
    fn pedidos(&self) -> Vec<(String, String, String, String)> {
        self.http
            .recebidas_em("GET", ROTA)
            .iter()
            .map(|r| {
                (
                    r.parametro("conversa").unwrap_or_default(),
                    r.parametro("direcao").unwrap_or_default(),
                    r.parametro("tipos").unwrap_or_default(),
                    r.parametro("antes").unwrap_or_default(),
                )
            })
            .collect()
    }

    fn falhar(&self, falhar: bool) {
        self.respostas.lock().expect("as respostas").status = if falhar { 400 } else { 200 };
    }

    fn muitos(&self) {
        self.respostas.lock().expect("as respostas").muitos = true;
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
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
    let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    let inicio = Instant::now();
    while ![DIRETA, GRUPO]
        .iter()
        .all(|id| nucleo.conversas().atuais().iter().any(|c| c.id == *id))
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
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

/// A janela aberta, na conta.
fn abrir_a_janela(ui: &mut Ui) -> ComponentId {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 760.0);
    }
    ui.process_posted();
    ui.update_layout();
    janela
}

/// O clique no botão "Anexos" da barra abre a galeria, com a lista carregada.
fn abrir_a_galeria(ui: &mut Ui) -> FrmAnexosComponents {
    let p = FrmPrincipal::components(ui).expect("o principal");
    assert!(ui.click(p.btnAnexos.id), "o botão Anexos");
    assert!(esperar(ui, |ui| galeria::aberto(ui).is_some()), "a galeria abre");
    let c = galeria::aberto(ui).expect("a galeria");
    assert!(
        esperar(ui, |ui| c.lstAnexos.visible(ui) || estado(ui, &c).is_some()),
        "a galeria carrega"
    );
    c
}

/// O título do painel de estado à mostra (o vazio ou o erro), se houver.
fn estado(ui: &Ui, c: &FrmAnexosComponents) -> Option<String> {
    if !c.pnlEstadoAnexos.visible(ui) {
        return None;
    }
    let form = ui.children(c.pnlEstadoAnexos.id).first().copied()?;
    let e = FrmEstado::components_of(ui, form)?;
    if e.estVazio.visible(ui) {
        Some(e.estVazio.title(ui))
    } else if e.estErro.visible(ui) {
        Some(format!("{} [{}]", e.estErro.title(ui), e.estErro.action(ui)))
    } else {
        None
    }
}

fn texto(ui: &Ui, linha: ComponentId, nome: &str) -> String {
    ui.find_in(linha, nome)
        .map(|id| Label { id }.text(ui))
        .unwrap_or_default()
}

/// Os itens à vista na lista: "nome · detalhe · autor".
fn linhas(ui: &Ui, c: &FrmAnexosComponents) -> Vec<String> {
    if !c.lstAnexos.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstAnexos.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, c.lstAnexos.id, i)?;
            let item = Panel {
                id: ui.find_in(row, "pnlItemAnexo")?,
            };
            if !item.visible(ui) {
                return None;
            }
            Some(format!(
                "{} · {} · {}",
                texto(ui, row, "lblNomeAnexo"),
                texto(ui, row, "lblDetalheAnexo"),
                texto(ui, row, "lblAutorAnexo")
            ))
        })
        .collect()
}

/// Quantas células da grade estão à vista.
fn celulas(ui: &Ui, c: &FrmAnexosComponents) -> usize {
    if !c.lstAnexos.visible(ui) {
        return 0;
    }
    VirtualList::visible(ui, c.lstAnexos.id)
        .into_iter()
        .filter_map(|i| VirtualList::item(ui, c.lstAnexos.id, i))
        .map(|row| {
            (1..=6)
                .filter(|n| {
                    ui.find_in(row, &format!("pnlCelulaAnexo{n}"))
                        .is_some_and(|id| Panel { id }.visible(ui))
                })
                .count()
        })
        .sum()
}

#[test]
fn a_secao_anexos_mostra_os_anexos_de_duas_conversas_com_o_nome_de_cada_uma() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);

    let c = abrir_a_galeria(ui);
    assert!(esperar(ui, |ui| linhas(ui, &c).len() == 3), "{:?}", linhas(ui, &c));

    let mostradas = linhas(ui, &c);
    assert!(mostradas[0].starts_with("relatorio.pdf · 2.0 KB · "), "{mostradas:?}");
    assert!(
        mostradas[0].ends_with(" · Bruno Lima · Bruno Lima"),
        "a direta pelo nome da lista: {mostradas:?}"
    );
    assert!(mostradas[1].starts_with("foto.jpg · "), "{mostradas:?}");
    assert!(
        mostradas[1].contains(" · Projeto · "),
        "o grupo pela descrição: {mostradas:?}"
    );
    assert!(mostradas[2].starts_with("gravacao.ogg · "), "{mostradas:?}");
    assert_eq!(
        servidor.pedidos(),
        [("0".into(), "".into(), "2,3,4,5".into(), "0".into())],
        "todas as conversas, sem filtro"
    );
    assert!(!c.pnlConversaAnexos.visible(ui), "sem conversa escolhida, sem o chip");
    assert!(c.btnDirecaoTodos.checked(ui) && c.btnTiposTodos.checked(ui));
}

#[test]
fn os_filtros_pedem_de_novo_e_as_imagens_ficam_em_grade() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_a_galeria(ui);
    assert!(esperar(ui, |ui| linhas(ui, &c).len() == 3));

    assert!(ui.click(c.btnRecebidos.id));
    assert!(esperar(ui, |ui| linhas(ui, &c).len() == 2), "{:?}", linhas(ui, &c));
    assert!(c.btnRecebidos.checked(ui) && !c.btnDirecaoTodos.checked(ui));
    assert_eq!(
        servidor.pedidos().last().map(|p| p.1.clone()).as_deref(),
        Some("recebidos")
    );

    assert!(ui.click(c.btnEnviados.id));
    assert!(ui.click(c.btnImagens.id));
    assert!(esperar(ui, |ui| celulas(ui, &c) == 1), "a foto na grade");
    assert!(linhas(ui, &c).is_empty(), "na grade, sem as linhas da lista");
    // Os dois cliques seguidos fazem dois pedidos ao mesmo tempo, que chegam ao servidor em
    // qualquer ordem: a tela (a foto na grade) é a do último clique, e o pedido dele foi feito.
    let das_imagens_enviadas: (String, String, String, String) =
        ("0".into(), "enviados".into(), "2".into(), "0".into());
    assert!(
        servidor.pedidos().contains(&das_imagens_enviadas),
        "{:?}",
        servidor.pedidos()
    );
    assert!(c.btnImagens.checked(ui) && !c.btnTiposTodos.checked(ui));

    assert!(ui.click(c.btnGravacoes.id));
    assert!(esperar(ui, |ui| estado(ui, &c).as_deref() == Some("Nenhum anexo encontrado")));
}

#[test]
fn o_ver_anexos_do_grupo_abre_a_secao_na_conversa_e_o_x_volta_a_todas() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);

    conversa::telas::dados_do_grupo::ligacao::abrir(ui, &nucleo, GRUPO).expect("o painel do grupo");
    let (painel, _) = conversa::telas::dados_do_grupo::ligacao::aberto(ui).expect("o painel aberto");
    assert!(ui.click(painel.btnVerAnexos.id), "o Ver anexos");
    assert!(esperar(ui, |ui| secao_atual(ui) == Secao::Anexos), "a seção Anexos");
    assert!(esperar(ui, |ui| galeria::aberto(ui).is_some()));
    let c = galeria::aberto(ui).expect("a galeria");
    assert!(esperar(ui, |ui| linhas(ui, &c).len() == 1), "{:?}", linhas(ui, &c));
    assert!(c.pnlConversaAnexos.visible(ui), "o chip da conversa");
    assert_eq!(c.lblConversaAnexos.text(ui), "Projeto");
    assert_eq!(
        servidor.pedidos(),
        [("44".into(), "".into(), "2,3,4,5".into(), "0".into())],
        "um pedido só, já na conversa"
    );
    assert!(
        !linhas(ui, &c)[0].contains(" · Projeto"),
        "na conversa escolhida, o item não repete o nome dela"
    );

    assert!(ui.click(c.btnLimparConversa.id), "o ×");
    assert!(esperar(ui, |ui| linhas(ui, &c).len() == 3));
    assert!(!c.pnlConversaAnexos.visible(ui));
    assert_eq!(servidor.pedidos().last().map(|p| p.0.clone()).as_deref(), Some("0"));
}

#[test]
fn perto_do_fim_vem_a_proxima_pagina_e_a_curta_encerra() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.muitos();
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_a_galeria(ui);
    assert!(esperar(ui, |ui| c.lstAnexos.item_count(ui) == 60));
    assert_eq!(servidor.pedidos().len(), 1, "as primeiras linhas não pedem mais");

    VirtualList::scroll_to_item(ui, c.lstAnexos.id, 59, ScrollAlign::End, 0.0);
    assert!(esperar(ui, |ui| c.lstAnexos.item_count(ui) == 65), "a segunda página");
    assert_eq!(servidor.pedidos()[1].3, "941", "pelo último anexo_id que veio");

    VirtualList::scroll_to_item(ui, c.lstAnexos.id, 64, ScrollAlign::End, 0.0);
    for _ in 0..20 {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(servidor.pedidos().len(), 2, "vieram 5: acabou, sem outro pedido");
}

#[test]
fn a_falha_mostra_o_tentar_de_novo_e_o_fim_da_sessao_tira_a_galeria() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.falhar(true);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_a_galeria(ui);
    assert!(
        esperar(ui, |ui| estado(ui, &c).is_some_and(|t| t.ends_with("[Tentar de novo]"))),
        "o erro: {:?}",
        estado(ui, &c)
    );
    assert!(
        estado(ui, &c).is_some_and(|t| t.contains("Os anexos não estão disponíveis agora.")),
        "o texto do servidor: {:?}",
        estado(ui, &c)
    );

    servidor.falhar(false);
    let form = ui.children(c.pnlEstadoAnexos.id).first().copied().expect("o estado");
    let e = FrmEstado::components_of(ui, form).expect("o frmEstado");
    ui.fire(e.estErro.id, "on_action", &aylis::core::EventArgs::None);
    assert!(esperar(ui, |ui| linhas(ui, &c).len() == 3), "{:?}", linhas(ui, &c));

    // O "Sair da conta": a galeria sai com a sessão.
    let p = FrmPrincipal::components(ui).expect("o principal");
    ui.fire(p.btnConfiguracoes.id, "on_click", &aylis::core::EventArgs::None);
    ui.fire(p.btnSairDaConta.id, "on_click", &aylis::core::EventArgs::None);
    assert!(
        esperar(ui, |ui| galeria::aberto(ui).is_none()),
        "o fim da sessão tira a galeria"
    );
}

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da galeria (a lista de todas, a grade das imagens, a conversa escolhida e o vazio),
/// desenhadas pelo renderizador da janela, fora da tela, com os servidores falsos (para a
/// comparação visual com o web, 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test anexos_das_conversas fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_anexos() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    abrir_a_janela(&mut h.ui);
    let c = abrir_a_galeria(&mut h.ui);
    assert!(esperar(&mut h.ui, |ui| linhas(ui, &c).len() == 3));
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
    foto(&mut h, "anexos-todos.png");
    assert!(h.ui.click(c.btnImagens.id));
    assert!(esperar(&mut h.ui, |ui| celulas(ui, &c) == 1));
    foto(&mut h, "anexos-imagens.png");
    assert!(h.ui.click(c.btnTiposTodos.id));
    assert!(esperar(&mut h.ui, |ui| linhas(ui, &c).len() == 3));
    galeria::mostrar_da_conversa(&mut h.ui, GRUPO);
    assert!(esperar(&mut h.ui, |ui| linhas(ui, &c).len() == 1));
    foto(&mut h, "anexos-do-grupo.png");
    assert!(h.ui.click(c.btnGravacoes.id));
    assert!(esperar(&mut h.ui, |ui| estado(ui, &c).is_some()));
    foto(&mut h, "anexos-vazio.png");
}

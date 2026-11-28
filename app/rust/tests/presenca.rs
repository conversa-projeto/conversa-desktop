//! Teste da 2.15 (`TODO.md`, FC-213, PRE-01, PRE-02; ≈ W `components/IndicadorPresenca.vue`): a
//! bolinha da presença, sem janela de verdade, com o banco em memória, o servidor falso e o socket
//! falso do `conversa-testes` (nada sai da máquina).
//!
//! - a lista (a direta com o Bruno), a "Nova conversa" (a Carla) e os participantes do grupo
//!   mostram verde (ativo) e amarelo (ausente); o offline fica sem bolinha;
//! - a presença vem do `GET /contatos/presenca` de cada conexão e muda a cada WS 60;
//! - o meu avatar na barra mostra como os outros me veem, com o offline em cinza e a dica "Para os
//!   outros você aparece ..."; o socket que cai volta o meu para offline (como o web);
//! - (2.21, FC-216) os participantes com o grupo aberto têm o "nesta conversa": o começo do `GET
//!   /conversa/presentes` ao abrir o painel, cada WS 63 do grupo, e o pedido de novo na
//!   reconexão.
//!
//! O cabeçalho da conversa (Etapa 3) ainda não existe: a bolinha e o subtítulo dele entram com ele.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Presence, VirtualList};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PointF, PointerButton, PointerEvent, Ui};
use aylis::prelude::PropEnum;
use conversa::componentes::avatar::AvatarConversa;
use conversa::generated::{
    FrmConversas, FrmConversasComponents, FrmDadosDoGrupoComponents, FrmPrincipal, Label, Panel,
};
use conversa::telas::dados_do_grupo::ligacao;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-presenca";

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

/// A própria conta (7), o Bruno (8, com a direta da *fixture*) e duas pessoas sem direta.
const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"},
    {"id":9,"nome":"Conceição Dias","login":"conceicao"},
    {"id":10,"nome":"Carla Ávila","login":"carla"}
]"#;

/// O servidor falso: a lista da *fixture*, os contatos, o grupo "Projeto" (44) com a Ana, o Bruno
/// e a Carla, a presença e quem está com o grupo aberto, que o teste muda. O resto da
/// ressincronização volta vazio.
struct Servidor {
    http: ServidorHttpFalso,
    presenca: Arc<Mutex<String>>,
    /// O corpo do `GET /conversa/presentes` do grupo.
    presentes: Arc<Mutex<String>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let presenca = Arc::new(Mutex::new(
            r#"[{"usuario_id":8,"estado":"ativo"},{"usuario_id":10,"estado":"ausente"}]"#.to_string(),
        ));
        let presentes = Arc::new(Mutex::new("[]".to_string()));
        let conversas = fixtures::ler("conversas-casos.json");
        http.despachar({
            let presenca = Arc::clone(&presenca);
            let presentes = Arc::clone(&presentes);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/conversa/presentes") if r.parametro("conversa").as_deref() == Some("44") => {
                    Some(RespostaFalsa::json(200, &presentes.lock().expect("os presentes")))
                }
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
                ("GET", "/api/contatos/presenca") => {
                    Some(RespostaFalsa::json(200, &presenca.lock().expect("a presença")))
                }
                ("GET", "/api/conversa/usuarios") => Some(RespostaFalsa::json(
                    200,
                    r#"[{"id":308,"usuario_id":8,"nome":"Bruno Lima"},
                        {"id":307,"usuario_id":7,"nome":"Ana Souza"},
                        {"id":310,"usuario_id":10,"nome":"Carla Ávila"}]"#,
                )),
                _ => sincronizacao_vazia(r),
            }
        });
        Self {
            http,
            presenca,
            presentes,
        }
    }
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor e o socket
/// falsos, a sessão aberta (a Ana, da *fixture* do login) e os contatos já no banco.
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
    let contatos = nucleo.contatos().expect("com o banco, os contatos").clone();
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
        assert!(contatos.atualizar().await, "o GET /usuario/contatos");
    });
    nucleo
}

/// A conexão do socket da sessão, depois do login dela.
fn conexao(rt: &tokio::runtime::Runtime, socket: &SocketFalso) -> ConexaoFalsa {
    rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    })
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

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

/// A lista embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// Um componente da linha `indice` da lista, pelo nome.
fn na_linha(ui: &Ui, indice: usize, nome: &str) -> Option<ComponentId> {
    let c = lista(ui)?;
    let row = VirtualList::item(ui, c.lstConversas.id, indice)?;
    ui.find_in(row, nome)
}

/// Os títulos das conversas e os cabeçalhos das seções à vista na lista.
fn conversas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter_map(|i| {
            if (Panel {
                id: na_linha(ui, i, "pnlSecao")?,
            })
            .visible(ui)
            {
                return Some(format!(
                    "[{}]",
                    Label {
                        id: na_linha(ui, i, "lblSecao")?,
                    }
                    .text(ui)
                ));
            }
            Some(
                Label {
                    id: na_linha(ui, i, "lblTitulo")?,
                }
                .text(ui),
            )
        })
        .collect()
}

fn presenca_de(ui: &Ui, avatar: Option<ComponentId>) -> Option<Presence> {
    avatar.and_then(|id| ui.get::<AvatarConversa>(id)).map(|a| a.presence)
}

/// A bolinha da conversa na linha `indice`.
fn na_conversa(ui: &Ui, indice: usize) -> Option<Presence> {
    presenca_de(ui, na_linha(ui, indice, "avtConversa"))
}

/// A bolinha do contato `nome` da "Nova conversa".
fn no_contato(ui: &Ui, nome: &str) -> Option<Presence> {
    let c = lista(ui)?;
    VirtualList::visible(ui, c.lstConversas.id).into_iter().find_map(|i| {
        let painel = Panel {
            id: na_linha(ui, i, "pnlContato")?,
        };
        let rotulo = Label {
            id: na_linha(ui, i, "lblContato")?,
        };
        if painel.visible(ui) && rotulo.text(ui) == nome {
            presenca_de(ui, na_linha(ui, i, "avtContato"))
        } else {
            None
        }
    })
}

/// O meu avatar na barra: a bolinha (`online`, `away`, `offline`) e a dica do botão.
fn na_barra(ui: &Ui) -> (String, String) {
    let c = FrmPrincipal::components(ui).expect("a janela principal");
    (c.avtPerfil.presence(ui).name().to_owned(), c.btnConfiguracoes.hint(ui))
}

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        ..PointerEvent::default()
    }
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
}

/// O "Dados do grupo" do menu do "Projeto" (a linha 1, o quinto item à mostra no grupo).
fn abrir_o_painel(ui: &mut Ui, principal: ComponentId) -> FrmDadosDoGrupoComponents {
    let item = na_linha(ui, 1, "pnlItem").expect("a linha está à vista");
    let r = ui.absolute_rect(item).expect("a linha tem lugar");
    let p = PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0);
    ui.pointer_down(principal, mouse(p, PointerButton::Secondary));
    ui.pointer_up(principal, mouse(p, PointerButton::Secondary));
    let c = lista(ui).expect("a lista");
    let itens = [
        c.mniFixar,
        c.mniDesafixar,
        c.mniArquivar,
        c.mniDesarquivar,
        c.mniDadosDoGrupo,
    ];
    let posicao = itens
        .iter()
        .filter(|i| i.visible(ui))
        .position(|i| i.id == c.mniDadosDoGrupo.id)
        .expect("o menu do grupo tem o \"Dados do grupo\"");
    for _ in 0..=posicao {
        tecla(ui, principal, Key::Down);
    }
    tecla(ui, principal, Key::Enter);
    assert!(esperar(ui, |ui| ligacao::aberto(ui).is_some()), "o painel abre");
    ligacao::aberto(ui).expect("o painel").0
}

/// Os participantes à vista, com a bolinha de cada um.
fn participantes(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> Vec<(String, Option<Presence>)> {
    VirtualList::visible(ui, p.lstMembros.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, p.lstMembros.id, i)?;
            let nome = Label {
                id: ui.find_in(row, "lblParticipante")?,
            }
            .text(ui);
            Some((nome, presenca_de(ui, ui.find_in(row, "avtParticipante"))))
        })
        .collect()
}

/// Os participantes à vista com o "nesta conversa".
fn nesta_conversa(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> Vec<String> {
    VirtualList::visible(ui, p.lstMembros.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, p.lstMembros.id, i)?;
            let aviso = Label {
                id: ui.find_in(row, "lblNestaConversa")?,
            };
            if !aviso.visible(ui) {
                return None;
            }
            Some(
                Label {
                    id: ui.find_in(row, "lblParticipante")?,
                }
                .text(ui),
            )
        })
        .collect()
}

/// Deixa a tela andar um pouco, sem esperar nada (para conferir que algo **não** aconteceu).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(400) {
        ui.process_posted();
        ui.layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

const SEM_TERMO: [&str; 3] = ["Bruno Lima", "Projeto", "[Arquivadas (1)]"];

#[test]
fn a_bolinha_segue_a_presenca_na_lista_nos_contatos_no_grupo_e_na_barra() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == SEM_TERMO),
        "a lista: {:?}",
        conversas(ui)
    );
    let ws = conexao(&rt, &socket);

    // A presença da conexão: o Bruno ativo (verde) na direta; o grupo nunca tem bolinha.
    assert!(
        esperar(ui, |ui| na_conversa(ui, 0) == Some(Presence::Online)),
        "o Bruno ativo: {:?}",
        na_conversa(ui, 0)
    );
    assert_eq!(na_conversa(ui, 1), Some(Presence::None), "o grupo");
    // Antes do meu 60, os outros ainda não me veem: offline, em cinza.
    assert_eq!(
        na_barra(ui),
        (
            "offline".to_string(),
            "Configurações\nPara os outros você aparece offline".to_string()
        )
    );
    // O meu avatar com o meu nome, de onde sai a inicial (W `inicialUsuario`).
    assert_eq!(
        FrmPrincipal::components(ui)
            .expect("a janela principal")
            .avtPerfil
            .display_name(ui),
        "Ana Souza"
    );

    // O meu 60 (logo depois do login) e o Bruno que fica parado.
    ws.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ativo"}"#);
    ws.enviar(r#"{"tipo":60,"usuario_id":8,"online":true,"estado":"ausente"}"#);
    assert!(
        esperar(ui, |ui| na_barra(ui).0 == "online"
            && na_conversa(ui, 0) == Some(Presence::Away)),
        "o meu ativo e o Bruno ausente: {:?} {:?}",
        na_barra(ui),
        na_conversa(ui, 0)
    );
    assert_eq!(na_barra(ui).1, "Configurações\nPara os outros você aparece ativo");

    // Eu parada (o 63 é da 2.16; aqui o servidor manda o 60): amarelo na barra.
    ws.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ausente"}"#);
    assert!(
        esperar(ui, |ui| na_barra(ui)
            == (
                "away".to_string(),
                "Configurações\nPara os outros você aparece ausente".to_string()
            )),
        "o meu ausente: {:?}",
        na_barra(ui)
    );
    ws.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ativo"}"#);
    assert!(esperar(ui, |ui| na_barra(ui).0 == "online"));

    // A "Nova conversa": a Carla (ausente na lista da conexão) com a bolinha amarela.
    let c = lista(ui).expect("a lista");
    c.edtBusca.set_text(ui, "carla");
    ui.fire(c.edtBusca.id, "on_change", &EventArgs::None);
    assert!(
        esperar(ui, |ui| no_contato(ui, "Carla Ávila") == Some(Presence::Away)),
        "a Carla ausente na Nova conversa: {:?}",
        no_contato(ui, "Carla Ávila")
    );
    c.edtBusca.set_text(ui, "");
    ui.fire(c.edtBusca.id, "on_change", &EventArgs::None);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));

    // Os participantes do grupo: eu ativa, o Bruno ausente e a Carla ausente.
    let p = abrir_o_painel(ui, principal);
    let esperado = vec![
        ("Ana Souza (você)".to_string(), Some(Presence::Online)),
        ("Bruno Lima".to_string(), Some(Presence::Away)),
        ("Carla Ávila".to_string(), Some(Presence::Away)),
    ];
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == esperado),
        "os participantes: {:?}",
        participantes(ui, &p)
    );

    // O Bruno saiu: sem bolinha na lista e no painel, na hora.
    ws.enviar(r#"{"tipo":60,"usuario_id":8,"online":false,"estado":"offline"}"#);
    assert!(
        esperar(ui, |ui| na_conversa(ui, 0) == Some(Presence::None)
            && participantes(ui, &p).get(1).map(|m| m.1) == Some(Some(Presence::None))),
        "o Bruno offline: {:?} {:?}",
        na_conversa(ui, 0),
        participantes(ui, &p)
    );

    // O socket caiu: o meu volta a offline (como o web), na barra e no painel.
    *servidor.presenca.lock().expect("a presença") =
        r#"[{"usuario_id":8,"estado":"ativo"},{"usuario_id":10,"estado":"ausente"}]"#.to_string();
    ws.cair();
    let meu_no_painel = |ui: &Ui| participantes(ui, &p).first().map(|m| m.1);
    assert!(
        esperar(ui, |ui| na_barra(ui).0 == "offline"
            && meu_no_painel(ui) == Some(Some(Presence::None))),
        "o meu offline sem o socket: {:?} {:?}",
        na_barra(ui),
        participantes(ui, &p)
    );
    assert_eq!(na_barra(ui).1, "Configurações\nPara os outros você aparece offline");

    // Ele volta sozinho, e a lista da conexão nova traz o Bruno de volta; o meu, só o 60 traz.
    let _ws = conexao(&rt, &socket);
    assert!(
        esperar(ui, |ui| na_conversa(ui, 0) == Some(Presence::Online)),
        "o Bruno pela lista da conexão nova: {:?}",
        na_conversa(ui, 0)
    );
    assert_eq!(na_barra(ui).0, "offline");
}

#[test]
fn quem_esta_com_o_grupo_aberto_aparece_nesta_conversa() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    // O Bruno com o grupo aberto, e eu também, de outro aparelho.
    *servidor.presentes.lock().expect("os presentes") = "[8, 7]".to_string();
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let ws = conexao(&rt, &socket);

    // O painel pede quem está com o grupo aberto: o "nesta conversa" só no Bruno, à direita.
    let p = abrir_o_painel(ui, principal);
    assert!(
        esperar(ui, |ui| nesta_conversa(ui, &p) == ["Bruno Lima"]),
        "nesta conversa: {:?}",
        nesta_conversa(ui, &p)
    );
    let pedidos = servidor.http.recebidas_em("GET", "/api/conversa/presentes");
    assert_eq!(pedidos.len(), 1);
    assert_eq!(pedidos[0].parametro("conversa").as_deref(), Some("44"));
    let linha = VirtualList::item(ui, p.lstMembros.id, 1).expect("a linha do Bruno");
    let aviso = Label {
        id: ui.find_in(linha, "lblNestaConversa").expect("o aviso"),
    };
    assert_eq!(aviso.text(ui), "nesta conversa");

    // O Bruno deixou o grupo, e a Carla abriu (os WS 63).
    ws.enviar(r#"{"tipo":63,"conversa_id":44,"usuario_id":8,"aberta":false}"#);
    ws.enviar(r#"{"tipo":63,"conversa_id":44,"usuario_id":10,"aberta":true}"#);
    assert!(
        esperar(ui, |ui| nesta_conversa(ui, &p) == ["Carla Ávila"]),
        "depois dos 63: {:?}",
        nesta_conversa(ui, &p)
    );

    // O 63 de outra conversa não muda o painel.
    ws.enviar(r#"{"tipo":63,"conversa_id":42,"usuario_id":8,"aberta":true}"#);
    deixar_andar(ui);
    assert_eq!(nesta_conversa(ui, &p), ["Carla Ávila"]);

    // Com o socket fora, a Carla saiu: a conexão nova pede de novo.
    *servidor.presentes.lock().expect("os presentes") = "[]".to_string();
    ws.cair();
    let _ws = conexao(&rt, &socket);
    assert!(
        esperar(ui, |ui| nesta_conversa(ui, &p).is_empty()),
        "depois da reconexão: {:?}",
        nesta_conversa(ui, &p)
    );
    let pedidos = servidor.http.recebidas_em("GET", "/api/conversa/presentes");
    assert!(
        pedidos.iter().all(|r| r.parametro("conversa").as_deref() == Some("44")),
        "só o grupo pedido"
    );
}

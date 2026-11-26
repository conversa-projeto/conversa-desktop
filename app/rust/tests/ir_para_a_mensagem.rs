//! Teste da 7.8 (`TODO.md`, FC-505, MSG-06; W `irParaMensagem`, `destacarMensagem` e o
//! `irParaReferencia` do `MessageList.vue`; K `ChatViewModel.irParaMensagem`): ir para a
//! mensagem, sem janela de verdade, com o banco em memória e o servidor e o socket falsos (nada
//! sai da máquina; o `conversa://` é chamado por dentro, sem o Windows):
//!
//! - clicar numa citação antiga leva à mensagem, no meio da lista e destacada; o destaque fica
//!   mais claro e some com o `tmrDestaque`;
//! - a citada que não está no contexto da conversa mostra o erro do web na faixa do chat;
//! - a encaminhada de outra conversa da lista abre aquela conversa, na mensagem; a de uma
//!   conversa fora da lista não vai (o cursor normal, e o clique não faz nada);
//! - o `?mensagem=` do `conversa://` vai à mensagem; com o id ≤ 0, a conversa abre e não salta.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, PointF, PointerEvent, RectF, Ui};
use aylis::prelude::CursorShape;
use conversa::generated::{FrmChatComponents, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::links;
use conversa_banco::Banco;
use conversa_dados::{CONTEXTO, ConfigDoNucleo, Nucleo, PAGINA_DO_SALTO, RECENTES};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::protocolo::{LeituraDoLink, LinkDoConversa, ler_link};
use conversa_testes::{ConversaFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-do-salto";
/// A direta com o Bruno e o grupo, da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
/// Uma conversa fora da lista da conta.
const DE_FORA: i64 = 999;
/// As mensagens da direta (as recentes são 521..=600) e do grupo.
const NA_DIRETA: i64 = 600;
const NO_GRUPO: i64 = 120;
/// A do Bruno que responde à 50 (antiga, fora das recentes).
const RESPONDE_A_ANTIGA: i64 = 599;
/// A minha que responde a uma que não existe mais na conversa.
const RESPONDE_A_QUE_SUMIU: i64 = 598;
const SUMIU: i64 = 5000;
/// A do Bruno que encaminha a 30 do grupo.
const ENCAMINHA_DO_GRUPO: i64 = 597;
/// A do Bruno que encaminha uma de uma conversa fora da lista.
const ENCAMINHA_DE_FORA: i64 = 595;
const ANTIGA: i64 = 50;
const DO_GRUPO: i64 = 30;

/// O estilo da linha destacada, o de quando some e o normal (os do `telas::chat::salto`, no tema).
const DESTACADA: &str = "mensagem_destacada";
const SUMINDO: &str = "mensagem_destacada_sumindo";
const NORMAL: &str = "mensagem_do_chat";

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

/// A `mensagem_referencia` que o servidor monta para a citação de `citada` (1, a resposta; 2, o
/// encaminhamento).
fn referencia(tipo: i64, citada: &Value) -> Value {
    json!({
        "tipo": tipo,
        "mensagem": {
            "id": citada["id"],
            "conversa_id": citada["conversa_id"],
            "remetente": citada["remetente"],
            "inserida": citada["inserida"],
            "conteudos": citada["conteudos"],
        }
    })
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta com as 600 da [`ConversaFalsa`]
/// (algumas citando) e o grupo com 120.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let direta = ConversaFalsa::new(DIRETA, NA_DIRETA);
        let grupo = ConversaFalsa::new(GRUPO, NO_GRUPO);
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar(move |r| {
            if r.metodo == "GET" && r.caminho() == "/api/mensagens" && r.parametro("conversa").as_deref() == Some("42")
            {
                let numero = |nome: &str| r.parametro(nome).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
                let ids = direta.ids(
                    numero("mensagemreferencia"),
                    usize::try_from(numero("mensagensprevias")).unwrap_or(0),
                    usize::try_from(numero("mensagensseguintes")).unwrap_or(0),
                );
                let lista: Vec<Value> = ids.into_iter().map(|n| com_citacao(&direta, &grupo, n)).collect();
                return Some(RespostaFalsa::json(200, &Value::from(lista).to_string()));
            }
            if let Some(resposta) = grupo.responder(r) {
                return Some(resposta);
            }
            match (r.metodo.as_str(), r.caminho()) {
                ("POST", "/api/conversa/digitando" | "/api/conversa/gravando") => Some(RespostaFalsa::json(200, "{}")),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http }
    }

    /// Os pedidos do `GET /mensagens` da conversa: (referência, prévias, seguintes).
    fn pedidos(&self, conversa_id: i64) -> Vec<(i64, i64, i64)> {
        let numero = |r: &conversa_testes::RequisicaoRecebida, nome: &str| {
            r.parametro(nome).and_then(|v| v.parse().ok()).unwrap_or(0)
        };
        self.http
            .recebidas_em("GET", "/api/mensagens")
            .iter()
            .filter(|r| r.parametro("conversa") == Some(conversa_id.to_string()))
            .map(|r| {
                (
                    numero(r, "mensagemreferencia"),
                    numero(r, "mensagensprevias"),
                    numero(r, "mensagensseguintes"),
                )
            })
            .collect()
    }
}

/// A mensagem `n` da direta, com a citação das que citam.
fn com_citacao(direta: &ConversaFalsa, grupo: &ConversaFalsa, n: i64) -> Value {
    let mut mensagem = direta.mensagem(n);
    let citacao = match n {
        RESPONDE_A_ANTIGA => Some(referencia(1, &direta.mensagem(ANTIGA))),
        RESPONDE_A_QUE_SUMIU => {
            let mut sumiu = direta.mensagem(1);
            sumiu["id"] = SUMIU.into();
            sumiu["conteudos"] =
                json!([{"id": 90_000, "ordem": 1, "tipo": 1, "conteudo": "Uma que não está mais aqui"}]);
            Some(referencia(1, &sumiu))
        }
        ENCAMINHA_DO_GRUPO => Some(referencia(2, &grupo.mensagem(DO_GRUPO))),
        ENCAMINHA_DE_FORA => {
            let mut de_fora = direta.mensagem(7);
            de_fora["conversa_id"] = DE_FORA.into();
            Some(referencia(2, &de_fora))
        }
        _ => None,
    };
    if let Some(citacao) = citacao {
        mensagem["mensagem_referencia"] = citacao;
    }
    mensagem
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7), com a
/// lista das conversas já carregada.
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
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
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

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    servidor: Servidor,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    Cenario {
        _rt: rt,
        servidor,
        _socket: socket,
        _pasta: pasta,
        nucleo,
    }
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

fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn principal(ui: &Ui) -> ComponentId {
    ui.find_path("frmPrincipal").expect("form principal")
}

/// A janela principal e o chat da direta abertos, com as recentes à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let janela = principal(ui);
    ui.show(janela).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == i64::from(RECENTES)),
        "as recentes no chat"
    );
    sossegar(ui);
    c
}

/// O texto da bolha da linha `indice` (a minha ou a do outro), sem as barras do escape.
fn texto_da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<String> {
    let lista = c.lstMensagens.id;
    [c.mdTextoOutro.id, c.mdTextoPropria.id].into_iter().find_map(|modelo| {
        let md = VirtualList::part(ui, lista, indice, modelo)?;
        let visivel = ui.control(md).is_some_and(|cb| cb.visible())
            && ui
                .parent(md)
                .and_then(|bolha| ui.control(bolha))
                .is_some_and(|cb| cb.visible());
        visivel.then(|| Markdown { id: md }.text(ui).replace('\\', ""))
    })
}

/// O índice da linha à vista da mensagem `n` da [`ConversaFalsa`].
fn linha_da(ui: &Ui, c: &FrmChatComponents, n: i64) -> Option<usize> {
    let texto = ConversaFalsa::texto(n);
    VirtualList::visible(ui, c.lstMensagens.id)
        .into_iter()
        .find(|&i| texto_da_linha(ui, c, i).as_deref() == Some(texto.as_str()))
}

/// O estilo (o fundo) da linha `indice` (o `pnlMensagem` dela).
fn fundo(ui: &Ui, c: &FrmChatComponents, indice: usize) -> String {
    VirtualList::part(ui, c.lstMensagens.id, indice, c.pnlMensagem.id)
        .map(|linha| aylis::prelude::PropEnum::name(Panel { id: linha }.style(ui)).to_owned())
        .unwrap_or_default()
}

/// As linhas à vista com o fundo de destaque (o forte ou o que some).
fn destacadas(ui: &Ui, c: &FrmChatComponents) -> Vec<usize> {
    VirtualList::visible(ui, c.lstMensagens.id)
        .into_iter()
        .filter(|&i| fundo(ui, c, i) != NORMAL)
        .collect()
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

/// A citação (o painel do primeiro nível, do lado da bolha) na linha da mensagem `n`.
fn citacao_da(ui: &Ui, c: &FrmChatComponents, n: i64) -> ComponentId {
    let indice = linha_da(ui, c, n).unwrap_or_else(|| panic!("a {n} à vista"));
    let lista = c.lstMensagens.id;
    [c.pnlCitacaoOutro.id, c.pnlCitacaoPropria.id]
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, lista, indice, modelo))
        .find(|&p| ui.control(p).is_some_and(|cb| cb.visible()))
        .unwrap_or_else(|| panic!("a citação da {n}"))
}

/// O clique do mouse no meio do componente `id` (pela janela, como a pessoa).
fn clicar(ui: &mut Ui, id: ComponentId) {
    let r = lugar(ui, id);
    let evento = PointerEvent {
        position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
        click_count: 1,
        ..Default::default()
    };
    let janela = principal(ui);
    ui.pointer_down(janela, evento);
    ui.pointer_up(janela, evento);
    ui.process_posted();
}

/// A linha da mensagem `n` à vista, destacada e perto do meio da lista.
fn no_meio_e_destacada(ui: &Ui, c: &FrmChatComponents, n: i64) -> bool {
    let Some(indice) = linha_da(ui, c, n) else {
        return false;
    };
    let Some(linha) = VirtualList::part(ui, c.lstMensagens.id, indice, c.pnlMensagem.id) else {
        return false;
    };
    let (r, l) = (lugar(ui, linha), lugar(ui, c.lstMensagens.id));
    let meio = (r.y + r.height / 2.0 - (l.y + l.height / 2.0)).abs();
    fundo(ui, c, indice) == DESTACADA && meio < 40.0
}

#[test]
fn clicar_numa_citacao_antiga_leva_a_mensagem_destacada_e_o_destaque_some() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);
    assert!(destacadas(ui, &c).is_empty(), "nada destacado ao abrir");
    let citacao = citacao_da(ui, &c, RESPONDE_A_ANTIGA);
    assert_eq!(
        Panel { id: citacao }.cursor(ui),
        CursorShape::Pointer,
        "a citação que vai tem a mão"
    );

    clicar(ui, citacao);
    assert!(
        esperar(ui, |ui| no_meio_e_destacada(ui, &c, ANTIGA)),
        "a 50 no meio, destacada: {:?}, {:?}",
        linha_da(ui, &c, ANTIGA),
        destacadas(ui, &c)
    );
    // O contexto (30/30) não alcança as recentes e não fica: as páginas de 99 descem da 521 até
    // ela, sem buraco.
    let pedidos = cenario.servidor.pedidos(DIRETA);
    let lado = i64::from(CONTEXTO);
    let pagina = i64::from(PAGINA_DO_SALTO);
    assert_eq!(
        pedidos.get(1..6).map(<[_]>::to_vec),
        Some(vec![
            (ANTIGA, lado, lado),
            (521, pagina, 0),
            (423, pagina, 0),
            (325, pagina, 0),
            (227, pagina, 0),
        ]),
        "{pedidos:?}"
    );
    assert_eq!(pedidos.get(6), Some(&(129, pagina, 0)), "{pedidos:?}");
    assert_eq!(destacadas(ui, &c).len(), 1, "só ela");
    // A lista refaz as linhas à vista no meio do destaque (uma mensagem nova, a virada do dia):
    // a destacada continua destacada.
    VirtualList::refresh(ui, c.lstMensagens.id);
    sossegar(ui);
    assert!(no_meio_e_destacada(ui, &c, ANTIGA), "refeita, continua destacada");

    // O destaque fica mais claro e some.
    ui.advance(1.6);
    ui.process_posted();
    let indice = linha_da(ui, &c, ANTIGA).expect("a 50 à vista");
    assert_eq!(fundo(ui, &c, indice), SUMINDO);
    ui.advance(0.4);
    ui.process_posted();
    assert!(destacadas(ui, &c).is_empty(), "o destaque sumiu");
}

#[test]
fn a_citada_que_nao_esta_no_contexto_mostra_o_erro() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);
    assert!(!c.bnrAvisoChat.visible(ui));
    let citacao = citacao_da(ui, &c, RESPONDE_A_QUE_SUMIU);
    clicar(ui, citacao);
    assert!(esperar(ui, |ui| c.bnrAvisoChat.visible(ui)), "a faixa do chat avisa");
    assert_eq!(
        c.bnrAvisoChat.title(ui),
        "Não foi possível localizar esta mensagem no contexto da conversa."
    );
    let pedidos = cenario.servidor.pedidos(DIRETA);
    assert_eq!(
        pedidos.get(1..),
        Some(&[(SUMIU, 30, 30), (SUMIU, 120, 120)][..]),
        "o contexto e o largo, e nada mais"
    );
    assert!(destacadas(ui, &c).is_empty());
    assert_eq!(c.lstMensagens.item_count(ui), i64::from(RECENTES), "a lista fica");
}

#[test]
fn a_encaminhada_de_outra_conversa_abre_a_dela_e_a_de_fora_da_lista_nao_vai() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);

    // A de uma conversa fora da lista: o cursor normal, e o clique não faz nada.
    let de_fora = citacao_da(ui, &c, ENCAMINHA_DE_FORA);
    assert_eq!(Panel { id: de_fora }.cursor(ui), CursorShape::Default);
    let antes = cenario.servidor.pedidos(DIRETA).len();
    clicar(ui, de_fora);
    sossegar(ui);
    assert_eq!(cenario.servidor.pedidos(DIRETA).len(), antes, "nada pedido");
    assert_eq!(chat::aberto(ui).map(|(_, id)| id), Some(DIRETA), "a direta fica");
    assert!(!c.bnrAvisoChat.visible(ui));

    // A do grupo: o grupo abre, na 30, destacada.
    let do_grupo = citacao_da(ui, &c, ENCAMINHA_DO_GRUPO);
    assert_eq!(Panel { id: do_grupo }.cursor(ui), CursorShape::Pointer);
    clicar(ui, do_grupo);
    assert!(
        esperar(ui, |ui| chat::aberto(ui).is_some_and(|(_, id)| id == GRUPO)),
        "o grupo abre"
    );
    let g = chat::aberto(ui).map(|(g, _)| g).expect("o chat do grupo");
    assert!(
        esperar(ui, |ui| no_meio_e_destacada(ui, &g, DO_GRUPO)),
        "a 30 do grupo no meio, destacada: {:?}",
        destacadas(ui, &g)
    );
    assert_eq!(
        cenario.servidor.pedidos(GRUPO).get(1),
        Some(&(DO_GRUPO, 30, 30)),
        "o contexto alcança as recentes (41..=120) e fica"
    );
}

#[test]
fn o_link_com_a_mensagem_salta_e_o_id_local_nao() {
    // O link de fora com o id ≤ 0 nem chega: o `ler_link` o recusa.
    for link in [
        "conversa://conversa/42?mensagem=0",
        "conversa://conversa/42?mensagem=-5",
    ] {
        assert_eq!(ler_link(link), LeituraDoLink::Recusado, "{link}");
    }
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);
    // E, mesmo que chegue, a conversa abre e não salta.
    for mensagem_id in [0, -5] {
        links::pedir(
            ui,
            LinkDoConversa {
                conversa_id: DIRETA,
                mensagem_id: Some(mensagem_id),
            },
        );
        sossegar(ui);
        assert_eq!(chat::aberto(ui).map(|(_, id)| id), Some(DIRETA));
        assert!(destacadas(ui, &c).is_empty(), "{mensagem_id} não salta");
        assert!(
            cenario
                .servidor
                .pedidos(DIRETA)
                .iter()
                .all(|&(referencia, _, seguintes)| referencia == 0 && seguintes == 0),
            "{mensagem_id}: nenhum contexto pedido: {:?}",
            cenario.servidor.pedidos(DIRETA)
        );
    }
    // O bom: a 100, no meio e destacada (as páginas descem das recentes até ela).
    links::pedir(
        ui,
        LinkDoConversa {
            conversa_id: DIRETA,
            mensagem_id: Some(100),
        },
    );
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat");
    assert!(
        esperar(ui, |ui| no_meio_e_destacada(ui, &c, 100)),
        "a 100 no meio, destacada: {:?}",
        destacadas(ui, &c)
    );
    // O destaque some e o mesmo link de novo, com a 100 já na lista e à vista, destaca outra vez
    // (sem pedir contexto ao servidor).
    ui.advance(1.6);
    ui.advance(0.4);
    sossegar(ui);
    assert!(
        destacadas(ui, &c).is_empty(),
        "o destaque sumiu: {:?}",
        destacadas(ui, &c)
    );
    let pedidos = cenario.servidor.pedidos(DIRETA).len();
    links::pedir(
        ui,
        LinkDoConversa {
            conversa_id: DIRETA,
            mensagem_id: Some(100),
        },
    );
    assert!(
        esperar(ui, |ui| no_meio_e_destacada(ui, &c, 100)),
        "a 100 de novo: {:?}",
        destacadas(ui, &c)
    );
    assert_eq!(cenario.servidor.pedidos(DIRETA).len(), pedidos, "já estava na lista");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do salto, desenhadas pelo renderizador da janela, fora da tela, com os servidores
/// falsos (para a comparação visual, 👤): a mensagem destacada depois do clique na citação e o
/// erro da que não está no contexto. Não roda com os outros testes:
/// `cargo test -p conversa --test ir_para_a_mensagem fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_salto() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let c = abrir_o_chat(&mut h.ui, &cenario.nucleo);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    foto(&mut h, "salto-antes.png");
    let citacao = citacao_da(&h.ui, &c, RESPONDE_A_ANTIGA);
    clicar(&mut h.ui, citacao);
    assert!(esperar(&mut h.ui, |ui| no_meio_e_destacada(ui, &c, ANTIGA)));
    foto(&mut h, "salto-destacada.png");
    h.ui.advance(2.0);
    // De volta ao fim, a citada que sumiu.
    VirtualList::scroll_to(&mut h.ui, c.lstMensagens.id, usize::MAX);
    assert!(esperar(&mut h.ui, |ui| linha_da(ui, &c, RESPONDE_A_QUE_SUMIU).is_some()));
    let citacao = citacao_da(&h.ui, &c, RESPONDE_A_QUE_SUMIU);
    clicar(&mut h.ui, citacao);
    assert!(esperar(&mut h.ui, |ui| c.bnrAvisoChat.visible(ui)));
    foto(&mut h, "salto-erro.png");
}

//! Teste da 7.3 (`TODO.md`, FC-501, ENV-17; W `MessageBubble.vue`; K `ChipsDeReacao`): as reações
//! embaixo das bolhas, sem janela de verdade, com o banco em memória e o servidor e o socket falsos
//! (nada sai da máquina). O mouse é o do Aylis (`pointer_move`, `pointer_down`, `pointer_up`).
//!
//! - os chips com o emoji e a quantidade, destacados quando eu reagi; até 5 e o "+N" do resto; na
//!   minha, à direita; a oculta fica sem;
//! - o clique no chip põe ou tira a minha na hora, e o `PUT /mensagem/reacao` leva o emoji;
//! - o 6º emoji meu avisa com o texto do web, sem ir ao servidor; tirar sempre pode; a recusa do
//!   servidor volta as reações de antes e avisa com o texto dele;
//! - com o mouse no chip, a dica de quem reagiu: a foto (baixada pelo identificador do
//!   `avatar_url`), o nome e a hora, acima do chip;
//! - o "+N" abre a lista com o resto, e o clique nela reage; o "+N" de novo fecha;
//! - o WS 7 de outro aparelho troca os chips.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui};
use aylis::prelude::PropEnum;
use conversa::componentes::avatar::AvatarConversa;
use conversa::componentes::dialogos;
use conversa::generated::ButtonStyle;
use conversa::generated::{Button, FrmChatComponents, FrmConfirmacao, Label};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::reacoes;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo, resumir};
use conversa_modelo::reacoes::hora_da_reacao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use time::OffsetDateTime;
use time::macros::datetime;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-das-reacoes";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

/// As linhas do chat, na ordem: a do Bruno com 7 emojis (o 👍 dos dois, mais 4 do Bruno e 2
/// meus), a minha com o meu 😂, a do Bruno com os meus 5 e a minha oculta com o 👍 do Bruno.
const SETE: usize = 0;
const MINHA: usize = 1;
const CINCO_MEUS: usize = 2;
const OCULTA: usize = 3;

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

/// Quem reagiu, no formato do servidor.
fn quem(usuario_id: i64, hora: &str) -> serde_json::Value {
    let nome = if usuario_id == EU { "Ana Souza" } else { "Bruno Lima" };
    serde_json::json!({"usuario_id": usuario_id, "nome": nome, "reagido_em": hora, "avatar_url": null})
}

/// Uma reação, com `usuarios`; o `reagiu` é se a Ana está entre eles.
fn reacao(emoji: &str, usuarios: Vec<serde_json::Value>) -> serde_json::Value {
    let reagiu = usuarios.iter().any(|u| u["usuario_id"].as_i64() == Some(EU));
    serde_json::json!({"emoji": emoji, "quantidade": usuarios.len(), "reagiu": reagiu, "usuarios": usuarios})
}

/// Uma mensagem vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, conteudo: &str, reacoes: Vec<serde_json::Value>) -> serde_json::Value {
    let remetente = if remetente_id == EU { "Ana Souza" } else { "Bruno Lima" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": remetente,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T13:{:02}:00.000Z", id % 60),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": conteudo}],
        "reacoes": reacoes,
    })
}

const AS_13: &str = "2026-11-15T13:00:00.000Z";
const AS_14: &str = "2026-11-15T14:05:00.000Z";

fn mensagens() -> serde_json::Value {
    let sete = mensagem(
        300,
        BRUNO,
        "Oi, Ana! Você vem amanhã para a reunião das nove?",
        vec![
            reacao("👍", vec![quem(BRUNO, AS_13), quem(EU, AS_14)]),
            reacao("❤️", vec![quem(BRUNO, AS_13)]),
            reacao("😂", vec![quem(BRUNO, AS_13)]),
            reacao("😮", vec![quem(BRUNO, AS_13)]),
            reacao("😢", vec![quem(BRUNO, AS_13)]),
            reacao("👏", vec![quem(EU, AS_14)]),
            reacao("🔥", vec![quem(EU, AS_14)]),
        ],
    );
    let minha = mensagem(
        301,
        EU,
        "Vou sim. Levo os números do trimestre.",
        vec![reacao("😂", vec![quem(EU, AS_14)])],
    );
    let cinco = mensagem(
        302,
        BRUNO,
        "Fechado. Te mando a pauta hoje à noite.",
        ["👍", "❤️", "😂", "😮", "😢"]
            .into_iter()
            .map(|e| reacao(e, vec![quem(EU, AS_14)]))
            .collect(),
    );
    let mut oculta = mensagem(
        303,
        EU,
        "Mensagem que eu ocultei",
        vec![reacao("👍", vec![quem(BRUNO, AS_13)])],
    );
    oculta["excluida_em"] = "2026-11-15T13:04:00.000Z".into();
    serde_json::json!([sete, minha, cinco, oculta])
}

/// Põe ou tira a reação `emoji` de `usuario` na mensagem `id` da lista (o que o servidor faz).
fn alternar_no_servidor(lista: &mut serde_json::Value, id: i64, emoji: &str, usuario: i64) -> &'static str {
    let Some(m) = lista
        .as_array_mut()
        .and_then(|l| l.iter_mut().find(|m| m["id"].as_i64() == Some(id)))
    else {
        return "remove";
    };
    let mut reacoes: Vec<serde_json::Value> = m["reacoes"].as_array().cloned().unwrap_or_default();
    let acao = match reacoes.iter().position(|r| r["emoji"] == emoji) {
        Some(i) => {
            let mut usuarios: Vec<serde_json::Value> = reacoes[i]["usuarios"].as_array().cloned().unwrap_or_default();
            let antes = usuarios.len();
            usuarios.retain(|u| u["usuario_id"].as_i64() != Some(usuario));
            let acao = if usuarios.len() < antes {
                "remove"
            } else {
                usuarios.push(quem(usuario, AS_14));
                "add"
            };
            if usuarios.is_empty() {
                reacoes.remove(i);
            } else {
                reacoes[i] = reacao(emoji, usuarios);
            }
            acao
        }
        None => {
            reacoes.push(reacao(emoji, vec![quem(usuario, AS_14)]));
            "add"
        }
    };
    m["reacoes"] = serde_json::Value::Array(reacoes);
    acao
}

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens da direta, que o `PUT
/// /mensagem/reacao` muda (ou recusa, com o 403 da permissão), e os downloads das fotos.
struct Servidor {
    http: ServidorHttpFalso,
    lista: Arc<Mutex<serde_json::Value>>,
    recusar: Arc<AtomicBool>,
    downloads: DownloadsFalsos,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = Arc::new(Mutex::new(mensagens()));
        let recusar = Arc::new(AtomicBool::new(false));
        let downloads = DownloadsFalsos::novo(&http);
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let lista = Arc::clone(&lista);
            let recusar = Arc::clone(&recusar);
            let downloads = downloads.clone();
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    Some(RespostaFalsa::json(200, &lista.lock().expect("a lista").to_string()))
                }
                ("PUT", "/api/mensagem/reacao") if recusar.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(403, r#"{"error":"Acesso negado!"}"#))
                }
                ("PUT", "/api/mensagem/reacao") => {
                    let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                    let (id, emoji) = (corpo["mensagem_id"].as_i64()?, corpo["emoji"].as_str()?.to_owned());
                    let acao = alternar_no_servidor(&mut lista.lock().expect("a lista"), id, &emoji, EU);
                    Some(RespostaFalsa::json(
                        200,
                        &serde_json::json!({"mensagem_id": id, "emoji": emoji, "acao": acao}).to_string(),
                    ))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                ("POST", "/api/conversa/gravando") => Some(RespostaFalsa::json(200, "{}")),
                _ => downloads.responder(r).or_else(|| sincronizacao_vazia(r)),
            }
        });
        Self {
            http,
            lista,
            recusar,
            downloads,
        }
    }

    /// Os `PUT /mensagem/reacao` recebidos: (a mensagem, o emoji).
    fn reacoes_recebidas(&self) -> Vec<(i64, String)> {
        self.http
            .recebidas_em("PUT", "/api/mensagem/reacao")
            .iter()
            .filter_map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto()?).ok()?;
                Some((corpo["mensagem_id"].as_i64()?, corpo["emoji"].as_str()?.to_owned()))
            })
            .collect()
    }

    /// A foto do Bruno (o ícone do app) no armazenamento falso, e o `avatar_url` assinado dele em
    /// cada reação, como o servidor monta (o nome do objeto termina no identificador).
    fn por_a_foto_do_bruno(&self, pasta: &Path) -> String {
        let icone = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/icone.png");
        let caminho = pasta.join("foto do Bruno.png");
        std::fs::copy(icone, &caminho).expect("a imagem do teste");
        let (identificador, _) = resumir(&caminho).expect("o resumo da imagem");
        self.downloads
            .guardar(&identificador, std::fs::read(&caminho).expect("a imagem"));
        let url = format!(
            "{}/conversa/2026-11-15/{identificador}?X-Amz-Signature=leitura",
            self.http.url("/storage/conversa")
        );
        let mut lista = self.lista.lock().expect("a lista");
        for m in lista.as_array_mut().into_iter().flatten() {
            for r in m["reacoes"].as_array_mut().into_iter().flatten() {
                for u in r["usuarios"].as_array_mut().into_iter().flatten() {
                    if u["usuario_id"].as_i64() == Some(BRUNO) {
                        u["avatar_url"] = url.clone().into();
                    }
                }
            }
        }
        identificador
    }
}

/// O núcleo com o banco em memória, o cache dos anexos, o servidor e o socket falsos e a sessão da
/// Ana (7).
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
            cache_de_anexos: Some(Arc::new(
                CacheDeAnexos::abrir(pasta.join("cache"), COTA_PADRAO).expect("o cache"),
            )),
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    rt: tokio::runtime::Runtime,
    servidor: Servidor,
    socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    Cenario {
        rt,
        servidor,
        socket,
        pasta,
        nucleo,
    }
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

/// As voltas da tela por [`QUIETO`]: o que tinha de acontecer, aconteceu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da direta abertos, com as quatro mensagens à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 4
            && (0..4).all(|i| VirtualList::visible(ui, lista).contains(&i))),
        "as quatro mensagens à mostra"
    );
    sossegar(ui);
    (principal, c)
}

/// A cópia de `modelo` na linha `indice`.
fn na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo).unwrap_or_else(|| panic!("a peça na linha {indice}"))
}

fn visivel(ui: &Ui, id: ComponentId) -> bool {
    ui.control(id).is_some_and(|cb| cb.visible())
}

/// A bolha à mostra na linha `indice`.
fn bolha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    [
        c.pnlBolhaOutro.id,
        c.pnlBolhaPropria.id,
        c.pnlOcultaOutro.id,
        c.pnlOcultaPropria.id,
    ]
    .into_iter()
    .map(|modelo| na_linha(ui, c, indice, modelo))
    .find(|&id| visivel(ui, id))
    .unwrap_or_else(|| panic!("a linha {indice} tem bolha"))
}

/// Os chips de um lado da linha `indice`: os cinco e o "+N" (as cópias).
fn chips(ui: &Ui, c: &FrmChatComponents, indice: usize, propria: bool) -> ([Button; 5], Button) {
    let modelos = if propria {
        [
            c.btnReacaoPropria0.id,
            c.btnReacaoPropria1.id,
            c.btnReacaoPropria2.id,
            c.btnReacaoPropria3.id,
            c.btnReacaoPropria4.id,
        ]
    } else {
        [
            c.btnReacaoOutro0.id,
            c.btnReacaoOutro1.id,
            c.btnReacaoOutro2.id,
            c.btnReacaoOutro3.id,
            c.btnReacaoOutro4.id,
        ]
    };
    let mais = if propria {
        c.btnMaisReacoesPropria.id
    } else {
        c.btnMaisReacoesOutro.id
    };
    (
        modelos.map(|m| Button {
            id: na_linha(ui, c, indice, m),
        }),
        Button {
            id: na_linha(ui, c, indice, mais),
        },
    )
}

/// O que os chips à mostra da linha `indice` dizem, com `*` nos destacados (os em que eu reagi),
/// e o "+N", se houver.
fn o_que_mostra(ui: &Ui, c: &FrmChatComponents, indice: usize, propria: bool) -> Vec<String> {
    let (cinco, mais) = chips(ui, c, indice, propria);
    cinco
        .into_iter()
        .chain([mais])
        .filter(|b| visivel(ui, b.id))
        .map(|b| {
            let marca = if b.style(ui) == ButtonStyle::ReacaoReagiu {
                "*"
            } else {
                ""
            };
            format!("{}{marca}", b.text(ui))
        })
        .collect()
}

/// A linha de chips de cada lado da linha `indice` à mostra: (a da outra pessoa, a minha).
fn linhas_de_chips(ui: &Ui, c: &FrmChatComponents, indice: usize) -> (bool, bool) {
    (
        visivel(ui, na_linha(ui, c, indice, c.lytReacoesOutro.id)),
        visivel(ui, na_linha(ui, c, indice, c.lytReacoesPropria.id)),
    )
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = lugar(ui, id);
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF, botao: PointerButton, modifiers: Modifiers) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        click_count: 1,
        modifiers,
        ..PointerEvent::default()
    }
}

/// O mouse passa para `posicao`, sem botão apertado; a dica vai junto, depois do evento.
fn passar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    ui.pointer_move(form, mouse(posicao, PointerButton::Primary, Modifiers::default()));
    ui.process_posted();
    ui.update_layout();
}

fn clicar_com(ui: &mut Ui, form: ComponentId, posicao: PointF, botao: PointerButton, modifiers: Modifiers) {
    passar(ui, form, posicao);
    ui.pointer_down(form, mouse(posicao, botao, modifiers));
    ui.pointer_up(form, mouse(posicao, botao, modifiers));
    ui.process_posted();
    ui.update_layout();
}

fn clicar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    clicar_com(ui, form, posicao, PointerButton::Primary, Modifiers::default());
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// O diálogo aberto: (o título, a mensagem).
fn dialogo(ui: &mut Ui) -> (String, String) {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo abre");
    let form = dialogos::aberto(ui).expect("o diálogo");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo");
    (d.lblTitulo.text(ui), d.lblMensagem.text(ui))
}

/// O "OK" do diálogo aberto.
fn fechar_o_dialogo(ui: &mut Ui) {
    let form = dialogos::aberto(ui).expect("o diálogo");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo");
    assert!(!d.btnCancelar.visible(ui), "só o OK");
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o OK fecha o aviso");
}

/// As linhas da dica de quem reagiu: o nome e a hora de cada uma.
fn linhas_da_dica(ui: &Ui, c: &FrmChatComponents) -> Vec<(String, String)> {
    let lista = c.lstQuemReagiu.id;
    (0..usize::try_from(c.lstQuemReagiu.item_count(ui)).unwrap_or(0))
        .filter_map(|i| {
            let nome = VirtualList::part(ui, lista, i, c.lblNomeQuemReagiu.id)?;
            let hora = VirtualList::part(ui, lista, i, c.lblHoraQuemReagiu.id)?;
            Some((Label { id: nome }.text(ui), Label { id: hora }.text(ui)))
        })
        .collect()
}

/// O avatar da linha `indice` da dica tem a foto.
fn foto_na_dica(ui: &Ui, c: &FrmChatComponents, indice: usize) -> bool {
    VirtualList::part(ui, c.lstQuemReagiu.id, indice, c.lytAvatarQuemReagiu.id)
        .and_then(|lugar| ui.children(lugar).first().copied())
        .and_then(|id| ui.get::<AvatarConversa>(id))
        .is_some_and(AvatarConversa::tem_foto)
}

/// A hora de `em` como a dica mostra (o fuso da máquina e o dia de hoje).
fn hora(em: OffsetDateTime) -> String {
    let agora = OffsetDateTime::now_utc();
    let hoje = agora.to_offset(conversa_registro::fuso_local(agora)).date();
    hora_da_reacao(em, conversa_registro::fuso_local(em), hoje)
}

#[test]
fn os_chips_mostram_a_contagem_o_destaque_e_o_mais_e_a_oculta_fica_sem() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario.nucleo);

    // Na do Bruno: os 5 primeiros, o 👍 destacado (eu reagi), e o "+2" com os meus dois do resto
    // (destacado também: W `reacoesExtras.some((r) => r.reagiu)`).
    assert_eq!(linhas_de_chips(ui, &c, SETE), (true, false));
    assert_eq!(
        o_que_mostra(ui, &c, SETE, false),
        ["👍 2*", "❤️ 1", "😂 1", "😮 1", "😢 1", "+2*"]
    );
    let (_, mais) = chips(ui, &c, SETE, false);
    assert_eq!(mais.hint(ui), "Mais 2 reações");
    // Embaixo da bolha, pela esquerda.
    let b = lugar(ui, bolha(ui, &c, SETE));
    let primeiro = lugar(ui, chips(ui, &c, SETE, false).0[0].id);
    assert!(primeiro.y >= b.bottom() - 0.5, "embaixo da bolha: {primeiro:?} {b:?}");
    assert!(primeiro.x < b.x + 12.0, "pela esquerda: {primeiro:?} {b:?}");
    assert!(primeiro.width > 24.0, "o chip tem a largura do texto: {primeiro:?}");

    // Na minha, à direita, embaixo da bolha.
    assert_eq!(linhas_de_chips(ui, &c, MINHA), (false, true));
    assert_eq!(o_que_mostra(ui, &c, MINHA, true), ["😂 1*"]);
    let b = lugar(ui, bolha(ui, &c, MINHA));
    let chip = lugar(ui, chips(ui, &c, MINHA, true).0[0].id);
    assert!(chip.y >= b.bottom() - 0.5, "embaixo da bolha: {chip:?} {b:?}");
    assert!(
        chip.right() <= b.right() + 0.5 && chip.right() > b.right() - 40.0,
        "à direita, junto da bolha: {chip:?} {b:?}"
    );

    // Os meus 5, sem "+N".
    assert_eq!(
        o_que_mostra(ui, &c, CINCO_MEUS, false),
        ["👍 1*", "❤️ 1*", "😂 1*", "😮 1*", "😢 1*"]
    );

    // A oculta não mostra os chips (W `!ehExcluida`; K `if (!mensagem.oculta)`).
    assert_eq!(linhas_de_chips(ui, &c, OCULTA), (false, false));
}

#[test]
fn o_clique_no_chip_poe_e_tira_a_minha_na_hora_e_o_servidor_recebe_o_emoji() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    // O ❤️ do Bruno: o clique soma o meu e destaca.
    let coracao = chips(ui, &c, SETE, false).0[1];
    clicar(ui, principal, meio(ui, coracao.id));
    assert!(
        esperar(ui, |ui| o_que_mostra(ui, &c, SETE, false)[1] == "❤️ 2*"),
        "o meu ❤️: {:?}",
        o_que_mostra(ui, &c, SETE, false)
    );
    assert!(
        esperar(ui, |_| cenario.servidor.reacoes_recebidas() == [(300, "❤️".to_owned())]),
        "o PUT com o emoji: {:?}",
        cenario.servidor.reacoes_recebidas()
    );

    // O 👍 em que eu reagi: o clique tira o meu.
    let joia = chips(ui, &c, SETE, false).0[0];
    clicar(ui, principal, meio(ui, joia.id));
    assert!(
        esperar(ui, |ui| o_que_mostra(ui, &c, SETE, false)[0] == "👍 1"),
        "sem o meu 👍: {:?}",
        o_que_mostra(ui, &c, SETE, false)
    );
    assert!(esperar(ui, |_| cenario.servidor.reacoes_recebidas().len() == 2));

    // O meu 😂 na minha, o único: some com o chip, e a linha dos chips sai.
    let risada = chips(ui, &c, MINHA, true).0[0];
    clicar(ui, principal, meio(ui, risada.id));
    assert!(
        esperar(ui, |ui| linhas_de_chips(ui, &c, MINHA) == (false, false)),
        "sem reação, sem chips"
    );
    sossegar(ui);
    // A releitura do servidor fica igual ao que a tela já mostrava.
    assert_eq!(
        o_que_mostra(ui, &c, SETE, false),
        ["👍 1", "❤️ 2*", "😂 1", "😮 1", "😢 1", "+2*"]
    );
    assert_eq!(linhas_de_chips(ui, &c, MINHA), (false, false));
}

#[test]
fn o_sexto_emoji_avisa_sem_ir_ao_servidor_e_a_recusa_volta_as_reacoes() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    // Com os meus 5, o 👏 do menu avisa com o texto do web, e nada vai ao servidor.
    clicar_com(
        ui,
        principal,
        meio(ui, bolha(ui, &c, CINCO_MEUS)),
        PointerButton::Secondary,
        Modifiers::default(),
    );
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu abre"
    );
    assert!(ui.click(c.btnEmojiMenu5.id), "o clique no 👏");
    assert_eq!(
        dialogo(ui),
        (
            "Não foi possível reagir".to_owned(),
            "Você já reagiu com 5 emojis nesta mensagem.".to_owned()
        )
    );
    sossegar(ui);
    assert!(cenario.servidor.reacoes_recebidas().is_empty(), "nada foi ao servidor");
    fechar_o_dialogo(ui);

    // Tirar sempre pode: o clique no meu 😢 tira.
    let triste = chips(ui, &c, CINCO_MEUS, false).0[4];
    clicar(ui, principal, meio(ui, triste.id));
    assert!(
        esperar(ui, |ui| o_que_mostra(ui, &c, CINCO_MEUS, false).len() == 4),
        "sem o meu 😢: {:?}",
        o_que_mostra(ui, &c, CINCO_MEUS, false)
    );
    assert!(esperar(ui, |_| cenario.servidor.reacoes_recebidas() == [(302, "😢".to_owned())]));

    // A recusa do servidor (a permissão): as reações voltam e o aviso traz o texto dele.
    cenario.servidor.recusar.store(true, Ordering::SeqCst);
    let surpresa = chips(ui, &c, SETE, false).0[3];
    clicar(ui, principal, meio(ui, surpresa.id));
    assert_eq!(
        dialogo(ui),
        ("Não foi possível reagir".to_owned(), "Acesso negado!".to_owned())
    );
    assert!(
        esperar(ui, |ui| o_que_mostra(ui, &c, SETE, false)[3] == "😮 1"),
        "as reações de antes: {:?}",
        o_que_mostra(ui, &c, SETE, false)
    );
}

#[test]
fn a_dica_de_quem_reagiu_aparece_com_o_mouse_no_chip_com_a_foto_o_nome_e_a_hora() {
    let cenario = cenario();
    let identificador = cenario.servidor.por_a_foto_do_bruno(cenario.pasta.path());
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);
    assert_eq!(reacoes::dica_aberta(ui, &c), None);

    // O 👍 da do Bruno: o Bruno e eu, com a hora de cada um, acima do chip.
    let joia = chips(ui, &c, SETE, false).0[0];
    passar(ui, principal, meio(ui, joia.id));
    assert!(
        esperar(ui, |ui| reacoes::dica_aberta(ui, &c) == Some((300, "👍".to_owned()))),
        "a dica do 👍"
    );
    assert!(esperar(ui, |ui| linhas_da_dica(ui, &c).len() == 2));
    assert_eq!(
        linhas_da_dica(ui, &c),
        [
            ("Bruno Lima".to_owned(), hora(datetime!(2026-11-15 13:00 UTC))),
            ("Ana Souza".to_owned(), hora(datetime!(2026-11-15 14:05 UTC))),
        ]
    );
    let painel = lugar(ui, c.pnlQuemReagiu.id);
    let chip = lugar(ui, joia.id);
    assert!(painel.bottom() <= chip.y + 0.5, "acima do chip: {painel:?} {chip:?}");
    assert!(
        (painel.x + painel.width / 2.0 - (chip.x + chip.width / 2.0)).abs() < 0.5
            || painel.x <= lugar(ui, c.lstMensagens.id).x + 4.5,
        "centrada no chip (ou presa na borda): {painel:?} {chip:?}"
    );
    // A foto do Bruno chega pelos downloads; a minha, sem `avatar_url`, fica com a inicial.
    assert!(esperar(ui, |ui| foto_na_dica(ui, &c, 0)), "a foto do Bruno");
    assert!(!foto_na_dica(ui, &c, 1), "a inicial da Ana");
    assert_eq!(cenario.servidor.downloads.entregues(&identificador), 1);

    // Outro chip: a dica vai para ele; fora dos chips, sai.
    let coracao = chips(ui, &c, SETE, false).0[1];
    passar(ui, principal, meio(ui, coracao.id));
    assert!(esperar(ui, |ui| reacoes::dica_aberta(ui, &c) == Some((300, "❤️".to_owned()))));
    assert!(esperar(ui, |ui| linhas_da_dica(ui, &c).len() == 1));
    passar(ui, principal, meio(ui, bolha(ui, &c, SETE)));
    assert!(
        esperar(ui, |ui| reacoes::dica_aberta(ui, &c).is_none()),
        "fora do chip, sai"
    );
    assert!(!c.pnlQuemReagiu.visible(ui));
    // A foto não baixa de novo.
    passar(ui, principal, meio(ui, joia.id));
    assert!(esperar(ui, |ui| foto_na_dica(ui, &c, 0)));
    assert_eq!(cenario.servidor.downloads.entregues(&identificador), 1);
}

#[test]
fn o_mais_abre_a_lista_com_o_resto_e_o_clique_nela_reage() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    let (_, mais) = chips(ui, &c, SETE, false);
    let botao = lugar(ui, mais.id);
    clicar(ui, principal, meio(ui, mais.id));
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popMaisReacoes.id)),
        "o \"+2\" abre a lista"
    );
    assert_eq!(c.lstMaisReacoes.item_count(ui), 2);
    let lista = c.lstMaisReacoes.id;
    let linha = |ui: &Ui, i: usize| {
        let b = Button {
            id: VirtualList::part(ui, lista, i, c.btnMaisReacao.id).expect("o botão da linha"),
        };
        let nomes = Label {
            id: VirtualList::part(ui, lista, i, c.lblNomesMaisReacao.id).expect("os nomes da linha"),
        };
        (b.text(ui), b.style(ui).name().to_owned(), nomes.text(ui))
    };
    assert!(esperar(ui, |ui| linha(ui, 0).0 == "👏 1"));
    assert_eq!(
        linha(ui, 0),
        (
            "👏 1".to_owned(),
            "item_reacao_reagiu".to_owned(),
            "Ana Souza".to_owned()
        )
    );
    assert_eq!(linha(ui, 1).0, "🔥 1");
    // Acima do "+2", pela esquerda dele (W `bottom-full left-0`).
    let menu = lugar(ui, c.popMaisReacoes.id);
    assert!(menu.bottom() <= botao.y + 0.5, "acima do botão: {menu:?} {botao:?}");
    assert!((menu.x - botao.x).abs() < 0.5, "pela esquerda: {menu:?} {botao:?}");

    // O "+2" de novo fecha.
    clicar(ui, principal, meio(ui, mais.id));
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, c.popMaisReacoes.id)),
        "o \"+2\" fecha"
    );

    // O clique no 👏 tira o meu: a lista fecha e o "+N" passa a "+1".
    ui.advance(1.0);
    clicar(ui, principal, meio(ui, mais.id));
    assert!(esperar(ui, |ui| Popover::is_open(ui, c.popMaisReacoes.id)));
    assert!(esperar(ui, |ui| linha(ui, 0).0 == "👏 1"));
    let palmas = VirtualList::part(ui, lista, 0, c.btnMaisReacao.id).expect("o 👏");
    assert!(ui.click(palmas), "o clique chegou");
    ui.process_posted();
    assert!(!Popover::is_open(ui, c.popMaisReacoes.id), "a lista fecha");
    assert!(
        esperar(ui, |ui| o_que_mostra(ui, &c, SETE, false).last().map(String::as_str)
            == Some("+1*")),
        "o \"+1\": {:?}",
        o_que_mostra(ui, &c, SETE, false)
    );
    assert!(esperar(ui, |_| cenario.servidor.reacoes_recebidas() == [(300, "👏".to_owned())]));
}

#[test]
fn o_ws_7_de_outro_aparelho_troca_os_chips() {
    let cenario = cenario();
    let ws = conexao(&cenario.rt, &cenario.socket);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario.nucleo);
    assert_eq!(o_que_mostra(ui, &c, MINHA, true), ["😂 1*"]);

    // O Bruno reage com 🔥 na minha (pelo web): o servidor avisa pelo WS 7, e a mensagem é relida.
    alternar_no_servidor(&mut cenario.servidor.lista.lock().expect("a lista"), 301, "🔥", BRUNO);
    ws.enviar(r#"{"tipo":7,"conversa_id":42,"mensagem_id":301,"usuario_id":8,"emoji":"🔥","acao":"add"}"#);
    assert!(
        esperar(ui, |ui| o_que_mostra(ui, &c, MINHA, true) == ["😂 1*", "🔥 1"]),
        "o 🔥 do Bruno: {:?}",
        o_que_mostra(ui, &c, MINHA, true)
    );
    // E eu tiro o meu 😂 em outro aparelho.
    alternar_no_servidor(&mut cenario.servidor.lista.lock().expect("a lista"), 301, "😂", EU);
    ws.enviar(r#"{"tipo":7,"conversa_id":42,"mensagem_id":301,"usuario_id":7,"emoji":"😂","acao":"remove"}"#);
    assert!(
        esperar(ui, |ui| o_que_mostra(ui, &c, MINHA, true) == ["🔥 1"]),
        "sem o meu 😂: {:?}",
        o_que_mostra(ui, &c, MINHA, true)
    );
    assert!(cenario.servidor.reacoes_recebidas().is_empty(), "nada saiu daqui");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos das reações (os chips, a dica de quem reagiu, a lista do "+N", a barra do Ctrl +
/// clique direito com os chips, o aviso do 6º emoji e a lista do "+N" com a barra da gravação),
/// desenhadas pelo renderizador da janela, fora da tela, com os servidores e o microfone falsos.
/// Não roda com os outros testes: `cargo test -p conversa --test reacoes_no_chat fotos --
/// --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_reacoes() {
    use conversa::telas::chat::barra_de_gravacao::barra_a_mostra;
    use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
    use conversa_midia::MicrofoneFalso;

    let cenario = cenario();
    cenario.servidor.por_a_foto_do_bruno(cenario.pasta.path());
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let microfone = MicrofoneFalso::novo();
    microfone.com_trechos_de(3.0);
    usar_na_gravacao(
        &mut h.ui,
        ConfigDaGravacao {
            microfone: Arc::new(microfone.clone()),
            pasta: cenario.pasta.path().join("gravacoes"),
            intervalo_do_aviso: Duration::from_secs(3600),
        },
    );
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario.nucleo);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        // As transições do tema (o marcado, o hover) começam na primeira pintura e terminam.
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    let fora = meio(&h.ui, c.lblTitulo.id);
    passar(&mut h.ui, principal, fora);
    foto(&mut h, "reacoes-chips.png");

    let joia = chips(&h.ui, &c, SETE, false).0[0];
    let no_chip = meio(&h.ui, joia.id);
    passar(&mut h.ui, principal, no_chip);
    assert!(esperar(&mut h.ui, |ui| foto_na_dica(ui, &c, 0)), "a foto do Bruno");
    foto(&mut h, "reacoes-dica.png");

    let (_, mais) = chips(&h.ui, &c, SETE, false);
    let no_mais = meio(&h.ui, mais.id);
    clicar(&mut h.ui, principal, no_mais);
    assert!(esperar(&mut h.ui, |ui| Popover::is_open(ui, c.popMaisReacoes.id)));
    let palmas = VirtualList::part(&h.ui, c.lstMaisReacoes.id, 0, c.btnMaisReacao.id).expect("o 👏");
    let nas_palmas = meio(&h.ui, palmas);
    passar(&mut h.ui, principal, nas_palmas);
    foto(&mut h, "reacoes-mais.png");
    tecla(&mut h.ui, principal, Key::Escape);

    let minha = meio(&h.ui, bolha(&h.ui, &c, MINHA));
    clicar_com(
        &mut h.ui,
        principal,
        minha,
        PointerButton::Secondary,
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    foto(&mut h, "reacoes-barra.png");
    tecla(&mut h.ui, principal, Key::Escape);

    let cinco = meio(&h.ui, bolha(&h.ui, &c, CINCO_MEUS));
    clicar_com(
        &mut h.ui,
        principal,
        cinco,
        PointerButton::Secondary,
        Modifiers::default(),
    );
    h.ui.click(c.btnEmojiMenu5.id);
    assert!(esperar(&mut h.ui, |ui| dialogos::aberto(ui).is_some()), "o aviso");
    // O aviso é uma janela dele: a foto é do form do diálogo.
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
    }
    let aviso = dialogos::aberto(&h.ui).expect("o aviso");
    let (largura, altura) =
        h.ui.control(aviso)
            .map(|cb| (cb.width(), cb.height()))
            .expect("o tamanho");
    let _ = h.ui.render_png(aviso, largura, altura, 1.5);
    h.advance(1.0);
    let png =
        h.ui.render_png(aviso, largura, altura, 1.5)
            .expect("o renderizador fora da tela");
    std::fs::write(fotos.join("reacoes-aviso.png"), png).expect("a foto gravada");
    fechar_o_dialogo(&mut h.ui);

    // A barra da gravação (o clique curto a trava) com a lista do "+N" aberta.
    let gravar = meio(&h.ui, c.btnGravar.id);
    h.ui.pointer_down(principal, mouse(gravar, PointerButton::Primary, Modifiers::default()));
    h.ui.process_posted();
    h.ui.advance(0.1);
    h.ui.pointer_up(principal, mouse(gravar, PointerButton::Primary, Modifiers::default()));
    assert!(esperar(&mut h.ui, barra_a_mostra), "a barra da gravação");
    for _ in 0..10 {
        h.advance(0.1);
    }
    h.ui.advance(1.0);
    let (_, mais) = chips(&h.ui, &c, SETE, false);
    let no_mais = meio(&h.ui, mais.id);
    clicar(&mut h.ui, principal, no_mais);
    assert!(esperar(&mut h.ui, |ui| Popover::is_open(ui, c.popMaisReacoes.id)));
    foto(&mut h, "reacoes-com-a-gravacao.png");
}

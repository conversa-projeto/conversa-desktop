//! Teste da 3.2 (`TODO.md`, FC-300, CON-09; ≈ W `components/ChatHeader.vue`, K `ChatTela.kt`): a
//! conversa aberta e o cabeçalho dela, sem janela de verdade, com o banco em memória, o servidor
//! falso e o socket falso do `conversa-testes` (nada sai da máquina).
//!
//! - o clique, o Enter e o Espaço na linha abrem a conversa ao lado da lista, no lugar do "Selecione
//!   uma conversa.", com a linha marcada; a mesma conversa não abre outra vez, e outra dá lugar a
//!   ela (o painel do grupo de outra conversa fecha); o núcleo sabe qual está aberta;
//! - o grupo: o título, os participantes pelo nome (de novo a cada WS 40 do grupo), o avatar e o
//!   "Participantes e anexos" abrem o "Dados do grupo";
//! - a direta: a bolinha e a presença do outro ("ativo agora", "ausente", "nesta conversa" pelo
//!   `GET /conversa/presentes` e pelo WS 63); quem digita e quem grava (os WS 4 e 5, 3.17) vencem a
//!   presença até a expiração; no grupo, pelo nome (o do contato, o do participante ou "Usuário
//!   #id"), sem o meu; na lista, os pontinhos da conversa, e o gravando vence (2.29); acima do
//!   campo, como no web, a linha na borda (azul ou vermelha, pulsando no relógio da tela e parada
//!   sem ninguém) e o chip com os pontinhos e o mesmo texto, na largura dele;
//! - as chamadas seguem as permissões e somem na direta com bot, que tem a pílula "Bot"; os botões
//!   das Etapas 6 e 7 ficam à mostra, travados;
//! - a direta que a "Nova conversa" criou abre;
//! - o chat fecha quando a conversa sai da lista e com o fim da sessão.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Presence, VirtualList};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PointF, PointerButton, PointerEvent, RectF, Ui};
use aylis::prelude::CursorShape;
use conversa::componentes::avatar::AvatarConversa;
use conversa::generated::{
    FrmChat, FrmChatComponents, FrmConversas, FrmConversasComponents, FrmPrincipal, Label, Panel,
};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::dados_do_grupo::ligacao as grupo;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-do-chat";
/// A direta com o Bruno e o grupo "Projeto" da *fixture*.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
/// A direta que a "Nova conversa" cria.
const CRIADA: i64 = 99;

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

/// Os contatos do servidor: a própria conta (7), o Bruno (8, da direta 42) e duas pessoas sem
/// direta. `bruno_bot` faz do Bruno um bot de IA.
fn contatos(bruno_bot: bool) -> String {
    format!(
        r#"[
            {{"id":7,"nome":"Ana Souza","login":"ana.souza"}},
            {{"id":8,"nome":"Bruno Lima","login":"bruno","bot":{bruno_bot}}},
            {{"id":9,"nome":"Conceição Dias","login":"conceicao"}},
            {{"id":10,"nome":"Carla Ávila","login":"carla"}}
        ]"#
    )
}

/// Um membro como o `GET /conversa/usuarios` manda: o `id` é o do vínculo (300 + o usuário).
fn membro(usuario_id: i64, nome: &str) -> serde_json::Value {
    serde_json::json!({"id": 300 + usuario_id, "usuario_id": usuario_id, "nome": nome, "avatar_url": null})
}

/// O servidor falso:
/// - a lista da *fixture* (que o teste muda), os contatos e as minhas permissões;
/// - os membros do grupo (o Bruno antes de mim: o servidor manda sem ordem);
/// - a presença da conexão (o Bruno ativo) e quem está com a direta aberta;
/// - o `PUT /conversa` que cria a 99 e o `PUT /conversa/usuario` que põe a direta nova na lista
///   quando o contato entra.
///
/// O resto da ressincronização do socket volta vazio.
struct Servidor {
    http: ServidorHttpFalso,
    conversas: Arc<Mutex<serde_json::Value>>,
    membros: Arc<Mutex<Vec<serde_json::Value>>>,
    /// O corpo do `GET /conversa/presentes` da direta.
    presentes: Arc<Mutex<String>>,
}

impl Servidor {
    async fn subir(contatos: String, permissoes: &[&str]) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let fixture: serde_json::Value =
            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture das conversas");
        let conversas = Arc::new(Mutex::new(fixture));
        let membros = Arc::new(Mutex::new(vec![membro(8, "Bruno Lima"), membro(7, "Ana Souza")]));
        let presentes = Arc::new(Mutex::new("[]".to_string()));
        let permissoes = serde_json::to_string(permissoes).expect("as permissões");
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let membros = Arc::clone(&membros);
            let presentes = Arc::clone(&presentes);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(
                    200,
                    &conversas.lock().expect("a lista").to_string(),
                )),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, &contatos)),
                ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &permissoes)),
                ("GET", "/api/contatos/presenca") => {
                    Some(RespostaFalsa::json(200, r#"[{"usuario_id":8,"estado":"ativo"}]"#))
                }
                ("GET", "/api/conversa/presentes") => {
                    let corpo = if r.parametro("conversa").as_deref() == Some("42") {
                        presentes.lock().expect("os presentes").clone()
                    } else {
                        "[]".to_string()
                    };
                    Some(RespostaFalsa::json(200, &corpo))
                }
                ("GET", "/api/conversa/usuarios") => Some(RespostaFalsa::json(
                    200,
                    &serde_json::Value::Array(membros.lock().expect("os membros").clone()).to_string(),
                )),
                ("PUT", "/api/conversa") => Some(RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{CRIADA},"descricao":"","tipo":1,"inserida":"2026-11-13T12:00:00.000Z","criado_por":7}}"#
                    ),
                )),
                ("PUT", "/api/conversa/usuario") => {
                    let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                    let usuario = corpo["usuario_id"].as_i64()?;
                    if usuario == 9 {
                        let direta = serde_json::json!({
                            "id": CRIADA, "descricao": null, "nome": "Conceição Dias", "tipo": 1,
                            "destinatario_id": 9, "mensagens_sem_visualizar": 0,
                        });
                        if let Some(lista) = conversas.lock().expect("a lista").as_array_mut() {
                            lista.push(direta);
                        }
                    }
                    Some(RespostaFalsa::json(
                        200,
                        &format!(r#"{{"id":500,"conversa_id":{CRIADA},"usuario_id":{usuario}}}"#),
                    ))
                }
                _ => sincronizacao_vazia(r),
            }
        });
        Self {
            http,
            conversas,
            membros,
            presentes,
        }
    }

    /// O servidor de quase todos os testes: o Bruno é gente, e eu posso tudo.
    async fn comum() -> Self {
        Self::subir(contatos(false), &[]).await
    }

    fn leituras_dos_membros(&self) -> usize {
        self.http.recebidas_em("GET", "/api/conversa/usuarios").len()
    }

    /// Os `GET /conversa/presentes` da conversa `id`.
    fn presentes_pedidos(&self, id: i64) -> usize {
        let id = id.to_string();
        self.http
            .recebidas_em("GET", "/api/conversa/presentes")
            .iter()
            .filter(|r| r.parametro("conversa").as_deref() == Some(id.as_str()))
            .count()
    }
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor e o socket
/// falsos, a sessão aberta (a Ana, da *fixture* do login) e os contatos já no banco. Com
/// `ler_as_permissoes`, as minhas permissões vêm do servidor (sem ela, tudo pode).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
    ler_as_permissoes: bool,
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
            ler_as_permissoes,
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

/// Deixa a tela andar um pouco, sem esperar nada (para conferir que algo **não** aconteceu).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < NADA_ACONTECE {
        ui.process_posted();
        ui.layout();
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

fn texto_na_linha(ui: &Ui, indice: usize, nome: &str) -> Option<String> {
    Some(
        Label {
            id: na_linha(ui, indice, nome)?,
        }
        .text(ui),
    )
}

fn visivel_na_linha(ui: &Ui, indice: usize, nome: &str) -> Option<bool> {
    Some(
        Panel {
            id: na_linha(ui, indice, nome)?,
        }
        .visible(ui),
    )
}

/// Os títulos das conversas e os cabeçalhos das seções à vista na lista.
fn conversas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter_map(|i| {
            if visivel_na_linha(ui, i, "pnlSecao")? {
                return Some(format!("[{}]", texto_na_linha(ui, i, "lblSecao")?));
            }
            texto_na_linha(ui, i, "lblTitulo")
        })
        .collect()
}

/// As conversas à vista com a marca da aberta.
fn marcadas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter(|&i| visivel_na_linha(ui, i, "pnlAberta") == Some(true))
        .filter_map(|i| texto_na_linha(ui, i, "lblTitulo"))
        .collect()
}

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        ..PointerEvent::default()
    }
}

/// O clique (o botão esquerdo) no meio da linha `indice`.
fn clique(ui: &mut Ui, form: ComponentId, indice: usize) {
    let item = na_linha(ui, indice, "pnlItem").expect("a linha está à vista");
    let r = ui.absolute_rect(item).expect("a linha tem lugar");
    let p = PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0);
    ui.pointer_down(form, mouse(p, PointerButton::Primary));
    ui.pointer_up(form, mouse(p, PointerButton::Primary));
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

/// A tecla `key` com o foco na linha `indice`.
fn tecla_na_linha(ui: &mut Ui, form: ComponentId, indice: usize, key: Key) {
    let item = na_linha(ui, indice, "pnlItem").expect("a linha está à vista");
    ui.set_focus(item);
    tecla(ui, form, key);
}

/// O chat aberto, se for o da conversa `id`.
fn chat_de(ui: &Ui, id: i64) -> Option<FrmChatComponents> {
    chat::aberto(ui).filter(|(_, aberta)| *aberta == id).map(|(c, _)| c)
}

/// Os chats embutidos no `lytConversa` (nunca mais de um), dentro da zona de soltar arquivos
/// (4.14), e nenhum fora dela.
fn chats(ui: &Ui) -> usize {
    let Some(p) = FrmPrincipal::components(ui) else {
        return 0;
    };
    let fora = ui
        .children(p.lytConversa.id)
        .iter()
        .filter(|&&form| FrmChat::components_of(ui, form).is_some())
        .count();
    assert_eq!(fora, 0, "o chat fica dentro da zona de soltar");
    ui.children(p.zonConversa.id)
        .iter()
        .filter(|&&form| FrmChat::components_of(ui, form).is_some())
        .count()
}

/// A conversa que o núcleo tem por aberta.
fn aberta_no_nucleo(nucleo: &Nucleo) -> Option<i64> {
    nucleo.uso().situacao().atual().conversa_aberta
}

/// O "Selecione uma conversa." à mostra.
fn com_o_vazio(ui: &Ui) -> bool {
    FrmPrincipal::components(ui).is_some_and(|p| p.estConversa.visible(ui))
}

/// A segunda linha do cabeçalho, com a cor de cada texto: `digitando: ...`, `gravando: ...`,
/// `destaque: nesta conversa ...` ou o texto comum; vazia sem a linha.
fn subtitulo(ui: &Ui, c: &FrmChatComponents) -> String {
    if !c.lytSubtitulo.visible(ui) {
        return String::new();
    }
    [
        (c.lblGravando, "gravando: "),
        (c.lblDigitando, "digitando: "),
        (c.lblNestaConversa, "destaque: "),
        (c.lblSubtitulo, ""),
    ]
    .into_iter()
    .filter(|(rotulo, _)| rotulo.visible(ui))
    .map(|(rotulo, prefixo)| format!("{prefixo}{}", rotulo.text(ui)))
    .collect::<Vec<_>>()
    .join(" + ")
}

/// Acima do campo (3.17): a linha (`linha digitando` ou `linha gravando`) e, com o chip à mostra,
/// os pontinhos dele, que andam, e o texto (`chip gravando: ...`); vazio sem a linha.
fn acima_do_campo(ui: &Ui, c: &FrmChatComponents) -> String {
    if !c.lytLinhaAtividade.visible(ui) {
        return String::new();
    }
    let mut partes = Vec::new();
    for (linha, nome) in [(c.lytLinhaGravando, "gravando"), (c.lytLinhaDigitando, "digitando")] {
        if linha.visible(ui) {
            partes.push(format!("linha {nome}"));
        }
    }
    if c.pnlChipAtividade.visible(ui) {
        for (pontos, nome) in [(c.actChipGravando, "gravando"), (c.actChipDigitando, "digitando")] {
            if pontos.visible(ui) && pontos.active(ui) {
                partes.push(format!("chip {nome}: {}", c.lblChipAtividade.text(ui)));
            }
        }
    }
    partes.join(" + ")
}

/// O chip na largura do texto: o texto inteiro à mostra, e o chip bem menor que a área.
fn chip_na_largura_do_texto(ui: &Ui, c: &FrmChatComponents) -> bool {
    let texto = ui.preferred_size(c.lblChipAtividade.id).width;
    let rotulo = ui.control(c.lblChipAtividade.id).map_or(0.0, |cb| cb.bounds().width);
    let chip = c.pnlChipAtividade.width(ui) as f32;
    let area = c.lytAtividadeAcima.width(ui) as f32;
    texto > 0.0 && rotulo + 0.5 >= texto && chip < area * 0.75
}

/// O avatar do cabeçalho: o nome, o emoji e a bolinha.
fn avatar(ui: &Ui, c: &FrmChatComponents) -> Option<(String, String, Presence)> {
    let id = ui.find_in(c.lytAvatarChat.id, "avtChat")?;
    let a = ui.get::<AvatarConversa>(id)?;
    Some((a.display_name.clone(), a.emoji.clone(), a.presence))
}

fn centro_vertical(r: RectF) -> f32 {
    r.y + r.height / 2.0
}

/// O título (e o subtítulo, quando há) dentro do cabeçalho e no meio dele, na altura do avatar.
fn conferir_os_textos_no_meio(ui: &Ui, c: &FrmChatComponents) {
    let cabecalho = ui.absolute_rect(c.pnlCabecalho.id).expect("o cabeçalho");
    let foto = ui.absolute_rect(c.pnlAvatar.id).expect("o avatar");
    let linha = ui.absolute_rect(c.lytLinhaTitulo.id).expect("a linha do título");
    let base = if c.lytSubtitulo.visible(ui) {
        let sub = ui.absolute_rect(c.lytSubtitulo.id).expect("o subtítulo");
        assert!(
            (sub.y - (linha.y + linha.height)).abs() < 0.5,
            "o subtítulo {sub:?} logo abaixo do título {linha:?}"
        );
        sub.y + sub.height
    } else {
        linha.y + linha.height
    };
    assert!(linha.height >= 20.0, "o título cabe na linha: {linha:?}");
    assert!(
        linha.y >= cabecalho.y && base <= cabecalho.y + cabecalho.height,
        "os textos ({} a {base}) dentro do cabeçalho {cabecalho:?}",
        linha.y
    );
    assert!(
        ((linha.y + base) / 2.0 - centro_vertical(foto)).abs() < 1.0,
        "os textos ({} a {base}) na altura do avatar {foto:?}",
        linha.y
    );
}

const SEM_TERMO: [&str; 3] = ["Bruno Lima", "Projeto", "[Arquivadas (1)]"];

#[test]
fn o_clique_abre_o_grupo_ao_lado_da_lista_e_o_avatar_abre_o_painel() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::comum());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, false);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == SEM_TERMO),
        "a lista: {:?}",
        conversas(ui)
    );
    assert!(chat::aberto(ui).is_none());
    assert!(com_o_vazio(ui), "o \"Selecione uma conversa.\"");
    assert!(marcadas(ui).is_empty());
    assert_eq!(aberta_no_nucleo(&nucleo), None);

    // O clique na linha do grupo: o chat no lugar do "Selecione uma conversa.", e a linha marcada.
    clique(ui, principal, 1);
    assert!(esperar(ui, |ui| chat_de(ui, GRUPO).is_some()), "o chat do grupo abre");
    let c = chat_de(ui, GRUPO).expect("o chat");
    assert!(!com_o_vazio(ui));
    assert_eq!(chats(ui), 1);
    assert!(
        esperar(ui, |ui| marcadas(ui) == ["Projeto"]),
        "a marca: {:?}",
        marcadas(ui)
    );
    assert_eq!(aberta_no_nucleo(&nucleo), Some(GRUPO));

    // O cabeçalho do grupo: o título, os participantes pelo nome (o servidor manda o Bruno
    // antes), o avatar com a inicial e sem bolinha, nada de pílula. O cabeçalho chega pela ponte,
    // depois do form.
    assert!(
        esperar(ui, |ui| c.lblTitulo.text(ui) == "Projeto"),
        "o título: {:?}",
        c.lblTitulo.text(ui)
    );
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "Ana Souza, Bruno Lima"),
        "o subtítulo: {:?}",
        subtitulo(ui, &c)
    );
    assert_eq!(
        avatar(ui, &c),
        Some(("Projeto".to_string(), String::new(), Presence::None))
    );
    assert!(!c.bdgBot.visible(ui));
    assert_eq!(c.pnlAvatar.hint(ui), "Dados do grupo");
    assert_eq!(c.pnlAvatar.cursor(ui), CursorShape::Pointer);
    // O título e os participantes no meio do cabeçalho, na altura do avatar.
    conferir_os_textos_no_meio(ui, &c);

    // Os botões: as chamadas (posso tudo), que ligam (6.6), e o "Pesquisar", que abre a pesquisa
    // na conversa (8.6); o "Participantes e anexos", só no grupo.
    for (botao, dica, ligado) in [
        (c.btnChamadaVoz, "Chamada de voz", true),
        (c.btnChamadaVideo, "Chamada de vídeo", true),
        (c.btnPesquisar, "Pesquisar na conversa", true),
    ] {
        assert!(botao.visible(ui), "{dica} à mostra");
        assert_eq!(botao.enabled(ui), ligado, "{dica}");
        assert_eq!(botao.hint(ui), dica);
    }
    assert!(c.btnParticipantes.visible(ui) && c.btnParticipantes.enabled(ui));
    assert_eq!(c.btnParticipantes.hint(ui), "Participantes e anexos");

    // O avatar abre o "Dados do grupo" do grupo; o "Participantes e anexos", o mesmo painel.
    ui.fire(c.pnlAvatar.id, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| grupo::aberto(ui).is_some_and(|(_, id)| id == GRUPO)),
        "o painel abre pelo avatar"
    );
    grupo::fechar(ui);
    assert!(esperar(ui, |ui| grupo::aberto(ui).is_none()));
    assert!(ui.click(c.btnParticipantes.id));
    assert!(
        esperar(ui, |ui| grupo::aberto(ui).is_some_and(|(_, id)| id == GRUPO)),
        "o painel abre pelo botão"
    );

    // O mesmo clique de novo: o mesmo chat, e o painel fica.
    clique(ui, principal, 1);
    deixar_andar(ui);
    assert_eq!(chat_de(ui, GRUPO).map(|c| c.form.id), Some(c.form.id));
    assert_eq!(chats(ui), 1);
    assert!(grupo::aberto(ui).is_some());

    // Outra conversa: o chat do grupo dá lugar ao da direta, o painel do grupo fecha, e a marca
    // muda de linha.
    clique(ui, principal, 0);
    assert!(esperar(ui, |ui| chat_de(ui, DIRETA).is_some()), "o chat da direta abre");
    assert!(!ui.contains(c.form.id), "o chat do grupo foi embora");
    assert_eq!(chats(ui), 1);
    assert!(esperar(ui, |ui| grupo::aberto(ui).is_none()), "o painel do grupo fecha");
    assert!(
        esperar(ui, |ui| marcadas(ui) == ["Bruno Lima"]),
        "a marca: {:?}",
        marcadas(ui)
    );
    assert_eq!(aberta_no_nucleo(&nucleo), Some(DIRETA));
}

#[test]
fn a_direta_mostra_a_presenca_quem_digita_e_o_teclado_abre() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::comum());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, false);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let ws = conexao(&rt, &socket);

    // O Enter na linha do Bruno abre a direta: a presença da conexão (ativo), com a bolinha verde.
    tecla_na_linha(ui, principal, 0, Key::Enter);
    assert!(esperar(ui, |ui| chat_de(ui, DIRETA).is_some()), "o Enter abre");
    let c = chat_de(ui, DIRETA).expect("o chat");
    // O cabeçalho chega pela ponte, depois do form (a entrega é sempre pelo `post_to`).
    assert!(
        esperar(ui, |ui| c.lblTitulo.text(ui) == "Bruno Lima"),
        "o título: {:?}",
        c.lblTitulo.text(ui)
    );
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "ativo agora"
            && avatar(ui, &c).map(|a| a.2) == Some(Presence::Online)),
        "o Bruno ativo: {:?} {:?}",
        subtitulo(ui, &c),
        avatar(ui, &c)
    );
    // Na direta, nem "Participantes e anexos" nem "Dados do grupo" no avatar: ele abre o perfil da
    // pessoa (8.8), sem dica, como o web.
    assert!(!c.btnParticipantes.visible(ui));
    assert_eq!(c.pnlAvatar.hint(ui), "");
    assert_eq!(c.pnlAvatar.cursor(ui), CursorShape::Pointer);
    ui.fire(c.pnlAvatar.id, "on_click", &EventArgs::None);
    deixar_andar(ui);
    assert!(grupo::aberto(ui).is_none(), "o avatar da direta não abre o painel");
    assert!(
        conversa::telas::perfil_usuario::ligacao::aberta(ui).is_some_and(|(_, id)| id == DIRETA),
        "o avatar da direta abre o perfil"
    );
    conversa::telas::perfil_usuario::ligacao::fechar(ui);
    deixar_andar(ui);
    assert!(conversa::telas::perfil_usuario::ligacao::aberta(ui).is_none());
    // Quem está com a direta aberta foi pedido ao abrir.
    assert_eq!(servidor.presentes_pedidos(DIRETA), 1);

    // O WS 60: o Bruno parado, em amarelo.
    ws.enviar(r#"{"tipo":60,"usuario_id":8,"online":true,"estado":"ausente"}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "ausente"
            && avatar(ui, &c).map(|a| a.2) == Some(Presence::Away)),
        "o Bruno ausente: {:?}",
        subtitulo(ui, &c)
    );

    // O WS 63: o Bruno abriu esta conversa, em destaque; o de outra conversa não conta.
    ws.enviar(r#"{"tipo":63,"conversa_id":44,"usuario_id":8,"aberta":true}"#);
    deixar_andar(ui);
    assert_eq!(subtitulo(ui, &c), "ausente");
    ws.enviar(r#"{"tipo":63,"conversa_id":42,"usuario_id":8,"aberta":true}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "destaque: nesta conversa"),
        "nesta conversa: {:?}",
        subtitulo(ui, &c)
    );

    // O WS 4 do Bruno: quem digita vence a presença, com os pontinhos no cabeçalho e na linha
    // da direta; o meu (de outro aparelho) não conta.
    ws.enviar(r#"{"tipo":4,"conversa_id":42,"usuario_id":7}"#);
    ws.enviar(r#"{"tipo":4,"conversa_id":42,"usuario_id":8}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "digitando: Digitando..."),
        "digitando: {:?}",
        subtitulo(ui, &c)
    );
    assert!(c.actDigitando.visible(ui) && c.actDigitando.active(ui));
    assert!(!c.actGravando.visible(ui));
    assert!(
        esperar(ui, |ui| visivel_na_linha(ui, 0, "actDigitando") == Some(true)),
        "os pontinhos na linha da direta"
    );
    assert_eq!(visivel_na_linha(ui, 0, "actGravando"), Some(false));
    // Acima do campo, como no web: a linha azul na borda e, com o chat no fim, o chip.
    assert!(
        esperar(ui, |ui| acima_do_campo(ui, &c)
            == "linha digitando + chip digitando: Digitando..."),
        "acima do campo: {:?}",
        acima_do_campo(ui, &c)
    );
    assert!(chip_na_largura_do_texto(ui, &c), "o chip na largura do texto");
    // A linha pulsa no relógio da tela (de 0,4 a 1 em 1 s, e de volta).
    ui.tick();
    let comeco = c.lytLinhaAtividade.opacity(ui);
    ui.advance(0.5);
    ui.tick();
    let meio = c.lytLinhaAtividade.opacity(ui);
    assert!(
        (comeco - 0.4).abs() < 0.01 && meio > 0.5 && meio < 0.9,
        "o pulso: {comeco} e {meio}"
    );
    // O WS 5: quem grava vence quem digita, aqui e na linha (com a dica "Gravando áudio...").
    ws.enviar(r#"{"tipo":5,"conversa_id":42,"usuario_id":8}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "gravando: Gravando áudio..."),
        "gravando: {:?}",
        subtitulo(ui, &c)
    );
    assert!(c.actGravando.visible(ui) && c.actGravando.active(ui));
    assert!(!c.actDigitando.visible(ui) && !c.actDigitando.active(ui));
    assert!(
        esperar(ui, |ui| visivel_na_linha(ui, 0, "actGravando") == Some(true)
            && visivel_na_linha(ui, 0, "actDigitando") == Some(false)),
        "o gravando vence na linha"
    );
    let dica = na_linha(ui, 0, "actGravando").map(|id| Panel { id }.hint(ui));
    assert_eq!(dica.as_deref(), Some("Gravando áudio..."));
    assert_eq!(
        acima_do_campo(ui, &c),
        "linha gravando + chip gravando: Gravando áudio...",
        "o gravando vence acima do campo"
    );
    assert!(chip_na_largura_do_texto(ui, &c));
    // Sem outro aviso, os 4 s passam: a presença volta, e os pontinhos somem.
    assert!(esperar(ui, |ui| subtitulo(ui, &c) == "destaque: nesta conversa"));
    assert!(!c.actGravando.visible(ui) && !c.actGravando.active(ui));
    assert!(esperar(ui, |ui| visivel_na_linha(ui, 0, "actGravando") == Some(false)
        && visivel_na_linha(ui, 0, "actDigitando") == Some(false)));
    // Acima do campo também some tudo, e o pulso para.
    assert_eq!(acima_do_campo(ui, &c), "");
    assert!(!c.pnlChipAtividade.visible(ui) && !c.actChipGravando.active(ui) && !c.actChipDigitando.active(ui));
    let parado = c.lytLinhaAtividade.opacity(ui);
    ui.advance(0.3);
    ui.tick();
    assert_eq!(c.lytLinhaAtividade.opacity(ui), parado, "sem a linha, o pulso para");

    // O Espaço na linha do grupo abre o grupo; ali, quem digita pelo nome: a Carla é contato e
    // não participa; o 77 ninguém conhece.
    tecla_na_linha(ui, principal, 1, Key::Space);
    assert!(esperar(ui, |ui| chat_de(ui, GRUPO).is_some()), "o Espaço abre");
    let g = chat_de(ui, GRUPO).expect("o chat do grupo");
    assert!(esperar(ui, |ui| subtitulo(ui, &g) == "Ana Souza, Bruno Lima"));
    ws.enviar(r#"{"tipo":4,"conversa_id":44,"usuario_id":10}"#);
    ws.enviar(r#"{"tipo":4,"conversa_id":44,"usuario_id":8}"#);
    ws.enviar(r#"{"tipo":4,"conversa_id":44,"usuario_id":7}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &g)
            == "digitando: Bruno Lima e Carla Ávila estão digitando..."),
        "no grupo: {:?}",
        subtitulo(ui, &g)
    );
    assert!(
        esperar(ui, |ui| acima_do_campo(ui, &g)
            == "linha digitando + chip digitando: Bruno Lima e Carla Ávila estão digitando..."
            && chip_na_largura_do_texto(ui, &g)),
        "o chip do grupo: {:?}",
        acima_do_campo(ui, &g)
    );
    ws.enviar(r#"{"tipo":5,"conversa_id":44,"usuario_id":77}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &g)
            == "gravando: Usuário #77 está gravando áudio..."),
        "quem ninguém conhece: {:?}",
        subtitulo(ui, &g)
    );
    assert_eq!(
        acima_do_campo(ui, &g),
        "linha gravando + chip gravando: Usuário #77 está gravando áudio..."
    );
    // Os textos de quem digita e grava no grupo (os do web; uma pessoa a mais, no singular).
    let nomes = |n: usize| -> Vec<String> {
        ["Bruno", "Carla", "Davi", "Eva", "Fábio"]
            .iter()
            .take(n)
            .map(|s| s.to_string())
            .collect()
    };
    assert_eq!(
        chat::texto_da_atividade(true, &nomes(1), true),
        "Bruno está gravando áudio..."
    );
    assert_eq!(
        chat::texto_da_atividade(true, &nomes(3), false),
        "Bruno, Carla e Davi estão digitando..."
    );
    assert_eq!(
        chat::texto_da_atividade(true, &nomes(4), false),
        "Bruno, Carla, Davi e outra 1 pessoa estão digitando..."
    );
    assert_eq!(
        chat::texto_da_atividade(true, &nomes(5), true),
        "Bruno, Carla, Davi e outras 2 pessoas estão gravando áudio..."
    );
}

#[test]
fn as_chamadas_seguem_as_permissoes_e_a_direta_com_bot_tem_a_pilula() {
    let rt = runtime();
    // Só a chamada de voz; o Bruno é um bot; o grupo tem um nome que não cabe.
    let servidor = rt.block_on(Servidor::subir(contatos(true), &[codigo::CHAMADA_AUDIO]));
    let comprido = "Projeto com um nome comprido o bastante para não caber de jeito nenhum na linha do título do \
                    cabeçalho da conversa aberta ao lado da lista";
    if let Some(lista) = servidor.conversas.lock().expect("a lista").as_array_mut()
        && let Some(grupo) = lista.iter_mut().find(|c| c["id"].as_i64() == Some(GRUPO))
    {
        grupo["descricao"] = comprido.into();
    }
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, true);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    let lista_esperada = ["Bruno Lima", comprido, "[Arquivadas (1)]"];
    assert!(
        esperar(ui, |ui| conversas(ui) == lista_esperada),
        "a lista: {:?}",
        conversas(ui)
    );
    let ws = conexao(&rt, &socket);

    // O grupo: a chamada de voz, sem a de vídeo; o título termina na borda da linha.
    clique(ui, principal, 1);
    assert!(esperar(ui, |ui| chat_de(ui, GRUPO).is_some()));
    let c = chat_de(ui, GRUPO).expect("o chat");
    assert!(
        esperar(ui, |ui| c.btnChamadaVoz.visible(ui) && !c.btnChamadaVideo.visible(ui)),
        "voz {} e vídeo {}",
        c.btnChamadaVoz.visible(ui),
        c.btnChamadaVideo.visible(ui)
    );
    assert!(!c.bdgBot.visible(ui), "o grupo nunca tem a pílula");
    assert_eq!(c.lblTitulo.text(ui), comprido);
    let dentro_da_linha = |ui: &Ui| {
        let titulo = ui.absolute_rect(c.lblTitulo.id).expect("o título");
        let linha = ui.absolute_rect(c.lytLinhaTitulo.id).expect("a linha do título");
        linha.width > 0.0 && titulo.x + titulo.width <= linha.x + linha.width + 0.5
    };
    assert!(
        esperar(ui, dentro_da_linha),
        "o título {:?} passa da linha {:?}",
        ui.absolute_rect(c.lblTitulo.id),
        ui.absolute_rect(c.lytLinhaTitulo.id)
    );
    // A janela mais estreita, com o layout como a plataforma faz (só o que mudou; o `on_resize`
    // que muda algo pede outra passada): o título encolhe junto, no mesmo quadro.
    let antes = ui.absolute_rect(c.lblTitulo.id).expect("o título").width;
    let janela = FrmPrincipal::components(ui).expect("principal").form;
    let largura = janela.width(ui);
    janela.set_width(ui, largura - 200.0);
    ui.invalidate();
    ui.update_layout();
    assert!(
        dentro_da_linha(ui)
            && ui
                .absolute_rect(c.lblTitulo.id)
                .is_some_and(|r| r.width < antes - 100.0),
        "o título {:?} na linha {:?}",
        ui.absolute_rect(c.lblTitulo.id),
        ui.absolute_rect(c.lytLinhaTitulo.id)
    );
    janela.set_width(ui, largura);
    ui.invalidate();
    // Os participantes chegam: o título e eles no meio do cabeçalho.
    assert!(esperar(ui, |ui| subtitulo(ui, &c) == "Ana Souza, Bruno Lima"));
    conferir_os_textos_no_meio(ui, &c);

    // A direta com o bot: a pílula logo depois do nome, e nada de ligar.
    clique(ui, principal, 0);
    assert!(esperar(ui, |ui| chat_de(ui, DIRETA).is_some()));
    let d = chat_de(ui, DIRETA).expect("o chat");
    assert!(esperar(ui, |ui| d.bdgBot.visible(ui)), "a pílula Bot");
    assert_eq!(d.bdgBot.text(ui), "Bot");
    assert_eq!(d.bdgBot.hint(ui), "Responde com a IA");
    assert!(!d.btnChamadaVoz.visible(ui) && !d.btnChamadaVideo.visible(ui));
    assert!(d.btnPesquisar.visible(ui), "o Pesquisar fica");
    let titulo = ui.absolute_rect(d.lblTitulo.id).expect("o título");
    let pilula = ui.absolute_rect(d.bdgBot.id).expect("a pílula");
    let linha = ui.absolute_rect(d.lytLinhaTitulo.id).expect("a linha do título");
    assert!(
        (pilula.x - (titulo.x + titulo.width) - 8.0).abs() < 1.0,
        "a pílula {pilula:?} logo depois do título {titulo:?}"
    );
    assert!(
        (centro_vertical(pilula) - centro_vertical(linha)).abs() < 1.0 && pilula.height < linha.height,
        "a pílula {pilula:?} no meio da linha {linha:?}"
    );
    // O bot ativo: o título e o subtítulo no meio do cabeçalho. Offline (sem o visto), sem
    // subtítulo: o título sozinho no meio, e a pílula no meio dele.
    assert!(
        esperar(ui, |ui| subtitulo(ui, &d) == "ativo agora"),
        "o bot ativo: {:?}",
        subtitulo(ui, &d)
    );
    conferir_os_textos_no_meio(ui, &d);
    ws.enviar(r#"{"tipo":60,"usuario_id":8,"online":false,"estado":"offline"}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &d).is_empty()),
        "offline: {:?}",
        subtitulo(ui, &d)
    );
    conferir_os_textos_no_meio(ui, &d);
    let pilula = ui.absolute_rect(d.bdgBot.id).expect("a pílula");
    let linha = ui.absolute_rect(d.lytLinhaTitulo.id).expect("a linha do título");
    assert!(
        (centro_vertical(pilula) - centro_vertical(linha)).abs() < 1.0 && pilula.height < linha.height,
        "a pílula {pilula:?} no meio da linha {linha:?}"
    );
}

#[test]
fn a_direta_que_a_nova_conversa_criou_abre_no_chat() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::comum());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, false);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));

    let c = lista(ui).expect("a lista");
    c.edtBusca.set_text(ui, "Conceição");
    ui.fire(c.edtBusca.id, "on_change", &EventArgs::None);
    let contato = |ui: &Ui| na_linha(ui, 1, "pnlContato").filter(|&id| Panel { id }.visible(ui));
    assert!(esperar(ui, |ui| contato(ui).is_some()), "a Conceição na Nova conversa");
    let linha = contato(ui).expect("o contato");
    ui.fire(linha, "on_click", &EventArgs::None);

    assert!(esperar(ui, |ui| chat_de(ui, CRIADA).is_some()), "a direta nova abre");
    let d = chat_de(ui, CRIADA).expect("o chat");
    assert!(
        esperar(ui, |ui| d.lblTitulo.text(ui) == "Conceição Dias"),
        "o título: {:?}",
        d.lblTitulo.text(ui)
    );
    assert_eq!(aberta_no_nucleo(&nucleo), Some(CRIADA));
    assert!(
        esperar(ui, |ui| marcadas(ui) == ["Conceição Dias"]),
        "a marca: {:?}",
        marcadas(ui)
    );
}

#[test]
fn o_ws_40_traz_os_participantes_e_o_chat_fecha_quando_o_grupo_sai_e_com_a_sessao() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::comum());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, false);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let ws = conexao(&rt, &socket);
    clique(ui, principal, 1);
    assert!(esperar(ui, |ui| chat_de(ui, GRUPO).is_some()));
    let c = chat_de(ui, GRUPO).expect("o chat");
    assert!(esperar(ui, |ui| subtitulo(ui, &c) == "Ana Souza, Bruno Lima"));

    // A Carla entrou pelo outro lado: o WS 40 de outra conversa não pede nada; o do grupo traz.
    servidor
        .membros
        .lock()
        .expect("os membros")
        .push(membro(10, "Carla Ávila"));
    let leituras = servidor.leituras_dos_membros();
    ws.enviar(r#"{"tipo":40,"conversa_id":42,"usuario_id":8}"#);
    deixar_andar(ui);
    assert_eq!(servidor.leituras_dos_membros(), leituras, "o 40 de outra conversa");
    ws.enviar(&format!(r#"{{"tipo":40,"conversa_id":{GRUPO},"usuario_id":10}}"#));
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "Ana Souza, Bruno Lima, Carla Ávila"),
        "com a Carla: {:?}",
        subtitulo(ui, &c)
    );
    assert_eq!(servidor.leituras_dos_membros(), leituras + 1);

    // Saí do grupo pelo celular: ele sai da lista, e o chat fecha.
    if let Some(lista) = servidor.conversas.lock().expect("a lista").as_array_mut() {
        lista.retain(|c| c["id"].as_i64() != Some(GRUPO));
    }
    ws.enviar(&format!(r#"{{"tipo":40,"conversa_id":{GRUPO},"usuario_id":7}}"#));
    assert!(esperar(ui, |ui| chat::aberto(ui).is_none()), "o chat fecha");
    assert!(!ui.contains(c.form.id));
    assert!(com_o_vazio(ui), "volta o \"Selecione uma conversa.\"");
    assert!(esperar(ui, |ui| conversas(ui) == ["Bruno Lima", "[Arquivadas (1)]"]));
    assert!(marcadas(ui).is_empty());
    assert_eq!(aberta_no_nucleo(&nucleo), None);

    // A direta aberta, e o fim da sessão: o chat vai junto com a lista.
    *servidor.presentes.lock().expect("os presentes") = "[8]".to_string();
    clique(ui, principal, 0);
    assert!(esperar(ui, |ui| chat_de(ui, DIRETA).is_some()));
    let d = chat_de(ui, DIRETA).expect("o chat");
    assert!(
        esperar(ui, |ui| subtitulo(ui, &d) == "destaque: nesta conversa"),
        "o GET /conversa/presentes: {:?}",
        subtitulo(ui, &d)
    );
    let p = FrmPrincipal::components(ui).expect("principal");
    ui.fire(p.btnConfiguracoes.id, "on_click", &EventArgs::None);
    ui.process_posted();
    ui.fire(p.btnSairDaConta.id, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| chat::aberto(ui).is_none()),
        "o chat fecha com a sessão"
    );
    assert!(!ui.contains(d.form.id));
    assert_eq!(chats(ui), 0);
    assert_eq!(aberta_no_nucleo(&nucleo), None);
}

/// A 2.22 (FC-226) no cabeçalho: o Bruno parado (ausente, com o `visto_em` do WS 60) e com a
/// direta aberta (o WS 63) fica "nesta conversa · visto por último hoje às HH:MM", em destaque,
/// com a hora no fuso desta máquina, como o web (`17c49a4`). Fecho da Etapa 3 (TODO 3.24).
#[test]
fn o_ausente_com_a_conversa_aberta_mostra_quando_foi_visto() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::comum());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, false);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let ws = conexao(&rt, &socket);
    clique(ui, principal, 0);
    assert!(esperar(ui, |ui| chat_de(ui, DIRETA).is_some()), "a direta abre");
    let c = chat_de(ui, DIRETA).expect("o chat");
    assert!(esperar(ui, |ui| subtitulo(ui, &c) == "ativo agora"));

    // Visto agora há pouco (sem os segundos, como o servidor manda): hoje, no fuso local.
    let visto = time::OffsetDateTime::now_utc()
        .replace_second(0)
        .and_then(|m| m.replace_nanosecond(0))
        .expect("o instante");
    let hora = conversa_modelo::chat::hora_no_fuso(visto, conversa_registro::fuso_local(visto));
    let visto_em = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:00.000Z",
        visto.year(),
        u8::from(visto.month()),
        visto.day(),
        visto.hour(),
        visto.minute()
    );
    ws.enviar(&format!(
        r#"{{"tipo":60,"usuario_id":8,"online":true,"estado":"ausente","visto_em":"{visto_em}"}}"#
    ));
    let ausente = format!("ausente · visto por último hoje às {hora}");
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == ausente),
        "o ausente com o visto: {:?}",
        subtitulo(ui, &c)
    );
    ws.enviar(r#"{"tipo":63,"conversa_id":42,"usuario_id":8,"aberta":true}"#);
    let nesta = format!("destaque: nesta conversa · visto por último hoje às {hora}");
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == nesta),
        "nesta conversa com o visto: {:?}",
        subtitulo(ui, &c)
    );
    assert_eq!(avatar(ui, &c).map(|a| a.2), Some(Presence::Away));

    // Ativo de novo, com a conversa aberta: só "nesta conversa", sem o visto.
    ws.enviar(r#"{"tipo":60,"usuario_id":8,"online":true,"estado":"ativo"}"#);
    assert!(
        esperar(ui, |ui| subtitulo(ui, &c) == "destaque: nesta conversa"),
        "o ativo nesta conversa: {:?}",
        subtitulo(ui, &c)
    );
}

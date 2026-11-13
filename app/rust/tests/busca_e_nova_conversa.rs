//! Teste da 2.9 (`TODO.md`, FC-206, CON-02): o "Pesquisar..." e a "Nova conversa" na lista, sem
//! janela de verdade, com o banco em memória e o servidor falso do `conversa-testes` (nada sai da
//! máquina).
//!
//! - o termo filtra sem diferenciar acentos nem maiúsculas, junta as seções e põe a etiqueta
//!   "Arquivada"; o termo em branco volta às seções;
//! - a "Nova conversa" só aparece com termo, com os contatos sem direta (nunca o próprio usuário);
//! - o clique num contato limpa a busca e cria a direta, que entra na lista;
//! - a falha no meio (S8) mostra o aviso com "Tentar de novo", que termina a mesma conversa.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{Edit, FrmConfirmacao, FrmConversas, FrmConversasComponents, FrmPrincipal, Label, Panel};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-busca";
/// A conversa que o `PUT /conversa` cria.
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

/// Os contatos do servidor: a própria conta (7), o Bruno (que já tem a direta 42 da *fixture*) e
/// duas pessoas sem direta, uma com acento no nome e outra com o e-mail do "projeto".
const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza","email":"ana@exemplo.test"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"},
    {"id":9,"nome":"Conceição Dias","login":"conceicao"},
    {"id":10,"nome":"Carla Ávila","login":"carla","email":"carla@projeto.test"}
]"#;

/// O servidor falso: a lista da *fixture*, os contatos, o `PUT /conversa` que cria a 99 e o
/// `PUT /conversa/usuario`, que põe a direta nova na lista quando o contato entra (e cai sem
/// responder no contato 10 enquanto o teste mandar).
struct Servidor {
    http: ServidorHttpFalso,
    recusar_a_carla: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let fixture: serde_json::Value =
            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture das conversas");
        let conversas = Arc::new(Mutex::new(fixture));
        let recusar_a_carla = Arc::new(AtomicBool::new(false));
        let recusar = Arc::clone(&recusar_a_carla);
        http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            ("GET", "/api/conversas") => Some(RespostaFalsa::json(
                200,
                &conversas.lock().expect("a lista").to_string(),
            )),
            ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
            ("PUT", "/api/conversa") => Some(RespostaFalsa::json(
                200,
                &format!(
                    r#"{{"id":{CRIADA},"descricao":"","tipo":1,"inserida":"2026-11-11T12:00:00.000Z","criado_por":7}}"#
                ),
            )),
            ("PUT", "/api/conversa/usuario") => {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                let usuario = corpo["usuario_id"].as_i64()?;
                if usuario == 10 && recusar.load(Ordering::SeqCst) {
                    return Some(RespostaFalsa::fechar_sem_responder());
                }
                if usuario != 7 {
                    let nome = if usuario == 9 {
                        "Conceição Dias"
                    } else {
                        "Carla Ávila"
                    };
                    let direta = serde_json::json!({
                        "id": CRIADA, "descricao": null, "nome": nome, "tipo": 1,
                        "destinatario_id": usuario, "mensagens_sem_visualizar": 0,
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
            _ => None,
        });
        Self { http, recusar_a_carla }
    }

    /// Os `usuario_id` dos `PUT /conversa/usuario`, na ordem.
    fn membros_incluidos(&self) -> Vec<i64> {
        self.http
            .recebidas_em("PUT", "/api/conversa/usuario")
            .iter()
            .filter_map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto()?).ok()?;
                corpo["usuario_id"].as_i64()
            })
            .collect()
    }

    fn criacoes(&self) -> usize {
        self.http.recebidas_em("PUT", "/api/conversa").len()
    }
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor falso salvo,
/// a sessão aberta (a Ana, da *fixture* do login) e os contatos já no banco (sem o socket, quem
/// os traria é a ressincronização).
fn nucleo_na_conta(rt: &tokio::runtime::Runtime, pasta: &Path, servidor: &Servidor) -> Nucleo {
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

/// A lista embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// O que uma linha mostra, num texto curto: `[Arquivadas (1)]`, `[Nova conversa]`, o contato
/// (`@Carla Ávila`) ou a conversa (`Conversa #43 | arquivada`).
fn linha(ui: &Ui, c: &FrmConversasComponents, indice: usize) -> Option<String> {
    let row = VirtualList::item(ui, c.lstConversas.id, indice)?;
    let achar = |nome: &str| ui.find_in(row, nome);
    let visivel = |nome: &str| achar(nome).map(|id| Panel { id }.visible(ui));
    let texto = |nome: &str| achar(nome).map(|id| Label { id }.text(ui));
    if visivel("pnlSecao")? {
        return Some(format!("[{}]", texto("lblSecao")?));
    }
    if visivel("pnlSecaoNova")? {
        return Some(format!("[{}]", texto("lblNovaConversa")?));
    }
    if visivel("pnlContato")? {
        return Some(format!("@{}", texto("lblContato")?));
    }
    let mut partes = vec![texto("lblTitulo")?];
    if visivel("pnlArquivada")? {
        partes.push("arquivada".into());
    }
    Some(partes.join(" | "))
}

/// Todas as linhas à vista.
fn linhas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
    if !c.lstConversas.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter_map(|i| linha(ui, &c, i))
        .collect()
}

/// Como a pessoa digitando no "Pesquisar...": o texto muda e o `on_change` dispara.
fn pesquisar(ui: &mut Ui, texto: &str) {
    let campo: Edit = lista(ui).expect("lista").edtBusca;
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
}

/// O painel do contato na linha `indice`.
fn contato_na_linha(ui: &Ui, indice: usize) -> ComponentId {
    let c = lista(ui).expect("lista");
    let row = VirtualList::item(ui, c.lstConversas.id, indice).expect("a linha do contato");
    ui.find_in(row, "pnlContato").expect("o painel do contato")
}

const SEM_TERMO: [&str; 3] = ["Bruno Lima", "Projeto", "[Arquivadas (1)]"];

#[test]
fn o_termo_filtra_sem_acento_junta_as_secoes_e_traz_a_nova_conversa() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui) == SEM_TERMO), "a lista: {:?}", linhas(ui));
    let c = lista(ui).expect("lista");
    assert_eq!(c.edtBusca.placeholder(ui), "Pesquisar...");

    // O acento e a maiúscula no termo, sem eles no título: a conversa e, pelo e-mail, a Carla.
    pesquisar(ui, "PROJÉTO");
    let projeto = ["Projeto", "[Nova conversa]", "@Carla Ávila"];
    assert!(esperar(ui, |ui| linhas(ui) == projeto), "projeto: {:?}", linhas(ui));

    // O acento no nome, sem ele no termo: só a "Nova conversa".
    pesquisar(ui, "conceicao");
    let conceicao = ["[Nova conversa]", "@Conceição Dias"];
    assert!(esperar(ui, |ui| linhas(ui) == conceicao), "conceição: {:?}", linhas(ui));

    // A arquivada sai da seção fechada e aparece com a etiqueta.
    pesquisar(ui, "conversa #43");
    let arquivada = ["Conversa #43 | arquivada"];
    assert!(esperar(ui, |ui| linhas(ui) == arquivada), "arquivada: {:?}", linhas(ui));

    // O Bruno já tem a direta: fica a conversa, sem ele na "Nova conversa". "ana" acha a prévia
    // "oi @Ana" e nunca a própria conta.
    pesquisar(ui, "bruno");
    assert!(
        esperar(ui, |ui| linhas(ui) == ["Bruno Lima"]),
        "bruno: {:?}",
        linhas(ui)
    );
    pesquisar(ui, "ana");
    assert!(esperar(ui, |ui| linhas(ui) == ["Bruno Lima"]), "ana: {:?}", linhas(ui));

    // Sem achar nada, a lista fica vazia (sem o painel de "nenhuma conversa").
    pesquisar(ui, "xyz");
    assert!(esperar(ui, |ui| linhas(ui).is_empty()
        && lista(ui).is_some_and(|c| !c.pnlEstadoLista.visible(ui))));

    // O termo apagado (ou só espaços) volta às seções.
    pesquisar(ui, "   ");
    assert!(esperar(ui, |ui| linhas(ui) == SEM_TERMO), "sem termo: {:?}", linhas(ui));
    assert_eq!(servidor.criacoes(), 0, "pesquisar não cria nada");
}

#[test]
fn o_clique_no_contato_limpa_a_busca_e_a_direta_nova_entra_na_lista() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui) == SEM_TERMO), "a lista: {:?}", linhas(ui));

    pesquisar(ui, "Conceição");
    assert!(esperar(ui, |ui| linhas(ui) == ["[Nova conversa]", "@Conceição Dias"]));
    let contato = contato_na_linha(ui, 1);
    ui.fire(contato, "on_click", &EventArgs::None);
    assert_eq!(
        lista(ui).expect("lista").edtBusca.text(ui),
        "",
        "o clique limpa a busca"
    );

    // A direta nova (sem mensagem) entra depois das que têm.
    let com_a_direta = ["Bruno Lima", "Projeto", "Conceição Dias", "[Arquivadas (1)]"];
    assert!(
        esperar(ui, |ui| linhas(ui) == com_a_direta),
        "com a direta: {:?}",
        linhas(ui)
    );
    assert_eq!(servidor.criacoes(), 1);
    assert_eq!(
        servidor.membros_incluidos(),
        [7, 9],
        "a pessoa e o contato, nessa ordem"
    );
    assert_eq!(dialogos::aberto(ui), None, "sem aviso");

    // Com a direta, ela sai da "Nova conversa", e a busca acha a conversa.
    pesquisar(ui, "conce");
    assert!(
        esperar(ui, |ui| linhas(ui) == ["Conceição Dias"]),
        "depois: {:?}",
        linhas(ui)
    );
}

#[test]
fn a_direta_pela_metade_mostra_o_aviso_e_tentar_de_novo_termina_a_mesma() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui) == SEM_TERMO), "a lista: {:?}", linhas(ui));

    // A conexão cai no PUT da Carla: a conversa foi criada, mas ela não entrou.
    servidor.recusar_a_carla.store(true, Ordering::SeqCst);
    pesquisar(ui, "carla");
    assert!(esperar(ui, |ui| linhas(ui) == ["[Nova conversa]", "@Carla Ávila"]));
    let contato = contato_na_linha(ui, 1);
    ui.fire(contato, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let dialogo = dialogos::aberto(ui).expect("o aviso");
    let d = FrmConfirmacao::components_of(ui, dialogo).expect("os componentes do aviso");
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível abrir a conversa");
    let mensagem = d.lblMensagem.text(ui);
    assert!(
        mensagem.starts_with("A conversa com Carla Ávila foi criada, mas não ficou pronta. "),
        "a mensagem: {mensagem}"
    );
    assert_eq!(d.btnConfirmar.text(ui), "Tentar de novo");
    assert_eq!(d.btnCancelar.text(ui), "Cancelar");
    assert_eq!(servidor.criacoes(), 1);
    assert_eq!(linhas(ui), SEM_TERMO, "a lista não muda com a incompleta");

    // De volta a conexão, "Tentar de novo" põe os dois na mesma conversa, sem criar outra.
    servidor.recusar_a_carla.store(false, Ordering::SeqCst);
    assert!(ui.click(d.btnConfirmar.id));
    let com_a_direta = ["Bruno Lima", "Projeto", "Carla Ávila", "[Arquivadas (1)]"];
    assert!(
        esperar(ui, |ui| linhas(ui) == com_a_direta),
        "com a direta: {:?}",
        linhas(ui)
    );
    assert_eq!(servidor.criacoes(), 1, "a nova tentativa não cria outra conversa");
    assert_eq!(servidor.membros_incluidos(), [7, 10, 7, 10]);
    assert_eq!(dialogos::aberto(ui), None);
}

//! Teste da 2.13 (`TODO.md`, FC-211, CON-07; ≈ K `CriarGrupoViewModelTest.kt`): o "Criar grupo",
//! sem janela de verdade, com o banco em memória e o servidor falso do `conversa-testes` (nada sai
//! da máquina).
//!
//! - o "Novo grupo" da busca abre a janela com os textos do web e o foco no nome; os contatos sem
//!   o próprio usuário;
//! - as conferências do web antes de criar ("Informe o nome do grupo.", "Selecione ao menos um
//!   usuário."), que somem quando a pessoa mexe;
//! - o filtro, sem diferenciar acentos, mantém os marcados à vista; sem ninguém, "Nenhum contato
//!   encontrado."; o clique e o Espaço na linha marcam;
//! - criar põe eu e os marcados, na ordem, fecha a janela, e o grupo entra na lista e abre ao
//!   lado dela (3.2);
//! - o 403 (sem a permissão `grupo`) mostra a mensagem do servidor e libera o botão; o Esc fecha;
//! - a falha no meio (S8) diz quem ficou de fora, trava o nome e a lista, e o "Tentar de novo" só
//!   põe os que faltam no mesmo grupo;
//! - o emoji (2.23): o "Emoji" abre o seletor (o Esc fecha só ele), escolher põe o emoji no avatar
//!   no lugar da inicial (o em branco não conta), o "Remover" tira, e ele vai com o grupo, depois
//!   dos membros; com o grupo pela metade, no "Tentar de novo";
//! - a imagem (2.23, TODO 4.2): o "Imagem" abre o diálogo (o falso), a prévia aparece no avatar no
//!   lugar do emoji, nada vai antes de criar, e o JPEG sobe antes do grupo, que leva o id dele no
//!   `PATCH`; o que não é imagem dá o aviso, e a imagem que não subiu segura o grupo até o "Criar"
//!   seguinte.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Ui};
use conversa::componentes::avatar::AvatarConversa;
use conversa::generated::{
    CheckBox, Edit, FrmConversas, FrmConversasComponents, FrmCriarGrupo, FrmCriarGrupoComponents, FrmPrincipal, Label,
    Panel,
};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{AnexosFalsos, RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-grupo";
/// O grupo que o `PUT /conversa` cria.
const CRIADO: i64 = 77;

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

/// Os contatos do servidor: a própria conta (7) e três pessoas, uma com acento no nome.
const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza","email":"ana@exemplo.test"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"},
    {"id":9,"nome":"Conceição Dias","login":"conceicao"},
    {"id":10,"nome":"Carla Ávila","login":"carla","email":"carla@projeto.test"}
]"#;

/// O servidor falso: a lista da *fixture* (com o grupo depois de criado), os contatos, o `PUT
/// /conversa` que cria o 77 (ou recusa com o 403) e o `PUT /conversa/usuario`, que cai sem
/// responder na Carla (10) enquanto o teste mandar; os anexos e o armazenamento (a imagem, 2.23).
struct Servidor {
    http: ServidorHttpFalso,
    anexos: AnexosFalsos,
    recusar_a_carla: Arc<AtomicBool>,
    sem_permissao: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let fixture: serde_json::Value =
            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture das conversas");
        let conversas = Arc::new(Mutex::new(fixture));
        let recusar_a_carla = Arc::new(AtomicBool::new(false));
        let sem_permissao = Arc::new(AtomicBool::new(false));
        let recusar = Arc::clone(&recusar_a_carla);
        let sem = Arc::clone(&sem_permissao);
        let anexos = AnexosFalsos::novo(&http);
        let armazenamento = http.url("/storage/conversa");
        let rotas_dos_anexos = anexos.clone();
        http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            ("GET", "/api/conversas") => Some(RespostaFalsa::json(
                200,
                &conversas.lock().expect("a lista").to_string(),
            )),
            ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
            ("PATCH", "/api/conversa") => {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                if let Some(grupo) = conversas
                    .lock()
                    .expect("a lista")
                    .as_array_mut()?
                    .iter_mut()
                    .find(|c| c["id"].as_i64() == Some(CRIADO))
                {
                    grupo["emoji"] = corpo["emoji"].clone();
                    // A imagem (2.23): o `avatar_url` assinado do anexo, como o servidor monta
                    // (o nome do objeto termina no identificador).
                    let identificador = corpo["avatar_anexo_id"]
                        .as_i64()
                        .and_then(|id| rotas_dos_anexos.identificador_do_id(id));
                    grupo["avatar_url"] = match identificador {
                        Some(identificador) => {
                            format!("{armazenamento}/conversa/2026-11-14/{identificador}?X-Amz-Signature=leitura")
                                .into()
                        }
                        None => serde_json::Value::Null,
                    };
                }
                Some(RespostaFalsa::json(
                    200,
                    &format!(r#"{{"id":{CRIADO},"descricao":"","tipo":2,"criado_por":7}}"#),
                ))
            }
            ("PUT", "/api/conversa") if sem.load(Ordering::SeqCst) => {
                Some(RespostaFalsa::json(403, r#"{"error":"Acesso negado!"}"#))
            }
            ("PUT", "/api/conversa") => {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                let grupo = serde_json::json!({
                    "id": CRIADO, "descricao": corpo["descricao"], "tipo": 2, "mensagens_sem_visualizar": 0,
                });
                if let Some(lista) = conversas.lock().expect("a lista").as_array_mut() {
                    lista.push(grupo);
                }
                Some(RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{CRIADO},"descricao":"","tipo":2,"inserida":"2026-11-11T12:00:00.000Z","criado_por":7}}"#
                    ),
                ))
            }
            ("PUT", "/api/conversa/usuario") => {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                let usuario = corpo["usuario_id"].as_i64()?;
                if usuario == 10 && recusar.load(Ordering::SeqCst) {
                    return Some(RespostaFalsa::fechar_sem_responder());
                }
                Some(RespostaFalsa::json(
                    200,
                    &format!(r#"{{"id":500,"conversa_id":{CRIADO},"usuario_id":{usuario}}}"#),
                ))
            }
            _ => rotas_dos_anexos.responder(r),
        });
        Self {
            http,
            anexos,
            recusar_a_carla,
            sem_permissao,
        }
    }

    /// Os `usuario_id` dos `PUT /conversa/usuario`, na ordem (com os que falharam).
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

    /// Os pedidos que mudam algo, na ordem, sem o login: `PUT /api/conversa/usuario`, `PATCH
    /// /api/conversa {..}`.
    fn mudancas(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| r.metodo != "GET" && r.caminho() != "/api/login")
            .map(|r| match r.metodo.as_str() {
                "PATCH" => format!("PATCH {} {}", r.caminho(), r.corpo_texto().unwrap_or_default()),
                _ => format!("{} {}", r.metodo, r.caminho()),
            })
            .collect()
    }

    /// Os corpos dos `PUT /conversa`.
    fn criacoes(&self) -> Vec<String> {
        self.http
            .recebidas_em("PUT", "/api/conversa")
            .iter()
            .filter_map(|r| r.corpo_texto().map(str::to_owned))
            .collect()
    }
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor falso salvo,
/// a sessão aberta (a Ana, da *fixture* do login) e os contatos já no banco.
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

/// Os títulos das conversas e os cabeçalhos das seções à vista na lista.
fn conversas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, c.lstConversas.id, i)?;
            let achar = |nome: &str| ui.find_in(row, nome);
            if (Panel { id: achar("pnlSecao")? }).visible(ui) {
                let texto = Label { id: achar("lblSecao")? }.text(ui);
                return Some(format!("[{texto}]"));
            }
            Some(
                Label {
                    id: achar("lblTitulo")?,
                }
                .text(ui),
            )
        })
        .collect()
}

/// A janela do "Criar grupo" aberta, se houver.
fn janela(ui: &Ui) -> Option<FrmCriarGrupoComponents> {
    FrmCriarGrupo::components(ui).filter(|c| ui.is_open(c.form.id))
}

/// O "Novo grupo" da busca, e a janela que abriu.
fn abrir_o_criar_grupo(ui: &mut Ui) -> FrmCriarGrupoComponents {
    let botao = lista(ui).expect("lista").btnNovoGrupo;
    assert!(ui.click(botao.id), "o clique no Novo grupo");
    assert!(esperar(ui, |ui| janela(ui).is_some()), "a janela abre");
    janela(ui).expect("a janela")
}

/// As linhas da lista de contatos: `[x] Bruno Lima` (marcado) ou `[ ] Bruno Lima`.
fn contatos(ui: &Ui, j: &FrmCriarGrupoComponents) -> Vec<String> {
    if !j.lstMembros.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, j.lstMembros.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, j.lstMembros.id, i)?;
            let marcado = CheckBox {
                id: ui.find_in(row, "chkMembro")?,
            }
            .checked(ui);
            let nome = Label {
                id: ui.find_in(row, "lblMembro")?,
            }
            .text(ui);
            Some(format!("[{}] {nome}", if marcado { "x" } else { " " }))
        })
        .collect()
}

/// O painel da linha do contato `nome` (que recebe o clique e o Espaço).
fn linha_do(ui: &Ui, j: &FrmCriarGrupoComponents, nome: &str) -> ComponentId {
    VirtualList::visible(ui, j.lstMembros.id)
        .into_iter()
        .find_map(|i| {
            let row = VirtualList::item(ui, j.lstMembros.id, i)?;
            let lbl = Label {
                id: ui.find_in(row, "lblMembro")?,
            };
            (lbl.text(ui) == nome).then(|| ui.find_in(row, "pnlMembro"))?
        })
        .unwrap_or_else(|| panic!("a linha de {nome}: {:?}", contatos(ui, j)))
}

/// Como a pessoa digitando: o texto muda e o `on_change` dispara.
fn digitar(ui: &mut Ui, campo: Edit, texto: &str) {
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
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

/// O aviso acima dos botões (vazio se escondido).
fn aviso(ui: &Ui, j: &FrmCriarGrupoComponents) -> String {
    if j.pnlErro.visible(ui) {
        j.lblErro.text(ui)
    } else {
        String::new()
    }
}

/// O avatar do grupo, no alto da janela: (o nome que dá a inicial, o emoji).
fn avatar_do_grupo(ui: &Ui, j: &FrmCriarGrupoComponents) -> (String, String) {
    ui.find_in(j.lytAvatarDoGrupo.id, "avtGrupo")
        .and_then(|id| ui.get::<AvatarConversa>(id))
        .map(|a| (a.display_name.clone(), a.emoji.clone()))
        .unwrap_or_default()
}

/// O emoji do avatar da linha `indice` da lista ("" sem emoji).
fn emoji_na_linha(ui: &Ui, indice: usize) -> String {
    let Some(c) = lista(ui) else {
        return "?".into();
    };
    VirtualList::item(ui, c.lstConversas.id, indice)
        .and_then(|row| ui.find_in(row, "avtConversa"))
        .and_then(|id| ui.get::<AvatarConversa>(id))
        .map(|a| a.emoji.clone())
        .unwrap_or_else(|| "?".into())
}

const SEM_TERMO: [&str; 3] = ["Bruno Lima", "Projeto", "[Arquivadas (1)]"];
const TODOS: [&str; 3] = ["[ ] Bruno Lima", "[ ] Carla Ávila", "[ ] Conceição Dias"];

#[test]
fn confere_filtra_marca_e_cria_com_eu_e_os_marcados() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == SEM_TERMO),
        "a lista: {:?}",
        conversas(ui)
    );
    assert_eq!(lista(ui).expect("lista").btnNovoGrupo.hint(ui), "Novo grupo");

    // A janela, com os textos do web e o foco no nome; os contatos sem a própria conta.
    let j = abrir_o_criar_grupo(ui);
    assert_eq!(j.lblTitulo.text(ui), "Criar grupo");
    assert_eq!(j.lblNome.text(ui), "Nome do grupo");
    assert_eq!(j.edtNome.placeholder(ui), "Ex: Projeto Alpha");
    assert_eq!(j.lblSelecionar.text(ui), "Selecionar usuários");
    assert_eq!(j.edtFiltro.placeholder(ui), "Filtrar contatos");
    assert_eq!(
        (j.btnCriar.text(ui), j.btnCancelar.text(ui)),
        ("Criar".into(), "Cancelar".into())
    );
    assert_eq!(ui.focused(j.form.id), Some(j.edtNome.id), "o foco no nome");
    assert!(
        esperar(ui, |ui| contatos(ui, &j) == TODOS),
        "os contatos: {:?}",
        contatos(ui, &j)
    );

    // As conferências do web, na ordem; o aviso some quando a pessoa mexe.
    assert!(ui.click(j.btnCriar.id));
    assert!(
        esperar(ui, |ui| aviso(ui, &j) == "Informe o nome do grupo."),
        "{}",
        aviso(ui, &j)
    );
    digitar(ui, j.edtNome, "  Equipe Alpha ");
    assert!(esperar(ui, |ui| aviso(ui, &j).is_empty()), "mexer no nome tira o aviso");
    assert!(ui.click(j.btnCriar.id));
    assert!(
        esperar(ui, |ui| aviso(ui, &j) == "Selecione ao menos um usuário."),
        "{}",
        aviso(ui, &j)
    );

    // Sem ninguém no filtro, o texto do web.
    digitar(ui, j.edtFiltro, "xyz");
    assert!(esperar(ui, |ui| j.lblNenhumContato.visible(ui) && !j.lstMembros.visible(ui)));
    assert_eq!(j.lblNenhumContato.text(ui), "Nenhum contato encontrado.");

    // O filtro sem acento; o clique marca, e o aviso some.
    digitar(ui, j.edtFiltro, "CONCEICAO");
    assert!(
        esperar(ui, |ui| contatos(ui, &j) == ["[ ] Conceição Dias"]),
        "{:?}",
        contatos(ui, &j)
    );
    let conceicao = linha_do(ui, &j, "Conceição Dias");
    ui.fire(conceicao, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| contatos(ui, &j) == ["[x] Conceição Dias"]),
        "{:?}",
        contatos(ui, &j)
    );
    assert!(aviso(ui, &j).is_empty(), "marcar tira o aviso");

    // Outro filtro: a marcada continua à vista; o Espaço na linha com o foco marca o Bruno.
    digitar(ui, j.edtFiltro, "bru");
    assert!(
        esperar(ui, |ui| contatos(ui, &j) == ["[ ] Bruno Lima", "[x] Conceição Dias"]),
        "{:?}",
        contatos(ui, &j)
    );
    let bruno = linha_do(ui, &j, "Bruno Lima");
    ui.set_focus(bruno);
    tecla(ui, j.form.id, Key::Space);
    assert!(
        esperar(ui, |ui| contatos(ui, &j) == ["[x] Bruno Lima", "[x] Conceição Dias"]),
        "{:?}",
        contatos(ui, &j)
    );
    assert!(servidor.criacoes().is_empty(), "nada foi ao servidor ainda");

    // Criar: o nome sem os espaços, eu e os marcados na ordem; a janela fecha e o grupo entra na
    // lista (sem mensagem, depois das que têm).
    assert!(ui.click(j.btnCriar.id));
    assert!(esperar(ui, |ui| janela(ui).is_none()), "a janela fecha");
    let com_o_grupo = ["Bruno Lima", "Projeto", "Equipe Alpha", "[Arquivadas (1)]"];
    assert!(
        esperar(ui, |ui| conversas(ui) == com_o_grupo),
        "a lista: {:?}",
        conversas(ui)
    );
    assert_eq!(servidor.criacoes(), [r#"{"descricao":"Equipe Alpha","tipo":2}"#]);
    assert_eq!(servidor.membros_incluidos(), [7, 9, 8]);
    // O grupo criado abre ao lado da lista (3.2).
    assert!(
        esperar(ui, |ui| chat::aberto(ui).is_some_and(|(_, id)| id == CRIADO)),
        "o grupo criado abre"
    );
    let (c, _) = chat::aberto(ui).expect("o chat");
    assert!(
        esperar(ui, |ui| c.lblTitulo.text(ui) == "Equipe Alpha"),
        "o título: {:?}",
        c.lblTitulo.text(ui)
    );
}

#[test]
fn sem_a_permissao_a_mensagem_do_servidor_e_o_esc_fecha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.sem_permissao.store(true, Ordering::SeqCst);
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == SEM_TERMO),
        "a lista: {:?}",
        conversas(ui)
    );

    let j = abrir_o_criar_grupo(ui);
    digitar(ui, j.edtNome, "Equipe Alpha");
    assert!(esperar(ui, |ui| contatos(ui, &j) == TODOS));
    let carla = linha_do(ui, &j, "Carla Ávila");
    ui.fire(carla, "on_click", &EventArgs::None);
    assert!(ui.click(j.btnCriar.id));

    // O 403: a mensagem do servidor, o botão de volta e ninguém incluído.
    assert!(esperar(ui, |ui| aviso(ui, &j) == "Acesso negado!"), "{}", aviso(ui, &j));
    assert!(j.btnCriar.enabled(ui) && j.edtNome.enabled(ui));
    assert_eq!(j.btnCriar.text(ui), "Criar");
    assert!(servidor.membros_incluidos().is_empty());

    // O Esc fecha sem mais nada.
    tecla(ui, j.form.id, Key::Escape);
    assert!(esperar(ui, |ui| janela(ui).is_none()), "o Esc fecha");
    assert_eq!(servidor.criacoes().len(), 1);
    assert_eq!(conversas(ui), SEM_TERMO);
}

#[test]
fn o_grupo_pela_metade_diz_quem_ficou_de_fora_e_tentar_de_novo_so_poe_os_que_faltam() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.recusar_a_carla.store(true, Ordering::SeqCst);
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == SEM_TERMO),
        "a lista: {:?}",
        conversas(ui)
    );

    // A Carla e o Bruno, nessa ordem, e o 🚀; a conexão cai no PUT da Carla. O "Criar" com o
    // seletor aberto fecha o seletor.
    let j = abrir_o_criar_grupo(ui);
    digitar(ui, j.edtNome, "Equipe Alpha");
    assert!(esperar(ui, |ui| contatos(ui, &j) == TODOS));
    for nome in ["Carla Ávila", "Bruno Lima"] {
        let linha = linha_do(ui, &j, nome);
        ui.fire(linha, "on_click", &EventArgs::None);
    }
    assert!(ui.click(j.btnEmoji.id));
    assert!(esperar(ui, |ui| j.pkrEmoji.visible(ui)));
    ui.fire(j.pkrEmoji.id, "on_select", &EventArgs::Text("🚀".into()));
    assert!(esperar(ui, |ui| avatar_do_grupo(ui, &j).1 == "🚀"));
    assert!(ui.click(j.btnEmoji.id));
    assert!(esperar(ui, |ui| j.pkrEmoji.visible(ui)));
    assert!(ui.click(j.btnCriar.id));
    let comeco = "O grupo foi criado, mas Carla Ávila e Bruno Lima ficaram de fora. ";
    assert!(
        esperar(ui, |ui| aviso(ui, &j).starts_with(comeco)),
        "o aviso: {}",
        aviso(ui, &j)
    );
    assert_eq!(j.btnCriar.text(ui), "Tentar de novo");
    assert!(j.btnCriar.enabled(ui));
    assert!(!j.edtNome.enabled(ui), "o nome fica travado");
    assert!(!j.pkrEmoji.visible(ui), "o Criar fechou o seletor");
    assert!(
        !servidor.mudancas().iter().any(|m| m.starts_with("PATCH")),
        "o emoji espera o grupo ficar pronto"
    );
    // O grupo já existe, comigo nele: entra na lista.
    let com_o_grupo = ["Bruno Lima", "Projeto", "Equipe Alpha", "[Arquivadas (1)]"];
    assert!(
        esperar(ui, |ui| conversas(ui) == com_o_grupo),
        "a lista: {:?}",
        conversas(ui)
    );

    // A lista fica como está: o clique não desmarca. O filtro vem depois do clique, e a tela só
    // o mostra com o que o clique tiver mudado (os dois passam pelo mesmo formulário).
    let bruno = linha_do(ui, &j, "Bruno Lima");
    ui.fire(bruno, "on_click", &EventArgs::None);
    digitar(ui, j.edtFiltro, "Lima");
    let filtrados = ["[x] Bruno Lima", "[x] Carla Ávila"];
    assert!(
        esperar(ui, |ui| contatos(ui, &j) == filtrados),
        "os contatos: {:?}",
        contatos(ui, &j)
    );
    digitar(ui, j.edtFiltro, "");
    assert!(
        esperar(ui, |ui| contatos(ui, &j)
            == ["[x] Bruno Lima", "[x] Carla Ávila", "[ ] Conceição Dias"]),
        "os contatos: {:?}",
        contatos(ui, &j)
    );

    // De volta a conexão, "Tentar de novo" põe os dois que faltam no mesmo grupo, e o emoji
    // depois deles, e fecha.
    servidor.recusar_a_carla.store(false, Ordering::SeqCst);
    assert!(ui.click(j.btnCriar.id));
    assert!(esperar(ui, |ui| janela(ui).is_none()), "a janela fecha");
    assert_eq!(servidor.criacoes().len(), 1, "não criou outro grupo");
    assert_eq!(servidor.membros_incluidos(), [7, 10, 10, 8]);
    assert_eq!(
        servidor.mudancas().last(),
        Some(&format!(
            r#"PATCH /api/conversa {{"id":{CRIADO},"avatar_anexo_id":null,"emoji":"🚀"}}"#
        ))
    );
    assert_eq!(conversas(ui), com_o_grupo);
}

#[test]
fn o_emoji_escolhido_vai_com_o_grupo_depois_dos_membros() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));

    // Sem nome, o "G" (web e Kotlin); com nome, a inicial dele. Sem emoji, nada de "Remover".
    let j = abrir_o_criar_grupo(ui);
    assert!(esperar(ui, |ui| avatar_do_grupo(ui, &j) == ("G".into(), String::new())));
    assert_eq!(j.btnEmoji.text(ui), "Emoji");
    assert!(!j.btnRemoverAvatar.visible(ui));
    assert!(!j.pkrEmoji.visible(ui));
    digitar(ui, j.edtNome, "Equipe Alpha");
    assert!(esperar(ui, |ui| avatar_do_grupo(ui, &j).0 == "Equipe Alpha"));

    // O "Emoji" abre o seletor com o foco nele; o emoji em branco não conta (o seletor fica); o Esc
    // fecha só o seletor, e a janela fica.
    assert!(ui.click(j.btnEmoji.id));
    assert!(esperar(ui, |ui| j.pkrEmoji.visible(ui)), "o seletor abre");
    assert_eq!(ui.focused(j.form.id), Some(j.pkrEmoji.id));
    ui.fire(j.pkrEmoji.id, "on_select", &EventArgs::Text("  ".into()));
    tecla(ui, j.form.id, Key::Escape);
    assert!(esperar(ui, |ui| !j.pkrEmoji.visible(ui)), "o Esc fecha o seletor");
    assert!(janela(ui).is_some(), "a janela fica");
    assert_eq!(ui.focused(j.form.id), Some(j.btnEmoji.id), "o foco volta ao Emoji");

    // Escolher fecha o seletor e põe o emoji no lugar da inicial; o "Remover" tira.
    assert!(ui.click(j.btnEmoji.id));
    assert!(esperar(ui, |ui| j.pkrEmoji.visible(ui)));
    ui.fire(j.pkrEmoji.id, "on_select", &EventArgs::Text("🚀".into()));
    assert!(esperar(ui, |ui| avatar_do_grupo(ui, &j).1 == "🚀" && !j.pkrEmoji.visible(ui)));
    assert!(j.btnRemoverAvatar.visible(ui));
    assert_eq!(j.btnRemoverAvatar.text(ui), "Remover");
    assert!(ui.click(j.btnRemoverAvatar.id));
    assert!(esperar(ui, |ui| avatar_do_grupo(ui, &j).1.is_empty()
        && !j.btnRemoverAvatar.visible(ui)));
    assert!(ui.click(j.btnEmoji.id));
    assert!(esperar(ui, |ui| j.pkrEmoji.visible(ui)));
    ui.fire(j.pkrEmoji.id, "on_select", &EventArgs::Text("🏠".into()));
    assert!(esperar(ui, |ui| avatar_do_grupo(ui, &j).1 == "🏠"));
    assert!(servidor.mudancas().is_empty(), "nada vai antes de criar");

    // Criar: o emoji vai depois dos membros (um tira o outro: a imagem vai null), e o grupo entra
    // na lista já com ele.
    assert!(esperar(ui, |ui| contatos(ui, &j) == TODOS));
    let bruno = linha_do(ui, &j, "Bruno Lima");
    ui.fire(bruno, "on_click", &EventArgs::None);
    assert!(ui.click(j.btnCriar.id));
    assert!(esperar(ui, |ui| janela(ui).is_none()), "a janela fecha");
    assert_eq!(
        servidor.mudancas(),
        [
            "PUT /api/conversa".to_owned(),
            "PUT /api/conversa/usuario".to_owned(),
            "PUT /api/conversa/usuario".to_owned(),
            format!(r#"PATCH /api/conversa {{"id":{CRIADO},"avatar_anexo_id":null,"emoji":"🏠"}}"#),
        ]
    );
    let com_o_grupo = ["Bruno Lima", "Projeto", "Equipe Alpha", "[Arquivadas (1)]"];
    assert!(esperar(ui, |ui| conversas(ui) == com_o_grupo));
    assert!(
        esperar(ui, |ui| emoji_na_linha(ui, 2) == "🏠"),
        "o emoji na lista: {}",
        emoji_na_linha(ui, 2)
    );
}

/// O diálogo de arquivo do sistema, de mentira: devolve as escolhas na ordem (vazio: cancelou) e
/// guarda o que foi pedido.
#[derive(Clone, Default)]
struct DialogoFalso {
    escolhas: Arc<Mutex<VecDeque<Vec<String>>>>,
    pedidos: Arc<Mutex<Vec<FileDialogOptions>>>,
}

impl DialogoFalso {
    fn instalar(ui: &mut Ui) -> Self {
        let dialogo = Self::default();
        ui.services_mut().file_dialogs = Some(Box::new(dialogo.clone()));
        dialogo
    }

    fn escolher(&self, caminho: &Path) {
        let escolha = vec![caminho.display().to_string()];
        self.escolhas.lock().expect("as escolhas").push_back(escolha);
    }

    fn pedidos(&self) -> Vec<FileDialogOptions> {
        self.pedidos.lock().expect("os pedidos").clone()
    }
}

impl FileDialogService for DialogoFalso {
    fn show(&mut self, options: FileDialogOptions, done: Box<dyn FnOnce(Vec<String>) + Send>) {
        self.pedidos.lock().expect("os pedidos").push(options);
        let escolha = self
            .escolhas
            .lock()
            .expect("as escolhas")
            .pop_front()
            .unwrap_or_default();
        done(escolha);
    }
}

/// O ícone do app (PNG de 256×256), copiado para a `pasta` como a foto do grupo.
fn uma_imagem(pasta: &Path) -> PathBuf {
    let icone = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/icone.png");
    let caminho = pasta.join("foto do grupo.png");
    std::fs::copy(icone, &caminho).expect("a imagem do teste");
    caminho
}

/// O avatar do alto da janela tem a prévia da imagem.
fn previa_no_avatar(ui: &Ui, j: &FrmCriarGrupoComponents) -> bool {
    ui.find_in(j.lytAvatarDoGrupo.id, "avtGrupo")
        .and_then(|id| ui.get::<AvatarConversa>(id))
        .is_some_and(AvatarConversa::tem_foto)
}

/// O nome, o Bruno marcado e a imagem na prévia, para criar.
fn pronto_para_criar(ui: &mut Ui, j: &FrmCriarGrupoComponents, dialogo: &DialogoFalso, pasta: &Path) {
    dialogo.escolher(&uma_imagem(pasta));
    assert!(ui.click(j.btnImagem.id));
    assert!(esperar(ui, |ui| previa_no_avatar(ui, j) && aviso(ui, j).is_empty()));
    digitar(ui, j.edtNome, "Equipe Alpha");
    assert!(esperar(ui, |ui| contatos(ui, j) == TODOS));
    let bruno = linha_do(ui, j, "Bruno Lima");
    ui.fire(bruno, "on_click", &EventArgs::None);
}

#[test]
fn a_imagem_escolhida_aparece_na_previa_e_sobe_antes_do_grupo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));

    // O "Imagem" ao lado do "Emoji"; cancelar o diálogo não muda nada. Um arquivo só.
    let j = abrir_o_criar_grupo(ui);
    assert_eq!(j.btnImagem.text(ui), "Imagem");
    assert!(ui.click(j.btnImagem.id));
    assert!(esperar(ui, |_| dialogo.pedidos().len() == 1));
    let pedido = &dialogo.pedidos()[0];
    assert_eq!(pedido.title, "Imagem do grupo");
    assert!(!pedido.multiple && !pedido.save);
    assert!(!previa_no_avatar(ui, &j) && !j.btnRemoverAvatar.visible(ui));

    // O emoji, e depois a imagem: a prévia toma o lugar do emoji, com o "Remover"; nada vai ao
    // servidor antes de criar.
    assert!(ui.click(j.btnEmoji.id));
    assert!(esperar(ui, |ui| j.pkrEmoji.visible(ui)));
    ui.fire(j.pkrEmoji.id, "on_select", &EventArgs::Text("🏠".into()));
    assert!(esperar(ui, |ui| avatar_do_grupo(ui, &j).1 == "🏠"));
    dialogo.escolher(&uma_imagem(pasta.path()));
    assert!(ui.click(j.btnImagem.id));
    assert!(
        esperar(ui, |ui| previa_no_avatar(ui, &j)
            && avatar_do_grupo(ui, &j).1.is_empty()),
        "a prévia no lugar do emoji"
    );
    assert!(j.btnRemoverAvatar.visible(ui) && j.btnImagem.enabled(ui));
    assert!(servidor.mudancas().is_empty(), "nada vai antes de criar");
    assert!(servidor.anexos.identificadores().is_empty());

    // O "Remover" tira a prévia; o que não é imagem dá o aviso e não mexe no avatar.
    assert!(ui.click(j.btnRemoverAvatar.id));
    assert!(esperar(ui, |ui| !previa_no_avatar(ui, &j) && !j.btnRemoverAvatar.visible(ui)));
    let falsa = pasta.path().join("nao e imagem.png");
    std::fs::write(&falsa, "isto não é uma imagem").expect("o arquivo");
    dialogo.escolher(&falsa);
    assert!(ui.click(j.btnImagem.id));
    assert!(
        esperar(ui, |ui| aviso(ui, &j)
            == "A imagem não pôde ser lida. Escolha uma imagem PNG, JPEG, GIF ou BMP."),
        "o aviso: {}",
        aviso(ui, &j)
    );
    assert!(!previa_no_avatar(ui, &j));

    // De novo a imagem (o aviso sai); criar: o JPEG sobe (o `PUT /anexo`, o armazenamento, a
    // confirmação) antes do grupo, e o `PATCH` leva o id dele, sem o emoji.
    pronto_para_criar(ui, &j, &dialogo, pasta.path());
    assert!(ui.click(j.btnCriar.id));
    assert!(esperar(ui, |ui| janela(ui).is_none()), "a janela fecha");
    let identificadores = servidor.anexos.identificadores();
    assert_eq!(identificadores.len(), 1, "uma imagem subiu");
    let anexo = servidor.anexos.pedido(&identificadores[0]).expect("o PUT /anexo");
    assert_eq!(
        (&anexo["nome"], &anexo["extensao"], &anexo["tipo"]),
        (&"avatar.jpg".into(), &"jpg".into(), &2.into())
    );
    assert_eq!(servidor.anexos.status(&identificadores[0]), Some(1), "concluída (S19)");
    let id = servidor.anexos.id(&identificadores[0]).expect("o id do anexo");
    assert_eq!(
        servidor.mudancas(),
        [
            "PUT /api/anexo".to_owned(),
            format!("PUT /storage/conversa/{}", identificadores[0]),
            "POST /api/anexo/confirmar".to_owned(),
            "PUT /api/conversa".to_owned(),
            "PUT /api/conversa/usuario".to_owned(),
            "PUT /api/conversa/usuario".to_owned(),
            format!(r#"PATCH /api/conversa {{"id":{CRIADO},"avatar_anexo_id":{id},"emoji":null}}"#),
        ]
    );
    let com_o_grupo = ["Bruno Lima", "Projeto", "Equipe Alpha", "[Arquivadas (1)]"];
    assert!(esperar(ui, |ui| conversas(ui) == com_o_grupo));
}

#[test]
fn a_imagem_que_nao_subiu_segura_o_grupo_e_o_criar_seguinte_recomeca_por_ela() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let j = abrir_o_criar_grupo(ui);
    pronto_para_criar(ui, &j, &dialogo, pasta.path());

    // A rede cai no meio do envio da imagem: o grupo não é criado, o aviso diz o motivo, e a
    // janela fica com a prévia e o "Criar".
    servidor.anexos.cortar_o_proximo_envio();
    assert!(ui.click(j.btnCriar.id));
    assert!(
        esperar(ui, |ui| !aviso(ui, &j).is_empty() && j.btnCriar.enabled(ui)),
        "o aviso: {}",
        aviso(ui, &j)
    );
    assert!(servidor.criacoes().is_empty(), "sem a imagem, nada de grupo");
    assert!(janela(ui).is_some() && previa_no_avatar(ui, &j));
    assert_eq!(j.btnCriar.text(ui), "Criar");
    assert!(j.edtNome.enabled(ui), "o grupo não existe: o nome segue livre");

    // O "Criar" seguinte: o anexo pendente recomeça pela URL desta sessão, e o grupo vem com ela.
    assert!(ui.click(j.btnCriar.id));
    assert!(
        esperar(ui, |ui| janela(ui).is_none()),
        "a janela fecha: {}",
        aviso(ui, &j)
    );
    assert_eq!(servidor.criacoes().len(), 1);
    let identificadores = servidor.anexos.identificadores();
    assert_eq!(identificadores.len(), 1, "a mesma imagem");
    assert_eq!(servidor.anexos.status(&identificadores[0]), Some(1));
    let id = servidor.anexos.id(&identificadores[0]).expect("o id do anexo");
    assert_eq!(
        servidor.mudancas().last(),
        Some(&format!(
            r#"PATCH /api/conversa {{"id":{CRIADO},"avatar_anexo_id":{id},"emoji":null}}"#
        ))
    );
}

/// A foto do "Criar grupo" com a prévia da imagem no avatar (o "Imagem" antes do "Emoji"),
/// desenhada pelo renderizador da janela, fora da tela, com o servidor falso (para a comparação
/// visual, 👤). Não roda com os outros testes: `cargo test -p conversa --test criar_grupo foto --
/// --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_da_imagem_no_criar_grupo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let dialogo = DialogoFalso::instalar(&mut h.ui);
    abrir_principal(&mut h.ui);
    assert!(esperar(&mut h.ui, |ui| conversas(ui) == SEM_TERMO));
    let j = abrir_o_criar_grupo(&mut h.ui);
    pronto_para_criar(&mut h.ui, &j, &dialogo, pasta.path());
    h.set_form(j.form.id);
    let fotos = std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"));
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("criar-grupo-imagem.png"), png).expect("a foto gravada");
}

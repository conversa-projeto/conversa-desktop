//! Teste da 8.18 e da 8.19 (`TODO.md`, FC-815, CFG-11; FC-817, SIP-06; W
//! `components/ConfiguracaoUsuarios.vue` e `ConfiguracaoSipUsuario.vue`): a aba Pessoas › Usuários
//! das Configurações, sem janela de verdade, com o banco em memória, o socket falso e um servidor
//! falso (nenhuma conta de verdade muda).
//!
//! - a lista vem do `GET /permissoes`, com o selo "Bot"; abrir a pessoa lê o ramal dela
//!   (`GET /sip/usuario?usuario_id=`), e as senhas nunca voltam à tela (o campo vazio, com "Salva
//!   (vazio mantém)");
//! - o ramal que não passa na conferência do web não vai ao servidor; o que passa vai no `PUT`, e
//!   o campo da senha esvazia depois de salvo; "Excluir ramal" confirma antes;
//! - o "Novo usuário" só cria com tudo preenchido, manda o `PUT /usuario/novo` sem a lista de
//!   permissões, diz o que criou e lê a lista de novo; o bot pede a IA;
//! - sem a permissão `sip`, a telefonia da pessoa não aparece.
//!
//! Criar um usuário e um bot de teste pelo desktop no servidor de desenvolvimento fica com o
//! responsável (👤).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{Edit, FrmConfirmacao, FrmUsuariosComponents, Label, Memo, Panel};
use conversa::telas::administracao::ligacao as usuarios;
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-das-pessoas";
const EU: i64 = 7;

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

/// O servidor falso: as permissões dadas; as pessoas da *fixture* (a Ana, 7, e o bot, 40); o ramal
/// só da Ana (o do bot é o `{}` até o `PUT` criar); o `PUT /usuario/novo` com a conta da *fixture*.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir(permissoes: &[&'static str]) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let codigos = serde_json::to_string(permissoes).expect("json");
        let pessoas = fixtures::ler("permissoes-uso.json");
        let ramal = fixtures::ler("sip-usuario.json");
        let criado = fixtures::ler("usuario-novo.json");
        // Quem tem ramal (o `PUT` cria, o `DELETE` apaga), como o banco do servidor.
        let com_ramal = Arc::new(Mutex::new(vec![EU]));
        http.despachar(move |r| {
            let id = || r.parametro("usuario_id").and_then(|v| v.parse::<i64>().ok());
            match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &codigos)),
                ("GET", "/api/permissoes") => Some(RespostaFalsa::json(200, &pessoas)),
                ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/sip/usuario") => {
                    let tem = id().is_some_and(|id| com_ramal.lock().expect("ramais").contains(&id));
                    Some(RespostaFalsa::json(200, if tem { &ramal } else { "{}" }))
                }
                ("PUT", "/api/sip/usuario") => {
                    let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                    if let Some(id) = corpo["usuario_id"].as_i64() {
                        com_ramal.lock().expect("ramais").push(id);
                    }
                    Some(RespostaFalsa::json(200, &ramal))
                }
                ("DELETE", "/api/sip/usuario") => {
                    if let Some(id) = id() {
                        com_ramal.lock().expect("ramais").retain(|&outro| outro != id);
                    }
                    Some(RespostaFalsa::json(200, "{}"))
                }
                ("PUT", "/api/usuario/novo") => Some(RespostaFalsa::json(200, &criado)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http }
    }

    fn corpos(&self, metodo: &str, caminho: &str) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em(metodo, caminho)
            .into_iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("corpo JSON"))
            .collect()
    }

    fn ramais_pedidos(&self) -> Vec<Option<String>> {
        self.http
            .recebidas_em("GET", "/api/sip/usuario")
            .into_iter()
            .map(|r| r.parametro("usuario_id"))
            .collect()
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7), com as
/// permissões lidas.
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
            ler_as_permissoes: true,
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
        let mut permissoes = nucleo.permissoes().de_uso().assinar();
        permissoes
            .wait_for(|p| p.carregou())
            .await
            .expect("as permissões da sessão");
    });
    nucleo
}

fn o_app(rt: &tokio::runtime::Runtime, servidor: &Servidor, pasta: &Path) -> (Nucleo, aylis::Application) {
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(rt, pasta, servidor, &socket);
    let app = conversa::app_com(nucleo.clone()).expect("o app abre");
    (nucleo, app)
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

fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < NADA_ACONTECE {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela aberta, na conta.
fn abrir_a_janela(ui: &mut Ui) -> ComponentId {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1280.0, 860.0);
    }
    ui.process_posted();
    ui.update_layout();
    janela
}

/// O Ctrl+, abre as Configurações; o menu Pessoas abre a aba Usuários, com o `frmUsuarios`.
fn abrir_as_pessoas(ui: &mut Ui, janela: ComponentId) -> FrmUsuariosComponents {
    ui.key_down(
        janela,
        KeyEvent {
            key: Key::Char(','),
            modifiers: aylis::core::Modifiers {
                ctrl: true,
                ..aylis::core::Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    let c = configuracoes::aberto(ui).expect("as Configurações");
    assert!(c.btnGrupoPessoas.visible(ui), "com a `permissoes`, o menu Pessoas");
    assert!(ui.click(c.btnGrupoPessoas.id), "o menu Pessoas");
    ui.process_posted();
    ui.update_layout();
    assert!(c.lytAbaUsuarios.visible(ui), "a aba Usuários à mostra");
    assert!(!c.estAbaEmDesenvolvimento.visible(ui), "a aba tem a tela dela");
    let pai = c.pnlUsuariosEmbutido.id;
    assert!(
        esperar(ui, |ui| usuarios::embutido(ui, pai).is_some()),
        "o frmUsuarios entra"
    );
    usuarios::embutido(ui, pai).expect("o frmUsuarios")
}

/// A linha `indice` da lista: o nome e o detalhe.
fn linha(ui: &Ui, c: &FrmUsuariosComponents, indice: usize) -> Option<(String, String, bool)> {
    let linha = VirtualList::item(ui, c.lstUsuarios.id, indice)?;
    let nome = Label {
        id: ui.find_in(linha, "lblNomeUsuario")?,
    };
    let detalhe = Label {
        id: ui.find_in(linha, "lblDetalheUsuario")?,
    };
    let selo = Panel {
        id: ui.find_in(linha, "pnlSeloBot")?,
    };
    Some((nome.text(ui), detalhe.text(ui), selo.visible(ui)))
}

fn carregou(ui: &Ui, c: &FrmUsuariosComponents) -> bool {
    !c.lblCarregandoUsuarios.visible(ui) && linha(ui, c, 1).is_some()
}

/// O clique na linha `indice` (abre a pessoa).
fn abrir_a_pessoa(ui: &mut Ui, c: &FrmUsuariosComponents, indice: usize) {
    let linha = VirtualList::item(ui, c.lstUsuarios.id, indice).expect("a linha à mostra");
    let pessoa = ui.find_in(linha, "pnlUsuario").expect("a peça da linha");
    assert!(ui.click(pessoa), "o clique na pessoa");
    ui.process_posted();
    ui.update_layout();
}

fn ramal_carregado(ui: &Ui, c: &FrmUsuariosComponents) -> bool {
    c.scrRamal.visible(ui) && c.lytCamposRamal.visible(ui) && !c.lblCarregandoRamal.visible(ui)
}

fn digitar(ui: &mut Ui, campo: Edit, texto: &str) {
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
    ui.process_posted();
}

fn digitar_no_memo(ui: &mut Ui, campo: Memo, texto: &str) {
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
    ui.process_posted();
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id));
    ui.process_posted();
    ui.update_layout();
}

fn aviso_do_ramal(ui: &Ui, c: &FrmUsuariosComponents) -> Option<String> {
    c.pnlAvisoRamal.visible(ui).then(|| c.lblAvisoRamal.text(ui))
}

#[test]
fn a_lista_vem_do_servidor_e_a_pessoa_aberta_mostra_o_ramal_sem_as_senhas() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_pessoas(ui, janela);

    assert!(esperar(ui, |ui| carregou(ui, &c)), "a lista chega");
    let (nome, detalhe, bot) = linha(ui, &c, 0).expect("a Ana");
    assert_eq!(nome, "Ana Souza");
    assert!(detalhe.starts_with("ana · Usuário desde "), "{detalhe}");
    assert!(!bot);
    let (nome, detalhe, bot) = linha(ui, &c, 1).expect("o bot");
    assert_eq!(nome, "Assistente");
    assert!(bot, "o selo Bot");
    assert!(
        !detalhe.contains("assistente"),
        "o bot não tem login à mostra: {detalhe}"
    );
    assert!(c.lblEscolhaPessoa.visible(ui), "nenhuma aberta");
    assert!(!c.scrRamal.visible(ui));

    abrir_a_pessoa(ui, &c, 0);
    assert!(esperar(ui, |ui| ramal_carregado(ui, &c)), "o ramal da Ana chega");
    assert_eq!(servidor.ramais_pedidos(), [Some(EU.to_string())]);
    assert_eq!(c.lblNomePessoa.text(ui), "Ana Souza");
    assert_eq!(c.edtRamal.text(ui), "1001");
    assert_eq!(c.edtDominioRamal.text(ui), "pbx.test");
    assert_eq!(c.edtServidorTurn.text(ui), "turns:pbx.test:443");
    // As senhas nunca voltam: os campos vazios, com a dica de que há uma salva.
    assert_eq!(c.edtSenhaRamal.text(ui), "");
    assert_eq!(c.edtSenhaTurn.text(ui), "");
    assert_eq!(c.edtSenhaRamal.placeholder(ui), "Salva (vazio mantém)");
    assert_eq!(c.btnSalvarRamal.text(ui), "Salvar ramal");
    assert!(c.btnExcluirRamal.visible(ui));
    assert!(c.swtRamalAtivo.checked(ui));

    // O bot não tem ramal: "Criar ramal", os campos vazios e sem "Excluir".
    abrir_a_pessoa(ui, &c, 1);
    assert!(esperar(ui, |ui| ramal_carregado(ui, &c) && c.edtRamal.text(ui).is_empty()));
    assert_eq!(c.btnSalvarRamal.text(ui), "Criar ramal");
    assert!(!c.btnExcluirRamal.visible(ui));
    assert_eq!(c.edtSenhaRamal.placeholder(ui), "Senha do ramal");
}

#[test]
fn o_ramal_com_problema_nao_vai_e_o_salvo_esvazia_a_senha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_pessoas(ui, janela);
    assert!(esperar(ui, |ui| carregou(ui, &c)));
    abrir_a_pessoa(ui, &c, 1);
    assert!(esperar(ui, |ui| ramal_carregado(ui, &c)));

    // O ramal com espaço: a mensagem do servidor, e nada vai.
    digitar(ui, c.edtRamal, "10 01");
    digitar(ui, c.edtDominioRamal, "pbx.test");
    digitar(ui, c.edtWsRamal, "wss://pbx.test:8089/ws");
    clicar(ui, c.btnSalvarRamal.id);
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &c).is_some()));
    assert_eq!(
        aviso_do_ramal(ui, &c).as_deref(),
        Some("Ramal inválido: informe só o número ou nome do ramal, sem espaços.")
    );
    // O ramal novo sem a senha também não vai.
    digitar(ui, c.edtRamal, "1001");
    clicar(ui, c.btnSalvarRamal.id);
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &c).as_deref()
        == Some("Informe a senha do ramal.")));
    deixar_andar(ui);
    assert!(
        servidor.corpos("PUT", "/api/sip/usuario").is_empty(),
        "nada foi ao servidor"
    );

    // Com a senha: vai, com os opcionais vazios nulos, e a senha some do campo depois.
    digitar(ui, c.edtSenhaRamal, "senha-nova-do-ramal");
    clicar(ui, c.btnSalvarRamal.id);
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &c).as_deref() == Some("Ramal salvo.")));
    assert_eq!(
        servidor.corpos("PUT", "/api/sip/usuario"),
        [serde_json::json!({
            "usuario_id": 40, "sip_user": "1001", "sip_password": "senha-nova-do-ramal", "domain": "pbx.test",
            "ws_server": "wss://pbx.test:8089/ws", "auth_user": null, "display_name": null,
            "turn_server": null, "turn_user": null, "turn_password": null, "ativo": true
        })]
    );
    assert_eq!(c.edtSenhaRamal.text(ui), "", "a senha não fica no campo");
    assert_eq!(c.edtSenhaRamal.placeholder(ui), "Salva (vazio mantém)");
    assert_eq!(c.btnSalvarRamal.text(ui), "Salvar ramal");
    assert!(c.btnExcluirRamal.visible(ui), "agora há o que excluir");
}

#[test]
fn excluir_o_ramal_confirma_antes() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_pessoas(ui, janela);
    assert!(esperar(ui, |ui| carregou(ui, &c)));
    abrir_a_pessoa(ui, &c, 0);
    assert!(esperar(ui, |ui| ramal_carregado(ui, &c)));

    clicar(ui, c.btnExcluirRamal.id);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "a confirmação");
    let form = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes da confirmação");
    assert_eq!(d.lblTitulo.text(ui), "Excluir o ramal de Ana Souza?");
    assert_eq!(d.btnConfirmar.text(ui), "Excluir");
    deixar_andar(ui);
    assert!(
        servidor.http.recebidas_em("DELETE", "/api/sip/usuario").is_empty(),
        "nada sai antes de confirmar"
    );
    clicar(ui, d.btnConfirmar.id);
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &c).as_deref() == Some("Ramal excluído.")));
    assert_eq!(servidor.http.recebidas_em("DELETE", "/api/sip/usuario").len(), 1);
    assert_eq!(c.edtRamal.text(ui), "", "os campos voltam vazios");
    assert_eq!(c.btnSalvarRamal.text(ui), "Criar ramal");
    assert!(!c.btnExcluirRamal.visible(ui));
}

#[test]
fn o_novo_usuario_so_cria_completo_e_le_a_lista_de_novo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_pessoas(ui, janela);
    assert!(esperar(ui, |ui| carregou(ui, &c)));
    assert_eq!(servidor.http.recebidas_em("GET", "/api/permissoes").len(), 1);

    clicar(ui, c.btnNovoUsuario.id);
    assert!(esperar(ui, |ui| c.pnlNovoUsuario.visible(ui)));
    assert!(!c.btnCriarUsuario.enabled(ui), "vazio, o Criar fica travado");
    digitar(ui, c.edtNomeNovo, "Carla Dias");
    digitar(ui, c.edtLoginNovo, "carla");
    digitar(ui, c.edtEmailNovo, "carla@exemplo.test");
    digitar(ui, c.edtSenhaNovo, "123");
    assert!(!c.btnCriarUsuario.enabled(ui), "a senha curta");
    digitar(ui, c.edtSenhaNovo, "1234");
    assert!(c.btnCriarUsuario.enabled(ui), "completo");

    // O bot pede as instruções e a IA (desligada no servidor falso): o aviso do web.
    clicar(ui, c.swtBotNovo.id);
    assert!(c.lytInstrucoesNovo.visible(ui) && !c.lytContaNovo.visible(ui));
    digitar_no_memo(ui, c.memInstrucoesNovo, "Responde com educação.");
    assert!(c.lblSemIaNovo.visible(ui), "a IA desligada");
    assert!(!c.btnCriarUsuario.enabled(ui));
    clicar(ui, c.swtBotNovo.id);
    assert!(c.btnCriarUsuario.enabled(ui), "a pessoa de novo, completa");

    clicar(ui, c.btnCriarUsuario.id);
    assert!(
        esperar(ui, |ui| c.pnlAvisoUsuarios.visible(ui)
            && c.lblAvisoUsuarios.text(ui)
                == "Conta de Carla Dias criada (login carla)."),
        "o aviso do que foi criado"
    );
    assert_eq!(
        servidor.corpos("PUT", "/api/usuario/novo"),
        [serde_json::json!({
            "nome": "Carla Dias", "login": "carla", "email": "carla@exemplo.test", "senha": "1234"
        })],
        "sem a lista de permissões: o padrão do servidor"
    );
    assert!(!c.pnlNovoUsuario.visible(ui), "o formulário fecha");
    assert!(
        esperar(ui, |_| servidor.http.recebidas_em("GET", "/api/permissoes").len() == 2),
        "a lista lê de novo"
    );

    // Abrir de novo vem vazio.
    clicar(ui, c.btnNovoUsuario.id);
    assert!(esperar(ui, |ui| c.pnlNovoUsuario.visible(ui)));
    assert_eq!(c.edtSenhaNovo.text(ui), "", "a senha não fica");
    assert_eq!(c.edtNomeNovo.text(ui), "");
}

#[test]
fn sem_a_permissao_sip_a_telefonia_da_pessoa_nao_aparece() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_pessoas(ui, janela);
    assert!(esperar(ui, |ui| carregou(ui, &c)));
    abrir_a_pessoa(ui, &c, 0);
    assert!(esperar(ui, |ui| c.lblNomePessoa.visible(ui)));
    assert!(c.lblSemSipPessoa.visible(ui));
    assert!(!c.scrRamal.visible(ui));
    deixar_andar(ui);
    assert!(
        servidor.ramais_pedidos().is_empty(),
        "sem a `sip`, o ramal não é pedido"
    );

    // A aba que sai leva o form (e as senhas digitadas) junto.
    let conf = configuracoes::aberto(ui).expect("as Configurações");
    clicar(ui, conf.btnGrupoConta.id);
    assert!(usuarios::embutido(ui, conf.pnlUsuariosEmbutido.id).is_none());
    assert!(!ui.contains(c.form.id), "o frmUsuarios saiu");
}

// --- As fotos ---

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

fn gravar(h: &mut aylis::headless::Headless, nome: &str) {
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(pasta_das_fotos().join(nome), png).expect("a foto gravada");
}

/// A aba Pessoas › Usuários: a lista com a pessoa aberta e o ramal, o "Novo usuário" e o aviso de
/// um ramal recusado. Não roda com os outros:
/// `cargo test -p conversa --test usuarios fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_pessoas() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, app) = o_app(&rt, &servidor, pasta.path());
    let mut h = app.headless();
    let janela = h.ui.find_path("frmPrincipal").expect("form principal");
    let c = abrir_as_pessoas(&mut h.ui, janela);
    assert!(esperar(&mut h.ui, |ui| carregou(ui, &c)));
    gravar(&mut h, "pessoas.png");
    abrir_a_pessoa(&mut h.ui, &c, 0);
    assert!(esperar(&mut h.ui, |ui| ramal_carregado(ui, &c)));
    gravar(&mut h, "pessoas-ramal.png");
    digitar(&mut h.ui, c.edtDominioRamal, "pbx teste");
    clicar(&mut h.ui, c.btnSalvarRamal.id);
    assert!(esperar(&mut h.ui, |ui| aviso_do_ramal(ui, &c).is_some()));
    gravar(&mut h, "pessoas-ramal-recusado.png");
    clicar(&mut h.ui, c.btnNovoUsuario.id);
    assert!(esperar(&mut h.ui, |ui| c.pnlNovoUsuario.visible(ui)));
    gravar(&mut h, "pessoas-novo-usuario.png");
    clicar(&mut h.ui, c.swtBotNovo.id);
    gravar(&mut h, "pessoas-novo-bot.png");
}

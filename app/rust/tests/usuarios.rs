//! Teste da 8.18 e da 8.19 (`TODO.md`, FC-815, CFG-11; FC-817, SIP-06; W
//! `components/ConfiguracaoUsuarios.vue`, `ConfiguracaoAcessos.vue` e `ConfiguracaoSipUsuario.vue`):
//! o "Novo usuário" e a telefonia de cada pessoa na aba Pessoas › Usuários das Configurações, a
//! mesma tela da lista com as permissões (o `frmAcessos`, cujo teste é o `sistema_e_acessos.rs`),
//! sem janela de verdade, com o banco em memória, o socket falso e um servidor falso (nenhuma conta
//! de verdade muda).
//!
//! - abrir a pessoa na lista lê o ramal dela (`GET /sip/usuario?usuario_id=`) e o mostra no painel
//!   fixo embaixo da lista, com o nome dela no título; as senhas nunca voltam à tela (o campo
//!   vazio, com "Salva (vazio mantém)"); fechar a pessoa tira o painel; o bot não tem telefonia
//!   (o `podeSip` do web); o "Atualizar" lê a lista de novo sem apagar o que foi digitado;
//! - o ramal que não passa na conferência do web não vai ao servidor; o que passa vai no `PUT`, e
//!   o campo da senha esvazia depois de salvo; "Excluir ramal" confirma antes;
//! - o "Novo usuário" só cria com tudo preenchido, manda o `PUT /usuario/novo` sem a lista de
//!   permissões, diz o que criou e lê a lista de novo; o bot pede a IA;
//! - sem a permissão `sip`, a telefonia da pessoa não aparece, e o ramal nem é pedido.
//!
//! As senhas fora do registro: `crates/conversa-dados/tests/pessoas_registro.rs`. Criar um usuário
//! e um bot de teste pelo desktop no servidor de desenvolvimento fica com o responsável (👤).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{Edit, FrmAcessosComponents, FrmConfirmacao, Memo};
use conversa::telas::configuracoes::acessos::ligacao as acessos;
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
/// As linhas da Ana aberta com a lista do `permissoes-uso.json`: a pessoa, os grupos e as caixas.
const COM_A_ANA_ABERTA: i64 = 8;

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

/// O servidor falso: as minhas permissões dadas; as pessoas da *fixture* (a Ana, 7, eu, e o bot,
/// 40); o ramal de quem está em `com_ramal` (o `PUT` cria, o `DELETE` apaga, como o banco do
/// servidor); o `PUT /usuario/novo` com a conta da *fixture*.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir(permissoes: &[&'static str], com_ramal: &[i64]) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let codigos = serde_json::to_string(permissoes).expect("json");
        let pessoas = fixtures::ler("permissoes-uso.json");
        let ramal = fixtures::ler("sip-usuario.json");
        let criado = fixtures::ler("usuario-novo.json");
        let com_ramal = Arc::new(Mutex::new(com_ramal.to_vec()));
        http.despachar(move |r| {
            let id = || r.parametro("usuario_id").and_then(|v| v.parse::<i64>().ok());
            match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &codigos)),
                ("GET", "/api/permissoes") => Some(RespostaFalsa::json(200, &pessoas)),
                ("GET", "/api/recursos") => Some(RespostaFalsa::json(200, "{}")),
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

    fn listas_pedidas(&self) -> usize {
        self.http.recebidas_em("GET", "/api/permissoes").len()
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
        base.set_size(1280.0, 900.0);
    }
    ui.process_posted();
    ui.update_layout();
    janela
}

/// O Ctrl+, abre as Configurações; o menu Pessoas abre a aba Usuários, com o `frmAcessos` e a lista
/// já lida.
fn abrir_as_pessoas(ui: &mut Ui, janela: ComponentId) -> FrmAcessosComponents {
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
    let pai = c.pnlAcessosEmbutido.id;
    assert!(
        esperar(ui, |ui| acessos::embutido(ui, pai).is_some()),
        "o frmAcessos entra"
    );
    let a = acessos::embutido(ui, pai).expect("o frmAcessos");
    assert!(
        esperar(ui, |ui| a.lstAcessos.visible(ui) && a.lstAcessos_row(ui, 1).is_some()),
        "a lista chega"
    );
    a
}

/// O clique na pessoa da linha `indice` (abre ou fecha).
fn tocar_na_pessoa(ui: &mut Ui, a: &FrmAcessosComponents, indice: usize) {
    let linha = a.lstAcessos_row(ui, indice).expect("a linha à mostra");
    assert!(ui.click(linha.pnlPessoaAcessos.id), "o clique na pessoa");
    ui.process_posted();
    ui.update_layout();
}

fn ramal_carregado(ui: &Ui, a: &FrmAcessosComponents) -> bool {
    a.pnlRamal.visible(ui) && a.scrRamal.visible(ui) && !a.lblCarregandoRamal.visible(ui)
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

fn aviso_do_ramal(ui: &Ui, a: &FrmAcessosComponents) -> Option<String> {
    a.pnlAvisoRamal.visible(ui).then(|| a.lblAvisoRamal.text(ui))
}

#[test]
fn a_pessoa_aberta_mostra_o_ramal_embaixo_da_lista_sem_as_senhas() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"], &[EU]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let a = abrir_as_pessoas(ui, janela);
    assert!(!a.pnlRamal.visible(ui), "nenhuma aberta, nenhuma telefonia");
    assert!(servidor.ramais_pedidos().is_empty());

    // A Ana aberta: as permissões dela na lista e a telefonia no painel de baixo, com o nome.
    tocar_na_pessoa(ui, &a, 0);
    assert!(esperar(ui, |ui| ramal_carregado(ui, &a)), "o ramal da Ana chega");
    assert_eq!(a.lstAcessos.item_count(ui), COM_A_ANA_ABERTA, "o painel dela na lista");
    assert_eq!(servidor.ramais_pedidos(), [Some(EU.to_string())]);
    assert_eq!(a.lblTituloRamal.text(ui), "Telefonia de Ana Souza");
    assert_eq!(a.edtRamal.text(ui), "1001");
    assert_eq!(a.edtDominioRamal.text(ui), "pbx.test");
    assert_eq!(a.edtServidorTurn.text(ui), "turns:pbx.test:443");
    // As senhas nunca voltam: os campos vazios, com a dica de que há uma salva.
    assert_eq!(a.edtSenhaRamal.text(ui), "");
    assert_eq!(a.edtSenhaTurn.text(ui), "");
    assert_eq!(a.edtSenhaRamal.placeholder(ui), "Salva (vazio mantém)");
    assert_eq!(a.edtSenhaTurn.placeholder(ui), "Salva (vazio mantém)");
    assert_eq!(a.btnSalvarRamal.text(ui), "Salvar ramal");
    assert!(a.btnExcluirRamal.visible(ui));
    assert!(a.swtRamalAtivo.checked(ui));

    // O "Atualizar" lê a lista de novo; a telefonia fica, com o que foi digitado.
    digitar(ui, a.edtExibicaoRamal, "Ana do suporte");
    clicar(ui, a.btnAtualizarUsuarios.id);
    assert!(esperar(ui, |_| servidor.listas_pedidas() == 2), "a lista lida de novo");
    deixar_andar(ui);
    assert!(a.pnlRamal.visible(ui));
    assert_eq!(a.edtExibicaoRamal.text(ui), "Ana do suporte", "o digitado fica");
    assert_eq!(servidor.ramais_pedidos().len(), 1, "o ramal não é lido de novo");

    // Fechar a Ana tira a telefonia; o bot aberto não tem (o `podeSip` do web).
    tocar_na_pessoa(ui, &a, 0);
    assert!(esperar(ui, |ui| a.lstAcessos.item_count(ui) == 2));
    assert!(!a.pnlRamal.visible(ui), "fechada, sem a telefonia");
    tocar_na_pessoa(ui, &a, 1);
    assert!(esperar(ui, |ui| a.lstAcessos.item_count(ui) > 2), "o bot aberto");
    deixar_andar(ui);
    assert!(!a.pnlRamal.visible(ui), "o bot não tem telefonia");
    assert_eq!(servidor.ramais_pedidos(), [Some(EU.to_string())], "nem é pedida");
}

#[test]
fn o_ramal_com_problema_nao_vai_e_o_salvo_esvazia_a_senha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"], &[]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let a = abrir_as_pessoas(ui, janela);
    tocar_na_pessoa(ui, &a, 0);
    assert!(esperar(ui, |ui| ramal_carregado(ui, &a)));

    // Sem ramal: "Criar ramal", os campos vazios e sem "Excluir".
    assert_eq!(a.btnSalvarRamal.text(ui), "Criar ramal");
    assert!(!a.btnExcluirRamal.visible(ui));
    assert_eq!(a.edtRamal.text(ui), "");
    assert_eq!(a.edtSenhaRamal.placeholder(ui), "Senha do ramal");

    // O ramal com espaço: a mensagem do servidor, e nada vai.
    digitar(ui, a.edtRamal, "10 01");
    digitar(ui, a.edtDominioRamal, "pbx.test");
    digitar(ui, a.edtWsRamal, "wss://pbx.test:8089/ws");
    clicar(ui, a.btnSalvarRamal.id);
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &a).is_some()));
    assert_eq!(
        aviso_do_ramal(ui, &a).as_deref(),
        Some("Ramal inválido: informe só o número ou nome do ramal, sem espaços.")
    );
    // O ramal novo sem a senha também não vai.
    digitar(ui, a.edtRamal, "1001");
    clicar(ui, a.btnSalvarRamal.id);
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &a).as_deref()
        == Some("Informe a senha do ramal.")));
    deixar_andar(ui);
    assert!(
        servidor.corpos("PUT", "/api/sip/usuario").is_empty(),
        "nada foi ao servidor"
    );

    // Com a senha: vai, com os opcionais vazios nulos, e a senha some do campo depois.
    digitar(ui, a.edtSenhaRamal, "senha-nova-do-ramal");
    clicar(ui, a.btnSalvarRamal.id);
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &a).as_deref() == Some("Ramal salvo.")));
    assert_eq!(
        servidor.corpos("PUT", "/api/sip/usuario"),
        [serde_json::json!({
            "usuario_id": EU, "sip_user": "1001", "sip_password": "senha-nova-do-ramal", "domain": "pbx.test",
            "ws_server": "wss://pbx.test:8089/ws", "auth_user": null, "display_name": null,
            "turn_server": null, "turn_user": null, "turn_password": null, "ativo": true
        })]
    );
    assert_eq!(a.edtSenhaRamal.text(ui), "", "a senha não fica no campo");
    assert_eq!(a.edtSenhaRamal.placeholder(ui), "Salva (vazio mantém)");
    assert_eq!(a.btnSalvarRamal.text(ui), "Salvar ramal");
    assert!(a.btnExcluirRamal.visible(ui), "agora há o que excluir");
}

#[test]
fn excluir_o_ramal_confirma_antes() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"], &[EU]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let a = abrir_as_pessoas(ui, janela);
    tocar_na_pessoa(ui, &a, 0);
    assert!(esperar(ui, |ui| ramal_carregado(ui, &a)));

    clicar(ui, a.btnExcluirRamal.id);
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
    assert!(esperar(ui, |ui| aviso_do_ramal(ui, &a).as_deref() == Some("Ramal excluído.")));
    assert_eq!(servidor.http.recebidas_em("DELETE", "/api/sip/usuario").len(), 1);
    assert_eq!(a.edtRamal.text(ui), "", "os campos voltam vazios");
    assert_eq!(a.btnSalvarRamal.text(ui), "Criar ramal");
    assert!(!a.btnExcluirRamal.visible(ui));
}

#[test]
fn o_novo_usuario_so_cria_completo_e_le_a_lista_de_novo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes"], &[]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let a = abrir_as_pessoas(ui, janela);
    assert_eq!(servidor.listas_pedidas(), 1);
    assert!(a.btnNovoUsuario.visible(ui) && !a.pnlNovoUsuario.visible(ui));

    // O formulário em cima da lista, que continua à mostra.
    clicar(ui, a.btnNovoUsuario.id);
    assert!(esperar(ui, |ui| a.pnlNovoUsuario.visible(ui)));
    assert!(!a.btnNovoUsuario.visible(ui));
    assert!(a.lstAcessos.visible(ui), "a lista embaixo");
    assert!(!a.btnCriarUsuario.enabled(ui), "vazio, o Criar fica travado");
    digitar(ui, a.edtNomeNovo, "Carla Dias");
    digitar(ui, a.edtLoginNovo, "carla");
    digitar(ui, a.edtEmailNovo, "carla@exemplo.test");
    digitar(ui, a.edtSenhaNovo, "123");
    assert!(!a.btnCriarUsuario.enabled(ui), "a senha curta");
    digitar(ui, a.edtSenhaNovo, "1234");
    assert!(a.btnCriarUsuario.enabled(ui), "completo");

    // O bot pede as instruções e a IA (desligada no servidor falso): o aviso do web.
    clicar(ui, a.swtBotNovo.id);
    assert!(a.lytInstrucoesNovo.visible(ui) && !a.lytContaNovo.visible(ui));
    digitar_no_memo(ui, a.memInstrucoesNovo, "Responde com educação.");
    assert!(a.lblSemIaNovo.visible(ui), "a IA desligada");
    assert!(!a.btnCriarUsuario.enabled(ui));
    clicar(ui, a.swtBotNovo.id);
    assert!(a.btnCriarUsuario.enabled(ui), "a pessoa de novo, completa");

    clicar(ui, a.btnCriarUsuario.id);
    assert!(
        esperar(ui, |ui| a.pnlAvisoAcessos.visible(ui)
            && a.lblAvisoAcessos.text(ui) == "Conta de Carla Dias criada (login carla)."),
        "o aviso do que foi criado"
    );
    assert_eq!(ui.color_name(a.pnlAvisoAcessos.id, "fill"), Some("success_soft"));
    assert_eq!(
        servidor.corpos("PUT", "/api/usuario/novo"),
        [serde_json::json!({
            "nome": "Carla Dias", "login": "carla", "email": "carla@exemplo.test", "senha": "1234"
        })],
        "sem a lista de permissões: o padrão do servidor"
    );
    assert!(!a.pnlNovoUsuario.visible(ui), "o formulário fecha");
    assert!(esperar(ui, |_| servidor.listas_pedidas() == 2), "a lista lê de novo");

    // Abrir de novo vem vazio, e o aviso sai.
    clicar(ui, a.btnNovoUsuario.id);
    assert!(esperar(ui, |ui| a.pnlNovoUsuario.visible(ui)));
    assert_eq!(a.edtSenhaNovo.text(ui), "", "a senha não fica");
    assert_eq!(a.edtNomeNovo.text(ui), "");
    assert!(!a.pnlAvisoAcessos.visible(ui));
}

#[test]
fn sem_a_permissao_sip_a_telefonia_da_pessoa_nao_aparece() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes"], &[EU]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let a = abrir_as_pessoas(ui, janela);
    tocar_na_pessoa(ui, &a, 0);
    assert!(esperar(ui, |ui| a.lstAcessos.item_count(ui) == COM_A_ANA_ABERTA));
    deixar_andar(ui);
    assert!(!a.pnlRamal.visible(ui));
    assert!(
        servidor.ramais_pedidos().is_empty(),
        "sem a `sip`, o ramal não é pedido"
    );

    // A aba que sai leva o form (e as senhas digitadas) junto.
    let conf = configuracoes::aberto(ui).expect("as Configurações");
    clicar(ui, conf.btnGrupoConta.id);
    assert!(acessos::embutido(ui, conf.pnlAcessosEmbutido.id).is_none());
    assert!(!ui.contains(a.form.id), "o frmAcessos saiu");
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

/// A aba Pessoas › Usuários: o "Novo usuário" aberto (pessoa e bot), a pessoa aberta com o ramal e
/// o aviso de um ramal recusado. Não roda com os outros:
/// `cargo test -p conversa --test usuarios fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_pessoas() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["permissoes", "sip"], &[EU]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, app) = o_app(&rt, &servidor, pasta.path());
    let mut h = app.headless();
    let janela = h.ui.find_path("frmPrincipal").expect("form principal");
    let a = abrir_as_pessoas(&mut h.ui, janela);
    gravar(&mut h, "pessoas.png");
    clicar(&mut h.ui, a.btnNovoUsuario.id);
    assert!(esperar(&mut h.ui, |ui| a.pnlNovoUsuario.visible(ui)));
    gravar(&mut h, "pessoas-novo-usuario.png");
    clicar(&mut h.ui, a.swtBotNovo.id);
    gravar(&mut h, "pessoas-novo-bot.png");
    clicar(&mut h.ui, a.btnCancelarNovo.id);
    tocar_na_pessoa(&mut h.ui, &a, 0);
    assert!(esperar(&mut h.ui, |ui| ramal_carregado(ui, &a)));
    gravar(&mut h, "pessoas-ramal.png");
    digitar(&mut h.ui, a.edtDominioRamal, "pbx teste");
    clicar(&mut h.ui, a.btnSalvarRamal.id);
    assert!(esperar(&mut h.ui, |ui| aviso_do_ramal(ui, &a).is_some()));
    gravar(&mut h, "pessoas-ramal-recusado.png");
}

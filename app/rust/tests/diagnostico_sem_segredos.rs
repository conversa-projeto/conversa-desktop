//! Teste da 8.3 (`TODO.md`, FC-953 a parte P1, FC-958): o "Copiar diagnóstico" de uma sessão com
//! login e mensagens não leva token, senha nem conteúdo. Num binário só dele, com um teste só: o
//! registro do app é o assinante do `tracing` do processo inteiro (o `set_global_default`), como
//! no `main`, e grava numa pasta do teste. Sem janela de verdade, com o banco em memória, o socket
//! falso, um servidor falso e a área de transferência falsa (nada vai à do Windows).
//!
//! - o login (a senha e o token do `login.json`), a lista e as mensagens de uma conversa aberta
//!   (com um texto que só existe nelas) passam pelo registro de verdade do núcleo;
//! - a senha trocada na aba Conta › Perfil (8.7: a atual e a nova no `POST /alterar-senha`) passa
//!   pelo registro de verdade do núcleo e do app;
//! - uma linha que escapasse da redação (gravada crua, de propósito: o token num `Authorization`,
//!   a senha num JSON, o token solto) também não sai: o diagnóstico passa pelo `Sigilo`;
//! - o diagnóstico copiado tem o cabeçalho e as entradas, e nenhum dos segredos (nem a senha nova).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::Ui;
use aylis::core::platform::ClipboardService;
use conversa::generated::{FrmConfiguracoesComponents, FrmPerfilComponents, FrmRegistroDoAppComponents, Label};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::configuracoes::perfil::ligacao as perfil;
use conversa::telas::configuracoes::registro::ligacao as registro_da_tela;
use conversa::telas::principal::Secao;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_registro::{ArquivosDoRegistro, Registro, Sigilo};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use tracing_subscriber::layer::SubscriberExt;

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-diagnostico";
/// A senha nova da troca no Perfil (de mentira).
const SENHA_NOVA: &str = "troca-feita-no-perfil-do-diagnostico";
/// O texto que só existe nas mensagens da conversa.
const CONTEUDO: &str = "Combinado: a reunião secreta fica para quinta às nove";
const DIRETA: i64 = 42;
const EU: i64 = 7;
const BRUNO: i64 = 8;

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

/// A área de transferência de mentira: guarda o último texto copiado.
struct AreaFalsa(Rc<RefCell<Option<String>>>);

impl ClipboardService for AreaFalsa {
    fn get_text(&mut self) -> Option<String> {
        self.0.borrow().clone()
    }

    fn set_text(&mut self, text: &str) {
        *self.0.borrow_mut() = Some(text.to_owned());
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

fn mensagem(id: i64, remetente_id: i64, conteudo: &str) -> serde_json::Value {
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
    })
}

async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let mensagens = serde_json::json!([
        mensagem(300, BRUNO, CONTEUDO),
        mensagem(301, EU, &format!("{CONTEUDO}, então.")),
    ])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens))
        }
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/usuario/espaco") => Some(RespostaFalsa::json(200, &fixtures::ler("espaco.json"))),
        ("POST", "/api/alterar-senha") => Some(RespostaFalsa::json(200, "{}")),
        _ => sincronizacao_vazia(r),
    });
    http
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

fn token() -> String {
    let login: serde_json::Value = serde_json::from_str(&fixtures::ler("login.json")).expect("o login.json");
    login["token"].as_str().expect("o token do login.json").to_owned()
}

/// O registro do app numa pasta do teste, como assinante do processo (o do `main`).
fn ligar_o_registro(pasta: &Path) -> Registro {
    let registro =
        Registro::novo(ArquivosDoRegistro::do_sistema(pasta.to_path_buf()), Sigilo::new()).expect("o registro");
    let assinante = tracing_subscriber::registry().with(registro.camada(false));
    tracing::subscriber::set_global_default(assinante).expect("o único assinante deste binário");
    registro
}

#[test]
fn o_diagnostico_copiado_de_uma_sessao_com_login_e_mensagens_nao_tem_token_senha_nem_conteudo() {
    let pasta = tempfile::tempdir().expect("pasta");
    let registro = ligar_o_registro(&pasta.path().join("registro"));
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            registro: Some(registro.clone()),
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(
                pasta.path().join("sessao.dat"),
                CifradorFalso,
            ))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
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

    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let area = Rc::new(RefCell::new(None));
    ui.services_mut().clipboard = Some(Box::new(AreaFalsa(Rc::clone(&area))));
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();

    // As mensagens da direta, na tela (o núcleo as leu e as guardou).
    chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2),
        "as duas mensagens"
    );

    // Linhas que escapassem da redação, gravadas cruas no arquivo (sem a redação da gravação).
    let token = token();
    let momento = "2026-11-15 10:00:00.000 -04:00";
    registro.anotar(format!("{momento} W/rede [tokio] Authorization: Bearer {token}"));
    registro.anotar(format!(
        r#"{momento} E/sessao [tokio] corpo {{"login":"ana.souza","senha":"{SENHA}"}}"#
    ));
    registro.anotar(format!("{momento} I/sessao [tokio] o token {token} venceu"));
    // E o que passa pelo `tracing` com o texto num campo (a camada esconde) ou o token na mensagem
    // (o `Sigilo` da sessão o conhece).
    tracing::info!(texto = CONTEUDO, "uma mensagem chegou");
    tracing::warn!("o servidor recusou o token {token}");

    // A senha trocada na aba Conta › Perfil (a primeira das Configurações).
    conversa::telas::principal::ligacao::mostrar_secao(ui, Secao::Configuracoes);
    let cfg: FrmConfiguracoesComponents = configuracoes::aberto(ui).expect("as Configurações");
    let p: FrmPerfilComponents = perfil::embutido(ui, cfg.pnlPerfilEmbutido.id).expect("o Perfil na aba");
    p.edtSenhaAtual.set_text(ui, SENHA);
    p.edtNovaSenha.set_text(ui, SENHA_NOVA);
    p.edtConfirmarSenha.set_text(ui, SENHA_NOVA);
    assert!(ui.click(p.btnSalvarSenha.id));
    assert!(
        esperar(ui, |ui| p.lblAvisoSenha.text(ui) == "Senha alterada com sucesso."),
        "a senha trocada: {}",
        p.lblAvisoSenha.text(ui)
    );
    assert_eq!(http.recebidas_em("POST", "/api/alterar-senha").len(), 1);

    // As Configurações › Registro do app: o diagnóstico na área.
    assert!(ui.click(cfg.btnGrupoRegistro.id));
    ui.process_posted();
    let r: FrmRegistroDoAppComponents =
        registro_da_tela::embutido(ui, cfg.pnlRegistroEmbutido.id).expect("o registro na aba");
    assert!(
        esperar(ui, |ui| r.lstRegistro.item_count(ui) > 3),
        "as entradas do registro à mostra"
    );
    assert!(ui.click(r.btnCopiarDiagnostico.id));
    ui.process_posted();
    let copiado = area.borrow().clone().expect("o diagnóstico copiado");
    assert_eq!(r.lblAvisoRegistro.text(ui), "O diagnóstico foi copiado.");

    assert!(copiado.starts_with("Diagnóstico do Conversa\n"), "{copiado}");
    assert!(copiado.contains("Servidor: http://127.0.0.1:"), "{copiado}");
    // A chave sensível esconde o valor inteiro (o `Bearer` e o token).
    assert!(copiado.contains("W rede [tokio] Authorization: ***"), "{copiado}");
    assert!(copiado.contains(r#""senha":"***""#), "{copiado}");
    assert!(copiado.contains("o token *** venceu"), "{copiado}");
    assert!(copiado.contains("uma mensagem chegou"), "{copiado}");
    for (nome, segredo) in [
        ("o token", token.as_str()),
        ("a senha", SENHA),
        ("a senha nova", SENHA_NOVA),
        ("o conteúdo", CONTEUDO),
    ] {
        assert!(!copiado.contains(segredo), "{nome} no diagnóstico:\n{copiado}");
    }
    // Nem o começo do token (a assinatura cortada, um pedaço).
    let pedaco = &token[..24];
    assert!(
        !copiado.contains(pedaco),
        "um pedaço do token no diagnóstico:\n{copiado}"
    );
    // A lista da aba também não mostra os segredos.
    let quantas = usize::try_from(r.lstRegistro.item_count(ui)).unwrap_or_default();
    for i in 0..quantas {
        let Some(linha) = VirtualList::item(ui, r.lstRegistro.id, i) else {
            continue;
        };
        let texto = ui
            .find_in(linha, "lblEntradaRegistro")
            .map(|id| Label { id }.text(ui))
            .unwrap_or_default();
        for segredo in [token.as_str(), SENHA, SENHA_NOVA, CONTEUDO, pedaco] {
            assert!(!texto.contains(segredo), "um segredo na lista: {texto}");
        }
    }
}

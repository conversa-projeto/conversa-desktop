//! Teste da 2.20 (`TODO.md`, FC-814, GER-09; W `auth.pode`, K `PermissoesDeUsoLocal`): a tela
//! esconde o que a pessoa não pode, com a janela de verdade do app, sem janela do Windows, com o
//! banco em memória e o servidor falso (nada sai da máquina).
//!
//! A ação desta etapa que pede permissão é o "Novo grupo" (`grupo`; o anexo é da Etapa 4):
//! - sem a `grupo`, o botão some; a janela que volta a aparecer lê de novo, e com ela o botão
//!   volta;
//! - o 403 do "Criar grupo" forçado (a mensagem do servidor) está no `criar_grupo.rs`.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::Ui;
use conversa::generated::{FrmConversas, FrmConversasComponents, FrmPrincipal};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-das-permissoes";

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

/// As permissões que o servidor falso devolve no `GET /usuario/permissoes`.
type Codigos = Arc<Mutex<Vec<&'static str>>>;

async fn servidor(codigos: &Codigos) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let codigos = Arc::clone(codigos);
    let conversas = fixtures::ler("conversas-casos.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
        ("GET", "/api/usuario/permissoes") => {
            let lista = codigos.lock().unwrap_or_else(PoisonError::into_inner).clone();
            Some(RespostaFalsa::json(200, &serde_json::to_string(&lista).expect("json")))
        }
        _ => sincronizacao_vazia(r),
    });
    http
}

fn nucleo_na_conta(rt: &tokio::runtime::Runtime, pasta: &Path, http: &ServidorHttpFalso) -> Nucleo {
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
            ler_as_permissoes: true,
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    nucleo
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A lista embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

fn com_o_novo_grupo(ui: &Ui) -> Option<bool> {
    lista(ui).map(|c| c.btnNovoGrupo.visible(ui))
}

#[test]
fn sem_a_permissao_de_criar_grupos_o_novo_grupo_some_e_volta_com_ela() {
    let rt = runtime();
    let codigos: Codigos = Arc::new(Mutex::new(vec![codigo::REAGIR, codigo::RESPONDER]));
    let http = rt.block_on(servidor(&codigos));
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");

    assert!(
        esperar(ui, |ui| com_o_novo_grupo(ui) == Some(false)),
        "sem a permissão, o Novo grupo ficou: {:?}",
        com_o_novo_grupo(ui)
    );

    // O administrador libera; a janela escondida que volta lê de novo.
    codigos
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(codigo::GRUPO);
    nucleo.definir_janela_visivel(false);
    nucleo.definir_janela_visivel(true);
    assert!(
        esperar(ui, |ui| com_o_novo_grupo(ui) == Some(true)),
        "com a permissão, o Novo grupo não voltou"
    );
}

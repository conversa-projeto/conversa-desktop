//! Teste da 8.16 (`TODO.md`, FC-810, CFG-09; ≈ K `PrivacidadeViewModelTest.kt`; W
//! `components/ConfiguracaoPrivacidade.vue`): a aba Conta › Privacidade das Configurações, sem
//! janela de verdade, com o banco em memória, o socket falso e um servidor falso (nenhuma conta de
//! verdade muda).
//!
//! - a aba lê as três chaves do servidor (o "Carregando..." até a resposta) e as mostra; pôr o
//!   valor nas chaves pelo código não manda nada;
//! - tocar uma chave manda o `PATCH /usuario` só com ela; "Aparecer offline" trava as outras duas,
//!   e desligá-lo as solta; enquanto o pedido vai, as três esperam;
//! - o servidor que recusa: a chave volta e o erro dele aparece;
//! - sem a permissão `privacidade`, as três travam, com o aviso do web (e o clique pelo código
//!   numa chave travada volta, sem mandar nada);
//! - sair da aba (ou da seção) e voltar lê de novo.
//!
//! O web vendo o desktop offline, com uma conta de teste, fica com o responsável (👤).

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, ControlState, Key, KeyEvent, Ui};
use conversa::generated::{FrmConfiguracoesComponents, Switch};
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
const SENHA: &str = "senha-do-teste-da-privacidade";
const EU: i64 = 7;
const SEM_PERMISSAO: &str = "Você não tem permissão para: mudar a privacidade.";
const STATUS: &str = "Os contatos veem você ativo com o Conversa aberto e em uso, ausente quando ele está \
                      escondido ou parado há 30 segundos. Valem para todos os seus aparelhos e mudam na hora.";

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

/// O servidor falso: as permissões dadas, a privacidade da *fixture* (o visto escondido) que o
/// `PATCH /usuario` muda, como o banco do servidor. Com `recusar`, o `PATCH` volta 403; com
/// `lento`, a leitura e o `PATCH` demoram.
struct Servidor {
    http: ServidorHttpFalso,
    recusar: Arc<AtomicBool>,
    lento: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir(permissoes: &[&'static str]) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let recusar = Arc::new(AtomicBool::new(false));
        let lento = Arc::new(AtomicBool::new(false));
        let codigos = serde_json::to_string(permissoes).expect("json");
        let privacidade: serde_json::Value =
            serde_json::from_str(&fixtures::ler("privacidade.json")).expect("a fixture da privacidade");
        let privacidade = Mutex::new(privacidade);
        let linha = fixtures::ler("usuario.json");
        http.despachar({
            let (recusar, lento) = (Arc::clone(&recusar), Arc::clone(&lento));
            move |r| {
                let devagar = |resposta: RespostaFalsa| {
                    if lento.load(Ordering::SeqCst) {
                        resposta.com_atraso(Duration::from_millis(600))
                    } else {
                        resposta
                    }
                };
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &codigos)),
                    ("GET", "/api/usuario/privacidade") => {
                        let atual = privacidade.lock().expect("a privacidade").to_string();
                        Some(devagar(RespostaFalsa::json(200, &atual)))
                    }
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("PATCH", "/api/usuario") => {
                        if recusar.load(Ordering::SeqCst) {
                            return Some(devagar(RespostaFalsa::json(
                                403,
                                &serde_json::json!({ "error": SEM_PERMISSAO }).to_string(),
                            )));
                        }
                        let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                        let mut atual = privacidade.lock().expect("a privacidade");
                        for chave in ["mostrar_visto_em", "mostrar_na_conversa", "aparecer_offline"] {
                            if let Some(valor) = corpo.get(chave) {
                                atual[chave] = valor.clone();
                            }
                        }
                        Some(devagar(RespostaFalsa::json(200, &linha)))
                    }
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, recusar, lento }
    }

    /// Os `PATCH /usuario`, na ordem, com o corpo.
    fn mudancas(&self) -> Vec<String> {
        self.http
            .recebidas_em("PATCH", "/api/usuario")
            .into_iter()
            .map(|r| r.corpo_texto().unwrap_or_default().to_owned())
            .collect()
    }

    fn leituras(&self) -> usize {
        self.http.recebidas_em("GET", "/api/usuario/privacidade").len()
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
        base.set_size(1100.0, 760.0);
    }
    ui.process_posted();
    ui.update_layout();
    janela
}

/// O Ctrl+, abre as Configurações (no Perfil); a sub-aba Privacidade.
fn abrir_a_privacidade(ui: &mut Ui, janela: ComponentId) -> FrmConfiguracoesComponents {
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
    assert!(ui.click(c.btnAbaPrivacidade.id), "a sub-aba Privacidade");
    ui.process_posted();
    ui.update_layout();
    assert!(c.lytAbaPrivacidade.visible(ui), "a aba Privacidade à mostra");
    c
}

/// As três chaves, na ordem da tela.
fn chaves(c: &FrmConfiguracoesComponents) -> [Switch; 3] {
    [c.swtAparecerOffline, c.swtMostrarVisto, c.swtMostrarNaConversa]
}

/// As chaves como a pessoa vê: ligada (`true`) e se deixa mudar.
fn como_estao(ui: &Ui, c: &FrmConfiguracoesComponents) -> [(bool, bool); 3] {
    chaves(c).map(|chave| (chave.checked(ui), chave.enabled(ui)))
}

fn carregou(ui: &Ui, c: &FrmConfiguracoesComponents) -> bool {
    c.lytChavesPrivacidade.visible(ui) && !c.lblCarregandoPrivacidade.visible(ui)
}

fn tocar(ui: &mut Ui, chave: Switch) {
    assert!(chave.visible(ui) && chave.enabled(ui), "a chave à mostra e solta");
    assert!(ui.click(chave.id), "o toque na chave");
    ui.process_posted();
    ui.update_layout();
}

fn erro(ui: &Ui, c: &FrmConfiguracoesComponents) -> Option<String> {
    c.lblErroPrivacidade.visible(ui).then(|| c.lblErroPrivacidade.text(ui))
}

#[test]
fn le_as_chaves_e_muda_so_a_tocada_e_o_offline_trava_as_outras() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["privacidade"]));
    servidor.lento.store(true, Ordering::SeqCst);
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_a_privacidade(ui, janela);

    // O texto do status com o do web e o "Carregando..." até a resposta.
    assert_eq!(c.lblTextoStatusPrivacidade.text(ui), STATUS);
    assert!(c.lblCarregandoPrivacidade.visible(ui), "Carregando...");
    assert!(!c.lytChavesPrivacidade.visible(ui));
    assert!(
        !c.lblSemPermissaoPrivacidade.visible(ui),
        "com a permissão, sem o aviso"
    );
    assert!(esperar(ui, |ui| carregou(ui, &c)), "a privacidade chega");
    servidor.lento.store(false, Ordering::SeqCst);

    // A da *fixture*: offline não, o visto escondido, a conversa à mostra; as três soltas. Pôr os
    // valores nas chaves não mandou nada.
    assert_eq!(como_estao(ui, &c), [(false, true), (false, true), (true, true)]);
    assert_eq!(servidor.leituras(), 1);
    deixar_andar(ui);
    assert!(
        servidor.mudancas().is_empty(),
        "o valor posto pelo código não vai ao servidor"
    );
    assert_eq!(erro(ui, &c), None);

    // "Mostrar o visto por último": só ela vai.
    tocar(ui, c.swtMostrarVisto);
    assert!(esperar(ui, |_| servidor.mudancas().len() == 1));
    assert_eq!(
        servidor.mudancas(),
        [format!(r#"{{"id":{EU},"mostrar_visto_em":true}}"#)]
    );
    assert!(
        esperar(ui, |ui| c.swtMostrarVisto.enabled(ui)),
        "a resposta solta as chaves"
    );
    assert_eq!(como_estao(ui, &c), [(false, true), (true, true), (true, true)]);

    // "Aparecer offline": ligado, as outras duas travam (e ficam como estão).
    servidor.lento.store(true, Ordering::SeqCst);
    tocar(ui, c.swtAparecerOffline);
    assert!(c.swtAparecerOffline.checked(ui), "vale na hora");
    assert!(
        chaves(&c).iter().all(|chave| !chave.enabled(ui)),
        "com o pedido indo, as três esperam"
    );
    servidor.lento.store(false, Ordering::SeqCst);
    assert!(esperar(ui, |ui| c.swtAparecerOffline.enabled(ui)));
    assert_eq!(como_estao(ui, &c), [(true, true), (true, false), (true, false)]);
    assert_eq!(
        servidor.mudancas()[1],
        format!(r#"{{"id":{EU},"aparecer_offline":true}}"#)
    );

    // Desligado, as outras soltam.
    tocar(ui, c.swtAparecerOffline);
    assert!(esperar(ui, |ui| c.swtMostrarVisto.enabled(ui)));
    assert_eq!(como_estao(ui, &c), [(false, true), (true, true), (true, true)]);
    tocar(ui, c.swtMostrarNaConversa);
    assert!(esperar(ui, |_| servidor.mudancas().len() == 4));
    assert_eq!(
        servidor.mudancas()[2..],
        [
            format!(r#"{{"id":{EU},"aparecer_offline":false}}"#),
            format!(r#"{{"id":{EU},"mostrar_na_conversa":false}}"#),
        ]
    );
    assert!(esperar(ui, |ui| c.swtMostrarNaConversa.enabled(ui)));
    assert_eq!(como_estao(ui, &c), [(false, true), (true, true), (false, true)]);
    deixar_andar(ui);
    assert_eq!(servidor.mudancas().len(), 4, "nada vai de novo com a resposta");
}

#[test]
fn o_servidor_que_recusa_volta_a_chave_e_mostra_o_erro() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["privacidade"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_a_privacidade(ui, janela);
    assert!(esperar(ui, |ui| carregou(ui, &c)));

    servidor.recusar.store(true, Ordering::SeqCst);
    tocar(ui, c.swtAparecerOffline);
    assert!(
        esperar(ui, |ui| erro(ui, &c).as_deref() == Some(SEM_PERMISSAO)),
        "o erro do servidor, como veio"
    );
    assert_eq!(
        como_estao(ui, &c),
        [(false, true), (false, true), (true, true)],
        "a chave voltou, e as outras soltas"
    );
    deixar_andar(ui);
    assert_eq!(servidor.mudancas().len(), 1, "a volta da chave não manda nada");

    // O próximo toque aceito tira o erro.
    servidor.recusar.store(false, Ordering::SeqCst);
    tocar(ui, c.swtMostrarVisto);
    assert!(esperar(ui, |ui| erro(ui, &c).is_none() && c.swtMostrarVisto.enabled(ui)));
    assert!(c.swtMostrarVisto.checked(ui));
}

#[test]
fn sem_a_permissao_as_chaves_travam_com_o_aviso_do_web() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["nome"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_a_privacidade(ui, janela);
    assert!(esperar(ui, |ui| carregou(ui, &c)));
    assert!(c.lblSemPermissaoPrivacidade.visible(ui));
    assert_eq!(
        c.lblSemPermissaoPrivacidade.text(ui),
        "Você não tem permissão para mudar a privacidade."
    );
    assert_eq!(
        como_estao(ui, &c),
        [(false, false), (false, false), (true, false)],
        "a pessoa vê, mas não muda"
    );
    // E vê que estão travadas: o Switch do Windows 11 não muda com o `enabled` (IR-83), e a
    // variante `chave` do tema do app apaga a travada (também a do "Iniciar com o Windows").
    for chave in chaves(&c).into_iter().chain([c.swtIniciarComOWindows]) {
        assert_eq!(ui.control(chave.id).map(|cb| cb.style()), Some("chave"));
    }
    let travada = ui.theme().resolve(
        &["Switch"],
        "chave",
        ControlState {
            disabled: true,
            ..ControlState::default()
        },
    );
    assert!(travada.opacity < 1.0, "a chave travada apagada");
    // O clique pelo código passa por cima do `enabled` (como o `Click` da VCL): a chave travada volta
    // e nada vai ao servidor.
    assert!(ui.click(c.swtAparecerOffline.id));
    ui.process_posted();
    ui.update_layout();
    assert!(
        esperar(ui, |ui| !c.swtAparecerOffline.checked(ui)),
        "a chave travada volta"
    );
    deixar_andar(ui);
    assert!(!c.swtAparecerOffline.checked(ui));
    assert!(servidor.mudancas().is_empty());
}

#[test]
fn sair_da_aba_ou_da_secao_e_voltar_le_de_novo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["privacidade"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_a_privacidade(ui, janela);
    assert!(esperar(ui, |ui| carregou(ui, &c)));
    assert_eq!(servidor.leituras(), 1);

    // Outro aparelho da conta mudou o visto: a volta à aba mostra o de agora.
    rt.block_on(async {
        let api = nucleo.api().clone();
        let pedido = conversa_rede::dto::AlterarUsuarioRequisicao {
            id: EU,
            mostrar_visto_em: Some(true),
            ..conversa_rede::dto::AlterarUsuarioRequisicao::default()
        };
        api.alterar_usuario(&pedido).await.expect("o outro aparelho");
    });
    assert!(ui.click(c.btnAbaPerfil.id));
    ui.process_posted();
    assert!(ui.click(c.btnAbaPrivacidade.id));
    assert!(esperar(ui, |ui| carregou(ui, &c) && c.swtMostrarVisto.checked(ui)));
    assert_eq!(servidor.leituras(), 2, "a aba que volta lê de novo");

    // A seção que sai e volta (o Chat da barra e o Ctrl+,): a aba de antes, lida de novo.
    let principal = conversa::generated::FrmPrincipal::components(ui).expect("a principal");
    assert!(ui.click(principal.btnChat.id));
    ui.process_posted();
    ui.update_layout();
    assert!(principal.btnChat.checked(ui), "a seção Chat à mostra");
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
    assert!(esperar(ui, |ui| c.lytAbaPrivacidade.visible(ui) && carregou(ui, &c)));
    assert!(
        esperar(ui, |_| servidor.leituras() == 3),
        "a seção que volta lê de novo"
    );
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
    // As transições do marcado (as chaves, o menu) andam com o relógio da janela sem tela.
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(pasta_das_fotos().join(nome), png).expect("a foto gravada");
}

/// A aba Privacidade com e sem o "Aparecer offline", e sem a permissão. Não roda com os outros:
/// `cargo test -p conversa --test privacidade fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_privacidade() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    let rt = runtime();
    for (permissoes, sufixo) in [(&["privacidade"][..], ""), (&["nome"][..], "-sem-permissao")] {
        let servidor = rt.block_on(Servidor::subir(permissoes));
        let pasta = tempfile::tempdir().expect("pasta");
        let (_nucleo, app) = o_app(&rt, &servidor, pasta.path());
        let mut h = app.headless();
        let janela = h.ui.find_path("frmPrincipal").expect("form principal");
        let c = abrir_a_privacidade(&mut h.ui, janela);
        assert!(esperar(&mut h.ui, |ui| carregou(ui, &c)));
        gravar(&mut h, &format!("privacidade{sufixo}.png"));
        if !sufixo.is_empty() {
            continue;
        }
        tocar(&mut h.ui, c.swtAparecerOffline);
        assert!(esperar(&mut h.ui, |ui| c.swtAparecerOffline.enabled(ui)));
        gravar(&mut h, "privacidade-offline.png");
        servidor.recusar.store(true, Ordering::SeqCst);
        tocar(&mut h.ui, c.swtAparecerOffline);
        assert!(esperar(&mut h.ui, |ui| erro(ui, &c).is_some()));
        gravar(&mut h, "privacidade-recusada.png");
    }
}

//! Teste da 8.8 (`TODO.md`, FC-803, AUT-10, AUT-11; W `components/UserInfoModal.vue` e
//! `utils/userProfile.ts`; K `core/ui` `PerfilUsuario.kt`): o perfil da outra pessoa, aberto pelo
//! avatar do cabeçalho da direta, sem janela de verdade, com o banco em memória e o servidor e o
//! socket falsos (nada sai da máquina: o "Ligar" vai ao servidor falso, e o toque é o
//! `LacoFalso`, que não toca nada):
//! - o avatar da direta abre a janela (modal), com o foco no ×: a inicial, o nome, o "E-mail", o
//!   "Telefone" ("Não informado" no terciário quando vazio) e o "Usuário desde" (`dd/mm/aaaa`);
//! - sem a data do cadastro, a linha "Usuário desde" some, e a janela encolhe;
//! - o "Ligar" fecha a janela e liga na direta (o `PUT /chamada/iniciar` com o outro e eu, como o
//!   "Chamada de voz" do cabeçalho); o "Ver anexos" fica escondido até a 8.15;
//! - com um bot, ou sem a permissão `chamada_audio`, nada de "Ligar";
//! - o Esc e o × fecham sem ligar; o fim da sessão fecha a janela com o chat.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Ui};
use conversa::componentes::avatar::AvatarConversa;
use conversa::generated::{FrmChatComponents, FrmPerfilUsuarioComponents};
use conversa::telas::chamada::usar_o_gerenciador;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::perfil_usuario::ligacao as perfil;
use conversa_banco::Banco;
use conversa_chamada::{GerenciadorChamadas, MidiaAusente, ToqueDoComputador};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::LacoFalso;
use conversa_modelo::RelogioDoSistema;
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-do-perfil-de-outro";
/// A direta com o Bruno e o grupo "Projeto" da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const INICIAR: &str = "/api/chamada/iniciar";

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

/// Como o Bruno (8, o da direta 42) está nos contatos.
#[derive(Clone, Copy)]
struct Bruno {
    /// Bot de IA: nunca atende.
    bot: bool,
    /// Com o `criado_em` ("Usuário desde"); sem ele, um contato antigo.
    com_data: bool,
}

const BRUNO_COMUM: Bruno = Bruno {
    bot: false,
    com_data: true,
};

/// Os contatos do servidor: eu, o Bruno com o e-mail, o telefone vazio e, se for o caso, a data
/// do cadastro (ao meio-dia em UTC: o mesmo dia em qualquer fuso do Brasil), e mais uma pessoa.
fn contatos(bruno: Bruno) -> String {
    let criado_em = if bruno.com_data {
        r#","criado_em":"2025-03-15T12:00:00.000Z""#
    } else {
        ""
    };
    format!(
        r#"[
            {{"id":7,"nome":"Ana Souza","login":"ana.souza","email":"ana@exemplo.test"}},
            {{"id":8,"nome":"Bruno Lima","login":"bruno","email":"bruno@exemplo.test","telefone":"","bot":{}{criado_em}}},
            {{"id":9,"nome":"Conceição Dias","login":"conceicao"}}
        ]"#,
        bruno.bot
    )
}

/// O servidor falso: a lista da *fixture*, os contatos, as permissões de uso e as rotas da chamada
/// (o `iniciar` devolve a chamada 10 da *fixture*). O resto da ressincronização volta vazio.
async fn subir_o_servidor(bruno: Bruno, permissoes: &[&str]) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let contatos = contatos(bruno);
    let permissoes = serde_json::to_string(permissoes).expect("as permissões");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, &contatos)),
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &permissoes)),
        ("PUT", INICIAR) => Some(RespostaFalsa::json(200, &fixtures::ler("chamada-iniciada.json"))),
        ("GET", "/api/chamada/dados") => Some(RespostaFalsa::json(200, &fixtures::ler("chamada-iniciada.json"))),
        ("POST", caminho) if caminho.starts_with("/api/chamada/") => {
            Some(RespostaFalsa::json(200, &fixtures::ler("chamada-acao.json")))
        }
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com o banco em memória, o servidor e o socket falsos, as permissões de uso do
/// servidor e a sessão da Ana (7), com a lista, os contatos e as permissões já chegados.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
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
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    let inicio = Instant::now();
    while !(nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA)
        && nucleo.contatos().is_some_and(|c| c.outros().len() >= 2)
        && nucleo.permissoes().de_uso().atual().carregou())
    {
        assert!(inicio.elapsed() < PRAZO, "a direta, os contatos e as permissões");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o servidor, o socket e o gerenciador ficam vivos até o fim).
struct Cenario {
    rt: tokio::runtime::Runtime,
    servidor: ServidorHttpFalso,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

fn cenario_com(bruno: Bruno, permissoes: &[&str]) -> Cenario {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(subir_o_servidor(bruno, permissoes));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    Cenario {
        rt,
        servidor,
        _socket: socket,
        _pasta: pasta,
        nucleo,
    }
}

/// O cenário de sempre: o Bruno comum e as permissões de ligar.
fn cenario() -> Cenario {
    cenario_com(BRUNO_COMUM, &[codigo::CHAMADA_AUDIO, codigo::CHAMADA_VIDEO])
}

/// O gerenciador de chamadas do app com o toque sobre o `LacoFalso` (nada toca) e sem mídia
/// (nada abre o microfone nem a câmera), como no `iniciar_chamada.rs`.
fn ligar_o_gerenciador(ui: &mut Ui, nucleo: &Nucleo) -> GerenciadorChamadas {
    let laco = LacoFalso::default();
    let toque = ToqueDoComputador::novo(Arc::new(laco), None, Some(nucleo.nao_perturbe().clone()));
    usar_o_gerenciador(ui, Arc::new(toque), Arc::new(MidiaAusente), Arc::new(RelogioDoSistema))
        .expect("o gerenciador liga")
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

/// A janela principal aberta e o chat da conversa `id`, com o cabeçalho já chegado.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, id: i64, titulo: &str) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, id).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lblTitulo.text(ui) == titulo),
        "o cabeçalho: {:?}",
        c.lblTitulo.text(ui)
    );
    sossegar(ui);
    (principal, c)
}

/// O clique no avatar do cabeçalho.
fn clicar_no_avatar(ui: &mut Ui, c: &FrmChatComponents) {
    ui.fire(c.pnlAvatar.id, "on_click", &EventArgs::None);
    ui.process_posted();
    ui.update_layout();
}

/// O avatar do cabeçalho da direta abre o perfil. Devolve a janela.
fn abrir_o_perfil(ui: &mut Ui, c: &FrmChatComponents) -> FrmPerfilUsuarioComponents {
    clicar_no_avatar(ui, c);
    assert!(
        esperar(ui, |ui| perfil::aberta(ui).is_some_and(|(_, id)| id == DIRETA)),
        "o perfil abre pelo avatar da direta"
    );
    perfil::aberta(ui).map(|(p, _)| p).expect("a janela do perfil")
}

/// O avatar da janela: o nome da inicial e se tem foto.
fn avatar_da_janela(ui: &Ui, p: &FrmPerfilUsuarioComponents) -> Option<(String, bool)> {
    let id = ui.find_in(p.lytFotoUsuario.id, "avtPerfilUsuario")?;
    let a = ui.get::<AvatarConversa>(id)?;
    Some((a.display_name.clone(), a.tem_foto()))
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

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// O avatar da direta abre a janela do perfil por cima da principal, com o foco no ×: a inicial do
/// Bruno, o nome, o e-mail, o telefone vazio como "Não informado" (no terciário) e o "Usuário
/// desde"; o "Ligar" à mostra e o "Ver anexos" escondido (8.15). O Esc fecha sem ligar.
#[test]
fn o_avatar_da_direta_abre_o_perfil_com_os_dados_do_contato() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, "Bruno Lima");
    assert_eq!(
        c.pnlAvatar.cursor(ui),
        aylis::prelude::CursorShape::Pointer,
        "o avatar da direta é clicável"
    );

    let p = abrir_o_perfil(ui, &c);
    assert!(ui.is_modal(p.form.id), "a janela é modal");
    assert!(ui.input_blocked(principal), "a principal espera a janela");
    assert_eq!(ui.focused(p.form.id), Some(p.btnFecharPerfilUsuario.id), "o foco no ×");
    assert_eq!(
        avatar_da_janela(ui, &p),
        Some(("Bruno Lima".to_owned(), false)),
        "a inicial do Bruno, sem foto"
    );
    assert_eq!(p.lblNomeUsuario.text(ui), "Bruno Lima");
    assert_eq!(p.lblRotuloEmailUsuario.text(ui), "E-mail");
    assert_eq!(p.lblEmailUsuario.text(ui), "bruno@exemplo.test");
    assert_eq!(
        ui.color_name(p.lblEmailUsuario.id, "text_color"),
        Some("texto_primario")
    );
    assert_eq!(p.lblRotuloTelefoneUsuario.text(ui), "Telefone");
    assert_eq!(p.lblTelefoneUsuario.text(ui), "Não informado");
    assert_eq!(
        ui.color_name(p.lblTelefoneUsuario.id, "text_color"),
        Some("texto_terciario"),
        "o Não informado no terciário"
    );
    assert!(p.lytDesdeUsuario.visible(ui) && p.pnlDivisorTelefoneUsuario.visible(ui));
    assert_eq!(p.lblRotuloDesdeUsuario.text(ui), "Usuário desde");
    assert_eq!(p.lblDesdeUsuario.text(ui), "15/03/2025");
    assert!(p.lytBotoesUsuario.visible(ui));
    assert!(p.btnLigarUsuario.visible(ui) && p.btnLigarUsuario.enabled(ui));
    assert_eq!(p.btnLigarUsuario.text(ui), "Ligar");
    assert!(!p.btnVerAnexosUsuario.visible(ui), "o Ver anexos espera a 8.15");
    assert_eq!(p.btnFecharPerfilUsuario.hint(ui), "Fechar");
    assert!(
        (p.form.height(ui) - perfil::altura_da_janela(true, true)).abs() < 0.5,
        "a altura com as três linhas e os botões: {}",
        p.form.height(ui)
    );

    // O mesmo clique com a janela aberta não abre outra.
    let form = p.form.id;
    assert_eq!(perfil::abrir(ui, &cenario.nucleo, DIRETA).expect("abre"), Some(form));

    tecla(ui, form, Key::Escape);
    assert!(esperar(ui, |ui| perfil::aberta(ui).is_none()), "o Esc fecha");
    sossegar(ui);
    assert!(!ui.contains(form), "a janela sai");
    assert!(!ui.input_blocked(principal), "a principal volta");
    assert!(
        cenario.servidor.recebidas_em("PUT", INICIAR).is_empty(),
        "fechar não liga"
    );
    assert_eq!(chat::aberto(ui).map(|(_, id)| id), Some(DIRETA), "o chat fica");
}

/// O × fecha sem ligar; o "Ligar" fecha e liga na direta, com o outro e eu, como o "Chamada de voz"
/// do cabeçalho.
#[test]
fn o_ligar_do_perfil_fecha_a_janela_e_liga_na_direta() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _gerenciador = ligar_o_gerenciador(ui, &cenario.nucleo);
    let (_, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, "Bruno Lima");

    let p = abrir_o_perfil(ui, &c);
    assert!(ui.click(p.btnFecharPerfilUsuario.id), "o clique no ×");
    assert!(esperar(ui, |ui| perfil::aberta(ui).is_none()), "o × fecha");
    sossegar(ui);
    assert!(cenario.servidor.recebidas_em("PUT", INICIAR).is_empty(), "o × não liga");

    let p = abrir_o_perfil(ui, &c);
    assert!(ui.click(p.btnLigarUsuario.id), "o clique no Ligar");
    assert!(esperar(ui, |ui| perfil::aberta(ui).is_none()), "o Ligar fecha a janela");
    assert!(
        esperar(ui, |_| cenario.servidor.recebidas_em("PUT", INICIAR).len() == 1),
        "o Ligar manda o PUT /chamada/iniciar"
    );
    let inicios = cenario.servidor.recebidas_em("PUT", INICIAR);
    let corpo: serde_json::Value =
        serde_json::from_str(inicios[0].corpo_texto().expect("o corpo")).expect("o JSON do iniciar");
    assert_eq!(
        corpo,
        serde_json::json!({"tipo": 1, "usuarios": [{"id": 8}, {"id": EU}], "conversa_id": DIRETA}),
        "a chamada de voz com o outro e eu"
    );
}

/// Com um bot (que nunca atende) ou sem a permissão `chamada_audio`, a janela não oferece o
/// "Ligar", e a faixa dos botões some com ele (o "Ver anexos" espera a 8.15): a janela encolhe.
/// Sem a data do cadastro, a linha "Usuário desde" e o divisor dela somem.
#[test]
fn com_bot_ou_sem_a_permissao_nao_ha_ligar_e_sem_a_data_nao_ha_usuario_desde() {
    let bot = Bruno {
        bot: true,
        com_data: false,
    };
    let casos: [(Bruno, &[&str], &str); 2] = [
        (bot, &[codigo::CHAMADA_AUDIO, codigo::CHAMADA_VIDEO], "com o bot"),
        (BRUNO_COMUM, &[codigo::CHAMADA_VIDEO], "sem a chamada_audio"),
    ];
    for (bruno, permissoes, caso) in casos {
        let cenario = cenario_com(bruno, permissoes);
        let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let (_, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, "Bruno Lima");
        let p = abrir_o_perfil(ui, &c);
        assert!(!p.btnLigarUsuario.visible(ui), "{caso}: nada de Ligar");
        assert!(!p.lytBotoesUsuario.visible(ui), "{caso}: sem botões, sem a faixa");
        assert_eq!(p.lytDesdeUsuario.visible(ui), bruno.com_data, "{caso}: o Usuário desde");
        assert_eq!(
            p.pnlDivisorTelefoneUsuario.visible(ui),
            bruno.com_data,
            "{caso}: o divisor"
        );
        assert!(
            (p.form.height(ui) - perfil::altura_da_janela(bruno.com_data, false)).abs() < 0.5,
            "{caso}: a altura {}",
            p.form.height(ui)
        );
        assert_eq!(
            p.lblEmailUsuario.text(ui),
            "bruno@exemplo.test",
            "{caso}: o resto igual"
        );
        perfil::fechar(ui);
        assert!(esperar(ui, |ui| perfil::aberta(ui).is_none()), "{caso}: fecha");
        drop(app);
        drop(cenario);
    }
}

/// O avatar do grupo continua abrindo o "Dados do grupo", nunca o perfil; e o fim da sessão fecha
/// o perfil aberto com o chat (ela é modal e ficaria por cima do login).
#[test]
fn o_grupo_nao_abre_o_perfil_e_o_fim_da_sessao_fecha_a_janela() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, "Projeto");
    clicar_no_avatar(ui, &c);
    assert!(
        esperar(ui, |ui| conversa::telas::dados_do_grupo::ligacao::aberto(ui).is_some()),
        "o painel do grupo abre"
    );
    sossegar(ui);
    assert!(perfil::aberta(ui).is_none(), "o grupo não tem perfil de pessoa");
    assert_eq!(
        perfil::abrir(ui, &cenario.nucleo, GRUPO).expect("nada"),
        None,
        "nem chamado direto"
    );
    conversa::telas::dados_do_grupo::ligacao::fechar(ui);

    let (_, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, "Bruno Lima");
    let p = abrir_o_perfil(ui, &c);
    let form = p.form.id;
    cenario.rt.block_on(cenario.nucleo.sair_da_conta());
    assert!(esperar(ui, |ui| chat::aberto(ui).is_none()), "o chat fecha");
    assert!(esperar(ui, |ui| perfil::aberta(ui).is_none()), "a janela fecha");
    sossegar(ui);
    assert!(!ui.contains(form), "a janela sai");
    assert!(!ui.input_blocked(principal), "o login recebe o mouse e o teclado");
}

/// As fotos do perfil de outra pessoa (com tudo; e o bot sem a data, sem o "Ligar"), desenhadas
/// pelo renderizador da janela, fora da tela. Não roda com os outros testes: `cargo test -p
/// conversa --test perfil_de_outro_usuario fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_perfil_de_outro_usuario() {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let prefixo = std::env::var("CONVERSA_FOTOS_PREFIXO").unwrap_or_else(|_| "perfil-de-outro".to_owned());
    let bot = Bruno {
        bot: true,
        com_data: false,
    };
    let casos: [(Bruno, &str); 2] = [(BRUNO_COMUM, "completo"), (bot, "bot-sem-data")];
    for (bruno, nome) in casos {
        let cenario = cenario_com(bruno, &[codigo::CHAMADA_AUDIO, codigo::CHAMADA_VIDEO]);
        let mut h = conversa::app_com(cenario.nucleo.clone())
            .expect("o app abre")
            .headless();
        let (_, c) = abrir_o_chat(&mut h.ui, &cenario.nucleo, DIRETA, "Bruno Lima");
        let p = abrir_o_perfil(&mut h.ui, &c);
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let (largura, altura) =
            h.ui.control(p.form.id)
                .map(|cb| (cb.width(), cb.height()))
                .expect("o tamanho");
        let _ = h.ui.render_png(p.form.id, largura, altura, 1.5);
        h.advance(1.0);
        let png =
            h.ui.render_png(p.form.id, largura, altura, 1.5)
                .expect("o renderizador fora da tela");
        std::fs::write(fotos.join(format!("{prefixo}-{nome}.png")), png).expect("a foto gravada");
        // A principal por baixo, com a janela por cima.
        let _ = h.render_png();
        let png = h.render_png_scaled(1.0).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(format!("{prefixo}-{nome}-na-janela.png")), png).expect("a foto gravada");
        perfil::fechar(&mut h.ui);
        drop(h);
        drop(cenario);
    }
}

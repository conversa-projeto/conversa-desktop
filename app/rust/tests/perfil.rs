//! Teste da 8.7 e da 8.25 (`TODO.md`, FC-802, FC-423, AUT-06, AUT-07, AUT-08, ANX-17; ≈ W
//! `components/ProfileSettingsModal.vue` e `components/EspacoUsado.vue`; K `PerfilViewModelTest.kt`):
//! a aba Conta › Perfil das Configurações, sem janela de verdade, com o banco em memória, o socket
//! falso e um servidor falso (nada sai da máquina; nenhuma conta de verdade muda).
//!
//! - os campos começam com o nome e o e-mail da sessão, e o "Armazenamento" mostra o tamanho do
//!   `GET /usuario/espaco` em negrito, com o texto do web;
//! - "Salvar dados" sem mudança não manda nada e mostra o sucesso; com o nome mudado, o `PATCH
//!   /usuario` leva só o `id` e o nome (sem os espaços), com "Salvando..." e o botão travado, e a
//!   sessão fica com o nome novo; com o e-mail mudado, só o e-mail; o Enter num campo salva; o
//!   403 mostra o texto do servidor; o nome vazio, "Preencha nome e e-mail.";
//! - a senha: os campos vazios, a curta e a que não confere mostram o texto do web sem mandar
//!   nada; a atual errada mostra o "Senha atual incorreta!" do servidor e deixa os campos; a certa
//!   vai no `POST /alterar-senha`, com "Salvando...", e limpa os três campos; o Enter salva;
//! - sair da aba ou da seção libera o Perfil: a senha digitada não volta, e o espaço é lido de
//!   novo (o erro do servidor mostra "Não foi possível calcular o espaço usado");
//! - sem as permissões (2.20): o e-mail travado com a dica, o aviso no lugar do "Alterar foto",
//!   sem a seção da senha e, sem nome nem e-mail, sem o "Salvar dados";
//! - a foto: o "Alterar foto" abre o diálogo do sistema (um serviço falso) só com as imagens que o
//!   Conversa lê; a escolhida sobe como `avatar.jpg`, vai no `PATCH` e aparece no avatar, com o
//!   "Remover"; o "Remover" manda o `null`; a que não se lê mostra o motivo, sem nada ir; a foto da
//!   sessão vem pelos downloads.
//!
//! O diagnóstico sem a senha trocada fica no `tests/diagnostico_sem_segredos.rs` (o registro do app
//! é o assinante do processo).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, Key, KeyEvent, Ui};
use conversa::componentes::avatar::AvatarConversa;
use conversa::generated::{Button, Edit, FrmConfiguracoesComponents, FrmPerfilComponents, FrmPrincipal};
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::configuracoes::perfil::ligacao as perfil;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AnexosFalsos, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
/// A senha do login e a atual do `POST /alterar-senha` falso (de mentira).
const SENHA: &str = "senha-do-teste-do-perfil";
const SENHA_NOVA: &str = "outra-chave-do-teste-do-perfil";
const EU: i64 = 7;
/// As permissões de uso do Perfil (2.20).
const DO_PERFIL: [&str; 4] = ["nome", "email", "avatar", "senha"];
const SEM_PERMISSAO_DO_NOME: &str = "Você não tem permissão para: alterar o próprio nome.";
const ESPACO_PRONTO: &str = "<b>50.0 MB</b> usados pelos arquivos que você enviou (imagens, arquivos e áudios; cada \
                             arquivo conta uma vez, mesmo mandado em várias conversas).";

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

/// O servidor falso: as permissões dadas, o espaço da *fixture* (ou o 500, com `espaco_fora`), o
/// `PATCH /usuario` que grava na linha o que veio e a devolve (o nome "Recusado" volta 403), o
/// `POST /alterar-senha` que só aceita a [`SENHA`], os anexos e os downloads. Com `lento`, o
/// `PATCH` e o `POST` demoram.
struct Servidor {
    http: ServidorHttpFalso,
    anexos: AnexosFalsos,
    downloads: DownloadsFalsos,
    lento: Arc<AtomicBool>,
    espaco_fora: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir(permissoes: &[&'static str]) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let anexos = AnexosFalsos::novo(&http);
        let downloads = DownloadsFalsos::novo(&http);
        let lento = Arc::new(AtomicBool::new(false));
        let espaco_fora = Arc::new(AtomicBool::new(false));
        let codigos = serde_json::to_string(permissoes).expect("json");
        let mut linha: serde_json::Value =
            serde_json::from_str(&fixtures::ler("usuario.json")).expect("a fixture do usuário");
        linha["avatar_anexo_id"] = serde_json::Value::Null;
        let linha = Mutex::new(linha);
        http.despachar({
            let (anexos, downloads) = (anexos.clone(), downloads.clone());
            let (lento, espaco_fora) = (Arc::clone(&lento), Arc::clone(&espaco_fora));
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
                    ("GET", "/api/usuario/espaco") if espaco_fora.load(Ordering::SeqCst) => {
                        Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#))
                    }
                    ("GET", "/api/usuario/espaco") => Some(RespostaFalsa::json(200, &fixtures::ler("espaco.json"))),
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("PATCH", "/api/usuario") => {
                        let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                        if corpo["nome"] == "Recusado" {
                            return Some(RespostaFalsa::json(
                                403,
                                &serde_json::json!({ "error": SEM_PERMISSAO_DO_NOME }).to_string(),
                            ));
                        }
                        let mut linha = linha.lock().expect("a linha");
                        for campo in ["nome", "email", "avatar_anexo_id"] {
                            if let Some(valor) = corpo.get(campo) {
                                linha[campo] = valor.clone();
                            }
                        }
                        Some(devagar(RespostaFalsa::json(200, &linha.to_string())))
                    }
                    ("POST", "/api/alterar-senha") => {
                        let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                        Some(devagar(if corpo["senha_atual"] == SENHA {
                            RespostaFalsa::json(200, "{}")
                        } else {
                            RespostaFalsa::json(400, r#"{"error":"Senha atual incorreta!"}"#)
                        }))
                    }
                    _ => downloads
                        .responder(r)
                        .or_else(|| anexos.responder(r))
                        .or_else(|| sincronizacao_vazia(r)),
                }
            }
        });
        Self {
            http,
            anexos,
            downloads,
            lento,
            espaco_fora,
        }
    }

    /// Os pedidos do Perfil, na ordem: `PATCH /api/usuario {..}`, `POST /api/alterar-senha {..}`.
    fn mudancas(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| r.metodo != "GET" && matches!(r.caminho(), "/api/usuario" | "/api/alterar-senha"))
            .map(|r| format!("{} {} {}", r.metodo, r.caminho(), r.corpo_texto().unwrap_or_default()))
            .collect()
    }

    fn leituras_do_espaco(&self) -> usize {
        self.http.recebidas_em("GET", "/api/usuario/espaco").len()
    }
}

/// O núcleo com o banco em memória, o cache dos anexos na pasta do teste, o servidor e o socket
/// falsos e a sessão da Ana (7), com as permissões lidas. Com a `foto`, o login traz o
/// identificador dela.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
    foto: Option<&str>,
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
            ler_as_permissoes: true,
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    let mut login: serde_json::Value = serde_json::from_str(&fixtures::ler("login.json")).expect("o login.json");
    if let Some(foto) = foto {
        login["avatar_identificador"] = foto.into();
    }
    servidor.http.responder(RespostaFalsa::json(200, &login.to_string()));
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

/// O Ctrl+, na janela.
fn ctrl_virgula(ui: &mut Ui, janela: ComponentId) {
    tecla(
        ui,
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
}

fn tecla(ui: &mut Ui, janela: ComponentId, evento: KeyEvent) {
    ui.key_down(janela, evento);
    ui.process_posted();
    ui.update_layout();
}

/// O Ctrl+, abre as Configurações, na aba Perfil (a primeira), com o Perfil embutido.
fn abrir_o_perfil(ui: &mut Ui, janela: ComponentId) -> (FrmConfiguracoesComponents, FrmPerfilComponents) {
    ctrl_virgula(ui, janela);
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    let c = configuracoes::aberto(ui).expect("as Configurações");
    assert!(c.btnAbaPerfil.checked(ui), "começa no Perfil");
    let p = perfil::embutido(ui, c.pnlPerfilEmbutido.id).expect("o Perfil na aba");
    (c, p)
}

fn clicar(ui: &mut Ui, botao: Button) {
    assert!(botao.visible(ui), "o botão à mostra");
    assert!(ui.click(botao.id), "o clique");
    ui.process_posted();
    ui.update_layout();
}

/// O Enter no `campo` (com o foco nele).
fn enter_em(ui: &mut Ui, janela: ComponentId, campo: Edit) {
    assert!(ui.set_focus(campo.id), "o foco no campo");
    tecla(
        ui,
        janela,
        KeyEvent {
            key: Key::Enter,
            ..KeyEvent::default()
        },
    );
}

/// O aviso dos dados: `ok: ...`, `erro: ...` ou vazio.
fn aviso_dos_dados(ui: &Ui, p: &FrmPerfilComponents) -> String {
    aviso(
        ui,
        p.pnlAvisoDados.visible(ui),
        p.lblAvisoDados.text(ui),
        ui.color_name(p.pnlAvisoDados.id, "fill").unwrap_or_default().to_owned(),
    )
}

/// O aviso da senha: `ok: ...`, `erro: ...` ou vazio.
fn aviso_da_senha(ui: &Ui, p: &FrmPerfilComponents) -> String {
    aviso(
        ui,
        p.pnlAvisoSenha.visible(ui),
        p.lblAvisoSenha.text(ui),
        ui.color_name(p.pnlAvisoSenha.id, "fill").unwrap_or_default().to_owned(),
    )
}

fn aviso(_ui: &Ui, visivel: bool, texto: String, fundo: String) -> String {
    match (visivel, fundo.as_str()) {
        (false, _) => String::new(),
        (true, "success_soft") => format!("ok: {texto}"),
        (true, "danger_soft") => format!("erro: {texto}"),
        (true, outro) => format!("{outro}?: {texto}"),
    }
}

fn senhas(ui: &Ui, p: &FrmPerfilComponents) -> [String; 3] {
    [p.edtSenhaAtual, p.edtNovaSenha, p.edtConfirmarSenha].map(|campo| campo.text(ui))
}

fn digitar_as_senhas(ui: &mut Ui, p: &FrmPerfilComponents, atual: &str, nova: &str, confirmacao: &str) {
    p.edtSenhaAtual.set_text(ui, atual);
    p.edtNovaSenha.set_text(ui, nova);
    p.edtConfirmarSenha.set_text(ui, confirmacao);
}

fn o_avatar<'a>(ui: &'a Ui, p: &FrmPerfilComponents) -> Option<&'a AvatarConversa> {
    ui.find_in(p.lytAvatarPerfil.id, "avtMeuPerfil")
        .and_then(|id| ui.get::<AvatarConversa>(id))
}

fn com_foto(ui: &Ui, p: &FrmPerfilComponents) -> bool {
    o_avatar(ui, p).is_some_and(AvatarConversa::tem_foto)
}

fn nome_no_avatar(ui: &Ui, p: &FrmPerfilComponents) -> String {
    o_avatar(ui, p).map(|a| a.display_name.clone()).unwrap_or_default()
}

/// A dica (o balão) do campo.
fn dica(ui: &Ui, campo: Edit) -> String {
    campo.hint(ui)
}

fn o_app(
    rt: &tokio::runtime::Runtime,
    servidor: &Servidor,
    pasta: &Path,
    foto: Option<&str>,
) -> (Nucleo, aylis::Application) {
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(rt, pasta, servidor, &socket, foto);
    let app = conversa::app_com(nucleo.clone()).expect("o app abre");
    (nucleo, app)
}

#[test]
fn os_dados_da_conta_e_o_espaco_aparecem_e_o_salvar_manda_so_o_que_mudou() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&DO_PERFIL));
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, mut app) = o_app(&rt, &servidor, pasta.path(), None);
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let (_, p) = abrir_o_perfil(ui, janela);

    // Os campos com a sessão; o avatar com a inicial (sem foto); o espaço do servidor.
    assert_eq!(p.edtNomePerfil.text(ui), "Ana Souza");
    assert_eq!(p.edtEmailPerfil.text(ui), "ana@exemplo.test");
    assert!(p.edtNomePerfil.enabled(ui) && p.edtEmailPerfil.enabled(ui));
    assert_eq!(nome_no_avatar(ui, &p), "Ana Souza");
    assert!(!com_foto(ui, &p));
    assert_eq!(p.btnAlterarFoto.text(ui), "Alterar foto");
    assert!(p.btnAlterarFoto.visible(ui) && !p.lblSemPermissaoFoto.visible(ui));
    assert!(!p.btnRemoverFoto.visible(ui), "sem foto, sem o Remover");
    assert!(p.pnlSenhaPerfil.visible(ui) && p.lytSalvarDados.visible(ui));
    assert!(
        esperar(ui, |ui| p.lblEspacoUsado.text(ui) == ESPACO_PRONTO),
        "o espaço: {}",
        p.lblEspacoUsado.text(ui)
    );
    assert!(p.lblEspacoUsado.markup(ui), "o tamanho em negrito");
    assert_eq!(servidor.leituras_do_espaco(), 1);
    assert_eq!(aviso_dos_dados(ui, &p), "");

    // Sem mudança: o sucesso, e nada vai.
    clicar(ui, p.btnSalvarDados);
    assert!(esperar(ui, |ui| aviso_dos_dados(ui, &p) == "ok: Dados atualizados com sucesso."));
    deixar_andar(ui);
    assert!(servidor.mudancas().is_empty(), "nada mudou: {:?}", servidor.mudancas());

    // O nome mudado (com espaços em volta): só ele vai, com "Salvando..." e o botão travado; a
    // sessão e o avatar ficam com o nome novo.
    servidor.lento.store(true, Ordering::SeqCst);
    p.edtNomePerfil.set_text(ui, "  Ana Lima  ");
    clicar(ui, p.btnSalvarDados);
    assert!(
        esperar(ui, |ui| p.btnSalvarDados.text(ui) == "Salvando..."
            && !p.btnSalvarDados.enabled(ui)),
        "salvando"
    );
    assert_eq!(aviso_dos_dados(ui, &p), "", "o aviso de antes sai");
    assert!(esperar(ui, |ui| nome_no_avatar(ui, &p) == "Ana Lima"), "o nome novo");
    assert_eq!(aviso_dos_dados(ui, &p), "ok: Dados atualizados com sucesso.");
    assert!(p.btnSalvarDados.enabled(ui) && p.btnSalvarDados.text(ui) == "Salvar dados");
    assert_eq!(
        servidor.mudancas(),
        [format!(r#"PATCH /api/usuario {{"id":{EU},"nome":"Ana Lima"}}"#)]
    );
    assert_eq!(nucleo.sessao().atual().map(|s| s.nome), Some("Ana Lima".to_owned()));
    servidor.lento.store(false, Ordering::SeqCst);

    // O e-mail mudado, pelo Enter no campo: só o e-mail vai (o nome já é o da conta).
    p.edtNomePerfil.set_text(ui, "Ana Lima");
    p.edtEmailPerfil.set_text(ui, "ana.lima@exemplo.test");
    enter_em(ui, janela, p.edtEmailPerfil);
    assert!(
        esperar(ui, |ui| servidor.mudancas().len() == 2
            && aviso_dos_dados(ui, &p) == "ok: Dados atualizados com sucesso."
            && p.btnSalvarDados.enabled(ui)),
        "o e-mail salvo: {:?}",
        servidor.mudancas()
    );
    assert_eq!(
        servidor.mudancas()[1],
        format!(r#"PATCH /api/usuario {{"id":{EU},"email":"ana.lima@exemplo.test"}}"#)
    );
    assert!(
        esperar(ui, |_| nucleo.sessao().atual().and_then(|s| s.email)
            == Some("ana.lima@exemplo.test".to_owned())),
        "a sessão com o e-mail novo"
    );

    // A recusa do servidor: o texto dele, e a sessão fica como estava.
    p.edtNomePerfil.set_text(ui, "Recusado");
    clicar(ui, p.btnSalvarDados);
    assert!(
        esperar(ui, |ui| aviso_dos_dados(ui, &p)
            == format!("erro: {SEM_PERMISSAO_DO_NOME}")),
        "a recusa: {}",
        aviso_dos_dados(ui, &p)
    );
    assert_eq!(nucleo.sessao().atual().map(|s| s.nome), Some("Ana Lima".to_owned()));
    assert_eq!(nome_no_avatar(ui, &p), "Ana Lima");

    // O nome vazio: "Preencha nome e e-mail.", sem pedido.
    let antes = servidor.mudancas().len();
    p.edtNomePerfil.set_text(ui, "   ");
    clicar(ui, p.btnSalvarDados);
    assert!(esperar(ui, |ui| aviso_dos_dados(ui, &p) == "erro: Preencha nome e e-mail."));
    deixar_andar(ui);
    assert_eq!(servidor.mudancas().len(), antes, "o vazio não vai");
}

#[test]
fn a_senha_curta_a_vazia_e_a_que_nao_confere_nao_saem_e_a_certa_limpa_os_campos() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&DO_PERFIL));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path(), None);
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let (_, p) = abrir_o_perfil(ui, janela);
    assert!(p.edtSenhaAtual.password(ui) && p.edtNovaSenha.password(ui) && p.edtConfirmarSenha.password(ui));
    assert_eq!(senhas(ui, &p), ["", "", ""]);

    // As conferências do web, sem pedido.
    let casos = [
        (["", "", ""], "Preencha todos os campos de senha."),
        ([SENHA, "", SENHA_NOVA], "Preencha todos os campos de senha."),
        (
            [SENHA, "12345", "12345"],
            "A nova senha deve ter pelo menos 6 caracteres.",
        ),
        ([SENHA, "nova-1", "nova-2"], "A confirmação da senha não confere."),
    ];
    for ([atual, nova, confirmacao], texto) in casos {
        digitar_as_senhas(ui, &p, atual, nova, confirmacao);
        clicar(ui, p.btnSalvarSenha);
        assert!(
            esperar(ui, |ui| aviso_da_senha(ui, &p) == format!("erro: {texto}")),
            "{texto}: {}",
            aviso_da_senha(ui, &p)
        );
    }
    deixar_andar(ui);
    assert!(servidor.mudancas().is_empty(), "nada saiu: {:?}", servidor.mudancas());

    // A atual errada: o texto do servidor, e os campos ficam.
    digitar_as_senhas(ui, &p, "senha-errada-do-teste", SENHA_NOVA, SENHA_NOVA);
    clicar(ui, p.btnSalvarSenha);
    assert!(
        esperar(ui, |ui| aviso_da_senha(ui, &p) == "erro: Senha atual incorreta!"),
        "{}",
        aviso_da_senha(ui, &p)
    );
    assert_eq!(
        servidor.mudancas(),
        [format!(
            r#"POST /api/alterar-senha {{"senha_atual":"senha-errada-do-teste","senha":"{SENHA_NOVA}"}}"#
        )]
    );
    assert_eq!(senhas(ui, &p), ["senha-errada-do-teste", SENHA_NOVA, SENHA_NOVA]);

    // A certa: "Salvando..." com o botão travado, o sucesso, e os três campos limpos.
    servidor.lento.store(true, Ordering::SeqCst);
    p.edtSenhaAtual.set_text(ui, SENHA);
    clicar(ui, p.btnSalvarSenha);
    assert!(
        esperar(ui, |ui| p.btnSalvarSenha.text(ui) == "Salvando..."
            && !p.btnSalvarSenha.enabled(ui)),
        "salvando"
    );
    assert_eq!(aviso_da_senha(ui, &p), "");
    assert!(
        esperar(ui, |ui| aviso_da_senha(ui, &p) == "ok: Senha alterada com sucesso."),
        "{}",
        aviso_da_senha(ui, &p)
    );
    assert_eq!(senhas(ui, &p), ["", "", ""], "os campos limpos");
    assert!(p.btnSalvarSenha.enabled(ui) && p.btnSalvarSenha.text(ui) == "Salvar senha");
    assert_eq!(
        servidor.mudancas()[1],
        format!(r#"POST /api/alterar-senha {{"senha_atual":"{SENHA}","senha":"{SENHA_NOVA}"}}"#)
    );
    servidor.lento.store(false, Ordering::SeqCst);

    // O Enter num dos campos salva (o mesmo caminho do botão).
    digitar_as_senhas(ui, &p, "senha-errada-do-teste", SENHA_NOVA, SENHA_NOVA);
    enter_em(ui, janela, p.edtConfirmarSenha);
    assert!(
        esperar(ui, |ui| servidor.mudancas().len() == 3
            && aviso_da_senha(ui, &p) == "erro: Senha atual incorreta!"),
        "o Enter salva: {:?}",
        servidor.mudancas()
    );
    assert!(
        servidor.mudancas().iter().all(|m| m.starts_with("POST ")),
        "nenhum PATCH"
    );
}

#[test]
fn sair_da_aba_ou_da_secao_libera_o_perfil_e_a_senha_digitada_nao_volta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&DO_PERFIL));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path(), None);
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let (c, p) = abrir_o_perfil(ui, janela);
    assert!(esperar(ui, |ui| p.lblEspacoUsado.text(ui) == ESPACO_PRONTO));

    // A outra sub-aba: o Perfil sai, com a senha digitada; na volta, um form novo e vazio.
    digitar_as_senhas(ui, &p, "uma-senha-digitada", "outra-senha", "outra-senha");
    clicar(ui, c.btnAbaPrivacidade);
    assert!(perfil::embutido(ui, c.pnlPerfilEmbutido.id).is_none(), "o Perfil saiu");
    assert!(!ui.contains(p.form.id));
    servidor.espaco_fora.store(true, Ordering::SeqCst);
    clicar(ui, c.btnAbaPerfil);
    let p = perfil::embutido(ui, c.pnlPerfilEmbutido.id).expect("o Perfil de novo");
    assert_eq!(senhas(ui, &p), ["", "", ""], "a senha não volta");
    // O espaço é lido de novo, e o 500 mostra o texto do web.
    assert!(
        esperar(ui, |ui| p.lblEspacoUsado.text(ui)
            == "Não foi possível calcular o espaço usado"),
        "{}",
        p.lblEspacoUsado.text(ui)
    );
    assert!(!p.lblEspacoUsado.markup(ui), "o erro sem as marcas");
    assert_eq!(servidor.leituras_do_espaco(), 2);

    // A outra seção da barra: o Perfil sai também; o Ctrl+, volta à aba com um form novo.
    servidor.espaco_fora.store(false, Ordering::SeqCst);
    digitar_as_senhas(ui, &p, "uma-senha-digitada", "", "");
    let principal = FrmPrincipal::components(ui).expect("o principal");
    clicar(ui, principal.btnChat);
    assert!(
        perfil::embutido(ui, c.pnlPerfilEmbutido.id).is_none(),
        "o Perfil saiu com a seção"
    );
    let (_, p) = abrir_o_perfil(ui, janela);
    assert_eq!(senhas(ui, &p), ["", "", ""]);
    assert!(esperar(ui, |ui| p.lblEspacoUsado.text(ui) == ESPACO_PRONTO));
    assert_eq!(servidor.leituras_do_espaco(), 3);
    assert!(servidor.mudancas().is_empty());
}

#[test]
fn sem_as_permissoes_os_campos_travam_e_as_secoes_somem() {
    let rt = runtime();
    // Só o nome: o e-mail travado, sem a foto, sem a senha.
    let servidor = rt.block_on(Servidor::subir(&["nome"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path(), None);
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let (_, p) = abrir_o_perfil(ui, janela);
    assert!(p.edtNomePerfil.enabled(ui));
    assert_eq!(dica(ui, p.edtNomePerfil), "");
    assert!(!p.edtEmailPerfil.enabled(ui), "o e-mail travado");
    assert_eq!(dica(ui, p.edtEmailPerfil), "Você não tem permissão para mudar o e-mail");
    assert!(!p.btnAlterarFoto.visible(ui));
    assert!(p.lblSemPermissaoFoto.visible(ui));
    assert_eq!(
        p.lblSemPermissaoFoto.text(ui),
        "Você não tem permissão para mudar o avatar."
    );
    assert!(!p.pnlSenhaPerfil.visible(ui), "sem a seção da senha");
    assert!(p.lytSalvarDados.visible(ui));
    // O que estiver no e-mail travado não vai.
    p.edtNomePerfil.set_text(ui, "Ana Lima");
    p.edtEmailPerfil.set_text(ui, "outro@exemplo.test");
    clicar(ui, p.btnSalvarDados);
    assert!(esperar(ui, |ui| aviso_dos_dados(ui, &p)
        == "ok: Dados atualizados com sucesso."
        && servidor.mudancas().len() == 1));
    assert_eq!(
        servidor.mudancas(),
        [format!(r#"PATCH /api/usuario {{"id":{EU},"nome":"Ana Lima"}}"#)]
    );
    // O Enter na senha (escondida) não manda nada.
    p.edtSenhaAtual.set_text(ui, SENHA);
    p.edtNovaSenha.set_text(ui, SENHA_NOVA);
    p.edtConfirmarSenha.set_text(ui, SENHA_NOVA);
    ui.fire(
        p.edtConfirmarSenha.id,
        "on_key_down",
        &aylis::core::EventArgs::Key(KeyEvent {
            key: Key::Enter,
            ..KeyEvent::default()
        }),
    );
    deixar_andar(ui);
    assert_eq!(servidor.mudancas().len(), 1, "sem a permissão, a senha não vai");

    // Só o avatar: sem o "Salvar dados" e com os dois campos travados.
    let servidor = rt.block_on(Servidor::subir(&["avatar"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path(), None);
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let (_, p) = abrir_o_perfil(ui, janela);
    assert!(!p.edtNomePerfil.enabled(ui) && !p.edtEmailPerfil.enabled(ui));
    assert_eq!(dica(ui, p.edtNomePerfil), "Você não tem permissão para mudar o nome");
    assert!(!p.lytSalvarDados.visible(ui), "sem nome nem e-mail, sem o Salvar");
    assert!(p.btnAlterarFoto.visible(ui) && !p.lblSemPermissaoFoto.visible(ui));
    assert!(!p.pnlSenhaPerfil.visible(ui));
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
        self.escolhas
            .lock()
            .expect("as escolhas")
            .push_back(vec![caminho.display().to_string()]);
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

/// O ícone do app (PNG de 256×256), copiado para a `pasta` como a foto da pessoa.
fn uma_imagem(pasta: &Path) -> PathBuf {
    let icone = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/icone.png");
    let caminho = pasta.join("minha foto.png");
    std::fs::copy(icone, &caminho).expect("a imagem do teste");
    caminho
}

#[test]
fn a_foto_escolhida_sobe_vai_no_patch_e_o_remover_manda_o_null() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&DO_PERFIL));
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, mut app) = o_app(&rt, &servidor, pasta.path(), None);
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let janela = abrir_a_janela(ui);
    let (_, p) = abrir_o_perfil(ui, janela);

    // Cancelar o diálogo não faz nada. Ele pede um arquivo só, das imagens que o Conversa lê.
    clicar(ui, p.btnAlterarFoto);
    deixar_andar(ui);
    let pedidos = dialogo.pedidos();
    assert_eq!(pedidos.len(), 1);
    assert_eq!(pedidos[0].title, "Foto de perfil");
    assert!(!pedidos[0].multiple && !pedidos[0].save);
    assert_eq!(
        pedidos[0].filters,
        [(
            "Imagens".to_owned(),
            ["png", "jpg", "jpeg", "gif", "bmp"].map(String::from).to_vec()
        )]
    );
    assert!(servidor.mudancas().is_empty(), "cancelou: nada vai");

    // A imagem: "Enviando..." com os botões travados; ela sobe como `avatar.jpg` (imagem, 2),
    // concluída, antes do `PATCH` com o id dela; o avatar mostra a foto, e o "Remover" aparece.
    servidor.lento.store(true, Ordering::SeqCst);
    dialogo.escolher(&uma_imagem(pasta.path()));
    clicar(ui, p.btnAlterarFoto);
    assert!(
        esperar(ui, |ui| p.btnAlterarFoto.text(ui) == "Enviando..."
            && !p.btnAlterarFoto.enabled(ui)),
        "enviando"
    );
    assert!(esperar(ui, |ui| com_foto(ui, &p)), "a foto no avatar");
    assert_eq!(p.btnAlterarFoto.text(ui), "Alterar foto");
    assert!(p.btnAlterarFoto.enabled(ui));
    assert!(p.btnRemoverFoto.visible(ui) && p.btnRemoverFoto.enabled(ui));
    assert!(!p.lblAvisoFoto.visible(ui));
    servidor.lento.store(false, Ordering::SeqCst);
    let identificadores = servidor.anexos.identificadores();
    assert_eq!(identificadores.len(), 1, "uma imagem subiu");
    let pedido = servidor.anexos.pedido(&identificadores[0]).expect("o PUT /anexo");
    assert_eq!(
        (&pedido["nome"], &pedido["extensao"], &pedido["tipo"]),
        (&"avatar.jpg".into(), &"jpg".into(), &2.into())
    );
    assert_eq!(servidor.anexos.status(&identificadores[0]), Some(1), "concluída (S19)");
    let id = servidor.anexos.id(&identificadores[0]).expect("o id do anexo");
    assert_eq!(
        servidor.mudancas(),
        [format!(r#"PATCH /api/usuario {{"id":{EU},"avatar_anexo_id":{id}}}"#)]
    );
    assert_eq!(
        nucleo.sessao().atual().and_then(|s| s.avatar_identificador),
        Some(identificadores[0].clone()),
        "a sessão com a foto nova"
    );

    // O "Remover": o `null`, e o avatar volta à inicial.
    clicar(ui, p.btnRemoverFoto);
    assert!(
        esperar(ui, |ui| !com_foto(ui, &p) && !p.btnRemoverFoto.visible(ui)),
        "a foto saiu"
    );
    assert_eq!(
        servidor.mudancas()[1],
        format!(r#"PATCH /api/usuario {{"id":{EU},"avatar_anexo_id":null}}"#)
    );
    assert_eq!(nucleo.sessao().atual().and_then(|s| s.avatar_identificador), None);

    // O que não é imagem: o motivo, e nada vai ao servidor.
    let falsa = pasta.path().join("nao e imagem.png");
    std::fs::write(&falsa, "isto não é uma imagem").expect("o arquivo");
    dialogo.escolher(&falsa);
    clicar(ui, p.btnAlterarFoto);
    assert!(
        esperar(ui, |ui| p.lblAvisoFoto.visible(ui)
            && p.lblAvisoFoto.text(ui)
                == "A imagem não pôde ser lida. Escolha uma imagem PNG, JPEG, GIF ou BMP."),
        "o motivo: {}",
        p.lblAvisoFoto.text(ui)
    );
    deixar_andar(ui);
    assert_eq!(servidor.mudancas().len(), 2, "nada foi ao servidor");
    assert_eq!(servidor.anexos.identificadores().len(), 1);
    assert!(!com_foto(ui, &p));
    assert!(p.btnAlterarFoto.enabled(ui));
}

#[test]
fn a_foto_da_sessao_vem_pelos_downloads() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&DO_PERFIL));
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = uma_imagem(pasta.path());
    let (identificador, _) = resumir(&caminho).expect("o resumo da imagem");
    servidor
        .downloads
        .guardar(&identificador, std::fs::read(&caminho).expect("a imagem do teste"));
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path(), Some(&identificador));
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let (_, p) = abrir_o_perfil(ui, janela);
    assert!(p.btnRemoverFoto.visible(ui), "com foto, o Remover");
    assert!(esperar(ui, |ui| com_foto(ui, &p)), "a foto baixada no avatar");
    assert_eq!(servidor.downloads.entregues(&identificador), 1);
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do Perfil (sem e com a foto, o "Armazenamento", o erro da senha), desenhadas pelo
/// renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual, 👤).
/// Não roda com os outros testes: `cargo test -p conversa --test perfil fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_perfil() {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&DO_PERFIL));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, app) = o_app(&rt, &servidor, pasta.path(), None);
    let mut h = app.headless();
    let dialogo = DialogoFalso::instalar(&mut h.ui);
    let janela = abrir_a_janela(&mut h.ui);
    let (_, p) = abrir_o_perfil(&mut h.ui, janela);
    assert!(esperar(&mut h.ui, |ui| p.lblEspacoUsado.text(ui) == ESPACO_PRONTO));
    foto(&mut h, "perfil-sem-foto.png");

    dialogo.escolher(&uma_imagem(pasta.path()));
    clicar(&mut h.ui, p.btnAlterarFoto);
    assert!(esperar(&mut h.ui, |ui| com_foto(ui, &p) && p.btnRemoverFoto.visible(ui)));
    foto(&mut h, "perfil-com-foto.png");

    digitar_as_senhas(&mut h.ui, &p, SENHA, "12345", "12345");
    clicar(&mut h.ui, p.btnSalvarSenha);
    assert!(esperar(&mut h.ui, |ui| p.pnlAvisoSenha.visible(ui)));
    // A seção da senha fica embaixo: a caixa rola até ela, inteira.
    aylis::controls::ScrollBox::scroll_into_view(&mut h.ui, p.scrPerfil.id, p.pnlSenhaPerfil.id);
    foto(&mut h, "perfil-senha-curta.png");
}

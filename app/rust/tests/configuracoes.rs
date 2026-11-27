//! Teste da 8.2 (`TODO.md`, FC-804, CFG-01; W `components/ProfileSettingsModal.vue`, os menus com
//! sub-abas do `f351190`; K `feature/config` `ConfiguracoesTela.kt`): as Configurações na seção da
//! barra, sem janela de verdade, com o banco em memória, o socket falso, um servidor falso e as
//! chaves do Windows falsas (nada sai da máquina; nada vai ao registro do Windows).
//!
//! - o Ctrl+, abre a seção; cada menu e cada sub-aba mostram o título e a descrição do web, e o
//!   conteúdo: o da aba que já tem tela (Perfil, Privacidade, Notificações e sons, Inicialização,
//!   Servidor, Registro do app) ou o "Em desenvolvimento"; a volta à seção fica na aba de antes;
//! - sem as permissões, as abas de administração e as de uso somem (e o menu que fica vazio); a
//!   aba que perde a permissão volta ao Perfil;
//! - a Inicialização liga e desliga o `Run` pelas chaves falsas, e a recusa volta a chave;
//! - a aba Servidor tem o assistente da 1.13; o "Limpar cache" apaga os anexos baixados; o fim
//!   da sessão tira as Configurações.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{Button, FrmConfiguracoesComponents, FrmPrincipal, Layout};
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::secao_atual;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::chaves_do_usuario::{ChavesDoUsuario, ErroDasChaves};
use conversa_sistema::iniciar_com_o_windows::{CHAVE_DO_INICIAR, NOME_NO_INICIAR};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-das-configuracoes";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// Todas as permissões que as abas pedem (as de uso e as de administração).
const TODAS: [&str; 5] = ["cores", "config_chamadas", "telefonia", "parametros", "permissoes"];
/// Um anexo baixado (o nome do arquivo no cache é o identificador).
const ANEXO: &str = "4f1c0b2e9a7d6c5b4a3928170615f4e3d2c1b0a99887766554433221100ffeed";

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

/// O `HKEY_CURRENT_USER` de mentira: um mapa (chave, nome) → valor, sem caixa.
#[derive(Default)]
struct ChavesFalsas {
    valores: Mutex<BTreeMap<(String, String), String>>,
    recusar: AtomicBool,
}

impl ChavesFalsas {
    fn chave(chave: &str, nome: &str) -> (String, String) {
        (chave.to_lowercase(), nome.to_lowercase())
    }

    fn do_iniciar(&self) -> Option<String> {
        self.valores
            .lock()
            .expect("as chaves")
            .get(&Self::chave(CHAVE_DO_INICIAR, NOME_NO_INICIAR))
            .cloned()
    }

    fn recusa(&self, acao: &'static str) -> Result<(), ErroDasChaves> {
        if self.recusar.load(Ordering::SeqCst) {
            Err(ErroDasChaves { acao, codigo: 5 })
        } else {
            Ok(())
        }
    }
}

impl ChavesDoUsuario for ChavesFalsas {
    fn ler(&self, chave: &str, nome: &str) -> Result<Option<String>, ErroDasChaves> {
        Ok(self
            .valores
            .lock()
            .expect("as chaves")
            .get(&Self::chave(chave, nome))
            .cloned())
    }

    fn gravar(&self, chave: &str, nome: &str, valor: &str) -> Result<(), ErroDasChaves> {
        self.recusa("gravar um valor")?;
        self.valores
            .lock()
            .expect("as chaves")
            .insert(Self::chave(chave, nome), valor.to_owned());
        Ok(())
    }

    fn apagar_valor(&self, chave: &str, nome: &str) -> Result<(), ErroDasChaves> {
        self.recusa("apagar um valor")?;
        self.valores
            .lock()
            .expect("as chaves")
            .remove(&Self::chave(chave, nome));
        Ok(())
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

struct Servidor {
    http: ServidorHttpFalso,
    permissoes: Arc<Mutex<Vec<&'static str>>>,
}

impl Servidor {
    async fn subir(permissoes: &[&'static str]) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = fixtures::ler("conversas-casos.json");
        let permissoes = Arc::new(Mutex::new(permissoes.to_vec()));
        http.despachar({
            let permissoes = Arc::clone(&permissoes);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/usuario/permissoes") => {
                    let codigos = permissoes.lock().expect("as permissões").clone();
                    Some(RespostaFalsa::json(
                        200,
                        &serde_json::to_string(&codigos).expect("json"),
                    ))
                }
                ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, permissoes }
    }

    fn trocar_as_permissoes(&self, codigos: &[&'static str]) {
        *self.permissoes.lock().expect("as permissões") = codigos.to_vec();
    }
}

/// O núcleo com o banco em memória, o cache dos anexos na pasta do teste, o servidor e o socket
/// falsos e a sessão da Ana (7), com as permissões lidas.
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
    ui.key_down(
        janela,
        KeyEvent {
            key: Key::Char(','),
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// O Ctrl+, abre as Configurações.
fn abrir_as_configuracoes(ui: &mut Ui, janela: ComponentId) -> FrmConfiguracoesComponents {
    ctrl_virgula(ui, janela);
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    configuracoes::aberto(ui).expect("as Configurações")
}

fn clicar(ui: &mut Ui, botao: Button) {
    assert!(botao.visible(ui), "o botão à mostra");
    assert!(ui.click(botao.id), "o clique");
    ui.process_posted();
    ui.update_layout();
}

/// O título e a descrição à mostra.
fn cabecalho(ui: &Ui, c: &FrmConfiguracoesComponents) -> (String, String) {
    (c.lblTituloDoGrupo.text(ui), c.lblDescricaoDaAba.text(ui))
}

/// Os menus à mostra, na ordem.
fn menus(ui: &Ui, c: &FrmConfiguracoesComponents) -> Vec<String> {
    grupos(c)
        .into_iter()
        .filter(|b| b.visible(ui))
        .map(|b| b.text(ui))
        .collect()
}

fn grupos(c: &FrmConfiguracoesComponents) -> Vec<Button> {
    vec![
        c.btnGrupoConta,
        c.btnGrupoAparencia,
        c.btnGrupoNotificacoes,
        c.btnGrupoChamadas,
        c.btnGrupoInicializacao,
        c.btnGrupoServidor,
        c.btnGrupoRegistro,
        c.btnGrupoSobre,
        c.btnGrupoSistema,
        c.btnGrupoPessoas,
    ]
}

/// As sub-abas à mostra (vazio: o menu de uma aba só não tem a faixa).
fn subabas(ui: &Ui, c: &FrmConfiguracoesComponents) -> Vec<String> {
    if !c.lytSubabas.visible(ui) {
        return Vec::new();
    }
    ui.children(c.lytSubabas.id)
        .iter()
        .map(|&id| Button { id })
        .filter(|b| b.visible(ui))
        .map(|b| b.text(ui))
        .collect()
}

/// Um caso do passeio pelas abas: o menu, a sub-aba (se não for a primeira), o título, a descrição,
/// as sub-abas à mostra e o conteúdo.
type Caso = (
    Button,
    Option<Button>,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
);

/// O conteúdo à mostra: o nome do layout da aba, ou "em desenvolvimento".
fn conteudo(ui: &Ui, c: &FrmConfiguracoesComponents) -> Vec<&'static str> {
    let mut a_mostra = Vec::new();
    if c.estAbaEmDesenvolvimento.visible(ui) {
        a_mostra.push("em desenvolvimento");
    }
    let layouts: [(Layout, &'static str); 12] = [
        (c.lytAbaPerfil, "perfil"),
        (c.lytAbaPrivacidade, "privacidade"),
        (c.lytAbaTema, "tema"),
        (c.lytAbaNotificacoes, "notificações"),
        (c.lytAbaInicializacao, "inicialização"),
        (c.lytAbaServidor, "servidor"),
        (c.lytAbaRegistro, "registro"),
        (c.lytAbaSobre, "sobre"),
        (c.lytAbaSistema, "sistema"),
        (c.lytAbaUsuarios, "usuários"),
        (c.lytAbaDispositivos, "dispositivos"),
        (c.lytAbaQualidade, "qualidade"),
    ];
    for (layout, nome) in layouts {
        if layout.visible(ui) {
            a_mostra.push(nome);
        }
    }
    a_mostra
}

#[test]
fn o_ctrl_virgula_abre_as_configuracoes_e_cada_aba_tem_o_titulo_o_texto_e_o_conteudo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&TODAS));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    assert_eq!(secao_atual(ui), Secao::Chat);

    let c = abrir_as_configuracoes(ui, janela);
    assert_eq!(secao_atual(ui), Secao::Configuracoes, "o Ctrl+, mostra a seção");
    assert_eq!(
        menus(ui, &c),
        [
            "Conta",
            "Aparência",
            "Notificações e sons",
            "Chamadas e dispositivos",
            "Inicialização",
            "Servidor",
            "Registro do app",
            "Sobre",
            "Sistema",
            "Pessoas"
        ]
    );
    assert!(c.lblSecaoAdministracao.visible(ui));
    // Começa no Perfil, com a sub-aba marcada.
    assert_eq!(
        cabecalho(ui, &c),
        ("Conta".to_owned(), "Nome, e-mail, avatar e senha".to_owned())
    );
    assert!(c.btnGrupoConta.checked(ui) && c.btnAbaPerfil.checked(ui));
    assert_eq!(subabas(ui, &c), ["Perfil", "Privacidade"]);
    assert_eq!(conteudo(ui, &c), ["perfil"]);

    // Cada menu abre a primeira aba dele; cada sub-aba, a dela.
    let casos: [Caso; 14] = [
        (
            c.btnGrupoConta,
            Some(c.btnAbaPrivacidade),
            "Conta",
            "Status, visto por último e aparecer offline",
            &["Perfil", "Privacidade"],
            "privacidade",
        ),
        (
            c.btnGrupoAparencia,
            None,
            "Aparência",
            "Tema claro ou escuro e cores do sistema, salvos neste computador",
            &[],
            "tema",
        ),
        (
            c.btnGrupoNotificacoes,
            None,
            "Notificações e sons",
            "Avisos das mensagens e das chamadas neste computador",
            &[],
            "notificações",
        ),
        (
            c.btnGrupoChamadas,
            None,
            "Chamadas e dispositivos",
            "Qualidade do áudio, vídeo e tela",
            &[
                "Qualidade",
                "Sessão e periféricos",
                "Permissões do Windows",
                "Ramal SIP",
            ],
            "qualidade",
        ),
        (
            c.btnGrupoChamadas,
            Some(c.btnAbaDispositivos),
            "Chamadas e dispositivos",
            "Sessão atual e periféricos locais",
            &[
                "Qualidade",
                "Sessão e periféricos",
                "Permissões do Windows",
                "Ramal SIP",
            ],
            "dispositivos",
        ),
        (
            c.btnGrupoChamadas,
            Some(c.btnAbaPermissoes),
            "Chamadas e dispositivos",
            "Notificações, microfone e câmera",
            &[
                "Qualidade",
                "Sessão e periféricos",
                "Permissões do Windows",
                "Ramal SIP",
            ],
            "dispositivos",
        ),
        (
            c.btnGrupoChamadas,
            Some(c.btnAbaRamalSip),
            "Chamadas e dispositivos",
            "Seu ramal SIP, configurado pelo administrador",
            &[
                "Qualidade",
                "Sessão e periféricos",
                "Permissões do Windows",
                "Ramal SIP",
            ],
            "em desenvolvimento",
        ),
        (
            c.btnGrupoInicializacao,
            None,
            "Inicialização",
            "Abrir o Conversa ao entrar no Windows",
            &[],
            "inicialização",
        ),
        (
            c.btnGrupoServidor,
            None,
            "Servidor",
            "O endereço do servidor e os dados deste computador",
            &[],
            "servidor",
        ),
        (
            c.btnGrupoRegistro,
            None,
            "Registro do app",
            "O que o app fez nos últimos 7 dias, para investigar problemas",
            &[],
            "registro",
        ),
        (
            c.btnGrupoSobre,
            None,
            "Sobre",
            "A versão do app, os atalhos de teclado e os avisos de terceiros",
            &[],
            "sobre",
        ),
        (
            c.btnGrupoSistema,
            None,
            "Sistema",
            "Configurações que valem para todos",
            &["Sistema", "Inteligência artificial"],
            "sistema",
        ),
        (
            c.btnGrupoPessoas,
            None,
            "Pessoas",
            "Cadastrar pessoas e bots e o que cada um pode fazer",
            &[],
            "usuários",
        ),
        (
            c.btnGrupoConta,
            None,
            "Conta",
            "Nome, e-mail, avatar e senha",
            &["Perfil", "Privacidade"],
            "perfil",
        ),
    ];
    for (grupo, aba, titulo, descricao, abas, mostra) in casos {
        clicar(ui, grupo);
        if let Some(aba) = aba {
            clicar(ui, aba);
            assert!(aba.checked(ui), "{descricao}: a sub-aba marcada");
        }
        assert!(grupo.checked(ui), "{titulo}: o menu marcado");
        assert_eq!(cabecalho(ui, &c), (titulo.to_owned(), descricao.to_owned()));
        assert_eq!(subabas(ui, &c), abas, "{descricao}");
        assert_eq!(conteudo(ui, &c), [mostra], "{descricao}");
        let marcados = grupos(&c).into_iter().filter(|b| b.checked(ui)).count();
        assert_eq!(marcados, 1, "{descricao}: um menu marcado");
    }

    // Os textos que esperavam a tela: o status da Privacidade (2.22) e o aviso da regra D14 (2.17).
    clicar(ui, c.btnGrupoConta);
    clicar(ui, c.btnAbaPrivacidade);
    assert!(
        c.lblTextoStatusPrivacidade
            .text(ui)
            .contains("ausente quando ele está escondido ou parado há 30 segundos")
    );
    clicar(ui, c.btnGrupoNotificacoes);
    assert!(
        c.lblAvisoCelular
            .text(ui)
            .starts_with("Com o Conversa aberto e em uso neste computador, o celular não recebe notificações.")
    );
    assert!(c.lblAvisoCelular.text(ui).contains("ficar 10 minutos sem usá-lo"));

    // A volta à seção fica na aba de antes (pelo botão da barra e pelo Ctrl+,).
    let p = FrmPrincipal::components(ui).expect("o principal");
    clicar(ui, p.btnChat);
    assert_eq!(secao_atual(ui), Secao::Chat);
    ctrl_virgula(ui, janela);
    assert_eq!(secao_atual(ui), Secao::Configuracoes);
    assert_eq!(
        configuracoes::aberto(ui).map(|o| o.form.id),
        Some(c.form.id),
        "o mesmo form"
    );
    assert_eq!(conteudo(ui, &c), ["notificações"]);
    // Sem o Ctrl, a vírgula não abre nada.
    clicar(ui, p.btnChat);
    ui.key_down(
        janela,
        KeyEvent {
            key: Key::Char(','),
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    assert_eq!(secao_atual(ui), Secao::Chat);
}

#[test]
fn sem_as_permissoes_as_abas_somem_e_a_que_perde_a_permissao_volta_ao_perfil() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&["chamada_audio"]));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_configuracoes(ui, janela);

    // Sem a `cores`, sem a `config_chamadas`, sem a `telefonia` e sem as de administração.
    assert_eq!(
        menus(ui, &c),
        [
            "Conta",
            "Notificações e sons",
            "Chamadas e dispositivos",
            "Inicialização",
            "Servidor",
            "Registro do app",
            "Sobre"
        ]
    );
    assert!(!c.lblSecaoAdministracao.visible(ui), "sem o \"Administração\"");
    clicar(ui, c.btnGrupoChamadas);
    assert_eq!(
        cabecalho(ui, &c),
        (
            "Chamadas e dispositivos".to_owned(),
            "Sessão atual e periféricos locais".to_owned()
        )
    );
    assert_eq!(
        subabas(ui, &c),
        ["Sessão e periféricos", "Permissões do Windows"],
        "as duas abas que não pedem permissão"
    );

    // A permissão chega (a janela volta e lê de novo): o "Sistema" aparece.
    servidor.trocar_as_permissoes(&["chamada_audio", "parametros"]);
    nucleo.definir_janela_visivel(false);
    nucleo.definir_janela_visivel(true);
    assert!(
        esperar(ui, |ui| c.btnGrupoSistema.visible(ui)),
        "o Sistema com a permissão"
    );
    assert!(c.lblSecaoAdministracao.visible(ui));
    assert!(!c.btnGrupoPessoas.visible(ui), "as Pessoas pedem a `permissoes`");
    clicar(ui, c.btnGrupoSistema);
    assert_eq!(conteudo(ui, &c), ["sistema"]);

    // A permissão sai com a aba aberta: volta ao Perfil.
    servidor.trocar_as_permissoes(&["chamada_audio"]);
    nucleo.definir_janela_visivel(false);
    nucleo.definir_janela_visivel(true);
    assert!(
        esperar(ui, |ui| !c.btnGrupoSistema.visible(ui)),
        "o Sistema some sem a permissão"
    );
    assert!(
        c.btnGrupoConta.checked(ui) && c.btnAbaPerfil.checked(ui),
        "de volta ao Perfil"
    );
    assert_eq!(
        cabecalho(ui, &c),
        ("Conta".to_owned(), "Nome, e-mail, avatar e senha".to_owned())
    );
    assert!(!c.lblSecaoAdministracao.visible(ui));
}

#[test]
fn a_inicializacao_liga_e_desliga_o_iniciar_com_o_windows_pelas_chaves() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&TODAS));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_configuracoes(ui, janela);

    // Sem as chaves (o app que não as recebeu), a chave fica desligada e o aviso diz.
    clicar(ui, c.btnGrupoInicializacao);
    assert!(!c.swtIniciarComOWindows.enabled(ui));
    assert!(c.lblAvisoDoIniciar.visible(ui));
    assert_eq!(
        c.lblAvisoDoIniciar.text(ui),
        "Não foi possível conferir o iniciar com o Windows."
    );

    // Com as chaves: a aba confere o Windows a cada vez que aparece.
    let chaves = Arc::new(ChavesFalsas::default());
    let exe = PathBuf::from(r"C:\Programas\Conversa\Conversa.exe");
    configuracoes::usar_as_chaves(ui, Arc::clone(&chaves) as Arc<dyn ChavesDoUsuario>, exe);
    clicar(ui, c.btnGrupoServidor);
    clicar(ui, c.btnGrupoInicializacao);
    assert!(
        esperar(ui, |ui| c.swtIniciarComOWindows.enabled(ui)),
        "a chave conferida"
    );
    assert!(!c.swtIniciarComOWindows.checked(ui), "desligado");
    assert!(!c.lblAvisoDoIniciar.visible(ui));

    // Ligar grava o comando com o `--minimizado`; desligar apaga.
    assert!(ui.click(c.swtIniciarComOWindows.id));
    assert!(esperar(ui, |_| chaves.do_iniciar().is_some()), "ligado no Windows");
    assert_eq!(
        chaves.do_iniciar().as_deref(),
        Some(r#""C:\Programas\Conversa\Conversa.exe" --minimizado"#)
    );
    assert!(esperar(ui, |ui| c.swtIniciarComOWindows.enabled(ui)));
    assert!(c.swtIniciarComOWindows.checked(ui));
    assert!(ui.click(c.swtIniciarComOWindows.id));
    assert!(esperar(ui, |_| chaves.do_iniciar().is_none()), "desligado no Windows");
    assert!(esperar(ui, |ui| c.swtIniciarComOWindows.enabled(ui)));

    // O Windows recusa: a chave volta e o aviso diz.
    chaves.recusar.store(true, Ordering::SeqCst);
    assert!(ui.click(c.swtIniciarComOWindows.id));
    assert!(esperar(ui, |ui| c.lblAvisoDoIniciar.visible(ui)), "o aviso da recusa");
    assert_eq!(
        c.lblAvisoDoIniciar.text(ui),
        "Não foi possível mudar o iniciar com o Windows."
    );
    assert!(!c.swtIniciarComOWindows.checked(ui), "a chave voltou");
    assert!(c.swtIniciarComOWindows.enabled(ui));
    assert!(chaves.do_iniciar().is_none());

    // Ligado por fora (o instalador): a aba mostra ligado ao voltar.
    chaves.recusar.store(false, Ordering::SeqCst);
    chaves
        .gravar(
            CHAVE_DO_INICIAR,
            NOME_NO_INICIAR,
            r#""D:\Outro\Conversa.exe" --minimizado"#,
        )
        .expect("grava");
    clicar(ui, c.btnGrupoServidor);
    clicar(ui, c.btnGrupoInicializacao);
    assert!(
        esperar(ui, |ui| c.swtIniciarComOWindows.checked(ui)),
        "ligado com outro comando"
    );
    assert!(!c.lblAvisoDoIniciar.visible(ui));
    assert!(esperar(ui, |ui| c.swtIniciarComOWindows.enabled(ui)));
    // Pôr na chave o que o Windows tem não grava de novo (o comando do outro fica).
    for _ in 0..20 {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        chaves.do_iniciar().as_deref(),
        Some(r#""D:\Outro\Conversa.exe" --minimizado"#),
        "a conferência não regrava"
    );
}

#[test]
fn a_aba_servidor_tem_o_assistente_o_limpar_cache_apaga_os_anexos_e_o_fim_da_sessao_tira_tudo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(&TODAS));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_as_configuracoes(ui, janela);
    assert!(
        configuracoes::servidor_embutido(ui, &c).is_none(),
        "o assistente só entra com a aba"
    );

    // O assistente da 1.13, com o servidor salvo.
    clicar(ui, c.btnGrupoServidor);
    let s = configuracoes::servidor_embutido(ui, &c).expect("o assistente na aba");
    let base = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
    assert_eq!(s.edtEndereco.text(ui), base.to_string());
    assert!(
        esperar(ui, |ui| !s.lblNormalizado.text(ui).is_empty()),
        "o endereço que será usado"
    );
    // Ir e voltar não embute outro.
    clicar(ui, c.btnGrupoSobre);
    clicar(ui, c.btnGrupoServidor);
    assert_eq!(ui.children(c.pnlServidorEmbutido.id).len(), 1);

    // O "Limpar cache" apaga os anexos baixados.
    let anexo = pasta.path().join("cache").join(ANEXO);
    std::fs::write(&anexo, b"um anexo baixado").expect("o anexo no cache");
    clicar(ui, c.btnLimparCache);
    assert!(
        esperar(ui, |ui| c.lblAvisoDoCache.text(ui) == "O cache foi limpo."),
        "{}",
        c.lblAvisoDoCache.text(ui)
    );
    assert!(!anexo.exists(), "o anexo saiu do disco");
    assert!(c.btnLimparCache.enabled(ui));

    // O "Sair da conta": as Configurações saem com a sessão.
    let p = FrmPrincipal::components(ui).expect("o principal");
    assert!(ui.click(p.btnSairDaConta.id));
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_none()),
        "o fim da sessão tira as Configurações"
    );
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos das Configurações (cada aba, e a janela sem as abas de administração), desenhadas pelo
/// renderizador da janela, fora da tela, com os servidores falsos e as chaves falsas (para a
/// comparação visual, 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test configuracoes fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_configuracoes() {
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
    for (permissoes, sufixo) in [(&TODAS[..], ""), (&["chamada_audio"][..], "-sem-administracao")] {
        let rt = runtime();
        let servidor = rt.block_on(Servidor::subir(permissoes));
        let socket = SocketFalso::novo();
        let pasta = tempfile::tempdir().expect("pasta");
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
        let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
        let janela = abrir_a_janela(&mut h.ui);
        configuracoes::usar_as_chaves(
            &mut h.ui,
            Arc::new(ChavesFalsas::default()),
            PathBuf::from(r"C:\Conversa.exe"),
        );
        let c = abrir_as_configuracoes(&mut h.ui, janela);
        if !sufixo.is_empty() {
            foto(&mut h, &format!("configuracoes{sufixo}.png"));
            continue;
        }
        let abas: [(Button, Option<Button>, &str); 14] = [
            (c.btnGrupoConta, None, "perfil"),
            (c.btnGrupoConta, Some(c.btnAbaPrivacidade), "privacidade"),
            (c.btnGrupoAparencia, None, "tema"),
            (c.btnGrupoNotificacoes, None, "notificacoes"),
            (c.btnGrupoChamadas, None, "qualidade"),
            (c.btnGrupoChamadas, Some(c.btnAbaDispositivos), "dispositivos"),
            (c.btnGrupoChamadas, Some(c.btnAbaPermissoes), "permissoes"),
            (c.btnGrupoChamadas, Some(c.btnAbaRamalSip), "ramal-sip"),
            (c.btnGrupoInicializacao, None, "inicializacao"),
            (c.btnGrupoServidor, None, "servidor"),
            (c.btnGrupoRegistro, None, "registro"),
            (c.btnGrupoSobre, None, "sobre"),
            (c.btnGrupoSistema, None, "sistema"),
            (c.btnGrupoPessoas, None, "usuarios"),
        ];
        for (grupo, aba, nome) in abas {
            clicar(&mut h.ui, grupo);
            if let Some(aba) = aba {
                clicar(&mut h.ui, aba);
            }
            foto(&mut h, &format!("configuracoes-{nome}.png"));
        }
    }
}

//! Teste da 8.3 (`TODO.md`, FC-953 a parte P1, DSK-21; K `feature/config` `RegistroTela.kt`): a
//! aba "Registro do app" das Configurações, sem janela de verdade, com o banco em memória, o
//! socket falso, um servidor falso, o registro numa pasta do teste e o Explorer e a área de
//! transferência falsos (nada abre no Windows; nada vai à área de verdade).
//!
//! - as entradas, a mais nova em cima, com o momento curto, o nível e a pilha do erro na entrada
//!   dele; o "Desde" com o dia do arquivo mais antigo e o tamanho;
//! - "Só avisos e erros" deixa os `W`, `E` e `A`;
//! - "Abrir pasta" pede a pasta do registro ao sistema (e a recusa vira aviso);
//! - "Copiar diagnóstico" põe o cabeçalho e as entradas do filtro na área;
//! - "Apagar o registro" confirma (a variante perigo), e o "Cancelar" não apaga; o "Apagar" tira
//!   os arquivos e mostra o "Nada registrado ainda.";
//! - sem o registro (o app em que ele não ligou), a aba mostra o vazio e os botões desligados.
//!
//! Quem prova que o diagnóstico de uma sessão de verdade não tem segredos é o
//! `diagnostico_sem_segredos.rs` (num binário só dele: o registro é o assinante do processo).

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::platform::{ClipboardService, LinkService};
use aylis::core::{ComponentId, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{FrmConfiguracoesComponents, FrmConfirmacao, FrmRegistroDoAppComponents, Label};
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::configuracoes::registro::ligacao as registro_da_tela;
use conversa::telas::principal::Secao;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_registro::{ArquivosDoRegistro, Nivel, Registro, Sigilo};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-registro";
const EU: i64 = 7;

struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// O Explorer de mentira: anota a pasta e não abre nada; com `recusar`, a recusa do sistema.
struct ExplorerFalso {
    abertos: Rc<RefCell<Vec<String>>>,
    recusar: Rc<Cell<bool>>,
}

impl LinkService for ExplorerFalso {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        Err(format!("o teste não abre endereços ({url})"))
    }

    fn open_app(&mut self, app: &str) -> Result<(), String> {
        if self.recusar.get() {
            return Err(format!("o sistema não abriu {app}"));
        }
        self.abertos.borrow_mut().push(app.to_owned());
        Ok(())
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

async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo na conta da Ana, com o `registro` (ou sem nenhum).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
    registro: Option<Registro>,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            registro,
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

/// As entradas do teste, da mais antiga à mais nova: uma informação, um aviso, um erro com a
/// pilha em três linhas e uma depuração (o registro grava do `DEBUG` para cima).
fn anotar_as_entradas(registro: &Registro) {
    registro.anotar(registro.linha(Nivel::Informacao, "conversa::app", "main", "o app abriu"));
    registro.anotar(registro.linha(Nivel::Aviso, "conversa_rede::http", "tokio", "o servidor demorou 3 s"));
    registro.anotar(registro.linha(
        Nivel::Erro,
        "conversa_dados::sincronizacao",
        "tokio",
        "a sincronização falhou\n  causa: a conexão caiu\n  causa: tempo esgotado",
    ));
    registro.anotar(registro.linha(Nivel::Depuracao, "conversa_banco", "tokio", "o banco leu 12 conversas"));
    registro.descarregar();
}

/// A janela aberta e as Configurações › Registro do app.
fn abrir_o_registro(ui: &mut Ui) -> (FrmConfiguracoesComponents, FrmRegistroDoAppComponents) {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 760.0);
    }
    ui.process_posted();
    conversa::telas::principal::ligacao::mostrar_secao(ui, Secao::Configuracoes);
    let c = configuracoes::aberto(ui).expect("as Configurações");
    assert!(ui.click(c.btnGrupoRegistro.id), "o menu Registro do app");
    ui.process_posted();
    ui.update_layout();
    let r = registro_da_tela::embutido(ui, c.pnlRegistroEmbutido.id).expect("o registro na aba");
    (c, r)
}

/// Os textos das linhas à mostra na lista, na ordem.
fn linhas(ui: &Ui, r: &FrmRegistroDoAppComponents) -> Vec<String> {
    let quantas = usize::try_from(r.lstRegistro.item_count(ui)).unwrap_or_default();
    (0..quantas)
        .filter_map(|i| {
            let linha = VirtualList::item(ui, r.lstRegistro.id, i)?;
            let texto = ui.find_in(linha, "lblEntradaRegistro")?;
            Some(Label { id: texto }.text(ui))
        })
        .collect()
}

/// Só o nível e o resto de cada linha (sem o momento, que é o de agora).
fn sem_o_momento(linhas: &[String]) -> Vec<String> {
    linhas
        .iter()
        .map(|l| {
            l.split_once(' ')
                .and_then(|(_, r)| r.split_once(' '))
                .map_or(l.clone(), |(_, r)| r.to_owned())
        })
        .collect()
}

fn clicar(ui: &mut Ui, botao: ComponentId) {
    assert!(ui.click(botao), "o clique");
    ui.process_posted();
    ui.update_layout();
}

#[test]
fn a_aba_mostra_as_entradas_filtra_abre_a_pasta_copia_e_apaga() {
    let pasta = tempfile::tempdir().expect("pasta");
    let pasta_do_registro = pasta.path().join("registro");
    let registro =
        Registro::novo(ArquivosDoRegistro::do_sistema(pasta_do_registro.clone()), Sigilo::new()).expect("o registro");
    anotar_as_entradas(&registro);
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket, Some(registro.clone()));
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = Rc::new(RefCell::new(Vec::new()));
    let recusar = Rc::new(Cell::new(false));
    ui.services_mut().links = Some(Box::new(ExplorerFalso {
        abertos: Rc::clone(&abertos),
        recusar: Rc::clone(&recusar),
    }));
    let area = Rc::new(RefCell::new(None));
    ui.services_mut().clipboard = Some(Box::new(AreaFalsa(Rc::clone(&area))));

    let (c, r) = abrir_o_registro(ui);
    assert_eq!(c.lblTituloDoGrupo.text(ui), "Registro do app");
    assert!(
        esperar(ui, |ui| r.lstRegistro.item_count(ui) == 4),
        "as quatro entradas: {:?}",
        linhas(ui, &r)
    );
    // A mais nova em cima; o momento curto ("15/11 10:00:02"), o nível e a área.
    let todas = linhas(ui, &r);
    assert_eq!(
        sem_o_momento(&todas),
        [
            "D conversa_banco [tokio] o banco leu 12 conversas",
            "E conversa_dados::sincronizacao [tokio] a sincronização falhou\n  causa: a conexão caiu\n  causa: tempo esgotado",
            "W conversa_rede::http [tokio] o servidor demorou 3 s",
            "I conversa::app [main] o app abriu",
        ]
    );
    let momento = todas[0].split(' ').take(2).collect::<Vec<_>>().join(" ");
    assert_eq!(momento.len(), "15/11 10:00:02".len(), "o momento curto: {momento}");
    // A pilha do erro deixa a linha dele mais alta.
    assert!(r.lblDesdeRegistro.visible(ui));
    assert!(
        r.lblDesdeRegistro.text(ui).starts_with("Desde "),
        "{}",
        r.lblDesdeRegistro.text(ui)
    );
    assert!(
        r.lblDesdeRegistro.text(ui).ends_with(" B"),
        "{}",
        r.lblDesdeRegistro.text(ui)
    );
    assert!(r.lblUltimasRegistro.visible(ui));
    assert!(!r.lblRegistroVazio.visible(ui));

    // "Só avisos e erros".
    clicar(ui, r.btnSoProblemas.id);
    assert!(r.btnSoProblemas.checked(ui));
    assert!(esperar(ui, |ui| r.lstRegistro.item_count(ui) == 2));
    let niveis: Vec<String> = sem_o_momento(&linhas(ui, &r))
        .iter()
        .map(|l| l.chars().take(1).collect())
        .collect();
    assert_eq!(niveis, ["E", "W"]);

    // "Copiar diagnóstico": o cabeçalho e as do filtro, da mais antiga à mais nova.
    clicar(ui, r.btnCopiarDiagnostico.id);
    let copiado = area.borrow().clone().expect("o diagnóstico copiado");
    assert!(
        copiado.starts_with("Diagnóstico do Conversa\nApp: Conversa "),
        "{copiado}"
    );
    assert!(
        copiado.contains("Entradas: as 2 mais recentes (só avisos e erros)"),
        "{copiado}"
    );
    let aviso = copiado.find(" W conversa_rede::http").expect("o aviso");
    let erro = copiado.find(" E conversa_dados::sincronizacao").expect("o erro");
    assert!(aviso < erro, "do mais antigo ao mais novo:\n{copiado}");
    assert!(!copiado.contains("o app abriu"), "sem as do filtro:\n{copiado}");
    assert_eq!(r.lblAvisoRegistro.text(ui), "O diagnóstico foi copiado.");
    clicar(ui, r.btnSoProblemas.id);
    assert!(esperar(ui, |ui| r.lstRegistro.item_count(ui) == 4));

    // "Abrir pasta": a pasta do registro, pelo sistema; a recusa vira aviso.
    clicar(ui, r.btnAbrirPastaRegistro.id);
    assert_eq!(*abertos.borrow(), [pasta_do_registro.to_string_lossy().into_owned()]);
    recusar.set(true);
    clicar(ui, r.btnAbrirPastaRegistro.id);
    assert!(r.lblAvisoRegistro.visible(ui));
    assert_eq!(
        r.lblAvisoRegistro.text(ui),
        "Não foi possível abrir a pasta do registro."
    );

    // "Atualizar": o que entrou depois aparece em cima.
    registro.anotar(registro.linha(Nivel::Aviso, "conversa::teste", "main", "uma entrada nova"));
    clicar(ui, r.btnAtualizarRegistro.id);
    assert!(esperar(ui, |ui| r.lstRegistro.item_count(ui) == 5));
    assert!(linhas(ui, &r)[0].ends_with("W conversa::teste [main] uma entrada nova"));

    // "Apagar o registro": o "Cancelar" não apaga; o "Apagar" tira tudo.
    clicar(ui, r.btnApagarRegistro.id);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "a confirmação");
    let form = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes da confirmação");
    assert_eq!(d.lblTitulo.text(ui), "Apagar o registro");
    assert_eq!(
        d.lblMensagem.text(ui),
        "Apagar todo o registro deste computador? Não dá para desfazer."
    );
    assert_eq!(d.btnConfirmar.text(ui), "Apagar");
    clicar(ui, d.btnCancelar.id);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    // O apagar vai ao disco fora da thread da tela: o tempo dele passar, antes de conferir.
    let ate = Instant::now() + Duration::from_millis(300);
    while Instant::now() < ate {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!registro.arquivos().lista().is_empty(), "o Cancelar não apaga");
    assert_eq!(r.lstRegistro.item_count(ui), 5, "a lista continua");
    clicar(ui, r.btnApagarRegistro.id);
    assert!(
        esperar(ui, |ui| dialogos::aberto(ui).is_some()),
        "a confirmação de novo"
    );
    let form = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes da confirmação");
    clicar(ui, d.btnConfirmar.id);
    assert!(
        esperar(ui, |ui| r.lblRegistroVazio.visible(ui)),
        "o Nada registrado ainda. depois de apagar"
    );
    assert_eq!(r.lblRegistroVazio.text(ui), "Nada registrado ainda.");
    assert!(!r.lstRegistro.visible(ui));
    assert!(!r.btnApagarRegistro.enabled(ui), "nada a apagar");
    // Só a linha do próprio apagar (gravada depois) pode ter voltado.
    let sobrou: Vec<PathBuf> = registro.arquivos().lista().into_iter().map(|a| a.caminho).collect();
    for arquivo in &sobrou {
        let texto = std::fs::read_to_string(arquivo).unwrap_or_default();
        assert!(!texto.contains("o app abriu"), "a entrada antiga saiu: {texto}");
    }
}

#[test]
fn sem_o_registro_a_aba_fica_vazia_e_os_botoes_desligados() {
    let pasta = tempfile::tempdir().expect("pasta");
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket, None);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_c, r) = abrir_o_registro(ui);
    assert!(esperar(ui, |ui| r.lblRegistroVazio.visible(ui)));
    assert!(!r.lstRegistro.visible(ui));
    assert!(!r.lblDesdeRegistro.visible(ui));
    assert!(!r.btnAbrirPastaRegistro.enabled(ui));
    assert!(!r.btnCopiarDiagnostico.enabled(ui));
    assert!(!r.btnApagarRegistro.enabled(ui));
}

/// A pasta das fotos: a do `CONVERSA_FOTOS` ou a `target/fotos` do workspace.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS").map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join("target")
                .join("fotos")
        },
        PathBuf::from,
    )
}

#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_registro() {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for (com_entradas, nome) in [(true, "registro-do-app.png"), (false, "registro-do-app-vazio.png")] {
        let pasta = tempfile::tempdir().expect("pasta");
        let registro = Registro::novo(
            ArquivosDoRegistro::do_sistema(pasta.path().join("registro")),
            Sigilo::new(),
        )
        .expect("o registro");
        if com_entradas {
            anotar_as_entradas(&registro);
        }
        let rt = runtime();
        let http = rt.block_on(servidor());
        let socket = SocketFalso::novo();
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket, Some(registro));
        let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
        let (_c, r) = abrir_o_registro(&mut h.ui);
        let pronto = esperar(&mut h.ui, |ui| {
            if com_entradas {
                r.lstRegistro.item_count(ui) == 4
            } else {
                r.lblRegistroVazio.visible(ui)
            }
        });
        assert!(pronto, "o registro à mostra");
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    }
}

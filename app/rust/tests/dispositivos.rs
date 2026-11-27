//! Testes da 8.20 e da 8.9 (`TODO.md`, FC-818, FC-806; W `ProfileSettingsModal.vue`, as abas
//! "dispositivos" e "permissoes"): Chamadas e dispositivos › Sessão e periféricos e › Permissões do
//! Windows, sem janela de verdade, com o servidor, o socket, a lista dos periféricos e o leitor das
//! permissões falsos. **Nenhum teste lista os aparelhos de quem roda nem lê ou muda a Privacidade
//! do Windows**, e nenhum abre o microfone.
//!
//! - a Sessão atual tem os valores do `PATCH /dispositivo` (2.3): o computador, "Desktop", a versão
//!   do Windows e "Windows", com o "Ativo";
//! - a lista: por tipo, o título, o "Padrão do Windows" e os periféricos com as etiquetas "Padrão" e
//!   "Comunicação"; o "Atualizar lista" lê de novo;
//! - clicar escolhe (o ✓ e a borda azul), a escolha fica nas preferências e volta na próxima
//!   abertura, e o microfone escolhido é o que a gravação abre; o escolhido desligado vira a linha
//!   do "desligado" e a gravação vai no padrão;
//! - as permissões: "Concedida", "Negada" (com a chave do Windows que bloqueia) e "Indisponível";
//!   cada "Abrir no Windows" abre a página `ms-settings:` dela; o "Conferir de novo" lê de novo.
//!
//! Escolher outro microfone e ouvir a gravação e a chamada (⚠️ 👤) fica com o responsável.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Key, KeyEvent, Ui};
use conversa::generated::{
    Badge, BadgeStyle, FrmConfiguracoesComponents, FrmDispositivos, FrmDispositivosComponents, Icon, Label, Panel,
    PanelStyle,
};
use conversa::telas::configuracoes::dispositivos::ligacao as dispositivos;
use conversa::telas::configuracoes::dispositivos::{ListaDosPerifericos, usar_a_lista};
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::permissoes;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::{EntradasFalsas, Microfone, MicrofoneEscolhido, MicrofoneFalso};
use conversa_modelo::perifericos::{Periferico, TipoDePeriferico};
use conversa_modelo::permissoes_do_windows::{AcessoAoAparelho, AcessoAsNotificacoes};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{PermissoesFalsas, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-dispositivos";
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

async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com o banco em memória, o servidor e o socket falsos, as preferências em `pasta` e a
/// sessão da Ana (7).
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
    nucleo
}

/// A lista falsa: os periféricos que o teste pôr, e quantas vezes o app leu.
#[derive(Clone, Default)]
struct ListaFalsa {
    perifericos: Arc<Mutex<Vec<Periferico>>>,
    leituras: Arc<AtomicUsize>,
}

impl ListaFalsa {
    fn com(perifericos: Vec<Periferico>) -> Self {
        let lista = Self::default();
        lista.trocar(perifericos);
        lista
    }

    fn trocar(&self, perifericos: Vec<Periferico>) {
        *self.perifericos.lock().unwrap_or_else(PoisonError::into_inner) = perifericos;
    }

    fn leituras(&self) -> usize {
        self.leituras.load(Ordering::SeqCst)
    }
}

impl ListaDosPerifericos for ListaFalsa {
    fn listar(&self) -> Vec<Periferico> {
        self.leituras.fetch_add(1, Ordering::SeqCst);
        self.perifericos.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

fn periferico(tipo: TipoDePeriferico, id: &str, nome: &str, padrao: bool, comunicacao: bool) -> Periferico {
    Periferico {
        tipo,
        id: id.into(),
        nome: nome.into(),
        padrao,
        comunicacao,
    }
}

/// Os periféricos de um computador de mentira.
fn do_computador() -> Vec<Periferico> {
    use TipoDePeriferico as T;
    vec![
        periferico(T::Microfone, "Microfone (Realtek)", "Microfone (Realtek)", true, false),
        periferico(T::Microfone, "Fone USB", "Fone USB", false, true),
        periferico(T::Saida, "Alto-falantes", "Alto-falantes", true, true),
        periferico(T::Camera, r"\\?\usb#cam1", "Webcam HD", true, false),
    ]
}

/// O serviço de links falso: guarda os endereços pedidos (nenhum abre de verdade).
struct LinksFalsos(Arc<Mutex<Vec<String>>>);

impl aylis::core::platform::LinkService for LinksFalsos {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(url.to_owned());
        Ok(())
    }
}

struct Cenario {
    _rt: tokio::runtime::Runtime,
    _servidor: ServidorHttpFalso,
    _socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
    nucleo: Nucleo,
    lista: ListaFalsa,
    permissoes: PermissoesFalsas,
    abertos: Arc<Mutex<Vec<String>>>,
}

fn cenario() -> (Cenario, aylis::Application) {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let lista = ListaFalsa::com(do_computador());
    usar_a_lista(&mut app.ui, Arc::new(lista.clone()));
    let permissoes = PermissoesFalsas::todas_permitidas();
    permissoes::usar_o_leitor(&mut app.ui, Some(Arc::new(permissoes.clone())));
    let abertos = Arc::new(Mutex::new(Vec::new()));
    app.ui.services_mut().links = Some(Box::new(LinksFalsos(Arc::clone(&abertos))));
    (
        Cenario {
            _rt: rt,
            _servidor: servidor,
            _socket: socket,
            pasta,
            nucleo,
            lista,
            permissoes,
            abertos,
        },
        app,
    )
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

/// A janela aberta e as Configurações pelo Ctrl+,.
fn abrir_as_configuracoes(ui: &mut Ui) -> FrmConfiguracoesComponents {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 860.0);
    }
    ui.process_posted();
    ui.update_layout();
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
    configuracoes::aberto(ui).expect("as Configurações")
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique");
    ui.process_posted();
    ui.update_layout();
}

/// A aba Chamadas e dispositivos › `sub-aba`: o form embutido.
fn abrir_a_aba(ui: &mut Ui, c: &FrmConfiguracoesComponents, permissoes: bool) -> FrmDispositivosComponents {
    clicar(ui, c.btnGrupoChamadas.id);
    clicar(
        ui,
        if permissoes {
            c.btnAbaPermissoes.id
        } else {
            c.btnAbaDispositivos.id
        },
    );
    assert!(c.lytAbaDispositivos.visible(ui), "a aba à mostra");
    assert!(!c.estAbaEmDesenvolvimento.visible(ui), "sem o \"Em desenvolvimento\"");
    dispositivos::embutido(ui, c.pnlDispositivosEmbutido.id).expect("o form embutido")
}

/// As linhas da lista como a pessoa vê: o texto e, no cartão, o ✓ e a etiqueta.
fn linhas(ui: &mut Ui, d: &FrmDispositivosComponents) -> Vec<String> {
    let quantas = usize::try_from(d.lstPerifericos.item_count(ui)).unwrap_or(0);
    let mut vistas = Vec::new();
    for i in 0..quantas {
        VirtualList::scroll_to(ui, d.lstPerifericos.id, i);
        ui.update_layout();
        let parte = |modelo: ComponentId| VirtualList::part(ui, d.lstPerifericos.id, i, modelo).expect("a peça");
        let (titulo, nenhum, cartao, marca, etiqueta, nome) = (
            parte(d.lblTituloDoTipo.id),
            parte(d.lblNenhumPeriferico.id),
            parte(d.pnlPeriferico.id),
            parte(d.icoEscolhido.id),
            parte(d.bdgEtiquetaPeriferico.id),
            parte(d.lblNomePeriferico.id),
        );
        let visivel = |id: ComponentId| ui.control(id).is_some_and(|c| c.visible());
        let linha = if visivel(titulo) {
            format!("# {}", Label { id: titulo }.text(ui))
        } else if visivel(nenhum) {
            format!("- {}", Label { id: nenhum }.text(ui))
        } else if visivel(cartao) {
            let marcado = Icon { id: marca }.icon(ui) == "check";
            let selo = if visivel(etiqueta) {
                format!(" [{}]", Badge { id: etiqueta }.text(ui))
            } else {
                String::new()
            };
            format!(
                "{} {}{selo}",
                if marcado { "✓" } else { "○" },
                Label { id: nome }.text(ui)
            )
        } else {
            "?".into()
        };
        vistas.push(linha);
    }
    vistas
}

/// A linha `n` (0 em cima) da lista: o cartão dela.
fn cartao(ui: &mut Ui, d: &FrmDispositivosComponents, n: usize) -> ComponentId {
    VirtualList::scroll_to(ui, d.lstPerifericos.id, n);
    ui.update_layout();
    VirtualList::part(ui, d.lstPerifericos.id, n, d.pnlPeriferico.id).expect("o cartão")
}

fn carregou(ui: &Ui, d: &FrmDispositivosComponents) -> bool {
    !d.lblCarregandoMidia.visible(ui) && d.lstPerifericos.item_count(ui) > 0
}

#[test]
fn a_sessao_atual_e_a_lista_com_as_etiquetas_do_web() {
    let (cenario, mut app) = cenario();
    let ui = &mut app.ui;
    let c = abrir_as_configuracoes(ui);
    let d = abrir_a_aba(ui, &c, false);
    assert!(d.lytParteSessao.visible(ui) && !d.lytPartePermissoes.visible(ui));

    // Os mesmos valores do `PATCH /dispositivo` (2.3).
    let computador = conversa_sistema::computador::descricao().nos_limites();
    assert_eq!(d.lblNomeDoComputador.text(ui), computador.nome);
    assert_eq!(d.lblModeloDaSessao.text(ui), "Desktop");
    assert_eq!(d.lblSistemaDaSessao.text(ui), computador.versao_so);
    assert_eq!(d.lblPlataformaDaSessao.text(ui), "Windows");
    assert_eq!(d.bdgSessaoAtiva.text(ui), "Ativo");

    assert!(esperar(ui, |ui| carregou(ui, &d)), "a lista chegou (fora da tela)");
    assert_eq!(
        linhas(ui, &d),
        [
            "# Microfones",
            "✓ Padrão do Windows",
            "○ Microfone (Realtek) [Padrão]",
            "○ Fone USB [Comunicação]",
            "# Saídas de áudio",
            "✓ Padrão do Windows",
            "○ Alto-falantes [Padrão]",
            "# Câmeras",
            "✓ A primeira câmera do Windows",
            "○ Webcam HD [Padrão]",
        ]
    );
    let etiqueta = VirtualList::part(ui, d.lstPerifericos.id, 3, d.bdgEtiquetaPeriferico.id).expect("a etiqueta");
    assert_eq!(Badge { id: etiqueta }.style(ui), BadgeStyle::Comunicacao);

    // "Atualizar lista": a câmera saiu do computador.
    let leituras = cenario.lista.leituras();
    cenario.lista.trocar(
        do_computador()
            .into_iter()
            .filter(|p| p.tipo != TipoDePeriferico::Camera)
            .collect(),
    );
    clicar(ui, d.btnAtualizarLista.id);
    assert!(
        esperar(ui, |ui| cenario.lista.leituras() > leituras && carregou(ui, &d)),
        "leu de novo"
    );
    let depois = linhas(ui, &d);
    assert_eq!(
        depois[depois.len() - 2..],
        [
            "✓ A primeira câmera do Windows",
            "- Nenhuma câmera ligada ao computador."
        ]
    );
    assert_eq!(d.btnAtualizarLista.text(ui), "Atualizar lista");
}

#[test]
fn escolher_o_microfone_guarda_vale_na_gravacao_e_o_desligado_vai_no_padrao() {
    let (cenario, mut app) = cenario();
    let ui = &mut app.ui;
    let c = abrir_as_configuracoes(ui);
    let d = abrir_a_aba(ui, &c, false);
    assert!(esperar(ui, |ui| carregou(ui, &d)));

    // O clique no "Fone USB" (a linha 3) escolhe; o Enter na saída também.
    let fone = cartao(ui, &d, 3);
    clicar(ui, fone);
    let saida = cartao(ui, &d, 6);
    ui.set_focus(saida);
    ui.key_down(
        saida,
        KeyEvent {
            key: Key::Enter,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    let escolhidos = cenario.nucleo.perifericos().escolhidos();
    assert_eq!(escolhidos.microfone.as_deref(), Some("Fone USB"));
    assert_eq!(escolhidos.saida.as_deref(), Some("Alto-falantes"), "o Enter escolhe");
    let vistas = linhas(ui, &d);
    assert_eq!(vistas[1], "○ Padrão do Windows");
    assert_eq!(vistas[3], "✓ Fone USB [Comunicação]");
    assert_eq!(vistas[6], "✓ Alto-falantes [Padrão]");
    let escolhido = cartao(ui, &d, 3);
    assert_eq!(Panel { id: escolhido }.style(ui), PanelStyle::PerifericoEscolhido);

    // A gravação abre o escolhido (o falso: nenhum microfone de verdade).
    let falso = MicrofoneFalso::novo();
    let entradas = EntradasFalsas::novas(&["Microfone (Realtek)", "Fone USB"], falso.clone());
    let microfone = MicrofoneEscolhido::novo(Arc::new(entradas.clone()), cenario.nucleo.perifericos().clone());
    drop(microfone.abrir().expect("abre"));
    // O fone desligado: a gravação vai no padrão, e a lista mostra o desligado.
    entradas.ligar(&["Microfone (Realtek)"]);
    drop(microfone.abrir().expect("abre"));
    assert_eq!(entradas.abertas(), ["Fone USB", ""]);
    cenario
        .lista
        .trocar(do_computador().into_iter().filter(|p| p.id != "Fone USB").collect());
    clicar(ui, d.btnAtualizarLista.id);
    assert!(esperar(ui, |ui| carregou(ui, &d) && d.lstPerifericos.item_count(ui) == 10));
    let vistas = linhas(ui, &d);
    assert_eq!(vistas[1], "✓ Padrão do Windows", "vale o padrão");
    assert_eq!(vistas[3], "○ Fone USB (desligado: vale o padrão até ele voltar)");
    // A linha do desligado não escolhe nada.
    let desligado = cartao(ui, &d, 3);
    clicar(ui, desligado);
    assert_eq!(
        cenario.nucleo.perifericos().escolhidos().microfone.as_deref(),
        Some("Fone USB")
    );

    // O "Padrão do Windows" volta ao padrão.
    let padrao = cartao(ui, &d, 1);
    clicar(ui, padrao);
    assert_eq!(cenario.nucleo.perifericos().escolhidos().microfone, None);

    // A escolha da saída ficou nas preferências (para a próxima abertura).
    let arquivo = cenario.pasta.path().join("preferencias.json");
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        let p = PreferenciasStore::abrir(arquivo.clone()).expect("preferências").ler();
        if p.saida_dos_sons.as_deref() == Some("Alto-falantes") && p.microfone_escolhido.is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("a escolha não chegou às preferências");
}

#[test]
fn as_permissoes_mostram_o_estado_e_cada_botao_abre_a_pagina_do_windows() {
    let (cenario, mut app) = cenario();
    let ui = &mut app.ui;
    cenario.permissoes.definir(|p| {
        p.microfone = AcessoAoAparelho::BloqueadoParaAreaDeTrabalho;
        p.notificacoes = AcessoAsNotificacoes::NaoConferidas;
    });
    let c = abrir_as_configuracoes(ui);
    let d = abrir_a_aba(ui, &c, true);
    assert!(d.lytPartePermissoes.visible(ui) && !d.lytParteSessao.visible(ui));
    assert!(
        esperar(ui, |ui| d.lytListaPermissoes.visible(ui)),
        "a leitura chegou (fora da tela)"
    );
    assert!(!d.lblVerificandoPermissoes.visible(ui));
    let estado = |ui: &Ui, selo: Badge, motivo: Label| {
        (
            selo.text(ui),
            selo.style(ui),
            motivo.visible(ui).then(|| motivo.text(ui)),
        )
    };
    assert_eq!(
        estado(ui, d.bdgMicrofone, d.lblMotivoMicrofone),
        (
            "Negada".into(),
            BadgeStyle::Negada,
            Some("Bloqueada porque os aplicativos da área de trabalho não podem acessar.".into())
        )
    );
    assert_eq!(
        estado(ui, d.bdgCamera, d.lblMotivoCamera),
        ("Concedida".into(), BadgeStyle::Permitida, None)
    );
    assert_eq!(
        estado(ui, d.bdgNotificacoes, d.lblMotivoNotificacoes),
        ("Indisponível".into(), BadgeStyle::NaoConferida, None)
    );

    for botao in [d.btnAbrirMicrofone, d.btnAbrirCamera, d.btnAbrirNotificacoes] {
        clicar(ui, botao.id);
    }
    assert_eq!(
        *cenario.abertos.lock().unwrap_or_else(PoisonError::into_inner),
        [
            "ms-settings:privacy-microphone",
            "ms-settings:privacy-webcam",
            "ms-settings:notifications"
        ]
    );

    // Desbloqueado no Windows e as notificações desligadas para o app: "Conferir de novo".
    cenario.permissoes.definir(|p| {
        p.microfone = AcessoAoAparelho::Permitido;
        p.notificacoes = AcessoAsNotificacoes::DesligadasParaOApp;
    });
    clicar(ui, d.btnConferirPermissoes.id);
    assert!(esperar(ui, |ui| d.bdgMicrofone.text(ui) == "Concedida"));
    assert_eq!(
        estado(ui, d.bdgNotificacoes, d.lblMotivoNotificacoes),
        (
            "Negada".into(),
            BadgeStyle::Negada,
            Some("Os toasts não aparecem enquanto elas estiverem desligadas para o Conversa.".into())
        )
    );
    // Sair da aba solta o form.
    clicar(ui, c.btnGrupoSobre.id);
    assert!(dispositivos::embutido(ui, c.pnlDispositivosEmbutido.id).is_none());
    let _ = FrmDispositivos::components_of;
}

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

/// As duas abas: a lista com o microfone escolhido e as permissões com uma negada. Não roda com
/// os outros: `cargo test -p conversa --test dispositivos fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_dispositivos() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    let (cenario, app) = cenario();
    cenario.permissoes.definir(|p| {
        p.microfone = AcessoAoAparelho::BloqueadoParaAreaDeTrabalho;
        p.notificacoes = AcessoAsNotificacoes::DesligadasParaOApp;
    });
    cenario
        .nucleo
        .perifericos()
        .escolher(TipoDePeriferico::Microfone, Some("Fone USB".into()));
    let mut h = app.headless();
    let c = abrir_as_configuracoes(&mut h.ui);
    let d = abrir_a_aba(&mut h.ui, &c, false);
    assert!(esperar(&mut h.ui, |ui| carregou(ui, &d)));
    gravar(&mut h, "dispositivos-sessao.png");
    let d = abrir_a_aba(&mut h.ui, &c, true);
    assert!(esperar(&mut h.ui, |ui| d.lytListaPermissoes.visible(ui)));
    gravar(&mut h, "dispositivos-permissoes.png");
}

//! Teste da 8.13 (`TODO.md`, FC-805, CFG-02, DSK-13; ≈ K `AparenciaTest.kt` e o `EscolherTema`
//! do `ConfiguracoesTela.kt`; W `composables/useTheme.ts`): a aba Aparência › Tema das
//! Configurações, sem janela de verdade, com o banco em memória, o socket falso, um servidor falso
//! e o tema do Windows falso (o `TemaDoWindowsFalso`: **nada lê nem escreve o registro**).
//!
//! - a aba mostra a escolha guardada no seletor ("Claro;Escuro;Seguir o Windows");
//! - "Escuro" troca o tema de todas as janelas abertas de uma vez (a principal com a lista, o chat,
//!   as Configurações e a janela da chamada recebida), com as cores escuras da paleta, e a janela
//!   que abre depois já nasce escura; a escolha vai às preferências; "Claro" volta;
//! - "Seguir o Windows" lê o tema dos apps do Windows e escuta a troca: o aviso troca o app (o
//!   escuro, o claro e o Windows sem o valor, que conta como claro); outra escolha para de
//!   escutar, e o aviso que chega depois dela não vale;
//! - o tema guardado vale ao abrir, antes de a primeira janela aparecer; sem o núcleo, o claro;
//! - o `conversa-escuro.json` tem só o cabeçalho (os estilos são os do claro).
//!
//! A troca do tema do Windows com o app aberto, de verdade, fica com o responsável (👤).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{Color, ComponentId, Key, KeyEvent, PropValue, Ui};
use conversa::generated::{FrmChamadaRecebida, FrmConfiguracoesComponents};
use conversa::telas::chamada::ligacao as chamada;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::configuracoes::tema::ligacao as tema;
use conversa_banco::Banco;
use conversa_chamada::{EstadoChamada, FaseChamada};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::aparencia::PreferenciaTema;
use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::tema_do_windows::TemaDoWindows;
use conversa_testes::{
    RespostaFalsa, ServidorHttpFalso, SocketFalso, TemaDoWindowsFalso, fixtures, sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-tema";
const EU: i64 = 7;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// O `fundo` da paleta do projeto (`docs/design/cores.md` §7.8): o claro e o escuro.
const FUNDO_CLARO: Color = Color::rgb(0xF5, 0xF5, 0xF5);
const FUNDO_ESCURO: Color = Color::rgb(0x32, 0x32, 0x32);
/// O `superficie`: o claro e o escuro.
const SUPERFICIE_CLARA: Color = Color::rgb(0xFF, 0xFF, 0xFF);
const SUPERFICIE_ESCURA: Color = Color::rgb(0x3C, 0x3C, 0x3C);
/// O `control` dos temas base do Aylis (fora da paleta do projeto): o "Windows 11 Light" e o
/// "Windows 11 Dark".
const CONTROLE_CLARO: Color = Color::rgb(0xFB, 0xFB, 0xFB);
const CONTROLE_ESCURO: Color = Color::rgb(0x2D, 0x2D, 0x2D);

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

/// O servidor falso: a lista da *fixture*, as mensagens da direta e o espaço do Perfil.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir(mensagens: String) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mensagens = Mutex::new(mensagens);
        http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
            ("GET", "/api/mensagens") => Some(RespostaFalsa::json(
                200,
                &mensagens.lock().unwrap_or_else(PoisonError::into_inner),
            )),
            ("GET", "/api/usuario/espaco") => Some(RespostaFalsa::json(200, &fixtures::ler("espaco.json"))),
            _ => sincronizacao_vazia(r),
        });
        Self { http }
    }
}

/// O núcleo com o banco em memória, as preferências na `pasta`, o servidor e o socket falsos e a
/// sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(preferencias(pasta)),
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
    });
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

fn preferencias(pasta: &Path) -> Arc<PreferenciasStore> {
    Arc::new(PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"))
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

/// O tema guardado no arquivo (a gravação é numa tarefa à parte).
fn esperar_no_arquivo(pasta: &Path, chave: &str) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        if preferencias(pasta).ler().tema.as_deref() == Some(chave) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

fn tecla(ui: &mut Ui, janela: ComponentId, evento: KeyEvent) {
    ui.key_down(janela, evento);
    ui.process_posted();
    ui.update_layout();
}

/// A janela principal aberta, na conta.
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

/// O Ctrl+, e o menu Aparência: a aba Tema.
fn abrir_o_tema(ui: &mut Ui, janela: ComponentId) -> FrmConfiguracoesComponents {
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
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    let c = configuracoes::aberto(ui).expect("as Configurações");
    assert!(ui.click(c.btnGrupoAparencia.id), "o menu Aparência");
    ui.process_posted();
    ui.update_layout();
    assert!(
        c.btnAbaTema.checked(ui) && c.lytAbaTema.visible(ui),
        "a aba Tema à mostra"
    );
    assert!(
        c.btnGrupoAparencia.checked(ui) && !c.btnGrupoConta.checked(ui),
        "o menu Aparência marcado, e só ele"
    );
    assert!(!c.estAbaEmDesenvolvimento.visible(ui), "a aba tem a tela dela");
    c
}

/// A pessoa escolhe no seletor pelo teclado (como as setas trocam a opção com o foco).
fn escolher(ui: &mut Ui, janela: ComponentId, c: &FrmConfiguracoesComponents, tecla_do_seletor: Key) {
    assert!(ui.set_focus(c.segTema.id), "o foco no seletor");
    tecla(
        ui,
        janela,
        KeyEvent {
            key: tecla_do_seletor,
            ..KeyEvent::default()
        },
    );
}

/// O estado de uma chamada tocando, sem o gerenciador (a janela abre pelo `ao_mudar`).
fn tocando() -> EstadoChamada {
    let participante = |usuario_id: i64, nome: &str| ParticipanteChamada {
        usuario_id,
        nome: nome.into(),
        status: StatusParticipante::Pendente,
        entrou_em: None,
        saiu_em: None,
        recusou_em: None,
    };
    EstadoChamada {
        fase: FaseChamada::Recebendo,
        chamada_id: Some(20),
        dados: Some(Chamada {
            id: 20,
            tipo: TipoChamada::Audio,
            status: StatusChamada::Pendente,
            criado_em: None,
            criado_por: Some(8),
            iniciada: None,
            finalizada: None,
            conversa_chat_id: None,
            participantes: vec![participante(7, "Ana Souza"), participante(8, "Bruno Lima")],
        }),
        tipo: TipoChamada::Audio,
        remetente_id: Some(8),
        ..EstadoChamada::default()
    }
}

/// A janela da chamada recebida, aberta.
fn abrir_a_chamada(ui: &mut Ui) -> ComponentId {
    chamada::ao_mudar(ui, &tocando());
    let (form, _) = chamada::aberta(ui).expect("a janela da chamada");
    assert!(FrmChamadaRecebida::components_of(ui, form).is_some());
    form
}

/// Uma mensagem de texto da direta, `minutos` atrás.
fn mensagem(id: i64, remetente: (i64, &str), minutos: i64, texto: &str) -> serde_json::Value {
    let quando = time::OffsetDateTime::now_utc() - time::Duration::minutes(minutos);
    let inserida = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
        quando.year(),
        u8::from(quando.month()),
        quando.day(),
        quando.hour(),
        quando.minute(),
        quando.second()
    );
    serde_json::json!({
        "id": id,
        "remetente_id": remetente.0,
        "remetente": remetente.1,
        "conversa_id": DIRETA,
        "inserida": inserida,
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 100 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

fn conversa_da_direta() -> String {
    let (bruno, ana) = ((8, "Bruno Lima"), (7, "Ana Souza"));
    serde_json::Value::from(vec![
        mensagem(1, bruno, 40, "Oi, Ana! Viu o relatório que mandei ontem?"),
        mensagem(2, ana, 38, "Vi, sim. Ficou **ótimo**, só faltou a tabela do fim."),
        mensagem(3, bruno, 35, "Boa! Mando a tabela hoje à tarde."),
        mensagem(4, ana, 5, "Combinado. Até já!"),
    ])
    .to_string()
}

/// As cores escritas com nome da paleta nos componentes do `form` (o `fill`, o `text_color` e o
/// `stroke` do JSON e os postos pelo código com nome): (componente, propriedade, nome, valor).
/// O valor é o do campo do componente (o `get_prop` do `Ui` devolve o nome, não a cor).
fn cores_com_nome(ui: &Ui, form: ComponentId) -> Vec<(ComponentId, &'static str, String, PropValue)> {
    let mut saida = Vec::new();
    let mut pendentes = vec![form];
    while let Some(id) = pendentes.pop() {
        for prop in ["fill", "text_color", "stroke"] {
            if let Some(nome) = ui.color_name(id, prop) {
                let valor = ui
                    .component(id)
                    .and_then(|componente| aylis::core::component::read_prop(componente, prop))
                    .unwrap_or_default();
                saida.push((id, prop, nome.to_owned(), valor));
            }
        }
        pendentes.extend_from_slice(ui.children(id));
    }
    saida
}

/// Toda cor com nome do `form` está com o valor do tema de agora. Devolve os valores.
fn conferir_as_cores(ui: &Ui, form: ComponentId, qual: &str) -> Vec<PropValue> {
    let cores = cores_com_nome(ui, form);
    assert!(!cores.is_empty(), "{qual}: o form tem cores da paleta");
    for (id, prop, nome, valor) in &cores {
        assert_eq!(
            *valor,
            PropValue::Color(ui.theme().color(nome)),
            "{qual}: o {prop} de {id:?} ({nome}) com o valor do tema de agora"
        );
    }
    cores.into_iter().map(|(_, _, _, valor)| valor).collect()
}

/// Quantas cores mudaram de um tema para o outro.
fn mudaram(antes: &[PropValue], depois: &[PropValue]) -> usize {
    antes.iter().zip(depois).filter(|(a, d)| a != d).count()
}

#[test]
fn o_escuro_troca_todas_as_janelas_abertas_e_o_claro_volta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(conversa_da_direta()));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let conversa = chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    let recebida = abrir_a_chamada(ui);
    let c = abrir_o_tema(ui, janela);
    let janelas = [
        ("a principal", janela),
        ("o chat", conversa),
        ("as Configurações", c.form.id),
        ("a chamada recebida", recebida),
    ];

    // O claro de sempre: o seletor no "Claro" e as cores claras da paleta.
    assert_eq!(c.segTema.item_index(ui), 0, "o seletor no Claro");
    assert!(!ui.theme().dark);
    assert_eq!(ui.theme().color("fundo"), FUNDO_CLARO);
    let claras: Vec<Vec<PropValue>> = janelas
        .iter()
        .map(|(qual, form)| conferir_as_cores(ui, *form, qual))
        .collect();

    // "Escuro" (a seta para a direita): todas as janelas abertas trocam de uma vez.
    escolher(ui, janela, &c, Key::Right);
    assert_eq!(c.segTema.item_index(ui), 1);
    assert!(ui.theme().dark, "o tema das janelas é o escuro");
    assert_eq!(ui.theme().name, "Conversa Escuro");
    assert_eq!(ui.theme().color("fundo"), FUNDO_ESCURO, "o fundo escuro da paleta");
    assert_eq!(ui.theme().color("superficie"), SUPERFICIE_ESCURA);
    assert_eq!(
        ui.theme().color("background"),
        FUNDO_ESCURO,
        "os papéis do Aylis seguem a paleta"
    );
    assert_eq!(
        ui.theme().color("control"),
        CONTROLE_ESCURO,
        "o que a paleta não cobre vem do tema base escuro"
    );
    assert!(
        ui.theme().styles.contains_key("Panel.secao_configuracoes"),
        "os estilos do app continuam no escuro"
    );
    for ((qual, form), clara) in janelas.iter().zip(&claras) {
        let escura = conferir_as_cores(ui, *form, qual);
        assert!(mudaram(clara, &escura) > 0, "{qual}: as cores mudaram");
    }
    assert_eq!(tema::escolhido(ui), PreferenciaTema::Escuro);
    assert!(
        esperar_no_arquivo(pasta.path(), "escuro"),
        "a escolha vai às preferências"
    );

    // A janela que abre depois já nasce escura (a da chamada, de novo).
    let recebida_escura = conferir_as_cores(ui, recebida, "a chamada recebida");
    chamada::ao_mudar(ui, &EstadoChamada::default());
    let outra = abrir_a_chamada(ui);
    assert_eq!(
        conferir_as_cores(ui, outra, "a chamada que abriu depois"),
        recebida_escura,
        "a janela nova nasce escura"
    );

    // "Claro" (a seta para a esquerda): volta tudo.
    escolher(ui, janela, &c, Key::Left);
    assert!(!ui.theme().dark);
    assert_eq!(ui.theme().color("fundo"), FUNDO_CLARO);
    assert_eq!(ui.theme().color("superficie"), SUPERFICIE_CLARA);
    assert_eq!(ui.theme().color("control"), CONTROLE_CLARO);
    for ((qual, form), clara) in janelas.iter().zip(&claras).take(3) {
        assert_eq!(
            conferir_as_cores(ui, *form, qual),
            *clara,
            "{qual}: as cores claras de novo"
        );
    }
    assert!(esperar_no_arquivo(pasta.path(), "claro"));
}

#[test]
fn seguir_o_windows_escuta_a_troca_e_outra_escolha_para_de_escutar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir("[]".into()));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    let ui = &mut app.ui;
    let windows = TemaDoWindowsFalso::novo(Some(true));
    tema::usar_o_tema_do_windows(ui, Some(Arc::new(windows.clone()) as Arc<dyn TemaDoWindows>));
    let janela = abrir_a_janela(ui);
    let c = abrir_o_tema(ui, janela);

    // No "Claro", o Windows escuro não muda nada, e ninguém escuta.
    assert!(!ui.theme().dark);
    assert_eq!(windows.escutas(), 0, "sem o Seguir o Windows, sem escuta");

    // "Seguir o Windows" (o End): o Windows está no escuro, e a escuta liga.
    escolher(ui, janela, &c, Key::End);
    assert_eq!(c.segTema.item_index(ui), 2);
    assert!(ui.theme().dark, "o escuro do Windows");
    assert_eq!(windows.escutas(), 1, "a escuta ligada");
    assert!(tema::escutando_o_windows(ui));
    assert!(esperar_no_arquivo(pasta.path(), "sistema"));

    // A pessoa troca o modo dos apps do Windows: o app acompanha (o sem valor conta como claro).
    for (no_escuro, escuro) in [
        (Some(false), false),
        (Some(true), true),
        (None, false),
        (Some(true), true),
    ] {
        windows.trocar(no_escuro);
        assert!(
            esperar(ui, |ui| ui.theme().dark == escuro),
            "o Windows {no_escuro:?} deixa o app escuro = {escuro}"
        );
    }
    assert_eq!(windows.escutas(), 1, "a mesma escuta o tempo todo");

    // O aviso que chega depois de a pessoa escolher outro tema não vale: o Windows fica claro e,
    // antes de a tela tratar o aviso, a pessoa escolhe "Escuro".
    windows.trocar(Some(false));
    escolher(ui, janela, &c, Key::Left);
    ui.process_posted();
    assert_eq!(tema::escolhido(ui), PreferenciaTema::Escuro);
    assert!(ui.theme().dark, "o Escuro fica, com o Windows claro");
    assert_eq!(windows.escutas(), 0, "a escuta caiu");
    assert!(!tema::escutando_o_windows(ui));
    windows.trocar(Some(true));
    windows.trocar(Some(false));
    ui.process_posted();
    assert!(ui.theme().dark, "sem escuta, o Windows não mexe no app");

    // "Claro".
    escolher(ui, janela, &c, Key::Left);
    assert!(!ui.theme().dark);
    assert_eq!(windows.escutas(), 0);
    assert!(esperar_no_arquivo(pasta.path(), "claro"));
}

#[test]
fn o_tema_guardado_vale_ao_abrir_e_sem_o_nucleo_fica_o_claro() {
    // Sem o núcleo (os testes de tela antigos): o claro.
    let app = conversa::app().expect("o app abre");
    assert!(!app.ui.theme().dark);
    assert_eq!(tema::escolhido(&app.ui), PreferenciaTema::Claro);
    drop(app);

    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir("[]".into()));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    std::fs::write(pasta.path().join("preferencias.json"), r#"{"tema":"escuro"}"#).expect("as preferências");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let app = conversa::app_com(nucleo).expect("o app abre");
    assert!(app.ui.theme().dark, "o escuro guardado vale antes de a janela aparecer");
    assert_eq!(app.ui.theme().color("fundo"), FUNDO_ESCURO);
    drop(app);

    // O "Seguir o Windows" guardado: o claro até o `main` dar o Windows; com ele, o tema dele.
    let socket = SocketFalso::novo();
    let outra_pasta = tempfile::tempdir().expect("pasta");
    std::fs::write(outra_pasta.path().join("preferencias.json"), r#"{"tema":"sistema"}"#).expect("as preferências");
    let nucleo = nucleo_na_conta(&rt, outra_pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    assert!(!app.ui.theme().dark, "sem o Windows, o claro");
    let windows = TemaDoWindowsFalso::novo(Some(true));
    tema::usar_o_tema_do_windows(&mut app.ui, Some(Arc::new(windows.clone()) as Arc<dyn TemaDoWindows>));
    assert!(app.ui.theme().dark, "o escuro do Windows");
    assert_eq!(
        (windows.escutas(), windows.leituras()),
        (1, 1),
        "uma escuta e uma leitura"
    );
    // A aba mostra a escolha guardada no seletor.
    let janela = abrir_a_janela(&mut app.ui);
    let c = abrir_o_tema(&mut app.ui, janela);
    assert_eq!(c.segTema.item_index(&app.ui), 2, "o seletor no Seguir o Windows");
    drop(app);
    assert_eq!(windows.escutas(), 0, "a escuta cai com o app");
}

#[test]
fn o_arquivo_do_escuro_tem_so_o_cabecalho_da_mesma_familia() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("themes");
    let ler = |nome: &str| -> serde_json::Value {
        let texto = std::fs::read_to_string(pasta.join(nome)).expect("o tema");
        serde_json::from_str(&texto).expect("o JSON do tema")
    };
    let (claro, escuro) = (ler("conversa-claro.json"), ler("conversa-escuro.json"));
    let chaves: Vec<&str> = escuro
        .as_object()
        .expect("um objeto")
        .keys()
        .map(String::as_str)
        .collect();
    assert!(
        chaves
            .iter()
            .all(|k| ["$schema", "name", "base", "family", "dark", "colors"].contains(k)),
        "só o cabecalho e as cores (os estilos e as fontes são os do claro): {chaves:?}"
    );
    assert_eq!(
        escuro["family"], claro["family"],
        "a mesma família (a IDE junta os dois)"
    );
    assert_eq!((&escuro["dark"], &claro["dark"]), (&true.into(), &false.into()));
    assert_eq!(escuro["base"], "Windows 11 Dark", "o escuro do tema base do claro");
    assert_eq!(claro["base"], "Windows 11 Light");
    let lido = aylis::json::load_theme(&escuro.to_string()).expect("o Aylis lê o escuro");
    assert!(lido.dark);
}

// --- As fotos ---

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

fn assentar(h: &mut aylis::headless::Headless) {
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn gravar(h: &mut aylis::headless::Headless, nome: &str) {
    assentar(h);
    // As transições do marcado (o menu, a barra) andam com o relógio da janela sem tela: sem isto,
    // a foto pega o botão de antes ainda marcado.
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(pasta_das_fotos().join(nome), png).expect("a foto gravada");
}

/// As fotos no escuro: a principal com a lista, o chat, as Configurações (o Perfil e a aba Tema)
/// e a chamada recebida. Não rodam com os outros: `cargo test -p conversa --test tema fotos --
/// --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_tema_escuro() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(conversa_da_direta()));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    std::fs::write(pasta.path().join("preferencias.json"), r#"{"tema":"escuro"}"#).expect("as preferências");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    assert!(h.ui.theme().dark);
    let principal = h.ui.find_path("frmPrincipal").expect("form principal");
    gravar(&mut h, "escuro-principal.png");

    chat::abrir(&mut h.ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(&mut h.ui, |ui| c.lstMensagens.item_count(ui) == 4),
        "as quatro mensagens"
    );
    gravar(&mut h, "escuro-chat.png");

    let teclas = KeyEvent {
        key: Key::Char(','),
        modifiers: aylis::core::Modifiers {
            ctrl: true,
            ..aylis::core::Modifiers::default()
        },
        ..KeyEvent::default()
    };
    h.ui.key_down(principal, teclas);
    assert!(esperar(&mut h.ui, |ui| configuracoes::aberto(ui).is_some()));
    let conf = configuracoes::aberto(&h.ui).expect("as Configurações");
    gravar(&mut h, "escuro-configuracoes.png");
    assert!(h.ui.click(conf.btnGrupoAparencia.id));
    assentar(&mut h);
    assert!(
        conf.btnGrupoAparencia.checked(&h.ui) && !conf.btnGrupoConta.checked(&h.ui),
        "o menu Aparência marcado, e só ele"
    );
    gravar(&mut h, "escuro-tema.png");

    let recebida = abrir_a_chamada(&mut h.ui);
    h.set_form(recebida);
    gravar(&mut h, "escuro-chamada-recebida.png");
}

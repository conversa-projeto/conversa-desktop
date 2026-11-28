//! Teste da 8.22 e da 9.12 (`TODO.md`, FC-821, CFG-10; W `utils/temasPredefinidos.ts` e
//! `components/ConfiguracaoCores.vue`): os temas prontos e as cores dos balões, na aba Aparência ›
//! Tema das Configurações, sem janela de verdade, com o banco em memória, o socket falso e um
//! servidor falso.
//!
//! - o quadro das cores entra na aba, embaixo do "Tema", com o "Padrão" no seletor;
//! - "WhatsApp" troca as cores de todas as janelas abertas de uma vez (a principal com o chat, as
//!   Configurações e a janela da chamada recebida): a `primaria` (e o papel `primary` do Aylis que
//!   a cita), os balões e os fundos do tema, no claro e no escuro; a janela que abre depois já
//!   nasce com elas; a escolha vai às preferências; o "Padrão" volta à paleta do `cores.md`;
//! - o tema pronto guardado vale ao abrir, antes de a primeira janela aparecer; sem o núcleo, o
//!   "Padrão";
//! - as cores editadas à mão (9.12, FC-904, CFG-05; W `useCoresPersonalizadas.ts`): todo token
//!   editável tem o campo dele; a cor editada vale em todas as janelas, só no tema em que foi
//!   editada, e vai às preferências; "Restaurar grupo" e "Restaurar todas" voltam às do tema
//!   pronto; escolher um tema pronto apaga as editadas.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{Color, ComponentId, Key, KeyEvent, PropValue, Ui};
use conversa::generated::{FrmChamadaRecebida, FrmConfiguracoesComponents};
use conversa::telas::chamada::ligacao as chamada;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::configuracoes::cores::ligacao as cores;
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::configuracoes::tema::ligacao as tema;
use conversa_banco::Banco;
use conversa_chamada::{EstadoChamada, FaseChamada};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);

const SENHA: &str = "senha-do-teste-do-tema";

const EU: i64 = 7;

/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;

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

/// Uma cor escrita em hex (as do `temasPredefinidos.ts` e as da paleta).
fn cor(hex: &str) -> Color {
    Color::from_hex(hex).expect("um hex")
}

/// O tema pronto guardado no arquivo (a gravação é numa tarefa à parte).
fn esperar_no_arquivo(pasta: &Path, chave: &str) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        if preferencias(pasta).ler().tema_pronto.as_deref() == Some(chave) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

/// A pessoa escolhe no seletor pelo teclado (as setas trocam a opção com o foco).
fn escolher(ui: &mut Ui, janela: ComponentId, seletor: ComponentId, tecla_do_seletor: Key) {
    assert!(ui.set_focus(seletor), "o foco no seletor");
    tecla(
        ui,
        janela,
        KeyEvent {
            key: tecla_do_seletor,
            ..KeyEvent::default()
        },
    );
}

#[test]
fn o_tema_pronto_troca_as_cores_de_todas_as_janelas_e_o_padrao_volta() {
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

    // O quadro das cores embaixo do "Tema", com o "Padrão": a paleta do `cores.md`.
    let q = cores::aberto(ui).expect("o quadro das cores na aba Tema");
    assert!(q.pnlTemaPronto.visible(ui));
    assert_eq!(q.segTemaPronto.item_index(ui), 0, "o seletor no Padrão");
    assert_eq!(tema::tema_pronto_escolhido(ui).id, "padrao");
    assert_eq!(ui.theme().color("primaria"), cor("#007FFF"));
    assert_eq!(ui.theme().color("bolha_propria"), cor("#0066CC"));
    let mut janelas = [
        ("a principal", janela),
        ("o chat", conversa),
        ("as Configurações", c.form.id),
        ("o quadro das cores", q.form.id),
        ("a chamada recebida", recebida),
    ];
    let padrao: Vec<Vec<PropValue>> = janelas
        .iter()
        .map(|(qual, form)| conferir_as_cores(ui, *form, qual))
        .collect();

    // "WhatsApp" (duas setas para a direita): todas as janelas trocam de uma vez.
    escolher(ui, janela, q.segTemaPronto.id, Key::Right);
    assert_eq!(tema::tema_pronto_escolhido(ui).id, "teams", "uma seta: o Teams");
    escolher(ui, janela, q.segTemaPronto.id, Key::Right);
    assert_eq!(q.segTemaPronto.item_index(ui), 2);
    assert_eq!(tema::tema_pronto_escolhido(ui).id, "whatsapp");
    let verde = cor("#00a884");
    assert_eq!(ui.theme().color("primaria"), verde, "a cor principal do tema");
    assert_eq!(ui.theme().color("primary"), verde, "o papel do Aylis segue a primaria");
    assert_eq!(
        ui.theme().color("bolha_propria"),
        cor("#d9fdd3"),
        "o balão enviado do web"
    );
    assert_eq!(ui.theme().color("texto_bolha_propria"), cor("#111b21"));
    assert_eq!(
        ui.theme().color("bolha_outro"),
        cor("#ffffff"),
        "o balão recebido do web"
    );
    assert_eq!(ui.theme().color("fundo"), cor("#f5f2ea"), "a área das mensagens");
    assert_eq!(
        ui.theme().color("texto_primario"),
        cor("#2C2F30"),
        "os textos ficam os do Conversa"
    );
    for ((qual, form), antes) in janelas.iter().zip(&padrao) {
        let depois = conferir_as_cores(ui, *form, qual);
        // A chamada recebida pode não usar os tokens que o WhatsApp claro troca (a superfície é a
        // mesma branca): basta estar com os valores de agora.
        if *form != recebida {
            assert!(mudaram(antes, &depois) > 0, "{qual}: as cores mudaram");
        }
    }
    let amostra = cores_com_nome(ui, q.form.id)
        .into_iter()
        .find(|(id, prop, _, _)| *id == q.pnlAmostraEnviada.id && *prop == "fill")
        .map(|(_, _, _, valor)| valor);
    assert_eq!(
        amostra,
        Some(PropValue::Color(cor("#d9fdd3"))),
        "a amostra do balão enviado"
    );
    assert!(
        esperar_no_arquivo(pasta.path(), "whatsapp"),
        "a escolha vai às preferências"
    );

    // A janela que abre depois já nasce com as cores do tema.
    chamada::ao_mudar(ui, &EstadoChamada::default());
    let outra = abrir_a_chamada(ui);
    conferir_as_cores(ui, outra, "a chamada que abriu depois");
    janelas[4] = ("a chamada que abriu depois", outra);

    // O escuro (a seta no seletor do "Tema"): as cores escuras do mesmo tema.
    escolher(ui, janela, c.segTema.id, Key::Right);
    assert!(ui.theme().dark);
    assert_eq!(ui.theme().color("bolha_propria"), cor("#144d37"));
    assert_eq!(ui.theme().color("bolha_outro"), cor("#242626"));
    assert_eq!(ui.theme().color("fundo"), cor("#171717"));
    assert_eq!(ui.theme().color("primary"), verde);
    conferir_as_cores(ui, q.form.id, "o quadro das cores no escuro");
    assert_eq!(q.segTemaPronto.item_index(ui), 2, "o tema pronto fica");

    // O claro e o "Padrão" de novo: a paleta do `cores.md`.
    escolher(ui, janela, c.segTema.id, Key::Left);
    assert!(!ui.theme().dark);
    escolher(ui, janela, q.segTemaPronto.id, Key::Left);
    escolher(ui, janela, q.segTemaPronto.id, Key::Left);
    assert_eq!(q.segTemaPronto.item_index(ui), 0);
    assert_eq!(tema::tema_pronto_escolhido(ui).id, "padrao");
    assert_eq!(ui.theme().color("primaria"), cor("#007FFF"));
    assert_eq!(ui.theme().color("primary"), cor("#007FFF"));
    assert_eq!(ui.theme().color("bolha_propria"), cor("#0066CC"));
    assert_eq!(ui.theme().color("bolha_outro"), cor("#E6E8EA"));
    assert_eq!(ui.theme().color("fundo"), cor("#F5F6F7"));
    for ((qual, form), antes) in janelas.iter().zip(&padrao) {
        assert_eq!(&conferir_as_cores(ui, *form, qual), antes, "{qual}: as cores de antes");
    }
    assert!(esperar_no_arquivo(pasta.path(), "padrao"));
}

#[test]
fn o_tema_pronto_guardado_vale_ao_abrir_e_sem_o_nucleo_e_o_padrao() {
    // Sem o núcleo (os testes de tela antigos): o "Padrão".
    let app = conversa::app().expect("o app abre");
    assert_eq!(tema::tema_pronto_escolhido(&app.ui).id, "padrao");
    assert_eq!(app.ui.theme().color("primaria"), cor("#007FFF"));
    drop(app);

    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir("[]".into()));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    std::fs::write(
        pasta.path().join("preferencias.json"),
        r#"{"tema":"escuro","tema_pronto":"teams"}"#,
    )
    .expect("as preferências");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    assert!(app.ui.theme().dark, "o escuro guardado");
    assert_eq!(
        app.ui.theme().color("bolha_outro"),
        cor("#292929"),
        "o balão recebido do Teams escuro, antes de a janela aparecer"
    );
    assert_eq!(app.ui.theme().color("primaria"), cor("#7f85f5"));
    assert_eq!(app.ui.theme().color("fundo"), cor("#141414"));

    // A aba abre com o seletor no Teams.
    let janela = abrir_a_janela(&mut app.ui);
    abrir_o_tema(&mut app.ui, janela);
    let q = cores::aberto(&app.ui).expect("o quadro das cores");
    assert_eq!(q.segTemaPronto.item_index(&app.ui), 1, "o seletor no Teams");
}

/// O nome do campo de cor do token no quadro (`bolha_propria` → `corBolhaPropria`).
fn campo_do_token(token: &str) -> String {
    let mut nome = String::from("cor");
    for parte in token.split('_') {
        let mut letras = parte.chars();
        if let Some(primeira) = letras.next() {
            nome.extend(primeira.to_uppercase());
            nome.push_str(letras.as_str());
        }
    }
    nome
}

/// A cor editada guardada no arquivo, no `modo` (a gravação é numa tarefa à parte).
fn esperar_a_cor_no_arquivo(pasta: &Path, modo: &str, token: &str, cor: Option<&str>) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        let guardada = preferencias(pasta)
            .ler()
            .cores_personalizadas
            .get(modo)
            .and_then(|cores| cores.get(token).cloned());
        if guardada.as_deref() == cor {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

/// A pessoa escolhe a cor no campo (o `ColorPicker` põe a cor no campo e avisa o `on_change`, como
/// o valor posto pelo código).
fn editar(ui: &mut Ui, campo: conversa::generated::ColorEdit, cor: &str) {
    campo.set_color(ui, aylis::prelude::handles::ColorRef::token(cor));
    ui.process_posted();
    ui.update_layout();
}

/// A 9.12: uma cor editada vale em todas as janelas, só no tema em que foi editada; "Restaurar
/// grupo" e "Restaurar todas" voltam às do tema pronto; escolher um tema pronto apaga as editadas.
#[test]
fn uma_cor_editada_vale_em_todas_as_janelas_e_restaurar_volta() {
    use conversa_modelo::cores_personalizadas::GRUPOS_DE_CORES;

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
    let q = cores::aberto(ui).expect("o quadro das cores");

    // Todo token editável do modelo tem o campo dele no quadro, com a cor de agora.
    for grupo in &GRUPOS_DE_CORES {
        for tom in grupo.tons {
            assert!(
                ui.find_in(q.form.id, &campo_do_token(tom.token)).is_some(),
                "o campo de {} no quadro",
                tom.token
            );
        }
    }
    assert!(!q.btnRestaurarCores.enabled(ui), "nada a restaurar");
    assert!(!q.btnRestaurarBaloes.visible(ui));

    // O balão enviado rosa, no claro: todas as janelas.
    let rosa = cor("#ffc0cb");
    editar(ui, q.corBolhaPropria, "#FFC0CB");
    assert_eq!(ui.theme().color("bolha_propria"), rosa, "vale na hora");
    for (qual, form) in [
        ("a principal", janela),
        ("o chat", conversa),
        ("as Configurações", c.form.id),
        ("a chamada recebida", recebida),
    ] {
        conferir_as_cores(ui, form, qual);
    }
    assert!(q.btnRestaurarBaloes.visible(ui), "o grupo dos balões editado");
    assert!(!q.btnRestaurarPrincipal.visible(ui));
    assert!(q.btnRestaurarCores.enabled(ui));
    assert!(esperar_a_cor_no_arquivo(
        pasta.path(),
        "claro",
        "bolha_propria",
        Some("#ffc0cb")
    ));

    // A cor de agora de novo (o `on_change` que volta da tela) não grava nada.
    editar(ui, q.corFundo, "#F5F6F7");
    assert!(!tema::cores_personalizadas(ui).claro.contains_key("fundo"));

    // No escuro, a editada no claro não vale, e o quadro diz o tema que edita.
    escolher(ui, janela, c.segTema.id, Key::Right);
    assert!(ui.theme().dark);
    assert_eq!(
        ui.theme().color("bolha_propria"),
        cor("#0066CC"),
        "o da paleta (o mesmo nos dois modos)"
    );
    assert!(!q.btnRestaurarBaloes.visible(ui), "nada editado no escuro");
    assert!(q.lblEditandoCores.text(ui).contains("escuro"));
    escolher(ui, janela, c.segTema.id, Key::Left);
    assert_eq!(ui.theme().color("bolha_propria"), rosa, "a do claro volta com o claro");
    assert!(q.lblEditandoCores.text(ui).contains("claro"));

    // "Restaurar grupo": a do tema pronto (o "Padrão": a paleta).
    assert!(ui.click(q.btnRestaurarBaloes.id));
    ui.process_posted();
    assert_eq!(ui.theme().color("bolha_propria"), cor("#0066CC"));
    assert!(!q.btnRestaurarBaloes.visible(ui));
    assert!(esperar_a_cor_no_arquivo(pasta.path(), "claro", "bolha_propria", None));

    // Escolher um tema pronto apaga as editadas (como no web).
    editar(ui, q.corPrimaria, "#AA00AA");
    assert_eq!(ui.theme().color("primaria"), cor("#aa00aa"));
    assert_eq!(ui.theme().color("primary"), cor("#aa00aa"), "o papel do Aylis segue");
    escolher(ui, janela, q.segTemaPronto.id, Key::Right);
    escolher(ui, janela, q.segTemaPronto.id, Key::Right);
    assert_eq!(tema::tema_pronto_escolhido(ui).id, "whatsapp");
    assert_eq!(ui.theme().color("primaria"), cor("#00a884"), "a do tema pronto");
    assert!(tema::cores_personalizadas(ui).claro.is_empty());
    assert!(!q.btnRestaurarCores.enabled(ui));

    // "Restaurar todas": a editada por cima do WhatsApp volta à dele.
    editar(ui, q.corFundo, "#101010");
    assert_eq!(ui.theme().color("fundo"), cor("#101010"));
    assert!(ui.click(q.btnRestaurarCores.id));
    ui.process_posted();
    assert_eq!(ui.theme().color("fundo"), cor("#f5f2ea"), "o fundo do WhatsApp");
    assert!(!q.btnRestaurarCores.enabled(ui));
}

/// As fotos dos temas prontos: a aba Tema e o chat no WhatsApp claro e no Messenger escuro. Não
/// rodam com os outros: `cargo test -p conversa --test temas_prontos fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_temas_prontos() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    for (preferencias_json, nome) in [
        (r#"{"tema":"claro","tema_pronto":"whatsapp"}"#, "whatsapp-claro"),
        (r#"{"tema":"escuro","tema_pronto":"messenger"}"#, "messenger-escuro"),
    ] {
        let rt = runtime();
        let servidor = rt.block_on(Servidor::subir(conversa_da_direta()));
        let socket = SocketFalso::novo();
        let pasta = tempfile::tempdir().expect("pasta");
        std::fs::write(pasta.path().join("preferencias.json"), preferencias_json).expect("as preferências");
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
        let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
        let principal = h.ui.find_path("frmPrincipal").expect("form principal");

        chat::abrir(&mut h.ui, &nucleo, DIRETA).expect("o chat abre");
        let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
        assert!(
            esperar(&mut h.ui, |ui| c.lstMensagens.item_count(ui) == 4),
            "as quatro mensagens"
        );
        gravar(&mut h, &format!("tema-pronto-{nome}-chat.png"));

        tecla(
            &mut h.ui,
            principal,
            KeyEvent {
                key: Key::Char(','),
                modifiers: aylis::core::Modifiers {
                    ctrl: true,
                    ..aylis::core::Modifiers::default()
                },
                ..KeyEvent::default()
            },
        );
        assert!(esperar(&mut h.ui, |ui| configuracoes::aberto(ui).is_some()));
        let conf = configuracoes::aberto(&h.ui).expect("as Configurações");
        assert!(h.ui.click(conf.btnGrupoAparencia.id));
        assentar(&mut h);
        assert!(cores::aberto(&h.ui).is_some(), "o quadro das cores");
        gravar(&mut h, &format!("tema-pronto-{nome}-aba.png"));
    }
}

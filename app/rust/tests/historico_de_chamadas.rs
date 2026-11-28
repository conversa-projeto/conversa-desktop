//! Teste da 6.16 (`TODO.md`, FC-715, CHA-22; W `components/ChamadaHistorico.vue`, K
//! `feature/chamada` `HistoricoChamadas.kt`): o histórico na seção Chamadas da barra, sem janela de
//! verdade, com o banco em memória, o socket falso e um servidor falso (nada sai da máquina).
//!
//! - a seção pede o `GET /chamadas` (com `participante=0` e o período vazio) na primeira vez e a
//!   cada volta; as chamadas vêm em grupos "Hoje", "Ontem" e a data, com a seta, o nome (o
//!   "Grupo (N)"), a hora e o tipo com a duração ou a situação; a perdida em vermelho;
//! - "Perdidas" deixa só as recebidas em que eu não entrei, e a busca filtra pelo nome de quem
//!   participou; sem nenhuma, os textos do web;
//! - o "De" e o "Até" pedem de novo, com o começo do dia local em UTC e o dia UTC em que o "Até"
//!   local acaba, e a tela corta o que passa;
//! - o clique na chamada abre a conversa dela no Chat; o "Ligar novamente" aparece só para quem
//!   pode ligar daquele tipo (o clique liga: `iniciar_chamada.rs`, 6.6);
//! - a falha mostra o "Tentar de novo"; o fim da sessão tira o histórico.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa::generated::{Button, FrmChamadasComponents, FrmEstado, FrmPrincipal, Icon, Label, Panel};
use conversa::telas::chamadas::ligacao as historico;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::{mostrar_secao, secao_atual};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::historico_chamadas::PeriodoDoHistorico;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};
use time::{Date, Duration as Intervalo, OffsetDateTime, PrimitiveDateTime, Time};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-historico";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
const CARLA: i64 = 10;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// O grupo "Projeto" da *fixture*.
const GRUPO: i64 = 44;
const ROTA: &str = "/api/chamadas";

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

/// Hoje, no fuso deste computador (o da tela).
fn hoje() -> Date {
    let agora = OffsetDateTime::now_utc();
    agora.to_offset(conversa_registro::fuso_local(agora)).date()
}

/// `dias` atrás, às `hora`:`minuto` locais, em UTC com o `Z` do servidor.
fn quando(dias: i64, hora: u8, minuto: u8) -> String {
    let dia = hoje() - Intervalo::days(dias);
    let local = PrimitiveDateTime::new(dia, Time::from_hms(hora, minuto, 0).expect("hora"));
    let utc = local
        .assume_offset(conversa_registro::fuso_local(local.assume_utc()))
        .to_offset(time::UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:00.000Z",
        utc.year(),
        u8::from(utc.month()),
        utc.day(),
        utc.hour(),
        utc.minute()
    )
}

fn participante(id: i64, nome: &str, status: i32) -> Value {
    json!({ "usuario_id": id, "nome": nome, "status": status, "duracao": null, "avatar_url": null })
}

/// O histórico do servidor falso, da mais recente para a mais antiga:
/// - 1: hoje 12:00, vídeo que eu fiz com o Bruno, 2:05;
/// - 2: hoje 11:00, o Bruno ligou e eu fiquei tocando (perdida), cancelada;
/// - 3: ontem 10:00, áudio em grupo que a Carla fez, 1:00;
/// - 4: dez dias atrás, a Carla ligou e eu recusei (perdida), sem conversa.
fn historico() -> Value {
    json!([
        {
            "id": 1, "tipo": 2, "status": 4, "criado_em": quando(0, 12, 0), "criado_por": EU,
            "conversa_id": DIRETA, "iniciada": null, "finalizada": null, "duracao": 125,
            "participantes": [participante(EU, "Ana Souza", 4), participante(BRUNO, "Bruno Lima", 4)]
        },
        {
            "id": 2, "tipo": 1, "status": 6, "criado_em": quando(0, 11, 0), "criado_por": BRUNO,
            "conversa_id": DIRETA, "iniciada": null, "finalizada": null, "duracao": null,
            "participantes": [participante(BRUNO, "Bruno Lima", 3), participante(EU, "Ana Souza", 1)]
        },
        {
            "id": 3, "tipo": 1, "status": 4, "criado_em": quando(1, 10, 0), "criado_por": CARLA,
            "conversa_id": GRUPO, "iniciada": null, "finalizada": null, "duracao": 60,
            "participantes": [
                participante(CARLA, "Carla Ávila", 4), participante(EU, "Ana Souza", 4),
                participante(BRUNO, "Bruno Lima", 4)
            ]
        },
        {
            "id": 4, "tipo": 1, "status": 2, "criado_em": quando(10, 9, 30), "criado_por": CARLA,
            "conversa_id": 0, "iniciada": null, "finalizada": null, "duracao": null,
            "participantes": [participante(CARLA, "Carla Ávila", 3), participante(EU, "Ana Souza", 2)]
        }
    ])
}

/// O que o servidor falso responde no `GET /chamadas`.
struct Respostas {
    status: u16,
    permissoes: Vec<&'static str>,
}

struct Servidor {
    http: ServidorHttpFalso,
    respostas: Arc<Mutex<Respostas>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = fixtures::ler("conversas-casos.json");
        let respostas = Arc::new(Mutex::new(Respostas {
            status: 200,
            permissoes: vec!["chamada_audio", "chamada_video"],
        }));
        let historico = historico().to_string();
        http.despachar({
            let respostas = Arc::clone(&respostas);
            move |r| {
                let respostas = respostas.lock().expect("as respostas");
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", ROTA) if respostas.status == 200 => Some(RespostaFalsa::json(200, &historico)),
                    ("GET", ROTA) => Some(RespostaFalsa::json(
                        respostas.status,
                        r#"{"error":"O histórico não está disponível agora."}"#,
                    )),
                    ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(
                        200,
                        &serde_json::to_string(&respostas.permissoes).expect("json"),
                    )),
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, respostas }
    }

    fn pedidos(&self) -> Vec<(String, String, String)> {
        self.http
            .recebidas_em("GET", ROTA)
            .iter()
            .map(|r| {
                (
                    r.parametro("participante").unwrap_or_default(),
                    r.parametro("de").unwrap_or_default(),
                    r.parametro("ate").unwrap_or_default(),
                )
            })
            .collect()
    }

    fn falhar(&self, falhar: bool) {
        self.respostas.lock().expect("as respostas").status = if falhar { 400 } else { 200 };
    }

    fn so_audio(&self) {
        self.respostas.lock().expect("as respostas").permissoes = vec!["chamada_audio"];
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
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
    });
    let inicio = Instant::now();
    while ![DIRETA, GRUPO]
        .iter()
        .all(|id| nucleo.conversas().atuais().iter().any(|c| c.id == *id))
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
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

/// O clique no botão "Chamadas" da barra abre o histórico, com a lista carregada.
fn abrir_o_historico(ui: &mut Ui) -> FrmChamadasComponents {
    let p = FrmPrincipal::components(ui).expect("o principal");
    assert!(ui.click(p.btnChamadas.id), "o botão Chamadas");
    assert!(esperar(ui, |ui| historico::aberto(ui).is_some()), "o histórico abre");
    let c = historico::aberto(ui).expect("o histórico");
    assert!(
        esperar(ui, |ui| c.lstHistorico.visible(ui) || estado(ui, &c).is_some()),
        "o histórico carrega"
    );
    c
}

/// O título do painel de estado à mostra (o vazio ou o erro), se houver.
fn estado(ui: &Ui, c: &FrmChamadasComponents) -> Option<String> {
    if !c.pnlEstadoHistorico.visible(ui) {
        return None;
    }
    let form = ui.children(c.pnlEstadoHistorico.id).first().copied()?;
    let e = FrmEstado::components_of(ui, form)?;
    if e.estVazio.visible(ui) {
        Some(e.estVazio.title(ui))
    } else if e.estErro.visible(ui) {
        Some(format!("{} [{}]", e.estErro.title(ui), e.estErro.action(ui)))
    } else {
        None
    }
}

fn label(ui: &Ui, linha: ComponentId, nome: &str) -> Label {
    Label {
        id: ui.find_in(linha, nome).unwrap_or_else(|| panic!("{nome} na linha")),
    }
}

/// As linhas à vista: o dia como "— Hoje —"; a chamada como "nome · hora · detalhe".
fn linhas(ui: &Ui, c: &FrmChamadasComponents) -> Vec<String> {
    if !c.lstHistorico.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstHistorico.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, c.lstHistorico.id, i)?;
            let dia = Panel {
                id: ui.find_in(row, "pnlDiaHistorico")?,
            };
            if dia.visible(ui) {
                return Some(format!("— {} —", label(ui, row, "lblDiaHistorico").text(ui)));
            }
            Some(format!(
                "{} · {} · {}",
                label(ui, row, "lblNomeHistorico").text(ui),
                label(ui, row, "lblHoraHistorico").text(ui),
                label(ui, row, "lblDetalheHistorico").text(ui)
            ))
        })
        .collect()
}

/// A linha `n` da lista (contando os dias).
fn linha(ui: &Ui, c: &FrmChamadasComponents, n: usize) -> ComponentId {
    VirtualList::item(ui, c.lstHistorico.id, n).unwrap_or_else(|| panic!("a linha {n}"))
}

fn data(dias: i64) -> String {
    let dia = hoje() - Intervalo::days(dias);
    format!("{:02}/{:02}/{:04}", dia.day(), u8::from(dia.month()), dia.year())
}

fn todas() -> Vec<String> {
    vec![
        "— Hoje —".to_owned(),
        "Bruno Lima · 12:00 · Vídeo · 02:05".to_owned(),
        "Bruno Lima · 11:00 · Áudio · Perdida".to_owned(),
        "— Ontem —".to_owned(),
        "Grupo (3) · 10:00 · Áudio · 01:00".to_owned(),
        format!("— {} —", data(10)),
        "Carla Ávila · 09:30 · Áudio · Perdida".to_owned(),
    ]
}

#[test]
fn a_secao_chamadas_mostra_o_historico_em_grupos_por_dia_e_le_de_novo_a_cada_volta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    assert!(historico::aberto(ui).is_none(), "o histórico só entra com a seção");
    assert!(servidor.pedidos().is_empty());

    let c = abrir_o_historico(ui);
    assert_eq!(secao_atual(ui), Secao::Chamadas);
    assert!(
        esperar(ui, |ui| linhas(ui, &c) == todas()),
        "as linhas: {:?}",
        linhas(ui, &c)
    );
    assert_eq!(servidor.pedidos(), [("0".to_owned(), String::new(), String::new())]);
    assert!(c.btnTodas.checked(ui) && !c.btnPerdidas.checked(ui));

    // A seta e as cores de cada chamada (o Kotlin), e o nome da perdida em vermelho.
    let seta = |ui: &Ui, n: usize| {
        let icone = Icon {
            id: ui.find_in(linha(ui, &c, n), "icnSetaHistorico").expect("a seta"),
        };
        (
            icone.icon(ui),
            ui.color_name(icone.id, "color").unwrap_or_default().to_owned(),
        )
    };
    assert_eq!(
        seta(ui, 1),
        (
            "heroicons-mini:seta-efetuada".to_owned(),
            "chamada_realizada".to_owned()
        )
    );
    assert_eq!(
        seta(ui, 2),
        ("heroicons-mini:seta-recebida".to_owned(), "chamada_perdida".to_owned())
    );
    assert_eq!(
        seta(ui, 4),
        ("heroicons-mini:seta-recebida".to_owned(), "chamada_recebida".to_owned())
    );
    assert_eq!(
        ui.color_name(label(ui, linha(ui, &c, 2), "lblNomeHistorico").id, "text_color"),
        Some("chamada_perdida")
    );
    assert_eq!(
        ui.color_name(label(ui, linha(ui, &c, 1), "lblNomeHistorico").id, "text_color"),
        Some("texto_titulo")
    );
    // O "Ligar novamente" à mostra (as duas permissões), ligado (6.6).
    let ligar = Button {
        id: ui.find_in(linha(ui, &c, 1), "btnLigarNovamente").expect("o ligar"),
    };
    assert!(ligar.visible(ui) && ligar.enabled(ui));
    assert_eq!(ligar.hint(ui), "Ligar novamente");

    // Outra seção e a volta: a lista vem de novo do servidor, sem sair da tela no caminho.
    mostrar_secao(ui, Secao::Chat);
    ui.process_posted();
    mostrar_secao(ui, Secao::Chamadas);
    assert!(esperar(ui, |_| servidor.pedidos().len() == 2), "a volta lê de novo");
    assert_eq!(
        historico::aberto(ui).map(|h| h.form.id),
        Some(c.form.id),
        "o mesmo form"
    );
    assert_eq!(linhas(ui, &c), todas());
}

#[test]
fn perdidas_e_a_busca_filtram_e_o_vazio_tem_o_texto_do_web() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_o_historico(ui);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()));

    assert!(ui.click(c.btnPerdidas.id));
    let perdidas = vec![
        "— Hoje —".to_owned(),
        "Bruno Lima · 11:00 · Áudio · Perdida".to_owned(),
        format!("— {} —", data(10)),
        "Carla Ávila · 09:30 · Áudio · Perdida".to_owned(),
    ];
    assert!(esperar(ui, |ui| linhas(ui, &c) == perdidas), "{:?}", linhas(ui, &c));
    assert!(c.btnPerdidas.checked(ui) && !c.btnTodas.checked(ui));
    // O filtro é da tela: nada vai ao servidor.
    assert_eq!(servidor.pedidos().len(), 1);

    // A busca junto com as perdidas, sem diferenciar maiúsculas nem acentos.
    c.edtBuscaHistorico.set_text(ui, "carla avila");
    let so_carla = vec![
        format!("— {} —", data(10)),
        "Carla Ávila · 09:30 · Áudio · Perdida".to_owned(),
    ];
    assert!(esperar(ui, |ui| linhas(ui, &c) == so_carla), "{:?}", linhas(ui, &c));
    // A busca acha também quem estava no grupo.
    assert!(ui.click(c.btnTodas.id));
    let com_a_carla = vec![
        "— Ontem —".to_owned(),
        "Grupo (3) · 10:00 · Áudio · 01:00".to_owned(),
        format!("— {} —", data(10)),
        "Carla Ávila · 09:30 · Áudio · Perdida".to_owned(),
    ];
    assert!(esperar(ui, |ui| linhas(ui, &c) == com_a_carla), "{:?}", linhas(ui, &c));

    // Sem nenhuma: o texto do web, que muda com o filtro. O meu nome não conta.
    c.edtBuscaHistorico.set_text(ui, "Ana");
    assert!(esperar(ui, |ui| estado(ui, &c).as_deref() == Some("Nenhuma chamada")));
    assert!(!c.lstHistorico.visible(ui));
    assert!(ui.click(c.btnPerdidas.id));
    assert!(esperar(ui, |ui| estado(ui, &c).as_deref() == Some("Nenhuma chamada perdida")));
    c.edtBuscaHistorico.set_text(ui, "");
    assert!(esperar(ui, |ui| linhas(ui, &c) == perdidas));
    assert_eq!(servidor.pedidos().len(), 1);
}

#[test]
fn o_periodo_pede_de_novo_pelos_dias_locais_e_a_tela_corta_o_que_passa() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_o_historico(ui);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()));

    // "De" e "Até" ontem: o servidor falso manda tudo, e a tela fica só com a de ontem.
    let ontem = hoje() - Intervalo::days(1);
    let dia = aylis::prelude::Date::new(ontem.year(), u8::from(ontem.month()), ontem.day());
    assert!(dia.is_some(), "ontem é uma data");
    c.dteDe.set_date(ui, dia);
    c.dteAte.set_date(ui, dia);
    let so_ontem = vec!["— Ontem —".to_owned(), "Grupo (3) · 10:00 · Áudio · 01:00".to_owned()];
    assert!(esperar(ui, |ui| linhas(ui, &c) == so_ontem), "{:?}", linhas(ui, &c));
    let (de, ate) = PeriodoDoHistorico {
        de: Some(ontem),
        ate: Some(ontem),
    }
    .consulta(conversa_registro::fuso_local);
    // Um pedido a cada mudança. O do "De" e o do "Até" vão juntos e podem chegar em qualquer
    // ordem (a tela pode mostrar a resposta do último antes de o outro chegar ao servidor); vale
    // o do último.
    assert!(
        esperar(ui, |_| servidor.pedidos().len() == 3),
        "um pedido a cada mudança: {:?}",
        servidor.pedidos()
    );
    let pedidos = servidor.pedidos();
    assert!(pedidos.contains(&("0".to_owned(), de, ate)), "{pedidos:?}");

    // Apagar o período volta às 25 últimas (o pedido sem o `de` e o `ate`).
    c.dteDe.set_date(ui, None);
    c.dteAte.set_date(ui, None);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()));
    assert!(
        esperar(ui, |_| servidor.pedidos().len() == 5),
        "{:?}",
        servidor.pedidos()
    );
    let pedidos = servidor.pedidos();
    assert!(
        pedidos[3..].contains(&("0".to_owned(), String::new(), String::new())),
        "{pedidos:?}"
    );
}

#[test]
fn o_clique_abre_a_conversa_e_sem_a_permissao_do_video_o_ligar_some() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.so_audio();
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    assert!(esperar_permissoes(&rt, &nucleo), "as permissões chegaram");
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_o_historico(ui);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()));
    let ligar = |ui: &Ui, n: usize| {
        Button {
            id: ui.find_in(linha(ui, &c, n), "btnLigarNovamente").expect("o ligar"),
        }
        .visible(ui)
    };
    assert!(!ligar(ui, 1), "o vídeo sem a permissão");
    assert!(ligar(ui, 2), "o áudio com ela");

    // A chamada sem conversa não abre nada.
    let sem_conversa = Panel {
        id: ui.find_in(linha(ui, &c, 6), "pnlChamadaHistorico").expect("a chamada"),
    };
    assert!(ui.click(sem_conversa.id));
    ui.process_posted();
    ui.process_posted();
    assert_eq!(secao_atual(ui), Secao::Chamadas);

    // A do grupo abre o grupo no Chat.
    let do_grupo = Panel {
        id: ui.find_in(linha(ui, &c, 4), "pnlChamadaHistorico").expect("a chamada"),
    };
    assert!(ui.click(do_grupo.id));
    assert!(
        esperar(ui, |ui| conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(_, id)| id == GRUPO)),
        "o grupo abre"
    );
    assert_eq!(secao_atual(ui), Secao::Chat);
}

fn esperar_permissoes(rt: &tokio::runtime::Runtime, nucleo: &Nucleo) -> bool {
    rt.block_on(async {
        let mut permissoes = nucleo.permissoes().de_uso().assinar();
        tokio::time::timeout(PRAZO, permissoes.wait_for(|p| p.carregou()))
            .await
            .is_ok_and(|r| r.is_ok())
    })
}

#[test]
fn a_falha_mostra_o_tentar_de_novo_e_o_fim_da_sessao_tira_o_historico() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.falhar(true);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_o_historico(ui);
    assert!(
        esperar(ui, |ui| estado(ui, &c).is_some_and(|t| t.ends_with("[Tentar de novo]"))),
        "o erro: {:?}",
        estado(ui, &c)
    );
    assert!(
        estado(ui, &c).is_some_and(|t| t.contains("O histórico não está disponível agora.")),
        "o texto do servidor: {:?}",
        estado(ui, &c)
    );

    servidor.falhar(false);
    let form = ui.children(c.pnlEstadoHistorico.id).first().copied().expect("o estado");
    let e = FrmEstado::components_of(ui, form).expect("o estado");
    ui.fire(e.estErro.id, "on_action", &aylis::core::EventArgs::None);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()), "{:?}", linhas(ui, &c));

    // O "Sair da conta": o histórico sai com a sessão.
    let p = FrmPrincipal::components(ui).expect("o principal");
    ui.fire(p.btnConfiguracoes.id, "on_click", &aylis::core::EventArgs::None);
    ui.fire(p.btnSairDaConta.id, "on_click", &aylis::core::EventArgs::None);
    assert!(
        esperar(ui, |ui| historico::aberto(ui).is_none()),
        "o fim da sessão tira o histórico"
    );
}

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do histórico (a lista, as perdidas, a busca e o vazio), desenhadas pelo renderizador
/// da janela, fora da tela, com os servidores falsos (para a comparação visual, 👤). Não roda com
/// os outros testes: `cargo test -p conversa --test historico_de_chamadas fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_historico() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    abrir_a_janela(&mut h.ui);
    let c = abrir_o_historico(&mut h.ui);
    assert!(esperar(&mut h.ui, |ui| linhas(ui, &c) == todas()));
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
    foto(&mut h, "historico.png");
    assert!(h.ui.click(c.btnPerdidas.id));
    assert!(esperar(&mut h.ui, |ui| linhas(ui, &c).len() == 4));
    foto(&mut h, "historico-perdidas.png");
    assert!(h.ui.click(c.btnTodas.id));
    c.edtBuscaHistorico.set_text(&mut h.ui, "carla");
    assert!(esperar(&mut h.ui, |ui| linhas(ui, &c).len() == 4));
    foto(&mut h, "historico-busca.png");
    c.edtBuscaHistorico.set_text(&mut h.ui, "ninguém");
    assert!(esperar(&mut h.ui, |ui| estado(ui, &c).is_some()));
    foto(&mut h, "historico-vazio.png");
}

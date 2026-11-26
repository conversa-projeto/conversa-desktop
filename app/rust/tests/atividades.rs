//! Teste da 8.4 (`TODO.md`, FC-800, ATV-01, ATV-02, ATV-04; W `components/AtividadesPage.vue`,
//! K `feature/atividades` `AtividadesTela.kt`): a seção Atividades da barra, sem janela de verdade,
//! com o banco em memória, o socket falso e um servidor falso (nada sai da máquina).
//!
//! - o contador da barra mostra as pendentes do `GET /atividades/novas` (e o "99+");
//! - a seção pede a primeira página (`antes=0&limite=30`) a cada volta; as atividades vêm em
//!   grupos "Hoje", "Ontem" e a data, com o nome em negrito e o texto do web de cada tipo, o
//!   "em <grupo>", a prévia entre aspas, o selo e, na pendente, o destaque, a bolinha e o ✓;
//! - o ✓ manda o `POST /atividade/concluir {id}`, e a marca some;
//! - o clique na menção abre a conversa dela no Chat; a chamada perdida pendente conclui ao abrir;
//! - sem nenhuma, os textos do web; a falha mostra o "Tentar de novo"; o fim da sessão tira a
//!   lista.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa::generated::{Button, FrmAtividadesComponents, FrmEstado, FrmPrincipal, Label, Panel};
use conversa::telas::atividades::ligacao as atividades;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::{mostrar_secao, secao_atual};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};
use time::{Date, Duration as Intervalo, OffsetDateTime, PrimitiveDateTime, Time};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-das-atividades";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// O grupo "Projeto" da *fixture*.
const GRUPO: i64 = 44;
const LISTA: &str = "/api/atividades";
const NOVAS: &str = "/api/atividades/novas";
const CONCLUIR: &str = "/api/atividade/concluir";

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

fn data(dias: i64) -> String {
    let dia = hoje() - Intervalo::days(dias);
    format!("{:02}/{:02}/{:04}", dia.day(), u8::from(dia.month()), dia.year())
}

/// As atividades do servidor falso, da mais nova para a mais antiga:
/// - 15: hoje 12:00, o Bruno mencionou a Ana no grupo "Projeto" (pendente);
/// - 14: hoje 11:00, o Bruno reagiu 👍 a uma imagem da Ana na direta (vista);
/// - 13: ontem 10:00, o Bruno ligou por vídeo e ninguém atendeu (pendente, sem mensagem);
/// - 12: dez dias atrás, a Carla pediu a confirmação de leitura no grupo (pendente).
fn lista() -> Value {
    json!([
        {
            "id": 15, "tipo": 3, "criado_em": quando(0, 12, 0), "pendente": true, "autor_id": 8,
            "autor_nome": "Bruno Lima", "autor_avatar_url": null, "conversa_id": GRUPO, "conversa_tipo": 2,
            "conversa_descricao": "Projeto", "mensagem_id": 9001, "conteudo_tipo": 1,
            "texto": "@[Ana Souza](7) olha isso", "chamada_id": null, "chamada_tipo": null, "emoji": null
        },
        {
            "id": 14, "tipo": 1, "criado_em": quando(0, 11, 0), "pendente": false, "autor_id": 8,
            "autor_nome": "Bruno Lima", "autor_avatar_url": null, "conversa_id": DIRETA, "conversa_tipo": 1,
            "conversa_descricao": "Bruno Lima", "mensagem_id": 9000, "conteudo_tipo": 2, "texto": "",
            "chamada_id": null, "chamada_tipo": null, "emoji": "👍"
        },
        {
            "id": 13, "tipo": 4, "criado_em": quando(1, 10, 0), "pendente": true, "autor_id": 8,
            "autor_nome": "Bruno Lima", "autor_avatar_url": null, "conversa_id": DIRETA, "conversa_tipo": 1,
            "conversa_descricao": "Bruno Lima", "mensagem_id": null, "conteudo_tipo": null, "texto": null,
            "chamada_id": 77, "chamada_tipo": 2, "emoji": null
        },
        {
            "id": 12, "tipo": 5, "criado_em": quando(10, 9, 30), "pendente": true, "autor_id": 10,
            "autor_nome": "Carla Ávila", "autor_avatar_url": null, "conversa_id": GRUPO, "conversa_tipo": 2,
            "conversa_descricao": "Projeto", "mensagem_id": 8000, "conteudo_tipo": 1,
            "texto": "Leiam a ata", "chamada_id": null, "chamada_tipo": null, "emoji": null
        }
    ])
}

/// O que o servidor falso responde.
struct Respostas {
    status: u16,
    vazia: bool,
    novas: i32,
}

struct Servidor {
    http: ServidorHttpFalso,
    respostas: Arc<Mutex<Respostas>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let conversas = fixtures::ler("conversas-casos.json");
        let respostas = Arc::new(Mutex::new(Respostas {
            status: 200,
            vazia: false,
            novas: 3,
        }));
        let atividades = lista().to_string();
        http.despachar({
            let respostas = Arc::clone(&respostas);
            move |r| {
                let respostas = respostas.lock().expect("as respostas");
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", LISTA) if respostas.status != 200 => Some(RespostaFalsa::json(
                        respostas.status,
                        r#"{"error":"As atividades não estão disponíveis agora."}"#,
                    )),
                    ("GET", LISTA) if respostas.vazia => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", LISTA) => Some(RespostaFalsa::json(200, &atividades)),
                    ("GET", NOVAS) => Some(RespostaFalsa::json(
                        200,
                        &json!({ "quantidade": respostas.novas }).to_string(),
                    )),
                    ("POST", CONCLUIR) => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                    ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, respostas }
    }

    fn pedidos(&self) -> Vec<(String, String)> {
        self.http
            .recebidas_em("GET", LISTA)
            .iter()
            .map(|r| {
                (
                    r.parametro("antes").unwrap_or_default(),
                    r.parametro("limite").unwrap_or_default(),
                )
            })
            .collect()
    }

    fn concluidas(&self) -> Vec<Value> {
        self.http
            .recebidas_em("POST", CONCLUIR)
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo"))
            .collect()
    }

    fn mudar(&self, mudar: impl FnOnce(&mut Respostas)) {
        mudar(&mut self.respostas.lock().expect("as respostas"));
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

/// O clique no botão "Atividades" da barra abre a lista, carregada.
fn abrir_as_atividades(ui: &mut Ui) -> FrmAtividadesComponents {
    let p = FrmPrincipal::components(ui).expect("o principal");
    assert!(ui.click(p.btnAtividades.id), "o botão Atividades");
    assert!(
        esperar(ui, |ui| atividades::aberto(ui).is_some()),
        "as atividades abrem"
    );
    let c = atividades::aberto(ui).expect("as atividades");
    assert!(
        esperar(ui, |ui| c.lstAtividades.visible(ui) || estado(ui, &c).is_some()),
        "as atividades carregam"
    );
    c
}

/// O título do painel de estado à mostra (o vazio ou o erro), se houver.
fn estado(ui: &Ui, c: &FrmAtividadesComponents) -> Option<String> {
    if !c.pnlEstadoAtividades.visible(ui) {
        return None;
    }
    let form = ui.children(c.pnlEstadoAtividades.id).first().copied()?;
    let e = FrmEstado::components_of(ui, form)?;
    if e.estVazio.visible(ui) {
        Some(format!("{} | {}", e.estVazio.title(ui), e.estVazio.text(ui)))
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

/// As linhas à vista: o dia como "— Hoje —"; a atividade como "selo · título · onde · prévia ·
/// hora", sem o que está escondido.
fn linhas(ui: &Ui, c: &FrmAtividadesComponents) -> Vec<String> {
    if !c.lstAtividades.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstAtividades.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, c.lstAtividades.id, i)?;
            let dia = Panel {
                id: ui.find_in(row, "pnlDiaAtividade")?,
            };
            if dia.visible(ui) {
                return Some(format!("— {} —", label(ui, row, "lblDiaAtividade").text(ui)));
            }
            let mut partes = vec![
                label(ui, row, "lblSeloAtividade").text(ui),
                label(ui, row, "lblTituloAtividade").text(ui),
            ];
            for nome in ["lblOndeAtividade", "lblPreviaAtividade"] {
                let l = label(ui, row, nome);
                if l.visible(ui) {
                    partes.push(l.text(ui));
                }
            }
            partes.push(label(ui, row, "lblHoraAtividade").text(ui));
            Some(partes.join(" · "))
        })
        .collect()
}

/// A linha `n` da lista (contando os dias).
fn linha(ui: &Ui, c: &FrmAtividadesComponents, n: usize) -> ComponentId {
    VirtualList::item(ui, c.lstAtividades.id, n).unwrap_or_else(|| panic!("a linha {n}"))
}

fn todas() -> Vec<String> {
    vec![
        "— Hoje —".to_owned(),
        "@ · <b>Bruno Lima</b> mencionou você · em Projeto · “@Ana Souza olha isso” · 12:00".to_owned(),
        "👍 · <b>Bruno Lima</b> reagiu 👍 à sua mensagem · “Imagem” · 11:00".to_owned(),
        "— Ontem —".to_owned(),
        "✆ · <b>Bruno Lima</b> ligou (chamada de vídeo perdida) · 10:00".to_owned(),
        format!("— {} —", data(10)),
        "✓ · <b>Carla Ávila</b> pediu que você confirme a leitura · em Projeto · “Leiam a ata” · 09:30".to_owned(),
    ]
}

/// A pendente: o destaque, a bolinha e o ✓ (com a dica).
fn pendente(ui: &Ui, c: &FrmAtividadesComponents, n: usize) -> (bool, bool, bool) {
    let row = linha(ui, c, n);
    let painel = Panel {
        id: ui.find_in(row, "pnlAtividade").expect("a atividade"),
    };
    let bolinha = Panel {
        id: ui.find_in(row, "pnlPendenteAtividade").expect("a bolinha"),
    };
    let concluir = Button {
        id: ui.find_in(row, "btnConcluirAtividade").expect("o concluir"),
    };
    (
        painel.style(ui) == conversa::generated::PanelStyle::AtividadePendente,
        bolinha.visible(ui),
        concluir.visible(ui),
    )
}

#[test]
fn o_contador_da_barra_mostra_as_pendentes() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let p = FrmPrincipal::components(ui).expect("o principal");
    // A ressincronização da conexão lê o contador; a seção não precisa estar aberta.
    assert!(
        esperar(ui, |ui| p.bdgAtividades.visible(ui) && p.bdgAtividades.text(ui) == "3"),
        "o contador com as 3 pendentes"
    );
    assert!(atividades::aberto(ui).is_none(), "a lista só entra com a seção");

    servidor.mudar(|r| r.novas = 150);
    let sync = nucleo.sincronizacao().expect("a sincronização").clone();
    rt.block_on(sync.atividades().atualizar_novas());
    assert!(esperar(ui, |ui| p.bdgAtividades.text(ui) == "99+"), "acima de 99");
    servidor.mudar(|r| r.novas = 0);
    rt.block_on(sync.atividades().atualizar_novas());
    assert!(esperar(ui, |ui| !p.bdgAtividades.visible(ui)), "sem pendentes, some");
}

#[test]
fn a_secao_mostra_as_atividades_com_os_textos_do_web_e_le_de_novo_a_cada_volta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    assert!(servidor.pedidos().is_empty());

    let c = abrir_as_atividades(ui);
    assert_eq!(secao_atual(ui), Secao::Atividades);
    assert!(
        esperar(ui, |ui| linhas(ui, &c) == todas()),
        "as linhas: {:?}",
        linhas(ui, &c)
    );
    assert_eq!(servidor.pedidos(), [("0".to_owned(), "30".to_owned())]);
    assert_eq!(pendente(ui, &c, 1), (true, true, true), "a menção pendente");
    assert_eq!(pendente(ui, &c, 2), (false, false, false), "a reação já vista");
    let dica = |ui: &Ui, n: usize| {
        Button {
            id: ui
                .find_in(linha(ui, &c, n), "btnConcluirAtividade")
                .expect("o concluir"),
        }
        .hint(ui)
    };
    assert_eq!(dica(ui, 1), "Marcar como concluída");
    assert_eq!(dica(ui, 6), "Marcar como concluída (a leitura continua sem confirmar)");
    // O selo de cada tipo, nas cores da paleta.
    let selo = |ui: &Ui, n: usize| {
        let id = ui.find_in(linha(ui, &c, n), "pnlSeloAtividade").expect("o selo");
        ui.color_name(id, "fill").unwrap_or_default().to_lowercase()
    };
    assert_eq!(selo(ui, 4), "chamada_perdida");
    assert_eq!(selo(ui, 6), "online");

    // Outra seção e a volta: a lista vem de novo do servidor, no mesmo form.
    mostrar_secao(ui, Secao::Chat);
    ui.process_posted();
    assert!(!nucleo.sincronizacao().expect("a sincronização").atividades().aberta());
    mostrar_secao(ui, Secao::Atividades);
    assert!(esperar(ui, |_| servidor.pedidos().len() == 2), "a volta lê de novo");
    assert_eq!(
        atividades::aberto(ui).map(|a| a.form.id),
        Some(c.form.id),
        "o mesmo form"
    );
    assert!(nucleo.sincronizacao().expect("a sincronização").atividades().aberta());
    assert_eq!(linhas(ui, &c), todas());
}

#[test]
fn o_visto_conclui_a_mao_e_a_marca_some() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_as_atividades(ui);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()));

    let concluir = Button {
        id: ui
            .find_in(linha(ui, &c, 6), "btnConcluirAtividade")
            .expect("o concluir"),
    };
    assert!(ui.click(concluir.id));
    assert!(
        esperar(ui, |ui| pendente(ui, &c, 6) == (false, false, false)),
        "a marca some"
    );
    assert_eq!(servidor.concluidas(), [json!({ "id": 12 })]);
    assert_eq!(secao_atual(ui), Secao::Atividades, "o ✓ não abre a conversa");
}

#[test]
fn o_clique_abre_a_conversa_e_a_chamada_perdida_conclui_ao_abrir() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_as_atividades(ui);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()));

    // A menção abre o grupo no Chat (e vai à mensagem dela, 7.8).
    let mencao = Panel {
        id: ui.find_in(linha(ui, &c, 1), "pnlAtividade").expect("a menção"),
    };
    assert!(ui.click(mencao.id));
    assert!(
        esperar(ui, |ui| conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(_, id)| id == GRUPO)),
        "o grupo abre"
    );
    assert_eq!(secao_atual(ui), Secao::Chat);
    assert!(servidor.concluidas().is_empty(), "a menção não conclui ao abrir");

    // A chamada perdida pendente conclui e abre a direta.
    mostrar_secao(ui, Secao::Atividades);
    assert!(esperar(ui, |ui| linhas(ui, &c) == todas()));
    let perdida = Panel {
        id: ui.find_in(linha(ui, &c, 4), "pnlAtividade").expect("a perdida"),
    };
    assert!(ui.click(perdida.id));
    assert!(
        esperar(ui, |ui| conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(_, id)| id == DIRETA)),
        "a direta abre"
    );
    let inicio = Instant::now();
    while servidor.concluidas().is_empty() && inicio.elapsed() < PRAZO {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(servidor.concluidas(), [json!({ "id": 13 })]);
}

#[test]
fn sem_atividades_os_textos_do_web_a_falha_e_o_fim_da_sessao() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.mudar(|r| r.vazia = true);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let c = abrir_as_atividades(ui);
    assert!(
        esperar(ui, |ui| estado(ui, &c).as_deref()
            == Some(
                "Nenhuma atividade ainda. | Reações, respostas, menções, pedidos de confirmação de leitura e \
                 chamadas perdidas aparecem aqui."
            )),
        "o vazio do web: {:?}",
        estado(ui, &c)
    );
    assert!(!c.lstAtividades.visible(ui));

    servidor.mudar(|r| r.status = 400);
    mostrar_secao(ui, Secao::Chat);
    mostrar_secao(ui, Secao::Atividades);
    assert!(
        esperar(ui, |ui| estado(ui, &c)
            .is_some_and(|e| e.contains("As atividades não estão disponíveis agora."))),
        "o erro do servidor: {:?}",
        estado(ui, &c)
    );

    servidor.mudar(|r| {
        r.status = 200;
        r.vazia = false;
    });
    // O "Sair da conta": a lista sai com a sessão.
    let p = FrmPrincipal::components(ui).expect("o principal");
    ui.fire(p.btnConfiguracoes.id, "on_click", &aylis::core::EventArgs::None);
    ui.fire(p.btnSairDaConta.id, "on_click", &aylis::core::EventArgs::None);
    assert!(
        esperar(ui, |ui| atividades::aberto(ui).is_none()),
        "o fim da sessão tira a lista"
    );
}

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos das atividades (a lista e o vazio), desenhadas pelo renderizador da janela, fora da
/// tela, com os servidores falsos (para a comparação visual, 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test atividades fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_atividades() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    abrir_a_janela(&mut h.ui);
    let c = abrir_as_atividades(&mut h.ui);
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
    foto(&mut h, "atividades.png");
    servidor.mudar(|r| r.vazia = true);
    mostrar_secao(&mut h.ui, Secao::Chat);
    mostrar_secao(&mut h.ui, Secao::Atividades);
    assert!(esperar(&mut h.ui, |ui| estado(ui, &c).is_some()));
    foto(&mut h, "atividades-vazio.png");
}

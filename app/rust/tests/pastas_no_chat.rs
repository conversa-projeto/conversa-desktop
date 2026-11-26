//! Teste da 3.21 (`TODO.md`, FC-223, CON-17; W `PainelPastas.vue` e `stores/pastas.ts`, K
//! `PainelPastas.kt`): o painel "Pastas" da conversa direta, sem janela de verdade, com o banco em
//! memória, o socket falso e um servidor falso que guarda as pastas como o `src/pastas.ts` (nada
//! sai da máquina).
//!
//! - o "Pastas de mensagens" só aparece na direta, abre o painel à direita e fica marcado com ele
//!   aberto; de novo, fecha; o X também;
//! - as pastas em ordem pelo nome (sem maiúsculas), com o número de mensagens, o ícone na cor da
//!   pasta (sem cor, a do tema) e as pessoas na compartilhada; a da outra pessoa diz de quem é;
//! - o "Nova pasta" abre o campo: o Enter e a saída do foco criam (sem os espaços), o Esc e o nome
//!   vazio não criam;
//! - o "⋯" aparece ao passar o mouse na minha (na da outra pessoa, não); o menu renomeia (o Enter
//!   e a saída do foco mandam, o Esc não), muda a cor (com o anel na atual), compartilha e deixa de
//!   compartilhar, e exclui só depois da confirmação;
//! - a recusa do servidor vira o aviso com o título da ação e o texto do servidor;
//! - entre duas diretas o painel fica, com as pastas da outra; no grupo, fecha; o WS 67 relê as
//!   pastas; o fim da sessão fecha o painel.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PointF, PointerEvent, Ui};
use conversa::componentes::dialogos;
use conversa::generated::ButtonStyle;
use conversa::generated::{
    Edit, FrmChatComponents, FrmConfirmacao, FrmPastasComponents, FrmPrincipal, Icon, Label, Panel,
};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::dados_do_grupo::ligacao as grupo;
use conversa::telas::pastas::ligacao as pastas;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-das-pastas";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
const CARLA: i64 = 10;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A direta com a Carla, que o teste põe na lista.
const COM_A_CARLA: i64 = 45;
/// O grupo "Projeto" da *fixture*.
const GRUPO: i64 = 44;
const LIMITE: &str = "Cada pessoa pode ter até 50 pastas por conversa.";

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

/// Uma pasta guardada no servidor falso.
#[derive(Clone)]
struct Guardada {
    id: i64,
    conversa_id: i64,
    dono_id: i64,
    nome: String,
    cor: String,
    compartilhada: bool,
    mensagens: i32,
}

impl Guardada {
    fn json(&self) -> Value {
        json!({
            "id": self.id, "conversa_id": self.conversa_id, "dono_id": self.dono_id,
            "nome": self.nome, "cor": self.cor, "compartilhada": self.compartilhada,
            "mensagens": self.mensagens,
        })
    }

    /// Eu enxergo: a minha, ou a compartilhada pela outra pessoa.
    fn visivel(&self) -> bool {
        self.dono_id == EU || self.compartilhada
    }
}

/// As pastas do servidor falso, com as rotas do `src/pastas.ts` (doc 01 §10.17). Com
/// `recusar_criacao`, o `PUT` volta o 400 do limite.
#[derive(Default)]
struct Pastas {
    guardadas: Vec<Guardada>,
    proximo_id: i64,
    recusar_criacao: bool,
}

fn erro(status: u16, texto: &str) -> RespostaFalsa {
    RespostaFalsa::json(status, &json!({ "error": texto }).to_string())
}

impl Pastas {
    fn guardar(
        &mut self,
        conversa_id: i64,
        dono_id: i64,
        nome: &str,
        cor: &str,
        compartilhada: bool,
        mensagens: i32,
    ) -> i64 {
        self.proximo_id += 1;
        self.guardadas.push(Guardada {
            id: self.proximo_id,
            conversa_id,
            dono_id,
            nome: nome.into(),
            cor: cor.into(),
            compartilhada,
            mensagens,
        });
        self.proximo_id
    }

    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        let corpo: Value = r
            .corpo_texto()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or(Value::Null);
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/pastas") => {
                let conversa = r.parametro("conversa")?.parse::<i64>().ok()?;
                // De propósito fora da ordem: quem lê põe em ordem.
                let lista: Vec<Value> = self
                    .guardadas
                    .iter()
                    .rev()
                    .filter(|p| p.conversa_id == conversa && p.visivel())
                    .map(Guardada::json)
                    .collect();
                RespostaFalsa::json(200, &Value::Array(lista).to_string())
            }
            ("PUT", "/api/pasta") => {
                if self.recusar_criacao {
                    return Some(erro(400, LIMITE));
                }
                let conversa = corpo["conversa_id"].as_i64()?;
                let nome = corpo["nome"].as_str()?.trim().to_owned();
                if nome.is_empty() {
                    return Some(erro(400, "Informe o nome da pasta."));
                }
                let cor = corpo["cor"].as_str().unwrap_or_default().to_owned();
                let compartilhada = corpo["compartilhada"].as_bool().unwrap_or(false);
                let id = self.guardar(conversa, EU, &nome, &cor, compartilhada, 0);
                let nova = self.guardadas.iter().find(|p| p.id == id)?;
                RespostaFalsa::json(200, &nova.json().to_string())
            }
            ("PATCH", "/api/pasta") => {
                let id = corpo["id"].as_i64()?;
                let Some(pasta) = self.guardadas.iter_mut().find(|p| p.id == id && p.visivel()) else {
                    return Some(erro(404, "Pasta não encontrada!"));
                };
                if pasta.dono_id != EU {
                    return Some(erro(403, "Só quem criou a pasta pode mudá-la."));
                }
                if let Some(nome) = corpo["nome"].as_str() {
                    pasta.nome = nome.trim().to_owned();
                }
                if let Some(cor) = corpo["cor"].as_str() {
                    pasta.cor = cor.to_owned();
                }
                if let Some(compartilhada) = corpo["compartilhada"].as_bool() {
                    pasta.compartilhada = compartilhada;
                }
                RespostaFalsa::json(200, &pasta.json().to_string())
            }
            ("DELETE", "/api/pasta") => {
                let id = r.parametro("id")?.parse::<i64>().ok()?;
                let Some(pasta) = self.guardadas.iter().find(|p| p.id == id && p.visivel()) else {
                    return Some(erro(404, "Pasta não encontrada!"));
                };
                if pasta.dono_id != EU {
                    return Some(erro(403, "Só quem criou a pasta pode mudá-la."));
                }
                self.guardadas.retain(|p| p.id != id);
                RespostaFalsa::json(200, &json!({ "id": id }).to_string())
            }
            _ => return None,
        })
    }
}

/// O servidor falso: a lista da *fixture* com a direta da Carla, os contatos, as conversas sem
/// mensagens e as pastas. Na direta com o Bruno, de começo: duas minhas ("Trabalho", vermelha,
/// e "agenda", sem cor), a "Receitas" que ele compartilhou e uma dele que eu não vejo.
struct Servidor {
    http: ServidorHttpFalso,
    pastas: Arc<Mutex<Pastas>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mut lista: Value =
            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture das conversas");
        let mut carla = lista[0].clone();
        carla["id"] = json!(COM_A_CARLA);
        carla["descricao"] = json!("Carla Ávila");
        carla["nome"] = json!("Carla Ávila");
        carla["destinatario_id"] = json!(CARLA);
        carla["fixada_ordem"] = Value::Null;
        carla["mensagens_sem_visualizar"] = json!(0);
        if let Some(conversas) = lista.as_array_mut() {
            conversas.push(carla);
        }
        let lista = lista.to_string();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"},
            {"id":10,"nome":"Carla Ávila","login":"carla"}
        ]"#;
        let mut inicio = Pastas::default();
        inicio.guardar(DIRETA, EU, "Trabalho", "#ef4444", false, 3);
        inicio.guardar(DIRETA, BRUNO, "Receitas", "", true, 2);
        inicio.guardar(DIRETA, EU, "agenda", "", false, 0);
        inicio.guardar(DIRETA, BRUNO, "Segredo", "", false, 5);
        let pastas = Arc::new(Mutex::new(inicio));
        http.despachar({
            let pastas = Arc::clone(&pastas);
            move |r| {
                if let Some(resposta) = pastas.lock().expect("as pastas").responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, pastas }
    }

    /// Os pedidos que mudam as pastas, na ordem: `PUT /api/pasta {..}`, `DELETE /api/pasta?id=1`.
    fn mudancas(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| r.metodo != "GET" && r.caminho() == "/api/pasta")
            .map(|r| {
                let alvo = match r.consulta_crua() {
                    Some(consulta) => format!("{}?{consulta}", r.caminho()),
                    None => r.caminho().to_owned(),
                };
                match r.corpo_texto() {
                    Some(corpo) if !corpo.is_empty() => format!("{} {alvo} {corpo}", r.metodo),
                    _ => format!("{} {alvo}", r.metodo),
                }
            })
            .collect()
    }

    fn leituras(&self, conversa_id: i64) -> usize {
        let conversa = conversa_id.to_string();
        self.http
            .recebidas_em("GET", "/api/pastas")
            .iter()
            .filter(|r| r.parametro("conversa").as_deref() == Some(conversa.as_str()))
            .count()
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7), com as
/// duas diretas na lista.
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
    while ![DIRETA, COM_A_CARLA, GRUPO]
        .iter()
        .all(|id| nucleo.conversas().atuais().iter().any(|c| c.id == *id))
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// A conexão do socket da sessão, depois do login dela.
fn conexao(rt: &tokio::runtime::Runtime, socket: &SocketFalso) -> ConexaoFalsa {
    rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    })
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

/// Deixa a tela andar um pouco, sem esperar nada (para conferir que algo **não** aconteceu).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < NADA_ACONTECE {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn principal(ui: &Ui) -> ComponentId {
    ui.find_path("frmPrincipal").expect("form principal")
}

/// A janela aberta, com o chat da conversa `conversa_id`.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    let janela = principal(ui);
    if !ui.is_open(janela) {
        ui.show(janela).expect("abre");
        ui.process_posted();
    }
    chat::abrir(ui, nucleo, conversa_id).expect("o chat abre");
    let (c, aberta) = chat::aberto(ui).expect("o chat aberto");
    assert_eq!(aberta, conversa_id);
    ui.process_posted();
    ui.update_layout();
    c
}

/// O painel aberto, se houver.
fn painel(ui: &Ui) -> Option<FrmPastasComponents> {
    pastas::aberto(ui).map(|(p, _)| p)
}

/// O botão do cabeçalho do chat abre o painel, com as pastas carregadas.
fn abrir_o_painel(ui: &mut Ui, c: &FrmChatComponents) -> FrmPastasComponents {
    assert!(ui.click(c.btnPastas.id));
    assert!(esperar(ui, |ui| painel(ui).is_some()), "o painel abre");
    let p = painel(ui).expect("o painel");
    assert!(
        esperar(ui, |ui| p.lstPastas.visible(ui) || p.lblVazio.visible(ui)),
        "as pastas carregam"
    );
    p
}

/// As pastas à vista, na ordem: "nome (mensagens)", com " 👥" na compartilhada e "[campo: …]" no
/// lugar do nome quando ele vira campo.
fn linhas(ui: &Ui, p: &FrmPastasComponents) -> Vec<String> {
    if !p.lstPastas.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, p.lstPastas.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, p.lstPastas.id, i)?;
            let campo = Edit {
                id: ui.find_in(row, "edtRenomearPasta")?,
            };
            let nome = if campo.visible(ui) {
                format!("[campo: {}]", campo.text(ui))
            } else {
                Label {
                    id: ui.find_in(row, "lblNomePasta")?,
                }
                .text(ui)
            };
            let quantidade = Label {
                id: ui.find_in(row, "lblQuantidade")?,
            }
            .text(ui);
            let compartilhada = Icon {
                id: ui.find_in(row, "icnCompartilhada")?,
            }
            .visible(ui);
            Some(format!(
                "{nome} ({quantidade}){}",
                if compartilhada { " 👥" } else { "" }
            ))
        })
        .collect()
}

/// A linha da pasta `nome` (o índice na lista).
fn indice_de(ui: &Ui, p: &FrmPastasComponents, nome: &str) -> usize {
    VirtualList::visible(ui, p.lstPastas.id)
        .into_iter()
        .find(|&i| {
            VirtualList::item(ui, p.lstPastas.id, i)
                .and_then(|row| ui.find_in(row, "lblNomePasta"))
                .is_some_and(|id| Label { id }.text(ui) == nome)
        })
        .unwrap_or_else(|| panic!("a linha de {nome}: {:?}", linhas(ui, p)))
}

/// Um componente da linha da pasta `nome`, pelo nome do modelo.
fn na_linha(ui: &Ui, p: &FrmPastasComponents, nome: &str, parte: &str) -> ComponentId {
    let indice = indice_de(ui, p, nome);
    VirtualList::item(ui, p.lstPastas.id, indice)
        .and_then(|row| ui.find_in(row, parte))
        .unwrap_or_else(|| panic!("{parte} na linha de {nome}"))
}

/// A cor do ícone da pasta `nome` (o nome da paleta, ou o hex em minúsculas).
fn cor_do_icone(ui: &Ui, p: &FrmPastasComponents, nome: &str) -> String {
    let icone = Icon {
        id: na_linha(ui, p, nome, "icnPasta"),
    };
    ui.color_name(icone.id, "color")
        .map_or_else(|| icone.color(ui).to_hex(), str::to_owned)
        .to_lowercase()
}

/// O ponteiro sobre o canto esquerdo de `alvo` (na linha, o espaço antes do ícone).
fn passar_o_mouse(ui: &mut Ui, alvo: ComponentId) {
    let r = ui.absolute_rect(alvo).expect("o alvo tem lugar");
    let janela = principal(ui);
    ui.pointer_move(
        janela,
        PointerEvent {
            position: PointF::new(r.x + 3.0, r.y + r.height / 2.0),
            ..PointerEvent::default()
        },
    );
    ui.process_posted();
}

fn tecla(ui: &mut Ui, key: Key) {
    let janela = principal(ui);
    ui.key_down(
        janela,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

/// O "⋯" da minha pasta `nome`: o mouse na linha, o clique, e o menu aberto.
fn abrir_o_menu(ui: &mut Ui, p: &FrmPastasComponents, nome: &str) {
    passar_o_mouse(ui, na_linha(ui, p, nome, "pnlPasta"));
    let opcoes = na_linha(ui, p, nome, "btnOpcoesPasta");
    assert!(
        conversa::generated::Button { id: opcoes }.visible(ui),
        "o ⋯ de {nome} com o mouse na linha"
    );
    assert!(ui.click(opcoes));
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, p.popOpcoesPasta.id)),
        "o menu de {nome} abre"
    );
}

/// O diálogo aberto (o aviso ou a confirmação).
fn dialogo(ui: &mut Ui) -> conversa::generated::FrmConfirmacaoComponents {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo abre");
    let form = dialogos::aberto(ui).expect("o diálogo");
    FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo")
}

const COM_O_BRUNO: [&str; 3] = ["agenda (0)", "Receitas (2) 👥", "Trabalho (3)"];
const VAZIO: &str = "Crie pastas para guardar mensagens por assunto. Arraste ao lado das mensagens para selecioná-las e solte-as numa pasta.";

#[test]
fn o_botao_so_na_direta_abre_o_painel_com_as_pastas_em_ordem_e_fecha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;

    // No grupo, não há o botão.
    let c = abrir_o_chat(ui, &nucleo, GRUPO);
    assert!(esperar(ui, |ui| c.btnParticipantes.visible(ui)), "o cabeçalho do grupo");
    assert!(!c.btnPastas.visible(ui), "no grupo, sem pastas");

    // Na direta, há, sem a marca; o clique abre o painel e marca o botão.
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    assert!(esperar(ui, |ui| c.btnPastas.visible(ui)), "na direta, o botão");
    assert_eq!(c.btnPastas.hint(ui), "Pastas de mensagens");
    assert!(!c.btnPastas.checked(ui));
    let p = abrir_o_painel(ui, &c);
    assert!(
        esperar(ui, |ui| c.btnPastas.checked(ui)),
        "o botão marcado com o painel aberto"
    );
    assert_eq!(p.lblTitulo.text(ui), "Pastas");
    assert_eq!(p.btnNovaPasta.hint(ui), "Nova pasta");
    assert_eq!(p.btnFechar.hint(ui), "Fechar");

    // A ordem pelo nome, sem maiúsculas; a do Bruno que ele não compartilhou não aparece.
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == COM_O_BRUNO),
        "as pastas: {:?}",
        linhas(ui, &p)
    );
    assert!(!p.lblVazio.visible(ui));
    // A cor da pasta no ícone; sem cor, a principal do tema.
    assert_eq!(cor_do_icone(ui, &p, "Trabalho"), "#ef4444");
    assert_eq!(cor_do_icone(ui, &p, "agenda"), "primaria");
    // A do Bruno diz de quem é.
    assert_eq!(
        Panel {
            id: na_linha(ui, &p, "Receitas", "pnlPasta")
        }
        .hint(ui),
        "Receitas (compartilhada por Bruno Lima)"
    );
    assert_eq!(
        Icon {
            id: na_linha(ui, &p, "Receitas", "icnCompartilhada")
        }
        .hint(ui),
        "Compartilhada por Bruno Lima"
    );
    assert_eq!(
        Panel {
            id: na_linha(ui, &p, "agenda", "pnlPasta")
        }
        .hint(ui),
        "agenda"
    );

    // O botão de novo fecha, e a marca sai.
    assert!(ui.click(c.btnPastas.id));
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o painel fecha");
    assert!(!ui.contains(p.form.id));
    assert!(esperar(ui, |ui| !c.btnPastas.checked(ui)));

    // De novo aberto, o X fecha, e a marca sai.
    let p = abrir_o_painel(ui, &c);
    assert!(ui.click(p.btnFechar.id));
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o X fecha");
    assert!(esperar(ui, |ui| !c.btnPastas.checked(ui)));

    // Um painel à direita de cada vez: o do grupo (pelo menu da lista) dá lugar ao das pastas, e
    // o das pastas ao do grupo.
    abrir_o_painel(ui, &c);
    grupo::abrir(ui, &nucleo, GRUPO).expect("o painel do grupo abre");
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o do grupo tira o das pastas");
    assert!(esperar(ui, |ui| !c.btnPastas.checked(ui)));
    assert!(grupo::aberto(ui).is_some());
    abrir_o_painel(ui, &c);
    assert!(grupo::aberto(ui).is_none(), "o das pastas tira o do grupo");
    assert!(esperar(ui, |ui| c.btnPastas.checked(ui)));
}

#[test]
fn a_nova_pasta_vai_pelo_enter_e_pela_saida_do_foco_e_o_esc_desiste() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = principal(ui);

    // A direta com a Carla não tem pastas: o texto do web.
    let c = abrir_o_chat(ui, &nucleo, COM_A_CARLA);
    let p = abrir_o_painel(ui, &c);
    assert!(esperar(ui, |ui| p.lblVazio.visible(ui)), "o texto da lista vazia");
    assert_eq!(p.lblVazio.text(ui), VAZIO);
    assert!(!p.edtNovaPasta.visible(ui));

    // O "Nova pasta": o campo vazio no topo, com o foco, e o texto sai.
    assert!(ui.click(p.btnNovaPasta.id));
    ui.process_posted();
    assert!(p.edtNovaPasta.visible(ui));
    assert_eq!(p.edtNovaPasta.placeholder(ui), "Nome da pasta");
    assert_eq!(ui.focused(janela), Some(p.edtNovaPasta.id));
    assert!(!p.lblVazio.visible(ui));

    // O Esc desiste: nada vai, o campo some e o texto volta.
    p.edtNovaPasta.set_text(ui, "Nada");
    tecla(ui, Key::Escape);
    assert!(!p.edtNovaPasta.visible(ui));
    assert!(p.lblVazio.visible(ui));
    assert_eq!(ui.focused(janela), Some(p.btnNovaPasta.id));
    assert!(painel(ui).is_some(), "o Esc do campo não fecha o painel");

    // O nome só de espaços não cria.
    assert!(ui.click(p.btnNovaPasta.id));
    p.edtNovaPasta.set_text(ui, "   ");
    tecla(ui, Key::Enter);
    assert!(!p.edtNovaPasta.visible(ui));
    deixar_andar(ui);
    assert!(servidor.mudancas().is_empty(), "{:?}", servidor.mudancas());

    // O Enter cria, sem os espaços.
    assert!(ui.click(p.btnNovaPasta.id));
    p.edtNovaPasta.set_text(ui, "  Ideias ");
    tecla(ui, Key::Enter);
    assert!(!p.edtNovaPasta.visible(ui), "o campo some na hora");
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == ["Ideias (0)"]),
        "as pastas: {:?}",
        linhas(ui, &p)
    );
    assert!(!p.lblVazio.visible(ui));

    // A saída do foco cria também (o `blur` do web), e a lista fica em ordem.
    assert!(ui.click(p.btnNovaPasta.id));
    p.edtNovaPasta.set_text(ui, "compras");
    assert!(ui.set_focus(p.btnNovaPasta.id));
    ui.process_posted();
    assert!(!p.edtNovaPasta.visible(ui));
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == ["compras (0)", "Ideias (0)"]),
        "as pastas: {:?}",
        linhas(ui, &p)
    );
    assert_eq!(
        servidor.mudancas(),
        [
            format!(r#"PUT /api/pasta {{"conversa_id":{COM_A_CARLA},"nome":"Ideias","cor":"","compartilhada":false}}"#),
            format!(
                r#"PUT /api/pasta {{"conversa_id":{COM_A_CARLA},"nome":"compras","cor":"","compartilhada":false}}"#
            ),
        ]
    );

    // A recusa do servidor: o aviso com o título da ação e o texto dele, só com o "OK".
    servidor.pastas.lock().expect("as pastas").recusar_criacao = true;
    assert!(ui.click(p.btnNovaPasta.id));
    p.edtNovaPasta.set_text(ui, "Mais uma");
    tecla(ui, Key::Enter);
    let d = dialogo(ui);
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível criar a pasta");
    assert_eq!(d.lblMensagem.text(ui), LIMITE);
    assert!(!d.btnCancelar.visible(ui), "só o OK");
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    assert_eq!(linhas(ui, &p), ["compras (0)", "Ideias (0)"], "a lista não muda");
}

#[test]
fn o_menu_da_minha_pasta_renomeia_muda_a_cor_compartilha_e_exclui_com_confirmacao() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = principal(ui);
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    let p = abrir_o_painel(ui, &c);
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == COM_O_BRUNO),
        "as pastas: {:?}",
        linhas(ui, &p)
    );

    // O "⋯" só com o mouse na minha linha; na da outra pessoa, o número fica.
    let opcoes = |ui: &Ui, nome: &str| {
        conversa::generated::Button {
            id: na_linha(ui, &p, nome, "btnOpcoesPasta"),
        }
        .visible(ui)
    };
    assert!(!opcoes(ui, "Trabalho"));
    passar_o_mouse(ui, na_linha(ui, &p, "Trabalho", "pnlPasta"));
    assert!(opcoes(ui, "Trabalho"), "o ⋯ no lugar do número");
    assert!(
        !Label {
            id: na_linha(ui, &p, "Trabalho", "lblQuantidade")
        }
        .visible(ui)
    );
    passar_o_mouse(ui, na_linha(ui, &p, "Receitas", "pnlPasta"));
    assert!(!opcoes(ui, "Trabalho"), "o mouse saiu da linha");
    assert!(!opcoes(ui, "Receitas"), "a do Bruno não tem menu");
    assert!(
        Label {
            id: na_linha(ui, &p, "Receitas", "lblQuantidade")
        }
        .visible(ui)
    );

    // O menu: o compartilhar com o nome da outra pessoa, e o anel na cor atual (a vermelha).
    abrir_o_menu(ui, &p, "Trabalho");
    assert_eq!(p.btnRenomearPasta.text(ui), "Renomear");
    assert_eq!(p.lblCompartilharPasta.text(ui), "Compartilhar com Bruno Lima");
    assert_eq!(p.btnExcluirPasta.text(ui), "Excluir");
    assert_eq!(p.pnlCor0.hint(ui), "Cor do tema");
    assert_eq!(p.pnlCor1.fill(ui).to_hex().to_lowercase(), "#ef4444");
    assert!(p.pnlCor1.stroke_width(ui) > 1.5, "o anel na vermelha");
    assert!(p.pnlCor0.stroke_width(ui) < 0.5);
    // Com o menu aberto, o "⋯" fica, mesmo com o mouse em outra linha.
    passar_o_mouse(ui, na_linha(ui, &p, "agenda", "pnlPasta"));
    assert!(opcoes(ui, "Trabalho"), "o ⋯ do menu aberto");

    // "Renomear": o nome vira campo, com o foco; o Esc desiste.
    assert!(ui.click(p.btnRenomearPasta.id));
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, p.popOpcoesPasta.id)),
        "o menu fecha"
    );
    ui.update_layout();
    let campo = Edit {
        id: na_linha(ui, &p, "Trabalho", "edtRenomearPasta"),
    };
    assert!(campo.visible(ui), "o campo no lugar do nome");
    assert_eq!(campo.text(ui), "Trabalho");
    assert_eq!(ui.focused(janela), Some(campo.id));
    campo.set_text(ui, "Outro");
    tecla(ui, Key::Escape);
    assert!(!campo.visible(ui));
    assert!(painel(ui).is_some(), "o Esc do campo não fecha o painel");
    deixar_andar(ui);
    assert!(servidor.mudancas().is_empty(), "{:?}", servidor.mudancas());
    assert_eq!(linhas(ui, &p), COM_O_BRUNO);

    // De novo: o Enter manda o nome novo, sem os espaços, e a lista fica em ordem.
    abrir_o_menu(ui, &p, "Trabalho");
    assert!(ui.click(p.btnRenomearPasta.id));
    assert!(esperar(ui, |ui| !Popover::is_open(ui, p.popOpcoesPasta.id)));
    let campo = Edit {
        id: na_linha(ui, &p, "Trabalho", "edtRenomearPasta"),
    };
    campo.set_text(ui, " Projetos ");
    tecla(ui, Key::Enter);
    let renomeada = ["agenda (0)", "Projetos (3)", "Receitas (2) 👥"];
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == renomeada),
        "as pastas: {:?}",
        linhas(ui, &p)
    );

    // A saída do foco manda também; o mesmo nome não vai.
    abrir_o_menu(ui, &p, "agenda");
    assert!(ui.click(p.btnRenomearPasta.id));
    assert!(esperar(ui, |ui| !Popover::is_open(ui, p.popOpcoesPasta.id)));
    let campo = Edit {
        id: na_linha(ui, &p, "agenda", "edtRenomearPasta"),
    };
    assert!(ui.set_focus(p.btnNovaPasta.id));
    ui.process_posted();
    assert!(!campo.visible(ui));
    abrir_o_menu(ui, &p, "agenda");
    assert!(ui.click(p.btnRenomearPasta.id));
    assert!(esperar(ui, |ui| !Popover::is_open(ui, p.popOpcoesPasta.id)));
    let campo = Edit {
        id: na_linha(ui, &p, "agenda", "edtRenomearPasta"),
    };
    campo.set_text(ui, "Agenda 2026");
    assert!(ui.set_focus(p.btnNovaPasta.id));
    let renomeadas = ["Agenda 2026 (0)", "Projetos (3)", "Receitas (2) 👥"];
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == renomeadas),
        "as pastas: {:?}",
        linhas(ui, &p)
    );

    // A cor: a do tema (sem cor) e outra das do web; o ícone acompanha.
    abrir_o_menu(ui, &p, "Projetos");
    assert!(ui.click(p.pnlCor0.id));
    assert!(esperar(ui, |ui| cor_do_icone(ui, &p, "Projetos") == "primaria"));
    abrir_o_menu(ui, &p, "Projetos");
    assert!(p.pnlCor0.stroke_width(ui) > 1.5, "o anel na cor do tema");
    assert!(ui.click(p.pnlCor5.id));
    assert!(esperar(ui, |ui| cor_do_icone(ui, &p, "Projetos") == "#3b82f6"));

    // Compartilhar: as pessoas na linha, com a dica; o menu passa a deixar de compartilhar.
    abrir_o_menu(ui, &p, "Projetos");
    assert!(ui.click(p.pnlCompartilharPasta.id));
    let compartilhada = ["Agenda 2026 (0)", "Projetos (3) 👥", "Receitas (2) 👥"];
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == compartilhada),
        "as pastas: {:?}",
        linhas(ui, &p)
    );
    assert_eq!(
        Icon {
            id: na_linha(ui, &p, "Projetos", "icnCompartilhada")
        }
        .hint(ui),
        "Compartilhada com Bruno Lima"
    );
    abrir_o_menu(ui, &p, "Projetos");
    assert_eq!(p.lblCompartilharPasta.text(ui), "Deixar de compartilhar");
    // O Esc fecha o menu, e só ele.
    tecla(ui, Key::Escape);
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, p.popOpcoesPasta.id)),
        "o Esc fecha o menu"
    );
    assert!(painel(ui).is_some());

    // Excluir: a confirmação de perigo, que diz que sai também da outra pessoa; o "Cancelar" não
    // manda nada.
    let antes = servidor.mudancas().len();
    abrir_o_menu(ui, &p, "Projetos");
    assert!(ui.click(p.btnExcluirPasta.id));
    let d = dialogo(ui);
    assert_eq!(d.lblTitulo.text(ui), "Excluir pasta");
    assert_eq!(
        d.lblMensagem.text(ui),
        "A pasta \"Projetos\" sai daqui e de Bruno Lima. As mensagens continuam na conversa."
    );
    assert_eq!(d.btnConfirmar.text(ui), "Excluir");
    assert_eq!(d.btnConfirmar.style(ui), ButtonStyle::Danger, "o botão vermelho");
    assert!(ui.click(d.btnCancelar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    deixar_andar(ui);
    assert_eq!(servidor.mudancas().len(), antes, "o cancelar não manda nada");
    abrir_o_menu(ui, &p, "Projetos");
    assert!(ui.click(p.btnExcluirPasta.id));
    let d = dialogo(ui);
    assert!(ui.click(d.btnConfirmar.id));
    let sem_ela = ["Agenda 2026 (0)", "Receitas (2) 👥"];
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == sem_ela),
        "as pastas: {:?}",
        linhas(ui, &p)
    );

    assert_eq!(
        servidor.mudancas(),
        [
            r#"PATCH /api/pasta {"id":1,"nome":"Projetos"}"#,
            r#"PATCH /api/pasta {"id":3,"nome":"Agenda 2026"}"#,
            r#"PATCH /api/pasta {"id":1,"cor":""}"#,
            r##"PATCH /api/pasta {"id":1,"cor":"#3b82f6"}"##,
            r#"PATCH /api/pasta {"id":1,"compartilhada":true}"#,
            "DELETE /api/pasta?id=1",
        ]
    );
}

#[test]
fn entre_diretas_o_painel_fica_o_ws67_rele_e_o_grupo_e_o_fim_da_sessao_fecham() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    let p = abrir_o_painel(ui, &c);
    assert!(esperar(ui, |ui| linhas(ui, &p) == COM_O_BRUNO));

    // Outra direta: o painel fica, com as pastas dela (nenhuma), e o botão do chat novo marcado.
    let c = abrir_o_chat(ui, &nucleo, COM_A_CARLA);
    assert!(esperar(ui, |ui| pastas::aberto(ui).is_some_and(|(_, id)| id == COM_A_CARLA)));
    let p = painel(ui).expect("o painel da direta da Carla");
    assert!(esperar(ui, |ui| p.lblVazio.visible(ui)), "sem pastas com a Carla");
    assert!(
        esperar(ui, |ui| c.btnPastas.checked(ui)),
        "o botão do chat novo marcado"
    );

    // O WS 67: a Carla compartilhou uma pasta; a lista é lida de novo e aparece.
    let antes = servidor.leituras(COM_A_CARLA);
    let viagem = servidor
        .pastas
        .lock()
        .expect("as pastas")
        .guardar(COM_A_CARLA, CARLA, "Viagem", "#22c55e", true, 4);
    conexao.enviar(&format!(
        r#"{{"tipo":67,"conversa_id":{COM_A_CARLA},"pasta_id":{viagem}}}"#
    ));
    assert!(
        esperar(ui, |ui| linhas(ui, &p) == ["Viagem (4) 👥"]),
        "as pastas: {:?}",
        linhas(ui, &p)
    );
    assert!(servidor.leituras(COM_A_CARLA) > antes);
    assert!(!p.lblVazio.visible(ui));
    assert_eq!(
        Panel {
            id: na_linha(ui, &p, "Viagem", "pnlPasta")
        }
        .hint(ui),
        "Viagem (compartilhada por Carla Ávila)"
    );

    // O grupo: o painel fecha.
    let c = abrir_o_chat(ui, &nucleo, GRUPO);
    assert!(esperar(ui, |ui| painel(ui).is_none()), "no grupo, o painel fecha");
    assert!(!ui.contains(p.form.id));
    assert!(esperar(ui, |ui| c.btnParticipantes.visible(ui)), "o cabeçalho do grupo");
    assert!(!c.btnPastas.visible(ui));

    // De volta à direta, o painel não volta sozinho.
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    deixar_andar(ui);
    assert!(painel(ui).is_none());
    assert!(!c.btnPastas.checked(ui));

    // O fim da sessão leva o painel junto com a lista.
    let p = abrir_o_painel(ui, &c);
    let janela = FrmPrincipal::components(ui).expect("principal");
    ui.fire(janela.btnConfiguracoes.id, "on_click", &EventArgs::None);
    ui.process_posted();
    ui.fire(janela.btnSairDaConta.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o painel fecha com a sessão");
    assert!(!ui.contains(p.form.id));
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do painel das pastas (a lista, e o menu de uma pasta aberto), desenhadas pelo
/// renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual, 👤).
/// Não roda com os outros testes: `cargo test -p conversa --test pastas_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_pastas() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let c = abrir_o_chat(&mut h.ui, &nucleo, DIRETA);
    let p = abrir_o_painel(&mut h.ui, &c);
    assert!(esperar(&mut h.ui, |ui| linhas(ui, &p) == COM_O_BRUNO));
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
    foto(&mut h, "pastas.png");
    abrir_o_menu(&mut h.ui, &p, "Trabalho");
    passar_o_mouse(&mut h.ui, p.btnRenomearPasta.id);
    foto(&mut h, "pastas-menu.png");
}

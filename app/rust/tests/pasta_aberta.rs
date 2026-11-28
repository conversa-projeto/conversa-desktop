//! Teste da 3.22 (`TODO.md`, FC-318, MSG-23, MSG-24; W `ChatDaPasta.vue`, `MessageBubble.vue` e
//! `stores/pastas.ts`; K `Pastas.kt`): as marcas das pastas nas bolhas e a pasta aberta, sem janela
//! de verdade, com o banco em memória, o socket falso e um servidor falso que guarda as pastas e as
//! mensagens delas como o `src/pastas.ts` (nada sai da máquina).
//!
//! - até três bolinhas na cor da pasta, só das pastas da lista, na ordem da mensagem: na minha,
//!   atrás do status, com "Na pasta ..."; na de outra pessoa, depois da bolha, com "Pasta ...", e o
//!   clique abre a pasta; a cor nova e o WS 67 (pôr e tirar) mudam as bolinhas;
//! - a pasta abre pela linha do painel (marcada) e pela bolinha, por cima das mensagens e do campo:
//!   o nome, a contagem, as 50 mais recentes da mais antiga para a mais nova, as ocultas como
//!   "Mensagem oculta", e perto do topo as anteriores (`antes` = a mais antiga); o Esc e o "Voltar
//!   ao chat" voltam, e a outra conversa fecha;
//! - "Tirar da pasta" de uma (pelo menu) e das selecionadas (Ctrl + clique, a pílula), com o
//!   `DELETE` e o corpo JSON; a recusa vira o aviso; o Esc limpa a seleção antes de voltar; "Ver na
//!   conversa" volta ao chat na mensagem; a pasta excluída fecha.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, Ui, WheelEvent};
use conversa::componentes::dialogos;
use conversa::generated::{
    FlowLayout, FrmChatComponents, FrmConfirmacao, FrmPastaAbertaComponents, FrmPastasComponents, Label, Markdown,
    Panel, PanelStyle,
};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::pasta_aberta::ligacao as pasta_aberta;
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
const SENHA: &str = "senha-do-teste-da-pasta-aberta";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A direta com a Carla, que o teste põe na lista.
const COM_A_CARLA: i64 = 45;
/// As pastas da direta com o Bruno: duas minhas, a que ele compartilhou e uma dele que eu não vejo.
const TRABALHO: i64 = 1;
const RECEITAS: i64 = 2;
const AGENDA: i64 = 3;
const SEGREDO: i64 = 4;
/// As mensagens do chat (a 100 do Bruno, a 101 minha, a 102 do Bruno).
const NO_CHAT: [i64; 3] = [100, 101, 102];
/// A oculta, numa pasta.
const OCULTA: i64 = 1002;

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
}

fn erro(status: u16, texto: &str) -> RespostaFalsa {
    RespostaFalsa::json(status, &json!({ "error": texto }).to_string())
}

/// O que o `GET /mensagens` da direta manda em volta da `referencia` (7.8): a conversa toda é a
/// 1000..=1052 (as de dias de novembro) e depois as do chat; as `previas` até ela e as `seguintes`
/// a partir dela, com ela uma vez só, como o servidor (doc 01 §10.4).
fn contexto(referencia: i64, previas: i64, seguintes: i64) -> Vec<i64> {
    let conversa: Vec<i64> = (1000..=1052).chain(NO_CHAT).collect();
    let Some(onde) = conversa.iter().position(|&m| m == referencia) else {
        return Vec::new();
    };
    let lado = |n: i64| usize::try_from(n).unwrap_or(0).min(100);
    let de = onde.saturating_sub(lado(previas).saturating_sub(1));
    let ate = (onde + lado(seguintes)).min(conversa.len());
    conversa[de..ate.max(onde + 1)].to_vec()
}

/// A mensagem `id` como o servidor manda: as ímpares são minhas; a 1002 está oculta. As do chat
/// são de hoje, e as outras, de dias de novembro (dez por dia).
fn mensagem_json(id: i64, pastas: &[i64]) -> Value {
    const FRASES: [&str; 5] = [
        "Reunião amanhã às 10h, ok?",
        "Combinado. Levo o relatório.",
        "O contrato chegou assinado.",
        "Mandei a planilha atualizada.",
        "Vamos fechar a pauta na sexta.",
    ];
    let inserida = if id < 1000 {
        format!("2026-11-13T09:{:02}:00.000Z", id - 100)
    } else {
        format!("2026-11-{:02}T10:{:02}:00.000Z", 1 + (id - 1000) / 10, (id - 1000) % 60)
    };
    let texto = format!("Mensagem {id}: {}", FRASES[usize::try_from(id % 5).unwrap_or(0)]);
    let (remetente_id, remetente) = if id % 2 == 1 {
        (EU, "Ana Souza")
    } else {
        (BRUNO, "Bruno Lima")
    };
    let mut m = json!({
        "id": id, "remetente_id": remetente_id, "remetente": remetente, "conversa_id": DIRETA,
        "inserida": inserida, "recebida": true, "visualizada": true,
        "conteudos": [{"id": 10_000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
        "pastas": pastas,
    });
    if id == OCULTA {
        m["excluida_em"] = json!("2026-11-02T00:00:00.000Z");
    }
    m
}

/// As pastas do servidor falso e as mensagens de cada uma, com as rotas do `src/pastas.ts` (doc 01
/// §10.17). Com `recusar_tirar`, o `DELETE /pasta/mensagens` volta o 404 da pasta que sumiu.
struct Pastas {
    guardadas: Vec<Guardada>,
    /// (pasta, mensagem).
    vinculos: Vec<(i64, i64)>,
    recusar_tirar: bool,
}

impl Pastas {
    fn novas() -> Self {
        let pasta = |id, dono_id, nome: &str, cor: &str, compartilhada| Guardada {
            id,
            conversa_id: DIRETA,
            dono_id,
            nome: nome.into(),
            cor: cor.into(),
            compartilhada,
        };
        let mut vinculos = vec![(TRABALHO, 100), (TRABALHO, 101), (RECEITAS, 100), (AGENDA, 101)];
        vinculos.extend((1000..=1052).map(|m| (TRABALHO, m)));
        Self {
            guardadas: vec![
                pasta(TRABALHO, EU, "Trabalho", "#ef4444", false),
                pasta(RECEITAS, BRUNO, "Receitas", "", true),
                pasta(AGENDA, EU, "agenda", "", false),
                pasta(SEGREDO, BRUNO, "Segredo", "", false),
            ],
            vinculos,
            recusar_tirar: false,
        }
    }

    fn visivel(&self, id: i64) -> bool {
        self.guardadas
            .iter()
            .any(|p| p.id == id && (p.dono_id == EU || p.compartilhada))
    }

    fn json(&self, p: &Guardada) -> Value {
        let mensagens = self.vinculos.iter().filter(|(pasta, _)| *pasta == p.id).count();
        json!({
            "id": p.id, "conversa_id": p.conversa_id, "dono_id": p.dono_id, "nome": p.nome,
            "cor": p.cor, "compartilhada": p.compartilhada, "mensagens": mensagens,
        })
    }

    /// As pastas da mensagem, como o `MensagemResposta` (as que eu vejo).
    fn da_mensagem(&self, mensagem: i64) -> Vec<i64> {
        self.vinculos
            .iter()
            .filter(|(pasta, m)| *m == mensagem && self.visivel(*pasta))
            .map(|(pasta, _)| *pasta)
            .collect()
    }

    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        let corpo: Value = r
            .corpo_texto()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or(Value::Null);
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/pastas") => {
                let conversa = r.parametro("conversa")?.parse::<i64>().ok()?;
                let lista: Vec<Value> = self
                    .guardadas
                    .iter()
                    .filter(|p| p.conversa_id == conversa && self.visivel(p.id))
                    .map(|p| self.json(p))
                    .collect();
                RespostaFalsa::json(200, &Value::Array(lista).to_string())
            }
            ("PATCH", "/api/pasta") => {
                let id = corpo["id"].as_i64()?;
                let pasta = self.guardadas.iter_mut().find(|p| p.id == id)?;
                if let Some(cor) = corpo["cor"].as_str() {
                    pasta.cor = cor.to_owned();
                }
                let pasta = pasta.clone();
                RespostaFalsa::json(200, &self.json(&pasta).to_string())
            }
            ("DELETE", "/api/pasta") => {
                let id = r.parametro("id")?.parse::<i64>().ok()?;
                self.guardadas.retain(|p| p.id != id);
                self.vinculos.retain(|(pasta, _)| *pasta != id);
                RespostaFalsa::json(200, &json!({ "id": id }).to_string())
            }
            ("GET", "/api/pasta/mensagens") => {
                let id = r.parametro("id")?.parse::<i64>().ok()?;
                let antes = r.parametro("antes")?.parse::<i64>().ok()?;
                if !self.visivel(id) {
                    return Some(erro(404, "Pasta não encontrada!"));
                }
                let mut ids: Vec<i64> = self
                    .vinculos
                    .iter()
                    .filter(|(pasta, m)| *pasta == id && (antes == 0 || *m < antes))
                    .map(|(_, m)| *m)
                    .collect();
                ids.sort_unstable();
                let pagina = &ids[ids.len().saturating_sub(50)..];
                let lista: Vec<Value> = pagina.iter().map(|&m| mensagem_json(m, &self.da_mensagem(m))).collect();
                RespostaFalsa::json(200, &Value::Array(lista).to_string())
            }
            ("DELETE", "/api/pasta/mensagens") => {
                let id = corpo["pasta_id"].as_i64()?;
                if self.recusar_tirar || !self.visivel(id) {
                    return Some(erro(404, "Pasta não encontrada!"));
                }
                let tirar: Vec<i64> = corpo["mensagens"]
                    .as_array()?
                    .iter()
                    .filter_map(Value::as_i64)
                    .collect();
                let antes = self.vinculos.len();
                self.vinculos.retain(|(pasta, m)| !(*pasta == id && tirar.contains(m)));
                let tiradas = antes - self.vinculos.len();
                RespostaFalsa::json(200, &json!({ "pasta_id": id, "tiradas": tiradas }).to_string())
            }
            _ => return None,
        })
    }
}

/// O servidor falso: a lista da *fixture* com a direta da Carla, os contatos, as três mensagens da
/// direta com o Bruno (as outras conversas sem mensagens) e as pastas.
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
        carla["destinatario_id"] = json!(10);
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
        let pastas = Arc::new(Mutex::new(Pastas::novas()));
        http.despachar({
            let pastas = Arc::clone(&pastas);
            move |r| {
                let mut guardadas = pastas.lock().expect("as pastas");
                if let Some(resposta) = guardadas.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") => {
                        let da_direta = r.parametro("conversa").as_deref() == Some("42");
                        let numero = |nome: &str| r.parametro(nome).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
                        let referencia = numero("mensagemreferencia");
                        let lista: Vec<Value> = if da_direta && referencia >= 1000 {
                            // O contexto de uma antiga, do "Ir para a mensagem" (7.8).
                            contexto(referencia, numero("mensagensprevias"), numero("mensagensseguintes"))
                                .into_iter()
                                .map(|m| mensagem_json(m, &guardadas.da_mensagem(m)))
                                .collect()
                        } else if da_direta && referencia == 0 {
                            NO_CHAT
                                .iter()
                                .map(|&m| {
                                    // A 100 diz também a pasta que eu não vejo (o servidor não manda;
                                    // a tela não confia).
                                    let mut ids = guardadas.da_mensagem(m);
                                    if m == 100 {
                                        ids.insert(0, SEGREDO);
                                    }
                                    mensagem_json(m, &ids)
                                })
                                .collect()
                        } else {
                            Vec::new()
                        };
                        Some(RespostaFalsa::json(200, &Value::Array(lista).to_string()))
                    }
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, pastas }
    }

    /// Os `DELETE /api/pasta/mensagens`, com o corpo.
    fn tiradas(&self) -> Vec<String> {
        self.http
            .recebidas_em("DELETE", "/api/pasta/mensagens")
            .iter()
            .filter_map(|r| r.corpo_texto().map(str::to_owned))
            .collect()
    }

    /// O `antes` de cada leitura das mensagens da pasta `pasta`.
    fn leituras_da_pasta(&self, pasta: i64) -> Vec<String> {
        let id = pasta.to_string();
        self.http
            .recebidas_em("GET", "/api/pasta/mensagens")
            .iter()
            .filter(|r| r.parametro("id").as_deref() == Some(id.as_str()))
            .filter_map(|r| r.parametro("antes"))
            .collect()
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
    while ![DIRETA, COM_A_CARLA]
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

/// A janela aberta, com o chat da conversa `conversa_id` e as mensagens dele à vista.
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

/// O texto do `Markdown` `md`, se ele e a bolha dele estão à mostra, sem as barras (a bolha escapa a
/// pontuação).
fn texto_da_bolha(ui: &Ui, md: ComponentId) -> Option<String> {
    let texto = Markdown { id: md };
    let bolha = ui.parent(md)?;
    (texto.visible(ui) && Panel { id: bolha }.visible(ui)).then(|| texto.text(ui).replace('\\', ""))
}

/// O índice da mensagem `id` do chat na lista, se ela está à vista.
fn no_chat(ui: &Ui, c: &FrmChatComponents, id: i64) -> Option<usize> {
    let lista = c.lstMensagens.id;
    let prefixo = format!("Mensagem {id}:");
    VirtualList::visible(ui, lista).into_iter().find(|&i| {
        [c.mdTextoOutro.id, c.mdTextoPropria.id].into_iter().any(|modelo| {
            VirtualList::part(ui, lista, i, modelo)
                .and_then(|md| texto_da_bolha(ui, md))
                .is_some_and(|t| t.starts_with(&prefixo))
        })
    })
}

/// As bolinhas da mensagem `id` do chat: (a cor, a dica) de cada uma à mostra, do lado dela.
fn bolinhas(ui: &Ui, c: &FrmChatComponents, id: i64) -> Vec<(String, String)> {
    let Some(i) = no_chat(ui, c, id) else {
        return Vec::new();
    };
    let lista = c.lstMensagens.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, i, modelo);
    let mut saida = Vec::new();
    for (lugar, modelos) in [
        (
            c.lytPastasPropria.id,
            [c.pnlMarcaPropria1.id, c.pnlMarcaPropria2.id, c.pnlMarcaPropria3.id],
        ),
        (
            c.lytPastasOutro.id,
            [c.pnlMarcaOutro1.id, c.pnlMarcaOutro2.id, c.pnlMarcaOutro3.id],
        ),
    ] {
        let Some(lugar) = parte(lugar) else { continue };
        if !(FlowLayout { id: lugar }).visible(ui) {
            continue;
        }
        for modelo in modelos {
            if let Some(b) = parte(modelo).map(|id| Panel { id })
                && b.visible(ui)
            {
                let cor = ui
                    .color_name(b.id, "fill")
                    .map_or_else(|| b.fill(ui).to_hex(), str::to_owned);
                saida.push((cor.to_lowercase(), b.hint(ui)));
            }
        }
    }
    saida
}

/// A bolinha `n` (de 1 a 3) da mensagem `id`, na de outra pessoa.
fn bolinha_da_outra(ui: &Ui, c: &FrmChatComponents, id: i64, n: usize) -> ComponentId {
    let i = no_chat(ui, c, id).unwrap_or_else(|| panic!("a mensagem {id} à vista"));
    let modelo = [c.pnlMarcaOutro1.id, c.pnlMarcaOutro2.id, c.pnlMarcaOutro3.id][n - 1];
    VirtualList::part(ui, c.lstMensagens.id, i, modelo).expect("a bolinha")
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
        esperar(ui, |ui| p.lstPastas.visible(ui)
            && VirtualList::visible(ui, p.lstPastas.id).len() == 3),
        "as pastas carregam"
    );
    p
}

/// A linha (o `pnlPasta`) da pasta `nome` no painel.
fn linha_do_painel(ui: &Ui, p: &FrmPastasComponents, nome: &str) -> ComponentId {
    VirtualList::visible(ui, p.lstPastas.id)
        .into_iter()
        .find_map(|i| {
            let row = VirtualList::item(ui, p.lstPastas.id, i)?;
            let rotulo = Label {
                id: ui.find_in(row, "lblNomePasta")?,
            };
            (rotulo.text(ui) == nome).then(|| ui.find_in(row, "pnlPasta"))?
        })
        .unwrap_or_else(|| panic!("a linha de {nome} no painel"))
}

/// A pasta aberta, se houver.
fn aberta(ui: &Ui) -> Option<FrmPastaAbertaComponents> {
    pasta_aberta::aberta(ui).map(|(a, _, _)| a)
}

/// As mensagens à vista na pasta aberta: "Mensagem N" (o começo do texto), com "→ " na minha.
fn na_pasta(ui: &Ui, a: &FrmPastaAbertaComponents) -> Vec<String> {
    let lista = a.lstPasta.id;
    VirtualList::visible(ui, lista)
        .into_iter()
        .filter_map(|i| {
            let propria = Panel {
                id: VirtualList::part(ui, lista, i, a.pnlBolhaPropriaPasta.id)?,
            };
            let modelo = if propria.visible(ui) {
                a.mdTextoPropriaPasta.id
            } else {
                a.mdTextoOutraPasta.id
            };
            let texto = texto_da_bolha(ui, VirtualList::part(ui, lista, i, modelo)?)?;
            let curto = texto.split(':').next().unwrap_or(&texto).to_owned();
            Some(if propria.visible(ui) {
                format!("→ {curto}")
            } else {
                curto
            })
        })
        .collect()
}

/// A linha (a cópia do `pnlItemPasta`) da mensagem `id` na pasta aberta.
fn linha_na_pasta(ui: &Ui, a: &FrmPastaAbertaComponents, id: i64) -> ComponentId {
    let lista = a.lstPasta.id;
    let prefixo = format!("Mensagem {id}:");
    VirtualList::visible(ui, lista)
        .into_iter()
        .find_map(|i| {
            let achou = [a.mdTextoOutraPasta.id, a.mdTextoPropriaPasta.id]
                .into_iter()
                .filter_map(|m| VirtualList::part(ui, lista, i, m))
                .any(|md| texto_da_bolha(ui, md).is_some_and(|t| t.starts_with(&prefixo)));
            achou.then(|| VirtualList::item(ui, lista, i))?
        })
        .unwrap_or_else(|| panic!("a mensagem {id} na pasta: {:?}", na_pasta(ui, a)))
}

/// O estilo da mensagem `id` na pasta aberta (o fundo da seleção fica nela, sem o separador de dia).
fn estilo_na_pasta(ui: &Ui, a: &FrmPastaAbertaComponents, id: i64) -> PanelStyle {
    let linha = linha_na_pasta(ui, a, id);
    let mensagem = ui.find_in(linha, "pnlMensagemPasta").expect("a mensagem da linha");
    Panel { id: mensagem }.style(ui)
}

fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = ui.absolute_rect(id).expect("o componente tem lugar");
    PointF::new(r.x + 4.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF, botao: PointerButton, modifiers: Modifiers) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        modifiers,
        ..PointerEvent::default()
    }
}

fn clicar_com(ui: &mut Ui, alvo: ComponentId, botao: PointerButton, modifiers: Modifiers) {
    let janela = principal(ui);
    let p = meio(ui, alvo);
    ui.pointer_down(janela, mouse(p, botao, modifiers));
    ui.pointer_up(janela, mouse(p, botao, modifiers));
    ui.process_posted();
}

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::default()
    }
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

/// O menu da mensagem `id` (o clique direito na linha) e o item `n` dele (de 1 a 3, os à mostra).
fn escolher_no_menu(ui: &mut Ui, a: &FrmPastaAbertaComponents, id: i64, n: usize) {
    clicar_com(
        ui,
        linha_na_pasta(ui, a, id),
        PointerButton::Secondary,
        Modifiers::default(),
    );
    for _ in 0..n {
        tecla(ui, Key::Down);
    }
    tecla(ui, Key::Enter);
}

/// A roda do mouse sobe a pasta aberta até a mais antiga (a 100) no topo, lendo as anteriores.
fn rolar_ate_a_mais_antiga(ui: &mut Ui, a: &FrmPastaAbertaComponents) {
    let janela = principal(ui);
    let inicio = Instant::now();
    while na_pasta(ui, a).first().is_none_or(|m| m != "Mensagem 100") {
        assert!(inicio.elapsed() < PRAZO, "a mais antiga no topo: {:?}", na_pasta(ui, a));
        let r = ui.absolute_rect(a.lstPasta.id).expect("a lista tem lugar");
        ui.wheel(
            janela,
            WheelEvent {
                position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
                delta: PointF::new(0.0, 2000.0),
                ..Default::default()
            },
        );
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_pela_linha(ui: &mut Ui, p: &FrmPastasComponents, nome: &str) -> FrmPastaAbertaComponents {
    assert!(ui.click(linha_do_painel(ui, p, nome)));
    assert!(esperar(ui, |ui| aberta(ui).is_some()), "a pasta {nome} abre");
    let a = aberta(ui).expect("a pasta aberta");
    assert!(esperar(ui, |ui| !na_pasta(ui, &a).is_empty()), "as mensagens da pasta");
    a
}

#[test]
fn as_bolinhas_mostram_ate_tres_pastas_na_cor_delas_e_acompanham_a_cor_e_o_ws67() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    assert!(
        esperar(ui, |ui| NO_CHAT.iter().all(|&m| no_chat(ui, &c, m).is_some())),
        "as mensagens do chat"
    );

    // A do Bruno: a "Receitas" e a "Trabalho", na ordem da mensagem (a que eu não vejo fica de
    // fora), mais claras, depois da bolha, com o nome de cada uma.
    let receitas = ("primaria/80".to_owned(), "Pasta Receitas".to_owned());
    let trabalho = ("#ef4444cc".to_owned(), "Pasta Trabalho".to_owned());
    assert!(
        esperar(ui, |ui| bolinhas(ui, &c, 100) == [trabalho.clone(), receitas.clone()]),
        "as bolinhas da 100: {:?}",
        bolinhas(ui, &c, 100)
    );
    let i = no_chat(ui, &c, 100).expect("a 100");
    let bolha = VirtualList::part(ui, c.lstMensagens.id, i, c.pnlBolhaOutro.id).expect("a bolha");
    let fim_da_bolha = ui
        .absolute_rect(bolha)
        .map(|r| r.x + r.width)
        .expect("a bolha tem lugar");
    let primeira = ui
        .absolute_rect(bolinha_da_outra(ui, &c, 100, 1))
        .expect("a bolinha tem lugar");
    assert!(
        primeira.x >= fim_da_bolha && primeira.x <= fim_da_bolha + 8.0,
        "a bolinha logo depois da bolha: {} e {fim_da_bolha}",
        primeira.x
    );
    let fim_da_linha = ui
        .absolute_rect(VirtualList::item(ui, c.lstMensagens.id, i).expect("a linha"))
        .expect("lugar");
    assert!(
        primeira.y + primeira.height <= fim_da_linha.y + fim_da_linha.height,
        "a altura da linha não muda"
    );
    // A minha: atrás do status, com as pastas dela na dica.
    let na_minha = |cor: &str| (cor.to_owned(), "Na pasta Trabalho, agenda".to_owned());
    assert_eq!(bolinhas(ui, &c, 101), [na_minha("#ef4444b3"), na_minha("primaria/70")]);
    assert!(bolinhas(ui, &c, 102).is_empty(), "sem pasta, sem bolinha");

    // A cor nova da pasta muda as bolinhas.
    let repositorio = nucleo.pastas().expect("as pastas");
    let lista = repositorio.da_conversa(DIRETA).expect("a lista lida");
    let pasta_trabalho = lista.iter().find(|p| p.id == TRABALHO).expect("a Trabalho").clone();
    rt.block_on(repositorio.mudar_a_cor(&pasta_trabalho, "#22c55e"))
        .expect("a cor muda");
    assert!(
        esperar(ui, |ui| bolinhas(ui, &c, 100)
            .first()
            .is_some_and(|(cor, _)| cor == "#22c55ecc")),
        "a cor nova: {:?}",
        bolinhas(ui, &c, 100)
    );
    assert_eq!(bolinhas(ui, &c, 101)[0].0, "#22c55eb3");

    // O WS 67: o web pôs a 102 na "agenda" e tirou a 100 da "Receitas".
    conexao.enviar(&format!(
        r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":{AGENDA},"mensagens":[102],"acao":"incluir"}}"#
    ));
    assert!(
        esperar(ui, |ui| bolinhas(ui, &c, 102)
            == [("primaria/80".to_owned(), "Pasta agenda".to_owned())]),
        "a 102 na agenda: {:?}",
        bolinhas(ui, &c, 102)
    );
    conexao.enviar(&format!(
        r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":{RECEITAS},"mensagens":[100],"acao":"tirar"}}"#
    ));
    assert!(
        esperar(ui, |ui| bolinhas(ui, &c, 100).len() == 1),
        "a 100 sem a Receitas: {:?}",
        bolinhas(ui, &c, 100)
    );

    // A bolinha da de outra pessoa abre a pasta dela.
    clicar_com(
        ui,
        bolinha_da_outra(ui, &c, 102, 1),
        PointerButton::Primary,
        Modifiers::default(),
    );
    assert!(
        esperar(ui, |ui| pasta_aberta::aberta(ui).is_some_and(|(_, _, p)| p == AGENDA)),
        "a bolinha abre a agenda"
    );
}

#[test]
fn a_pasta_abre_pela_linha_traz_50_por_vez_com_as_ocultas_e_o_esc_e_a_outra_conversa_fecham() {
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

    // O clique na linha abre a pasta por cima das mensagens e do campo; a linha fica marcada.
    let a = abrir_pela_linha(ui, &p, "Trabalho");
    assert_eq!(a.lblNomePastaAberta.text(ui), "Trabalho");
    assert!(
        esperar(ui, |ui| a.lblContagemPastaAberta.text(ui) == "· 55 mensagens"),
        "a contagem: {}",
        a.lblContagemPastaAberta.text(ui)
    );
    assert_eq!(a.icnPastaAberta.color(ui).to_hex().to_lowercase(), "#ef4444");
    assert_eq!(a.btnVoltarAoChat.text(ui), "Voltar ao chat");
    assert_eq!(a.btnVoltarAoChat.hint(ui), "Voltar ao chat (Esc)");
    assert!(esperar(ui, |ui| Panel {
        id: linha_do_painel(ui, &p, "Trabalho")
    }
    .style(ui)
        == PanelStyle::LinhaPastaAberta));
    assert_eq!(
        Panel {
            id: linha_do_painel(ui, &p, "agenda")
        }
        .style(ui),
        PanelStyle::LinhaPasta
    );
    let cobre = ui.absolute_rect(a.form.id).expect("a pasta tem lugar");
    let campo = ui.absolute_rect(c.pnlCampo.id).expect("o campo tem lugar");
    let cabecalho = ui.absolute_rect(c.pnlCabecalho.id).expect("o cabeçalho tem lugar");
    assert!(
        cobre.y >= cabecalho.y + cabecalho.height - 0.5,
        "o cabeçalho do chat fica à mostra"
    );
    assert!(
        cobre.y + cobre.height >= campo.y + campo.height - 0.5,
        "o campo fica por baixo"
    );
    assert_eq!(ui.focused(janela), Some(a.lstPasta.id));

    // As 50 mais recentes, da mais antiga para a mais nova (a última embaixo, à vista).
    assert_eq!(a.lstPasta.item_count(ui), 50);
    assert_eq!(servidor.leituras_da_pasta(TRABALHO), ["0"]);
    assert!(
        esperar(ui, |ui| na_pasta(ui, &a).last().is_some_and(|m| m == "Mensagem 1052")),
        "a mais nova embaixo: {:?}",
        na_pasta(ui, &a)
    );
    // Perto do topo, as anteriores à mais antiga (a 1003): as 5 que faltam, com a oculta.
    rolar_ate_a_mais_antiga(ui, &a);
    assert_eq!(a.lstPasta.item_count(ui), 55);
    assert_eq!(servidor.leituras_da_pasta(TRABALHO), ["0", "1003"]);
    let linha = linha_na_pasta(ui, &a, 101);
    assert!(Panel { id: linha }.visible(ui));
    assert!(
        na_pasta(ui, &a).contains(&"→ Mensagem 101".to_owned()),
        "a minha à direita: {:?}",
        na_pasta(ui, &a)
    );
    let oculta = VirtualList::visible(ui, a.lstPasta.id)
        .into_iter()
        .filter_map(|i| VirtualList::part(ui, a.lstPasta.id, i, a.mdTextoOutraPasta.id))
        .any(|md| Markdown { id: md }.text(ui).contains("Mensagem oculta"));
    assert!(oculta, "a oculta como \"Mensagem oculta\": {:?}", na_pasta(ui, &a));
    // Todas lidas: rolar mais não pede de novo.
    deixar_andar(ui);
    assert_eq!(servidor.leituras_da_pasta(TRABALHO).len(), 2);
    // Nada foi marcado como recebido ou visto, e as mensagens da pasta não foram ao banco.
    assert!(
        servidor
            .http
            .recebidas_em("POST", "/api/mensagem/visualizar")
            .is_empty()
    );
    assert!(nucleo.banco().and_then(|b| b.mensagem(1010).ok().flatten()).is_none());

    // As letras não vão para o campo do chat, que está por baixo.
    tecla(ui, Key::Char('a'));
    assert_ne!(ui.focused(janela), Some(c.memMensagem.id));
    assert!(aberta(ui).is_some());

    // O Esc volta ao chat, com o foco no campo, e a linha do painel deixa de ficar marcada.
    tecla(ui, Key::Escape);
    assert!(esperar(ui, |ui| aberta(ui).is_none()), "o Esc fecha a pasta");
    assert!(!ui.contains(a.form.id));
    assert_eq!(ui.focused(janela), Some(c.memMensagem.id));
    assert!(painel(ui).is_some(), "o painel fica");
    assert!(esperar(ui, |ui| Panel {
        id: linha_do_painel(ui, &p, "Trabalho")
    }
    .style(ui)
        == PanelStyle::LinhaPasta));

    // O "Voltar ao chat" também; a pasta da outra pessoa abre e mostra que é compartilhada.
    let a = abrir_pela_linha(ui, &p, "Receitas");
    assert!(esperar(ui, |ui| a.lblContagemPastaAberta.text(ui)
        == "· 1 mensagem · compartilhada"));
    assert_eq!(ui.color_name(a.icnPastaAberta.id, "color"), Some("primaria"));
    assert!(ui.click(a.btnVoltarAoChat.id));
    assert!(esperar(ui, |ui| aberta(ui).is_none()), "o Voltar ao chat fecha");

    // Outra pasta no lugar da aberta, e a outra conversa fecha a pasta.
    abrir_pela_linha(ui, &p, "Trabalho");
    let agenda = abrir_pela_linha(ui, &p, "agenda");
    assert!(esperar(ui, |ui| agenda.lblNomePastaAberta.text(ui) == "agenda"));
    abrir_o_chat(ui, &nucleo, COM_A_CARLA);
    assert!(esperar(ui, |ui| aberta(ui).is_none()), "a outra conversa fecha a pasta");
    assert!(!ui.contains(agenda.form.id));
}

#[test]
fn tirar_da_pasta_um_pelo_menu_e_as_selecionadas_pela_pilula_ver_na_conversa_e_a_pasta_excluida() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    assert!(esperar(ui, |ui| NO_CHAT.iter().all(|&m| no_chat(ui, &c, m).is_some())));
    let p = abrir_o_painel(ui, &c);
    let a = abrir_pela_linha(ui, &p, "Trabalho");
    assert!(esperar(ui, |ui| na_pasta(ui, &a)
        .last()
        .is_some_and(|m| m == "Mensagem 1052")));

    // O Ctrl + clique seleciona (o fundo da seleção) e de novo tira; a pílula conta.
    clicar_com(ui, linha_na_pasta(ui, &a, 1052), PointerButton::Primary, ctrl());
    assert!(esperar(ui, |ui| a.lytSelecaoPasta.visible(ui)), "a pílula aparece");
    assert_eq!(a.lblSelecionadas.text(ui), "1 selecionada");
    assert_eq!(estilo_na_pasta(ui, &a, 1052), PanelStyle::MensagemDaPastaSelecionada);
    clicar_com(ui, linha_na_pasta(ui, &a, 1051), PointerButton::Primary, ctrl());
    assert!(esperar(ui, |ui| a.lblSelecionadas.text(ui) == "2 selecionadas"));
    assert_eq!(a.btnTirarSelecionadas.text(ui), "Tirar da pasta");
    assert_eq!(a.btnLimparSelecao.hint(ui), "Limpar seleção (Esc)");
    // O clique sem o Ctrl no vazio da linha não selecionada não seleciona: limpa a seleção (ENV-29,
    // o `aoSoltar` do web; registro `2026-11-27-30`).
    clicar_com(
        ui,
        linha_na_pasta(ui, &a, 1050),
        PointerButton::Primary,
        Modifiers::default(),
    );
    assert!(
        esperar(ui, |ui| !a.lytSelecaoPasta.visible(ui)),
        "o clique no vazio limpa a seleção"
    );
    assert_eq!(estilo_na_pasta(ui, &a, 1050), PanelStyle::MensagemDaPasta);
    clicar_com(ui, linha_na_pasta(ui, &a, 1052), PointerButton::Primary, ctrl());
    clicar_com(ui, linha_na_pasta(ui, &a, 1051), PointerButton::Primary, ctrl());
    assert!(esperar(ui, |ui| a.lblSelecionadas.text(ui) == "2 selecionadas"));
    // O Esc limpa a seleção, e a pasta fica.
    tecla(ui, Key::Escape);
    assert!(
        esperar(ui, |ui| !a.lytSelecaoPasta.visible(ui)),
        "o Esc limpa a seleção"
    );
    assert!(aberta(ui).is_some());
    assert_eq!(estilo_na_pasta(ui, &a, 1052), PanelStyle::MensagemDaPasta);

    // De novo duas; a pílula tira as duas de uma vez, com o corpo JSON (S33).
    clicar_com(ui, linha_na_pasta(ui, &a, 1052), PointerButton::Primary, ctrl());
    clicar_com(ui, linha_na_pasta(ui, &a, 1050), PointerButton::Primary, ctrl());
    assert!(esperar(ui, |ui| a.lblSelecionadas.text(ui) == "2 selecionadas"));
    assert!(ui.click(a.btnTirarSelecionadas.id));
    assert!(
        esperar(ui, |ui| !na_pasta(ui, &a)
            .iter()
            .any(|m| m == "Mensagem 1052" || m == "Mensagem 1050")),
        "as duas saem: {:?}",
        na_pasta(ui, &a)
    );
    assert_eq!(
        servidor.tiradas(),
        [format!(r#"{{"pasta_id":{TRABALHO},"mensagens":[1052,1050]}}"#)]
    );
    assert!(esperar(ui, |ui| !a.lytSelecaoPasta.visible(ui)), "a seleção sai junto");
    assert!(esperar(ui, |ui| a.lblContagemPastaAberta.text(ui) == "· 53 mensagens"));

    // O menu da mensagem: "Ver na conversa", "Selecionar" e "Tirar da pasta"; o terceiro tira só ela.
    escolher_no_menu(ui, &a, 1049, 3);
    assert!(
        esperar(ui, |_| servidor.tiradas().len() == 2),
        "o Tirar do menu: {:?}",
        servidor.tiradas()
    );
    assert_eq!(
        servidor.tiradas()[1],
        format!(r#"{{"pasta_id":{TRABALHO},"mensagens":[1049]}}"#)
    );
    assert!(esperar(ui, |ui| !na_pasta(ui, &a)
        .iter()
        .any(|m| m == "→ Mensagem 1049")));
    // O "Selecionar" do menu seleciona; selecionada, o menu não o mostra.
    escolher_no_menu(ui, &a, 1048, 2);
    assert!(esperar(ui, |ui| a.lblSelecionadas.text(ui) == "1 selecionada"));
    clicar_com(
        ui,
        linha_na_pasta(ui, &a, 1048),
        PointerButton::Secondary,
        Modifiers::default(),
    );
    ui.process_posted();
    assert!(!a.mniSelecionar.visible(ui), "a selecionada não tem o Selecionar");
    tecla(ui, Key::Escape);
    assert!(ui.click(a.btnLimparSelecao.id));
    assert!(esperar(ui, |ui| !a.lytSelecaoPasta.visible(ui)));

    // A recusa do servidor: o aviso com o título da ação e o texto dele, e a lista fica.
    servidor.pastas.lock().expect("as pastas").recusar_tirar = true;
    escolher_no_menu(ui, &a, 1047, 3);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let d = FrmConfirmacao::components_of(ui, dialogos::aberto(ui).expect("o aviso")).expect("o aviso");
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível tirar da pasta");
    assert_eq!(d.lblMensagem.text(ui), "Pasta não encontrada!");
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    assert!(na_pasta(ui, &a).contains(&"→ Mensagem 1047".to_owned()));
    servidor.pastas.lock().expect("as pastas").recusar_tirar = false;

    // "Ver na conversa": a pasta fecha e a mensagem do chat fica à vista.
    rolar_ate_a_mais_antiga(ui, &a);
    escolher_no_menu(ui, &a, 100, 1);
    assert!(
        esperar(ui, |ui| aberta(ui).is_none()),
        "o Ver na conversa fecha a pasta"
    );
    assert!(
        esperar(ui, |ui| no_chat(ui, &c, 100).is_some()),
        "a 100 à vista no chat"
    );

    // A pasta excluída (no painel ou em outro lugar) fecha a pasta aberta.
    let a = abrir_pela_linha(ui, &p, "agenda");
    let repositorio = nucleo.pastas().expect("as pastas");
    let agenda = repositorio
        .da_conversa(DIRETA)
        .and_then(|l| l.into_iter().find(|p| p.id == AGENDA))
        .expect("a agenda");
    rt.block_on(repositorio.excluir(&agenda)).expect("exclui");
    assert!(esperar(ui, |ui| aberta(ui).is_none()), "a pasta excluída fecha");
    assert!(!ui.contains(a.form.id));
}

/// TODO 7.8: o "Ver na conversa" de uma mensagem que o chat não carregou (a 1049, de dias antes
/// das três do chat) é o "Ir para a mensagem": o contexto dela alcança as do chat e fica no banco,
/// e ela vai ao meio da lista, destacada.
#[test]
fn ver_na_conversa_com_a_que_o_chat_nao_carregou_salta_ate_ela() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    assert!(esperar(ui, |ui| NO_CHAT.iter().all(|&m| no_chat(ui, &c, m).is_some())));
    assert_eq!(no_chat(ui, &c, 1049), None, "a 1049 não está no chat");
    let p = abrir_o_painel(ui, &c);
    let a = abrir_pela_linha(ui, &p, "Trabalho");
    assert!(esperar(ui, |ui| na_pasta(ui, &a)
        .last()
        .is_some_and(|m| m == "Mensagem 1052")));
    escolher_no_menu(ui, &a, 1049, 1);
    assert!(
        esperar(ui, |ui| aberta(ui).is_none()),
        "o Ver na conversa fecha a pasta"
    );
    let destacada = |ui: &Ui| {
        no_chat(ui, &c, 1049).is_some_and(|i| {
            VirtualList::part(ui, c.lstMensagens.id, i, c.pnlMensagem.id).is_some_and(|linha| {
                Panel { id: linha }.style(ui) == conversa::generated::PanelStyle::MensagemDestacada
            })
        })
    };
    assert!(esperar(ui, destacada), "a 1049 à vista no chat, destacada");
    let pedidos: Vec<String> = servidor
        .http
        .recebidas_em("GET", "/api/mensagens")
        .iter()
        .filter_map(|r| r.parametro("mensagemreferencia"))
        .collect();
    assert!(pedidos.contains(&"1049".to_owned()), "o contexto dela: {pedidos:?}");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos das marcas nas bolhas e da pasta aberta (com e sem seleção), desenhadas pelo
/// renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual, 👤).
/// Não roda com os outros testes: `cargo test -p conversa --test pasta_aberta fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_pasta_aberta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let c = abrir_o_chat(&mut h.ui, &nucleo, DIRETA);
    assert!(esperar(&mut h.ui, |ui| bolinhas(ui, &c, 100).len() == 2));
    let p = abrir_o_painel(&mut h.ui, &c);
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
    foto(&mut h, "pastas-marcas.png");
    let a = abrir_pela_linha(&mut h.ui, &p, "Trabalho");
    assert!(esperar(&mut h.ui, |ui| na_pasta(ui, &a)
        .last()
        .is_some_and(|m| m == "Mensagem 1052")));
    foto(&mut h, "pasta-aberta.png");
    let linha = linha_na_pasta(&h.ui, &a, 1052);
    clicar_com(&mut h.ui, linha, PointerButton::Primary, ctrl());
    let linha = linha_na_pasta(&h.ui, &a, 1050);
    clicar_com(&mut h.ui, linha, PointerButton::Primary, ctrl());
    assert!(esperar(&mut h.ui, |ui| a.lytSelecaoPasta.visible(ui)));
    foto(&mut h, "pasta-aberta-selecao.png");
}

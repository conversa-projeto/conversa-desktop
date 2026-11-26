//! Teste da 3.23 (`TODO.md`, FC-225, CON-18; W `PainelPastas.vue` e `stores/pastas.ts`, K
//! `PastasViewModel`): as sugestões de pasta da IA no pé do painel "Pastas", sem janela de verdade,
//! com o banco em memória, o socket falso e um servidor falso que responde como o
//! `src/sugestoesPastas.ts` e o `src/pastas.ts` (nada sai da máquina; nenhuma IA de verdade).
//!
//! - a seção só aparece com a IA do servidor ligada (o `GET /recursos` da 4.12, relido na
//!   reconexão) e com alguma pasta;
//! - "Sugerir pastas" vira "Analisando..." e espera; a análise é consultada até ficar pronta, e as
//!   pendentes (as de pasta que existe) aparecem com quem escreveu, a prévia (inteira na dica) e a
//!   pasta na cor dela; o pedido leva as ignoradas;
//! - o ✓ põe a mensagem na pasta e tira a sugestão; o ✕ tira e guarda (nada vai ao servidor); o
//!   "Aceitar todas (N)" põe todas, uma chamada por pasta; sem pendentes, o texto do web;
//! - a recusa do servidor aparece em vermelho; a que falha ao pôr na pasta vira o aviso "Não foi
//!   possível pôr na pasta", e a sugestão fica; fechar o painel larga a análise.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{Button, FrmChatComponents, FrmConfirmacao, FrmPastasComponents, Icon, Label};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::pastas::ligacao as pastas;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigDosRecursos, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-das-sugestoes";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A direta com a Carla, sem pastas.
const COM_A_CARLA: i64 = 45;
const SEM_PASTA: &str = "Crie uma pasta antes de pedir sugestões.";
const FORA_DA_CONVERSA: &str = "Só entram mensagens da conversa da pasta.";
const LONGA: &str = "Bolo de cenoura com cobertura de chocolate: três cenouras médias, quatro ovos, \
                     meia xícara de óleo, duas xícaras de açúcar e duas de farinha";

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

fn erro(status: u16, texto: &str) -> RespostaFalsa {
    RespostaFalsa::json(status, &json!({ "error": texto }).to_string())
}

fn analise(status: &str, analisadas: i32, sugestoes: Value) -> Value {
    json!({
        "id": "9b2e-77", "conversa_id": DIRETA, "status": status, "analisadas": analisadas,
        "sugestoes": sugestoes, "erro": "",
    })
}

fn processando() -> Value {
    analise("processando", 0, json!([]))
}

/// A análise pronta: duas para a "Trabalho" (1), duas para a "Receitas" (2) e uma para a pasta 9,
/// que não existe.
fn pronta() -> Value {
    analise(
        "concluido",
        14,
        json!([
            {"mensagem_id": 101, "pasta_id": 1, "autor": "Bruno Lima", "texto": "o contrato novo"},
            {"mensagem_id": 102, "pasta_id": 9, "autor": "Bruno Lima", "texto": "da pasta que sumiu"},
            {"mensagem_id": 103, "pasta_id": 2, "autor": "Ana Souza", "texto": LONGA},
            {"mensagem_id": 104, "pasta_id": 1, "autor": "Bruno Lima", "texto": "a reunião de amanhã"},
            {"mensagem_id": 105, "pasta_id": 2, "autor": "Ana Souza", "texto": "pão de queijo"},
        ]),
    )
}

/// O que o servidor falso responde e guarda.
struct Estado {
    ia: bool,
    pedir: (u16, Value),
    /// Cada `GET /pastas/sugestao`, na ordem; o último se repete.
    consultas: Vec<(u16, Value)>,
    /// A pasta que recusa o `PUT /pasta/mensagens`.
    recusar_a_pasta: Option<i64>,
    /// O `PUT /pasta/mensagens` demora.
    atraso_ao_por: Option<Duration>,
}

impl Estado {
    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        let corpo: Value = r
            .corpo_texto()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or(Value::Null);
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/recursos") => RespostaFalsa::json(
                200,
                &json!({"transcricao": false, "ia": self.ia, "conhecimento": false}).to_string(),
            ),
            ("GET", "/api/pastas") => {
                let lista = if r.parametro("conversa")?.parse::<i64>().ok()? == DIRETA {
                    json!([
                        {"id": 1, "conversa_id": DIRETA, "dono_id": EU, "nome": "Trabalho", "cor": "#ef4444",
                         "compartilhada": false, "mensagens": 3},
                        {"id": 2, "conversa_id": DIRETA, "dono_id": BRUNO, "nome": "Receitas", "cor": "",
                         "compartilhada": true, "mensagens": 2},
                    ])
                } else {
                    json!([])
                };
                RespostaFalsa::json(200, &lista.to_string())
            }
            ("POST", "/api/pastas/sugerir") => {
                let (status, corpo) = self.pedir.clone();
                RespostaFalsa::json(status, &corpo.to_string())
            }
            ("GET", "/api/pastas/sugestao") => {
                let (status, corpo) = if self.consultas.len() > 1 {
                    self.consultas.remove(0)
                } else {
                    self.consultas.first().cloned()?
                };
                RespostaFalsa::json(status, &corpo.to_string())
            }
            ("PUT", "/api/pasta/mensagens") => {
                let pasta_id = corpo["pasta_id"].as_i64()?;
                if self.recusar_a_pasta == Some(pasta_id) {
                    return Some(erro(400, FORA_DA_CONVERSA));
                }
                let incluidas = corpo["mensagens"].as_array().map_or(0, Vec::len);
                let resposta =
                    RespostaFalsa::json(200, &json!({"pasta_id": pasta_id, "incluidas": incluidas}).to_string());
                match self.atraso_ao_por {
                    Some(atraso) => resposta.com_atraso(atraso),
                    None => resposta,
                }
            }
            _ => return None,
        })
    }
}

struct Servidor {
    http: ServidorHttpFalso,
    estado: Arc<Mutex<Estado>>,
}

impl Servidor {
    async fn subir(ia: bool) -> Self {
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
        let estado = Arc::new(Mutex::new(Estado {
            ia,
            pedir: (200, processando()),
            consultas: vec![(200, pronta())],
            recusar_a_pasta: None,
            atraso_ao_por: None,
        }));
        http.despachar({
            let estado = Arc::clone(&estado);
            move |r| {
                if let Some(resposta) = estado.lock().expect("o servidor").responder(r) {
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
        Self { http, estado }
    }

    fn mudar(&self, mudar: impl FnOnce(&mut Estado)) {
        mudar(&mut self.estado.lock().expect("o servidor"));
    }

    /// Os corpos do `POST /pastas/sugerir`, na ordem.
    fn pedidos(&self) -> Vec<Value> {
        self.http
            .recebidas_em("POST", "/api/pastas/sugerir")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo"))
            .collect()
    }

    fn consultas(&self) -> usize {
        self.http.recebidas_em("GET", "/api/pastas/sugestao").len()
    }

    /// Os corpos do `PUT /pasta/mensagens`, na ordem.
    fn postas(&self) -> Vec<Value> {
        self.http
            .recebidas_em("PUT", "/api/pasta/mensagens")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo"))
            .collect()
    }
}

/// O núcleo com o banco em memória, os falsos, a leitura dos recursos ligada e a sessão da Ana.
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
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_millis(50),
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            recursos: ConfigDosRecursos {
                ler: true,
                repetir_apos: Duration::from_millis(100),
            },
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
        || nucleo.recursos().recursos().atual().is_none()
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas e os recursos");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// A próxima conexão do socket, depois do login dela.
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
fn deixar_andar(ui: &mut Ui, quanto: Duration) {
    let inicio = Instant::now();
    while inicio.elapsed() < quanto {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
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

fn painel(ui: &Ui) -> Option<FrmPastasComponents> {
    pastas::aberto(ui).map(|(p, _)| p)
}

/// O botão do cabeçalho do chat abre o painel, com as pastas carregadas.
fn abrir_o_painel(ui: &mut Ui, c: &FrmChatComponents) -> FrmPastasComponents {
    assert!(esperar(ui, |ui| c.btnPastas.visible(ui)), "o botão das pastas");
    assert!(ui.click(c.btnPastas.id));
    assert!(esperar(ui, |ui| painel(ui).is_some()), "o painel abre");
    let p = painel(ui).expect("o painel");
    assert!(
        esperar(ui, |ui| p.lstPastas.visible(ui) || p.lblVazio.visible(ui)),
        "as pastas carregam"
    );
    p
}

/// As sugestões à vista, na ordem: "autor | prévia | pasta".
fn sugestoes(ui: &Ui, p: &FrmPastasComponents) -> Vec<String> {
    if !p.pnlSugestoes.visible(ui) || !p.lstSugestoes.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, p.lstSugestoes.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, p.lstSugestoes.id, i)?;
            let texto = |nome: &str| ui.find_in(row, nome).map(|id| Label { id }.text(ui));
            Some(format!(
                "{} | {} | {}",
                texto("lblAutorSugestao")?,
                texto("lblTextoSugestao")?,
                texto("lblPastaSugestao")?
            ))
        })
        .collect()
}

/// Um componente da linha da sugestão que fala de `trecho`.
fn na_sugestao(ui: &Ui, p: &FrmPastasComponents, trecho: &str, parte: &str) -> ComponentId {
    VirtualList::visible(ui, p.lstSugestoes.id)
        .into_iter()
        .filter_map(|i| VirtualList::item(ui, p.lstSugestoes.id, i))
        .find(|&row| {
            ui.find_in(row, "lblTextoSugestao")
                .is_some_and(|id| Label { id }.text(ui).contains(trecho))
        })
        .and_then(|row| ui.find_in(row, parte))
        .unwrap_or_else(|| panic!("{parte} na sugestão \"{trecho}\": {:?}", sugestoes(ui, p)))
}

fn status(ui: &Ui, p: &FrmPastasComponents) -> Option<String> {
    p.lblStatusSugestoes.visible(ui).then(|| p.lblStatusSugestoes.text(ui))
}

const PENDENTES: [&str; 4] = [
    "Bruno Lima | o contrato novo | Trabalho",
    "Ana Souza | Bolo de cenoura com cobertura de chocolate: três cenouras médias, quatro ovos, meia xícara de óleo… | Receitas",
    "Bruno Lima | a reunião de amanhã | Trabalho",
    "Ana Souza | pão de queijo | Receitas",
];

#[test]
fn a_secao_so_aparece_com_a_ia_ligada_no_servidor_e_com_alguma_pasta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(false));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let conexao_1 = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;

    // A IA desligada no servidor: o painel sem a seção.
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    let p = abrir_o_painel(ui, &c);
    assert!(esperar(ui, |ui| p.lstPastas.visible(ui)));
    deixar_andar(ui, NADA_ACONTECE);
    assert!(!p.pnlSugestoes.visible(ui), "sem a IA, sem sugestões");

    // O administrador liga a IA: a reconexão lê de novo, e a seção aparece, sem nada pedido.
    servidor.mudar(|s| s.ia = true);
    conexao_1.cair();
    let _conexao_2 = conexao(&rt, &socket);
    assert!(esperar(ui, |ui| p.pnlSugestoes.visible(ui)), "com a IA, a seção");
    assert_eq!(p.lblTituloSugestoes.text(ui), "Sugestões da IA");
    assert_eq!(p.btnSugerirPastas.text(ui), "Sugerir pastas");
    assert_eq!(
        p.btnSugerirPastas.hint(ui),
        "A IA olha as mensagens recentes que ainda não estão em pasta e sugere a pasta de cada uma pelo assunto"
    );
    assert!(p.btnSugerirPastas.enabled(ui));
    assert_eq!(status(ui, &p), None);
    assert!(!p.lstSugestoes.visible(ui));
    assert!(!p.btnAceitarTodas.visible(ui));
    assert!(servidor.pedidos().is_empty(), "nada é pedido sem o clique");

    // Na direta sem pastas, a seção some (o servidor recusaria).
    abrir_o_chat(ui, &nucleo, COM_A_CARLA);
    assert!(esperar(ui, |ui| pastas::aberto(ui).is_some_and(|(_, id)| id == COM_A_CARLA)));
    let p = painel(ui).expect("o painel da Carla");
    assert!(esperar(ui, |ui| p.lblVazio.visible(ui)), "sem pastas com a Carla");
    assert!(!p.pnlSugestoes.visible(ui), "sem pasta, sem sugestões");
}

#[test]
fn sugerir_analisa_ate_ficar_pronta_e_o_aceitar_o_ignorar_e_o_aceitar_todas_seguem_o_web() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(true));
    servidor.mudar(|s| s.consultas = vec![(200, processando()), (200, pronta())]);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let repositorio = nucleo.pastas().expect("as pastas");
    rt.block_on(repositorio.ignorar_sugestoes(EU, DIRETA, &[900]));
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    let p = abrir_o_painel(ui, &c);
    assert!(esperar(ui, |ui| p.pnlSugestoes.visible(ui)));

    // O clique: "Analisando...", o botão espera, e o pedido leva as ignoradas.
    assert!(ui.click(p.btnSugerirPastas.id));
    assert!(esperar(ui, |ui| p.btnSugerirPastas.text(ui) == "Analisando..."));
    assert!(!p.btnSugerirPastas.enabled(ui));
    assert_eq!(
        status(ui, &p).as_deref(),
        Some("Analisando as mensagens que ainda não estão em pasta...")
    );
    assert_eq!(
        ui.color_name(p.lblStatusSugestoes.id, "text_color"),
        Some("texto_secundario")
    );
    assert!(esperar(ui, |_| servidor.pedidos().len() == 1));
    assert_eq!(servidor.pedidos()[0], json!({"conversa_id": DIRETA, "ignorar": [900]}));

    // Pronta (depois de duas consultas): as pendentes, sem a da pasta que não existe.
    assert!(
        esperar(ui, |ui| sugestoes(ui, &p) == PENDENTES),
        "as sugestões: {:?}",
        sugestoes(ui, &p)
    );
    assert_eq!(servidor.consultas(), 2);
    assert_eq!(p.btnSugerirPastas.text(ui), "Sugerir pastas");
    assert!(p.btnSugerirPastas.enabled(ui));
    assert_eq!(status(ui, &p), None, "com a lista, nenhum texto");
    assert!(p.btnAceitarTodas.visible(ui));
    assert_eq!(p.btnAceitarTodas.text(ui), "Aceitar todas (4)");
    assert!(p.lstSugestoes.height(ui) > 84.0, "a lista cresce com as sugestões");
    // A prévia cortada tem o texto inteiro na dica; o ícone na cor da pasta (sem cor, a do tema).
    assert_eq!(
        Label {
            id: na_sugestao(ui, &p, "Bolo de cenoura", "lblTextoSugestao")
        }
        .hint(ui),
        LONGA
    );
    let cor = |ui: &Ui, trecho: &str| {
        let icone = Icon {
            id: na_sugestao(ui, &p, trecho, "icnPastaSugestao"),
        };
        ui.color_name(icone.id, "color")
            .map_or_else(|| icone.color(ui).to_hex(), str::to_owned)
            .to_lowercase()
    };
    assert_eq!(cor(ui, "o contrato novo"), "#ef4444");
    assert_eq!(cor(ui, "pão de queijo"), "primaria");
    let aceitar = Button {
        id: na_sugestao(ui, &p, "o contrato novo", "btnAceitarSugestao"),
    };
    assert_eq!(aceitar.hint(ui), "Pôr em Trabalho");
    assert_eq!(
        Button {
            id: na_sugestao(ui, &p, "o contrato novo", "btnIgnorarSugestao")
        }
        .hint(ui),
        "Ignorar"
    );

    // ✓: a mensagem vai para a pasta, e a sugestão sai. Enquanto isso, os ✓ e o "Aceitar todas"
    // esperam (o ✕ não).
    servidor.mudar(|s| s.atraso_ao_por = Some(Duration::from_millis(400)));
    assert!(ui.click(aceitar.id));
    assert!(
        esperar(ui, |ui| !p.btnAceitarTodas.enabled(ui)),
        "o Aceitar todas espera"
    );
    let outro = |ui: &Ui, parte: &str| Button {
        id: na_sugestao(ui, &p, "pão de queijo", parte),
    };
    assert!(!outro(ui, "btnAceitarSugestao").enabled(ui), "o outro ✓ espera");
    assert!(outro(ui, "btnIgnorarSugestao").enabled(ui), "o ✕ não espera");
    assert!(
        esperar(ui, |ui| sugestoes(ui, &p) == PENDENTES[1..]),
        "depois do ✓: {:?}",
        sugestoes(ui, &p)
    );
    assert_eq!(servidor.postas(), [json!({"pasta_id": 1, "mensagens": [101]})]);
    assert!(esperar(ui, |ui| p.btnAceitarTodas.enabled(ui)), "o botão volta");
    assert!(outro(ui, "btnAceitarSugestao").enabled(ui));
    assert_eq!(p.btnAceitarTodas.text(ui), "Aceitar todas (3)");
    servidor.mudar(|s| s.atraso_ao_por = None);

    // ✕: sai da lista e fica guardada; nada vai ao servidor.
    let ignorar = na_sugestao(ui, &p, "Bolo de cenoura", "btnIgnorarSugestao");
    assert!(ui.click(ignorar));
    assert!(
        esperar(ui, |ui| sugestoes(ui, &p) == [PENDENTES[2], PENDENTES[3]]),
        "depois do ✕: {:?}",
        sugestoes(ui, &p)
    );
    assert!(esperar(ui, |_| rt
        .block_on(repositorio.sugestoes_ignoradas(EU, DIRETA))
        == [900, 103]));
    assert_eq!(servidor.postas().len(), 1);

    // "Aceitar todas": uma chamada por pasta, na ordem; sem pendentes, o texto do web.
    assert!(ui.click(p.btnAceitarTodas.id));
    assert!(esperar(ui, |ui| !p.lstSugestoes.visible(ui)), "todas aceitas");
    assert_eq!(
        servidor.postas()[1..],
        [
            json!({"pasta_id": 1, "mensagens": [104]}),
            json!({"pasta_id": 2, "mensagens": [105]}),
        ]
    );
    assert!(!p.btnAceitarTodas.visible(ui));
    assert_eq!(status(ui, &p).as_deref(), Some("Nenhuma sugestão pendente."));

    // De novo: o pedido leva as ignoradas de agora; nada a analisar, o outro texto do web.
    servidor.mudar(|s| s.pedir = (200, analise("concluido", 0, json!([]))));
    assert!(ui.click(p.btnSugerirPastas.id));
    assert!(esperar(ui, |_| servidor.pedidos().len() == 2));
    assert_eq!(
        servidor.pedidos()[1],
        json!({"conversa_id": DIRETA, "ignorar": [900, 103]})
    );
    assert!(esperar(ui, |ui| status(ui, &p).as_deref()
        == Some("As mensagens recentes já estão em pastas.")));
    assert_eq!(servidor.consultas(), 2, "pronta no pedido: nenhuma consulta");
}

#[test]
fn a_recusa_aparece_em_vermelho_o_que_nao_entra_vira_o_aviso_e_fechar_o_painel_larga_a_analise() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(true));
    servidor.mudar(|s| s.pedir = (400, json!({ "error": SEM_PASTA })));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    let p = abrir_o_painel(ui, &c);
    assert!(esperar(ui, |ui| p.pnlSugestoes.visible(ui)));

    // A recusa: o texto do servidor, em vermelho, e o botão volta.
    assert!(ui.click(p.btnSugerirPastas.id));
    assert!(esperar(ui, |ui| status(ui, &p).as_deref() == Some(SEM_PASTA)));
    assert_eq!(ui.color_name(p.lblStatusSugestoes.id, "text_color"), Some("erro"));
    assert!(p.btnSugerirPastas.enabled(ui));
    assert_eq!(p.btnSugerirPastas.text(ui), "Sugerir pastas");
    assert_eq!(servidor.consultas(), 0);

    // Pronta no pedido; a "Receitas" recusa: a "Trabalho" entra, o aviso abre, e as da "Receitas"
    // ficam.
    servidor.mudar(|s| {
        s.pedir = (200, pronta());
        s.recusar_a_pasta = Some(2);
    });
    assert!(ui.click(p.btnSugerirPastas.id));
    assert!(esperar(ui, |ui| sugestoes(ui, &p) == PENDENTES));
    assert_eq!(status(ui, &p), None, "o erro de antes some");
    assert!(ui.click(p.btnAceitarTodas.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let aviso = FrmConfirmacao::components_of(ui, dialogos::aberto(ui).expect("o aviso")).expect("o aviso");
    assert_eq!(aviso.lblTitulo.text(ui), "Não foi possível pôr na pasta");
    assert_eq!(aviso.lblMensagem.text(ui), FORA_DA_CONVERSA);
    assert!(
        esperar(ui, |ui| sugestoes(ui, &p) == [PENDENTES[1], PENDENTES[3]]),
        "as da Receitas ficam: {:?}",
        sugestoes(ui, &p)
    );
    assert_eq!(
        servidor.postas(),
        [
            json!({"pasta_id": 1, "mensagens": [101, 104]}),
            json!({"pasta_id": 2, "mensagens": [103, 105]}),
        ]
    );
    assert!(esperar(ui, |ui| p.btnAceitarTodas.enabled(ui)), "o botão volta");
    assert!(ui.click(aviso.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));

    // Outra análise; agora a "Trabalho" recusa: o aviso, todas ficam, e a "Receitas" nem é
    // pedida (o web para na primeira falha).
    servidor.mudar(|s| s.recusar_a_pasta = Some(1));
    assert!(ui.click(p.btnSugerirPastas.id));
    assert!(esperar(ui, |ui| sugestoes(ui, &p) == PENDENTES));
    assert!(ui.click(p.btnAceitarTodas.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    assert_eq!(servidor.postas().len(), 3);
    assert_eq!(servidor.postas()[2], json!({"pasta_id": 1, "mensagens": [101, 104]}));
    assert!(esperar(ui, |ui| p.btnAceitarTodas.enabled(ui)));
    deixar_andar(ui, NADA_ACONTECE);
    assert_eq!(servidor.postas().len(), 3, "a Receitas nem é pedida");
    assert_eq!(sugestoes(ui, &p), PENDENTES, "todas ficam");
    let aviso = FrmConfirmacao::components_of(ui, dialogos::aberto(ui).expect("o aviso")).expect("o aviso");
    assert!(ui.click(aviso.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));

    // A análise que roda: fechar o painel a larga, e as consultas param.
    servidor.mudar(|s| {
        s.pedir = (200, processando());
        s.consultas = vec![(200, processando())];
    });
    assert!(ui.click(p.btnSugerirPastas.id));
    assert!(esperar(ui, |_| servidor.consultas() == 1), "a primeira consulta");
    pastas::fechar(ui);
    let depois = servidor.consultas();
    deixar_andar(ui, Duration::from_millis(2600));
    assert_eq!(servidor.consultas(), depois, "o painel fechado não consulta");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos das sugestões no painel (analisando, e com a lista pronta), desenhadas pelo
/// renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual, 👤).
/// Não roda com os outros testes: `cargo test -p conversa --test sugestoes_de_pastas fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_sugestoes() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(true));
    servidor.mudar(|s| s.consultas = vec![(200, processando())]);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let c = abrir_o_chat(&mut h.ui, &nucleo, DIRETA);
    let p = abrir_o_painel(&mut h.ui, &c);
    assert!(esperar(&mut h.ui, |ui| p.pnlSugestoes.visible(ui)));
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
    assert!(h.ui.click(p.btnSugerirPastas.id));
    assert!(esperar(&mut h.ui, |ui| p.btnSugerirPastas.text(ui) == "Analisando..."));
    foto(&mut h, "sugestoes-analisando.png");
    pastas::fechar(&mut h.ui);
    servidor.mudar(|s| s.pedir = (200, pronta()));
    let p = abrir_o_painel(&mut h.ui, &c);
    assert!(esperar(&mut h.ui, |ui| p.pnlSugestoes.visible(ui)));
    assert!(h.ui.click(p.btnSugerirPastas.id));
    assert!(esperar(&mut h.ui, |ui| sugestoes(ui, &p) == PENDENTES));
    foto(&mut h, "sugestoes.png");
}

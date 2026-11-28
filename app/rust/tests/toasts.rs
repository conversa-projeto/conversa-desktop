//! Os toasts de mensagem na tela (TODO 5.3 a 5.5 e 5.9; FC-603 a FC-605, FC-610; NOT-01 a NOT-03): o
//! `Notification` do Aylis
//! (um `frmToast` por conversa) com o serviço do app no lugar do do Aylis (o contorno da IR-19), e
//! o `ToastsDoSistema` falso no lugar do Windows: nenhum toast de verdade, nenhum som. Com o banco
//! em memória e o servidor e o socket falsos.
//!
//! - o toast sai em silêncio (o som é o do app, 5.2), com o nome do app, o AUMID, o nome completo
//!   de quem mandou, a hora local e o resumo; um por conversa, e o segundo da conversa troca o
//!   primeiro (o mesmo número);
//! - o clique abre a conversa (e o toast sai); com ela aberta e a janela focada, a mensagem nova
//!   não tem toast. O clique e o "Responder" vão pela ativação por protocolo (CON-12): o link
//!   `conversa://conversa/<id>` do toast chega como o Windows o entrega, repassado por outra
//!   instância (o `abrir_de_novo`); o `Activated` com o link não abre nada (uma vez só, pelo link);
//! - os botões (5.4): "Marcar como lida" vê a não lida no servidor sem abrir a conversa;
//!   "Responder" abre a conversa com o campo focado (o texto digitado espera a IR-19);
//! - fecha (5.5): a conversa lida em outro aparelho (a lista recarregada) tira o toast dela, e o
//!   fim da sessão tira todos e solta os forms;
//! - a resposta a uma postagem (5.9, o WS 64): "<nome> respondeu a uma postagem", com o grupo e a
//!   hora no título e sem foto;
//! - sem o serviço do sistema, nada sai (nem o texto dentro da janela);
//! - com o ativador COM (IR-19, resolvida no app): o campo da resposta e os botões em segundo
//!   plano; o toque como a fábrica o entrega (ou repassado) marca como lida e responde com o texto
//!   pela fila de envio, sem abrir a janela.
//!
//! E os pontos de encontro com os outros lotes da rodada 4 (a junção):
//! - o "não perturbe" (5.10): com o modo do app até o prazo, ou o "não incomodar", a apresentação e
//!   a tela cheia do Windows (falso), nenhum toast sai, nem o da mensagem nem o da resposta a uma
//!   postagem, e o som (a `SaidaFalsa`: nada toca) também não; o contador segue; no fim do prazo, o
//!   próximo toast sai sozinho, e os que chegaram calados não aparecem depois;
//! - um lote em duas conversas dá um som e um toast em cada; a conversa aberta com a janela focada,
//!   nem um nem outro;
//! - com a janela na bandeja (o `--minimizado` da 5.7 e o X), o clique e o "Responder" trazem a
//!   janela e abrem a conversa; o "Marcar como lida" não traz;
//! - o toast e o link do `conversa://` (5.8) abrem pelo mesmo caminho: a conversa fora da lista da
//!   conta não abre.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui, WindowCommand};
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::inicio::usar_os_argumentos;
use conversa::telas::principal::ligacao::{abrir_de_novo, esconder_na_bandeja, mostrar_secao, secao_atual};
use conversa::telas::principal::{Secao, hora_local};
use conversa::telas::toasts::servico::ToastsEmSilencio;
use conversa::telas::toasts::{ACAO_LIDA, ACAO_RESPONDER};
use conversa_banco::Banco;
use conversa_dados::{Aviso, AvisoDeToast, ConfigDaConexao, ConfigDoNucleo, Nucleo};
use conversa_midia::{SaidaFalsa, Sons};
use conversa_modelo::nao_perturbe::PrazoDoNaoPerturbe;
use conversa_modelo::sistema::{Atencao, EventoDoSistema};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::argumentos::ArgumentosDoApp;
use conversa_sistema::ativador::ToqueNoToast;
use conversa_sistema::toast::{AoTocar, PedidoDeToast, ToastsDoSistema};
use conversa_testes::{
    ConexaoFalsa, RelogioControlado, RespostaFalsa, ServidorHttpFalso, SistemaFalso, SocketFalso, fixtures,
    sincronizacao_vazia,
};
use time::UtcOffset;
use time::macros::datetime;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela e a sincronização já tiveram as voltas delas).
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-dos-toasts";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
const EU: i64 = 7;
const BRUNO: i64 = 8;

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

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A lista da *fixture* com as não lidas de cada conversa (`[(id, não lidas)]`).
fn lista_com(nao_lidas: &[(i64, i64)]) -> String {
    lista_com_arquivadas(nao_lidas, &[])
}

/// A [`lista_com`] com as `arquivadas` arquivadas agora (a 43 da *fixture* já vem arquivada).
fn lista_com_arquivadas(nao_lidas: &[(i64, i64)], arquivadas: &[i64]) -> String {
    let mut lista: serde_json::Value =
        serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture da lista");
    for conversa in lista.as_array_mut().expect("uma lista") {
        let id = conversa["id"].as_i64().expect("o id");
        if let Some(&(_, quantas)) = nao_lidas.iter().find(|(de, _)| *de == id) {
            conversa["mensagens_sem_visualizar"] = quantas.into();
        }
        if arquivadas.contains(&id) {
            conversa["arquivada_em"] = "2026-11-15T14:30:00.000Z".into();
        }
    }
    lista.to_string()
}

/// O que o "Windows" recebeu: cada toast mostrado, os que estão na tela (pela etiqueta), o toque
/// de cada um e os escondidos.
#[derive(Default)]
struct Registro {
    mostrados: Vec<PedidoDeToast>,
    na_tela: BTreeMap<u32, PedidoDeToast>,
    toques: BTreeMap<u32, AoTocar>,
    escondidos: Vec<u32>,
}

/// O `ToastsDoSistema` falso: só guarda os pedidos.
#[derive(Clone, Default)]
struct ToastsFalsos(Arc<Mutex<Registro>>);

impl ToastsFalsos {
    fn tirar_os_mostrados(&self) -> Vec<PedidoDeToast> {
        std::mem::take(&mut travar(&self.0).mostrados)
    }

    fn na_tela(&self) -> Vec<u32> {
        travar(&self.0).na_tela.keys().copied().collect()
    }

    fn escondidos(&self) -> Vec<u32> {
        travar(&self.0).escondidos.clone()
    }

    /// O `Activated` do toast da `etiqueta` (o corpo, o botão do app ou o link de um toque que vai
    /// pelo protocolo).
    fn tocar(&self, etiqueta: u32, argumentos: &str) {
        let registro = travar(&self.0);
        let tocar = registro
            .toques
            .get(&etiqueta)
            .expect("o toast está na tela e ouve o toque");
        tocar(argumentos.to_owned());
    }
}

/// O toque no toast como o Windows faz com a ativação por protocolo (CON-12): o corpo (`botao:
/// None`) ou o botão que abre pelo link mandam o `conversa://conversa/<id>` a um processo novo, que
/// a instância única repassa a este (o `abrir_de_novo`, como no `main`). O `Activated` com o link,
/// se o Windows também o mandar, vai antes e não faz nada (o `o_clique_abre_a_conversa_…`).
fn tocar_pelo_protocolo(ui: &mut Ui, falsos: &ToastsFalsos, etiqueta: u32, botao: Option<&str>) {
    let pedido = travar(&falsos.0)
        .na_tela
        .get(&etiqueta)
        .cloned()
        .expect("o toast está na tela");
    let link = pedido.link.clone().expect("o toast de conversa abre pelo protocolo");
    if let Some(botao) = botao {
        assert!(
            pedido.acoes_pelo_link.iter().any(|a| a == botao),
            "o botão {botao} abre pelo link"
        );
    }
    falsos.tocar(etiqueta, &link);
    abrir_de_novo(ui, vec![link]);
}

impl ToastsDoSistema for ToastsFalsos {
    fn mostrar(&mut self, pedido: &PedidoDeToast, ao_tocar: Option<AoTocar>) -> Result<(), String> {
        let mut registro = travar(&self.0);
        registro.mostrados.push(pedido.clone());
        registro.na_tela.insert(pedido.etiqueta, pedido.clone());
        if let Some(ao_tocar) = ao_tocar {
            registro.toques.insert(pedido.etiqueta, ao_tocar);
        }
        Ok(())
    }

    fn esconder(&mut self, etiqueta: u32) -> Result<(), String> {
        let mut registro = travar(&self.0);
        registro.na_tela.remove(&etiqueta);
        registro.toques.remove(&etiqueta);
        registro.escondidos.push(etiqueta);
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

/// O servidor falso: a lista (da *fixture*, que o teste troca), os contatos, o `/mensagens/novas` do lote e as
/// mensagens de cada conversa; o resto da ressincronização, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    conversas: Arc<Mutex<String>>,
    novas: Arc<Mutex<String>>,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens: Arc<Mutex<Vec<serde_json::Value>>> = Arc::new(Mutex::new(Vec::new()));
        let conversas = Arc::new(Mutex::new(lista_com(&[])));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            let conversas = Arc::clone(&conversas);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &travar(&conversas))),
                ("GET", "/api/mensagens/novas") => Some(RespostaFalsa::json(200, &travar(&novas))),
                ("GET", "/api/mensagens") => {
                    let conversa: i64 = r.parametro("conversa").and_then(|c| c.parse().ok()).unwrap_or_default();
                    let lista: Vec<serde_json::Value> = travar(&mensagens)
                        .iter()
                        .filter(|m| m["conversa_id"] == conversa)
                        .cloned()
                        .collect();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("POST", "/api/mensagem/visualizar") => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                // A resposta digitada no toast (o ativador COM, IR-19), pela fila de envio.
                ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":299,"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-15T14:00:00.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                )),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self {
            http,
            conversas,
            novas,
            mensagens,
        }
    }

    /// A lista que o próximo `GET /conversas` devolve.
    fn trocar_a_lista(&self, nao_lidas: &[(i64, i64)]) {
        *travar(&self.conversas) = lista_com(nao_lidas);
    }

    /// A lista do próximo `GET /conversas` com as `arquivadas` arquivadas agora (aqui ou em outro
    /// aparelho: a lista diz).
    fn arquivar_na_lista(&self, arquivadas: &[i64]) {
        *travar(&self.conversas) = lista_com_arquivadas(&[], arquivadas);
    }

    /// Quantos `GET /mensagens/novas` chegaram até agora (a sincronização e o *polling*).
    fn buscas_das_novas(&self) -> usize {
        self.http.recebidas_em("GET", "/api/mensagens/novas").len()
    }

    /// O Bruno mandou a `id` na `conversa`: ela é a nova do próximo `/mensagens/novas`.
    fn mensagem_nova(&self, conversa: i64, id: i64) {
        self.lote_novo(&[(conversa, id)]);
    }

    /// O Bruno mandou uma mensagem em cada conversa (`[(conversa, id)]`): as novas do mesmo lote do
    /// próximo `/mensagens/novas`.
    fn lote_novo(&self, novas: &[(i64, i64)]) {
        let mut itens = Vec::new();
        for &(conversa, id) in novas {
            travar(&self.mensagens).push(serde_json::json!({
                "id": id,
                "remetente_id": BRUNO,
                "remetente": "Bruno",
                "conversa_id": conversa,
                "inserida": "2026-11-15T14:00:01.000Z",
                "recebida": true,
                "visualizada": false,
                "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
            }));
            itens.push(format!(
                r#"{{"conversa_id":{conversa},"mensagem_id":{id},"ate":"2026-11-15T14:00:01.000Z"}}"#
            ));
        }
        *travar(&self.novas) = format!("[{}]", itens.join(","));
    }
}

/// O núcleo com o banco em memória e a sessão da Ana (7), com o socket conectado, a lista e os
/// contatos.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
) -> (Nucleo, ConexaoFalsa) {
    nucleo_na_conta_com(rt, pasta, servidor, socket, None)
}

/// O [`nucleo_na_conta`] com o `relogio` controlado no núcleo (o prazo do "não perturbe").
fn nucleo_na_conta_com(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
    relogio: Option<&RelogioControlado>,
) -> (Nucleo, ConexaoFalsa) {
    nucleo_na_conta_ajustado(rt, pasta, servidor, socket, |config| {
        config.relogio = relogio.map(|r| Arc::new(r.clone()) as Arc<dyn conversa_modelo::Relogio>);
    })
}

/// O [`nucleo_na_conta`] com a configuração do núcleo mudada por `ajustar` (o relógio, os tempos).
fn nucleo_na_conta_ajustado(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
    ajustar: impl FnOnce(&mut ConfigDoNucleo),
) -> (Nucleo, ConexaoFalsa) {
    let mut config = ConfigDoNucleo {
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
    };
    ajustar(&mut config);
    let nucleo = Nucleo::montar(rt.handle().clone(), config).expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    let conexao = rt.block_on(async {
        let mut conexao = socket.proxima().await;
        let _login_do_socket = conexao.texto().await;
        let mut estado = nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("o socket conectou")
            .expect("o cliente existe");
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
        conexao
    });
    let contatos = nucleo.sincronizacao().expect("sincronização").contatos().clone();
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) || contatos.outros().is_empty() {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista e os contatos");
        std::thread::sleep(Duration::from_millis(5));
    }
    (nucleo, conexao)
}

fn esperar(ui: &mut Ui, descricao: &str, pronto: impl Fn(&Ui) -> bool) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return;
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: {descricao}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`].
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

/// Espera o "Windows" receber `quantos` toasts (o núcleo busca o conteúdo e a foto antes) e os
/// tira.
fn mostrados(ui: &mut Ui, falsos: &ToastsFalsos, quantos: usize) -> Vec<PedidoDeToast> {
    esperar(ui, "os toasts", |_| travar(&falsos.0).mostrados.len() >= quantos);
    sossegar(ui);
    falsos.tirar_os_mostrados()
}

/// As buscas do `GET /mensagens` da conversa até agora.
fn buscas_da(servidor: &Servidor, conversa: i64) -> usize {
    let conversa = conversa.to_string();
    servidor
        .http
        .recebidas_em("GET", "/api/mensagens")
        .iter()
        .filter(|r| r.parametro("conversa").as_deref() == Some(conversa.as_str()))
        .count()
}

/// O [`com_os_toasts_falsos`] com o ativador COM ligado (IR-19): os botões em segundo plano e o campo.
fn com_os_toasts_falsos_e_o_ativador(ui: &mut Ui) -> ToastsFalsos {
    let falsos = ToastsFalsos::default();
    let servico = ToastsEmSilencio::com_o_ativador(Box::new(falsos.clone()), ui.poster());
    ui.services_mut().notifications = Some(Box::new(servico));
    falsos
}

/// O app com o serviço do app no lugar do do Aylis, e o "Windows" falso por baixo.
fn com_os_toasts_falsos(ui: &mut Ui) -> ToastsFalsos {
    let falsos = ToastsFalsos::default();
    let servico = ToastsEmSilencio::novo(Box::new(falsos.clone()), ui.poster());
    ui.services_mut().notifications = Some(Box::new(servico));
    falsos
}

/// O Bruno manda a `id` na `conversa`, e o WS 2 chega; volta quando o núcleo avisa o lote (e a
/// tela teve as voltas dela).
fn chegou_pelo_ws2(
    ui: &mut Ui,
    servidor: &Servidor,
    conexao: &ConexaoFalsa,
    avisos: &mut broadcast::Receiver<Aviso>,
    conversa: i64,
    id: i64,
) {
    servidor.mensagem_nova(conversa, id);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        match avisos.try_recv() {
            Ok(Aviso::Mostrar(conversas)) if conversas.contains(&conversa) => break,
            Ok(_) | Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Lagged(_) | TryRecvError::Closed) => panic!("os avisos pararam"),
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: o aviso da {conversa}");
        std::thread::sleep(Duration::from_millis(5));
    }
    sossegar(ui);
}

/// O título com a hora local da mensagem das *fixtures* (14:00:01 UTC).
fn titulo(nome: &str) -> String {
    let quando = datetime!(2026-11-15 14:00:01 UTC);
    format!("{nome} · {}", hora_local(quando, conversa_registro::fuso_local(quando)))
}

// As mensagens dos testes vêm depois das da *fixture* (a direta vai até a 105, o grupo até a 200,
// já lido): uma mensagem de antes da última lida não tem toast.

#[test]
fn o_toast_sai_em_silencio_um_por_conversa_e_o_segundo_troca_o_primeiro() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "abrir não mostra toast");

    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(
        mostrados(ui, &falsos, 1),
        [PedidoDeToast {
            app_id: "Conversa.Desktop".into(),
            app_name: "Conversa".into(),
            titulo: titulo("Bruno Lima"),
            corpo: "Mensagem 301".into(),
            etiqueta: 1042,
            silencioso: true,
            acoes: vec![
                ("lida".into(), "Marcar como lida".into()),
                ("responder".into(), "Responder".into())
            ],
            // A ativação por protocolo (CON-12): o clique e o "Responder" abrem pelo link.
            link: Some("conversa://conversa/42".into()),
            acoes_pelo_link: vec!["responder".into()],
            ..PedidoDeToast::default()
        }]
    );

    // A outra conversa: outro toast, com outro número.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 302);
    let outro = mostrados(ui, &falsos, 1);
    assert_eq!(outro.len(), 1);
    assert_eq!((outro[0].etiqueta, outro[0].corpo.as_str()), (1044, "Mensagem 302"));
    assert_eq!(falsos.na_tela(), [1042, 1044]);

    // A mensagem nova da direta troca o toast dela (o mesmo número): continuam dois.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 303);
    let novo = mostrados(ui, &falsos, 1);
    assert_eq!(novo.len(), 1);
    assert_eq!((novo[0].etiqueta, novo[0].corpo.as_str()), (1042, "Mensagem 303"));
    assert_eq!(falsos.na_tela(), [1042, 1044]);
    assert!(falsos.escondidos().is_empty(), "trocar não tira o toast");
    // Um form por conversa, só com o `Notification`.
    assert!(ui.find_path("frmToast").is_some());
    assert!(ui.find_path("frmToast2").is_some());
    assert!(ui.find_path("frmToast3").is_none());
}

#[test]
fn o_clique_abre_a_conversa_e_com_ela_aberta_e_focada_nao_ha_toast() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let principal = abrir_principal(ui);
    sossegar(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    assert_eq!(falsos.na_tela(), [1042]);

    // O `Activated` com o link sozinho (se o Windows o mandar junto com o protocolo): nada abre
    // por ele, e o toast fica; quem abre é o link.
    falsos.tocar(1042, "conversa://conversa/42");
    sossegar(ui);
    assert_eq!(nucleo.uso().situacao().atual().conversa_aberta, None);
    assert_eq!(falsos.na_tela(), [1042]);

    // O clique no corpo, pelo protocolo: a conversa abre, e o toast sai da central (o form dele
    // é solto).
    tocar_pelo_protocolo(ui, &falsos, 1042, None);
    esperar(ui, "a conversa do toast aberta", |_| {
        nucleo.uso().situacao().atual().conversa_aberta == Some(DIRETA)
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042]);
    esperar(ui, "o form do toast solto", |ui| ui.find_path("frmToast").is_none());
    // O chat da direta, com a mensagem do toast já carregada (3.13).
    esperar(ui, "a mensagem do toast no chat", |ui| {
        conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(c, id)| id == DIRETA && c.lstMensagens.item_count(ui) == 1)
    });

    // A conversa aberta com a janela focada: a mensagem nova nela não tem toast; a da outra tem.
    ui.fire(principal, "on_activate", &EventArgs::None);
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "abrir a conversa não mostra toast");
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 302);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1, "a outra conversa tem");
    let antes = buscas_da(&servidor, DIRETA);
    servidor.mensagem_nova(DIRETA, 303);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar(ui, "a busca da direta", |_| buscas_da(&servidor, DIRETA) > antes);
    sossegar(ui);
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "a conversa na tela não tem toast");
}

#[test]
fn sem_o_servico_do_sistema_nada_sai() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut toasts = nucleo.toasts().expect("os toasts do núcleo").assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    // O núcleo pediu o toast, e a tela não mostrou (nem o texto dentro da janela).
    let inicio = Instant::now();
    while !matches!(toasts.try_recv(), Ok(AvisoDeToast::Mostrar(_))) {
        assert!(inicio.elapsed() < PRAZO, "o núcleo pediu o toast");
        std::thread::sleep(Duration::from_millis(5));
    }
    sossegar(ui);
    assert!(ui.find_path("frmToast").is_none(), "nenhum form de toast");
}

/// Os `POST /mensagem/visualizar` que chegaram: (conversa, mensagem).
fn vistas_pedidas(servidor: &Servidor) -> Vec<(i64, i64)> {
    servidor
        .http
        .recebidas_em("POST", "/api/mensagem/visualizar")
        .iter()
        .map(|r| {
            let corpo: serde_json::Value =
                serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
            (
                corpo["conversa"].as_i64().unwrap_or(0),
                corpo["mensagem"].as_i64().unwrap_or(0),
            )
        })
        .collect()
}

#[test]
fn os_botoes_marcam_como_lida_sem_abrir_e_respondem_com_o_campo_focado() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let principal = abrir_principal(ui);
    sossegar(ui);

    // "Marcar como lida": a não lida vai ao servidor, o toast sai, e a conversa não abre.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    falsos.tocar(1042, ACAO_LIDA);
    esperar(ui, "a mensagem vista no servidor", |_| {
        vistas_pedidas(&servidor) == [(DIRETA, 301)]
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042]);
    sossegar(ui);
    assert_eq!(
        nucleo.uso().situacao().atual().conversa_aberta,
        None,
        "a conversa não abre"
    );
    assert!(conversa::telas::chat::ligacao::aberto(ui).is_none());

    // "Responder": até a IR-19, sem o texto: a conversa abre com o campo de mensagem focado.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 302);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    tocar_pelo_protocolo(ui, &falsos, 1042, Some(ACAO_RESPONDER));
    esperar(ui, "a conversa aberta com o campo focado", |ui| {
        conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(c, id)| id == DIRETA && ui.focused(principal) == Some(c.memMensagem.id))
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042, 1042]);
}

#[test]
fn a_conversa_lida_e_o_fim_da_sessao_tiram_os_toasts_e_soltam_os_forms() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 302);
    assert_eq!(mostrados(ui, &falsos, 2).len(), 2);
    assert_eq!(falsos.na_tela(), [1042, 1044]);

    // A direta lida em outro aparelho: a lista recarregada vem com o contador zerado (S43).
    servidor.trocar_a_lista(&[(DIRETA, 0)]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o toast da direta fora da central", |_| falsos.na_tela() == [1044]);
    assert_eq!(falsos.escondidos(), [1042]);

    // O fim da sessão: o do grupo sai, e nenhum form de toast fica.
    rt.block_on(nucleo.sair_da_conta());
    esperar(ui, "nenhum toast na central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042, 1044]);
    esperar(ui, "os forms dos toasts soltos", |ui| {
        ui.find_path("frmToast").is_none()
    });
    assert!(ui.find_path("frmToast2").is_none());
    // O contador da barra de tarefas também zera no fim da sessão (desde a 5.6).
    esperar(ui, "o contador da barra zerado", |ui| {
        FrmPrincipal::components(ui).is_some_and(|c| c.tskBarra.badge(ui).is_empty())
    });
}

#[test]
fn a_resposta_a_uma_postagem_tem_o_toast_do_grupo_sem_foto() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);
    // O Bruno respondeu à postagem 200 do grupo "Projeto" (WS 64).
    conexao.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":{GRUPO},"postagem_id":200,"usuario_id":{BRUNO}}}"#
    ));
    let pedido = mostrados(ui, &falsos, 1).pop().expect("o toast da resposta");
    assert_eq!(pedido.etiqueta, 1044);
    assert!(
        pedido.titulo.starts_with("Projeto · "),
        "o grupo e a hora: {}",
        pedido.titulo
    );
    assert_eq!(pedido.corpo, "Bruno Lima respondeu a uma postagem");
    assert_eq!(pedido.imagem, None, "o ícone do app, como o web");
    assert!(pedido.silencioso);
}

// ---------------------------------------------------------------------------------------------
// A junção da rodada 4: o toast (5.3 a 5.5, 5.9) com o "não perturbe" (5.10), o som (5.2), a
// janela na bandeja (5.7) e o link do `conversa://` (5.8).

/// Uma conversa que não está na lista da *fixture*.
const FORA_DA_LISTA: i64 = 77;

/// O Bruno respondeu à postagem 200 da `conversa` (WS 64).
fn respondeu_na_postagem(conexao: &ConexaoFalsa, conversa: i64) {
    conexao.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":{conversa},"postagem_id":200,"usuario_id":{BRUNO}}}"#
    ));
}

/// Espera o núcleo pedir o toast da `conversa` (o `AvisoDeToast::Mostrar`) e dá à tela as voltas
/// dela: depois disto, a tela já decidiu se ele sai.
fn o_nucleo_pediu(ui: &mut Ui, toasts: &mut broadcast::Receiver<AvisoDeToast>, conversa: i64) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        match toasts.try_recv() {
            Ok(AvisoDeToast::Mostrar(toast)) if toast.conversa_id == conversa => break,
            Ok(_) | Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Lagged(_) | TryRecvError::Closed) => panic!("os toasts do núcleo pararam"),
        }
        assert!(
            inicio.elapsed() < PRAZO,
            "não aconteceu em 10 s: o núcleo pedir o toast da {conversa}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    sossegar(ui);
}

/// O número e o corpo de cada toast.
fn corpos(pedidos: &[PedidoDeToast]) -> Vec<(u32, String)> {
    pedidos.iter().map(|p| (p.etiqueta, p.corpo.clone())).collect()
}

/// O número e o corpo de um toast, para comparar com os [`corpos`].
fn toast(etiqueta: u32, corpo: &str) -> (u32, String) {
    (etiqueta, corpo.to_owned())
}

/// Espera os `quantos` sons de mensagem (a `SaidaFalsa` só conta) e confere que não vem outro.
fn sons_tocados(saida: &SaidaFalsa, quantos: usize) {
    let inicio = Instant::now();
    while saida.quantos() < quantos {
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: {quantos} sons");
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(QUIETO);
    assert_eq!(saida.quantos(), quantos, "um som por lote, no máximo");
}

/// O contador do botão da janela na barra de tarefas.
fn contador_da_barra(ui: &Ui) -> String {
    FrmPrincipal::components(ui)
        .map(|c| c.tskBarra.badge(ui))
        .unwrap_or_default()
}

/// Os pedidos à janela `form` desde a última olhada.
fn pedidos_a_janela(ui: &mut Ui, form: ComponentId) -> Vec<WindowCommand> {
    ui.take_window_commands()
        .into_iter()
        .filter(|&(f, _)| f == form)
        .map(|(_, c)| c)
        .collect()
}

fn janela_a_mostra(nucleo: &Nucleo) -> bool {
    nucleo.uso().situacao().atual().janela_a_mostra
}

/// Os sons de mensagem do app com o "não perturbe" do núcleo, na `SaidaFalsa` (nada toca).
fn sons_falsos(rt: &tokio::runtime::Runtime, nucleo: &Nucleo) -> (SaidaFalsa, tokio::task::JoinHandle<()>) {
    let saida = SaidaFalsa::default();
    let sons = Sons::com_o_nao_perturbe(Arc::new(saida.clone()), None, nucleo.nao_perturbe().clone());
    let tarefa = sons.iniciar(rt.handle(), nucleo.avisos().assinar());
    (saida, tarefa)
}

#[test]
fn com_o_nao_perturbe_do_app_nenhum_toast_nem_som_sai_e_ao_acabar_o_prazo_o_proximo_sai_sozinho() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let relogio = RelogioControlado::em(datetime!(2026-11-15 14:00 UTC));
    let (nucleo, conexao) = nucleo_na_conta_com(&rt, pasta.path(), &servidor, &socket, Some(&relogio));
    let mut avisos = nucleo.avisos().assinar();
    let mut pedidos = nucleo.toasts().expect("os toasts do núcleo").assinar();
    let (saida, tarefa_dos_sons) = sons_falsos(&rt, &nucleo);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    esperar(ui, "o contador da lista", |ui| contador_da_barra(ui) == "3");

    // Com o modo desligado, o toast sai como antes, e o som toca uma vez.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1042, "Mensagem 301")]);
    sons_tocados(&saida, 1);

    // "Por 1 hora" às 14:00: calado até as 15:00. Nem a mensagem (5.3) nem a resposta a uma
    // postagem (5.9) têm toast, e nada toca; o contador da conversa e o da barra seguem a lista.
    let fim = nucleo.nao_perturbe().ligar(PrazoDoNaoPerturbe::UmaHora, UtcOffset::UTC);
    assert_eq!(fim, datetime!(2026-11-15 15:00 UTC));
    servidor.trocar_a_lista(&[(DIRETA, 5), (GRUPO, 2)]);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 302);
    o_nucleo_pediu(ui, &mut pedidos, DIRETA);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 303);
    o_nucleo_pediu(ui, &mut pedidos, GRUPO);
    respondeu_na_postagem(&conexao, GRUPO);
    o_nucleo_pediu(ui, &mut pedidos, GRUPO);
    assert_eq!(
        falsos.tirar_os_mostrados(),
        [],
        "calado: nem a mensagem nem a resposta a uma postagem"
    );
    sons_tocados(&saida, 1);
    esperar(ui, "o contador da barra com as novas", |ui| {
        contador_da_barra(ui) == "7"
    });
    assert!(ui.find_path("frmToast2").is_none(), "nenhum form de toast a mais");

    // Até o último segundo, calado; às 15:00 o modo volta sozinho (sem o tique nem o "Desligar").
    relogio.definir(datetime!(2026-11-15 14:59:59 UTC));
    assert!(nucleo.nao_perturbe().calado_agora());
    relogio.definir(datetime!(2026-11-15 15:00 UTC));
    assert!(!nucleo.nao_perturbe().calado_agora());
    // As que chegaram caladas não aparecem depois; a próxima mensagem e a próxima resposta saem.
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "a calada não sai depois");
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 304);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1042, "Mensagem 304")]);
    sons_tocados(&saida, 2);
    respondeu_na_postagem(&conexao, GRUPO);
    assert_eq!(
        corpos(&mostrados(ui, &falsos, 1)),
        [toast(1044, "Bruno Lima respondeu a uma postagem")]
    );
    tarefa_dos_sons.abort();
}

#[test]
fn o_nao_incomodar_a_apresentacao_e_a_tela_cheia_do_windows_calam_o_toast_e_o_som() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    // O estado do Windows falso (no app, o `SHQueryUserNotificationState` pelo `ouvir_o_sistema`).
    let windows = Arc::new(Mutex::new(Atencao::Livre));
    nucleo.nao_perturbe().ouvir_o_windows({
        let windows = Arc::clone(&windows);
        Arc::new(move || *travar(&windows))
    });
    let mut avisos = nucleo.avisos().assinar();
    let mut pedidos = nucleo.toasts().expect("os toasts do núcleo").assinar();
    let (saida, tarefa_dos_sons) = sons_falsos(&rt, &nucleo);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);

    for (estado, mensagem) in [
        (Atencao::NaoPerturbe, 301),
        (Atencao::Apresentacao, 302),
        (Atencao::TelaCheia, 303),
    ] {
        *travar(&windows) = estado;
        assert!(nucleo.nao_perturbe().calado_agora(), "{estado:?}");
        chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, mensagem);
        o_nucleo_pediu(ui, &mut pedidos, DIRETA);
        respondeu_na_postagem(&conexao, GRUPO);
        o_nucleo_pediu(ui, &mut pedidos, GRUPO);
        assert_eq!(falsos.tirar_os_mostrados(), [], "{estado:?}: sem toast");
        assert_eq!(saida.quantos(), 0, "{estado:?}: sem som");
    }

    // A sessão bloqueada (o protetor de tela) não cala (a decisão da 5.10), e o livre também não.
    *travar(&windows) = Atencao::Ausente;
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 304);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1042, "Mensagem 304")]);
    sons_tocados(&saida, 1);
    *travar(&windows) = Atencao::Livre;
    respondeu_na_postagem(&conexao, GRUPO);
    assert_eq!(
        corpos(&mostrados(ui, &falsos, 1)),
        [toast(1044, "Bruno Lima respondeu a uma postagem")]
    );
    tarefa_dos_sons.abort();
}

#[test]
fn um_lote_em_duas_conversas_da_um_som_e_um_toast_em_cada_e_a_aberta_e_focada_nem_um_nem_outro() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut pedidos = nucleo.toasts().expect("os toasts do núcleo").assinar();
    let (saida, tarefa_dos_sons) = sons_falsos(&rt, &nucleo);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let principal = abrir_principal(ui);
    sossegar(ui);

    // Um lote com a direta e o grupo: um som, um toast em cada conversa.
    servidor.lote_novo(&[(DIRETA, 301), (GRUPO, 302)]);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    let mut dois = corpos(&mostrados(ui, &falsos, 2));
    dois.sort();
    assert_eq!(dois, [toast(1042, "Mensagem 301"), toast(1044, "Mensagem 302")]);
    sons_tocados(&saida, 1);

    // A direta aberta pelo toast, com a janela focada: a mensagem nova nela não tem nem som nem
    // toast (a mesma regra dos `AvisosDeMensagem`); a do grupo tem os dois.
    tocar_pelo_protocolo(ui, &falsos, 1042, None);
    esperar(ui, "a direta aberta", |_| {
        nucleo.uso().situacao().atual().conversa_aberta == Some(DIRETA)
    });
    ui.fire(principal, "on_activate", &EventArgs::None);
    sossegar(ui);
    let antes = buscas_da(&servidor, DIRETA);
    servidor.mensagem_nova(DIRETA, 303);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar(ui, "a busca da direta", |_| buscas_da(&servidor, DIRETA) > antes);
    sossegar(ui);
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "a conversa na tela: sem toast");
    assert_eq!(saida.quantos(), 1, "a conversa na tela: sem som");
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 304);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1044, "Mensagem 304")]);
    sons_tocados(&saida, 2);

    // Calado: nem som nem toast.
    nucleo
        .nao_perturbe()
        .ligar(PrazoDoNaoPerturbe::MeiaHora, UtcOffset::UTC);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 305);
    o_nucleo_pediu(ui, &mut pedidos, GRUPO);
    assert_eq!(falsos.tirar_os_mostrados(), [], "calado: sem toast");
    assert_eq!(saida.quantos(), 2, "calado: sem som");
    tarefa_dos_sons.abort();
}

#[test]
fn com_a_janela_na_bandeja_o_clique_e_o_responder_trazem_a_janela_e_o_marcar_como_lida_nao() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    // O iniciar com o Windows (5.7): a janela nasce escondida, só na bandeja.
    usar_os_argumentos(ui, &ArgumentosDoApp::ler(&["--minimizado".to_owned()]));
    let principal = abrir_principal(ui);
    assert!(ui.take_start_hidden(principal), "a janela nasce escondida");
    sossegar(ui);
    let _ = pedidos_a_janela(ui, principal);
    assert!(!janela_a_mostra(&nucleo));

    // "Marcar como lida": a não lida vai ao servidor, e a janela fica na bandeja.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1, "a janela na bandeja não é a focada");
    falsos.tocar(1042, ACAO_LIDA);
    esperar(ui, "a mensagem vista no servidor", |_| {
        vistas_pedidas(&servidor) == [(DIRETA, 301)]
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    sossegar(ui);
    assert!(
        !pedidos_a_janela(ui, principal).contains(&WindowCommand::Show),
        "o \"Marcar como lida\" não traz a janela"
    );
    assert!(!janela_a_mostra(&nucleo));
    assert!(conversa::telas::chat::ligacao::aberto(ui).is_none());

    // O clique no toast: a janela vem da bandeja e a conversa abre.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 302);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    tocar_pelo_protocolo(ui, &falsos, 1042, None);
    esperar(ui, "a direta aberta", |ui| {
        conversa::telas::chat::ligacao::aberto(ui).is_some_and(|(_, id)| id == DIRETA)
    });
    assert!(pedidos_a_janela(ui, principal).contains(&WindowCommand::Show));
    assert!(janela_a_mostra(&nucleo), "à mostra, a presença volta ativa");

    // De volta à bandeja pelo X: o "Responder" do grupo traz a janela e abre o grupo com o campo
    // de mensagem focado.
    esconder_na_bandeja(ui, principal, &nucleo);
    sossegar(ui);
    let _aviso_da_bandeja = falsos.tirar_os_mostrados();
    let _ = pedidos_a_janela(ui, principal);
    assert!(!janela_a_mostra(&nucleo));
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 303);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1044, "Mensagem 303")]);
    tocar_pelo_protocolo(ui, &falsos, 1044, Some(ACAO_RESPONDER));
    esperar(ui, "o grupo aberto com o campo focado", |ui| {
        conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(c, id)| id == GRUPO && ui.focused(principal) == Some(c.memMensagem.id))
    });
    assert!(pedidos_a_janela(ui, principal).contains(&WindowCommand::Show));
    assert!(janela_a_mostra(&nucleo));
}

#[test]
fn o_toast_e_o_link_de_uma_conversa_fora_da_lista_trazem_a_janela_e_nao_abrem_nada() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let principal = abrir_principal(ui);
    sossegar(ui);
    mostrar_secao(ui, Secao::Atividades);
    let _ = pedidos_a_janela(ui, principal);

    // A resposta a uma postagem de uma conversa que não está na lista: o toast sai (como o web,
    // com "Grupo"), e o clique traz a janela sem abrir nada nem mudar de seção.
    respondeu_na_postagem(&conexao, FORA_DA_LISTA);
    let pedido = mostrados(ui, &falsos, 1).pop().expect("o toast");
    assert_eq!(pedido.etiqueta, 1077);
    assert!(pedido.titulo.starts_with("Grupo · "), "{}", pedido.titulo);
    tocar_pelo_protocolo(ui, &falsos, 1077, None);
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    sossegar(ui);
    assert!(
        pedidos_a_janela(ui, principal).contains(&WindowCommand::Show),
        "a janela vem"
    );
    assert_eq!(secao_atual(ui), Secao::Atividades, "a seção fica");
    assert!(conversa::telas::chat::ligacao::aberto(ui).is_none(), "nada abre");
    assert_eq!(nucleo.uso().situacao().atual().conversa_aberta, None);

    // O "Responder" do mesmo toast, também.
    respondeu_na_postagem(&conexao, FORA_DA_LISTA);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    tocar_pelo_protocolo(ui, &falsos, 1077, Some(ACAO_RESPONDER));
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    sossegar(ui);
    assert_eq!(secao_atual(ui), Secao::Atividades);
    assert!(conversa::telas::chat::ligacao::aberto(ui).is_none());

    // O link do `conversa://` da mesma conversa, pelo mesmo caminho: nada abre.
    abrir_de_novo(ui, vec![format!("conversa://conversa/{FORA_DA_LISTA}")]);
    sossegar(ui);
    assert_eq!(secao_atual(ui), Secao::Atividades);
    assert!(conversa::telas::chat::ligacao::aberto(ui).is_none());

    // A da lista abre pelos dois: o grupo pelo link e a direta pelo toast.
    abrir_de_novo(ui, vec![format!("conversa://conversa/{GRUPO}")]);
    esperar(ui, "o grupo aberto pelo link", |ui| {
        conversa::telas::chat::ligacao::aberto(ui).is_some_and(|(_, id)| id == GRUPO)
    });
    assert_eq!(secao_atual(ui), Secao::Chat);
    mostrar_secao(ui, Secao::Atividades);
    respondeu_na_postagem(&conexao, DIRETA);
    assert_eq!(
        corpos(&mostrados(ui, &falsos, 1)),
        [toast(1042, "Bruno Lima respondeu a uma postagem")]
    );
    tocar_pelo_protocolo(ui, &falsos, 1042, None);
    esperar(ui, "a direta aberta pelo toast", |ui| {
        conversa::telas::chat::ligacao::aberto(ui).is_some_and(|(_, id)| id == DIRETA)
    });
    assert_eq!(secao_atual(ui), Secao::Chat);
}

// ---------------------------------------------------------------------------------------------
// Os testes pendentes da Etapa 5 (5.11), com o toast falso (o `ToastsDoSistema` do
// `conversa-sistema`), a `SaidaFalsa` dos sons e o relógio controlado: a arquivada (2.11), a
// notificação local do *polling* da regra D14 (2.17) e o "Sair da conta" (2.4). O clique no toast
// que abre a conversa com a mensagem já carregada (3.13) é o
// `o_clique_abre_a_conversa_e_com_ela_aberta_e_focada_nao_ha_toast`, acima.

/// A conversa arquivada da *fixture* (arquivada desde outubro).
const ARQUIVADA: i64 = 43;
/// O WS 2 de uma mensagem nova (o gatilho da sincronização).
const WS2: &str = r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#;

/// O lote chega pelo WS 2, e a busca da `conversa` (o `GET /mensagens`) já voltou: depois disto, o
/// núcleo e a tela já decidiram (para a conversa que não tem aviso, como a arquivada).
fn chegou_sem_aviso(ui: &mut Ui, servidor: &Servidor, conexao: &ConexaoFalsa, lote: &[(i64, i64)], conversa: i64) {
    let antes = buscas_da(servidor, conversa);
    servidor.lote_novo(lote);
    conexao.enviar(WS2);
    esperar(ui, "a busca da conversa", |_| buscas_da(servidor, conversa) > antes);
    sossegar(ui);
    sossegar(ui);
}

#[test]
fn a_arquivada_nao_da_toast_nem_som_e_arquivar_tira_o_toast_da_conversa() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (saida, tarefa_dos_sons) = sons_falsos(&rt, &nucleo);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);

    // Só a arquivada: a mensagem é buscada, e nem toast nem som.
    chegou_sem_aviso(ui, &servidor, &conexao, &[(ARQUIVADA, 301)], ARQUIVADA);
    assert_eq!(falsos.tirar_os_mostrados(), [], "a arquivada não tem toast");
    assert_eq!(saida.quantos(), 0, "a arquivada não toca");

    // A arquivada e a direta no mesmo lote: o toast e o som são só os da direta.
    servidor.lote_novo(&[(ARQUIVADA, 302), (DIRETA, 303)]);
    conexao.enviar(WS2);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1042, "Mensagem 303")]);
    sons_tocados(&saida, 1);
    assert_eq!(falsos.na_tela(), [1042]);

    // A direta arquivada (aqui ou em outro aparelho, a lista recarregada diz): o toast dela sai da
    // central, e a mensagem nova nela também não tem toast nem som.
    servidor.arquivar_na_lista(&[DIRETA]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o toast da arquivada fora da central", |_| {
        falsos.na_tela().is_empty()
    });
    assert_eq!(falsos.escondidos(), [1042]);
    esperar(ui, "o form do toast solto", |ui| ui.find_path("frmToast").is_none());
    chegou_sem_aviso(ui, &servidor, &conexao, &[(DIRETA, 304)], DIRETA);
    assert_eq!(falsos.tirar_os_mostrados(), [], "a direta arquivada não tem toast");
    assert_eq!(saida.quantos(), 1, "nem som");
    tarefa_dos_sons.abort();
}

/// Espera o socket do núcleo chegar a `esperado`.
fn socket_em(rt: &tokio::runtime::Runtime, nucleo: &Nucleo, esperado: EstadoConexao) {
    let mut estado = nucleo.tempo_real().assinar_estado();
    rt.block_on(async {
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == esperado))
            .await
            .unwrap_or_else(|_| panic!("o socket não chegou a {esperado:?}"))
            .expect("o cliente existe");
    });
}

#[test]
fn com_o_socket_fechado_pela_regra_d14_o_polling_traz_o_toast_e_o_som_e_o_nao_perturbe_cala() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let relogio = RelogioControlado::em(datetime!(2026-11-15 14:00 UTC));
    // O *polling* da regra D14 a cada 200 ms (no app, 30 s).
    let (nucleo, conexao) = nucleo_na_conta_ajustado(&rt, pasta.path(), &servidor, &socket, |config| {
        config.relogio = Some(Arc::new(relogio.clone()) as Arc<dyn conversa_modelo::Relogio>);
        config.conexao = ConfigDaConexao {
            atualizar_a_cada: Duration::from_millis(200),
            ..ConfigDaConexao::default()
        };
    });
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());
    let mut pedidos = nucleo.toasts().expect("os toasts do núcleo").assinar();
    let (saida, tarefa_dos_sons) = sons_falsos(&rt, &nucleo);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let principal = abrir_principal(ui);
    sossegar(ui);

    // O app na bandeja (o X) e a sessão do Windows bloqueada: o socket fecha (2.17), e o WS 2 não
    // chega mais. O que chega vem pelo *polling* do REST.
    esconder_na_bandeja(ui, principal, &nucleo);
    sossegar(ui);
    let _aviso_da_bandeja = falsos.tirar_os_mostrados();
    sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    socket_em(&rt, &nucleo, EstadoConexao::Desconectado);
    drop(conexao);

    // A mensagem do Bruno: o *polling* a traz, com o toast e um som.
    servidor.mensagem_nova(DIRETA, 301);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1042, "Mensagem 301")]);
    sons_tocados(&saida, 1);
    // As buscas seguintes (o mesmo lote no `/mensagens/novas`) não repetem nem o toast nem o som.
    let buscas = servidor.buscas_das_novas();
    esperar(ui, "mais três buscas do polling", |_| {
        servidor.buscas_das_novas() >= buscas + 3
    });
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "a mesma mensagem não repete o toast");
    assert_eq!(saida.quantos(), 1, "nem o som");

    // Com o "não perturbe" (até as 15:00), a do *polling* também chega calada.
    nucleo.nao_perturbe().ligar(PrazoDoNaoPerturbe::UmaHora, UtcOffset::UTC);
    servidor.mensagem_nova(GRUPO, 302);
    o_nucleo_pediu(ui, &mut pedidos, GRUPO);
    assert_eq!(falsos.tirar_os_mostrados(), [], "calado: sem toast");
    assert_eq!(saida.quantos(), 1, "calado: sem som");

    // No fim do prazo, a próxima do *polling* sai sozinha.
    relogio.definir(datetime!(2026-11-15 15:00 UTC));
    servidor.mensagem_nova(GRUPO, 303);
    assert_eq!(corpos(&mostrados(ui, &falsos, 1)), [toast(1044, "Mensagem 303")]);
    sons_tocados(&saida, 2);
    // O socket continua fechado: tudo veio pelo REST.
    assert_eq!(
        *nucleo.tempo_real().assinar_estado().borrow(),
        EstadoConexao::Desconectado
    );
    tarefa_dos_sons.abort();
}

#[test]
fn depois_do_sair_da_conta_nenhum_toast_chega_e_os_abertos_somem() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let (saida, tarefa_dos_sons) = sons_falsos(&rt, &nucleo);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 302);
    assert_eq!(mostrados(ui, &falsos, 2).len(), 2);
    sons_tocados(&saida, 2);
    assert_eq!(falsos.na_tela(), [1042, 1044]);

    // "Sair da conta", no pé das Configurações, como a pessoa faz.
    let p = FrmPrincipal::components(ui).expect("principal");
    ui.fire(p.btnConfiguracoes.id, "on_click", &EventArgs::None);
    ui.process_posted();
    ui.fire(p.btnSairDaConta.id, "on_click", &EventArgs::None);
    esperar(ui, "a sessão acabou", |_| nucleo.sessao().atual().is_none());
    // Os abertos somem da central, e os forms deles são soltos.
    esperar(ui, "nenhum toast na central", |_| falsos.na_tela().is_empty());
    let mut escondidos = falsos.escondidos();
    escondidos.sort_unstable();
    assert_eq!(escondidos, [1042, 1044]);
    esperar(ui, "os forms dos toasts soltos", |ui| {
        ui.find_path("frmToast").is_none() && ui.find_path("frmToast2").is_none()
    });

    // Depois: o Bruno manda mais (o WS 2 na conexão que fechou, e o lote no servidor). Nada é
    // buscado, nenhum toast chega e nada toca.
    let buscas = servidor.buscas_das_novas();
    servidor.lote_novo(&[(DIRETA, 303), (GRUPO, 304)]);
    conexao.enviar(WS2);
    sossegar(ui);
    sossegar(ui);
    sossegar(ui);
    assert_eq!(servidor.buscas_das_novas(), buscas, "sem sessão, nada é buscado");
    assert_eq!(falsos.tirar_os_mostrados(), [], "nenhum toast depois de sair");
    assert!(falsos.na_tela().is_empty());
    assert_eq!(saida.quantos(), 2, "nem som");
    assert!(ui.find_path("frmToast").is_none(), "nenhum form de toast");
    tarefa_dos_sons.abort();
}

/// Os textos dos `PUT /mensagem` que chegaram (a fila de envio).
fn textos_enviados(servidor: &Servidor) -> Vec<(i64, String)> {
    servidor
        .http
        .recebidas_em("PUT", "/api/mensagem")
        .iter()
        .map(|r| {
            let corpo: serde_json::Value =
                serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
            (
                corpo["conversa_id"].as_i64().unwrap_or(0),
                corpo["conteudos"][0]["conteudo"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect()
}

/// O toque como o Windows o entrega à fábrica do ativador (o `Activate`): os argumentos do botão
/// do pedido na tela e o valor do campo.
fn toque_do_ativador(falsos: &ToastsFalsos, etiqueta: u32, botao: &str, texto: &str) -> ToqueNoToast {
    let pedido = travar(&falsos.0)
        .na_tela
        .get(&etiqueta)
        .cloned()
        .expect("o toast está na tela");
    let argumentos = pedido
        .acoes_em_segundo_plano
        .iter()
        .find(|(id, _)| id == botao)
        .map(|(_, argumentos)| argumentos.clone())
        .expect("o botão vai em segundo plano");
    let (campo, _) = pedido.campo_de_texto.expect("o toast tem o campo");
    ToqueNoToast {
        argumentos,
        entradas: vec![(campo, texto.to_owned())],
    }
}

/// O ativador COM (IR-19, resolvida no app; CON-12, DSK-05): o toast de conversa tem o campo da
/// resposta, o "Marcar como lida" e o "Responder" vão em segundo plano (o corpo continua pelo
/// link). O toque chega como a fábrica o entrega (o `ao_tocar`) ou repassado por outra instância
/// (o `abrir_de_novo`); o mesmo argumento pelo `Activated` não faz nada. "Marcar como lida" e a
/// resposta com texto não abrem a janela nem a conversa; o texto vai pela fila de envio; sem
/// texto, a conversa abre com o campo focado; o toque de uma conversa fora da lista não faz nada.
#[test]
fn com_o_ativador_o_campo_e_os_botoes_em_segundo_plano_marcam_como_lida_e_respondem_sem_abrir() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos_e_o_ativador(ui);
    // A janela na bandeja (o app que o COM começou sobe assim): nada a traz, menos o "Responder"
    // sem texto.
    usar_os_argumentos(
        ui,
        &ArgumentosDoApp::ler(&["-ToastActivated".to_owned(), "-Embedding".to_owned()]),
    );
    let principal = abrir_principal(ui);
    assert!(ui.take_start_hidden(principal), "o app do ativador sobe na bandeja");
    sossegar(ui);
    let _ = pedidos_a_janela(ui, principal);

    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    let pedido = mostrados(ui, &falsos, 1).pop().expect("o toast");
    assert_eq!(
        pedido.link.as_deref(),
        Some("conversa://conversa/42"),
        "o corpo pelo link"
    );
    assert!(pedido.acoes_pelo_link.is_empty(), "o Responder não vai mais pelo link");
    assert_eq!(
        pedido.campo_de_texto,
        Some(("resposta".into(), "Digite uma mensagem".into()))
    );
    assert_eq!(pedido.acao_do_campo.as_deref(), Some(ACAO_RESPONDER));
    assert_eq!(
        pedido.acoes_em_segundo_plano,
        [
            ("lida".into(), "toast;acao=lida;conversa=42".into()),
            ("responder".into(), "toast;acao=responder;conversa=42".into())
        ]
    );
    let xml = conversa_sistema::toast::xml_do_toast(&pedido, None);
    assert!(
        xml.contains(r#"<input id="resposta" type="text""#)
            && xml.contains(r#"arguments="toast;acao=lida;conversa=42" activationType="background"/>"#)
            && xml.contains(r#"activationType="background" hint-inputId="resposta"/>"#),
        "{xml}"
    );

    // O argumento do botão pelo `Activated` (se o Windows também o mandar): nada.
    falsos.tocar(1042, "toast;acao=lida;conversa=42");
    sossegar(ui);
    assert!(
        vistas_pedidas(&servidor).is_empty(),
        "o Activated não marca: quem marca é o ativador"
    );

    // "Marcar como lida" pela fábrica: a não lida vai ao servidor, o toast sai, nada abre.
    let lida = toque_do_ativador(&falsos, 1042, ACAO_LIDA, "");
    conversa::telas::toasts::ativacao::ao_tocar(ui, lida);
    esperar(ui, "a mensagem vista no servidor", |_| {
        vistas_pedidas(&servidor) == [(DIRETA, 301)]
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    sossegar(ui);
    assert!(
        conversa::telas::chat::ligacao::aberto(ui).is_none(),
        "a conversa não abre"
    );
    assert!(!pedidos_a_janela(ui, principal).contains(&WindowCommand::Show));
    assert!(!janela_a_mostra(&nucleo));

    // "Responder" com o texto, repassado por outra instância (o COM começou outro processo): o
    // texto vai pela fila de envio, a conversa fica lida, nada abre.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 302);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    let resposta = toque_do_ativador(&falsos, 1042, ACAO_RESPONDER, "  até já  ");
    abrir_de_novo(ui, resposta.para_repassar());
    esperar(ui, "a resposta no servidor", |_| {
        textos_enviados(&servidor) == [(DIRETA, "até já".to_owned())]
    });
    esperar(ui, "a 302 vista no servidor", |_| {
        vistas_pedidas(&servidor).contains(&(DIRETA, 302))
    });
    sossegar(ui);
    assert!(
        conversa::telas::chat::ligacao::aberto(ui).is_none(),
        "a conversa não abre"
    );
    assert!(!pedidos_a_janela(ui, principal).contains(&WindowCommand::Show));
    assert!(!janela_a_mostra(&nucleo));

    // O toque de uma conversa fora da lista da conta: nada (nem vista, nem envio).
    let vistas = vistas_pedidas(&servidor).len();
    for argumentos in ["toast;acao=lida;conversa=999", "toast;acao=responder;conversa=999"] {
        conversa::telas::toasts::ativacao::ao_tocar(
            ui,
            ToqueNoToast {
                argumentos: argumentos.into(),
                entradas: vec![("resposta".into(), "não vai".into())],
            },
        );
    }
    sossegar(ui);
    assert_eq!(vistas_pedidas(&servidor).len(), vistas);
    assert_eq!(textos_enviados(&servidor).len(), 1);

    // "Responder" sem texto: a janela vem e a conversa abre com o campo focado.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 303);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    let vazio = toque_do_ativador(&falsos, 1042, ACAO_RESPONDER, "   ");
    conversa::telas::toasts::ativacao::ao_tocar(ui, vazio);
    esperar(ui, "a conversa aberta com o campo focado", |ui| {
        conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(c, id)| id == DIRETA && ui.focused(principal) == Some(c.memMensagem.id))
    });
    assert!(pedidos_a_janela(ui, principal).contains(&WindowCommand::Show));
    assert_eq!(textos_enviados(&servidor).len(), 1, "sem texto, nada vai");
}

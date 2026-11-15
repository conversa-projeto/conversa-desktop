//! A ressincronização (TODO 1.15, FC-113; ≈ K `SyncManagerTest.kt`): o `SyncManager` com o socket
//! falso (o estado e os eventos), o servidor HTTP falso respondendo por rota (o `coEvery` do
//! Kotlin) e o banco na memória (no lugar dos DAOs *relaxed*: o teste confere o que ficou gravado).
//!
//! Nos testes de evento, o socket precisa conectar, e conectar ressincroniza (no Kotlin, o estado
//! fica desconectado): ali o `/mensagens/novas` volta vazio, e o teste espera a ressincronização
//! da conexão pedir todas as rotas antes de mandar o evento.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_banco::entidades::{MensagemCompleta, MensagemEntidade};
use conversa_dados::{
    CURSOR_MENSAGENS, ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, RespostaDePostagem, SyncManager,
    reagir_ao_sistema,
};
use conversa_modelo::presenca::{EstadoPresenca, PresencaContato};
use conversa_modelo::sistema::EventoDoSistema;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SistemaFalso, SocketFalso};
use time::macros::datetime;
use tokio::sync::broadcast::error::TryRecvError;

const EU: i64 = 7;
const PRAZO: Duration = Duration::from_secs(5);
const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
const CURSOR_INICIAL: &str = "2026-10-05T00:00:00.000Z";
/// As rotas que a ressincronização pede (uma vez cada, quando o `/mensagens/novas` volta vazio).
const ROTAS_DA_RESSINCRONIZACAO: [&str; 6] = [
    "mensagens/novas",
    "conversas",
    "contatos/presenca",
    "atividades/novas",
    "chamadas/pendentes",
    "usuario/contatos",
];

#[derive(Clone)]
enum Resposta {
    Json(String),
    /// O JSON, com o corpo chegando só depois de [`ATRASO_DA_LENTA`].
    Lenta(String),
    /// A conexão cai sem resposta (o `IOException("sem rede")` do Kotlin).
    SemRede,
}

/// O atraso da [`Resposta::Lenta`]: o teste faz o que precisa enquanto ela está no ar.
const ATRASO_DA_LENTA: Duration = Duration::from_millis(800);

/// As respostas por rota. A chave é o caminho sem o `/api/`; a do `GET /mensagens` leva os quatro
/// parâmetros (`mensagens 42 100 0 100`: conversa, referência, prévias e seguintes) e a do
/// `GET /mensagem/status`, a conversa e os ids (`status 42 101,102`). Sem resposta definida: `[]`
/// nas mensagens e no status (o `relaxed` do Kotlin), 500 no resto.
#[derive(Clone, Default)]
struct Rotas(Arc<Mutex<HashMap<String, Resposta>>>);

impl Rotas {
    fn json(&self, chave: &str, corpo: &str) {
        self.0
            .lock()
            .expect("rotas")
            .insert(chave.to_string(), Resposta::Json(corpo.to_string()));
    }

    fn lenta(&self, chave: &str, corpo: &str) {
        self.0
            .lock()
            .expect("rotas")
            .insert(chave.to_string(), Resposta::Lenta(corpo.to_string()));
    }

    fn sem_rede(&self, chave: &str) {
        self.0
            .lock()
            .expect("rotas")
            .insert(chave.to_string(), Resposta::SemRede);
    }

    fn chave(requisicao: &RequisicaoRecebida) -> String {
        let caminho = requisicao.caminho().trim_start_matches("/api/");
        let p = |nome: &str| requisicao.parametro(nome).unwrap_or_default();
        match caminho {
            "mensagens" => format!(
                "mensagens {} {} {} {}",
                p("conversa"),
                p("mensagemreferencia"),
                p("mensagensprevias"),
                p("mensagensseguintes")
            ),
            "mensagem/status" => format!("status {} {}", p("conversa"), p("mensagem")),
            _ => caminho.to_string(),
        }
    }

    fn responder(&self, requisicao: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        let chave = Self::chave(requisicao);
        let resposta = self.0.lock().expect("rotas").get(&chave).cloned();
        Some(match resposta {
            Some(Resposta::Json(corpo)) => RespostaFalsa::json(200, &corpo),
            Some(Resposta::Lenta(corpo)) => RespostaFalsa::json(200, &corpo).com_atraso(ATRASO_DA_LENTA),
            Some(Resposta::SemRede) => RespostaFalsa::fechar_sem_responder(),
            None if chave.starts_with("mensagens ") || chave.starts_with("status ") => RespostaFalsa::json(200, "[]"),
            None => RespostaFalsa::json(500, &format!(r#"{{"error":"sem resposta para {chave}"}}"#)),
        })
    }
}

struct Ambiente {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    rotas: Rotas,
    banco: Arc<Banco>,
    /// O usuário da sessão, como o login põe (e o fim da sessão tira).
    usuario: Arc<Estado<Option<i64>>>,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    let rotas = Rotas::default();
    http.despachar({
        let rotas = rotas.clone();
        move |requisicao| rotas.responder(requisicao)
    });
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_millis(50),
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo.definir_token(Some(Token::new("tok-da-sessao")));
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let usuario = Arc::new(Estado::new(Some(EU)));
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        Arc::clone(&banco),
        Arc::clone(&usuario),
        ConfigSincronizacao::default(),
    );
    Ambiente {
        http,
        socket,
        nucleo,
        rotas,
        banco,
        usuario,
        sync,
    }
}

/// Uma linha do banco (só o que a sincronização olha).
fn mensagem(id: i64, conversa_id: i64, remetente_id: i64) -> MensagemCompleta {
    let data = datetime!(2026-10-06 12:00 UTC);
    MensagemCompleta {
        mensagem: MensagemEntidade {
            id,
            conversa_id,
            remetente_id,
            remetente: "x".into(),
            inserida: data,
            visivel_em: None,
            excluida_em: None,
            data_efetiva: data,
            referencia_json: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            enviando: false,
            falhou: false,
            postagem_json: None,
            confirmacao_json: None,
            postagem_id: None,
            pastas: Vec::new(),
        },
        conteudos: Vec::new(),
        reacoes: Vec::new(),
    }
}

/// Uma mensagem como o servidor manda.
fn mensagem_json(id: i64, remetente_id: i64, conversa_id: i64, lida: bool) -> String {
    format!(
        r#"{{"id":{id},"remetente_id":{remetente_id},"remetente":"x","conversa_id":{conversa_id},
            "inserida":"2026-10-06T12:00:00.000Z","visualizada":{lida},
            "conteudos":[{{"id":{id},"ordem":1,"tipo":1,"conteudo":"oi"}}]}}"#
    )
}

fn lista(itens: &[String]) -> String {
    format!("[{}]", itens.join(","))
}

impl Ambiente {
    /// O `prepararApi` do Kotlin: duas conversas com novidade (42, com a 100 já salva; 50, sem
    /// nada salvo), as listas e o cursor.
    fn preparar_api(&self) {
        self.rotas.json(
            "mensagens/novas",
            r#"[{"conversa_id":42,"mensagem_id":105,"ate":"2026-10-06T12:00:00.123Z"},
                {"conversa_id":50,"mensagem_id":200,"ate":"2026-10-06T12:05:00.000Z"}]"#,
        );
        self.rotas.json(
            "conversas",
            r#"[{"id":42,"descricao":"Equipe","tipo":2,"mensagens_sem_visualizar":2}]"#,
        );
        self.rotas.json(
            "contatos/presenca",
            r#"[{"usuario_id":8,"estado":"ativo"},
                {"usuario_id":9,"estado":"ausente","visto_em":"2026-10-06T11:00:00.000Z"}]"#,
        );
        self.rotas.json("atividades/novas", r#"{"quantidade":3}"#);
        self.rotas
            .json("chamadas/pendentes", r#"[{"id":10,"tipo":1,"status":1}]"#);
        self.rotas.json(
            "usuario/contatos",
            r#"[{"id":8,"nome":"Bruno","login":"bruno"},{"id":9,"nome":"Carla","login":"carla"}]"#,
        );
        self.salvar(&[mensagem(100, 42, 8)]);
        self.banco
            .gravar_estado(CURSOR_MENSAGENS, CURSOR_INICIAL)
            .expect("cursor");
    }

    /// Para os testes de evento: a ressincronização da conexão não busca mensagens.
    fn preparar_para_eventos(&self) {
        self.preparar_api();
        self.rotas.json("mensagens/novas", "[]");
    }

    fn salvar(&self, mensagens: &[MensagemCompleta]) {
        self.banco.salvar_completas(mensagens).expect("salva");
    }

    fn cursor(&self) -> Option<String> {
        self.banco.ler_estado(CURSOR_MENSAGENS).expect("cursor")
    }

    fn pedidos(&self, chave: &str) -> usize {
        self.http
            .recebidas()
            .iter()
            .filter(|r| Rotas::chave(r) == chave)
            .count()
    }

    async fn ate_que(&self, o_que: &str, condicao: impl Fn() -> bool) {
        let inicio = Instant::now();
        while !condicao() {
            assert!(inicio.elapsed() < PRAZO, "não aconteceu: {o_que}");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    async fn esperar_pedidos(&self, chave: &str, quantos: usize) {
        self.ate_que(&format!("{quantos} pedido(s) de {chave}"), || {
            self.pedidos(chave) >= quantos
        })
        .await;
    }

    async fn esperar_ressincronizacao(&self, vezes: usize) {
        for rota in ROTAS_DA_RESSINCRONIZACAO {
            self.esperar_pedidos(rota, vezes).await;
        }
    }

    /// Conecta o socket falso e espera o `Conectado`.
    async fn conectar(&self) -> ConexaoFalsa {
        self.nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
        let mut conexao = self.socket.proxima().await;
        assert_eq!(conexao.texto().await, LOGIN);
        let mut estado = self.nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("conecta")
            .expect("o cliente existe");
        conexao
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ressincronizar_busca_tudo_e_avanca_o_cursor() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.sync.presenca().marcar(false, 42, 8);

    amb.sync.ressincronizar().await;

    let novas = amb.http.recebidas_em("GET", "/api/mensagens/novas");
    assert_eq!(novas.len(), 1);
    assert_eq!(novas[0].parametro("desde").as_deref(), Some(CURSOR_INICIAL));
    assert_eq!(
        novas[0].cabecalho("authorization"),
        Some("Bearer tok-da-sessao"),
        "rota autenticada"
    );
    // Conversa com mensagens salvas: a partir da última; sem: as 80 últimas.
    assert_eq!(amb.pedidos("mensagens 42 100 0 100"), 1);
    assert_eq!(amb.pedidos("mensagens 50 0 80 0"), 1);
    // O maior `ate`, como veio.
    assert_eq!(amb.cursor().as_deref(), Some("2026-10-06T12:05:00.000Z"));
    let conversas = amb.banco.conversas().expect("conversas");
    assert_eq!(conversas.len(), 1);
    assert_eq!((conversas[0].id, conversas[0].nao_lidas), (42, 2));
    let presencas = amb.sync.presenca().presencas().atual();
    assert_eq!(presencas[&8].estado, EstadoPresenca::Ativo);
    assert_eq!(presencas[&9].estado, EstadoPresenca::Ausente);
    assert_eq!(presencas[&9].visto_em, Some(datetime!(2026-10-06 11:00 UTC)));
    assert!(
        !amb.sync.presenca().digitando().atual().contains_key(&42),
        "mensagem nova: quem digitava terminou"
    );
    assert_eq!(amb.sync.atividades().novas().atual(), 3);
    let pendentes = amb.sync.chamadas_pendentes().atual().expect("as pendentes vieram");
    assert_eq!(pendentes.iter().map(|c| c.id).collect::<Vec<_>>(), vec![10]);
    assert_eq!(amb.banco.contatos().expect("contatos").len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn falha_de_rede_numa_parte_nao_derruba_as_outras() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.rotas.sem_rede("mensagens/novas");

    amb.sync.ressincronizar().await;

    assert_eq!(amb.cursor().as_deref(), Some(CURSOR_INICIAL), "o cursor fica");
    assert_eq!(amb.sync.atividades().novas().atual(), 3);
    assert_eq!(amb.banco.conversas().expect("conversas").len(), 1);
    assert_eq!(amb.banco.contatos().expect("contatos").len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conectar_dispara_a_sincronizacao_e_eventos_atualizam_o_contador() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;

    amb.rotas.json("atividades/novas", r#"{"quantidade":5}"#);
    conexao.enviar(r#"{"tipo":61}"#);
    let mut novas = amb.sync.atividades().novas().assinar();
    tokio::time::timeout(PRAZO, novas.wait_for(|n| *n == 5))
        .await
        .expect("o 61 relê o contador")
        .expect("o contador existe");

    // A conexão releu os contatos, e o 66 (conta criada, renomeada ou excluída) também.
    assert_eq!(amb.pedidos("usuario/contatos"), 1);
    conexao.enviar(r#"{"tipo":66}"#);
    amb.esperar_pedidos("usuario/contatos", 2).await;

    // O 40: a lista de conversas.
    assert_eq!(amb.pedidos("conversas"), 1);
    conexao.enviar(r#"{"tipo":40,"conversa_id":42,"usuario_id":8}"#);
    amb.esperar_pedidos("conversas", 2).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_66_rele_os_contatos_na_hora_e_de_novo_um_pouco_depois_uma_vez_so() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;
    assert_eq!(amb.pedidos("usuario/contatos"), 1);

    // A conta nova só fica gravada depois do aviso (S34): a leitura da hora ainda não a traz, e a
    // de um pouco depois (1 s), sim.
    conexao.enviar(r#"{"tipo":66}"#);
    amb.esperar_pedidos("usuario/contatos", 2).await;
    let primeira = Instant::now();
    amb.rotas.json(
        "usuario/contatos",
        r#"[{"id":8,"nome":"Bruno","login":"bruno"},{"id":9,"nome":"Carla","login":"carla"},
            {"id":11,"nome":"Davi","login":"davi"}]"#,
    );
    amb.esperar_pedidos("usuario/contatos", 3).await;
    assert!(
        primeira.elapsed() >= Duration::from_millis(500),
        "a segunda vem um pouco depois, não na hora: {:?}",
        primeira.elapsed()
    );
    amb.ate_que("o Davi no banco", || {
        amb.banco.contatos().expect("contatos").iter().any(|c| c.id == 11)
    })
    .await;

    // Uma rajada: cada 66 lê na hora, e a de depois é uma só, depois do último.
    let antes = amb.pedidos("usuario/contatos");
    for _ in 0..3 {
        conexao.enviar(r#"{"tipo":66}"#);
    }
    amb.esperar_pedidos("usuario/contatos", antes + 4).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(amb.pedidos("usuario/contatos"), antes + 4, "a de depois, uma só");

    // A sessão que acaba no meio da espera não lê de novo.
    let antes = amb.pedidos("usuario/contatos");
    conexao.enviar(r#"{"tipo":66}"#);
    amb.esperar_pedidos("usuario/contatos", antes + 1).await;
    amb.usuario.definir(None);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(amb.pedidos("usuario/contatos"), antes + 1, "outra sessão");
    // Sem sessão, só a da hora (como antes).
    conexao.enviar(r#"{"tipo":66}"#);
    amb.esperar_pedidos("usuario/contatos", antes + 2).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(amb.pedidos("usuario/contatos"), antes + 2, "sem sessão");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ja_conectado_ao_iniciar_ressincroniza_e_cada_reconexao_tambem() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    let conexao = amb.conectar().await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(amb.http.recebidas().len(), 0, "sem iniciar, nada");

    // Como o `StateFlow` do Kotlin: quem assina já conectado recebe o `Conectado`.
    amb.sync.iniciar();
    amb.sync.iniciar();
    amb.esperar_ressincronizacao(1).await;

    conexao.cair();
    let mut segunda = amb.socket.proxima().await;
    assert_eq!(segunda.texto().await, LOGIN);
    amb.esperar_ressincronizacao(2).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    for rota in ROTAS_DA_RESSINCRONIZACAO {
        assert_eq!(
            amb.pedidos(rota),
            2,
            "{rota}: uma por conexão (iniciar duas vezes não dobra)"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tres_ws2_seguidos_viram_uma_busca_so() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_pedidos("mensagens/novas", 1).await;
    // A da conexão termina (ela relê a lista depois das mensagens).
    amb.esperar_pedidos("conversas", 2).await;

    let enviados = Instant::now();
    for _ in 0..3 {
        conexao.enviar(r#"{"tipo":2,"titulo":"Teste B","mensagem":"Olá, tudo bem?"}"#);
    }
    amb.esperar_pedidos("mensagens/novas", 2).await;
    assert!(
        enviados.elapsed() >= Duration::from_millis(300),
        "a busca espera a pausa do debounce ({:?})",
        enviados.elapsed()
    );
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(amb.pedidos("mensagens/novas"), 2, "três WS 2 seguidos: uma busca");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ws3_atualiza_o_status_so_nas_minhas_mensagens_e_o_oculto_em_todas() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.salvar(&[mensagem(101, 42, EU), mensagem(102, 42, 8), mensagem(103, 42, 8)]);
    // O status é o agregado de todos os destinatários (§10.5).
    amb.rotas.json(
        "status 42 101,102,103",
        r#"[{"conversa_id":42,"mensagem_id":101,"recebida":true,"visualizada":true,"reproduzida":false},
            {"conversa_id":42,"mensagem_id":102,"recebida":true,"visualizada":false,"reproduzida":false,
             "excluida_em":"2026-10-06T12:00:00Z"},
            {"conversa_id":42,"mensagem_id":103,"recebida":true,"visualizada":true,"reproduzida":true}]"#,
    );
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;

    conexao.enviar(r#"{"tipo":3,"grupo":42,"mensagens":"101,102,103"}"#);
    let linha = |id| {
        amb.banco
            .mensagem(id)
            .expect("banco")
            .expect("a mensagem existe")
            .mensagem
    };
    amb.ate_que("o status e o oculto gravados", || {
        linha(101).visualizada && linha(102).excluida_em.is_some()
    })
    .await;

    let minha = linha(101);
    assert!(minha.recebida && minha.visualizada && !minha.reproduzida);
    assert_eq!(linha(102).excluida_em, Some(datetime!(2026-10-06 12:00 UTC)));
    let de_outro = linha(103);
    assert!(
        !de_outro.recebida && !de_outro.visualizada && !de_outro.reproduzida,
        "na de outra pessoa, os campos são o meu status: o agregado não entra"
    );
    amb.esperar_pedidos("conversas", 2).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ws3_com_id_que_nao_esta_no_banco_busca_as_mensagens_que_faltam() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;
    amb.rotas.json(
        "mensagens 42 100 0 100",
        &lista(&[mensagem_json(100, 8, 42, false), mensagem_json(105, 8, 42, false)]),
    );

    // Resumo de chamada: só chega por WS 3 (§9.8).
    conexao.enviar(r#"{"tipo":3,"grupo":42,"mensagens":"105"}"#);
    amb.esperar_pedidos("status 42 105", 1).await;

    assert_eq!(amb.pedidos("mensagens 42 100 0 100"), 1);
    assert!(
        amb.banco.mensagem(105).expect("banco").is_some(),
        "a que faltava foi salva"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ws3_com_resposta_de_postagem_que_nao_esta_no_fluxo_busca_uma_vez_so() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.salvar(&[mensagem(170, 42, 8)]);
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;

    // A resposta (171) nunca aparece em /mensagens (§10.15): o segundo WS 3 não procura de novo.
    conexao.enviar(r#"{"tipo":3,"grupo":42,"mensagens":"171"}"#);
    amb.esperar_pedidos("status 42 171", 1).await;
    conexao.enviar(r#"{"tipo":3,"grupo":42,"mensagens":"171"}"#);
    amb.esperar_pedidos("status 42 171", 2).await;

    assert_eq!(amb.pedidos("mensagens 42 170 0 100"), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ws64_de_outra_pessoa_rele_a_postagem_e_a_lista_e_avisa_a_resposta_a_minha_nao() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.salvar(&[mensagem(1170, 3, 8)]);
    let mut avisos = amb.sync.respostas_de_postagem().assinar();
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;
    assert_eq!(amb.pedidos("conversas"), 1);

    conexao.enviar(r#"{"tipo":64,"conversa_id":3,"postagem_id":1170,"usuario_id":8}"#);
    conexao.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":3,"postagem_id":1170,"usuario_id":{EU}}}"#
    ));
    amb.esperar_pedidos("mensagens 3 1170 0 0", 2).await;
    amb.esperar_pedidos("conversas", 3).await;

    let aviso = tokio::time::timeout(PRAZO, avisos.recv())
        .await
        .expect("o aviso chega")
        .expect("o canal existe");
    assert_eq!(
        aviso,
        RespostaDePostagem {
            conversa_id: 3,
            postagem_id: 1170,
            usuario_id: 8
        }
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        avisos.try_recv(),
        Err(TryRecvError::Empty),
        "a minha resposta não avisa"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ws7_8_e_65_releem_a_mensagem_so_se_ela_esta_no_banco() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.salvar(&[mensagem(101, 42, EU)]);
    amb.rotas
        .json("mensagens 42 101 0 0", &lista(&[mensagem_json(101, EU, 42, true)]));
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;

    conexao.enviar(r#"{"tipo":7,"conversa_id":42,"mensagem_id":101,"usuario_id":8,"emoji":"👍","acao":"add"}"#);
    amb.esperar_pedidos("mensagens 42 101 0 0", 1).await;
    conexao.enviar(r#"{"tipo":8,"conversa_id":42,"mensagem_id":101,"usuario_id":9}"#);
    amb.esperar_pedidos("mensagens 42 101 0 0", 2).await;
    conexao.enviar(r#"{"tipo":65,"conversa_id":42,"mensagem_id":101,"usuario_id":8}"#);
    amb.esperar_pedidos("mensagens 42 101 0 0", 3).await;
    amb.ate_que("a mensagem relida foi gravada", || {
        amb.banco
            .mensagem(101)
            .expect("banco")
            .is_some_and(|m| m.conteudos.len() == 1)
    })
    .await;

    // A que não está no banco não é buscada.
    conexao.enviar(r#"{"tipo":7,"conversa_id":42,"mensagem_id":999,"usuario_id":8,"emoji":"👍","acao":"add"}"#);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(amb.pedidos("mensagens 42 999 0 0"), 0);
}

/// A minha ainda saindo (o id negativo, a otimista da fila) não muda pelo servidor (a junção da
/// rodada 5: o id ≤ 0 do `-39` e a "Mensagem oculta" da 7.5): o WS 3 com o id dela nem pede o
/// status dela, o status que vier com o id ≤ 0 não a marca como vista nem como oculta, e o WS 7
/// (a reação de outro aparelho) não a relê.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ws3_e_ws7_com_o_id_negativo_nao_mexem_na_minha_ainda_saindo() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    let mut saindo = mensagem(-1, 42, EU);
    saindo.mensagem.enviando = true;
    amb.salvar(&[saindo, mensagem(101, 42, EU)]);
    amb.rotas.json(
        "status 42 101",
        r#"[{"conversa_id":42,"mensagem_id":-1,"recebida":true,"visualizada":true,"reproduzida":true,
             "excluida_em":"2026-10-06T12:00:00Z"},
            {"conversa_id":42,"mensagem_id":0,"recebida":true,"visualizada":true,"reproduzida":true,
             "excluida_em":"2026-10-06T12:00:00Z"},
            {"conversa_id":42,"mensagem_id":101,"recebida":true,"visualizada":true,"reproduzida":false}]"#,
    );
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;

    conexao.enviar(r#"{"tipo":7,"conversa_id":42,"mensagem_id":-1,"usuario_id":8,"emoji":"👍","acao":"add"}"#);
    conexao.enviar(r#"{"tipo":3,"grupo":42,"mensagens":"-1,101"}"#);
    let linha = |id| {
        amb.banco
            .mensagem(id)
            .expect("banco")
            .expect("a mensagem existe")
            .mensagem
    };
    amb.ate_que("o status da 101 gravado", || linha(101).visualizada).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    let otimista = linha(-1);
    assert!(otimista.enviando, "continua saindo");
    assert_eq!(otimista.excluida_em, None, "o status com o id negativo não a oculta");
    assert!(
        !otimista.recebida && !otimista.visualizada && !otimista.reproduzida,
        "nem a marca como vista"
    );
    assert_eq!(
        amb.pedidos("status 42 -1,101"),
        0,
        "o status pedido só leva o id do servidor"
    );
    assert_eq!(amb.pedidos("mensagens 42 -1 0 0"), 0, "o WS 7 dela não relê nada");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn avisa_as_conversas_com_mensagem_nova_de_outra_pessoa_nao_as_minhas_nem_as_ja_lidas() {
    let amb = ambiente().await;
    amb.preparar_api();
    // 42: uma minha (7) e uma do Bruno (8) depois da última salva (100). 50: só uma já lida.
    amb.rotas.json(
        "mensagens 42 100 0 100",
        &lista(&[
            mensagem_json(100, 8, 42, false),
            mensagem_json(101, EU, 42, false),
            mensagem_json(102, 8, 42, false),
        ]),
    );
    amb.rotas
        .json("mensagens 50 0 80 0", &lista(&[mensagem_json(200, 8, 50, true)]));
    let mut avisos = amb.sync.novas_de_outros().assinar();

    amb.sync.ressincronizar().await;

    assert_eq!(avisos.try_recv(), Ok(BTreeSet::from([42])));
    assert_eq!(avisos.try_recv(), Err(TryRecvError::Empty));
    let salvas: Vec<i64> = amb
        .banco
        .mensagens_da_conversa(42)
        .expect("banco")
        .iter()
        .map(|m| m.mensagem.id)
        .collect();
    assert_eq!(salvas, vec![100, 101, 102]);
}

/// A mensagem do servidor com o id ≤ 0 (a marca da minha ainda saindo; as sobras da rodada 4,
/// registro `2026-11-15-39`) não vai ao banco e nem conta como nova: a conversa sem nada salvo,
/// com uma assim do Bruno, não lida, não avisa (o toast e o som).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mensagem_com_o_id_negativo_nao_vai_ao_banco_nem_avisa() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.rotas
        .json("mensagens 42 100 0 100", &lista(&[mensagem_json(101, EU, 42, false)]));
    amb.rotas.json(
        "mensagens 50 0 80 0",
        &lista(&[
            mensagem_json(-3, 8, 50, false),
            mensagem_json(0, 8, 50, false),
            mensagem_json(200, 8, 50, true),
        ]),
    );
    let mut avisos = amb.sync.novas_de_outros().assinar();

    amb.sync.ressincronizar().await;

    assert_eq!(avisos.try_recv(), Err(TryRecvError::Empty));
    let salvas = |conversa_id: i64| -> Vec<i64> {
        amb.banco
            .mensagens_da_conversa(conversa_id)
            .expect("banco")
            .iter()
            .map(|m| m.mensagem.id)
            .collect()
    };
    assert_eq!(salvas(50), vec![200]);
    assert_eq!(salvas(42), vec![100, 101]);
}

/// O que estava no ar quando a conta saiu não volta ao banco (2.4; achado no fecho da Etapa 2,
/// 2.31, registro `2026-11-13-14`): nem as mensagens, nem a lista, nem os contatos, nem o cursor,
/// e não vira aviso. A busca das conversas seguintes também para.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_que_estava_no_ar_quando_a_conta_saiu_nao_volta_ao_banco() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.rotas
        .lenta("mensagens 42 100 0 100", &lista(&[mensagem_json(101, 8, 42, false)]));
    amb.rotas
        .json("mensagens 50 0 80 0", &lista(&[mensagem_json(200, 8, 50, false)]));
    amb.rotas.lenta(
        "conversas",
        r#"[{"id":42,"descricao":"Equipe","tipo":2,"mensagens_sem_visualizar":2}]"#,
    );
    amb.rotas
        .lenta("usuario/contatos", r#"[{"id":8,"nome":"Bruno","login":"bruno"}]"#);
    let mut avisos = amb.sync.novas_de_outros().assinar();

    let carga = tokio::spawn({
        let sync = amb.sync.clone();
        async move { sync.ressincronizar().await }
    });
    amb.esperar_pedidos("mensagens 42 100 0 100", 1).await;
    amb.esperar_pedidos("conversas", 1).await;
    amb.esperar_pedidos("usuario/contatos", 1).await;
    // A conta sai com as três no ar (o fim da sessão tira o usuário e apaga o banco, 2.4).
    amb.usuario.definir(None);
    amb.banco.apagar_tudo().expect("apaga");
    carga.await.expect("a ressincronização termina");

    assert!(amb.banco.conversas().expect("lê").is_empty(), "a lista voltou");
    assert!(amb.banco.contatos().expect("lê").is_empty(), "os contatos voltaram");
    assert!(amb.banco.mensagem(101).expect("lê").is_none(), "a mensagem voltou");
    assert_eq!(amb.cursor(), None, "o cursor voltou");
    assert_eq!(
        amb.pedidos("mensagens 50 0 80 0"),
        0,
        "a busca seguiu depois de a conta sair"
    );
    assert_eq!(avisos.try_recv(), Err(TryRecvError::Empty), "avisou da conta que saiu");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_cursor_fica_se_uma_conversa_nao_chegou_inteira_e_avanca_depois() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.rotas.sem_rede("mensagens 50 0 80 0");

    amb.sync.ressincronizar().await;
    assert_eq!(
        amb.cursor().as_deref(),
        Some(CURSOR_INICIAL),
        "senão a 50 sairia do /mensagens/novas sem ter vindo"
    );

    amb.rotas
        .json("mensagens 50 0 80 0", &lista(&[mensagem_json(200, 8, 50, false)]));
    amb.sync.ressincronizar().await;
    assert_eq!(amb.cursor().as_deref(), Some("2026-10-06T12:05:00.000Z"));
    assert!(amb.banco.mensagem(200).expect("banco").is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_cursor_nunca_volta() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.banco
        .gravar_estado(CURSOR_MENSAGENS, "2026-10-07T00:00:00.000Z")
        .expect("cursor");

    amb.sync.ressincronizar().await;

    assert_eq!(amb.cursor().as_deref(), Some("2026-10-07T00:00:00.000Z"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pagina_cheia_busca_a_seguinte() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.rotas.json(
        "mensagens/novas",
        r#"[{"conversa_id":42,"mensagem_id":200,"ate":"2026-10-06T12:00:00.123Z"}]"#,
    );
    // A referência (100) e mais 99: a página cheia.
    let primeira: Vec<String> = (100..200).map(|id| mensagem_json(id, 8, 42, false)).collect();
    amb.rotas.json("mensagens 42 100 0 100", &lista(&primeira));
    amb.rotas.json(
        "mensagens 42 199 0 100",
        &lista(&[mensagem_json(199, 8, 42, false), mensagem_json(200, 8, 42, false)]),
    );

    amb.sync.ressincronizar().await;

    assert_eq!(amb.pedidos("mensagens 42 100 0 100"), 1);
    assert_eq!(amb.pedidos("mensagens 42 199 0 100"), 1);
    assert_eq!(amb.pedidos("mensagens 42 200 0 100"), 0, "a segunda não veio cheia");
    assert_eq!(amb.banco.mensagens_da_conversa(42).expect("banco").len(), 101);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ressincronizar_de_novo_nao_duplica() {
    let amb = ambiente().await;
    amb.preparar_api();
    let tres = lista(&[
        mensagem_json(100, 8, 42, false),
        mensagem_json(101, EU, 42, false),
        mensagem_json(102, 8, 42, false),
    ]);
    amb.rotas.json("mensagens 42 100 0 100", &tres);
    // Da segunda vez, a referência (102) volta junto.
    amb.rotas
        .json("mensagens 42 102 0 100", &lista(&[mensagem_json(102, 8, 42, false)]));

    amb.sync.ressincronizar().await;
    amb.sync.ressincronizar().await;

    assert_eq!(amb.pedidos("mensagens 42 102 0 100"), 1);
    assert_eq!(amb.banco.mensagens_da_conversa(42).expect("banco").len(), 3);
    let conteudos = amb.banco.mensagem(102).expect("banco").expect("existe").conteudos;
    assert_eq!(conteudos.len(), 1, "o conteúdo é trocado, não somado");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn limpar_zera_o_que_fica_na_memoria() {
    let amb = ambiente().await;
    amb.preparar_api();
    amb.sync.ressincronizar().await;
    assert!(amb.sync.chamadas_pendentes().atual().is_some());

    amb.sync.limpar();

    assert_eq!(amb.sync.atividades().novas().atual(), 0);
    assert!(amb.sync.chamadas_pendentes().atual().is_none());
    assert!(amb.sync.presenca().presencas().atual().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_presenca_relida_troca_a_lista_e_guarda_a_minha() {
    let amb = ambiente().await;
    amb.preparar_api();
    let ativo = PresencaContato {
        estado: EstadoPresenca::Ativo,
        visto_em: None,
    };
    amb.sync.presenca().presencas().alterar(|mapa| {
        mapa.insert(EU, ativo);
        mapa.insert(99, ativo);
    });

    assert!(amb.sync.presenca().recarregar_online().await);
    let presencas = amb.sync.presenca().presencas().atual();
    assert_eq!(
        presencas.get(&EU),
        Some(&ativo),
        "a lista não traz a minha: fica a do socket"
    );
    assert!(!presencas.contains_key(&99), "quem não veio está offline");
    assert_eq!(presencas.len(), 3);

    amb.rotas.sem_rede("contatos/presenca");
    assert!(!amb.sync.presenca().recarregar_online().await);
    assert_eq!(
        amb.sync.presenca().presencas().atual(),
        presencas,
        "a falha não apaga o que havia"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_contador_das_atividades_fica_se_a_busca_falha() {
    let amb = ambiente().await;
    amb.preparar_api();
    assert!(amb.sync.atividades().atualizar_novas().await);
    assert_eq!(amb.sync.atividades().novas().atual(), 3);

    amb.rotas.sem_rede("atividades/novas");
    assert!(!amb.sync.atividades().atualizar_novas().await);
    assert_eq!(amb.sync.atividades().novas().atual(), 3);

    amb.rotas.json("atividades/novas", r#"{"quantidade":-2}"#);
    assert!(amb.sync.atividades().atualizar_novas().await);
    assert_eq!(amb.sync.atividades().novas().atual(), 0, "nunca negativo");
}

/// Os eventos do sistema (TODO 1.18): o desbloqueio com o socket aberto ressincroniza sem reabrir;
/// a volta da suspensão reabre, e a conexão nova ressincroniza; o bloqueio não busca nada. O resto
/// da tabela (sem o `SyncManager`) está no `tests/eventos_do_sistema.rs`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn desbloquear_e_retomar_ressincronizam() {
    let amb = ambiente().await;
    amb.preparar_para_eventos();
    amb.sync.iniciar();
    let _antes = amb.conectar().await;
    amb.esperar_ressincronizacao(1).await;
    let sistema = SistemaFalso::novo();
    let _tarefa = reagir_ao_sistema(
        &tokio::runtime::Handle::current(),
        sistema.assinar(),
        amb.nucleo.tempo_real().clone(),
        Some(amb.sync.clone()),
        None,
    );

    sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    amb.esperar_ressincronizacao(2).await;
    assert_eq!(amb.socket.pedidas(), 1, "o socket continua o mesmo");

    sistema.acontecer(EventoDoSistema::Retomou);
    let mut depois = amb.socket.proxima().await;
    assert_eq!(depois.texto().await, LOGIN);
    amb.esperar_ressincronizacao(3).await;

    sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    tokio::time::sleep(Duration::from_millis(300)).await;
    for rota in ROTAS_DA_RESSINCRONIZACAO {
        assert_eq!(amb.pedidos(rota), 3, "{rota}: uma por conexão e uma pelo desbloqueio");
    }
}

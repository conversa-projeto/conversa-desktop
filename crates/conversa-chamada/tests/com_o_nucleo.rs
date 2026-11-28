//! O gerenciador ligado ao núcleo de verdade (TODO 6.2, FC-700): o socket falso e o servidor HTTP
//! falso do `conversa-testes`, a mídia, o toque, os toasts e as janelas falsos. Nada vai ao
//! servidor de desenvolvimento, nada toca.
//! - as rotas da chamada saem como o contrato manda (doc 01 §9: método, caminho, corpo) e as
//!   respostas, no formato de lá, viram o modelo;
//! - o 51 do socket chega ao gerenciador (a fonte única dos 51–57), que busca os dados e toca;
//! - com a chamada, o socket fica aberto mesmo com a sessão bloqueada (regra D14, DSK-41); a
//!   chamada que acaba deixa a regra fechar;
//! - tocando, bloquear a sessão para o toque sem recusar (6.7; E1, o contorno da S44), e a regra
//!   fecha o socket;
//! - o "Sair da conta" e o 401 acabam com a chamada pelo `Encerramento`, sem REST, antes de o
//!   fim da sessão terminar.

use std::sync::Arc;
use std::time::Duration;

use conversa_chamada::falsos::{CapturaFalsa, Diario, JanelasFalsas, MidiaFalsa, ToastsFalsos, ToqueFalso};
use conversa_chamada::{
    AparelhosDaChamada, ChamadasRemotas, ChamadasRepositorio, EstadoChamada, FaseChamada, GerenciadorChamadas, Toque,
};
use conversa_dados::{ConfigDaConexao, ConfigDoNucleo, Nucleo};
use conversa_modelo::chamada::{StatusParticipante, TipoChamada};
use conversa_modelo::conexao::MotivoDoFechamento;
use conversa_modelo::sessao::Sessao;
use conversa_modelo::sistema::EventoDoSistema;
use conversa_modelo::{RelogioDoSistema, Segredo};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SistemaFalso, SocketFalso, fixtures,
    sincronizacao_vazia,
};
use tokio::sync::watch;

const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
const PRAZO: Duration = Duration::from_secs(5);
/// O *backoff* do socket: bem mais que o prazo de cada teste.
const BACKOFF: Duration = Duration::from_secs(60);
/// O bastante para algo que não devia acontecer aparecer.
const UM_TEMPO: Duration = Duration::from_millis(500);
const RECEBIDA_DO_BRUNO: &str = r#"{"tipo":51,"chamada_id":20,"usuario_id":8}"#;

/// As respostas do servidor falso: a ressincronização vazia, as rotas da chamada com as
/// *fixtures* do doc 01 §9, e o resto, 500.
fn servidor_da_chamada(r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
    let json = |nome: &str| Some(RespostaFalsa::json(200, &fixtures::ler(nome)));
    sincronizacao_vazia(r).or_else(|| match (r.metodo.as_str(), r.caminho()) {
        ("PUT", "/api/chamada/iniciar") | ("POST", "/api/chamada/chamar-novamente") => json("chamada-iniciada.json"),
        ("GET", "/api/chamada/dados") if r.parametro("id").as_deref() == Some("20") => json("chamada-recebida.json"),
        ("GET", "/api/chamada/dados") => json("chamada-iniciada.json"),
        ("POST", "/api/chamada/video") => Some(RespostaFalsa::json(200, "{}")),
        ("PUT", "/api/chamada/chat") => json("chamada-chat.json"),
        ("POST" | "PUT", caminho) if caminho.starts_with("/api/chamada/") => json("chamada-acao.json"),
        _ => Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)),
    })
}

struct Cena {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    sistema: Arc<SistemaFalso>,
    diario: Diario,
    toque: Arc<ToqueFalso>,
}

async fn montar() -> Cena {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(servidor_da_chamada);
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| BACKOFF,
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            conexao: ConfigDaConexao {
                atualizar_a_cada: Duration::from_millis(200),
                ..ConfigDaConexao::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());
    let diario = Diario::default();
    let toque = Arc::new(ToqueFalso::new(diario.clone()));
    Cena {
        http,
        socket,
        nucleo,
        sistema,
        diario,
        toque,
    }
}

/// O gerenciador do app sobre o núcleo da cena, com os aparelhos falsos.
fn gerenciador(cena: &Cena) -> GerenciadorChamadas {
    let janelas = Arc::new(JanelasFalsas::new(cena.diario.clone()));
    let g = GerenciadorChamadas::do_nucleo(
        &cena.nucleo,
        AparelhosDaChamada {
            midia: Arc::new(MidiaFalsa::new(cena.diario.clone())),
            toque: Arc::clone(&cena.toque) as _,
            toasts: Arc::new(ToastsFalsos::new(cena.diario.clone())),
            janelas: Arc::clone(&janelas) as _,
            captura: Arc::new(CapturaFalsa::new(cena.diario.clone())),
        },
        Arc::new(RelogioDoSistema),
    )
    .expect("o runtime da chamada");
    janelas.olhar(g.estado());
    g
}

/// Uma sessão da Ana (7), sem `exp`.
fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-da-sessao".to_string()),
        usuario_id: 7,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

async fn esperar_o_socket(nucleo: &Nucleo, esperado: EstadoConexao) {
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o socket não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

/// Abre a sessão: o socket liga com o token dela.
async fn na_conta(cena: &Cena) -> ConexaoFalsa {
    cena.nucleo.sessao().salvar(sessao()).await;
    let mut conexao = cena.socket.proxima().await;
    assert_eq!(conexao.texto().await, LOGIN);
    esperar_o_socket(&cena.nucleo, EstadoConexao::Conectado).await;
    conexao
}

/// O estado da chamada chega a cumprir `condicao` (o gerenciador roda na thread dele).
async fn esperar_que(
    estado: &mut watch::Receiver<EstadoChamada>,
    descricao: &str,
    condicao: impl Fn(&EstadoChamada) -> bool,
) {
    tokio::time::timeout(PRAZO, estado.wait_for(|e| condicao(e)))
        .await
        .unwrap_or_else(|_| panic!("a chamada não chegou a: {descricao}"))
        .expect("o gerenciador existe");
}

/// O Bruno (8) liga pelo socket, e toca. O gerenciador põe o estado e só depois manda o toque (o
/// `definir`, na thread dele): o toque também é esperado, senão o teste corre com ela (a cobertura,
/// mais lenta, pegou: junção da rodada 5, registro `2026-11-15-48`).
async fn tocando(cena: &Cena, g: &GerenciadorChamadas, conexao: &ConexaoFalsa) {
    let mut estado = g.estado();
    conexao.enviar(RECEBIDA_DO_BRUNO);
    esperar_que(&mut estado, "tocando", EstadoChamada::tocando).await;
    tokio::time::timeout(PRAZO, async {
        while cena.toque.tocando() != Some(Toque::Recebida) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("o toque da recebida não veio"));
}

fn corpo(requisicao: &RequisicaoRecebida) -> serde_json::Value {
    serde_json::from_str(requisicao.corpo_texto().expect("corpo em texto")).expect("corpo em JSON")
}

/// O corpo de cada `metodo caminho` que chegou, na ordem.
fn corpos(http: &ServidorHttpFalso, metodo: &str, caminho: &str) -> Vec<serde_json::Value> {
    http.recebidas_em(metodo, caminho).iter().map(corpo).collect()
}

#[tokio::test]
async fn as_rotas_da_chamada_seguem_o_contrato() {
    let cena = montar().await;
    let _conexao = na_conta(&cena).await;
    let rotas = ChamadasRepositorio::new(cena.nucleo.api().clone());

    let iniciada = rotas
        .iniciar(TipoChamada::Audio, vec![7, 8, 8], Some(42))
        .await
        .expect("iniciar");
    assert_eq!(iniciada.id, 10);
    assert_eq!(iniciada.tipo, TipoChamada::Audio);
    let status: Vec<_> = iniciada
        .participantes
        .iter()
        .map(|p| (p.usuario_id, p.status))
        .collect();
    assert_eq!(
        status,
        [(7, StatusParticipante::Entrou), (8, StatusParticipante::Pendente)]
    );
    assert_eq!(iniciada.participantes[1].nome, "Bruno Lima");
    assert_eq!(
        corpos(&cena.http, "PUT", "/api/chamada/iniciar"),
        [serde_json::json!({"tipo": 1, "conversa_id": 42, "usuarios": [{"id": 7}, {"id": 8}]})]
    );
    // Sem conversa (a ligação pelo histórico): o campo não vai.
    rotas
        .iniciar(TipoChamada::Video, vec![7, 8], Some(0))
        .await
        .expect("iniciar");
    assert_eq!(
        corpos(&cena.http, "PUT", "/api/chamada/iniciar")[1],
        serde_json::json!({"tipo": 2, "usuarios": [{"id": 7}, {"id": 8}]})
    );

    let recebida = rotas.dados(20).await.expect("dados");
    assert_eq!((recebida.id, recebida.criado_por), (20, Some(8)));
    assert_eq!(
        cena.http.recebidas_em("GET", "/api/chamada/dados")[0]
            .parametro("id")
            .as_deref(),
        Some("20")
    );

    rotas.entrar(20).await.expect("entrar");
    rotas.recusar(20, false).await.expect("recusar");
    rotas.recusar(21, true).await.expect("recusar");
    rotas.sair(20).await.expect("sair");
    rotas.cancelar(10).await.expect("cancelar");
    rotas.anunciar_video(20).await.expect("video");
    rotas.adicionar(20, 9).await.expect("adicionar");
    let de_novo = rotas.chamar_novamente(20, 9).await.expect("chamar de novo");
    assert_eq!(de_novo.id, 10);
    assert_eq!(rotas.chat(20).await, Ok(77));

    let id = |id: i64| vec![serde_json::json!({ "id": id })];
    assert_eq!(corpos(&cena.http, "POST", "/api/chamada/entrar"), id(20));
    assert_eq!(
        corpos(&cena.http, "POST", "/api/chamada/recusar"),
        [
            serde_json::json!({"id": 20}),
            serde_json::json!({"id": 21, "nao_atendeu": true})
        ]
    );
    assert_eq!(corpos(&cena.http, "POST", "/api/chamada/sair"), id(20));
    assert_eq!(corpos(&cena.http, "POST", "/api/chamada/cancelar"), id(10));
    assert_eq!(corpos(&cena.http, "POST", "/api/chamada/video"), id(20));
    assert_eq!(corpos(&cena.http, "PUT", "/api/chamada/chat"), id(20));
    assert_eq!(
        corpos(&cena.http, "PUT", "/api/chamada/usuario"),
        [serde_json::json!({"chamada_id": 20, "usuario_id": 9})]
    );
    assert_eq!(
        corpos(&cena.http, "POST", "/api/chamada/chamar-novamente"),
        [serde_json::json!({"chamada_id": 20, "usuario_id": 9})]
    );
    let com_token = cena
        .http
        .recebidas()
        .into_iter()
        .filter(|r| r.caminho().starts_with("/api/chamada/"))
        .all(|r| r.cabecalho("authorization") == Some("Bearer tok-da-sessao"));
    assert!(com_token, "toda rota da chamada vai com o token");
}

#[tokio::test]
async fn o_erro_da_rota_da_chamada_volta_classificado() {
    let cena = montar().await;
    let _conexao = na_conta(&cena).await;
    cena.http.despachar(|r| {
        sincronizacao_vazia(r).or_else(|| {
            Some(RespostaFalsa::json(
                403,
                r#"{"error":"Você não tem permissão para: fazer chamadas de áudio."}"#,
            ))
        })
    });
    let rotas = ChamadasRepositorio::new(cena.nucleo.api().clone());

    let erro = rotas
        .iniciar(TipoChamada::Audio, vec![7, 8], None)
        .await
        .expect_err("403");

    assert_eq!(
        erro.texto_do_servidor(),
        Some("Você não tem permissão para: fazer chamadas de áudio.")
    );
    assert!(matches!(erro, ErroApi::Servidor { status: 403, .. }));
}

#[tokio::test]
async fn o_51_do_socket_toca_e_o_recusar_vai_ao_servidor_uma_vez() {
    let cena = montar().await;
    let conexao = na_conta(&cena).await;
    let g = gerenciador(&cena);

    tocando(&cena, &g, &conexao).await;
    assert_eq!(g.atual().remetente_id, Some(8));
    // O 51 repetido do socket não busca os dados de novo.
    conexao.enviar(RECEBIDA_DO_BRUNO);
    tokio::time::sleep(UM_TEMPO).await;
    assert_eq!(cena.http.recebidas_em("GET", "/api/chamada/dados").len(), 1);

    g.recusar();
    g.recusar();
    let mut estado = g.estado();
    esperar_que(&mut estado, "inativo", |e| e.fase == FaseChamada::Inativo).await;
    tokio::time::sleep(UM_TEMPO).await;

    assert_eq!(
        corpos(&cena.http, "POST", "/api/chamada/recusar"),
        [serde_json::json!({"id": 20})]
    );
    assert_eq!(cena.toque.tocando(), None);
}

#[tokio::test]
async fn com_a_chamada_o_socket_fica_aberto_e_ao_acabar_a_regra_volta_a_valer() {
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;
    let g = gerenciador(&cena);
    tocando(&cena, &g, &conexao).await;
    // Atendida: a sessão bloqueada no meio da chamada não a derruba (tocando, pararia: 6.7).
    g.atender(false);
    let mut estado = g.estado();
    esperar_que(&mut estado, "ativa", |e| e.fase == FaseChamada::Ativa).await;

    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    tokio::time::sleep(UM_TEMPO).await;
    assert_eq!(cena.nucleo.tempo_real().estado(), EstadoConexao::Conectado);
    assert_eq!(cena.nucleo.conexao().fechado_pela_regra().atual(), None);
    assert_eq!(conexao.ja_chegados(), Vec::<String>::new(), "a conexão continua");
    assert_eq!(g.atual().fase, FaseChamada::Ativa);

    // O Bruno desligou (52): a chamada acaba, e a sessão bloqueada fecha o socket.
    conexao.enviar(r#"{"tipo":52,"chamada_id":20,"usuario_id":8}"#);
    esperar_que(&mut estado, "inativo", |e| e.fase == FaseChamada::Inativo).await;
    conexao.fim().await;
    esperar_o_socket(&cena.nucleo, EstadoConexao::Desconectado).await;
    let mut regra = cena.nucleo.conexao().fechado_pela_regra().assinar();
    tokio::time::timeout(
        PRAZO,
        regra.wait_for(|motivo| *motivo == Some(MotivoDoFechamento::SessaoBloqueada)),
    )
    .await
    .expect("a regra fecha pela sessão bloqueada")
    .expect("a conexão existe");
}

#[tokio::test]
async fn tocando_bloquear_a_sessao_para_o_toque_sem_recusar_e_a_regra_fecha_o_socket() {
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;
    let g = gerenciador(&cena);
    tocando(&cena, &g, &conexao).await;

    // A pessoa saiu do computador (6.7; E1, o contorno da S44): o celular decide.
    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    let mut estado = g.estado();
    esperar_que(&mut estado, "inativo", |e| e.fase == FaseChamada::Inativo).await;
    conexao.fim().await;
    esperar_o_socket(&cena.nucleo, EstadoConexao::Desconectado).await;
    tokio::time::sleep(UM_TEMPO).await;

    assert!(cena.http.recebidas_em("POST", "/api/chamada/recusar").is_empty());
    assert_eq!(cena.toque.tocando(), None);
    assert_eq!(cena.http.recebidas_em("GET", "/api/chamada/dados").len(), 1);
    assert_eq!(
        cena.nucleo.conexao().pessoa_longe().atual(),
        Some(MotivoDoFechamento::SessaoBloqueada)
    );
}

#[tokio::test]
async fn sair_da_conta_acaba_com_a_chamada_antes_de_voltar_e_sem_rest() {
    let cena = montar().await;
    let conexao = na_conta(&cena).await;
    let g = gerenciador(&cena);
    tocando(&cena, &g, &conexao).await;
    cena.diario.limpar();

    cena.nucleo.sair_da_conta().await;

    assert_eq!(
        g.atual(),
        EstadoChamada::default(),
        "acabou antes de o fim da sessão voltar"
    );
    assert_eq!(
        cena.diario.linhas(),
        [
            "midia: apagar_os_recursos",
            "midia: encerrar",
            "toque: parar",
            "toasts: fechar",
            "janelas: fechar (fase recebendo)",
        ]
    );
    tokio::time::sleep(UM_TEMPO).await;
    let acoes: Vec<String> = cena
        .http
        .recebidas()
        .iter()
        .filter(|r| r.caminho().starts_with("/api/chamada/") && r.metodo != "GET")
        .map(|r| format!("{} {}", r.metodo, r.caminho()))
        .collect();
    assert!(acoes.is_empty(), "nada vai ao servidor: {acoes:?}");
    // O 51 atrasado da mesma chamada não toca de novo (nem sem sessão).
    conexao.enviar(RECEBIDA_DO_BRUNO);
    tokio::time::sleep(UM_TEMPO).await;
    assert_eq!(g.atual().fase, FaseChamada::Inativo);
}

#[tokio::test]
async fn o_401_acaba_com_a_chamada_pelo_mesmo_caminho() {
    let cena = montar().await;
    let conexao = na_conta(&cena).await;
    let g = gerenciador(&cena);
    tocando(&cena, &g, &conexao).await;
    cena.http.despachar(|r| {
        (r.caminho() == "/api/usuario/permissoes")
            .then(|| RespostaFalsa::json(401, r#"{"error":"Token inválido ou expirado"}"#))
            .or_else(|| servidor_da_chamada(r))
    });

    let _ = cena.nucleo.api().minhas_permissoes().await;

    let mut estado = g.estado();
    esperar_que(&mut estado, "inativo", |e| e.fase == FaseChamada::Inativo).await;
    tokio::time::sleep(UM_TEMPO).await;
    assert!(cena.http.recebidas_em("POST", "/api/chamada/recusar").is_empty());
    assert_eq!(cena.toque.tocando(), None);
}

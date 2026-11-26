//! Testes da 7.19 e da 7.26 (`TODO.md`, FC-521, FC-525, MSG-21, ENV-24, ENV-27; ≈ K
//! `MensagensRepositorio.confirmarLeitura` e `pedirConfirmacao`; W `confirmarLeitura` e
//! `pedirConfirmacaoDepois`): o [`MensagensRepositorio::confirmar_leitura`] e o
//! [`MensagensRepositorio::pedir_confirmacao`], com o banco local e o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//! - o `POST /mensagem/confirmar` leva o `mensagem_id` e, aceito, a mensagem é relida: o banco fica
//!   com o `confirmou` do servidor;
//! - o 403 de quem não está na lista (S25) não muda nada e devolve o texto do servidor;
//! - o `POST /mensagem/pedir-confirmacao` leva a lista (ou nenhuma, para todos) e, aceito, a
//!   mensagem relida já pede a confirmação;
//! - a recusa do pedido (fora do prazo) não muda nada e devolve o texto do servidor.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, MensagensRepositorio, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::dto::ConfirmacaoDto;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const EU: i64 = 7;
/// A direta com o Bruno, da *fixture* da lista.
const CONVERSA: i64 = 42;
/// A do Bruno que me pede confirmação.
const DO_BRUNO: i64 = 600;
/// A minha, ainda sem pedido.
const MINHA: i64 = 601;
const PRAZO: Duration = Duration::from_secs(5);
const FORA_DA_LISTA: &str = "Você não está entre quem precisa confirmar a leitura desta mensagem.";
const FORA_DO_PRAZO: &str = "Só é possível pedir confirmação até 24 horas depois do envio.";

/// O que o servidor falso responde e o que ele já mudou.
#[derive(Default)]
struct Situacao {
    /// O `POST /mensagem/confirmar` recusa com o 403 (S25).
    recusar_confirmar: bool,
    /// O `POST /mensagem/pedir-confirmacao` recusa com o 400.
    recusar_pedir: bool,
    /// Eu já confirmei a do Bruno (a releitura volta com o `confirmou`).
    confirmei: bool,
    /// A minha já pede confirmação (a releitura volta com o objeto).
    pedi: bool,
}

struct Servidor {
    http: ServidorHttpFalso,
    situacao: Arc<Mutex<Situacao>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let situacao = Arc::new(Mutex::new(Situacao::default()));
        http.despachar({
            let situacao = Arc::clone(&situacao);
            move |r| {
                let mut s = situacao.lock().expect("situação");
                match (r.metodo.as_str(), r.caminho()) {
                    ("POST", "/api/mensagem/confirmar") => Some(if s.recusar_confirmar {
                        RespostaFalsa::json(403, &serde_json::json!({"error": FORA_DA_LISTA}).to_string())
                    } else {
                        s.confirmei = true;
                        RespostaFalsa::json(200, &serde_json::json!({"mensagem_id": DO_BRUNO}).to_string())
                    }),
                    ("POST", "/api/mensagem/pedir-confirmacao") => Some(if s.recusar_pedir {
                        RespostaFalsa::json(400, &serde_json::json!({"error": FORA_DO_PRAZO}).to_string())
                    } else {
                        s.pedi = true;
                        RespostaFalsa::json(200, &minha_confirmacao().to_string())
                    }),
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, &mensagens(&s).to_string())),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    _ => None,
                }
            }
        });
        Self { http, situacao }
    }

    fn mudar(&self, mudanca: impl FnOnce(&mut Situacao)) {
        mudanca(&mut self.situacao.lock().expect("situação"));
    }

    /// Os corpos que chegaram em `caminho`, na ordem.
    fn corpos(&self, caminho: &str) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("POST", caminho)
            .iter()
            .filter_map(|r| r.corpo_texto().and_then(|t| serde_json::from_str(t).ok()))
            .collect()
    }
}

/// A `confirmacao` da minha depois do pedido, como o servidor a calcula para mim (o autor).
fn minha_confirmacao() -> serde_json::Value {
    serde_json::json!({
        "total": 1, "confirmou": false, "pode_confirmar": false,
        "destinatarios": [{"usuario_id": 8, "nome": "Bruno Lima"}],
        "usuarios": []
    })
}

/// As duas, no formato do `GET /mensagens`, como estão agora no servidor falso.
fn mensagens(s: &Situacao) -> serde_json::Value {
    let mensagem = |id: i64, remetente_id: i64, remetente: &str| {
        serde_json::json!({
            "id": id,
            "remetente_id": remetente_id,
            "remetente": remetente,
            "conversa_id": CONVERSA,
            "inserida": "2026-11-24T13:00:00.000Z",
            "recebida": true,
            "visualizada": true,
            "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": "Leia, por favor."}],
        })
    };
    let confirmaram = if s.confirmei {
        serde_json::json!([{"usuario_id": EU, "nome": "Ana Souza", "avatar_url": null, "confirmada_em": "2026-11-24T13:05:00.000Z"}])
    } else {
        serde_json::json!([])
    };
    let mut do_bruno = mensagem(DO_BRUNO, 8, "Bruno");
    do_bruno["confirmacao"] = serde_json::json!({
        "total": 1,
        "confirmou": s.confirmei,
        "pode_confirmar": !s.confirmei,
        "destinatarios": [{"usuario_id": EU, "nome": "Ana Souza"}],
        "usuarios": confirmaram,
    });
    let mut minha = mensagem(MINHA, EU, "Ana");
    if s.pedi {
        minha["confirmacao"] = minha_confirmacao();
    }
    serde_json::json!([do_bruno, minha])
}

fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-7".to_string()),
        usuario_id: EU,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

async fn montar(servidor: &Servidor, banco: Arc<Banco>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(Arc::clone(&banco)),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo.sessao().salvar(sessao()).await;
    let mut atual = nucleo.usuario();
    tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
    nucleo
        .mensagens()
        .expect("com banco")
        .carregar_recentes(CONVERSA)
        .await
        .expect("as mensagens");
    nucleo
}

/// A confirmação da mensagem `id` no banco, como o servidor a mandou (`None`: sem pedido).
fn confirmacao_no_banco(banco: &Banco, id: i64) -> Option<ConfirmacaoDto> {
    banco
        .mensagem(id)
        .expect("o banco")
        .expect("a mensagem está no banco")
        .mensagem
        .confirmacao_json
        .map(|json| serde_json::from_str(&json).expect("o JSON da confirmação"))
}

fn repositorio(nucleo: &Nucleo) -> MensagensRepositorio {
    nucleo.mensagens().expect("com banco").clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn confirmar_manda_o_id_e_a_mensagem_relida_fica_confirmada() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let antes = confirmacao_no_banco(&banco, DO_BRUNO).expect("pede confirmação");
    assert!(antes.pode_confirmar && !antes.confirmou, "a minha vez de confirmar");

    repositorio(&nucleo)
        .confirmar_leitura(CONVERSA, DO_BRUNO)
        .await
        .expect("aceita");

    assert_eq!(
        servidor.corpos("/api/mensagem/confirmar"),
        [serde_json::json!({"mensagem_id": DO_BRUNO})]
    );
    let depois = confirmacao_no_banco(&banco, DO_BRUNO).expect("continua pedindo");
    assert!(depois.confirmou && !depois.pode_confirmar, "relida do servidor");
    assert_eq!(depois.usuarios.len(), 1, "eu, com a hora do servidor");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_403_de_quem_nao_esta_na_lista_nao_muda_nada_e_devolve_o_texto_do_servidor() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    servidor.mudar(|s| s.recusar_confirmar = true);
    let antes = confirmacao_no_banco(&banco, DO_BRUNO);

    let erro = repositorio(&nucleo)
        .confirmar_leitura(CONVERSA, DO_BRUNO)
        .await
        .expect_err("recusada");

    assert_eq!(erro.texto_do_servidor(), Some(FORA_DA_LISTA));
    assert_eq!(confirmacao_no_banco(&banco, DO_BRUNO), antes, "fica como estava");
    assert_eq!(
        servidor.corpos("/api/mensagem/confirmar").len(),
        1,
        "o POST não se repete"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pedir_depois_manda_a_lista_e_a_mensagem_relida_passa_a_pedir() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    assert_eq!(confirmacao_no_banco(&banco, MINHA), None, "ainda sem pedido");
    let mensagens = repositorio(&nucleo);

    mensagens
        .pedir_confirmacao(CONVERSA, MINHA, Some(vec![8]))
        .await
        .expect("aceito");

    let pedida = confirmacao_no_banco(&banco, MINHA).expect("passou a pedir");
    assert_eq!((pedida.total, pedida.usuarios.len()), (1, 0), "aguardando");
    // Sem a lista (todos os outros membros), o campo não vai.
    servidor.mudar(|s| s.pedi = false);
    mensagens
        .pedir_confirmacao(CONVERSA, MINHA, None)
        .await
        .expect("aceito");
    assert_eq!(
        servidor.corpos("/api/mensagem/pedir-confirmacao"),
        [
            serde_json::json!({"mensagem_id": MINHA, "usuarios": [8]}),
            serde_json::json!({"mensagem_id": MINHA}),
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_do_pedido_nao_muda_nada_e_devolve_o_texto_do_servidor() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    servidor.mudar(|s| s.recusar_pedir = true);

    let erro = repositorio(&nucleo)
        .pedir_confirmacao(CONVERSA, MINHA, None)
        .await
        .expect_err("recusado");

    assert_eq!(erro.texto_do_servidor(), Some(FORA_DO_PRAZO));
    assert_eq!(confirmacao_no_banco(&banco, MINHA), None, "continua sem pedido");
}

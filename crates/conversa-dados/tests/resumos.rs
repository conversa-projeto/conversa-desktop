//! Teste da 7.21 (`TODO.md`, FC-811, CON-14; doc 01 §13.5): o `ResumosRepositorio`, com os casos
//! do `ResumosRepositorioTest.kt` do Kotlin e os do desktop, com o banco em memória e um servidor
//! falso que responde como o `src/resumos.ts` (nada sai da máquina):
//! - o "Resumir" leva a conversa e o período, e o que volta fica guardado com a hora do pedido;
//! - o acompanhamento consulta pelo `id`, depois da pausa, até sair de `processando`, e cada
//!   consulta fica guardada com a hora do pedido (não a da consulta);
//! - o resumo perdido num reinício do servidor (404) vira o erro, com o texto do servidor, e fica
//!   guardado assim (a janela que abre de novo não espera por ele);
//! - a recusa do pedido (a IA desligada) não muda o guardado;
//! - cada conta vê o seu (a chave do web, `usuarioId:conversaId`); sem sessão, nada;
//! - o "Sair da conta" apaga os resumos (W2).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, MotivoDoFim, Nucleo, ResumosRepositorio};
use conversa_modelo::Segredo;
use conversa_modelo::resumo::{AssuntoResumo, PeriodoResumo, ResumoSalvo, StatusResumo};
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{RelogioControlado, RespostaFalsa, ServidorHttpFalso, sincronizacao_vazia};
use serde_json::{Value, json};
use time::macros::datetime;

const ANA: i64 = 7;
const BRUNO: i64 = 8;
const GRUPO: i64 = 42;
const PRAZO: Duration = Duration::from_secs(5);
/// A pausa entre as consultas, curta no teste (no app, 2 s).
const PAUSA: Duration = Duration::from_millis(100);
const PERDIDO: &str = "Resumo não encontrado (pode ter expirado). Peça de novo.";

fn sessao(usuario_id: i64) -> Sessao {
    Sessao {
        token: Segredo::new(format!("tok-{usuario_id}")),
        usuario_id,
        nome: "Conta de teste".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

fn resumo(status: &str, mensagens: i32, assuntos: Value, erro: &str) -> Value {
    json!({
        "id": "9b2e-r1", "conversa_id": GRUPO, "periodo": "7d", "status": status,
        "mensagens": mensagens, "assuntos": assuntos, "erro": erro,
    })
}

fn processando() -> Value {
    resumo("processando", 37, json!([]), "")
}

fn pronto() -> Value {
    resumo(
        "concluido",
        37,
        json!([
            {"titulo": "Orçamento", "resumo": "Bruno fecha até quinta.", "pendencias": ["Fechar orçamento"], "mensagens": [101, 105]},
            {"titulo": "Almoço", "resumo": "Ficou para sexta.", "pendencias": [], "mensagens": [110]},
        ]),
        "",
    )
}

/// O que o servidor falso responde: o `POST` e cada `GET`, na ordem (o último se repete).
struct Roteiro {
    pedir: (u16, Value),
    consultas: Vec<(u16, Value)>,
}

struct Cenario {
    servidor: ServidorHttpFalso,
    roteiro: Arc<Mutex<Roteiro>>,
    nucleo: Nucleo,
    banco: Arc<Banco>,
    relogio: RelogioControlado,
}

impl Cenario {
    /// O núcleo com o banco em memória e o relógio parado, sem sessão.
    async fn sem_sessao() -> Self {
        let servidor = ServidorHttpFalso::subir().await;
        let roteiro = Arc::new(Mutex::new(Roteiro {
            pedir: (200, processando()),
            consultas: vec![(200, processando()), (200, pronto())],
        }));
        servidor.despachar({
            let roteiro = Arc::clone(&roteiro);
            move |r| {
                if let Some(resposta) = sincronizacao_vazia(r) {
                    return Some(resposta);
                }
                let mut roteiro = roteiro.lock().expect("o roteiro");
                let (status, corpo) = match (r.metodo.as_str(), r.caminho()) {
                    ("POST", "/api/conversa/resumo") => roteiro.pedir.clone(),
                    ("GET", "/api/conversa/resumo") if roteiro.consultas.len() > 1 => roteiro.consultas.remove(0),
                    ("GET", "/api/conversa/resumo") => roteiro.consultas.first().cloned()?,
                    _ => return None,
                };
                Some(RespostaFalsa::json(status, &corpo.to_string()))
            }
        });
        let banco = Arc::new(Banco::em_memoria().expect("banco"));
        let relogio = RelogioControlado::em(datetime!(2026-11-24 13:05 UTC));
        let nucleo = Nucleo::montar(
            tokio::runtime::Handle::current(),
            ConfigDoNucleo {
                banco: Some(Arc::clone(&banco)),
                relogio: Some(Arc::new(relogio.clone())),
                http: ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                ..ConfigDoNucleo::default()
            },
        )
        .expect("núcleo");
        nucleo
            .servidor()
            .salvar(ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço"))
            .expect("servidor salvo");
        Self {
            servidor,
            roteiro,
            nucleo,
            banco,
            relogio,
        }
    }

    /// O mesmo, na conta da Ana.
    async fn na_conta() -> Self {
        let cenario = Self::sem_sessao().await;
        cenario.entrar(ANA).await;
        cenario
    }

    async fn entrar(&self, usuario_id: i64) {
        self.nucleo.sessao().salvar(sessao(usuario_id)).await;
        let mut usuario = self.nucleo.usuario();
        tokio::time::timeout(PRAZO, usuario.wait_for(|u| *u == Some(usuario_id)))
            .await
            .expect("o usuário da sessão")
            .expect("o estado existe");
    }

    fn roteiro(&self, pedir: (u16, Value), consultas: Vec<(u16, Value)>) {
        *self.roteiro.lock().expect("o roteiro") = Roteiro { pedir, consultas };
    }

    fn resumos(&self) -> &ResumosRepositorio {
        self.nucleo.resumos().expect("com o banco, há resumos")
    }

    /// Acompanha `salvo` até o fim e devolve o que foi publicado, com o instante de cada um.
    async fn acompanhar(&self, salvo: ResumoSalvo) -> Vec<(Instant, Result<ResumoSalvo, ErroApi>)> {
        let publicado = Arc::new(Mutex::new(Vec::new()));
        let guardar = Arc::clone(&publicado);
        tokio::time::timeout(
            PRAZO,
            self.resumos().acompanhar(salvo, PAUSA, move |r| {
                guardar.lock().expect("o publicado").push((Instant::now(), r));
            }),
        )
        .await
        .expect("o acompanhamento termina");
        std::mem::take(&mut *publicado.lock().expect("o publicado"))
    }

    fn pedidos(&self) -> Vec<Value> {
        self.servidor
            .recebidas_em("POST", "/api/conversa/resumo")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo"))
            .collect()
    }

    fn consultas(&self) -> Vec<String> {
        self.servidor
            .recebidas_em("GET", "/api/conversa/resumo")
            .iter()
            .map(|r| r.parametro("id").unwrap_or_default())
            .collect()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resumir_leva_a_conversa_e_o_periodo_e_guarda_com_a_hora_do_pedido() {
    let c = Cenario::na_conta().await;
    let salvo = c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await.expect("pedido");
    assert_eq!(c.pedidos(), [json!({"conversa_id": GRUPO, "periodo": "7d"})]);
    assert_eq!(salvo.resumo.id, "9b2e-r1");
    assert!(salvo.resumo.processando());
    assert_eq!(salvo.resumo.mensagens, 37);
    assert_eq!(salvo.gerado_em, datetime!(2026-11-24 13:05 UTC));
    assert_eq!(
        c.resumos().ler(GRUPO).await,
        Some(salvo),
        "o em andamento também fica guardado"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn acompanha_pelo_id_depois_da_pausa_ate_ficar_pronto_e_guarda_cada_consulta() {
    let c = Cenario::na_conta().await;
    let pedido = c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await.expect("pedido");
    // A consulta acontece depois: a hora guardada continua a do pedido.
    c.relogio.avancar(time::Duration::minutes(3));
    let inicio = Instant::now();
    let publicado = c.acompanhar(pedido).await;

    let status: Vec<StatusResumo> = publicado
        .iter()
        .map(|(_, r)| r.as_ref().expect("sem erro").resumo.status)
        .collect();
    assert_eq!(status, [StatusResumo::Processando, StatusResumo::Concluido]);
    assert_eq!(c.consultas(), ["9b2e-r1", "9b2e-r1"], "pelo id do resumo");
    assert!(publicado[0].0 - inicio >= PAUSA, "a primeira consulta espera a pausa");
    assert!(publicado[1].0 - publicado[0].0 >= PAUSA, "e a seguinte também");

    let guardado = c.resumos().ler(GRUPO).await.expect("guardado");
    assert_eq!(guardado.gerado_em, datetime!(2026-11-24 13:05 UTC));
    assert_eq!(guardado.resumo.periodo, PeriodoResumo::Dias7);
    assert_eq!(
        guardado.resumo.assuntos,
        [
            AssuntoResumo {
                titulo: "Orçamento".into(),
                resumo: "Bruno fecha até quinta.".into(),
                pendencias: vec!["Fechar orçamento".into()],
                mensagens: vec![101, 105],
            },
            AssuntoResumo {
                titulo: "Almoço".into(),
                resumo: "Ficou para sexta.".into(),
                pendencias: Vec::new(),
                mensagens: vec![110],
            },
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_pronto_na_hora_nao_e_consultado() {
    let c = Cenario::na_conta().await;
    // O período vazio volta concluído, sem chamar a IA.
    c.roteiro((200, resumo("concluido", 0, json!([]), "")), Vec::new());
    let salvo = c.resumos().pedir(GRUPO, PeriodoResumo::Horas24).await.expect("pedido");
    assert!(!salvo.resumo.processando());
    let publicado = c.acompanhar(salvo).await;
    assert!(publicado.is_empty());
    assert!(c.consultas().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_resumo_perdido_vira_erro_com_o_texto_do_servidor_e_fica_guardado() {
    let c = Cenario::na_conta().await;
    c.roteiro((200, processando()), vec![(404, json!({"error": PERDIDO}))]);
    let pedido = c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await.expect("pedido");
    let publicado = c.acompanhar(pedido).await;
    assert_eq!(publicado.len(), 1, "o erro encerra");
    let erro = publicado[0].1.as_ref().expect_err("o 404");
    assert_eq!(erro.texto_do_servidor(), Some(PERDIDO));

    let guardado = c.resumos().ler(GRUPO).await.expect("guardado");
    assert_eq!(guardado.resumo.status, StatusResumo::Erro);
    assert_eq!(guardado.resumo.erro, PERDIDO);
    assert_eq!(guardado.resumo.id, "9b2e-r1");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_da_ia_encerra_com_o_motivo() {
    let c = Cenario::na_conta().await;
    let motivo = "A IA não encontrou assuntos para resumir.";
    c.roteiro((200, processando()), vec![(200, resumo("erro", 37, json!([]), motivo))]);
    let pedido = c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await.expect("pedido");
    let publicado = c.acompanhar(pedido).await;
    let ultimo = publicado.last().and_then(|(_, r)| r.as_ref().ok()).expect("o último");
    assert_eq!(
        (ultimo.resumo.status, ultimo.resumo.erro.as_str()),
        (StatusResumo::Erro, motivo)
    );
    assert_eq!(c.consultas().len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_do_pedido_nao_muda_o_guardado() {
    let c = Cenario::na_conta().await;
    c.roteiro((200, pronto()), Vec::new());
    let antes = c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await.expect("pedido");
    c.roteiro((400, json!({"error": "A IA não está configurada."})), Vec::new());
    let erro = c
        .resumos()
        .pedir(GRUPO, PeriodoResumo::Dias30)
        .await
        .expect_err("recusado");
    assert_eq!(erro.texto_do_servidor(), Some("A IA não está configurada."));
    assert_eq!(c.resumos().ler(GRUPO).await, Some(antes));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cada_conta_ve_o_seu_e_sem_sessao_nada() {
    let c = Cenario::sem_sessao().await;
    c.roteiro((200, pronto()), Vec::new());
    // Sem sessão: o pedido vai (o servidor recusaria sem token), mas nada fica guardado.
    let _ = c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await;
    assert_eq!(c.resumos().ler(GRUPO).await, None);
    assert!(c.banco.resumo(ANA, GRUPO).expect("lê").is_none());

    c.entrar(ANA).await;
    c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await.expect("pedido");
    assert!(c.resumos().ler(GRUPO).await.is_some());
    c.entrar(BRUNO).await;
    assert_eq!(c.resumos().ler(GRUPO).await, None, "o da Ana não aparece ao Bruno");
    assert!(c.banco.resumo(ANA, GRUPO).expect("lê").is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_sair_da_conta_apaga_os_resumos() {
    let c = Cenario::na_conta().await;
    c.roteiro((200, pronto()), Vec::new());
    c.resumos().pedir(GRUPO, PeriodoResumo::Dias7).await.expect("pedido");
    assert!(c.banco.resumo(ANA, GRUPO).expect("lê").is_some());
    c.nucleo.sair_da_conta().await;
    assert_eq!(c.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Saiu));
    assert!(c.banco.resumo(ANA, GRUPO).expect("lê").is_none(), "o sair apagou");
    assert_eq!(c.resumos().ler(GRUPO).await, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_guardado_estragado_vale_nenhum() {
    let c = Cenario::na_conta().await;
    c.banco
        .salvar_resumo(&conversa_banco::ResumoEntidade {
            usuario_id: ANA,
            conversa_id: GRUPO,
            json: "{não é json".into(),
            gerado_em: datetime!(2026-11-24 13:05 UTC),
        })
        .expect("grava");
    assert_eq!(c.resumos().ler(GRUPO).await, None);
}

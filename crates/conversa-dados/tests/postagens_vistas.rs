//! Teste da 3.12 (`TODO.md`, FC-316, MSG-22 mínimo; ≈ K `MensagensRepositorio.visualizarPostagem`
//! e `MensagensTest`; W `BolhaPostagem.vue`): o [`MensagensRepositorio::visualizar_postagens`], com
//! o banco local e o servidor falso do `conversa-testes` (nada sai da máquina).
//! - a postagem com respostas não lidas vai uma vez (`POST /postagem/visualizar`), mesmo com a tela
//!   pedindo de novo enquanto ela está no ar; o contador desce pelo que o servidor marcou, só
//!   depois da resposta, e a postagem relida fica com as novas zeradas;
//! - uma resposta nova (outra resposta mais recente) vai de novo;
//! - a que falhou vai de novo no pedido seguinte;
//! - a resposta que chega depois de a conta sair não volta ao banco, e a conta seguinte pede de novo.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, MensagensRepositorio, Nucleo, PostagemAMostra};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O grupo "Projeto", da *fixture* da lista.
const GRUPO: i64 = 44;
/// A postagem do Bruno, com duas respostas (201 e 202), e a minha, com uma (301).
const DO_BRUNO: i64 = 200;
const MINHA: i64 = 300;
const PRAZO: Duration = Duration::from_secs(5);
/// A espera da resposta lenta: o bastante para o teste olhar antes dela.
const LENTA: Duration = Duration::from_millis(400);

/// O que o servidor falso guarda de cada postagem: as respostas (id, de quem) e as que eu não li.
#[derive(Default)]
struct Estado {
    respostas: HashMap<i64, Vec<(i64, i64)>>,
    nao_lidas: HashMap<i64, HashSet<i64>>,
    lento: bool,
    falhar: HashSet<i64>,
}

impl Estado {
    fn nova_resposta(&mut self, postagem: i64, resposta: i64, de: i64) {
        self.respostas.entry(postagem).or_default().push((resposta, de));
        if de != EU {
            self.nao_lidas.entry(postagem).or_default().insert(resposta);
        }
    }

    fn nao_lidas_de(&self, postagem: i64) -> usize {
        self.nao_lidas.get(&postagem).map_or(0, HashSet::len)
    }

    /// A postagem no formato do `GET /mensagens`, com o resumo dela (§10.15).
    fn postagem(&self, id: i64, de: i64) -> serde_json::Value {
        let respostas = self.respostas.get(&id).cloned().unwrap_or_default();
        let ultimas: Vec<serde_json::Value> = respostas
            .iter()
            .rev()
            .take(2)
            .rev()
            .map(|&(r, quem)| {
                let mut resposta = mensagem(r, quem);
                resposta["postagem_id"] = id.into();
                resposta
            })
            .collect();
        let mut postagem = mensagem(id, de);
        postagem["postagem"] = serde_json::json!({
            "titulo": "Aviso",
            "respostas": respostas.len(),
            "nao_lidas": self.nao_lidas_de(id),
            "ultimas": ultimas,
        });
        postagem
    }
}

/// O servidor falso: a lista da *fixture*, com as não lidas do grupo contadas das respostas, as
/// duas postagens do grupo e o `POST /postagem/visualizar`, que marca as respostas e pode demorar
/// ou falhar.
struct Servidor {
    http: ServidorHttpFalso,
    estado: Arc<Mutex<Estado>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mut inicial = Estado::default();
        inicial.nova_resposta(DO_BRUNO, 201, BRUNO);
        inicial.nova_resposta(DO_BRUNO, 202, BRUNO);
        inicial.nova_resposta(MINHA, 301, BRUNO);
        let estado = Arc::new(Mutex::new(inicial));
        http.despachar({
            let estado = Arc::clone(&estado);
            move |r| {
                let mut estado = estado.lock().unwrap_or_else(PoisonError::into_inner);
                match (r.metodo.as_str(), r.caminho()) {
                    ("POST", "/api/postagem/visualizar") => {
                        let corpo: serde_json::Value =
                            serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                        let id = corpo["postagem_id"].as_i64().unwrap_or_default();
                        if estado.falhar.contains(&id) {
                            return Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#));
                        }
                        let vistas = estado.nao_lidas.remove(&id).map_or(0, |n| n.len());
                        let resposta = RespostaFalsa::json(200, &format!(r#"{{"vistas":{vistas}}}"#));
                        Some(if estado.lento {
                            resposta.com_atraso(LENTA)
                        } else {
                            resposta
                        })
                    }
                    ("GET", "/api/mensagens") => {
                        let referencia = r.parametro("mensagemreferencia").and_then(|v| v.parse::<i64>().ok());
                        let lista = match referencia {
                            Some(id) if id > 0 => {
                                let de = if id == MINHA { EU } else { BRUNO };
                                vec![estado.postagem(id, de)]
                            }
                            _ => vec![
                                estado.postagem(DO_BRUNO, BRUNO),
                                estado.postagem(MINHA, EU),
                                mensagem(400, BRUNO),
                            ],
                        };
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("GET", "/api/conversas") => {
                        let nao_lidas = estado.nao_lidas_de(DO_BRUNO) + estado.nao_lidas_de(MINHA);
                        let mut lista: serde_json::Value =
                            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture");
                        for c in lista.as_array_mut().into_iter().flatten() {
                            if c["id"] == GRUPO {
                                c["mensagens_sem_visualizar"] = nao_lidas.into();
                            }
                        }
                        Some(RespostaFalsa::json(200, &lista.to_string()))
                    }
                    _ => None,
                }
            }
        });
        Self { http, estado }
    }

    fn mudar(&self, mudanca: impl FnOnce(&mut Estado)) {
        mudanca(&mut self.estado.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// As postagens que chegaram ao `POST /postagem/visualizar`, na ordem (as que falharam também).
    fn visualizadas(&self) -> Vec<i64> {
        self.http
            .recebidas_em("POST", "/api/postagem/visualizar")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                corpo["postagem_id"].as_i64().unwrap_or_default()
            })
            .collect()
    }
}

/// Uma mensagem de texto do grupo, vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": GRUPO,
        "inserida": format!("2026-11-13T14:00:{:02}.000Z", id % 60),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("texto {id}")}],
    })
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

/// O núcleo com o `banco`, sem tempo real.
fn montar(servidor: &Servidor, banco: Arc<Banco>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(banco),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo
}

/// Entra na conta, com a lista das conversas e as mensagens do grupo no banco.
async fn entrar(nucleo: &Nucleo) {
    nucleo.sessao().salvar(sessao()).await;
    let mut atual = nucleo.usuario();
    tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
    nucleo.conversas().atualizar().await.expect("a lista");
    nucleo
        .mensagens()
        .expect("com banco")
        .carregar_recentes(GRUPO)
        .await
        .expect("as mensagens");
}

fn nao_lidas(banco: &Banco) -> Option<i32> {
    banco.conversa(GRUPO).expect("conversa").map(|c| c.nao_lidas)
}

/// As postagens à mostra que a tela mandaria: as da lista do banco (a mesma da tela, por uma
/// observação nova, que lê o banco de agora) com respostas não lidas.
async fn a_mostra(mensagens: &MensagensRepositorio) -> Vec<PostagemAMostra> {
    let observacao = mensagens.observar(GRUPO);
    let mut lista = observacao.assinar();
    let lista = tokio::time::timeout(PRAZO, lista.wait_for(Option::is_some))
        .await
        .expect("a lista do banco")
        .expect("o estado existe")
        .clone()
        .unwrap_or_default();
    lista.iter().filter_map(PostagemAMostra::da).collect()
}

fn chave(postagem_id: i64, ultima_resposta: i64) -> PostagemAMostra {
    PostagemAMostra {
        postagem_id,
        ultima_resposta,
    }
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn visualizar(mensagens: &MensagensRepositorio, postagens: &[PostagemAMostra]) -> i32 {
    mensagens.visualizar_postagens(GRUPO, postagens.to_vec()).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cada_postagem_vai_uma_vez_e_o_contador_desce_pelo_que_o_servidor_marcou() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco));
    entrar(&nucleo).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();
    assert_eq!(nao_lidas(&banco), Some(3), "as três respostas contam na conversa");
    // A minha (a mais antiga) e a do Bruno: as respostas são de outros. Cada uma pela resposta mais
    // recente; a 400 não é postagem.
    assert_eq!(a_mostra(&mensagens).await, [chave(MINHA, 301), chave(DO_BRUNO, 202)]);

    // A tela pede, e pede de novo antes da resposta (a lenta): vai uma vez.
    servidor.mudar(|e| e.lento = true);
    let primeira = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { visualizar(&mensagens, &[chave(DO_BRUNO, 202)]).await }
    });
    esperar_que("o POST no ar", || servidor.visualizadas() == [DO_BRUNO]).await;
    assert_eq!(visualizar(&mensagens, &[chave(DO_BRUNO, 202)]).await, 0, "já está indo");
    assert_eq!(nao_lidas(&banco), Some(3), "antes da resposta, o contador fica");
    assert_eq!(primeira.await.expect("a tarefa"), 2, "as duas que o servidor marcou");
    assert_eq!(servidor.visualizadas(), [DO_BRUNO]);
    assert_eq!(nao_lidas(&banco), Some(1), "desce pelo que o servidor marcou");
    assert_eq!(
        a_mostra(&mensagens).await,
        [chave(MINHA, 301)],
        "a postagem relida, com as novas zeradas"
    );

    // De novo (a lista da tela ainda sem a mudança): nada vai.
    servidor.mudar(|e| e.lento = false);
    assert_eq!(visualizar(&mensagens, &[chave(DO_BRUNO, 202)]).await, 0);
    // A minha postagem, com a resposta do Bruno: vai, e o contador zera.
    assert_eq!(visualizar(&mensagens, &[chave(MINHA, 301)]).await, 1);
    assert_eq!(nao_lidas(&banco), Some(0));
    assert_eq!(servidor.visualizadas(), [DO_BRUNO, MINHA]);

    // Uma resposta nova na do Bruno (o WS 64 relê a postagem): a chave muda, e vai de novo.
    servidor.mudar(|e| e.nova_resposta(DO_BRUNO, 203, BRUNO));
    nucleo.conversas().atualizar().await.expect("a lista");
    mensagens.carregar_recentes(GRUPO).await.expect("as mensagens");
    assert_eq!(nao_lidas(&banco), Some(1));
    assert_eq!(a_mostra(&mensagens).await, [chave(DO_BRUNO, 203)]);
    assert_eq!(visualizar(&mensagens, &a_mostra(&mensagens).await).await, 1);
    assert_eq!(servidor.visualizadas(), [DO_BRUNO, MINHA, DO_BRUNO]);
    assert_eq!(nao_lidas(&banco), Some(0));
    assert!(a_mostra(&mensagens).await.is_empty());

    // A otimista ou sem id não vai.
    assert_eq!(visualizar(&mensagens, &[chave(0, 0), chave(-4, 0)]).await, 0);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(servidor.visualizadas(), [DO_BRUNO, MINHA, DO_BRUNO]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_que_falhou_vai_de_novo_e_a_conta_que_saiu_nao_grava() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco));
    entrar(&nucleo).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();

    // A minha falha: o contador fica, e no pedido seguinte ela vai de novo.
    servidor.mudar(|e| {
        e.falhar.insert(MINHA);
    });
    assert_eq!(visualizar(&mensagens, &[chave(MINHA, 301)]).await, 0);
    assert_eq!(nao_lidas(&banco), Some(3));
    servidor.mudar(|e| e.falhar.clear());
    assert_eq!(visualizar(&mensagens, &[chave(MINHA, 301)]).await, 1);
    assert_eq!(servidor.visualizadas(), [MINHA, MINHA]);
    assert_eq!(nao_lidas(&banco), Some(2));

    // A conta sai com a do Bruno no ar: a resposta não volta ao banco (que a saída apagou).
    servidor.mudar(|e| e.lento = true);
    let saindo = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { visualizar(&mensagens, &[chave(DO_BRUNO, 202)]).await }
    });
    esperar_que("o POST da do Bruno no ar", || servidor.visualizadas().len() == 3).await;
    nucleo.sair_da_conta().await;
    assert_eq!(saindo.await.expect("a tarefa"), 0, "a resposta de depois não grava");
    assert!(banco.mensagens_da_conversa(GRUPO).expect("chat").is_empty());

    // A conta seguinte (a mesma pessoa, de novo) pede de novo: o que foi pedido era da conta que
    // saiu. O servidor já tinha marcado: volta zero, e nada desce.
    servidor.mudar(|e| e.lento = false);
    entrar(&nucleo).await;
    assert_eq!(nao_lidas(&banco), Some(0));
    assert_eq!(visualizar(&mensagens, &[chave(DO_BRUNO, 202)]).await, 0);
    assert_eq!(servidor.visualizadas(), [MINHA, MINHA, DO_BRUNO, DO_BRUNO]);
}

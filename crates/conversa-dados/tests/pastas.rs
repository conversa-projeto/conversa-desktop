//! As pastas de mensagens (TODO 3.21, FC-223, CON-17; ≈ K `PastasRepositorioTest.kt`, os casos
//! da lista; W `stores/pastas.ts`): o `PastasRepositorio` do `SyncManager`, com o socket falso e um
//! servidor falso que guarda as pastas e responde como o `src/pastas.ts` do servidor (doc 01
//! §10.17): a ordem, os limites, o dono e as mensagens de erro.
//! - ler põe a lista em ordem (pelo nome, sem maiúsculas nem acentos, e pelo id);
//! - criar, renomear, mudar a cor, compartilhar e excluir mandam só o que muda e mudam a lista;
//! - a recusa do servidor traz o texto dele e não muda a lista;
//! - o WS 67 relê a lista da conversa lida, inteira, sem aplicar o que o aviso diz (S32), e não lê
//!   a que não foi lida; a ressincronização relê as lidas;
//! - o fim da sessão esquece as pastas, e a resposta pedida antes dele não volta.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, SyncManager};
use conversa_modelo::pasta::Pasta;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso};
use serde_json::{Value, json};

const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A direta com o Bruno.
const DIRETA: i64 = 42;
/// Outra direta, que o teste não abre.
const OUTRA_DIRETA: i64 = 44;
/// Um grupo: o servidor não aceita pastas nele.
const GRUPO: i64 = 43;
const PRAZO: Duration = Duration::from_secs(5);
const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
const ATRASO: Duration = Duration::from_millis(500);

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

#[derive(Default)]
struct Servidor {
    pastas: Vec<Guardada>,
    proximo_id: i64,
}

fn erro(status: u16, texto: &str) -> RespostaFalsa {
    RespostaFalsa::json(status, &json!({ "error": texto }).to_string())
}

impl Servidor {
    fn guardar(&mut self, conversa_id: i64, dono_id: i64, nome: &str, compartilhada: bool, mensagens: i32) -> i64 {
        self.proximo_id += 1;
        self.pastas.push(Guardada {
            id: self.proximo_id,
            conversa_id,
            dono_id,
            nome: nome.into(),
            cor: String::new(),
            compartilhada,
            mensagens,
        });
        self.proximo_id
    }

    /// As rotas das pastas, como o `src/pastas.ts` do servidor.
    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        let corpo: Value = r
            .corpo_texto()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or(Value::Null);
        let id_da_consulta = || r.parametro("id").and_then(|id| id.parse::<i64>().ok());
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/pastas") => {
                let conversa = r.parametro("conversa")?.parse::<i64>().ok()?;
                // De propósito fora da ordem: quem lê põe em ordem.
                let lista: Vec<Value> = self
                    .pastas
                    .iter()
                    .rev()
                    .filter(|p| p.conversa_id == conversa && p.visivel())
                    .map(Guardada::json)
                    .collect();
                RespostaFalsa::json(200, &Value::Array(lista).to_string())
            }
            ("PUT", "/api/pasta") => {
                let conversa = corpo["conversa_id"].as_i64()?;
                let nome = corpo["nome"].as_str()?.trim().to_owned();
                if conversa == GRUPO {
                    return Some(erro(400, "Pastas só existem nas conversas diretas."));
                }
                if nome.is_empty() {
                    return Some(erro(400, "Informe o nome da pasta."));
                }
                if nome.chars().count() > 60 {
                    return Some(erro(400, "O nome da pasta pode ter até 60 caracteres."));
                }
                let minhas = self
                    .pastas
                    .iter()
                    .filter(|p| p.conversa_id == conversa && p.dono_id == EU)
                    .count();
                if minhas >= 50 {
                    return Some(erro(400, "Cada pessoa pode ter até 50 pastas por conversa."));
                }
                let compartilhada = corpo["compartilhada"].as_bool().unwrap_or(false);
                let id = self.guardar(conversa, EU, &nome, compartilhada, 0);
                let nova = self.pastas.iter_mut().find(|p| p.id == id)?;
                nova.cor = corpo["cor"].as_str().unwrap_or_default().to_owned();
                RespostaFalsa::json(200, &nova.json().to_string())
            }
            ("PATCH", "/api/pasta") => {
                let id = corpo["id"].as_i64()?;
                let Some(pasta) = self.pastas.iter_mut().find(|p| p.id == id && p.visivel()) else {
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
                let id = id_da_consulta()?;
                let Some(pasta) = self.pastas.iter().find(|p| p.id == id && p.visivel()) else {
                    return Some(erro(404, "Pasta não encontrada!"));
                };
                if pasta.dono_id != EU {
                    return Some(erro(403, "Só quem criou a pasta pode mudá-la."));
                }
                self.pastas.retain(|p| p.id != id);
                RespostaFalsa::json(200, &json!({ "id": id }).to_string())
            }
            _ => return None,
        })
    }
}

struct Ambiente {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    servidor: Arc<Mutex<Servidor>>,
    /// A próxima lista vem atrasada.
    atrasar_a_lista: Arc<AtomicBool>,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    let servidor = Arc::new(Mutex::new(Servidor::default()));
    let atrasar_a_lista = Arc::new(AtomicBool::new(false));
    http.despachar({
        let servidor = Arc::clone(&servidor);
        let atrasar = Arc::clone(&atrasar_a_lista);
        move |r| {
            let resposta = servidor.lock().expect("servidor").responder(r);
            Some(match resposta {
                Some(resposta) if r.caminho() == "/api/pastas" && atrasar.swap(false, Ordering::SeqCst) => {
                    resposta.com_atraso(ATRASO)
                }
                Some(resposta) => resposta,
                // O resto da ressincronização.
                None => RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#),
            })
        }
    });
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal::default(),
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
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        Arc::new(Banco::em_memoria().expect("banco")),
        Arc::new(Estado::new(Some(EU))),
        ConfigSincronizacao::default(),
    );
    Ambiente {
        http,
        socket,
        nucleo,
        servidor,
        atrasar_a_lista,
        sync,
    }
}

impl Ambiente {
    fn nomes(&self, conversa_id: i64) -> Option<Vec<String>> {
        self.sync
            .pastas()
            .da_conversa(conversa_id)
            .map(|lista| lista.into_iter().map(|p| p.nome).collect())
    }

    fn pasta(&self, nome: &str) -> Pasta {
        self.sync
            .pastas()
            .da_conversa(DIRETA)
            .and_then(|lista| lista.into_iter().find(|p| p.nome == nome))
            .unwrap_or_else(|| panic!("a pasta {nome} não está na lista"))
    }

    fn leituras(&self, conversa_id: i64) -> usize {
        self.http
            .recebidas_em("GET", "/api/pastas")
            .iter()
            .filter(|r| r.parametro("conversa") == Some(conversa_id.to_string()))
            .count()
    }

    /// O último corpo que chegou à rota, como JSON.
    fn ultimo_corpo(&self, metodo: &str, caminho: &str) -> Value {
        let recebidas = self.http.recebidas_em(metodo, caminho);
        let ultima = recebidas.last().expect("a requisição chegou");
        serde_json::from_str(ultima.corpo_texto().expect("com corpo")).expect("JSON")
    }

    async fn ate_que(&self, o_que: &str, condicao: impl Fn(&Self) -> bool) {
        let inicio = Instant::now();
        while !condicao(self) {
            assert!(inicio.elapsed() < PRAZO, "não aconteceu: {o_que}");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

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

fn texto_do_erro(erro: &conversa_rede::ErroApi) -> &str {
    erro.texto_do_servidor().expect("o texto do servidor")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ler_criar_renomear_colorir_compartilhar_e_excluir_mudam_a_lista_em_ordem() {
    let amb = ambiente().await;
    {
        let mut s = amb.servidor.lock().expect("servidor");
        s.guardar(DIRETA, EU, "viagem", false, 3);
        s.guardar(DIRETA, BRUNO, "Água", true, 1);
        s.guardar(DIRETA, EU, "Contratos", false, 0);
        // A do Bruno que ele não compartilhou: não vem.
        s.guardar(DIRETA, BRUNO, "Segredo", false, 0);
    }
    let pastas = amb.sync.pastas();
    assert_eq!(amb.nomes(DIRETA), None, "a conversa ainda não foi lida");

    let lidas = pastas.carregar(DIRETA).await.expect("lê");
    let nomes: Vec<_> = lidas.iter().map(|p| p.nome.as_str()).collect();
    assert_eq!(nomes, ["Água", "Contratos", "viagem"]);
    assert_eq!(amb.nomes(DIRETA).expect("guardada"), nomes);
    let agua = amb.pasta("Água");
    assert!(agua.compartilhada && !agua.e_minha(EU) && agua.mensagens == 1);

    // Criar: o nome sem os espaços das pontas, sem cor e só minha.
    let nova = pastas.criar(DIRETA, "  Boletos ").await.expect("cria");
    assert_eq!(nova.nome, "Boletos");
    assert_eq!(
        amb.ultimo_corpo("PUT", "/api/pasta"),
        json!({ "conversa_id": DIRETA, "nome": "Boletos", "cor": "", "compartilhada": false })
    );
    assert_eq!(
        amb.nomes(DIRETA).expect("lista"),
        ["Água", "Boletos", "Contratos", "viagem"]
    );

    // Renomear volta à ordem; cada mudança manda só o que muda.
    let contratos = amb.pasta("Contratos");
    pastas.renomear(&contratos, " Zebra ").await.expect("renomeia");
    assert_eq!(
        amb.ultimo_corpo("PATCH", "/api/pasta"),
        json!({ "id": contratos.id, "nome": "Zebra" })
    );
    assert_eq!(
        amb.nomes(DIRETA).expect("lista"),
        ["Água", "Boletos", "viagem", "Zebra"]
    );
    let viagem = amb.pasta("viagem");
    let colorida = pastas.mudar_a_cor(&viagem, "#ef4444").await.expect("colore");
    assert_eq!(
        amb.ultimo_corpo("PATCH", "/api/pasta"),
        json!({ "id": viagem.id, "cor": "#ef4444" })
    );
    assert_eq!(
        (colorida.rgb(), amb.pasta("viagem").cor.as_str()),
        (Some(0xEF_44_44), "#ef4444")
    );
    pastas.compartilhar(&viagem, true).await.expect("compartilha");
    assert_eq!(
        amb.ultimo_corpo("PATCH", "/api/pasta"),
        json!({ "id": viagem.id, "compartilhada": true })
    );
    let viagem = amb.pasta("viagem");
    assert!(viagem.compartilhada && viagem.cor == "#ef4444" && viagem.mensagens == 3);
    pastas.mudar_a_cor(&viagem, "").await.expect("volta à cor do tema");
    assert_eq!(amb.pasta("viagem").rgb(), None);

    // Excluir: `DELETE /pasta?id=`, e a pasta sai da lista.
    pastas.excluir(&amb.pasta("Boletos")).await.expect("exclui");
    let exclusao = amb.http.recebidas_em("DELETE", "/api/pasta");
    assert_eq!(exclusao.len(), 1);
    assert_eq!(exclusao[0].parametro("id"), Some(nova.id.to_string()));
    assert_eq!(amb.nomes(DIRETA).expect("lista"), ["Água", "viagem", "Zebra"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_do_servidor_traz_o_texto_dele_e_nao_muda_a_lista() {
    let amb = ambiente().await;
    {
        let mut s = amb.servidor.lock().expect("servidor");
        s.guardar(DIRETA, BRUNO, "Do Bruno", true, 0);
        for n in 1..=49 {
            s.guardar(DIRETA, EU, &format!("Minha {n:02}"), false, 0);
        }
    }
    let pastas = amb.sync.pastas();
    pastas.carregar(DIRETA).await.expect("lê");
    let antes = amb.nomes(DIRETA).expect("lista");

    // A do Bruno: só ele muda e exclui.
    let do_bruno = amb.pasta("Do Bruno");
    let recusa = pastas.renomear(&do_bruno, "Minha agora").await.expect_err("recusa");
    assert_eq!(texto_do_erro(&recusa), "Só quem criou a pasta pode mudá-la.");
    let recusa = pastas.excluir(&do_bruno).await.expect_err("recusa");
    assert_eq!(texto_do_erro(&recusa), "Só quem criou a pasta pode mudá-la.");

    // O nome comprido e o grupo.
    let recusa = pastas.criar(DIRETA, &"x".repeat(61)).await.expect_err("recusa");
    assert_eq!(texto_do_erro(&recusa), "O nome da pasta pode ter até 60 caracteres.");
    let recusa = pastas.criar(GRUPO, "No grupo").await.expect_err("recusa");
    assert_eq!(texto_do_erro(&recusa), "Pastas só existem nas conversas diretas.");
    assert_eq!(amb.nomes(DIRETA).expect("lista"), antes, "nada mudou");

    // A 50ª minha entra; a 51ª não.
    pastas.criar(DIRETA, "Minha 50").await.expect("a 50ª");
    let recusa = pastas.criar(DIRETA, "Minha 51").await.expect_err("recusa");
    assert_eq!(
        texto_do_erro(&recusa),
        "Cada pessoa pode ter até 50 pastas por conversa."
    );
    assert_eq!(amb.nomes(DIRETA).expect("lista").len(), 51);

    // A que sumiu no servidor (o Bruno deixou de compartilhar): 404, e a próxima leitura a tira.
    amb.servidor.lock().expect("servidor").pastas[0].compartilhada = false;
    let recusa = pastas.renomear(&do_bruno, "Outra").await.expect_err("não enxergo mais");
    assert_eq!(texto_do_erro(&recusa), "Pasta não encontrada!");
    pastas.carregar(DIRETA).await.expect("lê");
    assert!(!amb.nomes(DIRETA).expect("lista").contains(&"Do Bruno".to_owned()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_67_rele_a_lista_inteira_so_da_conversa_lida_e_a_ressincronizacao_tambem() {
    let amb = ambiente().await;
    let agua = {
        let mut s = amb.servidor.lock().expect("servidor");
        s.guardar(OUTRA_DIRETA, EU, "Da outra", false, 0);
        s.guardar(DIRETA, EU, "Água", false, 2)
    };
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    let pastas = amb.sync.pastas();
    pastas.carregar(DIRETA).await.expect("lê");
    assert_eq!(amb.leituras(OUTRA_DIRETA), 0);

    // O Bruno compartilhou uma pasta nova: o 67 sem `mensagens` relê a lista.
    let antes = amb.leituras(DIRETA);
    amb.servidor
        .lock()
        .expect("servidor")
        .guardar(DIRETA, BRUNO, "Do Bruno", true, 0);
    conexao.enviar(&format!(r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":9}}"#));
    amb.ate_que("a pasta nova", |a| a.nomes(DIRETA).is_some_and(|n| n.len() == 2))
        .await;
    assert_eq!(amb.nomes(DIRETA).expect("lista"), ["Água", "Do Bruno"]);
    assert!(amb.leituras(DIRETA) > antes);

    // Pôr na pasta pelo outro aparelho: o 67 traz os ids, mas a lista vem inteira do servidor
    // (S32), com a contagem dele.
    amb.servidor.lock().expect("servidor").pastas[1].mensagens = 5;
    conexao.enviar(&format!(
        r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":{agua},"mensagens":[100,101,102],"acao":"incluir"}}"#
    ));
    amb.ate_que("a contagem do servidor", |a| a.pasta("Água").mensagens == 5)
        .await;

    // O aviso de uma conversa que não foi lida não lê nada.
    conexao.enviar(&format!(r#"{{"tipo":67,"conversa_id":{OUTRA_DIRETA},"pasta_id":1}}"#));
    // Um aviso da conversa lida depois dele, para saber que o anterior já passou.
    let antes = amb.leituras(DIRETA);
    conexao.enviar(&format!(r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":{agua}}}"#));
    amb.ate_que("a leitura do último aviso", |a| a.leituras(DIRETA) > antes)
        .await;
    assert_eq!(amb.leituras(OUTRA_DIRETA), 0, "a outra conversa não foi lida");
    assert_eq!(amb.nomes(OUTRA_DIRETA), None);

    // A pasta excluída no outro aparelho sai na releitura da reconexão (o 67 se perdeu).
    amb.servidor.lock().expect("servidor").pastas.retain(|p| p.id != agua);
    amb.sync.ressincronizar().await;
    assert_eq!(amb.nomes(DIRETA).expect("lista"), ["Do Bruno"]);
    assert_eq!(amb.leituras(OUTRA_DIRETA), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_fim_da_sessao_esquece_as_pastas_e_a_resposta_de_antes_nao_volta() {
    let amb = ambiente().await;
    amb.servidor
        .lock()
        .expect("servidor")
        .guardar(DIRETA, EU, "Contratos", false, 0);
    let pastas = amb.sync.pastas();
    pastas.carregar(DIRETA).await.expect("lê");
    assert!(amb.nomes(DIRETA).is_some());

    // A leitura atrasada sai antes do fim da sessão e chega depois dele.
    amb.atrasar_a_lista.store(true, Ordering::SeqCst);
    let atrasada = tokio::spawn({
        let sync = amb.sync.clone();
        async move { sync.pastas().carregar(DIRETA).await }
    });
    amb.ate_que("a leitura atrasada sair", |a| a.leituras(DIRETA) == 2)
        .await;
    amb.sync.limpar();
    assert_eq!(amb.nomes(DIRETA), None);
    let lida = atrasada.await.expect("a tarefa").expect("o servidor respondeu");
    assert_eq!(lida.len(), 1, "quem pediu recebe a lista");
    assert_eq!(amb.nomes(DIRETA), None, "a lista de antes não volta à memória");
}

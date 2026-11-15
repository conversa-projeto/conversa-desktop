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
//!
//! E as mensagens das pastas (TODO 3.22, FC-318, MSG-23, MSG-24; ≈ K `PastasRepositorioTest.kt`, os
//! casos das marcas), com as rotas `PUT`, `DELETE` e `GET /pasta/mensagens` no servidor falso:
//! - pôr e tirar vão de 500 em 500 (o `DELETE` com o corpo JSON), mudam as marcas no banco, releem
//!   a lista e avisam a pasta aberta;
//! - as mensagens da pasta vêm de 50 em 50, da mais antiga para a mais nova, com as ocultas;
//! - o WS 67 põe e tira as marcas; ler a lista e excluir tiram as das pastas que sumiram;
//! - a resposta que chega depois do "Sair da conta" não marca nada.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::{Banco, MensagemCompleta, MensagemEntidade};
use conversa_dados::{ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, SyncManager};
use conversa_modelo::pasta::Pasta;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso};
use serde_json::{Value, json};
use time::macros::datetime;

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
    /// As mensagens em cada pasta (`pasta_mensagem`): (pasta, mensagem).
    vinculos: Vec<(i64, i64)>,
    /// As ocultas (vêm com `excluida_em`).
    ocultas: Vec<i64>,
}

/// As mensagens da direta no servidor falso: as de 1 a 2000 (a data segue o id).
const MAIOR_DA_DIRETA: i64 = 2000;

/// A mensagem `id` como o `GET /pasta/mensagens` manda (`MensagemResposta`, doc 01 §10.2).
fn mensagem_json(id: i64, oculta: bool) -> Value {
    let mut m = json!({
        "id": id, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": DIRETA,
        "inserida": format!("2026-11-01T{:02}:{:02}:00.000Z", id / 60 % 24, id % 60),
        "recebida": true, "visualizada": true,
        "conteudos": [{"id": 10_000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
    });
    if oculta {
        m["excluida_em"] = json!("2026-11-02T00:00:00.000Z");
    }
    m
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
                self.vinculos.retain(|(p, _)| *p != id);
                RespostaFalsa::json(200, &json!({ "id": id }).to_string())
            }
            // Pôr e tirar: de 1 a 500 ids; pôr só aceita as da conversa da pasta, e tirar não
            // confere (só tira o que estava).
            (metodo @ ("PUT" | "DELETE"), "/api/pasta/mensagens") => {
                let pasta_id = corpo["pasta_id"].as_i64()?;
                let ids: Vec<i64> = corpo["mensagens"]
                    .as_array()?
                    .iter()
                    .filter_map(Value::as_i64)
                    .collect();
                if ids.is_empty() || ids.len() > 500 {
                    return Some(erro(400, "Informe de 1 a 500 mensagens."));
                }
                if !self.pastas.iter().any(|p| p.id == pasta_id && p.visivel()) {
                    return Some(erro(404, "Pasta não encontrada!"));
                }
                let resposta = if metodo == "PUT" {
                    if ids.iter().any(|id| !(1..=MAIOR_DA_DIRETA).contains(id)) {
                        return Some(erro(400, "Alguma das mensagens não é desta conversa."));
                    }
                    let mut incluidas = 0;
                    for id in ids {
                        if !self.vinculos.contains(&(pasta_id, id)) {
                            self.vinculos.push((pasta_id, id));
                            incluidas += 1;
                        }
                    }
                    json!({ "pasta_id": pasta_id, "incluidas": incluidas })
                } else {
                    let antes = self.vinculos.len();
                    self.vinculos.retain(|(p, m)| *p != pasta_id || !ids.contains(m));
                    json!({ "pasta_id": pasta_id, "tiradas": antes - self.vinculos.len() })
                };
                let quantas = self.vinculos.iter().filter(|(p, _)| *p == pasta_id).count();
                if let Some(pasta) = self.pastas.iter_mut().find(|p| p.id == pasta_id) {
                    pasta.mensagens = i32::try_from(quantas).ok()?;
                }
                RespostaFalsa::json(200, &resposta.to_string())
            }
            // As 50 mais recentes antes de `antes` (0: as últimas), da mais antiga para a mais
            // nova, com as ocultas.
            ("GET", "/api/pasta/mensagens") => {
                let pasta_id = id_da_consulta()?;
                let antes = r.parametro("antes").and_then(|a| a.parse::<i64>().ok()).unwrap_or(0);
                if !self.pastas.iter().any(|p| p.id == pasta_id && p.visivel()) {
                    return Some(erro(404, "Pasta não encontrada!"));
                }
                let mut ids: Vec<i64> = self
                    .vinculos
                    .iter()
                    .filter(|(p, m)| *p == pasta_id && (antes == 0 || *m < antes))
                    .map(|(_, m)| *m)
                    .collect();
                ids.sort_unstable();
                let pagina = &ids[ids.len().saturating_sub(50)..];
                let lista: Vec<Value> = pagina
                    .iter()
                    .map(|&id| mensagem_json(id, self.ocultas.contains(&id)))
                    .collect();
                RespostaFalsa::json(200, &Value::Array(lista).to_string())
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
    /// O próximo pôr ou tirar vem atrasado.
    atrasar_o_pedido: Arc<AtomicBool>,
    /// O banco do `SyncManager` (as marcas das mensagens).
    banco: Arc<Banco>,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    let servidor = Arc::new(Mutex::new(Servidor::default()));
    let atrasar_a_lista = Arc::new(AtomicBool::new(false));
    let atrasar_o_pedido = Arc::new(AtomicBool::new(false));
    http.despachar({
        let servidor = Arc::clone(&servidor);
        let atrasar = Arc::clone(&atrasar_a_lista);
        let atrasar_o_pedido = Arc::clone(&atrasar_o_pedido);
        move |r| {
            let resposta = servidor.lock().expect("servidor").responder(r);
            let pedido = r.caminho() == "/api/pasta/mensagens" && r.metodo != "GET";
            Some(match resposta {
                Some(resposta) if r.caminho() == "/api/pastas" && atrasar.swap(false, Ordering::SeqCst) => {
                    resposta.com_atraso(ATRASO)
                }
                Some(resposta) if pedido && atrasar_o_pedido.swap(false, Ordering::SeqCst) => {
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
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        Arc::clone(&banco),
        Arc::new(Estado::new(Some(EU))),
        ConfigSincronizacao::default(),
    );
    Ambiente {
        http,
        socket,
        nucleo,
        servidor,
        atrasar_a_lista,
        atrasar_o_pedido,
        banco,
        sync,
    }
}

/// A mensagem `id` da direta salva no banco, com as pastas `pastas`.
fn salva(id: i64, pastas: &[i64]) -> MensagemCompleta {
    let data = datetime!(2026-11-01 00:00 UTC) + time::Duration::minutes(id);
    MensagemCompleta {
        mensagem: MensagemEntidade {
            id,
            conversa_id: DIRETA,
            remetente_id: BRUNO,
            remetente: "Bruno".into(),
            inserida: data,
            visivel_em: None,
            excluida_em: None,
            data_efetiva: data,
            referencia_json: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            enviando: false,
            falhou: false,
            postagem_json: None,
            confirmacao_json: None,
            postagem_id: None,
            pastas: pastas.to_vec(),
        },
        conteudos: Vec::new(),
        reacoes: Vec::new(),
    }
}

impl Ambiente {
    /// As marcas da mensagem `id` no banco.
    fn marcas(&self, id: i64) -> Vec<i64> {
        self.banco
            .mensagem(id)
            .expect("o banco")
            .unwrap_or_else(|| panic!("a mensagem {id} não está no banco"))
            .mensagem
            .pastas
    }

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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn por_e_tirar_vao_de_500_em_500_mudam_as_marcas_releem_a_lista_e_avisam_a_pasta_aberta() {
    let amb = ambiente().await;
    let (trabalho, receitas) = {
        let mut s = amb.servidor.lock().expect("servidor");
        (
            s.guardar(DIRETA, EU, "Trabalho", false, 0),
            s.guardar(DIRETA, BRUNO, "Receitas", true, 0),
        )
    };
    amb.banco
        .salvar_completas(&[salva(100, &[]), salva(101, &[receitas]), salva(102, &[])])
        .expect("salvar");
    let pastas = amb.sync.pastas();
    pastas.carregar(DIRETA).await.expect("lê");
    let mut avisos = pastas.mensagens_mudaram().assinar();

    // Pôr: só as que já estão no servidor (id > 0), sem repetir, na ordem em que vieram.
    let pasta = amb.pasta("Trabalho");
    pastas.por(&pasta, &[102, -3, 101, 102]).await.expect("põe");
    assert_eq!(
        amb.ultimo_corpo("PUT", "/api/pasta/mensagens"),
        json!({ "pasta_id": trabalho, "mensagens": [102, 101] })
    );
    assert_eq!(amb.marcas(101), [trabalho, receitas], "em ordem");
    assert_eq!(amb.marcas(102), [trabalho]);
    assert!(amb.marcas(100).is_empty(), "a que não foi não muda");
    assert_eq!(
        amb.pasta("Trabalho").mensagens,
        2,
        "a lista relida traz o número do servidor"
    );
    assert_eq!(avisos.try_recv().ok(), Some(trabalho), "a pasta aberta relê");

    // A compartilhada do Bruno também recebe (os dois põem e tiram).
    pastas
        .por(&amb.pasta("Receitas"), &[100])
        .await
        .expect("põe na do Bruno");
    assert_eq!(amb.marcas(100), [receitas]);
    assert_eq!(avisos.try_recv().ok(), Some(receitas));

    // Muitas de uma vez: de 500 em 500.
    let muitas: Vec<i64> = (1..=1200).collect();
    pastas.por(&pasta, &muitas).await.expect("põe 1200");
    let pedidos = amb.http.recebidas_em("PUT", "/api/pasta/mensagens");
    let tamanhos: Vec<usize> = pedidos[pedidos.len() - 3..]
        .iter()
        .map(|r| {
            let corpo: Value = serde_json::from_str(r.corpo_texto().expect("corpo")).expect("JSON");
            corpo["mensagens"].as_array().expect("lista").len()
        })
        .collect();
    assert_eq!(tamanhos, [500, 500, 200]);
    assert_eq!(amb.pasta("Trabalho").mensagens, 1200);
    let _ = avisos.try_recv();

    // Tirar: o `DELETE` com o corpo JSON (S33), e a marca sai.
    pastas.tirar(&pasta, &[101, 101, 555]).await.expect("tira");
    assert_eq!(amb.http.recebidas_em("DELETE", "/api/pasta/mensagens").len(), 1);
    assert_eq!(
        amb.ultimo_corpo("DELETE", "/api/pasta/mensagens"),
        json!({ "pasta_id": trabalho, "mensagens": [101, 555] })
    );
    assert_eq!(amb.marcas(101), [receitas]);
    assert_eq!(amb.marcas(102), [trabalho], "a outra fica");
    assert_eq!(amb.pasta("Trabalho").mensagens, 1198, "a 555 também estava");
    assert_eq!(avisos.try_recv().ok(), Some(trabalho));

    // Nada para pôr ou tirar: nenhum pedido.
    pastas.por(&pasta, &[-1, 0]).await.expect("nada");
    pastas.tirar(&pasta, &[]).await.expect("nada");
    assert_eq!(amb.http.recebidas_em("PUT", "/api/pasta/mensagens").len(), 5);
    assert_eq!(amb.http.recebidas_em("DELETE", "/api/pasta/mensagens").len(), 1);

    // A recusa traz o texto do servidor, e as marcas não mudam.
    let recusa = pastas.por(&pasta, &[5000]).await.expect_err("de outra conversa");
    assert_eq!(texto_do_erro(&recusa), "Alguma das mensagens não é desta conversa.");
    assert_eq!(amb.marcas(102), [trabalho]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn as_mensagens_da_pasta_vem_de_50_em_50_da_mais_antiga_para_a_mais_nova_com_as_ocultas() {
    let amb = ambiente().await;
    let pasta_id = {
        let mut s = amb.servidor.lock().expect("servidor");
        let id = s.guardar(DIRETA, EU, "Trabalho", false, 55);
        s.vinculos.extend((1..=55).rev().map(|m| (id, m * 10)));
        s.ocultas.push(30);
        id
    };
    let pastas = amb.sync.pastas();

    // A primeira página: as 50 mais recentes, da mais antiga para a mais nova.
    let recentes = pastas.mensagens(pasta_id, 0).await.expect("lê");
    let ids: Vec<i64> = recentes.iter().map(|m| m.id).collect();
    assert_eq!(ids, (6..=55).map(|m| m * 10).collect::<Vec<_>>());
    let pedido = amb.http.recebidas_em("GET", "/api/pasta/mensagens");
    assert_eq!(pedido[0].parametro("id"), Some(pasta_id.to_string()));
    assert_eq!(pedido[0].parametro("antes"), Some("0".into()));

    // As anteriores à mais antiga carregada: as 5 primeiras, com a oculta (a tela a esconde).
    let anteriores = pastas.mensagens(pasta_id, 60).await.expect("lê as anteriores");
    let ids: Vec<i64> = anteriores.iter().map(|m| m.id).collect();
    assert_eq!(ids, [10, 20, 30, 40, 50]);
    assert!(anteriores[2].oculta() && !anteriores[1].oculta());
    assert_eq!(
        amb.http.recebidas_em("GET", "/api/pasta/mensagens")[1].parametro("antes"),
        Some("60".into())
    );
    // Não vão ao banco, e o `GET /mensagens` (que marca recebida) não sai.
    assert!(amb.banco.mensagem(10).expect("o banco").is_none());
    assert!(amb.http.recebidas_em("GET", "/api/mensagens").is_empty());

    // A pasta que não enxergo mais: o 404 com o texto do servidor.
    amb.servidor.lock().expect("servidor").pastas.clear();
    let recusa = pastas.mensagens(pasta_id, 0).await.expect_err("sumiu");
    assert_eq!(texto_do_erro(&recusa), "Pasta não encontrada!");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_67_poe_e_tira_as_marcas_e_ler_a_lista_e_excluir_tiram_as_das_pastas_que_sumiram() {
    let amb = ambiente().await;
    let (trabalho, receitas, segredo) = {
        let mut s = amb.servidor.lock().expect("servidor");
        (
            s.guardar(DIRETA, EU, "Trabalho", false, 0),
            s.guardar(DIRETA, BRUNO, "Receitas", true, 0),
            s.guardar(DIRETA, EU, "Segredo", false, 0),
        )
    };
    amb.banco
        .salvar_completas(&[salva(100, &[]), salva(101, &[segredo]), salva(102, &[receitas])])
        .expect("salvar");
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    let pastas = amb.sync.pastas();
    pastas.carregar(DIRETA).await.expect("lê");
    let mut avisos = pastas.mensagens_mudaram().assinar();

    // O web pôs na pasta: os ids validados pelo servidor (o que não está no banco não importa).
    conexao.enviar(&format!(
        r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":{trabalho},"mensagens":[100,101,999],"acao":"incluir"}}"#
    ));
    amb.ate_que("as marcas do incluir", |a| a.marcas(101) == [trabalho, segredo])
        .await;
    assert_eq!(amb.marcas(100), [trabalho]);
    assert_eq!(amb.marcas(102), [receitas]);
    let aviso = tokio::time::timeout(PRAZO, avisos.recv())
        .await
        .expect("avisa")
        .expect("o canal");
    assert_eq!(aviso, trabalho, "a pasta aberta relê");

    // O "tirar" repete o corpo como veio (S32): tirar a marca que não estava não muda nada.
    conexao.enviar(&format!(
        r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":{trabalho},"mensagens":[100,102,555],"acao":"tirar"}}"#
    ));
    amb.ate_que("a marca tirada", |a| a.marcas(100).is_empty()).await;
    assert_eq!(amb.marcas(102), [receitas], "a de outra pasta fica");
    assert_eq!(amb.marcas(101), [trabalho, segredo]);
    let aviso = tokio::time::timeout(PRAZO, avisos.recv())
        .await
        .expect("avisa")
        .expect("o canal");
    assert_eq!(aviso, trabalho);

    // A pasta criada ou alterada (sem `acao`): só a lista, e a pasta aberta não relê.
    let antes = amb.leituras(DIRETA);
    conexao.enviar(&format!(
        r#"{{"tipo":67,"conversa_id":{DIRETA},"pasta_id":{trabalho}}}"#
    ));
    amb.ate_que("a releitura", |a| a.leituras(DIRETA) > antes).await;
    assert!(avisos.try_recv().is_err(), "sem acao, a pasta aberta fica");

    // O Bruno deixou de compartilhar a dele: ler a lista tira a marca dela das mensagens.
    amb.servidor.lock().expect("servidor").pastas[1].compartilhada = false;
    pastas.carregar(DIRETA).await.expect("lê");
    assert!(amb.marcas(102).is_empty());
    assert_eq!(amb.marcas(101), [trabalho, segredo]);

    // Excluir a minha tira a marca dela, e a outra fica.
    pastas.excluir(&amb.pasta("Segredo")).await.expect("exclui");
    assert_eq!(amb.marcas(101), [trabalho]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_que_chega_depois_do_sair_da_conta_nao_marca_nada() {
    let amb = ambiente().await;
    amb.servidor
        .lock()
        .expect("servidor")
        .guardar(DIRETA, EU, "Trabalho", false, 0);
    amb.banco.salvar_completas(&[salva(100, &[])]).expect("salvar");
    let pastas = amb.sync.pastas();
    pastas.carregar(DIRETA).await.expect("lê");
    let pasta = amb.pasta("Trabalho");

    // O pôr sai, e a conta sai antes de a resposta chegar.
    amb.atrasar_o_pedido.store(true, Ordering::SeqCst);
    let atrasado = tokio::spawn({
        let sync = amb.sync.clone();
        async move { sync.pastas().por(&pasta, &[100]).await }
    });
    amb.ate_que("o pedido sair", |a| {
        a.http.recebidas_em("PUT", "/api/pasta/mensagens").len() == 1
    })
    .await;
    amb.banco.apagar_tudo().expect("apaga");
    amb.sync.limpar();
    // A outra conta já tem a mensagem 100 dela.
    amb.banco.salvar_completas(&[salva(100, &[])]).expect("salvar");
    atrasado.await.expect("a tarefa").expect("o servidor respondeu");
    assert!(amb.marcas(100).is_empty(), "a marca da conta de antes não entra");
    assert_eq!(amb.nomes(DIRETA), None, "a lista de antes não volta");
}

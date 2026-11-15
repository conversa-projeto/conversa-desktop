//! Os toasts de mensagem no núcleo (TODO 5.3 a 5.5 e 5.9; FC-603 a FC-605, FC-610; NOT-01 a NOT-03),
//! pelo caminho de verdade: o
//! socket falso conecta, a sincronização busca as mensagens novas no servidor falso (o
//! `/mensagens/novas` e depois o `GET /mensagens` de cada conversa), os avisos decidem e o toast
//! sai com a não lida de outra pessoa mais nova do banco. Nenhum toast de verdade: o teste lê os
//! [`AvisoDeToast`] que o app mostraria.
//!
//! - um toast por conversa, com o nome completo, o resumo e a hora; a mensagem nova troca o toast;
//! - a chave é o `mensagem_id`: o lote que repete a conversa sem mensagem nova à mostra não repete;
//! - a minha, a da conversa aberta com a janela focada e a da arquivada não têm toast;
//! - a foto de quem mandou vai no toast, do cache de anexos; a conversa aberta enquanto ela baixa
//!   não tem toast; a `avatar_url` do servidor com um caminho local (`local:`, `file:`) não vira
//!   arquivo: o ícone do app;
//! - com o socket fechado pela regra D14 (2.17), o toast vem pela atualização periódica;
//! - as ações (5.4, FC-604): "Marcar como lida" vê as não lidas de outras pessoas (um
//!   `POST /mensagem/visualizar` por mensagem) e fecha o toast; "Responder" vai pela fila de envio
//!   (o `PUT /mensagem`) e marca a conversa como lida;
//! - fecha (5.5, FC-605): ao zerar o contador (a leitura em outro aparelho, na lista recarregada,
//!   S43), ao arquivar, ao abrir a conversa e, todos, no fim da sessão (o "Sair da conta" e o 401),
//!   sem deixar sair o toast que estava a caminho;
//! - a resposta a uma postagem (5.9, FC-610, o WS 64): o toast da conversa com quem respondeu, menos
//!   a minha, a da conversa aberta e focada e a da arquivada.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{AvisoDeToast, CacheDeAnexos, ConfigDaConexao, ConfigDoNucleo, Nucleo};
use conversa_modelo::sistema::EventoDoSistema;
use conversa_modelo::toast::{CorpoDoToast, ResumoDoToast, ToastDeMensagem};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{RealtimeClient, ServerConfig};
use conversa_testes::{
    ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SistemaFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use time::macros::datetime;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(5);
/// Eu sou a 7 (a Ana do `login.json`); a 8 é o Bruno; a 9 não está nos contatos.
const BRUNO: i64 = 8;
const CARLA: i64 = 9;
/// O caminho dos objetos no "MinIO" falso.
const OBJETOS: &str = "/minio/usuario/2026-11-15/";

/// A 42 está arquivada; a 50 e a 51, não.
fn conversas_iniciais() -> String {
    r#"[
        {"id":42,"descricao":"Arquivada","tipo":2,"mensagem_id":105,"mensagens_sem_visualizar":1,"arquivada_em":"2026-11-10T09:00:00.000Z"},
        {"id":50,"descricao":"Equipe","tipo":2,"mensagem_id":200,"mensagens_sem_visualizar":1},
        {"id":51,"descricao":"Família","tipo":2,"mensagem_id":300,"mensagens_sem_visualizar":1}
    ]"#
    .to_string()
}

fn sha256(conteudo: &[u8]) -> String {
    Sha256::digest(conteudo).iter().map(|b| format!("{b:02x}")).collect()
}

/// O servidor falso: a lista, os contatos (o Bruno com foto), o
/// `/mensagens/novas` e as mensagens de cada conversa, a foto no "MinIO"; o resto, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    /// O `GET /conversas` de agora.
    conversas: Arc<Mutex<String>>,
    /// O status com que o `GET /conversas` falha (o 401 da sessão vencida).
    falha_da_lista: Arc<Mutex<Option<u16>>>,
    novas: Arc<Mutex<String>>,
    mensagens: Arc<Mutex<HashMap<String, String>>>,
    /// O identificador da foto do Bruno (o SHA-256 dela).
    foto: String,
    /// A demora da foto (o corpo dela só depois disto).
    atraso_da_foto: Arc<Mutex<Option<Duration>>>,
    /// O `GET /mensagem/status` de agora (o WS 3).
    status: Arc<Mutex<String>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let conversas = Arc::new(Mutex::new(conversas_iniciais()));
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens = Arc::new(Mutex::new(HashMap::new()));
        let atraso_da_foto: Arc<Mutex<Option<Duration>>> = Arc::new(Mutex::new(None));
        let falha_da_lista: Arc<Mutex<Option<u16>>> = Arc::new(Mutex::new(None));
        let status = Arc::new(Mutex::new("[]".to_string()));
        let png: &[u8] = b"\x89PNG\r\n\x1a\n a foto do Bruno";
        let foto = sha256(png);
        let contatos = format!(
            r#"[
                {{"id":7,"nome":"Ana Souza","login":"ana.souza"}},
                {{"id":8,"nome":"Bruno Lima","login":"bruno","avatar_url":"{}{OBJETOS}{foto}?X-Amz-Signature=s1"}}
            ]"#,
            http.url("")
        );
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            let foto = foto.clone();
            let atraso_da_foto = Arc::clone(&atraso_da_foto);
            let falha_da_lista = Arc::clone(&falha_da_lista);
            let status = Arc::clone(&status);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagem/status") => Some(RespostaFalsa::json(200, &status.lock().expect("status"))),
                ("GET", "/api/mensagens/novas") => Some(RespostaFalsa::json(200, &novas.lock().expect("novas"))),
                ("GET", "/api/mensagens") => {
                    let conversa = r.parametro("conversa").unwrap_or_default();
                    let lista = mensagens.lock().expect("mensagens").get(&conversa).cloned();
                    Some(RespostaFalsa::json(200, &lista.unwrap_or_else(|| "[]".to_string())))
                }
                ("GET", "/api/conversas") => Some(match *falha_da_lista.lock().expect("falha") {
                    Some(status) => RespostaFalsa::json(status, r#"{"error":"Token inválido ou expirado"}"#),
                    None => RespostaFalsa::json(200, &conversas.lock().expect("conversas")),
                }),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, &contatos)),
                ("POST", "/api/mensagem/visualizar") => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                ("PUT", "/api/mensagem") => {
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).unwrap_or_default();
                    let conversa = corpo["conversa_id"].as_i64().unwrap_or(0);
                    Some(RespostaFalsa::json(
                        200,
                        &format!(
                            r#"{{"id":900,"usuario_id":7,"conversa_id":{conversa},"inserida":"2026-11-15T12:40:00.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                        ),
                    ))
                }
                ("GET", caminho) if caminho.strip_prefix(OBJETOS) == Some(foto.as_str()) => {
                    let resposta = RespostaFalsa::com_corpo(200, "image/png", png.to_vec());
                    Some(match *atraso_da_foto.lock().expect("atraso") {
                        Some(atraso) => resposta.com_atraso(atraso),
                        None => resposta,
                    })
                }
                _ => sincronizacao_vazia(r),
            }
        });
        Self {
            http,
            conversas,
            falha_da_lista,
            novas,
            mensagens,
            foto,
            atraso_da_foto,
            status,
        }
    }

    /// Mensagens novas (`conversa`, `mensagem`, quem mandou, os conteúdos em JSON): o
    /// `/mensagens/novas` e as mensagens de cada conversa.
    fn chegou(&self, mensagens: &[(i64, i64, i64, &str)]) {
        let itens: Vec<String> = mensagens
            .iter()
            .map(|(conversa, mensagem, _, _)| {
                format!(r#"{{"conversa_id":{conversa},"mensagem_id":{mensagem},"ate":"2026-11-15T12:00:00.000Z"}}"#)
            })
            .collect();
        *self.novas.lock().expect("novas") = format!("[{}]", itens.join(","));
        let mut todas = self.mensagens.lock().expect("mensagens");
        for (conversa, mensagem, remetente, conteudos) in mensagens {
            let nome = match *remetente {
                7 => "Ana",
                BRUNO => "Bruno",
                _ => "Carla",
            };
            todas.insert(
                conversa.to_string(),
                format!(
                    r#"[{{"id":{mensagem},"remetente_id":{remetente},"remetente":"{nome}","conversa_id":{conversa},
                        "inserida":"2026-11-15T12:34:00.000Z","visualizada":false,"conteudos":{conteudos}}}]"#
                ),
            );
        }
    }

    /// A lista que o próximo `GET /conversas` devolve.
    fn trocar_a_lista(&self, lista: String) {
        *self.conversas.lock().expect("conversas") = lista;
    }

    /// Quantos `GET /mensagens` da conversa chegaram.
    fn buscas_de(&self, conversa: i64) -> usize {
        self.http
            .recebidas()
            .iter()
            .filter(|r| r.caminho() == "/api/mensagens" && r.parametro("conversa") == Some(conversa.to_string()))
            .count()
    }
}

/// Um texto como conteúdo.
fn texto(conteudo: &str) -> String {
    format!(r#"[{{"id":1,"ordem":1,"tipo":1,"conteudo":"{conteudo}"}}]"#)
}

struct Cena {
    nucleo: Nucleo,
    socket: Arc<SocketFalso>,
    conexao: ConexaoFalsa,
    toasts: broadcast::Receiver<AvisoDeToast>,
    sistema: Arc<SistemaFalso>,
    _pasta: TempDir,
}

/// O núcleo com o banco, o cache de anexos, o socket falso e os eventos do sistema falsos, já na
/// conta e com a lista; a atualização com o socket fechado a cada 200 ms.
async fn na_conta(servidor: &Servidor) -> Cena {
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let cache = Arc::new(CacheDeAnexos::abrir(pasta.path().join("cache"), 10 * 1024 * 1024).expect("cache"));
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_secs(60),
                ..ConfigTempoReal::default()
            },
            conexao: ConfigDaConexao {
                atualizar_a_cada: Duration::from_millis(200),
                ..ConfigDaConexao::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            cache_de_anexos: Some(cache),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());
    let toasts = nucleo.toasts().expect("os toasts, com o banco").assinar();
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    nucleo
        .autenticacao()
        .entrar("ana.souza", "senha-de-teste")
        .await
        .expect("login aceito");
    let mut conexao = socket.proxima().await;
    let _login_do_socket = conexao.texto().await;
    esperar_o_socket(nucleo.tempo_real(), EstadoConexao::Conectado).await;
    esperar_que("a lista", || nucleo.conversas().atuais().len() == 3).await;
    let contatos = nucleo.sincronizacao().expect("sincronização").contatos().clone();
    esperar_que("os contatos", || contatos.outros().len() == 1).await;
    Cena {
        nucleo,
        socket,
        conexao,
        toasts,
        sistema,
        _pasta: pasta,
    }
}

async fn esperar_o_socket(cliente: &RealtimeClient, esperado: EstadoConexao) {
    let mut estado = cliente.assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o socket não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn proximo(toasts: &mut broadcast::Receiver<AvisoDeToast>) -> AvisoDeToast {
    tokio::time::timeout(PRAZO, toasts.recv())
        .await
        .expect("um toast em 5 s")
        .expect("o canal dos toasts")
}

async fn mostrou(toasts: &mut broadcast::Receiver<AvisoDeToast>) -> ToastDeMensagem {
    match proximo(toasts).await {
        AvisoDeToast::Mostrar(toast) => toast,
        outro => panic!("esperava um toast, veio {outro:?}"),
    }
}

/// Nenhum toast, nem depois de um tempo (a regra roda logo depois do lote).
async fn nenhum(toasts: &mut broadcast::Receiver<AvisoDeToast>) {
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(toasts.try_recv(), Err(TryRecvError::Empty));
}

/// Manda o WS 2 (o gatilho das mensagens novas) e espera a busca da conversa.
async fn ws2_e_esperar(servidor: &Servidor, cena: &Cena, conversa: i64) {
    let antes = servidor.buscas_de(conversa);
    cena.conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar_que("a busca da conversa", || servidor.buscas_de(conversa) > antes).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn um_toast_por_conversa_com_o_nome_completo_o_resumo_e_a_hora() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    let imagem = r#"[{"id":2,"ordem":1,"tipo":2,"conteudo":"abc"}]"#;
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi @[Ana Souza](7)")), (51, 300, CARLA, imagem)]);
    ws2_e_esperar(&servidor, &cena, 51).await;

    let primeiro = mostrou(&mut cena.toasts).await;
    assert_eq!(primeiro.conversa_id, 50);
    assert_eq!(primeiro.mensagem_id, Some(200));
    // O nome completo do contato (a mensagem traz só o primeiro).
    assert_eq!(primeiro.titulo.as_deref(), Some("Bruno Lima"));
    assert_eq!(
        primeiro.corpo,
        CorpoDoToast::Mensagem(ResumoDoToast::Texto("oi @Ana Souza".into()))
    );
    assert_eq!(primeiro.quando, datetime!(2026-11-15 12:34 UTC));
    let segundo = mostrou(&mut cena.toasts).await;
    assert_eq!(segundo.conversa_id, 51);
    // Quem não está nos contatos: o nome que vem na mensagem.
    assert_eq!(segundo.titulo.as_deref(), Some("Carla"));
    assert_eq!(segundo.corpo, CorpoDoToast::Mensagem(ResumoDoToast::Imagem));
    nenhum(&mut cena.toasts).await;

    // A mensagem nova da 50 troca o toast dela (o mesmo `conversa_id`; o app troca pelo id).
    servidor.chegou(&[(50, 201, BRUNO, &texto("e aí?"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    let troca = mostrou(&mut cena.toasts).await;
    assert_eq!((troca.conversa_id, troca.mensagem_id), (50, Some(201)));
    assert_eq!(
        troca.corpo,
        CorpoDoToast::Mensagem(ResumoDoToast::Texto("e aí?".into()))
    );
    nenhum(&mut cena.toasts).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_chave_e_o_mensagem_id_e_a_mesma_mensagem_nao_repete_o_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    let mut avisos = cena.nucleo.avisos().assinar();
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    assert_eq!(mostrou(&mut cena.toasts).await.mensagem_id, Some(200));

    // Outro lote da 50, com uma mensagem nova que já chega apagada ("mensagem oculta"): a conversa
    // avisa de novo, mas a não lida mais nova à mostra ainda é a 200, que já teve toast.
    let apagada = r#"[{"id":201,"remetente_id":8,"remetente":"Bruno","conversa_id":50,
        "inserida":"2026-11-15T12:35:00.000Z","excluida_em":"2026-11-15T12:36:00.000Z",
        "visualizada":false,"conteudos":[{"id":3,"ordem":1,"tipo":1,"conteudo":"x"}]}]"#;
    *servidor.novas.lock().expect("novas") =
        r#"[{"conversa_id":50,"mensagem_id":201,"ate":"2026-11-15T12:36:00.000Z"}]"#.to_string();
    servidor
        .mensagens
        .lock()
        .expect("mensagens")
        .insert("50".into(), apagada.to_string());
    let _ = avisos.try_recv();
    ws2_e_esperar(&servidor, &cena, 50).await;
    let aviso = tokio::time::timeout(PRAZO, avisos.recv())
        .await
        .expect("o aviso do lote");
    assert_eq!(aviso.expect("canal"), conversa_dados::Aviso::Mostrar(vec![50]));
    nenhum(&mut cena.toasts).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_minha_a_da_conversa_aberta_e_focada_e_a_da_arquivada_nao_tem_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;

    // A minha (de outro aparelho).
    servidor.chegou(&[(51, 300, 7, &texto("de mim"))]);
    ws2_e_esperar(&servidor, &cena, 51).await;
    nenhum(&mut cena.toasts).await;

    // A da conversa aberta com a janela focada, e a da arquivada.
    cena.nucleo.avisos().definir_em_foco(Some(50));
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi")), (42, 106, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    nenhum(&mut cena.toasts).await;

    // A janela sem o foco: a mensagem seguinte da 50 tem toast.
    cena.nucleo.avisos().definir_em_foco(None);
    servidor.chegou(&[(50, 201, BRUNO, &texto("ainda aí?"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    assert_eq!(mostrou(&mut cena.toasts).await.mensagem_id, Some(201));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_foto_de_quem_mandou_vai_no_toast_pelo_cache() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    let toast = mostrou(&mut cena.toasts).await;
    let foto = toast.avatar.expect("a foto do Bruno");
    assert!(foto.is_file(), "a foto está no cache: {}", foto.display());
    assert!(foto.ends_with(&servidor.foto), "o arquivo do cache tem o identificador");
    assert_eq!(
        std::fs::read(&foto).expect("a foto se lê"),
        b"\x89PNG\r\n\x1a\n a foto do Bruno"
    );

    // Quem não tem foto (nem o grupo): o ícone do app.
    servidor.chegou(&[(51, 300, CARLA, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 51).await;
    assert_eq!(mostrou(&mut cena.toasts).await.avatar, None);
}

/// Os nomes dos arquivos dentro da `pasta`, em todas as subpastas.
fn arquivos_em(pasta: &std::path::Path) -> Vec<String> {
    let mut nomes = Vec::new();
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return nomes;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            nomes.extend(arquivos_em(&caminho));
        } else {
            nomes.push(entrada.file_name().to_string_lossy().into_owned());
        }
    }
    nomes
}

/// A junção da rodada 4 (o toast da 5.3 com o cache da 4.x): a foto do toast é sempre um arquivo
/// do cache de anexos, com o nome validado (`^[0-9a-f]{64}$`) e o conteúdo conferido pelo SHA-256,
/// baixado pelo HTTP. Uma `avatar_url` do servidor com o `local:` dos anexos a caminho (o prefixo
/// que só o app escreve), com o `file:` ou com a barra do Windows não vira caminho de arquivo: o
/// toast vai com o ícone do app, e o arquivo de fora nem é lido.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_foto_com_um_caminho_local_vindo_do_servidor_nao_entra_no_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    // Um arquivo fora do cache, com o nome igual ao SHA-256 do conteúdo (o que passaria na
    // validação do nome e na do conteúdo, se o app o lesse).
    let fora = cena._pasta.path().join("fora");
    std::fs::create_dir_all(&fora).expect("a pasta de fora");
    let conteudo: &[u8] = b"\x89PNG\r\n\x1a\n um arquivo de fora do cache";
    let identificador = sha256(conteudo);
    let arquivo = fora.join(&identificador);
    std::fs::write(&arquivo, conteudo).expect("o arquivo de fora");
    let com_barra = arquivo.display().to_string().replace('\\', "/");
    let com_barra_invertida = arquivo.display().to_string().replace('/', "\\");
    let casos = [
        (301, format!("local:{com_barra}")),
        (302, format!("file:///{com_barra}")),
        (303, format!("local:{com_barra_invertida}")),
    ];

    for (mensagem, avatar_url) in casos {
        servidor.trocar_a_lista(lista_com(51, "avatar_url", avatar_url.clone().into()));
        cena.nucleo.conversas().atualizar().await.expect("a lista");
        let na_lista = cena
            .nucleo
            .conversas()
            .atuais()
            .into_iter()
            .find(|c| c.id == 51)
            .and_then(|c| c.avatar_url)
            .map(|url| url.como_texto().to_owned());
        assert_eq!(
            na_lista.as_deref(),
            Some(avatar_url.as_str()),
            "a lista traz a foto do grupo"
        );
        // A Carla não está nos contatos: a foto seria a do grupo.
        servidor.chegou(&[(51, mensagem, CARLA, &texto("oi"))]);
        ws2_e_esperar(&servidor, &cena, 51).await;
        let toast = mostrou(&mut cena.toasts).await;
        assert_eq!(toast.mensagem_id, Some(mensagem));
        assert_eq!(toast.avatar, None, "{avatar_url}: o ícone do app");
    }

    assert_eq!(std::fs::read(&arquivo).expect("o arquivo de fora"), conteudo, "intacto");
    assert!(
        !arquivos_em(&cena._pasta.path().join("cache"))
            .iter()
            .any(|nome| nome.contains(&identificador)),
        "nada do arquivo de fora entrou no cache"
    );
    // E a foto do Bruno (do HTTP) continua indo, do cache.
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    let foto = mostrou(&mut cena.toasts).await.avatar.expect("a foto do Bruno");
    assert!(foto.starts_with(cena._pasta.path().join("cache")), "{}", foto.display());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn com_o_socket_fechado_pela_regra_d14_o_toast_vem_pela_atualizacao() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    // A sessão do Windows bloqueada fecha o socket (2.17): o WS 2 não chega mais.
    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    esperar_o_socket(cena.nucleo.tempo_real(), EstadoConexao::Desconectado).await;
    let antes = servidor.buscas_de(50);

    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    esperar_que("a busca da atualização", || servidor.buscas_de(50) > antes).await;
    let toast = mostrou(&mut cena.toasts).await;
    assert_eq!((toast.conversa_id, toast.mensagem_id), (50, Some(200)));
    // As buscas seguintes (a cada 200 ms) não repetem o toast.
    tokio::time::sleep(Duration::from_millis(500)).await;
    nenhum(&mut cena.toasts).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conversa_aberta_enquanto_a_foto_baixa_nao_tem_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    *servidor.atraso_da_foto.lock().expect("atraso") = Some(Duration::from_millis(800));
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    // A foto começou a baixar, e a pessoa abre a conversa (com a janela focada) antes de ela chegar.
    esperar_que("a foto pedida", || {
        servidor
            .http
            .recebidas()
            .iter()
            .any(|r| r.caminho().starts_with(OBJETOS))
    })
    .await;
    cena.nucleo.avisos().definir_em_foco(Some(50));
    tokio::time::sleep(Duration::from_millis(1000)).await;
    nenhum(&mut cena.toasts).await;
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn marcar_como_lida_pelo_toast_ve_as_nao_lidas_de_outros_e_fecha_o_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    assert_eq!(mostrou(&mut cena.toasts).await.mensagem_id, Some(200));
    // Mais uma do Bruno e uma minha (de outro aparelho), no mesmo toast.
    servidor.chegou(&[(50, 201, BRUNO, &texto("e aí?"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    assert_eq!(mostrou(&mut cena.toasts).await.mensagem_id, Some(201));
    servidor.chegou(&[(50, 202, 7, &texto("de mim"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    nenhum(&mut cena.toasts).await;

    let toasts = cena.nucleo.toasts().expect("os toasts").clone();
    assert_eq!(toasts.marcar_como_lida(50).await, 2, "as duas do Bruno");
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::Fechar(50));
    // Uma por mensagem (a rota marca uma só, S9); a minha fica de fora.
    let mut vistas = vistas_pedidas(&servidor);
    vistas.sort_unstable();
    assert_eq!(vistas, [(50, 200), (50, 201)]);
    // De novo: nada a marcar, e o toast já tinha fechado.
    assert_eq!(toasts.marcar_como_lida(50).await, 0);
    assert_eq!(vistas_pedidas(&servidor).len(), 2);
    nenhum(&mut cena.toasts).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn responder_pelo_toast_vai_pela_fila_de_envio_e_marca_a_conversa_como_lida() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    assert_eq!(mostrou(&mut cena.toasts).await.mensagem_id, Some(200));

    let toasts = cena.nucleo.toasts().expect("os toasts").clone();
    toasts.responder(50, "respondido pelo toast").await.expect("na fila");
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::Fechar(50));
    assert_eq!(vistas_pedidas(&servidor), [(50, 200)]);
    // A fila de envio (3.9) manda o PUT /mensagem com o texto.
    esperar_que("o PUT da resposta", || {
        servidor.http.recebidas_em("PUT", "/api/mensagem").iter().any(|r| {
            let corpo: serde_json::Value =
                serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
            corpo["conversa_id"] == 50 && corpo["conteudos"][0]["conteudo"] == "respondido pelo toast"
        })
    })
    .await;
    // O texto vazio não vai.
    assert!(toasts.responder(50, "   ").await.is_err());
}

/// A lista do começo com a `conversa` mudada (`campo` = `valor`).
fn lista_com(conversa: i64, campo: &str, valor: serde_json::Value) -> String {
    let mut lista: serde_json::Value = serde_json::from_str(&conversas_iniciais()).expect("a lista");
    for item in lista.as_array_mut().expect("uma lista") {
        if item["id"] == conversa {
            item[campo] = valor.clone();
        }
    }
    lista.to_string()
}

/// Os toasts da 50 (do Bruno) e da 51 (da Carla) na tela.
async fn dois_toasts(servidor: &Servidor, cena: &mut Cena) {
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi")), (51, 300, CARLA, &texto("oi"))]);
    ws2_e_esperar(servidor, cena, 51).await;
    let mut conversas = vec![
        mostrou(&mut cena.toasts).await.conversa_id,
        mostrou(&mut cena.toasts).await.conversa_id,
    ];
    conversas.sort_unstable();
    assert_eq!(conversas, [50, 51]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_toast_fecha_quando_a_conversa_e_lida_em_outro_aparelho() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    dois_toasts(&servidor, &mut cena).await;
    // Lida no celular: o servidor não avisa (S43), e a lista recarregada traz o contador zerado.
    servidor.trocar_a_lista(lista_com(50, "mensagens_sem_visualizar", 0.into()));
    cena.nucleo.conversas().atualizar().await.expect("a lista");
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::Fechar(50));
    // A 51 continua com o contador: o toast dela fica.
    nenhum(&mut cena.toasts).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_toast_fecha_ao_arquivar_e_ao_abrir_a_conversa() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    dois_toasts(&servidor, &mut cena).await;
    // Arquivada (aqui ou em outro aparelho): a lista diz.
    servidor.trocar_a_lista(lista_com(50, "arquivada_em", "2026-11-15T13:00:00.000Z".into()));
    cena.nucleo.conversas().atualizar().await.expect("a lista");
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::Fechar(50));
    nenhum(&mut cena.toasts).await;
    // A tela abre a 51 (pela lista, pelo toast ou pelo link): o toast dela sai.
    cena.nucleo.uso().definir_conversa_aberta(Some(51));
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::Fechar(51));
    nenhum(&mut cena.toasts).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sair_da_conta_fecha_todos_e_o_toast_a_caminho_nao_sai() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    servidor.chegou(&[(51, 300, CARLA, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 51).await;
    assert_eq!(mostrou(&mut cena.toasts).await.conversa_id, 51);
    // O toast da 50 fica a caminho, esperando a foto, quando a pessoa sai da conta.
    *servidor.atraso_da_foto.lock().expect("atraso") = Some(Duration::from_millis(800));
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    esperar_que("a foto pedida", || {
        servidor
            .http
            .recebidas()
            .iter()
            .any(|r| r.caminho().starts_with(OBJETOS))
    })
    .await;
    cena.nucleo.sair_da_conta().await;
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::FecharTodos);
    tokio::time::sleep(Duration::from_millis(1000)).await;
    nenhum(&mut cena.toasts).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_401_fecha_todos_os_toasts() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    dois_toasts(&servidor, &mut cena).await;
    *servidor.falha_da_lista.lock().expect("falha") = Some(401);
    assert!(cena.nucleo.conversas().atualizar().await.is_err());
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::FecharTodos);
    nenhum(&mut cena.toasts).await;
}

/// O fim da sessão fecha os toasts antes de acabar com ela (a junção da rodada 5: a ordem do
/// `Encerramento`) e, sem a sessão, nenhum sai; a conta que entra de novo volta a ter os toasts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn depois_do_sair_da_conta_a_conta_que_entra_de_novo_volta_a_ter_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    cena.nucleo.sair_da_conta().await;
    assert_eq!(proximo(&mut cena.toasts).await, AvisoDeToast::FecharTodos);

    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    cena.nucleo
        .autenticacao()
        .entrar("ana.souza", "senha-de-teste")
        .await
        .expect("login aceito de novo");
    let mut conexao = cena.socket.proxima().await;
    let _login_do_socket = conexao.texto().await;
    esperar_o_socket(cena.nucleo.tempo_real(), EstadoConexao::Conectado).await;
    esperar_que("a lista de novo", || cena.nucleo.conversas().atuais().len() == 3).await;
    cena.conexao = conexao;

    resposta_na_postagem(&cena, 50, BRUNO);
    assert_eq!(
        mostrou(&mut cena.toasts).await.conversa_id,
        50,
        "a conta nova tem toast"
    );
}

/// Sem a sessão, nenhum toast sai, nem o que chega antes de o usuário do núcleo sumir (ele só some
/// depois, pelo ciclo da sessão): o fim da sessão fecha os toasts antes de acabar com ela, e o que
/// chegasse no meio sairia com a conta já fora. Numa thread só (o `#[tokio::test]` padrão), a ordem
/// das tarefas é a da fila: a resposta a uma postagem chega antes de a sessão acabar, e o toast dela
/// roda antes do ciclo.
#[tokio::test]
async fn sem_a_sessao_nenhum_toast_sai_nem_o_que_chega_antes_de_o_usuario_sumir() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    let sincronizacao = cena.nucleo.sincronizacao().expect("sincronização").clone();
    sincronizacao
        .respostas_de_postagem()
        .enviar(conversa_dados::RespostaDePostagem {
            conversa_id: 50,
            postagem_id: 200,
            usuario_id: BRUNO,
        });
    cena.nucleo.sessao().encerrar(conversa_dados::MotivoDoFim::Saiu).await;
    nenhum(&mut cena.toasts).await;
}

/// A reação de outro aparelho (o WS 7, 7.3) e a mensagem que ficou oculta (o WS 3 com o
/// `excluida_em`, 7.5) só mudam a bolha: nem avisam (o som da 5.2 segue os avisos) nem dão toast.
/// O toast aberto da mensagem que ficou oculta fica, como a notificação do web (o `stores/chat.ts`
/// não fecha nada no WS 3).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reacao_e_a_oculta_pelo_ws_nao_avisam_nem_dao_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    servidor.chegou(&[(50, 200, BRUNO, &texto("oi"))]);
    ws2_e_esperar(&servidor, &cena, 50).await;
    assert_eq!(mostrou(&mut cena.toasts).await.conversa_id, 50);
    let mut avisos = cena.nucleo.avisos().assinar();

    // A reação do Bruno (o 7): a mensagem é relida, com a reação.
    let antes = servidor.buscas_de(50);
    cena.conexao
        .enviar(r#"{"tipo":7,"conversa_id":50,"mensagem_id":200,"usuario_id":8,"emoji":"👍","acao":"add"}"#);
    esperar_que("a releitura da reação", || servidor.buscas_de(50) > antes).await;
    // A oculta (o 3, com o `excluida_em` no status).
    *servidor.status.lock().expect("status") = r#"[{"conversa_id":50,"mensagem_id":200,"recebida":true,
        "visualizada":false,"reproduzida":false,"excluida_em":"2026-11-15T12:40:00.000Z"}]"#
        .to_string();
    cena.conexao.enviar(r#"{"tipo":3,"grupo":50,"mensagens":"200"}"#);
    esperar_que("o status pedido", || {
        servidor
            .http
            .recebidas()
            .iter()
            .any(|r| r.caminho() == "/api/mensagem/status")
    })
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    nenhum(&mut cena.toasts).await;
    assert!(
        matches!(avisos.try_recv(), Err(TryRecvError::Empty)),
        "nem aviso (nem som)"
    );
}

/// O WS 64: `quem` respondeu à postagem 200 da `conversa`.
fn resposta_na_postagem(cena: &Cena, conversa: i64, quem: i64) {
    cena.conexao.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":{conversa},"postagem_id":200,"usuario_id":{quem}}}"#
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_de_outra_pessoa_numa_postagem_tem_toast_com_o_nome_dela() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    resposta_na_postagem(&cena, 50, BRUNO);
    let toast = mostrou(&mut cena.toasts).await;
    assert_eq!((toast.conversa_id, toast.mensagem_id), (50, None));
    // O título é o grupo; o corpo, quem respondeu; sem foto (o ícone do app, como o web).
    assert_eq!(toast.titulo.as_deref(), Some("Equipe"));
    assert_eq!(
        toast.corpo,
        CorpoDoToast::RespostaDePostagem {
            nome: Some("Bruno Lima".into()),
            usuario_id: BRUNO
        }
    );
    assert_eq!(toast.avatar, None);
    // A hora é a da chegada (o WS 64 não traz a da resposta).
    let atraso = time::OffsetDateTime::now_utc() - toast.quando;
    assert!(
        atraso.abs() < time::Duration::minutes(1),
        "a hora de agora: {}",
        toast.quando
    );
    // Quem não está nos contatos vai sem o nome (o app diz "Usuário 9").
    resposta_na_postagem(&cena, 51, CARLA);
    let toast = mostrou(&mut cena.toasts).await;
    assert_eq!(toast.conversa_id, 51);
    assert_eq!(
        toast.corpo,
        CorpoDoToast::RespostaDePostagem {
            nome: None,
            usuario_id: CARLA
        }
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_minha_na_conversa_aberta_ou_na_arquivada_nao_tem_toast() {
    let servidor = Servidor::subir().await;
    let mut cena = na_conta(&servidor).await;
    // A minha (de outro aparelho).
    resposta_na_postagem(&cena, 50, 7);
    nenhum(&mut cena.toasts).await;
    // Na conversa aberta com a janela focada.
    cena.nucleo.avisos().definir_em_foco(Some(50));
    resposta_na_postagem(&cena, 50, BRUNO);
    nenhum(&mut cena.toasts).await;
    cena.nucleo.avisos().definir_em_foco(None);
    // Na arquivada.
    resposta_na_postagem(&cena, 42, BRUNO);
    nenhum(&mut cena.toasts).await;
    // A da outra conversa tem.
    resposta_na_postagem(&cena, 51, BRUNO);
    assert_eq!(mostrou(&mut cena.toasts).await.conversa_id, 51);
}

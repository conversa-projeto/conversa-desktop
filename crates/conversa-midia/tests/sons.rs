//! Os sons do app (TODO 5.2, FC-613, DSK-06, NOT-01) com a saída falsa (nenhum teste toca som):
//! - pelo caminho de verdade (o socket falso, a sincronização e os avisos do núcleo): um lote de três
//!   mensagens toca uma vez; com o mudo, nenhuma; o mudo fica nas preferências;
//! - a saída escolhida vai ao som, a vazia é a padrão, e o aviso que fecha não toca;
//! - o som de mensagem do web abre como MP3 (decodificado, sem tocar).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{Aviso, ConfigDoNucleo, Nucleo};
use conversa_midia::{AjustesDosSons, SaidaDeSom, SaidaFalsa, Som, Sons, abrir_fonte, medir_fonte};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::PreferenciasStore;
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use tokio::sync::broadcast;

const PRAZO: Duration = Duration::from_secs(5);
/// Três conversas que avisam (nenhuma arquivada).
const CONVERSAS: &str = r#"[
    {"id":50,"descricao":"Equipe","tipo":2,"mensagem_id":200,"mensagens_sem_visualizar":0},
    {"id":51,"descricao":"Família","tipo":2,"mensagem_id":300,"mensagens_sem_visualizar":0},
    {"id":52,"descricao":"Bruno","tipo":1,"mensagem_id":400,"mensagens_sem_visualizar":0}
]"#;

/// O servidor falso: o `/mensagens/novas` e as mensagens de cada conversa que o teste põe e a
/// lista de [`CONVERSAS`]; o resto da ressincronização, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    novas: Arc<Mutex<String>>,
    mensagens: Arc<Mutex<HashMap<String, String>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens = Arc::new(Mutex::new(HashMap::new()));
        http.despachar({
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens/novas") => Some(RespostaFalsa::json(200, &novas.lock().expect("novas"))),
                ("GET", "/api/mensagens") => {
                    let conversa = r.parametro("conversa").unwrap_or_default();
                    let lista = mensagens.lock().expect("mensagens").get(&conversa).cloned();
                    Some(RespostaFalsa::json(200, &lista.unwrap_or_else(|| "[]".to_string())))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, CONVERSAS)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, novas, mensagens }
    }

    /// Uma mensagem nova de outra pessoa (a 8) em cada conversa: `(conversa, mensagem)`.
    fn mensagem_nova_em(&self, conversas: &[(i64, i64)]) {
        let itens: Vec<String> = conversas
            .iter()
            .map(|(conversa, mensagem)| {
                format!(r#"{{"conversa_id":{conversa},"mensagem_id":{mensagem},"ate":"2026-11-15T12:00:00.000Z"}}"#)
            })
            .collect();
        *self.novas.lock().expect("novas") = format!("[{}]", itens.join(","));
        let mut mensagens = self.mensagens.lock().expect("mensagens");
        for (conversa, mensagem) in conversas {
            mensagens.insert(
                conversa.to_string(),
                format!(
                    r#"[{{"id":{mensagem},"remetente_id":8,"remetente":"Bruno","conversa_id":{conversa},
                        "inserida":"2026-11-15T12:00:00.000Z","visualizada":false,
                        "conteudos":[{{"id":{mensagem},"ordem":1,"tipo":1,"conteudo":"oi"}}]}}]"#
                ),
            );
        }
    }

    fn buscas_de(&self, conversa: i64) -> usize {
        self.http
            .recebidas()
            .iter()
            .filter(|r| r.caminho() == "/api/mensagens" && r.parametro("conversa") == Some(conversa.to_string()))
            .count()
    }
}

/// O núcleo com o banco na memória e o socket falso, na conta da *fixture*, com a lista.
async fn na_conta(servidor: &Servidor, socket: &Arc<SocketFalso>) -> (Nucleo, ConexaoFalsa) {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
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
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
        .await
        .expect("o socket conectou em 5 s")
        .expect("o cliente existe");
    esperar_que("a lista", || nucleo.conversas().atuais().len() == 3).await;
    (nucleo, conexao)
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn proximo(avisos: &mut broadcast::Receiver<Aviso>) -> Aviso {
    tokio::time::timeout(PRAZO, avisos.recv())
        .await
        .expect("um aviso em 5 s")
        .expect("o canal dos avisos")
}

/// Manda o WS 2 (o gatilho das mensagens novas) e espera a busca da `conversa`.
async fn ws2_e_esperar(servidor: &Servidor, conexao: &ConexaoFalsa, conversa: i64) {
    let antes = servidor.buscas_de(conversa);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar_que("a busca da conversa", || servidor.buscas_de(conversa) > antes).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn um_lote_de_tres_mensagens_toca_uma_vez_e_com_o_mudo_nenhuma() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let preferencias = Arc::new(PreferenciasStore::abrir(caminho.clone()).expect("preferências"));
    let servidor = Servidor::subir().await;
    let socket = SocketFalso::novo();
    let (nucleo, conexao) = na_conta(&servidor, &socket).await;
    let saida = SaidaFalsa::default();
    let sons = Sons::novo(Arc::new(saida.clone()), Some(Arc::clone(&preferencias)));
    assert_eq!(sons.ajustes(), AjustesDosSons::default(), "com som, na saída padrão");
    let tarefa = sons.iniciar(nucleo.rt(), nucleo.avisos().assinar());
    let mut avisos = nucleo.avisos().assinar();

    // Três mensagens, em três conversas, num lote: três avisos (o toast é de cada uma), um som.
    servidor.mensagem_nova_em(&[(50, 201), (51, 301), (52, 401)]);
    ws2_e_esperar(&servidor, &conexao, 52).await;
    assert_eq!(proximo(&mut avisos).await, Aviso::Mostrar(vec![50, 51, 52]));
    esperar_que("o som do lote", || saida.quantos() == 1).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(saida.tocados(), [(Som::Mensagem, None)], "um som só, na saída padrão");

    // Com o mudo: o lote avisa (o toast continua, em silêncio), e nenhum som.
    sons.definir_mudo(true).expect("mudo gravado");
    servidor.mensagem_nova_em(&[(50, 202), (51, 302), (52, 402)]);
    ws2_e_esperar(&servidor, &conexao, 52).await;
    assert_eq!(proximo(&mut avisos).await, Aviso::Mostrar(vec![50, 51, 52]));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(saida.quantos(), 1, "no mudo, nenhum som");

    // O mudo fica nas preferências: a próxima abertura do app continua muda.
    let reaberto = Arc::new(PreferenciasStore::abrir(caminho).expect("reabrir"));
    assert!(reaberto.ler().sons_mudos);
    let outra = SaidaFalsa::default();
    let sons_da_proxima = Sons::novo(Arc::new(outra.clone()), Some(reaberto));
    assert!(!sons_da_proxima.ao_avisar(&Aviso::Mostrar(vec![50])));
    assert_eq!(outra.quantos(), 0);

    // Sem o mudo, volta a tocar.
    sons.definir_mudo(false).expect("som de volta");
    servidor.mensagem_nova_em(&[(51, 303)]);
    ws2_e_esperar(&servidor, &conexao, 51).await;
    assert_eq!(proximo(&mut avisos).await, Aviso::Mostrar(vec![51]));
    esperar_que("o som de volta", || saida.quantos() == 2).await;
    tarefa.abort();
}

#[test]
fn a_saida_escolhida_vai_ao_som_e_o_aviso_que_fecha_nao_toca() {
    let pasta = tempfile::tempdir().expect("pasta");
    let preferencias = Arc::new(PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("abrir"));
    let saida = SaidaFalsa::default();
    let sons = Sons::novo(Arc::new(saida.clone()), Some(Arc::clone(&preferencias)));

    sons.definir_saida(Some("Fone de ouvido (Bluetooth)".into()))
        .expect("saída");
    assert_eq!(
        preferencias.ler().saida_dos_sons.as_deref(),
        Some("Fone de ouvido (Bluetooth)")
    );
    assert!(sons.ao_avisar(&Aviso::Mostrar(vec![50])));
    // O aviso que fecha (a conversa arquivada) e o lote sem conversa não tocam.
    assert!(!sons.ao_avisar(&Aviso::Fechar(50)));
    assert!(!sons.ao_avisar(&Aviso::Mostrar(Vec::new())));
    // A saída em branco é a padrão.
    sons.definir_saida(Some("  ".into())).expect("saída");
    assert_eq!(preferencias.ler().saida_dos_sons, None);
    assert!(sons.ao_avisar(&Aviso::Mostrar(vec![51, 52])));
    assert_eq!(
        saida.tocados(),
        [
            (Som::Mensagem, Some("Fone de ouvido (Bluetooth)".to_string())),
            (Som::Mensagem, None)
        ]
    );

    // Sem as preferências (a pasta que não abriu): o mudo e a saída valem nesta abertura.
    let na_memoria = SaidaFalsa::default();
    let sons = Sons::novo(Arc::new(na_memoria.clone()), None);
    sons.definir_saida(Some("Alto-falantes".into())).expect("saída");
    assert!(sons.ao_avisar(&Aviso::Mostrar(vec![50])));
    sons.definir_mudo(true).expect("mudo");
    assert!(!sons.ao_avisar(&Aviso::Mostrar(vec![50])));
    assert_eq!(
        na_memoria.tocados(),
        [(Som::Mensagem, Some("Alto-falantes".to_string()))]
    );
}

#[test]
fn o_som_de_mensagem_do_web_abre_como_mp3() {
    // O `notification.mp3` do web, nos recursos do app: o `SymphoniaSource` do Aylis o decodifica
    // (o MP3 vem com as *features* do symphonia do `aylis-media`), sem tocar.
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/assets/sons/notification.mp3"
    ))
    .expect("o som de mensagem nos recursos do app");
    let mut fonte = abrir_fonte(bytes, "mp3").expect("o MP3 abre");
    assert!(fonte.sample_rate() > 0 && fonte.channels() > 0);
    let dados = medir_fonte(fonte.as_mut()).expect("decodificou");
    let duracao = dados.duracao.expect("a duração");
    assert!((0.1..3.0).contains(&duracao), "um aviso curto: {duracao} s");
    assert!(
        dados
            .intensidade
            .is_some_and(|onda| onda.iter().any(|&barra| barra > 0)),
        "com som (não é silêncio)"
    );
    // O mesmo pela interface que o app usa (a falsa só guarda).
    let falsa = SaidaFalsa::default();
    falsa.tocar(Som::Mensagem, None);
    assert_eq!(falsa.quantos(), 1);
}

//! Teste da 7.30 (`TODO.md`, FC-523, ENV-25; doc 01 §13.6): o `SugestoesRepositorio`, com um
//! servidor falso que responde como o `src/sugestoes.ts` (nada sai da máquina):
//! - o pedido leva a conversa e o texto, e volta a continuação como veio (com o espaço do começo);
//! - a falha não é erro: a sugestão volta vazia;
//! - sem saber da IA do servidor, desligadas;
//! - a escolha da pessoa vale na hora, vai às preferências do computador e volta na abertura
//!   seguinte; sem nada guardado, ligada.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::PreferenciasStore;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, sincronizacao_vazia};
use serde_json::{Value, json};

const GRUPO: i64 = 42;
const PRAZO: Duration = Duration::from_secs(5);
const ROTA: &str = "/api/ia/sugestao";

async fn servidor(resposta: &Arc<Mutex<(u16, Value)>>) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let resposta = Arc::clone(resposta);
    http.despachar(move |r| {
        if r.metodo == "POST" && r.caminho() == ROTA {
            let (status, corpo) = resposta.lock().expect("a resposta").clone();
            return Some(RespostaFalsa::json(status, &corpo.to_string()));
        }
        sincronizacao_vazia(r)
    });
    http
}

fn preferencias(caminho: &Path) -> Arc<PreferenciasStore> {
    Arc::new(PreferenciasStore::abrir(caminho.to_path_buf()).expect("preferências"))
}

/// O núcleo ligado ao servidor falso, com a sessão de uma conta (a rota pede o token).
async fn nucleo(http: &ServidorHttpFalso, preferencias: Option<Arc<PreferenciasStore>>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias,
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
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-7"),
            usuario_id: 7,
            nome: "Conta de teste".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    nucleo
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_pedido_leva_a_conversa_e_o_texto_e_volta_a_continuacao() {
    let resposta = Arc::new(Mutex::new((200, json!({"sugestao": " aguardar até segunda."}))));
    let http = servidor(&resposta).await;
    let nucleo = nucleo(&http, None).await;
    let sugestao = nucleo.sugestoes().sugerir(GRUPO, "Ok, então vamos".into()).await;
    assert_eq!(sugestao, " aguardar até segunda.", "com o espaço do começo");
    let corpos: Vec<Value> = http
        .recebidas_em("POST", ROTA)
        .iter()
        .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo"))
        .collect();
    assert_eq!(corpos, [json!({"conversa_id": GRUPO, "texto": "Ok, então vamos"})]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_falha_nao_e_erro_e_a_sugestao_volta_vazia() {
    let resposta = Arc::new(Mutex::new((400, json!({"error": "A IA não está configurada."}))));
    let http = servidor(&resposta).await;
    let nucleo = nucleo(&http, None).await;
    assert_eq!(nucleo.sugestoes().sugerir(GRUPO, "Oi, tudo".into()).await, "");
    *resposta.lock().expect("a resposta") = (200, json!({"sugestao": null}));
    assert_eq!(nucleo.sugestoes().sugerir(GRUPO, "Oi, tudo".into()).await, "");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_saber_da_ia_do_servidor_ficam_desligadas() {
    let resposta = Arc::new(Mutex::new((200, json!({"sugestao": ""}))));
    let http = servidor(&resposta).await;
    let nucleo = nucleo(&http, None).await;
    assert!(
        nucleo.sugestoes().preferencia(),
        "sem nada guardado, a escolha é ligada"
    );
    assert!(!nucleo.sugestoes().disponivel());
    assert!(!nucleo.sugestoes().ligadas());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_escolha_vale_na_hora_e_volta_na_abertura_seguinte() {
    let resposta = Arc::new(Mutex::new((200, json!({"sugestao": ""}))));
    let http = servidor(&resposta).await;
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");

    let primeiro = nucleo(&http, Some(preferencias(&caminho))).await;
    assert!(primeiro.sugestoes().preferencia());
    primeiro.sugestoes().definir(false);
    assert!(!primeiro.sugestoes().preferencia(), "vale na hora");
    let inicio = Instant::now();
    while preferencias(&caminho).ler().sugestoes_ia {
        assert!(inicio.elapsed() < PRAZO, "a escolha vai ao disco");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    drop(primeiro);

    let segundo = nucleo(&http, Some(preferencias(&caminho))).await;
    assert!(!segundo.sugestoes().preferencia(), "a escolha voltou");
}

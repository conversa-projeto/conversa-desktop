//! As URLs assinadas e o cache dos anexos (TODO 4.5, FC-403, ANX-14; doc 01 §8.3; ≈ K
//! `AnexosRepositorioTest.kt`, as URLs, e o `ArquivosLocais.baixar`): o `DownloadsRepositorio` do
//! núcleo, com um servidor falso que faz o papel da API (`GET /anexo`) e do MinIO (`/storage/…`,
//! com o 403 da URL vencida).
//! - baixa para o cache com o SHA-256 conferido, e a URL assinada vai sem o token; o segundo pedido
//!   não vai à rede;
//! - a URL fica guardada até 1 min antes dos 600 s; a que veio por outro caminho também vale;
//! - a URL vencida é trocada por outra uma vez, e só uma;
//! - o identificador que não é `^[0-9a-f]{64}$` (o `..\..\x`) é recusado sem pedido e sem arquivo;
//! - o arquivo corrompido no download não entra no cache, nem a conexão que cai;
//! - o anexo que o servidor não tem e o app sem a pasta do cache.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_dados::{CacheDeAnexos, ConfigDoNucleo, ErroDownload, Nucleo};
use conversa_modelo::UrlAssinada;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig, Token};
use conversa_testes::{RelogioControlado, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use time::OffsetDateTime;
use time::macros::datetime;

const AGORA: OffsetDateTime = datetime!(2026-11-14 12:00:00 UTC);
const TOKEN: &str = "tok-dos-downloads";
/// Onde o servidor guarda os objetos (o caminho do bucket, doc 01 §8.2).
const OBJETOS: &str = "/storage/conversa/2026/11/14/";

fn sha256(conteudo: &[u8]) -> String {
    Sha256::digest(conteudo).iter().map(|b| format!("{b:02x}")).collect()
}

/// A API dos anexos e o MinIO, no servidor falso.
#[derive(Default)]
struct Armazenamento {
    /// `http://127.0.0.1:<porta>`.
    base: String,
    /// O que o MinIO entrega por identificador (pode não ser o conteúdo dele: o corrompido).
    objetos: HashMap<String, Vec<u8>>,
    /// Quantas URLs a API já assinou (a assinatura `s<n>`).
    assinadas: u32,
    /// As assinaturas que o MinIO recusa como vencidas.
    vencidas: HashSet<u32>,
    /// O MinIO recusa todas.
    todas_vencidas: bool,
    /// O MinIO fecha a conexão sem responder.
    cair: bool,
}

impl Armazenamento {
    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        if r.metodo != "GET" {
            return None;
        }
        if r.caminho() == "/api/anexo" {
            let identificador = r.parametro("identificador")?;
            if !self.objetos.contains_key(&identificador) {
                return Some(RespostaFalsa::json(404, r#"{"error":"Anexo não encontrado"}"#));
            }
            self.assinadas += 1;
            let url = format!(
                "{}{OBJETOS}{identificador}?X-Amz-Expires=600&X-Amz-Signature=s{}",
                self.base, self.assinadas
            );
            return Some(RespostaFalsa::json(200, &serde_json::json!({ "url": url }).to_string()));
        }
        let identificador = r.caminho().strip_prefix(OBJETOS)?;
        let assinatura: u32 = r.parametro("X-Amz-Signature")?.strip_prefix('s')?.parse().ok()?;
        if self.cair {
            return Some(RespostaFalsa::fechar_sem_responder());
        }
        if self.todas_vencidas || self.vencidas.contains(&assinatura) {
            let corpo = "<Error><Code>AccessDenied</Code><Message>Request has expired</Message></Error>";
            return Some(RespostaFalsa::com_corpo(
                403,
                "application/xml",
                corpo.as_bytes().to_vec(),
            ));
        }
        let objeto = self.objetos.get(identificador)?.clone();
        Some(RespostaFalsa::com_corpo(200, "application/octet-stream", objeto))
    }
}

struct Montagem {
    nucleo: Nucleo,
    servidor: ServidorHttpFalso,
    armazenamento: Arc<Mutex<Armazenamento>>,
    relogio: RelogioControlado,
    /// A pasta temporária do teste; o cache fica em `cache/` dentro dela.
    pasta: TempDir,
}

impl Montagem {
    fn armazenamento(&self) -> MutexGuard<'_, Armazenamento> {
        self.armazenamento.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Guarda `conteudo` no servidor e devolve o identificador dele.
    fn publicar(&self, conteudo: &[u8]) -> String {
        let identificador = sha256(conteudo);
        self.armazenamento()
            .objetos
            .insert(identificador.clone(), conteudo.to_vec());
        identificador
    }

    fn cache(&self) -> PathBuf {
        self.pasta.path().join("cache")
    }

    fn pedidos_da_url(&self) -> Vec<RequisicaoRecebida> {
        self.servidor.recebidas_em("GET", "/api/anexo")
    }

    fn downloads_no_armazenamento(&self) -> Vec<RequisicaoRecebida> {
        self.servidor
            .recebidas()
            .into_iter()
            .filter(|r| r.caminho().starts_with(OBJETOS))
            .collect()
    }
}

/// Os nomes na pasta, em ordem.
fn arquivos(pasta: &Path) -> Vec<String> {
    let mut nomes: Vec<String> = std::fs::read_dir(pasta)
        .expect("a pasta se lê")
        .map(|e| e.expect("entrada").file_name().to_string_lossy().into_owned())
        .collect();
    nomes.sort();
    nomes
}

async fn montar_com(com_cache: bool) -> Montagem {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let armazenamento = Arc::new(Mutex::new(Armazenamento {
        base: servidor.url(""),
        ..Armazenamento::default()
    }));
    {
        let armazenamento = Arc::clone(&armazenamento);
        servidor.despachar(move |r| {
            armazenamento
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .responder(r)
        });
    }
    let cache = com_cache.then(|| Arc::new(CacheDeAnexos::abrir(pasta.path().join("cache")).expect("cache")));
    let relogio = RelogioControlado::em(AGORA);
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            cache_de_anexos: cache,
            relogio: Some(Arc::new(relogio.clone())),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor salvo");
    nucleo.definir_token(Some(Token::new(TOKEN)));
    Montagem {
        nucleo,
        servidor,
        armazenamento,
        relogio,
        pasta,
    }
}

async fn montar() -> Montagem {
    montar_com(true).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn baixa_para_o_cache_com_o_sha256_conferido_e_sem_o_token_na_url_assinada() {
    let m = montar().await;
    let conteudo = b"o PDF do relatorio, byte a byte".repeat(5000);
    let identificador = m.publicar(&conteudo);

    let caminho = m.nucleo.downloads().baixar(&identificador).await.expect("baixou");

    assert_eq!(caminho, m.cache().join(&identificador));
    assert_eq!(std::fs::read(&caminho).expect("lê"), conteudo);
    assert_eq!(
        arquivos(&m.cache()),
        std::slice::from_ref(&identificador),
        "nenhum temporário sobrou"
    );
    let url = m.pedidos_da_url();
    assert_eq!(url.len(), 1);
    assert_eq!(
        url[0].parametro("identificador").as_deref(),
        Some(identificador.as_str())
    );
    assert_eq!(
        url[0].cabecalho("authorization"),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    let baixados = m.downloads_no_armazenamento();
    assert_eq!(baixados.len(), 1);
    assert_eq!(
        baixados[0].cabecalho("authorization"),
        None,
        "o token não vai na URL assinada"
    );

    // O segundo pedido é do cache: nada vai à rede.
    let de_novo = m.nucleo.downloads().baixar(&identificador).await.expect("do cache");
    assert_eq!(de_novo, caminho);
    assert_eq!(m.servidor.recebidas().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_fica_guardada_ate_1_min_antes_dos_600_s() {
    let m = montar().await;
    let identificador = m.publicar(b"uma imagem");
    let downloads = m.nucleo.downloads();

    let primeira = downloads.url(&identificador).await.expect("url");
    assert!(primeira.como_texto().ends_with("Signature=s1"), "{primeira:?}");
    assert_eq!(downloads.url(&identificador).await.expect("url"), primeira);
    m.relogio.avancar(time::Duration::seconds(539));
    assert_eq!(downloads.url(&identificador).await.expect("url"), primeira);
    assert_eq!(m.pedidos_da_url().len(), 1, "até os 539 s, a guardada");

    m.relogio.avancar(time::Duration::seconds(1));
    let segunda = downloads.url(&identificador).await.expect("url");
    assert!(segunda.como_texto().ends_with("Signature=s2"), "{segunda:?}");
    assert_eq!(m.pedidos_da_url().len(), 2, "a 1 min dos 600 s, outra");

    // Esquecida (a imagem que não carregou), vem outra.
    downloads.esquecer_url(&identificador);
    let terceira = downloads.url(&identificador).await.expect("url");
    assert!(terceira.como_texto().ends_with("Signature=s3"), "{terceira:?}");

    // A URL que veio por outro caminho (o `existe` do `PUT /anexo`) vale sem pedir.
    let outro = sha256(b"outro anexo");
    let de_fora = UrlAssinada::new(format!("{}{OBJETOS}{outro}?X-Amz-Signature=fora", m.servidor.url("")));
    downloads.guardar_url(&outro, de_fora.clone());
    assert_eq!(downloads.url(&outro).await.expect("url"), de_fora);
    assert_eq!(m.pedidos_da_url().len(), 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_vencida_e_trocada_por_outra_uma_vez() {
    let m = montar().await;
    let conteudo = b"um audio".to_vec();
    let identificador = m.publicar(&conteudo);
    m.armazenamento().vencidas.insert(1);

    let caminho = m.nucleo.downloads().baixar(&identificador).await.expect("baixou");

    assert_eq!(std::fs::read(caminho).expect("lê"), conteudo);
    assert_eq!(m.pedidos_da_url().len(), 2, "a vencida foi esquecida e veio outra");
    let assinaturas: Vec<Option<String>> = m
        .downloads_no_armazenamento()
        .iter()
        .map(|r| r.parametro("X-Amz-Signature"))
        .collect();
    assert_eq!(assinaturas, [Some("s1".to_owned()), Some("s2".to_owned())]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_segunda_url_vencida_para_no_erro() {
    let m = montar().await;
    let identificador = m.publicar(b"um video");
    m.armazenamento().todas_vencidas = true;

    let erro = m.nucleo.downloads().baixar(&identificador).await;

    assert!(
        matches!(erro, Err(ErroDownload::Baixar(ErroApi::Servidor { status: 403, .. }))),
        "{erro:?}"
    );
    assert_eq!(m.pedidos_da_url().len(), 2, "outra URL uma vez só");
    assert_eq!(m.downloads_no_armazenamento().len(), 2);
    assert!(arquivos(&m.cache()).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_identificador_que_nao_e_sha256_e_recusado_sem_pedido_e_sem_arquivo() {
    let m = montar().await;
    let valido = m.publicar(b"existe");
    let recusados = [
        r"..\..\x".to_owned(),
        "../../x".to_owned(),
        r"..\..\..\Windows\System32\drivers\etc\hosts".to_owned(),
        r"C:\Users\Public\x".to_owned(),
        String::new(),
        valido.to_uppercase(),
        valido[..63].to_owned(),
        format!("{valido}0"),
        format!("{}\\", &valido[..63]),
        format!("{}.", &valido[..63]),
        format!("{valido}\r\n"),
    ];
    let downloads = m.nucleo.downloads();
    for identificador in &recusados {
        assert_eq!(
            downloads.baixar(identificador).await,
            Err(ErroDownload::IdentificadorInvalido),
            "{identificador:?}"
        );
        assert_eq!(
            downloads.url(identificador).await,
            Err(ErroDownload::IdentificadorInvalido),
            "{identificador:?}"
        );
        downloads.guardar_url(identificador, UrlAssinada::new("http://127.0.0.1:1/x"));
        downloads.esquecer_url(identificador);
    }
    assert!(m.servidor.recebidas().is_empty(), "nada foi pedido");
    assert!(arquivos(&m.cache()).is_empty(), "nada entrou no cache");
    assert_eq!(arquivos(m.pasta.path()), ["cache"], "nada foi criado fora do cache");
    assert!(!m.pasta.path().join("x").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_arquivo_corrompido_no_download_nao_entra_no_cache() {
    let m = montar().await;
    let original = b"a foto original".to_vec();
    let identificador = sha256(&original);
    m.armazenamento()
        .objetos
        .insert(identificador.clone(), b"a foto original, trocada no caminho".to_vec());

    let erro = m.nucleo.downloads().baixar(&identificador).await;

    assert_eq!(erro, Err(ErroDownload::Corrompido));
    assert!(arquivos(&m.cache()).is_empty(), "nem o anexo nem o temporário");
    let cache = m.nucleo.downloads().cache().expect("cache");
    let validado = conversa_modelo::caminho_de_anexo::IdentificadorDeAnexo::validar(&identificador).expect("válido");
    assert!(!cache.contem(&validado));

    // O servidor certo de novo: o corrompido não ficou no lugar dele.
    m.armazenamento()
        .objetos
        .insert(identificador.clone(), original.clone());
    let caminho = m.nucleo.downloads().baixar(&identificador).await.expect("baixou");
    assert_eq!(std::fs::read(caminho).expect("lê"), original);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conexao_que_cai_no_download_nao_deixa_arquivo() {
    let m = montar().await;
    let identificador = m.publicar(b"um arquivo grande");
    m.armazenamento().cair = true;

    let erro = m.nucleo.downloads().baixar(&identificador).await;

    assert!(
        matches!(erro, Err(ErroDownload::Baixar(ErroApi::SemConexao { .. }))),
        "{erro:?}"
    );
    assert!(arquivos(&m.cache()).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_anexo_que_o_servidor_nao_tem_volta_o_erro_da_api() {
    let m = montar().await;
    let identificador = sha256(b"nunca enviado");

    let erro = m.nucleo.downloads().baixar(&identificador).await;

    assert_eq!(
        erro,
        Err(ErroDownload::Url(ErroApi::Servidor {
            status: 404,
            detalhe: "Anexo não encontrado".into(),
        }))
    );
    assert!(m.downloads_no_armazenamento().is_empty());
    assert!(arquivos(&m.cache()).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dois_downloads_do_mesmo_anexo_ficam_com_um_arquivo() {
    let m = montar().await;
    let conteudo = b"a mesma imagem na bolha e no visualizador".repeat(2000);
    let identificador = m.publicar(&conteudo);
    let downloads = m.nucleo.downloads();

    let (um, outro) = tokio::join!(downloads.baixar(&identificador), downloads.baixar(&identificador));

    let um = um.expect("baixou");
    assert_eq!(outro.expect("baixou"), um);
    assert_eq!(std::fs::read(&um).expect("lê"), conteudo);
    assert_eq!(arquivos(&m.cache()), [identificador]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_a_pasta_do_cache_nada_baixa() {
    let m = montar_com(false).await;
    let identificador = m.publicar(b"sem lugar");

    assert_eq!(
        m.nucleo.downloads().baixar(&identificador).await,
        Err(ErroDownload::SemCache)
    );
    assert!(m.servidor.recebidas().is_empty());
}

//! As URLs assinadas e o cache dos anexos (TODO 4.5, FC-403, ANX-14; doc 01 §8.3; ≈ K
//! `AnexosRepositorioTest.kt`, as URLs, e o `ArquivosLocais.baixar`): o `DownloadsRepositorio` do
//! núcleo, com um servidor falso que faz o papel da API (`GET /anexo`) e do armazenamento
//! (`/storage/…`, com o 403 do MinIO e o 400 do Garage na URL vencida).
//! - baixa para o cache com o SHA-256 conferido, e a URL assinada vai sem o token; o segundo pedido
//!   não vai à rede;
//! - a URL fica guardada até 1 min antes dos 600 s; a que veio por outro caminho também vale;
//! - a URL vencida (o 403 e o 400) é trocada por outra uma vez, e só uma, sem laço: a recusa da
//!   nova é o erro; o 404 do armazenamento não renova;
//! - o identificador que não é `^[0-9a-f]{64}$` (o `..\..\x`) é recusado sem pedido e sem arquivo;
//! - o arquivo corrompido no download não entra no cache, nem a conexão que cai;
//! - o armazenamento que diz mais de 1 GiB no `Content-Length` para nos cabeçalhos, sem ler o corpo
//!   e sem gravar nada (o corte da 4.5; as sobras da rodada 4, registro `2026-11-15-39`);
//! - o anexo que o servidor não tem e o app sem a pasta do cache.
//!
//! E os da 4.6 (FC-956, DSK-31), com o mesmo servidor:
//! - passar da cota apaga os usados há mais tempo (a linha "Teste:");
//! - o "Limpar cache" apaga os anexos e esquece as URLs; o download e o pedido de URL do meio não
//!   guardam nada;
//! - o fim da sessão (o "Sair da conta", o 401 e o vencimento) apaga o cache.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use conversa_dados::{
    COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, ConfigDoVencimento, ErroDownload, MotivoDoFim, Nucleo,
};
use conversa_modelo::sessao::Sessao;
use conversa_modelo::{Segredo, UrlAssinada};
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
    /// As assinaturas que o armazenamento recusa como vencidas, com o status da recusa: o 403 do
    /// MinIO ([`MINIO`]) ou o 400 do Garage ([`GARAGE`]).
    vencidas: HashMap<u32, u16>,
    /// O armazenamento recusa todas, com este status.
    todas_vencidas: Option<u16>,
    /// O MinIO fecha a conexão sem responder.
    cair: bool,
    /// O MinIO manda os cabeçalhos na hora e o conteúdo só depois disto (o download no meio).
    atraso: Option<Duration>,
    /// A API recusa o token (o 401 de uma sessão que acabou no servidor).
    recusar_o_token: bool,
    /// A API manda os cabeçalhos na hora e a URL só depois disto (o pedido de URL no meio).
    atraso_da_url: Option<Duration>,
    /// As URLs assinadas apontam para este outro armazenamento (`http://127.0.0.1:<porta>`), e não
    /// para o servidor falso.
    externo: Option<String>,
}

impl Armazenamento {
    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        if r.metodo != "GET" {
            return None;
        }
        if r.caminho() == "/api/anexo" {
            if self.recusar_o_token {
                return Some(RespostaFalsa::json(401, r#"{"error":"Token inválido ou expirado"}"#));
            }
            let identificador = r.parametro("identificador")?;
            if !self.objetos.contains_key(&identificador) {
                return Some(RespostaFalsa::json(404, r#"{"error":"Anexo não encontrado"}"#));
            }
            self.assinadas += 1;
            let url = format!(
                "{}{OBJETOS}{identificador}?X-Amz-Expires=600&X-Amz-Signature=s{}",
                self.externo.as_deref().unwrap_or(&self.base),
                self.assinadas
            );
            let resposta = RespostaFalsa::json(200, &serde_json::json!({ "url": url }).to_string());
            return Some(match self.atraso_da_url {
                Some(atraso) => resposta.com_atraso(atraso),
                None => resposta,
            });
        }
        let identificador = r.caminho().strip_prefix(OBJETOS)?;
        let assinatura: u32 = r.parametro("X-Amz-Signature")?.strip_prefix('s')?.parse().ok()?;
        if self.cair {
            return Some(RespostaFalsa::fechar_sem_responder());
        }
        if let Some(status) = self.todas_vencidas.or_else(|| self.vencidas.get(&assinatura).copied()) {
            return Some(vencida(status));
        }
        let objeto = self.objetos.get(identificador)?.clone();
        let resposta = RespostaFalsa::com_corpo(200, "application/octet-stream", objeto);
        Some(match self.atraso {
            Some(atraso) => resposta.com_atraso(atraso),
            None => resposta,
        })
    }
}

/// A recusa da URL vencida no MinIO (o armazenamento até o servidor `d9b2646`).
const MINIO: u16 = 403;
/// A recusa da URL vencida no Garage (o armazenamento do servidor de desenvolvimento desde a
/// rodada 2 de 2026-11-15; ≈ K `urlAssinadaRecusada`).
const GARAGE: u16 = 400;

/// A resposta do armazenamento à URL vencida, como cada um responde.
fn vencida(status: u16) -> RespostaFalsa {
    let corpo = if status == GARAGE {
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Error><Code>InvalidRequest</Code>\
         <Message>Bad request: Date is too old</Message><Region>garage</Region></Error>"
    } else {
        "<Error><Code>AccessDenied</Code><Message>Request has expired</Message></Error>"
    };
    RespostaFalsa::com_corpo(status, "application/xml", corpo.as_bytes().to_vec())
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

    /// As assinaturas das URLs que foram ao armazenamento, na ordem.
    fn assinaturas_baixadas(&self) -> Vec<String> {
        self.downloads_no_armazenamento()
            .iter()
            .filter_map(|r| r.parametro("X-Amz-Signature"))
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

/// O núcleo com o servidor falso e, com a `cota`, o cache em `cache/` na pasta do teste.
async fn montar_com(cota: Option<u64>) -> Montagem {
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
    let cache = cota.map(|cota| Arc::new(CacheDeAnexos::abrir(pasta.path().join("cache"), cota).expect("cache")));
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
            vencimento: ConfigDoVencimento {
                aviso_antes: time::Duration::minutes(15),
                conferir_a_cada: Duration::from_millis(20),
            },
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
    montar_com(Some(COTA_PADRAO)).await
}

/// A data de uso do arquivo passa a ser `horas` atrás.
fn usado_ha(caminho: &Path, horas: u64) {
    let quando = SystemTime::now() - Duration::from_secs(horas * 3600);
    std::fs::File::options()
        .write(true)
        .open(caminho)
        .and_then(|arquivo| arquivo.set_modified(quando))
        .expect("data de uso");
}

/// Os nomes em ordem (para comparar com `arquivos`).
fn em_ordem<const N: usize>(nomes: [&String; N]) -> Vec<String> {
    let mut nomes: Vec<String> = nomes.into_iter().cloned().collect();
    nomes.sort();
    nomes
}

/// Espera a `condicao` valer (até 5 s).
async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + Duration::from_secs(5);
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Um JWT de mentira com o `exp` dado (o app só lê a carga).
fn token_que_vence(exp: OffsetDateTime) -> String {
    let carga = format!(r#"{{"sub":"7","exp":{}}}"#, exp.unix_timestamp());
    format!("eyJhbGciOiJIUzI1NiJ9.{}.YXNzaW5hdHVyYQ", URL_SAFE_NO_PAD.encode(carga))
}

/// Entra com o `token` e baixa um anexo: o cache fica com um arquivo da conta.
async fn entrar_e_baixar(m: &Montagem, token: String) -> String {
    m.nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new(token),
            usuario_id: 7,
            nome: "Ana Souza".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    let identificador = m.publicar(b"o anexo de uma conversa da conta");
    m.nucleo.downloads().baixar(&identificador).await.expect("baixou");
    assert_eq!(arquivos(&m.cache()), std::slice::from_ref(&identificador));
    identificador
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
    m.armazenamento().vencidas.insert(1, MINIO);

    let caminho = m.nucleo.downloads().baixar(&identificador).await.expect("baixou");

    assert_eq!(std::fs::read(caminho).expect("lê"), conteudo);
    assert_eq!(m.pedidos_da_url().len(), 2, "a vencida foi esquecida e veio outra");
    assert_eq!(m.assinaturas_baixadas(), ["s1", "s2"]);
}

/// O Garage responde 400 à URL vencida (registro `2026-11-15-31`): o download pede outra, uma vez,
/// como no 403 do MinIO.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_vencida_do_garage_e_trocada_por_outra_uma_vez() {
    let m = montar().await;
    let conteudo = b"uma foto do Garage".to_vec();
    let identificador = m.publicar(&conteudo);
    m.armazenamento().vencidas.insert(1, GARAGE);

    let caminho = m.nucleo.downloads().baixar(&identificador).await.expect("baixou");

    assert_eq!(std::fs::read(&caminho).expect("lê"), conteudo);
    assert_eq!(arquivos(&m.cache()), std::slice::from_ref(&identificador));
    assert_eq!(m.pedidos_da_url().len(), 2, "a vencida foi esquecida e veio outra");
    assert_eq!(m.assinaturas_baixadas(), ["s1", "s2"]);
    // A nova ficou guardada: o próximo anexo pede a dele, e este nem vai à rede.
    let de_novo = m.nucleo.downloads().baixar(&identificador).await.expect("do cache");
    assert_eq!(de_novo, caminho);
    assert_eq!(m.pedidos_da_url().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_segunda_url_vencida_para_no_erro() {
    let m = montar().await;
    let identificador = m.publicar(b"um video");
    m.armazenamento().todas_vencidas = Some(MINIO);

    let erro = m.nucleo.downloads().baixar(&identificador).await;

    assert!(
        matches!(erro, Err(ErroDownload::Baixar(ErroApi::Servidor { status: 403, .. }))),
        "{erro:?}"
    );
    assert_eq!(m.pedidos_da_url().len(), 2, "outra URL uma vez só");
    assert_eq!(m.downloads_no_armazenamento().len(), 2);
    assert!(arquivos(&m.cache()).is_empty());
}

/// O 400 que volta depois de renovar é o erro: sem laço, nem pedindo uma terceira URL.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_400_do_garage_que_volta_depois_de_renovar_para_no_erro() {
    let m = montar().await;
    let identificador = m.publicar(b"um audio do Garage");
    m.armazenamento().todas_vencidas = Some(GARAGE);

    let erro = m.nucleo.downloads().baixar(&identificador).await;

    assert!(
        matches!(erro, Err(ErroDownload::Baixar(ErroApi::Servidor { status: 400, .. }))),
        "{erro:?}"
    );
    assert_eq!(m.pedidos_da_url().len(), 2, "outra URL uma vez só");
    assert_eq!(m.assinaturas_baixadas(), ["s1", "s2"]);
    assert!(arquivos(&m.cache()).is_empty(), "nada entrou no cache");

    // A renovação é por download: o próximo tenta com a guardada e renova de novo, uma vez só.
    let erro = m.nucleo.downloads().baixar(&identificador).await;
    assert!(
        matches!(erro, Err(ErroDownload::Baixar(ErroApi::Servidor { status: 400, .. }))),
        "{erro:?}"
    );
    assert_eq!(m.pedidos_da_url().len(), 3);
    assert_eq!(m.assinaturas_baixadas(), ["s1", "s2", "s2", "s3"]);
}

/// Uma renovação por download, seja qual for a recusa: o 400 e depois o 403 não pedem a terceira
/// URL. O download seguinte renova de novo e baixa.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_da_url_nova_e_o_erro_mesmo_com_outro_status() {
    let m = montar().await;
    let conteudo = b"um PDF".to_vec();
    let identificador = m.publicar(&conteudo);
    m.armazenamento().vencidas.extend([(1, GARAGE), (2, MINIO)]);

    let erro = m.nucleo.downloads().baixar(&identificador).await;
    assert!(
        matches!(erro, Err(ErroDownload::Baixar(ErroApi::Servidor { status: 403, .. }))),
        "{erro:?}"
    );
    assert_eq!(m.pedidos_da_url().len(), 2, "outra URL uma vez só");

    let caminho = m.nucleo.downloads().baixar(&identificador).await.expect("baixou");
    assert_eq!(std::fs::read(caminho).expect("lê"), conteudo);
    assert_eq!(m.pedidos_da_url().len(), 3);
    assert_eq!(m.assinaturas_baixadas(), ["s1", "s2", "s2", "s3"]);
}

/// Os outros erros do armazenamento não renovam: o 404 do objeto que sumiu volta na hora.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_404_do_armazenamento_nao_pede_outra_url() {
    let m = montar().await;
    let identificador = m.publicar(b"um arquivo");
    m.armazenamento().vencidas.insert(1, 404);

    let erro = m.nucleo.downloads().baixar(&identificador).await;

    assert!(
        matches!(erro, Err(ErroDownload::Baixar(ErroApi::Servidor { status: 404, .. }))),
        "{erro:?}"
    );
    assert_eq!(m.pedidos_da_url().len(), 1, "o 404 não é a URL vencida");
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

/// Um armazenamento que responde ao primeiro pedido com o `Content-Length` dado e um pedaço do
/// corpo, e segura a conexão até quem baixa largá-la (quem lesse o resto esperaria para sempre). O
/// servidor falso do `conversa-testes` escreve o `Content-Length` pelo corpo, então este é um TCP
/// cru, numa thread. Devolve o endereço e o pedido que chegou (os cabeçalhos).
fn armazenamento_que_mente_o_tamanho(tamanho: u64) -> (String, std::thread::JoinHandle<String>) {
    use std::io::{Read, Write};
    let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").expect("a porta");
    let endereco = format!("http://{}", ouvinte.local_addr().expect("o endereço"));
    let atendimento = std::thread::spawn(move || {
        let (mut conexao, _) = ouvinte.accept().expect("o download chega");
        conexao
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("o prazo");
        let mut pedido = Vec::new();
        let mut pedaco = [0u8; 1024];
        while !pedido.windows(4).any(|janela| janela == b"\r\n\r\n") {
            match conexao.read(&mut pedaco) {
                Ok(0) | Err(_) => break,
                Ok(lidos) => pedido.extend_from_slice(&pedaco[..lidos]),
            }
        }
        let cabecalho =
            format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {tamanho}\r\n\r\n");
        let _ = conexao.write_all(cabecalho.as_bytes());
        let _ = conexao.write_all(&[0u8; 4096]);
        // Até quem baixa fechar (o `read` volta 0) ou o prazo.
        while matches!(conexao.read(&mut pedaco), Ok(lidos) if lidos > 0) {}
        String::from_utf8_lossy(&pedido).into_owned()
    });
    (endereco, atendimento)
}

/// O corte de 1 GiB no download (4.5; o `TAMANHO_MAXIMO_DO_ANEXO`): o armazenamento que diz mais
/// que isso no `Content-Length` (mentindo o tamanho, ou o arquivo que não é um anexo do Conversa)
/// para nos cabeçalhos, sem esperar o corpo, sem gravar o temporário e sem nada no cache. A URL
/// assinada vai sem o token também para ele.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_armazenamento_que_diz_mais_de_1_gib_para_nos_cabecalhos_sem_gravar_nada() {
    use conversa_modelo::caminho_de_anexo::TAMANHO_MAXIMO_DO_ANEXO;
    let m = montar().await;
    let identificador = m.publicar(b"o anexo de verdade, pequeno");
    let (endereco, atendimento) = armazenamento_que_mente_o_tamanho(TAMANHO_MAXIMO_DO_ANEXO + 1);
    m.armazenamento().externo = Some(endereco);

    let erro = tokio::time::timeout(Duration::from_secs(5), m.nucleo.downloads().baixar(&identificador))
        .await
        .expect("para nos cabeçalhos, sem esperar o corpo");

    assert_eq!(erro, Err(ErroDownload::Corrompido));
    assert!(arquivos(&m.cache()).is_empty(), "nem o anexo nem o temporário");
    let pedido = tokio::task::spawn_blocking(move || atendimento.join().expect("o armazenamento"))
        .await
        .expect("a thread");
    assert!(
        pedido.starts_with(&format!("GET {OBJETOS}{identificador}?")),
        "{pedido}"
    );
    assert!(
        !pedido.to_ascii_lowercase().contains("authorization"),
        "o token não vai ao armazenamento"
    );
    assert_eq!(m.pedidos_da_url().len(), 1, "nem outra URL: não venceu");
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
    let m = montar_com(None).await;
    let identificador = m.publicar(b"sem lugar");

    assert_eq!(
        m.nucleo.downloads().baixar(&identificador).await,
        Err(ErroDownload::SemCache)
    );
    assert!(m.servidor.recebidas().is_empty());
}

// --- 4.6: a cota, o "Limpar cache" e o fim da sessão ---

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn passar_da_cota_apaga_os_usados_ha_mais_tempo() {
    // Cabem três anexos de 100 bytes.
    let m = montar_com(Some(350)).await;
    let [a, b, c, d] = b"abcd".map(|byte| m.publicar(&[byte; 100]));
    let downloads = m.nucleo.downloads();
    for identificador in [&a, &b, &c] {
        downloads.baixar(identificador).await.expect("baixou");
    }
    usado_ha(&m.cache().join(&a), 3);
    usado_ha(&m.cache().join(&b), 2);
    usado_ha(&m.cache().join(&c), 1);

    // O A, o mais antigo, é aberto de novo (do cache, sem rede): passa a ser o mais novo.
    downloads.baixar(&a).await.expect("do cache");
    assert_eq!(m.downloads_no_armazenamento().len(), 3);

    // O D passa da cota: sai o B, o usado há mais tempo.
    downloads.baixar(&d).await.expect("baixou");
    assert_eq!(arquivos(&m.cache()), em_ordem([&a, &c, &d]));
    let cache = downloads.cache().expect("cache");
    assert_eq!(cache.ocupado(), 300);

    // O B volta pela rede, e agora sai o C.
    downloads.baixar(&b).await.expect("baixou de novo");
    assert_eq!(m.downloads_no_armazenamento().len(), 5);
    assert_eq!(arquivos(&m.cache()), em_ordem([&a, &b, &d]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn limpar_cache_apaga_os_anexos_e_esquece_as_urls() {
    let m = montar().await;
    let identificador = m.publicar(b"uma foto para limpar");
    m.nucleo.downloads().baixar(&identificador).await.expect("baixou");

    m.nucleo.limpar_cache().await.expect("limpo");

    assert!(arquivos(&m.cache()).is_empty());
    // A URL guardada também foi esquecida: o próximo download pede outra.
    let caminho = m.nucleo.downloads().baixar(&identificador).await.expect("baixou");
    assert_eq!(std::fs::read(caminho).expect("lê"), b"uma foto para limpar");
    assert_eq!(m.pedidos_da_url().len(), 2);
    assert_eq!(m.downloads_no_armazenamento().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_download_no_meio_da_limpeza_nao_entra_no_cache() {
    let m = montar().await;
    let identificador = m.publicar(&b"um video comprido".repeat(1000));
    m.armazenamento().atraso = Some(Duration::from_millis(300));
    let downloads = m.nucleo.downloads().clone();
    let baixando = {
        let identificador = identificador.clone();
        tokio::spawn(async move { downloads.baixar(&identificador).await })
    };
    // O GET da URL e o da URL assinada chegaram: o conteúdo ainda não.
    m.servidor.esperar(2).await;

    m.nucleo.limpar_cache().await.expect("limpo");

    assert_eq!(baixando.await.expect("a tarefa"), Err(ErroDownload::Cancelado));
    assert!(arquivos(&m.cache()).is_empty(), "nem o anexo nem o temporário");
    // O próximo download (depois da limpeza) entra.
    m.armazenamento().atraso = None;
    m.nucleo.downloads().baixar(&identificador).await.expect("baixou");
    assert_eq!(arquivos(&m.cache()), [identificador]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_pedida_antes_da_limpeza_nao_fica_guardada() {
    let m = montar().await;
    let identificador = m.publicar(b"uma imagem da conversa");
    m.armazenamento().atraso_da_url = Some(Duration::from_millis(300));
    let downloads = m.nucleo.downloads().clone();
    let pedindo = {
        let identificador = identificador.clone();
        tokio::spawn(async move { downloads.url(&identificador).await })
    };
    m.servidor.esperar(1).await;

    m.nucleo.limpar_cache().await.expect("limpo");

    // A URL chega depois da limpeza: quem pediu a recebe, mas ela não fica guardada.
    pedindo.await.expect("a tarefa").expect("url");
    m.armazenamento().atraso_da_url = None;
    m.nucleo.downloads().url(&identificador).await.expect("url");
    assert_eq!(m.pedidos_da_url().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sair_da_conta_apaga_o_cache_e_as_urls() {
    let m = montar().await;
    let identificador = entrar_e_baixar(&m, "tok-da-sessao".into()).await;

    m.nucleo.sair_da_conta().await;

    assert_eq!(m.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Saiu));
    assert!(arquivos(&m.cache()).is_empty(), "o cache foi apagado com o banco");
    m.nucleo.downloads().url(&identificador).await.expect("url");
    assert_eq!(m.pedidos_da_url().len(), 2, "a URL guardada foi esquecida");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_401_apaga_o_cache() {
    let m = montar().await;
    entrar_e_baixar(&m, "tok-que-o-servidor-recusa".into()).await;
    m.armazenamento().recusar_o_token = true;

    let erro = m.nucleo.downloads().url(&sha256(b"outro anexo")).await;

    assert!(
        matches!(erro, Err(ErroDownload::Url(ErroApi::SessaoExpirada { .. }))),
        "{erro:?}"
    );
    esperar_que("a sessão acabar", || m.nucleo.sessao().atual().is_none()).await;
    esperar_que("o cache ser apagado", || arquivos(&m.cache()).is_empty()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_vencimento_do_token_apaga_o_cache() {
    let m = montar().await;
    entrar_e_baixar(&m, token_que_vence(AGORA + time::Duration::minutes(1))).await;

    m.relogio.avancar(time::Duration::minutes(2));

    esperar_que("a sessão vencer", || m.nucleo.sessao().atual().is_none()).await;
    assert_eq!(m.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Expirou));
    esperar_que("o cache ser apagado", || arquivos(&m.cache()).is_empty()).await;
}

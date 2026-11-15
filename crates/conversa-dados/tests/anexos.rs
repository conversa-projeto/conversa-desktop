//! Teste da 4.2 (`TODO.md`, FC-400, ANX-02; ≈ K `AnexosRepositorioTest.kt`): o `AnexosRepositorio`
//! com as rotas de anexo e o armazenamento falsos do `conversa-testes` (`AnexosFalsos`, como o
//! `src/anexos.ts` do servidor; nada sai da máquina), com arquivos numa pasta temporária:
//! - o novo sobe: o SHA-256 é o identificador; o `PUT /anexo` leva o tipo, o nome, a extensão e o
//!   tamanho; o `PUT` dos bytes vai sem o `Authorization`, com o `Content-Length`; o confirmar leva o
//!   identificador na *query*;
//! - o mesmo arquivo de novo não sobe; o pendente que já tem o objeto é confirmado, sem subir;
//! - o que já estava pronto deixa a URL de leitura para a bolha (os downloads da 4.5), e a que
//!   chega depois do fim da sessão não fica; o que recomeça a subida não a guarda;
//! - a URL vencida (o 403 do MinIO, o 400 do Garage) pede outra e sobe por ela (com o servidor como
//!   o S51 pede), uma vez só; com o servidor de hoje, que não dá outra, fica pendente, e o que
//!   falhou desiste;
//! - a rede que cai no meio recomeça pela URL desta sessão;
//! - o arquivo que muda no meio do envio não chega inteiro ao armazenamento;
//! - o HTML vai como `application/octet-stream`; mais de 1 GiB nem é lido, e 1 GiB exato é lido.
//!
//! O arquivo de 200 MB (a memória) fica no `upload_grande.rs`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::task::{Context, Waker};
use std::time::Duration;

use conversa_dados::{AnexoLocal, AnexosRepositorio, ConfigDoNucleo, DownloadsRepositorio, ErroAnexo, Nucleo, resumir};
use conversa_modelo::Segredo;
use conversa_modelo::caminho_de_anexo::TAMANHO_MAXIMO_DO_ANEXO;
use conversa_modelo::mensagem::TipoConteudo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{AnexosFalsos, ObjetoGuardado, ResumoFnv, ServidorHttpFalso, sincronizacao_vazia};

const EU: i64 = 7;
const PRAZO: Duration = Duration::from_secs(5);
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01";

struct Cenario {
    servidor: ServidorHttpFalso,
    falsos: AnexosFalsos,
    nucleo: Nucleo,
    pasta: tempfile::TempDir,
}

impl Cenario {
    async fn montar() -> Self {
        let servidor = ServidorHttpFalso::subir().await;
        let falsos = AnexosFalsos::novo(&servidor);
        servidor.despachar({
            let falsos = falsos.clone();
            move |r| falsos.responder(r).or_else(|| sincronizacao_vazia(r))
        });
        let nucleo = Nucleo::montar(
            tokio::runtime::Handle::current(),
            ConfigDoNucleo {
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
        nucleo.sessao().salvar(sessao()).await;
        let mut usuario = nucleo.usuario();
        tokio::time::timeout(PRAZO, usuario.wait_for(|u| *u == Some(EU)))
            .await
            .expect("o usuário da sessão")
            .expect("o estado existe");
        Self {
            servidor,
            falsos,
            nucleo,
            pasta: tempfile::tempdir().expect("pasta temporária"),
        }
    }

    fn anexos(&self) -> &AnexosRepositorio {
        self.nucleo.anexos()
    }

    fn arquivo(&self, nome: &str, conteudo: &[u8]) -> (PathBuf, AnexoLocal) {
        let caminho = self.pasta.path().join(nome);
        std::fs::write(&caminho, conteudo).expect("grava");
        let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
        (caminho, anexo)
    }

    async fn enviar(&self, anexo: &AnexoLocal) -> Result<conversa_dados::AnexoEnviado, ErroAnexo> {
        tokio::time::timeout(PRAZO, self.anexos().enviar(anexo, None, Arc::new(|_| {})))
            .await
            .expect("o envio terminou")
    }

    fn envios_ao_armazenamento(&self) -> Vec<conversa_testes::RequisicaoRecebida> {
        self.servidor
            .recebidas()
            .into_iter()
            .filter(|r| r.metodo == "PUT" && r.caminho().starts_with("/storage/"))
            .collect()
    }

    fn quantas(&self, metodo: &str, caminho: &str) -> usize {
        self.servidor.recebidas_em(metodo, caminho).len()
    }

    /// A URL que os downloads dão à bolha do anexo (4.5): a guardada, ou a do `GET /anexo`, que o
    /// servidor falso não tem (`None`: o 500 da fila vazia).
    async fn url_de_leitura(&self, identificador: &str) -> Option<String> {
        tokio::time::timeout(PRAZO, self.nucleo.downloads().url(identificador))
            .await
            .expect("a URL respondeu")
            .ok()
            .map(|url| url.como_texto().to_owned())
    }
}

/// O fim da `URL de leitura` que o `PUT /anexo` do `AnexosFalsos` dá ao que já existe.
fn fim_da_leitura(identificador: &str) -> String {
    format!("/storage/conversa/{identificador}?X-Amz-Expires=600&X-Amz-Signature=leitura")
}

/// O `limpar` dos downloads (o fim da sessão, 4.6) de dentro do despachante, que é síncrono: ele
/// esquece as URLs antes de esperar qualquer coisa, e o resto (o cache, que este núcleo não tem)
/// não importa aqui.
fn limpar_agora(downloads: &DownloadsRepositorio) {
    let limpar = std::pin::pin!(downloads.limpar());
    let _ = limpar.poll(&mut Context::from_waker(Waker::noop()));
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

fn identificador_de(caminho: &Path) -> String {
    resumir(caminho).expect("resumo").0
}

/// Uns bytes que não se repetem (o tamanho dado).
fn conteudo(tamanho: usize) -> Vec<u8> {
    (0..tamanho).map(|i| (i * 31 % 251) as u8).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_arquivo_novo_sobe_pelo_sha256_sem_o_token_e_confirma() {
    let cenario = Cenario::montar().await;
    let dados = conteudo(150 * 1024);
    let (caminho, anexo) = cenario.arquivo("relatório final.pdf", &dados);
    let progresso = Arc::new(Mutex::new(Vec::<u64>::new()));
    let enviado = cenario
        .anexos()
        .enviar(&anexo, None, {
            let progresso = Arc::clone(&progresso);
            Arc::new(move |bytes| progresso.lock().expect("progresso").push(bytes))
        })
        .await
        .expect("enviado");
    // O identificador é o SHA-256 do conteúdo, em hexadecimal minúsculo.
    let identificador = identificador_de(&caminho);
    assert_eq!(enviado.identificador, identificador);
    assert_eq!(identificador.len(), 64);
    assert!(
        identificador
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    );
    assert_eq!(enviado.tamanho, dados.len() as u64);
    assert!(!enviado.ja_existia);
    // O PUT /anexo: o tipo, o nome, a extensão e o tamanho.
    let pedido = cenario.falsos.pedido(&identificador).expect("o PUT /anexo");
    assert_eq!(pedido["tipo"], 3);
    assert_eq!(pedido["nome"], "relatório final.pdf");
    assert_eq!(pedido["extensao"], "pdf");
    assert_eq!(pedido["tamanho"], dados.len());
    assert!(pedido.get("duracao").is_none() && pedido.get("intensidade").is_none());
    // Os bytes: inteiros, sem o token (a URL não é da API), com o tamanho no Content-Length.
    let envios = cenario.envios_ao_armazenamento();
    assert_eq!(envios.len(), 1);
    let envio = &envios[0];
    assert_eq!(envio.corpo, dados);
    assert!(
        envio.cabecalho("authorization").is_none(),
        "o token foi ao armazenamento"
    );
    assert_eq!(
        envio.cabecalho("content-length"),
        Some(dados.len().to_string().as_str())
    );
    assert_eq!(envio.cabecalho("content-type"), Some("application/pdf"));
    assert!(
        envio.alvo.contains("X-Amz-Signature="),
        "a URL assinada foi alterada: {}",
        envio.alvo
    );
    // O confirmar, com o identificador na query e sem corpo.
    let confirmar = cenario.servidor.recebidas_em("POST", "/api/anexo/confirmar");
    assert_eq!(confirmar.len(), 1);
    assert_eq!(confirmar[0].parametro("identificador"), Some(identificador.clone()));
    assert!(confirmar[0].corpo.is_empty());
    assert_eq!(cenario.falsos.status(&identificador), Some(1));
    // O progresso anda até o tamanho.
    let progresso = progresso.lock().expect("progresso").clone();
    assert!(progresso.windows(2).all(|par| par[0] <= par[1]), "{progresso:?}");
    assert_eq!(progresso.last(), Some(&(dados.len() as u64)));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_mesmo_arquivo_de_novo_nao_sobe() {
    let cenario = Cenario::montar().await;
    let (_, anexo) = cenario.arquivo("foto.png", PNG);
    let primeiro = cenario.enviar(&anexo).await.expect("o primeiro");
    assert!(!primeiro.ja_existia, "o primeiro sobe");
    // O mesmo conteúdo com outro nome: o servidor já tem (o identificador é o conteúdo).
    let (_, copia) = cenario.arquivo("cópia.png", PNG);
    let segundo = cenario.enviar(&copia).await.expect("o segundo");
    assert_eq!(segundo.identificador, primeiro.identificador);
    assert_eq!(segundo.id, primeiro.id);
    assert!(segundo.ja_existia);
    assert_eq!(cenario.falsos.envios(), 1, "os bytes subiram de novo");
    assert_eq!(cenario.quantas("POST", "/api/anexo/confirmar"), 1);
    assert_eq!(cenario.quantas("GET", "/api/anexo/existe"), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_que_ja_estava_pronto_deixa_a_url_de_leitura_para_a_bolha() {
    let cenario = Cenario::montar().await;
    // O novo sobe: a URL do `PUT /anexo` é a de envio, e os downloads não a tomam por leitura.
    let (caminho, anexo) = cenario.arquivo("foto.png", PNG);
    assert!(!cenario.enviar(&anexo).await.expect("o primeiro").ja_existia);
    let identificador = identificador_de(&caminho);
    assert_eq!(cenario.url_de_leitura(&identificador).await, None);
    assert_eq!(cenario.quantas("GET", "/api/anexo"), 1);
    // De novo (o mesmo conteúdo em outra mensagem): o servidor já o tem pronto, e a `upload_url`
    // do `existe` é a de leitura, que fica para a bolha.
    let (_, copia) = cenario.arquivo("cópia.png", PNG);
    assert!(cenario.enviar(&copia).await.expect("o segundo").ja_existia);
    let url = cenario.url_de_leitura(&identificador).await.expect("a URL guardada");
    assert!(url.ends_with(&fim_da_leitura(&identificador)), "{url}");
    assert_eq!(cenario.quantas("GET", "/api/anexo"), 1, "a bolha pediu outra URL");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_de_leitura_que_chega_depois_do_fim_da_sessao_nao_fica() {
    let cenario = Cenario::montar().await;
    let dados = b"ja estava pronto";
    let (caminho, anexo) = cenario.arquivo("nota.txt", dados);
    let identificador = identificador_de(&caminho);
    let objeto = ObjetoGuardado {
        tamanho: dados.len() as u64,
        resumo: ResumoFnv::de(dados),
    };
    cenario.falsos.cadastrar(&identificador, 1, Some(objeto));
    // A sessão acaba (os downloads esquecem as URLs) depois do `PUT /anexo` e antes do fim do
    // envio: a URL de leitura dele era da conta que saiu.
    let downloads = cenario.nucleo.downloads().clone();
    let falsos = cenario.falsos.clone();
    cenario.servidor.despachar(move |r| {
        if r.caminho() == "/api/anexo/existe" {
            limpar_agora(&downloads);
        }
        falsos.responder(r).or_else(|| sincronizacao_vazia(r))
    });
    assert!(cenario.enviar(&anexo).await.expect("pronto").ja_existia);
    assert_eq!(
        cenario.url_de_leitura(&identificador).await,
        None,
        "a URL da sessão que acabou ficou para a próxima"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_pendente_que_ja_tem_o_objeto_e_confirmado_sem_subir() {
    let cenario = Cenario::montar().await;
    let dados = b"o objeto chegou, a confirmacao nao";
    let (caminho, anexo) = cenario.arquivo("nota.txt", dados);
    // Outro envio (outro aparelho, ou o web, que não confirma: W3) subiu sem confirmar: o objeto
    // está lá, o status é 0.
    let identificador = identificador_de(&caminho);
    let objeto = ObjetoGuardado {
        tamanho: dados.len() as u64,
        resumo: ResumoFnv::de(dados),
    };
    cenario.falsos.cadastrar(&identificador, 0, Some(objeto));
    let enviado = cenario.enviar(&anexo).await.expect("pronto");
    assert!(enviado.ja_existia);
    assert_eq!(cenario.falsos.envios(), 0, "subiu o que já estava lá");
    assert_eq!(cenario.quantas("POST", "/api/anexo/confirmar"), 1);
    assert_eq!(cenario.falsos.status(&identificador), Some(1));
    // Confirmado, o objeto está lá: a URL de leitura do `existe` fica para a bolha.
    let url = cenario.url_de_leitura(&identificador).await.expect("a URL guardada");
    assert!(url.ends_with(&fim_da_leitura(&identificador)), "{url}");
    assert_eq!(cenario.quantas("GET", "/api/anexo"), 0);
    // O que falhou (2) com o objeto lá também é confirmado.
    let (caminho, outro) = cenario.arquivo("outra.txt", b"outra");
    let identificador = identificador_de(&caminho);
    cenario.falsos.cadastrar(
        &identificador,
        2,
        Some(ObjetoGuardado {
            tamanho: 5,
            resumo: ResumoFnv::de(b"outra"),
        }),
    );
    assert!(cenario.enviar(&outro).await.expect("pronto").ja_existia);
    assert_eq!(cenario.falsos.envios(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_vencida_e_renovada_quando_o_servidor_da_outra() {
    let cenario = Cenario::montar().await;
    cenario.falsos.renovar_a_url(true);
    cenario.falsos.recusar_envios(1);
    let dados = conteudo(200 * 1024);
    let (caminho, anexo) = cenario.arquivo("planilha.xlsx", &dados);
    let enviado = cenario.enviar(&anexo).await.expect("enviado pela URL nova");
    let identificador = identificador_de(&caminho);
    assert_eq!(enviado.identificador, identificador);
    let envios = cenario.envios_ao_armazenamento();
    assert_eq!(envios.len(), 2, "o 403 e o que foi");
    assert_ne!(
        envios[0].parametro("X-Amz-Signature"),
        envios[1].parametro("X-Amz-Signature"),
        "a segunda tentativa usou a URL vencida"
    );
    assert_eq!(cenario.quantas("PUT", "/api/anexo"), 2);
    assert_eq!(
        cenario.falsos.objeto(&identificador).map(|o| o.resumo),
        Some(ResumoFnv::de(&dados))
    );
    assert_eq!(cenario.falsos.status(&identificador), Some(1));
}

/// O Garage responde 400 à URL vencida (registro `2026-11-15-31`; ≈ K `urlAssinadaRecusada`): o
/// envio pede outra, como no 403 do MinIO, e a recusa da nova não pede uma terceira.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_vencida_do_garage_e_renovada_uma_vez() {
    let cenario = Cenario::montar().await;
    cenario.falsos.renovar_a_url(true);
    cenario.falsos.recusar_envios_como_o_garage(1);
    let dados = conteudo(64 * 1024);
    let (caminho, anexo) = cenario.arquivo("foto.png", &dados);
    let enviado = cenario.enviar(&anexo).await.expect("enviado pela URL nova");
    let identificador = identificador_de(&caminho);
    assert_eq!(enviado.identificador, identificador);
    let envios = cenario.envios_ao_armazenamento();
    assert_eq!(envios.len(), 2, "o 400 e o que foi");
    assert_ne!(
        envios[0].parametro("X-Amz-Signature"),
        envios[1].parametro("X-Amz-Signature"),
        "a segunda tentativa usou a URL vencida"
    );
    assert_eq!(cenario.falsos.status(&identificador), Some(1));

    // O 400 que volta com a URL nova é o erro, sem laço.
    cenario.falsos.recusar_envios_como_o_garage(2);
    let (_, outro) = cenario.arquivo("outra.png", &conteudo(32 * 1024));
    let erro = cenario.enviar(&outro).await.expect_err("as duas URLs recusadas");
    assert_eq!(erro, ErroAnexo::UrlRecusada);
    assert_eq!(cenario.falsos.envios(), 4, "duas tentativas por anexo, nenhuma a mais");
    assert_eq!(cenario.quantas("PUT", "/api/anexo"), 4);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn com_o_servidor_de_hoje_a_url_vencida_fica_pendente_e_o_que_falhou_desiste() {
    let cenario = Cenario::montar().await;
    // Duas recusas: a URL desta sessão também é recusada, e o servidor não dá outra (S51).
    cenario.falsos.recusar_envios(2);
    let (caminho, anexo) = cenario.arquivo("a.zip", &conteudo(1000));
    let erro = cenario.enviar(&anexo).await.expect_err("o servidor não dá outra URL");
    assert_eq!(erro, ErroAnexo::Pendente);
    assert_eq!(cenario.falsos.envios(), 1, "subiu de novo pela URL vencida");
    assert_eq!(cenario.quantas("POST", "/api/anexo/confirmar"), 1);
    // A tarefa do servidor marca o pendente como falhou (15 min): não há como reenviar.
    let identificador = identificador_de(&caminho);
    cenario.falsos.cadastrar(&identificador, 2, None);
    let erro = cenario.enviar(&anexo).await.expect_err("falhou no servidor");
    assert_eq!(erro, ErroAnexo::SemComoReenviar);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rede_que_cai_no_meio_recomeca_pela_url_desta_sessao() {
    let cenario = Cenario::montar().await;
    cenario.falsos.cortar_o_proximo_envio();
    let dados = conteudo(300 * 1024);
    let (caminho, anexo) = cenario.arquivo("video.mp4", &dados);
    let erro = cenario.enviar(&anexo).await.expect_err("a rede caiu");
    assert!(
        matches!(erro, ErroAnexo::Api(conversa_rede::ErroApi::SemConexao { .. })),
        "{erro:?}"
    );
    let identificador = identificador_de(&caminho);
    assert_eq!(cenario.falsos.status(&identificador), Some(0));
    // A fila tenta de novo: o servidor diz que existe (pendente), o confirmar não acha o objeto, e
    // a URL que esta sessão recebeu ainda vale.
    let enviado = cenario.enviar(&anexo).await.expect("recomeçou");
    assert_eq!(enviado.identificador, identificador);
    assert!(!enviado.ja_existia);
    assert_eq!(cenario.quantas("PUT", "/api/anexo"), 2);
    assert_eq!(cenario.falsos.envios(), 2);
    assert_eq!(
        cenario.falsos.objeto(&identificador).map(|o| o.tamanho),
        Some(dados.len() as u64)
    );
    assert_eq!(cenario.falsos.status(&identificador), Some(1));
    // A URL de leitura do segundo `PUT /anexo` venceria enquanto o arquivo sobe: não fica.
    assert_eq!(cenario.url_de_leitura(&identificador).await, None);
    assert_eq!(cenario.quantas("GET", "/api/anexo"), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_arquivo_que_muda_no_meio_nao_chega_inteiro() {
    let cenario = Cenario::montar().await;
    let (caminho, anexo) = cenario.arquivo("log.txt", &conteudo(5 * conversa_dados::PEDACO));
    // O primeiro pedaço saiu: alguém escreve no fim do arquivo.
    let mexido = Arc::new(Mutex::new(false));
    let progresso = {
        let caminho = caminho.clone();
        let mexido = Arc::clone(&mexido);
        Arc::new(move |_bytes: u64| {
            let mut mexido = mexido.lock().expect("mexido");
            if !*mexido {
                *mexido = true;
                let mut arquivo = std::fs::OpenOptions::new().append(true).open(&caminho).expect("abre");
                std::io::Write::write_all(&mut arquivo, b"mais uma linha").expect("escreve");
            }
        })
    };
    let erro = tokio::time::timeout(PRAZO, cenario.anexos().enviar(&anexo, None, progresso))
        .await
        .expect("terminou")
        .expect_err("o arquivo mudou");
    assert!(matches!(erro, ErroAnexo::Arquivo(_)), "{erro:?}");
    let identificador = cenario.falsos.identificadores().pop().expect("cadastrado");
    assert!(
        cenario.falsos.objeto(&identificador).is_none(),
        "o armazenamento recebeu o objeto"
    );
    assert_eq!(cenario.quantas("POST", "/api/anexo/confirmar"), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_arquivo_que_muda_no_meio_sem_mudar_de_tamanho_tambem_nao_chega() {
    let cenario = Cenario::montar().await;
    let tamanho = 5 * conversa_dados::PEDACO;
    let (caminho, anexo) = cenario.arquivo("log.txt", &conteudo(tamanho));
    // O primeiro pedaço saiu: alguém troca o fim do arquivo por outro texto do mesmo tamanho. Só
    // o SHA-256 percebe (o identificador seria o do conteúdo de antes).
    let mexido = Arc::new(Mutex::new(false));
    let progresso = {
        let caminho = caminho.clone();
        let mexido = Arc::clone(&mexido);
        Arc::new(move |_bytes: u64| {
            let mut mexido = mexido.lock().expect("mexido");
            if !*mexido {
                *mexido = true;
                let mut arquivo = std::fs::OpenOptions::new().write(true).open(&caminho).expect("abre");
                let fim = b"outra linha!";
                std::io::Seek::seek(&mut arquivo, std::io::SeekFrom::End(-(fim.len() as i64))).expect("o fim");
                std::io::Write::write_all(&mut arquivo, fim).expect("escreve");
            }
        })
    };
    let erro = tokio::time::timeout(PRAZO, cenario.anexos().enviar(&anexo, None, progresso))
        .await
        .expect("terminou")
        .expect_err("o arquivo mudou");
    assert!(matches!(erro, ErroAnexo::Arquivo(_)), "{erro:?}");
    assert_eq!(
        std::fs::metadata(&caminho).expect("o arquivo").len(),
        tamanho as u64,
        "o mesmo tamanho"
    );
    let identificador = cenario.falsos.identificadores().pop().expect("cadastrado");
    assert!(
        cenario.falsos.objeto(&identificador).is_none(),
        "o armazenamento recebeu o objeto com o nome de outro conteúdo"
    );
    assert_eq!(cenario.quantas("POST", "/api/anexo/confirmar"), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_html_vai_como_octet_stream_e_o_grande_demais_nem_e_lido() {
    let cenario = Cenario::montar().await;
    let (_, pagina) = cenario.arquivo("pagina.html", b"<html><script>alert(1)</script></html>");
    assert_eq!(pagina.tipo, TipoConteudo::Arquivo);
    cenario.enviar(&pagina).await.expect("enviado");
    let envios = cenario.envios_ao_armazenamento();
    assert_eq!(envios[0].cabecalho("content-type"), Some("application/octet-stream"));
    // Mais de 1 GiB: recusado antes de ler (o caminho nem existe) e de qualquer rede.
    let antes = cenario.servidor.recebidas().len();
    let enorme = AnexoLocal {
        caminho: cenario.pasta.path().join("nao-existe.iso"),
        tamanho: TAMANHO_MAXIMO_DO_ANEXO + 1,
        ..pagina
    };
    assert_eq!(cenario.enviar(&enorme).await, Err(ErroAnexo::MuitoGrande));
    assert_eq!(cenario.servidor.recebidas().len(), antes);
    // Exatamente 1 GiB ainda é anexo: passa do limite e vai ler o arquivo (que não existe).
    let no_limite = AnexoLocal {
        tamanho: TAMANHO_MAXIMO_DO_ANEXO,
        ..enorme
    };
    let erro = cenario.enviar(&no_limite).await.expect_err("o arquivo não existe");
    assert!(matches!(erro, ErroAnexo::Arquivo(_)), "{erro:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_imagem_do_grupo_sobe_no_quadrado_do_meio_com_256_em_jpeg() {
    let cenario = Cenario::montar().await;
    // 400×200: o terço da esquerda vermelho, o meio (o quadrado de 100 a 300) verde, o resto azul.
    let imagem = image::RgbImage::from_fn(400, 200, |x, _| match x {
        0..100 => image::Rgb([220, 0, 0]),
        100..300 => image::Rgb([0, 200, 0]),
        _ => image::Rgb([0, 0, 220]),
    });
    let caminho = cenario.pasta.path().join("equipe.png");
    imagem.save(&caminho).expect("grava o PNG");
    let (enviado, jpeg) = cenario
        .anexos()
        .enviar_imagem_do_grupo(&caminho)
        .await
        .expect("enviada");
    assert!(!enviado.ja_existia);
    let pedido = cenario.falsos.pedido(&enviado.identificador).expect("o PUT /anexo");
    assert_eq!(
        (
            pedido["tipo"].as_i64(),
            pedido["nome"].as_str(),
            pedido["extensao"].as_str()
        ),
        (Some(2), Some("avatar.jpg"), Some("jpg"))
    );
    let envios = cenario.envios_ao_armazenamento();
    assert_eq!(envios.len(), 1);
    assert_eq!(envios[0].corpo, jpeg.to_vec(), "a prévia é o que subiu");
    assert_eq!(envios[0].cabecalho("content-type"), Some("image/jpeg"));
    let subida = image::load_from_memory_with_format(&jpeg, image::ImageFormat::Jpeg)
        .expect("é JPEG")
        .into_rgb8();
    assert_eq!(
        subida.dimensions(),
        (conversa_dados::LADO_DO_AVATAR, conversa_dados::LADO_DO_AVATAR)
    );
    for (x, y) in [(2, 2), (128, 128), (253, 253), (2, 253), (253, 2)] {
        let [r, g, b] = subida.get_pixel(x, y).0;
        assert!(
            g > 150 && r < 60 && b < 60,
            "({x}, {y}) não é o verde do meio: {r} {g} {b}"
        );
    }
    assert_eq!(
        cenario.falsos.status(&enviado.identificador),
        Some(1),
        "concluído (S19)"
    );
    // O arquivo que não é imagem nem sobe.
    let antes = cenario.servidor.recebidas().len();
    let (texto, _) = cenario.arquivo("nota.png", b"isto nao e uma imagem");
    assert_eq!(
        cenario.anexos().enviar_imagem_do_grupo(&texto).await.map(|(e, _)| e),
        Err(ErroAnexo::ImagemIlegivel)
    );
    assert_eq!(cenario.servidor.recebidas().len(), antes);
    assert_eq!(cenario.anexos().envios_ativos(), 0);
}

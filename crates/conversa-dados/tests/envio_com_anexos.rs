//! Teste da 4.2 e da 4.3 (`TODO.md`, FC-400 e FC-401; ≈ K `EnvioMensagensTest.kt`, os casos com
//! anexo): a mensagem com arquivos na fila de envio (3.9), com o banco local, as rotas de anexo e o
//! armazenamento falsos (`AnexosFalsos`) e o `PUT /mensagem` falso. Os arquivos ficam numa pasta
//! temporária.
//! - a otimista aparece na hora com os arquivos do computador (`local:`); eles sobem antes do `PUT
//!   /mensagem`, que leva o texto e depois os arquivos, na ordem escolhida, pelo identificador; a
//!   real troca a otimista; o progresso chega a 100% e sai;
//! - um arquivo que sumiu derruba a mensagem inteira (`falhou`), sem `PUT /mensagem`;
//! - a rede que cai no meio do segundo arquivo: o primeiro, que subiu, não sobe de novo (o
//!   identificador ficou na fila), e a mensagem sai quando a rede volta;
//! - a resposta de postagem com arquivos (4.3) fica embaixo da postagem, fora do fluxo, e o `PUT
//!   /mensagem` leva a postagem, o texto e os arquivos, nessa ordem;
//! - a resposta a uma mensagem (7.4, FC-502) leva a `mensagem_referencia` e a otimista já cita a
//!   respondida; com a gravação, o áudio vai antes do texto; a respondida ainda saindo não vira
//!   citação;
//! - o encaminhamento (7.9, FC-506) leva os conteúdos da original renumerados e a referência de
//!   tipo 2, sem subir os anexos de novo;
//! - sem texto e sem arquivo, nada vai;
//! - o áudio (4.19, FC-421): a duração e a onda medidas vão no `PUT /anexo` e na otimista, e a
//!   tentativa seguinte não mede de novo; a medida da conta que saiu no meio não grava na mensagem
//!   da seguinte, e o áudio dela não sobe.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{
    AnexoLocal, ConfigDoAudio, ConfigDoEnvio, ConfigDoNucleo, DadosDoAudio, ErroEnvio, ListaDeMensagens,
    MedidorDeAudio, Nucleo, ParteDoEnvio, TAMANHO_MAXIMO_PARA_MEDIR, resumir,
};
use conversa_modelo::Segredo;
use conversa_modelo::mensagem::{Conteudo, Mensagem, StatusTranscricao, TipoConteudo, TipoReferencia};
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{AnexosFalsos, RelogioControlado, RespostaFalsa, ServidorHttpFalso};
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::macros::datetime;
use tokio::sync::watch;

const EU: i64 = 7;
const CONVERSA: i64 = 42;
const PRAZO: Duration = Duration::from_secs(10);
const AGORA: OffsetDateTime = datetime!(2026-11-14 10:00:00 UTC);
const PRIMEIRO_ID: i64 = 301;
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x02\0\0\0\x02";
/// O `PUT /mensagem` responde depois disto: o teste vê o progresso em 100% antes da troca.
const DEMORA_DA_MENSAGEM: Duration = Duration::from_millis(300);

struct Servidor {
    http: ServidorHttpFalso,
    falsos: AnexosFalsos,
    /// Os corpos do `PUT /mensagem`, na ordem.
    mensagens: Arc<Mutex<Vec<Value>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let falsos = AnexosFalsos::novo(&http);
        let mensagens: Arc<Mutex<Vec<Value>>> = Arc::default();
        http.despachar({
            let falsos = falsos.clone();
            let mensagens = Arc::clone(&mensagens);
            move |r| {
                if let Some(resposta) = falsos.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/mensagem") => {
                        let corpo: Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                        let mut mensagens = mensagens.lock().expect("mensagens");
                        mensagens.push(corpo);
                        let id = PRIMEIRO_ID + mensagens.len() as i64 - 1;
                        Some(
                            RespostaFalsa::json(
                                200,
                                &json!({"id": id, "usuario_id": EU, "conversa_id": CONVERSA,
                                    "inserida": "2026-11-14T10:00:01.000Z", "visivel_em": null})
                                .to_string(),
                            )
                            .com_atraso(DEMORA_DA_MENSAGEM),
                        )
                    }
                    // A real não vem: fica a otimista com o id real (e os identificadores).
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, "[]")),
                    _ => None,
                }
            }
        });
        Self {
            http,
            falsos,
            mensagens,
        }
    }

    fn mensagens(&self) -> Vec<Value> {
        self.mensagens.lock().expect("mensagens").clone()
    }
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

async fn montar(servidor: &Servidor, banco: Arc<Banco>) -> Nucleo {
    montar_com(servidor, banco, None).await
}

/// O núcleo com o `medidor` dos áudios (4.19).
async fn montar_com(servidor: &Servidor, banco: Arc<Banco>, medidor: Option<Arc<dyn MedidorDeAudio>>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(banco),
            relogio: Some(Arc::new(RelogioControlado::em(AGORA))),
            envio: ConfigDoEnvio {
                primeira_espera: Duration::from_millis(50),
                espera_maxima: Duration::from_millis(200),
            },
            audio: ConfigDoAudio {
                medidor,
                ..ConfigDoAudio::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo.sessao().salvar(sessao()).await;
    let mut usuario = nucleo.usuario();
    tokio::time::timeout(PRAZO, usuario.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
    nucleo
}

fn arquivo(pasta: &Path, nome: &str, conteudo: &[u8]) -> (PathBuf, AnexoLocal) {
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, conteudo).expect("grava");
    let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
    (caminho, anexo)
}

async fn esperar(
    lista: &mut watch::Receiver<Option<ListaDeMensagens>>,
    pronto: impl Fn(&[Mensagem]) -> bool,
) -> ListaDeMensagens {
    let espera = async {
        loop {
            {
                let atual = lista.borrow_and_update();
                if let Some(mensagens) = atual.as_ref()
                    && pronto(mensagens)
                {
                    return Arc::clone(mensagens);
                }
            }
            lista.changed().await.expect("a observação continua");
        }
    };
    tokio::time::timeout(PRAZO, espera)
        .await
        .expect("a lista não chegou ao esperado")
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(
            tokio::time::Instant::now() < prazo,
            "não aconteceu a tempo: {descricao}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn conteudos(mensagem: &Mensagem) -> Vec<(i32, TipoConteudo, String)> {
    mensagem
        .conteudos
        .iter()
        .map(|c| (c.ordem, c.tipo, c.conteudo.clone()))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mensagem_com_arquivos_mostra_os_locais_sobe_e_vai_na_ordem() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let mut progresso = envio.progresso();
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (foto, anexo_foto) = arquivo(pasta.path(), "foto.png", PNG);
    let pdf_dados: Vec<u8> = (0..300_000u32).map(|i| (i % 253) as u8).collect();
    let (pdf, anexo_pdf) = arquivo(pasta.path(), "contrato.pdf", &pdf_dados);

    // Sem texto e sem arquivo, nada vai.
    assert_eq!(
        envio.enviar_com_anexos(CONVERSA, "  ", Vec::new()).await,
        Err(ErroEnvio::Vazia)
    );
    let id_local = envio
        .enviar_com_anexos(CONVERSA, " veja os dois ", vec![anexo_foto, anexo_pdf])
        .await
        .expect("na fila");

    // A otimista, na hora: o texto e os dois arquivos do computador, na ordem escolhida.
    let antes = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = antes.iter().find(|m| m.id == id_local).expect("a otimista");
    assert!(otimista.enviando);
    assert_eq!(
        conteudos(otimista),
        vec![
            (1, TipoConteudo::Texto, "veja os dois".into()),
            (2, TipoConteudo::Imagem, format!("local:{}", foto.display())),
            (3, TipoConteudo::Arquivo, format!("local:{}", pdf.display())),
        ]
    );
    assert_eq!(
        (
            otimista.conteudos[2].nome.as_str(),
            otimista.conteudos[2].extensao.as_str()
        ),
        ("contrato.pdf", "pdf")
    );

    // Os arquivos sobem; o progresso chega a 100% (o PUT /mensagem demora) e sai com a troca.
    tokio::time::timeout(PRAZO, progresso.wait_for(|p| p.get(&id_local) == Some(&1.0)))
        .await
        .expect("o progresso chegou a 100%")
        .expect("vivo");
    let id_foto = resumir(&foto).expect("resumo").0;
    let id_pdf = resumir(&pdf).expect("resumo").0;
    let real = esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    let real = real.iter().find(|m| m.id == PRIMEIRO_ID).expect("a real");
    assert!(!real.enviando && !real.falhou);
    assert_eq!(
        conteudos(real),
        vec![
            (1, TipoConteudo::Texto, "veja os dois".into()),
            (2, TipoConteudo::Imagem, id_foto.clone()),
            (3, TipoConteudo::Arquivo, id_pdf.clone()),
        ]
    );
    tokio::time::timeout(PRAZO, progresso.wait_for(|p| !p.contains_key(&id_local)))
        .await
        .expect("o progresso saiu")
        .expect("vivo");
    // O PUT /mensagem: o texto e os arquivos pelo identificador, na ordem.
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA, "conteudos": [
            {"ordem": 1, "tipo": 1, "conteudo": "veja os dois"},
            {"ordem": 2, "tipo": 2, "conteudo": id_foto},
            {"ordem": 3, "tipo": 3, "conteudo": id_pdf},
        ]})]
    );
    // Cada arquivo subiu antes da mensagem, uma vez, e foi confirmado.
    assert_eq!(servidor.falsos.envios(), 2);
    assert_eq!(servidor.falsos.status(&id_foto), Some(1));
    assert_eq!(servidor.falsos.status(&id_pdf), Some(1));
    let ordem: Vec<String> = servidor
        .http
        .recebidas()
        .iter()
        .filter(|r| r.metodo == "PUT")
        .map(|r| r.caminho().to_owned())
        .collect();
    assert_eq!(ordem.last().map(String::as_str), Some("/api/mensagem"), "{ordem:?}");
    assert!(banco.envios_pendentes().expect("fila").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_legenda_da_camera_vai_depois_da_foto() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (foto, anexo_foto) = arquivo(pasta.path(), "foto-1.jpg", PNG);

    // A foto e a legenda (4.24): o arquivo primeiro, o texto depois, na otimista e no PUT.
    let id_local = envio
        .enviar_com_legenda(CONVERSA, None, vec![anexo_foto], " olha isso ")
        .await
        .expect("na fila");
    let antes = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = antes.iter().find(|m| m.id == id_local).expect("a otimista");
    assert_eq!(
        conteudos(otimista),
        vec![
            (1, TipoConteudo::Imagem, format!("local:{}", foto.display())),
            (2, TipoConteudo::Texto, "olha isso".into()),
        ]
    );
    let id_foto = resumir(&foto).expect("resumo").0;
    esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA, "conteudos": [
            {"ordem": 1, "tipo": 2, "conteudo": id_foto},
            {"ordem": 2, "tipo": 1, "conteudo": "olha isso"},
        ]})]
    );

    // Sem legenda, só a foto.
    let (_, outra) = arquivo(pasta.path(), "foto-2.jpg", b"\x89PNG\r\n\x1a\n outra");
    let segunda = envio
        .enviar_com_legenda(CONVERSA, None, vec![outra], "  ")
        .await
        .expect("na fila");
    let depois = esperar(&mut lista, |l| l.iter().any(|m| m.id == segunda)).await;
    let so_a_foto = depois.iter().find(|m| m.id == segunda).expect("a otimista");
    assert_eq!(so_a_foto.conteudos.len(), 1);
    assert_eq!(
        (so_a_foto.conteudos[0].ordem, so_a_foto.conteudos[0].tipo),
        (1, TipoConteudo::Imagem)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn as_partes_do_campo_rico_vao_na_ordem_do_campo() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (foto, anexo_foto) = arquivo(pasta.path(), "foto-1.jpg", PNG);

    // O campo rico (ENV-21, ENV-28): o texto, a foto no meio, o resto do texto, a figurinha e o
    // código, cada um um conteúdo, na ordem do campo; o texto vazio entre as peças sai.
    let partes = vec![
        ParteDoEnvio::Texto(" antes ".into()),
        ParteDoEnvio::Arquivo(anexo_foto),
        ParteDoEnvio::Texto("  ".into()),
        ParteDoEnvio::Texto("depois".into()),
        ParteDoEnvio::Figurinha("noto/fogo".into()),
        ParteDoEnvio::Figurinha("noto/nao-existe".into()),
        ParteDoEnvio::Texto("```rust\nfn main() {}\n```".into()),
    ];
    let id_local = envio
        .enviar_em_partes(CONVERSA, partes, None, None, None, None)
        .await
        .expect("na fila");
    let antes = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = antes.iter().find(|m| m.id == id_local).expect("a otimista");
    assert_eq!(
        conteudos(otimista),
        vec![
            (1, TipoConteudo::Texto, "antes".into()),
            (2, TipoConteudo::Imagem, format!("local:{}", foto.display())),
            (3, TipoConteudo::Texto, "depois".into()),
            (4, TipoConteudo::Figurinha, "noto/fogo".into()),
            (5, TipoConteudo::Texto, "```rust\nfn main() {}\n```".into()),
        ]
    );
    let id_foto = resumir(&foto).expect("resumo").0;
    esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA, "conteudos": [
            {"ordem": 1, "tipo": 1, "conteudo": "antes"},
            {"ordem": 2, "tipo": 2, "conteudo": id_foto},
            {"ordem": 3, "tipo": 1, "conteudo": "depois"},
            {"ordem": 4, "tipo": 7, "conteudo": "noto/fogo"},
            {"ordem": 5, "tipo": 1, "conteudo": "```rust\nfn main() {}\n```"},
        ]})]
    );
    // Só partes vazias: nada vai.
    let vazia = envio
        .enviar_em_partes(CONVERSA, vec![ParteDoEnvio::Texto(" ".into())], None, None, None, None)
        .await;
    assert_eq!(vazia, Err(ErroEnvio::Vazia));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_arquivo_que_sumiu_derruba_a_mensagem_inteira() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let progresso = envio.progresso();
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (_, primeiro) = arquivo(pasta.path(), "a.png", PNG);
    let (sumiu, segundo) = arquivo(pasta.path(), "b.txt", b"vai sumir");
    std::fs::remove_file(&sumiu).expect("apaga");
    let id_local = envio
        .enviar_com_anexos(CONVERSA, "", vec![primeiro, segundo])
        .await
        .expect("na fila");
    let falhou = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local && m.falhou)).await;
    let otimista = falhou.iter().find(|m| m.id == id_local).expect("a otimista");
    assert!(!otimista.enviando);
    // Sem texto: os arquivos começam na ordem 1.
    assert_eq!(otimista.conteudos.iter().map(|c| c.ordem).collect::<Vec<_>>(), [1, 2]);
    assert!(servidor.mensagens().is_empty(), "a mensagem foi sem o arquivo");
    esperar_que("o progresso saiu", || !progresso.borrow().contains_key(&id_local)).await;
    // Fica na fila, para o "Reenviar" ou o "Apagar".
    assert_eq!(banco.envios_pendentes().expect("fila").len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_rede_no_meio_o_arquivo_que_subiu_nao_sobe_de_novo() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (primeiro_caminho, primeiro) = arquivo(pasta.path(), "um.png", PNG);
    let (segundo_caminho, segundo) = arquivo(pasta.path(), "dois.bin", &[9u8; 70_000]);
    let id_um = resumir(&primeiro_caminho).expect("resumo").0;
    let id_dois = resumir(&segundo_caminho).expect("resumo").0;
    // O segundo arquivo pega a rede caída (o primeiro passa).
    servidor.http.despachar({
        let falsos = servidor.falsos.clone();
        let mensagens = Arc::clone(&servidor.mensagens);
        let cortados = Arc::new(Mutex::new(0));
        let id_dois = id_dois.clone();
        move |r| {
            if r.metodo == "PUT" && r.caminho().ends_with(&id_dois) {
                let mut cortados = cortados.lock().expect("cortados");
                if *cortados < 2 {
                    *cortados += 1;
                    return Some(RespostaFalsa::fechar_sem_responder());
                }
            }
            if let Some(resposta) = falsos.responder(r) {
                return Some(resposta);
            }
            match (r.metodo.as_str(), r.caminho()) {
                ("PUT", "/api/mensagem") => {
                    let corpo: Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                    mensagens.lock().expect("mensagens").push(corpo);
                    Some(RespostaFalsa::json(
                        200,
                        &json!({"id": PRIMEIRO_ID, "usuario_id": EU, "conversa_id": CONVERSA,
                            "inserida": "2026-11-14T10:00:01.000Z", "visivel_em": null})
                        .to_string(),
                    ))
                }
                ("GET", "/api/mensagens") | ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, "[]")),
                _ => None,
            }
        }
    });
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let envio = nucleo.envio().expect("com banco");
    let id_local = envio
        .enviar_com_anexos(CONVERSA, "dois arquivos", vec![primeiro, segundo])
        .await
        .expect("na fila");
    // A rede caiu duas vezes no segundo; na terceira, ele vai pela URL desta sessão.
    esperar_que("a mensagem foi", || !servidor.mensagens().is_empty()).await;
    assert_eq!(
        servidor.http.recebidas_em("PUT", "/api/anexo").len(),
        4,
        "o primeiro uma vez e o segundo três (o servidor diz pendente nas duas últimas)"
    );
    let envios_do_um = servidor
        .http
        .recebidas()
        .iter()
        .filter(|r| r.metodo == "PUT" && r.caminho().ends_with(&id_um))
        .count();
    assert_eq!(envios_do_um, 1, "o primeiro subiu de novo");
    assert_eq!(servidor.falsos.status(&id_dois), Some(1));
    // Sem rede, sem tentativa contada: a mensagem não ficou como falhou.
    let corpo = &servidor.mensagens()[0];
    assert_eq!(corpo["conteudos"][1]["conteudo"], id_um.as_str());
    assert_eq!(corpo["conteudos"][2]["conteudo"], id_dois.as_str());
    esperar_que("a fila vazia", || banco.envios_pendentes().expect("fila").is_empty()).await;
    let _ = id_local;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_de_postagem_leva_os_arquivos_depois_do_texto_e_fica_embaixo_dela() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut respostas = observacao.assinar_respostas();
    let lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (foto, anexo_foto) = arquivo(pasta.path(), "foto.png", PNG);
    let (nota, anexo_nota) = arquivo(pasta.path(), "nota.txt", b"a nota da reuniao");
    let id_local = envio
        .responder_postagem_com_anexos(CONVERSA, 77, " as fotos ", vec![anexo_foto, anexo_nota])
        .await
        .expect("na fila");

    // A otimista fica embaixo da postagem, com os arquivos depois do texto, e não no fluxo.
    let embaixo = tokio::time::timeout(PRAZO, respostas.wait_for(|r| r.iter().any(|m| m.id == id_local)))
        .await
        .expect("a resposta embaixo da postagem")
        .expect("vivo")
        .clone();
    let otimista = embaixo.iter().find(|m| m.id == id_local).expect("a otimista");
    assert_eq!(
        conteudos(otimista),
        vec![
            (1, TipoConteudo::Texto, "as fotos".into()),
            (2, TipoConteudo::Imagem, format!("local:{}", foto.display())),
            (3, TipoConteudo::Arquivo, format!("local:{}", nota.display())),
        ]
    );
    assert!(
        !lista
            .borrow()
            .as_ref()
            .is_some_and(|l| l.iter().any(|m| m.id == id_local)),
        "a resposta não entra no fluxo do chat"
    );

    // O PUT /mensagem com a postagem e os arquivos pelo identificador, depois do texto.
    esperar_que("a resposta foi", || servidor.mensagens().len() == 1).await;
    let id_foto = resumir(&foto).expect("resumo").0;
    let id_nota = resumir(&nota).expect("resumo").0;
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA, "postagem_id": 77, "conteudos": [
            {"ordem": 1, "tipo": 1, "conteudo": "as fotos"},
            {"ordem": 2, "tipo": 2, "conteudo": id_foto},
            {"ordem": 3, "tipo": 3, "conteudo": id_nota},
        ]})]
    );
    assert_eq!(servidor.falsos.envios(), 2);
    esperar_que("a fila vazia", || banco.envios_pendentes().expect("fila").is_empty()).await;
}

/// A mensagem respondida (7.4): a do Bruno, com um texto.
fn citada(id: i64) -> Mensagem {
    Mensagem {
        id,
        remetente_id: 8,
        remetente: "Bruno".into(),
        conversa_id: CONVERSA,
        inserida: datetime!(2026-11-14 09:40:00 UTC),
        visivel_em: None,
        excluida_em: None,
        referencia: None,
        recebida: true,
        visualizada: true,
        reproduzida: false,
        conteudos: vec![Conteudo {
            id: Some(900),
            ordem: 1,
            tipo: TipoConteudo::Texto,
            conteudo: "Você vem amanhã?".into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }],
        reacoes: Vec::new(),
        enviando: false,
        falhou: false,
        postagem: None,
        confirmacao: None,
        postagem_id: None,
        pastas: Vec::new(),
    }
}

/// A resposta a uma mensagem (7.4, FC-502): o `PUT /mensagem` leva a `mensagem_referencia {tipo:
/// 1, origem_mensagem_id}` e os arquivos depois do texto; a otimista já cita a respondida, antes
/// de o servidor responder.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_a_uma_mensagem_leva_a_referencia_e_a_otimista_ja_cita() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (nota, anexo_nota) = arquivo(pasta.path(), "nota.txt", b"a nota da reuniao");
    let id_local = envio
        .responder_mensagem(CONVERSA, &citada(250), " vou sim ", vec![anexo_nota], false)
        .await
        .expect("na fila");

    let mensagens = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = mensagens.iter().find(|m| m.id == id_local).expect("a otimista");
    let referencia = otimista.referencia.as_ref().expect("a otimista já cita");
    assert_eq!(referencia.tipo, TipoReferencia::Resposta);
    let respondida = referencia.mensagem.as_deref().expect("a respondida");
    assert_eq!((respondida.id, respondida.remetente.as_str()), (250, "Bruno"));
    assert_eq!(respondida.conteudos[0].conteudo, "Você vem amanhã?");
    assert!(servidor.mensagens().is_empty(), "a citação vem antes do servidor");

    esperar_que("a resposta foi", || servidor.mensagens().len() == 1).await;
    let id_nota = resumir(&nota).expect("resumo").0;
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA,
        "mensagem_referencia": {"tipo": 1, "origem_mensagem_id": 250},
        "conteudos": [
            {"ordem": 1, "tipo": 1, "conteudo": "vou sim"},
            {"ordem": 2, "tipo": 3, "conteudo": id_nota},
        ]})]
    );
    esperar_que("a fila vazia", || banco.envios_pendentes().expect("fila").is_empty()).await;
    // A real troca a otimista com o id do servidor e a citação continua.
    let mensagens = esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    let real = mensagens.iter().find(|m| m.id == PRIMEIRO_ID).expect("a real");
    assert_eq!(
        real.referencia
            .as_ref()
            .and_then(|r| r.mensagem.as_deref())
            .map(|m| m.id),
        Some(250)
    );
}

/// A gravação respondendo (7.4 com a 4.20): o áudio vai antes do texto, com a referência; a
/// respondida que ainda está saindo (o id local, negativo) não vira citação (W `respostaMsg.id >
/// 0`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gravacao_responde_e_a_otimista_ainda_saindo_nao_vira_citacao() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (foto, anexo_foto) = arquivo(pasta.path(), "foto.png", PNG);
    envio
        .responder_mensagem(CONVERSA, &citada(250), "a foto", vec![anexo_foto], true)
        .await
        .expect("na fila");
    esperar_que("a primeira foi", || servidor.mensagens().len() == 1).await;
    let id_foto = resumir(&foto).expect("resumo").0;
    assert_eq!(
        servidor.mensagens()[0],
        json!({"conversa_id": CONVERSA,
        "mensagem_referencia": {"tipo": 1, "origem_mensagem_id": 250},
        "conteudos": [
            {"ordem": 1, "tipo": 2, "conteudo": id_foto},
            {"ordem": 2, "tipo": 1, "conteudo": "a foto"},
        ]})
    );

    let id_local = envio
        .responder_mensagem(CONVERSA, &citada(-4), "e esta?", Vec::new(), false)
        .await
        .expect("na fila");
    let mensagens = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = mensagens.iter().find(|m| m.id == id_local).expect("a otimista");
    assert!(otimista.referencia.is_none(), "sem o id do servidor, sem citação");
    esperar_que("a segunda foi", || servidor.mensagens().len() == 2).await;
    assert_eq!(
        servidor.mensagens()[1],
        json!({"conversa_id": CONVERSA, "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "e esta?"}]})
    );
}

/// O fecho da Etapa 3 (TODO 3.24, registro `2026-11-15-07`): a conta sai com um arquivo subindo,
/// e outra entra e manda uma mensagem, que pega a mesma id local (o banco vazio recomeça do -1).
/// Quando o arquivo da conta que saiu termina de subir, nada dela grava na fila da outra (o
/// identificador do arquivo, a tentativa, o "falhou"), a mensagem dela não vai com o token da outra,
/// e a da outra sai como foi escrita.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conta_que_sai_com_o_arquivo_subindo_nao_mexe_na_fila_da_seguinte() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (_, anexo) = arquivo(pasta.path(), "da-ana.bin", &[7u8; 90_000]);
    // O `PUT /anexo` do arquivo demora: a conta sai enquanto ele sobe.
    servidor.http.despachar({
        let falsos = servidor.falsos.clone();
        let mensagens = Arc::clone(&servidor.mensagens);
        move |r| {
            if r.metodo == "PUT" && r.caminho() == "/api/anexo" {
                return falsos
                    .responder(r)
                    .map(|resposta| resposta.com_atraso(Duration::from_millis(800)));
            }
            if let Some(resposta) = falsos.responder(r) {
                return Some(resposta);
            }
            match (r.metodo.as_str(), r.caminho()) {
                ("PUT", "/api/mensagem") => {
                    let corpo: Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                    let mut mensagens = mensagens.lock().expect("mensagens");
                    mensagens.push(corpo);
                    let id = PRIMEIRO_ID + mensagens.len() as i64 - 1;
                    Some(RespostaFalsa::json(
                        200,
                        &json!({"id": id, "usuario_id": 8, "conversa_id": CONVERSA,
                            "inserida": "2026-11-14T10:00:01.000Z", "visivel_em": null})
                        .to_string(),
                    ))
                }
                ("GET", "/api/mensagens") | ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, "[]")),
                _ => None,
            }
        }
    });
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let envio = nucleo.envio().expect("com banco");
    let da_ana = envio
        .enviar_com_anexos(CONVERSA, "a mensagem da Ana", vec![anexo])
        .await
        .expect("na fila");
    esperar_que("o arquivo da Ana subindo", || {
        !servidor.http.recebidas_em("PUT", "/api/anexo").is_empty()
    })
    .await;

    // A Ana sai, e a barra do arquivo dela some na hora (ele ainda sobe), e não volta: o Bruno
    // entra e escreve na mesma conversa, com a mesma id local.
    nucleo.sair_da_conta().await;
    assert!(
        envio.progresso().borrow().is_empty(),
        "a barra da Ana sai com ela: {:?}",
        envio.progresso().borrow()
    );
    let barra_depois = Arc::new(Mutex::new(Vec::new()));
    let vigia = tokio::spawn({
        let mut progresso = envio.progresso();
        let barra_depois = Arc::clone(&barra_depois);
        async move {
            while progresso.changed().await.is_ok() {
                let agora = progresso.borrow_and_update().clone();
                if !agora.is_empty() {
                    barra_depois.lock().expect("a barra").push(agora);
                }
            }
        }
    });
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-8".to_string()),
            usuario_id: 8,
            nome: "Bruno Lima".into(),
            ..sessao()
        })
        .await;
    let mut usuario = nucleo.usuario();
    tokio::time::timeout(PRAZO, usuario.wait_for(|u| *u == Some(8)))
        .await
        .expect("o Bruno na sessão")
        .expect("o estado existe");
    let do_bruno = envio
        .enviar_texto(CONVERSA, "a mensagem do Bruno")
        .await
        .expect("na fila");
    assert_eq!(do_bruno, da_ana, "o banco vazio recomeça as ids locais");

    // O arquivo da Ana termina de subir; só a do Bruno vai, como ele escreveu.
    esperar_que("a mensagem do Bruno foi", || !servidor.mensagens().is_empty()).await;
    esperar_que("a fila vazia", || banco.envios_pendentes().expect("fila").is_empty()).await;
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA, "conteudos": [
            {"ordem": 1, "tipo": 1, "conteudo": "a mensagem do Bruno"},
        ]})],
        "nada da Ana foi com o token do Bruno"
    );
    let real = banco
        .mensagem(PRIMEIRO_ID)
        .expect("lê")
        .expect("a do Bruno, com o id real");
    assert_eq!(
        real.conteudos.iter().map(|c| c.conteudo.as_str()).collect::<Vec<_>>(),
        ["a mensagem do Bruno"]
    );
    assert!(!real.mensagem.falhou);
    vigia.abort();
    assert!(envio.progresso().borrow().is_empty(), "a barra do arquivo da Ana sumiu");
    assert_eq!(
        *barra_depois.lock().expect("a barra"),
        Vec::<std::collections::BTreeMap<i64, f32>>::new(),
        "a barra do arquivo da Ana não aparece na mensagem do Bruno"
    );
}

/// O medidor falso dos áudios (4.19): conta as vezes e devolve sempre a mesma medida.
struct MedidorFalso {
    vezes: AtomicUsize,
    medida: Option<DadosDoAudio>,
}

impl MedidorDeAudio for MedidorFalso {
    fn medir(&self, _caminho: &Path, _extensao: &str) -> Option<DadosDoAudio> {
        self.vezes.fetch_add(1, Ordering::SeqCst);
        self.medida.clone()
    }
}

/// A duração e a onda de cada `PUT /anexo` do `identificador`, na ordem.
fn medidas_enviadas(servidor: &Servidor, identificador: &str) -> Vec<(Value, Value)> {
    servidor
        .http
        .recebidas_em("PUT", "/api/anexo")
        .iter()
        .filter_map(|r| serde_json::from_str::<Value>(r.corpo_texto().unwrap_or_default()).ok())
        .filter(|corpo| corpo["identificador"] == identificador)
        .map(|corpo| (corpo["duracao"].clone(), corpo["intensidade"].clone()))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_audio_vai_com_a_duracao_e_a_onda_medidas_e_a_otimista_ja_mostra() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let medidor = Arc::new(MedidorFalso {
        vezes: AtomicUsize::new(0),
        medida: Some(DadosDoAudio {
            duracao: Some(3.25),
            intensidade: Some(vec![5, 50, 100]),
        }),
    });
    let nucleo = montar_com(&servidor, Arc::clone(&banco), Some(medidor.clone())).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (audio, anexo_audio) = arquivo(pasta.path(), "recado.mp3", b"ID3\x04\0\0\0\0\0\0 o som");
    let (foto, anexo_foto) = arquivo(pasta.path(), "foto.png", PNG);
    assert_eq!(anexo_audio.tipo, TipoConteudo::Audio);
    // A primeira subida do áudio cai no meio: a tentativa seguinte usa a medida da otimista.
    servidor.falsos.cortar_o_proximo_envio();
    let id_local = envio
        .enviar_com_anexos(CONVERSA, "", vec![anexo_audio, anexo_foto])
        .await
        .expect("na fila");

    // A otimista mostra a duração e a onda antes de o servidor responder (o `PUT /mensagem` demora).
    let antes = esperar(&mut lista, |l| {
        l.iter()
            .any(|m| m.id == id_local && m.conteudos.first().is_some_and(|c| c.duracao.is_some()))
    })
    .await;
    let otimista = antes.iter().find(|m| m.id == id_local).expect("a otimista");
    assert!(otimista.enviando);
    let c = &otimista.conteudos[0];
    assert_eq!((c.duracao, c.intensidade.clone()), (Some(3.25), Some(vec![5, 50, 100])));
    assert_eq!(otimista.conteudos[1].duracao, None, "a foto não tem duração");

    // A real (a otimista com o id real, o `GET /mensagens` vem vazio) continua com as duas.
    let real = esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    let real = real.iter().find(|m| m.id == PRIMEIRO_ID).expect("a real");
    let c = &real.conteudos[0];
    assert_eq!((c.duracao, c.intensidade.clone()), (Some(3.25), Some(vec![5, 50, 100])));

    // O `PUT /anexo` do áudio leva as duas nas duas tentativas; o da foto, nenhuma. Só o áudio
    // foi medido, e uma vez.
    let id_audio = resumir(&audio).expect("resumo").0;
    let id_foto = resumir(&foto).expect("resumo").0;
    let medida = (json!(3.25), json!([5, 50, 100]));
    assert_eq!(medidas_enviadas(&servidor, &id_audio), [medida.clone(), medida]);
    assert_eq!(medidas_enviadas(&servidor, &id_foto), [(Value::Null, Value::Null)]);
    assert_eq!(medidor.vezes.load(Ordering::SeqCst), 1);
    esperar_que("a fila vazia", || banco.envios_pendentes().expect("fila").is_empty()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_audio_que_nao_se_mede_vai_sem_a_duracao_e_a_onda() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let medidor = Arc::new(MedidorFalso {
        vezes: AtomicUsize::new(0),
        medida: None,
    });
    let nucleo = montar_com(&servidor, Arc::clone(&banco), Some(medidor.clone())).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (audio, anexo_audio) = arquivo(pasta.path(), "recado.mp3", b"ID3\x04\0\0\0 estragado");
    envio
        .enviar_com_anexos(CONVERSA, "", vec![anexo_audio])
        .await
        .expect("na fila");
    let real = esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    let real = real.iter().find(|m| m.id == PRIMEIRO_ID).expect("a real");
    assert_eq!(
        (real.conteudos[0].duracao, real.conteudos[0].intensidade.clone()),
        (None, None)
    );
    let id_audio = resumir(&audio).expect("resumo").0;
    assert_eq!(medidas_enviadas(&servidor, &id_audio), [(Value::Null, Value::Null)]);
    assert_eq!(medidor.vezes.load(Ordering::SeqCst), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn so_o_audio_ate_30_mib_e_medido() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let medidor = Arc::new(MedidorFalso {
        vezes: AtomicUsize::new(0),
        medida: Some(DadosDoAudio {
            duracao: Some(1.5),
            intensidade: Some(vec![100]),
        }),
    });
    let nucleo = montar_com(&servidor, banco, Some(medidor.clone())).await;
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (_, mut audio) = arquivo(pasta.path(), "recado.mp3", b"ID3\x04\0\0\0 o som");
    let (_, foto) = arquivo(pasta.path(), "foto.png", PNG);
    let anexos = nucleo.anexos();
    // O tamanho é o que a fila guardou do arquivo: o limite vale por ele, sem ler o disco.
    audio.tamanho = TAMANHO_MAXIMO_PARA_MEDIR;
    assert_eq!(anexos.medir_o_audio(&audio).await.and_then(|m| m.duracao), Some(1.5));
    audio.tamanho = TAMANHO_MAXIMO_PARA_MEDIR + 1;
    assert!(anexos.medir_o_audio(&audio).await.is_none(), "grande demais");
    assert!(anexos.medir_o_audio(&foto).await.is_none(), "não é áudio");
    // A gravação (tipo 5) também.
    audio.tamanho = 10;
    audio.tipo = TipoConteudo::GravacaoAudio;
    assert!(anexos.medir_o_audio(&audio).await.is_some());
    assert_eq!(medidor.vezes.load(Ordering::SeqCst), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn subindo_de_primeira_a_real_tambem_leva_a_medida() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let medidor = Arc::new(MedidorFalso {
        vezes: AtomicUsize::new(0),
        medida: Some(DadosDoAudio {
            duracao: Some(7.5),
            intensidade: Some(vec![20, 100]),
        }),
    });
    let nucleo = montar_com(&servidor, Arc::clone(&banco), Some(medidor)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (_, anexo_audio) = arquivo(pasta.path(), "recado.mp3", b"ID3\x04\0\0\0 de primeira");
    envio
        .enviar_com_anexos(CONVERSA, "", vec![anexo_audio])
        .await
        .expect("na fila");
    // O `GET /mensagens` vem vazio: a real é a otimista lida antes da subida, com o id real; a
    // medida feita na mesma passada vai junto.
    let real = esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    let real = real.iter().find(|m| m.id == PRIMEIRO_ID).expect("a real");
    assert_eq!(
        (real.conteudos[0].duracao, real.conteudos[0].intensidade.clone()),
        (Some(7.5), Some(vec![20, 100]))
    );
}

/// O medidor que só termina quando o teste solta: a conta sai no meio da medida.
struct MedidorLento {
    comecou: AtomicUsize,
    sinal: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl MedidorDeAudio for MedidorLento {
    fn medir(&self, _caminho: &Path, _extensao: &str) -> Option<DadosDoAudio> {
        self.comecou.fetch_add(1, Ordering::SeqCst);
        let _ = self.sinal.lock().expect("o sinal").recv_timeout(PRAZO);
        Some(DadosDoAudio {
            duracao: Some(7.5),
            intensidade: Some(vec![20, 100]),
        })
    }
}

/// A junção da rodada 2 (o fecho da Etapa 3 do lote C com a 4.19 do lote B; registro
/// `2026-11-15-11`): a conta sai enquanto o áudio dela é medido, e a seguinte manda uma mensagem
/// com a mesma id local. A medida que chega depois não grava na mensagem da seguinte, e o áudio da
/// conta que saiu não sobe com a sessão da seguinte.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_medida_do_audio_da_conta_que_saiu_nao_grava_na_mensagem_da_seguinte() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let (soltar, sinal) = std::sync::mpsc::channel();
    let medidor = Arc::new(MedidorLento {
        comecou: AtomicUsize::new(0),
        sinal: Mutex::new(sinal),
    });
    let nucleo = montar_com(&servidor, Arc::clone(&banco), Some(medidor.clone())).await;
    let envio = nucleo.envio().expect("com banco");
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let (_, anexo) = arquivo(pasta.path(), "recado.mp3", b"ID3\x04\0\0\0 o som da Ana");
    let da_ana = envio
        .enviar_com_anexos(CONVERSA, "", vec![anexo])
        .await
        .expect("na fila");
    esperar_que("a medida do áudio da Ana começou", || {
        medidor.comecou.load(Ordering::SeqCst) == 1
    })
    .await;

    // A Ana sai no meio da medida; o Bruno entra e escreve na mesma conversa, com a mesma id local.
    nucleo.sair_da_conta().await;
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-8".to_string()),
            usuario_id: 8,
            nome: "Bruno Lima".into(),
            ..sessao()
        })
        .await;
    let mut usuario = nucleo.usuario();
    tokio::time::timeout(PRAZO, usuario.wait_for(|u| *u == Some(8)))
        .await
        .expect("o Bruno na sessão")
        .expect("o estado existe");
    let do_bruno = envio
        .enviar_texto(CONVERSA, "a mensagem do Bruno")
        .await
        .expect("na fila");
    assert_eq!(do_bruno, da_ana, "o banco vazio recomeça as ids locais");

    // A medida do áudio da Ana chega agora: só a mensagem do Bruno vai, sem a duração nem a onda.
    soltar.send(()).expect("solta a medida");
    esperar_que("a mensagem do Bruno foi", || !servidor.mensagens().is_empty()).await;
    esperar_que("a fila vazia", || banco.envios_pendentes().expect("fila").is_empty()).await;
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA, "conteudos": [
            {"ordem": 1, "tipo": 1, "conteudo": "a mensagem do Bruno"},
        ]})],
        "nada da Ana foi com o token do Bruno"
    );
    let real = banco
        .mensagem(PRIMEIRO_ID)
        .expect("lê")
        .expect("a do Bruno, com o id real");
    assert_eq!(
        real.conteudos
            .iter()
            .map(|c| (c.conteudo.as_str(), c.duracao, c.intensidade.clone()))
            .collect::<Vec<_>>(),
        [("a mensagem do Bruno", None, None)],
        "a medida do áudio da Ana não foi para a mensagem do Bruno"
    );
    assert!(
        servidor.http.recebidas_em("PUT", "/api/anexo").is_empty(),
        "o áudio da Ana não subiu com a sessão do Bruno"
    );
}

/// Um conteúdo da original encaminhada (7.9).
fn conteudo(ordem: i32, tipo: TipoConteudo, conteudo: &str) -> Conteudo {
    Conteudo {
        id: Some(950 + i64::from(ordem)),
        ordem,
        tipo,
        conteudo: conteudo.into(),
        nome: String::new(),
        extensao: String::new(),
        transcricao_status: StatusTranscricao::Nenhuma,
        transcricao: String::new(),
        chat_chamada_id: None,
        duracao: None,
        intensidade: None,
    }
}

/// O encaminhamento (7.9, FC-506; K `Encaminhar.kt` e o `EnvioMensagensTest` com a referência de
/// encaminhamento): os conteúdos da original vão pela fila na ordem, renumerados de 1 a n, com a
/// `mensagem_referencia {tipo: 2}`; a imagem e o áudio vão pelo identificador (não sobem de novo),
/// e o `local:` e a votação ficam de fora. A otimista já mostra o "Encaminhado de" com a cópia e a
/// duração do áudio. A original sem o id do servidor, ou só com a votação, não vai.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_encaminhamento_leva_os_conteudos_renumerados_com_a_referencia_e_a_otimista_ja_mostra() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let mut lista = observacao.assinar();
    let envio = nucleo.envio().expect("com banco");
    let foto = "a".repeat(64);
    let audio = "b".repeat(64);
    let mut original = citada(260);
    original.conversa_id = 99;
    let mut com_a_onda = conteudo(5, TipoConteudo::Audio, &audio);
    com_a_onda.nome = "recado.ogg".into();
    com_a_onda.extensao = "ogg".into();
    com_a_onda.duracao = Some(4.5);
    com_a_onda.intensidade = Some(vec![10, 80, 30]);
    original.conteudos = vec![
        conteudo(7, TipoConteudo::Texto, "a legenda"),
        conteudo(2, TipoConteudo::Imagem, &foto),
        conteudo(3, TipoConteudo::Imagem, "local:C:/fotos/minha.png"),
        conteudo(4, TipoConteudo::Enquete, "12"),
        com_a_onda,
    ];
    let id_local = envio.encaminhar_mensagem(CONVERSA, &original).await.expect("na fila");

    let mensagens = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = mensagens.iter().find(|m| m.id == id_local).expect("a otimista");
    let referencia = otimista.referencia.as_ref().expect("a otimista já cita");
    assert_eq!(referencia.tipo, TipoReferencia::Encaminhamento);
    let encaminhada = referencia.mensagem.as_deref().expect("a original");
    assert_eq!((encaminhada.id, encaminhada.remetente.as_str()), (260, "Bruno"));
    assert_eq!(
        conteudos(otimista),
        vec![
            (1, TipoConteudo::Imagem, foto.clone()),
            (2, TipoConteudo::Audio, audio.clone()),
            (3, TipoConteudo::Texto, "a legenda".to_owned()),
        ]
    );
    let da_otimista = &otimista.conteudos[1];
    assert_eq!(
        (
            da_otimista.duracao,
            da_otimista.intensidade.clone(),
            da_otimista.nome.as_str()
        ),
        (Some(4.5), Some(vec![10, 80, 30]), "recado.ogg")
    );

    esperar_que("a encaminhada foi", || servidor.mensagens().len() == 1).await;
    assert_eq!(
        servidor.mensagens(),
        vec![json!({"conversa_id": CONVERSA,
        "mensagem_referencia": {"tipo": 2, "origem_mensagem_id": 260},
        "conteudos": [
            {"ordem": 1, "tipo": 2, "conteudo": foto},
            {"ordem": 2, "tipo": 4, "conteudo": audio},
            {"ordem": 3, "tipo": 1, "conteudo": "a legenda"},
        ]})]
    );
    assert!(
        servidor.http.recebidas_em("PUT", "/api/anexo").is_empty(),
        "os anexos encaminhados não sobem de novo"
    );
    esperar_que("a fila vazia", || banco.envios_pendentes().expect("fila").is_empty()).await;

    assert_eq!(
        envio.encaminhar_mensagem(CONVERSA, &citada(-3)).await,
        Err(ErroEnvio::Vazia),
        "a original ainda saindo não se encaminha"
    );
    let mut so_a_votacao = citada(261);
    so_a_votacao.conteudos = vec![conteudo(1, TipoConteudo::Enquete, "12")];
    assert_eq!(
        envio.encaminhar_mensagem(CONVERSA, &so_a_votacao).await,
        Err(ErroEnvio::Vazia),
        "a votação não se encaminha"
    );
    assert_eq!(servidor.mensagens().len(), 1, "nada mais foi ao servidor");
}

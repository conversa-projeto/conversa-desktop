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
//! - sem texto e sem arquivo, nada vai.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{AnexoLocal, ConfigDoEnvio, ConfigDoNucleo, ErroEnvio, ListaDeMensagens, Nucleo, resumir};
use conversa_modelo::Segredo;
use conversa_modelo::mensagem::{Mensagem, TipoConteudo};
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

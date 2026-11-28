//! Teste da 2.14 (`TODO.md`, FC-212, CON-08; ≈ K `ConversasRepositorio.kt`, os membros): os dados
//! do grupo com o servidor falso.
//! - os membros vêm pelo nome (o servidor manda sem ordem), cada um com o id do **vínculo**
//!   `conversa_usuario`, que não é o do usuário;
//! - renomear manda o nome sem os espaços, devolve o que o servidor guardou e recarrega a lista;
//! - adicionar põe a pessoa, sem recarregar a lista;
//! - sair do grupo tira o **meu vínculo** (o `id` da linha, e não o meu id), e a conversa some da
//!   lista na hora, mesmo que a recarga falhe;
//! - a imagem ou o emoji (2.23, CON-15) manda os dois campos, um deles `null` (os dois no
//!   "Remover"), e recarrega a lista;
//! - o 403 do servidor volta com a mensagem dele, e nada muda.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{AvatarDoGrupo, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::conversa::meu_vinculo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};

const EU: i64 = 7;
const GRUPO: i64 = 44;
/// O meu vínculo com o grupo: o `id` da minha linha em `GET /conversa/usuarios`.
const MEU_VINCULO: i64 = 302;
const PRAZO: Duration = Duration::from_secs(5);

/// Os membros como o servidor manda: sem ordem, e o `id` de cada linha é o do vínculo.
const MEMBROS: &str = r#"[
    {"id":301,"usuario_id":9,"nome":"Conceição Dias","avatar_url":null},
    {"id":302,"usuario_id":7,"nome":"Ana Souza","avatar_url":null,"criador":true},
    {"id":303,"usuario_id":8,"nome":"bruno Lima","avatar_url":null}
]"#;

fn lista(nome: &str) -> String {
    format!(
        r#"[{{"id":42,"descricao":"","tipo":1,"destinatario_id":8,"nome":"Bruno Lima","mensagens_sem_visualizar":0}},{{"id":{GRUPO},"descricao":"{nome}","tipo":2,"mensagens_sem_visualizar":0}}]"#
    )
}

/// O servidor falso: a lista que o teste troca, os membros, o `PATCH /conversa`, o `PUT` e o
/// `DELETE /conversa/usuario` (este só com o meu vínculo, como o servidor de hoje: S15). Com
/// `recusar`, o `PATCH` e o `PUT` voltam 403; com `lista_fora`, o `GET /conversas` falha.
struct Servidor {
    http: ServidorHttpFalso,
    conversas: Arc<Mutex<String>>,
    recusar: Arc<AtomicBool>,
    lista_fora: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let conversas = Arc::new(Mutex::new(lista("Projeto")));
        let recusar = Arc::new(AtomicBool::new(false));
        let lista_fora = Arc::new(AtomicBool::new(false));
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let recusar = Arc::clone(&recusar);
            let lista_fora = Arc::clone(&lista_fora);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/conversas") if lista_fora.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas.lock().expect("lista"))),
                ("GET", "/api/conversa/usuarios") => Some(RespostaFalsa::json(200, MEMBROS)),
                ("PATCH" | "PUT" | "DELETE", _) if recusar.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(403, r#"{"error":"Acesso negado!"}"#))
                }
                ("PATCH", "/api/conversa") => Some(RespostaFalsa::json(
                    200,
                    &format!(r#"{{"id":{GRUPO},"descricao":"Time","tipo":2,"criado_por":{EU}}}"#),
                )),
                ("PUT", "/api/conversa/usuario") => Some(RespostaFalsa::json(
                    200,
                    &format!(r#"{{"id":304,"conversa_id":{GRUPO},"usuario_id":10}}"#),
                )),
                ("DELETE", "/api/conversa/usuario") if r.parametro("id").as_deref() == Some("302") => Some(
                    RespostaFalsa::json(200, &format!(r#"{{"id":302,"conversa_id":{GRUPO},"usuario_id":{EU}}}"#)),
                ),
                // O do Bruno: eu criei o grupo (S15).
                ("DELETE", "/api/conversa/usuario") if r.parametro("id").as_deref() == Some("303") => Some(
                    RespostaFalsa::json(200, &format!(r#"{{"id":303,"conversa_id":{GRUPO},"usuario_id":8}}"#)),
                ),
                ("DELETE", "/api/conversa/usuario") => Some(RespostaFalsa::json(403, r#"{"error":"Acesso negado!"}"#)),
                _ => None,
            }
        });
        Self {
            http,
            conversas,
            recusar,
            lista_fora,
        }
    }

    /// Os pedidos depois do `antes`-ésimo: `PATCH /api/conversa {..}`, `GET /api/conversas`...
    fn pedidos_desde(&self, antes: usize) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .skip(antes)
            .map(|r| {
                let alvo = match r.consulta_crua() {
                    Some(consulta) => format!("{}?{consulta}", r.caminho()),
                    None => r.caminho().to_owned(),
                };
                match r.corpo_texto() {
                    Some(corpo) if !corpo.is_empty() => format!("{} {alvo} {corpo}", r.metodo),
                    _ => format!("{} {alvo}", r.metodo),
                }
            })
            .collect()
    }

    fn quantos(&self) -> usize {
        self.http.recebidas().len()
    }
}

fn sessao(usuario_id: i64) -> Sessao {
    Sessao {
        token: Segredo::new(format!("tok-{usuario_id}")),
        usuario_id,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

/// O núcleo com o banco, o servidor falso salvo, a sessão aberta e a lista já carregada.
async fn montar(servidor: &Servidor) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo.sessao().salvar(sessao(EU)).await;
    let mut atual = nucleo.usuario();
    tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
    nucleo.conversas().atualizar().await.expect("a lista");
    nucleo
}

fn emoji_do_grupo(nucleo: &Nucleo) -> Option<String> {
    nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|c| c.id == GRUPO)
        .and_then(|c| c.emoji)
}

fn nome_do_grupo(nucleo: &Nucleo) -> Option<String> {
    nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|c| c.id == GRUPO)
        .and_then(|c| c.descricao)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_membros_vem_pelo_nome_com_o_id_do_vinculo() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let antes = servidor.quantos();

    let membros = nucleo.conversas().membros(GRUPO).await.expect("os membros");
    assert_eq!(
        servidor.pedidos_desde(antes),
        [format!("GET /api/conversa/usuarios?conversa={GRUPO}")]
    );
    let linhas: Vec<_> = membros
        .iter()
        .map(|m| (m.vinculo_id, m.usuario_id, m.nome.as_str()))
        .collect();
    assert_eq!(
        linhas,
        [
            (302, 7, "Ana Souza"),
            (303, 8, "bruno Lima"),
            (301, 9, "Conceição Dias"),
        ]
    );
    assert_eq!(meu_vinculo(&membros, EU), Some(MEU_VINCULO));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn renomear_manda_o_nome_sem_os_espacos_e_recarrega_a_lista() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    *servidor.conversas.lock().expect("lista") = lista("Time");
    let antes = servidor.quantos();

    let nome = nucleo.conversas().renomear_grupo(GRUPO, "  Time ").await;
    assert_eq!(nome, Ok("Time".to_owned()));
    assert_eq!(
        servidor.pedidos_desde(antes),
        [
            format!(r#"PATCH /api/conversa {{"id":{GRUPO},"descricao":"Time"}}"#),
            "GET /api/conversas".to_owned(),
        ]
    );
    assert_eq!(nome_do_grupo(&nucleo).as_deref(), Some("Time"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_imagem_ou_o_emoji_manda_os_dois_campos_e_recarrega_a_lista() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    *servidor.conversas.lock().expect("lista") = lista("Projeto").replace(r#""tipo":2,"#, r#""tipo":2,"emoji":"🏠","#);
    let antes = servidor.quantos();

    let emoji = Some(AvatarDoGrupo::Emoji("🏠".into()));
    assert_eq!(
        nucleo.conversas().alterar_avatar_do_grupo(GRUPO, emoji.as_ref()).await,
        Ok(())
    );
    assert_eq!(
        servidor.pedidos_desde(antes),
        [
            format!(r#"PATCH /api/conversa {{"id":{GRUPO},"avatar_anexo_id":null,"emoji":"🏠"}}"#),
            "GET /api/conversas".to_owned(),
        ],
        "um tira o outro: a imagem vai null"
    );
    assert_eq!(emoji_do_grupo(&nucleo).as_deref(), Some("🏠"), "a lista recarregada");

    // A imagem (um anexo meu já enviado) tira o emoji; "Remover" manda os dois null.
    *servidor.conversas.lock().expect("lista") = lista("Projeto");
    let antes = servidor.quantos();
    let imagem = Some(AvatarDoGrupo::Imagem(12));
    assert_eq!(
        nucleo.conversas().alterar_avatar_do_grupo(GRUPO, imagem.as_ref()).await,
        Ok(())
    );
    assert_eq!(nucleo.conversas().alterar_avatar_do_grupo(GRUPO, None).await, Ok(()));
    assert_eq!(
        servidor.pedidos_desde(antes),
        [
            format!(r#"PATCH /api/conversa {{"id":{GRUPO},"avatar_anexo_id":12,"emoji":null}}"#),
            "GET /api/conversas".to_owned(),
            format!(r#"PATCH /api/conversa {{"id":{GRUPO},"avatar_anexo_id":null,"emoji":null}}"#),
            "GET /api/conversas".to_owned(),
        ]
    );
    assert_eq!(emoji_do_grupo(&nucleo), None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn adicionar_poe_a_pessoa_sem_recarregar_a_lista() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let antes = servidor.quantos();

    assert_eq!(nucleo.conversas().adicionar_membro(GRUPO, 10).await, Ok(()));
    assert_eq!(
        servidor.pedidos_desde(antes),
        [format!(
            r#"PUT /api/conversa/usuario {{"conversa_id":{GRUPO},"usuario_id":10}}"#
        )]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sair_tira_o_meu_vinculo_e_a_conversa_some_mesmo_sem_a_recarga() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    assert!(nome_do_grupo(&nucleo).is_some());
    let membros = nucleo.conversas().membros(GRUPO).await.expect("os membros");
    let vinculo = meu_vinculo(&membros, EU).expect("o meu vínculo");
    // A recarga depois de sair falha: a conversa some assim mesmo.
    servidor.lista_fora.store(true, Ordering::SeqCst);
    let antes = servidor.quantos();

    assert_eq!(nucleo.conversas().sair_do_grupo(GRUPO, vinculo).await, Ok(()));
    assert_eq!(
        servidor.pedidos_desde(antes),
        [
            format!("DELETE /api/conversa/usuario?id={MEU_VINCULO}"),
            "GET /api/conversas".to_owned(),
        ],
        "o id é o do vínculo (302), e não o meu (7)"
    );
    let ids: Vec<_> = nucleo.conversas().atuais().iter().map(|c| c.id).collect();
    assert_eq!(ids, [42], "o grupo saiu da lista");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quem_criou_vem_com_os_membros_e_remover_tira_o_vinculo_do_outro_sem_tirar_a_conversa() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (membros, criador) = nucleo.conversas().membros_e_criador(GRUPO).await.expect("os membros");
    assert_eq!(criador, Some(EU), "o criador marcado");
    assert_eq!(membros.len(), 3);
    let antes = servidor.quantos();

    assert_eq!(nucleo.conversas().remover_membro(GRUPO, 303).await, Ok(()));
    assert_eq!(
        servidor.pedidos_desde(antes),
        ["DELETE /api/conversa/usuario?id=303"],
        "o vínculo do Bruno (303), e não o id dele (8); a lista não recarrega"
    );
    assert!(nome_do_grupo(&nucleo).is_some(), "o grupo fica na minha lista");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_403_volta_com_a_mensagem_e_nada_muda() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    servidor.recusar.store(true, Ordering::SeqCst);
    let antes = servidor.quantos();

    for erro in [
        nucleo.conversas().renomear_grupo(GRUPO, "Time").await.map(drop),
        nucleo
            .conversas()
            .alterar_avatar_do_grupo(GRUPO, Some(&AvatarDoGrupo::Emoji("🏠".into())))
            .await,
        nucleo.conversas().adicionar_membro(GRUPO, 10).await,
        // O vínculo de outra pessoa (o do Bruno), recusado (S15: quem não criou o grupo).
        nucleo.conversas().remover_membro(GRUPO, 303).await,
    ] {
        match erro {
            Err(erro @ ErroApi::Servidor { status: 403, .. }) => {
                assert_eq!(erro.texto_do_servidor(), Some("Acesso negado!"));
            }
            outro => panic!("devia ser o 403: {outro:?}"),
        }
    }
    assert!(
        servidor
            .pedidos_desde(antes)
            .iter()
            .all(|p| !p.starts_with("GET /api/conversas")),
        "sem recarga: {:?}",
        servidor.pedidos_desde(antes)
    );
    assert_eq!(nome_do_grupo(&nucleo).as_deref(), Some("Projeto"));
    assert_eq!(nucleo.conversas().atuais().len(), 2, "o grupo fica");
}

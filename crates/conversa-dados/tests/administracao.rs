//! Teste da 8.11 e da 8.12 (`TODO.md`, FC-808, FC-813; ≈ K `SistemaRepositorioTest.kt`): o
//! `AdministracaoRepositorio` com o servidor falso (nenhuma conta de verdade muda).
//!
//! - o `GET /parametros` vira o modelo, com os textos vazios no lugar do `null`;
//! - o `PATCH /parametros` leva só o que mudou e o token digitado (o "Remover" manda `""`); o que
//!   o servidor devolve volta; depois, os recursos são lidos de novo;
//! - o `GET /permissoes` vira a lista, com o espaço, o "Usuário desde" e o bot;
//! - conceder vai no `PUT /permissao/usuario {usuario_id, codigo}`, retirar no `DELETE` com os dois
//!   na consulta; depois de cada uma, as minhas permissões são lidas de novo; a recusa volta com o
//!   texto do servidor e não relê nada.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_dados::{AdministracaoRepositorio, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::parametros::{
    AlteracaoDosParametros, MudancaDoToken, ResultadoDoTeste, SegredosDigitados, alteracao, teste_da_ia,
    teste_dos_embeddings,
};
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_sessao::{Cifrador, ErroCifra, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures, sincronizacao_vazia};

const EU: i64 = 7;
const NAO_RETIRA: &str = "Você não pode retirar as próprias permissões.";

struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// O servidor falso: os parâmetros da *fixture* (o `PATCH` devolve o que veio por cima, sem os
/// segredos, com o token "configurado"), as permissões da *fixture* de uso e o `DELETE` das
/// próprias recusado.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let parametros: serde_json::Value =
        serde_json::from_str(&fixtures::ler("parametros-atuais.json")).expect("a fixture dos parâmetros");
    let parametros = std::sync::Mutex::new(parametros);
    let permissoes = fixtures::ler("permissoes-uso.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/parametros") => Some(RespostaFalsa::json(
            200,
            &parametros.lock().expect("os parâmetros").to_string(),
        )),
        ("PATCH", "/api/parametros") => {
            let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
            let mut linha = parametros.lock().expect("os parâmetros");
            for (chave, valor) in corpo.as_object()? {
                match chave.as_str() {
                    "ia_token" => linha["ia_token_configurado"] = serde_json::json!(valor != ""),
                    "ia_embeddings_token" => linha["ia_embeddings_token_configurado"] = serde_json::json!(valor != ""),
                    "fcm_private_key" => linha["fcm_private_key_configurada"] = serde_json::json!(true),
                    _ => linha[chave.as_str()] = valor.clone(),
                }
            }
            Some(RespostaFalsa::json(200, &linha.to_string()))
        }
        ("POST", "/api/parametros/ia/testar") => Some(RespostaFalsa::json(
            200,
            r#"{"ok":true,"resposta":"Olá!","erro":"","milissegundos":1234}"#,
        )),
        ("POST", "/api/parametros/ia/testar-embeddings") => Some(RespostaFalsa::json(
            200,
            r#"{"ok":false,"dimensoes":0,"erro":"Modelo não encontrado","milissegundos":0}"#,
        )),
        ("GET", "/api/permissoes") => Some(RespostaFalsa::json(200, &permissoes)),
        ("PUT", "/api/permissao/usuario") => Some(RespostaFalsa::json(200, r.corpo_texto().unwrap_or("{}"))),
        ("DELETE", "/api/permissao/usuario") => {
            if r.parametro("usuario_id").as_deref() == Some("7") {
                return Some(RespostaFalsa::json(
                    400,
                    &serde_json::json!({ "error": NAO_RETIRA }).to_string(),
                ));
            }
            let corpo = serde_json::json!({
                "usuario_id": r.parametro("usuario_id")?.parse::<i64>().ok()?,
                "codigo": r.parametro("codigo")?,
            });
            Some(RespostaFalsa::json(200, &corpo.to_string()))
        }
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, r#"["permissoes","emoji"]"#)),
        ("GET", "/api/recursos") => Some(RespostaFalsa::json(200, r#"{"transcricao":true,"ia":true}"#)),
        _ => sincronizacao_vazia(r),
    });
    http
}

async fn nucleo(servidor: &ServidorHttpFalso, pasta: &Path) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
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
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-da-administracao".to_owned()),
            usuario_id: EU,
            nome: "Ana Souza".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    nucleo
}

fn repositorio(nucleo: &Nucleo) -> AdministracaoRepositorio {
    AdministracaoRepositorio::new(
        nucleo.api().clone(),
        nucleo.permissoes().clone(),
        nucleo.recursos().clone(),
    )
}

/// Espera até `pronto` (a releitura dos recursos roda numa tarefa à parte).
async fn esperar(pronto: impl Fn() -> bool) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(5) {
        if pronto() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_parametros_chegam_com_os_textos_vazios_no_lugar_do_nulo() {
    let servidor = servidor().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path()).await;
    let parametros = repositorio(&nucleo).parametros().await.expect("os parâmetros");
    assert_eq!(parametros.transcritor_url, "http://transcritor:8000");
    assert_eq!(parametros.s3_bucket, "chat");
    assert_eq!(parametros.ia_modelo, "modelo-de-teste");
    assert!(parametros.ia_token_configurado && !parametros.cadastro_aberto);
    assert_eq!(parametros.ia_embeddings_url, "");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn salvar_leva_so_o_que_mudou_e_o_token_e_rele_os_recursos() {
    let servidor = servidor().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path()).await;
    let repositorio = repositorio(&nucleo);
    let original = repositorio.parametros().await.expect("os parâmetros");

    let tela = conversa_modelo::parametros::ParametrosDoSistema {
        cadastro_aberto: true,
        gravacao_dias: 30,
        ..original.clone()
    };
    let segredos = SegredosDigitados {
        chave_fcm: "-----BEGIN PRIVATE KEY-----chave-do-teste".into(),
        token_ia: MudancaDoToken::Remover,
        token_embeddings: MudancaDoToken::Manter,
    };
    let salvos = repositorio
        .alterar_parametros(alteracao(&original, &tela, &segredos))
        .await
        .expect("salvos");
    let corpos: Vec<serde_json::Value> = servidor
        .recebidas_em("PATCH", "/api/parametros")
        .iter()
        .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("{}")).expect("JSON"))
        .collect();
    assert_eq!(
        corpos,
        [serde_json::json!({
            "cadastro_aberto": true,
            "gravacao_dias": 30,
            "fcm_private_key": "-----BEGIN PRIVATE KEY-----chave-do-teste",
            "ia_token": "",
        })],
        "só o que mudou, a chave digitada e o token removido"
    );
    assert!(salvos.cadastro_aberto && salvos.fcm_chave_configurada);
    assert!(!salvos.ia_token_configurado, "o servidor tirou o token");
    assert!(
        esperar(|| !servidor.recebidas_em("GET", "/api/recursos").is_empty()).await,
        "os recursos são lidos de novo"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn salvar_sem_mudanca_nao_manda_nada_util() {
    let servidor = servidor().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path()).await;
    let vazia = AlteracaoDosParametros::default();
    assert!(vazia.vazia());
    // O ViewModel não chama com a vazia; se chamar, o corpo é `{}` (o servidor não muda nada).
    repositorio(&nucleo).alterar_parametros(vazia).await.expect("aceito");
    let corpos = servidor.recebidas_em("PATCH", "/api/parametros");
    assert_eq!(corpos.len(), 1);
    assert_eq!(corpos[0].corpo_texto(), Some("{}"));
}

/// 8.17: os testes vão com o que está na tela e o token digitado só no corpo.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_testes_da_ia_e_dos_embeddings_vao_com_a_tela() {
    let servidor = servidor().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path()).await;
    let repositorio = repositorio(&nucleo);
    let tela = repositorio.parametros().await.expect("os parâmetros");

    let ia = teste_da_ia(&tela, "token-digitado").expect("com endereço e modelo");
    let resultado = repositorio.testar_ia(ia).await.expect("o teste voltou");
    assert_eq!(
        resultado,
        ResultadoDoTeste::IaFuncionando {
            segundos: 1.2,
            resposta: "Olá!".into()
        }
    );
    let corpo: serde_json::Value = serde_json::from_str(
        servidor.recebidas_em("POST", "/api/parametros/ia/testar")[0]
            .corpo_texto()
            .expect("o corpo"),
    )
    .expect("json");
    assert_eq!(corpo["modelo"], "modelo-de-teste");
    assert_eq!(corpo["token"], "token-digitado");

    // Sem o token digitado, ele nem vai (o servidor usa o salvo).
    let embeddings = teste_dos_embeddings(&tela, "", "").expect("com o endereço da IA");
    let resultado = repositorio.testar_embeddings(embeddings).await.expect("o teste voltou");
    assert_eq!(resultado, ResultadoDoTeste::Falhou("Modelo não encontrado".into()));
    let corpo = servidor.recebidas_em("POST", "/api/parametros/ia/testar-embeddings")[0]
        .corpo_texto()
        .unwrap_or_default()
        .to_owned();
    assert!(!corpo.contains("token"), "{corpo}");
    assert!(corpo.contains(r#""url":"""#) && corpo.contains("url_ia"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn as_permissoes_do_sistema_chegam_com_o_espaco_a_data_e_o_bot() {
    let servidor = servidor().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path()).await;
    let acessos = repositorio(&nucleo).acessos().await.expect("as permissões");
    assert!(!acessos.modo_aberto);
    assert_eq!(acessos.permissoes.len(), 3);
    assert!(acessos.permissoes.iter().any(|p| p.codigo == "localizacao" && p.uso));
    let ana = &acessos.pessoas[0];
    assert_eq!((ana.id, ana.login.as_str()), (7, "ana"));
    assert!((ana.espaco - 1_048_576.5).abs() < f64::EPSILON);
    assert!(ana.criado_em.is_some() && !ana.bot);
    let bot = &acessos.pessoas[1];
    assert!(bot.bot && bot.criado_em.is_none());
    assert!(bot.permissoes.contains("enviar_mensagem"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conceder_e_retirar_vao_nas_rotas_e_releem_as_minhas_permissoes() {
    let servidor = servidor().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path()).await;
    let repositorio = repositorio(&nucleo);

    repositorio
        .alterar_permissao(40, "reagir", true)
        .await
        .expect("concedida");
    let puts = servidor.recebidas_em("PUT", "/api/permissao/usuario");
    assert_eq!(puts.len(), 1);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(puts[0].corpo_texto().unwrap_or("{}")).expect("JSON"),
        serde_json::json!({ "usuario_id": 40, "codigo": "reagir" })
    );
    assert_eq!(servidor.recebidas_em("GET", "/api/usuario/permissoes").len(), 1);
    assert!(nucleo.permissoes().de_uso().atual().pode("permissoes"));

    repositorio
        .alterar_permissao(40, "reagir", false)
        .await
        .expect("retirada");
    let deletes = servidor.recebidas_em("DELETE", "/api/permissao/usuario");
    assert_eq!(deletes.len(), 1);
    assert_eq!(deletes[0].parametro("usuario_id").as_deref(), Some("40"));
    assert_eq!(deletes[0].parametro("codigo").as_deref(), Some("reagir"));
    assert_eq!(servidor.recebidas_em("GET", "/api/usuario/permissoes").len(), 2);

    // As próprias: o servidor recusa, o texto dele volta e nada é relido.
    let recusa = repositorio
        .alterar_permissao(EU, "permissoes", false)
        .await
        .expect_err("recusada");
    assert!(matches!(&recusa, ErroApi::Servidor { .. }));
    assert_eq!(recusa.texto_do_servidor(), Some(NAO_RETIRA));
    assert_eq!(servidor.recebidas_em("GET", "/api/usuario/permissoes").len(), 2);
}

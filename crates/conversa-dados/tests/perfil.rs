//! Teste da 8.7 e da 8.25 (`TODO.md`, FC-802, FC-423; ≈ K `PerfilRepositorioTest.kt`): o
//! `PerfilRepositorio` com o servidor falso.
//!
//! - nome e e-mail vão no `PATCH /usuario` só com as chaves dadas, e a sessão (a da memória e a do
//!   cofre) fica com o que o servidor devolveu; sem chave, nada vai;
//! - a recusa (o 403 sem a permissão de uso) volta com o texto do servidor e não muda a sessão;
//! - a senha vai no `POST /alterar-senha {senha_atual, senha}`, e o "Senha atual incorreta!" volta
//!   como veio (o registro sem a senha está no `tests/perfil_registro.rs`, num binário só dele);
//! - a foto sobe em JPEG 256×256 como `avatar.jpg` (imagem, 2), concluída, antes do `PATCH` com o
//!   id dela; o "Remover" manda o `null`; a imagem que não se lê não manda nada;
//! - o espaço usado vem do `GET /usuario/espaco`;
//! - a privacidade (8.16) vem do `GET /usuario/privacidade`, com o padrão do servidor no que falta, e
//!   cada chave vai sozinha no `PATCH /usuario`; a recusa volta com o texto do servidor;
//! - sem sessão, nada sai.

use std::path::Path;
use std::sync::Arc;

use conversa_dados::{ConfigDoNucleo, ErroAnexo, ErroDoPerfil, Nucleo, PerfilRepositorio};
use conversa_modelo::Segredo;
use conversa_modelo::privacidade::{OpcaoPrivacidade, Privacidade};
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_sessao::{Cifrador, ErroCifra, SessaoStore};
use conversa_testes::{AnexosFalsos, RespostaFalsa, ServidorHttpFalso, fixtures, sincronizacao_vazia};

const EU: i64 = 7;

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// O servidor falso: o `PATCH /usuario` que grava na linha o que veio e a devolve (ou o 403 do nome), o
/// `POST /alterar-senha` que só aceita a senha atual certa, o espaço da *fixture* e os anexos.
struct Servidor {
    http: ServidorHttpFalso,
    anexos: AnexosFalsos,
}

const SENHA_CERTA: &str = "senha-atual-do-teste";
const SEM_PERMISSAO_DO_NOME: &str = "Você não tem permissão para: alterar o próprio nome.";
const SEM_PERMISSAO_DA_PRIVACIDADE: &str = "Você não tem permissão para: mudar a privacidade.";

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let anexos = AnexosFalsos::novo(&http);
        let espaco = fixtures::ler("espaco.json");
        // A linha do usuário, que guarda o que cada PATCH mudou (como o banco do servidor).
        let usuario: serde_json::Value =
            serde_json::from_str(&fixtures::ler("usuario.json")).expect("a fixture do usuário");
        let usuario = std::sync::Mutex::new(usuario);
        http.despachar({
            let anexos = anexos.clone();
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("PATCH", "/api/usuario") => {
                    let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                    if corpo["nome"] == "Recusado" {
                        return Some(RespostaFalsa::json(
                            403,
                            &serde_json::json!({ "error": SEM_PERMISSAO_DO_NOME }).to_string(),
                        ));
                    }
                    if corpo["mostrar_visto_em"] == false {
                        return Some(RespostaFalsa::json(
                            403,
                            &serde_json::json!({ "error": SEM_PERMISSAO_DA_PRIVACIDADE }).to_string(),
                        ));
                    }
                    let mut linha = usuario.lock().expect("a linha");
                    for campo in ["nome", "email", "avatar_anexo_id"] {
                        if let Some(valor) = corpo.get(campo) {
                            linha[campo] = valor.clone();
                        }
                    }
                    Some(RespostaFalsa::json(200, &linha.to_string()))
                }
                ("POST", "/api/alterar-senha") => {
                    let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                    Some(if corpo["senha_atual"] == SENHA_CERTA {
                        RespostaFalsa::json(200, "{}")
                    } else {
                        RespostaFalsa::json(400, r#"{"error":"Senha atual incorreta!"}"#)
                    })
                }
                ("GET", "/api/usuario/espaco") => Some(RespostaFalsa::json(200, &espaco)),
                // O visto escondido, a conversa sem valor e o offline nulo (o padrão do servidor vale).
                ("GET", "/api/usuario/privacidade") => Some(RespostaFalsa::json(
                    200,
                    r#"{"mostrar_visto_em":false,"aparecer_offline":null}"#,
                )),
                _ => anexos.responder(r).or_else(|| sincronizacao_vazia(r)),
            }
        });
        Self { http, anexos }
    }

    /// Os pedidos que mudam algo, na ordem, com o corpo (sem os do envio do anexo).
    fn mudancas(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| matches!(r.caminho(), "/api/usuario" | "/api/alterar-senha") && r.metodo != "GET")
            .map(|r| format!("{} {} {}", r.metodo, r.caminho(), r.corpo_texto().unwrap_or_default()))
            .collect()
    }
}

fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-do-perfil".to_owned()),
        usuario_id: EU,
        nome: "Ana Souza".into(),
        email: Some("ana@exemplo.test".into()),
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

/// O núcleo com o servidor falso e o cofre na `pasta`; com `entrar`, a sessão da Ana.
async fn nucleo(servidor: &Servidor, pasta: &Path, entrar: bool) -> Nucleo {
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
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    if entrar {
        nucleo.sessao().salvar(sessao()).await;
    }
    nucleo
}

fn perfil(nucleo: &Nucleo) -> PerfilRepositorio {
    PerfilRepositorio::new(nucleo.api().clone(), nucleo.sessao().clone(), nucleo.anexos().clone())
}

/// A sessão guardada no cofre da `pasta` (o que a próxima abertura lê).
fn no_cofre(pasta: &Path) -> Sessao {
    SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso)
        .ler()
        .expect("o cofre se lê")
        .expect("há sessão no cofre")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nome_e_email_vao_so_com_as_chaves_dadas_e_a_sessao_acompanha() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;
    let perfil = perfil(&nucleo);

    perfil
        .alterar_dados(Some("Ana Lima".into()), None)
        .await
        .expect("o nome vai");
    perfil
        .alterar_dados(None, Some("ana@novo.test".into()))
        .await
        .expect("o e-mail vai");
    // Sem chave nenhuma, nada vai (o servidor conferiria a permissão de cada chave).
    perfil.alterar_dados(None, None).await.expect("nada a mandar");

    assert_eq!(
        servidor.mudancas(),
        [
            r#"PATCH /api/usuario {"id":7,"nome":"Ana Lima"}"#,
            r#"PATCH /api/usuario {"id":7,"email":"ana@novo.test"}"#,
        ]
    );
    let atual = nucleo.sessao().atual().expect("a sessão continua");
    assert_eq!(
        (atual.nome.as_str(), atual.email.as_deref()),
        ("Ana Lima", Some("ana@novo.test"))
    );
    // O token, a conta e o dispositivo ficam; o cofre tem os dados novos.
    assert_eq!(atual.token, sessao().token);
    assert_eq!((atual.usuario_id, atual.dispositivo_id), (EU, Some(12)));
    assert_eq!(no_cofre(pasta.path()), atual);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_volta_com_o_texto_do_servidor_e_nao_muda_a_sessao() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;

    let erro = perfil(&nucleo)
        .alterar_dados(Some("Recusado".into()), None)
        .await
        .expect_err("o 403 do nome");
    let ErroDoPerfil::Api(erro) = erro else {
        panic!("o erro da API: {erro:?}");
    };
    assert!(matches!(erro, ErroApi::Servidor { status: 403, .. }), "{erro:?}");
    assert_eq!(erro.texto_do_servidor(), Some(SEM_PERMISSAO_DO_NOME));
    assert_eq!(nucleo.sessao().atual(), Some(sessao()), "a sessão fica como estava");
    assert_eq!(no_cofre(pasta.path()), sessao());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_senha_vai_no_corpo_e_a_errada_volta_com_o_texto_do_servidor() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;
    let perfil = perfil(&nucleo);

    let erro = perfil
        .alterar_senha("outra-senha-do-teste", "senha-nova-do-teste")
        .await
        .expect_err("a senha atual errada");
    let ErroDoPerfil::Api(erro) = erro else {
        panic!("o erro da API: {erro:?}");
    };
    assert_eq!(erro.texto_do_servidor(), Some("Senha atual incorreta!"));
    perfil
        .alterar_senha(SENHA_CERTA, "senha-nova-do-teste")
        .await
        .expect("a senha certa");

    assert_eq!(
        servidor.mudancas(),
        [
            r#"POST /api/alterar-senha {"senha_atual":"outra-senha-do-teste","senha":"senha-nova-do-teste"}"#,
            r#"POST /api/alterar-senha {"senha_atual":"senha-atual-do-teste","senha":"senha-nova-do-teste"}"#,
        ]
    );
    // A sessão não muda (o token continua valendo), e a senha não vai ao cofre.
    assert_eq!(nucleo.sessao().atual(), Some(sessao()));
    let cofre = std::fs::read(pasta.path().join("sessao.dat")).expect("o cofre");
    let aberto = CifradorFalso.decifrar(&cofre).expect("decifra");
    let texto = String::from_utf8_lossy(&aberto);
    assert!(texto.contains("Ana Souza"), "o cofre aberto é a sessão: {texto}");
    assert!(!texto.contains("senha-nova-do-teste") && !texto.contains(SENHA_CERTA));
}

/// Um PNG de 400×200 na `pasta`.
fn uma_imagem(pasta: &Path) -> std::path::PathBuf {
    let imagem = image::RgbImage::from_fn(400, 200, |x, _| {
        if (100..300).contains(&x) {
            image::Rgb([0, 200, 0])
        } else {
            image::Rgb([220, 0, 0])
        }
    });
    let caminho = pasta.join("minha foto.png");
    imagem.save(&caminho).expect("grava o PNG");
    caminho
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_foto_sobe_em_jpeg_vai_no_patch_e_o_remover_manda_o_null() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;
    let perfil = perfil(&nucleo);

    let foto = perfil.trocar_foto(&uma_imagem(pasta.path())).await.expect("a foto vai");
    let identificadores = servidor.anexos.identificadores();
    assert_eq!(
        identificadores,
        std::slice::from_ref(&foto.identificador),
        "uma imagem subiu"
    );
    let pedido = servidor.anexos.pedido(&foto.identificador).expect("o PUT /anexo");
    assert_eq!(
        (&pedido["nome"], &pedido["extensao"], &pedido["tipo"]),
        (&"avatar.jpg".into(), &"jpg".into(), &2.into())
    );
    assert_eq!(servidor.anexos.status(&foto.identificador), Some(1), "concluída");
    let subida = image::load_from_memory_with_format(&foto.jpeg, image::ImageFormat::Jpeg)
        .expect("é JPEG")
        .into_rgb8();
    assert_eq!(
        subida.dimensions(),
        (conversa_dados::LADO_DO_AVATAR, conversa_dados::LADO_DO_AVATAR)
    );
    let id = servidor.anexos.id(&foto.identificador).expect("o id do anexo");
    assert_eq!(
        servidor.mudancas(),
        [format!(r#"PATCH /api/usuario {{"id":7,"avatar_anexo_id":{id}}}"#)]
    );
    assert_eq!(
        nucleo.sessao().atual().and_then(|s| s.avatar_identificador),
        Some(foto.identificador.clone())
    );
    assert_eq!(no_cofre(pasta.path()).avatar_identificador, Some(foto.identificador));

    perfil.remover_foto().await.expect("removida");
    assert_eq!(
        servidor.mudancas().last().map(String::as_str),
        Some(r#"PATCH /api/usuario {"id":7,"avatar_anexo_id":null}"#)
    );
    assert_eq!(nucleo.sessao().atual().and_then(|s| s.avatar_identificador), None);
    assert_eq!(no_cofre(pasta.path()).avatar_identificador, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_imagem_que_nao_se_le_nao_manda_nada() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;
    let caminho = pasta.path().join("falsa.png");
    std::fs::write(&caminho, b"isto nao e uma imagem").expect("grava");

    let erro = perfil(&nucleo).trocar_foto(&caminho).await.expect_err("não se lê");
    assert_eq!(erro, ErroDoPerfil::Anexo(ErroAnexo::ImagemIlegivel));
    assert_eq!(servidor.anexos.envios(), 0);
    assert!(servidor.mudancas().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_espaco_usado_vem_do_servidor() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;
    let bytes = perfil(&nucleo).espaco_usado().await.expect("o espaço");
    assert_eq!(bytes, 52_428_800.0);
    assert_eq!(servidor.http.recebidas_em("GET", "/api/usuario/espaco").len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_sessao_nada_sai() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), false).await;
    let perfil = perfil(&nucleo);
    assert_eq!(
        perfil.alterar_dados(Some("Ana".into()), None).await,
        Err(ErroDoPerfil::SemSessao)
    );
    assert_eq!(
        perfil.alterar_senha(SENHA_CERTA, "senha-nova-do-teste").await,
        Err(ErroDoPerfil::SemSessao)
    );
    assert_eq!(perfil.remover_foto().await, Err(ErroDoPerfil::SemSessao));
    assert_eq!(perfil.privacidade().await, Err(ErroDoPerfil::SemSessao));
    assert_eq!(
        perfil
            .alterar_privacidade(OpcaoPrivacidade::AparecerOffline, true)
            .await,
        Err(ErroDoPerfil::SemSessao)
    );
    assert!(servidor.http.recebidas().is_empty(), "nada saiu");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_privacidade_le_as_tres_chaves_e_manda_so_a_tocada() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;
    let perfil = perfil(&nucleo);

    // O servidor manda o visto escondido, a conversa sem valor e o offline nulo: o que falta vem
    // com o padrão dele (a conversa à mostra, sem aparecer offline).
    assert_eq!(
        perfil.privacidade().await,
        Ok(Privacidade {
            mostrar_visto_em: false,
            mostrar_na_conversa: true,
            aparecer_offline: false,
        })
    );
    for (opcao, valor) in [
        (OpcaoPrivacidade::AparecerOffline, true),
        (OpcaoPrivacidade::MostrarVisto, true),
        (OpcaoPrivacidade::MostrarNaConversa, false),
    ] {
        perfil.alterar_privacidade(opcao, valor).await.expect("a chave vai");
    }
    assert_eq!(
        servidor.mudancas(),
        [
            r#"PATCH /api/usuario {"id":7,"aparecer_offline":true}"#,
            r#"PATCH /api/usuario {"id":7,"mostrar_visto_em":true}"#,
            r#"PATCH /api/usuario {"id":7,"mostrar_na_conversa":false}"#,
        ],
        "cada toque manda só a chave dele"
    );
    assert_eq!(
        nucleo.sessao().atual(),
        Some(sessao()),
        "a privacidade não fica na sessão"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_privacidade_recusada_volta_com_o_texto_do_servidor() {
    let servidor = Servidor::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&servidor, pasta.path(), true).await;

    let erro = perfil(&nucleo)
        .alterar_privacidade(OpcaoPrivacidade::MostrarVisto, false)
        .await
        .expect_err("o 403 da privacidade");
    let ErroDoPerfil::Api(erro) = erro else {
        panic!("o erro da API: {erro:?}");
    };
    assert!(matches!(erro, ErroApi::Servidor { status: 403, .. }), "{erro:?}");
    assert_eq!(erro.texto_do_servidor(), Some(SEM_PERMISSAO_DA_PRIVACIDADE));
}

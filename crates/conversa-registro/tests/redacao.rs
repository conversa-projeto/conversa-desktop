//! Teste da 1.4 (`TODO.md`): um token, uma senha e um texto de mensagem não aparecem no arquivo do
//! registro, por nenhum dos caminhos (campo, mensagem, `Bearer`, JSON, URL assinada).

use std::sync::Arc;

use conversa_registro::{ArquivosDoRegistro, Limites, Registro, Sigilo, Sigiloso};
use conversa_testes::RelogioControlado;
use time::UtcOffset;
use time::macros::datetime;
use tracing_subscriber::layer::SubscriberExt;

const TOKEN: &str = "eyJhbGciOiJIUzI1NiJ9.eyJpZCI6N30.assinatura-do-token";
const SENHA: &str = "minha-senha-forte-123";
const TEXTO: &str = "Oi, Ana! A reunião mudou para as 15h.";
const ASSINATURA: &str = "9f8e7d6c5b4a";

#[test]
fn token_senha_e_texto_de_mensagem_nao_aparecem_no_arquivo() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let arquivos = ArquivosDoRegistro::new(
        pasta.path().to_path_buf(),
        Arc::new(RelogioControlado::em(datetime!(2026-11-09 15:00:00 UTC))),
        |_| UtcOffset::UTC,
        Limites::default(),
    );
    let registro = Registro::novo(arquivos, Sigilo::new()).expect("registro");
    // A sessão guarda o token em uso, como fará o SessaoStore (1.12).
    registro.sigilo().guardar("token", Some(TOKEN));

    let assinante = tracing_subscriber::registry().with(registro.camada(false));
    tracing::subscriber::with_default(assinante, || {
        tracing::info!(target: "conversa_sessao", token = TOKEN, "sessão restaurada");
        tracing::info!(target: "conversa_rede::http", "cabeçalho Authorization: Bearer {TOKEN}");
        tracing::warn!(target: "conversa_rede::http", "corpo do login: {{\"login\":\"ana\",\"senha\":\"{SENHA}\"}}");
        tracing::info!(target: "conversa_dados::envio", conversa_id = 8, texto = TEXTO, "mensagem na fila");
        tracing::debug!(target: "conversa_dados::envio", valor = %Sigiloso(TEXTO), "rascunho salvo");
        tracing::info!(target: "conversa_rede::anexo", "download de /storage/a.jpg?X-Amz-Expires=600&X-Amz-Signature={ASSINATURA}");
        tracing::error!(target: "conversa_rede::tempo_real", "a conexão caiu com o token {TOKEN} ainda válido");
    });
    registro.descarregar();

    // Lê os arquivos do disco, não a fila: é o que fica no computador.
    let mut tudo = String::new();
    for entrada in std::fs::read_dir(pasta.path()).expect("ler a pasta") {
        let caminho = entrada.expect("entrada").path();
        tudo.push_str(&std::fs::read_to_string(&caminho).expect("ler o arquivo"));
    }
    assert_eq!(tudo.lines().count(), 7, "cada evento numa linha: {tudo}");
    for (nome, proibido) in [
        ("token", TOKEN),
        ("começo do JWT", "eyJ"),
        ("senha", SENHA),
        ("texto", TEXTO),
        ("assinatura", ASSINATURA),
    ] {
        assert!(!tudo.contains(proibido), "o {nome} vazou no registro:\n{tudo}");
    }
    // O que ajuda a investigar continua lá.
    assert!(tudo.contains("conversa_id=8"), "{tudo}");
    assert!(tudo.contains("X-Amz-Expires=600"), "{tudo}");
}

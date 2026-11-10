//! O registro do `RealtimeClient` (TODO 1.14; CLAUDE.md, "Segurança"): nunca o token nem o
//! conteúdo (o título e o texto da mensagem nova, o emoji, os dados do sinal, o JSON de um tipo
//! novo), só o resumo de cada evento.
//!
//! Num binário só para ele: o `tracing` guarda, para cada ponto de registro, se alguém o ouve, e
//! os outros testes, rodando ao mesmo tempo em outras threads sem assinante, deixavam pontos
//! marcados como "ninguém ouve" (o teste passava sozinho e falhava junto com os outros).

mod comum;

use comum::tempo_real::*;
use conversa_rede::Token;
use conversa_rede::tempo_real::EstadoConexao;
use conversa_testes::RegistroCapturado;
use serde_json::json;

#[tokio::test(start_paused = true)]
async fn no_registro_nao_vai_o_token_nem_o_conteudo() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    let m = montar(rapido());
    let mut eventos = m.cliente.assinar();
    m.cliente.conectar(Token::new("eyJ.token-secreto.assinatura"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    conexao.enviar(r#"{"tipo":2,"titulo":"Fulana de Tal","mensagem":"a senha do cofre é 9876"}"#);
    conexao.enviar(r#"{"tipo":7,"conversa_id":1,"mensagem_id":2,"usuario_id":3,"emoji":"🤫","acao":"add"}"#);
    conexao.enviar(r#"{"tipo":99,"segredo":"campo de um tipo novo"}"#);
    for _ in 0..3 {
        proximo(&mut eventos).await;
    }
    let mut dados = serde_json::Map::new();
    dados.insert("acao".into(), json!("chat"));
    dados.insert("texto".into(), json!("o texto do chat da chamada"));
    assert!(m.cliente.enviar_sinal(5, dados));
    conexao.texto().await;
    m.cliente.desconectar();
    conexao.fim().await;

    let linhas = registro.linhas().join("\n");
    for proibido in [
        "token-secreto",
        "Fulana",
        "9876",
        "🤫",
        "campo de um tipo novo",
        "texto do chat",
    ] {
        assert!(!linhas.contains(proibido), "{proibido:?} foi ao registro:\n{linhas}");
    }
    for esperado in [
        "mensagem nova",
        "reação posta pelo usuário 3",
        "tipo desconhecido 99",
        "sinal chat na chamada 5",
        "abrindo o socket",
    ] {
        assert!(linhas.contains(esperado), "{esperado:?} faltou no registro:\n{linhas}");
    }
}

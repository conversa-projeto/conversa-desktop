//! O *parser* dos eventos do WebSocket (TODO 1.14, FC-112; ≈ K `EventoSocketParserTest.kt`): os
//! casos do Kotlin e um *payload* de cada tipo do doc 01 §6.6 (`testes/fixtures/eventos-socket.json`).

use conversa_rede::EventoSocket;
use conversa_rede::tempo_real::AcaoDaPasta;
use conversa_testes::fixtures;
use serde_json::{Value, json};

fn ler(json: &str) -> EventoSocket {
    EventoSocket::ler(json)
}

fn desconhecido(evento: &EventoSocket) -> bool {
    matches!(evento, EventoSocket::Desconhecido { .. })
}

#[test]
fn um_payload_de_cada_tipo_do_contrato_e_entendido() {
    let Value::Array(payloads) = fixtures::ler_json("eventos-socket.json") else {
        panic!("a fixture é uma lista");
    };
    let mut tipos = Vec::new();
    for payload in &payloads {
        let evento = ler(&payload.to_string());
        assert!(!desconhecido(&evento), "não entendido: {payload}");
        tipos.push(payload["tipo"].as_i64().expect("tipo"));
    }
    let do_contrato: Vec<i64> = [0, 2, 3, 4, 5, 7, 8, 9, 40]
        .into_iter()
        .chain(51..=57)
        .chain(60..=67)
        .collect();
    assert_eq!(tipos, do_contrato, "um de cada tipo, na ordem do doc 01 §6.4");
}

#[test]
fn erro_de_login_e_erro_de_leitura() {
    assert_eq!(
        ler(r#"{"tipo":0,"message":"Token inválido ou expirado"}"#),
        EventoSocket::ErroLogin {
            mensagem: "Token inválido ou expirado".into()
        }
    );
    assert_eq!(
        ler(r#"{"tipo":0,"message":"Token não informado"}"#),
        EventoSocket::ErroLogin {
            mensagem: "Token não informado".into()
        }
    );
    assert_eq!(
        ler(r#"{"tipo":9,"message":"JSON inválido!"}"#),
        EventoSocket::ErroLeitura {
            mensagem: "JSON inválido!".into()
        }
    );
}

#[test]
fn nova_mensagem_sem_conversa_id() {
    assert_eq!(
        ler(r#"{"tipo":2,"titulo":"Ana Souza","mensagem":"oi"}"#),
        EventoSocket::NovaMensagem {
            titulo: "Ana Souza".into(),
            texto: "oi".into()
        }
    );
}

#[test]
fn status_com_os_ids_em_csv() {
    assert_eq!(
        ler(r#"{"tipo":3,"grupo":42,"mensagens":"12, 13,14"}"#),
        EventoSocket::StatusMensagens {
            conversa_id: 42,
            mensagens: vec![12, 13, 14]
        }
    );
}

#[test]
fn digitando_gravando_e_reacao() {
    assert_eq!(
        ler(r#"{"tipo":4,"conversa_id":42,"usuario_id":8}"#),
        EventoSocket::Digitando {
            conversa_id: 42,
            usuario_id: 8
        }
    );
    assert_eq!(
        ler(r#"{"tipo":5,"conversa_id":42,"usuario_id":8}"#),
        EventoSocket::GravandoAudio {
            conversa_id: 42,
            usuario_id: 8
        }
    );
    assert_eq!(
        ler(r#"{"tipo":7,"conversa_id":42,"mensagem_id":101,"usuario_id":8,"emoji":"👍","acao":"remove"}"#),
        EventoSocket::Reacao {
            conversa_id: 42,
            mensagem_id: 101,
            usuario_id: 8,
            emoji: "👍".into(),
            adicionada: false
        }
    );
    assert!(matches!(
        ler(r#"{"tipo":7,"conversa_id":42,"mensagem_id":101,"usuario_id":8,"emoji":"👍","acao":"add"}"#),
        EventoSocket::Reacao { adicionada: true, .. }
    ));
}

#[test]
fn conversa_atualizada() {
    assert_eq!(
        ler(r#"{"tipo":40,"conversa_id":42,"usuario_id":7}"#),
        EventoSocket::ConversaAtualizada {
            conversa_id: 42,
            usuario_id: Some(7)
        }
    );
    assert_eq!(
        ler(r#"{"tipo":40,"conversa_id":42}"#),
        EventoSocket::ConversaAtualizada {
            conversa_id: 42,
            usuario_id: None
        }
    );
}

/// Monta o evento esperado com a chamada e o usuário.
type Esperado = fn(i64, i64) -> EventoSocket;

#[test]
fn eventos_de_chamada_51_a_56() {
    let casos: [(i64, Esperado); 6] = [
        (51, |chamada_id, usuario_id| EventoSocket::ChamadaRecebida {
            chamada_id,
            usuario_id,
        }),
        (52, |chamada_id, usuario_id| EventoSocket::ChamadaFinalizada {
            chamada_id,
            usuario_id,
        }),
        (53, |chamada_id, usuario_id| EventoSocket::UsuarioRecusou {
            chamada_id,
            usuario_id,
        }),
        (54, |chamada_id, usuario_id| EventoSocket::UsuarioEntrou {
            chamada_id,
            usuario_id,
        }),
        (55, |chamada_id, usuario_id| EventoSocket::UsuarioSaiu {
            chamada_id,
            usuario_id,
        }),
        (56, |chamada_id, usuario_id| EventoSocket::VideoAtivado {
            chamada_id,
            usuario_id,
        }),
    ];
    for (tipo, esperado) in casos {
        assert_eq!(
            ler(&format!(r#"{{"tipo":{tipo},"chamada_id":10,"usuario_id":7}}"#)),
            esperado(10, 7),
            "tipo {tipo}"
        );
    }
}

#[test]
fn sinal_da_chamada_com_os_dados_e_a_acao_que_o_app_nao_conhece() {
    let EventoSocket::SinalChamada { chamada_id, dados, .. } =
        ler(r#"{"tipo":57,"chamada_id":10,"usuario_id":7,"dados":{"acao":"chat","conversa_id":99}}"#)
    else {
        panic!("não é o sinal");
    };
    assert_eq!(chamada_id, 10);
    assert_eq!(dados.get("acao"), Some(&json!("chat")));
    // Uma ação nova do web passa como veio: quem trata a chamada ignora (doc 02 §4, item 5).
    for acao in ["escolhendo", "vendo", "uma-acao-do-futuro"] {
        let evento = ler(&format!(
            r#"{{"tipo":57,"chamada_id":1,"usuario_id":2,"dados":{{"acao":"{acao}"}}}}"#
        ));
        assert!(matches!(evento, EventoSocket::SinalChamada { .. }), "{acao}");
    }
    // Sem `dados`, um objeto vazio.
    assert!(matches!(
        ler(r#"{"tipo":57,"chamada_id":1,"usuario_id":2}"#),
        EventoSocket::SinalChamada { dados, .. } if dados.is_empty()
    ));
}

#[test]
fn presenca_atividade_e_enquete() {
    assert_eq!(
        ler(r#"{"tipo":60,"usuario_id":8,"online":true}"#),
        EventoSocket::StatusUsuario {
            usuario_id: 8,
            online: true,
            estado: None,
            visto_em: None
        }
    );
    // Servidor `769bd7d`: o estado e o visto por último (nulo quando não muda).
    assert_eq!(
        ler(r#"{"tipo":60,"usuario_id":8,"online":false,"estado":"offline","visto_em":"2026-10-15T11:30:00.000Z"}"#),
        EventoSocket::StatusUsuario {
            usuario_id: 8,
            online: false,
            estado: Some("offline".into()),
            visto_em: Some("2026-10-15T11:30:00.000Z".into())
        }
    );
    assert_eq!(
        ler(r#"{"tipo":60,"usuario_id":8,"online":true,"estado":"ausente","visto_em":null}"#),
        EventoSocket::StatusUsuario {
            usuario_id: 8,
            online: true,
            estado: Some("ausente".into()),
            visto_em: None
        }
    );
    // 63: quem abriu ou deixou a conversa.
    assert_eq!(
        ler(r#"{"tipo":63,"conversa_id":42,"usuario_id":8,"aberta":true}"#),
        EventoSocket::PresencaConversa {
            conversa_id: 42,
            usuario_id: 8,
            aberta: true
        }
    );
    assert_eq!(ler(r#"{"tipo":61}"#), EventoSocket::NovaAtividade);
    assert_eq!(
        ler(r#"{"tipo":62,"enquete_id":42,"conversa_id":50}"#),
        EventoSocket::EnqueteAtualizada {
            enquete_id: 42,
            conversa_id: 50
        }
    );
}

#[test]
fn confirmacao_de_leitura_postagem_atualizada_e_confirmacao_pedida() {
    assert_eq!(
        ler(
            r#"{"tipo":8,"conversa_id":3,"mensagem_id":1170,"usuario_id":9,"nome":"Teste C","confirmada_em":"2026-10-15T12:00:00Z"}"#
        ),
        EventoSocket::ConfirmacaoLeitura {
            conversa_id: 3,
            mensagem_id: 1170,
            usuario_id: 9
        }
    );
    assert_eq!(
        ler(r#"{"tipo":64,"conversa_id":3,"postagem_id":1170,"usuario_id":8}"#),
        EventoSocket::PostagemAtualizada {
            conversa_id: 3,
            postagem_id: 1170,
            usuario_id: 8
        }
    );
    assert_eq!(
        ler(r#"{"tipo":65,"conversa_id":3,"mensagem_id":1170,"usuario_id":8,"confirmacao":{"total":2}}"#),
        EventoSocket::ConfirmacaoPedida {
            conversa_id: 3,
            mensagem_id: 1170
        }
    );
    // Servidor `ac710eb`: só o tipo.
    assert_eq!(ler(r#"{"tipo":66}"#), EventoSocket::ContatosAtualizados);
    // 67: a pasta mudou; com `acao`, as mensagens que entraram ou saíram.
    assert_eq!(
        ler(r#"{"tipo":67,"conversa_id":5,"pasta_id":2}"#),
        EventoSocket::PastasAtualizadas {
            conversa_id: 5,
            pasta_id: 2,
            mensagens: vec![],
            acao: None
        }
    );
    assert_eq!(
        ler(r#"{"tipo":67,"conversa_id":5,"pasta_id":2,"mensagens":[10,11],"acao":"tirar"}"#),
        EventoSocket::PastasAtualizadas {
            conversa_id: 5,
            pasta_id: 2,
            mensagens: vec![10, 11],
            acao: Some(AcaoDaPasta::Tirar)
        }
    );
    assert_eq!(
        ler(r#"{"tipo":67,"conversa_id":5,"pasta_id":2,"mensagens":[10],"acao":"apagar"}"#),
        EventoSocket::PastasAtualizadas {
            conversa_id: 5,
            pasta_id: 2,
            mensagens: vec![10],
            acao: None
        }
    );
    assert!(desconhecido(&ler(r#"{"tipo":67,"pasta_id":2}"#)));
}

#[test]
fn tipo_novo_ou_json_quebrado_vira_desconhecido_sem_falhar() {
    assert_eq!(
        ler(r#"{"tipo":99,"x":1}"#),
        EventoSocket::Desconhecido {
            tipo: Some(99),
            json: r#"{"tipo":99,"x":1}"#.into()
        }
    );
    assert_eq!(
        ler("nao e json"),
        EventoSocket::Desconhecido {
            tipo: None,
            json: "nao e json".into()
        }
    );
    // Faltou um campo obrigatório.
    assert!(matches!(
        ler(r#"{"tipo":51}"#),
        EventoSocket::Desconhecido { tipo: Some(51), .. }
    ));
    for estranho in [
        "",
        "[]",
        "null",
        "42",
        r#"{"sem_tipo":1}"#,
        r#"{"tipo":null}"#,
        r#"{"tipo":1.5}"#,
    ] {
        assert!(desconhecido(&ler(estranho)), "{estranho:?}");
    }
}

#[test]
fn ids_em_texto_sao_aceitos() {
    assert_eq!(
        ler(r#"{"tipo":4,"conversa_id":"42","usuario_id":"8"}"#),
        EventoSocket::Digitando {
            conversa_id: 42,
            usuario_id: 8
        }
    );
}

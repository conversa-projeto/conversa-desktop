//! Os eventos do WebSocket (doc 01 §6.4–6.6; ≈ K `core/network` `EventoSocket.kt`). Todos chegam
//! como JSON com o `tipo` numérico e os campos na raiz (menos o 57, que traz `dados`).
//!
//! [`EventoSocket::ler`] nunca falha: o que não se entende vira [`EventoSocket::Desconhecido`]
//! (um tipo novo do servidor, um campo que faltou, um texto que não é JSON).
//!
//! O conteúdo (o título e o texto da mensagem nova, o emoji, os dados do sinal, o JSON de um tipo
//! desconhecido) nunca vai ao registro: o `Debug` do evento é o [`EventoSocket::resumo`], só com
//! o tipo e os números (CLAUDE.md, "Segurança").

use std::fmt;

use serde_json::{Map, Value};

/// Os números do `tipo` (doc 01 §6.4, `TipoMensagemSocket` do servidor; o 9 fica fora do enum).
pub mod tipo {
    pub const ERRO: i64 = 0;
    pub const LOGIN: i64 = 1;
    pub const NOVA_MENSAGEM: i64 = 2;
    pub const STATUS_MENSAGEM: i64 = 3;
    pub const DIGITANDO: i64 = 4;
    pub const GRAVANDO_AUDIO: i64 = 5;
    pub const REACAO: i64 = 7;
    pub const CONFIRMACAO_LEITURA: i64 = 8;
    pub const ERRO_LEITURA: i64 = 9;
    pub const CONVERSA_ATUALIZADA: i64 = 40;
    pub const CHAMADA_RECEBIDA: i64 = 51;
    pub const CHAMADA_FINALIZADA: i64 = 52;
    pub const USUARIO_RECUSOU: i64 = 53;
    pub const USUARIO_ENTROU: i64 = 54;
    pub const USUARIO_SAIU: i64 = 55;
    pub const VIDEO_ATIVADO: i64 = 56;
    pub const SINAL_CHAMADA: i64 = 57;
    pub const STATUS_USUARIO: i64 = 60;
    pub const NOVA_ATIVIDADE: i64 = 61;
    pub const ENQUETE_ATUALIZADA: i64 = 62;
    /// Enviado: a minha presença `{ativo, conversa_id}`; recebido: quem abriu ou deixou a conversa.
    pub const PRESENCA: i64 = 63;
    pub const POSTAGEM_ATUALIZADA: i64 = 64;
    pub const CONFIRMACAO_PEDIDA: i64 = 65;
    pub const CONTATOS_ATUALIZADOS: i64 = 66;
    pub const PASTAS_ATUALIZADAS: i64 = 67;
}

/// O que mudou numa pasta (tipo 67 com `acao`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoDaPasta {
    Incluir,
    Tirar,
}

/// Um evento do servidor (doc 01 §6.6), um caso por tipo.
#[derive(Clone, PartialEq)]
pub enum EventoSocket {
    /// 0: o login do socket falhou (token inválido, vencido ou não informado).
    ErroLogin { mensagem: String },
    /// 9: o servidor não entendeu o que o app mandou.
    ErroLeitura { mensagem: String },
    /// 2: mensagem nova. **Não traz `conversa_id`**: é o gatilho para buscar as novas.
    NovaMensagem { titulo: String, texto: String },
    /// 3: mudou o status de mensagens (o servidor manda os ids em CSV).
    StatusMensagens { conversa_id: i64, mensagens: Vec<i64> },
    /// 4: alguém (ou um bot) digitando.
    Digitando { conversa_id: i64, usuario_id: i64 },
    /// 5: alguém gravando áudio.
    GravandoAudio { conversa_id: i64, usuario_id: i64 },
    /// 7: reação posta ou tirada.
    Reacao {
        conversa_id: i64,
        mensagem_id: i64,
        usuario_id: i64,
        emoji: String,
        adicionada: bool,
    },
    /// 8: alguém confirmou a leitura de uma mensagem que pede confirmação.
    ConfirmacaoLeitura {
        conversa_id: i64,
        mensagem_id: i64,
        usuario_id: i64,
    },
    /// 40: conversa nova ou alterada (reler a lista).
    ConversaAtualizada { conversa_id: i64, usuario_id: Option<i64> },
    /// 51: chamada recebida (`usuario_id` = quem ligou ou adicionou).
    ChamadaRecebida { chamada_id: i64, usuario_id: i64 },
    /// 52: chamada cancelada ou finalizada.
    ChamadaFinalizada { chamada_id: i64, usuario_id: i64 },
    /// 53: alguém recusou (inclusive eu, em outro aparelho).
    UsuarioRecusou { chamada_id: i64, usuario_id: i64 },
    /// 54: alguém entrou (inclusive eu, em outro aparelho).
    UsuarioEntrou { chamada_id: i64, usuario_id: i64 },
    /// 55: alguém saiu.
    UsuarioSaiu { chamada_id: i64, usuario_id: i64 },
    /// 56: alguém ligou o vídeo.
    VideoAtivado { chamada_id: i64, usuario_id: i64 },
    /// 57: sinal entre participantes (tela, ponteiro, chat) ou aviso do servidor. A ação que o
    /// app não conhece (`escolhendo`, `vendo`...) é ignorada por quem trata a chamada (doc 02 §4,
    /// item 5); aqui o sinal passa como veio.
    SinalChamada {
        chamada_id: i64,
        usuario_id: i64,
        dados: Map<String, Value>,
    },
    /// 60: o estado de um contato mudou (e o meu, logo depois do login do socket). `estado` é
    /// `ativo`, `ausente` ou `offline`; `visto_em` (ISO) só vem quando muda.
    StatusUsuario {
        usuario_id: i64,
        online: bool,
        estado: Option<String>,
        visto_em: Option<String>,
    },
    /// 61: atividade nova ou removida (reler o contador).
    NovaAtividade,
    /// 62: voto, voto tirado ou votação encerrada numa enquete.
    EnqueteAtualizada { enquete_id: i64, conversa_id: i64 },
    /// 63: alguém abriu (`aberta`) ou deixou uma conversa de que participo.
    PresencaConversa {
        conversa_id: i64,
        usuario_id: i64,
        aberta: bool,
    },
    /// 64: resposta nova numa postagem.
    PostagemAtualizada {
        conversa_id: i64,
        postagem_id: i64,
        usuario_id: i64,
    },
    /// 65: quem enviou passou a pedir confirmação de leitura numa mensagem já enviada.
    ConfirmacaoPedida { conversa_id: i64, mensagem_id: i64 },
    /// 66: uma conta foi criada, renomeada ou excluída (reler os contatos).
    ContatosAtualizados,
    /// 67: uma pasta da conversa direta mudou; com `acao`, as mensagens que entraram ou saíram.
    PastasAtualizadas {
        conversa_id: i64,
        pasta_id: i64,
        mensagens: Vec<i64>,
        acao: Option<AcaoDaPasta>,
    },
    /// Um tipo que o app não conhece (o servidor evoluiu), sem um campo obrigatório, ou um texto
    /// que não é JSON. `json` é o texto como veio (nunca vai ao registro).
    Desconhecido { tipo: Option<i64>, json: String },
}

impl EventoSocket {
    /// O evento do texto recebido no socket. Nunca falha.
    pub fn ler(texto: &str) -> Self {
        let desconhecido = |tipo| Self::Desconhecido {
            tipo,
            json: texto.to_string(),
        };
        let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(texto) else {
            return desconhecido(None);
        };
        let tipo = longo(&obj, "tipo");
        converter(tipo, &obj).unwrap_or_else(|| desconhecido(tipo))
    }

    /// O evento como vai para o registro: o tipo e os números (conversa, mensagem, chamada, quem).
    /// Nunca o título nem o texto da mensagem nova, o emoji, os dados do sinal (só a ação) nem o
    /// JSON de um tipo desconhecido.
    pub fn resumo(&self) -> String {
        match self {
            Self::ErroLogin { mensagem } => format!("erro no login do socket: {mensagem}"),
            Self::ErroLeitura { mensagem } => format!("o servidor não entendeu o que o app mandou: {mensagem}"),
            Self::NovaMensagem { .. } => "mensagem nova".into(),
            Self::StatusMensagens { conversa_id, mensagens } => {
                format!("status de {} mensagens na conversa {conversa_id}", mensagens.len())
            }
            Self::Digitando {
                conversa_id,
                usuario_id,
            } => format!("usuário {usuario_id} digitando na conversa {conversa_id}"),
            Self::GravandoAudio {
                conversa_id,
                usuario_id,
            } => format!("usuário {usuario_id} gravando áudio na conversa {conversa_id}"),
            Self::Reacao {
                conversa_id,
                mensagem_id,
                usuario_id,
                adicionada,
                ..
            } => format!(
                "reação {} pelo usuário {usuario_id} na mensagem {mensagem_id} (conversa {conversa_id})",
                if *adicionada { "posta" } else { "tirada" }
            ),
            Self::ConfirmacaoLeitura {
                conversa_id,
                mensagem_id,
                usuario_id,
            } => format!("usuário {usuario_id} confirmou a leitura da mensagem {mensagem_id} (conversa {conversa_id})"),
            Self::ConversaAtualizada {
                conversa_id,
                usuario_id,
            } => match usuario_id {
                Some(quem) => format!("conversa {conversa_id} atualizada pelo usuário {quem}"),
                None => format!("conversa {conversa_id} atualizada"),
            },
            Self::ChamadaRecebida { chamada_id, usuario_id } => {
                format!("chamada {chamada_id} recebida do usuário {usuario_id}")
            }
            Self::ChamadaFinalizada { chamada_id, usuario_id } => {
                format!("chamada {chamada_id} finalizada pelo usuário {usuario_id}")
            }
            Self::UsuarioRecusou { chamada_id, usuario_id } => {
                format!("usuário {usuario_id} recusou a chamada {chamada_id}")
            }
            Self::UsuarioEntrou { chamada_id, usuario_id } => {
                format!("usuário {usuario_id} entrou na chamada {chamada_id}")
            }
            Self::UsuarioSaiu { chamada_id, usuario_id } => {
                format!("usuário {usuario_id} saiu da chamada {chamada_id}")
            }
            Self::VideoAtivado { chamada_id, usuario_id } => {
                format!("usuário {usuario_id} ligou o vídeo na chamada {chamada_id}")
            }
            Self::SinalChamada {
                chamada_id,
                usuario_id,
                dados,
            } => format!(
                "sinal {} do usuário {usuario_id} na chamada {chamada_id}",
                acao_do_sinal(dados)
            ),
            Self::StatusUsuario {
                usuario_id,
                online,
                estado,
                ..
            } => {
                let estado = estado
                    .as_deref()
                    .map(|e| limitar(e, MAXIMO_DE_UM_NOME))
                    .unwrap_or(if *online { "online" } else { "offline" });
                format!("usuário {usuario_id} está {estado}")
            }
            Self::NovaAtividade => "atividades mudaram".into(),
            Self::EnqueteAtualizada {
                enquete_id,
                conversa_id,
            } => format!("enquete {enquete_id} atualizada (conversa {conversa_id})"),
            Self::PresencaConversa {
                conversa_id,
                usuario_id,
                aberta,
            } => format!(
                "usuário {usuario_id} {} a conversa {conversa_id}",
                if *aberta { "abriu" } else { "deixou" }
            ),
            Self::PostagemAtualizada {
                conversa_id,
                postagem_id,
                usuario_id,
            } => format!("postagem {postagem_id} respondida pelo usuário {usuario_id} (conversa {conversa_id})"),
            Self::ConfirmacaoPedida {
                conversa_id,
                mensagem_id,
            } => format!("confirmação de leitura pedida na mensagem {mensagem_id} (conversa {conversa_id})"),
            Self::ContatosAtualizados => "contatos mudaram".into(),
            Self::PastasAtualizadas {
                conversa_id,
                pasta_id,
                mensagens,
                acao,
            } => match acao {
                Some(acao) => format!(
                    "pasta {pasta_id} da conversa {conversa_id} mudou ({} {} mensagens)",
                    match acao {
                        AcaoDaPasta::Incluir => "incluir",
                        AcaoDaPasta::Tirar => "tirar",
                    },
                    mensagens.len()
                ),
                None => format!("pasta {pasta_id} da conversa {conversa_id} mudou"),
            },
            Self::Desconhecido { tipo, .. } => match tipo {
                Some(tipo) => format!("tipo desconhecido {tipo}"),
                None => "tipo desconhecido ?".into(),
            },
        }
    }
}

/// O `Debug` é o resumo: um `{:?}` por engano não leva o conteúdo ao registro.
impl fmt::Debug for EventoSocket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EventoSocket({})", self.resumo())
    }
}

/// Só a ação do sinal (`tela`, `ponteiro`, `vendo`...), cortada: o resto pode ter coordenadas e
/// textos.
pub fn acao_do_sinal(dados: &Map<String, Value>) -> String {
    match dados.get("acao") {
        Some(Value::String(acao)) => limitar(acao, MAXIMO_DE_UM_NOME).to_string(),
        _ => "?".into(),
    }
}

/// O tamanho máximo de um nome de ação ou de estado no registro.
const MAXIMO_DE_UM_NOME: usize = 24;

fn limitar(texto: &str, maximo: usize) -> &str {
    match texto.char_indices().nth(maximo) {
        Some((fim, _)) => &texto[..fim],
        None => texto,
    }
}

fn converter(tipo: Option<i64>, obj: &Map<String, Value>) -> Option<EventoSocket> {
    use EventoSocket as E;
    let evento = match tipo? {
        tipo::ERRO => E::ErroLogin {
            mensagem: texto(obj, "message").unwrap_or_default(),
        },
        tipo::ERRO_LEITURA => E::ErroLeitura {
            mensagem: texto(obj, "message").unwrap_or_default(),
        },
        tipo::NOVA_MENSAGEM => E::NovaMensagem {
            titulo: texto(obj, "titulo").unwrap_or_default(),
            texto: texto(obj, "mensagem").unwrap_or_default(),
        },
        tipo::STATUS_MENSAGEM => E::StatusMensagens {
            conversa_id: longo(obj, "grupo")?,
            mensagens: texto(obj, "mensagens")
                .unwrap_or_default()
                .split(',')
                .filter_map(|id| id.trim().parse().ok())
                .collect(),
        },
        tipo::DIGITANDO => E::Digitando {
            conversa_id: longo(obj, "conversa_id")?,
            usuario_id: longo(obj, "usuario_id")?,
        },
        tipo::GRAVANDO_AUDIO => E::GravandoAudio {
            conversa_id: longo(obj, "conversa_id")?,
            usuario_id: longo(obj, "usuario_id")?,
        },
        tipo::REACAO => E::Reacao {
            conversa_id: longo(obj, "conversa_id")?,
            mensagem_id: longo(obj, "mensagem_id")?,
            usuario_id: longo(obj, "usuario_id")?,
            emoji: texto(obj, "emoji").unwrap_or_default(),
            adicionada: texto(obj, "acao").as_deref() != Some("remove"),
        },
        tipo::CONFIRMACAO_LEITURA => E::ConfirmacaoLeitura {
            conversa_id: longo(obj, "conversa_id")?,
            mensagem_id: longo(obj, "mensagem_id")?,
            usuario_id: longo(obj, "usuario_id")?,
        },
        tipo::CONVERSA_ATUALIZADA => E::ConversaAtualizada {
            conversa_id: longo(obj, "conversa_id")?,
            usuario_id: longo(obj, "usuario_id"),
        },
        tipo::CHAMADA_RECEBIDA => {
            let (chamada_id, usuario_id) = chamada(obj)?;
            E::ChamadaRecebida { chamada_id, usuario_id }
        }
        tipo::CHAMADA_FINALIZADA => {
            let (chamada_id, usuario_id) = chamada(obj)?;
            E::ChamadaFinalizada { chamada_id, usuario_id }
        }
        tipo::USUARIO_RECUSOU => {
            let (chamada_id, usuario_id) = chamada(obj)?;
            E::UsuarioRecusou { chamada_id, usuario_id }
        }
        tipo::USUARIO_ENTROU => {
            let (chamada_id, usuario_id) = chamada(obj)?;
            E::UsuarioEntrou { chamada_id, usuario_id }
        }
        tipo::USUARIO_SAIU => {
            let (chamada_id, usuario_id) = chamada(obj)?;
            E::UsuarioSaiu { chamada_id, usuario_id }
        }
        tipo::VIDEO_ATIVADO => {
            let (chamada_id, usuario_id) = chamada(obj)?;
            E::VideoAtivado { chamada_id, usuario_id }
        }
        tipo::SINAL_CHAMADA => {
            let (chamada_id, usuario_id) = chamada(obj)?;
            E::SinalChamada {
                chamada_id,
                usuario_id,
                dados: match obj.get("dados") {
                    Some(Value::Object(dados)) => dados.clone(),
                    _ => Map::new(),
                },
            }
        }
        tipo::STATUS_USUARIO => E::StatusUsuario {
            usuario_id: longo(obj, "usuario_id")?,
            online: booleano(obj, "online")?,
            estado: texto(obj, "estado"),
            visto_em: texto(obj, "visto_em"),
        },
        tipo::NOVA_ATIVIDADE => E::NovaAtividade,
        tipo::ENQUETE_ATUALIZADA => E::EnqueteAtualizada {
            enquete_id: longo(obj, "enquete_id")?,
            conversa_id: longo(obj, "conversa_id")?,
        },
        tipo::PRESENCA => E::PresencaConversa {
            conversa_id: longo(obj, "conversa_id")?,
            usuario_id: longo(obj, "usuario_id")?,
            aberta: booleano(obj, "aberta")?,
        },
        tipo::POSTAGEM_ATUALIZADA => E::PostagemAtualizada {
            conversa_id: longo(obj, "conversa_id")?,
            postagem_id: longo(obj, "postagem_id")?,
            usuario_id: longo(obj, "usuario_id")?,
        },
        tipo::CONFIRMACAO_PEDIDA => E::ConfirmacaoPedida {
            conversa_id: longo(obj, "conversa_id")?,
            mensagem_id: longo(obj, "mensagem_id")?,
        },
        tipo::CONTATOS_ATUALIZADOS => E::ContatosAtualizados,
        tipo::PASTAS_ATUALIZADAS => E::PastasAtualizadas {
            conversa_id: longo(obj, "conversa_id")?,
            pasta_id: longo(obj, "pasta_id")?,
            mensagens: match obj.get("mensagens") {
                Some(Value::Array(ids)) => ids.iter().filter_map(id).collect(),
                _ => Vec::new(),
            },
            acao: match texto(obj, "acao").as_deref() {
                Some("incluir") => Some(AcaoDaPasta::Incluir),
                Some("tirar") => Some(AcaoDaPasta::Tirar),
                _ => None,
            },
        },
        _ => return None,
    };
    Some(evento)
}

fn chamada(obj: &Map<String, Value>) -> Option<(i64, i64)> {
    Some((longo(obj, "chamada_id")?, longo(obj, "usuario_id")?))
}

/// Um id em número ou em texto (`42` ou `"42"`, como o `longOrNull` do Kotlin).
fn id(valor: &Value) -> Option<i64> {
    match valor {
        Value::Number(numero) => numero.as_i64(),
        Value::String(texto) => texto.trim().parse().ok(),
        _ => None,
    }
}

fn longo(obj: &Map<String, Value>, campo: &str) -> Option<i64> {
    obj.get(campo).and_then(id)
}

/// O texto de um campo simples (o número vira texto); `null`, lista e objeto, nada.
fn texto(obj: &Map<String, Value>, campo: &str) -> Option<String> {
    match obj.get(campo)? {
        Value::String(texto) => Some(texto.clone()),
        Value::Number(numero) => Some(numero.to_string()),
        Value::Bool(valor) => Some(valor.to_string()),
        _ => None,
    }
}

fn booleano(obj: &Map<String, Value>, campo: &str) -> Option<bool> {
    match obj.get(campo)? {
        Value::Bool(valor) => Some(*valor),
        Value::String(texto) if texto == "true" => Some(true),
        Value::String(texto) if texto == "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_debug_e_o_resumo_sem_o_conteudo() {
        let evento = EventoSocket::ler(r#"{"tipo":2,"titulo":"Ana Souza","mensagem":"a senha é 1234"}"#);
        let debug = format!("{evento:?}");
        assert_eq!(debug, "EventoSocket(mensagem nova)");
        let reacao = EventoSocket::ler(r#"{"tipo":7,"conversa_id":1,"mensagem_id":2,"usuario_id":3,"emoji":"🤫"}"#);
        assert!(!format!("{reacao:?}").contains('🤫'));
        let sinal =
            EventoSocket::ler(r#"{"tipo":57,"chamada_id":1,"usuario_id":2,"dados":{"acao":"chat","texto":"segredo"}}"#);
        assert_eq!(sinal.resumo(), "sinal chat do usuário 2 na chamada 1");
        let novo = EventoSocket::ler(r#"{"tipo":99,"texto":"segredo"}"#);
        assert_eq!(format!("{novo:?}"), "EventoSocket(tipo desconhecido 99)");
    }

    #[test]
    fn a_acao_do_sinal_e_cortada() {
        let mut dados = Map::new();
        assert_eq!(acao_do_sinal(&dados), "?");
        dados.insert("acao".into(), Value::String("á".repeat(40)));
        assert_eq!(acao_do_sinal(&dados).chars().count(), MAXIMO_DE_UM_NOME);
        dados.insert("acao".into(), Value::from(3));
        assert_eq!(acao_do_sinal(&dados), "?");
    }
}

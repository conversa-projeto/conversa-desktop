//! Os toasts de mensagem na tela (TODO 5.3, FC-603, NOT-01, NOT-02; W `stores/chat.ts`; ≈ K `app`
//! `notificacoes/NotificadorMensagens.kt`): o título, o corpo e o número de cada toast. Quem decide
//! quando é o núcleo (`conversa_dados::ToastsDeMensagem`); o [`ligacao`] mostra com o
//! `Notification` do Aylis (um `frmToast` por conversa) e o [`servico`] é o toast do Windows com o
//! som do app e a ativação por protocolo (o contorno da IR-19; CON-12).

pub mod ativacao;
pub mod ligacao;
pub mod servico;

use crate::generated::NotificationAction;
use aylis::core::Ui;
use conversa_modelo::toast::{CorpoDoToast, ResumoDoToast, ToastDeMensagem};

/// O identificador do botão "Marcar como lida" do toast (5.4).
pub const ACAO_LIDA: &str = "lida";
/// O identificador do botão "Responder" do toast (5.4).
pub const ACAO_RESPONDER: &str = "responder";
/// O identificador do campo de texto da resposta no toast (o `<input>`, com o ativador COM; IR-19).
pub const CAMPO_DA_RESPOSTA: &str = "resposta";

/// O número do toast da conversa é ela mais isto: os números de baixo são os avisos da janela
/// principal (o `ntfSessao` é o 1, o `ntfBandeja` é o 2).
pub const BASE_DOS_TOASTS: i64 = 1000;

/// O número do toast da conversa (o mesmo número troca o anterior: um por conversa). `None` se a
/// conversa não cabe no número do sistema (um id que o servidor nunca manda).
pub fn id_da_notificacao(conversa_id: i64) -> Option<u32> {
    conversa_id
        .checked_add(BASE_DOS_TOASTS)
        .and_then(|id| u32::try_from(id).ok())
}

/// A conversa do toast pelo número dele (o contrário do [`id_da_notificacao`]): só os números
/// acima da [`BASE_DOS_TOASTS`] são de conversa (os de baixo são os avisos da janela e a chamada).
pub fn conversa_do_toast(numero: u32) -> Option<i64> {
    let conversa_id = i64::from(numero) - BASE_DOS_TOASTS;
    (conversa_id > 0).then_some(conversa_id)
}

/// O título: quem mandou (ou o grupo, na resposta a uma postagem) e a hora local, "Bruno Lima ·
/// 14:05". Sem o nome, "Nova mensagem" e "Grupo", como o web.
pub fn titulo_do_toast(toast: &ToastDeMensagem, hora: &str) -> String {
    let nome = match (&toast.titulo, &toast.corpo) {
        (Some(nome), _) => nome.clone(),
        (None, CorpoDoToast::Mensagem(_)) => aylis::tr("Nova mensagem"),
        (None, CorpoDoToast::RespostaDePostagem { .. }) => aylis::tr("Grupo"),
    };
    format!("{nome} · {hora}")
}

/// O corpo: o resumo do web pelo tipo ("Imagem", "Gravação de áudio"…; o texto em uma linha, com
/// `@Nome` e "Código (linguagem)") ou "<nome> respondeu a uma postagem".
pub fn corpo_do_toast(corpo: &CorpoDoToast) -> String {
    match corpo {
        CorpoDoToast::Mensagem(resumo) => match resumo {
            ResumoDoToast::Texto(texto) => texto.clone(),
            ResumoDoToast::Imagem => aylis::tr("Imagem"),
            ResumoDoToast::GravacaoDeAudio => aylis::tr("Gravação de áudio"),
            ResumoDoToast::Audio => aylis::tr("Áudio"),
            ResumoDoToast::Figurinha => aylis::tr("Figurinha"),
            ResumoDoToast::Votacao => aylis::tr("Votação"),
            ResumoDoToast::Localizacao => aylis::tr("Localização"),
            ResumoDoToast::Arquivo => aylis::tr("Arquivo"),
            ResumoDoToast::Vazio => String::new(),
        },
        CorpoDoToast::RespostaDePostagem { nome, usuario_id } => {
            let nome = nome
                .clone()
                .unwrap_or_else(|| aylis::tr_with("Usuário {0}", &[&usuario_id.to_string()]));
            aylis::tr_with("{0} respondeu a uma postagem", &[&nome])
        }
    }
}

/// Os botões do toast (5.4, FC-604; K `AcoesNotificacaoReceiver`), para o `actions` do
/// `Notification`: "Marcar como lida" e "Responder". Com o ativador COM (o [`ativacao`]), o
/// "Responder" manda o texto do campo do toast; sem ele, abre a conversa com o campo focado.
pub fn acoes_do_toast() -> Vec<NotificationAction> {
    vec![
        NotificationAction {
            id: ACAO_LIDA.to_owned(),
            text: aylis::tr("Marcar como lida"),
        },
        NotificationAction {
            id: ACAO_RESPONDER.to_owned(),
            text: aylis::tr("Responder"),
        },
    ]
}

/// O ponto único de decisão antes de o toast sair: a regra de quem notifica já passou no núcleo
/// (a arquivada, a conversa aberta com a janela focada, a minha).
///
/// **O "não perturbe" (5.10, DSK-07; doc 07 D15):** com o modo do app ligado até o prazo, ou com o
/// "não incomodar", a apresentação ou a tela cheia do Windows, o app está calado
/// (`NaoPerturbe::calado_agora`, a mesma pergunta do som da 5.2), e nenhum toast sai: nem o da
/// mensagem (5.3) nem o da resposta a uma postagem (5.9), que passam os dois por aqui. O contador da
/// conversa e o da barra de tarefas seguem a lista e continuam contando. A mensagem que chegou
/// calada não tem toast depois, quando o modo acaba (o núcleo já a deu por avisada; o web não tem o
/// modo, e o doc 07 não diz outra coisa): o próximo toast é o da próxima mensagem. No registro, o
/// motivo e a conversa, nunca o conteúdo.
pub fn deve_mostrar(ui: &Ui, toast: &ToastDeMensagem) -> bool {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return true;
    };
    let nao_perturbe = nucleo.nao_perturbe();
    if !nao_perturbe.calado_agora() {
        return true;
    }
    tracing::info!(
        conversa = toast.conversa_id,
        // O prazo pode acabar entre as duas perguntas: o toast fica calado mesmo assim.
        motivo = nao_perturbe
            .motivo_agora()
            .map_or("o não perturbe do app", |m| m.nome()),
        "o não perturbe cala o toast"
    );
    false
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;

    fn toast(titulo: Option<&str>, corpo: CorpoDoToast) -> ToastDeMensagem {
        ToastDeMensagem {
            conversa_id: 42,
            mensagem_id: Some(100),
            titulo: titulo.map(String::from),
            corpo,
            quando: datetime!(2026-11-15 14:05 UTC),
            avatar: None,
        }
    }

    #[test]
    fn o_numero_do_toast_sai_da_conversa_acima_dos_avisos_da_janela() {
        assert_eq!(id_da_notificacao(1), Some(1001));
        assert_eq!(id_da_notificacao(42), Some(1042));
        assert_eq!(id_da_notificacao(i64::MAX), None);
        assert_eq!(id_da_notificacao(i64::from(u32::MAX)), None);
    }

    #[test]
    fn a_conversa_do_toast_e_o_contrario_do_numero_e_os_avisos_nao_tem() {
        for conversa_id in [1, 42, i64::from(u32::MAX) - BASE_DOS_TOASTS] {
            let numero = id_da_notificacao(conversa_id).expect("cabe no número");
            assert_eq!(conversa_do_toast(numero), Some(conversa_id));
        }
        // O `ntfSessao` (1), o `ntfBandeja` (2), a chamada (3) e o número do form (1000).
        for numero in [0, 1, 2, 3, 999, 1000] {
            assert_eq!(conversa_do_toast(numero), None, "{numero}");
        }
    }

    #[test]
    fn os_botoes_sao_marcar_como_lida_e_responder() {
        let acoes: Vec<(String, String)> = acoes_do_toast().into_iter().map(|a| (a.id, a.text)).collect();
        assert_eq!(
            acoes,
            [
                ("lida".into(), "Marcar como lida".into()),
                ("responder".into(), "Responder".into())
            ]
        );
    }

    #[test]
    fn o_titulo_tem_o_nome_e_a_hora_e_sem_nome_o_do_web() {
        let corpo = CorpoDoToast::Mensagem(ResumoDoToast::Imagem);
        assert_eq!(
            titulo_do_toast(&toast(Some("Bruno Lima"), corpo.clone()), "14:05"),
            "Bruno Lima · 14:05"
        );
        assert_eq!(titulo_do_toast(&toast(None, corpo), "14:05"), "Nova mensagem · 14:05");
        let resposta = CorpoDoToast::RespostaDePostagem {
            nome: None,
            usuario_id: 8,
        };
        assert_eq!(titulo_do_toast(&toast(None, resposta), "09:00"), "Grupo · 09:00");
    }

    #[test]
    fn o_corpo_e_o_resumo_do_web() {
        let casos = [
            (ResumoDoToast::Texto("oi @Ana".into()), "oi @Ana"),
            (ResumoDoToast::Imagem, "Imagem"),
            (ResumoDoToast::GravacaoDeAudio, "Gravação de áudio"),
            (ResumoDoToast::Audio, "Áudio"),
            (ResumoDoToast::Figurinha, "Figurinha"),
            (ResumoDoToast::Votacao, "Votação"),
            (ResumoDoToast::Localizacao, "Localização"),
            (ResumoDoToast::Arquivo, "Arquivo"),
            (ResumoDoToast::Vazio, ""),
        ];
        for (resumo, esperado) in casos {
            assert_eq!(corpo_do_toast(&CorpoDoToast::Mensagem(resumo)), esperado);
        }
        let com_nome = CorpoDoToast::RespostaDePostagem {
            nome: Some("Bruno Lima".into()),
            usuario_id: 8,
        };
        assert_eq!(corpo_do_toast(&com_nome), "Bruno Lima respondeu a uma postagem");
        let sem_nome = CorpoDoToast::RespostaDePostagem {
            nome: None,
            usuario_id: 9,
        };
        assert_eq!(corpo_do_toast(&sem_nome), "Usuário 9 respondeu a uma postagem");
    }
}

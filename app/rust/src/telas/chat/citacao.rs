//! A citação na bolha da resposta (TODO 7.4, FC-502, ENV-06; W `BolhaReferencia.vue`; K a
//! `Citacao` do `Bolhas.kt`): em cima do conteúdo da bolha, com a borda à esquerda, a mensagem
//! respondida:
//!
//! - o título é quem a mandou e a hora dela ("Ana · 13:41"; W `tituloReferencia` com a
//!   `formatarHora`); no encaminhamento, "Encaminhado de Ana" (ou só "Encaminhado");
//! - embaixo, o resumo dela ([`resumo_da_citacao`]): o primeiro texto ou o tipo do primeiro anexo;
//!   a oculta, "Mensagem oculta", em itálico (W `referencia.excluida_em`: o conteúdo não aparece).
//!
//! O conteúdo inteiro da citada (as imagens, os áudios, a citação dentro da citação, o clique que
//! vai até ela) é a 7.7. A otimista já traz a citação (o `referencia_json` da fila de envio), e a
//! bolha a mostra antes de o servidor responder.

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_modelo::chat::{ResumoCitacao, hora_no_fuso, resumo_da_citacao};
use conversa_modelo::mensagem::{Mensagem, MensagemResumida, TipoConteudo, TipoReferencia};
use time::{OffsetDateTime, UtcOffset};

use super::ligacao::{folga_horizontal, largura_do_rotulo};
use crate::generated::{FrmChatComponents, Label, Panel};

/// A mensagem que a `mensagem` cita, com o tipo da referência: `None` sem a referência e quando a
/// citada não existe mais (o servidor não a manda).
pub fn citada_por(mensagem: &Mensagem) -> Option<(TipoReferencia, &MensagemResumida)> {
    let referencia = mensagem.referencia.as_ref()?;
    Some((referencia.tipo, referencia.mensagem.as_deref()?))
}

/// O título da citação (W `tituloReferencia`): quem mandou a citada; no encaminhamento, "Encaminhado
/// de …" (sem o nome, ou com o "Resposta" que o web trata como sem nome, só "Encaminhado"). Com a
/// hora da citada, " · HH:mm" depois, no fuso do computador.
pub fn titulo_da_citacao(
    tipo: TipoReferencia,
    citada: &MensagemResumida,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> String {
    let remetente = citada.remetente.trim();
    let titulo = match tipo {
        TipoReferencia::Encaminhamento if remetente.is_empty() || remetente == "Resposta" => aylis::tr("Encaminhado"),
        TipoReferencia::Encaminhamento => aylis::tr_with("Encaminhado de {0}", &[&remetente]),
        TipoReferencia::Resposta => remetente.to_owned(),
    };
    match citada.inserida {
        Some(inserida) => format!("{titulo} · {}", hora_no_fuso(inserida, fuso(inserida))),
        None => titulo,
    }
}

/// A linha de baixo da citação: o texto resumido, o tipo do anexo ou "Mensagem oculta".
pub fn texto_da_citacao(resumo: &ResumoCitacao) -> String {
    match resumo {
        ResumoCitacao::Oculta => aylis::tr("Mensagem oculta"),
        ResumoCitacao::Texto(texto) => texto.clone(),
        ResumoCitacao::Tipo(TipoConteudo::Imagem) => aylis::tr("Imagem"),
        ResumoCitacao::Tipo(TipoConteudo::Audio | TipoConteudo::GravacaoAudio) => aylis::tr("Áudio"),
        ResumoCitacao::Tipo(TipoConteudo::Figurinha) => aylis::tr("Figurinha"),
        ResumoCitacao::Tipo(TipoConteudo::Enquete) => aylis::tr("Votação"),
        ResumoCitacao::Tipo(TipoConteudo::Localizacao) => aylis::tr("Localização"),
        ResumoCitacao::Tipo(_) => aylis::tr("Arquivo"),
    }
}

/// A citação da `mensagem` na bolha do lado (`minha`) da linha do item `indice` (o `on_bind`), até
/// a largura `cabe` (o texto quebra nela). Sem citação, o lugar fica escondido. Devolve a largura
/// do conteúdo dela (zero sem citação), para a bolha caber nela.
pub(crate) fn preencher(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    minha: bool,
    cabe: f32,
) -> f32 {
    let lista = c.lstMensagens.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    // A cor do texto da citada e a da oculta (W `text-enviada-texto/70` na minha, `text-surface-500`
    // na de outra pessoa).
    let (painel, titulo, texto, (cor, cor_da_oculta)) = if minha {
        (
            c.pnlCitacaoPropria.id,
            c.lblTituloCitacaoPropria.id,
            c.lblTextoCitacaoPropria.id,
            ("texto_bolha_propria", "texto_bolha_propria/70"),
        )
    } else {
        (
            c.pnlCitacaoOutro.id,
            c.lblTituloCitacaoOutro.id,
            c.lblTextoCitacaoOutro.id,
            ("texto_bolha_outro", "texto_secundario"),
        )
    };
    let (Some(painel), Some(titulo), Some(texto)) = (parte(ui, painel), parte(ui, titulo), parte(ui, texto)) else {
        return 0.0;
    };
    let citada = citada_por(mensagem);
    Panel { id: painel }.set_visible(ui, citada.is_some());
    let Some((tipo, citada)) = citada else {
        return 0.0;
    };
    let (titulo, texto) = (Label { id: titulo }, Label { id: texto });
    titulo.set_text(ui, titulo_da_citacao(tipo, citada, conversa_registro::fuso_local));
    let resumo = resumo_da_citacao(citada);
    let oculta = resumo == ResumoCitacao::Oculta;
    texto.set_text(ui, texto_da_citacao(&resumo));
    // A linha passa a outra mensagem: o itálico e a cor voltam a cada preenchimento.
    texto.set_font_italic(ui, oculta);
    texto.set_text_color(ui, if oculta { cor_da_oculta } else { cor });
    let folga = folga_horizontal(ui, painel);
    (largura_do_rotulo(ui, titulo).max(largura_do_rotulo(ui, texto)) + folga).min(cabe)
}

#[cfg(test)]
mod testes {
    use conversa_modelo::mensagem::{Conteudo, ReferenciaMensagem, StatusTranscricao};
    use time::macros::{datetime, offset};

    use super::*;

    fn conteudo(tipo: TipoConteudo, texto: &str) -> Conteudo {
        Conteudo {
            id: None,
            ordem: 1,
            tipo,
            conteudo: texto.into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn resumida(remetente: &str, inserida: Option<OffsetDateTime>) -> MensagemResumida {
        MensagemResumida {
            id: 401,
            conversa_id: 42,
            remetente: remetente.into(),
            inserida,
            excluida_em: None,
            conteudos: vec![conteudo(TipoConteudo::Texto, "Vou sim.")],
            referencia: None,
        }
    }

    #[test]
    fn o_titulo_e_quem_mandou_com_a_hora_no_fuso() {
        let menos_tres = |_| offset!(-3);
        let citada = resumida("Ana", Some(datetime!(2026-11-15 16:41:00 UTC)));
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Resposta, &citada, menos_tres),
            "Ana · 13:41"
        );
        let sem_hora = resumida("Ana", None);
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Resposta, &sem_hora, menos_tres),
            "Ana"
        );
    }

    #[test]
    fn o_encaminhamento_diz_de_quem_ou_so_encaminhado() {
        let utc = |_| UtcOffset::UTC;
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Encaminhamento, &resumida("Bruno", None), utc),
            "Encaminhado de Bruno"
        );
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Encaminhamento, &resumida("Resposta", None), utc),
            "Encaminhado"
        );
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Encaminhamento, &resumida(" ", None), utc),
            "Encaminhado"
        );
    }

    #[test]
    fn o_texto_e_o_resumo_o_tipo_ou_a_oculta() {
        assert_eq!(texto_da_citacao(&ResumoCitacao::Texto("Vou sim.".into())), "Vou sim.");
        assert_eq!(texto_da_citacao(&ResumoCitacao::Oculta), "Mensagem oculta");
        let tipos = [
            (TipoConteudo::Imagem, "Imagem"),
            (TipoConteudo::GravacaoAudio, "Áudio"),
            (TipoConteudo::Audio, "Áudio"),
            (TipoConteudo::Arquivo, "Arquivo"),
            (TipoConteudo::Figurinha, "Figurinha"),
            (TipoConteudo::Enquete, "Votação"),
            (TipoConteudo::Localizacao, "Localização"),
        ];
        for (tipo, esperado) in tipos {
            assert_eq!(texto_da_citacao(&ResumoCitacao::Tipo(tipo)), esperado, "{tipo:?}");
        }
    }

    #[test]
    fn so_cita_com_a_citada_presente() {
        let mut mensagem = Mensagem {
            id: 402,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: datetime!(2026-11-15 16:42:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos: vec![conteudo(TipoConteudo::Texto, "Ótimo, até lá!")],
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        };
        assert!(citada_por(&mensagem).is_none());
        mensagem.referencia = Some(ReferenciaMensagem {
            tipo: TipoReferencia::Resposta,
            mensagem: None,
        });
        assert!(citada_por(&mensagem).is_none(), "a citada que sumiu não aparece");
        mensagem.referencia = Some(ReferenciaMensagem {
            tipo: TipoReferencia::Resposta,
            mensagem: Some(Box::new(resumida("Ana", None))),
        });
        assert_eq!(citada_por(&mensagem).map(|(_, m)| m.id), Some(401));
    }
}

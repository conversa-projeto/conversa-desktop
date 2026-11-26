//! A citação na bolha (TODO 7.4, 7.7 e 7.25; FC-502, FC-504, FC-520, ENV-06, MSG-19; W
//! `BolhaReferencia.vue` e `ReferenciaRecursiva.vue`; K a `BlocoCitacao` do `Bolhas.kt`): em cima
//! do conteúdo da bolha, com a borda à esquerda, a mensagem citada, e dentro dela a que ela cita,
//! até 5 níveis ([`niveis_da_citacao`]):
//!
//! - o título de cada nível é quem mandou a citada e a hora dela ("Ana · 13:41"; W
//!   `tituloReferencia` com a `formatarHora`); no encaminhamento, "Encaminhado de Ana · 13:41" (ou
//!   só "Encaminhado");
//! - depois, o nível de baixo (o painel dele fica entre o título e o texto, no form) e os
//!   conteúdos da citada: os textos e o tipo dos outros (áudio, figurinha, votação…) no texto do
//!   nível, e as imagens, os vídeos e os arquivos como na bolha (as cópias da peça da linha, no
//!   lugar das peças do nível); a cópia que a encaminhada leva do nível de baixo não se repete
//!   (7.25);
//! - a oculta, "Mensagem oculta" em itálico, sem o conteúdo e sem o nível de baixo (W
//!   `excluida_em`: o conteúdo não aparece).
//!
//! A citada vem do servidor com o id > 0 (o mapeador e o modelo deixam a de id ≤ 0 de fora): o
//! `local:` de uma citada nunca vira arquivo do computador ([`super::midia::origem_do_conteudo`]
//! só o abre na minha otimista, de id negativo). O clique numa imagem da citação abre o
//! visualizador nela: na galeria da conversa, se a citada está carregada; senão, na galeria só das
//! imagens dela. O clique no resto de um nível vai até a citada dele (7.8, o [`super::salto`]). A
//! otimista já traz a citação (o `referencia_json` da fila de envio), e a bolha a mostra antes de
//! o servidor responder.

use aylis::controls::VirtualList;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_modelo::chat::{NivelDaCitacao, ResumoCitacao, hora_no_fuso, niveis_da_citacao};
use conversa_modelo::mensagem::{Conteudo, Mensagem, MensagemResumida, TipoConteudo, TipoReferencia};
use time::{OffsetDateTime, UtcOffset};

use super::ligacao::folga_horizontal;
use super::{midia, miniaturas};
use crate::generated::{FrmChatComponents, Label, Layout, Panel};

/// A mensagem que a `mensagem` cita, com o tipo da referência: `None` sem a referência, quando a
/// citada não existe mais (o servidor não a manda) e com o id ≤ 0.
pub fn citada_por(mensagem: &Mensagem) -> Option<(TipoReferencia, &MensagemResumida)> {
    let referencia = mensagem.referencia.as_ref()?;
    Some((referencia.tipo, referencia.mensagem.as_deref().filter(|m| m.id > 0)?))
}

/// O título de um nível da citação (W `tituloReferencia`): quem mandou a citada (o `remetente`);
/// no encaminhamento, "Encaminhado de …" (sem o nome, ou com o "Resposta" que o web trata como sem
/// nome, só "Encaminhado"). Com a hora da citada (`inserida`), " · HH:mm" depois, no fuso do
/// computador.
pub fn titulo_da_citacao(
    tipo: TipoReferencia,
    remetente: &str,
    inserida: Option<OffsetDateTime>,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> String {
    let remetente = remetente.trim();
    let titulo = match tipo {
        TipoReferencia::Encaminhamento if remetente.is_empty() || remetente == "Resposta" => aylis::tr("Encaminhado"),
        TipoReferencia::Encaminhamento => aylis::tr_with("Encaminhado de {0}", &[&remetente]),
        TipoReferencia::Resposta => remetente.to_owned(),
    };
    match inserida {
        Some(inserida) => format!("{titulo} · {}", hora_no_fuso(inserida, fuso(inserida))),
        None => titulo,
    }
}

/// O nome do tipo que não tem a peça dele na citação (o áudio, a figurinha, a votação…), ou a
/// "Mensagem oculta".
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

/// As linhas do texto de um nível: os textos (aparados; os vazios ficam de fora) e o nome do tipo
/// dos conteúdos que não são peça (as imagens e os arquivos vão no lugar das peças), na ordem.
pub fn linhas_do_nivel(conteudos: &[Conteudo]) -> Vec<String> {
    conteudos
        .iter()
        .filter_map(|c| match c.tipo {
            TipoConteudo::Texto => {
                let texto = c.conteudo.trim();
                (!texto.is_empty()).then(|| texto.to_owned())
            }
            TipoConteudo::Imagem | TipoConteudo::Arquivo => None,
            tipo => Some(texto_da_citacao(&ResumoCitacao::Tipo(tipo))),
        })
        .collect()
}

/// O nível como uma mensagem, para as peças dele (as mesmas regras da bolha: a origem de cada
/// anexo pelo id da citada, que é do servidor, e a galeria só dela no clique).
pub(crate) fn como_mensagem(nivel: &NivelDaCitacao, de_quem_cita: &Mensagem) -> Mensagem {
    Mensagem {
        id: nivel.id,
        remetente_id: 0,
        remetente: nivel.remetente.clone(),
        conversa_id: nivel.conversa_id,
        inserida: nivel.inserida.unwrap_or(de_quem_cita.inserida),
        visivel_em: None,
        excluida_em: None,
        referencia: None,
        recebida: true,
        visualizada: true,
        reproduzida: false,
        conteudos: nivel.conteudos.clone(),
        reacoes: Vec::new(),
        enviando: false,
        falhou: false,
        postagem: None,
        confirmacao: None,
        postagem_id: None,
        pastas: Vec::new(),
    }
}

/// Os níveis da citação da `mensagem` que mostram conteúdo, como mensagens (as miniaturas que
/// chegam procuram as linhas por elas: [`miniaturas::miniatura_chegou`]).
pub(crate) fn mensagens_dos_niveis(mensagem: &Mensagem) -> Vec<Mensagem> {
    niveis_da_citacao(mensagem)
        .iter()
        .filter(|n| !n.oculta && !n.conteudos.is_empty())
        .map(|n| como_mensagem(n, mensagem))
        .collect()
}

/// Os modelos de um nível no form: o painel, o título, o texto e o lugar das peças.
pub(crate) type ModelosDoNivel = [ComponentId; 4];

pub(crate) fn modelos_dos_niveis(c: &FrmChatComponents, minha: bool) -> [ModelosDoNivel; 5] {
    if minha {
        [
            [
                c.pnlCitacaoPropria.id,
                c.lblTituloCitacaoPropria.id,
                c.lblTextoCitacaoPropria.id,
                c.lytAnexosCitacaoPropria.id,
            ],
            [
                c.pnlCitacao2Propria.id,
                c.lblTituloCitacao2Propria.id,
                c.lblTextoCitacao2Propria.id,
                c.lytAnexosCitacao2Propria.id,
            ],
            [
                c.pnlCitacao3Propria.id,
                c.lblTituloCitacao3Propria.id,
                c.lblTextoCitacao3Propria.id,
                c.lytAnexosCitacao3Propria.id,
            ],
            [
                c.pnlCitacao4Propria.id,
                c.lblTituloCitacao4Propria.id,
                c.lblTextoCitacao4Propria.id,
                c.lytAnexosCitacao4Propria.id,
            ],
            [
                c.pnlCitacao5Propria.id,
                c.lblTituloCitacao5Propria.id,
                c.lblTextoCitacao5Propria.id,
                c.lytAnexosCitacao5Propria.id,
            ],
        ]
    } else {
        [
            [
                c.pnlCitacaoOutro.id,
                c.lblTituloCitacaoOutro.id,
                c.lblTextoCitacaoOutro.id,
                c.lytAnexosCitacaoOutro.id,
            ],
            [
                c.pnlCitacao2Outro.id,
                c.lblTituloCitacao2Outro.id,
                c.lblTextoCitacao2Outro.id,
                c.lytAnexosCitacao2Outro.id,
            ],
            [
                c.pnlCitacao3Outro.id,
                c.lblTituloCitacao3Outro.id,
                c.lblTextoCitacao3Outro.id,
                c.lytAnexosCitacao3Outro.id,
            ],
            [
                c.pnlCitacao4Outro.id,
                c.lblTituloCitacao4Outro.id,
                c.lblTextoCitacao4Outro.id,
                c.lytAnexosCitacao4Outro.id,
            ],
            [
                c.pnlCitacao5Outro.id,
                c.lblTituloCitacao5Outro.id,
                c.lblTextoCitacao5Outro.id,
                c.lytAnexosCitacao5Outro.id,
            ],
        ]
    }
}

/// A largura do texto do `rotulo` sem quebrar (a da linha mais larga), com o padding dele.
fn largura_sem_quebrar(ui: &Ui, rotulo: Label) -> f32 {
    let estilo = TextStyle {
        font: ui.font_of(rotulo.id),
        ..TextStyle::default()
    };
    rotulo
        .text(ui)
        .lines()
        .map(|linha| ui.measure_text(linha, &estilo).width)
        .fold(0.0, f32::max)
        + folga_horizontal(ui, rotulo.id)
}

/// A citação da `mensagem` na bolha do lado (`minha`) da linha do item `indice` (o `on_bind`), até
/// a largura `cabe` (o texto quebra nela). Os níveis que sobram (e, sem citação, o painel de cima)
/// ficam escondidos, com as peças deles: a linha passa a outra mensagem. Devolve a largura do
/// conteúdo dela (zero sem citação), para a bolha caber nela.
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
    let (cor, cor_da_oculta) = if minha {
        ("texto_bolha_propria", "texto_bolha_propria/70")
    } else {
        ("texto_bolha_outro", "texto_secundario")
    };
    let mut pecas_dos_niveis = Vec::with_capacity(5);
    for modelos in modelos_dos_niveis(c, minha) {
        let [Some(painel), Some(titulo), Some(texto), Some(lugar)] = modelos.map(|m| parte(ui, m)) else {
            return 0.0;
        };
        pecas_dos_niveis.push([painel, titulo, texto, lugar]);
    }
    let niveis = niveis_da_citacao(mensagem);
    let mut mais_larga = 0.0_f32;
    // A folga dos painéis de cima (o padding de cada um): o nível de baixo cabe no que sobra.
    let mut folgas = 0.0_f32;
    for (i, [painel, titulo, texto, lugar]) in pecas_dos_niveis.into_iter().enumerate() {
        let nivel = niveis.get(i);
        Panel { id: painel }.set_visible(ui, nivel.is_some());
        let Some(nivel) = nivel else {
            // Os de baixo de um escondido ficam escondidos com ele; as peças, para a próxima.
            Layout { id: lugar }.set_visible(ui, false);
            continue;
        };
        let folga = folga_horizontal(ui, painel);
        let cabe_aqui = (cabe - folgas - folga).max(1.0);
        let titulo = Label { id: titulo };
        titulo.set_text(
            ui,
            titulo_da_citacao(
                nivel.tipo,
                &nivel.remetente,
                nivel.inserida,
                conversa_registro::fuso_local,
            ),
        );
        let texto = Label { id: texto };
        let linhas = if nivel.oculta {
            vec![aylis::tr("Mensagem oculta")]
        } else {
            linhas_do_nivel(&nivel.conteudos)
        };
        texto.set_visible(ui, !linhas.is_empty());
        texto.set_text(ui, linhas.join("\n"));
        // A linha passa a outra mensagem: o itálico e a cor voltam a cada preenchimento.
        texto.set_font_italic(ui, nivel.oculta);
        texto.set_text_color(ui, ColorRef::token(if nivel.oculta { cor_da_oculta } else { cor }));
        let mut conteudo = largura_sem_quebrar(ui, titulo);
        if !linhas.is_empty() {
            conteudo = conteudo.max(largura_sem_quebrar(ui, texto));
        }
        let como = como_mensagem(nivel, mensagem);
        let pecas = if nivel.oculta || nivel.conteudos.is_empty() {
            Vec::new()
        } else {
            midia::bolha_com_midia(&como).1
        };
        conteudo = conteudo.max(miniaturas::preencher_as_pecas_da_citacao(
            ui, c, indice, &como, minha, &pecas, cabe_aqui, lugar,
        ));
        mais_larga = mais_larga.max((folgas + folga + conteudo).min(cabe));
        folgas += folga;
    }
    mais_larga
}

#[cfg(test)]
mod testes {
    use conversa_modelo::mensagem::{ReferenciaMensagem, StatusTranscricao};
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
        let inserida = Some(datetime!(2026-11-15 16:41:00 UTC));
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Resposta, "Ana", inserida, menos_tres),
            "Ana · 13:41"
        );
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Resposta, "Ana", None, menos_tres),
            "Ana"
        );
    }

    #[test]
    fn o_encaminhamento_diz_de_quem_ou_so_encaminhado() {
        let utc = |_| UtcOffset::UTC;
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Encaminhamento, "Bruno", None, utc),
            "Encaminhado de Bruno"
        );
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Encaminhamento, "Resposta", None, utc),
            "Encaminhado"
        );
        assert_eq!(
            titulo_da_citacao(TipoReferencia::Encaminhamento, " ", None, utc),
            "Encaminhado"
        );
        assert_eq!(
            titulo_da_citacao(
                TipoReferencia::Encaminhamento,
                "Bruno",
                Some(datetime!(2026-11-15 16:41:00 UTC)),
                utc
            ),
            "Encaminhado de Bruno · 16:41"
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
    fn o_nivel_tem_os_textos_e_o_tipo_do_resto_e_as_pecas_ficam_fora() {
        let conteudos = vec![
            conteudo(TipoConteudo::Texto, "  Olha isto  "),
            conteudo(TipoConteudo::Imagem, "abc"),
            conteudo(TipoConteudo::Texto, "   "),
            conteudo(TipoConteudo::GravacaoAudio, "def"),
            conteudo(TipoConteudo::Arquivo, "ghi"),
            conteudo(TipoConteudo::Localizacao, "-23,-46"),
        ];
        assert_eq!(linhas_do_nivel(&conteudos), ["Olha isto", "Áudio", "Localização"]);
        assert!(linhas_do_nivel(&[]).is_empty());
    }

    fn mensagem_com(referencia: Option<ReferenciaMensagem>) -> Mensagem {
        Mensagem {
            id: 402,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: datetime!(2026-11-15 16:42:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia,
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
        }
    }

    #[test]
    fn so_cita_com_a_citada_presente_e_do_servidor() {
        assert!(citada_por(&mensagem_com(None)).is_none());
        let sem_a_citada = mensagem_com(Some(ReferenciaMensagem {
            tipo: TipoReferencia::Resposta,
            mensagem: None,
        }));
        assert!(citada_por(&sem_a_citada).is_none(), "a citada que sumiu não aparece");
        let mut local = resumida("Ana", None);
        local.id = -5;
        let com_id_local = mensagem_com(Some(ReferenciaMensagem {
            tipo: TipoReferencia::Resposta,
            mensagem: Some(Box::new(local)),
        }));
        assert!(
            citada_por(&com_id_local).is_none(),
            "a citada com o id local não aparece"
        );
        let com_a_citada = mensagem_com(Some(ReferenciaMensagem {
            tipo: TipoReferencia::Resposta,
            mensagem: Some(Box::new(resumida("Ana", None))),
        }));
        assert_eq!(citada_por(&com_a_citada).map(|(_, m)| m.id), Some(401));
    }

    #[test]
    fn o_nivel_vira_mensagem_com_o_id_da_citada() {
        let m = mensagem_com(Some(ReferenciaMensagem {
            tipo: TipoReferencia::Encaminhamento,
            mensagem: Some(Box::new(resumida("Ana", None))),
        }));
        let niveis = mensagens_dos_niveis(&m);
        assert_eq!(niveis.len(), 1);
        assert_eq!((niveis[0].id, niveis[0].remetente.as_str()), (401, "Ana"));
        assert_eq!(niveis[0].inserida, m.inserida, "sem a hora da citada, a de quem cita");
        assert!(niveis[0].referencia.is_none());
    }
}

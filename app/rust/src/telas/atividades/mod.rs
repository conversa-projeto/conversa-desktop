//! A seção Atividades da barra (TODO 8.4, FC-800, ATV-01, ATV-02, ATV-04; W
//! `components/AtividadesPage.vue` e `stores/atividades.ts`; K `feature/atividades`
//! `AtividadesTela.kt`): o título, os grupos "Hoje", "Ontem" e a data, e em cada linha o avatar de
//! quem fez com o selo do tipo no canto, "<nome> reagiu 👍 à sua mensagem" (e os outros textos do
//! web), o "em <grupo>", a prévia entre aspas, a hora, a bolinha da pendente e o ✓ que conclui à
//! mão. A pendente fica destacada (`Panel.atividade_pendente`).
//!
//! Os dados são do `AtividadesRepositorio` da sincronização (a lista na memória, como o store do
//! web): a seção que aparece relê a primeira página e o contador; perto do fim da lista vêm as
//! anteriores; o WS 61 relê a primeira página com a seção aberta. O clique leva à mensagem (7.8) ou
//! à conversa; a chamada perdida pendente conclui ao abrir (ATV-04). Quem embute e mostra é o
//! [`ligacao`]; as regras puras ficam no `conversa_modelo::atividade`.

pub mod ligacao;

use crate::generated::PanelStyle;
use conversa_modelo::atividade::{Atividade, PreviaAtividade, TipoAtividade, agrupar_atividades};
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::chat::RotuloDia;
use conversa_modelo::mensagem::TipoConteudo;
use time::{Date, OffsetDateTime, UtcOffset};

/// A altura da linha do dia ("Hoje", "Ontem", a data).
pub const ALTURA_DO_DIA: f32 = 28.0;
/// A altura da linha de uma atividade.
pub const ALTURA_DA_ATIVIDADE: f32 = 68.0;
/// Quantas linhas antes do fim a lista pede as anteriores (o "perto do fim" de 200 px do web).
pub const PERTO_DO_FIM: usize = 3;

/// O estilo da linha da pendente (destacada até concluir; o `bg-primary-50` do web).
pub const ESTILO_PENDENTE: PanelStyle = PanelStyle::AtividadePendente;
/// O estilo da linha concluída (o da lista).
pub const ESTILO_CONCLUIDA: PanelStyle = PanelStyle::ItemLista;

/// Uma linha da lista: o rótulo do dia ou uma atividade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinhaDasAtividades {
    Dia(RotuloDia),
    /// Na caixa: a atividade é muito maior que o rótulo do dia (o `large_enum_variant`).
    Atividade(Box<Atividade>),
}

/// As linhas da lista: o rótulo do dia antes da primeira atividade de cada dia (no `fuso`, com
/// `hoje` local).
pub fn linhas_das_atividades(
    lista: &[Atividade],
    hoje: Date,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> Vec<LinhaDasAtividades> {
    agrupar_atividades(lista, hoje, fuso)
        .into_iter()
        .flat_map(|grupo| {
            std::iter::once(LinhaDasAtividades::Dia(grupo.dia)).chain(
                grupo
                    .atividades
                    .into_iter()
                    .map(|a| LinhaDasAtividades::Atividade(Box::new(a))),
            )
        })
        .collect()
}

/// O `sizes` da lista: a altura de cada linha, na ordem (`[28, 68, 68]`).
pub fn tamanhos_das_linhas(linhas: &[LinhaDasAtividades]) -> Vec<f64> {
    linhas
        .iter()
        .map(|linha| match linha {
            LinhaDasAtividades::Dia(_) => f64::from(ALTURA_DO_DIA),
            LinhaDasAtividades::Atividade(_) => f64::from(ALTURA_DA_ATIVIDADE),
        })
        .collect()
}

/// O id da última atividade das linhas (o `antes` da página seguinte).
pub fn ultima_atividade(linhas: &[LinhaDasAtividades]) -> Option<i64> {
    linhas.iter().rev().find_map(|linha| match linha {
        LinhaDasAtividades::Atividade(atividade) => Some(atividade.id),
        LinhaDasAtividades::Dia(_) => None,
    })
}

/// O que vem depois do nome (W `descricao`).
pub fn descricao(atividade: &Atividade) -> String {
    match atividade.tipo {
        TipoAtividade::Reacao => match atividade.emoji.as_deref().map(str::trim).filter(|e| !e.is_empty()) {
            Some(emoji) => aylis::tr_with("reagiu {0} à sua mensagem", &[&emoji]),
            None => aylis::tr("reagiu à sua mensagem"),
        },
        TipoAtividade::Resposta => aylis::tr("respondeu sua mensagem"),
        TipoAtividade::Mencao => aylis::tr("mencionou você"),
        TipoAtividade::ChamadaPerdida if atividade.chamada_tipo == Some(TipoChamada::Video) => {
            aylis::tr("ligou (chamada de vídeo perdida)")
        }
        TipoAtividade::ChamadaPerdida => aylis::tr("ligou (chamada perdida)"),
        TipoAtividade::Confirmacao => aylis::tr("pediu que você confirme a leitura"),
        TipoAtividade::Desconhecido => String::new(),
    }
}

/// O texto de fora (o nome, o emoji) dentro da `Label` com `markup`: o `<` vira o `＜` de largura
/// cheia, e nenhuma marca do Aylis (`<b>`, `<color=…>`) entra pelo nome de alguém. O texto
/// continua texto: nada dele é HTML.
pub fn sem_marcas(texto: &str) -> String {
    texto.replace('<', "＜")
}

/// A primeira linha, para a `Label` com `markup`: o nome em negrito e a descrição (W `<span
/// class="font-semibold">`). Sem o nome, "Alguém".
pub fn titulo_com_marcas(atividade: &Atividade) -> String {
    let nome = atividade
        .autor_nome
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map_or_else(|| aylis::tr("Alguém"), str::to_owned);
    let descricao = descricao(atividade);
    if descricao.is_empty() {
        format!("<b>{}</b>", sem_marcas(&nome))
    } else {
        format!("<b>{}</b> {}", sem_marcas(&nome), sem_marcas(&descricao))
    }
}

/// "em <grupo>", só em grupo (W `ondeFoi`).
pub fn texto_onde_foi(atividade: &Atividade) -> Option<String> {
    atividade.onde_foi().map(|grupo| aylis::tr_with("em {0}", &[&grupo]))
}

/// O nome do tipo de conteúdo na prévia (W `NOMES_CONTEUDO`).
pub fn nome_do_conteudo(tipo: TipoConteudo) -> String {
    match tipo {
        TipoConteudo::Imagem => aylis::tr("Imagem"),
        TipoConteudo::Arquivo => aylis::tr("Arquivo"),
        TipoConteudo::Audio | TipoConteudo::GravacaoAudio => aylis::tr("Áudio"),
        TipoConteudo::Figurinha => aylis::tr("Figurinha"),
        TipoConteudo::Enquete => aylis::tr("Votação"),
        TipoConteudo::Localizacao => aylis::tr("Localização"),
        TipoConteudo::Texto | TipoConteudo::Chamada | TipoConteudo::Desconhecido => String::new(),
    }
}

/// A prévia entre aspas curvas (W `“{{ previa }}”`), se houver.
pub fn texto_da_previa(atividade: &Atividade) -> Option<String> {
    let texto = match atividade.previa()? {
        PreviaAtividade::Texto(texto) => texto,
        PreviaAtividade::Tipo(tipo) => nome_do_conteudo(tipo),
    };
    (!texto.is_empty()).then(|| format!("“{texto}”"))
}

/// O fundo e a cor do texto do selo, da paleta (W `selo(...).classe`): a reação no fundo da
/// superfície; a resposta em `primaria`; a menção em `link`; a chamada perdida em
/// `chamada_perdida`; a confirmação em `online` (o verde de apoio), com o texto em `superficie`.
pub fn cores_do_selo(tipo: TipoAtividade) -> (&'static str, &'static str) {
    match tipo {
        TipoAtividade::Reacao | TipoAtividade::Desconhecido => ("superficie", "texto_primario"),
        TipoAtividade::Resposta => ("primaria", "superficie"),
        TipoAtividade::Mencao => ("link", "superficie"),
        TipoAtividade::ChamadaPerdida => ("chamada_perdida", "superficie"),
        TipoAtividade::Confirmacao => ("online", "superficie"),
    }
}

/// A dica do ✓ (W `title`): na confirmação, avisa que a leitura continua sem confirmar.
pub fn dica_do_concluir(tipo: TipoAtividade) -> String {
    if tipo == TipoAtividade::Confirmacao {
        aylis::tr("Marcar como concluída (a leitura continua sem confirmar)")
    } else {
        aylis::tr("Marcar como concluída")
    }
}

/// O título da lista vazia (o do web).
pub fn titulo_do_vazio() -> String {
    aylis::tr("Nenhuma atividade ainda.")
}

/// A explicação da lista vazia (a do web).
pub fn texto_do_vazio() -> String {
    aylis::tr("Reações, respostas, menções, pedidos de confirmação de leitura e chamadas perdidas aparecem aqui.")
}

#[cfg(test)]
mod testes {
    use conversa_modelo::conversa::TipoConversa;
    use time::macros::{date, datetime, offset};

    use super::*;

    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    fn atividade(id: i64, tipo: TipoAtividade) -> Atividade {
        Atividade {
            id,
            tipo,
            criado_em: Some(datetime!(2026-10-08 15:00 UTC)),
            pendente: true,
            autor_id: Some(8),
            autor_nome: Some("Bruno Lima".into()),
            autor_avatar_url: None,
            conversa_id: Some(42),
            conversa_tipo: Some(TipoConversa::Direta),
            conversa_descricao: None,
            mensagem_id: Some(900),
            conteudo_tipo: Some(TipoConteudo::Texto),
            texto: None,
            chamada_id: None,
            chamada_tipo: None,
            emoji: None,
        }
    }

    #[test]
    fn as_linhas_poem_o_dia_antes_de_cada_grupo() {
        let ontem = Atividade {
            criado_em: Some(datetime!(2026-10-07 15:00 UTC)),
            ..atividade(2, TipoAtividade::Resposta)
        };
        let linhas = linhas_das_atividades(
            &[atividade(3, TipoAtividade::Mencao), ontem],
            date!(2026 - 10 - 08),
            sao_paulo,
        );
        assert!(matches!(linhas[0], LinhaDasAtividades::Dia(RotuloDia::Hoje)));
        assert!(matches!(&linhas[1], LinhaDasAtividades::Atividade(a) if a.id == 3));
        assert!(matches!(linhas[2], LinhaDasAtividades::Dia(RotuloDia::Ontem)));
        assert_eq!(tamanhos_das_linhas(&linhas), [28.0, 68.0, 28.0, 68.0]);
        assert_eq!(ultima_atividade(&linhas), Some(2));
        assert_eq!(ultima_atividade(&[]), None);
    }

    #[test]
    fn os_textos_do_web_para_cada_tipo() {
        let reacao = Atividade {
            emoji: Some("👍".into()),
            ..atividade(1, TipoAtividade::Reacao)
        };
        assert_eq!(titulo_com_marcas(&reacao), "<b>Bruno Lima</b> reagiu 👍 à sua mensagem");
        assert_eq!(descricao(&atividade(1, TipoAtividade::Reacao)), "reagiu à sua mensagem");
        assert_eq!(
            descricao(&atividade(2, TipoAtividade::Resposta)),
            "respondeu sua mensagem"
        );
        assert_eq!(descricao(&atividade(3, TipoAtividade::Mencao)), "mencionou você");
        assert_eq!(
            descricao(&atividade(4, TipoAtividade::ChamadaPerdida)),
            "ligou (chamada perdida)"
        );
        let video = Atividade {
            chamada_tipo: Some(TipoChamada::Video),
            ..atividade(4, TipoAtividade::ChamadaPerdida)
        };
        assert_eq!(descricao(&video), "ligou (chamada de vídeo perdida)");
        assert_eq!(
            descricao(&atividade(5, TipoAtividade::Confirmacao)),
            "pediu que você confirme a leitura"
        );
        assert_eq!(
            dica_do_concluir(TipoAtividade::Confirmacao),
            "Marcar como concluída (a leitura continua sem confirmar)"
        );
        assert_eq!(dica_do_concluir(TipoAtividade::Mencao), "Marcar como concluída");
    }

    #[test]
    fn o_nome_nao_traz_marcas_do_aylis() {
        let maliciosa = Atividade {
            autor_nome: Some("<color=#f00>Eva</color> <b>x".into()),
            ..atividade(1, TipoAtividade::Mencao)
        };
        let titulo = titulo_com_marcas(&maliciosa);
        assert_eq!(titulo, "<b>＜color=#f00>Eva＜/color> ＜b>x</b> mencionou você");
        assert_eq!(titulo.matches('<').count(), 2, "só as marcas do próprio app");
        let sem_nome = Atividade {
            autor_nome: None,
            ..atividade(1, TipoAtividade::Mencao)
        };
        assert_eq!(titulo_com_marcas(&sem_nome), "<b>Alguém</b> mencionou você");
    }

    #[test]
    fn onde_foi_e_a_previa() {
        let grupo = Atividade {
            conversa_tipo: Some(TipoConversa::Grupo),
            conversa_descricao: Some("Projeto".into()),
            texto: Some("oi @[Ana](7)".into()),
            ..atividade(1, TipoAtividade::Mencao)
        };
        assert_eq!(texto_onde_foi(&grupo).as_deref(), Some("em Projeto"));
        assert_eq!(texto_da_previa(&grupo).as_deref(), Some("“oi @Ana”"));
        assert_eq!(texto_onde_foi(&atividade(1, TipoAtividade::Mencao)), None);
        let audio = Atividade {
            conteudo_tipo: Some(TipoConteudo::GravacaoAudio),
            ..atividade(2, TipoAtividade::Reacao)
        };
        assert_eq!(texto_da_previa(&audio).as_deref(), Some("“Áudio”"));
        assert_eq!(texto_da_previa(&atividade(3, TipoAtividade::Resposta)), None);
        assert_eq!(
            cores_do_selo(TipoAtividade::ChamadaPerdida),
            ("chamada_perdida", "superficie")
        );
        assert_eq!(cores_do_selo(TipoAtividade::Reacao), ("superficie", "texto_primario"));
    }
}

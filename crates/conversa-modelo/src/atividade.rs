//! A atividade da aba Atividades (TODO 8.4, FC-800, ATV-01, ATV-02, ATV-04; ≈ K `core/model`
//! `Atividades.kt` e `Outros.kt`; W `components/AtividadesPage.vue`; doc 01 §12): o tipo, os
//! grupos por dia ("Hoje", "Ontem" e a data), o selo no canto do avatar, o "em <grupo>", a prévia
//! entre aspas e aonde o clique leva. Os textos ficam na tela (`app/rust/src/telas/atividades`).
//!
//! As datas chegam em UTC; o fuso é de quem chama (`fuso`, o `conversa_registro::fuso_local` na
//! tela, um fixo nos testes), como no [`crate::chat`].

use time::{Date, OffsetDateTime, UtcOffset};

use crate::chamada::TipoChamada;
use crate::chat::{RotuloDia, rotulo_dia};
use crate::conversa::TipoConversa;
use crate::mensagem::TipoConteudo;
use crate::protegido::UrlAssinada;
use crate::texto::resumir_texto;

/// Itens por página de `GET /atividades` (menos que isso = chegou ao fim; W `POR_PAGINA`, K
/// `ATIVIDADES_POR_PAGINA`).
pub const ATIVIDADES_POR_PAGINA: u32 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoAtividade {
    Reacao,
    Resposta,
    Mencao,
    ChamadaPerdida,
    /// Pediram a confirmação de leitura de uma mensagem.
    Confirmacao,
    Desconhecido,
}

impl TipoAtividade {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            1 => Self::Reacao,
            2 => Self::Resposta,
            3 => Self::Mencao,
            4 => Self::ChamadaPerdida,
            5 => Self::Confirmacao,
            _ => Self::Desconhecido,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Reacao => 1,
            Self::Resposta => 2,
            Self::Mencao => 3,
            Self::ChamadaPerdida => 4,
            Self::Confirmacao => 5,
            Self::Desconhecido => -1,
        }
    }
}

/// Uma atividade (`GET /atividades`). O `texto` é a prévia da mensagem: não vai ao registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atividade {
    pub id: i64,
    pub tipo: TipoAtividade,
    pub criado_em: Option<OffsetDateTime>,
    /// Pendente até ser concluída, sozinha (leu, confirmou, viu, abriu) ou à mão.
    pub pendente: bool,
    pub autor_id: Option<i64>,
    pub autor_nome: Option<String>,
    pub autor_avatar_url: Option<UrlAssinada>,
    pub conversa_id: Option<i64>,
    pub conversa_tipo: Option<TipoConversa>,
    pub conversa_descricao: Option<String>,
    pub mensagem_id: Option<i64>,
    pub conteudo_tipo: Option<TipoConteudo>,
    pub texto: Option<String>,
    pub chamada_id: Option<i64>,
    pub chamada_tipo: Option<TipoChamada>,
    pub emoji: Option<String>,
}

/// As atividades de um dia, na ordem que vieram (a mais nova primeiro).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoDeAtividades {
    /// "Hoje", "Ontem" ou a data (a tela traduz os dois).
    pub dia: RotuloDia,
    pub atividades: Vec<Atividade>,
}

/// Agrupa em ordem (a lista já vem da mais nova para a mais antiga): um grupo por dia seguido, no
/// `fuso`, com `hoje` local (K `agruparAtividades`; W `grupos`). A sem data fica em "Hoje", como no
/// Kotlin.
pub fn agrupar_atividades(
    lista: &[Atividade],
    hoje: Date,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> Vec<GrupoDeAtividades> {
    let mut grupos: Vec<GrupoDeAtividades> = Vec::new();
    for atividade in lista {
        let dia = atividade
            .criado_em
            .map_or(hoje, |momento| momento.to_offset(fuso(momento)).date());
        let rotulo = rotulo_dia(dia, hoje);
        match grupos.last_mut() {
            Some(ultimo) if ultimo.dia == rotulo => ultimo.atividades.push(atividade.clone()),
            _ => grupos.push(GrupoDeAtividades {
                dia: rotulo,
                atividades: vec![atividade.clone()],
            }),
        }
    }
    grupos
}

/// A prévia entre aspas: o texto (as menções como "@Nome", o código resumido) ou o tipo do
/// conteúdo; a chamada perdida não tem (K `PreviaAtividade`; W `previa`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviaAtividade {
    Texto(String),
    Tipo(TipoConteudo),
}

/// Os tipos de conteúdo que têm nome na prévia (W `NOMES_CONTEUDO`).
const TIPOS_COM_NOME: [TipoConteudo; 7] = [
    TipoConteudo::Imagem,
    TipoConteudo::Arquivo,
    TipoConteudo::Audio,
    TipoConteudo::GravacaoAudio,
    TipoConteudo::Figurinha,
    TipoConteudo::Enquete,
    TipoConteudo::Localizacao,
];

/// Aonde o clique na atividade leva (W `abrir`): a mensagem dela, ou só a conversa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestinoDaAtividade {
    Mensagem { conversa_id: i64, mensagem_id: i64 },
    Conversa(i64),
}

impl Atividade {
    /// O selo no canto do avatar: o emoji da reação (sem ele, "❤️"), "↩" (resposta), "@" (menção),
    /// "✆" (chamada perdida) ou "✓" (confirmação) (K `textoDoSelo`; W `selo`).
    pub fn texto_do_selo(&self) -> String {
        match self.tipo {
            TipoAtividade::Reacao => self
                .emoji
                .as_deref()
                .map(str::trim)
                .filter(|emoji| !emoji.is_empty())
                .unwrap_or("❤️")
                .to_owned(),
            TipoAtividade::Resposta => "↩".to_owned(),
            TipoAtividade::Mencao => "@".to_owned(),
            TipoAtividade::ChamadaPerdida => "✆".to_owned(),
            TipoAtividade::Confirmacao => "✓".to_owned(),
            TipoAtividade::Desconhecido => "•".to_owned(),
        }
    }

    /// O nome do grupo, para o "em <grupo>": só em grupo (na direta, o nome de quem fez já diz
    /// onde foi; K `ondeFoi`).
    pub fn onde_foi(&self) -> Option<&str> {
        self.conversa_descricao
            .as_deref()
            .map(str::trim)
            .filter(|nome| self.conversa_tipo == Some(TipoConversa::Grupo) && !nome.is_empty())
    }

    /// A prévia entre aspas, se houver (K `previa`).
    pub fn previa(&self) -> Option<PreviaAtividade> {
        if self.tipo == TipoAtividade::ChamadaPerdida {
            return None;
        }
        if let Some(texto) = self.texto.as_deref() {
            let resumo = resumir_texto(texto);
            let resumo = resumo.trim();
            if !resumo.is_empty() {
                return Some(PreviaAtividade::Texto(resumo.to_owned()));
            }
        }
        self.conteudo_tipo
            .filter(|tipo| TIPOS_COM_NOME.contains(tipo))
            .map(PreviaAtividade::Tipo)
    }

    /// A chamada perdida pendente conclui ao ser aberta (ATV-04; W `abrir`); as outras concluem
    /// sozinhas (ler, confirmar, ver a reação) ou à mão.
    pub fn conclui_ao_abrir(&self) -> bool {
        self.pendente && self.tipo == TipoAtividade::ChamadaPerdida
    }

    /// Aonde o clique leva: a mensagem (com ela), a conversa (sem ela) ou nada (sem conversa). Os
    /// ids ≤ 0 não levam a lugar nenhum.
    pub fn destino(&self) -> Option<DestinoDaAtividade> {
        let conversa_id = self.conversa_id.filter(|id| *id > 0)?;
        Some(match self.mensagem_id.filter(|id| *id > 0) {
            Some(mensagem_id) => DestinoDaAtividade::Mensagem {
                conversa_id,
                mensagem_id,
            },
            None => DestinoDaAtividade::Conversa(conversa_id),
        })
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{date, datetime, offset};

    use super::*;

    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    fn atividade(id: i64, tipo: TipoAtividade) -> Atividade {
        Atividade {
            id,
            tipo,
            criado_em: None,
            pendente: true,
            autor_id: Some(8),
            autor_nome: Some("Bruno".into()),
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
    fn os_codigos_de_ida_e_volta() {
        for codigo in 1..=5 {
            assert_eq!(TipoAtividade::de(codigo).codigo(), codigo);
        }
        assert_eq!(TipoAtividade::de(0), TipoAtividade::Desconhecido);
    }

    #[test]
    fn agrupa_por_dia_local_na_ordem_que_veio() {
        let em = |id, momento| Atividade {
            criado_em: momento,
            ..atividade(id, TipoAtividade::Mencao)
        };
        let lista = [
            // 02:00 UTC do dia 8 ainda é dia 7 em São Paulo: "Ontem".
            em(5, Some(datetime!(2026-10-08 15:00 UTC))),
            em(4, None),
            em(3, Some(datetime!(2026-10-08 02:00 UTC))),
            em(2, Some(datetime!(2026-10-07 12:00 UTC))),
            em(1, Some(datetime!(2026-10-01 12:00 UTC))),
        ];
        let grupos = agrupar_atividades(&lista, date!(2026 - 10 - 08), sao_paulo);
        let resumo: Vec<(RotuloDia, Vec<i64>)> = grupos
            .iter()
            .map(|g| (g.dia, g.atividades.iter().map(|a| a.id).collect()))
            .collect();
        assert_eq!(
            resumo,
            [
                (RotuloDia::Hoje, vec![5, 4]),
                (RotuloDia::Ontem, vec![3, 2]),
                (RotuloDia::Data(date!(2026 - 10 - 01)), vec![1]),
            ]
        );
        assert!(agrupar_atividades(&[], date!(2026 - 10 - 08), sao_paulo).is_empty());
    }

    #[test]
    fn o_selo_de_cada_tipo() {
        let reacao = Atividade {
            emoji: Some("👍".into()),
            ..atividade(1, TipoAtividade::Reacao)
        };
        assert_eq!(reacao.texto_do_selo(), "👍");
        let sem_emoji = Atividade {
            emoji: Some("  ".into()),
            ..reacao.clone()
        };
        assert_eq!(sem_emoji.texto_do_selo(), "❤️");
        assert_eq!(atividade(2, TipoAtividade::Resposta).texto_do_selo(), "↩");
        assert_eq!(atividade(3, TipoAtividade::Mencao).texto_do_selo(), "@");
        assert_eq!(atividade(4, TipoAtividade::ChamadaPerdida).texto_do_selo(), "✆");
        assert_eq!(atividade(5, TipoAtividade::Confirmacao).texto_do_selo(), "✓");
    }

    #[test]
    fn onde_foi_so_em_grupo() {
        let direta = Atividade {
            conversa_descricao: Some("Bruno".into()),
            ..atividade(1, TipoAtividade::Mencao)
        };
        assert_eq!(direta.onde_foi(), None);
        let grupo = Atividade {
            conversa_tipo: Some(TipoConversa::Grupo),
            conversa_descricao: Some("Projeto".into()),
            ..atividade(1, TipoAtividade::Mencao)
        };
        assert_eq!(grupo.onde_foi(), Some("Projeto"));
        let sem_nome = Atividade {
            conversa_descricao: Some(" ".into()),
            ..grupo
        };
        assert_eq!(sem_nome.onde_foi(), None);
    }

    #[test]
    fn a_previa_e_o_texto_resumido_ou_o_tipo() {
        let mencao = Atividade {
            texto: Some("oi @[Ana Souza](7), veja".into()),
            ..atividade(1, TipoAtividade::Mencao)
        };
        assert_eq!(
            mencao.previa(),
            Some(PreviaAtividade::Texto("oi @Ana Souza, veja".into()))
        );
        let imagem = Atividade {
            texto: Some("   ".into()),
            conteudo_tipo: Some(TipoConteudo::Imagem),
            ..atividade(2, TipoAtividade::Reacao)
        };
        assert_eq!(imagem.previa(), Some(PreviaAtividade::Tipo(TipoConteudo::Imagem)));
        let chamada_na_mensagem = Atividade {
            conteudo_tipo: Some(TipoConteudo::Chamada),
            ..atividade(3, TipoAtividade::Reacao)
        };
        assert_eq!(chamada_na_mensagem.previa(), None);
        let perdida = Atividade {
            texto: Some("não aparece".into()),
            ..atividade(4, TipoAtividade::ChamadaPerdida)
        };
        assert_eq!(perdida.previa(), None);
    }

    #[test]
    fn so_a_chamada_perdida_pendente_conclui_ao_abrir_e_o_destino() {
        assert!(atividade(1, TipoAtividade::ChamadaPerdida).conclui_ao_abrir());
        let concluida = Atividade {
            pendente: false,
            ..atividade(1, TipoAtividade::ChamadaPerdida)
        };
        assert!(!concluida.conclui_ao_abrir());
        assert!(!atividade(2, TipoAtividade::Mencao).conclui_ao_abrir());

        assert_eq!(
            atividade(2, TipoAtividade::Mencao).destino(),
            Some(DestinoDaAtividade::Mensagem {
                conversa_id: 42,
                mensagem_id: 900
            })
        );
        let sem_mensagem = Atividade {
            mensagem_id: None,
            ..atividade(3, TipoAtividade::ChamadaPerdida)
        };
        assert_eq!(sem_mensagem.destino(), Some(DestinoDaAtividade::Conversa(42)));
        let sem_conversa = Atividade {
            conversa_id: Some(0),
            ..atividade(4, TipoAtividade::ChamadaPerdida)
        };
        assert_eq!(sem_conversa.destino(), None);
    }
}

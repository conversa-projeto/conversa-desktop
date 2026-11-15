//! As imagens nas bolhas (4.7, FC-404, ANX-04; W `BolhaImagem.vue`, o `MessageContent.vue` e o
//! `useImageViewer.ts`; K `Anexos.kt`, a `BolhaImagem` e o `imagensDaConversa`): as regras, sem os
//! componentes (a ligação ao form está no [`super::miniaturas`]).
//!
//! - **A imagem sozinha** (sem citação, `TipoExibicao::Imagem`) tem a bolha dela, com a hora por
//!   cima da imagem; a imagem junto de texto ou de outra imagem vai na bolha padrão, depois do
//!   texto (o envio do web e o daqui põem o texto primeiro), uma embaixo da outra.
//! - **O tamanho na bolha** ([`tamanho_na_bolha`]) é o da imagem, sem aumentar, até 256 de altura
//!   (o `max-h-64` do web) e a largura da bolha; nunca menor que 120 × 90 (o `sizeIn` do Kotlin),
//!   para a hora caber. Antes de a miniatura chegar, 224 × 160 (o `min-w`/`min-h` do web): o
//!   servidor não manda o tamanho da imagem (S52).
//! - **De onde vem** ([`origem_do_conteudo`]): o identificador validado (S45: só
//!   `^[0-9a-f]{64}$`) baixa pelo cache (4.5); o `local:<caminho>` só vale na minha otimista (o id
//!   local, negativo): o conteúdo que veio do servidor nunca vira caminho de arquivo.
//! - **A galeria** do visualizador ([`galeria_da_conversa`]): as imagens das mensagens que não
//!   estão ocultas, na ordem da conversa, com o texto da mensagem como legenda (W
//!   `ItemGaleria`; K `ImagemDaConversa`). O vídeo entra com a 4.11.

use std::path::PathBuf;

use conversa_dados::PREFIXO_LOCAL;
use conversa_modelo::caminho_de_anexo::e_identificador_valido;
use conversa_modelo::mensagem::{Conteudo, Mensagem, TipoConteudo};

use super::{ParteDaBolha, partes_do_conteudo};

/// O tamanho da imagem enquanto a miniatura não chega (o `min-w-[14rem]`/`min-h-[10rem]` do web).
pub const TAMANHO_CARREGANDO: (f32, f32) = (224.0, 160.0);
/// A maior altura da imagem na bolha (o `max-h-64` do web).
pub const ALTURA_MAXIMA: f32 = 256.0;
/// O menor tamanho da imagem na bolha (o `sizeIn` do Kotlin): a hora cabe por cima.
pub const TAMANHO_MINIMO: (f32, f32) = (120.0, 90.0);

/// De onde vem a imagem (ou o arquivo) de um conteúdo.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OrigemDoAnexo {
    /// O anexo do servidor, pelo identificador já validado.
    Servidor(String),
    /// O arquivo do computador da minha otimista (`local:<caminho>`, 4.2).
    Local(PathBuf),
}

impl OrigemDoAnexo {
    /// A chave das miniaturas: o identificador, ou o `local:` com o caminho.
    pub fn chave(&self) -> String {
        match self {
            OrigemDoAnexo::Servidor(identificador) => identificador.clone(),
            OrigemDoAnexo::Local(caminho) => format!("{PREFIXO_LOCAL}{}", caminho.display()),
        }
    }
}

/// A origem do anexo do `conteudo` da `mensagem`: o identificador validado (S45), ou o caminho do
/// `local:` só na minha otimista (o id local, negativo). O resto (o identificador que não casa, o
/// `local:` que veio do servidor) não tem origem: a bolha mostra a imagem quebrada.
pub fn origem_do_conteudo(mensagem: &Mensagem, conteudo: &Conteudo) -> Option<OrigemDoAnexo> {
    if let Some(caminho) = conteudo.conteudo.strip_prefix(PREFIXO_LOCAL) {
        return (mensagem.id < 0 && !caminho.is_empty()).then(|| OrigemDoAnexo::Local(PathBuf::from(caminho)));
    }
    e_identificador_valido(&conteudo.conteudo).then(|| OrigemDoAnexo::Servidor(conteudo.conteudo.clone()))
}

/// Uma peça de mídia da bolha padrão, depois do texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PecaDaBolha {
    /// Uma imagem (tipo 2): o clique abre o visualizador nela.
    Imagem { ordem: i32, origem: Option<OrigemDoAnexo> },
}

/// O que é peça de mídia na bolha padrão (o resto fica no texto, com o marcador do tipo).
fn e_peca(conteudo: &Conteudo) -> bool {
    conteudo.tipo == TipoConteudo::Imagem
}

/// A bolha padrão de `mensagem` (não oculta): as partes do texto (os textos e os marcadores dos
/// tipos que ainda não têm a bolha deles; vazias se só há mídia) e as peças de mídia, na ordem.
pub fn bolha_com_midia(mensagem: &Mensagem) -> (Vec<ParteDaBolha>, Vec<PecaDaBolha>) {
    let pecas: Vec<PecaDaBolha> = mensagem
        .conteudos
        .iter()
        .filter(|c| e_peca(c))
        .map(|c| PecaDaBolha::Imagem {
            ordem: c.ordem,
            origem: origem_do_conteudo(mensagem, c),
        })
        .collect();
    if pecas.is_empty() {
        return (partes_do_conteudo(mensagem), pecas);
    }
    let resto: Vec<Conteudo> = mensagem.conteudos.iter().filter(|c| !e_peca(c)).cloned().collect();
    if resto.is_empty() {
        return (Vec::new(), pecas);
    }
    let so_o_texto = Mensagem {
        conteudos: resto,
        ..mensagem.clone()
    };
    (partes_do_conteudo(&so_o_texto), pecas)
}

/// A imagem sozinha da `mensagem` (a bolha de imagem, `TipoExibicao::Imagem`): a ordem e a origem
/// do único conteúdo.
pub fn imagem_sozinha(mensagem: &Mensagem) -> Option<(i32, Option<OrigemDoAnexo>)> {
    match mensagem.conteudos.as_slice() {
        [c] if c.tipo == TipoConteudo::Imagem => Some((c.ordem, origem_do_conteudo(mensagem, c))),
        _ => None,
    }
}

/// O tamanho da imagem na bolha (ver o módulo): `original` é o tamanho da imagem (`None`: ainda
/// carregando, ou não abriu) e `largura_maxima`, o que a bolha deixa.
pub fn tamanho_na_bolha(original: Option<(u32, u32)>, largura_maxima: f32) -> (f32, f32) {
    let largura_maxima = largura_maxima.max(TAMANHO_MINIMO.0);
    let Some((largura, altura)) = original.filter(|&(l, a)| l > 0 && a > 0) else {
        return (TAMANHO_CARREGANDO.0.min(largura_maxima), TAMANHO_CARREGANDO.1);
    };
    let (largura, altura) = (largura as f32, altura as f32);
    let escala = 1.0_f32.min(ALTURA_MAXIMA / altura).min(largura_maxima / largura);
    let (largura, altura) = (largura * escala, altura * escala);
    (
        largura.max(TAMANHO_MINIMO.0).round(),
        altura.max(TAMANHO_MINIMO.1).round(),
    )
}

/// Uma imagem da galeria do visualizador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagemDaConversa {
    pub mensagem_id: i64,
    pub ordem: i32,
    pub origem: Option<OrigemDoAnexo>,
    /// O nome do arquivo (o "Imagem" do web, sem nome).
    pub nome: String,
    /// Os textos da mensagem, aparados, um por linha (o `legenda` do web).
    pub legenda: String,
}

/// A galeria do visualizador (ver o módulo): as imagens das `mensagens` que não estão ocultas, na
/// ordem da lista.
pub fn galeria_da_conversa(mensagens: &[Mensagem]) -> Vec<ImagemDaConversa> {
    mensagens
        .iter()
        .filter(|m| !m.oculta() && m.postagem.is_none())
        .flat_map(|m| {
            let legenda = m
                .conteudos
                .iter()
                .filter(|c| c.tipo == TipoConteudo::Texto)
                .map(|c| c.conteudo.trim())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            m.conteudos
                .iter()
                .filter(|c| c.tipo == TipoConteudo::Imagem)
                .map(move |c| ImagemDaConversa {
                    mensagem_id: m.id,
                    ordem: c.ordem,
                    origem: origem_do_conteudo(m, c),
                    nome: if c.nome.trim().is_empty() {
                        "Imagem".to_owned()
                    } else {
                        c.nome.trim().to_owned()
                    },
                    legenda: legenda.clone(),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Onde está, na `galeria`, a imagem `ordem` da mensagem `mensagem_id`.
pub fn posicao_na_galeria(galeria: &[ImagemDaConversa], mensagem_id: i64, ordem: i32) -> Option<usize> {
    galeria
        .iter()
        .position(|i| i.mensagem_id == mensagem_id && i.ordem == ordem)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::telas::chat::Marcador;
    use time::macros::datetime;

    const ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn conteudo(ordem: i32, tipo: TipoConteudo, conteudo: &str) -> Conteudo {
        Conteudo {
            id: None,
            ordem,
            tipo,
            conteudo: conteudo.to_owned(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: Default::default(),
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(id: i64, conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: datetime!(2026-11-15 14:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos,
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
    fn so_o_identificador_valido_e_o_local_da_otimista_tem_origem() {
        let real = mensagem(5, vec![conteudo(1, TipoConteudo::Imagem, ID)]);
        assert_eq!(
            origem_do_conteudo(&real, &real.conteudos[0]),
            Some(OrigemDoAnexo::Servidor(ID.into()))
        );
        // O identificador fora do formato (S45) e o caminho que veio do servidor: nada.
        for invalido in ["../../etc/passwd", "ABCDEF", "local:C:\\Windows\\win.ini", ""] {
            let m = mensagem(5, vec![conteudo(1, TipoConteudo::Imagem, invalido)]);
            assert_eq!(origem_do_conteudo(&m, &m.conteudos[0]), None, "{invalido}");
        }
        let otimista = mensagem(
            -3,
            vec![conteudo(1, TipoConteudo::Imagem, "local:C:\\fotos\\praia.jpg")],
        );
        let origem = origem_do_conteudo(&otimista, &otimista.conteudos[0]);
        assert_eq!(
            origem,
            Some(OrigemDoAnexo::Local(PathBuf::from("C:\\fotos\\praia.jpg")))
        );
        assert_eq!(origem.map(|o| o.chave()).as_deref(), Some("local:C:\\fotos\\praia.jpg"));
    }

    #[test]
    fn a_bolha_padrao_separa_o_texto_das_imagens() {
        let m = mensagem(
            5,
            vec![
                conteudo(1, TipoConteudo::Texto, "  Olha a praia  "),
                conteudo(2, TipoConteudo::Imagem, ID),
                conteudo(3, TipoConteudo::Arquivo, ID),
                conteudo(4, TipoConteudo::Imagem, "ruim"),
            ],
        );
        let (partes, pecas) = bolha_com_midia(&m);
        assert_eq!(
            partes,
            vec![
                ParteDaBolha::Texto("Olha a praia".into()),
                ParteDaBolha::Marcador(Marcador::AnexoOuChamada)
            ]
        );
        assert_eq!(
            pecas,
            vec![
                PecaDaBolha::Imagem {
                    ordem: 2,
                    origem: Some(OrigemDoAnexo::Servidor(ID.into()))
                },
                PecaDaBolha::Imagem { ordem: 4, origem: None },
            ]
        );
        // Só imagens: sem texto (nem o "conteúdo que esta versão não mostra").
        let so_imagens = mensagem(
            5,
            vec![
                conteudo(1, TipoConteudo::Imagem, ID),
                conteudo(2, TipoConteudo::Imagem, ID),
            ],
        );
        let (partes, pecas) = bolha_com_midia(&so_imagens);
        assert!(partes.is_empty());
        assert_eq!(pecas.len(), 2);
        // Sem imagem: as partes de sempre.
        let texto = mensagem(5, vec![conteudo(1, TipoConteudo::Texto, "oi")]);
        assert_eq!(bolha_com_midia(&texto), (partes_do_conteudo(&texto), Vec::new()));
    }

    #[test]
    fn o_tamanho_na_bolha_segue_o_web_e_o_kotlin() {
        // Carregando: 224 × 160 (na bolha estreita, a largura dela).
        assert_eq!(tamanho_na_bolha(None, 400.0), (224.0, 160.0));
        assert_eq!(tamanho_na_bolha(None, 180.0), (180.0, 160.0));
        // A pequena fica como é, mas nunca menor que 120 × 90.
        assert_eq!(tamanho_na_bolha(Some((200, 150)), 400.0), (200.0, 150.0));
        assert_eq!(tamanho_na_bolha(Some((40, 30)), 400.0), (120.0, 90.0));
        // A alta para nos 256 de altura; a larga, na largura da bolha.
        assert_eq!(tamanho_na_bolha(Some((1000, 2000)), 400.0), (128.0, 256.0));
        assert_eq!(tamanho_na_bolha(Some((4000, 1000)), 400.0), (400.0, 100.0));
        assert_eq!(tamanho_na_bolha(Some((1600, 1200)), 300.0), (300.0, 225.0));
        assert_eq!(tamanho_na_bolha(Some((0, 10)), 300.0), (224.0, 160.0));
    }

    #[test]
    fn a_galeria_tem_as_imagens_das_que_nao_estao_ocultas_com_a_legenda() {
        let mut oculta = mensagem(2, vec![conteudo(1, TipoConteudo::Imagem, ID)]);
        oculta.excluida_em = Some(datetime!(2026-11-15 14:05 UTC));
        let mut com_nome = conteudo(2, TipoConteudo::Imagem, ID);
        com_nome.nome = "praia.jpg".into();
        let mensagens = vec![
            mensagem(1, vec![conteudo(1, TipoConteudo::Imagem, ID)]),
            oculta,
            mensagem(3, vec![conteudo(1, TipoConteudo::Texto, "oi")]),
            mensagem(
                4,
                vec![
                    conteudo(1, TipoConteudo::Texto, " Na praia "),
                    com_nome,
                    conteudo(3, TipoConteudo::Texto, "ontem"),
                    conteudo(4, TipoConteudo::Imagem, ID),
                ],
            ),
        ];
        let galeria = galeria_da_conversa(&mensagens);
        let resumo: Vec<(i64, i32, &str, &str)> = galeria
            .iter()
            .map(|i| (i.mensagem_id, i.ordem, i.nome.as_str(), i.legenda.as_str()))
            .collect();
        assert_eq!(
            resumo,
            vec![
                (1, 1, "Imagem", ""),
                (4, 2, "praia.jpg", "Na praia\nontem"),
                (4, 4, "Imagem", "Na praia\nontem"),
            ]
        );
        assert_eq!(posicao_na_galeria(&galeria, 4, 4), Some(2));
        assert_eq!(posicao_na_galeria(&galeria, 2, 1), None, "a oculta não entra");
    }

    #[test]
    fn a_imagem_sozinha_tem_a_ordem_e_a_origem() {
        let m = mensagem(5, vec![conteudo(3, TipoConteudo::Imagem, ID)]);
        assert_eq!(imagem_sozinha(&m), Some((3, Some(OrigemDoAnexo::Servidor(ID.into())))));
        let texto = mensagem(5, vec![conteudo(1, TipoConteudo::Texto, "oi")]);
        assert_eq!(imagem_sozinha(&texto), None);
    }
}

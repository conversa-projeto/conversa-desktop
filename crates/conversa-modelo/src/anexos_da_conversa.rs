//! Os anexos das conversas (TODO 8.15 e 8.26, FC-809, FC-424, ANX-13; W `components/AnexosLista.vue`
//! e `AnexosPage.vue`; K `core/model` `AnexosDaConversa.kt`; doc 01 §8.5): o `GET /anexos` com os
//! filtros de direção e de tipo, as páginas de 60 (do mais novo ao mais antigo, pelo `antes`) e o
//! que cada item mostra.
//!
//! Uma tela só serve às duas linhas do `TODO.md`: a conversa `0` é "todas as da pessoa" (a seção
//! Anexos da barra, 8.26, com o nome da conversa em cada item), e outra é a conversa escolhida (o
//! "Ver anexos" do painel do grupo, 8.15).
//!
//! **Segurança (S45):** o identificador do item vira caminho no cache e parâmetro de URL; só entra
//! no modelo o que casa com `^[0-9a-f]{64}$` ([`IdentificadorDeAnexo`]). O item com outro
//! identificador (ou com um tipo que não é anexo) fica de fora da lista.

use time::{Date, OffsetDateTime, UtcOffset};

use crate::caminho_de_anexo::IdentificadorDeAnexo;
use crate::mensagem::TipoConteudo;

/// "Todos / Enviados / Recebidos" (o `direcao` da rota).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DirecaoAnexos {
    #[default]
    Todos,
    Enviados,
    Recebidos,
}

impl DirecaoAnexos {
    /// Na ordem dos botões do web.
    pub const TODAS: [Self; 3] = [Self::Todos, Self::Enviados, Self::Recebidos];

    /// O valor do `direcao` na rota: vazio, `enviados` ou `recebidos`.
    pub fn chave(self) -> &'static str {
        match self {
            Self::Todos => "",
            Self::Enviados => "enviados",
            Self::Recebidos => "recebidos",
        }
    }
}

/// "Todos / Imagens / Arquivos / Áudios / Gravações" (o `tipos` da rota). Vídeo é arquivo (doc 01
/// §8.1: não há tipo de vídeo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FiltroAnexos {
    #[default]
    Todos,
    Imagens,
    Arquivos,
    Audios,
    Gravacoes,
}

impl FiltroAnexos {
    /// Na ordem dos botões do web.
    pub const TODOS: [Self; 5] = [
        Self::Todos,
        Self::Imagens,
        Self::Arquivos,
        Self::Audios,
        Self::Gravacoes,
    ];

    /// Os tipos de conteúdo do filtro.
    pub fn tipos(self) -> &'static [TipoConteudo] {
        match self {
            Self::Todos => &[
                TipoConteudo::Imagem,
                TipoConteudo::Arquivo,
                TipoConteudo::Audio,
                TipoConteudo::GravacaoAudio,
            ],
            Self::Imagens => &[TipoConteudo::Imagem],
            Self::Arquivos => &[TipoConteudo::Arquivo],
            Self::Audios => &[TipoConteudo::Audio],
            Self::Gravacoes => &[TipoConteudo::GravacaoAudio],
        }
    }

    /// O CSV da rota: `2,3,4,5` (o web manda os quatro no "Todos").
    pub fn parametro(self) -> String {
        self.tipos()
            .iter()
            .map(|t| t.codigo().to_string())
            .collect::<Vec<_>>()
            .join(",")
    }

    /// As imagens ficam em grade (o `grid` do web); os outros, em lista.
    pub fn em_grade(self) -> bool {
        self == Self::Imagens
    }
}

/// A página do web: 60 por vez; menos que isso, acabou.
pub const LIMITE_ANEXOS: usize = 60;

/// Um anexo da galeria (doc 01 §8.5). O mesmo anexo enviado em várias mensagens vem uma vez por
/// mensagem (o `anexo_id` se repete).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnexoDaConversa {
    pub anexo_id: i64,
    /// Validado (S45): pode virar caminho no cache e parâmetro do `GET /anexo`.
    pub identificador: IdentificadorDeAnexo,
    /// O nome que veio (vazio quando não veio; a tela mostra "Sem nome", como o web).
    pub nome: String,
    /// A extensão que veio (vazia quando não veio).
    pub extensao: String,
    pub tamanho: u64,
    pub criado_em: Option<OffsetDateTime>,
    /// Imagem, arquivo, áudio ou gravação.
    pub tipo: TipoConteudo,
    pub mensagem_id: i64,
    pub conversa_id: i64,
    /// A descrição do grupo; a direta não tem (vale o nome dela na lista: o da outra pessoa).
    pub conversa_descricao: Option<String>,
    pub autor_id: i64,
    pub autor_nome: String,
}

impl AnexoDaConversa {
    /// A extensão do arquivo: a do campo `extensao` ou, sem ela, a do nome; minúscula, sem o ponto
    /// (o `normalizarExtensaoArquivo` do web).
    pub fn extensao_do_arquivo(&self) -> String {
        let bruta = if self.extensao.trim().is_empty() {
            self.nome.rsplit_once('.').map(|(_, e)| e).unwrap_or_default()
        } else {
            self.extensao.as_str()
        };
        bruta.trim().trim_start_matches('.').to_lowercase()
    }

    /// O nome da conversa do item, para a lista de todas (W `nomeConversa`): a descrição que veio,
    /// ou o título da conversa na lista da conta (`titulo_na_lista`, o da outra pessoa na direta).
    /// Sem nenhum, vazio (a linha não mostra a conversa).
    pub fn nome_da_conversa(&self, titulo_na_lista: Option<&str>) -> String {
        self.conversa_descricao
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .or_else(|| titulo_na_lista.map(str::trim).filter(|t| !t.is_empty()))
            .unwrap_or_default()
            .to_owned()
    }
}

/// O que se pede ao servidor numa leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConsultaDeAnexos {
    /// `0`: todas as conversas da pessoa (8.26).
    pub conversa: i64,
    pub direcao: DirecaoAnexos,
    pub filtro: FiltroAnexos,
    /// O `anexo_id` do último da página de antes; `0` na primeira.
    pub antes: i64,
}

/// A data curta do item, como o `formatarDataCurta` do web e o `dataDoAnexo` do Kotlin: de hoje,
/// só a hora (`HH:mm`); de outro dia, `dd/mm/aa`. O `momento` vai ao `fuso`; `hoje` é o dia local.
pub fn data_do_anexo(momento: OffsetDateTime, fuso: UtcOffset, hoje: Date) -> String {
    let local = momento.to_offset(fuso);
    if local.date() == hoje {
        format!("{:02}:{:02}", local.hour(), local.minute())
    } else {
        format!(
            "{:02}/{:02}/{:02}",
            local.day(),
            u8::from(local.month()),
            local.year().rem_euclid(100)
        )
    }
}

/// Fim da lista: veio menos que uma página.
pub fn acabou_a_pagina(recebidos: usize) -> bool {
    recebidos < LIMITE_ANEXOS
}

/// O `antes` da próxima página: o `anexo_id` do último que veio (`0` sem nenhum).
pub fn antes_da_proxima(itens: &[AnexoDaConversa]) -> i64 {
    itens.last().map_or(0, |a| a.anexo_id)
}

/// Quantas colunas a grade das imagens tem na `largura` (em pixels): de 3 a 6, como o
/// `grid-cols-3 … lg:grid-cols-6` do web, uma a cada 140 px.
pub fn colunas_da_grade(largura: f32) -> usize {
    if !largura.is_finite() || largura <= 0.0 {
        return 3;
    }
    ((largura / 140.0).floor() as usize).clamp(3, 6)
}

/// Quantas linhas a grade de `quantos` itens tem com `colunas` por linha.
pub fn linhas_da_grade(quantos: usize, colunas: usize) -> usize {
    if colunas == 0 {
        return 0;
    }
    quantos.div_ceil(colunas)
}

/// A segunda linha do item: o tamanho, a data e, na lista de todas, o nome da conversa, com o
/// "·" do web entre eles (o que vier vazio não entra).
pub fn detalhe_do_anexo(tamanho: &str, data: &str, conversa: Option<&str>) -> String {
    [Some(tamanho), Some(data), conversa]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

#[cfg(test)]
mod testes {
    use time::macros::{date, datetime, offset};

    use super::*;

    const ID: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn anexo(id: i64) -> AnexoDaConversa {
        AnexoDaConversa {
            anexo_id: id,
            identificador: IdentificadorDeAnexo::validar(ID).expect("válido"),
            nome: "festa.MP4".into(),
            extensao: String::new(),
            tamanho: 10,
            criado_em: None,
            tipo: TipoConteudo::Arquivo,
            mensagem_id: id * 10,
            conversa_id: 3,
            conversa_descricao: None,
            autor_id: 8,
            autor_nome: "Ana".into(),
        }
    }

    #[test]
    fn os_filtros_viram_o_csv_dos_tipos_e_a_direcao_a_chave_da_rota() {
        assert_eq!(FiltroAnexos::Todos.parametro(), "2,3,4,5");
        assert_eq!(FiltroAnexos::Imagens.parametro(), "2");
        assert_eq!(FiltroAnexos::Arquivos.parametro(), "3");
        assert_eq!(FiltroAnexos::Audios.parametro(), "4");
        assert_eq!(FiltroAnexos::Gravacoes.parametro(), "5");
        assert_eq!(DirecaoAnexos::Todos.chave(), "");
        assert_eq!(DirecaoAnexos::Enviados.chave(), "enviados");
        assert_eq!(DirecaoAnexos::Recebidos.chave(), "recebidos");
        assert!(FiltroAnexos::Imagens.em_grade());
        assert!(FiltroAnexos::TODOS.iter().filter(|f| f.em_grade()).count() == 1);
    }

    #[test]
    fn a_data_de_hoje_e_so_a_hora_e_a_de_outro_dia_a_data_curta() {
        let hoje = date!(2026 - 10 - 09);
        assert_eq!(
            data_do_anexo(datetime!(2026-10-09 14:05 UTC), offset!(UTC), hoje),
            "14:05"
        );
        assert_eq!(
            data_do_anexo(datetime!(2026-10-08 23:59 UTC), offset!(UTC), hoje),
            "08/10/26"
        );
        // 01:30 em UTC ainda é ontem em São Paulo.
        assert_eq!(
            data_do_anexo(datetime!(2026-10-09 01:30 UTC), offset!(-3), hoje),
            "08/10/26"
        );
        assert_eq!(
            data_do_anexo(datetime!(2026-10-09 13:00 UTC), offset!(-3), hoje),
            "10:00"
        );
    }

    #[test]
    fn a_pagina_acaba_com_menos_de_60_e_a_proxima_vai_pelo_ultimo() {
        assert!(acabou_a_pagina(59));
        assert!(acabou_a_pagina(0));
        assert!(!acabou_a_pagina(60));
        assert_eq!(antes_da_proxima(&[]), 0);
        assert_eq!(antes_da_proxima(&[anexo(200), anexo(141)]), 141);
    }

    #[test]
    fn o_nome_da_conversa_vem_da_descricao_ou_da_lista() {
        let mut item = anexo(1);
        assert_eq!(item.nome_da_conversa(None), "");
        assert_eq!(item.nome_da_conversa(Some("  Bruno Lima ")), "Bruno Lima");
        item.conversa_descricao = Some("Projeto".into());
        assert_eq!(item.nome_da_conversa(Some("Outro")), "Projeto");
        item.conversa_descricao = Some("   ".into());
        assert_eq!(item.nome_da_conversa(Some("Outro")), "Outro");
    }

    #[test]
    fn a_extensao_vem_do_campo_ou_do_nome() {
        let mut item = anexo(1);
        assert_eq!(item.extensao_do_arquivo(), "mp4");
        item.extensao = ".PDF ".into();
        assert_eq!(item.extensao_do_arquivo(), "pdf");
        item.extensao = String::new();
        item.nome = "sem-extensao".into();
        assert_eq!(item.extensao_do_arquivo(), "");
    }

    #[test]
    fn a_grade_tem_de_3_a_6_colunas_e_as_linhas_arredondam_para_cima() {
        assert_eq!(colunas_da_grade(300.0), 3);
        assert_eq!(colunas_da_grade(560.0), 4);
        assert_eq!(colunas_da_grade(700.0), 5);
        assert_eq!(colunas_da_grade(2000.0), 6);
        assert_eq!(colunas_da_grade(f32::NAN), 3);
        assert_eq!(linhas_da_grade(0, 4), 0);
        assert_eq!(linhas_da_grade(7, 3), 3);
        assert_eq!(linhas_da_grade(6, 3), 2);
        assert_eq!(linhas_da_grade(5, 0), 0);
    }

    #[test]
    fn o_detalhe_junta_o_que_veio_com_o_ponto_do_web() {
        assert_eq!(detalhe_do_anexo("2.0 KB", "06/10/26", None), "2.0 KB · 06/10/26");
        assert_eq!(
            detalhe_do_anexo("2.0 KB", "06/10/26", Some("Projeto")),
            "2.0 KB · 06/10/26 · Projeto"
        );
        assert_eq!(detalhe_do_anexo("2.0 KB", "", Some(" ")), "2.0 KB");
    }
}

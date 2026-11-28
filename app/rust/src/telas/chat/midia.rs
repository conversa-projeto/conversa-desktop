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
//!   `ItemGaleria`; K `ImagemDaConversa`). O vídeo abre no visualizador dele (4.11), fora da
//!   galeria.
//! - **O arquivo** (tipo 3) é uma linha da bolha padrão (4.10; W `MessageContent.vue`, K
//!   `LinhaArquivo`): o ícone pelo tipo, o nome e os botões, só com o identificador validado (a
//!   minha otimista, como no web, fica sem eles). O "Abrir" aparece no PDF, no HTML e nos do
//!   Office, como no web.
//! - **O vídeo** (o arquivo com a extensão de vídeo, 4.11, ANX-05; W `PlayerVideo.vue` na bolha)
//!   vai na bolha como a imagem: o primeiro quadro, com o "play" por cima, e o clique abre o
//!   visualizador de vídeo. A miniatura tem a chave dela ([`chave_do_video`]): o mesmo
//!   identificador mandado como imagem não se mistura.

use std::path::PathBuf;

use conversa_dados::PREFIXO_LOCAL;
use conversa_modelo::caminho_de_anexo::e_identificador_valido;
use conversa_modelo::mensagem::{Conteudo, Mensagem, TipoConteudo};
use conversa_modelo::permissoes::eh_nome_de_video;

use super::{ParteDaBolha, partes_do_conteudo};

/// O começo da chave da miniatura de um vídeo (a do primeiro quadro).
const PREFIXO_DO_VIDEO: &str = "video:";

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
    /// Um arquivo (tipo 3): a linha com o ícone, o nome e os botões (4.10).
    Arquivo(ArquivoDaBolha),
    /// Um vídeo (o arquivo com a extensão de vídeo, 4.11): o primeiro quadro com o "play"; o
    /// clique abre o visualizador de vídeo.
    Video(VideoDaBolha),
    /// Um trecho de texto entre as peças ([`bolha_na_ordem`]): os textos seguidos (e os marcadores
    /// dos tipos sem bolha própria) entre uma peça e a outra, no `Markdown` da cópia da peça.
    Texto(Vec<ParteDaBolha>),
}

/// O que a bolha do vídeo mostra e o visualizador abre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoDaBolha {
    pub ordem: i32,
    /// O nome que veio (a tela mostra este; o disco usa o sanitizado), ou "Arquivo".
    pub nome: String,
    /// A extensão (minúscula, sem o ponto; uma das de vídeo): o formato, e o fim do nome da cópia
    /// que o decodificador e o programa do sistema abrem.
    pub extensao: String,
    /// O identificador validado (S45) ou a minha otimista (`local:`); `None`: o identificador que
    /// não casa (o quadro fica com o ícone do vídeo, e o clique não abre nada).
    pub origem: Option<OrigemDoAnexo>,
}

impl VideoDaBolha {
    /// O identificador do anexo do servidor (o "Baixar vídeo" do visualizador).
    pub fn identificador(&self) -> Option<&str> {
        match &self.origem {
            Some(OrigemDoAnexo::Servidor(identificador)) => Some(identificador),
            _ => None,
        }
    }
}

/// A chave da miniatura do vídeo de `origem` (o primeiro quadro): a da origem, com o começo dos
/// vídeos.
pub fn chave_do_video(origem: &OrigemDoAnexo) -> String {
    format!("{PREFIXO_DO_VIDEO}{}", origem.chave())
}

/// O que a linha do arquivo mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArquivoDaBolha {
    pub ordem: i32,
    /// O nome que veio (a tela mostra este; o disco usa o sanitizado), ou "Arquivo".
    pub nome: String,
    /// O identificador validado (S45). `None`: a minha otimista (`local:`) ou o identificador que
    /// não casa, sem os botões.
    pub identificador: Option<String>,
    pub tipo: TipoDoArquivo,
    /// A extensão do conteúdo (minúscula, sem o ponto): a da cópia que o "Abrir" entrega ao
    /// programa do sistema (4.21).
    pub extensao: String,
}

/// O tipo do arquivo pela extensão (o `extensao` do conteúdo ou a do nome, como o
/// `normalizarExtensaoArquivo` do web): o ícone e o "Abrir".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDoArquivo {
    Pdf,
    Html,
    /// O `docx`, o `xlsx` e o `pptx` (o `formatoOffice` do web).
    Office,
    Video,
    Outro,
}

impl TipoDoArquivo {
    /// O tipo do `conteudo`.
    pub fn do_conteudo(conteudo: &Conteudo) -> Self {
        let extensao = extensao_do_conteudo(conteudo);
        match extensao.as_str() {
            "pdf" => Self::Pdf,
            "html" | "htm" => Self::Html,
            "docx" | "xlsx" | "pptx" => Self::Office,
            _ if eh_nome_de_video(&format!("x.{extensao}")) => Self::Video,
            _ => Self::Outro,
        }
    }

    /// O web abre estes num visualizador; aqui, o "Abrir" (4.10): o PDF (4.18), o `.docx` e o
    /// `.xlsx` (4.25) nos visualizadores do app, os outros no programa do sistema.
    pub fn abre(self) -> bool {
        matches!(self, Self::Pdf | Self::Html | Self::Office)
    }
}

/// A extensão do conteúdo: a do campo `extensao` ou, sem ela, a do nome; minúscula, sem o ponto.
fn extensao_do_conteudo(conteudo: &Conteudo) -> String {
    let bruta = if conteudo.extensao.trim().is_empty() {
        conteudo.nome.rsplit_once('.').map(|(_, e)| e).unwrap_or_default()
    } else {
        conteudo.extensao.as_str()
    };
    bruta.trim().trim_start_matches('.').to_lowercase()
}

/// O nome do arquivo na tela (o "Arquivo" do web quando não veio).
pub fn nome_do_arquivo(conteudo: &Conteudo) -> String {
    let nome = conteudo.nome.trim();
    if nome.is_empty() {
        aylis::tr("Arquivo")
    } else {
        nome.to_owned()
    }
}

/// O que é peça de mídia na bolha padrão (o resto fica no texto, com o marcador do tipo).
fn e_peca(conteudo: &Conteudo) -> bool {
    matches!(conteudo.tipo, TipoConteudo::Imagem | TipoConteudo::Arquivo)
}

/// A peça do `conteudo` (que é peça).
fn peca(mensagem: &Mensagem, conteudo: &Conteudo) -> PecaDaBolha {
    if conteudo.tipo == TipoConteudo::Arquivo && TipoDoArquivo::do_conteudo(conteudo) == TipoDoArquivo::Video {
        return PecaDaBolha::Video(VideoDaBolha {
            ordem: conteudo.ordem,
            nome: nome_do_arquivo(conteudo),
            extensao: extensao_do_conteudo(conteudo),
            origem: origem_do_conteudo(mensagem, conteudo),
        });
    }
    if conteudo.tipo == TipoConteudo::Arquivo {
        let identificador = match origem_do_conteudo(mensagem, conteudo) {
            Some(OrigemDoAnexo::Servidor(identificador)) => Some(identificador),
            _ => None,
        };
        return PecaDaBolha::Arquivo(ArquivoDaBolha {
            ordem: conteudo.ordem,
            nome: nome_do_arquivo(conteudo),
            identificador,
            tipo: TipoDoArquivo::do_conteudo(conteudo),
            extensao: extensao_do_conteudo(conteudo),
        });
    }
    PecaDaBolha::Imagem {
        ordem: conteudo.ordem,
        origem: origem_do_conteudo(mensagem, conteudo),
    }
}

/// A bolha padrão de `mensagem` (não oculta): as partes do texto (os textos e os marcadores dos
/// tipos que ainda não têm a bolha deles; vazias se só há mídia) e as peças de mídia, na ordem.
pub fn bolha_com_midia(mensagem: &Mensagem) -> (Vec<ParteDaBolha>, Vec<PecaDaBolha>) {
    let pecas: Vec<PecaDaBolha> = mensagem
        .conteudos
        .iter()
        .filter(|c| e_peca(c))
        .map(|c| peca(mensagem, c))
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

/// A bolha padrão de `mensagem` (não oculta) com os conteúdos na ordem do `ordem`, como o web
/// (W `BolhaPadrao.vue` e `MessageContent.vue`, que mostram um conteúdo depois do outro). Quando
/// algum texto vem depois de uma imagem ou de um arquivo (a `[imagem, texto, imagem]`), tudo vai
/// nas peças, na ordem: cada trecho de texto entre elas vira um [`PecaDaBolha::Texto`], e as
/// partes do texto de cima ficam vazias. Sem texto depois de peça, o mesmo de [`bolha_com_midia`]
/// (o texto em cima e as peças embaixo, que já é a ordem).
pub fn bolha_na_ordem(mensagem: &Mensagem) -> (Vec<ParteDaBolha>, Vec<PecaDaBolha>) {
    let mut conteudos: Vec<&Conteudo> = mensagem.conteudos.iter().collect();
    conteudos.sort_by_key(|c| c.ordem);
    let intercalada = conteudos.iter().skip_while(|c| !e_peca(c)).any(|c| conta_no_trecho(c));
    if !intercalada {
        if conteudos
            .iter()
            .zip(&mensagem.conteudos)
            .all(|(a, b)| std::ptr::eq(*a, b))
        {
            return bolha_com_midia(mensagem);
        }
        let ordenada = Mensagem {
            conteudos: conteudos.into_iter().cloned().collect(),
            ..mensagem.clone()
        };
        return bolha_com_midia(&ordenada);
    }
    let mut blocos = Vec::new();
    let mut trecho: Vec<Conteudo> = Vec::new();
    let fechar = |trecho: &mut Vec<Conteudo>, blocos: &mut Vec<PecaDaBolha>| {
        if trecho.iter().any(|c| conta_no_trecho(&c)) {
            let so_o_trecho = Mensagem {
                conteudos: std::mem::take(trecho),
                ..mensagem.clone()
            };
            blocos.push(PecaDaBolha::Texto(partes_do_conteudo(&so_o_trecho)));
        }
        trecho.clear();
    };
    for c in conteudos {
        if e_peca(c) {
            fechar(&mut trecho, &mut blocos);
            blocos.push(peca(mensagem, c));
        } else {
            trecho.push(c.clone());
        }
    }
    fechar(&mut trecho, &mut blocos);
    (Vec::new(), blocos)
}

/// O conteúdo que não é peça e aparece no trecho (o texto em branco fica de fora, como em
/// [`partes_do_conteudo`]).
fn conta_no_trecho(conteudo: &&Conteudo) -> bool {
    !e_peca(conteudo) && (conteudo.tipo != TipoConteudo::Texto || !conteudo.conteudo.trim().is_empty())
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
        assert_eq!(partes, vec![ParteDaBolha::Texto("Olha a praia".into())]);
        assert_eq!(
            pecas,
            vec![
                PecaDaBolha::Imagem {
                    ordem: 2,
                    origem: Some(OrigemDoAnexo::Servidor(ID.into()))
                },
                PecaDaBolha::Arquivo(ArquivoDaBolha {
                    ordem: 3,
                    nome: "Arquivo".into(),
                    identificador: Some(ID.into()),
                    tipo: TipoDoArquivo::Outro,
                    extensao: String::new(),
                }),
                PecaDaBolha::Imagem { ordem: 4, origem: None },
            ]
        );
        // O áudio (tipo 4) continua com o marcador até a bolha dele.
        let audio = mensagem(5, vec![conteudo(1, TipoConteudo::Audio, ID)]);
        assert_eq!(
            bolha_com_midia(&audio).0,
            vec![ParteDaBolha::Marcador(Marcador::AnexoOuChamada)]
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
    fn o_arquivo_tem_o_tipo_pela_extensao_e_so_o_identificador_valido_tem_botoes() {
        let arquivo = |nome: &str, extensao: &str, texto: &str| {
            let mut c = conteudo(1, TipoConteudo::Arquivo, texto);
            c.nome = nome.into();
            c.extensao = extensao.into();
            c
        };
        let tipos = [
            ("relatorio.PDF", "", TipoDoArquivo::Pdf),
            ("pagina", "htm", TipoDoArquivo::Html),
            ("planilha.xlsx", "", TipoDoArquivo::Office),
            ("filme.mov", "", TipoDoArquivo::Video),
            ("sem nome", "mp4", TipoDoArquivo::Video),
            ("notas.txt", "", TipoDoArquivo::Outro),
            ("antigo.doc", "", TipoDoArquivo::Outro),
        ];
        for (nome, extensao, esperado) in tipos {
            assert_eq!(
                TipoDoArquivo::do_conteudo(&arquivo(nome, extensao, ID)),
                esperado,
                "{nome}"
            );
        }
        assert!(TipoDoArquivo::Pdf.abre() && TipoDoArquivo::Html.abre() && TipoDoArquivo::Office.abre());
        assert!(!TipoDoArquivo::Video.abre() && !TipoDoArquivo::Outro.abre());
        let ruim = mensagem(5, vec![arquivo("x.pdf", "", "../x")]);
        let otimista = mensagem(-2, vec![arquivo(" meu.pdf ", "", "local:C:\\x\\meu.pdf")]);
        for (m, nome) in [(&ruim, "x.pdf"), (&otimista, "meu.pdf")] {
            let pecas = bolha_com_midia(m).1;
            let [PecaDaBolha::Arquivo(a)] = pecas.as_slice() else {
                panic!("uma linha de arquivo: {pecas:?}");
            };
            assert_eq!((a.nome.as_str(), a.identificador.as_deref()), (nome, None));
        }
    }

    #[test]
    fn o_video_vai_na_bolha_como_a_imagem_com_a_chave_dele() {
        let video = |nome: &str, extensao: &str, texto: &str| {
            let mut c = conteudo(2, TipoConteudo::Arquivo, texto);
            c.nome = nome.into();
            c.extensao = extensao.into();
            c
        };
        let m = mensagem(
            5,
            vec![conteudo(1, TipoConteudo::Texto, "o jogo"), video("Gol.MP4", "", ID)],
        );
        let (partes, pecas) = bolha_com_midia(&m);
        assert_eq!(partes, vec![ParteDaBolha::Texto("o jogo".into())]);
        let esperado = VideoDaBolha {
            ordem: 2,
            nome: "Gol.MP4".into(),
            extensao: "mp4".into(),
            origem: Some(OrigemDoAnexo::Servidor(ID.into())),
        };
        assert_eq!(pecas, vec![PecaDaBolha::Video(esperado.clone())]);
        assert_eq!(esperado.identificador(), Some(ID));
        let o_video = |m: &Mensagem| match bolha_com_midia(m).1.as_slice() {
            [PecaDaBolha::Video(v)] => v.clone(),
            outras => panic!("o vídeo: {outras:?}"),
        };
        // A extensão do campo vale mais que a do nome; o WebM da câmera do web também é vídeo.
        let v = o_video(&mensagem(5, vec![video("camera", ".WebM", ID)]));
        assert_eq!((v.nome.as_str(), v.extensao.as_str()), ("camera", "webm"));
        // A minha otimista, pelo arquivo do computador, sem o identificador.
        let v = o_video(&mensagem(-4, vec![video("meu.mov", "", "local:C:\\v\\meu.mov")]));
        assert_eq!(v.origem, Some(OrigemDoAnexo::Local(PathBuf::from("C:\\v\\meu.mov"))));
        assert_eq!(v.identificador(), None);
        // O identificador que não casa: sem origem.
        let v = o_video(&mensagem(5, vec![video("x.mp4", "", "../x")]));
        assert_eq!(v.origem, None);
        // A chave da miniatura não é a da imagem do mesmo identificador.
        let origem = OrigemDoAnexo::Servidor(ID.into());
        assert_eq!(chave_do_video(&origem), format!("video:{ID}"));
        assert_ne!(chave_do_video(&origem), origem.chave());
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

    #[test]
    fn a_bolha_na_ordem_intercala_o_texto_e_as_pecas() {
        let imagem = |ordem| PecaDaBolha::Imagem {
            ordem,
            origem: Some(OrigemDoAnexo::Servidor(ID.into())),
        };
        let trecho = |t: &str| PecaDaBolha::Texto(vec![ParteDaBolha::Texto(t.into())]);
        // A [imagem, texto, imagem]: tudo nas peças, na ordem.
        let m = mensagem(
            23,
            vec![
                conteudo(1, TipoConteudo::Imagem, ID),
                conteudo(2, TipoConteudo::Texto, "Algo aqui"),
                conteudo(3, TipoConteudo::Imagem, ID),
            ],
        );
        assert_eq!(
            bolha_na_ordem(&m),
            (Vec::new(), vec![imagem(1), trecho("Algo aqui"), imagem(3)])
        );
        // A [texto, imagem, texto, imagem], com os conteúdos fora da ordem e um texto em branco.
        let m = mensagem(
            24,
            vec![
                conteudo(4, TipoConteudo::Imagem, ID),
                conteudo(3, TipoConteudo::Texto, "MENSAGEM"),
                conteudo(1, TipoConteudo::Texto, "MENSAGEM 1"),
                conteudo(2, TipoConteudo::Imagem, ID),
                conteudo(5, TipoConteudo::Texto, "   "),
            ],
        );
        assert_eq!(
            bolha_na_ordem(&m),
            (
                Vec::new(),
                vec![trecho("MENSAGEM 1"), imagem(2), trecho("MENSAGEM"), imagem(4)]
            )
        );
        // O texto só antes das peças fica em cima, como antes.
        let m = mensagem(
            5,
            vec![
                conteudo(1, TipoConteudo::Texto, "Olha"),
                conteudo(2, TipoConteudo::Imagem, ID),
                conteudo(3, TipoConteudo::Texto, " "),
            ],
        );
        assert_eq!(bolha_na_ordem(&m), bolha_com_midia(&m));
        assert_eq!(bolha_na_ordem(&m).0, vec![ParteDaBolha::Texto("Olha".into())]);
    }
}

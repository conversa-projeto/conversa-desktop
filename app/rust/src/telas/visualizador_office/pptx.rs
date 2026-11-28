//! A leitura do `.pptx` (ANX-16; W `@silurus/ooxml`, o `PptxScrollViewer`): o ZIP e o XML dos
//! slides viram a [`Apresentacao`], que a [`ligacao`](super::ligacao) desenha com as classes do
//! Aylis, um slide embaixo do outro. Sem tela: roda na thread do disco e tem os testes aqui.
//!
//! **O que entra:** o tamanho do slide (`p:sldSz`), os slides na ordem do `p:sldIdLst`, o fundo
//! (a cor, o primeiro tom do degradê ou a imagem; do slide, do layout ou do mestre), as formas e
//! os textos do mestre e do layout que não são marcadores de lugar (o logotipo, a faixa), quando
//! o `showMasterSp` deixa, e as formas do slide: os retângulos (com os cantos arredondados), as
//! elipses, as caixas de texto e os marcadores de lugar (o título, o corpo) com a posição, o
//! tamanho da letra, o alinhamento e os marcadores herdados do layout e do mestre; as imagens
//! PNG, JPEG, GIF e BMP; os grupos (com a escala deles); as linhas retas; as tabelas (as células
//! com o texto e o fundo); as cores do tema (`schemeClr`, com o `lumMod`, o `lumOff`, o `tint`, o
//! `shade` e o `alpha`); o giro.
//!
//! **O que fica de fora** (contado em [`Slide::omitidos`]): as animações e as transições (não
//! há o que tocar numa página que rola), os gráficos, o SmartArt, o OLE e as mídias (o
//! `graphicFrame` que não é tabela), as formas com geometria própria ou desenhada (as setas, as
//! estrelas: fica só o texto delas), as imagens EMF, WMF e SVG, o recorte das imagens, os
//! degradês (o primeiro tom), as sombras, os efeitos, as fontes do documento (vale a do app) e o
//! alinhamento por parágrafo (vale o do primeiro de cada caixa).
//!
//! **Os limites** (o arquivo vem de outra pessoa): cada parte com até [`MAX_PARTE`] bytes
//! descompactados, o arquivo inteiro até [`MAX_TOTAL`] e até [`MAX_SLIDES`] slides; o que passa
//! é o [`ErroDoPptx::Grande`].

use std::collections::HashMap;
use std::fmt;
use std::io::{Cursor, Read};
use std::rc::Rc;
use std::sync::Arc;

use roxmltree::{Document, Node};

/// O maior pedaço lido de dentro do ZIP, descompactado (um XML, uma imagem).
pub const MAX_PARTE: u64 = 32 * 1024 * 1024;
/// O máximo lido do ZIP, somadas as partes (o ZIP-bomba para aqui).
pub const MAX_TOTAL: u64 = 256 * 1024 * 1024;
/// O máximo de slides lidos.
pub const MAX_SLIDES: usize = 500;

/// Um EMU por ponto (o `pt` do slide): 12 700.
const EMU_POR_PONTO: f32 = 12_700.0;
/// O slide de 4:3 do PowerPoint, quando o `p:sldSz` falta: 10 × 7,5 polegadas.
const TAMANHO_PADRAO: (f32, f32) = (720.0, 540.0);
/// O tamanho da letra sem nada que diga outro (o `sz` padrão do OOXML: 18 pt).
const LETRA_PADRAO: f32 = 18.0;
/// A espessura da linha sem `w` (o `ln` padrão: 9 525 EMU, ¾ de ponto).
const LINHA_PADRAO: f32 = 0.75;

const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// Por que o `.pptx` não abre. O texto não traz nada do documento (vai ao registro).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoPptx {
    /// Não é um ZIP (ou está cortado).
    NaoEZip,
    /// Falta uma parte que precisa existir, ou o XML dela não lê: o nome da parte.
    Estragado(&'static str),
    /// Sem nenhum slide.
    SemSlides,
    /// Passou de um dos limites.
    Grande,
}

impl fmt::Display for ErroDoPptx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NaoEZip => write!(f, "o arquivo não é um ZIP"),
            Self::Estragado(parte) => write!(f, "a parte {parte} falta ou não lê"),
            Self::SemSlides => write!(f, "a apresentação não tem slides"),
            Self::Grande => write!(f, "a apresentação passa do limite de tamanho"),
        }
    }
}

impl std::error::Error for ErroDoPptx {}

/// Uma cor do documento (o conteúdo, como os pixels de uma imagem; não é cor do app).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Cor {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// O `RRGGBB` do OOXML.
    fn do_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim();
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let parte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        Some(Self::rgb(parte(0)?, parte(2)?, parte(4)?))
    }

    /// `#rrggbb` (a marca `<color=…>` do `Label`).
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// O preto e o branco do OOXML: o texto e o fundo quando o tema falta (o `dk1` e o `lt1` do
/// tema padrão do Office).
const PRETO: Cor = Cor::rgb(0, 0, 0);
const BRANCO: Cor = Cor::rgb(255, 255, 255);

/// Um retângulo no slide, em pontos, a partir do canto de cima à esquerda.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Caixa {
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
}

/// A figura da forma (as que o Aylis desenha; o resto fica só com o texto).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Figura {
    Retangulo,
    /// O raio dos cantos, em pontos.
    Arredondado(f32),
    Elipse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alinhamento {
    #[default]
    Esquerda,
    Centro,
    Direita,
    Justificado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ancora {
    #[default]
    Topo,
    Meio,
    Base,
}

/// Um pedaço de texto com o mesmo jeito.
#[derive(Debug, Clone, PartialEq)]
pub struct Trecho {
    pub texto: String,
    /// Em pontos, já com o `fontScale` do ajuste automático.
    pub tamanho: f32,
    pub negrito: bool,
    pub italico: bool,
    pub sublinhado: bool,
    pub cor: Cor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Paragrafo {
    pub alinhamento: Alinhamento,
    /// O nível do recuo (0 a 8).
    pub nivel: u8,
    /// O marcador (`•`, `1.`), se houver.
    pub marcador: Option<String>,
    pub trechos: Vec<Trecho>,
    /// O tamanho da letra do parágrafo (o do primeiro trecho, ou o do `endParaRPr` no vazio).
    pub tamanho: f32,
    /// A cor do marcador (a do primeiro trecho).
    pub cor: Cor,
}

impl Paragrafo {
    /// O texto, sem o marcador.
    pub fn texto(&self) -> String {
        self.trechos.iter().map(|t| t.texto.as_str()).collect()
    }
}

/// O texto de uma forma.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Texto {
    pub paragrafos: Vec<Paragrafo>,
    pub ancora: Ancora,
    /// O espaço por dentro da forma, em pontos: esquerda, cima, direita, baixo.
    pub margens: [f32; 4],
    /// Quebra as linhas na largura da forma (o `wrap="none"` desliga).
    pub quebra: bool,
}

impl Texto {
    /// Os parágrafos, um por linha.
    pub fn simples(&self) -> String {
        self.paragrafos
            .iter()
            .map(Paragrafo::texto)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn vazio(&self) -> bool {
        self.paragrafos.iter().all(|p| p.texto().trim().is_empty())
    }
}

/// O que a forma mostra.
#[derive(Debug, Clone, PartialEq)]
pub enum Conteudo {
    /// Uma forma (ou só o texto, sem figura).
    Forma {
        figura: Option<Figura>,
        preenchimento: Option<Cor>,
        /// A cor e a espessura da borda, em pontos.
        borda: Option<(Cor, f32)>,
        texto: Option<Texto>,
    },
    /// Uma imagem (PNG, JPEG, GIF, BMP), esticada na caixa.
    Imagem(Arc<Vec<u8>>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Forma {
    pub caixa: Caixa,
    /// O giro em graus, no sentido do relógio.
    pub giro: f32,
    pub conteudo: Conteudo,
}

/// O que ficou de fora de um slide, por tipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Omitido {
    Grafico,
    SmartArt,
    /// Objeto OLE, mídia, o `graphicFrame` de outro tipo.
    Objeto,
    /// A forma com geometria que o Aylis não desenha (fica o texto).
    Geometria,
    /// EMF, WMF, SVG, a imagem que não está no pacote.
    Imagem,
    /// As animações e as transições do slide.
    Animacao,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Slide {
    /// O fundo; `None`: o branco do documento.
    pub fundo: Option<Cor>,
    /// Na ordem de desenho (a de baixo primeiro).
    pub formas: Vec<Forma>,
    pub omitidos: Vec<Omitido>,
}

impl Slide {
    /// Os textos do slide, uma forma por linha (os parágrafos também).
    pub fn texto(&self) -> String {
        self.formas
            .iter()
            .filter_map(|f| match &f.conteudo {
                Conteudo::Forma { texto: Some(t), .. } => Some(t.simples()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// O fundo, com o branco do documento quando ninguém diz outro.
    pub fn cor_do_fundo(&self) -> Cor {
        self.fundo.unwrap_or(BRANCO)
    }

    /// Quantas imagens.
    pub fn imagens(&self) -> usize {
        self.formas
            .iter()
            .filter(|f| matches!(f.conteudo, Conteudo::Imagem(_)))
            .count()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Apresentacao {
    /// O tamanho do slide, em pontos.
    pub largura: f32,
    pub altura: f32,
    pub slides: Vec<Slide>,
}

/// Lê o `.pptx` inteiro (na thread do disco: a tela recebe a [`Apresentacao`] pronta).
pub fn ler(bytes: &[u8]) -> Result<Apresentacao, ErroDoPptx> {
    let zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| ErroDoPptx::NaoEZip)?;
    Leitor {
        zip,
        lido: 0,
        textos: HashMap::new(),
        imagens: HashMap::new(),
    }
    .apresentacao()
}

// ---------------------------------------------------------------------------------------------
// O pacote (o ZIP) e as relações.

struct Leitor<'b> {
    zip: zip::ZipArchive<Cursor<&'b [u8]>>,
    /// Quanto já saiu do ZIP, descompactado.
    lido: u64,
    /// As partes de texto já lidas (o mestre e o layout servem a vários slides).
    textos: HashMap<String, Option<Rc<str>>>,
    imagens: HashMap<String, Option<Arc<Vec<u8>>>>,
}

/// As relações de uma parte: o `Id` e (o tipo, o caminho no pacote).
#[derive(Default)]
struct Relacoes(HashMap<String, (String, String)>);

impl Relacoes {
    fn alvo(&self, id: &str) -> Option<&str> {
        self.0.get(id).map(|(_, alvo)| alvo.as_str())
    }

    /// O primeiro alvo cujo tipo termina em `/tipo` (`slideLayout`, `slideMaster`, `theme`).
    fn do_tipo(&self, tipo: &str) -> Option<String> {
        let mut todos: Vec<_> = self
            .0
            .iter()
            .filter(|(_, (t, _))| t.rsplit('/').next() == Some(tipo))
            .collect();
        todos.sort_by(|a, b| a.0.cmp(b.0));
        todos.first().map(|(_, (_, alvo))| alvo.clone())
    }
}

/// O caminho de `alvo` visto de `parte` (`ppt/slides/slide1.xml` + `../media/a.png`).
fn resolver(parte: &str, alvo: &str) -> String {
    if let Some(absoluto) = alvo.strip_prefix('/') {
        return absoluto.to_owned();
    }
    let mut pedacos: Vec<&str> = parte.split('/').collect();
    pedacos.pop();
    for pedaco in alvo.split('/') {
        match pedaco {
            "" | "." => {}
            ".." => {
                pedacos.pop();
            }
            p => pedacos.push(p),
        }
    }
    pedacos.join("/")
}

impl Leitor<'_> {
    /// Os bytes da parte `nome`; `None` se não está no pacote.
    fn bytes(&mut self, nome: &str) -> Result<Option<Vec<u8>>, ErroDoPptx> {
        let arquivo = match self.zip.by_name(nome) {
            Ok(arquivo) => arquivo,
            Err(zip::result::ZipError::FileNotFound) => return Ok(None),
            Err(_) => return Err(ErroDoPptx::NaoEZip),
        };
        let tamanho = arquivo.size();
        if tamanho > MAX_PARTE || self.lido + tamanho > MAX_TOTAL {
            return Err(ErroDoPptx::Grande);
        }
        let mut saida = Vec::with_capacity(usize::try_from(tamanho).unwrap_or(0));
        // O tamanho do índice pode mentir: o `take` segura o resto.
        arquivo
            .take(MAX_PARTE + 1)
            .read_to_end(&mut saida)
            .map_err(|_| ErroDoPptx::NaoEZip)?;
        let lidos = u64::try_from(saida.len()).unwrap_or(u64::MAX);
        if lidos > MAX_PARTE || self.lido + lidos > MAX_TOTAL {
            return Err(ErroDoPptx::Grande);
        }
        self.lido += lidos;
        Ok(Some(saida))
    }

    /// O texto (UTF-8) da parte `nome`, guardado para a próxima vez.
    fn texto(&mut self, nome: &str) -> Result<Option<Rc<str>>, ErroDoPptx> {
        if let Some(lido) = self.textos.get(nome) {
            return Ok(lido.clone());
        }
        let texto = self.bytes(nome)?.map(|b| {
            let s = String::from_utf8_lossy(&b);
            Rc::<str>::from(s.trim_start_matches('\u{feff}'))
        });
        self.textos.insert(nome.to_owned(), texto.clone());
        Ok(texto)
    }

    /// As relações de `parte` (o `_rels/<nome>.rels` ao lado dela). Sem o arquivo, nenhuma.
    fn relacoes(&mut self, parte: &str) -> Result<Relacoes, ErroDoPptx> {
        let (pasta, nome) = parte.rsplit_once('/').unwrap_or(("", parte));
        let caminho = if pasta.is_empty() {
            format!("_rels/{nome}.rels")
        } else {
            format!("{pasta}/_rels/{nome}.rels")
        };
        let Some(xml) = self.texto(&caminho)? else {
            return Ok(Relacoes::default());
        };
        let Ok(doc) = Document::parse(&xml) else {
            return Ok(Relacoes::default());
        };
        let mut relacoes = Relacoes::default();
        for r in doc
            .root_element()
            .children()
            .filter(|n| n.has_tag_name_local("Relationship"))
        {
            let (Some(id), Some(tipo), Some(alvo)) = (r.attribute("Id"), r.attribute("Type"), r.attribute("Target"))
            else {
                continue;
            };
            if r.attribute("TargetMode") == Some("External") {
                continue;
            }
            relacoes
                .0
                .insert(id.to_owned(), (tipo.to_owned(), resolver(parte, alvo)));
        }
        Ok(relacoes)
    }

    /// A imagem em `caminho`, se for de um formato que o Aylis decodifica.
    fn imagem(&mut self, caminho: &str) -> Result<Option<Arc<Vec<u8>>>, ErroDoPptx> {
        if let Some(lida) = self.imagens.get(caminho) {
            return Ok(lida.clone());
        }
        let extensao = caminho
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        let imagem = if matches!(extensao.as_str(), "png" | "jpg" | "jpeg" | "jpe" | "gif" | "bmp") {
            self.bytes(caminho)?.filter(|b| !b.is_empty()).map(Arc::new)
        } else {
            None
        };
        self.imagens.insert(caminho.to_owned(), imagem.clone());
        Ok(imagem)
    }

    // -----------------------------------------------------------------------------------------
    // A apresentação e os slides.

    fn apresentacao(mut self) -> Result<Apresentacao, ErroDoPptx> {
        let principal = self
            .relacoes("")?
            .do_tipo("officeDocument")
            .unwrap_or_else(|| "ppt/presentation.xml".to_owned());
        let xml = self
            .texto(&principal)?
            .ok_or(ErroDoPptx::Estragado("presentation.xml"))?;
        let doc = Document::parse(&xml).map_err(|_| ErroDoPptx::Estragado("presentation.xml"))?;
        let raiz = doc.root_element();
        let (largura, altura) = filho(raiz, "sldSz")
            .and_then(|t| Some((emu(t.attribute("cx")?)?, emu(t.attribute("cy")?)?)))
            .filter(|(l, a)| *l > 0.0 && *a > 0.0)
            .unwrap_or(TAMANHO_PADRAO);
        let relacoes = self.relacoes(&principal)?;
        let ids: Vec<String> = filho(raiz, "sldIdLst")
            .map(|lista| {
                lista
                    .children()
                    .filter(|n| n.has_tag_name_local("sldId"))
                    .filter_map(|n| n.attribute((REL, "id")))
                    .filter_map(|id| relacoes.alvo(id).map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        if ids.is_empty() {
            return Err(ErroDoPptx::SemSlides);
        }
        if ids.len() > MAX_SLIDES {
            return Err(ErroDoPptx::Grande);
        }
        let mut slides = Vec::with_capacity(ids.len());
        for caminho in ids {
            slides.push(self.slide(&caminho, largura, altura)?);
        }
        Ok(Apresentacao {
            largura,
            altura,
            slides,
        })
    }

    fn slide(&mut self, caminho: &str, largura: f32, altura: f32) -> Result<Slide, ErroDoPptx> {
        let xml_slide = self.texto(caminho)?.ok_or(ErroDoPptx::Estragado("slide"))?;
        let rel_slide = self.relacoes(caminho)?;
        let caminho_layout = rel_slide.do_tipo("slideLayout");
        let (xml_layout, rel_layout) = self.parte_opcional(caminho_layout.as_deref())?;
        let caminho_mestre = rel_layout.do_tipo("slideMaster");
        let (xml_mestre, rel_mestre) = self.parte_opcional(caminho_mestre.as_deref())?;
        let caminho_tema = rel_mestre.do_tipo("theme");
        let (xml_tema, _) = self.parte_opcional(caminho_tema.as_deref())?;

        let doc_slide = Document::parse(&xml_slide).map_err(|_| ErroDoPptx::Estragado("slide"))?;
        // O layout, o mestre e o tema que não leem: o slide sai sem o que vinha deles.
        let doc_layout = xml_layout.as_deref().and_then(|x| Document::parse(x).ok());
        let doc_mestre = xml_mestre.as_deref().and_then(|x| Document::parse(x).ok());
        let doc_tema = xml_tema.as_deref().and_then(|x| Document::parse(x).ok());
        let cores = Esquema::novo(doc_tema.as_ref(), doc_mestre.as_ref(), doc_layout.as_ref(), &doc_slide);

        let slide = Parte {
            raiz: doc_slide.root_element(),
            rel: rel_slide,
        };
        let layout = doc_layout.as_ref().map(|d| Parte {
            raiz: d.root_element(),
            rel: rel_layout,
        });
        let mestre = doc_mestre.as_ref().map(|d| Parte {
            raiz: d.root_element(),
            rel: rel_mestre,
        });
        let ctx = Contexto {
            layout: layout.as_ref(),
            mestre: mestre.as_ref(),
            cores: &cores,
        };
        let mut saida = Slide::default();
        let pagina = Caixa {
            x: 0.0,
            y: 0.0,
            largura,
            altura,
        };

        // O fundo: o do slide, o do layout ou o do mestre.
        for parte in [Some(&slide), layout.as_ref(), mestre.as_ref()].into_iter().flatten() {
            if let Some(bg) = caminho_de(parte.raiz, &["cSld", "bg"]) {
                self.fundo(bg, parte, &ctx, pagina, &mut saida)?;
                break;
            }
        }

        // O que o mestre e o layout desenham por baixo (sem os marcadores de lugar).
        let mostra = |p: Option<&Parte>| p.is_none_or(|p| p.raiz.attribute("showMasterSp") != Some("0"));
        let mostra_layout = mostra(Some(&slide));
        let mostra_mestre = mostra_layout && mostra(layout.as_ref());
        let fundo_de = [(mestre.as_ref(), mostra_mestre), (layout.as_ref(), mostra_layout)];
        for (parte, mostrar) in fundo_de {
            if let (Some(parte), true) = (parte, mostrar)
                && let Some(arvore) = caminho_de(parte.raiz, &["cSld", "spTree"])
            {
                self.arvore(arvore, parte, &ctx, Transformacao::NENHUMA, false, &mut saida)?;
            }
        }
        if let Some(arvore) = caminho_de(slide.raiz, &["cSld", "spTree"]) {
            self.arvore(arvore, &slide, &ctx, Transformacao::NENHUMA, true, &mut saida)?;
        }
        if filho(slide.raiz, "timing").is_some() || filho(slide.raiz, "transition").is_some() {
            saida.omitidos.push(Omitido::Animacao);
        }
        saida.omitidos.sort();
        Ok(saida)
    }

    /// O texto e as relações da parte em `caminho`, se houver.
    fn parte_opcional(&mut self, caminho: Option<&str>) -> Result<(Option<Rc<str>>, Relacoes), ErroDoPptx> {
        match caminho {
            Some(c) => Ok((self.texto(c)?, self.relacoes(c)?)),
            None => Ok((None, Relacoes::default())),
        }
    }

    /// O `p:bg`: a cor (`bgPr` ou `bgRef`), o primeiro tom do degradê ou a imagem, na página toda.
    fn fundo(
        &mut self,
        bg: Node,
        parte: &Parte,
        ctx: &Contexto,
        pagina: Caixa,
        saida: &mut Slide,
    ) -> Result<(), ErroDoPptx> {
        if let Some(pr) = filho(bg, "bgPr") {
            if let Some(blip) = caminho_de(pr, &["blipFill", "blip"]) {
                match self.blip(blip, parte)? {
                    Some(bytes) => saida.formas.push(Forma {
                        caixa: pagina,
                        giro: 0.0,
                        conteudo: Conteudo::Imagem(bytes),
                    }),
                    None => saida.omitidos.push(Omitido::Imagem),
                }
                return Ok(());
            }
            saida.fundo = preenchimento(pr, ctx.cores).flatten();
        } else if let Some(r) = filho(bg, "bgRef") {
            saida.fundo = cor_dentro(r, ctx.cores);
        }
        Ok(())
    }

    /// Os bytes da imagem do `a:blip` (`r:embed`), relativos a `parte`.
    fn blip(&mut self, blip: Node, parte: &Parte) -> Result<Option<Arc<Vec<u8>>>, ErroDoPptx> {
        let Some(alvo) = blip
            .attribute((REL, "embed"))
            .and_then(|id| parte.rel.alvo(id))
            .map(str::to_owned)
        else {
            return Ok(None);
        };
        self.imagem(&alvo)
    }

    /// As formas de uma `spTree` (ou de um grupo). `do_slide`: as do próprio slide (com os
    /// marcadores de lugar); as do layout e do mestre, sem eles.
    fn arvore(
        &mut self,
        arvore: Node,
        parte: &Parte,
        ctx: &Contexto,
        t: Transformacao,
        do_slide: bool,
        saida: &mut Slide,
    ) -> Result<(), ErroDoPptx> {
        for no in arvore.children().filter(Node::is_element) {
            match no.tag_name().name() {
                "sp" | "cxnSp" | "pic" if !do_slide && marcador_de_lugar(no).is_some() => {}
                "sp" | "cxnSp" => self.forma(no, ctx, t, do_slide, saida),
                "pic" => self.figura(no, parte, ctx, t, saida)?,
                "grpSp" => {
                    let interna = filho(no, "grpSpPr")
                        .and_then(|p| filho(p, "xfrm"))
                        .map_or(t, |x| t.com_grupo(x));
                    self.arvore(no, parte, ctx, interna, do_slide, saida)?;
                }
                "graphicFrame" => self.quadro(no, ctx, t, saida),
                "AlternateContent" => {
                    if let Some(reserva) = filho(no, "Fallback") {
                        self.arvore(reserva, parte, ctx, t, do_slide, saida)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Um `p:sp` (ou a linha `p:cxnSp`), com o que herda do layout e do mestre.
    fn forma(&mut self, no: Node, ctx: &Contexto, t: Transformacao, do_slide: bool, saida: &mut Slide) {
        let heranca = if do_slide { ctx.heranca(no) } else { Heranca::default() };
        let props = filho(no, "spPr");
        let mut cadeia_props: Vec<Node> = props.into_iter().collect();
        cadeia_props.extend(heranca.formas.iter().filter_map(|f| filho(*f, "spPr")));
        let Some(xfrm) = cadeia_props.iter().find_map(|p| filho(*p, "xfrm")) else {
            return;
        };
        let Some((caixa, giro)) = posicao(xfrm) else {
            return;
        };
        let caixa = t.aplicar(caixa);
        let estilo = filho(no, "style");

        // A figura.
        let prst = cadeia_props
            .iter()
            .find_map(|p| filho(*p, "prstGeom").and_then(|g| g.attribute("prst")));
        let geometria_propria = cadeia_props.iter().any(|p| filho(*p, "custGeom").is_some());
        let linha = no.tag_name().name() == "cxnSp" || prst == Some("line") || prst == Some("straightConnector1");
        let figura = match prst {
            Some("rect") | Some("flowChartProcess") | Some("snip1Rect") => Some(Figura::Retangulo),
            Some("roundRect") | Some("flowChartAlternateProcess") => {
                let adj = filho(props.unwrap_or(no), "prstGeom")
                    .and_then(|g| filho(g, "avLst"))
                    .and_then(|l| l.children().find(|g| g.has_tag_name_local("gd")))
                    .and_then(|g| g.attribute("fmla"))
                    .and_then(|f| f.strip_prefix("val "))
                    .and_then(|v| v.trim().parse::<f32>().ok())
                    .unwrap_or(16_667.0);
                Some(Figura::Arredondado(
                    caixa.largura.min(caixa.altura) * (adj / 100_000.0).clamp(0.0, 0.5),
                ))
            }
            Some("ellipse") | Some("flowChartConnector") => Some(Figura::Elipse),
            None if !geometria_propria => Some(Figura::Retangulo),
            _ => None,
        };

        // O preenchimento e a borda: o da forma, o herdado, o do estilo (`fillRef`/`lnRef`).
        let fill = cadeia_props
            .iter()
            .find_map(|p| preenchimento(*p, ctx.cores))
            .or_else(|| referencia(estilo, "fillRef", ctx.cores).map(Some))
            .flatten();
        let ln = cadeia_props.iter().find_map(|p| filho(*p, "ln"));
        let cor_ln = ln
            .and_then(|l| preenchimento(l, ctx.cores))
            .or_else(|| referencia(estilo, "lnRef", ctx.cores).map(Some))
            .flatten();
        let largura_ln = ln.and_then(|l| l.attribute("w")).and_then(emu).unwrap_or(LINHA_PADRAO);
        let borda = cor_ln.map(|c| (c, largura_ln.max(0.25)));

        if linha {
            // A linha reta: um retângulo fino na direção dela (só a deitada e a em pé).
            let Some((cor, espessura)) = borda else {
                return;
            };
            let caixa = if caixa.altura < 0.5 {
                Caixa {
                    y: caixa.y - espessura / 2.0,
                    altura: espessura,
                    ..caixa
                }
            } else if caixa.largura < 0.5 {
                Caixa {
                    x: caixa.x - espessura / 2.0,
                    largura: espessura,
                    ..caixa
                }
            } else {
                saida.omitidos.push(Omitido::Geometria);
                return;
            };
            saida.formas.push(Forma {
                caixa,
                giro,
                conteudo: Conteudo::Forma {
                    figura: Some(Figura::Retangulo),
                    preenchimento: Some(cor),
                    borda: None,
                    texto: None,
                },
            });
            return;
        }

        let texto = filho(no, "txBody")
            .and_then(|tx| ctx.texto(tx, &heranca, estilo))
            .filter(|t| !t.vazio());
        let (preenchimento, borda) = if figura.is_some() { (fill, borda) } else { (None, None) };
        if figura.is_none() && (fill.is_some() || borda.is_some()) {
            saida.omitidos.push(Omitido::Geometria);
        }
        if texto.is_none() && preenchimento.is_none() && borda.is_none() {
            return;
        }
        saida.formas.push(Forma {
            caixa,
            giro,
            conteudo: Conteudo::Forma {
                figura,
                preenchimento,
                borda,
                texto,
            },
        });
    }

    /// Um `p:pic`.
    fn figura(
        &mut self,
        no: Node,
        parte: &Parte,
        ctx: &Contexto,
        t: Transformacao,
        saida: &mut Slide,
    ) -> Result<(), ErroDoPptx> {
        let heranca = ctx.heranca(no);
        let xfrm = filho(no, "spPr").and_then(|p| filho(p, "xfrm")).or_else(|| {
            heranca
                .formas
                .iter()
                .find_map(|f| filho(*f, "spPr").and_then(|p| filho(p, "xfrm")))
        });
        let Some((caixa, giro)) = xfrm.and_then(posicao) else {
            return Ok(());
        };
        let blip = caminho_de(no, &["blipFill", "blip"]);
        match blip {
            Some(blip) => match self.blip(blip, parte)? {
                Some(bytes) => saida.formas.push(Forma {
                    caixa: t.aplicar(caixa),
                    giro,
                    conteudo: Conteudo::Imagem(bytes),
                }),
                None => saida.omitidos.push(Omitido::Imagem),
            },
            None => saida.omitidos.push(Omitido::Imagem),
        }
        Ok(())
    }

    /// Um `p:graphicFrame`: a tabela vira as células; o gráfico, o SmartArt e o resto ficam de fora.
    fn quadro(&mut self, no: Node, ctx: &Contexto, t: Transformacao, saida: &mut Slide) {
        let dados = caminho_de(no, &["graphic", "graphicData"]);
        let uri = dados.and_then(|d| d.attribute("uri")).unwrap_or_default();
        let tabela = dados.and_then(|d| filho(d, "tbl"));
        let Some(tabela) = tabela else {
            saida.omitidos.push(if uri.ends_with("/chart") {
                Omitido::Grafico
            } else if uri.ends_with("/diagram") {
                Omitido::SmartArt
            } else {
                Omitido::Objeto
            });
            return;
        };
        let Some((caixa, _)) = filho(no, "xfrm").and_then(posicao) else {
            return;
        };
        let colunas: Vec<f32> = caminho_de(tabela, &["tblGrid"])
            .map(|g| {
                g.children()
                    .filter(|c| c.has_tag_name_local("gridCol"))
                    .map(|c| c.attribute("w").and_then(emu).unwrap_or(0.0))
                    .collect()
            })
            .unwrap_or_default();
        let linha_da_grade = ctx.cores.texto().com_alfa(96);
        let mut y = caixa.y;
        for tr in tabela.children().filter(|n| n.has_tag_name_local("tr")) {
            let altura = tr.attribute("h").and_then(emu).unwrap_or(0.0);
            let mut x = caixa.x;
            for (i, tc) in tr.children().filter(|n| n.has_tag_name_local("tc")).enumerate() {
                let junta = |nome: &str| {
                    tc.attribute(nome)
                        .and_then(|v: &str| v.parse::<usize>().ok())
                        .unwrap_or(1)
                        .max(1)
                };
                let span = junta("gridSpan");
                let largura: f32 = colunas.iter().skip(i).take(span).sum();
                let coberta = tc.attribute("hMerge") == Some("1") || tc.attribute("vMerge") == Some("1");
                if !coberta {
                    let pr = filho(tc, "tcPr");
                    let fundo = pr.and_then(|p| preenchimento(p, ctx.cores)).flatten();
                    let texto = filho(tc, "txBody")
                        .and_then(|tx| ctx.texto(tx, &Heranca::default(), None))
                        .filter(|t| !t.vazio())
                        .map(|mut t| {
                            t.ancora = match pr.and_then(|p| p.attribute("anchor")) {
                                Some("ctr") => Ancora::Meio,
                                Some("b") => Ancora::Base,
                                _ => Ancora::Topo,
                            };
                            t
                        });
                    let celula = Caixa { x, y, largura, altura };
                    saida.formas.push(Forma {
                        caixa: t.aplicar(celula),
                        giro: 0.0,
                        conteudo: Conteudo::Forma {
                            figura: Some(Figura::Retangulo),
                            preenchimento: fundo,
                            borda: Some((linha_da_grade, LINHA_PADRAO)),
                            texto,
                        },
                    });
                }
                x += colunas.get(i).copied().unwrap_or(0.0);
            }
            y += altura;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// As partes do slide, a herança e o texto.

/// Uma parte lida (o slide, o layout, o mestre), com as relações dela.
struct Parte<'d, 'i> {
    raiz: Node<'d, 'i>,
    rel: Relacoes,
}

struct Contexto<'p, 'd, 'i> {
    layout: Option<&'p Parte<'d, 'i>>,
    mestre: Option<&'p Parte<'d, 'i>>,
    cores: &'p Esquema,
}

/// O que um marcador de lugar herda: as formas do layout e do mestre com o mesmo lugar (a de
/// mais perto primeiro) e o estilo de texto do mestre (o do título, o do corpo, o dos outros).
#[derive(Default)]
struct Heranca<'d, 'i> {
    formas: Vec<Node<'d, 'i>>,
    estilo: Option<Node<'d, 'i>>,
}

/// O `p:ph` da forma: (o tipo, o `idx`).
fn marcador_de_lugar<'d, 'i>(no: Node<'d, 'i>) -> Option<Node<'d, 'i>> {
    no.children()
        .find(|n| n.tag_name().name().starts_with("nv"))
        .and_then(|nv| filho(nv, "nvPr"))
        .and_then(|pr| filho(pr, "ph"))
}

/// O tipo do marcador, com os parecidos juntos (o título do slide de abertura é um título; o
/// marcador sem tipo é o corpo).
fn tipo_do_lugar<'a>(ph: Node<'a, '_>) -> &'a str {
    match ph.attribute("type").unwrap_or("body") {
        "ctrTitle" | "title" => "title",
        "subTitle" | "obj" | "body" => "body",
        outro => outro,
    }
}

impl<'d, 'i> Contexto<'_, 'd, 'i> {
    fn heranca(&self, no: Node) -> Heranca<'d, 'i> {
        let Some(ph) = marcador_de_lugar(no) else {
            return Heranca {
                formas: Vec::new(),
                estilo: self
                    .mestre
                    .and_then(|m| caminho_de(m.raiz, &["txStyles", "otherStyle"])),
            };
        };
        let tipo = tipo_do_lugar(ph);
        let idx = ph.attribute("idx");
        let mut formas = Vec::new();
        // No layout, pelo `idx` (e, sem ele, pelo tipo); no mestre, pelo tipo.
        if let Some(arvore) = self.layout.and_then(|l| caminho_de(l.raiz, &["cSld", "spTree"])) {
            let lugares: Vec<_> = arvore
                .descendants()
                .filter(|n| n.has_tag_name_local("sp") || n.has_tag_name_local("pic"))
                .filter_map(|n| Some((n, marcador_de_lugar(n)?)))
                .collect();
            let achado = idx
                .and_then(|idx| lugares.iter().find(|(_, p)| p.attribute("idx") == Some(idx)))
                .or_else(|| lugares.iter().find(|(_, p)| tipo_do_lugar(*p) == tipo));
            formas.extend(achado.map(|(n, _)| *n));
        }
        if let Some(arvore) = self.mestre.and_then(|m| caminho_de(m.raiz, &["cSld", "spTree"])) {
            let achado = arvore
                .descendants()
                .filter(|n| n.has_tag_name_local("sp"))
                .find(|n| marcador_de_lugar(*n).is_some_and(|p| tipo_do_lugar(p) == tipo));
            formas.extend(achado);
        }
        let estilo = match tipo {
            "title" => "titleStyle",
            "body" => "bodyStyle",
            _ => "otherStyle",
        };
        Heranca {
            formas,
            estilo: self.mestre.and_then(|m| caminho_de(m.raiz, &["txStyles", estilo])),
        }
    }

    /// O `txBody`: os parágrafos, com o que vem do layout, do mestre e do estilo da forma.
    fn texto(&self, tx: Node, heranca: &Heranca, estilo_da_forma: Option<Node>) -> Option<Texto> {
        let mut corpos: Vec<Node> = filho(tx, "bodyPr").into_iter().collect();
        let mut listas: Vec<Node> = filho(tx, "lstStyle").into_iter().collect();
        for f in &heranca.formas {
            if let Some(htx) = filho(*f, "txBody") {
                corpos.extend(filho(htx, "bodyPr"));
                listas.extend(filho(htx, "lstStyle"));
            }
        }
        listas.extend(heranca.estilo);
        let atributo = |nome: &str| corpos.iter().find_map(|b| b.attribute(nome));
        let ancora = match atributo("anchor") {
            Some("ctr") => Ancora::Meio,
            Some("b") => Ancora::Base,
            _ => Ancora::Topo,
        };
        let margem = |nome: &str, padrao: f32| atributo(nome).and_then(emu).unwrap_or(padrao);
        let margens = [
            margem("lIns", 7.2),
            margem("tIns", 3.6),
            margem("rIns", 7.2),
            margem("bIns", 3.6),
        ];
        let quebra = atributo("wrap") != Some("none");
        let escala = filho(tx, "bodyPr")
            .and_then(|b| filho(b, "normAutofit"))
            .and_then(|a| a.attribute("fontScale"))
            .and_then(|v| v.parse::<f32>().ok())
            .map_or(1.0, |v| (v / 100_000.0).clamp(0.1, 1.0));
        // A cor do texto do estilo da forma (o `fontRef` da caixa com estilo).
        let cor_do_estilo = estilo_da_forma
            .and_then(|e| filho(e, "fontRef"))
            .and_then(|r| cor_dentro(r, self.cores));

        let mut paragrafos = Vec::new();
        let mut numeros = [0u32; 9];
        for p in tx.children().filter(|n| n.has_tag_name_local("p")) {
            let ppr = filho(p, "pPr");
            let nivel = ppr
                .and_then(|n| n.attribute("lvl"))
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(0)
                .min(8);
            let nome_do_nivel = format!("lvl{}pPr", nivel + 1);
            let mut niveis: Vec<Node> = ppr.into_iter().collect();
            niveis.extend(listas.iter().filter_map(|l| filho(*l, &nome_do_nivel)));
            let alinhamento = match niveis.iter().find_map(|n| n.attribute("algn")) {
                Some("ctr") => Alinhamento::Centro,
                Some("r") => Alinhamento::Direita,
                Some("just") | Some("dist") => Alinhamento::Justificado,
                _ => Alinhamento::Esquerda,
            };
            let padroes: Vec<Node> = niveis.iter().filter_map(|n| filho(*n, "defRPr")).collect();
            let jeito = |rpr: Option<Node>| -> (f32, bool, bool, bool, Cor) {
                let cadeia: Vec<Node> = rpr.into_iter().chain(padroes.iter().copied()).collect();
                let tamanho = cadeia
                    .iter()
                    .find_map(|r| r.attribute("sz")?.parse::<f32>().ok())
                    .map_or(LETRA_PADRAO, |sz| sz / 100.0)
                    * escala;
                let liga = |nome: &str| {
                    cadeia
                        .iter()
                        .find_map(|r| r.attribute(nome))
                        .is_some_and(|v| v == "1" || v == "true")
                };
                let sublinhado = cadeia
                    .iter()
                    .find_map(|r| r.attribute("u"))
                    .is_some_and(|v| v != "none");
                let cor = cadeia
                    .iter()
                    .find_map(|r| preenchimento(*r, self.cores))
                    .flatten()
                    .or(cor_do_estilo)
                    .unwrap_or_else(|| self.cores.texto());
                (tamanho, liga("b"), liga("i"), sublinhado, cor)
            };
            let mut trechos = Vec::new();
            for r in p.children().filter(Node::is_element) {
                let texto = match r.tag_name().name() {
                    "r" | "fld" => filho(r, "t")
                        .map(|t| t.text().unwrap_or_default().to_owned())
                        .unwrap_or_default(),
                    "br" => "\n".to_owned(),
                    _ => continue,
                };
                let (tamanho, negrito, italico, sublinhado, cor) = jeito(filho(r, "rPr"));
                trechos.push(Trecho {
                    texto,
                    tamanho,
                    negrito,
                    italico,
                    sublinhado,
                    cor,
                });
            }
            let (tamanho, cor) = match trechos.first() {
                Some(t) => (t.tamanho, t.cor),
                None => {
                    let (tamanho, _, _, _, cor) = jeito(filho(p, "endParaRPr"));
                    (tamanho, cor)
                }
            };
            let tem_texto = trechos.iter().any(|t| !t.texto.trim().is_empty());
            let mut marcador = None;
            for n in &niveis {
                if filho(*n, "buNone").is_some() {
                    break;
                }
                if let Some(c) = filho(*n, "buChar").and_then(|b| b.attribute("char")) {
                    marcador = Some(c.to_owned());
                    break;
                }
                if let Some(auto) = filho(*n, "buAutoNum") {
                    let inicio = auto
                        .attribute("startAt")
                        .and_then(|v| v.parse::<u32>().ok())
                        .unwrap_or(1);
                    let numero = &mut numeros[usize::from(nivel)];
                    let atual = inicio + *numero;
                    if tem_texto {
                        *numero += 1;
                    }
                    let tipo = auto.attribute("type").unwrap_or("arabicPeriod");
                    marcador = Some(if tipo.ends_with("ParenR") {
                        format!("{atual})")
                    } else {
                        format!("{atual}.")
                    });
                    break;
                }
            }
            // O marcador não aparece no parágrafo vazio (no PowerPoint também não).
            let marcador = marcador.filter(|_| tem_texto).map(|m| ajustar_marcador(&m));
            paragrafos.push(Paragrafo {
                alinhamento,
                nivel,
                marcador,
                trechos,
                tamanho,
                cor,
            });
        }
        Some(Texto {
            paragrafos,
            ancora,
            margens,
            quebra,
        })
    }
}

/// Os marcadores das fontes de símbolos (Wingdings, Symbol) no caractere comum mais parecido.
fn ajustar_marcador(m: &str) -> String {
    match m {
        "§" | "\u{f0a7}" | "\u{f0a8}" => "▪".to_owned(),
        "Ø" | "\u{f0d8}" => "➢".to_owned(),
        "ü" | "\u{f0fc}" => "✓".to_owned(),
        "o" => "◦".to_owned(),
        m if m.chars().all(|c| ('\u{f000}'..='\u{f0ff}').contains(&c)) => "•".to_owned(),
        m => m.to_owned(),
    }
}

// ---------------------------------------------------------------------------------------------
// As cores.

/// As cores do tema, com o mapa do mestre (`clrMap`: o `tx1` é o `dk1`...).
struct Esquema {
    cores: HashMap<String, Cor>,
    mapa: HashMap<String, String>,
}

impl Esquema {
    fn novo(tema: Option<&Document>, mestre: Option<&Document>, layout: Option<&Document>, slide: &Document) -> Self {
        let mut cores = HashMap::new();
        if let Some(esquema) = tema.and_then(|t| caminho_de(t.root_element(), &["themeElements", "clrScheme"])) {
            for c in esquema.children().filter(Node::is_element) {
                let cor = c
                    .children()
                    .filter(Node::is_element)
                    .find_map(|v| match v.tag_name().name() {
                        "srgbClr" => v.attribute("val").and_then(Cor::do_hex),
                        "sysClr" => v.attribute("lastClr").and_then(Cor::do_hex),
                        _ => None,
                    });
                if let Some(cor) = cor {
                    cores.insert(c.tag_name().name().to_owned(), cor);
                }
            }
        }
        let mut mapa: HashMap<String, String> = [("bg1", "lt1"), ("tx1", "dk1"), ("bg2", "lt2"), ("tx2", "dk2")]
            .into_iter()
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect();
        if let Some(m) = mestre.and_then(|m| filho(m.root_element(), "clrMap")) {
            for a in m.attributes() {
                mapa.insert(a.name().to_owned(), a.value().to_owned());
            }
        }
        // O layout e o slide podem trocar o mapa (`clrMapOvr`).
        for doc in [layout, Some(slide)].into_iter().flatten() {
            if let Some(m) = caminho_de(doc.root_element(), &["clrMapOvr", "overrideClrMapping"]) {
                for a in m.attributes() {
                    mapa.insert(a.name().to_owned(), a.value().to_owned());
                }
            }
        }
        Self { cores, mapa }
    }

    fn do_esquema(&self, nome: &str) -> Option<Cor> {
        let nome = self.mapa.get(nome).map_or(nome, String::as_str);
        self.cores.get(nome).copied().or(match nome {
            "dk1" => Some(PRETO),
            "lt1" => Some(BRANCO),
            _ => None,
        })
    }

    /// A cor do texto sem outra (o `tx1`).
    fn texto(&self) -> Cor {
        self.do_esquema("tx1").unwrap_or(PRETO)
    }
}

impl Cor {
    fn com_alfa(self, a: u8) -> Self {
        Self { a, ..self }
    }
}

/// O preenchimento de `pai` (o `spPr`, o `rPr`, o `ln`, o `tcPr`): `Some(None)` é o `noFill`;
/// `None`, nada dito.
fn preenchimento(pai: Node, cores: &Esquema) -> Option<Option<Cor>> {
    for n in pai.children().filter(Node::is_element) {
        match n.tag_name().name() {
            "noFill" => return Some(None),
            "solidFill" => return Some(cor_dentro(n, cores)),
            "gradFill" => {
                let primeira =
                    caminho_de(n, &["gsLst"]).and_then(|l| l.children().find(|g| g.has_tag_name_local("gs")));
                return Some(primeira.and_then(|g| cor_dentro(g, cores)));
            }
            "pattFill" => return Some(filho(n, "fgClr").and_then(|c| cor_dentro(c, cores))),
            _ => {}
        }
    }
    None
}

/// A cor do `fillRef`/`lnRef`/`fontRef` do `p:style` (o `idx="0"` é sem).
fn referencia(estilo: Option<Node>, nome: &str, cores: &Esquema) -> Option<Cor> {
    let r = filho(estilo?, nome)?;
    if r.attribute("idx") == Some("0") {
        return None;
    }
    cor_dentro(r, cores)
}

/// A primeira cor (`srgbClr`, `schemeClr`, `sysClr`, `prstClr`, `scrgbClr`) dentro de `pai`, com
/// os modificadores.
fn cor_dentro(pai: Node, cores: &Esquema) -> Option<Cor> {
    let no = pai
        .children()
        .filter(Node::is_element)
        .find(|n| n.tag_name().name().ends_with("Clr"))?;
    let base = match no.tag_name().name() {
        "srgbClr" => Cor::do_hex(no.attribute("val")?)?,
        "sysClr" => Cor::do_hex(no.attribute("lastClr")?)?,
        "schemeClr" => cores.do_esquema(no.attribute("val")?)?,
        "prstClr" => match no.attribute("val")? {
            "black" => PRETO,
            "white" => BRANCO,
            "red" => Cor::rgb(255, 0, 0),
            "green" => Cor::rgb(0, 128, 0),
            "blue" => Cor::rgb(0, 0, 255),
            "yellow" => Cor::rgb(255, 255, 0),
            "gray" | "grey" => Cor::rgb(128, 128, 128),
            _ => return None,
        },
        "scrgbClr" => {
            let canal = |nome: &str| {
                let v = no.attribute(nome)?.parse::<f32>().ok()? / 100_000.0;
                Some((v.clamp(0.0, 1.0) * 255.0).round() as u8)
            };
            Cor::rgb(canal("r")?, canal("g")?, canal("b")?)
        }
        _ => return None,
    };
    Some(modificar(base, no))
}

/// O `lumMod`, o `lumOff`, o `tint`, o `shade` e o `alpha` de dentro da cor.
fn modificar(cor: Cor, no: Node) -> Cor {
    let mut cor = cor;
    let (mut lum_mod, mut lum_off) = (None, None);
    for m in no.children().filter(Node::is_element) {
        let Some(v) = m
            .attribute("val")
            .and_then(|v| v.parse::<f32>().ok())
            .map(|v| v / 100_000.0)
        else {
            continue;
        };
        let canais = |c: Cor, f: &dyn Fn(f32) -> f32| Cor {
            r: f(f32::from(c.r)).round().clamp(0.0, 255.0) as u8,
            g: f(f32::from(c.g)).round().clamp(0.0, 255.0) as u8,
            b: f(f32::from(c.b)).round().clamp(0.0, 255.0) as u8,
            a: c.a,
        };
        match m.tag_name().name() {
            "lumMod" => lum_mod = Some(v),
            "lumOff" => lum_off = Some(v),
            "shade" => cor = canais(cor, &|c| c * v),
            "tint" => cor = canais(cor, &|c| c + (255.0 - c) * (1.0 - v)),
            "alpha" => cor.a = (v.clamp(0.0, 1.0) * 255.0).round() as u8,
            _ => {}
        }
    }
    if lum_mod.is_some() || lum_off.is_some() {
        let (h, s, l) = hsl(cor);
        let l = (l * lum_mod.unwrap_or(1.0) + lum_off.unwrap_or(0.0)).clamp(0.0, 1.0);
        cor = de_hsl(h, s, l, cor.a);
    }
    cor
}

fn hsl(c: Cor) -> (f32, f32, f32) {
    let (r, g, b) = (f32::from(c.r) / 255.0, f32::from(c.g) / 255.0, f32::from(c.b) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, s, l)
}

fn de_hsl(h: f32, s: f32, l: f32, a: u8) -> Cor {
    let canal = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    if s <= 0.0 {
        let v = canal(l);
        return Cor { r: v, g: v, b: v, a };
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let tom = |t: f32| {
        let t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    Cor {
        r: canal(tom(h + 1.0 / 3.0)),
        g: canal(tom(h)),
        b: canal(tom(h - 1.0 / 3.0)),
        a,
    }
}

// ---------------------------------------------------------------------------------------------
// A posição.

/// A escala e o deslocamento dos grupos (o `chOff`/`chExt` para o `off`/`ext`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Transformacao {
    ex: f32,
    ey: f32,
    dx: f32,
    dy: f32,
}

impl Transformacao {
    const NENHUMA: Self = Self {
        ex: 1.0,
        ey: 1.0,
        dx: 0.0,
        dy: 0.0,
    };

    fn aplicar(self, c: Caixa) -> Caixa {
        Caixa {
            x: self.dx + c.x * self.ex,
            y: self.dy + c.y * self.ey,
            largura: c.largura * self.ex,
            altura: c.altura * self.ey,
        }
    }

    /// Dentro do grupo com o `xfrm` (a caixa dele e a dos filhos).
    fn com_grupo(self, xfrm: Node) -> Self {
        let par = |nome: &str, a: &str, b: &str| -> Option<(f32, f32)> {
            let n = filho(xfrm, nome)?;
            Some((emu(n.attribute(a)?)?, emu(n.attribute(b)?)?))
        };
        let (Some((ox, oy)), Some((ew, eh))) = (par("off", "x", "y"), par("ext", "cx", "cy")) else {
            return self;
        };
        let (cx, cy) = par("chOff", "x", "y").unwrap_or((ox, oy));
        let (cw, ch) = par("chExt", "cx", "cy").unwrap_or((ew, eh));
        let ex = if cw > 0.0 { ew / cw } else { 1.0 };
        let ey = if ch > 0.0 { eh / ch } else { 1.0 };
        let interna = Self {
            ex,
            ey,
            dx: ox - cx * ex,
            dy: oy - cy * ey,
        };
        // Primeiro a do grupo, depois a de fora.
        Self {
            ex: self.ex * interna.ex,
            ey: self.ey * interna.ey,
            dx: self.dx + interna.dx * self.ex,
            dy: self.dy + interna.dy * self.ey,
        }
    }
}

/// A caixa e o giro do `a:xfrm` (ou `p:xfrm`).
fn posicao(xfrm: Node) -> Option<(Caixa, f32)> {
    let off = filho(xfrm, "off")?;
    let ext = filho(xfrm, "ext")?;
    let caixa = Caixa {
        x: emu(off.attribute("x")?)?,
        y: emu(off.attribute("y")?)?,
        largura: emu(ext.attribute("cx")?)?.max(0.0),
        altura: emu(ext.attribute("cy")?)?.max(0.0),
    };
    let giro = xfrm
        .attribute("rot")
        .and_then(|r| r.parse::<f32>().ok())
        .map_or(0.0, |r| r / 60_000.0);
    Some((caixa, giro))
}

/// EMU (inteiro do OOXML) em pontos.
fn emu(v: &str) -> Option<f32> {
    let n = v.trim().parse::<i64>().ok()?;
    #[allow(clippy::cast_precision_loss, reason = "o slide não chega perto de 2^24 pontos")]
    let pontos = n as f32 / EMU_POR_PONTO;
    pontos.is_finite().then_some(pontos)
}

// ---------------------------------------------------------------------------------------------
// O XML.

trait NomeLocal {
    fn has_tag_name_local(&self, nome: &str) -> bool;
}

impl NomeLocal for Node<'_, '_> {
    fn has_tag_name_local(&self, nome: &str) -> bool {
        self.is_element() && self.tag_name().name() == nome
    }
}

/// O primeiro filho com o nome (sem o prefixo).
fn filho<'d, 'i>(no: Node<'d, 'i>, nome: &str) -> Option<Node<'d, 'i>> {
    no.children().find(|n| n.has_tag_name_local(nome))
}

/// O descendente pelo caminho dos nomes.
fn caminho_de<'d, 'i>(no: Node<'d, 'i>, nomes: &[&str]) -> Option<Node<'d, 'i>> {
    nomes.iter().try_fold(no, |atual, nome| filho(atual, nome))
}

#[cfg(test)]
mod testes {
    use std::io::Write;

    use super::*;

    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
    const RELS: &str = r#"xmlns="http://schemas.openxmlformats.org/package/2006/relationships""#;
    const TIPO: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

    fn pacote(arquivos: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opcoes = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (nome, dados) in arquivos {
            zip.start_file(*nome, opcoes).expect("a entrada");
            zip.write_all(dados).expect("os dados");
        }
        zip.finish().expect("o zip").into_inner()
    }

    /// Uma apresentação com os `slides` (o XML do `spTree` de cada um), o layout com o título no
    /// alto e o mestre com o corpo, o estilo do título (44 pt, centralizado) e o tema.
    fn apresentacao(slides: &[&str], extras: &[(&str, &[u8])]) -> Vec<u8> {
        let mut partes: Vec<(String, Vec<u8>)> = vec![
            (
                "_rels/.rels".into(),
                format!(r#"<Relationships {RELS}><Relationship Id="rId1" Type="{TIPO}/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#).into_bytes(),
            ),
        ];
        let ids: String = (0..slides.len())
            .map(|i| format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 256 + i, i + 10))
            .collect();
        partes.push((
            "ppt/presentation.xml".into(),
            format!(r#"<p:presentation {NS}><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>"#).into_bytes(),
        ));
        let rels: String = (0..slides.len())
            .map(|i| {
                format!(
                    r#"<Relationship Id="rId{}" Type="{TIPO}/slide" Target="slides/slide{}.xml"/>"#,
                    i + 10,
                    i + 1
                )
            })
            .collect();
        partes.push((
            "ppt/_rels/presentation.xml.rels".into(),
            format!("<Relationships {RELS}>{rels}</Relationships>").into_bytes(),
        ));
        for (i, arvore) in slides.iter().enumerate() {
            partes.push((
                format!("ppt/slides/slide{}.xml", i + 1),
                format!(r#"<p:sld {NS}><p:cSld><p:spTree>{arvore}</p:spTree></p:cSld></p:sld>"#).into_bytes(),
            ));
            partes.push((
                format!("ppt/slides/_rels/slide{}.xml.rels", i + 1),
                format!(
                    r#"<Relationships {RELS}><Relationship Id="rId1" Type="{TIPO}/slideLayout" Target="../slideLayouts/slideLayout1.xml"/><Relationship Id="rId2" Type="{TIPO}/image" Target="../media/image1.png"/></Relationships>"#
                )
                .into_bytes(),
            ));
        }
        partes.push((
            "ppt/slideLayouts/slideLayout1.xml".into(),
            format!(
                r#"<p:sldLayout {NS}><p:cSld><p:spTree>
                <p:sp><p:nvSpPr><p:cNvPr id="2" name="T"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr>
                <p:spPr><a:xfrm><a:off x="838200" y="365125"/><a:ext cx="10515600" cy="1325563"/></a:xfrm></p:spPr>
                <p:txBody><a:bodyPr anchor="ctr"/><a:lstStyle/><a:p><a:r><a:t>Clique para editar o título</a:t></a:r></a:p></p:txBody></p:sp>
                </p:spTree></p:cSld></p:sldLayout>"#
            )
            .into_bytes(),
        ));
        partes.push((
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(),
            format!(r#"<Relationships {RELS}><Relationship Id="rId1" Type="{TIPO}/slideMaster" Target="../slideMasters/slideMaster1.xml"/></Relationships>"#).into_bytes(),
        ));
        partes.push((
            "ppt/slideMasters/slideMaster1.xml".into(),
            format!(
                r#"<p:sldMaster {NS}><p:cSld><p:bg><p:bgPr><a:solidFill><a:schemeClr val="bg1"/></a:solidFill></p:bgPr></p:bg><p:spTree>
                <p:sp><p:nvSpPr><p:cNvPr id="3" name="C"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr>
                <p:spPr><a:xfrm><a:off x="838200" y="1825625"/><a:ext cx="10515600" cy="4351338"/></a:xfrm></p:spPr>
                <p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>Texto do mestre</a:t></a:r></a:p></p:txBody></p:sp>
                <p:sp><p:nvSpPr><p:cNvPr id="4" name="Faixa"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
                <p:spPr><a:xfrm><a:off x="0" y="6604000"/><a:ext cx="12192000" cy="254000"/></a:xfrm><a:prstGeom prst="rect"/><a:solidFill><a:schemeClr val="accent1"><a:lumMod val="50000"/></a:schemeClr></a:solidFill></p:spPr></p:sp>
                </p:spTree></p:cSld>
                <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1"/>
                <p:txStyles><p:titleStyle><a:lvl1pPr algn="ctr"><a:defRPr sz="4400"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill></a:defRPr></a:lvl1pPr></p:titleStyle>
                <p:bodyStyle><a:lvl1pPr><a:buChar char="•"/><a:defRPr sz="2800"/></a:lvl1pPr><a:lvl2pPr><a:buChar char="–"/><a:defRPr sz="2400"/></a:lvl2pPr></p:bodyStyle>
                <p:otherStyle><a:lvl1pPr><a:defRPr sz="1800"/></a:lvl1pPr></p:otherStyle></p:txStyles></p:sldMaster>"#
            )
            .into_bytes(),
        ));
        partes.push((
            "ppt/slideMasters/_rels/slideMaster1.xml.rels".into(),
            format!(r#"<Relationships {RELS}><Relationship Id="rId1" Type="{TIPO}/theme" Target="../theme/theme1.xml"/></Relationships>"#).into_bytes(),
        ));
        partes.push((
            "ppt/theme/theme1.xml".into(),
            format!(
                r#"<a:theme {NS}><a:themeElements><a:clrScheme name="T"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:sysClr val="window" lastClr="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="44546A"/></a:dk2><a:lt2><a:srgbClr val="E7E6E6"/></a:lt2><a:accent1><a:srgbClr val="4472C4"/></a:accent1></a:clrScheme></a:themeElements></a:theme>"#
            )
            .into_bytes(),
        ));
        let mut todos: Vec<(&str, &[u8])> = partes.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
        todos.extend_from_slice(extras);
        pacote(&todos)
    }

    fn titulo(texto: &str) -> String {
        format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Título"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="pt-BR"/><a:t>{texto}</a:t></a:r></a:p></p:txBody></p:sp>"#
        )
    }

    #[test]
    fn os_slides_saem_na_ordem_com_o_titulo_herdado_do_layout_e_do_mestre() {
        let corpo = r#"<p:sp><p:nvSpPr><p:cNvPr id="3" name="Corpo"/><p:cNvSpPr/><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/>
            <a:p><a:r><a:t>Primeiro ponto</a:t></a:r></a:p><a:p><a:pPr lvl="1"/><a:r><a:rPr b="1"/><a:t>Detalhe</a:t></a:r></a:p><a:p><a:endParaRPr/></a:p></p:txBody></p:sp>"#;
        let um = titulo("Plano de outubro") + corpo;
        let dois = titulo("Encerramento");
        let bytes = apresentacao(&[&um, &dois], &[]);
        let a = ler(&bytes).expect("lê");
        assert_eq!((a.largura, a.altura), (960.0, 540.0), "o 16:9 em pontos");
        assert_eq!(a.slides.len(), 2);
        assert_eq!(a.slides[0].texto(), "Plano de outubro\nPrimeiro ponto\nDetalhe\n");
        assert_eq!(a.slides[1].texto(), "Encerramento");
        assert_eq!(a.slides[0].fundo, Some(BRANCO), "o bg1 do mestre, pelo tema");

        // A faixa do mestre (por baixo), o título com a caixa do layout e o estilo do mestre.
        let [faixa, titulo, corpo] = a.slides[0].formas.as_slice() else {
            panic!("três formas: {:?}", a.slides[0].formas);
        };
        let Conteudo::Forma { preenchimento, .. } = &faixa.conteudo else {
            panic!("a faixa")
        };
        assert_eq!(
            *preenchimento,
            Some(Cor::rgb(0x20, 0x38, 0x64)),
            "o accent1 com o lumMod 50%"
        );
        assert_eq!(titulo.caixa.x, 66.0);
        let Conteudo::Forma {
            texto: Some(t),
            figura,
            preenchimento,
            ..
        } = &titulo.conteudo
        else {
            panic!("o título")
        };
        assert_eq!(*figura, Some(Figura::Retangulo));
        assert_eq!(*preenchimento, None, "o marcador de lugar sem fundo");
        assert_eq!(t.ancora, Ancora::Meio, "o anchor do layout");
        let p = &t.paragrafos[0];
        assert_eq!(
            (p.alinhamento, p.tamanho, p.marcador.as_deref()),
            (Alinhamento::Centro, 44.0, None)
        );
        assert_eq!(p.cor, PRETO);
        let Conteudo::Forma { texto: Some(t), .. } = &corpo.conteudo else {
            panic!("o corpo")
        };
        assert_eq!(
            corpo.caixa.y,
            1_825_625.0 / 12_700.0,
            "a caixa do mestre (o layout não tem o idx 1)"
        );
        let [p1, p2, vazio] = t.paragrafos.as_slice() else {
            panic!("três parágrafos")
        };
        assert_eq!((p1.marcador.as_deref(), p1.tamanho), (Some("•"), 28.0));
        assert_eq!((p2.marcador.as_deref(), p2.tamanho, p2.nivel), (Some("–"), 24.0, 1));
        assert!(p2.trechos[0].negrito);
        assert_eq!(vazio.marcador, None, "o vazio sem marcador");
        assert!(a.slides[0].omitidos.is_empty());
    }

    #[test]
    fn a_imagem_o_grupo_a_tabela_e_o_que_fica_de_fora() {
        let png: &[u8] = b"\x89PNG\r\n\x1a\nfalso";
        let arvore = r#"
            <p:pic><p:nvPicPr><p:cNvPr id="5" name="Foto"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill>
              <p:spPr><a:xfrm rot="5400000"><a:off x="127000" y="254000"/><a:ext cx="1270000" cy="635000"/></a:xfrm></p:spPr></p:pic>
            <p:grpSp><p:nvGrpSpPr><p:cNvPr id="6" name="G"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
              <p:grpSpPr><a:xfrm><a:off x="1270000" y="1270000"/><a:ext cx="2540000" cy="1270000"/><a:chOff x="0" y="0"/><a:chExt cx="1270000" cy="1270000"/></a:xfrm></p:grpSpPr>
              <p:sp><p:nvSpPr><p:cNvPr id="7" name="Bola"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="635000" cy="635000"/></a:xfrm><a:prstGeom prst="ellipse"/><a:solidFill><a:srgbClr val="FF0000"><a:alpha val="50000"/></a:srgbClr></a:solidFill><a:ln w="25400"><a:solidFill><a:srgbClr val="000000"/></a:solidFill></a:ln></p:spPr>
                <p:txBody><a:bodyPr/><a:p><a:r><a:t>Dentro &lt;b&gt;</a:t></a:r></a:p></p:txBody></p:sp>
            </p:grpSp>
            <p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="8" name="Tab"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="3810000"/><a:ext cx="2540000" cy="508000"/></p:xfrm>
              <a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblGrid><a:gridCol w="1270000"/><a:gridCol w="1270000"/></a:tblGrid>
              <a:tr h="254000"><a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>Mês</a:t></a:r></a:p></a:txBody><a:tcPr anchor="ctr"/></a:tc><a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>Total</a:t></a:r></a:p></a:txBody></a:tc></a:tr>
              </a:tbl></a:graphicData></a:graphic></p:graphicFrame>
            <p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="9" name="G"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="1" cy="1"/></p:xfrm>
              <a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"/></a:graphic></p:graphicFrame>
            <p:sp><p:nvSpPr><p:cNvPr id="10" name="Seta"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="12700" cy="12700"/></a:xfrm><a:prstGeom prst="rightArrow"/><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></p:spPr>
              <p:txBody><a:bodyPr/><a:p><a:r><a:t>Avante</a:t></a:r></a:p></p:txBody></p:sp>"#;
        let bytes = apresentacao(&[arvore], &[("ppt/media/image1.png", png)]);
        let a = ler(&bytes).expect("lê");
        let s = &a.slides[0];
        assert_eq!(s.imagens(), 1);
        let imagem = s
            .formas
            .iter()
            .find(|f| matches!(f.conteudo, Conteudo::Imagem(_)))
            .expect("a imagem");
        assert_eq!(
            imagem.caixa,
            Caixa {
                x: 10.0,
                y: 20.0,
                largura: 100.0,
                altura: 50.0
            }
        );
        assert_eq!(imagem.giro, 90.0);
        let Conteudo::Imagem(b) = &imagem.conteudo else {
            unreachable!()
        };
        assert_eq!(b.as_slice(), png);

        // O grupo dobra a largura: a bola de 50 pt fica com 100 × 50, a partir de (100, 100).
        let bola = s
            .formas
            .iter()
            .find(|f| {
                matches!(
                    f.conteudo,
                    Conteudo::Forma {
                        figura: Some(Figura::Elipse),
                        ..
                    }
                )
            })
            .expect("a bola");
        assert_eq!(
            bola.caixa,
            Caixa {
                x: 100.0,
                y: 100.0,
                largura: 100.0,
                altura: 50.0
            }
        );
        let Conteudo::Forma {
            preenchimento,
            borda,
            texto,
            ..
        } = &bola.conteudo
        else {
            unreachable!()
        };
        assert_eq!(
            *preenchimento,
            Some(Cor {
                r: 255,
                g: 0,
                b: 0,
                a: 128
            })
        );
        assert_eq!(*borda, Some((PRETO, 2.0)));
        assert_eq!(texto.as_ref().map(Texto::simples).as_deref(), Some("Dentro <b>"));

        assert!(
            s.texto().contains("Mês\nTotal"),
            "as células da tabela: {:?}",
            s.texto()
        );
        assert!(s.texto().contains("Avante"), "a seta fica com o texto");
        assert_eq!(s.omitidos, [Omitido::Grafico, Omitido::Geometria]);
    }

    #[test]
    fn o_que_nao_e_pptx_e_recusado_sem_o_conteudo_no_erro() {
        assert_eq!(ler(b"isto nao e um zip"), Err(ErroDoPptx::NaoEZip));
        assert_eq!(
            ler(&pacote(&[("word/document.xml", b"<w/>")])),
            Err(ErroDoPptx::Estragado("presentation.xml"))
        );
        let sem_slides = pacote(&[("ppt/presentation.xml", format!("<p:presentation {NS}/>").as_bytes())]);
        assert_eq!(ler(&sem_slides), Err(ErroDoPptx::SemSlides));
        assert_eq!(
            ler(&apresentacao(&["<p:sp>"], &[])),
            Err(ErroDoPptx::Estragado("slide"))
        );
    }

    #[test]
    fn a_parte_grande_demais_para_no_limite() {
        // Uma "imagem" de espaços, que comprime muito: o índice diz o tamanho, e o limite vale antes
        // de ler.
        let enorme = vec![b' '; usize::try_from(MAX_PARTE).expect("cabe") + 1];
        let foto = r#"<p:pic><p:nvPicPr><p:cNvPr id="5" name="Foto"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="12700" cy="12700"/></a:xfrm></p:spPr></p:pic>"#;
        let bytes = apresentacao(&[foto], &[("ppt/media/image1.png", &enorme)]);
        assert_eq!(ler(&bytes), Err(ErroDoPptx::Grande));
    }

    #[test]
    fn os_caminhos_relativos_e_as_cores() {
        assert_eq!(resolver("ppt/slides/slide1.xml", "../media/a.png"), "ppt/media/a.png");
        assert_eq!(
            resolver("ppt/presentation.xml", "slides/slide1.xml"),
            "ppt/slides/slide1.xml"
        );
        assert_eq!(resolver("ppt/slides/slide1.xml", "/ppt/media/b.png"), "ppt/media/b.png");
        assert_eq!(resolver("", "ppt/presentation.xml"), "ppt/presentation.xml");
        assert_eq!(Cor::do_hex("4472C4"), Some(Cor::rgb(0x44, 0x72, 0xC4)));
        assert_eq!(Cor::do_hex("zz"), None);
        assert_eq!(Cor::rgb(0x44, 0x72, 0xC4).hex(), "#4472c4");
        let (h, s, l) = hsl(Cor::rgb(0x44, 0x72, 0xC4));
        assert_eq!(de_hsl(h, s, l, 255), Cor::rgb(0x44, 0x72, 0xC4), "ida e volta");
    }
}

//! Teste da 4.25 (`TODO.md`, FC-427, ANX-16; W `components/VisualizadorOffice.vue`; doc 04 §3.3):
//! o "Abrir" dos do Office, sem janela de verdade, com o banco em memória, o cache e a pasta do
//! "Baixar" numa pasta temporária e o servidor, o armazenamento, o programa do sistema e o socket
//! falsos (nada sai da máquina; o programa do sistema é o [`ProgramaFalso`], que não abre nada).
//!
//! - o `.xlsx` e o `.docx` abrem no visualizador do app, por cima da janela, com o `DocViewer` do
//!   Aylis lendo a cópia para abrir (em `cache\abertos`, com a marca da internet): a planilha com
//!   as duas abas, o texto; o nome, o "Baixar" (o da linha), o "Abrir no programa do sistema" e o
//!   "Fechar (Esc)"; nada vai ao programa do sistema nem à pasta do "Baixar" só por abrir; as
//!   letras e o espaço não chegam ao campo do chat, e o Esc fecha e devolve o foco ao campo;
//! - o `.pptx` abre no visualizador do app (ANX-16), com os slides um embaixo do outro: o número de
//!   slides, os textos (os títulos herdados do layout e do mestre, a lista com o marcador), a foto,
//!   a escala e a proporção, as teclas que rolam e o "Abrir"; o que não é uma apresentação mostra o
//!   texto do web;
//! - o documento estragado mostra o texto do web, e o "Abrir" dele leva a cópia ao programa do
//!   sistema; o programa que não abre é o aviso com o mesmo texto; o que saiu do cache mostra o
//!   mesmo texto, sem o "Abrir";
//! - o fim da sessão fecha o visualizador.
//!
//! Os arquivos do Office são feitos aqui, num ZIP sem compressão: o mínimo que o `calamine` lê (a
//! planilha), o `word/document.xml` (o texto) e uma apresentação de dois slides (o [`slides`]).

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::platform::LinkService;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{
    Button, FrmArquivoSalvo, FrmChatComponents, FrmConfirmacao, FrmConfirmacaoComponents, FrmPrincipal,
    FrmVisualizadorOfficeComponents, Label, Layout, Panel,
};
use conversa::telas::arquivos::ligacao::aviso_aberto;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::visualizador_office::ligacao as visualizador;
use conversa::telas::visualizador_pdf::ligacao as visualizador_pdf;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::arquivos::{PASTA_DO_APP, marca_da_internet};
use conversa_testes::{DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-office";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// As mensagens da direta, uma por linha da lista (na ordem dos ids).
const QUANTAS: usize = 4;
/// O texto do web para o que não abre (o `erro` do `VisualizadorOffice`).
const NAO_ABRIU: &str = "Não foi possível abrir o arquivo. Tente baixar.";

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O CRC-32 do ZIP (o do IEEE, refletido).
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Um ZIP sem compressão com os `arquivos` (nome, conteúdo).
fn zip(arquivos: &[(&str, &str)]) -> Vec<u8> {
    let bytes: Vec<(&str, &[u8])> = arquivos.iter().map(|(n, c)| (*n, c.as_bytes())).collect();
    zip_de_bytes(&bytes)
}

/// O mesmo, com conteúdos binários (a imagem do slide).
fn zip_de_bytes(arquivos: &[(&str, &[u8])]) -> Vec<u8> {
    let mut saida = Vec::new();
    let mut central = Vec::new();
    for (nome, conteudo) in arquivos {
        let (nome, dados) = (nome.as_bytes(), *conteudo);
        let crc = crc32(dados);
        let tamanho = u32::try_from(dados.len()).expect("pequeno");
        let comprimento = u16::try_from(nome.len()).expect("nome curto");
        let deslocamento = u32::try_from(saida.len()).expect("pequeno");
        // O cabeçalho local: a versão 2.0, sem compressão, 1980-01-01.
        saida.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        for campo in [20u16, 0, 0, 0, 0x21] {
            saida.extend_from_slice(&campo.to_le_bytes());
        }
        for campo in [crc, tamanho, tamanho] {
            saida.extend_from_slice(&campo.to_le_bytes());
        }
        saida.extend_from_slice(&comprimento.to_le_bytes());
        saida.extend_from_slice(&0u16.to_le_bytes());
        saida.extend_from_slice(nome);
        saida.extend_from_slice(dados);
        // A entrada do diretório central.
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        for campo in [20u16, 20, 0, 0, 0, 0x21] {
            central.extend_from_slice(&campo.to_le_bytes());
        }
        for campo in [crc, tamanho, tamanho] {
            central.extend_from_slice(&campo.to_le_bytes());
        }
        for campo in [comprimento, 0, 0, 0, 0] {
            central.extend_from_slice(&campo.to_le_bytes());
        }
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&deslocamento.to_le_bytes());
        central.extend_from_slice(nome);
    }
    let inicio = u32::try_from(saida.len()).expect("pequeno");
    let tamanho = u32::try_from(central.len()).expect("pequeno");
    let quantos = u16::try_from(arquivos.len()).expect("poucos");
    saida.extend_from_slice(&central);
    saida.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    for campo in [0u16, 0, quantos, quantos] {
        saida.extend_from_slice(&campo.to_le_bytes());
    }
    saida.extend_from_slice(&tamanho.to_le_bytes());
    saida.extend_from_slice(&inicio.to_le_bytes());
    saida.extend_from_slice(&0u16.to_le_bytes());
    saida
}

const RELACOES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// Uma célula de texto (`inlineStr`) ou de número.
fn celula(referencia: &str, valor: &str) -> String {
    if valor.parse::<f64>().is_ok() {
        format!(r#"<c r="{referencia}"><v>{valor}</v></c>"#)
    } else {
        format!(r#"<c r="{referencia}" t="inlineStr"><is><t>{valor}</t></is></c>"#)
    }
}

/// Uma folha com as `linhas` (a partir da coluna A).
fn folha(linhas: &[&[&str]]) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#,
    );
    for (i, linha) in linhas.iter().enumerate() {
        let numero = i + 1;
        xml.push_str(&format!(r#"<row r="{numero}">"#));
        for (j, valor) in linha.iter().enumerate() {
            let coluna = char::from(b'A' + u8::try_from(j).expect("poucas colunas"));
            xml.push_str(&celula(&format!("{coluna}{numero}"), valor));
        }
        xml.push_str("</row>");
    }
    xml.push_str("</sheetData></worksheet>");
    xml
}

/// A planilha do Bruno: as vendas e o resumo, em duas abas.
fn planilha() -> Vec<u8> {
    let pacote = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{RELACOES}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
    );
    let livro = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="{RELACOES}"><sheets><sheet name="Vendas" sheetId="1" r:id="rId1"/><sheet name="Resumo" sheetId="2" r:id="rId2"/></sheets></workbook>"#
    );
    let relacoes_do_livro = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{RELACOES}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="{RELACOES}/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#
    );
    let vendas = folha(&[
        &["Mês", "Pedidos", "Total"],
        &["Agosto", "42", "1250"],
        &["Setembro", "57", "1830"],
        &["Outubro", "61", "2045"],
    ]);
    let resumo = folha(&[&["Trimestre", "Total"], &["3º", "5125"]]);
    zip(&[
        ("_rels/.rels", &pacote),
        ("xl/workbook.xml", &livro),
        ("xl/_rels/workbook.xml.rels", &relacoes_do_livro),
        ("xl/worksheets/sheet1.xml", &vendas),
        ("xl/worksheets/sheet2.xml", &resumo),
    ])
}

/// O texto do Bruno: a ata, com o título, os parágrafos e uma tabela.
fn texto() -> Vec<u8> {
    let documento = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>
<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Ata da reunião de outubro</w:t></w:r></w:p>
<w:p><w:r><w:t xml:space="preserve">Presentes: </w:t></w:r><w:r><w:t>Ana, Bruno e Carla.</w:t></w:r></w:p>
<w:p><w:r><w:t>O lançamento fica para a primeira semana de novembro.</w:t></w:r></w:p>
<w:tbl><w:tr><w:tc><w:p><w:r><w:t>Tarefa</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Quem</w:t></w:r></w:p></w:tc></w:tr>
<w:tr><w:tc><w:p><w:r><w:t>Revisar o contrato</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Ana</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
</w:body></w:document>"#;
    zip(&[("word/document.xml", documento)])
}

const DRAWING: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const PACOTE: &str = r#"xmlns="http://schemas.openxmlformats.org/package/2006/relationships""#;

/// Uma forma (`p:sp`) com o `ph` (o marcador de lugar), a caixa (em pontos), o resto do `spPr` e
/// os parágrafos.
fn forma(ph: &str, caixa: Option<[i64; 4]>, props: &str, paragrafos: &str) -> String {
    let xfrm = caixa.map_or_else(String::new, |[x, y, l, a]| {
        format!(
            r#"<a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm>"#,
            x * 12_700,
            y * 12_700,
            l * 12_700,
            a * 12_700
        )
    });
    format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="F"/><p:cNvSpPr/><p:nvPr>{ph}</p:nvPr></p:nvSpPr><p:spPr>{xfrm}{props}</p:spPr><p:txBody><a:bodyPr/><a:lstStyle/>{paragrafos}</p:txBody></p:sp>"#
    )
}

/// A apresentação do Bruno, em 16:9 (960 × 540 pt): o título de cada slide vem do layout (a caixa)
/// e do mestre (o tamanho); no primeiro, uma caixa azul com o texto e a foto; no segundo, a lista.
fn slides() -> Vec<u8> {
    let titulo = |texto: &str| {
        forma(
            r#"<p:ph type="title"/>"#,
            None,
            "",
            &format!("<a:p><a:r><a:t>{texto}</a:t></a:r></a:p>"),
        )
    };
    let caixa = forma(
        "",
        Some([60, 160, 400, 200]),
        r#"<a:prstGeom prst="roundRect"/><a:solidFill><a:schemeClr val="accent1"/></a:solidFill>"#,
        r#"<a:p><a:pPr algn="ctr"/><a:r><a:rPr sz="2400" b="1"><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill></a:rPr><a:t>Meta: 61 pedidos</a:t></a:r></a:p>"#,
    );
    let foto = r#"<p:pic><p:nvPicPr><p:cNvPr id="5" name="Foto"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill><p:spPr><a:xfrm><a:off x="6350000" y="2032000"/><a:ext cx="3810000" cy="2540000"/></a:xfrm></p:spPr></p:pic>"#;
    let lista = forma(
        r#"<p:ph idx="1"/>"#,
        None,
        "",
        "<a:p><a:r><a:t>Revisar o contrato</a:t></a:r></a:p><a:p><a:r><a:t>Lançar em novembro</a:t></a:r></a:p>",
    );
    let um = format!("{}{caixa}{foto}", titulo("Vendas de outubro"));
    let dois = format!("{}{lista}", titulo("Próximos passos"));
    let mut png = Vec::new();
    image::RgbaImage::from_pixel(4, 3, image::Rgba([0xED, 0x7D, 0x31, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("o PNG");

    let tipo = |t: &str| format!("http://schemas.openxmlformats.org/officeDocument/2006/relationships/{t}");
    let slide = |arvore: &str| format!(r#"<p:sld {DRAWING}><p:cSld><p:spTree>{arvore}</p:spTree></p:cSld></p:sld>"#);
    let rels_do_slide = format!(
        r#"<Relationships {PACOTE}><Relationship Id="rId1" Type="{}" Target="../slideLayouts/slideLayout1.xml"/><Relationship Id="rId2" Type="{}" Target="../media/image1.png"/></Relationships>"#,
        tipo("slideLayout"),
        tipo("image")
    );
    let partes: Vec<(&str, String)> = vec![
        (
            "_rels/.rels",
            format!(
                r#"<Relationships {PACOTE}><Relationship Id="rId1" Type="{}" Target="ppt/presentation.xml"/></Relationships>"#,
                tipo("officeDocument")
            ),
        ),
        (
            "ppt/presentation.xml",
            format!(
                r#"<p:presentation {DRAWING}><p:sldIdLst><p:sldId id="256" r:id="rId7"/><p:sldId id="257" r:id="rId8"/></p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>"#
            ),
        ),
        (
            "ppt/_rels/presentation.xml.rels",
            // De propósito fora da ordem: vale a do `sldIdLst`.
            format!(
                r#"<Relationships {PACOTE}><Relationship Id="rId8" Type="{0}" Target="slides/slide2.xml"/><Relationship Id="rId7" Type="{0}" Target="slides/slide1.xml"/></Relationships>"#,
                tipo("slide")
            ),
        ),
        ("ppt/slides/slide1.xml", slide(&um)),
        ("ppt/slides/_rels/slide1.xml.rels", rels_do_slide.clone()),
        ("ppt/slides/slide2.xml", slide(&dois)),
        ("ppt/slides/_rels/slide2.xml.rels", rels_do_slide),
        (
            "ppt/slideLayouts/slideLayout1.xml",
            format!(
                r#"<p:sldLayout {DRAWING}><p:cSld><p:spTree>{}{}</p:spTree></p:cSld></p:sldLayout>"#,
                forma(
                    r#"<p:ph type="title"/>"#,
                    Some([60, 30, 840, 100]),
                    "",
                    "<a:p><a:r><a:t>Clique para editar o título</a:t></a:r></a:p>"
                ),
                forma(
                    r#"<p:ph idx="1"/>"#,
                    Some([60, 160, 840, 340]),
                    "",
                    "<a:p><a:r><a:t>Clique para editar o texto</a:t></a:r></a:p>"
                ),
            ),
        ),
        (
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
            format!(
                r#"<Relationships {PACOTE}><Relationship Id="rId1" Type="{}" Target="../slideMasters/slideMaster1.xml"/></Relationships>"#,
                tipo("slideMaster")
            ),
        ),
        (
            "ppt/slideMasters/slideMaster1.xml",
            format!(
                r#"<p:sldMaster {DRAWING}><p:cSld><p:spTree/></p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1"/><p:txStyles><p:titleStyle><a:lvl1pPr><a:defRPr sz="4400"/></a:lvl1pPr></p:titleStyle><p:bodyStyle><a:lvl1pPr><a:buChar char="•"/><a:defRPr sz="2800"/></a:lvl1pPr></p:bodyStyle></p:txStyles></p:sldMaster>"#
            ),
        ),
        (
            "ppt/slideMasters/_rels/slideMaster1.xml.rels",
            format!(
                r#"<Relationships {PACOTE}><Relationship Id="rId1" Type="{}" Target="../theme/theme1.xml"/></Relationships>"#,
                tipo("theme")
            ),
        ),
        (
            "ppt/theme/theme1.xml",
            format!(
                r#"<a:theme {DRAWING}><a:themeElements><a:clrScheme name="Conversa"><a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:accent1><a:srgbClr val="4472C4"/></a:accent1></a:clrScheme></a:themeElements></a:theme>"#
            ),
        ),
    ];
    let mut arquivos: Vec<(&str, &[u8])> = partes.iter().map(|(n, c)| (*n, c.as_bytes())).collect();
    arquivos.push(("ppt/media/image1.png", &png));
    zip_de_bytes(&arquivos)
}

/// Um conteúdo de arquivo (3) no formato do `GET /mensagens`.
fn arquivo(id: i64, identificador: &str, nome: &str, extensao: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "ordem": 1, "tipo": 3, "conteudo": identificador, "nome": nome, "extensao": extensao,
    })
}

/// Uma mensagem do Bruno na direta no formato do `GET /mensagens`, no minuto `id` da hora.
fn mensagem(id: i64, conteudo: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": BRUNO,
        "remetente": "Bruno",
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T09:{:02}:00.000Z", id),
        "recebida": true,
        "visualizada": true,
        "conteudos": [conteudo],
    })
}

/// Um arquivo do teste: o identificador (o SHA-256) e o conteúdo.
struct Original {
    identificador: String,
    bytes: Vec<u8>,
}

/// Os arquivos das mensagens, todos no armazenamento falso.
struct Originais {
    /// A `vendas.xlsx` (a mensagem 1).
    planilha: Original,
    /// A `ata.docx` (a 2).
    texto: Original,
    /// A `apresentacao.pptx` (a 3).
    slides: Original,
    /// A `estragada.xlsx` (a 4): não é um ZIP.
    estragada: Original,
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com os arquivos e o download
/// ([`DownloadsFalsos`]).
struct Servidor {
    http: ServidorHttpFalso,
    downloads: DownloadsFalsos,
    originais: Originais,
}

impl Servidor {
    async fn subir(pasta: &Path) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let pasta = pasta.join("originais");
        std::fs::create_dir_all(&pasta).expect("a pasta dos originais");
        let novo = |nome: &str, bytes: Vec<u8>| {
            let caminho = pasta.join(nome);
            std::fs::write(&caminho, &bytes).expect("o arquivo do teste");
            let (identificador, _) = resumir(&caminho).expect("o resumo");
            downloads.guardar(&identificador, bytes.clone());
            Original { identificador, bytes }
        };
        let originais = Originais {
            planilha: novo("vendas.xlsx", planilha()),
            texto: novo("ata.docx", texto()),
            slides: novo("apresentacao.pptx", slides()),
            estragada: novo("estragada.xlsx", b"isto nao e uma planilha".to_vec()),
        };
        let o = &originais;
        let lista = serde_json::Value::from(vec![
            mensagem(1, arquivo(9001, &o.planilha.identificador, "vendas.xlsx", "xlsx")),
            mensagem(2, arquivo(9002, &o.texto.identificador, "ata.docx", "docx")),
            mensagem(3, arquivo(9003, &o.slides.identificador, "apresentacao.pptx", "pptx")),
            mensagem(4, arquivo(9004, &o.estragada.identificador, "estragada.xlsx", "xlsx")),
        ])
        .to_string();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let downloads = downloads.clone();
            move |r| {
                if let Some(resposta) = downloads.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                        Some(RespostaFalsa::json(200, &lista))
                    }
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self {
            http,
            downloads,
            originais,
        }
    }
}

/// Tudo o que um teste usa. Os campos saem na ordem em que estão: o núcleo antes do runtime.
struct Cenario {
    nucleo: Nucleo,
    _socket: Arc<SocketFalso>,
    servidor: Servidor,
    /// A pasta do "Baixar" (o `Downloads\Conversa` do teste).
    baixar: PathBuf,
    _pasta: tempfile::TempDir,
    rt: tokio::runtime::Runtime,
}

impl Cenario {
    fn montar() -> Self {
        let rt = runtime();
        let pasta = tempfile::tempdir().expect("pasta");
        let baixar = pasta.path().join("Downloads").join(PASTA_DO_APP);
        let servidor = rt.block_on(Servidor::subir(pasta.path()));
        let socket = SocketFalso::novo();
        let nucleo = Nucleo::montar(
            rt.handle().clone(),
            ConfigDoNucleo {
                preferencias: Some(Arc::new(
                    PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("preferências"),
                )),
                sessao: Some(Arc::new(SessaoStore::novo(
                    pasta.path().join("sessao.dat"),
                    CifradorFalso,
                ))),
                banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
                cache_de_anexos: Some(Arc::new(
                    CacheDeAnexos::abrir(pasta.path().join("cache"), COTA_PADRAO).expect("o cache"),
                )),
                pasta_de_downloads: Some(baixar.clone()),
                http: ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
                envio: ConfigDoEnvio {
                    primeira_espera: Duration::from_secs(3600),
                    espera_maxima: Duration::from_secs(3600),
                },
                ..ConfigDoNucleo::default()
            },
        )
        .expect("núcleo");
        let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
        nucleo.servidor().salvar(config).expect("servidor");
        servidor
            .http
            .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
        rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
            .expect("login aceito");
        rt.block_on(async {
            let mut usuario = nucleo.usuario();
            usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
        });
        let inicio = Instant::now();
        while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
            assert!(inicio.elapsed() < PRAZO, "a direta na lista");
            std::thread::sleep(Duration::from_millis(5));
        }
        Self {
            nucleo,
            _socket: socket,
            servidor,
            baixar,
            _pasta: pasta,
            rt,
        }
    }

    /// A cópia para abrir do anexo, com o `nome`: `<cache>\abertos\<identificador>\<nome>`.
    fn copia(&self, original: &Original, nome: &str) -> PathBuf {
        let cache = self
            .rt
            .block_on(self.nucleo.downloads().baixar(&original.identificador))
            .expect("o anexo no cache");
        cache
            .parent()
            .expect("a pasta do cache")
            .join("abertos")
            .join(&original.identificador)
            .join(nome)
    }

    /// Quantas vezes o armazenamento entregou o anexo.
    fn entregues(&self, original: &Original) -> usize {
        self.servidor.downloads.entregues(&original.identificador)
    }
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Deixa o que está no caminho chegar à tela (para conferir que algo **não** acontece).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(200) {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal aberta e o chat da direta, com as quatro mensagens.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
            == QUANTAS),
        "as quatro mensagens"
    );
    c
}

fn parte(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> Option<ComponentId> {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo)
}

/// Em `copia` (uma cópia de `modelo`), a peça que corresponde a `peca` do modelo, pelo caminho dos
/// índices dos filhos (como o app acha).
fn na_copia(ui: &Ui, modelo: ComponentId, peca: ComponentId, copia: ComponentId) -> Option<ComponentId> {
    let mut caminho = Vec::new();
    let mut atual = peca;
    while atual != modelo {
        let pai = ui.parent(atual)?;
        caminho.push(ui.children(pai).iter().position(|&f| f == atual)?);
        atual = pai;
    }
    caminho
        .iter()
        .rev()
        .try_fold(copia, |em, &i| ui.children(em).get(i).copied())
}

/// O "Abrir" da linha do arquivo `nome`, na bolha `i` (a mensagem `i + 1`), à mostra: a lista só
/// faz as linhas que aparecem, e por isso rola até ela a cada volta.
fn abrir_da_linha(ui: &mut Ui, c: &FrmChatComponents, i: usize, nome: &str) -> ComponentId {
    let inicio = Instant::now();
    loop {
        VirtualList::scroll_to_item(ui, c.lstMensagens.id, i, ScrollAlign::Start, 0.0);
        ui.process_posted();
        ui.update_layout();
        let pecas = (|| {
            let lugar = parte(ui, c, i, c.lytAnexosOutro.id)?;
            let modelo = parte(ui, c, i, c.lytPecaOutro.id)?;
            let copia = ui
                .children(lugar)
                .iter()
                .copied()
                .find(|&copia| copia != modelo && Layout { id: copia }.visible(ui))?;
            let [painel, rotulo, abrir] = [c.pnlArquivoOutro.id, c.lblArquivoOutro.id, c.btnAbrirOutro.id]
                .map(|peca| parte(ui, c, i, peca).and_then(|peca| na_copia(ui, modelo, peca, copia)));
            Some((painel?, rotulo?, abrir?))
        })();
        if let Some((painel, rotulo, abrir)) = pecas
            && (Panel { id: painel }).visible(ui)
            && (Label { id: rotulo }).text(ui) == nome
            && (Button { id: abrir }).visible(ui)
        {
            return abrir;
        }
        assert!(inicio.elapsed() < PRAZO, "a linha de {nome}, com o Abrir");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

fn tecla(ui: &mut Ui, key: Key) {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.key_down(
        janela,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// O visualizador aberto com o `nome`, com o documento lido (à mostra) ou com o erro.
fn esperar_o_documento(ui: &mut Ui, nome: &str) -> FrmVisualizadorOfficeComponents {
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_some_and(|v| v
            .lblNomeOffice
            .text(ui)
            == nome
            && (v.docOffice.visible(ui)
                || v.sbxSlidesOffice.visible(ui)
                || v.lblEstadoOffice.text(ui) == NAO_ABRIU))),
        "o visualizador de {nome}"
    );
    visualizador::aberto(ui).expect("o visualizador aberto")
}

/// O que o `DocViewer` leu: as planilhas (o PDF teria as páginas) e o erro.
fn lido(ui: &Ui, v: &FrmVisualizadorOfficeComponents) -> (usize, Option<String>) {
    ui.get::<aylis::docview::DocViewer>(v.docOffice.id)
        .map(|d| (d.page_count(), d.error().map(str::to_owned)))
        .expect("o DocViewer")
}

/// O aviso (o diálogo de confirmação) aberto.
fn aviso(ui: &mut Ui) -> FrmConfirmacaoComponents {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let form = dialogos::aberto(ui).expect("o aviso");
    FrmConfirmacao::components_of(ui, form).expect("os componentes do aviso")
}

/// O que o app mandou abrir: os arquivos (`AppLink::open_app`) e os endereços (`open_url`).
#[derive(Clone, Default)]
struct Abertos {
    arquivos: Rc<RefCell<Vec<String>>>,
    enderecos: Rc<RefCell<Vec<String>>>,
    recusar: Rc<Cell<bool>>,
}

/// O programa do sistema, falso: anota o que o app manda abrir e não abre nada; com o `recusar`,
/// a recusa do sistema.
struct ProgramaFalso(Abertos);

impl LinkService for ProgramaFalso {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        self.0.enderecos.borrow_mut().push(url.to_string());
        Err("o teste não abre endereços".into())
    }

    fn open_app(&mut self, app: &str) -> Result<(), String> {
        if self.0.recusar.get() {
            return Err(format!("o sistema não abriu {app}"));
        }
        self.0.arquivos.borrow_mut().push(app.to_string());
        Ok(())
    }
}

fn instalar_o_programa(ui: &mut Ui) -> Abertos {
    let abertos = Abertos::default();
    ui.services_mut().links = Some(Box::new(ProgramaFalso(abertos.clone())));
    abertos
}

/// A cópia aberta tem os bytes do original e a marca da internet (a zona 3), sem endereço.
fn copia_com_a_marca(caminho: &Path, original: &Original) {
    assert_eq!(
        std::fs::read(caminho).expect("a cópia"),
        original.bytes,
        "os bytes de {caminho:?}"
    );
    let marca = marca_da_internet(caminho).expect("a marca da internet (o Zone.Identifier)");
    assert!(
        marca.contains("[ZoneTransfer]") && marca.contains("ZoneId=3"),
        "{marca:?}"
    );
    assert!(!marca.contains("Url"), "a marca sem a URL assinada: {marca:?}");
}

#[test]
fn a_planilha_e_o_texto_abrem_no_app_pela_copia_para_abrir() {
    let s = Cenario::montar();
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let o = &s.servidor.originais;

    // A planilha: o visualizador por cima da janela, com as duas abas lidas da cópia para abrir. O
    // "Abrir" vai pelo evento, com o foco no campo do chat (o Esc o devolve).
    let abrir = abrir_da_linha(ui, &c, 0, "vendas.xlsx");
    chat::focar_o_campo(ui);
    let janela = FrmPrincipal::components(ui).expect("principal").form.id;
    assert_eq!(ui.focused(janela), Some(c.memMensagem.id), "o foco no campo do chat");
    ui.fire(abrir, "on_click", &EventArgs::None);
    let v = esperar_o_documento(ui, "vendas.xlsx");
    assert!(v.docOffice.visible(ui), "a planilha à mostra");
    assert_eq!(lido(ui, &v), (2, None), "as duas abas, sem erro");
    let copia = s.copia(&o.planilha, "vendas.xlsx");
    assert_eq!(
        PathBuf::from(v.docOffice.file(ui)),
        copia,
        "o DocViewer lê a cópia para abrir"
    );
    copia_com_a_marca(&copia, &o.planilha);
    assert!(!v.lytEstadoOffice.visible(ui), "sem a pílula");
    assert!(v.btnBaixarOffice.visible(ui) && v.btnAbrirOffice.visible(ui) && v.btnFecharOffice.visible(ui));
    assert_eq!(v.lblNomeOffice.hint(ui), "vendas.xlsx");
    let principal = FrmPrincipal::components(ui).expect("principal");
    assert_eq!(
        ui.focused(principal.form.id),
        Some(v.docOffice.id),
        "o foco no documento"
    );
    assert_eq!(
        ui.parent(v.form.id),
        Some(principal.form.id),
        "por cima da janela inteira"
    );
    deixar_andar(ui);
    assert!(abertos.arquivos.borrow().is_empty(), "nada no programa do sistema");
    assert!(abertos.enderecos.borrow().is_empty());
    assert!(!s.baixar.exists(), "nada na pasta do Baixar");
    assert_eq!(s.entregues(&o.planilha), 1);

    // As letras e o espaço ficam no visualizador (o campo do chat, por baixo, não as recebe).
    tecla(ui, Key::Char('a'));
    tecla(ui, Key::Space);
    assert_eq!(ui.focused(janela), Some(v.docOffice.id), "a letra não leva ao campo");
    assert_eq!(c.memMensagem.text(ui), "", "nada no campo");

    // O Esc fecha, e o foco volta ao campo.
    tecla(ui, Key::Escape);
    assert!(esperar(ui, |ui| visualizador::aberto(ui).is_none()), "o Esc fecha");
    assert!(!ui.contains(v.form.id));
    assert_eq!(ui.focused(janela), Some(c.memMensagem.id), "o foco de volta no campo");

    // O texto: o mesmo visualizador, com o `.docx` (sem abas).
    let abrir = abrir_da_linha(ui, &c, 1, "ata.docx");
    clicar(ui, abrir);
    let v = esperar_o_documento(ui, "ata.docx");
    assert!(v.docOffice.visible(ui), "o texto à mostra");
    assert_eq!(lido(ui, &v), (0, None), "o texto, sem erro");
    let copia = s.copia(&o.texto, "ata.docx");
    copia_com_a_marca(&copia, &o.texto);

    // O "Abrir no programa do sistema" entrega a cópia; o "Baixar" é o da linha (a pasta e o aviso).
    clicar(ui, v.btnAbrirOffice.id);
    assert_eq!(*abertos.arquivos.borrow(), [copia.display().to_string()]);
    assert!(dialogos::aberto(ui).is_none(), "sem aviso");
    clicar(ui, v.btnBaixarOffice.id);
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_some()), "o aviso de arquivo salvo");
    copia_com_a_marca(&s.baixar.join("ata.docx"), &o.texto);
    assert_eq!(s.entregues(&o.texto), 1, "do cache, sem baixar de novo");

    // O "Fechar" fecha; o fim da sessão fecha o que estiver aberto.
    let salvo = aviso_aberto(ui).expect("o aviso");
    let a = FrmArquivoSalvo::components_of(ui, salvo).expect("os componentes do aviso");
    clicar(ui, a.btnFechar.id);
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_none()), "o aviso fecha");
    clicar(ui, v.btnFecharOffice.id);
    assert!(esperar(ui, |ui| visualizador::aberto(ui).is_none()), "o Fechar fecha");
    let abrir = abrir_da_linha(ui, &c, 0, "vendas.xlsx");
    clicar(ui, abrir);
    let v = esperar_o_documento(ui, "vendas.xlsx");
    ui.fire(principal.btnSairDaConta.id, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_none()),
        "o fim da sessão fecha o visualizador"
    );
    assert!(!ui.contains(v.form.id));
}

/// O texto de um `Label` com as marcas (`markup`), sem elas: o que aparece.
fn sem_as_marcas(texto: &str) -> String {
    let marcas = regex::Regex::new(r"</?(b|i|u|size|color)(=[^>]*)?>|<br>").expect("a expressão");
    marcas
        .replace_all(texto, |m: &regex::Captures| if &m[0] == "<br>" { "\n" } else { "" })
        .replace('\u{2060}', "")
}

/// Os componentes de dentro de um slide (o `Rectangle` do `sbxSlidesOffice`) da classe.
fn da_classe(ui: &Ui, slide: ComponentId, classe: &str) -> Vec<ComponentId> {
    ui.children(slide)
        .iter()
        .copied()
        .filter(|&id| ui.class_name(id).as_deref() == Some(classe))
        .collect()
}

/// O que um slide mostra: os textos (sem as marcas), um por `Label`.
fn textos_do_slide(ui: &Ui, slide: ComponentId) -> Vec<String> {
    da_classe(ui, slide, "Label")
        .into_iter()
        .filter_map(|id| ui.get::<aylis::controls::Label>(id).map(|l| sem_as_marcas(&l.text)))
        .collect()
}

#[test]
fn a_apresentacao_abre_no_app_com_os_slides_rolando() {
    let s = Cenario::montar();
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let o = &s.servidor.originais;

    // O `.pptx` no visualizador do app, lido da cópia para abrir: os dois slides, na ordem do
    // `sldIdLst`, com os títulos herdados do layout, a caixa com o texto e a foto.
    let abrir = abrir_da_linha(ui, &c, 2, "apresentacao.pptx");
    clicar(ui, abrir);
    let v = esperar_o_documento(ui, "apresentacao.pptx");
    assert!(v.sbxSlidesOffice.visible(ui), "os slides à mostra");
    assert!(
        !v.docOffice.visible(ui) && !v.lytEstadoOffice.visible(ui),
        "sem o DocViewer nem a pílula"
    );
    let lidos: Vec<ComponentId> = ui.children(v.sbxSlidesOffice.id).to_vec();
    assert_eq!(lidos.len(), 2, "os dois slides");
    assert_eq!(textos_do_slide(ui, lidos[0]), ["Vendas de outubro", "Meta: 61 pedidos"]);
    assert_eq!(
        textos_do_slide(ui, lidos[1]),
        ["Próximos passos", "• Revisar o contrato\n• Lançar em novembro"],
        "a lista com o marcador do mestre"
    );
    let fotos = da_classe(ui, lidos[0], "Image");
    assert_eq!(fotos.len(), 1, "a foto do primeiro slide");
    assert!(
        ui.get::<aylis::controls::ImageView>(fotos[0])
            .and_then(|f| f.picture())
            .is_some(),
        "com os bytes da imagem do pacote"
    );
    assert_eq!(da_classe(ui, lidos[0], "Rectangle").len(), 1, "a caixa arredondada");
    assert!(da_classe(ui, lidos[1], "Image").is_empty());

    // O título com a caixa do layout (60, 30) e os 44 pt do mestre, em pontos do slide; o slide
    // na largura da área (a escala é a largura na tela pelos 960 pt).
    let titulo = da_classe(ui, lidos[0], "Label")[0];
    let b = ui.control(titulo).expect("o título").bounds();
    assert!(
        (b.x - 67.2).abs() < 0.01 && (b.y - 33.6).abs() < 0.01,
        "a caixa do layout, com a margem: {b:?}"
    );
    assert_eq!(
        ui.get_prop(titulo, "font_size").ok().and_then(|v| v.to_f32().ok()),
        Some(44.0),
        "os 44 pt do mestre"
    );
    // A caixa de um jeito só vai sem as marcas, centralizada, em negrito e branca.
    let meta = da_classe(ui, lidos[0], "Label")[1];
    let l = ui.get::<aylis::controls::Label>(meta).expect("o texto da caixa");
    assert!(!l.markup && l.bold, "sem as marcas, em negrito");
    assert_eq!(l.h_align, aylis::core::TextAlign::Center, "o algn=ctr do parágrafo");
    assert_eq!(l.color, Some(aylis::core::Color::rgba(255, 255, 255, 255)));
    let slide = ui.control(lidos[0]).expect("o slide");
    let (largura, escala) = (slide.bounds().width, slide.inner_size().width);
    assert!(largura > 100.0, "o slide com largura: {largura}");
    assert!((escala - 960.0).abs() < 0.5, "o slide desenhado em 960 pt: {escala}");
    assert!(
        (slide.bounds().height - largura * 540.0 / 960.0).abs() < 1.0,
        "a proporção 16:9"
    );
    let janela = FrmPrincipal::components(ui).expect("principal").form.id;
    assert_eq!(ui.focused(janela), Some(v.sbxSlidesOffice.id), "o foco nos slides");

    // As teclas rolam: o End vai ao fim (o segundo slide), o Home volta, a seta anda um pouco.
    tecla(ui, Key::End);
    let fim = v.sbxSlidesOffice.scroll_position(ui);
    assert!(fim > 0.0, "o End rola até o fim: {fim}");
    tecla(ui, Key::Home);
    assert_eq!(v.sbxSlidesOffice.scroll_position(ui), 0.0, "o Home volta ao começo");
    tecla(ui, Key::Down);
    assert!(v.sbxSlidesOffice.scroll_position(ui) > 0.0, "a seta para baixo rola");
    tecla(ui, Key::Char('a'));
    assert_eq!(c.memMensagem.text(ui), "", "a letra não chega ao campo do chat");

    // Nada vai ao programa do sistema só por abrir; o "Abrir" entrega a cópia com a marca.
    deixar_andar(ui);
    assert!(abertos.arquivos.borrow().is_empty(), "nada no programa do sistema");
    assert!(visualizador_pdf::aberto(ui).is_none());
    let copia = s.copia(&o.slides, "apresentacao.pptx");
    copia_com_a_marca(&copia, &o.slides);
    assert!(v.btnAbrirOffice.visible(ui));
    clicar(ui, v.btnAbrirOffice.id);
    assert_eq!(*abertos.arquivos.borrow(), [copia.display().to_string()]);

    // O Esc fecha.
    tecla(ui, Key::Escape);
    assert!(esperar(ui, |ui| visualizador::aberto(ui).is_none()), "o Esc fecha");

    // O que não é uma apresentação, com o nome `.pptx`: o texto do web, com o "Abrir".
    let cache =
        s.rt.block_on(s.nucleo.downloads().baixar(&o.estragada.identificador))
            .expect("no cache");
    visualizador::abrir(ui, &s.nucleo, cache, "falsa.pptx", "falsa.pptx".to_owned(), None).expect("abre");
    let v = esperar_o_documento(ui, "falsa.pptx");
    assert_eq!(v.lblEstadoOffice.text(ui), NAO_ABRIU);
    assert!(!v.sbxSlidesOffice.visible(ui) && !v.docOffice.visible(ui));
    assert!(v.btnAbrirOffice.visible(ui), "o programa do sistema pode ler");
    assert!(dialogos::aberto(ui).is_none(), "sem aviso");
}

#[test]
fn o_estragado_mostra_o_texto_do_web() {
    let s = Cenario::montar();
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let o = &s.servidor.originais;

    // O estragado: o texto do web, sem o documento; o "Abrir" fica, com a cópia.
    let abrir = abrir_da_linha(ui, &c, 3, "estragada.xlsx");
    clicar(ui, abrir);
    let v = esperar_o_documento(ui, "estragada.xlsx");
    assert_eq!(v.lblEstadoOffice.text(ui), NAO_ABRIU);
    assert!(v.lytEstadoOffice.visible(ui) && !v.docOffice.visible(ui));
    assert!(lido(ui, &v).1.is_some(), "o DocViewer não leu");
    assert!(v.btnAbrirOffice.visible(ui), "o programa do sistema pode ler");
    let janela = FrmPrincipal::components(ui).expect("principal").form.id;
    assert_eq!(ui.focused(janela), Some(v.btnFecharOffice.id), "o foco no Fechar");
    let copia = s.copia(&o.estragada, "estragada.xlsx");
    copia_com_a_marca(&copia, &o.estragada);

    // O programa do sistema que não abre: o aviso com o texto do web.
    abertos.recusar.set(true);
    clicar(ui, v.btnAbrirOffice.id);
    let d = aviso(ui);
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível abrir");
    assert_eq!(d.lblMensagem.text(ui), NAO_ABRIU);
    assert!(abertos.arquivos.borrow().is_empty(), "o sistema recusou");
    assert!(!s.baixar.exists(), "nada na pasta do Baixar");

    // O que saiu do cache (ou nunca entrou): o mesmo texto, sem o "Abrir" (não há cópia) e, sem
    // quem baixe, sem o "Baixar".
    let cache = s.nucleo.downloads().cache().expect("o cache").pasta().to_path_buf();
    let anterior = v.form.id;
    visualizador::abrir(
        ui,
        &s.nucleo,
        cache.join("f".repeat(64)),
        "sumiu.docx",
        "sumiu.docx".to_owned(),
        None,
    )
    .expect("abre");
    assert!(!ui.contains(anterior), "o novo no lugar do anterior");
    let v = esperar_o_documento(ui, "sumiu.docx");
    assert_eq!(v.lblEstadoOffice.text(ui), NAO_ABRIU);
    assert!(!v.docOffice.visible(ui), "sem o documento");
    assert!(!v.btnAbrirOffice.visible(ui), "sem cópia, sem o Abrir");
    assert!(!v.btnBaixarOffice.visible(ui), "sem quem baixe, sem o Baixar");
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do visualizador do Office com a planilha e com o texto, sobre o chat, desenhadas pelo
/// renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual com o
/// web, 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test visualizador_office fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_visualizador_do_office() {
    let s = Cenario::montar();
    let mut h = conversa::app_com(s.nucleo.clone()).expect("o app abre").headless();
    instalar_o_programa(&mut h.ui);
    let c = abrir_o_chat(&mut h.ui, &s.nucleo);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for (i, nome, foto) in [
        (0, "vendas.xlsx", "visualizador-office-planilha.png"),
        (1, "ata.docx", "visualizador-office-texto.png"),
        (2, "apresentacao.pptx", "visualizador-office-slides.png"),
    ] {
        let abrir = abrir_da_linha(&mut h.ui, &c, i, nome);
        clicar(&mut h.ui, abrir);
        let v = esperar_o_documento(&mut h.ui, nome);
        assert!(
            v.docOffice.visible(&h.ui) || v.sbxSlidesOffice.visible(&h.ui),
            "{nome} à mostra"
        );
        for _ in 0..10 {
            let _ = h.render_png();
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(10));
        }
        h.advance(0.5);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(foto), png).expect("a foto gravada");
        visualizador::fechar(&mut h.ui);
    }
}

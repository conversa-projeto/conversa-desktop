//! O tipo de conteúdo de um arquivo que a pessoa anexa (TODO 4.4, FC-402, ANX-03; ≈ K `core/model`
//! `tipoPorMime` do `Chat.kt` e W `stores/chat.ts`): imagem → 2, áudio → 4, a gravação do
//! microfone → 5 e o resto → 3, inclusive o vídeo, que vai como arquivo com uma extensão que os
//! outros reconhecem (doc 01 §8.1: o servidor não tem tipo de vídeo; o web, o Kotlin e o servidor
//! contam como vídeo o conteúdo 3 com a extensão de [`EXTENSOES_DE_VIDEO`]).
//!
//! O web e o Kotlin decidem só pelo MIME, que no Windows sai da extensão do nome. Aqui o conteúdo
//! decide primeiro: a assinatura do começo do arquivo (os "números mágicos") diz o formato. Uma
//! foto chamada `foto.txt` vai como imagem, um vídeo `filme.bin` vai como arquivo com a extensão
//! `mp4`, e um PDF chamado `musica.mp3`, como arquivo `pdf`. O nome do arquivo nunca muda: só a
//! extensão do `PUT /anexo`, que é o que quem recebe lê. Sem assinatura conhecida, vale o MIME da
//! extensão, e aí só para o áudio (os tocadores aceitam formatos que a assinatura daqui não conhece,
//! como o WMA): a imagem sem assinatura não abriria em quem recebe e vai como arquivo, o SVG
//! inclusive (é texto, pode levar *script*, e o desktop e o Android não o mostram).

use crate::mensagem::TipoConteudo;
use crate::permissoes::EXTENSOES_DE_VIDEO;

/// Quantos bytes do começo do arquivo a [`classificar_arquivo`] lê (o resto não importa): o
/// bastante para as trilhas do WebM e do MP4 com o `moov` na frente.
pub const TAMANHO_DA_CABECA: usize = 64 * 1024;

/// O máximo da coluna `extensao` do servidor (`varchar(10)`, doc 01 §8.1).
pub const LIMITE_DA_EXTENSAO: usize = 10;

/// O MIME de quem não se sabe o que é.
pub const MIME_GENERICO: &str = "application/octet-stream";

/// O que o envio manda de um arquivo: o tipo do conteúdo, a extensão do `PUT /anexo` e o MIME.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TipoDoArquivo {
    pub tipo: TipoConteudo,
    /// Minúscula, sem o ponto, com até [`LIMITE_DA_EXTENSAO`] caracteres; vazia: sem extensão (o
    /// `PUT /anexo` não a manda).
    pub extensao: String,
    /// O MIME do conteúdo (o `Content-Type` do envio passa antes pelo [`mime_do_envio`]).
    pub mime: &'static str,
}

impl TipoDoArquivo {
    /// Quem recebe mostra como vídeo: o arquivo (3) com a extensão de vídeo.
    pub fn eh_video(&self) -> bool {
        self.tipo == TipoConteudo::Arquivo && EXTENSOES_DE_VIDEO.contains(&self.extensao.as_str())
    }
}

/// O tipo do arquivo `nome` pelo começo dele (`cabeca`, até [`TAMANHO_DA_CABECA`] bytes) e, sem
/// assinatura conhecida, pela extensão. A gravação do microfone (`gravacao`) é sempre 5.
pub fn classificar_arquivo(nome: &str, cabeca: &[u8], gravacao: bool) -> TipoDoArquivo {
    let do_nome = extensao_do_nome(nome);
    let Some(formato) = formato_pela_assinatura(cabeca, &do_nome) else {
        let mime = mime_pela_extensao(&do_nome).unwrap_or(MIME_GENERICO);
        let tipo = if gravacao {
            TipoConteudo::GravacaoAudio
        } else if mime.starts_with("audio/") {
            TipoConteudo::Audio
        } else {
            TipoConteudo::Arquivo
        };
        return TipoDoArquivo {
            tipo,
            extensao: do_nome,
            mime,
        };
    };
    let (extensao, mime) = formato.extensao_e_mime(do_nome);
    let tipo = match (gravacao, formato.categoria) {
        (true, _) => TipoConteudo::GravacaoAudio,
        (false, Categoria::Imagem) => TipoConteudo::Imagem,
        (false, Categoria::Audio) => TipoConteudo::Audio,
        (false, Categoria::Video | Categoria::Outro) => TipoConteudo::Arquivo,
    };
    TipoDoArquivo { tipo, extensao, mime }
}

/// A extensão do nome como o `PUT /anexo` a leva (≈ K `extensaoDe`): a do nome do arquivo, sem a
/// pasta, depois do último ponto, minúscula e com até [`LIMITE_DA_EXTENSAO`] caracteres.
pub fn extensao_do_nome(nome: &str) -> String {
    let arquivo = nome.rsplit(['/', '\\']).next().unwrap_or(nome).trim();
    arquivo
        .rsplit_once('.')
        .map(|(_, extensao)| {
            extensao
                .trim()
                .to_lowercase()
                .chars()
                .take(LIMITE_DA_EXTENSAO)
                .collect()
        })
        .unwrap_or_default()
}

/// O `Content-Type` do envio ao armazenamento: o MIME do arquivo, menos o do que o navegador
/// executa (HTML, SVG, XML, *script*), que vai como [`MIME_GENERICO`]. A URL assinada abre direto
/// do armazenamento, e um HTML com o MIME dele rodaria lá.
pub fn mime_do_envio(mime: &str) -> &str {
    const ATIVOS: [&str; 7] = [
        "text/html",
        "application/xhtml+xml",
        "image/svg+xml",
        "text/xml",
        "application/xml",
        "text/javascript",
        "application/javascript",
    ];
    if ATIVOS.contains(&mime) { MIME_GENERICO } else { mime }
}

/// O MIME pela extensão (minúscula, sem o ponto), como o navegador o dá ao web; `None`: extensão
/// desconhecida.
pub fn mime_pela_extensao(extensao: &str) -> Option<&'static str> {
    Some(match extensao {
        "png" | "apng" => "image/png",
        "jpg" | "jpeg" | "jpe" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" | "dib" => "image/bmp",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "tif" | "tiff" => "image/tiff",
        "heic" | "heif" => "image/heic",
        "mp3" => "audio/mpeg",
        "wav" | "wave" => "audio/wav",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "m4a" | "m4b" | "m4p" => "audio/mp4",
        "aac" => "audio/aac",
        "flac" => "audio/flac",
        "weba" => "audio/webm",
        "wma" => "audio/x-ms-wma",
        "amr" => "audio/amr",
        "mid" | "midi" => "audio/midi",
        "aif" | "aiff" | "aifc" => "audio/aiff",
        "mka" => "audio/x-matroska",
        "3ga" => "audio/3gpp",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "wmv" => "video/x-ms-wmv",
        "3gp" => "video/3gpp",
        "3g2" => "video/3gpp2",
        "mpg" | "mpeg" => "video/mpeg",
        "ogv" => "video/ogg",
        "pdf" => "application/pdf",
        "txt" | "log" => "text/plain",
        "csv" => "text/csv",
        "htm" | "html" => "text/html",
        "xml" => "application/xml",
        "json" => "application/json",
        "zip" => "application/zip",
        "rar" => "application/vnd.rar",
        "7z" => "application/x-7z-compressed",
        "gz" | "tgz" => "application/gzip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "odt" => "application/vnd.oasis.opendocument.text",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        "odp" => "application/vnd.oasis.opendocument.presentation",
        "rtf" => "application/rtf",
        _ => return None,
    })
}

/// A extensão diz imagem, áudio ou vídeo.
fn eh_extensao_de_midia(extensao: &str) -> bool {
    mime_pela_extensao(extensao)
        .is_some_and(|m| m.starts_with("image/") || m.starts_with("audio/") || m.starts_with("video/"))
}

fn eh_extensao_de_audio(extensao: &str) -> bool {
    mime_pela_extensao(extensao).is_some_and(|m| m.starts_with("audio/"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Categoria {
    Imagem,
    Audio,
    Video,
    Outro,
}

/// Um formato que a assinatura reconhece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Formato {
    categoria: Categoria,
    /// As extensões do formato; a primeira vai quando o nome tem outra.
    extensoes: &'static [&'static str],
    mime: &'static str,
    /// Um contêiner de vários formatos de documento (o ZIP do `docx`, o OLE do `doc`): a extensão
    /// do nome diz qual, e fica, se não for a de uma mídia.
    conteiner: bool,
}

impl Formato {
    const fn de(categoria: Categoria, extensoes: &'static [&'static str], mime: &'static str) -> Self {
        Self {
            categoria,
            extensoes,
            mime,
            conteiner: false,
        }
    }

    const fn conteiner(extensoes: &'static [&'static str], mime: &'static str) -> Self {
        Self {
            categoria: Categoria::Outro,
            extensoes,
            mime,
            conteiner: true,
        }
    }

    /// A extensão do envio e o MIME: a do nome se for deste formato (`jpeg` fica `jpeg`); a do
    /// contêiner, se não for de mídia (`docx`); senão a primeira do formato (o vídeo `filme.bin`
    /// vai `mp4`, o PDF `musica.mp3` vai `pdf`).
    fn extensao_e_mime(&self, do_nome: String) -> (String, &'static str) {
        let canonica = || self.extensoes.first().map_or_else(String::new, |e| (*e).to_owned());
        if self.extensoes.contains(&do_nome.as_str()) {
            return (do_nome, self.mime);
        }
        if self.conteiner && !do_nome.is_empty() && !eh_extensao_de_midia(&do_nome) {
            let mime = mime_pela_extensao(&do_nome).unwrap_or(self.mime);
            return (do_nome, mime);
        }
        (canonica(), self.mime)
    }
}

const PNG: Formato = Formato::de(Categoria::Imagem, &["png", "apng"], "image/png");
const JPEG: Formato = Formato::de(Categoria::Imagem, &["jpg", "jpeg", "jpe", "jfif"], "image/jpeg");
const GIF: Formato = Formato::de(Categoria::Imagem, &["gif"], "image/gif");
const WEBP: Formato = Formato::de(Categoria::Imagem, &["webp"], "image/webp");
const BMP: Formato = Formato::de(Categoria::Imagem, &["bmp", "dib"], "image/bmp");
const ICO: Formato = Formato::de(Categoria::Imagem, &["ico"], "image/x-icon");
const AVIF: Formato = Formato::de(Categoria::Imagem, &["avif"], "image/avif");
/// O HEIC do iPhone e o TIFF: imagens que quase nenhum lado mostra, vão como arquivo.
const HEIF: Formato = Formato::de(Categoria::Outro, &["heic", "heif"], "image/heic");
const TIFF: Formato = Formato::de(Categoria::Outro, &["tif", "tiff"], "image/tiff");

const MP3: Formato = Formato::de(Categoria::Audio, &["mp3"], "audio/mpeg");
const AAC: Formato = Formato::de(Categoria::Audio, &["aac"], "audio/aac");
const FLAC: Formato = Formato::de(Categoria::Audio, &["flac"], "audio/flac");
const WAV: Formato = Formato::de(Categoria::Audio, &["wav", "wave"], "audio/wav");
const AIFF: Formato = Formato::de(Categoria::Audio, &["aiff", "aif", "aifc"], "audio/aiff");
const AMR: Formato = Formato::de(Categoria::Audio, &["amr"], "audio/amr");
const MIDI: Formato = Formato::de(Categoria::Audio, &["mid", "midi"], "audio/midi");
const M4A: Formato = Formato::de(Categoria::Audio, &["m4a", "m4b", "m4p"], "audio/mp4");
const OGG_AUDIO: Formato = Formato::de(Categoria::Audio, &["ogg", "oga", "opus"], "audio/ogg");
const WEBM_AUDIO: Formato = Formato::de(Categoria::Audio, &["webm", "weba"], "audio/webm");
const MKA: Formato = Formato::de(Categoria::Audio, &["mka"], "audio/x-matroska");
const TRES_GP_AUDIO: Formato = Formato::de(Categoria::Audio, &["3ga", "3gp"], "audio/3gpp");

// O vídeo com as extensões que quem recebe reconhece primeiro (`EXTENSOES_DE_VIDEO`).
const MP4: Formato = Formato::de(Categoria::Video, &["mp4", "m4v"], "video/mp4");
const MOV: Formato = Formato::de(Categoria::Video, &["mov"], "video/quicktime");
const WEBM: Formato = Formato::de(Categoria::Video, &["webm"], "video/webm");
const MKV: Formato = Formato::de(Categoria::Video, &["mkv"], "video/x-matroska");
const OGG_VIDEO: Formato = Formato::de(Categoria::Video, &["ogg"], "video/ogg");
const AVI: Formato = Formato::de(Categoria::Video, &["avi"], "video/x-msvideo");
const TRES_GP: Formato = Formato::de(Categoria::Video, &["3gp", "3g2"], "video/3gpp");
const MPEG: Formato = Formato::de(Categoria::Video, &["mpg", "mpeg"], "video/mpeg");

const PDF: Formato = Formato::de(Categoria::Outro, &["pdf"], "application/pdf");
const RAR: Formato = Formato::de(Categoria::Outro, &["rar"], "application/vnd.rar");
const SETE_Z: Formato = Formato::de(Categoria::Outro, &["7z"], "application/x-7z-compressed");
const GZIP: Formato = Formato::de(Categoria::Outro, &["gz", "tgz"], "application/gzip");
const ZIP: Formato = Formato::conteiner(&["zip"], "application/zip");
const OLE: Formato = Formato::conteiner(&["doc"], "application/x-ole-storage");

/// O formato pelo começo do arquivo; `do_nome` (a extensão do nome) só desempata o contêiner que
/// pode ser áudio ou vídeo e não diz qual nos primeiros bytes (o MP4 com o `moov` no fim).
fn formato_pela_assinatura(cabeca: &[u8], do_nome: &str) -> Option<Formato> {
    // As etiquetas ID3 vêm antes do áudio (MP3, às vezes AAC ou FLAC). Em laço, não recursão: um
    // arquivo feito de etiquetas vazias não estoura a pilha.
    let mut c = cabeca;
    let mut id3 = false;
    while c.len() >= 10 && c.starts_with(b"ID3") {
        id3 = true;
        let tamanho = c[6..10]
            .iter()
            .fold(0usize, |soma, b| (soma << 7) | usize::from(b & 0x7F));
        let rodape = if c[5] & 0x10 != 0 { 10 } else { 0 };
        match c.get(10 + tamanho + rodape..) {
            Some(resto) => c = resto,
            None => return Some(MP3),
        }
    }
    if id3 {
        return Some(match formato_sem_id3(c, do_nome) {
            Some(formato) if formato.categoria == Categoria::Audio => formato,
            _ => MP3,
        });
    }
    formato_sem_id3(c, do_nome)
}

fn formato_sem_id3(c: &[u8], do_nome: &str) -> Option<Formato> {
    let em = |inicio: usize, assinatura: &[u8]| c.get(inicio..inicio + assinatura.len()) == Some(assinatura);
    if c.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(PNG);
    }
    if c.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(JPEG);
    }
    if c.starts_with(b"GIF87a") || c.starts_with(b"GIF89a") {
        return Some(GIF);
    }
    if c.starts_with(b"RIFF") {
        if em(8, b"WEBP") {
            return Some(WEBP);
        }
        if em(8, b"WAVE") {
            return Some(WAV);
        }
        if em(8, b"AVI ") {
            return Some(AVI);
        }
        return None;
    }
    if c.starts_with(b"FORM") && (em(8, b"AIFF") || em(8, b"AIFC")) {
        return Some(AIFF);
    }
    if eh_bmp(c) {
        return Some(BMP);
    }
    if eh_ico(c) {
        return Some(ICO);
    }
    if em(4, b"ftyp") {
        return iso_bmff(c, do_nome);
    }
    if c.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Some(matroska(c, do_nome));
    }
    if c.starts_with(b"OggS") {
        return Some(ogg(c, do_nome));
    }
    if c.starts_with(b"fLaC") {
        return Some(FLAC);
    }
    if c.starts_with(b"#!AMR") {
        return Some(AMR);
    }
    if c.starts_with(b"MThd") {
        return Some(MIDI);
    }
    if c.starts_with(b"%PDF-") {
        return Some(PDF);
    }
    if c.starts_with(b"PK\x03\x04") || c.starts_with(b"PK\x05\x06") || c.starts_with(b"PK\x07\x08") {
        return Some(ZIP);
    }
    if c.starts_with(b"Rar!\x1a\x07") {
        return Some(RAR);
    }
    if c.starts_with(&[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C]) {
        return Some(SETE_Z);
    }
    if c.starts_with(&[0x1F, 0x8B, 0x08]) {
        return Some(GZIP);
    }
    if c.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return Some(OLE);
    }
    if c.starts_with(b"II*\0") || c.starts_with(b"MM\0*") {
        return Some(TIFF);
    }
    if c.starts_with(&[0, 0, 1, 0xBA]) || c.starts_with(&[0, 0, 1, 0xB3]) {
        return Some(MPEG);
    }
    if eh_adts(c) {
        return Some(AAC);
    }
    if eh_quadro_mp3(c) {
        return Some(MP3);
    }
    None
}

/// "BM" é pouco (um texto pode começar assim): confere o tamanho do cabeçalho DIB.
fn eh_bmp(c: &[u8]) -> bool {
    c.starts_with(b"BM")
        && c.get(14..18).is_some_and(|dib| {
            [12, 40, 52, 56, 64, 108, 124].contains(&u32::from_le_bytes([dib[0], dib[1], dib[2], dib[3]]))
        })
}

/// O ICO: reservado 0, tipo 1, ao menos uma imagem, e o byte reservado da primeira entrada 0.
fn eh_ico(c: &[u8]) -> bool {
    c.len() >= 22 && c.starts_with(&[0, 0, 1, 0]) && u16::from_le_bytes([c[4], c[5]]) > 0 && c[9] == 0
}

/// O ADTS do AAC: a sincronia de 12 bits e a camada 00.
fn eh_adts(c: &[u8]) -> bool {
    c.len() >= 2 && c[0] == 0xFF && c[1] & 0xF6 == 0xF0
}

/// Um quadro de MPEG áudio sem ID3: a sincronia de 11 bits, versão e camada válidas, a taxa e a
/// frequência que existem.
fn eh_quadro_mp3(c: &[u8]) -> bool {
    c.len() >= 3
        && c[0] == 0xFF
        && c[1] & 0xE0 == 0xE0
        && (c[1] >> 3) & 0b11 != 0b01
        && (c[1] >> 1) & 0b11 != 0
        && c[2] >> 4 != 0xF
        && (c[2] >> 2) & 0b11 != 0b11
}

/// A família do MP4 (ISO BMFF): a marca principal, e no genérico as trilhas (`hdlr` `vide` ou
/// `soun`), ou a extensão do nome.
fn iso_bmff(c: &[u8], do_nome: &str) -> Option<Formato> {
    let marca = c.get(8..12)?;
    let tamanho = c
        .get(0..4)
        .map_or(0, |t| u32::from_be_bytes([t[0], t[1], t[2], t[3]]) as usize)
        .min(c.len());
    let compativeis = c.get(16..tamanho).unwrap_or_default();
    let compativel = |m: &[u8; 4]| compativeis.as_chunks::<4>().0.iter().any(|c| c == m);
    match marca {
        b"avif" | b"avis" => Some(AVIF),
        b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1" => {
            Some(if compativel(b"avif") { AVIF } else { HEIF })
        }
        b"M4A " | b"M4B " | b"M4P " | b"F4A " | b"F4B " => Some(M4A),
        b"qt  " => Some(MOV),
        _ => {
            let (video, som) = trilhas_mp4(c);
            let audio = (som && !video) || (!video && !som && eh_extensao_de_audio(do_nome));
            let tres_gp = marca.starts_with(b"3gp") || marca.starts_with(b"3g2");
            Some(match (tres_gp, audio) {
                (true, true) => TRES_GP_AUDIO,
                (true, false) => TRES_GP,
                (false, true) => M4A,
                (false, false) => MP4,
            })
        }
    }
}

/// As trilhas do MP4 que aparecem na cabeça: (vídeo, som).
fn trilhas_mp4(c: &[u8]) -> (bool, bool) {
    let mut video = false;
    let mut som = false;
    for (i, janela) in c.windows(4).enumerate() {
        if janela == b"hdlr" {
            match c.get(i + 12..i + 16) {
                Some(b"vide") => video = true,
                Some(b"soun") => som = true,
                _ => {}
            }
        }
    }
    (video, som)
}

/// O Matroska e o WebM: o `DocType` diz qual, e os `CodecID` das trilhas (`V_…`, `A_…`) dizem se é
/// vídeo ou só áudio.
fn matroska(c: &[u8], do_nome: &str) -> Formato {
    let webm = contem(c, b"\x42\x82\x84webm");
    let codec = |tipo: u8| {
        c.windows(4)
            .any(|j| j[0] == 0x86 && j[1] & 0x80 != 0 && j[2] == tipo && j[3] == b'_')
    };
    let video = codec(b'V');
    let audio = !video && (codec(b'A') || eh_extensao_de_audio(do_nome));
    match (webm, audio) {
        (true, true) => WEBM_AUDIO,
        (true, false) => WEBM,
        (false, true) => MKA,
        (false, false) => MKV,
    }
}

/// O Ogg: o primeiro pacote diz o codec (Theora é vídeo; Vorbis, Opus, Speex e FLAC, áudio); sem
/// codec conhecido, áudio, menos com a extensão de vídeo (`ogv`).
fn ogg(c: &[u8], do_nome: &str) -> Formato {
    if contem(c, b"\x80theora") {
        return OGG_VIDEO;
    }
    let audio = [&b"OpusHead"[..], b"\x01vorbis", b"Speex   ", b"\x7fFLAC"]
        .iter()
        .any(|codec| contem(c, codec));
    if !audio && mime_pela_extensao(do_nome).is_some_and(|m| m.starts_with("video/")) {
        return OGG_VIDEO;
    }
    OGG_AUDIO
}

fn contem(c: &[u8], trecho: &[u8]) -> bool {
    c.windows(trecho.len()).any(|j| j == trecho)
}

/// O tamanho legível de um arquivo ("1.5 MB"), como o `formatarTamanho` do web
/// (`utils/formatters.ts`) e do Kotlin: bytes até 1023, e depois KB, MB e GB com uma casa e o
/// ponto.
pub fn formatar_tamanho(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut valor = bytes as f64 / 1024.0;
    for unidade in ["KB", "MB"] {
        if valor < 1024.0 {
            return format!("{valor:.1} {unidade}");
        }
        valor /= 1024.0;
    }
    format!("{valor:.1} GB")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_tamanho_legivel_e_o_do_web() {
        assert_eq!(formatar_tamanho(0), "0 B");
        assert_eq!(formatar_tamanho(1023), "1023 B");
        assert_eq!(formatar_tamanho(1024), "1.0 KB");
        assert_eq!(formatar_tamanho(1536), "1.5 KB");
        assert_eq!(formatar_tamanho(1024 * 1024 - 1), "1024.0 KB");
        assert_eq!(formatar_tamanho(5 * 1024 * 1024 + 300 * 1024), "5.3 MB");
        assert_eq!(formatar_tamanho(1024 * 1024 * 1024), "1.0 GB");
        assert_eq!(formatar_tamanho(3 * 1024 * 1024 * 1024 * 1024), "3072.0 GB");
    }

    /// Um arquivo que começa por `inicio`, com zeros até 64 bytes.
    fn com(inicio: &[u8]) -> Vec<u8> {
        let mut bytes = inicio.to_vec();
        bytes.resize(bytes.len().max(64), 0);
        bytes
    }

    fn tipo(nome: &str, cabeca: &[u8]) -> (TipoConteudo, String) {
        let t = classificar_arquivo(nome, cabeca, false);
        (t.tipo, t.extensao)
    }

    fn ftyp(marca: &[u8; 4], resto: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0, 0, 0, 0x18];
        bytes.extend_from_slice(b"ftyp");
        bytes.extend_from_slice(marca);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        bytes.extend_from_slice(b"isomiso2");
        bytes.extend_from_slice(resto);
        com(&bytes)
    }

    /// Um `hdlr` de trilha (`vide` ou `soun`), como no `moov` de um MP4 com o *faststart*.
    fn hdlr(tipo: &[u8; 4]) -> Vec<u8> {
        let mut bytes = vec![0, 0, 0, 0x21];
        bytes.extend_from_slice(b"hdlr");
        bytes.extend_from_slice(&[0; 8]);
        bytes.extend_from_slice(tipo);
        bytes.extend_from_slice(&[0; 13]);
        bytes
    }

    fn png() -> Vec<u8> {
        com(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
    }

    fn pdf() -> Vec<u8> {
        com(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
    }

    #[test]
    fn as_imagens_pela_assinatura_vao_como_imagem() {
        let mut bmp = com(b"BM");
        bmp[14] = 40;
        let ico = com(&[0, 0, 1, 0, 1, 0, 16, 16, 0, 0]);
        let casos: [(&str, Vec<u8>, &str); 7] = [
            ("a.png", png(), "png"),
            (
                "a.jpg",
                com(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10, b'J', b'F', b'I', b'F']),
                "jpg",
            ),
            ("a.gif", com(b"GIF89a"), "gif"),
            ("a.webp", com(b"RIFF\x24\0\0\0WEBPVP8 "), "webp"),
            ("a.bmp", bmp, "bmp"),
            ("a.ico", ico, "ico"),
            ("a.avif", ftyp(b"avif", &[]), "avif"),
        ];
        for (nome, cabeca, extensao) in casos {
            let t = classificar_arquivo(nome, &cabeca, false);
            assert_eq!(
                (t.tipo, t.extensao.as_str()),
                (TipoConteudo::Imagem, extensao),
                "{nome}"
            );
            assert!(t.mime.starts_with("image/"), "{nome}: {}", t.mime);
        }
    }

    #[test]
    fn os_audios_pela_assinatura_vao_como_audio() {
        let mut id3 = b"ID3\x04\0\0\0\0\0\x05".to_vec();
        id3.extend_from_slice(&[0; 5]);
        id3.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x64]);
        let casos: [(&str, Vec<u8>, &str); 13] = [
            ("a.mp3", com(&id3), "mp3"),
            ("b.mp3", com(&[0xFF, 0xFB, 0x90, 0x64]), "mp3"),
            ("a.aac", com(&[0xFF, 0xF1, 0x50, 0x80]), "aac"),
            ("a.flac", com(b"fLaC\0\0\0\x22"), "flac"),
            ("a.wav", com(b"RIFF\x24\0\0\0WAVEfmt "), "wav"),
            ("a.aiff", com(b"FORM\0\0\0\0AIFFCOMM"), "aiff"),
            ("a.amr", com(b"#!AMR\n"), "amr"),
            ("a.mid", com(b"MThd\0\0\0\x06"), "mid"),
            ("a.m4a", ftyp(b"M4A ", &[]), "m4a"),
            (
                "a.opus",
                com(b"OggS\0\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x13OpusHead"),
                "opus",
            ),
            (
                "a.ogg",
                com(b"OggS\0\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x1e\x01vorbis"),
                "ogg",
            ),
            ("a.webm", com(b"\x1a\x45\xdf\xa3\x42\x82\x84webm\x86\x86A_OPUS"), "webm"),
            ("a.mp4", ftyp(b"isom", &hdlr(b"soun")), "m4a"),
        ];
        for (nome, cabeca, extensao) in casos {
            let t = classificar_arquivo(nome, &cabeca, false);
            assert_eq!((t.tipo, t.extensao.as_str()), (TipoConteudo::Audio, extensao), "{nome}");
            assert!(t.mime.starts_with("audio/"), "{nome}: {}", t.mime);
        }
    }

    #[test]
    fn a_gravacao_do_microfone_e_sempre_cinco() {
        let ogg = com(b"OggS\0\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x13OpusHead");
        let t = classificar_arquivo("gravacao.ogg", &ogg, true);
        assert_eq!(
            (t.tipo, t.extensao.as_str(), t.mime),
            (TipoConteudo::GravacaoAudio, "ogg", "audio/ogg")
        );
        // Sem assinatura conhecida também: quem grava é o app.
        assert_eq!(
            classificar_arquivo("gravacao.wav", &[], true).tipo,
            TipoConteudo::GravacaoAudio
        );
    }

    #[test]
    fn o_video_vai_como_arquivo_com_a_extensao_de_video() {
        let casos: [(&str, Vec<u8>, &str); 6] = [
            ("a.mp4", ftyp(b"isom", &hdlr(b"vide")), "mp4"),
            ("a.m4v", ftyp(b"mp42", &[]), "m4v"),
            ("a.mov", ftyp(b"qt  ", &[]), "mov"),
            ("a.webm", com(b"\x1a\x45\xdf\xa3\x42\x82\x84webm\x86\x85V_VP9"), "webm"),
            (
                "a.mkv",
                com(b"\x1a\x45\xdf\xa3\x42\x82\x88matroska\x86\x8fV_MPEG4/ISO/AVC"),
                "mkv",
            ),
            (
                "a.ogv",
                com(b"OggS\0\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x2a\x80theora"),
                "ogg",
            ),
        ];
        for (nome, cabeca, extensao) in casos {
            let t = classificar_arquivo(nome, &cabeca, false);
            assert_eq!(
                (t.tipo, t.extensao.as_str()),
                (TipoConteudo::Arquivo, extensao),
                "{nome}"
            );
            assert!(t.eh_video(), "{nome}");
            assert!(t.mime.starts_with("video/"), "{nome}: {}", t.mime);
        }
        // O vídeo que quem recebe não toca vai como arquivo comum, com a extensão dele.
        let avi = classificar_arquivo("a.avi", &com(b"RIFF\x24\0\0\0AVI LIST"), false);
        assert_eq!(
            (avi.tipo, avi.extensao.as_str(), avi.eh_video()),
            (TipoConteudo::Arquivo, "avi", false)
        );
    }

    #[test]
    fn o_resto_vai_como_arquivo() {
        let docx = classificar_arquivo("relatorio.docx", &com(b"PK\x03\x04\x14\0\x06\0"), false);
        assert_eq!((docx.tipo, docx.extensao.as_str()), (TipoConteudo::Arquivo, "docx"));
        assert!(docx.mime.contains("wordprocessingml"), "{}", docx.mime);
        assert_eq!(tipo("a.pdf", &pdf()), (TipoConteudo::Arquivo, "pdf".into()));
        assert_eq!(
            tipo("a.zip", &com(b"PK\x03\x04")),
            (TipoConteudo::Arquivo, "zip".into())
        );
        assert_eq!(
            tipo("a.7z", &com(&[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C])),
            (TipoConteudo::Arquivo, "7z".into())
        );
        assert_eq!(
            tipo("a.rar", &com(b"Rar!\x1a\x07\x01\0")),
            (TipoConteudo::Arquivo, "rar".into())
        );
        assert_eq!(
            tipo("a.tar.gz", &com(&[0x1F, 0x8B, 0x08])),
            (TipoConteudo::Arquivo, "gz".into())
        );
        assert_eq!(
            tipo("a.xls", &com(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])),
            (TipoConteudo::Arquivo, "xls".into())
        );
        assert_eq!(
            tipo("notas.txt", b"lista de compras"),
            (TipoConteudo::Arquivo, "txt".into())
        );
        // O HEIC do iPhone e o TIFF são imagens que quase ninguém mostra: vão como arquivo.
        assert_eq!(
            tipo("IMG_1.HEIC", &ftyp(b"heic", &[])),
            (TipoConteudo::Arquivo, "heic".into())
        );
        assert_eq!(
            tipo("scan.tif", &com(b"II*\0\x08\0\0\0")),
            (TipoConteudo::Arquivo, "tif".into())
        );
    }

    #[test]
    fn arquivo_com_extensao_errada_vai_pelo_conteudo() {
        // A foto chamada .txt vai como imagem, com a extensão da imagem.
        let foto = classificar_arquivo("foto.txt", &png(), false);
        assert_eq!(
            (foto.tipo, foto.extensao.as_str(), foto.mime),
            (TipoConteudo::Imagem, "png", "image/png")
        );
        // O MP3 chamado .png vai como áudio.
        assert_eq!(
            tipo("musica.png", &com(b"ID3\x03\0\0\0\0\0\0")),
            (TipoConteudo::Audio, "mp3".into())
        );
        // O vídeo sem extensão de vídeo vai com a de vídeo: quem recebe mostra o tocador.
        let filme = classificar_arquivo("filme.bin", &ftyp(b"isom", &hdlr(b"vide")), false);
        assert_eq!((filme.tipo, filme.extensao.as_str()), (TipoConteudo::Arquivo, "mp4"));
        assert!(filme.eh_video());
        // O PDF chamado .mp3 não vai como áudio (o tocador de quem recebe não abriria).
        assert_eq!(tipo("musica.mp3", &pdf()), (TipoConteudo::Arquivo, "pdf".into()));
        // O ZIP chamado .mp4 não passa por vídeo.
        let zip = classificar_arquivo("filme.mp4", &com(b"PK\x03\x04"), false);
        assert_eq!(
            (zip.tipo, zip.extensao.as_str(), zip.eh_video()),
            (TipoConteudo::Arquivo, "zip", false)
        );
        // A extensão .png com texto dentro não é imagem.
        assert_eq!(
            tipo("foto.png", b"isto nao e uma imagem"),
            (TipoConteudo::Arquivo, "png".into())
        );
        // A extensão em maiúsculas e a outra extensão do mesmo formato ficam.
        assert_eq!(
            tipo("FOTO.JPEG", &com(&[0xFF, 0xD8, 0xFF, 0xE1])),
            (TipoConteudo::Imagem, "jpeg".into())
        );
        // Sem extensão: a do formato.
        assert_eq!(tipo("relatorio", &pdf()), (TipoConteudo::Arquivo, "pdf".into()));
    }

    #[test]
    fn sem_assinatura_vale_a_extensao_so_para_o_audio() {
        let wma = classificar_arquivo("musica.wma", &com(&[0x30, 0x26, 0xB2, 0x75]), false);
        assert_eq!((wma.tipo, wma.mime), (TipoConteudo::Audio, "audio/x-ms-wma"));
        let mp4 = classificar_arquivo("video.mp4", &com(b"lixo"), false);
        assert_eq!((mp4.tipo, mp4.mime), (TipoConteudo::Arquivo, "video/mp4"));
        assert!(mp4.eh_video(), "a extensão de vídeo continua vídeo para quem recebe");
        // O SVG é texto: vai como arquivo, e o envio não o manda com o MIME dele.
        let svg = classificar_arquivo("desenho.svg", b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>", false);
        assert_eq!((svg.tipo, svg.mime), (TipoConteudo::Arquivo, "image/svg+xml"));
        assert_eq!(mime_do_envio(svg.mime), MIME_GENERICO);
        let vazio = classificar_arquivo("LEIAME", &[], false);
        assert_eq!(
            (vazio.tipo, vazio.extensao.as_str(), vazio.mime),
            (TipoConteudo::Arquivo, "", MIME_GENERICO)
        );
        // "BM" no começo de um texto não é bitmap.
        assert_eq!(
            tipo("carros.bmp", b"BMW e Audi: a comparacao completa"),
            (TipoConteudo::Arquivo, "bmp".into())
        );
    }

    #[test]
    fn o_mp4_sem_trilhas_na_cabeca_desempata_pela_extensao() {
        assert_eq!(tipo("a.m4a", &ftyp(b"isom", &[])), (TipoConteudo::Audio, "m4a".into()));
        assert_eq!(
            tipo("a.bin", &ftyp(b"isom", &[])),
            (TipoConteudo::Arquivo, "mp4".into())
        );
        // Com vídeo e som, é vídeo.
        let mut ambos = hdlr(b"soun");
        ambos.extend(hdlr(b"vide"));
        assert_eq!(
            tipo("a.m4a", &ftyp(b"isom", &ambos)),
            (TipoConteudo::Arquivo, "mp4".into())
        );
        // O 3GP de áudio do celular antigo.
        assert_eq!(
            tipo("a.3gp", &ftyp(b"3gp4", &hdlr(b"soun"))),
            (TipoConteudo::Audio, "3gp".into())
        );
        assert_eq!(
            tipo("a.3gp", &ftyp(b"3gp4", &hdlr(b"vide"))),
            (TipoConteudo::Arquivo, "3gp".into())
        );
    }

    #[test]
    fn as_etiquetas_id3_seguidas_nao_estouram_a_pilha() {
        let mut muitas = Vec::new();
        for _ in 0..6_000 {
            muitas.extend_from_slice(b"ID3\x03\0\0\0\0\0\0");
        }
        muitas.extend_from_slice(b"fLaC\0\0\0\x22");
        assert_eq!(tipo("a.flac", &muitas), (TipoConteudo::Audio, "flac".into()));
        // A etiqueta maior que a cabeça: MP3 (pelo conteúdo, não pela extensão).
        assert_eq!(
            tipo("a.bin", b"ID3\x04\0\0\x7f\x7f\x7f\x7f"),
            (TipoConteudo::Audio, "mp3".into())
        );
        // Depois do ID3, o que não é áudio não muda nada: MP3.
        assert_eq!(
            tipo("a.mp3", &com(b"ID3\x03\0\0\0\0\0\0%PDF-")),
            (TipoConteudo::Audio, "mp3".into())
        );
    }

    #[test]
    fn a_extensao_do_nome() {
        assert_eq!(extensao_do_nome("Foto.JPEG"), "jpeg");
        assert_eq!(extensao_do_nome("copia.tar.gz"), "gz");
        assert_eq!(extensao_do_nome("LEIAME"), "");
        assert_eq!(extensao_do_nome("arquivo."), "");
        assert_eq!(extensao_do_nome("x.abcdefghijklmn"), "abcdefghij");
        assert_eq!(extensao_do_nome("C:\\pasta.v2\\arquivo"), "");
        assert_eq!(extensao_do_nome("/home/a.b/c.Txt"), "txt");
        assert_eq!(extensao_do_nome(".bashrc"), "bashrc");
    }

    #[test]
    fn o_mime_do_envio_nunca_e_o_do_que_o_navegador_executa() {
        assert_eq!(mime_do_envio("text/html"), MIME_GENERICO);
        assert_eq!(mime_do_envio("application/xhtml+xml"), MIME_GENERICO);
        assert_eq!(mime_do_envio("image/svg+xml"), MIME_GENERICO);
        assert_eq!(mime_do_envio("application/javascript"), MIME_GENERICO);
        assert_eq!(mime_do_envio("image/png"), "image/png");
        assert_eq!(mime_do_envio("application/pdf"), "application/pdf");
        assert_eq!(
            classificar_arquivo("pagina.html", b"<!doctype html>", false).mime,
            "text/html"
        );
    }
}

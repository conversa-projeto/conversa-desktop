//! A `FonteOpus` (o contorno da IR-07, doc 09 §2; o protótipo P4, `ferramentas/prototipo-audio`):
//! o Opus num WebM/Matroska (o `audio-<ts>.webm` que o web grava) ou num Ogg, como `AudioSource`
//! do `aylis-media`. O symphonia (features `mkv` e `ogg`) separa os pacotes; a `unsafe-libopus`
//! (a libopus 1.3.1 traduzida para Rust, BSD-3) decodifica.
//!
//! O WebM que o `MediaRecorder` do navegador grava não traz a duração nem o índice (*Cues*), e o
//! demuxer do symphonia só busca para a frente sem ele. Por isso a duração sai da soma das amostras
//! de cada pacote (sem decodificar), e a busca reabre a leitura e pula pacotes inteiros até 80 ms
//! antes do alvo (o *pre-roll* da RFC 7845 §4.6), decodificando dali e descartando até o ponto exato.
//!
//! O resto (o MP3, o AAC/M4A do Android, o WAV, o Vorbis) é o `SymphoniaSource` do Aylis
//! ([`abrir_fonte`]).

use std::io::Cursor;
use std::sync::Arc;

use aylis_media::{AudioSource, SymphoniaSource};
use symphonia::core::codecs::CODEC_TYPE_OPUS;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use unsafe_libopus::{
    OpusDecoder, opus_decode_float, opus_decoder_create, opus_decoder_destroy, opus_packet_get_nb_samples,
};

/// O Opus decodifica sempre a 48 kHz aqui (a taxa da mistura do Aylis).
pub const TAXA: u32 = 48_000;
/// 120 ms a 48 kHz: o maior pacote Opus.
const MAX_AMOSTRAS: usize = 5_760;
/// 80 ms decodificados antes do ponto da busca, para o decodificador convergir.
const PRE_ROLL: u64 = 3_840;

/// As extensões em que o Opus vem (o WebM do Chromium, o Ogg do Firefox): estas tentam a
/// [`FonteOpus`] primeiro.
const DO_OPUS: [&str; 7] = ["webm", "weba", "mkv", "mka", "ogg", "oga", "opus"];

/// Abre o áudio `bytes` (da extensão `extensao`, sem o ponto) como fonte do `aylis-media`: o Opus
/// pela [`FonteOpus`] e o resto pelo `SymphoniaSource` do Aylis. A extensão só escolhe quem tenta
/// primeiro: o arquivo com o nome trocado (um Vorbis em `.ogg`, um Opus em `.bin`) abre pelo outro.
pub fn abrir_fonte(bytes: Vec<u8>, extensao: &str) -> Result<Box<dyn AudioSource>, String> {
    let extensao = extensao.trim_start_matches('.').to_ascii_lowercase();
    let opus_primeiro = extensao.is_empty() || DO_OPUS.contains(&extensao.as_str());
    let dica = (!extensao.is_empty()).then_some(extensao.as_str());
    let pelo_opus = |bytes: Vec<u8>| FonteOpus::abrir(bytes, &extensao).map(|f| Box::new(f) as Box<dyn AudioSource>);
    let pelo_aylis = |bytes: Vec<u8>| SymphoniaSource::open(bytes, dica).map(|f| Box::new(f) as Box<dyn AudioSource>);
    let juntar = |erro: String| move |outro: String| format!("{erro}; {outro}");
    if opus_primeiro {
        pelo_opus(bytes.clone()).or_else(|erro| pelo_aylis(bytes).map_err(juntar(erro)))
    } else {
        pelo_aylis(bytes.clone()).or_else(|erro| pelo_opus(bytes).map_err(juntar(erro)))
    }
}

/// Os pacotes Opus de uma trilha, na ordem.
struct Pacotes {
    formato: Box<dyn FormatReader>,
    trilha: u32,
}

/// O que o contêiner diz da trilha Opus.
struct Info {
    canais: u16,
    /// Amostras do começo a descartar (o *pre-skip* do `OpusHead`).
    pre_skip: u64,
}

impl Pacotes {
    fn abrir(bytes: &Arc<[u8]>, extensao: &str) -> Result<(Self, Info), String> {
        let fluxo = MediaSourceStream::new(Box::new(Cursor::new(Arc::clone(bytes))), Default::default());
        let mut dica = Hint::new();
        if !extensao.is_empty() {
            dica.with_extension(extensao);
        }
        let sondado = symphonia::default::get_probe()
            .format(&dica, fluxo, &FormatOptions::default(), &MetadataOptions::default())
            .map_err(|e| format!("formato não reconhecido: {e}"))?;
        let formato = sondado.format;
        let trilha = formato
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec == CODEC_TYPE_OPUS)
            .ok_or("nenhuma trilha Opus")?;
        let parametros = &trilha.codec_params;
        // O `OpusHead` (RFC 7845 §5.1; no WebM, o `CodecPrivate`; no Ogg, o primeiro pacote):
        // versão (8), canais (9), pre-skip (10–11, little-endian).
        let cabecalho = parametros
            .extra_data
            .as_ref()
            .filter(|d| d.len() >= 19 && d.starts_with(b"OpusHead"));
        let canais = match cabecalho {
            Some(h) => u16::from(h[9]),
            None => parametros
                .channels
                .map_or(1, |c| u16::try_from(c.count()).unwrap_or(u16::MAX)),
        };
        if canais != 1 && canais != 2 {
            return Err(format!(
                "{canais} canais (só mono e estéreo, sem a família de mapeamento 1)"
            ));
        }
        let pre_skip = cabecalho.map_or(u64::from(parametros.delay.unwrap_or(0)), |h| {
            u64::from(u16::from_le_bytes([h[10], h[11]]))
        });
        let trilha = trilha.id;
        Ok((Self { formato, trilha }, Info { canais, pre_skip }))
    }

    fn proximo(&mut self) -> Option<Vec<u8>> {
        loop {
            match self.formato.next_packet() {
                Ok(p) if p.track_id() == self.trilha => return Some(p.data.to_vec()),
                Ok(_) => continue,
                Err(_) => return None,
            }
        }
    }
}

/// Amostras (por canal, a 48 kHz) de um pacote Opus, pelo cabeçalho dele (RFC 6716 §3.1), sem
/// decodificar.
fn amostras_do_pacote(pacote: &[u8]) -> u64 {
    let Ok(tamanho) = i32::try_from(pacote.len()) else {
        return 0;
    };
    if tamanho == 0 {
        return 0;
    }
    // SAFETY: lê só `tamanho` bytes do ponteiro, que vem de uma fatia válida desse tamanho.
    let n = unsafe { opus_packet_get_nb_samples(pacote.as_ptr(), tamanho, TAXA as i32) };
    u64::try_from(n).unwrap_or(0)
}

/// O decodificador da libopus, liberado no `Drop`.
struct Opus(*mut OpusDecoder);

impl Opus {
    fn novo(canais: u16) -> Result<Self, String> {
        let mut erro = 0;
        // SAFETY: taxa e canais válidos (48 kHz; 1 ou 2, conferido na abertura); `erro` é um i32 local.
        let decodificador = unsafe { opus_decoder_create(TAXA as i32, i32::from(canais), &mut erro) };
        if decodificador.is_null() || erro != 0 {
            return Err(format!("opus_decoder_create: erro {erro}"));
        }
        Ok(Self(decodificador))
    }

    /// Decodifica um pacote em `saida` (intercalado); devolve as amostras por canal.
    fn decodificar(&mut self, pacote: &[u8], saida: &mut [f32], canais: u16) -> Result<usize, i32> {
        let cabe = i32::try_from(saida.len() / usize::from(canais)).unwrap_or(i32::MAX);
        let tamanho = i32::try_from(pacote.len()).map_err(|_| -1)?;
        // SAFETY: o decodificador é válido até o `Drop`; o pacote e a saída são fatias válidas, e a
        // libopus escreve no máximo `cabe` amostras por canal.
        let n = unsafe { opus_decode_float(self.0, pacote.as_ptr(), tamanho, saida.as_mut_ptr(), cabe, 0) };
        usize::try_from(n).map_err(|_| n)
    }
}

impl Drop for Opus {
    fn drop(&mut self) {
        // SAFETY: criado pelo `opus_decoder_create` e liberado uma vez só.
        unsafe { opus_decoder_destroy(self.0) }
    }
}

/// Opus de um arquivo em memória (as mensagens de voz são pequenas), como `AudioSource` do Aylis.
pub struct FonteOpus {
    bytes: Arc<[u8]>,
    extensao: String,
    pacotes: Pacotes,
    opus: Opus,
    canais: u16,
    pre_skip: u64,
    /// Amostras por canal ainda a jogar fora (o pre-skip, ou o que sobra até o ponto da busca).
    descartar: u64,
    /// O primeiro pacote depois de uma busca, já lido.
    pendente: Option<Vec<u8>>,
    /// Amostras por canal úteis no arquivo (sem o pre-skip).
    total: u64,
    buffer: Vec<f32>,
}

impl FonteOpus {
    /// Abre o Opus de `bytes` (`extensao` é só a dica do contêiner). A primeira passada lê só os
    /// cabeçalhos dos pacotes: a duração que o WebM do navegador não traz.
    pub fn abrir(bytes: Vec<u8>, extensao: &str) -> Result<Self, String> {
        let bytes: Arc<[u8]> = bytes.into();
        let (mut contagem, info) = Pacotes::abrir(&bytes, extensao)?;
        let mut soma = 0;
        while let Some(pacote) = contagem.proximo() {
            soma += amostras_do_pacote(&pacote);
        }
        let (pacotes, _) = Pacotes::abrir(&bytes, extensao)?;
        let canais = info.canais;
        Ok(Self {
            opus: Opus::novo(canais)?,
            pacotes,
            canais,
            pre_skip: info.pre_skip,
            descartar: info.pre_skip,
            pendente: None,
            total: soma.saturating_sub(info.pre_skip),
            buffer: vec![0.0; MAX_AMOSTRAS * usize::from(canais)],
            bytes,
            extensao: extensao.to_string(),
        })
    }

    /// A duração em segundos, contada pelos pacotes.
    pub fn duracao(&self) -> f64 {
        self.total as f64 / f64::from(TAXA)
    }
}

impl AudioSource for FonteOpus {
    fn sample_rate(&self) -> u32 {
        TAXA
    }

    fn channels(&self) -> u16 {
        self.canais
    }

    fn read(&mut self, out: &mut Vec<f32>) -> bool {
        let Some(pacote) = self.pendente.take().or_else(|| self.pacotes.proximo()) else {
            return false;
        };
        let canais = usize::from(self.canais);
        // O pacote que a libopus recusa é pulado (o resto toca).
        let Ok(n) = self.opus.decodificar(&pacote, &mut self.buffer, self.canais) else {
            return true;
        };
        let pular = usize::try_from(self.descartar.min(n as u64)).unwrap_or(n);
        self.descartar -= pular as u64;
        if let Some(amostras) = self.buffer.get(pular * canais..n * canais) {
            out.extend_from_slice(amostras);
        }
        true
    }

    fn seek(&mut self, segundos: f64) {
        // Em amostras do fluxo (com o pre-skip, como o granulo do Ogg).
        let alvo = (segundos.max(0.0) * f64::from(TAXA)) as u64 + self.pre_skip;
        let Ok((mut pacotes, _)) = Pacotes::abrir(&self.bytes, &self.extensao) else {
            return;
        };
        let Ok(opus) = Opus::novo(self.canais) else {
            return;
        };
        let comeco = alvo.saturating_sub(PRE_ROLL);
        let mut posicao = 0;
        let mut pendente = None;
        while let Some(pacote) = pacotes.proximo() {
            let n = amostras_do_pacote(&pacote);
            if posicao + n > comeco {
                pendente = Some(pacote);
                break;
            }
            posicao += n;
        }
        self.pacotes = pacotes;
        self.opus = opus;
        self.pendente = pendente;
        self.descartar = alvo - posicao.min(alvo);
    }

    fn duration(&self) -> Option<f64> {
        Some(self.duracao())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O `audio-<ts>.webm` que o `MediaRecorder` do Chromium grava (protótipo P4): Opus estéreo,
    /// 2,940 s, 440, 880 e 660 Hz, 1 s cada, sem a duração no contêiner.
    const WEBM: &[u8] = include_bytes!("../../../ferramentas/prototipo-audio/amostras/web-chromium.webm");
    /// O mesmo Opus num Ogg (o contêiner do Firefox).
    const OGG: &[u8] = include_bytes!("../../../ferramentas/prototipo-audio/amostras/web-chromium-remux.opus");

    /// Tudo o que a fonte entrega.
    fn ler_tudo(fonte: &mut dyn AudioSource) -> Vec<f32> {
        let mut tudo = Vec::new();
        while fonte.read(&mut tudo) {}
        tudo
    }

    #[test]
    fn o_webm_do_navegador_abre_com_a_duracao_contada_pelos_pacotes() {
        let mut fonte = FonteOpus::abrir(WEBM.to_vec(), "webm").expect("o WebM abre");
        assert_eq!((fonte.sample_rate(), fonte.channels()), (48_000, 2));
        let duracao = fonte.duration().expect("a duração");
        assert!((duracao - 2.94).abs() < 0.005, "{duracao} s");
        // O decodificado bate com a contagem (a 48 kHz, estéreo).
        let amostras = ler_tudo(&mut fonte);
        let segundos = amostras.len() as f64 / 2.0 / 48_000.0;
        assert!((segundos - duracao).abs() < 0.001, "{segundos} s decodificados");
        assert!(amostras.iter().any(|a| a.abs() > 0.1), "tem som");
    }

    #[test]
    fn o_ogg_do_firefox_tambem() {
        let fonte = abrir_fonte(OGG.to_vec(), "opus").expect("o Ogg abre");
        let duracao = fonte.duration().expect("a duração");
        assert!((duracao - 2.94).abs() < 0.005, "{duracao} s");
    }

    #[test]
    fn a_busca_cai_no_ponto_e_voltar_ao_comeco_repete_a_primeira_leitura() {
        let mut fonte = FonteOpus::abrir(WEBM.to_vec(), "webm").expect("o WebM abre");
        let primeira = ler_tudo(&mut fonte);
        fonte.seek(2.0);
        let depois = ler_tudo(&mut fonte);
        let segundos = depois.len() as f64 / 2.0 / 48_000.0;
        assert!((segundos - 0.94).abs() < 0.001, "sobram {segundos} s depois dos 2 s");
        fonte.seek(0.0);
        assert_eq!(ler_tudo(&mut fonte), primeira);
    }

    #[test]
    fn o_nome_trocado_abre_pelo_outro_e_o_que_nao_e_audio_falha() {
        // O WebM com a extensão do MP3: o symphonia não toca Opus (IR-07), e a FonteOpus abre.
        let fonte = abrir_fonte(WEBM.to_vec(), "mp3").expect("abre pela FonteOpus");
        assert!(fonte.duration().is_some_and(|d| (d - 2.94).abs() < 0.005));
        let fonte = abrir_fonte(WEBM.to_vec(), "").expect("sem extensão");
        assert!(fonte.duration().is_some());
        assert!(abrir_fonte(b"isto nao e um audio".to_vec(), "webm").is_err());
        assert!(abrir_fonte(Vec::new(), "m4a").is_err());
    }
}

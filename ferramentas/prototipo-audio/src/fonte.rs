//! `FonteOpus`: Opus num WebM/Matroska (o `audio-<ts>.webm` do web) ou num Ogg, como `AudioSource` do
//! aylis-media. O symphonia (features `mkv` e `ogg`) separa os pacotes; a `unsafe-libopus` decodifica.
//!
//! O WebM que o `MediaRecorder` do navegador grava não traz a duração nem o índice (*Cues*), e o
//! demuxer do symphonia só busca para a frente sem ele. Por isso a duração sai da soma das amostras
//! de cada pacote (sem decodificar), e a busca reabre a leitura e pula pacotes inteiros até 80 ms
//! antes do alvo (o *pre-roll* da RFC 7845 §4.6), decodificando dali e descartando até o ponto exato.

use std::io::Cursor;
use std::sync::Arc;

use aylis_media::AudioSource;
use symphonia::core::codecs::CODEC_TYPE_OPUS;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::TimeBase;
use unsafe_libopus::{
    OpusDecoder, opus_decode_float, opus_decoder_create, opus_decoder_destroy, opus_packet_get_nb_samples,
};

/// O Opus decodifica sempre a 48 kHz aqui (a taxa da mistura do Aylis).
pub const TAXA: u32 = 48_000;
/// 120 ms a 48 kHz: o maior pacote Opus.
const MAX_AMOSTRAS: usize = 5_760;
/// 80 ms decodificados antes do ponto da busca, para o decodificador convergir.
const PRE_ROLL: u64 = 3_840;

/// O que o contêiner diz da trilha.
pub struct Info {
    pub conteiner: &'static str,
    pub canais: u16,
    /// Amostras do começo a descartar (o *pre-skip* do `OpusHead`).
    pub pre_skip: u64,
    /// O cabeçalho `OpusHead` (no WebM, o `CodecPrivate`; no Ogg, o primeiro pacote).
    pub opus_head: Option<Vec<u8>>,
    /// A duração que o contêiner declara, em unidades da base de tempo dele (o WebM do navegador: nenhuma).
    pub duracao_declarada: Option<u64>,
    pub base_tempo: Option<TimeBase>,
}

/// Os pacotes Opus de uma trilha, na ordem.
pub struct Pacotes {
    formato: Box<dyn FormatReader>,
    trilha: u32,
}

impl Pacotes {
    pub fn abrir(bytes: &Arc<[u8]>, extensao: &str) -> Result<(Self, Info), String> {
        let fluxo = MediaSourceStream::new(Box::new(Cursor::new(Arc::clone(bytes))), Default::default());
        let mut dica = Hint::new();
        dica.with_extension(extensao);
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
        let opus_head = parametros
            .extra_data
            .as_ref()
            .filter(|d| d.len() >= 19 && d.starts_with(b"OpusHead"))
            .map(|d| d.to_vec());
        // OpusHead (RFC 7845 §5.1): versão (8), canais (9), pre-skip (10–11, little-endian).
        let canais = match &opus_head {
            Some(h) => u16::from(h[9]),
            None => parametros.channels.map_or(1, |c| c.count() as u16),
        };
        if canais != 1 && canais != 2 {
            return Err(format!(
                "{canais} canais (só mono e estéreo, sem a família de mapeamento 1)"
            ));
        }
        let pre_skip = opus_head
            .as_ref()
            .map_or(u64::from(parametros.delay.unwrap_or(0)), |h| {
                u64::from(u16::from_le_bytes([h[10], h[11]]))
            });
        let info = Info {
            conteiner: if extensao == "webm" || extensao == "mkv" {
                "WebM/Matroska"
            } else {
                "Ogg"
            },
            canais,
            pre_skip,
            opus_head,
            duracao_declarada: parametros.n_frames,
            base_tempo: parametros.time_base,
        };
        let trilha = trilha.id;
        Ok((Self { formato, trilha }, info))
    }

    pub fn proximo(&mut self) -> Option<Vec<u8>> {
        loop {
            match self.formato.next_packet() {
                Ok(p) if p.track_id() == self.trilha => return Some(p.data.to_vec()),
                Ok(_) => continue,
                Err(_) => return None,
            }
        }
    }
}

/// Amostras (por canal, a 48 kHz) de um pacote Opus, pelo cabeçalho dele (RFC 6716 §3.1), sem decodificar.
pub fn amostras_do_pacote(pacote: &[u8]) -> u64 {
    if pacote.is_empty() {
        return 0;
    }
    // SAFETY: lê só `pacote.len()` bytes do ponteiro, que vem de uma fatia válida.
    let n = unsafe { opus_packet_get_nb_samples(pacote.as_ptr(), pacote.len() as i32, TAXA as i32) };
    n.max(0) as u64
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
        let cabe = (saida.len() / usize::from(canais)) as i32;
        // SAFETY: o decodificador é válido até o `Drop`; o pacote e a saída são fatias válidas, e a
        // libopus escreve no máximo `cabe` amostras por canal.
        let n = unsafe {
            opus_decode_float(
                self.0,
                pacote.as_ptr(),
                pacote.len() as i32,
                saida.as_mut_ptr(),
                cabe,
                0,
            )
        };
        if n < 0 { Err(n) } else { Ok(n as usize) }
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
    /// Pacotes que a libopus recusou (pulados).
    pub pacotes_ruins: u64,
    pub info: Info,
}

impl FonteOpus {
    pub fn abrir(bytes: Vec<u8>, extensao: &str) -> Result<Self, String> {
        let bytes: Arc<[u8]> = bytes.into();
        // Primeira passada só pelos cabeçalhos dos pacotes: a duração que o WebM do navegador não traz.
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
            pacotes_ruins: 0,
            bytes,
            extensao: extensao.to_string(),
            info,
        })
    }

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
        let n = match self.opus.decodificar(&pacote, &mut self.buffer, self.canais) {
            Ok(n) => n,
            Err(_) => {
                self.pacotes_ruins += 1;
                return true;
            }
        };
        let pular = (self.descartar.min(n as u64)) as usize;
        self.descartar -= pular as u64;
        out.extend_from_slice(&self.buffer[pular * canais..n * canais]);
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

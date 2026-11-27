//! O gravador do microfone (TODO 4.9, FC-406, ANX-11; K `core/media` `GravadorAudio.kt`).
//!
//! - **Microfone só enquanto grava:** cada trecho abre o microfone ([`Microfone::abrir`]) e fecha
//!   ao terminar ([`GravadorAudio::parar`]) ou ao ser jogado fora ([`GravadorAudio::descartar`], e
//!   o gravador solto). Pausar a gravação é fechar o trecho; continuar é abrir outro, como no
//!   Kotlin. No fim, [`juntar_trechos`] monta um arquivo só.
//! - **Formato:** WAV PCM de 16 bits, mono, na taxa do microfone ([`EXTENSAO_DA_GRAVACAO`]). O
//!   `aylis-media` só grava WAV (o `AudioInput::stop_recording`); o comprimido (Opus ou AAC) é a
//!   IR-08, e o WAV é o contorno dela no doc 09. O web, o Kotlin e o próprio desktop tocam WAV.
//! - **A captura** fica por trás do [`Microfone`]: o do sistema é o [`MicrofoneDoSistema`] (o
//!   `AudioInput` do `aylis-media`); os testes usam o
//!   [`MicrofoneFalso`](crate::MicrofoneFalso), que não abre o microfone de verdade.
//!
//! O áudio é conteúdo de mensagem: o registro leva só o tipo do erro.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use aylis_media::capture::{AudioInput, write_wav};
use conversa_dados::PerifericosRepositorio;
use conversa_modelo::perifericos::TipoDePeriferico;

/// A extensão das gravações (o contorno da IR-08).
pub const EXTENSAO_DA_GRAVACAO: &str = "wav";
/// O tipo das gravações no `PUT /anexo`.
pub const MIME_DA_GRAVACAO: &str = "audio/wav";

/// O microfone (o do sistema ou o falso dos testes).
pub trait Microfone: Send + Sync {
    /// Abre o microfone e começa a gravar um trecho. `Err` com o motivo: nenhum microfone, ocupado,
    /// sem permissão.
    fn abrir(&self) -> Result<Box<dyn Captura>, String>;
}

/// Um trecho sendo gravado, com o microfone aberto. Solto sem [`Captura::terminar`], o trecho é
/// jogado fora e o microfone fecha.
pub trait Captura: Send {
    /// O nível do som agora (0 a 1), para a barra da gravação.
    fn nivel(&self) -> f32;
    /// Para de gravar, salva o trecho em WAV em `destino` e fecha o microfone. Devolve a duração em
    /// segundos.
    fn terminar(self: Box<Self>, destino: &Path) -> Result<f64, String>;
}

/// As entradas de áudio pelo nome (TODO 8.20): a lista e a abertura de uma delas (vazio: a padrão
/// do sistema). A do app é o [`MicrofoneDoSistema`]; a dos testes, a
/// [`EntradasFalsas`](crate::EntradasFalsas).
pub trait EntradasDeAudio: Send + Sync {
    /// Os nomes dos microfones ligados agora (sem o som das saídas, o *loopback*).
    fn listar(&self) -> Vec<String>;
    /// Abre o microfone `nome` (vazio: o padrão) e começa a gravar um trecho.
    fn abrir_pelo_nome(&self, nome: &str) -> Result<Box<dyn Captura>, String>;
}

/// O microfone padrão do sistema, pelo `aylis-media` (o WASAPI no Windows).
#[derive(Debug, Clone, Copy, Default)]
pub struct MicrofoneDoSistema;

impl Microfone for MicrofoneDoSistema {
    fn abrir(&self) -> Result<Box<dyn Captura>, String> {
        self.abrir_pelo_nome("")
    }
}

impl EntradasDeAudio for MicrofoneDoSistema {
    fn listar(&self) -> Vec<String> {
        crate::perifericos::microfones_do_sistema()
    }

    fn abrir_pelo_nome(&self, nome: &str) -> Result<Box<dyn Captura>, String> {
        let entrada = AudioInput::open(nome)?;
        entrada.start_recording();
        Ok(Box::new(CapturaDoSistema(entrada)))
    }
}

/// O microfone escolhido nas Configurações (TODO 8.20): a cada trecho, o escolhido, se está ligado;
/// senão (ou sem escolha), o padrão do Windows. O escolhido que não abre (ocupado, tirado agora)
/// também dá lugar ao padrão. O registro não leva o nome do microfone.
pub struct MicrofoneEscolhido {
    entradas: Arc<dyn EntradasDeAudio>,
    perifericos: PerifericosRepositorio,
}

impl MicrofoneEscolhido {
    pub fn novo(entradas: Arc<dyn EntradasDeAudio>, perifericos: PerifericosRepositorio) -> Self {
        Self { entradas, perifericos }
    }

    /// O microfone do sistema com a escolha do núcleo.
    pub fn do_sistema(perifericos: PerifericosRepositorio) -> Self {
        Self::novo(Arc::new(MicrofoneDoSistema), perifericos)
    }
}

impl Microfone for MicrofoneEscolhido {
    fn abrir(&self) -> Result<Box<dyn Captura>, String> {
        let escolha = self.perifericos.escolhidos();
        if escolha.microfone.is_none() {
            return self.entradas.abrir_pelo_nome("");
        }
        let ligados = self.entradas.listar();
        match escolha.para_abrir(TipoDePeriferico::Microfone, ligados.iter().map(String::as_str)) {
            Some(nome) => self.entradas.abrir_pelo_nome(&nome).or_else(|erro| {
                tracing::info!(%erro, "o microfone escolhido não abriu: a gravação vai no padrão");
                self.entradas.abrir_pelo_nome("")
            }),
            None => {
                tracing::info!("o microfone escolhido não está ligado: a gravação vai no padrão");
                self.entradas.abrir_pelo_nome("")
            }
        }
    }
}

/// Nenhum microfone: o do app até o `main` pôr o do sistema. Um teste que esquece o falso não
/// abre o microfone de verdade; ele vê o "não abriu".
#[derive(Debug, Clone, Copy, Default)]
pub struct SemMicrofone;

impl Microfone for SemMicrofone {
    fn abrir(&self) -> Result<Box<dyn Captura>, String> {
        Err("nenhum microfone ligado ao app".into())
    }
}

/// O `AudioInput` aberto: soltá-lo fecha o microfone.
struct CapturaDoSistema(AudioInput);

impl Captura for CapturaDoSistema {
    fn nivel(&self) -> f32 {
        self.0.level()
    }

    fn terminar(self: Box<Self>, destino: &Path) -> Result<f64, String> {
        self.0.stop_recording(destino)
    }
}

/// Grava trechos do microfone (K `GravadorAudio`): um de cada vez, cada um no arquivo dele.
pub struct GravadorAudio {
    microfone: Arc<dyn Microfone>,
    /// O trecho gravando agora e o arquivo dele.
    atual: Option<(Box<dyn Captura>, PathBuf)>,
}

impl GravadorAudio {
    pub fn novo(microfone: Arc<dyn Microfone>) -> Self {
        Self { microfone, atual: None }
    }

    /// O gravador do microfone do sistema.
    pub fn do_sistema() -> Self {
        Self::novo(Arc::new(MicrofoneDoSistema))
    }

    /// Começa um trecho em `arquivo` (o microfone abre). `false` se o microfone não abriu, ou se já
    /// havia um trecho gravando.
    pub fn iniciar(&mut self, arquivo: &Path) -> bool {
        if self.atual.is_some() {
            return false;
        }
        match self.microfone.abrir() {
            Ok(captura) => {
                self.atual = Some((captura, arquivo.to_path_buf()));
                true
            }
            Err(erro) => {
                tracing::warn!(%erro, "o microfone não abriu");
                false
            }
        }
    }

    /// Fecha o trecho atual (o microfone fecha): a duração dele, se ficou válido. O trecho sem
    /// dados (curto demais) ou que não foi salvo sai do disco e dá `None`.
    pub fn parar(&mut self) -> Option<f64> {
        let (captura, arquivo) = self.atual.take()?;
        match captura.terminar(&arquivo) {
            Ok(duracao) if duracao > 0.0 => Some(duracao),
            Ok(_) => {
                apagar(&arquivo);
                None
            }
            Err(erro) => {
                tracing::warn!(%erro, "o trecho da gravação não foi salvo");
                apagar(&arquivo);
                None
            }
        }
    }

    /// Joga fora o trecho atual, sem salvar (o microfone fecha).
    pub fn descartar(&mut self) {
        self.atual = None;
    }

    /// O nível do microfone agora (0 sem trecho gravando).
    pub fn nivel(&self) -> f32 {
        self.atual.as_ref().map_or(0.0, |(captura, _)| captura.nivel())
    }

    /// Há um trecho gravando (o microfone aberto).
    pub fn gravando(&self) -> bool {
        self.atual.is_some()
    }
}

fn apagar(arquivo: &Path) {
    if let Err(erro) = std::fs::remove_file(arquivo)
        && erro.kind() != std::io::ErrorKind::NotFound
    {
        tracing::info!(erro = ?erro.kind(), "o trecho jogado fora ficou no disco");
    }
}

/// O som de um WAV PCM de 16 bits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SomPcm {
    pub taxa: u32,
    pub canais: u16,
    /// As amostras, com os canais intercalados.
    pub amostras: Vec<i16>,
}

impl SomPcm {
    /// As amostras em mono: a média dos canais de cada quadro.
    pub fn em_mono(&self) -> Vec<i16> {
        let canais = usize::from(self.canais.max(1));
        if canais == 1 {
            return self.amostras.clone();
        }
        self.amostras
            .chunks_exact(canais)
            .map(|quadro| {
                let soma: i32 = quadro.iter().map(|&a| i32::from(a)).sum();
                // A média de amostras de 16 bits cabe em 16 bits.
                i16::try_from(soma / canais as i32).unwrap_or_default()
            })
            .collect()
    }
}

/// Lê um WAV PCM de 16 bits (o que o `aylis-media` grava e o [`juntar_trechos`] escreve): os
/// pedaços `fmt ` e `data` do RIFF. Outro formato é recusado.
pub fn ler_wav(caminho: &Path) -> Result<SomPcm, String> {
    let bytes = std::fs::read(caminho).map_err(|erro| format!("o trecho não abriu: {:?}", erro.kind()))?;
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("não é um WAV".into());
    }
    let mut formato = None;
    let mut dados = None;
    let mut i = 12;
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let tamanho = u32::from_le_bytes([bytes[i + 4], bytes[i + 5], bytes[i + 6], bytes[i + 7]]) as usize;
        let inicio = i + 8;
        let fim = inicio.saturating_add(tamanho).min(bytes.len());
        match id {
            b"fmt " if fim - inicio >= 16 => {
                let f = &bytes[inicio..fim];
                let tipo = u16::from_le_bytes([f[0], f[1]]);
                let canais = u16::from_le_bytes([f[2], f[3]]);
                let taxa = u32::from_le_bytes([f[4], f[5], f[6], f[7]]);
                let bits = u16::from_le_bytes([f[14], f[15]]);
                if tipo != 1 || bits != 16 || canais == 0 || taxa == 0 {
                    return Err("o WAV não é PCM de 16 bits".into());
                }
                formato = Some((taxa, canais));
            }
            b"data" => dados = Some(&bytes[inicio..fim]),
            _ => {}
        }
        // Os pedaços de tamanho ímpar levam um byte de enchimento.
        i = inicio.saturating_add(tamanho).saturating_add(tamanho % 2);
    }
    let ((taxa, canais), dados) = formato.zip(dados).ok_or("o WAV está incompleto")?;
    let amostras = dados
        .as_chunks::<2>()
        .0
        .iter()
        .map(|par| i16::from_le_bytes(*par))
        .collect();
    Ok(SomPcm { taxa, canais, amostras })
}

/// Junta os `trechos` (WAV do mesmo microfone), em ordem, num WAV mono em `destino` (K
/// `juntarTrechos`). Devolve a duração em segundos. Recusa a lista vazia, o trecho que não abre,
/// taxas diferentes e o resultado sem som; o `destino` que ficou pela metade sai.
pub fn juntar_trechos(trechos: &[PathBuf], destino: &Path) -> Result<f64, String> {
    let mut taxa = None;
    let mut amostras = Vec::new();
    for trecho in trechos {
        let som = ler_wav(trecho)?;
        if *taxa.get_or_insert(som.taxa) != som.taxa {
            return Err("os trechos não têm a mesma taxa".into());
        }
        amostras.extend(som.em_mono());
    }
    let taxa = taxa.ok_or("nenhum trecho")?;
    if amostras.is_empty() {
        return Err("os trechos estão vazios".into());
    }
    if let Err(erro) = write_wav(destino, &amostras, taxa, 1) {
        apagar(destino);
        return Err(erro);
    }
    Ok(amostras.len() as f64 / f64::from(taxa))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::MicrofoneFalso;

    fn gravador(falso: &MicrofoneFalso) -> GravadorAudio {
        GravadorAudio::novo(Arc::new(falso.clone()))
    }

    #[test]
    fn o_microfone_so_fica_aberto_enquanto_o_trecho_grava() {
        let pasta = tempfile::tempdir().expect("pasta");
        let falso = MicrofoneFalso::novo();
        let mut g = gravador(&falso);
        assert!(!falso.aberto(), "nada abre antes de gravar");
        let arquivo = pasta.path().join("trecho-0.wav");
        assert!(g.iniciar(&arquivo));
        assert!(falso.aberto() && g.gravando());
        assert!(g.nivel() > 0.0, "o nível vem do microfone");
        assert!(!g.iniciar(&pasta.path().join("outro.wav")), "um trecho de cada vez");
        assert_eq!(falso.aberturas(), 1);
        let duracao = g.parar().expect("o trecho com som");
        assert!((duracao - 1.0).abs() < 1e-9, "{duracao}");
        assert!(!falso.aberto() && !g.gravando(), "parar fecha o microfone");
        assert!(arquivo.exists());
        assert_eq!(g.nivel(), 0.0);
        assert_eq!(g.parar(), None, "nada gravando");

        assert!(g.iniciar(&pasta.path().join("trecho-1.wav")));
        g.descartar();
        assert!(!falso.aberto(), "descartar fecha o microfone");
        assert!(!pasta.path().join("trecho-1.wav").exists(), "e não salva");
        assert!(g.iniciar(&pasta.path().join("trecho-2.wav")));
        drop(g);
        assert!(!falso.aberto(), "o gravador solto fecha o microfone");
        assert_eq!((falso.aberturas(), falso.fechamentos()), (3, 3));
    }

    #[test]
    fn o_microfone_escolhido_grava_e_o_que_sumiu_ou_recusa_da_lugar_ao_padrao() {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let perifericos = PerifericosRepositorio::new(None, rt.handle().clone());
        let falso = MicrofoneFalso::novo();
        let entradas = crate::EntradasFalsas::novas(&["Microfone (Realtek)", "Fone USB"], falso.clone());
        let microfone = MicrofoneEscolhido::novo(Arc::new(entradas.clone()), perifericos.clone());
        let abrir_e_fechar = || drop(microfone.abrir().expect("abre"));

        abrir_e_fechar();
        perifericos.escolher(TipoDePeriferico::Microfone, Some("Fone USB".into()));
        abrir_e_fechar();
        entradas.ligar(&["Microfone (Realtek)"]);
        abrir_e_fechar();
        entradas.ligar(&["Microfone (Realtek)", "Fone USB"]);
        abrir_e_fechar();
        entradas.recusar("Fone USB");
        abrir_e_fechar();
        assert_eq!(
            entradas.abertas(),
            ["", "Fone USB", "", "Fone USB", "Fone USB", ""],
            "o padrão sem escolha; o escolhido; o padrão sem ele; ele de volta; ele recusa e vai o padrão"
        );
        assert!(!falso.aberto(), "cada trecho fechou");
        assert_eq!(falso.aberturas(), 5);
    }

    #[test]
    fn o_microfone_que_nao_abre_nao_grava() {
        let pasta = tempfile::tempdir().expect("pasta");
        let falso = MicrofoneFalso::novo();
        falso.falhar(true);
        let mut g = gravador(&falso);
        assert!(!g.iniciar(&pasta.path().join("trecho-0.wav")));
        assert!(!g.gravando() && !falso.aberto());
        assert_eq!(g.parar(), None);
    }

    #[test]
    fn o_trecho_sem_som_e_jogado_fora() {
        let pasta = tempfile::tempdir().expect("pasta");
        let falso = MicrofoneFalso::novo();
        falso.com_trechos_de(0.0);
        let mut g = gravador(&falso);
        let arquivo = pasta.path().join("trecho-0.wav");
        assert!(g.iniciar(&arquivo));
        assert_eq!(g.parar(), None);
        assert!(!arquivo.exists(), "o trecho vazio sai do disco");
        assert!(!falso.aberto());
    }

    #[test]
    fn juntar_os_trechos_poe_em_ordem_em_mono_e_soma_as_duracoes() {
        let pasta = tempfile::tempdir().expect("pasta");
        let primeiro = pasta.path().join("a.wav");
        let segundo = pasta.path().join("b.wav");
        // Estéreo: a média de cada quadro vira a amostra mono.
        write_wav(&primeiro, &[100, 300, -200, -400], 8000, 2).expect("grava");
        write_wav(&segundo, &[10, 20, 30, 40, 50, 60], 8000, 2).expect("grava");
        let destino = pasta.path().join("audio.wav");
        let duracao = juntar_trechos(&[primeiro, segundo], &destino).expect("junta");
        assert!((duracao - 5.0 / 8000.0).abs() < 1e-12, "{duracao}");
        let som = ler_wav(&destino).expect("lê");
        assert_eq!(
            som,
            SomPcm {
                taxa: 8000,
                canais: 1,
                amostras: vec![200, -300, 15, 35, 55],
            }
        );
    }

    #[test]
    fn juntar_recusa_o_que_nao_da_um_som() {
        let pasta = tempfile::tempdir().expect("pasta");
        let destino = pasta.path().join("audio.wav");
        assert!(juntar_trechos(&[], &destino).is_err(), "sem trecho");
        let a = pasta.path().join("a.wav");
        let b = pasta.path().join("b.wav");
        write_wav(&a, &[1, 2], 8000, 1).expect("grava");
        write_wav(&b, &[1, 2], 16000, 1).expect("grava");
        assert!(juntar_trechos(&[a.clone(), b], &destino).is_err(), "taxas diferentes");
        let vazio = pasta.path().join("vazio.wav");
        write_wav(&vazio, &[], 8000, 1).expect("grava");
        assert!(juntar_trechos(&[vazio], &destino).is_err(), "sem som");
        let quebrado = pasta.path().join("quebrado.wav");
        std::fs::write(&quebrado, b"RIFF\0\0\0\0WAVEdata").expect("grava");
        assert!(juntar_trechos(&[a, quebrado], &destino).is_err(), "o WAV incompleto");
        assert!(!destino.exists(), "nada pela metade");
        let falta = pasta.path().join("nao-existe.wav");
        assert!(juntar_trechos(&[falta], &destino).is_err());
    }

    #[test]
    fn ler_wav_recusa_o_que_nao_e_pcm_de_16_bits() {
        let pasta = tempfile::tempdir().expect("pasta");
        let arquivo = pasta.path().join("a.wav");
        write_wav(&arquivo, &[7, 8], 8000, 1).expect("grava");
        let mut bytes = std::fs::read(&arquivo).expect("lê");
        // O formato 3 (ponto flutuante) no `fmt `.
        bytes[20] = 3;
        std::fs::write(&arquivo, &bytes).expect("grava");
        assert!(ler_wav(&arquivo).is_err());
        std::fs::write(&arquivo, b"OggS").expect("grava");
        assert!(ler_wav(&arquivo).is_err());
    }
}

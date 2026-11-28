//! Os falsos da mídia (como os do `conversa-chamada`): o [`MotorFalso`] (nada abre o microfone nem a
//! câmera, nenhuma conexão sai do processo), o [`MediaMtxFalso`] (o WHIP/WHEP na memória, para as
//! repetições no tempo pausado) e o [`IceFixo`]. Ficam no crate, e não só nos testes, para o
//! `conversa-chamada` provar a ligação com a `MidiaChamada`.
//!
//! Cada falso escreve num [`Diario`] o que lhe pediram, na ordem: o teste confere a sequência.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_modelo::chamada::ServidoresIce;
use conversa_rede::http::Url;

use crate::config::ConfigDaMidia;
use crate::ice::FonteDoIce;
use crate::midia::FalhaWebRtc;
use crate::motor::{
    AudioEnviado, AvisosDaConexao, Conexao, EstadoDaConexao, Futuro, Motor, PedidoDeConexao, TipoDeConexao,
};
use crate::whip::{FalhaWhip, SessaoWhip, Sinalizacao};

fn trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// O que os falsos fizeram, na ordem ("ice", "conexão assinatura de 7", "WHEP call-1-u-7"…).
#[derive(Debug, Default, Clone)]
pub struct Diario(Arc<Mutex<Vec<String>>>);

impl Diario {
    pub fn anotar(&self, linha: impl Into<String>) {
        trava(&self.0).push(linha.into());
    }

    pub fn linhas(&self) -> Vec<String> {
        trava(&self.0).clone()
    }

    /// As linhas que começam com `prefixo`.
    pub fn com(&self, prefixo: &str) -> Vec<String> {
        self.linhas().into_iter().filter(|l| l.starts_with(prefixo)).collect()
    }
}

/// Os servidores ICE de sempre, contando as buscas.
#[derive(Debug, Clone)]
pub struct IceFixo {
    pub ice: ServidoresIce,
    diario: Diario,
    buscas: Arc<AtomicUsize>,
}

impl IceFixo {
    pub fn new(ice: ServidoresIce, diario: Diario) -> Self {
        Self {
            ice,
            diario,
            buscas: Arc::default(),
        }
    }

    pub fn buscas(&self) -> usize {
        self.buscas.load(Ordering::SeqCst)
    }
}

impl FonteDoIce for IceFixo {
    fn buscar(&self) -> Futuro<'_, ServidoresIce> {
        self.buscas.fetch_add(1, Ordering::SeqCst);
        self.diario.anotar("ice");
        let ice = self.ice.clone();
        Box::pin(async move { ice })
    }
}

/// Uma conexão falsa. Por padrão, ao receber a resposta, avisa `Conectada` (e, na assinatura com
/// vídeo, a trilha de vídeo antes, como a libwebrtc no `setRemoteDescription`).
pub struct ConexaoFalsa {
    pub rotulo: String,
    pub tipo: TipoDeConexao,
    pub ice: ServidoresIce,
    avisos: AvisosDaConexao,
    diario: Diario,
    conectar_ao_responder: bool,
    demora_da_oferta: std::time::Duration,
    fechada: Mutex<bool>,
    resposta: Mutex<Option<String>>,
    limites: Mutex<Option<ConfigDaMidia>>,
    /// O último `som(ligado)` pedido (CHA-23); `None`: nunca pediram.
    som: Mutex<Option<bool>>,
    /// O áudio que a publicação "manda" (o do motor, que o teste muda).
    audio: Arc<Mutex<Option<AudioEnviado>>>,
}

impl ConexaoFalsa {
    /// O som recebido nesta conexão sai no alto-falante: o último `som` pedido (sem pedido, sai,
    /// como a libwebrtc).
    pub fn som_ligado(&self) -> bool {
        trava(&self.som).unwrap_or(true)
    }

    /// Avisa um estado, como a libwebrtc (de qualquer thread).
    pub fn avisar(&self, estado: EstadoDaConexao) {
        (self.avisos.ao_mudar)(estado);
    }

    /// Avisa que chegou a trilha de vídeo.
    pub fn chegou_video(&self) {
        (self.avisos.ao_video)();
    }

    pub fn fechada(&self) -> bool {
        *trava(&self.fechada)
    }

    /// A resposta aplicada (o SDP do MediaMTX).
    pub fn resposta(&self) -> Option<String> {
        trava(&self.resposta).clone()
    }

    /// Os tetos aplicados depois da resposta.
    pub fn limites(&self) -> Option<ConfigDaMidia> {
        *trava(&self.limites)
    }
}

impl Conexao for ConexaoFalsa {
    fn oferta(&self) -> Futuro<'_, Result<String, FalhaWebRtc>> {
        self.diario.anotar(format!("oferta {}", self.rotulo));
        let oferta = format!("v=0 oferta da {}", self.rotulo);
        let demora = self.demora_da_oferta;
        Box::pin(async move {
            if !demora.is_zero() {
                tokio::time::sleep(demora).await;
            }
            Ok(oferta)
        })
    }

    fn aplicar_resposta(&self, sdp: String) -> Futuro<'_, Result<(), FalhaWebRtc>> {
        self.diario.anotar(format!("resposta {}", self.rotulo));
        *trava(&self.resposta) = Some(sdp);
        if self.conectar_ao_responder {
            if matches!(self.tipo, TipoDeConexao::Assinatura { video: true }) {
                self.chegou_video();
            }
            self.avisar(EstadoDaConexao::Conectada);
        }
        Box::pin(async { Ok(()) })
    }

    fn aplicar_limites(&self, config: &ConfigDaMidia) {
        *trava(&self.limites) = Some(*config);
    }

    fn som(&self, ligado: bool) {
        *trava(&self.som) = Some(ligado);
    }

    fn audio_enviado(&self) -> Futuro<'_, Option<AudioEnviado>> {
        let audio = match self.tipo {
            TipoDeConexao::Publicacao { .. } if !self.fechada() => *trava(&self.audio),
            _ => None,
        };
        Box::pin(async move { audio })
    }

    fn fechar(&self) {
        let mut fechada = trava(&self.fechada);
        if !*fechada {
            *fechada = true;
            self.diario.anotar(format!("fechar {}", self.rotulo));
        }
    }
}

/// O motor falso: o microfone e a câmera existem ou não; as conexões ficam guardadas para o teste
/// avisar os estados.
pub struct MotorFalso {
    diario: Diario,
    com_microfone: bool,
    com_camera: bool,
    conectar_ao_responder: Mutex<bool>,
    demora_da_oferta: Mutex<std::time::Duration>,
    conexoes: Mutex<Vec<Arc<ConexaoFalsa>>>,
    mudo: Mutex<Option<bool>>,
    /// O que as estatísticas da publicação dizem (`None`: não vieram).
    audio: Arc<Mutex<Option<AudioEnviado>>>,
}

impl MotorFalso {
    pub fn new(diario: Diario, com_microfone: bool, com_camera: bool) -> Self {
        Self {
            diario,
            com_microfone,
            com_camera,
            conectar_ao_responder: Mutex::new(true),
            demora_da_oferta: Mutex::default(),
            conexoes: Mutex::default(),
            mudo: Mutex::default(),
            audio: Arc::default(),
        }
    }

    /// As próximas conexões não conectam sozinhas ao receber a resposta.
    pub fn sem_conectar_sozinho(&self) {
        *trava(&self.conectar_ao_responder) = false;
    }

    /// As ofertas das próximas conexões demoram `demora` (a coleta), no relógio do `tokio`.
    pub fn demorar_a_oferta(&self, demora: std::time::Duration) {
        *trava(&self.demora_da_oferta) = demora;
    }

    pub fn conexoes(&self) -> Vec<Arc<ConexaoFalsa>> {
        trava(&self.conexoes).clone()
    }

    /// As conexões com este rótulo ("publicação", "assinatura de 7"), da primeira à última.
    pub fn conexoes_de(&self, rotulo: &str) -> Vec<Arc<ConexaoFalsa>> {
        self.conexoes().into_iter().filter(|c| c.rotulo == rotulo).collect()
    }

    /// O último `microfone(ligado)` pedido.
    pub fn microfone_ligado(&self) -> Option<bool> {
        *trava(&self.mudo)
    }

    /// O que as estatísticas da publicação passam a dizer (o nível do microfone; registro
    /// `2026-11-28-62`). `None`: não vêm.
    pub fn definir_audio_enviado(&self, audio: Option<AudioEnviado>) {
        *trava(&self.audio) = audio;
    }

    /// O microfone "capta" som: a energia cresce `energia`, com o `nivel` e mais 50 pacotes.
    pub fn captar(&self, nivel: f64, energia: f64) {
        let mut audio = trava(&self.audio);
        let atual = audio.get_or_insert(AudioEnviado {
            com_fonte: true,
            ..AudioEnviado::default()
        });
        atual.nivel = nivel;
        atual.energia_total += energia;
        atual.pacotes += 50;
        atual.bytes += 50 * 80;
    }
}

impl Motor for MotorFalso {
    fn abrir_microfone(&self, _config: &ConfigDaMidia) -> bool {
        self.diario.anotar("abrir microfone");
        self.com_microfone
    }

    fn abrir_camera(&self, _config: &ConfigDaMidia) -> bool {
        self.diario.anotar("abrir câmera");
        self.com_camera
    }

    fn microfone(&self, ligado: bool) {
        *trava(&self.mudo) = Some(ligado);
    }

    fn camera(&self, ligada: bool) {
        self.diario.anotar(format!("câmera {ligada}"));
    }

    fn conexao(&self, pedido: PedidoDeConexao) -> Result<Arc<dyn Conexao>, FalhaWebRtc> {
        self.diario.anotar(format!("conexão {}", pedido.rotulo));
        let conexao = Arc::new(ConexaoFalsa {
            rotulo: pedido.rotulo,
            tipo: pedido.tipo,
            ice: pedido.ice,
            avisos: pedido.avisos,
            diario: self.diario.clone(),
            conectar_ao_responder: *trava(&self.conectar_ao_responder),
            demora_da_oferta: *trava(&self.demora_da_oferta),
            fechada: Mutex::new(false),
            resposta: Mutex::default(),
            limites: Mutex::default(),
            som: Mutex::default(),
            audio: Arc::clone(&self.audio),
        });
        trava(&self.conexoes).push(Arc::clone(&conexao));
        Ok(conexao)
    }

    fn fechar_local(&self) {
        self.diario.anotar("fechar local");
    }
}

/// O MediaMTX na memória: responde 201 com o `Location` (`https://mtx/webrtc/<caminho>/<tipo>/<n>`)
/// e a resposta escolhida, ou 404 nas primeiras vezes de um caminho.
#[derive(Default)]
pub struct MediaMtxFalso {
    diario: Diario,
    ausente: Mutex<BTreeMap<String, u32>>,
    respostas: Mutex<BTreeMap<String, String>>,
    sessoes: AtomicUsize,
}

impl MediaMtxFalso {
    pub fn new(diario: Diario) -> Self {
        Self {
            diario,
            ..Self::default()
        }
    }

    /// As próximas `vezes` do WHEP de `caminho` dão 404 (ainda não publicou); `u32::MAX`, sempre.
    pub fn ausente(&self, caminho: &str, vezes: u32) {
        trava(&self.ausente).insert(caminho.to_owned(), vezes);
    }

    /// A resposta do WHEP de `caminho` (o padrão é só áudio).
    pub fn responder(&self, caminho: &str, sdp: &str) {
        trava(&self.respostas).insert(caminho.to_owned(), sdp.to_owned());
    }

    fn sessao(&self, caminho: &str, tipo: &str) -> Result<SessaoWhip, FalhaWhip> {
        self.diario.anotar(format!("{} {caminho}", tipo.to_uppercase()));
        if tipo == "whep" {
            let mut ausente = trava(&self.ausente);
            if let Some(vezes) = ausente.get_mut(caminho)
                && *vezes > 0
            {
                *vezes = vezes.saturating_sub(u32::from(*vezes != u32::MAX));
                return Err(FalhaWhip::StreamAusente);
            }
        }
        let n = self.sessoes.fetch_add(1, Ordering::SeqCst) + 1;
        let recurso = Url::parse(&format!("https://mtx/webrtc/{caminho}/{tipo}/{n}")).ok();
        let resposta = trava(&self.respostas)
            .get(caminho)
            .cloned()
            .unwrap_or_else(|| "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=sendonly\r\n".to_owned());
        Ok(SessaoWhip { resposta, recurso })
    }
}

impl Sinalizacao for MediaMtxFalso {
    fn publicar<'a>(&'a self, caminho: &'a str, _oferta: &'a str) -> Futuro<'a, Result<SessaoWhip, FalhaWhip>> {
        let volta = self.sessao(caminho, "whip");
        Box::pin(async move { volta })
    }

    fn assinar<'a>(&'a self, caminho: &'a str, _oferta: &'a str) -> Futuro<'a, Result<SessaoWhip, FalhaWhip>> {
        let volta = self.sessao(caminho, "whep");
        Box::pin(async move { volta })
    }

    fn encerrar(&self, recurso: Url) -> Futuro<'_, ()> {
        self.diario.anotar(format!("DELETE {}", recurso.path()));
        Box::pin(async {})
    }
}

/// Uma resposta do MediaMTX com vídeo (a trilha `msid`), para a assinatura esperar o vídeo.
pub const RESPOSTA_COM_VIDEO: &str = "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=sendonly\r\nm=video 9 UDP/TLS/RTP/SAVPF 96\r\na=msid:mediamtx video\r\na=sendonly\r\n";

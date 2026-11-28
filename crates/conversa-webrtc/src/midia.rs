//! A [`MidiaWebRtc`]: a mídia de uma chamada pelo MediaMTX (TODO 6.4, FC-703; doc 07 §3.7; o porte
//! do `MidiaWebRtc.kt`). O gerenciador diz **quando**; ela decide **como**:
//!
//! - **publicação:** uma conexão só de envio, com o microfone (e a câmera, se houver), o `GET /api/ice`
//!   antes dela, a oferta com os candidatos e o WHIP; os tetos de envio (o Opus a 32/64/128 kbps)
//!   depois da resposta. Uma publicação só por vez: um `publicar` com a mesma publicação no ar (ou a
//!   caminho) não abre outra (S48: o MediaMTX troca a anterior pela nova, e o outro lado cairia); e a
//!   que é refeita descarta a anterior (o `DELETE` dela) antes;
//! - **assinatura:** uma conexão só de recepção por participante, registrada **antes** da resposta
//!   (as trilhas que chegam no `setRemoteDescription` já têm onde ficar); o WHEP 404 ("ainda não
//!   publicou") tenta de novo: com vídeo, [`TENTATIVAS_VIDEO`] × [`INTERVALO_VIDEO`]; só o áudio,
//!   [`TENTATIVAS_AUDIO`] × [`INTERVALO_AUDIO`];
//! - **refazer:** a conexão que falha (ICE `failed`) ou cai (`disconnected`, depois de
//!   [`ESPERA_RECONEXAO`]), ou que não conecta no prazo depois da resposta ([`prazo_para_conectar`]:
//!   3 s, 6 s, 10 s), é refeita sozinha, **só ela** (a assinatura daquele participante, ou a
//!   publicação);
//! - **encerrar:** troca a sessão: o que estava em andamento para sem mexer em nada (as tarefas são
//!   abortadas, e cada volta da rede confere a sessão e a conexão), e as conexões, o microfone e a
//!   câmera são soltos.
//!
//! A trava (`Mutex` do estado) só guarda o estado: nunca fica presa durante a rede, nem enquanto o
//! motor ou uma conexão trabalham (os avisos da libwebrtc chegam de outras threads e também a pegam).
//!
//! Fica para depois, com as linhas do `TODO.md`: a troca da publicação sem intervalo ao ligar o vídeo
//! (6.32, FC-728), o indicador de fala (6.25), a qualidade no registro a cada 15 s e o quadro preto da
//! câmera desligada (6.18).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use conversa_rede::http::Url;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::{AbortHandle, JoinHandle};

use crate::config::ConfigDaMidia;
use crate::ice::FonteDoIce;
use crate::motor::{AudioEnviado, AvisosDaConexao, Conexao, EstadoDaConexao, Motor, PedidoDeConexao, TipoDeConexao};
use crate::sdp::sdp_envia_video;
use crate::whip::{Sinalizacao, caminho_stream};

/// WHEP 404 de quem publica com vídeo: até 40 tentativas, 1 s entre elas (o web e o Kotlin).
pub const TENTATIVAS_VIDEO: u32 = 40;
pub const INTERVALO_VIDEO: Duration = Duration::from_secs(1);
/// WHEP 404 só com áudio: até 12 tentativas, 0,8 s entre elas.
pub const TENTATIVAS_AUDIO: u32 = 12;
pub const INTERVALO_AUDIO: Duration = Duration::from_millis(800);
/// A conexão caiu (`disconnected`): pode voltar sozinha; espera antes de refazer.
pub const ESPERA_RECONEXAO: Duration = Duration::from_secs(2);
/// Conectou, a resposta prometeu vídeo, e a trilha não veio: refaz (como o web).
pub const ESPERA_VIDEO: Duration = Duration::from_secs(5);
/// Ligando o vídeo: quanto a etapa "Recebendo o vídeo" espera as assinaturas novas.
pub const ESPERA_ASSINATURAS: Duration = Duration::from_secs(10);

/// Quanto esperar a conexão subir depois da resposta, pelas vezes que ela já foi refeita seguidas:
/// 3 s, 6 s e 10 s (uma rede lenta não fica refazendo para sempre).
pub fn prazo_para_conectar(refeitas: u32) -> Duration {
    match refeitas {
        0 => Duration::from_secs(3),
        1 => Duration::from_secs(6),
        _ => Duration::from_secs(10),
    }
}

/// A mídia não fez o que se pediu. O texto vai ao registro: sem SDP, credencial nem token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FalhaWebRtc(pub String);

impl fmt::Display for FalhaWebRtc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FalhaWebRtc {}

/// O que o computador conseguiu abrir para transmitir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiaAberta {
    Nenhuma,
    Audio,
    AudioVideo,
}

/// As etapas de ligar o vídeo (FC-728).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtapaDoVideo {
    Camera,
    Enviando,
    Recebendo,
}

/// Cada participante assinado, para a tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrilhaRemota {
    pub conectado: bool,
    /// A conexão caiu ou o WHEP não respondeu: a faixa vermelha no *tile* (CHA-11).
    pub falhou: bool,
    /// Chegou a trilha de vídeo, e a resposta disse que vem vídeo.
    pub com_video: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrilhasDaChamada {
    pub remotos: BTreeMap<i64, TrilhaRemota>,
}

/// Por que um passo parou: a falha de verdade, ou a sessão (ou a conexão) que mudou no meio.
enum Parou {
    Cancelada,
    Falhou(FalhaWebRtc),
}

impl From<FalhaWebRtc> for Parou {
    fn from(falha: FalhaWebRtc) -> Self {
        Self::Falhou(falha)
    }
}

impl Parou {
    fn para_falha(self) -> FalhaWebRtc {
        match self {
            Self::Cancelada => FalhaWebRtc("a chamada foi encerrada, ou a conexão trocada".into()),
            Self::Falhou(falha) => falha,
        }
    }
}

/// A mídia da chamada. Clonar é barato (o mesmo estado).
#[derive(Clone)]
pub struct MidiaWebRtc {
    interno: Arc<Interno>,
}

impl fmt::Debug for MidiaWebRtc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MidiaWebRtc").finish_non_exhaustive()
    }
}

struct Interno {
    motor: Arc<dyn Motor>,
    whip: Arc<dyn Sinalizacao>,
    ice: Arc<dyn FonteDoIce>,
    rt: Handle,
    /// A qualidade de agora: a do começo e, durante a chamada, a que a pessoa escolher
    /// ([`MidiaWebRtc::aplicar_config`]).
    config: Mutex<ConfigDaMidia>,
    estado: Mutex<Estado>,
    trilhas: watch::Sender<TrilhasDaChamada>,
}

#[derive(Default)]
struct Estado {
    sessao: u64,
    /// As tarefas da sessão (as operações, as assinaturas, as vigias): abortadas ao encerrar.
    trabalhos: Vec<AbortHandle>,
    proximo_id: u64,
    microfone: bool,
    camera: bool,
    chamada_id: i64,
    eu: i64,
    com_video: bool,
    publicacao: Option<Publicacao>,
    /// Um `publicar` (ou o refazer) está a caminho: outro não começa (S48).
    publicando: bool,
    /// Publicações refeitas seguidas por não conectar no prazo; zera ao conectar.
    publicacao_refeitas: u32,
    assinaturas: BTreeMap<i64, Assinatura>,
    /// Assinaturas refeitas seguidas, por participante, por não conectar no prazo.
    assinatura_refeitas: BTreeMap<i64, u32>,
    /// O som dos outros desligado ([`MidiaWebRtc::som`]; TODO 6.14, CHA-23): vale para toda
    /// assinatura, a de agora e as que vierem (quem entra depois, a refeita). O `encerrar` volta ao
    /// padrão (ligado): a próxima chamada não nasce muda.
    som_desligado: bool,
}

impl Estado {
    fn novo_id(&mut self) -> u64 {
        self.proximo_id += 1;
        self.proximo_id
    }

    fn publicacao_atual(&mut self, s: u64, id: u64) -> Option<&mut Publicacao> {
        if self.sessao != s {
            return None;
        }
        self.publicacao.as_mut().filter(|p| p.id == id)
    }

    fn assinatura_atual(&mut self, s: u64, usuario: i64, id: u64) -> Option<&mut Assinatura> {
        if self.sessao != s {
            return None;
        }
        self.assinaturas.get_mut(&usuario).filter(|a| a.id == id)
    }

    fn trilhas(&self) -> TrilhasDaChamada {
        TrilhasDaChamada {
            remotos: self
                .assinaturas
                .iter()
                .map(|(usuario, a)| {
                    let trilha = TrilhaRemota {
                        conectado: a.estado == EstadoDaConexao::Conectada,
                        falhou: a.falhou,
                        com_video: a.tem_video,
                    };
                    (*usuario, trilha)
                })
                .collect(),
        }
    }
}

struct Publicacao {
    id: u64,
    conexao: Arc<dyn Conexao>,
    recurso: Option<Url>,
    estado: EstadoDaConexao,
}

struct Assinatura {
    id: u64,
    com_video: bool,
    conexao: Option<Arc<dyn Conexao>>,
    recurso: Option<Url>,
    estado: EstadoDaConexao,
    falhou: bool,
    /// A resposta do MediaMTX diz que vem vídeo.
    espera_video: bool,
    tem_video: bool,
}

/// O que sai do estado para ser solto fora da trava.
struct Soltos {
    conexoes: Vec<Arc<dyn Conexao>>,
    recursos: Vec<Url>,
}

impl MidiaWebRtc {
    /// `rt`: o runtime das tarefas da mídia (a rede, as esperas, as repetições).
    pub fn new(
        motor: Arc<dyn Motor>,
        whip: Arc<dyn Sinalizacao>,
        ice: Arc<dyn FonteDoIce>,
        rt: Handle,
        config: ConfigDaMidia,
    ) -> Self {
        Self {
            interno: Arc::new(Interno {
                motor,
                whip,
                ice,
                rt,
                config: Mutex::new(config),
                estado: Mutex::new(Estado::default()),
                trilhas: watch::Sender::new(TrilhasDaChamada::default()),
            }),
        }
    }

    /// Quem está assinado e em que estado (para a tela da chamada).
    pub fn trilhas(&self) -> watch::Receiver<TrilhasDaChamada> {
        self.interno.trilhas.subscribe()
    }

    /// Abre o microfone e, com `video`, a câmera. Sem câmera, fica só com o áudio; sem microfone,
    /// [`MidiaAberta::Nenhuma`], e a câmera nem abre (a chamada só recebe).
    pub async fn abrir_local(&self, video: bool) -> MidiaAberta {
        let i = &self.interno;
        let (s, ja_microfone, ja_camera) = {
            let e = i.trava();
            (e.sessao, e.microfone, e.camera)
        };
        let microfone = ja_microfone || i.motor.abrir_microfone(&i.config());
        // Sem microfone, a chamada não transmite (o gerenciador não publica a `Nenhuma`): a câmera
        // nem abre.
        let camera = ja_camera || (video && microfone && i.motor.abrir_camera(&i.config()));
        {
            let mut e = i.trava();
            if e.sessao == s {
                e.microfone = microfone;
                e.camera = camera;
            }
        }
        if microfone {
            tracing::info!(
                "mídia local: microfone aberto{}, câmera {}",
                if ja_microfone { " (já estava)" } else { "" },
                if camera {
                    "aberta"
                } else if video {
                    "não abriu"
                } else {
                    "não pedida"
                }
            );
        } else {
            tracing::warn!("mídia local: o microfone não abriu; a chamada fica só recebendo");
        }
        match (microfone, camera) {
            (false, _) => MidiaAberta::Nenhuma,
            (true, false) => MidiaAberta::Audio,
            (true, true) => MidiaAberta::AudioVideo,
        }
    }

    /// Publica a mídia local em `call-<chamada>-u-<eu>`. Com essa publicação no ar (ou a caminho),
    /// não publica de novo (S48).
    pub async fn publicar(&self, chamada_id: i64, eu: i64) -> Result<(), FalhaWebRtc> {
        let i = &self.interno;
        let s = {
            let mut e = i.trava();
            let mesma = e.chamada_id == chamada_id && e.eu == eu;
            let no_ar = e
                .publicacao
                .as_ref()
                .is_some_and(|p| !matches!(p.estado, EstadoDaConexao::Falhou | EstadoDaConexao::Fechada));
            if mesma && (e.publicando || no_ar) {
                tracing::debug!(
                    chamada = chamada_id,
                    "a publicação já está no ar ou a caminho: não publica de novo"
                );
                return Ok(());
            }
            e.chamada_id = chamada_id;
            e.eu = eu;
            e.publicando = true;
            e.sessao
        };
        let interno = Arc::clone(i);
        i.na_vez(s, async move {
            let resultado = interno.publicar_agora(s).await;
            interno.parar_de_publicar(s);
            resultado
        })
        .await
    }

    /// Deixa assinados exatamente estes `participantes`: assina quem falta, solta quem saiu e refaz
    /// quem falhou ou está sem vídeo numa chamada que passou a ter vídeo.
    pub async fn sincronizar(
        &self,
        chamada_id: i64,
        participantes: BTreeSet<i64>,
        com_video: bool,
    ) -> Result<(), FalhaWebRtc> {
        let i = &self.interno;
        let (sair, assinar, s) = {
            let mut e = i.trava();
            e.chamada_id = chamada_id;
            // A chamada não volta de vídeo para áudio: um sincronizar ainda em áudio, no meio do
            // ativar o vídeo, não desfaz o vídeo.
            if com_video {
                e.com_video = true;
            }
            let sair: Vec<i64> = e
                .assinaturas
                .keys()
                .filter(|u| !participantes.contains(u))
                .copied()
                .collect();
            let assinar: Vec<i64> = participantes
                .iter()
                .filter(|u| match e.assinaturas.get(u) {
                    None => true,
                    Some(a) => a.falhou || (com_video && !a.com_video),
                })
                .copied()
                .collect();
            (sair, assinar, e.sessao)
        };
        for usuario in sair {
            i.soltar(usuario);
        }
        for usuario in assinar {
            i.assinar(usuario, s);
        }
        Ok(())
    }

    /// Refaz a assinatura de um participante (ele republicou: ligou o vídeo).
    pub async fn reassinar(&self, usuario_id: i64) -> Result<(), FalhaWebRtc> {
        let s = self.interno.trava().sessao;
        self.interno.assinar(usuario_id, s);
        Ok(())
    }

    /// Solta a assinatura de quem saiu.
    pub fn desconectar(&self, usuario_id: i64) {
        self.interno.soltar(usuario_id);
    }

    /// Passa a chamada para vídeo: abre a câmera, republica com ela (se abriu) e assina todos de
    /// novo, com vídeo. Com `transmitir` falso, a câmera fica desligada (só assiste). Devolve se
    /// conseguiu a câmera.
    pub async fn ativar_video(
        &self,
        transmitir: bool,
        ao_etapa: Arc<dyn Fn(EtapaDoVideo) + Send + Sync>,
    ) -> Result<bool, FalhaWebRtc> {
        let interno = Arc::clone(&self.interno);
        let s = interno.trava().sessao;
        let i = Arc::clone(&interno);
        interno
            .na_vez(s, async move {
                ao_etapa(EtapaDoVideo::Camera);
                let ja = i.trava().camera;
                let camera = ja || i.motor.abrir_camera(&i.config());
                if camera && !transmitir {
                    i.motor.camera(false);
                }
                let (publicar, assinados) = {
                    let mut e = i.trava();
                    if e.sessao != s {
                        return Err(Parou::Cancelada.para_falha());
                    }
                    e.camera = camera;
                    e.com_video = true;
                    let publicar = camera && !e.publicando && e.publicacao.is_some();
                    if publicar {
                        e.publicando = true;
                    }
                    (publicar, e.assinaturas.keys().copied().collect::<Vec<_>>())
                };
                if publicar {
                    ao_etapa(EtapaDoVideo::Enviando);
                    if let Err(falha) = i.publicar_agora(s).await {
                        tracing::warn!("republicar com o vídeo falhou: {falha}");
                    }
                    i.parar_de_publicar(s);
                }
                ao_etapa(EtapaDoVideo::Recebendo);
                let tarefas: Vec<_> = assinados.into_iter().filter_map(|u| i.assinar(u, s)).collect();
                let _ = tokio::time::timeout(ESPERA_ASSINATURAS, async {
                    for tarefa in tarefas {
                        let _ = tarefa.await;
                    }
                })
                .await;
                Ok(camera)
            })
            .await
    }

    /// A qualidade de agora (a do começo, ou a última aplicada).
    pub fn config(&self) -> ConfigDaMidia {
        self.interno.config()
    }

    /// A qualidade que a pessoa escolheu durante a chamada (TODO 8.14, o `aplicarConfigAoVivo` do
    /// web): vale na hora. Os tetos do envio (o bitrate do Opus, os quadros e a banda do vídeo) vão
    /// ao `RtpSender` da publicação no ar; o estéreo vai na oferta, então só na próxima publicação;
    /// o microfone e a câmera abertos ficam como estão (a trilha do ADM da libwebrtc 0.4.0 liga o
    /// eco, o ruído e o ganho juntos, e a câmera ainda não é capturada: TODO 6.18) e leem a nova ao
    /// abrir de novo. A mesma de agora não faz nada.
    pub fn aplicar_config(&self, nova: ConfigDaMidia) {
        let i = &self.interno;
        let antes = {
            let mut atual = i.config.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::replace(&mut *atual, nova)
        };
        let mudancas = nova.mudancas_desde(&antes);
        if !mudancas.alguma() {
            return;
        }
        let conexao = i.trava().publicacao.as_ref().map(|p| Arc::clone(&p.conexao));
        tracing::info!(
            limites = mudancas.limites,
            microfone = mudancas.microfone,
            camera = mudancas.camera,
            estereo_na_proxima = mudancas.estereo_na_proxima,
            no_ar = conexao.is_some(),
            "a qualidade da chamada mudou"
        );
        if mudancas.limites
            && let Some(conexao) = conexao
        {
            // Fora da trava: a libwebrtc pode avisar o estado de dentro do `set_parameters`.
            conexao.aplicar_limites(&nova);
        }
    }

    /// O mudo: a trilha continua, sem mandar som.
    pub fn microfone(&self, ligado: bool) {
        if self.interno.trava().microfone {
            self.interno.motor.microfone(ligado);
        }
    }

    pub fn camera(&self, ligada: bool) {
        if self.interno.trava().camera {
            self.interno.motor.camera(ligada);
        }
    }

    /// O som dos outros (TODO 6.14 e 6.15, CHA-23; o `saidaAudioMutada` do web): desligado, nada
    /// das assinaturas sai no alto-falante, e elas continuam (os outros seguem me ouvindo, e eu
    /// volto a ouvi-los sem assinar de novo). Vale para as assinaturas de agora e para as que vierem
    /// (quem entrar depois, a refeita). O som toca pelo ADM da libwebrtc, no processo: nada aqui
    /// depende da janela da chamada aberta, à mostra ou focada.
    pub fn som(&self, ligado: bool) {
        let i = &self.interno;
        let conexoes: Vec<Arc<dyn Conexao>> = {
            let mut e = i.trava();
            e.som_desligado = !ligado;
            e.assinaturas.values().filter_map(|a| a.conexao.clone()).collect()
        };
        // Fora da trava: a libwebrtc pode avisar de dentro do `set_enabled`.
        for conexao in conexoes {
            conexao.som(ligado);
        }
    }

    /// O som dos outros está ligado ([`Self::som`]).
    pub fn som_ligado(&self) -> bool {
        !self.interno.trava().som_desligado
    }

    /// O áudio que a publicação está mandando (as estatísticas dela; registro `2026-11-28-62`).
    /// `None` sem publicação conectada ou sem as estatísticas: não dá para dizer.
    pub async fn audio_enviado(&self) -> Option<AudioEnviado> {
        let conexao = {
            let e = self.interno.trava();
            e.publicacao
                .as_ref()
                .filter(|p| p.estado == EstadoDaConexao::Conectada)
                .map(|p| Arc::clone(&p.conexao))?
        };
        // Fora da trava: a libwebrtc responde numa thread dela.
        conexao.audio_enviado().await
    }

    /// O `DELETE` das sessões WHIP e WHEP (pelo `Location` de cada uma). Dispara e não espera.
    pub fn apagar_os_recursos(&self) {
        let i = &self.interno;
        let recursos: Vec<Url> = {
            let mut e = i.trava();
            let mut recursos: Vec<Url> = e
                .publicacao
                .as_mut()
                .and_then(|p| p.recurso.take())
                .into_iter()
                .collect();
            recursos.extend(e.assinaturas.values_mut().filter_map(|a| a.recurso.take()));
            recursos
        };
        for recurso in recursos {
            i.excluir_depois(recurso);
        }
    }

    /// Solta tudo: aborta o que estiver em andamento, fecha as conexões (com o `DELETE` das sessões
    /// que ainda tiverem), o microfone e a câmera. Idempotente.
    pub fn encerrar(&self) {
        let i = &self.interno;
        let (trabalhos, soltos) = {
            let mut e = i.trava();
            let sessao = e.sessao + 1;
            let proximo_id = e.proximo_id;
            let anterior = std::mem::replace(
                &mut *e,
                Estado {
                    sessao,
                    proximo_id,
                    ..Estado::default()
                },
            );
            let mut soltos = Soltos {
                conexoes: Vec::new(),
                recursos: Vec::new(),
            };
            if let Some(p) = anterior.publicacao {
                soltos.conexoes.push(p.conexao);
                soltos.recursos.extend(p.recurso);
            }
            for a in anterior.assinaturas.into_values() {
                soltos.conexoes.extend(a.conexao);
                soltos.recursos.extend(a.recurso);
            }
            (anterior.trabalhos, soltos)
        };
        for trabalho in trabalhos {
            trabalho.abort();
        }
        i.soltar_fora_da_trava(soltos);
        i.motor.fechar_local();
        i.trilhas.send_replace(TrilhasDaChamada::default());
    }
}

impl Interno {
    /// A qualidade de agora.
    fn config(&self) -> ConfigDaMidia {
        *self.config.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn trava(&self) -> MutexGuard<'_, Estado> {
        // Um aviso que entrou em pânico no meio não deixa o estado pela metade: cada passo só muda
        // campos inteiros.
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Roda `tarefa` como trabalho da sessão `s` e espera o resultado: encerrar a aborta.
    async fn na_vez<T: Send + 'static>(
        &self,
        s: u64,
        tarefa: impl Future<Output = Result<T, FalhaWebRtc>> + Send + 'static,
    ) -> Result<T, FalhaWebRtc> {
        match self.no_trabalho(s, tarefa) {
            Some(tarefa) => match tarefa.await {
                Ok(resultado) => resultado,
                Err(_) => Err(Parou::Cancelada.para_falha()),
            },
            None => Err(Parou::Cancelada.para_falha()),
        }
    }

    /// Uma tarefa da sessão `s` (abortada ao encerrar); `None` se a sessão já é outra.
    fn no_trabalho<T: Send + 'static>(
        &self,
        s: u64,
        tarefa: impl Future<Output = T> + Send + 'static,
    ) -> Option<JoinHandle<T>> {
        let mut e = self.trava();
        if e.sessao != s {
            return None;
        }
        let tarefa = self.rt.spawn(tarefa);
        e.trabalhos.retain(|t| !t.is_finished());
        e.trabalhos.push(tarefa.abort_handle());
        Some(tarefa)
    }

    /// O `DELETE` fora da sessão: termina mesmo depois de encerrar.
    fn excluir_depois(&self, recurso: Url) {
        let whip = Arc::clone(&self.whip);
        self.rt.spawn(async move { whip.encerrar(recurso).await });
    }

    fn soltar_fora_da_trava(&self, soltos: Soltos) {
        for recurso in soltos.recursos {
            self.excluir_depois(recurso);
        }
        for conexao in soltos.conexoes {
            conexao.fechar();
        }
    }

    fn publicar_trilhas(&self) {
        let trilhas = self.trava().trilhas();
        self.trilhas.send_if_modified(|atual| {
            let mudou = *atual != trilhas;
            *atual = trilhas;
            mudou
        });
    }

    // --- Publicação (WHIP) ---

    fn parar_de_publicar(&self, s: u64) {
        let mut e = self.trava();
        if e.sessao == s {
            e.publicando = false;
        }
    }

    /// Publica agora, descartando a publicação anterior (o `DELETE` dela) antes. Quem chama marca o
    /// `publicando`.
    async fn publicar_agora(self: &Arc<Self>, s: u64) -> Result<(), FalhaWebRtc> {
        let resultado = self.publicar_agora_ou_parar(s).await;
        resultado.map_err(Parou::para_falha)
    }

    async fn publicar_agora_ou_parar(self: &Arc<Self>, s: u64) -> Result<(), Parou> {
        let (tem_algo, chamada_id, eu) = {
            let e = self.trava();
            if e.sessao != s {
                return Err(Parou::Cancelada);
            }
            (e.microfone || e.camera, e.chamada_id, e.eu)
        };
        if !tem_algo {
            return Err(FalhaWebRtc("nada para publicar (sem microfone e sem câmera)".into()).into());
        }
        tracing::info!(chamada = chamada_id, "publicando");
        let ice = self.ice.buscar().await;
        let (id, anterior) = {
            let mut e = self.trava();
            if e.sessao != s {
                return Err(Parou::Cancelada);
            }
            let anterior = e.publicacao.take();
            (e.novo_id(), anterior)
        };
        if let Some(anterior) = anterior {
            self.soltar_fora_da_trava(Soltos {
                conexoes: vec![anterior.conexao],
                recursos: anterior.recurso.into_iter().collect(),
            });
        }
        let pedido = PedidoDeConexao {
            ice,
            tipo: TipoDeConexao::Publicacao {
                estereo: self.config().qualidade_audio.estereo(),
            },
            avisos: self.avisos_da_publicacao(s, id),
            rotulo: "publicação".into(),
        };
        let conexao = self.motor.conexao(pedido)?;
        {
            let mut e = self.trava();
            if e.sessao != s {
                drop(e);
                conexao.fechar();
                return Err(Parou::Cancelada);
            }
            e.publicacao = Some(Publicacao {
                id,
                conexao: Arc::clone(&conexao),
                recurso: None,
                estado: EstadoDaConexao::Nova,
            });
        }
        let resultado = self.negociar_publicacao(s, id, &conexao, chamada_id, eu).await;
        if let Err(Parou::Falhou(_)) = &resultado {
            // A que não deu certo sai, para o próximo `publicar` poder tentar.
            let anterior = {
                let mut e = self.trava();
                match e.publicacao_atual(s, id) {
                    Some(_) => e.publicacao.take(),
                    None => None,
                }
            };
            if let Some(p) = anterior {
                self.soltar_fora_da_trava(Soltos {
                    conexoes: vec![p.conexao],
                    recursos: p.recurso.into_iter().collect(),
                });
            }
        }
        resultado
    }

    async fn negociar_publicacao(
        self: &Arc<Self>,
        s: u64,
        id: u64,
        conexao: &Arc<dyn Conexao>,
        chamada_id: i64,
        eu: i64,
    ) -> Result<(), Parou> {
        let oferta = conexao.oferta().await?;
        self.conferir_publicacao(s, id)?;
        let inicio = tokio::time::Instant::now();
        let sessao = self
            .whip
            .publicar(&caminho_stream(chamada_id, eu), &oferta)
            .await
            .map_err(|falha| FalhaWebRtc(format!("WHIP: {falha}")))?;
        {
            let mut e = self.trava();
            match e.publicacao_atual(s, id) {
                Some(p) => p.recurso = sessao.recurso.clone(),
                None => {
                    drop(e);
                    if let Some(recurso) = sessao.recurso {
                        self.excluir_depois(recurso);
                    }
                    return Err(Parou::Cancelada);
                }
            }
        }
        tracing::info!(
            "publicação: o WHIP respondeu em {} ms (candidatos do MediaMTX: {})",
            inicio.elapsed().as_millis(),
            crate::coleta::resumo_dos_candidatos(candidatos_do_sdp(&sessao.resposta))
        );
        conexao.aplicar_resposta(sessao.resposta).await?;
        self.conferir_publicacao(s, id)?;
        conexao.aplicar_limites(&self.config());
        self.vigiar_publicacao(s, id);
        Ok(())
    }

    fn conferir_publicacao(&self, s: u64, id: u64) -> Result<(), Parou> {
        match self.trava().publicacao_atual(s, id) {
            Some(_) => Ok(()),
            None => Err(Parou::Cancelada),
        }
    }

    fn avisos_da_publicacao(self: &Arc<Self>, s: u64, id: u64) -> AvisosDaConexao {
        let fraco: Weak<Self> = Arc::downgrade(self);
        AvisosDaConexao {
            ao_mudar: Arc::new(move |estado| {
                if let Some(i) = fraco.upgrade() {
                    i.ao_mudar_publicacao(s, id, estado);
                }
            }),
            ao_video: Arc::new(|| {}),
        }
    }

    fn ao_mudar_publicacao(self: &Arc<Self>, s: u64, id: u64, estado: EstadoDaConexao) {
        tracing::info!("publicação: conexão {estado:?}");
        {
            let mut e = self.trava();
            let Some(p) = e.publicacao_atual(s, id) else {
                return;
            };
            p.estado = estado;
            if estado == EstadoDaConexao::Conectada {
                e.publicacao_refeitas = 0;
            }
        }
        match estado {
            EstadoDaConexao::Falhou => self.republicar(s, id, Duration::ZERO, "falhou".into()),
            EstadoDaConexao::Desconectada => self.republicar(s, id, ESPERA_RECONEXAO, "caiu".into()),
            _ => {}
        }
    }

    /// Sem conectar no prazo depois da resposta do WHIP, publica de novo (presa em "conectando", a
    /// conexão só cairia depois de ~18 s, e ninguém ouviria: registro do Kotlin de 2026-11-10).
    fn vigiar_publicacao(self: &Arc<Self>, s: u64, id: u64) {
        let prazo = prazo_para_conectar(self.trava().publicacao_refeitas);
        let i = Arc::clone(self);
        self.no_trabalho(s, async move {
            tokio::time::sleep(prazo).await;
            {
                let mut e = i.trava();
                let publicando = e.publicando;
                let Some(p) = e.publicacao_atual(s, id) else {
                    return;
                };
                if p.estado == EstadoDaConexao::Conectada || publicando {
                    return;
                }
                e.publicacao_refeitas += 1;
            }
            let motivo = format!("não conectou em {} ms desde a resposta", prazo.as_millis());
            i.republicar(s, id, Duration::ZERO, motivo);
        });
    }

    /// A publicação caiu ou não conectou: publica de novo (como o web), só se ela ainda for a atual e
    /// não tiver voltado.
    fn republicar(self: &Arc<Self>, s: u64, id: u64, espera: Duration, motivo: String) {
        let i = Arc::clone(self);
        self.no_trabalho(s, async move {
            tokio::time::sleep(espera).await;
            {
                let mut e = i.trava();
                let publicando = e.publicando;
                let Some(p) = e.publicacao_atual(s, id) else {
                    return;
                };
                if p.estado == EstadoDaConexao::Conectada || publicando {
                    return;
                }
                e.publicando = true;
            }
            tracing::warn!("publicação {motivo}; publicando de novo");
            if let Err(falha) = i.publicar_agora(s).await {
                tracing::warn!("republicar falhou: {falha}");
            }
            i.parar_de_publicar(s);
        });
    }

    // --- Assinaturas (WHEP) ---

    /// Assina `usuario` de novo (a anterior, se houver, sai). Devolve a tarefa da conexão.
    fn assinar(self: &Arc<Self>, usuario: i64, s: u64) -> Option<JoinHandle<()>> {
        let (id, anterior) = {
            let mut e = self.trava();
            if e.sessao != s {
                return None;
            }
            let id = e.novo_id();
            let com_video = e.com_video;
            let anterior = e.assinaturas.insert(
                usuario,
                Assinatura {
                    id,
                    com_video,
                    conexao: None,
                    recurso: None,
                    estado: EstadoDaConexao::Nova,
                    falhou: false,
                    espera_video: false,
                    tem_video: false,
                },
            );
            (id, anterior)
        };
        if let Some(a) = anterior {
            self.soltar_fora_da_trava(Soltos {
                conexoes: a.conexao.into_iter().collect(),
                recursos: a.recurso.into_iter().collect(),
            });
        }
        let i = Arc::clone(self);
        let tarefa = self.no_trabalho(s, async move {
            match i.conectar_assinatura(usuario, id, s).await {
                Ok(()) | Err(Parou::Cancelada) => {}
                Err(Parou::Falhou(falha)) => {
                    tracing::warn!("a assinatura de {usuario} falhou: {falha}");
                    if let Some(a) = i.trava().assinatura_atual(s, usuario, id) {
                        a.falhou = true;
                    }
                    i.publicar_trilhas();
                }
            }
        });
        self.publicar_trilhas();
        tarefa
    }

    async fn conectar_assinatura(self: &Arc<Self>, usuario: i64, id: u64, s: u64) -> Result<(), Parou> {
        let (chamada_id, com_video) = {
            let mut e = self.trava();
            let chamada_id = e.chamada_id;
            let a = e.assinatura_atual(s, usuario, id).ok_or(Parou::Cancelada)?;
            (chamada_id, a.com_video)
        };
        tracing::info!(
            "assinando {usuario} na chamada {chamada_id} ({})",
            if com_video { "com vídeo" } else { "só áudio" }
        );
        let ice = self.ice.buscar().await;
        self.conferir_assinatura(s, usuario, id)?;
        let pedido = PedidoDeConexao {
            ice,
            tipo: TipoDeConexao::Assinatura { video: com_video },
            avisos: self.avisos_da_assinatura(s, usuario, id),
            rotulo: format!("assinatura de {usuario}"),
        };
        let conexao = self.motor.conexao(pedido)?;
        // O som dos outros (CHA-23) antes da resposta: a trilha que chegar já nasce como está.
        let som_antes = !self.trava().som_desligado;
        conexao.som(som_antes);
        let som_agora = {
            // Registrada antes da resposta: as trilhas que chegam já têm onde ficar (#10 do Kotlin).
            let mut e = self.trava();
            let som_agora = !e.som_desligado;
            match e.assinatura_atual(s, usuario, id) {
                Some(a) => a.conexao = Some(Arc::clone(&conexao)),
                None => {
                    drop(e);
                    conexao.fechar();
                    return Err(Parou::Cancelada);
                }
            }
            som_agora
        };
        // O `som` que veio no meio não viu esta conexão ainda.
        if som_agora != som_antes {
            conexao.som(som_agora);
        }
        let oferta = conexao.oferta().await?;
        self.conferir_assinatura(s, usuario, id)?;
        let (tentativas, intervalo) = if com_video {
            (TENTATIVAS_VIDEO, INTERVALO_VIDEO)
        } else {
            (TENTATIVAS_AUDIO, INTERVALO_AUDIO)
        };
        let caminho = caminho_stream(chamada_id, usuario);
        let mut resposta = None;
        for tentativa in 1..=tentativas {
            let volta = self.whip.assinar(&caminho, &oferta).await;
            if self.conferir_assinatura(s, usuario, id).is_err() {
                if let Ok(sessao) = volta
                    && let Some(recurso) = sessao.recurso
                {
                    self.excluir_depois(recurso);
                }
                return Err(Parou::Cancelada);
            }
            match volta {
                Ok(sessao) => {
                    tracing::info!("assinatura de {usuario}: o WHEP respondeu na tentativa {tentativa}");
                    resposta = Some(sessao);
                    break;
                }
                Err(falha) => {
                    tracing::debug!(
                        "assinatura de {usuario}: tentativa {tentativa} de {tentativas} sem resposta ({falha})"
                    );
                    tokio::time::sleep(intervalo).await;
                }
            }
        }
        let Some(sessao) = resposta else {
            return Err(FalhaWebRtc(format!("o WHEP de {usuario} não respondeu em {tentativas} tentativas")).into());
        };
        {
            let mut e = self.trava();
            let a = e.assinatura_atual(s, usuario, id).ok_or(Parou::Cancelada)?;
            a.recurso = sessao.recurso.clone();
            a.espera_video = com_video && sdp_envia_video(&sessao.resposta);
        }
        tracing::debug!(
            "assinatura de {usuario}: candidatos do MediaMTX: {}",
            crate::coleta::resumo_dos_candidatos(candidatos_do_sdp(&sessao.resposta))
        );
        conexao.aplicar_resposta(sessao.resposta).await?;
        self.conferir_assinatura(s, usuario, id)?;
        self.vigiar_assinatura(s, usuario, id);
        Ok(())
    }

    fn conferir_assinatura(&self, s: u64, usuario: i64, id: u64) -> Result<(), Parou> {
        match self.trava().assinatura_atual(s, usuario, id) {
            Some(_) => Ok(()),
            None => Err(Parou::Cancelada),
        }
    }

    fn avisos_da_assinatura(self: &Arc<Self>, s: u64, usuario: i64, id: u64) -> AvisosDaConexao {
        let fraco: Weak<Self> = Arc::downgrade(self);
        let fraco_video = Weak::clone(&fraco);
        AvisosDaConexao {
            ao_mudar: Arc::new(move |estado| {
                if let Some(i) = fraco.upgrade() {
                    i.ao_mudar_assinatura(s, usuario, id, estado);
                }
            }),
            ao_video: Arc::new(move || {
                if let Some(i) = fraco_video.upgrade() {
                    i.ao_receber_video(s, usuario, id);
                }
            }),
        }
    }

    /// O vídeo vai para a tela só se o MediaMTX manda vídeo: quem publica só áudio fica com o avatar.
    fn ao_receber_video(&self, s: u64, usuario: i64, id: u64) {
        {
            let mut e = self.trava();
            let Some(a) = e.assinatura_atual(s, usuario, id) else {
                return;
            };
            if !a.espera_video {
                return;
            }
            a.tem_video = true;
        }
        self.publicar_trilhas();
    }

    fn ao_mudar_assinatura(self: &Arc<Self>, s: u64, usuario: i64, id: u64, estado: EstadoDaConexao) {
        tracing::info!("assinatura de {usuario}: conexão {estado:?}");
        let espera_video = {
            let mut e = self.trava();
            let Some(a) = e.assinatura_atual(s, usuario, id) else {
                return;
            };
            a.estado = estado;
            let espera_video = a.espera_video;
            if estado == EstadoDaConexao::Conectada {
                a.falhou = false;
                e.assinatura_refeitas.remove(&usuario);
            }
            espera_video
        };
        self.publicar_trilhas();
        match estado {
            EstadoDaConexao::Conectada if espera_video => {
                // Como o web: conectou e o vídeo não chegou em 5 s → refazer.
                let i = Arc::clone(self);
                self.no_trabalho(s, async move {
                    tokio::time::sleep(ESPERA_VIDEO).await;
                    let sem_video = i.trava().assinatura_atual(s, usuario, id).is_some_and(|a| !a.tem_video);
                    if sem_video {
                        tracing::warn!("assinatura de {usuario}: conectou e o vídeo não veio; assinando de novo");
                        i.assinar(usuario, s);
                    }
                });
            }
            // O ICE falhou: refaz só esta conexão.
            EstadoDaConexao::Falhou => self.refazer(s, usuario, id, "falhou"),
            EstadoDaConexao::Desconectada => self.refazer(s, usuario, id, "caiu"),
            _ => {}
        }
    }

    fn refazer(self: &Arc<Self>, s: u64, usuario: i64, id: u64, motivo: &'static str) {
        let i = Arc::clone(self);
        self.no_trabalho(s, async move {
            tokio::time::sleep(ESPERA_RECONEXAO).await;
            {
                let mut e = i.trava();
                let Some(a) = e.assinatura_atual(s, usuario, id) else {
                    return;
                };
                if a.estado == EstadoDaConexao::Conectada {
                    return;
                }
                a.falhou = true;
            }
            i.publicar_trilhas();
            tracing::warn!("assinatura de {usuario} {motivo}; assinando de novo");
            i.assinar(usuario, s);
        });
    }

    /// Como a [`Self::vigiar_publicacao`]: sem conectar no prazo depois da resposta do WHEP, assina de
    /// novo.
    fn vigiar_assinatura(self: &Arc<Self>, s: u64, usuario: i64, id: u64) {
        let refeitas = self.trava().assinatura_refeitas.get(&usuario).copied().unwrap_or(0);
        let prazo = prazo_para_conectar(refeitas);
        let i = Arc::clone(self);
        self.no_trabalho(s, async move {
            tokio::time::sleep(prazo).await;
            {
                let mut e = i.trava();
                let conectada = match e.assinatura_atual(s, usuario, id) {
                    None => return,
                    Some(a) => a.estado == EstadoDaConexao::Conectada,
                };
                if conectada {
                    return;
                }
                e.assinatura_refeitas.insert(usuario, refeitas + 1);
            }
            tracing::warn!(
                "assinatura de {usuario} não conectou em {} ms desde a resposta; assinando de novo",
                prazo.as_millis()
            );
            i.assinar(usuario, s);
        });
    }

    fn soltar(&self, usuario: i64) {
        let anterior = {
            let mut e = self.trava();
            e.assinatura_refeitas.remove(&usuario);
            e.assinaturas.remove(&usuario)
        };
        if let Some(a) = anterior {
            self.soltar_fora_da_trava(Soltos {
                conexoes: a.conexao.into_iter().collect(),
                recursos: a.recurso.into_iter().collect(),
            });
        }
        self.publicar_trilhas();
    }
}

/// As linhas `a=candidate:` de um SDP (a resposta do MediaMTX), para o resumo do registro.
fn candidatos_do_sdp(sdp: &str) -> impl Iterator<Item = &str> {
    sdp.lines().map(str::trim).filter(|l| l.starts_with("a=candidate:"))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_prazo_para_conectar_cresce_a_cada_vez_refeita() {
        let prazos: Vec<_> = (0..5).map(prazo_para_conectar).collect();
        assert_eq!(prazos, [3, 6, 10, 10, 10].map(Duration::from_secs));
    }
}

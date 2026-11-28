//! Os falsos das peças da chamada, para os testes deste crate e do app (a regra do responsável:
//! nenhum teste toca, abre o microfone ou a câmera, mostra toast ou janela, nem liga de verdade).
//! Cada falso anota o que fez num [`Diario`] em comum, na ordem, com o nome da peça na frente: o
//! teste do `encerrar` confere a ordem do doc 07 §3.6 por ele, e o [`Diario::de`] dá as linhas de
//! uma peça só (como o `acoes` e o `chamadas` dos falsos do Kotlin).
//!
//! As linhas: `midia: abrir video=true`, `midia: publicar 20`, `midia: sincronizar [8, 9]`,
//! `midia: apagar_os_recursos`, `midia: encerrar`, `toque: tocar recebida`, `toque: parar`,
//! `toasts: fechar`, `janelas: fechar (fase ativa)`, `remoto: dados 20`,
//! `remoto: recusar 20 nao_atendeu`, `sinal: 20 vendo 8`...

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada};
use conversa_rede::ErroApi;
use serde_json::{Map, Value};
use tokio::sync::watch;

use crate::estado::{EstadoChamada, EtapaVideo, FonteDeTela, MidiaLocal, TipoDeFonte};
use crate::microfone::AudioDoMicrofone;
use crate::pecas::{
    AoEtapa, CapturaDeTela, FalhaDaMidia, Futuro, JanelasChamada, MidiaChamada, SinaisDaChamada, ToastsChamada, Toque,
    ToqueChamada,
};
use crate::remoto::ChamadasRemotas;

fn travar<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn lista(ids: impl IntoIterator<Item = i64>) -> String {
    let mut ids: Vec<i64> = ids.into_iter().collect();
    ids.sort_unstable();
    let textos: Vec<String> = ids.iter().map(i64::to_string).collect();
    format!("[{}]", textos.join(", "))
}

/// O que os falsos fizeram, na ordem. Clonar é barato (os clones são o mesmo diário).
#[derive(Debug, Clone, Default)]
pub struct Diario(Arc<Mutex<Vec<String>>>);

impl Diario {
    pub fn anotar(&self, linha: impl Into<String>) {
        travar(&self.0).push(linha.into());
    }

    /// Todas as linhas, com o nome da peça.
    pub fn linhas(&self) -> Vec<String> {
        travar(&self.0).clone()
    }

    /// As linhas da `peca` (`"midia"`, `"remoto"`, `"toque"`...), sem o nome dela.
    pub fn de(&self, peca: &str) -> Vec<String> {
        let prefixo = format!("{peca}: ");
        travar(&self.0)
            .iter()
            .filter_map(|linha| linha.strip_prefix(&prefixo).map(str::to_owned))
            .collect()
    }

    pub fn limpar(&self) {
        travar(&self.0).clear();
    }
}

/// Uma porta que segura quem chega até ser aberta (a resposta lenta do servidor, a publicação
/// lenta). Começa aberta.
#[derive(Debug)]
pub struct Portao(watch::Sender<bool>);

impl Default for Portao {
    fn default() -> Self {
        Self(watch::Sender::new(true))
    }
}

impl Portao {
    pub fn fechar(&self) {
        self.0.send_replace(false);
    }

    pub fn abrir(&self) {
        self.0.send_replace(true);
    }

    /// Espera a porta abrir.
    pub async fn passar(&self) {
        let mut aberto = self.0.subscribe();
        let _ = aberto.wait_for(|aberto| *aberto).await;
    }
}

/// O que a mídia falsa consegue.
#[derive(Debug, Clone)]
pub struct ConfigDaMidiaFalsa {
    /// O que o computador tem: com a câmera, o `abrir` sem vídeo dá só o áudio.
    pub local: MidiaLocal,
    pub publicar_falha: bool,
    /// O que o `ativar_video` devolve (conseguiu a câmera).
    pub camera_no_video: bool,
    /// Faz o papel da `MidiaAusente` (o app até a 6.4): o `ausente` diz `true`.
    pub ausente: bool,
    /// Faz o papel da mídia que prepara a chamada enquanto toca (CHA-27): o `pre_conexao` diz
    /// `true`. Desligado, como a mídia do app hoje (os testes de antes não mudam).
    pub pre_conexao: bool,
    /// O que as estatísticas da publicação dizem ao `audio_enviado` (registro `2026-11-28-62`):
    /// `None`, como a mídia que não sabe dizer (os testes de antes não mudam).
    pub audio: Option<AudioDoMicrofone>,
}

impl Default for ConfigDaMidiaFalsa {
    fn default() -> Self {
        Self {
            local: MidiaLocal::AudioVideo,
            publicar_falha: false,
            camera_no_video: true,
            ausente: false,
            pre_conexao: false,
            audio: None,
        }
    }
}

/// A mídia falsa: o microfone e a câmera "abrem" pelo que o teste diz, e nada sai do computador.
#[derive(Debug)]
pub struct MidiaFalsa {
    diario: Diario,
    config: Mutex<ConfigDaMidiaFalsa>,
    /// Segura o `publicar` (a coleta do ICE demorando).
    pub portao_publicar: Portao,
    /// Segura o `ativar_video` depois da etapa "enviando".
    pub portao_video: Portao,
    /// Segura o `ativar_video` depois da etapa "recebendo".
    pub portao_recebendo: Portao,
    /// Já chegou som de alguém (CHA-27): o [`chegou_audio`](Self::chegou_audio) liga.
    audio_remoto: watch::Sender<bool>,
}

impl MidiaFalsa {
    pub fn new(diario: Diario) -> Self {
        Self {
            diario,
            config: Mutex::new(ConfigDaMidiaFalsa::default()),
            portao_publicar: Portao::default(),
            portao_video: Portao::default(),
            portao_recebendo: Portao::default(),
            audio_remoto: watch::Sender::new(false),
        }
    }

    pub fn configurar(&self, mudar: impl FnOnce(&mut ConfigDaMidiaFalsa)) {
        mudar(&mut travar(&self.config));
    }

    /// O primeiro pacote de áudio de alguém chegou (o `onunmute` do web; CHA-27).
    pub fn chegou_audio(&self) {
        self.audio_remoto.send_replace(true);
    }

    fn anotar(&self, linha: impl AsRef<str>) {
        self.diario.anotar(format!("midia: {}", linha.as_ref()));
    }
}

impl MidiaChamada for MidiaFalsa {
    fn abrir_local(&self, video: bool) -> Futuro<'_, MidiaLocal> {
        Box::pin(async move {
            self.anotar(format!("abrir video={video}"));
            let local = travar(&self.config).local;
            if !video && local == MidiaLocal::AudioVideo {
                MidiaLocal::Audio
            } else {
                local
            }
        })
    }

    fn publicar(&self, chamada_id: i64, _eu: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            self.anotar(format!("publicar {chamada_id}"));
            self.portao_publicar.passar().await;
            if travar(&self.config).publicar_falha {
                return Err(FalhaDaMidia("o WHIP recusou (falso)".into()));
            }
            Ok(())
        })
    }

    fn sincronizar(
        &self,
        _chamada_id: i64,
        participantes: BTreeSet<i64>,
        _com_video: bool,
    ) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            self.anotar(format!("sincronizar {}", lista(participantes)));
            Ok(())
        })
    }

    fn reassinar(&self, usuario_id: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            self.anotar(format!("reassinar {usuario_id}"));
            Ok(())
        })
    }

    fn desconectar(&self, usuario_id: i64) {
        self.anotar(format!("desconectar {usuario_id}"));
    }

    fn ativar_video(&self, transmitir: bool, ao_etapa: AoEtapa) -> Futuro<'_, Result<bool, FalhaDaMidia>> {
        Box::pin(async move {
            self.anotar(format!("ativar_video {transmitir}"));
            ao_etapa(EtapaVideo::Enviando);
            self.portao_video.passar().await;
            ao_etapa(EtapaVideo::Recebendo);
            self.portao_recebendo.passar().await;
            Ok(travar(&self.config).camera_no_video)
        })
    }

    fn microfone(&self, ligado: bool) {
        self.anotar(format!("microfone {ligado}"));
    }

    fn camera(&self, ligada: bool) {
        self.anotar(format!("camera {ligada}"));
    }

    fn som(&self, ligado: bool) {
        self.anotar(format!("som {ligado}"));
    }

    // Sem anotar: o gerenciador lê a cada segundo, e o diário dos testes ficaria cheio.
    fn audio_enviado(&self) -> Futuro<'_, Option<AudioDoMicrofone>> {
        let audio = travar(&self.config).audio;
        Box::pin(async move { audio })
    }

    fn tela(&self, ligada: bool) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            self.anotar(format!("tela {ligada}"));
            Ok(())
        })
    }

    fn apagar_os_recursos(&self) {
        self.anotar("apagar_os_recursos");
    }

    fn encerrar(&self) {
        self.anotar("encerrar");
        // As trilhas recebidas saem junto: a próxima chamada começa sem som de ninguém.
        self.audio_remoto.send_replace(false);
    }

    fn ausente(&self) -> bool {
        travar(&self.config).ausente
    }

    fn pre_conexao(&self) -> bool {
        travar(&self.config).pre_conexao
    }

    fn audio_remoto_chegou(&self) -> bool {
        *self.audio_remoto.borrow()
    }

    fn primeiro_audio_remoto(&self) -> Futuro<'_, ()> {
        let mut chegou = self.audio_remoto.subscribe();
        Box::pin(async move {
            if chegou.wait_for(|chegou| *chegou).await.is_err() {
                std::future::pending::<()>().await;
            }
        })
    }
}

/// O toque falso: nada toca.
#[derive(Debug)]
pub struct ToqueFalso {
    diario: Diario,
    tocando: Mutex<Option<Toque>>,
}

impl ToqueFalso {
    pub fn new(diario: Diario) -> Self {
        Self {
            diario,
            tocando: Mutex::new(None),
        }
    }

    /// O que está "tocando" agora.
    pub fn tocando(&self) -> Option<Toque> {
        *travar(&self.tocando)
    }
}

impl ToqueChamada for ToqueFalso {
    fn tocar(&self, toque: Toque) {
        let nome = match toque {
            Toque::Recebida => "recebida",
            Toque::Chamando => "chamando",
            Toque::Aguardando => "aguardando",
        };
        self.diario.anotar(format!("toque: tocar {nome}"));
        *travar(&self.tocando) = Some(toque);
    }

    fn parar(&self) {
        self.diario.anotar("toque: parar");
        *travar(&self.tocando) = None;
    }
}

/// Os toasts falsos: nenhum aparece.
#[derive(Debug)]
pub struct ToastsFalsos {
    diario: Diario,
}

impl ToastsFalsos {
    pub fn new(diario: Diario) -> Self {
        Self { diario }
    }
}

impl ToastsChamada for ToastsFalsos {
    fn fechar(&self) {
        self.diario.anotar("toasts: fechar");
    }
}

/// As janelas falsas: nenhuma aparece. Ao fechar, anotam a fase que o estado tinha naquela hora
/// (o `encerrar` muda o estado só depois delas).
#[derive(Debug)]
pub struct JanelasFalsas {
    diario: Diario,
    estado: Mutex<Option<watch::Receiver<EstadoChamada>>>,
}

impl JanelasFalsas {
    pub fn new(diario: Diario) -> Self {
        Self {
            diario,
            estado: Mutex::new(None),
        }
    }

    /// O estado que elas olham ao fechar (o do gerenciador).
    pub fn olhar(&self, estado: watch::Receiver<EstadoChamada>) {
        *travar(&self.estado) = Some(estado);
    }
}

impl JanelasChamada for JanelasFalsas {
    fn fechar(&self) {
        let fase = travar(&self.estado).as_ref().map(|e| e.borrow().fase.nome());
        match fase {
            Some(fase) => self.diario.anotar(format!("janelas: fechar (fase {fase})")),
            None => self.diario.anotar("janelas: fechar"),
        }
    }
}

/// O socket falso dos sinais: anota a chamada, o `acao` e o `alvo`; fechado, o sinal "não vai".
#[derive(Debug)]
pub struct SinaisFalsos {
    diario: Diario,
    aberto: Mutex<bool>,
}

impl SinaisFalsos {
    pub fn new(diario: Diario) -> Self {
        Self {
            diario,
            aberto: Mutex::new(true),
        }
    }

    pub fn definir_aberto(&self, aberto: bool) {
        *travar(&self.aberto) = aberto;
    }
}

impl SinaisDaChamada for SinaisFalsos {
    fn enviar_sinal(&self, chamada_id: i64, dados: Map<String, Value>) -> bool {
        let acao = dados.get("acao").and_then(Value::as_str).unwrap_or_default();
        let alvo = dados.get("alvo").map(Value::to_string).unwrap_or_default();
        // O `ativa` do `tela` e do `escolhendo` (6.31): `sinal: 30 tela ativa=true`.
        let ativa = dados
            .get("ativa")
            .map(|ativa| format!("ativa={ativa}"))
            .unwrap_or_default();
        let aberto = *travar(&self.aberto);
        let fechado = if aberto { "" } else { " (fechado)" };
        self.diario
            .anotar(format!("sinal: {chamada_id} {acao} {alvo}{ativa}{fechado}"));
        aberto
    }
}

/// A captura de tela falsa (6.31): as fontes são as que o teste diz (um monitor e uma janela, de
/// começo), e nada é capturado. Anota `captura: fontes`, `captura: iniciar monitor 1 som=false` e
/// `captura: parar`, para o teste conferir que nada é capturado antes da escolha.
#[derive(Debug)]
pub struct CapturaFalsa {
    diario: Diario,
    fontes: Mutex<Vec<FonteDeTela>>,
    falhar: Mutex<bool>,
    ausente: Mutex<bool>,
    /// Segura o `fontes` (a procura demorando).
    pub portao_fontes: Portao,
}

impl CapturaFalsa {
    pub fn new(diario: Diario) -> Self {
        Self {
            diario,
            fontes: Mutex::new(vec![
                FonteDeTela {
                    tipo: TipoDeFonte::Monitor,
                    id: 1,
                    titulo: "Tela 1".into(),
                },
                FonteDeTela {
                    tipo: TipoDeFonte::Janela,
                    id: 501,
                    titulo: "Bloco de Notas".into(),
                },
            ]),
            falhar: Mutex::new(false),
            ausente: Mutex::new(false),
            portao_fontes: Portao::default(),
        }
    }

    /// As fontes que a captura acha.
    pub fn definir_fontes(&self, fontes: Vec<FonteDeTela>) {
        *travar(&self.fontes) = fontes;
    }

    /// O `iniciar` falha (a janela fechou antes de começar).
    pub fn definir_falha(&self, falhar: bool) {
        *travar(&self.falhar) = falhar;
    }

    /// Faz o papel da `CapturaAusente` (o app sem a mídia): o `ausente` diz `true`.
    pub fn definir_ausente(&self, ausente: bool) {
        *travar(&self.ausente) = ausente;
    }
}

impl CapturaDeTela for CapturaFalsa {
    fn fontes(&self) -> Futuro<'_, Vec<FonteDeTela>> {
        Box::pin(async move {
            self.diario.anotar("captura: fontes");
            self.portao_fontes.passar().await;
            travar(&self.fontes).clone()
        })
    }

    fn iniciar(&self, fonte: FonteDeTela, com_som: bool) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            let tipo = match fonte.tipo {
                TipoDeFonte::Monitor => "monitor",
                TipoDeFonte::Janela => "janela",
            };
            self.diario
                .anotar(format!("captura: iniciar {tipo} {} som={com_som}", fonte.id));
            if *travar(&self.falhar) {
                return Err(FalhaDaMidia("a captura não começou (falso)".into()));
            }
            Ok(())
        })
    }

    fn parar(&self) {
        self.diario.anotar("captura: parar");
    }

    fn ausente(&self) -> bool {
        *travar(&self.ausente)
    }

    fn captura_o_som(&self) -> bool {
        true
    }
}

/// Um participante dos testes: `"Usuário <id>"`, sem as datas.
pub fn participante(usuario_id: i64, status: StatusParticipante) -> ParticipanteChamada {
    ParticipanteChamada {
        usuario_id,
        nome: format!("Usuário {usuario_id}"),
        status,
        entrou_em: None,
        saiu_em: None,
        recusou_em: None,
    }
}

/// A chamada com o `status` de `usuario` trocado.
pub fn com_status(chamada: &Chamada, usuario: i64, status: StatusParticipante) -> Chamada {
    let mut nova = chamada.clone();
    for p in nova.participantes.iter_mut().filter(|p| p.usuario_id == usuario) {
        p.status = status;
    }
    nova
}

/// O servidor falso das chamadas (≈ o `RemotoFalso` do `GerenciadorChamadasTest.kt`): o
/// `iniciar` cria a chamada 10 com quem veio (eu "entrou", os outros tocando), o `dados` devolve o
/// que o teste pôs (sem ele, a rede falha), o `adicionar` e o `chamar_novamente` mudam os dados, e
/// o chat é a conversa 77. Os portões seguram as respostas lentas.
#[derive(Debug)]
pub struct RemotoFalso {
    diario: Diario,
    eu: i64,
    dados: Mutex<BTreeMap<i64, Chamada>>,
    falhas: Mutex<FalhasDoRemoto>,
    pub portao_iniciar: Portao,
    pub portao_dados: Portao,
    pub portao_entrar: Portao,
    pub portao_sair: Portao,
    pub portao_cancelar: Portao,
}

/// As recusas do servidor falso.
#[derive(Debug, Clone, Default)]
pub struct FalhasDoRemoto {
    pub iniciar: Option<ErroApi>,
    pub entrar: Option<ErroApi>,
    pub adicionar: Option<ErroApi>,
    pub chamar_novamente: Option<ErroApi>,
}

/// A chamada que o `iniciar` do servidor falso cria.
pub const CHAMADA_INICIADA: i64 = 10;
/// O chat da chamada no servidor falso.
pub const CONVERSA_DO_CHAT: i64 = 77;

fn sem_rede() -> ErroApi {
    ErroApi::SemConexao {
        motivo: "sem rede (falso)".into(),
    }
}

impl RemotoFalso {
    /// O servidor falso de quem é `eu`.
    pub fn new(diario: Diario, eu: i64) -> Self {
        Self {
            diario,
            eu,
            dados: Mutex::new(BTreeMap::new()),
            falhas: Mutex::new(FalhasDoRemoto::default()),
            portao_iniciar: Portao::default(),
            portao_dados: Portao::default(),
            portao_entrar: Portao::default(),
            portao_sair: Portao::default(),
            portao_cancelar: Portao::default(),
        }
    }

    /// Os dados de `chamada.id` passam a ser estes.
    pub fn definir_dados(&self, chamada: Chamada) {
        travar(&self.dados).insert(chamada.id, chamada);
    }

    /// Os dados de agora de `chamada_id`.
    pub fn dados_de(&self, chamada_id: i64) -> Option<Chamada> {
        travar(&self.dados).get(&chamada_id).cloned()
    }

    /// Troca o status de `usuario` nos dados de `chamada_id`.
    pub fn mudar_status(&self, chamada_id: i64, usuario: i64, status: StatusParticipante) {
        let mut dados = travar(&self.dados);
        if let Some(chamada) = dados.get(&chamada_id) {
            let nova = com_status(chamada, usuario, status);
            dados.insert(chamada_id, nova);
        }
    }

    pub fn falhar(&self, mudar: impl FnOnce(&mut FalhasDoRemoto)) {
        mudar(&mut travar(&self.falhas));
    }

    fn anotar(&self, linha: impl AsRef<str>) {
        self.diario.anotar(format!("remoto: {}", linha.as_ref()));
    }
}

impl ChamadasRemotas for RemotoFalso {
    fn iniciar(
        &self,
        tipo: TipoChamada,
        usuarios: Vec<i64>,
        conversa_id: Option<i64>,
    ) -> Futuro<'_, Result<Chamada, ErroApi>> {
        Box::pin(async move {
            let nome_do_tipo = match tipo {
                TipoChamada::Audio => "audio",
                TipoChamada::Video => "video",
            };
            let conversa = conversa_id.map_or_else(|| "-".to_owned(), |c| c.to_string());
            self.anotar(format!(
                "iniciar {nome_do_tipo} {} conversa {conversa}",
                lista(usuarios.iter().copied())
            ));
            self.portao_iniciar.passar().await;
            if let Some(erro) = travar(&self.falhas).iniciar.clone() {
                return Err(erro);
            }
            let nova = Chamada {
                id: CHAMADA_INICIADA,
                tipo,
                status: StatusChamada::Pendente,
                criado_em: None,
                criado_por: Some(self.eu),
                iniciada: None,
                finalizada: None,
                conversa_chat_id: None,
                participantes: usuarios
                    .iter()
                    .map(|&id| {
                        let status = if id == self.eu {
                            StatusParticipante::Entrou
                        } else {
                            StatusParticipante::Pendente
                        };
                        participante(id, status)
                    })
                    .collect(),
            };
            self.definir_dados(nova.clone());
            Ok(nova)
        })
    }

    fn dados(&self, chamada_id: i64) -> Futuro<'_, Result<Chamada, ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("dados {chamada_id}"));
            self.portao_dados.passar().await;
            self.dados_de(chamada_id).ok_or_else(sem_rede)
        })
    }

    fn entrar(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("entrar {chamada_id}"));
            self.portao_entrar.passar().await;
            travar(&self.falhas).entrar.clone().map_or(Ok(()), Err)
        })
    }

    fn recusar(&self, chamada_id: i64, nao_atendeu: bool) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            let sufixo = if nao_atendeu { " nao_atendeu" } else { "" };
            self.anotar(format!("recusar {chamada_id}{sufixo}"));
            Ok(())
        })
    }

    fn sair(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("sair {chamada_id}"));
            self.portao_sair.passar().await;
            Ok(())
        })
    }

    fn cancelar(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("cancelar {chamada_id}"));
            self.portao_cancelar.passar().await;
            Ok(())
        })
    }

    fn anunciar_video(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("video {chamada_id}"));
            Ok(())
        })
    }

    fn adicionar(&self, chamada_id: i64, usuario_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("adicionar {chamada_id} {usuario_id}"));
            if let Some(erro) = travar(&self.falhas).adicionar.clone() {
                return Err(erro);
            }
            if let Some(chamada) = travar(&self.dados).get_mut(&chamada_id) {
                chamada
                    .participantes
                    .push(participante(usuario_id, StatusParticipante::Pendente));
            }
            Ok(())
        })
    }

    fn chamar_novamente(&self, chamada_id: i64, usuario_id: i64) -> Futuro<'_, Result<Chamada, ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("chamar_novamente {chamada_id} {usuario_id}"));
            if let Some(erro) = travar(&self.falhas).chamar_novamente.clone() {
                return Err(erro);
            }
            self.mudar_status(chamada_id, usuario_id, StatusParticipante::Pendente);
            self.dados_de(chamada_id).ok_or_else(sem_rede)
        })
    }

    fn chat(&self, chamada_id: i64) -> Futuro<'_, Result<i64, ErroApi>> {
        Box::pin(async move {
            self.anotar(format!("chat {chamada_id}"));
            Ok(CONVERSA_DO_CHAT)
        })
    }
}

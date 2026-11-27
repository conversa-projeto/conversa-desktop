//! A gravação de voz no campo (TODO 4.9, FC-406, ANX-11; K `feature/chat` `Gravacao.kt`; W
//! `MessageInput.vue`, o "Hold-to-send mic logic", e o `useAudioRecording.ts`): as regras e o
//! [`ControleGravacao`]. A barra no form fica no [`super::barra_de_gravacao`].
//!
//! - **Segurar e soltar envia; o clique curto trava** ([`ao_soltar`], a regra dos 300 ms do web):
//!   apertar o "Gravar áudio" começa a gravar e mostra a barra; soltar depois de [`SEGURAR`] manda
//!   a gravação; antes, a barra fica (travada), com "Descartar", "Pausar gravação", "Ouvir
//!   gravação" (pausada) e "Enviar áudio". Sair de cima do botão segurando também trava (o web
//!   cancela o segurar). O Enter e o Espaço no botão começam já travados (sem segurar).
//! - **Microfone só enquanto grava:** cada trecho abre o microfone e fecha ao pausar, enviar,
//!   descartar ou fechar o chat (o [`GravadorAudio`] do `conversa-midia`). Pausar fecha o trecho;
//!   continuar abre outro; ouvir e enviar juntam os trechos ([`juntar_trechos`]), como o Kotlin.
//! - **Enquanto a gravação está aberta** (gravando ou pausada), o `POST /conversa/gravando` sai na
//!   hora e a cada 2,5 s ([`INTERVALO_DO_AVISO_DE_GRAVANDO`], o `setInterval` do web).
//! - **A janela escondida** (minimizada ou na bandeja; TODO Q.5, FC-959) pausa a gravação, como o
//!   `ON_STOP` do Kotlin, e para o aviso de gravando e a prévia: na bandeja por horas, nada fica
//!   aberto nem avisando. A janela que volta retoma o aviso (a barra continua aberta, pausada); o
//!   microfone só abre de novo pelo "Continuar gravação" ([`ControleGravacao::janela_escondida`]).
//! - **O envio:** a gravação vai sozinha numa mensagem, como conteúdo tipo 5 (`audio-<ms>.wav`:
//!   [`nome_da_gravacao`]), com a duração e a onda medidas no `PUT /anexo` (4.19). Os trechos se
//!   juntam fora da tela; o que não junta avisa "Não foi possível salvar o áudio.". A gravação
//!   sem som (nenhum trecho válido) não vai, como o web (`!audioChunks.length`); não há o mínimo de
//!   1 s do Kotlin.
//!
//! O formato é o WAV mono (o contorno da IR-08: o `aylis-media` não grava comprimido; doc 09).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aylis::prelude::*;
use conversa_dados::{AnexoLocal, Nucleo, PerifericosRepositorio, caminho_padrao_das_gravacoes};
use conversa_midia::{
    EXTENSAO_DA_GRAVACAO, GravadorAudio, Microfone, MicrofoneDoSistema, MicrofoneEscolhido, PlayerAudio, SemMicrofone,
    juntar_trechos,
};
use conversa_modelo::audio::BARRAS_ONDA;
use tokio::task::AbortHandle;

use super::EnviadorDeCapturas;

/// Segurar o "Gravar áudio" pelo menos isto (em segundos) e soltar envia (o `HOLD_THRESHOLD_MS`
/// do web e o `SEGURAR_MS` do Kotlin).
pub const SEGURAR: f64 = 0.3;

/// O intervalo do `POST /conversa/gravando` (o `setInterval(enviarGravando, 2500)` do web).
pub const INTERVALO_DO_AVISO_DE_GRAVANDO: Duration = Duration::from_millis(2500);

/// O arquivo da prévia, dentro da pasta da gravação.
const ARQUIVO_DE_OUVIR: &str = "ouvir.wav";

/// O que soltar o botão faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AoSoltar {
    /// Segurou o bastante: a gravação vai.
    Enviar,
    /// O clique curto: a barra fica, travada.
    Travar,
}

/// A regra dos 300 ms: `segurou` segundos com o botão apertado.
pub fn ao_soltar(segurou: f64) -> AoSoltar {
    if segurou >= SEGURAR {
        AoSoltar::Enviar
    } else {
        AoSoltar::Travar
    }
}

/// O tempo da barra, `m:ss` (o `tempoFormatado` do web), pelos segundos inteiros.
pub fn tempo_da_gravacao(segundos: f64) -> String {
    let inteiros = segundos.max(0.0).floor() as u64;
    format!("{}:{:02}", inteiros / 60, inteiros % 60)
}

/// O nome da gravação, com o instante em milissegundos (o `audio-${Date.now()}` do web).
pub fn nome_da_gravacao(milissegundos: u128) -> String {
    format!("audio-{milissegundos}.{EXTENSAO_DA_GRAVACAO}")
}

/// As barras da onda da barra: gravando, os últimos [`BARRAS_ONDA`] níveis (os mais novos à
/// direita, o começo vazio); pausada, todos, cada barra com o maior nível do seu pedaço.
pub fn niveis_da_onda(niveis: &[f32], gravando: bool) -> Vec<f32> {
    if gravando {
        let mut barras = vec![0.0; BARRAS_ONDA.saturating_sub(niveis.len())];
        barras.extend_from_slice(&niveis[niveis.len().saturating_sub(BARRAS_ONDA)..]);
        return barras;
    }
    if niveis.len() <= BARRAS_ONDA {
        return niveis.to_vec();
    }
    let pedaco = niveis.len().div_ceil(BARRAS_ONDA);
    niveis
        .chunks(pedaco)
        .map(|p| p.iter().copied().fold(0.0, f32::max))
        .collect()
}

/// Onde a gravação está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoGravacao {
    Parada,
    /// O microfone aberto. `travada`: com a barra (o clique curto); senão, o botão ainda apertado.
    Gravando {
        travada: bool,
    },
    /// O microfone fechado: dá para ouvir, continuar, enviar ou descartar.
    Pausada,
}

/// O microfone não abriu (ocupado, ausente, sem permissão): "Não foi possível iniciar a gravação".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MicrofoneIndisponivel;

/// Com que microfone, onde e de quanto em quanto a gravação avisa (no `Ui`). Sem microfone até o
/// `main` pôr o do sistema ([`crate::usar_os_aparelhos_do_sistema`]); os testes põem o falso
/// ([`usar_na_gravacao`]).
#[derive(Clone)]
pub struct ConfigDaGravacao {
    pub microfone: Arc<dyn Microfone>,
    /// A pasta onde cada gravação ganha a sua (`%LOCALAPPDATA%\Conversa\cache\anexos\gravacoes`,
    /// dentro do cache dos anexos: sai no "Limpar cache" e, esquecida, depois de uma semana).
    pub pasta: PathBuf,
    pub intervalo_do_aviso: Duration,
}

impl ConfigDaGravacao {
    /// O microfone do sistema, com as gravações no cache dos anexos (ou na pasta temporária, sem
    /// ele).
    pub fn do_sistema() -> Self {
        Self {
            microfone: Arc::new(MicrofoneDoSistema),
            ..Self::sem_microfone()
        }
    }

    /// O microfone escolhido nas Configurações (8.20; o padrão do Windows sem escolha, ou com o
    /// escolhido desligado), com as gravações no cache dos anexos.
    pub fn escolhido(perifericos: PerifericosRepositorio) -> Self {
        Self {
            microfone: Arc::new(MicrofoneEscolhido::do_sistema(perifericos)),
            ..Self::sem_microfone()
        }
    }

    /// Nenhum microfone (o "Não foi possível iniciar a gravação"): o padrão do app sem o `main`.
    pub fn sem_microfone() -> Self {
        let pasta =
            caminho_padrao_das_gravacoes().unwrap_or_else(|| std::env::temp_dir().join("Conversa").join("gravacoes"));
        Self {
            microfone: Arc::new(SemMicrofone),
            pasta,
            intervalo_do_aviso: INTERVALO_DO_AVISO_DE_GRAVANDO,
        }
    }
}

#[derive(Default)]
struct GravacaoDoApp(Option<ConfigDaGravacao>);

/// Troca o microfone, a pasta e o intervalo das próximas gravações (o `main`: o do sistema; os
/// testes: o [`conversa_midia::MicrofoneFalso`], que nunca abre o microfone de verdade).
pub fn usar_na_gravacao(ui: &mut Ui, config: ConfigDaGravacao) {
    ui.extension::<GravacaoDoApp>().0 = Some(config);
}

/// A configuração das gravações (sem microfone, se ninguém pôs outra).
pub(crate) fn config(ui: &mut Ui) -> ConfigDaGravacao {
    ui.extension::<GravacaoDoApp>()
        .0
        .get_or_insert_with(ConfigDaGravacao::sem_microfone)
        .clone()
}

/// A gravação de uma conversa (K `ControleGravacao`), na thread da tela. `agora` é o
/// `ui.time()`: o tempo da barra e a regra dos 300 ms andam no relógio da tela. Os trechos e a
/// prévia são gravados aqui (o som já está na memória do gravador: alguns MB, poucos
/// milissegundos); o envio junta e descreve fora da tela.
pub struct ControleGravacao {
    nucleo: Nucleo,
    conversa_id: i64,
    enviador: EnviadorDeCapturas,
    gravador: GravadorAudio,
    pasta_das_gravacoes: PathBuf,
    intervalo_do_aviso: Duration,
    estado: EstadoGravacao,
    /// A pasta desta gravação (os trechos, a prévia e o arquivo final).
    pasta: Option<PathBuf>,
    trechos: Vec<PathBuf>,
    /// A soma dos trechos fechados, pela duração gravada (segundos).
    duracao_fechada: f64,
    /// O `agora` do começo do trecho que grava.
    inicio_do_trecho: f64,
    /// Os níveis do microfone, um por tique da barra.
    niveis: Vec<f32>,
    /// O `POST /conversa/gravando` repetido enquanto a gravação está aberta.
    aviso: Option<AbortHandle>,
}

impl ControleGravacao {
    pub fn novo(nucleo: Nucleo, conversa_id: i64, enviador: EnviadorDeCapturas, config: ConfigDaGravacao) -> Self {
        Self {
            nucleo,
            conversa_id,
            enviador,
            gravador: GravadorAudio::novo(config.microfone),
            pasta_das_gravacoes: config.pasta,
            intervalo_do_aviso: config.intervalo_do_aviso,
            estado: EstadoGravacao::Parada,
            pasta: None,
            trechos: Vec::new(),
            duracao_fechada: 0.0,
            inicio_do_trecho: 0.0,
            niveis: Vec::new(),
            aviso: None,
        }
    }

    pub fn estado(&self) -> EstadoGravacao {
        self.estado
    }

    /// Gravando ou pausada: a barra no lugar do campo.
    pub fn aberta(&self) -> bool {
        self.estado != EstadoGravacao::Parada
    }

    /// A chave da prévia no player: entre os áudios desta conversa (o fechar do chat a para).
    pub fn chave_de_ouvir(&self) -> String {
        format!("{}:gravacao", self.conversa_id)
    }

    /// A prévia está tocando (ou abrindo para tocar).
    pub fn ouvindo(&self, player: &PlayerAudio) -> bool {
        let estado = player.estado();
        (estado.tocando || estado.abrindo) && estado.chave.as_deref() == Some(self.chave_de_ouvir().as_str())
    }

    /// A posição e a duração da prévia, se ela está no player.
    pub fn na_previa(&self, player: &PlayerAudio) -> Option<(f64, Option<f64>)> {
        let estado = player.estado();
        (estado.chave.as_deref() == Some(self.chave_de_ouvir().as_str())).then_some((estado.posicao, estado.duracao))
    }

    /// O tempo gravado até `agora` (segundos).
    pub fn duracao(&self, agora: f64) -> f64 {
        match self.estado {
            EstadoGravacao::Gravando { .. } => self.duracao_fechada + (agora - self.inicio_do_trecho).max(0.0),
            _ => self.duracao_fechada,
        }
    }

    pub fn niveis(&self) -> &[f32] {
        &self.niveis
    }

    /// Apertou o "Gravar áudio" (`travada`: pelo teclado). O áudio que estava tocando para (K
    /// `iniciar`), o microfone abre e o aviso de gravando começa. Já aberta, nada muda.
    pub fn iniciar(&mut self, agora: f64, travada: bool, player: &PlayerAudio) -> Result<(), MicrofoneIndisponivel> {
        if self.aberta() {
            return Ok(());
        }
        if player.estado().chave.is_some() {
            player.parar();
        }
        let pasta = self.nova_pasta().ok_or(MicrofoneIndisponivel)?;
        self.pasta = Some(pasta);
        self.trechos.clear();
        self.niveis.clear();
        self.duracao_fechada = 0.0;
        if !self.abrir_trecho(agora) {
            self.limpar_a_pasta();
            return Err(MicrofoneIndisponivel);
        }
        self.estado = EstadoGravacao::Gravando { travada };
        self.comecar_o_aviso();
        Ok(())
    }

    /// O clique curto (ou sair de cima do botão): a barra fica.
    pub fn travar(&mut self) {
        if let EstadoGravacao::Gravando { travada } = &mut self.estado {
            *travada = true;
        }
    }

    /// "Pausar gravação": o trecho fecha (o microfone fecha).
    pub fn pausar(&mut self) {
        if matches!(self.estado, EstadoGravacao::Gravando { .. }) {
            self.fechar_trecho();
            self.estado = EstadoGravacao::Pausada;
        }
    }

    /// "Continuar gravação": a prévia para e outro trecho abre. O microfone que não abre deixa a
    /// gravação pausada.
    pub fn continuar(&mut self, agora: f64, player: &PlayerAudio) -> Result<(), MicrofoneIndisponivel> {
        if self.estado != EstadoGravacao::Pausada {
            return Ok(());
        }
        self.parar_a_previa(player);
        if !self.abrir_trecho(agora) {
            return Err(MicrofoneIndisponivel);
        }
        self.estado = EstadoGravacao::Gravando { travada: true };
        Ok(())
    }

    /// "Ouvir gravação" (pausada): os trechos juntos tocam no player do app; de novo, pausa ou
    /// continua (o "Parar preview" do web).
    pub fn ouvir(&mut self, player: &PlayerAudio) {
        if self.estado != EstadoGravacao::Pausada {
            return;
        }
        let chave = self.chave_de_ouvir();
        let estado = player.estado();
        if estado.chave.as_deref() == Some(chave.as_str()) {
            if estado.abrindo {
                // Ainda abrindo: o segundo clique desiste dela.
                player.parar();
            } else if estado.tocando {
                player.pausar();
            } else {
                player.continuar();
            }
            return;
        }
        let Some(pasta) = &self.pasta else {
            return;
        };
        let destino = pasta.join(ARQUIVO_DE_OUVIR);
        match juntar_trechos(&self.trechos, &destino) {
            Ok(_) => player.tocar(&chave, &destino, EXTENSAO_DA_GRAVACAO),
            Err(erro) => tracing::warn!(%erro, "a prévia da gravação não se juntou"),
        }
    }

    /// A onda da prévia clicada em `segundos`: a prévia no player vai até lá.
    pub fn buscar(&self, player: &PlayerAudio, segundos: f64) {
        if self.estado == EstadoGravacao::Pausada && self.na_previa(player).is_some() {
            player.buscar(segundos);
        }
    }

    /// Segurou e soltou, ou "Enviar áudio": o trecho fecha, a barra sai e a gravação vai, juntada
    /// fora da tela.
    pub fn enviar(&mut self, player: &PlayerAudio) {
        match self.estado {
            EstadoGravacao::Parada => return,
            EstadoGravacao::Gravando { .. } => self.fechar_trecho(),
            EstadoGravacao::Pausada => {}
        }
        self.encerrar(player);
        let trechos = std::mem::take(&mut self.trechos);
        let Some(pasta) = self.pasta.take() else {
            return;
        };
        if trechos.is_empty() {
            apagar_a_pasta(&pasta);
            return;
        }
        let enviador = self.enviador.clone();
        let nome = nome_da_gravacao(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis(),
        );
        self.nucleo.rt().spawn_blocking(move || {
            let gravacao = pasta.join(nome);
            let pronta = juntar_trechos(&trechos, &gravacao)
                .and_then(|_| AnexoLocal::descrever(&gravacao, true).map_err(|erro| format!("{:?}", erro.kind())));
            match pronta {
                Ok(anexo) => {
                    // Fica só o arquivo final, que a fila de envio lê.
                    let previa = pasta.join(ARQUIVO_DE_OUVIR);
                    for arquivo in trechos.iter().chain(std::iter::once(&previa)) {
                        let _ = std::fs::remove_file(arquivo);
                    }
                    enviador.enviar(anexo);
                }
                Err(erro) => {
                    tracing::warn!(%erro, "a gravação não virou um arquivo");
                    apagar_a_pasta(&pasta);
                    enviador.falhou();
                }
            }
        });
    }

    /// "Descartar" (ou o chat que fecha): tudo sai, nada vai.
    pub fn descartar(&mut self, player: &PlayerAudio) {
        if !self.aberta() {
            return;
        }
        self.gravador.descartar();
        self.encerrar(player);
        self.trechos.clear();
        self.limpar_a_pasta();
    }

    /// A janela escondeu (minimizada ou na bandeja, Q.5): a gravação pausa (o microfone fecha), a
    /// prévia para e o aviso de gravando também. Parada, nada muda.
    pub fn janela_escondida(&mut self, player: &PlayerAudio) {
        if !self.aberta() {
            return;
        }
        self.pausar();
        self.parar_a_previa(player);
        if let Some(aviso) = self.aviso.take() {
            aviso.abort();
        }
    }

    /// A janela voltou: com a gravação aberta (pausada), o aviso de gravando volta. O microfone
    /// continua fechado até o "Continuar gravação".
    pub fn janela_voltou(&mut self) {
        if self.aberta() && self.aviso.is_none() {
            self.comecar_o_aviso();
        }
    }

    /// O tique da barra: o nível do microfone, gravando.
    pub fn medir(&mut self) {
        if matches!(self.estado, EstadoGravacao::Gravando { .. }) {
            self.niveis.push(self.gravador.nivel());
        }
    }

    fn nova_pasta(&self) -> Option<PathBuf> {
        if let Err(erro) = std::fs::create_dir_all(&self.pasta_das_gravacoes) {
            tracing::warn!(erro = ?erro.kind(), "a pasta das gravações não foi criada");
            return None;
        }
        let instante = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        (0..100).find_map(|n| {
            let pasta = self.pasta_das_gravacoes.join(format!("gravacao-{instante}-{n}"));
            std::fs::create_dir(&pasta).is_ok().then_some(pasta)
        })
    }

    fn abrir_trecho(&mut self, agora: f64) -> bool {
        let Some(pasta) = &self.pasta else {
            return false;
        };
        let arquivo = pasta.join(format!("trecho-{}.{EXTENSAO_DA_GRAVACAO}", self.trechos.len()));
        if !self.gravador.iniciar(&arquivo) {
            return false;
        }
        self.trechos.push(arquivo);
        self.inicio_do_trecho = agora;
        true
    }

    /// Fecha o trecho que grava; o que ficou sem som sai (K `fecharTrecho`).
    fn fechar_trecho(&mut self) {
        match self.gravador.parar() {
            Some(duracao) => self.duracao_fechada += duracao,
            None => {
                self.trechos.pop();
            }
        }
    }

    fn comecar_o_aviso(&mut self) {
        let api = self.nucleo.api().clone();
        let conversa_id = self.conversa_id;
        let intervalo = self.intervalo_do_aviso;
        let tarefa = self.nucleo.rt().spawn(async move {
            loop {
                if let Err(erro) = api.avisar_gravando(conversa_id).await {
                    tracing::debug!(conversa_id, ?erro, "o aviso de gravando não foi");
                }
                tokio::time::sleep(intervalo).await;
            }
        });
        self.aviso = Some(tarefa.abort_handle());
    }

    fn parar_a_previa(&self, player: &PlayerAudio) {
        if self.na_previa(player).is_some() {
            player.parar();
        }
    }

    /// A gravação fecha: o aviso de gravando para, a prévia também.
    fn encerrar(&mut self, player: &PlayerAudio) {
        if let Some(aviso) = self.aviso.take() {
            aviso.abort();
        }
        self.parar_a_previa(player);
        self.estado = EstadoGravacao::Parada;
    }

    fn limpar_a_pasta(&mut self) {
        if let Some(pasta) = self.pasta.take() {
            apagar_a_pasta(&pasta);
        }
    }
}

impl Drop for ControleGravacao {
    /// O chat fechou com a gravação aberta: o microfone fecha, o aviso para e os trechos saem.
    fn drop(&mut self) {
        self.gravador.descartar();
        if let Some(aviso) = self.aviso.take() {
            aviso.abort();
        }
        self.limpar_a_pasta();
    }
}

fn apagar_a_pasta(pasta: &Path) {
    if let Err(erro) = std::fs::remove_dir_all(pasta)
        && erro.kind() != std::io::ErrorKind::NotFound
    {
        tracing::info!(erro = ?erro.kind(), "a pasta da gravação ficou no disco");
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_regra_dos_300_ms_segurar_envia_e_o_clique_curto_trava() {
        assert_eq!(ao_soltar(0.0), AoSoltar::Travar);
        assert_eq!(ao_soltar(0.1), AoSoltar::Travar);
        assert_eq!(ao_soltar(0.299), AoSoltar::Travar);
        assert_eq!(ao_soltar(0.3), AoSoltar::Enviar);
        assert_eq!(ao_soltar(0.35), AoSoltar::Enviar);
        assert_eq!(ao_soltar(12.0), AoSoltar::Enviar);
    }

    #[test]
    fn o_tempo_da_barra_e_minutos_e_segundos_inteiros() {
        assert_eq!(tempo_da_gravacao(0.0), "0:00");
        assert_eq!(tempo_da_gravacao(0.99), "0:00");
        assert_eq!(tempo_da_gravacao(9.5), "0:09");
        assert_eq!(tempo_da_gravacao(61.0), "1:01");
        assert_eq!(tempo_da_gravacao(600.0), "10:00");
        assert_eq!(tempo_da_gravacao(-3.0), "0:00");
    }

    #[test]
    fn o_nome_da_gravacao_e_o_do_web_com_o_wav() {
        assert_eq!(nome_da_gravacao(1_731_686_400_123), "audio-1731686400123.wav");
    }

    #[test]
    fn a_onda_da_barra_mostra_os_ultimos_gravando_e_todos_pausada() {
        let poucos = [0.5, 0.25];
        let gravando = niveis_da_onda(&poucos, true);
        assert_eq!(gravando.len(), BARRAS_ONDA);
        assert_eq!(&gravando[BARRAS_ONDA - 2..], &poucos, "os mais novos à direita");
        assert!(gravando[..BARRAS_ONDA - 2].iter().all(|&n| n == 0.0));
        let muitos: Vec<f32> = (0..100).map(|i| i as f32 / 100.0).collect();
        let gravando = niveis_da_onda(&muitos, true);
        assert_eq!(gravando, muitos[52..].to_vec());
        assert_eq!(niveis_da_onda(&poucos, false), poucos.to_vec());
        let pausada = niveis_da_onda(&muitos, false);
        assert!(pausada.len() <= BARRAS_ONDA, "{}", pausada.len());
        assert_eq!(pausada.first().copied(), Some(0.02), "o maior do primeiro pedaço");
        assert_eq!(pausada.last().copied(), Some(0.99));
    }

    #[test]
    fn sem_o_main_o_app_nao_tem_microfone() {
        let mut app = crate::app().expect("o app abre");
        let config = config(&mut app.ui);
        assert!(config.microfone.abrir().is_err(), "nenhum microfone de verdade");
        assert!(config.pasta.ends_with("gravacoes"));
        // Dentro do cache dos anexos: o "Limpar cache" e o tempo levam as gravações.
        if let Some(cache) = conversa_dados::caminho_padrao_do_cache() {
            assert_eq!(config.pasta.parent(), Some(cache.as_path()));
        }
    }
}

//! O `GerenciadorChamadas` (TODO 6.2, FC-700; ≈ K `feature/chamada` `GerenciadorChamadas.kt`; doc
//! 07 §3.6, D17): o dono único da chamada e da mídia.
//!
//! - **A fonte única:** o [`EstadoChamada`] num `watch` (o [`Estado`] do núcleo). A janela da
//!   recebida, a tela da chamada, a bandeja e o resto só leem. Os eventos 51 a 57 do socket chegam
//!   **só** aqui (a sincronização do `conversa-dados` não trata nenhum deles).
//! - **Uma coisa por vez, como o JavaScript do web** (`stores/call.ts`): tudo roda num runtime de
//!   uma thread só (o do próprio gerenciador, [`GerenciadorChamadas::no_proprio_runtime`]), e o
//!   estado só muda entre as esperas. Quem espera a rede guarda a geração e confere, na volta, se
//!   a chamada ainda é a mesma (`vivo`).
//! - **O trabalho da chamada** (os tempos, o monitor, as sincronizações) morre junto com ela: o
//!   `encerrar` aborta as tarefas. O que encerra a chamada roda fora dele (`em_seguida`).
//! - **O `encerrar` é idempotente** e segue a ordem do doc 07 §3.6: o `DELETE` do WHIP e do WHEP,
//!   a mídia, o toque, os toasts, as janelas e, por fim, o estado. A segunda vez não faz nada.
//! - **A regra D14** (2.17, DSK-41): fora de `Inativo`, o socket fica aberto (`chamada_ativa`).
//! - **O fim da sessão** (2.4): o 401, o vencimento e o "Sair da conta" encerram a chamada pelo
//!   `Encerramento` do núcleo ([`ChamadaDaSessao`]), logo depois de o socket fechar, sem REST.
//!
//! As diferenças do desktop para o Kotlin: o toque dura 45 s (E1, o contorno da S44); com a pessoa
//! longe do computador (a sessão bloqueada, sem entrada há 10 min, suspenso: a
//! [`PecasDaChamada::pessoa_longe`]), a recebida não toca nem recusa, e a que tocava para sem
//! recusar (6.7); a pendente antiga vira perdida **sem** recusar (o web e o Kotlin recusam; o
//! desktop não, para não cortar o toque do celular; as listas vêm da sincronização, pela
//! [`PecasDaChamada::pendentes`], 6.11); o toque, os toasts e as janelas são peças que
//! o gerenciador manda (no Android, elas observam o estado). O "está tocando" da janela da
//! recebida (6.7) é o [`EstadoChamada::tocando`]: é quando o gerenciador manda o
//! [`Toque::Recebida`].

use std::collections::{BTreeSet, VecDeque};
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use conversa_dados::{ChamadaDaSessao, Estado, Eventos, Nucleo};
use conversa_modelo::Relogio;
use conversa_modelo::chamada::{Chamada, ChamadaPendente, StatusParticipante, TipoChamada};
use conversa_modelo::conexao::MotivoDoFechamento;
use conversa_rede::{ErroApi, EventoSocket};
use serde_json::{Map, Value};
use tokio::runtime::{Handle, RuntimeFlavor};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, oneshot, watch};
use tokio::task::AbortHandle;

use crate::estado::{
    AvisoChamada, EstadoChamada, EtapaVideo, Exibicao, FaseChamada, MidiaLocal, ModoExibicao, PedidoVideo,
    PonteiroRemoto,
};
use crate::pecas::{
    AoEtapa, FalhaDaMidia, JanelasChamada, MidiaChamada, SinaisDaChamada, ToastsChamada, Toque, ToqueChamada,
};
use crate::remoto::{ChamadasRemotas, ChamadasRepositorio};

/// Tocando sem atender: recusa como "não atendeu" (E1, o contorno da S44: o celular toca 30 s, e o
/// desktop não pode cortar o toque dele antes).
pub const TEMPO_TOCANDO: Duration = Duration::from_secs(45);
/// Liguei e ninguém atendeu (o outro sem app nem push): cancela.
pub const TEMPO_SEM_RESPOSTA: Duration = Duration::from_secs(45);
/// A pendente criada há mais que isso tocou com o computador longe: vira perdida, sem recusar.
pub const IDADE_MAXIMA_PENDENTE: time::Duration = time::Duration::seconds(25);
/// Chamando ou ativa: de quanto em quanto os dados são relidos.
pub const INTERVALO_MONITOR: Duration = Duration::from_secs(4);
/// O pedido de vídeo (WS 56) sem resposta vira "Apenas assistir".
pub const TEMPO_PEDIDO_VIDEO: Duration = Duration::from_secs(15);
/// Desligando: quanto o "Encerrando…" espera o servidor (o aviso vai até o fim mesmo assim).
pub const ESPERA_ENCERRAR: Duration = Duration::from_secs(3);
/// Ao atender, quanto o `entrar` espera a publicação (FC-729).
pub const ESPERA_PUBLICAR_ANTES: Duration = Duration::from_secs(2);
/// O ponteiro sem atualizar some (como o web).
pub const PONTEIRO_SOME: time::Duration = time::Duration::seconds(5);
const VERIFICAR_PONTEIROS: Duration = Duration::from_secs(1);
const TENTATIVAS_SINCRONIZAR: u32 = 3;
/// Quantas chamadas acabadas ficam lembradas (o 51 atrasado e a pendente antiga não tocam).
const MAX_ENCERRADAS: usize = 32;
/// O nome do ponteiro de quem não está nos dados (o do web).
const NOME_PADRAO_PONTEIRO: &str = "Participante";

/// Quem avisa o núcleo que há chamada (a regra D14).
pub type AoMudarChamadaAtiva = Arc<dyn Fn(bool) + Send + Sync>;

/// O que o gerenciador usa. O [`GerenciadorChamadas::do_nucleo`] monta com as do núcleo.
pub struct PecasDaChamada {
    pub remoto: Arc<dyn ChamadasRemotas>,
    pub midia: Arc<dyn MidiaChamada>,
    pub toque: Arc<dyn ToqueChamada>,
    pub toasts: Arc<dyn ToastsChamada>,
    pub janelas: Arc<dyn JanelasChamada>,
    pub sinais: Arc<dyn SinaisDaChamada>,
    pub relogio: Arc<dyn Relogio>,
    /// O usuário da sessão (o `Nucleo::usuario`).
    pub usuario: watch::Receiver<Option<i64>>,
    /// Os eventos do socket (o `RealtimeClient::assinar`): o gerenciador trata os 51 a 57.
    pub eventos: broadcast::Receiver<EventoSocket>,
    /// Fora de `Inativo`, `true` (o `ConexaoTempoReal::definir_chamada_ativa`).
    pub chamada_ativa: AoMudarChamadaAtiva,
    /// Por que a pessoa está longe do computador (`None`: está nele; o
    /// `ConexaoTempoReal::pessoa_longe`): a sessão bloqueada, sem entrada há 10 min ou o computador
    /// suspenso. Longe, a recebida não toca nem recusa (6.7; E1, o contorno da S44).
    pub pessoa_longe: watch::Receiver<Option<MotivoDoFechamento>>,
    /// As chamadas pendentes de cada sincronização (o `SyncManager::chamadas_pendentes`: ao
    /// conectar, ao reconectar, ao voltar da suspensão e no *polling* da regra D14). Cada lista
    /// passa pelo [`GerenciadorChamadas::avaliar_pendentes`] (6.11, FC-710); a de agora também,
    /// ao nascer (o `replay = 1` do Kotlin). `None` (antes da primeira busca, ou o fim da sessão)
    /// não faz nada.
    pub pendentes: watch::Receiver<Option<Vec<ChamadaPendente>>>,
}

/// As peças do computador, que o app passa (a mídia da 6.4, o toque e a janela da 6.7).
pub struct AparelhosDaChamada {
    pub midia: Arc<dyn MidiaChamada>,
    pub toque: Arc<dyn ToqueChamada>,
    pub toasts: Arc<dyn ToastsChamada>,
    pub janelas: Arc<dyn JanelasChamada>,
}

/// O dono único da chamada. Clonar é barato (os clones são o mesmo); quando o último sai, as
/// tarefas dele param.
#[derive(Clone)]
pub struct GerenciadorChamadas {
    interno: Arc<Interno>,
    _vida: Arc<Vida>,
}

/// As tarefas que vivem com o gerenciador (os eventos do socket e as pendentes da sincronização) e
/// o runtime próprio.
struct Vida {
    tarefas: Vec<AbortHandle>,
    parar_o_runtime: Mutex<Option<oneshot::Sender<()>>>,
}

impl Drop for Vida {
    fn drop(&mut self) {
        for tarefa in &self.tarefas {
            tarefa.abort();
        }
        if let Some(parar) = self
            .parar_o_runtime
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = parar.send(());
        }
    }
}

struct Interno {
    eu_mesmo: Weak<Interno>,
    rt: Handle,
    remoto: Arc<dyn ChamadasRemotas>,
    midia: Arc<dyn MidiaChamada>,
    toque: Arc<dyn ToqueChamada>,
    toasts: Arc<dyn ToastsChamada>,
    janelas: Arc<dyn JanelasChamada>,
    sinais: Arc<dyn SinaisDaChamada>,
    relogio: Arc<dyn Relogio>,
    usuario: watch::Receiver<Option<i64>>,
    chamada_ativa: AoMudarChamadaAtiva,
    pessoa_longe: watch::Receiver<Option<MotivoDoFechamento>>,
    estado: Estado<EstadoChamada>,
    avisos: Eventos<AvisoChamada>,
    controle: Mutex<Controle>,
}

/// O que não é estado da tela: a geração, o trabalho da chamada e as chamadas lembradas.
struct Controle {
    /// Muda ao abrir uma chamada, ao entrar em `Encerrando` e ao voltar a `Inativo`.
    geracao: u64,
    /// As tarefas da chamada de agora; `None` sem chamada aberta (nada novo entra).
    trabalho: Option<Vec<AbortHandle>>,
    monitor: Option<AbortHandle>,
    limpeza_dos_ponteiros: Option<AbortHandle>,
    sincronizando: bool,
    ativando_video: bool,
    /// As chamadas que já acabaram aqui: o 51 atrasado e a pendente antiga não tocam de novo.
    encerradas: VecDeque<i64>,
    /// Das `encerradas`, as que o servidor encerrou (52): estas nem o "Chamar de novo" reabre.
    finalizadas: VecDeque<i64>,
    /// As telas dos outros que eu já avisei que estou vendo (uma vez por compartilhamento).
    telas_vistas: BTreeSet<i64>,
    /// O que saiu do estado por último: o toque, a regra D14 e a linha do registro.
    toque: Option<Toque>,
    chamada_ativa: bool,
    resumo: String,
}

/// O que o "Desligar" manda ao servidor.
#[derive(Debug, Clone, Copy)]
enum Saida {
    Cancelar,
    Sair,
}

impl GerenciadorChamadas {
    /// O gerenciador no runtime `rt`, que tem de ser de uma thread só (o `current_thread`: os
    /// testes usam o do `#[tokio::test]`). Num runtime de várias threads, duas mudanças poderiam
    /// correr juntas: o app usa o [`no_proprio_runtime`](Self::no_proprio_runtime).
    pub fn novo(rt: Handle, pecas: PecasDaChamada) -> Self {
        Self::montar(rt, pecas, None)
    }

    /// O gerenciador num runtime só dele, de uma thread (a `conversa-chamada`), que acaba com ele.
    pub fn no_proprio_runtime(pecas: PecasDaChamada) -> io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        let rt = runtime.handle().clone();
        let (parar, parado) = oneshot::channel::<()>();
        std::thread::Builder::new()
            .name("conversa-chamada".into())
            .spawn(move || {
                runtime.block_on(async move {
                    let _ = parado.await;
                });
            })?;
        Ok(Self::montar(rt, pecas, Some(parar)))
    }

    /// O gerenciador do app: as rotas, o socket, o usuário, a regra D14 e as pendentes da
    /// sincronização do `nucleo`, num runtime próprio, e ligado ao fim da sessão dele
    /// ([`Nucleo::ligar_a_chamada`]). Sem banco, o núcleo não sincroniza, e não há pendentes.
    pub fn do_nucleo(nucleo: &Nucleo, aparelhos: AparelhosDaChamada, relogio: Arc<dyn Relogio>) -> io::Result<Self> {
        let conexao = nucleo.conexao().clone();
        let pecas = PecasDaChamada {
            remoto: Arc::new(ChamadasRepositorio::new(nucleo.api().clone())),
            midia: aparelhos.midia,
            toque: aparelhos.toque,
            toasts: aparelhos.toasts,
            janelas: aparelhos.janelas,
            sinais: Arc::new(nucleo.tempo_real().clone()),
            relogio,
            usuario: nucleo.usuario(),
            eventos: nucleo.tempo_real().assinar(),
            pessoa_longe: conexao.pessoa_longe().assinar(),
            chamada_ativa: Arc::new(move |ativa| conexao.definir_chamada_ativa(ativa)),
            pendentes: nucleo
                .sincronizacao()
                .map(|sincronizacao| sincronizacao.chamadas_pendentes().assinar())
                .unwrap_or_else(|| watch::channel(None).1),
        };
        let gerenciador = Self::no_proprio_runtime(pecas)?;
        nucleo.ligar_a_chamada(gerenciador.para_o_fim_da_sessao());
        Ok(gerenciador)
    }

    fn montar(rt: Handle, pecas: PecasDaChamada, parar_o_runtime: Option<oneshot::Sender<()>>) -> Self {
        if rt.runtime_flavor() != RuntimeFlavor::CurrentThread {
            tracing::warn!(
                "o gerenciador de chamadas num runtime de várias threads: duas mudanças podem correr juntas"
            );
        }
        let PecasDaChamada {
            remoto,
            midia,
            toque,
            toasts,
            janelas,
            sinais,
            relogio,
            usuario,
            mut eventos,
            chamada_ativa,
            pessoa_longe,
            mut pendentes,
        } = pecas;
        let interno = Arc::new_cyclic(|eu_mesmo| Interno {
            eu_mesmo: eu_mesmo.clone(),
            rt: rt.clone(),
            remoto,
            midia,
            toque,
            toasts,
            janelas,
            sinais,
            relogio,
            usuario,
            chamada_ativa,
            pessoa_longe,
            estado: Estado::new(EstadoChamada::default()),
            avisos: Eventos::new(),
            controle: Mutex::new(Controle {
                geracao: 0,
                trabalho: None,
                monitor: None,
                limpeza_dos_ponteiros: None,
                sincronizando: false,
                ativando_video: false,
                encerradas: VecDeque::new(),
                finalizadas: VecDeque::new(),
                telas_vistas: BTreeSet::new(),
                toque: None,
                chamada_ativa: false,
                resumo: EstadoChamada::default().resumo_para_registro(),
            }),
        });
        let ouvinte = Arc::clone(&interno);
        let eventos_do_socket = rt.spawn(async move {
            loop {
                match eventos.recv().await {
                    Ok(evento) if e_da_chamada(&evento) => {
                        let interno = Arc::clone(&ouvinte);
                        ouvinte.rt.spawn(async move { interno.tratar(evento).await });
                    }
                    Ok(_) => {}
                    Err(RecvError::Lagged(quantos)) => {
                        tracing::warn!(quantos, "eventos do socket perdidos pelo gerenciador de chamadas");
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        });
        // As pendentes da sincronização (6.11): a lista de agora e cada uma que chegar, numa
        // tarefa à parte (como o `collect { launch { avaliarPendentes(it) } }` do Kotlin): a
        // avaliação espera os dados pela rede, e a próxima lista não espera por ela.
        let ouvinte = Arc::clone(&interno);
        let pendentes_da_sincronizacao = rt.spawn(async move {
            loop {
                let lista = pendentes.borrow_and_update().clone();
                if let Some(lista) = lista {
                    let interno = Arc::clone(&ouvinte);
                    ouvinte.rt.spawn(async move { interno.avaliar_pendentes(lista).await });
                }
                if pendentes.changed().await.is_err() {
                    break;
                }
            }
        });
        Self {
            interno,
            _vida: Arc::new(Vida {
                tarefas: vec![
                    eventos_do_socket.abort_handle(),
                    pendentes_da_sincronizacao.abort_handle(),
                ],
                parar_o_runtime: Mutex::new(parar_o_runtime),
            }),
        }
    }

    /// O estado da chamada (a fonte única).
    pub fn estado(&self) -> watch::Receiver<EstadoChamada> {
        self.interno.estado.assinar()
    }

    /// O estado de agora.
    pub fn atual(&self) -> EstadoChamada {
        self.interno.estado.atual()
    }

    /// Os avisos de uma vez para a tela.
    pub fn avisos(&self) -> broadcast::Receiver<AvisoChamada> {
        self.interno.avisos.assinar()
    }

    /// O que o núcleo chama no fim da sessão (a referência é fraca).
    pub fn para_o_fim_da_sessao(&self) -> Weak<dyn ChamadaDaSessao> {
        let fraco: Weak<Interno> = Arc::downgrade(&self.interno);
        fraco
    }

    // --- Comandos (de qualquer thread: cada um entra na vez do gerenciador) ---

    /// Liga para `participantes` (eu entro sozinho na lista). Só sem outra chamada.
    pub fn ligar(&self, tipo: TipoChamada, participantes: Vec<i64>, conversa_id: Option<i64>) {
        tracing::info!(
            tipo = tipo.codigo(),
            participantes = participantes.len(),
            conversa = conversa_id,
            "ligar"
        );
        self.na_vez(move |interno| async move { interno.ligar(tipo, participantes, conversa_id).await });
    }

    /// Atende a que está tocando; `so_assistir` entra com a câmera desligada.
    pub fn atender(&self, so_assistir: bool) {
        tracing::info!(so_assistir, "atender");
        self.na_vez(move |interno| async move { interno.atender(so_assistir).await });
    }

    /// Recusa a que está tocando: **um** `POST /chamada/recusar`.
    pub fn recusar(&self) {
        tracing::info!("recusar");
        self.na_vez(|interno| async move {
            if interno.fase() == FaseChamada::Recebendo {
                interno.recusar_agora(false);
            }
        });
    }

    /// O botão vermelho: cancela (chamando), recusa (tocando) ou sai (na chamada).
    pub fn desligar(&self) {
        tracing::info!("desligar");
        self.na_vez(|interno| async move { interno.desligar_agora().await });
    }

    /// Encerra a chamada aqui, sem avisar o servidor (o fim da sessão). Sem chamada, nada muda.
    pub async fn encerrar(&self) {
        let interno = Arc::clone(&self.interno);
        let _ = self.interno.rt.spawn(async move { interno.encerrar(true) }).await;
    }

    pub fn alternar_microfone(&self) {
        self.na_vez(|interno| async move {
            let atual = interno.estado.atual();
            if !atual.em_chamada() || atual.midia_local == MidiaLocal::Nenhuma {
                return;
            }
            let ligado = !atual.microfone_ligado;
            interno.midia.microfone(ligado);
            interno.atualizar(|e| e.microfone_ligado = ligado);
        });
    }

    pub fn alternar_camera(&self) {
        self.na_vez(|interno| async move {
            let atual = interno.estado.atual();
            if !atual.em_chamada() || atual.midia_local != MidiaLocal::AudioVideo {
                return;
            }
            let ligada = !atual.camera_ligada;
            interno.midia.camera(ligada);
            interno.atualizar(|e| e.camera_ligada = ligada);
        });
    }

    /// O som dos outros (a pílula "Som" da janela da chamada, TODO 6.15; o `alternarSaidaAudio` do
    /// web): desligado, nada dos outros toca aqui, e eles continuam me ouvindo. Vale em toda a
    /// chamada, mesmo sem a mídia local (quem só assiste também ouve).
    pub fn alternar_som(&self) {
        self.na_vez(|interno| async move {
            let atual = interno.estado.atual();
            if !atual.em_chamada() {
                return;
            }
            let ligado = !atual.som_ligado;
            interno.midia.som(ligado);
            interno.atualizar(|e| e.som_ligado = ligado);
        });
    }

    /// "Adicionar à chamada": um `PUT /chamada/usuario` por pessoa, em sequência (como o web), e
    /// depois os dados.
    pub fn adicionar(&self, usuarios: Vec<i64>) {
        self.na_vez(move |interno| async move { interno.adicionar(usuarios).await });
    }

    /// "Chamar de novo" (FC-726, doc 01 §9.14): toca outra vez para quem recusou ou deixou tocar.
    /// Se falhar, relê os dados e devolve o erro.
    pub async fn chamar_novamente(&self, usuario: i64) -> Result<(), ErroApi> {
        let interno = Arc::clone(&self.interno);
        self.interno
            .rt
            .spawn(async move { interno.chamar_novamente(usuario).await })
            .await
            .unwrap_or_else(|erro| {
                Err(ErroApi::Interno {
                    motivo: format!("o chamar de novo não terminou: {erro}"),
                })
            })
    }

    /// O chat da chamada: o que já existe ou, na primeira vez, o criado agora. `None` sem chamada
    /// ou se falhar.
    pub async fn garantir_chat(&self) -> Option<i64> {
        let interno = Arc::clone(&self.interno);
        self.interno
            .rt
            .spawn(async move { interno.garantir_chat().await })
            .await
            .ok()
            .flatten()
    }

    /// Somente recepção: quem entrou sem microfone nem câmera passa a transmitir.
    pub fn ativar_transmissao(&self, video: bool) {
        self.na_vez(move |interno| async move { interno.ativar_transmissao(video).await });
    }

    /// Liga o vídeo numa chamada de áudio e avisa os outros (WS 56). Só por clique.
    pub fn ligar_video(&self) {
        self.na_vez(|interno| async move { interno.ativar_video(true, true).await });
    }

    /// Grade, destaque ou tela única; `destaque` é quem fica grande (na grade, ignorado).
    pub fn exibir(&self, modo: ModoExibicao, destaque: Option<i64>) {
        self.na_vez(move |interno| async move {
            if interno.fase() == FaseChamada::Inativo {
                return;
            }
            interno.atualizar(|e| {
                e.exibicao = match modo {
                    ModoExibicao::Grade => Exibicao::default(),
                    _ => Exibicao {
                        modo,
                        destaque: destaque.or(e.exibicao.destaque),
                    },
                };
            });
        });
    }

    /// A resposta ao pedido de vídeo: "Transmitir também" ou "Apenas assistir".
    pub fn responder_video(&self, transmitir: bool) {
        self.na_vez(move |interno| async move { interno.responder_video_agora(transmitir).await });
    }

    /// A tela compartilhada de `alvo` apareceu aqui: o WS 57 `{acao:"vendo", alvo}`, uma vez por
    /// compartilhamento.
    pub fn avisar_tela_vista(&self, alvo: i64) {
        self.na_vez(move |interno| async move { interno.avisar_tela_vista(alvo) });
    }

    /// As chamadas pendentes: a antiga (mais de 25 s) vira perdida sem recusar; a nova toca. As da
    /// sincronização chegam sozinhas, pela [`PecasDaChamada::pendentes`] (6.11).
    pub fn avaliar_pendentes(&self, lista: Vec<ChamadaPendente>) {
        self.na_vez(move |interno| async move { interno.avaliar_pendentes(lista).await });
    }

    fn na_vez<F, Fut>(&self, comando: F)
    where
        F: FnOnce(Arc<Interno>) -> Fut,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let futuro = comando(Arc::clone(&self.interno));
        self.interno.rt.spawn(futuro);
    }

    /// Roda `trabalho` no runtime do gerenciador (o [`Ligar`](crate::Ligar) busca os membros do
    /// grupo nele, e a tela não espera).
    pub(crate) fn no_runtime(&self, trabalho: impl Future<Output = ()> + Send + 'static) {
        self.interno.rt.spawn(trabalho);
    }

    /// Um aviso para a tela de quem prepara um comando (o [`Ligar`](crate::Ligar): os membros do
    /// grupo que não vieram), no mesmo canal dos avisos do gerenciador.
    pub(crate) fn avisar(&self, aviso: AvisoChamada) {
        self.interno.avisos.enviar(aviso);
    }
}

/// Os eventos que o gerenciador trata (51 a 57).
fn e_da_chamada(evento: &EventoSocket) -> bool {
    matches!(
        evento,
        EventoSocket::ChamadaRecebida { .. }
            | EventoSocket::ChamadaFinalizada { .. }
            | EventoSocket::UsuarioRecusou { .. }
            | EventoSocket::UsuarioEntrou { .. }
            | EventoSocket::UsuarioSaiu { .. }
            | EventoSocket::VideoAtivado { .. }
            | EventoSocket::SinalChamada { .. }
    )
}

impl ChamadaDaSessao for Interno {
    fn encerrar_pelo_fim_da_sessao(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        let Some(interno) = self.eu_mesmo.upgrade() else {
            return Box::pin(async {});
        };
        let tarefa = self.rt.spawn(async move {
            if interno.fase() != FaseChamada::Inativo {
                tracing::info!("a sessão acabou: a chamada acaba aqui, sem avisar o servidor");
            }
            interno.encerrar(true);
        });
        Box::pin(async move {
            let _ = tarefa.await;
        })
    }
}

impl Interno {
    // --- Os comandos, na vez do gerenciador ---

    async fn ligar(self: &Arc<Self>, tipo: TipoChamada, participantes: Vec<i64>, conversa_id: Option<i64>) {
        let Some(eu) = self.eu() else {
            return;
        };
        if self.fase() != FaseChamada::Inativo {
            self.avisos.enviar(AvisoChamada::JaEmChamada);
            return;
        }
        let g = self.abrir(EstadoChamada {
            fase: FaseChamada::Chamando,
            tipo,
            remetente_id: Some(eu),
            ..EstadoChamada::default()
        });
        let local = self.midia.abrir_local(tipo == TipoChamada::Video).await;
        if !self.vivo(g) {
            return;
        }
        if local == MidiaLocal::Nenhuma && !self.midia.ausente() {
            self.encerrar(true);
            self.avisos.enviar(AvisoChamada::MicrofoneIndisponivel);
            return;
        }
        // Sem a mídia (até a 6.4), a chamada sai só com a sinalização: o `tipo` vai como a pessoa
        // escolheu, e o microfone e a câmera ficam fechados.
        self.atualizar(|e| {
            e.midia_local = local;
            e.microfone_ligado = local != MidiaLocal::Nenhuma;
            e.camera_ligada = local == MidiaLocal::AudioVideo;
        });
        let mut usuarios = participantes;
        usuarios.push(eu);
        let mut sem_repetir = Vec::with_capacity(usuarios.len());
        for usuario in usuarios {
            if !sem_repetir.contains(&usuario) {
                sem_repetir.push(usuario);
            }
        }
        let chamada = match self.remoto.iniciar(tipo, sem_repetir, conversa_id).await {
            Ok(chamada) => chamada,
            Err(erro) => {
                tracing::warn!("a chamada não foi iniciada: {}", erro.para_registro());
                if self.vivo(g) {
                    self.encerrar(true);
                    self.avisos.enviar(falhou(&erro));
                }
                return;
            }
        };
        let id = chamada.id;
        if !self.vivo(g) {
            // Desliguei enquanto o servidor criava: cancela a que acabou de nascer.
            self.lembrar_encerrada(id);
            let interno = Arc::clone(self);
            self.em_seguida(async move {
                registrar(interno.remoto.cancelar(id).await, "cancelar");
            });
            return;
        }
        self.atualizar(|e| {
            e.chamada_id = Some(id);
            e.dados = Some(chamada);
        });
        let interno = Arc::clone(self);
        self.no_trabalho(async move { interno.sem_resposta(id).await });
        self.garantir_monitor(id);
        // Publica já, para quem atender encontrar a transmissão (como o web). Sem mídia, não há o
        // que publicar (como no `atender`).
        if local != MidiaLocal::Nenhuma {
            registrar_midia(self.midia.publicar(id, eu).await, "publicar");
        }
    }

    async fn atender(self: &Arc<Self>, so_assistir: bool) {
        let atual = self.estado.atual();
        let Some(id) = atual.chamada_id else {
            return;
        };
        if !atual.tocando() {
            return;
        }
        let Some(eu) = self.eu() else {
            return;
        };
        self.atualizar(|e| e.fase = FaseChamada::Conectando);
        let g = self.geracao();
        // Vídeo e áudio → só o áudio → nada (só recebe).
        let local = self.midia.abrir_local(atual.tipo == TipoChamada::Video).await;
        if !self.vivo(g) {
            return;
        }
        let com_camera = local == MidiaLocal::AudioVideo && !so_assistir;
        if local == MidiaLocal::AudioVideo && so_assistir {
            self.midia.camera(false);
        }
        self.atualizar(|e| {
            e.midia_local = local;
            e.microfone_ligado = local != MidiaLocal::Nenhuma;
            e.camera_ligada = com_camera;
            // Vídeo sem mandar vídeo (só assistindo ou sem câmera): tela única em quem ligou.
            if atual.tipo == TipoChamada::Video && !com_camera {
                e.exibicao = Exibicao::unica(atual.remetente_id);
            }
        });
        // Publica antes do `entrar` (FC-729, web `d244fc8`): o web que ligou já recebe o áudio. O
        // `entrar` (o 54) continua sendo o sinal de que atendi e espera a publicação até
        // `ESPERA_PUBLICAR_ANTES`; se ele falhar, o encerrar a desfaz. Só depois do clique (S48).
        let mut publicacao = (local != MidiaLocal::Nenhuma).then(|| {
            let interno = Arc::clone(self);
            self.rt.spawn(async move {
                registrar_midia(interno.midia.publicar(id, eu).await, "publicar");
            })
        });
        let mut publicou = false;
        if let Some(publicacao) = publicacao.as_mut() {
            publicou = tokio::time::timeout(ESPERA_PUBLICAR_ANTES, publicacao).await.is_ok();
        }
        if !self.vivo(g) {
            return;
        }
        if let Err(erro) = self.remoto.entrar(id).await {
            tracing::warn!(chamada = id, "o entrar falhou: {}", erro.para_registro());
            if self.vivo(g) {
                self.encerrar(true);
                self.avisos.enviar(falhou(&erro));
            }
            return;
        }
        if !self.vivo(g) {
            return;
        }
        if let Some(publicacao) = publicacao
            && !publicou
        {
            let _ = publicacao.await;
        }
        if !self.vivo(g) {
            return;
        }
        self.ficar_ativa(id);
    }

    async fn adicionar(self: &Arc<Self>, usuarios: Vec<i64>) {
        let atual = self.estado.atual();
        let Some(id) = atual.chamada_id else {
            return;
        };
        if atual.fase != FaseChamada::Ativa || usuarios.is_empty() {
            return;
        }
        let g = self.geracao();
        let mut vistos = BTreeSet::new();
        for usuario in usuarios {
            if !vistos.insert(usuario) {
                continue;
            }
            if let Err(erro) = self.remoto.adicionar(id, usuario).await {
                tracing::warn!(chamada = id, "o adicionar falhou: {}", erro.para_registro());
                if self.vivo(g) {
                    self.avisos.enviar(falhou(&erro));
                }
            }
            if !self.vivo(g) {
                return;
            }
        }
        self.atualizar_dados(id).await;
    }

    async fn chamar_novamente(self: &Arc<Self>, usuario: i64) -> Result<(), ErroApi> {
        let atual = self.estado.atual();
        let Some(id) = atual.chamada_id else {
            return Ok(());
        };
        if !matches!(
            atual.fase,
            FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
        ) {
            return Ok(());
        }
        let g = self.geracao();
        match self.remoto.chamar_novamente(id, usuario).await {
            Ok(dados) => {
                if self.vivo(g) {
                    self.atualizar(|e| {
                        e.conversa_chat_id = dados.conversa_chat_id.or(e.conversa_chat_id);
                        e.dados = Some(dados);
                    });
                }
                Ok(())
            }
            Err(erro) => {
                tracing::warn!(chamada = id, "o chamar de novo falhou: {}", erro.para_registro());
                if self.vivo(g) {
                    self.atualizar_dados(id).await;
                }
                Err(erro)
            }
        }
    }

    async fn garantir_chat(self: &Arc<Self>) -> Option<i64> {
        let atual = self.estado.atual();
        if let Some(conversa) = atual.conversa_chat_id {
            return Some(conversa);
        }
        let id = atual.chamada_id?;
        if !atual.em_chamada() {
            return None;
        }
        let g = self.geracao();
        let conversa = ok(self.remoto.chat(id).await, "chat da chamada")?;
        if self.vivo(g) {
            self.atualizar(|e| e.conversa_chat_id = Some(conversa));
        }
        Some(conversa)
    }

    async fn ativar_transmissao(self: &Arc<Self>, video: bool) {
        let atual = self.estado.atual();
        let Some(id) = atual.chamada_id else {
            return;
        };
        if atual.fase != FaseChamada::Ativa || atual.midia_local != MidiaLocal::Nenhuma {
            return;
        }
        let Some(eu) = self.eu() else {
            return;
        };
        let g = self.geracao();
        let local = self.midia.abrir_local(video).await;
        if !self.vivo(g) {
            return;
        }
        if local == MidiaLocal::Nenhuma {
            self.avisos.enviar(AvisoChamada::MicrofoneIndisponivel);
            return;
        }
        self.atualizar(|e| {
            e.midia_local = local;
            e.microfone_ligado = true;
            e.camera_ligada = local == MidiaLocal::AudioVideo;
        });
        registrar_midia(self.midia.publicar(id, eu).await, "publicar");
    }

    fn avisar_tela_vista(&self, alvo: i64) {
        let atual = self.estado.atual();
        let Some(id) = atual.chamada_id else {
            return;
        };
        if !atual.telas.contains(&alvo) || !self.controle().telas_vistas.insert(alvo) {
            return;
        }
        let mut dados = Map::new();
        dados.insert("acao".into(), Value::from("vendo"));
        dados.insert("alvo".into(), Value::from(alvo));
        if !self.sinais.enviar_sinal(id, dados) {
            // O socket fechado: avisa na próxima vez que a tela aparecer.
            self.controle().telas_vistas.remove(&alvo);
        }
    }

    // --- Os eventos do socket ---

    async fn tratar(self: &Arc<Self>, evento: EventoSocket) {
        let Some(eu) = self.eu() else {
            return;
        };
        match evento {
            EventoSocket::ChamadaRecebida { chamada_id, usuario_id } => self.recebida(chamada_id, usuario_id, eu).await,
            EventoSocket::ChamadaFinalizada { chamada_id, .. } => {
                lembrar(&mut self.controle().finalizadas, chamada_id);
                if self.estado.atual().chamada_id == Some(chamada_id) {
                    self.encerrar(true);
                } else {
                    self.lembrar_encerrada(chamada_id);
                }
            }
            EventoSocket::UsuarioRecusou { chamada_id, usuario_id } => self.recusou(chamada_id, usuario_id, eu).await,
            EventoSocket::UsuarioEntrou { chamada_id, usuario_id } => self.entrou(chamada_id, usuario_id, eu),
            EventoSocket::UsuarioSaiu { chamada_id, usuario_id } => self.saiu(chamada_id, usuario_id, eu).await,
            EventoSocket::VideoAtivado { chamada_id, usuario_id } => {
                self.video_ativado(chamada_id, usuario_id, eu).await
            }
            EventoSocket::SinalChamada {
                chamada_id,
                usuario_id,
                dados,
            } => self.sinal(chamada_id, usuario_id, &dados, eu),
            _ => {}
        }
    }

    /// O 51 (ou a pendente): toca, ou recusa sem tocar se estou ocupado (6.9, FC-708).
    async fn recebida(self: &Arc<Self>, id: i64, de: i64, eu: i64) {
        let (encerrada, finalizada) = {
            let controle = self.controle();
            (controle.encerradas.contains(&id), controle.finalizadas.contains(&id))
        };
        if encerrada {
            if finalizada || !self.chamado_de_novo(id, eu).await {
                return;
            }
            self.controle().encerradas.retain(|outra| *outra != id);
        }
        let atual = self.estado.atual();
        if atual.chamada_id == Some(id) {
            // Alguém foi posto na chamada em que já estou: só sincroniza. Tocando (ou buscando os
            // dados para tocar), é o 51 repetido: nada muda.
            if atual.em_chamada() {
                let interno = Arc::clone(self);
                self.no_trabalho(async move {
                    interno.sincronizar(id).await;
                });
            }
            return;
        }
        // Eu mesmo pus alguém na chamada, em outro aparelho.
        if de == eu && atual.fase == FaseChamada::Inativo {
            return;
        }
        if atual.fase != FaseChamada::Inativo {
            // Ocupado: nem toca; vira chamada perdida para quem ligou.
            tracing::info!(
                chamada = id,
                "chamada recebida durante outra: recusada como não atendida"
            );
            self.lembrar_encerrada(id);
            let interno = Arc::clone(self);
            self.em_seguida(async move {
                registrar(interno.remoto.recusar(id, true).await, "recusar");
            });
            return;
        }
        if let Some(motivo) = *self.pessoa_longe.borrow() {
            // Longe do computador (E1, o contorno da S44): nem toca nem recusa, e o celular decide.
            // Não fica lembrada: a pendente dela ainda toca se a pessoa voltar a tempo.
            tracing::info!(
                chamada = id,
                motivo = motivo.nome(),
                "chamada recebida com a pessoa longe: não toca nem recusa"
            );
            return;
        }
        let g = self.abrir(EstadoChamada {
            fase: FaseChamada::Recebendo,
            chamada_id: Some(id),
            remetente_id: Some(de),
            ..EstadoChamada::default()
        });
        let interno = Arc::clone(self);
        self.no_trabalho(async move { interno.vigiar_a_pessoa(id).await });
        let dados = ok(self.remoto.dados(id).await, "dados da chamada");
        if !self.vivo(g) {
            return;
        }
        let Some(dados) = dados else {
            // Sem os dados não dá para tocar; a próxima pendente tenta de novo.
            self.encerrar(false);
            return;
        };
        let meu = dados
            .participantes
            .iter()
            .find(|p| p.usuario_id == eu)
            .map(|p| p.status);
        if dados.status.acabou() || meu != Some(StatusParticipante::Pendente) {
            // Já acabou, ou já atendi ou recusei em outro aparelho.
            self.encerrar(true);
            return;
        }
        self.atualizar(|e| {
            e.tipo = dados.tipo;
            e.conversa_chat_id = dados.conversa_chat_id;
            e.dados = Some(dados);
        });
        let interno = Arc::clone(self);
        self.no_trabalho(async move { interno.tocar(id).await });
    }

    /// "Chamar de novo" (FC-724, doc 01 §9.14): outro 51 de uma chamada que este computador já
    /// recusou ou deixou passar. Só toca de novo se fui chamado outra vez: o meu status voltou a
    /// pendente com a recusa anterior registrada, e a chamada continua.
    async fn chamado_de_novo(&self, id: i64, eu: i64) -> bool {
        let Some(dados) = ok(self.remoto.dados(id).await, "dados da chamada") else {
            return false;
        };
        let Some(meu) = dados.participantes.iter().find(|p| p.usuario_id == eu) else {
            return false;
        };
        !dados.status.acabou() && meu.status == StatusParticipante::Pendente && meu.recusou_em.is_some()
    }

    async fn recusou(self: &Arc<Self>, id: i64, quem: i64, eu: i64) {
        let atual = self.estado.atual();
        if atual.chamada_id != Some(id) {
            return;
        }
        if quem == eu {
            // Recusei em outro aparelho (6.10): aqui para de tocar, sem REST.
            if atual.fase == FaseChamada::Recebendo {
                tracing::info!(chamada = id, "recusada em outro aparelho");
                self.encerrar(true);
            }
            return;
        }
        if atual.fase != FaseChamada::Chamando && atual.fase != FaseChamada::Ativa {
            return;
        }
        let Some(dados) = self.atualizar_dados(id).await else {
            return;
        };
        self.conferir_se_acabou(id, &dados, eu).await;
    }

    fn entrou(self: &Arc<Self>, id: i64, quem: i64, eu: i64) {
        let atual = self.estado.atual();
        if atual.chamada_id != Some(id) {
            return;
        }
        if quem == eu {
            // Atendi em outro aparelho (6.10): o meu próprio 54 daqui chega já em `Conectando`.
            if atual.fase == FaseChamada::Recebendo {
                tracing::info!(chamada = id, "atendida em outro aparelho");
                self.encerrar(true);
            }
            return;
        }
        match atual.fase {
            FaseChamada::Chamando => self.ficar_ativa(id),
            FaseChamada::Conectando | FaseChamada::Ativa => {
                let interno = Arc::clone(self);
                self.no_trabalho(async move { interno.sincronizar_com_retentativas(id).await });
            }
            _ => {}
        }
    }

    /// O 55: o servidor **não** manda o 52 quando a chamada acaba por saída; confere pelos dados.
    async fn saiu(self: &Arc<Self>, id: i64, quem: i64, eu: i64) {
        let atual = self.estado.atual();
        if atual.chamada_id != Some(id) || quem == eu {
            return;
        }
        if !matches!(
            atual.fase,
            FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
        ) {
            return;
        }
        self.controle().telas_vistas.remove(&quem);
        self.atualizar(|e| {
            e.escolhendo_tela.remove(&quem);
        });
        self.midia.desconectar(quem);
        let Some(dados) = self.atualizar_dados(id).await else {
            return;
        };
        self.conferir_se_acabou(id, &dados, eu).await;
    }

    async fn video_ativado(self: &Arc<Self>, id: i64, quem: i64, eu: i64) {
        let atual = self.estado.atual();
        if atual.chamada_id != Some(id) || quem == eu {
            return;
        }
        if atual.fase != FaseChamada::Conectando && atual.fase != FaseChamada::Ativa {
            return;
        }
        if atual.tipo == TipoChamada::Video {
            // Já estou em vídeo: só reassina quem republicou.
            registrar_midia(self.midia.reassinar(quem).await, "reassinar");
            return;
        }
        let nome = nome_nos_dados(atual.dados.as_ref(), quem).unwrap_or_default();
        self.atualizar(|e| e.pedido_video = Some(PedidoVideo { usuario_id: quem, nome }));
        let interno = Arc::clone(self);
        self.no_trabalho(async move {
            tokio::time::sleep(TEMPO_PEDIDO_VIDEO).await;
            let pendente = interno
                .estado
                .atual()
                .pedido_video
                .is_some_and(|p| p.usuario_id == quem);
            if pendente {
                interno.responder_video_agora(false).await;
            }
        });
    }

    /// O WS 57 (doc 01 §9.11): o chat da chamada, a tela compartilhada (e quem a escolhe) e o
    /// ponteiro dos outros.
    fn sinal(self: &Arc<Self>, id: i64, quem: i64, dados: &Map<String, Value>, eu: i64) {
        if self.estado.atual().chamada_id != Some(id) || quem == eu {
            return;
        }
        match dados.get("acao").and_then(Value::as_str) {
            Some("chat") => {
                let Some(conversa) = inteiro(dados.get("conversa_id")).filter(|c| *c > 0) else {
                    return;
                };
                self.atualizar(|e| e.conversa_chat_id = Some(conversa));
            }
            // Alguém foi chamado de novo (§9.14): relê quem está tocando, para a grade.
            Some("participantes") => {
                let interno = Arc::clone(self);
                self.no_trabalho(async move {
                    interno.atualizar_dados(id).await;
                });
            }
            Some("tela") => {
                let ativa = booleano(dados.get("ativa")) == Some(true);
                if !ativa {
                    // Cada compartilhamento novo é avisado de novo (`vendo`).
                    self.controle().telas_vistas.remove(&quem);
                }
                self.atualizar(|e| {
                    e.escolhendo_tela.remove(&quem);
                    if ativa {
                        // A tela nova fica em destaque; o aviso da tela substitui o "escolhendo".
                        e.telas.insert(quem);
                        e.exibicao = Exibicao::destaque(quem);
                    } else {
                        e.telas.remove(&quem);
                        e.ponteiros.retain(|_, p| p.alvo != quem);
                        if e.exibicao.destaque == Some(quem) {
                            e.exibicao = Exibicao::default();
                        }
                    }
                });
            }
            // Abriu (ou fechou sem escolher) a escolha da tela.
            Some("escolhendo") => {
                let ativa = booleano(dados.get("ativa")) == Some(true);
                self.atualizar(|e| {
                    if ativa {
                        e.escolhendo_tela.insert(quem);
                    } else {
                        e.escolhendo_tela.remove(&quem);
                    }
                });
            }
            Some("ponteiro") => {
                let alvo = inteiro(dados.get("alvo"));
                let x = real(dados.get("x"));
                let y = real(dados.get("y"));
                let (Some(alvo), Some(x), Some(y)) = (alvo, x, y) else {
                    // Sem a posição: o ponteiro saiu da tela.
                    self.atualizar(|e| {
                        e.ponteiros.remove(&quem);
                    });
                    return;
                };
                let nome = nome_nos_dados(self.estado.atual().dados.as_ref(), quem)
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| NOME_PADRAO_PONTEIRO.into());
                let ponteiro = PonteiroRemoto {
                    usuario_id: quem,
                    nome,
                    alvo,
                    x: x.clamp(0.0, 1.0),
                    y: y.clamp(0.0, 1.0),
                    em: self.relogio.agora(),
                };
                self.atualizar(|e| {
                    e.ponteiros.insert(quem, ponteiro);
                });
                self.garantir_limpeza_dos_ponteiros();
            }
            _ => {}
        }
    }

    /// O ponteiro sem atualizar há `PONTEIRO_SOME` some (como o web).
    fn garantir_limpeza_dos_ponteiros(self: &Arc<Self>) {
        if self
            .controle()
            .limpeza_dos_ponteiros
            .as_ref()
            .is_some_and(|tarefa| !tarefa.is_finished())
        {
            return;
        }
        let interno = Arc::clone(self);
        let tarefa = self.no_trabalho(async move {
            while !interno.estado.atual().ponteiros.is_empty() {
                tokio::time::sleep(VERIFICAR_PONTEIROS).await;
                let limite = interno.relogio.agora() - PONTEIRO_SOME;
                interno.atualizar(|e| e.ponteiros.retain(|_, p| p.em > limite));
            }
        });
        self.controle().limpeza_dos_ponteiros = tarefa;
    }

    /// As pendentes: a antiga vira perdida (sem recusar: E1, S44); a nova toca.
    async fn avaliar_pendentes(self: &Arc<Self>, lista: Vec<ChamadaPendente>) {
        let Some(eu) = self.eu() else {
            return;
        };
        let agora = self.relogio.agora();
        for pendente in lista {
            let encerrada = self.controle().encerradas.contains(&pendente.id);
            if encerrada || self.estado.atual().chamada_id == Some(pendente.id) {
                continue;
            }
            let antiga = pendente
                .criado_em
                .is_some_and(|criada| agora - criada > IDADE_MAXIMA_PENDENTE);
            if antiga {
                tracing::info!(
                    chamada = pendente.id,
                    "chamada pendente antiga: fica como perdida, sem recusar"
                );
                self.lembrar_encerrada(pendente.id);
            } else {
                self.recebida(pendente.id, pendente.criado_por.unwrap_or(0), eu).await;
            }
        }
    }

    // --- As regras de dentro ---

    async fn desligar_agora(self: &Arc<Self>) {
        match self.fase() {
            FaseChamada::Chamando => self.terminar(Saida::Cancelar).await,
            FaseChamada::Recebendo => self.recusar_agora(false),
            FaseChamada::Conectando | FaseChamada::Ativa => self.terminar(Saida::Sair).await,
            FaseChamada::Inativo | FaseChamada::Encerrando => {}
        }
    }

    fn recusar_agora(self: &Arc<Self>, nao_atendeu: bool) {
        let Some(id) = self.estado.atual().chamada_id else {
            return;
        };
        self.encerrar(true);
        let interno = Arc::clone(self);
        self.em_seguida(async move {
            registrar(interno.remoto.recusar(id, nao_atendeu).await, "recusar");
        });
    }

    fn ficar_ativa(self: &Arc<Self>, id: i64) {
        let agora = self.relogio.agora();
        self.atualizar(|e| {
            e.fase = FaseChamada::Ativa;
            e.ativa_desde = Some(agora);
        });
        self.garantir_monitor(id);
        let interno = Arc::clone(self);
        self.no_trabalho(async move { interno.sincronizar_com_retentativas(id).await });
    }

    /// Com os dados novos, ainda há com quem falar?
    /// - chamando: alguém entrou → ativa (cobre um 54 perdido); ninguém mais tocando → todos
    ///   recusaram;
    /// - ativa: ninguém mais "entrou" → sai (como o web no 55).
    async fn conferir_se_acabou(self: &Arc<Self>, id: i64, dados: &Chamada, eu: i64) {
        let atual = self.estado.atual();
        if atual.chamada_id != Some(id) {
            return;
        }
        let outros = || dados.participantes.iter().filter(|p| p.usuario_id != eu);
        let alguem_entrou = outros().any(|p| p.status == StatusParticipante::Entrou);
        let alguem_tocando = outros().any(|p| p.status == StatusParticipante::Pendente);
        match atual.fase {
            FaseChamada::Chamando if alguem_entrou => self.ficar_ativa(id),
            FaseChamada::Chamando if !alguem_tocando => self.encerrar(true),
            FaseChamada::Ativa if !alguem_entrou => self.terminar(Saida::Sair).await,
            _ => {}
        }
    }

    /// Corta a mídia, mostra "Encerrando…" enquanto avisa o servidor (até `ESPERA_ENCERRAR`) e
    /// volta a `Inativo`.
    async fn terminar(self: &Arc<Self>, saida: Saida) {
        let atual = self.estado.atual();
        if matches!(atual.fase, FaseChamada::Inativo | FaseChamada::Encerrando) {
            return;
        }
        let g = {
            let mut controle = self.controle();
            controle.geracao += 1;
            controle.geracao
        };
        self.cancelar_trabalho();
        self.midia.apagar_os_recursos();
        self.midia.encerrar();
        let mut encerrando = atual.clone();
        encerrando.fase = FaseChamada::Encerrando;
        encerrando.pedido_video = None;
        self.definir(encerrando);
        if let Some(id) = atual.chamada_id {
            self.lembrar_encerrada(id);
            // Fora da chamada: o aviso ao servidor vai até o fim mesmo se a espera acabar.
            let interno = Arc::clone(self);
            let envio = self.rt.spawn(async move {
                let resultado = match saida {
                    Saida::Cancelar => interno.remoto.cancelar(id).await,
                    Saida::Sair => interno.remoto.sair(id).await,
                };
                registrar(resultado, "desligar");
            });
            let _ = tokio::time::timeout(ESPERA_ENCERRAR, envio).await;
        }
        if self.vivo(g) {
            self.encerrar(true);
        }
    }

    /// Volta a `Inativo`. Idempotente (sem chamada, nada muda), na ordem do doc 07 §3.6: o `DELETE`
    /// do WHIP e do WHEP, a mídia, o toque, os toasts, as janelas e o estado.
    fn encerrar(&self, lembrar_a_chamada: bool) {
        let atual = self.estado.atual();
        if atual.fase == FaseChamada::Inativo {
            return;
        }
        {
            let mut controle = self.controle();
            if lembrar_a_chamada && let Some(id) = atual.chamada_id {
                lembrar(&mut controle.encerradas, id);
            }
            controle.geracao += 1;
        }
        self.cancelar_trabalho();
        self.midia.apagar_os_recursos();
        self.midia.encerrar();
        self.toque.parar();
        self.toasts.fechar();
        self.janelas.fechar();
        {
            let mut controle = self.controle();
            controle.toque = None;
            controle.telas_vistas.clear();
        }
        self.definir(EstadoChamada::default());
    }

    async fn responder_video_agora(self: &Arc<Self>, transmitir: bool) {
        let Some(pedido) = self.estado.atual().pedido_video else {
            return;
        };
        self.atualizar(|e| e.pedido_video = None);
        self.ativar_video(false, transmitir).await;
        // "Apenas assistir": tela única em quem ligou o vídeo (como o web).
        let atual = self.estado.atual();
        let na_chamada = atual.chamada_id.is_some() && atual.fase != FaseChamada::Inativo && pedido.usuario_id > 0;
        if !transmitir && na_chamada {
            self.atualizar(|e| e.exibicao = Exibicao::unica(Some(pedido.usuario_id)));
        }
    }

    /// Áudio → vídeo. Contra o clique duplo: duas câmeras seriam recusadas (406).
    async fn ativar_video(self: &Arc<Self>, notificar: bool, transmitir: bool) {
        let atual = self.estado.atual();
        let Some(id) = atual.chamada_id else {
            return;
        };
        if atual.fase != FaseChamada::Ativa || atual.tipo != TipoChamada::Audio {
            return;
        }
        let g = {
            let mut controle = self.controle();
            if controle.ativando_video {
                return;
            }
            controle.ativando_video = true;
            controle.geracao
        };
        // As etapas (FC-728) chegam da mídia, de qualquer thread: entram na vez do gerenciador.
        self.atualizar(|e| e.etapa_video = Some(EtapaVideo::Camera));
        let fraco = self.eu_mesmo.clone();
        let rt = self.rt.clone();
        let ao_etapa: AoEtapa = Arc::new(move |etapa| {
            let Some(interno) = fraco.upgrade() else {
                return;
            };
            rt.spawn(async move {
                if interno.vivo(g) && interno.controle().ativando_video {
                    interno.atualizar(|e| e.etapa_video = Some(etapa));
                }
            });
        });
        let com_camera =
            ok_midia(self.midia.ativar_video(transmitir, ao_etapa).await, "ativar o vídeo").unwrap_or(false);
        if self.vivo(g) {
            self.atualizar(|e| {
                e.tipo = TipoChamada::Video;
                if com_camera {
                    e.midia_local = MidiaLocal::AudioVideo;
                }
                e.camera_ligada = com_camera && transmitir;
            });
            if notificar {
                registrar(self.remoto.anunciar_video(id).await, "anunciar o vídeo");
            }
        }
        self.controle().ativando_video = false;
        if self.vivo(g) {
            self.atualizar(|e| e.etapa_video = None);
        }
    }

    // --- Os tempos e a sincronização ---

    /// Tocando sem resposta em `TEMPO_TOCANDO` → recusa como "não atendeu" (chamada perdida). Com
    /// a pessoa longe, não chega aqui: o [`Self::vigiar_a_pessoa`] já parou o toque, sem recusar.
    async fn tocar(self: &Arc<Self>, id: i64) {
        tokio::time::sleep(TEMPO_TOCANDO).await;
        let atual = self.estado.atual();
        if atual.fase == FaseChamada::Recebendo && atual.chamada_id == Some(id) {
            tracing::info!(chamada = id, "tocou sem atender: recusada como não atendida");
            let interno = Arc::clone(self);
            self.em_seguida(async move { interno.recusar_agora(true) });
        }
    }

    /// Tocando (ou com os dados a caminho), a pessoa saiu do computador (E1, o contorno da S44):
    /// para de tocar sem recusar e sem lembrar a chamada. Sem chamada, a regra D14 fecha o socket,
    /// e a pendente dela ainda toca se a pessoa voltar a tempo. Depois de atender, nada muda.
    async fn vigiar_a_pessoa(self: &Arc<Self>, id: i64) {
        let mut longe = self.pessoa_longe.clone();
        loop {
            let motivo = *longe.borrow_and_update();
            let atual = self.estado.atual();
            if atual.fase != FaseChamada::Recebendo || atual.chamada_id != Some(id) {
                return;
            }
            if let Some(motivo) = motivo {
                tracing::info!(
                    chamada = id,
                    motivo = motivo.nome(),
                    "a pessoa saiu do computador: para de tocar, sem recusar"
                );
                let interno = Arc::clone(self);
                self.em_seguida(async move {
                    let atual = interno.estado.atual();
                    if atual.fase == FaseChamada::Recebendo && atual.chamada_id == Some(id) {
                        interno.encerrar(false);
                    }
                });
                return;
            }
            if longe.changed().await.is_err() {
                return;
            }
        }
    }

    /// Ninguém atendeu em `TEMPO_SEM_RESPOSTA` → cancela.
    async fn sem_resposta(self: &Arc<Self>, id: i64) {
        tokio::time::sleep(TEMPO_SEM_RESPOSTA).await;
        let atual = self.estado.atual();
        if atual.fase == FaseChamada::Chamando && atual.chamada_id == Some(id) {
            tracing::info!(chamada = id, "ninguém atendeu: cancelada");
            let interno = Arc::clone(self);
            self.em_seguida(async move { interno.desligar_agora().await });
        }
    }

    /// A cada `INTERVALO_MONITOR`, chamando ou ativa: os dados novos, quem caiu volta e confere se
    /// acabou.
    fn garantir_monitor(self: &Arc<Self>, id: i64) {
        if self
            .controle()
            .monitor
            .as_ref()
            .is_some_and(|tarefa| !tarefa.is_finished())
        {
            return;
        }
        let interno = Arc::clone(self);
        let monitor = self.no_trabalho(async move {
            loop {
                tokio::time::sleep(INTERVALO_MONITOR).await;
                let atual = interno.estado.atual();
                if atual.chamada_id != Some(id) {
                    return;
                }
                let dados = match atual.fase {
                    FaseChamada::Chamando => interno.atualizar_dados(id).await,
                    FaseChamada::Ativa => interno.sincronizar(id).await,
                    _ => None,
                };
                let (Some(dados), Some(eu)) = (dados, interno.eu()) else {
                    continue;
                };
                let conferir = Arc::clone(&interno);
                interno.em_seguida(async move { conferir.conferir_se_acabou(id, &dados, eu).await });
            }
        });
        self.controle().monitor = monitor;
    }

    async fn sincronizar_com_retentativas(self: &Arc<Self>, id: i64) {
        for tentativa in 0..TENTATIVAS_SINCRONIZAR {
            self.sincronizar(id).await;
            if tentativa < TENTATIVAS_SINCRONIZAR - 1 {
                tokio::time::sleep(Duration::from_secs(u64::from(tentativa) + 1)).await;
            }
        }
    }

    /// Assina quem está "entrou" e solta quem saiu. Devolve os dados usados.
    async fn sincronizar(self: &Arc<Self>, id: i64) -> Option<Chamada> {
        {
            let mut controle = self.controle();
            if controle.sincronizando {
                return None;
            }
            controle.sincronizando = true;
        }
        let dados = self.sincronizar_agora(id).await;
        self.controle().sincronizando = false;
        dados
    }

    async fn sincronizar_agora(self: &Arc<Self>, id: i64) -> Option<Chamada> {
        let dados = self.atualizar_dados(id).await?;
        let eu = self.eu()?;
        let atual = self.estado.atual();
        if atual.fase != FaseChamada::Conectando && atual.fase != FaseChamada::Ativa {
            return Some(dados);
        }
        let ativos: BTreeSet<i64> = dados
            .participantes
            .iter()
            .filter(|p| p.usuario_id != eu && p.status == StatusParticipante::Entrou)
            .map(|p| p.usuario_id)
            .collect();
        registrar_midia(
            self.midia
                .sincronizar(id, ativos, atual.tipo == TipoChamada::Video)
                .await,
            "sincronizar",
        );
        Some(dados)
    }

    async fn atualizar_dados(self: &Arc<Self>, id: i64) -> Option<Chamada> {
        let g = self.geracao();
        let dados = ok(self.remoto.dados(id).await, "dados da chamada")?;
        if !self.vivo(g) {
            return None;
        }
        let novos = dados.clone();
        self.atualizar(|e| {
            e.conversa_chat_id = novos.conversa_chat_id.or(e.conversa_chat_id);
            e.dados = Some(novos);
        });
        Some(dados)
    }

    // --- Utilidades ---

    fn eu(&self) -> Option<i64> {
        *self.usuario.borrow()
    }

    fn fase(&self) -> FaseChamada {
        self.estado.atual().fase
    }

    fn controle(&self) -> MutexGuard<'_, Controle> {
        self.controle.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn geracao(&self) -> u64 {
        self.controle().geracao
    }

    fn vivo(&self, g: u64) -> bool {
        self.geracao() == g
    }

    fn atualizar(&self, mudanca: impl FnOnce(&mut EstadoChamada)) {
        let mut novo = self.estado.atual();
        mudanca(&mut novo);
        self.definir(novo);
    }

    /// Põe o estado novo e, se mudou, o que sai dele: a linha do registro, o toque e a regra D14.
    fn definir(&self, novo: EstadoChamada) {
        let resumo = novo.resumo_para_registro();
        let toque = if novo.tocando() {
            Some(Toque::Recebida)
        } else if novo.fase == FaseChamada::Chamando && novo.chamada_id.is_some() {
            Some(Toque::Chamando)
        } else {
            None
        };
        let ativa = novo.fase != FaseChamada::Inativo;
        if !self.estado.definir(novo) {
            return;
        }
        let (mudou_o_resumo, mudou_o_toque, mudou_a_ativa) = {
            let mut controle = self.controle();
            let mudou_o_resumo = controle.resumo != resumo;
            controle.resumo.clone_from(&resumo);
            let mudou_o_toque = controle.toque != toque;
            controle.toque = toque;
            let mudou_a_ativa = controle.chamada_ativa != ativa;
            controle.chamada_ativa = ativa;
            (mudou_o_resumo, mudou_o_toque, mudou_a_ativa)
        };
        if mudou_o_resumo {
            tracing::info!(estado = %resumo, "chamada");
        }
        if mudou_o_toque {
            match toque {
                // O "está tocando" (a janela da recebida, 6.7, segue o mesmo estado).
                Some(toque) => self.toque.tocar(toque),
                None => self.toque.parar(),
            }
        }
        if mudou_a_ativa {
            (self.chamada_ativa)(ativa);
        }
    }

    fn abrir(&self, novo: EstadoChamada) -> u64 {
        let g = {
            let mut controle = self.controle();
            controle.geracao += 1;
            controle.geracao
        };
        self.cancelar_trabalho();
        self.controle().trabalho = Some(Vec::new());
        self.definir(novo);
        g
    }

    /// Uma tarefa da chamada de agora (morre com ela). Sem chamada aberta, não roda.
    fn no_trabalho<F>(&self, tarefa: F) -> Option<AbortHandle>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let mut controle = self.controle();
        let trabalho = controle.trabalho.as_mut()?;
        trabalho.retain(|tarefa| !tarefa.is_finished());
        let tarefa = self.rt.spawn(tarefa).abort_handle();
        trabalho.push(tarefa.clone());
        Some(tarefa)
    }

    /// O que encerra roda fora do trabalho (o encerrar aborta o trabalho).
    fn em_seguida<F>(&self, tarefa: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.rt.spawn(tarefa);
    }

    fn cancelar_trabalho(&self) {
        let mut controle = self.controle();
        for tarefa in controle.trabalho.take().unwrap_or_default() {
            tarefa.abort();
        }
        controle.monitor = None;
        controle.limpeza_dos_ponteiros = None;
        controle.sincronizando = false;
        controle.ativando_video = false;
    }

    fn lembrar_encerrada(&self, id: i64) {
        lembrar(&mut self.controle().encerradas, id);
    }
}

fn lembrar(lista: &mut VecDeque<i64>, id: i64) {
    if lista.contains(&id) {
        return;
    }
    lista.push_back(id);
    while lista.len() > MAX_ENCERRADAS {
        lista.pop_front();
    }
}

fn nome_nos_dados(dados: Option<&Chamada>, usuario_id: i64) -> Option<String> {
    dados?
        .participantes
        .iter()
        .find(|p| p.usuario_id == usuario_id)
        .map(|p| p.nome.clone())
}

/// O aviso da recusa do servidor, com o texto dele quando é para a pessoa.
fn falhou(erro: &ErroApi) -> AvisoChamada {
    AvisoChamada::Falhou(erro.texto_do_servidor().map(str::to_owned))
}

fn ok<T>(resultado: Result<T, ErroApi>, o_que: &str) -> Option<T> {
    match resultado {
        Ok(valor) => Some(valor),
        Err(erro) => {
            tracing::warn!("{o_que} falhou: {}", erro.para_registro());
            None
        }
    }
}

fn registrar(resultado: Result<(), ErroApi>, o_que: &str) {
    let _ = ok(resultado, o_que);
}

fn ok_midia<T>(resultado: Result<T, FalhaDaMidia>, o_que: &str) -> Option<T> {
    match resultado {
        Ok(valor) => Some(valor),
        Err(falha) => {
            tracing::warn!("a mídia não conseguiu {o_que}: {falha}");
            None
        }
    }
}

fn registrar_midia(resultado: Result<(), FalhaDaMidia>, o_que: &str) {
    let _ = ok_midia(resultado, o_que);
}

/// Um inteiro do sinal: o número ou o texto com o número (o `longOrNull` do Kotlin).
fn inteiro(valor: Option<&Value>) -> Option<i64> {
    match valor? {
        Value::Number(numero) => numero.as_i64(),
        Value::String(texto) => texto.trim().parse().ok(),
        _ => None,
    }
}

/// Um número do sinal (o `floatOrNull` do Kotlin), sem o infinito nem o `NaN`.
fn real(valor: Option<&Value>) -> Option<f32> {
    let numero = match valor? {
        Value::Number(numero) => numero.as_f64()?,
        Value::String(texto) => texto.trim().parse().ok()?,
        _ => return None,
    };
    // A posição vai de 0 a 1 (e é limitada depois): o `f32` basta.
    let numero = numero as f32;
    numero.is_finite().then_some(numero)
}

/// Um booleano do sinal: o `true`/`false` ou o texto (o `booleanOrNull` do Kotlin).
fn booleano(valor: Option<&Value>) -> Option<bool> {
    match valor? {
        Value::Bool(sim) => Some(*sim),
        Value::String(texto) => match texto.as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn os_numeros_do_sinal_aceitam_o_texto_como_o_kotlin() {
        assert_eq!(inteiro(Some(&json!(5))), Some(5));
        assert_eq!(inteiro(Some(&json!("7"))), Some(7));
        assert_eq!(inteiro(Some(&json!(1.5))), None);
        assert_eq!(inteiro(Some(&json!(null))), None);
        assert_eq!(inteiro(None), None);
        assert_eq!(real(Some(&json!(0.25))), Some(0.25));
        assert_eq!(real(Some(&json!("0.5"))), Some(0.5));
        assert_eq!(real(Some(&json!("NaN"))), None);
        assert_eq!(real(Some(&json!("inf"))), None);
        assert_eq!(real(Some(&json!(true))), None);
        assert_eq!(booleano(Some(&json!(true))), Some(true));
        assert_eq!(booleano(Some(&json!("false"))), Some(false));
        assert_eq!(booleano(Some(&json!("sim"))), None);
        assert_eq!(booleano(Some(&json!(1))), None);
    }

    #[test]
    fn lembra_ate_32_chamadas_sem_repetir() {
        let mut lista = VecDeque::new();
        for id in 0..40 {
            lembrar(&mut lista, id);
            lembrar(&mut lista, id);
        }
        assert_eq!(lista.len(), MAX_ENCERRADAS);
        assert_eq!(lista.front(), Some(&8));
        assert_eq!(lista.back(), Some(&39));
    }
}

//! Os toasts de mensagem da conta (TODO 5.3, 5.4, 5.5 e 5.9; FC-603, FC-604, FC-605, FC-610;
//! NOT-01, NOT-02, NOT-03; doc 03 §7.8;
//! W `stores/chat.ts`; ≈ K `app` `notificacoes/NotificadorMensagens.kt` e
//! `AcoesNotificacaoReceiver.kt`). O app assina
//! [`ToastsDeMensagem::assinar`] e mostra cada [`AvisoDeToast`] com o `Notification` do Aylis.
//!
//! - **Quem notifica** é a regra dos avisos ([`AvisosDeMensagem`]): o toast segue o
//!   [`Aviso::Mostrar`] de cada conversa (não a arquivada, nem a aberta com a janela focada). A
//!   mensagem minha e a já lida nem chegam: o conteúdo é a não lida de outra pessoa mais nova do
//!   banco, que a sincronização acabou de gravar pelo `GET /mensagens` depois do
//!   `/mensagens/novas` (o WS 2 não diz a conversa). Também com o socket fechado: a atualização da
//!   regra D14 (2.17) passa pelo mesmo caminho.
//! - **A chave é o `mensagem_id`**: a mensagem já avisada não sai de novo (o WS 2 repetido, S3 e
//!   S47), nem depois de o toast fechar; a mensagem mais nova da conversa troca o toast.
//! - **A resposta a uma postagem** (WS 64, 5.9) sai como "<nome> respondeu a uma postagem", menos
//!   com a conversa aberta e focada, arquivada ou com a resposta minha (como o web).
//! - **Fecha** (5.5, o [`ToastAberto`] do `conversa_modelo::toast`): ao zerar o contador da
//!   conversa (também pela leitura em outro aparelho, percebida ao recarregar a lista, S43), ao
//!   arquivar (o [`Aviso::Fechar`] e a lista), ao abrir a conversa (a do uso do app e o clique,
//!   [`ToastsDeMensagem::fechar`]) e, todos, no fim da sessão ([`ToastsDeMensagem::fechar_todos`],
//!   pelo `Encerramento`, 2.4: o 401, o vencimento e o "Sair da conta").
//! - **As ações** (5.4): [`ToastsDeMensagem::marcar_como_lida`] e
//!   [`ToastsDeMensagem::responder`] (pela fila de envio, 3.9).
//!
//! O registro leva só os ids, nunca o conteúdo, o título ou o nome.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_modelo::conversa::Conversa;
use conversa_modelo::toast::{
    CorpoDoToast, MotivoDoFechamento, ToastAberto, ToastDeMensagem, identificador_do_avatar, resumo_do_toast,
};
use conversa_modelo::{Relogio, UrlAssinada};
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::avisos::{Aviso, AvisosDeMensagem};
use crate::contatos::ContatosRepositorio;
use crate::conversas::ConversasRepositorio;
use crate::downloads::DownloadsRepositorio;
use crate::envio::{EnvioMensagens, ErroEnvio};
use crate::mapeadores::entidade_para_mensagem;
use crate::mensagens::MensagensRepositorio;
use crate::no_banco::no_banco;
use crate::sessao::SessaoRepositorio;
use crate::sincronizacao::RespostaDePostagem;
use crate::uso::UsoDoApp;
use crate::{Estado, Eventos};

/// Quanto o toast espera a foto de quem mandou baixar; depois, vai com o ícone do app.
pub const ESPERA_DO_AVATAR: Duration = Duration::from_secs(3);

/// Quantas não lidas o "Marcar como lida" marca de uma vez (um pedido por mensagem, S9).
pub const LIMITE_DA_LEITURA: u32 = 500;

/// O que o app faz com os toasts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvisoDeToast {
    /// Mostra o toast da conversa: um por conversa, e este troca o que ela já tinha.
    Mostrar(ToastDeMensagem),
    /// O toast da conversa fecha.
    Fechar(i64),
    /// Todos fecham: a sessão acabou.
    FecharTodos,
}

/// O que os toasts usam do núcleo.
pub(crate) struct PecasDosToasts {
    pub(crate) banco: Arc<Banco>,
    pub(crate) usuario: Arc<Estado<Option<i64>>>,
    /// A sessão: sem ela, nenhum toast sai (o fim da sessão fecha os toasts antes de acabar com ela,
    /// e o usuário acima só some depois, pelo ciclo da sessão).
    pub(crate) sessao: SessaoRepositorio,
    pub(crate) conversas: ConversasRepositorio,
    pub(crate) contatos: ContatosRepositorio,
    pub(crate) downloads: DownloadsRepositorio,
    pub(crate) avisos: AvisosDeMensagem,
    pub(crate) mensagens: MensagensRepositorio,
    pub(crate) envio: EnvioMensagens,
    pub(crate) uso: UsoDoApp,
    pub(crate) relogio: Arc<dyn Relogio>,
}

/// Os toasts de mensagem da conta. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct ToastsDeMensagem {
    interno: Arc<Interno>,
}

struct Interno {
    pecas: PecasDosToasts,
    eventos: Eventos<AvisoDeToast>,
    memoria: Mutex<Memoria>,
}

#[derive(Default)]
struct Memoria {
    /// Sobe no fim da sessão: o toast que estava a caminho (a foto baixando) não sai.
    geracao: u64,
    /// Sobe a cada vez que o toast da conversa fecha (ou ela abre): o que estava a caminho não sai.
    marcas: BTreeMap<i64, u64>,
    /// Os toasts abertos, com o contador da conversa na lista.
    abertos: BTreeMap<i64, ToastAberto>,
    /// A mensagem mais nova já avisada de cada conversa (a chave, S3 e S47).
    avisadas: BTreeMap<i64, i64>,
}

impl Memoria {
    fn marca(&self, conversa_id: i64) -> (u64, u64) {
        (self.geracao, self.marcas.get(&conversa_id).copied().unwrap_or(0))
    }
}

impl ToastsDeMensagem {
    pub(crate) fn new(pecas: PecasDosToasts) -> Self {
        Self {
            interno: Arc::new(Interno {
                pecas,
                eventos: Eventos::new(),
                memoria: Mutex::new(Memoria::default()),
            }),
        }
    }

    /// Os toasts a mostrar e a fechar.
    pub fn assinar(&self) -> broadcast::Receiver<AvisoDeToast> {
        self.interno.eventos.assinar()
    }

    /// Liga as tarefas: os avisos (assinados antes de a sincronização começar), as respostas de
    /// postagem, a lista de conversas e a conversa aberta. O núcleo guarda e aborta as tarefas.
    pub(crate) fn iniciar(
        &self,
        rt: &Handle,
        mut avisos: broadcast::Receiver<Aviso>,
        mut respostas: broadcast::Receiver<RespostaDePostagem>,
    ) -> Vec<JoinHandle<()>> {
        let das_mensagens = rt.spawn({
            let interno = Arc::clone(&self.interno);
            async move {
                loop {
                    match avisos.recv().await {
                        Ok(Aviso::Mostrar(conversas)) => {
                            for conversa_id in conversas {
                                interno.mostrar_a_mensagem(conversa_id).await;
                            }
                        }
                        Ok(Aviso::Fechar(conversa_id)) => interno.fechar(conversa_id, MotivoDoFechamento::Arquivada),
                        Err(RecvError::Lagged(perdidos)) => {
                            tracing::warn!(perdidos, "avisos de mensagem perdidos: sem toast deles");
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
            }
        });
        let das_postagens = rt.spawn({
            let interno = Arc::clone(&self.interno);
            async move {
                loop {
                    match respostas.recv().await {
                        Ok(resposta) => interno.mostrar_a_resposta(resposta),
                        Err(RecvError::Lagged(perdidas)) => {
                            tracing::warn!(perdidas, "respostas de postagem perdidas: sem toast delas");
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
            }
        });
        let da_lista = rt.spawn({
            let interno = Arc::clone(&self.interno);
            let mut lista = interno.pecas.conversas.assinar();
            async move {
                while lista.changed().await.is_ok() {
                    let atuais = lista.borrow_and_update().clone();
                    interno.ao_mudar_a_lista(&atuais);
                }
            }
        });
        let da_aberta = rt.spawn({
            let interno = Arc::clone(&self.interno);
            let mut situacao = interno.pecas.uso.situacao().assinar();
            async move {
                let mut anterior = situacao.borrow_and_update().conversa_aberta;
                while situacao.changed().await.is_ok() {
                    let aberta = situacao.borrow_and_update().conversa_aberta;
                    if aberta != anterior
                        && let Some(conversa_id) = aberta
                    {
                        interno.fechar(conversa_id, MotivoDoFechamento::Aberta);
                    }
                    anterior = aberta;
                }
            }
        });
        vec![das_mensagens, das_postagens, da_lista, da_aberta]
    }

    /// Fecha o toast da conversa (o clique nele, que abre a conversa).
    pub fn fechar(&self, conversa_id: i64) {
        self.interno.fechar(conversa_id, MotivoDoFechamento::Aberta);
    }

    /// Fecha todos os toasts da conta: o fim da sessão (o `Encerramento`, 2.4). O que estava a
    /// caminho não sai, e as chaves avisadas da conta somem com ela.
    pub fn fechar_todos(&self) {
        {
            let mut memoria = self.interno.memoria();
            memoria.geracao += 1;
            memoria.marcas.clear();
            memoria.abertos.clear();
            memoria.avisadas.clear();
        }
        tracing::info!("os toasts da conta fecham: a sessão acabou");
        self.interno.eventos.enviar(AvisoDeToast::FecharTodos);
    }

    /// "Marcar como lida" no toast (5.4, K `AcoesNotificacaoReceiver`): o toast fecha, e cada não
    /// lida de outra pessoa da conversa vai ao `POST /mensagem/visualizar` (pelas
    /// [`MensagensRepositorio::marcar_vistas`], que gravam as vistas e baixam o contador da
    /// conversa). Devolve quantas ficaram vistas.
    pub async fn marcar_como_lida(&self, conversa_id: i64) -> usize {
        self.interno.fechar(conversa_id, MotivoDoFechamento::Lida);
        let Some(eu) = self.interno.pecas.usuario.atual() else {
            return 0;
        };
        let pecas = &self.interno.pecas;
        let ids: Vec<i64> = no_banco(&pecas.banco, "as não lidas do toast", move |b| {
            b.nao_lidas_de_outros(conversa_id, eu, LIMITE_DA_LEITURA)
        })
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|m| m.mensagem.id)
        .collect();
        let vistas = pecas.mensagens.marcar_vistas(conversa_id, ids).await;
        tracing::info!(conversa = conversa_id, vistas, "o toast marcou a conversa como lida");
        vistas
    }

    /// "Responder" no toast com o texto (5.4): o texto vai pela fila de envio (3.9) e a conversa
    /// fica lida, como o Kotlin. O Aylis ainda não dá o campo de texto do toast (IR-19): até lá, o
    /// "Responder" do app abre a conversa com o campo focado, e isto espera a IR-19.
    pub async fn responder(&self, conversa_id: i64, texto: &str) -> Result<i64, ErroEnvio> {
        let id = self.interno.pecas.envio.enviar_texto(conversa_id, texto).await?;
        tracing::info!(conversa = conversa_id, "a resposta do toast foi para a fila de envio");
        self.marcar_como_lida(conversa_id).await;
        Ok(id)
    }
}

impl Interno {
    fn memoria(&self) -> MutexGuard<'_, Memoria> {
        self.memoria.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A conversa avisou (5.3): o toast com a não lida de outra pessoa mais nova, se ela ainda não
    /// foi avisada.
    async fn mostrar_a_mensagem(&self, conversa_id: i64) {
        let Some(eu) = self.pecas.usuario.atual() else {
            return;
        };
        let marca = self.memoria().marca(conversa_id);
        let lidas = no_banco(&self.pecas.banco, "a mensagem do toast", move |b| {
            b.nao_lidas_de_outros(conversa_id, eu, 1)
        })
        .await;
        let Some(completa) = lidas.and_then(|mut l| l.pop()) else {
            tracing::debug!(
                conversa = conversa_id,
                "sem mensagem não lida de outra pessoa: sem toast"
            );
            return;
        };
        let mensagem = entidade_para_mensagem(completa);
        if ja_avisada(&self.memoria(), conversa_id, mensagem.id) {
            tracing::debug!(
                conversa = conversa_id,
                mensagem = mensagem.id,
                "a mensagem já tinha toast"
            );
            return;
        }
        let contato = self
            .pecas
            .contatos
            .outros()
            .into_iter()
            .find(|c| c.id == mensagem.remetente_id);
        let conversa = self.pecas.conversas.atuais().into_iter().find(|c| c.id == conversa_id);
        let titulo = contato
            .as_ref()
            .map(|c| c.nome.clone())
            .filter(|n| !n.trim().is_empty())
            .or_else(|| Some(mensagem.remetente.clone()).filter(|n| !n.trim().is_empty()));
        // A foto: a de quem mandou, senão a do grupo, senão o ícone do app (como o web).
        let foto = contato
            .and_then(|c| c.avatar_url)
            .or_else(|| conversa.and_then(|c| c.avatar_url));
        let avatar = self.baixar_a_foto(foto).await;
        let toast = ToastDeMensagem {
            conversa_id,
            mensagem_id: Some(mensagem.id),
            titulo,
            corpo: CorpoDoToast::Mensagem(resumo_do_toast(&mensagem)),
            quando: mensagem.data_efetiva(),
            avatar,
        };
        self.emitir(toast, marca);
    }

    /// A resposta de outra pessoa numa postagem (WS 64, 5.9; W `stores/chat.ts`, o caso 64): o
    /// toast da conversa, "<nome> respondeu a uma postagem", com o nome do grupo no título e o
    /// ícone do app, menos com a conversa aberta e focada, arquivada ou com a resposta minha (a
    /// sincronização já não avisa a minha; aqui, de novo).
    fn mostrar_a_resposta(&self, resposta: RespostaDePostagem) {
        let RespostaDePostagem {
            conversa_id,
            postagem_id,
            usuario_id,
        } = resposta;
        if self.pecas.usuario.atual().is_none_or(|eu| eu == usuario_id) {
            return;
        }
        let marca = self.memoria().marca(conversa_id);
        let conversa = self.pecas.conversas.atuais().into_iter().find(|c| c.id == conversa_id);
        let nome = self
            .pecas
            .contatos
            .outros()
            .into_iter()
            .find(|c| c.id == usuario_id)
            .map(|c| c.nome)
            .filter(|n| !n.trim().is_empty());
        let toast = ToastDeMensagem {
            conversa_id,
            mensagem_id: None,
            titulo: conversa.and_then(|c| c.descricao).filter(|d| !d.trim().is_empty()),
            corpo: CorpoDoToast::RespostaDePostagem { nome, usuario_id },
            quando: self.pecas.relogio.agora(),
            // Como o web: o toast da postagem vai com o ícone do app.
            avatar: None,
        };
        tracing::debug!(conversa = conversa_id, postagem = postagem_id, "resposta de postagem");
        self.emitir(toast, marca);
    }

    /// A foto do toast no cache de anexos, baixada agora se preciso (até [`ESPERA_DO_AVATAR`]).
    async fn baixar_a_foto(&self, foto: Option<UrlAssinada>) -> Option<PathBuf> {
        let foto = foto?;
        let identificador = identificador_do_avatar(&foto)?;
        self.pecas.downloads.guardar_url(&identificador, foto);
        match tokio::time::timeout(ESPERA_DO_AVATAR, self.pecas.downloads.baixar(&identificador)).await {
            Ok(Ok(caminho)) => Some(caminho),
            Ok(Err(erro)) => {
                tracing::debug!(erro = erro.para_registro(), "a foto do toast não baixou: vai o ícone");
                None
            }
            Err(_) => {
                tracing::debug!("a foto do toast demorou: vai o ícone");
                None
            }
        }
    }

    /// O toast sai, se nada mudou enquanto ele vinha: a conta é a mesma (`marca.0`), a conversa
    /// não fechou nem abriu (`marca.1`), não está na tela nem arquivada e, na mensagem, ela ainda
    /// não foi avisada nem lida.
    fn emitir(&self, toast: ToastDeMensagem, marca: (u64, u64)) {
        let conversa_id = toast.conversa_id;
        let atuais = self.pecas.conversas.atuais();
        let conversa = atuais.iter().find(|c| c.id == conversa_id);
        let mut memoria = self.memoria();
        // O fim da sessão já fechou os toasts da conta (o `Encerramento`): o que começou depois, no
        // meio do fim, não sai.
        if self.pecas.sessao.atual().is_none() {
            tracing::debug!(conversa = conversa_id, "o toast não sai: a sessão acabou");
            return;
        }
        if memoria.marca(conversa_id) != marca {
            tracing::debug!(
                conversa = conversa_id,
                "o toast não sai: a conversa abriu, fechou ou a conta saiu"
            );
            return;
        }
        if self.pecas.avisos.em_foco() == Some(conversa_id) || conversa.is_some_and(Conversa::arquivada) {
            tracing::debug!(
                conversa = conversa_id,
                "o toast não sai: a conversa está na tela ou arquivada"
            );
            return;
        }
        if let Some(mensagem_id) = toast.mensagem_id {
            if ja_avisada(&memoria, conversa_id, mensagem_id) {
                return;
            }
            if conversa.is_some_and(|c| c.nao_lidas <= 0 && c.ultima_mensagem_id >= mensagem_id) {
                tracing::debug!(conversa = conversa_id, "o toast não sai: a mensagem já foi lida");
                return;
            }
            memoria.avisadas.insert(conversa_id, mensagem_id);
        }
        memoria
            .abertos
            .insert(conversa_id, ToastAberto::novo(conversa_id, &atuais));
        tracing::info!(
            conversa = conversa_id,
            mensagem = toast.mensagem_id,
            com_foto = toast.avatar.is_some(),
            "toast de mensagem"
        );
        self.eventos.enviar(AvisoDeToast::Mostrar(toast));
    }

    fn fechar(&self, conversa_id: i64, motivo: MotivoDoFechamento) {
        let estava = {
            let mut memoria = self.memoria();
            *memoria.marcas.entry(conversa_id).or_default() += 1;
            memoria.abertos.remove(&conversa_id).is_some()
        };
        if estava {
            tracing::info!(conversa = conversa_id, ?motivo, "o toast fecha");
            self.eventos.enviar(AvisoDeToast::Fechar(conversa_id));
        }
    }

    /// A lista mudou (5.5): fecha o toast da conversa lida (o contador zerou), arquivada ou que
    /// saiu da lista.
    fn ao_mudar_a_lista(&self, conversas: &[Conversa]) {
        let fecham: Vec<(i64, MotivoDoFechamento)> = self
            .memoria()
            .abertos
            .iter_mut()
            .filter_map(|(&id, aberto)| aberto.ao_mudar_a_lista(conversas).map(|motivo| (id, motivo)))
            .collect();
        for (conversa_id, motivo) in fecham {
            self.fechar(conversa_id, motivo);
        }
    }
}

/// A `mensagem_id` (ou uma mais nova) da conversa já teve toast.
fn ja_avisada(memoria: &Memoria, conversa_id: i64, mensagem_id: i64) -> bool {
    memoria
        .avisadas
        .get(&conversa_id)
        .is_some_and(|&avisada| avisada >= mensagem_id)
}

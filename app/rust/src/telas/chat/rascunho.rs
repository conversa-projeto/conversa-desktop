//! O rascunho do campo do chat (TODO 7.18, FC-519, ENV-23; W `MessageInput.vue` com o
//! `services/rascunhos.ts`; K o `rascunho` do `ChatViewModel`): o texto com as menções, os
//! arquivos da faixa e a mensagem que o campo responde ficam no banco, por conta e conversa
//! ([`RascunhosRepositorio`]), e voltam quando a conversa abre de novo.
//!
//! - **Volta ao abrir**, e só no que está vazio (W: o que a pessoa já escreveu fica): o texto (sem
//!   o `on_change`: o texto que volta não avisa que estou digitando, como o web), com as menções
//!   escolhidas e destacadas e o cursor no fim; a citação do "Responder" (7.4), se a mensagem ainda
//!   está no banco desta conversa e abre o menu, e o campo não responde a outra; os arquivos,
//!   lidos do disco de novo pelo caminho da faixa (4.3: o que sumiu ou o tipo sem a permissão fica
//!   de fora).
//! - **Grava** 400 ms depois da última mudança (W `setTimeout`) e ao fechar o chat (K `onCleared`):
//!   só o que mudou desde o último gravado. Nada é gravado antes de a leitura terminar (o campo
//!   ainda vazio apagaria o guardado) nem com outra conta na sessão.
//! - **Sai na hora no envio** (W `limparCampo`) e no "Sair da conta" (o banco é apagado: W2, 2.4).
//! - A resposta a uma postagem (3.18) não entra (W `postagemRespondendo` fica fora do rascunho).
//!
//! O texto e as menções nunca vão ao registro.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use aylis::controls::Memo;
use aylis::core::{ComponentId, Ui};
use conversa_dados::{Estado, Eventos, Nucleo, Rascunho, RascunhosRepositorio};
use conversa_modelo::mencoes::extrair_mencoes_cruas;
use conversa_modelo::mensagem::TipoReferencia;
use tokio::sync::watch;
use tokio::task::AbortHandle;

use conversa_modelo::campo_rico::{ParteDoCampo, arquivos_do_rascunho, partes_do_rascunho};

use super::{Controle, EventoDoChat, acoes, ligacao, mencoes, pecas, por_os_arquivos_na_faixa};
use crate::generated::FrmChat;

/// A espera depois da última mudança do campo antes de gravar (W `MessageInput.vue`, 400 ms).
pub const ESPERA_PARA_GRAVAR: Duration = Duration::from_millis(400);

/// O rascunho da conversa aberta, do lado do ViewModel. Clonar é barato (os mesmos estados).
#[derive(Clone)]
pub(super) struct RascunhoDoChat {
    nucleo: Nucleo,
    repositorio: RascunhosRepositorio,
    conversa_id: i64,
    /// A conta da sessão quando o chat abriu: o chat que sobrar de outra conta não grava nesta.
    conta: Option<i64>,
    /// O texto do campo como vai ao servidor (as menções como `@[Nome](id)`): a tela conta cada
    /// mudança.
    campo: Arc<Estado<String>>,
    controle: Arc<Estado<Controle>>,
    /// O que está no banco: o lido ao abrir, depois o último gravado. `None` até a leitura
    /// terminar.
    gravado: Arc<Mutex<Option<Rascunho>>>,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl RascunhoDoChat {
    /// O rascunho da conversa `conversa_id` (`None` sem o banco: não há onde guardar).
    pub(super) fn novo(nucleo: &Nucleo, conversa_id: i64, controle: &Arc<Estado<Controle>>) -> Option<Self> {
        let repositorio = nucleo.rascunhos()?.clone();
        Some(Self {
            nucleo: nucleo.clone(),
            repositorio,
            conversa_id,
            conta: nucleo.sessao().atual().map(|s| s.usuario_id),
            campo: Arc::new(Estado::new(String::new())),
            controle: Arc::clone(controle),
            gravado: Arc::default(),
        })
    }

    /// Lê o guardado e o devolve ao campo; depois, grava a cada mudança. A tarefa vive com o chat.
    pub(super) fn iniciar(&self, eventos: Arc<Eventos<EventoDoChat>>) -> AbortHandle {
        let rascunho = self.clone();
        self.nucleo
            .rt()
            .spawn(async move {
                rascunho.restaurar(&eventos).await;
                rascunho.acompanhar().await;
            })
            .abort_handle()
    }

    /// O texto do campo mudou (`texto`, com as menções no formato do servidor).
    pub(super) fn campo_mudou(&self, texto: String) {
        self.campo.definir(texto);
    }

    /// A mensagem do campo foi: o rascunho sai do banco na hora (W `limparCampo`), e o que vier
    /// depois é de outra mensagem. Antes de a leitura terminar, o guardado não volta mais.
    pub(super) fn enviou(&self) {
        self.campo.definir(String::new());
        *travar(&self.gravado) = Some(Rascunho::default());
        // A tarefa termina sozinha, mesmo com o chat fechado.
        drop(self.repositorio.apagar(self.conversa_id));
    }

    /// O chat fechou (outra conversa, o fim da sessão): o que mudou desde o último gravado vai
    /// para o banco (K `onCleared`), sem esperar os 400 ms.
    pub(super) fn fechou(&self) {
        self.gravar_se_mudou();
    }

    /// O rascunho do campo agora: o texto com as peças marcadas (o campo rico), os arquivos que
    /// estão nele, na ordem, e a citação do "Responder".
    fn atual(&self) -> Rascunho {
        let controle = self.controle.atual();
        let texto = self.campo.atual();
        let anexos = arquivos_do_rascunho(&partes_do_rascunho(&texto))
            .into_iter()
            .map(PathBuf::from)
            .collect::<Vec<PathBuf>>();
        Rascunho {
            texto,
            anexos,
            referencia: controle.citando.map(|m| (TipoReferencia::Resposta, m.id)),
        }
    }

    /// Grava o rascunho de agora, se ele mudou desde o último gravado (depois da leitura e na
    /// conta do chat).
    fn gravar_se_mudou(&self) {
        if self.nucleo.sessao().atual().map(|s| s.usuario_id) != self.conta {
            return;
        }
        let atual = self.atual();
        let mut gravado = travar(&self.gravado);
        let Some(anterior) = gravado.as_mut() else {
            return;
        };
        if *anterior == atual {
            return;
        }
        anterior.clone_from(&atual);
        drop(gravado);
        drop(self.repositorio.guardar(self.conversa_id, atual));
    }

    /// A mensagem já foi enquanto o guardado era lido: ele não volta.
    fn enviou_antes(&self) -> bool {
        travar(&self.gravado).is_some()
    }

    /// Lê o guardado e o devolve ao campo, no que está vazio.
    async fn restaurar(&self, eventos: &Eventos<EventoDoChat>) {
        let lido = self.repositorio.ler(self.conversa_id).await;
        if let Some(lido) = &lido {
            self.devolver(lido, eventos).await;
        }
        let mut gravado = travar(&self.gravado);
        if gravado.is_none() {
            *gravado = Some(lido.unwrap_or_default());
        }
    }

    /// O texto primeiro (na hora), a citação (do banco) e os arquivos (do disco).
    async fn devolver(&self, lido: &Rascunho, eventos: &Eventos<EventoDoChat>) {
        if self.enviou_antes() {
            return;
        }
        if !lido.texto.trim().is_empty() {
            let mut voltou = false;
            self.campo.alterar(|campo| {
                if campo.is_empty() {
                    campo.clone_from(&lido.texto);
                    voltou = true;
                }
            });
            if voltou {
                eventos.enviar(EventoDoChat::Rascunho(lido.texto.clone()));
            }
        }
        if let Some((TipoReferencia::Resposta, citada_id)) = lido.referencia
            && let Some(mensagens) = self.nucleo.mensagens()
            && let Some(citada) = mensagens
                .buscar(self.conversa_id, citada_id)
                .await
                .filter(acoes::abre_o_menu)
            && !self.enviou_antes()
        {
            // A do "Responder no privado" (7.22), escolhida enquanto o rascunho era lido, fica no
            // lugar da salva (W `aplicarRascunho`).
            let agora = self.controle.atual();
            if agora.citando.is_none() && agora.respondendo.is_none() && agora.encaminhando.is_none() {
                self.controle.alterar(|c| {
                    if c.citando.is_none() && c.respondendo.is_none() && c.encaminhando.is_none() {
                        c.citando = Some(citada);
                    }
                });
            }
        }
        if !lido.anexos.is_empty() && self.controle.atual().anexos.is_empty() && !self.enviou_antes() {
            por_os_arquivos_na_faixa(&self.nucleo, lido.anexos.clone(), &self.controle, eventos).await;
            // A marca do arquivo que não voltou (sumiu, o tipo sem a permissão) sai do campo.
            eventos.enviar(EventoDoChat::ArquivosDoRascunhoVoltaram);
        }
    }

    /// Grava 400 ms depois da última mudança do campo ou do controle, enquanto o chat vive.
    async fn acompanhar(self) {
        let mut campo = self.campo.assinar();
        let mut controle = self.controle.assinar();
        campo.borrow_and_update();
        controle.borrow_and_update();
        loop {
            if !mudou(&mut campo, &mut controle).await {
                return;
            }
            loop {
                tokio::select! {
                    () = tokio::time::sleep(ESPERA_PARA_GRAVAR) => break,
                    segue = mudou(&mut campo, &mut controle) => if !segue {
                        return;
                    },
                }
            }
            self.gravar_se_mudou();
        }
    }
}

/// A próxima mudança do campo ou do controle (`false`: o chat foi).
async fn mudou(campo: &mut watch::Receiver<String>, controle: &mut watch::Receiver<Controle>) -> bool {
    tokio::select! {
        mudou = campo.changed() => mudou.is_ok(),
        mudou = controle.changed() => mudou.is_ok(),
    }
}

/// O campo do chat `frm` mudou (o texto, a menção escolhida ou colada): o ViewModel fica com o
/// texto como vai ao servidor, para o rascunho.
pub(crate) fn acompanhar(ui: &Ui, frm: &FrmChat) {
    if let Some(tela) = &frm.data.tela {
        // O campo rico: as peças marcadas no lugar delas (ENV-21, ENV-28).
        tela.vm.ao_mudar_o_campo(pecas::texto_do_rascunho(ui, frm));
    }
}

/// O texto do rascunho voltou (o [`EventoDoChat::Rascunho`], com as menções no formato do
/// servidor): ele entra no campo do chat `form` se o campo ainda está vazio, sem o `on_change`,
/// com as menções escolhidas e destacadas e o cursor no fim.
pub(crate) fn restaurar(ui: &mut Ui, form: ComponentId, texto: String) {
    ui.with_form::<FrmChat>(form, move |frm, ui| {
        let campo = frm.memMensagem;
        if !campo.text(ui).is_empty() {
            return;
        }
        let (limpo, escolhidas) = extrair_mencoes_cruas(&texto);
        let partes = partes_do_rascunho(&limpo);
        if partes.iter().all(|p| matches!(p, ParteDoCampo::Texto(_))) {
            ui.without_change_events(|ui| campo.set_text(ui, limpo.as_str()));
        } else if let Some(c) = FrmChat::components_of(ui, form) {
            // As peças voltam no lugar delas; cada uma avisa o `on_change`, que não vira o
            // "digitando" (o texto que volta não avisa, como o web).
            let avisos = pecas::restaurar(ui, &c, partes);
            frm.data.avisos_do_rascunho += avisos;
        }
        mencoes::juntar(ui, frm, escolhidas);
        if let Some(c) = FrmChat::components_of(ui, form) {
            ligacao::campo_mudou(ui, &c);
        }
        if let Some(memo) = ui.get_mut::<Memo>(campo.id) {
            memo.select(usize::MAX, usize::MAX);
        }
    });
}

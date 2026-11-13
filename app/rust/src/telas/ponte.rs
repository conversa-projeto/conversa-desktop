use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use aylis::core::{ComponentId, Poster, Ui};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, watch};
use tokio::task::AbortHandle;

/// Liga os canais do núcleo a um form (doc 07 §3.8). Cada assinatura é uma tarefa no `tokio` que
/// espera o canal e entrega à tela por `Poster::post_to(form, …)`, a única volta à tela (o `Ui` não
/// é `Send`).
///
/// **Fica no `Data` do form.** Quando o Aylis libera o form (`ui.free`), a instância e o `Data`
/// caem, e o `Drop` daqui encerra as tarefas. Uma entrega que já estava na fila da tela quando o
/// form saiu é descartada pelo `post_to`. O `post_to` do Aylis não avisa quem postou que descartou
/// (não devolve nada): quem encerra a tarefa é o `Drop`, não a entrega.
///
/// Fechar um form não o libera no Aylis (o `close` só esconde). O form que deve parar ao fechar
/// chama `ui.free` no `on_close`, como o `frmExemplo`. O principal, que fecha para a bandeja,
/// continua recebendo.
pub struct Ponte {
    form: ComponentId,
    poster: Poster,
    rt: Handle,
    tarefas: Vec<AbortHandle>,
}

impl Ponte {
    /// A ponte do form `form`, com as tarefas no runtime `rt` (o do núcleo).
    pub fn new(ui: &Ui, form: ComponentId, rt: Handle) -> Self {
        Self {
            form,
            poster: ui.poster(),
            rt,
            tarefas: Vec::new(),
        }
    }

    /// Mostra o valor de agora e cada mudança de um estado (`watch`), com `aplicar` na thread da
    /// tela. Mudanças seguidas antes de a tela rodar viram uma entrega só, com o valor mais novo:
    /// há no máximo uma entrega na fila da tela por assinatura.
    pub fn estado<T, F>(&mut self, mut origem: watch::Receiver<T>, aplicar: F)
    where
        T: Clone + Send + Sync + 'static,
        F: Fn(&mut Ui, T) + Send + Sync + 'static,
    {
        let aplicar = Arc::new(aplicar);
        let na_fila = Arc::new(AtomicBool::new(false));
        let (form, poster) = (self.form, self.poster.clone());
        // A primeira volta entrega o valor de agora.
        origem.mark_changed();
        let tarefa = self.rt.spawn(async move {
            while origem.changed().await.is_ok() {
                // Já há uma entrega na fila: ela lê o valor na hora de rodar, e vê este também.
                if na_fila.swap(true, Ordering::AcqRel) {
                    continue;
                }
                let (mais_novo, aplicar, na_fila) = (origem.clone(), Arc::clone(&aplicar), Arc::clone(&na_fila));
                poster.post_to(form, move |ui| {
                    // Antes de ler: uma mudança daqui em diante posta outra entrega.
                    na_fila.store(false, Ordering::Release);
                    let valor = mais_novo.borrow().clone();
                    aplicar(ui, valor);
                });
            }
        });
        self.tarefas.push(tarefa.abort_handle());
    }

    /// Como [`estado`](Self::estado), chamando um método do form na instância aberta:
    /// `ponte.estado_no_form(vm.estado(), FrmExemplo::mostrar)`.
    pub fn estado_no_form<Frm: 'static, T>(&mut self, origem: watch::Receiver<T>, metodo: fn(&mut Frm, &mut Ui, T))
    where
        T: Clone + Send + Sync + 'static,
    {
        let form = self.form;
        self.estado(origem, move |ui, valor| {
            ui.with_form::<Frm>(form, move |frm, ui| metodo(frm, ui, valor));
        });
    }

    /// Entrega cada evento (`broadcast`), na ordem, com `aplicar` na thread da tela. Se a tela
    /// ficou para trás e o canal descartou eventos, registra quantos e segue.
    pub fn eventos<T, F>(&mut self, mut origem: broadcast::Receiver<T>, aplicar: F)
    where
        T: Clone + Send + 'static,
        F: Fn(&mut Ui, T) + Send + Sync + 'static,
    {
        let aplicar = Arc::new(aplicar);
        let (form, poster) = (self.form, self.poster.clone());
        let tarefa = self.rt.spawn(async move {
            loop {
                match origem.recv().await {
                    Ok(evento) => {
                        let aplicar = Arc::clone(&aplicar);
                        poster.post_to(form, move |ui| aplicar(ui, evento));
                    }
                    Err(RecvError::Lagged(perdidos)) => {
                        tracing::warn!(perdidos, "a tela ficou para trás e perdeu eventos");
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        });
        self.tarefas.push(tarefa.abort_handle());
    }

    /// Como [`eventos`](Self::eventos), chamando um método do form na instância aberta.
    pub fn eventos_no_form<Frm: 'static, T>(&mut self, origem: broadcast::Receiver<T>, metodo: fn(&mut Frm, &mut Ui, T))
    where
        T: Clone + Send + 'static,
    {
        let form = self.form;
        self.eventos(origem, move |ui, evento| {
            ui.with_form::<Frm>(form, move |frm, ui| metodo(frm, ui, evento));
        });
    }

    /// Quantas assinaturas foram feitas (uma tarefa pode já ter terminado: o canal fechou).
    pub fn assinaturas(&self) -> usize {
        self.tarefas.len()
    }

    /// Encerra as tarefas (o `Drop` chama). As entregas já na fila da tela ainda rodam, se o form
    /// existir.
    pub fn parar(&mut self) {
        for tarefa in self.tarefas.drain(..) {
            tarefa.abort();
        }
    }
}

impl Drop for Ponte {
    fn drop(&mut self) {
        self.parar();
    }
}

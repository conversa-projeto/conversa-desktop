//! O tema escolhido (TODO 8.13, FC-805, CFG-02, DSK-13; ≈ K `core/data`
//! `preferencias/PreferenciasRepositorio.kt`, o `tema`): a escolha da aba Aparência › Tema, guardada
//! nas preferências deste computador (`Preferencias::tema`, com as chaves do Kotlin), para todas as
//! contas. Quem aplica nas janelas e escuta o Windows é o app; o padrão é o claro
//! ([`PreferenciaTema`]).
//!
//! Como a barra oculta (2.30): a escolha vale na hora, e a gravação, fora da thread da tela, leva o
//! valor de quando grava (o último clique ganha). O mesmo vale para o tema pronto das cores (8.22)
//! e para as cores editadas à mão (9.12, por tema; escolher um tema pronto as apaga).

use std::sync::Arc;

use conversa_modelo::aparencia::PreferenciaTema;
use conversa_modelo::cores_personalizadas::{CoresPersonalizadas, ModoDasCores};
use conversa_modelo::temas_prontos::TemaPronto;
use conversa_sessao::PreferenciasStore;
use tokio::runtime::Handle;

use crate::Estado;

/// O tema escolhido e a gravação dele.
#[derive(Clone)]
pub struct AparenciaRepositorio {
    preferencias: Option<Arc<PreferenciasStore>>,
    rt: Handle,
    tema: Arc<Estado<PreferenciaTema>>,
    /// O tema pronto das cores (8.22), pela chave.
    tema_pronto: Arc<Estado<&'static str>>,
    /// As cores editadas à mão (9.12), por cima do tema pronto.
    cores: Arc<Estado<CoresPersonalizadas>>,
}

impl AparenciaRepositorio {
    /// Lê o tema guardado (sem as preferências, ou sem a chave, o padrão).
    pub fn new(preferencias: Option<Arc<PreferenciasStore>>, rt: Handle) -> Self {
        let guardadas = preferencias.as_ref().map(|p| p.ler());
        let tema = PreferenciaTema::de(guardadas.as_ref().and_then(|p| p.tema.as_deref()));
        let tema_pronto = TemaPronto::de(guardadas.as_ref().and_then(|p| p.tema_pronto.as_deref())).id;
        let cores = guardadas
            .as_ref()
            .map(|p| CoresPersonalizadas::das_guardadas(&p.cores_personalizadas))
            .unwrap_or_default();
        Self {
            preferencias,
            rt,
            tema: Arc::new(Estado::new(tema)),
            tema_pronto: Arc::new(Estado::new(tema_pronto)),
            cores: Arc::new(Estado::new(cores)),
        }
    }

    /// O tema escolhido agora.
    pub fn tema(&self) -> PreferenciaTema {
        self.tema.atual()
    }

    /// Troca o tema. Vale na hora; o mesmo de agora não grava. A gravação vai às preferências
    /// fora da thread de quem chama, com o tema de quando grava.
    pub fn definir(&self, tema: PreferenciaTema) {
        if !self.tema.definir(tema) {
            return;
        }
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&self.tema);
        self.rt.spawn_blocking(move || {
            let tema = atual.atual();
            if let Err(erro) = preferencias.alterar(|p| p.tema = Some(tema.chave().to_owned())) {
                tracing::warn!(%erro, tema = tema.chave(), "o tema não foi guardado: ele volta ao de antes na próxima abertura");
            }
        });
    }

    /// O tema pronto das cores escolhido agora (TODO 8.22; sem escolha, o "Padrão").
    pub fn tema_pronto(&self) -> &'static TemaPronto {
        TemaPronto::de(Some(self.tema_pronto.atual()))
    }

    /// Troca o tema pronto. Vale na hora; o mesmo de agora não grava. Como o tema, a gravação vai
    /// às preferências fora da thread de quem chama, com o de quando grava.
    pub fn definir_tema_pronto(&self, tema: &'static TemaPronto) {
        if !self.tema_pronto.definir(tema.id) {
            return;
        }
        // Escolher um tema começa dele: as cores editadas à mão são apagadas (9.12, como no web).
        self.cores.definir(CoresPersonalizadas::default());
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&self.tema_pronto);
        let cores = Arc::clone(&self.cores);
        self.rt.spawn_blocking(move || {
            let id = atual.atual();
            let guardar = cores.atual().para_guardar();
            if let Err(erro) = preferencias.alterar(|p| {
                p.tema_pronto = Some(id.to_owned());
                p.cores_personalizadas = guardar;
            }) {
                tracing::warn!(%erro, tema_pronto = id, "o tema pronto não foi guardado: ele volta ao de antes na próxima abertura");
            }
        });
    }

    /// As cores editadas à mão agora (TODO 9.12), por cima do tema pronto.
    pub fn cores_personalizadas(&self) -> CoresPersonalizadas {
        self.cores.atual()
    }

    /// Edita a cor do `token` no `modo` (o claro ou o escuro). Vale na hora e é guardada fora da
    /// thread de quem chama; `false`: recusada (o token não é editável ou a cor não é cheia) ou a
    /// mesma de agora, e nada muda.
    pub fn definir_cor(&self, modo: ModoDasCores, token: &str, valor: &str) -> bool {
        let mut cores = self.cores.atual();
        if !cores.definir(modo, token, valor) {
            return false;
        }
        self.cores.definir(cores);
        self.gravar_as_cores();
        true
    }

    /// Volta ao tema pronto as cores dos `tokens` no `modo` (`None`: todas as do modo). `false`:
    /// nenhuma estava editada.
    pub fn restaurar_cores(&self, modo: ModoDasCores, tokens: Option<&[&str]>) -> bool {
        let mut cores = self.cores.atual();
        if !cores.restaurar(modo, tokens) {
            return false;
        }
        self.cores.definir(cores);
        self.gravar_as_cores();
        true
    }

    /// Grava as cores de quando grava (o último clique ganha), fora da thread de quem chama.
    fn gravar_as_cores(&self) {
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let cores = Arc::clone(&self.cores);
        self.rt.spawn_blocking(move || {
            let guardar = cores.atual().para_guardar();
            if let Err(erro) = preferencias.alterar(|p| p.cores_personalizadas = guardar) {
                tracing::warn!(%erro, "as cores editadas não foram guardadas: elas voltam às de antes na próxima abertura");
            }
        });
    }
}

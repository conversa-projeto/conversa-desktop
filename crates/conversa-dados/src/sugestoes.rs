//! A sugestão de texto da IA ao digitar (TODO 7.30, FC-523, ENV-25; doc 01 §13.6; K `core/data`
//! `ia/SugestoesRepositorio.kt`; W `composables/useSugestaoIa.ts`).
//!
//! - **Ligada** só com a IA do servidor (`recursos.ia`, 4.12) e a escolha da pessoa ("Sugerir a
//!   continuação ao digitar", nas preferências do computador, ligada até ela desligar; W
//!   `conversa.sugestoesIa` no `localStorage`). A escolha vale na hora e vai ao disco fora da
//!   thread da tela, com o valor de quando grava (o último clique ganha), como a mídia só ao
//!   clicar (4.22).
//! - **A falha não é erro** (W e K): a sugestão volta vazia. Quem pede cancela o pedido de antes
//!   largando a tarefa (o servidor cancela o da IA).
//! - O texto digitado e a sugestão são conteúdo de mensagem: nunca vão ao registro.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use conversa_rede::ConversaApi;
use conversa_rede::dto::PedirSugestaoRequisicao;
use conversa_sessao::PreferenciasStore;
use tokio::runtime::Handle;

use crate::recursos::RecursosRepositorio;

/// As sugestões de texto da sessão. Clonar é barato (o mesmo repositório).
#[derive(Clone)]
pub struct SugestoesRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    api: ConversaApi,
    recursos: RecursosRepositorio,
    preferencias: Option<Arc<PreferenciasStore>>,
    /// A escolha da pessoa, valendo na hora (a gravação vai depois).
    preferencia: Arc<AtomicBool>,
}

impl SugestoesRepositorio {
    pub(crate) fn new(
        rt: Handle,
        api: ConversaApi,
        recursos: RecursosRepositorio,
        preferencias: Option<Arc<PreferenciasStore>>,
    ) -> Self {
        // Sem as preferências (os testes), ligada, como o padrão.
        let preferencia = preferencias.as_ref().is_none_or(|p| p.ler().sugestoes_ia);
        Self {
            interno: Arc::new(Interno {
                rt,
                api,
                recursos,
                preferencias,
                preferencia: Arc::new(AtomicBool::new(preferencia)),
            }),
        }
    }

    /// A IA do servidor está ligada: a chave da Privacidade só aparece assim (K `disponivel`).
    pub fn disponivel(&self) -> bool {
        self.interno.recursos.ia_ligada()
    }

    /// A escolha da pessoa ("Sugerir a continuação ao digitar").
    pub fn preferencia(&self) -> bool {
        self.interno.preferencia.load(Ordering::SeqCst)
    }

    /// Pedir sugestões agora: a IA do servidor e a escolha da pessoa (K `ligadas`).
    pub fn ligadas(&self) -> bool {
        self.disponivel() && self.preferencia()
    }

    /// Liga ou desliga as sugestões (a chave da Privacidade). Vale na hora; a gravação vai às
    /// preferências fora da thread da tela e leva o valor de quando grava.
    pub fn definir(&self, ligadas: bool) {
        let interno = &self.interno;
        if interno.preferencia.swap(ligadas, Ordering::SeqCst) == ligadas {
            return;
        }
        let Some(preferencias) = interno.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&interno.preferencia);
        interno.rt.spawn_blocking(move || {
            if let Err(erro) = preferencias.alterar(|p| p.sugestoes_ia = atual.load(Ordering::SeqCst)) {
                tracing::warn!(%erro, "a escolha das sugestões da IA não foi guardada: volta à de antes na próxima abertura");
            }
        });
    }

    /// A continuação de `texto` na conversa `conversa_id` (o que vem depois do cursor); vazia se a
    /// IA não sugeriu ou falhou (a falha não é erro, W e K). Largar a tarefa cancela o pedido.
    pub async fn sugerir(&self, conversa_id: i64, texto: String) -> String {
        let corpo = PedirSugestaoRequisicao { conversa_id, texto };
        match self.interno.api.sugerir_texto(&corpo).await {
            Ok(dto) => dto.sugestao,
            Err(erro) => {
                tracing::debug!(conversa_id, "a sugestão da IA não veio: {}", erro.para_registro());
                String::new()
            }
        }
    }
}

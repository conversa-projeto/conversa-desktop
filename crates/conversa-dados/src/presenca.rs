//! A presença dos contatos (≈ K `core/data` `PresencaRepositorio.kt`; doc 01 §15).
//!
//! Na 1.15, o que a ressincronização usa: reler `GET /contatos/presenca` e, quando chega mensagem
//! numa conversa, esquecer quem digitava nela. O resto do Kotlin entra com a presença da Etapa 2:
//! o 60 e o 63 do socket, o 4 e o 5 com a expiração do web, quem está com a conversa aberta e a
//! minha presença (o 63 que o app manda só quando muda).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use conversa_modelo::presenca::{EstadoPresenca, PresencaContato};
use conversa_rede::ConversaApi;

use crate::Estado;

/// Conversa → os usuários fazendo algo nela (digitando, gravando).
pub type PorConversa = HashMap<i64, HashSet<i64>>;

/// A presença. Clonar é barato (os clones são o mesmo repositório).
#[derive(Clone)]
pub struct PresencaRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    /// O usuário da sessão (o login põe; Etapa 2).
    usuario: Arc<Estado<Option<i64>>>,
    presencas: Estado<HashMap<i64, PresencaContato>>,
    digitando: Estado<PorConversa>,
    gravando: Estado<PorConversa>,
}

impl PresencaRepositorio {
    pub fn new(api: ConversaApi, usuario: Arc<Estado<Option<i64>>>) -> Self {
        Self {
            interno: Arc::new(Interno {
                api,
                usuario,
                presencas: Estado::default(),
                digitando: Estado::default(),
                gravando: Estado::default(),
            }),
        }
    }

    /// Usuário → estado e "visto por último" (quem não está aqui está offline).
    pub fn presencas(&self) -> &Estado<HashMap<i64, PresencaContato>> {
        &self.interno.presencas
    }

    /// Conversa → quem está digitando nela.
    pub fn digitando(&self) -> &Estado<PorConversa> {
        &self.interno.digitando
    }

    /// Conversa → quem está gravando áudio nela.
    pub fn gravando(&self) -> &Estado<PorConversa> {
        &self.interno.gravando
    }

    /// `GET /contatos/presenca`. A lista não traz o meu estado: ele fica como o socket mandou.
    /// `false` se a busca falhou (o que havia continua).
    pub async fn recarregar_online(&self) -> bool {
        let lista = match self.interno.api.contatos_presenca().await {
            Ok(lista) => lista,
            Err(erro) => {
                tracing::info!("a presença não recarregou: {}", erro.para_registro());
                return false;
            }
        };
        let eu = self.interno.usuario.atual();
        self.interno.presencas.alterar(|atual| {
            let meu = eu.and_then(|eu| atual.get(&eu).map(|p| (eu, *p)));
            *atual = lista
                .into_iter()
                .map(|p| {
                    let estado = EstadoPresenca::de(&p.estado).unwrap_or(EstadoPresenca::Offline);
                    (
                        p.usuario_id,
                        PresencaContato {
                            estado,
                            visto_em: p.visto_em,
                        },
                    )
                })
                .collect();
            if let Some((eu, presenca)) = meu {
                atual.insert(eu, presenca);
            }
        });
        true
    }

    /// Chegou mensagem nessa conversa: quem digitava ou gravava terminou (como no web).
    pub fn limpar_digitando(&self, conversa_id: i64) {
        for mapa in [&self.interno.digitando, &self.interno.gravando] {
            if mapa.atual().contains_key(&conversa_id) {
                mapa.alterar(|m| {
                    m.remove(&conversa_id);
                });
            }
        }
    }

    /// Marca alguém digitando (`gravacao` falso) ou gravando numa conversa. Quem chama é o 4 e o 5
    /// do socket, com a expiração, na Etapa 2.
    pub fn marcar(&self, gravacao: bool, conversa_id: i64, usuario_id: i64) {
        let mapa = if gravacao {
            &self.interno.gravando
        } else {
            &self.interno.digitando
        };
        mapa.alterar(|m| {
            m.entry(conversa_id).or_default().insert(usuario_id);
        });
    }

    /// Fim da sessão.
    pub fn limpar(&self) {
        self.interno.presencas.definir(HashMap::new());
        self.interno.digitando.definir(HashMap::new());
        self.interno.gravando.definir(HashMap::new());
    }
}

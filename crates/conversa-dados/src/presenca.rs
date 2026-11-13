//! A presença dos contatos (≈ K `core/data` `PresencaRepositorio.kt`; doc 01 §15).
//!
//! - **O estado de cada um** (2.15, FC-213, PRE-01): a lista `GET /contatos/presenca` a cada
//!   conexão do socket (a ressincronização) e cada WS 60 `{usuario_id, online, estado, visto_em}`.
//!   O servidor só manda quem tem conversa direta comigo, e o meu próprio estado logo depois do
//!   login no socket (é ele que a barra mostra).
//! - **Sem o socket, o meu estado some** (como o `onclose` do web, `769bd7d`): os outros me veem
//!   offline, e a barra também. O dos outros fica até a próxima lista.
//! - Quando chega mensagem numa conversa, quem digitava nela terminou (1.15).
//!
//! O resto do Kotlin entra depois: a minha presença pelo WS 63 (2.16), quem está com a conversa
//! aberta (2.21) e o 4 e o 5 com a expiração do web (3.17).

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

    /// O WS 60: o estado de alguém (o meu também). O `visto_em` que não é data conta como se não
    /// tivesse vindo.
    pub(crate) fn ao_receber_status(
        &self,
        usuario_id: i64,
        online: bool,
        estado: Option<&str>,
        visto_em: Option<&str>,
    ) {
        let visto = visto_em.and_then(conversa_rede::json::ler_instante);
        self.interno.presencas.alterar(|atual| {
            let novo = PresencaContato::do_status(estado, online, visto, atual.get(&usuario_id));
            atual.insert(usuario_id, novo);
        });
    }

    /// O socket caiu ou ainda não entrou: o meu estado fica desconhecido até o 60 do próximo login.
    pub(crate) fn esquecer_o_meu(&self) {
        let Some(eu) = self.interno.usuario.atual() else {
            return;
        };
        if self.interno.presencas.atual().contains_key(&eu) {
            self.interno.presencas.alterar(|atual| {
                atual.remove(&eu);
            });
        }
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
    /// do socket, com a expiração (3.17).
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

//! Os servidores ICE de cada conexão (TODO 6.3, FC-702; doc 01 §9.5; ≈ K `MidiaWebRtc.kt`
//! `buscarIce` e `configuracao`).
//!
//! O `GET /api/ice` vem **antes de cada** conexão (a credencial do TURN vale 1 h), em camelCase, com o
//! `urls` em lista (desde o servidor `383eaaa`, o TURN por UDP primeiro) ou em texto (o antigo): o
//! `IceDto` do `conversa-rede` lê os dois. A `iceTransportPolicy` `relay` (o servidor força o TURN:
//! o MediaMTX só é alcançável pelo coturn) vira [`PoliticaIce::SoRelay`], mas só se houver servidor:
//! sem nenhum, a política `relay` não acharia caminho nenhum.
//!
//! Se o `GET /api/ice` falhar, a conexão segue sem TURN (como o Kotlin): no desenvolvimento, na mesma
//! máquina do MediaMTX, ainda pode conectar; e o erro vai ao registro, sem a credencial.

use conversa_modelo::chamada::ServidoresIce;
use conversa_rede::ConversaApi;

use crate::motor::Futuro;

/// Quem dá os servidores ICE na hora de abrir cada conexão (a `ConversaApi` de verdade; o
/// [`IceFixo`](crate::falsos::IceFixo) nos testes).
pub trait FonteDoIce: Send + Sync {
    /// Nunca falha: sem resposta, nenhum servidor e a política de todos.
    fn buscar(&self) -> Futuro<'_, ServidoresIce>;
}

impl FonteDoIce for ConversaApi {
    fn buscar(&self) -> Futuro<'_, ServidoresIce> {
        Box::pin(async move {
            match self.ice().await {
                Ok(dto) => {
                    let ice = dto.para_modelo();
                    tracing::debug!("ICE: {}", resumo_do_ice(&ice));
                    ice
                }
                Err(erro) => {
                    tracing::warn!("GET /ice falhou: {}; segue sem TURN", erro.para_registro());
                    ServidoresIce {
                        servidores: Vec::new(),
                        somente_relay: false,
                    }
                }
            }
        })
    }
}

/// Por onde a mídia pode passar (o `iceTransportPolicy` da `RTCConfiguration`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoliticaIce {
    /// Qualquer candidato (o padrão do WebRTC).
    Todos,
    /// Só pelo TURN.
    SoRelay,
}

/// Os servidores que servem (com alguma URL) e a política: `relay` só quando o servidor pediu e há
/// servidor (≈ K `configuracao`).
pub fn configuracao(ice: &ServidoresIce) -> (Vec<&conversa_modelo::chamada::ServidorIce>, PoliticaIce) {
    let servidores: Vec<_> = ice.servidores.iter().filter(|s| !s.urls.is_empty()).collect();
    let politica = if ice.somente_relay && !servidores.is_empty() {
        PoliticaIce::SoRelay
    } else {
        PoliticaIce::Todos
    };
    (servidores, politica)
}

/// "turn:h:3478?transport=udp, turns:h:443?transport=tcp (só pelo TURN)": para o registro, **sem** o
/// usuário nem a credencial do TURN.
pub fn resumo_do_ice(ice: &ServidoresIce) -> String {
    let urls: Vec<&str> = ice
        .servidores
        .iter()
        .flat_map(|s| s.urls.iter().map(String::as_str))
        .collect();
    let lista = if urls.is_empty() {
        "nenhum servidor".to_owned()
    } else {
        urls.join(", ")
    };
    if ice.somente_relay {
        format!("{lista} (só pelo TURN)")
    } else {
        lista
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::Segredo;
    use conversa_modelo::chamada::ServidorIce;

    use super::*;

    fn servidor(urls: &[&str]) -> ServidorIce {
        ServidorIce {
            urls: urls.iter().map(|u| (*u).to_owned()).collect(),
            usuario: Some("1791:7".into()),
            credencial: Some(Segredo::new("credencial-do-turn")),
        }
    }

    #[test]
    fn relay_so_quando_o_servidor_pede_e_ha_servidor() {
        let com = ServidoresIce {
            servidores: vec![servidor(&["turn:h:3478?transport=udp"])],
            somente_relay: true,
        };
        assert_eq!(configuracao(&com).1, PoliticaIce::SoRelay);

        let todos = ServidoresIce {
            somente_relay: false,
            ..com.clone()
        };
        assert_eq!(configuracao(&todos).1, PoliticaIce::Todos);

        // Sem servidor (ou só com servidor sem URL), `relay` não acharia caminho nenhum.
        let vazio = ServidoresIce {
            servidores: vec![servidor(&[])],
            somente_relay: true,
        };
        let (servidores, politica) = configuracao(&vazio);
        assert!(servidores.is_empty());
        assert_eq!(politica, PoliticaIce::Todos);
    }

    #[test]
    fn o_resumo_tem_as_urls_e_nunca_a_credencial() {
        let ice = ServidoresIce {
            servidores: vec![
                servidor(&["turn:h:3478?transport=udp", "turn:h:3478?transport=tcp"]),
                servidor(&["turns:h:443?transport=tcp"]),
            ],
            somente_relay: true,
        };
        let resumo = resumo_do_ice(&ice);
        assert_eq!(
            resumo,
            "turn:h:3478?transport=udp, turn:h:3478?transport=tcp, turns:h:443?transport=tcp (só pelo TURN)"
        );
        assert!(!resumo.contains("credencial-do-turn") && !resumo.contains("1791"));
        let vazio = ServidoresIce {
            servidores: Vec::new(),
            somente_relay: false,
        };
        assert_eq!(resumo_do_ice(&vazio), "nenhum servidor");
    }
}

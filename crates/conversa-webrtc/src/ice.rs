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
                    let ice = sem_loopback(dto.para_modelo(), ip_desta_maquina());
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

/// O TURN em `localhost` (o servidor de desenvolvimento devolve o nome que o cliente usou para a API)
/// não é alcançável pela libwebrtc: ela abre os sockets nos endereços das placas de rede e ignora o
/// loopback, e a coleta termina sem candidato nenhum (registro `2026-11-28-44`). Em `turn:` com
/// `localhost`, `127.0.0.1` ou `[::1]`, o host vira o IP de rede desta máquina, onde o Docker também
/// publica a porta do coturn. O `turns:` fica como está (o TLS confere o nome), e sem IP também.
pub fn sem_loopback(mut ice: ServidoresIce, ip: Option<std::net::IpAddr>) -> ServidoresIce {
    let Some(ip) = ip.filter(|ip| !ip.is_loopback() && !ip.is_unspecified()) else {
        return ice;
    };
    let host = match ip {
        std::net::IpAddr::V4(v4) => v4.to_string(),
        std::net::IpAddr::V6(v6) => format!("[{v6}]"),
    };
    for servidor in &mut ice.servidores {
        for url in &mut servidor.urls {
            for loopback in ["localhost", "127.0.0.1", "[::1]"] {
                let prefixo = format!("turn:{loopback}:");
                if let Some(resto) = url.strip_prefix(&prefixo) {
                    *url = format!("turn:{host}:{resto}");
                    break;
                }
            }
        }
    }
    ice
}

/// O IP de rede desta máquina, o da rota padrão: um socket UDP "conectado" a um endereço externo só
/// escolhe a interface de saída; nenhum pacote sai. `None` sem rede.
pub fn ip_desta_maquina() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    socket.connect(("192.0.2.1", 9)).ok()?;
    socket.local_addr().ok().map(|endereco| endereco.ip())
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
    fn o_turn_em_localhost_vira_o_ip_da_maquina_e_o_resto_fica() {
        let ice = ServidoresIce {
            servidores: vec![
                servidor(&["turn:localhost:3478?transport=udp", "turn:127.0.0.1:3478?transport=tcp"]),
                servidor(&["turn:[::1]:3478?transport=udp", "turns:localhost:443?transport=tcp"]),
                servidor(&["turn:conversa.empresa.com:3478?transport=udp"]),
            ],
            somente_relay: true,
        };
        let ip: std::net::IpAddr = [192, 168, 2, 2].into();
        let trocado = sem_loopback(ice.clone(), Some(ip));
        let urls: Vec<&str> = trocado
            .servidores
            .iter()
            .flat_map(|s| s.urls.iter().map(String::as_str))
            .collect();
        assert_eq!(
            urls,
            vec![
                "turn:192.168.2.2:3478?transport=udp",
                "turn:192.168.2.2:3478?transport=tcp",
                "turn:192.168.2.2:3478?transport=udp",
                "turns:localhost:443?transport=tcp",
                "turn:conversa.empresa.com:3478?transport=udp",
            ]
        );
        assert!(trocado.somente_relay);
        // Sem IP, ou com um IP de loopback, nada muda.
        assert_eq!(sem_loopback(ice.clone(), None), ice);
        assert_eq!(sem_loopback(ice.clone(), Some([127, 0, 0, 1].into())), ice);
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

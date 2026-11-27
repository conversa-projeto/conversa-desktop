//! A coleta de ICE sem *trickle* (TODO 6.3, FC-702, S41; ≈ K `FabricaWebRtc.kt` `EsperaColeta`,
//! `ehCandidatoRelay`, `tipoDoCandidato`; P3 `sdp_com_candidatos`).
//!
//! O MediaMTX não aceita candidatos depois da oferta (como o web): a oferta vai com eles. Esperar a
//! coleta inteira custa sempre o limite: no P3, os candidatos do TURN vieram em ~55 ms, e a coleta só
//! termina quando a conexão sobe ou, sozinha, em ~40 s (STUN e TURN esgotando o tempo pelas outras
//! interfaces). Então a oferta sai com a coleta completa **ou** [`FOLGA_DEPOIS_DO_RELAY`] depois do
//! primeiro candidato do TURN, no máximo em [`ESPERA_ICE`]. O `GET /ice` manda o TURN por UDP
//! primeiro; com o UDP funcionando, o candidato dele chega antes do TCP, e 1 s cobre a diferença.
//!
//! A `libwebrtc` 0.4.0 só expõe o `current_local_description`, vazio até a resposta, e a oferta do
//! `create_offer` não traz candidato nenhum: o SDP que vai ao MediaMTX é a oferta com os candidatos do
//! `on_ice_candidate` ([`sdp_com_candidatos`]). A coleta só chega a `Complete` com
//! `GatherOnce` (o padrão da LiveKit, `GatherContinually`, nunca chega).

use std::time::Duration;

use tokio::sync::watch;

/// O máximo da espera, como o web e o Kotlin.
pub const ESPERA_ICE: Duration = Duration::from_secs(5);

/// Depois do primeiro candidato do TURN.
pub const FOLGA_DEPOIS_DO_RELAY: Duration = Duration::from_secs(1);

/// Quando mandar a oferta: com a coleta completa ou [`FOLGA_DEPOIS_DO_RELAY`] depois do primeiro
/// candidato do TURN, até [`ESPERA_ICE`]. Os avisos podem vir de qualquer thread (os da libwebrtc).
#[derive(Debug)]
pub struct EsperaColeta {
    completa: watch::Sender<bool>,
    com_relay: watch::Sender<bool>,
}

impl Default for EsperaColeta {
    fn default() -> Self {
        Self::new()
    }
}

impl EsperaColeta {
    pub fn new() -> Self {
        Self {
            completa: watch::Sender::new(false),
            com_relay: watch::Sender::new(false),
        }
    }

    /// O `on_ice_gathering_state_change`: `completa` é o `Complete`.
    pub fn ao_mudar_coleta(&self, completa: bool) {
        self.completa.send_replace(completa);
    }

    /// O `on_ice_candidate`, com o texto do candidato.
    pub fn ao_candidato(&self, sdp: &str) {
        if eh_candidato_relay(sdp) {
            self.com_relay.send_replace(true);
        }
    }

    /// Espera o que vier primeiro: a coleta completa, a folga depois do TURN ou o limite.
    pub async fn esperar(&self) {
        let mut completa = self.completa.subscribe();
        let mut com_relay = self.com_relay.subscribe();
        let ate_pronta = async {
            tokio::select! {
                _ = completa.wait_for(|c| *c) => {}
                _ = async {
                    if com_relay.wait_for(|r| *r).await.is_ok() {
                        tokio::time::sleep(FOLGA_DEPOIS_DO_RELAY).await;
                    }
                } => {}
            }
        };
        let _ = tokio::time::timeout(ESPERA_ICE, ate_pronta).await;
    }
}

/// `candidate:… typ relay …`: o candidato do TURN.
pub fn eh_candidato_relay(sdp: &str) -> bool {
    format!("{sdp} ").contains(" typ relay ")
}

/// "relay udp", "host tcp": o tipo e o transporte do candidato
/// (`candidate:<id> <comp> <transporte> … typ <tipo>`), **sem o endereço**, para o registro.
pub fn tipo_do_candidato(sdp: &str) -> String {
    let partes: Vec<&str> = sdp.trim().split(' ').collect();
    let tipo = partes
        .iter()
        .position(|p| *p == "typ")
        .and_then(|i| partes.get(i + 1))
        .copied()
        .unwrap_or("?");
    let transporte = partes.get(2).map_or_else(|| "?".to_owned(), |t| t.to_lowercase());
    format!("{tipo} {transporte}")
}

/// Um candidato do `on_ice_candidate`: a seção `m=` dele (`sdp_mline_index`) e o texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidatoColhido {
    pub linha_m: i32,
    pub texto: String,
}

/// A oferta com os candidatos no fim da seção `m=` de cada um, com `a=end-of-candidates` (P3,
/// `loopback.rs`). As linhas saem com `\r\n`, e as vazias somem.
pub fn sdp_com_candidatos(sdp: &str, candidatos: &[CandidatoColhido]) -> String {
    let mut saida = String::with_capacity(sdp.len() + candidatos.len() * 120);
    let fechar = |saida: &mut String, indice: i32| {
        let mut algum = false;
        for c in candidatos.iter().filter(|c| c.linha_m == indice) {
            saida.push_str("a=");
            saida.push_str(c.texto.trim_start_matches("a="));
            saida.push_str("\r\n");
            algum = true;
        }
        if algum {
            saida.push_str("a=end-of-candidates\r\n");
        }
    };
    let mut indice: i32 = -1;
    for linha in sdp.lines() {
        if linha.starts_with("m=") {
            if indice >= 0 {
                fechar(&mut saida, indice);
            }
            indice += 1;
        }
        if !linha.is_empty() {
            saida.push_str(linha);
            saida.push_str("\r\n");
        }
    }
    if indice >= 0 {
        fechar(&mut saida, indice);
    }
    saida
}

/// "2 relay udp, 1 host udp": quantos candidatos de cada tipo, sem os endereços (o registro).
pub fn resumo_dos_candidatos<'a>(candidatos: impl IntoIterator<Item = &'a str>) -> String {
    let mut contagem: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for c in candidatos {
        *contagem
            .entry(tipo_do_candidato(c.trim_start_matches("a=")))
            .or_default() += 1;
    }
    if contagem.is_empty() {
        return "nenhum".to_owned();
    }
    contagem
        .iter()
        .map(|(tipo, n)| format!("{n} {tipo}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_candidatos_vao_no_fim_da_secao_de_cada_um() {
        let oferta = "v=0\r\no=- 1 2 IN IP4 127.0.0.1\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=mid:0\r\nm=video 9 UDP/TLS/RTP/SAVPF 96\r\na=mid:1\r\n";
        let candidatos = [
            CandidatoColhido {
                linha_m: 1,
                texto: "candidate:2 1 udp 41885439 10.0.0.1 52001 typ relay".into(),
            },
            CandidatoColhido {
                linha_m: 0,
                texto: "a=candidate:1 1 udp 41885439 10.0.0.1 52000 typ relay".into(),
            },
        ];
        assert_eq!(
            sdp_com_candidatos(oferta, &candidatos),
            "v=0\r\no=- 1 2 IN IP4 127.0.0.1\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=mid:0\r\n\
             a=candidate:1 1 udp 41885439 10.0.0.1 52000 typ relay\r\na=end-of-candidates\r\n\
             m=video 9 UDP/TLS/RTP/SAVPF 96\r\na=mid:1\r\n\
             a=candidate:2 1 udp 41885439 10.0.0.1 52001 typ relay\r\na=end-of-candidates\r\n"
        );
        // Sem candidato na seção, nem o `end-of-candidates`; as quebras `\n` viram `\r\n`.
        assert_eq!(
            sdp_com_candidatos("v=0\nm=audio 9 UDP 111\n\n", &[]),
            "v=0\r\nm=audio 9 UDP 111\r\n"
        );
    }

    #[test]
    fn o_resumo_conta_os_tipos_sem_os_enderecos() {
        let resumo = resumo_dos_candidatos([
            "candidate:1 1 udp 1 10.0.0.1 1 typ relay",
            "a=candidate:2 1 udp 1 10.0.0.1 2 typ relay",
            "candidate:3 1 tcp 1 10.0.0.2 9 typ host tcptype active",
        ]);
        assert_eq!(resumo, "1 host tcp, 2 relay udp");
        assert!(!resumo.contains("10.0.0"));
        assert_eq!(resumo_dos_candidatos([]), "nenhum");
    }
}

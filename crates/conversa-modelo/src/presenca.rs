//! A presença dos contatos (≈ K `core/model` `Presenca.kt`; doc 01 §15.1): ativo, ausente ou
//! offline, e o "visto por último". Vem da lista (`GET /contatos/presenca`) e de cada WS 60
//! ([`PresencaContato::do_status`], 2.15).

use time::OffsetDateTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstadoPresenca {
    Ativo,
    Ausente,
    Offline,
}

impl EstadoPresenca {
    /// O texto do servidor (`ativo`, `ausente`, `offline`); outro valor = `None`.
    pub fn de(texto: &str) -> Option<Self> {
        match texto {
            "ativo" => Some(Self::Ativo),
            "ausente" => Some(Self::Ausente),
            "offline" => Some(Self::Offline),
            _ => None,
        }
    }
}

/// O estado de um contato. `visto_em` vem `None` quando a pessoa esconde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresencaContato {
    pub estado: EstadoPresenca,
    pub visto_em: Option<OffsetDateTime>,
}

impl PresencaContato {
    /// O WS 60 (≈ K `PresencaRepositorio.tratar`): o `estado` do servidor e, sem ele (servidor
    /// antigo) ou com outro texto, o `online`. O "visto por último" só vem quando muda: sem ele,
    /// fica o do `anterior` (como o web e o Kotlin).
    pub fn do_status(
        estado: Option<&str>,
        online: bool,
        visto_em: Option<OffsetDateTime>,
        anterior: Option<&PresencaContato>,
    ) -> Self {
        let estado = estado.and_then(EstadoPresenca::de).unwrap_or(if online {
            EstadoPresenca::Ativo
        } else {
            EstadoPresenca::Offline
        });
        Self {
            estado,
            visto_em: visto_em.or(anterior.and_then(|a| a.visto_em)),
        }
    }
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;

    #[test]
    fn o_60_usa_o_estado_e_sem_ele_o_online() {
        let ativo = PresencaContato::do_status(Some("ausente"), true, None, None);
        assert_eq!(ativo.estado, EstadoPresenca::Ausente, "o estado vence o online");
        let antigo = PresencaContato::do_status(None, true, None, None);
        assert_eq!(antigo.estado, EstadoPresenca::Ativo, "servidor antigo, online");
        let saiu = PresencaContato::do_status(None, false, None, None);
        assert_eq!(saiu.estado, EstadoPresenca::Offline, "servidor antigo, offline");
        let outro = PresencaContato::do_status(Some("ocupado"), false, None, None);
        assert_eq!(
            outro.estado,
            EstadoPresenca::Offline,
            "texto que não se conhece: o online"
        );
    }

    #[test]
    fn o_visto_por_ultimo_so_muda_quando_vem() {
        let antes = datetime!(2026-10-15 10:00 UTC);
        let depois = datetime!(2026-10-15 11:30 UTC);
        let anterior = PresencaContato {
            estado: EstadoPresenca::Offline,
            visto_em: Some(antes),
        };
        let sem = PresencaContato::do_status(Some("ativo"), true, None, Some(&anterior));
        assert_eq!(sem.visto_em, Some(antes), "sem o visto_em, fica o anterior");
        let com = PresencaContato::do_status(Some("offline"), false, Some(depois), Some(&anterior));
        assert_eq!(com.visto_em, Some(depois));
        let primeiro = PresencaContato::do_status(Some("ativo"), true, None, None);
        assert_eq!(primeiro.visto_em, None);
    }

    #[test]
    fn os_textos_do_servidor() {
        assert_eq!(EstadoPresenca::de("ativo"), Some(EstadoPresenca::Ativo));
        assert_eq!(EstadoPresenca::de("ausente"), Some(EstadoPresenca::Ausente));
        assert_eq!(EstadoPresenca::de("offline"), Some(EstadoPresenca::Offline));
        assert_eq!(EstadoPresenca::de("Ativo"), None, "como o Kotlin: o texto exato");
        assert_eq!(EstadoPresenca::de(""), None);
    }
}

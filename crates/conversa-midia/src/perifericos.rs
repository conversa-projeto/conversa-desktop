//! Os periféricos que o `aylis-media` lista (TODO 8.20, FC-818): os microfones (o `input_devices`,
//! sem o som das saídas), as saídas de áudio (o `output_devices`, com a padrão marcada) e as câmeras
//! (o `cameras`). Listar não abre nenhum. O `aylis-media` não diz o microfone padrão nem os de
//! comunicação (IR-128): os papéis do Windows vêm do `conversa-sistema`, e o app junta os dois no
//! `conversa_modelo::perifericos::montar_a_lista`.

use aylis_media::capture::LOOPBACK_PREFIX;
use conversa_modelo::perifericos::CameraListada;

/// O que o `aylis-media` lista agora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListaDoAylis {
    pub microfones: Vec<String>,
    pub saidas: Vec<String>,
    /// A saída padrão, pelo `aylis-media`.
    pub saida_padrao: Option<String>,
    pub cameras: Vec<CameraListada>,
}

/// Os microfones ligados (os nomes que o `AudioInput::open` abre), sem o *loopback* das saídas.
pub fn microfones_do_sistema() -> Vec<String> {
    sem_loopback(aylis_media::capture::input_devices())
}

/// Tira da lista das entradas o som das saídas (`loopback:<saída>`): não é um microfone.
pub fn sem_loopback(entradas: Vec<String>) -> Vec<String> {
    entradas
        .into_iter()
        .filter(|nome| !nome.starts_with(LOOPBACK_PREFIX))
        .collect()
}

/// Os microfones, as saídas e as câmeras do sistema (fora da thread da tela: o WASAPI e o Media
/// Foundation levam alguns milissegundos).
pub fn listar_do_sistema() -> ListaDoAylis {
    let saidas = aylis_media::output_devices();
    ListaDoAylis {
        microfones: microfones_do_sistema(),
        saida_padrao: saidas.iter().find(|s| s.is_default).map(|s| s.name.clone()),
        saidas: saidas.into_iter().map(|s| s.name).collect(),
        cameras: aylis_media::cameras()
            .into_iter()
            .map(|c| CameraListada { id: c.id, nome: c.name })
            .collect(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_som_das_saidas_nao_e_um_microfone() {
        let entradas = vec![
            "Microfone (Realtek)".to_owned(),
            format!("{LOOPBACK_PREFIX}Alto-falantes"),
            "Fone USB".to_owned(),
        ];
        assert_eq!(sem_loopback(entradas), ["Microfone (Realtek)", "Fone USB"]);
    }
}

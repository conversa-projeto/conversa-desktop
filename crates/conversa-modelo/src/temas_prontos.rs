//! Os temas prontos e as cores dos balões (TODO 8.22, FC-821, CFG-10; W `utils/temasPredefinidos.ts`
//! e `components/ConfiguracaoCores.vue`): "Padrão", "Teams", "WhatsApp" e "Messenger", cada um com
//! as cores do claro e do escuro, guardados neste computador (`Preferencias::tema_pronto`).
//!
//! **As cores são dados do web, não da paleta** (como as cores das pastas, `crate::pasta`): os
//! valores abaixo são os do `temasPredefinidos.ts` (a escala da cor principal, os fundos e os
//! balões), e o [`cores_do_tema`] diz em qual token do `docs/design/cores.md` (§7.8) cada um entra,
//! por cima da paleta do projeto. O "Padrão" é a paleta do `cores.md` sem nada por cima. Os textos
//! ficam os do Conversa, como no web.
//!
//! O degradê dos balões enviados do Messenger (`--gradiente-enviada`) não entra: o balão tem uma
//! cor só (a da escala, como nos outros temas).

/// As cores de um modo (claro ou escuro) de um tema pronto, como o web as escreve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoresDoModo {
    /// A escala da cor principal, os tons 50, 100, 200, …, 900 (`--color-primary-*`).
    pub principal: Option<[&'static str; 10]>,
    /// Os fundos e as bordas: o `base` e os tons 50, 100, 200, 300 e 400 (`--color-surface-*`).
    pub fundos: Option<[&'static str; 6]>,
    /// O balão enviado (`--bolha-enviada`), quando o tema tem um próprio.
    pub bolha_enviada: Option<&'static str>,
    /// O texto do balão enviado (`--bolha-enviada-texto`).
    pub bolha_enviada_texto: Option<&'static str>,
    /// O balão recebido (`--bolha-recebida`).
    pub bolha_recebida: Option<&'static str>,
}

impl CoresDoModo {
    /// Nada por cima da paleta (o "Padrão").
    pub const NENHUMA: Self = Self {
        principal: None,
        fundos: None,
        bolha_enviada: None,
        bolha_enviada_texto: None,
        bolha_recebida: None,
    };
}

/// Um tema pronto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemaPronto {
    /// A chave guardada (a do web).
    pub id: &'static str,
    /// O nome na tela.
    pub nome: &'static str,
    pub claro: CoresDoModo,
    pub escuro: CoresDoModo,
}

/// A chave do tema padrão (a paleta do `cores.md`, sem nada por cima).
pub const TEMA_PADRAO: &str = "padrao";

/// A escala do Messenger (a mesma nos dois modos).
const MESSENGER: [&str; 10] = [
    "#f2f0ff", "#e3e0ff", "#c4bdfd", "#a39afc", "#7d70fb", "#5b54fb", "#4840fa", "#3a33d6", "#2d28a8", "#211d7a",
];

/// Os temas prontos, na ordem da tela (a do web).
pub static TEMAS_PRONTOS: [TemaPronto; 4] = [
    TemaPronto {
        id: TEMA_PADRAO,
        nome: "Padrão",
        claro: CoresDoModo::NENHUMA,
        escuro: CoresDoModo::NENHUMA,
    },
    TemaPronto {
        id: "teams",
        nome: "Teams",
        claro: CoresDoModo {
            principal: Some([
                "#f5f5fc", "#e8ebfa", "#c5cbfa", "#aab1fa", "#9299f7", "#7f85f5", "#5b5fc7", "#4f52b2", "#444791",
                "#383966",
            ]),
            ..CoresDoModo::NENHUMA
        },
        escuro: CoresDoModo {
            principal: Some([
                "#f7f0ff", "#e8dcfe", "#9981c5", "#8474d2", "#6c62b7", "#7f85f5", "#2b2b40", "#2b2b40", "#2b2b40",
                "#2b2b40",
            ]),
            fundos: Some(["#1f1f1f", "#333333", "#141414", "#1f1f1f", "#2b2b2b", "#3d3d3d"]),
            bolha_recebida: Some("#292929"),
            ..CoresDoModo::NENHUMA
        },
    },
    TemaPronto {
        id: "whatsapp",
        nome: "WhatsApp",
        claro: CoresDoModo {
            principal: Some([
                "#f0faf6", "#d9fdd3", "#b3f0dc", "#7ae3c3", "#25d366", "#00a884", "#008069", "#017561", "#025144",
                "#063d35",
            ]),
            fundos: Some(["#ffffff", "#f6f5f4", "#f5f2ea", "#ffffff", "#e9edef", "#d1d7db"]),
            // A enviada verde-clara com o texto escuro, e a recebida branca.
            bolha_enviada: Some("#d9fdd3"),
            bolha_enviada_texto: Some("#111b21"),
            bolha_recebida: Some("#ffffff"),
        },
        escuro: CoresDoModo {
            principal: Some([
                "#effcf7", "#d9fdd3", "#8fe3c5", "#4fd1a5", "#21c063", "#00a884", "#144d37", "#103f2d", "#0d3324",
                "#0a291d",
            ]),
            fundos: Some(["#161717", "#2f2f2f", "#171717", "#242626", "#2e2f2f", "#3b3d3c"]),
            ..CoresDoModo::NENHUMA
        },
    },
    TemaPronto {
        id: "messenger",
        nome: "Messenger",
        claro: CoresDoModo {
            principal: Some(MESSENGER),
            ..CoresDoModo::NENHUMA
        },
        escuro: CoresDoModo {
            principal: Some(MESSENGER),
            fundos: Some(["#1f1f1f", "#2a2b2c", "#1f1f1f", "#191919", "#3a3b3c", "#4e4f50"]),
            bolha_recebida: Some("#3e4042"),
            ..CoresDoModo::NENHUMA
        },
    },
];

/// Os tons da escala, pela posição.
const TOM_500: usize = 5;
const TOM_600: usize = 6;
/// Os fundos, pela posição.
const BASE: usize = 0;
const FUNDO_50: usize = 1;
const FUNDO_100: usize = 2;
const FUNDO_200: usize = 3;
const FUNDO_300: usize = 4;
const FUNDO_400: usize = 5;

impl TemaPronto {
    /// O tema da chave guardada; a desconhecida e a ausente são o "Padrão".
    pub fn de(id: Option<&str>) -> &'static TemaPronto {
        TEMAS_PRONTOS
            .iter()
            .find(|tema| Some(tema.id) == id)
            .unwrap_or(&TEMAS_PRONTOS[0])
    }

    /// A posição na tela (a do [`TEMAS_PRONTOS`]).
    pub fn indice(&self) -> usize {
        TEMAS_PRONTOS
            .iter()
            .position(|tema| tema.id == self.id)
            .unwrap_or_default()
    }

    /// O tema da posição na tela (`None`: fora dela).
    pub fn do_indice(indice: usize) -> Option<&'static TemaPronto> {
        TEMAS_PRONTOS.get(indice)
    }

    /// É o "Padrão" (nada por cima da paleta)?
    pub fn padrao(&self) -> bool {
        self.id == TEMA_PADRAO
    }

    /// Os nomes na ordem da tela, para o seletor (`"Padrão;Teams;WhatsApp;Messenger"`).
    pub fn itens_do_seletor() -> String {
        TEMAS_PRONTOS.iter().map(|tema| tema.nome).collect::<Vec<_>>().join(";")
    }
}

/// As cores do tema pronto no modo (`escuro`), em cima dos tokens do `docs/design/cores.md`:
/// `(token, "#rrggbb")`, na ordem em que entram. O que o tema não diz fica o da paleta.
///
/// - **A cor principal** (o tom 500, o `#007FFF` do web, que é a `primaria` daqui): `primaria`,
///   `icone_acao`, `link` e `status_lida`; o contador de não lidas no 600 (o `bg-primary-600` da
///   lista do web);
/// - **o balão enviado** (`bolha_propria`): o do tema; sem ele, o tom 600 da escala, nos dois modos
///   (o `--bolha-enviada` do web, com o texto branco da paleta); o texto dele, só quando o tema tem
///   um;
/// - **os fundos**, quando o tema os tem (os papéis do `style.css` do web, como na paleta): o `base`
///   na `superficie` e no `topo` (as janelas, os menus e o cabeçalho da conversa); o 50 no
///   `item_selecionado` (a conversa aberta na lista) e no `codigo_fundo` (o bloco de código); o 100
///   no `fundo` (a área das mensagens); o 200 no `menu_lateral` (a barra de navegação e a lista) e
///   no `campo_entrada`; o 300 no `divisor` (as bordas), no `divisor_lista` e no
///   `item_pressionado` (o *hover*); o 400 no `avatar_fundo`; a pílula do dia no 300 (claro) ou
///   200 (escuro);
/// - **o balão recebido** (`bolha_outro`): o do tema; sem ele, com os fundos, o 300 no claro e o
///   200 no escuro (o `--bolha-recebida` do web).
pub fn cores_do_tema(tema: &TemaPronto, escuro: bool) -> Vec<(&'static str, &'static str)> {
    let modo = if escuro { &tema.escuro } else { &tema.claro };
    let mut cores = Vec::new();
    if let Some(escala) = modo.principal {
        cores.push(("primaria", escala[TOM_500]));
        cores.push(("badge_nao_lidas", escala[TOM_600]));
        cores.push(("icone_acao", escala[TOM_500]));
        cores.push(("link", escala[TOM_500]));
        cores.push(("status_lida", escala[TOM_500]));
    }
    let enviada = modo
        .bolha_enviada
        .or_else(|| modo.principal.map(|escala| escala[TOM_600]));
    if let Some(enviada) = enviada {
        cores.push(("bolha_propria", enviada));
    }
    if let Some(texto) = modo.bolha_enviada_texto {
        cores.push(("texto_bolha_propria", texto));
    }
    if let Some(fundos) = modo.fundos {
        cores.push(("superficie", fundos[BASE]));
        cores.push(("topo", fundos[BASE]));
        cores.push(("item_selecionado", fundos[FUNDO_50]));
        cores.push(("codigo_fundo", fundos[FUNDO_50]));
        cores.push(("fundo", fundos[FUNDO_100]));
        cores.push(("menu_lateral", fundos[FUNDO_200]));
        cores.push(("campo_entrada", fundos[FUNDO_200]));
        cores.push(("divisor", fundos[FUNDO_300]));
        cores.push(("divisor_lista", fundos[FUNDO_300]));
        cores.push(("item_pressionado", fundos[FUNDO_300]));
        cores.push(("avatar_fundo", fundos[FUNDO_400]));
        cores.push(("separador_data", fundos[if escuro { FUNDO_200 } else { FUNDO_300 }]));
    }
    let recebida = modo.bolha_recebida.or_else(|| {
        modo.fundos
            .map(|fundos| fundos[if escuro { FUNDO_200 } else { FUNDO_300 }])
    });
    if let Some(recebida) = recebida {
        cores.push(("bolha_outro", recebida));
    }
    cores
}

#[cfg(test)]
mod testes {
    use super::*;

    fn cor<'a>(cores: &'a [(&'static str, &'static str)], token: &str) -> Option<&'a str> {
        cores.iter().find(|(nome, _)| *nome == token).map(|(_, valor)| *valor)
    }

    #[test]
    fn o_padrao_nao_poe_nada_por_cima_da_paleta() {
        let padrao = TemaPronto::de(Some(TEMA_PADRAO));
        assert!(padrao.padrao());
        assert!(cores_do_tema(padrao, false).is_empty());
        assert!(cores_do_tema(padrao, true).is_empty());
    }

    #[test]
    fn a_chave_desconhecida_ou_ausente_e_o_padrao_e_a_ordem_e_a_do_web() {
        assert_eq!(TemaPronto::de(None).id, TEMA_PADRAO);
        assert_eq!(TemaPronto::de(Some("dracula")).id, TEMA_PADRAO);
        assert_eq!(TemaPronto::itens_do_seletor(), "Padrão;Teams;WhatsApp;Messenger");
        for (i, tema) in TEMAS_PRONTOS.iter().enumerate() {
            assert_eq!(tema.indice(), i);
            assert_eq!(TemaPronto::do_indice(i).map(|t| t.id), Some(tema.id));
            assert_eq!(TemaPronto::de(Some(tema.id)).id, tema.id);
        }
        assert_eq!(TemaPronto::do_indice(4), None);
    }

    #[test]
    fn os_baloes_do_whatsapp_sao_os_do_web_no_claro() {
        let whatsapp = TemaPronto::de(Some("whatsapp"));
        let claro = cores_do_tema(whatsapp, false);
        assert_eq!(cor(&claro, "bolha_propria"), Some("#d9fdd3"));
        assert_eq!(cor(&claro, "texto_bolha_propria"), Some("#111b21"));
        assert_eq!(cor(&claro, "bolha_outro"), Some("#ffffff"));
        assert_eq!(cor(&claro, "primaria"), Some("#00a884"));
        assert_eq!(cor(&claro, "fundo"), Some("#f5f2ea"), "a área das mensagens bege");
        assert_eq!(cor(&claro, "superficie"), Some("#ffffff"));
        assert_eq!(cor(&claro, "divisor"), Some("#e9edef"));
        // No escuro, sem os balões próprios: o enviado é o tom 600 e o recebido o fundo 200.
        let escuro = cores_do_tema(whatsapp, true);
        assert_eq!(cor(&escuro, "bolha_propria"), Some("#144d37"));
        assert_eq!(cor(&escuro, "bolha_outro"), Some("#242626"));
        assert_eq!(cor(&escuro, "texto_bolha_propria"), None, "o texto fica o do Conversa");
        assert_eq!(
            cor(&escuro, "item_selecionado"),
            Some("#2f2f2f"),
            "a conversa aberta no fundo 50"
        );
        assert_eq!(
            cor(&escuro, "badge_nao_lidas"),
            Some("#144d37"),
            "o contador no tom 600"
        );
    }

    #[test]
    fn sem_os_fundos_o_tema_so_troca_a_cor_principal_e_o_balao_enviado() {
        let teams = TemaPronto::de(Some("teams"));
        let claro = cores_do_tema(teams, false);
        assert_eq!(cor(&claro, "primaria"), Some("#7f85f5"));
        assert_eq!(cor(&claro, "item_selecionado"), None, "sem os fundos, o da paleta");
        assert_eq!(cor(&claro, "bolha_propria"), Some("#5b5fc7"), "o tom 600, como o web");
        for token in [
            "fundo",
            "superficie",
            "topo",
            "menu_lateral",
            "divisor",
            "bolha_outro",
            "texto_bolha_propria",
        ] {
            assert_eq!(cor(&claro, token), None, "{token} fica o da paleta");
        }
        let escuro = cores_do_tema(teams, true);
        assert_eq!(cor(&escuro, "bolha_outro"), Some("#292929"), "o recebido do Teams");
        assert_eq!(cor(&escuro, "fundo"), Some("#141414"));
        let messenger = cores_do_tema(TemaPronto::de(Some("messenger")), true);
        assert_eq!(cor(&messenger, "bolha_propria"), Some("#4840fa"));
        assert_eq!(cor(&messenger, "bolha_outro"), Some("#3e4042"));
    }

    #[test]
    fn toda_cor_dos_temas_e_um_hex_de_seis_digitos() {
        for tema in &TEMAS_PRONTOS {
            for escuro in [false, true] {
                for (token, valor) in cores_do_tema(tema, escuro) {
                    assert!(
                        valor.len() == 7 && valor.starts_with('#') && valor[1..].chars().all(|c| c.is_ascii_hexdigit()),
                        "{} {token}: {valor}",
                        tema.id
                    );
                }
            }
        }
    }
}

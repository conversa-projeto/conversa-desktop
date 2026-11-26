//! As cores da pessoa (TODO 9.12, FC-904, CFG-05; W `composables/useCoresPersonalizadas.ts` e
//! `components/ConfiguracaoCores.vue`): as cores do app editadas à mão, por grupo e por tema (o
//! claro e o escuro têm superfícies diferentes), guardadas neste computador
//! (`Preferencias::cores_personalizadas`), por cima do tema pronto (8.22, `crate::temas_prontos`).
//! "Restaurar" volta a cor, o grupo ou todas ao valor do tema pronto; escolher um tema pronto apaga
//! as cores editadas, como no web.
//!
//! **Os tokens são os do `docs/design/cores.md`** (§7.8): só os que alguma tela usa e que têm uma
//! cor cheia (sem transparência), agrupados como no web. Nenhuma cor nova: a pessoa troca o valor
//! de um token que já existe.

use std::collections::BTreeMap;

/// O tema cujas cores a pessoa edita (o de agora).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoDasCores {
    Claro,
    Escuro,
}

impl ModoDasCores {
    /// O modo do tema de agora.
    pub fn de(escuro: bool) -> Self {
        if escuro { Self::Escuro } else { Self::Claro }
    }

    /// A chave guardada (as do web).
    pub fn chave(self) -> &'static str {
        match self {
            Self::Claro => "claro",
            Self::Escuro => "escuro",
        }
    }
}

/// Uma cor que a pessoa pode editar: o token e onde ele aparece (para ajudar a escolher).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TomEditavel {
    pub token: &'static str,
    pub uso: &'static str,
}

/// Um grupo de cores na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrupoDeCores {
    pub id: &'static str,
    pub titulo: &'static str,
    pub descricao: &'static str,
    pub tons: &'static [TomEditavel],
}

const fn tom(token: &'static str, uso: &'static str) -> TomEditavel {
    TomEditavel { token, uso }
}

/// Os grupos, na ordem da tela (os do web que o desktop tem: Principal, Superfícies e os balões,
/// que aqui ganham um grupo próprio, e os avisos).
pub static GRUPOS_DE_CORES: [GrupoDeCores; 4] = [
    GrupoDeCores {
        id: "principal",
        titulo: "Principal",
        descricao: "Suas mensagens, botões, links e destaques",
        tons: &[
            tom(
                "primaria",
                "Botões principais, links, o foco dos campos, a aba escolhida e o nome de quem mandou no grupo",
            ),
            tom(
                "item_selecionado",
                "Conversa selecionada na lista e reações que você fez",
            ),
            tom(
                "badge_nao_lidas",
                "Contador de mensagens não lidas na lista de conversas",
            ),
            tom("status_lida", "Confirmação de leitura (✓✓) nas suas mensagens"),
        ],
    },
    GrupoDeCores {
        id: "superficies",
        titulo: "Superfícies",
        descricao: "Fundos, bordas e textos",
        tons: &[
            tom("fundo", "Área das mensagens e quadros das configurações"),
            tom("superficie", "Janelas, menus, cartões e painéis"),
            tom("topo", "Cabeçalho das telas"),
            tom(
                "menu_lateral",
                "Barra de navegação à esquerda e barras dos visualizadores",
            ),
            tom("divisor", "Bordas de campos e cartões e divisores"),
            tom("texto_primario", "Texto principal das telas"),
            tom(
                "texto_secundario",
                "Textos secundários: horários, legendas e dicas dos campos",
            ),
        ],
    },
    GrupoDeCores {
        id: "baloes",
        titulo: "Balões",
        descricao: "As mensagens na conversa",
        tons: &[
            tom("bolha_propria", "Fundo das suas mensagens"),
            tom("texto_bolha_propria", "Texto das suas mensagens"),
            tom("bolha_outro", "Fundo das mensagens recebidas"),
            tom("texto_bolha_outro", "Texto das mensagens recebidas"),
        ],
    },
    GrupoDeCores {
        id: "avisos",
        titulo: "Avisos",
        descricao: "Erros, exclusões e estados positivos",
        tons: &[
            tom("erro", "Mensagens de erro, excluir e desligar"),
            tom("online", "Bolinha de contato online e avisos de sucesso"),
        ],
    },
];

/// O grupo da chave (`None`: desconhecido).
pub fn grupo(id: &str) -> Option<&'static GrupoDeCores> {
    GRUPOS_DE_CORES.iter().find(|grupo| grupo.id == id)
}

/// O token pode ser editado (está num dos grupos)?
pub fn editavel(token: &str) -> bool {
    GRUPOS_DE_CORES
        .iter()
        .any(|grupo| grupo.tons.iter().any(|tom| tom.token == token))
}

/// A cor escrita como a pessoa ou o seletor dão (`#RRGGBB`, `#rrggbb`, com espaços) no formato
/// guardado (`#rrggbb`); `None`: não é uma cor cheia de seis dígitos.
pub fn cor_valida(valor: &str) -> Option<String> {
    let valor = valor.trim();
    let digitos = valor.strip_prefix('#')?;
    (digitos.len() == 6 && digitos.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| format!("#{}", digitos.to_ascii_lowercase()))
}

/// As cores editadas, por tema: token → `#rrggbb`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoresPersonalizadas {
    pub claro: BTreeMap<String, String>,
    pub escuro: BTreeMap<String, String>,
}

impl CoresPersonalizadas {
    /// As guardadas (`"claro"`/`"escuro"` → token → cor): fica só o que é válido (o token editável e
    /// a cor cheia), para um arquivo mexido à mão não pôr cor solta nas janelas.
    pub fn das_guardadas(guardadas: &BTreeMap<String, BTreeMap<String, String>>) -> Self {
        let do_modo = |modo: ModoDasCores| -> BTreeMap<String, String> {
            guardadas
                .get(modo.chave())
                .map(|cores| {
                    cores
                        .iter()
                        .filter(|(token, _)| editavel(token))
                        .filter_map(|(token, valor)| cor_valida(valor).map(|cor| (token.clone(), cor)))
                        .collect()
                })
                .unwrap_or_default()
        };
        Self {
            claro: do_modo(ModoDasCores::Claro),
            escuro: do_modo(ModoDasCores::Escuro),
        }
    }

    /// Para guardar (os modos sem cor ficam de fora).
    pub fn para_guardar(&self) -> BTreeMap<String, BTreeMap<String, String>> {
        [(ModoDasCores::Claro, &self.claro), (ModoDasCores::Escuro, &self.escuro)]
            .into_iter()
            .filter(|(_, cores)| !cores.is_empty())
            .map(|(modo, cores)| (modo.chave().to_owned(), cores.clone()))
            .collect()
    }

    /// As cores do modo.
    pub fn do_modo(&self, modo: ModoDasCores) -> &BTreeMap<String, String> {
        match modo {
            ModoDasCores::Claro => &self.claro,
            ModoDasCores::Escuro => &self.escuro,
        }
    }

    fn do_modo_mut(&mut self, modo: ModoDasCores) -> &mut BTreeMap<String, String> {
        match modo {
            ModoDasCores::Claro => &mut self.claro,
            ModoDasCores::Escuro => &mut self.escuro,
        }
    }

    /// Edita a cor do `token` no `modo`. Recusa (`false`) o token que não é editável e a cor que não
    /// é cheia; a mesma cor de agora também é `false` (nada muda).
    pub fn definir(&mut self, modo: ModoDasCores, token: &str, valor: &str) -> bool {
        let (true, Some(cor)) = (editavel(token), cor_valida(valor)) else {
            return false;
        };
        let cores = self.do_modo_mut(modo);
        if cores.get(token) == Some(&cor) {
            return false;
        }
        cores.insert(token.to_owned(), cor);
        true
    }

    /// Volta ao tema pronto as cores dos `tokens` no `modo` (`None`: todas as do modo). `false`:
    /// nenhuma estava editada.
    pub fn restaurar(&mut self, modo: ModoDasCores, tokens: Option<&[&str]>) -> bool {
        let cores = self.do_modo_mut(modo);
        let antes = cores.len();
        match tokens {
            Some(tokens) => cores.retain(|token, _| !tokens.contains(&token.as_str())),
            None => cores.clear(),
        }
        cores.len() != antes
    }

    /// O `token` está editado no `modo`?
    pub fn editada(&self, modo: ModoDasCores, token: &str) -> bool {
        self.do_modo(modo).contains_key(token)
    }

    /// Algum token do `grupo` está editado no `modo`?
    pub fn grupo_editado(&self, modo: ModoDasCores, grupo: &GrupoDeCores) -> bool {
        grupo.tons.iter().any(|tom| self.editada(modo, tom.token))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_os_tokens_dos_grupos_sao_editaveis_e_a_cor_e_cheia() {
        assert!(editavel("primaria"));
        assert!(editavel("bolha_propria"));
        assert!(!editavel("hora_bolha"), "com transparência, fica de fora");
        assert!(!editavel("cor_nova"));
        assert_eq!(cor_valida(" #00A884 "), Some("#00a884".into()));
        assert_eq!(cor_valida("#00a88480"), None, "sem transparência");
        assert_eq!(cor_valida("00a884"), None);
        assert_eq!(cor_valida("#00g884"), None);
        assert_eq!(grupo("baloes").map(|g| g.titulo), Some("Balões"));
        assert_eq!(grupo("outro"), None);
    }

    #[test]
    fn editar_restaurar_e_a_mesma_cor_nao_muda() {
        let mut cores = CoresPersonalizadas::default();
        assert!(cores.definir(ModoDasCores::Claro, "primaria", "#00A884"));
        assert!(!cores.definir(ModoDasCores::Claro, "primaria", "#00a884"), "a mesma");
        assert!(
            !cores.definir(ModoDasCores::Claro, "hora_bolha", "#000000"),
            "não editável"
        );
        assert!(!cores.definir(ModoDasCores::Claro, "fundo", "verde"), "não é cor");
        assert!(cores.definir(ModoDasCores::Claro, "fundo", "#f5f2ea"));
        assert!(cores.definir(ModoDasCores::Escuro, "fundo", "#171717"));
        assert!(cores.editada(ModoDasCores::Claro, "primaria"));
        assert!(!cores.editada(ModoDasCores::Escuro, "primaria"), "o escuro é outro");
        let principal = grupo("principal").expect("o grupo");
        assert!(cores.grupo_editado(ModoDasCores::Claro, principal));
        assert!(!cores.grupo_editado(ModoDasCores::Escuro, principal));

        // Restaurar o grupo: só as dele, só no modo.
        let tokens: Vec<&str> = principal.tons.iter().map(|t| t.token).collect();
        assert!(cores.restaurar(ModoDasCores::Claro, Some(&tokens)));
        assert!(!cores.editada(ModoDasCores::Claro, "primaria"));
        assert!(cores.editada(ModoDasCores::Claro, "fundo"));
        assert!(
            !cores.restaurar(ModoDasCores::Claro, Some(&tokens)),
            "nada mais a restaurar"
        );
        // Restaurar todas: o modo inteiro, e o outro fica.
        assert!(cores.restaurar(ModoDasCores::Claro, None));
        assert!(cores.claro.is_empty());
        assert_eq!(cores.escuro.get("fundo").map(String::as_str), Some("#171717"));
    }

    #[test]
    fn as_guardadas_so_trazem_o_que_vale_e_voltam_iguais() {
        let mut guardadas: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        guardadas.insert(
            "claro".into(),
            [("primaria", "#00A884"), ("hora_bolha", "#000000"), ("fundo", "rosa")]
                .into_iter()
                .map(|(t, v)| (t.to_owned(), v.to_owned()))
                .collect(),
        );
        guardadas.insert("sepia".into(), BTreeMap::new());
        let cores = CoresPersonalizadas::das_guardadas(&guardadas);
        assert_eq!(cores.claro.len(), 1, "só a primaria vale");
        assert_eq!(cores.claro.get("primaria").map(String::as_str), Some("#00a884"));
        assert!(cores.escuro.is_empty());
        let para_guardar = cores.para_guardar();
        assert_eq!(para_guardar.len(), 1, "o escuro vazio fica de fora");
        assert_eq!(CoresPersonalizadas::das_guardadas(&para_guardar), cores);
    }

    #[test]
    fn todo_token_editavel_aparece_uma_vez_so() {
        let mut vistos = std::collections::HashSet::new();
        for grupo in &GRUPOS_DE_CORES {
            assert!(!grupo.tons.is_empty(), "{}", grupo.id);
            for tom in grupo.tons {
                assert!(vistos.insert(tom.token), "{} repetido", tom.token);
            }
        }
    }
}

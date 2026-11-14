//! As pastas de mensagens da conversa direta e as sugestões da IA (≈ K `core/model` `Pastas.kt`;
//! doc 01 §10.17; W `stores/pastas.ts`, `utils/pastas.ts`). A pasta só marca: a mensagem continua
//! no chat e pode estar em várias. Cada pessoa tem as suas; a compartilhada aparece também para a
//! outra pessoa, que põe e tira mensagens, mas não a muda.

use crate::lista::normalizar_busca;

/// O servidor aceita nomes de até 60 caracteres, depois do `trim`.
pub const LIMITE_NOME_PASTA: usize = 60;

/// Cada pessoa cria até 50 pastas por conversa (o servidor recusa a 51ª).
pub const LIMITE_PASTAS_POR_CONVERSA: usize = 50;

/// As cores para escolher, as mesmas do web (`CORES_PASTA`) e na mesma ordem, para a pasta
/// aparecer igual nos clientes. `""` é a cor principal do tema. São dado do servidor, não do
/// tema (`docs/design/cores.md`).
pub const CORES_PASTA: [&str; 8] = [
    "", "#ef4444", "#f59e0b", "#22c55e", "#06b6d4", "#3b82f6", "#a855f7", "#ec4899",
];

/// Uma pasta: `dono_id` é quem criou (só ele renomeia, muda a cor, compartilha e exclui).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pasta {
    pub id: i64,
    pub conversa_id: i64,
    pub dono_id: i64,
    pub nome: String,
    /// "#rrggbb" ou "" (a cor principal do tema).
    pub cor: String,
    pub compartilhada: bool,
    /// Quantas mensagens estão nela (conta também as ocultas).
    pub mensagens: i32,
}

impl Pasta {
    /// Só quem criou renomeia, muda a cor, compartilha e exclui (o 403 do servidor).
    pub fn e_minha(&self, eu: i64) -> bool {
        self.dono_id == eu
    }

    /// A cor em RGB (`0xRRGGBB`): `None` sem cor ou fora de `#rrggbb` (aí vale a cor principal do
    /// tema; o servidor guarda qualquer texto de até 20 caracteres).
    pub fn rgb(&self) -> Option<u32> {
        rgb_da_cor(&self.cor)
    }
}

/// A cor `#rrggbb` em RGB (`0xRRGGBB`); `None` para `""` e para o que não seguir o formato.
pub fn rgb_da_cor(cor: &str) -> Option<u32> {
    let hexa = cor.strip_prefix('#')?;
    if hexa.len() != 6 || !hexa.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hexa, 16).ok()
}

/// A ordem do servidor e do web (`localeCompare` com `sensitivity: 'base'`): pelo nome, sem
/// diferenciar maiúsculas nem acentos, e depois pelo id.
pub fn ordenar_pastas(pastas: &mut [Pasta]) {
    pastas.sort_by_cached_key(|p| (normalizar_busca(&p.nome), p.id));
}

/// O nome que vai ao servidor: sem os espaços das pontas; `None` se ficar vazio (o web não cria
/// nem renomeia). O limite de 60 fica com o campo e com o servidor.
pub fn nome_para_enviar(nome: &str) -> Option<String> {
    let nome = nome.trim();
    (!nome.is_empty()).then(|| nome.to_owned())
}

/// Uma mensagem que a IA sugere pôr numa pasta; `texto` é a prévia que foi para a IA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SugestaoPasta {
    pub mensagem_id: i64,
    pub pasta_id: i64,
    pub autor: String,
    pub texto: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusSugestoes {
    Processando,
    Concluido,
    Erro,
}

/// Uma análise pedida (`POST /pastas/sugerir`): roda em segundo plano até sair de processando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SugestoesPastas {
    pub id: String,
    pub status: StatusSugestoes,
    /// Quantas mensagens a IA olhou.
    pub analisadas: i32,
    pub sugestoes: Vec<SugestaoPasta>,
    /// A mensagem do servidor de IA quando deu erro.
    pub erro: String,
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta(id: i64, nome: &str, cor: &str) -> Pasta {
        Pasta {
            id,
            conversa_id: 42,
            dono_id: 7,
            nome: nome.into(),
            cor: cor.into(),
            compartilhada: false,
            mensagens: 0,
        }
    }

    #[test]
    fn ordena_pelo_nome_sem_maiusculas_nem_acentos_e_depois_pelo_id() {
        let mut pastas = vec![
            pasta(1, "Viagem", ""),
            pasta(2, "ágUA", ""),
            pasta(3, "Contratos", ""),
            pasta(4, "agua", ""),
            pasta(5, "Água", ""),
            pasta(6, "conceição", ""),
            pasta(7, "Conceicao", ""),
        ];
        ordenar_pastas(&mut pastas);
        let ids: Vec<_> = pastas.iter().map(|p| p.id).collect();
        assert_eq!(ids, [2, 4, 5, 6, 7, 3, 1]);
    }

    #[test]
    fn a_cor_so_vale_no_formato_rrggbb() {
        assert_eq!(pasta(1, "a", "#ef4444").rgb(), Some(0xEF_44_44));
        assert_eq!(pasta(1, "a", "#A855F7").rgb(), Some(0xA8_55_F7));
        for cor in ["", "ef4444", "#ef444", "#ef44445", "#gg0000", "red", "#ef4444 "] {
            assert_eq!(rgb_da_cor(cor), None, "{cor:?}");
        }
        // A paleta do web: a primeira é a do tema, as outras são cores de verdade.
        assert_eq!(CORES_PASTA.len(), 8);
        assert_eq!(rgb_da_cor(CORES_PASTA[0]), None);
        assert!(CORES_PASTA[1..].iter().all(|c| rgb_da_cor(c).is_some()));
    }

    #[test]
    fn so_o_dono_muda_e_o_nome_vai_sem_os_espacos_das_pontas() {
        let p = pasta(1, "a", "");
        assert!(p.e_minha(7));
        assert!(!p.e_minha(8));
        assert_eq!(nome_para_enviar("  Contratos 2026 "), Some("Contratos 2026".into()));
        assert_eq!(nome_para_enviar("   "), None);
        assert_eq!(nome_para_enviar(""), None);
    }
}

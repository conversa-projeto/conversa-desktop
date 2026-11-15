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

/// O `GET /pasta/mensagens` traz até 50 por vez: menos que isso, a pasta chegou ao começo.
pub const MENSAGENS_POR_PAGINA_DA_PASTA: usize = 50;

/// Pôr e tirar levam até 500 ids por pedido (o servidor recusa mais): o resto vai em outro.
pub const LIMITE_MENSAGENS_POR_VEZ: usize = 500;

/// A bolha mostra até 3 bolinhas (W `pastasDaMensagem`, o `slice(0, 3)`).
pub const MARCAS_NA_BOLHA: usize = 3;

/// As pastas de uma mensagem depois de pôr (`incluir`) ou tirar a `pasta_id`: em ordem, sem
/// repetir (W `marcarNasBolhas`; K `pastasDepois`). Tirar a que não estava não muda nada.
pub fn pastas_depois(atuais: &[i64], pasta_id: i64, incluir: bool) -> Vec<i64> {
    let mut pastas: Vec<i64> = atuais.iter().copied().filter(|&p| p != pasta_id).collect();
    if incluir {
        pastas.push(pasta_id);
    }
    pastas.sort_unstable();
    pastas.dedup();
    pastas
}

/// As pastas que a bolha marca: as da mensagem (`ids`) que estão na lista da conversa, na ordem da
/// mensagem, até [`MARCAS_NA_BOLHA`]. A que não está na lista (excluída, ou que deixou de ser
/// compartilhada) não aparece.
pub fn marcas_da_mensagem<'a>(ids: &[i64], pastas: &'a [Pasta]) -> Vec<&'a Pasta> {
    ids.iter()
        .filter_map(|id| pastas.iter().find(|p| p.id == *id))
        .take(MARCAS_NA_BOLHA)
        .collect()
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

/// A análise em andamento é consultada a cada 2 s (`GET /pastas/sugestao`; W e K
/// `INTERVALO_CONSULTA_SUGESTOES_MS`).
pub const INTERVALO_CONSULTA_SUGESTOES: std::time::Duration = std::time::Duration::from_secs(2);

/// As sugestões ignoradas que o app guarda por pessoa e conversa: as últimas 2000, o máximo do
/// `ignorar` do `POST /pastas/sugerir` (doc 01 §10.17.1; W `LIMITE_IGNORADAS`; K
/// `LIMITE_SUGESTOES_IGNORADAS`).
pub const LIMITE_SUGESTOES_IGNORADAS: usize = 2000;

/// Junta as ignoradas `agora` às de `antes`, sem repetir (a que já estava fica no lugar dela),
/// ficando com as últimas [`LIMITE_SUGESTOES_IGNORADAS`] (W `guardarIgnoradas`; K
/// `juntarIgnoradas`).
pub fn juntar_ignoradas(antes: &[i64], agora: &[i64]) -> Vec<i64> {
    let mut vistas = std::collections::HashSet::new();
    let juntas: Vec<i64> = antes
        .iter()
        .chain(agora)
        .copied()
        .filter(|id| vistas.insert(*id))
        .collect();
    let sobra = juntas.len().saturating_sub(LIMITE_SUGESTOES_IGNORADAS);
    juntas[sobra..].to_vec()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn as_ignoradas_se_juntam_sem_repetir_e_ficam_as_ultimas_2000() {
        assert_eq!(
            juntar_ignoradas(&[3, 1], &[5, 1, 5]),
            [3, 1, 5],
            "sem repetir, na ordem"
        );
        assert_eq!(juntar_ignoradas(&[], &[9]), [9]);
        assert_eq!(juntar_ignoradas(&[4], &[]), [4]);
        let antes: Vec<i64> = (1..=2000).collect();
        let juntas = juntar_ignoradas(&antes, &[2001, 2002]);
        assert_eq!(juntas.len(), LIMITE_SUGESTOES_IGNORADAS);
        assert_eq!(juntas.first(), Some(&3), "as mais antigas saem");
        assert_eq!(juntas.last(), Some(&2002));
        let de_novo = juntar_ignoradas(&antes, &[1]);
        assert_eq!(de_novo, antes, "a que já estava não volta ao fim nem tira outra");
    }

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

    #[test]
    fn por_e_tirar_deixam_as_pastas_em_ordem_sem_repetir() {
        assert_eq!(pastas_depois(&[2, 9], 5, true), [2, 5, 9]);
        assert_eq!(pastas_depois(&[2, 5, 9], 5, true), [2, 5, 9], "já estava");
        assert_eq!(pastas_depois(&[2, 5, 9], 5, false), [2, 9]);
        assert_eq!(pastas_depois(&[2, 9], 5, false), [2, 9], "não estava");
        assert_eq!(pastas_depois(&[], 5, true), [5]);
        assert_eq!(pastas_depois(&[5], 5, false), Vec::<i64>::new());
    }

    #[test]
    fn a_bolha_marca_ate_tres_das_pastas_que_estao_na_lista() {
        let lista = [
            pasta(1, "a", ""),
            pasta(2, "b", ""),
            pasta(3, "c", ""),
            pasta(4, "d", ""),
        ];
        let ids = |marcas: Vec<&Pasta>| marcas.iter().map(|p| p.id).collect::<Vec<_>>();
        assert_eq!(ids(marcas_da_mensagem(&[3, 1], &lista)), [3, 1], "na ordem da mensagem");
        assert_eq!(ids(marcas_da_mensagem(&[1, 2, 3, 4], &lista)), [1, 2, 3]);
        assert_eq!(
            ids(marcas_da_mensagem(&[7, 2, 8], &lista)),
            [2],
            "a que sumiu não aparece"
        );
        assert!(marcas_da_mensagem(&[], &lista).is_empty());
        assert_eq!(ids(marcas_da_mensagem(&[1, 9, 2, 3, 4], &lista)), [1, 2, 3]);
    }
}

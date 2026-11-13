//! A conversa da lista, o contato e o membro (≈ K `core/model` `Conversa.kt`; doc 01 §11).

use std::collections::HashSet;

use time::OffsetDateTime;

use crate::protegido::UrlAssinada;

/// Direta (duas pessoas) ou grupo. Código desconhecido = direta, como no Kotlin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoConversa {
    Direta,
    Grupo,
}

impl TipoConversa {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            2 => Self::Grupo,
            _ => Self::Direta,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Direta => 1,
            Self::Grupo => 2,
        }
    }
}

/// Item da lista de conversas (`GET /conversas`, doc 01 §11.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Conversa {
    pub id: i64,
    pub tipo: TipoConversa,
    pub descricao: Option<String>,
    /// O nome do outro participante (só na direta).
    pub nome: Option<String>,
    /// O id do outro participante (só na direta).
    pub destinatario_id: Option<i64>,
    /// O id da última mensagem (0 sem mensagens).
    pub ultima_mensagem_id: i64,
    pub ultima_mensagem_em: Option<OffsetDateTime>,
    /// O texto cru do primeiro conteúdo da última mensagem (a prévia sai dele).
    pub ultima_mensagem_texto: Option<String>,
    pub nao_lidas: i32,
    /// A posição entre as fixadas (1 = a primeira); `None` se não está fixada.
    pub fixada_ordem: Option<i32>,
    pub arquivada_em: Option<OffsetDateTime>,
    /// URL assinada (vale 600 s); só na direta.
    pub avatar_url: Option<UrlAssinada>,
    /// Grupo: o emoji no lugar da inicial (com imagem, vale a imagem).
    pub emoji: Option<String>,
    /// O chat de uma ligação: fica na seção "Chamadas (N)" se não está fixado (CON-01).
    pub chamada: bool,
}

impl Conversa {
    /// A regra do web: a descrição, senão o nome, senão "Conversa #id".
    pub fn titulo(&self) -> String {
        [&self.descricao, &self.nome]
            .into_iter()
            .flatten()
            .find(|texto| !texto.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("Conversa #{}", self.id))
    }

    pub fn fixada(&self) -> bool {
        self.fixada_ordem.is_some()
    }

    pub fn arquivada(&self) -> bool {
        self.arquivada_em.is_some()
    }

    /// A direta com um bot de IA (CON-16): a pílula "Bot" no cabeçalho, sem ligar nem pedir
    /// confirmação. O grupo com bot não conta (web `ChatHeader.vue` `conversaComBot`; K
    /// `ChatViewModel` `comBot`). Os `bots` vêm dos contatos ([`ids_dos_bots`]).
    pub fn com_bot(&self, bots: &HashSet<i64>) -> bool {
        self.tipo == TipoConversa::Direta && self.destinatario_id.is_some_and(|id| bots.contains(&id))
    }
}

/// Um contato (`GET /usuario/contatos`: hoje o servidor devolve todos os usuários).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contato {
    pub id: i64,
    pub nome: String,
    pub login: String,
    pub email: Option<String>,
    pub telefone: Option<String>,
    pub avatar_url: Option<UrlAssinada>,
    /// Bot de IA (CON-16): conversa por mensagens comuns, mas nunca atende nem confirma.
    pub bot: bool,
    /// "Usuário desde"; `None` em contato antigo.
    pub criado_em: Option<OffsetDateTime>,
}

/// Os ids dos bots de IA entre os `contatos` (CON-16): a rota dos contatos é a única que marca quem
/// é bot (servidor `ef13c22`).
pub fn ids_dos_bots(contatos: &[Contato]) -> HashSet<i64> {
    contatos.iter().filter(|c| c.bot).map(|c| c.id).collect()
}

/// Um membro da conversa (`GET /conversa/usuarios`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MembroConversa {
    /// O id do vínculo `conversa_usuario` (para remover e sair).
    pub vinculo_id: i64,
    pub usuario_id: i64,
    pub nome: String,
    pub avatar_url: Option<UrlAssinada>,
}

/// Os membros pelo nome, sem diferenciar acentos nem maiúsculas (o servidor manda sem ordem; ≈ K
/// `membros`, que ordena pelo nome). Nomes iguais ficam na ordem do usuário.
pub fn ordenar_membros(membros: &mut [MembroConversa]) {
    membros.sort_by_cached_key(|m| (crate::lista::normalizar_busca(&m.nome), m.usuario_id));
}

/// O meu vínculo com a conversa (o que o "Sair do grupo" tira), entre os `membros`.
pub fn meu_vinculo(membros: &[MembroConversa], eu: i64) -> Option<i64> {
    membros.iter().find(|m| m.usuario_id == eu).map(|m| m.vinculo_id)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn conversa(descricao: Option<&str>, nome: Option<&str>) -> Conversa {
        Conversa {
            id: 42,
            tipo: TipoConversa::Direta,
            descricao: descricao.map(Into::into),
            nome: nome.map(Into::into),
            destinatario_id: None,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: None,
            emoji: None,
            chamada: false,
        }
    }

    #[test]
    fn o_titulo_e_a_descricao_o_nome_ou_o_numero() {
        assert_eq!(conversa(Some("Projeto"), Some("Ana")).titulo(), "Projeto");
        assert_eq!(conversa(Some("  "), Some("Ana")).titulo(), "Ana");
        assert_eq!(conversa(None, None).titulo(), "Conversa #42");
    }

    #[test]
    fn os_codigos_do_tipo() {
        assert_eq!(TipoConversa::de(2), TipoConversa::Grupo);
        assert_eq!(TipoConversa::de(9), TipoConversa::Direta);
        assert_eq!(TipoConversa::Grupo.codigo(), 2);
    }

    fn membro(vinculo_id: i64, usuario_id: i64, nome: &str) -> MembroConversa {
        MembroConversa {
            vinculo_id,
            usuario_id,
            nome: nome.into(),
            avatar_url: None,
        }
    }

    #[test]
    fn os_membros_pelo_nome_sem_acento_nem_maiuscula() {
        let mut membros = vec![
            membro(31, 7, "bruno"),
            membro(32, 8, "Ângela"),
            membro(33, 9, "Carla"),
            membro(34, 10, "Ana"),
            membro(35, 6, "bruno"),
        ];
        ordenar_membros(&mut membros);
        let ordem: Vec<_> = membros.iter().map(|m| m.vinculo_id).collect();
        assert_eq!(ordem, [34, 32, 35, 31, 33]);
    }

    #[test]
    fn o_meu_vinculo_e_o_id_da_linha_e_nao_o_do_usuario() {
        let membros = [membro(31, 8, "Bruno"), membro(32, 7, "Ana")];
        assert_eq!(meu_vinculo(&membros, 7), Some(32));
        assert_eq!(meu_vinculo(&membros, 9), None);
    }

    fn contato(id: i64, bot: bool) -> Contato {
        Contato {
            id,
            nome: format!("Contato {id}"),
            login: format!("c{id}"),
            email: None,
            telefone: None,
            avatar_url: None,
            bot,
            criado_em: None,
        }
    }

    #[test]
    fn os_bots_vem_dos_contatos_e_so_a_direta_com_um_deles_e_com_bot() {
        let bots = ids_dos_bots(&[contato(8, false), contato(9, true), contato(10, true)]);
        assert_eq!(bots, HashSet::from([9, 10]));
        let direta = |destinatario_id| Conversa {
            destinatario_id,
            ..conversa(None, Some("Assistente"))
        };
        assert!(direta(Some(9)).com_bot(&bots));
        assert!(!direta(Some(8)).com_bot(&bots), "uma pessoa");
        assert!(!direta(None).com_bot(&bots), "sem o destinatário");
        // O grupo não é "com bot", nem se o servidor mandar um destinatário.
        let grupo = Conversa {
            tipo: TipoConversa::Grupo,
            ..direta(Some(9))
        };
        assert!(!grupo.com_bot(&bots));
    }
}

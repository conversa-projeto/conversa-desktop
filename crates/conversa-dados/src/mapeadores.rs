//! Do servidor para o banco local (≈ K `core/data` `MapeadoresEntidade.kt`): o DTO da resposta vira
//! a linha da tabela. A citação, a postagem, a confirmação e os usuários de cada reação vão em JSON,
//! no formato do servidor (os mesmos DTOs leem de volta, com as mesmas tolerâncias).
//!
//! Da entidade para o domínio (o `paraModelo` do Kotlin): a conversa entrou com a lista (2.6) e o
//! contato com a 2.8; o resto entra com as telas que leem o banco (Etapas 2 e 3).

use conversa_banco::entidades::{
    ContatoEntidade, ConteudoEntidade, ConversaEntidade, MensagemCompleta, MensagemEntidade, ReacaoEntidade,
};
use conversa_modelo::conversa::{Contato, Conversa, TipoConversa};
use conversa_rede::dto::{ContatoDto, ConversaDto, MensagemDto};
use serde::Serialize;

/// O texto aparado, ou `None` se ficou vazio (a descrição e o emoji do grupo).
fn aparado(texto: Option<String>) -> Option<String> {
    texto.map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// O JSON de uma parte da mensagem para a coluna dela. Os DTOs sempre viram JSON; se um dia não
/// virarem, a coluna fica vazia e o motivo vai ao registro (sem o conteúdo).
fn em_json<T: Serialize>(valor: &T, coluna: &str) -> Option<String> {
    match serde_json::to_string(valor) {
        Ok(json) => Some(json),
        Err(erro) => {
            tracing::warn!(coluna, %erro, "a parte da mensagem não virou JSON");
            None
        }
    }
}

pub(crate) fn conversa_para_entidade(dto: ConversaDto) -> ConversaEntidade {
    ConversaEntidade {
        id: dto.id,
        tipo: dto.tipo,
        descricao: aparado(dto.descricao),
        nome: dto.nome,
        destinatario_id: dto.destinatario_id,
        ultima_mensagem_id: dto.mensagem_id,
        ultima_mensagem_em: dto.ultima_mensagem,
        ultima_mensagem_texto: dto.ultima_mensagem_texto,
        // O contador do servidor vale sempre (doc 07 §3.3): sem conta local.
        nao_lidas: dto.mensagens_sem_visualizar,
        fixada_ordem: dto.fixada_ordem,
        arquivada_em: dto.arquivada_em,
        avatar_url: dto.avatar_url,
        emoji: aparado(dto.emoji),
        chamada: dto.chamada,
    }
}

/// A linha da tabela `conversa` para a lista (2.6).
pub(crate) fn entidade_para_conversa(e: ConversaEntidade) -> Conversa {
    Conversa {
        id: e.id,
        tipo: TipoConversa::de(e.tipo),
        descricao: e.descricao,
        nome: e.nome,
        destinatario_id: e.destinatario_id,
        ultima_mensagem_id: e.ultima_mensagem_id,
        ultima_mensagem_em: e.ultima_mensagem_em,
        ultima_mensagem_texto: e.ultima_mensagem_texto,
        nao_lidas: e.nao_lidas,
        fixada_ordem: e.fixada_ordem,
        arquivada_em: e.arquivada_em,
        avatar_url: e.avatar_url,
        emoji: e.emoji,
        chamada: e.chamada,
    }
}

pub(crate) fn mensagem_para_entidade(dto: MensagemDto) -> MensagemCompleta {
    let id = dto.id;
    let conteudos = dto
        .conteudos
        .into_iter()
        .map(|c| ConteudoEntidade {
            mensagem_id: id,
            ordem: c.ordem,
            id: c.id,
            tipo: c.tipo,
            conteudo: c.conteudo.unwrap_or_default(),
            nome: c.nome,
            extensao: c.extensao,
            transcricao_status: c.transcricao_status,
            transcricao: c.transcricao,
            chat_chamada_id: c.chat_chamada_id,
            duracao: c.duracao,
            intensidade: c.intensidade,
        })
        .collect();
    // A ordem é a posição que o servidor devolve (a primeira reação de cada emoji vem antes).
    let reacoes = dto
        .reacoes
        .iter()
        .enumerate()
        .map(|(ordem, r)| ReacaoEntidade {
            mensagem_id: id,
            emoji: r.emoji.clone(),
            quantidade: r.quantidade,
            reagiu: r.reagiu,
            usuarios_json: em_json(&r.usuarios, "reacao.usuarios").unwrap_or_else(|| "[]".into()),
            ordem: i32::try_from(ordem).unwrap_or(i32::MAX),
        })
        .collect();
    MensagemCompleta {
        mensagem: MensagemEntidade {
            id,
            conversa_id: dto.conversa_id,
            remetente_id: dto.remetente_id,
            remetente: dto.remetente,
            inserida: dto.inserida,
            visivel_em: dto.visivel_em,
            excluida_em: dto.excluida_em,
            data_efetiva: dto.visivel_em.unwrap_or(dto.inserida),
            referencia_json: dto
                .mensagem_referencia
                .as_ref()
                .and_then(|r| em_json(r, "mensagem.referencia")),
            recebida: dto.recebida,
            visualizada: dto.visualizada,
            reproduzida: dto.reproduzida,
            enviando: false,
            falhou: false,
            postagem_json: dto.postagem.as_ref().and_then(|p| em_json(p, "mensagem.postagem")),
            confirmacao_json: dto
                .confirmacao
                .as_ref()
                .and_then(|c| em_json(c, "mensagem.confirmacao")),
            postagem_id: dto.postagem_id,
            pastas: dto.pastas,
        },
        conteudos,
        reacoes,
    }
}

pub(crate) fn entidade_para_contato(e: ContatoEntidade) -> Contato {
    Contato {
        id: e.id,
        nome: e.nome,
        login: e.login,
        email: e.email,
        telefone: e.telefone,
        avatar_url: e.avatar_url,
        bot: e.bot,
        criado_em: e.criado_em,
    }
}

pub(crate) fn contato_para_entidade(dto: ContatoDto) -> ContatoEntidade {
    ContatoEntidade {
        id: dto.id,
        nome: dto.nome,
        login: dto.login,
        email: dto.email,
        telefone: dto.telefone,
        avatar_url: dto.avatar_url,
        bot: dto.bot,
        criado_em: dto.criado_em,
    }
}

#[cfg(test)]
mod testes {
    use conversa_rede::dto::{ConfirmacaoDto, PostagemDto, ReferenciaDto, UsuarioReacaoDto};
    use time::macros::datetime;

    use super::*;

    fn ler<T: serde::de::DeserializeOwned>(json: &str) -> T {
        serde_json::from_str(json).expect("JSON do teste")
    }

    #[test]
    fn a_conversa_adota_o_contador_do_servidor_e_apara_descricao_e_emoji() {
        let dto: ConversaDto = ler(r#"{"id":42,"descricao":"  Equipe  ","tipo":2,"mensagem_id":105,
                "ultima_mensagem":"2026-10-06T12:00:00.123Z","ultima_mensagem_texto":"oi",
                "mensagens_sem_visualizar":3,"fixada_ordem":1,"emoji":"   "}"#);
        let entidade = conversa_para_entidade(dto);
        assert_eq!(entidade.id, 42);
        assert_eq!(entidade.descricao.as_deref(), Some("Equipe"));
        assert_eq!(entidade.emoji, None, "emoji só com espaços vira nenhum");
        assert_eq!(entidade.nao_lidas, 3);
        assert_eq!(entidade.ultima_mensagem_id, 105);
        assert_eq!(
            entidade.ultima_mensagem_em,
            Some(datetime!(2026-10-06 12:00:00.123 UTC))
        );
        assert_eq!(entidade.fixada_ordem, Some(1));
    }

    #[test]
    fn as_mensagens_da_fixture_viram_linhas_com_a_data_efetiva() {
        let lista: Vec<MensagemDto> =
            serde_json::from_value(conversa_testes::fixtures::ler_json("mensagens.json")).expect("a fixture lê");
        for dto in lista {
            let (id, visivel_em, inserida, conteudos) = (dto.id, dto.visivel_em, dto.inserida, dto.conteudos.len());
            let completa = mensagem_para_entidade(dto);
            assert_eq!(completa.mensagem.id, id);
            assert_eq!(completa.mensagem.data_efetiva, visivel_em.unwrap_or(inserida));
            assert!(!completa.mensagem.enviando && !completa.mensagem.falhou);
            assert_eq!(completa.conteudos.len(), conteudos);
            assert!(completa.conteudos.iter().all(|c| c.mensagem_id == id));
        }
    }

    #[test]
    fn as_partes_em_json_voltam_iguais_pelos_mesmos_dtos() {
        let dto: MensagemDto = ler(r#"{"id":101,"remetente_id":7,"remetente":"Ana","conversa_id":42,
                "inserida":"2026-10-06T12:00:00.123Z","visivel_em":"2026-10-06T12:30:00.000Z",
                "mensagem_referencia":{"tipo":1,"mensagem":{"id":99,"conversa_id":42,"remetente":"Bruno",
                    "inserida":"2026-10-06T11:59:00.000Z","conteudos":[{"id":5,"ordem":1,"tipo":1,"conteudo":"antes"}]}},
                "conteudos":[{"id":6,"ordem":1,"tipo":1,"conteudo":"oi"},{"id":7,"ordem":2,"tipo":2,"conteudo":null,"nome":"foto","extensao":"jpg"}],
                "reacoes":[{"emoji":"👍","quantidade":2,"reagiu":true,"usuarios":[{"usuario_id":8,"nome":"Bruno","reagido_em":"2026-10-06T12:01:00.000Z"}]},
                           {"emoji":"😂","quantidade":1,"reagiu":false,"usuarios":[]}],
                "postagem":{"titulo":"Pauta","respostas":3,"nao_lidas":1,"ultimas":[
                    {"id":171,"remetente_id":8,"conversa_id":42,"inserida":"2026-10-06T13:00:00.000Z","postagem_id":101}]},
                "confirmacao":{"total":2,"confirmou":false,"pode_confirmar":true,
                    "destinatarios":[{"usuario_id":8,"nome":"Bruno"}],"usuarios":[]},
                "pastas":[3,4]}"#);
        let original = dto.clone();
        let completa = mensagem_para_entidade(dto);
        let linha = &completa.mensagem;
        assert_eq!(
            linha.data_efetiva,
            datetime!(2026-10-06 12:30:00 UTC),
            "visível_em vale mais que inserida"
        );
        assert_eq!(linha.pastas, vec![3, 4]);

        let referencia: ReferenciaDto = ler(linha.referencia_json.as_deref().expect("referência"));
        assert_eq!(Some(referencia), original.mensagem_referencia);
        let postagem: PostagemDto = ler(linha.postagem_json.as_deref().expect("postagem"));
        assert_eq!(Some(postagem), original.postagem);
        let confirmacao: ConfirmacaoDto = ler(linha.confirmacao_json.as_deref().expect("confirmação"));
        assert_eq!(Some(confirmacao), original.confirmacao);

        assert_eq!(completa.conteudos[1].conteudo, "", "conteúdo nulo vira vazio");
        assert_eq!(completa.conteudos[1].nome, "foto");
        let ordens: Vec<i32> = completa.reacoes.iter().map(|r| r.ordem).collect();
        assert_eq!(ordens, vec![0, 1], "a ordem é a do servidor");
        let usuarios: Vec<UsuarioReacaoDto> = ler(&completa.reacoes[0].usuarios_json);
        assert_eq!(usuarios, original.reacoes[0].usuarios);
        assert_eq!(completa.reacoes[1].usuarios_json, "[]");
    }

    #[test]
    fn mensagem_sem_partes_fica_com_as_colunas_vazias() {
        let dto: MensagemDto = ler(r#"{"id":5,"remetente_id":8,"conversa_id":1,"inserida":"2026-10-06T12:00:00Z"}"#);
        let completa = mensagem_para_entidade(dto);
        assert_eq!(completa.mensagem.referencia_json, None);
        assert_eq!(completa.mensagem.postagem_json, None);
        assert_eq!(completa.mensagem.confirmacao_json, None);
        assert!(completa.conteudos.is_empty() && completa.reacoes.is_empty());
        assert_eq!(completa.mensagem.data_efetiva, datetime!(2026-10-06 12:00:00 UTC));
    }

    #[test]
    fn o_contato_vira_a_linha_da_tabela() {
        let dto: ContatoDto = ler(
            r#"{"id":8,"nome":"Bruno","login":"bruno","email":null,"telefone":"11 9999","bot":true,
                "criado_em":"2026-10-16T22:48:00.000Z"}"#,
        );
        let entidade = contato_para_entidade(dto);
        assert_eq!(
            (entidade.id, entidade.nome.as_str(), entidade.login.as_str()),
            (8, "Bruno", "bruno")
        );
        assert_eq!(entidade.telefone.as_deref(), Some("11 9999"));
        assert!(entidade.bot);
        assert_eq!(entidade.criado_em, Some(datetime!(2026-10-16 22:48 UTC)));
    }
}

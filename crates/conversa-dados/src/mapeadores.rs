//! Do servidor para o banco local (≈ K `core/data` `MapeadoresEntidade.kt`): o DTO da resposta vira
//! a linha da tabela. A citação, a postagem, a confirmação e os usuários de cada reação vão em JSON,
//! no formato do servidor (os mesmos DTOs leem de volta, com as mesmas tolerâncias).
//!
//! Da entidade para o domínio (o `paraModelo` do Kotlin): a conversa entrou com a lista (2.6), o
//! contato com a 2.8 e a mensagem com o chat (3.3); o resto entra com as telas que leem o banco.
//!
//! **A mensagem do servidor com o id ≤ 0 fica de fora** ([`mensagem_para_entidade`] e
//! [`so_as_do_servidor`]): o id local, negativo, é a marca da minha ainda saindo (a fila de envio,
//! 3.9), e é só com ela que o player, a imagem e o arquivo abrem o `local:` do computador. Uma
//! mensagem do servidor com esse id passaria por minha (e, no banco, trocaria a otimista de mesmo
//! id). O registro diz só os ids.

use conversa_banco::entidades::{
    ContatoEntidade, ConteudoEntidade, ConversaEntidade, MensagemCompleta, MensagemEntidade, ReacaoEntidade,
};
use conversa_modelo::conversa::{Contato, Conversa, TipoConversa};
use conversa_modelo::mensagem::{
    Conteudo, Mensagem, MensagemResumida, ReferenciaMensagem, StatusTranscricao, TipoConteudo, TipoReferencia,
};
use conversa_rede::dto::{
    ConfirmacaoDto, ContatoDto, ConteudoDto, ConversaDto, MensagemDto, MensagemResumidaDto, PostagemDto, ReacaoDto,
    ReferenciaDto, UsuarioReacaoDto,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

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

/// Uma parte da mensagem de volta da coluna JSON. Se não ler (o banco de outra versão), a parte
/// fica de fora e o motivo vai ao registro (sem o conteúdo).
fn de_json<T: DeserializeOwned>(json: &str, coluna: &str) -> Option<T> {
    match serde_json::from_str(json) {
        Ok(valor) => Some(valor),
        Err(erro) => {
            tracing::warn!(coluna, %erro, "a parte da mensagem não leu do banco");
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

/// A `dto` vem com um id do servidor; a que não vem fica de fora, e o registro diz os ids.
fn do_servidor(dto: &MensagemDto) -> bool {
    let aceita = dto.tem_id_do_servidor();
    if !aceita {
        tracing::warn!(
            id = dto.id,
            conversa_id = dto.conversa_id,
            "a mensagem do servidor com o id ≤ 0 (a marca da minha ainda saindo) ficou de fora"
        );
    }
    aceita
}

/// Só as mensagens da `lista` com o id do servidor (as que não vão ao banco: as respostas da
/// postagem, a pasta aberta; e as da sincronização antes de contar as novas).
pub(crate) fn so_as_do_servidor(lista: Vec<MensagemDto>) -> Vec<MensagemDto> {
    lista.into_iter().filter(do_servidor).collect()
}

/// A linha da tabela `mensagem` da `dto`; `None` se o id não é do servidor (≤ 0).
pub(crate) fn mensagem_para_entidade(dto: MensagemDto) -> Option<MensagemCompleta> {
    if !do_servidor(&dto) {
        return None;
    }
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
    Some(MensagemCompleta {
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
    })
}

/// A linha da tabela `mensagem`, com os conteúdos e as reações, para o chat (3.3). A citação, a
/// postagem, a confirmação e os usuários das reações leem de volta pelos DTOs do servidor (as
/// mesmas tolerâncias do `GET /mensagens`); os conteúdos e as reações vão pela `ordem`.
pub(crate) fn entidade_para_mensagem(e: MensagemCompleta) -> Mensagem {
    let MensagemCompleta {
        mensagem: m,
        mut conteudos,
        mut reacoes,
    } = e;
    conteudos.sort_by_key(|c| c.ordem);
    reacoes.sort_by_key(|r| r.ordem);
    // Como o `MensagemDto::para_modelo`: as pastas em ordem, sem repetir.
    let mut pastas = m.pastas;
    pastas.sort_unstable();
    pastas.dedup();
    Mensagem {
        id: m.id,
        remetente_id: m.remetente_id,
        remetente: m.remetente,
        conversa_id: m.conversa_id,
        inserida: m.inserida,
        visivel_em: m.visivel_em,
        excluida_em: m.excluida_em,
        referencia: m
            .referencia_json
            .as_deref()
            .and_then(|json| de_json::<ReferenciaDto>(json, "mensagem.referencia"))
            .map(ReferenciaDto::para_modelo),
        recebida: m.recebida,
        visualizada: m.visualizada,
        reproduzida: m.reproduzida,
        conteudos: conteudos
            .into_iter()
            .map(|c| Conteudo {
                id: c.id,
                ordem: c.ordem,
                tipo: TipoConteudo::de(c.tipo),
                conteudo: c.conteudo,
                nome: c.nome,
                extensao: c.extensao,
                transcricao_status: StatusTranscricao::de(c.transcricao_status),
                transcricao: c.transcricao,
                chat_chamada_id: c.chat_chamada_id,
                duracao: c.duracao,
                intensidade: c.intensidade,
            })
            .collect(),
        reacoes: reacoes
            .into_iter()
            .map(|r| {
                ReacaoDto {
                    usuarios: de_json::<Vec<UsuarioReacaoDto>>(&r.usuarios_json, "reacao.usuarios").unwrap_or_default(),
                    emoji: r.emoji,
                    quantidade: r.quantidade,
                    reagiu: r.reagiu,
                }
                .para_modelo()
            })
            .collect(),
        enviando: m.enviando,
        falhou: m.falhou,
        postagem: m
            .postagem_json
            .as_deref()
            .and_then(|json| de_json::<PostagemDto>(json, "mensagem.postagem"))
            .map(PostagemDto::para_modelo),
        confirmacao: m
            .confirmacao_json
            .as_deref()
            .and_then(|json| de_json::<ConfirmacaoDto>(json, "mensagem.confirmacao"))
            .map(ConfirmacaoDto::para_modelo),
        postagem_id: m.postagem_id,
        pastas,
    }
}

/// A citação da otimista (TODO 7.4; K `paraResumidaDto`; W `criarMensagemReferenciaResumo`): a
/// mensagem `citada` no formato do servidor, com a cadeia de citações dela, para a bolha mostrar a
/// citação antes da resposta. A releitura da mensagem enviada troca pela do servidor.
pub(crate) fn citacao_da_otimista(tipo: TipoReferencia, citada: &Mensagem) -> ReferenciaDto {
    ReferenciaDto {
        tipo: tipo.codigo(),
        mensagem: Some(Box::new(MensagemResumidaDto {
            id: citada.id,
            conversa_id: citada.conversa_id,
            remetente: citada.remetente.clone(),
            inserida: Some(citada.inserida),
            excluida_em: citada.excluida_em,
            conteudos: citada.conteudos.iter().map(conteudo_para_dto).collect(),
            mensagem_referencia: citada.referencia.as_ref().map(referencia_para_dto),
        })),
    }
}

fn referencia_para_dto(referencia: &ReferenciaMensagem) -> ReferenciaDto {
    ReferenciaDto {
        tipo: referencia.tipo.codigo(),
        mensagem: referencia.mensagem.as_deref().map(|m| Box::new(resumida_para_dto(m))),
    }
}

fn resumida_para_dto(m: &MensagemResumida) -> MensagemResumidaDto {
    MensagemResumidaDto {
        id: m.id,
        conversa_id: m.conversa_id,
        remetente: m.remetente.clone(),
        inserida: m.inserida,
        excluida_em: m.excluida_em,
        conteudos: m.conteudos.iter().map(conteudo_para_dto).collect(),
        mensagem_referencia: m.referencia.as_ref().map(referencia_para_dto),
    }
}

fn conteudo_para_dto(c: &Conteudo) -> ConteudoDto {
    ConteudoDto {
        id: c.id,
        ordem: c.ordem,
        tipo: c.tipo.codigo(),
        conteudo: Some(c.conteudo.clone()),
        nome: c.nome.clone(),
        extensao: c.extensao.clone(),
        transcricao_status: c.transcricao_status.codigo(),
        transcricao: c.transcricao.clone(),
        chat_chamada_id: c.chat_chamada_id,
        duracao: c.duracao,
        intensidade: c.intensidade.clone(),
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
            let completa = mensagem_para_entidade(dto).expect("o id do servidor");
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
        let completa = mensagem_para_entidade(dto).expect("o id do servidor");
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

        // E da linha para o chat (3.3): a mesma mensagem que o `para_modelo` do DTO dá.
        assert_eq!(entidade_para_mensagem(completa), original.para_modelo());
    }

    /// As mensagens da *fixture* (todos os tipos de conteúdo) passam pelo banco sem mudar: a linha
    /// volta como a mensagem que o `GET /mensagens` daria direto (3.3).
    #[test]
    fn a_linha_volta_a_mesma_mensagem_do_servidor() {
        let lista: Vec<MensagemDto> =
            serde_json::from_value(conversa_testes::fixtures::ler_json("mensagens.json")).expect("a fixture lê");
        assert!(!lista.is_empty());
        for dto in lista {
            let direto = dto.clone().para_modelo();
            assert_eq!(
                entidade_para_mensagem(mensagem_para_entidade(dto).expect("o id do servidor")),
                direto,
                "a {}",
                direto.id
            );
        }
    }

    /// A citação da otimista (7.4) é a respondida como o servidor a manda: lida de volta, dá a
    /// mesma mensagem, com os conteúdos e a cadeia de citações dela (as da *fixture*, de todos os
    /// tipos, e a que cita outra).
    #[test]
    fn a_citacao_da_otimista_volta_a_mensagem_respondida() {
        let lista: Vec<MensagemDto> =
            serde_json::from_value(conversa_testes::fixtures::ler_json("mensagens.json")).expect("a fixture lê");
        let com_citacao: MensagemDto = ler(r#"{"id":101,"remetente_id":7,"remetente":"Ana","conversa_id":42,
                "inserida":"2026-10-06T12:00:00.123Z","excluida_em":"2026-10-06T12:10:00.000Z",
                "mensagem_referencia":{"tipo":2,"mensagem":{"id":99,"conversa_id":41,"remetente":"Bruno",
                    "inserida":"2026-10-06T11:59:00.000Z","conteudos":[{"id":5,"ordem":1,"tipo":1,"conteudo":"antes"}]}},
                "conteudos":[{"id":6,"ordem":1,"tipo":1,"conteudo":"oi"}]}"#);
        for dto in lista.into_iter().chain([com_citacao]) {
            let respondida = dto.para_modelo();
            let json =
                serde_json::to_string(&citacao_da_otimista(TipoReferencia::Resposta, &respondida)).expect("JSON");
            let citacao = ler::<ReferenciaDto>(&json).para_modelo();
            assert_eq!(citacao.tipo, TipoReferencia::Resposta);
            let citada = citacao.mensagem.expect("a citada");
            assert_eq!(
                (citada.id, citada.conversa_id, citada.remetente.as_str()),
                (respondida.id, respondida.conversa_id, respondida.remetente.as_str())
            );
            assert_eq!(citada.inserida, Some(respondida.inserida));
            assert_eq!(citada.excluida_em, respondida.excluida_em, "a {}", respondida.id);
            assert_eq!(citada.conteudos, respondida.conteudos, "a {}", respondida.id);
            assert_eq!(citada.referencia, respondida.referencia, "a {}", respondida.id);
        }
    }

    /// A coluna que não lê (o banco de outra versão) fica de fora, e a mensagem continua.
    #[test]
    fn a_parte_que_nao_le_fica_de_fora() {
        let dto: MensagemDto = ler(
            r#"{"id":5,"remetente_id":8,"conversa_id":1,"inserida":"2026-10-06T12:00:00Z",
                "reacoes":[{"emoji":"👍","quantidade":1,"reagiu":false,"usuarios":[]}]}"#,
        );
        let mut completa = mensagem_para_entidade(dto).expect("o id do servidor");
        completa.mensagem.referencia_json = Some("{não é JSON".into());
        completa.reacoes[0].usuarios_json = "42".into();
        let m = entidade_para_mensagem(completa);
        assert_eq!(m.referencia, None);
        assert_eq!(m.reacoes.len(), 1, "a reação fica, sem os usuários");
        assert!(m.reacoes[0].usuarios.is_empty());
    }

    #[test]
    fn mensagem_sem_partes_fica_com_as_colunas_vazias() {
        let dto: MensagemDto = ler(r#"{"id":5,"remetente_id":8,"conversa_id":1,"inserida":"2026-10-06T12:00:00Z"}"#);
        let completa = mensagem_para_entidade(dto).expect("o id do servidor");
        assert_eq!(completa.mensagem.referencia_json, None);
        assert_eq!(completa.mensagem.postagem_json, None);
        assert_eq!(completa.mensagem.confirmacao_json, None);
        assert!(completa.conteudos.is_empty() && completa.reacoes.is_empty());
        assert_eq!(completa.mensagem.data_efetiva, datetime!(2026-10-06 12:00:00 UTC));
    }

    /// O id ≤ 0 é a marca da minha ainda saindo: a mensagem do servidor com ele (e o `local:` de
    /// um arquivo do computador) não vira linha, e as últimas respostas da postagem com ele saem
    /// do resumo. As outras da lista continuam.
    #[test]
    fn a_mensagem_do_servidor_com_o_id_negativo_ou_zero_fica_de_fora() {
        let com_id = |id: i64| -> MensagemDto {
            ler(&format!(
                r#"{{"id":{id},"remetente_id":8,"conversa_id":1,"inserida":"2026-10-06T12:00:00Z",
                    "conteudos":[{{"id":1,"ordem":1,"tipo":4,"conteudo":"local:C:\\Users\\ana\\audio.webm"}}]}}"#
            ))
        };
        assert!(mensagem_para_entidade(com_id(-3)).is_none());
        assert!(mensagem_para_entidade(com_id(0)).is_none());
        assert!(mensagem_para_entidade(com_id(1)).is_some());
        let ids: Vec<i64> = so_as_do_servidor(vec![com_id(-1), com_id(5), com_id(0), com_id(6)])
            .iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ids, vec![5, 6]);

        let postagem: MensagemDto = ler(
            r#"{"id":101,"remetente_id":8,"conversa_id":1,"inserida":"2026-10-06T12:00:00Z",
                "postagem":{"titulo":"Pauta","respostas":2,"nao_lidas":0,"ultimas":[
                    {"id":-2,"remetente_id":8,"conversa_id":1,"inserida":"2026-10-06T13:00:00Z","postagem_id":101,
                     "conteudos":[{"id":2,"ordem":1,"tipo":2,"conteudo":"local:C:\\fotos\\praia.jpg"}]},
                    {"id":171,"remetente_id":8,"conversa_id":1,"inserida":"2026-10-06T13:01:00Z","postagem_id":101}]}}"#,
        );
        let linha = mensagem_para_entidade(postagem).expect("a postagem tem o id do servidor");
        let ultimas: Vec<i64> = entidade_para_mensagem(linha)
            .postagem
            .expect("a postagem")
            .ultimas
            .iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ultimas, vec![171], "a resposta com o id negativo sai do resumo");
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

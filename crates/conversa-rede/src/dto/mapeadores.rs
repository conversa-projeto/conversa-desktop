//! DTO do servidor → modelo de domínio (K `Mapeadores.kt` e os `paraModelo` de `PastasDtos.kt`).
//! As regras que não são só copiar campo:
//! - a `descricao` da conversa sem espaços nas pontas, e vazia vira `None`;
//! - os conteúdos em ordem de `ordem` (o servidor não garante);
//! - as `pastas` da mensagem em ordem e sem repetição;
//! - o `conversa_id` do histórico só se for maior que 0;
//! - a mensagem do servidor só com o id maior que 0 ([`MensagemDto::tem_id_do_servidor`]): o id
//!   ≤ 0 é a marca da minha mensagem ainda saindo (o id local, negativo), e é com ele que o
//!   `local:` vira o arquivo do computador (TODO 4.26, as sobras da rodada 4). As últimas
//!   respostas da postagem com o id ≤ 0 ficam de fora aqui; o `conversa-dados` recusa as outras;
//!   a citada com o id ≤ 0 também, em qualquer nível da citação (TODO 7.7);
//! - o ICE só por relay quando a política é `relay` (sem diferenciar maiúsculas).

use conversa_modelo::atividade::{Atividade, TipoAtividade};
use conversa_modelo::chamada::{
    Chamada, ChamadaHistorico, ChamadaPendente, ParticipanteChamada, ParticipanteHistorico, ServidorIce, ServidoresIce,
    StatusChamada, StatusParticipante, TipoChamada,
};
use conversa_modelo::conversa::{Contato, Conversa, MembroConversa, TipoConversa};
use conversa_modelo::enquete::{Enquete, OpcaoEnquete, Votante};
use conversa_modelo::mensagem::{
    ChamadaNaMensagem, ConfirmacaoLeitura, ConfirmacaoUsuario, Conteudo, DestinatarioConfirmacao, Mensagem,
    MensagemResumida, ParticipanteNaMensagem, Postagem, Reacao, ReferenciaMensagem, StatusTranscricao, TipoConteudo,
    TipoReferencia, UsuarioReacao,
};
use conversa_modelo::pasta::{Pasta, StatusSugestoes, SugestaoPasta, SugestoesPastas};
use conversa_modelo::resumo::{AssuntoResumo, PeriodoResumo, ResumoConversa, StatusResumo};

use super::chamada::{ChamadaConteudoDto, ChamadaHistoricoDto, ChamadaPendenteDto, DadosChamadaDto, IceDto};
use super::conversa::{ConversaDto, MembroDto};
use super::ia::{AssuntoResumoDto, ResumoDto};
use super::mensagem::{
    ConfirmacaoDto, ConteudoDto, EnqueteDto, MensagemDto, MensagemResumidaDto, PostagemDto, ReacaoDto, ReferenciaDto,
};
use super::pastas::{PastaDto, SugestoesPastasDto};
use super::sistema::AtividadeDto;
use super::usuario::ContatoDto;
use crate::json::de_texto;

impl ConversaDto {
    pub fn para_modelo(self) -> Conversa {
        Conversa {
            id: self.id,
            tipo: TipoConversa::de(self.tipo),
            descricao: self
                .descricao
                .map(|descricao| descricao.trim().to_owned())
                .filter(|descricao| !descricao.is_empty()),
            nome: self.nome,
            destinatario_id: self.destinatario_id,
            ultima_mensagem_id: self.mensagem_id,
            ultima_mensagem_em: self.ultima_mensagem,
            ultima_mensagem_texto: self.ultima_mensagem_texto,
            nao_lidas: self.mensagens_sem_visualizar,
            fixada_ordem: self.fixada_ordem,
            arquivada_em: self.arquivada_em,
            avatar_url: self.avatar_url,
            emoji: self.emoji,
            chamada: self.chamada,
        }
    }
}

impl ContatoDto {
    pub fn para_modelo(self) -> Contato {
        Contato {
            id: self.id,
            nome: self.nome,
            login: self.login,
            email: self.email,
            telefone: self.telefone,
            avatar_url: self.avatar_url,
            bot: self.bot,
            criado_em: self.criado_em,
        }
    }
}

impl MembroDto {
    pub fn para_modelo(self) -> MembroConversa {
        MembroConversa {
            vinculo_id: self.id,
            usuario_id: self.usuario_id,
            nome: self.nome,
            avatar_url: self.avatar_url,
        }
    }
}

impl ConteudoDto {
    pub fn para_modelo(self) -> Conteudo {
        Conteudo {
            id: self.id,
            ordem: self.ordem,
            tipo: TipoConteudo::de(self.tipo),
            conteudo: self.conteudo.unwrap_or_default(),
            nome: self.nome,
            extensao: self.extensao,
            transcricao_status: StatusTranscricao::de(self.transcricao_status),
            transcricao: self.transcricao,
            chat_chamada_id: self.chat_chamada_id,
            duracao: self.duracao,
            intensidade: self.intensidade,
        }
    }
}

/// Os conteúdos em ordem de `ordem`, já no modelo.
fn conteudos_em_ordem(mut conteudos: Vec<ConteudoDto>) -> Vec<Conteudo> {
    conteudos.sort_by_key(|conteudo| conteudo.ordem);
    conteudos.into_iter().map(ConteudoDto::para_modelo).collect()
}

impl ResumoDto {
    pub fn para_modelo(self) -> ResumoConversa {
        ResumoConversa {
            id: self.id,
            conversa_id: self.conversa_id,
            periodo: PeriodoResumo::de(&self.periodo),
            status: StatusResumo::de(&self.status),
            mensagens: self.mensagens,
            assuntos: self
                .assuntos
                .into_iter()
                .map(|assunto| AssuntoResumo {
                    titulo: assunto.titulo,
                    resumo: assunto.resumo,
                    pendencias: assunto.pendencias,
                    mensagens: assunto.mensagens,
                })
                .collect(),
            erro: self.erro,
        }
    }

    /// O contrário de [`ResumoDto::para_modelo`]: o resumo guardado no banco local vai como o JSON
    /// do servidor.
    pub fn do_modelo(resumo: &ResumoConversa) -> Self {
        Self {
            id: resumo.id.clone(),
            conversa_id: resumo.conversa_id,
            periodo: resumo.periodo.codigo().to_owned(),
            status: resumo.status.codigo().to_owned(),
            mensagens: resumo.mensagens,
            assuntos: resumo
                .assuntos
                .iter()
                .map(|assunto| AssuntoResumoDto {
                    titulo: assunto.titulo.clone(),
                    resumo: assunto.resumo.clone(),
                    pendencias: assunto.pendencias.clone(),
                    mensagens: assunto.mensagens.clone(),
                })
                .collect(),
            erro: resumo.erro.clone(),
        }
    }
}

impl ReferenciaDto {
    /// A citada com o id ≤ 0 fica de fora, como a mensagem (TODO 7.7; a regra do
    /// [`MensagemDto::tem_id_do_servidor`]): a citação fica como a da citada que não existe mais,
    /// em todos os níveis (a de baixo passa por aqui de novo), e nenhum `local:` abre por ela.
    pub fn para_modelo(self) -> ReferenciaMensagem {
        ReferenciaMensagem {
            tipo: TipoReferencia::de(self.tipo),
            mensagem: self
                .mensagem
                .filter(|mensagem| mensagem.id > 0)
                .map(|mensagem| Box::new(mensagem.para_modelo())),
        }
    }
}

impl MensagemResumidaDto {
    pub fn para_modelo(self) -> MensagemResumida {
        MensagemResumida {
            id: self.id,
            conversa_id: self.conversa_id,
            remetente: self.remetente,
            inserida: self.inserida,
            excluida_em: self.excluida_em,
            conteudos: conteudos_em_ordem(self.conteudos),
            referencia: self.mensagem_referencia.map(ReferenciaDto::para_modelo),
        }
    }
}

impl PostagemDto {
    pub fn para_modelo(self) -> Postagem {
        Postagem {
            titulo: self.titulo,
            respostas: self.respostas,
            nao_lidas: self.nao_lidas,
            ultimas: self
                .ultimas
                .into_iter()
                .filter(MensagemDto::tem_id_do_servidor)
                .map(MensagemDto::para_modelo)
                .collect(),
        }
    }
}

impl ConfirmacaoDto {
    pub fn para_modelo(self) -> ConfirmacaoLeitura {
        ConfirmacaoLeitura {
            total: self.total,
            confirmou: self.confirmou,
            pode_confirmar: self.pode_confirmar,
            destinatarios: self
                .destinatarios
                .into_iter()
                .map(|destinatario| DestinatarioConfirmacao {
                    usuario_id: destinatario.usuario_id,
                    nome: destinatario.nome,
                })
                .collect(),
            usuarios: self
                .usuarios
                .into_iter()
                .map(|usuario| ConfirmacaoUsuario {
                    usuario_id: usuario.usuario_id,
                    nome: usuario.nome,
                    avatar_url: usuario.avatar_url,
                    confirmada_em: usuario.confirmada_em,
                })
                .collect(),
        }
    }
}

impl ReacaoDto {
    pub fn para_modelo(self) -> Reacao {
        Reacao {
            emoji: self.emoji,
            quantidade: self.quantidade,
            reagiu: self.reagiu,
            usuarios: self
                .usuarios
                .into_iter()
                .map(|usuario| UsuarioReacao {
                    usuario_id: usuario.usuario_id,
                    nome: usuario.nome,
                    reagido_em: usuario.reagido_em,
                    avatar_url: usuario.avatar_url,
                })
                .collect(),
        }
    }
}

impl MensagemDto {
    /// O id é um do servidor (maior que 0). O ≤ 0 é a marca da minha mensagem ainda saindo (o id
    /// local, negativo, da fila de envio): o player, a imagem e o arquivo só abrem o `local:` com
    /// ele. A mensagem que vem do servidor com o id ≤ 0 não entra (nem no banco, onde trocaria a
    /// minha otimista de mesmo id).
    pub fn tem_id_do_servidor(&self) -> bool {
        self.id > 0
    }

    pub fn para_modelo(self) -> Mensagem {
        let mut pastas = self.pastas;
        pastas.sort_unstable();
        pastas.dedup();
        Mensagem {
            id: self.id,
            remetente_id: self.remetente_id,
            remetente: self.remetente,
            conversa_id: self.conversa_id,
            inserida: self.inserida,
            visivel_em: self.visivel_em,
            excluida_em: self.excluida_em,
            referencia: self.mensagem_referencia.map(ReferenciaDto::para_modelo),
            recebida: self.recebida,
            visualizada: self.visualizada,
            reproduzida: self.reproduzida,
            conteudos: conteudos_em_ordem(self.conteudos),
            reacoes: self.reacoes.into_iter().map(ReacaoDto::para_modelo).collect(),
            enviando: false,
            falhou: false,
            postagem: self.postagem.map(PostagemDto::para_modelo),
            confirmacao: self.confirmacao.map(ConfirmacaoDto::para_modelo),
            postagem_id: self.postagem_id,
            pastas,
        }
    }
}

impl DadosChamadaDto {
    pub fn para_modelo(self) -> Chamada {
        Chamada {
            id: self.id,
            tipo: TipoChamada::de(self.tipo),
            status: StatusChamada::de(self.status),
            criado_em: self.criado_em,
            criado_por: self.criado_por,
            iniciada: self.iniciada,
            finalizada: self.finalizada,
            conversa_chat_id: self.conversa_chat_id,
            participantes: self
                .usuarios
                .into_iter()
                .map(|usuario| ParticipanteChamada {
                    usuario_id: usuario.usuario_id,
                    nome: usuario.usuario_nome,
                    status: StatusParticipante::de(usuario.status),
                    entrou_em: usuario.entrou_em,
                    saiu_em: usuario.saiu_em,
                    recusou_em: usuario.recusou_em,
                })
                .collect(),
        }
    }
}

impl ChamadaHistoricoDto {
    pub fn para_modelo(self) -> ChamadaHistorico {
        ChamadaHistorico {
            id: self.id,
            tipo: TipoChamada::de(self.tipo),
            status: StatusChamada::de(self.status),
            criado_em: self.criado_em,
            criado_por: self.criado_por,
            conversa_id: self.conversa_id.filter(|id| *id > 0),
            duracao: self.duracao,
            participantes: self
                .participantes
                .into_iter()
                .map(|participante| ParticipanteHistorico {
                    usuario_id: participante.usuario_id,
                    nome: participante.nome,
                    status: StatusParticipante::de(participante.status),
                    avatar_url: participante.avatar_url,
                })
                .collect(),
            conversa_chat_id: self.conversa_chat_id,
        }
    }
}

impl ChamadaPendenteDto {
    pub fn para_modelo(self) -> ChamadaPendente {
        ChamadaPendente {
            id: self.id,
            tipo: TipoChamada::de(self.tipo),
            status: StatusChamada::de(self.status),
            conversa_id: self.conversa_id,
            criado_em: self.criado_em,
            criado_por: self.criado_por,
        }
    }
}

impl IceDto {
    pub fn para_modelo(self) -> ServidoresIce {
        ServidoresIce {
            somente_relay: self.ice_transport_policy.eq_ignore_ascii_case("relay"),
            servidores: self
                .ice_servers
                .into_iter()
                .map(|servidor| ServidorIce {
                    urls: servidor.urls,
                    usuario: servidor.username,
                    credencial: servidor.credential,
                })
                .collect(),
        }
    }
}

impl AtividadeDto {
    pub fn para_modelo(self) -> Atividade {
        Atividade {
            id: self.id,
            tipo: TipoAtividade::de(self.tipo),
            criado_em: self.criado_em,
            pendente: self.pendente,
            autor_id: self.autor_id,
            autor_nome: self.autor_nome,
            autor_avatar_url: self.autor_avatar_url,
            conversa_id: self.conversa_id,
            conversa_tipo: self.conversa_tipo.map(TipoConversa::de),
            conversa_descricao: self.conversa_descricao,
            mensagem_id: self.mensagem_id,
            conteudo_tipo: self.conteudo_tipo.map(TipoConteudo::de),
            texto: self.texto,
            chamada_id: self.chamada_id,
            chamada_tipo: self.chamada_tipo.map(TipoChamada::de),
            emoji: self.emoji,
        }
    }
}

impl EnqueteDto {
    pub fn para_modelo(self) -> Enquete {
        Enquete {
            id: self.id,
            conversa_id: self.conversa_id,
            mensagem_id: self.mensagem_id,
            pergunta: self.pergunta,
            multipla: self.multipla,
            criado_por: self.criado_por,
            opcoes: self
                .opcoes
                .into_iter()
                .map(|opcao| OpcaoEnquete {
                    id: opcao.id,
                    texto: opcao.texto,
                    votantes: opcao
                        .votantes
                        .into_iter()
                        .map(|votante| Votante {
                            id: votante.id,
                            nome: votante.nome,
                        })
                        .collect(),
                })
                .collect(),
            total_votantes: self.total_votantes,
            meus_votos: self.meus_votos,
            encerra_em: self.encerra_em,
            encerrada_em: self.encerrada_em,
            encerrada: self.encerrada,
            pode_encerrar: self.pode_encerrar,
            pode_alterar_prazo: self.pode_alterar_prazo,
        }
    }
}

impl PastaDto {
    pub fn para_modelo(self) -> Pasta {
        Pasta {
            id: self.id,
            conversa_id: self.conversa_id,
            dono_id: self.dono_id,
            nome: self.nome,
            cor: self.cor,
            compartilhada: self.compartilhada,
            mensagens: self.mensagens,
        }
    }
}

impl SugestoesPastasDto {
    pub fn para_modelo(self) -> SugestoesPastas {
        SugestoesPastas {
            id: self.id,
            status: match self.status.as_str() {
                "processando" => StatusSugestoes::Processando,
                "concluido" => StatusSugestoes::Concluido,
                _ => StatusSugestoes::Erro,
            },
            analisadas: self.analisadas,
            sugestoes: self
                .sugestoes
                .into_iter()
                .map(|sugestao| SugestaoPasta {
                    mensagem_id: sugestao.mensagem_id,
                    pasta_id: sugestao.pasta_id,
                    autor: sugestao.autor,
                    texto: sugestao.texto,
                })
                .collect(),
            erro: self.erro,
        }
    }
}

/// O JSON do conteúdo tipo 6 (a bolha da ligação, MSG-13). JSON inválido → `None` (a bolha mostra o
/// padrão).
pub fn ler_chamada_da_mensagem(conteudo: &str) -> Option<ChamadaNaMensagem> {
    let dto: ChamadaConteudoDto = de_texto(conteudo)?;
    Some(ChamadaNaMensagem {
        chamada_id: dto.chamada_id,
        tipo: TipoChamada::de(dto.tipo),
        status: dto.status,
        duracao_segundos: dto.duracao,
        participantes: dto
            .participantes
            .into_iter()
            .map(|participante| ParticipanteNaMensagem {
                usuario_id: participante.usuario_id,
                nome: participante.nome,
                status: participante.status,
                duracao_segundos: participante.duracao,
            })
            .collect(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ler<T: serde::de::DeserializeOwned>(json: &str) -> T {
        serde_json::from_str(json).expect(json)
    }

    #[test]
    fn a_descricao_da_conversa_sem_espacos_e_vazia_e_none() {
        let conversa: ConversaDto = ler(r#"{"id":1,"descricao":"  Equipe  ","tipo":2}"#);
        let conversa = conversa.para_modelo();
        assert_eq!(conversa.descricao.as_deref(), Some("Equipe"));
        assert_eq!(conversa.tipo, TipoConversa::Grupo);
        let vazia: ConversaDto = ler(r#"{"id":1,"descricao":"   "}"#);
        assert_eq!(vazia.para_modelo().descricao, None);
    }

    #[test]
    fn conteudos_em_ordem_e_pastas_sem_repeticao() {
        let mensagem: MensagemDto = ler(
            r#"{"id":5,"remetente_id":2,"conversa_id":1,"inserida":"2026-10-06T12:00:00Z",
                "conteudos":[{"ordem":2,"tipo":2,"conteudo":"b"},{"ordem":1,"tipo":1,"conteudo":"a"}],
                "pastas":[9,3,9,1]}"#,
        );
        let mensagem = mensagem.para_modelo();
        let ordem: Vec<_> = mensagem.conteudos.iter().map(|c| c.conteudo.as_str()).collect();
        assert_eq!(ordem, ["a", "b"]);
        assert_eq!(mensagem.pastas, [1, 3, 9]);
        assert!(!mensagem.enviando && !mensagem.falhou);
    }

    /// TODO 7.7: a citada com o id ≤ 0 (a marca da minha ainda saindo) fica de fora em qualquer
    /// nível; a cadeia para nela, e o `local:` dela não chega ao modelo.
    #[test]
    fn a_citada_com_o_id_menor_ou_igual_a_0_fica_de_fora_em_qualquer_nivel() {
        let citada = |id: i64, abaixo: &str| {
            format!(
                r#"{{"tipo":2,"mensagem":{{"id":{id},"conversa_id":1,"remetente":"Bia",
                    "conteudos":[{{"ordem":1,"tipo":2,"conteudo":"local:C:\\fotos\\praia.jpg"}}],
                    "mensagem_referencia":{abaixo}}}}}"#
            )
        };
        for id in [0, -3] {
            let referencia: ReferenciaDto = ler(&citada(id, "null"));
            let referencia = referencia.para_modelo();
            assert_eq!(referencia.tipo, TipoReferencia::Encaminhamento);
            assert!(referencia.mensagem.is_none(), "o id {id} fica de fora");
        }
        let aninhada: ReferenciaDto = ler(&citada(12, &citada(-1, "null")));
        let nivel_1 = aninhada.para_modelo().mensagem.expect("o nível 1, do servidor");
        assert_eq!(nivel_1.id, 12);
        let nivel_2 = nivel_1.referencia.expect("a referência do nível 1");
        assert!(nivel_2.mensagem.is_none(), "o nível 2 com o id local fica de fora");
        let tres: ReferenciaDto = ler(&citada(12, &citada(13, &citada(0, "null"))));
        let nivel_2 = tres
            .para_modelo()
            .mensagem
            .and_then(|m| m.referencia)
            .and_then(|r| r.mensagem)
            .expect("o nível 2, do servidor");
        assert_eq!(nivel_2.id, 13);
        assert!(
            nivel_2.referencia.and_then(|r| r.mensagem).is_none(),
            "o nível 3 fica de fora"
        );
    }

    #[test]
    fn historico_sem_conversa_e_ice_por_relay() {
        let historico: ChamadaHistoricoDto = ler(r#"{"id":1,"tipo":1,"status":4,"conversa_id":0}"#);
        assert_eq!(historico.para_modelo().conversa_id, None);

        let ice: IceDto = ler(
            r#"{"iceServers":[{"urls":["turn:h:3478?transport=udp","turns:h:443"],"username":"u","credential":"c"}],"iceTransportPolicy":"RELAY"}"#,
        );
        let ice = ice.para_modelo();
        assert!(ice.somente_relay);
        assert_eq!(ice.servidores[0].urls.len(), 2);
        let padrao: IceDto = ler(r#"{"iceServers":[{"urls":"stun:h"}]}"#);
        let padrao = padrao.para_modelo();
        assert!(!padrao.somente_relay);
        assert_eq!(padrao.servidores[0].urls, ["stun:h"]);
    }

    #[test]
    fn a_chamada_da_mensagem() {
        let lida = ler_chamada_da_mensagem(
            r#"{"chamada_id":7,"tipo":2,"status":4,"iniciada":"2026-10-06 12:00:00","duracao":65,
                "participantes":[{"usuario_id":3,"nome":"Ana","status":4,"duracao":60}]}"#,
        )
        .expect("lida");
        assert_eq!((lida.chamada_id, lida.tipo, lida.status), (7, TipoChamada::Video, 4));
        assert_eq!(lida.duracao_segundos, Some(65));
        assert_eq!(lida.participantes[0].duracao_segundos, Some(60));
        let vazia = ler_chamada_da_mensagem("{}").expect("padrões");
        assert_eq!((vazia.chamada_id, vazia.tipo), (0, TipoChamada::Audio));
        assert_eq!(ler_chamada_da_mensagem("não é json"), None);
    }

    #[test]
    fn o_resumo_vai_e_volta() {
        let dto: ResumoDto = ler(
            r#"{"id":"r1","conversa_id":4,"periodo":"7d","status":"concluido","mensagens":12,
                "assuntos":[{"titulo":"T","resumo":"R","pendencias":["p"],"mensagens":[1,2]}]}"#,
        );
        let modelo = dto.clone().para_modelo();
        assert_eq!(modelo.periodo, PeriodoResumo::Dias7);
        assert_eq!(ResumoDto::do_modelo(&modelo), dto);
        let padrao: ResumoDto = ler(r#"{"id":"r2"}"#);
        assert_eq!(
            (padrao.periodo.as_str(), padrao.status.as_str()),
            ("24h", "processando")
        );
    }

    #[test]
    fn a_sugestao_de_pasta_desconhecida_e_erro() {
        let dto: SugestoesPastasDto = ler(r#"{"id":"s","status":"novo"}"#);
        assert_eq!(dto.para_modelo().status, StatusSugestoes::Erro);
    }
}

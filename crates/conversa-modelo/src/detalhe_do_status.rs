//! O detalhe do status de uma mensagem minha (TODO 7.23, FC-513, MSG-09; W
//! `components/DetalheStatusMensagem.vue`; K `core/model` `Agendamento.kt`, a parte "Detalhe do
//! status", e o `AgendamentoTest`).
//!
//! `GET /mensagem/status/detalhe?id=` (doc 01 §10.5) devolve uma linha por destinatário, e aqui os
//! status são **datas** (no `GET /mensagem/status` são booleanos). Na direta, as etapas com o
//! horário de cada uma ([`etapas_da_direta`]); no grupo, quem viu, quem só recebeu e quem ainda
//! não recebeu ([`secoes_do_grupo`]). O horário: hoje, só a hora; outro dia, o dia e o mês
//! ([`hora_do_status`]).

use time::{OffsetDateTime, UtcOffset};

use crate::mensagem::{Mensagem, TipoConteudo};

/// Um destinatário do `GET /mensagem/status/detalhe` (K `StatusDestinatario`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusDestinatario {
    pub usuario_id: i64,
    pub nome: String,
    pub recebida: Option<OffsetDateTime>,
    pub visualizada: Option<OffsetDateTime>,
    pub reproduzida: Option<OffsetDateTime>,
}

/// Uma etapa da entrega na direta (W `etapasDireta`; K `EtapaEntrega`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtapaEntrega {
    Enviada,
    Recebida,
    Visualizada,
    /// Só no áudio (tipos 4 e 5).
    Ouvida,
    /// Só na oculta.
    Oculta,
}

/// Conversa direta: o horário de cada etapa (sem data, a tela mostra "Aguardando"), do primeiro
/// destinatário (W `destinatarios.value[0]`). "Enviada" é o `visivel_em` (a agendada) ou a
/// `inserida`; "Ouvida" só no áudio; "Oculta" só se ela foi ocultada.
pub fn etapas_da_direta(
    mensagem: &Mensagem,
    destinatarios: &[StatusDestinatario],
) -> Vec<(EtapaEntrega, Option<OffsetDateTime>)> {
    let destino = destinatarios.first();
    let audio = mensagem
        .conteudos
        .iter()
        .any(|c| matches!(c.tipo, TipoConteudo::Audio | TipoConteudo::GravacaoAudio));
    let mut etapas = vec![
        (
            EtapaEntrega::Enviada,
            Some(mensagem.visivel_em.unwrap_or(mensagem.inserida)),
        ),
        (EtapaEntrega::Recebida, destino.and_then(|d| d.recebida)),
        (EtapaEntrega::Visualizada, destino.and_then(|d| d.visualizada)),
    ];
    if audio {
        etapas.push((EtapaEntrega::Ouvida, destino.and_then(|d| d.reproduzida)));
    }
    if let Some(oculta) = mensagem.excluida_em {
        etapas.push((EtapaEntrega::Oculta, Some(oculta)));
    }
    etapas
}

/// Uma seção do detalhe no grupo (W `secoesGrupo`; K `SecaoStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecaoStatus {
    VisualizadaPor,
    RecebidaPor,
    Aguardando,
}

/// Uma pessoa numa seção do detalhe do grupo: o nome e a hora (sem hora no "Aguardando").
pub type PessoaDoStatus = (String, Option<OffsetDateTime>);

/// Grupo: quem viu (com a hora em que viu), quem só recebeu (com a hora em que recebeu) e quem
/// ainda não recebeu (sem hora), na ordem do servidor; as seções vazias somem. A oculta mostra
/// também a linha "Oculta" em cima (a tela, com o `excluida_em` da mensagem).
pub fn secoes_do_grupo(destinatarios: &[StatusDestinatario]) -> Vec<(SecaoStatus, Vec<PessoaDoStatus>)> {
    let visualizada: Vec<_> = destinatarios
        .iter()
        .filter(|d| d.visualizada.is_some())
        .map(|d| (d.nome.clone(), d.visualizada))
        .collect();
    let recebida: Vec<_> = destinatarios
        .iter()
        .filter(|d| d.recebida.is_some() && d.visualizada.is_none())
        .map(|d| (d.nome.clone(), d.recebida))
        .collect();
    let aguardando: Vec<_> = destinatarios
        .iter()
        .filter(|d| d.recebida.is_none())
        .map(|d| (d.nome.clone(), None))
        .collect();
    [
        (SecaoStatus::VisualizadaPor, visualizada),
        (SecaoStatus::RecebidaPor, recebida),
        (SecaoStatus::Aguardando, aguardando),
    ]
    .into_iter()
    .filter(|(_, itens)| !itens.is_empty())
    .collect()
}

/// O horário no detalhe, no `fuso` (W `quando`; K `horaDoStatus`): hoje, só a hora ("12:00");
/// outro dia, o dia e o mês ("07/10 12:00").
pub fn hora_do_status(em: OffsetDateTime, agora: OffsetDateTime, fuso: UtcOffset) -> String {
    let local = em.to_offset(fuso);
    let hora = format!("{:02}:{:02}", local.hour(), local.minute());
    if local.date() == agora.to_offset(fuso).date() {
        hora
    } else {
        format!("{:02}/{:02} {hora}", local.day(), u8::from(local.month()))
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;
    use crate::mensagem::{Conteudo, StatusTranscricao};

    const AGORA: OffsetDateTime = datetime!(2026-10-06 15:00 UTC);

    fn conteudo(tipo: TipoConteudo) -> Conteudo {
        Conteudo {
            id: Some(1),
            ordem: 1,
            tipo,
            conteudo: "Oi".into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(tipo: TipoConteudo, excluida_em: Option<OffsetDateTime>) -> Mensagem {
        Mensagem {
            id: 1,
            remetente_id: 7,
            remetente: "Ana".into(),
            conversa_id: 42,
            inserida: AGORA,
            visivel_em: None,
            excluida_em,
            referencia: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            conteudos: vec![conteudo(tipo)],
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    fn destinatario(
        usuario_id: i64,
        nome: &str,
        recebida: Option<OffsetDateTime>,
        visualizada: Option<OffsetDateTime>,
    ) -> StatusDestinatario {
        StatusDestinatario {
            usuario_id,
            nome: nome.into(),
            recebida,
            visualizada,
            reproduzida: None,
        }
    }

    #[test]
    fn direta_etapas_com_ouvida_so_no_audio_e_oculta_so_se_ocultada() {
        let recebida = datetime!(2026-10-06 15:01 UTC);
        let destino = [destinatario(2, "Bia", Some(recebida), None)];
        assert_eq!(
            etapas_da_direta(&mensagem(TipoConteudo::Texto, None), &destino),
            [
                (EtapaEntrega::Enviada, Some(AGORA)),
                (EtapaEntrega::Recebida, Some(recebida)),
                (EtapaEntrega::Visualizada, None),
            ]
        );
        let oculta = datetime!(2026-10-06 15:02 UTC);
        let etapas: Vec<_> = etapas_da_direta(&mensagem(TipoConteudo::GravacaoAudio, Some(oculta)), &[])
            .into_iter()
            .map(|(etapa, _)| etapa)
            .collect();
        assert_eq!(
            etapas,
            [
                EtapaEntrega::Enviada,
                EtapaEntrega::Recebida,
                EtapaEntrega::Visualizada,
                EtapaEntrega::Ouvida,
                EtapaEntrega::Oculta,
            ]
        );
    }

    #[test]
    fn direta_a_agendada_conta_de_quando_saiu() {
        let saiu = datetime!(2026-10-06 18:00 UTC);
        let agendada = Mensagem {
            visivel_em: Some(saiu),
            ..mensagem(TipoConteudo::Texto, None)
        };
        assert_eq!(etapas_da_direta(&agendada, &[])[0], (EtapaEntrega::Enviada, Some(saiu)));
    }

    #[test]
    fn grupo_visualizada_so_recebida_e_aguardando_sem_secoes_vazias() {
        let t = datetime!(2026-10-06 15:00:30 UTC);
        let secoes = secoes_do_grupo(&[
            destinatario(2, "Bia", Some(t), Some(t)),
            destinatario(3, "Caio", None, None),
            destinatario(4, "Davi", None, None),
        ]);
        assert_eq!(
            secoes,
            [
                (SecaoStatus::VisualizadaPor, vec![("Bia".to_owned(), Some(t))]),
                (
                    SecaoStatus::Aguardando,
                    vec![("Caio".to_owned(), None), ("Davi".to_owned(), None)]
                ),
            ]
        );
        let so_recebeu = secoes_do_grupo(&[destinatario(5, "Eva", Some(t), None)]);
        assert_eq!(
            so_recebeu,
            [(SecaoStatus::RecebidaPor, vec![("Eva".to_owned(), Some(t))])]
        );
        assert!(secoes_do_grupo(&[]).is_empty());
    }

    #[test]
    fn hora_do_status_hoje_so_a_hora_e_outro_dia_com_a_data() {
        let brasilia = offset!(-3);
        assert_eq!(hora_do_status(AGORA, AGORA, brasilia), "12:00");
        assert_eq!(
            hora_do_status(datetime!(2026-10-07 15:00 UTC), AGORA, brasilia),
            "07/10 12:00"
        );
        // A meia-noite do fuso decide o dia, e não a do UTC.
        assert_eq!(
            hora_do_status(datetime!(2026-10-07 02:00 UTC), AGORA, brasilia),
            "23:00"
        );
    }
}

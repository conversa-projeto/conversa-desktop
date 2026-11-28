//! Quem aparece onde na janela da chamada (TODO 6.18 e 6.28; CHA-12, CHA-25; W `CallWindow.vue`):
//! a grade, o destaque (um grande e os outros na faixa) e a tela única (só um, com as setas), e os
//! convidados fora da chamada ("Chamando..." e "Não atendeu" com o "Chamar de novo"), que só a
//! grade mostra, como o web.
//!
//! A regra fica aqui, sem tela: a janela só copia o modelo do quadro para cada [`Quadro`]. Quem
//! está **na chamada** é, até a mídia dizer quem está conectado, quem entrou para o servidor
//! (`Entrou` nos dados); com a mídia ligada, a lista dos conectados dela entra no lugar (o
//! `call.peers` do web), sem mudar o resto. O quadro mostra o nome (e a inicial no avatar) no
//! lugar do vídeo enquanto o vídeo não chega da mídia.

use std::collections::BTreeSet;

use conversa_modelo::chamada::StatusParticipante;

use crate::estado::{EstadoChamada, ModoExibicao, convidados_aguardando};

/// O que o quadro de uma pessoa mostra além do nome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SituacaoDoQuadro {
    /// Na chamada (o vídeo, quando houver; até lá, a inicial).
    NaChamada,
    /// Convidado tocando: "Chamando...".
    Chamando,
    /// Convidado que recusou ou deixou tocar sem nunca ter entrado: "Não atendeu" e o "Chamar de
    /// novo".
    NaoAtendeu,
}

/// Uma pessoa num quadro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quadro {
    pub usuario_id: i64,
    /// O nome dos dados (pode vir vazio; a tela põe o "(você)" no meu).
    pub nome: String,
    /// O meu quadro.
    pub eu: bool,
    pub situacao: SituacaoDoQuadro,
    /// Compartilhando a tela (o quadro mostra a tela, e o ponteiro vale nele).
    pub compartilhando_tela: bool,
}

/// A disposição dos quadros agora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disposicao {
    /// O modo em vigor: o pedido, ou a grade quando quem estava em destaque saiu.
    pub modo: ModoExibicao,
    /// O quadro grande (no destaque e na tela única); na grade, `None`.
    pub principal: Option<Quadro>,
    /// Na grade, todos (eu primeiro, os outros na ordem do servidor e os convidados no fim); no
    /// destaque, a faixa (todos menos o principal, sem os convidados); na tela única, nenhum.
    pub quadros: Vec<Quadro>,
    /// As setas "Participante anterior"/"Próximo participante" da tela única (mais de um na
    /// chamada).
    pub setas: bool,
}

/// Quem está na chamada além de mim, pelos dados (`Entrou`), sem repetir (o `PUT /chamada/usuario`
/// não confere a duplicidade, doc 01 §9).
pub fn conectados_pelos_dados(estado: &EstadoChamada, eu: i64) -> BTreeSet<i64> {
    estado
        .dados
        .as_ref()
        .map(|d| {
            d.participantes
                .iter()
                .filter(|p| p.usuario_id != eu && p.status == StatusParticipante::Entrou)
                .map(|p| p.usuario_id)
                .collect()
        })
        .unwrap_or_default()
}

/// Os quadros de quem está na chamada: eu primeiro e os `conectados` na ordem do servidor (os que
/// a mídia conhece e os dados ainda não trazem vêm no fim, sem nome).
fn na_chamada(estado: &EstadoChamada, eu: i64, meu_nome: &str, conectados: &BTreeSet<i64>) -> Vec<Quadro> {
    let participantes = estado
        .dados
        .as_ref()
        .map(|d| d.participantes.as_slice())
        .unwrap_or_default();
    let nome_nos_dados = |id: i64| {
        participantes
            .iter()
            .find(|p| p.usuario_id == id)
            .map(|p| p.nome.trim().to_owned())
            .filter(|nome| !nome.is_empty())
    };
    let quadro = |usuario_id: i64, nome: String, eu: bool| Quadro {
        usuario_id,
        nome,
        eu,
        situacao: SituacaoDoQuadro::NaChamada,
        compartilhando_tela: estado.telas.contains(&usuario_id),
    };
    let mut quadros = vec![quadro(
        eu,
        nome_nos_dados(eu).unwrap_or_else(|| meu_nome.trim().to_owned()),
        true,
    )];
    let mut vistos = BTreeSet::from([eu]);
    for p in participantes {
        if conectados.contains(&p.usuario_id) && vistos.insert(p.usuario_id) {
            quadros.push(quadro(p.usuario_id, p.nome.trim().to_owned(), false));
        }
    }
    for &id in conectados {
        if vistos.insert(id) {
            quadros.push(quadro(id, String::new(), false));
        }
    }
    quadros
}

/// Os convidados fora da chamada, sem repetir: tocando ("Chamando...") ou que não atenderam.
fn convidados(estado: &EstadoChamada, eu: i64, conectados: &BTreeSet<i64>) -> Vec<Quadro> {
    let mut vistos = BTreeSet::new();
    convidados_aguardando(estado.dados.as_ref(), eu, conectados)
        .into_iter()
        .filter(|p| vistos.insert(p.usuario_id))
        .map(|p| Quadro {
            usuario_id: p.usuario_id,
            nome: p.nome.trim().to_owned(),
            eu: false,
            situacao: if p.status == StatusParticipante::Pendente {
                SituacaoDoQuadro::Chamando
            } else {
                SituacaoDoQuadro::NaoAtendeu
            },
            compartilhando_tela: false,
        })
        .collect()
}

/// A disposição pelo estado: `eu` (sem o núcleo, 0), `meu_nome` para quando os dados ainda não me
/// trazem e os `conectados` (sem mim; até a mídia, o [`conectados_pelos_dados`]).
///
/// - **grade:** todos, e os convidados no fim;
/// - **destaque:** o escolhido grande (sem escolha, o primeiro outro; sozinho, eu) e os outros na
///   faixa. Se o escolhido saiu, volta à grade (o `videoDestaque = null` do web);
/// - **tela única:** só o escolhido. Se ele saiu (ou ainda não chegou: o "Apenas assistir" logo ao
///   atender), o primeiro outro; sem ninguém além de mim, a grade, até alguém chegar (o
///   `telaUnicaSolicitada` do web).
pub fn dispor(estado: &EstadoChamada, eu: i64, meu_nome: &str, conectados: &BTreeSet<i64>) -> Disposicao {
    let mut presentes = na_chamada(estado, eu, meu_nome, conectados);
    let grade = |presentes: Vec<Quadro>| {
        let mut quadros = presentes;
        quadros.extend(convidados(estado, eu, conectados));
        Disposicao {
            modo: ModoExibicao::Grade,
            principal: None,
            quadros,
            setas: false,
        }
    };
    let modo = estado.exibicao.modo;
    if modo == ModoExibicao::Grade {
        return grade(presentes);
    }
    let primeiro_outro = presentes.iter().position(|q| !q.eu);
    let escolhido = match estado.exibicao.destaque {
        Some(id) => match presentes.iter().position(|q| q.usuario_id == id) {
            Some(posicao) => Some(posicao),
            None if modo == ModoExibicao::Unica => primeiro_outro,
            None => None,
        },
        None => primeiro_outro.or(Some(0)),
    };
    let Some(posicao) = escolhido else {
        return grade(presentes);
    };
    let setas = modo == ModoExibicao::Unica && presentes.len() > 1;
    let principal = presentes.remove(posicao);
    let quadros = if modo == ModoExibicao::Destaque {
        presentes
    } else {
        Vec::new()
    };
    Disposicao {
        modo,
        principal: Some(principal),
        quadros,
        setas,
    }
}

/// A seta da tela única: quem vem `passo` depois (ou antes, negativo) de quem está no quadro, em
/// volta (eu primeiro, os outros na ordem). Sem ninguém na chamada além de mim, `None`.
pub fn vizinho(estado: &EstadoChamada, eu: i64, conectados: &BTreeSet<i64>, passo: i32) -> Option<i64> {
    let lista: Vec<i64> = na_chamada(estado, eu, "", conectados)
        .iter()
        .map(|q| q.usuario_id)
        .collect();
    if lista.len() < 2 {
        return None;
    }
    let atual = dispor(estado, eu, "", conectados)
        .principal
        .map_or(eu, |q| q.usuario_id);
    let indice = lista.iter().position(|&id| id == atual).unwrap_or(0);
    let total = i64::try_from(lista.len()).ok()?;
    let proximo = (i64::try_from(indice).ok()? + i64::from(passo)).rem_euclid(total);
    lista.get(usize::try_from(proximo).ok()?).copied()
}

/// As colunas da grade, como o `gridClass` do web: 1 sozinho; 2 lado a lado a partir de 768 de
/// largura (o `md`); até 4, 2; até 6, 3 a partir de 768; mais, 4 a partir de 1024 (o `lg`).
pub fn colunas_da_grade(total: usize, largura: f32) -> u32 {
    let media = largura >= 768.0;
    let grande = largura >= 1024.0;
    match total {
        0 | 1 => 1,
        2 => {
            if media {
                2
            } else {
                1
            }
        }
        3 | 4 => 2,
        5 | 6 => {
            if media {
                3
            } else {
                2
            }
        }
        _ => {
            if grande {
                4
            } else if media {
                3
            } else {
                2
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, TipoChamada};

    use super::*;
    use crate::estado::{Exibicao, FaseChamada};

    const EU: i64 = 7;

    fn p(usuario_id: i64, nome: &str, status: StatusParticipante) -> ParticipanteChamada {
        ParticipanteChamada {
            usuario_id,
            nome: nome.into(),
            status,
            entrou_em: None,
            saiu_em: None,
            recusou_em: None,
        }
    }

    fn ativa(participantes: Vec<ParticipanteChamada>) -> EstadoChamada {
        EstadoChamada {
            fase: FaseChamada::Ativa,
            chamada_id: Some(20),
            tipo: TipoChamada::Video,
            dados: Some(Chamada {
                id: 20,
                tipo: TipoChamada::Video,
                status: StatusChamada::EmAndamento,
                criado_em: None,
                criado_por: Some(EU),
                iniciada: None,
                finalizada: None,
                conversa_chat_id: None,
                participantes,
            }),
            ..EstadoChamada::default()
        }
    }

    fn ids(quadros: &[Quadro]) -> Vec<i64> {
        quadros.iter().map(|q| q.usuario_id).collect()
    }

    fn dispor_pelos_dados(estado: &EstadoChamada) -> Disposicao {
        dispor(estado, EU, "Eu mesmo", &conectados_pelos_dados(estado, EU))
    }

    #[test]
    fn a_grade_tem_eu_primeiro_os_outros_na_ordem_e_os_convidados_no_fim() {
        let estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(9, "Carla", StatusParticipante::Pendente),
            p(8, "Bruno", StatusParticipante::Entrou),
            p(10, "Duda", StatusParticipante::Recusou),
            p(11, "Edu", StatusParticipante::Saiu),
            // A linha repetida do `PUT /chamada/usuario` não vira dois quadros.
            p(9, "Carla", StatusParticipante::Pendente),
        ]);

        let d = dispor_pelos_dados(&estado);

        assert_eq!(d.modo, ModoExibicao::Grade);
        assert_eq!(d.principal, None);
        assert_eq!(ids(&d.quadros), [EU, 8, 9, 10]);
        assert!(d.quadros[0].eu && d.quadros[0].nome == "Daniel");
        let situacoes: Vec<SituacaoDoQuadro> = d.quadros.iter().map(|q| q.situacao).collect();
        assert_eq!(
            situacoes,
            [
                SituacaoDoQuadro::NaChamada,
                SituacaoDoQuadro::NaChamada,
                SituacaoDoQuadro::Chamando,
                SituacaoDoQuadro::NaoAtendeu
            ]
        );
        assert!(!d.setas);
    }

    #[test]
    fn chamando_ainda_sem_ninguem_eu_e_os_convidados_tocando() {
        let mut estado = ativa(vec![p(8, "Bruno", StatusParticipante::Pendente)]);
        estado.fase = FaseChamada::Chamando;

        let d = dispor_pelos_dados(&estado);

        assert_eq!(ids(&d.quadros), [EU, 8]);
        assert_eq!(d.quadros[0].nome, "Eu mesmo", "sem mim nos dados, o meu nome da conta");
        assert_eq!(d.quadros[1].situacao, SituacaoDoQuadro::Chamando);
    }

    #[test]
    fn quem_entrou_saiu_e_recusou_o_chamar_de_novo_nao_e_convidado() {
        let mut voltou_e_recusou = p(10, "Duda", StatusParticipante::Recusou);
        voltou_e_recusou.entrou_em = Some(time::OffsetDateTime::UNIX_EPOCH);
        let estado = ativa(vec![p(EU, "Daniel", StatusParticipante::Entrou), voltou_e_recusou]);

        assert_eq!(ids(&dispor_pelos_dados(&estado).quadros), [EU]);
    }

    #[test]
    fn o_destaque_poe_o_escolhido_grande_e_os_outros_na_faixa_sem_os_convidados() {
        let mut estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(8, "Bruno", StatusParticipante::Entrou),
            p(9, "Carla", StatusParticipante::Entrou),
            p(10, "Duda", StatusParticipante::Pendente),
        ]);
        estado.exibicao = Exibicao::destaque(9);

        let d = dispor_pelos_dados(&estado);

        assert_eq!(d.modo, ModoExibicao::Destaque);
        assert_eq!(d.principal.map(|q| q.usuario_id), Some(9));
        assert_eq!(ids(&d.quadros), [EU, 8]);
        assert!(!d.setas);
    }

    #[test]
    fn o_destaque_sem_escolha_e_o_primeiro_outro_e_sozinho_sou_eu() {
        let mut estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(8, "Bruno", StatusParticipante::Entrou),
        ]);
        estado.exibicao = Exibicao {
            modo: ModoExibicao::Destaque,
            destaque: None,
        };
        assert_eq!(dispor_pelos_dados(&estado).principal.map(|q| q.usuario_id), Some(8));

        let mut sozinho = ativa(vec![p(EU, "Daniel", StatusParticipante::Entrou)]);
        sozinho.exibicao = estado.exibicao;
        let d = dispor_pelos_dados(&sozinho);
        assert_eq!(d.principal.map(|q| q.usuario_id), Some(EU));
        assert!(d.quadros.is_empty());
    }

    #[test]
    fn o_destaque_de_quem_saiu_volta_a_grade() {
        let mut estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(8, "Bruno", StatusParticipante::Saiu),
            p(9, "Carla", StatusParticipante::Entrou),
        ]);
        estado.exibicao = Exibicao::destaque(8);

        let d = dispor_pelos_dados(&estado);

        assert_eq!(d.modo, ModoExibicao::Grade);
        assert_eq!(ids(&d.quadros), [EU, 9]);
    }

    #[test]
    fn a_tela_unica_mostra_so_o_escolhido_com_as_setas() {
        let mut estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(8, "Bruno", StatusParticipante::Entrou),
            p(9, "Carla", StatusParticipante::Pendente),
        ]);
        estado.exibicao = Exibicao::unica(Some(8));

        let d = dispor_pelos_dados(&estado);

        assert_eq!(d.modo, ModoExibicao::Unica);
        assert_eq!(d.principal.map(|q| q.usuario_id), Some(8));
        assert!(d.quadros.is_empty());
        assert!(d.setas);
    }

    #[test]
    fn a_tela_unica_de_quem_ainda_nao_chegou_espera_na_grade_e_depois_vai_ao_primeiro_outro() {
        // "Apenas assistir" logo ao atender: quem ligou o vídeo ainda está conectando.
        let mut estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(8, "Bruno", StatusParticipante::Pendente),
        ]);
        estado.exibicao = Exibicao::unica(Some(8));
        assert_eq!(dispor_pelos_dados(&estado).modo, ModoExibicao::Grade);

        // Chega outro antes dele: o primeiro outro.
        let conectados = BTreeSet::from([9]);
        let d = dispor(&estado, EU, "", &conectados);
        assert_eq!(d.modo, ModoExibicao::Unica);
        assert_eq!(d.principal.map(|q| q.usuario_id), Some(9));
        assert!(d.setas);
    }

    #[test]
    fn as_setas_da_tela_unica_dao_a_volta() {
        let mut estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(8, "Bruno", StatusParticipante::Entrou),
            p(9, "Carla", StatusParticipante::Entrou),
        ]);
        estado.exibicao = Exibicao::unica(Some(9));
        let conectados = conectados_pelos_dados(&estado, EU);

        assert_eq!(vizinho(&estado, EU, &conectados, 1), Some(EU));
        assert_eq!(vizinho(&estado, EU, &conectados, -1), Some(8));
        estado.exibicao = Exibicao::unica(Some(EU));
        assert_eq!(vizinho(&estado, EU, &conectados, -1), Some(9));

        let sozinho = ativa(vec![p(EU, "Daniel", StatusParticipante::Entrou)]);
        assert_eq!(vizinho(&sozinho, EU, &BTreeSet::new(), 1), None);
    }

    #[test]
    fn quem_compartilha_a_tela_fica_marcado_no_quadro() {
        let mut estado = ativa(vec![
            p(EU, "Daniel", StatusParticipante::Entrou),
            p(8, "Bruno", StatusParticipante::Entrou),
        ]);
        estado.telas = BTreeSet::from([8]);

        let d = dispor_pelos_dados(&estado);

        assert!(!d.quadros[0].compartilhando_tela);
        assert!(d.quadros[1].compartilhando_tela);
    }

    #[test]
    fn a_midia_conhece_alguem_que_os_dados_ainda_nao_trazem() {
        let estado = ativa(vec![p(EU, "Daniel", StatusParticipante::Entrou)]);
        let d = dispor(&estado, EU, "", &BTreeSet::from([12]));
        assert_eq!(ids(&d.quadros), [EU, 12]);
        assert_eq!(d.quadros[1].nome, "");
    }

    #[test]
    fn as_colunas_seguem_o_web() {
        assert_eq!(colunas_da_grade(1, 420.0), 1);
        assert_eq!(colunas_da_grade(2, 420.0), 1);
        assert_eq!(colunas_da_grade(2, 800.0), 2);
        assert_eq!(colunas_da_grade(3, 420.0), 2);
        assert_eq!(colunas_da_grade(4, 1200.0), 2);
        assert_eq!(colunas_da_grade(5, 420.0), 2);
        assert_eq!(colunas_da_grade(6, 800.0), 3);
        assert_eq!(colunas_da_grade(7, 420.0), 2);
        assert_eq!(colunas_da_grade(7, 800.0), 3);
        assert_eq!(colunas_da_grade(9, 1100.0), 4);
    }
}

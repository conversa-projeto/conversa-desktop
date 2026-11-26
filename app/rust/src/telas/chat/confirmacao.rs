//! A confirmação de leitura embaixo da bolha (7.19, FC-521, MSG-21; W `MessageBubble.vue`; K
//! `ConfirmacaoNaBolha`): um chip antes das reações, na mesma linha delas (`lytReacoesOutro` e
//! `lytReacoesPropria`), do lado de quem mandou.
//!
//! - quem está na lista e ainda não confirmou vê "Confirmar leitura", com a caixa vazia: o clique
//!   confirma ([`ChatViewModel::confirmar_leitura`]), e a caixa só fica marcada quando o servidor
//!   responde (a mensagem relida);
//! - depois, "Leitura confirmada", com a caixa marcada e o destaque do chip de reação minha (W
//!   `reacao-reagiu`); o clique não faz nada;
//! - quem enviou, e quem não está na lista, vê o resumo: "Aguardando confirmação", "Confirmada por
//!   N de T" ou "Confirmada por N" (a recém-enviada ainda sem o total), sem clique;
//! - a dica do chip diz quem confirmou (o nome e a hora) e quem falta (W o painel ao passar o
//!   mouse; K `DetalheConfirmacao`). Aqui é a dica de texto do Aylis, sem as fotos;
//! - a oculta fica sem (W `!ehExcluida`).
//!
//! Os WS 8 (alguém confirmou) e 65 (pediram depois do envio) releem a mensagem
//! ([`conversa_dados::SyncManager`]), e o chip muda com a lista.
//!
//! [`ChatViewModel::confirmar_leitura`]: super::ChatViewModel::confirmar_leitura

use aylis::controls::VirtualList;
use aylis::core::Ui;
use conversa_modelo::confirmacao::{ChipDaConfirmacao, ResumoConfirmacao, chip_da_confirmacao, falta_confirmar};
use conversa_modelo::mensagem::{ConfirmacaoLeitura, Mensagem};
use conversa_modelo::reacoes::hora_da_reacao;
use time::OffsetDateTime;

use super::ligacao;
use crate::generated::{Button, ButtonStyle, FrmChatComponents};

/// O texto do chip (W `MessageBubble.vue` e `textoConfirmacoes`).
pub fn texto_do_chip(chip: ChipDaConfirmacao) -> String {
    match chip {
        ChipDaConfirmacao::Confirmar => aylis::tr("Confirmar leitura"),
        ChipDaConfirmacao::Confirmada => aylis::tr("Leitura confirmada"),
        ChipDaConfirmacao::Resumo(ResumoConfirmacao::Aguardando) => aylis::tr("Aguardando confirmação"),
        ChipDaConfirmacao::Resumo(ResumoConfirmacao::PorDe { quantos, total }) => {
            aylis::tr_with("Confirmada por {0} de {1}", &[&quantos, &total])
        }
        ChipDaConfirmacao::Resumo(ResumoConfirmacao::Por(quantos)) => aylis::tr_with("Confirmada por {0}", &[&quantos]),
    }
}

/// O ícone do chip: a caixa vazia, a caixa marcada (W a caixa desenhada) ou o círculo com o ✓ do
/// resumo (W `rounded-full bg-primary-600`).
pub fn icone_do_chip(chip: ChipDaConfirmacao) -> &'static str {
    match chip {
        ChipDaConfirmacao::Confirmar => "material:check_box_outline_blank",
        ChipDaConfirmacao::Confirmada => "material:check_box",
        ChipDaConfirmacao::Resumo(_) => "material:check_circle",
    }
}

/// O estilo do chip: o da reação minha depois de confirmar (W `reacao-reagiu`), senão o da reação
/// (W `reacao-normal`).
pub fn estilo_do_chip(chip: ChipDaConfirmacao) -> ButtonStyle {
    match chip {
        ChipDaConfirmacao::Confirmada => ButtonStyle::ReacaoReagiu,
        ChipDaConfirmacao::Confirmar | ChipDaConfirmacao::Resumo(_) => ButtonStyle::Reacao,
    }
}

/// A dica do chip: quem confirmou, uma linha cada (o nome e a hora, como a dica das reações:
/// [`hora_da_reacao`]), e "Falta confirmar" com quem falta (W o painel do chip). Vazia quando não
/// há nem um nem outro (W `v-if`). `hora` escreve a hora de cada confirmação no fuso da tela.
pub fn dica_do_chip(confirmacao: &ConfirmacaoLeitura, hora: impl Fn(OffsetDateTime) -> String) -> String {
    let mut linhas: Vec<String> = confirmacao
        .usuarios
        .iter()
        .map(|u| match u.confirmada_em {
            Some(em) => format!("{} · {}", u.nome, hora(em)),
            None => u.nome.clone(),
        })
        .collect();
    let falta = falta_confirmar(confirmacao);
    if !falta.is_empty() {
        linhas.push(aylis::tr("Falta confirmar"));
        linhas.extend(falta.into_iter().map(|d| d.nome.clone()));
    }
    linhas.join("\n")
}

/// A hora de uma confirmação, no fuso local (só a hora hoje; senão o dia e a hora).
fn hora_local(em: OffsetDateTime) -> String {
    let agora = OffsetDateTime::now_utc();
    let hoje = agora.to_offset(conversa_registro::fuso_local(agora)).date();
    hora_da_reacao(em, conversa_registro::fuso_local(em), hoje)
}

/// Os chips da confirmação no modelo da linha: o da mensagem de outra pessoa e o da minha.
fn chips(c: &FrmChatComponents) -> [(bool, Button); 2] {
    [(false, c.btnConfirmacaoOutro), (true, c.btnConfirmacaoPropria)]
}

/// Preenche o chip da linha `indice` com a confirmação de `mensagem` (o `on_bind` da lista, logo
/// depois das reações, que já mostram a linha dos chips quando há confirmação): só o do lado de
/// quem mandou, com o clique trocado a cada preenchimento (como os chips das reações).
pub(crate) fn preencher(ui: &mut Ui, c: &FrmChatComponents, indice: usize, mensagem: &Mensagem, eu: i64) {
    let lista = c.lstMensagens.id;
    let form = c.form.id;
    let minha = mensagem.remetente_id == eu;
    let confirmacao = mensagem.confirmacao.as_ref().filter(|_| !mensagem.oculta());
    for (propria, modelo) in chips(c) {
        let Some(chip) = VirtualList::part(ui, lista, indice, modelo.id).map(|id| Button { id }) else {
            continue;
        };
        let Some(confirmacao) = confirmacao.filter(|_| propria == minha) else {
            chip.set_visible(ui, false);
            continue;
        };
        let estado = chip_da_confirmacao(confirmacao);
        let texto = texto_do_chip(estado);
        chip.set_text(ui, texto.as_str());
        chip.set_accessible_name(ui, texto);
        chip.set_icon(ui, icone_do_chip(estado));
        chip.set_style(ui, estilo_do_chip(estado));
        chip.set_hint(ui, dica_do_chip(confirmacao, hora_local));
        chip.set_visible(ui, true);
        let mensagem_id = mensagem.id;
        ui.on(chip.id, "on_click", move |ui, _, _| {
            if estado == ChipDaConfirmacao::Confirmar {
                ligacao::com_o_vm(ui, form, move |vm| vm.confirmar_leitura(mensagem_id));
            }
        });
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::mensagem::{ConfirmacaoUsuario, DestinatarioConfirmacao};
    use time::macros::datetime;

    use super::*;

    fn confirmacao(confirmaram: &[(i64, &str)], destinatarios: &[(i64, &str)]) -> ConfirmacaoLeitura {
        ConfirmacaoLeitura {
            total: i32::try_from(destinatarios.len()).unwrap_or_default(),
            confirmou: false,
            pode_confirmar: false,
            destinatarios: destinatarios
                .iter()
                .map(|&(usuario_id, nome)| DestinatarioConfirmacao {
                    usuario_id,
                    nome: nome.into(),
                })
                .collect(),
            usuarios: confirmaram
                .iter()
                .map(|&(usuario_id, nome)| ConfirmacaoUsuario {
                    usuario_id,
                    nome: nome.into(),
                    avatar_url: None,
                    confirmada_em: Some(datetime!(2026-11-24 13:05 UTC)),
                })
                .collect(),
        }
    }

    #[test]
    fn os_textos_do_chip_sao_os_do_web() {
        assert_eq!(texto_do_chip(ChipDaConfirmacao::Confirmar), "Confirmar leitura");
        assert_eq!(texto_do_chip(ChipDaConfirmacao::Confirmada), "Leitura confirmada");
        assert_eq!(
            texto_do_chip(ChipDaConfirmacao::Resumo(ResumoConfirmacao::Aguardando)),
            "Aguardando confirmação"
        );
        assert_eq!(
            texto_do_chip(ChipDaConfirmacao::Resumo(ResumoConfirmacao::PorDe {
                quantos: 2,
                total: 3
            })),
            "Confirmada por 2 de 3"
        );
        assert_eq!(
            texto_do_chip(ChipDaConfirmacao::Resumo(ResumoConfirmacao::Por(1))),
            "Confirmada por 1"
        );
    }

    #[test]
    fn so_a_leitura_confirmada_tem_a_caixa_marcada_e_o_destaque() {
        assert_eq!(estilo_do_chip(ChipDaConfirmacao::Confirmada), ButtonStyle::ReacaoReagiu);
        assert_eq!(estilo_do_chip(ChipDaConfirmacao::Confirmar), ButtonStyle::Reacao);
        assert_eq!(
            estilo_do_chip(ChipDaConfirmacao::Resumo(ResumoConfirmacao::Aguardando)),
            ButtonStyle::Reacao
        );
        assert_ne!(
            icone_do_chip(ChipDaConfirmacao::Confirmar),
            icone_do_chip(ChipDaConfirmacao::Confirmada)
        );
    }

    #[test]
    fn a_dica_diz_quem_confirmou_com_a_hora_e_quem_falta() {
        let c = confirmacao(&[(8, "Bruno Lima")], &[(8, "Bruno Lima"), (9, "Carla"), (35, "Davi")]);
        assert_eq!(
            dica_do_chip(&c, |_| "13:05".into()),
            "Bruno Lima · 13:05\nFalta confirmar\nCarla\nDavi"
        );
        // Todos confirmaram: sem o "Falta confirmar".
        let todos = confirmacao(&[(8, "Bruno Lima")], &[(8, "Bruno Lima")]);
        assert_eq!(dica_do_chip(&todos, |_| "13:05".into()), "Bruno Lima · 13:05");
        // Ninguém na lista nem confirmou: sem dica.
        assert_eq!(dica_do_chip(&confirmacao(&[], &[]), |_| String::new()), "");
    }
}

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
//! O pedido no envio (7.19, ENV-24; W `MessageInput.vue`, o `data-confirmacao-pendente`, e
//! `stores/chat.ts`, o `pedirConfirmacao` e o `confirmacaoUsuarios`):
//! - **"+" › "Confirmar leitura"** aparece com a permissão `confirmacao`, fora da direta com bot
//!   (S27; o mesmo do "Pedir confirmação de leitura" do menu). Na direta, marca a próxima mensagem
//!   na hora; no grupo, abre antes o "Quem precisa confirmar"
//!   ([`super::quem_precisa_confirmar`]), com todos marcados, e o "Pronto" marca a próxima;
//! - **a faixa** acima do campo (`pnlConfirmando`): "A mensagem vai pedir confirmação de leitura",
//!   no grupo com "de todos", "de 1 pessoa" ou "de N pessoas" e o "Escolher" (a mesma janela, com
//!   a escolha de agora), e o × "Não pedir confirmação", que desfaz;
//! - **a próxima mensagem** que sai do chat (o texto e os arquivos do campo, a agendada, a gravação,
//!   a foto da câmera, a figurinha) leva o `pede_confirmacao` e, com a escolha (ou com bot no
//!   grupo), o `confirmacao_usuarios` sem os bots ([`pedido_ao_servidor`]), e a faixa sai. A
//!   otimista já mostra "Aguardando confirmação" ([`conversa_dados::EnvioMensagens::com_confirmacao`]).
//!
//! [`ChatViewModel::confirmar_leitura`]: super::ChatViewModel::confirmar_leitura

use std::collections::HashSet;

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa_dados::Nucleo;
use conversa_modelo::confirmacao::{
    ChipDaConfirmacao, PedidoDeConfirmacao, ResumoConfirmacao, chip_da_confirmacao, falta_confirmar,
    lista_de_confirmacao, membros_para_confirmar,
};
use conversa_modelo::conversa::{MembroConversa, ids_dos_bots};
use conversa_modelo::mensagem::{ConfirmacaoLeitura, Mensagem};
use conversa_modelo::reacoes::hora_da_reacao;
use time::OffsetDateTime;

use super::{ChatViewModel, ligacao, quem_precisa_confirmar};
use crate::generated::{Button, ButtonStyle, FrmChatComponents};

/// O pedido guardado para a próxima mensagem (7.19): se a conversa é um grupo e, nele, a escolha
/// do "Quem precisa confirmar" (`None`: todos).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfirmacaoNoCampo {
    pub(crate) grupo: bool,
    pub(crate) escolha: Option<Vec<i64>>,
}

/// O que a faixa do campo mostra (7.19): no grupo, quantos foram escolhidos (`None`: todos).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaixaDaConfirmacao {
    pub grupo: bool,
    pub escolhidos: Option<usize>,
}

impl FaixaDaConfirmacao {
    pub(crate) fn da(pedido: &ConfirmacaoNoCampo) -> Self {
        Self {
            grupo: pedido.grupo,
            escolhidos: pedido.escolha.as_ref().map(Vec::len),
        }
    }
}

/// O texto da faixa (W o `data-confirmacao-pendente`): "A mensagem vai pedir confirmação de
/// leitura" e, no grupo, "de todos", "de 1 pessoa" ou "de N pessoas".
pub fn texto_da_faixa(faixa: &FaixaDaConfirmacao) -> String {
    if !faixa.grupo {
        return aylis::tr("A mensagem vai pedir confirmação de leitura");
    }
    match faixa.escolhidos {
        None => aylis::tr("A mensagem vai pedir confirmação de leitura de todos"),
        Some(1) => aylis::tr("A mensagem vai pedir confirmação de leitura de 1 pessoa"),
        Some(n) => aylis::tr_with("A mensagem vai pedir confirmação de leitura de {0} pessoas", &[&n]),
    }
}

/// A lista que vai ao servidor com o `pedido` (CON-16, S27): na direta, sem lista (o servidor pede à
/// outra pessoa); no grupo, a escolha sem os bots, ou, com "todos", os outros `membros` sem os bots
/// quando há bot entre eles ([`lista_de_confirmacao`]). Os membros e os bots são os da hora do
/// envio.
pub(crate) fn pedido_ao_servidor(
    nucleo: &Nucleo,
    membros: Option<&[MembroConversa]>,
    pedido: ConfirmacaoNoCampo,
) -> PedidoDeConfirmacao {
    if !pedido.grupo {
        return PedidoDeConfirmacao { usuarios: None };
    }
    let eu = nucleo.usuario().borrow().unwrap_or_default();
    let outros: Vec<i64> = membros
        .unwrap_or_default()
        .iter()
        .map(|m| m.usuario_id)
        .filter(|&id| id != eu)
        .collect();
    PedidoDeConfirmacao {
        usuarios: lista_de_confirmacao(pedido.escolha.as_deref(), &outros, &bots(nucleo)),
    }
}

fn bots(nucleo: &Nucleo) -> HashSet<i64> {
    ids_dos_bots(&nucleo.contatos().map(|c| c.outros()).unwrap_or_default())
}

impl ChatViewModel {
    /// A próxima mensagem pode pedir a confirmação (7.19): a permissão `confirmacao`, fora da direta
    /// com bot (o mesmo do "Pedir confirmação de leitura" do menu, 7.26).
    pub fn pode_pedir_confirmacao_no_envio(&self) -> bool {
        self.estado.atual().acoes.pedir_confirmacao
    }

    /// A conversa é um grupo (o "Quem precisa confirmar" só existe nele).
    pub fn e_grupo(&self) -> bool {
        self.mensagens.atual().grupo
    }

    /// "+" › "Confirmar leitura" (na direta) e o "Pronto" do "Quem precisa confirmar" (no grupo;
    /// W `chat.confirmacaoUsuarios = usuarios; chat.pedirConfirmacao = true`): a próxima mensagem
    /// pede a confirmação, de todos (`escolha` `None`) ou dos escolhidos. Sem a permissão, nada.
    /// Devolve se a faixa está aberta.
    pub fn pedir_confirmacao_na_proxima(&self, escolha: Option<Vec<i64>>) -> bool {
        if !self.pode_pedir_confirmacao_no_envio() {
            return false;
        }
        let grupo = self.e_grupo();
        let pedido = ConfirmacaoNoCampo {
            grupo,
            escolha: escolha.filter(|_| grupo),
        };
        if self.controle.atual().confirmando.as_ref() != Some(&pedido) {
            self.controle.alterar(move |c| c.confirmando = Some(pedido));
        }
        true
    }

    /// O × "Não pedir confirmação" da faixa (W `chat.pedirConfirmacao = false`): a próxima mensagem
    /// volta a ir sem pedido.
    pub fn nao_pedir_confirmacao(&self) {
        if self.controle.atual().confirmando.is_some() {
            self.controle.alterar(|c| c.confirmando = None);
        }
    }

    /// O pedido guardado para a próxima mensagem: `None` sem a faixa; `Some(None)`, de todos;
    /// `Some(Some(ids))`, dos escolhidos.
    pub fn confirmacao_pendente(&self) -> Option<Option<Vec<i64>>> {
        self.controle.atual().confirmando.map(|p| p.escolha)
    }

    /// Quem aparece no "Quem precisa confirmar": os membros sem mim e sem os bots, pelo nome
    /// ([`membros_para_confirmar`]). Vazio enquanto os membros não chegam ("Carregando
    /// participantes").
    pub fn membros_para_confirmar(&self) -> Vec<MembroConversa> {
        let eu = self.mensagens.atual().eu;
        let membros = self.controle.atual().membros.unwrap_or_default();
        membros_para_confirmar(&membros, eu, &bots(&self.nucleo))
    }
}

/// O "+" › "Confirmar leitura" (7.19; W `pedirConfirmacao` do `MessageInput.vue`): na direta, a
/// faixa abre na hora e o foco vai ao campo `campo`; no grupo, o "Quem precisa confirmar" abre
/// antes (com a escolha de agora, se a faixa já está aberta), e o "Pronto" abre a faixa.
pub(crate) fn pelo_mais(ui: &mut Ui, vm: &ChatViewModel, chat: ComponentId, campo: ComponentId) {
    if !vm.pode_pedir_confirmacao_no_envio() {
        return;
    }
    if vm.e_grupo() {
        escolher_para_a_proxima(ui, vm, chat, campo);
        return;
    }
    if vm.pedir_confirmacao_na_proxima(None) {
        focar_depois(ui, campo);
    }
}

/// O "Escolher" da faixa (e o "+" no grupo): o "Quem precisa confirmar" com a escolha de agora
/// (W `inicial = chat.confirmacaoUsuarios`) e o "Pronto"; a escolha vai ao ViewModel do chat
/// `chat`. Fechar sem escolher deixa como estava.
pub(crate) fn escolher_para_a_proxima(ui: &mut Ui, vm: &ChatViewModel, chat: ComponentId, campo: ComponentId) {
    let anterior = vm.confirmacao_pendente().flatten();
    let membros = vm.membros_para_confirmar();
    let ao_escolher = move |ui: &mut Ui, escolha: Option<Vec<i64>>| {
        ligacao::com_o_vm(ui, chat, move |vm| {
            vm.pedir_confirmacao_na_proxima(escolha);
        });
        focar_depois(ui, campo);
    };
    let texto = aylis::tr("Pronto");
    ui.poster().post(move |ui| {
        if !ui.contains(chat) {
            return;
        }
        if let Err(erro) = quem_precisa_confirmar::abrir(ui, membros, anterior.as_deref(), &texto, ao_escolher) {
            tracing::warn!(%erro, "o \"Quem precisa confirmar\" não abriu");
        }
    });
}

/// O "Pedir confirmação de leitura" do menu da minha mensagem `mensagem_id` (7.26, ENV-27; W
/// `MessageList.pedirConfirmacao`): na direta, o pedido vai na hora; no grupo, o "Quem precisa
/// confirmar" abre antes, com todos marcados e o "Pedir confirmação", e o pedido vai com a escolha.
pub(crate) fn pedir_depois_do_envio(ui: &mut Ui, chat: ComponentId, mensagem_id: i64) {
    let poster = ui.poster();
    ligacao::com_o_vm(ui, chat, move |vm| {
        if !vm.e_grupo() {
            vm.pedir_confirmacao(mensagem_id);
            return;
        }
        let membros = vm.membros_para_confirmar();
        // Depois do clique: o menu fecha, e a janela modal abre fora do handler do form.
        poster.post(move |ui| {
            if !ui.contains(chat) {
                return;
            }
            let ao_escolher = move |ui: &mut Ui, escolha: Option<Vec<i64>>| {
                ligacao::com_o_vm(ui, chat, move |vm| vm.pedir_confirmacao_de(mensagem_id, escolha));
            };
            let texto = aylis::tr("Pedir confirmação");
            if let Err(erro) = quem_precisa_confirmar::abrir(ui, membros, None, &texto, ao_escolher) {
                tracing::warn!(%erro, "o \"Quem precisa confirmar\" não abriu");
            }
        });
    });
}

/// O foco no campo depois do clique (o menu que fecha, ou a janela, não o devolvem).
fn focar_depois(ui: &mut Ui, campo: ComponentId) {
    ui.poster().post(move |ui| {
        if ui.contains(campo) {
            ui.set_focus(campo);
        }
    });
}

/// A faixa da confirmação acima do campo (7.19; W `data-confirmacao-pendente`): à mostra com o
/// pedido, com o texto e, só no grupo, o "Escolher".
pub(crate) fn mostrar_a_faixa(ui: &mut Ui, c: &FrmChatComponents, faixa: Option<&FaixaDaConfirmacao>) {
    let Some(faixa) = faixa else {
        if c.pnlConfirmando.visible(ui) {
            c.pnlConfirmando.set_visible(ui, false);
        }
        return;
    };
    let texto = texto_da_faixa(faixa);
    if c.lblConfirmando.text(ui) != texto {
        c.lblConfirmando.set_text(ui, texto.as_str());
    }
    if c.btnEscolherConfirmacao.visible(ui) != faixa.grupo {
        c.btnEscolherConfirmacao.set_visible(ui, faixa.grupo);
    }
    if !c.pnlConfirmando.visible(ui) {
        c.pnlConfirmando.set_visible(ui, true);
    }
}

/// A faixa da confirmação à mostra agora (para os testes).
pub fn faixa_a_mostra(ui: &Ui, c: &FrmChatComponents) -> bool {
    c.pnlConfirmando.visible(ui)
}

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

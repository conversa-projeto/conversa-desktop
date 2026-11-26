//! As reações embaixo da bolha (7.3, FC-501, ENV-17; W `MessageBubble.vue`; K `ChipsDeReacao`):
//!
//! - até [`REACOES_A_MOSTRA`] chips, com o emoji e quantas pessoas reagiram, destacados quando eu
//!   reagi (W `reacao-reagiu`); o clique põe ou tira a minha ([`ChatViewModel::reagir`]);
//! - o "+N" com o resto ("Mais N reações"): o clique abre a lista delas, com quem reagiu, e o
//!   clique numa delas põe ou tira a minha (o `popMaisReacoes`, um dos menus da mensagem:
//!   [`acoes::abrir_mais_reacoes`]). O web abre a lista com o mouse em cima; aqui, a lista tem
//!   botões e fica aberta até o clique fora;
//! - com o mouse sobre um chip, a dica de quem reagiu (W o *tooltip* do chip): a foto (ou a
//!   inicial), o nome e a hora ([`hora_da_reacao`]). Ela é um painel do form por cima das
//!   mensagens (`pnlQuemReagiu`), que não recebe o mouse: a dica do Aylis é só texto, e o `Popover`
//!   toma o foco;
//! - na minha, os chips ficam à direita, alinhados com a bolha (W `mr-[19px]`); na de outra
//!   pessoa, à esquerda;
//! - a oculta não mostra os chips (3.6; W `!ehExcluida`; K `if (!mensagem.oculta)`).
//!
//! O mouse que entra e sai dos chips chega pelo `EventInterceptor` do chat (os eventos do Aylis
//! não sobem aos pais; IR-72), e a dica vai para o chip sob o mouse uma vez por volta da tela
//! ([`agendar_a_dica`]), como o botão de ações (7.2).
//!
//! [`ChatViewModel::reagir`]: super::ChatViewModel::reagir

use std::collections::{HashMap, HashSet};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Image, RectF, Ui};
use conversa_dados::LADO_DO_AVATAR;
use conversa_modelo::mensagem::{Mensagem, Reacao, UsuarioReacao};
use conversa_modelo::reacoes::{REACOES_A_MOSTRA, dividir_reacoes, hora_da_reacao};
use time::OffsetDateTime;

use super::{acoes, ligacao, miniaturas};
use crate::componentes::avatar;
use crate::generated::{Button, ButtonStyle, FlowLayout, FrmChat, FrmChatComponents, Label, Layout};
use crate::telas::chat::midia::OrigemDoAnexo;
use crate::telas::dados_do_grupo::identificador_da_imagem;

/// As linhas da dica de quem reagiu; com mais gente, a última diz quantos faltam ("+N").
pub const LINHAS_DA_DICA: usize = 12;
/// A altura de uma linha da dica (o `item_height` do `lstQuemReagiu`).
const LINHA_DA_DICA: f32 = 24.0;
/// O vão entre o chip e a dica (W `mb-1.5`).
const VAO_DA_DICA: f32 = 6.0;
/// A distância mínima da dica até a borda das mensagens.
const MARGEM_DA_DICA: f32 = 4.0;

/// O texto do chip: o emoji e quantas pessoas reagiram com ele (W `{{ reacao.emoji }} {{
/// reacao.quantidade }}`).
pub fn texto_do_chip(reacao: &Reacao) -> String {
    format!("{} {}", reacao.emoji, reacao.quantidade)
}

/// O estilo do chip: destacado quando eu reagi (W `reacao-reagiu` e `reacao-normal`); o "+N" se
/// destaca quando eu reagi com algum dos dele.
pub fn estilo_do_chip(reagiu: bool) -> ButtonStyle {
    if reagiu {
        ButtonStyle::ReacaoReagiu
    } else {
        ButtonStyle::Reacao
    }
}

/// Os nomes de quem reagiu, juntos (W `reacao.usuarios.map((u) => u.nome).join(', ')`).
pub fn nomes_de_quem_reagiu(reacao: &Reacao) -> String {
    reacao
        .usuarios
        .iter()
        .map(|u| u.nome.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// As linhas da dica para `quantos` que reagiram: até [`LINHAS_DA_DICA`]; com mais gente, a última
/// é o "+N" dos que faltam (`Some(N)`).
pub fn linhas_da_dica(quantos: usize) -> (usize, Option<usize>) {
    if quantos <= LINHAS_DA_DICA {
        (quantos, None)
    } else {
        (LINHAS_DA_DICA, Some(quantos - (LINHAS_DA_DICA - 1)))
    }
}

/// Onde a dica de `largura` × `altura` fica para o chip `chip`, dentro de `area` (as mensagens):
/// centrada no chip e acima dele; embaixo, se não couber (W `bottom-full left-1/2
/// -translate-x-1/2`).
pub fn lugar_da_dica(chip: RectF, (largura, altura): (f32, f32), area: RectF) -> (f32, f32) {
    let acima = chip.y - VAO_DA_DICA - altura;
    let y = if acima >= area.y + MARGEM_DA_DICA {
        acima
    } else {
        chip.bottom() + VAO_DA_DICA
    };
    let x = (chip.x + chip.width / 2.0 - largura / 2.0)
        .min(area.right() - largura - MARGEM_DA_DICA)
        .max(area.x + MARGEM_DA_DICA);
    (x, y)
}

/// Os chips de um lado da linha, no modelo: o `FlowLayout`, os chips e o "+N".
struct ChipsDoLado {
    linha: ComponentId,
    chips: [ComponentId; REACOES_A_MOSTRA],
    mais: ComponentId,
}

fn chips_do_outro(c: &FrmChatComponents) -> ChipsDoLado {
    ChipsDoLado {
        linha: c.lytReacoesOutro.id,
        chips: [
            c.btnReacaoOutro0.id,
            c.btnReacaoOutro1.id,
            c.btnReacaoOutro2.id,
            c.btnReacaoOutro3.id,
            c.btnReacaoOutro4.id,
        ],
        mais: c.btnMaisReacoesOutro.id,
    }
}

fn chips_da_propria(c: &FrmChatComponents) -> ChipsDoLado {
    ChipsDoLado {
        linha: c.lytReacoesPropria.id,
        chips: [
            c.btnReacaoPropria0.id,
            c.btnReacaoPropria1.id,
            c.btnReacaoPropria2.id,
            c.btnReacaoPropria3.id,
            c.btnReacaoPropria4.id,
        ],
        mais: c.btnMaisReacoesPropria.id,
    }
}

/// O chat acaba de ser criado: o avatar do app no modelo da linha da dica (a IDE não conhece a
/// classe), antes de a lista fazer as cópias. O fundo dele é o claro da primária (W
/// `bg-primary-100`).
pub(crate) fn ligar(ui: &mut Ui, c: &FrmChatComponents) -> Result<(), aylis::Error> {
    let id = ui.create(avatar::CLASSE, Some(c.lytAvatarQuemReagiu.id))?;
    if let Some(base) = ui.control_mut(id) {
        base.set_align(aylis::core::Align::Client);
        base.set_hit_test(false);
    }
    ui.set_prop(id, "fill", "item_selecionado")?;
    Ok(())
}

/// Preenche os chips da linha `indice` com as reações de `mensagem` (o `on_bind` da lista): os do
/// lado de quem mandou, com o clique de cada um (troca a cada preenchimento, com a linha).
pub(crate) fn preencher(ui: &mut Ui, c: &FrmChatComponents, indice: usize, mensagem: &Mensagem, eu: i64) {
    let lista = c.lstMensagens.id;
    let form = c.form.id;
    let minha = mensagem.remetente_id == eu;
    // A confirmação de leitura (7.19) fica na mesma linha, antes das reações ([`super::confirmacao`]).
    let com_chips = !mensagem.oculta() && (!mensagem.reacoes.is_empty() || mensagem.confirmacao.is_some());
    let (a_mostra, extras) = dividir_reacoes(&mensagem.reacoes);
    for (propria, lado) in [(false, chips_do_outro(c)), (true, chips_da_propria(c))] {
        let Some(linha) = VirtualList::part(ui, lista, indice, lado.linha) else {
            continue;
        };
        let visivel = com_chips && propria == minha;
        FlowLayout { id: linha }.set_visible(ui, visivel);
        if !visivel {
            continue;
        }
        for (posicao, modelo) in lado.chips.into_iter().enumerate() {
            let Some(chip) = VirtualList::part(ui, lista, indice, modelo).map(|id| Button { id }) else {
                continue;
            };
            let Some(reacao) = a_mostra.get(posicao) else {
                chip.set_visible(ui, false);
                continue;
            };
            chip.set_text(ui, texto_do_chip(reacao));
            chip.set_style(ui, estilo_do_chip(reacao.reagiu));
            chip.set_visible(ui, true);
            let (mensagem_id, emoji) = (mensagem.id, reacao.emoji.clone());
            ui.on(chip.id, "on_click", move |ui, _, _| {
                let emoji = emoji.clone();
                ligacao::com_o_vm(ui, form, move |vm| vm.reagir(mensagem_id, emoji));
            });
        }
        let Some(mais) = VirtualList::part(ui, lista, indice, lado.mais).map(|id| Button { id }) else {
            continue;
        };
        mais.set_visible(ui, !extras.is_empty());
        if !extras.is_empty() {
            mais.set_text(ui, format!("+{}", extras.len()));
            mais.set_hint(ui, aylis::tr_with("Mais {0} reações", &[&extras.len()]));
            mais.set_style(ui, estilo_do_chip(extras.iter().any(|r| r.reagiu)));
            let mensagem_id = mensagem.id;
            ui.on(mais.id, "on_click", move |ui, botao, _| {
                acoes::abrir_mais_reacoes(ui, form, mensagem_id, botao);
            });
        }
    }
    agendar_a_dica(ui, form);
}

/// A dica aberta agora e o que ela mostra (no `Ui`: o `on_bind` da lista dela lê daqui).
#[derive(Default)]
struct DicaDeReacoes {
    /// O chat, a mensagem e o emoji da dica à mostra.
    aberta: Option<(ComponentId, i64, String)>,
    /// Quem reagiu, na ordem do servidor.
    usuarios: Vec<UsuarioReacao>,
    /// O acerto da dica já está na fila da tela.
    agendada: bool,
    /// As fotos de quem reagiu, pelo identificador (`None`: não abriu), e as que estão vindo.
    fotos: HashMap<String, Option<Vec<u8>>>,
    pedidas: HashSet<String>,
}

/// O mouse entrou ou saiu de uma peça do chat `form` (ou a linha foi preenchida): a dica vai para
/// o chip sob o mouse, ou sai, depois do evento (uma vez por volta da tela).
pub(crate) fn agendar_a_dica(ui: &mut Ui, form: ComponentId) {
    let estado = ui.extension::<DicaDeReacoes>();
    if std::mem::replace(&mut estado.agendada, true) {
        return;
    }
    ui.poster().post(move |ui| {
        ui.extension::<DicaDeReacoes>().agendada = false;
        if ui.contains(form) {
            acertar_a_dica(ui, form);
        }
    });
}

/// A reação do chip `peca` (uma cópia de um chip de uma linha do chat), se é um chip.
fn reacao_do_chip(ui: &Ui, c: &FrmChatComponents, frm: &FrmChat, peca: ComponentId) -> Option<(i64, Reacao)> {
    let lista = c.lstMensagens.id;
    let indice = VirtualList::index_of(ui, lista, peca)?;
    let mensagem = frm.data.mensagens.get(indice)?;
    let posicao = [chips_do_outro(c), chips_da_propria(c)].into_iter().find_map(|lado| {
        lado.chips
            .into_iter()
            .position(|modelo| VirtualList::part(ui, lista, indice, modelo) == Some(peca))
    })?;
    if mensagem.oculta() {
        return None;
    }
    let reacao = dividir_reacoes(&mensagem.reacoes).0.get(posicao)?.clone();
    Some((mensagem.id, reacao))
}

/// Mostra a dica do chip sob o mouse no chat `form` (ou a tira).
fn acertar_a_dica(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let sob_o_mouse = ui.hovered(ui.root_of(form)).and_then(|peca| {
        let frm = ui.form_instance::<FrmChat>(form)?;
        reacao_do_chip(ui, &c, frm, peca).map(|(id, reacao)| (peca, id, reacao))
    });
    // Com um menu da mensagem aberto, a dica não aparece por cima dele.
    let Some((chip, mensagem_id, reacao)) = sob_o_mouse.filter(|_| !acoes::algum_aberto(ui, &c)) else {
        esconder_a_dica(ui, &c);
        return;
    };
    if reacao.usuarios.is_empty() {
        esconder_a_dica(ui, &c);
        return;
    }
    let chave = (form, mensagem_id, reacao.emoji.clone());
    let estado = ui.extension::<DicaDeReacoes>();
    let mesma = estado.aberta.as_ref() == Some(&chave) && estado.usuarios == reacao.usuarios;
    estado.aberta = Some(chave);
    if !mesma {
        estado.usuarios = reacao.usuarios.clone();
        let (linhas, _) = linhas_da_dica(reacao.usuarios.len());
        c.lstQuemReagiu
            .set_item_count(ui, i64::try_from(linhas).unwrap_or(i64::MAX));
        VirtualList::refresh(ui, c.lstQuemReagiu.id);
        let folga = ui.control(c.pnlQuemReagiu.id).map_or(0.0, |cb| cb.padding().vertical());
        // A borda de 1 px em cima e embaixo.
        let altura = linhas as f32 * LINHA_DA_DICA + folga + 2.0;
        c.pnlQuemReagiu.set_height(ui, f64::from(altura));
    }
    let (Some(lugar_do_chip), Some(area)) = (ui.absolute_rect(chip), ui.absolute_rect(c.lytDicaReacoes.id)) else {
        return;
    };
    let tamanho = ui
        .control(c.pnlQuemReagiu.id)
        .map_or((0.0, 0.0), |cb| (cb.width(), cb.height()));
    let (x, y) = lugar_da_dica(lugar_do_chip, tamanho, area);
    c.pnlQuemReagiu.set_left(ui, f64::from(x - area.x));
    c.pnlQuemReagiu.set_top(ui, f64::from(y - area.y));
    c.pnlQuemReagiu.set_visible(ui, true);
}

/// Tira a dica de quem reagiu do chat `c` (o mouse saiu do chip, a roda, um menu).
pub(crate) fn esconder_a_dica(ui: &mut Ui, c: &FrmChatComponents) {
    let estado = ui.extension::<DicaDeReacoes>();
    if estado.aberta.as_ref().is_some_and(|(form, ..)| *form == c.form.id) {
        estado.aberta = None;
    }
    if c.pnlQuemReagiu.visible(ui) {
        c.pnlQuemReagiu.set_visible(ui, false);
    }
}

/// A dica de quem reagiu está à mostra no chat `c`: (a mensagem, o emoji).
pub fn dica_aberta(ui: &Ui, c: &FrmChatComponents) -> Option<(i64, String)> {
    let (form, mensagem_id, emoji) = ui.extension_ref::<DicaDeReacoes>()?.aberta.clone()?;
    (form == c.form.id && c.pnlQuemReagiu.visible(ui)).then_some((mensagem_id, emoji))
}

/// Preenche a linha `indice` da dica (o `on_bind` do `lstQuemReagiu`): a foto (ou a inicial), o
/// nome e a hora de quem reagiu; com mais gente que as linhas, a última é o "+N" dos que faltam.
pub(crate) fn preencher_quem_reagiu(ui: &mut Ui, c: &FrmChatComponents, indice: usize) {
    let lista = c.lstQuemReagiu.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(lugar_do_avatar), Some(nome), Some(hora)) = (
        parte(ui, c.lytAvatarQuemReagiu.id),
        parte(ui, c.lblNomeQuemReagiu.id),
        parte(ui, c.lblHoraQuemReagiu.id),
    ) else {
        return;
    };
    let Some(estado) = ui.extension_ref::<DicaDeReacoes>() else {
        return;
    };
    let (_, faltam) = linhas_da_dica(estado.usuarios.len());
    let ultima = faltam.filter(|_| indice == LINHAS_DA_DICA - 1);
    let usuario = estado.usuarios.get(indice).cloned();
    let foto = usuario
        .as_ref()
        .and_then(|u| u.avatar_url.as_ref())
        .and_then(identificador_da_imagem);
    let guardada = foto.as_ref().and_then(|id| estado.fotos.get(id).cloned().flatten());
    let (Some(usuario), None) = (usuario, ultima) else {
        // O "+N" dos que faltam, sem a foto nem a hora.
        Layout { id: lugar_do_avatar }.set_visible(ui, false);
        Label { id: nome }.set_text(ui, format!("+{}", ultima.unwrap_or_default()));
        Label { id: hora }.set_text(ui, "");
        return;
    };
    Layout { id: lugar_do_avatar }.set_visible(ui, true);
    Label { id: nome }.set_text(ui, usuario.nome.as_str());
    let texto_da_hora = usuario.reagido_em.map_or_else(String::new, |em| {
        let agora = OffsetDateTime::now_utc();
        let fuso = conversa_registro::fuso_local(em);
        let hoje = agora.to_offset(conversa_registro::fuso_local(agora)).date();
        hora_da_reacao(em, fuso, hoje)
    });
    Label { id: hora }.set_text(ui, texto_da_hora);
    if let Some(&id) = ui.children(lugar_do_avatar).first()
        && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
    {
        a.display_name = usuario.nome.clone();
        a.emoji = String::new();
        a.set_foto(guardada.map(Image::encoded));
    }
    if let Some(identificador) = foto {
        baixar_a_foto(ui, c.form.id, identificador);
    }
}

/// Baixa a foto `identificador` de quem reagiu (os downloads e o cache da 4.5), uma vez; quando
/// chega, a dica aberta se refaz com ela. A que não abre fica com a inicial.
fn baixar_a_foto(ui: &mut Ui, form: ComponentId, identificador: String) {
    let estado = ui.extension::<DicaDeReacoes>();
    if estado.fotos.contains_key(&identificador) || !estado.pedidas.insert(identificador.clone()) {
        return;
    }
    let origem = OrigemDoAnexo::Servidor(identificador.clone());
    miniaturas::carregar(ui, origem, LADO_DO_AVATAR, move |ui, pronta| {
        let estado = ui.extension::<DicaDeReacoes>();
        estado.pedidas.remove(&identificador);
        estado.fotos.insert(identificador, pronta.map(|p| p.bytes));
        if estado.aberta.as_ref().is_some_and(|(f, ..)| *f == form)
            && let Some(c) = FrmChat::components_of(ui, form)
        {
            VirtualList::refresh(ui, c.lstQuemReagiu.id);
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    fn reacao(emoji: &str, quantidade: i32, reagiu: bool, nomes: &[&str]) -> Reacao {
        Reacao {
            emoji: emoji.into(),
            quantidade,
            reagiu,
            usuarios: nomes
                .iter()
                .zip(1..)
                .map(|(nome, id)| UsuarioReacao {
                    usuario_id: id,
                    nome: (*nome).into(),
                    reagido_em: None,
                    avatar_url: None,
                })
                .collect(),
        }
    }

    #[test]
    fn o_chip_tem_o_emoji_e_a_quantidade_e_destaca_o_meu() {
        assert_eq!(texto_do_chip(&reacao("👍", 1, false, &["Bruno"])), "👍 1");
        assert_eq!(texto_do_chip(&reacao("😂", 3, true, &[])), "😂 3");
        assert_eq!(estilo_do_chip(true), ButtonStyle::ReacaoReagiu);
        assert_eq!(estilo_do_chip(false), ButtonStyle::Reacao);
    }

    #[test]
    fn os_nomes_de_quem_reagiu_vao_juntos_com_virgula() {
        assert_eq!(
            nomes_de_quem_reagiu(&reacao("🔥", 2, false, &["Ana Souza", "Bruno Lima"])),
            "Ana Souza, Bruno Lima"
        );
        assert_eq!(nomes_de_quem_reagiu(&reacao("🔥", 0, false, &[])), "");
    }

    #[test]
    fn a_dica_mostra_ate_12_e_a_ultima_diz_quantos_faltam() {
        assert_eq!(linhas_da_dica(1), (1, None));
        assert_eq!(linhas_da_dica(12), (12, None));
        // 13 pessoas: 11 nomes e o "+2".
        assert_eq!(linhas_da_dica(13), (12, Some(2)));
        assert_eq!(linhas_da_dica(40), (12, Some(29)));
    }

    #[test]
    fn a_dica_fica_centrada_acima_do_chip_e_embaixo_sem_espaco() {
        let area = RectF::new(0.0, 0.0, 600.0, 400.0);
        let chip = RectF::new(100.0, 200.0, 40.0, 22.0);
        assert_eq!(lugar_da_dica(chip, (200.0, 60.0), area), (20.0, 134.0));
        // No alto das mensagens: embaixo do chip.
        let no_alto = RectF::new(100.0, 20.0, 40.0, 22.0);
        assert_eq!(lugar_da_dica(no_alto, (200.0, 60.0), area).1, 48.0);
        // Perto das bordas: não sai das mensagens.
        let na_esquerda = RectF::new(0.0, 200.0, 40.0, 22.0);
        assert_eq!(lugar_da_dica(na_esquerda, (200.0, 60.0), area).0, MARGEM_DA_DICA);
        let na_direita = RectF::new(580.0, 200.0, 20.0, 22.0);
        assert_eq!(
            lugar_da_dica(na_direita, (200.0, 60.0), area).0,
            600.0 - 200.0 - MARGEM_DA_DICA
        );
    }
}

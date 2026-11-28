//! As figurinhas no chat (TODO 7.13, FC-509, ENV-04; W `BolhaFigurinha.vue`, `FigurinhaLottie.vue`
//! e a aba "Figurinhas" do `EmojiPicker.vue`; K `feature/chat` `Figurinhas.kt`):
//!
//! - **a bolha:** a figurinha sozinha (o conteúdo tipo 7 `pacote/nome`, sem citação: o
//!   `TipoExibicao::Figurinha` da 3.5) aparece animada, em 160 px, sem fundo, com a hora embaixo
//!   numa pílula da cor da bolha do lado (o `MensagemStatus` com a variante `emoji`, como a bolha
//!   só de emojis). A desconhecida (um pacote antigo, um nome de outra versão) mostra o quadro
//!   "Figurinha", como o web;
//! - **o seletor:** o "+" › "Figurinha" abre a janela `frmFigurinhas` com as 55 do Noto em grade e o
//!   crédito da licença (S5); o clique (ou o Enter) manda na hora, sozinha, como o web com o campo
//!   vazio e o Kotlin (`ChatViewModel::enviar_figurinha`);
//! - **"parado não gasta":** o `Lottie` só pede quadro novo enquanto é desenhado, e as duas listas
//!   (`VirtualList`) só têm as linhas à vista: a figurinha que sai da tela para (o
//!   `IntersectionObserver` do web). Com "reduzir animações" do Windows (o contorno da IR-104, no
//!   `conversa-sistema`), ela fica parada no meio da animação, como o web e o Kotlin.

use aylis::controls::{AppLink, VirtualList};
use aylis::prelude::*;
use conversa_modelo::figurinhas::{
    PACOTE_NOTO, caminho_da_figurinha, figurinha, figurinhas_do_seletor, nome_da_figurinha,
};
use conversa_modelo::mensagem::{Mensagem, TipoConteudo};
use conversa_modelo::permissoes::codigo;

use super::ligacao::{self, folga_horizontal, largura_do_rotulo};
use crate::generated::{FrmChatComponents, FrmFigurinhas, Label, Lottie, Panel};
use crate::telas;

/// O identificador da figurinha da mensagem: o conteúdo do primeiro tipo 7 (a bolha só existe para
/// a figurinha sozinha). Sem ele, vazio (o quadro "Figurinha").
pub fn figurinha_da_mensagem(mensagem: &Mensagem) -> &str {
    mensagem
        .conteudos
        .iter()
        .find(|c| c.tipo == TipoConteudo::Figurinha)
        .map_or("", |c| c.conteudo.trim())
}

/// Como a figurinha `id` aparece num `Lottie`: o arquivo da animação, tocando ou parada (e onde),
/// e o nome (a dica e o nome acessível). `None`: a desconhecida, com o quadro "Figurinha".
#[derive(Debug, Clone, PartialEq)]
pub struct FigurinhaAMostra {
    pub source: String,
    pub nome: &'static str,
    pub tocando: bool,
    /// Os segundos onde a parada fica (o meio da animação); 0 tocando.
    pub posicao: f32,
}

/// A figurinha `id` como ela aparece, com `reduzidas` (o "reduzir animações" do sistema).
pub fn a_mostrar(id: &str, reduzidas: bool) -> Option<FigurinhaAMostra> {
    let f = figurinha(id)?;
    Some(FigurinhaAMostra {
        source: caminho_da_figurinha(id)?,
        nome: f.nome,
        tocando: !reduzidas,
        posicao: if reduzidas { f.meio_da_animacao() } else { 0.0 },
    })
}

/// Põe a figurinha no `lottie`: a animação, o nome e o tocar ou parar. Devolve se ela é conhecida
/// (a desconhecida fica sem animação, e quem chama mostra o quadro "Figurinha").
pub(crate) fn mostrar_no_lottie(ui: &mut Ui, lottie: Lottie, id: &str) -> bool {
    match a_mostrar(id, conversa_sistema::animacoes::animacoes_reduzidas()) {
        Some(a) => {
            lottie.set_source(ui, a.source);
            lottie.set_playing(ui, a.tocando);
            lottie.set_position(ui, f64::from(a.posicao));
            lottie.set_hint(ui, a.nome);
            lottie.set_accessible_name(ui, a.nome);
            lottie.set_visible(ui, true);
            true
        }
        None => {
            lottie.set_source(ui, "");
            lottie.set_playing(ui, false);
            lottie.set_visible(ui, false);
            false
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A bolha
// ---------------------------------------------------------------------------------------------

/// As peças da bolha da figurinha de um lado, na linha de um item da `lstMensagens`.
pub(crate) struct PecasDaFigurinha {
    lottie: Lottie,
    /// O quadro "Figurinha" da desconhecida.
    falha: Panel,
    /// A pílula atrás da hora, da cor da bolha do lado.
    pilula: Panel,
    hora: Label,
}

impl PecasDaFigurinha {
    pub(crate) fn da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Option<Self> {
        let lista = c.lstMensagens.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        let modelos = if minha {
            [
                c.lotFigurinhaPropria.id,
                c.pnlFalhaFigurinhaPropria.id,
                c.pnlHoraFigurinhaPropria.id,
                c.lblHoraFigurinhaPropria.id,
            ]
        } else {
            [
                c.lotFigurinhaOutro.id,
                c.pnlFalhaFigurinhaOutro.id,
                c.pnlHoraFigurinhaOutro.id,
                c.lblHoraFigurinhaOutro.id,
            ]
        };
        let [lottie, falha, pilula, hora] = modelos.map(parte);
        Some(Self {
            lottie: Lottie { id: lottie? },
            falha: Panel { id: falha? },
            pilula: Panel { id: pilula? },
            hora: Label { id: hora? },
        })
    }
}

/// A bolha da figurinha (W `BolhaFigurinha.vue`): a animação em 160 px, ou o quadro "Figurinha", e
/// a hora embaixo, na pílula da largura dela. Devolve a largura do conteúdo (a da figurinha).
pub(crate) fn preencher_a_bolha(ui: &mut Ui, p: &PecasDaFigurinha, mensagem: &Mensagem, hora: &str) -> f32 {
    let conhecida = mostrar_no_lottie(ui, p.lottie, figurinha_da_mensagem(mensagem));
    // A cópia da linha da `lstMensagens` perde a largura do `Lottie` (fica nos 96 do padrão, com a
    // altura certa; IR-123): o tamanho vai a cada preenchimento.
    let lado = f64::from(conversa_modelo::figurinhas::TAMANHO_NA_BOLHA);
    p.lottie.set_width(ui, lado);
    p.lottie.set_height(ui, lado);
    p.falha.set_visible(ui, !conhecida);
    p.hora.set_text(ui, hora);
    let pilula = largura_do_rotulo(ui, p.hora) + folga_horizontal(ui, p.pilula.id) + 2.0;
    p.pilula.set_width(ui, f64::from(pilula.ceil()));
    conversa_modelo::figurinhas::TAMANHO_NA_BOLHA
}

// ---------------------------------------------------------------------------------------------
// O seletor
// ---------------------------------------------------------------------------------------------

/// O campo do chat `chat` tem texto ou alguma peça.
fn algo_no_campo(ui: &Ui, chat: ComponentId) -> bool {
    crate::generated::FrmChat::components_of(ui, chat)
        .is_some_and(|c| super::pecas::tem_pecas(ui, chat) || !ligacao::texto_sem_pecas(ui, &c).trim().is_empty())
}

/// Se o "+" mostra o "Figurinha": com a permissão de uso `figurinha` (W `podeFigurinha`).
pub fn pode_mandar(ui: &Ui) -> bool {
    telas::nucleo(ui).is_some_and(|nucleo| nucleo.permissoes().de_uso().atual().pode(codigo::FIGURINHA))
}

/// A janela aberta agora, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<ComponentId>);

/// O seletor aberto (para os testes e para não abrir dois).
pub fn aberto(ui: &Ui) -> Option<crate::generated::FrmFigurinhasComponents> {
    let form = ui.extension_ref::<JanelaAberta>()?.0?;
    FrmFigurinhas::components_of(ui, form)
}

/// Fecha o seletor aberto sem mandar (o chat que o abriu fechou).
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        ui.set_modal_result(c.form.id, ModalResult::Cancel);
    }
}

/// Abre o seletor para o chat `chat`. `foco`: o que tinha o foco antes do menu; ele volta para lá
/// se a janela fecha sem escolher. A escolhida vai pelo ViewModel do chat, no fechar.
pub fn abrir(ui: &mut Ui, chat: ComponentId, foco: Option<ComponentId>) -> Result<ComponentId, aylis::Error> {
    if let Some(c) = aberto(ui) {
        return Ok(c.form.id);
    }
    let form = ui.create_form_instance("frmFigurinhas")?;
    let Some(c) = FrmFigurinhas::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("O seletor de figurinhas não abriu.").into());
    };
    if let Some(credito) = PACOTE_NOTO.credito {
        c.lblCredito.set_text(ui, credito.texto);
    }
    ui.with_form::<FrmFigurinhas>(form, move |frm, _| {
        frm.data.chat = Some(chat);
        frm.data.escolhida = None;
    });
    let quantas = figurinhas_do_seletor().count();
    c.lstFigurinhas
        .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
    ui.show_modal(form, move |ui, _| {
        ui.extension::<JanelaAberta>().0 = None;
        let escolha = ui
            .form_instance_mut::<FrmFigurinhas>(form)
            .and_then(|frm| Some((frm.data.chat?, frm.data.escolhida.take()?)));
        ui.free(form);
        match escolha {
            // Com algo no campo, a figurinha entra nele, no cursor (o campo rico); com o campo
            // vazio, vai na hora, sozinha (W `escolherFigurinha`).
            Some((chat, id)) if algo_no_campo(ui, chat) => super::pecas::inserir_figurinha(ui, chat, id),
            Some((chat, id)) => ligacao::com_o_vm(ui, chat, move |vm| vm.enviar_figurinha(id)),
            None => {
                if let Some(foco) = foco.filter(|&f| ui.contains(f) && ui.control(f).is_some_and(|cb| cb.visible())) {
                    ui.set_focus(foco);
                }
            }
        }
    })?;
    ui.extension::<JanelaAberta>().0 = Some(form);
    ui.set_focus(c.lstFigurinhas.id);
    Ok(form)
}

/// Preenche a célula `indice` à mostra da lista `lista` com a figurinha `indice` do seletor (o
/// `on_bind`): as peças pelos modelos `modelos` (o painel e o `Lottie` do form, pelo acesso tipado). O clique, o Enter e o Espaço são ligados a cada preenchimento: a cópia não leva as
/// closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher_a_celula(
    ui: &mut Ui,
    form: ComponentId,
    lista: ComponentId,
    modelos: (ComponentId, ComponentId),
    indice: usize,
) {
    let Some(f) = figurinhas_do_seletor().nth(indice) else {
        return;
    };
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(painel), Some(lottie)) = (parte(modelos.0), parte(modelos.1)) else {
        tracing::warn!("a célula do seletor não tem os componentes do modelo");
        return;
    };
    mostrar_no_lottie(ui, Lottie { id: lottie }, f.id);
    let painel = Panel { id: painel };
    painel.set_hint(ui, f.nome);
    painel.set_accessible_name(ui, f.nome);
    let id = f.id;
    ui.on(painel.id, "on_click", move |ui, _, _| escolher(ui, form, id));
    ui.on(painel.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Enter | Key::Space)
            && !tecla.repeat
        {
            ui.reply("handled", true);
            escolher(ui, form, id);
        }
    });
    ui.invalidate();
}

/// A figurinha `id` foi escolhida: a janela fecha, e o chat a manda (no fechar).
fn escolher(ui: &mut Ui, form: ComponentId, id: &'static str) {
    let escolheu = ui
        .form_instance_mut::<FrmFigurinhas>(form)
        .map(|frm| frm.data.escolhida = Some(id))
        .is_some();
    if escolheu {
        ui.set_modal_result(form, ModalResult::Ok);
    }
}

/// O crédito do seletor (S5): a licença CC BY 4.0 no navegador padrão.
pub(crate) fn abrir_a_licenca(ui: &mut Ui) {
    let Some(credito) = PACOTE_NOTO.credito else {
        return;
    };
    if AppLink::open_url(ui, credito.link).is_err() {
        tracing::warn!("a licença das figurinhas não abriu no navegador");
    }
}

/// O nome da figurinha `id` para a tela: o do catálogo ou "Figurinha" (W `nomeFigurinha`).
pub fn nome_na_tela(id: &str) -> String {
    nome_da_figurinha(id).map_or_else(|| aylis::tr("Figurinha"), str::to_owned)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_figurinha_conhecida_toca_e_a_reduzida_fica_parada_no_meio() {
        let tocando = a_mostrar("noto/fogo", false).expect("do catálogo");
        assert_eq!(tocando.source, "assets/figurinhas/noto/fogo.json");
        assert_eq!(tocando.nome, "Fogo");
        assert!(tocando.tocando);
        assert!(tocando.posicao.abs() < f32::EPSILON);

        let parada = a_mostrar("noto/fogo", true).expect("do catálogo");
        assert!(!parada.tocando);
        assert!((parada.posicao - 65.0 / 120.0).abs() < 1e-6);
    }

    #[test]
    fn a_desconhecida_e_o_caminho_de_fora_nao_viram_arquivo() {
        assert_eq!(a_mostrar("basico/coracao", false), None);
        assert_eq!(a_mostrar("../../forms/chat/chat", false), None);
        assert_eq!(a_mostrar("", true), None);
        assert_eq!(nome_na_tela("noto/abraco"), "Abraço");
    }
}

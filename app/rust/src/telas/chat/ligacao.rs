//! A conversa aberta no form (`forms/chat/chat.json`): embutir o `frmChat` no `lytConversa` da
//! janela principal (no lugar do "Selecione uma conversa."), uma conversa de cada vez, e mostrar
//! nele o estado do [`super::ChatViewModel`]. Os handlers ficam no `src/forms/chat/chat.rs`.
//!
//! Quem abre: o clique, o Enter e o Espaço na linha da lista e a direta que a "Nova conversa"
//! criou. A linha da conversa aberta fica marcada na lista. Fecha com o fim da sessão e quando a
//! conversa sai da lista.

use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::presenca::{SubtituloPresenca, VistoPorUltimo};

use super::{AtividadeNaConversa, CabecalhoDoChat, ChatViewModel, EstadoDoChat, EventoDoChat, SubtituloDoChat};
use crate::componentes::avatar;
use crate::generated::{FrmChat, FrmChatComponents, FrmPrincipal};
use crate::telas::Ponte;
use crate::telas::{conversas, dados_do_grupo};

/// O avatar da conversa, no cabeçalho.
const AVATAR: &str = "avtChat";

/// A margem entre o título e a pílula "Bot" (a esquerda dela, no form).
const ANTES_DA_PILULA: f64 = 8.0;

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: ChatViewModel,
    _ponte: Ponte,
}

/// O chat aberto e a conversa dele (no `Ui`, como o painel do grupo).
#[derive(Default)]
struct ChatAberto(Option<(ComponentId, i64)>);

/// O chat aberto agora, se houver: o form e a conversa dele.
pub fn aberto(ui: &Ui) -> Option<(FrmChatComponents, i64)> {
    let (form, conversa_id) = ui.extension_ref::<ChatAberto>().and_then(|c| c.0)?;
    let c = FrmChat::components_of(ui, form)?;
    Some((c, conversa_id))
}

/// Abre a conversa `conversa_id` ao lado da lista. A mesma já aberta fica; outra dá lugar a esta,
/// e o painel do grupo de outra conversa fecha (o painel acompanha a conversa aberta). Devolve o
/// form do chat.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<ComponentId, aylis::Error> {
    if let Some((c, id)) = aberto(ui) {
        if id == conversa_id {
            return Ok(c.form.id);
        }
        fechar(ui);
    }
    if dados_do_grupo::ligacao::aberto(ui).is_some_and(|(_, grupo)| grupo != conversa_id) {
        dados_do_grupo::ligacao::fechar(ui);
    }
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("A conversa não abriu.").into());
    };
    let c = FrmChat::create_in(ui, principal.lytConversa.id)?;
    c.form.set_align(ui, "client");
    if let Err(erro) = por_o_avatar(ui, &c) {
        ui.free(c.form.id);
        return Err(erro);
    }
    principal.estConversa.set_visible(ui, false);
    let vm = ChatViewModel::new(nucleo.clone(), conversa_id);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, estado));
    ponte.eventos(vm.eventos(), move |ui, evento| ao_evento(ui, form, evento));
    ui.with_form::<FrmChat>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    ui.extension::<ChatAberto>().0 = Some((form, conversa_id));
    conversas::ligacao::marcar_a_aberta(ui, Some(conversa_id));
    Ok(form)
}

/// Quem digita e quem grava agora na conversa aberta (o mesmo molde do `definir_sinais` da
/// lista). Quem manda chega na 3.17 (os WS 4 e 5); até lá, só os testes.
pub fn definir_atividade(ui: &mut Ui, atividade: AtividadeNaConversa) {
    let Some((c, _)) = aberto(ui) else {
        return;
    };
    ui.with_form::<FrmChat>(c.form.id, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            tela.vm.definir_atividade(atividade);
        }
    });
}

/// Fecha o chat aberto (o fim da sessão, a conversa que saiu da lista): volta o "Selecione uma
/// conversa.", e a lista desmarca a linha.
pub fn fechar(ui: &mut Ui) {
    if let Some((form, _)) = ui.extension::<ChatAberto>().0.take()
        && ui.contains(form)
    {
        ui.free(form);
    }
    if let Some(principal) = FrmPrincipal::components(ui) {
        principal.estConversa.set_visible(ui, true);
    }
    conversas::ligacao::marcar_a_aberta(ui, None);
}

/// O avatar do app no lugar dele no cabeçalho (a IDE não conhece a classe).
fn por_o_avatar(ui: &mut Ui, c: &FrmChatComponents) -> Result<(), aylis::Error> {
    let id = ui.create(avatar::CLASSE, Some(c.lytAvatarChat.id))?;
    ui.set_name(id, AVATAR)?;
    if let Some(base) = ui.control_mut(id) {
        base.set_align(Align::Client);
        base.set_hit_test(false);
    }
    Ok(())
}

/// O que acontece uma vez no chat (a ponte chama, na thread da tela).
fn ao_evento(ui: &mut Ui, form: ComponentId, evento: EventoDoChat) {
    match evento {
        EventoDoChat::Sumiu => {
            if aberto(ui).is_some_and(|(c, _)| c.form.id == form) {
                fechar(ui);
            }
        }
    }
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela). Antes de a lista ter a
/// conversa, o cabeçalho fica como está.
fn mostrar(ui: &mut Ui, c: FrmChatComponents, estado: EstadoDoChat) {
    let Some(cab) = estado.cabecalho else {
        return;
    };
    if let Some(id) = ui.find_in(c.lytAvatarChat.id, AVATAR)
        && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
    {
        a.display_name = cab.titulo.clone();
        a.emoji = cab.emoji.clone().unwrap_or_default();
        a.presence = conversas::ligacao::presenca_do_avatar(cab.presenca);
    }
    // O avatar do grupo abre o "Dados do grupo"; o da direta, por enquanto, nada (o perfil da
    // pessoa chega na Etapa 8).
    c.pnlAvatar
        .set_cursor(ui, if cab.grupo { "pointer" } else { "default" });
    c.pnlAvatar.set_hint(
        ui,
        if cab.grupo {
            aylis::tr("Dados do grupo")
        } else {
            String::new()
        },
    );
    c.lblTitulo.set_text(ui, cab.titulo.as_str());
    c.bdgBot.set_visible(ui, cab.com_bot);
    ajustar_o_titulo(ui, &c);
    c.btnChamadaVoz.set_visible(ui, cab.chamada_de_voz);
    c.btnChamadaVideo.set_visible(ui, cab.chamada_de_video);
    c.btnParticipantes.set_visible(ui, cab.grupo);
    mostrar_o_subtitulo(ui, &c, &cab);
    ui.invalidate();
}

/// O título vai até onde cabe e termina em "…", com a pílula "Bot" logo depois dele (como o web):
/// o `auto_size` do Label encolhe ao texto, mas não para na borda da linha.
pub(crate) fn ajustar_o_titulo(ui: &mut Ui, c: &FrmChatComponents) {
    let pilula = if c.bdgBot.visible(ui) {
        c.bdgBot.width(ui) + ANTES_DA_PILULA
    } else {
        0.0
    };
    // Antes do primeiro layout, a linha não tem largura: 0 é "sem limite", e o `on_resize` da
    // linha acerta depois.
    let livre = (c.lytLinhaTitulo.width(ui) - pilula).max(0.0);
    // Só quando muda: gravar a propriedade pede outra passada do layout (o `update_layout` refaz
    // até assentar).
    if (c.lblTitulo.max_width(ui) - livre).abs() >= 0.5 {
        c.lblTitulo.set_max_width(ui, livre);
    }
}

/// A segunda linha: só um dos textos à mostra, cada um na cor dele (o form decide a cor).
fn mostrar_o_subtitulo(ui: &mut Ui, c: &FrmChatComponents, cab: &CabecalhoDoChat) {
    let mut gravando = None;
    let mut digitando = None;
    let mut nesta_conversa = None;
    let mut comum = None;
    match &cab.subtitulo {
        SubtituloDoChat::Nenhum => {}
        SubtituloDoChat::Atividade { nomes, gravando: true } => {
            gravando = Some(texto_da_atividade(cab.grupo, nomes, true));
        }
        SubtituloDoChat::Atividade { nomes, gravando: false } => {
            digitando = Some(texto_da_atividade(cab.grupo, nomes, false));
        }
        SubtituloDoChat::Membros(nomes) => comum = Some(nomes.join(", ")),
        SubtituloDoChat::Presenca(presenca @ SubtituloPresenca::NestaConversa(_)) => {
            nesta_conversa = texto_da_presenca(presenca);
        }
        SubtituloDoChat::Presenca(presenca) => comum = texto_da_presenca(presenca),
    }
    c.actGravando.set_visible(ui, gravando.is_some());
    c.actGravando.set_active(ui, gravando.is_some());
    c.actDigitando.set_visible(ui, digitando.is_some());
    c.actDigitando.set_active(ui, digitando.is_some());
    let com_texto = gravando.is_some() || digitando.is_some() || nesta_conversa.is_some() || comum.is_some();
    for (rotulo, texto) in [
        (c.lblGravando, gravando),
        (c.lblDigitando, digitando),
        (c.lblNestaConversa, nesta_conversa),
        (c.lblSubtitulo, comum),
    ] {
        rotulo.set_visible(ui, texto.is_some());
        rotulo.set_text(ui, texto.unwrap_or_default());
    }
    c.lytSubtitulo.set_visible(ui, com_texto);
}

/// "Digitando..." e "Gravando áudio..." na direta; no grupo, quem (os textos do web, com o
/// singular do Kotlin para uma pessoa a mais).
pub fn texto_da_atividade(grupo: bool, nomes: &[String], gravando: bool) -> String {
    if !grupo {
        return if gravando {
            aylis::tr("Gravando áudio...")
        } else {
            aylis::tr("Digitando...")
        };
    }
    let (uma, varias) = if gravando {
        (aylis::tr("está gravando áudio"), aylis::tr("estão gravando áudio"))
    } else {
        (aylis::tr("está digitando"), aylis::tr("estão digitando"))
    };
    match nomes {
        [] => String::new(),
        // Sem letra própria, o modelo fica fora do catálogo de textos.
        [a] => format!("{a} {uma}..."),
        [a, b] => aylis::tr_with("{0} e {1} {2}...", &[a, b, &varias]),
        [a, b, c] => aylis::tr_with("{0}, {1} e {2} {3}...", &[a, b, c, &varias]),
        [a, b, c, _] => aylis::tr_with("{0}, {1}, {2} e outra 1 pessoa {3}...", &[a, b, c, &varias]),
        [a, b, c, resto @ ..] => aylis::tr_with(
            "{0}, {1}, {2} e outras {3} pessoas {4}...",
            &[a, b, c, &resto.len().to_string(), &varias],
        ),
    }
}

/// A presença do outro da direta, como o web; `None` sem nada a dizer.
pub fn texto_da_presenca(presenca: &SubtituloPresenca) -> Option<String> {
    // "ausente · visto por último ..." (web `17c49a4`).
    let com_visto = |texto: String, visto: &Option<VistoPorUltimo>| match visto {
        Some(visto) => format!("{texto} · {}", texto_do_visto(visto)),
        None => texto,
    };
    match presenca {
        SubtituloPresenca::NestaConversa(visto) => Some(com_visto(aylis::tr("nesta conversa"), visto)),
        SubtituloPresenca::AtivoAgora => Some(aylis::tr("ativo agora")),
        SubtituloPresenca::Ausente(visto) => Some(com_visto(aylis::tr("ausente"), visto)),
        SubtituloPresenca::Visto(visto) => Some(texto_do_visto(visto)),
        SubtituloPresenca::Nenhum => None,
    }
}

fn texto_do_visto(visto: &VistoPorUltimo) -> String {
    match visto {
        VistoPorUltimo::Hoje { hora } => aylis::tr_with("visto por último hoje às {0}", &[hora]),
        VistoPorUltimo::Ontem { hora } => aylis::tr_with("visto por último ontem às {0}", &[hora]),
        VistoPorUltimo::Em { data, hora } => aylis::tr_with("visto por último em {0} às {1}", &[data, hora]),
    }
}

/// O avatar do grupo e o "Participantes e anexos" (dos handlers do form): o "Dados do grupo" à
/// direita (2.14). Na direta, nada.
pub fn abrir_o_grupo(ui: &mut Ui, vm: &ChatViewModel) -> Result<(), aylis::Error> {
    let Some(nucleo) = crate::telas::nucleo(ui).filter(|_| vm.grupo()) else {
        return Ok(());
    };
    dados_do_grupo::ligacao::abrir(ui, &nucleo, vm.conversa_id()).map(drop)
}

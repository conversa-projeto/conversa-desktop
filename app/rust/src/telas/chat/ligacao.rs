//! A conversa aberta no form (`forms/chat/chat.json`): embutir o `frmChat` no `lytConversa` da
//! janela principal (no lugar do "Selecione uma conversa."), uma conversa de cada vez, e mostrar
//! nele o estado do [`super::ChatViewModel`]. Os handlers ficam no `src/forms/chat/chat.rs`.
//!
//! Quem abre: o clique, o Enter e o Espaço na linha da lista e a direta que a "Nova conversa"
//! criou. A linha da conversa aberta fica marcada na lista. Fecha com o fim da sessão e quando a
//! conversa sai da lista.
//!
//! As mensagens (3.3) ficam na `lstMensagens`, a `VirtualList` com `anchor: end` (abre no fim e
//! segue o fim) e `measure_items` (cada linha mede a bolha preenchida; IR-01 e IR-02). A lista que
//! chega é comparada com a da tela ([`super::comparar_listas`]): as anteriores entram com o
//! `insert_items(0, n)`, que deixa o primeiro item à vista no mesmo pixel, e a tela não pula. As
//! mensagens ficam no `Data` do form antes de a lista refazer as linhas (o `on_bind` lê de lá).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};

use aylis::controls::VirtualList;
use aylis::core::{FontSpec, FontWeight, TextStyle};
use aylis::prelude::*;
use conversa_dados::{ListaDeMensagens, Nucleo};
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::presenca::{SubtituloPresenca, VistoPorUltimo};

use super::{
    AtividadeNaConversa, CabecalhoDoChat, ChatViewModel, EstadoDoChat, EventoDoChat, Marcador, MensagensDoChat,
    MudancaNaLista, ParteDaBolha, SubtituloDoChat, Trecho, comparar_listas, linhas_da_bolha, markdown_da_bolha,
    partes_da_bolha, partes_do_conteudo,
};
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::componentes::{avatar, faixa};
use crate::generated::{FrmChat, FrmChatComponents, FrmPrincipal, Icon, Label, Layout, Markdown, Panel};
use crate::telas::Ponte;
use crate::telas::{conversas, dados_do_grupo};

/// A bolha ocupa até esta fração da largura da linha (como o web).
const LARGURA_DA_BOLHA: f32 = 0.75;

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
    let painel = match por_o_avatar(ui, &c).and_then(|()| PainelDeEstado::embutir(ui, c.pnlEstadoMensagens.id)) {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    principal.estConversa.set_visible(ui, false);
    let vm = ChatViewModel::new(nucleo.clone(), conversa_id);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, estado));
    // A lista que está na tela, para comparar com a que chega.
    let na_tela = Mutex::new(ListaDeMensagens::default());
    ponte.estado(vm.mensagens(), move |ui, mensagens| {
        mostrar_as_mensagens(ui, c, painel, &na_tela, mensagens);
    });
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
        EventoDoChat::Erro(texto) => {
            if let Some(c) = FrmChat::components_of(ui, form) {
                faixa::mostrar_erro(ui, c.bnrAvisoChat, &texto);
            }
        }
    }
}

/// Roda `f` com o ViewModel do chat do form `form` (os handlers e o "Tentar de novo").
pub(crate) fn com_o_vm(ui: &mut Ui, form: ComponentId, f: impl FnOnce(&ChatViewModel) + 'static) {
    ui.with_form::<FrmChat>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            f(&tela.vm);
        }
    });
}

/// As mensagens na tela (a ponte chama, na thread da tela): o painel de estado com a lista vazia,
/// a pílula do topo e a lista, que recebe só o que mudou.
fn mostrar_as_mensagens(
    ui: &mut Ui,
    c: FrmChatComponents,
    painel: PainelDeEstado,
    na_tela: &Mutex<ListaDeMensagens>,
    m: MensagensDoChat,
) {
    let form = c.form.id;
    let vazia = m.lista.is_empty();
    match (&m.falha, m.carregando) {
        (Some(falha), _) if vazia => {
            let tentar: TentarDeNovo =
                std::rc::Rc::new(move |ui: &mut Ui| com_o_vm(ui, form, ChatViewModel::tentar_de_novo));
            painel.erro(ui, falha, Some(tentar));
        }
        (_, true) if vazia => painel.carregando(ui, &aylis::tr("Carregando mensagens")),
        _ => painel.esconder(ui),
    }
    c.pnlEstadoMensagens.set_visible(ui, painel.visivel(ui));
    // A pílula do topo: carregando as anteriores, ou o "Tentar de novo" quando não vieram.
    let falharam = m.anteriores_falharam && !m.carregando_anteriores;
    c.lytAnteriores
        .set_visible(ui, !vazia && (m.carregando_anteriores || falharam));
    c.actAnteriores.set_visible(ui, m.carregando_anteriores);
    c.actAnteriores.set_active(ui, m.carregando_anteriores);
    c.lblAnteriores.set_visible(ui, m.carregando_anteriores);
    c.btnAnteriores.set_visible(ui, falharam);

    let antiga = {
        let mut guarda = na_tela.lock().unwrap_or_else(PoisonError::into_inner);
        if Arc::ptr_eq(&guarda, &m.lista) {
            ui.invalidate();
            return;
        }
        std::mem::replace(&mut *guarda, Arc::clone(&m.lista))
    };
    let mudanca = comparar_listas(&antiga, &m.lista);
    let (lista, eu, quantas) = (Arc::clone(&m.lista), m.eu, m.lista.len());
    ui.with_form::<FrmChat>(form, move |frm, _| {
        frm.data.mensagens = lista;
        frm.data.eu = eu;
    });
    let id = c.lstMensagens.id;
    match mudanca {
        MudancaNaLista::Pontas {
            antes,
            depois,
            conteudo,
        } => {
            if antes > 0 {
                VirtualList::insert_items(ui, id, 0, antes);
            }
            if depois > 0 {
                VirtualList::insert_items(ui, id, antiga.len() + antes, depois);
            }
            if conteudo {
                VirtualList::refresh(ui, id);
            }
        }
        MudancaNaLista::Outra => {
            c.lstMensagens
                .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
            VirtualList::refresh(ui, id);
        }
    }
    ui.invalidate();
}

/// Preenche a linha do item `indice` com `mensagem` (o `on_bind` da `lstMensagens`): a bolha do
/// lado de quem mandou, com o texto no `Markdown` (escapado: W1; [`super::markdown_da_bolha`]) e
/// a largura do texto até [`LARGURA_DA_BOLHA`] da linha. A oculta (3.6) usa a bolha dela, com o
/// conteúdo à mostra quando `revelada`.
pub(crate) fn preencher_a_bolha(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    eu: i64,
    revelada: bool,
) {
    let lista = c.lstMensagens.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let minha = mensagem.remetente_id == eu;
    let oculta = mensagem.oculta();
    // Só a bolha do tipo e do lado da mensagem fica à mostra.
    let paineis = [
        (c.pnlBolhaOutro.id, !minha && !oculta),
        (c.pnlBolhaPropria.id, minha && !oculta),
        (c.pnlOcultaOutro.id, !minha && oculta),
        (c.pnlOcultaPropria.id, minha && oculta),
    ];
    let mut bolha = None;
    for (modelo, mostrar) in paineis {
        let Some(id) = parte(ui, modelo) else {
            return;
        };
        Panel { id }.set_visible(ui, mostrar);
        if mostrar {
            bolha = Some(Panel { id });
        }
    }
    let Some(bolha) = bolha else {
        return;
    };
    // A largura: a do conteúdo mais o padding da bolha, até a máxima (o texto quebra nela). O
    // `auto_size` da bolha dá a altura, não a largura.
    let do_conteudo = if oculta {
        let Some(pecas) = PecasDaOculta::da_linha(ui, c, indice, minha) else {
            return;
        };
        // O clique e a tecla trocam a cada preenchimento (a linha passa a outra mensagem).
        let (form, mensagem_id, painel) = (c.form.id, mensagem.id, bolha.id);
        ui.on(painel, "on_click", move |ui, _, _| {
            alternar_a_oculta(ui, form, painel, mensagem_id)
        });
        ui.on(painel, "on_key_down", move |ui, _, args| {
            teclado_na_oculta(ui, form, painel, mensagem_id, args)
        });
        preencher_a_oculta(ui, &pecas, mensagem, revelada)
    } else {
        let modelo = if minha { c.mdTextoPropria.id } else { c.mdTextoOutro.id };
        let Some(id) = parte(ui, modelo) else {
            return;
        };
        preencher_o_texto(ui, Markdown { id }, &partes_da_bolha(mensagem))
    };
    let disponivel = VirtualList::item_extent(ui, lista) - folga_horizontal(ui, c.pnlMensagem.id);
    let maxima = (disponivel * LARGURA_DA_BOLHA).floor().max(1.0);
    let largura = (do_conteudo + folga_horizontal(ui, bolha.id) + 2.0).ceil().min(maxima);
    bolha.set_width(ui, f64::from(largura));
}

/// Põe as `partes` no `Markdown` `texto`, escapadas (W1), e devolve a largura da linha mais larga
/// com o padding do texto.
fn preencher_o_texto(ui: &mut Ui, texto: Markdown, partes: &[ParteDaBolha]) -> f32 {
    let linhas = linhas_da_bolha(partes, texto_do_marcador);
    texto.set_text(ui, markdown_da_bolha(&linhas));
    largura_das_linhas(ui, texto.id, &linhas) + folga_horizontal(ui, texto.id)
}

/// As peças da bolha oculta de um lado, na linha de um item.
struct PecasDaOculta {
    /// "Mensagem oculta" pequeno, em cima do conteúdo revelado.
    cabecalho: Label,
    /// O conteúdo revelado.
    conteudo: Markdown,
    /// O ícone e o "Mensagem oculta" da oculta fechada.
    fechada: Layout,
    icone: Icon,
    rotulo: Label,
    painel: Panel,
}

impl PecasDaOculta {
    fn da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Option<Self> {
        let lista = c.lstMensagens.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        let modelos = if minha {
            [
                c.lblReveladaPropria.id,
                c.mdReveladaPropria.id,
                c.lytOcultaPropria.id,
                c.icoOcultaPropria.id,
                c.lblOcultaPropria.id,
                c.pnlOcultaPropria.id,
            ]
        } else {
            [
                c.lblReveladaOutro.id,
                c.mdReveladaOutro.id,
                c.lytOcultaOutro.id,
                c.icoOcultaOutro.id,
                c.lblOcultaOutro.id,
                c.pnlOcultaOutro.id,
            ]
        };
        let [cabecalho, conteudo, fechada, icone, rotulo, painel] = modelos.map(parte);
        Some(Self {
            cabecalho: Label { id: cabecalho? },
            conteudo: Markdown { id: conteudo? },
            fechada: Layout { id: fechada? },
            icone: Icon { id: icone? },
            rotulo: Label { id: rotulo? },
            painel: Panel { id: painel? },
        })
    }
}

/// A oculta fechada (o ícone e "Mensagem oculta") ou revelada (o "Mensagem oculta" pequeno e o
/// conteúdo original), com a dica do clique. Fechada, o conteúdo não fica no `Markdown`. Devolve a
/// largura do conteúdo: a do ícone com o rótulo, fechada; a maior entre o cabeçalho e o texto,
/// revelada.
fn preencher_a_oculta(ui: &mut Ui, p: &PecasDaOculta, mensagem: &Mensagem, revelada: bool) -> f32 {
    p.fechada.set_visible(ui, !revelada);
    p.cabecalho.set_visible(ui, revelada);
    p.conteudo.set_visible(ui, revelada);
    let dica = if revelada {
        aylis::tr("Clique para ocultar o conteúdo")
    } else {
        aylis::tr("Clique para ver o conteúdo")
    };
    p.painel.set_hint(ui, dica);
    if revelada {
        let texto = preencher_o_texto(ui, p.conteudo, &partes_do_conteudo(mensagem));
        largura_do_rotulo(ui, p.cabecalho).max(texto)
    } else {
        p.conteudo.set_text(ui, String::new());
        let icone = ui
            .control(p.icone.id)
            .map_or(0.0, |cb| cb.bounds().width + cb.margins().horizontal());
        icone + largura_do_rotulo(ui, p.rotulo)
    }
}

/// A largura do texto do rótulo, na fonte com que ele se mede (`Label::measure`).
fn largura_do_rotulo(ui: &Ui, rotulo: Label) -> f32 {
    let estilo = TextStyle {
        font: ui.font_of(rotulo.id),
        ..TextStyle::default()
    };
    ui.measure_text(&rotulo.text(ui), &estilo).width + folga_horizontal(ui, rotulo.id)
}

/// O clique na oculta: revela ou oculta de novo o conteúdo da mensagem `mensagem_id`, na linha
/// onde está o `painel`. A linha é preenchida de novo e medida de novo (a altura muda).
fn alternar_a_oculta(ui: &mut Ui, form: ComponentId, painel: ComponentId, mensagem_id: i64) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.lstMensagens.id;
    let Some(indice) = VirtualList::index_of(ui, lista, painel) else {
        return;
    };
    // A linha é preenchida fora do form: dentro, os eventos que ela dispara na lista esperariam.
    let alternada = Rc::new(RefCell::new(None));
    let saida = Rc::clone(&alternada);
    ui.with_form::<FrmChat>(form, move |frm, _| {
        let revelada = !frm.data.reveladas.remove(&mensagem_id) && frm.data.reveladas.insert(mensagem_id);
        let mensagem = frm.data.mensagens.get(indice).filter(|m| m.id == mensagem_id);
        *saida.borrow_mut() = mensagem.map(|m| (m.clone(), frm.data.eu, revelada));
    });
    let Some((mensagem, eu, revelada)) = alternada.take() else {
        return;
    };
    preencher_a_bolha(ui, &c, indice, &mensagem, eu, revelada);
    VirtualList::invalidate_sizes(ui, lista, indice, 1);
    ui.invalidate();
}

/// O Enter e o Espaço na oculta com o foco: o mesmo que o clique (como o web).
fn teclado_na_oculta(ui: &mut Ui, form: ComponentId, painel: ComponentId, mensagem_id: i64, args: &EventArgs) {
    let EventArgs::Key(tecla) = args else {
        return;
    };
    let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
    if !(matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador) {
        return;
    }
    if !tecla.repeat {
        alternar_a_oculta(ui, form, painel, mensagem_id);
    }
    ui.reply("handled", true);
}

/// A largura da linha mais larga, medida como o `Markdown` `id` desenha: o texto na fonte do
/// corpo, a menção em seminegrito e o marcador em itálico.
fn largura_das_linhas(ui: &Ui, id: ComponentId, linhas: &[Vec<Trecho>]) -> f32 {
    let corpo = fonte_do_markdown(ui, id);
    let medir = |texto: &str, font: FontSpec| {
        ui.measure_text(
            texto,
            &TextStyle {
                font,
                ..TextStyle::default()
            },
        )
        .width
    };
    linhas
        .iter()
        .map(|linha| {
            linha
                .iter()
                .enumerate()
                .map(|(j, trecho)| match trecho {
                    // O recuo vai com o espaço fixo, da largura de um espaço (o tab, quatro).
                    Trecho::Texto(texto) if j == 0 => {
                        let resto = texto.trim_start_matches([' ', '\t']);
                        let recuo: usize = texto[..texto.len() - resto.len()]
                            .chars()
                            .map(|c| if c == '\t' { 4 } else { 1 })
                            .sum();
                        medir(&format!("{}{resto}", "\u{A0}".repeat(recuo)), corpo.clone())
                    }
                    Trecho::Texto(texto) => medir(texto, corpo.clone()),
                    Trecho::Mencao { nome, .. } => medir(
                        &format!("@{nome}"),
                        FontSpec {
                            weight: FontWeight::SemiBold,
                            ..corpo.clone()
                        },
                    ),
                    Trecho::Marcador(texto) => medir(
                        texto.trim(),
                        FontSpec {
                            italic: true,
                            ..corpo.clone()
                        },
                    ),
                })
                .sum::<f32>()
        })
        .fold(0.0_f32, f32::max)
}

/// A fonte do corpo do `Markdown` `id`, como ele mede a altura: a fonte resolvida do controle, no
/// tamanho próprio dele ou no da fonte `default` do tema, na escala de texto da vista.
fn fonte_do_markdown(ui: &Ui, id: ComponentId) -> FontSpec {
    let resolvida = ui.font_of(id);
    let do_tema = ui
        .theme_of(id)
        .fonts
        .get("default")
        .map_or(FontSpec::default().size, |f| f.size);
    let (propria, escala) = ui
        .control(id)
        .map_or((None, 1.0), |cb| (cb.font().size, cb.text_scale()));
    FontSpec {
        size: propria.unwrap_or(do_tema) * escala,
        ..resolvida
    }
}

/// O padding próprio de `id` dos dois lados (o do form).
fn folga_horizontal(ui: &Ui, id: ComponentId) -> f32 {
    ui.control(id).map_or(0.0, |cb| cb.padding().horizontal())
}

/// O texto do marcador (os da prévia da lista, 2.6; o do tipo desconhecido é o do Kotlin). Na
/// bolha, em itálico.
pub fn texto_do_marcador(marcador: Marcador) -> String {
    match marcador {
        Marcador::Oculta => aylis::tr("Mensagem oculta"),
        Marcador::Imagem => aylis::tr("Imagem"),
        Marcador::AnexoOuChamada => aylis::tr("Anexo ou chamada"),
        Marcador::Figurinha => aylis::tr("Figurinha"),
        Marcador::Votacao => aylis::tr("📊 Votação"),
        Marcador::Localizacao => aylis::tr("Localização"),
        Marcador::Desconhecido => aylis::tr("Conteúdo que esta versão ainda não mostra"),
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

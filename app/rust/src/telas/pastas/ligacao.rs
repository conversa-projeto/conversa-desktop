//! O painel "Pastas" no form (`forms/pastas/pastas.json`): embutir o `frmPastas` à direita da
//! conversa (o `lytConversa` da janela principal), um de cada vez, e mostrar nele o estado do
//! [`super::PastasViewModel`]. Os handlers ficam no `src/forms/pastas/pastas.rs`.
//!
//! A lista é como as outras do app: as linhas são cópias do modelo desenhado dentro da
//! `VirtualList`, e os componentes de uma linha são achados pelo nome dentro dela. O que a linha
//! faz (o "⋯" ao passar o mouse, o campo do "Renomear") é ligado a cada preenchimento: a cópia
//! não leva as closures do modelo.
//!
//! O menu da pasta é o `Popover` do form: ao abrir, ele vai para a raiz da janela, por cima de
//! tudo. Fora do form, os cliques dele não chegam aos handlers do `frmPastas`; por isso são
//! ligados pelo código, uma vez, ao abrir o painel. Fechado, ele volta para o form (IR-47), e
//! fechar o painel libera o menu junto.

use aylis::controls::{Edit as EditDoAylis, Popover, VirtualList};
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::pasta::{CORES_PASTA, rgb_da_cor};

use super::{
    CargaDasPastas, EstadoDasPastas, EventoDasPastas, PastaNaTela, PastasViewModel, SugestaoNaTela,
    dica_da_compartilhada, dica_da_linha, dica_do_aceitar, previa_da_sugestao, texto_da_exclusao, texto_das_sugestoes,
    texto_do_aceitar_todas, texto_do_compartilhar, texto_do_sugerir,
};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::componentes::estado::PainelDeEstado;
use crate::generated::{Button, Edit, FrmPastas, FrmPastasComponents, FrmPrincipal, Icon, Label, Panel, PanelStyle};
use crate::telas::{Ponte, dados_do_grupo};

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: PastasViewModel,
    _ponte: Ponte,
}

/// O painel aberto e a conversa dele (no `Ui`, como o painel do grupo).
#[derive(Default)]
struct PainelAberto(Option<(ComponentId, i64)>);

/// O que a pessoa está fazendo no painel aberto (no `Ui`: os handlers do form e as closures das
/// linhas leem na hora, sem esperar o form). O `abrir` zera.
#[derive(Default, Clone, Copy)]
struct Interacao {
    /// A pasta com o nome virando campo (o "Renomear").
    renomeando: Option<i64>,
    /// A pasta do menu aberto.
    opcoes_de: Option<i64>,
    /// As mensagens do chat estão sendo arrastadas (W `pastas.arrastando`): as linhas mostram onde
    /// soltar.
    arrastando: bool,
    /// A pasta sob o arraste, que recebe ao soltar (W `sobre`).
    sob_o_arraste: Option<i64>,
}

/// O painel aberto agora, se houver: o form e a conversa dele.
pub fn aberto(ui: &Ui) -> Option<(FrmPastasComponents, i64)> {
    let (form, conversa_id) = ui.extension_ref::<PainelAberto>().and_then(|p| p.0)?;
    let c = FrmPastas::components_of(ui, form)?;
    Some((c, conversa_id))
}

/// O botão "Pastas de mensagens" do cabeçalho: abre o painel da direta, ou fecha o aberto.
pub fn alternar(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<(), aylis::Error> {
    if aberto(ui).is_some() {
        fechar(ui);
        return Ok(());
    }
    abrir(ui, nucleo, conversa_id).map(drop)
}

/// A conversa aberta mudou (o `abrir` do chat): entre duas diretas o painel fica, com as pastas da
/// nova; fora da direta, fecha (web, o `usarConversa`).
pub fn acompanhar(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) {
    let Some((_, aberta)) = aberto(ui) else {
        return;
    };
    if aberta == conversa_id {
        return;
    }
    fechar(ui);
    if super::e_direta(nucleo, conversa_id)
        && let Err(erro) = abrir(ui, nucleo, conversa_id)
    {
        tracing::warn!("o painel das pastas não abriu: {erro}");
    }
}

/// Abre o painel da direta `conversa_id` à direita da conversa. O da mesma conversa já aberto
/// fica; o painel do grupo dá lugar a ele. Devolve o form do painel.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<ComponentId, aylis::Error> {
    if let Some((c, id)) = aberto(ui) {
        if id == conversa_id {
            return Ok(c.form.id);
        }
        fechar(ui);
    }
    dados_do_grupo::ligacao::fechar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("O painel das pastas não abriu.").into());
    };
    let c = FrmPastas::create_in(ui, principal.lytConversa.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Right);
    let estado_da_lista = match PainelDeEstado::embutir(ui, c.pnlEstadoPastas.id) {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    ligar_o_menu(ui, c);
    let vm = PastasViewModel::new(nucleo.clone(), conversa_id);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, estado_da_lista, estado));
    ponte.eventos(vm.eventos(), ao_evento);
    ui.with_form::<FrmPastas>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    ui.extension::<PainelAberto>().0 = Some((form, conversa_id));
    *ui.extension::<Interacao>() = Interacao::default();
    marcar_o_botao(ui);
    Ok(form)
}

/// Fecha o painel aberto (o X, o botão do cabeçalho, outra conversa, o painel do grupo, o fim da
/// sessão), com o menu dele. Fora de um handler do próprio painel: o X fecha pelo
/// [`Poster`](aylis::core::Poster), depois do clique.
pub fn fechar(ui: &mut Ui) {
    if let Some((form, _)) = ui.extension::<PainelAberto>().0.take() {
        if let Some(c) = FrmPastas::components_of(ui, form)
            && ui.contains(c.popOpcoesPasta.id)
        {
            // Aberto, o menu mora na raiz da janela, fora do form.
            ui.free(c.popOpcoesPasta.id);
        }
        if ui.contains(form) {
            ui.free(form);
        }
    }
    *ui.extension::<Interacao>() = Interacao::default();
    marcar_o_botao(ui);
}

/// A pasta aberta mudou (abriu, fechou, outra): a linha dela fica destacada (o `bg-surface-200`
/// do web).
pub(crate) fn marcar_a_aberta(ui: &mut Ui) {
    if let Some((c, _)) = aberto(ui) {
        VirtualList::refresh(ui, c.lstPastas.id);
    }
}

/// O botão do cabeçalho do chat fica marcado com o painel aberto (o fundo destacado do web).
pub(crate) fn marcar_o_botao(ui: &mut Ui) {
    let aberto = aberto(ui).is_some();
    if let Some((chat, _)) = crate::telas::chat::ligacao::aberto(ui) {
        chat.btnPastas.set_checked(ui, aberto);
    }
}

fn interacao(ui: &Ui) -> Interacao {
    ui.extension_ref::<Interacao>().copied().unwrap_or_default()
}

/// As mensagens selecionadas no chat começaram (ou pararam) de ser arrastadas (7.27; W
/// `pastas.arrastando`): com o arraste, "Solte numa pasta" no alto da lista e as linhas com a
/// borda de onde soltar.
pub(crate) fn mostrar_o_arraste(ui: &mut Ui, arrastando: bool) {
    let estado = ui.extension::<Interacao>();
    estado.arrastando = arrastando;
    if !arrastando {
        estado.sob_o_arraste = None;
    }
    let Some((c, _)) = aberto(ui) else {
        return;
    };
    let com_pastas = ui
        .form_instance::<FrmPastas>(c.form.id)
        .is_some_and(|frm| !frm.data.pastas.is_empty());
    c.lblSolteNumaPasta.set_visible(ui, arrastando && com_pastas);
    VirtualList::refresh(ui, c.lstPastas.id);
    ui.invalidate();
}

/// O estilo da linha da pasta `pasta_id`: sob o arraste, o destaque de onde solta; a aberta, o
/// fundo dela; durante o arraste, a borda (W, as classes da linha no `PainelPastas.vue`).
fn estilo_da_linha(ui: &Ui, pasta_id: i64) -> PanelStyle {
    let estado = interacao(ui);
    let aberta = aberto(ui)
        .and_then(|(_, conversa_id)| crate::telas::pasta_aberta::ligacao::aberta_na_conversa(ui, conversa_id));
    if estado.sob_o_arraste == Some(pasta_id) {
        PanelStyle::LinhaPastaSobOArraste
    } else if aberta == Some(pasta_id) {
        PanelStyle::LinhaPastaAberta
    } else if estado.arrastando {
        PanelStyle::LinhaPastaNoArraste
    } else {
        PanelStyle::LinhaPasta
    }
}

/// O arraste passou sobre a pasta `pasta_id` (o `on_drag_over`, que só vem quando o destino muda):
/// só o das mensagens do chat cai aqui (W `ehArrasteDeMensagens`).
fn sobre_a_pasta(ui: &mut Ui, linha: Panel, pasta_id: i64, args: &EventArgs) {
    let EventArgs::Text(dados) = args else {
        ui.reject_drop();
        return;
    };
    if !crate::telas::chat::selecao::e_arraste_de_mensagens(dados) {
        ui.reject_drop();
        return;
    }
    ui.extension::<Interacao>().sob_o_arraste = Some(pasta_id);
    let estilo = estilo_da_linha(ui, pasta_id);
    linha.set_style(ui, estilo);
}

/// O arraste saiu da pasta `pasta_id` (W `aoSairArraste`).
fn saiu_da_pasta(ui: &mut Ui, linha: Panel, pasta_id: i64) {
    let estado = ui.extension::<Interacao>();
    if estado.sob_o_arraste == Some(pasta_id) {
        estado.sob_o_arraste = None;
    }
    let estilo = estilo_da_linha(ui, pasta_id);
    linha.set_style(ui, estilo);
}

/// Soltou na pasta `pasta_id` (W `aoSoltar`): as mensagens do arraste vão para ela, pelo chat (a
/// recusa vira o aviso "Não foi possível pôr na pasta"; deu certo, a seleção acaba).
fn soltou_na_pasta(ui: &mut Ui, linha: Panel, pasta_id: i64, args: &EventArgs) {
    ui.extension::<Interacao>().sob_o_arraste = None;
    let estilo = estilo_da_linha(ui, pasta_id);
    linha.set_style(ui, estilo);
    let EventArgs::Text(dados) = args else {
        return;
    };
    let ids = crate::telas::chat::selecao::mensagens_do_arraste(dados);
    if !ids.is_empty() {
        crate::telas::chat::selecao::por_as_arrastadas(ui, pasta_id, ids);
    }
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela).
fn mostrar(ui: &mut Ui, c: FrmPastasComponents, estado_da_lista: PainelDeEstado, estado: EstadoDasPastas) {
    let com_lista = match &estado.carga {
        CargaDasPastas::Carregando => {
            estado_da_lista.carregando(ui, "");
            false
        }
        CargaDasPastas::Erro(texto) => {
            let form = c.form.id;
            let tentar: crate::componentes::estado::TentarDeNovo = std::rc::Rc::new(move |ui: &mut Ui| {
                ui.with_form::<FrmPastas>(form, |frm, _| {
                    if let Some(tela) = &frm.data.tela {
                        tela.vm.carregar();
                    }
                });
            });
            estado_da_lista.erro(ui, texto, Some(tentar));
            false
        }
        CargaDasPastas::Pronta => {
            estado_da_lista.esconder(ui);
            true
        }
    };
    c.pnlEstadoPastas.set_visible(ui, !com_lista);
    c.lstPastas.set_visible(ui, com_lista);
    mostrar_o_vazio(ui, &c, com_lista && estado.pastas.is_empty());
    // O menu da pasta que sumiu (excluída aqui ou no outro aparelho) fecha.
    if let Some(id) = interacao(ui).opcoes_de
        && !estado.pastas.iter().any(|p| p.id == id)
    {
        Popover::close(ui, c.popOpcoesPasta.id);
    }
    let quantas = i64::try_from(estado.pastas.len()).unwrap_or(i64::MAX);
    mostrar_as_sugestoes(ui, &c, &estado);
    let EstadoDasPastas {
        pastas,
        outra_pessoa,
        sugestoes,
        ..
    } = estado;
    let pendentes = sugestoes.pendentes.len();
    ui.with_form::<FrmPastas>(c.form.id, move |frm, _| {
        frm.data.pastas = pastas;
        frm.data.outra_pessoa = outra_pessoa;
        frm.data.sugestoes = sugestoes.pendentes;
        frm.data.aceitando = sugestoes.aceitando;
    });
    c.lstPastas.set_item_count(ui, quantas);
    VirtualList::refresh(ui, c.lstPastas.id);
    c.lstSugestoes
        .set_item_count(ui, i64::try_from(pendentes).unwrap_or(i64::MAX));
    VirtualList::refresh(ui, c.lstSugestoes.id);
    ajustar_a_lista_das_sugestoes(ui, c, pendentes, true);
    ui.invalidate();
}

// --- As sugestões da IA (3.23) ---

/// A lista das sugestões cresce com elas até aqui e rola daí em diante (no web o painel inteiro
/// rola; aqui a lista das pastas fica com o resto da altura).
const ALTURA_MAXIMA_DAS_SUGESTOES: f32 = 264.0;
/// A altura de uma sugestão ainda não medida (a do modelo no form).
const ALTURA_ESTIMADA_DA_SUGESTAO: f32 = 84.0;

/// O pé do painel (W, a seção "Sugestões da IA"): só com a IA do servidor ligada e alguma pasta;
/// o botão ("Analisando..." enquanto a análise roda), o texto do estado (o erro em vermelho), a
/// lista das pendentes e o "Aceitar todas (N)" com mais de uma.
fn mostrar_as_sugestoes(ui: &mut Ui, c: &FrmPastasComponents, estado: &EstadoDasPastas) {
    c.pnlSugestoes.set_visible(ui, super::mostrar_as_sugestoes(estado));
    let s = &estado.sugestoes;
    c.btnSugerirPastas.set_text(ui, texto_do_sugerir(s));
    c.btnSugerirPastas.set_enabled(ui, !s.analisando());
    match texto_das_sugestoes(s) {
        Some((texto, erro)) => {
            c.lblStatusSugestoes.set_text(ui, texto);
            c.lblStatusSugestoes
                .set_text_color(ui, ColorRef::token(if erro { "erro" } else { "texto_secundario" }));
            c.lblStatusSugestoes.set_visible(ui, true);
        }
        None => c.lblStatusSugestoes.set_visible(ui, false),
    }
    c.lstSugestoes.set_visible(ui, !s.pendentes.is_empty());
    match texto_do_aceitar_todas(s.pendentes.len()) {
        Some(texto) => {
            c.btnAceitarTodas.set_text(ui, texto);
            c.btnAceitarTodas.set_visible(ui, true);
        }
        None => c.btnAceitarTodas.set_visible(ui, false),
    }
    c.btnAceitarTodas.set_enabled(ui, !s.aceitando);
}

/// A altura da lista das sugestões: a soma das medidas das linhas, até a máxima. A linha que
/// ainda não se pode medir (a lista sem largura, antes do primeiro layout) vale a estimativa, e a
/// conta se refaz uma vez depois do layout (`de_novo`).
fn ajustar_a_lista_das_sugestoes(ui: &mut Ui, c: FrmPastasComponents, quantas: usize, de_novo: bool) {
    if quantas == 0 {
        return;
    }
    let mut altura = 0.0_f32;
    let mut todas_medidas = true;
    for indice in 0..quantas {
        altura += VirtualList::measure_item(ui, c.lstSugestoes.id, indice, 0.0).unwrap_or_else(|| {
            todas_medidas = false;
            ALTURA_ESTIMADA_DA_SUGESTAO
        });
        if altura >= ALTURA_MAXIMA_DAS_SUGESTOES {
            break;
        }
    }
    c.lstSugestoes
        .set_height(ui, f64::from(altura.min(ALTURA_MAXIMA_DAS_SUGESTOES)));
    if !todas_medidas && de_novo {
        ui.poster().post(move |ui| {
            if ui.contains(c.lstSugestoes.id) {
                let quantas = ui
                    .form_instance::<FrmPastas>(c.form.id)
                    .map_or(0, |frm| frm.data.sugestoes.len());
                ajustar_a_lista_das_sugestoes(ui, c, quantas, false);
            }
        });
    }
}

/// Os componentes de uma cópia da linha da sugestão.
#[derive(Clone, Copy)]
struct LinhaDaSugestao {
    autor: Label,
    texto: Label,
    icone: Icon,
    pasta: Label,
    aceitar: Button,
    ignorar: Button,
}

impl LinhaDaSugestao {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        Some(Self {
            autor: Label {
                id: ui.find_in(linha, "lblAutorSugestao")?,
            },
            texto: Label {
                id: ui.find_in(linha, "lblTextoSugestao")?,
            },
            icone: Icon {
                id: ui.find_in(linha, "icnPastaSugestao")?,
            },
            pasta: Label {
                id: ui.find_in(linha, "lblPastaSugestao")?,
            },
            aceitar: Button {
                id: ui.find_in(linha, "btnAceitarSugestao")?,
            },
            ignorar: Button {
                id: ui.find_in(linha, "btnIgnorarSugestao")?,
            },
        })
    }
}

/// Preenche a linha da sugestão: quem escreveu, a prévia (inteira na dica), a pasta com o ícone na
/// cor dela, o ✓ (espera enquanto algo é posto na pasta) e o ✕.
pub(crate) fn preencher_sugestao(
    ui: &mut Ui,
    form: ComponentId,
    linha: ComponentId,
    sugestao: &SugestaoNaTela,
    aceitando: bool,
) {
    let Some(l) = LinhaDaSugestao::de(ui, linha) else {
        tracing::warn!("a linha da sugestão não tem os componentes do modelo");
        return;
    };
    l.autor.set_text(ui, sugestao.autor.as_str());
    l.texto.set_text(ui, previa_da_sugestao(&sugestao.texto));
    l.texto.set_hint(ui, sugestao.texto.as_str());
    // A cor é dado do servidor; a que não for `#rrggbb` vale a do tema (doc 01 §10.17).
    let cor = if rgb_da_cor(&sugestao.cor).is_some() {
        sugestao.cor.clone()
    } else {
        "primaria".to_owned()
    };
    l.icone.set_color(ui, ColorRef::token(&cor));
    l.pasta.set_text(ui, sugestao.pasta.as_str());
    l.aceitar.set_hint(ui, dica_do_aceitar(sugestao));
    l.aceitar.set_enabled(ui, !aceitando);
    let id = sugestao.mensagem_id;
    ui.on(l.aceitar.id, "on_click", move |ui, _, _| {
        com_o_vm(ui, form, move |vm| vm.aceitar(id))
    });
    ui.on(l.ignorar.id, "on_click", move |ui, _, _| {
        com_o_vm(ui, form, move |vm| vm.ignorar(id))
    });
}

/// O texto da lista vazia, sem o campo da pasta nova à mostra (web).
fn mostrar_o_vazio(ui: &mut Ui, c: &FrmPastasComponents, vazia: bool) {
    c.lblVazio.set_visible(ui, vazia && !c.edtNovaPasta.visible(ui));
}

/// O que acontece uma vez: o pedido recusado vira o aviso com o título da ação e o texto do
/// servidor (o `avisarErro` do web).
fn ao_evento(ui: &mut Ui, evento: EventoDasPastas) {
    let EventoDasPastas::Erro { titulo, mensagem } = evento;
    if let Err(erro) = dialogos::avisar(ui, titulo, mensagem, |_| {}) {
        tracing::warn!("o aviso das pastas não abriu: {erro}");
    }
}

// --- Criar ---

/// O "+" (do handler): o campo do nome no topo, vazio e com o foco.
pub(crate) fn comecar_a_criar(ui: &mut Ui, c: &FrmPastasComponents) {
    c.edtNovaPasta.set_text(ui, "");
    c.edtNovaPasta.set_visible(ui, true);
    c.lblVazio.set_visible(ui, false);
    ui.set_focus(c.edtNovaPasta.id);
}

/// O Enter, ou o foco que saiu do campo: cria com o nome, se houver (o vazio não cria). O campo
/// some antes, para a saída do foco não criar de novo. `vazia`: a lista não tem pasta (o texto
/// dela volta).
pub(crate) fn confirmar_a_criacao(ui: &mut Ui, c: &FrmPastasComponents, vm: &PastasViewModel, vazia: bool) {
    if !c.edtNovaPasta.visible(ui) {
        return;
    }
    let nome = c.edtNovaPasta.text(ui);
    esconder_o_campo_novo(ui, c, vazia);
    vm.criar(&nome);
}

/// O Enter (`criar`) ou o Esc no nome da pasta nova, dentro do handler da tecla (veja o
/// `edtNovaPasta_key_down`): o campo some, a pasta vai (no Enter, com nome), e o foco volta ao
/// "Nova pasta". `vazia`: a lista não tem pasta (o texto dela volta).
pub(crate) fn terminar_a_criacao(
    ui: &mut Ui,
    c: &FrmPastasComponents,
    vm: Option<&PastasViewModel>,
    vazia: bool,
    criar: bool,
) {
    if !c.edtNovaPasta.visible(ui) {
        return;
    }
    let nome = c.edtNovaPasta.text(ui);
    // Escondido, o campo perde o foco, e a saída dele (o `on_exit`, que roda depois deste
    // handler) já não cria.
    esconder_o_campo_novo(ui, c, vazia);
    if criar && let Some(vm) = vm {
        vm.criar(&nome);
    }
    ui.set_focus(c.btnNovaPasta.id);
}

fn esconder_o_campo_novo(ui: &mut Ui, c: &FrmPastasComponents, vazia: bool) {
    c.edtNovaPasta.set_visible(ui, false);
    mostrar_o_vazio(ui, c, vazia && c.lstPastas.visible(ui));
}

// --- A linha ---

/// Os componentes de uma cópia da linha.
#[derive(Clone, Copy)]
struct Linha {
    pasta: Panel,
    icone: Icon,
    nome: Label,
    campo: Edit,
    compartilhada: Icon,
    quantidade: Label,
    opcoes: Button,
}

impl Linha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        Some(Self {
            pasta: Panel {
                id: ui.find_in(linha, "pnlPasta")?,
            },
            icone: Icon {
                id: ui.find_in(linha, "icnPasta")?,
            },
            nome: Label {
                id: ui.find_in(linha, "lblNomePasta")?,
            },
            campo: Edit {
                id: ui.find_in(linha, "edtRenomearPasta")?,
            },
            compartilhada: Icon {
                id: ui.find_in(linha, "icnCompartilhada")?,
            },
            quantidade: Label {
                id: ui.find_in(linha, "lblQuantidade")?,
            },
            opcoes: Button {
                id: ui.find_in(linha, "btnOpcoesPasta")?,
            },
        })
    }
}

/// Preenche a linha: o ícone na cor da pasta (sem cor, a principal do tema), o nome, as pessoas
/// da compartilhada e o número. Na minha, o "⋯" aparece no lugar do número ao passar o mouse.
pub(crate) fn preencher_pasta(
    ui: &mut Ui,
    form: ComponentId,
    linha: ComponentId,
    pasta: &PastaNaTela,
    outra_pessoa: &str,
) {
    let Some(l) = Linha::de(ui, linha) else {
        tracing::warn!("a linha da pasta não tem os componentes do modelo");
        return;
    };
    // A cor é dado do servidor; a que não for `#rrggbb` vale a do tema (doc 01 §10.17).
    let cor = if rgb_da_cor(&pasta.cor).is_some() {
        pasta.cor.clone()
    } else {
        "primaria".to_owned()
    };
    l.icone.set_color(ui, ColorRef::token(&cor));
    l.nome.set_text(ui, pasta.nome.as_str());
    l.pasta.set_hint(ui, dica_da_linha(pasta, outra_pessoa));
    l.compartilhada.set_visible(ui, pasta.compartilhada);
    l.compartilhada.set_hint(ui, dica_da_compartilhada(pasta, outra_pessoa));
    l.quantidade.set_text(ui, pasta.mensagens.to_string());
    let estilo = estilo_da_linha(ui, pasta.id);
    l.pasta.set_style(ui, estilo);
    let renomeando = interacao(ui).renomeando == Some(pasta.id);
    l.campo.set_visible(ui, renomeando);
    l.nome.set_visible(ui, !renomeando);
    mostrar_as_opcoes_da_linha(ui, form, &l, pasta.id, pasta.minha);

    let (id, minha) = (pasta.id, pasta.minha);
    // O ponteiro é de um controle só: o "⋯" fica com ele na linha, no "⋯" e no ícone de pessoas
    // (que tem dica e por isso recebe o ponteiro; o resto da linha passa para a linha).
    for alvo in [l.pasta.id, l.opcoes.id, l.compartilhada.id] {
        for evento in ["on_pointer_enter", "on_pointer_leave"] {
            ui.on(alvo, evento, move |ui, _, _| {
                mostrar_as_opcoes_da_linha(ui, form, &l, id, minha);
            });
        }
    }
    ui.on(l.opcoes.id, "on_click", move |ui, _, _| {
        abrir_o_menu(ui, form, id, l.opcoes.id);
    });
    // O clique na linha (e no ícone de pessoas, que recebe o ponteiro por causa da dica), o Enter e
    // o Espaço abrem a pasta por cima do chat (3.22; W `abrirPasta`).
    for alvo in [l.pasta.id, l.compartilhada.id] {
        ui.on(alvo, "on_click", move |ui, _, _| abrir_a_pasta(ui, form, id));
    }
    ui.on(l.pasta.id, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
        if matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador {
            if !tecla.repeat {
                abrir_a_pasta(ui, form, id);
            }
            ui.reply("handled", true);
        }
    });
    ui.on(l.campo.id, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        match tecla.key {
            Key::Enter if !tecla.repeat => {
                confirmar_o_nome(ui, form, id, l);
                ui.reply("handled", true);
            }
            // O Esc cancela só o nome: o painel fica (o X é o `cancel_button` do form).
            Key::Escape => {
                parar_de_renomear(ui, form, id, l);
                ui.set_focus(l.pasta.id);
                ui.reply("handled", true);
            }
            _ => {}
        }
    });
    ui.on(l.campo.id, "on_exit", move |ui, _, _| confirmar_o_nome(ui, form, id, l));
    // As mensagens arrastadas do chat caem aqui (7.27; o `accepts_drops` da linha no form).
    let linha_da_pasta = l.pasta;
    ui.on(l.pasta.id, "on_drag_over", move |ui, _, args| {
        sobre_a_pasta(ui, linha_da_pasta, id, args)
    });
    ui.on(l.pasta.id, "on_drag_leave", move |ui, _, _| {
        saiu_da_pasta(ui, linha_da_pasta, id)
    });
    ui.on(l.pasta.id, "on_drag_drop", move |ui, _, args| {
        soltou_na_pasta(ui, linha_da_pasta, id, args)
    });
}

/// Abre a pasta `pasta_id` do painel `form` por cima do chat, depois do clique (a pasta nova
/// tira o foco do painel). A que está sendo renomeada não abre.
fn abrir_a_pasta(ui: &mut Ui, form: ComponentId, pasta_id: i64) {
    if interacao(ui).renomeando == Some(pasta_id) {
        return;
    }
    ui.poster().post(move |ui| {
        let (Some(nucleo), Some((c, conversa_id))) = (crate::telas::nucleo(ui), aberto(ui)) else {
            return;
        };
        if c.form.id != form {
            return;
        }
        if let Err(erro) = crate::telas::pasta_aberta::ligacao::abrir(ui, &nucleo, conversa_id, pasta_id) {
            tracing::warn!("a pasta não abriu: {erro}");
        }
    });
}

/// O "⋯" da minha pasta: à mostra com o ponteiro na linha (ou nele) e com o menu dela aberto; o
/// número fica no lugar dele no resto do tempo (web, o `group-hover`).
fn mostrar_as_opcoes_da_linha(ui: &mut Ui, form: ComponentId, l: &Linha, id: i64, minha: bool) {
    let janela = ui.root_of(form);
    let sob = ui.hovered(janela);
    let estado = interacao(ui);
    let mostrar = minha
        && estado.renomeando != Some(id)
        && (sob.is_some_and(|sob| [l.pasta.id, l.opcoes.id, l.compartilhada.id].contains(&sob))
            || estado.opcoes_de == Some(id));
    l.opcoes.set_visible(ui, mostrar);
    l.quantidade.set_visible(ui, !mostrar);
}

// --- O menu da pasta ---

/// Liga os itens do menu, uma vez por painel (veja o começo do módulo): cada um age sobre a pasta
/// do menu aberto.
fn ligar_o_menu(ui: &mut Ui, c: FrmPastasComponents) {
    let form = c.form.id;
    ui.on(c.btnRenomearPasta.id, "on_click", move |ui, _, _| {
        if let Some(id) = fechar_o_menu(ui, c) {
            comecar_a_renomear(ui, form, id);
        }
    });
    ui.on(c.pnlCompartilharPasta.id, "on_click", move |ui, _, _| {
        if let Some(id) = fechar_o_menu(ui, c) {
            com_o_vm(ui, form, move |vm| vm.alternar_compartilhada(id));
        }
    });
    ui.on(c.btnExcluirPasta.id, "on_click", move |ui, _, _| {
        if let Some(id) = fechar_o_menu(ui, c) {
            confirmar_a_exclusao(ui, form, id);
        }
    });
    for (indice, bolinha) in bolinhas(&c).into_iter().enumerate() {
        let cor = CORES_PASTA[indice];
        if !cor.is_empty() {
            // As cores do web (dado, não tema: `docs/design/cores.md`); a primeira é a do tema.
            bolinha.set_fill(ui, ColorRef::token(cor));
        }
        bolinha.set_cursor(ui, CursorShape::Pointer);
        ui.on(bolinha.id, "on_click", move |ui, _, _| {
            if let Some(id) = fechar_o_menu(ui, c) {
                com_o_vm(ui, form, move |vm| vm.mudar_a_cor(id, cor));
            }
        });
    }
    // Fechou (o item, o clique fora, o Esc): o menu volta para o form, e o "⋯" da linha volta ao
    // normal.
    ui.on(c.popOpcoesPasta.id, "on_close", move |ui, _, _| {
        guardar_o_menu(ui, c);
        ui.extension::<Interacao>().opcoes_de = None;
        VirtualList::refresh(ui, c.lstPastas.id);
    });
}

fn bolinhas(c: &FrmPastasComponents) -> [Panel; 8] {
    [
        c.pnlCor0, c.pnlCor1, c.pnlCor2, c.pnlCor3, c.pnlCor4, c.pnlCor5, c.pnlCor6, c.pnlCor7,
    ]
}

/// O "⋯" da linha: o menu da pasta embaixo dele, com o item de compartilhar da pasta e o anel na
/// cor atual.
fn abrir_o_menu(ui: &mut Ui, form: ComponentId, pasta_id: i64, ancora: ComponentId) {
    let Some(c) = FrmPastas::components_of(ui, form) else {
        return;
    };
    let Some((pasta, outra_pessoa)) = ui.form_instance::<FrmPastas>(form).and_then(|frm| {
        let pasta = frm.data.pastas.iter().find(|p| p.id == pasta_id)?.clone();
        Some((pasta, frm.data.outra_pessoa.clone()))
    }) else {
        return;
    };
    if !pasta.minha {
        return;
    }
    // O texto leva o nome da outra pessoa e pode não caber: corta com reticências, e a dica tem
    // ele inteiro.
    let compartilhar = texto_do_compartilhar(&pasta, &outra_pessoa);
    c.lblCompartilharPasta.set_text(ui, compartilhar.as_str());
    c.pnlCompartilharPasta.set_hint(ui, compartilhar);
    for (indice, bolinha) in bolinhas(&c).into_iter().enumerate() {
        let atual = CORES_PASTA[indice] == pasta.cor;
        bolinha.set_stroke(ui, ColorRef::token("texto_secundario"));
        bolinha.set_stroke_width(ui, if atual { 2.0 } else { 0.0 });
    }
    ui.extension::<Interacao>().opcoes_de = Some(pasta_id);
    if let Err(erro) = Popover::popup(ui, c.popOpcoesPasta.id, ancora) {
        tracing::warn!("o menu da pasta não abriu: {erro}");
        ui.extension::<Interacao>().opcoes_de = None;
    }
}

/// Fecha o menu e devolve a pasta dele.
fn fechar_o_menu(ui: &mut Ui, c: FrmPastasComponents) -> Option<i64> {
    let id = interacao(ui).opcoes_de;
    Popover::close(ui, c.popOpcoesPasta.id);
    guardar_o_menu(ui, c);
    ui.extension::<Interacao>().opcoes_de = None;
    id
}

/// O menu fechado volta para dentro do form, escondido: na raiz da janela, ele continua preso ao
/// "⋯" que o abriu, e o próximo layout o mostraria de novo (IR-47).
fn guardar_o_menu(ui: &mut Ui, c: FrmPastasComponents) {
    let menu = c.popOpcoesPasta;
    if ui.parent(menu.id) != Some(c.form.id)
        && let Err(erro) = ui.set_parent(menu.id, Some(c.form.id))
    {
        tracing::warn!("o menu da pasta não voltou ao painel: {erro}");
    }
    menu.set_visible(ui, false);
}

/// Chama o ViewModel do painel (pelo form, que pode estar ocupado: aí vai depois).
fn com_o_vm(ui: &mut Ui, form: ComponentId, agir: impl FnOnce(&PastasViewModel) + 'static) {
    ui.with_form::<FrmPastas>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            agir(&tela.vm);
        }
    });
}

// --- Renomear ---

/// O "Renomear": o nome da linha vira um campo, com o nome todo selecionado (web).
fn comecar_a_renomear(ui: &mut Ui, form: ComponentId, pasta_id: i64) {
    let Some(c) = FrmPastas::components_of(ui, form) else {
        return;
    };
    let Some((indice, nome)) = ui.form_instance::<FrmPastas>(form).and_then(|frm| {
        let indice = frm.data.pastas.iter().position(|p| p.id == pasta_id)?;
        Some((indice, frm.data.pastas[indice].nome.clone()))
    }) else {
        return;
    };
    ui.extension::<Interacao>().renomeando = Some(pasta_id);
    VirtualList::scroll_to(ui, c.lstPastas.id, indice);
    let Some(l) = VirtualList::item(ui, c.lstPastas.id, indice).and_then(|linha| Linha::de(ui, linha)) else {
        ui.extension::<Interacao>().renomeando = None;
        return;
    };
    l.campo.set_text(ui, nome);
    l.campo.set_visible(ui, true);
    l.nome.set_visible(ui, false);
    l.opcoes.set_visible(ui, false);
    l.quantidade.set_visible(ui, true);
    ui.set_focus(l.campo.id);
    if let Some(campo) = ui.get_mut::<EditDoAylis>(l.campo.id) {
        campo.select_all();
    }
}

/// O Enter, ou o foco que saiu do campo: o nome novo vai (o vazio e o mesmo não mudam nada). O
/// campo some antes, para a saída do foco não pedir de novo.
fn confirmar_o_nome(ui: &mut Ui, form: ComponentId, pasta_id: i64, l: Linha) {
    if interacao(ui).renomeando != Some(pasta_id) {
        return;
    }
    let nome = l.campo.text(ui);
    parar_de_renomear(ui, form, pasta_id, l);
    com_o_vm(ui, form, move |vm| vm.renomear(pasta_id, &nome));
}

fn parar_de_renomear(ui: &mut Ui, form: ComponentId, pasta_id: i64, l: Linha) {
    ui.extension::<Interacao>().renomeando = None;
    l.campo.set_visible(ui, false);
    l.nome.set_visible(ui, true);
    // O ponteiro pode ter ficado na linha (sem entrar de novo, ela não avisa): o "⋯" volta. Só a
    // minha se renomeia.
    mostrar_as_opcoes_da_linha(ui, form, &l, pasta_id, true);
}

// --- Excluir ---

/// O "Excluir": a confirmação de perigo do web, e só então o pedido.
fn confirmar_a_exclusao(ui: &mut Ui, form: ComponentId, pasta_id: i64) {
    let Some((pasta, outra_pessoa)) = ui.form_instance::<FrmPastas>(form).and_then(|frm| {
        let pasta = frm.data.pastas.iter().find(|p| p.id == pasta_id)?.clone();
        Some((pasta, frm.data.outra_pessoa.clone()))
    }) else {
        return;
    };
    let confirmacao = Confirmacao::new(aylis::tr("Excluir pasta"), texto_da_exclusao(&pasta, &outra_pessoa))
        .confirmar_com(aylis::tr("Excluir"))
        .perigosa();
    let resultado = dialogos::confirmar(ui, confirmacao, move |ui, sim| {
        if sim {
            com_o_vm(ui, form, move |vm| vm.excluir(pasta_id));
        }
    });
    if let Err(erro) = resultado {
        tracing::warn!("a confirmação da exclusão não abriu: {erro}");
    }
}

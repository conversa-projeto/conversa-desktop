//! A lista de conversas no form (`forms/conversas/conversas.json`): embutir o `frmConversas` no
//! `pnlLista` da janela principal e mostrar nele o estado do [`super::ConversasViewModel`]. Os
//! handlers ficam no `src/forms/conversas.rs` (o arquivo que a IDE liga ao form).
//!
//! As linhas são cópias do modelo desenhado dentro da `lstConversas` (o `pnlLinha`): a lista
//! cria só as que estão à vista e as reaproveita ao rolar. Cada cópia é um escopo de nomes
//! próprio, então os componentes de uma linha são achados pelo nome dentro dela
//! ([`ComponentesDaLinha`]). Uma linha mostra uma conversa (`pnlItem`), o cabeçalho de uma
//! seção (`pnlSecao`), o da "Nova conversa" (`pnlSecaoNova`) ou um contato dela (`pnlContato`);
//! a altura de cada uma vem do form.
//!
//! O arraste das fixadas (2.10, CON-03): o `on_drag_over` do Aylis só vem quando o destino muda,
//! e o `on_drag_drop` não diz onde o mouse está. Por isso a linha da conversa tem, por cima, duas
//! metades que recebem (`pnlSoltarAntes` e `pnlSoltarDepois`, no `lytSoltar`), à mostra só
//! durante o arraste (fora dele, o mouse fica com a linha, e o *hover* dela continua): passar de
//! uma metade para a outra troca o destino, e soltar numa diz antes ou depois.
//!
//! As permissões de uso (2.20): sem a `grupo`, o "Novo grupo" some. Cada tela que nascer depois
//! confere as ações dela do mesmo jeito (`Nucleo::permissoes`).

use std::rc::Rc;

use aylis::controls::{Presence, VirtualList};
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::lista::{PreviaConversa, RotuloData};
use conversa_modelo::permissoes::codigo;

use super::{
    ConversasViewModel, EstadoDaLista, EventoDaLista, FalhaNaDireta, ItemContato, ItemConversa, LinhaDaLista, Presenca,
    SecaoDaLista, SinaisDaLista,
};
use crate::componentes::avatar;
use crate::componentes::dialogos::{self, Confirmacao};
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo, TextosDoEstado};
use crate::generated::{
    ActivityIndicator, Badge, Button, FrmConversas, FrmConversasComponents, Icon, Label, Layout, Panel,
};
use crate::telas::principal::texto_do_contador;
use crate::telas::{EstadoDaTela, Ponte, fotos};

/// O nome do avatar no modelo da linha (e nas cópias): o `AvatarConversa` do app, que o form não
/// cria (a IDE só conhece as classes do Aylis).
const AVATAR: &str = "avtConversa";
/// O avatar da linha do contato ("Nova conversa"), do mesmo jeito.
const AVATAR_DO_CONTATO: &str = "avtContato";

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: ConversasViewModel,
    _ponte: Ponte,
}

/// Põe um `frmConversas` dentro de `pai`, ocupando tudo, com o ViewModel e a ponte no `Data` dele,
/// e começa a carga (a cópia local e o `GET /conversas`).
pub fn embutir(ui: &mut Ui, pai: ComponentId, nucleo: &Nucleo) -> Result<FrmConversasComponents, aylis::Error> {
    let c = FrmConversas::create_in(ui, pai)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    por_o_avatar_no_modelo(ui, &c)?;
    let painel = PainelDeEstado::embutir(ui, c.pnlEstadoLista.id)?;
    let vm = ConversasViewModel::new(nucleo.clone());
    let mut ponte = Ponte::new(ui, c.form.id, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, painel, estado));
    // Sem a permissão de criar grupos, o "Novo grupo" some (2.20, GER-09; como o web).
    ponte.estado(nucleo.permissoes().de_uso().assinar(), move |ui, permissoes| {
        c.btnNovoGrupo.set_visible(ui, permissoes.pode(codigo::GRUPO));
    });
    let form = c.form.id;
    ponte.eventos(vm.eventos(), move |ui, evento| ao_evento(ui, form, evento));
    vm.iniciar();
    ui.with_form::<FrmConversas>(c.form.id, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    Ok(c)
}

/// Os sinais de agora (a presença, o digitando, o gravando) na lista aberta. Quem os manda chega
/// na 2.7 (o socket) e na 2.15 (a presença); até lá, só o exemplo da captura.
pub fn definir_sinais(ui: &mut Ui, sinais: SinaisDaLista) {
    let Some(form) = FrmConversas::components(ui).map(|c| c.form.id) else {
        return;
    };
    ui.with_form::<FrmConversas>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            tela.vm.definir_sinais(sinais);
        }
    });
}

/// O avatar do app no lugar dele no modelo (o `lytAvatar` da conversa e o `lytAvatarContato` do
/// contato), antes de a lista fazer as cópias.
fn por_o_avatar_no_modelo(ui: &mut Ui, c: &FrmConversasComponents) -> Result<(), aylis::Error> {
    for (lugar, nome) in [(c.lytAvatar.id, AVATAR), (c.lytAvatarContato.id, AVATAR_DO_CONTATO)] {
        let id = ui.create(avatar::CLASSE, Some(lugar))?;
        ui.set_name(id, nome)?;
        if let Some(base) = ui.control_mut(id) {
            base.set_align(Align::Client);
            base.set_hit_test(false);
        }
    }
    Ok(())
}

/// O clique num contato da "Nova conversa": limpa a busca (como o web) e abre a direta.
fn abrir_contato(ui: &mut Ui, form: ComponentId, contato_id: i64) {
    if let Some(c) = FrmConversas::components_of(ui, form) {
        c.edtBusca.set_text(ui, "");
    }
    ui.with_form::<FrmConversas>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            tela.vm.definir_termo("");
            tela.vm.abrir_contato(contato_id);
        }
    });
}

/// Abre a direta com `contato_id` de fora da lista (o clique numa menção do chat, 7.11; W
/// `iniciarConversaDireta`): a que existe ou uma nova, pelo mesmo caminho da "Nova conversa", com
/// o mesmo aviso se falhar, sem mexer na busca. `false`: sem a lista de conversas.
pub(crate) fn abrir_a_direta(ui: &mut Ui, contato_id: i64) -> bool {
    let Some(form) = FrmConversas::components(ui).map(|c| c.form.id) else {
        return false;
    };
    ui.with_form::<FrmConversas>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            tela.vm.abrir_contato(contato_id);
        }
    });
    true
}

/// O que acontece uma vez na lista (a ponte chama, na thread da tela).
fn ao_evento(ui: &mut Ui, form: ComponentId, evento: EventoDaLista) {
    match evento {
        // A direta já está na lista: o chat dela abre (3.2).
        EventoDaLista::DiretaAberta(id) => abrir_a_conversa(ui, id),
        EventoDaLista::FalhaNaDireta(falha) => avisar_a_falha(ui, form, falha),
    }
}

/// Abre a conversa `id` ao lado da lista (3.2, FC-300): o clique, o Enter e o Espaço na linha e a
/// direta da "Nova conversa".
fn abrir_a_conversa(ui: &mut Ui, id: i64) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if let Err(erro) = crate::telas::chat::ligacao::abrir(ui, &nucleo, id) {
        tracing::error!(%erro, "a conversa não abriu");
    }
}

/// A conversa aberta no chat (3.2; `None`: nenhuma): a linha dela fica marcada, como no web. Fica
/// guardada no form, para a linha preenchida de novo (a lista muda a cada evento) continuar
/// marcada.
pub fn marcar_a_aberta(ui: &mut Ui, aberta: Option<i64>) {
    let Some(form) = FrmConversas::components(ui).map(|c| c.form.id) else {
        return;
    };
    ui.with_form::<FrmConversas>(form, move |frm, ui| {
        if frm.data.aberta == aberta {
            return;
        }
        frm.data.aberta = aberta;
        let lista = frm.lstConversas.id;
        for indice in VirtualList::visible(ui, lista) {
            let (Some(conteudo), Some(linha)) = (frm.data.linhas.get(indice), VirtualList::item(ui, lista, indice))
            else {
                continue;
            };
            if let Some(l) = ComponentesDaLinha::de(ui, linha) {
                l.pnl_aberta.set_visible(ui, e_a_aberta(conteudo, aberta));
            }
        }
        ui.invalidate();
    });
}

/// A linha é a da conversa aberta.
fn e_a_aberta(conteudo: &LinhaDaLista, aberta: Option<i64>) -> bool {
    matches!(conteudo, LinhaDaLista::Conversa(item) if aberta == Some(item.id))
}

/// O aviso da direta que não abriu (S8), com "Tentar de novo": a nova tentativa termina a
/// incompleta, sem criar outra (2.8).
fn avisar_a_falha(ui: &mut Ui, form: ComponentId, falha: FalhaNaDireta) {
    let (titulo, mensagem) = textos_da_falha(&falha);
    let aviso = Confirmacao::new(titulo, mensagem).confirmar_com(aylis::tr("Tentar de novo"));
    let contato_id = falha.contato_id;
    let aberto = dialogos::confirmar(ui, aviso, move |ui, tentar| {
        if tentar {
            ui.with_form::<FrmConversas>(form, move |frm, _| {
                if let Some(tela) = &frm.data.tela {
                    tela.vm.abrir_contato(contato_id);
                }
            });
        }
    });
    if let Err(erro) = aberto {
        tracing::error!(%erro, "o aviso da conversa direta não abriu");
    }
}

/// O título e a mensagem do aviso da direta. A incompleta diz que a conversa foi criada.
pub fn textos_da_falha(falha: &FalhaNaDireta) -> (String, String) {
    let titulo = aylis::tr("Não foi possível abrir a conversa");
    let mensagem = match (falha.incompleta, falha.nome.trim()) {
        (false, _) => falha.erro.clone(),
        (true, "") => aylis::tr_with("A conversa foi criada, mas não ficou pronta. {0}", &[&falha.erro]),
        (true, nome) => aylis::tr_with(
            "A conversa com {0} foi criada, mas não ficou pronta. {1}",
            &[&nome, &falha.erro],
        ),
    };
    (titulo, mensagem)
}

/// Os textos do painel de estado da lista.
fn textos() -> TextosDoEstado {
    TextosDoEstado {
        vazio: aylis::tr("Nenhuma conversa ainda"),
        // A lista tem 290 px: a mensagem vai embaixo, onde quebra linha.
        erro: aylis::tr("Erro ao carregar"),
        ..TextosDoEstado::default()
    }
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela): o painel de estado ou a
/// lista. As linhas vão para o `Data` do form antes de a lista refazer as cópias (o `on_bind` lê
/// de lá).
fn mostrar(ui: &mut Ui, c: FrmConversasComponents, painel: PainelDeEstado, estado: EstadoDaLista) {
    let form = c.form.id;
    let tentar: TentarDeNovo = Rc::new(move |ui: &mut Ui| {
        ui.with_form::<FrmConversas>(form, |frm, _| {
            if let Some(tela) = &frm.data.tela {
                tela.vm.atualizar();
            }
        });
    });
    let com_conteudo = painel.mostrar(ui, &estado, &textos(), Some(tentar));
    c.pnlEstadoLista.set_visible(ui, !com_conteudo);
    c.lstConversas.set_visible(ui, com_conteudo);
    let linhas = match estado {
        EstadoDaTela::Conteudo { dados, .. } => dados,
        _ => Vec::new(),
    };
    let medidas = Alturas::do_form(ui, &c);
    let alturas: Vec<f32> = linhas.iter().map(|linha| medidas.da_linha(linha)).collect();
    let quantas = i64::try_from(linhas.len()).unwrap_or(i64::MAX);
    ui.with_form::<FrmConversas>(form, move |frm, _| frm.data.linhas = linhas);
    c.lstConversas.set_item_count(ui, quantas);
    VirtualList::set_sizer(ui, c.lstConversas.id, move |i| {
        alturas.get(i).copied().unwrap_or(medidas.item)
    });
}

/// A altura de cada tipo de linha, como desenhada no form: a da conversa é o `item_height` da
/// lista; as outras, a do painel dela e a do divisor.
#[derive(Clone, Copy)]
struct Alturas {
    item: f32,
    secao: f32,
    nova_conversa: f32,
    contato: f32,
}

impl Alturas {
    fn do_form(ui: &Ui, c: &FrmConversasComponents) -> Self {
        let divisor = c.pnlDivisorLinha.height(ui);
        let com_divisor = |painel: f64| (painel + divisor) as f32;
        Self {
            item: c.lstConversas.item_height(ui) as f32,
            secao: com_divisor(c.pnlSecao.height(ui)),
            nova_conversa: com_divisor(c.pnlSecaoNova.height(ui)),
            contato: com_divisor(c.pnlContato.height(ui)),
        }
    }

    fn da_linha(&self, linha: &LinhaDaLista) -> f32 {
        match linha {
            LinhaDaLista::Conversa(_) => self.item,
            LinhaDaLista::Secao { .. } => self.secao,
            LinhaDaLista::NovaConversa => self.nova_conversa,
            LinhaDaLista::Contato(_) => self.contato,
        }
    }
}

/// O que vem antes do texto do arraste de uma fixada (o resto é o id dela). Outro arraste que
/// passe pela lista (os da Etapa 3) não cai nas linhas.
const ARRASTE_DE_FIXADA: &str = "fixada:";

/// O arraste de uma fixada em andamento (2.10, CON-03; W `arraste`): qual é e onde a linha de
/// posição está (a conversa sob o mouse e se é a metade de baixo).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Arraste {
    pub(crate) id: i64,
    pub(crate) alvo: Option<(i64, bool)>,
}

/// O que o preenchimento de uma linha precisa além do conteúdo dela: o menu da conversa e o
/// arraste em andamento (uma linha preenchida no meio dele já aparece como as outras).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ContextoDaLinha {
    pub(crate) form: ComponentId,
    pub(crate) menu: ComponentId,
    pub(crate) arraste: Option<Arraste>,
    /// A conversa da linha sob o mouse (a que mostra o "Mais opções", 2.12).
    pub(crate) sob_o_mouse: Option<i64>,
    /// A conversa aberta no chat (3.2), com a linha marcada.
    pub(crate) aberta: Option<i64>,
}

/// O id da fixada no texto do arraste (`None`: não é o arraste de uma fixada).
fn fixada_arrastada(args: &EventArgs) -> Option<i64> {
    match args {
        EventArgs::Text(texto) => texto.strip_prefix(ARRASTE_DE_FIXADA)?.parse().ok(),
        _ => None,
    }
}

/// O índice do item da linha que contém `componente` (ou que é ele), se ela está à vista.
pub(crate) fn indice_da_linha(ui: &Ui, lista: ComponentId, componente: ComponentId) -> Option<usize> {
    let mut atual = componente;
    let linha = loop {
        let pai = ui.parent(atual)?;
        if pai == lista {
            break atual;
        }
        atual = pai;
    };
    VirtualList::visible(ui, lista)
        .into_iter()
        .find(|&i| VirtualList::item(ui, lista, i) == Some(linha))
}

/// A fixada começou a ser arrastada: as outras fixadas à vista passam a receber.
fn comecar_o_arraste(ui: &mut Ui, form: ComponentId, id: i64) {
    mudar_o_arraste(ui, form, move |arraste| *arraste = Some(Arraste { id, alvo: None }));
}

/// O arraste passou para a metade de uma linha (o `on_drag_over`, que só vem quando o destino
/// muda): a linha de posição vai para lá. Outro arraste, ou a própria fixada, não cai ali.
fn sobre_a_linha(ui: &mut Ui, form: ComponentId, alvo: i64, depois: bool, args: &EventArgs) {
    if fixada_arrastada(args).is_none_or(|id| id == alvo) {
        ui.reject_drop();
        return;
    }
    mudar_o_arraste(ui, form, move |arraste| {
        if let Some(arraste) = arraste {
            arraste.alvo = Some((alvo, depois));
        }
    });
}

/// Soltou numa metade: antes da conversa da linha, ou depois na metade de baixo (o
/// `on_drag_end` da origem limpa a marcação em seguida).
fn soltar_na_linha(ui: &mut Ui, form: ComponentId, alvo: i64, depois: bool, args: &EventArgs) {
    let Some(id) = fixada_arrastada(args).filter(|&id| id != alvo) else {
        return;
    };
    ui.with_form::<FrmConversas>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            tela.vm.mover_fixada(id, alvo, depois);
        }
    });
}

/// O arraste acabou (solto, fora ou com Esc): as linhas voltam ao normal.
fn terminar_o_arraste(ui: &mut Ui, form: ComponentId) {
    mudar_o_arraste(ui, form, |arraste| *arraste = None);
}

/// Muda o arraste guardado no form e mostra o novo nas linhas à vista.
fn mudar_o_arraste(ui: &mut Ui, form: ComponentId, mudar: impl FnOnce(&mut Option<Arraste>) + 'static) {
    ui.with_form::<FrmConversas>(form, move |frm, ui| {
        mudar(&mut frm.data.arraste);
        let lista = frm.lstConversas.id;
        for indice in VirtualList::visible(ui, lista) {
            let (Some(LinhaDaLista::Conversa(item)), Some(linha)) =
                (frm.data.linhas.get(indice), VirtualList::item(ui, lista, indice))
            else {
                continue;
            };
            if let Some(l) = ComponentesDaLinha::de(ui, linha) {
                mostrar_o_arraste(ui, &l, item, frm.data.arraste);
            }
        }
    });
}

/// O arraste na linha da conversa: a fixada arrastada fica apagada (W `opacity-50`); as outras
/// fixadas recebem (as duas metades à mostra), e a que tem o mouse mostra a linha de posição em
/// cima ou embaixo.
fn mostrar_o_arraste(ui: &mut Ui, l: &ComponentesDaLinha, item: &ItemConversa, arraste: Option<Arraste>) {
    let recebe = item.arrastavel && arraste.is_some_and(|a| a.id != item.id);
    l.lyt_soltar.set_visible(ui, recebe);
    let alvo = arraste.and_then(|a| a.alvo).filter(|_| recebe);
    l.pnl_linha_antes.set_visible(ui, alvo == Some((item.id, false)));
    l.pnl_linha_depois.set_visible(ui, alvo == Some((item.id, true)));
    let arrastada = arraste.is_some_and(|a| a.id == item.id);
    l.pnl_item
        .set_opacity(ui, if arrastada { OPACIDADE_DA_ARRASTADA } else { 1.0 });
    ui.invalidate();
}

/// A opacidade da fixada enquanto é arrastada (W `opacity-50`).
const OPACIDADE_DA_ARRASTADA: f64 = 0.5;

/// O mouse entrou numa linha de conversa (`Some`) ou saiu dela: o "Mais opções" aparece só na
/// linha sob o mouse (W `group-hover/conv`). Fica guardado no form, para a linha preenchida de
/// novo (a lista muda a cada evento) continuar com o botão.
fn mudar_o_mouse(ui: &mut Ui, form: ComponentId, conversa: Option<i64>) {
    ui.with_form::<FrmConversas>(form, move |frm, ui| {
        if frm.data.sob_o_mouse == conversa {
            return;
        }
        frm.data.sob_o_mouse = conversa;
        let lista = frm.lstConversas.id;
        for indice in VirtualList::visible(ui, lista) {
            let (Some(LinhaDaLista::Conversa(item)), Some(linha)) =
                (frm.data.linhas.get(indice), VirtualList::item(ui, lista, indice))
            else {
                continue;
            };
            if let Some(l) = ComponentesDaLinha::de(ui, linha) {
                l.btn_mais_opcoes.set_visible(ui, conversa == Some(item.id));
                // O "Abrir em nova janela" vai junto (9.6, CON-10).
                l.btn_nova_janela.set_visible(ui, conversa == Some(item.id));
            }
        }
        ui.invalidate();
    });
}

/// O "Mais opções": o menu da conversa abre embaixo do botão (o web abre no ponto do clique,
/// que fica dentro do botão). A conversa vem do botão, que está na linha.
fn abrir_o_menu_pelo_botao(ui: &mut Ui, botao: ComponentId) {
    if let Some(r) = ui.absolute_rect(botao) {
        ui.open_popup_menu(botao, PointF::new(r.x, r.y + r.height));
    }
}

/// O teclado na linha com o foco: o Shift+F10 abre o menu da conversa embaixo do começo dela
/// (doc 03 §7.4; a tecla Menu o Aylis ainda não manda, IR-36), e o Enter e o Espaço abrem a
/// conversa (3.2, FC-300).
fn teclado_na_linha(ui: &mut Ui, linha: ComponentId, id: i64, args: &EventArgs) {
    let EventArgs::Key(tecla) = args else {
        return;
    };
    let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
    if matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador {
        if !tecla.repeat {
            abrir_a_conversa(ui, id);
        }
        ui.reply("handled", true);
        return;
    }
    let menu = tecla.key == Key::F(10) && tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
    if !menu {
        return;
    }
    if let Some(r) = ui.absolute_rect(linha) {
        ui.open_popup_menu(linha, PointF::new(r.x + RECUO_DO_MENU_PELO_TECLADO, r.y + r.height));
    }
    ui.reply("handled", true);
}

/// Onde o menu aberto pelo teclado começa, a partir da borda esquerda da linha (o recuo dela).
const RECUO_DO_MENU_PELO_TECLADO: f32 = 12.0;

/// Os componentes de uma linha (uma cópia do modelo), achados pelo nome dentro dela.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ComponentesDaLinha {
    pub(crate) pnl_aberta: Panel,
    pub(crate) pnl_secao: Panel,
    pub(crate) ico_secao_fechada: Icon,
    pub(crate) ico_secao_aberta: Icon,
    pub(crate) lbl_secao: Label,
    pub(crate) pnl_secao_nova: Panel,
    pub(crate) pnl_contato: Panel,
    pub(crate) avatar_do_contato: ComponentId,
    pub(crate) lbl_contato: Label,
    pub(crate) pnl_item: Panel,
    pub(crate) btn_mais_opcoes: Button,
    pub(crate) btn_nova_janela: Button,
    pub(crate) avatar: ComponentId,
    pub(crate) lbl_titulo: Label,
    pub(crate) lbl_hora: Label,
    pub(crate) ico_fixada: Icon,
    pub(crate) pnl_arquivada: Panel,
    pub(crate) ico_grupo: Icon,
    pub(crate) lbl_previa: Label,
    pub(crate) bdg_nao_lidas: Badge,
    pub(crate) act_digitando: ActivityIndicator,
    pub(crate) act_gravando: ActivityIndicator,
    pub(crate) lyt_soltar: Layout,
    pub(crate) pnl_soltar_antes: Panel,
    pub(crate) pnl_soltar_depois: Panel,
    pub(crate) pnl_linha_antes: Panel,
    pub(crate) pnl_linha_depois: Panel,
}

impl ComponentesDaLinha {
    /// Os componentes da linha `linha`; `None` se falta algum (o form mudou sem o código).
    pub(crate) fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            pnl_aberta: Panel {
                id: achar("pnlAberta")?,
            },
            pnl_secao: Panel { id: achar("pnlSecao")? },
            ico_secao_fechada: Icon {
                id: achar("icoSecaoFechada")?,
            },
            ico_secao_aberta: Icon {
                id: achar("icoSecaoAberta")?,
            },
            lbl_secao: Label { id: achar("lblSecao")? },
            pnl_secao_nova: Panel {
                id: achar("pnlSecaoNova")?,
            },
            pnl_contato: Panel {
                id: achar("pnlContato")?,
            },
            avatar_do_contato: achar(AVATAR_DO_CONTATO)?,
            lbl_contato: Label {
                id: achar("lblContato")?,
            },
            pnl_item: Panel { id: achar("pnlItem")? },
            btn_mais_opcoes: Button {
                id: achar("btnMaisOpcoes")?,
            },
            btn_nova_janela: Button {
                id: achar("btnNovaJanela")?,
            },
            avatar: achar(AVATAR)?,
            lbl_titulo: Label {
                id: achar("lblTitulo")?,
            },
            lbl_hora: Label { id: achar("lblHora")? },
            ico_fixada: Icon {
                id: achar("icoFixada")?,
            },
            pnl_arquivada: Panel {
                id: achar("pnlArquivada")?,
            },
            ico_grupo: Icon { id: achar("icoGrupo")? },
            lbl_previa: Label {
                id: achar("lblPrevia")?,
            },
            bdg_nao_lidas: Badge {
                id: achar("bdgNaoLidas")?,
            },
            act_digitando: ActivityIndicator {
                id: achar("actDigitando")?,
            },
            act_gravando: ActivityIndicator {
                id: achar("actGravando")?,
            },
            lyt_soltar: Layout {
                id: achar("lytSoltar")?,
            },
            pnl_soltar_antes: Panel {
                id: achar("pnlSoltarAntes")?,
            },
            pnl_soltar_depois: Panel {
                id: achar("pnlSoltarDepois")?,
            },
            pnl_linha_antes: Panel {
                id: achar("pnlLinhaAntes")?,
            },
            pnl_linha_depois: Panel {
                id: achar("pnlLinhaDepois")?,
            },
        })
    }
}

/// Preenche a linha `linha` da lista com `conteudo` (o `on_bind`). Os cliques (o do cabeçalho,
/// que abre e fecha a seção, e o do contato, que abre a direta) e o arraste da fixada são ligados
/// a cada preenchimento: a cópia não leva as closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher(ui: &mut Ui, contexto: ContextoDaLinha, linha: ComponentId, conteudo: &LinhaDaLista) {
    let form = contexto.form;
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha da lista de conversas não tem os componentes do modelo");
        return;
    };
    // Só o painel do tipo da linha fica à mostra.
    let painel = match conteudo {
        LinhaDaLista::Secao { .. } => l.pnl_secao,
        LinhaDaLista::NovaConversa => l.pnl_secao_nova,
        LinhaDaLista::Contato(_) => l.pnl_contato,
        LinhaDaLista::Conversa(_) => l.pnl_item,
    };
    for outro in [l.pnl_secao, l.pnl_secao_nova, l.pnl_contato, l.pnl_item] {
        outro.set_visible(ui, outro.id == painel.id);
    }
    l.pnl_aberta.set_visible(ui, e_a_aberta(conteudo, contexto.aberta));
    match conteudo {
        LinhaDaLista::Secao { secao, quantas, aberta } => {
            l.ico_secao_fechada.set_visible(ui, !aberta);
            l.ico_secao_aberta.set_visible(ui, *aberta);
            l.lbl_secao.set_text(ui, texto_da_secao(*secao, *quantas));
            let secao = *secao;
            ui.on(l.pnl_secao.id, "on_click", move |ui, _, _| {
                ui.with_form::<FrmConversas>(form, move |frm, _| {
                    if let Some(tela) = &frm.data.tela {
                        tela.vm.alternar(secao);
                    }
                });
            });
        }
        LinhaDaLista::NovaConversa => {}
        LinhaDaLista::Contato(contato) => {
            preencher_contato(ui, &l, contato);
            let id = contato.id;
            ui.on(l.pnl_contato.id, "on_click", move |ui, _, _| {
                abrir_contato(ui, form, id)
            });
        }
        LinhaDaLista::Conversa(item) => {
            preencher_item(ui, &l, item);
            ligar_o_menu_e_o_arraste(ui, &l, item, contexto);
        }
    }
}

/// O menu da conversa e o arraste da fixada. O menu abre pelo clique direito (no ponto, e o Aylis
/// o recua para caber na janela), pelo "Mais opções" que aparece com o mouse sobre a linha e pelo
/// Shift+F10 na linha com o foco (2.12, CON-05); o Esc, o clique fora e a perda do foco o fecham.
/// A arquivada também tem menu, só com o "Desarquivar" (2.11; quem escolhe os itens é o
/// `on_popup`). Só a fixada sem termo arrasta; as metades dela recebem as outras fixadas.
fn ligar_o_menu_e_o_arraste(ui: &mut Ui, l: &ComponentesDaLinha, item: &ItemConversa, contexto: ContextoDaLinha) {
    // Pelo id: o nome do menu não está no escopo da cópia da linha.
    if let Some(base) = ui.control_mut(l.pnl_item.id) {
        base.set_popup_menu(Some(contexto.menu));
    }
    l.pnl_item.set_draggable(ui, item.arrastavel);
    mostrar_o_arraste(ui, l, item, contexto.arraste);
    let (form, id, arrastavel) = (contexto.form, item.id, item.arrastavel);
    l.btn_mais_opcoes.set_visible(ui, contexto.sob_o_mouse == Some(id));
    l.btn_nova_janela.set_visible(ui, contexto.sob_o_mouse == Some(id));
    // O Aylis dá o *hover* só ao controle sob o mouse: sair da linha para o botão é um
    // `on_pointer_leave` da linha seguido do `on_pointer_enter` do botão, no mesmo movimento.
    for alvo in [l.pnl_item.id, l.btn_mais_opcoes.id, l.btn_nova_janela.id] {
        ui.on(alvo, "on_pointer_enter", move |ui, _, _| {
            mudar_o_mouse(ui, form, Some(id))
        });
        ui.on(alvo, "on_pointer_leave", move |ui, _, _| mudar_o_mouse(ui, form, None));
    }
    let botao = l.btn_mais_opcoes.id;
    ui.on(botao, "on_click", move |ui, _, _| abrir_o_menu_pelo_botao(ui, botao));
    // "Abrir em nova janela" (9.6, CON-10; W `ChatSidebar.vue`, o `popout`): depois do clique.
    ui.on(l.btn_nova_janela.id, "on_click", move |ui, _, _| {
        ui.poster()
            .post(move |ui| crate::telas::janela_conversa::ligacao::abrir_da_lista(ui, id));
    });
    let linha = l.pnl_item.id;
    ui.on(linha, "on_click", move |ui, _, _| abrir_a_conversa(ui, id));
    ui.on(linha, "on_key_down", move |ui, _, args| {
        teclado_na_linha(ui, linha, id, args)
    });
    let titulo = item.titulo.clone();
    ui.on(l.pnl_item.id, "on_drag_start", move |ui, _, _| {
        if arrastavel {
            ui.begin_drag(format!("{ARRASTE_DE_FIXADA}{id}"), titulo.clone());
            comecar_o_arraste(ui, form, id);
        }
    });
    ui.on(l.pnl_item.id, "on_drag_end", move |ui, _, _| {
        terminar_o_arraste(ui, form)
    });
    for (metade, depois) in [(l.pnl_soltar_antes, false), (l.pnl_soltar_depois, true)] {
        ui.on(metade.id, "on_drag_over", move |ui, _, args| {
            sobre_a_linha(ui, form, id, depois, args)
        });
        ui.on(metade.id, "on_drag_drop", move |ui, _, args| {
            soltar_na_linha(ui, form, id, depois, args)
        });
    }
}

fn preencher_contato(ui: &mut Ui, l: &ComponentesDaLinha, contato: &ItemContato) {
    l.lbl_contato.set_text(ui, contato.nome.as_str());
    // A foto (se o contato tiver), senão a inicial, e a bolinha (como o web, PRE-01). A linha
    // reaproveitada troca a foto sempre: a da cópia é a do contato de antes.
    let foto = contato.foto.as_deref().and_then(|id| fotos::foto(ui, id));
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(l.avatar_do_contato) {
        a.display_name = contato.nome.clone();
        a.emoji = String::new();
        a.presence = presenca_do_avatar(contato.presenca);
        a.set_foto(foto);
    }
    ui.invalidate();
}

/// A bolinha no avatar do Aylis: verde (`Online`), amarela (`Away`) ou nenhuma. Também a dos
/// participantes do grupo.
pub(crate) fn presenca_do_avatar(presenca: Presenca) -> Presence {
    match presenca {
        Presenca::Nenhuma => Presence::None,
        Presenca::Ativo => Presence::Online,
        Presenca::Ausente => Presence::Away,
    }
}

fn preencher_item(ui: &mut Ui, l: &ComponentesDaLinha, item: &ItemConversa) {
    l.lbl_titulo.set_text(ui, item.titulo.as_str());
    l.lbl_titulo.set_bold(ui, item.nao_lidas > 0);
    l.lbl_hora
        .set_text(ui, item.rotulo.as_ref().map(texto_do_rotulo).unwrap_or_default());
    l.ico_grupo.set_visible(ui, item.grupo);
    l.ico_fixada.set_visible(ui, item.fixada);
    l.pnl_arquivada.set_visible(ui, item.etiqueta_arquivada);
    l.lbl_previa.set_text(ui, texto_da_previa(&item.previa));
    match texto_do_contador(i64::from(item.nao_lidas)) {
        Some(numero) => {
            l.bdg_nao_lidas.set_text(ui, numero);
            l.bdg_nao_lidas.set_visible(ui, true);
        }
        None => l.bdg_nao_lidas.set_visible(ui, false),
    }
    l.act_gravando.set_visible(ui, item.gravando);
    l.act_gravando.set_active(ui, item.gravando);
    l.act_digitando.set_visible(ui, item.digitando);
    l.act_digitando.set_active(ui, item.digitando);
    // O avatar (CON-01, CON-15; W `avatarConversa`): a foto da pessoa ou a imagem do grupo, senão
    // o emoji do grupo ou a inicial, e a bolinha. A foto é trocada sempre (também para nenhuma):
    // a linha reaproveitada ao rolar ficaria com a da conversa de antes.
    let foto = item.foto.as_deref().and_then(|id| fotos::foto(ui, id));
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(l.avatar) {
        a.display_name = item.titulo.clone();
        a.emoji = item.emoji.clone().unwrap_or_default();
        a.presence = presenca_do_avatar(item.presenca);
        a.set_foto(foto);
    }
    ui.invalidate();
}

/// A foto `identificador` chegou ([`fotos`]): as linhas à vista com ela (a conversa ou o contato)
/// a recebem.
pub(crate) fn foto_chegou(ui: &mut Ui, identificador: &str) {
    let Some(form) = FrmConversas::components(ui).map(|c| c.form.id) else {
        return;
    };
    let identificador = identificador.to_owned();
    ui.with_form::<FrmConversas>(form, move |frm, ui| {
        let lista = frm.lstConversas.id;
        for indice in VirtualList::visible(ui, lista) {
            let (Some(conteudo), Some(linha)) = (frm.data.linhas.get(indice), VirtualList::item(ui, lista, indice))
            else {
                continue;
            };
            let Some(l) = ComponentesDaLinha::de(ui, linha) else {
                continue;
            };
            let avatar = match conteudo {
                LinhaDaLista::Conversa(item) if item.foto.as_deref() == Some(identificador.as_str()) => l.avatar,
                LinhaDaLista::Contato(contato) if contato.foto.as_deref() == Some(identificador.as_str()) => {
                    l.avatar_do_contato
                }
                _ => continue,
            };
            let foto = fotos::foto(ui, &identificador);
            if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(avatar) {
                a.set_foto(foto);
            }
        }
        ui.invalidate();
    });
}

/// "Chamadas (N)" ou "Arquivadas (N)" (o form põe em maiúsculas, como o web).
pub fn texto_da_secao(secao: SecaoDaLista, quantas: usize) -> String {
    match secao {
        SecaoDaLista::Chamadas => aylis::tr_with("Chamadas ({0})", &[&quantas]),
        SecaoDaLista::Arquivadas => aylis::tr_with("Arquivadas ({0})", &[&quantas]),
    }
}

/// A segunda linha do item (os textos do Kotlin).
pub fn texto_da_previa(previa: &PreviaConversa) -> String {
    match previa {
        PreviaConversa::SemMensagens => aylis::tr("Sem mensagens"),
        PreviaConversa::Imagem => aylis::tr("Imagem"),
        PreviaConversa::Figurinha => aylis::tr("Figurinha"),
        PreviaConversa::Votacao => aylis::tr("📊 Votação"),
        PreviaConversa::SemTexto => aylis::tr("Anexo ou chamada"),
        PreviaConversa::Texto(texto) => texto.clone(),
    }
}

/// O rótulo da hora do item.
pub fn texto_do_rotulo(rotulo: &RotuloData) -> String {
    match rotulo {
        RotuloData::Hora(hora) => hora.clone(),
        RotuloData::Ontem => aylis::tr("Ontem"),
        RotuloData::Data(data) => data.clone(),
    }
}

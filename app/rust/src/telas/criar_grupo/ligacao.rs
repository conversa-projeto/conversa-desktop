//! O "Criar grupo" no form (`forms/criar_grupo/criar_grupo.json`): abrir por cima da janela
//! (modal) e mostrar nele o estado do [`super::CriarGrupoViewModel`]. Os handlers ficam no
//! `src/forms/criar_grupo.rs`.
//!
//! A lista dos contatos é como a das conversas: as linhas são cópias do modelo desenhado dentro da
//! `lstMembros` (o `pnlLinhaMembro`), e os componentes de uma linha são achados pelo nome dentro
//! dela. O clique na linha e o Espaço nela (a linha recebe o foco pelo Tab) marcam e desmarcam; a
//! caixinha só mostra.
//!
//! O avatar do grupo (2.23) é o mesmo `AvatarConversa`, no `lytAvatarDoGrupo`, com a inicial do
//! nome (ou o emoji escolhido). O seletor de emoji (o `EmojiPicker` do Aylis) recebe o foco ao abrir:
//! as letras vão para a busca dele.

use std::sync::Arc;

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_dados::Nucleo;

use super::{AvisoDoGrupo, ContatoParaMarcar, CriarGrupoViewModel, EstadoDoGrupo, EventoDoGrupo};
use crate::componentes::{avatar, seletor_de_emojis};
use crate::generated::{CheckBox, FrmCriarGrupo, FrmCriarGrupoComponents, Label, Panel};
use crate::telas::Ponte;

/// O nome do avatar no modelo da linha (e nas cópias): o `AvatarConversa` do app, que o form não
/// cria (a IDE só conhece as classes do Aylis).
const AVATAR: &str = "avtMembro";
/// O nome do avatar do grupo, no alto.
const AVATAR_DO_GRUPO: &str = "avtGrupo";

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: CriarGrupoViewModel,
    _ponte: Ponte,
}

/// Abre o "Criar grupo" por cima da janela, com o foco no nome. O Esc, o "Cancelar" e o X fecham
/// sem criar; o grupo pronto fecha a janela e abre ao lado da lista (3.2). Devolve o form aberto.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo) -> Result<ComponentId, aylis::Error> {
    let form = ui.create_form_instance("frmCriarGrupo")?;
    let Some(c) = FrmCriarGrupo::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A janela de criar grupo não abriu.").into());
    };
    if let Err(erro) = por_o_avatar_no_modelo(ui, &c) {
        ui.free(form);
        return Err(erro);
    }
    let vm = CriarGrupoViewModel::new(nucleo.clone());
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, estado));
    ponte.eventos(vm.eventos(), move |ui, evento| match evento {
        EventoDoGrupo::Criado(id) => {
            ui.set_modal_result(form, ModalResult::Ok);
            abrir_o_grupo_criado(ui, id);
        }
    });
    ui.with_form::<FrmCriarGrupo>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    ui.show_modal(form, move |ui, _| {
        ui.free(form);
    })?;
    ui.set_focus(c.edtNome.id);
    Ok(form)
}

/// O grupo que acabou de ficar pronto (a lista já o tem: o núcleo recarrega antes) abre no chat
/// (3.2, FC-300).
fn abrir_o_grupo_criado(ui: &mut Ui, id: i64) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if let Err(erro) = crate::telas::chat::ligacao::abrir(ui, &nucleo, id) {
        tracing::error!(%erro, "o grupo criado não abriu");
    }
}

/// O avatar do app nos lugares dele: o do grupo, no alto, e o do modelo da linha, antes de a
/// lista fazer as cópias.
fn por_o_avatar_no_modelo(ui: &mut Ui, c: &FrmCriarGrupoComponents) -> Result<(), aylis::Error> {
    for (lugar, nome) in [(c.lytAvatarDoGrupo.id, AVATAR_DO_GRUPO), (c.lytAvatarMembro.id, AVATAR)] {
        let id = ui.create(avatar::CLASSE, Some(lugar))?;
        ui.set_name(id, nome)?;
        if let Some(base) = ui.control_mut(id) {
            base.set_align(Align::Client);
            base.set_hit_test(false);
        }
    }
    Ok(())
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela). Criando, tudo fica travado;
/// com o grupo criado sem todos, o nome e a lista ficam como estão, e o botão vira "Tentar de
/// novo".
fn mostrar(ui: &mut Ui, c: FrmCriarGrupoComponents, estado: EstadoDoGrupo) {
    let livre = !estado.criando && !estado.incompleto;
    c.edtNome.set_enabled(ui, livre);
    c.edtFiltro.set_enabled(ui, !estado.criando);
    c.btnCriar.set_enabled(ui, !estado.criando);
    c.btnCriar.set_text(ui, texto_do_botao(&estado));
    mostrar_o_avatar(ui, &c, &estado);
    match &estado.aviso {
        Some(aviso) => {
            c.lblErro.set_text(ui, texto_do_aviso(aviso));
            c.pnlErro.set_visible(ui, true);
        }
        None => c.pnlErro.set_visible(ui, false),
    }
    let vazia = estado.contatos.is_empty();
    c.lblNenhumContato.set_visible(ui, vazia);
    c.lstMembros.set_visible(ui, !vazia);
    let quantos = i64::try_from(estado.contatos.len()).unwrap_or(i64::MAX);
    let contatos = estado.contatos;
    ui.with_form::<FrmCriarGrupo>(c.form.id, move |frm, _| frm.data.contatos = contatos);
    c.lstMembros.set_item_count(ui, quantos);
    // A marca mudou sem mudar a quantidade: as linhas à vista são preenchidas de novo.
    VirtualList::refresh(ui, c.lstMembros.id);
}

/// A prévia que o avatar do grupo mostra (uma janela "Criar grupo" por vez): troca só quando o
/// JPEG muda, para a imagem não ser lida de novo a cada estado.
#[derive(Default)]
struct PreviaNoAvatar(Option<Arc<[u8]>>);

/// O avatar do grupo (a prévia da imagem, o emoji ou a inicial), o "Imagem" e o "Emoji" (travados
/// criando ou com a imagem sendo recortada), o "Remover" (com o emoji ou a imagem) e o seletor, que
/// recebe o foco ao abrir.
fn mostrar_o_avatar(ui: &mut Ui, c: &FrmCriarGrupoComponents, estado: &EstadoDoGrupo) {
    let mesma = match (&ui.extension::<PreviaNoAvatar>().0, &estado.foto) {
        (None, None) => true,
        (Some(antes), Some(agora)) => Arc::ptr_eq(antes, agora),
        _ => false,
    };
    if !mesma {
        ui.extension::<PreviaNoAvatar>().0 = estado.foto.clone();
    }
    if let Some(id) = ui.find_in(c.lytAvatarDoGrupo.id, AVATAR_DO_GRUPO)
        && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
    {
        a.display_name = estado.nome_do_avatar.clone();
        a.emoji = estado.emoji.clone().unwrap_or_default();
        if !mesma || a.tem_foto() != estado.foto.is_some() {
            a.set_foto(estado.foto.as_ref().map(|jpeg| Image::encoded(jpeg.to_vec())));
        }
    }
    let livre = !estado.criando && !estado.preparando_imagem;
    c.btnImagem.set_enabled(ui, livre);
    c.btnEmoji.set_enabled(ui, livre);
    c.btnRemoverAvatar
        .set_visible(ui, estado.emoji.is_some() || estado.foto.is_some());
    c.btnRemoverAvatar.set_enabled(ui, !estado.criando);
    let abriu = estado.escolhendo_emoji && !c.pkrEmoji.visible(ui);
    // O seletor que fecha com o foco nele devolve o foco ao "Emoji" (senão ficaria em ninguém).
    let fechou_com_o_foco =
        !estado.escolhendo_emoji && c.pkrEmoji.visible(ui) && ui.focused(c.form.id) == Some(c.pkrEmoji.id);
    c.pkrEmoji.set_visible(ui, estado.escolhendo_emoji);
    if abriu {
        // Os "Recentes" de todos os seletores (7.28).
        seletor_de_emojis::preparar(ui, c.pkrEmoji);
        ui.set_focus(c.pkrEmoji.id);
    } else if fechou_com_o_foco {
        ui.set_focus(c.btnEmoji.id);
    }
}

/// "Criar", "Criando..." ou, com o grupo criado sem todos, "Tentar de novo".
pub fn texto_do_botao(estado: &EstadoDoGrupo) -> String {
    if estado.criando {
        aylis::tr("Criando...")
    } else if estado.incompleto {
        aylis::tr("Tentar de novo")
    } else {
        aylis::tr("Criar")
    }
}

/// O texto do aviso, com os do web nas conferências. No grupo incompleto, quem ficou de fora.
pub fn texto_do_aviso(aviso: &AvisoDoGrupo) -> String {
    match aviso {
        AvisoDoGrupo::SemNome => aylis::tr("Informe o nome do grupo."),
        AvisoDoGrupo::SemMembros => aylis::tr("Selecione ao menos um usuário."),
        AvisoDoGrupo::NaoCriado(erro) | AvisoDoGrupo::Imagem(erro) => erro.clone(),
        AvisoDoGrupo::Incompleto { de_fora, erro } => match de_fora.as_slice() {
            [] => aylis::tr_with("O grupo foi criado, mas não ficou pronto. {0}", &[erro]),
            [um] => aylis::tr_with("O grupo foi criado, mas {0} ficou de fora. {1}", &[um, erro]),
            [antes @ .., ultimo] => {
                let nomes = aylis::tr_with("{0} e {1}", &[&antes.join(", "), ultimo]);
                aylis::tr_with("O grupo foi criado, mas {0} ficaram de fora. {1}", &[&nomes, erro])
            }
        },
    }
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDaLinha {
    pnl_membro: Panel,
    chk_membro: CheckBox,
    avatar: ComponentId,
    lbl_membro: Label,
}

impl ComponentesDaLinha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            pnl_membro: Panel {
                id: achar("pnlMembro")?,
            },
            chk_membro: CheckBox {
                id: achar("chkMembro")?,
            },
            avatar: achar(AVATAR)?,
            lbl_membro: Label {
                id: achar("lblMembro")?,
            },
        })
    }
}

/// Preenche a linha `linha` com o contato (o `on_bind`). O clique e o Espaço são ligados a cada
/// preenchimento: a cópia não leva as closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher(ui: &mut Ui, form: ComponentId, linha: ComponentId, contato: &ContatoParaMarcar) {
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha do criar grupo não tem os componentes do modelo");
        return;
    };
    l.lbl_membro.set_text(ui, contato.nome.as_str());
    l.chk_membro.set_checked(ui, contato.marcado);
    // A inicial (como o web). A foto chega na Etapa 4.
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(l.avatar) {
        a.display_name = contato.nome.clone();
        a.emoji = String::new();
    }
    let id = contato.id;
    ui.on(l.pnl_membro.id, "on_click", move |ui, _, _| alternar(ui, form, id));
    ui.on(l.pnl_membro.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Space
            && !tecla.repeat
        {
            alternar(ui, form, id);
            ui.reply("handled", true);
        }
    });
    ui.invalidate();
}

/// Marca ou desmarca o contato `id`.
fn alternar(ui: &mut Ui, form: ComponentId, id: i64) {
    ui.with_form::<FrmCriarGrupo>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            tela.vm.alternar(id);
        }
    });
}

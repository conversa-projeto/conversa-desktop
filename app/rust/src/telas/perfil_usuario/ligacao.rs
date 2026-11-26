//! A janela do perfil de outra pessoa no form (`forms/perfil_usuario/perfil_usuario.json`, o
//! `frmPerfilUsuario`), por cima da janela principal (modal), como o `UserInfoModal.vue` do web:
//!
//! - abre pelo avatar do cabeçalho da direta ([`abrir`]); no grupo, o avatar continua abrindo o
//!   "Dados do grupo" (2.14);
//! - a foto fica num `AvatarConversa` posto pelo código no `lytFotoUsuario` (a IDE não conhece a
//!   classe do app), com a inicial até a foto chegar pelos downloads (4.5), como no Perfil (8.7);
//! - o ×, o Esc e o fechar da janela só fecham; o "Ligar" fecha e liga na direta (o mesmo
//!   caminho do "Chamada de voz" do cabeçalho, 6.6);
//! - o chat que fecha (outra conversa, o fim da sessão) fecha a janela: ela é modal e ficaria por
//!   cima do login.

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::{LADO_DO_AVATAR, Nucleo};
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::perfil_usuario::ficha_da_conversa;
use conversa_modelo::permissoes::codigo;

use super::{PerfilNaTela, perfil_na_tela};
use crate::componentes::avatar::{self, AvatarConversa};
use crate::generated::{FrmPerfilUsuario, FrmPerfilUsuarioComponents};
use crate::telas::chat::midia::OrigemDoAnexo;
use crate::telas::chat::miniaturas;
use crate::telas::dados_do_grupo::identificador_da_imagem;

/// O avatar da janela, no `lytFotoUsuario`.
const AVATAR_DO_USUARIO: &str = "avtPerfilUsuario";

/// As alturas da janela fora das linhas dos dados (as de `forms/perfil_usuario/perfil_usuario.json`):
/// o padding (12 + 20), o × (32), o avatar (160), o nome com a margem (12 + 28) e a margem do
/// quadro dos dados (16).
const ALTURA_FORA_DOS_DADOS: f64 = 12.0 + 20.0 + 32.0 + 160.0 + 12.0 + 28.0 + 16.0;
/// Uma linha dos dados (56) e o divisor de cima dela (1).
const ALTURA_DA_LINHA: f64 = 56.0 + 1.0;
/// A borda do quadro dos dados, em cima e embaixo.
const BORDA_DO_QUADRO: f64 = 2.0;
/// A faixa dos botões com a margem dela (16 + 36).
const ALTURA_DOS_BOTOES: f64 = 16.0 + 36.0;

/// A janela aberta agora e a conversa dela, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<(ComponentId, i64)>);

/// A janela do perfil aberta, com a conversa dela (para os testes e para não abrir duas).
pub fn aberta(ui: &Ui) -> Option<(FrmPerfilUsuarioComponents, i64)> {
    let (form, conversa_id) = ui.extension_ref::<JanelaAberta>()?.0?;
    let c = FrmPerfilUsuario::components_of(ui, form)?;
    Some((c, conversa_id))
}

/// Fecha a janela aberta sem fazer nada (o chat dela fechou). Dentro de um evento, ela fecha quando
/// ele termina.
pub fn fechar(ui: &mut Ui) {
    if let Some((c, _)) = aberta(ui) {
        ui.set_modal_result(c.form.id, ModalResult::Cancel);
    }
}

/// O avatar do cabeçalho da direta `conversa_id` (do handler do chat): o [`abrir`] com o núcleo do
/// app. Sem o núcleo, nada.
pub fn abrir_da_direta(ui: &mut Ui, conversa_id: i64) -> Result<(), aylis::Error> {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return Ok(());
    };
    abrir(ui, &nucleo, conversa_id).map(drop)
}

/// Abre o perfil do outro da direta `conversa_id`. No grupo, ou sem a conversa na lista, nada
/// (`None`). Já aberta, fica. Devolve o form aberto.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<Option<ComponentId>, aylis::Error> {
    if let Some((c, _)) = aberta(ui) {
        return Ok(Some(c.form.id));
    }
    let Some(conversa) = nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|conversa| conversa.id == conversa_id)
    else {
        return Ok(None);
    };
    let contatos = nucleo.contatos().map(|c| c.outros()).unwrap_or_default();
    let Some(ficha) = ficha_da_conversa(&conversa, &contatos) else {
        return Ok(None);
    };
    let pode_ligar = nucleo.permissoes().de_uso().atual().pode(codigo::CHAMADA_AUDIO);
    let perfil = perfil_na_tela(&ficha, pode_ligar, conversa_registro::fuso_local);
    let form = ui.create_form_instance("frmPerfilUsuario")?;
    let Some(c) = FrmPerfilUsuario::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("O perfil não abriu.").into());
    };
    if let Err(erro) = por_o_avatar(ui, &c) {
        ui.free(form);
        return Err(erro);
    }
    mostrar(ui, &c, &perfil);
    ui.show_modal(form, move |ui, resultado| {
        let guardada = ui.extension::<JanelaAberta>();
        if guardada.0.is_some_and(|(f, _)| f == form) {
            guardada.0 = None;
        }
        ui.free(form);
        ao_fechar(ui, conversa_id, resultado);
    })?;
    ui.extension::<JanelaAberta>().0 = Some((form, conversa_id));
    // O foco no ×: um Enter sem pensar fecha, e não liga para ninguém.
    ui.set_focus(c.btnFecharPerfilUsuario.id);
    if let Some(identificador) = ficha.avatar_url.as_ref().and_then(identificador_da_imagem) {
        baixar_a_foto(ui, form, identificador);
    }
    Ok(Some(form))
}

/// O que o botão que fechou pede: o "Ligar" (`yes`) liga na direta, depois do fechar (como o
/// "Chamada de voz" do cabeçalho, que liga depois do clique); o "Ver anexos" (`ok`) é a 8.15; o
/// resto só fecha.
fn ao_fechar(ui: &mut Ui, conversa_id: i64, resultado: ModalResult) {
    match resultado {
        ModalResult::Yes => {
            ui.poster().post(move |ui| {
                crate::telas::chamada::ligar_na_conversa(ui, conversa_id, TipoChamada::Audio);
            });
        }
        // A tela dos anexos da conversa (8.15) ainda não existe: o botão fica escondido
        // (`super::COM_OS_ANEXOS_DA_CONVERSA`).
        ModalResult::Ok => tracing::debug!(conversa = conversa_id, "os anexos da conversa ainda não abrem"),
        _ => {}
    }
}

/// O avatar redondo, com a inicial e a foto: a classe do Conversa, posta pelo código. O fundo da
/// inicial fica o `avatar_fundo` dele: a janela é da `superficie`, e o círculo aparece (no Perfil,
/// 8.7, o quadro é do `fundo`, a mesma cor, e lá o fundo do avatar muda).
fn por_o_avatar(ui: &mut Ui, c: &FrmPerfilUsuarioComponents) -> Result<(), aylis::Error> {
    let id = ui.create(avatar::CLASSE, Some(c.lytFotoUsuario.id))?;
    ui.set_name(id, AVATAR_DO_USUARIO)?;
    if let Some(base) = ui.control_mut(id) {
        base.set_align(Align::Client);
        base.set_hit_test(false);
    }
    Ok(())
}

fn o_avatar<'a>(ui: &'a mut Ui, c: &FrmPerfilUsuarioComponents) -> Option<&'a mut AvatarConversa> {
    let id = ui.find_in(c.lytFotoUsuario.id, AVATAR_DO_USUARIO)?;
    ui.get_mut::<AvatarConversa>(id)
}

/// O perfil na janela: o nome (também no avatar, para a inicial), os dados ("Não informado" no
/// terciário, como o Kotlin), a linha "Usuário desde" só com a data, os botões que valem e a altura
/// da janela, que acompanha as linhas e os botões à mostra.
fn mostrar(ui: &mut Ui, c: &FrmPerfilUsuarioComponents, perfil: &PerfilNaTela) {
    if let Some(a) = o_avatar(ui, c) {
        a.display_name = perfil.nome.clone();
        a.emoji = String::new();
        a.set_foto(None);
    }
    c.lblNomeUsuario.set_text(ui, perfil.nome.as_str());
    c.lblEmailUsuario.set_text(ui, perfil.email.as_str());
    c.lblEmailUsuario
        .set_text_color(ui, ColorRef::token(cor_do_dado(perfil.email_informado)));
    c.lblTelefoneUsuario.set_text(ui, perfil.telefone.as_str());
    c.lblTelefoneUsuario
        .set_text_color(ui, ColorRef::token(cor_do_dado(perfil.telefone_informado)));
    let com_desde = perfil.desde.is_some();
    c.pnlDivisorTelefoneUsuario.set_visible(ui, com_desde);
    c.lytDesdeUsuario.set_visible(ui, com_desde);
    c.lblDesdeUsuario.set_text(ui, perfil.desde.clone().unwrap_or_default());
    c.btnLigarUsuario.set_visible(ui, perfil.ligar);
    c.btnVerAnexosUsuario.set_visible(ui, perfil.ver_anexos);
    let com_botoes = perfil.ligar || perfil.ver_anexos;
    c.lytBotoesUsuario.set_visible(ui, com_botoes);
    c.form.set_height(ui, altura_da_janela(com_desde, com_botoes));
    ui.invalidate();
}

/// O dado que veio no primário; o "Não informado", no terciário.
fn cor_do_dado(informado: bool) -> &'static str {
    if informado { "texto_primario" } else { "texto_terciario" }
}

/// A altura da janela com as linhas dos dados (o e-mail e o telefone sempre; o "Usuário desde" só
/// `com_desde`) e a faixa dos botões só `com_botoes`.
pub fn altura_da_janela(com_desde: bool, com_botoes: bool) -> f64 {
    let linhas = if com_desde { 3.0 } else { 2.0 };
    // A primeira linha não tem divisor em cima.
    let dados = linhas * ALTURA_DA_LINHA - 1.0 + BORDA_DO_QUADRO;
    let botoes = if com_botoes { ALTURA_DOS_BOTOES } else { 0.0 };
    ALTURA_FORA_DOS_DADOS + dados + botoes
}

/// Baixa a foto `identificador` (os downloads e o cache da 4.5, com a miniatura da 4.7, fora da
/// tela) e a põe no avatar se a janela `form` ainda está aberta. A que não baixa ou não abre deixa a
/// inicial.
fn baixar_a_foto(ui: &mut Ui, form: ComponentId, identificador: String) {
    let origem = OrigemDoAnexo::Servidor(identificador);
    miniaturas::carregar(ui, origem, LADO_DO_AVATAR, move |ui, pronta| {
        let Some(pronta) = pronta else {
            return;
        };
        if let Some((c, _)) = aberta(ui).filter(|(c, _)| c.form.id == form)
            && let Some(a) = o_avatar(ui, &c)
        {
            a.set_foto(Some(Image::encoded(pronta.bytes)));
            ui.invalidate();
        }
    });
}

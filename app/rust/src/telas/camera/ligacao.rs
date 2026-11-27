//! A câmera no form (`forms/camera/camera.json`): o `frmCamera` embutido na janela principal, por
//! cima de tudo (o `fixed inset-0` do web), um de cada vez. As regras estão no [`super`]; os
//! handlers, no `src/forms/camera/camera.rs`.
//!
//! - **Ao vivo:** o título "Câmera", o visor (o `CameraView`, espelhado como no web), o botão
//!   redondo que tira a foto (desabilitado até a primeira imagem), o "Trocar de câmera" com mais
//!   de uma câmera e a dica "Clique para tirar uma foto". A câmera que não abre mostra "Não foi
//!   possível abrir a câmera. Confira a permissão de câmera do Windows." no lugar do visor.
//! - **A foto:** o visor grava o quadro em PNG, a câmera desliga, e o quadro vira o JPEG fora da
//!   thread da tela ([`conversa_midia::foto_em_jpeg`]). A que não sai avisa "Não foi possível tirar
//!   a foto." na dica, e a câmera liga de novo.
//! - **A prévia:** o título "Enviar", a foto, o "Refazer" (a foto sai do disco e a câmera liga de
//!   novo), a legenda ("Adicione uma legenda...", com o foco) e o "Enviar" (o Enter na legenda
//!   também), que manda a foto e a legenda pelo [`EnviadorDeCapturas`] do chat e fecha.
//! - **Fechar** (o "Fechar", o Esc, o chat que fecha) desliga a câmera e solta o form; a foto que
//!   não foi enviada sai do disco (o [`Drop`] da [`Sessao`]).
//! - **As câmeras ligadas** são conferidas quando o chat abre ([`conferir_as_cameras`], fora da
//!   tela, sem abrir nenhuma): o "+" do chat e o "Trocar de câmera" usam a lista.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use aylis::prelude::*;
use conversa_dados::{AnexoLocal, Nucleo};
use conversa_midia::foto_em_jpeg;
use conversa_modelo::perifericos::TipoDePeriferico;

use super::{CameraDoComputador, ConfigDaCamera, config, nome_da_foto, nome_do_quadro, proxima_camera};
use crate::generated::{FrmCamera, FrmCameraComponents, FrmPrincipal};
use crate::telas::chat::EnviadorDeCapturas;

/// O texto da câmera que não abre (o do web, com a permissão do Windows no lugar da do
/// navegador).
fn nao_abriu_o_texto() -> String {
    aylis::tr("Não foi possível abrir a câmera. Confira a permissão de câmera do Windows.")
}

/// A foto aberta no form: a câmera, o envio e o que está na tela. Cai com o form.
pub(crate) struct Sessao {
    nucleo: Nucleo,
    enviador: EnviadorDeCapturas,
    config: ConfigDaCamera,
    cameras: Vec<CameraDoComputador>,
    /// A câmera ligada, na lista.
    atual: usize,
    /// A câmera ligada já mostrou imagem: dá para tirar a foto.
    pronta: bool,
    /// A foto tirada está virando JPEG.
    tirando: bool,
    /// A foto da prévia, ainda não enviada.
    previa: Option<AnexoLocal>,
}

impl Drop for Sessao {
    /// A foto que não foi enviada sai do disco (fora da thread da tela).
    fn drop(&mut self) {
        if let Some(foto) = self.previa.take() {
            apagar(&self.nucleo, foto.caminho);
        }
    }
}

/// Apaga o `arquivo` fora da thread da tela.
fn apagar(nucleo: &Nucleo, arquivo: PathBuf) {
    nucleo.rt().spawn_blocking(move || {
        if let Err(erro) = std::fs::remove_file(&arquivo)
            && erro.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(tipo = ?erro.kind(), "a foto da câmera não saiu do disco");
        }
    });
}

/// O form da câmera aberta.
#[derive(Default)]
struct Aberta(Option<ComponentId>);

/// As câmeras ligadas ao computador, da última conferência.
#[derive(Default)]
struct CamerasConhecidas(Vec<CameraDoComputador>);

/// Confere as câmeras ligadas ao computador, fora da tela, sem abrir nenhuma (o chat que abre; o
/// `enumerateDevices` do web).
pub fn conferir_as_cameras(ui: &mut Ui, nucleo: &Nucleo) {
    let camera = config(ui).camera;
    let poster = ui.poster();
    nucleo.rt().spawn_blocking(move || {
        let cameras = camera.cameras();
        poster.post(move |ui| ui.extension::<CamerasConhecidas>().0 = cameras);
    });
}

/// As câmeras ligadas ao computador, da última conferência.
pub fn cameras_conhecidas(ui: &Ui) -> Vec<CameraDoComputador> {
    ui.extension_ref::<CamerasConhecidas>()
        .map(|c| c.0.clone())
        .unwrap_or_default()
}

/// A câmera aberta agora, se houver.
pub fn aberta(ui: &Ui) -> Option<FrmCameraComponents> {
    let form = ui.extension_ref::<Aberta>().and_then(|a| a.0)?;
    FrmCamera::components_of(ui, form)
}

/// Abre a câmera por cima da janela e a liga (o "Câmera" do "+": a ação explícita). A foto vai
/// pelo `enviador` do chat. Devolve o form da câmera.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, enviador: EnviadorDeCapturas) -> Result<ComponentId, aylis::Error> {
    fechar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(nao_abriu_o_texto().into());
    };
    let c = FrmCamera::create_in(ui, principal.form.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Contents);
    let cameras = cameras_conhecidas(ui);
    c.btnTrocarCamera.set_visible(ui, cameras.len() > 1);
    // A câmera escolhida nas Configurações (8.20), se está ligada; senão, a primeira.
    let atual = nucleo
        .perifericos()
        .escolhidos()
        .para_abrir(
            TipoDePeriferico::Camera,
            cameras.iter().map(|camera| camera.id.as_str()),
        )
        .and_then(|id| cameras.iter().position(|camera| camera.id == id))
        .unwrap_or(0);
    let sessao = Sessao {
        nucleo: nucleo.clone(),
        enviador,
        config: config(ui),
        cameras,
        atual,
        pronta: false,
        tirando: false,
        previa: None,
    };
    mostrar_ao_vivo(ui, c);
    let form = c.form.id;
    ui.extension::<Aberta>().0 = Some(form);
    ui.set_focus(c.btnFecharCamera.id);
    // A sessão no form antes de ligar: o aviso do visor (o `on_ready`, o `on_error`) a encontra.
    ui.with_form::<FrmCamera>(form, move |frm, ui| {
        let sessao = frm.data.sessao.insert(sessao);
        ligar(ui, c, sessao);
    });
    Ok(form)
}

/// Fecha a câmera aberta (o "Fechar", o Esc, o "Enviar", o chat que fecha): a câmera desliga, o
/// form sai (e a foto não enviada com ele), e o foco volta ao campo de mensagem do chat. Fora de
/// um handler do próprio form: quem está nele fecha pelo [`fechar_depois`].
pub fn fechar(ui: &mut Ui) {
    let Some(form) = ui.extension::<Aberta>().0.take() else {
        return;
    };
    if let Some(c) = FrmCamera::components_of(ui, form) {
        config(ui).camera.desligar(ui, c.camVisor.id);
    }
    if ui.contains(form) {
        ui.free(form);
    }
    crate::telas::chat::ligacao::focar_o_campo(ui);
}

/// A janela escondeu (minimizada ou na bandeja; TODO Q.5, FC-959): a câmera ao vivo fecha, como o
/// "Fechar" (nada vai, e ela só liga de novo pelo clique). A prévia de uma foto já tirada fica,
/// com a legenda: a câmera dela já está desligada.
pub(crate) fn janela_escondida(ui: &mut Ui) {
    let Some(c) = aberta(ui) else {
        return;
    };
    let ao_vivo = ui
        .form_instance::<FrmCamera>(c.form.id)
        .and_then(|frm| frm.data.sessao.as_ref())
        .is_some_and(|sessao| sessao.previa.is_none() && !sessao.tirando);
    if ao_vivo {
        tracing::info!("a janela escondeu: a câmera ao vivo fecha");
        fechar(ui);
    }
}

/// O "Fechar", o Esc e o "Enviar": a câmera fecha depois do handler.
pub(crate) fn fechar_depois(ui: &mut Ui) {
    ui.poster().post(fechar);
}

/// Liga a câmera da vez no visor (abrir, "Refazer", "Trocar de câmera"): o botão espera a
/// primeira imagem.
fn ligar(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    sessao.pronta = false;
    c.btnTirarFoto.set_enabled(ui, false);
    c.lblErroCamera.set_visible(ui, false);
    c.camVisor.set_visible(ui, true);
    let id = sessao
        .cameras
        .get(sessao.atual)
        .map(|camera| camera.id.clone())
        .unwrap_or_default();
    sessao.config.camera.ligar(ui, c.camVisor.id, &id);
}

/// A tela ao vivo: o título "Câmera", o visor e o botão.
fn mostrar_ao_vivo(ui: &mut Ui, c: FrmCameraComponents) {
    c.lblTituloCamera.set_text(ui, aylis::tr("Câmera"));
    c.lblDicaCamera.set_text(ui, aylis::tr("Clique para tirar uma foto"));
    c.lytPrevia.set_visible(ui, false);
    c.lytAoVivo.set_visible(ui, true);
    if let Some(imagem) = ui.get_mut::<ImageView>(c.imgPrevia.id) {
        imagem.set_picture(None);
    }
}

/// O `on_ready` do visor: a primeira imagem, e o botão tira a foto (com o foco nele).
pub(crate) fn pronta(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    if sessao.previa.is_some() || sessao.tirando {
        return;
    }
    sessao.pronta = true;
    c.btnTirarFoto.set_enabled(ui, true);
    ui.set_focus(c.btnTirarFoto.id);
}

/// O `on_error` do visor: a câmera não abriu (sem câmera, ocupada, sem a permissão do Windows). O
/// texto do Aylis traz o caminho da câmera: não vai ao registro nem à tela.
pub(crate) fn nao_abriu(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    tracing::warn!("a câmera não abriu");
    sessao.pronta = false;
    sessao.config.camera.desligar(ui, c.camVisor.id);
    c.btnTirarFoto.set_enabled(ui, false);
    c.camVisor.set_visible(ui, false);
    c.lblErroCamera.set_text(ui, nao_abriu_o_texto());
    c.lblErroCamera.set_visible(ui, true);
}

/// O botão redondo: o quadro de agora em PNG, a câmera desliga, e o quadro vira a foto JPEG fora
/// da tela (o [`mostrar_a_previa`] recebe).
pub(crate) fn tirar_a_foto(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    if !sessao.pronta || sessao.tirando || sessao.previa.is_some() {
        return;
    }
    let instante = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let pasta = sessao.config.pasta.clone();
    let quadro = pasta.join(nome_do_quadro(instante));
    let foto = pasta.join(nome_da_foto(instante));
    // O `CameraView` grava o quadro na thread da tela (ele pede o `Ui`: IR-57).
    let gravou = std::fs::create_dir_all(&pasta)
        .map_err(|erro| format!("a pasta das fotos não foi criada: {:?}", erro.kind()))
        .and_then(|()| sessao.config.camera.fotografar(ui, c.camVisor.id, &quadro));
    if let Err(erro) = gravou {
        tracing::warn!(%erro, "a foto não saiu do visor");
        c.lblDicaCamera
            .set_text(ui, aylis::tr("Não foi possível tirar a foto."));
        return;
    }
    sessao.config.camera.desligar(ui, c.camVisor.id);
    sessao.pronta = false;
    sessao.tirando = true;
    c.btnTirarFoto.set_enabled(ui, false);
    let form = c.form.id;
    let poster = ui.poster();
    sessao.nucleo.rt().spawn_blocking(move || {
        let pronta = preparar_a_foto(&quadro, &foto);
        poster.post_to(form, move |ui| mostrar_a_previa(ui, form, foto, pronta));
    });
}

/// O quadro vira a foto JPEG (o quadro sai do disco), descrita para o envio e lida para a prévia.
/// A foto que não sai inteira também sai do disco.
fn preparar_a_foto(quadro: &Path, foto: &Path) -> Result<(AnexoLocal, Vec<u8>), String> {
    let convertida = foto_em_jpeg(quadro, foto);
    if let Err(erro) = std::fs::remove_file(quadro) {
        tracing::warn!(tipo = ?erro.kind(), "o quadro da câmera não saiu do disco");
    }
    let pronta = convertida.and_then(|_| {
        let anexo =
            AnexoLocal::descrever(foto, false).map_err(|erro| format!("a foto não abriu: {:?}", erro.kind()))?;
        let bytes = std::fs::read(foto).map_err(|erro| format!("a foto não foi lida: {:?}", erro.kind()))?;
        Ok((anexo, bytes))
    });
    if pronta.is_err() {
        let _ = std::fs::remove_file(foto);
    }
    pronta
}

/// A foto ficou pronta (ou não): a prévia, com o foco na legenda; a que não saiu avisa na dica, e
/// a câmera liga de novo. Com a câmera já fechada, a foto sai do disco.
fn mostrar_a_previa(ui: &mut Ui, form: ComponentId, foto: PathBuf, pronta: Result<(AnexoLocal, Vec<u8>), String>) {
    let Some(c) = FrmCamera::components_of(ui, form) else {
        if pronta.is_ok()
            && let Some(nucleo) = crate::telas::nucleo(ui)
        {
            apagar(&nucleo, foto);
        }
        return;
    };
    ui.with_form::<FrmCamera>(form, move |frm, ui| {
        let Some(sessao) = frm.data.sessao.as_mut() else {
            return;
        };
        sessao.tirando = false;
        match pronta {
            Ok((anexo, bytes)) => {
                sessao.previa = Some(anexo);
                c.lblTituloCamera.set_text(ui, aylis::tr("Enviar"));
                c.lytAoVivo.set_visible(ui, false);
                c.lytPrevia.set_visible(ui, true);
                if let Some(imagem) = ui.get_mut::<ImageView>(c.imgPrevia.id) {
                    imagem.set_picture(Some(aylis::core::Image::encoded(bytes)));
                }
                c.edtLegenda.set_text(ui, "");
                ui.set_focus(c.edtLegenda.id);
            }
            Err(erro) => {
                tracing::warn!(%erro, "a foto da câmera não ficou pronta");
                ligar(ui, c, sessao);
                c.lblDicaCamera
                    .set_text(ui, aylis::tr("Não foi possível tirar a foto."));
            }
        }
    });
}

/// O "Refazer": a foto sai do disco, a legenda esvazia, e a câmera liga de novo.
pub(crate) fn refazer(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    let Some(foto) = sessao.previa.take() else {
        return;
    };
    apagar(&sessao.nucleo, foto.caminho);
    c.edtLegenda.set_text(ui, "");
    mostrar_ao_vivo(ui, c);
    ligar(ui, c, sessao);
    ui.set_focus(c.btnFecharCamera.id);
}

/// O "Enviar" (e o Enter na legenda): a foto e, depois dela, a legenda aparada vão na hora, numa
/// mensagem só, e a câmera fecha.
pub(crate) fn enviar(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    let Some(foto) = sessao.previa.take() else {
        return;
    };
    sessao.enviador.enviar_com_legenda(foto, &c.edtLegenda.text(ui));
    fechar_depois(ui);
}

/// O "Trocar de câmera": a próxima da lista, em roda.
pub(crate) fn trocar(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    if sessao.cameras.len() < 2 || sessao.previa.is_some() || sessao.tirando {
        return;
    }
    sessao.atual = proxima_camera(sessao.atual, sessao.cameras.len());
    ligar(ui, c, sessao);
}

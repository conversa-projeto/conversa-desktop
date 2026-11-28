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
//! - **O vídeo** (ANX-20): segurar o botão (300 ms) grava, com o tempo no alto do visor e o botão
//!   vermelho; soltar para; arrastar para fora trava ("Gravação travada: clique para parar") e o
//!   próximo clique para; sem a permissão de foto, o clique liga e desliga. O relógio da gravação
//!   (`tmrGravacao`) leva cada quadro do visor ao [`GravacaoDaCamera`]. Ao parar, a câmera
//!   desliga, e o MP4 fecha fora da tela. A gravação que não começa avisa "Não foi possível gravar
//!   o vídeo." na dica.
//! - **A prévia:** o título "Enviar", a foto (ou o vídeo, que toca sozinho; o clique pausa e
//!   continua), o "Refazer" (o arquivo sai do disco e a câmera liga de novo), a legenda ("Adicione
//!   uma legenda...", com o foco) e o "Enviar" (o Enter na legenda também), que manda a foto ou o
//!   vídeo e a legenda pelo [`EnviadorDeCapturas`] do chat e fecha.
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

use super::{
    AcaoDoObturador, CameraDoComputador, ConfigDaCamera, GravacaoDaCamera, Obturador, config, dica_do_obturador,
    nome_da_foto, nome_do_quadro, nome_do_video, proxima_camera,
};
use crate::generated::{ButtonStyle, FrmCamera, FrmCameraComponents, FrmPrincipal};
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
    /// A foto tirada está virando JPEG, ou o vídeo gravado está fechando.
    tirando: bool,
    /// A foto ou o vídeo da prévia, ainda não enviado.
    previa: Option<AnexoLocal>,
    /// A permissão de foto (`imagem`) e a de vídeo (`video`), de quando a câmera abriu.
    pode_foto: bool,
    pode_video: bool,
    /// O botão redondo: solto, apertado ou gravando.
    obturador: Obturador,
    /// O vídeo gravando e o arquivo dele.
    gravacao: Option<(Box<dyn GravacaoDaCamera>, PathBuf)>,
    /// Quando a gravação começou (o relógio da tela).
    gravando_desde: f64,
    /// O tamanho do botão ao apertar (o arrastar compara com ele).
    tamanho_do_botao: (f32, f32),
}

impl Drop for Sessao {
    /// A foto ou o vídeo que não foi enviado sai do disco (fora da thread da tela); o vídeo
    /// gravando é jogado fora (o microfone fecha).
    fn drop(&mut self) {
        if let Some(foto) = self.previa.take() {
            apagar(&self.nucleo, foto.caminho);
        }
        self.gravacao = None;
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

/// Abre a câmera por cima da janela e a liga (o "Câmera" do "+": a ação explícita). A foto e o
/// vídeo vão pelo `enviador` do chat; `pode_foto` e `pode_video` são as permissões `imagem` e
/// `video`. Devolve o form da câmera.
pub fn abrir(
    ui: &mut Ui,
    nucleo: &Nucleo,
    enviador: EnviadorDeCapturas,
    pode_foto: bool,
    pode_video: bool,
) -> Result<ComponentId, aylis::Error> {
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
        pode_foto,
        pode_video,
        obturador: Obturador::Solto,
        gravacao: None,
        gravando_desde: 0.0,
        tamanho_do_botao: (0.0, 0.0),
    };
    mostrar_ao_vivo(ui, c, &sessao);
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
/// "Fechar" (nada vai, e ela só liga de novo pelo clique; o vídeo gravando é jogado fora). A
/// prévia de uma foto ou de um vídeo já gravado fica, com a legenda (o vídeo pausa): a câmera
/// dela já está desligada.
pub(crate) fn janela_escondida(ui: &mut Ui) {
    let Some(c) = aberta(ui) else {
        return;
    };
    if c.vidPrevia.visible(ui) {
        Player::pause(ui, c.vidPrevia.id);
        c.vidPrevia.set_hint(ui, aylis::tr("Reproduzir"));
    }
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

/// O player da prévia do vídeo.
type Player = aylis::media::VideoPlayer;

/// Liga a câmera da vez no visor (abrir, "Refazer", "Trocar de câmera"): o botão espera a
/// primeira imagem.
fn ligar(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    sessao.pronta = false;
    sessao.obturador = Obturador::Solto;
    mostrar_o_obturador(ui, c, sessao);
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
fn mostrar_ao_vivo(ui: &mut Ui, c: FrmCameraComponents, sessao: &Sessao) {
    c.lblTituloCamera.set_text(ui, aylis::tr("Câmera"));
    mostrar_o_obturador(ui, c, sessao);
    c.lytPrevia.set_visible(ui, false);
    c.lytAoVivo.set_visible(ui, true);
    if let Some(imagem) = ui.get_mut::<ImageView>(c.imgPrevia.id) {
        imagem.set_picture(None);
    }
    if c.vidPrevia.visible(ui) {
        Player::stop(ui, c.vidPrevia.id);
        c.vidPrevia.set_file(ui, "");
        c.vidPrevia.set_visible(ui, false);
    }
}

/// O botão redondo como está: a dica (embaixo e no botão), o vermelho e o tempo gravando, o
/// "Trocar de câmera" escondido gravando, e o relógio ligado enquanto aperta ou grava.
fn mostrar_o_obturador(ui: &mut Ui, c: FrmCameraComponents, sessao: &Sessao) {
    let dica = aylis::tr(dica_do_obturador(sessao.obturador, sessao.pode_foto, sessao.pode_video));
    c.lblDicaCamera.set_text(ui, dica.clone());
    c.btnTirarFoto.set_hint(ui, dica);
    let gravando = sessao.obturador.gravando();
    c.btnTirarFoto.set_style(
        ui,
        if gravando {
            ButtonStyle::ObturadorGravando
        } else {
            ButtonStyle::Obturador
        },
    );
    c.pnlTempoGravacao.set_visible(ui, gravando);
    c.actGravandoVideo.set_active(ui, gravando);
    c.btnTrocarCamera.set_visible(ui, sessao.cameras.len() > 1 && !gravando);
    let segurando = matches!(sessao.obturador, Obturador::Apertado { .. }) && sessao.pode_video;
    c.tmrGravacao.set_enabled(ui, gravando || segurando);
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
    // A câmera que cai gravando: o vídeo é jogado fora.
    sessao.gravacao = None;
    sessao.obturador = Obturador::Solto;
    mostrar_o_obturador(ui, c, sessao);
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
        let pronta = preparar_a_foto(&quadro, &foto).map(|(anexo, bytes)| (anexo, Some(bytes)));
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

/// A foto (com os bytes da imagem) ou o vídeo (`None`) ficou pronto, ou não: a prévia, com o foco
/// na legenda; o que não saiu avisa na dica, e a câmera liga de novo. Com a câmera já fechada, o
/// arquivo sai do disco.
fn mostrar_a_previa(
    ui: &mut Ui,
    form: ComponentId,
    foto: PathBuf,
    pronta: Result<(AnexoLocal, Option<Vec<u8>>), String>,
) {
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
        let video = foto.extension().is_some_and(|e| e == conversa_midia::EXTENSAO_DO_VIDEO);
        match pronta {
            Ok((anexo, bytes)) => {
                sessao.previa = Some(anexo);
                c.lblTituloCamera.set_text(ui, aylis::tr("Enviar"));
                c.lytAoVivo.set_visible(ui, false);
                c.lytPrevia.set_visible(ui, true);
                match bytes {
                    Some(bytes) => {
                        c.vidPrevia.set_visible(ui, false);
                        c.imgPrevia.set_visible(ui, true);
                        if let Some(imagem) = ui.get_mut::<ImageView>(c.imgPrevia.id) {
                            imagem.set_picture(Some(aylis::core::Image::encoded(bytes)));
                        }
                    }
                    // O vídeo toca sozinho (o `autoplay` do web); o clique pausa e continua.
                    None => {
                        c.imgPrevia.set_visible(ui, false);
                        c.vidPrevia.set_visible(ui, true);
                        c.vidPrevia.set_file(ui, foto.to_string_lossy());
                        c.vidPrevia.set_hint(ui, aylis::tr("Pausar"));
                        crate::telas::chat::audio::parar(ui);
                        if let Err(erro) = Player::play(ui, c.vidPrevia.id) {
                            // O texto do sistema traz o caminho: só o tamanho vai ao registro.
                            tracing::info!(tamanho = erro.len(), "a prévia do vídeo não tocou");
                        }
                    }
                }
                c.edtLegenda.set_text(ui, "");
                ui.set_focus(c.edtLegenda.id);
            }
            Err(erro) if video => {
                tracing::warn!(%erro, "o vídeo da câmera não ficou pronto");
                ligar(ui, c, sessao);
                c.lblDicaCamera
                    .set_text(ui, aylis::tr("Não foi possível gravar o vídeo."));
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

/// Apertou o botão redondo (o botão principal do mouse): com a permissão de vídeo, o relógio
/// começa a contar o segurar; gravando travado, para.
pub(crate) fn apertou(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao, args: &EventArgs) {
    if !matches!(args, EventArgs::Pointer(e) if e.button == PointerButton::Primary)
        || !sessao.pronta
        || sessao.tirando
        || sessao.previa.is_some()
    {
        return;
    }
    sessao.tamanho_do_botao = ui
        .bounds(c.btnTirarFoto.id)
        .map_or((0.0, 0.0), |caixa| (caixa.width, caixa.height));
    let (obturador, acao) = sessao.obturador.apertar(sessao.pode_foto, sessao.pode_video, ui.time());
    sessao.obturador = obturador;
    executar(ui, c, sessao, acao);
}

/// O ponteiro andou com o botão apertado (o Aylis segue o botão até soltar): fora dele, antes de
/// gravar desiste da foto; gravando, trava (W `sair`).
pub(crate) fn moveu(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao, args: &EventArgs) {
    let EventArgs::Pointer(e) = args else {
        return;
    };
    let (largura, altura) = sessao.tamanho_do_botao;
    let dentro = e.position.x >= 0.0 && e.position.y >= 0.0 && e.position.x <= largura && e.position.y <= altura;
    let solto_ou_travado = matches!(
        sessao.obturador,
        Obturador::Solto | Obturador::Gravando { travada: true }
    );
    if dentro || solto_ou_travado {
        return;
    }
    sessao.obturador = sessao.obturador.sair();
    mostrar_o_obturador(ui, c, sessao);
}

/// Soltou o botão: o clique curto tira a foto; gravando sem travar, para (W `soltar`).
pub(crate) fn soltou(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    let (obturador, acao) = sessao.obturador.soltar();
    sessao.obturador = obturador;
    executar(ui, c, sessao, acao);
}

/// O clique do botão. O do mouse já foi tratado no apertar e no soltar; o do teclado (o Espaço,
/// o Enter) tira a foto, ou, só com o vídeo, liga e desliga a gravação.
pub(crate) fn clicou(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    if ui.click_pointer().is_some() {
        return;
    }
    let (obturador, acao) = sessao
        .obturador
        .clicar_pelo_teclado(sessao.pode_foto, sessao.pode_video);
    sessao.obturador = obturador;
    executar(ui, c, sessao, acao);
}

/// O relógio da gravação (`tmrGravacao`): apertado o bastante, a gravação começa; gravando, o
/// quadro de agora vai para o vídeo e o tempo anda.
pub(crate) fn tique(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    let agora = ui.time();
    if let Obturador::Apertado { .. } = sessao.obturador {
        let (obturador, acao) = sessao.obturador.segurando(sessao.pode_video, agora);
        sessao.obturador = obturador;
        executar(ui, c, sessao, acao);
        return;
    }
    if let Some((gravacao, _)) = sessao.gravacao.as_mut() {
        gravacao.quadro(ui, c.camVisor.id);
        mostrar_o_tempo(ui, c, agora - sessao.gravando_desde);
    }
}

/// O tempo gravado, no alto do visor (`00:05`, o `formatarDuracao` do web).
fn mostrar_o_tempo(ui: &mut Ui, c: FrmCameraComponents, segundos: f64) {
    let texto = conversa_modelo::chat::formatar_duracao(Some(segundos.max(0.0) as i64));
    if c.lblTempoGravacao.text(ui) != texto {
        c.lblTempoGravacao.set_text(ui, texto);
    }
}

/// Faz o que o botão pediu e mostra o botão como ficou.
fn executar(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao, acao: AcaoDoObturador) {
    match acao {
        AcaoDoObturador::Nada => {}
        AcaoDoObturador::Fotografar => tirar_a_foto(ui, c, sessao),
        AcaoDoObturador::Gravar => comecar_a_gravar(ui, c, sessao),
        AcaoDoObturador::Parar => parar_a_gravacao(ui, c, sessao),
    }
    if sessao.previa.is_none() && !sessao.tirando {
        mostrar_o_obturador(ui, c, sessao);
    }
}

/// Começa o vídeo (`video-<ms>.mp4` na pasta da câmera), com o microfone, e manda o primeiro
/// quadro. O que não começa avisa na dica, e o botão volta a solto.
fn comecar_a_gravar(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    let instante = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let pasta = sessao.config.pasta.clone();
    let destino = pasta.join(nome_do_video(instante));
    let comecou = std::fs::create_dir_all(&pasta)
        .map_err(|erro| format!("a pasta dos vídeos não foi criada: {:?}", erro.kind()))
        .and_then(|()| sessao.config.camera.gravar(ui, c.camVisor.id, &destino));
    match comecou {
        Ok(mut gravacao) => {
            gravacao.quadro(ui, c.camVisor.id);
            sessao.gravando_desde = ui.time();
            sessao.gravacao = Some((gravacao, destino));
            mostrar_o_tempo(ui, c, 0.0);
        }
        Err(erro) => {
            tracing::warn!(%erro, "o vídeo da câmera não começou");
            sessao.obturador = Obturador::Solto;
            mostrar_o_obturador(ui, c, sessao);
            c.lblDicaCamera
                .set_text(ui, aylis::tr("Não foi possível gravar o vídeo."));
        }
    }
}

/// Para o vídeo: a câmera desliga, e o MP4 fecha fora da tela (o [`mostrar_a_previa`] recebe).
fn parar_a_gravacao(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    let Some((gravacao, video)) = sessao.gravacao.take() else {
        return;
    };
    sessao.obturador = Obturador::Solto;
    mostrar_o_obturador(ui, c, sessao);
    sessao.config.camera.desligar(ui, c.camVisor.id);
    sessao.pronta = false;
    sessao.tirando = true;
    c.btnTirarFoto.set_enabled(ui, false);
    let form = c.form.id;
    let poster = ui.poster();
    sessao.nucleo.rt().spawn_blocking(move || {
        let pronto = preparar_o_video(gravacao, &video);
        poster.post_to(form, move |ui| mostrar_a_previa(ui, form, video, pronto));
    });
}

/// O vídeo fecha e é descrito para o envio. O que não fecha inteiro sai do disco.
fn preparar_o_video(
    gravacao: Box<dyn GravacaoDaCamera>,
    video: &Path,
) -> Result<(AnexoLocal, Option<Vec<u8>>), String> {
    let pronto = gravacao.terminar().and_then(|_| {
        AnexoLocal::descrever(video, false)
            .map(|anexo| (anexo, None))
            .map_err(|erro| format!("o vídeo não abriu: {:?}", erro.kind()))
    });
    if pronto.is_err() {
        let _ = std::fs::remove_file(video);
    }
    pronto
}

/// O clique no vídeo da prévia: pausa e continua (o fim começa de novo).
pub(crate) fn tocar_ou_pausar_a_previa(ui: &mut Ui, c: FrmCameraComponents) {
    let id = c.vidPrevia.id;
    if Player::is_playing(ui, id) {
        Player::pause(ui, id);
        c.vidPrevia.set_hint(ui, aylis::tr("Reproduzir"));
    } else {
        if let Err(erro) = Player::play(ui, id) {
            tracing::info!(tamanho = erro.len(), "a prévia do vídeo não voltou a tocar");
        }
        c.vidPrevia.set_hint(ui, aylis::tr("Pausar"));
    }
}

/// O vídeo da prévia chegou ao fim: o clique toca de novo.
pub(crate) fn a_previa_terminou(ui: &mut Ui, c: FrmCameraComponents) {
    c.vidPrevia.set_hint(ui, aylis::tr("Reproduzir"));
}

/// O "Refazer": a foto ou o vídeo sai do disco, a legenda esvazia, e a câmera liga de novo.
pub(crate) fn refazer(ui: &mut Ui, c: FrmCameraComponents, sessao: &mut Sessao) {
    let Some(foto) = sessao.previa.take() else {
        return;
    };
    // O player solta o arquivo antes de ele sair do disco.
    mostrar_ao_vivo(ui, c, sessao);
    apagar(&sessao.nucleo, foto.caminho);
    c.edtLegenda.set_text(ui, "");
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
    if sessao.cameras.len() < 2 || sessao.previa.is_some() || sessao.tirando || sessao.obturador.gravando() {
        return;
    }
    sessao.atual = proxima_camera(sessao.atual, sessao.cameras.len());
    ligar(ui, c, sessao);
}

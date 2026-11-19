//! A janela escondida (TODO Q.5, FC-959; a diretriz "parado não gasta" do Aylis, doc 04 §1): com a
//! janela principal minimizada ou na bandeja (2.19), o que só serve à tela para, e volta com ela.
//!
//! - **Os visualizadores:** o `tmrPdf` (a barra do PDF olha o `DocViewer`) e o `tmrVideo` (a barra
//!   do vídeo olha o player) desligam; o vídeo que tocava pausa (ninguém o vê). A janela que volta
//!   religa os temporizadores; o vídeo fica pausado, para a pessoa continuar.
//! - **A gravação aberta** pausa, sem o aviso de gravando nem a prévia
//!   ([`chat::barra_de_gravacao::janela_escondida`]); a volta retoma o aviso.
//! - **A câmera ao vivo** fecha, sem mandar nada ([`camera::ligacao::janela_escondida`]).
//! - **Os menus da mensagem** (7.2 e 7.3: o menu de ações, a barra e a lista das reações, o "Mais
//!   emojis" e a dica de quem reagiu) fecham, sem ação ([`chat::acoes::fechar_tudo`]); não voltam.
//! - **A virada do dia** (3.8): o `tmrVirada` do chat para ([`chat::virada::janela_escondida`]); na
//!   volta, a lista refaz os rótulos "Hoje"/"Ontem" se o dia mudou, e ele arma de novo
//!   ([`chat::virada::janela_voltou`]).
//!
//! O que continua escondido, de propósito: o `tmrNaoPerturbe` com o modo ligado (o fim do prazo),
//! o *polling* da regra D14 e o resto do núcleo (registro `2026-11-15-38`), e o áudio que a pessoa
//! mandou tocar (o `tmrAudio` só enquanto ele toca, e a sequência segue, como no web e no Kotlin).
//! A chamada recebida (6.7) também: o toque é do gerenciador, não da janela, e a janela dela é
//! independente da principal (`telas::chamada::ligacao`), então aparece e toca com a principal
//! minimizada ou só na bandeja. O núcleo sabe da janela pelo `Nucleo::definir_janela_visivel`, que quem esconde chama junto.

use aylis::media::VideoPlayer;
use aylis::prelude::*;

use super::{camera, chat, visualizador_pdf, visualizador_video};
use crate::generated::{FrmVisualizadorVideo, Timer};

/// A janela, no `Ui`.
#[derive(Default)]
struct Janela {
    escondida: bool,
    /// Os temporizadores que estavam ligados quando a janela escondeu: voltam com ela.
    parados: Vec<Timer>,
}

/// A janela principal escondeu (`visivel` falso: minimizada, na bandeja ou aberta escondida pelo
/// `--minimizado`) ou voltou. Chamar de novo com o mesmo valor não muda nada.
pub fn definir(ui: &mut Ui, visivel: bool) {
    let escondida = !visivel;
    {
        let janela = ui.extension::<Janela>();
        if janela.escondida == escondida {
            return;
        }
        janela.escondida = escondida;
    }
    if escondida {
        esconder(ui);
    } else {
        mostrar(ui);
    }
}

/// A janela está escondida agora (para os testes).
pub fn escondida(ui: &Ui) -> bool {
    ui.extension_ref::<Janela>().is_some_and(|janela| janela.escondida)
}

fn esconder(ui: &mut Ui) {
    let mut parados = Vec::new();
    if let Some(v) = visualizador_pdf::ligacao::aberto(ui)
        && v.tmrPdf.enabled(ui)
    {
        v.tmrPdf.set_enabled(ui, false);
        parados.push(v.tmrPdf);
    }
    if let Some(v) = visualizador_video::ligacao::aberto(ui) {
        let tocando = v.vidVideo.visible(ui)
            && VideoPlayer::clock_state(ui, v.vidVideo.id).is_some_and(|(_, tocando, _)| tocando);
        if tocando {
            let duracao = ui
                .form_instance::<FrmVisualizadorVideo>(v.form.id)
                .and_then(|frm| frm.data.duracao);
            visualizador_video::ligacao::tocar_ou_pausar(ui, v, duracao);
        }
        if v.tmrVideo.enabled(ui) {
            v.tmrVideo.set_enabled(ui, false);
            parados.push(v.tmrVideo);
        }
    }
    chat::barra_de_gravacao::janela_escondida(ui);
    camera::ligacao::janela_escondida(ui);
    if let Some((c, _)) = chat::ligacao::aberto(ui) {
        chat::acoes::fechar_tudo(ui, &c);
    }
    chat::virada::janela_escondida(ui);
    tracing::info!(
        temporizadores = parados.len(),
        "a janela escondeu: o que só serve à tela parou"
    );
    ui.extension::<Janela>().parados = parados;
}

fn mostrar(ui: &mut Ui) {
    let parados = std::mem::take(&mut ui.extension::<Janela>().parados);
    for timer in parados {
        if ui.contains(timer.id) {
            timer.set_enabled(ui, true);
        }
    }
    chat::barra_de_gravacao::janela_voltou(ui);
    chat::virada::janela_voltou(ui);
}

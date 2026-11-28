//! A gravação de voz no form (TODO 4.9, FC-406, ANX-11; W `MessageInput.vue` e
//! `BarraGravacao.vue`): o "Gravar áudio" à direita do campo vazio (o `btnGravar` do `frmChat`,
//! no lugar do "Enviar") e a barra da gravação (o `frmGravacao`, `forms/chat/gravacao.json`,
//! embutido no `lytBarraCampo`), que toma o lugar do campo enquanto a gravação está aberta. As
//! regras estão no [`super::gravacao`].
//!
//! - **O botão** só aparece com o campo vazio, sem arquivo na faixa e com a permissão `audio` (W
//!   `!temConteudo && auth.pode(CodigoPermissao.Audio)`). Apertar começa a gravar; o soltar
//!   segue a regra dos 300 ms ([`super::gravacao::ao_soltar`]). O botão fica com o ponteiro
//!   (o Aylis manda o mover e o soltar para quem foi apertado, mesmo escondido): sair de cima dele
//!   segurando trava. O soltar do mouse não vira clique (o botão já saiu da tela com a barra); o
//!   clique do teclado (Enter ou Espaço) começa já travado.
//! - **A barra** ("Descartar", "Ouvir gravação" pausada, o ponto vermelho, o tempo, a onda com os
//!   níveis do microfone, "Pausar gravação" e "Enviar áudio") é atualizada pelo `tmrGravacao`, a
//!   cada 100 ms, enquanto grava ou a prévia toca (pausada e sem prévia, ele desliga: Q.5).
//!   Pausada, a onda mostra a gravação inteira e é a barra da prévia (clicar busca).
//! - **A janela escondida** pausa a gravação e para o aviso de gravando ([`janela_escondida`]; a
//!   volta, [`janela_voltou`], retoma o aviso).
//! - **O microfone bloqueado no Windows** (8.9) abre o aviso com o "Abrir no Windows" no lugar de
//!   gravar (o [`crate::telas::permissoes`]).
//! - **O microfone que não abre** mostra "Não foi possível iniciar a gravação" na faixa do campo (o
//!   texto do web); a gravação que não se junta, "Não foi possível salvar o áudio." (o Kotlin).
//! - **Fechar o chat** solta o form da barra e, com ele, o [`ControleGravacao`]: o microfone
//!   fecha, o aviso de gravando para e os trechos saem do disco.

use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::permissoes_do_windows::Uso;

use super::ChatViewModel;
use super::gravacao::{
    AoSoltar, ControleGravacao, EstadoGravacao, ao_soltar, config, niveis_da_onda, tempo_da_gravacao,
};
use super::{audio, ligacao};
use crate::componentes::faixa;
use crate::generated::{ButtonStyle, FrmChatComponents, FrmGravacao, FrmGravacaoComponents, PanelStyle};

/// A barra do chat aberto e se a permissão deixa gravar (no `Ui`: um chat aberto de cada vez).
#[derive(Default)]
struct BarraDoChat {
    barra: Option<FrmGravacaoComponents>,
    pode_gravar: bool,
}

/// O chat `c` acaba de abrir: a barra entra no `lytBarraCampo` dele, escondida, com a gravação da
/// conversa do `vm`.
pub(crate) fn preparar(
    ui: &mut Ui,
    c: &FrmChatComponents,
    vm: &ChatViewModel,
    nucleo: &Nucleo,
) -> Result<(), aylis::Error> {
    let g = FrmGravacao::create_in(ui, c.lytBarraCampo.id)?;
    g.form.set_align(ui, aylis::prelude::Align::Top);
    g.form.set_visible(ui, false);
    let controle = ControleGravacao::novo(nucleo.clone(), vm.conversa_id(), vm.enviador_de_capturas(), config(ui));
    ui.with_form::<FrmGravacao>(g.form.id, move |frm, _| {
        frm.data.controle = Some(controle);
    });
    *ui.extension::<BarraDoChat>() = BarraDoChat {
        barra: Some(g),
        pode_gravar: false,
    };
    Ok(())
}

/// A barra do chat aberto, se houver (os testes clicam nos botões dela).
pub fn barra(ui: &Ui) -> Option<FrmGravacaoComponents> {
    ui.extension_ref::<BarraDoChat>()
        .and_then(|b| b.barra)
        .filter(|g| ui.contains(g.form.id))
}

/// A barra à mostra agora (para os testes).
pub fn barra_a_mostra(ui: &Ui) -> bool {
    barra(ui).is_some_and(|g| g.form.visible(ui))
}

/// A gravação do chat aberto está como `estado` (para os testes).
pub fn estado_da_gravacao(ui: &Ui) -> Option<EstadoGravacao> {
    let g = barra(ui)?;
    let frm = ui.form_instance::<FrmGravacao>(g.form.id)?;
    frm.data.controle.as_ref().map(ControleGravacao::estado)
}

/// A permissão `audio` mudou (o estado do chat): o botão acompanha. `algo_no_campo`: texto ou
/// arquivo na faixa.
pub(crate) fn permitir(ui: &mut Ui, c: &FrmChatComponents, pode: bool, algo_no_campo: bool) {
    // A janela separada (9.6) não tem a barra (ela é uma só, a do chat da principal): sem o
    // "Gravar áudio", e a permissão guardada continua a do chat da principal.
    if ligacao::separado(ui, c.form.id) {
        if c.btnGravar.visible(ui) {
            c.btnGravar.set_visible(ui, false);
        }
        return;
    }
    ui.extension::<BarraDoChat>().pode_gravar = pode;
    mostrar_o_botao(ui, c, algo_no_campo);
}

/// O "Gravar áudio" só com o campo vazio e a permissão (o "Enviar" fica no lugar dele).
pub(crate) fn mostrar_o_botao(ui: &mut Ui, c: &FrmChatComponents, algo_no_campo: bool) {
    let mostrar = pode_gravar(ui) && !algo_no_campo && !ligacao::separado(ui, c.form.id);
    if c.btnGravar.visible(ui) != mostrar {
        c.btnGravar.set_visible(ui, mostrar);
    }
}

/// Roda `f` com o form da barra do chat aberto (os eventos do `btnGravar`, que são do `frmChat`).
fn com_a_barra(ui: &mut Ui, f: impl FnOnce(&mut FrmGravacao, &mut Ui) + 'static) {
    if let Some(g) = barra(ui) {
        ui.with_form::<FrmGravacao>(g.form.id, f);
    }
}

/// Apertou o "Gravar áudio" (o botão principal): a gravação começa, com a barra, e o tempo do
/// apertar fica para o soltar.
pub(crate) fn apertou(ui: &mut Ui, botao: ComponentId, args: &EventArgs) {
    if !matches!(args, EventArgs::Pointer(e) if e.button == PointerButton::Primary) || !pode_gravar(ui) {
        return;
    }
    // O tamanho do botão agora, antes de a barra o esconder (o mover compara com ele).
    let tamanho = ui.bounds(botao).map_or((0.0, 0.0), |caixa| (caixa.width, caixa.height));
    com_a_barra(ui, move |frm, ui| {
        let agora = ui.time();
        if iniciar(ui, frm, false) {
            frm.data.segurando = Some(agora);
            frm.data.tamanho_do_botao = tamanho;
        }
    });
}

/// A permissão `audio` deixa gravar no chat aberto.
fn pode_gravar(ui: &Ui) -> bool {
    ui.extension_ref::<BarraDoChat>().is_some_and(|b| b.pode_gravar)
}

/// O ponteiro andou com o "Gravar áudio" apertado: fora do botão, o segurar acaba (trava, como o
/// web).
pub(crate) fn moveu(ui: &mut Ui, args: &EventArgs) {
    let EventArgs::Pointer(e) = args else {
        return;
    };
    let (x, y) = (e.position.x, e.position.y);
    com_a_barra(ui, move |frm, _| {
        let (largura, altura) = frm.data.tamanho_do_botao;
        let dentro = x >= 0.0 && y >= 0.0 && x <= largura && y <= altura;
        if frm.data.segurando.is_some() && !dentro {
            frm.data.segurando = None;
            if let Some(controle) = frm.data.controle.as_mut() {
                controle.travar();
            }
        }
    });
}

/// Soltou o "Gravar áudio": segurou o bastante, a gravação vai; o clique curto trava a barra.
pub(crate) fn soltou(ui: &mut Ui) {
    com_a_barra(ui, |frm, ui| {
        let agora = ui.time();
        let Some(inicio) = frm.data.segurando.take() else {
            return;
        };
        let player = audio::player(ui);
        if let Some(controle) = frm.data.controle.as_mut() {
            match ao_soltar(agora - inicio) {
                AoSoltar::Enviar => controle.enviar(&player),
                AoSoltar::Travar => controle.travar(),
            }
        }
        mostrar(ui, frm);
    });
}

/// O clique do "Gravar áudio", que só vem do teclado: a gravação começa já travada. O do mouse
/// não chega (no soltar, o botão já saiu da tela com a barra, e o Aylis não gera o clique).
pub(crate) fn clicou(ui: &mut Ui) {
    if !pode_gravar(ui) {
        return;
    }
    com_a_barra(ui, |frm, ui| {
        iniciar(ui, frm, true);
    });
}

/// Começa a gravação; o microfone que não abre avisa na faixa do campo. Devolve se começou.
fn iniciar(ui: &mut Ui, frm: &mut FrmGravacao, travada: bool) -> bool {
    let agora = ui.time();
    let player = audio::player(ui);
    let Some(controle) = frm.data.controle.as_mut() else {
        return false;
    };
    if controle.aberta() {
        return false;
    }
    // O Windows bloqueia o microfone (8.9): o aviso com o "Abrir no Windows", e nada grava.
    if crate::telas::permissoes::avisar_se_bloqueado(ui, Uso::Gravar) {
        return false;
    }
    let comecou = controle.iniciar(agora, travada, &player).is_ok();
    if !comecou {
        mostrar_o_erro(ui, &aylis::tr("Não foi possível iniciar a gravação"));
    }
    if let Some((c, _)) = ligacao::aberto(ui) {
        // O áudio que tocava parou: o botão dele volta.
        audio::atualizar(ui, c.form.id);
        faixa_sem_erro(ui, &c, comecou);
    }
    mostrar(ui, frm);
    comecou
}

/// "Descartar".
pub(crate) fn descartar(ui: &mut Ui, frm: &mut FrmGravacao) {
    let player = audio::player(ui);
    if let Some(controle) = frm.data.controle.as_mut() {
        controle.descartar(&player);
    }
    mostrar(ui, frm);
}

/// "Ouvir gravação" / "Parar preview".
pub(crate) fn ouvir(ui: &mut Ui, frm: &mut FrmGravacao) {
    let player = audio::player(ui);
    if let Some(controle) = frm.data.controle.as_mut() {
        controle.ouvir(&player);
    }
    mostrar(ui, frm);
}

/// "Pausar gravação" / "Continuar gravação".
pub(crate) fn pausar_ou_continuar(ui: &mut Ui, frm: &mut FrmGravacao) {
    let agora = ui.time();
    let player = audio::player(ui);
    let Some(controle) = frm.data.controle.as_mut() else {
        return;
    };
    match controle.estado() {
        EstadoGravacao::Gravando { .. } => controle.pausar(),
        EstadoGravacao::Pausada => {
            if controle.continuar(agora, &player).is_err() {
                mostrar_o_erro(ui, &aylis::tr("Não foi possível iniciar a gravação"));
            }
        }
        EstadoGravacao::Parada => {}
    }
    mostrar(ui, frm);
}

/// "Enviar áudio".
pub(crate) fn enviar(ui: &mut Ui, frm: &mut FrmGravacao) {
    let player = audio::player(ui);
    if let Some(controle) = frm.data.controle.as_mut() {
        controle.enviar(&player);
    }
    mostrar(ui, frm);
}

/// A onda clicada em `segundos` (pausada): a prévia vai até lá.
pub(crate) fn buscar(ui: &mut Ui, frm: &mut FrmGravacao, segundos: f64) {
    let player = audio::player(ui);
    if let Some(controle) = frm.data.controle.as_ref() {
        controle.buscar(&player, segundos);
    }
    mostrar(ui, frm);
}

/// A janela escondeu (Q.5): a gravação aberta pausa, sem aviso de gravando nem prévia, e a barra
/// mostra a pausada (o `tmrGravacao` desliga).
pub(crate) fn janela_escondida(ui: &mut Ui) {
    com_a_barra(ui, |frm, ui| {
        let player = audio::player(ui);
        if let Some(controle) = frm.data.controle.as_mut() {
            controle.janela_escondida(&player);
        }
        mostrar(ui, frm);
    });
}

/// A janela voltou: com a gravação aberta, o aviso de gravando volta.
pub(crate) fn janela_voltou(ui: &mut Ui) {
    com_a_barra(ui, |frm, ui| {
        if let Some(controle) = frm.data.controle.as_mut() {
            controle.janela_voltou();
        }
        mostrar(ui, frm);
    });
}

/// O tique do `tmrGravacao`.
pub(crate) fn tique(ui: &mut Ui, frm: &mut FrmGravacao) {
    if let Some(controle) = frm.data.controle.as_mut() {
        controle.medir();
    }
    mostrar(ui, frm);
}

fn mostrar_o_erro(ui: &mut Ui, texto: &str) {
    if let Some((c, _)) = ligacao::aberto(ui) {
        faixa::mostrar_erro(ui, c.bnrErroCampo, texto);
    }
}

/// A gravação que começou tira o erro de antes da faixa do campo (como o envio).
fn faixa_sem_erro(ui: &mut Ui, c: &FrmChatComponents, comecou: bool) {
    if comecou {
        faixa::esconder(ui, c.bnrErroCampo);
    }
}

/// A barra e o campo como a gravação está: aberta, a barra no lugar do campo e dos botões dele;
/// parada, o campo de volta.
fn mostrar(ui: &mut Ui, frm: &mut FrmGravacao) {
    let (Some(g), Some((c, _))) = (FrmGravacao::components_of(ui, frm.form.id), ligacao::aberto(ui)) else {
        return;
    };
    let Some(controle) = frm.data.controle.as_ref() else {
        return;
    };
    let estado = controle.estado();
    let aberta = estado != EstadoGravacao::Parada;
    if g.form.visible(ui) != aberta {
        g.form.set_visible(ui, aberta);
        c.memMensagem.set_visible(ui, !aberta);
        c.lytEnviar.set_visible(ui, !aberta);
        if !aberta {
            // O campo volta com o foco (o botão apertado saiu da tela e o perdeu).
            ui.poster().post(ligacao::focar_o_campo);
        }
    }
    let pausada = estado == EstadoGravacao::Pausada;
    let pulsar = aberta && !pausada;
    if frm.data.pulsando != pulsar {
        frm.data.pulsando = pulsar;
        if pulsar {
            if let Err(erro) = ui.start_animation(g.anmPontoGravacao.id) {
                tracing::debug!("o ponto da gravação não pulsou: {erro}");
            }
        } else {
            ui.stop_animations(g.pnlPontoGravacao.id);
            g.pnlPontoGravacao.set_opacity(ui, 1.0);
        }
    }
    if !aberta {
        g.tmrGravacao.set_enabled(ui, false);
        return;
    }
    let agora = ui.time();
    let player = audio::player(ui);
    let ouvindo = controle.ouvindo(&player);
    // O tique só gravando (o tempo e a onda andam) ou ouvindo a prévia (a posição anda): pausada,
    // a barra não muda sozinha, e o clique já a mostra (Q.5, "parado não gasta").
    g.tmrGravacao.set_enabled(ui, !pausada || ouvindo);
    g.pnlBarraGravacao.set_style(
        ui,
        if pausada {
            PanelStyle::BarraGravacaoPausada
        } else {
            PanelStyle::BarraGravacao
        },
    );
    g.pnlPontoGravacao.set_style(
        ui,
        if pausada {
            PanelStyle::PontoPausado
        } else {
            PanelStyle::PontoGravando
        },
    );
    g.btnOuvirGravacao.set_visible(ui, pausada);
    g.btnOuvirGravacao.set_icon(ui, if ouvindo { "stop" } else { "play" });
    g.btnOuvirGravacao.set_hint(
        ui,
        if ouvindo {
            aylis::tr("Parar preview")
        } else {
            aylis::tr("Ouvir gravação")
        },
    );
    g.btnPausarGravacao.set_icon(ui, if pausada { "mic" } else { "pause" });
    g.btnPausarGravacao.set_hint(
        ui,
        if pausada {
            aylis::tr("Continuar gravação")
        } else {
            aylis::tr("Pausar gravação")
        },
    );
    g.btnPausarGravacao.set_style(
        ui,
        if pausada {
            ButtonStyle::ContinuarGravacao
        } else {
            ButtonStyle::AcaoDoChat
        },
    );
    let duracao = controle.duracao(agora);
    g.lblTempoGravacao.set_text(ui, tempo_da_gravacao(duracao));
    // Gravando, a onda corre com os níveis (nada "tocado"); pausada, ela é a barra da prévia.
    let (posicao, total) = match controle.na_previa(&player).filter(|_| pausada) {
        Some((posicao, total)) => (posicao, total.unwrap_or(duracao)),
        None => (0.0, duracao.max(f64::EPSILON)),
    };
    g.wavGravacao.set_duration(ui, total);
    g.wavGravacao.set_position(ui, posicao);
    g.wavGravacao.set_paused(ui, !ouvindo);
    let barras = niveis_da_onda(controle.niveis(), !pausada);
    if let Some(onda) = ui.get_mut::<aylis::controls::Waveform>(g.wavGravacao.id) {
        onda.set_peaks(barras);
    }
    ui.damage(g.wavGravacao.id);
}

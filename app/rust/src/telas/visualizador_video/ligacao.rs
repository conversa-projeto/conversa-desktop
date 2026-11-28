//! O visualizador de vídeo no form (`forms/visualizador_video/visualizador_video.json`): o
//! `frmVisualizadorVideo` embutido na janela principal, por cima de tudo, um de cada vez (como o
//! de PDF). As regras estão no [`super`]; os handlers, no
//! `src/forms/visualizador_video/visualizador_video.rs`.
//!
//! - **A entrada** é o [`abrir`], com a [`FonteDoVideo`]: o anexo do servidor (o identificador
//!   validado), que baixa pelo cache fora da tela, ou o arquivo do computador (a minha otimista).
//!   Do cache, a cópia com o nome ([`arquivos::copia_para_abrir`], terminada na extensão do vídeo,
//!   com a marca da internet), que o player toca e o "Abrir" entrega ao programa do sistema.
//! - **Enquanto isso**, "Carregando vídeo" numa pílula. A conferência (o primeiro quadro pequeno,
//!   longe da tela) diz se o vídeo abre: o que não abre fica com o aviso ([`super::texto_do_erro`])
//!   e o "Abrir"; o que abre vai ao `VideoPlayer`, que começa tocando, e o áudio do chat para.
//! - **A barra** segue o player por um `Timer` ([`super::INTERVALO_DA_BARRA`]): o tempo, a posição
//!   (que busca quando a pessoa a muda) e o "Pausar"/"Reproduzir" (o fim do vídeo volta ao
//!   "Reproduzir", e o próximo toque começa do início).
//! - **As teclas:** o Esc fecha; o Espaço toca ou pausa (fora dos botões, que têm o clique deles);
//!   com o foco na posição, as setas andam; as letras ficam aqui (o campo do chat, por baixo, não as
//!   recebe).

use std::io;
use std::path::PathBuf;

use aylis::controls::AppLink;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::{ErroDownload, Nucleo};
use conversa_midia::{ErroDoVideo, ReprodutorVideo};

use super::{
    LADO_DA_CONFERENCIA, Som, VELOCIDADES, botao_da_tela_cheia, botao_de_tocar, botao_do_som, e_busca, erro_do_player,
    rotulo_da_velocidade, texto_do_erro, texto_do_tempo, texto_do_volume,
};
use crate::componentes::dialogos;
use crate::generated::{FrmPrincipal, FrmVisualizadorVideo, FrmVisualizadorVideoComponents, MenuItem};
use crate::telas::arquivos::{self, ErroAoSalvar};
use crate::telas::chat::ligacao::{folga_horizontal, largura_do_rotulo};
use crate::telas::chat::midia::{OrigemDoAnexo, VideoDaBolha};
use crate::telas::login::nome_do_servidor;
use crate::telas::visualizador_pdf::ligacao::AoBaixar;
use crate::telas::{self, chat};

/// O player do Aylis (as funções dele; o do form é o `vidVideo`).
type Player = aylis::media::VideoPlayer;

/// A sobra de cada lado da pílula do estado, na janela estreita.
const SOBRA_DA_PILULA: f32 = 32.0;

/// De onde vem o vídeo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FonteDoVideo {
    /// O anexo do servidor, pelo identificador validado (S45): baixa pelo cache.
    Servidor(String),
    /// O arquivo do computador (a minha otimista, `local:`), como está.
    Local(PathBuf),
}

/// O que a conferência achou.
enum Conferido {
    /// O vídeo abre: o arquivo que o player toca e a duração, se o arquivo diz.
    Abre { arquivo: PathBuf, duracao: Option<f64> },
    /// Não baixou (o texto do "Baixar").
    NaoBaixou(ErroAoSalvar),
    /// Não abre: o motivo e, do cache, a cópia (o "Abrir" a entrega ao programa do sistema).
    NaoAbre { erro: ErroDoVideo, copia: Option<PathBuf> },
}

/// O visualizador aberto e o controle que tinha o foco antes dele (volta a ter ao fechar).
#[derive(Default)]
struct Aberto(Option<(ComponentId, Option<ComponentId>)>);

/// O visualizador aberto agora, se houver.
pub fn aberto(ui: &Ui) -> Option<FrmVisualizadorVideoComponents> {
    let (form, _) = ui.extension_ref::<Aberto>().and_then(|a| a.0)?;
    FrmVisualizadorVideo::components_of(ui, form)
}

/// Como o vídeo começa no visualizador: do início, ou de onde a bolha estava (W `expandir`), e em
/// tela cheia (o "Tela cheia" e o duplo clique da bolha).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Inicio {
    /// Os segundos em que começa (zero: do início).
    pub posicao: f64,
    pub tela_cheia: bool,
}

/// O vídeo da bolha do chat no visualizador: o anexo do servidor, com o "Baixar vídeo" (o "Baixar"
/// da 4.10), ou a minha otimista, sem ele. Sem origem (o identificador que não casa), não abre.
pub fn abrir_do_chat(ui: &mut Ui, video: VideoDaBolha) -> Result<ComponentId, aylis::Error> {
    abrir_do_chat_em(ui, video, Inicio::default())
}

/// O [`abrir_do_chat`] começando no [`Inicio`] (a posição da bolha, a tela cheia).
pub fn abrir_do_chat_em(ui: &mut Ui, video: VideoDaBolha, inicio: Inicio) -> Result<ComponentId, aylis::Error> {
    let Some(nucleo) = telas::nucleo(ui) else {
        return Err(texto_do_erro(ErroDoVideo::NaoAbriu).into());
    };
    let fonte = match &video.origem {
        Some(OrigemDoAnexo::Servidor(identificador)) => FonteDoVideo::Servidor(identificador.clone()),
        Some(OrigemDoAnexo::Local(caminho)) => FonteDoVideo::Local(caminho.clone()),
        None => return Err(texto_do_erro(ErroDoVideo::NaoAbriu).into()),
    };
    let ao_baixar = video.identificador().map(|identificador| {
        let (identificador, nome) = (identificador.to_owned(), video.nome.clone());
        Box::new(move |ui: &mut Ui| arquivos::ligacao::baixar(ui, identificador.clone(), nome.clone())) as AoBaixar
    });
    let form = abrir(ui, &nucleo, fonte, &video.nome, &video.extensao, ao_baixar)?;
    ui.extension::<InicioPedido>().0 = Some((form, inicio));
    Ok(form)
}

/// O [`Inicio`] pedido para o visualizador aberto (vale quando o player começa a tocar).
#[derive(Default)]
struct InicioPedido(Option<(ComponentId, Inicio)>);

/// Abre o vídeo da `fonte`, o anexo com o `nome` e a `extensao` (sem o ponto), por cima da janela
/// (o outro aberto dá lugar a ele). O "Baixar vídeo" aparece com o `ao_baixar`. O foco vai para o
/// "Fechar" e, com o vídeo tocando, para a posição. Devolve o form do visualizador.
pub fn abrir(
    ui: &mut Ui,
    nucleo: &Nucleo,
    fonte: FonteDoVideo,
    nome: &str,
    extensao: &str,
    ao_baixar: Option<AoBaixar>,
) -> Result<ComponentId, aylis::Error> {
    fechar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(texto_do_erro(ErroDoVideo::NaoAbriu).into());
    };
    let antes = ui.focused(principal.form.id);
    let c = FrmVisualizadorVideo::create_in(ui, principal.form.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Contents);
    c.lblNomeVideo.set_text(ui, nome);
    c.lblNomeVideo.set_hint(ui, nome);
    c.btnBaixarVideo.set_visible(ui, ao_baixar.is_some());
    c.tmrVideo.set_interval(ui, f64::from(super::INTERVALO_DA_BARRA));
    mostrar_o_estado(ui, c, &aylis::tr("Carregando vídeo"));
    let form = c.form.id;
    let extensao_do_form = extensao.to_owned();
    ui.with_form::<FrmVisualizadorVideo>(form, move |frm, _| {
        frm.data.ao_baixar = ao_baixar;
        frm.data.extensao = extensao_do_form;
    });
    ui.extension::<Aberto>().0 = Some((form, antes));
    ui.set_focus(c.btnFecharVideo.id);

    // O download (se preciso), a cópia com o nome e a conferência, longe da thread da tela.
    let poster = ui.poster();
    let nucleo = nucleo.clone();
    let nome = arquivos::nome_para_abrir(nome, extensao);
    let extensao = extensao.to_owned();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let conferido = conferir(&nucleo, fonte, nome, extensao).await;
        let servidor = nome_do_servidor(&nucleo);
        poster.post_to(form, move |ui| mostrar_o_conferido(ui, form, conferido, &servidor));
    });
    Ok(form)
}

/// O caminho até o player: o download pelo cache (o do computador vai como está), a cópia com o
/// nome e o primeiro quadro pequeno.
async fn conferir(nucleo: &Nucleo, fonte: FonteDoVideo, nome: String, extensao: String) -> Conferido {
    let (arquivo, do_cache) = match fonte {
        FonteDoVideo::Servidor(identificador) => match nucleo.downloads().baixar(&identificador).await {
            Ok(arquivo) => (arquivo, true),
            Err(erro) => {
                tracing::info!(erro = %erro.para_registro(), "o vídeo não foi baixado para abrir");
                return Conferido::NaoBaixou(ErroAoSalvar::Download(erro));
            }
        },
        FonteDoVideo::Local(caminho) => (caminho, false),
    };
    let cache = nucleo.downloads().cache().cloned();
    let conferencia = tokio::task::spawn_blocking(move || {
        let arquivo = match (do_cache, cache) {
            (false, _) => arquivo,
            (true, Some(cache)) => match arquivos::copia_para_abrir(&cache, &arquivo, &nome) {
                Ok(copia) => copia,
                Err(erro) => {
                    // Sem o caminho, que traz o nome do anexo.
                    tracing::warn!(tipo = ?erro.kind(), "o vídeo não ficou pronto para abrir");
                    return Conferido::NaoBaixou(ErroAoSalvar::Gravar(erro.kind()));
                }
            },
            (true, None) => return Conferido::NaoBaixou(ErroAoSalvar::Download(ErroDownload::SemCache)),
        };
        match ReprodutorVideo::do_sistema().primeiro_quadro(&arquivo, &extensao, LADO_DA_CONFERENCIA) {
            Ok(quadro) => Conferido::Abre {
                arquivo,
                duracao: quadro.duracao,
            },
            Err(erro) => {
                tracing::info!(%erro, "o vídeo não abre");
                Conferido::NaoAbre {
                    erro,
                    copia: do_cache.then_some(arquivo),
                }
            }
        }
    })
    .await;
    conferencia.unwrap_or(Conferido::NaoBaixou(ErroAoSalvar::Gravar(io::ErrorKind::Interrupted)))
}

/// A conferência voltou: o player começa a tocar, ou o aviso fica no lugar dele.
fn mostrar_o_conferido(ui: &mut Ui, form: ComponentId, conferido: Conferido, servidor: &str) {
    let Some(c) = FrmVisualizadorVideo::components_of(ui, form) else {
        return;
    };
    match conferido {
        Conferido::Abre { arquivo, duracao } => tocar_o_arquivo(ui, c, arquivo, duracao),
        Conferido::NaoBaixou(erro) => {
            mostrar_o_estado(ui, c, &arquivos::texto_do_erro(&erro, servidor));
            ui.set_focus(c.btnFecharVideo.id);
        }
        Conferido::NaoAbre { erro, copia } => {
            let tem_copia = copia.is_some();
            ui.with_form::<FrmVisualizadorVideo>(form, move |frm, _| frm.data.aberto = copia);
            c.btnAbrirVideo.set_visible(ui, tem_copia);
            nao_tocou(ui, c, erro);
        }
    }
}

/// O vídeo abre: o player, a barra e o tocar (o áudio do chat para: um som por vez).
fn tocar_o_arquivo(ui: &mut Ui, c: FrmVisualizadorVideoComponents, arquivo: PathBuf, duracao: Option<f64>) {
    chat::audio::parar(ui);
    c.vidVideo.set_file(ui, arquivo.to_string_lossy());
    let form = c.form.id;
    ui.with_form::<FrmVisualizadorVideo>(form, move |frm, _| {
        frm.data.aberto = Some(arquivo);
        frm.data.duracao = duracao;
    });
    c.btnAbrirVideo.set_visible(ui, true);
    c.lytEstadoVideo.set_visible(ui, false);
    c.vidVideo.set_visible(ui, true);
    c.pnlControlesVideo.set_visible(ui, true);
    ui.without_change_events(|ui| {
        c.trkVideo.set_max(ui, duracao.filter(|d| *d > 0.0).unwrap_or(1.0));
        c.trkVideo.set_value(ui, 0.0);
    });
    c.tmrVideo.set_enabled(ui, true);
    aplicar_o_som(ui, c, Som::default());
    escolher_a_velocidade(ui, c, 1.0);
    let tela_cheia = matches!(ui.extension::<InicioPedido>().0, Some((de, i)) if de == form && i.tela_cheia);
    if let Err(erro) = Player::play(ui, c.vidVideo.id) {
        // O texto do sistema traz o caminho: só o tipo vai ao registro (o `on_error` mostra).
        tracing::info!(tamanho = erro.len(), "o player não começou a tocar");
        return;
    }
    if tela_cheia {
        mudar_a_tela_cheia(ui, c, true);
    }
    atualizar_a_barra(ui, c, duracao);
    ui.set_focus(c.trkVideo.id);
}

/// O player abriu o arquivo (o `on_ready`, depois do `play`): a posição em que a bolha estava (a
/// busca antes de abrir se perderia: o player recomeça o relógio ao abrir).
pub(crate) fn o_player_abriu(ui: &mut Ui, c: FrmVisualizadorVideoComponents, duracao: Option<f64>) {
    let inicio = match ui.extension::<InicioPedido>().0.take() {
        Some((de, inicio)) if de == c.form.id => inicio,
        outro => {
            ui.extension::<InicioPedido>().0 = outro;
            Inicio::default()
        }
    };
    if inicio.posicao > 0.0 && inicio.posicao.is_finite() {
        Player::seek(ui, c.vidVideo.id, inicio.posicao);
    }
    atualizar_a_barra(ui, c, duracao);
}

/// O vídeo não toca (a conferência, ou o `on_error` do player): o aviso no lugar dele, sem a barra,
/// e o foco no "Fechar". O "Abrir" fica, se há a cópia (outro programa pode ter o codec).
pub(crate) fn nao_tocou(ui: &mut Ui, c: FrmVisualizadorVideoComponents, erro: ErroDoVideo) {
    c.tmrVideo.set_enabled(ui, false);
    if c.vidVideo.visible(ui) {
        Player::stop(ui, c.vidVideo.id);
    }
    c.vidVideo.set_visible(ui, false);
    c.pnlControlesVideo.set_visible(ui, false);
    mostrar_o_estado(ui, c, &texto_do_erro(erro));
    ui.set_focus(c.btnFecharVideo.id);
}

/// O `on_error` do `VideoPlayer`: o texto dele é o do sistema (com o caminho), sem tipo; o aviso sai
/// do formato ([`erro_do_player`]).
pub(crate) fn o_player_falhou(ui: &mut Ui, c: FrmVisualizadorVideoComponents, extensao: &str) {
    nao_tocou(ui, c, erro_do_player(extensao));
}

/// Fecha o visualizador aberto (o "Fechar", o Esc, o fim da sessão): o player para, e o foco volta
/// para onde estava. Fora de um handler do próprio form: quem está nele fecha pelo
/// [`fechar_depois`].
pub fn fechar(ui: &mut Ui) {
    let Some((form, antes)) = ui.extension::<Aberto>().0.take() else {
        return;
    };
    if let Some(c) = FrmVisualizadorVideo::components_of(ui, form) {
        c.tmrVideo.set_enabled(ui, false);
        Player::stop(ui, c.vidVideo.id);
        // Fechar em tela cheia devolve a janela.
        if em_tela_cheia(ui, c) {
            mudar_a_tela_cheia(ui, c, false);
        }
    }
    ui.extension::<InicioPedido>().0 = None;
    if ui.contains(form) {
        ui.free(form);
    }
    if let Some(antes) = antes.filter(|&id| ui.contains(id)) {
        ui.set_focus(antes);
    }
}

/// O "Fechar" e o Esc: o visualizador fecha depois do handler.
pub(crate) fn fechar_depois(ui: &mut Ui) {
    ui.poster().post(fechar);
}

/// A barra segue o player (o `Timer`, o `on_ready`, os botões): o tempo, a posição e o botão de
/// tocar. A `duracao` é a da conferência, até o player saber a dele.
pub(crate) fn atualizar_a_barra(ui: &mut Ui, c: FrmVisualizadorVideoComponents, duracao: Option<f64>) {
    let id = c.vidVideo.id;
    let Some((posicao, tocando, _)) = Player::clock_state(ui, id) else {
        return;
    };
    let duracao = Player::duration(ui, id)
        .filter(|d| d.is_finite() && *d > 0.0)
        .or(duracao);
    let tempo = texto_do_tempo(Some(posicao), duracao);
    if c.lblTempoVideo.text(ui) != tempo {
        c.lblTempoVideo.set_text(ui, tempo);
    }
    // A posição que o código põe não dispara o `on_change` (o da VCL): só a da pessoa busca.
    ui.without_change_events(|ui| {
        if let Some(duracao) = duracao
            && (c.trkVideo.max(ui) - duracao).abs() > f64::EPSILON
        {
            c.trkVideo.set_max(ui, duracao);
        }
        if (c.trkVideo.value(ui) - posicao).abs() > f64::EPSILON {
            c.trkVideo.set_value(ui, posicao);
        }
    });
    let (icone, dica) = botao_de_tocar(tocando);
    if c.btnTocarVideo.icon(ui) != icone {
        c.btnTocarVideo.set_icon(ui, icone);
        c.btnTocarVideo.set_hint(ui, dica);
    }
}

/// O "Pausar"/"Reproduzir" (e o Espaço): o fim do vídeo começa de novo do início.
pub(crate) fn tocar_ou_pausar(ui: &mut Ui, c: FrmVisualizadorVideoComponents, duracao: Option<f64>) {
    let id = c.vidVideo.id;
    if !c.vidVideo.visible(ui) {
        return;
    }
    let tocando = Player::clock_state(ui, id).is_some_and(|(_, tocando, _)| tocando);
    if tocando {
        Player::pause(ui, id);
    } else if let Err(erro) = Player::play(ui, id) {
        tracing::info!(tamanho = erro.len(), "o player não voltou a tocar");
    }
    atualizar_a_barra(ui, c, duracao);
}

/// O som que o player tem agora (o `volume` e o `muted` dele).
fn som_do_player(ui: &Ui, c: FrmVisualizadorVideoComponents) -> Som {
    Som {
        volume: c.vidVideo.volume(ui),
        mudo: c.vidVideo.muted(ui),
    }
}

/// Põe o `som` no player e na barra: o volume (até 2, o ganho do Aylis), o mudo, a barra do volume
/// (sem o `on_change`), o "%" (em `erro` acima de 100%) e o botão do som.
fn aplicar_o_som(ui: &mut Ui, c: FrmVisualizadorVideoComponents, som: Som) {
    c.vidVideo.set_volume(ui, som.volume);
    c.vidVideo.set_muted(ui, som.mudo);
    let exibido = som.exibido();
    ui.without_change_events(|ui| c.trkVolumeVideo.set_value(ui, exibido));
    c.lblVolumeVideo.set_text(ui, texto_do_volume(exibido));
    let cor = if som.acima_de_cem() { "erro" } else { "texto_titulo" };
    c.lblVolumeVideo.set_text_color(ui, ColorRef::token(cor));
    let destaque = if som.acima_de_cem() { "erro" } else { "primaria" };
    c.trkVolumeVideo.set_accent_color(ui, ColorRef::token(destaque));
    let (icone, dica) = botao_do_som(exibido == 0.0);
    c.btnSomVideo.set_icon(ui, icone);
    c.btnSomVideo.set_hint(ui, dica);
}

/// O "Silenciar"/"Ativar som" (W `alternarMudo`).
pub(crate) fn mudar_o_som(ui: &mut Ui, c: FrmVisualizadorVideoComponents) {
    let som = som_do_player(ui, c).alternar_mudo();
    aplicar_o_som(ui, c, som);
}

/// A barra do volume mudou pela pessoa (W `mudarVolume`): de 5 em 5%, até 200%; o zero é o mudo.
pub(crate) fn mudou_o_volume(ui: &mut Ui, c: FrmVisualizadorVideoComponents, valor: f64) {
    aplicar_o_som(ui, c, Som::na_barra(valor));
}

/// O "Velocidade": o menu com as do web, para cima do botão (a barra fica no pé).
pub(crate) fn abrir_o_menu_da_velocidade(ui: &mut Ui, c: FrmVisualizadorVideoComponents) {
    let canto = ui
        .absolute_rect(c.btnVelocidadeVideo.id)
        .map_or(PointF::ZERO, |r| PointF::new(r.x, r.y));
    aylis::controls::PopupMenu::popup(ui, c.pmnVelocidadeVideo.id, canto);
}

/// Os itens do menu da velocidade, na ordem de [`VELOCIDADES`].
fn itens_da_velocidade(c: FrmVisualizadorVideoComponents) -> [ComponentId; 10] {
    [
        c.mniVelocidade025.id,
        c.mniVelocidade050.id,
        c.mniVelocidade075.id,
        c.mniVelocidade100.id,
        c.mniVelocidade125.id,
        c.mniVelocidade150.id,
        c.mniVelocidade175.id,
        c.mniVelocidade200.id,
        c.mniVelocidade250.id,
        c.mniVelocidade300.id,
    ]
}

/// O item `item` do menu da velocidade foi escolhido.
pub(crate) fn escolheu_a_velocidade(ui: &mut Ui, c: FrmVisualizadorVideoComponents, item: ComponentId) {
    if let Some(i) = itens_da_velocidade(c).iter().position(|&id| id == item) {
        escolher_a_velocidade(ui, c, VELOCIDADES[i]);
    }
}

/// A velocidade no player (o `rate`; fora de 1x o Aylis cala o som), no botão e no menu (marcada).
pub(crate) fn escolher_a_velocidade(ui: &mut Ui, c: FrmVisualizadorVideoComponents, velocidade: f64) {
    c.vidVideo.set_rate(ui, velocidade);
    c.btnVelocidadeVideo.set_text(ui, rotulo_da_velocidade(velocidade));
    for (id, v) in itens_da_velocidade(c).into_iter().zip(VELOCIDADES) {
        MenuItem { id }.set_checked(ui, (v - velocidade).abs() < f64::EPSILON);
    }
}

/// O visualizador está em tela cheia (a barra de cima some nela).
pub fn em_tela_cheia(ui: &Ui, c: FrmVisualizadorVideoComponents) -> bool {
    !c.pnlTopoVideo.visible(ui)
}

/// Entra na tela cheia, ou sai (W `alternarTelaCheia`): a janela principal inteira no monitor dela,
/// só com o vídeo e a barra do player.
pub(crate) fn mudar_a_tela_cheia(ui: &mut Ui, c: FrmVisualizadorVideoComponents, tela_cheia: bool) {
    if let Some(principal) = FrmPrincipal::components(ui) {
        ui.window_command(principal.form.id, aylis::core::WindowCommand::SetFullscreen(tela_cheia));
    }
    c.pnlTopoVideo.set_visible(ui, !tela_cheia);
    let (icone, dica) = botao_da_tela_cheia(tela_cheia);
    c.btnTelaCheiaVideo.set_icon(ui, icone);
    c.btnTelaCheiaVideo.set_hint(ui, dica);
}

/// O "Tela cheia"/"Sair da tela cheia" e o duplo clique no vídeo.
pub(crate) fn alternar_a_tela_cheia(ui: &mut Ui, c: FrmVisualizadorVideoComponents) {
    let tela_cheia = !em_tela_cheia(ui, c);
    mudar_a_tela_cheia(ui, c, tela_cheia);
}

/// A posição mudou pela pessoa (o arraste, as setas): busca, se ela foi para longe de onde o player
/// está (a barra segue o player sem o `on_change`, mas a folga fica para o arraste que repete o
/// lugar).
pub(crate) fn mudou_a_posicao(ui: &mut Ui, c: FrmVisualizadorVideoComponents, pedida: f64) {
    let id = c.vidVideo.id;
    if e_busca(pedida, Player::position(ui, id)) {
        Player::seek(ui, id, pedida.max(0.0));
    }
}

/// O "Abrir": a cópia com o nome (terminada na extensão do vídeo) no programa do sistema. O que o
/// sistema não abre vira aviso.
pub(crate) fn abrir_no_sistema(ui: &mut Ui, aberto: &std::path::Path) {
    if AppLink::open_app(ui, &aberto.to_string_lossy()).is_ok() {
        return;
    }
    // Sem o erro, que traz o caminho com o nome do anexo.
    tracing::warn!("o programa do sistema não abriu o vídeo");
    let titulo = aylis::tr("Abrir no programa do sistema");
    if let Err(erro) = dialogos::avisar(ui, titulo, texto_do_erro(ErroDoVideo::NaoAbriu), |_| {}) {
        tracing::warn!(%erro, "o aviso do vídeo que não abriu no sistema não apareceu");
    }
}

/// O foco está num botão do visualizador (o Espaço é o clique dele, não o tocar).
pub(crate) fn foco_num_botao(ui: &Ui, c: FrmVisualizadorVideoComponents) -> bool {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return false;
    };
    let botoes = [
        c.btnFecharVideo.id,
        c.btnAbrirVideo.id,
        c.btnBaixarVideo.id,
        c.btnTocarVideo.id,
        c.btnSomVideo.id,
        c.btnVelocidadeVideo.id,
        c.btnTelaCheiaVideo.id,
    ];
    ui.focused(principal.form.id).is_some_and(|f| botoes.contains(&f))
}

/// A pílula do estado ("Carregando vídeo", o aviso), no meio, na largura do texto (até a da janela).
fn mostrar_o_estado(ui: &mut Ui, c: FrmVisualizadorVideoComponents, texto: &str) {
    c.lblEstadoVideo.set_text(ui, texto);
    let mut largura = largura_do_rotulo(ui, c.lblEstadoVideo) + folga_horizontal(ui, c.pnlEstadoVideo.id) + 2.0;
    // O form que acabou de entrar ainda não passou pelo layout (largura zero): sem o limite.
    if let Some(janela) = ui.control(c.form.id).map(|cb| cb.bounds().width).filter(|w| *w > 0.0) {
        largura = largura.min((janela - 2.0 * SOBRA_DA_PILULA).max(160.0));
    }
    c.pnlEstadoVideo.set_width(ui, f64::from(largura.ceil()));
    c.lytEstadoVideo.set_visible(ui, true);
}

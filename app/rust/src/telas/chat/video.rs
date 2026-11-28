//! Os vídeos nas bolhas do chat (TODO 4.11, FC-408, ANX-05; W `PlayerVideo.vue` e o
//! `MessageContent.vue`; K `ReprodutorVideo.kt`): o primeiro quadro no lugar da foto, com o "play"
//! por cima, e o vídeo **tocando na própria bolha**, como no web (as regras estão no
//! [`super::midia`]; o visualizador, no [`crate::telas::visualizador_video`]).
//!
//! - **Na bolha** (W `PlayerVideo.vue` sem o `completo`): o clique (ou o Espaço) toca ou pausa ali
//!   mesmo, num `VideoPlayer` por cima do quadro, com a barra embaixo: "Pausar"/"Reproduzir", o
//!   tempo, "Abrir no visualizador" e "Tela cheia". Um vídeo por vez, em todos os chats, e um som
//!   por vez (o áudio do chat para; o áudio que começa pausa o vídeo). A linha reaproveitada por
//!   outra mensagem para o player ([`NaBolha`]); a mesma mensagem de novo continua.
//! - **No visualizador:** o "Abrir no visualizador", o Enter e o duplo clique (este em tela cheia,
//!   como o do web) pausam a bolha e continuam de onde ela estava. O que não decodifica (o primeiro
//!   quadro não saiu, ou o erro do player) e o que não baixa vão ao visualizador, que diz o motivo.
//! - **Ficou de fora** da barra da bolha: a posição que busca e o "Baixar vídeo" (ficam no
//!   visualizador e no menu da mensagem).
//!
//! - **O primeiro quadro** (o `url#t=0.1` do web) sai do arquivo inteiro: o servidor não manda
//!   prévia nem o tamanho do vídeo, e o conteúdo só chega pelo cache (o download da 4.5, com o
//!   SHA-256 conferido; S56). O decodificador escolhe o formato pelo nome: a cópia com o nome
//!   ([`arquivos::copia_para_abrir`], terminada na extensão do vídeo, com a marca da internet) é a
//!   mesma que o visualizador toca e que o "Abrir no programa do sistema" entrega. A minha
//!   otimista (`local:`) usa o arquivo do computador.
//! - **Fora da tela**, no `spawn_blocking`: o [`ReprodutorVideo::primeiro_quadro`] no
//!   [`LADO_DA_MINIATURA_DA_BOLHA`], reduzido pelos pixels quando o decodificador não reduz
//!   ([`imagem_do_quadro`]; IR-58). Fica com as miniaturas das imagens, na chave dele
//!   ([`chave_do_video`]), e a chegada mede as linhas de novo como a da imagem.
//! - **Enquanto não chega** e **o que não decodifica** (o WebM sem as extensões de vídeo do
//!   Windows): só o "play" no fundo da foto; o clique abre o visualizador, que diz o motivo. O
//!   identificador que não casa fica com o ícone quebrado, sem o "play" e sem abrir.
//! - **A mídia só ao clicar** (4.22): o vídeo do servidor fica com o ícone do vídeo e "Clique para
//!   carregar", sem o "play" e sem download, até o clique; o clique carrega o primeiro quadro, e o
//!   seguinte abre ([`miniaturas::espera_o_clique`]).

use std::path::PathBuf;

use aylis::core::{Image, ImageSource};
use aylis::prelude::*;
use conversa_dados::LADO_DA_MINIATURA_DA_BOLHA;
use conversa_midia::{PrimeiroQuadro, ReprodutorVideo, reduzir_os_pixels};

use super::midia::{OrigemDoAnexo, VideoDaBolha, chave_do_video};
use super::miniaturas::{self, Miniatura, Miniaturas};
use crate::generated::{Button, FrmChatComponents, Icon, Label, Panel, Timer, VideoPlayer};
use crate::telas::visualizador_video::ligacao::Inicio;
use crate::telas::{self, arquivos, visualizador_video};

/// O ícone do vídeo que não tem de onde vir.
const ICONE_QUEBRADO: &str = "material:broken_image";
/// O ícone do vídeo que espera o clique (4.22; a câmera de vídeo do web).
const ICONE_DO_VIDEO: &str = "material:videocam";

/// As peças da foto de uma bolha, na cópia do modelo.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PecasDaFoto {
    pub painel: ComponentId,
    pub imagem: ComponentId,
    pub icone: ComponentId,
    pub play: ComponentId,
    /// O "Clique para carregar" da mídia só ao clicar (4.22).
    pub clique: ComponentId,
    /// A bolha é minha (o modelo das peças do player é o da minha).
    pub minha: bool,
}

/// A imagem do primeiro quadro, no tamanho da miniatura: a do quadro, ou a reduzida pelos pixels
/// quando o decodificador entregou maior (o Media Foundation sem a placa de vídeo, IR-58). `None`
/// se os pixels não batem com o tamanho.
pub fn imagem_do_quadro(quadro: &PrimeiroQuadro) -> Option<Image> {
    let imagem = quadro.quadro.to_image()?;
    if !quadro.precisa_reduzir() {
        return Some(imagem);
    }
    let para = quadro.miniatura;
    match imagem.source() {
        ImageSource::Rgba { width, height, pixels } => {
            reduzir_os_pixels(pixels, (*width, *height), para).map(|p| Image::rgba(para.0, para.1, p))
        }
        ImageSource::Bgra { width, height, pixels } => {
            reduzir_os_pixels(pixels, (*width, *height), para).map(|p| Image::bgra(para.0, para.1, p))
        }
        // Um quadro já codificado (nenhum decodificador de vídeo entrega assim): o canvas reduz.
        ImageSource::Encoded(_) => Some(imagem),
    }
}

/// A miniatura do `video` (o primeiro quadro): a que já está na memória ou, sem ela,
/// "carregando", com o pedido feito agora (a resposta volta pelo [`miniaturas::miniatura_chegou`]).
pub fn miniatura_do_video(ui: &mut Ui, video: &VideoDaBolha) -> Miniatura {
    let Some(origem) = video.origem.clone() else {
        return Miniatura::Falhou;
    };
    let chave = chave_do_video(&origem);
    if let Some(m) = ui.extension::<Miniaturas>().buscar(&chave) {
        return m;
    }
    ui.extension::<Miniaturas>()
        .guardar(chave.clone(), Miniatura::Carregando);
    let (nome, extensao) = (video.nome.clone(), video.extensao.clone());
    carregar_o_quadro(ui, origem, nome, extensao, move |ui, quadro| {
        let miniatura = match quadro {
            Some((imagem, original)) => Miniatura::Pronta { imagem, original },
            None => Miniatura::Falhou,
        };
        ui.extension::<Miniaturas>().guardar(chave.clone(), miniatura);
        miniaturas::miniatura_chegou(ui, &chave);
    });
    Miniatura::Carregando
}

/// O primeiro quadro de `origem` fora da tela: o download pelo cache e a cópia com o nome, ou o
/// arquivo do computador; `ao_chegar` recebe a imagem e o tamanho do vídeo (ou `None`, se não
/// decodificou) na thread da tela. Sem o núcleo (o form sem o app), `None` na hora.
fn carregar_o_quadro(
    ui: &mut Ui,
    origem: OrigemDoAnexo,
    nome: String,
    extensao: String,
    ao_chegar: impl FnOnce(&mut Ui, Option<(Image, (u32, u32))>) + Send + 'static,
) {
    let Some(nucleo) = telas::nucleo(ui) else {
        ao_chegar(ui, None);
        return;
    };
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let arquivo = match origem {
            OrigemDoAnexo::Servidor(identificador) => nucleo.downloads().baixar(&identificador).await.ok(),
            OrigemDoAnexo::Local(caminho) => Some(caminho),
        };
        let cache = nucleo.downloads().cache().cloned();
        let quadro = match arquivo {
            Some(arquivo) => tokio::task::spawn_blocking(move || {
                let caminho = caminho_para_decodificar(cache.as_deref(), arquivo, &nome, &extensao)?;
                match ReprodutorVideo::do_sistema().primeiro_quadro(&caminho, &extensao, LADO_DA_MINIATURA_DA_BOLHA) {
                    Ok(quadro) => imagem_do_quadro(&quadro).map(|imagem| (imagem, (quadro.largura, quadro.altura))),
                    Err(erro) => {
                        // Só o tipo do erro (o texto do sistema traz o caminho, com o nome).
                        tracing::info!(%erro, "o primeiro quadro do vídeo não saiu");
                        None
                    }
                }
            })
            .await
            .ok()
            .flatten(),
            None => None,
        };
        poster.post(move |ui| ao_chegar(ui, quadro));
    });
}

/// O arquivo que o decodificador abre: o do cache vira a cópia com o nome (o formato vai pela
/// extensão); o do computador (a minha otimista) vai como está.
fn caminho_para_decodificar(
    cache: Option<&conversa_dados::CacheDeAnexos>,
    arquivo: PathBuf,
    nome: &str,
    extensao: &str,
) -> Option<PathBuf> {
    let Some(cache) = cache.filter(|c| arquivo.parent() == Some(c.pasta())) else {
        return Some(arquivo);
    };
    match arquivos::copia_para_abrir(cache, &arquivo, &arquivos::nome_para_abrir(nome, extensao)) {
        Ok(copia) => Some(copia),
        Err(erro) => {
            tracing::info!(tipo = ?erro.kind(), "a cópia do vídeo para o primeiro quadro não saiu");
            None
        }
    }
}

/// Põe o primeiro quadro do `video` nas `pecas` (a imagem com o "play", ou só o "play") e liga
/// o clique e o Enter ao visualizador. Devolve o tamanho do vídeo, se o quadro está pronto.
pub(crate) fn preencher_o_video(
    ui: &mut Ui,
    c: &FrmChatComponents,
    pecas: PecasDaFoto,
    video: &VideoDaBolha,
) -> Option<(u32, u32)> {
    let painel = Panel { id: pecas.painel };
    let rotulo = Label { id: pecas.clique };
    let player = pecas_do_player(ui, c, pecas);
    ligar_o_video(ui, c, pecas, player, video.clone());
    if let Some(player) = player {
        acertar_o_player(ui, pecas, player, video);
    }
    if espera_o_clique(ui, video) {
        if let Some(view) = ui.get_mut::<aylis::controls::ImageView>(pecas.imagem) {
            view.set_picture(None);
        }
        let icone = Icon { id: pecas.icone };
        icone.set_visible(ui, true);
        icone.set_icon(ui, ICONE_DO_VIDEO);
        Panel { id: pecas.play }.set_visible(ui, false);
        rotulo.set_visible(ui, true);
        rotulo.set_text(ui, aylis::tr("Clique para carregar"));
        painel.set_hint(ui, aylis::tr("Clique para carregar"));
        return None;
    }
    rotulo.set_visible(ui, false);
    let miniatura = miniatura_do_video(ui, video);
    let imagem = match &miniatura {
        Miniatura::Pronta { imagem, .. } => Some(imagem.clone()),
        _ => None,
    };
    if let Some(view) = ui.get_mut::<aylis::controls::ImageView>(pecas.imagem) {
        view.set_picture(imagem.clone());
    }
    // Sem o quadro, só o "play" no fundo da foto (o ícone por baixo dele embolava, foto
    // `video-no-chat.png`); o ícone quebrado, só para o que não tem de onde vir.
    let tem_origem = video.origem.is_some();
    let icone = Icon { id: pecas.icone };
    icone.set_visible(ui, imagem.is_none() && !tem_origem);
    icone.set_icon(ui, ICONE_QUEBRADO);
    let na_bolha = player.is_some_and(|p| tocando_aqui(ui, p.player, video));
    Panel { id: pecas.play }.set_visible(ui, tem_origem && !na_bolha);
    painel.set_hint(ui, aylis::tr("Reproduzir vídeo"));
    miniatura.original()
}

/// O `video` espera o clique (4.22): a chave na memória é a do primeiro quadro.
fn espera_o_clique(ui: &Ui, video: &VideoDaBolha) -> bool {
    let chave = video.origem.as_ref().map(chave_do_video).unwrap_or_default();
    miniaturas::espera_o_clique(ui, video.origem.as_ref(), &chave)
}

/// As peças do player da bolha, na cópia do modelo (o `VideoPlayer` por cima do quadro e a barra
/// embaixo: o "Pausar"/"Reproduzir", o tempo, o "Abrir no visualizador" e o "Tela cheia").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PecasDoPlayer {
    pub player: ComponentId,
    pub barra: ComponentId,
    pub tocar: ComponentId,
    pub tempo: ComponentId,
    pub tela_cheia: ComponentId,
    pub expandir: ComponentId,
}

/// As peças do player na foto `pecas` (o mesmo caminho do modelo, sem procurar pelo nome).
fn pecas_do_player(ui: &Ui, c: &FrmChatComponents, pecas: PecasDaFoto) -> Option<PecasDoPlayer> {
    let (modelo, ids) = if pecas.minha {
        (
            c.pnlFotoPropria.id,
            [
                c.vidFotoPropria.id,
                c.pnlBarraVideoPropria.id,
                c.btnTocarVideoPropria.id,
                c.lblTempoVideoPropria.id,
                c.btnTelaCheiaVideoPropria.id,
                c.btnExpandirVideoPropria.id,
            ],
        )
    } else {
        (
            c.pnlFotoOutro.id,
            [
                c.vidFotoOutro.id,
                c.pnlBarraVideoOutro.id,
                c.btnTocarVideoOutro.id,
                c.lblTempoVideoOutro.id,
                c.btnTelaCheiaVideoOutro.id,
                c.btnExpandirVideoOutro.id,
            ],
        )
    };
    let [
        Some(player),
        Some(barra),
        Some(tocar),
        Some(tempo),
        Some(tela_cheia),
        Some(expandir),
    ] = ids.map(|peca| super::ligacao::peca_da_copia(ui, modelo, peca, pecas.painel))
    else {
        return None;
    };
    Some(PecasDoPlayer {
        player,
        barra,
        tocar,
        tempo,
        tela_cheia,
        expandir,
    })
}

/// O vídeo que toca na bolha agora (um por vez, em todos os chats).
#[derive(Default)]
struct NaBolha(Option<Tocando>);

/// O vídeo na bolha: as peças, o `Timer` do chat que olha o player e o vídeo (a chave é a do
/// primeiro quadro: a linha reaproveitada por outra mensagem para o player).
#[derive(Clone)]
struct Tocando {
    pecas: PecasDoPlayer,
    play: ComponentId,
    timer: ComponentId,
    chave: String,
    video: VideoDaBolha,
    /// O arquivo ainda vem (o download pelo cache e a cópia com o nome).
    abrindo: bool,
}

/// O `video` está no `player` da bolha (tocando, pausado ou abrindo).
fn tocando_aqui(ui: &Ui, player: ComponentId, video: &VideoDaBolha) -> bool {
    let chave = video.origem.as_ref().map(chave_do_video).unwrap_or_default();
    ui.extension_ref::<NaBolha>()
        .and_then(|n| n.0.as_ref())
        .is_some_and(|t| t.pecas.player == player && t.chave == chave)
}

/// A linha passou a outra mensagem (ou a mesma de novo): o player da cópia fica com o vídeo dela,
/// se é o que toca; senão, escondido (o que tocava nesta cópia, de outra mensagem, para).
fn acertar_o_player(ui: &mut Ui, pecas: PecasDaFoto, player: PecasDoPlayer, video: &VideoDaBolha) {
    let atual = ui.extension_ref::<NaBolha>().and_then(|n| n.0.clone());
    match atual {
        Some(t) if t.pecas.player == player.player && tocando_aqui(ui, player.player, video) => {
            // A mesma mensagem de novo: continua onde estava, com o "play" do quadro escondido.
            Panel { id: pecas.play }.set_visible(ui, false);
            atualizar_na_bolha(ui);
        }
        Some(t) if t.pecas.player == player.player => {
            parar_na_bolha(ui);
            esconder_o_player(ui, player);
        }
        _ => esconder_o_player(ui, player),
    }
}

fn esconder_o_player(ui: &mut Ui, player: PecasDoPlayer) {
    Panel { id: player.barra }.set_visible(ui, false);
    let video = VideoPlayer { id: player.player };
    if video.visible(ui) {
        video.set_visible(ui, false);
    }
}

/// O clique (e o Espaço) no vídeo da bolha (W `cliqueNoVideo` do `PlayerVideo.vue` na bolha): o
/// que espera o clique (4.22) carrega o primeiro quadro; o outro toca ou pausa ali mesmo. O que não
/// decodifica (o primeiro quadro não saiu) abre no visualizador, que diz o motivo.
fn tocar_ou_carregar(
    ui: &mut Ui,
    c: &FrmChatComponents,
    pecas: PecasDaFoto,
    player: Option<PecasDoPlayer>,
    video: VideoDaBolha,
) {
    let chave = video.origem.as_ref().map(chave_do_video).unwrap_or_default();
    if miniaturas::liberar_se_espera(ui, video.origem.as_ref(), &chave) {
        return;
    }
    let Some(origem) = video.origem.clone() else {
        return;
    };
    let falhou = matches!(ui.extension::<Miniaturas>().buscar(&chave), Some(Miniatura::Falhou));
    let Some(player) = player.filter(|_| !falhou) else {
        abrir_o_video(ui, video);
        return;
    };
    if tocando_aqui(ui, player.player, &video) {
        alternar_na_bolha(ui);
        return;
    }
    // Outro vídeo (ou nenhum): o que tocava para, e o áudio do chat também (um som por vez).
    parar_na_bolha(ui);
    super::audio::parar(ui);
    ui.extension::<NaBolha>().0 = Some(Tocando {
        pecas: player,
        play: pecas.play,
        timer: c.tmrVideoNaBolha.id,
        chave: chave.clone(),
        video: video.clone(),
        abrindo: true,
    });
    Panel { id: pecas.play }.set_visible(ui, false);
    let (nome, extensao) = (video.nome.clone(), video.extensao.clone());
    carregar_o_arquivo(ui, origem, nome, extensao, move |ui, arquivo| {
        tocar_o_arquivo_na_bolha(ui, &chave, player.player, arquivo);
    });
}

/// O arquivo do vídeo, fora da tela, como o do primeiro quadro (o download pelo cache e a cópia com
/// o nome, ou o do computador); `ao_chegar` recebe o caminho (ou `None`) na thread da tela.
fn carregar_o_arquivo(
    ui: &mut Ui,
    origem: OrigemDoAnexo,
    nome: String,
    extensao: String,
    ao_chegar: impl FnOnce(&mut Ui, Option<PathBuf>) + Send + 'static,
) {
    let Some(nucleo) = telas::nucleo(ui) else {
        ao_chegar(ui, None);
        return;
    };
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let arquivo = match origem {
            OrigemDoAnexo::Servidor(identificador) => nucleo.downloads().baixar(&identificador).await.ok(),
            OrigemDoAnexo::Local(caminho) => Some(caminho),
        };
        let cache = nucleo.downloads().cache().cloned();
        let caminho = match arquivo {
            Some(arquivo) => tokio::task::spawn_blocking(move || {
                caminho_para_decodificar(cache.as_deref(), arquivo, &nome, &extensao)
            })
            .await
            .ok()
            .flatten(),
            None => None,
        };
        poster.post(move |ui| ao_chegar(ui, caminho));
    });
}

/// O arquivo chegou: toca na bolha, se ela ainda espera este vídeo (a linha pode ter passado a
/// outra mensagem). O que não veio abre no visualizador, que diz o motivo.
fn tocar_o_arquivo_na_bolha(ui: &mut Ui, chave: &str, player: ComponentId, arquivo: Option<PathBuf>) {
    let Some(t) = ui
        .extension_ref::<NaBolha>()
        .and_then(|n| n.0.clone())
        .filter(|t| t.chave == chave && t.pecas.player == player && t.abrindo)
    else {
        return;
    };
    if !ui.contains(player) {
        ui.extension::<NaBolha>().0 = None;
        return;
    }
    let Some(arquivo) = arquivo else {
        parar_na_bolha(ui);
        abrir_o_video(ui, t.video);
        return;
    };
    if let Some(n) = ui.extension::<NaBolha>().0.as_mut() {
        n.abrindo = false;
    }
    let p = t.pecas;
    let video = VideoPlayer { id: p.player };
    video.set_file(ui, arquivo.to_string_lossy());
    video.set_visible(ui, true);
    Panel { id: p.barra }.set_visible(ui, true);
    ligar_o_player(ui, p);
    ui.on(t.timer, "on_timer", |ui, _, _| atualizar_na_bolha(ui));
    Timer { id: t.timer }.set_enabled(ui, true);
    if let Err(erro) = aylis::media::VideoPlayer::play(ui, p.player) {
        // O texto do sistema traz o caminho: só o tamanho vai ao registro (o `on_error` abre).
        tracing::info!(tamanho = erro.len(), "o vídeo não começou a tocar na bolha");
    }
    atualizar_na_bolha(ui);
}

/// Os eventos do player da cópia (não vão na cópia): o fim volta ao "Reproduzir"; o erro (o codec
/// que falta) abre no visualizador, que diz o motivo.
fn ligar_o_player(ui: &mut Ui, p: PecasDoPlayer) {
    ui.on(p.player, "on_end", |ui, _, _| atualizar_na_bolha(ui));
    // O `on_ready` vem antes de o player começar a tocar (o `play` pedido enquanto abria).
    ui.on(p.player, "on_ready", |ui, _, _| ui.poster().post(atualizar_na_bolha));
    ui.on(p.player, "on_error", |ui, _, _| {
        tracing::warn!("o VideoPlayer da bolha não tocou o vídeo");
        let video = ui
            .extension_ref::<NaBolha>()
            .and_then(|n| n.0.as_ref())
            .map(|t| t.video.clone());
        parar_na_bolha(ui);
        if let Some(video) = video {
            abrir_o_video(ui, video);
        }
    });
}

/// Pausa ou continua o vídeo da bolha (o fim começa de novo do início).
fn alternar_na_bolha(ui: &mut Ui) {
    let Some(t) = ui.extension_ref::<NaBolha>().and_then(|n| n.0.clone()) else {
        return;
    };
    if t.abrindo || !ui.contains(t.pecas.player) {
        return;
    }
    let id = t.pecas.player;
    if acabou(ui, id) {
        // O fim começa de novo do início.
        super::audio::parar(ui);
        aylis::media::VideoPlayer::seek(ui, id, 0.0);
        if let Err(erro) = aylis::media::VideoPlayer::play(ui, id) {
            tracing::info!(tamanho = erro.len(), "o vídeo não recomeçou na bolha");
        }
    } else if aylis::media::VideoPlayer::is_playing(ui, id) {
        aylis::media::VideoPlayer::pause(ui, id);
    } else {
        super::audio::parar(ui);
        if let Err(erro) = aylis::media::VideoPlayer::play(ui, id) {
            tracing::info!(tamanho = erro.len(), "o vídeo não voltou a tocar na bolha");
        }
    }
    atualizar_na_bolha(ui);
}

/// O player da bolha chegou ao fim (a posição na duração, ou o relógio parado no fim).
fn acabou(ui: &Ui, id: ComponentId) -> bool {
    let posicao = aylis::media::VideoPlayer::position(ui, id);
    aylis::media::VideoPlayer::duration(ui, id).is_some_and(|d| d > 0.0 && posicao >= d)
}

/// Pausa o vídeo da bolha, se toca (o áudio do chat que começa; um som por vez).
pub fn pausar_na_bolha(ui: &mut Ui) {
    let Some(t) = ui.extension_ref::<NaBolha>().and_then(|n| n.0.clone()) else {
        return;
    };
    if ui.contains(t.pecas.player) && aylis::media::VideoPlayer::is_playing(ui, t.pecas.player) {
        aylis::media::VideoPlayer::pause(ui, t.pecas.player);
        atualizar_na_bolha(ui);
    }
}

/// Para o vídeo da bolha (outro vídeo, a linha reaproveitada): o player para e some, a barra também,
/// e o "play" volta ao quadro.
pub(crate) fn parar_na_bolha(ui: &mut Ui) {
    let Some(t) = ui.extension::<NaBolha>().0.take() else {
        return;
    };
    if ui.contains(t.timer) {
        Timer { id: t.timer }.set_enabled(ui, false);
    }
    if !ui.contains(t.pecas.player) {
        return;
    }
    aylis::media::VideoPlayer::stop(ui, t.pecas.player);
    esconder_o_player(ui, t.pecas);
    if ui.contains(t.play) {
        Panel { id: t.play }.set_visible(ui, true);
    }
}

/// A barra da bolha segue o player (o `Timer` do chat, os botões, o fim): o tempo e o
/// "Pausar"/"Reproduzir". O player que sumiu (o chat fechou) esquece o vídeo.
fn atualizar_na_bolha(ui: &mut Ui) {
    let Some(t) = ui.extension_ref::<NaBolha>().and_then(|n| n.0.clone()) else {
        return;
    };
    if !ui.contains(t.pecas.player) {
        ui.extension::<NaBolha>().0 = None;
        if ui.contains(t.timer) {
            Timer { id: t.timer }.set_enabled(ui, false);
        }
        return;
    }
    let id = t.pecas.player;
    let (posicao, tocando) =
        aylis::media::VideoPlayer::clock_state(ui, id).map_or((0.0, false), |(posicao, tocando, _)| (posicao, tocando));
    let duracao = aylis::media::VideoPlayer::duration(ui, id);
    // Passou do fim: o "Reproduzir" (o relógio do player só para na pintura dele, que pode não vir).
    let (posicao, tocando) = match duracao {
        Some(d) if acabou(ui, id) => (d, false),
        _ => (posicao, tocando),
    };
    let tempo = visualizador_video::texto_do_tempo(Some(posicao), duracao);
    let rotulo = Label { id: t.pecas.tempo };
    if rotulo.text(ui) != tempo {
        rotulo.set_text(ui, tempo);
    }
    let (icone, dica) = visualizador_video::botao_de_tocar(tocando || t.abrindo);
    let botao = Button { id: t.pecas.tocar };
    if botao.icon(ui) != icone {
        botao.set_icon(ui, icone);
        botao.set_hint(ui, dica);
    }
}

/// O "Abrir no visualizador" e o "Tela cheia" da bolha (e o duplo clique, W `alternarTelaCheia`
/// no vídeo): o vídeo pausa na bolha (W `expandir`) e continua no visualizador, de onde estava.
fn expandir(ui: &mut Ui, video: VideoDaBolha, player: Option<PecasDoPlayer>, tela_cheia: bool) {
    let posicao = match player {
        Some(p) if tocando_aqui(ui, p.player, &video) => {
            pausar_na_bolha(ui);
            aylis::media::VideoPlayer::position(ui, p.player)
        }
        _ => 0.0,
    };
    abrir_o_video_em(ui, video, Inicio { posicao, tela_cheia });
}

/// O clique e as teclas em `painel` (trocam a cada preenchimento: a linha passa a outra mensagem):
/// o clique e o Espaço tocam ou pausam na bolha; o Enter e o duplo clique abrem no visualizador (o
/// duplo, em tela cheia); os botões da barra. Sem origem, nada.
fn ligar_o_video(
    ui: &mut Ui,
    c: &FrmChatComponents,
    pecas: PecasDaFoto,
    player: Option<PecasDoPlayer>,
    video: VideoDaBolha,
) {
    let painel = pecas.painel;
    let (no_clique, comps) = (video.clone(), *c);
    ui.on(painel, "on_click", move |ui, _, _| {
        tocar_ou_carregar(ui, &comps, pecas, player, no_clique.clone());
    });
    let no_duplo = video.clone();
    ui.on(painel, "on_dbl_click", move |ui, _, _| {
        if no_duplo.origem.is_some() && !espera_o_clique(ui, &no_duplo) {
            expandir(ui, no_duplo.clone(), player, true);
        }
    });
    let na_tecla = video.clone();
    ui.on(painel, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        if tecla.repeat {
            return;
        }
        match tecla.key {
            Key::Space => {
                ui.reply("handled", true);
                tocar_ou_carregar(ui, &comps, pecas, player, na_tecla.clone());
            }
            Key::Enter => {
                ui.reply("handled", true);
                if espera_o_clique(ui, &na_tecla) {
                    tocar_ou_carregar(ui, &comps, pecas, player, na_tecla.clone());
                } else {
                    expandir(ui, na_tecla.clone(), player, false);
                }
            }
            _ => {}
        }
    });
    let Some(p) = player else {
        return;
    };
    ui.on(p.tocar, "on_click", |ui, _, _| alternar_na_bolha(ui));
    let no_expandir = video.clone();
    ui.on(p.expandir, "on_click", move |ui, _, _| {
        expandir(ui, no_expandir.clone(), player, false);
    });
    ui.on(p.tela_cheia, "on_click", move |ui, _, _| {
        expandir(ui, video.clone(), player, true);
    });
}

/// Abre o `video` no visualizador, depois do handler (ele fica por cima da janela).
pub(crate) fn abrir_o_video(ui: &mut Ui, video: VideoDaBolha) {
    abrir_o_video_em(ui, video, Inicio::default());
}

/// O [`abrir_o_video`] no [`Inicio`] (a posição da bolha, a tela cheia).
fn abrir_o_video_em(ui: &mut Ui, video: VideoDaBolha, inicio: Inicio) {
    if video.origem.is_none() {
        return;
    }
    ui.poster().post(move |ui| {
        if let Err(erro) = visualizador_video::ligacao::abrir_do_chat_em(ui, video, inicio) {
            tracing::warn!(%erro, "o visualizador de vídeo não abriu");
        }
    });
}

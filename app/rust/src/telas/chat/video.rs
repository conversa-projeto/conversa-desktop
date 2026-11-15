//! Os vídeos nas bolhas do chat (TODO 4.11, FC-408, ANX-05; W `PlayerVideo.vue` e o
//! `MessageContent.vue`; K `ReprodutorVideo.kt`): o primeiro quadro no lugar da foto, com o "play"
//! por cima, e o clique (ou o Enter) que abre o visualizador de vídeo (as regras estão no
//! [`super::midia`]; o visualizador, no [`crate::telas::visualizador_video`]).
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
use crate::generated::{Icon, Label, Panel};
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
pub(crate) fn preencher_o_video(ui: &mut Ui, pecas: PecasDaFoto, video: &VideoDaBolha) -> Option<(u32, u32)> {
    let painel = Panel { id: pecas.painel };
    let rotulo = Label { id: pecas.clique };
    ligar_o_video(ui, pecas.painel, video.clone());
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
    Panel { id: pecas.play }.set_visible(ui, tem_origem);
    painel.set_hint(ui, aylis::tr("Reproduzir vídeo"));
    miniatura.original()
}

/// O `video` espera o clique (4.22): a chave na memória é a do primeiro quadro.
fn espera_o_clique(ui: &Ui, video: &VideoDaBolha) -> bool {
    let chave = video.origem.as_ref().map(chave_do_video).unwrap_or_default();
    miniaturas::espera_o_clique(ui, video.origem.as_ref(), &chave)
}

/// O clique no vídeo: o que espera carrega o primeiro quadro; o outro abre no visualizador.
fn abrir_ou_carregar(ui: &mut Ui, video: VideoDaBolha) {
    let chave = video.origem.as_ref().map(chave_do_video).unwrap_or_default();
    if !miniaturas::liberar_se_espera(ui, video.origem.as_ref(), &chave) {
        abrir_o_video(ui, video);
    }
}

/// O clique e o Enter (ou o Espaço) em `painel` abrem o `video` no visualizador (trocam a cada
/// preenchimento: a linha passa a outra mensagem). Sem origem, nada abre.
fn ligar_o_video(ui: &mut Ui, painel: ComponentId, video: VideoDaBolha) {
    let no_clique = video.clone();
    ui.on(painel, "on_click", move |ui, _, _| {
        abrir_ou_carregar(ui, no_clique.clone());
    });
    ui.on(painel, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        if matches!(tecla.key, Key::Enter | Key::Space) && !tecla.repeat {
            ui.reply("handled", true);
            abrir_ou_carregar(ui, video.clone());
        }
    });
}

/// Abre o `video` no visualizador, depois do handler (ele fica por cima da janela).
pub(crate) fn abrir_o_video(ui: &mut Ui, video: VideoDaBolha) {
    if video.origem.is_none() {
        return;
    }
    ui.poster().post(move |ui| {
        if let Err(erro) = visualizador_video::ligacao::abrir_do_chat(ui, video) {
            tracing::warn!(%erro, "o visualizador de vídeo não abriu");
        }
    });
}

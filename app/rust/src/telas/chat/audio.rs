//! Os áudios das mensagens no chat (TODO 4.8, FC-405, ANX-10; W `AudioPlayerGravacao.vue`,
//! `AudioPlayerArquivo.vue` e `useAudioPlayer.ts`; K o "Áudio" do `ChatViewModel.kt` e o
//! `AudioNaConversa`):
//!
//! - um player só no app ([`PlayerAudio`], do `conversa-midia`): tocar um áudio para o que estava
//!   tocando;
//! - o botão de cada áudio toca e pausa. Na primeira vez, o arquivo vem do cache dos anexos (o
//!   download espera fora da tela, com a roda no lugar do botão; o último pedido é o que toca); a
//!   minha ainda saindo toca o arquivo escolhido;
//! - o áudio de outra pessoa ainda não ouvido fica com o botão verde, e o primeiro *play* o marca
//!   como ouvido (o banco na hora e o `POST /mensagem/reproduzir`, uma vez; o Kotlin, que não
//!   manda o da própria pessoa);
//! - a barra mostra a posição e busca, só no áudio que está no player (K `buscarAudio`); o tempo
//!   embaixo, "atual / total" tocando ou parado no meio, senão o total (a duração do servidor, ou a
//!   que o player achou ao tocar), e "--:--" sem ele. A hora da mensagem vai na linha do tempo de
//!   cada áudio (o `#status` do web); a bolha só de áudio não leva a hora dela;
//! - com a onda que quem enviou mediu (a `intensidade`, 4.19, FC-421; W `OndaAudio.vue`), a barra é
//!   a onda, pintada até a posição, sem baixar o arquivo; sem ela, a barra fina com o polegar;
//! - o áudio para ao sair da conversa ([`parar_se_for_da_conversa`]) e ao entrar em chamada
//!   ([`parar`], que a chamada chama na Etapa 6);
//! - o áudio que toca até o fim chama o próximo (4.20, FC-425, ANX-19; W `tocarProximo`; K
//!   `proximoAudio`): o seguinte da mesma mensagem ou o primeiro da mensagem de baixo, de quem
//!   for; sem áudio nela, para. O próximo baixa e é marcado como ouvido do mesmo jeito do clique.
//!
//! O player é do `Ui` (um só no app), criado na primeira vez; os testes põem o deles
//! ([`usar_o_player`]). O `tmrAudio` do form fica ligado só enquanto há algo tocando, abrindo ou
//! baixando: lê o player 5 vezes por segundo e preenche de novo os áudios das linhas à vista (sem
//! medir as linhas: a altura não muda).
//!
//! Cada áudio é uma cópia do modelo do form (`lytAudioOutro`, `lytAudioPropria`) no lugar dos
//! áudios da bolha: a quantidade muda de uma mensagem para outra, e o modelo da `VirtualList` é um
//! só (o mesmo jeito das respostas da postagem, 3.18).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_dados::{ErroDownload, Nucleo, PREFIXO_LOCAL};
use conversa_midia::{AvisoDoPlayer, EstadoAudio, PlayerAudio};
use conversa_modelo::audio::{
    alturas_da_onda, audios_da, chave_do_audio, partes_da_chave, proxima_velocidade, proximo_audio,
    rotulo_da_velocidade, texto_do_tempo_do_audio,
};
use conversa_modelo::mensagem::{Conteudo, Mensagem, TipoConteudo};

use super::ParteDaBolha;
use super::ligacao::{copias_das_respostas, peca_da_copia};
use crate::componentes::faixa;
use crate::generated::{ActivityIndicator, Button, ButtonStyle, FrmChat, FrmChatComponents, Label, Layout, Waveform};

/// A largura do player na bolha (entre o `w-56` e o `md:w-72` do web).
pub const LARGURA_DO_AUDIO: f32 = 260.0;

/// O player do app e o que o chat aberto guarda dos áudios (no `Ui`).
#[derive(Default)]
struct AudiosDoApp {
    player: Option<PlayerAudio>,
    /// O áudio que está baixando para tocar: um só, o último pedido (K `baixandoAudio`).
    baixando: Option<String>,
    /// A duração que o player achou, por chave: o áudio que saiu do player continua mostrando
    /// (K `duracoes`).
    duracoes: HashMap<String, f64>,
}

/// O player do app (o do sistema, na primeira vez), na velocidade escolhida (9.8).
pub(crate) fn player(ui: &mut Ui) -> PlayerAudio {
    let velocidade = velocidade(ui);
    let player = ui
        .extension::<AudiosDoApp>()
        .player
        .get_or_insert_with(PlayerAudio::do_sistema)
        .clone();
    player.definir_velocidade(velocidade);
    player
}

/// A velocidade dos áudios (9.8, FC-422, ANX-18; W `useAudioPlayer.ts`): a do núcleo, guardada nas
/// preferências do computador; sem o núcleo, 1x.
fn velocidade(ui: &Ui) -> f64 {
    crate::telas::nucleo(ui).map_or(1.0, |nucleo| nucleo.velocidade_do_audio())
}

/// O clique no botão de velocidade de qualquer áudio (W `trocarVelocidade`): a próxima (1x → 1,5x
/// → 2x → 3x → 1x) vale para todos os áudios, para o que está tocando na hora (de onde está), e
/// fica guardada no computador; os botões à vista mostram a nova.
fn trocar_a_velocidade(ui: &mut Ui, form: ComponentId) {
    let proxima = proxima_velocidade(velocidade(ui));
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        nucleo.definir_velocidade_do_audio(proxima);
    }
    if let Some(player) = ui.extension::<AudiosDoApp>().player.clone() {
        player.definir_velocidade(velocidade(ui));
    }
    atualizar(ui, form);
}

/// Troca o player do app (os testes põem o do `AbridorFalso`, que não abre a saída de áudio).
pub fn usar_o_player(ui: &mut Ui, player: PlayerAudio) {
    ui.extension::<AudiosDoApp>().player = Some(player);
}

/// Um áudio da bolha, com o que o clique precisa (a linha passa a outra mensagem).
#[derive(Debug, Clone, PartialEq)]
pub struct AudioDaBolha {
    pub chave: String,
    pub conversa_id: i64,
    pub mensagem_id: i64,
    /// O identificador do anexo, ou o caminho do arquivo da minha ainda saindo (`local:`).
    pub conteudo: String,
    pub extensao: String,
    /// O áudio de outra pessoa ainda não ouvido: o botão verde, e o *play* o marca.
    pub nao_ouvido: bool,
    /// O nome do arquivo de áudio (o "Áudio" sem nome); a gravação não tem.
    pub nome: Option<String>,
    /// A gravada no envio (doc 01 §8; FC-421): o total antes de tocar.
    pub duracao: Option<f64>,
}

impl AudioDaBolha {
    pub fn de(mensagem: &Mensagem, conteudo: &Conteudo, minha: bool) -> Self {
        let nome = (conteudo.tipo == TipoConteudo::Audio).then(|| {
            let nome = conteudo.nome.trim();
            if nome.is_empty() {
                aylis::tr("Áudio")
            } else {
                nome.to_owned()
            }
        });
        Self {
            chave: chave_do_audio(mensagem.conversa_id, mensagem.id, conteudo.ordem),
            conversa_id: mensagem.conversa_id,
            mensagem_id: mensagem.id,
            conteudo: conteudo.conteudo.clone(),
            extensao: conteudo.extensao.clone(),
            nao_ouvido: !minha && !mensagem.reproduzida,
            nome,
            duracao: conteudo.duracao.filter(|d| d.is_finite() && *d > 0.0),
        }
    }
}

/// O que a bolha mostra de um áudio agora.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SituacaoDoAudio {
    /// Baixando ou abrindo: a roda no lugar do botão.
    pub carregando: bool,
    pub tocando: bool,
    /// A posição do que está no player, tocando ou parado no meio (`None`: fora do player, ou no
    /// começo).
    pub posicao: Option<f64>,
    /// A do servidor, a que o player achou, ou nenhuma.
    pub duracao: Option<f64>,
}

/// A situação de `audio` com o player em `estado`, o download `baixando` e as `duracoes` achadas.
pub fn situacao_do_audio(
    audio: &AudioDaBolha,
    estado: &EstadoAudio,
    baixando: Option<&str>,
    achada: Option<f64>,
) -> SituacaoDoAudio {
    let no_player = estado.chave.as_deref() == Some(audio.chave.as_str());
    let achada = no_player.then_some(estado.duracao).flatten().or(achada);
    SituacaoDoAudio {
        carregando: baixando == Some(audio.chave.as_str()) || (no_player && estado.abrindo),
        tocando: no_player && estado.tocando,
        posicao: (no_player && (estado.tocando || estado.posicao > 0.0)).then_some(estado.posicao),
        duracao: audio.duracao.or(achada),
    }
}

/// Só de áudio (o `somenteAudio` do web): a bolha não leva o texto nem a hora dela.
pub fn so_de_audio(mensagem: &Mensagem) -> bool {
    !mensagem.conteudos.is_empty() && mensagem.conteudos.iter().all(|c| c.tipo.eh_audio())
}

/// A `mensagem` com os outros conteúdos, sem os áudios (que vão no player): o que sobra para o
/// texto e para as imagens e os arquivos da bolha (4.7, 4.10).
pub fn sem_os_audios(mensagem: &Mensagem) -> Mensagem {
    let mut sem = mensagem.clone();
    sem.conteudos.retain(|c| !c.tipo.eh_audio());
    sem
}

/// As partes do texto da bolha que também tem áudio: as dos outros conteúdos.
pub fn partes_sem_os_audios(mensagem: &Mensagem) -> Vec<ParteDaBolha> {
    super::partes_da_bolha(&sem_os_audios(mensagem))
}

/// As peças de um áudio na bolha (as de uma cópia do modelo).
#[derive(Clone, Copy)]
struct PecasDoAudio {
    audio: Layout,
    nome: Label,
    botao: Button,
    carregando: ActivityIndicator,
    onda: Waveform,
    hora: Label,
    tempo: Label,
    /// O botão da velocidade (9.8).
    velocidade: Button,
}

impl PecasDoAudio {
    fn da_copia(ui: &Ui, c: &FrmChatComponents, minha: bool, copia: ComponentId) -> Option<Self> {
        let (modelo, pecas) = if minha {
            (
                c.lytAudioPropria.id,
                [
                    c.lblNomeAudioPropria.id,
                    c.btnTocarPropria.id,
                    c.actBaixandoAudioPropria.id,
                    c.wavAudioPropria.id,
                    c.lblHoraAudioPropria.id,
                    c.lblTempoAudioPropria.id,
                    c.btnVelocidadePropria.id,
                ],
            )
        } else {
            (
                c.lytAudioOutro.id,
                [
                    c.lblNomeAudioOutro.id,
                    c.btnTocarOutro.id,
                    c.actBaixandoAudioOutro.id,
                    c.wavAudioOutro.id,
                    c.lblHoraAudioOutro.id,
                    c.lblTempoAudioOutro.id,
                    c.btnVelocidadeOutro.id,
                ],
            )
        };
        let [nome, botao, carregando, onda, hora, tempo, velocidade] =
            pecas.map(|peca| peca_da_copia(ui, modelo, peca, copia));
        Some(Self {
            audio: Layout { id: copia },
            nome: Label { id: nome? },
            botao: Button { id: botao? },
            carregando: ActivityIndicator { id: carregando? },
            onda: Waveform { id: onda? },
            hora: Label { id: hora? },
            tempo: Label { id: tempo? },
            velocidade: Button { id: velocidade? },
        })
    }
}

/// O lugar dos áudios e o modelo deles na linha do item `indice`, do lado da bolha.
fn lugar_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Option<(ComponentId, ComponentId)> {
    let lista = c.lstMensagens.id;
    let (lugar, modelo) = if minha {
        (c.lytAudiosPropria.id, c.lytAudioPropria.id)
    } else {
        (c.lytAudiosOutro.id, c.lytAudioOutro.id)
    };
    Some((
        VirtualList::part(ui, lista, indice, lugar)?,
        VirtualList::part(ui, lista, indice, modelo)?,
    ))
}

/// Os áudios da `mensagem` na linha do item `indice` (o `on_bind`), em cima, na bolha do lado,
/// cada um com o player e a `hora`, na largura do player até `cabe`. Devolve a largura deles (zero
/// sem áudio: o lugar fica escondido).
pub(crate) fn preencher(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    minha: bool,
    hora: &str,
    cabe: f32,
) -> f32 {
    let Some((lugar, modelo)) = lugar_na_linha(ui, c, indice, minha) else {
        return 0.0;
    };
    let audios = audios_da(mensagem);
    Layout { id: lugar }.set_visible(ui, !audios.is_empty());
    let copias = copias_das_respostas(ui, lugar, modelo, audios.len());
    if audios.is_empty() {
        return 0.0;
    }
    let largura = LARGURA_DO_AUDIO.min(cabe).max(1.0);
    let form = c.form.id;
    for (copia, conteudo) in copias.into_iter().zip(audios) {
        let Some(p) = PecasDoAudio::da_copia(ui, c, minha, copia) else {
            continue;
        };
        let audio = AudioDaBolha::de(mensagem, conteudo, minha);
        p.audio.set_width(ui, f64::from(largura));
        p.nome.set_text(ui, audio.nome.clone().unwrap_or_default());
        p.hora.set_text(ui, hora);
        // A onda gravada no envio (4.19) é a barra; sem ela, a barra fina com o polegar (o modelo
        // traz uma onda de exemplo, que sai).
        let alturas = alturas_da_onda(conteudo.intensidade.as_deref());
        p.onda.set_seek_bar(ui, alturas.is_empty());
        if let Some(onda) = ui.get_mut::<aylis::controls::Waveform>(p.onda.id) {
            onda.set_peaks(alturas);
        }
        mostrar_a_situacao(ui, &p, &audio);
        // A transcrição embaixo (4.13).
        super::transcricao::preencher(ui, c, minha, copia, conteudo);
        // Os cliques trocam a cada preenchimento (a linha passa a outra mensagem).
        let chave = audio.chave.clone();
        ui.on(p.onda.id, "on_seek", move |ui, onda, args| {
            buscar(ui, form, onda, &chave, args)
        });
        ui.on(p.botao.id, "on_click", move |ui, _, _| alternar(ui, form, &audio));
        ui.on(p.velocidade.id, "on_click", move |ui, _, _| {
            trocar_a_velocidade(ui, form)
        });
    }
    largura
}

/// O botão, a roda, a barra e o tempo de `audio`, com o que o player diz agora.
fn mostrar_a_situacao(ui: &mut Ui, p: &PecasDoAudio, audio: &AudioDaBolha) {
    let s = {
        let guardado = ui.extension::<AudiosDoApp>();
        let estado = guardado.player.as_ref().map(PlayerAudio::estado).unwrap_or_default();
        let achada = guardado.duracoes.get(&audio.chave).copied();
        situacao_do_audio(audio, &estado, guardado.baixando.as_deref(), achada)
    };
    p.botao.set_visible(ui, !s.carregando);
    p.carregando.set_visible(ui, s.carregando);
    p.carregando.set_active(ui, s.carregando);
    p.botao.set_icon(ui, if s.tocando { "pause" } else { "play" });
    p.botao.set_hint(
        ui,
        if s.tocando {
            aylis::tr("Pausar")
        } else {
            aylis::tr("Ouvir")
        },
    );
    p.botao.set_style(
        ui,
        if audio.nao_ouvido {
            ButtonStyle::TocarAudioNaoOuvido
        } else {
            ButtonStyle::TocarAudio
        },
    );
    p.onda.set_duration(ui, s.duracao.unwrap_or(0.0));
    p.onda.set_position(ui, s.posicao.unwrap_or(0.0));
    p.onda.set_paused(ui, !s.tocando);
    p.tempo.set_text(ui, texto_do_tempo_do_audio(s.posicao, s.duracao));
    // A mesma velocidade em todos os áudios (9.8).
    p.velocidade.set_text(ui, rotulo_da_velocidade(velocidade(ui)));
}

/// O form do chat acaba de ser criado: o `tmrAudio` acompanha o player.
pub(crate) fn ligar(ui: &mut Ui, c: &FrmChatComponents) {
    let form = c.form.id;
    ui.on(c.tmrAudio.id, "on_timer", move |ui, _, _| tique(ui, form));
}

/// O tique do `tmrAudio`: o que o player avisou (o áudio que não abriu, o que terminou) e os
/// áudios à vista.
fn tique(ui: &mut Ui, form: ComponentId) {
    let Some(player) = ui.extension::<AudiosDoApp>().player.clone() else {
        return;
    };
    let Some(conversa_id) = conversa_do_chat(ui, form) else {
        return;
    };
    let prefixo = format!("{conversa_id}:");
    for aviso in player.avisos() {
        match aviso {
            AvisoDoPlayer::Falhou(chave) if chave.starts_with(&prefixo) => {
                mostrar_o_erro(ui, form, &aylis::tr("Não foi possível tocar este áudio."));
            }
            AvisoDoPlayer::Terminou(chave) if chave.starts_with(&prefixo) => tocar_o_proximo(ui, form, &chave),
            AvisoDoPlayer::Falhou(_) | AvisoDoPlayer::Terminou(_) => {}
        }
    }
    atualizar(ui, form);
}

/// O áudio `chave` tocou até o fim: o próximo da sequência toca (4.20; o [`proximo_audio`]), pelo
/// mesmo caminho do clique. O aviso chega no tique, até 200 ms depois do fim: se nesse meio tempo a
/// pessoa pediu outro áudio (baixando, abrindo ou pausado nele), tocou o mesmo de novo ou o player
/// parou (a conversa fechou, o pedido falhou), a sequência não passa na frente.
fn tocar_o_proximo(ui: &mut Ui, form: ComponentId, chave: &str) {
    let ocupado = {
        let guardado = ui.extension::<AudiosDoApp>();
        let estado = guardado.player.as_ref().map(PlayerAudio::estado).unwrap_or_default();
        guardado.baixando.is_some() || estado.tocando || estado.chave.as_deref() != Some(chave)
    };
    if ocupado {
        return;
    }
    let Some((_, mensagem_id, ordem)) = partes_da_chave(chave) else {
        return;
    };
    let Some((lista, eu)) = ui
        .form_instance::<FrmChat>(form)
        .map(|frm| (Arc::clone(&frm.data.mensagens), frm.data.eu))
    else {
        return;
    };
    let Some((mensagem, conteudo)) = proximo_audio(&lista, mensagem_id, ordem) else {
        return;
    };
    let audio = AudioDaBolha::de(mensagem, conteudo, mensagem.remetente_id == eu);
    alternar(ui, form, &audio);
}

/// A conversa do chat `form`.
fn conversa_do_chat(ui: &Ui, form: ComponentId) -> Option<i64> {
    let frm = ui.form_instance::<FrmChat>(form)?;
    frm.data.tela.as_ref().map(|t| t.vm.conversa_id())
}

/// O player mudou: os áudios das linhas à vista mostram o que ele diz, a duração que ele achou fica
/// guardada, e o `tmrAudio` fica ligado enquanto há o que acompanhar (tocando, abrindo ou
/// baixando; o aviso do fim e o da falha chegam no tique seguinte, que o desliga).
pub(crate) fn atualizar(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let Some((lista, eu)) = ui
        .form_instance::<FrmChat>(form)
        .map(|frm| (Arc::clone(&frm.data.mensagens), frm.data.eu))
    else {
        return;
    };
    let estado = {
        let guardado = ui.extension::<AudiosDoApp>();
        let estado = guardado.player.as_ref().map(PlayerAudio::estado).unwrap_or_default();
        if let (Some(chave), Some(duracao)) = (&estado.chave, estado.duracao) {
            guardado.duracoes.insert(chave.clone(), duracao);
        }
        estado
    };
    for indice in VirtualList::visible(ui, c.lstMensagens.id) {
        let Some(mensagem) = lista.get(indice) else {
            continue;
        };
        let minha = mensagem.remetente_id == eu;
        let audios = audios_da(mensagem);
        if audios.is_empty() {
            continue;
        }
        let Some((lugar, modelo)) = lugar_na_linha(ui, &c, indice, minha) else {
            continue;
        };
        let copias: Vec<ComponentId> = ui.children(lugar).iter().copied().filter(|&f| f != modelo).collect();
        for (copia, conteudo) in copias.into_iter().zip(audios) {
            if let Some(p) = PecasDoAudio::da_copia(ui, &c, minha, copia) {
                mostrar_a_situacao(ui, &p, &AudioDaBolha::de(mensagem, conteudo, minha));
            }
        }
    }
    let baixando = ui.extension::<AudiosDoApp>().baixando.is_some();
    c.tmrAudio.set_enabled(ui, baixando || estado.tocando || estado.abrindo);
    ui.invalidate();
}

/// O clique no botão de `audio`: pausa ou continua o que está no player; outro áudio baixa (se
/// preciso) e toca no lugar.
fn alternar(ui: &mut Ui, form: ComponentId, audio: &AudioDaBolha) {
    // Um som por vez: o vídeo tocando na bolha pausa (ANX-05).
    super::video::pausar_na_bolha(ui);
    let player = player(ui);
    let estado = player.estado();
    if estado.chave.as_deref() == Some(audio.chave.as_str()) {
        if estado.tocando {
            player.pausar();
        } else if !estado.abrindo {
            player.continuar();
        }
        atualizar(ui, form);
        return;
    }
    if ui.extension::<AudiosDoApp>().baixando.as_deref() == Some(audio.chave.as_str()) {
        return;
    }
    if let Some(caminho) = arquivo_local(audio) {
        ui.extension::<AudiosDoApp>().baixando = None;
        player.tocar(&audio.chave, caminho, &audio.extensao);
        atualizar(ui, form);
        return;
    }
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    ui.extension::<AudiosDoApp>().baixando = Some(audio.chave.clone());
    atualizar(ui, form);
    let poster = ui.poster();
    let audio = audio.clone();
    let leitura = nucleo.clone();
    nucleo.rt().spawn(async move {
        let baixado = leitura.downloads().baixar(&audio.conteudo).await;
        let erro = baixado.as_ref().err().and_then(|e| texto_do_download(e, &leitura));
        let arquivo = baixado.ok();
        poster.post_to(form, move |ui| baixou(ui, form, &audio, arquivo, erro));
    });
}

/// O arquivo do computador que o `audio` toca sem baixar: só o da minha ainda saindo, com o id
/// local, negativo (o arquivo escolhido; K `conteudo.local`). O `local:` que veio do servidor nunca
/// vira caminho, a mesma regra do [`origem_do_conteudo`](super::midia::origem_do_conteudo) das
/// imagens e dos arquivos: um caminho de rede (`\\máquina\…`) faria o Windows mandar o login da
/// pessoa a outra máquina. Ele vai ao download, que recusa o identificador sem pedir nada.
fn arquivo_local(audio: &AudioDaBolha) -> Option<&Path> {
    audio
        .conteudo
        .strip_prefix(PREFIXO_LOCAL)
        .filter(|caminho| audio.mensagem_id < 0 && !caminho.is_empty())
        .map(Path::new)
}

/// O download de `audio` terminou: toca, se ainda é o último pedido, e marca o de outra pessoa
/// como ouvido; senão, o erro na faixa do chat.
fn baixou(ui: &mut Ui, form: ComponentId, audio: &AudioDaBolha, arquivo: Option<PathBuf>, erro: Option<String>) {
    let guardado = ui.extension::<AudiosDoApp>();
    if guardado.baixando.as_deref() != Some(audio.chave.as_str()) {
        // Outro áudio foi pedido no meio (ou a conversa fechou): só toca o último.
        return;
    }
    guardado.baixando = None;
    if let Some(arquivo) = arquivo {
        player(ui).tocar(&audio.chave, &arquivo, &audio.extensao);
        if audio.nao_ouvido {
            marcar_ouvido(ui, audio);
        }
    } else if let Some(erro) = erro {
        mostrar_o_erro(ui, form, &erro);
    }
    atualizar(ui, form);
}

/// O texto do download que falhou (o cancelado, pelo "Limpar cache" ou o fim da sessão, não tem).
fn texto_do_download(erro: &ErroDownload, nucleo: &Nucleo) -> Option<String> {
    tracing::warn!(erro = %erro.para_registro(), "o áudio não baixou");
    match erro {
        ErroDownload::Cancelado => None,
        ErroDownload::Url(erro) | ErroDownload::Baixar(erro) => Some(crate::mensagens::erro_api(
            erro,
            &crate::telas::login::nome_do_servidor(nucleo),
        )),
        ErroDownload::IdentificadorInvalido
        | ErroDownload::Corrompido
        | ErroDownload::Disco(_)
        | ErroDownload::SemCache => Some(aylis::tr("Não foi possível tocar este áudio.")),
    }
}

/// O primeiro *play* do áudio de outra pessoa: ouvido (o banco na hora; o `POST`, uma vez).
fn marcar_ouvido(ui: &Ui, audio: &AudioDaBolha) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(mensagens) = nucleo.mensagens().cloned() else {
        return;
    };
    let (conversa_id, mensagem_id) = (audio.conversa_id, audio.mensagem_id);
    nucleo.rt().spawn(async move {
        mensagens.marcar_reproduzida(conversa_id, mensagem_id).await;
    });
}

/// A barra de `chave` foi clicada ou arrastada (`on_seek`, em segundos): só o áudio que está no
/// player busca (K `buscarAudio`); a barra de outro volta ao começo.
fn buscar(ui: &mut Ui, form: ComponentId, onda: ComponentId, chave: &str, args: &EventArgs) {
    let segundos = match args {
        EventArgs::Value(PropValue::Float(s)) => *s,
        EventArgs::Value(PropValue::Int(s)) => *s as f64,
        _ => return,
    };
    let player = player(ui);
    if player.estado().chave.as_deref() == Some(chave) {
        player.buscar(segundos);
        atualizar(ui, form);
    } else {
        Waveform { id: onda }.set_position(ui, 0.0);
    }
}

fn mostrar_o_erro(ui: &mut Ui, form: ComponentId, texto: &str) {
    if let Some(c) = FrmChat::components_of(ui, form) {
        faixa::mostrar_erro(ui, c.bnrAvisoChat, texto);
    }
}

/// O chat da conversa `conversa_id` vai fechar (ANX-10; K `onCleared`): o áudio dela para, e o
/// download pedido não toca.
pub(crate) fn parar_se_for_da_conversa(ui: &mut Ui, conversa_id: i64) {
    let prefixo = format!("{conversa_id}:");
    let guardado = ui.extension::<AudiosDoApp>();
    guardado.baixando = None;
    guardado.duracoes.clear();
    if let Some(player) = &guardado.player
        && player.estado().chave.is_some_and(|c| c.starts_with(&prefixo))
    {
        player.parar();
        // Os avisos da conversa que fechou não valem para a próxima.
        player.avisos();
    }
}

/// Para o áudio que estiver tocando, de qualquer conversa: a chamada que começa (a Etapa 6 chama;
/// K `ControleDeChamada`).
pub fn parar(ui: &mut Ui) {
    let guardado = ui.extension::<AudiosDoApp>();
    guardado.baixando = None;
    if let Some(player) = &guardado.player {
        player.parar();
    }
    // Os botões de todos os chats abertos, os das janelas separadas também (9.6).
    for (c, _) in super::ligacao::todos(ui) {
        atualizar(ui, c.form.id);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn audio(mensagem_id: i64, conteudo: &str) -> AudioDaBolha {
        AudioDaBolha {
            chave: chave_do_audio(42, mensagem_id, 1),
            conversa_id: 42,
            mensagem_id,
            conteudo: conteudo.to_owned(),
            extensao: "webm".to_owned(),
            nao_ouvido: false,
            nome: None,
            duracao: None,
        }
    }

    #[test]
    fn so_a_minha_ainda_saindo_toca_um_arquivo_do_computador() {
        let minha = audio(-3, "local:C:/Users/ana/audio.webm");
        assert_eq!(arquivo_local(&minha), Some(Path::new("C:/Users/ana/audio.webm")));
        // O `local:` que veio do servidor (o id dele, positivo) não vira caminho, nem o de rede.
        assert_eq!(arquivo_local(&audio(5, "local:C:/Users/ana/audio.webm")), None);
        assert_eq!(arquivo_local(&audio(5, "local://maquina/c$/audio.webm")), None);
        assert_eq!(arquivo_local(&audio(0, "local:C:/audio.webm")), None);
        // O vazio e o identificador do servidor também não.
        assert_eq!(arquivo_local(&audio(-3, "local:")), None);
        let identificador = "037b83d34b5e23a0331cd070743c8e834eadf81c4d13f56b7fa08b5f41357cba";
        assert_eq!(arquivo_local(&audio(-3, identificador)), None);
    }
}

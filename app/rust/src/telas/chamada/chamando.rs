//! A janela da chamada (o `frmChamando`): nasce quando eu ligo (TODO 6.6, FC-705) e é a da
//! chamada em curso, a que liguei e a que atendi (6.15, FC-714; W `CallWindow.vue`,
//! `CallControlButton.vue`; K `feature/chamada` `TelaChamada.kt`).
//!
//! - **o cabeçalho:** o ponto (amarelo enquanto chama, verde na ativa), "Chamando...", "Em chamada"
//!   ou "Encerrando...", a duração `mm:ss` (só na ativa; `hh:mm:ss` passando de uma hora, como o
//!   web), o selo do tipo ("Áudio"/"Vídeo") e o de quantas pessoas estão nela;
//! - **o meio:** o ícone do tipo, para quem e "Somente Áudio"/"Vídeo + Áudio";
//! - **as pílulas** ([`pilulas`]): microfone, câmera e som **vermelhos quando desligados**; tela,
//!   chat e ponteiro **azuis quando ligados**; e o botão vermelho, "Cancelar" enquanto chama e
//!   "Sair da chamada" depois (o [`super::desligar`]). Sem a mídia local (a `MidiaAusente` do app,
//!   ou quem atendeu só assistindo), o microfone e a câmera ficam vermelhos e, na ativa, viram o
//!   "Ativar microfone"/"Ativar câmera" do Kotlin. A tela (6.31) abre a escolha na chamada de
//!   vídeo ativa e para quando compartilho (travada sem a captura no app; o "Vendo sua tela:" no
//!   meio da janela); o chat (6.21) e o ponteiro (6.27) ficam à mostra na ativa, mas travados, até
//!   os itens deles;
//! - **o teclado:** o Tab passa pelas pílulas e pelo botão vermelho (o `tab_order` do form); o
//!   Enter e o Espaço apertam. Os atalhos da janela ([`AtalhoDaChamada`]): Ctrl+Shift+O, a câmera,
//!   e Ctrl+Shift+H, sair; o Ctrl+Shift+M do mudo vale de qualquer janela (8.10, o `appAtalhos`);
//! - **o Narrador:** cada pílula tem o nome com o estado ("Microfone desligado"), no
//!   `accessible_name`: o `Button` do Aylis só diz "alternar" ao Narrador quando está marcado
//!   (IR-140), e a cor sozinha não diz nada a quem não vê.
//!
//! Abre quando a fase passa a `Chamando`, `Conectando` ou `Ativa` e **fecha** no `Inativo` (o
//! `ui.free` direto, sem o `close`, que traria a principal para a frente: IR-74). O `Encerrando` só
//! muda os textos da que já está aberta: recusar uma recebida não a abre. Ela não tem dona
//! (`show_owned` com `None`): tem o botão próprio na barra de tarefas e aparece com a principal
//! minimizada ou só na bandeja.
//!
//! **A janela flutuante (6.17, FC-717; doc 03 §7.6):** sem a barra de título do sistema (o
//! `border_style` `custom`, que deixa as bordas para redimensionar), 420×350 no canto superior
//! direito da área útil (`top_right`), no mínimo 320×240, e por cima das outras (`topmost`, que o
//! alfinete do cabeçalho tira e põe). Arrasta pelo cabeçalho ([`no_cabecalho`]; o duplo clique
//! expande); os botões dele minimizam, expandem e fixam. Estreita (menos de 400), o selo das
//! pessoas some (a vista `estreita` do form). Nada disso desliga: o Alt+F4 também só minimiza. A
//! faixa "Voltar para a chamada" da principal é a [`super::faixa`].
//!
//! **A bandeja e a miniatura (6.12, FC-711)** chamam os mesmos comandos:
//! - **a bandeja:** enquanto a janela está aberta, o item dela ("Cancelar a chamada" ou "Sair da
//!   chamada") e a divisória vão para o alto do menu da bandeja da principal. O `principal.json` não
//!   muda, e os dois saem com a janela. O clique é ligado aqui (`ui.on`): o handler do JSON
//!   procuraria a instância pelo form de agora, a principal (como na IR-73);
//! - **a miniatura:** o `tskChamando` da janela, com o `on_button` no [`na_miniatura`] (o
//!   microfone, a câmera e sair). Os botões, com os ícones do catálogo do app, são postos pelo
//!   [`super::miniatura`] (o contorno da IR-80, que no Aylis só lê o ícone de um arquivo no disco).
//!
//! O `chamando.mp3` em laço é do gerenciador (o toque segue o estado, 6.7), não desta janela.

use aylis::core::WindowCommand;
use aylis::prelude::*;
use conversa_chamada::{EstadoChamada, FaseChamada, MidiaLocal};
use conversa_modelo::atalhos::AtalhoDaChamada;
use conversa_modelo::chamada::{StatusParticipante, TipoChamada};
use time::OffsetDateTime;

use super::{gerenciador, icone_do_tipo, texto_do_tipo};
use crate::generated::{Button, ButtonStyle, FrmChamando, FrmChamandoComponents, FrmPrincipal, PanelStyle};

/// A janela aberta e os itens dela no menu da bandeja, no `Ui`.
#[derive(Default)]
struct Chamando {
    aberta: Option<ComponentId>,
    /// O item do botão vermelho e a divisória, no menu da bandeja da principal (fora do form).
    na_bandeja: Vec<ComponentId>,
}

/// A janela aberta agora (para os testes e a 6.13).
pub fn aberta(ui: &Ui) -> Option<ComponentId> {
    ui.extension_ref::<Chamando>()?.aberta
}

/// O estado do gerenciador mudou (pela ponte da janela principal).
pub fn ao_mudar(ui: &mut Ui, estado: &EstadoChamada) {
    let abrir = matches!(
        estado.fase,
        FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
    );
    let manter = abrir || estado.fase == FaseChamada::Encerrando;
    match aberta(ui) {
        Some(form) if manter => preencher(ui, form, estado),
        Some(_) => fechar(ui),
        None if abrir => abrir_a_janela(ui, estado),
        None => {}
    }
}

fn abrir_a_janela(ui: &mut Ui, estado: &EstadoChamada) {
    let form = match ui.create_form_instance("frmChamando") {
        Ok(form) => form,
        Err(erro) => {
            tracing::warn!(chamada = estado.chamada_id, %erro, "a janela da chamada não abriu");
            return;
        }
    };
    preencher(ui, form, estado);
    if let Err(erro) = ui.show_owned(form, None) {
        tracing::warn!(chamada = estado.chamada_id, %erro, "a janela da chamada não apareceu");
        ui.free(form);
        return;
    }
    ui.extension::<Chamando>().aberta = Some(form);
    por_na_bandeja(ui, form);
    // A grade já enquanto toca (CHA-12): arrumada a janela, as linhas pela área de verdade (antes
    // de aparecer, a área dos quadros ainda não tem medida).
    ui.update_layout();
    preencher(ui, form, estado);
    tracing::info!(chamada = estado.chamada_id, fase = ?estado.fase, "a janela da chamada abriu");
}

/// O item do botão vermelho e a divisória vão para o alto do menu da bandeja da principal.
fn por_na_bandeja(ui: &mut Ui, form: ComponentId) {
    let (Some(c), Some(p)) = (FrmChamando::components_of(ui, form), FrmPrincipal::components(ui)) else {
        return;
    };
    let itens = [c.mniDesligarNaBandeja.id, c.mniSeparadorDaChamada.id];
    for (posicao, item) in itens.into_iter().enumerate() {
        let movido = ui
            .set_parent(item, Some(p.pmnBandeja.id))
            .and_then(|()| ui.set_child_index(item, posicao));
        if let Err(erro) = movido {
            tracing::warn!(%erro, "o item da chamada não foi para a bandeja");
            return;
        }
        ui.extension::<Chamando>().na_bandeja.push(item);
    }
    ui.on(c.mniDesligarNaBandeja.id, "on_click", |ui, _, _| super::desligar(ui));
}

/// Eu, pelo núcleo (sem o núcleo, ninguém).
fn eu(ui: &Ui) -> Option<i64> {
    crate::telas::nucleo(ui).and_then(|nucleo| *nucleo.usuario().borrow())
}

/// Os textos, o cabeçalho, as pílulas e o botão vermelho da fase de agora.
fn preencher(ui: &mut Ui, form: ComponentId, estado: &EstadoChamada) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    let eu = eu(ui);
    // O cabeçalho.
    let ativa = estado.fase == FaseChamada::Ativa;
    c.pnlPontoDaFase.set_style(
        ui,
        if ativa {
            PanelStyle::PontoEmChamada
        } else {
            PanelStyle::PontoChamando
        },
    );
    c.lblEstadoChamando.set_text(ui, texto_da_fase(estado.fase));
    c.lblSeloDoTipo.set_text(ui, texto_do_selo_do_tipo(estado.tipo));
    c.lblPessoasChamada
        .set_text(ui, texto_das_pessoas(pessoas_na_chamada(estado)));
    let duracao = estado.ativa_desde.filter(|_| ativa);
    c.lblDuracaoChamada.set_visible(ui, duracao.is_some());
    c.tmrDuracaoChamada.set_enabled(ui, duracao.is_some());
    if let Some(desde) = duracao {
        c.lblDuracaoChamada
            .set_text(ui, texto_da_duracao(segundos_desde(desde, super::agora(ui))));
    }
    // O meio. Os nomes compridos são cortados com as reticências: a dica mostra todos.
    c.icoTipoChamando.set_icon(ui, icone_do_tipo(estado.tipo));
    let para_quem = texto_de_para_quem(estado, eu);
    c.lblParaQuem.set_hint(ui, para_quem.clone());
    c.lblParaQuem.set_text(ui, para_quem);
    c.lblTipoChamando.set_text(ui, texto_do_tipo(estado.tipo));
    // As pílulas. Sem a captura no app (a `CapturaAusente`, até a mídia ligar), a tela só para.
    let mut p = pilulas(estado, eu);
    let compartilhando = eu.is_some_and(|eu| estado.telas.contains(&eu));
    if !compartilhando && !super::pode_compartilhar_tela(ui) {
        p.tela.ativa = false;
    }
    // O "Ativar vídeo" da chamada de áudio (6.18, CHA-16) só para quem pode ligar o vídeo (o
    // `auth.pode(ChamadaVideo)` do web; o servidor confere de novo: 403).
    if estado.tipo == TipoChamada::Audio && !pode_ligar_o_video(ui) {
        p.camera.visivel = false;
    }
    c.btnTela.set_hint(
        ui,
        if compartilhando {
            aylis::tr("Parar de compartilhar a tela")
        } else {
            aylis::tr("Compartilhar tela")
        },
    );
    // O indicador permanente e o "Vendo sua tela:" (6.31; o `espectadoresTela` do web).
    let vendo = texto_de_vendo_sua_tela(estado, eu);
    c.lblVendoSuaTela.set_visible(ui, vendo.is_some());
    c.lblVendoSuaTela.set_text(ui, vendo.unwrap_or_default());
    for (botao, pilula) in [
        (c.btnMicrofone, &p.microfone),
        (c.btnCamera, &p.camera),
        (c.btnSom, &p.som),
        (c.btnTela, &p.tela),
        (c.btnChatDaChamada, &p.chat),
        (c.btnPonteiro, &p.ponteiro),
    ] {
        mostrar_a_pilula(ui, botao, pilula);
    }
    // O aviso do microfone (registro `2026-11-28-62`): a regra é do gerenciador; aqui, só o texto.
    let aviso = aviso_do_microfone(estado);
    c.pnlAvisoDoMicrofone.set_visible(ui, aviso.is_some());
    if let Some(aviso) = aviso {
        c.lblAvisoDoMicrofone.set_text(ui, aviso);
    }
    // O chat (6.21): à mostra e ativa na ativa, azul com o painel aberto (o `super::chat`).
    super::chat::acertar_a_pilula(ui, &c, estado.fase);
    // O botão vermelho e o mesmo comando no menu da bandeja (mesmo fora do form, o id é o mesmo).
    let pode = estado.fase != FaseChamada::Encerrando;
    let acao = texto_do_botao(estado.fase);
    c.btnDesligar.set_accessible_name(ui, acao.clone());
    c.btnDesligar
        .set_hint(ui, aylis::tr_with("{0} (Ctrl+Shift+H)", &[&acao]));
    c.btnDesligar.set_enabled(ui, pode);
    c.mniDesligarNaBandeja.set_text(ui, texto_na_bandeja(estado.fase));
    c.mniDesligarNaBandeja.set_enabled(ui, pode);
    // Os botões da miniatura da barra de tarefas (6.17, CHA-13; o contorno da IR-80).
    super::miniatura::aplicar(ui, form, estado);
    // Os quadros, os modos, o pedido de vídeo e o "Adicionar usuário" (6.18, 6.19, 6.28).
    super::quadros::preencher(ui, form, estado);
}

/// O título do aviso do microfone na janela (registro `2026-11-28-62`), pelo estado que o
/// gerenciador decide: "Não foi possível usar o microfone" quando ele não abriu; "Seu microfone
/// não está captando som" com ele ligado e sem som há 5 s (o mudo de propósito nunca avisa). A
/// dica embaixo é a mesma nos dois. `None`: sem aviso.
pub fn aviso_do_microfone(estado: &EstadoChamada) -> Option<String> {
    if !matches!(estado.fase, FaseChamada::Conectando | FaseChamada::Ativa) {
        return None;
    }
    if estado.microfone_falhou && estado.midia_local == MidiaLocal::Nenhuma {
        return Some(aylis::tr("Não foi possível usar o microfone"));
    }
    (estado.fase == FaseChamada::Ativa
        && estado.microfone_sem_som
        && estado.microfone_ligado
        && estado.midia_local != MidiaLocal::Nenhuma)
        .then(|| aylis::tr("Seu microfone não está captando som"))
}

/// Posso ligar o vídeo numa chamada de áudio: a permissão `chamada_video` (tudo pode antes de as
/// permissões chegarem, como o web; sem o núcleo, também).
pub(super) fn pode_ligar_o_video(ui: &Ui) -> bool {
    crate::telas::nucleo(ui).is_none_or(|nucleo| {
        nucleo
            .permissoes()
            .de_uso()
            .atual()
            .pode(conversa_modelo::permissoes::codigo::CHAMADA_VIDEO)
    })
}

fn mostrar_a_pilula(ui: &mut Ui, botao: Button, pilula: &Pilula) {
    botao.set_visible(ui, pilula.visivel);
    botao.set_enabled(ui, pilula.ativa);
    botao.set_icon(ui, pilula.icone);
    botao.set_accessible_name(ui, pilula.nome.clone());
    botao.set_style(
        ui,
        match pilula.cor {
            CorDaPilula::Neutra => ButtonStyle::Pilula,
            CorDaPilula::Vermelha => ButtonStyle::PilulaDesligada,
            CorDaPilula::Azul => ButtonStyle::PilulaLigada,
        },
    );
}

/// A cor de uma pílula: os liga/desliga de mídia ficam vermelhos desligados; os de destaque
/// (tela, chat, ponteiro), azuis ligados; o resto, neutro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorDaPilula {
    Neutra,
    Vermelha,
    Azul,
}

/// Como uma pílula fica: à mostra, ativa (pode apertar), a cor, o ícone e o nome para o Narrador
/// (com o estado).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pilula {
    pub visivel: bool,
    pub ativa: bool,
    pub cor: CorDaPilula,
    pub icone: &'static str,
    pub nome: String,
}

/// As seis pílulas da janela da chamada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pilulas {
    pub microfone: Pilula,
    pub camera: Pilula,
    pub som: Pilula,
    pub tela: Pilula,
    pub chat: Pilula,
    pub ponteiro: Pilula,
}

/// Microfone, câmera e som: neutros ligados, vermelhos desligados.
fn de_midia(ligado: bool) -> CorDaPilula {
    if ligado {
        CorDaPilula::Neutra
    } else {
        CorDaPilula::Vermelha
    }
}

/// Tela, chat e ponteiro: azuis ligados, neutros desligados.
fn de_destaque(ligado: bool) -> CorDaPilula {
    if ligado { CorDaPilula::Azul } else { CorDaPilula::Neutra }
}

/// As pílulas pelo estado (a regra, sem a tela): o que aparece, o que pode apertar, a cor e o
/// nome. O chat (6.21) e o ponteiro (6.27) ainda não abrem: começam desligados e travados.
pub fn pilulas(estado: &EstadoChamada, eu: Option<i64>) -> Pilulas {
    let em_curso = matches!(
        estado.fase,
        FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
    );
    let ativa = estado.fase == FaseChamada::Ativa;
    let sem_midia = estado.midia_local == MidiaLocal::Nenhuma;
    // Sem a mídia, o microfone só abre na ativa (o `ativar_transmissao` do gerenciador).
    let microfone_ligado = !sem_midia && estado.microfone_ligado;
    let microfone = Pilula {
        visivel: true,
        ativa: em_curso && (!sem_midia || ativa),
        cor: de_midia(microfone_ligado),
        icone: if microfone_ligado {
            "heroicons:microfone"
        } else {
            "heroicons:microfone-desligado"
        },
        nome: if sem_midia && ativa {
            aylis::tr("Ativar microfone")
        } else if microfone_ligado {
            aylis::tr("Microfone ligado")
        } else {
            aylis::tr("Microfone desligado")
        },
    };
    let com_camera = estado.midia_local == MidiaLocal::AudioVideo;
    let camera_ligada = com_camera && estado.camera_ligada;
    // Na de áudio, a câmera é o "Ativar vídeo" (6.18, CHA-16; o "Vídeo" da `CallBar` do web): só
    // na ativa, travada enquanto liga (a chamada passa a vídeo, para mim e para o servidor).
    let camera = if estado.tipo == TipoChamada::Audio && !com_camera {
        Pilula {
            visivel: ativa,
            ativa: ativa && estado.etapa_video.is_none(),
            cor: CorDaPilula::Neutra,
            icone: "heroicons:video",
            nome: aylis::tr("Ativar vídeo"),
        }
    } else {
        Pilula {
            visivel: estado.tipo == TipoChamada::Video || com_camera,
            ativa: em_curso && (com_camera || (sem_midia && ativa)),
            cor: de_midia(camera_ligada),
            icone: if camera_ligada {
                "heroicons:video"
            } else {
                "heroicons:video-desligado"
            },
            nome: if sem_midia && ativa {
                aylis::tr("Ativar câmera")
            } else if camera_ligada {
                aylis::tr("Câmera ligada")
            } else {
                aylis::tr("Câmera desligada")
            },
        }
    };
    let som = Pilula {
        visivel: true,
        ativa: em_curso,
        cor: de_midia(estado.som_ligado),
        icone: if estado.som_ligado {
            "heroicons:alto-falante"
        } else {
            "heroicons:alto-falante-mudo"
        },
        nome: if estado.som_ligado {
            aylis::tr("Som ligado")
        } else {
            aylis::tr("Som desligado")
        },
    };
    let compartilhando = eu.is_some_and(|eu| estado.telas.contains(&eu));
    // A tela (6.31): na chamada de vídeo ativa, abre a escolha (como o web, só no vídeo);
    // compartilhando (também enquanto chama, a do "Compartilhar tela" do chat), para. Sem a
    // captura no app, o `preencher` a trava.
    let tela = Pilula {
        visivel: ativa || (em_curso && compartilhando),
        ativa: em_curso && (compartilhando || (ativa && estado.tipo == TipoChamada::Video)),
        cor: de_destaque(compartilhando),
        // O web mostra o mesmo ícone compartilhando ou não; a pílula ativa diz o estado.
        icone: "heroicons:tela",
        nome: if compartilhando {
            aylis::tr("Compartilhando a tela")
        } else {
            aylis::tr("Compartilhar tela")
        },
    };
    let chat = Pilula {
        visivel: ativa,
        ativa: false,
        cor: de_destaque(false),
        icone: "heroicons:balao",
        nome: aylis::tr("Chat da chamada"),
    };
    let tela_de_outro = estado.telas.iter().any(|&quem| Some(quem) != eu);
    let ponteiro = Pilula {
        visivel: ativa && tela_de_outro,
        ativa: false,
        cor: de_destaque(false),
        icone: "heroicons:cursor",
        nome: aylis::tr("Apontar na tela compartilhada"),
    };
    Pilulas {
        microfone,
        camera,
        som,
        tela,
        chat,
        ponteiro,
    }
}

/// O indicador de que compartilho a tela (6.31): sem ninguém conectado ainda, "Compartilhando a
/// tela"; com gente na chamada, o "Vendo sua tela:" do web, com ✓ em quem já vê e "(conectando...)"
/// em quem ainda não. `None` sem compartilhar.
pub fn texto_de_vendo_sua_tela(estado: &EstadoChamada, eu: Option<i64>) -> Option<String> {
    let eu = eu?;
    if !estado.telas.contains(&eu) {
        return None;
    }
    let espectadores: Vec<String> = estado
        .dados
        .as_ref()
        .map(|d| d.participantes.as_slice())
        .unwrap_or_default()
        .iter()
        .filter(|p| p.usuario_id != eu && p.status == StatusParticipante::Entrou)
        .map(|p| {
            if estado.vendo_minha_tela.contains(&p.usuario_id) {
                // O ✓ do web, sem texto para traduzir.
                format!("{} ✓", p.nome)
            } else {
                aylis::tr_with("{0} (conectando...)", &[&p.nome])
            }
        })
        .collect();
    if espectadores.is_empty() {
        return Some(aylis::tr("Compartilhando a tela"));
    }
    Some(aylis::tr_with("Vendo sua tela: {0}", &[&espectadores.join(", ")]))
}

/// "Chamando...", "Em chamada" ou "Encerrando..." (os textos do web).
pub fn texto_da_fase(fase: FaseChamada) -> String {
    match fase {
        FaseChamada::Chamando => aylis::tr("Chamando..."),
        FaseChamada::Encerrando => aylis::tr("Encerrando..."),
        _ => aylis::tr("Em chamada"),
    }
}

/// O selo do cabeçalho: "Áudio" ou "Vídeo" (o do web).
pub fn texto_do_selo_do_tipo(tipo: TipoChamada) -> String {
    match tipo {
        TipoChamada::Video => aylis::tr("Vídeo"),
        TipoChamada::Audio => aylis::tr("Áudio"),
    }
}

/// Quantas pessoas estão na chamada: as que "Entrou" nos dados (eu entre elas), e ao menos eu
/// (como o `peers.size + 1` do web).
pub fn pessoas_na_chamada(estado: &EstadoChamada) -> usize {
    estado
        .dados
        .as_ref()
        .map_or(0, |dados| {
            dados
                .participantes
                .iter()
                .filter(|p| p.status == StatusParticipante::Entrou)
                .count()
        })
        .max(1)
}

/// "1 pessoa" ou "N pessoas".
pub fn texto_das_pessoas(pessoas: usize) -> String {
    if pessoas == 1 {
        aylis::tr("1 pessoa")
    } else {
        aylis::tr_with("{0} pessoas", &[&pessoas.to_string()])
    }
}

/// Os segundos inteiros de `desde` até `agora` (nunca negativo: o relógio que volta não dá
/// duração negativa).
pub fn segundos_desde(desde: OffsetDateTime, agora: OffsetDateTime) -> u64 {
    u64::try_from((agora - desde).whole_seconds()).unwrap_or(0)
}

/// A duração como o web e o Kotlin (`formatarDuracao`): `mm:ss`, e `hh:mm:ss` passando de uma
/// hora.
pub fn texto_da_duracao(segundos: u64) -> String {
    let (h, m, s) = (segundos / 3600, (segundos % 3600) / 60, segundos % 60);
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// O que o botão vermelho faz: "Cancelar" enquanto chama, "Sair da chamada" depois.
pub fn texto_do_botao(fase: FaseChamada) -> String {
    match fase {
        FaseChamada::Chamando => aylis::tr("Cancelar"),
        _ => aylis::tr("Sair da chamada"),
    }
}

/// O item da bandeja, fora da janela: "Cancelar a chamada" enquanto chama, "Sair da chamada" depois.
pub fn texto_na_bandeja(fase: FaseChamada) -> String {
    match fase {
        FaseChamada::Chamando => aylis::tr("Cancelar a chamada"),
        _ => aylis::tr("Sair da chamada"),
    }
}

/// Os outros da chamada (sem `eu`), pelos nomes dos dados, na ordem do servidor. Antes de os
/// dados chegarem, nada.
pub fn texto_de_para_quem(estado: &EstadoChamada, eu: Option<i64>) -> String {
    let Some(dados) = &estado.dados else {
        return String::new();
    };
    let nomes: Vec<&str> = dados
        .participantes
        .iter()
        .filter(|p| Some(p.usuario_id) != eu)
        .map(|p| p.nome.trim())
        .filter(|nome| !nome.is_empty())
        .collect();
    nomes.join(", ")
}

/// O relógio de um segundo da janela (só ligado na ativa): a duração anda.
pub fn ao_passar_um_segundo(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    let desde = gerenciador(ui)
        .map(|g| g.atual())
        .filter(|e| e.fase == FaseChamada::Ativa)
        .and_then(|e| e.ativa_desde);
    if let Some(desde) = desde {
        let texto = texto_da_duracao(segundos_desde(desde, super::agora(ui)));
        c.lblDuracaoChamada.set_text(ui, texto.clone());
        super::faixa::mostrar_a_duracao(ui, Some(texto));
    }
}

/// O microfone: liga e desliga; sem a mídia, na ativa, tenta abrir (o "Ativar microfone").
pub fn alternar_o_microfone(ui: &mut Ui) {
    let Some(g) = gerenciador(ui) else {
        return;
    };
    let atual = g.atual();
    if atual.midia_local == MidiaLocal::Nenhuma {
        if atual.fase == FaseChamada::Ativa {
            g.ativar_transmissao(false);
        }
    } else {
        g.alternar_microfone();
    }
}

/// A câmera: liga e desliga; sem a mídia, na ativa de vídeo, tenta abrir (o "Ativar câmera").
pub fn alternar_a_camera(ui: &mut Ui) {
    let Some(g) = gerenciador(ui) else {
        return;
    };
    let atual = g.atual();
    // Na de áudio, o "Ativar vídeo" (6.18, CHA-16): a câmera abre (só por este clique), a chamada
    // passa a vídeo (`POST /chamada/video`) e os outros recebem o pedido (WS 56).
    if atual.tipo == TipoChamada::Audio && atual.midia_local != MidiaLocal::AudioVideo {
        if atual.fase == FaseChamada::Ativa && pode_ligar_o_video(ui) {
            g.ligar_video();
        }
        return;
    }
    match atual.midia_local {
        MidiaLocal::AudioVideo => g.alternar_camera(),
        MidiaLocal::Nenhuma if atual.fase == FaseChamada::Ativa && atual.tipo == TipoChamada::Video => {
            g.ativar_transmissao(true);
        }
        _ => {}
    }
}

/// O som dos outros.
pub fn alternar_o_som(ui: &mut Ui) {
    if let Some(g) = gerenciador(ui) {
        g.alternar_som();
    }
}

/// A pílula da tela (6.31, CHA-15): compartilhando, para; senão, abre a escolha (só pelo clique:
/// nada é capturado antes de a pessoa escolher).
pub fn alternar_a_tela(ui: &mut Ui) {
    let (Some(g), eu) = (gerenciador(ui), eu(ui)) else {
        return;
    };
    let compartilhando = eu.is_some_and(|eu| g.atual().telas.contains(&eu));
    if compartilhando {
        g.parar_tela();
    } else {
        g.abrir_escolha_de_tela();
    }
}

/// Uma tecla na janela (o `key_preview`: antes do controle com foco). `true`: é um atalho da
/// janela da chamada ([`AtalhoDaChamada`]), e o handler a engole; a ação vai pelo `poster`. A
/// tecla mantida apertada não repete.
pub fn tratar_a_tecla(ui: &mut Ui, tecla: &KeyEvent) -> bool {
    let combinacao = crate::telas::principal::atalhos::combinacao_da_tecla(tecla);
    let Some(atalho) = AtalhoDaChamada::da_combinacao(combinacao) else {
        return false;
    };
    if !tecla.repeat {
        ui.poster().post(move |ui| match atalho {
            AtalhoDaChamada::Camera => alternar_a_camera(ui),
            AtalhoDaChamada::Sair => super::desligar(ui),
        });
    }
    true
}

/// O "Minimizar" do cabeçalho e o Alt+F4 (o `on_close_query` já recusou o fechar): a janela vai
/// para a barra de tarefas, e a chamada continua.
pub fn minimizar(ui: &mut Ui, form: ComponentId) {
    if aberta(ui) == Some(form) {
        ui.window_command(form, WindowCommand::Minimize);
        tracing::info!("a janela da chamada foi para a barra de tarefas: a chamada continua");
    }
}

/// O botão do mouse apertado no cabeçalho (fora dos botões dele): arrasta a janela; o duplo
/// clique expande ou volta, como a barra de título do sistema (o form não tem a dele: o
/// `border_style` `custom` deixa só as bordas para redimensionar).
pub fn no_cabecalho(ui: &mut Ui, form: ComponentId, evento: &PointerEvent) {
    if evento.button != PointerButton::Primary || aberta(ui) != Some(form) {
        return;
    }
    if evento.click_count >= 2 {
        ui.window_command(form, WindowCommand::ToggleMaximize);
    } else {
        ui.window_command(form, WindowCommand::StartDrag);
    }
}

/// O "Expandir" do cabeçalho: a janela ocupa a tela, ou volta ao tamanho de antes.
pub fn expandir(ui: &mut Ui, form: ComponentId) {
    if aberta(ui) == Some(form) {
        ui.window_command(form, WindowCommand::ToggleMaximize);
    }
}

/// A janela mudou de tamanho (expandida ou não): o botão diz o que faz agora.
pub fn ao_redimensionar(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    let (icone, texto) = if ui.is_maximized(form) {
        ("heroicons:recolher", aylis::tr("Restaurar"))
    } else {
        ("heroicons:expandir", aylis::tr("Expandir"))
    };
    c.btnExpandirChamada.set_icon(ui, icone);
    c.btnExpandirChamada.set_hint(ui, texto.clone());
    c.btnExpandirChamada.set_accessible_name(ui, texto);
    // A grade acompanha a largura e a altura (as colunas e as linhas, 6.18) e os modos somem na
    // janela estreita.
    super::quadros::atualizar_a_janela(ui);
}

/// O alfinete do cabeçalho: a janela fica (ou deixa de ficar) por cima das outras. Começa por cima
/// (o `topmost` do form), como a janela flutuante do web.
pub fn alternar_por_cima(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    let por_cima = !c.form.topmost(ui);
    c.form.set_topmost(ui, por_cima);
    let (icone, texto) = if por_cima {
        ("material:keep-fill", aylis::tr("Deixar de manter por cima"))
    } else {
        ("material:keep", aylis::tr("Manter por cima"))
    };
    c.btnFixarChamada.set_icon(ui, icone);
    c.btnFixarChamada.set_hint(ui, texto.clone());
    c.btnFixarChamada.set_accessible_name(ui, texto);
    tracing::info!(por_cima, "a janela da chamada por cima das outras");
}

/// Os botões da miniatura da barra de tarefas (6.17), na ordem: o microfone, a câmera e sair.
pub const MINIATURA_MICROFONE: i64 = 0;
pub const MINIATURA_CAMERA: i64 = 1;
pub const MINIATURA_SAIR: i64 = 2;

/// Um botão da miniatura (o `on_button` do `tskChamando`): os mesmos comandos das pílulas e do
/// botão vermelho. Os botões são postos pelo app (o [`super::miniatura`], o contorno da IR-80), com
/// estes números; o `buttons` do `tskChamando` fica vazio, e o clique chega por ele do mesmo jeito.
pub fn na_miniatura(ui: &mut Ui, indice: i64) {
    match indice {
        MINIATURA_MICROFONE => alternar_o_microfone(ui),
        MINIATURA_CAMERA => alternar_a_camera(ui),
        MINIATURA_SAIR => super::desligar(ui),
        _ => {}
    }
}

/// Os componentes da janela aberta (para os testes).
pub fn componentes(ui: &Ui) -> Option<FrmChamandoComponents> {
    FrmChamando::components_of(ui, aberta(ui)?)
}

/// Solta o form (sem o `close`: a principal fica onde está) e os itens dele que estão na bandeja.
fn fechar(ui: &mut Ui) {
    let Chamando { aberta, na_bandeja } = std::mem::take(ui.extension::<Chamando>());
    let Some(form) = aberta else {
        return;
    };
    // Os botões da miniatura e o gancho da janela saem antes dela (6.17, CHA-13).
    super::miniatura::esquecer(ui, form);
    let mut soltar = na_bandeja;
    soltar.push(form);
    ui.free_many(&soltar);
    tracing::info!("a janela da chamada fechou");
}

#[cfg(test)]
mod testes {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn o_aviso_do_microfone_segue_o_estado_e_o_mudo_nao_avisa() {
        let ativa = em(FaseChamada::Ativa, TipoChamada::Audio, MidiaLocal::Audio);
        assert_eq!(aviso_do_microfone(&ativa), None);
        let sem_som = EstadoChamada {
            microfone_sem_som: true,
            ..ativa.clone()
        };
        assert_eq!(
            aviso_do_microfone(&sem_som).as_deref(),
            Some("Seu microfone não está captando som")
        );
        let mudo = EstadoChamada {
            microfone_ligado: false,
            ..sem_som.clone()
        };
        assert_eq!(aviso_do_microfone(&mudo), None, "mudo de propósito");
        let falhou = EstadoChamada {
            microfone_falhou: true,
            ..em(FaseChamada::Ativa, TipoChamada::Audio, MidiaLocal::Nenhuma)
        };
        assert_eq!(
            aviso_do_microfone(&falhou).as_deref(),
            Some("Não foi possível usar o microfone")
        );
        let encerrando = EstadoChamada {
            fase: FaseChamada::Encerrando,
            ..sem_som
        };
        assert_eq!(aviso_do_microfone(&encerrando), None);
    }

    fn em(fase: FaseChamada, tipo: TipoChamada, midia_local: MidiaLocal) -> EstadoChamada {
        EstadoChamada {
            fase,
            chamada_id: Some(10),
            tipo,
            midia_local,
            microfone_ligado: midia_local != MidiaLocal::Nenhuma,
            camera_ligada: midia_local == MidiaLocal::AudioVideo,
            ..EstadoChamada::default()
        }
    }

    #[test]
    fn a_duracao_e_mm_ss_e_hh_mm_ss_depois_de_uma_hora_como_o_web() {
        // Os do `TelaChamadaTest.kt`.
        assert_eq!(texto_da_duracao(0), "00:00");
        assert_eq!(texto_da_duracao(65), "01:05");
        assert_eq!(texto_da_duracao(3_599), "59:59");
        assert_eq!(texto_da_duracao(3_725), "01:02:05");
        let desde = OffsetDateTime::UNIX_EPOCH;
        assert_eq!(segundos_desde(desde, desde + time::Duration::milliseconds(65_900)), 65);
        assert_eq!(
            segundos_desde(desde + time::Duration::seconds(5), desde),
            0,
            "nunca negativa"
        );
    }

    #[test]
    fn microfone_camera_e_som_ficam_vermelhos_desligados() {
        let mut estado = em(FaseChamada::Ativa, TipoChamada::Video, MidiaLocal::AudioVideo);
        let p = pilulas(&estado, Some(7));
        assert_eq!(
            (p.microfone.cor, p.camera.cor, p.som.cor),
            (CorDaPilula::Neutra, CorDaPilula::Neutra, CorDaPilula::Neutra)
        );
        assert_eq!(p.microfone.nome, "Microfone ligado");
        assert_eq!(p.camera.nome, "Câmera ligada");
        assert_eq!(p.som.nome, "Som ligado");
        assert!(p.microfone.ativa && p.camera.ativa && p.som.ativa);

        estado.microfone_ligado = false;
        estado.camera_ligada = false;
        estado.som_ligado = false;
        let p = pilulas(&estado, Some(7));
        assert_eq!(
            (p.microfone.cor, p.camera.cor, p.som.cor),
            (CorDaPilula::Vermelha, CorDaPilula::Vermelha, CorDaPilula::Vermelha)
        );
        assert_eq!(p.microfone.icone, "heroicons:microfone-desligado");
        assert_eq!(p.camera.icone, "heroicons:video-desligado");
        assert_eq!(p.som.icone, "heroicons:alto-falante-mudo");
        assert_eq!(p.microfone.nome, "Microfone desligado");
        assert_eq!(p.camera.nome, "Câmera desligada");
        assert_eq!(p.som.nome, "Som desligado");
    }

    #[test]
    fn tela_chat_e_ponteiro_ficam_azuis_ligados_e_so_na_ativa() {
        let mut estado = em(FaseChamada::Ativa, TipoChamada::Audio, MidiaLocal::Audio);
        let p = pilulas(&estado, Some(7));
        assert!(p.tela.visivel && p.chat.visivel);
        assert!(!p.ponteiro.visivel, "sem tela de outro, sem ponteiro");
        assert_eq!(
            (p.tela.cor, p.chat.cor, p.ponteiro.cor),
            (CorDaPilula::Neutra, CorDaPilula::Neutra, CorDaPilula::Neutra)
        );
        assert!(
            !p.tela.ativa && !p.chat.ativa && !p.ponteiro.ativa,
            "até a 6.21, 6.27 e 6.30"
        );

        // Eu compartilhando: a tela azul; o Bruno compartilhando: o ponteiro aparece.
        estado.telas = BTreeSet::from([7]);
        let p = pilulas(&estado, Some(7));
        assert_eq!(p.tela.cor, CorDaPilula::Azul);
        assert_eq!(p.tela.nome, "Compartilhando a tela");
        assert_eq!(p.tela.icone, "heroicons:tela");
        assert!(!p.ponteiro.visivel, "a minha tela não tem ponteiro");
        estado.telas = BTreeSet::from([8]);
        let p = pilulas(&estado, Some(7));
        assert_eq!(p.tela.cor, CorDaPilula::Neutra);
        assert!(p.ponteiro.visivel);

        // Chamando, nada disso aparece.
        let p = pilulas(
            &em(FaseChamada::Chamando, TipoChamada::Audio, MidiaLocal::Audio),
            Some(7),
        );
        assert!(!p.tela.visivel && !p.chat.visivel && !p.ponteiro.visivel);
    }

    #[test]
    fn sem_a_midia_o_microfone_fica_vermelho_e_na_ativa_vira_ativar() {
        let chamando = pilulas(
            &em(FaseChamada::Chamando, TipoChamada::Video, MidiaLocal::Nenhuma),
            Some(7),
        );
        assert_eq!(chamando.microfone.cor, CorDaPilula::Vermelha);
        assert!(!chamando.microfone.ativa, "chamando, sem mídia, não há o que ligar");
        assert!(chamando.camera.visivel && !chamando.camera.ativa);
        let ativa = pilulas(
            &em(FaseChamada::Ativa, TipoChamada::Video, MidiaLocal::Nenhuma),
            Some(7),
        );
        assert!(ativa.microfone.ativa && ativa.camera.ativa);
        assert_eq!(ativa.microfone.nome, "Ativar microfone");
        assert_eq!(ativa.camera.nome, "Ativar câmera");
        // Na de áudio só com o áudio, a câmera é o "Ativar vídeo" (6.18, CHA-16), só na ativa.
        let mut audio = em(FaseChamada::Ativa, TipoChamada::Audio, MidiaLocal::Audio);
        let p = pilulas(&audio, Some(7));
        assert!(p.camera.visivel && p.camera.ativa);
        assert_eq!(p.camera.nome, "Ativar vídeo");
        assert_eq!(p.camera.cor, CorDaPilula::Neutra);
        // Ligando o vídeo, travada (contra o clique duplo).
        audio.etapa_video = Some(conversa_chamada::EtapaVideo::Camera);
        assert!(!pilulas(&audio, Some(7)).camera.ativa);
        let chamando = pilulas(
            &em(FaseChamada::Chamando, TipoChamada::Audio, MidiaLocal::Audio),
            Some(7),
        );
        assert!(!chamando.camera.visivel, "chamando, ainda não");
    }

    #[test]
    fn no_encerrando_nada_mais_aperta() {
        let p = pilulas(
            &em(FaseChamada::Encerrando, TipoChamada::Video, MidiaLocal::AudioVideo),
            Some(7),
        );
        assert!(!p.microfone.ativa && !p.camera.ativa && !p.som.ativa);
        assert!(p.microfone.visivel && p.som.visivel);
    }

    #[test]
    fn o_cabecalho_diz_o_tipo_e_quantas_pessoas() {
        assert_eq!(texto_do_selo_do_tipo(TipoChamada::Audio), "Áudio");
        assert_eq!(texto_do_selo_do_tipo(TipoChamada::Video), "Vídeo");
        assert_eq!(texto_das_pessoas(1), "1 pessoa");
        assert_eq!(texto_das_pessoas(3), "3 pessoas");
        assert_eq!(pessoas_na_chamada(&EstadoChamada::default()), 1, "ao menos eu");
        assert_eq!(texto_da_fase(FaseChamada::Conectando), "Em chamada");
    }

    #[test]
    fn a_tela_abre_a_escolha_so_no_video_e_para_tambem_chamando() {
        // Na de vídeo ativa, a pílula da tela aperta (a escolha; o `preencher` ainda a trava sem a
        // captura no app).
        let mut estado = em(FaseChamada::Ativa, TipoChamada::Video, MidiaLocal::AudioVideo);
        let p = pilulas(&estado, Some(7));
        assert!(p.tela.visivel && p.tela.ativa);
        // Chamando já com a tela (CHA-02): a pílula aparece para parar.
        estado.fase = FaseChamada::Chamando;
        assert!(
            !pilulas(&estado, Some(7)).tela.visivel,
            "chamando sem a tela, não aparece"
        );
        estado.telas = BTreeSet::from([7]);
        let p = pilulas(&estado, Some(7));
        assert!(p.tela.visivel && p.tela.ativa);
        assert_eq!(p.tela.cor, CorDaPilula::Azul);
    }

    #[test]
    fn vendo_sua_tela_marca_quem_ja_ve() {
        use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada};
        let participante = |usuario_id: i64, nome: &str, status: StatusParticipante| ParticipanteChamada {
            usuario_id,
            nome: nome.into(),
            status,
            entrou_em: None,
            saiu_em: None,
            recusou_em: None,
        };
        let mut estado = em(FaseChamada::Ativa, TipoChamada::Video, MidiaLocal::Audio);
        assert_eq!(texto_de_vendo_sua_tela(&estado, Some(7)), None, "sem compartilhar");
        estado.telas = BTreeSet::from([7]);
        assert_eq!(
            texto_de_vendo_sua_tela(&estado, Some(7)).as_deref(),
            Some("Compartilhando a tela"),
            "sem ninguém na chamada ainda"
        );
        estado.dados = Some(Chamada {
            id: 10,
            tipo: TipoChamada::Video,
            status: StatusChamada::Pendente,
            criado_em: None,
            criado_por: Some(7),
            iniciada: None,
            finalizada: None,
            conversa_chat_id: None,
            participantes: vec![
                participante(7, "Ana Souza", StatusParticipante::Entrou),
                participante(8, "Bruno Lima", StatusParticipante::Entrou),
                participante(9, "Conceição Dias", StatusParticipante::Entrou),
                participante(10, "Davi", StatusParticipante::Pendente),
            ],
        });
        estado.vendo_minha_tela = BTreeSet::from([8]);
        assert_eq!(
            texto_de_vendo_sua_tela(&estado, Some(7)).as_deref(),
            Some("Vendo sua tela: Bruno Lima ✓, Conceição Dias (conectando...)"),
            "quem ainda toca não aparece"
        );
    }
}

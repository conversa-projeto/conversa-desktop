//! A chamada no app (Etapa 6). Por enquanto, a **recebida** (TODO 6.7, FC-706): a janela própria
//! no topo, sem roubar o teclado, e o toast com "Atender" e "Recusar" (o contorno da IR-19), os
//! dois seguindo o estado do [`GerenciadorChamadas`], a fonte única (doc 07 §3.10).
//!
//! - **o gerenciador** é um só, do núcleo, num runtime próprio ([`usar_o_gerenciador`]): o `main`
//!   o liga com o toque de verdade (o `ToqueDoComputador`) e a mídia de antes da 6.4 (a
//!   `MidiaAusente`); os testes, com o `LacoFalso` e a mídia falsa. Sem ligar, não há chamada (os
//!   outros testes de tela);
//! - **o toque** é do gerenciador: toca em laço até atender, recusar ou acabar (o "×" da janela e
//!   a janela principal escondida não o calam), com o "não perturbe" da 5.10 (só piscar);
//! - **a janela** ([`ligacao`]) abre quando a chamada toca de verdade (os dados chegaram) e fecha
//!   quando ela deixa de tocar; o "×" só esconde, e o toast a traz de volta. Ela é independente da
//!   principal (sem dona): aparece com a principal minimizada ou só na bandeja;
//! - **o botão da principal** pisca na barra de tarefas enquanto toca (5.6; o contorno da IR-20),
//!   e o toast só sai quando o toque sai (no silêncio, nem um nem outro: só pisca);
//! - "Atender só assistindo" (na de vídeo) entra com a câmera desligada; o *fallback* da mídia é
//!   da 6.8, e a janela da chamada, da 6.13.
//!
//! Os números dos avisos do sistema: o `ntfSessao` é o 1, o `ntfBandeja` o 2, o toast da chamada
//! o [`ID_DO_TOAST`] (3) e os das conversas, de 1000 em diante (`toasts::BASE_DOS_TOASTS`).

pub mod ligacao;

use std::sync::Arc;

use aylis::core::{Poster, Ui};
use conversa_chamada::{
    AparelhosDaChamada, EstadoChamada, GerenciadorChamadas, JanelasChamada, MidiaChamada, ToastsChamada, ToqueChamada,
};
use conversa_modelo::Relogio;
use conversa_modelo::chamada::TipoChamada;

use crate::generated::{FrmPrincipal, NotificationAction};
use crate::telas::Ponte;

/// O botão "Atender" do toast (o identificador que volta no `on_action`).
pub const ACAO_ATENDER: &str = "atender";
/// O botão "Recusar" do toast.
pub const ACAO_RECUSAR: &str = "recusar";
/// O número do toast da chamada (o mesmo do `ntfChamada` no form).
pub const ID_DO_TOAST: i64 = 3;

/// O gerenciador do app e a ponte que leva o estado dele à tela, no `Ui`.
#[derive(Default)]
struct ChamadaDoApp {
    gerenciador: Option<GerenciadorChamadas>,
    _ponte: Option<Ponte>,
}

/// O gerenciador ligado (`None` antes do [`usar_o_gerenciador`] ou sem o núcleo).
pub fn gerenciador(ui: &Ui) -> Option<GerenciadorChamadas> {
    ui.extension_ref::<ChamadaDoApp>()?.gerenciador.clone()
}

/// Liga o gerenciador de chamadas do núcleo com o toque e a mídia do computador (o `main`) ou os
/// falsos (os testes): os 51 a 57 do socket passam a tocar, e o estado chega à tela pela ponte da
/// janela principal. Sem o núcleo, sem a janela principal ou sem o runtime próprio, `None` (fica
/// no registro).
pub fn usar_o_gerenciador(
    ui: &mut Ui,
    toque: Arc<dyn ToqueChamada>,
    midia: Arc<dyn MidiaChamada>,
    relogio: Arc<dyn Relogio>,
) -> Option<GerenciadorChamadas> {
    let nucleo = crate::telas::nucleo(ui)?;
    let principal = FrmPrincipal::components(ui)?.form.id;
    let poster = ui.poster();
    let aparelhos = AparelhosDaChamada {
        midia,
        toque,
        toasts: Arc::new(ToastsDaTela(poster.clone())),
        janelas: Arc::new(JanelasDaTela(poster)),
    };
    let gerenciador = match GerenciadorChamadas::do_nucleo(&nucleo, aparelhos, relogio) {
        Ok(gerenciador) => gerenciador,
        Err(erro) => {
            tracing::error!(%erro, "o gerenciador de chamadas não abriu: o app fica sem chamadas");
            return None;
        }
    };
    let mut ponte = Ponte::new(ui, principal, nucleo.rt().clone());
    ponte.estado(gerenciador.estado(), |ui, estado| ligacao::ao_mudar(ui, &estado));
    let chamada = ui.extension::<ChamadaDoApp>();
    chamada.gerenciador = Some(gerenciador.clone());
    chamada._ponte = Some(ponte);
    tracing::info!("o gerenciador de chamadas foi ligado");
    Some(gerenciador)
}

/// O toast da chamada, pela tela: o gerenciador manda fechar de qualquer thread.
struct ToastsDaTela(Poster);

impl ToastsChamada for ToastsDaTela {
    fn fechar(&self) {
        self.0.post(ligacao::fechar_o_toast);
    }
}

/// A janela da recebida, pela tela (a da chamada é da 6.13).
struct JanelasDaTela(Poster);

impl JanelasChamada for JanelasDaTela {
    fn fechar(&self) {
        self.0.post(ligacao::fechar_a_janela);
    }
}

/// Quem está ligando: o nome de quem ligou nos dados da chamada ("Alguém" sem ele, como o web).
pub fn nome_de_quem_liga(estado: &EstadoChamada) -> String {
    estado
        .dados
        .as_ref()
        .zip(estado.remetente_id)
        .and_then(|(dados, remetente)| dados.participantes.iter().find(|p| p.usuario_id == remetente))
        .map(|p| p.nome.trim())
        .filter(|nome| !nome.is_empty())
        .map_or_else(|| aylis::tr("Alguém"), str::to_owned)
}

/// "<nome> está ligando..." (a linha de baixo do título).
pub fn texto_de_quem_liga(estado: &EstadoChamada) -> String {
    aylis::tr_with("{0} está ligando...", &[&nome_de_quem_liga(estado)])
}

/// "Vídeo + Áudio" ou "Somente Áudio".
pub fn texto_do_tipo(tipo: TipoChamada) -> String {
    match tipo {
        TipoChamada::Video => aylis::tr("Vídeo + Áudio"),
        TipoChamada::Audio => aylis::tr("Somente Áudio"),
    }
}

/// O ícone do tipo, no círculo verde.
pub fn icone_do_tipo(tipo: TipoChamada) -> &'static str {
    match tipo {
        TipoChamada::Video => "material:videocam-fill",
        TipoChamada::Audio => "material:call-fill",
    }
}

/// O corpo do toast: "<nome> está ligando (Vídeo)" ou "(Áudio)", como o `useCallPopup` do web.
pub fn corpo_do_toast(estado: &EstadoChamada) -> String {
    let tipo = match estado.tipo {
        TipoChamada::Video => aylis::tr("Vídeo"),
        TipoChamada::Audio => aylis::tr("Áudio"),
    };
    aylis::tr_with("{0} está ligando ({1})", &[&nome_de_quem_liga(estado), &tipo])
}

/// Os botões do toast, para o `actions` do `Notification`: "Atender" e "Recusar".
pub fn acoes_do_toast() -> Vec<NotificationAction> {
    vec![
        NotificationAction {
            id: ACAO_ATENDER.to_owned(),
            text: aylis::tr("Atender"),
        },
        NotificationAction {
            id: ACAO_RECUSAR.to_owned(),
            text: aylis::tr("Recusar"),
        },
    ]
}

#[cfg(test)]
mod testes {
    use conversa_chamada::FaseChamada;
    use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, StatusParticipante};

    use super::*;

    fn tocando(tipo: TipoChamada, nome: &str) -> EstadoChamada {
        let participante = |usuario_id: i64, nome: &str| ParticipanteChamada {
            usuario_id,
            nome: nome.into(),
            status: StatusParticipante::Pendente,
            entrou_em: None,
            saiu_em: None,
            recusou_em: None,
        };
        EstadoChamada {
            fase: FaseChamada::Recebendo,
            chamada_id: Some(77),
            dados: Some(Chamada {
                id: 77,
                tipo,
                status: StatusChamada::Pendente,
                criado_em: None,
                criado_por: Some(2),
                iniciada: None,
                finalizada: None,
                conversa_chat_id: None,
                participantes: vec![participante(1, "Eu"), participante(2, nome)],
            }),
            tipo,
            remetente_id: Some(2),
            ..EstadoChamada::default()
        }
    }

    #[test]
    fn os_textos_dizem_quem_liga_e_o_tipo_como_o_web() {
        let video = tocando(TipoChamada::Video, "Bruno Lima");
        assert_eq!(texto_de_quem_liga(&video), "Bruno Lima está ligando...");
        assert_eq!(texto_do_tipo(video.tipo), "Vídeo + Áudio");
        assert_eq!(corpo_do_toast(&video), "Bruno Lima está ligando (Vídeo)");
        assert_eq!(icone_do_tipo(video.tipo), "material:videocam-fill");
        let audio = tocando(TipoChamada::Audio, "Bruno Lima");
        assert_eq!(texto_do_tipo(audio.tipo), "Somente Áudio");
        assert_eq!(corpo_do_toast(&audio), "Bruno Lima está ligando (Áudio)");
        assert_eq!(icone_do_tipo(audio.tipo), "material:call-fill");
        let acoes: Vec<(String, String)> = acoes_do_toast().into_iter().map(|a| (a.id, a.text)).collect();
        assert_eq!(
            acoes,
            [
                ("atender".into(), "Atender".into()),
                ("recusar".into(), "Recusar".into())
            ]
        );
    }

    #[test]
    fn sem_o_nome_de_quem_ligou_e_alguem() {
        let sem_nome = tocando(TipoChamada::Audio, "  ");
        assert_eq!(texto_de_quem_liga(&sem_nome), "Alguém está ligando...");
        let sem_dados = EstadoChamada {
            dados: None,
            ..tocando(TipoChamada::Audio, "Bruno")
        };
        assert_eq!(nome_de_quem_liga(&sem_dados), "Alguém");
        let outro_remetente = EstadoChamada {
            remetente_id: Some(9),
            ..tocando(TipoChamada::Audio, "Bruno")
        };
        assert_eq!(nome_de_quem_liga(&outro_remetente), "Alguém");
    }
}

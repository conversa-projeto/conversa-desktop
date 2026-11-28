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
//! Quem **liga** (6.6, FC-705) também passa por aqui: o [`ligar_na_conversa`] (os botões do
//! cabeçalho do chat e a bolha da ligação) e o [`ligar_para`] (o "Ligar novamente" do histórico)
//! vão ao [`Ligar`], com os membros pelo núcleo; a janela de quem liga é a do [`chamando`], e os
//! avisos do gerenciador ("Já existe uma chamada em andamento", a falha do servidor) saem num
//! diálogo só com o "OK" ([`texto_do_aviso`]). O botão vermelho de qualquer lugar é o
//! [`desligar`].
//!
//! Os números dos avisos do sistema: o `ntfSessao` é o 1, o `ntfBandeja` o 2, o toast da chamada
//! o [`ID_DO_TOAST`] (3) e os das conversas, de 1000 em diante (`toasts::BASE_DOS_TOASTS`).

pub mod chamando;
// O painel do chat na janela da chamada (6.21, 6.24; CHA-18, CHA-24).
pub mod chat;
// A escolha da tela ou da janela (6.31, CHA-02, CHA-15).
pub mod escolha;
pub mod faixa;
pub mod ligacao;
// Os botões na miniatura da barra de tarefas (6.17, CHA-13; o contorno da IR-80).
pub mod miniatura;
// A grade, o destaque e a tela única, os convidados e o pedido de vídeo (6.18, 6.28; CHA-12,
// CHA-16, CHA-25), e a janela "Adicionar à chamada" (6.19, CHA-14).
pub mod adicionar;
pub mod quadros;

use std::sync::Arc;

use aylis::core::{Poster, Ui};
use conversa_chamada::{
    AparelhosDaChamada, AvisoChamada, CapturaAusente, CapturaDeTela, EstadoChamada, GerenciadorChamadas,
    JanelasChamada, Ligar, MidiaChamada, ToastsChamada, ToqueChamada,
};
use conversa_modelo::Relogio;
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::conversa::ids_dos_bots;
use conversa_modelo::permissoes_do_windows::Uso;
use time::OffsetDateTime;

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
    ligar: Option<Ligar>,
    /// O relógio do gerenciador: a duração da janela conta pelo mesmo (o `ativa_desde` vem dele).
    relogio: Option<Arc<dyn Relogio>>,
    _ponte: Option<Ponte>,
}

/// O gerenciador ligado (`None` antes do [`usar_o_gerenciador`] ou sem o núcleo).
pub fn gerenciador(ui: &Ui) -> Option<GerenciadorChamadas> {
    ui.extension_ref::<ChamadaDoApp>()?.gerenciador.clone()
}

/// Agora, pelo relógio do gerenciador (sem ele, o do sistema).
pub fn agora(ui: &Ui) -> OffsetDateTime {
    ui.extension_ref::<ChamadaDoApp>()
        .and_then(|chamada| chamada.relogio.as_ref())
        .map_or_else(OffsetDateTime::now_utc, |relogio| relogio.agora())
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
    usar_o_gerenciador_com_a_captura(ui, toque, midia, Arc::new(CapturaAusente), relogio)
}

/// O [`usar_o_gerenciador`] com a captura da tela (6.31): o app, sem a mídia ligada, segue com a
/// `CapturaAusente` (o "Compartilhar tela" fica travado); os testes passam a `CapturaFalsa`.
pub fn usar_o_gerenciador_com_a_captura(
    ui: &mut Ui,
    toque: Arc<dyn ToqueChamada>,
    midia: Arc<dyn MidiaChamada>,
    captura: Arc<dyn CapturaDeTela>,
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
        captura,
    };
    let gerenciador = match GerenciadorChamadas::do_nucleo(&nucleo, aparelhos, Arc::clone(&relogio)) {
        Ok(gerenciador) => gerenciador,
        Err(erro) => {
            tracing::error!(%erro, "o gerenciador de chamadas não abriu: o app fica sem chamadas");
            return None;
        }
    };
    let mut ponte = Ponte::new(ui, principal, nucleo.rt().clone());
    ponte.estado(gerenciador.estado(), |ui, estado| {
        ligacao::ao_mudar(ui, &estado);
        // O chat do painel antes da janela: no fim, ele sai antes do form dela (6.24).
        chat::ao_mudar(ui, &estado);
        chamando::ao_mudar(ui, &estado);
        escolha::ao_mudar(ui, &estado);
        faixa::ao_mudar(ui, &estado);
        quadros::ao_mudar(ui, &estado);
    });
    ponte.eventos(gerenciador.avisos(), |ui, aviso| mostrar_o_aviso(ui, &aviso));
    // Entrar numa chamada para o áudio de mensagem que estiver tocando (6.14, 4.8): o gerenciador
    // diz quando, de qualquer janela (a chamada não depende da janela dela, CHA-23).
    let poster_do_audio = ui.poster();
    gerenciador.ao_entrar_na_chamada(move || poster_do_audio.post(crate::telas::chat::audio::parar));
    let ligar = Ligar::new(
        gerenciador.clone(),
        Arc::new(nucleo.conversas().clone()),
        nucleo.usuario(),
    );
    let chamada = ui.extension::<ChamadaDoApp>();
    chamada.gerenciador = Some(gerenciador.clone());
    chamada.ligar = Some(ligar);
    chamada.relogio = Some(relogio);
    chamada._ponte = Some(ponte);
    tracing::info!("o gerenciador de chamadas foi ligado");
    Some(gerenciador)
}

/// Liga na conversa `conversa_id` da lista da conta (os botões do cabeçalho do chat e a bolha da
/// ligação): a direta, com o outro; o grupo, com os membros (`GET /conversa/usuarios`). A direta
/// com um bot não liga. Sem o gerenciador ou sem a conversa na lista, nada.
pub fn ligar_na_conversa(ui: &mut Ui, conversa_id: i64, tipo: TipoChamada) {
    if bloqueada_no_windows(ui, tipo) {
        return;
    }
    let (Some(ligar), Some(nucleo)) = (ligador(ui), crate::telas::nucleo(ui)) else {
        return;
    };
    let Some(conversa) = nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|conversa| conversa.id == conversa_id)
    else {
        tracing::warn!(
            conversa = conversa_id,
            "a conversa para ligar não está na lista da conta"
        );
        return;
    };
    let bots = nucleo
        .contatos()
        .map(|contatos| ids_dos_bots(&contatos.outros()))
        .unwrap_or_default();
    ligar.ligar(&conversa, &bots, tipo);
}

/// O "Compartilhar tela" do cabeçalho do chat (CHA-02; o `start-call` com a tela do web): a
/// escolha da tela abre antes, e a chamada de vídeo com as mesmas pessoas do [`ligar_na_conversa`]
/// só começa depois de a pessoa escolher. Cancelada, nada é chamado.
pub fn ligar_com_tela_na_conversa(ui: &mut Ui, conversa_id: i64) {
    if crate::telas::permissoes::avisar_se_bloqueado(ui, Uso::ChamarComAudio) {
        return;
    }
    let (Some(ligar), Some(nucleo)) = (ligador(ui), crate::telas::nucleo(ui)) else {
        return;
    };
    let Some(conversa) = nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|conversa| conversa.id == conversa_id)
    else {
        tracing::warn!(
            conversa = conversa_id,
            "a conversa para ligar com a tela não está na lista da conta"
        );
        return;
    };
    let bots = nucleo
        .contatos()
        .map(|contatos| ids_dos_bots(&contatos.outros()))
        .unwrap_or_default();
    ligar.ligar_com_tela(&conversa, &bots);
}

/// Há captura de tela neste app (o "Compartilhar tela" do chat e da janela da chamada).
pub fn pode_compartilhar_tela(ui: &Ui) -> bool {
    gerenciador(ui).is_some_and(|g| g.pode_compartilhar_tela())
}

/// O Windows bloqueia o microfone (ou a câmera, na de vídeo; 8.9): o aviso com o "Abrir no
/// Windows" sai, e a chamada não começa. Pelo que o app já sabe (lido fora da tela).
fn bloqueada_no_windows(ui: &mut Ui, tipo: TipoChamada) -> bool {
    let uso = match tipo {
        TipoChamada::Audio => Uso::ChamarComAudio,
        TipoChamada::Video => Uso::ChamarComVideo,
    };
    crate::telas::permissoes::avisar_se_bloqueado(ui, uso)
}

/// Liga para os `participantes` já conhecidos (o "Ligar novamente" do histórico): o mesmo tipo e
/// as mesmas pessoas.
pub fn ligar_para(ui: &mut Ui, tipo: TipoChamada, participantes: Vec<i64>, conversa_id: Option<i64>) {
    if bloqueada_no_windows(ui, tipo) {
        return;
    }
    if let Some(ligar) = ligador(ui) {
        ligar.ligar_para(tipo, participantes, conversa_id);
    }
}

/// O botão vermelho, de onde vier (a janela de quem liga, a bandeja, a miniatura da barra de
/// tarefas): cancela enquanto chama (`POST /chamada/cancelar`) e sai da chamada (`sair`). O
/// comando único (6.12): a tela segue o estado.
pub fn desligar(ui: &mut Ui) {
    if let Some(gerenciador) = gerenciador(ui) {
        gerenciador.desligar();
    }
}

fn ligador(ui: &Ui) -> Option<Ligar> {
    ui.extension_ref::<ChamadaDoApp>()?.ligar.clone()
}

/// O texto do aviso do gerenciador (os do Kotlin, `textoDoAviso`).
pub fn texto_do_aviso(aviso: &AvisoChamada) -> String {
    match aviso {
        AvisoChamada::JaEmChamada => aylis::tr("Já existe uma chamada em andamento"),
        AvisoChamada::MicrofoneIndisponivel => aylis::tr("Não foi possível acessar o microfone"),
        AvisoChamada::Falhou(Some(detalhe)) => aylis::tr_with("Não foi possível completar a chamada: {0}", &[detalhe]),
        AvisoChamada::Falhou(None) => aylis::tr("Não foi possível completar a chamada"),
        AvisoChamada::TelaIndisponivel => aylis::tr("Não foi possível compartilhar a tela"),
    }
}

/// Um aviso do gerenciador na tela: o diálogo só com o "OK" (o web mostra a faixa de erro; o
/// Kotlin, o `Snackbar`).
fn mostrar_o_aviso(ui: &mut Ui, aviso: &AvisoChamada) {
    tracing::info!(?aviso, "aviso da chamada");
    let texto = texto_do_aviso(aviso);
    if let Err(erro) = crate::componentes::dialogos::avisar(ui, aylis::tr("Chamada"), texto, |_| {}) {
        tracing::warn!(%erro, "o aviso da chamada não abriu");
    }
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

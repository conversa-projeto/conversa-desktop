//! O estado da chamada (≈ K `feature/chamada` `EstadoChamada.kt`; doc 07 §3.6, D17): tudo o que a
//! janela da recebida, a tela da chamada, o toque, a bandeja e a regra D14 precisam saber. Quem
//! escreve é só o [`GerenciadorChamadas`](crate::GerenciadorChamadas); o resto lê pelo `watch`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusParticipante, TipoChamada};
use time::OffsetDateTime;

/// As fases da chamada (doc 07 §3.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FaseChamada {
    #[default]
    Inativo,
    /// Liguei e ninguém atendeu ainda.
    Chamando,
    /// Está tocando aqui (ou buscando os dados para tocar).
    Recebendo,
    /// Atendi: abrindo a mídia, entrando e publicando.
    Conectando,
    Ativa,
    /// Desliguei: a mídia já foi cortada, e o servidor está sendo avisado.
    Encerrando,
}

impl FaseChamada {
    /// O nome no registro do app.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Inativo => "inativo",
            Self::Chamando => "chamando",
            Self::Recebendo => "recebendo",
            Self::Conectando => "conectando",
            Self::Ativa => "ativa",
            Self::Encerrando => "encerrando",
        }
    }
}

/// O que o computador conseguiu abrir para transmitir (≈ K `core/webrtc` `MidiaLocal`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MidiaLocal {
    /// Nem o microfone: só assiste ("somente recepção").
    #[default]
    Nenhuma,
    Audio,
    AudioVideo,
}

impl MidiaLocal {
    fn nome(self) -> &'static str {
        match self {
            Self::Nenhuma => "nenhuma",
            Self::Audio => "audio",
            Self::AudioVideo => "audio_video",
        }
    }
}

/// As etapas de ligar o vídeo numa chamada de áudio, para a tela mostrar o andamento (FC-728, como
/// o web).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EtapaVideo {
    Camera,
    Enviando,
    Recebendo,
}

impl EtapaVideo {
    fn nome(self) -> &'static str {
        match self {
            Self::Camera => "camera",
            Self::Enviando => "enviando",
            Self::Recebendo => "recebendo",
        }
    }
}

/// Como os participantes aparecem (como no web): lado a lado, um grande com os outros numa faixa,
/// ou só um.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ModoExibicao {
    #[default]
    Grade,
    Destaque,
    Unica,
}

impl ModoExibicao {
    fn nome(self) -> &'static str {
        match self {
            Self::Grade => "grade",
            Self::Destaque => "destaque",
            Self::Unica => "unica",
        }
    }
}

/// O modo de exibição; `destaque` é quem fica grande (no destaque) ou sozinho (na tela única). Na
/// grade, `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Exibicao {
    pub modo: ModoExibicao,
    pub destaque: Option<i64>,
}

impl Exibicao {
    pub fn unica(usuario_id: Option<i64>) -> Self {
        Self {
            modo: ModoExibicao::Unica,
            destaque: usuario_id,
        }
    }

    pub fn destaque(usuario_id: i64) -> Self {
        Self {
            modo: ModoExibicao::Destaque,
            destaque: Some(usuario_id),
        }
    }
}

/// O ponteiro de `usuario_id` sobre a tela compartilhada por `alvo` (WS 57 `{acao:"ponteiro"}`);
/// `x` e `y` de 0 a 1 na imagem.
#[derive(Debug, Clone, PartialEq)]
pub struct PonteiroRemoto {
    pub usuario_id: i64,
    pub nome: String,
    pub alvo: i64,
    pub x: f32,
    pub y: f32,
    pub em: OffsetDateTime,
}

/// Alguém ligou o vídeo numa chamada de áudio (WS 56): "Apenas assistir" ou "Transmitir também".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoVideo {
    pub usuario_id: i64,
    pub nome: String,
}

/// Tudo o que as telas, o toque, a bandeja e a regra D14 precisam saber da chamada.
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoChamada {
    pub fase: FaseChamada,
    /// Na recebida, existe antes dos `dados` (enquanto eles são buscados).
    pub chamada_id: Option<i64>,
    pub dados: Option<Chamada>,
    pub tipo: TipoChamada,
    /// Quem ligou (na efetuada, eu).
    pub remetente_id: Option<i64>,
    pub midia_local: MidiaLocal,
    pub microfone_ligado: bool,
    pub camera_ligada: bool,
    /// O som dos outros (a saída da chamada; o `alternarSaidaAudio` do web): desligado, ninguém se
    /// ouve aqui, e a chamada continua (TODO 6.15).
    pub som_ligado: bool,
    /// Quando ficou ativa: a duração conta daqui (a tela e a bandeja).
    pub ativa_desde: Option<OffsetDateTime>,
    pub pedido_video: Option<PedidoVideo>,
    /// A conversa do chat da chamada (`conversa_chat_id` ou o WS 57 `{acao:"chat"}`).
    pub conversa_chat_id: Option<i64>,
    /// Quem escolhe "só assistir" abre em tela única em quem transmite.
    pub exibicao: Exibicao,
    /// Quem está compartilhando a tela (WS 57 `{acao:"tela"}`).
    pub telas: BTreeSet<i64>,
    /// Quem está com a escolha da tela aberta (WS 57 `{acao:"escolhendo"}`).
    pub escolhendo_tela: BTreeSet<i64>,
    /// Os ponteiros dos outros sobre as telas compartilhadas (somem em 5 s sem atualizar).
    pub ponteiros: BTreeMap<i64, PonteiroRemoto>,
    /// Ligando o vídeo numa chamada de áudio: em que etapa está (FC-728); `None` fora disso.
    pub etapa_video: Option<EtapaVideo>,
}

impl Default for EstadoChamada {
    fn default() -> Self {
        Self {
            fase: FaseChamada::Inativo,
            chamada_id: None,
            dados: None,
            tipo: TipoChamada::Audio,
            remetente_id: None,
            midia_local: MidiaLocal::Nenhuma,
            microfone_ligado: true,
            camera_ligada: false,
            som_ligado: true,
            ativa_desde: None,
            pedido_video: None,
            conversa_chat_id: None,
            exibicao: Exibicao::default(),
            telas: BTreeSet::new(),
            escolhendo_tela: BTreeSet::new(),
            ponteiros: BTreeMap::new(),
            etapa_video: None,
        }
    }
}

impl EstadoChamada {
    /// Liguei, atendi ou estou desligando (o "ocupado" do web, sem contar o toque).
    pub fn em_chamada(&self) -> bool {
        matches!(
            self.fase,
            FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa | FaseChamada::Encerrando
        )
    }

    /// Tocando de verdade: os dados já chegaram. É o "está tocando" da janela da recebida (6.7).
    pub fn tocando(&self) -> bool {
        self.fase == FaseChamada::Recebendo && self.dados.is_some()
    }

    /// O estado numa linha, para o registro do app: a fase, a chamada, o tipo, quem ligou, a mídia
    /// daqui e cada participante com o status. Sem nomes e sem as posições dos ponteiros.
    pub fn resumo_para_registro(&self) -> String {
        if self.fase == FaseChamada::Inativo {
            return "sem chamada".into();
        }
        let mut resumo = String::from(self.fase.nome());
        if let Some(id) = self.chamada_id {
            let _ = write!(resumo, " chamada {id}");
        }
        let tipo = match self.tipo {
            TipoChamada::Audio => "audio",
            TipoChamada::Video => "video",
        };
        let _ = write!(resumo, " ({tipo}");
        if let Some(remetente) = self.remetente_id {
            let _ = write!(resumo, ", ligou: {remetente}");
        }
        let _ = write!(
            resumo,
            "); mídia {}, microfone {}, câmera {}",
            self.midia_local.nome(),
            if self.microfone_ligado { "ligado" } else { "mudo" },
            if self.camera_ligada { "ligada" } else { "desligada" },
        );
        if !self.som_ligado {
            resumo.push_str(", som mudo");
        }
        if let Some(dados) = self.dados.as_ref().filter(|d| !d.participantes.is_empty()) {
            let lista: Vec<String> = dados
                .participantes
                .iter()
                .map(|p| format!("{} {}", p.usuario_id, nome_do_status(p.status)))
                .collect();
            let _ = write!(resumo, "; participantes: {}", lista.join(", "));
        }
        if !self.telas.is_empty() {
            let _ = write!(resumo, "; compartilhando a tela: {}", juntar(&self.telas));
        }
        if !self.escolhendo_tela.is_empty() {
            let _ = write!(resumo, "; escolhendo a tela: {}", juntar(&self.escolhendo_tela));
        }
        if let Some(etapa) = self.etapa_video {
            let _ = write!(resumo, "; ligando o vídeo: {}", etapa.nome());
        }
        if let Some(pedido) = &self.pedido_video {
            let _ = write!(resumo, "; pedido de vídeo de {}", pedido.usuario_id);
        }
        if self.exibicao.modo != ModoExibicao::Grade {
            let _ = write!(resumo, "; exibição {}", self.exibicao.modo.nome());
        }
        resumo
    }
}

fn nome_do_status(status: StatusParticipante) -> &'static str {
    match status {
        StatusParticipante::Pendente => "pendente",
        StatusParticipante::Recusou => "recusou",
        StatusParticipante::Entrou => "entrou",
        StatusParticipante::Saiu => "saiu",
        StatusParticipante::Desconectou => "desconectou",
        StatusParticipante::Desconhecido => "desconhecido",
    }
}

fn juntar(ids: &BTreeSet<i64>) -> String {
    ids.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
}

/// Os convidados fora da chamada (FC-726, o `participantesAguardando` do web): tocando, ou que
/// recusaram sem nunca ter entrado (estes podem ser chamados de novo). Sem mim e sem quem já está
/// em `conectados`.
pub fn convidados_aguardando<'a>(
    dados: Option<&'a Chamada>,
    eu: i64,
    conectados: &BTreeSet<i64>,
) -> Vec<&'a ParticipanteChamada> {
    dados
        .map(|d| d.participantes.as_slice())
        .unwrap_or_default()
        .iter()
        .filter(|p| {
            p.usuario_id != eu
                && !conectados.contains(&p.usuario_id)
                && (p.status == StatusParticipante::Pendente
                    || (p.status == StatusParticipante::Recusou && p.entrou_em.is_none()))
        })
        .collect()
}

/// Os avisos de uma vez para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvisoChamada {
    /// "Já existe uma chamada em andamento".
    JaEmChamada,
    /// Sem microfone, a chamada não sai.
    MicrofoneIndisponivel,
    /// O servidor recusou iniciar, entrar ou adicionar: o texto dele, quando há (o 5xx não traz).
    Falhou(Option<String>),
}

//! Os eventos do sistema operacional que mudam o que o núcleo faz (TODO 1.18, FC-116; doc 07
//! §3.9). Quem os produz é o `conversa-sistema` (o Windows, ou o *fake* dos testes); quem reage é
//! o núcleo (`conversa-dados`), que só conhece estes tipos.

/// Uma mudança no computador. Só as mudanças chegam: dois iguais seguidos viram um.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventoDoSistema {
    /// O computador vai suspender ou hibernar.
    Suspendeu,
    /// O computador voltou da suspensão: o socket de antes morreu, mesmo que pareça aberto.
    Retomou,
    /// A sessão do Windows foi bloqueada (Win+L, protetor de tela com senha, troca de usuário).
    SessaoBloqueada,
    /// A sessão foi desbloqueada.
    SessaoDesbloqueada,
    /// Nenhum caminho para fora: nenhuma rota padrão numa interface ligada.
    RedeCaiu,
    /// Voltou um caminho para fora.
    RedeVoltou,
}

impl EventoDoSistema {
    /// O nome no registro.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Suspendeu => "suspendeu",
            Self::Retomou => "retomou",
            Self::SessaoBloqueada => "sessão bloqueada",
            Self::SessaoDesbloqueada => "sessão desbloqueada",
            Self::RedeCaiu => "rede caiu",
            Self::RedeVoltou => "rede voltou",
        }
    }
}

/// Se o usuário pode ser interrompido agora: o toast e o som de mensagem (FC-614, Etapa 5) e o
/// toque da chamada (configurável) perguntam antes de sair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Atencao {
    /// Pode avisar.
    Livre,
    /// Ninguém olhando: a sessão bloqueada, o protetor de tela, outro usuário na frente.
    Ausente,
    /// Um app em tela cheia (jogo, vídeo, slides).
    TelaCheia,
    /// O modo de apresentação do Windows.
    Apresentacao,
    /// As horas de silêncio do sistema.
    NaoPerturbe,
}

impl Atencao {
    /// O toast e o som podem sair (o "não perturbe" do próprio app é à parte, FC-614).
    pub fn pode_avisar(self) -> bool {
        self == Self::Livre
    }
}

/// O que o servidor tem configurado (`GET /recursos`, doc 01 §13.3; TODO 4.12, FC-419; ≈ K
/// `core/model` `Recursos`). Diz o que está ligado, não se o serviço responde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Recursos {
    /// O transcritor de áudio ("Transcrever", 4.13).
    pub transcricao: bool,
    /// A IA de conversa: as sugestões de pasta (3.23), o resumo e a sugestão ao digitar.
    pub ia: bool,
    /// A base de conhecimento dos bots; pode vir ligada com a IA desligada.
    pub conhecimento: bool,
}

/// A imagem da área de transferência (a captura de tela colada no campo, TODO 4.15): os pixels em
/// RGBA, linha a linha de cima para baixo. Quem lê é o `conversa-sistema`; quem grava o
/// `print-<ms>.png` é o cache do `conversa-dados`.
#[derive(Clone, PartialEq, Eq)]
pub struct ImagemColada {
    pub largura: u32,
    pub altura: u32,
    /// `largura × altura × 4` bytes.
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for ImagemColada {
    /// Sem os pixels (a captura pode ter dezenas de MB).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ImagemColada({}×{})", self.largura, self.altura)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_livre_pode_avisar() {
        assert!(Atencao::Livre.pode_avisar());
        for atencao in [
            Atencao::Ausente,
            Atencao::TelaCheia,
            Atencao::Apresentacao,
            Atencao::NaoPerturbe,
        ] {
            assert!(!atencao.pode_avisar(), "{atencao:?}");
        }
    }

    #[test]
    fn cada_evento_tem_um_nome_no_registro() {
        let nomes: std::collections::HashSet<_> = [
            EventoDoSistema::Suspendeu,
            EventoDoSistema::Retomou,
            EventoDoSistema::SessaoBloqueada,
            EventoDoSistema::SessaoDesbloqueada,
            EventoDoSistema::RedeCaiu,
            EventoDoSistema::RedeVoltou,
        ]
        .into_iter()
        .map(EventoDoSistema::nome)
        .collect();
        assert_eq!(nomes.len(), 6, "um nome diferente para cada");
    }
}

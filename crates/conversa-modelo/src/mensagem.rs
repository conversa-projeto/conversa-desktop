//! A mensagem, os conteúdos, a referência, as reações, a postagem, a confirmação de leitura e o
//! resumo da chamada no conteúdo tipo 6 (≈ K `core/model` `Mensagem.kt` e `Chat.kt`; doc 01 §10).

use time::OffsetDateTime;

use crate::chamada::TipoChamada;
use crate::protegido::UrlAssinada;

/// Os tipos de conteúdo (doc 01 §10.1). Código que o app não conhece = `Desconhecido`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoConteudo {
    Texto,
    Imagem,
    Arquivo,
    Audio,
    GravacaoAudio,
    Chamada,
    Figurinha,
    Enquete,
    /// Localização ou trajeto: um JSON dentro do `conteudo` (doc 01 §10.16).
    Localizacao,
    Desconhecido,
}

impl TipoConteudo {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            1 => Self::Texto,
            2 => Self::Imagem,
            3 => Self::Arquivo,
            4 => Self::Audio,
            5 => Self::GravacaoAudio,
            6 => Self::Chamada,
            7 => Self::Figurinha,
            8 => Self::Enquete,
            9 => Self::Localizacao,
            _ => Self::Desconhecido,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Texto => 1,
            Self::Imagem => 2,
            Self::Arquivo => 3,
            Self::Audio => 4,
            Self::GravacaoAudio => 5,
            Self::Chamada => 6,
            Self::Figurinha => 7,
            Self::Enquete => 8,
            Self::Localizacao => 9,
            Self::Desconhecido => -1,
        }
    }

    /// Imagem, arquivo, áudio ou gravação: o `conteudo` é o identificador do anexo.
    pub fn eh_anexo(self) -> bool {
        matches!(self, Self::Imagem | Self::Arquivo | Self::Audio | Self::GravacaoAudio)
    }

    /// Áudio escolhido (4) ou gravação (5): leva duração e onda (ANX-10).
    pub fn eh_audio(self) -> bool {
        matches!(self, Self::Audio | Self::GravacaoAudio)
    }
}

/// A situação da transcrição do áudio (doc 01 §8.6). Código desconhecido = nenhuma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StatusTranscricao {
    #[default]
    Nenhuma,
    Processando,
    Concluida,
    Erro,
}

impl StatusTranscricao {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            1 => Self::Processando,
            2 => Self::Concluida,
            3 => Self::Erro,
            _ => Self::Nenhuma,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Nenhuma => 0,
            Self::Processando => 1,
            Self::Concluida => 2,
            Self::Erro => 3,
        }
    }
}

/// Um conteúdo da mensagem.
#[derive(Debug, Clone, PartialEq)]
pub struct Conteudo {
    pub id: Option<i64>,
    pub ordem: i32,
    pub tipo: TipoConteudo,
    /// O texto (1), o identificador do anexo (2 a 5), o JSON (6 e 9), `pacote/nome` (7) ou o id
    /// da enquete (8).
    pub conteudo: String,
    pub nome: String,
    pub extensao: String,
    pub transcricao_status: StatusTranscricao,
    pub transcricao: String,
    /// Na mensagem da ligação: o chat criado nela (CHA-26), só para quem é membro.
    pub chat_chamada_id: Option<i64>,
    /// Áudio: os segundos, gravados no envio (ANX-10); `None` em áudio antigo.
    pub duracao: Option<f64>,
    /// Áudio: os picos de 0 a 100 para a onda; `None` em áudio antigo.
    pub intensidade: Option<Vec<i32>>,
}

/// Resposta ou encaminhamento. Código desconhecido = resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoReferencia {
    Resposta,
    Encaminhamento,
}

impl TipoReferencia {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            2 => Self::Encaminhamento,
            _ => Self::Resposta,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Resposta => 1,
            Self::Encaminhamento => 2,
        }
    }
}

/// A mensagem citada (resposta) ou encaminhada; a cadeia vai até 5 níveis.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenciaMensagem {
    pub tipo: TipoReferencia,
    /// Falta quando a mensagem referenciada não existe mais.
    pub mensagem: Option<Box<MensagemResumida>>,
}

/// A mensagem dentro de uma referência.
#[derive(Debug, Clone, PartialEq)]
pub struct MensagemResumida {
    pub id: i64,
    pub conversa_id: i64,
    pub remetente: String,
    pub inserida: Option<OffsetDateTime>,
    pub excluida_em: Option<OffsetDateTime>,
    pub conteudos: Vec<Conteudo>,
    pub referencia: Option<ReferenciaMensagem>,
}

impl MensagemResumida {
    pub fn oculta(&self) -> bool {
        self.excluida_em.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsuarioReacao {
    pub usuario_id: i64,
    pub nome: String,
    pub reagido_em: Option<OffsetDateTime>,
    pub avatar_url: Option<UrlAssinada>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reacao {
    pub emoji: String,
    pub quantidade: i32,
    /// O usuário da sessão reagiu com este emoji.
    pub reagiu: bool,
    pub usuarios: Vec<UsuarioReacao>,
}

/// Postagem em grupo (MSG-22): as respostas ficam embaixo dela. `nao_lidas` conta as respostas de
/// outros que ainda não vi.
#[derive(Debug, Clone, PartialEq)]
pub struct Postagem {
    pub titulo: Option<String>,
    pub respostas: i32,
    pub nao_lidas: i32,
    /// As 2 últimas respostas, da mais antiga para a mais nova.
    pub ultimas: Vec<Mensagem>,
}

/// O título da postagem nova vai até 150 caracteres (7.20, FC-522; W `maxlength="150"`, K
/// `LIMITE_TITULO_POSTAGEM`); o servidor corta no mesmo lugar, sem erro (doc 01 §10.3).
pub const LIMITE_DO_TITULO_DA_POSTAGEM: usize = 150;

/// O título que vai no `PUT /mensagem {…, postagem: {titulo}}` (7.20; W
/// `postagemPendente.titulo.trim() || null`, K `pegarPostagem`): sem os espaços das pontas e
/// cortado em [`LIMITE_DO_TITULO_DA_POSTAGEM`] (contados em UTF-16, como o `slice` do servidor e o
/// `take` do Kotlin, sem partir um emoji ao meio); o vazio vira `None` (a postagem sem título).
pub fn titulo_da_postagem(digitado: &str) -> Option<String> {
    let mut unidades = 0;
    let titulo: String = digitado
        .trim()
        .chars()
        .take_while(|letra| {
            unidades += letra.len_utf16();
            unidades <= LIMITE_DO_TITULO_DA_POSTAGEM
        })
        .collect();
    (!titulo.is_empty()).then_some(titulo)
}

/// Confirmação de leitura (MSG-21): quem precisa confirmar e quem já confirmou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmacaoLeitura {
    pub total: i32,
    pub confirmou: bool,
    pub pode_confirmar: bool,
    pub destinatarios: Vec<DestinatarioConfirmacao>,
    pub usuarios: Vec<ConfirmacaoUsuario>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinatarioConfirmacao {
    pub usuario_id: i64,
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmacaoUsuario {
    pub usuario_id: i64,
    pub nome: String,
    pub avatar_url: Option<UrlAssinada>,
    pub confirmada_em: Option<OffsetDateTime>,
}

/// A mensagem como vem de `GET /mensagens` (doc 01 §10.2). O `Debug` mostra os conteúdos: não vai
/// ao registro (o registro leva os ids).
#[derive(Debug, Clone, PartialEq)]
pub struct Mensagem {
    /// Negativo enquanto é uma mensagem otimista ainda não salva no servidor.
    pub id: i64,
    pub remetente_id: i64,
    /// Só o primeiro nome do remetente.
    pub remetente: String,
    pub conversa_id: i64,
    pub inserida: OffsetDateTime,
    pub visivel_em: Option<OffsetDateTime>,
    pub excluida_em: Option<OffsetDateTime>,
    pub referencia: Option<ReferenciaMensagem>,
    pub recebida: bool,
    pub visualizada: bool,
    pub reproduzida: bool,
    pub conteudos: Vec<Conteudo>,
    pub reacoes: Vec<Reacao>,
    /// Otimista, ainda saindo (só no aparelho).
    pub enviando: bool,
    /// O envio desistiu (erro definitivo): "Reenviar" e "Apagar".
    pub falhou: bool,
    pub postagem: Option<Postagem>,
    pub confirmacao: Option<ConfirmacaoLeitura>,
    /// Resposta de postagem: a postagem dela (fica embaixo dela, fora do fluxo do chat).
    pub postagem_id: Option<i64>,
    /// As pastas que eu enxergo em que ela está, em ordem.
    pub pastas: Vec<i64>,
}

impl Mensagem {
    /// "Mensagem oculta": o conteúdo continua vindo, mas não é mostrado.
    pub fn oculta(&self) -> bool {
        self.excluida_em.is_some()
    }

    /// A data da ordem: `coalesce(visivel_em, inserida)`.
    pub fn data_efetiva(&self) -> OffsetDateTime {
        self.visivel_em.unwrap_or(self.inserida)
    }
}

/// O resumo da chamada no conteúdo tipo 6 (MSG-13; doc 01 §9.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChamadaNaMensagem {
    pub chamada_id: i64,
    pub tipo: TipoChamada,
    /// 2 recusada, 4 encerrada, 5 perdida, 6 cancelada… (doc 01 §9.1).
    pub status: i32,
    pub duracao_segundos: Option<i64>,
    pub participantes: Vec<ParticipanteNaMensagem>,
}

impl ChamadaNaMensagem {
    /// Mais de 2 participantes: "em grupo".
    pub fn em_grupo(&self) -> bool {
        self.participantes.len() > 2
    }

    pub fn falhou(&self) -> bool {
        matches!(self.status, 2 | 5)
    }

    pub fn encerrada(&self) -> bool {
        self.status == 4
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipanteNaMensagem {
    pub usuario_id: i64,
    pub nome: String,
    pub status: i32,
    pub duracao_segundos: Option<i64>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_codigos_de_ida_e_volta() {
        for codigo in 1..=9 {
            assert_eq!(TipoConteudo::de(codigo).codigo(), codigo);
        }
        assert_eq!(TipoConteudo::de(42), TipoConteudo::Desconhecido);
        for codigo in 0..=3 {
            assert_eq!(StatusTranscricao::de(codigo).codigo(), codigo);
        }
        assert_eq!(StatusTranscricao::de(7), StatusTranscricao::Nenhuma);
        assert_eq!(TipoReferencia::de(2), TipoReferencia::Encaminhamento);
        assert_eq!(TipoReferencia::de(0), TipoReferencia::Resposta);
    }

    #[test]
    fn anexo_e_audio() {
        assert!(TipoConteudo::Imagem.eh_anexo() && !TipoConteudo::Imagem.eh_audio());
        assert!(TipoConteudo::GravacaoAudio.eh_anexo() && TipoConteudo::GravacaoAudio.eh_audio());
        assert!(!TipoConteudo::Figurinha.eh_anexo());
    }

    #[test]
    fn o_titulo_da_postagem_sai_aparado_cortado_em_150_e_o_vazio_vira_nenhum() {
        assert_eq!(
            titulo_da_postagem("  Reunião de sexta  "),
            Some("Reunião de sexta".into())
        );
        assert_eq!(titulo_da_postagem(""), None);
        assert_eq!(titulo_da_postagem("   \n "), None);
        // O longo é cortado em 150 (o Kotlin: `"t".repeat(200)` vira `"t".repeat(150)`).
        assert_eq!(titulo_da_postagem(&"t".repeat(200)), Some("t".repeat(150)));
        assert_eq!(titulo_da_postagem(&"á".repeat(150)), Some("á".repeat(150)));
        // O emoji conta 2 (UTF-16), como no servidor, e não é partido ao meio.
        let com_emoji = format!("{}😀", "a".repeat(149));
        assert_eq!(titulo_da_postagem(&com_emoji), Some("a".repeat(149)));
        let cabe = format!("{}😀", "a".repeat(148));
        assert_eq!(titulo_da_postagem(&cabe), Some(cabe.clone()));
    }
}

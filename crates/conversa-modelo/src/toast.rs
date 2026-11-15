//! O toast de mensagem (TODO 5.3, 5.5 e 5.9; FC-603, FC-605, FC-610; NOT-01, NOT-02, NOT-03; W
//! `stores/chat.ts` :1066-1095 e :1402-1413; ≈ K `app` `notificacoes/NotificadorMensagens.kt`): o
//! corpo pelo tipo do primeiro conteúdo, o que o toast leva e a regra pura de quando ele fecha.
//! Quem decide quando mostrar é o `conversa-dados` (`ToastsDeMensagem`); quem mostra, o app (o
//! `Notification` do Aylis). Os textos ("Imagem", "Nova mensagem"…) são da tela: aqui só os casos.

use std::path::PathBuf;

use time::OffsetDateTime;

use crate::caminho_de_anexo::e_identificador_valido;
use crate::conversa::Conversa;
use crate::mensagem::{Mensagem, TipoConteudo};
use crate::protegido::UrlAssinada;
use crate::texto::resumir_texto;

/// O identificador da foto no `avatar_url` (do contato ou do grupo): o servidor põe o
/// identificador no fim do nome do objeto (`<pasta>/<data>/<identificador>`, `src/anexos.ts`).
/// Só o que casa com `^[0-9a-f]{64}$` (S45): o resto não vira pedido nem caminho no cache.
pub fn identificador_do_avatar(avatar_url: &UrlAssinada) -> Option<String> {
    let caminho = avatar_url.como_texto().split(['?', '#']).next()?;
    let nome = caminho.rsplit('/').next()?;
    e_identificador_valido(nome).then(|| nome.to_owned())
}

/// O corpo do toast de uma mensagem, pelo primeiro conteúdo dela (como o web).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResumoDoToast {
    /// O texto em uma linha: a menção vira `@Nome` e o bloco de código, "Código (linguagem)".
    Texto(String),
    Imagem,
    GravacaoDeAudio,
    Audio,
    Figurinha,
    Votacao,
    Localizacao,
    /// O arquivo e o resto: a chamada e o tipo desconhecido também, como o web.
    Arquivo,
    /// A mensagem sem conteúdo: o corpo fica vazio.
    Vazio,
}

/// O resumo do toast da `mensagem`: o primeiro conteúdo (o de menor `ordem`) diz o que vai.
pub fn resumo_do_toast(mensagem: &Mensagem) -> ResumoDoToast {
    let Some(conteudo) = mensagem.conteudos.iter().min_by_key(|c| c.ordem) else {
        return ResumoDoToast::Vazio;
    };
    match conteudo.tipo {
        TipoConteudo::Texto => ResumoDoToast::Texto(resumir_texto(&conteudo.conteudo)),
        TipoConteudo::Imagem => ResumoDoToast::Imagem,
        TipoConteudo::GravacaoAudio => ResumoDoToast::GravacaoDeAudio,
        TipoConteudo::Audio => ResumoDoToast::Audio,
        TipoConteudo::Figurinha => ResumoDoToast::Figurinha,
        TipoConteudo::Enquete => ResumoDoToast::Votacao,
        TipoConteudo::Localizacao => ResumoDoToast::Localizacao,
        TipoConteudo::Arquivo | TipoConteudo::Chamada | TipoConteudo::Desconhecido => ResumoDoToast::Arquivo,
    }
}

/// O que o toast diz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpoDoToast {
    /// A mensagem nova (5.3).
    Mensagem(ResumoDoToast),
    /// A resposta de outra pessoa numa postagem (WS 64, 5.9): "<nome> respondeu a uma postagem".
    /// Sem o `nome` (quem não está nos contatos), "Usuário <id>", como o Kotlin.
    RespostaDePostagem { nome: Option<String>, usuario_id: i64 },
}

/// Um toast da conversa: um só por conversa, e o novo troca o anterior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastDeMensagem {
    pub conversa_id: i64,
    /// A mensagem avisada: a chave que impede o WS 2 repetido de repetir o toast (S3, S47).
    /// `None` na resposta a uma postagem, que não fica no banco.
    pub mensagem_id: Option<i64>,
    /// Na mensagem, o nome completo de quem mandou (o do contato; sem ele, o primeiro nome que
    /// vem na mensagem); na resposta a uma postagem, o nome do grupo. `None`: "Nova mensagem" e
    /// "Grupo", como o web.
    pub titulo: Option<String>,
    pub corpo: CorpoDoToast,
    /// A hora da mensagem (a da resposta, a da chegada), em UTC: a tela mostra no fuso local.
    pub quando: OffsetDateTime,
    /// A foto de quem mandou (ou a do grupo), já no cache de anexos; `None`: o ícone do app.
    pub avatar: Option<PathBuf>,
}

/// Por que o toast aberto fecha (5.5, NOT-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDoFechamento {
    /// O contador da conversa zerou: lida aqui, no "Marcar como lida" ou em outro aparelho
    /// (percebida ao recarregar a lista, S43).
    Lida,
    Arquivada,
    /// A conversa saiu da lista (saí do grupo, ela foi apagada).
    ForaDaLista,
    /// A conversa foi aberta na tela.
    Aberta,
    /// A sessão acabou (o 401, o vencimento, o "Sair da conta").
    FimDaSessao,
}

/// O toast aberto de uma conversa, com o contador dela da última vez que a lista foi vista.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastAberto {
    pub conversa_id: i64,
    /// As não lidas da conversa na lista; `None` se ela não estava na lista.
    pub nao_lidas: Option<i32>,
}

impl ToastAberto {
    /// O toast que acabou de abrir, com as `conversas` de agora.
    pub fn novo(conversa_id: i64, conversas: &[Conversa]) -> Self {
        Self {
            conversa_id,
            nao_lidas: conversas.iter().find(|c| c.id == conversa_id).map(|c| c.nao_lidas),
        }
    }

    /// A lista mudou: o motivo, se o toast fecha, e o contador anotado para a próxima vez.
    ///
    /// - a conversa arquivada fecha;
    /// - o contador que **passa** a zero fecha. O toast da resposta a uma postagem numa conversa
    ///   já sem não lidas não fecha na mesma hora: fecha quando ela for aberta, arquivada ou
    ///   tiver outra mensagem lida;
    /// - a conversa que estava na lista e saiu fecha. A que não estava (a lista ainda sem ela)
    ///   fica.
    pub fn ao_mudar_a_lista(&mut self, conversas: &[Conversa]) -> Option<MotivoDoFechamento> {
        let Some(conversa) = conversas.iter().find(|c| c.id == self.conversa_id) else {
            return self.nao_lidas.is_some().then_some(MotivoDoFechamento::ForaDaLista);
        };
        if conversa.arquivada() {
            return Some(MotivoDoFechamento::Arquivada);
        }
        let antes = self.nao_lidas.replace(conversa.nao_lidas);
        let zerou = conversa.nao_lidas <= 0 && antes.is_some_and(|n| n > 0);
        zerou.then_some(MotivoDoFechamento::Lida)
    }
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;
    use crate::conversa::TipoConversa;
    use crate::mensagem::{Conteudo, StatusTranscricao};

    fn conteudo(tipo: TipoConteudo, ordem: i32, texto: &str) -> Conteudo {
        Conteudo {
            id: None,
            ordem,
            tipo,
            conteudo: texto.to_owned(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id: 100,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: datetime!(2026-11-15 12:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            conteudos,
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    fn conversa(id: i64, nao_lidas: i32, arquivada: bool) -> Conversa {
        Conversa {
            id,
            tipo: TipoConversa::Grupo,
            descricao: None,
            nome: None,
            destinatario_id: None,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas,
            fixada_ordem: None,
            arquivada_em: arquivada.then_some(datetime!(2026-11-15 12:00 UTC)),
            avatar_url: None,
            emoji: None,
            chamada: false,
        }
    }

    #[test]
    fn o_resumo_e_o_do_web_pelo_tipo_do_primeiro_conteudo() {
        let casos = [
            (TipoConteudo::Imagem, ResumoDoToast::Imagem),
            (TipoConteudo::GravacaoAudio, ResumoDoToast::GravacaoDeAudio),
            (TipoConteudo::Audio, ResumoDoToast::Audio),
            (TipoConteudo::Figurinha, ResumoDoToast::Figurinha),
            (TipoConteudo::Enquete, ResumoDoToast::Votacao),
            (TipoConteudo::Localizacao, ResumoDoToast::Localizacao),
            (TipoConteudo::Arquivo, ResumoDoToast::Arquivo),
            (TipoConteudo::Chamada, ResumoDoToast::Arquivo),
            (TipoConteudo::Desconhecido, ResumoDoToast::Arquivo),
        ];
        for (tipo, resumo) in casos {
            assert_eq!(
                resumo_do_toast(&mensagem(vec![conteudo(tipo, 1, "x")])),
                resumo,
                "{tipo:?}"
            );
        }
        assert_eq!(resumo_do_toast(&mensagem(Vec::new())), ResumoDoToast::Vazio);
    }

    #[test]
    fn o_texto_vai_resumido_com_a_mencao_e_o_codigo() {
        let texto = "oi @[Ana Souza](7), olha:\n```rust\nfn main() {}\n```";
        assert_eq!(
            resumo_do_toast(&mensagem(vec![conteudo(TipoConteudo::Texto, 1, texto)])),
            ResumoDoToast::Texto("oi @Ana Souza, olha: Código (rust)".into())
        );
    }

    #[test]
    fn vale_o_conteudo_de_menor_ordem() {
        let conteudos = vec![
            conteudo(TipoConteudo::Texto, 2, "legenda"),
            conteudo(TipoConteudo::Imagem, 1, "a"),
        ];
        assert_eq!(resumo_do_toast(&mensagem(conteudos)), ResumoDoToast::Imagem);
    }

    #[test]
    fn o_identificador_do_avatar_vem_do_fim_do_caminho_e_e_validado() {
        let id = "a".repeat(64);
        let url = UrlAssinada::new(format!(
            "https://s3.dev.test/conversa/usuario/2026-11-15/{id}?X-Amz-Signature=abc"
        ));
        assert_eq!(identificador_do_avatar(&url), Some(id));
        for ruim in [
            "https://s3.dev.test/conversa/usuario/../segredo",
            "https://s3.dev.test/conversa/usuario/ABC",
            "",
        ] {
            assert_eq!(identificador_do_avatar(&UrlAssinada::new(ruim)), None, "{ruim}");
        }
    }

    #[test]
    fn fecha_quando_o_contador_passa_a_zero() {
        let mut aberto = ToastAberto::novo(1, &[conversa(1, 2, false)]);
        assert_eq!(aberto.ao_mudar_a_lista(&[conversa(1, 1, false)]), None);
        assert_eq!(
            aberto.ao_mudar_a_lista(&[conversa(1, 0, false)]),
            Some(MotivoDoFechamento::Lida)
        );
    }

    #[test]
    fn a_resposta_de_postagem_sem_nao_lidas_nao_fecha_na_mesma_hora() {
        let mut aberto = ToastAberto::novo(1, &[conversa(1, 0, false)]);
        assert_eq!(aberto.ao_mudar_a_lista(&[conversa(1, 0, false)]), None);
        // Chegou outra e foi lida: fecha.
        assert_eq!(aberto.ao_mudar_a_lista(&[conversa(1, 1, false)]), None);
        assert_eq!(
            aberto.ao_mudar_a_lista(&[conversa(1, 0, false)]),
            Some(MotivoDoFechamento::Lida)
        );
    }

    #[test]
    fn fecha_ao_arquivar_e_ao_sair_da_lista() {
        let mut aberto = ToastAberto::novo(1, &[conversa(1, 1, false)]);
        assert_eq!(
            aberto.ao_mudar_a_lista(&[conversa(1, 1, true)]),
            Some(MotivoDoFechamento::Arquivada)
        );
        let mut aberto = ToastAberto::novo(1, &[conversa(1, 1, false)]);
        assert_eq!(
            aberto.ao_mudar_a_lista(&[conversa(2, 1, false)]),
            Some(MotivoDoFechamento::ForaDaLista)
        );
        // A que ainda não estava na lista fica até aparecer nela.
        let mut aberto = ToastAberto::novo(1, &[]);
        assert_eq!(aberto.ao_mudar_a_lista(&[conversa(2, 1, false)]), None);
        assert_eq!(aberto.ao_mudar_a_lista(&[conversa(1, 1, false)]), None);
        assert_eq!(
            aberto.ao_mudar_a_lista(&[conversa(1, 0, false)]),
            Some(MotivoDoFechamento::Lida)
        );
    }
}

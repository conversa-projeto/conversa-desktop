//! O chat de uma ligação, só para ler (TODO 6.29, FC-727, CHA-26, MSG-13, CHA-22; W
//! `ChatDaChamada.vue`, `BolhaChamada.vue`, `ChamadaHistorico.vue`).
//!
//! Como no web, o "Ver chat da chamada" (na bolha, pelo `chat_chamada_id` do conteúdo; no
//! histórico, pelo `conversa_chat_id`) **expande o chat dentro da bolha e da linha**, só para ler:
//! quem, quando e as mensagens, em texto (os anexos pelo tipo e pelo nome), "Ninguém escreveu no
//! chat da chamada." quando está vazio, "Esconder o chat da chamada" e "Abrir o chat completo",
//! que abre o grupo na janela principal (registro `2026-11-28-30`). As mensagens vêm uma vez por
//! chat (o `GET /mensagens`, as 100 últimas, como o `LIMITE` do web) e ficam guardadas até o fim
//! da sessão. A bolha cresce pela medida da lista (ela mede a linha de novo); a linha do
//! histórico, pela altura a mais que o app mede e põe no `sizes`. O servidor só manda os dois
//! identificadores para quem é membro do grupo (doc 01 §9.7, §9.8): sem eles, nada aparece.
//!
//! A janela pequena só de leitura (o `frmChatDaLigacao`, de 2026-11-27, com o próprio chat do
//! app) continua no código, sem quem a abra (o pedido 23 ao Aylis ficou sem precisar).
//!
//! As regras estão aqui; o que mexe nos componentes, no [`ligacao`].

pub mod ligacao;

use conversa_modelo::chat::{ResumoCitacao, hora_no_fuso};
use conversa_modelo::mensagem::{Mensagem, TipoConteudo};
use conversa_rede::ConversaApi;
use time::{OffsetDateTime, UtcOffset};

use crate::telas::chat::MensagensDoChat;
use crate::telas::chat::citacao::texto_da_citacao;

/// Quantas mensagens o chat expandido lê (W `ChatDaChamada.vue`, o `LIMITE`).
pub const LIMITE: u32 = 100;

/// O chat de uma ligação expandido na bolha ou na linha (W `ChatDaChamada.vue`).
#[derive(Debug, Clone, PartialEq)]
pub enum ChatExpandido {
    Carregando,
    Erro,
    /// As mensagens, da mais antiga para a mais nova.
    Pronto(Vec<Mensagem>),
}

/// As mensagens que aparecem (W `visiveis`): sem as apagadas e sem as vazias.
pub fn visiveis(mensagens: &[Mensagem]) -> impl Iterator<Item = &Mensagem> {
    mensagens
        .iter()
        .filter(|m| m.excluida_em.is_none() && !m.conteudos.is_empty())
}

/// As linhas do conteúdo de uma mensagem, na ordem: o texto como foi escrito (aparado) e, nos
/// anexos, o tipo e o nome ("Arquivo · nota.pdf").
pub fn linhas_da_mensagem(mensagem: &Mensagem) -> Vec<String> {
    let mut conteudos: Vec<_> = mensagem.conteudos.iter().collect();
    conteudos.sort_by_key(|c| c.ordem);
    conteudos
        .into_iter()
        .filter_map(|c| match c.tipo {
            TipoConteudo::Texto => {
                let texto = c.conteudo.trim();
                (!texto.is_empty()).then(|| texto.to_owned())
            }
            tipo => {
                let nome = texto_da_citacao(&ResumoCitacao::Tipo(tipo));
                let arquivo = c.nome.trim();
                Some(if arquivo.is_empty() {
                    nome
                } else {
                    format!("{nome} · {arquivo}")
                })
            }
        })
        .collect()
}

/// O texto do chat expandido: "Carregando o chat...", a falha, o vazio ou, por mensagem, quem e
/// quando ("Ana Souza · 19:40") e as linhas dela, com uma linha em branco entre as mensagens.
pub fn texto_do_chat(chat: &ChatExpandido, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> String {
    let mensagens = match chat {
        ChatExpandido::Carregando => return aylis::tr("Carregando o chat..."),
        ChatExpandido::Erro => return aylis::tr("Não foi possível carregar o chat"),
        ChatExpandido::Pronto(mensagens) => mensagens,
    };
    let blocos: Vec<String> = visiveis(mensagens)
        .map(|m| {
            let quando = hora_no_fuso(m.inserida, fuso(m.inserida));
            let mut bloco = format!("{} · {quando}", m.remetente);
            for linha in linhas_da_mensagem(m) {
                bloco.push('\n');
                bloco.push_str(&linha);
            }
            bloco
        })
        .collect();
    if blocos.is_empty() {
        return aylis::tr("Ninguém escreveu no chat da chamada.");
    }
    blocos.join("\n\n")
}

/// O texto do botão que expande e recolhe (W `BolhaChamada`).
pub fn texto_do_alternar(expandido: bool) -> String {
    if expandido {
        aylis::tr("Esconder o chat da chamada")
    } else {
        aylis::tr("Ver chat da chamada")
    }
}

/// Lê o chat `conversa_id` (no runtime do núcleo): as [`LIMITE`] últimas, só as do servidor.
pub async fn carregar(api: ConversaApi, conversa_id: i64) -> ChatExpandido {
    match api.mensagens(conversa_id, 0, LIMITE, 0).await {
        Ok(lista) => ChatExpandido::Pronto(
            lista
                .into_iter()
                .filter(|dto| dto.tem_id_do_servidor())
                .map(|dto| dto.para_modelo())
                .collect(),
        ),
        Err(erro) => {
            tracing::info!(conversa_id, "o chat da ligação não veio: {}", erro.para_registro());
            ChatExpandido::Erro
        }
    }
}

/// O chat está vazio: a primeira carga terminou e não veio nenhuma mensagem com conteúdo (as
/// apagadas não contam, como o `visiveis` do web).
pub fn ninguem_escreveu(mensagens: &MensagensDoChat) -> bool {
    mensagens.carregou
        && mensagens
            .lista
            .iter()
            .all(|m| m.excluida_em.is_some() || m.conteudos.is_empty())
}

/// O botão "Ver chat da chamada" da bolha e do histórico só aparece com o chat (o identificador
/// válido que o servidor manda só para quem é membro).
pub fn tem_chat(chat_id: Option<i64>) -> Option<i64> {
    chat_id.filter(|id| *id > 0)
}

#[cfg(test)]
mod testes {
    use std::sync::Arc;

    use conversa_modelo::mensagem::{Conteudo, StatusTranscricao};
    use time::macros::datetime;

    use super::*;

    #[test]
    fn so_o_identificador_valido_mostra_o_botao() {
        assert_eq!(tem_chat(Some(15)), Some(15));
        assert_eq!(tem_chat(Some(0)), None);
        assert_eq!(tem_chat(Some(-3)), None);
        assert_eq!(tem_chat(None), None);
    }

    #[test]
    fn vazio_so_depois_da_primeira_carga() {
        let mut m = MensagensDoChat::default();
        assert!(!ninguem_escreveu(&m), "ainda carregando");
        m.carregou = true;
        assert!(ninguem_escreveu(&m));
        m.lista = Arc::new(Vec::new());
        assert!(ninguem_escreveu(&m));
    }

    fn conteudo(ordem: i32, tipo: TipoConteudo, texto: &str, nome: &str) -> Conteudo {
        Conteudo {
            id: None,
            ordem,
            tipo,
            conteudo: texto.into(),
            nome: nome.into(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(id: i64, remetente: &str, inserida: OffsetDateTime, conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 8,
            remetente: remetente.into(),
            conversa_id: 15,
            inserida,
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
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

    #[test]
    fn o_texto_do_chat_diz_quem_quando_e_o_que() {
        let utc = |_: OffsetDateTime| UtcOffset::UTC;
        let mut apagada = mensagem(
            3,
            "Ana",
            datetime!(2026-11-27 14:02 UTC),
            vec![conteudo(1, TipoConteudo::Texto, "sumiu", "")],
        );
        apagada.excluida_em = Some(datetime!(2026-11-27 14:03 UTC));
        let lista = vec![
            mensagem(
                1,
                "Ana",
                datetime!(2026-11-27 14:00 UTC),
                vec![
                    conteudo(2, TipoConteudo::Arquivo, "abc", "nota.pdf"),
                    conteudo(1, TipoConteudo::Texto, "  Oi  ", ""),
                ],
            ),
            mensagem(2, "Bruno", datetime!(2026-11-27 14:01 UTC), Vec::new()),
            apagada,
            mensagem(
                4,
                "Bruno",
                datetime!(2026-11-27 14:05 UTC),
                vec![conteudo(1, TipoConteudo::Imagem, "def", "")],
            ),
        ];
        assert_eq!(
            texto_do_chat(&ChatExpandido::Pronto(lista), utc),
            "Ana · 14:00\nOi\nArquivo · nota.pdf\n\nBruno · 14:05\nImagem"
        );
    }

    #[test]
    fn o_texto_do_chat_sem_mensagens_carregando_e_na_falha() {
        let utc = |_: OffsetDateTime| UtcOffset::UTC;
        assert_eq!(
            texto_do_chat(&ChatExpandido::Pronto(Vec::new()), utc),
            "Ninguém escreveu no chat da chamada."
        );
        assert_eq!(texto_do_chat(&ChatExpandido::Carregando, utc), "Carregando o chat...");
        assert_eq!(
            texto_do_chat(&ChatExpandido::Erro, utc),
            "Não foi possível carregar o chat"
        );
        assert_eq!(texto_do_alternar(false), "Ver chat da chamada");
        assert_eq!(texto_do_alternar(true), "Esconder o chat da chamada");
    }
}

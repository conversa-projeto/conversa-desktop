//! O chat de uma ligação, só para ler (TODO 6.29, FC-727, CHA-26, MSG-13, CHA-22; W
//! `ChatDaChamada.vue`, `BolhaChamada.vue`, `ChamadaHistorico.vue`).
//!
//! O web expande o chat dentro da mensagem da ligação e da linha do histórico. Aqui, o "Ver chat
//! da chamada" (na bolha, pelo `chat_chamada_id` do conteúdo; no histórico, pelo
//! `conversa_chat_id`) abre uma janela pequena, só de leitura, com **o próprio chat do app** (a
//! lista, com os conteúdos como no chat: imagens, áudios, arquivos, código), sem o cabeçalho e sem
//! o campo; "Ninguém escreveu no chat da chamada." quando ele está vazio; e "Abrir o chat completo",
//! que abre o grupo na janela principal. A linha da bolha e a do histórico não mudam de altura (a
//! lista do histórico tem as alturas fixas, e a bolha mede a linha numa cópia: crescer com uma
//! lista dentro pediria a medida de dentro, que fica para depois). O servidor só manda os dois
//! identificadores para quem é membro do grupo (doc 01 §9.7, §9.8): sem eles, nada aparece.
//!
//! As regras estão aqui; o que mexe nos componentes, no [`ligacao`].

pub mod ligacao;

use crate::telas::chat::MensagensDoChat;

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
}

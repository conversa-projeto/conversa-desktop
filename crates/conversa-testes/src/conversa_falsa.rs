//! Uma conversa com muitas mensagens no servidor falso (TODO 3.3): o `GET /api/mensagens` dela
//! respondido como o servidor responde (doc 01 §10.4; `src/mensagens.ts` do servidor):
//! - pela posição da referência na ordem da conversa (aqui, a do id: cada mensagem é um minuto
//!   depois da anterior);
//! - as prévias **até** a referência e as seguintes **a partir** dela, com ela junto;
//! - no máximo 100 de cada lado, sempre da mais antiga para a mais nova;
//! - sem referência, as prévias são as mais recentes, e as seguintes, as mais antigas.
//!
//! As mensagens são a `1` (a mais antiga) até a `total`, alternando entre a conta da *fixture* do
//! login (7, a Ana) e o Bruno (8); a cada sete, uma com o texto comprido (a bolha mais alta).

use crate::servidor_http::{RequisicaoRecebida, RespostaFalsa};

/// O máximo que o servidor devolve por pedido (`limit 100`).
const MAXIMO: usize = 100;

/// O texto comprido das mensagens múltiplas de 7 (quebra em várias linhas na bolha).
const COMPRIDO: &str = "Este é um texto comprido para a bolha quebrar em várias linhas: a lista mede cada \
    uma pelo próprio conteúdo, e a altura dela muda a soma das posições de todas as que vêm depois.";

/// A conversa `conversa_id` com as mensagens `1..=total` no servidor falso.
#[derive(Debug, Clone)]
pub struct ConversaFalsa {
    pub conversa_id: i64,
    pub total: i64,
}

impl ConversaFalsa {
    /// Até 1 439 mensagens: uma por minuto, no mesmo dia.
    pub fn new(conversa_id: i64, total: i64) -> Self {
        assert!(
            (1..1440).contains(&total),
            "até 1 439 mensagens (uma por minuto, num dia)"
        );
        Self { conversa_id, total }
    }

    /// O texto da mensagem `n`.
    pub fn texto(n: i64) -> String {
        if n % 7 == 0 {
            format!("Mensagem {n}. {COMPRIDO}")
        } else {
            format!("Mensagem {n}")
        }
    }

    /// Quem mandou a mensagem `n`: a Ana (7) nas pares, o Bruno (8) nas ímpares.
    pub fn remetente(n: i64) -> i64 {
        if n % 2 == 0 { 7 } else { 8 }
    }

    /// A mensagem `n` como o `GET /mensagens` manda.
    pub fn mensagem(&self, n: i64) -> serde_json::Value {
        let (remetente_id, remetente) = if Self::remetente(n) == 7 {
            (7, "Ana")
        } else {
            (8, "Bruno")
        };
        serde_json::json!({
            "id": n,
            "remetente_id": remetente_id,
            "remetente": remetente,
            "conversa_id": self.conversa_id,
            "inserida": format!("2026-11-01T{:02}:{:02}:00.000Z", n / 60, n % 60),
            "recebida": true,
            "visualizada": true,
            "conteudos": [{"id": 10_000 + n, "ordem": 1, "tipo": 1, "conteudo": Self::texto(n)}],
        })
    }

    /// Os ids que o `GET /mensagens` devolve com estes parâmetros (em ordem crescente).
    pub fn ids(&self, referencia: i64, previas: usize, seguintes: usize) -> Vec<i64> {
        let todas = 1..=self.total;
        if previas == 0 && seguintes == 0 {
            return match referencia {
                0 => vec![self.total],
                r if todas.contains(&r) => vec![r],
                _ => Vec::new(),
            };
        }
        if referencia != 0 && !todas.contains(&referencia) {
            return Vec::new();
        }
        let mut ids = Vec::new();
        if previas > 0 {
            let ate = if referencia == 0 { self.total } else { referencia };
            let de = (ate - previas.min(MAXIMO) as i64 + 1).max(1);
            ids.extend(de..=ate);
        }
        if seguintes > 0 {
            let de = if referencia == 0 { 1 } else { referencia };
            let ate = (de + seguintes.min(MAXIMO) as i64 - 1).min(self.total);
            ids.extend(de..=ate);
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// Para o despachante do [`crate::ServidorHttpFalso`]: o `GET /api/mensagens` desta conversa;
    /// o resto, `None`.
    pub fn responder(&self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        if r.metodo != "GET" || r.caminho() != "/api/mensagens" {
            return None;
        }
        if r.parametro("conversa")?.parse::<i64>().ok()? != self.conversa_id {
            return None;
        }
        let numero = |nome: &str| r.parametro(nome).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        let ids = self.ids(
            numero("mensagemreferencia"),
            usize::try_from(numero("mensagensprevias")).unwrap_or(0),
            usize::try_from(numero("mensagensseguintes")).unwrap_or(0),
        );
        let lista: Vec<serde_json::Value> = ids.into_iter().map(|n| self.mensagem(n)).collect();
        Some(RespostaFalsa::json(200, &serde_json::Value::Array(lista).to_string()))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn responde_como_o_servidor() {
        let c = ConversaFalsa::new(42, 200);
        assert_eq!(c.ids(0, 0, 0), [200], "sem nada: a última");
        assert_eq!(c.ids(0, 80, 0), (121..=200).collect::<Vec<_>>(), "as 80 mais recentes");
        assert_eq!(
            c.ids(121, 60, 0),
            (62..=121).collect::<Vec<_>>(),
            "60 até a referência, com ela"
        );
        assert_eq!(c.ids(3, 60, 0), [1, 2, 3], "o começo: menos que o pedido");
        assert_eq!(c.ids(190, 0, 60), (190..=200).collect::<Vec<_>>());
        assert_eq!(c.ids(10, 2, 2), [9, 10, 11], "a referência uma vez só");
        assert_eq!(c.ids(0, 500, 0).len(), 100, "no máximo 100");
        assert_eq!(
            c.ids(0, 0, 3),
            [1, 2, 3],
            "sem referência, as seguintes são as mais antigas"
        );
        assert!(c.ids(999, 10, 0).is_empty(), "a referência que não existe");
    }
}

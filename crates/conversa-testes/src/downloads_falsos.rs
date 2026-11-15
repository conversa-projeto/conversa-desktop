//! O download dos anexos, falso (TODO 4.7 e 4.10): as duas rotas que o `DownloadsRepositorio` usa,
//! como o servidor e o MinIO respondem (doc 01 §8.3), pelo despachante do [`ServidorHttpFalso`]:
//! - `GET /api/anexo?identificador=` → `{url}` (o 404 do anexo que não há), com a assinatura
//!   `s<n>` de cada pedido;
//! - `GET /storage/conversa/<identificador>?X-Amz-Signature=s<n>`: os bytes guardados (o 403 do
//!   MinIO com a assinatura que ele não deu).
//!
//! Quem guarda dá o identificador (o SHA-256 dos bytes, que o download confere: o
//! `conversa_dados::resumir` de um arquivo). O [`DownloadsFalsos::segurar`] faz o MinIO demorar
//! (a bolha "carregando").
//!
//! Uso: `servidor.despachar(move |r| downloads.responder(r).or_else(|| sincronizacao_vazia(r)))`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::servidor_http::{RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};

/// Onde ficam os objetos no armazenamento falso.
const OBJETOS: &str = "/storage/conversa/";

#[derive(Default)]
struct EstadoDosDownloads {
    objetos: HashMap<String, Vec<u8>>,
    assinadas: u32,
    /// Quantas vezes cada objeto foi entregue.
    entregues: HashMap<String, usize>,
    atraso: Option<Duration>,
}

/// O download falso (clonar é barato: o mesmo estado).
#[derive(Clone)]
pub struct DownloadsFalsos {
    base: String,
    estado: Arc<Mutex<EstadoDosDownloads>>,
}

impl DownloadsFalsos {
    /// As rotas no `servidor` (só o endereço dele: o despachante é de quem chama).
    pub fn novo(servidor: &ServidorHttpFalso) -> Self {
        Self {
            base: servidor.url(""),
            estado: Arc::default(),
        }
    }

    fn estado(&self) -> MutexGuard<'_, EstadoDosDownloads> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Guarda os `bytes` do anexo `identificador` (o SHA-256 deles, em hexadecimal minúsculo).
    pub fn guardar(&self, identificador: &str, bytes: Vec<u8>) {
        self.estado().objetos.insert(identificador.to_owned(), bytes);
    }

    /// O MinIO passa a demorar `atraso` para entregar (`None`: na hora).
    pub fn segurar(&self, atraso: Option<Duration>) {
        self.estado().atraso = atraso;
    }

    /// Quantas vezes o objeto `identificador` foi entregue.
    pub fn entregues(&self, identificador: &str) -> usize {
        self.estado().entregues.get(identificador).copied().unwrap_or(0)
    }

    /// A resposta das rotas do download, ou `None` para as outras.
    pub fn responder(&self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        if r.metodo != "GET" {
            return None;
        }
        let mut estado = self.estado();
        if r.caminho() == "/api/anexo" {
            let identificador = r.parametro("identificador")?;
            if !estado.objetos.contains_key(&identificador) {
                return Some(RespostaFalsa::json(404, r#"{"error":"Anexo não encontrado"}"#));
            }
            estado.assinadas += 1;
            let url = format!(
                "{}{OBJETOS}{identificador}?X-Amz-Expires=600&X-Amz-Signature=s{}",
                self.base, estado.assinadas
            );
            return Some(RespostaFalsa::json(200, &serde_json::json!({ "url": url }).to_string()));
        }
        let identificador = r.caminho().strip_prefix(OBJETOS)?.to_owned();
        let assinatura: u32 = r.parametro("X-Amz-Signature")?.strip_prefix('s')?.parse().ok()?;
        if assinatura == 0 || assinatura > estado.assinadas {
            let corpo = "<Error><Code>AccessDenied</Code><Message>Invalid signature</Message></Error>";
            return Some(RespostaFalsa::com_corpo(
                403,
                "application/xml",
                corpo.as_bytes().to_vec(),
            ));
        }
        let objeto = estado.objetos.get(&identificador)?.clone();
        *estado.entregues.entry(identificador).or_default() += 1;
        let resposta = RespostaFalsa::com_corpo(200, "application/octet-stream", objeto);
        Some(match estado.atraso {
            Some(atraso) => resposta.com_atraso(atraso),
            None => resposta,
        })
    }
}

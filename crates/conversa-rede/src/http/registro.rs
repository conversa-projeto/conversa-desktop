//! A linha de cada requisição no registro do app (≈ K `RegistroHttp.kt`): o método, o endereço sem
//! segredos, o status ou a falha, o tempo e os tamanhos. Nunca os cabeçalhos nem o corpo.
//!
//! O `reqwest` não conta as etapas da conexão (DNS, TCP, TLS) como o `EventListener` do OkHttp: a
//! linha fica com o tempo total. O certificado recusado tem a linha própria (`tls.rs`).

use std::time::Instant;

use reqwest::{Method, Url};

use super::falha::FalhaHttp;

/// Até quantos caracteres de um valor numérico da *query* vão para o registro.
const MAXIMO_VALOR: usize = 60;

/// O endereço como vai para o registro: o esquema, o servidor, a porta (se não for a padrão) e o
/// caminho, com o nome de cada parâmetro e o valor só quando é número, lista de números ou
/// `true`/`false`. O texto pesquisado e as assinaturas das URLs de anexo viram `…`. Sem o usuário
/// e a senha da URL e sem o fragmento.
pub fn resumo_da_url(url: &Url) -> String {
    let mut texto = format!("{}://{}", url.scheme(), url.host_str().unwrap_or("?"));
    if let Some(porta) = url.port() {
        texto.push_str(&format!(":{porta}"));
    }
    texto.push_str(url.path());
    let pares: Vec<String> = url
        .query_pairs()
        .map(|(nome, valor)| {
            let visivel = if valor.is_empty() {
                String::new()
            } else if valor_visivel(&valor) {
                cortar(&valor)
            } else {
                "…".to_string()
            };
            format!("{nome}={visivel}")
        })
        .collect();
    if !pares.is_empty() {
        texto.push('?');
        texto.push_str(&pares.join("&"));
    }
    texto
}

/// Números, listas de números e sim/não. O resto (busca, assinatura, nomes) fica de fora.
fn valor_visivel(valor: &str) -> bool {
    valor == "true" || valor == "false" || valor.chars().all(|c| c.is_ascii_digit() || c == '-' || c == ',')
}

fn cortar(valor: &str) -> String {
    if valor.chars().count() <= MAXIMO_VALOR {
        return valor.to_string();
    }
    let mut cortado: String = valor.chars().take(MAXIMO_VALOR).collect();
    cortado.push('…');
    cortado
}

/// "512 B", "2,3 kB", "4,1 MB".
pub fn tamanho(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    if bytes < KB {
        return format!("{bytes} B");
    }
    // Precisão de exibição: a conversão para f64 perde só depois de 2^53 bytes.
    #[allow(clippy::cast_precision_loss)]
    let (valor, unidade) = if bytes < MB {
        (bytes as f64 / KB as f64, "kB")
    } else {
        (bytes as f64 / MB as f64, "MB")
    };
    format!("{valor:.1} {unidade}").replace('.', ",")
}

/// O que a linha de uma requisição que teve resposta junta até o fim do corpo.
#[derive(Debug)]
pub(crate) struct LinhaHttp {
    pub(crate) metodo: Method,
    pub(crate) url: String,
    pub(crate) status: u16,
    pub(crate) inicio: Instant,
    pub(crate) enviados: Option<u64>,
    pub(crate) recebidos: u64,
    /// Ex.: "2ª tentativa".
    pub(crate) observacao: Option<String>,
    /// O corpo de um 2xx que não se leu (prazo na leitura, JSON inesperado).
    pub(crate) falha: Option<String>,
}

impl LinhaHttp {
    pub(crate) fn registrar(&self) {
        let mut texto = format!(
            "{} {} → {} em {} ms",
            self.metodo,
            self.url,
            self.status,
            self.inicio.elapsed().as_millis()
        );
        acrescentar_tamanhos(&mut texto, self.enviados, self.recebidos);
        if let Some(observacao) = &self.observacao {
            texto.push_str(" · ");
            texto.push_str(observacao);
        }
        if let Some(falha) = &self.falha {
            texto.push_str(" ✗ ");
            texto.push_str(falha);
        }
        if self.falha.is_some() || self.status >= 500 {
            tracing::warn!("{texto}");
        } else if self.status >= 400 {
            tracing::info!("{texto}");
        } else {
            tracing::debug!("{texto}");
        }
    }
}

/// A linha de uma requisição que não teve resposta (não montou, não conectou, prazo).
pub(crate) fn registrar_falha(
    metodo: &Method,
    alvo: &str,
    falha: &FalhaHttp,
    inicio: Instant,
    observacao: Option<&str>,
) {
    let mut texto = format!("{metodo} {alvo} ✗ {falha} em {} ms", inicio.elapsed().as_millis());
    if let Some(observacao) = observacao {
        texto.push_str(" · ");
        texto.push_str(observacao);
    }
    tracing::warn!("{texto}");
}

fn acrescentar_tamanhos(texto: &mut String, enviados: Option<u64>, recebidos: u64) {
    if let Some(enviados) = enviados.filter(|&n| n > 0) {
        texto.push_str(" · enviou ");
        texto.push_str(&tamanho(enviados));
    }
    if recebidos > 0 {
        texto.push_str(" · recebeu ");
        texto.push_str(&tamanho(recebidos));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resumo(url: &str) -> String {
        resumo_da_url(&Url::parse(url).expect("url"))
    }

    #[test]
    fn endereco_com_numeros_e_sem_os_textos() {
        assert_eq!(
            resumo("https://10.0.5.78/api/mensagens?conversa=8&mensagemreferencia=1247&mensagensprevias=50"),
            "https://10.0.5.78/api/mensagens?conversa=8&mensagemreferencia=1247&mensagensprevias=50"
        );
        assert_eq!(
            resumo("http://localhost:8081/api/pesquisar?texto=reuni%C3%A3o%20amanh%C3%A3&conversa=0"),
            "http://localhost:8081/api/pesquisar?texto=…&conversa=0"
        );
        assert_eq!(
            resumo("https://s.exemplo.com/api/mensagens/status?conversa=8&mensagem=1,2,3"),
            "https://s.exemplo.com/api/mensagens/status?conversa=8&mensagem=1,2,3"
        );
        assert_eq!(
            resumo("https://s.exemplo.com/api/x?ativo=true&vazio="),
            "https://s.exemplo.com/api/x?ativo=true&vazio="
        );
        assert_eq!(resumo("https://[::1]:8443/api/x"), "https://[::1]:8443/api/x");
        assert_eq!(
            resumo("https://ana:segredo@s.exemplo.com/api/x#y"),
            "https://s.exemplo.com/api/x"
        );
        let longo = "1".repeat(70);
        assert_eq!(
            resumo(&format!("https://s/api/x?ids={longo}")),
            format!("https://s/api/x?ids={}…", "1".repeat(60))
        );
    }

    #[test]
    fn url_assinada_do_anexo_sem_a_assinatura() {
        let url = "https://s.exemplo.com/storage/conversa/abc.jpg?X-Amz-Algorithm=AWS4-HMAC-SHA256\
                   &X-Amz-Credential=AK%2F20261031&X-Amz-Date=20261031T154600Z&X-Amz-Expires=600\
                   &X-Amz-Signature=9f8e7d6c";
        assert_eq!(
            resumo(url),
            "https://s.exemplo.com/storage/conversa/abc.jpg?X-Amz-Algorithm=…&X-Amz-Credential=…\
             &X-Amz-Date=…&X-Amz-Expires=600&X-Amz-Signature=…"
        );
    }

    #[test]
    fn tamanhos_legiveis() {
        assert_eq!(tamanho(512), "512 B");
        assert_eq!(tamanho(2_355), "2,3 kB");
        assert_eq!(tamanho(4_300_000), "4,1 MB");
    }
}

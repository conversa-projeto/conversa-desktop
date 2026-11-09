use std::fmt::{self, Write as _};

use tracing::field::{Field, Visit};
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::layer::{Context, Layer};

use crate::{Nivel, Registro};

/// Campos que saem sempre como `***`, seja qual for o valor: conteúdo de mensagem, senha, token,
/// credenciais e SDP (o `CLAUDE.md` proíbe os quatro no registro). Comparação sem maiúsculas.
const CAMPOS_SENSIVEIS: &[&str] = &[
    "texto",
    "conteudo",
    "conteúdo",
    "corpo",
    "body",
    "senha",
    "password",
    "token",
    "authorization",
    "credencial",
    "credential",
    "segredo",
    "secret",
    "sdp",
];

/// A camada do `tracing` que escreve no [`Registro`] (≈ a `ArvoreDoRegistro` do Timber no Kotlin).
///
/// - Guarda do `DEBUG` para cima o que vem dos crates do app (`conversa*`) e do `INFO` para cima o
///   das bibliotecas (o `TRACE` nunca).
/// - A área da linha é o alvo do evento sem o `conversa_` (`conversa_rede::http` → `rede::http`).
/// - A mensagem e os campos passam pelo [`Sigilo`](crate::Sigilo); os campos de nome sensível
///   (`texto`, `conteudo`, `senha`, `token`, `sdp`…) saem como `***`.
pub struct CamadaDoRegistro {
    registro: Registro,
    ecoar: bool,
}

impl CamadaDoRegistro {
    pub(crate) fn new(registro: Registro, ecoar: bool) -> Self {
        Self { registro, ecoar }
    }

    fn guarda(metadados: &Metadata<'_>) -> bool {
        let do_app = metadados.target().starts_with("conversa");
        let minimo = if do_app { Level::DEBUG } else { Level::INFO };
        *metadados.level() <= minimo
    }
}

impl<S: Subscriber> Layer<S> for CamadaDoRegistro {
    fn enabled(&self, metadados: &Metadata<'_>, _: Context<'_, S>) -> bool {
        Self::guarda(metadados)
    }

    fn on_event(&self, evento: &Event<'_>, _: Context<'_, S>) {
        let metadados = evento.metadata();
        if !Self::guarda(metadados) {
            return;
        }
        let mut campos = Campos::default();
        evento.record(&mut campos);
        let alvo = metadados.target();
        let area = alvo.strip_prefix("conversa_").unwrap_or(alvo);
        let thread = std::thread::current();
        let nome_da_thread = thread
            .name()
            .map(str::to_string)
            .unwrap_or_else(|| format!("{:?}", thread.id()));
        let linha = self
            .registro
            .linha(Nivel::from(metadados.level()), area, &nome_da_thread, &campos.texto());
        if self.ecoar {
            eprintln!("{linha}");
        }
        self.registro.anotar(linha);
    }
}

/// A mensagem do evento e os outros campos, como `mensagem chave=valor chave=valor`.
#[derive(Default)]
struct Campos {
    mensagem: String,
    outros: String,
}

impl Campos {
    fn texto(&self) -> String {
        match (self.mensagem.is_empty(), self.outros.is_empty()) {
            (_, true) => self.mensagem.clone(),
            (true, false) => self.outros.clone(),
            (false, false) => format!("{} {}", self.mensagem, self.outros),
        }
    }

    fn anotar(&mut self, campo: &Field, valor: impl FnOnce(&mut String)) {
        if campo.name() == "message" {
            valor(&mut self.mensagem);
            return;
        }
        if !self.outros.is_empty() {
            self.outros.push(' ');
        }
        self.outros.push_str(campo.name());
        self.outros.push('=');
        if sensivel(campo.name()) {
            self.outros.push_str("***");
        } else {
            valor(&mut self.outros);
        }
    }
}

fn sensivel(nome: &str) -> bool {
    let nome = nome.to_lowercase();
    CAMPOS_SENSIVEIS
        .iter()
        .any(|s| nome == *s || nome.ends_with(&format!("_{s}")))
}

impl Visit for Campos {
    fn record_str(&mut self, campo: &Field, valor: &str) {
        self.anotar(campo, |s| s.push_str(valor));
    }

    fn record_debug(&mut self, campo: &Field, valor: &dyn fmt::Debug) {
        self.anotar(campo, |s| {
            let _ = write!(s, "{valor:?}");
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{ArquivosDoRegistro, Limites, Sigilo};
    use conversa_testes::RelogioControlado;
    use std::sync::Arc;
    use time::UtcOffset;
    use time::macros::datetime;
    use tracing_subscriber::layer::SubscriberExt;

    fn com_registro(teste: impl FnOnce(&Registro)) -> (Vec<String>, tempfile::TempDir) {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let relogio = RelogioControlado::em(datetime!(2026-11-09 15:00:00 UTC));
        let arquivos = ArquivosDoRegistro::new(
            pasta.path().to_path_buf(),
            Arc::new(relogio),
            |_| UtcOffset::UTC,
            Limites::default(),
        );
        let registro = Registro::novo(arquivos, Sigilo::new()).expect("registro");
        let assinante = tracing_subscriber::registry().with(registro.camada(false));
        tracing::subscriber::with_default(assinante, || teste(&registro));
        registro.descarregar();
        (registro.arquivos().ultimas_linhas(1000), pasta)
    }

    #[test]
    fn grava_o_evento_com_a_area_e_os_campos() {
        let (linhas, _pasta) = com_registro(|_| {
            tracing::info!(target: "conversa_rede::http", metodo = "GET", status = 200, ms = 41, "requisição");
        });
        assert_eq!(linhas.len(), 1, "{linhas:?}");
        let linha = &linhas[0];
        assert!(
            linha.starts_with("2026-11-09 15:00:00.000 +00:00 I/rede::http ["),
            "{linha}"
        );
        assert!(linha.ends_with("] requisição metodo=GET status=200 ms=41"), "{linha}");
    }

    #[test]
    fn campos_de_nome_sensivel_saem_escondidos() {
        let (linhas, _pasta) = com_registro(|_| {
            tracing::info!(target: "conversa_dados::envio", conversa_id = 8, texto = "oi, tudo bem?", "enviando");
            tracing::warn!(target: "conversa_sessao", token = %"eyJhbGciOi.payload.assinatura", senha = "segredo1", "login");
            tracing::debug!(target: "conversa_webrtc", ice_sdp = ?"v=0 o=- 1 2 IN IP4", "oferta");
        });
        let tudo = linhas.join("\n");
        for proibido in ["oi, tudo bem?", "eyJ", "segredo1", "v=0"] {
            assert!(!tudo.contains(proibido), "{proibido:?} vazou: {tudo}");
        }
        assert!(tudo.contains("conversa_id=8 texto=***"), "{tudo}");
        assert!(tudo.contains("token=*** senha=***"), "{tudo}");
        assert!(tudo.contains("ice_sdp=***"), "{tudo}");
    }

    #[test]
    fn so_do_debug_para_cima_e_bibliotecas_so_do_info() {
        let (linhas, _pasta) = com_registro(|_| {
            tracing::trace!(target: "conversa_rede", "detalhe demais");
            tracing::debug!(target: "conversa_rede", "do app");
            tracing::debug!(target: "hyper::proto", "ruído do hyper");
            tracing::info!(target: "rustls", "aviso da biblioteca");
        });
        let tudo = linhas.join("\n");
        assert!(
            !tudo.contains("detalhe demais") && !tudo.contains("ruído do hyper"),
            "{tudo}"
        );
        assert!(tudo.contains("D/rede [") && tudo.contains("do app"), "{tudo}");
        assert!(
            tudo.contains("I/rustls [") && tudo.contains("aviso da biblioteca"),
            "{tudo}"
        );
    }

    #[test]
    fn o_nome_do_campo_sensivel_vale_com_prefixo() {
        assert!(sensivel("Token"));
        assert!(sensivel("turn_credential"));
        assert!(sensivel("mensagem_texto"));
        assert!(!sensivel("conversa_id"));
        assert!(!sensivel("textos_carregados"));
    }
}

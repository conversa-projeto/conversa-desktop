//! Protótipo P2 na janela do P1 (TODO 0.6, último item): o resultado da rede chega à tela por
//! `Poster::post_to`, como vai ser no app (CLAUDE.md, "Threads": rede num runtime do tokio, em
//! thread própria; a volta à tela sempre pelo `post_to`; nenhum handler espera rede).
//!
//! Abre a janela principal e, numa thread com um runtime do tokio, faz
//! `GET {CONVERSA_SERVIDOR}/api/usuario/permissoes` **sem token**: a resposta esperada é 401. A
//! prova é o TLS com a CA do mkcert (sem desligar nada) e a volta à tela, não o login (esse está
//! no `ferramentas/prototipo-rede`). O resultado vai para o título da janela.
//!
//! ```text
//! cargo run -p conversa --example rede_na_janela                   # fica aberta
//! cargo run -p conversa --example rede_na_janela -- --fechar-em 5  # fecha 5 s depois do resultado
//! ```
//!
//! `CONVERSA_SERVIDOR` (padrão `https://localhost`). Com a feature `dev`, `AYLIS_SNAPSHOT=<pasta>`
//! grava o último quadro da janela em `<pasta>/frmPrincipal.png`.

use std::error::Error;
use std::time::Duration;

const SERVIDOR_PADRAO: &str = "https://localhost";

fn main() -> Result<(), Box<dyn Error>> {
    let fechar_em = ler_fechar_em()?;
    let servidor = std::env::var("CONVERSA_SERVIDOR").unwrap_or_else(|_| SERVIDOR_PADRAO.into());
    let servidor = servidor.trim_end_matches('/').to_owned();

    let mut app = conversa::app()?;
    let form = app
        .ui
        .find_path("frmPrincipal")
        .ok_or("o form principal não foi criado")?;
    app.ui.set_prop(form, "caption", "Conversa — consultando o servidor…")?;
    let poster = app.ui.poster();

    std::thread::Builder::new().name("rede".into()).spawn(move || {
        let texto = match consultar(&servidor) {
            Ok(status) => format!("Conversa — servidor: HTTP {status}"),
            Err(erro) => format!("Conversa — sem servidor: {erro}"),
        };
        eprintln!("[rede] resultado pronto; postando para a tela");
        poster.post_to(form, move |ui| {
            eprintln!("[tela] título: {texto}");
            let _ = ui.set_prop(form, "caption", texto);
        });
        if let Some(segundos) = fechar_em {
            std::thread::sleep(Duration::from_secs(segundos));
            poster.post_to(form, move |ui| {
                eprintln!("[tela] fechando ({segundos} s depois do resultado)");
                ui.close(form);
            });
        }
    })?;

    app.run()?;
    Ok(())
}

/// `--fechar-em N`: fecha a janela N segundos depois do resultado (para rodar sem ninguém olhando).
fn ler_fechar_em() -> Result<Option<u64>, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut fechar_em = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fechar-em" => {
                let valor = args.next().ok_or("--fechar-em pede o número de segundos")?;
                fechar_em = Some(
                    valor
                        .parse()
                        .map_err(|_| format!("--fechar-em: número inválido: {valor}"))?,
                );
            }
            outro => return Err(format!("argumento desconhecido: {outro}").into()),
        }
    }
    Ok(fechar_em)
}

/// Na thread de rede: o código HTTP de `GET /api/usuario/permissoes` sem token.
fn consultar(servidor: &str) -> Result<u16, String> {
    // O `ring` como provedor do rustls (o reqwest vem com `rustls-no-provider`). Se alguém já
    // instalou um, vale o que está lá.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("runtime do tokio: {e}"))?;
    runtime.block_on(async {
        let http = reqwest::Client::builder()
            .user_agent(concat!("conversa-desktop/rede_na_janela ", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| descrever(&e))?;
        let resposta = http
            .get(format!("{servidor}/api/usuario/permissoes"))
            .send()
            .await
            .map_err(|e| descrever(&e))?;
        Ok(resposta.status().as_u16())
    })
}

/// O erro com as causas (o do reqwest sozinho diz só "error sending request").
fn descrever(erro: &dyn Error) -> String {
    let mut texto = erro.to_string();
    let mut causa = erro.source();
    while let Some(c) = causa {
        texto.push_str(": ");
        texto.push_str(&c.to_string());
        causa = c.source();
    }
    texto
}

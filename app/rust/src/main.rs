//! Conversa: o ponto de entrada do desktop. Gerado pela IDE do Iron (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;
use std::time::Duration;

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_registro::{Registro, resumo_do_erro, resumo_do_erro_dyn};

/// Quanto o fim do app espera as tarefas do núcleo terminarem.
const ESPERA_NO_FIM: Duration = Duration::from_secs(2);

/// A ordem do começo (doc 07 D7, TODO 1.5): o registro, o `tokio`, o núcleo e, por último, o Iron
/// na thread principal. No fim, o contrário.
fn main() -> ExitCode {
    // O registro antes de tudo: o que der errado daqui em diante fica no arquivo.
    let registro = match Registro::iniciar() {
        Ok(registro) => Some(registro),
        Err(erro) => {
            eprintln!("Conversa: o registro do app não ligou: {erro}");
            None
        }
    };
    let saida = rodar(registro.clone());
    if let Some(registro) = registro {
        registro.descarregar();
    }
    saida
}

fn rodar(registro: Option<Registro>) -> ExitCode {
    // O tokio nas threads dele: rede, disco e o que espera nunca rodam na thread da tela.
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("tokio")
        .build()
    {
        Ok(rt) => rt,
        Err(erro) => {
            tracing::error!(erro = %resumo_do_erro(&erro), "o runtime do tokio não abriu");
            return ExitCode::FAILURE;
        }
    };
    // O núcleo: as preferências (o servidor salvo), o TLS do sistema e o cliente HTTP.
    let nucleo = match Nucleo::montar(rt.handle().clone(), ConfigDoNucleo::do_sistema(registro)) {
        Ok(nucleo) => nucleo,
        Err(erro) => {
            tracing::error!(%erro, "o núcleo não montou");
            rt.shutdown_timeout(ESPERA_NO_FIM);
            return ExitCode::FAILURE;
        }
    };
    let resultado = conversa::app_com(nucleo).and_then(|app| app.run());
    rt.shutdown_timeout(ESPERA_NO_FIM);
    match resultado {
        Ok(()) => {
            tracing::info!("o app fechou");
            ExitCode::SUCCESS
        }
        Err(erro) => {
            tracing::error!(erro = %resumo_do_erro_dyn(erro.as_ref()), "o app parou com erro");
            ExitCode::FAILURE
        }
    }
}

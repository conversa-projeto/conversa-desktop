//! As permissões do Windows no app (TODO 8.9, FC-806, CFG-04, NOT-06; doc 03 §7.9): o que o app
//! sabe do acesso ao microfone, à câmera e às notificações, e o **aviso no momento do uso** quando
//! o Windows bloqueia (gravar, fotografar, chamar e o toast).
//!
//! - **O leitor** fica atrás do `LeitorDasPermissoes` do `conversa-sistema`: o `main` põe o do
//!   Windows ([`crate::usar_os_aparelhos_do_sistema`]); os testes, o falso. Sem leitor, nada é
//!   conferido e nada bloqueia (o app tenta, e o erro é o de sempre).
//! - **A leitura** vai fora da thread da tela (o `spawn_blocking` do núcleo) e fica guardada no
//!   `Ui` ([`conferir`]): quando o chat abre, quando a aba Permissões do Windows aparece, depois de
//!   cada aviso e a cada toast. O uso pergunta ao que está guardado ([`avisar_se_bloqueado`]), sem
//!   esperar o Windows.
//! - **O aviso** é o diálogo do app, com "Abrir no Windows" (a página `ms-settings:` da permissão,
//!   pelo `AppLink` do Aylis) e "Agora não". O do toast sai uma vez por abertura do app (ele não
//!   aparece, e o aviso a cada mensagem seria pior que o silêncio).

use std::sync::Arc;

use aylis::controls::AppLink;
use aylis::prelude::*;
use conversa_modelo::permissoes_do_windows::{
    AcessoAoAparelho, AcessoAsNotificacoes, Bloqueio, PermissoesDoWindows, Uso,
};
use conversa_sistema::permissoes::LeitorDasPermissoes;

use crate::componentes::dialogos::{self, Confirmacao};

/// O leitor, a última leitura e se o aviso do toast já saiu (uma extensão do `Ui`).
#[derive(Default)]
struct PermissoesDoApp {
    leitor: Option<Arc<dyn LeitorDasPermissoes>>,
    conhecidas: PermissoesDoWindows,
    /// A leitura de agora: a que voltar de uma leitura anterior não entra.
    geracao: u64,
    toast_avisado: bool,
}

/// O leitor das permissões (o `main`: o do Windows; os testes: o falso), e já lê.
pub fn usar_o_leitor(ui: &mut Ui, leitor: Option<Arc<dyn LeitorDasPermissoes>>) {
    let app = ui.extension::<PermissoesDoApp>();
    app.leitor = leitor;
    app.conhecidas = PermissoesDoWindows::default();
    app.toast_avisado = false;
    conferir(ui);
}

/// O que o app sabe agora (a última leitura).
pub fn conhecidas(ui: &Ui) -> PermissoesDoWindows {
    ui.extension_ref::<PermissoesDoApp>()
        .map(|p| p.conhecidas)
        .unwrap_or_default()
}

/// Lê de novo, fora da thread da tela (sem o núcleo ou sem o leitor, nada).
pub fn conferir(ui: &mut Ui) {
    conferir_e(ui, |_, _| {});
}

/// Lê de novo, fora da thread da tela, e chama `depois` com a leitura, na tela. Sem o núcleo ou
/// sem o leitor, `depois` vem na hora com o que o app sabe.
pub fn conferir_e(ui: &mut Ui, depois: impl FnOnce(&mut Ui, PermissoesDoWindows) + Send + 'static) {
    let leitor = ui.extension_ref::<PermissoesDoApp>().and_then(|p| p.leitor.clone());
    let (Some(leitor), Some(nucleo)) = (leitor, crate::telas::nucleo(ui)) else {
        let atuais = conhecidas(ui);
        depois(ui, atuais);
        return;
    };
    let app = ui.extension::<PermissoesDoApp>();
    app.geracao += 1;
    let geracao = app.geracao;
    let poster = ui.poster();
    nucleo.rt().spawn_blocking(move || {
        let lidas = leitor.ler();
        poster.post(move |ui| {
            let app = ui.extension::<PermissoesDoApp>();
            if app.geracao == geracao {
                if app.conhecidas != lidas {
                    tracing::info!(
                        microfone = ?lidas.microfone,
                        camera = ?lidas.camera,
                        notificacoes = ?lidas.notificacoes,
                        "as permissões do Windows mudaram"
                    );
                }
                app.conhecidas = lidas;
            }
            depois(ui, lidas);
        });
    });
}

/// O título e o texto do aviso de cada bloqueio.
fn textos_do_aviso(bloqueio: Bloqueio) -> (String, String) {
    match bloqueio {
        Bloqueio::Microfone(acesso) => (
            aylis::tr("O Windows está bloqueando o microfone"),
            aylis::tr_with(
                "Para gravar áudios e falar nas chamadas, permita o acesso ao microfone nas Configurações do Windows: {0}.",
                &[&onde_bloqueia(acesso)],
            ),
        ),
        Bloqueio::Camera(acesso) => (
            aylis::tr("O Windows está bloqueando a câmera"),
            aylis::tr_with(
                "Para tirar fotos e aparecer nas chamadas de vídeo, permita o acesso à câmera nas Configurações do Windows: {0}.",
                &[&onde_bloqueia(acesso)],
            ),
        ),
        Bloqueio::Notificacoes(acesso) => (
            aylis::tr("As notificações do Conversa estão desligadas"),
            aylis::tr_with(
                "As mensagens novas não aparecem fora do app enquanto {0}. Ligue nas Configurações do Windows.",
                &[&motivo_das_notificacoes(acesso)],
            ),
        ),
    }
}

/// A chave do Windows que bloqueia o aparelho (o texto da tela do Windows).
pub fn onde_bloqueia(acesso: AcessoAoAparelho) -> String {
    match acesso {
        AcessoAoAparelho::BloqueadoNoComputador => aylis::tr("o acesso está desligado para este computador"),
        AcessoAoAparelho::BloqueadoParaOsApps => aylis::tr("os aplicativos não podem acessar"),
        AcessoAoAparelho::BloqueadoParaAreaDeTrabalho => {
            aylis::tr("os aplicativos da área de trabalho não podem acessar")
        }
        AcessoAoAparelho::Permitido | AcessoAoAparelho::NaoConferido => String::new(),
    }
}

/// Por que as notificações não aparecem.
pub fn motivo_das_notificacoes(acesso: AcessoAsNotificacoes) -> String {
    match acesso {
        AcessoAsNotificacoes::DesligadasParaOApp => aylis::tr("elas estiverem desligadas para o Conversa"),
        AcessoAsNotificacoes::DesligadasNoWindows => aylis::tr("as notificações do Windows estiverem desligadas"),
        AcessoAsNotificacoes::PelaPolitica => aylis::tr("a política do computador as desligar"),
        AcessoAsNotificacoes::Permitidas | AcessoAsNotificacoes::NaoConferidas => String::new(),
    }
}

/// O `uso` esbarra numa permissão bloqueada (pelo que o app sabe agora)? Se sim, o aviso aparece
/// (o do toast, uma vez por abertura), e a leitura vai de novo. `true`: bloqueado (quem chama não
/// segue, menos o toast, que não sai de qualquer jeito).
pub fn avisar_se_bloqueado(ui: &mut Ui, uso: Uso) -> bool {
    let Some(bloqueio) = conhecidas(ui).bloqueio(uso) else {
        return false;
    };
    tracing::info!(?uso, ?bloqueio, "o Windows bloqueia: o aviso aparece");
    if uso == Uso::Notificar {
        let app = ui.extension::<PermissoesDoApp>();
        if std::mem::replace(&mut app.toast_avisado, true) {
            conferir(ui);
            return true;
        }
    }
    let (titulo, texto) = textos_do_aviso(bloqueio);
    let aviso = Confirmacao::new(titulo, texto)
        .confirmar_com(aylis::tr("Abrir no Windows"))
        .cancelar_com(aylis::tr("Agora não"));
    let pagina = bloqueio.pagina();
    let aberto = dialogos::confirmar(ui, aviso, move |ui, abrir| {
        if abrir {
            abrir_a_pagina(ui, pagina);
        }
        // A pessoa pode ter desbloqueado: a próxima vez confere de novo.
        conferir(ui);
    });
    if let Err(erro) = aberto {
        tracing::warn!(%erro, "o aviso da permissão não abriu");
    }
    true
}

/// Abre a página das Configurações do Windows (`ms-settings:`). O que não abre só vai ao registro.
pub fn abrir_a_pagina(ui: &mut Ui, pagina: &str) {
    match AppLink::open_url(ui, pagina) {
        Ok(()) => tracing::info!(pagina, "a página das Configurações do Windows abriu"),
        Err(erro) => tracing::warn!(%erro, pagina, "a página das Configurações do Windows não abriu"),
    }
}

//! O toast de teste do TODO 1.17 (⚠️ 👤: mostra uma notificação do Windows de verdade). Serve
//! para conferir que o toast sai com o nome "Conversa" e o ícone do app: o AppUserModelID do
//! processo (`conversa::AUMID`) é o mesmo `app_id` da notificação.
//!
//! ```text
//! cargo run -p conversa --example toast_de_teste
//! ```
//!
//! Abre a janela principal sem o núcleo (sem rede nem servidor), mostra o toast "Teste do
//! Conversa" e fecha sozinho em 10 s. Quem olha confere o nome no alto do toast e o ícone. A
//! primeira notificação registra o nome para o usuário
//! (`HKCU\Software\Classes\AppUserModelId\Conversa.Desktop`, com o `DisplayName` "Conversa"), como
//! o instalador fará na Etapa 9.

use std::error::Error;
use std::time::Duration;

use aylis::core::platform::SystemNotification;

/// Quanto esperar a janela abrir antes do toast, e quanto deixar aberta depois.
const ESPERA_PARA_ABRIR: Duration = Duration::from_millis(800);
const FECHA_EM: Duration = Duration::from_secs(10);

fn main() -> Result<(), Box<dyn Error>> {
    conversa_sistema::processo::marcar_aumid(conversa::AUMID)?;
    let app = conversa::app()?;
    let principal = app.ui.find_path("frmPrincipal").ok_or("sem o frmPrincipal")?;
    let poster = app.ui.poster();

    std::thread::Builder::new().name("toast".into()).spawn(move || {
        std::thread::sleep(ESPERA_PARA_ABRIR);
        poster.post_to(principal, |ui| {
            let icone = ui
                .services()
                .resources
                .as_ref()
                .and_then(|r| r.read("assets/images/icone.png"))
                .unwrap_or_default();
            let toast = SystemNotification {
                app_id: conversa::AUMID.into(),
                app_name: "Conversa".into(),
                title: "Teste do Conversa".into(),
                body: "Se o nome no alto é \"Conversa\", o AppUserModelID está certo.".into(),
                image_png: icone,
                id: 1,
                ..SystemNotification::default()
            };
            let resultado = match ui.services_mut().notifications.as_mut() {
                Some(servico) => servico.notify(&toast),
                None => Err("sem o serviço de notificações".into()),
            };
            match resultado {
                Ok(()) => println!("toast mostrado com o AUMID {}", conversa::AUMID),
                Err(erro) => eprintln!("o toast não saiu: {erro}"),
            }
        });
        std::thread::sleep(FECHA_EM);
        poster.post_to(principal, move |ui| {
            ui.close(principal);
        });
    })?;
    app.run()?;
    Ok(())
}

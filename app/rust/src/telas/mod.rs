//! A ligação das telas com o núcleo (TODO 1.5; doc 07 §3.8, D7 e D8).
//!
//! O desenho de toda tela:
//! - **o núcleo** ([`Nucleo`], `conversa-dados`) roda no `tokio` e mostra o que sabe por canais
//!   (`Estado`, `Eventos`);
//! - **o ViewModel** da tela (uma struct com os canais dela) pede ao núcleo e guarda o
//!   [`EstadoDaTela`]. Quem espera rede ou disco é ele, no `tokio`, nunca o handler;
//! - **a [`Ponte`]**, no `Data` do form, assina os canais do ViewModel e entrega à tela por
//!   `Poster::post_to`. Quando o form é liberado, a ponte cai e as tarefas param;
//! - **os handlers** só leem a tela e chamam o ViewModel (sem E/S). Um cálculo pesado sem rede vai
//!   para o `aylis::background`.
//!
//! **Uma pasta por tela**, nos forms e no código (o mesmo jeito do console do Tabernáculo):
//! - `app/forms/<tela>/*.json`: o form da tela e os frames dela. Na raiz fica só a casca, o
//!   `principal.json`; os forms dos componentes base ficam em `forms/componentes/`;
//! - `src/forms/<tela>/<form>.rs`: só o `Data` e os handlers. O Aylis exige o lugar (um arquivo
//!   por form, na pasta e com o nome do `.json`);
//! - `src/telas/<tela>/mod.rs`: as regras e o ViewModel, sem mexer nos componentes;
//! - `src/telas/<tela>/ligacao.rs`: o que mexe nos componentes do form (mostrar o estado, abrir,
//!   trocar a página).
//!
//! O exemplo completo é o `frmExemplo`: [`exemplo`], o `ligacao` dele e `src/forms/exemplo.rs`.

pub mod cadastro;
pub mod chat;
pub mod conversas;
pub mod criar_grupo;
pub mod dados_do_grupo;
mod estado;
pub mod exemplo;
pub mod login;
mod ponte;
pub mod principal;
pub mod servidor;

pub use estado::EstadoDaTela;
pub use ponte::Ponte;

use aylis::core::Ui;
use conversa_dados::Nucleo;
use tokio::sync::watch;

/// A próxima mudança de um canal que pode não existir (sem o banco, não há contatos nem presença):
/// sem ele, nunca.
pub(crate) async fn mudanca_de<T>(canal: &mut Option<watch::Receiver<T>>) -> Result<(), watch::error::RecvError> {
    match canal {
        Some(canal) => canal.changed().await,
        None => std::future::pending().await,
    }
}

/// O núcleo guardado no `Ui` (um por `Ui`, não um global do processo): o [`crate::app_com`] põe,
/// as telas leem com [`nucleo`].
#[derive(Default)]
pub(crate) struct NucleoDoApp(pub(crate) Option<Nucleo>);

/// O núcleo do app. `None` no [`crate::app`] sem núcleo: os testes de tela que não precisam dele.
pub fn nucleo(ui: &Ui) -> Option<Nucleo> {
    ui.extension_ref::<NucleoDoApp>().and_then(|n| n.0.clone())
}

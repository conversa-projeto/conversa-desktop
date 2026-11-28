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

pub mod anexos;
pub mod arquivos;
pub mod atividades;
pub mod cadastro;
pub mod camera;
pub mod chamada;
pub mod chamadas;
pub mod chat;
pub mod chat_da_ligacao;
pub mod configuracoes;
pub mod conversas;
pub mod criar_grupo;
pub mod dados_do_grupo;
mod estado;
pub mod exemplo;
pub mod fotos;
// A janela de conversa separada (9.6, CON-10, DSK-16).
pub mod janela_conversa;
pub mod janela_escondida;
pub mod login;
pub mod pasta_aberta;
pub mod pastas;
pub mod perfil_usuario;
// As permissões do Windows e o aviso no momento do uso (8.9).
pub mod permissoes;
pub mod pesquisa;
mod ponte;
pub mod principal;
pub mod servidor;
pub mod toasts;
pub mod visualizador;
pub mod visualizador_office;
pub mod visualizador_pdf;
pub mod visualizador_video;

pub use estado::EstadoDaTela;
pub use ponte::Ponte;

use std::collections::HashSet;

use aylis::core::{ComponentId, Ui};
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

/// As janelas do app com o foco agora (o form de cada uma). O Aylis avisa a mudança (o
/// `on_activate` e o `on_deactivate` do form), mas não responde quem está com o foco: o app
/// guarda. Começa sem nenhuma, até a janela receber o foco.
#[derive(Default)]
struct JanelasAtivas(HashSet<ComponentId>);

/// A janela do form `janela` ganhou (`true`) ou perdeu o foco.
pub(crate) fn definir_janela_ativa(ui: &mut Ui, janela: ComponentId, ativa: bool) {
    let janelas = &mut ui.extension::<JanelasAtivas>().0;
    if ativa {
        janelas.insert(janela);
    } else {
        janelas.remove(&janela);
    }
}

/// A janela do form `janela` está com o foco (o último `on_activate` sem `on_deactivate` depois).
pub(crate) fn janela_ativa(ui: &Ui, janela: ComponentId) -> bool {
    ui.extension_ref::<JanelasAtivas>()
        .is_some_and(|j| j.0.contains(&janela))
}

/// A pessoa pode estar olhando o controle `id` (3.10, doc 03 §7.11): a janela dele está com o foco
/// e não está minimizada, e ele e os pais estão à mostra (a seção dele aberta). Minimizada ou só
/// na bandeja, não.
pub(crate) fn olhando_para(ui: &Ui, id: ComponentId) -> bool {
    let janela = ui.root_of(id);
    let ativa = ui
        .extension_ref::<JanelasAtivas>()
        .is_some_and(|j| j.0.contains(&janela));
    if !ativa || ui.is_minimized(janela) {
        return false;
    }
    let mut atual = Some(id);
    while let Some(controle) = atual {
        if !ui.control(controle).is_some_and(|c| c.visible()) {
            return false;
        }
        atual = ui.parent(controle);
    }
    true
}

/// O chat aberto pode ter voltado a aparecer (a janela ganhou o foco ou voltou de minimizada, a
/// seção do chat voltou): ele vê de novo o que está à mostra (3.10, como o web ao voltar o foco).
pub(crate) fn olhar_de_novo(ui: &mut Ui) {
    if let Some((c, _)) = chat::ligacao::aberto(ui) {
        chat::ligacao::agendar_a_olhada(ui, c.form.id);
    }
}

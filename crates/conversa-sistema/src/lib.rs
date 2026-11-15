//! A integração com o sistema (só desktop; doc 07 §3.9): instância única, suspender e retomar,
//! bloquear e desbloquear a sessão, segundos sem entrada, rede caiu ou voltou e "não perturbe",
//! entregues ao núcleo por canal. O Windows fica atrás de `cfg(windows)`, com os contornos até as
//! IR-16/17/18/20/21 existirem no Aylis. Só depende do `conversa-modelo` e do `conversa-registro`
//! (doc 07 §2). Entra nas linhas 1.17 e 1.18 do `TODO.md`.
//!
//! - [`area_de_transferencia`]: os arquivos, a imagem e o texto para o colar do campo de mensagem
//!   (4.15; o contorno da IR-04);
//! - [`copiar_imagem`]: os formatos da imagem que o "Copiar imagem (Ctrl+C)" do visualizador põe
//!   na área (4.7; a escrita do contorno da IR-04);
//! - [`arquivos`]: o "Baixar" e o "Salvar como" dos anexos, copiando do cache com a marca da
//!   internet (4.10);
//! - [`computador`]: o nome, a versão do sistema e a plataforma do `PATCH /dispositivo` (2.3);
//! - [`instancia`]: a instância única por sessão do Windows, com o repasse dos argumentos (1.17;
//!   o contorno da IR-16);
//! - [`processo`]: o AppUserModelID do processo (1.17; o contorno da IR-23);
//! - [`eventos`]: suspender e retomar, bloquear e desbloquear, a rede, os segundos sem entrada e a
//!   atenção (1.18; o contorno da IR-18);
//! - [`piscar`]: o botão da janela piscando na barra de tarefas, na mensagem nova e na chamada
//!   (5.6; o contorno da IR-20).

pub mod area_de_transferencia;
pub mod arquivos;
pub mod computador;
pub mod copiar_imagem;
pub mod eventos;
pub mod instancia;
pub mod piscar;
pub mod processo;

pub use area_de_transferencia::{AreaDeTransferencia, Colado};
#[cfg(windows)]
pub use eventos::{AvisosLigados, EventosDoWindows};
pub use eventos::{ErroDosEventos, EventosDoSistema};
pub use instancia::{ErroDaInstancia, Inicio, InstanciaUnica, OutraInstancia};
// O toast do Windows com o som do app (5.3; o contorno da IR-19).
pub mod toast;

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}

//! O registro do app (≈ `:core:registro` do Kotlin; `TODO.md` 1.4, FC-953, DSK-21).
//!
//! Tudo o que passa pelo `tracing` vai para um arquivo por dia em
//! `%LOCALAPPDATA%\Conversa\registro\AAAA-MM-DD.log`, guardado por 7 dias e até 60 MB no total
//! ([`ArquivosDoRegistro`]). Quem registra não espera o disco: as linhas entram numa fila e uma
//! thread só grava ([`Registro`]). Um *panic* vai para o arquivo com a pilha, na hora.
//!
//! **O que nunca entra:** token, senha e conteúdo de mensagem. Quem registra já não passa esses
//! valores; o [`Sigilo`] é a segunda barreira, aplicada a toda linha (os segredos em uso, `Bearer …`
//! e os valores de chaves sensíveis), e os campos do `tracing` com nome sensível (`texto`,
//! `conteudo`, `senha`, `token`, `sdp`…) saem como `***`, seja qual for o valor.
//!
//! **O que entra** (cada etapa registra o seu): HTTP (método, rota, status e tempo), tempo real
//! (o resumo do evento, sem conteúdo), sessão, sincronização, fila de envio, notificações, chamadas
//! e mídia (ICE, WHIP/WHEP), energia, rede e sessão do Windows. Registre ids, estados, tempos,
//! tamanhos e o [`resumo_do_erro`]; nunca textos de mensagem nem nomes de pessoas.
//!
//! O app liga uma vez, no começo do `main`: [`Registro::iniciar`].

mod arquivos;
mod camada;
mod linha;
mod registro;
mod resumo;
mod sigilo;

pub use arquivos::{ArquivoDoRegistro, ArquivosDoRegistro, Limites, fuso_local};
pub use camada::CamadaDoRegistro;
pub use linha::{EntradaDoRegistro, Nivel, agrupar_entradas, comeca_entrada, linha_do_registro};
pub use registro::{ErroAoIniciar, PRAZO_DO_PANICO, Registro, pasta_padrao};
pub use resumo::{resumo_do_erro, resumo_do_erro_dyn};
pub use sigilo::{Sigilo, Sigiloso};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}

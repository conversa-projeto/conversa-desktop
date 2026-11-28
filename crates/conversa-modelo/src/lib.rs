//! Os tipos do domínio do Conversa (≈ `:core:model` do Kotlin): conversas, mensagens, conteúdos,
//! usuários, chamadas, atividades… e as regras puras sobre eles (bolhas, menções, ordenação).
//! Sem rede, sem banco e sem Aylis (doc 07 §2).
//!
//! Na 1.10 entram os tipos que os mapeadores do `conversa-rede` produzem, com as regras pequenas
//! que moram neles (o título da conversa, a mensagem oculta, a chamada perdida); as regras de cada
//! tela entram com a etapa dela. As datas são `OffsetDateTime` em UTC: o fuso local é só da tela.

pub mod acessos;
pub mod administracao;
pub mod agendamento;
pub mod anexos_da_conversa;
pub mod aparencia;
pub mod atalhos;
pub mod atalhos_de_emoji;
pub mod atividade;
pub mod audio;
pub mod aviso;
pub mod cadastro;
pub mod caminho_de_anexo;
pub mod chamada;
pub mod chat;
// O campo de mensagem rico: as peças no meio do texto e o rascunho delas (ENV-21, ENV-28).
pub mod campo_rico;
// A janela "Inserir código" e a peça de código no campo (7.29, 7.31).
pub mod codigo_no_campo;
pub mod conexao;
pub mod config_chamada;
pub mod confirmacao;
pub mod conversa;
pub mod cores_personalizadas;
pub mod destaque_codigo;
// O detalhe do status da minha mensagem (7.23): as etapas da direta e as seções do grupo.
pub mod detalhe_do_status;
pub mod dispositivo;
pub mod emojis;
pub mod encaminhar;
pub mod enquete;
pub mod figurinhas;
pub mod historico_chamadas;
// A janela de conversa separada (9.6): o tamanho, o centro sobre a principal e o lugar lembrado.
pub mod janela_de_conversa;
pub mod lista;
pub mod localizacao;
pub mod mencoes;
pub mod mensagem;
pub mod nao_perturbe;
pub mod parametros;
pub mod parece_codigo;
pub mod pasta;
pub mod perfil;
pub mod perfil_usuario;
// Os microfones, as saídas e as câmeras, com a escolha lembrada (8.20).
pub mod perifericos;
pub mod permissoes;
// A Privacidade do Windows: o microfone, a câmera e as notificações (8.9).
pub mod permissoes_do_windows;
pub mod pesquisa;
// A pesquisa na conversa aberta (8.6); a de todos os chats (8.5) é o `pesquisa`.
pub mod pesquisa_na_conversa;
pub mod presenca;
pub mod privacidade;
pub mod protegido;
pub mod reacoes;
mod relogio;
pub mod resumo;
pub mod sessao;
pub mod sistema;
pub mod sugestao;
pub mod tabela_csv;
pub mod temas_prontos;
pub mod texto;
pub mod tipo_de_anexo;
pub mod toast;
pub mod zoom;

pub use protegido::{Segredo, UrlAssinada};
pub use relogio::{Relogio, RelogioDoSistema};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}

//! Os dados do app (≈ `:core:data` do Kotlin): os repositórios, o `SyncManager`, o
//! `EnvioMensagens`, a `ConexaoTempoReal` (presença e a regra D14), anexos, downloads e rascunhos,
//! e o [`Nucleo`] que os monta. Junta o `conversa-modelo`, o `conversa-rede`, o `conversa-banco`, o
//! `conversa-sessao` e o `conversa-registro` (doc 07 §2).
//!
//! As telas leem o núcleo por dois canais (doc 07 D8): [`Estado`] (o valor de agora, ≈
//! `StateFlow`) e [`Eventos`] (o que acontece uma vez, ≈ `SharedFlow`). Ninguém do núcleo chama a
//! tela: a ponte de cada form assina e entrega por `Poster::post_to` (`app/rust/src/telas/`).

mod administracao;
mod anexos;
mod aparencia;
mod atividades;
mod audio;
mod autenticacao;
mod avisos;
mod cache_de_anexos;
mod canais;
mod certificados;
mod ciclo;
mod conexao;
mod contatos;
mod conversas;
mod digitando;
mod downloads;
mod emojis_recentes;
mod enquetes;
mod envio;
mod fim;
mod galeria;
mod historico_chamadas;
mod imagens;
mod mapeadores;
mod mensagens;
mod no_banco;
mod nucleo;
mod pastas;
mod perfil;
mod perifericos;
mod permissoes;
mod pessoas;
mod presenca;
mod qualidade_das_chamadas;
mod rascunhos;
mod recarga;
mod recursos;
mod resumos;
mod servidor;
mod sessao;
mod sincronizacao;
mod sistema;
mod sugestoes;
mod toasts;
mod transcricoes;
mod uso;
mod zoom;

pub use administracao::AdministracaoRepositorio;
pub use anexos::{
    AnexoEnviado, AnexoLocal, AnexosRepositorio, DadosDoAudio, ErroAnexo, LADO_DA_MINIATURA, LADO_DO_AVATAR,
    LIMITE_DA_MINIATURA, LIMITE_DO_NOME, PEDACO, ProgressoDoEnvio, miniatura_do_anexo, nome_seguro, preparar_o_avatar,
    resumir,
};
pub use aparencia::AparenciaRepositorio;
pub use atividades::{AtividadesRepositorio, ListaDeAtividades};
pub use audio::{ConfigDoAudio, INTERVALO_DA_TRANSCRICAO, MedidorDeAudio, TAMANHO_MAXIMO_PARA_MEDIR};
pub use autenticacao::{AutenticacaoRepositorio, ErroCadastro};
pub use avisos::{Aviso, AvisosDeMensagem};
pub use cache_de_anexos::{
    COTA_PADRAO, CacheDeAnexos, ErroDoCache, caminho_padrao_da_camera, caminho_padrao_das_gravacoes,
    caminho_padrao_do_cache,
};
pub use canais::{CAPACIDADE_EVENTOS, Estado, Eventos};
pub use certificados::ImpressoesNasPreferencias;
pub use conexao::{ConexaoTempoReal, ConfigDaConexao};
pub use contatos::ContatosRepositorio;
pub use conversas::{AvatarDoGrupo, ConversasRepositorio, ErroDaDireta, ErroDoGrupo};
pub use digitando::{AvisoDeDigitando, INTERVALO_DOS_AVISOS};
pub use downloads::{DownloadsRepositorio, ErroDownload};
pub use emojis_recentes::EmojisRecentes;
pub use enquetes::{EnquetesPorId, EnquetesRepositorio};
pub use envio::{
    AnexoPendente, ConfigDoEnvio, EnvioMensagens, ErroEnvio, MAX_TENTATIVAS, PREFIXO_LOCAL, PacoteEnvio, ParteDoEnvio,
    ProgressoDosEnvios, RecusaEnvio,
};
pub use fim::{ChamadaDaSessao, ConfigDoVencimento};
pub use galeria::{GaleriaRepositorio, PaginaDaGaleria};
pub use historico_chamadas::HistoricoChamadasRepositorio;
pub use imagens::{
    AREA_MAXIMA, BYTES_DOS_QUADROS, GifAnimado, ImagemPronta, LADO_DA_MINIATURA_DA_BOLHA, LADO_MAXIMO,
    LADO_NO_VISUALIZADOR, LIMITE_DO_WEBP, QuadroDoGif, imagem_para_copiar, preparar_a_imagem, quadros_do_gif,
    tamanho_do_webp,
};
pub use mensagens::{
    CONTEXTO, CONTEXTO_AMPLO, ESPERA_DA_RELEITURA, EmDia, ListaDeMensagens, MAXIMO_DE_PAGINAS_DO_SALTO,
    MensagensRepositorio, Observacao, PAGINA, PAGINA_DO_SALTO, Pagina, PostagemAMostra, RECENTES, RespostasLocais,
};
pub use nucleo::{ConfigDoNucleo, ErroDoNucleo, Nucleo};
pub use pastas::{PastasPorConversa, PastasRepositorio, chave_das_ignoradas};
pub use perfil::{ErroDoPerfil, FotoDoPerfil, PerfilRepositorio};
pub use perifericos::PerifericosRepositorio;
pub use permissoes::PermissoesRepositorio;
pub use pessoas::{PessoasRepositorio, pedido_do_novo_usuario, pedido_do_ramal};
pub use presenca::{PorConversa, PresencaRepositorio};
pub use qualidade_das_chamadas::QualidadeDasChamadasRepositorio;
pub use rascunhos::{Rascunho, RascunhosRepositorio};
pub use recarga::ConfigDaRecarga;
pub use recursos::{ConfigDosRecursos, RecursosRepositorio};
pub use resumos::ResumosRepositorio;
pub use servidor::{ServidorRepositorio, TrocaDeServidor};
pub use sessao::{MotivoDoFim, SessaoRepositorio};
pub use sincronizacao::{CURSOR_MENSAGENS, ConfigSincronizacao, RespostaDePostagem, SyncManager};
pub use sistema::{ReacaoAoSistema, reagir_ao_sistema};
pub use sugestoes::SugestoesRepositorio;
pub use toasts::{AvisoDeToast, ESPERA_DO_AVATAR, ToastsDeMensagem};
pub use transcricoes::{EstadoDasTranscricoes, MAX_CONSULTAS, TranscricoesRepositorio};
pub use uso::{ConfigDoUso, SegundosSemEntrada, UsoDoApp};
pub use zoom::ZoomRepositorio;

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}

//! O Perfil da própria conta (TODO 8.7, FC-802, AUT-06, AUT-07, AUT-08, e 8.25, FC-423; ≈ K
//! `core/data` `perfil/PerfilRepositorio.kt`; W `components/ProfileSettingsModal.vue` e
//! `components/EspacoUsado.vue`):
//!
//! - **nome e e-mail** pelo `PATCH /usuario {id, …}`, só com as chaves que vierem (quem decide o
//!   que mudou é o `conversa_modelo::perfil::mudanca_dos_dados`): o servidor confere a permissão
//!   de cada chave enviada (pegadinha 76). A sessão guardada acompanha o que o servidor devolveu;
//! - **a senha** pelo `POST /alterar-senha {senha_atual, senha}`: só passa pela memória, no corpo
//!   do pedido. Nada dela vai ao registro (a linha da requisição não leva corpo, e o `Debug` do
//!   pedido a esconde) nem fica guardado;
//! - **a foto**: a imagem escolhida no quadrado do meio, 256×256 em JPEG 85% (o
//!   [`preparar_o_avatar`](crate::preparar_o_avatar), fora do runtime), sobe como anexo (4.2) e
//!   vai no `PATCH /usuario {id, avatar_anexo_id}`; "Remover" manda o `null`. A sessão guarda o
//!   identificador da que ficou;
//! - **o espaço usado**: o `GET /usuario/espaco` (S38: conta também o envio que não terminou);
//! - **a privacidade** (8.16, FC-810; ≈ K `PrivacidadeViewModel`; W `ConfiguracaoPrivacidade.vue`):
//!   o `GET /usuario/privacidade` e o `PATCH /usuario {id, <a chave>}` só com a chave tocada.

use std::path::Path;
use std::sync::Arc;

use conversa_modelo::privacidade::{OpcaoPrivacidade, Privacidade};
use conversa_rede::dto::{AlterarSenhaRequisicao, AlterarUsuarioRequisicao};
use conversa_rede::{Campo, ConversaApi, ErroApi};

use crate::{AnexosRepositorio, ErroAnexo, SessaoRepositorio};

/// Por que a mudança do Perfil não foi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoPerfil {
    /// Ninguém entrou (a sessão acabou no meio): nada foi.
    SemSessao,
    /// O servidor recusou ou não respondeu (o texto dele, quando é para a pessoa, vai à tela).
    Api(ErroApi),
    /// A foto não subiu (a imagem que não se lê, o envio que não terminou).
    Anexo(ErroAnexo),
}

impl ErroDoPerfil {
    /// Para o registro: o tipo do erro, sem caminho nem valores.
    pub fn para_registro(&self) -> String {
        match self {
            Self::SemSessao => "sem sessão".into(),
            Self::Api(erro) => erro.para_registro(),
            Self::Anexo(erro) => erro.para_registro(),
        }
    }
}

impl From<ErroApi> for ErroDoPerfil {
    fn from(erro: ErroApi) -> Self {
        Self::Api(erro)
    }
}

/// A foto que ficou no perfil: o identificador (o que a sessão guarda) e o JPEG que subiu (a
/// tela mostra na hora, sem baixar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FotoDoPerfil {
    pub identificador: String,
    pub jpeg: Arc<[u8]>,
}

/// O Perfil da conta da sessão. Clonar é barato (os mesmos repositórios).
#[derive(Clone)]
pub struct PerfilRepositorio {
    api: ConversaApi,
    sessao: SessaoRepositorio,
    anexos: AnexosRepositorio,
}

impl PerfilRepositorio {
    /// O Perfil com as peças do núcleo (`api()`, `sessao()` e `anexos()`).
    pub fn new(api: ConversaApi, sessao: SessaoRepositorio, anexos: AnexosRepositorio) -> Self {
        Self { api, sessao, anexos }
    }

    fn usuario_id(&self) -> Result<i64, ErroDoPerfil> {
        self.sessao.atual().map(|s| s.usuario_id).ok_or(ErroDoPerfil::SemSessao)
    }

    /// `PATCH /usuario {id, nome?, email?}`: só as chaves que vierem (`None` não vai). A sessão
    /// fica com o nome e o e-mail que o servidor devolveu. Sem nenhuma, nada vai.
    pub async fn alterar_dados(&self, nome: Option<String>, email: Option<String>) -> Result<(), ErroDoPerfil> {
        if nome.is_none() && email.is_none() {
            return Ok(());
        }
        let id = self.usuario_id()?;
        let pedido = AlterarUsuarioRequisicao {
            id,
            nome,
            email,
            ..AlterarUsuarioRequisicao::default()
        };
        let usuario = self.api.alterar_usuario(&pedido).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "os dados do perfil não foram salvos");
        })?;
        self.sessao
            .atualizar(|s| {
                s.nome = usuario.nome;
                s.email = usuario.email;
            })
            .await;
        tracing::info!("os dados do perfil foram salvos");
        Ok(())
    }

    /// `POST /alterar-senha {senha_atual, senha}`. Quem confere o mínimo e a confirmação antes é o
    /// `conversa_modelo::perfil::validar_troca_de_senha`. As duas senhas saem da memória com o
    /// pedido.
    pub async fn alterar_senha(&self, atual: &str, nova: &str) -> Result<(), ErroDoPerfil> {
        self.usuario_id()?;
        let pedido = AlterarSenhaRequisicao {
            senha_atual: atual.to_owned(),
            senha: nova.to_owned(),
        };
        let resultado = self.api.alterar_senha(&pedido).await;
        drop(pedido);
        resultado.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "a senha não foi trocada");
        })?;
        tracing::info!("a senha foi trocada");
        Ok(())
    }

    /// A foto do `caminho` no perfil: preparada (fora do runtime), enviada como `avatar.jpg`
    /// (imagem, 2) e posta pelo `PATCH /usuario {id, avatar_anexo_id}`.
    pub async fn trocar_foto(&self, caminho: &Path) -> Result<FotoDoPerfil, ErroDoPerfil> {
        let id = self.usuario_id()?;
        let jpeg = AnexosRepositorio::preparar_a_imagem_do_grupo(caminho)
            .await
            .map_err(ErroDoPerfil::Anexo)?;
        let enviado = self
            .anexos
            .enviar_a_imagem_preparada(Arc::clone(&jpeg))
            .await
            .map_err(|erro| {
                tracing::warn!(erro = %erro.para_registro(), "a foto do perfil não subiu");
                ErroDoPerfil::Anexo(erro)
            })?;
        let pedido = AlterarUsuarioRequisicao {
            id,
            avatar_anexo_id: Campo::Valor(enviado.id),
            ..AlterarUsuarioRequisicao::default()
        };
        self.api.alterar_usuario(&pedido).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "a foto do perfil não foi posta");
        })?;
        let identificador = enviado.identificador;
        let guardado = identificador.clone();
        self.sessao
            .atualizar(move |s| s.avatar_identificador = Some(guardado))
            .await;
        tracing::info!("a foto do perfil foi trocada");
        Ok(FotoDoPerfil { identificador, jpeg })
    }

    /// "Remover": `PATCH /usuario {id, avatar_anexo_id: null}`, e a sessão fica sem a foto.
    pub async fn remover_foto(&self) -> Result<(), ErroDoPerfil> {
        let id = self.usuario_id()?;
        let pedido = AlterarUsuarioRequisicao {
            id,
            avatar_anexo_id: Campo::Nulo,
            ..AlterarUsuarioRequisicao::default()
        };
        self.api.alterar_usuario(&pedido).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "a foto do perfil não foi removida");
        })?;
        self.sessao.atualizar(|s| s.avatar_identificador = None).await;
        tracing::info!("a foto do perfil foi removida");
        Ok(())
    }

    /// `GET /usuario/espaco`: os bytes dos arquivos que a pessoa enviou, cada um uma vez.
    pub async fn espaco_usado(&self) -> Result<f64, ErroApi> {
        let espaco = self.api.espaco_usado().await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "o espaço usado não veio");
        })?;
        Ok(espaco.bytes)
    }

    /// `GET /usuario/privacidade` (8.16): as três chaves da conta (o que falta vem com o padrão
    /// do servidor).
    pub async fn privacidade(&self) -> Result<Privacidade, ErroDoPerfil> {
        self.usuario_id()?;
        let dto = self.api.privacidade().await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "a privacidade não foi lida");
        })?;
        Ok(Privacidade {
            mostrar_visto_em: dto.mostrar_visto_em,
            mostrar_na_conversa: dto.mostrar_na_conversa,
            aparecer_offline: dto.aparecer_offline,
        })
    }

    /// `PATCH /usuario {id, <a chave>}` (8.16): só a chave que mudou, como o web (o servidor
    /// confere a permissão `privacidade`; pegadinha 76). Vale para todos os aparelhos da conta, e
    /// o servidor avisa os outros na hora.
    pub async fn alterar_privacidade(&self, opcao: OpcaoPrivacidade, valor: bool) -> Result<(), ErroDoPerfil> {
        let id = self.usuario_id()?;
        let mut pedido = AlterarUsuarioRequisicao {
            id,
            ..AlterarUsuarioRequisicao::default()
        };
        match opcao {
            OpcaoPrivacidade::AparecerOffline => pedido.aparecer_offline = Some(valor),
            OpcaoPrivacidade::MostrarVisto => pedido.mostrar_visto_em = Some(valor),
            OpcaoPrivacidade::MostrarNaConversa => pedido.mostrar_na_conversa = Some(valor),
        }
        self.api.alterar_usuario(&pedido).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), ?opcao, "a privacidade não foi salva");
        })?;
        tracing::info!(?opcao, valor, "a privacidade foi salva");
        Ok(())
    }
}

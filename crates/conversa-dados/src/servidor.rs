//! O servidor configurado (TODO 1.13, FC-105, DSK-01; ≈ K `ServidorRepositorio.kt` e
//! `ServerConfigProvider`).
//!
//! **Uma** fonte do endereço para o app inteiro: o REST lê a base da API a cada requisição
//! ([`ServidorRepositorio::endereco_da_api`]), e o WebSocket (1.14) e a mídia (Etapa 6) leem o
//! [`ServerConfig`] de agora a cada conexão e assinam a troca ([`ServidorRepositorio::assinar`]).
//! Trocar o servidor vale na requisição e na conexão seguintes, sem reiniciar.
//!
//! O endereço fica nas preferências (`endereco_servidor`, 1.12). Quem salva testa antes (o
//! assistente do primeiro uso, a aba "Servidor" do FC-804); aqui só se guarda o que já passou.

use std::sync::Arc;

use conversa_rede::ServerConfig;
use conversa_rede::http::{EnderecoDaApi, Url};
use conversa_sessao::{ErroPreferencias, PreferenciasStore};
use tokio::sync::watch;

use crate::Estado;

/// O que mudou ao salvar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrocaDeServidor {
    /// O mesmo servidor de antes (pode ter vindo escrito de outro jeito: `x` e `https://x/api`).
    Mesmo,
    /// Não havia servidor: o primeiro uso.
    Primeiro,
    /// Outro servidor. **Trocar de servidor = sair da conta** (doc 07 §3.1): a sessão, o banco e
    /// os rascunhos são do anterior. Quem salvou chama o "Sair da conta" (TODO 2.4).
    Outro { anterior: ServerConfig },
}

/// O servidor configurado no app. Clonar é barato (o mesmo estado).
#[derive(Clone)]
pub struct ServidorRepositorio {
    atual: Arc<Estado<Option<ServerConfig>>>,
    /// `None`: só na memória (os testes; ou as preferências que não abriram, e então o assistente
    /// aparece a cada abertura).
    preferencias: Option<Arc<PreferenciasStore>>,
}

impl ServidorRepositorio {
    /// Lê o endereço salvo. Um endereço que não se lê mais (editado à mão) conta como nenhum, e o
    /// assistente pergunta de novo.
    pub fn carregar(preferencias: Option<Arc<PreferenciasStore>>) -> Self {
        let salvo = preferencias
            .as_ref()
            .and_then(|p| p.ler().endereco_servidor)
            .and_then(|texto| {
                let config = ServerConfig::a_partir_de(&texto);
                if config.is_none() {
                    tracing::warn!(
                        "o endereço do servidor salvo não é um endereço válido: o assistente pergunta de novo"
                    );
                }
                config
            });
        Self {
            atual: Arc::new(Estado::new(salvo)),
            preferencias,
        }
    }

    /// O servidor de agora (`None`: ainda não configurado, o assistente do primeiro uso).
    pub fn atual(&self) -> Option<ServerConfig> {
        self.atual.atual()
    }

    /// O servidor de agora e cada troca: o WebSocket reconecta, a mídia refaz os endereços.
    pub fn assinar(&self) -> watch::Receiver<Option<ServerConfig>> {
        self.atual.assinar()
    }

    /// A base da API para o [`ClienteHttp`](conversa_rede::http::ClienteHttp), lida a cada
    /// requisição: a troca vale na requisição seguinte.
    pub fn endereco_da_api(&self) -> impl EnderecoDaApi + 'static {
        let atual = Arc::clone(&self.atual);
        move || -> Option<Url> { atual.atual().map(|config| config.api().clone()) }
    }

    /// Grava o endereço (nas preferências, depois na memória) e diz o que mudou. Grava o arquivo:
    /// no `tokio`, por um `spawn_blocking`. Se a gravação falhar, nada muda.
    pub fn salvar(&self, config: ServerConfig) -> Result<TrocaDeServidor, ErroPreferencias> {
        let troca = match self.atual() {
            Some(anterior) if anterior == config => TrocaDeServidor::Mesmo,
            Some(anterior) => TrocaDeServidor::Outro { anterior },
            None => TrocaDeServidor::Primeiro,
        };
        if let Some(preferencias) = &self.preferencias {
            let texto = config.base().to_string();
            preferencias.alterar(|p| p.endereco_servidor = Some(texto))?;
        }
        self.atual.definir(Some(config));
        Ok(troca)
    }
}

impl std::fmt::Debug for ServidorRepositorio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServidorRepositorio")
            .field("atual", &self.atual())
            .field("gravado", &self.preferencias.is_some())
            .finish()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn config(texto: &str) -> ServerConfig {
        ServerConfig::a_partir_de(texto).expect("endereço válido")
    }

    fn preferencias(pasta: &tempfile::TempDir) -> Arc<PreferenciasStore> {
        Arc::new(PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("preferências"))
    }

    #[test]
    fn sem_endereco_salvo_comeca_sem_servidor() {
        let pasta = tempfile::tempdir().expect("pasta");
        let servidor = ServidorRepositorio::carregar(Some(preferencias(&pasta)));
        assert_eq!(servidor.atual(), None);
        assert_eq!(servidor.endereco_da_api().api(), None);
        assert_eq!(ServidorRepositorio::carregar(None).atual(), None);
    }

    #[test]
    fn salvar_grava_a_base_e_volta_ao_abrir_de_novo() {
        let pasta = tempfile::tempdir().expect("pasta");
        let servidor = ServidorRepositorio::carregar(Some(preferencias(&pasta)));
        assert_eq!(
            servidor.salvar(config("conversa.empresa.com/api")).ok(),
            Some(TrocaDeServidor::Primeiro)
        );
        // Grava a base normalizada, que é o que a tela mostra.
        let gravado = preferencias(&pasta).ler().endereco_servidor;
        assert_eq!(gravado.as_deref(), Some("https://conversa.empresa.com/"));

        let de_novo = ServidorRepositorio::carregar(Some(preferencias(&pasta)));
        assert_eq!(de_novo.atual(), Some(config("https://conversa.empresa.com")));
        assert_eq!(
            de_novo.endereco_da_api().api().map(|u| u.to_string()).as_deref(),
            Some("https://conversa.empresa.com/api/")
        );
    }

    #[test]
    fn diz_se_e_o_mesmo_servidor_ou_outro() {
        let servidor = ServidorRepositorio::carregar(None);
        assert_eq!(servidor.salvar(config("x")).ok(), Some(TrocaDeServidor::Primeiro));
        assert_eq!(
            servidor.salvar(config("https://x/api/")).ok(),
            Some(TrocaDeServidor::Mesmo)
        );
        assert_eq!(
            servidor.salvar(config("y")).ok(),
            Some(TrocaDeServidor::Outro { anterior: config("x") })
        );
        assert_eq!(servidor.atual(), Some(config("y")));
    }

    #[test]
    fn endereco_salvo_ilegivel_conta_como_nenhum() {
        let pasta = tempfile::tempdir().expect("pasta");
        preferencias(&pasta)
            .alterar(|p| p.endereco_servidor = Some("ftp://x".into()))
            .expect("grava");
        assert_eq!(ServidorRepositorio::carregar(Some(preferencias(&pasta))).atual(), None);
    }

    #[test]
    fn gravacao_que_falha_nao_troca_o_servidor() {
        let pasta = tempfile::tempdir().expect("pasta");
        let caminho = pasta.path().join("preferencias.json");
        let servidor =
            ServidorRepositorio::carregar(Some(Arc::new(PreferenciasStore::abrir(caminho.clone()).expect("abre"))));
        servidor.salvar(config("x")).expect("grava o primeiro");
        // Agora o caminho das preferências é uma pasta: a próxima gravação falha.
        std::fs::remove_file(&caminho).expect("apaga o arquivo");
        std::fs::create_dir(&caminho).expect("pasta no lugar do arquivo");
        assert!(servidor.salvar(config("y")).is_err());
        assert_eq!(servidor.atual(), Some(config("x")));
    }

    #[tokio::test]
    async fn quem_assina_ve_a_troca() {
        let servidor = ServidorRepositorio::carregar(None);
        let mut assinatura = servidor.assinar();
        servidor.salvar(config("x")).expect("salva");
        assinatura.changed().await.expect("mudou");
        assert_eq!(
            assinatura
                .borrow_and_update()
                .as_ref()
                .map(|c| c.ws().to_string())
                .as_deref(),
            Some("wss://x/ws/")
        );
        // O mesmo servidor não avisa de novo.
        servidor.salvar(config("https://x/")).expect("salva");
        assert!(!assinatura.has_changed().expect("aberto"));
    }
}

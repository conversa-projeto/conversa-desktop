//! As minhas permissões de uso (GER-09, TODO 2.20; ≈ K `SistemaRepositorio.permissoesDeUso`):
//! o `GET /usuario/permissoes` no começo de cada sessão e cada vez que a janela volta a aparecer
//! (o administrador pode ter mudado alguma, como o Kotlin ao voltar à frente). Presas ao usuário:
//! outra conta não herda as da anterior. Sem resposta (sem rede, o servidor fora), fica o que já
//! se sabia, e a próxima volta da janela tenta de novo. O servidor confere cada uma (403); aqui elas
//! só decidem o que a tela mostra.

use std::sync::Arc;

use conversa_modelo::permissoes::PermissoesDeUso;
use conversa_rede::ConversaApi;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::Estado;

/// As permissões de quem está na sessão.
#[derive(Clone)]
pub struct PermissoesRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    de_uso: Estado<PermissoesDeUso>,
    /// Quantas vezes a janela voltou a aparecer. Um contador, e não o "à mostra" da situação: o
    /// esconder e o mostrar seguidos chegariam juntos ao `watch` como um "à mostra" só, e a volta
    /// se perderia.
    voltas: watch::Sender<u64>,
}

impl PermissoesRepositorio {
    pub(crate) fn new(api: ConversaApi) -> Self {
        Self {
            interno: Arc::new(Interno {
                api,
                de_uso: Estado::new(PermissoesDeUso::default()),
                voltas: watch::Sender::new(0),
            }),
        }
    }

    /// A janela escondida (minimizada, na bandeja) voltou a aparecer: com sessão, lê de novo.
    pub(crate) fn janela_voltou(&self) {
        self.interno
            .voltas
            .send_modify(|voltas| *voltas = voltas.wrapping_add(1));
    }

    /// As de uso de agora: tudo pode enquanto não chegaram (como o web), e de novo a cada sessão.
    pub fn de_uso(&self) -> &Estado<PermissoesDeUso> {
        &self.interno.de_uso
    }

    /// Lê de novo agora (as Configurações, depois de conceder ou retirar uma permissão: posso ter
    /// mexido nas minhas, ou o modo aberto acabou). Sem resposta, fica o que já se sabia.
    pub async fn recarregar(&self) {
        self.carregar().await;
    }

    /// O `GET /usuario/permissoes` da sessão de agora (as Configurações, Etapa 8, vão pedir de novo
    /// ao abrir e depois de conceder ou retirar).
    async fn carregar(&self) {
        let interno = &self.interno;
        match interno.api.minhas_permissoes().await {
            Ok(codigos) => {
                tracing::info!(quantas = codigos.len(), "as permissões de uso chegaram");
                interno.de_uso.definir(PermissoesDeUso::carregadas(codigos));
            }
            Err(erro) => tracing::warn!(%erro, "as permissões de uso não vieram: fica o que já se sabia"),
        }
    }

    /// A tarefa que lê ao começar cada sessão e a cada volta da janela.
    pub(crate) fn iniciar(&self, rt: &Handle, mut usuario: watch::Receiver<Option<i64>>) -> JoinHandle<()> {
        let repositorio = self.clone();
        let mut voltas = self.interno.voltas.subscribe();
        rt.spawn(async move {
            let mut de_quem: Option<i64> = None;
            let mut voltou = false;
            loop {
                let agora = *usuario.borrow_and_update();
                let ler = if agora != de_quem {
                    // Sessão nova (ou nenhuma): nada da anterior fica, e as voltas de até aqui não
                    // contam (a sessão nova já lê).
                    de_quem = agora;
                    voltas.borrow_and_update();
                    repositorio.interno.de_uso.definir(PermissoesDeUso::default());
                    agora.is_some()
                } else {
                    agora.is_some() && voltou
                };
                // O `changed()` já marca a volta como vista: quem diz que ela veio é o braço dele.
                voltou = false;
                if ler {
                    // A sessão que muda no meio larga a leitura: as de outra conta não ficam, e a
                    // conta nova não espera a resposta (nem o prazo) da anterior.
                    tokio::select! {
                        biased;
                        mudou = usuario.changed() => {
                            if mudou.is_err() {
                                return;
                            }
                            continue;
                        }
                        () = repositorio.carregar() => {}
                    }
                }
                tokio::select! {
                    mudou = usuario.changed() => if mudou.is_err() { return },
                    mudou = voltas.changed() => match mudou {
                        Ok(()) => voltou = true,
                        Err(_) => return,
                    },
                }
            }
        })
    }
}

//! Ligar a partir de uma conversa (TODO 6.6, FC-705, CHA-01; K `Ligar.kt`, o `LigarViewModel`):
//! quem entra na chamada, antes do [`GerenciadorChamadas::ligar`], que põe a mim na lista, chama o
//! `PUT /chamada/iniciar` e desfaz tudo em erro.
//!
//! - **a direta**: o outro e eu. A direta com um bot não liga: o bot nunca atende (2.27), e o
//!   cabeçalho nem mostra os botões;
//! - **o grupo**: os membros de agora, pelo `GET /conversa/usuarios` (eu entre eles), como o web
//!   (`iniciarChamadaGrupo`, com os `usuariosConversaAtiva`). A busca que falha sai nos avisos do
//!   gerenciador como [`AvisoChamada::Falhou`], com o texto do servidor quando há;
//! - **os participantes já conhecidos** (o "Ligar novamente" do histórico): como vieram;
//! - **a pessoa** (o "Ligar" do perfil, 8.4): voz, ela e eu.
//!
//! O "Já existe uma chamada em andamento" e a falha do servidor são do gerenciador.

use std::collections::HashSet;
use std::sync::Arc;

use conversa_dados::ConversasRepositorio;
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::conversa::{Conversa, TipoConversa};
use conversa_rede::ErroApi;
use tokio::sync::watch;

use crate::GerenciadorChamadas;
use crate::estado::AvisoChamada;
use crate::pecas::Futuro;

/// De onde vêm os membros do grupo (`GET /conversa/usuarios`): os ids, eu entre eles.
pub trait MembrosDaConversa: Send + Sync {
    fn membros(&self, conversa_id: i64) -> Futuro<'_, Result<Vec<i64>, ErroApi>>;
}

impl MembrosDaConversa for ConversasRepositorio {
    fn membros(&self, conversa_id: i64) -> Futuro<'_, Result<Vec<i64>, ErroApi>> {
        Box::pin(async move {
            let membros = ConversasRepositorio::membros(self, conversa_id).await?;
            Ok(membros.into_iter().map(|membro| membro.usuario_id).collect())
        })
    }
}

/// Liga a partir das conversas, do histórico e do perfil. Clonar é barato.
#[derive(Clone)]
pub struct Ligar {
    gerenciador: GerenciadorChamadas,
    membros: Arc<dyn MembrosDaConversa>,
    usuario: watch::Receiver<Option<i64>>,
}

impl Ligar {
    /// `usuario` é a conta da sessão (sem ela, nada liga).
    pub fn new(
        gerenciador: GerenciadorChamadas,
        membros: Arc<dyn MembrosDaConversa>,
        usuario: watch::Receiver<Option<i64>>,
    ) -> Self {
        Self {
            gerenciador,
            membros,
            usuario,
        }
    }

    fn eu(&self) -> Option<i64> {
        *self.usuario.borrow()
    }

    /// Liga na `conversa`: a direta, com o outro; o grupo, com os membros, buscados agora (a busca
    /// roda no runtime do gerenciador, e a tela não espera). `bots` são os ids dos bots (o
    /// `ids_dos_bots` dos contatos).
    pub fn ligar(&self, conversa: &Conversa, bots: &HashSet<i64>, tipo: TipoChamada) {
        self.ligar_na_conversa(conversa, bots, tipo, false);
    }

    /// O "Compartilhar tela" do cabeçalho do chat (CHA-02): as mesmas pessoas do [`ligar`](Self::ligar)
    /// de vídeo, mas a escolha da tela abre antes, e a chamada só começa depois de a pessoa
    /// escolher (o [`GerenciadorChamadas::ligar_com_tela`]).
    pub fn ligar_com_tela(&self, conversa: &Conversa, bots: &HashSet<i64>) {
        self.ligar_na_conversa(conversa, bots, TipoChamada::Video, true);
    }

    fn ligar_na_conversa(&self, conversa: &Conversa, bots: &HashSet<i64>, tipo: TipoChamada, com_tela: bool) {
        let Some(eu) = self.eu() else {
            return;
        };
        let conversa_id = conversa.id;
        match conversa.tipo {
            TipoConversa::Grupo => {
                let ligar = self.clone();
                self.gerenciador.no_runtime(async move {
                    match ligar.membros.membros(conversa_id).await {
                        Ok(membros) => ligar.chamar(tipo, com_tela, com_eu(membros, eu), Some(conversa_id)),
                        Err(erro) => {
                            tracing::warn!(
                                conversa = conversa_id,
                                "os membros do grupo não vieram para ligar: {}",
                                erro.para_registro()
                            );
                            ligar
                                .gerenciador
                                .avisar(AvisoChamada::Falhou(erro.texto_do_servidor().map(str::to_owned)));
                        }
                    }
                });
            }
            TipoConversa::Direta => {
                if conversa.com_bot(bots) {
                    tracing::info!(conversa = conversa_id, "a direta é com um bot: não liga");
                    return;
                }
                let Some(outro) = conversa.destinatario_id else {
                    return;
                };
                self.chamar(tipo, com_tela, com_eu(vec![outro], eu), Some(conversa_id));
            }
        }
    }

    /// Liga já, ou abre antes a escolha da tela (`com_tela`, CHA-02).
    fn chamar(&self, tipo: TipoChamada, com_tela: bool, participantes: Vec<i64>, conversa_id: Option<i64>) {
        if com_tela {
            self.gerenciador.ligar_com_tela(participantes, conversa_id);
        } else {
            self.gerenciador.ligar(tipo, participantes, conversa_id);
        }
    }

    /// Liga para os `participantes` já conhecidos (o "Ligar novamente" do histórico): o mesmo
    /// tipo e as mesmas pessoas; eu entro sozinho na lista.
    pub fn ligar_para(&self, tipo: TipoChamada, participantes: Vec<i64>, conversa_id: Option<i64>) {
        self.gerenciador.ligar(tipo, participantes, conversa_id);
    }

    /// Voz na direta `conversa_id` com `usuario_id` (o "Ligar" do perfil da pessoa, 8.4): ele e
    /// eu, sem buscar a conversa.
    pub fn ligar_para_usuario(&self, usuario_id: i64, conversa_id: i64) {
        let Some(eu) = self.eu() else {
            return;
        };
        self.gerenciador
            .ligar(TipoChamada::Audio, com_eu(vec![usuario_id], eu), Some(conversa_id));
    }
}

/// `outros` e eu, sem repetir, na ordem (o `(outros + eu).distinct()` do Kotlin).
fn com_eu(outros: Vec<i64>, eu: i64) -> Vec<i64> {
    let mut lista = Vec::with_capacity(outros.len() + 1);
    for usuario in outros.into_iter().chain([eu]) {
        if !lista.contains(&usuario) {
            lista.push(usuario);
        }
    }
    lista
}

#[cfg(test)]
mod testes {
    use super::com_eu;

    #[test]
    fn com_eu_vai_no_fim_sem_repetir() {
        assert_eq!(com_eu(vec![9], 7), [9, 7]);
        assert_eq!(com_eu(vec![7, 8, 8, 9], 7), [7, 8, 9]);
        assert_eq!(com_eu(Vec::new(), 7), [7]);
    }
}

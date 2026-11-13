//! A conversa aberta (TODO 3.2, FC-300, CON-09; ≈ K `feature/chat` `ChatTela.kt` e
//! `ChatViewModel.kt`; W `components/ChatHeader.vue`): o form ao lado da lista, com o cabeçalho.
//! As mensagens chegam na 3.3, e o campo de mensagem, na 3.9.
//!
//! O cabeçalho (como o web):
//! - **o avatar** com a inicial (ou o emoji do grupo) e, na direta, a bolinha do outro (2.15). O
//!   clique no do grupo abre o "Dados do grupo" (2.14). Na direta, o web abre o perfil da pessoa,
//!   que chega com ele (Etapa 8);
//! - **o título** (`descricao`, `nome` ou "Conversa #id") e, na direta com um bot, a pílula "Bot"
//!   com "Responde com a IA" (2.27);
//! - **o subtítulo**, nesta ordem: quem digita ou grava áudio (gravar vence, como no web; quem
//!   manda os nomes é a 3.17); no grupo, os nomes dos participantes (o `GET /conversa/usuarios`, de
//!   novo a cada WS 40 do grupo); na direta, a presença do outro (2.21: "nesta conversa", "ativo
//!   agora", "ausente" ou "visto por último ...");
//! - **os botões**: "Chamada de voz" e "Chamada de vídeo", cada um com a sua permissão (2.20) e
//!   nunca na direta com bot (2.27), ligados na Etapa 6; "Participantes e anexos" no grupo (o mesmo
//!   painel do avatar); "Pesquisar na conversa" (FC-505), ligado na Etapa 7.
//!
//! Abrir a conversa a marca como a aberta no núcleo (a minha presença manda o `conversa_id` no WS
//! 63 enquanto a janela está à mostra) e pede quem está com ela aberta (`GET /conversa/presentes`);
//! fechar desmarca.
//!
//! O que mexe nos componentes do form está no [`ligacao`].

pub mod ligacao;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use conversa_dados::{Estado, Eventos, Nucleo, PorConversa};
use conversa_modelo::conversa::{Contato, Conversa, MembroConversa, TipoConversa, ids_dos_bots};
use conversa_modelo::permissoes::{PermissoesDeUso, codigo};
use conversa_modelo::presenca::{PresencaContato, SubtituloPresenca, subtitulo_presenca};
use conversa_rede::tempo_real::EventoSocket;
use time::{OffsetDateTime, UtcOffset};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, watch};

use crate::telas::conversas::Presenca;
use crate::telas::mudanca_de;

/// Quem digita e quem grava áudio na conversa agora (sem mim), pelo nome. Quem manda chega na
/// 3.17; até lá, só os testes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AtividadeNaConversa {
    pub digitando: Vec<String>,
    pub gravando: Vec<String>,
}

/// A segunda linha do cabeçalho.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SubtituloDoChat {
    #[default]
    Nenhum,
    /// Alguém digita ou grava: os nomes (o grupo os mostra) e se é a gravação (em vermelho).
    Atividade { nomes: Vec<String>, gravando: bool },
    /// O grupo: os nomes dos participantes, na ordem do núcleo (pelo nome, como o Kotlin).
    Membros(Vec<String>),
    /// A direta: a presença do outro (nunca o [`SubtituloPresenca::Nenhum`]: aí é o
    /// [`SubtituloDoChat::Nenhum`]).
    Presenca(SubtituloPresenca),
}

/// O que o cabeçalho mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CabecalhoDoChat {
    pub titulo: String,
    /// O emoji do grupo, no lugar da inicial (CON-15).
    pub emoji: Option<String>,
    pub grupo: bool,
    /// A bolinha do outro da direta (2.15); no grupo, nenhuma.
    pub presenca: Presenca,
    /// A direta com um bot: a pílula "Bot", e nada de ligar (2.27).
    pub com_bot: bool,
    pub subtitulo: SubtituloDoChat,
    pub chamada_de_voz: bool,
    pub chamada_de_video: bool,
}

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoChat {
    /// `None` antes de a lista das conversas ter a conversa (e depois de ela sair).
    pub cabecalho: Option<CabecalhoDoChat>,
}

/// O que acontece uma vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDoChat {
    /// A conversa saiu da lista das conversas (eu saí do grupo, por aqui ou por outro caminho): o
    /// chat fecha.
    Sumiu,
}

/// O que chega de fora da conversa para o cabeçalho.
#[derive(Debug, Clone, Default)]
pub struct Arredores {
    /// Os ids dos bots entre os contatos (2.27).
    pub bots: HashSet<i64>,
    pub presencas: HashMap<i64, PresencaContato>,
    /// Quem está com esta conversa aberta agora (2.21).
    pub presentes: HashSet<i64>,
    /// Os participantes do grupo (`None` antes de chegarem).
    pub membros: Option<Vec<MembroConversa>>,
    pub atividade: AtividadeNaConversa,
    /// As permissões de uso de ligar (2.20).
    pub pode_chamada_de_voz: bool,
    pub pode_chamada_de_video: bool,
}

/// O cabeçalho de `conversa`, com `agora` e o `fuso` de cada instante (o "visto por último").
pub fn montar_cabecalho(
    conversa: &Conversa,
    arredores: &Arredores,
    agora: OffsetDateTime,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> CabecalhoDoChat {
    let grupo = conversa.tipo == TipoConversa::Grupo;
    let outro = conversa.destinatario_id.filter(|_| !grupo);
    let com_bot = conversa.com_bot(&arredores.bots);
    let atividade = &arredores.atividade;
    let (nomes, gravando) = if atividade.gravando.is_empty() {
        (&atividade.digitando, false)
    } else {
        (&atividade.gravando, true)
    };
    let subtitulo = if !nomes.is_empty() {
        SubtituloDoChat::Atividade {
            nomes: nomes.clone(),
            gravando,
        }
    } else if grupo {
        match &arredores.membros {
            Some(membros) if !membros.is_empty() => {
                SubtituloDoChat::Membros(membros.iter().map(|m| m.nome.clone()).collect())
            }
            _ => SubtituloDoChat::Nenhum,
        }
    } else {
        let presenca = outro.map(|id| {
            subtitulo_presenca(
                arredores.presencas.get(&id),
                arredores.presentes.contains(&id),
                agora,
                fuso,
            )
        });
        match presenca {
            None | Some(SubtituloPresenca::Nenhum) => SubtituloDoChat::Nenhum,
            Some(presenca) => SubtituloDoChat::Presenca(presenca),
        }
    };
    CabecalhoDoChat {
        titulo: conversa.titulo(),
        emoji: conversa.emoji.clone().filter(|e| !e.trim().is_empty()),
        grupo,
        presenca: outro
            .map(|id| Presenca::de(arredores.presencas.get(&id)))
            .unwrap_or_default(),
        com_bot,
        subtitulo,
        chamada_de_voz: arredores.pode_chamada_de_voz && !com_bot,
        chamada_de_video: arredores.pode_chamada_de_video && !com_bot,
    }
}

/// O que só o ViewModel muda: os participantes e quem digita ou grava.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Controle {
    membros: Option<Vec<MembroConversa>>,
    atividade: AtividadeNaConversa,
}

pub struct ChatViewModel {
    nucleo: Nucleo,
    conversa_id: i64,
    controle: Arc<Estado<Controle>>,
    estado: Arc<Estado<EstadoDoChat>>,
    eventos: Arc<Eventos<EventoDoChat>>,
    tarefas: Vec<tokio::task::AbortHandle>,
}

impl ChatViewModel {
    /// A conversa `conversa_id` aberta: ela vira a aberta no núcleo, e o cabeçalho começa a
    /// juntar o que mostra.
    pub fn new(nucleo: Nucleo, conversa_id: i64) -> Self {
        nucleo.definir_conversa_aberta(Some(conversa_id));
        let controle = Arc::new(Estado::new(Controle::default()));
        let estado = Arc::new(Estado::new(EstadoDoChat::default()));
        let eventos = Arc::new(Eventos::new());
        let fontes = Fontes {
            conversas: nucleo.conversas().assinar(),
            contatos: nucleo.contatos().map(|c| c.assinar_outros()),
            controle: controle.assinar(),
            presencas: nucleo.sincronizacao().map(|s| s.presenca().presencas().assinar()),
            presentes: nucleo.sincronizacao().map(|s| s.presenca().presentes().assinar()),
            permissoes: nucleo.permissoes().de_uso().assinar(),
        };
        let juntar = nucleo.rt().spawn(juntar(
            nucleo.clone(),
            conversa_id,
            fontes,
            Arc::clone(&controle),
            Arc::clone(&estado),
            Arc::clone(&eventos),
        ));
        // Quem está com a conversa aberta agora; depois, os WS 63 (2.21).
        if let Some(sync) = nucleo.sincronizacao() {
            let presenca = sync.presenca().clone();
            nucleo.rt().spawn(async move {
                presenca.carregar_presentes(conversa_id).await;
            });
        }
        let ouvir = nucleo.rt().spawn(ouvir_o_socket(
            nucleo.clone(),
            conversa_id,
            nucleo.tempo_real().assinar(),
            Arc::clone(&controle),
        ));
        Self {
            nucleo,
            conversa_id,
            controle,
            estado,
            eventos,
            tarefas: vec![juntar.abort_handle(), ouvir.abort_handle()],
        }
    }

    pub fn conversa_id(&self) -> i64 {
        self.conversa_id
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoChat> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDoChat> {
        self.eventos.assinar()
    }

    /// A conversa aberta é um grupo (pelo cabeçalho de agora).
    pub fn grupo(&self) -> bool {
        self.estado.atual().cabecalho.is_some_and(|c| c.grupo)
    }

    /// Quem digita e quem grava agora (o socket, na 3.17).
    pub fn definir_atividade(&self, atividade: AtividadeNaConversa) {
        self.controle.alterar(|c| {
            if c.atividade != atividade {
                c.atividade = atividade;
            }
        });
    }
}

impl Drop for ChatViewModel {
    /// As tarefas param, e a conversa deixa de ser a aberta (se outra não abriu antes).
    fn drop(&mut self) {
        for tarefa in &self.tarefas {
            tarefa.abort();
        }
        if self.nucleo.uso().situacao().atual().conversa_aberta == Some(self.conversa_id) {
            self.nucleo.definir_conversa_aberta(None);
        }
    }
}

/// Pede os participantes, se a conversa é um grupo (pela lista de agora). A falha deixa os de
/// antes (ou nenhum: o subtítulo fica vazio, como no web) e vai só ao registro.
fn carregar_os_membros(nucleo: &Nucleo, conversa_id: i64, controle: &Arc<Estado<Controle>>) {
    let grupo = nucleo
        .conversas()
        .atuais()
        .iter()
        .any(|c| c.id == conversa_id && c.tipo == TipoConversa::Grupo);
    if !grupo {
        return;
    }
    let nucleo = nucleo.clone();
    let controle = Arc::clone(controle);
    nucleo.rt().clone().spawn(async move {
        match nucleo.conversas().membros(conversa_id).await {
            Ok(membros) => controle.alterar(|c| c.membros = Some(membros)),
            Err(erro) => tracing::warn!(conversa_id, %erro, "os participantes do cabeçalho não vieram"),
        }
    });
}

/// O WS 40 da conversa (alguém entrou ou saiu do grupo): os participantes de novo. Os eventos
/// perdidos (o canal cheio) também pedem de novo.
async fn ouvir_o_socket(
    nucleo: Nucleo,
    conversa_id: i64,
    mut eventos: broadcast::Receiver<EventoSocket>,
    controle: Arc<Estado<Controle>>,
) {
    loop {
        match eventos.recv().await {
            Ok(EventoSocket::ConversaAtualizada { conversa_id: id, .. }) if id == conversa_id => {
                carregar_os_membros(&nucleo, conversa_id, &controle);
            }
            Ok(_) => {}
            Err(RecvError::Lagged(_)) => carregar_os_membros(&nucleo, conversa_id, &controle),
            Err(RecvError::Closed) => return,
        }
    }
}

/// Os canais que o cabeçalho junta (`None`: sem o banco, não há contatos nem presença).
struct Fontes {
    conversas: watch::Receiver<Vec<Conversa>>,
    contatos: Option<watch::Receiver<Vec<Contato>>>,
    controle: watch::Receiver<Controle>,
    presencas: Option<watch::Receiver<HashMap<i64, PresencaContato>>>,
    presentes: Option<watch::Receiver<PorConversa>>,
    permissoes: watch::Receiver<PermissoesDeUso>,
}

/// Junta as fontes e publica o estado a cada mudança. O grupo pede os participantes quando aparece
/// na lista (o grupo recém-criado pode abrir antes de a recarga dela chegar). A conversa que
/// estava na lista e saiu dela manda o [`EventoDoChat::Sumiu`], uma vez.
async fn juntar(
    nucleo: Nucleo,
    conversa_id: i64,
    mut f: Fontes,
    controle: Arc<Estado<Controle>>,
    estado: Arc<Estado<EstadoDoChat>>,
    eventos: Arc<Eventos<EventoDoChat>>,
) {
    let mut visto = false;
    loop {
        let conversa = f
            .conversas
            .borrow_and_update()
            .iter()
            .find(|c| c.id == conversa_id)
            .cloned();
        match (&conversa, visto) {
            (Some(c), false) => {
                visto = true;
                if c.tipo == TipoConversa::Grupo {
                    carregar_os_membros(&nucleo, conversa_id, &controle);
                }
            }
            (Some(_), true) => {}
            (None, true) => {
                visto = false;
                eventos.enviar(EventoDoChat::Sumiu);
            }
            (None, false) => {}
        }
        let controle = f.controle.borrow_and_update().clone();
        let permissoes = f.permissoes.borrow_and_update().clone();
        let arredores = Arredores {
            bots: f
                .contatos
                .as_mut()
                .map(|c| ids_dos_bots(&c.borrow_and_update()))
                .unwrap_or_default(),
            presencas: f
                .presencas
                .as_mut()
                .map(|p| p.borrow_and_update().clone())
                .unwrap_or_default(),
            presentes: f
                .presentes
                .as_mut()
                .and_then(|p| p.borrow_and_update().get(&conversa_id).cloned())
                .unwrap_or_default(),
            membros: controle.membros,
            atividade: controle.atividade,
            pode_chamada_de_voz: permissoes.pode(codigo::CHAMADA_AUDIO),
            pode_chamada_de_video: permissoes.pode(codigo::CHAMADA_VIDEO),
        };
        let agora = OffsetDateTime::now_utc();
        estado.definir(EstadoDoChat {
            cabecalho: conversa
                .as_ref()
                .map(|c| montar_cabecalho(c, &arredores, agora, conversa_registro::fuso_local)),
        });
        let mudou = tokio::select! {
            r = f.conversas.changed() => r,
            r = f.controle.changed() => r,
            r = f.permissoes.changed() => r,
            r = mudanca_de(&mut f.contatos) => r,
            r = mudanca_de(&mut f.presencas) => r,
            r = mudanca_de(&mut f.presentes) => r,
        };
        if mudou.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::presenca::{EstadoPresenca, VistoPorUltimo};
    use time::macros::{datetime, offset};

    use super::*;

    const AGORA: OffsetDateTime = datetime!(2026-11-13 15:00 UTC);

    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    fn conversa(id: i64, tipo: TipoConversa, descricao: Option<&str>, destinatario: Option<i64>) -> Conversa {
        Conversa {
            id,
            tipo,
            descricao: descricao.map(Into::into),
            nome: None,
            destinatario_id: destinatario,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: None,
            emoji: None,
            chamada: false,
        }
    }

    fn membro(usuario_id: i64, nome: &str) -> MembroConversa {
        MembroConversa {
            vinculo_id: 300 + usuario_id,
            usuario_id,
            nome: nome.into(),
            avatar_url: None,
        }
    }

    fn presenca(estado: EstadoPresenca, visto_em: Option<OffsetDateTime>) -> PresencaContato {
        PresencaContato { estado, visto_em }
    }

    fn podendo_ligar() -> Arredores {
        Arredores {
            pode_chamada_de_voz: true,
            pode_chamada_de_video: true,
            ..Arredores::default()
        }
    }

    #[test]
    fn o_grupo_mostra_os_participantes_e_a_atividade_vence() {
        let grupo = Conversa {
            emoji: Some("🏠".into()),
            ..conversa(44, TipoConversa::Grupo, Some("Projeto"), None)
        };
        let mut arredores = podendo_ligar();
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(cab.titulo, "Projeto");
        assert_eq!(cab.emoji.as_deref(), Some("🏠"));
        assert!(cab.grupo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Nenhum,
            "antes de os participantes chegarem"
        );
        assert_eq!(cab.presenca, Presenca::Nenhuma, "o grupo não tem bolinha");
        assert!(cab.chamada_de_voz && cab.chamada_de_video);

        arredores.membros = Some(vec![membro(7, "Ana Souza"), membro(8, "Bruno Lima")]);
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Membros(vec!["Ana Souza".into(), "Bruno Lima".into()])
        );

        // Quem digita vence os participantes; quem grava vence quem digita.
        arredores.atividade.digitando = vec!["Bruno".into()];
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Atividade {
                nomes: vec!["Bruno".into()],
                gravando: false
            }
        );
        arredores.atividade.gravando = vec!["Carla".into()];
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Atividade {
                nomes: vec!["Carla".into()],
                gravando: true
            }
        );
    }

    #[test]
    fn a_direta_mostra_a_presenca_do_outro_e_a_bolinha() {
        let direta = conversa(42, TipoConversa::Direta, None, Some(8));
        let mut arredores = podendo_ligar();
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert!(!cab.grupo);
        assert_eq!(cab.subtitulo, SubtituloDoChat::Nenhum, "offline sem o visto: nada");
        assert_eq!(cab.presenca, Presenca::Nenhuma);

        arredores.presencas.insert(8, presenca(EstadoPresenca::Ativo, None));
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert_eq!(cab.subtitulo, SubtituloDoChat::Presenca(SubtituloPresenca::AtivoAgora));
        assert_eq!(cab.presenca, Presenca::Ativo);

        // Ausente e com esta conversa aberta: "nesta conversa", com o visto.
        arredores.presencas.insert(
            8,
            presenca(EstadoPresenca::Ausente, Some(datetime!(2026-11-13 14:05 UTC))),
        );
        arredores.presentes.insert(8);
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Presenca(SubtituloPresenca::NestaConversa(Some(VistoPorUltimo::Hoje {
                hora: "11:05".into()
            })))
        );
        assert_eq!(cab.presenca, Presenca::Ausente);

        // Na direta, a atividade também vence a presença (os nomes não aparecem, mas vêm).
        arredores.atividade.digitando = vec!["Bruno".into()];
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert!(matches!(
            cab.subtitulo,
            SubtituloDoChat::Atividade { gravando: false, .. }
        ));
    }

    #[test]
    fn ligar_segue_as_permissoes_e_nunca_com_bot() {
        let direta = conversa(42, TipoConversa::Direta, None, Some(8));
        let so_voz = Arredores {
            pode_chamada_de_voz: true,
            ..Arredores::default()
        };
        let cab = montar_cabecalho(&direta, &so_voz, AGORA, sao_paulo);
        assert!(cab.chamada_de_voz);
        assert!(!cab.chamada_de_video);
        assert!(!cab.com_bot);

        let com_bot = Arredores {
            bots: HashSet::from([8]),
            ..podendo_ligar()
        };
        let cab = montar_cabecalho(&direta, &com_bot, AGORA, sao_paulo);
        assert!(cab.com_bot);
        assert!(!cab.chamada_de_voz && !cab.chamada_de_video, "bot nunca atende");

        // O grupo com um bot entre os participantes não é "com bot" (só a direta).
        let grupo = conversa(44, TipoConversa::Grupo, Some("Projeto"), None);
        let cab = montar_cabecalho(&grupo, &com_bot, AGORA, sao_paulo);
        assert!(!cab.com_bot);
        assert!(cab.chamada_de_voz && cab.chamada_de_video);
    }
}

//! A pasta aberta (TODO 3.22, FC-318, MSG-24; W `components/ChatDaPasta.vue` e o `abrirPasta`,
//! `carregarAnteriores` e `tirarMensagens` do `stores/pastas.ts`; K `TelaPastaAberta` e
//! `ListaDaPasta`): só as mensagens de uma pasta, por cima das mensagens e do campo do chat (o chat
//! fica como estava por baixo). Abre pelo clique na pasta do painel ou numa bolinha da bolha; fecha
//! pelo "Voltar ao chat", pelo Esc, com outra conversa e quando a pasta some da lista (excluída, ou
//! que deixou de ser compartilhada comigo). Quem abre e fecha é o [`ligacao`].
//!
//! - **As mensagens** vêm do `GET /pasta/mensagens` (o `PastasRepositorio::mensagens`), 50 por vez,
//!   da mais antiga para a mais nova: ao abrir, as mais recentes, e perto do topo, as anteriores à
//!   mais antiga à mostra. As ocultas vêm junto e aparecem como "Mensagem oculta". Nada vai ao
//!   banco, e nada é marcado como recebido ou visto (a rota não marca; esta tela não manda o WS 3).
//! - **Pôr ou tirar** a pasta aqui, no painel, no outro aparelho ou pela outra pessoa (o WS 67 com
//!   `acao`): a pasta relê as mais recentes (o `mensagens_mudaram` do repositório), como o
//!   `recarregarAberta` do web.
//! - **"Tirar da pasta"** (do menu da mensagem, ou das selecionadas pela pílula): o
//!   `DELETE /pasta/mensagens` com o corpo JSON; a recusa vira o aviso do web.
//! - **Selecionar**: o Ctrl + clique na mensagem, o retângulo arrastado ao lado delas (7.27, o
//!   mesmo do chat: `chat::selecao::retangulo`), ou o "Selecionar" do menu (o Kotlin). O Esc
//!   primeiro limpa a seleção; depois, volta ao chat.
//!
//! Aqui não se envia nada (sem campo), nem "Pedir confirmação" nem "Ocultar" (o web tira os dois do
//! menu da pasta).

pub mod ligacao;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use conversa_dados::{Estado, Eventos, Nucleo, PastasPorConversa};
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::pasta::{MENSAGENS_POR_PAGINA_DA_PASTA, Pasta};
use conversa_rede::ErroApi;
use tokio::sync::{broadcast, watch};

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// O topo da pasta aberta: o nome, a cor do ícone e a contagem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CabecalhoDaPasta {
    pub nome: String,
    /// A cor como veio do servidor; vazia ou fora de `#rrggbb`, a principal do tema.
    pub cor: String,
    /// O `mensagens` do servidor (S31: conta também as ocultas).
    pub mensagens: i32,
    pub compartilhada: bool,
}

impl CabecalhoDaPasta {
    fn de(pasta: &Pasta) -> Self {
        Self {
            nome: pasta.nome.clone(),
            cor: pasta.cor.clone(),
            mensagens: pasta.mensagens.max(0),
            compartilhada: pasta.compartilhada,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EstadoDaPastaAberta {
    pub cabecalho: CabecalhoDaPasta,
    /// A pasta saiu da lista da conversa (excluída, ou que deixou de ser compartilhada): a tela
    /// fecha (o `carregar` do web).
    pub sumiu: bool,
    /// Da mais antiga para a mais nova.
    pub mensagens: Arc<Vec<Mensagem>>,
    /// Uma leitura em andamento (a das recentes ou a das anteriores).
    pub carregando: bool,
    /// A primeira leitura já voltou (antes, a lista vazia é "Carregando mensagens").
    pub carregou: bool,
    /// Não há mais anteriores (a última leitura trouxe menos de 50).
    pub fim: bool,
    /// A primeira leitura falhou: o texto e o "Tentar de novo".
    pub falha: Option<String>,
    /// As selecionadas, na ordem em que foram escolhidas.
    pub selecionadas: Vec<i64>,
    /// A conta da sessão (as minhas ficam à direita).
    pub eu: i64,
}

/// O que acontece uma vez: o pedido recusado vira o aviso do web, com o título da ação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDaPastaAberta {
    Erro { titulo: String, mensagem: String },
}

/// "1 mensagem", "3 mensagens", com " · compartilhada" na compartilhada (o topo do web).
pub fn texto_da_contagem(cabecalho: &CabecalhoDaPasta) -> String {
    let contagem = if cabecalho.mensagens == 1 {
        aylis::tr("1 mensagem")
    } else {
        aylis::tr_with("{0} mensagens", &[&cabecalho.mensagens])
    };
    if cabecalho.compartilhada {
        aylis::tr_with("· {0} · compartilhada", &[&contagem])
    } else {
        format!("· {contagem}")
    }
}

/// "1 selecionada", "3 selecionadas" (a pílula da seleção).
pub fn texto_das_selecionadas(quantas: usize) -> String {
    if quantas == 1 {
        aylis::tr("1 selecionada")
    } else {
        aylis::tr_with("{0} selecionadas", &[&quantas])
    }
}

/// Junta as `anteriores` (da mais antiga para a mais nova) antes das `atuais`, sem repetir as que
/// já estão.
pub fn juntar_as_anteriores(anteriores: Vec<Mensagem>, atuais: &[Mensagem]) -> Vec<Mensagem> {
    let mut lista: Vec<Mensagem> = anteriores
        .into_iter()
        .filter(|m| !atuais.iter().any(|a| a.id == m.id))
        .collect();
    lista.extend(atuais.iter().cloned());
    lista
}

pub struct PastaAbertaViewModel {
    nucleo: Nucleo,
    conversa_id: i64,
    pasta_id: i64,
    estado: Arc<Estado<EstadoDaPastaAberta>>,
    eventos: Arc<Eventos<EventoDaPastaAberta>>,
    /// Muda a cada leitura das recentes: a resposta de uma leitura mais velha (das recentes ou das
    /// anteriores) não entra.
    leitura: Arc<AtomicU64>,
    tarefas: Vec<tokio::task::AbortHandle>,
}

impl PastaAbertaViewModel {
    /// A pasta `pasta_id` da direta `conversa_id`: as mais recentes começam a chegar.
    pub fn new(nucleo: Nucleo, conversa_id: i64, pasta_id: i64) -> Self {
        let pasta = nucleo
            .pastas()
            .and_then(|p| p.da_conversa(conversa_id))
            .and_then(|lista| lista.into_iter().find(|p| p.id == pasta_id));
        let estado = Arc::new(Estado::new(EstadoDaPastaAberta {
            cabecalho: pasta.as_ref().map(CabecalhoDaPasta::de).unwrap_or_default(),
            carregando: true,
            eu: (*nucleo.usuario().borrow()).unwrap_or_default(),
            ..EstadoDaPastaAberta::default()
        }));
        let mut vm = Self {
            nucleo,
            conversa_id,
            pasta_id,
            estado,
            eventos: Arc::new(Eventos::new()),
            leitura: Arc::new(AtomicU64::new(0)),
            tarefas: Vec::new(),
        };
        let lista = vm.nucleo.pastas().map(|p| p.pastas().assinar());
        let topo = vm
            .nucleo
            .rt()
            .spawn(acompanhar_a_lista(conversa_id, pasta_id, lista, Arc::clone(&vm.estado)));
        vm.tarefas.push(topo.abort_handle());
        if let Some(mudaram) = vm.nucleo.pastas().map(|p| p.mensagens_mudaram().assinar()) {
            let reler = vm.nucleo.rt().spawn(reler_quando_mudar(
                vm.nucleo.clone(),
                pasta_id,
                mudaram,
                Arc::clone(&vm.estado),
                Arc::clone(&vm.leitura),
            ));
            vm.tarefas.push(reler.abort_handle());
        }
        vm.recarregar();
        vm
    }

    pub fn conversa_id(&self) -> i64 {
        self.conversa_id
    }

    pub fn pasta_id(&self) -> i64 {
        self.pasta_id
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDaPastaAberta> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDaPastaAberta> {
        self.eventos.assinar()
    }

    /// As mais recentes de novo (ao abrir, o "Tentar de novo"). A lista de antes some, como no web.
    pub fn recarregar(&self) {
        self.nucleo.rt().spawn(ler_as_recentes(
            self.nucleo.clone(),
            self.pasta_id,
            Arc::clone(&self.estado),
            Arc::clone(&self.leitura),
        ));
    }

    /// Perto do topo: as 50 anteriores à mais antiga à mostra. Nada com uma leitura em andamento,
    /// sem mais anteriores ou com a lista vazia.
    pub fn carregar_anteriores(&self) {
        let atual = self.estado.atual();
        let Some(primeira) = atual.mensagens.first().map(|m| m.id) else {
            return;
        };
        if atual.fim || atual.carregando {
            return;
        }
        self.estado.alterar(|e| e.carregando = true);
        let (nucleo, pasta_id, estado) = (self.nucleo.clone(), self.pasta_id, Arc::clone(&self.estado));
        let leitura = Arc::clone(&self.leitura);
        let esta = leitura.load(Ordering::SeqCst);
        self.nucleo.rt().spawn(async move {
            let Some(pastas) = nucleo.pastas() else {
                return;
            };
            let resposta = pastas.mensagens(pasta_id, primeira).await;
            // As recentes foram lidas de novo no meio: quem acaba de carregar é ela.
            if leitura.load(Ordering::SeqCst) != esta {
                return;
            }
            estado.alterar(|e| {
                e.carregando = false;
                if let Ok(anteriores) = resposta {
                    e.fim = anteriores.len() < MENSAGENS_POR_PAGINA_DA_PASTA;
                    e.mensagens = Arc::new(juntar_as_anteriores(anteriores, &e.mensagens));
                }
            });
        });
    }

    /// O Ctrl + clique, ou o "Selecionar" do menu: entra na seleção, ou sai.
    pub fn alternar_selecao(&self, mensagem_id: i64) {
        self.estado.alterar(|e| {
            if let Some(posicao) = e.selecionadas.iter().position(|&id| id == mensagem_id) {
                e.selecionadas.remove(posicao);
            } else {
                e.selecionadas.push(mensagem_id);
            }
        });
    }

    /// O retângulo (7.27; W `definir`): a seleção passa a ser `ids`, sem repetir. Só as que estão
    /// na pasta à mostra entram.
    pub fn definir_selecao(&self, ids: &[i64]) {
        self.estado.alterar(|e| {
            let mut novas: Vec<i64> = Vec::with_capacity(ids.len());
            for &id in ids {
                if !novas.contains(&id) && e.mensagens.iter().any(|m| m.id == id) {
                    novas.push(id);
                }
            }
            if novas != e.selecionadas {
                e.selecionadas = novas;
            }
        });
    }

    /// O × da pílula, ou o Esc com seleção.
    pub fn limpar_selecao(&self) {
        self.estado.alterar(|e| e.selecionadas.clear());
    }

    /// "Tirar da pasta" de uma (`Some`) ou das selecionadas (`None`). Na volta, elas saem da lista
    /// e da seleção (e a pasta relê, pelo aviso do repositório).
    pub fn tirar(&self, mensagem: Option<i64>) {
        let ids = match mensagem {
            Some(id) => vec![id],
            None => self.estado.atual().selecionadas,
        };
        let Some(pasta) = self
            .nucleo
            .pastas()
            .and_then(|p| p.da_conversa(self.conversa_id))
            .and_then(|lista| lista.into_iter().find(|p| p.id == self.pasta_id))
        else {
            return;
        };
        if ids.is_empty() {
            return;
        }
        let (nucleo, estado, eventos) = (self.nucleo.clone(), Arc::clone(&self.estado), Arc::clone(&self.eventos));
        self.nucleo.rt().spawn(async move {
            let Some(pastas) = nucleo.pastas() else {
                return;
            };
            match pastas.tirar(&pasta, &ids).await {
                Ok(()) => estado.alterar(|e| {
                    e.mensagens = Arc::new(e.mensagens.iter().filter(|m| !ids.contains(&m.id)).cloned().collect());
                    e.selecionadas.retain(|id| !ids.contains(id));
                }),
                Err(erro) => eventos.enviar(EventoDaPastaAberta::Erro {
                    titulo: aylis::tr("Não foi possível tirar da pasta"),
                    mensagem: mensagens::erro_api(&erro, &nome_do_servidor(&nucleo)),
                }),
            }
        });
    }
}

impl Drop for PastaAbertaViewModel {
    fn drop(&mut self) {
        for tarefa in &self.tarefas {
            tarefa.abort();
        }
    }
}

/// Lê as mais recentes da pasta. A primeira falha aparece; depois, a lista de antes fica, e o erro
/// vai só ao registro (o repositório o registra).
async fn ler_as_recentes(
    nucleo: Nucleo,
    pasta_id: i64,
    estado: Arc<Estado<EstadoDaPastaAberta>>,
    leitura: Arc<AtomicU64>,
) {
    let esta = leitura.fetch_add(1, Ordering::SeqCst) + 1;
    estado.alterar(|e| {
        e.carregando = true;
        e.falha = None;
    });
    let Some(pastas) = nucleo.pastas() else {
        return;
    };
    let resposta: Result<Vec<Mensagem>, ErroApi> = pastas.mensagens(pasta_id, 0).await;
    if leitura.load(Ordering::SeqCst) != esta {
        return;
    }
    let falha = resposta
        .as_ref()
        .err()
        .map(|erro| mensagens::erro_api(erro, &nome_do_servidor(&nucleo)));
    estado.alterar(|e| {
        e.carregando = false;
        match resposta {
            Ok(lista) => {
                e.fim = lista.len() < MENSAGENS_POR_PAGINA_DA_PASTA;
                e.selecionadas.retain(|id| lista.iter().any(|m| m.id == *id));
                e.mensagens = Arc::new(lista);
                e.carregou = true;
            }
            Err(_) if !e.carregou => e.falha = falha,
            Err(_) => {}
        }
    });
}

/// O topo acompanha a lista de pastas da conversa (o nome, a cor, a contagem), e a pasta que saiu
/// dela fecha a tela.
async fn acompanhar_a_lista(
    conversa_id: i64,
    pasta_id: i64,
    mut lista: Option<watch::Receiver<PastasPorConversa>>,
    estado: Arc<Estado<EstadoDaPastaAberta>>,
) {
    loop {
        let pastas = lista
            .as_mut()
            .and_then(|l| l.borrow_and_update().get(&conversa_id).cloned());
        if let Some(pastas) = pastas {
            let esta = pastas.iter().find(|p| p.id == pasta_id);
            estado.alterar(|e| match esta {
                Some(pasta) => e.cabecalho = CabecalhoDaPasta::de(pasta),
                None => e.sumiu = true,
            });
        }
        if crate::telas::mudanca_de(&mut lista).await.is_err() {
            return;
        }
    }
}

/// A pasta ganhou ou perdeu mensagens (aqui, no painel, no outro aparelho, pela outra pessoa): as
/// recentes de novo.
async fn reler_quando_mudar(
    nucleo: Nucleo,
    pasta_id: i64,
    mut mudaram: broadcast::Receiver<i64>,
    estado: Arc<Estado<EstadoDaPastaAberta>>,
    leitura: Arc<AtomicU64>,
) {
    loop {
        match mudaram.recv().await {
            Ok(id) if id == pasta_id => {
                ler_as_recentes(nucleo.clone(), pasta_id, Arc::clone(&estado), Arc::clone(&leitura)).await;
            }
            Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            Err(broadcast::error::RecvError::Closed) => return,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn mensagem(id: i64) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: time::macros::datetime!(2026-11-14 12:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos: Vec::new(),
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    #[test]
    fn os_textos_do_topo_e_da_pilula_sao_os_do_web() {
        let mut topo = CabecalhoDaPasta {
            nome: "Trabalho".into(),
            cor: String::new(),
            mensagens: 1,
            compartilhada: false,
        };
        assert_eq!(texto_da_contagem(&topo), "· 1 mensagem");
        topo.mensagens = 3;
        topo.compartilhada = true;
        assert_eq!(texto_da_contagem(&topo), "· 3 mensagens · compartilhada");
        assert_eq!(texto_das_selecionadas(1), "1 selecionada");
        assert_eq!(texto_das_selecionadas(4), "4 selecionadas");
    }

    #[test]
    fn as_anteriores_entram_antes_sem_repetir() {
        let atuais = [mensagem(30), mensagem(40)];
        let juntas = juntar_as_anteriores(vec![mensagem(10), mensagem(20), mensagem(30)], &atuais);
        let ids: Vec<i64> = juntas.iter().map(|m| m.id).collect();
        assert_eq!(ids, [10, 20, 30, 40]);
    }
}

//! A lista de conversas (TODO 2.6, FC-204, CON-01; 2.9, FC-206, CON-02; ≈ K `feature/conversas`
//! `ConversasViewModel.kt`; W `components/ChatSidebar.vue`): o que cada linha mostra e o
//! ViewModel que junta as entradas.
//!
//! As entradas da lista:
//! - as conversas do [`ConversasRepositorio`](conversa_dados::ConversasRepositorio), que segue o
//!   banco local, e a primeira carga da sessão (sem ela, a lista vazia é "carregando");
//! - os contatos sem o próprio usuário (o `ContatosRepositorio`, 2.8), para a "Nova conversa";
//! - o controle da tela: a carga em andamento, o erro dela, as seções abertas e o termo da busca;
//! - os sinais de cada conversa ([`SinaisDaLista`]: a presença do outro da direta, quem digita e
//!   quem grava áudio), do `PresencaRepositorio`: a presença (2.15: a bolinha da direta e a de
//!   cada contato da "Nova conversa") e os WS 4 e 5 (3.17: os pontinhos da linha, e o gravando
//!   vence o digitando, 2.29).
//!
//! Com termo na busca, a lista é uma só (sem as seções, as arquivadas com a etiqueta) e, no fim,
//! a "Nova conversa": os contatos sem direta que combinam. O clique num deles abre a direta
//! (`obter_ou_criar_direta`, 2.8); a falha vira o aviso com "Tentar de novo" (S8).
//!
//! "Fixar" e "Desafixar" pelo menu da linha e o arraste das fixadas, sem termo (2.10, CON-03):
//! a ordem nova vale na hora, e o erro do servidor traz a dele de volta.
//!
//! As regras puras (a ordem, a prévia, o rótulo da hora, as seções e a busca) estão no
//! `conversa_modelo::lista`. O que mexe nos componentes está no [`ligacao`].

pub mod ligacao;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use conversa_dados::{ErroDaDireta, Estado, Eventos, Nucleo, PorConversa};
use conversa_modelo::conversa::{Contato, Conversa, TipoConversa};
use conversa_modelo::lista::{
    PreviaConversa, RotuloData, buscar, nao_lidas_na_lista, previa_da_conversa, rotulo_data, separar_secoes,
};
use conversa_modelo::presenca::{EstadoPresenca, PresencaContato};
use time::OffsetDateTime;
use tokio::sync::{broadcast, watch};

use super::dados_do_grupo::identificador_da_imagem;
use super::login::nome_do_servidor;
use super::{EstadoDaTela, mudanca_de};
use crate::mensagens;

/// A bolinha do avatar da direta (PRE-01): verde (ativo), amarela (ausente) ou nenhuma (offline).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Presenca {
    #[default]
    Nenhuma,
    Ativo,
    Ausente,
}

impl Presenca {
    /// A bolinha da presença que o núcleo tem (quem não está nele está offline, sem bolinha).
    pub fn de(presenca: Option<&PresencaContato>) -> Self {
        match presenca.map(|p| p.estado) {
            Some(EstadoPresenca::Ativo) => Self::Ativo,
            Some(EstadoPresenca::Ausente) => Self::Ausente,
            Some(EstadoPresenca::Offline) | None => Self::Nenhuma,
        }
    }
}

/// Junta a presença do núcleo aos `sinais` da tela: os que a tela já tem valem (o exemplo os põe à
/// mão); o offline não entra (é a falta da bolinha).
pub fn com_a_presenca(mut sinais: SinaisDaLista, presencas: &HashMap<i64, PresencaContato>) -> SinaisDaLista {
    for (&usuario, presenca) in presencas {
        let bolinha = Presenca::de(Some(presenca));
        if bolinha != Presenca::Nenhuma {
            sinais.presenca.entry(usuario).or_insert(bolinha);
        }
    }
    sinais
}

/// Junta aos `sinais` as conversas em que alguém digita ou grava agora (os WS 4 e 5 da presença,
/// que nunca têm o meu).
pub fn com_a_atividade(mut sinais: SinaisDaLista, digitando: &PorConversa, gravando: &PorConversa) -> SinaisDaLista {
    for (conversas, quem) in [(&mut sinais.digitando, digitando), (&mut sinais.gravando, gravando)] {
        conversas.extend(quem.iter().filter(|(_, ids)| !ids.is_empty()).map(|(id, _)| *id));
    }
    sinais
}

/// Uma conversa como a linha mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemConversa {
    pub id: i64,
    pub titulo: String,
    /// O emoji do grupo, no lugar da inicial (CON-15).
    pub emoji: Option<String>,
    /// A foto do avatar (CON-01, CON-15): o identificador validado do `avatar_url` (na direta, o
    /// do outro; no grupo, a imagem dele). Vence o emoji e a inicial.
    pub foto: Option<String>,
    /// O ícone de pessoas depois do nome, com "Conversa em grupo" (web `e33ecba`).
    pub grupo: bool,
    pub fixada: bool,
    /// O contador; zero nas arquivadas (CON-04).
    pub nao_lidas: i32,
    pub previa: PreviaConversa,
    /// Sem mensagem, sem rótulo.
    pub rotulo: Option<RotuloData>,
    pub presenca: Presenca,
    pub digitando: bool,
    /// Gravando vence digitando (ENV-16, web `f351190`).
    pub gravando: bool,
    /// A etiqueta "Arquivada": só com termo na busca, quando a arquivada aparece no meio das
    /// outras (CON-02).
    pub etiqueta_arquivada: bool,
    /// A conversa está arquivada (com ou sem termo): o menu dela é outro (2.11).
    pub arquivada: bool,
    /// A fixada sem termo na busca: arrasta para mudar de lugar entre as fixadas (CON-03; W
    /// `podeArrastar`).
    pub arrastavel: bool,
}

/// Um contato da "Nova conversa" como a linha mostra: o nome e a bolinha (CON-02, PRE-01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemContato {
    pub id: i64,
    pub nome: String,
    /// A foto do avatar, pelo identificador validado do `avatar_url` do contato (hoje o
    /// `GET /usuario/contatos` não a traz, doc 01 §6).
    pub foto: Option<String>,
    pub presenca: Presenca,
}

/// As seções recolhíveis no fim da lista (CON-01; web `769bd7d`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecaoDaLista {
    Chamadas,
    Arquivadas,
}

/// Uma linha da lista: uma conversa, o cabeçalho de uma seção, o da "Nova conversa" ou um contato
/// dela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinhaDaLista {
    Conversa(ItemConversa),
    Secao {
        secao: SecaoDaLista,
        quantas: usize,
        aberta: bool,
    },
    /// O cabeçalho "Nova conversa", que não recolhe (só aparece com termo na busca).
    NovaConversa,
    Contato(ItemContato),
}

/// O estado da tela: as linhas, na ordem.
pub type EstadoDaLista = EstadoDaTela<Vec<LinhaDaLista>>;

/// O que chega de fora das conversas, por conversa (2.7 e 2.15).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SinaisDaLista {
    /// Pelo id do usuário (o `destinatario_id` da direta).
    pub presenca: HashMap<i64, Presenca>,
    /// Os ids das conversas em que alguém (que não sou eu) digita.
    pub digitando: HashSet<i64>,
    /// Os ids das conversas em que alguém (que não sou eu) grava áudio.
    pub gravando: HashSet<i64>,
}

/// O controle da tela, que só o ViewModel muda.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ControleDaLista {
    /// O `GET /conversas` a caminho.
    pub atualizando: bool,
    /// O texto do último erro da carga (some na próxima).
    pub erro: Option<String>,
    /// As seções abertas (começam fechadas, como no web).
    pub abertas: HashSet<SecaoDaLista>,
    /// O que está no "Pesquisar..." (em branco, a lista com as seções).
    pub termo: String,
}

/// O que acontece uma vez na lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDaLista {
    /// A direta com o contato da "Nova conversa" está pronta e na lista. Abrir a conversa é da
    /// Etapa 3 (3.2, FC-300).
    DiretaAberta(i64),
    /// A direta não abriu: o aviso, com "Tentar de novo".
    FalhaNaDireta(FalhaNaDireta),
}

/// A falha ao abrir a direta com um contato (S8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FalhaNaDireta {
    pub contato_id: i64,
    pub nome: String,
    /// O texto do erro, para a pessoa (`mensagens::erro_api`).
    pub erro: String,
    /// A conversa foi criada, mas os membros não entraram todos: a nova tentativa termina essa.
    pub incompleta: bool,
}

/// A conversa como a linha mostra, com `agora` no fuso local (o rótulo da hora).
pub fn item_da_conversa(conversa: &Conversa, sinais: &SinaisDaLista, agora: OffsetDateTime) -> ItemConversa {
    let presenca = match (conversa.tipo, conversa.destinatario_id) {
        (TipoConversa::Direta, Some(usuario)) => sinais.presenca.get(&usuario).copied().unwrap_or_default(),
        _ => Presenca::Nenhuma,
    };
    let gravando = sinais.gravando.contains(&conversa.id);
    ItemConversa {
        id: conversa.id,
        titulo: conversa.titulo(),
        emoji: conversa.emoji.clone().filter(|e| !e.trim().is_empty()),
        foto: conversa.avatar_url.as_ref().and_then(identificador_da_imagem),
        grupo: conversa.tipo == TipoConversa::Grupo,
        // Como no web: a arquivada não mostra o alfinete.
        fixada: conversa.fixada() && !conversa.arquivada(),
        nao_lidas: nao_lidas_na_lista(conversa),
        previa: previa_da_conversa(conversa),
        rotulo: conversa
            .ultima_mensagem_em
            .filter(|_| conversa.ultima_mensagem_id > 0)
            .map(|instante| rotulo_data(no_fuso_local(instante), agora)),
        presenca,
        digitando: !gravando && sinais.digitando.contains(&conversa.id),
        gravando,
        etiqueta_arquivada: false,
        arquivada: conversa.arquivada(),
        arrastavel: false,
    }
}

/// O contato da "Nova conversa" como a linha mostra.
pub fn item_do_contato(contato: &Contato, sinais: &SinaisDaLista) -> ItemContato {
    ItemContato {
        id: contato.id,
        nome: contato.nome.clone(),
        foto: contato.avatar_url.as_ref().and_then(identificador_da_imagem),
        presenca: sinais.presenca.get(&contato.id).copied().unwrap_or_default(),
    }
}

/// As linhas da lista (K `ConversasViewModel.montarEstado`; W `itensLista`):
/// - sem termo, as principais e, no fim, "Chamadas (N)" e "Arquivadas (N)", cada uma com as
///   conversas dela quando aberta;
/// - com termo, as conversas que combinam numa lista só (a arquivada com a etiqueta) e, depois,
///   a "Nova conversa" com os contatos sem direta que combinam (só se houver algum).
///
/// Só sem termo a fixada arrasta (doc 03 §7.2).
pub fn montar_linhas(
    conversas: &[Conversa],
    contatos: &[Contato],
    sinais: &SinaisDaLista,
    controle: &ControleDaLista,
    agora: OffsetDateTime,
) -> Vec<LinhaDaLista> {
    let item = |c: &Conversa| {
        let item = item_da_conversa(c, sinais, agora);
        LinhaDaLista::Conversa(ItemConversa {
            arrastavel: item.fixada,
            ..item
        })
    };
    if let Some(achou) = buscar(conversas, contatos, &controle.termo) {
        let mut linhas: Vec<LinhaDaLista> = achou
            .conversas
            .iter()
            .map(|c| {
                LinhaDaLista::Conversa(ItemConversa {
                    etiqueta_arquivada: c.arquivada(),
                    ..item_da_conversa(c, sinais, agora)
                })
            })
            .collect();
        if !achou.contatos.is_empty() {
            linhas.push(LinhaDaLista::NovaConversa);
            linhas.extend(
                achou
                    .contatos
                    .iter()
                    .map(|c| LinhaDaLista::Contato(item_do_contato(c, sinais))),
            );
        }
        return linhas;
    }
    let secoes = separar_secoes(conversas);
    let mut linhas: Vec<LinhaDaLista> = secoes.principais.iter().map(item).collect();
    for (secao, lista) in [
        (SecaoDaLista::Chamadas, &secoes.chamadas),
        (SecaoDaLista::Arquivadas, &secoes.arquivadas),
    ] {
        if lista.is_empty() {
            continue;
        }
        let aberta = controle.abertas.contains(&secao);
        linhas.push(LinhaDaLista::Secao {
            secao,
            quantas: lista.len(),
            aberta,
        });
        if aberta {
            linhas.extend(lista.iter().map(item));
        }
    }
    linhas
}

/// O estado da tela a partir das entradas. A lista vazia é "carregando" até a primeira carga da
/// sessão terminar; depois, o erro dela ou o vazio. Com conversas, o erro não tira a lista da
/// tela (ele fica no registro, e a próxima carga tenta de novo). Sem conversas, a busca que acha
/// um contato também mostra a lista (a "Nova conversa" da conta nova). Com conversas, a busca que
/// não acha nada deixa a lista vazia, como no web.
pub fn montar_estado(
    conversas: &[Conversa],
    contatos: &[Contato],
    carregada: bool,
    controle: &ControleDaLista,
    sinais: &SinaisDaLista,
    agora: OffsetDateTime,
) -> EstadoDaLista {
    let linhas = montar_linhas(conversas, contatos, sinais, controle, agora);
    if conversas.is_empty() && linhas.is_empty() {
        return match &controle.erro {
            Some(erro) if !controle.atualizando => EstadoDaTela::Erro(erro.clone()),
            _ if !carregada || controle.atualizando => EstadoDaTela::Carregando,
            _ => EstadoDaTela::Vazio,
        };
    }
    EstadoDaTela::Conteudo {
        dados: linhas,
        atualizando: controle.atualizando,
    }
}

/// O instante no fuso do sistema (a data do rótulo é a local).
fn no_fuso_local(instante: OffsetDateTime) -> OffsetDateTime {
    instante.to_offset(conversa_registro::fuso_local(instante))
}

/// Agora, no fuso do sistema.
pub fn agora_local() -> OffsetDateTime {
    no_fuso_local(OffsetDateTime::now_utc())
}

/// O ViewModel da lista. A tarefa que junta as entradas para quando ele cai (com o form).
pub struct ConversasViewModel {
    nucleo: Nucleo,
    estado: Arc<Estado<EstadoDaLista>>,
    controle: Arc<Estado<ControleDaLista>>,
    sinais: Arc<Estado<SinaisDaLista>>,
    eventos: Arc<Eventos<EventoDaLista>>,
    /// Uma direta abrindo: o clique em outro contato espera (K `NovaConversaViewModel.abrindo`).
    abrindo: Arc<AtomicBool>,
    juntar: tokio::task::AbortHandle,
}

impl ConversasViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        let estado = Arc::new(Estado::new(EstadoDaTela::Carregando));
        let controle = Arc::new(Estado::new(ControleDaLista::default()));
        let sinais = Arc::new(Estado::new(SinaisDaLista::default()));
        // Sem o banco, não há contatos (2.8) nem a sincronização (a presença, 2.15): a "Nova
        // conversa" fica vazia, e a lista, sem as bolinhas.
        let contatos = nucleo.contatos().map(|c| c.assinar_outros());
        let presencas = nucleo.sincronizacao().map(|s| s.presenca().presencas().assinar());
        let digitando = nucleo.sincronizacao().map(|s| s.presenca().digitando().assinar());
        let gravando = nucleo.sincronizacao().map(|s| s.presenca().gravando().assinar());
        let juntar = nucleo
            .rt()
            .spawn(juntar(
                Entradas {
                    conversas: nucleo.conversas().assinar(),
                    carregada: nucleo.conversas().assinar_carregada(),
                    contatos,
                    presencas,
                    digitando,
                    gravando,
                    controle: controle.assinar(),
                    sinais: sinais.assinar(),
                },
                Arc::clone(&estado),
            ))
            .abort_handle();
        Self {
            nucleo,
            estado,
            controle,
            sinais,
            eventos: Arc::new(Eventos::new()),
            abrindo: Arc::new(AtomicBool::new(false)),
            juntar,
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDaLista> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDaLista> {
        self.eventos.assinar()
    }

    /// O "Pesquisar..." mudou (o mesmo texto não muda nada).
    pub fn definir_termo(&self, termo: &str) {
        if self.controle.atual().termo != termo {
            let termo = termo.to_owned();
            self.controle.alterar(|c| c.termo = termo);
        }
    }

    /// O clique num contato da "Nova conversa" (W `selecionarContatoNovaConversa`): a direta que
    /// existe ou uma nova (2.8). Pronta, ela está na lista e sai o [`EventoDaLista::DiretaAberta`];
    /// a falha sai como [`EventoDaLista::FalhaNaDireta`]. Sem sessão, nada. Quem chama limpa a
    /// busca antes, como o web.
    pub fn abrir_contato(&self, contato_id: i64) {
        if self.abrindo.swap(true, Ordering::AcqRel) {
            return;
        }
        let nome = self
            .nucleo
            .contatos()
            .and_then(|c| c.outros().into_iter().find(|c| c.id == contato_id))
            .map(|c| c.nome)
            .unwrap_or_default();
        let conversas = self.nucleo.conversas().clone();
        let eventos = Arc::clone(&self.eventos);
        let abrindo = Arc::clone(&self.abrindo);
        let servidor = nome_do_servidor(&self.nucleo);
        self.nucleo.rt().spawn(async move {
            let resultado = conversas.obter_ou_criar_direta(contato_id).await;
            abrindo.store(false, Ordering::Release);
            let falha = |erro: &conversa_rede::ErroApi, incompleta: bool| {
                EventoDaLista::FalhaNaDireta(FalhaNaDireta {
                    contato_id,
                    nome: nome.clone(),
                    erro: mensagens::erro_api(erro, &servidor),
                    incompleta,
                })
            };
            match resultado {
                Ok(id) => eventos.enviar(EventoDaLista::DiretaAberta(id)),
                Err(ErroDaDireta::SemSessao) => {}
                Err(ErroDaDireta::Api(erro)) => eventos.enviar(falha(&erro, false)),
                Err(ErroDaDireta::Incompleta { erro, .. }) => eventos.enviar(falha(&erro, true)),
            }
        });
    }

    /// "Fixar" no menu (CON-03): a conversa entra no fim das fixadas, na hora (2.10).
    pub fn fixar(&self, id: i64) {
        let conversas = self.nucleo.conversas().clone();
        self.nucleo.rt().spawn(async move {
            // A falha já foi ao registro, e a ordem do servidor voltou (sem aviso, como o web).
            let _ = conversas.fixar(id).await;
        });
    }

    /// "Desafixar" no menu: as fixadas de baixo sobem.
    pub fn desafixar(&self, id: i64) {
        let conversas = self.nucleo.conversas().clone();
        self.nucleo.rt().spawn(async move {
            let _ = conversas.desafixar(id).await;
        });
    }

    /// "Arquivar" (`arquivada`) ou "Desarquivar" no menu (CON-04): na hora, a conversa vai para
    /// "Arquivadas (N)", desfixada, ou volta para a lista sem fixar (2.11). Pela mesma fila das
    /// fixadas; no erro, a lista do servidor volta (sem aviso, como o web).
    pub fn arquivar(&self, id: i64, arquivada: bool) {
        let conversas = self.nucleo.conversas().clone();
        self.nucleo.rt().spawn(async move {
            let _ = conversas.arquivar(id, arquivada).await;
        });
    }

    /// A fixada `id` solta sobre a fixada `alvo`: antes dela, ou depois com `depois` (a metade de
    /// baixo da linha). Sem mudança, nada vai ao servidor.
    pub fn mover_fixada(&self, id: i64, alvo: i64, depois: bool) {
        let conversas = self.nucleo.conversas().clone();
        self.nucleo.rt().spawn(async move {
            let _ = conversas.mover_fixada(id, alvo, depois).await;
        });
    }

    /// A tela abriu: a cópia local primeiro (a lista aparece antes da rede, como no Kotlin) e,
    /// depois, o `GET /conversas`.
    pub fn iniciar(&self) {
        self.comecar_a_carga();
        let conversas = self.nucleo.conversas().clone();
        let controle = Arc::clone(&self.controle);
        let servidor = nome_do_servidor(&self.nucleo);
        self.nucleo.rt().spawn(async move {
            conversas.carregar().await;
            carregar_do_servidor(&conversas, &controle, &servidor).await;
        });
    }

    /// O "Tentar de novo" (e, depois, a recarga pelo foco da janela, 2.7).
    pub fn atualizar(&self) {
        self.comecar_a_carga();
        let conversas = self.nucleo.conversas().clone();
        let controle = Arc::clone(&self.controle);
        let servidor = nome_do_servidor(&self.nucleo);
        self.nucleo.rt().spawn(async move {
            carregar_do_servidor(&conversas, &controle, &servidor).await;
        });
    }

    /// Abre ou fecha "Chamadas (N)" ou "Arquivadas (N)".
    pub fn alternar(&self, secao: SecaoDaLista) {
        self.controle.alterar(|c| {
            if !c.abertas.remove(&secao) {
                c.abertas.insert(secao);
            }
        });
    }

    /// Sinais postos à mão (o exemplo da vitrine): valem por cima da presença do núcleo.
    pub fn definir_sinais(&self, sinais: SinaisDaLista) {
        self.sinais.definir(sinais);
    }

    fn comecar_a_carga(&self) {
        self.controle.alterar(|c| {
            c.atualizando = true;
            c.erro = None;
        });
    }
}

impl Drop for ConversasViewModel {
    fn drop(&mut self) {
        self.juntar.abort();
    }
}

/// O `GET /conversas`, com o erro para a tela no texto dela (o técnico vai ao registro no
/// repositório).
async fn carregar_do_servidor(
    conversas: &conversa_dados::ConversasRepositorio,
    controle: &Estado<ControleDaLista>,
    servidor: &str,
) {
    let erro = conversas
        .atualizar()
        .await
        .err()
        .map(|erro| mensagens::erro_api(&erro, servidor));
    controle.alterar(|c| {
        c.atualizando = false;
        c.erro = erro;
    });
}

/// O que a lista junta.
struct Entradas {
    conversas: watch::Receiver<Vec<Conversa>>,
    carregada: watch::Receiver<bool>,
    /// `None` sem o banco.
    contatos: Option<watch::Receiver<Vec<Contato>>>,
    /// A presença do núcleo (`None` sem o banco).
    presencas: Option<watch::Receiver<HashMap<i64, PresencaContato>>>,
    /// Quem digita e quem grava em cada conversa (`None` sem o banco).
    digitando: Option<watch::Receiver<PorConversa>>,
    gravando: Option<watch::Receiver<PorConversa>>,
    controle: watch::Receiver<ControleDaLista>,
    sinais: watch::Receiver<SinaisDaLista>,
}

/// Junta as entradas e publica o estado a cada mudança de qualquer uma.
async fn juntar(mut e: Entradas, estado: Arc<Estado<EstadoDaLista>>) {
    loop {
        let contatos = e
            .contatos
            .as_mut()
            .map(|c| c.borrow_and_update().clone())
            .unwrap_or_default();
        let manuais = e.sinais.borrow_and_update().clone();
        let sinais = match e.presencas.as_mut() {
            Some(presencas) => com_a_presenca(manuais, &presencas.borrow_and_update()),
            None => manuais,
        };
        let sinais = match (e.digitando.as_mut(), e.gravando.as_mut()) {
            (Some(digitando), Some(gravando)) => {
                com_a_atividade(sinais, &digitando.borrow_and_update(), &gravando.borrow_and_update())
            }
            _ => sinais,
        };
        let novo = montar_estado(
            &e.conversas.borrow_and_update(),
            &contatos,
            *e.carregada.borrow_and_update(),
            &e.controle.borrow_and_update(),
            &sinais,
            agora_local(),
        );
        estado.definir(novo);
        let mudou = tokio::select! {
            r = e.conversas.changed() => r,
            r = e.carregada.changed() => r,
            r = mudanca_de(&mut e.contatos) => r,
            r = mudanca_de(&mut e.presencas) => r,
            r = mudanca_de(&mut e.digitando) => r,
            r = mudanca_de(&mut e.gravando) => r,
            r = e.controle.changed() => r,
            r = e.sinais.changed() => r,
        };
        if mudou.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;

    fn conversa(id: i64, mensagem: i64) -> Conversa {
        Conversa {
            id,
            tipo: TipoConversa::Grupo,
            descricao: Some(format!("Conversa {id}")),
            nome: None,
            destinatario_id: None,
            ultima_mensagem_id: mensagem,
            ultima_mensagem_em: (mensagem > 0).then_some(datetime!(2026-10-07 12:05 UTC)),
            ultima_mensagem_texto: (mensagem > 0).then(|| "oi".to_string()),
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: None,
            emoji: None,
            chamada: false,
        }
    }

    fn ids(linhas: &[LinhaDaLista]) -> Vec<String> {
        linhas
            .iter()
            .map(|l| match l {
                LinhaDaLista::Conversa(item) if item.etiqueta_arquivada => format!("{} (arquivada)", item.id),
                LinhaDaLista::Conversa(item) => item.id.to_string(),
                LinhaDaLista::Secao { secao, quantas, aberta } => {
                    format!("{secao:?}({quantas}){}", if *aberta { "+" } else { "" })
                }
                LinhaDaLista::NovaConversa => "Nova conversa".into(),
                LinhaDaLista::Contato(contato) => format!("@{}", contato.nome),
            })
            .collect()
    }

    fn contato(id: i64, nome: &str) -> Contato {
        Contato {
            id,
            nome: nome.into(),
            login: nome.to_lowercase(),
            email: None,
            telefone: None,
            avatar_url: None,
            bot: false,
            criado_em: None,
        }
    }

    fn com_termo(termo: &str) -> ControleDaLista {
        ControleDaLista {
            termo: termo.into(),
            ..ControleDaLista::default()
        }
    }

    const AGORA: OffsetDateTime = datetime!(2026-10-07 15:00 UTC);

    #[test]
    fn as_secoes_ficam_no_fim_fechadas_e_abrem_com_as_conversas_delas() {
        let arquivada = Conversa {
            arquivada_em: Some(datetime!(2026-10-01 0:00 UTC)),
            ..conversa(1, 80)
        };
        let ligacao = Conversa {
            chamada: true,
            ..conversa(2, 70)
        };
        let lista = [arquivada, ligacao, conversa(3, 90), conversa(4, 10)];
        let sinais = SinaisDaLista::default();

        let fechadas = montar_linhas(&lista, &[], &sinais, &ControleDaLista::default(), AGORA);
        assert_eq!(ids(&fechadas), ["3", "4", "Chamadas(1)", "Arquivadas(1)"]);

        let abertas = ControleDaLista {
            abertas: HashSet::from([SecaoDaLista::Chamadas, SecaoDaLista::Arquivadas]),
            ..ControleDaLista::default()
        };
        let todas = montar_linhas(&lista, &[], &sinais, &abertas, AGORA);
        assert_eq!(ids(&todas), ["3", "4", "Chamadas(1)+", "2", "Arquivadas(1)+", "1"]);

        // Sem conversa numa seção, o cabeçalho dela não aparece.
        let so_comuns = montar_linhas(&[conversa(3, 90)], &[], &sinais, &abertas, AGORA);
        assert_eq!(ids(&so_comuns), ["3"]);
    }

    #[test]
    fn com_termo_a_lista_e_uma_so_com_a_etiqueta_e_a_nova_conversa_no_fim() {
        let arquivada = Conversa {
            descricao: Some("Família antiga".into()),
            arquivada_em: Some(datetime!(2026-10-01 0:00 UTC)),
            ..conversa(1, 80)
        };
        let ligacao = Conversa {
            descricao: Some("Família na ligação".into()),
            chamada: true,
            ..conversa(2, 70)
        };
        let outra = Conversa {
            descricao: Some("Trabalho".into()),
            ..conversa(3, 90)
        };
        let lista = [arquivada, ligacao, outra];
        let contatos = [contato(8, "Fábio"), contato(9, "Familiar Souza"), contato(10, "Zé")];
        let sinais = SinaisDaLista {
            presenca: HashMap::from([(9, Presenca::Ativo)]),
            ..SinaisDaLista::default()
        };

        // Com as seções fechadas, o termo acha a arquivada e a da ligação; a "Nova conversa" só
        // com quem combina.
        let linhas = montar_linhas(&lista, &contatos, &sinais, &com_termo("FAMILIA"), AGORA);
        assert_eq!(ids(&linhas), ["1 (arquivada)", "2", "Nova conversa", "@Familiar Souza"]);
        let LinhaDaLista::Contato(contato) = &linhas[3] else {
            panic!("a última linha é o contato");
        };
        assert_eq!(contato.presenca, Presenca::Ativo);

        // Sem contato que combine, sem o cabeçalho; o termo em branco volta às seções.
        let so_conversa = montar_linhas(&lista, &contatos, &sinais, &com_termo("trab"), AGORA);
        assert_eq!(ids(&so_conversa), ["3"]);
        let sem_termo = montar_linhas(&lista, &contatos, &sinais, &com_termo("  "), AGORA);
        assert_eq!(ids(&sem_termo), ["3", "Chamadas(1)", "Arquivadas(1)"]);
    }

    #[test]
    fn so_a_fixada_sem_termo_arrasta_e_a_arquivada_e_marcada() {
        let arquivada = Conversa {
            arquivada_em: Some(datetime!(2026-10-01 0:00 UTC)),
            fixada_ordem: Some(3),
            ..conversa(4, 50)
        };
        let lista = [
            Conversa {
                fixada_ordem: Some(2),
                ..conversa(2, 10)
            },
            Conversa {
                fixada_ordem: Some(1),
                ..conversa(1, 20)
            },
            conversa(3, 90),
            arquivada,
        ];
        let sinais = SinaisDaLista::default();
        let itens = |linhas: Vec<LinhaDaLista>| -> Vec<(i64, bool, bool)> {
            linhas
                .into_iter()
                .filter_map(|l| match l {
                    LinhaDaLista::Conversa(item) => Some((item.id, item.arrastavel, item.arquivada)),
                    _ => None,
                })
                .collect()
        };
        let abertas = ControleDaLista {
            abertas: HashSet::from([SecaoDaLista::Arquivadas]),
            ..ControleDaLista::default()
        };
        // Sem termo, as fixadas arrastam; a comum e a arquivada (que deixa de ser fixada), não.
        assert_eq!(
            itens(montar_linhas(&lista, &[], &sinais, &abertas, AGORA)),
            [(1, true, false), (2, true, false), (3, false, false), (4, false, true)]
        );
        // Com termo, nenhuma arrasta (doc 03 §7.2).
        let com = itens(montar_linhas(&lista, &[], &sinais, &com_termo("conversa"), AGORA));
        assert_eq!(com.len(), 4);
        assert!(com.iter().all(|(_, arrasta, _)| !arrasta));
    }

    #[test]
    fn a_busca_sem_conversas_mostra_os_contatos_e_sem_achar_deixa_a_lista_vazia() {
        let sinais = SinaisDaLista::default();
        let contatos = [contato(8, "Bruno")];
        // A conta nova, sem conversas: a busca acha o contato.
        let EstadoDaTela::Conteudo { dados, .. } =
            montar_estado(&[], &contatos, true, &com_termo("bru"), &sinais, AGORA)
        else {
            panic!("a busca que acha o contato mostra a lista");
        };
        assert_eq!(ids(&dados), ["Nova conversa", "@Bruno"]);
        // Sem achar nada e sem conversas, o vazio de sempre.
        assert_eq!(
            montar_estado(&[], &contatos, true, &com_termo("xyz"), &sinais, AGORA),
            EstadoDaTela::Vazio
        );
        // Com conversas, a busca que não acha nada deixa a lista vazia (como no web).
        assert_eq!(
            montar_estado(&[conversa(1, 5)], &contatos, true, &com_termo("xyz"), &sinais, AGORA),
            EstadoDaTela::Conteudo {
                dados: Vec::new(),
                atualizando: false
            }
        );
    }

    #[test]
    fn o_item_leva_o_grupo_o_alfinete_o_contador_e_os_sinais() {
        let direta = Conversa {
            tipo: TipoConversa::Direta,
            descricao: None,
            nome: Some("Bruno Lima".into()),
            destinatario_id: Some(7),
            nao_lidas: 3,
            fixada_ordem: Some(1),
            ..conversa(42, 5)
        };
        let mut sinais = SinaisDaLista::default();
        sinais.presenca.insert(7, Presenca::Ausente);
        sinais.digitando.insert(42);
        let item = item_da_conversa(&direta, &sinais, AGORA);
        assert_eq!(item.titulo, "Bruno Lima");
        assert!(!item.grupo);
        assert!(item.fixada);
        assert_eq!(item.nao_lidas, 3);
        assert_eq!(item.presenca, Presenca::Ausente);
        assert!(item.digitando && !item.gravando);
        assert_eq!(
            item.rotulo,
            Some(RotuloData::Hora(hora_no_fuso_local(datetime!(2026-10-07 12:05 UTC))))
        );

        // Gravando vence digitando.
        sinais.gravando.insert(42);
        let gravando = item_da_conversa(&direta, &sinais, AGORA);
        assert!(gravando.gravando && !gravando.digitando);

        // O grupo não tem bolinha; o emoji em branco não conta; sem mensagem, sem rótulo.
        let grupo = Conversa {
            destinatario_id: Some(7),
            emoji: Some("  ".into()),
            ..conversa(9, 0)
        };
        let item = item_da_conversa(&grupo, &sinais, AGORA);
        assert!(item.grupo);
        assert_eq!(item.presenca, Presenca::Nenhuma);
        assert_eq!(item.emoji, None);
        assert_eq!(item.rotulo, None);
        assert_eq!(item.previa, PreviaConversa::SemMensagens);

        // A arquivada: sem alfinete e sem contador.
        let arquivada = Conversa {
            arquivada_em: Some(datetime!(2026-10-01 0:00 UTC)),
            ..direta
        };
        let item = item_da_conversa(&arquivada, &sinais, AGORA);
        assert!(!item.fixada);
        assert_eq!(item.nao_lidas, 0);
    }

    /// A foto do avatar (CON-01, CON-15) sai do fim do nome do objeto no `avatar_url`, na direta e
    /// no grupo, e só com o identificador válido (vira caminho de arquivo no cache).
    #[test]
    fn a_foto_do_item_e_o_identificador_validado_do_avatar_url() {
        use conversa_modelo::protegido::UrlAssinada;
        let identificador = "a".repeat(64);
        let url = |nome: &str| {
            Some(UrlAssinada::new(format!(
                "https://s/storage/conversa/2026-11-14/{nome}?X-Amz-Signature=x"
            )))
        };
        let sinais = SinaisDaLista::default();
        let direta = Conversa {
            avatar_url: url(&identificador),
            ..conversa(42, 0)
        };
        assert_eq!(
            item_da_conversa(&direta, &sinais, AGORA).foto,
            Some(identificador.clone())
        );
        let grupo = Conversa {
            tipo: TipoConversa::Grupo,
            avatar_url: url(&identificador),
            emoji: Some("🏠".into()),
            ..conversa(44, 0)
        };
        let item = item_da_conversa(&grupo, &sinais, AGORA);
        assert_eq!(item.foto, Some(identificador));
        assert_eq!(
            item.emoji.as_deref(),
            Some("🏠"),
            "o emoji fica para quando a foto não vier"
        );
        let maiusculo = "A".repeat(64);
        for invalido in ["..", "nome%20estranho", "", maiusculo.as_str()] {
            let sem = Conversa {
                avatar_url: url(invalido),
                ..conversa(43, 0)
            };
            assert_eq!(item_da_conversa(&sem, &sinais, AGORA).foto, None, "{invalido:?}");
        }
        assert_eq!(item_da_conversa(&conversa(45, 0), &sinais, AGORA).foto, None);
    }

    fn hora_no_fuso_local(instante: OffsetDateTime) -> String {
        let local = no_fuso_local(instante);
        format!("{:02}:{:02}", local.hour(), local.minute())
    }

    #[test]
    fn a_presenca_do_nucleo_vira_bolinha_sem_o_offline() {
        let presenca = |estado| PresencaContato { estado, visto_em: None };
        let presencas = HashMap::from([
            (7, presenca(EstadoPresenca::Ativo)),
            (8, presenca(EstadoPresenca::Ausente)),
            (9, presenca(EstadoPresenca::Offline)),
            (10, presenca(EstadoPresenca::Ativo)),
        ]);
        let mut manuais = SinaisDaLista::default();
        manuais.presenca.insert(10, Presenca::Ausente);
        manuais.digitando.insert(42);
        let sinais = com_a_presenca(manuais, &presencas);
        assert_eq!(
            sinais.presenca,
            HashMap::from([(7, Presenca::Ativo), (8, Presenca::Ausente), (10, Presenca::Ausente)]),
            "o offline fica sem bolinha, e o posto à mão vale"
        );
        assert!(sinais.digitando.contains(&42), "o resto dos sinais fica");
        assert_eq!(Presenca::de(None), Presenca::Nenhuma, "quem não está no núcleo");
    }

    #[test]
    fn quem_digita_e_quem_grava_viram_os_pontinhos_da_conversa() {
        let por_conversa = |itens: &[(i64, &[i64])]| -> PorConversa {
            itens
                .iter()
                .map(|(conversa, quem)| (*conversa, quem.iter().copied().collect()))
                .collect()
        };
        let mut manuais = SinaisDaLista::default();
        manuais.digitando.insert(50);
        let sinais = com_a_atividade(
            manuais,
            &por_conversa(&[(42, &[8, 9]), (44, &[]), (46, &[8])]),
            &por_conversa(&[(46, &[9]), (48, &[10])]),
        );
        assert_eq!(
            sinais.digitando,
            HashSet::from([42, 46, 50]),
            "a conversa sem ninguém não conta"
        );
        assert_eq!(sinais.gravando, HashSet::from([46, 48]));
        // Na linha, o gravando vence o digitando (2.29, ENV-16).
        let item = item_da_conversa(&conversa(46, 0), &sinais, AGORA);
        assert!(item.gravando && !item.digitando);
        let item = item_da_conversa(&conversa(42, 0), &sinais, AGORA);
        assert!(item.digitando && !item.gravando);
    }

    #[test]
    fn o_estado_da_lista_vazia_segue_a_carga() {
        let sinais = SinaisDaLista::default();
        let mut controle = ControleDaLista::default();
        assert_eq!(
            montar_estado(&[], &[], false, &controle, &sinais, AGORA),
            EstadoDaTela::Carregando
        );
        assert_eq!(
            montar_estado(&[], &[], true, &controle, &sinais, AGORA),
            EstadoDaTela::Vazio
        );

        controle.erro = Some("Sem conexão".into());
        assert_eq!(
            montar_estado(&[], &[], true, &controle, &sinais, AGORA),
            EstadoDaTela::Erro("Sem conexão".into())
        );
        // O "Tentar de novo" volta ao carregando.
        controle.atualizando = true;
        assert_eq!(
            montar_estado(&[], &[], true, &controle, &sinais, AGORA),
            EstadoDaTela::Carregando
        );

        // Com conversas, a lista fica (marcada "atualizando" durante a carga), mesmo com erro.
        let lista = [conversa(1, 5)];
        let EstadoDaTela::Conteudo { dados, atualizando } =
            montar_estado(&lista, &[], false, &controle, &sinais, AGORA)
        else {
            panic!("a lista com conversas é conteúdo");
        };
        assert_eq!(ids(&dados), ["1"]);
        assert!(atualizando);
        controle.atualizando = false;
        assert!(matches!(
            montar_estado(&lista, &[], true, &controle, &sinais, AGORA),
            EstadoDaTela::Conteudo { atualizando: false, .. }
        ));
    }
}

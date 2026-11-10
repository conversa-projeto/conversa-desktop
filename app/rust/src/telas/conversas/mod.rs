//! A lista de conversas (TODO 2.6, FC-204, CON-01; ≈ K `feature/conversas` `ConversasViewModel.kt`;
//! W `components/ChatSidebar.vue`): o que cada linha mostra e o ViewModel que junta as entradas.
//!
//! As entradas da lista:
//! - as conversas do [`ConversasRepositorio`](conversa_dados::ConversasRepositorio), que segue o
//!   banco local, e a primeira carga da sessão (sem ela, a lista vazia é "carregando");
//! - o controle da tela: a carga em andamento, o erro dela e as seções abertas;
//! - os sinais de cada conversa ([`SinaisDaLista`]: a presença do outro da direta, quem digita e
//!   quem grava áudio). Quem os preenche chega na 2.7 (o socket) e na 2.15 (a presença); até lá
//!   ficam vazios, e a tela já sabe mostrar.
//!
//! As regras puras (a ordem, a prévia, o rótulo da hora e as seções) estão no
//! `conversa_modelo::lista`. O que mexe nos componentes está no [`ligacao`].

pub mod ligacao;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use conversa_dados::{Estado, Nucleo};
use conversa_modelo::conversa::{Conversa, TipoConversa};
use conversa_modelo::lista::{
    PreviaConversa, RotuloData, nao_lidas_na_lista, previa_da_conversa, rotulo_data, separar_secoes,
};
use time::OffsetDateTime;
use tokio::sync::watch;

use super::EstadoDaTela;
use super::login::nome_do_servidor;
use crate::mensagens;

/// A bolinha do avatar da direta (PRE-01): verde (ativo), amarela (ausente) ou nenhuma (offline).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Presenca {
    #[default]
    Nenhuma,
    Ativo,
    Ausente,
}

/// Uma conversa como a linha mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemConversa {
    pub id: i64,
    pub titulo: String,
    /// O emoji do grupo, no lugar da inicial (CON-15).
    pub emoji: Option<String>,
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
}

/// As seções recolhíveis no fim da lista (CON-01; web `769bd7d`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecaoDaLista {
    Chamadas,
    Arquivadas,
}

/// Uma linha da lista: uma conversa ou o cabeçalho de uma seção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinhaDaLista {
    Conversa(ItemConversa),
    Secao {
        secao: SecaoDaLista,
        quantas: usize,
        aberta: bool,
    },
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
    }
}

/// As linhas da lista: as principais e, no fim, "Chamadas (N)" e "Arquivadas (N)", cada uma com
/// as conversas dela quando aberta (K `ConversasViewModel.montarEstado`, sem termo; o filtro é
/// da 2.9).
pub fn montar_linhas(
    conversas: &[Conversa],
    sinais: &SinaisDaLista,
    abertas: &HashSet<SecaoDaLista>,
    agora: OffsetDateTime,
) -> Vec<LinhaDaLista> {
    let secoes = separar_secoes(conversas);
    let item = |c: &Conversa| LinhaDaLista::Conversa(item_da_conversa(c, sinais, agora));
    let mut linhas: Vec<LinhaDaLista> = secoes.principais.iter().map(item).collect();
    for (secao, lista) in [
        (SecaoDaLista::Chamadas, &secoes.chamadas),
        (SecaoDaLista::Arquivadas, &secoes.arquivadas),
    ] {
        if lista.is_empty() {
            continue;
        }
        let aberta = abertas.contains(&secao);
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
/// tela (ele fica no registro, e a próxima carga tenta de novo).
pub fn montar_estado(
    conversas: &[Conversa],
    carregada: bool,
    controle: &ControleDaLista,
    sinais: &SinaisDaLista,
    agora: OffsetDateTime,
) -> EstadoDaLista {
    if conversas.is_empty() {
        return match &controle.erro {
            Some(erro) if !controle.atualizando => EstadoDaTela::Erro(erro.clone()),
            _ if !carregada || controle.atualizando => EstadoDaTela::Carregando,
            _ => EstadoDaTela::Vazio,
        };
    }
    EstadoDaTela::Conteudo {
        dados: montar_linhas(conversas, sinais, &controle.abertas, agora),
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
    juntar: tokio::task::AbortHandle,
}

impl ConversasViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        let estado = Arc::new(Estado::new(EstadoDaTela::Carregando));
        let controle = Arc::new(Estado::new(ControleDaLista::default()));
        let sinais = Arc::new(Estado::new(SinaisDaLista::default()));
        let juntar = nucleo
            .rt()
            .spawn(juntar(
                nucleo.conversas().assinar(),
                nucleo.conversas().assinar_carregada(),
                controle.assinar(),
                sinais.assinar(),
                Arc::clone(&estado),
            ))
            .abort_handle();
        Self {
            nucleo,
            estado,
            controle,
            sinais,
            juntar,
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDaLista> {
        self.estado.assinar()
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

    /// Os sinais de agora (quem os manda chega na 2.7 e na 2.15).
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

/// Junta as entradas e publica o estado a cada mudança de qualquer uma.
async fn juntar(
    mut conversas: watch::Receiver<Vec<Conversa>>,
    mut carregada: watch::Receiver<bool>,
    mut controle: watch::Receiver<ControleDaLista>,
    mut sinais: watch::Receiver<SinaisDaLista>,
    estado: Arc<Estado<EstadoDaLista>>,
) {
    loop {
        let novo = montar_estado(
            &conversas.borrow_and_update(),
            *carregada.borrow_and_update(),
            &controle.borrow_and_update(),
            &sinais.borrow_and_update(),
            agora_local(),
        );
        estado.definir(novo);
        let mudou = tokio::select! {
            r = conversas.changed() => r,
            r = carregada.changed() => r,
            r = controle.changed() => r,
            r = sinais.changed() => r,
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
                LinhaDaLista::Conversa(item) => item.id.to_string(),
                LinhaDaLista::Secao { secao, quantas, aberta } => {
                    format!("{secao:?}({quantas}){}", if *aberta { "+" } else { "" })
                }
            })
            .collect()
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

        let fechadas = montar_linhas(&lista, &sinais, &HashSet::new(), AGORA);
        assert_eq!(ids(&fechadas), ["3", "4", "Chamadas(1)", "Arquivadas(1)"]);

        let abertas = HashSet::from([SecaoDaLista::Chamadas, SecaoDaLista::Arquivadas]);
        let todas = montar_linhas(&lista, &sinais, &abertas, AGORA);
        assert_eq!(ids(&todas), ["3", "4", "Chamadas(1)+", "2", "Arquivadas(1)+", "1"]);

        // Sem conversa numa seção, o cabeçalho dela não aparece.
        let so_comuns = montar_linhas(&[conversa(3, 90)], &sinais, &abertas, AGORA);
        assert_eq!(ids(&so_comuns), ["3"]);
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

    fn hora_no_fuso_local(instante: OffsetDateTime) -> String {
        let local = no_fuso_local(instante);
        format!("{:02}:{:02}", local.hour(), local.minute())
    }

    #[test]
    fn o_estado_da_lista_vazia_segue_a_carga() {
        let sinais = SinaisDaLista::default();
        let mut controle = ControleDaLista::default();
        assert_eq!(
            montar_estado(&[], false, &controle, &sinais, AGORA),
            EstadoDaTela::Carregando
        );
        assert_eq!(montar_estado(&[], true, &controle, &sinais, AGORA), EstadoDaTela::Vazio);

        controle.erro = Some("Sem conexão".into());
        assert_eq!(
            montar_estado(&[], true, &controle, &sinais, AGORA),
            EstadoDaTela::Erro("Sem conexão".into())
        );
        // O "Tentar de novo" volta ao carregando.
        controle.atualizando = true;
        assert_eq!(
            montar_estado(&[], true, &controle, &sinais, AGORA),
            EstadoDaTela::Carregando
        );

        // Com conversas, a lista fica (marcada "atualizando" durante a carga), mesmo com erro.
        let lista = [conversa(1, 5)];
        let EstadoDaTela::Conteudo { dados, atualizando } = montar_estado(&lista, false, &controle, &sinais, AGORA)
        else {
            panic!("a lista com conversas é conteúdo");
        };
        assert_eq!(ids(&dados), ["1"]);
        assert!(atualizando);
        controle.atualizando = false;
        assert!(matches!(
            montar_estado(&lista, true, &controle, &sinais, AGORA),
            EstadoDaTela::Conteudo { atualizando: false, .. }
        ));
    }
}

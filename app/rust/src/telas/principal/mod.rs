//! As regras da janela principal (TODO 2.1, FC-228): as seções da barra, o contador das
//! atividades e as colunas pela largura da janela. O desenho fica todo no form
//! (`forms/principal.json`); aqui só o que o código decide.
//!
//! O desktop fica sempre no desenho de computador do web (a barra à esquerda, a lista e a
//! conversa lado a lado): a janela estreita só estreita a lista e fecha os painéis da direita
//! (os dados do grupo e as pastas, das Etapas 3 e 7), sem trocar para a coluna única do celular
//! (doc 03 §7.13). As medidas da lista são as do web (`ChatSidebar.vue`, `md:max-w-[290px]`).
//!
//! O que mexe nos componentes do form está no [`ligacao`]; o piscar do botão na barra de
//! tarefas, no [`barra_de_tarefas`] (5.6); os argumentos do começo (o `--minimizado`, 5.7), no
//! [`inicio`]; o link do `conversa://` (5.8), no [`links`]; o "Não perturbe" do menu da bandeja
//! (5.10), no [`nao_perturbe`]; os atalhos de teclado (8.10), no [`atalhos`]; o zoom da interface
//! (8.21), no [`zoom`].

pub mod barra_de_tarefas;
pub mod ligacao;

pub mod atalhos;
pub mod inicio;
pub mod jump_list;
pub mod links;
pub mod nao_perturbe;
pub mod zoom;

use conversa_dados::Nucleo;
use time::{OffsetDateTime, UtcOffset};

/// Uma seção da janela principal, com o id do web (`secaoAtiva` do `App.vue`), na ordem da
/// barra e das páginas do `tabSecoes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Secao {
    /// O avatar da barra: as Configurações (`config`).
    Configuracoes,
    Chat,
    Atividades,
    Chamadas,
    Anexos,
}

impl Secao {
    /// As seções na ordem da barra (e o índice da página de cada uma no `tabSecoes`).
    pub const TODAS: [Secao; 5] = [
        Secao::Configuracoes,
        Secao::Chat,
        Secao::Atividades,
        Secao::Chamadas,
        Secao::Anexos,
    ];

    /// O id do web: `config`, `chat`, `atividades`, `chamadas`, `anexos`.
    pub fn id(self) -> &'static str {
        match self {
            Secao::Configuracoes => "config",
            Secao::Chat => "chat",
            Secao::Atividades => "atividades",
            Secao::Chamadas => "chamadas",
            Secao::Anexos => "anexos",
        }
    }

    pub fn de_id(id: &str) -> Option<Secao> {
        Secao::TODAS.into_iter().find(|s| s.id() == id)
    }

    /// A página da seção no `tabSecoes`.
    pub fn pagina(self) -> usize {
        Secao::TODAS.iter().position(|s| *s == self).unwrap_or(0)
    }

    /// A seção da página `indice` (fora da lista: o Chat).
    pub fn da_pagina(indice: i64) -> Secao {
        usize::try_from(indice)
            .ok()
            .and_then(|i| Secao::TODAS.get(i).copied())
            .unwrap_or(Secao::Chat)
    }
}

/// O texto do contador das atividades: nada sem pendentes, e "99+" acima de 99, como no web
/// (`NavBar.vue`).
pub fn texto_do_contador(pendentes: i64) -> Option<String> {
    match pendentes {
        ..=0 => None,
        1..=99 => Some(pendentes.to_string()),
        _ => Some("99+".to_string()),
    }
}

/// A dica do ícone da bandeja (DSK-03, TODO 2.19): o nome do app e, com mensagens não lidas,
/// quantas (o texto é o do `ligacao`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DicaDaBandeja {
    /// "Conversa": nenhuma não lida.
    SoONome,
    /// "Conversa — 1 mensagem não lida".
    UmaNaoLida,
    /// "Conversa — N mensagens não lidas".
    NaoLidas(i64),
}

/// A dica para o total de `nao_lidas` (o `total_de_nao_lidas` do modelo, sem as arquivadas).
pub fn dica_da_bandeja(nao_lidas: i64) -> DicaDaBandeja {
    match nao_lidas {
        ..=0 => DicaDaBandeja::SoONome,
        1 => DicaDaBandeja::UmaNaoLida,
        _ => DicaDaBandeja::NaoLidas(nao_lidas),
    }
}

/// Há arquivo subindo (4.2, FC-400; W `App.vue`, o `beforeunload` com o `temUploadAtivo`): o de
/// uma mensagem na fila, do começo do primeiro arquivo ao `PUT /mensagem` (esperando a rede
/// também), ou a imagem de um grupo. Fechar o app agora para o envio no meio, e o arquivo que não
/// terminou fica pendente no servidor, sem outra URL de envio (S51).
pub fn enviando_arquivos(nucleo: &Nucleo) -> bool {
    nucleo.anexos().envios_ativos() > 0 || nucleo.envio().is_some_and(|e| !e.progresso().borrow().is_empty())
}

/// A hora de `momento` no `fuso` local, como "14:05" (o aviso do vencimento da sessão, 2.4). O
/// servidor manda UTC; o fuso local é só da tela.
pub fn hora_local(momento: OffsetDateTime, fuso: UtcOffset) -> String {
    let local = momento.to_offset(fuso);
    format!("{:02}:{:02}", local.hour(), local.minute())
}

/// A largura da barra lateral (a do web é 60 px; aqui o nome vai um pouco maior).
pub const LARGURA_DA_BARRA: f32 = 64.0;
/// A janela não fica mais estreita que isto: a barra, a lista estreita e a conversa mínima.
pub const LARGURA_MINIMA: f32 = 720.0;
/// Nem mais baixa que isto.
pub const ALTURA_MINIMA: f32 = 480.0;
/// A lista de conversas na janela larga (a do web).
pub const LISTA_LARGA: f32 = 290.0;
/// A lista de conversas na janela estreita.
pub const LISTA_ESTREITA: f32 = 240.0;
/// A janela a partir da qual a lista fica larga.
pub const JANELA_LARGA: f32 = 900.0;
/// O menor espaço da conversa ao lado da lista.
pub const CONVERSA_MINIMA: f32 = 360.0;
/// A largura de um painel da direita (os dados do grupo, as pastas).
pub const PAINEL_LATERAL: f32 = 320.0;

/// As colunas da seção Chat para uma largura de janela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colunas {
    /// A largura da lista de conversas.
    pub lista: f32,
    /// Um painel da direita cabe ao lado da conversa (senão, abrir um painel fecha o outro, e a
    /// janela que estreita fecha o aberto).
    pub painel_lateral: bool,
}

/// As colunas para a janela de `largura` (em pixels lógicos). A lista é a vista `estreita` do
/// form; o teste `navegacao` confere que as duas batem.
pub fn colunas(largura: f32) -> Colunas {
    let lista = if largura >= JANELA_LARGA {
        LISTA_LARGA
    } else {
        LISTA_ESTREITA
    };
    Colunas {
        lista,
        painel_lateral: largura >= LARGURA_DA_BARRA + lista + CONVERSA_MINIMA + PAINEL_LATERAL,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_hora_do_vencimento_vai_no_fuso_local_com_dois_digitos() {
        let vence = OffsetDateTime::from_unix_timestamp(1_794_330_300).expect("data"); // 2026-11-10 17:05 UTC
        let brasilia = UtcOffset::from_hms(-3, 0, 0).expect("fuso");
        assert_eq!(hora_local(vence, brasilia), "14:05");
        assert_eq!(hora_local(vence, UtcOffset::UTC), "17:05");
        let cedo = OffsetDateTime::from_unix_timestamp(1_794_294_060).expect("data"); // 07:01 UTC
        assert_eq!(hora_local(cedo, UtcOffset::UTC), "07:01");
    }

    #[test]
    fn as_secoes_tem_os_ids_do_web_na_ordem_da_barra() {
        let ids: Vec<_> = Secao::TODAS.iter().map(|s| s.id()).collect();
        assert_eq!(ids, ["config", "chat", "atividades", "chamadas", "anexos"]);
        for (indice, secao) in Secao::TODAS.into_iter().enumerate() {
            assert_eq!(Secao::de_id(secao.id()), Some(secao));
            assert_eq!(secao.pagina(), indice);
            assert_eq!(Secao::da_pagina(indice as i64), secao);
        }
        assert_eq!(Secao::de_id("ramal"), None, "o Ramal só com o SIP (Etapa 9)");
        assert_eq!(Secao::da_pagina(-1), Secao::Chat);
        assert_eq!(Secao::da_pagina(9), Secao::Chat);
    }

    #[test]
    fn o_contador_some_sem_pendentes_e_para_em_99_mais() {
        assert_eq!(texto_do_contador(0), None);
        assert_eq!(texto_do_contador(-3), None);
        assert_eq!(texto_do_contador(1).as_deref(), Some("1"));
        assert_eq!(texto_do_contador(99).as_deref(), Some("99"));
        assert_eq!(texto_do_contador(100).as_deref(), Some("99+"));
    }

    #[test]
    fn a_dica_da_bandeja_diz_quantas_nao_lidas() {
        assert_eq!(dica_da_bandeja(0), DicaDaBandeja::SoONome);
        assert_eq!(dica_da_bandeja(-1), DicaDaBandeja::SoONome);
        assert_eq!(dica_da_bandeja(1), DicaDaBandeja::UmaNaoLida);
        assert_eq!(dica_da_bandeja(2), DicaDaBandeja::NaoLidas(2));
        assert_eq!(dica_da_bandeja(250), DicaDaBandeja::NaoLidas(250));
    }

    #[test]
    fn a_janela_estreita_estreita_a_lista_e_fecha_o_painel() {
        assert_eq!(
            colunas(1280.0),
            Colunas {
                lista: LISTA_LARGA,
                painel_lateral: true
            }
        );
        assert_eq!(
            colunas(JANELA_LARGA),
            Colunas {
                lista: LISTA_LARGA,
                painel_lateral: false
            }
        );
        assert_eq!(
            colunas(LARGURA_MINIMA),
            Colunas {
                lista: LISTA_ESTREITA,
                painel_lateral: false
            }
        );
    }

    #[test]
    fn na_largura_minima_a_conversa_ainda_tem_o_espaco_dela() {
        let c = colunas(LARGURA_MINIMA);
        assert!(LARGURA_MINIMA - LARGURA_DA_BARRA - c.lista >= CONVERSA_MINIMA);
    }

    #[test]
    fn o_painel_so_entra_com_a_conversa_inteira_ao_lado() {
        let limite = LARGURA_DA_BARRA + LISTA_LARGA + CONVERSA_MINIMA + PAINEL_LATERAL;
        assert!(!colunas(limite - 1.0).painel_lateral);
        assert!(colunas(limite).painel_lateral);
    }
}

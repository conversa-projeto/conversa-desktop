//! Os atalhos de teclado da janela principal (TODO 8.10, FC-819, DSK-12; doc 03 §7.1). O web não
//! tem atalhos globais: estes são melhoria do desktop. Os do campo de mensagem, dos menus e dos
//! painéis (Enter, Tab, Esc...) são paridade e ficam nos itens deles; o Esc que ninguém usou fecha
//! o painel aberto (o `cancel_button` de cada um) e não passa por aqui. O zoom (Ctrl+=, Ctrl+−,
//! Ctrl+0 e Ctrl+roda, DSK-27) é do Aylis (`Ui::set_zoom_keys`), e o app só guarda o valor
//! ([`crate::zoom`]).
//!
//! Aqui fica só a regra, sem o Aylis: que combinação é qual atalho e qual é a conversa vizinha na
//! lista. Quem lê a tecla e faz a ação é o app.

/// A tecla de um atalho, sem os modificadores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tecla {
    /// Letra, número ou símbolo (`'f'`, `','`); a maiúscula vale como a minúscula.
    Caractere(char),
    Tab,
    Cima,
    Baixo,
    /// Qualquer outra (Esc, Enter, as de função...): nenhum atalho daqui.
    Outra,
}

/// Os modificadores apertados junto. O `meta` é a tecla do Windows: nenhum atalho do app a usa
/// (as combinações com ela são do sistema).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modificadores {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

/// Uma tecla com os modificadores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combinacao {
    pub tecla: Tecla,
    pub modificadores: Modificadores,
}

/// Os atalhos da janela principal (a lista do DSK-12, sem o Esc e o zoom: veja o módulo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Atalho {
    /// Ctrl+F: a pesquisa na conversa aberta (o botão do cabeçalho do chat, PES-01).
    PesquisarNaConversa,
    /// Ctrl+Shift+F: a pesquisa em todos os chats (PES-02, TODO 8.5).
    PesquisarEmTodos,
    /// Ctrl+K ou Ctrl+N: a "Nova conversa" (o "Pesquisar..." da lista, como o web: CON-02).
    NovaConversa,
    /// Ctrl+Shift+N: o "Criar grupo" (CON-07).
    NovoGrupo,
    /// Alt+↑ ou Ctrl+Shift+Tab: a conversa de cima na lista.
    ConversaAnterior,
    /// Alt+↓ ou Ctrl+Tab: a conversa de baixo na lista.
    ProximaConversa,
    /// Ctrl+,: as Configurações (8.2).
    Configuracoes,
    /// Ctrl+Shift+M: liga e desliga o microfone na chamada (CHA-05). Vale de qualquer janela do
    /// app (a da chamada também).
    MudoNaChamada,
}

impl Atalho {
    /// Todos, na ordem da tabela do "Sobre".
    pub const TODOS: [Atalho; 8] = [
        Atalho::PesquisarNaConversa,
        Atalho::PesquisarEmTodos,
        Atalho::NovaConversa,
        Atalho::NovoGrupo,
        Atalho::ConversaAnterior,
        Atalho::ProximaConversa,
        Atalho::Configuracoes,
        Atalho::MudoNaChamada,
    ];

    /// O atalho da combinação, se houver. O Ctrl com o Alt é o AltGr (o `@` e o `€` do teclado
    /// brasileiro): nunca é atalho, para não roubar o caractere do campo.
    pub fn da_combinacao(combinacao: Combinacao) -> Option<Atalho> {
        let Modificadores { ctrl, shift, alt, meta } = combinacao.modificadores;
        if meta {
            return None;
        }
        let tecla = match combinacao.tecla {
            Tecla::Caractere(c) => Tecla::Caractere(c.to_ascii_lowercase()),
            outra => outra,
        };
        match (ctrl, shift, alt, tecla) {
            (true, false, false, Tecla::Caractere('f')) => Some(Atalho::PesquisarNaConversa),
            (true, true, false, Tecla::Caractere('f')) => Some(Atalho::PesquisarEmTodos),
            (true, false, false, Tecla::Caractere('k' | 'n')) => Some(Atalho::NovaConversa),
            (true, true, false, Tecla::Caractere('n')) => Some(Atalho::NovoGrupo),
            (true, false, false, Tecla::Caractere(',')) => Some(Atalho::Configuracoes),
            (true, true, false, Tecla::Caractere('m')) => Some(Atalho::MudoNaChamada),
            (true, false, false, Tecla::Tab) | (false, false, true, Tecla::Baixo) => Some(Atalho::ProximaConversa),
            (true, true, false, Tecla::Tab) | (false, false, true, Tecla::Cima) => Some(Atalho::ConversaAnterior),
            _ => None,
        }
    }

    /// Vale com a tecla vinda de qualquer janela do app; os outros só com a janela principal em
    /// foco (num visualizador por cima, o Ctrl+N não abre nada escondido atrás).
    pub fn de_qualquer_janela(self) -> bool {
        matches!(self, Atalho::MudoNaChamada)
    }
}

/// Os atalhos da janela da chamada (TODO 6.15, FC-714; os mesmos do Teams): valem só com ela em
/// foco, para a pessoa não desligar sem querer de outra janela. O mudo (Ctrl+Shift+M) é o
/// [`Atalho::MudoNaChamada`], de qualquer janela, e não se repete aqui.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AtalhoDaChamada {
    /// Ctrl+Shift+O: liga e desliga a câmera.
    Camera,
    /// Ctrl+Shift+H: sai da chamada (ou cancela, enquanto chama).
    Sair,
}

impl AtalhoDaChamada {
    /// O atalho da combinação, se houver (sem o AltGr e sem a tecla do Windows, como o [`Atalho`]).
    pub fn da_combinacao(combinacao: Combinacao) -> Option<AtalhoDaChamada> {
        let Modificadores { ctrl, shift, alt, meta } = combinacao.modificadores;
        if meta || alt || !ctrl || !shift {
            return None;
        }
        match combinacao.tecla {
            Tecla::Caractere(c) if c.eq_ignore_ascii_case(&'o') => Some(AtalhoDaChamada::Camera),
            Tecla::Caractere(c) if c.eq_ignore_ascii_case(&'h') => Some(AtalhoDaChamada::Sair),
            _ => None,
        }
    }
}

/// A conversa vizinha de `aberta` em `ids` (as conversas na ordem da lista à mostra): a de baixo
/// (`para_baixo`) ou a de cima, dando a volta nas pontas, como o Ctrl+Tab dos navegadores. Sem
/// conversa aberta (ou com a aberta fora da lista, escondida pela busca), a primeira para baixo e
/// a última para cima. `None`: a lista está vazia, ou a aberta é a única.
pub fn conversa_vizinha(ids: &[i64], aberta: Option<i64>, para_baixo: bool) -> Option<i64> {
    let posicao = aberta.and_then(|id| ids.iter().position(|&outro| outro == id));
    let Some(posicao) = posicao else {
        return if para_baixo { ids.first() } else { ids.last() }.copied();
    };
    if ids.len() < 2 {
        return None;
    }
    let vizinha = if para_baixo {
        (posicao + 1) % ids.len()
    } else {
        (posicao + ids.len() - 1) % ids.len()
    };
    ids.get(vizinha).copied()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com(tecla: Tecla, ctrl: bool, shift: bool, alt: bool) -> Option<Atalho> {
        Atalho::da_combinacao(Combinacao {
            tecla,
            modificadores: Modificadores {
                ctrl,
                shift,
                alt,
                meta: false,
            },
        })
    }

    #[test]
    fn cada_combinacao_da_lista_do_dsk_12_e_o_seu_atalho() {
        use Tecla::*;
        assert_eq!(
            com(Caractere('f'), true, false, false),
            Some(Atalho::PesquisarNaConversa)
        );
        assert_eq!(com(Caractere('f'), true, true, false), Some(Atalho::PesquisarEmTodos));
        assert_eq!(com(Caractere('F'), true, true, false), Some(Atalho::PesquisarEmTodos));
        assert_eq!(com(Caractere('k'), true, false, false), Some(Atalho::NovaConversa));
        assert_eq!(com(Caractere('n'), true, false, false), Some(Atalho::NovaConversa));
        assert_eq!(com(Caractere('n'), true, true, false), Some(Atalho::NovoGrupo));
        assert_eq!(com(Cima, false, false, true), Some(Atalho::ConversaAnterior));
        assert_eq!(com(Baixo, false, false, true), Some(Atalho::ProximaConversa));
        assert_eq!(com(Tab, true, false, false), Some(Atalho::ProximaConversa));
        assert_eq!(com(Tab, true, true, false), Some(Atalho::ConversaAnterior));
        assert_eq!(com(Caractere(','), true, false, false), Some(Atalho::Configuracoes));
        assert_eq!(com(Caractere('m'), true, true, false), Some(Atalho::MudoNaChamada));
    }

    #[test]
    fn sem_o_modificador_certo_a_tecla_segue_para_o_campo() {
        use Tecla::*;
        // A letra sozinha, com Shift ou com o AltGr (Ctrl+Alt) é do campo de texto.
        assert_eq!(com(Caractere('f'), false, false, false), None);
        assert_eq!(com(Caractere('n'), false, true, false), None);
        assert_eq!(com(Caractere('k'), true, false, true), None);
        assert_eq!(com(Caractere('m'), true, false, false), None, "o Ctrl+M sem o Shift");
        // As setas sem o Alt andam no texto; o Tab sem o Ctrl troca o foco.
        assert_eq!(com(Cima, false, false, false), None);
        assert_eq!(com(Baixo, true, false, false), None);
        assert_eq!(com(Tab, false, false, false), None);
        assert_eq!(com(Tab, false, true, false), None);
        assert_eq!(com(Outra, true, false, false), None);
        // A tecla do Windows é do sistema.
        let com_meta = Combinacao {
            tecla: Caractere('f'),
            modificadores: Modificadores {
                ctrl: true,
                meta: true,
                ..Modificadores::default()
            },
        };
        assert_eq!(Atalho::da_combinacao(com_meta), None);
    }

    fn da_chamada(tecla: Tecla, ctrl: bool, shift: bool, alt: bool) -> Option<AtalhoDaChamada> {
        AtalhoDaChamada::da_combinacao(Combinacao {
            tecla,
            modificadores: Modificadores {
                ctrl,
                shift,
                alt,
                meta: false,
            },
        })
    }

    #[test]
    fn os_da_janela_da_chamada_sao_o_ctrl_shift_o_e_o_ctrl_shift_h() {
        use Tecla::*;
        assert_eq!(
            da_chamada(Caractere('o'), true, true, false),
            Some(AtalhoDaChamada::Camera)
        );
        assert_eq!(
            da_chamada(Caractere('O'), true, true, false),
            Some(AtalhoDaChamada::Camera)
        );
        assert_eq!(
            da_chamada(Caractere('h'), true, true, false),
            Some(AtalhoDaChamada::Sair)
        );
        assert_eq!(
            da_chamada(Caractere('H'), true, true, false),
            Some(AtalhoDaChamada::Sair)
        );
        // Sem o Ctrl ou sem o Shift, com o AltGr ou a tecla do Windows: nada.
        assert_eq!(da_chamada(Caractere('h'), true, false, false), None);
        assert_eq!(da_chamada(Caractere('h'), false, true, false), None);
        assert_eq!(da_chamada(Caractere('o'), true, true, true), None);
        let com_meta = Combinacao {
            tecla: Caractere('h'),
            modificadores: Modificadores {
                ctrl: true,
                shift: true,
                meta: true,
                ..Modificadores::default()
            },
        };
        assert_eq!(AtalhoDaChamada::da_combinacao(com_meta), None);
        // O mudo é do atalho de qualquer janela, não daqui; e os daqui não são da principal.
        assert_eq!(da_chamada(Caractere('m'), true, true, false), None);
        assert_eq!(com(Caractere('o'), true, true, false), None);
        assert_eq!(com(Caractere('h'), true, true, false), None);
    }

    #[test]
    fn so_o_mudo_vale_de_qualquer_janela() {
        for atalho in Atalho::TODOS {
            assert_eq!(
                atalho.de_qualquer_janela(),
                atalho == Atalho::MudoNaChamada,
                "{atalho:?}"
            );
        }
    }

    #[test]
    fn a_vizinha_da_a_volta_nas_pontas_e_comeca_pela_ponta_sem_a_aberta() {
        let ids = [10, 20, 30];
        assert_eq!(conversa_vizinha(&ids, Some(20), true), Some(30));
        assert_eq!(conversa_vizinha(&ids, Some(20), false), Some(10));
        assert_eq!(conversa_vizinha(&ids, Some(30), true), Some(10), "dá a volta embaixo");
        assert_eq!(conversa_vizinha(&ids, Some(10), false), Some(30), "dá a volta em cima");
        assert_eq!(conversa_vizinha(&ids, None, true), Some(10));
        assert_eq!(conversa_vizinha(&ids, None, false), Some(30));
        assert_eq!(
            conversa_vizinha(&ids, Some(99), true),
            Some(10),
            "a aberta fora da busca"
        );
        assert_eq!(conversa_vizinha(&[10], Some(10), true), None, "a única não troca");
        assert_eq!(conversa_vizinha(&[], None, true), None);
    }
}

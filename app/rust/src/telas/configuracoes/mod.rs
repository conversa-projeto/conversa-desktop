//! As Configurações na seção da barra (TODO 8.2, FC-804, CFG-01; W
//! `components/ProfileSettingsModal.vue`, os menus com sub-abas do `f351190`; K `feature/config`
//! `ConfiguracoesTela.kt`): à esquerda, os menus ("Pessoal" e "Administração"); à direita, o
//! título do menu, a descrição da aba, as sub-abas (com mais de uma) e o conteúdo. Ctrl+, abre
//! (DSK-12). Quem embute e mostra é o [`ligacao`].
//!
//! Cada aba some sem a permissão dela, como no web: as de uso (`pode`: tudo pode antes de as
//! permissões chegarem) e as de administração (`tem`: só depois de chegarem, e só com ela). Os
//! menus sem nenhuma aba à mostra somem, e o "Administração" junto quando não sobra nenhum.
//!
//! O Perfil (8.7, com o espaço usado da 8.25) é o [`perfil`], embutido na aba; o Tema (8.13) é o
//! [`tema`], com o seletor no form, e as cores dele (8.22 e 9.12) o [`cores`], embutido embaixo; a
//! Privacidade (8.16) é o [`privacidade`], com as chaves no
//! quadro "Status" da 2.22. O Sobre (8.10) tem a tabela dos atalhos de teclado no form.
//! O Sistema (8.11) e o Sistema › Inteligência artificial (8.17) são o [`sistema`], cada aba com
//! a parte dela, e Pessoas › Usuários (8.11, 8.12, 8.18 e 8.19: o "Novo usuário", a lista com as
//! permissões de cada pessoa e a telefonia da aberta, uma tela só como o web) é o [`acessos`],
//! cada um no form dele, embutido na aba a cada vez que ela aparece.
//! Chamadas e dispositivos › Sessão e periféricos (8.20) e › Permissões do Windows (8.9) são o
//! [`dispositivos`], um form com as duas partes, embutido a cada vez que uma delas aparece.
//! Chamadas e dispositivos › Qualidade (8.14) é o [`qualidade`], toda no form, com as regras dos
//! seletores lá. A aba do doc 07 §4 que ainda não tem a linha dela feita (Ramal SIP 9.x) fica
//! com o lugar e o texto do web e o "Em desenvolvimento".

pub mod acessos;
pub mod cores;
pub mod dispositivos;
pub mod ligacao;
pub mod perfil;
pub mod privacidade;
pub mod qualidade;
pub mod registro;
pub mod sistema;
pub mod sobre;
pub mod tema;

use conversa_modelo::permissoes::{PermissoesDeUso, codigo};

/// Os menus, na ordem do web e com os do desktop (Notificações e sons, Inicialização, Servidor,
/// Registro do app, Sobre) no lugar do doc 07 §4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grupo {
    Conta,
    Aparencia,
    Notificacoes,
    Chamadas,
    Inicializacao,
    Servidor,
    Registro,
    Sobre,
    Sistema,
    Pessoas,
}

/// As abas (as sub-abas dos menus).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aba {
    #[default]
    Perfil,
    Privacidade,
    Tema,
    Notificacoes,
    Qualidade,
    Dispositivos,
    Permissoes,
    RamalSip,
    Inicializacao,
    Servidor,
    Registro,
    Sobre,
    Sistema,
    Ia,
    Usuarios,
}

/// Quando uma aba aparece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visivel {
    Sempre,
    /// A permissão de uso (o `auth.pode` do web).
    Usa(&'static str),
    /// A permissão de administração (o `auth.temPermissao` do web).
    Administra(&'static str),
}

impl Visivel {
    fn vale(self, permissoes: &PermissoesDeUso) -> bool {
        match self {
            Visivel::Sempre => true,
            Visivel::Usa(codigo) => permissoes.pode(codigo),
            Visivel::Administra(codigo) => administra(permissoes, codigo),
        }
    }
}

/// A permissão de administração: só depois de as permissões chegarem, e só com ela (o
/// `temPermissao` do web; o `pode` deixa tudo antes de chegarem).
pub fn administra(permissoes: &PermissoesDeUso, codigo: &str) -> bool {
    permissoes.carregou() && permissoes.pode(codigo)
}

const GRUPOS: [Grupo; 10] = [
    Grupo::Conta,
    Grupo::Aparencia,
    Grupo::Notificacoes,
    Grupo::Chamadas,
    Grupo::Inicializacao,
    Grupo::Servidor,
    Grupo::Registro,
    Grupo::Sobre,
    Grupo::Sistema,
    Grupo::Pessoas,
];

impl Grupo {
    /// Todos, na ordem do menu.
    pub fn todos() -> [Grupo; 10] {
        GRUPOS
    }

    /// Os de "Administração".
    pub fn admin(self) -> bool {
        matches!(self, Grupo::Sistema | Grupo::Pessoas)
    }

    /// As abas do menu, na ordem das sub-abas.
    pub fn abas(self) -> &'static [Aba] {
        match self {
            Grupo::Conta => &[Aba::Perfil, Aba::Privacidade],
            Grupo::Aparencia => &[Aba::Tema],
            Grupo::Notificacoes => &[Aba::Notificacoes],
            Grupo::Chamadas => &[Aba::Qualidade, Aba::Dispositivos, Aba::Permissoes, Aba::RamalSip],
            Grupo::Inicializacao => &[Aba::Inicializacao],
            Grupo::Servidor => &[Aba::Servidor],
            Grupo::Registro => &[Aba::Registro],
            Grupo::Sobre => &[Aba::Sobre],
            Grupo::Sistema => &[Aba::Sistema, Aba::Ia],
            Grupo::Pessoas => &[Aba::Usuarios],
        }
    }

    /// As abas do menu que a pessoa vê.
    pub fn abas_visiveis(self, permissoes: &PermissoesDeUso) -> Vec<Aba> {
        self.abas()
            .iter()
            .copied()
            .filter(|aba| aba.visivel(permissoes))
            .collect()
    }

    /// O título do menu (o do web; os do desktop, do doc 07 §4).
    pub fn titulo(self) -> String {
        match self {
            Grupo::Conta => aylis::tr("Conta"),
            Grupo::Aparencia => aylis::tr("Aparência"),
            Grupo::Notificacoes => aylis::tr("Notificações e sons"),
            Grupo::Chamadas => aylis::tr("Chamadas e dispositivos"),
            Grupo::Inicializacao => aylis::tr("Inicialização"),
            Grupo::Servidor => aylis::tr("Servidor"),
            Grupo::Registro => aylis::tr("Registro do app"),
            Grupo::Sobre => aylis::tr("Sobre"),
            Grupo::Sistema => aylis::tr("Sistema"),
            Grupo::Pessoas => aylis::tr("Pessoas"),
        }
    }
}

impl Aba {
    /// O menu da aba.
    pub fn grupo(self) -> Grupo {
        match self {
            Aba::Perfil | Aba::Privacidade => Grupo::Conta,
            Aba::Tema => Grupo::Aparencia,
            Aba::Notificacoes => Grupo::Notificacoes,
            Aba::Qualidade | Aba::Dispositivos | Aba::Permissoes | Aba::RamalSip => Grupo::Chamadas,
            Aba::Inicializacao => Grupo::Inicializacao,
            Aba::Servidor => Grupo::Servidor,
            Aba::Registro => Grupo::Registro,
            Aba::Sobre => Grupo::Sobre,
            Aba::Sistema | Aba::Ia => Grupo::Sistema,
            Aba::Usuarios => Grupo::Pessoas,
        }
    }

    fn quando(self) -> Visivel {
        match self {
            Aba::Tema => Visivel::Usa(codigo::CORES),
            Aba::Qualidade => Visivel::Usa(codigo::CONFIG_CHAMADAS),
            Aba::RamalSip => Visivel::Usa(codigo::TELEFONIA),
            Aba::Sistema | Aba::Ia => Visivel::Administra(codigo::PARAMETROS),
            Aba::Usuarios => Visivel::Administra(codigo::PERMISSOES),
            _ => Visivel::Sempre,
        }
    }

    /// A pessoa vê a aba.
    pub fn visivel(self, permissoes: &PermissoesDeUso) -> bool {
        self.quando().vale(permissoes)
    }

    /// A descrição embaixo do título (a do web, com os acentos; as do desktop no mesmo tom).
    pub fn descricao(self) -> String {
        match self {
            Aba::Perfil => aylis::tr("Nome, e-mail, avatar e senha"),
            Aba::Privacidade => aylis::tr("Status, visto por último e aparecer offline"),
            Aba::Tema => aylis::tr("Tema claro ou escuro e cores do sistema, salvos neste computador"),
            Aba::Notificacoes => aylis::tr("Avisos das mensagens e das chamadas neste computador"),
            Aba::Qualidade => aylis::tr("Qualidade do áudio, vídeo e tela"),
            Aba::Dispositivos => aylis::tr("Sessão atual e periféricos locais"),
            Aba::Permissoes => aylis::tr("Notificações, microfone e câmera"),
            Aba::RamalSip => aylis::tr("Seu ramal SIP, configurado pelo administrador"),
            Aba::Inicializacao => aylis::tr("Abrir o Conversa ao entrar no Windows"),
            Aba::Servidor => aylis::tr("O endereço do servidor e os dados deste computador"),
            Aba::Registro => aylis::tr("O que o app fez nos últimos 7 dias, para investigar problemas"),
            Aba::Sobre => aylis::tr("A versão do app, os atalhos de teclado e os avisos de terceiros"),
            Aba::Sistema => aylis::tr("Configurações que valem para todos"),
            Aba::Ia => aylis::tr("Servidor de IA e de embeddings"),
            Aba::Usuarios => aylis::tr("Cadastrar pessoas e bots e o que cada um pode fazer"),
        }
    }

    /// A aba tem a tela dela; sem ela, o "Em desenvolvimento".
    pub fn tem_tela(self) -> bool {
        matches!(
            self,
            Aba::Perfil
                | Aba::Privacidade
                | Aba::Tema
                | Aba::Notificacoes
                | Aba::Qualidade
                | Aba::Dispositivos
                | Aba::Permissoes
                | Aba::Inicializacao
                | Aba::Servidor
                | Aba::Registro
                | Aba::Sobre
                | Aba::Sistema
                | Aba::Ia
                | Aba::Usuarios
        )
    }
}

/// Os menus que a pessoa vê, na ordem.
pub fn grupos_visiveis(permissoes: &PermissoesDeUso) -> Vec<Grupo> {
    Grupo::todos()
        .into_iter()
        .filter(|grupo| !grupo.abas_visiveis(permissoes).is_empty())
        .collect()
}

/// A aba que fica: a mesma, se a pessoa ainda a vê; senão, o Perfil (o `watch` do web, que volta
/// ao "usuario" quando a permissão sai).
pub fn aba_que_fica(atual: Aba, permissoes: &PermissoesDeUso) -> Aba {
    if atual.visivel(permissoes) { atual } else { Aba::Perfil }
}

/// O clique no menu abre a primeira aba dele que a pessoa vê.
pub fn primeira_aba(grupo: Grupo, permissoes: &PermissoesDeUso) -> Option<Aba> {
    grupo.abas_visiveis(permissoes).first().copied()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com(codigos: &[&str]) -> PermissoesDeUso {
        PermissoesDeUso::carregadas(codigos.iter().map(|c| (*c).to_string()))
    }

    #[test]
    fn antes_das_permissoes_somem_so_as_de_administracao() {
        let antes = PermissoesDeUso::default();
        assert_eq!(
            grupos_visiveis(&antes),
            [
                Grupo::Conta,
                Grupo::Aparencia,
                Grupo::Notificacoes,
                Grupo::Chamadas,
                Grupo::Inicializacao,
                Grupo::Servidor,
                Grupo::Registro,
                Grupo::Sobre,
            ]
        );
        assert_eq!(
            Grupo::Chamadas.abas_visiveis(&antes),
            [Aba::Qualidade, Aba::Dispositivos, Aba::Permissoes, Aba::RamalSip]
        );
    }

    #[test]
    fn cada_aba_some_sem_a_permissao_dela_e_o_menu_vazio_some_junto() {
        let nenhuma = com(&[]);
        let grupos = grupos_visiveis(&nenhuma);
        assert!(!grupos.contains(&Grupo::Aparencia), "o Tema pede as cores");
        assert!(!grupos.iter().any(|g| g.admin()));
        assert_eq!(
            Grupo::Chamadas.abas_visiveis(&nenhuma),
            [Aba::Dispositivos, Aba::Permissoes]
        );

        let admin = com(&[codigo::PARAMETROS, codigo::PERMISSOES, codigo::CORES]);
        let grupos = grupos_visiveis(&admin);
        assert!(grupos.contains(&Grupo::Sistema) && grupos.contains(&Grupo::Pessoas));
        assert!(grupos.contains(&Grupo::Aparencia));
        let so_sistema = com(&[codigo::PARAMETROS]);
        assert!(!grupos_visiveis(&so_sistema).contains(&Grupo::Pessoas));
    }

    #[test]
    fn a_aba_sem_permissao_volta_ao_perfil_e_o_menu_abre_a_primeira_que_a_pessoa_ve() {
        let nenhuma = com(&[]);
        assert_eq!(aba_que_fica(Aba::Sistema, &nenhuma), Aba::Perfil);
        assert_eq!(aba_que_fica(Aba::Privacidade, &nenhuma), Aba::Privacidade);
        assert_eq!(primeira_aba(Grupo::Chamadas, &nenhuma), Some(Aba::Dispositivos));
        assert_eq!(primeira_aba(Grupo::Sistema, &nenhuma), None);
        let sistema = com(&[codigo::PARAMETROS]);
        assert_eq!(Grupo::Sistema.abas_visiveis(&sistema), [Aba::Sistema, Aba::Ia]);
        for grupo in Grupo::todos() {
            for aba in grupo.abas() {
                assert_eq!(aba.grupo(), grupo, "{aba:?}");
            }
        }
    }
}

//! Chamadas e dispositivos › Sessão e periféricos (TODO 8.20, FC-818, CFG-03, DSK-30) e ›
//! Permissões do Windows (TODO 8.9, FC-806, CFG-04; W `ProfileSettingsModal.vue`, as abas
//! "dispositivos" e "permissoes"): um form (`frmDispositivos`) com as duas partes
//! ([`ParteDosDispositivos`]). Quem mexe no form é o [`ligacao`].
//!
//! - **Sessão atual**: o nome do computador, "Desktop", a versão do Windows e "Windows", os mesmos
//!   valores do `PATCH /dispositivo` da 2.3 (o `conversa_sistema::computador::descricao`, cortado
//!   nos limites), com o "Ativo" do web.
//! - **Dispositivos de mídia**: os microfones, as saídas de áudio e as câmeras, com as etiquetas
//!   "Padrão" e "Comunicação" (os papéis do Windows) e o "Atualizar lista" do web. Clicar escolhe
//!   (melhoria em relação ao web): a escolha fica nas preferências deste computador
//!   (`Nucleo::perifericos`) e vale na gravação (4.9), na foto (4.24), nos sons (5.2) e, quando a
//!   mídia real existir, na chamada (6.14). A lista fica atrás de [`ListaDosPerifericos`]: o `main`
//!   põe a do sistema (o `aylis-media` e os papéis do `conversa-sistema`); os testes, uma falsa.
//! - **Permissões do Windows**: o estado do microfone, da câmera e das notificações (o
//!   [`crate::telas::permissoes`]), com o "Abrir no Windows" de cada uma.

pub mod ligacao;

use std::sync::Arc;

use aylis::prelude::Ui;
use conversa_modelo::perifericos::{Etiqueta, Periferico, TipoDePeriferico, montar_a_lista};
use conversa_modelo::permissoes_do_windows::{AcessoAoAparelho, AcessoAsNotificacoes};

use crate::generated::BadgeStyle;

/// A parte do form que a aba mostra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParteDosDispositivos {
    /// Sessão e periféricos (8.20).
    #[default]
    Sessao,
    /// Permissões do Windows (8.9).
    Permissoes,
}

/// Quem lista os periféricos ligados ao computador (sem abrir nenhum; fora da thread da tela).
pub trait ListaDosPerifericos: Send + Sync {
    fn listar(&self) -> Vec<Periferico>;
}

/// Os periféricos do sistema: o que o `aylis-media` lista, com os papéis do Windows.
pub struct PerifericosDoSistema;

impl ListaDosPerifericos for PerifericosDoSistema {
    fn listar(&self) -> Vec<Periferico> {
        let aylis = conversa_midia::listar_do_sistema();
        let papeis = conversa_sistema::perifericos::papeis_do_windows();
        montar_a_lista(
            &aylis.microfones,
            &aylis.saidas,
            aylis.saida_padrao.as_deref(),
            &aylis.cameras,
            &papeis,
        )
    }
}

/// Nenhum periférico: o do app sem o `main` (um teste nunca lista os aparelhos de quem roda).
pub struct SemPerifericos;

impl ListaDosPerifericos for SemPerifericos {
    fn listar(&self) -> Vec<Periferico> {
        Vec::new()
    }
}

#[derive(Default)]
struct ListaDoApp(Option<Arc<dyn ListaDosPerifericos>>);

/// Quem lista os periféricos (o `main`: o do sistema; os testes: um falso).
pub fn usar_a_lista(ui: &mut Ui, lista: Arc<dyn ListaDosPerifericos>) {
    ui.extension::<ListaDoApp>().0 = Some(lista);
}

/// Quem lista agora (nenhum, se ninguém pôs).
pub(crate) fn lista(ui: &mut Ui) -> Arc<dyn ListaDosPerifericos> {
    ui.extension::<ListaDoApp>()
        .0
        .get_or_insert_with(|| Arc::new(SemPerifericos))
        .clone()
}

/// O título de cada tipo na lista.
pub fn titulo_do_tipo(tipo: TipoDePeriferico) -> String {
    match tipo {
        TipoDePeriferico::Microfone => aylis::tr("Microfones"),
        TipoDePeriferico::Saida => aylis::tr("Saídas de áudio"),
        TipoDePeriferico::Camera => aylis::tr("Câmeras"),
    }
}

/// O tipo sem nenhum ligado.
pub fn nenhum_do_tipo(tipo: TipoDePeriferico) -> String {
    match tipo {
        TipoDePeriferico::Microfone => aylis::tr("Nenhum microfone ligado ao computador."),
        TipoDePeriferico::Saida => aylis::tr("Nenhuma saída de áudio ligada ao computador."),
        TipoDePeriferico::Camera => aylis::tr("Nenhuma câmera ligada ao computador."),
    }
}

/// A etiqueta do web.
pub fn texto_da_etiqueta(etiqueta: Etiqueta) -> String {
    match etiqueta {
        Etiqueta::Padrao => aylis::tr("Padrão"),
        Etiqueta::Comunicacao => aylis::tr("Comunicação"),
    }
}

/// O estilo da etiqueta (o azul do "Padrão" e o cinza da "Comunicação", como o web).
pub fn estilo_da_etiqueta(etiqueta: Etiqueta) -> BadgeStyle {
    match etiqueta {
        Etiqueta::Padrao => BadgeStyle::Padrao,
        Etiqueta::Comunicacao => BadgeStyle::Comunicacao,
    }
}

/// A linha do escolhido que não está ligado agora.
pub fn texto_do_ausente(nome: &str) -> String {
    aylis::tr_with("{0} (desligado: vale o padrão até ele voltar)", &[&nome.to_owned()])
}

/// O estado de uma permissão na tela: o texto do web ("Concedida", "Negada", "Indisponível") e o
/// estilo do selo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstadoNaTela {
    pub texto: String,
    pub estilo: BadgeStyle,
    /// Por que está bloqueada (a chave do Windows); vazio sem bloqueio.
    pub motivo: String,
}

fn concedida() -> EstadoNaTela {
    EstadoNaTela {
        texto: aylis::tr("Concedida"),
        estilo: BadgeStyle::Permitida,
        motivo: String::new(),
    }
}

fn indisponivel() -> EstadoNaTela {
    EstadoNaTela {
        texto: aylis::tr("Indisponível"),
        estilo: BadgeStyle::NaoConferida,
        motivo: String::new(),
    }
}

fn negada(motivo: String) -> EstadoNaTela {
    EstadoNaTela {
        texto: aylis::tr("Negada"),
        estilo: BadgeStyle::Negada,
        motivo,
    }
}

/// O microfone ou a câmera na tela.
pub fn estado_do_aparelho(acesso: AcessoAoAparelho) -> EstadoNaTela {
    match acesso {
        AcessoAoAparelho::Permitido => concedida(),
        AcessoAoAparelho::NaoConferido => indisponivel(),
        bloqueado => negada(aylis::tr_with(
            "Bloqueada porque {0}.",
            &[&crate::telas::permissoes::onde_bloqueia(bloqueado)],
        )),
    }
}

/// As notificações na tela.
pub fn estado_das_notificacoes(acesso: AcessoAsNotificacoes) -> EstadoNaTela {
    match acesso {
        AcessoAsNotificacoes::Permitidas => concedida(),
        AcessoAsNotificacoes::NaoConferidas => indisponivel(),
        desligada => negada(aylis::tr_with(
            "Os toasts não aparecem enquanto {0}.",
            &[&crate::telas::permissoes::motivo_das_notificacoes(desligada)],
        )),
    }
}

//! Os estados de uma tela que carrega (K `core/ui` `Estados.kt`): Carregando, Vazio e Erro, por
//! cima do conteúdo.
//!
//! O painel é o `frmEstado` (`forms/componentes/estado.json`), embutido na tela num `Panel` próprio
//! (`FrmEstado::create_in`), com:
//! - o `ProgressCircle` girando e o texto, no Carregando;
//! - o `EmptyState` do Aylis no Vazio e no Erro; o do Erro tem o "Tentar de novo" quando a tela
//!   sabe tentar.
//!
//! A tela chama [`PainelDeEstado::mostrar`] com o [`EstadoDaTela`] que chega pela ponte: com
//! conteúdo, o painel some e a tela mostra o dela.

use std::rc::Rc;

use aylis::core::{ComponentId, Ui};

use crate::generated::{FrmEstado, FrmEstadoComponents};
use crate::telas::EstadoDaTela;

/// O que roda no "Tentar de novo".
pub type TentarDeNovo = Rc<dyn Fn(&mut Ui)>;

/// Os textos de cada estado, da tela que usa o painel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextosDoEstado {
    /// Abaixo do círculo girando; vazio, só o círculo.
    pub carregando: String,
    pub vazio: String,
    /// A segunda linha do vazio; pode ficar vazia.
    pub vazio_descricao: String,
    /// O ícone do vazio (os do Aylis: `chat`, `search`, `folder`, `phone`...).
    pub icone_vazio: String,
    /// O título do erro, com a mensagem embaixo. Vazio, a mensagem é o título, como no Kotlin. Na
    /// tela estreita, um título curto: o título do `EmptyState` não quebra linha (o texto quebra;
    /// IR-34).
    pub erro: String,
}

impl Default for TextosDoEstado {
    fn default() -> Self {
        Self {
            carregando: aylis::tr("Carregando..."),
            vazio: aylis::tr("Nada por aqui"),
            vazio_descricao: String::new(),
            icone_vazio: "chat".into(),
            erro: String::new(),
        }
    }
}

/// O painel de estado embutido numa tela.
#[derive(Clone, Copy, Debug)]
pub struct PainelDeEstado {
    c: FrmEstadoComponents,
}

impl PainelDeEstado {
    /// Põe um `frmEstado` dentro de `pai`, ocupando tudo, no Carregando.
    pub fn embutir(ui: &mut Ui, pai: ComponentId) -> Result<Self, aylis::Error> {
        let c = FrmEstado::create_in(ui, pai)?;
        c.form.set_align(ui, aylis::prelude::Align::Client);
        let painel = Self { c };
        painel.carregando(ui, &aylis::tr("Carregando..."));
        Ok(painel)
    }

    /// O form embutido.
    pub fn form(&self) -> ComponentId {
        self.c.form.id
    }

    pub fn componentes(&self) -> FrmEstadoComponents {
        self.c
    }

    /// O círculo girando, com `texto` abaixo (vazio: só o círculo).
    pub fn carregando(&self, ui: &mut Ui, texto: &str) {
        self.c.lblCarregando.set_text(ui, texto);
        self.c.lblCarregando.set_visible(ui, !texto.is_empty());
        self.so(ui, Qual::Carregando);
    }

    /// A tela vazia: o ícone, o título e a descrição (pode ser vazia).
    pub fn vazio(&self, ui: &mut Ui, titulo: &str, descricao: &str, icone: &str) {
        self.c.estVazio.set_title(ui, titulo);
        self.c.estVazio.set_text(ui, descricao);
        self.c.estVazio.set_icon(ui, icone);
        self.so(ui, Qual::Vazio);
    }

    /// O erro, com a mensagem no título, e o "Tentar de novo" quando `tentar_de_novo` vem.
    pub fn erro(&self, ui: &mut Ui, mensagem: &str, tentar_de_novo: Option<TentarDeNovo>) {
        self.erro_com_titulo(ui, "", mensagem, tentar_de_novo);
    }

    /// O erro com `titulo` em cima e a mensagem embaixo (o texto quebra linha). Com `titulo`
    /// vazio, é o [`Self::erro`].
    pub fn erro_com_titulo(&self, ui: &mut Ui, titulo: &str, mensagem: &str, tentar_de_novo: Option<TentarDeNovo>) {
        let (titulo, texto) = if titulo.is_empty() {
            (mensagem, "")
        } else {
            (titulo, mensagem)
        };
        self.c.estErro.set_title(ui, titulo);
        self.c.estErro.set_text(ui, texto);
        let acao = if tentar_de_novo.is_some() {
            aylis::tr("Tentar de novo")
        } else {
            String::new()
        };
        self.c.estErro.set_action(ui, acao);
        ui.with_form::<FrmEstado>(self.c.form.id, move |frm, _| frm.data.tentar_de_novo = tentar_de_novo);
        self.so(ui, Qual::Erro);
    }

    /// Some com o painel: a tela mostra o conteúdo dela.
    pub fn esconder(&self, ui: &mut Ui) {
        self.c.form.set_visible(ui, false);
    }

    pub fn visivel(&self, ui: &Ui) -> bool {
        self.c.form.visible(ui)
    }

    /// Mostra o estado da tela. Devolve `true` quando há conteúdo (o painel some, e a tela
    /// mostra o dela; no "atualizando", o conteúdo fica na tela).
    pub fn mostrar<T>(
        &self,
        ui: &mut Ui,
        estado: &EstadoDaTela<T>,
        textos: &TextosDoEstado,
        tentar_de_novo: Option<TentarDeNovo>,
    ) -> bool {
        match estado {
            EstadoDaTela::Carregando => self.carregando(ui, &textos.carregando),
            EstadoDaTela::Vazio => self.vazio(ui, &textos.vazio, &textos.vazio_descricao, &textos.icone_vazio),
            EstadoDaTela::Erro(mensagem) => self.erro_com_titulo(ui, &textos.erro, mensagem, tentar_de_novo),
            EstadoDaTela::Conteudo { .. } => {
                self.esconder(ui);
                return true;
            }
        }
        false
    }

    fn so(&self, ui: &mut Ui, qual: Qual) {
        self.c.form.set_visible(ui, true);
        self.c.lytCarregando.set_visible(ui, qual == Qual::Carregando);
        self.c.prgCarregando.set_indeterminate(ui, qual == Qual::Carregando);
        self.c.estVazio.set_visible(ui, qual == Qual::Vazio);
        self.c.estErro.set_visible(ui, qual == Qual::Erro);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Qual {
    Carregando,
    Vazio,
    Erro,
}

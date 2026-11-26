
/// O form frmPesquisaNaConversa: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPesquisaNaConversa {
    pub form: Form,
    pub pnlBarraPesquisa: Panel,
    pub btnFecharPesquisa: Button,
    pub btnBuscarNaConversa: Button,
    pub edtPesquisaNaConversa: Edit,
    pub pnlDivisorPesquisa: Panel,
    pub pnlResultadosPesquisa: Panel,
    pub lblContagemPesquisa: Label,
    pub pnlDivisorContagem: Panel,
    pub lstResultadosPesquisa: VirtualList,
    pub pnlResultadoPesquisa: Panel,
    pub lytAutorResultado: Layout,
    pub lblQuandoResultado: Label,
    pub lblAutorResultado: Label,
    pub bdgChatDaLigacao: Badge,
    pub lblTrechoResultado: Label,
    pub data: super::chat_pesquisa_na_conversa::Data,
}

/// Os componentes do frmPesquisaNaConversa sem o estado, para o código fora dos handlers
/// (`FrmPesquisaNaConversa::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPesquisaNaConversaComponents {
    pub form: Form,
    pub pnlBarraPesquisa: Panel,
    pub btnFecharPesquisa: Button,
    pub btnBuscarNaConversa: Button,
    pub edtPesquisaNaConversa: Edit,
    pub pnlDivisorPesquisa: Panel,
    pub pnlResultadosPesquisa: Panel,
    pub lblContagemPesquisa: Label,
    pub pnlDivisorContagem: Panel,
    pub lstResultadosPesquisa: VirtualList,
    pub pnlResultadoPesquisa: Panel,
    pub lytAutorResultado: Layout,
    pub lblQuandoResultado: Label,
    pub lblAutorResultado: Label,
    pub bdgChatDaLigacao: Badge,
    pub lblTrechoResultado: Label,
}

/// Uma linha do `lstResultadosPesquisa` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmPesquisaNaConversaLstResultadosPesquisaRow {
    pub index: usize,
    pub pnlResultadoPesquisa: Panel,
    pub lytAutorResultado: Layout,
    pub lblQuandoResultado: Label,
    pub lblAutorResultado: Label,
    pub bdgChatDaLigacao: Badge,
    pub lblTrechoResultado: Label,
}

impl FrmPesquisaNaConversaComponents {
    /// A linha do item `index` do `lstResultadosPesquisa` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstResultadosPesquisa_row(&self, ui: &Ui, index: usize) -> Option<FrmPesquisaNaConversaLstResultadosPesquisaRow> {
        Some(FrmPesquisaNaConversaLstResultadosPesquisaRow {
            index,
            pnlResultadoPesquisa: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.pnlResultadoPesquisa.id)? },
            lytAutorResultado: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lytAutorResultado.id)? },
            lblQuandoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lblQuandoResultado.id)? },
            lblAutorResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lblAutorResultado.id)? },
            bdgChatDaLigacao: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.bdgChatDaLigacao.id)? },
            lblTrechoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lblTrechoResultado.id)? },
        })
    }

    /// A linha do `lstResultadosPesquisa` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstResultadosPesquisa_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPesquisaNaConversaLstResultadosPesquisaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstResultadosPesquisa.id, component)?;
        self.lstResultadosPesquisa_row(ui, index)
    }

}

impl std::ops::Deref for FrmPesquisaNaConversa {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPesquisaNaConversa {
    /// A linha do item `index` do `lstResultadosPesquisa` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstResultadosPesquisa_row(&self, ui: &Ui, index: usize) -> Option<FrmPesquisaNaConversaLstResultadosPesquisaRow> {
        Some(FrmPesquisaNaConversaLstResultadosPesquisaRow {
            index,
            pnlResultadoPesquisa: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.pnlResultadoPesquisa.id)? },
            lytAutorResultado: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lytAutorResultado.id)? },
            lblQuandoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lblQuandoResultado.id)? },
            lblAutorResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lblAutorResultado.id)? },
            bdgChatDaLigacao: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.bdgChatDaLigacao.id)? },
            lblTrechoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultadosPesquisa.id, index, self.lblTrechoResultado.id)? },
        })
    }

    /// A linha do `lstResultadosPesquisa` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstResultadosPesquisa_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPesquisaNaConversaLstResultadosPesquisaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstResultadosPesquisa.id, component)?;
        self.lstResultadosPesquisa_row(ui, index)
    }

    /// Monta a instância de um frmPesquisaNaConversa recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlBarraPesquisa: Panel { id: handles::resolve(ui, root, "pnlBarraPesquisa", "Panel", &mut problems) },
            btnFecharPesquisa: Button { id: handles::resolve(ui, root, "btnFecharPesquisa", "Button", &mut problems) },
            btnBuscarNaConversa: Button { id: handles::resolve(ui, root, "btnBuscarNaConversa", "Button", &mut problems) },
            edtPesquisaNaConversa: Edit { id: handles::resolve(ui, root, "edtPesquisaNaConversa", "Edit", &mut problems) },
            pnlDivisorPesquisa: Panel { id: handles::resolve(ui, root, "pnlDivisorPesquisa", "Panel", &mut problems) },
            pnlResultadosPesquisa: Panel { id: handles::resolve(ui, root, "pnlResultadosPesquisa", "Panel", &mut problems) },
            lblContagemPesquisa: Label { id: handles::resolve(ui, root, "lblContagemPesquisa", "Label", &mut problems) },
            pnlDivisorContagem: Panel { id: handles::resolve(ui, root, "pnlDivisorContagem", "Panel", &mut problems) },
            lstResultadosPesquisa: VirtualList { id: handles::resolve(ui, root, "lstResultadosPesquisa", "VirtualList", &mut problems) },
            pnlResultadoPesquisa: Panel { id: handles::resolve(ui, root, "pnlResultadoPesquisa", "Panel", &mut problems) },
            lytAutorResultado: Layout { id: handles::resolve(ui, root, "lytAutorResultado", "Layout", &mut problems) },
            lblQuandoResultado: Label { id: handles::resolve(ui, root, "lblQuandoResultado", "Label", &mut problems) },
            lblAutorResultado: Label { id: handles::resolve(ui, root, "lblAutorResultado", "Label", &mut problems) },
            bdgChatDaLigacao: Badge { id: handles::resolve(ui, root, "bdgChatDaLigacao", "Badge", &mut problems) },
            lblTrechoResultado: Label { id: handles::resolve(ui, root, "lblTrechoResultado", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPesquisaNaConversa não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPesquisaNaConversaComponents {
            form: instance.form,
            pnlBarraPesquisa: instance.pnlBarraPesquisa,
            btnFecharPesquisa: instance.btnFecharPesquisa,
            btnBuscarNaConversa: instance.btnBuscarNaConversa,
            edtPesquisaNaConversa: instance.edtPesquisaNaConversa,
            pnlDivisorPesquisa: instance.pnlDivisorPesquisa,
            pnlResultadosPesquisa: instance.pnlResultadosPesquisa,
            lblContagemPesquisa: instance.lblContagemPesquisa,
            pnlDivisorContagem: instance.pnlDivisorContagem,
            lstResultadosPesquisa: instance.lstResultadosPesquisa,
            pnlResultadoPesquisa: instance.pnlResultadoPesquisa,
            lytAutorResultado: instance.lytAutorResultado,
            lblQuandoResultado: instance.lblQuandoResultado,
            lblAutorResultado: instance.lblAutorResultado,
            bdgChatDaLigacao: instance.bdgChatDaLigacao,
            lblTrechoResultado: instance.lblTrechoResultado,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPesquisaNaConversa aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPesquisaNaConversa chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPesquisaNaConversaComponents> {
        ui.form_components(ui.find_path("frmPesquisaNaConversa")?)
    }

    /// Cria o frmPesquisaNaConversa (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPesquisaNaConversa")
    }

    /// Cria mais um frmPesquisaNaConversa dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPesquisaNaConversa`, `frmPesquisaNaConversa2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPesquisaNaConversaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPesquisaNaConversa")?;
        let name = ui.free_name_in(parent, "frmPesquisaNaConversa");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmPesquisaNaConversa (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPesquisaNaConversaComponents> {
        ui.form_components(root)
    }

    /// O frmPesquisaNaConversa aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPesquisaNaConversa, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPesquisaNaConversa> {
        ui.form_instance(ui.find_path("frmPesquisaNaConversa")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPesquisaNaConversa> {
        let form = ui.find_path("frmPesquisaNaConversa")?;
        ui.form_instance_mut(form)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgChatDaLigacao" => Some(self.bdgChatDaLigacao),
            _ => None,
        }
    }

    /// O Badge que disparou o evento (`None` se o `sender` não é um Badge deste form).
    pub fn sender_as_badge(&self, ui: &Ui, sender: ComponentId) -> Option<Badge> {
        self.find_badge(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharPesquisa" => Some(self.btnFecharPesquisa),
            "btnBuscarNaConversa" => Some(self.btnBuscarNaConversa),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtPesquisaNaConversa" => Some(self.edtPesquisaNaConversa),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblContagemPesquisa" => Some(self.lblContagemPesquisa),
            "lblQuandoResultado" => Some(self.lblQuandoResultado),
            "lblAutorResultado" => Some(self.lblAutorResultado),
            "lblTrechoResultado" => Some(self.lblTrechoResultado),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Layout deste form com o nome (`None` se não há um Layout com ele).
    pub fn find_layout(&self, name: &str) -> Option<Layout> {
        match name {
            "lytAutorResultado" => Some(self.lytAutorResultado),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlBarraPesquisa" => Some(self.pnlBarraPesquisa),
            "pnlDivisorPesquisa" => Some(self.pnlDivisorPesquisa),
            "pnlResultadosPesquisa" => Some(self.pnlResultadosPesquisa),
            "pnlDivisorContagem" => Some(self.pnlDivisorContagem),
            "pnlResultadoPesquisa" => Some(self.pnlResultadoPesquisa),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstResultadosPesquisa" => Some(self.lstResultadosPesquisa),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

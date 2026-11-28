
/// O form frmQuemPrecisaConfirmar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmQuemPrecisaConfirmar {
    pub form: Form,
    pub lytCabecalhoConfirmacao: Layout,
    pub btnFecharConfirmacao: Button,
    pub lblTituloConfirmacao: Label,
    pub edtFiltroConfirmacao: Edit,
    pub pnlTodos: Panel,
    pub chkTodos: CheckBox,
    pub lblTodos: Label,
    pub pnlDivisorTodos: Panel,
    pub lytBotoesConfirmacao: Layout,
    pub btnConfirmarEscolha: Button,
    pub btnCancelarConfirmacao: Button,
    pub lblAvisoConfirmacao: Label,
    pub lstQuemConfirma: VirtualList,
    pub pnlLinhaQuemConfirma: Panel,
    pub pnlQuemConfirma: Panel,
    pub chkQuemConfirma: CheckBox,
    pub pnlInicialQuemConfirma: Panel,
    pub lblInicialQuemConfirma: Label,
    pub lblNomeQuemConfirma: Label,
    pub data: super::chat_quem_precisa_confirmar::Data,
}

/// Os componentes do frmQuemPrecisaConfirmar sem o estado, para o código fora dos handlers
/// (`FrmQuemPrecisaConfirmar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmQuemPrecisaConfirmarComponents {
    pub form: Form,
    pub lytCabecalhoConfirmacao: Layout,
    pub btnFecharConfirmacao: Button,
    pub lblTituloConfirmacao: Label,
    pub edtFiltroConfirmacao: Edit,
    pub pnlTodos: Panel,
    pub chkTodos: CheckBox,
    pub lblTodos: Label,
    pub pnlDivisorTodos: Panel,
    pub lytBotoesConfirmacao: Layout,
    pub btnConfirmarEscolha: Button,
    pub btnCancelarConfirmacao: Button,
    pub lblAvisoConfirmacao: Label,
    pub lstQuemConfirma: VirtualList,
    pub pnlLinhaQuemConfirma: Panel,
    pub pnlQuemConfirma: Panel,
    pub chkQuemConfirma: CheckBox,
    pub pnlInicialQuemConfirma: Panel,
    pub lblInicialQuemConfirma: Label,
    pub lblNomeQuemConfirma: Label,
}

/// Uma linha do `lstQuemConfirma` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmQuemPrecisaConfirmarLstQuemConfirmaRow {
    pub index: usize,
    pub pnlLinhaQuemConfirma: Panel,
    pub pnlQuemConfirma: Panel,
    pub chkQuemConfirma: CheckBox,
    pub pnlInicialQuemConfirma: Panel,
    pub lblInicialQuemConfirma: Label,
    pub lblNomeQuemConfirma: Label,
}

impl FrmQuemPrecisaConfirmarComponents {
    /// A linha do item `index` do `lstQuemConfirma` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstQuemConfirma_row(&self, ui: &Ui, index: usize) -> Option<FrmQuemPrecisaConfirmarLstQuemConfirmaRow> {
        Some(FrmQuemPrecisaConfirmarLstQuemConfirmaRow {
            index,
            pnlLinhaQuemConfirma: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.pnlLinhaQuemConfirma.id)? },
            pnlQuemConfirma: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.pnlQuemConfirma.id)? },
            chkQuemConfirma: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.chkQuemConfirma.id)? },
            pnlInicialQuemConfirma: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.pnlInicialQuemConfirma.id)? },
            lblInicialQuemConfirma: Label { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.lblInicialQuemConfirma.id)? },
            lblNomeQuemConfirma: Label { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.lblNomeQuemConfirma.id)? },
        })
    }

    /// A linha do `lstQuemConfirma` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstQuemConfirma_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmQuemPrecisaConfirmarLstQuemConfirmaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstQuemConfirma.id, component)?;
        self.lstQuemConfirma_row(ui, index)
    }

}

impl std::ops::Deref for FrmQuemPrecisaConfirmar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmQuemPrecisaConfirmar {
    /// A linha do item `index` do `lstQuemConfirma` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstQuemConfirma_row(&self, ui: &Ui, index: usize) -> Option<FrmQuemPrecisaConfirmarLstQuemConfirmaRow> {
        Some(FrmQuemPrecisaConfirmarLstQuemConfirmaRow {
            index,
            pnlLinhaQuemConfirma: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.pnlLinhaQuemConfirma.id)? },
            pnlQuemConfirma: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.pnlQuemConfirma.id)? },
            chkQuemConfirma: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.chkQuemConfirma.id)? },
            pnlInicialQuemConfirma: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.pnlInicialQuemConfirma.id)? },
            lblInicialQuemConfirma: Label { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.lblInicialQuemConfirma.id)? },
            lblNomeQuemConfirma: Label { id: aylis::prelude::VirtualList::part(ui, self.lstQuemConfirma.id, index, self.lblNomeQuemConfirma.id)? },
        })
    }

    /// A linha do `lstQuemConfirma` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstQuemConfirma_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmQuemPrecisaConfirmarLstQuemConfirmaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstQuemConfirma.id, component)?;
        self.lstQuemConfirma_row(ui, index)
    }

    /// Monta a instância de um frmQuemPrecisaConfirmar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoConfirmacao: Layout { id: handles::resolve(ui, root, "lytCabecalhoConfirmacao", "Layout", &mut problems) },
            btnFecharConfirmacao: Button { id: handles::resolve(ui, root, "btnFecharConfirmacao", "Button", &mut problems) },
            lblTituloConfirmacao: Label { id: handles::resolve(ui, root, "lblTituloConfirmacao", "Label", &mut problems) },
            edtFiltroConfirmacao: Edit { id: handles::resolve(ui, root, "edtFiltroConfirmacao", "Edit", &mut problems) },
            pnlTodos: Panel { id: handles::resolve(ui, root, "pnlTodos", "Panel", &mut problems) },
            chkTodos: CheckBox { id: handles::resolve(ui, root, "chkTodos", "CheckBox", &mut problems) },
            lblTodos: Label { id: handles::resolve(ui, root, "lblTodos", "Label", &mut problems) },
            pnlDivisorTodos: Panel { id: handles::resolve(ui, root, "pnlDivisorTodos", "Panel", &mut problems) },
            lytBotoesConfirmacao: Layout { id: handles::resolve(ui, root, "lytBotoesConfirmacao", "Layout", &mut problems) },
            btnConfirmarEscolha: Button { id: handles::resolve(ui, root, "btnConfirmarEscolha", "Button", &mut problems) },
            btnCancelarConfirmacao: Button { id: handles::resolve(ui, root, "btnCancelarConfirmacao", "Button", &mut problems) },
            lblAvisoConfirmacao: Label { id: handles::resolve(ui, root, "lblAvisoConfirmacao", "Label", &mut problems) },
            lstQuemConfirma: VirtualList { id: handles::resolve(ui, root, "lstQuemConfirma", "VirtualList", &mut problems) },
            pnlLinhaQuemConfirma: Panel { id: handles::resolve(ui, root, "pnlLinhaQuemConfirma", "Panel", &mut problems) },
            pnlQuemConfirma: Panel { id: handles::resolve(ui, root, "pnlQuemConfirma", "Panel", &mut problems) },
            chkQuemConfirma: CheckBox { id: handles::resolve(ui, root, "chkQuemConfirma", "CheckBox", &mut problems) },
            pnlInicialQuemConfirma: Panel { id: handles::resolve(ui, root, "pnlInicialQuemConfirma", "Panel", &mut problems) },
            lblInicialQuemConfirma: Label { id: handles::resolve(ui, root, "lblInicialQuemConfirma", "Label", &mut problems) },
            lblNomeQuemConfirma: Label { id: handles::resolve(ui, root, "lblNomeQuemConfirma", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmQuemPrecisaConfirmar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmQuemPrecisaConfirmarComponents {
            form: instance.form,
            lytCabecalhoConfirmacao: instance.lytCabecalhoConfirmacao,
            btnFecharConfirmacao: instance.btnFecharConfirmacao,
            lblTituloConfirmacao: instance.lblTituloConfirmacao,
            edtFiltroConfirmacao: instance.edtFiltroConfirmacao,
            pnlTodos: instance.pnlTodos,
            chkTodos: instance.chkTodos,
            lblTodos: instance.lblTodos,
            pnlDivisorTodos: instance.pnlDivisorTodos,
            lytBotoesConfirmacao: instance.lytBotoesConfirmacao,
            btnConfirmarEscolha: instance.btnConfirmarEscolha,
            btnCancelarConfirmacao: instance.btnCancelarConfirmacao,
            lblAvisoConfirmacao: instance.lblAvisoConfirmacao,
            lstQuemConfirma: instance.lstQuemConfirma,
            pnlLinhaQuemConfirma: instance.pnlLinhaQuemConfirma,
            pnlQuemConfirma: instance.pnlQuemConfirma,
            chkQuemConfirma: instance.chkQuemConfirma,
            pnlInicialQuemConfirma: instance.pnlInicialQuemConfirma,
            lblInicialQuemConfirma: instance.lblInicialQuemConfirma,
            lblNomeQuemConfirma: instance.lblNomeQuemConfirma,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmQuemPrecisaConfirmar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmQuemPrecisaConfirmar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmQuemPrecisaConfirmarComponents> {
        ui.form_components(ui.find_path("frmQuemPrecisaConfirmar")?)
    }

    /// Cria o frmQuemPrecisaConfirmar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmQuemPrecisaConfirmar")
    }

    /// Cria mais um frmQuemPrecisaConfirmar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmQuemPrecisaConfirmar`, `frmQuemPrecisaConfirmar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmQuemPrecisaConfirmarComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmQuemPrecisaConfirmar")?;
        let name = ui.free_name_in(parent, "frmQuemPrecisaConfirmar");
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

    /// Os componentes de uma instância do frmQuemPrecisaConfirmar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmQuemPrecisaConfirmarComponents> {
        ui.form_components(root)
    }

    /// O frmQuemPrecisaConfirmar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmQuemPrecisaConfirmar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmQuemPrecisaConfirmar> {
        ui.form_instance(ui.find_path("frmQuemPrecisaConfirmar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmQuemPrecisaConfirmar> {
        let form = ui.find_path("frmQuemPrecisaConfirmar")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharConfirmacao" => Some(self.btnFecharConfirmacao),
            "btnConfirmarEscolha" => Some(self.btnConfirmarEscolha),
            "btnCancelarConfirmacao" => Some(self.btnCancelarConfirmacao),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkTodos" => Some(self.chkTodos),
            "chkQuemConfirma" => Some(self.chkQuemConfirma),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtFiltroConfirmacao" => Some(self.edtFiltroConfirmacao),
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
            "lblTituloConfirmacao" => Some(self.lblTituloConfirmacao),
            "lblTodos" => Some(self.lblTodos),
            "lblAvisoConfirmacao" => Some(self.lblAvisoConfirmacao),
            "lblInicialQuemConfirma" => Some(self.lblInicialQuemConfirma),
            "lblNomeQuemConfirma" => Some(self.lblNomeQuemConfirma),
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
            "lytCabecalhoConfirmacao" => Some(self.lytCabecalhoConfirmacao),
            "lytBotoesConfirmacao" => Some(self.lytBotoesConfirmacao),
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
            "pnlTodos" => Some(self.pnlTodos),
            "pnlDivisorTodos" => Some(self.pnlDivisorTodos),
            "pnlLinhaQuemConfirma" => Some(self.pnlLinhaQuemConfirma),
            "pnlQuemConfirma" => Some(self.pnlQuemConfirma),
            "pnlInicialQuemConfirma" => Some(self.pnlInicialQuemConfirma),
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
            "lstQuemConfirma" => Some(self.lstQuemConfirma),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

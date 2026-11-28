
/// O form frmAdicionarAChamada: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAdicionarAChamada {
    pub form: Form,
    pub lytCabecalhoAdicionar: Layout,
    pub btnFecharAdicionar: Button,
    pub lblTituloAdicionar: Label,
    pub edtFiltroAdicionar: Edit,
    pub lytBotoesAdicionar: Layout,
    pub btnConfirmarAdicionar: Button,
    pub btnCancelarAdicionar: Button,
    pub lblAvisoAdicionar: Label,
    pub lstAdicionar: VirtualList,
    pub pnlLinhaAdicionar: Panel,
    pub pnlContatoAdicionar: Panel,
    pub chkContatoAdicionar: CheckBox,
    pub pnlInicialAdicionar: Panel,
    pub lblInicialAdicionar: Label,
    pub lblNomeAdicionar: Label,
    pub data: super::chamada_adicionar::Data,
}

/// Os componentes do frmAdicionarAChamada sem o estado, para o código fora dos handlers
/// (`FrmAdicionarAChamada::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAdicionarAChamadaComponents {
    pub form: Form,
    pub lytCabecalhoAdicionar: Layout,
    pub btnFecharAdicionar: Button,
    pub lblTituloAdicionar: Label,
    pub edtFiltroAdicionar: Edit,
    pub lytBotoesAdicionar: Layout,
    pub btnConfirmarAdicionar: Button,
    pub btnCancelarAdicionar: Button,
    pub lblAvisoAdicionar: Label,
    pub lstAdicionar: VirtualList,
    pub pnlLinhaAdicionar: Panel,
    pub pnlContatoAdicionar: Panel,
    pub chkContatoAdicionar: CheckBox,
    pub pnlInicialAdicionar: Panel,
    pub lblInicialAdicionar: Label,
    pub lblNomeAdicionar: Label,
}

/// Uma linha do `lstAdicionar` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmAdicionarAChamadaLstAdicionarRow {
    pub index: usize,
    pub pnlLinhaAdicionar: Panel,
    pub pnlContatoAdicionar: Panel,
    pub chkContatoAdicionar: CheckBox,
    pub pnlInicialAdicionar: Panel,
    pub lblInicialAdicionar: Label,
    pub lblNomeAdicionar: Label,
}

impl FrmAdicionarAChamadaComponents {
    /// A linha do item `index` do `lstAdicionar` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAdicionar_row(&self, ui: &Ui, index: usize) -> Option<FrmAdicionarAChamadaLstAdicionarRow> {
        Some(FrmAdicionarAChamadaLstAdicionarRow {
            index,
            pnlLinhaAdicionar: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.pnlLinhaAdicionar.id)? },
            pnlContatoAdicionar: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.pnlContatoAdicionar.id)? },
            chkContatoAdicionar: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.chkContatoAdicionar.id)? },
            pnlInicialAdicionar: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.pnlInicialAdicionar.id)? },
            lblInicialAdicionar: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.lblInicialAdicionar.id)? },
            lblNomeAdicionar: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.lblNomeAdicionar.id)? },
        })
    }

    /// A linha do `lstAdicionar` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAdicionar_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAdicionarAChamadaLstAdicionarRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAdicionar.id, component)?;
        self.lstAdicionar_row(ui, index)
    }

}

impl std::ops::Deref for FrmAdicionarAChamada {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAdicionarAChamada {
    /// A linha do item `index` do `lstAdicionar` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAdicionar_row(&self, ui: &Ui, index: usize) -> Option<FrmAdicionarAChamadaLstAdicionarRow> {
        Some(FrmAdicionarAChamadaLstAdicionarRow {
            index,
            pnlLinhaAdicionar: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.pnlLinhaAdicionar.id)? },
            pnlContatoAdicionar: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.pnlContatoAdicionar.id)? },
            chkContatoAdicionar: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.chkContatoAdicionar.id)? },
            pnlInicialAdicionar: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.pnlInicialAdicionar.id)? },
            lblInicialAdicionar: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.lblInicialAdicionar.id)? },
            lblNomeAdicionar: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAdicionar.id, index, self.lblNomeAdicionar.id)? },
        })
    }

    /// A linha do `lstAdicionar` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAdicionar_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAdicionarAChamadaLstAdicionarRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAdicionar.id, component)?;
        self.lstAdicionar_row(ui, index)
    }

    /// Monta a instância de um frmAdicionarAChamada recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoAdicionar: Layout { id: handles::resolve(ui, root, "lytCabecalhoAdicionar", "Layout", &mut problems) },
            btnFecharAdicionar: Button { id: handles::resolve(ui, root, "btnFecharAdicionar", "Button", &mut problems) },
            lblTituloAdicionar: Label { id: handles::resolve(ui, root, "lblTituloAdicionar", "Label", &mut problems) },
            edtFiltroAdicionar: Edit { id: handles::resolve(ui, root, "edtFiltroAdicionar", "Edit", &mut problems) },
            lytBotoesAdicionar: Layout { id: handles::resolve(ui, root, "lytBotoesAdicionar", "Layout", &mut problems) },
            btnConfirmarAdicionar: Button { id: handles::resolve(ui, root, "btnConfirmarAdicionar", "Button", &mut problems) },
            btnCancelarAdicionar: Button { id: handles::resolve(ui, root, "btnCancelarAdicionar", "Button", &mut problems) },
            lblAvisoAdicionar: Label { id: handles::resolve(ui, root, "lblAvisoAdicionar", "Label", &mut problems) },
            lstAdicionar: VirtualList { id: handles::resolve(ui, root, "lstAdicionar", "VirtualList", &mut problems) },
            pnlLinhaAdicionar: Panel { id: handles::resolve(ui, root, "pnlLinhaAdicionar", "Panel", &mut problems) },
            pnlContatoAdicionar: Panel { id: handles::resolve(ui, root, "pnlContatoAdicionar", "Panel", &mut problems) },
            chkContatoAdicionar: CheckBox { id: handles::resolve(ui, root, "chkContatoAdicionar", "CheckBox", &mut problems) },
            pnlInicialAdicionar: Panel { id: handles::resolve(ui, root, "pnlInicialAdicionar", "Panel", &mut problems) },
            lblInicialAdicionar: Label { id: handles::resolve(ui, root, "lblInicialAdicionar", "Label", &mut problems) },
            lblNomeAdicionar: Label { id: handles::resolve(ui, root, "lblNomeAdicionar", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAdicionarAChamada não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAdicionarAChamadaComponents {
            form: instance.form,
            lytCabecalhoAdicionar: instance.lytCabecalhoAdicionar,
            btnFecharAdicionar: instance.btnFecharAdicionar,
            lblTituloAdicionar: instance.lblTituloAdicionar,
            edtFiltroAdicionar: instance.edtFiltroAdicionar,
            lytBotoesAdicionar: instance.lytBotoesAdicionar,
            btnConfirmarAdicionar: instance.btnConfirmarAdicionar,
            btnCancelarAdicionar: instance.btnCancelarAdicionar,
            lblAvisoAdicionar: instance.lblAvisoAdicionar,
            lstAdicionar: instance.lstAdicionar,
            pnlLinhaAdicionar: instance.pnlLinhaAdicionar,
            pnlContatoAdicionar: instance.pnlContatoAdicionar,
            chkContatoAdicionar: instance.chkContatoAdicionar,
            pnlInicialAdicionar: instance.pnlInicialAdicionar,
            lblInicialAdicionar: instance.lblInicialAdicionar,
            lblNomeAdicionar: instance.lblNomeAdicionar,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAdicionarAChamada aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAdicionarAChamada chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAdicionarAChamadaComponents> {
        ui.form_components(ui.find_path("frmAdicionarAChamada")?)
    }

    /// Cria o frmAdicionarAChamada (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAdicionarAChamada")
    }

    /// Cria mais um frmAdicionarAChamada dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAdicionarAChamada`, `frmAdicionarAChamada2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAdicionarAChamadaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAdicionarAChamada")?;
        let name = ui.free_name_in(parent, "frmAdicionarAChamada");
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

    /// Os componentes de uma instância do frmAdicionarAChamada (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAdicionarAChamadaComponents> {
        ui.form_components(root)
    }

    /// O frmAdicionarAChamada aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAdicionarAChamada, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAdicionarAChamada> {
        ui.form_instance(ui.find_path("frmAdicionarAChamada")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAdicionarAChamada> {
        let form = ui.find_path("frmAdicionarAChamada")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharAdicionar" => Some(self.btnFecharAdicionar),
            "btnConfirmarAdicionar" => Some(self.btnConfirmarAdicionar),
            "btnCancelarAdicionar" => Some(self.btnCancelarAdicionar),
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
            "chkContatoAdicionar" => Some(self.chkContatoAdicionar),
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
            "edtFiltroAdicionar" => Some(self.edtFiltroAdicionar),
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
            "lblTituloAdicionar" => Some(self.lblTituloAdicionar),
            "lblAvisoAdicionar" => Some(self.lblAvisoAdicionar),
            "lblInicialAdicionar" => Some(self.lblInicialAdicionar),
            "lblNomeAdicionar" => Some(self.lblNomeAdicionar),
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
            "lytCabecalhoAdicionar" => Some(self.lytCabecalhoAdicionar),
            "lytBotoesAdicionar" => Some(self.lytBotoesAdicionar),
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
            "pnlLinhaAdicionar" => Some(self.pnlLinhaAdicionar),
            "pnlContatoAdicionar" => Some(self.pnlContatoAdicionar),
            "pnlInicialAdicionar" => Some(self.pnlInicialAdicionar),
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
            "lstAdicionar" => Some(self.lstAdicionar),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

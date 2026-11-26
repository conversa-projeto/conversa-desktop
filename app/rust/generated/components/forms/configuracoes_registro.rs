
/// O form frmRegistroDoApp: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmRegistroDoApp {
    pub form: Form,
    pub lytTopoRegistro: Layout,
    pub lblExplicacaoRegistro: Label,
    pub lblDesdeRegistro: Label,
    pub lytAcoesRegistro: Layout,
    pub btnSoProblemas: Button,
    pub btnApagarRegistro: Button,
    pub btnCopiarDiagnostico: Button,
    pub btnAbrirPastaRegistro: Button,
    pub btnAtualizarRegistro: Button,
    pub lblAvisoRegistro: Label,
    pub lblUltimasRegistro: Label,
    pub pnlDivisorRegistro: Panel,
    pub lblRegistroVazio: Label,
    pub lstRegistro: VirtualList,
    pub pnlEntradaRegistro: Panel,
    pub pnlDivisorEntradaRegistro: Panel,
    pub pnlFaixaRegistro: Panel,
    pub lblEntradaRegistro: Label,
    pub data: super::configuracoes_registro::Data,
}

/// Os componentes do frmRegistroDoApp sem o estado, para o código fora dos handlers
/// (`FrmRegistroDoApp::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmRegistroDoAppComponents {
    pub form: Form,
    pub lytTopoRegistro: Layout,
    pub lblExplicacaoRegistro: Label,
    pub lblDesdeRegistro: Label,
    pub lytAcoesRegistro: Layout,
    pub btnSoProblemas: Button,
    pub btnApagarRegistro: Button,
    pub btnCopiarDiagnostico: Button,
    pub btnAbrirPastaRegistro: Button,
    pub btnAtualizarRegistro: Button,
    pub lblAvisoRegistro: Label,
    pub lblUltimasRegistro: Label,
    pub pnlDivisorRegistro: Panel,
    pub lblRegistroVazio: Label,
    pub lstRegistro: VirtualList,
    pub pnlEntradaRegistro: Panel,
    pub pnlDivisorEntradaRegistro: Panel,
    pub pnlFaixaRegistro: Panel,
    pub lblEntradaRegistro: Label,
}

/// Uma linha do `lstRegistro` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmRegistroDoAppLstRegistroRow {
    pub index: usize,
    pub pnlEntradaRegistro: Panel,
    pub pnlDivisorEntradaRegistro: Panel,
    pub pnlFaixaRegistro: Panel,
    pub lblEntradaRegistro: Label,
}

impl FrmRegistroDoAppComponents {
    /// A linha do item `index` do `lstRegistro` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstRegistro_row(&self, ui: &Ui, index: usize) -> Option<FrmRegistroDoAppLstRegistroRow> {
        Some(FrmRegistroDoAppLstRegistroRow {
            index,
            pnlEntradaRegistro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.pnlEntradaRegistro.id)? },
            pnlDivisorEntradaRegistro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.pnlDivisorEntradaRegistro.id)? },
            pnlFaixaRegistro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.pnlFaixaRegistro.id)? },
            lblEntradaRegistro: Label { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.lblEntradaRegistro.id)? },
        })
    }

    /// A linha do `lstRegistro` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstRegistro_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmRegistroDoAppLstRegistroRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstRegistro.id, component)?;
        self.lstRegistro_row(ui, index)
    }

}

impl std::ops::Deref for FrmRegistroDoApp {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmRegistroDoApp {
    /// A linha do item `index` do `lstRegistro` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstRegistro_row(&self, ui: &Ui, index: usize) -> Option<FrmRegistroDoAppLstRegistroRow> {
        Some(FrmRegistroDoAppLstRegistroRow {
            index,
            pnlEntradaRegistro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.pnlEntradaRegistro.id)? },
            pnlDivisorEntradaRegistro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.pnlDivisorEntradaRegistro.id)? },
            pnlFaixaRegistro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.pnlFaixaRegistro.id)? },
            lblEntradaRegistro: Label { id: aylis::prelude::VirtualList::part(ui, self.lstRegistro.id, index, self.lblEntradaRegistro.id)? },
        })
    }

    /// A linha do `lstRegistro` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstRegistro_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmRegistroDoAppLstRegistroRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstRegistro.id, component)?;
        self.lstRegistro_row(ui, index)
    }

    /// Monta a instância de um frmRegistroDoApp recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytTopoRegistro: Layout { id: handles::resolve(ui, root, "lytTopoRegistro", "Layout", &mut problems) },
            lblExplicacaoRegistro: Label { id: handles::resolve(ui, root, "lblExplicacaoRegistro", "Label", &mut problems) },
            lblDesdeRegistro: Label { id: handles::resolve(ui, root, "lblDesdeRegistro", "Label", &mut problems) },
            lytAcoesRegistro: Layout { id: handles::resolve(ui, root, "lytAcoesRegistro", "Layout", &mut problems) },
            btnSoProblemas: Button { id: handles::resolve(ui, root, "btnSoProblemas", "Button", &mut problems) },
            btnApagarRegistro: Button { id: handles::resolve(ui, root, "btnApagarRegistro", "Button", &mut problems) },
            btnCopiarDiagnostico: Button { id: handles::resolve(ui, root, "btnCopiarDiagnostico", "Button", &mut problems) },
            btnAbrirPastaRegistro: Button { id: handles::resolve(ui, root, "btnAbrirPastaRegistro", "Button", &mut problems) },
            btnAtualizarRegistro: Button { id: handles::resolve(ui, root, "btnAtualizarRegistro", "Button", &mut problems) },
            lblAvisoRegistro: Label { id: handles::resolve(ui, root, "lblAvisoRegistro", "Label", &mut problems) },
            lblUltimasRegistro: Label { id: handles::resolve(ui, root, "lblUltimasRegistro", "Label", &mut problems) },
            pnlDivisorRegistro: Panel { id: handles::resolve(ui, root, "pnlDivisorRegistro", "Panel", &mut problems) },
            lblRegistroVazio: Label { id: handles::resolve(ui, root, "lblRegistroVazio", "Label", &mut problems) },
            lstRegistro: VirtualList { id: handles::resolve(ui, root, "lstRegistro", "VirtualList", &mut problems) },
            pnlEntradaRegistro: Panel { id: handles::resolve(ui, root, "pnlEntradaRegistro", "Panel", &mut problems) },
            pnlDivisorEntradaRegistro: Panel { id: handles::resolve(ui, root, "pnlDivisorEntradaRegistro", "Panel", &mut problems) },
            pnlFaixaRegistro: Panel { id: handles::resolve(ui, root, "pnlFaixaRegistro", "Panel", &mut problems) },
            lblEntradaRegistro: Label { id: handles::resolve(ui, root, "lblEntradaRegistro", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmRegistroDoApp não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmRegistroDoAppComponents {
            form: instance.form,
            lytTopoRegistro: instance.lytTopoRegistro,
            lblExplicacaoRegistro: instance.lblExplicacaoRegistro,
            lblDesdeRegistro: instance.lblDesdeRegistro,
            lytAcoesRegistro: instance.lytAcoesRegistro,
            btnSoProblemas: instance.btnSoProblemas,
            btnApagarRegistro: instance.btnApagarRegistro,
            btnCopiarDiagnostico: instance.btnCopiarDiagnostico,
            btnAbrirPastaRegistro: instance.btnAbrirPastaRegistro,
            btnAtualizarRegistro: instance.btnAtualizarRegistro,
            lblAvisoRegistro: instance.lblAvisoRegistro,
            lblUltimasRegistro: instance.lblUltimasRegistro,
            pnlDivisorRegistro: instance.pnlDivisorRegistro,
            lblRegistroVazio: instance.lblRegistroVazio,
            lstRegistro: instance.lstRegistro,
            pnlEntradaRegistro: instance.pnlEntradaRegistro,
            pnlDivisorEntradaRegistro: instance.pnlDivisorEntradaRegistro,
            pnlFaixaRegistro: instance.pnlFaixaRegistro,
            lblEntradaRegistro: instance.lblEntradaRegistro,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmRegistroDoApp aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmRegistroDoApp chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmRegistroDoAppComponents> {
        ui.form_components(ui.find_path("frmRegistroDoApp")?)
    }

    /// Cria o frmRegistroDoApp (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmRegistroDoApp")
    }

    /// Cria mais um frmRegistroDoApp dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmRegistroDoApp`, `frmRegistroDoApp2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmRegistroDoAppComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmRegistroDoApp")?;
        let name = ui.free_name_in(parent, "frmRegistroDoApp");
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

    /// Os componentes de uma instância do frmRegistroDoApp (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmRegistroDoAppComponents> {
        ui.form_components(root)
    }

    /// O frmRegistroDoApp aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmRegistroDoApp, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmRegistroDoApp> {
        ui.form_instance(ui.find_path("frmRegistroDoApp")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmRegistroDoApp> {
        let form = ui.find_path("frmRegistroDoApp")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSoProblemas" => Some(self.btnSoProblemas),
            "btnApagarRegistro" => Some(self.btnApagarRegistro),
            "btnCopiarDiagnostico" => Some(self.btnCopiarDiagnostico),
            "btnAbrirPastaRegistro" => Some(self.btnAbrirPastaRegistro),
            "btnAtualizarRegistro" => Some(self.btnAtualizarRegistro),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblExplicacaoRegistro" => Some(self.lblExplicacaoRegistro),
            "lblDesdeRegistro" => Some(self.lblDesdeRegistro),
            "lblAvisoRegistro" => Some(self.lblAvisoRegistro),
            "lblUltimasRegistro" => Some(self.lblUltimasRegistro),
            "lblRegistroVazio" => Some(self.lblRegistroVazio),
            "lblEntradaRegistro" => Some(self.lblEntradaRegistro),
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
            "lytTopoRegistro" => Some(self.lytTopoRegistro),
            "lytAcoesRegistro" => Some(self.lytAcoesRegistro),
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
            "pnlDivisorRegistro" => Some(self.pnlDivisorRegistro),
            "pnlEntradaRegistro" => Some(self.pnlEntradaRegistro),
            "pnlDivisorEntradaRegistro" => Some(self.pnlDivisorEntradaRegistro),
            "pnlFaixaRegistro" => Some(self.pnlFaixaRegistro),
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
            "lstRegistro" => Some(self.lstRegistro),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

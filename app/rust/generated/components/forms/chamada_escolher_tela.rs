
/// O form frmEscolherTela: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmEscolherTela {
    pub form: Form,
    pub lytCabecalhoEscolha: Layout,
    pub btnFecharEscolha: Button,
    pub lblTituloEscolha: Label,
    pub lblDicaEscolha: Label,
    pub lytBotoesEscolha: Layout,
    pub btnCancelarEscolha: Button,
    pub chkSomDaTela: CheckBox,
    pub lblProcurandoFontes: Label,
    pub lblNenhumaFonte: Label,
    pub lstFontes: VirtualList,
    pub pnlLinhaFonte: Panel,
    pub pnlDivisorFonte: Panel,
    pub pnlFonte: Panel,
    pub icoFonte: Icon,
    pub lytTextosFonte: Layout,
    pub lblTituloFonte: Label,
    pub lblTipoFonte: Label,
    pub data: super::chamada_escolher_tela::Data,
}

/// Os componentes do frmEscolherTela sem o estado, para o código fora dos handlers
/// (`FrmEscolherTela::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmEscolherTelaComponents {
    pub form: Form,
    pub lytCabecalhoEscolha: Layout,
    pub btnFecharEscolha: Button,
    pub lblTituloEscolha: Label,
    pub lblDicaEscolha: Label,
    pub lytBotoesEscolha: Layout,
    pub btnCancelarEscolha: Button,
    pub chkSomDaTela: CheckBox,
    pub lblProcurandoFontes: Label,
    pub lblNenhumaFonte: Label,
    pub lstFontes: VirtualList,
    pub pnlLinhaFonte: Panel,
    pub pnlDivisorFonte: Panel,
    pub pnlFonte: Panel,
    pub icoFonte: Icon,
    pub lytTextosFonte: Layout,
    pub lblTituloFonte: Label,
    pub lblTipoFonte: Label,
}

/// Uma linha do `lstFontes` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmEscolherTelaLstFontesRow {
    pub index: usize,
    pub pnlLinhaFonte: Panel,
    pub pnlDivisorFonte: Panel,
    pub pnlFonte: Panel,
    pub icoFonte: Icon,
    pub lytTextosFonte: Layout,
    pub lblTituloFonte: Label,
    pub lblTipoFonte: Label,
}

impl FrmEscolherTelaComponents {
    /// A linha do item `index` do `lstFontes` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstFontes_row(&self, ui: &Ui, index: usize) -> Option<FrmEscolherTelaLstFontesRow> {
        Some(FrmEscolherTelaLstFontesRow {
            index,
            pnlLinhaFonte: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.pnlLinhaFonte.id)? },
            pnlDivisorFonte: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.pnlDivisorFonte.id)? },
            pnlFonte: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.pnlFonte.id)? },
            icoFonte: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.icoFonte.id)? },
            lytTextosFonte: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.lytTextosFonte.id)? },
            lblTituloFonte: Label { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.lblTituloFonte.id)? },
            lblTipoFonte: Label { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.lblTipoFonte.id)? },
        })
    }

    /// A linha do `lstFontes` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstFontes_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmEscolherTelaLstFontesRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstFontes.id, component)?;
        self.lstFontes_row(ui, index)
    }

}

impl std::ops::Deref for FrmEscolherTela {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmEscolherTela {
    /// A linha do item `index` do `lstFontes` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstFontes_row(&self, ui: &Ui, index: usize) -> Option<FrmEscolherTelaLstFontesRow> {
        Some(FrmEscolherTelaLstFontesRow {
            index,
            pnlLinhaFonte: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.pnlLinhaFonte.id)? },
            pnlDivisorFonte: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.pnlDivisorFonte.id)? },
            pnlFonte: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.pnlFonte.id)? },
            icoFonte: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.icoFonte.id)? },
            lytTextosFonte: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.lytTextosFonte.id)? },
            lblTituloFonte: Label { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.lblTituloFonte.id)? },
            lblTipoFonte: Label { id: aylis::prelude::VirtualList::part(ui, self.lstFontes.id, index, self.lblTipoFonte.id)? },
        })
    }

    /// A linha do `lstFontes` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstFontes_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmEscolherTelaLstFontesRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstFontes.id, component)?;
        self.lstFontes_row(ui, index)
    }

    /// Monta a instância de um frmEscolherTela recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoEscolha: Layout { id: handles::resolve(ui, root, "lytCabecalhoEscolha", "Layout", &mut problems) },
            btnFecharEscolha: Button { id: handles::resolve(ui, root, "btnFecharEscolha", "Button", &mut problems) },
            lblTituloEscolha: Label { id: handles::resolve(ui, root, "lblTituloEscolha", "Label", &mut problems) },
            lblDicaEscolha: Label { id: handles::resolve(ui, root, "lblDicaEscolha", "Label", &mut problems) },
            lytBotoesEscolha: Layout { id: handles::resolve(ui, root, "lytBotoesEscolha", "Layout", &mut problems) },
            btnCancelarEscolha: Button { id: handles::resolve(ui, root, "btnCancelarEscolha", "Button", &mut problems) },
            chkSomDaTela: CheckBox { id: handles::resolve(ui, root, "chkSomDaTela", "CheckBox", &mut problems) },
            lblProcurandoFontes: Label { id: handles::resolve(ui, root, "lblProcurandoFontes", "Label", &mut problems) },
            lblNenhumaFonte: Label { id: handles::resolve(ui, root, "lblNenhumaFonte", "Label", &mut problems) },
            lstFontes: VirtualList { id: handles::resolve(ui, root, "lstFontes", "VirtualList", &mut problems) },
            pnlLinhaFonte: Panel { id: handles::resolve(ui, root, "pnlLinhaFonte", "Panel", &mut problems) },
            pnlDivisorFonte: Panel { id: handles::resolve(ui, root, "pnlDivisorFonte", "Panel", &mut problems) },
            pnlFonte: Panel { id: handles::resolve(ui, root, "pnlFonte", "Panel", &mut problems) },
            icoFonte: Icon { id: handles::resolve(ui, root, "icoFonte", "Icon", &mut problems) },
            lytTextosFonte: Layout { id: handles::resolve(ui, root, "lytTextosFonte", "Layout", &mut problems) },
            lblTituloFonte: Label { id: handles::resolve(ui, root, "lblTituloFonte", "Label", &mut problems) },
            lblTipoFonte: Label { id: handles::resolve(ui, root, "lblTipoFonte", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmEscolherTela não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmEscolherTelaComponents {
            form: instance.form,
            lytCabecalhoEscolha: instance.lytCabecalhoEscolha,
            btnFecharEscolha: instance.btnFecharEscolha,
            lblTituloEscolha: instance.lblTituloEscolha,
            lblDicaEscolha: instance.lblDicaEscolha,
            lytBotoesEscolha: instance.lytBotoesEscolha,
            btnCancelarEscolha: instance.btnCancelarEscolha,
            chkSomDaTela: instance.chkSomDaTela,
            lblProcurandoFontes: instance.lblProcurandoFontes,
            lblNenhumaFonte: instance.lblNenhumaFonte,
            lstFontes: instance.lstFontes,
            pnlLinhaFonte: instance.pnlLinhaFonte,
            pnlDivisorFonte: instance.pnlDivisorFonte,
            pnlFonte: instance.pnlFonte,
            icoFonte: instance.icoFonte,
            lytTextosFonte: instance.lytTextosFonte,
            lblTituloFonte: instance.lblTituloFonte,
            lblTipoFonte: instance.lblTipoFonte,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmEscolherTela aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmEscolherTela chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmEscolherTelaComponents> {
        ui.form_components(ui.find_path("frmEscolherTela")?)
    }

    /// Cria o frmEscolherTela (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmEscolherTela")
    }

    /// Cria mais um frmEscolherTela dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmEscolherTela`, `frmEscolherTela2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmEscolherTelaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmEscolherTela")?;
        let name = ui.free_name_in(parent, "frmEscolherTela");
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

    /// Os componentes de uma instância do frmEscolherTela (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmEscolherTelaComponents> {
        ui.form_components(root)
    }

    /// O frmEscolherTela aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmEscolherTela, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmEscolherTela> {
        ui.form_instance(ui.find_path("frmEscolherTela")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmEscolherTela> {
        let form = ui.find_path("frmEscolherTela")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharEscolha" => Some(self.btnFecharEscolha),
            "btnCancelarEscolha" => Some(self.btnCancelarEscolha),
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
            "chkSomDaTela" => Some(self.chkSomDaTela),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoFonte" => Some(self.icoFonte),
            _ => None,
        }
    }

    /// O Icon que disparou o evento (`None` se o `sender` não é um Icon deste form).
    pub fn sender_as_icon(&self, ui: &Ui, sender: ComponentId) -> Option<Icon> {
        self.find_icon(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloEscolha" => Some(self.lblTituloEscolha),
            "lblDicaEscolha" => Some(self.lblDicaEscolha),
            "lblProcurandoFontes" => Some(self.lblProcurandoFontes),
            "lblNenhumaFonte" => Some(self.lblNenhumaFonte),
            "lblTituloFonte" => Some(self.lblTituloFonte),
            "lblTipoFonte" => Some(self.lblTipoFonte),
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
            "lytCabecalhoEscolha" => Some(self.lytCabecalhoEscolha),
            "lytBotoesEscolha" => Some(self.lytBotoesEscolha),
            "lytTextosFonte" => Some(self.lytTextosFonte),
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
            "pnlLinhaFonte" => Some(self.pnlLinhaFonte),
            "pnlDivisorFonte" => Some(self.pnlDivisorFonte),
            "pnlFonte" => Some(self.pnlFonte),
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
            "lstFontes" => Some(self.lstFontes),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

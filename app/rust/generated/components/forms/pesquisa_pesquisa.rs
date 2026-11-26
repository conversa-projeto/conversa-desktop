
/// O form frmPesquisa: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPesquisa {
    pub form: Form,
    pub lytBuscaTodos: Layout,
    pub btnCancelarPesquisa: Button,
    pub edtPesquisaTodos: Edit,
    pub pnlEstadoPesquisa: Panel,
    pub lstResultados: VirtualList,
    pub pnlLinhaResultado: Panel,
    pub pnlDivisorResultado: Panel,
    pub pnlGrupoResultado: Panel,
    pub lblTituloGrupo: Label,
    pub bdgQuantasNoGrupo: Badge,
    pub pnlResultado: Panel,
    pub lytCabecalhoResultado: Layout,
    pub lblQuandoResultado: Label,
    pub lblRemetenteResultado: Label,
    pub lblTrechoResultado: Label,
    pub data: super::pesquisa_pesquisa::Data,
}

/// Os componentes do frmPesquisa sem o estado, para o código fora dos handlers
/// (`FrmPesquisa::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPesquisaComponents {
    pub form: Form,
    pub lytBuscaTodos: Layout,
    pub btnCancelarPesquisa: Button,
    pub edtPesquisaTodos: Edit,
    pub pnlEstadoPesquisa: Panel,
    pub lstResultados: VirtualList,
    pub pnlLinhaResultado: Panel,
    pub pnlDivisorResultado: Panel,
    pub pnlGrupoResultado: Panel,
    pub lblTituloGrupo: Label,
    pub bdgQuantasNoGrupo: Badge,
    pub pnlResultado: Panel,
    pub lytCabecalhoResultado: Layout,
    pub lblQuandoResultado: Label,
    pub lblRemetenteResultado: Label,
    pub lblTrechoResultado: Label,
}

/// Uma linha do `lstResultados` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmPesquisaLstResultadosRow {
    pub index: usize,
    pub pnlLinhaResultado: Panel,
    pub pnlDivisorResultado: Panel,
    pub pnlGrupoResultado: Panel,
    pub lblTituloGrupo: Label,
    pub bdgQuantasNoGrupo: Badge,
    pub pnlResultado: Panel,
    pub lytCabecalhoResultado: Layout,
    pub lblQuandoResultado: Label,
    pub lblRemetenteResultado: Label,
    pub lblTrechoResultado: Label,
}

impl FrmPesquisaComponents {
    /// A linha do item `index` do `lstResultados` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstResultados_row(&self, ui: &Ui, index: usize) -> Option<FrmPesquisaLstResultadosRow> {
        Some(FrmPesquisaLstResultadosRow {
            index,
            pnlLinhaResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlLinhaResultado.id)? },
            pnlDivisorResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlDivisorResultado.id)? },
            pnlGrupoResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlGrupoResultado.id)? },
            lblTituloGrupo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblTituloGrupo.id)? },
            bdgQuantasNoGrupo: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.bdgQuantasNoGrupo.id)? },
            pnlResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlResultado.id)? },
            lytCabecalhoResultado: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lytCabecalhoResultado.id)? },
            lblQuandoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblQuandoResultado.id)? },
            lblRemetenteResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblRemetenteResultado.id)? },
            lblTrechoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblTrechoResultado.id)? },
        })
    }

    /// A linha do `lstResultados` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstResultados_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPesquisaLstResultadosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstResultados.id, component)?;
        self.lstResultados_row(ui, index)
    }

}

impl std::ops::Deref for FrmPesquisa {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPesquisa {
    /// A linha do item `index` do `lstResultados` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstResultados_row(&self, ui: &Ui, index: usize) -> Option<FrmPesquisaLstResultadosRow> {
        Some(FrmPesquisaLstResultadosRow {
            index,
            pnlLinhaResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlLinhaResultado.id)? },
            pnlDivisorResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlDivisorResultado.id)? },
            pnlGrupoResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlGrupoResultado.id)? },
            lblTituloGrupo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblTituloGrupo.id)? },
            bdgQuantasNoGrupo: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.bdgQuantasNoGrupo.id)? },
            pnlResultado: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.pnlResultado.id)? },
            lytCabecalhoResultado: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lytCabecalhoResultado.id)? },
            lblQuandoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblQuandoResultado.id)? },
            lblRemetenteResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblRemetenteResultado.id)? },
            lblTrechoResultado: Label { id: aylis::prelude::VirtualList::part(ui, self.lstResultados.id, index, self.lblTrechoResultado.id)? },
        })
    }

    /// A linha do `lstResultados` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstResultados_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPesquisaLstResultadosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstResultados.id, component)?;
        self.lstResultados_row(ui, index)
    }

    /// Monta a instância de um frmPesquisa recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytBuscaTodos: Layout { id: handles::resolve(ui, root, "lytBuscaTodos", "Layout", &mut problems) },
            btnCancelarPesquisa: Button { id: handles::resolve(ui, root, "btnCancelarPesquisa", "Button", &mut problems) },
            edtPesquisaTodos: Edit { id: handles::resolve(ui, root, "edtPesquisaTodos", "Edit", &mut problems) },
            pnlEstadoPesquisa: Panel { id: handles::resolve(ui, root, "pnlEstadoPesquisa", "Panel", &mut problems) },
            lstResultados: VirtualList { id: handles::resolve(ui, root, "lstResultados", "VirtualList", &mut problems) },
            pnlLinhaResultado: Panel { id: handles::resolve(ui, root, "pnlLinhaResultado", "Panel", &mut problems) },
            pnlDivisorResultado: Panel { id: handles::resolve(ui, root, "pnlDivisorResultado", "Panel", &mut problems) },
            pnlGrupoResultado: Panel { id: handles::resolve(ui, root, "pnlGrupoResultado", "Panel", &mut problems) },
            lblTituloGrupo: Label { id: handles::resolve(ui, root, "lblTituloGrupo", "Label", &mut problems) },
            bdgQuantasNoGrupo: Badge { id: handles::resolve(ui, root, "bdgQuantasNoGrupo", "Badge", &mut problems) },
            pnlResultado: Panel { id: handles::resolve(ui, root, "pnlResultado", "Panel", &mut problems) },
            lytCabecalhoResultado: Layout { id: handles::resolve(ui, root, "lytCabecalhoResultado", "Layout", &mut problems) },
            lblQuandoResultado: Label { id: handles::resolve(ui, root, "lblQuandoResultado", "Label", &mut problems) },
            lblRemetenteResultado: Label { id: handles::resolve(ui, root, "lblRemetenteResultado", "Label", &mut problems) },
            lblTrechoResultado: Label { id: handles::resolve(ui, root, "lblTrechoResultado", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPesquisa não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPesquisaComponents {
            form: instance.form,
            lytBuscaTodos: instance.lytBuscaTodos,
            btnCancelarPesquisa: instance.btnCancelarPesquisa,
            edtPesquisaTodos: instance.edtPesquisaTodos,
            pnlEstadoPesquisa: instance.pnlEstadoPesquisa,
            lstResultados: instance.lstResultados,
            pnlLinhaResultado: instance.pnlLinhaResultado,
            pnlDivisorResultado: instance.pnlDivisorResultado,
            pnlGrupoResultado: instance.pnlGrupoResultado,
            lblTituloGrupo: instance.lblTituloGrupo,
            bdgQuantasNoGrupo: instance.bdgQuantasNoGrupo,
            pnlResultado: instance.pnlResultado,
            lytCabecalhoResultado: instance.lytCabecalhoResultado,
            lblQuandoResultado: instance.lblQuandoResultado,
            lblRemetenteResultado: instance.lblRemetenteResultado,
            lblTrechoResultado: instance.lblTrechoResultado,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPesquisa aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPesquisa chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPesquisaComponents> {
        ui.form_components(ui.find_path("frmPesquisa")?)
    }

    /// Cria o frmPesquisa (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPesquisa")
    }

    /// Cria mais um frmPesquisa dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPesquisa`, `frmPesquisa2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPesquisaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPesquisa")?;
        let name = ui.free_name_in(parent, "frmPesquisa");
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

    /// Os componentes de uma instância do frmPesquisa (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPesquisaComponents> {
        ui.form_components(root)
    }

    /// O frmPesquisa aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPesquisa, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPesquisa> {
        ui.form_instance(ui.find_path("frmPesquisa")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPesquisa> {
        let form = ui.find_path("frmPesquisa")?;
        ui.form_instance_mut(form)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgQuantasNoGrupo" => Some(self.bdgQuantasNoGrupo),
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
            "btnCancelarPesquisa" => Some(self.btnCancelarPesquisa),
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
            "edtPesquisaTodos" => Some(self.edtPesquisaTodos),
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
            "lblTituloGrupo" => Some(self.lblTituloGrupo),
            "lblQuandoResultado" => Some(self.lblQuandoResultado),
            "lblRemetenteResultado" => Some(self.lblRemetenteResultado),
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
            "lytBuscaTodos" => Some(self.lytBuscaTodos),
            "lytCabecalhoResultado" => Some(self.lytCabecalhoResultado),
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
            "pnlEstadoPesquisa" => Some(self.pnlEstadoPesquisa),
            "pnlLinhaResultado" => Some(self.pnlLinhaResultado),
            "pnlDivisorResultado" => Some(self.pnlDivisorResultado),
            "pnlGrupoResultado" => Some(self.pnlGrupoResultado),
            "pnlResultado" => Some(self.pnlResultado),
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
            "lstResultados" => Some(self.lstResultados),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

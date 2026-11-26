
/// O form frmEncaminhar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmEncaminhar {
    pub form: Form,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub lytTitulos: Layout,
    pub lblTitulo: Label,
    pub lblSubtitulo: Label,
    pub pnlMensagemSelecionada: Panel,
    pub lblMensagemSelecionada: Label,
    pub lblResumoSelecionada: Label,
    pub lblBuscarDestino: Label,
    pub edtBuscaDestino: Edit,
    pub pnlDestinos: Panel,
    pub lblNenhumDestino: Label,
    pub lstDestinos: VirtualList,
    pub pnlLinhaDestino: Panel,
    pub pnlDivisorDestino: Panel,
    pub pnlDestino: Panel,
    pub pnlEtiquetaDestino: Panel,
    pub lblEtiquetaDestino: Label,
    pub lytTextosDestino: Layout,
    pub lblTituloDestino: Label,
    pub lblDescricaoDestino: Label,
    pub data: super::chat_encaminhar::Data,
}

/// Os componentes do frmEncaminhar sem o estado, para o código fora dos handlers
/// (`FrmEncaminhar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmEncaminharComponents {
    pub form: Form,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub lytTitulos: Layout,
    pub lblTitulo: Label,
    pub lblSubtitulo: Label,
    pub pnlMensagemSelecionada: Panel,
    pub lblMensagemSelecionada: Label,
    pub lblResumoSelecionada: Label,
    pub lblBuscarDestino: Label,
    pub edtBuscaDestino: Edit,
    pub pnlDestinos: Panel,
    pub lblNenhumDestino: Label,
    pub lstDestinos: VirtualList,
    pub pnlLinhaDestino: Panel,
    pub pnlDivisorDestino: Panel,
    pub pnlDestino: Panel,
    pub pnlEtiquetaDestino: Panel,
    pub lblEtiquetaDestino: Label,
    pub lytTextosDestino: Layout,
    pub lblTituloDestino: Label,
    pub lblDescricaoDestino: Label,
}

/// Uma linha do `lstDestinos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmEncaminharLstDestinosRow {
    pub index: usize,
    pub pnlLinhaDestino: Panel,
    pub pnlDivisorDestino: Panel,
    pub pnlDestino: Panel,
    pub pnlEtiquetaDestino: Panel,
    pub lblEtiquetaDestino: Label,
    pub lytTextosDestino: Layout,
    pub lblTituloDestino: Label,
    pub lblDescricaoDestino: Label,
}

impl FrmEncaminharComponents {
    /// A linha do item `index` do `lstDestinos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstDestinos_row(&self, ui: &Ui, index: usize) -> Option<FrmEncaminharLstDestinosRow> {
        Some(FrmEncaminharLstDestinosRow {
            index,
            pnlLinhaDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlLinhaDestino.id)? },
            pnlDivisorDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlDivisorDestino.id)? },
            pnlDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlDestino.id)? },
            pnlEtiquetaDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlEtiquetaDestino.id)? },
            lblEtiquetaDestino: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lblEtiquetaDestino.id)? },
            lytTextosDestino: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lytTextosDestino.id)? },
            lblTituloDestino: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lblTituloDestino.id)? },
            lblDescricaoDestino: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lblDescricaoDestino.id)? },
        })
    }

    /// A linha do `lstDestinos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstDestinos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmEncaminharLstDestinosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstDestinos.id, component)?;
        self.lstDestinos_row(ui, index)
    }

}

impl std::ops::Deref for FrmEncaminhar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmEncaminhar {
    /// A linha do item `index` do `lstDestinos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstDestinos_row(&self, ui: &Ui, index: usize) -> Option<FrmEncaminharLstDestinosRow> {
        Some(FrmEncaminharLstDestinosRow {
            index,
            pnlLinhaDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlLinhaDestino.id)? },
            pnlDivisorDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlDivisorDestino.id)? },
            pnlDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlDestino.id)? },
            pnlEtiquetaDestino: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.pnlEtiquetaDestino.id)? },
            lblEtiquetaDestino: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lblEtiquetaDestino.id)? },
            lytTextosDestino: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lytTextosDestino.id)? },
            lblTituloDestino: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lblTituloDestino.id)? },
            lblDescricaoDestino: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDestinos.id, index, self.lblDescricaoDestino.id)? },
        })
    }

    /// A linha do `lstDestinos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstDestinos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmEncaminharLstDestinosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstDestinos.id, component)?;
        self.lstDestinos_row(ui, index)
    }

    /// Monta a instância de um frmEncaminhar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalho: Layout { id: handles::resolve(ui, root, "lytCabecalho", "Layout", &mut problems) },
            btnFechar: Button { id: handles::resolve(ui, root, "btnFechar", "Button", &mut problems) },
            lytTitulos: Layout { id: handles::resolve(ui, root, "lytTitulos", "Layout", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblSubtitulo: Label { id: handles::resolve(ui, root, "lblSubtitulo", "Label", &mut problems) },
            pnlMensagemSelecionada: Panel { id: handles::resolve(ui, root, "pnlMensagemSelecionada", "Panel", &mut problems) },
            lblMensagemSelecionada: Label { id: handles::resolve(ui, root, "lblMensagemSelecionada", "Label", &mut problems) },
            lblResumoSelecionada: Label { id: handles::resolve(ui, root, "lblResumoSelecionada", "Label", &mut problems) },
            lblBuscarDestino: Label { id: handles::resolve(ui, root, "lblBuscarDestino", "Label", &mut problems) },
            edtBuscaDestino: Edit { id: handles::resolve(ui, root, "edtBuscaDestino", "Edit", &mut problems) },
            pnlDestinos: Panel { id: handles::resolve(ui, root, "pnlDestinos", "Panel", &mut problems) },
            lblNenhumDestino: Label { id: handles::resolve(ui, root, "lblNenhumDestino", "Label", &mut problems) },
            lstDestinos: VirtualList { id: handles::resolve(ui, root, "lstDestinos", "VirtualList", &mut problems) },
            pnlLinhaDestino: Panel { id: handles::resolve(ui, root, "pnlLinhaDestino", "Panel", &mut problems) },
            pnlDivisorDestino: Panel { id: handles::resolve(ui, root, "pnlDivisorDestino", "Panel", &mut problems) },
            pnlDestino: Panel { id: handles::resolve(ui, root, "pnlDestino", "Panel", &mut problems) },
            pnlEtiquetaDestino: Panel { id: handles::resolve(ui, root, "pnlEtiquetaDestino", "Panel", &mut problems) },
            lblEtiquetaDestino: Label { id: handles::resolve(ui, root, "lblEtiquetaDestino", "Label", &mut problems) },
            lytTextosDestino: Layout { id: handles::resolve(ui, root, "lytTextosDestino", "Layout", &mut problems) },
            lblTituloDestino: Label { id: handles::resolve(ui, root, "lblTituloDestino", "Label", &mut problems) },
            lblDescricaoDestino: Label { id: handles::resolve(ui, root, "lblDescricaoDestino", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmEncaminhar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmEncaminharComponents {
            form: instance.form,
            lytCabecalho: instance.lytCabecalho,
            btnFechar: instance.btnFechar,
            lytTitulos: instance.lytTitulos,
            lblTitulo: instance.lblTitulo,
            lblSubtitulo: instance.lblSubtitulo,
            pnlMensagemSelecionada: instance.pnlMensagemSelecionada,
            lblMensagemSelecionada: instance.lblMensagemSelecionada,
            lblResumoSelecionada: instance.lblResumoSelecionada,
            lblBuscarDestino: instance.lblBuscarDestino,
            edtBuscaDestino: instance.edtBuscaDestino,
            pnlDestinos: instance.pnlDestinos,
            lblNenhumDestino: instance.lblNenhumDestino,
            lstDestinos: instance.lstDestinos,
            pnlLinhaDestino: instance.pnlLinhaDestino,
            pnlDivisorDestino: instance.pnlDivisorDestino,
            pnlDestino: instance.pnlDestino,
            pnlEtiquetaDestino: instance.pnlEtiquetaDestino,
            lblEtiquetaDestino: instance.lblEtiquetaDestino,
            lytTextosDestino: instance.lytTextosDestino,
            lblTituloDestino: instance.lblTituloDestino,
            lblDescricaoDestino: instance.lblDescricaoDestino,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmEncaminhar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmEncaminhar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmEncaminharComponents> {
        ui.form_components(ui.find_path("frmEncaminhar")?)
    }

    /// Cria o frmEncaminhar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmEncaminhar")
    }

    /// Cria mais um frmEncaminhar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmEncaminhar`, `frmEncaminhar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmEncaminharComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmEncaminhar")?;
        let name = ui.free_name_in(parent, "frmEncaminhar");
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

    /// Os componentes de uma instância do frmEncaminhar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmEncaminharComponents> {
        ui.form_components(root)
    }

    /// O frmEncaminhar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmEncaminhar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmEncaminhar> {
        ui.form_instance(ui.find_path("frmEncaminhar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmEncaminhar> {
        let form = ui.find_path("frmEncaminhar")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFechar" => Some(self.btnFechar),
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
            "edtBuscaDestino" => Some(self.edtBuscaDestino),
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
            "lblTitulo" => Some(self.lblTitulo),
            "lblSubtitulo" => Some(self.lblSubtitulo),
            "lblMensagemSelecionada" => Some(self.lblMensagemSelecionada),
            "lblResumoSelecionada" => Some(self.lblResumoSelecionada),
            "lblBuscarDestino" => Some(self.lblBuscarDestino),
            "lblNenhumDestino" => Some(self.lblNenhumDestino),
            "lblEtiquetaDestino" => Some(self.lblEtiquetaDestino),
            "lblTituloDestino" => Some(self.lblTituloDestino),
            "lblDescricaoDestino" => Some(self.lblDescricaoDestino),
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
            "lytCabecalho" => Some(self.lytCabecalho),
            "lytTitulos" => Some(self.lytTitulos),
            "lytTextosDestino" => Some(self.lytTextosDestino),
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
            "pnlMensagemSelecionada" => Some(self.pnlMensagemSelecionada),
            "pnlDestinos" => Some(self.pnlDestinos),
            "pnlLinhaDestino" => Some(self.pnlLinhaDestino),
            "pnlDivisorDestino" => Some(self.pnlDivisorDestino),
            "pnlDestino" => Some(self.pnlDestino),
            "pnlEtiquetaDestino" => Some(self.pnlEtiquetaDestino),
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
            "lstDestinos" => Some(self.lstDestinos),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

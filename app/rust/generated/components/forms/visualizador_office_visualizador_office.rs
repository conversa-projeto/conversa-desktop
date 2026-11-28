
/// O form frmVisualizadorOffice: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmVisualizadorOffice {
    pub form: Form,
    pub pnlTopoOffice: Panel,
    pub btnFecharOffice: Button,
    pub btnAbrirOffice: Button,
    pub btnBaixarOffice: Button,
    pub lblNomeOffice: Label,
    pub docOffice: DocViewer,
    pub sbxSlidesOffice: ScrollBox,
    pub lytEstadoOffice: Layout,
    pub pnlEstadoOffice: Panel,
    pub lblEstadoOffice: Label,
    pub data: super::visualizador_office_visualizador_office::Data,
}

/// Os componentes do frmVisualizadorOffice sem o estado, para o código fora dos handlers
/// (`FrmVisualizadorOffice::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmVisualizadorOfficeComponents {
    pub form: Form,
    pub pnlTopoOffice: Panel,
    pub btnFecharOffice: Button,
    pub btnAbrirOffice: Button,
    pub btnBaixarOffice: Button,
    pub lblNomeOffice: Label,
    pub docOffice: DocViewer,
    pub sbxSlidesOffice: ScrollBox,
    pub lytEstadoOffice: Layout,
    pub pnlEstadoOffice: Panel,
    pub lblEstadoOffice: Label,
}

impl std::ops::Deref for FrmVisualizadorOffice {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmVisualizadorOffice {
    /// Monta a instância de um frmVisualizadorOffice recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopoOffice: Panel { id: handles::resolve(ui, root, "pnlTopoOffice", "Panel", &mut problems) },
            btnFecharOffice: Button { id: handles::resolve(ui, root, "btnFecharOffice", "Button", &mut problems) },
            btnAbrirOffice: Button { id: handles::resolve(ui, root, "btnAbrirOffice", "Button", &mut problems) },
            btnBaixarOffice: Button { id: handles::resolve(ui, root, "btnBaixarOffice", "Button", &mut problems) },
            lblNomeOffice: Label { id: handles::resolve(ui, root, "lblNomeOffice", "Label", &mut problems) },
            docOffice: DocViewer { id: handles::resolve(ui, root, "docOffice", "DocViewer", &mut problems) },
            sbxSlidesOffice: ScrollBox { id: handles::resolve(ui, root, "sbxSlidesOffice", "ScrollBox", &mut problems) },
            lytEstadoOffice: Layout { id: handles::resolve(ui, root, "lytEstadoOffice", "Layout", &mut problems) },
            pnlEstadoOffice: Panel { id: handles::resolve(ui, root, "pnlEstadoOffice", "Panel", &mut problems) },
            lblEstadoOffice: Label { id: handles::resolve(ui, root, "lblEstadoOffice", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmVisualizadorOffice não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmVisualizadorOfficeComponents {
            form: instance.form,
            pnlTopoOffice: instance.pnlTopoOffice,
            btnFecharOffice: instance.btnFecharOffice,
            btnAbrirOffice: instance.btnAbrirOffice,
            btnBaixarOffice: instance.btnBaixarOffice,
            lblNomeOffice: instance.lblNomeOffice,
            docOffice: instance.docOffice,
            sbxSlidesOffice: instance.sbxSlidesOffice,
            lytEstadoOffice: instance.lytEstadoOffice,
            pnlEstadoOffice: instance.pnlEstadoOffice,
            lblEstadoOffice: instance.lblEstadoOffice,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmVisualizadorOffice aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmVisualizadorOffice chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmVisualizadorOfficeComponents> {
        ui.form_components(ui.find_path("frmVisualizadorOffice")?)
    }

    /// Cria o frmVisualizadorOffice (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmVisualizadorOffice")
    }

    /// Cria mais um frmVisualizadorOffice dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmVisualizadorOffice`, `frmVisualizadorOffice2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmVisualizadorOfficeComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmVisualizadorOffice")?;
        let name = ui.free_name_in(parent, "frmVisualizadorOffice");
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

    /// Os componentes de uma instância do frmVisualizadorOffice (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmVisualizadorOfficeComponents> {
        ui.form_components(root)
    }

    /// O frmVisualizadorOffice aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmVisualizadorOffice, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmVisualizadorOffice> {
        ui.form_instance(ui.find_path("frmVisualizadorOffice")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmVisualizadorOffice> {
        let form = ui.find_path("frmVisualizadorOffice")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharOffice" => Some(self.btnFecharOffice),
            "btnAbrirOffice" => Some(self.btnAbrirOffice),
            "btnBaixarOffice" => Some(self.btnBaixarOffice),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O DocViewer deste form com o nome (`None` se não há um DocViewer com ele).
    pub fn find_doc_viewer(&self, name: &str) -> Option<DocViewer> {
        match name {
            "docOffice" => Some(self.docOffice),
            _ => None,
        }
    }

    /// O DocViewer que disparou o evento (`None` se o `sender` não é um DocViewer deste form).
    pub fn sender_as_doc_viewer(&self, ui: &Ui, sender: ComponentId) -> Option<DocViewer> {
        self.find_doc_viewer(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblNomeOffice" => Some(self.lblNomeOffice),
            "lblEstadoOffice" => Some(self.lblEstadoOffice),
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
            "lytEstadoOffice" => Some(self.lytEstadoOffice),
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
            "pnlTopoOffice" => Some(self.pnlTopoOffice),
            "pnlEstadoOffice" => Some(self.pnlEstadoOffice),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbxSlidesOffice" => Some(self.sbxSlidesOffice),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}

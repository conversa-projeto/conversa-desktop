
/// O form frmVisualizadorPdf: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmVisualizadorPdf {
    pub form: Form,
    pub pnlTopoPdf: Panel,
    pub btnFecharPdf: Button,
    pub btnAbrirPdf: Button,
    pub btnBaixarPdf: Button,
    pub btnAumentarPdf: Button,
    pub btnZoomPdf: Button,
    pub btnDiminuirPdf: Button,
    pub lblPaginasPdf: Label,
    pub lblNomePdf: Label,
    pub docPdf: DocViewer,
    pub lytEstadoPdf: Layout,
    pub pnlEstadoPdf: Panel,
    pub lblEstadoPdf: Label,
    pub tmrPdf: Timer,
    pub data: super::visualizador_pdf_visualizador_pdf::Data,
}

/// Os componentes do frmVisualizadorPdf sem o estado, para o código fora dos handlers
/// (`FrmVisualizadorPdf::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmVisualizadorPdfComponents {
    pub form: Form,
    pub pnlTopoPdf: Panel,
    pub btnFecharPdf: Button,
    pub btnAbrirPdf: Button,
    pub btnBaixarPdf: Button,
    pub btnAumentarPdf: Button,
    pub btnZoomPdf: Button,
    pub btnDiminuirPdf: Button,
    pub lblPaginasPdf: Label,
    pub lblNomePdf: Label,
    pub docPdf: DocViewer,
    pub lytEstadoPdf: Layout,
    pub pnlEstadoPdf: Panel,
    pub lblEstadoPdf: Label,
    pub tmrPdf: Timer,
}

impl std::ops::Deref for FrmVisualizadorPdf {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmVisualizadorPdf {
    /// Monta a instância de um frmVisualizadorPdf recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopoPdf: Panel { id: handles::resolve(ui, root, "pnlTopoPdf", "Panel", &mut problems) },
            btnFecharPdf: Button { id: handles::resolve(ui, root, "btnFecharPdf", "Button", &mut problems) },
            btnAbrirPdf: Button { id: handles::resolve(ui, root, "btnAbrirPdf", "Button", &mut problems) },
            btnBaixarPdf: Button { id: handles::resolve(ui, root, "btnBaixarPdf", "Button", &mut problems) },
            btnAumentarPdf: Button { id: handles::resolve(ui, root, "btnAumentarPdf", "Button", &mut problems) },
            btnZoomPdf: Button { id: handles::resolve(ui, root, "btnZoomPdf", "Button", &mut problems) },
            btnDiminuirPdf: Button { id: handles::resolve(ui, root, "btnDiminuirPdf", "Button", &mut problems) },
            lblPaginasPdf: Label { id: handles::resolve(ui, root, "lblPaginasPdf", "Label", &mut problems) },
            lblNomePdf: Label { id: handles::resolve(ui, root, "lblNomePdf", "Label", &mut problems) },
            docPdf: DocViewer { id: handles::resolve(ui, root, "docPdf", "DocViewer", &mut problems) },
            lytEstadoPdf: Layout { id: handles::resolve(ui, root, "lytEstadoPdf", "Layout", &mut problems) },
            pnlEstadoPdf: Panel { id: handles::resolve(ui, root, "pnlEstadoPdf", "Panel", &mut problems) },
            lblEstadoPdf: Label { id: handles::resolve(ui, root, "lblEstadoPdf", "Label", &mut problems) },
            tmrPdf: Timer { id: handles::resolve(ui, root, "tmrPdf", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmVisualizadorPdf não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmVisualizadorPdfComponents {
            form: instance.form,
            pnlTopoPdf: instance.pnlTopoPdf,
            btnFecharPdf: instance.btnFecharPdf,
            btnAbrirPdf: instance.btnAbrirPdf,
            btnBaixarPdf: instance.btnBaixarPdf,
            btnAumentarPdf: instance.btnAumentarPdf,
            btnZoomPdf: instance.btnZoomPdf,
            btnDiminuirPdf: instance.btnDiminuirPdf,
            lblPaginasPdf: instance.lblPaginasPdf,
            lblNomePdf: instance.lblNomePdf,
            docPdf: instance.docPdf,
            lytEstadoPdf: instance.lytEstadoPdf,
            pnlEstadoPdf: instance.pnlEstadoPdf,
            lblEstadoPdf: instance.lblEstadoPdf,
            tmrPdf: instance.tmrPdf,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmVisualizadorPdf aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmVisualizadorPdf chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmVisualizadorPdfComponents> {
        ui.form_components(ui.find_path("frmVisualizadorPdf")?)
    }

    /// Cria o frmVisualizadorPdf (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmVisualizadorPdf")
    }

    /// Cria mais um frmVisualizadorPdf dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmVisualizadorPdf`, `frmVisualizadorPdf2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmVisualizadorPdfComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmVisualizadorPdf")?;
        let name = ui.free_name_in(parent, "frmVisualizadorPdf");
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

    /// Os componentes de uma instância do frmVisualizadorPdf (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmVisualizadorPdfComponents> {
        ui.form_components(root)
    }

    /// O frmVisualizadorPdf aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmVisualizadorPdf, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmVisualizadorPdf> {
        ui.form_instance(ui.find_path("frmVisualizadorPdf")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmVisualizadorPdf> {
        let form = ui.find_path("frmVisualizadorPdf")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharPdf" => Some(self.btnFecharPdf),
            "btnAbrirPdf" => Some(self.btnAbrirPdf),
            "btnBaixarPdf" => Some(self.btnBaixarPdf),
            "btnAumentarPdf" => Some(self.btnAumentarPdf),
            "btnZoomPdf" => Some(self.btnZoomPdf),
            "btnDiminuirPdf" => Some(self.btnDiminuirPdf),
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
            "docPdf" => Some(self.docPdf),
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
            "lblPaginasPdf" => Some(self.lblPaginasPdf),
            "lblNomePdf" => Some(self.lblNomePdf),
            "lblEstadoPdf" => Some(self.lblEstadoPdf),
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
            "lytEstadoPdf" => Some(self.lytEstadoPdf),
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
            "pnlTopoPdf" => Some(self.pnlTopoPdf),
            "pnlEstadoPdf" => Some(self.pnlEstadoPdf),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrPdf" => Some(self.tmrPdf),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}

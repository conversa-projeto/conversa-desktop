
/// O form frmVisualizador: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmVisualizador {
    pub form: Form,
    pub lytGaleria: Layout,
    pub lstGaleria: VirtualList,
    pub pnlMiniatura: Panel,
    pub pnlMolduraMiniatura: Panel,
    pub imgMiniatura: Image,
    pub icoMiniatura: Icon,
    pub lytControles: Layout,
    pub pnlControles: Panel,
    pub btnAfastar: Button,
    pub lblZoom: Label,
    pub btnAproximar: Button,
    pub pnlDivisorControles: Panel,
    pub btnCopiar: Button,
    pub btnFechar: Button,
    pub lytLegenda: Layout,
    pub pnlLegenda: Panel,
    pub lblLegenda: Label,
    pub lytPalco: Layout,
    pub imgFoto: Image,
    pub lytCarregando: Layout,
    pub atvCarregando: ActivityIndicator,
    pub lblCarregando: Label,
    pub pmnImagem: PopupMenu,
    pub mniCopiarImagem: MenuItem,
    pub data: super::visualizador_visualizador::Data,
}

/// Os componentes do frmVisualizador sem o estado, para o código fora dos handlers
/// (`FrmVisualizador::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmVisualizadorComponents {
    pub form: Form,
    pub lytGaleria: Layout,
    pub lstGaleria: VirtualList,
    pub pnlMiniatura: Panel,
    pub pnlMolduraMiniatura: Panel,
    pub imgMiniatura: Image,
    pub icoMiniatura: Icon,
    pub lytControles: Layout,
    pub pnlControles: Panel,
    pub btnAfastar: Button,
    pub lblZoom: Label,
    pub btnAproximar: Button,
    pub pnlDivisorControles: Panel,
    pub btnCopiar: Button,
    pub btnFechar: Button,
    pub lytLegenda: Layout,
    pub pnlLegenda: Panel,
    pub lblLegenda: Label,
    pub lytPalco: Layout,
    pub imgFoto: Image,
    pub lytCarregando: Layout,
    pub atvCarregando: ActivityIndicator,
    pub lblCarregando: Label,
    pub pmnImagem: PopupMenu,
    pub mniCopiarImagem: MenuItem,
}

/// Uma linha do `lstGaleria` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmVisualizadorLstGaleriaRow {
    pub index: usize,
    pub pnlMiniatura: Panel,
    pub pnlMolduraMiniatura: Panel,
    pub imgMiniatura: Image,
    pub icoMiniatura: Icon,
}

impl FrmVisualizadorComponents {
    /// A linha do item `index` do `lstGaleria` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstGaleria_row(&self, ui: &Ui, index: usize) -> Option<FrmVisualizadorLstGaleriaRow> {
        Some(FrmVisualizadorLstGaleriaRow {
            index,
            pnlMiniatura: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.pnlMiniatura.id)? },
            pnlMolduraMiniatura: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.pnlMolduraMiniatura.id)? },
            imgMiniatura: Image { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.imgMiniatura.id)? },
            icoMiniatura: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.icoMiniatura.id)? },
        })
    }

    /// A linha do `lstGaleria` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstGaleria_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmVisualizadorLstGaleriaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstGaleria.id, component)?;
        self.lstGaleria_row(ui, index)
    }

}

impl std::ops::Deref for FrmVisualizador {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmVisualizador {
    /// A linha do item `index` do `lstGaleria` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstGaleria_row(&self, ui: &Ui, index: usize) -> Option<FrmVisualizadorLstGaleriaRow> {
        Some(FrmVisualizadorLstGaleriaRow {
            index,
            pnlMiniatura: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.pnlMiniatura.id)? },
            pnlMolduraMiniatura: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.pnlMolduraMiniatura.id)? },
            imgMiniatura: Image { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.imgMiniatura.id)? },
            icoMiniatura: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstGaleria.id, index, self.icoMiniatura.id)? },
        })
    }

    /// A linha do `lstGaleria` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstGaleria_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmVisualizadorLstGaleriaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstGaleria.id, component)?;
        self.lstGaleria_row(ui, index)
    }

    /// Monta a instância de um frmVisualizador recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytGaleria: Layout { id: handles::resolve(ui, root, "lytGaleria", "Layout", &mut problems) },
            lstGaleria: VirtualList { id: handles::resolve(ui, root, "lstGaleria", "VirtualList", &mut problems) },
            pnlMiniatura: Panel { id: handles::resolve(ui, root, "pnlMiniatura", "Panel", &mut problems) },
            pnlMolduraMiniatura: Panel { id: handles::resolve(ui, root, "pnlMolduraMiniatura", "Panel", &mut problems) },
            imgMiniatura: Image { id: handles::resolve(ui, root, "imgMiniatura", "Image", &mut problems) },
            icoMiniatura: Icon { id: handles::resolve(ui, root, "icoMiniatura", "Icon", &mut problems) },
            lytControles: Layout { id: handles::resolve(ui, root, "lytControles", "Layout", &mut problems) },
            pnlControles: Panel { id: handles::resolve(ui, root, "pnlControles", "Panel", &mut problems) },
            btnAfastar: Button { id: handles::resolve(ui, root, "btnAfastar", "Button", &mut problems) },
            lblZoom: Label { id: handles::resolve(ui, root, "lblZoom", "Label", &mut problems) },
            btnAproximar: Button { id: handles::resolve(ui, root, "btnAproximar", "Button", &mut problems) },
            pnlDivisorControles: Panel { id: handles::resolve(ui, root, "pnlDivisorControles", "Panel", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            btnFechar: Button { id: handles::resolve(ui, root, "btnFechar", "Button", &mut problems) },
            lytLegenda: Layout { id: handles::resolve(ui, root, "lytLegenda", "Layout", &mut problems) },
            pnlLegenda: Panel { id: handles::resolve(ui, root, "pnlLegenda", "Panel", &mut problems) },
            lblLegenda: Label { id: handles::resolve(ui, root, "lblLegenda", "Label", &mut problems) },
            lytPalco: Layout { id: handles::resolve(ui, root, "lytPalco", "Layout", &mut problems) },
            imgFoto: Image { id: handles::resolve(ui, root, "imgFoto", "Image", &mut problems) },
            lytCarregando: Layout { id: handles::resolve(ui, root, "lytCarregando", "Layout", &mut problems) },
            atvCarregando: ActivityIndicator { id: handles::resolve(ui, root, "atvCarregando", "ActivityIndicator", &mut problems) },
            lblCarregando: Label { id: handles::resolve(ui, root, "lblCarregando", "Label", &mut problems) },
            pmnImagem: PopupMenu { id: handles::resolve(ui, root, "pmnImagem", "PopupMenu", &mut problems) },
            mniCopiarImagem: MenuItem { id: handles::resolve(ui, root, "mniCopiarImagem", "MenuItem", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmVisualizador não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmVisualizadorComponents {
            form: instance.form,
            lytGaleria: instance.lytGaleria,
            lstGaleria: instance.lstGaleria,
            pnlMiniatura: instance.pnlMiniatura,
            pnlMolduraMiniatura: instance.pnlMolduraMiniatura,
            imgMiniatura: instance.imgMiniatura,
            icoMiniatura: instance.icoMiniatura,
            lytControles: instance.lytControles,
            pnlControles: instance.pnlControles,
            btnAfastar: instance.btnAfastar,
            lblZoom: instance.lblZoom,
            btnAproximar: instance.btnAproximar,
            pnlDivisorControles: instance.pnlDivisorControles,
            btnCopiar: instance.btnCopiar,
            btnFechar: instance.btnFechar,
            lytLegenda: instance.lytLegenda,
            pnlLegenda: instance.pnlLegenda,
            lblLegenda: instance.lblLegenda,
            lytPalco: instance.lytPalco,
            imgFoto: instance.imgFoto,
            lytCarregando: instance.lytCarregando,
            atvCarregando: instance.atvCarregando,
            lblCarregando: instance.lblCarregando,
            pmnImagem: instance.pmnImagem,
            mniCopiarImagem: instance.mniCopiarImagem,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmVisualizador aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmVisualizador chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmVisualizadorComponents> {
        ui.form_components(ui.find_path("frmVisualizador")?)
    }

    /// Cria o frmVisualizador (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmVisualizador")
    }

    /// Cria mais um frmVisualizador dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmVisualizador`, `frmVisualizador2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmVisualizadorComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmVisualizador")?;
        let name = ui.free_name_in(parent, "frmVisualizador");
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

    /// Os componentes de uma instância do frmVisualizador (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmVisualizadorComponents> {
        ui.form_components(root)
    }

    /// O frmVisualizador aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmVisualizador, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmVisualizador> {
        ui.form_instance(ui.find_path("frmVisualizador")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmVisualizador> {
        let form = ui.find_path("frmVisualizador")?;
        ui.form_instance_mut(form)
    }

    /// O ActivityIndicator deste form com o nome (`None` se não há um ActivityIndicator com ele).
    pub fn find_activity_indicator(&self, name: &str) -> Option<ActivityIndicator> {
        match name {
            "atvCarregando" => Some(self.atvCarregando),
            _ => None,
        }
    }

    /// O ActivityIndicator que disparou o evento (`None` se o `sender` não é um ActivityIndicator deste form).
    pub fn sender_as_activity_indicator(&self, ui: &Ui, sender: ComponentId) -> Option<ActivityIndicator> {
        self.find_activity_indicator(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAfastar" => Some(self.btnAfastar),
            "btnAproximar" => Some(self.btnAproximar),
            "btnCopiar" => Some(self.btnCopiar),
            "btnFechar" => Some(self.btnFechar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoMiniatura" => Some(self.icoMiniatura),
            _ => None,
        }
    }

    /// O Icon que disparou o evento (`None` se o `sender` não é um Icon deste form).
    pub fn sender_as_icon(&self, ui: &Ui, sender: ComponentId) -> Option<Icon> {
        self.find_icon(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgMiniatura" => Some(self.imgMiniatura),
            "imgFoto" => Some(self.imgFoto),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblZoom" => Some(self.lblZoom),
            "lblLegenda" => Some(self.lblLegenda),
            "lblCarregando" => Some(self.lblCarregando),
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
            "lytGaleria" => Some(self.lytGaleria),
            "lytControles" => Some(self.lytControles),
            "lytLegenda" => Some(self.lytLegenda),
            "lytPalco" => Some(self.lytPalco),
            "lytCarregando" => Some(self.lytCarregando),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O MenuItem deste form com o nome (`None` se não há um MenuItem com ele).
    pub fn find_menu_item(&self, name: &str) -> Option<MenuItem> {
        match name {
            "mniCopiarImagem" => Some(self.mniCopiarImagem),
            _ => None,
        }
    }

    /// O MenuItem que disparou o evento (`None` se o `sender` não é um MenuItem deste form).
    pub fn sender_as_menu_item(&self, ui: &Ui, sender: ComponentId) -> Option<MenuItem> {
        self.find_menu_item(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlMiniatura" => Some(self.pnlMiniatura),
            "pnlMolduraMiniatura" => Some(self.pnlMolduraMiniatura),
            "pnlControles" => Some(self.pnlControles),
            "pnlDivisorControles" => Some(self.pnlDivisorControles),
            "pnlLegenda" => Some(self.pnlLegenda),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O PopupMenu deste form com o nome (`None` se não há um PopupMenu com ele).
    pub fn find_popup_menu(&self, name: &str) -> Option<PopupMenu> {
        match name {
            "pmnImagem" => Some(self.pmnImagem),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstGaleria" => Some(self.lstGaleria),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

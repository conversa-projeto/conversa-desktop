
/// O form frmFigurinhas: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmFigurinhas {
    pub form: Form,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub lblTitulo: Label,
    pub lblCredito: Label,
    pub lstFigurinhas: VirtualList,
    pub pnlFigurinha: Panel,
    pub lotFigurinha: Lottie,
    pub data: super::chat_figurinhas::Data,
}

/// Os componentes do frmFigurinhas sem o estado, para o código fora dos handlers
/// (`FrmFigurinhas::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmFigurinhasComponents {
    pub form: Form,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub lblTitulo: Label,
    pub lblCredito: Label,
    pub lstFigurinhas: VirtualList,
    pub pnlFigurinha: Panel,
    pub lotFigurinha: Lottie,
}

/// Uma linha do `lstFigurinhas` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmFigurinhasLstFigurinhasRow {
    pub index: usize,
    pub pnlFigurinha: Panel,
    pub lotFigurinha: Lottie,
}

impl FrmFigurinhasComponents {
    /// A linha do item `index` do `lstFigurinhas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstFigurinhas_row(&self, ui: &Ui, index: usize) -> Option<FrmFigurinhasLstFigurinhasRow> {
        Some(FrmFigurinhasLstFigurinhasRow {
            index,
            pnlFigurinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFigurinhas.id, index, self.pnlFigurinha.id)? },
            lotFigurinha: Lottie { id: aylis::prelude::VirtualList::part(ui, self.lstFigurinhas.id, index, self.lotFigurinha.id)? },
        })
    }

    /// A linha do `lstFigurinhas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstFigurinhas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmFigurinhasLstFigurinhasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstFigurinhas.id, component)?;
        self.lstFigurinhas_row(ui, index)
    }

}

impl std::ops::Deref for FrmFigurinhas {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmFigurinhas {
    /// A linha do item `index` do `lstFigurinhas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstFigurinhas_row(&self, ui: &Ui, index: usize) -> Option<FrmFigurinhasLstFigurinhasRow> {
        Some(FrmFigurinhasLstFigurinhasRow {
            index,
            pnlFigurinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstFigurinhas.id, index, self.pnlFigurinha.id)? },
            lotFigurinha: Lottie { id: aylis::prelude::VirtualList::part(ui, self.lstFigurinhas.id, index, self.lotFigurinha.id)? },
        })
    }

    /// A linha do `lstFigurinhas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstFigurinhas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmFigurinhasLstFigurinhasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstFigurinhas.id, component)?;
        self.lstFigurinhas_row(ui, index)
    }

    /// Monta a instância de um frmFigurinhas recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalho: Layout { id: handles::resolve(ui, root, "lytCabecalho", "Layout", &mut problems) },
            btnFechar: Button { id: handles::resolve(ui, root, "btnFechar", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblCredito: Label { id: handles::resolve(ui, root, "lblCredito", "Label", &mut problems) },
            lstFigurinhas: VirtualList { id: handles::resolve(ui, root, "lstFigurinhas", "VirtualList", &mut problems) },
            pnlFigurinha: Panel { id: handles::resolve(ui, root, "pnlFigurinha", "Panel", &mut problems) },
            lotFigurinha: Lottie { id: handles::resolve(ui, root, "lotFigurinha", "Lottie", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmFigurinhas não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmFigurinhasComponents {
            form: instance.form,
            lytCabecalho: instance.lytCabecalho,
            btnFechar: instance.btnFechar,
            lblTitulo: instance.lblTitulo,
            lblCredito: instance.lblCredito,
            lstFigurinhas: instance.lstFigurinhas,
            pnlFigurinha: instance.pnlFigurinha,
            lotFigurinha: instance.lotFigurinha,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmFigurinhas aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmFigurinhas chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmFigurinhasComponents> {
        ui.form_components(ui.find_path("frmFigurinhas")?)
    }

    /// Cria o frmFigurinhas (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmFigurinhas")
    }

    /// Cria mais um frmFigurinhas dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmFigurinhas`, `frmFigurinhas2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmFigurinhasComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmFigurinhas")?;
        let name = ui.free_name_in(parent, "frmFigurinhas");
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

    /// Os componentes de uma instância do frmFigurinhas (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmFigurinhasComponents> {
        ui.form_components(root)
    }

    /// O frmFigurinhas aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmFigurinhas, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmFigurinhas> {
        ui.form_instance(ui.find_path("frmFigurinhas")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmFigurinhas> {
        let form = ui.find_path("frmFigurinhas")?;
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

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblCredito" => Some(self.lblCredito),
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
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Lottie deste form com o nome (`None` se não há um Lottie com ele).
    pub fn find_lottie(&self, name: &str) -> Option<Lottie> {
        match name {
            "lotFigurinha" => Some(self.lotFigurinha),
            _ => None,
        }
    }

    /// O Lottie que disparou o evento (`None` se o `sender` não é um Lottie deste form).
    pub fn sender_as_lottie(&self, ui: &Ui, sender: ComponentId) -> Option<Lottie> {
        self.find_lottie(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlFigurinha" => Some(self.pnlFigurinha),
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
            "lstFigurinhas" => Some(self.lstFigurinhas),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

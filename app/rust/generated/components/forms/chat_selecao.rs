
/// O form frmSelecaoNoChat: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSelecaoNoChat {
    pub form: Form,
    pub lytSelecaoNoChat: Layout,
    pub pnlSelecaoNoChat: Panel,
    pub btnLimparSelecaoNoChat: Button,
    pub btnPorNaPasta: Button,
    pub lblSelecionadasNoChat: Label,
    pub popPastasDaSelecao: Popover,
    pub lblSemPastasDaSelecao: Label,
    pub lstPastasDaSelecao: VirtualList,
    pub pnlPastaDaSelecao: Panel,
    pub icnPastaDaSelecao: Icon,
    pub lblPastaDaSelecao: Label,
    pub data: super::chat_selecao::Data,
}

/// Os componentes do frmSelecaoNoChat sem o estado, para o código fora dos handlers
/// (`FrmSelecaoNoChat::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSelecaoNoChatComponents {
    pub form: Form,
    pub lytSelecaoNoChat: Layout,
    pub pnlSelecaoNoChat: Panel,
    pub btnLimparSelecaoNoChat: Button,
    pub btnPorNaPasta: Button,
    pub lblSelecionadasNoChat: Label,
    pub popPastasDaSelecao: Popover,
    pub lblSemPastasDaSelecao: Label,
    pub lstPastasDaSelecao: VirtualList,
    pub pnlPastaDaSelecao: Panel,
    pub icnPastaDaSelecao: Icon,
    pub lblPastaDaSelecao: Label,
}

/// Uma linha do `lstPastasDaSelecao` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmSelecaoNoChatLstPastasDaSelecaoRow {
    pub index: usize,
    pub pnlPastaDaSelecao: Panel,
    pub icnPastaDaSelecao: Icon,
    pub lblPastaDaSelecao: Label,
}

impl FrmSelecaoNoChatComponents {
    /// A linha do item `index` do `lstPastasDaSelecao` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPastasDaSelecao_row(&self, ui: &Ui, index: usize) -> Option<FrmSelecaoNoChatLstPastasDaSelecaoRow> {
        Some(FrmSelecaoNoChatLstPastasDaSelecaoRow {
            index,
            pnlPastaDaSelecao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPastasDaSelecao.id, index, self.pnlPastaDaSelecao.id)? },
            icnPastaDaSelecao: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPastasDaSelecao.id, index, self.icnPastaDaSelecao.id)? },
            lblPastaDaSelecao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPastasDaSelecao.id, index, self.lblPastaDaSelecao.id)? },
        })
    }

    /// A linha do `lstPastasDaSelecao` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPastasDaSelecao_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmSelecaoNoChatLstPastasDaSelecaoRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPastasDaSelecao.id, component)?;
        self.lstPastasDaSelecao_row(ui, index)
    }

}

impl std::ops::Deref for FrmSelecaoNoChat {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSelecaoNoChat {
    /// A linha do item `index` do `lstPastasDaSelecao` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPastasDaSelecao_row(&self, ui: &Ui, index: usize) -> Option<FrmSelecaoNoChatLstPastasDaSelecaoRow> {
        Some(FrmSelecaoNoChatLstPastasDaSelecaoRow {
            index,
            pnlPastaDaSelecao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPastasDaSelecao.id, index, self.pnlPastaDaSelecao.id)? },
            icnPastaDaSelecao: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPastasDaSelecao.id, index, self.icnPastaDaSelecao.id)? },
            lblPastaDaSelecao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPastasDaSelecao.id, index, self.lblPastaDaSelecao.id)? },
        })
    }

    /// A linha do `lstPastasDaSelecao` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPastasDaSelecao_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmSelecaoNoChatLstPastasDaSelecaoRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPastasDaSelecao.id, component)?;
        self.lstPastasDaSelecao_row(ui, index)
    }

    /// Monta a instância de um frmSelecaoNoChat recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytSelecaoNoChat: Layout { id: handles::resolve(ui, root, "lytSelecaoNoChat", "Layout", &mut problems) },
            pnlSelecaoNoChat: Panel { id: handles::resolve(ui, root, "pnlSelecaoNoChat", "Panel", &mut problems) },
            btnLimparSelecaoNoChat: Button { id: handles::resolve(ui, root, "btnLimparSelecaoNoChat", "Button", &mut problems) },
            btnPorNaPasta: Button { id: handles::resolve(ui, root, "btnPorNaPasta", "Button", &mut problems) },
            lblSelecionadasNoChat: Label { id: handles::resolve(ui, root, "lblSelecionadasNoChat", "Label", &mut problems) },
            popPastasDaSelecao: Popover { id: handles::resolve(ui, root, "popPastasDaSelecao", "Popover", &mut problems) },
            lblSemPastasDaSelecao: Label { id: handles::resolve(ui, root, "lblSemPastasDaSelecao", "Label", &mut problems) },
            lstPastasDaSelecao: VirtualList { id: handles::resolve(ui, root, "lstPastasDaSelecao", "VirtualList", &mut problems) },
            pnlPastaDaSelecao: Panel { id: handles::resolve(ui, root, "pnlPastaDaSelecao", "Panel", &mut problems) },
            icnPastaDaSelecao: Icon { id: handles::resolve(ui, root, "icnPastaDaSelecao", "Icon", &mut problems) },
            lblPastaDaSelecao: Label { id: handles::resolve(ui, root, "lblPastaDaSelecao", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSelecaoNoChat não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSelecaoNoChatComponents {
            form: instance.form,
            lytSelecaoNoChat: instance.lytSelecaoNoChat,
            pnlSelecaoNoChat: instance.pnlSelecaoNoChat,
            btnLimparSelecaoNoChat: instance.btnLimparSelecaoNoChat,
            btnPorNaPasta: instance.btnPorNaPasta,
            lblSelecionadasNoChat: instance.lblSelecionadasNoChat,
            popPastasDaSelecao: instance.popPastasDaSelecao,
            lblSemPastasDaSelecao: instance.lblSemPastasDaSelecao,
            lstPastasDaSelecao: instance.lstPastasDaSelecao,
            pnlPastaDaSelecao: instance.pnlPastaDaSelecao,
            icnPastaDaSelecao: instance.icnPastaDaSelecao,
            lblPastaDaSelecao: instance.lblPastaDaSelecao,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSelecaoNoChat aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSelecaoNoChat chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSelecaoNoChatComponents> {
        ui.form_components(ui.find_path("frmSelecaoNoChat")?)
    }

    /// Cria o frmSelecaoNoChat (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSelecaoNoChat")
    }

    /// Cria mais um frmSelecaoNoChat dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSelecaoNoChat`, `frmSelecaoNoChat2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSelecaoNoChatComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSelecaoNoChat")?;
        let name = ui.free_name_in(parent, "frmSelecaoNoChat");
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

    /// Os componentes de uma instância do frmSelecaoNoChat (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSelecaoNoChatComponents> {
        ui.form_components(root)
    }

    /// O frmSelecaoNoChat aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSelecaoNoChat, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSelecaoNoChat> {
        ui.form_instance(ui.find_path("frmSelecaoNoChat")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSelecaoNoChat> {
        let form = ui.find_path("frmSelecaoNoChat")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnLimparSelecaoNoChat" => Some(self.btnLimparSelecaoNoChat),
            "btnPorNaPasta" => Some(self.btnPorNaPasta),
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
            "icnPastaDaSelecao" => Some(self.icnPastaDaSelecao),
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
            "lblSelecionadasNoChat" => Some(self.lblSelecionadasNoChat),
            "lblSemPastasDaSelecao" => Some(self.lblSemPastasDaSelecao),
            "lblPastaDaSelecao" => Some(self.lblPastaDaSelecao),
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
            "lytSelecaoNoChat" => Some(self.lytSelecaoNoChat),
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
            "pnlSelecaoNoChat" => Some(self.pnlSelecaoNoChat),
            "pnlPastaDaSelecao" => Some(self.pnlPastaDaSelecao),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Popover deste form com o nome (`None` se não há um Popover com ele).
    pub fn find_popover(&self, name: &str) -> Option<Popover> {
        match name {
            "popPastasDaSelecao" => Some(self.popPastasDaSelecao),
            _ => None,
        }
    }

    /// O Popover que disparou o evento (`None` se o `sender` não é um Popover deste form).
    pub fn sender_as_popover(&self, ui: &Ui, sender: ComponentId) -> Option<Popover> {
        self.find_popover(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstPastasDaSelecao" => Some(self.lstPastasDaSelecao),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

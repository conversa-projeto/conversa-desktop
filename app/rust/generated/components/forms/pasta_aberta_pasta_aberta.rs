
/// O form frmPastaAberta: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPastaAberta {
    pub form: Form,
    pub pnlTopoPasta: Panel,
    pub btnVoltarAoChat: Button,
    pub pnlSeparadorTopo: Panel,
    pub icnPastaAberta: Icon,
    pub lblNomePastaAberta: Label,
    pub lblContagemPastaAberta: Label,
    pub pnlDivisorTopoPasta: Panel,
    pub lytListaPasta: Layout,
    pub lstPasta: VirtualList,
    pub pnlItemPasta: Panel,
    pub lytDiaPasta: Layout,
    pub pnlDiaPasta: Panel,
    pub lblDiaPasta: Label,
    pub pnlMensagemPasta: Panel,
    pub lytVaoPasta: Layout,
    pub pnlBolhaOutraPasta: Panel,
    pub mdTextoOutraPasta: Markdown,
    pub lblHoraOutraPasta: Label,
    pub pnlBolhaPropriaPasta: Panel,
    pub mdTextoPropriaPasta: Markdown,
    pub lblHoraPropriaPasta: Label,
    pub pnlRetanguloPasta: Panel,
    pub pnlEstadoPasta: Panel,
    pub lytSelecaoPasta: Layout,
    pub pnlSelecaoPasta: Panel,
    pub btnLimparSelecao: Button,
    pub btnTirarSelecionadas: Button,
    pub lblSelecionadas: Label,
    pub pmnMensagemPasta: PopupMenu,
    pub mniVerNaConversa: MenuItem,
    pub mniSelecionar: MenuItem,
    pub mniTirarDaPasta: MenuItem,
    pub data: super::pasta_aberta_pasta_aberta::Data,
}

/// Os componentes do frmPastaAberta sem o estado, para o código fora dos handlers
/// (`FrmPastaAberta::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPastaAbertaComponents {
    pub form: Form,
    pub pnlTopoPasta: Panel,
    pub btnVoltarAoChat: Button,
    pub pnlSeparadorTopo: Panel,
    pub icnPastaAberta: Icon,
    pub lblNomePastaAberta: Label,
    pub lblContagemPastaAberta: Label,
    pub pnlDivisorTopoPasta: Panel,
    pub lytListaPasta: Layout,
    pub lstPasta: VirtualList,
    pub pnlItemPasta: Panel,
    pub lytDiaPasta: Layout,
    pub pnlDiaPasta: Panel,
    pub lblDiaPasta: Label,
    pub pnlMensagemPasta: Panel,
    pub lytVaoPasta: Layout,
    pub pnlBolhaOutraPasta: Panel,
    pub mdTextoOutraPasta: Markdown,
    pub lblHoraOutraPasta: Label,
    pub pnlBolhaPropriaPasta: Panel,
    pub mdTextoPropriaPasta: Markdown,
    pub lblHoraPropriaPasta: Label,
    pub pnlRetanguloPasta: Panel,
    pub pnlEstadoPasta: Panel,
    pub lytSelecaoPasta: Layout,
    pub pnlSelecaoPasta: Panel,
    pub btnLimparSelecao: Button,
    pub btnTirarSelecionadas: Button,
    pub lblSelecionadas: Label,
    pub pmnMensagemPasta: PopupMenu,
    pub mniVerNaConversa: MenuItem,
    pub mniSelecionar: MenuItem,
    pub mniTirarDaPasta: MenuItem,
}

/// Uma linha do `lstPasta` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmPastaAbertaLstPastaRow {
    pub index: usize,
    pub pnlItemPasta: Panel,
    pub lytDiaPasta: Layout,
    pub pnlDiaPasta: Panel,
    pub lblDiaPasta: Label,
    pub pnlMensagemPasta: Panel,
    pub lytVaoPasta: Layout,
    pub pnlBolhaOutraPasta: Panel,
    pub mdTextoOutraPasta: Markdown,
    pub lblHoraOutraPasta: Label,
    pub pnlBolhaPropriaPasta: Panel,
    pub mdTextoPropriaPasta: Markdown,
    pub lblHoraPropriaPasta: Label,
}

impl FrmPastaAbertaComponents {
    /// A linha do item `index` do `lstPasta` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPasta_row(&self, ui: &Ui, index: usize) -> Option<FrmPastaAbertaLstPastaRow> {
        Some(FrmPastaAbertaLstPastaRow {
            index,
            pnlItemPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlItemPasta.id)? },
            lytDiaPasta: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lytDiaPasta.id)? },
            pnlDiaPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlDiaPasta.id)? },
            lblDiaPasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lblDiaPasta.id)? },
            pnlMensagemPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlMensagemPasta.id)? },
            lytVaoPasta: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lytVaoPasta.id)? },
            pnlBolhaOutraPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlBolhaOutraPasta.id)? },
            mdTextoOutraPasta: Markdown { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.mdTextoOutraPasta.id)? },
            lblHoraOutraPasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lblHoraOutraPasta.id)? },
            pnlBolhaPropriaPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlBolhaPropriaPasta.id)? },
            mdTextoPropriaPasta: Markdown { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.mdTextoPropriaPasta.id)? },
            lblHoraPropriaPasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lblHoraPropriaPasta.id)? },
        })
    }

    /// A linha do `lstPasta` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPasta_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPastaAbertaLstPastaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPasta.id, component)?;
        self.lstPasta_row(ui, index)
    }

}

impl std::ops::Deref for FrmPastaAberta {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPastaAberta {
    /// A linha do item `index` do `lstPasta` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPasta_row(&self, ui: &Ui, index: usize) -> Option<FrmPastaAbertaLstPastaRow> {
        Some(FrmPastaAbertaLstPastaRow {
            index,
            pnlItemPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlItemPasta.id)? },
            lytDiaPasta: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lytDiaPasta.id)? },
            pnlDiaPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlDiaPasta.id)? },
            lblDiaPasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lblDiaPasta.id)? },
            pnlMensagemPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlMensagemPasta.id)? },
            lytVaoPasta: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lytVaoPasta.id)? },
            pnlBolhaOutraPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlBolhaOutraPasta.id)? },
            mdTextoOutraPasta: Markdown { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.mdTextoOutraPasta.id)? },
            lblHoraOutraPasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lblHoraOutraPasta.id)? },
            pnlBolhaPropriaPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.pnlBolhaPropriaPasta.id)? },
            mdTextoPropriaPasta: Markdown { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.mdTextoPropriaPasta.id)? },
            lblHoraPropriaPasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPasta.id, index, self.lblHoraPropriaPasta.id)? },
        })
    }

    /// A linha do `lstPasta` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPasta_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPastaAbertaLstPastaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPasta.id, component)?;
        self.lstPasta_row(ui, index)
    }

    /// Monta a instância de um frmPastaAberta recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopoPasta: Panel { id: handles::resolve(ui, root, "pnlTopoPasta", "Panel", &mut problems) },
            btnVoltarAoChat: Button { id: handles::resolve(ui, root, "btnVoltarAoChat", "Button", &mut problems) },
            pnlSeparadorTopo: Panel { id: handles::resolve(ui, root, "pnlSeparadorTopo", "Panel", &mut problems) },
            icnPastaAberta: Icon { id: handles::resolve(ui, root, "icnPastaAberta", "Icon", &mut problems) },
            lblNomePastaAberta: Label { id: handles::resolve(ui, root, "lblNomePastaAberta", "Label", &mut problems) },
            lblContagemPastaAberta: Label { id: handles::resolve(ui, root, "lblContagemPastaAberta", "Label", &mut problems) },
            pnlDivisorTopoPasta: Panel { id: handles::resolve(ui, root, "pnlDivisorTopoPasta", "Panel", &mut problems) },
            lytListaPasta: Layout { id: handles::resolve(ui, root, "lytListaPasta", "Layout", &mut problems) },
            lstPasta: VirtualList { id: handles::resolve(ui, root, "lstPasta", "VirtualList", &mut problems) },
            pnlItemPasta: Panel { id: handles::resolve(ui, root, "pnlItemPasta", "Panel", &mut problems) },
            lytDiaPasta: Layout { id: handles::resolve(ui, root, "lytDiaPasta", "Layout", &mut problems) },
            pnlDiaPasta: Panel { id: handles::resolve(ui, root, "pnlDiaPasta", "Panel", &mut problems) },
            lblDiaPasta: Label { id: handles::resolve(ui, root, "lblDiaPasta", "Label", &mut problems) },
            pnlMensagemPasta: Panel { id: handles::resolve(ui, root, "pnlMensagemPasta", "Panel", &mut problems) },
            lytVaoPasta: Layout { id: handles::resolve(ui, root, "lytVaoPasta", "Layout", &mut problems) },
            pnlBolhaOutraPasta: Panel { id: handles::resolve(ui, root, "pnlBolhaOutraPasta", "Panel", &mut problems) },
            mdTextoOutraPasta: Markdown { id: handles::resolve(ui, root, "mdTextoOutraPasta", "Markdown", &mut problems) },
            lblHoraOutraPasta: Label { id: handles::resolve(ui, root, "lblHoraOutraPasta", "Label", &mut problems) },
            pnlBolhaPropriaPasta: Panel { id: handles::resolve(ui, root, "pnlBolhaPropriaPasta", "Panel", &mut problems) },
            mdTextoPropriaPasta: Markdown { id: handles::resolve(ui, root, "mdTextoPropriaPasta", "Markdown", &mut problems) },
            lblHoraPropriaPasta: Label { id: handles::resolve(ui, root, "lblHoraPropriaPasta", "Label", &mut problems) },
            pnlRetanguloPasta: Panel { id: handles::resolve(ui, root, "pnlRetanguloPasta", "Panel", &mut problems) },
            pnlEstadoPasta: Panel { id: handles::resolve(ui, root, "pnlEstadoPasta", "Panel", &mut problems) },
            lytSelecaoPasta: Layout { id: handles::resolve(ui, root, "lytSelecaoPasta", "Layout", &mut problems) },
            pnlSelecaoPasta: Panel { id: handles::resolve(ui, root, "pnlSelecaoPasta", "Panel", &mut problems) },
            btnLimparSelecao: Button { id: handles::resolve(ui, root, "btnLimparSelecao", "Button", &mut problems) },
            btnTirarSelecionadas: Button { id: handles::resolve(ui, root, "btnTirarSelecionadas", "Button", &mut problems) },
            lblSelecionadas: Label { id: handles::resolve(ui, root, "lblSelecionadas", "Label", &mut problems) },
            pmnMensagemPasta: PopupMenu { id: handles::resolve(ui, root, "pmnMensagemPasta", "PopupMenu", &mut problems) },
            mniVerNaConversa: MenuItem { id: handles::resolve(ui, root, "mniVerNaConversa", "MenuItem", &mut problems) },
            mniSelecionar: MenuItem { id: handles::resolve(ui, root, "mniSelecionar", "MenuItem", &mut problems) },
            mniTirarDaPasta: MenuItem { id: handles::resolve(ui, root, "mniTirarDaPasta", "MenuItem", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPastaAberta não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPastaAbertaComponents {
            form: instance.form,
            pnlTopoPasta: instance.pnlTopoPasta,
            btnVoltarAoChat: instance.btnVoltarAoChat,
            pnlSeparadorTopo: instance.pnlSeparadorTopo,
            icnPastaAberta: instance.icnPastaAberta,
            lblNomePastaAberta: instance.lblNomePastaAberta,
            lblContagemPastaAberta: instance.lblContagemPastaAberta,
            pnlDivisorTopoPasta: instance.pnlDivisorTopoPasta,
            lytListaPasta: instance.lytListaPasta,
            lstPasta: instance.lstPasta,
            pnlItemPasta: instance.pnlItemPasta,
            lytDiaPasta: instance.lytDiaPasta,
            pnlDiaPasta: instance.pnlDiaPasta,
            lblDiaPasta: instance.lblDiaPasta,
            pnlMensagemPasta: instance.pnlMensagemPasta,
            lytVaoPasta: instance.lytVaoPasta,
            pnlBolhaOutraPasta: instance.pnlBolhaOutraPasta,
            mdTextoOutraPasta: instance.mdTextoOutraPasta,
            lblHoraOutraPasta: instance.lblHoraOutraPasta,
            pnlBolhaPropriaPasta: instance.pnlBolhaPropriaPasta,
            mdTextoPropriaPasta: instance.mdTextoPropriaPasta,
            lblHoraPropriaPasta: instance.lblHoraPropriaPasta,
            pnlRetanguloPasta: instance.pnlRetanguloPasta,
            pnlEstadoPasta: instance.pnlEstadoPasta,
            lytSelecaoPasta: instance.lytSelecaoPasta,
            pnlSelecaoPasta: instance.pnlSelecaoPasta,
            btnLimparSelecao: instance.btnLimparSelecao,
            btnTirarSelecionadas: instance.btnTirarSelecionadas,
            lblSelecionadas: instance.lblSelecionadas,
            pmnMensagemPasta: instance.pmnMensagemPasta,
            mniVerNaConversa: instance.mniVerNaConversa,
            mniSelecionar: instance.mniSelecionar,
            mniTirarDaPasta: instance.mniTirarDaPasta,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPastaAberta aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPastaAberta chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPastaAbertaComponents> {
        ui.form_components(ui.find_path("frmPastaAberta")?)
    }

    /// Cria o frmPastaAberta (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPastaAberta")
    }

    /// Cria mais um frmPastaAberta dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPastaAberta`, `frmPastaAberta2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPastaAbertaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPastaAberta")?;
        let name = ui.free_name_in(parent, "frmPastaAberta");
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

    /// Os componentes de uma instância do frmPastaAberta (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPastaAbertaComponents> {
        ui.form_components(root)
    }

    /// O frmPastaAberta aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPastaAberta, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPastaAberta> {
        ui.form_instance(ui.find_path("frmPastaAberta")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPastaAberta> {
        let form = ui.find_path("frmPastaAberta")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltarAoChat" => Some(self.btnVoltarAoChat),
            "btnLimparSelecao" => Some(self.btnLimparSelecao),
            "btnTirarSelecionadas" => Some(self.btnTirarSelecionadas),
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
            "icnPastaAberta" => Some(self.icnPastaAberta),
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
            "lblNomePastaAberta" => Some(self.lblNomePastaAberta),
            "lblContagemPastaAberta" => Some(self.lblContagemPastaAberta),
            "lblDiaPasta" => Some(self.lblDiaPasta),
            "lblHoraOutraPasta" => Some(self.lblHoraOutraPasta),
            "lblHoraPropriaPasta" => Some(self.lblHoraPropriaPasta),
            "lblSelecionadas" => Some(self.lblSelecionadas),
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
            "lytListaPasta" => Some(self.lytListaPasta),
            "lytDiaPasta" => Some(self.lytDiaPasta),
            "lytVaoPasta" => Some(self.lytVaoPasta),
            "lytSelecaoPasta" => Some(self.lytSelecaoPasta),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Markdown deste form com o nome (`None` se não há um Markdown com ele).
    pub fn find_markdown(&self, name: &str) -> Option<Markdown> {
        match name {
            "mdTextoOutraPasta" => Some(self.mdTextoOutraPasta),
            "mdTextoPropriaPasta" => Some(self.mdTextoPropriaPasta),
            _ => None,
        }
    }

    /// O Markdown que disparou o evento (`None` se o `sender` não é um Markdown deste form).
    pub fn sender_as_markdown(&self, ui: &Ui, sender: ComponentId) -> Option<Markdown> {
        self.find_markdown(ui.name(sender)?)
    }

    /// O MenuItem deste form com o nome (`None` se não há um MenuItem com ele).
    pub fn find_menu_item(&self, name: &str) -> Option<MenuItem> {
        match name {
            "mniVerNaConversa" => Some(self.mniVerNaConversa),
            "mniSelecionar" => Some(self.mniSelecionar),
            "mniTirarDaPasta" => Some(self.mniTirarDaPasta),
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
            "pnlTopoPasta" => Some(self.pnlTopoPasta),
            "pnlSeparadorTopo" => Some(self.pnlSeparadorTopo),
            "pnlDivisorTopoPasta" => Some(self.pnlDivisorTopoPasta),
            "pnlItemPasta" => Some(self.pnlItemPasta),
            "pnlDiaPasta" => Some(self.pnlDiaPasta),
            "pnlMensagemPasta" => Some(self.pnlMensagemPasta),
            "pnlBolhaOutraPasta" => Some(self.pnlBolhaOutraPasta),
            "pnlBolhaPropriaPasta" => Some(self.pnlBolhaPropriaPasta),
            "pnlRetanguloPasta" => Some(self.pnlRetanguloPasta),
            "pnlEstadoPasta" => Some(self.pnlEstadoPasta),
            "pnlSelecaoPasta" => Some(self.pnlSelecaoPasta),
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
            "pmnMensagemPasta" => Some(self.pmnMensagemPasta),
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
            "lstPasta" => Some(self.lstPasta),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

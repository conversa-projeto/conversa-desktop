
/// O form frmAtividades: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAtividades {
    pub form: Form,
    pub pnlCabecalhoAtividades: Panel,
    pub lblTituloAtividades: Label,
    pub pnlDivisorAtividades: Panel,
    pub pnlEstadoAtividades: Panel,
    pub lstAtividades: VirtualList,
    pub pnlLinhaAtividade: Panel,
    pub pnlDiaAtividade: Panel,
    pub lblDiaAtividade: Label,
    pub pnlAtividade: Panel,
    pub lytAvatarAtividade: Layout,
    pub lytFotoAtividade: Layout,
    pub pnlSeloAtividade: Panel,
    pub lblSeloAtividade: Label,
    pub lytConcluirAtividade: Layout,
    pub btnConcluirAtividade: Button,
    pub lytLadoAtividade: Layout,
    pub lblHoraAtividade: Label,
    pub lytPendenteAtividade: Layout,
    pub pnlPendenteAtividade: Panel,
    pub lytTextosAtividade: Layout,
    pub lblTituloAtividade: Label,
    pub lblOndeAtividade: Label,
    pub lblPreviaAtividade: Label,
    pub data: super::atividades_atividades::Data,
}

/// Os componentes do frmAtividades sem o estado, para o código fora dos handlers
/// (`FrmAtividades::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAtividadesComponents {
    pub form: Form,
    pub pnlCabecalhoAtividades: Panel,
    pub lblTituloAtividades: Label,
    pub pnlDivisorAtividades: Panel,
    pub pnlEstadoAtividades: Panel,
    pub lstAtividades: VirtualList,
    pub pnlLinhaAtividade: Panel,
    pub pnlDiaAtividade: Panel,
    pub lblDiaAtividade: Label,
    pub pnlAtividade: Panel,
    pub lytAvatarAtividade: Layout,
    pub lytFotoAtividade: Layout,
    pub pnlSeloAtividade: Panel,
    pub lblSeloAtividade: Label,
    pub lytConcluirAtividade: Layout,
    pub btnConcluirAtividade: Button,
    pub lytLadoAtividade: Layout,
    pub lblHoraAtividade: Label,
    pub lytPendenteAtividade: Layout,
    pub pnlPendenteAtividade: Panel,
    pub lytTextosAtividade: Layout,
    pub lblTituloAtividade: Label,
    pub lblOndeAtividade: Label,
    pub lblPreviaAtividade: Label,
}

/// Uma linha do `lstAtividades` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmAtividadesLstAtividadesRow {
    pub index: usize,
    pub pnlLinhaAtividade: Panel,
    pub pnlDiaAtividade: Panel,
    pub lblDiaAtividade: Label,
    pub pnlAtividade: Panel,
    pub lytAvatarAtividade: Layout,
    pub lytFotoAtividade: Layout,
    pub pnlSeloAtividade: Panel,
    pub lblSeloAtividade: Label,
    pub lytConcluirAtividade: Layout,
    pub btnConcluirAtividade: Button,
    pub lytLadoAtividade: Layout,
    pub lblHoraAtividade: Label,
    pub lytPendenteAtividade: Layout,
    pub pnlPendenteAtividade: Panel,
    pub lytTextosAtividade: Layout,
    pub lblTituloAtividade: Label,
    pub lblOndeAtividade: Label,
    pub lblPreviaAtividade: Label,
}

impl FrmAtividadesComponents {
    /// A linha do item `index` do `lstAtividades` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAtividades_row(&self, ui: &Ui, index: usize) -> Option<FrmAtividadesLstAtividadesRow> {
        Some(FrmAtividadesLstAtividadesRow {
            index,
            pnlLinhaAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlLinhaAtividade.id)? },
            pnlDiaAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlDiaAtividade.id)? },
            lblDiaAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblDiaAtividade.id)? },
            pnlAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlAtividade.id)? },
            lytAvatarAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytAvatarAtividade.id)? },
            lytFotoAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytFotoAtividade.id)? },
            pnlSeloAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlSeloAtividade.id)? },
            lblSeloAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblSeloAtividade.id)? },
            lytConcluirAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytConcluirAtividade.id)? },
            btnConcluirAtividade: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.btnConcluirAtividade.id)? },
            lytLadoAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytLadoAtividade.id)? },
            lblHoraAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblHoraAtividade.id)? },
            lytPendenteAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytPendenteAtividade.id)? },
            pnlPendenteAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlPendenteAtividade.id)? },
            lytTextosAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytTextosAtividade.id)? },
            lblTituloAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblTituloAtividade.id)? },
            lblOndeAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblOndeAtividade.id)? },
            lblPreviaAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblPreviaAtividade.id)? },
        })
    }

    /// A linha do `lstAtividades` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAtividades_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAtividadesLstAtividadesRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAtividades.id, component)?;
        self.lstAtividades_row(ui, index)
    }

}

impl std::ops::Deref for FrmAtividades {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAtividades {
    /// A linha do item `index` do `lstAtividades` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAtividades_row(&self, ui: &Ui, index: usize) -> Option<FrmAtividadesLstAtividadesRow> {
        Some(FrmAtividadesLstAtividadesRow {
            index,
            pnlLinhaAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlLinhaAtividade.id)? },
            pnlDiaAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlDiaAtividade.id)? },
            lblDiaAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblDiaAtividade.id)? },
            pnlAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlAtividade.id)? },
            lytAvatarAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytAvatarAtividade.id)? },
            lytFotoAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytFotoAtividade.id)? },
            pnlSeloAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlSeloAtividade.id)? },
            lblSeloAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblSeloAtividade.id)? },
            lytConcluirAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytConcluirAtividade.id)? },
            btnConcluirAtividade: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.btnConcluirAtividade.id)? },
            lytLadoAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytLadoAtividade.id)? },
            lblHoraAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblHoraAtividade.id)? },
            lytPendenteAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytPendenteAtividade.id)? },
            pnlPendenteAtividade: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.pnlPendenteAtividade.id)? },
            lytTextosAtividade: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lytTextosAtividade.id)? },
            lblTituloAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblTituloAtividade.id)? },
            lblOndeAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblOndeAtividade.id)? },
            lblPreviaAtividade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAtividades.id, index, self.lblPreviaAtividade.id)? },
        })
    }

    /// A linha do `lstAtividades` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAtividades_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAtividadesLstAtividadesRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAtividades.id, component)?;
        self.lstAtividades_row(ui, index)
    }

    /// Monta a instância de um frmAtividades recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCabecalhoAtividades: Panel { id: handles::resolve(ui, root, "pnlCabecalhoAtividades", "Panel", &mut problems) },
            lblTituloAtividades: Label { id: handles::resolve(ui, root, "lblTituloAtividades", "Label", &mut problems) },
            pnlDivisorAtividades: Panel { id: handles::resolve(ui, root, "pnlDivisorAtividades", "Panel", &mut problems) },
            pnlEstadoAtividades: Panel { id: handles::resolve(ui, root, "pnlEstadoAtividades", "Panel", &mut problems) },
            lstAtividades: VirtualList { id: handles::resolve(ui, root, "lstAtividades", "VirtualList", &mut problems) },
            pnlLinhaAtividade: Panel { id: handles::resolve(ui, root, "pnlLinhaAtividade", "Panel", &mut problems) },
            pnlDiaAtividade: Panel { id: handles::resolve(ui, root, "pnlDiaAtividade", "Panel", &mut problems) },
            lblDiaAtividade: Label { id: handles::resolve(ui, root, "lblDiaAtividade", "Label", &mut problems) },
            pnlAtividade: Panel { id: handles::resolve(ui, root, "pnlAtividade", "Panel", &mut problems) },
            lytAvatarAtividade: Layout { id: handles::resolve(ui, root, "lytAvatarAtividade", "Layout", &mut problems) },
            lytFotoAtividade: Layout { id: handles::resolve(ui, root, "lytFotoAtividade", "Layout", &mut problems) },
            pnlSeloAtividade: Panel { id: handles::resolve(ui, root, "pnlSeloAtividade", "Panel", &mut problems) },
            lblSeloAtividade: Label { id: handles::resolve(ui, root, "lblSeloAtividade", "Label", &mut problems) },
            lytConcluirAtividade: Layout { id: handles::resolve(ui, root, "lytConcluirAtividade", "Layout", &mut problems) },
            btnConcluirAtividade: Button { id: handles::resolve(ui, root, "btnConcluirAtividade", "Button", &mut problems) },
            lytLadoAtividade: Layout { id: handles::resolve(ui, root, "lytLadoAtividade", "Layout", &mut problems) },
            lblHoraAtividade: Label { id: handles::resolve(ui, root, "lblHoraAtividade", "Label", &mut problems) },
            lytPendenteAtividade: Layout { id: handles::resolve(ui, root, "lytPendenteAtividade", "Layout", &mut problems) },
            pnlPendenteAtividade: Panel { id: handles::resolve(ui, root, "pnlPendenteAtividade", "Panel", &mut problems) },
            lytTextosAtividade: Layout { id: handles::resolve(ui, root, "lytTextosAtividade", "Layout", &mut problems) },
            lblTituloAtividade: Label { id: handles::resolve(ui, root, "lblTituloAtividade", "Label", &mut problems) },
            lblOndeAtividade: Label { id: handles::resolve(ui, root, "lblOndeAtividade", "Label", &mut problems) },
            lblPreviaAtividade: Label { id: handles::resolve(ui, root, "lblPreviaAtividade", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAtividades não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAtividadesComponents {
            form: instance.form,
            pnlCabecalhoAtividades: instance.pnlCabecalhoAtividades,
            lblTituloAtividades: instance.lblTituloAtividades,
            pnlDivisorAtividades: instance.pnlDivisorAtividades,
            pnlEstadoAtividades: instance.pnlEstadoAtividades,
            lstAtividades: instance.lstAtividades,
            pnlLinhaAtividade: instance.pnlLinhaAtividade,
            pnlDiaAtividade: instance.pnlDiaAtividade,
            lblDiaAtividade: instance.lblDiaAtividade,
            pnlAtividade: instance.pnlAtividade,
            lytAvatarAtividade: instance.lytAvatarAtividade,
            lytFotoAtividade: instance.lytFotoAtividade,
            pnlSeloAtividade: instance.pnlSeloAtividade,
            lblSeloAtividade: instance.lblSeloAtividade,
            lytConcluirAtividade: instance.lytConcluirAtividade,
            btnConcluirAtividade: instance.btnConcluirAtividade,
            lytLadoAtividade: instance.lytLadoAtividade,
            lblHoraAtividade: instance.lblHoraAtividade,
            lytPendenteAtividade: instance.lytPendenteAtividade,
            pnlPendenteAtividade: instance.pnlPendenteAtividade,
            lytTextosAtividade: instance.lytTextosAtividade,
            lblTituloAtividade: instance.lblTituloAtividade,
            lblOndeAtividade: instance.lblOndeAtividade,
            lblPreviaAtividade: instance.lblPreviaAtividade,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAtividades aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAtividades chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAtividadesComponents> {
        ui.form_components(ui.find_path("frmAtividades")?)
    }

    /// Cria o frmAtividades (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAtividades")
    }

    /// Cria mais um frmAtividades dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAtividades`, `frmAtividades2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAtividadesComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAtividades")?;
        let name = ui.free_name_in(parent, "frmAtividades");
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

    /// Os componentes de uma instância do frmAtividades (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAtividadesComponents> {
        ui.form_components(root)
    }

    /// O frmAtividades aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAtividades, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAtividades> {
        ui.form_instance(ui.find_path("frmAtividades")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAtividades> {
        let form = ui.find_path("frmAtividades")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnConcluirAtividade" => Some(self.btnConcluirAtividade),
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
            "lblTituloAtividades" => Some(self.lblTituloAtividades),
            "lblDiaAtividade" => Some(self.lblDiaAtividade),
            "lblSeloAtividade" => Some(self.lblSeloAtividade),
            "lblHoraAtividade" => Some(self.lblHoraAtividade),
            "lblTituloAtividade" => Some(self.lblTituloAtividade),
            "lblOndeAtividade" => Some(self.lblOndeAtividade),
            "lblPreviaAtividade" => Some(self.lblPreviaAtividade),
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
            "lytAvatarAtividade" => Some(self.lytAvatarAtividade),
            "lytFotoAtividade" => Some(self.lytFotoAtividade),
            "lytConcluirAtividade" => Some(self.lytConcluirAtividade),
            "lytLadoAtividade" => Some(self.lytLadoAtividade),
            "lytPendenteAtividade" => Some(self.lytPendenteAtividade),
            "lytTextosAtividade" => Some(self.lytTextosAtividade),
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
            "pnlCabecalhoAtividades" => Some(self.pnlCabecalhoAtividades),
            "pnlDivisorAtividades" => Some(self.pnlDivisorAtividades),
            "pnlEstadoAtividades" => Some(self.pnlEstadoAtividades),
            "pnlLinhaAtividade" => Some(self.pnlLinhaAtividade),
            "pnlDiaAtividade" => Some(self.pnlDiaAtividade),
            "pnlAtividade" => Some(self.pnlAtividade),
            "pnlSeloAtividade" => Some(self.pnlSeloAtividade),
            "pnlPendenteAtividade" => Some(self.pnlPendenteAtividade),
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
            "lstAtividades" => Some(self.lstAtividades),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

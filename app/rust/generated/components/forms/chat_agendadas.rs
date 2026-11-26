
/// O form frmAgendadas: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAgendadas {
    pub form: Form,
    pub lytCabecalhoAgendadas: Layout,
    pub btnFecharAgendadas: Button,
    pub lblTituloAgendadas: Label,
    pub pnlDivisorAgendadas: Panel,
    pub lstAgendadas: VirtualList,
    pub pnlLinhaAgendada: Panel,
    pub pnlDivisorAgendada: Panel,
    pub lytAgendada: Layout,
    pub icoAgendada: Icon,
    pub btnCancelarAgendada: Button,
    pub lytTextosAgendada: Layout,
    pub lblPrazoAgendada: Label,
    pub lblResumoAgendada: Label,
    pub data: super::chat_agendadas::Data,
}

/// Os componentes do frmAgendadas sem o estado, para o código fora dos handlers
/// (`FrmAgendadas::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAgendadasComponents {
    pub form: Form,
    pub lytCabecalhoAgendadas: Layout,
    pub btnFecharAgendadas: Button,
    pub lblTituloAgendadas: Label,
    pub pnlDivisorAgendadas: Panel,
    pub lstAgendadas: VirtualList,
    pub pnlLinhaAgendada: Panel,
    pub pnlDivisorAgendada: Panel,
    pub lytAgendada: Layout,
    pub icoAgendada: Icon,
    pub btnCancelarAgendada: Button,
    pub lytTextosAgendada: Layout,
    pub lblPrazoAgendada: Label,
    pub lblResumoAgendada: Label,
}

/// Uma linha do `lstAgendadas` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmAgendadasLstAgendadasRow {
    pub index: usize,
    pub pnlLinhaAgendada: Panel,
    pub pnlDivisorAgendada: Panel,
    pub lytAgendada: Layout,
    pub icoAgendada: Icon,
    pub btnCancelarAgendada: Button,
    pub lytTextosAgendada: Layout,
    pub lblPrazoAgendada: Label,
    pub lblResumoAgendada: Label,
}

impl FrmAgendadasComponents {
    /// A linha do item `index` do `lstAgendadas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAgendadas_row(&self, ui: &Ui, index: usize) -> Option<FrmAgendadasLstAgendadasRow> {
        Some(FrmAgendadasLstAgendadasRow {
            index,
            pnlLinhaAgendada: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.pnlLinhaAgendada.id)? },
            pnlDivisorAgendada: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.pnlDivisorAgendada.id)? },
            lytAgendada: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lytAgendada.id)? },
            icoAgendada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.icoAgendada.id)? },
            btnCancelarAgendada: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.btnCancelarAgendada.id)? },
            lytTextosAgendada: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lytTextosAgendada.id)? },
            lblPrazoAgendada: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lblPrazoAgendada.id)? },
            lblResumoAgendada: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lblResumoAgendada.id)? },
        })
    }

    /// A linha do `lstAgendadas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAgendadas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAgendadasLstAgendadasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAgendadas.id, component)?;
        self.lstAgendadas_row(ui, index)
    }

}

impl std::ops::Deref for FrmAgendadas {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAgendadas {
    /// A linha do item `index` do `lstAgendadas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAgendadas_row(&self, ui: &Ui, index: usize) -> Option<FrmAgendadasLstAgendadasRow> {
        Some(FrmAgendadasLstAgendadasRow {
            index,
            pnlLinhaAgendada: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.pnlLinhaAgendada.id)? },
            pnlDivisorAgendada: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.pnlDivisorAgendada.id)? },
            lytAgendada: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lytAgendada.id)? },
            icoAgendada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.icoAgendada.id)? },
            btnCancelarAgendada: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.btnCancelarAgendada.id)? },
            lytTextosAgendada: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lytTextosAgendada.id)? },
            lblPrazoAgendada: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lblPrazoAgendada.id)? },
            lblResumoAgendada: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAgendadas.id, index, self.lblResumoAgendada.id)? },
        })
    }

    /// A linha do `lstAgendadas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAgendadas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAgendadasLstAgendadasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAgendadas.id, component)?;
        self.lstAgendadas_row(ui, index)
    }

    /// Monta a instância de um frmAgendadas recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoAgendadas: Layout { id: handles::resolve(ui, root, "lytCabecalhoAgendadas", "Layout", &mut problems) },
            btnFecharAgendadas: Button { id: handles::resolve(ui, root, "btnFecharAgendadas", "Button", &mut problems) },
            lblTituloAgendadas: Label { id: handles::resolve(ui, root, "lblTituloAgendadas", "Label", &mut problems) },
            pnlDivisorAgendadas: Panel { id: handles::resolve(ui, root, "pnlDivisorAgendadas", "Panel", &mut problems) },
            lstAgendadas: VirtualList { id: handles::resolve(ui, root, "lstAgendadas", "VirtualList", &mut problems) },
            pnlLinhaAgendada: Panel { id: handles::resolve(ui, root, "pnlLinhaAgendada", "Panel", &mut problems) },
            pnlDivisorAgendada: Panel { id: handles::resolve(ui, root, "pnlDivisorAgendada", "Panel", &mut problems) },
            lytAgendada: Layout { id: handles::resolve(ui, root, "lytAgendada", "Layout", &mut problems) },
            icoAgendada: Icon { id: handles::resolve(ui, root, "icoAgendada", "Icon", &mut problems) },
            btnCancelarAgendada: Button { id: handles::resolve(ui, root, "btnCancelarAgendada", "Button", &mut problems) },
            lytTextosAgendada: Layout { id: handles::resolve(ui, root, "lytTextosAgendada", "Layout", &mut problems) },
            lblPrazoAgendada: Label { id: handles::resolve(ui, root, "lblPrazoAgendada", "Label", &mut problems) },
            lblResumoAgendada: Label { id: handles::resolve(ui, root, "lblResumoAgendada", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAgendadas não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAgendadasComponents {
            form: instance.form,
            lytCabecalhoAgendadas: instance.lytCabecalhoAgendadas,
            btnFecharAgendadas: instance.btnFecharAgendadas,
            lblTituloAgendadas: instance.lblTituloAgendadas,
            pnlDivisorAgendadas: instance.pnlDivisorAgendadas,
            lstAgendadas: instance.lstAgendadas,
            pnlLinhaAgendada: instance.pnlLinhaAgendada,
            pnlDivisorAgendada: instance.pnlDivisorAgendada,
            lytAgendada: instance.lytAgendada,
            icoAgendada: instance.icoAgendada,
            btnCancelarAgendada: instance.btnCancelarAgendada,
            lytTextosAgendada: instance.lytTextosAgendada,
            lblPrazoAgendada: instance.lblPrazoAgendada,
            lblResumoAgendada: instance.lblResumoAgendada,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAgendadas aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAgendadas chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAgendadasComponents> {
        ui.form_components(ui.find_path("frmAgendadas")?)
    }

    /// Cria o frmAgendadas (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAgendadas")
    }

    /// Cria mais um frmAgendadas dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAgendadas`, `frmAgendadas2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAgendadasComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAgendadas")?;
        let name = ui.free_name_in(parent, "frmAgendadas");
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

    /// Os componentes de uma instância do frmAgendadas (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAgendadasComponents> {
        ui.form_components(root)
    }

    /// O frmAgendadas aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAgendadas, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAgendadas> {
        ui.form_instance(ui.find_path("frmAgendadas")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAgendadas> {
        let form = ui.find_path("frmAgendadas")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharAgendadas" => Some(self.btnFecharAgendadas),
            "btnCancelarAgendada" => Some(self.btnCancelarAgendada),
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
            "icoAgendada" => Some(self.icoAgendada),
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
            "lblTituloAgendadas" => Some(self.lblTituloAgendadas),
            "lblPrazoAgendada" => Some(self.lblPrazoAgendada),
            "lblResumoAgendada" => Some(self.lblResumoAgendada),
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
            "lytCabecalhoAgendadas" => Some(self.lytCabecalhoAgendadas),
            "lytAgendada" => Some(self.lytAgendada),
            "lytTextosAgendada" => Some(self.lytTextosAgendada),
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
            "pnlDivisorAgendadas" => Some(self.pnlDivisorAgendadas),
            "pnlLinhaAgendada" => Some(self.pnlLinhaAgendada),
            "pnlDivisorAgendada" => Some(self.pnlDivisorAgendada),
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
            "lstAgendadas" => Some(self.lstAgendadas),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

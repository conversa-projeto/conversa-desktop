
/// O form frmResumoConversa: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmResumoConversa {
    pub form: Form,
    pub lytCabecalhoResumo: Layout,
    pub btnFecharResumo: Button,
    pub icnResumo: Icon,
    pub lblTituloResumo: Label,
    pub lytPeriodos: Layout,
    pub btnResumir: Button,
    pub btnPeriodo24h: Button,
    pub btnPeriodo7d: Button,
    pub btnPeriodo30d: Button,
    pub btnPeriodoRecentes: Button,
    pub pnlDivisorResumo: Panel,
    pub lblAvisoIa: Label,
    pub lytResumindo: Layout,
    pub lblResumindo: Label,
    pub lblPodeLevar: Label,
    pub lblErroResumo: Label,
    pub lblVazioResumo: Label,
    pub lblGeradoEm: Label,
    pub lstAssuntos: VirtualList,
    pub pnlLinhaAssunto: Panel,
    pub pnlAssunto: Panel,
    pub lblTituloAssunto: Label,
    pub lblResumoAssunto: Label,
    pub lblPendenciasAssunto: Label,
    pub lytVerNaConversa: Layout,
    pub btnVerNaConversa: Button,
    pub data: super::chat_resumo_conversa::Data,
}

/// Os componentes do frmResumoConversa sem o estado, para o código fora dos handlers
/// (`FrmResumoConversa::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmResumoConversaComponents {
    pub form: Form,
    pub lytCabecalhoResumo: Layout,
    pub btnFecharResumo: Button,
    pub icnResumo: Icon,
    pub lblTituloResumo: Label,
    pub lytPeriodos: Layout,
    pub btnResumir: Button,
    pub btnPeriodo24h: Button,
    pub btnPeriodo7d: Button,
    pub btnPeriodo30d: Button,
    pub btnPeriodoRecentes: Button,
    pub pnlDivisorResumo: Panel,
    pub lblAvisoIa: Label,
    pub lytResumindo: Layout,
    pub lblResumindo: Label,
    pub lblPodeLevar: Label,
    pub lblErroResumo: Label,
    pub lblVazioResumo: Label,
    pub lblGeradoEm: Label,
    pub lstAssuntos: VirtualList,
    pub pnlLinhaAssunto: Panel,
    pub pnlAssunto: Panel,
    pub lblTituloAssunto: Label,
    pub lblResumoAssunto: Label,
    pub lblPendenciasAssunto: Label,
    pub lytVerNaConversa: Layout,
    pub btnVerNaConversa: Button,
}

/// Uma linha do `lstAssuntos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmResumoConversaLstAssuntosRow {
    pub index: usize,
    pub pnlLinhaAssunto: Panel,
    pub pnlAssunto: Panel,
    pub lblTituloAssunto: Label,
    pub lblResumoAssunto: Label,
    pub lblPendenciasAssunto: Label,
    pub lytVerNaConversa: Layout,
    pub btnVerNaConversa: Button,
}

impl FrmResumoConversaComponents {
    /// A linha do item `index` do `lstAssuntos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAssuntos_row(&self, ui: &Ui, index: usize) -> Option<FrmResumoConversaLstAssuntosRow> {
        Some(FrmResumoConversaLstAssuntosRow {
            index,
            pnlLinhaAssunto: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.pnlLinhaAssunto.id)? },
            pnlAssunto: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.pnlAssunto.id)? },
            lblTituloAssunto: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lblTituloAssunto.id)? },
            lblResumoAssunto: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lblResumoAssunto.id)? },
            lblPendenciasAssunto: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lblPendenciasAssunto.id)? },
            lytVerNaConversa: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lytVerNaConversa.id)? },
            btnVerNaConversa: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.btnVerNaConversa.id)? },
        })
    }

    /// A linha do `lstAssuntos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAssuntos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmResumoConversaLstAssuntosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAssuntos.id, component)?;
        self.lstAssuntos_row(ui, index)
    }

}

impl std::ops::Deref for FrmResumoConversa {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmResumoConversa {
    /// A linha do item `index` do `lstAssuntos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAssuntos_row(&self, ui: &Ui, index: usize) -> Option<FrmResumoConversaLstAssuntosRow> {
        Some(FrmResumoConversaLstAssuntosRow {
            index,
            pnlLinhaAssunto: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.pnlLinhaAssunto.id)? },
            pnlAssunto: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.pnlAssunto.id)? },
            lblTituloAssunto: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lblTituloAssunto.id)? },
            lblResumoAssunto: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lblResumoAssunto.id)? },
            lblPendenciasAssunto: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lblPendenciasAssunto.id)? },
            lytVerNaConversa: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.lytVerNaConversa.id)? },
            btnVerNaConversa: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAssuntos.id, index, self.btnVerNaConversa.id)? },
        })
    }

    /// A linha do `lstAssuntos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAssuntos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmResumoConversaLstAssuntosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAssuntos.id, component)?;
        self.lstAssuntos_row(ui, index)
    }

    /// Monta a instância de um frmResumoConversa recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoResumo: Layout { id: handles::resolve(ui, root, "lytCabecalhoResumo", "Layout", &mut problems) },
            btnFecharResumo: Button { id: handles::resolve(ui, root, "btnFecharResumo", "Button", &mut problems) },
            icnResumo: Icon { id: handles::resolve(ui, root, "icnResumo", "Icon", &mut problems) },
            lblTituloResumo: Label { id: handles::resolve(ui, root, "lblTituloResumo", "Label", &mut problems) },
            lytPeriodos: Layout { id: handles::resolve(ui, root, "lytPeriodos", "Layout", &mut problems) },
            btnResumir: Button { id: handles::resolve(ui, root, "btnResumir", "Button", &mut problems) },
            btnPeriodo24h: Button { id: handles::resolve(ui, root, "btnPeriodo24h", "Button", &mut problems) },
            btnPeriodo7d: Button { id: handles::resolve(ui, root, "btnPeriodo7d", "Button", &mut problems) },
            btnPeriodo30d: Button { id: handles::resolve(ui, root, "btnPeriodo30d", "Button", &mut problems) },
            btnPeriodoRecentes: Button { id: handles::resolve(ui, root, "btnPeriodoRecentes", "Button", &mut problems) },
            pnlDivisorResumo: Panel { id: handles::resolve(ui, root, "pnlDivisorResumo", "Panel", &mut problems) },
            lblAvisoIa: Label { id: handles::resolve(ui, root, "lblAvisoIa", "Label", &mut problems) },
            lytResumindo: Layout { id: handles::resolve(ui, root, "lytResumindo", "Layout", &mut problems) },
            lblResumindo: Label { id: handles::resolve(ui, root, "lblResumindo", "Label", &mut problems) },
            lblPodeLevar: Label { id: handles::resolve(ui, root, "lblPodeLevar", "Label", &mut problems) },
            lblErroResumo: Label { id: handles::resolve(ui, root, "lblErroResumo", "Label", &mut problems) },
            lblVazioResumo: Label { id: handles::resolve(ui, root, "lblVazioResumo", "Label", &mut problems) },
            lblGeradoEm: Label { id: handles::resolve(ui, root, "lblGeradoEm", "Label", &mut problems) },
            lstAssuntos: VirtualList { id: handles::resolve(ui, root, "lstAssuntos", "VirtualList", &mut problems) },
            pnlLinhaAssunto: Panel { id: handles::resolve(ui, root, "pnlLinhaAssunto", "Panel", &mut problems) },
            pnlAssunto: Panel { id: handles::resolve(ui, root, "pnlAssunto", "Panel", &mut problems) },
            lblTituloAssunto: Label { id: handles::resolve(ui, root, "lblTituloAssunto", "Label", &mut problems) },
            lblResumoAssunto: Label { id: handles::resolve(ui, root, "lblResumoAssunto", "Label", &mut problems) },
            lblPendenciasAssunto: Label { id: handles::resolve(ui, root, "lblPendenciasAssunto", "Label", &mut problems) },
            lytVerNaConversa: Layout { id: handles::resolve(ui, root, "lytVerNaConversa", "Layout", &mut problems) },
            btnVerNaConversa: Button { id: handles::resolve(ui, root, "btnVerNaConversa", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmResumoConversa não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmResumoConversaComponents {
            form: instance.form,
            lytCabecalhoResumo: instance.lytCabecalhoResumo,
            btnFecharResumo: instance.btnFecharResumo,
            icnResumo: instance.icnResumo,
            lblTituloResumo: instance.lblTituloResumo,
            lytPeriodos: instance.lytPeriodos,
            btnResumir: instance.btnResumir,
            btnPeriodo24h: instance.btnPeriodo24h,
            btnPeriodo7d: instance.btnPeriodo7d,
            btnPeriodo30d: instance.btnPeriodo30d,
            btnPeriodoRecentes: instance.btnPeriodoRecentes,
            pnlDivisorResumo: instance.pnlDivisorResumo,
            lblAvisoIa: instance.lblAvisoIa,
            lytResumindo: instance.lytResumindo,
            lblResumindo: instance.lblResumindo,
            lblPodeLevar: instance.lblPodeLevar,
            lblErroResumo: instance.lblErroResumo,
            lblVazioResumo: instance.lblVazioResumo,
            lblGeradoEm: instance.lblGeradoEm,
            lstAssuntos: instance.lstAssuntos,
            pnlLinhaAssunto: instance.pnlLinhaAssunto,
            pnlAssunto: instance.pnlAssunto,
            lblTituloAssunto: instance.lblTituloAssunto,
            lblResumoAssunto: instance.lblResumoAssunto,
            lblPendenciasAssunto: instance.lblPendenciasAssunto,
            lytVerNaConversa: instance.lytVerNaConversa,
            btnVerNaConversa: instance.btnVerNaConversa,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmResumoConversa aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmResumoConversa chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmResumoConversaComponents> {
        ui.form_components(ui.find_path("frmResumoConversa")?)
    }

    /// Cria o frmResumoConversa (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmResumoConversa")
    }

    /// Cria mais um frmResumoConversa dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmResumoConversa`, `frmResumoConversa2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmResumoConversaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmResumoConversa")?;
        let name = ui.free_name_in(parent, "frmResumoConversa");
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

    /// Os componentes de uma instância do frmResumoConversa (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmResumoConversaComponents> {
        ui.form_components(root)
    }

    /// O frmResumoConversa aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmResumoConversa, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmResumoConversa> {
        ui.form_instance(ui.find_path("frmResumoConversa")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmResumoConversa> {
        let form = ui.find_path("frmResumoConversa")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharResumo" => Some(self.btnFecharResumo),
            "btnResumir" => Some(self.btnResumir),
            "btnPeriodo24h" => Some(self.btnPeriodo24h),
            "btnPeriodo7d" => Some(self.btnPeriodo7d),
            "btnPeriodo30d" => Some(self.btnPeriodo30d),
            "btnPeriodoRecentes" => Some(self.btnPeriodoRecentes),
            "btnVerNaConversa" => Some(self.btnVerNaConversa),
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
            "icnResumo" => Some(self.icnResumo),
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
            "lblTituloResumo" => Some(self.lblTituloResumo),
            "lblAvisoIa" => Some(self.lblAvisoIa),
            "lblResumindo" => Some(self.lblResumindo),
            "lblPodeLevar" => Some(self.lblPodeLevar),
            "lblErroResumo" => Some(self.lblErroResumo),
            "lblVazioResumo" => Some(self.lblVazioResumo),
            "lblGeradoEm" => Some(self.lblGeradoEm),
            "lblTituloAssunto" => Some(self.lblTituloAssunto),
            "lblResumoAssunto" => Some(self.lblResumoAssunto),
            "lblPendenciasAssunto" => Some(self.lblPendenciasAssunto),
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
            "lytCabecalhoResumo" => Some(self.lytCabecalhoResumo),
            "lytPeriodos" => Some(self.lytPeriodos),
            "lytResumindo" => Some(self.lytResumindo),
            "lytVerNaConversa" => Some(self.lytVerNaConversa),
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
            "pnlDivisorResumo" => Some(self.pnlDivisorResumo),
            "pnlLinhaAssunto" => Some(self.pnlLinhaAssunto),
            "pnlAssunto" => Some(self.pnlAssunto),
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
            "lstAssuntos" => Some(self.lstAssuntos),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

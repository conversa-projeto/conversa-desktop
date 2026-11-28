
/// O form frmChamadas: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmChamadas {
    pub form: Form,
    pub pnlCabecalhoHistorico: Panel,
    pub lblTituloHistorico: Label,
    pub lytFiltroHistorico: Layout,
    pub btnTodas: Button,
    pub btnPerdidas: Button,
    pub lytBuscaHistorico: Layout,
    pub edtBuscaHistorico: Edit,
    pub dteDe: DateEdit,
    pub dteAte: DateEdit,
    pub pnlDivisorHistorico: Panel,
    pub pnlEstadoHistorico: Panel,
    pub lstHistorico: VirtualList,
    pub pnlLinhaHistorico: Panel,
    pub pnlDiaHistorico: Panel,
    pub lblDiaHistorico: Label,
    pub pnlChamadaHistorico: Panel,
    pub lytAvatarHistorico: Layout,
    pub btnLigarNovamente: Button,
    pub btnVerChatHistorico: Button,
    pub lytTextosHistorico: Layout,
    pub lytNomeHistorico: Layout,
    pub icnSetaHistorico: Icon,
    pub lblHoraHistorico: Label,
    pub lblNomeHistorico: Label,
    pub lblDetalheHistorico: Label,
    pub pnlChatHistorico: Panel,
    pub lblChatHistorico: Label,
    pub lblAbrirChatCompletoHistorico: Label,
    pub data: super::chamadas_chamadas::Data,
}

/// Os componentes do frmChamadas sem o estado, para o código fora dos handlers
/// (`FrmChamadas::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmChamadasComponents {
    pub form: Form,
    pub pnlCabecalhoHistorico: Panel,
    pub lblTituloHistorico: Label,
    pub lytFiltroHistorico: Layout,
    pub btnTodas: Button,
    pub btnPerdidas: Button,
    pub lytBuscaHistorico: Layout,
    pub edtBuscaHistorico: Edit,
    pub dteDe: DateEdit,
    pub dteAte: DateEdit,
    pub pnlDivisorHistorico: Panel,
    pub pnlEstadoHistorico: Panel,
    pub lstHistorico: VirtualList,
    pub pnlLinhaHistorico: Panel,
    pub pnlDiaHistorico: Panel,
    pub lblDiaHistorico: Label,
    pub pnlChamadaHistorico: Panel,
    pub lytAvatarHistorico: Layout,
    pub btnLigarNovamente: Button,
    pub btnVerChatHistorico: Button,
    pub lytTextosHistorico: Layout,
    pub lytNomeHistorico: Layout,
    pub icnSetaHistorico: Icon,
    pub lblHoraHistorico: Label,
    pub lblNomeHistorico: Label,
    pub lblDetalheHistorico: Label,
    pub pnlChatHistorico: Panel,
    pub lblChatHistorico: Label,
    pub lblAbrirChatCompletoHistorico: Label,
}

/// Uma linha do `lstHistorico` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmChamadasLstHistoricoRow {
    pub index: usize,
    pub pnlLinhaHistorico: Panel,
    pub pnlDiaHistorico: Panel,
    pub lblDiaHistorico: Label,
    pub pnlChamadaHistorico: Panel,
    pub lytAvatarHistorico: Layout,
    pub btnLigarNovamente: Button,
    pub btnVerChatHistorico: Button,
    pub lytTextosHistorico: Layout,
    pub lytNomeHistorico: Layout,
    pub icnSetaHistorico: Icon,
    pub lblHoraHistorico: Label,
    pub lblNomeHistorico: Label,
    pub lblDetalheHistorico: Label,
    pub pnlChatHistorico: Panel,
    pub lblChatHistorico: Label,
    pub lblAbrirChatCompletoHistorico: Label,
}

impl FrmChamadasComponents {
    /// A linha do item `index` do `lstHistorico` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstHistorico_row(&self, ui: &Ui, index: usize) -> Option<FrmChamadasLstHistoricoRow> {
        Some(FrmChamadasLstHistoricoRow {
            index,
            pnlLinhaHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlLinhaHistorico.id)? },
            pnlDiaHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlDiaHistorico.id)? },
            lblDiaHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblDiaHistorico.id)? },
            pnlChamadaHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlChamadaHistorico.id)? },
            lytAvatarHistorico: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lytAvatarHistorico.id)? },
            btnLigarNovamente: Button { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.btnLigarNovamente.id)? },
            btnVerChatHistorico: Button { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.btnVerChatHistorico.id)? },
            lytTextosHistorico: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lytTextosHistorico.id)? },
            lytNomeHistorico: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lytNomeHistorico.id)? },
            icnSetaHistorico: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.icnSetaHistorico.id)? },
            lblHoraHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblHoraHistorico.id)? },
            lblNomeHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblNomeHistorico.id)? },
            lblDetalheHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblDetalheHistorico.id)? },
            pnlChatHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlChatHistorico.id)? },
            lblChatHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblChatHistorico.id)? },
            lblAbrirChatCompletoHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblAbrirChatCompletoHistorico.id)? },
        })
    }

    /// A linha do `lstHistorico` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstHistorico_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmChamadasLstHistoricoRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstHistorico.id, component)?;
        self.lstHistorico_row(ui, index)
    }

}

impl std::ops::Deref for FrmChamadas {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmChamadas {
    /// A linha do item `index` do `lstHistorico` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstHistorico_row(&self, ui: &Ui, index: usize) -> Option<FrmChamadasLstHistoricoRow> {
        Some(FrmChamadasLstHistoricoRow {
            index,
            pnlLinhaHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlLinhaHistorico.id)? },
            pnlDiaHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlDiaHistorico.id)? },
            lblDiaHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblDiaHistorico.id)? },
            pnlChamadaHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlChamadaHistorico.id)? },
            lytAvatarHistorico: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lytAvatarHistorico.id)? },
            btnLigarNovamente: Button { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.btnLigarNovamente.id)? },
            btnVerChatHistorico: Button { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.btnVerChatHistorico.id)? },
            lytTextosHistorico: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lytTextosHistorico.id)? },
            lytNomeHistorico: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lytNomeHistorico.id)? },
            icnSetaHistorico: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.icnSetaHistorico.id)? },
            lblHoraHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblHoraHistorico.id)? },
            lblNomeHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblNomeHistorico.id)? },
            lblDetalheHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblDetalheHistorico.id)? },
            pnlChatHistorico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.pnlChatHistorico.id)? },
            lblChatHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblChatHistorico.id)? },
            lblAbrirChatCompletoHistorico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstHistorico.id, index, self.lblAbrirChatCompletoHistorico.id)? },
        })
    }

    /// A linha do `lstHistorico` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstHistorico_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmChamadasLstHistoricoRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstHistorico.id, component)?;
        self.lstHistorico_row(ui, index)
    }

    /// Monta a instância de um frmChamadas recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCabecalhoHistorico: Panel { id: handles::resolve(ui, root, "pnlCabecalhoHistorico", "Panel", &mut problems) },
            lblTituloHistorico: Label { id: handles::resolve(ui, root, "lblTituloHistorico", "Label", &mut problems) },
            lytFiltroHistorico: Layout { id: handles::resolve(ui, root, "lytFiltroHistorico", "Layout", &mut problems) },
            btnTodas: Button { id: handles::resolve(ui, root, "btnTodas", "Button", &mut problems) },
            btnPerdidas: Button { id: handles::resolve(ui, root, "btnPerdidas", "Button", &mut problems) },
            lytBuscaHistorico: Layout { id: handles::resolve(ui, root, "lytBuscaHistorico", "Layout", &mut problems) },
            edtBuscaHistorico: Edit { id: handles::resolve(ui, root, "edtBuscaHistorico", "Edit", &mut problems) },
            dteDe: DateEdit { id: handles::resolve(ui, root, "dteDe", "DateEdit", &mut problems) },
            dteAte: DateEdit { id: handles::resolve(ui, root, "dteAte", "DateEdit", &mut problems) },
            pnlDivisorHistorico: Panel { id: handles::resolve(ui, root, "pnlDivisorHistorico", "Panel", &mut problems) },
            pnlEstadoHistorico: Panel { id: handles::resolve(ui, root, "pnlEstadoHistorico", "Panel", &mut problems) },
            lstHistorico: VirtualList { id: handles::resolve(ui, root, "lstHistorico", "VirtualList", &mut problems) },
            pnlLinhaHistorico: Panel { id: handles::resolve(ui, root, "pnlLinhaHistorico", "Panel", &mut problems) },
            pnlDiaHistorico: Panel { id: handles::resolve(ui, root, "pnlDiaHistorico", "Panel", &mut problems) },
            lblDiaHistorico: Label { id: handles::resolve(ui, root, "lblDiaHistorico", "Label", &mut problems) },
            pnlChamadaHistorico: Panel { id: handles::resolve(ui, root, "pnlChamadaHistorico", "Panel", &mut problems) },
            lytAvatarHistorico: Layout { id: handles::resolve(ui, root, "lytAvatarHistorico", "Layout", &mut problems) },
            btnLigarNovamente: Button { id: handles::resolve(ui, root, "btnLigarNovamente", "Button", &mut problems) },
            btnVerChatHistorico: Button { id: handles::resolve(ui, root, "btnVerChatHistorico", "Button", &mut problems) },
            lytTextosHistorico: Layout { id: handles::resolve(ui, root, "lytTextosHistorico", "Layout", &mut problems) },
            lytNomeHistorico: Layout { id: handles::resolve(ui, root, "lytNomeHistorico", "Layout", &mut problems) },
            icnSetaHistorico: Icon { id: handles::resolve(ui, root, "icnSetaHistorico", "Icon", &mut problems) },
            lblHoraHistorico: Label { id: handles::resolve(ui, root, "lblHoraHistorico", "Label", &mut problems) },
            lblNomeHistorico: Label { id: handles::resolve(ui, root, "lblNomeHistorico", "Label", &mut problems) },
            lblDetalheHistorico: Label { id: handles::resolve(ui, root, "lblDetalheHistorico", "Label", &mut problems) },
            pnlChatHistorico: Panel { id: handles::resolve(ui, root, "pnlChatHistorico", "Panel", &mut problems) },
            lblChatHistorico: Label { id: handles::resolve(ui, root, "lblChatHistorico", "Label", &mut problems) },
            lblAbrirChatCompletoHistorico: Label { id: handles::resolve(ui, root, "lblAbrirChatCompletoHistorico", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmChamadas não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmChamadasComponents {
            form: instance.form,
            pnlCabecalhoHistorico: instance.pnlCabecalhoHistorico,
            lblTituloHistorico: instance.lblTituloHistorico,
            lytFiltroHistorico: instance.lytFiltroHistorico,
            btnTodas: instance.btnTodas,
            btnPerdidas: instance.btnPerdidas,
            lytBuscaHistorico: instance.lytBuscaHistorico,
            edtBuscaHistorico: instance.edtBuscaHistorico,
            dteDe: instance.dteDe,
            dteAte: instance.dteAte,
            pnlDivisorHistorico: instance.pnlDivisorHistorico,
            pnlEstadoHistorico: instance.pnlEstadoHistorico,
            lstHistorico: instance.lstHistorico,
            pnlLinhaHistorico: instance.pnlLinhaHistorico,
            pnlDiaHistorico: instance.pnlDiaHistorico,
            lblDiaHistorico: instance.lblDiaHistorico,
            pnlChamadaHistorico: instance.pnlChamadaHistorico,
            lytAvatarHistorico: instance.lytAvatarHistorico,
            btnLigarNovamente: instance.btnLigarNovamente,
            btnVerChatHistorico: instance.btnVerChatHistorico,
            lytTextosHistorico: instance.lytTextosHistorico,
            lytNomeHistorico: instance.lytNomeHistorico,
            icnSetaHistorico: instance.icnSetaHistorico,
            lblHoraHistorico: instance.lblHoraHistorico,
            lblNomeHistorico: instance.lblNomeHistorico,
            lblDetalheHistorico: instance.lblDetalheHistorico,
            pnlChatHistorico: instance.pnlChatHistorico,
            lblChatHistorico: instance.lblChatHistorico,
            lblAbrirChatCompletoHistorico: instance.lblAbrirChatCompletoHistorico,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmChamadas aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmChamadas chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmChamadasComponents> {
        ui.form_components(ui.find_path("frmChamadas")?)
    }

    /// Cria o frmChamadas (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmChamadas")
    }

    /// Cria mais um frmChamadas dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmChamadas`, `frmChamadas2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmChamadasComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmChamadas")?;
        let name = ui.free_name_in(parent, "frmChamadas");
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

    /// Os componentes de uma instância do frmChamadas (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmChamadasComponents> {
        ui.form_components(root)
    }

    /// O frmChamadas aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmChamadas, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmChamadas> {
        ui.form_instance(ui.find_path("frmChamadas")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmChamadas> {
        let form = ui.find_path("frmChamadas")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnTodas" => Some(self.btnTodas),
            "btnPerdidas" => Some(self.btnPerdidas),
            "btnLigarNovamente" => Some(self.btnLigarNovamente),
            "btnVerChatHistorico" => Some(self.btnVerChatHistorico),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O DateEdit deste form com o nome (`None` se não há um DateEdit com ele).
    pub fn find_date_edit(&self, name: &str) -> Option<DateEdit> {
        match name {
            "dteDe" => Some(self.dteDe),
            "dteAte" => Some(self.dteAte),
            _ => None,
        }
    }

    /// O DateEdit que disparou o evento (`None` se o `sender` não é um DateEdit deste form).
    pub fn sender_as_date_edit(&self, ui: &Ui, sender: ComponentId) -> Option<DateEdit> {
        self.find_date_edit(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtBuscaHistorico" => Some(self.edtBuscaHistorico),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icnSetaHistorico" => Some(self.icnSetaHistorico),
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
            "lblTituloHistorico" => Some(self.lblTituloHistorico),
            "lblDiaHistorico" => Some(self.lblDiaHistorico),
            "lblHoraHistorico" => Some(self.lblHoraHistorico),
            "lblNomeHistorico" => Some(self.lblNomeHistorico),
            "lblDetalheHistorico" => Some(self.lblDetalheHistorico),
            "lblChatHistorico" => Some(self.lblChatHistorico),
            "lblAbrirChatCompletoHistorico" => Some(self.lblAbrirChatCompletoHistorico),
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
            "lytFiltroHistorico" => Some(self.lytFiltroHistorico),
            "lytBuscaHistorico" => Some(self.lytBuscaHistorico),
            "lytAvatarHistorico" => Some(self.lytAvatarHistorico),
            "lytTextosHistorico" => Some(self.lytTextosHistorico),
            "lytNomeHistorico" => Some(self.lytNomeHistorico),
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
            "pnlCabecalhoHistorico" => Some(self.pnlCabecalhoHistorico),
            "pnlDivisorHistorico" => Some(self.pnlDivisorHistorico),
            "pnlEstadoHistorico" => Some(self.pnlEstadoHistorico),
            "pnlLinhaHistorico" => Some(self.pnlLinhaHistorico),
            "pnlDiaHistorico" => Some(self.pnlDiaHistorico),
            "pnlChamadaHistorico" => Some(self.pnlChamadaHistorico),
            "pnlChatHistorico" => Some(self.pnlChatHistorico),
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
            "lstHistorico" => Some(self.lstHistorico),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

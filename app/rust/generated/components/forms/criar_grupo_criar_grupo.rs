
/// O form frmCriarGrupo: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmCriarGrupo {
    pub form: Form,
    pub dlgImagem: OpenDialog,
    pub lblTitulo: Label,
    pub lytAvatarGrupo: Layout,
    pub lytAvatarDoGrupo: Layout,
    pub btnImagem: Button,
    pub btnEmoji: Button,
    pub btnRemoverAvatar: Button,
    pub pkrEmoji: EmojiPicker,
    pub lblNome: Label,
    pub edtNome: Edit,
    pub lblSelecionar: Label,
    pub edtFiltro: Edit,
    pub lytBotoes: Layout,
    pub btnCriar: Button,
    pub btnCancelar: Button,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub pnlMembros: Panel,
    pub lblNenhumContato: Label,
    pub lstMembros: VirtualList,
    pub pnlLinhaMembro: Panel,
    pub pnlDivisorMembro: Panel,
    pub pnlMembro: Panel,
    pub chkMembro: CheckBox,
    pub lytAvatarMembro: Layout,
    pub lblMembro: Label,
    pub data: super::criar_grupo_criar_grupo::Data,
}

/// Os componentes do frmCriarGrupo sem o estado, para o código fora dos handlers
/// (`FrmCriarGrupo::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmCriarGrupoComponents {
    pub form: Form,
    pub dlgImagem: OpenDialog,
    pub lblTitulo: Label,
    pub lytAvatarGrupo: Layout,
    pub lytAvatarDoGrupo: Layout,
    pub btnImagem: Button,
    pub btnEmoji: Button,
    pub btnRemoverAvatar: Button,
    pub pkrEmoji: EmojiPicker,
    pub lblNome: Label,
    pub edtNome: Edit,
    pub lblSelecionar: Label,
    pub edtFiltro: Edit,
    pub lytBotoes: Layout,
    pub btnCriar: Button,
    pub btnCancelar: Button,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub pnlMembros: Panel,
    pub lblNenhumContato: Label,
    pub lstMembros: VirtualList,
    pub pnlLinhaMembro: Panel,
    pub pnlDivisorMembro: Panel,
    pub pnlMembro: Panel,
    pub chkMembro: CheckBox,
    pub lytAvatarMembro: Layout,
    pub lblMembro: Label,
}

/// Uma linha do `lstMembros` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmCriarGrupoLstMembrosRow {
    pub index: usize,
    pub pnlLinhaMembro: Panel,
    pub pnlDivisorMembro: Panel,
    pub pnlMembro: Panel,
    pub chkMembro: CheckBox,
    pub lytAvatarMembro: Layout,
    pub lblMembro: Label,
}

impl FrmCriarGrupoComponents {
    /// A linha do item `index` do `lstMembros` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstMembros_row(&self, ui: &Ui, index: usize) -> Option<FrmCriarGrupoLstMembrosRow> {
        Some(FrmCriarGrupoLstMembrosRow {
            index,
            pnlLinhaMembro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlLinhaMembro.id)? },
            pnlDivisorMembro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlDivisorMembro.id)? },
            pnlMembro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlMembro.id)? },
            chkMembro: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.chkMembro.id)? },
            lytAvatarMembro: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lytAvatarMembro.id)? },
            lblMembro: Label { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lblMembro.id)? },
        })
    }

    /// A linha do `lstMembros` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstMembros_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmCriarGrupoLstMembrosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstMembros.id, component)?;
        self.lstMembros_row(ui, index)
    }

}

impl std::ops::Deref for FrmCriarGrupo {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmCriarGrupo {
    /// A linha do item `index` do `lstMembros` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstMembros_row(&self, ui: &Ui, index: usize) -> Option<FrmCriarGrupoLstMembrosRow> {
        Some(FrmCriarGrupoLstMembrosRow {
            index,
            pnlLinhaMembro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlLinhaMembro.id)? },
            pnlDivisorMembro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlDivisorMembro.id)? },
            pnlMembro: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlMembro.id)? },
            chkMembro: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.chkMembro.id)? },
            lytAvatarMembro: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lytAvatarMembro.id)? },
            lblMembro: Label { id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lblMembro.id)? },
        })
    }

    /// A linha do `lstMembros` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstMembros_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmCriarGrupoLstMembrosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstMembros.id, component)?;
        self.lstMembros_row(ui, index)
    }

    /// Monta a instância de um frmCriarGrupo recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgImagem: OpenDialog { id: handles::resolve(ui, root, "dlgImagem", "OpenDialog", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lytAvatarGrupo: Layout { id: handles::resolve(ui, root, "lytAvatarGrupo", "Layout", &mut problems) },
            lytAvatarDoGrupo: Layout { id: handles::resolve(ui, root, "lytAvatarDoGrupo", "Layout", &mut problems) },
            btnImagem: Button { id: handles::resolve(ui, root, "btnImagem", "Button", &mut problems) },
            btnEmoji: Button { id: handles::resolve(ui, root, "btnEmoji", "Button", &mut problems) },
            btnRemoverAvatar: Button { id: handles::resolve(ui, root, "btnRemoverAvatar", "Button", &mut problems) },
            pkrEmoji: EmojiPicker { id: handles::resolve(ui, root, "pkrEmoji", "EmojiPicker", &mut problems) },
            lblNome: Label { id: handles::resolve(ui, root, "lblNome", "Label", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            lblSelecionar: Label { id: handles::resolve(ui, root, "lblSelecionar", "Label", &mut problems) },
            edtFiltro: Edit { id: handles::resolve(ui, root, "edtFiltro", "Edit", &mut problems) },
            lytBotoes: Layout { id: handles::resolve(ui, root, "lytBotoes", "Layout", &mut problems) },
            btnCriar: Button { id: handles::resolve(ui, root, "btnCriar", "Button", &mut problems) },
            btnCancelar: Button { id: handles::resolve(ui, root, "btnCancelar", "Button", &mut problems) },
            pnlErro: Panel { id: handles::resolve(ui, root, "pnlErro", "Panel", &mut problems) },
            lblErro: Label { id: handles::resolve(ui, root, "lblErro", "Label", &mut problems) },
            pnlMembros: Panel { id: handles::resolve(ui, root, "pnlMembros", "Panel", &mut problems) },
            lblNenhumContato: Label { id: handles::resolve(ui, root, "lblNenhumContato", "Label", &mut problems) },
            lstMembros: VirtualList { id: handles::resolve(ui, root, "lstMembros", "VirtualList", &mut problems) },
            pnlLinhaMembro: Panel { id: handles::resolve(ui, root, "pnlLinhaMembro", "Panel", &mut problems) },
            pnlDivisorMembro: Panel { id: handles::resolve(ui, root, "pnlDivisorMembro", "Panel", &mut problems) },
            pnlMembro: Panel { id: handles::resolve(ui, root, "pnlMembro", "Panel", &mut problems) },
            chkMembro: CheckBox { id: handles::resolve(ui, root, "chkMembro", "CheckBox", &mut problems) },
            lytAvatarMembro: Layout { id: handles::resolve(ui, root, "lytAvatarMembro", "Layout", &mut problems) },
            lblMembro: Label { id: handles::resolve(ui, root, "lblMembro", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmCriarGrupo não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmCriarGrupoComponents {
            form: instance.form,
            dlgImagem: instance.dlgImagem,
            lblTitulo: instance.lblTitulo,
            lytAvatarGrupo: instance.lytAvatarGrupo,
            lytAvatarDoGrupo: instance.lytAvatarDoGrupo,
            btnImagem: instance.btnImagem,
            btnEmoji: instance.btnEmoji,
            btnRemoverAvatar: instance.btnRemoverAvatar,
            pkrEmoji: instance.pkrEmoji,
            lblNome: instance.lblNome,
            edtNome: instance.edtNome,
            lblSelecionar: instance.lblSelecionar,
            edtFiltro: instance.edtFiltro,
            lytBotoes: instance.lytBotoes,
            btnCriar: instance.btnCriar,
            btnCancelar: instance.btnCancelar,
            pnlErro: instance.pnlErro,
            lblErro: instance.lblErro,
            pnlMembros: instance.pnlMembros,
            lblNenhumContato: instance.lblNenhumContato,
            lstMembros: instance.lstMembros,
            pnlLinhaMembro: instance.pnlLinhaMembro,
            pnlDivisorMembro: instance.pnlDivisorMembro,
            pnlMembro: instance.pnlMembro,
            chkMembro: instance.chkMembro,
            lytAvatarMembro: instance.lytAvatarMembro,
            lblMembro: instance.lblMembro,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmCriarGrupo aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmCriarGrupo chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmCriarGrupoComponents> {
        ui.form_components(ui.find_path("frmCriarGrupo")?)
    }

    /// Cria o frmCriarGrupo (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmCriarGrupo")
    }

    /// Cria mais um frmCriarGrupo dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmCriarGrupo`, `frmCriarGrupo2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmCriarGrupoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmCriarGrupo")?;
        let name = ui.free_name_in(parent, "frmCriarGrupo");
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

    /// Os componentes de uma instância do frmCriarGrupo (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmCriarGrupoComponents> {
        ui.form_components(root)
    }

    /// O frmCriarGrupo aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmCriarGrupo, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmCriarGrupo> {
        ui.form_instance(ui.find_path("frmCriarGrupo")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmCriarGrupo> {
        let form = ui.find_path("frmCriarGrupo")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnImagem" => Some(self.btnImagem),
            "btnEmoji" => Some(self.btnEmoji),
            "btnRemoverAvatar" => Some(self.btnRemoverAvatar),
            "btnCriar" => Some(self.btnCriar),
            "btnCancelar" => Some(self.btnCancelar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkMembro" => Some(self.chkMembro),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNome" => Some(self.edtNome),
            "edtFiltro" => Some(self.edtFiltro),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O EmojiPicker deste form com o nome (`None` se não há um EmojiPicker com ele).
    pub fn find_emoji_picker(&self, name: &str) -> Option<EmojiPicker> {
        match name {
            "pkrEmoji" => Some(self.pkrEmoji),
            _ => None,
        }
    }

    /// O EmojiPicker que disparou o evento (`None` se o `sender` não é um EmojiPicker deste form).
    pub fn sender_as_emoji_picker(&self, ui: &Ui, sender: ComponentId) -> Option<EmojiPicker> {
        self.find_emoji_picker(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblNome" => Some(self.lblNome),
            "lblSelecionar" => Some(self.lblSelecionar),
            "lblErro" => Some(self.lblErro),
            "lblNenhumContato" => Some(self.lblNenhumContato),
            "lblMembro" => Some(self.lblMembro),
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
            "lytAvatarGrupo" => Some(self.lytAvatarGrupo),
            "lytAvatarDoGrupo" => Some(self.lytAvatarDoGrupo),
            "lytBotoes" => Some(self.lytBotoes),
            "lytAvatarMembro" => Some(self.lytAvatarMembro),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgImagem" => Some(self.dlgImagem),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlErro" => Some(self.pnlErro),
            "pnlMembros" => Some(self.pnlMembros),
            "pnlLinhaMembro" => Some(self.pnlLinhaMembro),
            "pnlDivisorMembro" => Some(self.pnlDivisorMembro),
            "pnlMembro" => Some(self.pnlMembro),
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
            "lstMembros" => Some(self.lstMembros),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

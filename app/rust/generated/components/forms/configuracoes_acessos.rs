
/// O form frmAcessos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAcessos {
    pub form: Form,
    pub lblCarregandoAcessos: Label,
    pub lytTopoAcessos: Layout,
    pub pnlModoAberto: Panel,
    pub lblModoAberto: Label,
    pub lblPropriasAcessos: Label,
    pub edtBuscaAcessos: Edit,
    pub pnlErroAcessos: Panel,
    pub lblErroAcessos: Label,
    pub lytEspacoAcessos: Layout,
    pub lblNinguemAcessos: Label,
    pub lstAcessos: VirtualList,
    pub pnlLinhaAcessos: Panel,
    pub pnlDivisorAcessos: Panel,
    pub pnlPessoaAcessos: Panel,
    pub icoAbrirPessoa: Icon,
    pub lblTotalAcessos: Label,
    pub lblDesdeAcessos: Label,
    pub lblEspacoAcessos: Label,
    pub bdgAdministracao: Badge,
    pub lytTextosPessoaAcessos: Layout,
    pub lytNomePessoaAcessos: Layout,
    pub lblNomeAcessos: Label,
    pub bdgBotAcessos: Badge,
    pub lblLoginAcessos: Label,
    pub lblGrupoAcessos: Label,
    pub lytPermissoesAcessos: Layout,
    pub chkPermissaoEsquerda: CheckBox,
    pub chkPermissaoDireita: CheckBox,
    pub data: super::configuracoes_acessos::Data,
}

/// Os componentes do frmAcessos sem o estado, para o código fora dos handlers
/// (`FrmAcessos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAcessosComponents {
    pub form: Form,
    pub lblCarregandoAcessos: Label,
    pub lytTopoAcessos: Layout,
    pub pnlModoAberto: Panel,
    pub lblModoAberto: Label,
    pub lblPropriasAcessos: Label,
    pub edtBuscaAcessos: Edit,
    pub pnlErroAcessos: Panel,
    pub lblErroAcessos: Label,
    pub lytEspacoAcessos: Layout,
    pub lblNinguemAcessos: Label,
    pub lstAcessos: VirtualList,
    pub pnlLinhaAcessos: Panel,
    pub pnlDivisorAcessos: Panel,
    pub pnlPessoaAcessos: Panel,
    pub icoAbrirPessoa: Icon,
    pub lblTotalAcessos: Label,
    pub lblDesdeAcessos: Label,
    pub lblEspacoAcessos: Label,
    pub bdgAdministracao: Badge,
    pub lytTextosPessoaAcessos: Layout,
    pub lytNomePessoaAcessos: Layout,
    pub lblNomeAcessos: Label,
    pub bdgBotAcessos: Badge,
    pub lblLoginAcessos: Label,
    pub lblGrupoAcessos: Label,
    pub lytPermissoesAcessos: Layout,
    pub chkPermissaoEsquerda: CheckBox,
    pub chkPermissaoDireita: CheckBox,
}

/// Uma linha do `lstAcessos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmAcessosLstAcessosRow {
    pub index: usize,
    pub pnlLinhaAcessos: Panel,
    pub pnlDivisorAcessos: Panel,
    pub pnlPessoaAcessos: Panel,
    pub icoAbrirPessoa: Icon,
    pub lblTotalAcessos: Label,
    pub lblDesdeAcessos: Label,
    pub lblEspacoAcessos: Label,
    pub bdgAdministracao: Badge,
    pub lytTextosPessoaAcessos: Layout,
    pub lytNomePessoaAcessos: Layout,
    pub lblNomeAcessos: Label,
    pub bdgBotAcessos: Badge,
    pub lblLoginAcessos: Label,
    pub lblGrupoAcessos: Label,
    pub lytPermissoesAcessos: Layout,
    pub chkPermissaoEsquerda: CheckBox,
    pub chkPermissaoDireita: CheckBox,
}

impl FrmAcessosComponents {
    /// A linha do item `index` do `lstAcessos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAcessos_row(&self, ui: &Ui, index: usize) -> Option<FrmAcessosLstAcessosRow> {
        Some(FrmAcessosLstAcessosRow {
            index,
            pnlLinhaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlLinhaAcessos.id)? },
            pnlDivisorAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlDivisorAcessos.id)? },
            pnlPessoaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlPessoaAcessos.id)? },
            icoAbrirPessoa: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.icoAbrirPessoa.id)? },
            lblTotalAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblTotalAcessos.id)? },
            lblDesdeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblDesdeAcessos.id)? },
            lblEspacoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblEspacoAcessos.id)? },
            bdgAdministracao: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgAdministracao.id)? },
            lytTextosPessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytTextosPessoaAcessos.id)? },
            lytNomePessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytNomePessoaAcessos.id)? },
            lblNomeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblNomeAcessos.id)? },
            bdgBotAcessos: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgBotAcessos.id)? },
            lblLoginAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblLoginAcessos.id)? },
            lblGrupoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblGrupoAcessos.id)? },
            lytPermissoesAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytPermissoesAcessos.id)? },
            chkPermissaoEsquerda: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoEsquerda.id)? },
            chkPermissaoDireita: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoDireita.id)? },
        })
    }

    /// A linha do `lstAcessos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAcessos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAcessosLstAcessosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAcessos.id, component)?;
        self.lstAcessos_row(ui, index)
    }

}

impl std::ops::Deref for FrmAcessos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAcessos {
    /// A linha do item `index` do `lstAcessos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAcessos_row(&self, ui: &Ui, index: usize) -> Option<FrmAcessosLstAcessosRow> {
        Some(FrmAcessosLstAcessosRow {
            index,
            pnlLinhaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlLinhaAcessos.id)? },
            pnlDivisorAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlDivisorAcessos.id)? },
            pnlPessoaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlPessoaAcessos.id)? },
            icoAbrirPessoa: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.icoAbrirPessoa.id)? },
            lblTotalAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblTotalAcessos.id)? },
            lblDesdeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblDesdeAcessos.id)? },
            lblEspacoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblEspacoAcessos.id)? },
            bdgAdministracao: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgAdministracao.id)? },
            lytTextosPessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytTextosPessoaAcessos.id)? },
            lytNomePessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytNomePessoaAcessos.id)? },
            lblNomeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblNomeAcessos.id)? },
            bdgBotAcessos: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgBotAcessos.id)? },
            lblLoginAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblLoginAcessos.id)? },
            lblGrupoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblGrupoAcessos.id)? },
            lytPermissoesAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytPermissoesAcessos.id)? },
            chkPermissaoEsquerda: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoEsquerda.id)? },
            chkPermissaoDireita: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoDireita.id)? },
        })
    }

    /// A linha do `lstAcessos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAcessos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAcessosLstAcessosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAcessos.id, component)?;
        self.lstAcessos_row(ui, index)
    }

    /// Monta a instância de um frmAcessos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblCarregandoAcessos: Label { id: handles::resolve(ui, root, "lblCarregandoAcessos", "Label", &mut problems) },
            lytTopoAcessos: Layout { id: handles::resolve(ui, root, "lytTopoAcessos", "Layout", &mut problems) },
            pnlModoAberto: Panel { id: handles::resolve(ui, root, "pnlModoAberto", "Panel", &mut problems) },
            lblModoAberto: Label { id: handles::resolve(ui, root, "lblModoAberto", "Label", &mut problems) },
            lblPropriasAcessos: Label { id: handles::resolve(ui, root, "lblPropriasAcessos", "Label", &mut problems) },
            edtBuscaAcessos: Edit { id: handles::resolve(ui, root, "edtBuscaAcessos", "Edit", &mut problems) },
            pnlErroAcessos: Panel { id: handles::resolve(ui, root, "pnlErroAcessos", "Panel", &mut problems) },
            lblErroAcessos: Label { id: handles::resolve(ui, root, "lblErroAcessos", "Label", &mut problems) },
            lytEspacoAcessos: Layout { id: handles::resolve(ui, root, "lytEspacoAcessos", "Layout", &mut problems) },
            lblNinguemAcessos: Label { id: handles::resolve(ui, root, "lblNinguemAcessos", "Label", &mut problems) },
            lstAcessos: VirtualList { id: handles::resolve(ui, root, "lstAcessos", "VirtualList", &mut problems) },
            pnlLinhaAcessos: Panel { id: handles::resolve(ui, root, "pnlLinhaAcessos", "Panel", &mut problems) },
            pnlDivisorAcessos: Panel { id: handles::resolve(ui, root, "pnlDivisorAcessos", "Panel", &mut problems) },
            pnlPessoaAcessos: Panel { id: handles::resolve(ui, root, "pnlPessoaAcessos", "Panel", &mut problems) },
            icoAbrirPessoa: Icon { id: handles::resolve(ui, root, "icoAbrirPessoa", "Icon", &mut problems) },
            lblTotalAcessos: Label { id: handles::resolve(ui, root, "lblTotalAcessos", "Label", &mut problems) },
            lblDesdeAcessos: Label { id: handles::resolve(ui, root, "lblDesdeAcessos", "Label", &mut problems) },
            lblEspacoAcessos: Label { id: handles::resolve(ui, root, "lblEspacoAcessos", "Label", &mut problems) },
            bdgAdministracao: Badge { id: handles::resolve(ui, root, "bdgAdministracao", "Badge", &mut problems) },
            lytTextosPessoaAcessos: Layout { id: handles::resolve(ui, root, "lytTextosPessoaAcessos", "Layout", &mut problems) },
            lytNomePessoaAcessos: Layout { id: handles::resolve(ui, root, "lytNomePessoaAcessos", "Layout", &mut problems) },
            lblNomeAcessos: Label { id: handles::resolve(ui, root, "lblNomeAcessos", "Label", &mut problems) },
            bdgBotAcessos: Badge { id: handles::resolve(ui, root, "bdgBotAcessos", "Badge", &mut problems) },
            lblLoginAcessos: Label { id: handles::resolve(ui, root, "lblLoginAcessos", "Label", &mut problems) },
            lblGrupoAcessos: Label { id: handles::resolve(ui, root, "lblGrupoAcessos", "Label", &mut problems) },
            lytPermissoesAcessos: Layout { id: handles::resolve(ui, root, "lytPermissoesAcessos", "Layout", &mut problems) },
            chkPermissaoEsquerda: CheckBox { id: handles::resolve(ui, root, "chkPermissaoEsquerda", "CheckBox", &mut problems) },
            chkPermissaoDireita: CheckBox { id: handles::resolve(ui, root, "chkPermissaoDireita", "CheckBox", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAcessos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAcessosComponents {
            form: instance.form,
            lblCarregandoAcessos: instance.lblCarregandoAcessos,
            lytTopoAcessos: instance.lytTopoAcessos,
            pnlModoAberto: instance.pnlModoAberto,
            lblModoAberto: instance.lblModoAberto,
            lblPropriasAcessos: instance.lblPropriasAcessos,
            edtBuscaAcessos: instance.edtBuscaAcessos,
            pnlErroAcessos: instance.pnlErroAcessos,
            lblErroAcessos: instance.lblErroAcessos,
            lytEspacoAcessos: instance.lytEspacoAcessos,
            lblNinguemAcessos: instance.lblNinguemAcessos,
            lstAcessos: instance.lstAcessos,
            pnlLinhaAcessos: instance.pnlLinhaAcessos,
            pnlDivisorAcessos: instance.pnlDivisorAcessos,
            pnlPessoaAcessos: instance.pnlPessoaAcessos,
            icoAbrirPessoa: instance.icoAbrirPessoa,
            lblTotalAcessos: instance.lblTotalAcessos,
            lblDesdeAcessos: instance.lblDesdeAcessos,
            lblEspacoAcessos: instance.lblEspacoAcessos,
            bdgAdministracao: instance.bdgAdministracao,
            lytTextosPessoaAcessos: instance.lytTextosPessoaAcessos,
            lytNomePessoaAcessos: instance.lytNomePessoaAcessos,
            lblNomeAcessos: instance.lblNomeAcessos,
            bdgBotAcessos: instance.bdgBotAcessos,
            lblLoginAcessos: instance.lblLoginAcessos,
            lblGrupoAcessos: instance.lblGrupoAcessos,
            lytPermissoesAcessos: instance.lytPermissoesAcessos,
            chkPermissaoEsquerda: instance.chkPermissaoEsquerda,
            chkPermissaoDireita: instance.chkPermissaoDireita,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAcessos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAcessos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAcessosComponents> {
        ui.form_components(ui.find_path("frmAcessos")?)
    }

    /// Cria o frmAcessos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAcessos")
    }

    /// Cria mais um frmAcessos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAcessos`, `frmAcessos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAcessosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAcessos")?;
        let name = ui.free_name_in(parent, "frmAcessos");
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

    /// Os componentes de uma instância do frmAcessos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAcessosComponents> {
        ui.form_components(root)
    }

    /// O frmAcessos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAcessos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAcessos> {
        ui.form_instance(ui.find_path("frmAcessos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAcessos> {
        let form = ui.find_path("frmAcessos")?;
        ui.form_instance_mut(form)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgAdministracao" => Some(self.bdgAdministracao),
            "bdgBotAcessos" => Some(self.bdgBotAcessos),
            _ => None,
        }
    }

    /// O Badge que disparou o evento (`None` se o `sender` não é um Badge deste form).
    pub fn sender_as_badge(&self, ui: &Ui, sender: ComponentId) -> Option<Badge> {
        self.find_badge(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkPermissaoEsquerda" => Some(self.chkPermissaoEsquerda),
            "chkPermissaoDireita" => Some(self.chkPermissaoDireita),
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
            "edtBuscaAcessos" => Some(self.edtBuscaAcessos),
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
            "icoAbrirPessoa" => Some(self.icoAbrirPessoa),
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
            "lblCarregandoAcessos" => Some(self.lblCarregandoAcessos),
            "lblModoAberto" => Some(self.lblModoAberto),
            "lblPropriasAcessos" => Some(self.lblPropriasAcessos),
            "lblErroAcessos" => Some(self.lblErroAcessos),
            "lblNinguemAcessos" => Some(self.lblNinguemAcessos),
            "lblTotalAcessos" => Some(self.lblTotalAcessos),
            "lblDesdeAcessos" => Some(self.lblDesdeAcessos),
            "lblEspacoAcessos" => Some(self.lblEspacoAcessos),
            "lblNomeAcessos" => Some(self.lblNomeAcessos),
            "lblLoginAcessos" => Some(self.lblLoginAcessos),
            "lblGrupoAcessos" => Some(self.lblGrupoAcessos),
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
            "lytTopoAcessos" => Some(self.lytTopoAcessos),
            "lytEspacoAcessos" => Some(self.lytEspacoAcessos),
            "lytTextosPessoaAcessos" => Some(self.lytTextosPessoaAcessos),
            "lytNomePessoaAcessos" => Some(self.lytNomePessoaAcessos),
            "lytPermissoesAcessos" => Some(self.lytPermissoesAcessos),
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
            "pnlModoAberto" => Some(self.pnlModoAberto),
            "pnlErroAcessos" => Some(self.pnlErroAcessos),
            "pnlLinhaAcessos" => Some(self.pnlLinhaAcessos),
            "pnlDivisorAcessos" => Some(self.pnlDivisorAcessos),
            "pnlPessoaAcessos" => Some(self.pnlPessoaAcessos),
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
            "lstAcessos" => Some(self.lstAcessos),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

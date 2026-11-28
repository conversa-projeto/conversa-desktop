/// O form frmDadosDoGrupo: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmDadosDoGrupo {
    pub form: Form,
    pub dlgImagem: OpenDialog,
    pub pnlDivisorPainel: Panel,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub lblTitulo: Label,
    pub lytAvatarGrupo: Layout,
    pub lytAvatarDoGrupo: Layout,
    pub lytBotoesDoAvatar: Layout,
    pub lytImagemEEmoji: Layout,
    pub btnImagem: Button,
    pub btnEmoji: Button,
    pub lytRemoverESalvando: Layout,
    pub btnRemoverAvatar: Button,
    pub lblSalvandoAvatar: Label,
    pub pkrEmoji: EmojiPicker,
    pub lytNome: Layout,
    pub btnRenomear: Button,
    pub edtNome: Edit,
    pub lytParticipantes: Layout,
    pub btnAdicionar: Button,
    pub lblParticipantes: Label,
    pub pnlAdicionar: Panel,
    pub edtBuscaContato: Edit,
    pub lblSemCandidatos: Label,
    pub lstCandidatos: VirtualList,
    pub pnlLinhaCandidato: Panel,
    pub pnlCandidato: Panel,
    pub lytAvatarCandidato: Layout,
    pub lblAdicionando: Label,
    pub lblCandidato: Label,
    pub lytSair: Layout,
    pub btnSairDoGrupo: Button,
    pub lytVerAnexos: Layout,
    pub btnVerAnexos: Button,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub pnlSucesso: Panel,
    pub lblSucesso: Label,
    pub pnlMembros: Panel,
    pub pnlEstadoMembros: Panel,
    pub lstMembros: VirtualList,
    pub pnlLinhaParticipante: Panel,
    pub lytAvatarParticipante: Layout,
    pub btnRemoverParticipante: Button,
    pub lblNestaConversa: Label,
    pub lblParticipante: Label,
    pub data: super::dados_do_grupo_dados_do_grupo::Data,
}

/// Os componentes do frmDadosDoGrupo sem o estado, para o código fora dos handlers
/// (`FrmDadosDoGrupo::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmDadosDoGrupoComponents {
    pub form: Form,
    pub dlgImagem: OpenDialog,
    pub pnlDivisorPainel: Panel,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub lblTitulo: Label,
    pub lytAvatarGrupo: Layout,
    pub lytAvatarDoGrupo: Layout,
    pub lytBotoesDoAvatar: Layout,
    pub lytImagemEEmoji: Layout,
    pub btnImagem: Button,
    pub btnEmoji: Button,
    pub lytRemoverESalvando: Layout,
    pub btnRemoverAvatar: Button,
    pub lblSalvandoAvatar: Label,
    pub pkrEmoji: EmojiPicker,
    pub lytNome: Layout,
    pub btnRenomear: Button,
    pub edtNome: Edit,
    pub lytParticipantes: Layout,
    pub btnAdicionar: Button,
    pub lblParticipantes: Label,
    pub pnlAdicionar: Panel,
    pub edtBuscaContato: Edit,
    pub lblSemCandidatos: Label,
    pub lstCandidatos: VirtualList,
    pub pnlLinhaCandidato: Panel,
    pub pnlCandidato: Panel,
    pub lytAvatarCandidato: Layout,
    pub lblAdicionando: Label,
    pub lblCandidato: Label,
    pub lytSair: Layout,
    pub btnSairDoGrupo: Button,
    pub lytVerAnexos: Layout,
    pub btnVerAnexos: Button,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub pnlSucesso: Panel,
    pub lblSucesso: Label,
    pub pnlMembros: Panel,
    pub pnlEstadoMembros: Panel,
    pub lstMembros: VirtualList,
    pub pnlLinhaParticipante: Panel,
    pub lytAvatarParticipante: Layout,
    pub btnRemoverParticipante: Button,
    pub lblNestaConversa: Label,
    pub lblParticipante: Label,
}

/// Uma linha do `lstCandidatos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmDadosDoGrupoLstCandidatosRow {
    pub index: usize,
    pub pnlLinhaCandidato: Panel,
    pub pnlCandidato: Panel,
    pub lytAvatarCandidato: Layout,
    pub lblAdicionando: Label,
    pub lblCandidato: Label,
}

/// Uma linha do `lstMembros` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmDadosDoGrupoLstMembrosRow {
    pub index: usize,
    pub pnlLinhaParticipante: Panel,
    pub lytAvatarParticipante: Layout,
    pub btnRemoverParticipante: Button,
    pub lblNestaConversa: Label,
    pub lblParticipante: Label,
}

impl FrmDadosDoGrupoComponents {
    /// A linha do item `index` do `lstCandidatos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstCandidatos_row(&self, ui: &Ui, index: usize) -> Option<FrmDadosDoGrupoLstCandidatosRow> {
        Some(FrmDadosDoGrupoLstCandidatosRow {
            index,
            pnlLinhaCandidato: Panel {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.pnlLinhaCandidato.id)?,
            },
            pnlCandidato: Panel {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.pnlCandidato.id)?,
            },
            lytAvatarCandidato: Layout {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.lytAvatarCandidato.id)?,
            },
            lblAdicionando: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.lblAdicionando.id)?,
            },
            lblCandidato: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.lblCandidato.id)?,
            },
        })
    }

    /// A linha do `lstCandidatos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstCandidatos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmDadosDoGrupoLstCandidatosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstCandidatos.id, component)?;
        self.lstCandidatos_row(ui, index)
    }

    /// A linha do item `index` do `lstMembros` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstMembros_row(&self, ui: &Ui, index: usize) -> Option<FrmDadosDoGrupoLstMembrosRow> {
        Some(FrmDadosDoGrupoLstMembrosRow {
            index,
            pnlLinhaParticipante: Panel {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlLinhaParticipante.id)?,
            },
            lytAvatarParticipante: Layout {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lytAvatarParticipante.id)?,
            },
            btnRemoverParticipante: Button {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.btnRemoverParticipante.id)?,
            },
            lblNestaConversa: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lblNestaConversa.id)?,
            },
            lblParticipante: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lblParticipante.id)?,
            },
        })
    }

    /// A linha do `lstMembros` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstMembros_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmDadosDoGrupoLstMembrosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstMembros.id, component)?;
        self.lstMembros_row(ui, index)
    }
}

impl std::ops::Deref for FrmDadosDoGrupo {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmDadosDoGrupo {
    /// A linha do item `index` do `lstCandidatos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstCandidatos_row(&self, ui: &Ui, index: usize) -> Option<FrmDadosDoGrupoLstCandidatosRow> {
        Some(FrmDadosDoGrupoLstCandidatosRow {
            index,
            pnlLinhaCandidato: Panel {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.pnlLinhaCandidato.id)?,
            },
            pnlCandidato: Panel {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.pnlCandidato.id)?,
            },
            lytAvatarCandidato: Layout {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.lytAvatarCandidato.id)?,
            },
            lblAdicionando: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.lblAdicionando.id)?,
            },
            lblCandidato: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstCandidatos.id, index, self.lblCandidato.id)?,
            },
        })
    }

    /// A linha do `lstCandidatos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstCandidatos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmDadosDoGrupoLstCandidatosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstCandidatos.id, component)?;
        self.lstCandidatos_row(ui, index)
    }

    /// A linha do item `index` do `lstMembros` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstMembros_row(&self, ui: &Ui, index: usize) -> Option<FrmDadosDoGrupoLstMembrosRow> {
        Some(FrmDadosDoGrupoLstMembrosRow {
            index,
            pnlLinhaParticipante: Panel {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.pnlLinhaParticipante.id)?,
            },
            lytAvatarParticipante: Layout {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lytAvatarParticipante.id)?,
            },
            btnRemoverParticipante: Button {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.btnRemoverParticipante.id)?,
            },
            lblNestaConversa: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lblNestaConversa.id)?,
            },
            lblParticipante: Label {
                id: aylis::prelude::VirtualList::part(ui, self.lstMembros.id, index, self.lblParticipante.id)?,
            },
        })
    }

    /// A linha do `lstMembros` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstMembros_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmDadosDoGrupoLstMembrosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstMembros.id, component)?;
        self.lstMembros_row(ui, index)
    }

    /// Monta a instância de um frmDadosDoGrupo recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgImagem: OpenDialog {
                id: handles::resolve(ui, root, "dlgImagem", "OpenDialog", &mut problems),
            },
            pnlDivisorPainel: Panel {
                id: handles::resolve(ui, root, "pnlDivisorPainel", "Panel", &mut problems),
            },
            lytCabecalho: Layout {
                id: handles::resolve(ui, root, "lytCabecalho", "Layout", &mut problems),
            },
            btnFechar: Button {
                id: handles::resolve(ui, root, "btnFechar", "Button", &mut problems),
            },
            lblTitulo: Label {
                id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems),
            },
            lytAvatarGrupo: Layout {
                id: handles::resolve(ui, root, "lytAvatarGrupo", "Layout", &mut problems),
            },
            lytAvatarDoGrupo: Layout {
                id: handles::resolve(ui, root, "lytAvatarDoGrupo", "Layout", &mut problems),
            },
            lytBotoesDoAvatar: Layout {
                id: handles::resolve(ui, root, "lytBotoesDoAvatar", "Layout", &mut problems),
            },
            lytImagemEEmoji: Layout {
                id: handles::resolve(ui, root, "lytImagemEEmoji", "Layout", &mut problems),
            },
            btnImagem: Button {
                id: handles::resolve(ui, root, "btnImagem", "Button", &mut problems),
            },
            btnEmoji: Button {
                id: handles::resolve(ui, root, "btnEmoji", "Button", &mut problems),
            },
            lytRemoverESalvando: Layout {
                id: handles::resolve(ui, root, "lytRemoverESalvando", "Layout", &mut problems),
            },
            btnRemoverAvatar: Button {
                id: handles::resolve(ui, root, "btnRemoverAvatar", "Button", &mut problems),
            },
            lblSalvandoAvatar: Label {
                id: handles::resolve(ui, root, "lblSalvandoAvatar", "Label", &mut problems),
            },
            pkrEmoji: EmojiPicker {
                id: handles::resolve(ui, root, "pkrEmoji", "EmojiPicker", &mut problems),
            },
            lytNome: Layout {
                id: handles::resolve(ui, root, "lytNome", "Layout", &mut problems),
            },
            btnRenomear: Button {
                id: handles::resolve(ui, root, "btnRenomear", "Button", &mut problems),
            },
            edtNome: Edit {
                id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems),
            },
            lytParticipantes: Layout {
                id: handles::resolve(ui, root, "lytParticipantes", "Layout", &mut problems),
            },
            btnAdicionar: Button {
                id: handles::resolve(ui, root, "btnAdicionar", "Button", &mut problems),
            },
            lblParticipantes: Label {
                id: handles::resolve(ui, root, "lblParticipantes", "Label", &mut problems),
            },
            pnlAdicionar: Panel {
                id: handles::resolve(ui, root, "pnlAdicionar", "Panel", &mut problems),
            },
            edtBuscaContato: Edit {
                id: handles::resolve(ui, root, "edtBuscaContato", "Edit", &mut problems),
            },
            lblSemCandidatos: Label {
                id: handles::resolve(ui, root, "lblSemCandidatos", "Label", &mut problems),
            },
            lstCandidatos: VirtualList {
                id: handles::resolve(ui, root, "lstCandidatos", "VirtualList", &mut problems),
            },
            pnlLinhaCandidato: Panel {
                id: handles::resolve(ui, root, "pnlLinhaCandidato", "Panel", &mut problems),
            },
            pnlCandidato: Panel {
                id: handles::resolve(ui, root, "pnlCandidato", "Panel", &mut problems),
            },
            lytAvatarCandidato: Layout {
                id: handles::resolve(ui, root, "lytAvatarCandidato", "Layout", &mut problems),
            },
            lblAdicionando: Label {
                id: handles::resolve(ui, root, "lblAdicionando", "Label", &mut problems),
            },
            lblCandidato: Label {
                id: handles::resolve(ui, root, "lblCandidato", "Label", &mut problems),
            },
            lytSair: Layout {
                id: handles::resolve(ui, root, "lytSair", "Layout", &mut problems),
            },
            btnSairDoGrupo: Button {
                id: handles::resolve(ui, root, "btnSairDoGrupo", "Button", &mut problems),
            },
            lytVerAnexos: Layout {
                id: handles::resolve(ui, root, "lytVerAnexos", "Layout", &mut problems),
            },
            btnVerAnexos: Button {
                id: handles::resolve(ui, root, "btnVerAnexos", "Button", &mut problems),
            },
            pnlErro: Panel {
                id: handles::resolve(ui, root, "pnlErro", "Panel", &mut problems),
            },
            lblErro: Label {
                id: handles::resolve(ui, root, "lblErro", "Label", &mut problems),
            },
            pnlSucesso: Panel {
                id: handles::resolve(ui, root, "pnlSucesso", "Panel", &mut problems),
            },
            lblSucesso: Label {
                id: handles::resolve(ui, root, "lblSucesso", "Label", &mut problems),
            },
            pnlMembros: Panel {
                id: handles::resolve(ui, root, "pnlMembros", "Panel", &mut problems),
            },
            pnlEstadoMembros: Panel {
                id: handles::resolve(ui, root, "pnlEstadoMembros", "Panel", &mut problems),
            },
            lstMembros: VirtualList {
                id: handles::resolve(ui, root, "lstMembros", "VirtualList", &mut problems),
            },
            pnlLinhaParticipante: Panel {
                id: handles::resolve(ui, root, "pnlLinhaParticipante", "Panel", &mut problems),
            },
            lytAvatarParticipante: Layout {
                id: handles::resolve(ui, root, "lytAvatarParticipante", "Layout", &mut problems),
            },
            btnRemoverParticipante: Button {
                id: handles::resolve(ui, root, "btnRemoverParticipante", "Button", &mut problems),
            },
            lblNestaConversa: Label {
                id: handles::resolve(ui, root, "lblNestaConversa", "Label", &mut problems),
            },
            lblParticipante: Label {
                id: handles::resolve(ui, root, "lblParticipante", "Label", &mut problems),
            },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!(
                "o form frmDadosDoGrupo não bate com o código: {}",
                problems.join("; ")
            ));
        }
        ui.set_form_components(
            root,
            Box::new(FrmDadosDoGrupoComponents {
                form: instance.form,
                dlgImagem: instance.dlgImagem,
                pnlDivisorPainel: instance.pnlDivisorPainel,
                lytCabecalho: instance.lytCabecalho,
                btnFechar: instance.btnFechar,
                lblTitulo: instance.lblTitulo,
                lytAvatarGrupo: instance.lytAvatarGrupo,
                lytAvatarDoGrupo: instance.lytAvatarDoGrupo,
                lytBotoesDoAvatar: instance.lytBotoesDoAvatar,
                lytImagemEEmoji: instance.lytImagemEEmoji,
                btnImagem: instance.btnImagem,
                btnEmoji: instance.btnEmoji,
                lytRemoverESalvando: instance.lytRemoverESalvando,
                btnRemoverAvatar: instance.btnRemoverAvatar,
                lblSalvandoAvatar: instance.lblSalvandoAvatar,
                pkrEmoji: instance.pkrEmoji,
                lytNome: instance.lytNome,
                btnRenomear: instance.btnRenomear,
                edtNome: instance.edtNome,
                lytParticipantes: instance.lytParticipantes,
                btnAdicionar: instance.btnAdicionar,
                lblParticipantes: instance.lblParticipantes,
                pnlAdicionar: instance.pnlAdicionar,
                edtBuscaContato: instance.edtBuscaContato,
                lblSemCandidatos: instance.lblSemCandidatos,
                lstCandidatos: instance.lstCandidatos,
                pnlLinhaCandidato: instance.pnlLinhaCandidato,
                pnlCandidato: instance.pnlCandidato,
                lytAvatarCandidato: instance.lytAvatarCandidato,
                lblAdicionando: instance.lblAdicionando,
                lblCandidato: instance.lblCandidato,
                lytSair: instance.lytSair,
                btnSairDoGrupo: instance.btnSairDoGrupo,
                lytVerAnexos: instance.lytVerAnexos,
                btnVerAnexos: instance.btnVerAnexos,
                pnlErro: instance.pnlErro,
                lblErro: instance.lblErro,
                pnlSucesso: instance.pnlSucesso,
                lblSucesso: instance.lblSucesso,
                pnlMembros: instance.pnlMembros,
                pnlEstadoMembros: instance.pnlEstadoMembros,
                lstMembros: instance.lstMembros,
                pnlLinhaParticipante: instance.pnlLinhaParticipante,
                lytAvatarParticipante: instance.lytAvatarParticipante,
                btnRemoverParticipante: instance.btnRemoverParticipante,
                lblNestaConversa: instance.lblNestaConversa,
                lblParticipante: instance.lblParticipante,
            }),
        );
        Ok(Box::new(instance))
    }

    /// Os componentes do frmDadosDoGrupo aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmDadosDoGrupo chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmDadosDoGrupoComponents> {
        ui.form_components(ui.find_path("frmDadosDoGrupo")?)
    }

    /// Cria o frmDadosDoGrupo (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmDadosDoGrupo")
    }

    /// Cria mais um frmDadosDoGrupo dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmDadosDoGrupo`, `frmDadosDoGrupo2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmDadosDoGrupoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmDadosDoGrupo")?;
        let name = ui.free_name_in(parent, "frmDadosDoGrupo");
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

    /// Os componentes de uma instância do frmDadosDoGrupo (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmDadosDoGrupoComponents> {
        ui.form_components(root)
    }

    /// O frmDadosDoGrupo aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmDadosDoGrupo, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmDadosDoGrupo> {
        ui.form_instance(ui.find_path("frmDadosDoGrupo")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmDadosDoGrupo> {
        let form = ui.find_path("frmDadosDoGrupo")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFechar" => Some(self.btnFechar),
            "btnImagem" => Some(self.btnImagem),
            "btnEmoji" => Some(self.btnEmoji),
            "btnRemoverAvatar" => Some(self.btnRemoverAvatar),
            "btnRenomear" => Some(self.btnRenomear),
            "btnAdicionar" => Some(self.btnAdicionar),
            "btnSairDoGrupo" => Some(self.btnSairDoGrupo),
            "btnVerAnexos" => Some(self.btnVerAnexos),
            "btnRemoverParticipante" => Some(self.btnRemoverParticipante),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNome" => Some(self.edtNome),
            "edtBuscaContato" => Some(self.edtBuscaContato),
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
            "lblSalvandoAvatar" => Some(self.lblSalvandoAvatar),
            "lblParticipantes" => Some(self.lblParticipantes),
            "lblSemCandidatos" => Some(self.lblSemCandidatos),
            "lblAdicionando" => Some(self.lblAdicionando),
            "lblCandidato" => Some(self.lblCandidato),
            "lblErro" => Some(self.lblErro),
            "lblSucesso" => Some(self.lblSucesso),
            "lblNestaConversa" => Some(self.lblNestaConversa),
            "lblParticipante" => Some(self.lblParticipante),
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
            "lytAvatarGrupo" => Some(self.lytAvatarGrupo),
            "lytAvatarDoGrupo" => Some(self.lytAvatarDoGrupo),
            "lytBotoesDoAvatar" => Some(self.lytBotoesDoAvatar),
            "lytImagemEEmoji" => Some(self.lytImagemEEmoji),
            "lytRemoverESalvando" => Some(self.lytRemoverESalvando),
            "lytNome" => Some(self.lytNome),
            "lytParticipantes" => Some(self.lytParticipantes),
            "lytAvatarCandidato" => Some(self.lytAvatarCandidato),
            "lytSair" => Some(self.lytSair),
            "lytVerAnexos" => Some(self.lytVerAnexos),
            "lytAvatarParticipante" => Some(self.lytAvatarParticipante),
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
            "pnlDivisorPainel" => Some(self.pnlDivisorPainel),
            "pnlAdicionar" => Some(self.pnlAdicionar),
            "pnlLinhaCandidato" => Some(self.pnlLinhaCandidato),
            "pnlCandidato" => Some(self.pnlCandidato),
            "pnlErro" => Some(self.pnlErro),
            "pnlSucesso" => Some(self.pnlSucesso),
            "pnlMembros" => Some(self.pnlMembros),
            "pnlEstadoMembros" => Some(self.pnlEstadoMembros),
            "pnlLinhaParticipante" => Some(self.pnlLinhaParticipante),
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
            "lstCandidatos" => Some(self.lstCandidatos),
            "lstMembros" => Some(self.lstMembros),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

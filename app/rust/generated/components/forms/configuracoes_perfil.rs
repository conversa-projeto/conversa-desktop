
/// O form frmPerfil: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPerfil {
    pub form: Form,
    pub dlgFotoPerfil: OpenDialog,
    pub scrPerfil: ScrollBox,
    pub pnlFotoPerfil: Panel,
    pub lytFotoPerfil: Layout,
    pub lytAvatarPerfil: Layout,
    pub lytTextoFotoPerfil: Layout,
    pub lblTituloFotoPerfil: Label,
    pub lblTextoFotoPerfil: Label,
    pub lytBotoesFotoPerfil: Layout,
    pub btnAlterarFoto: Button,
    pub btnRemoverFoto: Button,
    pub lblSemPermissaoFoto: Label,
    pub lblAvisoFoto: Label,
    pub pnlArmazenamento: Panel,
    pub lblTituloArmazenamento: Label,
    pub lblEspacoUsado: Label,
    pub pnlDadosPerfil: Panel,
    pub lblTituloDadosPerfil: Label,
    pub lblTextoDadosPerfil: Label,
    pub lytCamposDadosPerfil: Layout,
    pub lytNomePerfil: Layout,
    pub lblNomePerfil: Label,
    pub edtNomePerfil: Edit,
    pub lytEmailPerfil: Layout,
    pub lblEmailPerfil: Label,
    pub edtEmailPerfil: Edit,
    pub pnlAvisoDados: Panel,
    pub lblAvisoDados: Label,
    pub lytSalvarDados: Layout,
    pub btnSalvarDados: Button,
    pub pnlSenhaPerfil: Panel,
    pub lblTituloSenhaPerfil: Label,
    pub lblTextoSenhaPerfil: Label,
    pub lytSenhaAtual: Layout,
    pub lytCampoSenhaAtual: Layout,
    pub lblSenhaAtual: Label,
    pub edtSenhaAtual: Edit,
    pub lytNovasSenhas: Layout,
    pub lytNovaSenha: Layout,
    pub lblNovaSenha: Label,
    pub edtNovaSenha: Edit,
    pub lytConfirmarSenha: Layout,
    pub lblConfirmarSenha: Label,
    pub edtConfirmarSenha: Edit,
    pub pnlAvisoSenha: Panel,
    pub lblAvisoSenha: Label,
    pub lytSalvarSenha: Layout,
    pub btnSalvarSenha: Button,
    pub data: super::configuracoes_perfil::Data,
}

/// Os componentes do frmPerfil sem o estado, para o código fora dos handlers
/// (`FrmPerfil::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPerfilComponents {
    pub form: Form,
    pub dlgFotoPerfil: OpenDialog,
    pub scrPerfil: ScrollBox,
    pub pnlFotoPerfil: Panel,
    pub lytFotoPerfil: Layout,
    pub lytAvatarPerfil: Layout,
    pub lytTextoFotoPerfil: Layout,
    pub lblTituloFotoPerfil: Label,
    pub lblTextoFotoPerfil: Label,
    pub lytBotoesFotoPerfil: Layout,
    pub btnAlterarFoto: Button,
    pub btnRemoverFoto: Button,
    pub lblSemPermissaoFoto: Label,
    pub lblAvisoFoto: Label,
    pub pnlArmazenamento: Panel,
    pub lblTituloArmazenamento: Label,
    pub lblEspacoUsado: Label,
    pub pnlDadosPerfil: Panel,
    pub lblTituloDadosPerfil: Label,
    pub lblTextoDadosPerfil: Label,
    pub lytCamposDadosPerfil: Layout,
    pub lytNomePerfil: Layout,
    pub lblNomePerfil: Label,
    pub edtNomePerfil: Edit,
    pub lytEmailPerfil: Layout,
    pub lblEmailPerfil: Label,
    pub edtEmailPerfil: Edit,
    pub pnlAvisoDados: Panel,
    pub lblAvisoDados: Label,
    pub lytSalvarDados: Layout,
    pub btnSalvarDados: Button,
    pub pnlSenhaPerfil: Panel,
    pub lblTituloSenhaPerfil: Label,
    pub lblTextoSenhaPerfil: Label,
    pub lytSenhaAtual: Layout,
    pub lytCampoSenhaAtual: Layout,
    pub lblSenhaAtual: Label,
    pub edtSenhaAtual: Edit,
    pub lytNovasSenhas: Layout,
    pub lytNovaSenha: Layout,
    pub lblNovaSenha: Label,
    pub edtNovaSenha: Edit,
    pub lytConfirmarSenha: Layout,
    pub lblConfirmarSenha: Label,
    pub edtConfirmarSenha: Edit,
    pub pnlAvisoSenha: Panel,
    pub lblAvisoSenha: Label,
    pub lytSalvarSenha: Layout,
    pub btnSalvarSenha: Button,
}

impl std::ops::Deref for FrmPerfil {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPerfil {
    /// Monta a instância de um frmPerfil recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgFotoPerfil: OpenDialog { id: handles::resolve(ui, root, "dlgFotoPerfil", "OpenDialog", &mut problems) },
            scrPerfil: ScrollBox { id: handles::resolve(ui, root, "scrPerfil", "ScrollBox", &mut problems) },
            pnlFotoPerfil: Panel { id: handles::resolve(ui, root, "pnlFotoPerfil", "Panel", &mut problems) },
            lytFotoPerfil: Layout { id: handles::resolve(ui, root, "lytFotoPerfil", "Layout", &mut problems) },
            lytAvatarPerfil: Layout { id: handles::resolve(ui, root, "lytAvatarPerfil", "Layout", &mut problems) },
            lytTextoFotoPerfil: Layout { id: handles::resolve(ui, root, "lytTextoFotoPerfil", "Layout", &mut problems) },
            lblTituloFotoPerfil: Label { id: handles::resolve(ui, root, "lblTituloFotoPerfil", "Label", &mut problems) },
            lblTextoFotoPerfil: Label { id: handles::resolve(ui, root, "lblTextoFotoPerfil", "Label", &mut problems) },
            lytBotoesFotoPerfil: Layout { id: handles::resolve(ui, root, "lytBotoesFotoPerfil", "Layout", &mut problems) },
            btnAlterarFoto: Button { id: handles::resolve(ui, root, "btnAlterarFoto", "Button", &mut problems) },
            btnRemoverFoto: Button { id: handles::resolve(ui, root, "btnRemoverFoto", "Button", &mut problems) },
            lblSemPermissaoFoto: Label { id: handles::resolve(ui, root, "lblSemPermissaoFoto", "Label", &mut problems) },
            lblAvisoFoto: Label { id: handles::resolve(ui, root, "lblAvisoFoto", "Label", &mut problems) },
            pnlArmazenamento: Panel { id: handles::resolve(ui, root, "pnlArmazenamento", "Panel", &mut problems) },
            lblTituloArmazenamento: Label { id: handles::resolve(ui, root, "lblTituloArmazenamento", "Label", &mut problems) },
            lblEspacoUsado: Label { id: handles::resolve(ui, root, "lblEspacoUsado", "Label", &mut problems) },
            pnlDadosPerfil: Panel { id: handles::resolve(ui, root, "pnlDadosPerfil", "Panel", &mut problems) },
            lblTituloDadosPerfil: Label { id: handles::resolve(ui, root, "lblTituloDadosPerfil", "Label", &mut problems) },
            lblTextoDadosPerfil: Label { id: handles::resolve(ui, root, "lblTextoDadosPerfil", "Label", &mut problems) },
            lytCamposDadosPerfil: Layout { id: handles::resolve(ui, root, "lytCamposDadosPerfil", "Layout", &mut problems) },
            lytNomePerfil: Layout { id: handles::resolve(ui, root, "lytNomePerfil", "Layout", &mut problems) },
            lblNomePerfil: Label { id: handles::resolve(ui, root, "lblNomePerfil", "Label", &mut problems) },
            edtNomePerfil: Edit { id: handles::resolve(ui, root, "edtNomePerfil", "Edit", &mut problems) },
            lytEmailPerfil: Layout { id: handles::resolve(ui, root, "lytEmailPerfil", "Layout", &mut problems) },
            lblEmailPerfil: Label { id: handles::resolve(ui, root, "lblEmailPerfil", "Label", &mut problems) },
            edtEmailPerfil: Edit { id: handles::resolve(ui, root, "edtEmailPerfil", "Edit", &mut problems) },
            pnlAvisoDados: Panel { id: handles::resolve(ui, root, "pnlAvisoDados", "Panel", &mut problems) },
            lblAvisoDados: Label { id: handles::resolve(ui, root, "lblAvisoDados", "Label", &mut problems) },
            lytSalvarDados: Layout { id: handles::resolve(ui, root, "lytSalvarDados", "Layout", &mut problems) },
            btnSalvarDados: Button { id: handles::resolve(ui, root, "btnSalvarDados", "Button", &mut problems) },
            pnlSenhaPerfil: Panel { id: handles::resolve(ui, root, "pnlSenhaPerfil", "Panel", &mut problems) },
            lblTituloSenhaPerfil: Label { id: handles::resolve(ui, root, "lblTituloSenhaPerfil", "Label", &mut problems) },
            lblTextoSenhaPerfil: Label { id: handles::resolve(ui, root, "lblTextoSenhaPerfil", "Label", &mut problems) },
            lytSenhaAtual: Layout { id: handles::resolve(ui, root, "lytSenhaAtual", "Layout", &mut problems) },
            lytCampoSenhaAtual: Layout { id: handles::resolve(ui, root, "lytCampoSenhaAtual", "Layout", &mut problems) },
            lblSenhaAtual: Label { id: handles::resolve(ui, root, "lblSenhaAtual", "Label", &mut problems) },
            edtSenhaAtual: Edit { id: handles::resolve(ui, root, "edtSenhaAtual", "Edit", &mut problems) },
            lytNovasSenhas: Layout { id: handles::resolve(ui, root, "lytNovasSenhas", "Layout", &mut problems) },
            lytNovaSenha: Layout { id: handles::resolve(ui, root, "lytNovaSenha", "Layout", &mut problems) },
            lblNovaSenha: Label { id: handles::resolve(ui, root, "lblNovaSenha", "Label", &mut problems) },
            edtNovaSenha: Edit { id: handles::resolve(ui, root, "edtNovaSenha", "Edit", &mut problems) },
            lytConfirmarSenha: Layout { id: handles::resolve(ui, root, "lytConfirmarSenha", "Layout", &mut problems) },
            lblConfirmarSenha: Label { id: handles::resolve(ui, root, "lblConfirmarSenha", "Label", &mut problems) },
            edtConfirmarSenha: Edit { id: handles::resolve(ui, root, "edtConfirmarSenha", "Edit", &mut problems) },
            pnlAvisoSenha: Panel { id: handles::resolve(ui, root, "pnlAvisoSenha", "Panel", &mut problems) },
            lblAvisoSenha: Label { id: handles::resolve(ui, root, "lblAvisoSenha", "Label", &mut problems) },
            lytSalvarSenha: Layout { id: handles::resolve(ui, root, "lytSalvarSenha", "Layout", &mut problems) },
            btnSalvarSenha: Button { id: handles::resolve(ui, root, "btnSalvarSenha", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPerfil não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPerfilComponents {
            form: instance.form,
            dlgFotoPerfil: instance.dlgFotoPerfil,
            scrPerfil: instance.scrPerfil,
            pnlFotoPerfil: instance.pnlFotoPerfil,
            lytFotoPerfil: instance.lytFotoPerfil,
            lytAvatarPerfil: instance.lytAvatarPerfil,
            lytTextoFotoPerfil: instance.lytTextoFotoPerfil,
            lblTituloFotoPerfil: instance.lblTituloFotoPerfil,
            lblTextoFotoPerfil: instance.lblTextoFotoPerfil,
            lytBotoesFotoPerfil: instance.lytBotoesFotoPerfil,
            btnAlterarFoto: instance.btnAlterarFoto,
            btnRemoverFoto: instance.btnRemoverFoto,
            lblSemPermissaoFoto: instance.lblSemPermissaoFoto,
            lblAvisoFoto: instance.lblAvisoFoto,
            pnlArmazenamento: instance.pnlArmazenamento,
            lblTituloArmazenamento: instance.lblTituloArmazenamento,
            lblEspacoUsado: instance.lblEspacoUsado,
            pnlDadosPerfil: instance.pnlDadosPerfil,
            lblTituloDadosPerfil: instance.lblTituloDadosPerfil,
            lblTextoDadosPerfil: instance.lblTextoDadosPerfil,
            lytCamposDadosPerfil: instance.lytCamposDadosPerfil,
            lytNomePerfil: instance.lytNomePerfil,
            lblNomePerfil: instance.lblNomePerfil,
            edtNomePerfil: instance.edtNomePerfil,
            lytEmailPerfil: instance.lytEmailPerfil,
            lblEmailPerfil: instance.lblEmailPerfil,
            edtEmailPerfil: instance.edtEmailPerfil,
            pnlAvisoDados: instance.pnlAvisoDados,
            lblAvisoDados: instance.lblAvisoDados,
            lytSalvarDados: instance.lytSalvarDados,
            btnSalvarDados: instance.btnSalvarDados,
            pnlSenhaPerfil: instance.pnlSenhaPerfil,
            lblTituloSenhaPerfil: instance.lblTituloSenhaPerfil,
            lblTextoSenhaPerfil: instance.lblTextoSenhaPerfil,
            lytSenhaAtual: instance.lytSenhaAtual,
            lytCampoSenhaAtual: instance.lytCampoSenhaAtual,
            lblSenhaAtual: instance.lblSenhaAtual,
            edtSenhaAtual: instance.edtSenhaAtual,
            lytNovasSenhas: instance.lytNovasSenhas,
            lytNovaSenha: instance.lytNovaSenha,
            lblNovaSenha: instance.lblNovaSenha,
            edtNovaSenha: instance.edtNovaSenha,
            lytConfirmarSenha: instance.lytConfirmarSenha,
            lblConfirmarSenha: instance.lblConfirmarSenha,
            edtConfirmarSenha: instance.edtConfirmarSenha,
            pnlAvisoSenha: instance.pnlAvisoSenha,
            lblAvisoSenha: instance.lblAvisoSenha,
            lytSalvarSenha: instance.lytSalvarSenha,
            btnSalvarSenha: instance.btnSalvarSenha,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPerfil aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPerfil chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPerfilComponents> {
        ui.form_components(ui.find_path("frmPerfil")?)
    }

    /// Cria o frmPerfil (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPerfil")
    }

    /// Cria mais um frmPerfil dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPerfil`, `frmPerfil2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPerfilComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPerfil")?;
        let name = ui.free_name_in(parent, "frmPerfil");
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

    /// Os componentes de uma instância do frmPerfil (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPerfilComponents> {
        ui.form_components(root)
    }

    /// O frmPerfil aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPerfil, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPerfil> {
        ui.form_instance(ui.find_path("frmPerfil")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPerfil> {
        let form = ui.find_path("frmPerfil")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAlterarFoto" => Some(self.btnAlterarFoto),
            "btnRemoverFoto" => Some(self.btnRemoverFoto),
            "btnSalvarDados" => Some(self.btnSalvarDados),
            "btnSalvarSenha" => Some(self.btnSalvarSenha),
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
            "edtNomePerfil" => Some(self.edtNomePerfil),
            "edtEmailPerfil" => Some(self.edtEmailPerfil),
            "edtSenhaAtual" => Some(self.edtSenhaAtual),
            "edtNovaSenha" => Some(self.edtNovaSenha),
            "edtConfirmarSenha" => Some(self.edtConfirmarSenha),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloFotoPerfil" => Some(self.lblTituloFotoPerfil),
            "lblTextoFotoPerfil" => Some(self.lblTextoFotoPerfil),
            "lblSemPermissaoFoto" => Some(self.lblSemPermissaoFoto),
            "lblAvisoFoto" => Some(self.lblAvisoFoto),
            "lblTituloArmazenamento" => Some(self.lblTituloArmazenamento),
            "lblEspacoUsado" => Some(self.lblEspacoUsado),
            "lblTituloDadosPerfil" => Some(self.lblTituloDadosPerfil),
            "lblTextoDadosPerfil" => Some(self.lblTextoDadosPerfil),
            "lblNomePerfil" => Some(self.lblNomePerfil),
            "lblEmailPerfil" => Some(self.lblEmailPerfil),
            "lblAvisoDados" => Some(self.lblAvisoDados),
            "lblTituloSenhaPerfil" => Some(self.lblTituloSenhaPerfil),
            "lblTextoSenhaPerfil" => Some(self.lblTextoSenhaPerfil),
            "lblSenhaAtual" => Some(self.lblSenhaAtual),
            "lblNovaSenha" => Some(self.lblNovaSenha),
            "lblConfirmarSenha" => Some(self.lblConfirmarSenha),
            "lblAvisoSenha" => Some(self.lblAvisoSenha),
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
            "lytFotoPerfil" => Some(self.lytFotoPerfil),
            "lytAvatarPerfil" => Some(self.lytAvatarPerfil),
            "lytTextoFotoPerfil" => Some(self.lytTextoFotoPerfil),
            "lytBotoesFotoPerfil" => Some(self.lytBotoesFotoPerfil),
            "lytCamposDadosPerfil" => Some(self.lytCamposDadosPerfil),
            "lytNomePerfil" => Some(self.lytNomePerfil),
            "lytEmailPerfil" => Some(self.lytEmailPerfil),
            "lytSalvarDados" => Some(self.lytSalvarDados),
            "lytSenhaAtual" => Some(self.lytSenhaAtual),
            "lytCampoSenhaAtual" => Some(self.lytCampoSenhaAtual),
            "lytNovasSenhas" => Some(self.lytNovasSenhas),
            "lytNovaSenha" => Some(self.lytNovaSenha),
            "lytConfirmarSenha" => Some(self.lytConfirmarSenha),
            "lytSalvarSenha" => Some(self.lytSalvarSenha),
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
            "dlgFotoPerfil" => Some(self.dlgFotoPerfil),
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
            "pnlFotoPerfil" => Some(self.pnlFotoPerfil),
            "pnlArmazenamento" => Some(self.pnlArmazenamento),
            "pnlDadosPerfil" => Some(self.pnlDadosPerfil),
            "pnlAvisoDados" => Some(self.pnlAvisoDados),
            "pnlSenhaPerfil" => Some(self.pnlSenhaPerfil),
            "pnlAvisoSenha" => Some(self.pnlAvisoSenha),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "scrPerfil" => Some(self.scrPerfil),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}

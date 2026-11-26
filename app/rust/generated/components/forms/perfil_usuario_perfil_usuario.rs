
/// O form frmPerfilUsuario: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPerfilUsuario {
    pub form: Form,
    pub lytFecharPerfilUsuario: Layout,
    pub btnFecharPerfilUsuario: Button,
    pub lytAvatarUsuario: Layout,
    pub lytFotoUsuario: Layout,
    pub lblNomeUsuario: Label,
    pub pnlDadosUsuario: Panel,
    pub lytEmailUsuario: Layout,
    pub lblRotuloEmailUsuario: Label,
    pub lblEmailUsuario: Label,
    pub pnlDivisorEmailUsuario: Panel,
    pub lytTelefoneUsuario: Layout,
    pub lblRotuloTelefoneUsuario: Label,
    pub lblTelefoneUsuario: Label,
    pub pnlDivisorTelefoneUsuario: Panel,
    pub lytDesdeUsuario: Layout,
    pub lblRotuloDesdeUsuario: Label,
    pub lblDesdeUsuario: Label,
    pub lytBotoesUsuario: Layout,
    pub btnVerAnexosUsuario: Button,
    pub btnLigarUsuario: Button,
    pub data: super::perfil_usuario_perfil_usuario::Data,
}

/// Os componentes do frmPerfilUsuario sem o estado, para o código fora dos handlers
/// (`FrmPerfilUsuario::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPerfilUsuarioComponents {
    pub form: Form,
    pub lytFecharPerfilUsuario: Layout,
    pub btnFecharPerfilUsuario: Button,
    pub lytAvatarUsuario: Layout,
    pub lytFotoUsuario: Layout,
    pub lblNomeUsuario: Label,
    pub pnlDadosUsuario: Panel,
    pub lytEmailUsuario: Layout,
    pub lblRotuloEmailUsuario: Label,
    pub lblEmailUsuario: Label,
    pub pnlDivisorEmailUsuario: Panel,
    pub lytTelefoneUsuario: Layout,
    pub lblRotuloTelefoneUsuario: Label,
    pub lblTelefoneUsuario: Label,
    pub pnlDivisorTelefoneUsuario: Panel,
    pub lytDesdeUsuario: Layout,
    pub lblRotuloDesdeUsuario: Label,
    pub lblDesdeUsuario: Label,
    pub lytBotoesUsuario: Layout,
    pub btnVerAnexosUsuario: Button,
    pub btnLigarUsuario: Button,
}

impl std::ops::Deref for FrmPerfilUsuario {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPerfilUsuario {
    /// Monta a instância de um frmPerfilUsuario recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytFecharPerfilUsuario: Layout { id: handles::resolve(ui, root, "lytFecharPerfilUsuario", "Layout", &mut problems) },
            btnFecharPerfilUsuario: Button { id: handles::resolve(ui, root, "btnFecharPerfilUsuario", "Button", &mut problems) },
            lytAvatarUsuario: Layout { id: handles::resolve(ui, root, "lytAvatarUsuario", "Layout", &mut problems) },
            lytFotoUsuario: Layout { id: handles::resolve(ui, root, "lytFotoUsuario", "Layout", &mut problems) },
            lblNomeUsuario: Label { id: handles::resolve(ui, root, "lblNomeUsuario", "Label", &mut problems) },
            pnlDadosUsuario: Panel { id: handles::resolve(ui, root, "pnlDadosUsuario", "Panel", &mut problems) },
            lytEmailUsuario: Layout { id: handles::resolve(ui, root, "lytEmailUsuario", "Layout", &mut problems) },
            lblRotuloEmailUsuario: Label { id: handles::resolve(ui, root, "lblRotuloEmailUsuario", "Label", &mut problems) },
            lblEmailUsuario: Label { id: handles::resolve(ui, root, "lblEmailUsuario", "Label", &mut problems) },
            pnlDivisorEmailUsuario: Panel { id: handles::resolve(ui, root, "pnlDivisorEmailUsuario", "Panel", &mut problems) },
            lytTelefoneUsuario: Layout { id: handles::resolve(ui, root, "lytTelefoneUsuario", "Layout", &mut problems) },
            lblRotuloTelefoneUsuario: Label { id: handles::resolve(ui, root, "lblRotuloTelefoneUsuario", "Label", &mut problems) },
            lblTelefoneUsuario: Label { id: handles::resolve(ui, root, "lblTelefoneUsuario", "Label", &mut problems) },
            pnlDivisorTelefoneUsuario: Panel { id: handles::resolve(ui, root, "pnlDivisorTelefoneUsuario", "Panel", &mut problems) },
            lytDesdeUsuario: Layout { id: handles::resolve(ui, root, "lytDesdeUsuario", "Layout", &mut problems) },
            lblRotuloDesdeUsuario: Label { id: handles::resolve(ui, root, "lblRotuloDesdeUsuario", "Label", &mut problems) },
            lblDesdeUsuario: Label { id: handles::resolve(ui, root, "lblDesdeUsuario", "Label", &mut problems) },
            lytBotoesUsuario: Layout { id: handles::resolve(ui, root, "lytBotoesUsuario", "Layout", &mut problems) },
            btnVerAnexosUsuario: Button { id: handles::resolve(ui, root, "btnVerAnexosUsuario", "Button", &mut problems) },
            btnLigarUsuario: Button { id: handles::resolve(ui, root, "btnLigarUsuario", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPerfilUsuario não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPerfilUsuarioComponents {
            form: instance.form,
            lytFecharPerfilUsuario: instance.lytFecharPerfilUsuario,
            btnFecharPerfilUsuario: instance.btnFecharPerfilUsuario,
            lytAvatarUsuario: instance.lytAvatarUsuario,
            lytFotoUsuario: instance.lytFotoUsuario,
            lblNomeUsuario: instance.lblNomeUsuario,
            pnlDadosUsuario: instance.pnlDadosUsuario,
            lytEmailUsuario: instance.lytEmailUsuario,
            lblRotuloEmailUsuario: instance.lblRotuloEmailUsuario,
            lblEmailUsuario: instance.lblEmailUsuario,
            pnlDivisorEmailUsuario: instance.pnlDivisorEmailUsuario,
            lytTelefoneUsuario: instance.lytTelefoneUsuario,
            lblRotuloTelefoneUsuario: instance.lblRotuloTelefoneUsuario,
            lblTelefoneUsuario: instance.lblTelefoneUsuario,
            pnlDivisorTelefoneUsuario: instance.pnlDivisorTelefoneUsuario,
            lytDesdeUsuario: instance.lytDesdeUsuario,
            lblRotuloDesdeUsuario: instance.lblRotuloDesdeUsuario,
            lblDesdeUsuario: instance.lblDesdeUsuario,
            lytBotoesUsuario: instance.lytBotoesUsuario,
            btnVerAnexosUsuario: instance.btnVerAnexosUsuario,
            btnLigarUsuario: instance.btnLigarUsuario,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPerfilUsuario aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPerfilUsuario chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPerfilUsuarioComponents> {
        ui.form_components(ui.find_path("frmPerfilUsuario")?)
    }

    /// Cria o frmPerfilUsuario (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPerfilUsuario")
    }

    /// Cria mais um frmPerfilUsuario dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPerfilUsuario`, `frmPerfilUsuario2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPerfilUsuarioComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPerfilUsuario")?;
        let name = ui.free_name_in(parent, "frmPerfilUsuario");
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

    /// Os componentes de uma instância do frmPerfilUsuario (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPerfilUsuarioComponents> {
        ui.form_components(root)
    }

    /// O frmPerfilUsuario aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPerfilUsuario, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPerfilUsuario> {
        ui.form_instance(ui.find_path("frmPerfilUsuario")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPerfilUsuario> {
        let form = ui.find_path("frmPerfilUsuario")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharPerfilUsuario" => Some(self.btnFecharPerfilUsuario),
            "btnVerAnexosUsuario" => Some(self.btnVerAnexosUsuario),
            "btnLigarUsuario" => Some(self.btnLigarUsuario),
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
            "lblNomeUsuario" => Some(self.lblNomeUsuario),
            "lblRotuloEmailUsuario" => Some(self.lblRotuloEmailUsuario),
            "lblEmailUsuario" => Some(self.lblEmailUsuario),
            "lblRotuloTelefoneUsuario" => Some(self.lblRotuloTelefoneUsuario),
            "lblTelefoneUsuario" => Some(self.lblTelefoneUsuario),
            "lblRotuloDesdeUsuario" => Some(self.lblRotuloDesdeUsuario),
            "lblDesdeUsuario" => Some(self.lblDesdeUsuario),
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
            "lytFecharPerfilUsuario" => Some(self.lytFecharPerfilUsuario),
            "lytAvatarUsuario" => Some(self.lytAvatarUsuario),
            "lytFotoUsuario" => Some(self.lytFotoUsuario),
            "lytEmailUsuario" => Some(self.lytEmailUsuario),
            "lytTelefoneUsuario" => Some(self.lytTelefoneUsuario),
            "lytDesdeUsuario" => Some(self.lytDesdeUsuario),
            "lytBotoesUsuario" => Some(self.lytBotoesUsuario),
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
            "pnlDadosUsuario" => Some(self.pnlDadosUsuario),
            "pnlDivisorEmailUsuario" => Some(self.pnlDivisorEmailUsuario),
            "pnlDivisorTelefoneUsuario" => Some(self.pnlDivisorTelefoneUsuario),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}


/// O form frmLogin: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmLogin {
    pub form: Form,
    pub scrLogin: ScrollBox,
    pub pnlCartao: Panel,
    pub imgLogo: Image,
    pub lblTitulo: Label,
    pub lblUsuario: Label,
    pub edtUsuario: Edit,
    pub lblSenha: Label,
    pub edtSenha: Edit,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub pnlSucesso: Panel,
    pub lblSucesso: Label,
    pub btnEntrar: Button,
    pub btnCriarConta: Button,
    pub lytServidor: Layout,
    pub btnTrocarServidor: Button,
    pub lblServidor: Label,
    pub data: super::login_login::Data,
}

/// Os componentes do frmLogin sem o estado, para o código fora dos handlers
/// (`FrmLogin::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmLoginComponents {
    pub form: Form,
    pub scrLogin: ScrollBox,
    pub pnlCartao: Panel,
    pub imgLogo: Image,
    pub lblTitulo: Label,
    pub lblUsuario: Label,
    pub edtUsuario: Edit,
    pub lblSenha: Label,
    pub edtSenha: Edit,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub pnlSucesso: Panel,
    pub lblSucesso: Label,
    pub btnEntrar: Button,
    pub btnCriarConta: Button,
    pub lytServidor: Layout,
    pub btnTrocarServidor: Button,
    pub lblServidor: Label,
}

impl std::ops::Deref for FrmLogin {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmLogin {
    /// Monta a instância de um frmLogin recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            scrLogin: ScrollBox { id: handles::resolve(ui, root, "scrLogin", "ScrollBox", &mut problems) },
            pnlCartao: Panel { id: handles::resolve(ui, root, "pnlCartao", "Panel", &mut problems) },
            imgLogo: Image { id: handles::resolve(ui, root, "imgLogo", "Image", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblUsuario: Label { id: handles::resolve(ui, root, "lblUsuario", "Label", &mut problems) },
            edtUsuario: Edit { id: handles::resolve(ui, root, "edtUsuario", "Edit", &mut problems) },
            lblSenha: Label { id: handles::resolve(ui, root, "lblSenha", "Label", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            pnlErro: Panel { id: handles::resolve(ui, root, "pnlErro", "Panel", &mut problems) },
            lblErro: Label { id: handles::resolve(ui, root, "lblErro", "Label", &mut problems) },
            pnlSucesso: Panel { id: handles::resolve(ui, root, "pnlSucesso", "Panel", &mut problems) },
            lblSucesso: Label { id: handles::resolve(ui, root, "lblSucesso", "Label", &mut problems) },
            btnEntrar: Button { id: handles::resolve(ui, root, "btnEntrar", "Button", &mut problems) },
            btnCriarConta: Button { id: handles::resolve(ui, root, "btnCriarConta", "Button", &mut problems) },
            lytServidor: Layout { id: handles::resolve(ui, root, "lytServidor", "Layout", &mut problems) },
            btnTrocarServidor: Button { id: handles::resolve(ui, root, "btnTrocarServidor", "Button", &mut problems) },
            lblServidor: Label { id: handles::resolve(ui, root, "lblServidor", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmLogin não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmLoginComponents {
            form: instance.form,
            scrLogin: instance.scrLogin,
            pnlCartao: instance.pnlCartao,
            imgLogo: instance.imgLogo,
            lblTitulo: instance.lblTitulo,
            lblUsuario: instance.lblUsuario,
            edtUsuario: instance.edtUsuario,
            lblSenha: instance.lblSenha,
            edtSenha: instance.edtSenha,
            pnlErro: instance.pnlErro,
            lblErro: instance.lblErro,
            pnlSucesso: instance.pnlSucesso,
            lblSucesso: instance.lblSucesso,
            btnEntrar: instance.btnEntrar,
            btnCriarConta: instance.btnCriarConta,
            lytServidor: instance.lytServidor,
            btnTrocarServidor: instance.btnTrocarServidor,
            lblServidor: instance.lblServidor,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmLogin aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmLogin chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmLoginComponents> {
        ui.form_components(ui.find_path("frmLogin")?)
    }

    /// Cria o frmLogin (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmLogin")
    }

    /// Cria mais um frmLogin dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmLogin`, `frmLogin2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmLoginComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmLogin")?;
        let name = ui.free_name_in(parent, "frmLogin");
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

    /// Os componentes de uma instância do frmLogin (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmLoginComponents> {
        ui.form_components(root)
    }

    /// O frmLogin aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmLogin, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmLogin> {
        ui.form_instance(ui.find_path("frmLogin")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmLogin> {
        let form = ui.find_path("frmLogin")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnEntrar" => Some(self.btnEntrar),
            "btnCriarConta" => Some(self.btnCriarConta),
            "btnTrocarServidor" => Some(self.btnTrocarServidor),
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
            "edtUsuario" => Some(self.edtUsuario),
            "edtSenha" => Some(self.edtSenha),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgLogo" => Some(self.imgLogo),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblUsuario" => Some(self.lblUsuario),
            "lblSenha" => Some(self.lblSenha),
            "lblErro" => Some(self.lblErro),
            "lblSucesso" => Some(self.lblSucesso),
            "lblServidor" => Some(self.lblServidor),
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
            "lytServidor" => Some(self.lytServidor),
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
            "pnlCartao" => Some(self.pnlCartao),
            "pnlErro" => Some(self.pnlErro),
            "pnlSucesso" => Some(self.pnlSucesso),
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
            "scrLogin" => Some(self.scrLogin),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}

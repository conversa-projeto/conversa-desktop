
/// O form frmCadastro: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmCadastro {
    pub form: Form,
    pub scrCadastro: ScrollBox,
    pub pnlCartao: Panel,
    pub imgLogo: Image,
    pub lblTitulo: Label,
    pub lblSubtitulo: Label,
    pub lblNome: Label,
    pub edtNome: Edit,
    pub lblUsuario: Label,
    pub edtUsuario: Edit,
    pub lblEmail: Label,
    pub edtEmail: Edit,
    pub lblSenha: Label,
    pub edtSenha: Edit,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub btnCadastrar: Button,
    pub btnJaTenhoConta: Button,
    pub data: super::cadastro_cadastro::Data,
}

/// Os componentes do frmCadastro sem o estado, para o código fora dos handlers
/// (`FrmCadastro::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmCadastroComponents {
    pub form: Form,
    pub scrCadastro: ScrollBox,
    pub pnlCartao: Panel,
    pub imgLogo: Image,
    pub lblTitulo: Label,
    pub lblSubtitulo: Label,
    pub lblNome: Label,
    pub edtNome: Edit,
    pub lblUsuario: Label,
    pub edtUsuario: Edit,
    pub lblEmail: Label,
    pub edtEmail: Edit,
    pub lblSenha: Label,
    pub edtSenha: Edit,
    pub pnlErro: Panel,
    pub lblErro: Label,
    pub btnCadastrar: Button,
    pub btnJaTenhoConta: Button,
}

impl std::ops::Deref for FrmCadastro {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmCadastro {
    /// Monta a instância de um frmCadastro recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            scrCadastro: ScrollBox { id: handles::resolve(ui, root, "scrCadastro", "ScrollBox", &mut problems) },
            pnlCartao: Panel { id: handles::resolve(ui, root, "pnlCartao", "Panel", &mut problems) },
            imgLogo: Image { id: handles::resolve(ui, root, "imgLogo", "Image", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblSubtitulo: Label { id: handles::resolve(ui, root, "lblSubtitulo", "Label", &mut problems) },
            lblNome: Label { id: handles::resolve(ui, root, "lblNome", "Label", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            lblUsuario: Label { id: handles::resolve(ui, root, "lblUsuario", "Label", &mut problems) },
            edtUsuario: Edit { id: handles::resolve(ui, root, "edtUsuario", "Edit", &mut problems) },
            lblEmail: Label { id: handles::resolve(ui, root, "lblEmail", "Label", &mut problems) },
            edtEmail: Edit { id: handles::resolve(ui, root, "edtEmail", "Edit", &mut problems) },
            lblSenha: Label { id: handles::resolve(ui, root, "lblSenha", "Label", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            pnlErro: Panel { id: handles::resolve(ui, root, "pnlErro", "Panel", &mut problems) },
            lblErro: Label { id: handles::resolve(ui, root, "lblErro", "Label", &mut problems) },
            btnCadastrar: Button { id: handles::resolve(ui, root, "btnCadastrar", "Button", &mut problems) },
            btnJaTenhoConta: Button { id: handles::resolve(ui, root, "btnJaTenhoConta", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmCadastro não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmCadastroComponents {
            form: instance.form,
            scrCadastro: instance.scrCadastro,
            pnlCartao: instance.pnlCartao,
            imgLogo: instance.imgLogo,
            lblTitulo: instance.lblTitulo,
            lblSubtitulo: instance.lblSubtitulo,
            lblNome: instance.lblNome,
            edtNome: instance.edtNome,
            lblUsuario: instance.lblUsuario,
            edtUsuario: instance.edtUsuario,
            lblEmail: instance.lblEmail,
            edtEmail: instance.edtEmail,
            lblSenha: instance.lblSenha,
            edtSenha: instance.edtSenha,
            pnlErro: instance.pnlErro,
            lblErro: instance.lblErro,
            btnCadastrar: instance.btnCadastrar,
            btnJaTenhoConta: instance.btnJaTenhoConta,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmCadastro aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmCadastro chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmCadastroComponents> {
        ui.form_components(ui.find_path("frmCadastro")?)
    }

    /// Cria o frmCadastro (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmCadastro")
    }

    /// Cria mais um frmCadastro dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmCadastro`, `frmCadastro2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmCadastroComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmCadastro")?;
        let name = ui.free_name_in(parent, "frmCadastro");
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

    /// Os componentes de uma instância do frmCadastro (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmCadastroComponents> {
        ui.form_components(root)
    }

    /// O frmCadastro aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmCadastro, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmCadastro> {
        ui.form_instance(ui.find_path("frmCadastro")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmCadastro> {
        let form = ui.find_path("frmCadastro")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnCadastrar" => Some(self.btnCadastrar),
            "btnJaTenhoConta" => Some(self.btnJaTenhoConta),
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
            "edtUsuario" => Some(self.edtUsuario),
            "edtEmail" => Some(self.edtEmail),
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
            "lblSubtitulo" => Some(self.lblSubtitulo),
            "lblNome" => Some(self.lblNome),
            "lblUsuario" => Some(self.lblUsuario),
            "lblEmail" => Some(self.lblEmail),
            "lblSenha" => Some(self.lblSenha),
            "lblErro" => Some(self.lblErro),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlCartao" => Some(self.pnlCartao),
            "pnlErro" => Some(self.pnlErro),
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
            "scrCadastro" => Some(self.scrCadastro),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}

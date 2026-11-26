
/// O form frmServidor: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmServidor {
    pub form: Form,
    pub lblTitulo: Label,
    pub lblExplicacao: Label,
    pub edtEndereco: Edit,
    pub lblNormalizado: Label,
    pub lytBotoes: Layout,
    pub btnSalvar: Button,
    pub btnTestar: Button,
    pub lblAviso: Label,
    pub data: super::servidor_servidor::Data,
}

/// Os componentes do frmServidor sem o estado, para o código fora dos handlers
/// (`FrmServidor::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmServidorComponents {
    pub form: Form,
    pub lblTitulo: Label,
    pub lblExplicacao: Label,
    pub edtEndereco: Edit,
    pub lblNormalizado: Label,
    pub lytBotoes: Layout,
    pub btnSalvar: Button,
    pub btnTestar: Button,
    pub lblAviso: Label,
}

impl std::ops::Deref for FrmServidor {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmServidor {
    /// Monta a instância de um frmServidor recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblExplicacao: Label { id: handles::resolve(ui, root, "lblExplicacao", "Label", &mut problems) },
            edtEndereco: Edit { id: handles::resolve(ui, root, "edtEndereco", "Edit", &mut problems) },
            lblNormalizado: Label { id: handles::resolve(ui, root, "lblNormalizado", "Label", &mut problems) },
            lytBotoes: Layout { id: handles::resolve(ui, root, "lytBotoes", "Layout", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            btnTestar: Button { id: handles::resolve(ui, root, "btnTestar", "Button", &mut problems) },
            lblAviso: Label { id: handles::resolve(ui, root, "lblAviso", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmServidor não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmServidorComponents {
            form: instance.form,
            lblTitulo: instance.lblTitulo,
            lblExplicacao: instance.lblExplicacao,
            edtEndereco: instance.edtEndereco,
            lblNormalizado: instance.lblNormalizado,
            lytBotoes: instance.lytBotoes,
            btnSalvar: instance.btnSalvar,
            btnTestar: instance.btnTestar,
            lblAviso: instance.lblAviso,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmServidor aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmServidor chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmServidorComponents> {
        ui.form_components(ui.find_path("frmServidor")?)
    }

    /// Cria o frmServidor (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmServidor")
    }

    /// Cria mais um frmServidor dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmServidor`, `frmServidor2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmServidorComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmServidor")?;
        let name = ui.free_name_in(parent, "frmServidor");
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

    /// Os componentes de uma instância do frmServidor (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmServidorComponents> {
        ui.form_components(root)
    }

    /// O frmServidor aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmServidor, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmServidor> {
        ui.form_instance(ui.find_path("frmServidor")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmServidor> {
        let form = ui.find_path("frmServidor")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSalvar" => Some(self.btnSalvar),
            "btnTestar" => Some(self.btnTestar),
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
            "edtEndereco" => Some(self.edtEndereco),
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
            "lblTitulo" => Some(self.lblTitulo),
            "lblExplicacao" => Some(self.lblExplicacao),
            "lblNormalizado" => Some(self.lblNormalizado),
            "lblAviso" => Some(self.lblAviso),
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
            "lytBotoes" => Some(self.lytBotoes),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }
}

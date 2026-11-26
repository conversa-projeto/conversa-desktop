
/// O form frmConfirmacao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmConfirmacao {
    pub form: Form,
    pub lblTitulo: Label,
    pub lytBotoes: Layout,
    pub btnConfirmar: Button,
    pub btnCancelar: Button,
    pub lblMensagem: Label,
    pub data: super::componentes_confirmacao::Data,
}

/// Os componentes do frmConfirmacao sem o estado, para o código fora dos handlers
/// (`FrmConfirmacao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmConfirmacaoComponents {
    pub form: Form,
    pub lblTitulo: Label,
    pub lytBotoes: Layout,
    pub btnConfirmar: Button,
    pub btnCancelar: Button,
    pub lblMensagem: Label,
}

impl std::ops::Deref for FrmConfirmacao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmConfirmacao {
    /// Monta a instância de um frmConfirmacao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lytBotoes: Layout { id: handles::resolve(ui, root, "lytBotoes", "Layout", &mut problems) },
            btnConfirmar: Button { id: handles::resolve(ui, root, "btnConfirmar", "Button", &mut problems) },
            btnCancelar: Button { id: handles::resolve(ui, root, "btnCancelar", "Button", &mut problems) },
            lblMensagem: Label { id: handles::resolve(ui, root, "lblMensagem", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmConfirmacao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmConfirmacaoComponents {
            form: instance.form,
            lblTitulo: instance.lblTitulo,
            lytBotoes: instance.lytBotoes,
            btnConfirmar: instance.btnConfirmar,
            btnCancelar: instance.btnCancelar,
            lblMensagem: instance.lblMensagem,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmConfirmacao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmConfirmacao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmConfirmacaoComponents> {
        ui.form_components(ui.find_path("frmConfirmacao")?)
    }

    /// Cria o frmConfirmacao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmConfirmacao")
    }

    /// Cria mais um frmConfirmacao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmConfirmacao`, `frmConfirmacao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmConfirmacaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmConfirmacao")?;
        let name = ui.free_name_in(parent, "frmConfirmacao");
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

    /// Os componentes de uma instância do frmConfirmacao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmConfirmacaoComponents> {
        ui.form_components(root)
    }

    /// O frmConfirmacao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmConfirmacao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmConfirmacao> {
        ui.form_instance(ui.find_path("frmConfirmacao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmConfirmacao> {
        let form = ui.find_path("frmConfirmacao")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnConfirmar" => Some(self.btnConfirmar),
            "btnCancelar" => Some(self.btnCancelar),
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
            "lblTitulo" => Some(self.lblTitulo),
            "lblMensagem" => Some(self.lblMensagem),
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

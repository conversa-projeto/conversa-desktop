
/// O form frmInserirCodigo: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmInserirCodigo {
    pub form: Form,
    pub lytCabecalhoCodigo: Layout,
    pub btnFecharCodigo: Button,
    pub lblTituloCodigo: Label,
    pub cbxLinguagemCodigo: ComboBox,
    pub lytBotoesCodigo: Layout,
    pub btnEnviarCodigo: Button,
    pub btnInserirCodigo: Button,
    pub btnCancelarCodigo: Button,
    pub memCodigo: Memo,
    pub data: super::chat_inserir_codigo::Data,
}

/// Os componentes do frmInserirCodigo sem o estado, para o código fora dos handlers
/// (`FrmInserirCodigo::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmInserirCodigoComponents {
    pub form: Form,
    pub lytCabecalhoCodigo: Layout,
    pub btnFecharCodigo: Button,
    pub lblTituloCodigo: Label,
    pub cbxLinguagemCodigo: ComboBox,
    pub lytBotoesCodigo: Layout,
    pub btnEnviarCodigo: Button,
    pub btnInserirCodigo: Button,
    pub btnCancelarCodigo: Button,
    pub memCodigo: Memo,
}

impl std::ops::Deref for FrmInserirCodigo {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmInserirCodigo {
    /// Monta a instância de um frmInserirCodigo recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoCodigo: Layout { id: handles::resolve(ui, root, "lytCabecalhoCodigo", "Layout", &mut problems) },
            btnFecharCodigo: Button { id: handles::resolve(ui, root, "btnFecharCodigo", "Button", &mut problems) },
            lblTituloCodigo: Label { id: handles::resolve(ui, root, "lblTituloCodigo", "Label", &mut problems) },
            cbxLinguagemCodigo: ComboBox { id: handles::resolve(ui, root, "cbxLinguagemCodigo", "ComboBox", &mut problems) },
            lytBotoesCodigo: Layout { id: handles::resolve(ui, root, "lytBotoesCodigo", "Layout", &mut problems) },
            btnEnviarCodigo: Button { id: handles::resolve(ui, root, "btnEnviarCodigo", "Button", &mut problems) },
            btnInserirCodigo: Button { id: handles::resolve(ui, root, "btnInserirCodigo", "Button", &mut problems) },
            btnCancelarCodigo: Button { id: handles::resolve(ui, root, "btnCancelarCodigo", "Button", &mut problems) },
            memCodigo: Memo { id: handles::resolve(ui, root, "memCodigo", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmInserirCodigo não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmInserirCodigoComponents {
            form: instance.form,
            lytCabecalhoCodigo: instance.lytCabecalhoCodigo,
            btnFecharCodigo: instance.btnFecharCodigo,
            lblTituloCodigo: instance.lblTituloCodigo,
            cbxLinguagemCodigo: instance.cbxLinguagemCodigo,
            lytBotoesCodigo: instance.lytBotoesCodigo,
            btnEnviarCodigo: instance.btnEnviarCodigo,
            btnInserirCodigo: instance.btnInserirCodigo,
            btnCancelarCodigo: instance.btnCancelarCodigo,
            memCodigo: instance.memCodigo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmInserirCodigo aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmInserirCodigo chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmInserirCodigoComponents> {
        ui.form_components(ui.find_path("frmInserirCodigo")?)
    }

    /// Cria o frmInserirCodigo (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmInserirCodigo")
    }

    /// Cria mais um frmInserirCodigo dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmInserirCodigo`, `frmInserirCodigo2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmInserirCodigoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmInserirCodigo")?;
        let name = ui.free_name_in(parent, "frmInserirCodigo");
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

    /// Os componentes de uma instância do frmInserirCodigo (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmInserirCodigoComponents> {
        ui.form_components(root)
    }

    /// O frmInserirCodigo aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmInserirCodigo, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmInserirCodigo> {
        ui.form_instance(ui.find_path("frmInserirCodigo")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmInserirCodigo> {
        let form = ui.find_path("frmInserirCodigo")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharCodigo" => Some(self.btnFecharCodigo),
            "btnEnviarCodigo" => Some(self.btnEnviarCodigo),
            "btnInserirCodigo" => Some(self.btnInserirCodigo),
            "btnCancelarCodigo" => Some(self.btnCancelarCodigo),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbxLinguagemCodigo" => Some(self.cbxLinguagemCodigo),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloCodigo" => Some(self.lblTituloCodigo),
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
            "lytCabecalhoCodigo" => Some(self.lytCabecalhoCodigo),
            "lytBotoesCodigo" => Some(self.lytBotoesCodigo),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memCodigo" => Some(self.memCodigo),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }
}

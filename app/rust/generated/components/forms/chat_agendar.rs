
/// O form frmAgendar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAgendar {
    pub form: Form,
    pub lytCabecalhoAgendar: Layout,
    pub btnFecharAgendar: Button,
    pub lblTituloAgendar: Label,
    pub lblData: Label,
    pub dteData: DateEdit,
    pub lblHora: Label,
    pub tmeHora: TimeEdit,
    pub lblErroAgendar: Label,
    pub lytBotoesAgendar: Layout,
    pub btnConfirmarAgendar: Button,
    pub btnCancelarAgendar: Button,
    pub data: super::chat_agendar::Data,
}

/// Os componentes do frmAgendar sem o estado, para o código fora dos handlers
/// (`FrmAgendar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAgendarComponents {
    pub form: Form,
    pub lytCabecalhoAgendar: Layout,
    pub btnFecharAgendar: Button,
    pub lblTituloAgendar: Label,
    pub lblData: Label,
    pub dteData: DateEdit,
    pub lblHora: Label,
    pub tmeHora: TimeEdit,
    pub lblErroAgendar: Label,
    pub lytBotoesAgendar: Layout,
    pub btnConfirmarAgendar: Button,
    pub btnCancelarAgendar: Button,
}

impl std::ops::Deref for FrmAgendar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAgendar {
    /// Monta a instância de um frmAgendar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoAgendar: Layout { id: handles::resolve(ui, root, "lytCabecalhoAgendar", "Layout", &mut problems) },
            btnFecharAgendar: Button { id: handles::resolve(ui, root, "btnFecharAgendar", "Button", &mut problems) },
            lblTituloAgendar: Label { id: handles::resolve(ui, root, "lblTituloAgendar", "Label", &mut problems) },
            lblData: Label { id: handles::resolve(ui, root, "lblData", "Label", &mut problems) },
            dteData: DateEdit { id: handles::resolve(ui, root, "dteData", "DateEdit", &mut problems) },
            lblHora: Label { id: handles::resolve(ui, root, "lblHora", "Label", &mut problems) },
            tmeHora: TimeEdit { id: handles::resolve(ui, root, "tmeHora", "TimeEdit", &mut problems) },
            lblErroAgendar: Label { id: handles::resolve(ui, root, "lblErroAgendar", "Label", &mut problems) },
            lytBotoesAgendar: Layout { id: handles::resolve(ui, root, "lytBotoesAgendar", "Layout", &mut problems) },
            btnConfirmarAgendar: Button { id: handles::resolve(ui, root, "btnConfirmarAgendar", "Button", &mut problems) },
            btnCancelarAgendar: Button { id: handles::resolve(ui, root, "btnCancelarAgendar", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAgendar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAgendarComponents {
            form: instance.form,
            lytCabecalhoAgendar: instance.lytCabecalhoAgendar,
            btnFecharAgendar: instance.btnFecharAgendar,
            lblTituloAgendar: instance.lblTituloAgendar,
            lblData: instance.lblData,
            dteData: instance.dteData,
            lblHora: instance.lblHora,
            tmeHora: instance.tmeHora,
            lblErroAgendar: instance.lblErroAgendar,
            lytBotoesAgendar: instance.lytBotoesAgendar,
            btnConfirmarAgendar: instance.btnConfirmarAgendar,
            btnCancelarAgendar: instance.btnCancelarAgendar,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAgendar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAgendar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAgendarComponents> {
        ui.form_components(ui.find_path("frmAgendar")?)
    }

    /// Cria o frmAgendar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAgendar")
    }

    /// Cria mais um frmAgendar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAgendar`, `frmAgendar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAgendarComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAgendar")?;
        let name = ui.free_name_in(parent, "frmAgendar");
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

    /// Os componentes de uma instância do frmAgendar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAgendarComponents> {
        ui.form_components(root)
    }

    /// O frmAgendar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAgendar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAgendar> {
        ui.form_instance(ui.find_path("frmAgendar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAgendar> {
        let form = ui.find_path("frmAgendar")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharAgendar" => Some(self.btnFecharAgendar),
            "btnConfirmarAgendar" => Some(self.btnConfirmarAgendar),
            "btnCancelarAgendar" => Some(self.btnCancelarAgendar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O DateEdit deste form com o nome (`None` se não há um DateEdit com ele).
    pub fn find_date_edit(&self, name: &str) -> Option<DateEdit> {
        match name {
            "dteData" => Some(self.dteData),
            _ => None,
        }
    }

    /// O DateEdit que disparou o evento (`None` se o `sender` não é um DateEdit deste form).
    pub fn sender_as_date_edit(&self, ui: &Ui, sender: ComponentId) -> Option<DateEdit> {
        self.find_date_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloAgendar" => Some(self.lblTituloAgendar),
            "lblData" => Some(self.lblData),
            "lblHora" => Some(self.lblHora),
            "lblErroAgendar" => Some(self.lblErroAgendar),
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
            "lytCabecalhoAgendar" => Some(self.lytCabecalhoAgendar),
            "lytBotoesAgendar" => Some(self.lytBotoesAgendar),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O TimeEdit deste form com o nome (`None` se não há um TimeEdit com ele).
    pub fn find_time_edit(&self, name: &str) -> Option<TimeEdit> {
        match name {
            "tmeHora" => Some(self.tmeHora),
            _ => None,
        }
    }

    /// O TimeEdit que disparou o evento (`None` se o `sender` não é um TimeEdit deste form).
    pub fn sender_as_time_edit(&self, ui: &Ui, sender: ComponentId) -> Option<TimeEdit> {
        self.find_time_edit(ui.name(sender)?)
    }
}

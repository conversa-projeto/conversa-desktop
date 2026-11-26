
/// O form frmChamadaRecebida: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmChamadaRecebida {
    pub form: Form,
    pub lytIconeRecebida: Layout,
    pub pnlIconeRecebida: Panel,
    pub icoTipoRecebida: Icon,
    pub lblTituloRecebida: Label,
    pub lblQuemLiga: Label,
    pub lblTipoRecebida: Label,
    pub lytBotoesRecebida: Layout,
    pub lytCentroDosBotoes: Layout,
    pub lytRecusar: Layout,
    pub btnRecusar: Button,
    pub lblRecusar: Label,
    pub lytAtender: Layout,
    pub btnAtender: Button,
    pub lblAtender: Label,
    pub lytSoAssistir: Layout,
    pub btnSoAssistir: Button,
    pub ntfChamada: Notification,
    pub data: super::chamada_recebida::Data,
}

/// Os componentes do frmChamadaRecebida sem o estado, para o código fora dos handlers
/// (`FrmChamadaRecebida::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmChamadaRecebidaComponents {
    pub form: Form,
    pub lytIconeRecebida: Layout,
    pub pnlIconeRecebida: Panel,
    pub icoTipoRecebida: Icon,
    pub lblTituloRecebida: Label,
    pub lblQuemLiga: Label,
    pub lblTipoRecebida: Label,
    pub lytBotoesRecebida: Layout,
    pub lytCentroDosBotoes: Layout,
    pub lytRecusar: Layout,
    pub btnRecusar: Button,
    pub lblRecusar: Label,
    pub lytAtender: Layout,
    pub btnAtender: Button,
    pub lblAtender: Label,
    pub lytSoAssistir: Layout,
    pub btnSoAssistir: Button,
    pub ntfChamada: Notification,
}

impl std::ops::Deref for FrmChamadaRecebida {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmChamadaRecebida {
    /// Monta a instância de um frmChamadaRecebida recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytIconeRecebida: Layout { id: handles::resolve(ui, root, "lytIconeRecebida", "Layout", &mut problems) },
            pnlIconeRecebida: Panel { id: handles::resolve(ui, root, "pnlIconeRecebida", "Panel", &mut problems) },
            icoTipoRecebida: Icon { id: handles::resolve(ui, root, "icoTipoRecebida", "Icon", &mut problems) },
            lblTituloRecebida: Label { id: handles::resolve(ui, root, "lblTituloRecebida", "Label", &mut problems) },
            lblQuemLiga: Label { id: handles::resolve(ui, root, "lblQuemLiga", "Label", &mut problems) },
            lblTipoRecebida: Label { id: handles::resolve(ui, root, "lblTipoRecebida", "Label", &mut problems) },
            lytBotoesRecebida: Layout { id: handles::resolve(ui, root, "lytBotoesRecebida", "Layout", &mut problems) },
            lytCentroDosBotoes: Layout { id: handles::resolve(ui, root, "lytCentroDosBotoes", "Layout", &mut problems) },
            lytRecusar: Layout { id: handles::resolve(ui, root, "lytRecusar", "Layout", &mut problems) },
            btnRecusar: Button { id: handles::resolve(ui, root, "btnRecusar", "Button", &mut problems) },
            lblRecusar: Label { id: handles::resolve(ui, root, "lblRecusar", "Label", &mut problems) },
            lytAtender: Layout { id: handles::resolve(ui, root, "lytAtender", "Layout", &mut problems) },
            btnAtender: Button { id: handles::resolve(ui, root, "btnAtender", "Button", &mut problems) },
            lblAtender: Label { id: handles::resolve(ui, root, "lblAtender", "Label", &mut problems) },
            lytSoAssistir: Layout { id: handles::resolve(ui, root, "lytSoAssistir", "Layout", &mut problems) },
            btnSoAssistir: Button { id: handles::resolve(ui, root, "btnSoAssistir", "Button", &mut problems) },
            ntfChamada: Notification { id: handles::resolve(ui, root, "ntfChamada", "Notification", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmChamadaRecebida não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmChamadaRecebidaComponents {
            form: instance.form,
            lytIconeRecebida: instance.lytIconeRecebida,
            pnlIconeRecebida: instance.pnlIconeRecebida,
            icoTipoRecebida: instance.icoTipoRecebida,
            lblTituloRecebida: instance.lblTituloRecebida,
            lblQuemLiga: instance.lblQuemLiga,
            lblTipoRecebida: instance.lblTipoRecebida,
            lytBotoesRecebida: instance.lytBotoesRecebida,
            lytCentroDosBotoes: instance.lytCentroDosBotoes,
            lytRecusar: instance.lytRecusar,
            btnRecusar: instance.btnRecusar,
            lblRecusar: instance.lblRecusar,
            lytAtender: instance.lytAtender,
            btnAtender: instance.btnAtender,
            lblAtender: instance.lblAtender,
            lytSoAssistir: instance.lytSoAssistir,
            btnSoAssistir: instance.btnSoAssistir,
            ntfChamada: instance.ntfChamada,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmChamadaRecebida aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmChamadaRecebida chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmChamadaRecebidaComponents> {
        ui.form_components(ui.find_path("frmChamadaRecebida")?)
    }

    /// Cria o frmChamadaRecebida (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmChamadaRecebida")
    }

    /// Cria mais um frmChamadaRecebida dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmChamadaRecebida`, `frmChamadaRecebida2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmChamadaRecebidaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmChamadaRecebida")?;
        let name = ui.free_name_in(parent, "frmChamadaRecebida");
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

    /// Os componentes de uma instância do frmChamadaRecebida (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmChamadaRecebidaComponents> {
        ui.form_components(root)
    }

    /// O frmChamadaRecebida aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmChamadaRecebida, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmChamadaRecebida> {
        ui.form_instance(ui.find_path("frmChamadaRecebida")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmChamadaRecebida> {
        let form = ui.find_path("frmChamadaRecebida")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnRecusar" => Some(self.btnRecusar),
            "btnAtender" => Some(self.btnAtender),
            "btnSoAssistir" => Some(self.btnSoAssistir),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoTipoRecebida" => Some(self.icoTipoRecebida),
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
            "lblTituloRecebida" => Some(self.lblTituloRecebida),
            "lblQuemLiga" => Some(self.lblQuemLiga),
            "lblTipoRecebida" => Some(self.lblTipoRecebida),
            "lblRecusar" => Some(self.lblRecusar),
            "lblAtender" => Some(self.lblAtender),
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
            "lytIconeRecebida" => Some(self.lytIconeRecebida),
            "lytBotoesRecebida" => Some(self.lytBotoesRecebida),
            "lytCentroDosBotoes" => Some(self.lytCentroDosBotoes),
            "lytRecusar" => Some(self.lytRecusar),
            "lytAtender" => Some(self.lytAtender),
            "lytSoAssistir" => Some(self.lytSoAssistir),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Notification deste form com o nome (`None` se não há um Notification com ele).
    pub fn find_notification(&self, name: &str) -> Option<Notification> {
        match name {
            "ntfChamada" => Some(self.ntfChamada),
            _ => None,
        }
    }

    /// O Notification que disparou o evento (`None` se o `sender` não é um Notification deste form).
    pub fn sender_as_notification(&self, ui: &Ui, sender: ComponentId) -> Option<Notification> {
        self.find_notification(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlIconeRecebida" => Some(self.pnlIconeRecebida),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}

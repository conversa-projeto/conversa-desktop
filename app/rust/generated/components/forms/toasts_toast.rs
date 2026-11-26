
/// O form frmToast: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmToast {
    pub form: Form,
    pub ntfMensagem: Notification,
    pub data: super::toasts_toast::Data,
}

/// Os componentes do frmToast sem o estado, para o código fora dos handlers
/// (`FrmToast::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmToastComponents {
    pub form: Form,
    pub ntfMensagem: Notification,
}

impl std::ops::Deref for FrmToast {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmToast {
    /// Monta a instância de um frmToast recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            ntfMensagem: Notification { id: handles::resolve(ui, root, "ntfMensagem", "Notification", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmToast não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmToastComponents {
            form: instance.form,
            ntfMensagem: instance.ntfMensagem,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmToast aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmToast chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmToastComponents> {
        ui.form_components(ui.find_path("frmToast")?)
    }

    /// Cria o frmToast (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmToast")
    }

    /// Cria mais um frmToast dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmToast`, `frmToast2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmToastComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmToast")?;
        let name = ui.free_name_in(parent, "frmToast");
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

    /// Os componentes de uma instância do frmToast (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmToastComponents> {
        ui.form_components(root)
    }

    /// O frmToast aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmToast, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmToast> {
        ui.form_instance(ui.find_path("frmToast")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmToast> {
        let form = ui.find_path("frmToast")?;
        ui.form_instance_mut(form)
    }

    /// O Notification deste form com o nome (`None` se não há um Notification com ele).
    pub fn find_notification(&self, name: &str) -> Option<Notification> {
        match name {
            "ntfMensagem" => Some(self.ntfMensagem),
            _ => None,
        }
    }

    /// O Notification que disparou o evento (`None` se o `sender` não é um Notification deste form).
    pub fn sender_as_notification(&self, ui: &Ui, sender: ComponentId) -> Option<Notification> {
        self.find_notification(ui.name(sender)?)
    }
}

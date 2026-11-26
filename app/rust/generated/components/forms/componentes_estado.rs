
/// O form frmEstado: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmEstado {
    pub form: Form,
    pub lytCarregando: Layout,
    pub lytCarregandoMeio: Layout,
    pub prgCarregando: ProgressCircle,
    pub lblCarregando: Label,
    pub estVazio: EmptyState,
    pub estErro: EmptyState,
    pub data: super::componentes_estado::Data,
}

/// Os componentes do frmEstado sem o estado, para o código fora dos handlers
/// (`FrmEstado::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmEstadoComponents {
    pub form: Form,
    pub lytCarregando: Layout,
    pub lytCarregandoMeio: Layout,
    pub prgCarregando: ProgressCircle,
    pub lblCarregando: Label,
    pub estVazio: EmptyState,
    pub estErro: EmptyState,
}

impl std::ops::Deref for FrmEstado {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmEstado {
    /// Monta a instância de um frmEstado recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCarregando: Layout { id: handles::resolve(ui, root, "lytCarregando", "Layout", &mut problems) },
            lytCarregandoMeio: Layout { id: handles::resolve(ui, root, "lytCarregandoMeio", "Layout", &mut problems) },
            prgCarregando: ProgressCircle { id: handles::resolve(ui, root, "prgCarregando", "ProgressCircle", &mut problems) },
            lblCarregando: Label { id: handles::resolve(ui, root, "lblCarregando", "Label", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            estErro: EmptyState { id: handles::resolve(ui, root, "estErro", "EmptyState", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmEstado não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmEstadoComponents {
            form: instance.form,
            lytCarregando: instance.lytCarregando,
            lytCarregandoMeio: instance.lytCarregandoMeio,
            prgCarregando: instance.prgCarregando,
            lblCarregando: instance.lblCarregando,
            estVazio: instance.estVazio,
            estErro: instance.estErro,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmEstado aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmEstado chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmEstadoComponents> {
        ui.form_components(ui.find_path("frmEstado")?)
    }

    /// Cria o frmEstado (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmEstado")
    }

    /// Cria mais um frmEstado dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmEstado`, `frmEstado2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmEstadoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmEstado")?;
        let name = ui.free_name_in(parent, "frmEstado");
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

    /// Os componentes de uma instância do frmEstado (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmEstadoComponents> {
        ui.form_components(root)
    }

    /// O frmEstado aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmEstado, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmEstado> {
        ui.form_instance(ui.find_path("frmEstado")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmEstado> {
        let form = ui.find_path("frmEstado")?;
        ui.form_instance_mut(form)
    }

    /// O EmptyState deste form com o nome (`None` se não há um EmptyState com ele).
    pub fn find_empty_state(&self, name: &str) -> Option<EmptyState> {
        match name {
            "estVazio" => Some(self.estVazio),
            "estErro" => Some(self.estErro),
            _ => None,
        }
    }

    /// O EmptyState que disparou o evento (`None` se o `sender` não é um EmptyState deste form).
    pub fn sender_as_empty_state(&self, ui: &Ui, sender: ComponentId) -> Option<EmptyState> {
        self.find_empty_state(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblCarregando" => Some(self.lblCarregando),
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
            "lytCarregando" => Some(self.lytCarregando),
            "lytCarregandoMeio" => Some(self.lytCarregandoMeio),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O ProgressCircle deste form com o nome (`None` se não há um ProgressCircle com ele).
    pub fn find_progress_circle(&self, name: &str) -> Option<ProgressCircle> {
        match name {
            "prgCarregando" => Some(self.prgCarregando),
            _ => None,
        }
    }

    /// O ProgressCircle que disparou o evento (`None` se o `sender` não é um ProgressCircle deste form).
    pub fn sender_as_progress_circle(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressCircle> {
        self.find_progress_circle(ui.name(sender)?)
    }
}

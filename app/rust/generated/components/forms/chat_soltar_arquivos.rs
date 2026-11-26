
/// O form frmSoltarArquivos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSoltarArquivos {
    pub form: Form,
    pub pnlCartaoSoltar: Panel,
    pub lytIconeSoltar: Layout,
    pub pnlIconeSoltar: Panel,
    pub icoSoltar: Icon,
    pub lblSoltar: Label,
    pub data: super::chat_soltar_arquivos::Data,
}

/// Os componentes do frmSoltarArquivos sem o estado, para o código fora dos handlers
/// (`FrmSoltarArquivos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSoltarArquivosComponents {
    pub form: Form,
    pub pnlCartaoSoltar: Panel,
    pub lytIconeSoltar: Layout,
    pub pnlIconeSoltar: Panel,
    pub icoSoltar: Icon,
    pub lblSoltar: Label,
}

impl std::ops::Deref for FrmSoltarArquivos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSoltarArquivos {
    /// Monta a instância de um frmSoltarArquivos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCartaoSoltar: Panel { id: handles::resolve(ui, root, "pnlCartaoSoltar", "Panel", &mut problems) },
            lytIconeSoltar: Layout { id: handles::resolve(ui, root, "lytIconeSoltar", "Layout", &mut problems) },
            pnlIconeSoltar: Panel { id: handles::resolve(ui, root, "pnlIconeSoltar", "Panel", &mut problems) },
            icoSoltar: Icon { id: handles::resolve(ui, root, "icoSoltar", "Icon", &mut problems) },
            lblSoltar: Label { id: handles::resolve(ui, root, "lblSoltar", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSoltarArquivos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSoltarArquivosComponents {
            form: instance.form,
            pnlCartaoSoltar: instance.pnlCartaoSoltar,
            lytIconeSoltar: instance.lytIconeSoltar,
            pnlIconeSoltar: instance.pnlIconeSoltar,
            icoSoltar: instance.icoSoltar,
            lblSoltar: instance.lblSoltar,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSoltarArquivos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSoltarArquivos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSoltarArquivosComponents> {
        ui.form_components(ui.find_path("frmSoltarArquivos")?)
    }

    /// Cria o frmSoltarArquivos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSoltarArquivos")
    }

    /// Cria mais um frmSoltarArquivos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSoltarArquivos`, `frmSoltarArquivos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSoltarArquivosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSoltarArquivos")?;
        let name = ui.free_name_in(parent, "frmSoltarArquivos");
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

    /// Os componentes de uma instância do frmSoltarArquivos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSoltarArquivosComponents> {
        ui.form_components(root)
    }

    /// O frmSoltarArquivos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSoltarArquivos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSoltarArquivos> {
        ui.form_instance(ui.find_path("frmSoltarArquivos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSoltarArquivos> {
        let form = ui.find_path("frmSoltarArquivos")?;
        ui.form_instance_mut(form)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoSoltar" => Some(self.icoSoltar),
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
            "lblSoltar" => Some(self.lblSoltar),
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
            "lytIconeSoltar" => Some(self.lytIconeSoltar),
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
            "pnlCartaoSoltar" => Some(self.pnlCartaoSoltar),
            "pnlIconeSoltar" => Some(self.pnlIconeSoltar),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}

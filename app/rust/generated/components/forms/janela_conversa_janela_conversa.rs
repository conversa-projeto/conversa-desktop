
/// O form frmJanelaConversa: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmJanelaConversa {
    pub form: Form,
    pub zonJanelaConversa: FileDropZone,
    pub data: super::janela_conversa_janela_conversa::Data,
}

/// Os componentes do frmJanelaConversa sem o estado, para o código fora dos handlers
/// (`FrmJanelaConversa::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmJanelaConversaComponents {
    pub form: Form,
    pub zonJanelaConversa: FileDropZone,
}

impl std::ops::Deref for FrmJanelaConversa {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmJanelaConversa {
    /// Monta a instância de um frmJanelaConversa recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            zonJanelaConversa: FileDropZone { id: handles::resolve(ui, root, "zonJanelaConversa", "FileDropZone", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmJanelaConversa não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmJanelaConversaComponents {
            form: instance.form,
            zonJanelaConversa: instance.zonJanelaConversa,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmJanelaConversa aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmJanelaConversa chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmJanelaConversaComponents> {
        ui.form_components(ui.find_path("frmJanelaConversa")?)
    }

    /// Cria o frmJanelaConversa (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmJanelaConversa")
    }

    /// Cria mais um frmJanelaConversa dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmJanelaConversa`, `frmJanelaConversa2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmJanelaConversaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmJanelaConversa")?;
        let name = ui.free_name_in(parent, "frmJanelaConversa");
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

    /// Os componentes de uma instância do frmJanelaConversa (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmJanelaConversaComponents> {
        ui.form_components(root)
    }

    /// O frmJanelaConversa aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmJanelaConversa, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmJanelaConversa> {
        ui.form_instance(ui.find_path("frmJanelaConversa")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmJanelaConversa> {
        let form = ui.find_path("frmJanelaConversa")?;
        ui.form_instance_mut(form)
    }

    /// O FileDropZone deste form com o nome (`None` se não há um FileDropZone com ele).
    pub fn find_file_drop_zone(&self, name: &str) -> Option<FileDropZone> {
        match name {
            "zonJanelaConversa" => Some(self.zonJanelaConversa),
            _ => None,
        }
    }

    /// O FileDropZone que disparou o evento (`None` se o `sender` não é um FileDropZone deste form).
    pub fn sender_as_file_drop_zone(&self, ui: &Ui, sender: ComponentId) -> Option<FileDropZone> {
        self.find_file_drop_zone(ui.name(sender)?)
    }
}

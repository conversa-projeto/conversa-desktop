
/// O form frmComponentes: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmComponentes {
    pub form: Form,
    pub bnrAviso: Banner,
    pub lblAvatares: Label,
    pub lytAvatares: Layout,
    pub lblDialogos: Label,
    pub lytDialogos: Layout,
    pub btnConfirmar: Button,
    pub btnPerigo: Button,
    pub btnAviso: Button,
    pub btnFaixa: Button,
    pub lblResposta: Label,
    pub lblEstados: Label,
    pub lytEstados: Layout,
    pub btnCarregando: Button,
    pub btnVazio: Button,
    pub btnErro: Button,
    pub btnConteudo: Button,
    pub pnlEstado: Panel,
    pub lblConteudo: Label,
    pub data: super::componentes_componentes::Data,
}

/// Os componentes do frmComponentes sem o estado, para o código fora dos handlers
/// (`FrmComponentes::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmComponentesComponents {
    pub form: Form,
    pub bnrAviso: Banner,
    pub lblAvatares: Label,
    pub lytAvatares: Layout,
    pub lblDialogos: Label,
    pub lytDialogos: Layout,
    pub btnConfirmar: Button,
    pub btnPerigo: Button,
    pub btnAviso: Button,
    pub btnFaixa: Button,
    pub lblResposta: Label,
    pub lblEstados: Label,
    pub lytEstados: Layout,
    pub btnCarregando: Button,
    pub btnVazio: Button,
    pub btnErro: Button,
    pub btnConteudo: Button,
    pub pnlEstado: Panel,
    pub lblConteudo: Label,
}

impl std::ops::Deref for FrmComponentes {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmComponentes {
    /// Monta a instância de um frmComponentes recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            bnrAviso: Banner { id: handles::resolve(ui, root, "bnrAviso", "Banner", &mut problems) },
            lblAvatares: Label { id: handles::resolve(ui, root, "lblAvatares", "Label", &mut problems) },
            lytAvatares: Layout { id: handles::resolve(ui, root, "lytAvatares", "Layout", &mut problems) },
            lblDialogos: Label { id: handles::resolve(ui, root, "lblDialogos", "Label", &mut problems) },
            lytDialogos: Layout { id: handles::resolve(ui, root, "lytDialogos", "Layout", &mut problems) },
            btnConfirmar: Button { id: handles::resolve(ui, root, "btnConfirmar", "Button", &mut problems) },
            btnPerigo: Button { id: handles::resolve(ui, root, "btnPerigo", "Button", &mut problems) },
            btnAviso: Button { id: handles::resolve(ui, root, "btnAviso", "Button", &mut problems) },
            btnFaixa: Button { id: handles::resolve(ui, root, "btnFaixa", "Button", &mut problems) },
            lblResposta: Label { id: handles::resolve(ui, root, "lblResposta", "Label", &mut problems) },
            lblEstados: Label { id: handles::resolve(ui, root, "lblEstados", "Label", &mut problems) },
            lytEstados: Layout { id: handles::resolve(ui, root, "lytEstados", "Layout", &mut problems) },
            btnCarregando: Button { id: handles::resolve(ui, root, "btnCarregando", "Button", &mut problems) },
            btnVazio: Button { id: handles::resolve(ui, root, "btnVazio", "Button", &mut problems) },
            btnErro: Button { id: handles::resolve(ui, root, "btnErro", "Button", &mut problems) },
            btnConteudo: Button { id: handles::resolve(ui, root, "btnConteudo", "Button", &mut problems) },
            pnlEstado: Panel { id: handles::resolve(ui, root, "pnlEstado", "Panel", &mut problems) },
            lblConteudo: Label { id: handles::resolve(ui, root, "lblConteudo", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmComponentes não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmComponentesComponents {
            form: instance.form,
            bnrAviso: instance.bnrAviso,
            lblAvatares: instance.lblAvatares,
            lytAvatares: instance.lytAvatares,
            lblDialogos: instance.lblDialogos,
            lytDialogos: instance.lytDialogos,
            btnConfirmar: instance.btnConfirmar,
            btnPerigo: instance.btnPerigo,
            btnAviso: instance.btnAviso,
            btnFaixa: instance.btnFaixa,
            lblResposta: instance.lblResposta,
            lblEstados: instance.lblEstados,
            lytEstados: instance.lytEstados,
            btnCarregando: instance.btnCarregando,
            btnVazio: instance.btnVazio,
            btnErro: instance.btnErro,
            btnConteudo: instance.btnConteudo,
            pnlEstado: instance.pnlEstado,
            lblConteudo: instance.lblConteudo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmComponentes aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmComponentes chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmComponentesComponents> {
        ui.form_components(ui.find_path("frmComponentes")?)
    }

    /// Cria o frmComponentes (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmComponentes")
    }

    /// Cria mais um frmComponentes dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmComponentes`, `frmComponentes2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmComponentesComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmComponentes")?;
        let name = ui.free_name_in(parent, "frmComponentes");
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

    /// Os componentes de uma instância do frmComponentes (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmComponentesComponents> {
        ui.form_components(root)
    }

    /// O frmComponentes aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmComponentes, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmComponentes> {
        ui.form_instance(ui.find_path("frmComponentes")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmComponentes> {
        let form = ui.find_path("frmComponentes")?;
        ui.form_instance_mut(form)
    }

    /// O Banner deste form com o nome (`None` se não há um Banner com ele).
    pub fn find_banner(&self, name: &str) -> Option<Banner> {
        match name {
            "bnrAviso" => Some(self.bnrAviso),
            _ => None,
        }
    }

    /// O Banner que disparou o evento (`None` se o `sender` não é um Banner deste form).
    pub fn sender_as_banner(&self, ui: &Ui, sender: ComponentId) -> Option<Banner> {
        self.find_banner(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnConfirmar" => Some(self.btnConfirmar),
            "btnPerigo" => Some(self.btnPerigo),
            "btnAviso" => Some(self.btnAviso),
            "btnFaixa" => Some(self.btnFaixa),
            "btnCarregando" => Some(self.btnCarregando),
            "btnVazio" => Some(self.btnVazio),
            "btnErro" => Some(self.btnErro),
            "btnConteudo" => Some(self.btnConteudo),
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
            "lblAvatares" => Some(self.lblAvatares),
            "lblDialogos" => Some(self.lblDialogos),
            "lblResposta" => Some(self.lblResposta),
            "lblEstados" => Some(self.lblEstados),
            "lblConteudo" => Some(self.lblConteudo),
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
            "lytAvatares" => Some(self.lytAvatares),
            "lytDialogos" => Some(self.lytDialogos),
            "lytEstados" => Some(self.lytEstados),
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
            "pnlEstado" => Some(self.pnlEstado),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}

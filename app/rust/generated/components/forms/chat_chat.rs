
/// O form frmChat: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmChat {
    pub form: Form,
    pub pnlCabecalho: Panel,
    pub btnPesquisar: Button,
    pub btnParticipantes: Button,
    pub btnChamadaVideo: Button,
    pub btnChamadaVoz: Button,
    pub pnlAvatar: Panel,
    pub lytAvatarChat: Layout,
    pub lytTextos: Layout,
    pub lytLinhaTitulo: Layout,
    pub lblTitulo: Label,
    pub bdgBot: Badge,
    pub lytSubtitulo: Layout,
    pub actGravando: ActivityIndicator,
    pub actDigitando: ActivityIndicator,
    pub lblGravando: Label,
    pub lblDigitando: Label,
    pub lblNestaConversa: Label,
    pub lblSubtitulo: Label,
    pub pnlDivisorCabecalho: Panel,
    pub lytMensagens: Layout,
    pub data: super::chat_chat::Data,
}

/// Os componentes do frmChat sem o estado, para o código fora dos handlers
/// (`FrmChat::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmChatComponents {
    pub form: Form,
    pub pnlCabecalho: Panel,
    pub btnPesquisar: Button,
    pub btnParticipantes: Button,
    pub btnChamadaVideo: Button,
    pub btnChamadaVoz: Button,
    pub pnlAvatar: Panel,
    pub lytAvatarChat: Layout,
    pub lytTextos: Layout,
    pub lytLinhaTitulo: Layout,
    pub lblTitulo: Label,
    pub bdgBot: Badge,
    pub lytSubtitulo: Layout,
    pub actGravando: ActivityIndicator,
    pub actDigitando: ActivityIndicator,
    pub lblGravando: Label,
    pub lblDigitando: Label,
    pub lblNestaConversa: Label,
    pub lblSubtitulo: Label,
    pub pnlDivisorCabecalho: Panel,
    pub lytMensagens: Layout,
}

impl std::ops::Deref for FrmChat {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmChat {
    /// Monta a instância de um frmChat recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCabecalho: Panel { id: handles::resolve(ui, root, "pnlCabecalho", "Panel", &mut problems) },
            btnPesquisar: Button { id: handles::resolve(ui, root, "btnPesquisar", "Button", &mut problems) },
            btnParticipantes: Button { id: handles::resolve(ui, root, "btnParticipantes", "Button", &mut problems) },
            btnChamadaVideo: Button { id: handles::resolve(ui, root, "btnChamadaVideo", "Button", &mut problems) },
            btnChamadaVoz: Button { id: handles::resolve(ui, root, "btnChamadaVoz", "Button", &mut problems) },
            pnlAvatar: Panel { id: handles::resolve(ui, root, "pnlAvatar", "Panel", &mut problems) },
            lytAvatarChat: Layout { id: handles::resolve(ui, root, "lytAvatarChat", "Layout", &mut problems) },
            lytTextos: Layout { id: handles::resolve(ui, root, "lytTextos", "Layout", &mut problems) },
            lytLinhaTitulo: Layout { id: handles::resolve(ui, root, "lytLinhaTitulo", "Layout", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            bdgBot: Badge { id: handles::resolve(ui, root, "bdgBot", "Badge", &mut problems) },
            lytSubtitulo: Layout { id: handles::resolve(ui, root, "lytSubtitulo", "Layout", &mut problems) },
            actGravando: ActivityIndicator { id: handles::resolve(ui, root, "actGravando", "ActivityIndicator", &mut problems) },
            actDigitando: ActivityIndicator { id: handles::resolve(ui, root, "actDigitando", "ActivityIndicator", &mut problems) },
            lblGravando: Label { id: handles::resolve(ui, root, "lblGravando", "Label", &mut problems) },
            lblDigitando: Label { id: handles::resolve(ui, root, "lblDigitando", "Label", &mut problems) },
            lblNestaConversa: Label { id: handles::resolve(ui, root, "lblNestaConversa", "Label", &mut problems) },
            lblSubtitulo: Label { id: handles::resolve(ui, root, "lblSubtitulo", "Label", &mut problems) },
            pnlDivisorCabecalho: Panel { id: handles::resolve(ui, root, "pnlDivisorCabecalho", "Panel", &mut problems) },
            lytMensagens: Layout { id: handles::resolve(ui, root, "lytMensagens", "Layout", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmChat não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmChatComponents {
            form: instance.form,
            pnlCabecalho: instance.pnlCabecalho,
            btnPesquisar: instance.btnPesquisar,
            btnParticipantes: instance.btnParticipantes,
            btnChamadaVideo: instance.btnChamadaVideo,
            btnChamadaVoz: instance.btnChamadaVoz,
            pnlAvatar: instance.pnlAvatar,
            lytAvatarChat: instance.lytAvatarChat,
            lytTextos: instance.lytTextos,
            lytLinhaTitulo: instance.lytLinhaTitulo,
            lblTitulo: instance.lblTitulo,
            bdgBot: instance.bdgBot,
            lytSubtitulo: instance.lytSubtitulo,
            actGravando: instance.actGravando,
            actDigitando: instance.actDigitando,
            lblGravando: instance.lblGravando,
            lblDigitando: instance.lblDigitando,
            lblNestaConversa: instance.lblNestaConversa,
            lblSubtitulo: instance.lblSubtitulo,
            pnlDivisorCabecalho: instance.pnlDivisorCabecalho,
            lytMensagens: instance.lytMensagens,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmChat aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`.
    pub fn components(ui: &Ui) -> Option<FrmChatComponents> {
        ui.form_components(ui.find_path("frmChat")?)
    }

    /// Cria o frmChat (ou devolve o que já está criado, como o `CreateForm`); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmChat")
    }

    /// Cria mais um frmChat dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmChat`, `frmChat2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmChatComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmChat")?;
        let name = ui.free_name_in(parent, "frmChat");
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

    /// Os componentes de uma instância do frmChat (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmChatComponents> {
        ui.form_components(root)
    }

    /// O frmChat aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    pub fn get(ui: &Ui) -> Option<&FrmChat> {
        ui.form_instance(ui.find_path("frmChat")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmChat> {
        let form = ui.find_path("frmChat")?;
        ui.form_instance_mut(form)
    }

    /// O ActivityIndicator deste form com o nome (`None` se não há um ActivityIndicator com ele).
    pub fn find_activity_indicator(&self, name: &str) -> Option<ActivityIndicator> {
        match name {
            "actGravando" => Some(self.actGravando),
            "actDigitando" => Some(self.actDigitando),
            _ => None,
        }
    }

    /// O ActivityIndicator que disparou o evento (`None` se o `sender` não é um ActivityIndicator deste form).
    pub fn sender_as_activity_indicator(&self, ui: &Ui, sender: ComponentId) -> Option<ActivityIndicator> {
        self.find_activity_indicator(ui.name(sender)?)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgBot" => Some(self.bdgBot),
            _ => None,
        }
    }

    /// O Badge que disparou o evento (`None` se o `sender` não é um Badge deste form).
    pub fn sender_as_badge(&self, ui: &Ui, sender: ComponentId) -> Option<Badge> {
        self.find_badge(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnPesquisar" => Some(self.btnPesquisar),
            "btnParticipantes" => Some(self.btnParticipantes),
            "btnChamadaVideo" => Some(self.btnChamadaVideo),
            "btnChamadaVoz" => Some(self.btnChamadaVoz),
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
            "lblGravando" => Some(self.lblGravando),
            "lblDigitando" => Some(self.lblDigitando),
            "lblNestaConversa" => Some(self.lblNestaConversa),
            "lblSubtitulo" => Some(self.lblSubtitulo),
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
            "lytAvatarChat" => Some(self.lytAvatarChat),
            "lytTextos" => Some(self.lytTextos),
            "lytLinhaTitulo" => Some(self.lytLinhaTitulo),
            "lytSubtitulo" => Some(self.lytSubtitulo),
            "lytMensagens" => Some(self.lytMensagens),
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
            "pnlCabecalho" => Some(self.pnlCabecalho),
            "pnlAvatar" => Some(self.pnlAvatar),
            "pnlDivisorCabecalho" => Some(self.pnlDivisorCabecalho),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}

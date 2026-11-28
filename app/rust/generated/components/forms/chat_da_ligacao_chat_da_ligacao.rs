
/// O form frmChatDaLigacao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmChatDaLigacao {
    pub form: Form,
    pub pnlRodapeChatDaLigacao: Panel,
    pub btnAbrirChatCompleto: Button,
    pub pnlDivisorChatDaLigacao: Panel,
    pub lblVazioChatDaLigacao: Label,
    pub lytChatDaLigacao: Layout,
    pub data: super::chat_da_ligacao_chat_da_ligacao::Data,
}

/// Os componentes do frmChatDaLigacao sem o estado, para o código fora dos handlers
/// (`FrmChatDaLigacao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmChatDaLigacaoComponents {
    pub form: Form,
    pub pnlRodapeChatDaLigacao: Panel,
    pub btnAbrirChatCompleto: Button,
    pub pnlDivisorChatDaLigacao: Panel,
    pub lblVazioChatDaLigacao: Label,
    pub lytChatDaLigacao: Layout,
}

impl std::ops::Deref for FrmChatDaLigacao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmChatDaLigacao {
    /// Monta a instância de um frmChatDaLigacao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlRodapeChatDaLigacao: Panel { id: handles::resolve(ui, root, "pnlRodapeChatDaLigacao", "Panel", &mut problems) },
            btnAbrirChatCompleto: Button { id: handles::resolve(ui, root, "btnAbrirChatCompleto", "Button", &mut problems) },
            pnlDivisorChatDaLigacao: Panel { id: handles::resolve(ui, root, "pnlDivisorChatDaLigacao", "Panel", &mut problems) },
            lblVazioChatDaLigacao: Label { id: handles::resolve(ui, root, "lblVazioChatDaLigacao", "Label", &mut problems) },
            lytChatDaLigacao: Layout { id: handles::resolve(ui, root, "lytChatDaLigacao", "Layout", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmChatDaLigacao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmChatDaLigacaoComponents {
            form: instance.form,
            pnlRodapeChatDaLigacao: instance.pnlRodapeChatDaLigacao,
            btnAbrirChatCompleto: instance.btnAbrirChatCompleto,
            pnlDivisorChatDaLigacao: instance.pnlDivisorChatDaLigacao,
            lblVazioChatDaLigacao: instance.lblVazioChatDaLigacao,
            lytChatDaLigacao: instance.lytChatDaLigacao,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmChatDaLigacao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmChatDaLigacao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmChatDaLigacaoComponents> {
        ui.form_components(ui.find_path("frmChatDaLigacao")?)
    }

    /// Cria o frmChatDaLigacao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmChatDaLigacao")
    }

    /// Cria mais um frmChatDaLigacao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmChatDaLigacao`, `frmChatDaLigacao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmChatDaLigacaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmChatDaLigacao")?;
        let name = ui.free_name_in(parent, "frmChatDaLigacao");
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

    /// Os componentes de uma instância do frmChatDaLigacao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmChatDaLigacaoComponents> {
        ui.form_components(root)
    }

    /// O frmChatDaLigacao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmChatDaLigacao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmChatDaLigacao> {
        ui.form_instance(ui.find_path("frmChatDaLigacao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmChatDaLigacao> {
        let form = ui.find_path("frmChatDaLigacao")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAbrirChatCompleto" => Some(self.btnAbrirChatCompleto),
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
            "lblVazioChatDaLigacao" => Some(self.lblVazioChatDaLigacao),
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
            "lytChatDaLigacao" => Some(self.lytChatDaLigacao),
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
            "pnlRodapeChatDaLigacao" => Some(self.pnlRodapeChatDaLigacao),
            "pnlDivisorChatDaLigacao" => Some(self.pnlDivisorChatDaLigacao),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}


/// O form frmPrazoVotacao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPrazoVotacao {
    pub form: Form,
    pub lytCabecalhoPrazo: Layout,
    pub btnFecharPrazo: Button,
    pub lblTituloPrazo: Label,
    pub lytCamposPrazo: Layout,
    pub dteNovoPrazo: DateEdit,
    pub tmeNovoPrazo: TimeEdit,
    pub lblErroNovoPrazo: Label,
    pub lytBotoesPrazo: Layout,
    pub btnSalvarPrazo: Button,
    pub btnCancelarPrazo: Button,
    pub btnTirarPrazo: Button,
    pub data: super::chat_prazo_votacao::Data,
}

/// Os componentes do frmPrazoVotacao sem o estado, para o código fora dos handlers
/// (`FrmPrazoVotacao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPrazoVotacaoComponents {
    pub form: Form,
    pub lytCabecalhoPrazo: Layout,
    pub btnFecharPrazo: Button,
    pub lblTituloPrazo: Label,
    pub lytCamposPrazo: Layout,
    pub dteNovoPrazo: DateEdit,
    pub tmeNovoPrazo: TimeEdit,
    pub lblErroNovoPrazo: Label,
    pub lytBotoesPrazo: Layout,
    pub btnSalvarPrazo: Button,
    pub btnCancelarPrazo: Button,
    pub btnTirarPrazo: Button,
}

impl std::ops::Deref for FrmPrazoVotacao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPrazoVotacao {
    /// Monta a instância de um frmPrazoVotacao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoPrazo: Layout { id: handles::resolve(ui, root, "lytCabecalhoPrazo", "Layout", &mut problems) },
            btnFecharPrazo: Button { id: handles::resolve(ui, root, "btnFecharPrazo", "Button", &mut problems) },
            lblTituloPrazo: Label { id: handles::resolve(ui, root, "lblTituloPrazo", "Label", &mut problems) },
            lytCamposPrazo: Layout { id: handles::resolve(ui, root, "lytCamposPrazo", "Layout", &mut problems) },
            dteNovoPrazo: DateEdit { id: handles::resolve(ui, root, "dteNovoPrazo", "DateEdit", &mut problems) },
            tmeNovoPrazo: TimeEdit { id: handles::resolve(ui, root, "tmeNovoPrazo", "TimeEdit", &mut problems) },
            lblErroNovoPrazo: Label { id: handles::resolve(ui, root, "lblErroNovoPrazo", "Label", &mut problems) },
            lytBotoesPrazo: Layout { id: handles::resolve(ui, root, "lytBotoesPrazo", "Layout", &mut problems) },
            btnSalvarPrazo: Button { id: handles::resolve(ui, root, "btnSalvarPrazo", "Button", &mut problems) },
            btnCancelarPrazo: Button { id: handles::resolve(ui, root, "btnCancelarPrazo", "Button", &mut problems) },
            btnTirarPrazo: Button { id: handles::resolve(ui, root, "btnTirarPrazo", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPrazoVotacao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPrazoVotacaoComponents {
            form: instance.form,
            lytCabecalhoPrazo: instance.lytCabecalhoPrazo,
            btnFecharPrazo: instance.btnFecharPrazo,
            lblTituloPrazo: instance.lblTituloPrazo,
            lytCamposPrazo: instance.lytCamposPrazo,
            dteNovoPrazo: instance.dteNovoPrazo,
            tmeNovoPrazo: instance.tmeNovoPrazo,
            lblErroNovoPrazo: instance.lblErroNovoPrazo,
            lytBotoesPrazo: instance.lytBotoesPrazo,
            btnSalvarPrazo: instance.btnSalvarPrazo,
            btnCancelarPrazo: instance.btnCancelarPrazo,
            btnTirarPrazo: instance.btnTirarPrazo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPrazoVotacao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPrazoVotacao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPrazoVotacaoComponents> {
        ui.form_components(ui.find_path("frmPrazoVotacao")?)
    }

    /// Cria o frmPrazoVotacao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPrazoVotacao")
    }

    /// Cria mais um frmPrazoVotacao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPrazoVotacao`, `frmPrazoVotacao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPrazoVotacaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPrazoVotacao")?;
        let name = ui.free_name_in(parent, "frmPrazoVotacao");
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

    /// Os componentes de uma instância do frmPrazoVotacao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPrazoVotacaoComponents> {
        ui.form_components(root)
    }

    /// O frmPrazoVotacao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPrazoVotacao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPrazoVotacao> {
        ui.form_instance(ui.find_path("frmPrazoVotacao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPrazoVotacao> {
        let form = ui.find_path("frmPrazoVotacao")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharPrazo" => Some(self.btnFecharPrazo),
            "btnSalvarPrazo" => Some(self.btnSalvarPrazo),
            "btnCancelarPrazo" => Some(self.btnCancelarPrazo),
            "btnTirarPrazo" => Some(self.btnTirarPrazo),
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
            "dteNovoPrazo" => Some(self.dteNovoPrazo),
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
            "lblTituloPrazo" => Some(self.lblTituloPrazo),
            "lblErroNovoPrazo" => Some(self.lblErroNovoPrazo),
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
            "lytCabecalhoPrazo" => Some(self.lytCabecalhoPrazo),
            "lytCamposPrazo" => Some(self.lytCamposPrazo),
            "lytBotoesPrazo" => Some(self.lytBotoesPrazo),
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
            "tmeNovoPrazo" => Some(self.tmeNovoPrazo),
            _ => None,
        }
    }

    /// O TimeEdit que disparou o evento (`None` se o `sender` não é um TimeEdit deste form).
    pub fn sender_as_time_edit(&self, ui: &Ui, sender: ComponentId) -> Option<TimeEdit> {
        self.find_time_edit(ui.name(sender)?)
    }
}

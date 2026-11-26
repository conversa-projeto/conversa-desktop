
/// O form frmGravacao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmGravacao {
    pub form: Form,
    pub pnlBarraGravacao: Panel,
    pub btnDescartarGravacao: Button,
    pub btnOuvirGravacao: Button,
    pub lytTempoGravacao: Layout,
    pub pnlPontoGravacao: Panel,
    pub anmPontoGravacao: FloatAnimation,
    pub lblTempoGravacao: Label,
    pub btnEnviarGravacao: Button,
    pub btnPausarGravacao: Button,
    pub wavGravacao: Waveform,
    pub tmrGravacao: Timer,
    pub data: super::chat_gravacao::Data,
}

/// Os componentes do frmGravacao sem o estado, para o código fora dos handlers
/// (`FrmGravacao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmGravacaoComponents {
    pub form: Form,
    pub pnlBarraGravacao: Panel,
    pub btnDescartarGravacao: Button,
    pub btnOuvirGravacao: Button,
    pub lytTempoGravacao: Layout,
    pub pnlPontoGravacao: Panel,
    pub anmPontoGravacao: FloatAnimation,
    pub lblTempoGravacao: Label,
    pub btnEnviarGravacao: Button,
    pub btnPausarGravacao: Button,
    pub wavGravacao: Waveform,
    pub tmrGravacao: Timer,
}

impl std::ops::Deref for FrmGravacao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmGravacao {
    /// Monta a instância de um frmGravacao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlBarraGravacao: Panel { id: handles::resolve(ui, root, "pnlBarraGravacao", "Panel", &mut problems) },
            btnDescartarGravacao: Button { id: handles::resolve(ui, root, "btnDescartarGravacao", "Button", &mut problems) },
            btnOuvirGravacao: Button { id: handles::resolve(ui, root, "btnOuvirGravacao", "Button", &mut problems) },
            lytTempoGravacao: Layout { id: handles::resolve(ui, root, "lytTempoGravacao", "Layout", &mut problems) },
            pnlPontoGravacao: Panel { id: handles::resolve(ui, root, "pnlPontoGravacao", "Panel", &mut problems) },
            anmPontoGravacao: FloatAnimation { id: handles::resolve(ui, root, "anmPontoGravacao", "FloatAnimation", &mut problems) },
            lblTempoGravacao: Label { id: handles::resolve(ui, root, "lblTempoGravacao", "Label", &mut problems) },
            btnEnviarGravacao: Button { id: handles::resolve(ui, root, "btnEnviarGravacao", "Button", &mut problems) },
            btnPausarGravacao: Button { id: handles::resolve(ui, root, "btnPausarGravacao", "Button", &mut problems) },
            wavGravacao: Waveform { id: handles::resolve(ui, root, "wavGravacao", "Waveform", &mut problems) },
            tmrGravacao: Timer { id: handles::resolve(ui, root, "tmrGravacao", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmGravacao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmGravacaoComponents {
            form: instance.form,
            pnlBarraGravacao: instance.pnlBarraGravacao,
            btnDescartarGravacao: instance.btnDescartarGravacao,
            btnOuvirGravacao: instance.btnOuvirGravacao,
            lytTempoGravacao: instance.lytTempoGravacao,
            pnlPontoGravacao: instance.pnlPontoGravacao,
            anmPontoGravacao: instance.anmPontoGravacao,
            lblTempoGravacao: instance.lblTempoGravacao,
            btnEnviarGravacao: instance.btnEnviarGravacao,
            btnPausarGravacao: instance.btnPausarGravacao,
            wavGravacao: instance.wavGravacao,
            tmrGravacao: instance.tmrGravacao,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmGravacao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmGravacao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmGravacaoComponents> {
        ui.form_components(ui.find_path("frmGravacao")?)
    }

    /// Cria o frmGravacao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmGravacao")
    }

    /// Cria mais um frmGravacao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmGravacao`, `frmGravacao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmGravacaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmGravacao")?;
        let name = ui.free_name_in(parent, "frmGravacao");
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

    /// Os componentes de uma instância do frmGravacao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmGravacaoComponents> {
        ui.form_components(root)
    }

    /// O frmGravacao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmGravacao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmGravacao> {
        ui.form_instance(ui.find_path("frmGravacao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmGravacao> {
        let form = ui.find_path("frmGravacao")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnDescartarGravacao" => Some(self.btnDescartarGravacao),
            "btnOuvirGravacao" => Some(self.btnOuvirGravacao),
            "btnEnviarGravacao" => Some(self.btnEnviarGravacao),
            "btnPausarGravacao" => Some(self.btnPausarGravacao),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O FloatAnimation deste form com o nome (`None` se não há um FloatAnimation com ele).
    pub fn find_float_animation(&self, name: &str) -> Option<FloatAnimation> {
        match name {
            "anmPontoGravacao" => Some(self.anmPontoGravacao),
            _ => None,
        }
    }

    /// O FloatAnimation que disparou o evento (`None` se o `sender` não é um FloatAnimation deste form).
    pub fn sender_as_float_animation(&self, ui: &Ui, sender: ComponentId) -> Option<FloatAnimation> {
        self.find_float_animation(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTempoGravacao" => Some(self.lblTempoGravacao),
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
            "lytTempoGravacao" => Some(self.lytTempoGravacao),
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
            "pnlBarraGravacao" => Some(self.pnlBarraGravacao),
            "pnlPontoGravacao" => Some(self.pnlPontoGravacao),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrGravacao" => Some(self.tmrGravacao),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O Waveform deste form com o nome (`None` se não há um Waveform com ele).
    pub fn find_waveform(&self, name: &str) -> Option<Waveform> {
        match name {
            "wavGravacao" => Some(self.wavGravacao),
            _ => None,
        }
    }

    /// O Waveform que disparou o evento (`None` se o `sender` não é um Waveform deste form).
    pub fn sender_as_waveform(&self, ui: &Ui, sender: ComponentId) -> Option<Waveform> {
        self.find_waveform(ui.name(sender)?)
    }
}

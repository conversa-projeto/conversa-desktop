
/// O form frmChamando: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmChamando {
    pub form: Form,
    pub pnlCabecalhoChamada: Panel,
    pub btnExpandirChamada: Button,
    pub btnMinimizarChamada: Button,
    pub btnFixarChamada: Button,
    pub pnlPontoDaFase: Panel,
    pub lblEstadoChamando: Label,
    pub lblDuracaoChamada: Label,
    pub lblSeloDoTipo: Label,
    pub lblPessoasChamada: Label,
    pub pnlControlesChamada: Panel,
    pub lytControlesChamada: FlowLayout,
    pub btnMicrofone: Button,
    pub btnCamera: Button,
    pub btnSom: Button,
    pub btnTela: Button,
    pub btnChatDaChamada: Button,
    pub btnPonteiro: Button,
    pub btnDesligar: Button,
    pub lytCentroDaChamada: Layout,
    pub lytIconeChamando: Layout,
    pub pnlIconeChamando: Panel,
    pub icoTipoChamando: Icon,
    pub lblParaQuem: Label,
    pub lblTipoChamando: Label,
    pub tmrDuracaoChamada: Timer,
    pub tskChamando: Taskbar,
    pub pmnChamando: PopupMenu,
    pub mniDesligarNaBandeja: MenuItem,
    pub mniSeparadorDaChamada: MenuItem,
    pub data: super::chamada_chamando::Data,
}

/// Os componentes do frmChamando sem o estado, para o código fora dos handlers
/// (`FrmChamando::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmChamandoComponents {
    pub form: Form,
    pub pnlCabecalhoChamada: Panel,
    pub btnExpandirChamada: Button,
    pub btnMinimizarChamada: Button,
    pub btnFixarChamada: Button,
    pub pnlPontoDaFase: Panel,
    pub lblEstadoChamando: Label,
    pub lblDuracaoChamada: Label,
    pub lblSeloDoTipo: Label,
    pub lblPessoasChamada: Label,
    pub pnlControlesChamada: Panel,
    pub lytControlesChamada: FlowLayout,
    pub btnMicrofone: Button,
    pub btnCamera: Button,
    pub btnSom: Button,
    pub btnTela: Button,
    pub btnChatDaChamada: Button,
    pub btnPonteiro: Button,
    pub btnDesligar: Button,
    pub lytCentroDaChamada: Layout,
    pub lytIconeChamando: Layout,
    pub pnlIconeChamando: Panel,
    pub icoTipoChamando: Icon,
    pub lblParaQuem: Label,
    pub lblTipoChamando: Label,
    pub tmrDuracaoChamada: Timer,
    pub tskChamando: Taskbar,
    pub pmnChamando: PopupMenu,
    pub mniDesligarNaBandeja: MenuItem,
    pub mniSeparadorDaChamada: MenuItem,
}

impl std::ops::Deref for FrmChamando {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmChamando {
    /// Monta a instância de um frmChamando recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCabecalhoChamada: Panel { id: handles::resolve(ui, root, "pnlCabecalhoChamada", "Panel", &mut problems) },
            btnExpandirChamada: Button { id: handles::resolve(ui, root, "btnExpandirChamada", "Button", &mut problems) },
            btnMinimizarChamada: Button { id: handles::resolve(ui, root, "btnMinimizarChamada", "Button", &mut problems) },
            btnFixarChamada: Button { id: handles::resolve(ui, root, "btnFixarChamada", "Button", &mut problems) },
            pnlPontoDaFase: Panel { id: handles::resolve(ui, root, "pnlPontoDaFase", "Panel", &mut problems) },
            lblEstadoChamando: Label { id: handles::resolve(ui, root, "lblEstadoChamando", "Label", &mut problems) },
            lblDuracaoChamada: Label { id: handles::resolve(ui, root, "lblDuracaoChamada", "Label", &mut problems) },
            lblSeloDoTipo: Label { id: handles::resolve(ui, root, "lblSeloDoTipo", "Label", &mut problems) },
            lblPessoasChamada: Label { id: handles::resolve(ui, root, "lblPessoasChamada", "Label", &mut problems) },
            pnlControlesChamada: Panel { id: handles::resolve(ui, root, "pnlControlesChamada", "Panel", &mut problems) },
            lytControlesChamada: FlowLayout { id: handles::resolve(ui, root, "lytControlesChamada", "FlowLayout", &mut problems) },
            btnMicrofone: Button { id: handles::resolve(ui, root, "btnMicrofone", "Button", &mut problems) },
            btnCamera: Button { id: handles::resolve(ui, root, "btnCamera", "Button", &mut problems) },
            btnSom: Button { id: handles::resolve(ui, root, "btnSom", "Button", &mut problems) },
            btnTela: Button { id: handles::resolve(ui, root, "btnTela", "Button", &mut problems) },
            btnChatDaChamada: Button { id: handles::resolve(ui, root, "btnChatDaChamada", "Button", &mut problems) },
            btnPonteiro: Button { id: handles::resolve(ui, root, "btnPonteiro", "Button", &mut problems) },
            btnDesligar: Button { id: handles::resolve(ui, root, "btnDesligar", "Button", &mut problems) },
            lytCentroDaChamada: Layout { id: handles::resolve(ui, root, "lytCentroDaChamada", "Layout", &mut problems) },
            lytIconeChamando: Layout { id: handles::resolve(ui, root, "lytIconeChamando", "Layout", &mut problems) },
            pnlIconeChamando: Panel { id: handles::resolve(ui, root, "pnlIconeChamando", "Panel", &mut problems) },
            icoTipoChamando: Icon { id: handles::resolve(ui, root, "icoTipoChamando", "Icon", &mut problems) },
            lblParaQuem: Label { id: handles::resolve(ui, root, "lblParaQuem", "Label", &mut problems) },
            lblTipoChamando: Label { id: handles::resolve(ui, root, "lblTipoChamando", "Label", &mut problems) },
            tmrDuracaoChamada: Timer { id: handles::resolve(ui, root, "tmrDuracaoChamada", "Timer", &mut problems) },
            tskChamando: Taskbar { id: handles::resolve(ui, root, "tskChamando", "Taskbar", &mut problems) },
            pmnChamando: PopupMenu { id: handles::resolve(ui, root, "pmnChamando", "PopupMenu", &mut problems) },
            mniDesligarNaBandeja: MenuItem { id: handles::resolve(ui, root, "mniDesligarNaBandeja", "MenuItem", &mut problems) },
            mniSeparadorDaChamada: MenuItem { id: handles::resolve(ui, root, "mniSeparadorDaChamada", "MenuItem", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmChamando não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmChamandoComponents {
            form: instance.form,
            pnlCabecalhoChamada: instance.pnlCabecalhoChamada,
            btnExpandirChamada: instance.btnExpandirChamada,
            btnMinimizarChamada: instance.btnMinimizarChamada,
            btnFixarChamada: instance.btnFixarChamada,
            pnlPontoDaFase: instance.pnlPontoDaFase,
            lblEstadoChamando: instance.lblEstadoChamando,
            lblDuracaoChamada: instance.lblDuracaoChamada,
            lblSeloDoTipo: instance.lblSeloDoTipo,
            lblPessoasChamada: instance.lblPessoasChamada,
            pnlControlesChamada: instance.pnlControlesChamada,
            lytControlesChamada: instance.lytControlesChamada,
            btnMicrofone: instance.btnMicrofone,
            btnCamera: instance.btnCamera,
            btnSom: instance.btnSom,
            btnTela: instance.btnTela,
            btnChatDaChamada: instance.btnChatDaChamada,
            btnPonteiro: instance.btnPonteiro,
            btnDesligar: instance.btnDesligar,
            lytCentroDaChamada: instance.lytCentroDaChamada,
            lytIconeChamando: instance.lytIconeChamando,
            pnlIconeChamando: instance.pnlIconeChamando,
            icoTipoChamando: instance.icoTipoChamando,
            lblParaQuem: instance.lblParaQuem,
            lblTipoChamando: instance.lblTipoChamando,
            tmrDuracaoChamada: instance.tmrDuracaoChamada,
            tskChamando: instance.tskChamando,
            pmnChamando: instance.pmnChamando,
            mniDesligarNaBandeja: instance.mniDesligarNaBandeja,
            mniSeparadorDaChamada: instance.mniSeparadorDaChamada,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmChamando aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmChamando chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmChamandoComponents> {
        ui.form_components(ui.find_path("frmChamando")?)
    }

    /// Cria o frmChamando (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmChamando")
    }

    /// Cria mais um frmChamando dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmChamando`, `frmChamando2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmChamandoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmChamando")?;
        let name = ui.free_name_in(parent, "frmChamando");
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

    /// Os componentes de uma instância do frmChamando (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmChamandoComponents> {
        ui.form_components(root)
    }

    /// O frmChamando aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmChamando, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmChamando> {
        ui.form_instance(ui.find_path("frmChamando")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmChamando> {
        let form = ui.find_path("frmChamando")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnExpandirChamada" => Some(self.btnExpandirChamada),
            "btnMinimizarChamada" => Some(self.btnMinimizarChamada),
            "btnFixarChamada" => Some(self.btnFixarChamada),
            "btnMicrofone" => Some(self.btnMicrofone),
            "btnCamera" => Some(self.btnCamera),
            "btnSom" => Some(self.btnSom),
            "btnTela" => Some(self.btnTela),
            "btnChatDaChamada" => Some(self.btnChatDaChamada),
            "btnPonteiro" => Some(self.btnPonteiro),
            "btnDesligar" => Some(self.btnDesligar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "lytControlesChamada" => Some(self.lytControlesChamada),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoTipoChamando" => Some(self.icoTipoChamando),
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
            "lblEstadoChamando" => Some(self.lblEstadoChamando),
            "lblDuracaoChamada" => Some(self.lblDuracaoChamada),
            "lblSeloDoTipo" => Some(self.lblSeloDoTipo),
            "lblPessoasChamada" => Some(self.lblPessoasChamada),
            "lblParaQuem" => Some(self.lblParaQuem),
            "lblTipoChamando" => Some(self.lblTipoChamando),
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
            "lytCentroDaChamada" => Some(self.lytCentroDaChamada),
            "lytIconeChamando" => Some(self.lytIconeChamando),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O MenuItem deste form com o nome (`None` se não há um MenuItem com ele).
    pub fn find_menu_item(&self, name: &str) -> Option<MenuItem> {
        match name {
            "mniDesligarNaBandeja" => Some(self.mniDesligarNaBandeja),
            "mniSeparadorDaChamada" => Some(self.mniSeparadorDaChamada),
            _ => None,
        }
    }

    /// O MenuItem que disparou o evento (`None` se o `sender` não é um MenuItem deste form).
    pub fn sender_as_menu_item(&self, ui: &Ui, sender: ComponentId) -> Option<MenuItem> {
        self.find_menu_item(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlCabecalhoChamada" => Some(self.pnlCabecalhoChamada),
            "pnlPontoDaFase" => Some(self.pnlPontoDaFase),
            "pnlControlesChamada" => Some(self.pnlControlesChamada),
            "pnlIconeChamando" => Some(self.pnlIconeChamando),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O PopupMenu deste form com o nome (`None` se não há um PopupMenu com ele).
    pub fn find_popup_menu(&self, name: &str) -> Option<PopupMenu> {
        match name {
            "pmnChamando" => Some(self.pmnChamando),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O Taskbar deste form com o nome (`None` se não há um Taskbar com ele).
    pub fn find_taskbar(&self, name: &str) -> Option<Taskbar> {
        match name {
            "tskChamando" => Some(self.tskChamando),
            _ => None,
        }
    }

    /// O Taskbar que disparou o evento (`None` se o `sender` não é um Taskbar deste form).
    pub fn sender_as_taskbar(&self, ui: &Ui, sender: ComponentId) -> Option<Taskbar> {
        self.find_taskbar(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrDuracaoChamada" => Some(self.tmrDuracaoChamada),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}

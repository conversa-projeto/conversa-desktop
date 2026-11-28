
/// O form frmVisualizadorVideo: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmVisualizadorVideo {
    pub form: Form,
    pub pnlTopoVideo: Panel,
    pub btnFecharVideo: Button,
    pub btnAbrirVideo: Button,
    pub btnBaixarVideo: Button,
    pub lblNomeVideo: Label,
    pub pnlControlesVideo: Panel,
    pub btnTocarVideo: Button,
    pub lblTempoVideo: Label,
    pub btnTelaCheiaVideo: Button,
    pub btnVelocidadeVideo: Button,
    pub lblVolumeVideo: Label,
    pub trkVolumeVideo: TrackBar,
    pub btnSomVideo: Button,
    pub trkVideo: TrackBar,
    pub vidVideo: VideoPlayer,
    pub lytEstadoVideo: Layout,
    pub pnlEstadoVideo: Panel,
    pub lblEstadoVideo: Label,
    pub pmnVelocidadeVideo: PopupMenu,
    pub mniVelocidade025: MenuItem,
    pub mniVelocidade050: MenuItem,
    pub mniVelocidade075: MenuItem,
    pub mniVelocidade100: MenuItem,
    pub mniVelocidade125: MenuItem,
    pub mniVelocidade150: MenuItem,
    pub mniVelocidade175: MenuItem,
    pub mniVelocidade200: MenuItem,
    pub mniVelocidade250: MenuItem,
    pub mniVelocidade300: MenuItem,
    pub tmrVideo: Timer,
    pub data: super::visualizador_video_visualizador_video::Data,
}

/// Os componentes do frmVisualizadorVideo sem o estado, para o código fora dos handlers
/// (`FrmVisualizadorVideo::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmVisualizadorVideoComponents {
    pub form: Form,
    pub pnlTopoVideo: Panel,
    pub btnFecharVideo: Button,
    pub btnAbrirVideo: Button,
    pub btnBaixarVideo: Button,
    pub lblNomeVideo: Label,
    pub pnlControlesVideo: Panel,
    pub btnTocarVideo: Button,
    pub lblTempoVideo: Label,
    pub btnTelaCheiaVideo: Button,
    pub btnVelocidadeVideo: Button,
    pub lblVolumeVideo: Label,
    pub trkVolumeVideo: TrackBar,
    pub btnSomVideo: Button,
    pub trkVideo: TrackBar,
    pub vidVideo: VideoPlayer,
    pub lytEstadoVideo: Layout,
    pub pnlEstadoVideo: Panel,
    pub lblEstadoVideo: Label,
    pub pmnVelocidadeVideo: PopupMenu,
    pub mniVelocidade025: MenuItem,
    pub mniVelocidade050: MenuItem,
    pub mniVelocidade075: MenuItem,
    pub mniVelocidade100: MenuItem,
    pub mniVelocidade125: MenuItem,
    pub mniVelocidade150: MenuItem,
    pub mniVelocidade175: MenuItem,
    pub mniVelocidade200: MenuItem,
    pub mniVelocidade250: MenuItem,
    pub mniVelocidade300: MenuItem,
    pub tmrVideo: Timer,
}

impl std::ops::Deref for FrmVisualizadorVideo {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmVisualizadorVideo {
    /// Monta a instância de um frmVisualizadorVideo recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopoVideo: Panel { id: handles::resolve(ui, root, "pnlTopoVideo", "Panel", &mut problems) },
            btnFecharVideo: Button { id: handles::resolve(ui, root, "btnFecharVideo", "Button", &mut problems) },
            btnAbrirVideo: Button { id: handles::resolve(ui, root, "btnAbrirVideo", "Button", &mut problems) },
            btnBaixarVideo: Button { id: handles::resolve(ui, root, "btnBaixarVideo", "Button", &mut problems) },
            lblNomeVideo: Label { id: handles::resolve(ui, root, "lblNomeVideo", "Label", &mut problems) },
            pnlControlesVideo: Panel { id: handles::resolve(ui, root, "pnlControlesVideo", "Panel", &mut problems) },
            btnTocarVideo: Button { id: handles::resolve(ui, root, "btnTocarVideo", "Button", &mut problems) },
            lblTempoVideo: Label { id: handles::resolve(ui, root, "lblTempoVideo", "Label", &mut problems) },
            btnTelaCheiaVideo: Button { id: handles::resolve(ui, root, "btnTelaCheiaVideo", "Button", &mut problems) },
            btnVelocidadeVideo: Button { id: handles::resolve(ui, root, "btnVelocidadeVideo", "Button", &mut problems) },
            lblVolumeVideo: Label { id: handles::resolve(ui, root, "lblVolumeVideo", "Label", &mut problems) },
            trkVolumeVideo: TrackBar { id: handles::resolve(ui, root, "trkVolumeVideo", "TrackBar", &mut problems) },
            btnSomVideo: Button { id: handles::resolve(ui, root, "btnSomVideo", "Button", &mut problems) },
            trkVideo: TrackBar { id: handles::resolve(ui, root, "trkVideo", "TrackBar", &mut problems) },
            vidVideo: VideoPlayer { id: handles::resolve(ui, root, "vidVideo", "VideoPlayer", &mut problems) },
            lytEstadoVideo: Layout { id: handles::resolve(ui, root, "lytEstadoVideo", "Layout", &mut problems) },
            pnlEstadoVideo: Panel { id: handles::resolve(ui, root, "pnlEstadoVideo", "Panel", &mut problems) },
            lblEstadoVideo: Label { id: handles::resolve(ui, root, "lblEstadoVideo", "Label", &mut problems) },
            pmnVelocidadeVideo: PopupMenu { id: handles::resolve(ui, root, "pmnVelocidadeVideo", "PopupMenu", &mut problems) },
            mniVelocidade025: MenuItem { id: handles::resolve(ui, root, "mniVelocidade025", "MenuItem", &mut problems) },
            mniVelocidade050: MenuItem { id: handles::resolve(ui, root, "mniVelocidade050", "MenuItem", &mut problems) },
            mniVelocidade075: MenuItem { id: handles::resolve(ui, root, "mniVelocidade075", "MenuItem", &mut problems) },
            mniVelocidade100: MenuItem { id: handles::resolve(ui, root, "mniVelocidade100", "MenuItem", &mut problems) },
            mniVelocidade125: MenuItem { id: handles::resolve(ui, root, "mniVelocidade125", "MenuItem", &mut problems) },
            mniVelocidade150: MenuItem { id: handles::resolve(ui, root, "mniVelocidade150", "MenuItem", &mut problems) },
            mniVelocidade175: MenuItem { id: handles::resolve(ui, root, "mniVelocidade175", "MenuItem", &mut problems) },
            mniVelocidade200: MenuItem { id: handles::resolve(ui, root, "mniVelocidade200", "MenuItem", &mut problems) },
            mniVelocidade250: MenuItem { id: handles::resolve(ui, root, "mniVelocidade250", "MenuItem", &mut problems) },
            mniVelocidade300: MenuItem { id: handles::resolve(ui, root, "mniVelocidade300", "MenuItem", &mut problems) },
            tmrVideo: Timer { id: handles::resolve(ui, root, "tmrVideo", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmVisualizadorVideo não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmVisualizadorVideoComponents {
            form: instance.form,
            pnlTopoVideo: instance.pnlTopoVideo,
            btnFecharVideo: instance.btnFecharVideo,
            btnAbrirVideo: instance.btnAbrirVideo,
            btnBaixarVideo: instance.btnBaixarVideo,
            lblNomeVideo: instance.lblNomeVideo,
            pnlControlesVideo: instance.pnlControlesVideo,
            btnTocarVideo: instance.btnTocarVideo,
            lblTempoVideo: instance.lblTempoVideo,
            btnTelaCheiaVideo: instance.btnTelaCheiaVideo,
            btnVelocidadeVideo: instance.btnVelocidadeVideo,
            lblVolumeVideo: instance.lblVolumeVideo,
            trkVolumeVideo: instance.trkVolumeVideo,
            btnSomVideo: instance.btnSomVideo,
            trkVideo: instance.trkVideo,
            vidVideo: instance.vidVideo,
            lytEstadoVideo: instance.lytEstadoVideo,
            pnlEstadoVideo: instance.pnlEstadoVideo,
            lblEstadoVideo: instance.lblEstadoVideo,
            pmnVelocidadeVideo: instance.pmnVelocidadeVideo,
            mniVelocidade025: instance.mniVelocidade025,
            mniVelocidade050: instance.mniVelocidade050,
            mniVelocidade075: instance.mniVelocidade075,
            mniVelocidade100: instance.mniVelocidade100,
            mniVelocidade125: instance.mniVelocidade125,
            mniVelocidade150: instance.mniVelocidade150,
            mniVelocidade175: instance.mniVelocidade175,
            mniVelocidade200: instance.mniVelocidade200,
            mniVelocidade250: instance.mniVelocidade250,
            mniVelocidade300: instance.mniVelocidade300,
            tmrVideo: instance.tmrVideo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmVisualizadorVideo aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmVisualizadorVideo chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmVisualizadorVideoComponents> {
        ui.form_components(ui.find_path("frmVisualizadorVideo")?)
    }

    /// Cria o frmVisualizadorVideo (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmVisualizadorVideo")
    }

    /// Cria mais um frmVisualizadorVideo dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmVisualizadorVideo`, `frmVisualizadorVideo2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmVisualizadorVideoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmVisualizadorVideo")?;
        let name = ui.free_name_in(parent, "frmVisualizadorVideo");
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

    /// Os componentes de uma instância do frmVisualizadorVideo (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmVisualizadorVideoComponents> {
        ui.form_components(root)
    }

    /// O frmVisualizadorVideo aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmVisualizadorVideo, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmVisualizadorVideo> {
        ui.form_instance(ui.find_path("frmVisualizadorVideo")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmVisualizadorVideo> {
        let form = ui.find_path("frmVisualizadorVideo")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharVideo" => Some(self.btnFecharVideo),
            "btnAbrirVideo" => Some(self.btnAbrirVideo),
            "btnBaixarVideo" => Some(self.btnBaixarVideo),
            "btnTocarVideo" => Some(self.btnTocarVideo),
            "btnTelaCheiaVideo" => Some(self.btnTelaCheiaVideo),
            "btnVelocidadeVideo" => Some(self.btnVelocidadeVideo),
            "btnSomVideo" => Some(self.btnSomVideo),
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
            "lblNomeVideo" => Some(self.lblNomeVideo),
            "lblTempoVideo" => Some(self.lblTempoVideo),
            "lblVolumeVideo" => Some(self.lblVolumeVideo),
            "lblEstadoVideo" => Some(self.lblEstadoVideo),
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
            "lytEstadoVideo" => Some(self.lytEstadoVideo),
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
            "mniVelocidade025" => Some(self.mniVelocidade025),
            "mniVelocidade050" => Some(self.mniVelocidade050),
            "mniVelocidade075" => Some(self.mniVelocidade075),
            "mniVelocidade100" => Some(self.mniVelocidade100),
            "mniVelocidade125" => Some(self.mniVelocidade125),
            "mniVelocidade150" => Some(self.mniVelocidade150),
            "mniVelocidade175" => Some(self.mniVelocidade175),
            "mniVelocidade200" => Some(self.mniVelocidade200),
            "mniVelocidade250" => Some(self.mniVelocidade250),
            "mniVelocidade300" => Some(self.mniVelocidade300),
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
            "pnlTopoVideo" => Some(self.pnlTopoVideo),
            "pnlControlesVideo" => Some(self.pnlControlesVideo),
            "pnlEstadoVideo" => Some(self.pnlEstadoVideo),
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
            "pmnVelocidadeVideo" => Some(self.pmnVelocidadeVideo),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrVideo" => Some(self.tmrVideo),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O TrackBar deste form com o nome (`None` se não há um TrackBar com ele).
    pub fn find_track_bar(&self, name: &str) -> Option<TrackBar> {
        match name {
            "trkVolumeVideo" => Some(self.trkVolumeVideo),
            "trkVideo" => Some(self.trkVideo),
            _ => None,
        }
    }

    /// O TrackBar que disparou o evento (`None` se o `sender` não é um TrackBar deste form).
    pub fn sender_as_track_bar(&self, ui: &Ui, sender: ComponentId) -> Option<TrackBar> {
        self.find_track_bar(ui.name(sender)?)
    }

    /// O VideoPlayer deste form com o nome (`None` se não há um VideoPlayer com ele).
    pub fn find_video_player(&self, name: &str) -> Option<VideoPlayer> {
        match name {
            "vidVideo" => Some(self.vidVideo),
            _ => None,
        }
    }

    /// O VideoPlayer que disparou o evento (`None` se o `sender` não é um VideoPlayer deste form).
    pub fn sender_as_video_player(&self, ui: &Ui, sender: ComponentId) -> Option<VideoPlayer> {
        self.find_video_player(ui.name(sender)?)
    }
}

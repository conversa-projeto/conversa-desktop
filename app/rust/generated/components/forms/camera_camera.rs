
/// O form frmCamera: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmCamera {
    pub form: Form,
    pub lytTopoCamera: Layout,
    pub btnFecharCamera: Button,
    pub lblTituloCamera: Label,
    pub lytAoVivo: Layout,
    pub lblDicaCamera: Label,
    pub lytObturador: Layout,
    pub lytAntesDoObturador: Layout,
    pub lytDepoisDoObturador: Layout,
    pub btnTrocarCamera: Button,
    pub btnTirarFoto: Button,
    pub lblErroCamera: Label,
    pub camVisor: CameraView,
    pub lytSobreOVisor: Layout,
    pub pnlTempoGravacao: Panel,
    pub actGravandoVideo: ActivityIndicator,
    pub lblTempoGravacao: Label,
    pub lytPrevia: Layout,
    pub lytBarraPrevia: Layout,
    pub btnRefazer: Button,
    pub btnEnviarFoto: Button,
    pub edtLegenda: Edit,
    pub imgPrevia: Image,
    pub vidPrevia: VideoPlayer,
    pub tmrGravacao: Timer,
    pub data: super::camera_camera::Data,
}

/// Os componentes do frmCamera sem o estado, para o código fora dos handlers
/// (`FrmCamera::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmCameraComponents {
    pub form: Form,
    pub lytTopoCamera: Layout,
    pub btnFecharCamera: Button,
    pub lblTituloCamera: Label,
    pub lytAoVivo: Layout,
    pub lblDicaCamera: Label,
    pub lytObturador: Layout,
    pub lytAntesDoObturador: Layout,
    pub lytDepoisDoObturador: Layout,
    pub btnTrocarCamera: Button,
    pub btnTirarFoto: Button,
    pub lblErroCamera: Label,
    pub camVisor: CameraView,
    pub lytSobreOVisor: Layout,
    pub pnlTempoGravacao: Panel,
    pub actGravandoVideo: ActivityIndicator,
    pub lblTempoGravacao: Label,
    pub lytPrevia: Layout,
    pub lytBarraPrevia: Layout,
    pub btnRefazer: Button,
    pub btnEnviarFoto: Button,
    pub edtLegenda: Edit,
    pub imgPrevia: Image,
    pub vidPrevia: VideoPlayer,
    pub tmrGravacao: Timer,
}

impl std::ops::Deref for FrmCamera {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmCamera {
    /// Monta a instância de um frmCamera recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytTopoCamera: Layout { id: handles::resolve(ui, root, "lytTopoCamera", "Layout", &mut problems) },
            btnFecharCamera: Button { id: handles::resolve(ui, root, "btnFecharCamera", "Button", &mut problems) },
            lblTituloCamera: Label { id: handles::resolve(ui, root, "lblTituloCamera", "Label", &mut problems) },
            lytAoVivo: Layout { id: handles::resolve(ui, root, "lytAoVivo", "Layout", &mut problems) },
            lblDicaCamera: Label { id: handles::resolve(ui, root, "lblDicaCamera", "Label", &mut problems) },
            lytObturador: Layout { id: handles::resolve(ui, root, "lytObturador", "Layout", &mut problems) },
            lytAntesDoObturador: Layout { id: handles::resolve(ui, root, "lytAntesDoObturador", "Layout", &mut problems) },
            lytDepoisDoObturador: Layout { id: handles::resolve(ui, root, "lytDepoisDoObturador", "Layout", &mut problems) },
            btnTrocarCamera: Button { id: handles::resolve(ui, root, "btnTrocarCamera", "Button", &mut problems) },
            btnTirarFoto: Button { id: handles::resolve(ui, root, "btnTirarFoto", "Button", &mut problems) },
            lblErroCamera: Label { id: handles::resolve(ui, root, "lblErroCamera", "Label", &mut problems) },
            camVisor: CameraView { id: handles::resolve(ui, root, "camVisor", "CameraView", &mut problems) },
            lytSobreOVisor: Layout { id: handles::resolve(ui, root, "lytSobreOVisor", "Layout", &mut problems) },
            pnlTempoGravacao: Panel { id: handles::resolve(ui, root, "pnlTempoGravacao", "Panel", &mut problems) },
            actGravandoVideo: ActivityIndicator { id: handles::resolve(ui, root, "actGravandoVideo", "ActivityIndicator", &mut problems) },
            lblTempoGravacao: Label { id: handles::resolve(ui, root, "lblTempoGravacao", "Label", &mut problems) },
            lytPrevia: Layout { id: handles::resolve(ui, root, "lytPrevia", "Layout", &mut problems) },
            lytBarraPrevia: Layout { id: handles::resolve(ui, root, "lytBarraPrevia", "Layout", &mut problems) },
            btnRefazer: Button { id: handles::resolve(ui, root, "btnRefazer", "Button", &mut problems) },
            btnEnviarFoto: Button { id: handles::resolve(ui, root, "btnEnviarFoto", "Button", &mut problems) },
            edtLegenda: Edit { id: handles::resolve(ui, root, "edtLegenda", "Edit", &mut problems) },
            imgPrevia: Image { id: handles::resolve(ui, root, "imgPrevia", "Image", &mut problems) },
            vidPrevia: VideoPlayer { id: handles::resolve(ui, root, "vidPrevia", "VideoPlayer", &mut problems) },
            tmrGravacao: Timer { id: handles::resolve(ui, root, "tmrGravacao", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmCamera não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmCameraComponents {
            form: instance.form,
            lytTopoCamera: instance.lytTopoCamera,
            btnFecharCamera: instance.btnFecharCamera,
            lblTituloCamera: instance.lblTituloCamera,
            lytAoVivo: instance.lytAoVivo,
            lblDicaCamera: instance.lblDicaCamera,
            lytObturador: instance.lytObturador,
            lytAntesDoObturador: instance.lytAntesDoObturador,
            lytDepoisDoObturador: instance.lytDepoisDoObturador,
            btnTrocarCamera: instance.btnTrocarCamera,
            btnTirarFoto: instance.btnTirarFoto,
            lblErroCamera: instance.lblErroCamera,
            camVisor: instance.camVisor,
            lytSobreOVisor: instance.lytSobreOVisor,
            pnlTempoGravacao: instance.pnlTempoGravacao,
            actGravandoVideo: instance.actGravandoVideo,
            lblTempoGravacao: instance.lblTempoGravacao,
            lytPrevia: instance.lytPrevia,
            lytBarraPrevia: instance.lytBarraPrevia,
            btnRefazer: instance.btnRefazer,
            btnEnviarFoto: instance.btnEnviarFoto,
            edtLegenda: instance.edtLegenda,
            imgPrevia: instance.imgPrevia,
            vidPrevia: instance.vidPrevia,
            tmrGravacao: instance.tmrGravacao,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmCamera aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmCamera chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmCameraComponents> {
        ui.form_components(ui.find_path("frmCamera")?)
    }

    /// Cria o frmCamera (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmCamera")
    }

    /// Cria mais um frmCamera dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmCamera`, `frmCamera2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmCameraComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmCamera")?;
        let name = ui.free_name_in(parent, "frmCamera");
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

    /// Os componentes de uma instância do frmCamera (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmCameraComponents> {
        ui.form_components(root)
    }

    /// O frmCamera aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmCamera, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmCamera> {
        ui.form_instance(ui.find_path("frmCamera")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmCamera> {
        let form = ui.find_path("frmCamera")?;
        ui.form_instance_mut(form)
    }

    /// O ActivityIndicator deste form com o nome (`None` se não há um ActivityIndicator com ele).
    pub fn find_activity_indicator(&self, name: &str) -> Option<ActivityIndicator> {
        match name {
            "actGravandoVideo" => Some(self.actGravandoVideo),
            _ => None,
        }
    }

    /// O ActivityIndicator que disparou o evento (`None` se o `sender` não é um ActivityIndicator deste form).
    pub fn sender_as_activity_indicator(&self, ui: &Ui, sender: ComponentId) -> Option<ActivityIndicator> {
        self.find_activity_indicator(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharCamera" => Some(self.btnFecharCamera),
            "btnTrocarCamera" => Some(self.btnTrocarCamera),
            "btnTirarFoto" => Some(self.btnTirarFoto),
            "btnRefazer" => Some(self.btnRefazer),
            "btnEnviarFoto" => Some(self.btnEnviarFoto),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CameraView deste form com o nome (`None` se não há um CameraView com ele).
    pub fn find_camera_view(&self, name: &str) -> Option<CameraView> {
        match name {
            "camVisor" => Some(self.camVisor),
            _ => None,
        }
    }

    /// O CameraView que disparou o evento (`None` se o `sender` não é um CameraView deste form).
    pub fn sender_as_camera_view(&self, ui: &Ui, sender: ComponentId) -> Option<CameraView> {
        self.find_camera_view(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtLegenda" => Some(self.edtLegenda),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgPrevia" => Some(self.imgPrevia),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloCamera" => Some(self.lblTituloCamera),
            "lblDicaCamera" => Some(self.lblDicaCamera),
            "lblErroCamera" => Some(self.lblErroCamera),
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
            "lytTopoCamera" => Some(self.lytTopoCamera),
            "lytAoVivo" => Some(self.lytAoVivo),
            "lytObturador" => Some(self.lytObturador),
            "lytAntesDoObturador" => Some(self.lytAntesDoObturador),
            "lytDepoisDoObturador" => Some(self.lytDepoisDoObturador),
            "lytSobreOVisor" => Some(self.lytSobreOVisor),
            "lytPrevia" => Some(self.lytPrevia),
            "lytBarraPrevia" => Some(self.lytBarraPrevia),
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
            "pnlTempoGravacao" => Some(self.pnlTempoGravacao),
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

    /// O VideoPlayer deste form com o nome (`None` se não há um VideoPlayer com ele).
    pub fn find_video_player(&self, name: &str) -> Option<VideoPlayer> {
        match name {
            "vidPrevia" => Some(self.vidPrevia),
            _ => None,
        }
    }

    /// O VideoPlayer que disparou o evento (`None` se o `sender` não é um VideoPlayer deste form).
    pub fn sender_as_video_player(&self, ui: &Ui, sender: ComponentId) -> Option<VideoPlayer> {
        self.find_video_player(ui.name(sender)?)
    }
}

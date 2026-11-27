
/// O form frmPrincipal: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPrincipal {
    pub form: Form,
    pub trayIcone: TrayIcon,
    pub tskBarra: Taskbar,
    pub ntfSessao: Notification,
    pub ntfBandeja: Notification,
    pub pnlFaixaDaChamada: Panel,
    pub lblDuracaoNaFaixa: Label,
    pub btnVoltarParaAChamada: Button,
    pub pnlSemTempoReal: Panel,
    pub btnTentarAgora: Button,
    pub lytSemTempoReal: Layout,
    pub icoSemTempoReal: Icon,
    pub lblSemTempoReal: Label,
    pub pnlBarra: Panel,
    pub pnlDivisorBarra: Panel,
    pub lytPerfil: Layout,
    pub btnConfiguracoes: Button,
    pub avtPerfil: Avatar,
    pub btnChat: Button,
    pub btnAtividades: Button,
    pub bdgAtividades: Badge,
    pub btnChamadas: Button,
    pub btnAnexos: Button,
    pub lytPeDaBarra: Layout,
    pub btnOcultarMenu: Button,
    pub tabSecoes: TabControl,
    pub tabConfiguracoes: TabItem,
    pub pnlSairDaConta: Panel,
    pub btnSairDaConta: Button,
    pub tabChat: TabItem,
    pub pnlLista: Panel,
    pub pnlDivisorLista: Panel,
    pub lytConversa: Layout,
    pub estConversa: EmptyState,
    pub zonConversa: FileDropZone,
    pub tabAtividades: TabItem,
    pub tabChamadas: TabItem,
    pub tabAnexos: TabItem,
    pub pnlEntrada: Panel,
    pub lytAbaDoMenu: Layout,
    pub lytPeDaAba: Layout,
    pub pnlAbaDoMenu: Panel,
    pub btnMostrarMenu: Button,
    pub bdgMenuOculto: Badge,
    pub pmnBandeja: PopupMenu,
    pub mniAbrirConversa: MenuItem,
    pub mniSeparadorDaBandeja: MenuItem,
    pub mniNaoPerturbe: MenuItem,
    pub mniNaoPerturbe30: MenuItem,
    pub mniNaoPerturbe1h: MenuItem,
    pub mniNaoPerturbe2h: MenuItem,
    pub mniNaoPerturbe8h: MenuItem,
    pub mniNaoPerturbeDesligar: MenuItem,
    pub mniSeparadorDoSair: MenuItem,
    pub mniSairDoConversa: MenuItem,
    pub tmrZoom: Timer,
    pub appAtalhos: ApplicationEvents,
    pub data: super::principal::Data,
}

/// Os componentes do frmPrincipal sem o estado, para o código fora dos handlers
/// (`FrmPrincipal::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPrincipalComponents {
    pub form: Form,
    pub trayIcone: TrayIcon,
    pub tskBarra: Taskbar,
    pub ntfSessao: Notification,
    pub ntfBandeja: Notification,
    pub pnlFaixaDaChamada: Panel,
    pub lblDuracaoNaFaixa: Label,
    pub btnVoltarParaAChamada: Button,
    pub pnlSemTempoReal: Panel,
    pub btnTentarAgora: Button,
    pub lytSemTempoReal: Layout,
    pub icoSemTempoReal: Icon,
    pub lblSemTempoReal: Label,
    pub pnlBarra: Panel,
    pub pnlDivisorBarra: Panel,
    pub lytPerfil: Layout,
    pub btnConfiguracoes: Button,
    pub avtPerfil: Avatar,
    pub btnChat: Button,
    pub btnAtividades: Button,
    pub bdgAtividades: Badge,
    pub btnChamadas: Button,
    pub btnAnexos: Button,
    pub lytPeDaBarra: Layout,
    pub btnOcultarMenu: Button,
    pub tabSecoes: TabControl,
    pub tabConfiguracoes: TabItem,
    pub pnlSairDaConta: Panel,
    pub btnSairDaConta: Button,
    pub tabChat: TabItem,
    pub pnlLista: Panel,
    pub pnlDivisorLista: Panel,
    pub lytConversa: Layout,
    pub estConversa: EmptyState,
    pub zonConversa: FileDropZone,
    pub tabAtividades: TabItem,
    pub tabChamadas: TabItem,
    pub tabAnexos: TabItem,
    pub pnlEntrada: Panel,
    pub lytAbaDoMenu: Layout,
    pub lytPeDaAba: Layout,
    pub pnlAbaDoMenu: Panel,
    pub btnMostrarMenu: Button,
    pub bdgMenuOculto: Badge,
    pub pmnBandeja: PopupMenu,
    pub mniAbrirConversa: MenuItem,
    pub mniSeparadorDaBandeja: MenuItem,
    pub mniNaoPerturbe: MenuItem,
    pub mniNaoPerturbe30: MenuItem,
    pub mniNaoPerturbe1h: MenuItem,
    pub mniNaoPerturbe2h: MenuItem,
    pub mniNaoPerturbe8h: MenuItem,
    pub mniNaoPerturbeDesligar: MenuItem,
    pub mniSeparadorDoSair: MenuItem,
    pub mniSairDoConversa: MenuItem,
    pub tmrZoom: Timer,
    pub appAtalhos: ApplicationEvents,
}

impl std::ops::Deref for FrmPrincipal {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPrincipal {
    /// Monta a instância de um frmPrincipal recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            trayIcone: TrayIcon { id: handles::resolve(ui, root, "trayIcone", "TrayIcon", &mut problems) },
            tskBarra: Taskbar { id: handles::resolve(ui, root, "tskBarra", "Taskbar", &mut problems) },
            ntfSessao: Notification { id: handles::resolve(ui, root, "ntfSessao", "Notification", &mut problems) },
            ntfBandeja: Notification { id: handles::resolve(ui, root, "ntfBandeja", "Notification", &mut problems) },
            pnlFaixaDaChamada: Panel { id: handles::resolve(ui, root, "pnlFaixaDaChamada", "Panel", &mut problems) },
            lblDuracaoNaFaixa: Label { id: handles::resolve(ui, root, "lblDuracaoNaFaixa", "Label", &mut problems) },
            btnVoltarParaAChamada: Button { id: handles::resolve(ui, root, "btnVoltarParaAChamada", "Button", &mut problems) },
            pnlSemTempoReal: Panel { id: handles::resolve(ui, root, "pnlSemTempoReal", "Panel", &mut problems) },
            btnTentarAgora: Button { id: handles::resolve(ui, root, "btnTentarAgora", "Button", &mut problems) },
            lytSemTempoReal: Layout { id: handles::resolve(ui, root, "lytSemTempoReal", "Layout", &mut problems) },
            icoSemTempoReal: Icon { id: handles::resolve(ui, root, "icoSemTempoReal", "Icon", &mut problems) },
            lblSemTempoReal: Label { id: handles::resolve(ui, root, "lblSemTempoReal", "Label", &mut problems) },
            pnlBarra: Panel { id: handles::resolve(ui, root, "pnlBarra", "Panel", &mut problems) },
            pnlDivisorBarra: Panel { id: handles::resolve(ui, root, "pnlDivisorBarra", "Panel", &mut problems) },
            lytPerfil: Layout { id: handles::resolve(ui, root, "lytPerfil", "Layout", &mut problems) },
            btnConfiguracoes: Button { id: handles::resolve(ui, root, "btnConfiguracoes", "Button", &mut problems) },
            avtPerfil: Avatar { id: handles::resolve(ui, root, "avtPerfil", "Avatar", &mut problems) },
            btnChat: Button { id: handles::resolve(ui, root, "btnChat", "Button", &mut problems) },
            btnAtividades: Button { id: handles::resolve(ui, root, "btnAtividades", "Button", &mut problems) },
            bdgAtividades: Badge { id: handles::resolve(ui, root, "bdgAtividades", "Badge", &mut problems) },
            btnChamadas: Button { id: handles::resolve(ui, root, "btnChamadas", "Button", &mut problems) },
            btnAnexos: Button { id: handles::resolve(ui, root, "btnAnexos", "Button", &mut problems) },
            lytPeDaBarra: Layout { id: handles::resolve(ui, root, "lytPeDaBarra", "Layout", &mut problems) },
            btnOcultarMenu: Button { id: handles::resolve(ui, root, "btnOcultarMenu", "Button", &mut problems) },
            tabSecoes: TabControl { id: handles::resolve(ui, root, "tabSecoes", "TabControl", &mut problems) },
            tabConfiguracoes: TabItem { id: handles::resolve(ui, root, "tabConfiguracoes", "TabItem", &mut problems) },
            pnlSairDaConta: Panel { id: handles::resolve(ui, root, "pnlSairDaConta", "Panel", &mut problems) },
            btnSairDaConta: Button { id: handles::resolve(ui, root, "btnSairDaConta", "Button", &mut problems) },
            tabChat: TabItem { id: handles::resolve(ui, root, "tabChat", "TabItem", &mut problems) },
            pnlLista: Panel { id: handles::resolve(ui, root, "pnlLista", "Panel", &mut problems) },
            pnlDivisorLista: Panel { id: handles::resolve(ui, root, "pnlDivisorLista", "Panel", &mut problems) },
            lytConversa: Layout { id: handles::resolve(ui, root, "lytConversa", "Layout", &mut problems) },
            estConversa: EmptyState { id: handles::resolve(ui, root, "estConversa", "EmptyState", &mut problems) },
            zonConversa: FileDropZone { id: handles::resolve(ui, root, "zonConversa", "FileDropZone", &mut problems) },
            tabAtividades: TabItem { id: handles::resolve(ui, root, "tabAtividades", "TabItem", &mut problems) },
            tabChamadas: TabItem { id: handles::resolve(ui, root, "tabChamadas", "TabItem", &mut problems) },
            tabAnexos: TabItem { id: handles::resolve(ui, root, "tabAnexos", "TabItem", &mut problems) },
            pnlEntrada: Panel { id: handles::resolve(ui, root, "pnlEntrada", "Panel", &mut problems) },
            lytAbaDoMenu: Layout { id: handles::resolve(ui, root, "lytAbaDoMenu", "Layout", &mut problems) },
            lytPeDaAba: Layout { id: handles::resolve(ui, root, "lytPeDaAba", "Layout", &mut problems) },
            pnlAbaDoMenu: Panel { id: handles::resolve(ui, root, "pnlAbaDoMenu", "Panel", &mut problems) },
            btnMostrarMenu: Button { id: handles::resolve(ui, root, "btnMostrarMenu", "Button", &mut problems) },
            bdgMenuOculto: Badge { id: handles::resolve(ui, root, "bdgMenuOculto", "Badge", &mut problems) },
            pmnBandeja: PopupMenu { id: handles::resolve(ui, root, "pmnBandeja", "PopupMenu", &mut problems) },
            mniAbrirConversa: MenuItem { id: handles::resolve(ui, root, "mniAbrirConversa", "MenuItem", &mut problems) },
            mniSeparadorDaBandeja: MenuItem { id: handles::resolve(ui, root, "mniSeparadorDaBandeja", "MenuItem", &mut problems) },
            mniNaoPerturbe: MenuItem { id: handles::resolve(ui, root, "mniNaoPerturbe", "MenuItem", &mut problems) },
            mniNaoPerturbe30: MenuItem { id: handles::resolve(ui, root, "mniNaoPerturbe30", "MenuItem", &mut problems) },
            mniNaoPerturbe1h: MenuItem { id: handles::resolve(ui, root, "mniNaoPerturbe1h", "MenuItem", &mut problems) },
            mniNaoPerturbe2h: MenuItem { id: handles::resolve(ui, root, "mniNaoPerturbe2h", "MenuItem", &mut problems) },
            mniNaoPerturbe8h: MenuItem { id: handles::resolve(ui, root, "mniNaoPerturbe8h", "MenuItem", &mut problems) },
            mniNaoPerturbeDesligar: MenuItem { id: handles::resolve(ui, root, "mniNaoPerturbeDesligar", "MenuItem", &mut problems) },
            mniSeparadorDoSair: MenuItem { id: handles::resolve(ui, root, "mniSeparadorDoSair", "MenuItem", &mut problems) },
            mniSairDoConversa: MenuItem { id: handles::resolve(ui, root, "mniSairDoConversa", "MenuItem", &mut problems) },
            tmrZoom: Timer { id: handles::resolve(ui, root, "tmrZoom", "Timer", &mut problems) },
            appAtalhos: ApplicationEvents { id: handles::resolve(ui, root, "appAtalhos", "ApplicationEvents", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPrincipal não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPrincipalComponents {
            form: instance.form,
            trayIcone: instance.trayIcone,
            tskBarra: instance.tskBarra,
            ntfSessao: instance.ntfSessao,
            ntfBandeja: instance.ntfBandeja,
            pnlFaixaDaChamada: instance.pnlFaixaDaChamada,
            lblDuracaoNaFaixa: instance.lblDuracaoNaFaixa,
            btnVoltarParaAChamada: instance.btnVoltarParaAChamada,
            pnlSemTempoReal: instance.pnlSemTempoReal,
            btnTentarAgora: instance.btnTentarAgora,
            lytSemTempoReal: instance.lytSemTempoReal,
            icoSemTempoReal: instance.icoSemTempoReal,
            lblSemTempoReal: instance.lblSemTempoReal,
            pnlBarra: instance.pnlBarra,
            pnlDivisorBarra: instance.pnlDivisorBarra,
            lytPerfil: instance.lytPerfil,
            btnConfiguracoes: instance.btnConfiguracoes,
            avtPerfil: instance.avtPerfil,
            btnChat: instance.btnChat,
            btnAtividades: instance.btnAtividades,
            bdgAtividades: instance.bdgAtividades,
            btnChamadas: instance.btnChamadas,
            btnAnexos: instance.btnAnexos,
            lytPeDaBarra: instance.lytPeDaBarra,
            btnOcultarMenu: instance.btnOcultarMenu,
            tabSecoes: instance.tabSecoes,
            tabConfiguracoes: instance.tabConfiguracoes,
            pnlSairDaConta: instance.pnlSairDaConta,
            btnSairDaConta: instance.btnSairDaConta,
            tabChat: instance.tabChat,
            pnlLista: instance.pnlLista,
            pnlDivisorLista: instance.pnlDivisorLista,
            lytConversa: instance.lytConversa,
            estConversa: instance.estConversa,
            zonConversa: instance.zonConversa,
            tabAtividades: instance.tabAtividades,
            tabChamadas: instance.tabChamadas,
            tabAnexos: instance.tabAnexos,
            pnlEntrada: instance.pnlEntrada,
            lytAbaDoMenu: instance.lytAbaDoMenu,
            lytPeDaAba: instance.lytPeDaAba,
            pnlAbaDoMenu: instance.pnlAbaDoMenu,
            btnMostrarMenu: instance.btnMostrarMenu,
            bdgMenuOculto: instance.bdgMenuOculto,
            pmnBandeja: instance.pmnBandeja,
            mniAbrirConversa: instance.mniAbrirConversa,
            mniSeparadorDaBandeja: instance.mniSeparadorDaBandeja,
            mniNaoPerturbe: instance.mniNaoPerturbe,
            mniNaoPerturbe30: instance.mniNaoPerturbe30,
            mniNaoPerturbe1h: instance.mniNaoPerturbe1h,
            mniNaoPerturbe2h: instance.mniNaoPerturbe2h,
            mniNaoPerturbe8h: instance.mniNaoPerturbe8h,
            mniNaoPerturbeDesligar: instance.mniNaoPerturbeDesligar,
            mniSeparadorDoSair: instance.mniSeparadorDoSair,
            mniSairDoConversa: instance.mniSairDoConversa,
            tmrZoom: instance.tmrZoom,
            appAtalhos: instance.appAtalhos,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPrincipal aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPrincipal chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPrincipalComponents> {
        ui.form_components(ui.find_path("frmPrincipal")?)
    }

    /// Cria o frmPrincipal (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPrincipal")
    }

    /// Cria mais um frmPrincipal dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPrincipal`, `frmPrincipal2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPrincipalComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPrincipal")?;
        let name = ui.free_name_in(parent, "frmPrincipal");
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

    /// Os componentes de uma instância do frmPrincipal (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPrincipalComponents> {
        ui.form_components(root)
    }

    /// O frmPrincipal aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPrincipal, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPrincipal> {
        ui.form_instance(ui.find_path("frmPrincipal")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPrincipal> {
        let form = ui.find_path("frmPrincipal")?;
        ui.form_instance_mut(form)
    }

    /// O ApplicationEvents deste form com o nome (`None` se não há um ApplicationEvents com ele).
    pub fn find_application_events(&self, name: &str) -> Option<ApplicationEvents> {
        match name {
            "appAtalhos" => Some(self.appAtalhos),
            _ => None,
        }
    }

    /// O ApplicationEvents que disparou o evento (`None` se o `sender` não é um ApplicationEvents deste form).
    pub fn sender_as_application_events(&self, ui: &Ui, sender: ComponentId) -> Option<ApplicationEvents> {
        self.find_application_events(ui.name(sender)?)
    }

    /// O Avatar deste form com o nome (`None` se não há um Avatar com ele).
    pub fn find_avatar(&self, name: &str) -> Option<Avatar> {
        match name {
            "avtPerfil" => Some(self.avtPerfil),
            _ => None,
        }
    }

    /// O Avatar que disparou o evento (`None` se o `sender` não é um Avatar deste form).
    pub fn sender_as_avatar(&self, ui: &Ui, sender: ComponentId) -> Option<Avatar> {
        self.find_avatar(ui.name(sender)?)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgAtividades" => Some(self.bdgAtividades),
            "bdgMenuOculto" => Some(self.bdgMenuOculto),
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
            "btnVoltarParaAChamada" => Some(self.btnVoltarParaAChamada),
            "btnTentarAgora" => Some(self.btnTentarAgora),
            "btnConfiguracoes" => Some(self.btnConfiguracoes),
            "btnChat" => Some(self.btnChat),
            "btnAtividades" => Some(self.btnAtividades),
            "btnChamadas" => Some(self.btnChamadas),
            "btnAnexos" => Some(self.btnAnexos),
            "btnOcultarMenu" => Some(self.btnOcultarMenu),
            "btnSairDaConta" => Some(self.btnSairDaConta),
            "btnMostrarMenu" => Some(self.btnMostrarMenu),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O EmptyState deste form com o nome (`None` se não há um EmptyState com ele).
    pub fn find_empty_state(&self, name: &str) -> Option<EmptyState> {
        match name {
            "estConversa" => Some(self.estConversa),
            _ => None,
        }
    }

    /// O EmptyState que disparou o evento (`None` se o `sender` não é um EmptyState deste form).
    pub fn sender_as_empty_state(&self, ui: &Ui, sender: ComponentId) -> Option<EmptyState> {
        self.find_empty_state(ui.name(sender)?)
    }

    /// O FileDropZone deste form com o nome (`None` se não há um FileDropZone com ele).
    pub fn find_file_drop_zone(&self, name: &str) -> Option<FileDropZone> {
        match name {
            "zonConversa" => Some(self.zonConversa),
            _ => None,
        }
    }

    /// O FileDropZone que disparou o evento (`None` se o `sender` não é um FileDropZone deste form).
    pub fn sender_as_file_drop_zone(&self, ui: &Ui, sender: ComponentId) -> Option<FileDropZone> {
        self.find_file_drop_zone(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoSemTempoReal" => Some(self.icoSemTempoReal),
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
            "lblDuracaoNaFaixa" => Some(self.lblDuracaoNaFaixa),
            "lblSemTempoReal" => Some(self.lblSemTempoReal),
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
            "lytSemTempoReal" => Some(self.lytSemTempoReal),
            "lytPerfil" => Some(self.lytPerfil),
            "lytPeDaBarra" => Some(self.lytPeDaBarra),
            "lytConversa" => Some(self.lytConversa),
            "lytAbaDoMenu" => Some(self.lytAbaDoMenu),
            "lytPeDaAba" => Some(self.lytPeDaAba),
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
            "mniAbrirConversa" => Some(self.mniAbrirConversa),
            "mniSeparadorDaBandeja" => Some(self.mniSeparadorDaBandeja),
            "mniNaoPerturbe" => Some(self.mniNaoPerturbe),
            "mniNaoPerturbe30" => Some(self.mniNaoPerturbe30),
            "mniNaoPerturbe1h" => Some(self.mniNaoPerturbe1h),
            "mniNaoPerturbe2h" => Some(self.mniNaoPerturbe2h),
            "mniNaoPerturbe8h" => Some(self.mniNaoPerturbe8h),
            "mniNaoPerturbeDesligar" => Some(self.mniNaoPerturbeDesligar),
            "mniSeparadorDoSair" => Some(self.mniSeparadorDoSair),
            "mniSairDoConversa" => Some(self.mniSairDoConversa),
            _ => None,
        }
    }

    /// O MenuItem que disparou o evento (`None` se o `sender` não é um MenuItem deste form).
    pub fn sender_as_menu_item(&self, ui: &Ui, sender: ComponentId) -> Option<MenuItem> {
        self.find_menu_item(ui.name(sender)?)
    }

    /// O Notification deste form com o nome (`None` se não há um Notification com ele).
    pub fn find_notification(&self, name: &str) -> Option<Notification> {
        match name {
            "ntfSessao" => Some(self.ntfSessao),
            "ntfBandeja" => Some(self.ntfBandeja),
            _ => None,
        }
    }

    /// O Notification que disparou o evento (`None` se o `sender` não é um Notification deste form).
    pub fn sender_as_notification(&self, ui: &Ui, sender: ComponentId) -> Option<Notification> {
        self.find_notification(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlFaixaDaChamada" => Some(self.pnlFaixaDaChamada),
            "pnlSemTempoReal" => Some(self.pnlSemTempoReal),
            "pnlBarra" => Some(self.pnlBarra),
            "pnlDivisorBarra" => Some(self.pnlDivisorBarra),
            "pnlSairDaConta" => Some(self.pnlSairDaConta),
            "pnlLista" => Some(self.pnlLista),
            "pnlDivisorLista" => Some(self.pnlDivisorLista),
            "pnlEntrada" => Some(self.pnlEntrada),
            "pnlAbaDoMenu" => Some(self.pnlAbaDoMenu),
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
            "pmnBandeja" => Some(self.pmnBandeja),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tabSecoes" => Some(self.tabSecoes),
            _ => None,
        }
    }

    /// O TabControl que disparou o evento (`None` se o `sender` não é um TabControl deste form).
    pub fn sender_as_tab_control(&self, ui: &Ui, sender: ComponentId) -> Option<TabControl> {
        self.find_tab_control(ui.name(sender)?)
    }

    /// O TabItem deste form com o nome (`None` se não há um TabItem com ele).
    pub fn find_tab_item(&self, name: &str) -> Option<TabItem> {
        match name {
            "tabConfiguracoes" => Some(self.tabConfiguracoes),
            "tabChat" => Some(self.tabChat),
            "tabAtividades" => Some(self.tabAtividades),
            "tabChamadas" => Some(self.tabChamadas),
            "tabAnexos" => Some(self.tabAnexos),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }

    /// O Taskbar deste form com o nome (`None` se não há um Taskbar com ele).
    pub fn find_taskbar(&self, name: &str) -> Option<Taskbar> {
        match name {
            "tskBarra" => Some(self.tskBarra),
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
            "tmrZoom" => Some(self.tmrZoom),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O TrayIcon deste form com o nome (`None` se não há um TrayIcon com ele).
    pub fn find_tray_icon(&self, name: &str) -> Option<TrayIcon> {
        match name {
            "trayIcone" => Some(self.trayIcone),
            _ => None,
        }
    }

    /// O TrayIcon que disparou o evento (`None` se o `sender` não é um TrayIcon deste form).
    pub fn sender_as_tray_icon(&self, ui: &Ui, sender: ComponentId) -> Option<TrayIcon> {
        self.find_tray_icon(ui.name(sender)?)
    }
}

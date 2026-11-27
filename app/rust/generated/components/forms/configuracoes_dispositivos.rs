
/// O form frmDispositivos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmDispositivos {
    pub form: Form,
    pub lytParteSessao: Layout,
    pub pnlSessaoAtual: Panel,
    pub lytTopoSessao: Layout,
    pub bdgSessaoAtiva: Badge,
    pub lytTextosSessao: Layout,
    pub lblTituloSessao: Label,
    pub lblTextoSessao: Label,
    pub lytCamposSessao: Layout,
    pub pnlNomeDoComputador: Panel,
    pub lblRotuloNomeDoComputador: Label,
    pub lblNomeDoComputador: Label,
    pub pnlModeloDaSessao: Panel,
    pub lblRotuloModeloDaSessao: Label,
    pub lblModeloDaSessao: Label,
    pub pnlSistemaDaSessao: Panel,
    pub lblRotuloSistemaDaSessao: Label,
    pub lblSistemaDaSessao: Label,
    pub pnlPlataformaDaSessao: Panel,
    pub lblRotuloPlataformaDaSessao: Label,
    pub lblPlataformaDaSessao: Label,
    pub pnlMidia: Panel,
    pub lytTopoMidia: Layout,
    pub btnAtualizarLista: Button,
    pub lytTextosMidia: Layout,
    pub lblTituloMidia: Label,
    pub lblTextoMidia: Label,
    pub lblCarregandoMidia: Label,
    pub lstPerifericos: VirtualList,
    pub pnlLinhaPeriferico: Panel,
    pub lblTituloDoTipo: Label,
    pub lblNenhumPeriferico: Label,
    pub pnlPeriferico: Panel,
    pub icoEscolhido: Icon,
    pub bdgEtiquetaPeriferico: Badge,
    pub lblNomePeriferico: Label,
    pub lytPartePermissoes: Layout,
    pub pnlPermissoes: Panel,
    pub lytTopoPermissoes: Layout,
    pub btnConferirPermissoes: Button,
    pub lytTextosPermissoes: Layout,
    pub lblTituloPermissoes: Label,
    pub lblTextoPermissoes: Label,
    pub lblVerificandoPermissoes: Label,
    pub lytListaPermissoes: Layout,
    pub pnlPermissaoMicrofone: Panel,
    pub btnAbrirMicrofone: Button,
    pub bdgMicrofone: Badge,
    pub lytTextosMicrofone: Layout,
    pub lblMicrofone: Label,
    pub lblDescricaoMicrofone: Label,
    pub lblMotivoMicrofone: Label,
    pub pnlPermissaoCamera: Panel,
    pub btnAbrirCamera: Button,
    pub bdgCamera: Badge,
    pub lytTextosCamera: Layout,
    pub lblCamera: Label,
    pub lblDescricaoCamera: Label,
    pub lblMotivoCamera: Label,
    pub pnlPermissaoNotificacoes: Panel,
    pub btnAbrirNotificacoes: Button,
    pub bdgNotificacoes: Badge,
    pub lytTextosNotificacoes: Layout,
    pub lblNotificacoes: Label,
    pub lblDescricaoNotificacoes: Label,
    pub lblMotivoNotificacoes: Label,
    pub lblRodapePermissoes: Label,
    pub data: super::configuracoes_dispositivos::Data,
}

/// Os componentes do frmDispositivos sem o estado, para o código fora dos handlers
/// (`FrmDispositivos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmDispositivosComponents {
    pub form: Form,
    pub lytParteSessao: Layout,
    pub pnlSessaoAtual: Panel,
    pub lytTopoSessao: Layout,
    pub bdgSessaoAtiva: Badge,
    pub lytTextosSessao: Layout,
    pub lblTituloSessao: Label,
    pub lblTextoSessao: Label,
    pub lytCamposSessao: Layout,
    pub pnlNomeDoComputador: Panel,
    pub lblRotuloNomeDoComputador: Label,
    pub lblNomeDoComputador: Label,
    pub pnlModeloDaSessao: Panel,
    pub lblRotuloModeloDaSessao: Label,
    pub lblModeloDaSessao: Label,
    pub pnlSistemaDaSessao: Panel,
    pub lblRotuloSistemaDaSessao: Label,
    pub lblSistemaDaSessao: Label,
    pub pnlPlataformaDaSessao: Panel,
    pub lblRotuloPlataformaDaSessao: Label,
    pub lblPlataformaDaSessao: Label,
    pub pnlMidia: Panel,
    pub lytTopoMidia: Layout,
    pub btnAtualizarLista: Button,
    pub lytTextosMidia: Layout,
    pub lblTituloMidia: Label,
    pub lblTextoMidia: Label,
    pub lblCarregandoMidia: Label,
    pub lstPerifericos: VirtualList,
    pub pnlLinhaPeriferico: Panel,
    pub lblTituloDoTipo: Label,
    pub lblNenhumPeriferico: Label,
    pub pnlPeriferico: Panel,
    pub icoEscolhido: Icon,
    pub bdgEtiquetaPeriferico: Badge,
    pub lblNomePeriferico: Label,
    pub lytPartePermissoes: Layout,
    pub pnlPermissoes: Panel,
    pub lytTopoPermissoes: Layout,
    pub btnConferirPermissoes: Button,
    pub lytTextosPermissoes: Layout,
    pub lblTituloPermissoes: Label,
    pub lblTextoPermissoes: Label,
    pub lblVerificandoPermissoes: Label,
    pub lytListaPermissoes: Layout,
    pub pnlPermissaoMicrofone: Panel,
    pub btnAbrirMicrofone: Button,
    pub bdgMicrofone: Badge,
    pub lytTextosMicrofone: Layout,
    pub lblMicrofone: Label,
    pub lblDescricaoMicrofone: Label,
    pub lblMotivoMicrofone: Label,
    pub pnlPermissaoCamera: Panel,
    pub btnAbrirCamera: Button,
    pub bdgCamera: Badge,
    pub lytTextosCamera: Layout,
    pub lblCamera: Label,
    pub lblDescricaoCamera: Label,
    pub lblMotivoCamera: Label,
    pub pnlPermissaoNotificacoes: Panel,
    pub btnAbrirNotificacoes: Button,
    pub bdgNotificacoes: Badge,
    pub lytTextosNotificacoes: Layout,
    pub lblNotificacoes: Label,
    pub lblDescricaoNotificacoes: Label,
    pub lblMotivoNotificacoes: Label,
    pub lblRodapePermissoes: Label,
}

/// Uma linha do `lstPerifericos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmDispositivosLstPerifericosRow {
    pub index: usize,
    pub pnlLinhaPeriferico: Panel,
    pub lblTituloDoTipo: Label,
    pub lblNenhumPeriferico: Label,
    pub pnlPeriferico: Panel,
    pub icoEscolhido: Icon,
    pub bdgEtiquetaPeriferico: Badge,
    pub lblNomePeriferico: Label,
}

impl FrmDispositivosComponents {
    /// A linha do item `index` do `lstPerifericos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPerifericos_row(&self, ui: &Ui, index: usize) -> Option<FrmDispositivosLstPerifericosRow> {
        Some(FrmDispositivosLstPerifericosRow {
            index,
            pnlLinhaPeriferico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.pnlLinhaPeriferico.id)? },
            lblTituloDoTipo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.lblTituloDoTipo.id)? },
            lblNenhumPeriferico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.lblNenhumPeriferico.id)? },
            pnlPeriferico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.pnlPeriferico.id)? },
            icoEscolhido: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.icoEscolhido.id)? },
            bdgEtiquetaPeriferico: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.bdgEtiquetaPeriferico.id)? },
            lblNomePeriferico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.lblNomePeriferico.id)? },
        })
    }

    /// A linha do `lstPerifericos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPerifericos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmDispositivosLstPerifericosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPerifericos.id, component)?;
        self.lstPerifericos_row(ui, index)
    }

}

impl std::ops::Deref for FrmDispositivos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmDispositivos {
    /// A linha do item `index` do `lstPerifericos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPerifericos_row(&self, ui: &Ui, index: usize) -> Option<FrmDispositivosLstPerifericosRow> {
        Some(FrmDispositivosLstPerifericosRow {
            index,
            pnlLinhaPeriferico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.pnlLinhaPeriferico.id)? },
            lblTituloDoTipo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.lblTituloDoTipo.id)? },
            lblNenhumPeriferico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.lblNenhumPeriferico.id)? },
            pnlPeriferico: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.pnlPeriferico.id)? },
            icoEscolhido: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.icoEscolhido.id)? },
            bdgEtiquetaPeriferico: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.bdgEtiquetaPeriferico.id)? },
            lblNomePeriferico: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPerifericos.id, index, self.lblNomePeriferico.id)? },
        })
    }

    /// A linha do `lstPerifericos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPerifericos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmDispositivosLstPerifericosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPerifericos.id, component)?;
        self.lstPerifericos_row(ui, index)
    }

    /// Monta a instância de um frmDispositivos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytParteSessao: Layout { id: handles::resolve(ui, root, "lytParteSessao", "Layout", &mut problems) },
            pnlSessaoAtual: Panel { id: handles::resolve(ui, root, "pnlSessaoAtual", "Panel", &mut problems) },
            lytTopoSessao: Layout { id: handles::resolve(ui, root, "lytTopoSessao", "Layout", &mut problems) },
            bdgSessaoAtiva: Badge { id: handles::resolve(ui, root, "bdgSessaoAtiva", "Badge", &mut problems) },
            lytTextosSessao: Layout { id: handles::resolve(ui, root, "lytTextosSessao", "Layout", &mut problems) },
            lblTituloSessao: Label { id: handles::resolve(ui, root, "lblTituloSessao", "Label", &mut problems) },
            lblTextoSessao: Label { id: handles::resolve(ui, root, "lblTextoSessao", "Label", &mut problems) },
            lytCamposSessao: Layout { id: handles::resolve(ui, root, "lytCamposSessao", "Layout", &mut problems) },
            pnlNomeDoComputador: Panel { id: handles::resolve(ui, root, "pnlNomeDoComputador", "Panel", &mut problems) },
            lblRotuloNomeDoComputador: Label { id: handles::resolve(ui, root, "lblRotuloNomeDoComputador", "Label", &mut problems) },
            lblNomeDoComputador: Label { id: handles::resolve(ui, root, "lblNomeDoComputador", "Label", &mut problems) },
            pnlModeloDaSessao: Panel { id: handles::resolve(ui, root, "pnlModeloDaSessao", "Panel", &mut problems) },
            lblRotuloModeloDaSessao: Label { id: handles::resolve(ui, root, "lblRotuloModeloDaSessao", "Label", &mut problems) },
            lblModeloDaSessao: Label { id: handles::resolve(ui, root, "lblModeloDaSessao", "Label", &mut problems) },
            pnlSistemaDaSessao: Panel { id: handles::resolve(ui, root, "pnlSistemaDaSessao", "Panel", &mut problems) },
            lblRotuloSistemaDaSessao: Label { id: handles::resolve(ui, root, "lblRotuloSistemaDaSessao", "Label", &mut problems) },
            lblSistemaDaSessao: Label { id: handles::resolve(ui, root, "lblSistemaDaSessao", "Label", &mut problems) },
            pnlPlataformaDaSessao: Panel { id: handles::resolve(ui, root, "pnlPlataformaDaSessao", "Panel", &mut problems) },
            lblRotuloPlataformaDaSessao: Label { id: handles::resolve(ui, root, "lblRotuloPlataformaDaSessao", "Label", &mut problems) },
            lblPlataformaDaSessao: Label { id: handles::resolve(ui, root, "lblPlataformaDaSessao", "Label", &mut problems) },
            pnlMidia: Panel { id: handles::resolve(ui, root, "pnlMidia", "Panel", &mut problems) },
            lytTopoMidia: Layout { id: handles::resolve(ui, root, "lytTopoMidia", "Layout", &mut problems) },
            btnAtualizarLista: Button { id: handles::resolve(ui, root, "btnAtualizarLista", "Button", &mut problems) },
            lytTextosMidia: Layout { id: handles::resolve(ui, root, "lytTextosMidia", "Layout", &mut problems) },
            lblTituloMidia: Label { id: handles::resolve(ui, root, "lblTituloMidia", "Label", &mut problems) },
            lblTextoMidia: Label { id: handles::resolve(ui, root, "lblTextoMidia", "Label", &mut problems) },
            lblCarregandoMidia: Label { id: handles::resolve(ui, root, "lblCarregandoMidia", "Label", &mut problems) },
            lstPerifericos: VirtualList { id: handles::resolve(ui, root, "lstPerifericos", "VirtualList", &mut problems) },
            pnlLinhaPeriferico: Panel { id: handles::resolve(ui, root, "pnlLinhaPeriferico", "Panel", &mut problems) },
            lblTituloDoTipo: Label { id: handles::resolve(ui, root, "lblTituloDoTipo", "Label", &mut problems) },
            lblNenhumPeriferico: Label { id: handles::resolve(ui, root, "lblNenhumPeriferico", "Label", &mut problems) },
            pnlPeriferico: Panel { id: handles::resolve(ui, root, "pnlPeriferico", "Panel", &mut problems) },
            icoEscolhido: Icon { id: handles::resolve(ui, root, "icoEscolhido", "Icon", &mut problems) },
            bdgEtiquetaPeriferico: Badge { id: handles::resolve(ui, root, "bdgEtiquetaPeriferico", "Badge", &mut problems) },
            lblNomePeriferico: Label { id: handles::resolve(ui, root, "lblNomePeriferico", "Label", &mut problems) },
            lytPartePermissoes: Layout { id: handles::resolve(ui, root, "lytPartePermissoes", "Layout", &mut problems) },
            pnlPermissoes: Panel { id: handles::resolve(ui, root, "pnlPermissoes", "Panel", &mut problems) },
            lytTopoPermissoes: Layout { id: handles::resolve(ui, root, "lytTopoPermissoes", "Layout", &mut problems) },
            btnConferirPermissoes: Button { id: handles::resolve(ui, root, "btnConferirPermissoes", "Button", &mut problems) },
            lytTextosPermissoes: Layout { id: handles::resolve(ui, root, "lytTextosPermissoes", "Layout", &mut problems) },
            lblTituloPermissoes: Label { id: handles::resolve(ui, root, "lblTituloPermissoes", "Label", &mut problems) },
            lblTextoPermissoes: Label { id: handles::resolve(ui, root, "lblTextoPermissoes", "Label", &mut problems) },
            lblVerificandoPermissoes: Label { id: handles::resolve(ui, root, "lblVerificandoPermissoes", "Label", &mut problems) },
            lytListaPermissoes: Layout { id: handles::resolve(ui, root, "lytListaPermissoes", "Layout", &mut problems) },
            pnlPermissaoMicrofone: Panel { id: handles::resolve(ui, root, "pnlPermissaoMicrofone", "Panel", &mut problems) },
            btnAbrirMicrofone: Button { id: handles::resolve(ui, root, "btnAbrirMicrofone", "Button", &mut problems) },
            bdgMicrofone: Badge { id: handles::resolve(ui, root, "bdgMicrofone", "Badge", &mut problems) },
            lytTextosMicrofone: Layout { id: handles::resolve(ui, root, "lytTextosMicrofone", "Layout", &mut problems) },
            lblMicrofone: Label { id: handles::resolve(ui, root, "lblMicrofone", "Label", &mut problems) },
            lblDescricaoMicrofone: Label { id: handles::resolve(ui, root, "lblDescricaoMicrofone", "Label", &mut problems) },
            lblMotivoMicrofone: Label { id: handles::resolve(ui, root, "lblMotivoMicrofone", "Label", &mut problems) },
            pnlPermissaoCamera: Panel { id: handles::resolve(ui, root, "pnlPermissaoCamera", "Panel", &mut problems) },
            btnAbrirCamera: Button { id: handles::resolve(ui, root, "btnAbrirCamera", "Button", &mut problems) },
            bdgCamera: Badge { id: handles::resolve(ui, root, "bdgCamera", "Badge", &mut problems) },
            lytTextosCamera: Layout { id: handles::resolve(ui, root, "lytTextosCamera", "Layout", &mut problems) },
            lblCamera: Label { id: handles::resolve(ui, root, "lblCamera", "Label", &mut problems) },
            lblDescricaoCamera: Label { id: handles::resolve(ui, root, "lblDescricaoCamera", "Label", &mut problems) },
            lblMotivoCamera: Label { id: handles::resolve(ui, root, "lblMotivoCamera", "Label", &mut problems) },
            pnlPermissaoNotificacoes: Panel { id: handles::resolve(ui, root, "pnlPermissaoNotificacoes", "Panel", &mut problems) },
            btnAbrirNotificacoes: Button { id: handles::resolve(ui, root, "btnAbrirNotificacoes", "Button", &mut problems) },
            bdgNotificacoes: Badge { id: handles::resolve(ui, root, "bdgNotificacoes", "Badge", &mut problems) },
            lytTextosNotificacoes: Layout { id: handles::resolve(ui, root, "lytTextosNotificacoes", "Layout", &mut problems) },
            lblNotificacoes: Label { id: handles::resolve(ui, root, "lblNotificacoes", "Label", &mut problems) },
            lblDescricaoNotificacoes: Label { id: handles::resolve(ui, root, "lblDescricaoNotificacoes", "Label", &mut problems) },
            lblMotivoNotificacoes: Label { id: handles::resolve(ui, root, "lblMotivoNotificacoes", "Label", &mut problems) },
            lblRodapePermissoes: Label { id: handles::resolve(ui, root, "lblRodapePermissoes", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmDispositivos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmDispositivosComponents {
            form: instance.form,
            lytParteSessao: instance.lytParteSessao,
            pnlSessaoAtual: instance.pnlSessaoAtual,
            lytTopoSessao: instance.lytTopoSessao,
            bdgSessaoAtiva: instance.bdgSessaoAtiva,
            lytTextosSessao: instance.lytTextosSessao,
            lblTituloSessao: instance.lblTituloSessao,
            lblTextoSessao: instance.lblTextoSessao,
            lytCamposSessao: instance.lytCamposSessao,
            pnlNomeDoComputador: instance.pnlNomeDoComputador,
            lblRotuloNomeDoComputador: instance.lblRotuloNomeDoComputador,
            lblNomeDoComputador: instance.lblNomeDoComputador,
            pnlModeloDaSessao: instance.pnlModeloDaSessao,
            lblRotuloModeloDaSessao: instance.lblRotuloModeloDaSessao,
            lblModeloDaSessao: instance.lblModeloDaSessao,
            pnlSistemaDaSessao: instance.pnlSistemaDaSessao,
            lblRotuloSistemaDaSessao: instance.lblRotuloSistemaDaSessao,
            lblSistemaDaSessao: instance.lblSistemaDaSessao,
            pnlPlataformaDaSessao: instance.pnlPlataformaDaSessao,
            lblRotuloPlataformaDaSessao: instance.lblRotuloPlataformaDaSessao,
            lblPlataformaDaSessao: instance.lblPlataformaDaSessao,
            pnlMidia: instance.pnlMidia,
            lytTopoMidia: instance.lytTopoMidia,
            btnAtualizarLista: instance.btnAtualizarLista,
            lytTextosMidia: instance.lytTextosMidia,
            lblTituloMidia: instance.lblTituloMidia,
            lblTextoMidia: instance.lblTextoMidia,
            lblCarregandoMidia: instance.lblCarregandoMidia,
            lstPerifericos: instance.lstPerifericos,
            pnlLinhaPeriferico: instance.pnlLinhaPeriferico,
            lblTituloDoTipo: instance.lblTituloDoTipo,
            lblNenhumPeriferico: instance.lblNenhumPeriferico,
            pnlPeriferico: instance.pnlPeriferico,
            icoEscolhido: instance.icoEscolhido,
            bdgEtiquetaPeriferico: instance.bdgEtiquetaPeriferico,
            lblNomePeriferico: instance.lblNomePeriferico,
            lytPartePermissoes: instance.lytPartePermissoes,
            pnlPermissoes: instance.pnlPermissoes,
            lytTopoPermissoes: instance.lytTopoPermissoes,
            btnConferirPermissoes: instance.btnConferirPermissoes,
            lytTextosPermissoes: instance.lytTextosPermissoes,
            lblTituloPermissoes: instance.lblTituloPermissoes,
            lblTextoPermissoes: instance.lblTextoPermissoes,
            lblVerificandoPermissoes: instance.lblVerificandoPermissoes,
            lytListaPermissoes: instance.lytListaPermissoes,
            pnlPermissaoMicrofone: instance.pnlPermissaoMicrofone,
            btnAbrirMicrofone: instance.btnAbrirMicrofone,
            bdgMicrofone: instance.bdgMicrofone,
            lytTextosMicrofone: instance.lytTextosMicrofone,
            lblMicrofone: instance.lblMicrofone,
            lblDescricaoMicrofone: instance.lblDescricaoMicrofone,
            lblMotivoMicrofone: instance.lblMotivoMicrofone,
            pnlPermissaoCamera: instance.pnlPermissaoCamera,
            btnAbrirCamera: instance.btnAbrirCamera,
            bdgCamera: instance.bdgCamera,
            lytTextosCamera: instance.lytTextosCamera,
            lblCamera: instance.lblCamera,
            lblDescricaoCamera: instance.lblDescricaoCamera,
            lblMotivoCamera: instance.lblMotivoCamera,
            pnlPermissaoNotificacoes: instance.pnlPermissaoNotificacoes,
            btnAbrirNotificacoes: instance.btnAbrirNotificacoes,
            bdgNotificacoes: instance.bdgNotificacoes,
            lytTextosNotificacoes: instance.lytTextosNotificacoes,
            lblNotificacoes: instance.lblNotificacoes,
            lblDescricaoNotificacoes: instance.lblDescricaoNotificacoes,
            lblMotivoNotificacoes: instance.lblMotivoNotificacoes,
            lblRodapePermissoes: instance.lblRodapePermissoes,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmDispositivos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmDispositivos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmDispositivosComponents> {
        ui.form_components(ui.find_path("frmDispositivos")?)
    }

    /// Cria o frmDispositivos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmDispositivos")
    }

    /// Cria mais um frmDispositivos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmDispositivos`, `frmDispositivos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmDispositivosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmDispositivos")?;
        let name = ui.free_name_in(parent, "frmDispositivos");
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

    /// Os componentes de uma instância do frmDispositivos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmDispositivosComponents> {
        ui.form_components(root)
    }

    /// O frmDispositivos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmDispositivos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmDispositivos> {
        ui.form_instance(ui.find_path("frmDispositivos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmDispositivos> {
        let form = ui.find_path("frmDispositivos")?;
        ui.form_instance_mut(form)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgSessaoAtiva" => Some(self.bdgSessaoAtiva),
            "bdgEtiquetaPeriferico" => Some(self.bdgEtiquetaPeriferico),
            "bdgMicrofone" => Some(self.bdgMicrofone),
            "bdgCamera" => Some(self.bdgCamera),
            "bdgNotificacoes" => Some(self.bdgNotificacoes),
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
            "btnAtualizarLista" => Some(self.btnAtualizarLista),
            "btnConferirPermissoes" => Some(self.btnConferirPermissoes),
            "btnAbrirMicrofone" => Some(self.btnAbrirMicrofone),
            "btnAbrirCamera" => Some(self.btnAbrirCamera),
            "btnAbrirNotificacoes" => Some(self.btnAbrirNotificacoes),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoEscolhido" => Some(self.icoEscolhido),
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
            "lblTituloSessao" => Some(self.lblTituloSessao),
            "lblTextoSessao" => Some(self.lblTextoSessao),
            "lblRotuloNomeDoComputador" => Some(self.lblRotuloNomeDoComputador),
            "lblNomeDoComputador" => Some(self.lblNomeDoComputador),
            "lblRotuloModeloDaSessao" => Some(self.lblRotuloModeloDaSessao),
            "lblModeloDaSessao" => Some(self.lblModeloDaSessao),
            "lblRotuloSistemaDaSessao" => Some(self.lblRotuloSistemaDaSessao),
            "lblSistemaDaSessao" => Some(self.lblSistemaDaSessao),
            "lblRotuloPlataformaDaSessao" => Some(self.lblRotuloPlataformaDaSessao),
            "lblPlataformaDaSessao" => Some(self.lblPlataformaDaSessao),
            "lblTituloMidia" => Some(self.lblTituloMidia),
            "lblTextoMidia" => Some(self.lblTextoMidia),
            "lblCarregandoMidia" => Some(self.lblCarregandoMidia),
            "lblTituloDoTipo" => Some(self.lblTituloDoTipo),
            "lblNenhumPeriferico" => Some(self.lblNenhumPeriferico),
            "lblNomePeriferico" => Some(self.lblNomePeriferico),
            "lblTituloPermissoes" => Some(self.lblTituloPermissoes),
            "lblTextoPermissoes" => Some(self.lblTextoPermissoes),
            "lblVerificandoPermissoes" => Some(self.lblVerificandoPermissoes),
            "lblMicrofone" => Some(self.lblMicrofone),
            "lblDescricaoMicrofone" => Some(self.lblDescricaoMicrofone),
            "lblMotivoMicrofone" => Some(self.lblMotivoMicrofone),
            "lblCamera" => Some(self.lblCamera),
            "lblDescricaoCamera" => Some(self.lblDescricaoCamera),
            "lblMotivoCamera" => Some(self.lblMotivoCamera),
            "lblNotificacoes" => Some(self.lblNotificacoes),
            "lblDescricaoNotificacoes" => Some(self.lblDescricaoNotificacoes),
            "lblMotivoNotificacoes" => Some(self.lblMotivoNotificacoes),
            "lblRodapePermissoes" => Some(self.lblRodapePermissoes),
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
            "lytParteSessao" => Some(self.lytParteSessao),
            "lytTopoSessao" => Some(self.lytTopoSessao),
            "lytTextosSessao" => Some(self.lytTextosSessao),
            "lytCamposSessao" => Some(self.lytCamposSessao),
            "lytTopoMidia" => Some(self.lytTopoMidia),
            "lytTextosMidia" => Some(self.lytTextosMidia),
            "lytPartePermissoes" => Some(self.lytPartePermissoes),
            "lytTopoPermissoes" => Some(self.lytTopoPermissoes),
            "lytTextosPermissoes" => Some(self.lytTextosPermissoes),
            "lytListaPermissoes" => Some(self.lytListaPermissoes),
            "lytTextosMicrofone" => Some(self.lytTextosMicrofone),
            "lytTextosCamera" => Some(self.lytTextosCamera),
            "lytTextosNotificacoes" => Some(self.lytTextosNotificacoes),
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
            "pnlSessaoAtual" => Some(self.pnlSessaoAtual),
            "pnlNomeDoComputador" => Some(self.pnlNomeDoComputador),
            "pnlModeloDaSessao" => Some(self.pnlModeloDaSessao),
            "pnlSistemaDaSessao" => Some(self.pnlSistemaDaSessao),
            "pnlPlataformaDaSessao" => Some(self.pnlPlataformaDaSessao),
            "pnlMidia" => Some(self.pnlMidia),
            "pnlLinhaPeriferico" => Some(self.pnlLinhaPeriferico),
            "pnlPeriferico" => Some(self.pnlPeriferico),
            "pnlPermissoes" => Some(self.pnlPermissoes),
            "pnlPermissaoMicrofone" => Some(self.pnlPermissaoMicrofone),
            "pnlPermissaoCamera" => Some(self.pnlPermissaoCamera),
            "pnlPermissaoNotificacoes" => Some(self.pnlPermissaoNotificacoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstPerifericos" => Some(self.lstPerifericos),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

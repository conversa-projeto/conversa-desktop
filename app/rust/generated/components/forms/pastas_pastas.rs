
/// O form frmPastas: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPastas {
    pub form: Form,
    pub pnlDivisorPainel: Panel,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub btnNovaPasta: Button,
    pub lblTitulo: Label,
    pub pnlDivisorCabecalho: Panel,
    pub edtNovaPasta: Edit,
    pub lblVazio: Label,
    pub lblSolteNumaPasta: Label,
    pub pnlSugestoes: Panel,
    pub pnlDivisorSugestoes: Panel,
    pub lblTituloSugestoes: Label,
    pub btnSugerirPastas: Button,
    pub lblStatusSugestoes: Label,
    pub lstSugestoes: VirtualList,
    pub pnlLinhaSugestao: Panel,
    pub pnlSugestao: Panel,
    pub lblAutorSugestao: Label,
    pub lblTextoSugestao: Label,
    pub lytAcoesSugestao: Layout,
    pub icnPastaSugestao: Icon,
    pub btnIgnorarSugestao: Button,
    pub btnAceitarSugestao: Button,
    pub lblPastaSugestao: Label,
    pub btnAceitarTodas: Button,
    pub pnlEstadoPastas: Panel,
    pub lstPastas: VirtualList,
    pub pnlLinhaPasta: Panel,
    pub pnlPasta: Panel,
    pub icnPasta: Icon,
    pub btnOpcoesPasta: Button,
    pub lblQuantidade: Label,
    pub icnCompartilhada: Icon,
    pub edtRenomearPasta: Edit,
    pub lblNomePasta: Label,
    pub popOpcoesPasta: Popover,
    pub btnRenomearPasta: Button,
    pub pnlCompartilharPasta: Panel,
    pub lblCompartilharPasta: Label,
    pub lytCores: Layout,
    pub pnlCor0: Panel,
    pub pnlCor1: Panel,
    pub pnlCor2: Panel,
    pub pnlCor3: Panel,
    pub pnlCor4: Panel,
    pub pnlCor5: Panel,
    pub pnlCor6: Panel,
    pub pnlCor7: Panel,
    pub btnExcluirPasta: Button,
    pub data: super::pastas_pastas::Data,
}

/// Os componentes do frmPastas sem o estado, para o código fora dos handlers
/// (`FrmPastas::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPastasComponents {
    pub form: Form,
    pub pnlDivisorPainel: Panel,
    pub lytCabecalho: Layout,
    pub btnFechar: Button,
    pub btnNovaPasta: Button,
    pub lblTitulo: Label,
    pub pnlDivisorCabecalho: Panel,
    pub edtNovaPasta: Edit,
    pub lblVazio: Label,
    pub lblSolteNumaPasta: Label,
    pub pnlSugestoes: Panel,
    pub pnlDivisorSugestoes: Panel,
    pub lblTituloSugestoes: Label,
    pub btnSugerirPastas: Button,
    pub lblStatusSugestoes: Label,
    pub lstSugestoes: VirtualList,
    pub pnlLinhaSugestao: Panel,
    pub pnlSugestao: Panel,
    pub lblAutorSugestao: Label,
    pub lblTextoSugestao: Label,
    pub lytAcoesSugestao: Layout,
    pub icnPastaSugestao: Icon,
    pub btnIgnorarSugestao: Button,
    pub btnAceitarSugestao: Button,
    pub lblPastaSugestao: Label,
    pub btnAceitarTodas: Button,
    pub pnlEstadoPastas: Panel,
    pub lstPastas: VirtualList,
    pub pnlLinhaPasta: Panel,
    pub pnlPasta: Panel,
    pub icnPasta: Icon,
    pub btnOpcoesPasta: Button,
    pub lblQuantidade: Label,
    pub icnCompartilhada: Icon,
    pub edtRenomearPasta: Edit,
    pub lblNomePasta: Label,
    pub popOpcoesPasta: Popover,
    pub btnRenomearPasta: Button,
    pub pnlCompartilharPasta: Panel,
    pub lblCompartilharPasta: Label,
    pub lytCores: Layout,
    pub pnlCor0: Panel,
    pub pnlCor1: Panel,
    pub pnlCor2: Panel,
    pub pnlCor3: Panel,
    pub pnlCor4: Panel,
    pub pnlCor5: Panel,
    pub pnlCor6: Panel,
    pub pnlCor7: Panel,
    pub btnExcluirPasta: Button,
}

/// Uma linha do `lstSugestoes` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmPastasLstSugestoesRow {
    pub index: usize,
    pub pnlLinhaSugestao: Panel,
    pub pnlSugestao: Panel,
    pub lblAutorSugestao: Label,
    pub lblTextoSugestao: Label,
    pub lytAcoesSugestao: Layout,
    pub icnPastaSugestao: Icon,
    pub btnIgnorarSugestao: Button,
    pub btnAceitarSugestao: Button,
    pub lblPastaSugestao: Label,
}

/// Uma linha do `lstPastas` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmPastasLstPastasRow {
    pub index: usize,
    pub pnlLinhaPasta: Panel,
    pub pnlPasta: Panel,
    pub icnPasta: Icon,
    pub btnOpcoesPasta: Button,
    pub lblQuantidade: Label,
    pub icnCompartilhada: Icon,
    pub edtRenomearPasta: Edit,
    pub lblNomePasta: Label,
}

impl FrmPastasComponents {
    /// A linha do item `index` do `lstSugestoes` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstSugestoes_row(&self, ui: &Ui, index: usize) -> Option<FrmPastasLstSugestoesRow> {
        Some(FrmPastasLstSugestoesRow {
            index,
            pnlLinhaSugestao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.pnlLinhaSugestao.id)? },
            pnlSugestao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.pnlSugestao.id)? },
            lblAutorSugestao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lblAutorSugestao.id)? },
            lblTextoSugestao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lblTextoSugestao.id)? },
            lytAcoesSugestao: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lytAcoesSugestao.id)? },
            icnPastaSugestao: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.icnPastaSugestao.id)? },
            btnIgnorarSugestao: Button { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.btnIgnorarSugestao.id)? },
            btnAceitarSugestao: Button { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.btnAceitarSugestao.id)? },
            lblPastaSugestao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lblPastaSugestao.id)? },
        })
    }

    /// A linha do `lstSugestoes` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstSugestoes_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPastasLstSugestoesRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstSugestoes.id, component)?;
        self.lstSugestoes_row(ui, index)
    }

    /// A linha do item `index` do `lstPastas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPastas_row(&self, ui: &Ui, index: usize) -> Option<FrmPastasLstPastasRow> {
        Some(FrmPastasLstPastasRow {
            index,
            pnlLinhaPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.pnlLinhaPasta.id)? },
            pnlPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.pnlPasta.id)? },
            icnPasta: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.icnPasta.id)? },
            btnOpcoesPasta: Button { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.btnOpcoesPasta.id)? },
            lblQuantidade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.lblQuantidade.id)? },
            icnCompartilhada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.icnCompartilhada.id)? },
            edtRenomearPasta: Edit { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.edtRenomearPasta.id)? },
            lblNomePasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.lblNomePasta.id)? },
        })
    }

    /// A linha do `lstPastas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPastas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPastasLstPastasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPastas.id, component)?;
        self.lstPastas_row(ui, index)
    }

}

impl std::ops::Deref for FrmPastas {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPastas {
    /// A linha do item `index` do `lstSugestoes` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstSugestoes_row(&self, ui: &Ui, index: usize) -> Option<FrmPastasLstSugestoesRow> {
        Some(FrmPastasLstSugestoesRow {
            index,
            pnlLinhaSugestao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.pnlLinhaSugestao.id)? },
            pnlSugestao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.pnlSugestao.id)? },
            lblAutorSugestao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lblAutorSugestao.id)? },
            lblTextoSugestao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lblTextoSugestao.id)? },
            lytAcoesSugestao: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lytAcoesSugestao.id)? },
            icnPastaSugestao: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.icnPastaSugestao.id)? },
            btnIgnorarSugestao: Button { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.btnIgnorarSugestao.id)? },
            btnAceitarSugestao: Button { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.btnAceitarSugestao.id)? },
            lblPastaSugestao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstSugestoes.id, index, self.lblPastaSugestao.id)? },
        })
    }

    /// A linha do `lstSugestoes` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstSugestoes_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPastasLstSugestoesRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstSugestoes.id, component)?;
        self.lstSugestoes_row(ui, index)
    }

    /// A linha do item `index` do `lstPastas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstPastas_row(&self, ui: &Ui, index: usize) -> Option<FrmPastasLstPastasRow> {
        Some(FrmPastasLstPastasRow {
            index,
            pnlLinhaPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.pnlLinhaPasta.id)? },
            pnlPasta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.pnlPasta.id)? },
            icnPasta: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.icnPasta.id)? },
            btnOpcoesPasta: Button { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.btnOpcoesPasta.id)? },
            lblQuantidade: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.lblQuantidade.id)? },
            icnCompartilhada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.icnCompartilhada.id)? },
            edtRenomearPasta: Edit { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.edtRenomearPasta.id)? },
            lblNomePasta: Label { id: aylis::prelude::VirtualList::part(ui, self.lstPastas.id, index, self.lblNomePasta.id)? },
        })
    }

    /// A linha do `lstPastas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstPastas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmPastasLstPastasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstPastas.id, component)?;
        self.lstPastas_row(ui, index)
    }

    /// Monta a instância de um frmPastas recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlDivisorPainel: Panel { id: handles::resolve(ui, root, "pnlDivisorPainel", "Panel", &mut problems) },
            lytCabecalho: Layout { id: handles::resolve(ui, root, "lytCabecalho", "Layout", &mut problems) },
            btnFechar: Button { id: handles::resolve(ui, root, "btnFechar", "Button", &mut problems) },
            btnNovaPasta: Button { id: handles::resolve(ui, root, "btnNovaPasta", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            pnlDivisorCabecalho: Panel { id: handles::resolve(ui, root, "pnlDivisorCabecalho", "Panel", &mut problems) },
            edtNovaPasta: Edit { id: handles::resolve(ui, root, "edtNovaPasta", "Edit", &mut problems) },
            lblVazio: Label { id: handles::resolve(ui, root, "lblVazio", "Label", &mut problems) },
            lblSolteNumaPasta: Label { id: handles::resolve(ui, root, "lblSolteNumaPasta", "Label", &mut problems) },
            pnlSugestoes: Panel { id: handles::resolve(ui, root, "pnlSugestoes", "Panel", &mut problems) },
            pnlDivisorSugestoes: Panel { id: handles::resolve(ui, root, "pnlDivisorSugestoes", "Panel", &mut problems) },
            lblTituloSugestoes: Label { id: handles::resolve(ui, root, "lblTituloSugestoes", "Label", &mut problems) },
            btnSugerirPastas: Button { id: handles::resolve(ui, root, "btnSugerirPastas", "Button", &mut problems) },
            lblStatusSugestoes: Label { id: handles::resolve(ui, root, "lblStatusSugestoes", "Label", &mut problems) },
            lstSugestoes: VirtualList { id: handles::resolve(ui, root, "lstSugestoes", "VirtualList", &mut problems) },
            pnlLinhaSugestao: Panel { id: handles::resolve(ui, root, "pnlLinhaSugestao", "Panel", &mut problems) },
            pnlSugestao: Panel { id: handles::resolve(ui, root, "pnlSugestao", "Panel", &mut problems) },
            lblAutorSugestao: Label { id: handles::resolve(ui, root, "lblAutorSugestao", "Label", &mut problems) },
            lblTextoSugestao: Label { id: handles::resolve(ui, root, "lblTextoSugestao", "Label", &mut problems) },
            lytAcoesSugestao: Layout { id: handles::resolve(ui, root, "lytAcoesSugestao", "Layout", &mut problems) },
            icnPastaSugestao: Icon { id: handles::resolve(ui, root, "icnPastaSugestao", "Icon", &mut problems) },
            btnIgnorarSugestao: Button { id: handles::resolve(ui, root, "btnIgnorarSugestao", "Button", &mut problems) },
            btnAceitarSugestao: Button { id: handles::resolve(ui, root, "btnAceitarSugestao", "Button", &mut problems) },
            lblPastaSugestao: Label { id: handles::resolve(ui, root, "lblPastaSugestao", "Label", &mut problems) },
            btnAceitarTodas: Button { id: handles::resolve(ui, root, "btnAceitarTodas", "Button", &mut problems) },
            pnlEstadoPastas: Panel { id: handles::resolve(ui, root, "pnlEstadoPastas", "Panel", &mut problems) },
            lstPastas: VirtualList { id: handles::resolve(ui, root, "lstPastas", "VirtualList", &mut problems) },
            pnlLinhaPasta: Panel { id: handles::resolve(ui, root, "pnlLinhaPasta", "Panel", &mut problems) },
            pnlPasta: Panel { id: handles::resolve(ui, root, "pnlPasta", "Panel", &mut problems) },
            icnPasta: Icon { id: handles::resolve(ui, root, "icnPasta", "Icon", &mut problems) },
            btnOpcoesPasta: Button { id: handles::resolve(ui, root, "btnOpcoesPasta", "Button", &mut problems) },
            lblQuantidade: Label { id: handles::resolve(ui, root, "lblQuantidade", "Label", &mut problems) },
            icnCompartilhada: Icon { id: handles::resolve(ui, root, "icnCompartilhada", "Icon", &mut problems) },
            edtRenomearPasta: Edit { id: handles::resolve(ui, root, "edtRenomearPasta", "Edit", &mut problems) },
            lblNomePasta: Label { id: handles::resolve(ui, root, "lblNomePasta", "Label", &mut problems) },
            popOpcoesPasta: Popover { id: handles::resolve(ui, root, "popOpcoesPasta", "Popover", &mut problems) },
            btnRenomearPasta: Button { id: handles::resolve(ui, root, "btnRenomearPasta", "Button", &mut problems) },
            pnlCompartilharPasta: Panel { id: handles::resolve(ui, root, "pnlCompartilharPasta", "Panel", &mut problems) },
            lblCompartilharPasta: Label { id: handles::resolve(ui, root, "lblCompartilharPasta", "Label", &mut problems) },
            lytCores: Layout { id: handles::resolve(ui, root, "lytCores", "Layout", &mut problems) },
            pnlCor0: Panel { id: handles::resolve(ui, root, "pnlCor0", "Panel", &mut problems) },
            pnlCor1: Panel { id: handles::resolve(ui, root, "pnlCor1", "Panel", &mut problems) },
            pnlCor2: Panel { id: handles::resolve(ui, root, "pnlCor2", "Panel", &mut problems) },
            pnlCor3: Panel { id: handles::resolve(ui, root, "pnlCor3", "Panel", &mut problems) },
            pnlCor4: Panel { id: handles::resolve(ui, root, "pnlCor4", "Panel", &mut problems) },
            pnlCor5: Panel { id: handles::resolve(ui, root, "pnlCor5", "Panel", &mut problems) },
            pnlCor6: Panel { id: handles::resolve(ui, root, "pnlCor6", "Panel", &mut problems) },
            pnlCor7: Panel { id: handles::resolve(ui, root, "pnlCor7", "Panel", &mut problems) },
            btnExcluirPasta: Button { id: handles::resolve(ui, root, "btnExcluirPasta", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPastas não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPastasComponents {
            form: instance.form,
            pnlDivisorPainel: instance.pnlDivisorPainel,
            lytCabecalho: instance.lytCabecalho,
            btnFechar: instance.btnFechar,
            btnNovaPasta: instance.btnNovaPasta,
            lblTitulo: instance.lblTitulo,
            pnlDivisorCabecalho: instance.pnlDivisorCabecalho,
            edtNovaPasta: instance.edtNovaPasta,
            lblVazio: instance.lblVazio,
            lblSolteNumaPasta: instance.lblSolteNumaPasta,
            pnlSugestoes: instance.pnlSugestoes,
            pnlDivisorSugestoes: instance.pnlDivisorSugestoes,
            lblTituloSugestoes: instance.lblTituloSugestoes,
            btnSugerirPastas: instance.btnSugerirPastas,
            lblStatusSugestoes: instance.lblStatusSugestoes,
            lstSugestoes: instance.lstSugestoes,
            pnlLinhaSugestao: instance.pnlLinhaSugestao,
            pnlSugestao: instance.pnlSugestao,
            lblAutorSugestao: instance.lblAutorSugestao,
            lblTextoSugestao: instance.lblTextoSugestao,
            lytAcoesSugestao: instance.lytAcoesSugestao,
            icnPastaSugestao: instance.icnPastaSugestao,
            btnIgnorarSugestao: instance.btnIgnorarSugestao,
            btnAceitarSugestao: instance.btnAceitarSugestao,
            lblPastaSugestao: instance.lblPastaSugestao,
            btnAceitarTodas: instance.btnAceitarTodas,
            pnlEstadoPastas: instance.pnlEstadoPastas,
            lstPastas: instance.lstPastas,
            pnlLinhaPasta: instance.pnlLinhaPasta,
            pnlPasta: instance.pnlPasta,
            icnPasta: instance.icnPasta,
            btnOpcoesPasta: instance.btnOpcoesPasta,
            lblQuantidade: instance.lblQuantidade,
            icnCompartilhada: instance.icnCompartilhada,
            edtRenomearPasta: instance.edtRenomearPasta,
            lblNomePasta: instance.lblNomePasta,
            popOpcoesPasta: instance.popOpcoesPasta,
            btnRenomearPasta: instance.btnRenomearPasta,
            pnlCompartilharPasta: instance.pnlCompartilharPasta,
            lblCompartilharPasta: instance.lblCompartilharPasta,
            lytCores: instance.lytCores,
            pnlCor0: instance.pnlCor0,
            pnlCor1: instance.pnlCor1,
            pnlCor2: instance.pnlCor2,
            pnlCor3: instance.pnlCor3,
            pnlCor4: instance.pnlCor4,
            pnlCor5: instance.pnlCor5,
            pnlCor6: instance.pnlCor6,
            pnlCor7: instance.pnlCor7,
            btnExcluirPasta: instance.btnExcluirPasta,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPastas aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPastas chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPastasComponents> {
        ui.form_components(ui.find_path("frmPastas")?)
    }

    /// Cria o frmPastas (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPastas")
    }

    /// Cria mais um frmPastas dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPastas`, `frmPastas2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPastasComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPastas")?;
        let name = ui.free_name_in(parent, "frmPastas");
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

    /// Os componentes de uma instância do frmPastas (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPastasComponents> {
        ui.form_components(root)
    }

    /// O frmPastas aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPastas, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPastas> {
        ui.form_instance(ui.find_path("frmPastas")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPastas> {
        let form = ui.find_path("frmPastas")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFechar" => Some(self.btnFechar),
            "btnNovaPasta" => Some(self.btnNovaPasta),
            "btnSugerirPastas" => Some(self.btnSugerirPastas),
            "btnIgnorarSugestao" => Some(self.btnIgnorarSugestao),
            "btnAceitarSugestao" => Some(self.btnAceitarSugestao),
            "btnAceitarTodas" => Some(self.btnAceitarTodas),
            "btnOpcoesPasta" => Some(self.btnOpcoesPasta),
            "btnRenomearPasta" => Some(self.btnRenomearPasta),
            "btnExcluirPasta" => Some(self.btnExcluirPasta),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNovaPasta" => Some(self.edtNovaPasta),
            "edtRenomearPasta" => Some(self.edtRenomearPasta),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icnPastaSugestao" => Some(self.icnPastaSugestao),
            "icnPasta" => Some(self.icnPasta),
            "icnCompartilhada" => Some(self.icnCompartilhada),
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
            "lblTitulo" => Some(self.lblTitulo),
            "lblVazio" => Some(self.lblVazio),
            "lblSolteNumaPasta" => Some(self.lblSolteNumaPasta),
            "lblTituloSugestoes" => Some(self.lblTituloSugestoes),
            "lblStatusSugestoes" => Some(self.lblStatusSugestoes),
            "lblAutorSugestao" => Some(self.lblAutorSugestao),
            "lblTextoSugestao" => Some(self.lblTextoSugestao),
            "lblPastaSugestao" => Some(self.lblPastaSugestao),
            "lblQuantidade" => Some(self.lblQuantidade),
            "lblNomePasta" => Some(self.lblNomePasta),
            "lblCompartilharPasta" => Some(self.lblCompartilharPasta),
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
            "lytCabecalho" => Some(self.lytCabecalho),
            "lytAcoesSugestao" => Some(self.lytAcoesSugestao),
            "lytCores" => Some(self.lytCores),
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
            "pnlDivisorPainel" => Some(self.pnlDivisorPainel),
            "pnlDivisorCabecalho" => Some(self.pnlDivisorCabecalho),
            "pnlSugestoes" => Some(self.pnlSugestoes),
            "pnlDivisorSugestoes" => Some(self.pnlDivisorSugestoes),
            "pnlLinhaSugestao" => Some(self.pnlLinhaSugestao),
            "pnlSugestao" => Some(self.pnlSugestao),
            "pnlEstadoPastas" => Some(self.pnlEstadoPastas),
            "pnlLinhaPasta" => Some(self.pnlLinhaPasta),
            "pnlPasta" => Some(self.pnlPasta),
            "pnlCompartilharPasta" => Some(self.pnlCompartilharPasta),
            "pnlCor0" => Some(self.pnlCor0),
            "pnlCor1" => Some(self.pnlCor1),
            "pnlCor2" => Some(self.pnlCor2),
            "pnlCor3" => Some(self.pnlCor3),
            "pnlCor4" => Some(self.pnlCor4),
            "pnlCor5" => Some(self.pnlCor5),
            "pnlCor6" => Some(self.pnlCor6),
            "pnlCor7" => Some(self.pnlCor7),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Popover deste form com o nome (`None` se não há um Popover com ele).
    pub fn find_popover(&self, name: &str) -> Option<Popover> {
        match name {
            "popOpcoesPasta" => Some(self.popOpcoesPasta),
            _ => None,
        }
    }

    /// O Popover que disparou o evento (`None` se o `sender` não é um Popover deste form).
    pub fn sender_as_popover(&self, ui: &Ui, sender: ComponentId) -> Option<Popover> {
        self.find_popover(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstSugestoes" => Some(self.lstSugestoes),
            "lstPastas" => Some(self.lstPastas),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

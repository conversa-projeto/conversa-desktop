
/// O form frmConversas: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmConversas {
    pub form: Form,
    pub lytBusca: Layout,
    pub btnNovoGrupo: Button,
    pub btnPesquisarTodos: Button,
    pub edtBusca: Edit,
    pub pnlEstadoLista: Panel,
    pub pmnConversa: PopupMenu,
    pub mniFixar: MenuItem,
    pub mniDesafixar: MenuItem,
    pub mniArquivar: MenuItem,
    pub mniDesarquivar: MenuItem,
    pub mniDadosDoGrupo: MenuItem,
    pub mniNovaJanela: MenuItem,
    pub lstConversas: VirtualList,
    pub pnlLinha: Panel,
    pub pnlAberta: Panel,
    pub pnlDivisorLinha: Panel,
    pub pnlSecao: Panel,
    pub icoSecaoFechada: Icon,
    pub icoSecaoAberta: Icon,
    pub lblSecao: Label,
    pub pnlSecaoNova: Panel,
    pub lblNovaConversa: Label,
    pub pnlTracoNovaConversa: Panel,
    pub pnlContato: Panel,
    pub lytAvatarContato: Layout,
    pub lblContato: Label,
    pub pnlItem: Panel,
    pub lytAvatar: Layout,
    pub btnMaisOpcoes: Button,
    pub btnNovaJanela: Button,
    pub lytTextosItem: Layout,
    pub lytLinhaTitulo: Layout,
    pub lblHora: Label,
    pub icoFixada: Icon,
    pub pnlArquivada: Panel,
    pub lblArquivada: Label,
    pub icoGrupo: Icon,
    pub lblTitulo: Label,
    pub lytLinhaPrevia: Layout,
    pub bdgNaoLidas: Badge,
    pub actDigitando: ActivityIndicator,
    pub actGravando: ActivityIndicator,
    pub lblPrevia: Label,
    pub lytSoltar: Layout,
    pub pnlSoltarAntes: Panel,
    pub pnlLinhaAntes: Panel,
    pub pnlSoltarDepois: Panel,
    pub pnlLinhaDepois: Panel,
    pub data: super::conversas_conversas::Data,
}

/// Os componentes do frmConversas sem o estado, para o código fora dos handlers
/// (`FrmConversas::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmConversasComponents {
    pub form: Form,
    pub lytBusca: Layout,
    pub btnNovoGrupo: Button,
    pub btnPesquisarTodos: Button,
    pub edtBusca: Edit,
    pub pnlEstadoLista: Panel,
    pub pmnConversa: PopupMenu,
    pub mniFixar: MenuItem,
    pub mniDesafixar: MenuItem,
    pub mniArquivar: MenuItem,
    pub mniDesarquivar: MenuItem,
    pub mniDadosDoGrupo: MenuItem,
    pub mniNovaJanela: MenuItem,
    pub lstConversas: VirtualList,
    pub pnlLinha: Panel,
    pub pnlAberta: Panel,
    pub pnlDivisorLinha: Panel,
    pub pnlSecao: Panel,
    pub icoSecaoFechada: Icon,
    pub icoSecaoAberta: Icon,
    pub lblSecao: Label,
    pub pnlSecaoNova: Panel,
    pub lblNovaConversa: Label,
    pub pnlTracoNovaConversa: Panel,
    pub pnlContato: Panel,
    pub lytAvatarContato: Layout,
    pub lblContato: Label,
    pub pnlItem: Panel,
    pub lytAvatar: Layout,
    pub btnMaisOpcoes: Button,
    pub btnNovaJanela: Button,
    pub lytTextosItem: Layout,
    pub lytLinhaTitulo: Layout,
    pub lblHora: Label,
    pub icoFixada: Icon,
    pub pnlArquivada: Panel,
    pub lblArquivada: Label,
    pub icoGrupo: Icon,
    pub lblTitulo: Label,
    pub lytLinhaPrevia: Layout,
    pub bdgNaoLidas: Badge,
    pub actDigitando: ActivityIndicator,
    pub actGravando: ActivityIndicator,
    pub lblPrevia: Label,
    pub lytSoltar: Layout,
    pub pnlSoltarAntes: Panel,
    pub pnlLinhaAntes: Panel,
    pub pnlSoltarDepois: Panel,
    pub pnlLinhaDepois: Panel,
}

/// Uma linha do `lstConversas` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmConversasLstConversasRow {
    pub index: usize,
    pub pnlLinha: Panel,
    pub pnlAberta: Panel,
    pub pnlDivisorLinha: Panel,
    pub pnlSecao: Panel,
    pub icoSecaoFechada: Icon,
    pub icoSecaoAberta: Icon,
    pub lblSecao: Label,
    pub pnlSecaoNova: Panel,
    pub lblNovaConversa: Label,
    pub pnlTracoNovaConversa: Panel,
    pub pnlContato: Panel,
    pub lytAvatarContato: Layout,
    pub lblContato: Label,
    pub pnlItem: Panel,
    pub lytAvatar: Layout,
    pub btnMaisOpcoes: Button,
    pub btnNovaJanela: Button,
    pub lytTextosItem: Layout,
    pub lytLinhaTitulo: Layout,
    pub lblHora: Label,
    pub icoFixada: Icon,
    pub pnlArquivada: Panel,
    pub lblArquivada: Label,
    pub icoGrupo: Icon,
    pub lblTitulo: Label,
    pub lytLinhaPrevia: Layout,
    pub bdgNaoLidas: Badge,
    pub actDigitando: ActivityIndicator,
    pub actGravando: ActivityIndicator,
    pub lblPrevia: Label,
    pub lytSoltar: Layout,
    pub pnlSoltarAntes: Panel,
    pub pnlLinhaAntes: Panel,
    pub pnlSoltarDepois: Panel,
    pub pnlLinhaDepois: Panel,
}

impl FrmConversasComponents {
    /// A linha do item `index` do `lstConversas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstConversas_row(&self, ui: &Ui, index: usize) -> Option<FrmConversasLstConversasRow> {
        Some(FrmConversasLstConversasRow {
            index,
            pnlLinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlLinha.id)? },
            pnlAberta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlAberta.id)? },
            pnlDivisorLinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlDivisorLinha.id)? },
            pnlSecao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSecao.id)? },
            icoSecaoFechada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoSecaoFechada.id)? },
            icoSecaoAberta: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoSecaoAberta.id)? },
            lblSecao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblSecao.id)? },
            pnlSecaoNova: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSecaoNova.id)? },
            lblNovaConversa: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblNovaConversa.id)? },
            pnlTracoNovaConversa: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlTracoNovaConversa.id)? },
            pnlContato: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlContato.id)? },
            lytAvatarContato: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytAvatarContato.id)? },
            lblContato: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblContato.id)? },
            pnlItem: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlItem.id)? },
            lytAvatar: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytAvatar.id)? },
            btnMaisOpcoes: Button { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.btnMaisOpcoes.id)? },
            btnNovaJanela: Button { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.btnNovaJanela.id)? },
            lytTextosItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytTextosItem.id)? },
            lytLinhaTitulo: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytLinhaTitulo.id)? },
            lblHora: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblHora.id)? },
            icoFixada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoFixada.id)? },
            pnlArquivada: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlArquivada.id)? },
            lblArquivada: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblArquivada.id)? },
            icoGrupo: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoGrupo.id)? },
            lblTitulo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblTitulo.id)? },
            lytLinhaPrevia: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytLinhaPrevia.id)? },
            bdgNaoLidas: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.bdgNaoLidas.id)? },
            actDigitando: ActivityIndicator { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.actDigitando.id)? },
            actGravando: ActivityIndicator { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.actGravando.id)? },
            lblPrevia: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblPrevia.id)? },
            lytSoltar: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytSoltar.id)? },
            pnlSoltarAntes: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSoltarAntes.id)? },
            pnlLinhaAntes: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlLinhaAntes.id)? },
            pnlSoltarDepois: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSoltarDepois.id)? },
            pnlLinhaDepois: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlLinhaDepois.id)? },
        })
    }

    /// A linha do `lstConversas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstConversas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmConversasLstConversasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstConversas.id, component)?;
        self.lstConversas_row(ui, index)
    }

}

impl std::ops::Deref for FrmConversas {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmConversas {
    /// A linha do item `index` do `lstConversas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstConversas_row(&self, ui: &Ui, index: usize) -> Option<FrmConversasLstConversasRow> {
        Some(FrmConversasLstConversasRow {
            index,
            pnlLinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlLinha.id)? },
            pnlAberta: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlAberta.id)? },
            pnlDivisorLinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlDivisorLinha.id)? },
            pnlSecao: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSecao.id)? },
            icoSecaoFechada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoSecaoFechada.id)? },
            icoSecaoAberta: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoSecaoAberta.id)? },
            lblSecao: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblSecao.id)? },
            pnlSecaoNova: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSecaoNova.id)? },
            lblNovaConversa: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblNovaConversa.id)? },
            pnlTracoNovaConversa: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlTracoNovaConversa.id)? },
            pnlContato: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlContato.id)? },
            lytAvatarContato: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytAvatarContato.id)? },
            lblContato: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblContato.id)? },
            pnlItem: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlItem.id)? },
            lytAvatar: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytAvatar.id)? },
            btnMaisOpcoes: Button { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.btnMaisOpcoes.id)? },
            btnNovaJanela: Button { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.btnNovaJanela.id)? },
            lytTextosItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytTextosItem.id)? },
            lytLinhaTitulo: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytLinhaTitulo.id)? },
            lblHora: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblHora.id)? },
            icoFixada: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoFixada.id)? },
            pnlArquivada: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlArquivada.id)? },
            lblArquivada: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblArquivada.id)? },
            icoGrupo: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.icoGrupo.id)? },
            lblTitulo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblTitulo.id)? },
            lytLinhaPrevia: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytLinhaPrevia.id)? },
            bdgNaoLidas: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.bdgNaoLidas.id)? },
            actDigitando: ActivityIndicator { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.actDigitando.id)? },
            actGravando: ActivityIndicator { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.actGravando.id)? },
            lblPrevia: Label { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lblPrevia.id)? },
            lytSoltar: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.lytSoltar.id)? },
            pnlSoltarAntes: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSoltarAntes.id)? },
            pnlLinhaAntes: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlLinhaAntes.id)? },
            pnlSoltarDepois: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlSoltarDepois.id)? },
            pnlLinhaDepois: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstConversas.id, index, self.pnlLinhaDepois.id)? },
        })
    }

    /// A linha do `lstConversas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstConversas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmConversasLstConversasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstConversas.id, component)?;
        self.lstConversas_row(ui, index)
    }

    /// Monta a instância de um frmConversas recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytBusca: Layout { id: handles::resolve(ui, root, "lytBusca", "Layout", &mut problems) },
            btnNovoGrupo: Button { id: handles::resolve(ui, root, "btnNovoGrupo", "Button", &mut problems) },
            btnPesquisarTodos: Button { id: handles::resolve(ui, root, "btnPesquisarTodos", "Button", &mut problems) },
            edtBusca: Edit { id: handles::resolve(ui, root, "edtBusca", "Edit", &mut problems) },
            pnlEstadoLista: Panel { id: handles::resolve(ui, root, "pnlEstadoLista", "Panel", &mut problems) },
            pmnConversa: PopupMenu { id: handles::resolve(ui, root, "pmnConversa", "PopupMenu", &mut problems) },
            mniFixar: MenuItem { id: handles::resolve(ui, root, "mniFixar", "MenuItem", &mut problems) },
            mniDesafixar: MenuItem { id: handles::resolve(ui, root, "mniDesafixar", "MenuItem", &mut problems) },
            mniArquivar: MenuItem { id: handles::resolve(ui, root, "mniArquivar", "MenuItem", &mut problems) },
            mniDesarquivar: MenuItem { id: handles::resolve(ui, root, "mniDesarquivar", "MenuItem", &mut problems) },
            mniDadosDoGrupo: MenuItem { id: handles::resolve(ui, root, "mniDadosDoGrupo", "MenuItem", &mut problems) },
            mniNovaJanela: MenuItem { id: handles::resolve(ui, root, "mniNovaJanela", "MenuItem", &mut problems) },
            lstConversas: VirtualList { id: handles::resolve(ui, root, "lstConversas", "VirtualList", &mut problems) },
            pnlLinha: Panel { id: handles::resolve(ui, root, "pnlLinha", "Panel", &mut problems) },
            pnlAberta: Panel { id: handles::resolve(ui, root, "pnlAberta", "Panel", &mut problems) },
            pnlDivisorLinha: Panel { id: handles::resolve(ui, root, "pnlDivisorLinha", "Panel", &mut problems) },
            pnlSecao: Panel { id: handles::resolve(ui, root, "pnlSecao", "Panel", &mut problems) },
            icoSecaoFechada: Icon { id: handles::resolve(ui, root, "icoSecaoFechada", "Icon", &mut problems) },
            icoSecaoAberta: Icon { id: handles::resolve(ui, root, "icoSecaoAberta", "Icon", &mut problems) },
            lblSecao: Label { id: handles::resolve(ui, root, "lblSecao", "Label", &mut problems) },
            pnlSecaoNova: Panel { id: handles::resolve(ui, root, "pnlSecaoNova", "Panel", &mut problems) },
            lblNovaConversa: Label { id: handles::resolve(ui, root, "lblNovaConversa", "Label", &mut problems) },
            pnlTracoNovaConversa: Panel { id: handles::resolve(ui, root, "pnlTracoNovaConversa", "Panel", &mut problems) },
            pnlContato: Panel { id: handles::resolve(ui, root, "pnlContato", "Panel", &mut problems) },
            lytAvatarContato: Layout { id: handles::resolve(ui, root, "lytAvatarContato", "Layout", &mut problems) },
            lblContato: Label { id: handles::resolve(ui, root, "lblContato", "Label", &mut problems) },
            pnlItem: Panel { id: handles::resolve(ui, root, "pnlItem", "Panel", &mut problems) },
            lytAvatar: Layout { id: handles::resolve(ui, root, "lytAvatar", "Layout", &mut problems) },
            btnMaisOpcoes: Button { id: handles::resolve(ui, root, "btnMaisOpcoes", "Button", &mut problems) },
            btnNovaJanela: Button { id: handles::resolve(ui, root, "btnNovaJanela", "Button", &mut problems) },
            lytTextosItem: Layout { id: handles::resolve(ui, root, "lytTextosItem", "Layout", &mut problems) },
            lytLinhaTitulo: Layout { id: handles::resolve(ui, root, "lytLinhaTitulo", "Layout", &mut problems) },
            lblHora: Label { id: handles::resolve(ui, root, "lblHora", "Label", &mut problems) },
            icoFixada: Icon { id: handles::resolve(ui, root, "icoFixada", "Icon", &mut problems) },
            pnlArquivada: Panel { id: handles::resolve(ui, root, "pnlArquivada", "Panel", &mut problems) },
            lblArquivada: Label { id: handles::resolve(ui, root, "lblArquivada", "Label", &mut problems) },
            icoGrupo: Icon { id: handles::resolve(ui, root, "icoGrupo", "Icon", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lytLinhaPrevia: Layout { id: handles::resolve(ui, root, "lytLinhaPrevia", "Layout", &mut problems) },
            bdgNaoLidas: Badge { id: handles::resolve(ui, root, "bdgNaoLidas", "Badge", &mut problems) },
            actDigitando: ActivityIndicator { id: handles::resolve(ui, root, "actDigitando", "ActivityIndicator", &mut problems) },
            actGravando: ActivityIndicator { id: handles::resolve(ui, root, "actGravando", "ActivityIndicator", &mut problems) },
            lblPrevia: Label { id: handles::resolve(ui, root, "lblPrevia", "Label", &mut problems) },
            lytSoltar: Layout { id: handles::resolve(ui, root, "lytSoltar", "Layout", &mut problems) },
            pnlSoltarAntes: Panel { id: handles::resolve(ui, root, "pnlSoltarAntes", "Panel", &mut problems) },
            pnlLinhaAntes: Panel { id: handles::resolve(ui, root, "pnlLinhaAntes", "Panel", &mut problems) },
            pnlSoltarDepois: Panel { id: handles::resolve(ui, root, "pnlSoltarDepois", "Panel", &mut problems) },
            pnlLinhaDepois: Panel { id: handles::resolve(ui, root, "pnlLinhaDepois", "Panel", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmConversas não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmConversasComponents {
            form: instance.form,
            lytBusca: instance.lytBusca,
            btnNovoGrupo: instance.btnNovoGrupo,
            btnPesquisarTodos: instance.btnPesquisarTodos,
            edtBusca: instance.edtBusca,
            pnlEstadoLista: instance.pnlEstadoLista,
            pmnConversa: instance.pmnConversa,
            mniFixar: instance.mniFixar,
            mniDesafixar: instance.mniDesafixar,
            mniArquivar: instance.mniArquivar,
            mniDesarquivar: instance.mniDesarquivar,
            mniDadosDoGrupo: instance.mniDadosDoGrupo,
            mniNovaJanela: instance.mniNovaJanela,
            lstConversas: instance.lstConversas,
            pnlLinha: instance.pnlLinha,
            pnlAberta: instance.pnlAberta,
            pnlDivisorLinha: instance.pnlDivisorLinha,
            pnlSecao: instance.pnlSecao,
            icoSecaoFechada: instance.icoSecaoFechada,
            icoSecaoAberta: instance.icoSecaoAberta,
            lblSecao: instance.lblSecao,
            pnlSecaoNova: instance.pnlSecaoNova,
            lblNovaConversa: instance.lblNovaConversa,
            pnlTracoNovaConversa: instance.pnlTracoNovaConversa,
            pnlContato: instance.pnlContato,
            lytAvatarContato: instance.lytAvatarContato,
            lblContato: instance.lblContato,
            pnlItem: instance.pnlItem,
            lytAvatar: instance.lytAvatar,
            btnMaisOpcoes: instance.btnMaisOpcoes,
            btnNovaJanela: instance.btnNovaJanela,
            lytTextosItem: instance.lytTextosItem,
            lytLinhaTitulo: instance.lytLinhaTitulo,
            lblHora: instance.lblHora,
            icoFixada: instance.icoFixada,
            pnlArquivada: instance.pnlArquivada,
            lblArquivada: instance.lblArquivada,
            icoGrupo: instance.icoGrupo,
            lblTitulo: instance.lblTitulo,
            lytLinhaPrevia: instance.lytLinhaPrevia,
            bdgNaoLidas: instance.bdgNaoLidas,
            actDigitando: instance.actDigitando,
            actGravando: instance.actGravando,
            lblPrevia: instance.lblPrevia,
            lytSoltar: instance.lytSoltar,
            pnlSoltarAntes: instance.pnlSoltarAntes,
            pnlLinhaAntes: instance.pnlLinhaAntes,
            pnlSoltarDepois: instance.pnlSoltarDepois,
            pnlLinhaDepois: instance.pnlLinhaDepois,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmConversas aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmConversas chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmConversasComponents> {
        ui.form_components(ui.find_path("frmConversas")?)
    }

    /// Cria o frmConversas (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmConversas")
    }

    /// Cria mais um frmConversas dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmConversas`, `frmConversas2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmConversasComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmConversas")?;
        let name = ui.free_name_in(parent, "frmConversas");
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

    /// Os componentes de uma instância do frmConversas (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmConversasComponents> {
        ui.form_components(root)
    }

    /// O frmConversas aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmConversas, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmConversas> {
        ui.form_instance(ui.find_path("frmConversas")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmConversas> {
        let form = ui.find_path("frmConversas")?;
        ui.form_instance_mut(form)
    }

    /// O ActivityIndicator deste form com o nome (`None` se não há um ActivityIndicator com ele).
    pub fn find_activity_indicator(&self, name: &str) -> Option<ActivityIndicator> {
        match name {
            "actDigitando" => Some(self.actDigitando),
            "actGravando" => Some(self.actGravando),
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
            "bdgNaoLidas" => Some(self.bdgNaoLidas),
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
            "btnNovoGrupo" => Some(self.btnNovoGrupo),
            "btnPesquisarTodos" => Some(self.btnPesquisarTodos),
            "btnMaisOpcoes" => Some(self.btnMaisOpcoes),
            "btnNovaJanela" => Some(self.btnNovaJanela),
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
            "edtBusca" => Some(self.edtBusca),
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
            "icoSecaoFechada" => Some(self.icoSecaoFechada),
            "icoSecaoAberta" => Some(self.icoSecaoAberta),
            "icoFixada" => Some(self.icoFixada),
            "icoGrupo" => Some(self.icoGrupo),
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
            "lblSecao" => Some(self.lblSecao),
            "lblNovaConversa" => Some(self.lblNovaConversa),
            "lblContato" => Some(self.lblContato),
            "lblHora" => Some(self.lblHora),
            "lblArquivada" => Some(self.lblArquivada),
            "lblTitulo" => Some(self.lblTitulo),
            "lblPrevia" => Some(self.lblPrevia),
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
            "lytBusca" => Some(self.lytBusca),
            "lytAvatarContato" => Some(self.lytAvatarContato),
            "lytAvatar" => Some(self.lytAvatar),
            "lytTextosItem" => Some(self.lytTextosItem),
            "lytLinhaTitulo" => Some(self.lytLinhaTitulo),
            "lytLinhaPrevia" => Some(self.lytLinhaPrevia),
            "lytSoltar" => Some(self.lytSoltar),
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
            "mniFixar" => Some(self.mniFixar),
            "mniDesafixar" => Some(self.mniDesafixar),
            "mniArquivar" => Some(self.mniArquivar),
            "mniDesarquivar" => Some(self.mniDesarquivar),
            "mniDadosDoGrupo" => Some(self.mniDadosDoGrupo),
            "mniNovaJanela" => Some(self.mniNovaJanela),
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
            "pnlEstadoLista" => Some(self.pnlEstadoLista),
            "pnlLinha" => Some(self.pnlLinha),
            "pnlAberta" => Some(self.pnlAberta),
            "pnlDivisorLinha" => Some(self.pnlDivisorLinha),
            "pnlSecao" => Some(self.pnlSecao),
            "pnlSecaoNova" => Some(self.pnlSecaoNova),
            "pnlTracoNovaConversa" => Some(self.pnlTracoNovaConversa),
            "pnlContato" => Some(self.pnlContato),
            "pnlItem" => Some(self.pnlItem),
            "pnlArquivada" => Some(self.pnlArquivada),
            "pnlSoltarAntes" => Some(self.pnlSoltarAntes),
            "pnlLinhaAntes" => Some(self.pnlLinhaAntes),
            "pnlSoltarDepois" => Some(self.pnlSoltarDepois),
            "pnlLinhaDepois" => Some(self.pnlLinhaDepois),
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
            "pmnConversa" => Some(self.pmnConversa),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstConversas" => Some(self.lstConversas),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

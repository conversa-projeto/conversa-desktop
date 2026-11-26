
/// O form frmAnexos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAnexos {
    pub form: Form,
    pub pnlCabecalhoAnexos: Panel,
    pub lytTituloAnexos: Layout,
    pub lblTituloAnexos: Label,
    pub pnlConversaAnexos: Panel,
    pub btnLimparConversa: Button,
    pub lblConversaAnexos: Label,
    pub lytDirecaoAnexos: Layout,
    pub btnDirecaoTodos: Button,
    pub btnEnviados: Button,
    pub btnRecebidos: Button,
    pub lytTiposAnexos: Layout,
    pub btnTiposTodos: Button,
    pub btnImagens: Button,
    pub btnArquivos: Button,
    pub btnAudios: Button,
    pub btnGravacoes: Button,
    pub pnlDivisorAnexos: Panel,
    pub pnlEstadoAnexos: Panel,
    pub lstAnexos: VirtualList,
    pub pnlLinhaAnexo: Panel,
    pub pnlItemAnexo: Panel,
    pub pnlIconeAnexo: Panel,
    pub imgIconeAnexo: Image,
    pub icnIconeAnexo: Icon,
    pub btnBaixarAnexo: Button,
    pub btnAbrirMensagemAnexo: Button,
    pub lytTextosAnexo: Layout,
    pub lblNomeAnexo: Label,
    pub lblDetalheAnexo: Label,
    pub lblAutorAnexo: Label,
    pub lytGradeAnexo: Layout,
    pub pnlCelulaAnexo1: Panel,
    pub imgCelulaAnexo1: Image,
    pub icnCelulaAnexo1: Icon,
    pub pnlCelulaAnexo2: Panel,
    pub imgCelulaAnexo2: Image,
    pub icnCelulaAnexo2: Icon,
    pub pnlCelulaAnexo3: Panel,
    pub imgCelulaAnexo3: Image,
    pub icnCelulaAnexo3: Icon,
    pub pnlCelulaAnexo4: Panel,
    pub imgCelulaAnexo4: Image,
    pub icnCelulaAnexo4: Icon,
    pub pnlCelulaAnexo5: Panel,
    pub imgCelulaAnexo5: Image,
    pub icnCelulaAnexo5: Icon,
    pub pnlCelulaAnexo6: Panel,
    pub imgCelulaAnexo6: Image,
    pub icnCelulaAnexo6: Icon,
    pub data: super::anexos_anexos::Data,
}

/// Os componentes do frmAnexos sem o estado, para o código fora dos handlers
/// (`FrmAnexos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAnexosComponents {
    pub form: Form,
    pub pnlCabecalhoAnexos: Panel,
    pub lytTituloAnexos: Layout,
    pub lblTituloAnexos: Label,
    pub pnlConversaAnexos: Panel,
    pub btnLimparConversa: Button,
    pub lblConversaAnexos: Label,
    pub lytDirecaoAnexos: Layout,
    pub btnDirecaoTodos: Button,
    pub btnEnviados: Button,
    pub btnRecebidos: Button,
    pub lytTiposAnexos: Layout,
    pub btnTiposTodos: Button,
    pub btnImagens: Button,
    pub btnArquivos: Button,
    pub btnAudios: Button,
    pub btnGravacoes: Button,
    pub pnlDivisorAnexos: Panel,
    pub pnlEstadoAnexos: Panel,
    pub lstAnexos: VirtualList,
    pub pnlLinhaAnexo: Panel,
    pub pnlItemAnexo: Panel,
    pub pnlIconeAnexo: Panel,
    pub imgIconeAnexo: Image,
    pub icnIconeAnexo: Icon,
    pub btnBaixarAnexo: Button,
    pub btnAbrirMensagemAnexo: Button,
    pub lytTextosAnexo: Layout,
    pub lblNomeAnexo: Label,
    pub lblDetalheAnexo: Label,
    pub lblAutorAnexo: Label,
    pub lytGradeAnexo: Layout,
    pub pnlCelulaAnexo1: Panel,
    pub imgCelulaAnexo1: Image,
    pub icnCelulaAnexo1: Icon,
    pub pnlCelulaAnexo2: Panel,
    pub imgCelulaAnexo2: Image,
    pub icnCelulaAnexo2: Icon,
    pub pnlCelulaAnexo3: Panel,
    pub imgCelulaAnexo3: Image,
    pub icnCelulaAnexo3: Icon,
    pub pnlCelulaAnexo4: Panel,
    pub imgCelulaAnexo4: Image,
    pub icnCelulaAnexo4: Icon,
    pub pnlCelulaAnexo5: Panel,
    pub imgCelulaAnexo5: Image,
    pub icnCelulaAnexo5: Icon,
    pub pnlCelulaAnexo6: Panel,
    pub imgCelulaAnexo6: Image,
    pub icnCelulaAnexo6: Icon,
}

/// Uma linha do `lstAnexos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmAnexosLstAnexosRow {
    pub index: usize,
    pub pnlLinhaAnexo: Panel,
    pub pnlItemAnexo: Panel,
    pub pnlIconeAnexo: Panel,
    pub imgIconeAnexo: Image,
    pub icnIconeAnexo: Icon,
    pub btnBaixarAnexo: Button,
    pub btnAbrirMensagemAnexo: Button,
    pub lytTextosAnexo: Layout,
    pub lblNomeAnexo: Label,
    pub lblDetalheAnexo: Label,
    pub lblAutorAnexo: Label,
    pub lytGradeAnexo: Layout,
    pub pnlCelulaAnexo1: Panel,
    pub imgCelulaAnexo1: Image,
    pub icnCelulaAnexo1: Icon,
    pub pnlCelulaAnexo2: Panel,
    pub imgCelulaAnexo2: Image,
    pub icnCelulaAnexo2: Icon,
    pub pnlCelulaAnexo3: Panel,
    pub imgCelulaAnexo3: Image,
    pub icnCelulaAnexo3: Icon,
    pub pnlCelulaAnexo4: Panel,
    pub imgCelulaAnexo4: Image,
    pub icnCelulaAnexo4: Icon,
    pub pnlCelulaAnexo5: Panel,
    pub imgCelulaAnexo5: Image,
    pub icnCelulaAnexo5: Icon,
    pub pnlCelulaAnexo6: Panel,
    pub imgCelulaAnexo6: Image,
    pub icnCelulaAnexo6: Icon,
}

impl FrmAnexosComponents {
    /// A linha do item `index` do `lstAnexos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAnexos_row(&self, ui: &Ui, index: usize) -> Option<FrmAnexosLstAnexosRow> {
        Some(FrmAnexosLstAnexosRow {
            index,
            pnlLinhaAnexo: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlLinhaAnexo.id)? },
            pnlItemAnexo: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlItemAnexo.id)? },
            pnlIconeAnexo: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlIconeAnexo.id)? },
            imgIconeAnexo: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgIconeAnexo.id)? },
            icnIconeAnexo: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnIconeAnexo.id)? },
            btnBaixarAnexo: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.btnBaixarAnexo.id)? },
            btnAbrirMensagemAnexo: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.btnAbrirMensagemAnexo.id)? },
            lytTextosAnexo: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lytTextosAnexo.id)? },
            lblNomeAnexo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lblNomeAnexo.id)? },
            lblDetalheAnexo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lblDetalheAnexo.id)? },
            lblAutorAnexo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lblAutorAnexo.id)? },
            lytGradeAnexo: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lytGradeAnexo.id)? },
            pnlCelulaAnexo1: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo1.id)? },
            imgCelulaAnexo1: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo1.id)? },
            icnCelulaAnexo1: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo1.id)? },
            pnlCelulaAnexo2: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo2.id)? },
            imgCelulaAnexo2: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo2.id)? },
            icnCelulaAnexo2: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo2.id)? },
            pnlCelulaAnexo3: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo3.id)? },
            imgCelulaAnexo3: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo3.id)? },
            icnCelulaAnexo3: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo3.id)? },
            pnlCelulaAnexo4: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo4.id)? },
            imgCelulaAnexo4: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo4.id)? },
            icnCelulaAnexo4: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo4.id)? },
            pnlCelulaAnexo5: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo5.id)? },
            imgCelulaAnexo5: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo5.id)? },
            icnCelulaAnexo5: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo5.id)? },
            pnlCelulaAnexo6: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo6.id)? },
            imgCelulaAnexo6: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo6.id)? },
            icnCelulaAnexo6: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo6.id)? },
        })
    }

    /// A linha do `lstAnexos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAnexos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAnexosLstAnexosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAnexos.id, component)?;
        self.lstAnexos_row(ui, index)
    }

}

impl std::ops::Deref for FrmAnexos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAnexos {
    /// A linha do item `index` do `lstAnexos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAnexos_row(&self, ui: &Ui, index: usize) -> Option<FrmAnexosLstAnexosRow> {
        Some(FrmAnexosLstAnexosRow {
            index,
            pnlLinhaAnexo: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlLinhaAnexo.id)? },
            pnlItemAnexo: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlItemAnexo.id)? },
            pnlIconeAnexo: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlIconeAnexo.id)? },
            imgIconeAnexo: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgIconeAnexo.id)? },
            icnIconeAnexo: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnIconeAnexo.id)? },
            btnBaixarAnexo: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.btnBaixarAnexo.id)? },
            btnAbrirMensagemAnexo: Button { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.btnAbrirMensagemAnexo.id)? },
            lytTextosAnexo: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lytTextosAnexo.id)? },
            lblNomeAnexo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lblNomeAnexo.id)? },
            lblDetalheAnexo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lblDetalheAnexo.id)? },
            lblAutorAnexo: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lblAutorAnexo.id)? },
            lytGradeAnexo: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.lytGradeAnexo.id)? },
            pnlCelulaAnexo1: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo1.id)? },
            imgCelulaAnexo1: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo1.id)? },
            icnCelulaAnexo1: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo1.id)? },
            pnlCelulaAnexo2: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo2.id)? },
            imgCelulaAnexo2: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo2.id)? },
            icnCelulaAnexo2: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo2.id)? },
            pnlCelulaAnexo3: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo3.id)? },
            imgCelulaAnexo3: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo3.id)? },
            icnCelulaAnexo3: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo3.id)? },
            pnlCelulaAnexo4: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo4.id)? },
            imgCelulaAnexo4: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo4.id)? },
            icnCelulaAnexo4: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo4.id)? },
            pnlCelulaAnexo5: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo5.id)? },
            imgCelulaAnexo5: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo5.id)? },
            icnCelulaAnexo5: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo5.id)? },
            pnlCelulaAnexo6: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.pnlCelulaAnexo6.id)? },
            imgCelulaAnexo6: Image { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.imgCelulaAnexo6.id)? },
            icnCelulaAnexo6: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAnexos.id, index, self.icnCelulaAnexo6.id)? },
        })
    }

    /// A linha do `lstAnexos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAnexos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAnexosLstAnexosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAnexos.id, component)?;
        self.lstAnexos_row(ui, index)
    }

    /// Monta a instância de um frmAnexos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCabecalhoAnexos: Panel { id: handles::resolve(ui, root, "pnlCabecalhoAnexos", "Panel", &mut problems) },
            lytTituloAnexos: Layout { id: handles::resolve(ui, root, "lytTituloAnexos", "Layout", &mut problems) },
            lblTituloAnexos: Label { id: handles::resolve(ui, root, "lblTituloAnexos", "Label", &mut problems) },
            pnlConversaAnexos: Panel { id: handles::resolve(ui, root, "pnlConversaAnexos", "Panel", &mut problems) },
            btnLimparConversa: Button { id: handles::resolve(ui, root, "btnLimparConversa", "Button", &mut problems) },
            lblConversaAnexos: Label { id: handles::resolve(ui, root, "lblConversaAnexos", "Label", &mut problems) },
            lytDirecaoAnexos: Layout { id: handles::resolve(ui, root, "lytDirecaoAnexos", "Layout", &mut problems) },
            btnDirecaoTodos: Button { id: handles::resolve(ui, root, "btnDirecaoTodos", "Button", &mut problems) },
            btnEnviados: Button { id: handles::resolve(ui, root, "btnEnviados", "Button", &mut problems) },
            btnRecebidos: Button { id: handles::resolve(ui, root, "btnRecebidos", "Button", &mut problems) },
            lytTiposAnexos: Layout { id: handles::resolve(ui, root, "lytTiposAnexos", "Layout", &mut problems) },
            btnTiposTodos: Button { id: handles::resolve(ui, root, "btnTiposTodos", "Button", &mut problems) },
            btnImagens: Button { id: handles::resolve(ui, root, "btnImagens", "Button", &mut problems) },
            btnArquivos: Button { id: handles::resolve(ui, root, "btnArquivos", "Button", &mut problems) },
            btnAudios: Button { id: handles::resolve(ui, root, "btnAudios", "Button", &mut problems) },
            btnGravacoes: Button { id: handles::resolve(ui, root, "btnGravacoes", "Button", &mut problems) },
            pnlDivisorAnexos: Panel { id: handles::resolve(ui, root, "pnlDivisorAnexos", "Panel", &mut problems) },
            pnlEstadoAnexos: Panel { id: handles::resolve(ui, root, "pnlEstadoAnexos", "Panel", &mut problems) },
            lstAnexos: VirtualList { id: handles::resolve(ui, root, "lstAnexos", "VirtualList", &mut problems) },
            pnlLinhaAnexo: Panel { id: handles::resolve(ui, root, "pnlLinhaAnexo", "Panel", &mut problems) },
            pnlItemAnexo: Panel { id: handles::resolve(ui, root, "pnlItemAnexo", "Panel", &mut problems) },
            pnlIconeAnexo: Panel { id: handles::resolve(ui, root, "pnlIconeAnexo", "Panel", &mut problems) },
            imgIconeAnexo: Image { id: handles::resolve(ui, root, "imgIconeAnexo", "Image", &mut problems) },
            icnIconeAnexo: Icon { id: handles::resolve(ui, root, "icnIconeAnexo", "Icon", &mut problems) },
            btnBaixarAnexo: Button { id: handles::resolve(ui, root, "btnBaixarAnexo", "Button", &mut problems) },
            btnAbrirMensagemAnexo: Button { id: handles::resolve(ui, root, "btnAbrirMensagemAnexo", "Button", &mut problems) },
            lytTextosAnexo: Layout { id: handles::resolve(ui, root, "lytTextosAnexo", "Layout", &mut problems) },
            lblNomeAnexo: Label { id: handles::resolve(ui, root, "lblNomeAnexo", "Label", &mut problems) },
            lblDetalheAnexo: Label { id: handles::resolve(ui, root, "lblDetalheAnexo", "Label", &mut problems) },
            lblAutorAnexo: Label { id: handles::resolve(ui, root, "lblAutorAnexo", "Label", &mut problems) },
            lytGradeAnexo: Layout { id: handles::resolve(ui, root, "lytGradeAnexo", "Layout", &mut problems) },
            pnlCelulaAnexo1: Panel { id: handles::resolve(ui, root, "pnlCelulaAnexo1", "Panel", &mut problems) },
            imgCelulaAnexo1: Image { id: handles::resolve(ui, root, "imgCelulaAnexo1", "Image", &mut problems) },
            icnCelulaAnexo1: Icon { id: handles::resolve(ui, root, "icnCelulaAnexo1", "Icon", &mut problems) },
            pnlCelulaAnexo2: Panel { id: handles::resolve(ui, root, "pnlCelulaAnexo2", "Panel", &mut problems) },
            imgCelulaAnexo2: Image { id: handles::resolve(ui, root, "imgCelulaAnexo2", "Image", &mut problems) },
            icnCelulaAnexo2: Icon { id: handles::resolve(ui, root, "icnCelulaAnexo2", "Icon", &mut problems) },
            pnlCelulaAnexo3: Panel { id: handles::resolve(ui, root, "pnlCelulaAnexo3", "Panel", &mut problems) },
            imgCelulaAnexo3: Image { id: handles::resolve(ui, root, "imgCelulaAnexo3", "Image", &mut problems) },
            icnCelulaAnexo3: Icon { id: handles::resolve(ui, root, "icnCelulaAnexo3", "Icon", &mut problems) },
            pnlCelulaAnexo4: Panel { id: handles::resolve(ui, root, "pnlCelulaAnexo4", "Panel", &mut problems) },
            imgCelulaAnexo4: Image { id: handles::resolve(ui, root, "imgCelulaAnexo4", "Image", &mut problems) },
            icnCelulaAnexo4: Icon { id: handles::resolve(ui, root, "icnCelulaAnexo4", "Icon", &mut problems) },
            pnlCelulaAnexo5: Panel { id: handles::resolve(ui, root, "pnlCelulaAnexo5", "Panel", &mut problems) },
            imgCelulaAnexo5: Image { id: handles::resolve(ui, root, "imgCelulaAnexo5", "Image", &mut problems) },
            icnCelulaAnexo5: Icon { id: handles::resolve(ui, root, "icnCelulaAnexo5", "Icon", &mut problems) },
            pnlCelulaAnexo6: Panel { id: handles::resolve(ui, root, "pnlCelulaAnexo6", "Panel", &mut problems) },
            imgCelulaAnexo6: Image { id: handles::resolve(ui, root, "imgCelulaAnexo6", "Image", &mut problems) },
            icnCelulaAnexo6: Icon { id: handles::resolve(ui, root, "icnCelulaAnexo6", "Icon", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAnexos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAnexosComponents {
            form: instance.form,
            pnlCabecalhoAnexos: instance.pnlCabecalhoAnexos,
            lytTituloAnexos: instance.lytTituloAnexos,
            lblTituloAnexos: instance.lblTituloAnexos,
            pnlConversaAnexos: instance.pnlConversaAnexos,
            btnLimparConversa: instance.btnLimparConversa,
            lblConversaAnexos: instance.lblConversaAnexos,
            lytDirecaoAnexos: instance.lytDirecaoAnexos,
            btnDirecaoTodos: instance.btnDirecaoTodos,
            btnEnviados: instance.btnEnviados,
            btnRecebidos: instance.btnRecebidos,
            lytTiposAnexos: instance.lytTiposAnexos,
            btnTiposTodos: instance.btnTiposTodos,
            btnImagens: instance.btnImagens,
            btnArquivos: instance.btnArquivos,
            btnAudios: instance.btnAudios,
            btnGravacoes: instance.btnGravacoes,
            pnlDivisorAnexos: instance.pnlDivisorAnexos,
            pnlEstadoAnexos: instance.pnlEstadoAnexos,
            lstAnexos: instance.lstAnexos,
            pnlLinhaAnexo: instance.pnlLinhaAnexo,
            pnlItemAnexo: instance.pnlItemAnexo,
            pnlIconeAnexo: instance.pnlIconeAnexo,
            imgIconeAnexo: instance.imgIconeAnexo,
            icnIconeAnexo: instance.icnIconeAnexo,
            btnBaixarAnexo: instance.btnBaixarAnexo,
            btnAbrirMensagemAnexo: instance.btnAbrirMensagemAnexo,
            lytTextosAnexo: instance.lytTextosAnexo,
            lblNomeAnexo: instance.lblNomeAnexo,
            lblDetalheAnexo: instance.lblDetalheAnexo,
            lblAutorAnexo: instance.lblAutorAnexo,
            lytGradeAnexo: instance.lytGradeAnexo,
            pnlCelulaAnexo1: instance.pnlCelulaAnexo1,
            imgCelulaAnexo1: instance.imgCelulaAnexo1,
            icnCelulaAnexo1: instance.icnCelulaAnexo1,
            pnlCelulaAnexo2: instance.pnlCelulaAnexo2,
            imgCelulaAnexo2: instance.imgCelulaAnexo2,
            icnCelulaAnexo2: instance.icnCelulaAnexo2,
            pnlCelulaAnexo3: instance.pnlCelulaAnexo3,
            imgCelulaAnexo3: instance.imgCelulaAnexo3,
            icnCelulaAnexo3: instance.icnCelulaAnexo3,
            pnlCelulaAnexo4: instance.pnlCelulaAnexo4,
            imgCelulaAnexo4: instance.imgCelulaAnexo4,
            icnCelulaAnexo4: instance.icnCelulaAnexo4,
            pnlCelulaAnexo5: instance.pnlCelulaAnexo5,
            imgCelulaAnexo5: instance.imgCelulaAnexo5,
            icnCelulaAnexo5: instance.icnCelulaAnexo5,
            pnlCelulaAnexo6: instance.pnlCelulaAnexo6,
            imgCelulaAnexo6: instance.imgCelulaAnexo6,
            icnCelulaAnexo6: instance.icnCelulaAnexo6,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAnexos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAnexos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAnexosComponents> {
        ui.form_components(ui.find_path("frmAnexos")?)
    }

    /// Cria o frmAnexos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAnexos")
    }

    /// Cria mais um frmAnexos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAnexos`, `frmAnexos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAnexosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAnexos")?;
        let name = ui.free_name_in(parent, "frmAnexos");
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

    /// Os componentes de uma instância do frmAnexos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAnexosComponents> {
        ui.form_components(root)
    }

    /// O frmAnexos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAnexos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAnexos> {
        ui.form_instance(ui.find_path("frmAnexos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAnexos> {
        let form = ui.find_path("frmAnexos")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnLimparConversa" => Some(self.btnLimparConversa),
            "btnDirecaoTodos" => Some(self.btnDirecaoTodos),
            "btnEnviados" => Some(self.btnEnviados),
            "btnRecebidos" => Some(self.btnRecebidos),
            "btnTiposTodos" => Some(self.btnTiposTodos),
            "btnImagens" => Some(self.btnImagens),
            "btnArquivos" => Some(self.btnArquivos),
            "btnAudios" => Some(self.btnAudios),
            "btnGravacoes" => Some(self.btnGravacoes),
            "btnBaixarAnexo" => Some(self.btnBaixarAnexo),
            "btnAbrirMensagemAnexo" => Some(self.btnAbrirMensagemAnexo),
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
            "icnIconeAnexo" => Some(self.icnIconeAnexo),
            "icnCelulaAnexo1" => Some(self.icnCelulaAnexo1),
            "icnCelulaAnexo2" => Some(self.icnCelulaAnexo2),
            "icnCelulaAnexo3" => Some(self.icnCelulaAnexo3),
            "icnCelulaAnexo4" => Some(self.icnCelulaAnexo4),
            "icnCelulaAnexo5" => Some(self.icnCelulaAnexo5),
            "icnCelulaAnexo6" => Some(self.icnCelulaAnexo6),
            _ => None,
        }
    }

    /// O Icon que disparou o evento (`None` se o `sender` não é um Icon deste form).
    pub fn sender_as_icon(&self, ui: &Ui, sender: ComponentId) -> Option<Icon> {
        self.find_icon(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgIconeAnexo" => Some(self.imgIconeAnexo),
            "imgCelulaAnexo1" => Some(self.imgCelulaAnexo1),
            "imgCelulaAnexo2" => Some(self.imgCelulaAnexo2),
            "imgCelulaAnexo3" => Some(self.imgCelulaAnexo3),
            "imgCelulaAnexo4" => Some(self.imgCelulaAnexo4),
            "imgCelulaAnexo5" => Some(self.imgCelulaAnexo5),
            "imgCelulaAnexo6" => Some(self.imgCelulaAnexo6),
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
            "lblTituloAnexos" => Some(self.lblTituloAnexos),
            "lblConversaAnexos" => Some(self.lblConversaAnexos),
            "lblNomeAnexo" => Some(self.lblNomeAnexo),
            "lblDetalheAnexo" => Some(self.lblDetalheAnexo),
            "lblAutorAnexo" => Some(self.lblAutorAnexo),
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
            "lytTituloAnexos" => Some(self.lytTituloAnexos),
            "lytDirecaoAnexos" => Some(self.lytDirecaoAnexos),
            "lytTiposAnexos" => Some(self.lytTiposAnexos),
            "lytTextosAnexo" => Some(self.lytTextosAnexo),
            "lytGradeAnexo" => Some(self.lytGradeAnexo),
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
            "pnlCabecalhoAnexos" => Some(self.pnlCabecalhoAnexos),
            "pnlConversaAnexos" => Some(self.pnlConversaAnexos),
            "pnlDivisorAnexos" => Some(self.pnlDivisorAnexos),
            "pnlEstadoAnexos" => Some(self.pnlEstadoAnexos),
            "pnlLinhaAnexo" => Some(self.pnlLinhaAnexo),
            "pnlItemAnexo" => Some(self.pnlItemAnexo),
            "pnlIconeAnexo" => Some(self.pnlIconeAnexo),
            "pnlCelulaAnexo1" => Some(self.pnlCelulaAnexo1),
            "pnlCelulaAnexo2" => Some(self.pnlCelulaAnexo2),
            "pnlCelulaAnexo3" => Some(self.pnlCelulaAnexo3),
            "pnlCelulaAnexo4" => Some(self.pnlCelulaAnexo4),
            "pnlCelulaAnexo5" => Some(self.pnlCelulaAnexo5),
            "pnlCelulaAnexo6" => Some(self.pnlCelulaAnexo6),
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
            "lstAnexos" => Some(self.lstAnexos),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

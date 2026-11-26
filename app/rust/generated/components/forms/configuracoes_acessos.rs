
/// O form frmAcessos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAcessos {
    pub form: Form,
    pub lblExplicacaoUsuarios: Label,
    pub pnlAvisoAcessos: Panel,
    pub lblAvisoAcessos: Label,
    pub lytAcoesUsuarios: Layout,
    pub btnNovoUsuario: Button,
    pub btnAtualizarUsuarios: Button,
    pub pnlNovoUsuario: Panel,
    pub lblTituloNovoUsuario: Label,
    pub swtBotNovo: Switch,
    pub lblTextoBotNovo: Label,
    pub lblSemIaNovo: Label,
    pub lblNomeNovo: Label,
    pub edtNomeNovo: Edit,
    pub lytInstrucoesNovo: Layout,
    pub lblInstrucoesNovo: Label,
    pub memInstrucoesNovo: Memo,
    pub lytContaNovo: Layout,
    pub lytLoginNovo: Layout,
    pub lblLoginNovo: Label,
    pub edtLoginNovo: Edit,
    pub lytSenhaNovo: Layout,
    pub lblSenhaNovo: Label,
    pub edtSenhaNovo: Edit,
    pub lytEmailNovo: Layout,
    pub lblEmailNovo: Label,
    pub edtEmailNovo: Edit,
    pub lblTextoSenhaNovo: Label,
    pub lblAcessosNovo: Label,
    pub lytBotoesNovo: Layout,
    pub btnCriarUsuario: Button,
    pub btnCancelarNovo: Button,
    pub lytEspacoNovoUsuario: Layout,
    pub lblCarregandoAcessos: Label,
    pub lytTopoAcessos: Layout,
    pub pnlModoAberto: Panel,
    pub lblModoAberto: Label,
    pub lblPropriasAcessos: Label,
    pub edtBuscaAcessos: Edit,
    pub lytEspacoAcessos: Layout,
    pub lblNinguemAcessos: Label,
    pub pnlRamal: Panel,
    pub lblTituloRamal: Label,
    pub lblCarregandoRamal: Label,
    pub lytBotoesRamal: Layout,
    pub btnSalvarRamal: Button,
    pub btnExcluirRamal: Button,
    pub pnlAvisoRamal: Panel,
    pub lblAvisoRamal: Label,
    pub scrRamal: ScrollBox,
    pub lytCamposRamal: Layout,
    pub lytRamalESenha: Layout,
    pub lytSenhaRamal: Layout,
    pub lblSenhaRamal: Label,
    pub edtSenhaRamal: Edit,
    pub lytRamal: Layout,
    pub lblRamal: Label,
    pub edtRamal: Edit,
    pub lytDominioEWs: Layout,
    pub lytWsRamal: Layout,
    pub lblWsRamal: Label,
    pub edtWsRamal: Edit,
    pub lytDominioRamal: Layout,
    pub lblDominioRamal: Label,
    pub edtDominioRamal: Edit,
    pub lytAutenticacaoEExibicao: Layout,
    pub lytExibicaoRamal: Layout,
    pub lblExibicaoRamal: Label,
    pub edtExibicaoRamal: Edit,
    pub lytAutenticacaoRamal: Layout,
    pub lblAutenticacaoRamal: Label,
    pub edtAutenticacaoRamal: Edit,
    pub lblTituloTurn: Label,
    pub lytTurnRamal: Layout,
    pub lytSenhaTurn: Layout,
    pub lblSenhaTurn: Label,
    pub edtSenhaTurn: Edit,
    pub lytUsuarioTurn: Layout,
    pub lblUsuarioTurn: Label,
    pub edtUsuarioTurn: Edit,
    pub lytServidorTurn: Layout,
    pub lblServidorTurn: Label,
    pub edtServidorTurn: Edit,
    pub swtRamalAtivo: Switch,
    pub lstAcessos: VirtualList,
    pub pnlLinhaAcessos: Panel,
    pub pnlDivisorAcessos: Panel,
    pub pnlPessoaAcessos: Panel,
    pub icoAbrirPessoa: Icon,
    pub lblTotalAcessos: Label,
    pub lblDesdeAcessos: Label,
    pub lblEspacoAcessos: Label,
    pub bdgAdministracao: Badge,
    pub lytTextosPessoaAcessos: Layout,
    pub lytNomePessoaAcessos: Layout,
    pub lblNomeAcessos: Label,
    pub bdgBotAcessos: Badge,
    pub lblLoginAcessos: Label,
    pub lblGrupoAcessos: Label,
    pub lytPermissoesAcessos: Layout,
    pub chkPermissaoEsquerda: CheckBox,
    pub chkPermissaoDireita: CheckBox,
    pub data: super::configuracoes_acessos::Data,
}

/// Os componentes do frmAcessos sem o estado, para o código fora dos handlers
/// (`FrmAcessos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAcessosComponents {
    pub form: Form,
    pub lblExplicacaoUsuarios: Label,
    pub pnlAvisoAcessos: Panel,
    pub lblAvisoAcessos: Label,
    pub lytAcoesUsuarios: Layout,
    pub btnNovoUsuario: Button,
    pub btnAtualizarUsuarios: Button,
    pub pnlNovoUsuario: Panel,
    pub lblTituloNovoUsuario: Label,
    pub swtBotNovo: Switch,
    pub lblTextoBotNovo: Label,
    pub lblSemIaNovo: Label,
    pub lblNomeNovo: Label,
    pub edtNomeNovo: Edit,
    pub lytInstrucoesNovo: Layout,
    pub lblInstrucoesNovo: Label,
    pub memInstrucoesNovo: Memo,
    pub lytContaNovo: Layout,
    pub lytLoginNovo: Layout,
    pub lblLoginNovo: Label,
    pub edtLoginNovo: Edit,
    pub lytSenhaNovo: Layout,
    pub lblSenhaNovo: Label,
    pub edtSenhaNovo: Edit,
    pub lytEmailNovo: Layout,
    pub lblEmailNovo: Label,
    pub edtEmailNovo: Edit,
    pub lblTextoSenhaNovo: Label,
    pub lblAcessosNovo: Label,
    pub lytBotoesNovo: Layout,
    pub btnCriarUsuario: Button,
    pub btnCancelarNovo: Button,
    pub lytEspacoNovoUsuario: Layout,
    pub lblCarregandoAcessos: Label,
    pub lytTopoAcessos: Layout,
    pub pnlModoAberto: Panel,
    pub lblModoAberto: Label,
    pub lblPropriasAcessos: Label,
    pub edtBuscaAcessos: Edit,
    pub lytEspacoAcessos: Layout,
    pub lblNinguemAcessos: Label,
    pub pnlRamal: Panel,
    pub lblTituloRamal: Label,
    pub lblCarregandoRamal: Label,
    pub lytBotoesRamal: Layout,
    pub btnSalvarRamal: Button,
    pub btnExcluirRamal: Button,
    pub pnlAvisoRamal: Panel,
    pub lblAvisoRamal: Label,
    pub scrRamal: ScrollBox,
    pub lytCamposRamal: Layout,
    pub lytRamalESenha: Layout,
    pub lytSenhaRamal: Layout,
    pub lblSenhaRamal: Label,
    pub edtSenhaRamal: Edit,
    pub lytRamal: Layout,
    pub lblRamal: Label,
    pub edtRamal: Edit,
    pub lytDominioEWs: Layout,
    pub lytWsRamal: Layout,
    pub lblWsRamal: Label,
    pub edtWsRamal: Edit,
    pub lytDominioRamal: Layout,
    pub lblDominioRamal: Label,
    pub edtDominioRamal: Edit,
    pub lytAutenticacaoEExibicao: Layout,
    pub lytExibicaoRamal: Layout,
    pub lblExibicaoRamal: Label,
    pub edtExibicaoRamal: Edit,
    pub lytAutenticacaoRamal: Layout,
    pub lblAutenticacaoRamal: Label,
    pub edtAutenticacaoRamal: Edit,
    pub lblTituloTurn: Label,
    pub lytTurnRamal: Layout,
    pub lytSenhaTurn: Layout,
    pub lblSenhaTurn: Label,
    pub edtSenhaTurn: Edit,
    pub lytUsuarioTurn: Layout,
    pub lblUsuarioTurn: Label,
    pub edtUsuarioTurn: Edit,
    pub lytServidorTurn: Layout,
    pub lblServidorTurn: Label,
    pub edtServidorTurn: Edit,
    pub swtRamalAtivo: Switch,
    pub lstAcessos: VirtualList,
    pub pnlLinhaAcessos: Panel,
    pub pnlDivisorAcessos: Panel,
    pub pnlPessoaAcessos: Panel,
    pub icoAbrirPessoa: Icon,
    pub lblTotalAcessos: Label,
    pub lblDesdeAcessos: Label,
    pub lblEspacoAcessos: Label,
    pub bdgAdministracao: Badge,
    pub lytTextosPessoaAcessos: Layout,
    pub lytNomePessoaAcessos: Layout,
    pub lblNomeAcessos: Label,
    pub bdgBotAcessos: Badge,
    pub lblLoginAcessos: Label,
    pub lblGrupoAcessos: Label,
    pub lytPermissoesAcessos: Layout,
    pub chkPermissaoEsquerda: CheckBox,
    pub chkPermissaoDireita: CheckBox,
}

/// Uma linha do `lstAcessos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmAcessosLstAcessosRow {
    pub index: usize,
    pub pnlLinhaAcessos: Panel,
    pub pnlDivisorAcessos: Panel,
    pub pnlPessoaAcessos: Panel,
    pub icoAbrirPessoa: Icon,
    pub lblTotalAcessos: Label,
    pub lblDesdeAcessos: Label,
    pub lblEspacoAcessos: Label,
    pub bdgAdministracao: Badge,
    pub lytTextosPessoaAcessos: Layout,
    pub lytNomePessoaAcessos: Layout,
    pub lblNomeAcessos: Label,
    pub bdgBotAcessos: Badge,
    pub lblLoginAcessos: Label,
    pub lblGrupoAcessos: Label,
    pub lytPermissoesAcessos: Layout,
    pub chkPermissaoEsquerda: CheckBox,
    pub chkPermissaoDireita: CheckBox,
}

impl FrmAcessosComponents {
    /// A linha do item `index` do `lstAcessos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAcessos_row(&self, ui: &Ui, index: usize) -> Option<FrmAcessosLstAcessosRow> {
        Some(FrmAcessosLstAcessosRow {
            index,
            pnlLinhaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlLinhaAcessos.id)? },
            pnlDivisorAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlDivisorAcessos.id)? },
            pnlPessoaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlPessoaAcessos.id)? },
            icoAbrirPessoa: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.icoAbrirPessoa.id)? },
            lblTotalAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblTotalAcessos.id)? },
            lblDesdeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblDesdeAcessos.id)? },
            lblEspacoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblEspacoAcessos.id)? },
            bdgAdministracao: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgAdministracao.id)? },
            lytTextosPessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytTextosPessoaAcessos.id)? },
            lytNomePessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytNomePessoaAcessos.id)? },
            lblNomeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblNomeAcessos.id)? },
            bdgBotAcessos: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgBotAcessos.id)? },
            lblLoginAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblLoginAcessos.id)? },
            lblGrupoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblGrupoAcessos.id)? },
            lytPermissoesAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytPermissoesAcessos.id)? },
            chkPermissaoEsquerda: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoEsquerda.id)? },
            chkPermissaoDireita: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoDireita.id)? },
        })
    }

    /// A linha do `lstAcessos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAcessos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAcessosLstAcessosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAcessos.id, component)?;
        self.lstAcessos_row(ui, index)
    }

}

impl std::ops::Deref for FrmAcessos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAcessos {
    /// A linha do item `index` do `lstAcessos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn lstAcessos_row(&self, ui: &Ui, index: usize) -> Option<FrmAcessosLstAcessosRow> {
        Some(FrmAcessosLstAcessosRow {
            index,
            pnlLinhaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlLinhaAcessos.id)? },
            pnlDivisorAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlDivisorAcessos.id)? },
            pnlPessoaAcessos: Panel { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.pnlPessoaAcessos.id)? },
            icoAbrirPessoa: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.icoAbrirPessoa.id)? },
            lblTotalAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblTotalAcessos.id)? },
            lblDesdeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblDesdeAcessos.id)? },
            lblEspacoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblEspacoAcessos.id)? },
            bdgAdministracao: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgAdministracao.id)? },
            lytTextosPessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytTextosPessoaAcessos.id)? },
            lytNomePessoaAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytNomePessoaAcessos.id)? },
            lblNomeAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblNomeAcessos.id)? },
            bdgBotAcessos: Badge { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.bdgBotAcessos.id)? },
            lblLoginAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblLoginAcessos.id)? },
            lblGrupoAcessos: Label { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lblGrupoAcessos.id)? },
            lytPermissoesAcessos: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.lytPermissoesAcessos.id)? },
            chkPermissaoEsquerda: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoEsquerda.id)? },
            chkPermissaoDireita: CheckBox { id: aylis::prelude::VirtualList::part(ui, self.lstAcessos.id, index, self.chkPermissaoDireita.id)? },
        })
    }

    /// A linha do `lstAcessos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstAcessos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmAcessosLstAcessosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstAcessos.id, component)?;
        self.lstAcessos_row(ui, index)
    }

    /// Monta a instância de um frmAcessos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblExplicacaoUsuarios: Label { id: handles::resolve(ui, root, "lblExplicacaoUsuarios", "Label", &mut problems) },
            pnlAvisoAcessos: Panel { id: handles::resolve(ui, root, "pnlAvisoAcessos", "Panel", &mut problems) },
            lblAvisoAcessos: Label { id: handles::resolve(ui, root, "lblAvisoAcessos", "Label", &mut problems) },
            lytAcoesUsuarios: Layout { id: handles::resolve(ui, root, "lytAcoesUsuarios", "Layout", &mut problems) },
            btnNovoUsuario: Button { id: handles::resolve(ui, root, "btnNovoUsuario", "Button", &mut problems) },
            btnAtualizarUsuarios: Button { id: handles::resolve(ui, root, "btnAtualizarUsuarios", "Button", &mut problems) },
            pnlNovoUsuario: Panel { id: handles::resolve(ui, root, "pnlNovoUsuario", "Panel", &mut problems) },
            lblTituloNovoUsuario: Label { id: handles::resolve(ui, root, "lblTituloNovoUsuario", "Label", &mut problems) },
            swtBotNovo: Switch { id: handles::resolve(ui, root, "swtBotNovo", "Switch", &mut problems) },
            lblTextoBotNovo: Label { id: handles::resolve(ui, root, "lblTextoBotNovo", "Label", &mut problems) },
            lblSemIaNovo: Label { id: handles::resolve(ui, root, "lblSemIaNovo", "Label", &mut problems) },
            lblNomeNovo: Label { id: handles::resolve(ui, root, "lblNomeNovo", "Label", &mut problems) },
            edtNomeNovo: Edit { id: handles::resolve(ui, root, "edtNomeNovo", "Edit", &mut problems) },
            lytInstrucoesNovo: Layout { id: handles::resolve(ui, root, "lytInstrucoesNovo", "Layout", &mut problems) },
            lblInstrucoesNovo: Label { id: handles::resolve(ui, root, "lblInstrucoesNovo", "Label", &mut problems) },
            memInstrucoesNovo: Memo { id: handles::resolve(ui, root, "memInstrucoesNovo", "Memo", &mut problems) },
            lytContaNovo: Layout { id: handles::resolve(ui, root, "lytContaNovo", "Layout", &mut problems) },
            lytLoginNovo: Layout { id: handles::resolve(ui, root, "lytLoginNovo", "Layout", &mut problems) },
            lblLoginNovo: Label { id: handles::resolve(ui, root, "lblLoginNovo", "Label", &mut problems) },
            edtLoginNovo: Edit { id: handles::resolve(ui, root, "edtLoginNovo", "Edit", &mut problems) },
            lytSenhaNovo: Layout { id: handles::resolve(ui, root, "lytSenhaNovo", "Layout", &mut problems) },
            lblSenhaNovo: Label { id: handles::resolve(ui, root, "lblSenhaNovo", "Label", &mut problems) },
            edtSenhaNovo: Edit { id: handles::resolve(ui, root, "edtSenhaNovo", "Edit", &mut problems) },
            lytEmailNovo: Layout { id: handles::resolve(ui, root, "lytEmailNovo", "Layout", &mut problems) },
            lblEmailNovo: Label { id: handles::resolve(ui, root, "lblEmailNovo", "Label", &mut problems) },
            edtEmailNovo: Edit { id: handles::resolve(ui, root, "edtEmailNovo", "Edit", &mut problems) },
            lblTextoSenhaNovo: Label { id: handles::resolve(ui, root, "lblTextoSenhaNovo", "Label", &mut problems) },
            lblAcessosNovo: Label { id: handles::resolve(ui, root, "lblAcessosNovo", "Label", &mut problems) },
            lytBotoesNovo: Layout { id: handles::resolve(ui, root, "lytBotoesNovo", "Layout", &mut problems) },
            btnCriarUsuario: Button { id: handles::resolve(ui, root, "btnCriarUsuario", "Button", &mut problems) },
            btnCancelarNovo: Button { id: handles::resolve(ui, root, "btnCancelarNovo", "Button", &mut problems) },
            lytEspacoNovoUsuario: Layout { id: handles::resolve(ui, root, "lytEspacoNovoUsuario", "Layout", &mut problems) },
            lblCarregandoAcessos: Label { id: handles::resolve(ui, root, "lblCarregandoAcessos", "Label", &mut problems) },
            lytTopoAcessos: Layout { id: handles::resolve(ui, root, "lytTopoAcessos", "Layout", &mut problems) },
            pnlModoAberto: Panel { id: handles::resolve(ui, root, "pnlModoAberto", "Panel", &mut problems) },
            lblModoAberto: Label { id: handles::resolve(ui, root, "lblModoAberto", "Label", &mut problems) },
            lblPropriasAcessos: Label { id: handles::resolve(ui, root, "lblPropriasAcessos", "Label", &mut problems) },
            edtBuscaAcessos: Edit { id: handles::resolve(ui, root, "edtBuscaAcessos", "Edit", &mut problems) },
            lytEspacoAcessos: Layout { id: handles::resolve(ui, root, "lytEspacoAcessos", "Layout", &mut problems) },
            lblNinguemAcessos: Label { id: handles::resolve(ui, root, "lblNinguemAcessos", "Label", &mut problems) },
            pnlRamal: Panel { id: handles::resolve(ui, root, "pnlRamal", "Panel", &mut problems) },
            lblTituloRamal: Label { id: handles::resolve(ui, root, "lblTituloRamal", "Label", &mut problems) },
            lblCarregandoRamal: Label { id: handles::resolve(ui, root, "lblCarregandoRamal", "Label", &mut problems) },
            lytBotoesRamal: Layout { id: handles::resolve(ui, root, "lytBotoesRamal", "Layout", &mut problems) },
            btnSalvarRamal: Button { id: handles::resolve(ui, root, "btnSalvarRamal", "Button", &mut problems) },
            btnExcluirRamal: Button { id: handles::resolve(ui, root, "btnExcluirRamal", "Button", &mut problems) },
            pnlAvisoRamal: Panel { id: handles::resolve(ui, root, "pnlAvisoRamal", "Panel", &mut problems) },
            lblAvisoRamal: Label { id: handles::resolve(ui, root, "lblAvisoRamal", "Label", &mut problems) },
            scrRamal: ScrollBox { id: handles::resolve(ui, root, "scrRamal", "ScrollBox", &mut problems) },
            lytCamposRamal: Layout { id: handles::resolve(ui, root, "lytCamposRamal", "Layout", &mut problems) },
            lytRamalESenha: Layout { id: handles::resolve(ui, root, "lytRamalESenha", "Layout", &mut problems) },
            lytSenhaRamal: Layout { id: handles::resolve(ui, root, "lytSenhaRamal", "Layout", &mut problems) },
            lblSenhaRamal: Label { id: handles::resolve(ui, root, "lblSenhaRamal", "Label", &mut problems) },
            edtSenhaRamal: Edit { id: handles::resolve(ui, root, "edtSenhaRamal", "Edit", &mut problems) },
            lytRamal: Layout { id: handles::resolve(ui, root, "lytRamal", "Layout", &mut problems) },
            lblRamal: Label { id: handles::resolve(ui, root, "lblRamal", "Label", &mut problems) },
            edtRamal: Edit { id: handles::resolve(ui, root, "edtRamal", "Edit", &mut problems) },
            lytDominioEWs: Layout { id: handles::resolve(ui, root, "lytDominioEWs", "Layout", &mut problems) },
            lytWsRamal: Layout { id: handles::resolve(ui, root, "lytWsRamal", "Layout", &mut problems) },
            lblWsRamal: Label { id: handles::resolve(ui, root, "lblWsRamal", "Label", &mut problems) },
            edtWsRamal: Edit { id: handles::resolve(ui, root, "edtWsRamal", "Edit", &mut problems) },
            lytDominioRamal: Layout { id: handles::resolve(ui, root, "lytDominioRamal", "Layout", &mut problems) },
            lblDominioRamal: Label { id: handles::resolve(ui, root, "lblDominioRamal", "Label", &mut problems) },
            edtDominioRamal: Edit { id: handles::resolve(ui, root, "edtDominioRamal", "Edit", &mut problems) },
            lytAutenticacaoEExibicao: Layout { id: handles::resolve(ui, root, "lytAutenticacaoEExibicao", "Layout", &mut problems) },
            lytExibicaoRamal: Layout { id: handles::resolve(ui, root, "lytExibicaoRamal", "Layout", &mut problems) },
            lblExibicaoRamal: Label { id: handles::resolve(ui, root, "lblExibicaoRamal", "Label", &mut problems) },
            edtExibicaoRamal: Edit { id: handles::resolve(ui, root, "edtExibicaoRamal", "Edit", &mut problems) },
            lytAutenticacaoRamal: Layout { id: handles::resolve(ui, root, "lytAutenticacaoRamal", "Layout", &mut problems) },
            lblAutenticacaoRamal: Label { id: handles::resolve(ui, root, "lblAutenticacaoRamal", "Label", &mut problems) },
            edtAutenticacaoRamal: Edit { id: handles::resolve(ui, root, "edtAutenticacaoRamal", "Edit", &mut problems) },
            lblTituloTurn: Label { id: handles::resolve(ui, root, "lblTituloTurn", "Label", &mut problems) },
            lytTurnRamal: Layout { id: handles::resolve(ui, root, "lytTurnRamal", "Layout", &mut problems) },
            lytSenhaTurn: Layout { id: handles::resolve(ui, root, "lytSenhaTurn", "Layout", &mut problems) },
            lblSenhaTurn: Label { id: handles::resolve(ui, root, "lblSenhaTurn", "Label", &mut problems) },
            edtSenhaTurn: Edit { id: handles::resolve(ui, root, "edtSenhaTurn", "Edit", &mut problems) },
            lytUsuarioTurn: Layout { id: handles::resolve(ui, root, "lytUsuarioTurn", "Layout", &mut problems) },
            lblUsuarioTurn: Label { id: handles::resolve(ui, root, "lblUsuarioTurn", "Label", &mut problems) },
            edtUsuarioTurn: Edit { id: handles::resolve(ui, root, "edtUsuarioTurn", "Edit", &mut problems) },
            lytServidorTurn: Layout { id: handles::resolve(ui, root, "lytServidorTurn", "Layout", &mut problems) },
            lblServidorTurn: Label { id: handles::resolve(ui, root, "lblServidorTurn", "Label", &mut problems) },
            edtServidorTurn: Edit { id: handles::resolve(ui, root, "edtServidorTurn", "Edit", &mut problems) },
            swtRamalAtivo: Switch { id: handles::resolve(ui, root, "swtRamalAtivo", "Switch", &mut problems) },
            lstAcessos: VirtualList { id: handles::resolve(ui, root, "lstAcessos", "VirtualList", &mut problems) },
            pnlLinhaAcessos: Panel { id: handles::resolve(ui, root, "pnlLinhaAcessos", "Panel", &mut problems) },
            pnlDivisorAcessos: Panel { id: handles::resolve(ui, root, "pnlDivisorAcessos", "Panel", &mut problems) },
            pnlPessoaAcessos: Panel { id: handles::resolve(ui, root, "pnlPessoaAcessos", "Panel", &mut problems) },
            icoAbrirPessoa: Icon { id: handles::resolve(ui, root, "icoAbrirPessoa", "Icon", &mut problems) },
            lblTotalAcessos: Label { id: handles::resolve(ui, root, "lblTotalAcessos", "Label", &mut problems) },
            lblDesdeAcessos: Label { id: handles::resolve(ui, root, "lblDesdeAcessos", "Label", &mut problems) },
            lblEspacoAcessos: Label { id: handles::resolve(ui, root, "lblEspacoAcessos", "Label", &mut problems) },
            bdgAdministracao: Badge { id: handles::resolve(ui, root, "bdgAdministracao", "Badge", &mut problems) },
            lytTextosPessoaAcessos: Layout { id: handles::resolve(ui, root, "lytTextosPessoaAcessos", "Layout", &mut problems) },
            lytNomePessoaAcessos: Layout { id: handles::resolve(ui, root, "lytNomePessoaAcessos", "Layout", &mut problems) },
            lblNomeAcessos: Label { id: handles::resolve(ui, root, "lblNomeAcessos", "Label", &mut problems) },
            bdgBotAcessos: Badge { id: handles::resolve(ui, root, "bdgBotAcessos", "Badge", &mut problems) },
            lblLoginAcessos: Label { id: handles::resolve(ui, root, "lblLoginAcessos", "Label", &mut problems) },
            lblGrupoAcessos: Label { id: handles::resolve(ui, root, "lblGrupoAcessos", "Label", &mut problems) },
            lytPermissoesAcessos: Layout { id: handles::resolve(ui, root, "lytPermissoesAcessos", "Layout", &mut problems) },
            chkPermissaoEsquerda: CheckBox { id: handles::resolve(ui, root, "chkPermissaoEsquerda", "CheckBox", &mut problems) },
            chkPermissaoDireita: CheckBox { id: handles::resolve(ui, root, "chkPermissaoDireita", "CheckBox", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAcessos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAcessosComponents {
            form: instance.form,
            lblExplicacaoUsuarios: instance.lblExplicacaoUsuarios,
            pnlAvisoAcessos: instance.pnlAvisoAcessos,
            lblAvisoAcessos: instance.lblAvisoAcessos,
            lytAcoesUsuarios: instance.lytAcoesUsuarios,
            btnNovoUsuario: instance.btnNovoUsuario,
            btnAtualizarUsuarios: instance.btnAtualizarUsuarios,
            pnlNovoUsuario: instance.pnlNovoUsuario,
            lblTituloNovoUsuario: instance.lblTituloNovoUsuario,
            swtBotNovo: instance.swtBotNovo,
            lblTextoBotNovo: instance.lblTextoBotNovo,
            lblSemIaNovo: instance.lblSemIaNovo,
            lblNomeNovo: instance.lblNomeNovo,
            edtNomeNovo: instance.edtNomeNovo,
            lytInstrucoesNovo: instance.lytInstrucoesNovo,
            lblInstrucoesNovo: instance.lblInstrucoesNovo,
            memInstrucoesNovo: instance.memInstrucoesNovo,
            lytContaNovo: instance.lytContaNovo,
            lytLoginNovo: instance.lytLoginNovo,
            lblLoginNovo: instance.lblLoginNovo,
            edtLoginNovo: instance.edtLoginNovo,
            lytSenhaNovo: instance.lytSenhaNovo,
            lblSenhaNovo: instance.lblSenhaNovo,
            edtSenhaNovo: instance.edtSenhaNovo,
            lytEmailNovo: instance.lytEmailNovo,
            lblEmailNovo: instance.lblEmailNovo,
            edtEmailNovo: instance.edtEmailNovo,
            lblTextoSenhaNovo: instance.lblTextoSenhaNovo,
            lblAcessosNovo: instance.lblAcessosNovo,
            lytBotoesNovo: instance.lytBotoesNovo,
            btnCriarUsuario: instance.btnCriarUsuario,
            btnCancelarNovo: instance.btnCancelarNovo,
            lytEspacoNovoUsuario: instance.lytEspacoNovoUsuario,
            lblCarregandoAcessos: instance.lblCarregandoAcessos,
            lytTopoAcessos: instance.lytTopoAcessos,
            pnlModoAberto: instance.pnlModoAberto,
            lblModoAberto: instance.lblModoAberto,
            lblPropriasAcessos: instance.lblPropriasAcessos,
            edtBuscaAcessos: instance.edtBuscaAcessos,
            lytEspacoAcessos: instance.lytEspacoAcessos,
            lblNinguemAcessos: instance.lblNinguemAcessos,
            pnlRamal: instance.pnlRamal,
            lblTituloRamal: instance.lblTituloRamal,
            lblCarregandoRamal: instance.lblCarregandoRamal,
            lytBotoesRamal: instance.lytBotoesRamal,
            btnSalvarRamal: instance.btnSalvarRamal,
            btnExcluirRamal: instance.btnExcluirRamal,
            pnlAvisoRamal: instance.pnlAvisoRamal,
            lblAvisoRamal: instance.lblAvisoRamal,
            scrRamal: instance.scrRamal,
            lytCamposRamal: instance.lytCamposRamal,
            lytRamalESenha: instance.lytRamalESenha,
            lytSenhaRamal: instance.lytSenhaRamal,
            lblSenhaRamal: instance.lblSenhaRamal,
            edtSenhaRamal: instance.edtSenhaRamal,
            lytRamal: instance.lytRamal,
            lblRamal: instance.lblRamal,
            edtRamal: instance.edtRamal,
            lytDominioEWs: instance.lytDominioEWs,
            lytWsRamal: instance.lytWsRamal,
            lblWsRamal: instance.lblWsRamal,
            edtWsRamal: instance.edtWsRamal,
            lytDominioRamal: instance.lytDominioRamal,
            lblDominioRamal: instance.lblDominioRamal,
            edtDominioRamal: instance.edtDominioRamal,
            lytAutenticacaoEExibicao: instance.lytAutenticacaoEExibicao,
            lytExibicaoRamal: instance.lytExibicaoRamal,
            lblExibicaoRamal: instance.lblExibicaoRamal,
            edtExibicaoRamal: instance.edtExibicaoRamal,
            lytAutenticacaoRamal: instance.lytAutenticacaoRamal,
            lblAutenticacaoRamal: instance.lblAutenticacaoRamal,
            edtAutenticacaoRamal: instance.edtAutenticacaoRamal,
            lblTituloTurn: instance.lblTituloTurn,
            lytTurnRamal: instance.lytTurnRamal,
            lytSenhaTurn: instance.lytSenhaTurn,
            lblSenhaTurn: instance.lblSenhaTurn,
            edtSenhaTurn: instance.edtSenhaTurn,
            lytUsuarioTurn: instance.lytUsuarioTurn,
            lblUsuarioTurn: instance.lblUsuarioTurn,
            edtUsuarioTurn: instance.edtUsuarioTurn,
            lytServidorTurn: instance.lytServidorTurn,
            lblServidorTurn: instance.lblServidorTurn,
            edtServidorTurn: instance.edtServidorTurn,
            swtRamalAtivo: instance.swtRamalAtivo,
            lstAcessos: instance.lstAcessos,
            pnlLinhaAcessos: instance.pnlLinhaAcessos,
            pnlDivisorAcessos: instance.pnlDivisorAcessos,
            pnlPessoaAcessos: instance.pnlPessoaAcessos,
            icoAbrirPessoa: instance.icoAbrirPessoa,
            lblTotalAcessos: instance.lblTotalAcessos,
            lblDesdeAcessos: instance.lblDesdeAcessos,
            lblEspacoAcessos: instance.lblEspacoAcessos,
            bdgAdministracao: instance.bdgAdministracao,
            lytTextosPessoaAcessos: instance.lytTextosPessoaAcessos,
            lytNomePessoaAcessos: instance.lytNomePessoaAcessos,
            lblNomeAcessos: instance.lblNomeAcessos,
            bdgBotAcessos: instance.bdgBotAcessos,
            lblLoginAcessos: instance.lblLoginAcessos,
            lblGrupoAcessos: instance.lblGrupoAcessos,
            lytPermissoesAcessos: instance.lytPermissoesAcessos,
            chkPermissaoEsquerda: instance.chkPermissaoEsquerda,
            chkPermissaoDireita: instance.chkPermissaoDireita,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAcessos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAcessos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAcessosComponents> {
        ui.form_components(ui.find_path("frmAcessos")?)
    }

    /// Cria o frmAcessos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAcessos")
    }

    /// Cria mais um frmAcessos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAcessos`, `frmAcessos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAcessosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAcessos")?;
        let name = ui.free_name_in(parent, "frmAcessos");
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

    /// Os componentes de uma instância do frmAcessos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAcessosComponents> {
        ui.form_components(root)
    }

    /// O frmAcessos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAcessos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAcessos> {
        ui.form_instance(ui.find_path("frmAcessos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAcessos> {
        let form = ui.find_path("frmAcessos")?;
        ui.form_instance_mut(form)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgAdministracao" => Some(self.bdgAdministracao),
            "bdgBotAcessos" => Some(self.bdgBotAcessos),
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
            "btnNovoUsuario" => Some(self.btnNovoUsuario),
            "btnAtualizarUsuarios" => Some(self.btnAtualizarUsuarios),
            "btnCriarUsuario" => Some(self.btnCriarUsuario),
            "btnCancelarNovo" => Some(self.btnCancelarNovo),
            "btnSalvarRamal" => Some(self.btnSalvarRamal),
            "btnExcluirRamal" => Some(self.btnExcluirRamal),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkPermissaoEsquerda" => Some(self.chkPermissaoEsquerda),
            "chkPermissaoDireita" => Some(self.chkPermissaoDireita),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNomeNovo" => Some(self.edtNomeNovo),
            "edtLoginNovo" => Some(self.edtLoginNovo),
            "edtSenhaNovo" => Some(self.edtSenhaNovo),
            "edtEmailNovo" => Some(self.edtEmailNovo),
            "edtBuscaAcessos" => Some(self.edtBuscaAcessos),
            "edtSenhaRamal" => Some(self.edtSenhaRamal),
            "edtRamal" => Some(self.edtRamal),
            "edtWsRamal" => Some(self.edtWsRamal),
            "edtDominioRamal" => Some(self.edtDominioRamal),
            "edtExibicaoRamal" => Some(self.edtExibicaoRamal),
            "edtAutenticacaoRamal" => Some(self.edtAutenticacaoRamal),
            "edtSenhaTurn" => Some(self.edtSenhaTurn),
            "edtUsuarioTurn" => Some(self.edtUsuarioTurn),
            "edtServidorTurn" => Some(self.edtServidorTurn),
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
            "icoAbrirPessoa" => Some(self.icoAbrirPessoa),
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
            "lblExplicacaoUsuarios" => Some(self.lblExplicacaoUsuarios),
            "lblAvisoAcessos" => Some(self.lblAvisoAcessos),
            "lblTituloNovoUsuario" => Some(self.lblTituloNovoUsuario),
            "lblTextoBotNovo" => Some(self.lblTextoBotNovo),
            "lblSemIaNovo" => Some(self.lblSemIaNovo),
            "lblNomeNovo" => Some(self.lblNomeNovo),
            "lblInstrucoesNovo" => Some(self.lblInstrucoesNovo),
            "lblLoginNovo" => Some(self.lblLoginNovo),
            "lblSenhaNovo" => Some(self.lblSenhaNovo),
            "lblEmailNovo" => Some(self.lblEmailNovo),
            "lblTextoSenhaNovo" => Some(self.lblTextoSenhaNovo),
            "lblAcessosNovo" => Some(self.lblAcessosNovo),
            "lblCarregandoAcessos" => Some(self.lblCarregandoAcessos),
            "lblModoAberto" => Some(self.lblModoAberto),
            "lblPropriasAcessos" => Some(self.lblPropriasAcessos),
            "lblNinguemAcessos" => Some(self.lblNinguemAcessos),
            "lblTituloRamal" => Some(self.lblTituloRamal),
            "lblCarregandoRamal" => Some(self.lblCarregandoRamal),
            "lblAvisoRamal" => Some(self.lblAvisoRamal),
            "lblSenhaRamal" => Some(self.lblSenhaRamal),
            "lblRamal" => Some(self.lblRamal),
            "lblWsRamal" => Some(self.lblWsRamal),
            "lblDominioRamal" => Some(self.lblDominioRamal),
            "lblExibicaoRamal" => Some(self.lblExibicaoRamal),
            "lblAutenticacaoRamal" => Some(self.lblAutenticacaoRamal),
            "lblTituloTurn" => Some(self.lblTituloTurn),
            "lblSenhaTurn" => Some(self.lblSenhaTurn),
            "lblUsuarioTurn" => Some(self.lblUsuarioTurn),
            "lblServidorTurn" => Some(self.lblServidorTurn),
            "lblTotalAcessos" => Some(self.lblTotalAcessos),
            "lblDesdeAcessos" => Some(self.lblDesdeAcessos),
            "lblEspacoAcessos" => Some(self.lblEspacoAcessos),
            "lblNomeAcessos" => Some(self.lblNomeAcessos),
            "lblLoginAcessos" => Some(self.lblLoginAcessos),
            "lblGrupoAcessos" => Some(self.lblGrupoAcessos),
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
            "lytAcoesUsuarios" => Some(self.lytAcoesUsuarios),
            "lytInstrucoesNovo" => Some(self.lytInstrucoesNovo),
            "lytContaNovo" => Some(self.lytContaNovo),
            "lytLoginNovo" => Some(self.lytLoginNovo),
            "lytSenhaNovo" => Some(self.lytSenhaNovo),
            "lytEmailNovo" => Some(self.lytEmailNovo),
            "lytBotoesNovo" => Some(self.lytBotoesNovo),
            "lytEspacoNovoUsuario" => Some(self.lytEspacoNovoUsuario),
            "lytTopoAcessos" => Some(self.lytTopoAcessos),
            "lytEspacoAcessos" => Some(self.lytEspacoAcessos),
            "lytBotoesRamal" => Some(self.lytBotoesRamal),
            "lytCamposRamal" => Some(self.lytCamposRamal),
            "lytRamalESenha" => Some(self.lytRamalESenha),
            "lytSenhaRamal" => Some(self.lytSenhaRamal),
            "lytRamal" => Some(self.lytRamal),
            "lytDominioEWs" => Some(self.lytDominioEWs),
            "lytWsRamal" => Some(self.lytWsRamal),
            "lytDominioRamal" => Some(self.lytDominioRamal),
            "lytAutenticacaoEExibicao" => Some(self.lytAutenticacaoEExibicao),
            "lytExibicaoRamal" => Some(self.lytExibicaoRamal),
            "lytAutenticacaoRamal" => Some(self.lytAutenticacaoRamal),
            "lytTurnRamal" => Some(self.lytTurnRamal),
            "lytSenhaTurn" => Some(self.lytSenhaTurn),
            "lytUsuarioTurn" => Some(self.lytUsuarioTurn),
            "lytServidorTurn" => Some(self.lytServidorTurn),
            "lytTextosPessoaAcessos" => Some(self.lytTextosPessoaAcessos),
            "lytNomePessoaAcessos" => Some(self.lytNomePessoaAcessos),
            "lytPermissoesAcessos" => Some(self.lytPermissoesAcessos),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memInstrucoesNovo" => Some(self.memInstrucoesNovo),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlAvisoAcessos" => Some(self.pnlAvisoAcessos),
            "pnlNovoUsuario" => Some(self.pnlNovoUsuario),
            "pnlModoAberto" => Some(self.pnlModoAberto),
            "pnlRamal" => Some(self.pnlRamal),
            "pnlAvisoRamal" => Some(self.pnlAvisoRamal),
            "pnlLinhaAcessos" => Some(self.pnlLinhaAcessos),
            "pnlDivisorAcessos" => Some(self.pnlDivisorAcessos),
            "pnlPessoaAcessos" => Some(self.pnlPessoaAcessos),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "scrRamal" => Some(self.scrRamal),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O Switch deste form com o nome (`None` se não há um Switch com ele).
    pub fn find_switch(&self, name: &str) -> Option<Switch> {
        match name {
            "swtBotNovo" => Some(self.swtBotNovo),
            "swtRamalAtivo" => Some(self.swtRamalAtivo),
            _ => None,
        }
    }

    /// O Switch que disparou o evento (`None` se o `sender` não é um Switch deste form).
    pub fn sender_as_switch(&self, ui: &Ui, sender: ComponentId) -> Option<Switch> {
        self.find_switch(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstAcessos" => Some(self.lstAcessos),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}

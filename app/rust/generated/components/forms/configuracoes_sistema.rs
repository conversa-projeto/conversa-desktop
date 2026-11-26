
/// O form frmSistema: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSistema {
    pub form: Form,
    pub lblCarregandoSistema: Label,
    pub pnlErroCarregarSistema: Panel,
    pub lblErroCarregarSistema: Label,
    pub scrSistema: ScrollBox,
    pub pnlValemParaTodos: Panel,
    pub lblValemParaTodos: Label,
    pub lytParteGeral: Layout,
    pub pnlCadastroSistema: Panel,
    pub lblTituloCadastroSistema: Label,
    pub chkCadastroAberto: CheckBox,
    pub lblCadastroAberto: Label,
    pub pnlFirebaseSistema: Panel,
    pub lblTituloFirebase: Label,
    pub lblTextoFirebase: Label,
    pub lblFcmProjeto: Label,
    pub edtFcmProjeto: Edit,
    pub lblFcmEmail: Label,
    pub edtFcmEmail: Edit,
    pub lytRotuloChaveFcm: Layout,
    pub lblChaveFcm: Label,
    pub lblSituacaoChaveFcm: Label,
    pub memChaveFcm: Memo,
    pub lblTextoChaveFcm: Label,
    pub pnlChamadasSistema: Panel,
    pub lblTituloChamadasSistema: Label,
    pub chkForcarRelay: CheckBox,
    pub lblForcarRelay: Label,
    pub lblGravacaoDias: Label,
    pub lytGravacaoDias: Layout,
    pub edtGravacaoDias: Edit,
    pub lblTextoGravacaoDias: Label,
    pub pnlTranscricaoSistema: Panel,
    pub lblTituloTranscricao: Label,
    pub lblTranscritorUrl: Label,
    pub edtTranscritorUrl: Edit,
    pub lblTextoTranscritorUrl: Label,
    pub lblTranscritorIdioma: Label,
    pub lytTranscritorIdioma: Layout,
    pub edtTranscritorIdioma: Edit,
    pub pnlArmazenamentoSistema: Panel,
    pub lblTituloArmazenamentoSistema: Label,
    pub lblBucketSistema: Label,
    pub lblTextoBucketSistema: Label,
    pub lytParteIa: Layout,
    pub pnlIaSistema: Panel,
    pub lblTituloIa: Label,
    pub lblTextoIa: Label,
    pub lblIaUrl: Label,
    pub edtIaUrl: Edit,
    pub lblTextoIaUrl: Label,
    pub lblIaModelo: Label,
    pub edtIaModelo: Edit,
    pub lytRotuloTokenIa: Layout,
    pub lblTokenIa: Label,
    pub lblSituacaoTokenIa: Label,
    pub edtTokenIa: Edit,
    pub lytTextoTokenIa: Layout,
    pub lblTextoTokenIa: Label,
    pub btnRemoverTokenIa: Button,
    pub lytTestarIa: Layout,
    pub btnTestarIa: Button,
    pub lblResultadoIa: Label,
    pub pnlEmbeddingsSistema: Panel,
    pub lblTituloEmbeddings: Label,
    pub lblEmbeddingsUrl: Label,
    pub edtEmbeddingsUrl: Edit,
    pub lblTextoEmbeddingsUrl: Label,
    pub lytTokenEmbeddings: Layout,
    pub lytRotuloTokenEmbeddings: Layout,
    pub lblTokenEmbeddings: Label,
    pub lblSituacaoTokenEmbeddings: Label,
    pub edtTokenEmbeddings: Edit,
    pub lytTextoTokenEmbeddings: Layout,
    pub lblTextoTokenEmbeddings: Label,
    pub btnRemoverTokenEmbeddings: Button,
    pub lblModeloEmbeddings: Label,
    pub edtModeloEmbeddings: Edit,
    pub lytTestarEmbeddings: Layout,
    pub btnTestarEmbeddings: Button,
    pub lblResultadoEmbeddings: Label,
    pub pnlAvisoSistema: Panel,
    pub lblAvisoSistema: Label,
    pub lytSalvarSistema: Layout,
    pub btnSalvarSistema: Button,
    pub data: super::configuracoes_sistema::Data,
}

/// Os componentes do frmSistema sem o estado, para o código fora dos handlers
/// (`FrmSistema::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSistemaComponents {
    pub form: Form,
    pub lblCarregandoSistema: Label,
    pub pnlErroCarregarSistema: Panel,
    pub lblErroCarregarSistema: Label,
    pub scrSistema: ScrollBox,
    pub pnlValemParaTodos: Panel,
    pub lblValemParaTodos: Label,
    pub lytParteGeral: Layout,
    pub pnlCadastroSistema: Panel,
    pub lblTituloCadastroSistema: Label,
    pub chkCadastroAberto: CheckBox,
    pub lblCadastroAberto: Label,
    pub pnlFirebaseSistema: Panel,
    pub lblTituloFirebase: Label,
    pub lblTextoFirebase: Label,
    pub lblFcmProjeto: Label,
    pub edtFcmProjeto: Edit,
    pub lblFcmEmail: Label,
    pub edtFcmEmail: Edit,
    pub lytRotuloChaveFcm: Layout,
    pub lblChaveFcm: Label,
    pub lblSituacaoChaveFcm: Label,
    pub memChaveFcm: Memo,
    pub lblTextoChaveFcm: Label,
    pub pnlChamadasSistema: Panel,
    pub lblTituloChamadasSistema: Label,
    pub chkForcarRelay: CheckBox,
    pub lblForcarRelay: Label,
    pub lblGravacaoDias: Label,
    pub lytGravacaoDias: Layout,
    pub edtGravacaoDias: Edit,
    pub lblTextoGravacaoDias: Label,
    pub pnlTranscricaoSistema: Panel,
    pub lblTituloTranscricao: Label,
    pub lblTranscritorUrl: Label,
    pub edtTranscritorUrl: Edit,
    pub lblTextoTranscritorUrl: Label,
    pub lblTranscritorIdioma: Label,
    pub lytTranscritorIdioma: Layout,
    pub edtTranscritorIdioma: Edit,
    pub pnlArmazenamentoSistema: Panel,
    pub lblTituloArmazenamentoSistema: Label,
    pub lblBucketSistema: Label,
    pub lblTextoBucketSistema: Label,
    pub lytParteIa: Layout,
    pub pnlIaSistema: Panel,
    pub lblTituloIa: Label,
    pub lblTextoIa: Label,
    pub lblIaUrl: Label,
    pub edtIaUrl: Edit,
    pub lblTextoIaUrl: Label,
    pub lblIaModelo: Label,
    pub edtIaModelo: Edit,
    pub lytRotuloTokenIa: Layout,
    pub lblTokenIa: Label,
    pub lblSituacaoTokenIa: Label,
    pub edtTokenIa: Edit,
    pub lytTextoTokenIa: Layout,
    pub lblTextoTokenIa: Label,
    pub btnRemoverTokenIa: Button,
    pub lytTestarIa: Layout,
    pub btnTestarIa: Button,
    pub lblResultadoIa: Label,
    pub pnlEmbeddingsSistema: Panel,
    pub lblTituloEmbeddings: Label,
    pub lblEmbeddingsUrl: Label,
    pub edtEmbeddingsUrl: Edit,
    pub lblTextoEmbeddingsUrl: Label,
    pub lytTokenEmbeddings: Layout,
    pub lytRotuloTokenEmbeddings: Layout,
    pub lblTokenEmbeddings: Label,
    pub lblSituacaoTokenEmbeddings: Label,
    pub edtTokenEmbeddings: Edit,
    pub lytTextoTokenEmbeddings: Layout,
    pub lblTextoTokenEmbeddings: Label,
    pub btnRemoverTokenEmbeddings: Button,
    pub lblModeloEmbeddings: Label,
    pub edtModeloEmbeddings: Edit,
    pub lytTestarEmbeddings: Layout,
    pub btnTestarEmbeddings: Button,
    pub lblResultadoEmbeddings: Label,
    pub pnlAvisoSistema: Panel,
    pub lblAvisoSistema: Label,
    pub lytSalvarSistema: Layout,
    pub btnSalvarSistema: Button,
}

impl std::ops::Deref for FrmSistema {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSistema {
    /// Monta a instância de um frmSistema recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblCarregandoSistema: Label { id: handles::resolve(ui, root, "lblCarregandoSistema", "Label", &mut problems) },
            pnlErroCarregarSistema: Panel { id: handles::resolve(ui, root, "pnlErroCarregarSistema", "Panel", &mut problems) },
            lblErroCarregarSistema: Label { id: handles::resolve(ui, root, "lblErroCarregarSistema", "Label", &mut problems) },
            scrSistema: ScrollBox { id: handles::resolve(ui, root, "scrSistema", "ScrollBox", &mut problems) },
            pnlValemParaTodos: Panel { id: handles::resolve(ui, root, "pnlValemParaTodos", "Panel", &mut problems) },
            lblValemParaTodos: Label { id: handles::resolve(ui, root, "lblValemParaTodos", "Label", &mut problems) },
            lytParteGeral: Layout { id: handles::resolve(ui, root, "lytParteGeral", "Layout", &mut problems) },
            pnlCadastroSistema: Panel { id: handles::resolve(ui, root, "pnlCadastroSistema", "Panel", &mut problems) },
            lblTituloCadastroSistema: Label { id: handles::resolve(ui, root, "lblTituloCadastroSistema", "Label", &mut problems) },
            chkCadastroAberto: CheckBox { id: handles::resolve(ui, root, "chkCadastroAberto", "CheckBox", &mut problems) },
            lblCadastroAberto: Label { id: handles::resolve(ui, root, "lblCadastroAberto", "Label", &mut problems) },
            pnlFirebaseSistema: Panel { id: handles::resolve(ui, root, "pnlFirebaseSistema", "Panel", &mut problems) },
            lblTituloFirebase: Label { id: handles::resolve(ui, root, "lblTituloFirebase", "Label", &mut problems) },
            lblTextoFirebase: Label { id: handles::resolve(ui, root, "lblTextoFirebase", "Label", &mut problems) },
            lblFcmProjeto: Label { id: handles::resolve(ui, root, "lblFcmProjeto", "Label", &mut problems) },
            edtFcmProjeto: Edit { id: handles::resolve(ui, root, "edtFcmProjeto", "Edit", &mut problems) },
            lblFcmEmail: Label { id: handles::resolve(ui, root, "lblFcmEmail", "Label", &mut problems) },
            edtFcmEmail: Edit { id: handles::resolve(ui, root, "edtFcmEmail", "Edit", &mut problems) },
            lytRotuloChaveFcm: Layout { id: handles::resolve(ui, root, "lytRotuloChaveFcm", "Layout", &mut problems) },
            lblChaveFcm: Label { id: handles::resolve(ui, root, "lblChaveFcm", "Label", &mut problems) },
            lblSituacaoChaveFcm: Label { id: handles::resolve(ui, root, "lblSituacaoChaveFcm", "Label", &mut problems) },
            memChaveFcm: Memo { id: handles::resolve(ui, root, "memChaveFcm", "Memo", &mut problems) },
            lblTextoChaveFcm: Label { id: handles::resolve(ui, root, "lblTextoChaveFcm", "Label", &mut problems) },
            pnlChamadasSistema: Panel { id: handles::resolve(ui, root, "pnlChamadasSistema", "Panel", &mut problems) },
            lblTituloChamadasSistema: Label { id: handles::resolve(ui, root, "lblTituloChamadasSistema", "Label", &mut problems) },
            chkForcarRelay: CheckBox { id: handles::resolve(ui, root, "chkForcarRelay", "CheckBox", &mut problems) },
            lblForcarRelay: Label { id: handles::resolve(ui, root, "lblForcarRelay", "Label", &mut problems) },
            lblGravacaoDias: Label { id: handles::resolve(ui, root, "lblGravacaoDias", "Label", &mut problems) },
            lytGravacaoDias: Layout { id: handles::resolve(ui, root, "lytGravacaoDias", "Layout", &mut problems) },
            edtGravacaoDias: Edit { id: handles::resolve(ui, root, "edtGravacaoDias", "Edit", &mut problems) },
            lblTextoGravacaoDias: Label { id: handles::resolve(ui, root, "lblTextoGravacaoDias", "Label", &mut problems) },
            pnlTranscricaoSistema: Panel { id: handles::resolve(ui, root, "pnlTranscricaoSistema", "Panel", &mut problems) },
            lblTituloTranscricao: Label { id: handles::resolve(ui, root, "lblTituloTranscricao", "Label", &mut problems) },
            lblTranscritorUrl: Label { id: handles::resolve(ui, root, "lblTranscritorUrl", "Label", &mut problems) },
            edtTranscritorUrl: Edit { id: handles::resolve(ui, root, "edtTranscritorUrl", "Edit", &mut problems) },
            lblTextoTranscritorUrl: Label { id: handles::resolve(ui, root, "lblTextoTranscritorUrl", "Label", &mut problems) },
            lblTranscritorIdioma: Label { id: handles::resolve(ui, root, "lblTranscritorIdioma", "Label", &mut problems) },
            lytTranscritorIdioma: Layout { id: handles::resolve(ui, root, "lytTranscritorIdioma", "Layout", &mut problems) },
            edtTranscritorIdioma: Edit { id: handles::resolve(ui, root, "edtTranscritorIdioma", "Edit", &mut problems) },
            pnlArmazenamentoSistema: Panel { id: handles::resolve(ui, root, "pnlArmazenamentoSistema", "Panel", &mut problems) },
            lblTituloArmazenamentoSistema: Label { id: handles::resolve(ui, root, "lblTituloArmazenamentoSistema", "Label", &mut problems) },
            lblBucketSistema: Label { id: handles::resolve(ui, root, "lblBucketSistema", "Label", &mut problems) },
            lblTextoBucketSistema: Label { id: handles::resolve(ui, root, "lblTextoBucketSistema", "Label", &mut problems) },
            lytParteIa: Layout { id: handles::resolve(ui, root, "lytParteIa", "Layout", &mut problems) },
            pnlIaSistema: Panel { id: handles::resolve(ui, root, "pnlIaSistema", "Panel", &mut problems) },
            lblTituloIa: Label { id: handles::resolve(ui, root, "lblTituloIa", "Label", &mut problems) },
            lblTextoIa: Label { id: handles::resolve(ui, root, "lblTextoIa", "Label", &mut problems) },
            lblIaUrl: Label { id: handles::resolve(ui, root, "lblIaUrl", "Label", &mut problems) },
            edtIaUrl: Edit { id: handles::resolve(ui, root, "edtIaUrl", "Edit", &mut problems) },
            lblTextoIaUrl: Label { id: handles::resolve(ui, root, "lblTextoIaUrl", "Label", &mut problems) },
            lblIaModelo: Label { id: handles::resolve(ui, root, "lblIaModelo", "Label", &mut problems) },
            edtIaModelo: Edit { id: handles::resolve(ui, root, "edtIaModelo", "Edit", &mut problems) },
            lytRotuloTokenIa: Layout { id: handles::resolve(ui, root, "lytRotuloTokenIa", "Layout", &mut problems) },
            lblTokenIa: Label { id: handles::resolve(ui, root, "lblTokenIa", "Label", &mut problems) },
            lblSituacaoTokenIa: Label { id: handles::resolve(ui, root, "lblSituacaoTokenIa", "Label", &mut problems) },
            edtTokenIa: Edit { id: handles::resolve(ui, root, "edtTokenIa", "Edit", &mut problems) },
            lytTextoTokenIa: Layout { id: handles::resolve(ui, root, "lytTextoTokenIa", "Layout", &mut problems) },
            lblTextoTokenIa: Label { id: handles::resolve(ui, root, "lblTextoTokenIa", "Label", &mut problems) },
            btnRemoverTokenIa: Button { id: handles::resolve(ui, root, "btnRemoverTokenIa", "Button", &mut problems) },
            lytTestarIa: Layout { id: handles::resolve(ui, root, "lytTestarIa", "Layout", &mut problems) },
            btnTestarIa: Button { id: handles::resolve(ui, root, "btnTestarIa", "Button", &mut problems) },
            lblResultadoIa: Label { id: handles::resolve(ui, root, "lblResultadoIa", "Label", &mut problems) },
            pnlEmbeddingsSistema: Panel { id: handles::resolve(ui, root, "pnlEmbeddingsSistema", "Panel", &mut problems) },
            lblTituloEmbeddings: Label { id: handles::resolve(ui, root, "lblTituloEmbeddings", "Label", &mut problems) },
            lblEmbeddingsUrl: Label { id: handles::resolve(ui, root, "lblEmbeddingsUrl", "Label", &mut problems) },
            edtEmbeddingsUrl: Edit { id: handles::resolve(ui, root, "edtEmbeddingsUrl", "Edit", &mut problems) },
            lblTextoEmbeddingsUrl: Label { id: handles::resolve(ui, root, "lblTextoEmbeddingsUrl", "Label", &mut problems) },
            lytTokenEmbeddings: Layout { id: handles::resolve(ui, root, "lytTokenEmbeddings", "Layout", &mut problems) },
            lytRotuloTokenEmbeddings: Layout { id: handles::resolve(ui, root, "lytRotuloTokenEmbeddings", "Layout", &mut problems) },
            lblTokenEmbeddings: Label { id: handles::resolve(ui, root, "lblTokenEmbeddings", "Label", &mut problems) },
            lblSituacaoTokenEmbeddings: Label { id: handles::resolve(ui, root, "lblSituacaoTokenEmbeddings", "Label", &mut problems) },
            edtTokenEmbeddings: Edit { id: handles::resolve(ui, root, "edtTokenEmbeddings", "Edit", &mut problems) },
            lytTextoTokenEmbeddings: Layout { id: handles::resolve(ui, root, "lytTextoTokenEmbeddings", "Layout", &mut problems) },
            lblTextoTokenEmbeddings: Label { id: handles::resolve(ui, root, "lblTextoTokenEmbeddings", "Label", &mut problems) },
            btnRemoverTokenEmbeddings: Button { id: handles::resolve(ui, root, "btnRemoverTokenEmbeddings", "Button", &mut problems) },
            lblModeloEmbeddings: Label { id: handles::resolve(ui, root, "lblModeloEmbeddings", "Label", &mut problems) },
            edtModeloEmbeddings: Edit { id: handles::resolve(ui, root, "edtModeloEmbeddings", "Edit", &mut problems) },
            lytTestarEmbeddings: Layout { id: handles::resolve(ui, root, "lytTestarEmbeddings", "Layout", &mut problems) },
            btnTestarEmbeddings: Button { id: handles::resolve(ui, root, "btnTestarEmbeddings", "Button", &mut problems) },
            lblResultadoEmbeddings: Label { id: handles::resolve(ui, root, "lblResultadoEmbeddings", "Label", &mut problems) },
            pnlAvisoSistema: Panel { id: handles::resolve(ui, root, "pnlAvisoSistema", "Panel", &mut problems) },
            lblAvisoSistema: Label { id: handles::resolve(ui, root, "lblAvisoSistema", "Label", &mut problems) },
            lytSalvarSistema: Layout { id: handles::resolve(ui, root, "lytSalvarSistema", "Layout", &mut problems) },
            btnSalvarSistema: Button { id: handles::resolve(ui, root, "btnSalvarSistema", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSistema não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSistemaComponents {
            form: instance.form,
            lblCarregandoSistema: instance.lblCarregandoSistema,
            pnlErroCarregarSistema: instance.pnlErroCarregarSistema,
            lblErroCarregarSistema: instance.lblErroCarregarSistema,
            scrSistema: instance.scrSistema,
            pnlValemParaTodos: instance.pnlValemParaTodos,
            lblValemParaTodos: instance.lblValemParaTodos,
            lytParteGeral: instance.lytParteGeral,
            pnlCadastroSistema: instance.pnlCadastroSistema,
            lblTituloCadastroSistema: instance.lblTituloCadastroSistema,
            chkCadastroAberto: instance.chkCadastroAberto,
            lblCadastroAberto: instance.lblCadastroAberto,
            pnlFirebaseSistema: instance.pnlFirebaseSistema,
            lblTituloFirebase: instance.lblTituloFirebase,
            lblTextoFirebase: instance.lblTextoFirebase,
            lblFcmProjeto: instance.lblFcmProjeto,
            edtFcmProjeto: instance.edtFcmProjeto,
            lblFcmEmail: instance.lblFcmEmail,
            edtFcmEmail: instance.edtFcmEmail,
            lytRotuloChaveFcm: instance.lytRotuloChaveFcm,
            lblChaveFcm: instance.lblChaveFcm,
            lblSituacaoChaveFcm: instance.lblSituacaoChaveFcm,
            memChaveFcm: instance.memChaveFcm,
            lblTextoChaveFcm: instance.lblTextoChaveFcm,
            pnlChamadasSistema: instance.pnlChamadasSistema,
            lblTituloChamadasSistema: instance.lblTituloChamadasSistema,
            chkForcarRelay: instance.chkForcarRelay,
            lblForcarRelay: instance.lblForcarRelay,
            lblGravacaoDias: instance.lblGravacaoDias,
            lytGravacaoDias: instance.lytGravacaoDias,
            edtGravacaoDias: instance.edtGravacaoDias,
            lblTextoGravacaoDias: instance.lblTextoGravacaoDias,
            pnlTranscricaoSistema: instance.pnlTranscricaoSistema,
            lblTituloTranscricao: instance.lblTituloTranscricao,
            lblTranscritorUrl: instance.lblTranscritorUrl,
            edtTranscritorUrl: instance.edtTranscritorUrl,
            lblTextoTranscritorUrl: instance.lblTextoTranscritorUrl,
            lblTranscritorIdioma: instance.lblTranscritorIdioma,
            lytTranscritorIdioma: instance.lytTranscritorIdioma,
            edtTranscritorIdioma: instance.edtTranscritorIdioma,
            pnlArmazenamentoSistema: instance.pnlArmazenamentoSistema,
            lblTituloArmazenamentoSistema: instance.lblTituloArmazenamentoSistema,
            lblBucketSistema: instance.lblBucketSistema,
            lblTextoBucketSistema: instance.lblTextoBucketSistema,
            lytParteIa: instance.lytParteIa,
            pnlIaSistema: instance.pnlIaSistema,
            lblTituloIa: instance.lblTituloIa,
            lblTextoIa: instance.lblTextoIa,
            lblIaUrl: instance.lblIaUrl,
            edtIaUrl: instance.edtIaUrl,
            lblTextoIaUrl: instance.lblTextoIaUrl,
            lblIaModelo: instance.lblIaModelo,
            edtIaModelo: instance.edtIaModelo,
            lytRotuloTokenIa: instance.lytRotuloTokenIa,
            lblTokenIa: instance.lblTokenIa,
            lblSituacaoTokenIa: instance.lblSituacaoTokenIa,
            edtTokenIa: instance.edtTokenIa,
            lytTextoTokenIa: instance.lytTextoTokenIa,
            lblTextoTokenIa: instance.lblTextoTokenIa,
            btnRemoverTokenIa: instance.btnRemoverTokenIa,
            lytTestarIa: instance.lytTestarIa,
            btnTestarIa: instance.btnTestarIa,
            lblResultadoIa: instance.lblResultadoIa,
            pnlEmbeddingsSistema: instance.pnlEmbeddingsSistema,
            lblTituloEmbeddings: instance.lblTituloEmbeddings,
            lblEmbeddingsUrl: instance.lblEmbeddingsUrl,
            edtEmbeddingsUrl: instance.edtEmbeddingsUrl,
            lblTextoEmbeddingsUrl: instance.lblTextoEmbeddingsUrl,
            lytTokenEmbeddings: instance.lytTokenEmbeddings,
            lytRotuloTokenEmbeddings: instance.lytRotuloTokenEmbeddings,
            lblTokenEmbeddings: instance.lblTokenEmbeddings,
            lblSituacaoTokenEmbeddings: instance.lblSituacaoTokenEmbeddings,
            edtTokenEmbeddings: instance.edtTokenEmbeddings,
            lytTextoTokenEmbeddings: instance.lytTextoTokenEmbeddings,
            lblTextoTokenEmbeddings: instance.lblTextoTokenEmbeddings,
            btnRemoverTokenEmbeddings: instance.btnRemoverTokenEmbeddings,
            lblModeloEmbeddings: instance.lblModeloEmbeddings,
            edtModeloEmbeddings: instance.edtModeloEmbeddings,
            lytTestarEmbeddings: instance.lytTestarEmbeddings,
            btnTestarEmbeddings: instance.btnTestarEmbeddings,
            lblResultadoEmbeddings: instance.lblResultadoEmbeddings,
            pnlAvisoSistema: instance.pnlAvisoSistema,
            lblAvisoSistema: instance.lblAvisoSistema,
            lytSalvarSistema: instance.lytSalvarSistema,
            btnSalvarSistema: instance.btnSalvarSistema,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSistema aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSistema chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSistemaComponents> {
        ui.form_components(ui.find_path("frmSistema")?)
    }

    /// Cria o frmSistema (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSistema")
    }

    /// Cria mais um frmSistema dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSistema`, `frmSistema2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSistemaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSistema")?;
        let name = ui.free_name_in(parent, "frmSistema");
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

    /// Os componentes de uma instância do frmSistema (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSistemaComponents> {
        ui.form_components(root)
    }

    /// O frmSistema aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSistema, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSistema> {
        ui.form_instance(ui.find_path("frmSistema")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSistema> {
        let form = ui.find_path("frmSistema")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnRemoverTokenIa" => Some(self.btnRemoverTokenIa),
            "btnTestarIa" => Some(self.btnTestarIa),
            "btnRemoverTokenEmbeddings" => Some(self.btnRemoverTokenEmbeddings),
            "btnTestarEmbeddings" => Some(self.btnTestarEmbeddings),
            "btnSalvarSistema" => Some(self.btnSalvarSistema),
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
            "chkCadastroAberto" => Some(self.chkCadastroAberto),
            "chkForcarRelay" => Some(self.chkForcarRelay),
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
            "edtFcmProjeto" => Some(self.edtFcmProjeto),
            "edtFcmEmail" => Some(self.edtFcmEmail),
            "edtGravacaoDias" => Some(self.edtGravacaoDias),
            "edtTranscritorUrl" => Some(self.edtTranscritorUrl),
            "edtTranscritorIdioma" => Some(self.edtTranscritorIdioma),
            "edtIaUrl" => Some(self.edtIaUrl),
            "edtIaModelo" => Some(self.edtIaModelo),
            "edtTokenIa" => Some(self.edtTokenIa),
            "edtEmbeddingsUrl" => Some(self.edtEmbeddingsUrl),
            "edtTokenEmbeddings" => Some(self.edtTokenEmbeddings),
            "edtModeloEmbeddings" => Some(self.edtModeloEmbeddings),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblCarregandoSistema" => Some(self.lblCarregandoSistema),
            "lblErroCarregarSistema" => Some(self.lblErroCarregarSistema),
            "lblValemParaTodos" => Some(self.lblValemParaTodos),
            "lblTituloCadastroSistema" => Some(self.lblTituloCadastroSistema),
            "lblCadastroAberto" => Some(self.lblCadastroAberto),
            "lblTituloFirebase" => Some(self.lblTituloFirebase),
            "lblTextoFirebase" => Some(self.lblTextoFirebase),
            "lblFcmProjeto" => Some(self.lblFcmProjeto),
            "lblFcmEmail" => Some(self.lblFcmEmail),
            "lblChaveFcm" => Some(self.lblChaveFcm),
            "lblSituacaoChaveFcm" => Some(self.lblSituacaoChaveFcm),
            "lblTextoChaveFcm" => Some(self.lblTextoChaveFcm),
            "lblTituloChamadasSistema" => Some(self.lblTituloChamadasSistema),
            "lblForcarRelay" => Some(self.lblForcarRelay),
            "lblGravacaoDias" => Some(self.lblGravacaoDias),
            "lblTextoGravacaoDias" => Some(self.lblTextoGravacaoDias),
            "lblTituloTranscricao" => Some(self.lblTituloTranscricao),
            "lblTranscritorUrl" => Some(self.lblTranscritorUrl),
            "lblTextoTranscritorUrl" => Some(self.lblTextoTranscritorUrl),
            "lblTranscritorIdioma" => Some(self.lblTranscritorIdioma),
            "lblTituloArmazenamentoSistema" => Some(self.lblTituloArmazenamentoSistema),
            "lblBucketSistema" => Some(self.lblBucketSistema),
            "lblTextoBucketSistema" => Some(self.lblTextoBucketSistema),
            "lblTituloIa" => Some(self.lblTituloIa),
            "lblTextoIa" => Some(self.lblTextoIa),
            "lblIaUrl" => Some(self.lblIaUrl),
            "lblTextoIaUrl" => Some(self.lblTextoIaUrl),
            "lblIaModelo" => Some(self.lblIaModelo),
            "lblTokenIa" => Some(self.lblTokenIa),
            "lblSituacaoTokenIa" => Some(self.lblSituacaoTokenIa),
            "lblTextoTokenIa" => Some(self.lblTextoTokenIa),
            "lblResultadoIa" => Some(self.lblResultadoIa),
            "lblTituloEmbeddings" => Some(self.lblTituloEmbeddings),
            "lblEmbeddingsUrl" => Some(self.lblEmbeddingsUrl),
            "lblTextoEmbeddingsUrl" => Some(self.lblTextoEmbeddingsUrl),
            "lblTokenEmbeddings" => Some(self.lblTokenEmbeddings),
            "lblSituacaoTokenEmbeddings" => Some(self.lblSituacaoTokenEmbeddings),
            "lblTextoTokenEmbeddings" => Some(self.lblTextoTokenEmbeddings),
            "lblModeloEmbeddings" => Some(self.lblModeloEmbeddings),
            "lblResultadoEmbeddings" => Some(self.lblResultadoEmbeddings),
            "lblAvisoSistema" => Some(self.lblAvisoSistema),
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
            "lytParteGeral" => Some(self.lytParteGeral),
            "lytRotuloChaveFcm" => Some(self.lytRotuloChaveFcm),
            "lytGravacaoDias" => Some(self.lytGravacaoDias),
            "lytTranscritorIdioma" => Some(self.lytTranscritorIdioma),
            "lytParteIa" => Some(self.lytParteIa),
            "lytRotuloTokenIa" => Some(self.lytRotuloTokenIa),
            "lytTextoTokenIa" => Some(self.lytTextoTokenIa),
            "lytTestarIa" => Some(self.lytTestarIa),
            "lytTokenEmbeddings" => Some(self.lytTokenEmbeddings),
            "lytRotuloTokenEmbeddings" => Some(self.lytRotuloTokenEmbeddings),
            "lytTextoTokenEmbeddings" => Some(self.lytTextoTokenEmbeddings),
            "lytTestarEmbeddings" => Some(self.lytTestarEmbeddings),
            "lytSalvarSistema" => Some(self.lytSalvarSistema),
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
            "memChaveFcm" => Some(self.memChaveFcm),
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
            "pnlErroCarregarSistema" => Some(self.pnlErroCarregarSistema),
            "pnlValemParaTodos" => Some(self.pnlValemParaTodos),
            "pnlCadastroSistema" => Some(self.pnlCadastroSistema),
            "pnlFirebaseSistema" => Some(self.pnlFirebaseSistema),
            "pnlChamadasSistema" => Some(self.pnlChamadasSistema),
            "pnlTranscricaoSistema" => Some(self.pnlTranscricaoSistema),
            "pnlArmazenamentoSistema" => Some(self.pnlArmazenamentoSistema),
            "pnlIaSistema" => Some(self.pnlIaSistema),
            "pnlEmbeddingsSistema" => Some(self.pnlEmbeddingsSistema),
            "pnlAvisoSistema" => Some(self.pnlAvisoSistema),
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
            "scrSistema" => Some(self.scrSistema),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}

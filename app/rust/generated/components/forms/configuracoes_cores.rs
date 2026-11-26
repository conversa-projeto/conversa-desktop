
/// O form frmCores: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmCores {
    pub form: Form,
    pub scrCores: ScrollBox,
    pub pnlTemaPronto: Panel,
    pub lblTituloTemaPronto: Label,
    pub lblTextoTemaPronto: Label,
    pub lytSeletorTemaPronto: Layout,
    pub segTemaPronto: SegmentedControl,
    pub pnlAmostraTemaPronto: Panel,
    pub pnlAmostraRecebida: Panel,
    pub lblAmostraRecebida: Label,
    pub pnlAmostraEnviada: Panel,
    pub lblAmostraEnviada: Label,
    pub pnlCoresEditando: Panel,
    pub lblTituloCores: Label,
    pub lblEditandoCores: Label,
    pub lytRestaurarCores: Layout,
    pub btnRestaurarCores: Button,
    pub pnlGrupoPrincipal: Panel,
    pub lytCabecalhoPrincipal: Layout,
    pub btnRestaurarPrincipal: Button,
    pub lblTituloPrincipal: Label,
    pub lblDescricaoPrincipal: Label,
    pub lytPrimaria: Layout,
    pub corPrimaria: ColorEdit,
    pub lblUsoPrimaria: Label,
    pub lytItemSelecionado: Layout,
    pub corItemSelecionado: ColorEdit,
    pub lblUsoItemSelecionado: Label,
    pub lytBadgeNaoLidas: Layout,
    pub corBadgeNaoLidas: ColorEdit,
    pub lblUsoBadgeNaoLidas: Label,
    pub lytStatusLida: Layout,
    pub corStatusLida: ColorEdit,
    pub lblUsoStatusLida: Label,
    pub pnlGrupoSuperficies: Panel,
    pub lytCabecalhoSuperficies: Layout,
    pub btnRestaurarSuperficies: Button,
    pub lblTituloSuperficies: Label,
    pub lblDescricaoSuperficies: Label,
    pub lytFundo: Layout,
    pub corFundo: ColorEdit,
    pub lblUsoFundo: Label,
    pub lytSuperficie: Layout,
    pub corSuperficie: ColorEdit,
    pub lblUsoSuperficie: Label,
    pub lytTopo: Layout,
    pub corTopo: ColorEdit,
    pub lblUsoTopo: Label,
    pub lytMenuLateral: Layout,
    pub corMenuLateral: ColorEdit,
    pub lblUsoMenuLateral: Label,
    pub lytDivisor: Layout,
    pub corDivisor: ColorEdit,
    pub lblUsoDivisor: Label,
    pub lytTextoPrimario: Layout,
    pub corTextoPrimario: ColorEdit,
    pub lblUsoTextoPrimario: Label,
    pub lytTextoSecundario: Layout,
    pub corTextoSecundario: ColorEdit,
    pub lblUsoTextoSecundario: Label,
    pub pnlGrupoBaloes: Panel,
    pub lytCabecalhoBaloes: Layout,
    pub btnRestaurarBaloes: Button,
    pub lblTituloBaloes: Label,
    pub lblDescricaoBaloes: Label,
    pub lytBolhaPropria: Layout,
    pub corBolhaPropria: ColorEdit,
    pub lblUsoBolhaPropria: Label,
    pub lytTextoBolhaPropria: Layout,
    pub corTextoBolhaPropria: ColorEdit,
    pub lblUsoTextoBolhaPropria: Label,
    pub lytBolhaOutro: Layout,
    pub corBolhaOutro: ColorEdit,
    pub lblUsoBolhaOutro: Label,
    pub lytTextoBolhaOutro: Layout,
    pub corTextoBolhaOutro: ColorEdit,
    pub lblUsoTextoBolhaOutro: Label,
    pub pnlGrupoAvisos: Panel,
    pub lytCabecalhoAvisos: Layout,
    pub btnRestaurarAvisos: Button,
    pub lblTituloAvisos: Label,
    pub lblDescricaoAvisos: Label,
    pub lytErro: Layout,
    pub corErro: ColorEdit,
    pub lblUsoErro: Label,
    pub lytOnline: Layout,
    pub corOnline: ColorEdit,
    pub lblUsoOnline: Label,
    pub data: super::configuracoes_cores::Data,
}

/// Os componentes do frmCores sem o estado, para o código fora dos handlers
/// (`FrmCores::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmCoresComponents {
    pub form: Form,
    pub scrCores: ScrollBox,
    pub pnlTemaPronto: Panel,
    pub lblTituloTemaPronto: Label,
    pub lblTextoTemaPronto: Label,
    pub lytSeletorTemaPronto: Layout,
    pub segTemaPronto: SegmentedControl,
    pub pnlAmostraTemaPronto: Panel,
    pub pnlAmostraRecebida: Panel,
    pub lblAmostraRecebida: Label,
    pub pnlAmostraEnviada: Panel,
    pub lblAmostraEnviada: Label,
    pub pnlCoresEditando: Panel,
    pub lblTituloCores: Label,
    pub lblEditandoCores: Label,
    pub lytRestaurarCores: Layout,
    pub btnRestaurarCores: Button,
    pub pnlGrupoPrincipal: Panel,
    pub lytCabecalhoPrincipal: Layout,
    pub btnRestaurarPrincipal: Button,
    pub lblTituloPrincipal: Label,
    pub lblDescricaoPrincipal: Label,
    pub lytPrimaria: Layout,
    pub corPrimaria: ColorEdit,
    pub lblUsoPrimaria: Label,
    pub lytItemSelecionado: Layout,
    pub corItemSelecionado: ColorEdit,
    pub lblUsoItemSelecionado: Label,
    pub lytBadgeNaoLidas: Layout,
    pub corBadgeNaoLidas: ColorEdit,
    pub lblUsoBadgeNaoLidas: Label,
    pub lytStatusLida: Layout,
    pub corStatusLida: ColorEdit,
    pub lblUsoStatusLida: Label,
    pub pnlGrupoSuperficies: Panel,
    pub lytCabecalhoSuperficies: Layout,
    pub btnRestaurarSuperficies: Button,
    pub lblTituloSuperficies: Label,
    pub lblDescricaoSuperficies: Label,
    pub lytFundo: Layout,
    pub corFundo: ColorEdit,
    pub lblUsoFundo: Label,
    pub lytSuperficie: Layout,
    pub corSuperficie: ColorEdit,
    pub lblUsoSuperficie: Label,
    pub lytTopo: Layout,
    pub corTopo: ColorEdit,
    pub lblUsoTopo: Label,
    pub lytMenuLateral: Layout,
    pub corMenuLateral: ColorEdit,
    pub lblUsoMenuLateral: Label,
    pub lytDivisor: Layout,
    pub corDivisor: ColorEdit,
    pub lblUsoDivisor: Label,
    pub lytTextoPrimario: Layout,
    pub corTextoPrimario: ColorEdit,
    pub lblUsoTextoPrimario: Label,
    pub lytTextoSecundario: Layout,
    pub corTextoSecundario: ColorEdit,
    pub lblUsoTextoSecundario: Label,
    pub pnlGrupoBaloes: Panel,
    pub lytCabecalhoBaloes: Layout,
    pub btnRestaurarBaloes: Button,
    pub lblTituloBaloes: Label,
    pub lblDescricaoBaloes: Label,
    pub lytBolhaPropria: Layout,
    pub corBolhaPropria: ColorEdit,
    pub lblUsoBolhaPropria: Label,
    pub lytTextoBolhaPropria: Layout,
    pub corTextoBolhaPropria: ColorEdit,
    pub lblUsoTextoBolhaPropria: Label,
    pub lytBolhaOutro: Layout,
    pub corBolhaOutro: ColorEdit,
    pub lblUsoBolhaOutro: Label,
    pub lytTextoBolhaOutro: Layout,
    pub corTextoBolhaOutro: ColorEdit,
    pub lblUsoTextoBolhaOutro: Label,
    pub pnlGrupoAvisos: Panel,
    pub lytCabecalhoAvisos: Layout,
    pub btnRestaurarAvisos: Button,
    pub lblTituloAvisos: Label,
    pub lblDescricaoAvisos: Label,
    pub lytErro: Layout,
    pub corErro: ColorEdit,
    pub lblUsoErro: Label,
    pub lytOnline: Layout,
    pub corOnline: ColorEdit,
    pub lblUsoOnline: Label,
}

impl std::ops::Deref for FrmCores {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmCores {
    /// Monta a instância de um frmCores recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            scrCores: ScrollBox { id: handles::resolve(ui, root, "scrCores", "ScrollBox", &mut problems) },
            pnlTemaPronto: Panel { id: handles::resolve(ui, root, "pnlTemaPronto", "Panel", &mut problems) },
            lblTituloTemaPronto: Label { id: handles::resolve(ui, root, "lblTituloTemaPronto", "Label", &mut problems) },
            lblTextoTemaPronto: Label { id: handles::resolve(ui, root, "lblTextoTemaPronto", "Label", &mut problems) },
            lytSeletorTemaPronto: Layout { id: handles::resolve(ui, root, "lytSeletorTemaPronto", "Layout", &mut problems) },
            segTemaPronto: SegmentedControl { id: handles::resolve(ui, root, "segTemaPronto", "SegmentedControl", &mut problems) },
            pnlAmostraTemaPronto: Panel { id: handles::resolve(ui, root, "pnlAmostraTemaPronto", "Panel", &mut problems) },
            pnlAmostraRecebida: Panel { id: handles::resolve(ui, root, "pnlAmostraRecebida", "Panel", &mut problems) },
            lblAmostraRecebida: Label { id: handles::resolve(ui, root, "lblAmostraRecebida", "Label", &mut problems) },
            pnlAmostraEnviada: Panel { id: handles::resolve(ui, root, "pnlAmostraEnviada", "Panel", &mut problems) },
            lblAmostraEnviada: Label { id: handles::resolve(ui, root, "lblAmostraEnviada", "Label", &mut problems) },
            pnlCoresEditando: Panel { id: handles::resolve(ui, root, "pnlCoresEditando", "Panel", &mut problems) },
            lblTituloCores: Label { id: handles::resolve(ui, root, "lblTituloCores", "Label", &mut problems) },
            lblEditandoCores: Label { id: handles::resolve(ui, root, "lblEditandoCores", "Label", &mut problems) },
            lytRestaurarCores: Layout { id: handles::resolve(ui, root, "lytRestaurarCores", "Layout", &mut problems) },
            btnRestaurarCores: Button { id: handles::resolve(ui, root, "btnRestaurarCores", "Button", &mut problems) },
            pnlGrupoPrincipal: Panel { id: handles::resolve(ui, root, "pnlGrupoPrincipal", "Panel", &mut problems) },
            lytCabecalhoPrincipal: Layout { id: handles::resolve(ui, root, "lytCabecalhoPrincipal", "Layout", &mut problems) },
            btnRestaurarPrincipal: Button { id: handles::resolve(ui, root, "btnRestaurarPrincipal", "Button", &mut problems) },
            lblTituloPrincipal: Label { id: handles::resolve(ui, root, "lblTituloPrincipal", "Label", &mut problems) },
            lblDescricaoPrincipal: Label { id: handles::resolve(ui, root, "lblDescricaoPrincipal", "Label", &mut problems) },
            lytPrimaria: Layout { id: handles::resolve(ui, root, "lytPrimaria", "Layout", &mut problems) },
            corPrimaria: ColorEdit { id: handles::resolve(ui, root, "corPrimaria", "ColorEdit", &mut problems) },
            lblUsoPrimaria: Label { id: handles::resolve(ui, root, "lblUsoPrimaria", "Label", &mut problems) },
            lytItemSelecionado: Layout { id: handles::resolve(ui, root, "lytItemSelecionado", "Layout", &mut problems) },
            corItemSelecionado: ColorEdit { id: handles::resolve(ui, root, "corItemSelecionado", "ColorEdit", &mut problems) },
            lblUsoItemSelecionado: Label { id: handles::resolve(ui, root, "lblUsoItemSelecionado", "Label", &mut problems) },
            lytBadgeNaoLidas: Layout { id: handles::resolve(ui, root, "lytBadgeNaoLidas", "Layout", &mut problems) },
            corBadgeNaoLidas: ColorEdit { id: handles::resolve(ui, root, "corBadgeNaoLidas", "ColorEdit", &mut problems) },
            lblUsoBadgeNaoLidas: Label { id: handles::resolve(ui, root, "lblUsoBadgeNaoLidas", "Label", &mut problems) },
            lytStatusLida: Layout { id: handles::resolve(ui, root, "lytStatusLida", "Layout", &mut problems) },
            corStatusLida: ColorEdit { id: handles::resolve(ui, root, "corStatusLida", "ColorEdit", &mut problems) },
            lblUsoStatusLida: Label { id: handles::resolve(ui, root, "lblUsoStatusLida", "Label", &mut problems) },
            pnlGrupoSuperficies: Panel { id: handles::resolve(ui, root, "pnlGrupoSuperficies", "Panel", &mut problems) },
            lytCabecalhoSuperficies: Layout { id: handles::resolve(ui, root, "lytCabecalhoSuperficies", "Layout", &mut problems) },
            btnRestaurarSuperficies: Button { id: handles::resolve(ui, root, "btnRestaurarSuperficies", "Button", &mut problems) },
            lblTituloSuperficies: Label { id: handles::resolve(ui, root, "lblTituloSuperficies", "Label", &mut problems) },
            lblDescricaoSuperficies: Label { id: handles::resolve(ui, root, "lblDescricaoSuperficies", "Label", &mut problems) },
            lytFundo: Layout { id: handles::resolve(ui, root, "lytFundo", "Layout", &mut problems) },
            corFundo: ColorEdit { id: handles::resolve(ui, root, "corFundo", "ColorEdit", &mut problems) },
            lblUsoFundo: Label { id: handles::resolve(ui, root, "lblUsoFundo", "Label", &mut problems) },
            lytSuperficie: Layout { id: handles::resolve(ui, root, "lytSuperficie", "Layout", &mut problems) },
            corSuperficie: ColorEdit { id: handles::resolve(ui, root, "corSuperficie", "ColorEdit", &mut problems) },
            lblUsoSuperficie: Label { id: handles::resolve(ui, root, "lblUsoSuperficie", "Label", &mut problems) },
            lytTopo: Layout { id: handles::resolve(ui, root, "lytTopo", "Layout", &mut problems) },
            corTopo: ColorEdit { id: handles::resolve(ui, root, "corTopo", "ColorEdit", &mut problems) },
            lblUsoTopo: Label { id: handles::resolve(ui, root, "lblUsoTopo", "Label", &mut problems) },
            lytMenuLateral: Layout { id: handles::resolve(ui, root, "lytMenuLateral", "Layout", &mut problems) },
            corMenuLateral: ColorEdit { id: handles::resolve(ui, root, "corMenuLateral", "ColorEdit", &mut problems) },
            lblUsoMenuLateral: Label { id: handles::resolve(ui, root, "lblUsoMenuLateral", "Label", &mut problems) },
            lytDivisor: Layout { id: handles::resolve(ui, root, "lytDivisor", "Layout", &mut problems) },
            corDivisor: ColorEdit { id: handles::resolve(ui, root, "corDivisor", "ColorEdit", &mut problems) },
            lblUsoDivisor: Label { id: handles::resolve(ui, root, "lblUsoDivisor", "Label", &mut problems) },
            lytTextoPrimario: Layout { id: handles::resolve(ui, root, "lytTextoPrimario", "Layout", &mut problems) },
            corTextoPrimario: ColorEdit { id: handles::resolve(ui, root, "corTextoPrimario", "ColorEdit", &mut problems) },
            lblUsoTextoPrimario: Label { id: handles::resolve(ui, root, "lblUsoTextoPrimario", "Label", &mut problems) },
            lytTextoSecundario: Layout { id: handles::resolve(ui, root, "lytTextoSecundario", "Layout", &mut problems) },
            corTextoSecundario: ColorEdit { id: handles::resolve(ui, root, "corTextoSecundario", "ColorEdit", &mut problems) },
            lblUsoTextoSecundario: Label { id: handles::resolve(ui, root, "lblUsoTextoSecundario", "Label", &mut problems) },
            pnlGrupoBaloes: Panel { id: handles::resolve(ui, root, "pnlGrupoBaloes", "Panel", &mut problems) },
            lytCabecalhoBaloes: Layout { id: handles::resolve(ui, root, "lytCabecalhoBaloes", "Layout", &mut problems) },
            btnRestaurarBaloes: Button { id: handles::resolve(ui, root, "btnRestaurarBaloes", "Button", &mut problems) },
            lblTituloBaloes: Label { id: handles::resolve(ui, root, "lblTituloBaloes", "Label", &mut problems) },
            lblDescricaoBaloes: Label { id: handles::resolve(ui, root, "lblDescricaoBaloes", "Label", &mut problems) },
            lytBolhaPropria: Layout { id: handles::resolve(ui, root, "lytBolhaPropria", "Layout", &mut problems) },
            corBolhaPropria: ColorEdit { id: handles::resolve(ui, root, "corBolhaPropria", "ColorEdit", &mut problems) },
            lblUsoBolhaPropria: Label { id: handles::resolve(ui, root, "lblUsoBolhaPropria", "Label", &mut problems) },
            lytTextoBolhaPropria: Layout { id: handles::resolve(ui, root, "lytTextoBolhaPropria", "Layout", &mut problems) },
            corTextoBolhaPropria: ColorEdit { id: handles::resolve(ui, root, "corTextoBolhaPropria", "ColorEdit", &mut problems) },
            lblUsoTextoBolhaPropria: Label { id: handles::resolve(ui, root, "lblUsoTextoBolhaPropria", "Label", &mut problems) },
            lytBolhaOutro: Layout { id: handles::resolve(ui, root, "lytBolhaOutro", "Layout", &mut problems) },
            corBolhaOutro: ColorEdit { id: handles::resolve(ui, root, "corBolhaOutro", "ColorEdit", &mut problems) },
            lblUsoBolhaOutro: Label { id: handles::resolve(ui, root, "lblUsoBolhaOutro", "Label", &mut problems) },
            lytTextoBolhaOutro: Layout { id: handles::resolve(ui, root, "lytTextoBolhaOutro", "Layout", &mut problems) },
            corTextoBolhaOutro: ColorEdit { id: handles::resolve(ui, root, "corTextoBolhaOutro", "ColorEdit", &mut problems) },
            lblUsoTextoBolhaOutro: Label { id: handles::resolve(ui, root, "lblUsoTextoBolhaOutro", "Label", &mut problems) },
            pnlGrupoAvisos: Panel { id: handles::resolve(ui, root, "pnlGrupoAvisos", "Panel", &mut problems) },
            lytCabecalhoAvisos: Layout { id: handles::resolve(ui, root, "lytCabecalhoAvisos", "Layout", &mut problems) },
            btnRestaurarAvisos: Button { id: handles::resolve(ui, root, "btnRestaurarAvisos", "Button", &mut problems) },
            lblTituloAvisos: Label { id: handles::resolve(ui, root, "lblTituloAvisos", "Label", &mut problems) },
            lblDescricaoAvisos: Label { id: handles::resolve(ui, root, "lblDescricaoAvisos", "Label", &mut problems) },
            lytErro: Layout { id: handles::resolve(ui, root, "lytErro", "Layout", &mut problems) },
            corErro: ColorEdit { id: handles::resolve(ui, root, "corErro", "ColorEdit", &mut problems) },
            lblUsoErro: Label { id: handles::resolve(ui, root, "lblUsoErro", "Label", &mut problems) },
            lytOnline: Layout { id: handles::resolve(ui, root, "lytOnline", "Layout", &mut problems) },
            corOnline: ColorEdit { id: handles::resolve(ui, root, "corOnline", "ColorEdit", &mut problems) },
            lblUsoOnline: Label { id: handles::resolve(ui, root, "lblUsoOnline", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmCores não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmCoresComponents {
            form: instance.form,
            scrCores: instance.scrCores,
            pnlTemaPronto: instance.pnlTemaPronto,
            lblTituloTemaPronto: instance.lblTituloTemaPronto,
            lblTextoTemaPronto: instance.lblTextoTemaPronto,
            lytSeletorTemaPronto: instance.lytSeletorTemaPronto,
            segTemaPronto: instance.segTemaPronto,
            pnlAmostraTemaPronto: instance.pnlAmostraTemaPronto,
            pnlAmostraRecebida: instance.pnlAmostraRecebida,
            lblAmostraRecebida: instance.lblAmostraRecebida,
            pnlAmostraEnviada: instance.pnlAmostraEnviada,
            lblAmostraEnviada: instance.lblAmostraEnviada,
            pnlCoresEditando: instance.pnlCoresEditando,
            lblTituloCores: instance.lblTituloCores,
            lblEditandoCores: instance.lblEditandoCores,
            lytRestaurarCores: instance.lytRestaurarCores,
            btnRestaurarCores: instance.btnRestaurarCores,
            pnlGrupoPrincipal: instance.pnlGrupoPrincipal,
            lytCabecalhoPrincipal: instance.lytCabecalhoPrincipal,
            btnRestaurarPrincipal: instance.btnRestaurarPrincipal,
            lblTituloPrincipal: instance.lblTituloPrincipal,
            lblDescricaoPrincipal: instance.lblDescricaoPrincipal,
            lytPrimaria: instance.lytPrimaria,
            corPrimaria: instance.corPrimaria,
            lblUsoPrimaria: instance.lblUsoPrimaria,
            lytItemSelecionado: instance.lytItemSelecionado,
            corItemSelecionado: instance.corItemSelecionado,
            lblUsoItemSelecionado: instance.lblUsoItemSelecionado,
            lytBadgeNaoLidas: instance.lytBadgeNaoLidas,
            corBadgeNaoLidas: instance.corBadgeNaoLidas,
            lblUsoBadgeNaoLidas: instance.lblUsoBadgeNaoLidas,
            lytStatusLida: instance.lytStatusLida,
            corStatusLida: instance.corStatusLida,
            lblUsoStatusLida: instance.lblUsoStatusLida,
            pnlGrupoSuperficies: instance.pnlGrupoSuperficies,
            lytCabecalhoSuperficies: instance.lytCabecalhoSuperficies,
            btnRestaurarSuperficies: instance.btnRestaurarSuperficies,
            lblTituloSuperficies: instance.lblTituloSuperficies,
            lblDescricaoSuperficies: instance.lblDescricaoSuperficies,
            lytFundo: instance.lytFundo,
            corFundo: instance.corFundo,
            lblUsoFundo: instance.lblUsoFundo,
            lytSuperficie: instance.lytSuperficie,
            corSuperficie: instance.corSuperficie,
            lblUsoSuperficie: instance.lblUsoSuperficie,
            lytTopo: instance.lytTopo,
            corTopo: instance.corTopo,
            lblUsoTopo: instance.lblUsoTopo,
            lytMenuLateral: instance.lytMenuLateral,
            corMenuLateral: instance.corMenuLateral,
            lblUsoMenuLateral: instance.lblUsoMenuLateral,
            lytDivisor: instance.lytDivisor,
            corDivisor: instance.corDivisor,
            lblUsoDivisor: instance.lblUsoDivisor,
            lytTextoPrimario: instance.lytTextoPrimario,
            corTextoPrimario: instance.corTextoPrimario,
            lblUsoTextoPrimario: instance.lblUsoTextoPrimario,
            lytTextoSecundario: instance.lytTextoSecundario,
            corTextoSecundario: instance.corTextoSecundario,
            lblUsoTextoSecundario: instance.lblUsoTextoSecundario,
            pnlGrupoBaloes: instance.pnlGrupoBaloes,
            lytCabecalhoBaloes: instance.lytCabecalhoBaloes,
            btnRestaurarBaloes: instance.btnRestaurarBaloes,
            lblTituloBaloes: instance.lblTituloBaloes,
            lblDescricaoBaloes: instance.lblDescricaoBaloes,
            lytBolhaPropria: instance.lytBolhaPropria,
            corBolhaPropria: instance.corBolhaPropria,
            lblUsoBolhaPropria: instance.lblUsoBolhaPropria,
            lytTextoBolhaPropria: instance.lytTextoBolhaPropria,
            corTextoBolhaPropria: instance.corTextoBolhaPropria,
            lblUsoTextoBolhaPropria: instance.lblUsoTextoBolhaPropria,
            lytBolhaOutro: instance.lytBolhaOutro,
            corBolhaOutro: instance.corBolhaOutro,
            lblUsoBolhaOutro: instance.lblUsoBolhaOutro,
            lytTextoBolhaOutro: instance.lytTextoBolhaOutro,
            corTextoBolhaOutro: instance.corTextoBolhaOutro,
            lblUsoTextoBolhaOutro: instance.lblUsoTextoBolhaOutro,
            pnlGrupoAvisos: instance.pnlGrupoAvisos,
            lytCabecalhoAvisos: instance.lytCabecalhoAvisos,
            btnRestaurarAvisos: instance.btnRestaurarAvisos,
            lblTituloAvisos: instance.lblTituloAvisos,
            lblDescricaoAvisos: instance.lblDescricaoAvisos,
            lytErro: instance.lytErro,
            corErro: instance.corErro,
            lblUsoErro: instance.lblUsoErro,
            lytOnline: instance.lytOnline,
            corOnline: instance.corOnline,
            lblUsoOnline: instance.lblUsoOnline,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmCores aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmCores chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmCoresComponents> {
        ui.form_components(ui.find_path("frmCores")?)
    }

    /// Cria o frmCores (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmCores")
    }

    /// Cria mais um frmCores dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmCores`, `frmCores2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmCoresComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmCores")?;
        let name = ui.free_name_in(parent, "frmCores");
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

    /// Os componentes de uma instância do frmCores (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmCoresComponents> {
        ui.form_components(root)
    }

    /// O frmCores aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmCores, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmCores> {
        ui.form_instance(ui.find_path("frmCores")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmCores> {
        let form = ui.find_path("frmCores")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnRestaurarCores" => Some(self.btnRestaurarCores),
            "btnRestaurarPrincipal" => Some(self.btnRestaurarPrincipal),
            "btnRestaurarSuperficies" => Some(self.btnRestaurarSuperficies),
            "btnRestaurarBaloes" => Some(self.btnRestaurarBaloes),
            "btnRestaurarAvisos" => Some(self.btnRestaurarAvisos),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ColorEdit deste form com o nome (`None` se não há um ColorEdit com ele).
    pub fn find_color_edit(&self, name: &str) -> Option<ColorEdit> {
        match name {
            "corPrimaria" => Some(self.corPrimaria),
            "corItemSelecionado" => Some(self.corItemSelecionado),
            "corBadgeNaoLidas" => Some(self.corBadgeNaoLidas),
            "corStatusLida" => Some(self.corStatusLida),
            "corFundo" => Some(self.corFundo),
            "corSuperficie" => Some(self.corSuperficie),
            "corTopo" => Some(self.corTopo),
            "corMenuLateral" => Some(self.corMenuLateral),
            "corDivisor" => Some(self.corDivisor),
            "corTextoPrimario" => Some(self.corTextoPrimario),
            "corTextoSecundario" => Some(self.corTextoSecundario),
            "corBolhaPropria" => Some(self.corBolhaPropria),
            "corTextoBolhaPropria" => Some(self.corTextoBolhaPropria),
            "corBolhaOutro" => Some(self.corBolhaOutro),
            "corTextoBolhaOutro" => Some(self.corTextoBolhaOutro),
            "corErro" => Some(self.corErro),
            "corOnline" => Some(self.corOnline),
            _ => None,
        }
    }

    /// O ColorEdit que disparou o evento (`None` se o `sender` não é um ColorEdit deste form).
    pub fn sender_as_color_edit(&self, ui: &Ui, sender: ComponentId) -> Option<ColorEdit> {
        self.find_color_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloTemaPronto" => Some(self.lblTituloTemaPronto),
            "lblTextoTemaPronto" => Some(self.lblTextoTemaPronto),
            "lblAmostraRecebida" => Some(self.lblAmostraRecebida),
            "lblAmostraEnviada" => Some(self.lblAmostraEnviada),
            "lblTituloCores" => Some(self.lblTituloCores),
            "lblEditandoCores" => Some(self.lblEditandoCores),
            "lblTituloPrincipal" => Some(self.lblTituloPrincipal),
            "lblDescricaoPrincipal" => Some(self.lblDescricaoPrincipal),
            "lblUsoPrimaria" => Some(self.lblUsoPrimaria),
            "lblUsoItemSelecionado" => Some(self.lblUsoItemSelecionado),
            "lblUsoBadgeNaoLidas" => Some(self.lblUsoBadgeNaoLidas),
            "lblUsoStatusLida" => Some(self.lblUsoStatusLida),
            "lblTituloSuperficies" => Some(self.lblTituloSuperficies),
            "lblDescricaoSuperficies" => Some(self.lblDescricaoSuperficies),
            "lblUsoFundo" => Some(self.lblUsoFundo),
            "lblUsoSuperficie" => Some(self.lblUsoSuperficie),
            "lblUsoTopo" => Some(self.lblUsoTopo),
            "lblUsoMenuLateral" => Some(self.lblUsoMenuLateral),
            "lblUsoDivisor" => Some(self.lblUsoDivisor),
            "lblUsoTextoPrimario" => Some(self.lblUsoTextoPrimario),
            "lblUsoTextoSecundario" => Some(self.lblUsoTextoSecundario),
            "lblTituloBaloes" => Some(self.lblTituloBaloes),
            "lblDescricaoBaloes" => Some(self.lblDescricaoBaloes),
            "lblUsoBolhaPropria" => Some(self.lblUsoBolhaPropria),
            "lblUsoTextoBolhaPropria" => Some(self.lblUsoTextoBolhaPropria),
            "lblUsoBolhaOutro" => Some(self.lblUsoBolhaOutro),
            "lblUsoTextoBolhaOutro" => Some(self.lblUsoTextoBolhaOutro),
            "lblTituloAvisos" => Some(self.lblTituloAvisos),
            "lblDescricaoAvisos" => Some(self.lblDescricaoAvisos),
            "lblUsoErro" => Some(self.lblUsoErro),
            "lblUsoOnline" => Some(self.lblUsoOnline),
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
            "lytSeletorTemaPronto" => Some(self.lytSeletorTemaPronto),
            "lytRestaurarCores" => Some(self.lytRestaurarCores),
            "lytCabecalhoPrincipal" => Some(self.lytCabecalhoPrincipal),
            "lytPrimaria" => Some(self.lytPrimaria),
            "lytItemSelecionado" => Some(self.lytItemSelecionado),
            "lytBadgeNaoLidas" => Some(self.lytBadgeNaoLidas),
            "lytStatusLida" => Some(self.lytStatusLida),
            "lytCabecalhoSuperficies" => Some(self.lytCabecalhoSuperficies),
            "lytFundo" => Some(self.lytFundo),
            "lytSuperficie" => Some(self.lytSuperficie),
            "lytTopo" => Some(self.lytTopo),
            "lytMenuLateral" => Some(self.lytMenuLateral),
            "lytDivisor" => Some(self.lytDivisor),
            "lytTextoPrimario" => Some(self.lytTextoPrimario),
            "lytTextoSecundario" => Some(self.lytTextoSecundario),
            "lytCabecalhoBaloes" => Some(self.lytCabecalhoBaloes),
            "lytBolhaPropria" => Some(self.lytBolhaPropria),
            "lytTextoBolhaPropria" => Some(self.lytTextoBolhaPropria),
            "lytBolhaOutro" => Some(self.lytBolhaOutro),
            "lytTextoBolhaOutro" => Some(self.lytTextoBolhaOutro),
            "lytCabecalhoAvisos" => Some(self.lytCabecalhoAvisos),
            "lytErro" => Some(self.lytErro),
            "lytOnline" => Some(self.lytOnline),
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
            "pnlTemaPronto" => Some(self.pnlTemaPronto),
            "pnlAmostraTemaPronto" => Some(self.pnlAmostraTemaPronto),
            "pnlAmostraRecebida" => Some(self.pnlAmostraRecebida),
            "pnlAmostraEnviada" => Some(self.pnlAmostraEnviada),
            "pnlCoresEditando" => Some(self.pnlCoresEditando),
            "pnlGrupoPrincipal" => Some(self.pnlGrupoPrincipal),
            "pnlGrupoSuperficies" => Some(self.pnlGrupoSuperficies),
            "pnlGrupoBaloes" => Some(self.pnlGrupoBaloes),
            "pnlGrupoAvisos" => Some(self.pnlGrupoAvisos),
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
            "scrCores" => Some(self.scrCores),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O SegmentedControl deste form com o nome (`None` se não há um SegmentedControl com ele).
    pub fn find_segmented_control(&self, name: &str) -> Option<SegmentedControl> {
        match name {
            "segTemaPronto" => Some(self.segTemaPronto),
            _ => None,
        }
    }

    /// O SegmentedControl que disparou o evento (`None` se o `sender` não é um SegmentedControl deste form).
    pub fn sender_as_segmented_control(&self, ui: &Ui, sender: ComponentId) -> Option<SegmentedControl> {
        self.find_segmented_control(ui.name(sender)?)
    }
}

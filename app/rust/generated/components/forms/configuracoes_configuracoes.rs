
/// O form frmConfiguracoes: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmConfiguracoes {
    pub form: Form,
    pub pnlMenuConfiguracoes: Panel,
    pub pnlDivisorMenuConfiguracoes: Panel,
    pub lytTopoConfiguracoes: Layout,
    pub lblSobretituloConfiguracoes: Label,
    pub lblTituloConfiguracoes: Label,
    pub pnlDivisorTopoConfiguracoes: Panel,
    pub lytGruposConfiguracoes: Layout,
    pub lblSecaoPessoal: Label,
    pub btnGrupoConta: Button,
    pub btnGrupoAparencia: Button,
    pub btnGrupoNotificacoes: Button,
    pub btnGrupoChamadas: Button,
    pub btnGrupoInicializacao: Button,
    pub btnGrupoServidor: Button,
    pub btnGrupoRegistro: Button,
    pub btnGrupoSobre: Button,
    pub lblSecaoAdministracao: Label,
    pub btnGrupoSistema: Button,
    pub btnGrupoPessoas: Button,
    pub lytLadoConfiguracoes: Layout,
    pub lytCabecalhoConfiguracoes: Layout,
    pub lblTituloDoGrupo: Label,
    pub lblDescricaoDaAba: Label,
    pub lytSubabas: Layout,
    pub btnAbaPerfil: Button,
    pub btnAbaPrivacidade: Button,
    pub btnAbaTema: Button,
    pub btnAbaNotificacoes: Button,
    pub btnAbaQualidade: Button,
    pub btnAbaDispositivos: Button,
    pub btnAbaRamalSip: Button,
    pub btnAbaInicializacao: Button,
    pub btnAbaServidor: Button,
    pub btnAbaRegistro: Button,
    pub btnAbaSobre: Button,
    pub btnAbaSistema: Button,
    pub btnAbaUsuarios: Button,
    pub pnlDivisorConfiguracoes: Panel,
    pub lytConteudoConfiguracoes: Layout,
    pub estAbaEmDesenvolvimento: EmptyState,
    pub lytAbaPrivacidade: Layout,
    pub pnlStatusPrivacidade: Panel,
    pub lblStatusPrivacidade: Label,
    pub lblTextoStatusPrivacidade: Label,
    pub lblSemPermissaoPrivacidade: Label,
    pub lblCarregandoPrivacidade: Label,
    pub lytChavesPrivacidade: Layout,
    pub swtAparecerOffline: Switch,
    pub lblAparecerOffline: Label,
    pub swtMostrarVisto: Switch,
    pub lblMostrarVisto: Label,
    pub swtMostrarNaConversa: Switch,
    pub lblMostrarNaConversa: Label,
    pub lblErroPrivacidade: Label,
    pub pnlSugestoesIa: Panel,
    pub lblTituloSugestoesIa: Label,
    pub swtSugestoesIa: Switch,
    pub lblSugestoesIa: Label,
    pub lytAbaNotificacoes: Layout,
    pub pnlAvisoCelular: Panel,
    pub lblTituloAvisoCelular: Label,
    pub lblAvisoCelular: Label,
    pub lytAbaInicializacao: Layout,
    pub pnlIniciarComOWindows: Panel,
    pub swtIniciarComOWindows: Switch,
    pub lblIniciarComOWindows: Label,
    pub lblAvisoDoIniciar: Label,
    pub lytAbaServidor: Layout,
    pub pnlServidorEmbutido: Panel,
    pub pnlDadosLocais: Panel,
    pub lblTituloDadosLocais: Label,
    pub lblTextoLimparCache: Label,
    pub lytLimparCache: Layout,
    pub btnLimparCache: Button,
    pub lblAvisoDoCache: Label,
    pub lytAbaRegistro: Layout,
    pub pnlRegistroEmbutido: Panel,
    pub lytAbaPerfil: Layout,
    pub pnlPerfilEmbutido: Panel,
    pub lytAbaTema: Layout,
    pub pnlTemaAparencia: Panel,
    pub lblTituloTema: Label,
    pub lblTextoTema: Label,
    pub lytSeletorTema: Layout,
    pub segTema: SegmentedControl,
    pub data: super::configuracoes_configuracoes::Data,
}

/// Os componentes do frmConfiguracoes sem o estado, para o código fora dos handlers
/// (`FrmConfiguracoes::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmConfiguracoesComponents {
    pub form: Form,
    pub pnlMenuConfiguracoes: Panel,
    pub pnlDivisorMenuConfiguracoes: Panel,
    pub lytTopoConfiguracoes: Layout,
    pub lblSobretituloConfiguracoes: Label,
    pub lblTituloConfiguracoes: Label,
    pub pnlDivisorTopoConfiguracoes: Panel,
    pub lytGruposConfiguracoes: Layout,
    pub lblSecaoPessoal: Label,
    pub btnGrupoConta: Button,
    pub btnGrupoAparencia: Button,
    pub btnGrupoNotificacoes: Button,
    pub btnGrupoChamadas: Button,
    pub btnGrupoInicializacao: Button,
    pub btnGrupoServidor: Button,
    pub btnGrupoRegistro: Button,
    pub btnGrupoSobre: Button,
    pub lblSecaoAdministracao: Label,
    pub btnGrupoSistema: Button,
    pub btnGrupoPessoas: Button,
    pub lytLadoConfiguracoes: Layout,
    pub lytCabecalhoConfiguracoes: Layout,
    pub lblTituloDoGrupo: Label,
    pub lblDescricaoDaAba: Label,
    pub lytSubabas: Layout,
    pub btnAbaPerfil: Button,
    pub btnAbaPrivacidade: Button,
    pub btnAbaTema: Button,
    pub btnAbaNotificacoes: Button,
    pub btnAbaQualidade: Button,
    pub btnAbaDispositivos: Button,
    pub btnAbaRamalSip: Button,
    pub btnAbaInicializacao: Button,
    pub btnAbaServidor: Button,
    pub btnAbaRegistro: Button,
    pub btnAbaSobre: Button,
    pub btnAbaSistema: Button,
    pub btnAbaUsuarios: Button,
    pub pnlDivisorConfiguracoes: Panel,
    pub lytConteudoConfiguracoes: Layout,
    pub estAbaEmDesenvolvimento: EmptyState,
    pub lytAbaPrivacidade: Layout,
    pub pnlStatusPrivacidade: Panel,
    pub lblStatusPrivacidade: Label,
    pub lblTextoStatusPrivacidade: Label,
    pub lblSemPermissaoPrivacidade: Label,
    pub lblCarregandoPrivacidade: Label,
    pub lytChavesPrivacidade: Layout,
    pub swtAparecerOffline: Switch,
    pub lblAparecerOffline: Label,
    pub swtMostrarVisto: Switch,
    pub lblMostrarVisto: Label,
    pub swtMostrarNaConversa: Switch,
    pub lblMostrarNaConversa: Label,
    pub lblErroPrivacidade: Label,
    pub pnlSugestoesIa: Panel,
    pub lblTituloSugestoesIa: Label,
    pub swtSugestoesIa: Switch,
    pub lblSugestoesIa: Label,
    pub lytAbaNotificacoes: Layout,
    pub pnlAvisoCelular: Panel,
    pub lblTituloAvisoCelular: Label,
    pub lblAvisoCelular: Label,
    pub lytAbaInicializacao: Layout,
    pub pnlIniciarComOWindows: Panel,
    pub swtIniciarComOWindows: Switch,
    pub lblIniciarComOWindows: Label,
    pub lblAvisoDoIniciar: Label,
    pub lytAbaServidor: Layout,
    pub pnlServidorEmbutido: Panel,
    pub pnlDadosLocais: Panel,
    pub lblTituloDadosLocais: Label,
    pub lblTextoLimparCache: Label,
    pub lytLimparCache: Layout,
    pub btnLimparCache: Button,
    pub lblAvisoDoCache: Label,
    pub lytAbaRegistro: Layout,
    pub pnlRegistroEmbutido: Panel,
    pub lytAbaPerfil: Layout,
    pub pnlPerfilEmbutido: Panel,
    pub lytAbaTema: Layout,
    pub pnlTemaAparencia: Panel,
    pub lblTituloTema: Label,
    pub lblTextoTema: Label,
    pub lytSeletorTema: Layout,
    pub segTema: SegmentedControl,
}

impl std::ops::Deref for FrmConfiguracoes {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmConfiguracoes {
    /// Monta a instância de um frmConfiguracoes recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlMenuConfiguracoes: Panel { id: handles::resolve(ui, root, "pnlMenuConfiguracoes", "Panel", &mut problems) },
            pnlDivisorMenuConfiguracoes: Panel { id: handles::resolve(ui, root, "pnlDivisorMenuConfiguracoes", "Panel", &mut problems) },
            lytTopoConfiguracoes: Layout { id: handles::resolve(ui, root, "lytTopoConfiguracoes", "Layout", &mut problems) },
            lblSobretituloConfiguracoes: Label { id: handles::resolve(ui, root, "lblSobretituloConfiguracoes", "Label", &mut problems) },
            lblTituloConfiguracoes: Label { id: handles::resolve(ui, root, "lblTituloConfiguracoes", "Label", &mut problems) },
            pnlDivisorTopoConfiguracoes: Panel { id: handles::resolve(ui, root, "pnlDivisorTopoConfiguracoes", "Panel", &mut problems) },
            lytGruposConfiguracoes: Layout { id: handles::resolve(ui, root, "lytGruposConfiguracoes", "Layout", &mut problems) },
            lblSecaoPessoal: Label { id: handles::resolve(ui, root, "lblSecaoPessoal", "Label", &mut problems) },
            btnGrupoConta: Button { id: handles::resolve(ui, root, "btnGrupoConta", "Button", &mut problems) },
            btnGrupoAparencia: Button { id: handles::resolve(ui, root, "btnGrupoAparencia", "Button", &mut problems) },
            btnGrupoNotificacoes: Button { id: handles::resolve(ui, root, "btnGrupoNotificacoes", "Button", &mut problems) },
            btnGrupoChamadas: Button { id: handles::resolve(ui, root, "btnGrupoChamadas", "Button", &mut problems) },
            btnGrupoInicializacao: Button { id: handles::resolve(ui, root, "btnGrupoInicializacao", "Button", &mut problems) },
            btnGrupoServidor: Button { id: handles::resolve(ui, root, "btnGrupoServidor", "Button", &mut problems) },
            btnGrupoRegistro: Button { id: handles::resolve(ui, root, "btnGrupoRegistro", "Button", &mut problems) },
            btnGrupoSobre: Button { id: handles::resolve(ui, root, "btnGrupoSobre", "Button", &mut problems) },
            lblSecaoAdministracao: Label { id: handles::resolve(ui, root, "lblSecaoAdministracao", "Label", &mut problems) },
            btnGrupoSistema: Button { id: handles::resolve(ui, root, "btnGrupoSistema", "Button", &mut problems) },
            btnGrupoPessoas: Button { id: handles::resolve(ui, root, "btnGrupoPessoas", "Button", &mut problems) },
            lytLadoConfiguracoes: Layout { id: handles::resolve(ui, root, "lytLadoConfiguracoes", "Layout", &mut problems) },
            lytCabecalhoConfiguracoes: Layout { id: handles::resolve(ui, root, "lytCabecalhoConfiguracoes", "Layout", &mut problems) },
            lblTituloDoGrupo: Label { id: handles::resolve(ui, root, "lblTituloDoGrupo", "Label", &mut problems) },
            lblDescricaoDaAba: Label { id: handles::resolve(ui, root, "lblDescricaoDaAba", "Label", &mut problems) },
            lytSubabas: Layout { id: handles::resolve(ui, root, "lytSubabas", "Layout", &mut problems) },
            btnAbaPerfil: Button { id: handles::resolve(ui, root, "btnAbaPerfil", "Button", &mut problems) },
            btnAbaPrivacidade: Button { id: handles::resolve(ui, root, "btnAbaPrivacidade", "Button", &mut problems) },
            btnAbaTema: Button { id: handles::resolve(ui, root, "btnAbaTema", "Button", &mut problems) },
            btnAbaNotificacoes: Button { id: handles::resolve(ui, root, "btnAbaNotificacoes", "Button", &mut problems) },
            btnAbaQualidade: Button { id: handles::resolve(ui, root, "btnAbaQualidade", "Button", &mut problems) },
            btnAbaDispositivos: Button { id: handles::resolve(ui, root, "btnAbaDispositivos", "Button", &mut problems) },
            btnAbaRamalSip: Button { id: handles::resolve(ui, root, "btnAbaRamalSip", "Button", &mut problems) },
            btnAbaInicializacao: Button { id: handles::resolve(ui, root, "btnAbaInicializacao", "Button", &mut problems) },
            btnAbaServidor: Button { id: handles::resolve(ui, root, "btnAbaServidor", "Button", &mut problems) },
            btnAbaRegistro: Button { id: handles::resolve(ui, root, "btnAbaRegistro", "Button", &mut problems) },
            btnAbaSobre: Button { id: handles::resolve(ui, root, "btnAbaSobre", "Button", &mut problems) },
            btnAbaSistema: Button { id: handles::resolve(ui, root, "btnAbaSistema", "Button", &mut problems) },
            btnAbaUsuarios: Button { id: handles::resolve(ui, root, "btnAbaUsuarios", "Button", &mut problems) },
            pnlDivisorConfiguracoes: Panel { id: handles::resolve(ui, root, "pnlDivisorConfiguracoes", "Panel", &mut problems) },
            lytConteudoConfiguracoes: Layout { id: handles::resolve(ui, root, "lytConteudoConfiguracoes", "Layout", &mut problems) },
            estAbaEmDesenvolvimento: EmptyState { id: handles::resolve(ui, root, "estAbaEmDesenvolvimento", "EmptyState", &mut problems) },
            lytAbaPrivacidade: Layout { id: handles::resolve(ui, root, "lytAbaPrivacidade", "Layout", &mut problems) },
            pnlStatusPrivacidade: Panel { id: handles::resolve(ui, root, "pnlStatusPrivacidade", "Panel", &mut problems) },
            lblStatusPrivacidade: Label { id: handles::resolve(ui, root, "lblStatusPrivacidade", "Label", &mut problems) },
            lblTextoStatusPrivacidade: Label { id: handles::resolve(ui, root, "lblTextoStatusPrivacidade", "Label", &mut problems) },
            lblSemPermissaoPrivacidade: Label { id: handles::resolve(ui, root, "lblSemPermissaoPrivacidade", "Label", &mut problems) },
            lblCarregandoPrivacidade: Label { id: handles::resolve(ui, root, "lblCarregandoPrivacidade", "Label", &mut problems) },
            lytChavesPrivacidade: Layout { id: handles::resolve(ui, root, "lytChavesPrivacidade", "Layout", &mut problems) },
            swtAparecerOffline: Switch { id: handles::resolve(ui, root, "swtAparecerOffline", "Switch", &mut problems) },
            lblAparecerOffline: Label { id: handles::resolve(ui, root, "lblAparecerOffline", "Label", &mut problems) },
            swtMostrarVisto: Switch { id: handles::resolve(ui, root, "swtMostrarVisto", "Switch", &mut problems) },
            lblMostrarVisto: Label { id: handles::resolve(ui, root, "lblMostrarVisto", "Label", &mut problems) },
            swtMostrarNaConversa: Switch { id: handles::resolve(ui, root, "swtMostrarNaConversa", "Switch", &mut problems) },
            lblMostrarNaConversa: Label { id: handles::resolve(ui, root, "lblMostrarNaConversa", "Label", &mut problems) },
            lblErroPrivacidade: Label { id: handles::resolve(ui, root, "lblErroPrivacidade", "Label", &mut problems) },
            pnlSugestoesIa: Panel { id: handles::resolve(ui, root, "pnlSugestoesIa", "Panel", &mut problems) },
            lblTituloSugestoesIa: Label { id: handles::resolve(ui, root, "lblTituloSugestoesIa", "Label", &mut problems) },
            swtSugestoesIa: Switch { id: handles::resolve(ui, root, "swtSugestoesIa", "Switch", &mut problems) },
            lblSugestoesIa: Label { id: handles::resolve(ui, root, "lblSugestoesIa", "Label", &mut problems) },
            lytAbaNotificacoes: Layout { id: handles::resolve(ui, root, "lytAbaNotificacoes", "Layout", &mut problems) },
            pnlAvisoCelular: Panel { id: handles::resolve(ui, root, "pnlAvisoCelular", "Panel", &mut problems) },
            lblTituloAvisoCelular: Label { id: handles::resolve(ui, root, "lblTituloAvisoCelular", "Label", &mut problems) },
            lblAvisoCelular: Label { id: handles::resolve(ui, root, "lblAvisoCelular", "Label", &mut problems) },
            lytAbaInicializacao: Layout { id: handles::resolve(ui, root, "lytAbaInicializacao", "Layout", &mut problems) },
            pnlIniciarComOWindows: Panel { id: handles::resolve(ui, root, "pnlIniciarComOWindows", "Panel", &mut problems) },
            swtIniciarComOWindows: Switch { id: handles::resolve(ui, root, "swtIniciarComOWindows", "Switch", &mut problems) },
            lblIniciarComOWindows: Label { id: handles::resolve(ui, root, "lblIniciarComOWindows", "Label", &mut problems) },
            lblAvisoDoIniciar: Label { id: handles::resolve(ui, root, "lblAvisoDoIniciar", "Label", &mut problems) },
            lytAbaServidor: Layout { id: handles::resolve(ui, root, "lytAbaServidor", "Layout", &mut problems) },
            pnlServidorEmbutido: Panel { id: handles::resolve(ui, root, "pnlServidorEmbutido", "Panel", &mut problems) },
            pnlDadosLocais: Panel { id: handles::resolve(ui, root, "pnlDadosLocais", "Panel", &mut problems) },
            lblTituloDadosLocais: Label { id: handles::resolve(ui, root, "lblTituloDadosLocais", "Label", &mut problems) },
            lblTextoLimparCache: Label { id: handles::resolve(ui, root, "lblTextoLimparCache", "Label", &mut problems) },
            lytLimparCache: Layout { id: handles::resolve(ui, root, "lytLimparCache", "Layout", &mut problems) },
            btnLimparCache: Button { id: handles::resolve(ui, root, "btnLimparCache", "Button", &mut problems) },
            lblAvisoDoCache: Label { id: handles::resolve(ui, root, "lblAvisoDoCache", "Label", &mut problems) },
            lytAbaRegistro: Layout { id: handles::resolve(ui, root, "lytAbaRegistro", "Layout", &mut problems) },
            pnlRegistroEmbutido: Panel { id: handles::resolve(ui, root, "pnlRegistroEmbutido", "Panel", &mut problems) },
            lytAbaPerfil: Layout { id: handles::resolve(ui, root, "lytAbaPerfil", "Layout", &mut problems) },
            pnlPerfilEmbutido: Panel { id: handles::resolve(ui, root, "pnlPerfilEmbutido", "Panel", &mut problems) },
            lytAbaTema: Layout { id: handles::resolve(ui, root, "lytAbaTema", "Layout", &mut problems) },
            pnlTemaAparencia: Panel { id: handles::resolve(ui, root, "pnlTemaAparencia", "Panel", &mut problems) },
            lblTituloTema: Label { id: handles::resolve(ui, root, "lblTituloTema", "Label", &mut problems) },
            lblTextoTema: Label { id: handles::resolve(ui, root, "lblTextoTema", "Label", &mut problems) },
            lytSeletorTema: Layout { id: handles::resolve(ui, root, "lytSeletorTema", "Layout", &mut problems) },
            segTema: SegmentedControl { id: handles::resolve(ui, root, "segTema", "SegmentedControl", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmConfiguracoes não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmConfiguracoesComponents {
            form: instance.form,
            pnlMenuConfiguracoes: instance.pnlMenuConfiguracoes,
            pnlDivisorMenuConfiguracoes: instance.pnlDivisorMenuConfiguracoes,
            lytTopoConfiguracoes: instance.lytTopoConfiguracoes,
            lblSobretituloConfiguracoes: instance.lblSobretituloConfiguracoes,
            lblTituloConfiguracoes: instance.lblTituloConfiguracoes,
            pnlDivisorTopoConfiguracoes: instance.pnlDivisorTopoConfiguracoes,
            lytGruposConfiguracoes: instance.lytGruposConfiguracoes,
            lblSecaoPessoal: instance.lblSecaoPessoal,
            btnGrupoConta: instance.btnGrupoConta,
            btnGrupoAparencia: instance.btnGrupoAparencia,
            btnGrupoNotificacoes: instance.btnGrupoNotificacoes,
            btnGrupoChamadas: instance.btnGrupoChamadas,
            btnGrupoInicializacao: instance.btnGrupoInicializacao,
            btnGrupoServidor: instance.btnGrupoServidor,
            btnGrupoRegistro: instance.btnGrupoRegistro,
            btnGrupoSobre: instance.btnGrupoSobre,
            lblSecaoAdministracao: instance.lblSecaoAdministracao,
            btnGrupoSistema: instance.btnGrupoSistema,
            btnGrupoPessoas: instance.btnGrupoPessoas,
            lytLadoConfiguracoes: instance.lytLadoConfiguracoes,
            lytCabecalhoConfiguracoes: instance.lytCabecalhoConfiguracoes,
            lblTituloDoGrupo: instance.lblTituloDoGrupo,
            lblDescricaoDaAba: instance.lblDescricaoDaAba,
            lytSubabas: instance.lytSubabas,
            btnAbaPerfil: instance.btnAbaPerfil,
            btnAbaPrivacidade: instance.btnAbaPrivacidade,
            btnAbaTema: instance.btnAbaTema,
            btnAbaNotificacoes: instance.btnAbaNotificacoes,
            btnAbaQualidade: instance.btnAbaQualidade,
            btnAbaDispositivos: instance.btnAbaDispositivos,
            btnAbaRamalSip: instance.btnAbaRamalSip,
            btnAbaInicializacao: instance.btnAbaInicializacao,
            btnAbaServidor: instance.btnAbaServidor,
            btnAbaRegistro: instance.btnAbaRegistro,
            btnAbaSobre: instance.btnAbaSobre,
            btnAbaSistema: instance.btnAbaSistema,
            btnAbaUsuarios: instance.btnAbaUsuarios,
            pnlDivisorConfiguracoes: instance.pnlDivisorConfiguracoes,
            lytConteudoConfiguracoes: instance.lytConteudoConfiguracoes,
            estAbaEmDesenvolvimento: instance.estAbaEmDesenvolvimento,
            lytAbaPrivacidade: instance.lytAbaPrivacidade,
            pnlStatusPrivacidade: instance.pnlStatusPrivacidade,
            lblStatusPrivacidade: instance.lblStatusPrivacidade,
            lblTextoStatusPrivacidade: instance.lblTextoStatusPrivacidade,
            lblSemPermissaoPrivacidade: instance.lblSemPermissaoPrivacidade,
            lblCarregandoPrivacidade: instance.lblCarregandoPrivacidade,
            lytChavesPrivacidade: instance.lytChavesPrivacidade,
            swtAparecerOffline: instance.swtAparecerOffline,
            lblAparecerOffline: instance.lblAparecerOffline,
            swtMostrarVisto: instance.swtMostrarVisto,
            lblMostrarVisto: instance.lblMostrarVisto,
            swtMostrarNaConversa: instance.swtMostrarNaConversa,
            lblMostrarNaConversa: instance.lblMostrarNaConversa,
            lblErroPrivacidade: instance.lblErroPrivacidade,
            pnlSugestoesIa: instance.pnlSugestoesIa,
            lblTituloSugestoesIa: instance.lblTituloSugestoesIa,
            swtSugestoesIa: instance.swtSugestoesIa,
            lblSugestoesIa: instance.lblSugestoesIa,
            lytAbaNotificacoes: instance.lytAbaNotificacoes,
            pnlAvisoCelular: instance.pnlAvisoCelular,
            lblTituloAvisoCelular: instance.lblTituloAvisoCelular,
            lblAvisoCelular: instance.lblAvisoCelular,
            lytAbaInicializacao: instance.lytAbaInicializacao,
            pnlIniciarComOWindows: instance.pnlIniciarComOWindows,
            swtIniciarComOWindows: instance.swtIniciarComOWindows,
            lblIniciarComOWindows: instance.lblIniciarComOWindows,
            lblAvisoDoIniciar: instance.lblAvisoDoIniciar,
            lytAbaServidor: instance.lytAbaServidor,
            pnlServidorEmbutido: instance.pnlServidorEmbutido,
            pnlDadosLocais: instance.pnlDadosLocais,
            lblTituloDadosLocais: instance.lblTituloDadosLocais,
            lblTextoLimparCache: instance.lblTextoLimparCache,
            lytLimparCache: instance.lytLimparCache,
            btnLimparCache: instance.btnLimparCache,
            lblAvisoDoCache: instance.lblAvisoDoCache,
            lytAbaRegistro: instance.lytAbaRegistro,
            pnlRegistroEmbutido: instance.pnlRegistroEmbutido,
            lytAbaPerfil: instance.lytAbaPerfil,
            pnlPerfilEmbutido: instance.pnlPerfilEmbutido,
            lytAbaTema: instance.lytAbaTema,
            pnlTemaAparencia: instance.pnlTemaAparencia,
            lblTituloTema: instance.lblTituloTema,
            lblTextoTema: instance.lblTextoTema,
            lytSeletorTema: instance.lytSeletorTema,
            segTema: instance.segTema,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmConfiguracoes aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmConfiguracoes chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmConfiguracoesComponents> {
        ui.form_components(ui.find_path("frmConfiguracoes")?)
    }

    /// Cria o frmConfiguracoes (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmConfiguracoes")
    }

    /// Cria mais um frmConfiguracoes dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmConfiguracoes`, `frmConfiguracoes2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmConfiguracoesComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmConfiguracoes")?;
        let name = ui.free_name_in(parent, "frmConfiguracoes");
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

    /// Os componentes de uma instância do frmConfiguracoes (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmConfiguracoesComponents> {
        ui.form_components(root)
    }

    /// O frmConfiguracoes aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmConfiguracoes, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmConfiguracoes> {
        ui.form_instance(ui.find_path("frmConfiguracoes")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmConfiguracoes> {
        let form = ui.find_path("frmConfiguracoes")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnGrupoConta" => Some(self.btnGrupoConta),
            "btnGrupoAparencia" => Some(self.btnGrupoAparencia),
            "btnGrupoNotificacoes" => Some(self.btnGrupoNotificacoes),
            "btnGrupoChamadas" => Some(self.btnGrupoChamadas),
            "btnGrupoInicializacao" => Some(self.btnGrupoInicializacao),
            "btnGrupoServidor" => Some(self.btnGrupoServidor),
            "btnGrupoRegistro" => Some(self.btnGrupoRegistro),
            "btnGrupoSobre" => Some(self.btnGrupoSobre),
            "btnGrupoSistema" => Some(self.btnGrupoSistema),
            "btnGrupoPessoas" => Some(self.btnGrupoPessoas),
            "btnAbaPerfil" => Some(self.btnAbaPerfil),
            "btnAbaPrivacidade" => Some(self.btnAbaPrivacidade),
            "btnAbaTema" => Some(self.btnAbaTema),
            "btnAbaNotificacoes" => Some(self.btnAbaNotificacoes),
            "btnAbaQualidade" => Some(self.btnAbaQualidade),
            "btnAbaDispositivos" => Some(self.btnAbaDispositivos),
            "btnAbaRamalSip" => Some(self.btnAbaRamalSip),
            "btnAbaInicializacao" => Some(self.btnAbaInicializacao),
            "btnAbaServidor" => Some(self.btnAbaServidor),
            "btnAbaRegistro" => Some(self.btnAbaRegistro),
            "btnAbaSobre" => Some(self.btnAbaSobre),
            "btnAbaSistema" => Some(self.btnAbaSistema),
            "btnAbaUsuarios" => Some(self.btnAbaUsuarios),
            "btnLimparCache" => Some(self.btnLimparCache),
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
            "estAbaEmDesenvolvimento" => Some(self.estAbaEmDesenvolvimento),
            _ => None,
        }
    }

    /// O EmptyState que disparou o evento (`None` se o `sender` não é um EmptyState deste form).
    pub fn sender_as_empty_state(&self, ui: &Ui, sender: ComponentId) -> Option<EmptyState> {
        self.find_empty_state(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblSobretituloConfiguracoes" => Some(self.lblSobretituloConfiguracoes),
            "lblTituloConfiguracoes" => Some(self.lblTituloConfiguracoes),
            "lblSecaoPessoal" => Some(self.lblSecaoPessoal),
            "lblSecaoAdministracao" => Some(self.lblSecaoAdministracao),
            "lblTituloDoGrupo" => Some(self.lblTituloDoGrupo),
            "lblDescricaoDaAba" => Some(self.lblDescricaoDaAba),
            "lblStatusPrivacidade" => Some(self.lblStatusPrivacidade),
            "lblTextoStatusPrivacidade" => Some(self.lblTextoStatusPrivacidade),
            "lblSemPermissaoPrivacidade" => Some(self.lblSemPermissaoPrivacidade),
            "lblCarregandoPrivacidade" => Some(self.lblCarregandoPrivacidade),
            "lblAparecerOffline" => Some(self.lblAparecerOffline),
            "lblMostrarVisto" => Some(self.lblMostrarVisto),
            "lblMostrarNaConversa" => Some(self.lblMostrarNaConversa),
            "lblErroPrivacidade" => Some(self.lblErroPrivacidade),
            "lblTituloSugestoesIa" => Some(self.lblTituloSugestoesIa),
            "lblSugestoesIa" => Some(self.lblSugestoesIa),
            "lblTituloAvisoCelular" => Some(self.lblTituloAvisoCelular),
            "lblAvisoCelular" => Some(self.lblAvisoCelular),
            "lblIniciarComOWindows" => Some(self.lblIniciarComOWindows),
            "lblAvisoDoIniciar" => Some(self.lblAvisoDoIniciar),
            "lblTituloDadosLocais" => Some(self.lblTituloDadosLocais),
            "lblTextoLimparCache" => Some(self.lblTextoLimparCache),
            "lblAvisoDoCache" => Some(self.lblAvisoDoCache),
            "lblTituloTema" => Some(self.lblTituloTema),
            "lblTextoTema" => Some(self.lblTextoTema),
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
            "lytTopoConfiguracoes" => Some(self.lytTopoConfiguracoes),
            "lytGruposConfiguracoes" => Some(self.lytGruposConfiguracoes),
            "lytLadoConfiguracoes" => Some(self.lytLadoConfiguracoes),
            "lytCabecalhoConfiguracoes" => Some(self.lytCabecalhoConfiguracoes),
            "lytSubabas" => Some(self.lytSubabas),
            "lytConteudoConfiguracoes" => Some(self.lytConteudoConfiguracoes),
            "lytAbaPrivacidade" => Some(self.lytAbaPrivacidade),
            "lytChavesPrivacidade" => Some(self.lytChavesPrivacidade),
            "lytAbaNotificacoes" => Some(self.lytAbaNotificacoes),
            "lytAbaInicializacao" => Some(self.lytAbaInicializacao),
            "lytAbaServidor" => Some(self.lytAbaServidor),
            "lytLimparCache" => Some(self.lytLimparCache),
            "lytAbaRegistro" => Some(self.lytAbaRegistro),
            "lytAbaPerfil" => Some(self.lytAbaPerfil),
            "lytAbaTema" => Some(self.lytAbaTema),
            "lytSeletorTema" => Some(self.lytSeletorTema),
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
            "pnlMenuConfiguracoes" => Some(self.pnlMenuConfiguracoes),
            "pnlDivisorMenuConfiguracoes" => Some(self.pnlDivisorMenuConfiguracoes),
            "pnlDivisorTopoConfiguracoes" => Some(self.pnlDivisorTopoConfiguracoes),
            "pnlDivisorConfiguracoes" => Some(self.pnlDivisorConfiguracoes),
            "pnlStatusPrivacidade" => Some(self.pnlStatusPrivacidade),
            "pnlSugestoesIa" => Some(self.pnlSugestoesIa),
            "pnlAvisoCelular" => Some(self.pnlAvisoCelular),
            "pnlIniciarComOWindows" => Some(self.pnlIniciarComOWindows),
            "pnlServidorEmbutido" => Some(self.pnlServidorEmbutido),
            "pnlDadosLocais" => Some(self.pnlDadosLocais),
            "pnlRegistroEmbutido" => Some(self.pnlRegistroEmbutido),
            "pnlPerfilEmbutido" => Some(self.pnlPerfilEmbutido),
            "pnlTemaAparencia" => Some(self.pnlTemaAparencia),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O SegmentedControl deste form com o nome (`None` se não há um SegmentedControl com ele).
    pub fn find_segmented_control(&self, name: &str) -> Option<SegmentedControl> {
        match name {
            "segTema" => Some(self.segTema),
            _ => None,
        }
    }

    /// O SegmentedControl que disparou o evento (`None` se o `sender` não é um SegmentedControl deste form).
    pub fn sender_as_segmented_control(&self, ui: &Ui, sender: ComponentId) -> Option<SegmentedControl> {
        self.find_segmented_control(ui.name(sender)?)
    }

    /// O Switch deste form com o nome (`None` se não há um Switch com ele).
    pub fn find_switch(&self, name: &str) -> Option<Switch> {
        match name {
            "swtAparecerOffline" => Some(self.swtAparecerOffline),
            "swtMostrarVisto" => Some(self.swtMostrarVisto),
            "swtMostrarNaConversa" => Some(self.swtMostrarNaConversa),
            "swtSugestoesIa" => Some(self.swtSugestoesIa),
            "swtIniciarComOWindows" => Some(self.swtIniciarComOWindows),
            _ => None,
        }
    }

    /// O Switch que disparou o evento (`None` se o `sender` não é um Switch deste form).
    pub fn sender_as_switch(&self, ui: &Ui, sender: ComponentId) -> Option<Switch> {
        self.find_switch(ui.name(sender)?)
    }
}

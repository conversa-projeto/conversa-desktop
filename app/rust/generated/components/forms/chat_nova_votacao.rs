
/// O form frmNovaVotacao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmNovaVotacao {
    pub form: Form,
    pub lytCabecalhoVotacao: Layout,
    pub btnFecharVotacao: Button,
    pub lblTituloVotacao: Label,
    pub lytBotoesVotacao: Layout,
    pub btnCriarVotacao: Button,
    pub btnCancelarVotacao: Button,
    pub scrVotacao: ScrollBox,
    pub lblPergunta: Label,
    pub edtPergunta: Edit,
    pub lblOpcoes: Label,
    pub lytOpcao1: Layout,
    pub btnRemoverOpcao1: Button,
    pub edtOpcao1: Edit,
    pub lytOpcao2: Layout,
    pub btnRemoverOpcao2: Button,
    pub edtOpcao2: Edit,
    pub lytOpcao3: Layout,
    pub btnRemoverOpcao3: Button,
    pub edtOpcao3: Edit,
    pub lytOpcao4: Layout,
    pub btnRemoverOpcao4: Button,
    pub edtOpcao4: Edit,
    pub lytOpcao5: Layout,
    pub btnRemoverOpcao5: Button,
    pub edtOpcao5: Edit,
    pub lytOpcao6: Layout,
    pub btnRemoverOpcao6: Button,
    pub edtOpcao6: Edit,
    pub lytOpcao7: Layout,
    pub btnRemoverOpcao7: Button,
    pub edtOpcao7: Edit,
    pub lytOpcao8: Layout,
    pub btnRemoverOpcao8: Button,
    pub edtOpcao8: Edit,
    pub lytOpcao9: Layout,
    pub btnRemoverOpcao9: Button,
    pub edtOpcao9: Edit,
    pub lytOpcao10: Layout,
    pub btnRemoverOpcao10: Button,
    pub edtOpcao10: Edit,
    pub lytOpcao11: Layout,
    pub btnRemoverOpcao11: Button,
    pub edtOpcao11: Edit,
    pub lytOpcao12: Layout,
    pub btnRemoverOpcao12: Button,
    pub edtOpcao12: Edit,
    pub lytAdicionarOpcao: Layout,
    pub btnAdicionarOpcao: Button,
    pub chkMultipla: CheckBox,
    pub lblDicaMultipla: Label,
    pub chkComPrazo: CheckBox,
    pub lblDicaPrazo: Label,
    pub lytPrazoVotacao: Layout,
    pub dtePrazoVotacao: DateEdit,
    pub tmePrazoVotacao: TimeEdit,
    pub lblErroPrazoVotacao: Label,
    pub pnlErroVotacao: Panel,
    pub lblErroVotacao: Label,
    pub data: super::chat_nova_votacao::Data,
}

/// Os componentes do frmNovaVotacao sem o estado, para o código fora dos handlers
/// (`FrmNovaVotacao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmNovaVotacaoComponents {
    pub form: Form,
    pub lytCabecalhoVotacao: Layout,
    pub btnFecharVotacao: Button,
    pub lblTituloVotacao: Label,
    pub lytBotoesVotacao: Layout,
    pub btnCriarVotacao: Button,
    pub btnCancelarVotacao: Button,
    pub scrVotacao: ScrollBox,
    pub lblPergunta: Label,
    pub edtPergunta: Edit,
    pub lblOpcoes: Label,
    pub lytOpcao1: Layout,
    pub btnRemoverOpcao1: Button,
    pub edtOpcao1: Edit,
    pub lytOpcao2: Layout,
    pub btnRemoverOpcao2: Button,
    pub edtOpcao2: Edit,
    pub lytOpcao3: Layout,
    pub btnRemoverOpcao3: Button,
    pub edtOpcao3: Edit,
    pub lytOpcao4: Layout,
    pub btnRemoverOpcao4: Button,
    pub edtOpcao4: Edit,
    pub lytOpcao5: Layout,
    pub btnRemoverOpcao5: Button,
    pub edtOpcao5: Edit,
    pub lytOpcao6: Layout,
    pub btnRemoverOpcao6: Button,
    pub edtOpcao6: Edit,
    pub lytOpcao7: Layout,
    pub btnRemoverOpcao7: Button,
    pub edtOpcao7: Edit,
    pub lytOpcao8: Layout,
    pub btnRemoverOpcao8: Button,
    pub edtOpcao8: Edit,
    pub lytOpcao9: Layout,
    pub btnRemoverOpcao9: Button,
    pub edtOpcao9: Edit,
    pub lytOpcao10: Layout,
    pub btnRemoverOpcao10: Button,
    pub edtOpcao10: Edit,
    pub lytOpcao11: Layout,
    pub btnRemoverOpcao11: Button,
    pub edtOpcao11: Edit,
    pub lytOpcao12: Layout,
    pub btnRemoverOpcao12: Button,
    pub edtOpcao12: Edit,
    pub lytAdicionarOpcao: Layout,
    pub btnAdicionarOpcao: Button,
    pub chkMultipla: CheckBox,
    pub lblDicaMultipla: Label,
    pub chkComPrazo: CheckBox,
    pub lblDicaPrazo: Label,
    pub lytPrazoVotacao: Layout,
    pub dtePrazoVotacao: DateEdit,
    pub tmePrazoVotacao: TimeEdit,
    pub lblErroPrazoVotacao: Label,
    pub pnlErroVotacao: Panel,
    pub lblErroVotacao: Label,
}

impl std::ops::Deref for FrmNovaVotacao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmNovaVotacao {
    /// Monta a instância de um frmNovaVotacao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lytCabecalhoVotacao: Layout { id: handles::resolve(ui, root, "lytCabecalhoVotacao", "Layout", &mut problems) },
            btnFecharVotacao: Button { id: handles::resolve(ui, root, "btnFecharVotacao", "Button", &mut problems) },
            lblTituloVotacao: Label { id: handles::resolve(ui, root, "lblTituloVotacao", "Label", &mut problems) },
            lytBotoesVotacao: Layout { id: handles::resolve(ui, root, "lytBotoesVotacao", "Layout", &mut problems) },
            btnCriarVotacao: Button { id: handles::resolve(ui, root, "btnCriarVotacao", "Button", &mut problems) },
            btnCancelarVotacao: Button { id: handles::resolve(ui, root, "btnCancelarVotacao", "Button", &mut problems) },
            scrVotacao: ScrollBox { id: handles::resolve(ui, root, "scrVotacao", "ScrollBox", &mut problems) },
            lblPergunta: Label { id: handles::resolve(ui, root, "lblPergunta", "Label", &mut problems) },
            edtPergunta: Edit { id: handles::resolve(ui, root, "edtPergunta", "Edit", &mut problems) },
            lblOpcoes: Label { id: handles::resolve(ui, root, "lblOpcoes", "Label", &mut problems) },
            lytOpcao1: Layout { id: handles::resolve(ui, root, "lytOpcao1", "Layout", &mut problems) },
            btnRemoverOpcao1: Button { id: handles::resolve(ui, root, "btnRemoverOpcao1", "Button", &mut problems) },
            edtOpcao1: Edit { id: handles::resolve(ui, root, "edtOpcao1", "Edit", &mut problems) },
            lytOpcao2: Layout { id: handles::resolve(ui, root, "lytOpcao2", "Layout", &mut problems) },
            btnRemoverOpcao2: Button { id: handles::resolve(ui, root, "btnRemoverOpcao2", "Button", &mut problems) },
            edtOpcao2: Edit { id: handles::resolve(ui, root, "edtOpcao2", "Edit", &mut problems) },
            lytOpcao3: Layout { id: handles::resolve(ui, root, "lytOpcao3", "Layout", &mut problems) },
            btnRemoverOpcao3: Button { id: handles::resolve(ui, root, "btnRemoverOpcao3", "Button", &mut problems) },
            edtOpcao3: Edit { id: handles::resolve(ui, root, "edtOpcao3", "Edit", &mut problems) },
            lytOpcao4: Layout { id: handles::resolve(ui, root, "lytOpcao4", "Layout", &mut problems) },
            btnRemoverOpcao4: Button { id: handles::resolve(ui, root, "btnRemoverOpcao4", "Button", &mut problems) },
            edtOpcao4: Edit { id: handles::resolve(ui, root, "edtOpcao4", "Edit", &mut problems) },
            lytOpcao5: Layout { id: handles::resolve(ui, root, "lytOpcao5", "Layout", &mut problems) },
            btnRemoverOpcao5: Button { id: handles::resolve(ui, root, "btnRemoverOpcao5", "Button", &mut problems) },
            edtOpcao5: Edit { id: handles::resolve(ui, root, "edtOpcao5", "Edit", &mut problems) },
            lytOpcao6: Layout { id: handles::resolve(ui, root, "lytOpcao6", "Layout", &mut problems) },
            btnRemoverOpcao6: Button { id: handles::resolve(ui, root, "btnRemoverOpcao6", "Button", &mut problems) },
            edtOpcao6: Edit { id: handles::resolve(ui, root, "edtOpcao6", "Edit", &mut problems) },
            lytOpcao7: Layout { id: handles::resolve(ui, root, "lytOpcao7", "Layout", &mut problems) },
            btnRemoverOpcao7: Button { id: handles::resolve(ui, root, "btnRemoverOpcao7", "Button", &mut problems) },
            edtOpcao7: Edit { id: handles::resolve(ui, root, "edtOpcao7", "Edit", &mut problems) },
            lytOpcao8: Layout { id: handles::resolve(ui, root, "lytOpcao8", "Layout", &mut problems) },
            btnRemoverOpcao8: Button { id: handles::resolve(ui, root, "btnRemoverOpcao8", "Button", &mut problems) },
            edtOpcao8: Edit { id: handles::resolve(ui, root, "edtOpcao8", "Edit", &mut problems) },
            lytOpcao9: Layout { id: handles::resolve(ui, root, "lytOpcao9", "Layout", &mut problems) },
            btnRemoverOpcao9: Button { id: handles::resolve(ui, root, "btnRemoverOpcao9", "Button", &mut problems) },
            edtOpcao9: Edit { id: handles::resolve(ui, root, "edtOpcao9", "Edit", &mut problems) },
            lytOpcao10: Layout { id: handles::resolve(ui, root, "lytOpcao10", "Layout", &mut problems) },
            btnRemoverOpcao10: Button { id: handles::resolve(ui, root, "btnRemoverOpcao10", "Button", &mut problems) },
            edtOpcao10: Edit { id: handles::resolve(ui, root, "edtOpcao10", "Edit", &mut problems) },
            lytOpcao11: Layout { id: handles::resolve(ui, root, "lytOpcao11", "Layout", &mut problems) },
            btnRemoverOpcao11: Button { id: handles::resolve(ui, root, "btnRemoverOpcao11", "Button", &mut problems) },
            edtOpcao11: Edit { id: handles::resolve(ui, root, "edtOpcao11", "Edit", &mut problems) },
            lytOpcao12: Layout { id: handles::resolve(ui, root, "lytOpcao12", "Layout", &mut problems) },
            btnRemoverOpcao12: Button { id: handles::resolve(ui, root, "btnRemoverOpcao12", "Button", &mut problems) },
            edtOpcao12: Edit { id: handles::resolve(ui, root, "edtOpcao12", "Edit", &mut problems) },
            lytAdicionarOpcao: Layout { id: handles::resolve(ui, root, "lytAdicionarOpcao", "Layout", &mut problems) },
            btnAdicionarOpcao: Button { id: handles::resolve(ui, root, "btnAdicionarOpcao", "Button", &mut problems) },
            chkMultipla: CheckBox { id: handles::resolve(ui, root, "chkMultipla", "CheckBox", &mut problems) },
            lblDicaMultipla: Label { id: handles::resolve(ui, root, "lblDicaMultipla", "Label", &mut problems) },
            chkComPrazo: CheckBox { id: handles::resolve(ui, root, "chkComPrazo", "CheckBox", &mut problems) },
            lblDicaPrazo: Label { id: handles::resolve(ui, root, "lblDicaPrazo", "Label", &mut problems) },
            lytPrazoVotacao: Layout { id: handles::resolve(ui, root, "lytPrazoVotacao", "Layout", &mut problems) },
            dtePrazoVotacao: DateEdit { id: handles::resolve(ui, root, "dtePrazoVotacao", "DateEdit", &mut problems) },
            tmePrazoVotacao: TimeEdit { id: handles::resolve(ui, root, "tmePrazoVotacao", "TimeEdit", &mut problems) },
            lblErroPrazoVotacao: Label { id: handles::resolve(ui, root, "lblErroPrazoVotacao", "Label", &mut problems) },
            pnlErroVotacao: Panel { id: handles::resolve(ui, root, "pnlErroVotacao", "Panel", &mut problems) },
            lblErroVotacao: Label { id: handles::resolve(ui, root, "lblErroVotacao", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmNovaVotacao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmNovaVotacaoComponents {
            form: instance.form,
            lytCabecalhoVotacao: instance.lytCabecalhoVotacao,
            btnFecharVotacao: instance.btnFecharVotacao,
            lblTituloVotacao: instance.lblTituloVotacao,
            lytBotoesVotacao: instance.lytBotoesVotacao,
            btnCriarVotacao: instance.btnCriarVotacao,
            btnCancelarVotacao: instance.btnCancelarVotacao,
            scrVotacao: instance.scrVotacao,
            lblPergunta: instance.lblPergunta,
            edtPergunta: instance.edtPergunta,
            lblOpcoes: instance.lblOpcoes,
            lytOpcao1: instance.lytOpcao1,
            btnRemoverOpcao1: instance.btnRemoverOpcao1,
            edtOpcao1: instance.edtOpcao1,
            lytOpcao2: instance.lytOpcao2,
            btnRemoverOpcao2: instance.btnRemoverOpcao2,
            edtOpcao2: instance.edtOpcao2,
            lytOpcao3: instance.lytOpcao3,
            btnRemoverOpcao3: instance.btnRemoverOpcao3,
            edtOpcao3: instance.edtOpcao3,
            lytOpcao4: instance.lytOpcao4,
            btnRemoverOpcao4: instance.btnRemoverOpcao4,
            edtOpcao4: instance.edtOpcao4,
            lytOpcao5: instance.lytOpcao5,
            btnRemoverOpcao5: instance.btnRemoverOpcao5,
            edtOpcao5: instance.edtOpcao5,
            lytOpcao6: instance.lytOpcao6,
            btnRemoverOpcao6: instance.btnRemoverOpcao6,
            edtOpcao6: instance.edtOpcao6,
            lytOpcao7: instance.lytOpcao7,
            btnRemoverOpcao7: instance.btnRemoverOpcao7,
            edtOpcao7: instance.edtOpcao7,
            lytOpcao8: instance.lytOpcao8,
            btnRemoverOpcao8: instance.btnRemoverOpcao8,
            edtOpcao8: instance.edtOpcao8,
            lytOpcao9: instance.lytOpcao9,
            btnRemoverOpcao9: instance.btnRemoverOpcao9,
            edtOpcao9: instance.edtOpcao9,
            lytOpcao10: instance.lytOpcao10,
            btnRemoverOpcao10: instance.btnRemoverOpcao10,
            edtOpcao10: instance.edtOpcao10,
            lytOpcao11: instance.lytOpcao11,
            btnRemoverOpcao11: instance.btnRemoverOpcao11,
            edtOpcao11: instance.edtOpcao11,
            lytOpcao12: instance.lytOpcao12,
            btnRemoverOpcao12: instance.btnRemoverOpcao12,
            edtOpcao12: instance.edtOpcao12,
            lytAdicionarOpcao: instance.lytAdicionarOpcao,
            btnAdicionarOpcao: instance.btnAdicionarOpcao,
            chkMultipla: instance.chkMultipla,
            lblDicaMultipla: instance.lblDicaMultipla,
            chkComPrazo: instance.chkComPrazo,
            lblDicaPrazo: instance.lblDicaPrazo,
            lytPrazoVotacao: instance.lytPrazoVotacao,
            dtePrazoVotacao: instance.dtePrazoVotacao,
            tmePrazoVotacao: instance.tmePrazoVotacao,
            lblErroPrazoVotacao: instance.lblErroPrazoVotacao,
            pnlErroVotacao: instance.pnlErroVotacao,
            lblErroVotacao: instance.lblErroVotacao,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmNovaVotacao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmNovaVotacao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmNovaVotacaoComponents> {
        ui.form_components(ui.find_path("frmNovaVotacao")?)
    }

    /// Cria o frmNovaVotacao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmNovaVotacao")
    }

    /// Cria mais um frmNovaVotacao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmNovaVotacao`, `frmNovaVotacao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmNovaVotacaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmNovaVotacao")?;
        let name = ui.free_name_in(parent, "frmNovaVotacao");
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

    /// Os componentes de uma instância do frmNovaVotacao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmNovaVotacaoComponents> {
        ui.form_components(root)
    }

    /// O frmNovaVotacao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmNovaVotacao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmNovaVotacao> {
        ui.form_instance(ui.find_path("frmNovaVotacao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmNovaVotacao> {
        let form = ui.find_path("frmNovaVotacao")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFecharVotacao" => Some(self.btnFecharVotacao),
            "btnCriarVotacao" => Some(self.btnCriarVotacao),
            "btnCancelarVotacao" => Some(self.btnCancelarVotacao),
            "btnRemoverOpcao1" => Some(self.btnRemoverOpcao1),
            "btnRemoverOpcao2" => Some(self.btnRemoverOpcao2),
            "btnRemoverOpcao3" => Some(self.btnRemoverOpcao3),
            "btnRemoverOpcao4" => Some(self.btnRemoverOpcao4),
            "btnRemoverOpcao5" => Some(self.btnRemoverOpcao5),
            "btnRemoverOpcao6" => Some(self.btnRemoverOpcao6),
            "btnRemoverOpcao7" => Some(self.btnRemoverOpcao7),
            "btnRemoverOpcao8" => Some(self.btnRemoverOpcao8),
            "btnRemoverOpcao9" => Some(self.btnRemoverOpcao9),
            "btnRemoverOpcao10" => Some(self.btnRemoverOpcao10),
            "btnRemoverOpcao11" => Some(self.btnRemoverOpcao11),
            "btnRemoverOpcao12" => Some(self.btnRemoverOpcao12),
            "btnAdicionarOpcao" => Some(self.btnAdicionarOpcao),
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
            "chkMultipla" => Some(self.chkMultipla),
            "chkComPrazo" => Some(self.chkComPrazo),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O DateEdit deste form com o nome (`None` se não há um DateEdit com ele).
    pub fn find_date_edit(&self, name: &str) -> Option<DateEdit> {
        match name {
            "dtePrazoVotacao" => Some(self.dtePrazoVotacao),
            _ => None,
        }
    }

    /// O DateEdit que disparou o evento (`None` se o `sender` não é um DateEdit deste form).
    pub fn sender_as_date_edit(&self, ui: &Ui, sender: ComponentId) -> Option<DateEdit> {
        self.find_date_edit(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtPergunta" => Some(self.edtPergunta),
            "edtOpcao1" => Some(self.edtOpcao1),
            "edtOpcao2" => Some(self.edtOpcao2),
            "edtOpcao3" => Some(self.edtOpcao3),
            "edtOpcao4" => Some(self.edtOpcao4),
            "edtOpcao5" => Some(self.edtOpcao5),
            "edtOpcao6" => Some(self.edtOpcao6),
            "edtOpcao7" => Some(self.edtOpcao7),
            "edtOpcao8" => Some(self.edtOpcao8),
            "edtOpcao9" => Some(self.edtOpcao9),
            "edtOpcao10" => Some(self.edtOpcao10),
            "edtOpcao11" => Some(self.edtOpcao11),
            "edtOpcao12" => Some(self.edtOpcao12),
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
            "lblTituloVotacao" => Some(self.lblTituloVotacao),
            "lblPergunta" => Some(self.lblPergunta),
            "lblOpcoes" => Some(self.lblOpcoes),
            "lblDicaMultipla" => Some(self.lblDicaMultipla),
            "lblDicaPrazo" => Some(self.lblDicaPrazo),
            "lblErroPrazoVotacao" => Some(self.lblErroPrazoVotacao),
            "lblErroVotacao" => Some(self.lblErroVotacao),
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
            "lytCabecalhoVotacao" => Some(self.lytCabecalhoVotacao),
            "lytBotoesVotacao" => Some(self.lytBotoesVotacao),
            "lytOpcao1" => Some(self.lytOpcao1),
            "lytOpcao2" => Some(self.lytOpcao2),
            "lytOpcao3" => Some(self.lytOpcao3),
            "lytOpcao4" => Some(self.lytOpcao4),
            "lytOpcao5" => Some(self.lytOpcao5),
            "lytOpcao6" => Some(self.lytOpcao6),
            "lytOpcao7" => Some(self.lytOpcao7),
            "lytOpcao8" => Some(self.lytOpcao8),
            "lytOpcao9" => Some(self.lytOpcao9),
            "lytOpcao10" => Some(self.lytOpcao10),
            "lytOpcao11" => Some(self.lytOpcao11),
            "lytOpcao12" => Some(self.lytOpcao12),
            "lytAdicionarOpcao" => Some(self.lytAdicionarOpcao),
            "lytPrazoVotacao" => Some(self.lytPrazoVotacao),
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
            "pnlErroVotacao" => Some(self.pnlErroVotacao),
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
            "scrVotacao" => Some(self.scrVotacao),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O TimeEdit deste form com o nome (`None` se não há um TimeEdit com ele).
    pub fn find_time_edit(&self, name: &str) -> Option<TimeEdit> {
        match name {
            "tmePrazoVotacao" => Some(self.tmePrazoVotacao),
            _ => None,
        }
    }

    /// O TimeEdit que disparou o evento (`None` se o `sender` não é um TimeEdit deste form).
    pub fn sender_as_time_edit(&self, ui: &Ui, sender: ComponentId) -> Option<TimeEdit> {
        self.find_time_edit(ui.name(sender)?)
    }
}

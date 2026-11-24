//! O Sistema no form (`forms/configuracoes/sistema.json`, o `frmSistema`), embutido na aba
//! Administração › Sistema das Configurações a cada vez que ela aparece e liberado quando ela sai
//! (a outra aba, a outra seção da barra, o fim da sessão): a chave digitada não fica num campo
//! escondido, e os parâmetros são lidos de novo a cada vez, como o web. Os handlers ficam no
//! `src/forms/configuracoes/sistema.rs`.
//!
//! Os campos são da tela: o ViewModel só diz o que o servidor tem; a cada chegada (a leitura e o
//! "Salvar" aceito, a `geracao`) os campos voltam a ele e os segredos digitados saem. O "Salvar"
//! liga só com alguma mudança (o `alteracao` do modelo, conferido a cada tecla).

use aylis::prelude::*;
use conversa_modelo::parametros::{
    AlteracaoDosParametros, MudancaDoToken, ParametrosDoSistema, SegredosDigitados, alteracao, dias_do_texto,
};

use super::{EstadoDoSistema, SistemaViewModel};
use crate::generated::{FrmSistema, FrmSistemaComponents};
use crate::telas::Ponte;

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: SistemaViewModel,
    _ponte: Ponte,
}

/// O Sistema embutido no `pai`, se está.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmSistemaComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmSistema::components_of(ui, form))
}

/// Embute o Sistema no `pai` (a aba Sistema das Configurações), se ainda não está. Sem o núcleo,
/// nada.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId) {
    if embutido(ui, pai).is_some() {
        return;
    }
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let c = match FrmSistema::create_in(ui, pai) {
        Ok(c) => c,
        Err(erro) => {
            tracing::error!(%erro, "o Sistema não entrou nas Configurações");
            return;
        }
    };
    c.form.set_align(ui, "client");
    let vm = SistemaViewModel::new(nucleo.clone());
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado_no_form(vm.estado(), FrmSistema::mostrar);
    let estado = vm.estado().borrow().clone();
    ui.with_form::<FrmSistema>(form, move |frm, ui| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
        frm.mostrar(ui, estado);
    });
}

/// Libera o Sistema embutido no `pai` (a aba saiu): os campos, a chave digitada e a ponte caem
/// com o form.
pub fn tirar_de(ui: &mut Ui, pai: ComponentId) {
    if let Some(c) = embutido(ui, pai) {
        ui.free(c.form.id);
    }
}

/// Um aviso no quadro do pé: o de erro no vermelho de fundo, o "Configurações salvas." no verde.
fn mostrar_o_aviso(ui: &mut Ui, c: &FrmSistemaComponents, aviso: Option<(bool, String)>) {
    c.pnlAvisoSistema.set_visible(ui, aviso.is_some());
    if let Some((ok, texto)) = aviso {
        c.pnlAvisoSistema
            .set_fill(ui, if ok { "success_soft" } else { "danger_soft" });
        c.lblAvisoSistema
            .set_text_color(ui, if ok { "texto_primario" } else { "erro" });
        c.lblAvisoSistema.set_text(ui, texto);
    }
}

impl FrmSistema {
    /// O estado do ViewModel na tela.
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoSistema) {
        let Some(c) = FrmSistema::components_of(ui, self.form.id) else {
            return;
        };
        let com_campos = estado.parametros.is_some();
        c.lblCarregandoSistema.set_visible(ui, estado.carregando);
        c.scrSistema.set_visible(ui, com_campos);
        // Sem os parâmetros, o erro da leitura no lugar dos campos.
        let erro_da_leitura = (!estado.carregando && !com_campos).then(|| estado.erro.clone().unwrap_or_default());
        c.pnlErroCarregarSistema.set_visible(ui, erro_da_leitura.is_some());
        c.lblErroCarregarSistema
            .set_text(ui, erro_da_leitura.unwrap_or_default());
        if let Some(parametros) = &estado.parametros
            && self.data.geracao != estado.geracao
        {
            self.data.geracao = estado.geracao;
            self.data.original = Some(parametros.clone());
            preencher(ui, &c, parametros);
            self.limpar_os_segredos(ui, &c);
        }
        self.data.salvando = estado.salvando;
        let aviso = match (&estado.erro, estado.salvo) {
            (Some(erro), _) if com_campos => Some((false, erro.clone())),
            (None, true) => Some((true, aylis::tr("Configurações salvas."))),
            _ => None,
        };
        mostrar_o_aviso(ui, &c, aviso);
        self.conferir_o_salvar(ui);
        ui.invalidate();
    }

    /// Os segredos digitados saem (a resposta do servidor chegou): a chave e os tokens em branco.
    fn limpar_os_segredos(&mut self, ui: &mut Ui, c: &FrmSistemaComponents) {
        c.memChaveFcm.set_text(ui, "");
        if let Some(original) = &self.data.original {
            c.lblSituacaoChaveFcm.set_text(
                ui,
                if original.fcm_chave_configurada {
                    aylis::tr("(configurada)")
                } else {
                    aylis::tr("(não configurada)")
                },
            );
            c.lblSituacaoChaveFcm.set_text_color(
                ui,
                if original.fcm_chave_configurada {
                    "online"
                } else {
                    "ausente"
                },
            );
            c.memChaveFcm.set_placeholder(
                ui,
                if original.fcm_chave_configurada {
                    aylis::tr("Deixe em branco para manter a atual")
                } else {
                    "-----BEGIN PRIVATE KEY-----...".to_owned()
                },
            );
        }
    }

    /// Os dias das gravações digitados estão fora de 0 a 36500.
    pub(crate) fn dias_invalidos(&self, ui: &Ui) -> bool {
        FrmSistema::components_of(ui, self.form.id)
            .is_some_and(|c| dias_do_texto(&c.edtGravacaoDias.text(ui)).is_none())
    }

    /// Os campos da tela, sobre o que o servidor tem (`None` sem os parâmetros ou com os dias
    /// inválidos).
    pub(crate) fn campos(&self, ui: &Ui) -> Option<ParametrosDoSistema> {
        let original = self.data.original.as_ref()?;
        let c = FrmSistema::components_of(ui, self.form.id)?;
        let dias = dias_do_texto(&c.edtGravacaoDias.text(ui))?;
        Some(ParametrosDoSistema {
            cadastro_aberto: c.chkCadastroAberto.checked(ui),
            fcm_project_id: c.edtFcmProjeto.text(ui),
            fcm_client_email: c.edtFcmEmail.text(ui),
            turn_forcar_relay: c.chkForcarRelay.checked(ui),
            gravacao_dias: dias,
            transcritor_url: c.edtTranscritorUrl.text(ui),
            transcritor_idioma: c.edtTranscritorIdioma.text(ui),
            ..original.clone()
        })
    }

    /// Os segredos digitados (a chave do Firebase; os tokens da IA são da 8.17).
    pub(crate) fn segredos(&self, ui: &Ui) -> SegredosDigitados {
        let Some(c) = FrmSistema::components_of(ui, self.form.id) else {
            return SegredosDigitados::default();
        };
        SegredosDigitados {
            chave_fcm: c.memChaveFcm.text(ui),
            token_ia: MudancaDoToken::Manter,
            token_embeddings: MudancaDoToken::Manter,
        }
    }

    /// O que o "Salvar" mandaria agora (`None`: os dias inválidos ou sem os parâmetros).
    pub(crate) fn alteracao_da_tela(&self, ui: &Ui) -> Option<AlteracaoDosParametros> {
        let original = self.data.original.as_ref()?;
        let tela = self.campos(ui)?;
        Some(alteracao(original, &tela, &self.segredos(ui)))
    }

    /// O "Salvar" liga só com alguma mudança (ou com os dias inválidos, para dizer por quê).
    pub(crate) fn conferir_o_salvar(&mut self, ui: &mut Ui) {
        let Some(c) = FrmSistema::components_of(ui, self.form.id) else {
            return;
        };
        let pode = !self.data.salvando
            && self.data.original.is_some()
            && (self.dias_invalidos(ui) || self.alteracao_da_tela(ui).is_some_and(|a| !a.vazia()));
        c.btnSalvarSistema.set_enabled(ui, pode);
        c.btnSalvarSistema.set_text(
            ui,
            if self.data.salvando {
                aylis::tr("Salvando...")
            } else {
                aylis::tr("Salvar")
            },
        );
    }

    /// "Salvar": só o que mudou vai; os dias inválidos, o aviso.
    pub(crate) fn salvar(&mut self, ui: &mut Ui) {
        let Some(c) = FrmSistema::components_of(ui, self.form.id) else {
            return;
        };
        if self.dias_invalidos(ui) {
            mostrar_o_aviso(ui, &c, Some((false, aylis::tr("Informe de 0 a 36500 dias."))));
            return;
        }
        let (Some(alteracao), Some(tela)) = (self.alteracao_da_tela(ui), &self.data.tela) else {
            return;
        };
        tela.vm.salvar(alteracao);
        // Na hora, sem esperar a ponte: o botão desligado com o "Salvando...".
        let estado = tela.vm.estado().borrow().clone();
        self.mostrar(ui, estado);
    }

    /// Um campo mudou. Só a mudança de verdade tira o "Configurações salvas.": o `on_change` que
    /// volta dos campos repostos pelo código (iguais ao servidor) não.
    pub(crate) fn mexeu(&mut self, ui: &mut Ui) {
        let mudou = self.dias_invalidos(ui) || self.alteracao_da_tela(ui).is_some_and(|a| !a.vazia());
        if let Some(tela) = self.data.tela.as_ref().filter(|_| mudou) {
            tela.vm.mexeu();
        }
        self.conferir_o_salvar(ui);
    }
}

/// Os campos com o que o servidor tem.
fn preencher(ui: &mut Ui, c: &FrmSistemaComponents, p: &ParametrosDoSistema) {
    c.chkCadastroAberto.set_checked(ui, p.cadastro_aberto);
    c.edtFcmProjeto.set_text(ui, p.fcm_project_id.as_str());
    c.edtFcmEmail.set_text(ui, p.fcm_client_email.as_str());
    c.chkForcarRelay.set_checked(ui, p.turn_forcar_relay);
    c.edtGravacaoDias.set_text(ui, p.gravacao_dias.to_string());
    c.edtTranscritorUrl.set_text(ui, p.transcritor_url.as_str());
    c.edtTranscritorIdioma.set_text(ui, p.transcritor_idioma.as_str());
    let bucket = if p.s3_bucket.is_empty() {
        aylis::tr("(vazio)")
    } else {
        p.s3_bucket.clone()
    };
    c.lblBucketSistema.set_text(
        ui,
        aylis::tr_with("Bucket dos anexos: <b>{0}</b>", &[&escapar(&bucket)]),
    );
}

/// O texto do servidor numa `Label` com `markup`: os sinais do markup viram texto.
fn escapar(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

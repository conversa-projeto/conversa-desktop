//! O Sistema no form (`forms/configuracoes/sistema.json`, o `frmSistema`), embutido na aba
//! Administração › Sistema das Configurações a cada vez que ela aparece e liberado quando ela sai
//! (a outra aba, a outra seção da barra, o fim da sessão): a chave digitada não fica num campo
//! escondido, e os parâmetros são lidos de novo a cada vez, como o web. Os handlers ficam no
//! `src/forms/configuracoes/sistema.rs`.
//!
//! Os campos são da tela: o ViewModel só diz o que o servidor tem; a cada chegada (a leitura e o
//! "Salvar" aceito, a `geracao`) os campos voltam a ele e os segredos digitados saem. O "Salvar"
//! liga só com alguma mudança (o `alteracao` do modelo, conferido a cada tecla).
//!
//! As abas Sistema e Inteligência artificial (8.17) embutem o mesmo form, cada uma com a parte
//! dela ([`ParteDoSistema`]): trocar de uma para a outra refaz o form e lê de novo, como os dois
//! componentes do web. Os tokens digitados ficam só no campo (de senha) até a resposta.

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_modelo::parametros::{
    AlteracaoDosParametros, MudancaDoToken, ParametrosDoSistema, ResultadoDoTeste, SegredosDigitados, alteracao,
    dias_do_texto, teste_da_ia, teste_dos_embeddings,
};

use super::{EstadoDoSistema, ParteDoSistema, SistemaViewModel};
use crate::generated::{Button, Edit, FrmSistema, FrmSistemaComponents, Label};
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

/// Embute o Sistema no `pai` com a `parte` (a aba Sistema ou a Inteligência artificial das
/// Configurações), se ainda não está com ela. Sem o núcleo, nada.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId, parte: ParteDoSistema) {
    if let Some(c) = embutido(ui, pai) {
        if c.lytParteIa.visible(ui) == (parte == ParteDoSistema::Ia) {
            return;
        }
        // A outra parte: o form sai (com o que foi digitado) e entra de novo.
        ui.free(c.form.id);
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
    c.form.set_align(ui, Align::Client);
    let vm = SistemaViewModel::new(nucleo.clone());
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado_no_form(vm.estado(), FrmSistema::mostrar);
    let estado = vm.estado().borrow().clone();
    ui.with_form::<FrmSistema>(form, move |frm, ui| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
        frm.data.parte = parte;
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
            .set_fill(ui, ColorRef::token(if ok { "success_soft" } else { "danger_soft" }));
        c.lblAvisoSistema
            .set_text_color(ui, ColorRef::token(if ok { "texto_primario" } else { "erro" }));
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
        c.lytParteGeral
            .set_visible(ui, self.data.parte == ParteDoSistema::Geral);
        c.lytParteIa.set_visible(ui, self.data.parte == ParteDoSistema::Ia);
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
        mostrar_o_teste(ui, c.lblResultadoIa, estado.teste_ia.as_ref());
        mostrar_o_teste(ui, c.lblResultadoEmbeddings, estado.teste_embeddings.as_ref());
        self.data.testando = (estado.testando_ia, estado.testando_embeddings);
        self.conferir_o_salvar(ui);
        ui.invalidate();
    }

    /// Os segredos digitados saem (a resposta do servidor chegou): a chave e os tokens em branco.
    fn limpar_os_segredos(&mut self, ui: &mut Ui, c: &FrmSistemaComponents) {
        c.memChaveFcm.set_text(ui, "");
        c.edtTokenIa.set_text(ui, "");
        c.edtTokenEmbeddings.set_text(ui, "");
        self.data.remover_token_ia = false;
        self.data.remover_token_embeddings = false;
        self.pintar_os_tokens(ui, c);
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
                ColorRef::token(if original.fcm_chave_configurada {
                    "online"
                } else {
                    "ausente"
                }),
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
            ..self.campos_da_ia(ui, &c, original)
        })
    }

    /// Os campos da IA sobre o `original` (os testes não dependem dos dias das gravações).
    fn campos_da_ia(&self, ui: &Ui, c: &FrmSistemaComponents, original: &ParametrosDoSistema) -> ParametrosDoSistema {
        ParametrosDoSistema {
            ia_url: c.edtIaUrl.text(ui),
            ia_modelo: c.edtIaModelo.text(ui),
            ia_modelo_embeddings: c.edtModeloEmbeddings.text(ui),
            ia_embeddings_url: c.edtEmbeddingsUrl.text(ui),
            ..original.clone()
        }
    }

    /// Os segredos digitados: a chave do Firebase e os dois tokens (o digitado vale mais que o
    /// "Remover o token").
    pub(crate) fn segredos(&self, ui: &Ui) -> SegredosDigitados {
        let Some(c) = FrmSistema::components_of(ui, self.form.id) else {
            return SegredosDigitados::default();
        };
        SegredosDigitados {
            chave_fcm: c.memChaveFcm.text(ui),
            token_ia: MudancaDoToken::da_tela(&c.edtTokenIa.text(ui), self.data.remover_token_ia),
            token_embeddings: MudancaDoToken::da_tela(
                &c.edtTokenEmbeddings.text(ui),
                self.data.remover_token_embeddings,
            ),
        }
    }

    /// Os rótulos dos dois tokens ("(configurado)", "(será removido)" ou "(sem token)"), as dicas
    /// dos campos e o "Remover o token"/"Manter o token" (só com o token salvo). O token dos
    /// embeddings só aparece com o endereço próprio.
    fn pintar_os_tokens(&self, ui: &mut Ui, c: &FrmSistemaComponents) {
        let Some(original) = &self.data.original else {
            return;
        };
        pintar_o_token(
            ui,
            (c.lblSituacaoTokenIa, c.edtTokenIa, c.btnRemoverTokenIa),
            original.ia_token_configurado,
            self.data.remover_token_ia,
            aylis::tr("Só se o servidor pedir (Ollama não pede)"),
        );
        pintar_o_token(
            ui,
            (
                c.lblSituacaoTokenEmbeddings,
                c.edtTokenEmbeddings,
                c.btnRemoverTokenEmbeddings,
            ),
            original.ia_embeddings_token_configurado,
            self.data.remover_token_embeddings,
            aylis::tr("Só se o servidor pedir"),
        );
        c.lytTokenEmbeddings
            .set_visible(ui, !c.edtEmbeddingsUrl.text(ui).trim().is_empty());
    }

    /// "Remover o token" / "Manter o token" (`embeddings`: o do servidor de embeddings): o campo
    /// fica em branco e o "Salvar" confere de novo.
    pub(crate) fn alternar_o_remover(&mut self, ui: &mut Ui, embeddings: bool) {
        let Some(c) = FrmSistema::components_of(ui, self.form.id) else {
            return;
        };
        if embeddings {
            self.data.remover_token_embeddings = !self.data.remover_token_embeddings;
            c.edtTokenEmbeddings.set_text(ui, "");
        } else {
            self.data.remover_token_ia = !self.data.remover_token_ia;
            c.edtTokenIa.set_text(ui, "");
        }
        self.mexeu(ui);
    }

    /// "Testar conexão" com o que está na tela (`embeddings`: "Testar embeddings").
    pub(crate) fn testar(&mut self, ui: &mut Ui, embeddings: bool) {
        let (Some(c), Some(original), Some(tela)) = (
            FrmSistema::components_of(ui, self.form.id),
            self.data.original.as_ref(),
            self.data.tela.as_ref(),
        ) else {
            return;
        };
        let campos = self.campos_da_ia(ui, &c, original);
        let (token_ia, token_embeddings) = (c.edtTokenIa.text(ui), c.edtTokenEmbeddings.text(ui));
        if embeddings {
            if let Some(teste) = teste_dos_embeddings(&campos, &token_ia, &token_embeddings) {
                tela.vm.testar_embeddings(teste);
            }
        } else if let Some(teste) = teste_da_ia(&campos, &token_ia) {
            tela.vm.testar_ia(teste);
        }
        let estado = tela.vm.estado().borrow().clone();
        self.mostrar(ui, estado);
    }

    /// Os botões dos testes: ligados com o que o teste pede, e "Testando..." com ele indo.
    fn conferir_os_testes(&self, ui: &mut Ui, c: &FrmSistemaComponents) {
        let Some(original) = &self.data.original else {
            c.btnTestarIa.set_enabled(ui, false);
            c.btnTestarEmbeddings.set_enabled(ui, false);
            return;
        };
        let campos = self.campos_da_ia(ui, c, original);
        let (testando_ia, testando_embeddings) = self.data.testando;
        c.btnTestarIa
            .set_enabled(ui, !testando_ia && teste_da_ia(&campos, "").is_some());
        c.btnTestarIa.set_text(
            ui,
            if testando_ia {
                aylis::tr("Testando...")
            } else {
                aylis::tr("Testar conexão")
            },
        );
        c.btnTestarEmbeddings.set_enabled(
            ui,
            !testando_embeddings && teste_dos_embeddings(&campos, "", "").is_some(),
        );
        c.btnTestarEmbeddings.set_text(
            ui,
            if testando_embeddings {
                aylis::tr("Testando...")
            } else {
                aylis::tr("Testar embeddings")
            },
        );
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
        self.pintar_os_tokens(ui, &c);
        self.conferir_os_testes(ui, &c);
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

/// Um token: o rótulo da situação (verde com ele salvo), a dica do campo e o botão de remover
/// (só com ele salvo).
fn pintar_o_token(
    ui: &mut Ui,
    (situacao, campo, remover): (Label, Edit, Button),
    configurado: bool,
    vai_remover: bool,
    dica_sem_token: String,
) {
    let texto = match (configurado, vai_remover) {
        (true, true) => aylis::tr("(será removido)"),
        (true, false) => aylis::tr("(configurado)"),
        (false, _) => aylis::tr("(sem token)"),
    };
    situacao.set_text(ui, texto);
    situacao.set_text_color(
        ui,
        ColorRef::token(if configurado { "online" } else { "texto_secundario" }),
    );
    campo.set_placeholder(
        ui,
        if configurado {
            aylis::tr("Deixe em branco para manter o atual")
        } else {
            dica_sem_token
        },
    );
    remover.set_visible(ui, configurado);
    remover.set_text(
        ui,
        if vai_remover {
            aylis::tr("Manter o token")
        } else {
            aylis::tr("Remover o token")
        },
    );
}

/// O resultado de um teste: "Funcionando (…)" no verde, o erro no vermelho; sem teste, nada.
fn mostrar_o_teste(ui: &mut Ui, rotulo: Label, resultado: Option<&ResultadoDoTeste>) {
    rotulo.set_visible(ui, resultado.is_some());
    let Some(resultado) = resultado else {
        return;
    };
    let (ok, texto) = match resultado {
        ResultadoDoTeste::IaFuncionando { segundos, resposta } => (
            true,
            aylis::tr_with("Funcionando ({0} s): \"{1}\"", &[&com_virgula(*segundos), resposta]),
        ),
        ResultadoDoTeste::EmbeddingsFuncionando { segundos, dimensoes } => (
            true,
            aylis::tr_with(
                "Funcionando ({0} s): vetores de {1} dimensões",
                &[&com_virgula(*segundos), &dimensoes.to_string()],
            ),
        ),
        ResultadoDoTeste::Falhou(erro) => (false, erro.clone()),
    };
    rotulo.set_text_color(ui, ColorRef::token(if ok { "online" } else { "erro" }));
    rotulo.set_text(ui, texto);
}

/// Os segundos com uma casa e a vírgula do pt-BR.
fn com_virgula(segundos: f64) -> String {
    format!("{segundos:.1}").replace('.', ",")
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
    c.edtIaUrl.set_text(ui, p.ia_url.as_str());
    c.edtIaModelo.set_text(ui, p.ia_modelo.as_str());
    c.edtEmbeddingsUrl.set_text(ui, p.ia_embeddings_url.as_str());
    c.edtModeloEmbeddings.set_text(ui, p.ia_modelo_embeddings.as_str());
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

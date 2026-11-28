//! O assistente do servidor no form (`forms/servidor/servidor.json`): abrir o `frmServidor` modal
//! e mostrar nele o estado e os eventos do [`super::ServidorViewModel`]. Os handlers ficam no
//! `src/forms/servidor.rs` (o arquivo que a IDE liga ao form).

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;

use super::{EstadoDoServidor, EventoDoServidor};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::generated::FrmServidor;
use crate::mensagens;

/// Abre o assistente, modal. `ao_fechar(ui, salvo)` roda quando ele fecha: `salvo` se o endereço
/// foi gravado; fechar pelo X ou pelo Esc é `false`.
pub fn abrir_assistente(
    ui: &mut Ui,
    ao_fechar: impl FnOnce(&mut Ui, bool) + 'static,
) -> Result<ComponentId, aylis::Error> {
    let form = ui.create_form_instance("frmServidor")?;
    ui.show_modal(form, move |ui, resultado| {
        // Liberar o form derruba o `Data` e, com ele, a ponte.
        ui.free(form);
        ao_fechar(ui, resultado == ModalResult::Ok);
    })?;
    Ok(form)
}

impl FrmServidor {
    /// O estado do ViewModel na tela (a ponte chama, na thread da tela).
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoServidor) {
        let normalizado = match &estado.normalizado {
            Some(base) => aylis::tr_with("Será usado: {0}", &[base]),
            None => String::new(),
        };
        self.lblNormalizado.set_text(ui, normalizado);

        let livre = !estado.ocupado();
        self.edtEndereco.set_enabled(ui, livre);
        self.btnTestar.set_enabled(ui, livre);
        self.btnSalvar.set_enabled(ui, livre);
        let testar = if estado.testando {
            ui.tr("Testando...")
        } else {
            ui.tr("Testar conexão")
        };
        self.btnTestar.set_text(ui, testar);
        let salvar = if estado.salvando {
            ui.tr("Salvando...")
        } else {
            ui.tr("Salvar")
        };
        self.btnSalvar.set_text(ui, salvar);

        let (mut aviso, erro) = match &estado.aviso {
            Some(aviso) => mensagens::aviso_do_servidor(aviso),
            None => (String::new(), false),
        };
        if let Some(impressao) = &estado.impressao_fixada
            && !erro
        {
            aviso.push_str("\n\n");
            aviso.push_str(&aylis::tr_with(
                "Certificado aceito por impressão digital (SHA-256): {0}",
                &[impressao],
            ));
        }
        self.lblAviso.set_text(ui, aviso);
        self.lblAviso
            .set_color(ui, ColorRef::token(if erro { "erro" } else { "texto_primario" }));
    }

    /// Salvo: o assistente fecha. Trocar de servidor com uma conta aberta é o "Sair da conta"
    /// (TODO 2.4); no primeiro uso não há conta.
    pub(crate) fn ao_evento(&mut self, ui: &mut Ui, evento: EventoDoServidor) {
        match evento {
            EventoDoServidor::Salvo(_) => ui.set_modal_result(self.form.id, ModalResult::Ok),
            EventoDoServidor::ConfiarNoCertificado {
                host,
                impressao,
                salvar,
            } => {
                let confirmacao = Confirmacao::new(
                    aylis::tr("Confiar neste certificado?"),
                    aylis::tr_with(
                        "O certificado de {0} não foi emitido por uma autoridade em que este computador confia. Confie só se você reconhece este servidor.\n\nImpressão digital (SHA-256):\n{1}",
                        &[&host, &impressao],
                    ),
                )
                .confirmar_com(aylis::tr("Confiar"));
                let form = self.form.id;
                let aberto = dialogos::confirmar(ui, confirmacao, move |ui, sim| {
                    if sim {
                        ui.with_form::<FrmServidor>(form, move |frm, _ui| {
                            if let Some(vm) = frm.vm() {
                                vm.confiar(&host, &impressao, salvar);
                            }
                        });
                    }
                });
                if let Err(erro) = aberto {
                    tracing::warn!(%erro, "a pergunta do certificado não abriu");
                }
            }
            EventoDoServidor::CertificadoMudou { host } => {
                let confirmacao = Confirmacao::new(
                    aylis::tr("O certificado mudou"),
                    aylis::tr_with(
                        "O certificado de {0} não é o que foi aceito neste computador. Se o certificado do servidor foi trocado de propósito, esqueça o guardado e teste de novo.",
                        &[&host],
                    ),
                )
                .confirmar_com(aylis::tr("Esquecer este certificado"))
                .perigosa();
                let form = self.form.id;
                let aberto = dialogos::confirmar(ui, confirmacao, move |ui, sim| {
                    if sim {
                        ui.with_form::<FrmServidor>(form, move |frm, _ui| {
                            if let Some(vm) = frm.vm() {
                                vm.esquecer_certificado(&host);
                            }
                        });
                    }
                });
                if let Err(erro) = aberto {
                    tracing::warn!(%erro, "a pergunta do certificado que mudou não abriu");
                }
            }
        }
    }
}

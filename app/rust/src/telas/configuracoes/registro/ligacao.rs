//! O "Registro do app" no form (`forms/configuracoes/registro.json`, o `frmRegistroDoApp`),
//! embutido na aba Registro das Configurações na primeira vez que ela aparece, e lido de novo a
//! cada vez. Os handlers ficam no `src/forms/configuracoes/registro.rs`.
//!
//! - **A leitura** e o **apagar** vão ao disco fora da thread da tela (o `spawn_blocking` do
//!   núcleo); a volta é pelo `Poster`, e a leitura velha (outra mais nova saiu depois) não entra.
//! - **"Abrir pasta"** pede ao sistema pelo `AppLink::open_app` do Aylis (o `LinkService` da
//!   plataforma: o Explorer no app; o falso nos testes).
//! - **"Copiar diagnóstico"** põe o texto do [`diagnostico`](super::diagnostico) na área de
//!   transferência pelo `ClipboardService` da plataforma (a do Windows no app; a falsa nos
//!   testes). Sem o serviço, o aviso diz.
//! - **"Apagar o registro"** confirma antes (a variante perigo do `frmConfirmacao`).

use aylis::controls::{AppLink, VirtualList};
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_registro::{EntradaDoRegistro, Registro};

use super::{
    CabecalhoDoDiagnostico, LeituraDoRegistro, dia_curto, diagnostico, ler, linhas_da_entrada, tamanho_legivel,
    texto_da_entrada, visiveis,
};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::generated::{FrmRegistroDoApp, FrmRegistroDoAppComponents, Label, Panel};

/// A altura de uma linha de texto da entrada (a fonte fixa de 12) e o espaço em volta.
const ALTURA_DA_LINHA: f32 = 16.0;
const ESPACO_DA_ENTRADA: f32 = 12.0;
/// A entrada mais alta (uma pilha comprida fica cortada; a pasta tem tudo).
const LINHAS_NO_MAXIMO: usize = 40;

/// Embute o registro no `pai` (a aba Registro das Configurações), se ainda não está, e o lê.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId) {
    let form = match embutido(ui, pai) {
        Some(c) => c.form.id,
        None => match FrmRegistroDoApp::create_in(ui, pai) {
            Ok(c) => {
                c.form.set_align(ui, aylis::prelude::Align::Client);
                c.form.id
            }
            Err(erro) => {
                tracing::error!(%erro, "o registro do app não entrou nas Configurações");
                return;
            }
        },
    };
    ui.with_form::<FrmRegistroDoApp>(form, |frm, ui| frm.carregar(ui));
}

/// O registro embutido no `pai`, se já entrou.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmRegistroDoAppComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmRegistroDoApp::components_of(ui, form))
}

fn registro(ui: &Ui) -> Option<Registro> {
    crate::telas::nucleo(ui).and_then(|nucleo| nucleo.registro().cloned())
}

/// O que a leitura traz para a tela (do disco e do sistema, fora da thread da tela).
struct Lido {
    leitura: LeituraDoRegistro,
    cabecalho: CabecalhoDoDiagnostico,
}

impl FrmRegistroDoApp {
    /// Lê o registro de novo (fora da thread da tela) e mostra.
    pub(crate) fn carregar(&mut self, ui: &mut Ui) {
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        let form = self.form.id;
        let (Some(nucleo), Some(registro)) = (crate::telas::nucleo(ui), registro(ui)) else {
            // Sem o registro (não ligou no começo do app): nada a mostrar.
            self.data.leitura = LeituraDoRegistro::default();
            self.mostrar(ui);
            return;
        };
        let servidor = nucleo.servidor().atual().map(|s| s.to_string()).unwrap_or_default();
        let poster = ui.poster();
        nucleo.rt().spawn_blocking(move || {
            // O que está na fila vai ao arquivo antes de ler (a tela mostra até agora).
            registro.descarregar();
            let leitura = ler(registro.arquivos(), registro.sigilo());
            let sistema = conversa_sistema::computador::descricao();
            let cabecalho = CabecalhoDoDiagnostico {
                versao: env!("CARGO_PKG_VERSION").to_owned(),
                sistema: format!("{} {}", sistema.plataforma, sistema.versao_so)
                    .trim()
                    .to_owned(),
                servidor,
            };
            let lido = Lido { leitura, cabecalho };
            poster.post(move |ui| {
                ui.with_form::<FrmRegistroDoApp>(form, move |frm, ui| {
                    if frm.data.geracao != geracao {
                        return;
                    }
                    frm.data.leitura = lido.leitura;
                    frm.data.cabecalho = lido.cabecalho;
                    frm.mostrar(ui);
                });
            });
        });
    }

    /// O "Só avisos e erros" ligado ou desligado.
    pub(crate) fn filtrar(&mut self, ui: &mut Ui, so_problemas: bool) {
        self.data.so_problemas = so_problemas;
        self.mostrar(ui);
    }

    /// Mostra a leitura: o período, as entradas do filtro (ou o vazio) e os botões.
    pub(crate) fn mostrar(&mut self, ui: &mut Ui) {
        let Some(c) = FrmRegistroDoApp::components_of(ui, self.form.id) else {
            return;
        };
        let leitura = &self.data.leitura;
        match leitura.desde {
            Some(desde) => {
                c.lblDesdeRegistro.set_visible(ui, true);
                c.lblDesdeRegistro.set_text(
                    ui,
                    aylis::tr_with(
                        "Desde {0} · {1}",
                        &[&dia_curto(desde), &tamanho_legivel(leitura.tamanho)],
                    ),
                );
            }
            None => c.lblDesdeRegistro.set_visible(ui, false),
        }
        c.btnSoProblemas.set_checked(ui, self.data.so_problemas);
        let tem_entradas = !leitura.entradas.is_empty();
        let com_registro = registro(ui).is_some();
        c.btnAbrirPastaRegistro.set_enabled(ui, com_registro);
        c.btnCopiarDiagnostico.set_enabled(ui, com_registro);
        c.btnApagarRegistro.set_enabled(ui, tem_entradas);
        c.lblUltimasRegistro.set_visible(ui, tem_entradas);
        self.data.visiveis = visiveis(&leitura.entradas, self.data.so_problemas);
        let com_lista = !self.data.visiveis.is_empty();
        c.lblRegistroVazio.set_visible(ui, !com_lista);
        c.lstRegistro.set_visible(ui, com_lista);
        // A altura de cada linha, na ordem: [40, 28, 28].
        let tamanhos: Vec<f64> = self
            .data
            .visiveis
            .iter()
            .map(|entrada| f64::from(altura_da_entrada(entrada)))
            .collect();
        c.lstRegistro.set_sizes(ui, &tamanhos);
        c.lstRegistro
            .set_item_count(ui, i64::try_from(self.data.visiveis.len()).unwrap_or(i64::MAX));
        VirtualList::refresh(ui, c.lstRegistro.id);
        ui.invalidate();
    }

    /// "Copiar diagnóstico": o texto, sem os segredos, na área de transferência.
    pub(crate) fn copiar_o_diagnostico(&mut self, ui: &mut Ui) {
        let sigilo = registro(ui).map(|r| r.sigilo().clone()).unwrap_or_default();
        let texto = diagnostico(
            &self.data.cabecalho,
            &self.data.leitura,
            self.data.so_problemas,
            &sigilo,
        );
        let copiou = match ui.services_mut().clipboard.as_mut() {
            Some(area) => {
                area.set_text(&texto);
                true
            }
            None => false,
        };
        // Só o fato (o texto já está na área).
        tracing::info!(copiou, "a pessoa copiou o diagnóstico do registro");
        if copiou {
            self.avisar(ui, aylis::tr("O diagnóstico foi copiado."), false);
        } else {
            self.avisar(ui, aylis::tr("Não foi possível copiar o diagnóstico."), true);
        }
    }

    /// "Abrir pasta": a pasta do registro no Explorer.
    pub(crate) fn abrir_a_pasta(&mut self, ui: &mut Ui) {
        let Some(registro) = registro(ui) else {
            return;
        };
        let pasta = registro.arquivos().pasta().to_string_lossy().into_owned();
        // O motivo do sistema traz o caminho (com o nome do usuário): não vai ao registro.
        if AppLink::open_app(ui, &pasta).is_err() {
            tracing::info!("o sistema não abriu a pasta do registro");
            self.avisar(ui, aylis::tr("Não foi possível abrir a pasta do registro."), true);
        } else {
            self.esconder_o_aviso(ui);
        }
    }

    /// "Apagar o registro": confirma e apaga tudo (fora da thread da tela); depois, lê de novo.
    pub(crate) fn apagar(&mut self, ui: &mut Ui) {
        let form = self.form.id;
        let confirmacao = Confirmacao::new(
            aylis::tr("Apagar o registro"),
            aylis::tr("Apagar todo o registro deste computador? Não dá para desfazer."),
        )
        .confirmar_com(aylis::tr("Apagar"))
        .perigosa();
        let aberto = dialogos::confirmar(ui, confirmacao, move |ui, sim| {
            if !sim {
                return;
            }
            let (Some(nucleo), Some(registro)) = (crate::telas::nucleo(ui), registro(ui)) else {
                return;
            };
            let poster = ui.poster();
            nucleo.rt().spawn_blocking(move || {
                registro.descarregar();
                registro.arquivos().apagar_tudo();
                tracing::info!("a pessoa apagou o registro do app");
                poster.post(move |ui| {
                    ui.with_form::<FrmRegistroDoApp>(form, |frm, ui| {
                        frm.esconder_o_aviso(ui);
                        frm.carregar(ui);
                    });
                });
            });
        });
        if let Err(erro) = aberto {
            tracing::warn!(%erro, "a confirmação de apagar o registro não abriu");
        }
    }

    fn avisar(&mut self, ui: &mut Ui, texto: String, erro: bool) {
        self.lblAvisoRegistro.set_visible(ui, true);
        self.lblAvisoRegistro.set_text(ui, texto);
        self.lblAvisoRegistro
            .set_text_color(ui, ColorRef::token(if erro { "erro" } else { "texto_secundario" }));
        ui.invalidate();
    }

    fn esconder_o_aviso(&mut self, ui: &mut Ui) {
        self.lblAvisoRegistro.set_visible(ui, false);
    }
}

/// A altura da linha da entrada na lista: uma linha de texto por linha da entrada (a pilha de um
/// erro), até [`LINHAS_NO_MAXIMO`].
fn altura_da_entrada(entrada: &EntradaDoRegistro) -> f32 {
    let linhas = linhas_da_entrada(entrada).min(LINHAS_NO_MAXIMO);
    // Até 40: cabe num f32 sem perda.
    #[allow(clippy::cast_precision_loss, reason = "no máximo 40 linhas")]
    let linhas = linhas as f32;
    linhas * ALTURA_DA_LINHA + ESPACO_DA_ENTRADA
}

/// A cor da faixa do nível (K `LinhaDoRegistro`): erro e falha em vermelho, aviso em âmbar,
/// informação na cor primária; o resto sem faixa.
fn cor_da_faixa(nivel: char) -> &'static str {
    match nivel {
        'E' | 'A' => "erro",
        'W' => "aviso_conexao",
        'I' => "primaria",
        _ => "transparent",
    }
}

/// Preenche a `linha` da lista com a `entrada`.
pub(crate) fn preencher_linha(ui: &mut Ui, linha: ComponentId, entrada: &EntradaDoRegistro) {
    let (Some(faixa), Some(texto)) = (
        ui.find_in(linha, "pnlFaixaRegistro"),
        ui.find_in(linha, "lblEntradaRegistro"),
    ) else {
        tracing::warn!("a linha do registro não tem as peças do modelo");
        return;
    };
    Panel { id: faixa }.set_fill(ui, ColorRef::token(cor_da_faixa(entrada.nivel)));
    // O `&` do texto (as URLs) não vira a letra do atalho do Label.
    Label { id: texto }.set_text(ui, texto_da_entrada(entrada).replace('&', "&&"));
    ui.invalidate();
}

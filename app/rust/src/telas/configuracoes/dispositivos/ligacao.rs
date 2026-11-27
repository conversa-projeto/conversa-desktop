//! O `frmDispositivos` (`forms/configuracoes/dispositivos.json`) embutido nas abas Sessão e
//! periféricos e Permissões do Windows das Configurações, cada uma com a parte dela, a cada vez que
//! aparecem, e liberado quando saem (como o Sistema). Os handlers ficam no
//! `src/forms/configuracoes/dispositivos.rs`.
//!
//! - **A lista** é lida fora da thread da tela (o WASAPI e o Media Foundation levam alguns
//!   milissegundos), ao entrar e no "Atualizar lista" ("Atualizando..." enquanto vai); a leitura
//!   velha não entra. As linhas são as do `conversa_modelo::perifericos::linhas_da_lista`.
//! - **O clique** num periférico (ou o Espaço/Enter nele) o escolhe; no "Padrão do Windows", volta
//!   ao padrão. A escolha vai ao `Nucleo::perifericos` (vale na hora; o disco, fora da tela).
//! - **As permissões** são lidas de novo a cada vez que a parte aparece e no "Conferir de novo"
//!   ("Verificando permissões..." enquanto vai). Os botões abrem a página do Windows.

use aylis::controls::VirtualList;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::perifericos::{LinhaDePeriferico, Periferico, TipoDePeriferico, linhas_da_lista};
use conversa_modelo::permissoes_do_windows::{PermissoesDoWindows, paginas};

use super::{
    EstadoNaTela, ParteDosDispositivos, estado_das_notificacoes, estado_do_aparelho, estilo_da_etiqueta, lista,
    nenhum_do_tipo, texto_da_etiqueta, texto_do_ausente, titulo_do_tipo,
};
use crate::generated::{Badge, FrmDispositivos, FrmDispositivosComponents, Icon, Label, Panel, PanelStyle};

/// A altura do título de cada tipo e a das outras linhas.
const ALTURA_DO_TITULO: f64 = 32.0;
const ALTURA_DA_LINHA: f64 = 44.0;

/// O form embutido no `pai`, se está.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmDispositivosComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmDispositivos::components_of(ui, form))
}

/// Embute o form no `pai` com a `parte` (se já está, troca a parte) e lê de novo.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId, parte: ParteDosDispositivos) {
    let form = match embutido(ui, pai) {
        Some(c) => c.form.id,
        None => match FrmDispositivos::create_in(ui, pai) {
            Ok(c) => {
                c.form.set_align(ui, Align::Client);
                c.form.id
            }
            Err(erro) => {
                tracing::error!(%erro, "os dispositivos não entraram nas Configurações");
                return;
            }
        },
    };
    ui.with_form::<FrmDispositivos>(form, move |frm, ui| frm.mostrar_a_parte(ui, parte));
}

/// Libera o form embutido no `pai` (a aba saiu).
pub fn tirar_de(ui: &mut Ui, pai: ComponentId) {
    if let Some(c) = embutido(ui, pai) {
        ui.free(c.form.id);
    }
}

/// A sessão de agora: a descrição do `PATCH /dispositivo` (2.3), nos limites das colunas.
fn sessao_atual() -> DescricaoDoAparelho {
    conversa_sistema::computador::descricao().nos_limites()
}

impl FrmDispositivos {
    /// Mostra a `parte` e lê o que ela mostra.
    pub(crate) fn mostrar_a_parte(&mut self, ui: &mut Ui, parte: ParteDosDispositivos) {
        self.data.parte = parte;
        self.lytParteSessao
            .set_visible(ui, parte == ParteDosDispositivos::Sessao);
        self.lytPartePermissoes
            .set_visible(ui, parte == ParteDosDispositivos::Permissoes);
        match parte {
            ParteDosDispositivos::Sessao => {
                let sessao = sessao_atual();
                self.lblNomeDoComputador.set_text(ui, sessao.nome.as_str());
                self.lblNomeDoComputador.set_hint(ui, sessao.nome.as_str());
                self.lblModeloDaSessao.set_text(ui, sessao.modelo.as_str());
                self.lblSistemaDaSessao.set_text(ui, sessao.versao_so.as_str());
                self.lblPlataformaDaSessao.set_text(ui, sessao.plataforma.as_str());
                self.atualizar_a_lista(ui);
            }
            ParteDosDispositivos::Permissoes => self.conferir_as_permissoes(ui),
        }
        ui.invalidate();
    }

    /// Lê a lista dos periféricos de novo (fora da thread da tela).
    pub(crate) fn atualizar_a_lista(&mut self, ui: &mut Ui) {
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        let form = self.form.id;
        self.lblCarregandoMidia.set_visible(ui, true);
        self.btnAtualizarLista.set_enabled(ui, false);
        self.btnAtualizarLista.set_text(ui, aylis::tr("Atualizando..."));
        let Some(nucleo) = crate::telas::nucleo(ui) else {
            self.receber_a_lista(ui, Vec::new());
            return;
        };
        let quem = lista(ui);
        let poster = ui.poster();
        nucleo.rt().spawn_blocking(move || {
            let perifericos = quem.listar();
            poster.post(move |ui| {
                ui.with_form::<FrmDispositivos>(form, move |frm, ui| {
                    if frm.data.geracao == geracao {
                        frm.receber_a_lista(ui, perifericos);
                    }
                });
            });
        });
    }

    fn receber_a_lista(&mut self, ui: &mut Ui, perifericos: Vec<Periferico>) {
        tracing::debug!(quantos = perifericos.len(), "a lista dos periféricos chegou");
        self.data.perifericos = perifericos;
        self.lblCarregandoMidia.set_visible(ui, false);
        self.btnAtualizarLista.set_enabled(ui, true);
        self.btnAtualizarLista.set_text(ui, aylis::tr("Atualizar lista"));
        self.refazer_a_lista(ui);
    }

    /// As linhas de agora (a lista e a escolha) na lista da tela.
    pub(crate) fn refazer_a_lista(&mut self, ui: &mut Ui) {
        let escolha = crate::telas::nucleo(ui)
            .map(|nucleo| nucleo.perifericos().escolhidos())
            .unwrap_or_default();
        self.data.linhas = linhas_da_lista(&self.data.perifericos, &escolha);
        let tamanhos: Vec<f64> = self
            .data
            .linhas
            .iter()
            .map(|linha| match linha {
                LinhaDePeriferico::Titulo(_) => ALTURA_DO_TITULO,
                _ => ALTURA_DA_LINHA,
            })
            .collect();
        self.lstPerifericos.set_sizes(ui, &tamanhos);
        self.lstPerifericos
            .set_item_count(ui, i64::try_from(self.data.linhas.len()).unwrap_or(i64::MAX));
        VirtualList::refresh(ui, self.lstPerifericos.id);
        ui.invalidate();
    }

    /// O clique (ou o Espaço/Enter) na linha `indice`: escolhe o periférico, ou o padrão.
    pub(crate) fn escolher_a_linha(&mut self, ui: &mut Ui, indice: usize) {
        let escolha = match self.data.linhas.get(indice) {
            Some(LinhaDePeriferico::PadraoDoWindows { tipo, .. }) => Some((*tipo, None)),
            Some(LinhaDePeriferico::Periferico { indice, .. }) => {
                self.data.perifericos.get(*indice).map(|p| (p.tipo, Some(p.id.clone())))
            }
            _ => None,
        };
        let (Some((tipo, id)), Some(nucleo)) = (escolha, crate::telas::nucleo(ui)) else {
            return;
        };
        nucleo.perifericos().escolher(tipo, id);
        self.refazer_a_lista(ui);
    }

    /// Lê as permissões de novo e mostra.
    pub(crate) fn conferir_as_permissoes(&mut self, ui: &mut Ui) {
        self.lblVerificandoPermissoes.set_visible(ui, true);
        self.lytListaPermissoes.set_visible(ui, false);
        self.btnConferirPermissoes.set_enabled(ui, false);
        let form = self.form.id;
        crate::telas::permissoes::conferir_e(ui, move |ui, permissoes| {
            ui.with_form::<FrmDispositivos>(form, move |frm, ui| frm.mostrar_as_permissoes(ui, permissoes));
        });
    }

    fn mostrar_as_permissoes(&mut self, ui: &mut Ui, permissoes: PermissoesDoWindows) {
        self.lblVerificandoPermissoes.set_visible(ui, false);
        self.lytListaPermissoes.set_visible(ui, true);
        self.btnConferirPermissoes.set_enabled(ui, true);
        let linhas = [
            (
                estado_do_aparelho(permissoes.microfone),
                self.bdgMicrofone,
                self.lblMotivoMicrofone,
            ),
            (
                estado_do_aparelho(permissoes.camera),
                self.bdgCamera,
                self.lblMotivoCamera,
            ),
            (
                estado_das_notificacoes(permissoes.notificacoes),
                self.bdgNotificacoes,
                self.lblMotivoNotificacoes,
            ),
        ];
        for (estado, selo, motivo) in linhas {
            mostrar_o_estado(ui, &estado, selo, motivo);
        }
        ui.invalidate();
    }

    /// Um dos "Abrir no Windows".
    pub(crate) fn abrir_no_windows(&mut self, ui: &mut Ui, sender: ComponentId) {
        let pagina = if sender == self.btnAbrirMicrofone.id {
            paginas::MICROFONE
        } else if sender == self.btnAbrirCamera.id {
            paginas::CAMERA
        } else {
            paginas::NOTIFICACOES
        };
        crate::telas::permissoes::abrir_a_pagina(ui, pagina);
    }
}

fn mostrar_o_estado(ui: &mut Ui, estado: &EstadoNaTela, selo: Badge, motivo: Label) {
    selo.set_text(ui, estado.texto.as_str());
    selo.set_style(ui, estado.estilo);
    motivo.set_visible(ui, !estado.motivo.is_empty());
    motivo.set_text(ui, estado.motivo.as_str());
}

/// As peças de uma linha da lista (as cópias do modelo, pelo acesso tipado).
struct PecasDaLinha {
    titulo: Label,
    nenhum: Label,
    cartao: Panel,
    marca: Icon,
    etiqueta: Badge,
    nome: Label,
}

impl PecasDaLinha {
    fn de(ui: &Ui, frm: &FrmDispositivos, indice: usize) -> Option<Self> {
        let lista = frm.lstPerifericos.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        Some(Self {
            titulo: Label {
                id: parte(frm.lblTituloDoTipo.id)?,
            },
            nenhum: Label {
                id: parte(frm.lblNenhumPeriferico.id)?,
            },
            cartao: Panel {
                id: parte(frm.pnlPeriferico.id)?,
            },
            marca: Icon {
                id: parte(frm.icoEscolhido.id)?,
            },
            etiqueta: Badge {
                id: parte(frm.bdgEtiquetaPeriferico.id)?,
            },
            nome: Label {
                id: parte(frm.lblNomePeriferico.id)?,
            },
        })
    }
}

/// Preenche a linha `indice` (o `on_bind`). O clique é ligado a cada preenchimento: a cópia não leva
/// as closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher_linha(ui: &mut Ui, frm: &FrmDispositivos, indice: usize) {
    let Some(linha) = frm.data.linhas.get(indice).cloned() else {
        return;
    };
    let Some(p) = PecasDaLinha::de(ui, frm, indice) else {
        tracing::warn!("a linha dos periféricos não tem as peças do modelo");
        return;
    };
    let e_cartao = matches!(
        linha,
        LinhaDePeriferico::PadraoDoWindows { .. }
            | LinhaDePeriferico::Periferico { .. }
            | LinhaDePeriferico::Ausente { .. }
    );
    p.titulo.set_visible(ui, matches!(linha, LinhaDePeriferico::Titulo(_)));
    p.nenhum.set_visible(ui, matches!(linha, LinhaDePeriferico::Nenhum(_)));
    p.cartao.set_visible(ui, e_cartao);
    p.etiqueta.set_visible(ui, false);
    match &linha {
        LinhaDePeriferico::Titulo(tipo) => p.titulo.set_text(ui, titulo_do_tipo(*tipo)),
        LinhaDePeriferico::Nenhum(tipo) => p.nenhum.set_text(ui, nenhum_do_tipo(*tipo)),
        LinhaDePeriferico::PadraoDoWindows { tipo, escolhido } => {
            p.nome.set_text(ui, texto_do_padrao(*tipo));
            marcar(ui, &p, *escolhido);
        }
        LinhaDePeriferico::Periferico { indice: i, escolhido } => {
            let Some(periferico) = frm.data.perifericos.get(*i) else {
                return;
            };
            // O `&` do nome não vira a letra do atalho do Label.
            p.nome.set_text(ui, periferico.nome.replace('&', "&&"));
            if let Some(etiqueta) = periferico.etiqueta() {
                p.etiqueta.set_visible(ui, true);
                p.etiqueta.set_text(ui, texto_da_etiqueta(etiqueta));
                p.etiqueta.set_style(ui, estilo_da_etiqueta(etiqueta));
            }
            marcar(ui, &p, *escolhido);
        }
        LinhaDePeriferico::Ausente { id, .. } => {
            p.nome.set_text(ui, texto_do_ausente(id).replace('&', "&&"));
            p.cartao.set_style(ui, PanelStyle::PerifericoAusente);
            p.marca.set_icon(ui, "circle");
            p.marca.set_color(ui, ColorRef::token("texto_terciario"));
        }
    }
    let form = frm.form.id;
    let clicavel = matches!(
        linha,
        LinhaDePeriferico::PadraoDoWindows { .. } | LinhaDePeriferico::Periferico { .. }
    );
    p.cartao.set_cursor(
        ui,
        if clicavel {
            CursorShape::Pointer
        } else {
            CursorShape::Default
        },
    );
    if clicavel {
        ui.on(p.cartao.id, "on_click", move |ui, _, _| escolher(ui, form, indice));
        ui.on(p.cartao.id, "on_key_down", move |ui, _, args| {
            if let EventArgs::Key(tecla) = args
                && matches!(tecla.key, Key::Space | Key::Enter)
                && !tecla.repeat
            {
                escolher(ui, form, indice);
                ui.reply("handled", true);
            }
        });
    } else {
        ui.on(p.cartao.id, "on_click", |_, _, _| {});
        ui.on(p.cartao.id, "on_key_down", |_, _, _| {});
    }
    ui.invalidate();
}

/// O "Padrão do Windows" de cada tipo.
fn texto_do_padrao(tipo: TipoDePeriferico) -> String {
    match tipo {
        TipoDePeriferico::Camera => aylis::tr("A primeira câmera do Windows"),
        TipoDePeriferico::Microfone | TipoDePeriferico::Saida => aylis::tr("Padrão do Windows"),
    }
}

/// O cartão escolhido (a borda azul e o ✓) ou não.
fn marcar(ui: &mut Ui, p: &PecasDaLinha, escolhido: bool) {
    p.cartao.set_style(
        ui,
        if escolhido {
            PanelStyle::PerifericoEscolhido
        } else {
            PanelStyle::Periferico
        },
    );
    p.marca.set_icon(ui, if escolhido { "check" } else { "circle" });
    p.marca.set_color(
        ui,
        ColorRef::token(if escolhido { "primaria" } else { "texto_secundario" }),
    );
}

fn escolher(ui: &mut Ui, form: ComponentId, indice: usize) {
    ui.with_form::<FrmDispositivos>(form, move |frm, ui| frm.escolher_a_linha(ui, indice));
}

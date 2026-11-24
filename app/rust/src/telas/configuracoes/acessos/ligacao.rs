//! Pessoas › Usuários no form (`forms/configuracoes/acessos.json`, o `frmAcessos`), embutido na
//! aba das Configurações a cada vez que ela aparece e liberado quando ela sai (a volta lê de novo,
//! como o web). Os handlers ficam no `src/forms/configuracoes/acessos.rs`.
//!
//! A lista é uma `VirtualList` de linhas de três tipos (o `conversa_modelo::acessos::linhas`): a
//! pessoa (nome, "(você)", o selo "Bot", o login, o selo "Administração", o espaço usado, o
//! "Usuário desde" e o "N de M"), o título de um grupo e duas permissões lado a lado. O clique na
//! pessoa a abre (ou fecha), e as linhas do painel dela entram embaixo: é a lista que se abre do
//! web, com o modelo da linha do form (as três partes, uma à mostra por vez).

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_modelo::acessos::{self, AcessosDoSistema, LinhaDeAcessos, PermissaoDoSistema, nome_da_permissao};
use time::OffsetDateTime;

use super::{AcessosViewModel, EstadoDosAcessos};
use crate::generated::{Badge, CheckBox, FrmAcessos, FrmAcessosComponents, Icon, Label, Layout, Panel};
use crate::telas::Ponte;

/// A altura de cada tipo de linha.
const ALTURA_DA_PESSOA: f64 = 52.0;
const ALTURA_DO_GRUPO: f64 = 32.0;
const ALTURA_DAS_PERMISSOES: f64 = 28.0;

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: AcessosViewModel,
    _ponte: Ponte,
}

/// Pessoas › Usuários embutido no `pai`, se está.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmAcessosComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmAcessos::components_of(ui, form))
}

/// Embute a lista no `pai` (a aba Usuários das Configurações), se ainda não está. Sem o núcleo,
/// nada.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId) {
    if embutido(ui, pai).is_some() {
        return;
    }
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let c = match FrmAcessos::create_in(ui, pai) {
        Ok(c) => c,
        Err(erro) => {
            tracing::error!(%erro, "Pessoas › Usuários não entrou nas Configurações");
            return;
        }
    };
    c.form.set_align(ui, "client");
    let vm = AcessosViewModel::new(nucleo.clone());
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado_no_form(vm.estado(), FrmAcessos::mostrar);
    let estado = vm.estado().borrow().clone();
    ui.with_form::<FrmAcessos>(form, move |frm, ui| {
        frm.data.eu = vm.eu();
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
        frm.mostrar(ui, estado);
    });
}

/// Libera a lista embutida no `pai` (a aba saiu).
pub fn tirar_de(ui: &mut Ui, pai: ComponentId) {
    if let Some(c) = embutido(ui, pai) {
        ui.free(c.form.id);
    }
}

impl FrmAcessos {
    /// O estado do ViewModel na tela.
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDosAcessos) {
        let Some(c) = FrmAcessos::components_of(ui, self.form.id) else {
            return;
        };
        let com_lista = estado.acessos.is_some();
        c.lblCarregandoAcessos.set_visible(ui, estado.carregando);
        c.lytTopoAcessos
            .set_visible(ui, !estado.carregando && (com_lista || estado.erro.is_some()));
        c.pnlModoAberto
            .set_visible(ui, estado.acessos.as_ref().is_some_and(|a| a.modo_aberto));
        c.lblPropriasAcessos.set_visible(ui, com_lista);
        c.edtBuscaAcessos.set_visible(ui, com_lista);
        c.pnlErroAcessos.set_visible(ui, estado.erro.is_some());
        c.lblErroAcessos.set_text(ui, estado.erro.clone().unwrap_or_default());
        self.data.estado = estado;
        self.refazer_a_lista(ui);
    }

    /// As linhas de agora (a busca e a pessoa aberta) na lista.
    pub(crate) fn refazer_a_lista(&mut self, ui: &mut Ui) {
        let Some(c) = FrmAcessos::components_of(ui, self.form.id) else {
            return;
        };
        self.data.linhas = match &self.data.estado.acessos {
            Some(acessos) => acessos::linhas(acessos, &self.data.busca, self.data.aberta),
            None => Vec::new(),
        };
        let com_acessos = self.data.estado.acessos.is_some();
        let tem_linhas = !self.data.linhas.is_empty();
        c.lblNinguemAcessos.set_visible(ui, com_acessos && !tem_linhas);
        c.lstAcessos.set_visible(ui, tem_linhas);
        let tamanhos = self
            .data
            .linhas
            .iter()
            .map(|linha| altura(linha).to_string())
            .collect::<Vec<_>>()
            .join(";");
        c.lstAcessos.set_sizes(ui, tamanhos);
        c.lstAcessos
            .set_item_count(ui, i64::try_from(self.data.linhas.len()).unwrap_or(i64::MAX));
        VirtualList::refresh(ui, c.lstAcessos.id);
        ui.invalidate();
    }

    /// A busca mudou.
    pub(crate) fn buscar(&mut self, ui: &mut Ui, texto: String) {
        if self.data.busca == texto {
            return;
        }
        self.data.busca = texto;
        self.refazer_a_lista(ui);
    }

    /// O clique na pessoa: abre (e fecha a outra) ou fecha.
    pub(crate) fn abrir_ou_fechar(&mut self, ui: &mut Ui, usuario_id: i64) {
        self.data.aberta = if self.data.aberta == Some(usuario_id) {
            None
        } else {
            Some(usuario_id)
        };
        self.refazer_a_lista(ui);
    }

    /// O clique na caixa: vai ao ViewModel, e a tela volta ao estado dele na hora (a caixa
    /// travada que o clique pelo código mudou volta; a que vai trava).
    pub(crate) fn tocar_na_permissao(&mut self, ui: &mut Ui, usuario_id: i64, codigo: &str) {
        let Some(tela) = &self.data.tela else {
            return;
        };
        tela.vm.alternar(usuario_id, codigo);
        let estado = tela.vm.estado().borrow().clone();
        self.mostrar(ui, estado);
    }
}

/// A altura da linha.
pub(crate) fn altura(linha: &LinhaDeAcessos) -> f64 {
    match linha {
        LinhaDeAcessos::Pessoa { .. } => ALTURA_DA_PESSOA,
        LinhaDeAcessos::Grupo { .. } => ALTURA_DO_GRUPO,
        LinhaDeAcessos::Permissoes { .. } => ALTURA_DAS_PERMISSOES,
    }
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDaLinha {
    divisor: Panel,
    pessoa: Panel,
    abrir: Icon,
    total: Label,
    desde: Label,
    espaco: Label,
    administracao: Badge,
    nome: Label,
    bot: Badge,
    login: Label,
    grupo: Label,
    permissoes: Layout,
    esquerda: CheckBox,
    direita: CheckBox,
}

impl ComponentesDaLinha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            divisor: Panel {
                id: achar("pnlDivisorAcessos")?,
            },
            pessoa: Panel {
                id: achar("pnlPessoaAcessos")?,
            },
            abrir: Icon {
                id: achar("icoAbrirPessoa")?,
            },
            total: Label {
                id: achar("lblTotalAcessos")?,
            },
            desde: Label {
                id: achar("lblDesdeAcessos")?,
            },
            espaco: Label {
                id: achar("lblEspacoAcessos")?,
            },
            administracao: Badge {
                id: achar("bdgAdministracao")?,
            },
            nome: Label {
                id: achar("lblNomeAcessos")?,
            },
            bot: Badge {
                id: achar("bdgBotAcessos")?,
            },
            login: Label {
                id: achar("lblLoginAcessos")?,
            },
            grupo: Label {
                id: achar("lblGrupoAcessos")?,
            },
            permissoes: Layout {
                id: achar("lytPermissoesAcessos")?,
            },
            esquerda: CheckBox {
                id: achar("chkPermissaoEsquerda")?,
            },
            direita: CheckBox {
                id: achar("chkPermissaoDireita")?,
            },
        })
    }
}

/// O texto do "N de M" da linha da pessoa.
pub fn texto_do_total(total: usize, de: usize) -> String {
    aylis::tr_with("{0} de {1}", &[&total.to_string(), &de.to_string()])
}

/// O nome na linha, com o "(você)" na própria.
pub fn texto_do_nome(nome: &str, e_eu: bool) -> String {
    if e_eu {
        aylis::tr_with("{0} (você)", &[&nome.to_owned()])
    } else {
        nome.to_owned()
    }
}

/// Preenche a `linha` da lista com o item `indice` do form (o `on_bind`). Os cliques são ligados a
/// cada preenchimento: a cópia não leva as closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher_linha(ui: &mut Ui, frm: &FrmAcessos, linha: ComponentId, indice: usize) {
    let (Some(item), Some(acessos)) = (frm.data.linhas.get(indice), frm.data.estado.acessos.as_ref()) else {
        return;
    };
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha de Pessoas › Usuários não tem os componentes do modelo");
        return;
    };
    let form = frm.form.id;
    let e_pessoa = matches!(item, LinhaDeAcessos::Pessoa { .. });
    l.pessoa.set_visible(ui, e_pessoa);
    l.divisor.set_visible(ui, e_pessoa);
    l.grupo.set_visible(ui, matches!(item, LinhaDeAcessos::Grupo { .. }));
    l.permissoes
        .set_visible(ui, matches!(item, LinhaDeAcessos::Permissoes { .. }));
    match item {
        LinhaDeAcessos::Pessoa { indice, aberta } => {
            preencher_a_pessoa(ui, &l, acessos, *indice, *aberta, frm.data.eu, form);
        }
        LinhaDeAcessos::Grupo { titulo } => l.grupo.set_text(ui, aylis::tr(titulo)),
        LinhaDeAcessos::Permissoes {
            pessoa,
            esquerda,
            direita,
        } => {
            let Some(pessoa) = acessos.pessoas.get(*pessoa) else {
                return;
            };
            preencher_a_caixa(
                ui,
                l.esquerda,
                pessoa.id,
                Some(esquerda),
                &frm.data.estado,
                frm.data.eu,
                form,
            );
            preencher_a_caixa(
                ui,
                l.direita,
                pessoa.id,
                direita.as_ref(),
                &frm.data.estado,
                frm.data.eu,
                form,
            );
        }
    }
    ui.invalidate();
}

fn preencher_a_pessoa(
    ui: &mut Ui,
    l: &ComponentesDaLinha,
    acessos: &AcessosDoSistema,
    indice: usize,
    aberta: bool,
    eu: Option<i64>,
    form: ComponentId,
) {
    let Some(pessoa) = acessos.pessoas.get(indice) else {
        return;
    };
    l.nome.set_text(ui, texto_do_nome(&pessoa.nome, eu == Some(pessoa.id)));
    l.bot.set_visible(ui, pessoa.bot);
    l.login.set_text(ui, pessoa.login.as_str());
    let administracao = acessos.administracao_da_pessoa(pessoa);
    l.administracao.set_visible(ui, !administracao.is_empty());
    l.administracao.set_hint(ui, administracao);
    l.espaco
        .set_text(ui, conversa_modelo::perfil::tamanho_do_espaco(pessoa.espaco));
    let desde = pessoa
        .criado_em
        .map(|data| acessos::data_curta(data, conversa_registro::fuso_local(OffsetDateTime::now_utc())))
        .unwrap_or_default();
    l.desde.set_text(ui, desde);
    l.total.set_text(
        ui,
        texto_do_total(acessos.total_da_pessoa(pessoa), acessos.permissoes.len()),
    );
    l.abrir
        .set_icon(ui, if aberta { "chevron-down" } else { "chevron-right" });
    let id = pessoa.id;
    ui.on(l.pessoa.id, "on_click", move |ui, _, _| abrir_ou_fechar(ui, form, id));
    ui.on(l.pessoa.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Space | Key::Enter)
            && !tecla.repeat
        {
            abrir_ou_fechar(ui, form, id);
            ui.reply("handled", true);
        }
    });
}

/// Uma caixa de permissão: o nome curto do web, marcada se a pessoa tem, travada se indo ou se é
/// a própria marcada (com a dica do web). Sem permissão (a direita do grupo ímpar), escondida.
fn preencher_a_caixa(
    ui: &mut Ui,
    caixa: CheckBox,
    usuario_id: i64,
    permissao: Option<&PermissaoDoSistema>,
    estado: &EstadoDosAcessos,
    eu: Option<i64>,
    form: ComponentId,
) {
    caixa.set_visible(ui, permissao.is_some());
    let Some(permissao) = permissao else {
        return;
    };
    let tem = estado
        .acessos
        .as_ref()
        .and_then(|a| a.pessoas.iter().find(|p| p.id == usuario_id))
        .is_some_and(|p| p.permissoes.contains(&permissao.codigo));
    let propria = tem && eu == Some(usuario_id);
    caixa.set_text(ui, aylis::tr(&nome_da_permissao(permissao)));
    caixa.set_checked(ui, tem);
    caixa.set_enabled(ui, !estado.travada(usuario_id, &permissao.codigo, eu));
    caixa.set_hint(
        ui,
        if propria {
            aylis::tr("Você não pode retirar as próprias permissões")
        } else {
            permissao.descricao.clone()
        },
    );
    let codigo = permissao.codigo.clone();
    ui.on(caixa.id, "on_click", move |ui, _, _| {
        let codigo = codigo.clone();
        ui.with_form::<FrmAcessos>(form, move |frm, ui| frm.tocar_na_permissao(ui, usuario_id, &codigo));
    });
}

/// Abre ou fecha a pessoa `id` (o clique e o Espaço/Enter na linha dela).
fn abrir_ou_fechar(ui: &mut Ui, form: ComponentId, id: i64) {
    ui.with_form::<FrmAcessos>(form, move |frm, ui| frm.abrir_ou_fechar(ui, id));
}

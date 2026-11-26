//! Pessoas › Usuários no form (`forms/configuracoes/acessos.json`, o `frmAcessos`), embutido na
//! aba das Configurações a cada vez que ela aparece e liberado quando ela sai (a volta lê de novo,
//! como o web). Os handlers ficam no `src/forms/configuracoes/acessos.rs`.
//!
//! A lista é uma `VirtualList` de linhas de três tipos (o `conversa_modelo::acessos::linhas`): a
//! pessoa (nome, "(você)", o selo "Bot", o login, o selo "Administração", o espaço usado, o
//! "Usuário desde" e o "N de M"), o título de um grupo e duas permissões lado a lado. O clique na
//! pessoa a abre (ou fecha), e as linhas do painel dela entram embaixo: é a lista que se abre do
//! web, com o modelo da linha do form (as três partes, uma à mostra por vez).
//!
//! Em cima, o "Novo usuário" (o `ConfiguracaoUsuarios.vue`): o botão, o formulário e o aviso do que
//! foi criado. Embaixo da lista, a telefonia (SIP) da pessoa aberta, num painel fixo com o nome
//! dela no título ("Telefonia de Ana Souza"): no web ela fica dentro do painel da pessoa, mas aqui
//! as linhas da `VirtualList` são cópias recicladas, e campos de texto nelas perderiam o que foi
//! digitado ao rolar. Só com a permissão `sip`, e não no bot.
//!
//! Os campos do "Novo usuário" e do ramal são da pessoa: a tela só os preenche quando o estado pede
//! (a `versao` mudou), e o que foi digitado fica enquanto isso. As senhas do ramal e do TURN nunca
//! vêm do servidor: o campo fica vazio, com "Salva (vazio mantém)" quando há uma salva.

use aylis::controls::VirtualList;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_modelo::acessos::{self, AcessosDoSistema, LinhaDeAcessos, PermissaoDoSistema, nome_da_permissao};
use conversa_modelo::administracao::{NovoUsuario, RamalNoFormulario};
use conversa_modelo::permissoes::codigo;
use time::OffsetDateTime;

use super::{AcessosViewModel, Aviso, EstadoDoRamal, EstadoDosAcessos};
use crate::componentes::dialogos::{self, Confirmacao};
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
    c.form.set_align(ui, Align::Client);
    let permissoes = nucleo.permissoes().de_uso().atual();
    let pode_sip = crate::telas::configuracoes::administra(&permissoes, codigo::SIP);
    let vm = AcessosViewModel::new(nucleo.clone(), pode_sip);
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

/// Libera a lista embutida no `pai` (a aba saiu): os campos, as senhas digitadas e a ponte caem
/// com o form.
pub fn tirar_de(ui: &mut Ui, pai: ComponentId) {
    if let Some(c) = embutido(ui, pai) {
        ui.free(c.form.id);
    }
}

/// Um aviso num painel (o `pnl`) com o texto (o `lbl`): vermelho no erro, verde no que deu certo.
fn mostrar_o_aviso(ui: &mut Ui, pnl: Panel, lbl: Label, aviso: Option<&Aviso>) {
    pnl.set_visible(ui, aviso.is_some());
    match aviso {
        Some(Aviso::Erro(texto)) => {
            pnl.set_fill(ui, ColorRef::token("danger_soft"));
            lbl.set_text_color(ui, ColorRef::token("erro"));
            lbl.set_text(ui, texto.clone());
        }
        Some(Aviso::Sucesso(texto)) => {
            pnl.set_fill(ui, ColorRef::token("success_soft"));
            lbl.set_text_color(ui, ColorRef::token("texto_primario"));
            lbl.set_text(ui, texto.clone());
        }
        None => lbl.set_text(ui, ""),
    }
}

/// O título da telefonia: de quem é.
pub fn titulo_da_telefonia(nome: &str) -> String {
    aylis::tr_with("Telefonia de {0}", &[&nome.to_owned()])
}

impl FrmAcessos {
    fn vm(&self) -> Option<&AcessosViewModel> {
        self.data.tela.as_ref().map(|t| &t.vm)
    }

    /// O estado do ViewModel na tela.
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDosAcessos) {
        let Some(c) = FrmAcessos::components_of(ui, self.form.id) else {
            return;
        };
        let com_lista = estado.acessos.is_some();
        // "Carregando..." só na primeira vez: o "Atualizar" lê com a lista à mostra.
        c.lblCarregandoAcessos.set_visible(ui, estado.carregando && !com_lista);
        c.lytTopoAcessos.set_visible(ui, com_lista);
        c.pnlModoAberto
            .set_visible(ui, estado.acessos.as_ref().is_some_and(|a| a.modo_aberto));
        c.btnAtualizarUsuarios.set_enabled(ui, !estado.carregando);
        mostrar_o_aviso(ui, c.pnlAvisoAcessos, c.lblAvisoAcessos, estado.aviso.as_ref());
        self.mostrar_o_novo(ui, &c, &estado);
        self.mostrar_o_ramal(ui, &c, &estado);
        self.data.estado = estado;
        self.refazer_a_lista(ui);
    }

    /// O "Novo usuário": vazio a cada vez que abre (e depois de criar).
    fn mostrar_o_novo(&mut self, ui: &mut Ui, c: &FrmAcessosComponents, estado: &EstadoDosAcessos) {
        c.pnlNovoUsuario.set_visible(ui, estado.novo_aberto);
        c.btnNovoUsuario.set_visible(ui, !estado.novo_aberto);
        if self.data.versao_do_novo != estado.versao_do_novo {
            self.data.versao_do_novo = estado.versao_do_novo;
            for campo in [c.edtNomeNovo, c.edtLoginNovo, c.edtEmailNovo, c.edtSenhaNovo] {
                campo.set_text(ui, "");
            }
            c.memInstrucoesNovo.set_text(ui, "");
            self.data.bot_novo = false;
            c.swtBotNovo.set_checked(ui, false);
        }
        self.data.estado.criando = estado.criando;
        self.conferir_o_novo(ui);
    }

    /// A telefonia da pessoa aberta: o título, os campos (só quando a versão muda), os botões e o
    /// aviso. Sem ela (nenhuma aberta, sem a `sip`, o bot), o painel some.
    fn mostrar_o_ramal(&mut self, ui: &mut Ui, c: &FrmAcessosComponents, estado: &EstadoDosAcessos) {
        let ramal = estado.ramal.as_ref();
        c.pnlRamal.set_visible(ui, ramal.is_some());
        let Some(ramal) = ramal else {
            self.data.versao_do_ramal = None;
            return;
        };
        let nome = estado.nome_da_pessoa(ramal.usuario_id).unwrap_or_default().to_owned();
        c.lblTituloRamal.set_text(ui, titulo_da_telefonia(&nome));
        c.lblCarregandoRamal.set_visible(ui, ramal.carregando);
        c.scrRamal.set_visible(ui, !ramal.carregando);
        self.preencher_o_ramal(ui, c, ramal);
        c.edtSenhaRamal.set_placeholder(
            ui,
            if ramal.tem_senha {
                aylis::tr("Salva (vazio mantém)")
            } else {
                aylis::tr("Senha do ramal")
            },
        );
        c.edtSenhaTurn.set_placeholder(
            ui,
            if ramal.tem_senha_turn {
                aylis::tr("Salva (vazio mantém)")
            } else {
                String::new()
            },
        );
        c.edtExibicaoRamal.set_placeholder(ui, nome);
        c.btnSalvarRamal.set_text(
            ui,
            if ramal.salvando {
                aylis::tr("Salvando...")
            } else if ramal.existe {
                aylis::tr("Salvar ramal")
            } else {
                aylis::tr("Criar ramal")
            },
        );
        c.btnSalvarRamal.set_enabled(ui, !ramal.salvando && !ramal.carregando);
        c.btnExcluirRamal.set_visible(ui, ramal.existe);
        c.btnExcluirRamal.set_enabled(ui, !ramal.salvando);
        mostrar_o_aviso(ui, c.pnlAvisoRamal, c.lblAvisoRamal, ramal.aviso.as_ref());
    }

    /// Os campos do ramal com o salvo, só quando a pessoa ou a versão mudou (o digitado fica).
    fn preencher_o_ramal(&mut self, ui: &mut Ui, c: &FrmAcessosComponents, ramal: &EstadoDoRamal) {
        let versao = (ramal.usuario_id, ramal.versao);
        if self.data.versao_do_ramal == Some(versao) {
            return;
        }
        self.data.versao_do_ramal = Some(versao);
        let salvo = &ramal.salvo;
        c.edtRamal.set_text(ui, salvo.sip_user.clone());
        c.edtDominioRamal.set_text(ui, salvo.domain.clone());
        c.edtWsRamal.set_text(ui, salvo.ws_server.clone());
        c.edtAutenticacaoRamal.set_text(ui, salvo.auth_user.clone());
        c.edtExibicaoRamal.set_text(ui, salvo.display_name.clone());
        c.edtServidorTurn.set_text(ui, salvo.turn_server.clone());
        c.edtUsuarioTurn.set_text(ui, salvo.turn_user.clone());
        // As senhas nunca voltam (S40): os campos sempre vazios.
        c.edtSenhaRamal.set_text(ui, "");
        c.edtSenhaTurn.set_text(ui, "");
        c.swtRamalAtivo.set_checked(ui, salvo.ativo);
    }

    /// O "Novo usuário" como a pessoa preencheu.
    pub(crate) fn ler_o_novo(&self, ui: &Ui) -> NovoUsuario {
        NovoUsuario {
            nome: self.edtNomeNovo.text(ui),
            bot: self.data.bot_novo,
            instrucoes: self.memInstrucoesNovo.text(ui),
            login: self.edtLoginNovo.text(ui),
            email: self.edtEmailNovo.text(ui),
            senha: self.edtSenhaNovo.text(ui),
        }
    }

    /// Mostra os campos do tipo (pessoa ou bot), o aviso da IA e o "Criar" só com tudo preenchido.
    pub(crate) fn conferir_o_novo(&mut self, ui: &mut Ui) {
        let ia = self.vm().is_some_and(AcessosViewModel::ia);
        let (bot, criando) = (self.data.bot_novo, self.data.estado.criando);
        self.lytInstrucoesNovo.set_visible(ui, bot);
        self.lytContaNovo.set_visible(ui, !bot);
        self.lblTextoSenhaNovo.set_visible(ui, !bot);
        self.lblAcessosNovo.set_text(
            ui,
            if bot {
                aylis::tr("O bot só recebe permissões de uso; vem com o básico (emojis, responder e reagir).")
            } else {
                aylis::tr(
                    "Vem com todas as permissões de uso e nenhuma de administração; os acessos de cada um mudam depois, na lista.",
                )
            },
        );
        let novo = self.ler_o_novo(ui);
        self.lblSemIaNovo.set_visible(ui, novo.falta_a_ia(ia));
        self.btnCriarUsuario.set_enabled(ui, !criando && novo.completo(ia));
        self.btnCriarUsuario.set_text(
            ui,
            if criando {
                aylis::tr("Criando...")
            } else {
                aylis::tr("Criar")
            },
        );
    }

    /// "Criar".
    pub(crate) fn criar(&mut self, ui: &mut Ui) {
        let novo = self.ler_o_novo(ui);
        if let Some(vm) = self.vm() {
            vm.criar(novo);
        }
    }

    /// O ramal como a pessoa preencheu.
    pub(crate) fn ler_o_ramal(&self, ui: &Ui) -> RamalNoFormulario {
        RamalNoFormulario {
            sip_user: self.edtRamal.text(ui),
            sip_password: self.edtSenhaRamal.text(ui),
            domain: self.edtDominioRamal.text(ui),
            ws_server: self.edtWsRamal.text(ui),
            auth_user: self.edtAutenticacaoRamal.text(ui),
            display_name: self.edtExibicaoRamal.text(ui),
            turn_server: self.edtServidorTurn.text(ui),
            turn_user: self.edtUsuarioTurn.text(ui),
            turn_password: self.edtSenhaTurn.text(ui),
            ativo: self.swtRamalAtivo.checked(ui),
        }
    }

    /// "Salvar ramal" / "Criar ramal".
    pub(crate) fn salvar_o_ramal(&mut self, ui: &mut Ui) {
        let ramal = self.ler_o_ramal(ui);
        if let Some(vm) = self.vm() {
            vm.salvar_o_ramal(ramal);
        }
    }

    /// "Excluir ramal": confirma (a variante perigo) e apaga.
    pub(crate) fn excluir_o_ramal(&mut self, ui: &mut Ui) {
        let Some(vm) = self.vm().cloned() else {
            return;
        };
        let nome = self
            .data
            .estado
            .ramal
            .as_ref()
            .and_then(|r| self.data.estado.nome_da_pessoa(r.usuario_id))
            .unwrap_or_default()
            .to_owned();
        let confirmacao = Confirmacao::new(
            aylis::tr_with("Excluir o ramal de {0}?", &[&nome]),
            aylis::tr("A pessoa deixa de registrar o ramal e de fazer e receber ligações pela telefonia."),
        )
        .confirmar_com(aylis::tr("Excluir"))
        .perigosa();
        let aberto = dialogos::confirmar(ui, confirmacao, move |_ui, sim| {
            if sim {
                vm.excluir_o_ramal();
            }
        });
        if let Err(erro) = aberto {
            tracing::warn!(%erro, "a confirmação de excluir o ramal não abriu");
        }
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
        let tamanhos: Vec<f64> = self.data.linhas.iter().map(altura).collect();
        c.lstAcessos.set_sizes(ui, &tamanhos);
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

    /// O clique na pessoa: abre (e fecha a outra) ou fecha. A telefonia acompanha a aberta.
    pub(crate) fn abrir_ou_fechar(&mut self, ui: &mut Ui, usuario_id: i64) {
        self.data.aberta = if self.data.aberta == Some(usuario_id) {
            None
        } else {
            Some(usuario_id)
        };
        self.refazer_a_lista(ui);
        let Some(vm) = self.vm().cloned() else {
            return;
        };
        vm.escolher(self.data.aberta);
        let estado = vm.estado().borrow().clone();
        self.mostrar(ui, estado);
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

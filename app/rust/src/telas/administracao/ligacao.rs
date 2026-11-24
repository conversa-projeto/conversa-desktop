//! As Pessoas no form (`forms/administracao/usuarios.json`, o `frmUsuarios`), embutido na aba
//! Pessoas › Usuários das Configurações cada vez que ela aparece e liberado quando ela sai (a outra
//! aba, a outra seção da barra, o fim da sessão): as senhas digitadas não ficam num campo
//! escondido, e a lista é lida de novo a cada vez, como o web (o `onMounted`). Os handlers ficam no
//! `src/forms/administracao/usuarios.rs`.
//!
//! - **A lista** é uma `VirtualList` com a linha do modelo (nome, detalhe e o selo "Bot"); o clique,
//!   o Enter e o Espaço abrem a pessoa.
//! - **Os campos** do "Novo usuário" e do ramal são da pessoa: a tela só os preenche quando o estado
//!   pede (a `versao` mudou), e o que foi digitado fica enquanto isso.
//! - **As senhas** do ramal e do TURN nunca vêm do servidor: o campo fica vazio, com "Salva (vazio
//!   mantém)" quando há uma salva.

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_modelo::administracao::{NovoUsuario, RamalNoFormulario};
use conversa_modelo::permissoes::codigo;

use super::{Aviso, EstadoDoRamal, EstadoDosUsuarios, PessoaNaLista, UsuariosViewModel};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::generated::{FrmUsuarios, FrmUsuariosComponents, Label, Panel};
use crate::telas::Ponte;

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct TelaDosUsuarios {
    pub(crate) vm: UsuariosViewModel,
    _ponte: Ponte,
}

/// As Pessoas embutidas no `pai`, se estão.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmUsuariosComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmUsuarios::components_of(ui, form))
}

/// Embute as Pessoas no `pai` (a aba Pessoas › Usuários), se ainda não estão. Sem o núcleo, nada.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId) {
    if embutido(ui, pai).is_some() {
        return;
    }
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let c = match FrmUsuarios::create_in(ui, pai) {
        Ok(c) => c,
        Err(erro) => {
            tracing::error!(%erro, "as Pessoas não entraram nas Configurações");
            return;
        }
    };
    c.form.set_align(ui, "client");
    let permissoes = nucleo.permissoes().de_uso().atual();
    let pode_sip = crate::telas::configuracoes::administra(&permissoes, codigo::SIP);
    let vm = UsuariosViewModel::new(nucleo.clone(), pode_sip);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado_no_form(vm.estado(), FrmUsuarios::mostrar);
    // O estado de agora já antes da primeira volta: nada pisca.
    let estado = vm.estado().borrow().clone();
    ui.with_form::<FrmUsuarios>(form, move |frm, ui| {
        frm.data.tela = Some(TelaDosUsuarios { vm, _ponte: ponte });
        frm.mostrar(ui, estado);
    });
}

/// Libera as Pessoas embutidas no `pai` (a aba saiu): os campos, as senhas digitadas e a ponte caem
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
            pnl.set_fill(ui, "danger_soft");
            lbl.set_text_color(ui, "erro");
            lbl.set_text(ui, texto.clone());
        }
        Some(Aviso::Sucesso(texto)) => {
            pnl.set_fill(ui, "success_soft");
            lbl.set_text_color(ui, "online");
            lbl.set_text(ui, texto.clone());
        }
        None => lbl.set_text(ui, ""),
    }
}

impl FrmUsuarios {
    fn vm(&self) -> Option<&UsuariosViewModel> {
        self.data.tela.as_ref().map(|t| &t.vm)
    }

    /// O estado do ViewModel na tela.
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDosUsuarios) {
        let Some(c) = FrmUsuarios::components_of(ui, self.form.id) else {
            return;
        };
        let ia = self.vm().is_some_and(UsuariosViewModel::ia);
        let pode_sip = self.vm().is_some_and(UsuariosViewModel::pode_sip);
        mostrar_o_aviso(ui, c.pnlAvisoUsuarios, c.lblAvisoUsuarios, estado.aviso.as_ref());

        // O "Novo usuário": vazio a cada vez que abre (e depois de criar).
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
        self.data.criando = estado.criando;
        self.conferir_o_novo(ui, ia);

        // A lista.
        c.lblCarregandoUsuarios
            .set_visible(ui, estado.carregando && estado.pessoas.is_empty());
        c.lblListaVaziaUsuarios
            .set_visible(ui, !estado.carregando && estado.pessoas.is_empty());
        c.btnAtualizarUsuarios.set_enabled(ui, !estado.carregando);
        let mudou_a_lista = self.data.pessoas != estado.pessoas || self.data.escolhida != estado.escolhida;
        self.data.pessoas = estado.pessoas.clone();
        self.data.escolhida = estado.escolhida;
        if mudou_a_lista {
            c.lstUsuarios
                .set_item_count(ui, i64::try_from(self.data.pessoas.len()).unwrap_or(i64::MAX));
            let lista = c.lstUsuarios.id;
            ui.poster().post(move |ui| {
                if ui.contains(lista) {
                    VirtualList::refresh(ui, lista);
                }
            });
        }

        // A pessoa aberta.
        let pessoa = estado
            .escolhida
            .and_then(|id| estado.pessoas.iter().find(|p| p.id == id));
        c.lblEscolhaPessoa.set_visible(ui, pessoa.is_none());
        c.lblNomePessoa.set_visible(ui, pessoa.is_some());
        c.lblDetalhePessoa.set_visible(ui, pessoa.is_some());
        if let Some(pessoa) = pessoa {
            c.lblNomePessoa.set_text(ui, pessoa.nome.clone());
            c.lblDetalhePessoa.set_text(ui, pessoa.detalhe.clone());
        }
        c.lblSemSipPessoa.set_visible(ui, pessoa.is_some() && !pode_sip);
        let ramal = estado.ramal.as_ref().filter(|_| pessoa.is_some());
        c.scrRamal.set_visible(ui, ramal.is_some());
        if let (Some(ramal), Some(pessoa)) = (ramal, pessoa) {
            self.mostrar_o_ramal(ui, &c, ramal, pessoa);
        }
        ui.invalidate();
    }

    /// A telefonia da pessoa aberta: os campos (só quando a versão muda), os botões e o aviso.
    fn mostrar_o_ramal(
        &mut self,
        ui: &mut Ui,
        c: &FrmUsuariosComponents,
        ramal: &EstadoDoRamal,
        pessoa: &PessoaNaLista,
    ) {
        c.lblCarregandoRamal.set_visible(ui, ramal.carregando);
        c.lytCamposRamal.set_visible(ui, !ramal.carregando);
        let versao = (ramal.usuario_id, ramal.versao);
        if self.data.versao_do_ramal != Some(versao) {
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
        c.edtExibicaoRamal.set_placeholder(ui, pessoa.nome.clone());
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
    pub(crate) fn conferir_o_novo(&mut self, ui: &mut Ui, ia: bool) {
        let bot = self.data.bot_novo;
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
        self.btnCriarUsuario
            .set_enabled(ui, !self.data.criando && novo.completo(ia));
        self.btnCriarUsuario.set_text(
            ui,
            if self.data.criando {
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
            .escolhida
            .and_then(|id| self.data.pessoas.iter().find(|p| p.id == id))
            .map(|p| p.nome.clone())
            .unwrap_or_default();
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
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDaLinha {
    usuario: Panel,
    nome: Label,
    detalhe: Label,
    selo: Panel,
}

impl ComponentesDaLinha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            usuario: Panel {
                id: achar("pnlUsuario")?,
            },
            nome: Label {
                id: achar("lblNomeUsuario")?,
            },
            detalhe: Label {
                id: achar("lblDetalheUsuario")?,
            },
            selo: Panel {
                id: achar("pnlSeloBot")?,
            },
        })
    }
}

/// Preenche a `linha` da lista com a `pessoa` (o `on_bind`). O clique, o Enter e o Espaço são
/// ligados a cada preenchimento: a cópia não leva as closures do modelo, e o novo substitui o
/// anterior. A aberta fica marcada.
pub(crate) fn preencher_linha(
    ui: &mut Ui,
    form: ComponentId,
    linha: ComponentId,
    pessoa: &PessoaNaLista,
    aberta: bool,
) {
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha das pessoas não tem os componentes do modelo");
        return;
    };
    l.nome.set_text(ui, pessoa.nome.as_str());
    l.detalhe.set_text(ui, pessoa.detalhe.as_str());
    l.selo.set_visible(ui, pessoa.bot);
    l.usuario
        .set_fill(ui, if aberta { "item_selecionado" } else { "transparent" });
    let id = pessoa.id;
    ui.on(l.usuario.id, "on_click", move |ui, _, _| escolher(ui, form, id));
    ui.on(l.usuario.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Enter | Key::Space)
            && !tecla.repeat
        {
            ui.reply("handled", true);
            escolher(ui, form, id);
        }
    });
    ui.invalidate();
}

/// A pessoa `id` foi aberta na lista.
fn escolher(ui: &mut Ui, form: ComponentId, id: i64) {
    if let Some(vm) = ui
        .form_instance_mut::<FrmUsuarios>(form)
        .and_then(|frm| frm.data.tela.as_ref().map(|t| t.vm.clone()))
    {
        vm.escolher(id);
    }
}

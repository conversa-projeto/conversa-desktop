//! O Perfil no form (`forms/configuracoes/perfil.json`, o `frmPerfil`), embutido na aba Conta ›
//! Perfil das Configurações cada vez que ela aparece e liberado quando ela sai (a outra aba, a
//! outra seção da barra, o fim da sessão): a senha digitada não fica num campo escondido, e o
//! "Armazenamento" é lido de novo a cada vez, como o web (o `onMounted` do `EspacoUsado.vue`). Os
//! handlers ficam no `src/forms/configuracoes/perfil.rs`.
//!
//! - **A foto** fica num `AvatarConversa` posto pelo código no `lytAvatarPerfil` (a mesma classe
//!   do avatar do grupo, com a inicial e a foto redonda); a escolha é a caixa do sistema
//!   (`OpenDialog` do Aylis; nos testes, o diálogo falso).
//! - **As permissões** (2.20) seguem as do núcleo, como no web: sem `avatar`, o aviso no lugar
//!   dos botões; sem `nome` ou `email`, o campo travado com a dica; sem os dois, sem o "Salvar
//!   dados"; sem `senha`, sem a seção da senha.

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_modelo::permissoes::{PermissoesDeUso, codigo};

use super::{Aviso, EspacoUsado, EstadoDoPerfil, FotoDoPerfil, PerfilViewModel, texto_do_espaco};
use crate::componentes::avatar::{self, AvatarConversa};
use crate::generated::{FrmPerfil, FrmPerfilComponents, Label, Panel};
use crate::telas::Ponte;
use crate::telas::chat::midia::OrigemDoAnexo;
use crate::telas::chat::miniaturas;

/// O avatar do Perfil, no `lytAvatarPerfil`.
const AVATAR_DO_PERFIL: &str = "avtMeuPerfil";

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: PerfilViewModel,
    _ponte: Ponte,
}

/// O Perfil embutido no `pai`, se está.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmPerfilComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmPerfil::components_of(ui, form))
}

/// Embute o Perfil no `pai` (a aba Perfil das Configurações), se ainda não está. Sem o núcleo,
/// nada.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId) {
    if embutido(ui, pai).is_some() {
        return;
    }
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let c = match FrmPerfil::create_in(ui, pai) {
        Ok(c) => c,
        Err(erro) => {
            tracing::error!(%erro, "o Perfil não entrou nas Configurações");
            return;
        }
    };
    c.form.set_align(ui, aylis::prelude::Align::Client);
    if let Err(erro) = por_o_avatar(ui, &c) {
        tracing::warn!(%erro, "o avatar do Perfil não entrou");
    }
    let vm = PerfilViewModel::new(nucleo.clone());
    let (nome, email) = vm.dados_da_conta();
    c.edtNomePerfil.set_text(ui, nome);
    c.edtEmailPerfil.set_text(ui, email);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado_no_form(nucleo.permissoes().de_uso().assinar(), FrmPerfil::aplicar_as_permissoes);
    ponte.estado_no_form(vm.estado(), FrmPerfil::mostrar);
    // As de agora e o estado de agora já antes da primeira volta: nada pisca.
    let permissoes = nucleo.permissoes().de_uso().assinar().borrow().clone();
    let estado = vm.estado().borrow().clone();
    ui.with_form::<FrmPerfil>(form, move |frm, ui| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
        frm.aplicar_as_permissoes(ui, permissoes);
        frm.mostrar(ui, estado);
    });
}

/// Libera o Perfil embutido no `pai` (a aba saiu): os campos, a senha digitada e as pontes caem
/// com o form.
pub fn tirar_de(ui: &mut Ui, pai: ComponentId) {
    if let Some(c) = embutido(ui, pai) {
        ui.free(c.form.id);
    }
}

/// O avatar redondo, com a inicial e a foto: a classe do Conversa, posta pelo código (o form não
/// tem como declarar uma classe do app). O fundo da inicial é a `superficie`: o `avatar_fundo` é
/// a mesma cor do quadro da seção (o `fundo`), e o círculo sumiria (como o da resposta no chat).
fn por_o_avatar(ui: &mut Ui, c: &FrmPerfilComponents) -> Result<(), aylis::Error> {
    let id = ui.create(avatar::CLASSE, Some(c.lytAvatarPerfil.id))?;
    ui.set_name(id, AVATAR_DO_PERFIL)?;
    if let Some(base) = ui.control_mut(id) {
        base.set_align(Align::Client);
        base.set_hit_test(false);
    }
    ui.set_prop(id, "fill", "superficie")?;
    Ok(())
}

fn o_avatar<'a>(ui: &'a mut Ui, c: &FrmPerfilComponents) -> Option<&'a mut AvatarConversa> {
    let id = ui.find_in(c.lytAvatarPerfil.id, AVATAR_DO_PERFIL)?;
    ui.get_mut::<AvatarConversa>(id)
}

/// Um aviso no quadro dele: o de erro no vermelho de fundo, o de sucesso no verde (o texto no
/// primário, como o "Conta criada com sucesso!" do login).
fn mostrar_o_aviso(ui: &mut Ui, quadro: Panel, rotulo: Label, aviso: Option<&Aviso>) {
    quadro.set_visible(ui, aviso.is_some());
    if let Some(aviso) = aviso {
        quadro.set_fill(
            ui,
            ColorRef::token(if aviso.ok { "success_soft" } else { "danger_soft" }),
        );
        rotulo.set_text_color(ui, ColorRef::token(if aviso.ok { "texto_primario" } else { "erro" }));
        rotulo.set_text(ui, aviso.texto.clone());
    }
}

/// Os campos de cada permissão: `None` é o campo travado (não vai e não é conferido).
fn campo_se_pode(texto: String, pode: bool) -> Option<String> {
    pode.then_some(texto)
}

// A tela, as permissões e o que está nos campos ficam no form: quem mexe neles é um método dele.
impl FrmPerfil {
    /// As permissões chegaram ou mudaram: o que a pessoa pode mudar.
    pub(crate) fn aplicar_as_permissoes(&mut self, ui: &mut Ui, permissoes: PermissoesDeUso) {
        let Some(c) = FrmPerfil::components_of(ui, self.form.id) else {
            return;
        };
        let avatar = permissoes.pode(codigo::AVATAR);
        let nome = permissoes.pode(codigo::NOME);
        let email = permissoes.pode(codigo::EMAIL);
        c.btnAlterarFoto.set_visible(ui, avatar);
        c.lblSemPermissaoFoto.set_visible(ui, !avatar);
        c.edtNomePerfil.set_enabled(ui, nome);
        c.edtNomePerfil.set_hint(
            ui,
            if nome {
                String::new()
            } else {
                aylis::tr("Você não tem permissão para mudar o nome")
            },
        );
        c.edtEmailPerfil.set_enabled(ui, email);
        c.edtEmailPerfil.set_hint(
            ui,
            if email {
                String::new()
            } else {
                aylis::tr("Você não tem permissão para mudar o e-mail")
            },
        );
        c.lytSalvarDados.set_visible(ui, nome || email);
        c.pnlSenhaPerfil.set_visible(ui, permissoes.pode(codigo::SENHA));
        self.data.permissoes = permissoes;
        let estado = self.data.tela.as_ref().map(|t| t.vm.estado().borrow().clone());
        if let Some(estado) = estado {
            self.mostrar(ui, estado);
        }
    }

    /// O estado do ViewModel na tela (a ponte chama, na thread da tela).
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoPerfil) {
        let Some(c) = FrmPerfil::components_of(ui, self.form.id) else {
            return;
        };
        if let Some(a) = o_avatar(ui, &c) {
            a.display_name = estado.nome.clone();
        }
        self.mostrar_a_foto(ui, &c, estado.foto.clone());
        let pode_a_foto = self.data.permissoes.pode(codigo::AVATAR);
        c.btnAlterarFoto.set_text(
            ui,
            if estado.enviando_foto {
                aylis::tr("Enviando...")
            } else {
                aylis::tr("Alterar foto")
            },
        );
        c.btnAlterarFoto.set_enabled(ui, !estado.enviando_foto);
        c.btnRemoverFoto.set_visible(ui, pode_a_foto && estado.foto.is_some());
        c.btnRemoverFoto.set_enabled(ui, !estado.enviando_foto);
        c.lblAvisoFoto.set_visible(ui, estado.aviso_foto.is_some());
        c.lblAvisoFoto
            .set_text(ui, estado.aviso_foto.clone().unwrap_or_default());

        // O texto do erro vem do servidor: só o pronto passa pelas marcas (o negrito do tamanho).
        let (espaco, com_marcas) = match &estado.espaco {
            EspacoUsado::Calculando => (aylis::tr("Calculando..."), false),
            EspacoUsado::Pronto(bytes) => (texto_do_espaco(*bytes), true),
            EspacoUsado::Erro(texto) => (texto.clone(), false),
        };
        c.lblEspacoUsado.set_markup(ui, com_marcas);
        c.lblEspacoUsado.set_text(ui, espaco);

        c.btnSalvarDados.set_text(
            ui,
            if estado.salvando_dados {
                aylis::tr("Salvando...")
            } else {
                aylis::tr("Salvar dados")
            },
        );
        c.btnSalvarDados.set_enabled(ui, !estado.salvando_dados);
        mostrar_o_aviso(ui, c.pnlAvisoDados, c.lblAvisoDados, estado.aviso_dados.as_ref());

        c.btnSalvarSenha.set_text(
            ui,
            if estado.salvando_senha {
                aylis::tr("Salvando...")
            } else {
                aylis::tr("Salvar senha")
            },
        );
        c.btnSalvarSenha.set_enabled(ui, !estado.salvando_senha);
        mostrar_o_aviso(ui, c.pnlAvisoSenha, c.lblAvisoSenha, estado.aviso_senha.as_ref());
        if estado.senhas_trocadas != self.data.senhas_limpas {
            self.data.senhas_limpas = estado.senhas_trocadas;
            for campo in [c.edtSenhaAtual, c.edtNovaSenha, c.edtConfirmarSenha] {
                campo.set_text(ui, "");
            }
        }
        ui.invalidate();
    }

    /// A foto no avatar: troca só quando a origem muda (a imagem não é lida de novo a cada estado).
    /// A da sessão é baixada (4.5) e entra se ainda for a dela quando chegar; até lá, a inicial.
    fn mostrar_a_foto(&mut self, ui: &mut Ui, c: &FrmPerfilComponents, foto: Option<FotoDoPerfil>) {
        if self.data.foto == foto {
            return;
        }
        self.data.foto.clone_from(&foto);
        match foto {
            Some(FotoDoPerfil::Posta(jpeg)) => {
                if let Some(a) = o_avatar(ui, c) {
                    a.set_foto(Some(Image::encoded(jpeg.to_vec())));
                }
            }
            Some(FotoDoPerfil::Baixada(identificador)) => {
                if let Some(a) = o_avatar(ui, c) {
                    a.set_foto(None);
                }
                let form = self.form.id;
                let origem = OrigemDoAnexo::Servidor(identificador.clone());
                miniaturas::carregar(ui, origem, conversa_dados::LADO_DO_AVATAR, move |ui, pronta| {
                    let Some(pronta) = pronta else {
                        return;
                    };
                    ui.with_form::<FrmPerfil>(form, move |frm, ui| {
                        let ainda =
                            matches!(&frm.data.foto, Some(FotoDoPerfil::Baixada(agora)) if *agora == identificador);
                        if let (true, Some(c)) = (ainda, FrmPerfil::components_of(ui, frm.form.id))
                            && let Some(a) = o_avatar(ui, &c)
                        {
                            a.set_foto(Some(Image::encoded(pronta.bytes)));
                            ui.invalidate();
                        }
                    });
                });
            }
            None => {
                if let Some(a) = o_avatar(ui, c) {
                    a.set_foto(None);
                }
            }
        }
    }

    /// "Salvar dados" (o botão ou o Enter num dos campos): só os campos que a pessoa pode mudar.
    pub(crate) fn salvar_os_dados(&mut self, ui: &mut Ui) {
        let Some(c) = FrmPerfil::components_of(ui, self.form.id) else {
            return;
        };
        let permissoes = &self.data.permissoes;
        let nome = campo_se_pode(c.edtNomePerfil.text(ui), permissoes.pode(codigo::NOME));
        let email = campo_se_pode(c.edtEmailPerfil.text(ui), permissoes.pode(codigo::EMAIL));
        if let Some(tela) = &self.data.tela {
            tela.vm.salvar_dados(nome.as_deref(), email.as_deref());
        }
    }

    /// "Salvar senha" (o botão ou o Enter num dos três campos): as senhas saem dos campos só aqui
    /// e vão direto ao ViewModel.
    pub(crate) fn salvar_a_senha(&mut self, ui: &mut Ui) {
        let (Some(c), Some(tela)) = (FrmPerfil::components_of(ui, self.form.id), &self.data.tela) else {
            return;
        };
        if !self.data.permissoes.pode(codigo::SENHA) {
            return;
        }
        tela.vm.salvar_senha(
            c.edtSenhaAtual.text(ui),
            c.edtNovaSenha.text(ui),
            c.edtConfirmarSenha.text(ui),
        );
    }
}

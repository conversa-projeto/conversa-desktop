//! O que a IDE do Iron refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use iron::prelude::Ui;
use iron::prelude::instances::form_handler;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

#[path = "../src/forms/exemplo.rs"]
pub mod exemplo;

#[path = "../src/forms/confirmacao.rs"]
pub mod confirmacao;

#[path = "../src/forms/estado.rs"]
pub mod estado;

#[path = "../src/forms/componentes.rs"]
pub mod componentes;

#[path = "../src/forms/servidor.rs"]
pub mod servidor;

#[path = "../src/forms/login.rs"]
pub mod login;

#[path = "../src/forms/cadastro.rs"]
pub mod cadastro;

#[path = "../src/forms/conversas.rs"]
pub mod conversas;

#[path = "../src/forms/criar_grupo.rs"]
pub mod criar_grupo;

#[path = "../src/forms/dados_do_grupo.rs"]
pub mod dados_do_grupo;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.form_show", form_handler(FrmPrincipal::form_show));
    ui.register_handler("frmPrincipal.form_activate", form_handler(FrmPrincipal::form_activate));
    ui.register_handler(
        "frmPrincipal.trayIcone_click",
        form_handler(FrmPrincipal::trayIcone_click),
    );
    ui.register_handler(
        "frmPrincipal.trayIcone_menu",
        form_handler(FrmPrincipal::trayIcone_menu),
    );
    ui.register_handler(
        "frmPrincipal.btnSecao_click",
        form_handler(FrmPrincipal::btnSecao_click),
    );
    ui.register_handler(
        "frmPrincipal.btnSairDaConta_click",
        form_handler(FrmPrincipal::btnSairDaConta_click),
    );
    ui.register_form_class("frmExemplo", FrmExemplo::bind);
    ui.register_handler("frmExemplo.form_show", form_handler(FrmExemplo::form_show));
    ui.register_handler("frmExemplo.form_close", form_handler(FrmExemplo::form_close));
    ui.register_handler(
        "frmExemplo.btnRecarregar_click",
        form_handler(FrmExemplo::btnRecarregar_click),
    );
    ui.register_form_class("frmConfirmacao", FrmConfirmacao::bind);
    ui.register_handler(
        "frmConfirmacao.form_key_down",
        form_handler(FrmConfirmacao::form_key_down),
    );
    ui.register_form_class("frmEstado", FrmEstado::bind);
    ui.register_handler("frmEstado.estErro_action", form_handler(FrmEstado::estErro_action));
    ui.register_form_class("frmComponentes", FrmComponentes::bind);
    ui.register_handler("frmComponentes.form_show", form_handler(FrmComponentes::form_show));
    ui.register_handler("frmComponentes.form_close", form_handler(FrmComponentes::form_close));
    ui.register_handler(
        "frmComponentes.bnrAviso_close",
        form_handler(FrmComponentes::bnrAviso_close),
    );
    ui.register_handler(
        "frmComponentes.btnConfirmar_click",
        form_handler(FrmComponentes::btnConfirmar_click),
    );
    ui.register_handler(
        "frmComponentes.btnPerigo_click",
        form_handler(FrmComponentes::btnPerigo_click),
    );
    ui.register_handler(
        "frmComponentes.btnAviso_click",
        form_handler(FrmComponentes::btnAviso_click),
    );
    ui.register_handler(
        "frmComponentes.btnFaixa_click",
        form_handler(FrmComponentes::btnFaixa_click),
    );
    ui.register_handler(
        "frmComponentes.btnCarregando_click",
        form_handler(FrmComponentes::btnCarregando_click),
    );
    ui.register_handler(
        "frmComponentes.btnVazio_click",
        form_handler(FrmComponentes::btnVazio_click),
    );
    ui.register_handler(
        "frmComponentes.btnErro_click",
        form_handler(FrmComponentes::btnErro_click),
    );
    ui.register_handler(
        "frmComponentes.btnConteudo_click",
        form_handler(FrmComponentes::btnConteudo_click),
    );
    ui.register_form_class("frmServidor", FrmServidor::bind);
    ui.register_handler("frmServidor.form_show", form_handler(FrmServidor::form_show));
    ui.register_handler("frmServidor.form_key_down", form_handler(FrmServidor::form_key_down));
    ui.register_handler(
        "frmServidor.edtEndereco_change",
        form_handler(FrmServidor::edtEndereco_change),
    );
    ui.register_handler(
        "frmServidor.edtEndereco_key_down",
        form_handler(FrmServidor::edtEndereco_key_down),
    );
    ui.register_handler(
        "frmServidor.btnSalvar_click",
        form_handler(FrmServidor::btnSalvar_click),
    );
    ui.register_handler(
        "frmServidor.btnTestar_click",
        form_handler(FrmServidor::btnTestar_click),
    );
    ui.register_form_class("frmLogin", FrmLogin::bind);
    ui.register_handler("frmLogin.edtUsuario_change", form_handler(FrmLogin::edtUsuario_change));
    ui.register_handler("frmLogin.edtCampo_key_down", form_handler(FrmLogin::edtCampo_key_down));
    ui.register_handler("frmLogin.edtSenha_change", form_handler(FrmLogin::edtSenha_change));
    ui.register_handler("frmLogin.btnEntrar_click", form_handler(FrmLogin::btnEntrar_click));
    ui.register_handler(
        "frmLogin.btnCriarConta_click",
        form_handler(FrmLogin::btnCriarConta_click),
    );
    ui.register_handler(
        "frmLogin.btnTrocarServidor_click",
        form_handler(FrmLogin::btnTrocarServidor_click),
    );
    ui.register_form_class("frmCadastro", FrmCadastro::bind);
    ui.register_handler("frmCadastro.edtNome_change", form_handler(FrmCadastro::edtNome_change));
    ui.register_handler(
        "frmCadastro.edtCampo_key_down",
        form_handler(FrmCadastro::edtCampo_key_down),
    );
    ui.register_handler(
        "frmCadastro.edtUsuario_change",
        form_handler(FrmCadastro::edtUsuario_change),
    );
    ui.register_handler(
        "frmCadastro.edtEmail_change",
        form_handler(FrmCadastro::edtEmail_change),
    );
    ui.register_handler(
        "frmCadastro.edtSenha_change",
        form_handler(FrmCadastro::edtSenha_change),
    );
    ui.register_handler(
        "frmCadastro.btnCadastrar_click",
        form_handler(FrmCadastro::btnCadastrar_click),
    );
    ui.register_handler(
        "frmCadastro.btnJaTenhoConta_click",
        form_handler(FrmCadastro::btnJaTenhoConta_click),
    );
    ui.register_form_class("frmConversas", FrmConversas::bind);
    ui.register_handler(
        "frmConversas.btnNovoGrupo_click",
        form_handler(FrmConversas::btnNovoGrupo_click),
    );
    ui.register_handler(
        "frmConversas.edtBusca_change",
        form_handler(FrmConversas::edtBusca_change),
    );
    ui.register_handler(
        "frmConversas.pmnConversa_popup",
        form_handler(FrmConversas::pmnConversa_popup),
    );
    ui.register_handler(
        "frmConversas.mniFixar_click",
        form_handler(FrmConversas::mniFixar_click),
    );
    ui.register_handler(
        "frmConversas.mniDesafixar_click",
        form_handler(FrmConversas::mniDesafixar_click),
    );
    ui.register_handler(
        "frmConversas.mniArquivar_click",
        form_handler(FrmConversas::mniArquivar_click),
    );
    ui.register_handler(
        "frmConversas.mniDesarquivar_click",
        form_handler(FrmConversas::mniDesarquivar_click),
    );
    ui.register_handler(
        "frmConversas.mniDadosDoGrupo_click",
        form_handler(FrmConversas::mniDadosDoGrupo_click),
    );
    ui.register_handler(
        "frmConversas.lstConversas_bind",
        form_handler(FrmConversas::lstConversas_bind),
    );
    ui.register_form_class("frmCriarGrupo", FrmCriarGrupo::bind);
    ui.register_handler(
        "frmCriarGrupo.form_key_down",
        form_handler(FrmCriarGrupo::form_key_down),
    );
    ui.register_handler(
        "frmCriarGrupo.edtNome_change",
        form_handler(FrmCriarGrupo::edtNome_change),
    );
    ui.register_handler(
        "frmCriarGrupo.edtFiltro_change",
        form_handler(FrmCriarGrupo::edtFiltro_change),
    );
    ui.register_handler(
        "frmCriarGrupo.btnCriar_click",
        form_handler(FrmCriarGrupo::btnCriar_click),
    );
    ui.register_handler(
        "frmCriarGrupo.lstMembros_bind",
        form_handler(FrmCriarGrupo::lstMembros_bind),
    );
    ui.register_form_class("frmDadosDoGrupo", FrmDadosDoGrupo::bind);
    ui.register_handler(
        "frmDadosDoGrupo.btnFechar_click",
        form_handler(FrmDadosDoGrupo::btnFechar_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnRenomear_click",
        form_handler(FrmDadosDoGrupo::btnRenomear_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.edtNome_change",
        form_handler(FrmDadosDoGrupo::edtNome_change),
    );
    ui.register_handler(
        "frmDadosDoGrupo.edtNome_key_down",
        form_handler(FrmDadosDoGrupo::edtNome_key_down),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnAdicionar_click",
        form_handler(FrmDadosDoGrupo::btnAdicionar_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.edtBuscaContato_change",
        form_handler(FrmDadosDoGrupo::edtBuscaContato_change),
    );
    ui.register_handler(
        "frmDadosDoGrupo.lstCandidatos_bind",
        form_handler(FrmDadosDoGrupo::lstCandidatos_bind),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnSairDoGrupo_click",
        form_handler(FrmDadosDoGrupo::btnSairDoGrupo_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.lstMembros_bind",
        form_handler(FrmDadosDoGrupo::lstMembros_bind),
    );
}

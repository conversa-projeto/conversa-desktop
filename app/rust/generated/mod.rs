//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

#[path = "../src/forms/exemplo/exemplo.rs"]
pub mod exemplo_exemplo;

#[path = "../src/forms/componentes/confirmacao.rs"]
pub mod componentes_confirmacao;

#[path = "../src/forms/componentes/estado.rs"]
pub mod componentes_estado;

#[path = "../src/forms/componentes/componentes.rs"]
pub mod componentes_componentes;

#[path = "../src/forms/servidor/servidor.rs"]
pub mod servidor_servidor;

#[path = "../src/forms/login/login.rs"]
pub mod login_login;

#[path = "../src/forms/cadastro/cadastro.rs"]
pub mod cadastro_cadastro;

#[path = "../src/forms/conversas/conversas.rs"]
pub mod conversas_conversas;

#[path = "../src/forms/pesquisa/pesquisa.rs"]
pub mod pesquisa_pesquisa;

#[path = "../src/forms/criar_grupo/criar_grupo.rs"]
pub mod criar_grupo_criar_grupo;

#[path = "../src/forms/dados_do_grupo/dados_do_grupo.rs"]
pub mod dados_do_grupo_dados_do_grupo;

#[path = "../src/forms/pastas/pastas.rs"]
pub mod pastas_pastas;

#[path = "../src/forms/chat/chat.rs"]
pub mod chat_chat;

#[path = "../src/forms/pasta_aberta/pasta_aberta.rs"]
pub mod pasta_aberta_pasta_aberta;

#[path = "../src/forms/chat/selecao.rs"]
pub mod chat_selecao;

#[path = "../src/forms/chat/soltar_arquivos.rs"]
pub mod chat_soltar_arquivos;

#[path = "../src/forms/chat/pesquisa_na_conversa.rs"]
pub mod chat_pesquisa_na_conversa;

#[path = "../src/forms/visualizador_pdf/visualizador_pdf.rs"]
pub mod visualizador_pdf_visualizador_pdf;

#[path = "../src/forms/visualizador_office/visualizador_office.rs"]
pub mod visualizador_office_visualizador_office;

#[path = "../src/forms/visualizador/visualizador.rs"]
pub mod visualizador_visualizador;

#[path = "../src/forms/arquivos/arquivo_salvo.rs"]
pub mod arquivos_arquivo_salvo;

#[path = "../src/forms/chat/gravacao.rs"]
pub mod chat_gravacao;

#[path = "../src/forms/camera/camera.rs"]
pub mod camera_camera;

#[path = "../src/forms/visualizador_video/visualizador_video.rs"]
pub mod visualizador_video_visualizador_video;

#[path = "../src/forms/toasts/toast.rs"]
pub mod toasts_toast;

#[path = "../src/forms/chamada/recebida.rs"]
pub mod chamada_recebida;

#[path = "../src/forms/janela_conversa/janela_conversa.rs"]
pub mod janela_conversa_janela_conversa;

#[path = "../src/forms/chamada/chamando.rs"]
pub mod chamada_chamando;

#[path = "../src/forms/chamada/escolher_tela.rs"]
pub mod chamada_escolher_tela;

#[path = "../src/forms/chamada/adicionar.rs"]
pub mod chamada_adicionar;

#[path = "../src/forms/chamadas/chamadas.rs"]
pub mod chamadas_chamadas;

#[path = "../src/forms/chat_da_ligacao/chat_da_ligacao.rs"]
pub mod chat_da_ligacao_chat_da_ligacao;

#[path = "../src/forms/atividades/atividades.rs"]
pub mod atividades_atividades;

#[path = "../src/forms/anexos/anexos.rs"]
pub mod anexos_anexos;

#[path = "../src/forms/configuracoes/configuracoes.rs"]
pub mod configuracoes_configuracoes;

#[path = "../src/forms/configuracoes/registro.rs"]
pub mod configuracoes_registro;

#[path = "../src/forms/configuracoes/perfil.rs"]
pub mod configuracoes_perfil;

#[path = "../src/forms/perfil_usuario/perfil_usuario.rs"]
pub mod perfil_usuario_perfil_usuario;

#[path = "../src/forms/configuracoes/sistema.rs"]
pub mod configuracoes_sistema;

#[path = "../src/forms/configuracoes/dispositivos.rs"]
pub mod configuracoes_dispositivos;

#[path = "../src/forms/configuracoes/acessos.rs"]
pub mod configuracoes_acessos;

#[path = "../src/forms/configuracoes/cores.rs"]
pub mod configuracoes_cores;

#[path = "../src/forms/chat/encaminhar.rs"]
pub mod chat_encaminhar;

#[path = "../src/forms/chat/agendar.rs"]
pub mod chat_agendar;

#[path = "../src/forms/chat/quem_precisa_confirmar.rs"]
pub mod chat_quem_precisa_confirmar;

#[path = "../src/forms/chat/inserir_codigo.rs"]
pub mod chat_inserir_codigo;

#[path = "../src/forms/chat/nova_votacao.rs"]
pub mod chat_nova_votacao;

#[path = "../src/forms/chat/prazo_votacao.rs"]
pub mod chat_prazo_votacao;

#[path = "../src/forms/chat/agendadas.rs"]
pub mod chat_agendadas;

#[path = "../src/forms/chat/figurinhas.rs"]
pub mod chat_figurinhas;

#[path = "../src/forms/chat/resumo_conversa.rs"]
pub mod chat_resumo_conversa;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler(
        "frmPrincipal.form_show",
        aylis::prelude::instances::form_handler(FrmPrincipal::form_show),
    );
    ui.register_handler(
        "frmPrincipal.form_activate",
        aylis::prelude::instances::form_handler(FrmPrincipal::form_activate),
    );
    ui.register_handler(
        "frmPrincipal.form_deactivate",
        aylis::prelude::instances::form_handler(FrmPrincipal::form_deactivate),
    );
    ui.register_handler(
        "frmPrincipal.form_minimize",
        aylis::prelude::instances::form_handler(FrmPrincipal::form_minimize),
    );
    ui.register_handler(
        "frmPrincipal.form_restore",
        aylis::prelude::instances::form_handler(FrmPrincipal::form_restore),
    );
    ui.register_handler(
        "frmPrincipal.form_close_query",
        aylis::prelude::instances::form_handler(FrmPrincipal::form_close_query),
    );
    ui.register_handler(
        "frmPrincipal.form_key_down",
        aylis::prelude::instances::form_handler(FrmPrincipal::form_key_down),
    );
    ui.register_handler(
        "frmPrincipal.trayIcone_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::trayIcone_click),
    );
    ui.register_handler(
        "frmPrincipal.trayIcone_menu",
        aylis::prelude::instances::form_handler(FrmPrincipal::trayIcone_menu),
    );
    ui.register_handler(
        "frmPrincipal.trayIcone_context",
        aylis::prelude::instances::form_handler(FrmPrincipal::trayIcone_context),
    );
    ui.register_handler(
        "frmPrincipal.btnVoltarParaAChamada_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::btnVoltarParaAChamada_click),
    );
    ui.register_handler(
        "frmPrincipal.btnTentarAgora_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::btnTentarAgora_click),
    );
    ui.register_handler(
        "frmPrincipal.btnSecao_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::btnSecao_click),
    );
    ui.register_handler(
        "frmPrincipal.btnOcultarMenu_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::btnOcultarMenu_click),
    );
    ui.register_handler(
        "frmPrincipal.btnSairDaConta_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::btnSairDaConta_click),
    );
    ui.register_handler(
        "frmPrincipal.zonConversa_change",
        aylis::prelude::instances::form_handler(FrmPrincipal::zonConversa_change),
    );
    ui.register_handler(
        "frmPrincipal.zonConversa_file_enter",
        aylis::prelude::instances::form_handler(FrmPrincipal::zonConversa_file_enter),
    );
    ui.register_handler(
        "frmPrincipal.zonConversa_file_leave",
        aylis::prelude::instances::form_handler(FrmPrincipal::zonConversa_file_leave),
    );
    ui.register_handler(
        "frmPrincipal.btnMostrarMenu_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::btnMostrarMenu_click),
    );
    ui.register_handler(
        "frmPrincipal.mniNaoPerturbe30_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::mniNaoPerturbe30_click),
    );
    ui.register_handler(
        "frmPrincipal.mniNaoPerturbe1h_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::mniNaoPerturbe1h_click),
    );
    ui.register_handler(
        "frmPrincipal.mniNaoPerturbe2h_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::mniNaoPerturbe2h_click),
    );
    ui.register_handler(
        "frmPrincipal.mniNaoPerturbe8h_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::mniNaoPerturbe8h_click),
    );
    ui.register_handler(
        "frmPrincipal.mniNaoPerturbeDesligar_click",
        aylis::prelude::instances::form_handler(FrmPrincipal::mniNaoPerturbeDesligar_click),
    );
    ui.register_handler(
        "frmPrincipal.tmrZoom_timer",
        aylis::prelude::instances::form_handler(FrmPrincipal::tmrZoom_timer),
    );
    ui.register_handler(
        "frmPrincipal.appAtalhos_key_down",
        aylis::prelude::instances::form_handler(FrmPrincipal::appAtalhos_key_down),
    );
    ui.register_form_class("frmExemplo", FrmExemplo::bind);
    ui.register_handler(
        "frmExemplo.form_show",
        aylis::prelude::instances::form_handler(FrmExemplo::form_show),
    );
    ui.register_handler(
        "frmExemplo.form_close",
        aylis::prelude::instances::form_handler(FrmExemplo::form_close),
    );
    ui.register_handler(
        "frmExemplo.btnRecarregar_click",
        aylis::prelude::instances::form_handler(FrmExemplo::btnRecarregar_click),
    );
    ui.register_form_class("frmConfirmacao", FrmConfirmacao::bind);
    ui.register_handler(
        "frmConfirmacao.form_key_down",
        aylis::prelude::instances::form_handler(FrmConfirmacao::form_key_down),
    );
    ui.register_form_class("frmEstado", FrmEstado::bind);
    ui.register_handler(
        "frmEstado.estErro_action",
        aylis::prelude::instances::form_handler(FrmEstado::estErro_action),
    );
    ui.register_form_class("frmComponentes", FrmComponentes::bind);
    ui.register_handler(
        "frmComponentes.form_show",
        aylis::prelude::instances::form_handler(FrmComponentes::form_show),
    );
    ui.register_handler(
        "frmComponentes.form_close",
        aylis::prelude::instances::form_handler(FrmComponentes::form_close),
    );
    ui.register_handler(
        "frmComponentes.bnrAviso_close",
        aylis::prelude::instances::form_handler(FrmComponentes::bnrAviso_close),
    );
    ui.register_handler(
        "frmComponentes.btnConfirmar_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnConfirmar_click),
    );
    ui.register_handler(
        "frmComponentes.btnPerigo_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnPerigo_click),
    );
    ui.register_handler(
        "frmComponentes.btnAviso_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnAviso_click),
    );
    ui.register_handler(
        "frmComponentes.btnFaixa_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnFaixa_click),
    );
    ui.register_handler(
        "frmComponentes.btnCarregando_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnCarregando_click),
    );
    ui.register_handler(
        "frmComponentes.btnVazio_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnVazio_click),
    );
    ui.register_handler(
        "frmComponentes.btnErro_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnErro_click),
    );
    ui.register_handler(
        "frmComponentes.btnConteudo_click",
        aylis::prelude::instances::form_handler(FrmComponentes::btnConteudo_click),
    );
    ui.register_form_class("frmServidor", FrmServidor::bind);
    ui.register_handler(
        "frmServidor.form_show",
        aylis::prelude::instances::form_handler(FrmServidor::form_show),
    );
    ui.register_handler(
        "frmServidor.form_key_down",
        aylis::prelude::instances::form_handler(FrmServidor::form_key_down),
    );
    ui.register_handler(
        "frmServidor.edtEndereco_change",
        aylis::prelude::instances::form_handler(FrmServidor::edtEndereco_change),
    );
    ui.register_handler(
        "frmServidor.edtEndereco_key_down",
        aylis::prelude::instances::form_handler(FrmServidor::edtEndereco_key_down),
    );
    ui.register_handler(
        "frmServidor.btnSalvar_click",
        aylis::prelude::instances::form_handler(FrmServidor::btnSalvar_click),
    );
    ui.register_handler(
        "frmServidor.btnTestar_click",
        aylis::prelude::instances::form_handler(FrmServidor::btnTestar_click),
    );
    ui.register_form_class("frmLogin", FrmLogin::bind);
    ui.register_handler(
        "frmLogin.edtUsuario_change",
        aylis::prelude::instances::form_handler(FrmLogin::edtUsuario_change),
    );
    ui.register_handler(
        "frmLogin.edtCampo_key_down",
        aylis::prelude::instances::form_handler(FrmLogin::edtCampo_key_down),
    );
    ui.register_handler(
        "frmLogin.edtSenha_change",
        aylis::prelude::instances::form_handler(FrmLogin::edtSenha_change),
    );
    ui.register_handler(
        "frmLogin.btnEntrar_click",
        aylis::prelude::instances::form_handler(FrmLogin::btnEntrar_click),
    );
    ui.register_handler(
        "frmLogin.btnCriarConta_click",
        aylis::prelude::instances::form_handler(FrmLogin::btnCriarConta_click),
    );
    ui.register_handler(
        "frmLogin.btnTrocarServidor_click",
        aylis::prelude::instances::form_handler(FrmLogin::btnTrocarServidor_click),
    );
    ui.register_form_class("frmCadastro", FrmCadastro::bind);
    ui.register_handler(
        "frmCadastro.edtNome_change",
        aylis::prelude::instances::form_handler(FrmCadastro::edtNome_change),
    );
    ui.register_handler(
        "frmCadastro.edtCampo_key_down",
        aylis::prelude::instances::form_handler(FrmCadastro::edtCampo_key_down),
    );
    ui.register_handler(
        "frmCadastro.edtUsuario_change",
        aylis::prelude::instances::form_handler(FrmCadastro::edtUsuario_change),
    );
    ui.register_handler(
        "frmCadastro.edtEmail_change",
        aylis::prelude::instances::form_handler(FrmCadastro::edtEmail_change),
    );
    ui.register_handler(
        "frmCadastro.edtSenha_change",
        aylis::prelude::instances::form_handler(FrmCadastro::edtSenha_change),
    );
    ui.register_handler(
        "frmCadastro.btnCadastrar_click",
        aylis::prelude::instances::form_handler(FrmCadastro::btnCadastrar_click),
    );
    ui.register_handler(
        "frmCadastro.btnJaTenhoConta_click",
        aylis::prelude::instances::form_handler(FrmCadastro::btnJaTenhoConta_click),
    );
    ui.register_form_class("frmConversas", FrmConversas::bind);
    ui.register_handler(
        "frmConversas.btnNovoGrupo_click",
        aylis::prelude::instances::form_handler(FrmConversas::btnNovoGrupo_click),
    );
    ui.register_handler(
        "frmConversas.btnPesquisarTodos_click",
        aylis::prelude::instances::form_handler(FrmConversas::btnPesquisarTodos_click),
    );
    ui.register_handler(
        "frmConversas.edtBusca_change",
        aylis::prelude::instances::form_handler(FrmConversas::edtBusca_change),
    );
    ui.register_handler(
        "frmConversas.pmnConversa_popup",
        aylis::prelude::instances::form_handler(FrmConversas::pmnConversa_popup),
    );
    ui.register_handler(
        "frmConversas.mniFixar_click",
        aylis::prelude::instances::form_handler(FrmConversas::mniFixar_click),
    );
    ui.register_handler(
        "frmConversas.mniDesafixar_click",
        aylis::prelude::instances::form_handler(FrmConversas::mniDesafixar_click),
    );
    ui.register_handler(
        "frmConversas.mniArquivar_click",
        aylis::prelude::instances::form_handler(FrmConversas::mniArquivar_click),
    );
    ui.register_handler(
        "frmConversas.mniDesarquivar_click",
        aylis::prelude::instances::form_handler(FrmConversas::mniDesarquivar_click),
    );
    ui.register_handler(
        "frmConversas.mniDadosDoGrupo_click",
        aylis::prelude::instances::form_handler(FrmConversas::mniDadosDoGrupo_click),
    );
    ui.register_handler(
        "frmConversas.mniNovaJanela_click",
        aylis::prelude::instances::form_handler(FrmConversas::mniNovaJanela_click),
    );
    ui.register_handler(
        "frmConversas.lstConversas_bind",
        aylis::prelude::instances::form_handler(FrmConversas::lstConversas_bind),
    );
    ui.register_form_class("frmPesquisa", FrmPesquisa::bind);
    ui.register_handler(
        "frmPesquisa.btnCancelarPesquisa_click",
        aylis::prelude::instances::form_handler(FrmPesquisa::btnCancelarPesquisa_click),
    );
    ui.register_handler(
        "frmPesquisa.edtPesquisaTodos_key_down",
        aylis::prelude::instances::form_handler(FrmPesquisa::edtPesquisaTodos_key_down),
    );
    ui.register_handler(
        "frmPesquisa.lstResultados_bind",
        aylis::prelude::instances::form_handler(FrmPesquisa::lstResultados_bind),
    );
    ui.register_form_class("frmCriarGrupo", FrmCriarGrupo::bind);
    ui.register_handler(
        "frmCriarGrupo.form_key_down",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::form_key_down),
    );
    ui.register_handler(
        "frmCriarGrupo.dlgImagem_select",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::dlgImagem_select),
    );
    ui.register_handler(
        "frmCriarGrupo.btnImagem_click",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::btnImagem_click),
    );
    ui.register_handler(
        "frmCriarGrupo.btnEmoji_click",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::btnEmoji_click),
    );
    ui.register_handler(
        "frmCriarGrupo.btnRemoverAvatar_click",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::btnRemoverAvatar_click),
    );
    ui.register_handler(
        "frmCriarGrupo.pkrEmoji_select",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::pkrEmoji_select),
    );
    ui.register_handler(
        "frmCriarGrupo.edtNome_change",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::edtNome_change),
    );
    ui.register_handler(
        "frmCriarGrupo.edtFiltro_change",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::edtFiltro_change),
    );
    ui.register_handler(
        "frmCriarGrupo.btnCriar_click",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::btnCriar_click),
    );
    ui.register_handler(
        "frmCriarGrupo.lstMembros_bind",
        aylis::prelude::instances::form_handler(FrmCriarGrupo::lstMembros_bind),
    );
    ui.register_form_class("frmDadosDoGrupo", FrmDadosDoGrupo::bind);
    ui.register_handler(
        "frmDadosDoGrupo.dlgImagem_select",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::dlgImagem_select),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnFechar_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnFechar_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnImagem_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnImagem_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnEmoji_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnEmoji_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnRemoverAvatar_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnRemoverAvatar_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.pkrEmoji_select",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::pkrEmoji_select),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnRenomear_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnRenomear_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.edtNome_change",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::edtNome_change),
    );
    ui.register_handler(
        "frmDadosDoGrupo.edtNome_key_down",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::edtNome_key_down),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnAdicionar_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnAdicionar_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.edtBuscaContato_change",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::edtBuscaContato_change),
    );
    ui.register_handler(
        "frmDadosDoGrupo.lstCandidatos_bind",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::lstCandidatos_bind),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnSairDoGrupo_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnSairDoGrupo_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.btnVerAnexos_click",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::btnVerAnexos_click),
    );
    ui.register_handler(
        "frmDadosDoGrupo.lstMembros_bind",
        aylis::prelude::instances::form_handler(FrmDadosDoGrupo::lstMembros_bind),
    );
    ui.register_form_class("frmPastas", FrmPastas::bind);
    ui.register_handler(
        "frmPastas.btnFechar_click",
        aylis::prelude::instances::form_handler(FrmPastas::btnFechar_click),
    );
    ui.register_handler(
        "frmPastas.btnNovaPasta_click",
        aylis::prelude::instances::form_handler(FrmPastas::btnNovaPasta_click),
    );
    ui.register_handler(
        "frmPastas.edtNovaPasta_key_down",
        aylis::prelude::instances::form_handler(FrmPastas::edtNovaPasta_key_down),
    );
    ui.register_handler(
        "frmPastas.edtNovaPasta_exit",
        aylis::prelude::instances::form_handler(FrmPastas::edtNovaPasta_exit),
    );
    ui.register_handler(
        "frmPastas.btnSugerirPastas_click",
        aylis::prelude::instances::form_handler(FrmPastas::btnSugerirPastas_click),
    );
    ui.register_handler(
        "frmPastas.lstSugestoes_bind",
        aylis::prelude::instances::form_handler(FrmPastas::lstSugestoes_bind),
    );
    ui.register_handler(
        "frmPastas.btnAceitarTodas_click",
        aylis::prelude::instances::form_handler(FrmPastas::btnAceitarTodas_click),
    );
    ui.register_handler(
        "frmPastas.lstPastas_bind",
        aylis::prelude::instances::form_handler(FrmPastas::lstPastas_bind),
    );
    ui.register_form_class("frmChat", FrmChat::bind);
    ui.register_handler(
        "frmChat.dlgAnexos_select",
        aylis::prelude::instances::form_handler(FrmChat::dlgAnexos_select),
    );
    ui.register_handler(
        "frmChat.mniArquivo_click",
        aylis::prelude::instances::form_handler(FrmChat::mniArquivo_click),
    );
    ui.register_handler(
        "frmChat.mniCamera_click",
        aylis::prelude::instances::form_handler(FrmChat::mniCamera_click),
    );
    ui.register_handler(
        "frmChat.mniFigurinha_click",
        aylis::prelude::instances::form_handler(FrmChat::mniFigurinha_click),
    );
    ui.register_handler(
        "frmChat.mniVotacao_click",
        aylis::prelude::instances::form_handler(FrmChat::mniVotacao_click),
    );
    ui.register_handler(
        "frmChat.mniPostagem_click",
        aylis::prelude::instances::form_handler(FrmChat::mniPostagem_click),
    );
    ui.register_handler(
        "frmChat.mniConfirmarLeitura_click",
        aylis::prelude::instances::form_handler(FrmChat::mniConfirmarLeitura_click),
    );
    ui.register_handler(
        "frmChat.btnPesquisar_click",
        aylis::prelude::instances::form_handler(FrmChat::btnPesquisar_click),
    );
    ui.register_handler(
        "frmChat.btnPastas_click",
        aylis::prelude::instances::form_handler(FrmChat::btnPastas_click),
    );
    ui.register_handler(
        "frmChat.btnResumirConversa_click",
        aylis::prelude::instances::form_handler(FrmChat::btnResumirConversa_click),
    );
    ui.register_handler(
        "frmChat.btnParticipantes_click",
        aylis::prelude::instances::form_handler(FrmChat::btnParticipantes_click),
    );
    ui.register_handler(
        "frmChat.btnChamadaTela_click",
        aylis::prelude::instances::form_handler(FrmChat::btnChamadaTela_click),
    );
    ui.register_handler(
        "frmChat.btnChamadaVideo_click",
        aylis::prelude::instances::form_handler(FrmChat::btnChamadaVideo_click),
    );
    ui.register_handler(
        "frmChat.btnChamadaVoz_click",
        aylis::prelude::instances::form_handler(FrmChat::btnChamadaVoz_click),
    );
    ui.register_handler(
        "frmChat.pnlAvatar_click",
        aylis::prelude::instances::form_handler(FrmChat::pnlAvatar_click),
    );
    ui.register_handler(
        "frmChat.lytLinhaTitulo_resize",
        aylis::prelude::instances::form_handler(FrmChat::lytLinhaTitulo_resize),
    );
    ui.register_handler(
        "frmChat.lstMensagens_bind",
        aylis::prelude::instances::form_handler(FrmChat::lstMensagens_bind),
    );
    ui.register_handler(
        "frmChat.lstMensagens_load_previous",
        aylis::prelude::instances::form_handler(FrmChat::lstMensagens_load_previous),
    );
    ui.register_handler(
        "frmChat.lstMensagens_resize",
        aylis::prelude::instances::form_handler(FrmChat::lstMensagens_resize),
    );
    ui.register_handler(
        "frmChat.lstMensagens_wheel",
        aylis::prelude::instances::form_handler(FrmChat::lstMensagens_wheel),
    );
    ui.register_handler(
        "frmChat.pnlCitacao_click",
        aylis::prelude::instances::form_handler(FrmChat::pnlCitacao_click),
    );
    ui.register_handler(
        "frmChat.mdTexto_code_toggle",
        aylis::prelude::instances::form_handler(FrmChat::mdTexto_code_toggle),
    );
    ui.register_handler(
        "frmChat.mdTextoOutro_link",
        aylis::prelude::instances::form_handler(FrmChat::mdTextoOutro_link),
    );
    ui.register_handler(
        "frmChat.mdTexto_span_click",
        aylis::prelude::instances::form_handler(FrmChat::mdTexto_span_click),
    );
    ui.register_handler(
        "frmChat.mdTexto_pointer_move",
        aylis::prelude::instances::form_handler(FrmChat::mdTexto_pointer_move),
    );
    ui.register_handler(
        "frmChat.mdTexto_pointer_leave",
        aylis::prelude::instances::form_handler(FrmChat::mdTexto_pointer_leave),
    );
    ui.register_handler(
        "frmChat.mdTextoPostagem_link",
        aylis::prelude::instances::form_handler(FrmChat::mdTextoPostagem_link),
    );
    ui.register_handler(
        "frmChat.mdTextoResposta_link",
        aylis::prelude::instances::form_handler(FrmChat::mdTextoResposta_link),
    );
    ui.register_handler(
        "frmChat.mdTextoPropria_link",
        aylis::prelude::instances::form_handler(FrmChat::mdTextoPropria_link),
    );
    ui.register_handler(
        "frmChat.btnAcoesMensagem_click",
        aylis::prelude::instances::form_handler(FrmChat::btnAcoesMensagem_click),
    );
    ui.register_handler(
        "frmChat.btnAnteriores_click",
        aylis::prelude::instances::form_handler(FrmChat::btnAnteriores_click),
    );
    ui.register_handler(
        "frmChat.btnNovasMensagens_click",
        aylis::prelude::instances::form_handler(FrmChat::btnNovasMensagens_click),
    );
    ui.register_handler(
        "frmChat.btnIrAoFinal_click",
        aylis::prelude::instances::form_handler(FrmChat::btnIrAoFinal_click),
    );
    ui.register_handler(
        "frmChat.lstQuemReagiu_bind",
        aylis::prelude::instances::form_handler(FrmChat::lstQuemReagiu_bind),
    );
    ui.register_handler(
        "frmChat.btnCancelarResposta_click",
        aylis::prelude::instances::form_handler(FrmChat::btnCancelarResposta_click),
    );
    ui.register_handler(
        "frmChat.btnNaoResponderPostagem_click",
        aylis::prelude::instances::form_handler(FrmChat::btnNaoResponderPostagem_click),
    );
    ui.register_handler(
        "frmChat.btnNaoPostar_click",
        aylis::prelude::instances::form_handler(FrmChat::btnNaoPostar_click),
    );
    ui.register_handler(
        "frmChat.edtTituloPostagem_change",
        aylis::prelude::instances::form_handler(FrmChat::edtTituloPostagem_change),
    );
    ui.register_handler(
        "frmChat.btnNaoConfirmar_click",
        aylis::prelude::instances::form_handler(FrmChat::btnNaoConfirmar_click),
    );
    ui.register_handler(
        "frmChat.btnEscolherConfirmacao_click",
        aylis::prelude::instances::form_handler(FrmChat::btnEscolherConfirmacao_click),
    );
    ui.register_handler(
        "frmChat.lstAnexosDoCampo_bind",
        aylis::prelude::instances::form_handler(FrmChat::lstAnexosDoCampo_bind),
    );
    ui.register_handler(
        "frmChat.pnlSugestaoIa_click",
        aylis::prelude::instances::form_handler(FrmChat::pnlSugestaoIa_click),
    );
    ui.register_handler(
        "frmChat.memMensagem_change",
        aylis::prelude::instances::form_handler(FrmChat::memMensagem_change),
    );
    ui.register_handler(
        "frmChat.memMensagem_submit",
        aylis::prelude::instances::form_handler(FrmChat::memMensagem_submit),
    );
    ui.register_handler(
        "frmChat.memMensagem_key_down",
        aylis::prelude::instances::form_handler(FrmChat::memMensagem_key_down),
    );
    ui.register_handler(
        "frmChat.memMensagem_suggest",
        aylis::prelude::instances::form_handler(FrmChat::memMensagem_suggest),
    );
    ui.register_handler(
        "frmChat.memMensagem_suggestion_pick",
        aylis::prelude::instances::form_handler(FrmChat::memMensagem_suggestion_pick),
    );
    ui.register_handler(
        "frmChat.btnAnexar_click",
        aylis::prelude::instances::form_handler(FrmChat::btnAnexar_click),
    );
    ui.register_handler(
        "frmChat.btnEnviar_click",
        aylis::prelude::instances::form_handler(FrmChat::btnEnviar_click),
    );
    ui.register_handler(
        "frmChat.btnGravar_click",
        aylis::prelude::instances::form_handler(FrmChat::btnGravar_click),
    );
    ui.register_handler(
        "frmChat.btnGravar_pointer_down",
        aylis::prelude::instances::form_handler(FrmChat::btnGravar_pointer_down),
    );
    ui.register_handler(
        "frmChat.btnGravar_pointer_move",
        aylis::prelude::instances::form_handler(FrmChat::btnGravar_pointer_move),
    );
    ui.register_handler(
        "frmChat.btnGravar_pointer_up",
        aylis::prelude::instances::form_handler(FrmChat::btnGravar_pointer_up),
    );
    ui.register_handler(
        "frmChat.btnAgendar_click",
        aylis::prelude::instances::form_handler(FrmChat::btnAgendar_click),
    );
    ui.register_handler(
        "frmChat.btnAgendadas_click",
        aylis::prelude::instances::form_handler(FrmChat::btnAgendadas_click),
    );
    ui.register_handler(
        "frmChat.pmnCampo_popup",
        aylis::prelude::instances::form_handler(FrmChat::pmnCampo_popup),
    );
    ui.register_handler(
        "frmChat.mniRecortar_click",
        aylis::prelude::instances::form_handler(FrmChat::mniRecortar_click),
    );
    ui.register_handler(
        "frmChat.mniCopiar_click",
        aylis::prelude::instances::form_handler(FrmChat::mniCopiar_click),
    );
    ui.register_handler(
        "frmChat.mniColar_click",
        aylis::prelude::instances::form_handler(FrmChat::mniColar_click),
    );
    ui.register_handler(
        "frmChat.mniSelecionarTudo_click",
        aylis::prelude::instances::form_handler(FrmChat::mniSelecionarTudo_click),
    );
    ui.register_handler(
        "frmChat.itcMensagens_intercept",
        aylis::prelude::instances::form_handler(FrmChat::itcMensagens_intercept),
    );
    ui.register_form_class("frmPastaAberta", FrmPastaAberta::bind);
    ui.register_handler(
        "frmPastaAberta.form_key_down",
        aylis::prelude::instances::form_handler(FrmPastaAberta::form_key_down),
    );
    ui.register_handler(
        "frmPastaAberta.btnVoltarAoChat_click",
        aylis::prelude::instances::form_handler(FrmPastaAberta::btnVoltarAoChat_click),
    );
    ui.register_handler(
        "frmPastaAberta.lstPasta_bind",
        aylis::prelude::instances::form_handler(FrmPastaAberta::lstPasta_bind),
    );
    ui.register_handler(
        "frmPastaAberta.lstPasta_load_previous",
        aylis::prelude::instances::form_handler(FrmPastaAberta::lstPasta_load_previous),
    );
    ui.register_handler(
        "frmPastaAberta.lstPasta_resize",
        aylis::prelude::instances::form_handler(FrmPastaAberta::lstPasta_resize),
    );
    ui.register_handler(
        "frmPastaAberta.mdTextoOutraPasta_link",
        aylis::prelude::instances::form_handler(FrmPastaAberta::mdTextoOutraPasta_link),
    );
    ui.register_handler(
        "frmPastaAberta.mdTextoPropriaPasta_link",
        aylis::prelude::instances::form_handler(FrmPastaAberta::mdTextoPropriaPasta_link),
    );
    ui.register_handler(
        "frmPastaAberta.btnLimparSelecao_click",
        aylis::prelude::instances::form_handler(FrmPastaAberta::btnLimparSelecao_click),
    );
    ui.register_handler(
        "frmPastaAberta.btnTirarSelecionadas_click",
        aylis::prelude::instances::form_handler(FrmPastaAberta::btnTirarSelecionadas_click),
    );
    ui.register_handler(
        "frmPastaAberta.pmnMensagemPasta_popup",
        aylis::prelude::instances::form_handler(FrmPastaAberta::pmnMensagemPasta_popup),
    );
    ui.register_handler(
        "frmPastaAberta.mniVerNaConversa_click",
        aylis::prelude::instances::form_handler(FrmPastaAberta::mniVerNaConversa_click),
    );
    ui.register_handler(
        "frmPastaAberta.mniSelecionar_click",
        aylis::prelude::instances::form_handler(FrmPastaAberta::mniSelecionar_click),
    );
    ui.register_handler(
        "frmPastaAberta.mniTirarDaPasta_click",
        aylis::prelude::instances::form_handler(FrmPastaAberta::mniTirarDaPasta_click),
    );
    ui.register_form_class("frmSelecaoNoChat", FrmSelecaoNoChat::bind);
    ui.register_handler(
        "frmSelecaoNoChat.form_key_down",
        aylis::prelude::instances::form_handler(FrmSelecaoNoChat::form_key_down),
    );
    ui.register_handler(
        "frmSelecaoNoChat.btnLimparSelecaoNoChat_click",
        aylis::prelude::instances::form_handler(FrmSelecaoNoChat::btnLimparSelecaoNoChat_click),
    );
    ui.register_handler(
        "frmSelecaoNoChat.btnPorNaPasta_click",
        aylis::prelude::instances::form_handler(FrmSelecaoNoChat::btnPorNaPasta_click),
    );
    ui.register_form_class("frmSoltarArquivos", FrmSoltarArquivos::bind);
    ui.register_form_class("frmPesquisaNaConversa", FrmPesquisaNaConversa::bind);
    ui.register_handler(
        "frmPesquisaNaConversa.btnFecharPesquisa_click",
        aylis::prelude::instances::form_handler(FrmPesquisaNaConversa::btnFecharPesquisa_click),
    );
    ui.register_handler(
        "frmPesquisaNaConversa.btnBuscarNaConversa_click",
        aylis::prelude::instances::form_handler(FrmPesquisaNaConversa::btnBuscarNaConversa_click),
    );
    ui.register_handler(
        "frmPesquisaNaConversa.edtPesquisaNaConversa_key_down",
        aylis::prelude::instances::form_handler(FrmPesquisaNaConversa::edtPesquisaNaConversa_key_down),
    );
    ui.register_handler(
        "frmPesquisaNaConversa.lstResultadosPesquisa_bind",
        aylis::prelude::instances::form_handler(FrmPesquisaNaConversa::lstResultadosPesquisa_bind),
    );
    ui.register_form_class("frmVisualizadorPdf", FrmVisualizadorPdf::bind);
    ui.register_handler(
        "frmVisualizadorPdf.form_key_down",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::form_key_down),
    );
    ui.register_handler(
        "frmVisualizadorPdf.btnFecharPdf_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::btnFecharPdf_click),
    );
    ui.register_handler(
        "frmVisualizadorPdf.btnAbrirPdf_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::btnAbrirPdf_click),
    );
    ui.register_handler(
        "frmVisualizadorPdf.btnBaixarPdf_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::btnBaixarPdf_click),
    );
    ui.register_handler(
        "frmVisualizadorPdf.btnAumentarPdf_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::btnAumentarPdf_click),
    );
    ui.register_handler(
        "frmVisualizadorPdf.btnZoomPdf_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::btnZoomPdf_click),
    );
    ui.register_handler(
        "frmVisualizadorPdf.btnDiminuirPdf_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::btnDiminuirPdf_click),
    );
    ui.register_handler(
        "frmVisualizadorPdf.docPdf_load",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::docPdf_load),
    );
    ui.register_handler(
        "frmVisualizadorPdf.docPdf_error",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::docPdf_error),
    );
    ui.register_handler(
        "frmVisualizadorPdf.tmrPdf_timer",
        aylis::prelude::instances::form_handler(FrmVisualizadorPdf::tmrPdf_timer),
    );
    ui.register_form_class("frmVisualizadorOffice", FrmVisualizadorOffice::bind);
    ui.register_handler(
        "frmVisualizadorOffice.form_key_down",
        aylis::prelude::instances::form_handler(FrmVisualizadorOffice::form_key_down),
    );
    ui.register_handler(
        "frmVisualizadorOffice.btnFecharOffice_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorOffice::btnFecharOffice_click),
    );
    ui.register_handler(
        "frmVisualizadorOffice.btnAbrirOffice_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorOffice::btnAbrirOffice_click),
    );
    ui.register_handler(
        "frmVisualizadorOffice.btnBaixarOffice_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorOffice::btnBaixarOffice_click),
    );
    ui.register_handler(
        "frmVisualizadorOffice.docOffice_load",
        aylis::prelude::instances::form_handler(FrmVisualizadorOffice::docOffice_load),
    );
    ui.register_handler(
        "frmVisualizadorOffice.docOffice_error",
        aylis::prelude::instances::form_handler(FrmVisualizadorOffice::docOffice_error),
    );
    ui.register_form_class("frmVisualizador", FrmVisualizador::bind);
    ui.register_handler(
        "frmVisualizador.form_key_down",
        aylis::prelude::instances::form_handler(FrmVisualizador::form_key_down),
    );
    ui.register_handler(
        "frmVisualizador.lstGaleria_bind",
        aylis::prelude::instances::form_handler(FrmVisualizador::lstGaleria_bind),
    );
    ui.register_handler(
        "frmVisualizador.btnAfastar_click",
        aylis::prelude::instances::form_handler(FrmVisualizador::btnAfastar_click),
    );
    ui.register_handler(
        "frmVisualizador.btnAproximar_click",
        aylis::prelude::instances::form_handler(FrmVisualizador::btnAproximar_click),
    );
    ui.register_handler(
        "frmVisualizador.btnCopiar_click",
        aylis::prelude::instances::form_handler(FrmVisualizador::btnCopiar_click),
    );
    ui.register_handler(
        "frmVisualizador.btnFechar_click",
        aylis::prelude::instances::form_handler(FrmVisualizador::btnFechar_click),
    );
    ui.register_handler(
        "frmVisualizador.lytPalco_wheel",
        aylis::prelude::instances::form_handler(FrmVisualizador::lytPalco_wheel),
    );
    ui.register_handler(
        "frmVisualizador.lytPalco_pointer_down",
        aylis::prelude::instances::form_handler(FrmVisualizador::lytPalco_pointer_down),
    );
    ui.register_handler(
        "frmVisualizador.lytPalco_pointer_move",
        aylis::prelude::instances::form_handler(FrmVisualizador::lytPalco_pointer_move),
    );
    ui.register_handler(
        "frmVisualizador.lytPalco_pointer_up",
        aylis::prelude::instances::form_handler(FrmVisualizador::lytPalco_pointer_up),
    );
    ui.register_handler(
        "frmVisualizador.lytPalco_dbl_click",
        aylis::prelude::instances::form_handler(FrmVisualizador::lytPalco_dbl_click),
    );
    ui.register_handler(
        "frmVisualizador.lytPalco_resize",
        aylis::prelude::instances::form_handler(FrmVisualizador::lytPalco_resize),
    );
    ui.register_handler(
        "frmVisualizador.pmnImagem_popup",
        aylis::prelude::instances::form_handler(FrmVisualizador::pmnImagem_popup),
    );
    ui.register_handler(
        "frmVisualizador.pmnImagem_close",
        aylis::prelude::instances::form_handler(FrmVisualizador::pmnImagem_close),
    );
    ui.register_handler(
        "frmVisualizador.mniCopiarImagem_click",
        aylis::prelude::instances::form_handler(FrmVisualizador::mniCopiarImagem_click),
    );
    ui.register_form_class("frmArquivoSalvo", FrmArquivoSalvo::bind);
    ui.register_handler(
        "frmArquivoSalvo.form_key_down",
        aylis::prelude::instances::form_handler(FrmArquivoSalvo::form_key_down),
    );
    ui.register_form_class("frmGravacao", FrmGravacao::bind);
    ui.register_handler(
        "frmGravacao.btnDescartarGravacao_click",
        aylis::prelude::instances::form_handler(FrmGravacao::btnDescartarGravacao_click),
    );
    ui.register_handler(
        "frmGravacao.btnOuvirGravacao_click",
        aylis::prelude::instances::form_handler(FrmGravacao::btnOuvirGravacao_click),
    );
    ui.register_handler(
        "frmGravacao.btnEnviarGravacao_click",
        aylis::prelude::instances::form_handler(FrmGravacao::btnEnviarGravacao_click),
    );
    ui.register_handler(
        "frmGravacao.btnPausarGravacao_click",
        aylis::prelude::instances::form_handler(FrmGravacao::btnPausarGravacao_click),
    );
    ui.register_handler(
        "frmGravacao.wavGravacao_seek",
        aylis::prelude::instances::form_handler(FrmGravacao::wavGravacao_seek),
    );
    ui.register_handler(
        "frmGravacao.tmrGravacao_timer",
        aylis::prelude::instances::form_handler(FrmGravacao::tmrGravacao_timer),
    );
    ui.register_form_class("frmCamera", FrmCamera::bind);
    ui.register_handler(
        "frmCamera.form_key_down",
        aylis::prelude::instances::form_handler(FrmCamera::form_key_down),
    );
    ui.register_handler(
        "frmCamera.btnFecharCamera_click",
        aylis::prelude::instances::form_handler(FrmCamera::btnFecharCamera_click),
    );
    ui.register_handler(
        "frmCamera.btnTrocarCamera_click",
        aylis::prelude::instances::form_handler(FrmCamera::btnTrocarCamera_click),
    );
    ui.register_handler(
        "frmCamera.btnTirarFoto_click",
        aylis::prelude::instances::form_handler(FrmCamera::btnTirarFoto_click),
    );
    ui.register_handler(
        "frmCamera.btnTirarFoto_pointer_down",
        aylis::prelude::instances::form_handler(FrmCamera::btnTirarFoto_pointer_down),
    );
    ui.register_handler(
        "frmCamera.btnTirarFoto_pointer_move",
        aylis::prelude::instances::form_handler(FrmCamera::btnTirarFoto_pointer_move),
    );
    ui.register_handler(
        "frmCamera.btnTirarFoto_pointer_up",
        aylis::prelude::instances::form_handler(FrmCamera::btnTirarFoto_pointer_up),
    );
    ui.register_handler(
        "frmCamera.camVisor_ready",
        aylis::prelude::instances::form_handler(FrmCamera::camVisor_ready),
    );
    ui.register_handler(
        "frmCamera.camVisor_error",
        aylis::prelude::instances::form_handler(FrmCamera::camVisor_error),
    );
    ui.register_handler(
        "frmCamera.btnRefazer_click",
        aylis::prelude::instances::form_handler(FrmCamera::btnRefazer_click),
    );
    ui.register_handler(
        "frmCamera.btnEnviarFoto_click",
        aylis::prelude::instances::form_handler(FrmCamera::btnEnviarFoto_click),
    );
    ui.register_handler(
        "frmCamera.edtLegenda_key_down",
        aylis::prelude::instances::form_handler(FrmCamera::edtLegenda_key_down),
    );
    ui.register_handler(
        "frmCamera.vidPrevia_click",
        aylis::prelude::instances::form_handler(FrmCamera::vidPrevia_click),
    );
    ui.register_handler(
        "frmCamera.vidPrevia_end",
        aylis::prelude::instances::form_handler(FrmCamera::vidPrevia_end),
    );
    ui.register_handler(
        "frmCamera.tmrGravacao_timer",
        aylis::prelude::instances::form_handler(FrmCamera::tmrGravacao_timer),
    );
    ui.register_form_class("frmVisualizadorVideo", FrmVisualizadorVideo::bind);
    ui.register_handler(
        "frmVisualizadorVideo.form_key_down",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::form_key_down),
    );
    ui.register_handler(
        "frmVisualizadorVideo.btnFecharVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::btnFecharVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.btnAbrirVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::btnAbrirVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.btnBaixarVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::btnBaixarVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.btnTocarVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::btnTocarVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.btnTelaCheiaVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::btnTelaCheiaVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.btnVelocidadeVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::btnVelocidadeVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.trkVolumeVideo_change",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::trkVolumeVideo_change),
    );
    ui.register_handler(
        "frmVisualizadorVideo.btnSomVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::btnSomVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.trkVideo_change",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::trkVideo_change),
    );
    ui.register_handler(
        "frmVisualizadorVideo.vidVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::vidVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.vidVideo_dbl_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::vidVideo_dbl_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.vidVideo_ready",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::vidVideo_ready),
    );
    ui.register_handler(
        "frmVisualizadorVideo.vidVideo_end",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::vidVideo_end),
    );
    ui.register_handler(
        "frmVisualizadorVideo.vidVideo_error",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::vidVideo_error),
    );
    ui.register_handler(
        "frmVisualizadorVideo.mniVelocidadeVideo_click",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::mniVelocidadeVideo_click),
    );
    ui.register_handler(
        "frmVisualizadorVideo.tmrVideo_timer",
        aylis::prelude::instances::form_handler(FrmVisualizadorVideo::tmrVideo_timer),
    );
    ui.register_form_class("frmToast", FrmToast::bind);
    ui.register_handler(
        "frmToast.ntfMensagem_click",
        aylis::prelude::instances::form_handler(FrmToast::ntfMensagem_click),
    );
    ui.register_handler(
        "frmToast.ntfMensagem_action",
        aylis::prelude::instances::form_handler(FrmToast::ntfMensagem_action),
    );
    ui.register_form_class("frmChamadaRecebida", FrmChamadaRecebida::bind);
    ui.register_handler(
        "frmChamadaRecebida.form_close",
        aylis::prelude::instances::form_handler(FrmChamadaRecebida::form_close),
    );
    ui.register_handler(
        "frmChamadaRecebida.btnRecusar_click",
        aylis::prelude::instances::form_handler(FrmChamadaRecebida::btnRecusar_click),
    );
    ui.register_handler(
        "frmChamadaRecebida.btnAtender_click",
        aylis::prelude::instances::form_handler(FrmChamadaRecebida::btnAtender_click),
    );
    ui.register_handler(
        "frmChamadaRecebida.btnSoAssistir_click",
        aylis::prelude::instances::form_handler(FrmChamadaRecebida::btnSoAssistir_click),
    );
    ui.register_handler(
        "frmChamadaRecebida.ntfChamada_click",
        aylis::prelude::instances::form_handler(FrmChamadaRecebida::ntfChamada_click),
    );
    ui.register_handler(
        "frmChamadaRecebida.ntfChamada_action",
        aylis::prelude::instances::form_handler(FrmChamadaRecebida::ntfChamada_action),
    );
    ui.register_form_class("frmJanelaConversa", FrmJanelaConversa::bind);
    ui.register_handler(
        "frmJanelaConversa.form_activate",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::form_activate),
    );
    ui.register_handler(
        "frmJanelaConversa.form_deactivate",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::form_deactivate),
    );
    ui.register_handler(
        "frmJanelaConversa.form_minimize",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::form_minimize),
    );
    ui.register_handler(
        "frmJanelaConversa.form_restore",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::form_restore),
    );
    ui.register_handler(
        "frmJanelaConversa.form_close",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::form_close),
    );
    ui.register_handler(
        "frmJanelaConversa.form_key_down",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::form_key_down),
    );
    ui.register_handler(
        "frmJanelaConversa.zonJanelaConversa_change",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::zonJanelaConversa_change),
    );
    ui.register_form_class("frmChamando", FrmChamando::bind);
    ui.register_handler(
        "frmChamando.form_close_query",
        aylis::prelude::instances::form_handler(FrmChamando::form_close_query),
    );
    ui.register_handler(
        "frmChamando.form_key_down",
        aylis::prelude::instances::form_handler(FrmChamando::form_key_down),
    );
    ui.register_handler(
        "frmChamando.form_resize",
        aylis::prelude::instances::form_handler(FrmChamando::form_resize),
    );
    ui.register_handler(
        "frmChamando.form_activate",
        aylis::prelude::instances::form_handler(FrmChamando::form_activate),
    );
    ui.register_handler(
        "frmChamando.form_deactivate",
        aylis::prelude::instances::form_handler(FrmChamando::form_deactivate),
    );
    ui.register_handler(
        "frmChamando.pnlCabecalhoChamada_pointer_down",
        aylis::prelude::instances::form_handler(FrmChamando::pnlCabecalhoChamada_pointer_down),
    ui.register_handler(
        "frmJanelaConversa.zonJanelaConversa_file_enter",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::zonJanelaConversa_file_enter),
    );
    ui.register_handler(
        "frmJanelaConversa.zonJanelaConversa_file_leave",
        aylis::prelude::instances::form_handler(FrmJanelaConversa::zonJanelaConversa_file_leave),
    );
    );
    ui.register_handler(
        "frmChamando.btnExpandirChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnExpandirChamada_click),
    );
    ui.register_handler(
        "frmChamando.btnMinimizarChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnMinimizarChamada_click),
    );
    ui.register_handler(
        "frmChamando.btnFixarChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnFixarChamada_click),
    );
    ui.register_handler(
        "frmChamando.btnModoUnica_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnModoUnica_click),
    );
    ui.register_handler(
        "frmChamando.btnModoDestaque_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnModoDestaque_click),
    );
    ui.register_handler(
        "frmChamando.btnModoGrade_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnModoGrade_click),
    );
    ui.register_handler(
        "frmChamando.btnMicrofone_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnMicrofone_click),
    );
    ui.register_handler(
        "frmChamando.btnCamera_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnCamera_click),
    );
    ui.register_handler(
        "frmChamando.btnSom_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnSom_click),
    );
    ui.register_handler(
        "frmChamando.btnTela_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnTela_click),
    );
    ui.register_handler(
        "frmChamando.btnChatDaChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnChatDaChamada_click),
    );
    ui.register_handler(
        "frmChamando.btnAdicionarAChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnAdicionarAChamada_click),
    );
    ui.register_handler(
        "frmChamando.btnDesligar_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnDesligar_click),
    );
    ui.register_handler(
        "frmChamando.btnFecharChatDaChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnFecharChatDaChamada_click),
    );
    ui.register_handler(
        "frmChamando.memPrimeiraDaChamada_submit",
        aylis::prelude::instances::form_handler(FrmChamando::memPrimeiraDaChamada_submit),
    );
    ui.register_handler(
        "frmChamando.btnTransmitirTambem_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnTransmitirTambem_click),
    );
    ui.register_handler(
        "frmChamando.btnApenasAssistir_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnApenasAssistir_click),
    );
    ui.register_handler(
        "frmChamando.btnAnteriorNaChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnAnteriorNaChamada_click),
    );
    ui.register_handler(
        "frmChamando.btnProximoNaChamada_click",
        aylis::prelude::instances::form_handler(FrmChamando::btnProximoNaChamada_click),
    );
    ui.register_handler(
        "frmChamando.tmrDuracaoChamada_timer",
        aylis::prelude::instances::form_handler(FrmChamando::tmrDuracaoChamada_timer),
    );
    ui.register_handler(
        "frmChamando.tskChamando_button",
        aylis::prelude::instances::form_handler(FrmChamando::tskChamando_button),
    );
    ui.register_form_class("frmEscolherTela", FrmEscolherTela::bind);
    ui.register_handler(
        "frmEscolherTela.form_key_down",
        aylis::prelude::instances::form_handler(FrmEscolherTela::form_key_down),
    );
    ui.register_handler(
        "frmEscolherTela.lstFontes_bind",
        aylis::prelude::instances::form_handler(FrmEscolherTela::lstFontes_bind),
    );
    ui.register_form_class("frmAdicionarAChamada", FrmAdicionarAChamada::bind);
    ui.register_handler(
        "frmAdicionarAChamada.form_key_down",
        aylis::prelude::instances::form_handler(FrmAdicionarAChamada::form_key_down),
    );
    ui.register_handler(
        "frmAdicionarAChamada.edtFiltroAdicionar_change",
        aylis::prelude::instances::form_handler(FrmAdicionarAChamada::edtFiltroAdicionar_change),
    );
    ui.register_handler(
        "frmAdicionarAChamada.btnConfirmarAdicionar_click",
        aylis::prelude::instances::form_handler(FrmAdicionarAChamada::btnConfirmarAdicionar_click),
    );
    ui.register_handler(
        "frmAdicionarAChamada.lstAdicionar_bind",
        aylis::prelude::instances::form_handler(FrmAdicionarAChamada::lstAdicionar_bind),
    );
    ui.register_form_class("frmChamadas", FrmChamadas::bind);
    ui.register_handler(
        "frmChamadas.btnTodas_click",
        aylis::prelude::instances::form_handler(FrmChamadas::btnTodas_click),
    );
    ui.register_handler(
        "frmChamadas.btnPerdidas_click",
        aylis::prelude::instances::form_handler(FrmChamadas::btnPerdidas_click),
    );
    ui.register_handler(
        "frmChamadas.edtBuscaHistorico_change",
        aylis::prelude::instances::form_handler(FrmChamadas::edtBuscaHistorico_change),
    );
    ui.register_handler(
        "frmChamadas.dteDe_change",
        aylis::prelude::instances::form_handler(FrmChamadas::dteDe_change),
    );
    ui.register_handler(
        "frmChamadas.dteAte_change",
        aylis::prelude::instances::form_handler(FrmChamadas::dteAte_change),
    );
    ui.register_handler(
        "frmChamadas.lstHistorico_bind",
        aylis::prelude::instances::form_handler(FrmChamadas::lstHistorico_bind),
    );
    ui.register_form_class("frmChatDaLigacao", FrmChatDaLigacao::bind);
    ui.register_handler(
        "frmChatDaLigacao.form_close",
        aylis::prelude::instances::form_handler(FrmChatDaLigacao::form_close),
    );
    ui.register_handler(
        "frmChatDaLigacao.form_key_down",
        aylis::prelude::instances::form_handler(FrmChatDaLigacao::form_key_down),
    );
    ui.register_handler(
        "frmChatDaLigacao.btnAbrirChatCompleto_click",
        aylis::prelude::instances::form_handler(FrmChatDaLigacao::btnAbrirChatCompleto_click),
    );
    ui.register_form_class("frmAtividades", FrmAtividades::bind);
    ui.register_handler(
        "frmAtividades.lstAtividades_bind",
        aylis::prelude::instances::form_handler(FrmAtividades::lstAtividades_bind),
    );
    ui.register_form_class("frmAnexos", FrmAnexos::bind);
    ui.register_handler(
        "frmAnexos.btnLimparConversa_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnLimparConversa_click),
    );
    ui.register_handler(
        "frmAnexos.btnDirecaoTodos_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnDirecaoTodos_click),
    );
    ui.register_handler(
        "frmAnexos.btnEnviados_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnEnviados_click),
    );
    ui.register_handler(
        "frmAnexos.btnRecebidos_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnRecebidos_click),
    );
    ui.register_handler(
        "frmAnexos.btnTiposTodos_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnTiposTodos_click),
    );
    ui.register_handler(
        "frmAnexos.btnImagens_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnImagens_click),
    );
    ui.register_handler(
        "frmAnexos.btnArquivos_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnArquivos_click),
    );
    ui.register_handler(
        "frmAnexos.btnAudios_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnAudios_click),
    );
    ui.register_handler(
        "frmAnexos.btnGravacoes_click",
        aylis::prelude::instances::form_handler(FrmAnexos::btnGravacoes_click),
    );
    ui.register_handler(
        "frmAnexos.lstAnexos_bind",
        aylis::prelude::instances::form_handler(FrmAnexos::lstAnexos_bind),
    );
    ui.register_form_class("frmConfiguracoes", FrmConfiguracoes::bind);
    ui.register_handler(
        "frmConfiguracoes.btnGrupo_click",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::btnGrupo_click),
    );
    ui.register_handler(
        "frmConfiguracoes.btnAba_click",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::btnAba_click),
    );
    ui.register_handler(
        "frmConfiguracoes.swtPrivacidade_change",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::swtPrivacidade_change),
    );
    ui.register_handler(
        "frmConfiguracoes.swtSugestoesIa_change",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::swtSugestoesIa_change),
    );
    ui.register_handler(
        "frmConfiguracoes.swtIniciarComOWindows_change",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::swtIniciarComOWindows_change),
    );
    ui.register_handler(
        "frmConfiguracoes.btnLimparCache_click",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::btnLimparCache_click),
    );
    ui.register_handler(
        "frmConfiguracoes.swtMidiaSoAoClicar_change",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::swtMidiaSoAoClicar_change),
    );
    ui.register_handler(
        "frmConfiguracoes.lstAvisos_bind",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::lstAvisos_bind),
    );
    ui.register_handler(
        "frmConfiguracoes.btnRestaurarQualidade_click",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::btnRestaurarQualidade_click),
    );
    ui.register_handler(
        "frmConfiguracoes.swtQualidade_change",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::swtQualidade_change),
    );
    ui.register_handler(
        "frmConfiguracoes.segQualidade_change",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::segQualidade_change),
    );
    ui.register_handler(
        "frmConfiguracoes.segTema_change",
        aylis::prelude::instances::form_handler(FrmConfiguracoes::segTema_change),
    );
    ui.register_form_class("frmRegistroDoApp", FrmRegistroDoApp::bind);
    ui.register_handler(
        "frmRegistroDoApp.btnSoProblemas_click",
        aylis::prelude::instances::form_handler(FrmRegistroDoApp::btnSoProblemas_click),
    );
    ui.register_handler(
        "frmRegistroDoApp.btnApagarRegistro_click",
        aylis::prelude::instances::form_handler(FrmRegistroDoApp::btnApagarRegistro_click),
    );
    ui.register_handler(
        "frmRegistroDoApp.btnCopiarDiagnostico_click",
        aylis::prelude::instances::form_handler(FrmRegistroDoApp::btnCopiarDiagnostico_click),
    );
    ui.register_handler(
        "frmRegistroDoApp.btnAbrirPastaRegistro_click",
        aylis::prelude::instances::form_handler(FrmRegistroDoApp::btnAbrirPastaRegistro_click),
    );
    ui.register_handler(
        "frmRegistroDoApp.btnAtualizarRegistro_click",
        aylis::prelude::instances::form_handler(FrmRegistroDoApp::btnAtualizarRegistro_click),
    );
    ui.register_handler(
        "frmRegistroDoApp.lstRegistro_bind",
        aylis::prelude::instances::form_handler(FrmRegistroDoApp::lstRegistro_bind),
    );
    ui.register_form_class("frmPerfil", FrmPerfil::bind);
    ui.register_handler(
        "frmPerfil.dlgFotoPerfil_select",
        aylis::prelude::instances::form_handler(FrmPerfil::dlgFotoPerfil_select),
    );
    ui.register_handler(
        "frmPerfil.btnAlterarFoto_click",
        aylis::prelude::instances::form_handler(FrmPerfil::btnAlterarFoto_click),
    );
    ui.register_handler(
        "frmPerfil.btnRemoverFoto_click",
        aylis::prelude::instances::form_handler(FrmPerfil::btnRemoverFoto_click),
    );
    ui.register_handler(
        "frmPerfil.edtDadosPerfil_key_down",
        aylis::prelude::instances::form_handler(FrmPerfil::edtDadosPerfil_key_down),
    );
    ui.register_handler(
        "frmPerfil.btnSalvarDados_click",
        aylis::prelude::instances::form_handler(FrmPerfil::btnSalvarDados_click),
    );
    ui.register_handler(
        "frmPerfil.edtSenhaPerfil_key_down",
        aylis::prelude::instances::form_handler(FrmPerfil::edtSenhaPerfil_key_down),
    );
    ui.register_handler(
        "frmPerfil.btnSalvarSenha_click",
        aylis::prelude::instances::form_handler(FrmPerfil::btnSalvarSenha_click),
    );
    ui.register_form_class("frmPerfilUsuario", FrmPerfilUsuario::bind);
    ui.register_handler(
        "frmPerfilUsuario.form_key_down",
        aylis::prelude::instances::form_handler(FrmPerfilUsuario::form_key_down),
    );
    ui.register_form_class("frmSistema", FrmSistema::bind);
    ui.register_handler(
        "frmSistema.chkSistema_click",
        aylis::prelude::instances::form_handler(FrmSistema::chkSistema_click),
    );
    ui.register_handler(
        "frmSistema.edtSistema_change",
        aylis::prelude::instances::form_handler(FrmSistema::edtSistema_change),
    );
    ui.register_handler(
        "frmSistema.btnRemoverTokenIa_click",
        aylis::prelude::instances::form_handler(FrmSistema::btnRemoverTokenIa_click),
    );
    ui.register_handler(
        "frmSistema.btnTestarIa_click",
        aylis::prelude::instances::form_handler(FrmSistema::btnTestarIa_click),
    );
    ui.register_handler(
        "frmSistema.btnRemoverTokenEmbeddings_click",
        aylis::prelude::instances::form_handler(FrmSistema::btnRemoverTokenEmbeddings_click),
    );
    ui.register_handler(
        "frmSistema.btnTestarEmbeddings_click",
        aylis::prelude::instances::form_handler(FrmSistema::btnTestarEmbeddings_click),
    );
    ui.register_handler(
        "frmSistema.btnSalvarSistema_click",
        aylis::prelude::instances::form_handler(FrmSistema::btnSalvarSistema_click),
    );
    ui.register_form_class("frmDispositivos", FrmDispositivos::bind);
    ui.register_handler(
        "frmDispositivos.btnAtualizarLista_click",
        aylis::prelude::instances::form_handler(FrmDispositivos::btnAtualizarLista_click),
    );
    ui.register_handler(
        "frmDispositivos.lstPerifericos_bind",
        aylis::prelude::instances::form_handler(FrmDispositivos::lstPerifericos_bind),
    );
    ui.register_handler(
        "frmDispositivos.btnConferirPermissoes_click",
        aylis::prelude::instances::form_handler(FrmDispositivos::btnConferirPermissoes_click),
    );
    ui.register_handler(
        "frmDispositivos.btnAbrirMicrofone_click",
        aylis::prelude::instances::form_handler(FrmDispositivos::btnAbrirMicrofone_click),
    );
    ui.register_handler(
        "frmDispositivos.btnAbrirCamera_click",
        aylis::prelude::instances::form_handler(FrmDispositivos::btnAbrirCamera_click),
    );
    ui.register_handler(
        "frmDispositivos.btnAbrirNotificacoes_click",
        aylis::prelude::instances::form_handler(FrmDispositivos::btnAbrirNotificacoes_click),
    );
    ui.register_form_class("frmAcessos", FrmAcessos::bind);
    ui.register_handler(
        "frmAcessos.btnNovoUsuario_click",
        aylis::prelude::instances::form_handler(FrmAcessos::btnNovoUsuario_click),
    );
    ui.register_handler(
        "frmAcessos.btnAtualizarUsuarios_click",
        aylis::prelude::instances::form_handler(FrmAcessos::btnAtualizarUsuarios_click),
    );
    ui.register_handler(
        "frmAcessos.swtBotNovo_change",
        aylis::prelude::instances::form_handler(FrmAcessos::swtBotNovo_change),
    );
    ui.register_handler(
        "frmAcessos.edtNovo_change",
        aylis::prelude::instances::form_handler(FrmAcessos::edtNovo_change),
    );
    ui.register_handler(
        "frmAcessos.btnCriarUsuario_click",
        aylis::prelude::instances::form_handler(FrmAcessos::btnCriarUsuario_click),
    );
    ui.register_handler(
        "frmAcessos.btnCancelarNovo_click",
        aylis::prelude::instances::form_handler(FrmAcessos::btnCancelarNovo_click),
    );
    ui.register_handler(
        "frmAcessos.edtBuscaAcessos_change",
        aylis::prelude::instances::form_handler(FrmAcessos::edtBuscaAcessos_change),
    );
    ui.register_handler(
        "frmAcessos.btnSalvarRamal_click",
        aylis::prelude::instances::form_handler(FrmAcessos::btnSalvarRamal_click),
    );
    ui.register_handler(
        "frmAcessos.btnExcluirRamal_click",
        aylis::prelude::instances::form_handler(FrmAcessos::btnExcluirRamal_click),
    );
    ui.register_handler(
        "frmAcessos.lstAcessos_bind",
        aylis::prelude::instances::form_handler(FrmAcessos::lstAcessos_bind),
    );
    ui.register_form_class("frmCores", FrmCores::bind);
    ui.register_handler(
        "frmCores.segTemaPronto_change",
        aylis::prelude::instances::form_handler(FrmCores::segTemaPronto_change),
    );
    ui.register_handler(
        "frmCores.btnRestaurarCores_click",
        aylis::prelude::instances::form_handler(FrmCores::btnRestaurarCores_click),
    );
    ui.register_handler(
        "frmCores.btnRestaurarGrupo_click",
        aylis::prelude::instances::form_handler(FrmCores::btnRestaurarGrupo_click),
    );
    ui.register_handler(
        "frmCores.corPersonalizada_change",
        aylis::prelude::instances::form_handler(FrmCores::corPersonalizada_change),
    );
    ui.register_form_class("frmEncaminhar", FrmEncaminhar::bind);
    ui.register_handler(
        "frmEncaminhar.form_key_down",
        aylis::prelude::instances::form_handler(FrmEncaminhar::form_key_down),
    );
    ui.register_handler(
        "frmEncaminhar.edtBuscaDestino_change",
        aylis::prelude::instances::form_handler(FrmEncaminhar::edtBuscaDestino_change),
    );
    ui.register_handler(
        "frmEncaminhar.lstDestinos_bind",
        aylis::prelude::instances::form_handler(FrmEncaminhar::lstDestinos_bind),
    );
    ui.register_form_class("frmAgendar", FrmAgendar::bind);
    ui.register_handler(
        "frmAgendar.form_key_down",
        aylis::prelude::instances::form_handler(FrmAgendar::form_key_down),
    );
    ui.register_handler(
        "frmAgendar.dteData_change",
        aylis::prelude::instances::form_handler(FrmAgendar::dteData_change),
    );
    ui.register_handler(
        "frmAgendar.tmeHora_change",
        aylis::prelude::instances::form_handler(FrmAgendar::tmeHora_change),
    );
    ui.register_handler(
        "frmAgendar.btnConfirmarAgendar_click",
        aylis::prelude::instances::form_handler(FrmAgendar::btnConfirmarAgendar_click),
    );
    ui.register_form_class("frmQuemPrecisaConfirmar", FrmQuemPrecisaConfirmar::bind);
    ui.register_handler(
        "frmQuemPrecisaConfirmar.form_key_down",
        aylis::prelude::instances::form_handler(FrmQuemPrecisaConfirmar::form_key_down),
    );
    ui.register_handler(
        "frmQuemPrecisaConfirmar.edtFiltroConfirmacao_change",
        aylis::prelude::instances::form_handler(FrmQuemPrecisaConfirmar::edtFiltroConfirmacao_change),
    );
    ui.register_handler(
        "frmQuemPrecisaConfirmar.btnConfirmarEscolha_click",
        aylis::prelude::instances::form_handler(FrmQuemPrecisaConfirmar::btnConfirmarEscolha_click),
    );
    ui.register_handler(
        "frmQuemPrecisaConfirmar.lstQuemConfirma_bind",
        aylis::prelude::instances::form_handler(FrmQuemPrecisaConfirmar::lstQuemConfirma_bind),
    );
    ui.register_form_class("frmInserirCodigo", FrmInserirCodigo::bind);
    ui.register_handler(
        "frmInserirCodigo.form_key_down",
        aylis::prelude::instances::form_handler(FrmInserirCodigo::form_key_down),
    );
    ui.register_handler(
        "frmInserirCodigo.cbxLinguagemCodigo_change",
        aylis::prelude::instances::form_handler(FrmInserirCodigo::cbxLinguagemCodigo_change),
    );
    ui.register_handler(
        "frmInserirCodigo.btnEnviarCodigo_click",
        aylis::prelude::instances::form_handler(FrmInserirCodigo::btnEnviarCodigo_click),
    );
    ui.register_handler(
        "frmInserirCodigo.btnInserirCodigo_click",
        aylis::prelude::instances::form_handler(FrmInserirCodigo::btnInserirCodigo_click),
    );
    ui.register_handler(
        "frmInserirCodigo.memCodigo_change",
        aylis::prelude::instances::form_handler(FrmInserirCodigo::memCodigo_change),
    );
    ui.register_form_class("frmNovaVotacao", FrmNovaVotacao::bind);
    ui.register_handler(
        "frmNovaVotacao.form_key_down",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::form_key_down),
    );
    ui.register_handler(
        "frmNovaVotacao.btnCriarVotacao_click",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::btnCriarVotacao_click),
    );
    ui.register_handler(
        "frmNovaVotacao.edtPergunta_change",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::edtPergunta_change),
    );
    ui.register_handler(
        "frmNovaVotacao.btnRemoverOpcao_click",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::btnRemoverOpcao_click),
    );
    ui.register_handler(
        "frmNovaVotacao.edtOpcao_change",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::edtOpcao_change),
    );
    ui.register_handler(
        "frmNovaVotacao.btnAdicionarOpcao_click",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::btnAdicionarOpcao_click),
    );
    ui.register_handler(
        "frmNovaVotacao.chkMultipla_change",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::chkMultipla_change),
    );
    ui.register_handler(
        "frmNovaVotacao.chkComPrazo_change",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::chkComPrazo_change),
    );
    ui.register_handler(
        "frmNovaVotacao.prazo_change",
        aylis::prelude::instances::form_handler(FrmNovaVotacao::prazo_change),
    );
    ui.register_form_class("frmPrazoVotacao", FrmPrazoVotacao::bind);
    ui.register_handler(
        "frmPrazoVotacao.form_key_down",
        aylis::prelude::instances::form_handler(FrmPrazoVotacao::form_key_down),
    );
    ui.register_handler(
        "frmPrazoVotacao.prazo_change",
        aylis::prelude::instances::form_handler(FrmPrazoVotacao::prazo_change),
    );
    ui.register_handler(
        "frmPrazoVotacao.btnSalvarPrazo_click",
        aylis::prelude::instances::form_handler(FrmPrazoVotacao::btnSalvarPrazo_click),
    );
    ui.register_handler(
        "frmPrazoVotacao.btnTirarPrazo_click",
        aylis::prelude::instances::form_handler(FrmPrazoVotacao::btnTirarPrazo_click),
    );
    ui.register_form_class("frmAgendadas", FrmAgendadas::bind);
    ui.register_handler(
        "frmAgendadas.form_key_down",
        aylis::prelude::instances::form_handler(FrmAgendadas::form_key_down),
    );
    ui.register_handler(
        "frmAgendadas.lstAgendadas_bind",
        aylis::prelude::instances::form_handler(FrmAgendadas::lstAgendadas_bind),
    );
    ui.register_form_class("frmFigurinhas", FrmFigurinhas::bind);
    ui.register_handler(
        "frmFigurinhas.form_key_down",
        aylis::prelude::instances::form_handler(FrmFigurinhas::form_key_down),
    );
    ui.register_handler(
        "frmFigurinhas.lblCredito_click",
        aylis::prelude::instances::form_handler(FrmFigurinhas::lblCredito_click),
    );
    ui.register_handler(
        "frmFigurinhas.lstFigurinhas_bind",
        aylis::prelude::instances::form_handler(FrmFigurinhas::lstFigurinhas_bind),
    );
    ui.register_form_class("frmResumoConversa", FrmResumoConversa::bind);
    ui.register_handler(
        "frmResumoConversa.form_key_down",
        aylis::prelude::instances::form_handler(FrmResumoConversa::form_key_down),
    );
    ui.register_handler(
        "frmResumoConversa.btnResumir_click",
        aylis::prelude::instances::form_handler(FrmResumoConversa::btnResumir_click),
    );
    ui.register_handler(
        "frmResumoConversa.btnPeriodo24h_click",
        aylis::prelude::instances::form_handler(FrmResumoConversa::btnPeriodo24h_click),
    );
    ui.register_handler(
        "frmResumoConversa.btnPeriodo7d_click",
        aylis::prelude::instances::form_handler(FrmResumoConversa::btnPeriodo7d_click),
    );
    ui.register_handler(
        "frmResumoConversa.btnPeriodo30d_click",
        aylis::prelude::instances::form_handler(FrmResumoConversa::btnPeriodo30d_click),
    );
    ui.register_handler(
        "frmResumoConversa.btnPeriodoRecentes_click",
        aylis::prelude::instances::form_handler(FrmResumoConversa::btnPeriodoRecentes_click),
    );
    ui.register_handler(
        "frmResumoConversa.lstAssuntos_bind",
        aylis::prelude::instances::form_handler(FrmResumoConversa::lstAssuntos_bind),
    );
}

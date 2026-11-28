//! As Configurações no form (`forms/configuracoes/configuracoes.json`): embutir o
//! `frmConfiguracoes` na página da seção (`tabConfiguracoes`, acima do "Sair da conta") na primeira
//! vez que ela aparece, mostrar a aba escolhida e seguir as permissões. Os handlers ficam no
//! `src/forms/configuracoes/configuracoes.rs`.
//!
//! O que esperava esta tela:
//! - a aba Servidor recebe o assistente da 1.13 (`frmServidor`, o mesmo form e o mesmo ViewModel),
//!   embutido na primeira vez que ela aparece (ele põe o foco no endereço), e o quadro "Dados deste
//!   computador" tem a chave "Baixar imagens e vídeos só ao clicar" (MSG-18, 4.22), a
//!   `midia_so_ao_clicar` das preferências do núcleo;
//! - o "Limpar cache" (4.6) chama o `Nucleo::limpar_cache`, fora da thread da tela;
//! - a Inicialização (5.7) liga e desliga o valor do Conversa no `Run` do Windows pelas
//!   `ChavesDoUsuario` que o app recebeu ([`usar_as_chaves`]; os testes passam um falso);
//! - a Privacidade tem o texto do status (2.22) e as Notificações e sons, o aviso da regra D14
//!   (2.17), no form;
//! - a aba Registro do app recebe o `frmRegistroDoApp` (8.3, o [`super::registro`]).
//! - a aba Perfil recebe o `frmPerfil` (8.7 e 8.25, o [`super::perfil`]) a cada vez que aparece, e
//!   ele sai quando ela sai ([`sair_da_secao`]: também na troca de seção da barra);
//! - a aba Tema (8.13) tem o seletor no form, e o [`super::tema`] guarda e aplica a escolha em
//!   todas as janelas;
//! - a aba Privacidade (8.16) tem as chaves no form, e o [`super::privacidade`] lê o servidor a
//!   cada vez que ela aparece e cai quando ela sai (também com a seção);
//! - a aba Pessoas › Usuários recebe o `frmAcessos` (8.11, 8.12, 8.18 e 8.19, o [`super::acessos`])
//!   a cada vez que aparece, e ele sai quando ela sai (também com a seção): a senha digitada no
//!   "Novo usuário" ou no ramal não fica num campo escondido;
//! - as abas Sessão e periféricos (8.20) e Permissões do Windows (8.9) recebem o `frmDispositivos`
//!   (o [`super::dispositivos`]), cada uma com a parte dela, a cada vez que aparecem.

use std::path::PathBuf;
use std::sync::Arc;

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::{ErroDoCache, Nucleo};
use conversa_modelo::permissoes::PermissoesDeUso;
use conversa_sistema::chaves_do_usuario::ChavesDoUsuario;
use conversa_sistema::iniciar_com_o_windows;

use super::{Aba, Grupo, aba_que_fica, grupos_visiveis, primeira_aba};
use crate::generated::{Button, FrmConfiguracoes, FrmConfiguracoesComponents, FrmPrincipal, FrmServidor};
use crate::telas::Ponte;

/// A altura do cabeçalho com as sub-abas e sem elas (o menu de uma aba só não tem a faixa).
const CABECALHO_COM_SUBABAS: f64 = 104.0;
const CABECALHO_SEM_SUBABAS: f64 = 72.0;

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    _ponte: Ponte,
}

/// As chaves do Windows (o `HKEY_CURRENT_USER`) e o executável do app, para a Inicialização: o
/// `main` passa as de verdade; os testes, um falso. Sem elas, a chave fica desligada.
#[derive(Clone)]
pub struct ChavesDoApp {
    pub chaves: Arc<dyn ChavesDoUsuario>,
    pub exe: PathBuf,
}

#[derive(Default)]
struct ChavesDoIniciar(Option<ChavesDoApp>);

/// As chaves que a Inicialização usa (o `main`, com as do sistema e o `current_exe`).
pub fn usar_as_chaves(ui: &mut Ui, chaves: Arc<dyn ChavesDoUsuario>, exe: PathBuf) {
    ui.extension::<ChavesDoIniciar>().0 = Some(ChavesDoApp { chaves, exe });
}

fn chaves(ui: &Ui) -> Option<ChavesDoApp> {
    ui.extension_ref::<ChavesDoIniciar>().and_then(|c| c.0.clone())
}

/// As Configurações embutidas na seção, se já foram abertas nesta sessão.
pub fn aberto(ui: &Ui) -> Option<FrmConfiguracoesComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.tabConfiguracoes.id)
        .iter()
        .find_map(|&form| FrmConfiguracoes::components_of(ui, form))
}

/// A seção Configurações apareceu (o botão da barra, o avatar ou o Ctrl+,): as Configurações
/// entram na página dela na primeira vez da sessão, na aba de antes. Sem o núcleo (os testes de
/// tela que não precisam dele), a página fica só com o "Sair da conta".
pub fn mostrar(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if let Some(c) = aberto(ui) {
        // A volta à seção mostra de novo a aba de antes (o Perfil saiu com a seção).
        ui.with_form::<FrmConfiguracoes>(c.form.id, |frm, ui| {
            let aba = frm.data.aba;
            frm.mostrar_a_aba(ui, aba);
        });
        return;
    }
    if let Err(erro) = embutir(ui, &nucleo) {
        tracing::error!(%erro, "as Configurações não abriram");
    }
}

/// O fim da sessão: as Configurações saem (o assistente do servidor embutido e as pontes caem
/// junto); a próxima conta abre as dela.
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        ui.free(c.form.id);
    }
}

/// A seção Configurações saiu da tela (outra seção da barra): o Perfil sai (a senha digitada não
/// fica num campo escondido) e a Privacidade também (a volta lê o servidor de novo); voltam
/// quando a aba aparecer de novo.
pub fn sair_da_secao(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        super::perfil::ligacao::tirar_de(ui, c.pnlPerfilEmbutido.id);
        super::sistema::ligacao::tirar_de(ui, c.pnlSistemaEmbutido.id);
        super::acessos::ligacao::tirar_de(ui, c.pnlAcessosEmbutido.id);
        super::dispositivos::ligacao::tirar_de(ui, c.pnlDispositivosEmbutido.id);
        ui.with_form::<FrmConfiguracoes>(c.form.id, |frm, _| frm.fechar_a_privacidade());
    }
}

fn embutir(ui: &mut Ui, nucleo: &Nucleo) -> Result<ComponentId, aylis::Error> {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("As Configurações não abriram.").into());
    };
    let c = FrmConfiguracoes::create_in(ui, principal.tabConfiguracoes.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    // As abas seguem as permissões (a primeira volta da ponte traz as de agora).
    ponte.estado_no_form(
        nucleo.permissoes().de_uso().assinar(),
        FrmConfiguracoes::aplicar_as_permissoes,
    );
    // As de agora já antes da primeira volta: os menus de administração não piscam.
    let permissoes = nucleo.permissoes().de_uso().assinar().borrow().clone();
    ui.with_form::<FrmConfiguracoes>(form, move |frm, ui| {
        frm.data.tela = Some(Tela { _ponte: ponte });
        frm.aplicar_as_permissoes(ui, permissoes);
    });
    Ok(form)
}

/// O botão de cada menu.
fn botao_do_grupo(c: &FrmConfiguracoesComponents, grupo: Grupo) -> Button {
    match grupo {
        Grupo::Conta => c.btnGrupoConta,
        Grupo::Aparencia => c.btnGrupoAparencia,
        Grupo::Notificacoes => c.btnGrupoNotificacoes,
        Grupo::Chamadas => c.btnGrupoChamadas,
        Grupo::Inicializacao => c.btnGrupoInicializacao,
        Grupo::Servidor => c.btnGrupoServidor,
        Grupo::Registro => c.btnGrupoRegistro,
        Grupo::Sobre => c.btnGrupoSobre,
        Grupo::Sistema => c.btnGrupoSistema,
        Grupo::Pessoas => c.btnGrupoPessoas,
    }
}

/// O botão de cada sub-aba.
fn botao_da_aba(c: &FrmConfiguracoesComponents, aba: Aba) -> Button {
    match aba {
        Aba::Perfil => c.btnAbaPerfil,
        Aba::Privacidade => c.btnAbaPrivacidade,
        Aba::Tema => c.btnAbaTema,
        Aba::Notificacoes => c.btnAbaNotificacoes,
        Aba::Qualidade => c.btnAbaQualidade,
        Aba::Dispositivos => c.btnAbaDispositivos,
        Aba::Permissoes => c.btnAbaPermissoes,
        Aba::RamalSip => c.btnAbaRamalSip,
        Aba::Inicializacao => c.btnAbaInicializacao,
        Aba::Servidor => c.btnAbaServidor,
        Aba::Registro => c.btnAbaRegistro,
        Aba::Sobre => c.btnAbaSobre,
        Aba::Sistema => c.btnAbaSistema,
        Aba::Ia => c.btnAbaIa,
        Aba::Usuarios => c.btnAbaUsuarios,
    }
}

/// Todas as abas, na ordem das sub-abas.
fn todas_as_abas() -> impl Iterator<Item = Aba> {
    Grupo::todos()
        .into_iter()
        .flat_map(|grupo| grupo.abas().iter().copied())
}

/// O menu do botão `sender`, se for um deles.
pub(crate) fn grupo_do_botao(c: &FrmConfiguracoesComponents, sender: ComponentId) -> Option<Grupo> {
    Grupo::todos()
        .into_iter()
        .find(|&grupo| botao_do_grupo(c, grupo).id == sender)
}

/// A aba do botão `sender`, se for uma delas.
pub(crate) fn aba_do_botao(c: &FrmConfiguracoesComponents, sender: ComponentId) -> Option<Aba> {
    todas_as_abas().find(|&aba| botao_da_aba(c, aba).id == sender)
}

// A aba e as permissões ficam no `Data` do form: quem mexe nelas é um método dele (num handler do
// próprio form, o `with_form` só roda depois do handler).
impl FrmConfiguracoes {
    /// As permissões mudaram (ou chegaram): os menus e as sub-abas que a pessoa vê, e a aba que
    /// fica.
    pub(crate) fn aplicar_as_permissoes(&mut self, ui: &mut Ui, permissoes: PermissoesDeUso) {
        let Some(c) = FrmConfiguracoes::components_of(ui, self.form.id) else {
            return;
        };
        let visiveis = grupos_visiveis(&permissoes);
        for grupo in Grupo::todos() {
            botao_do_grupo(&c, grupo).set_visible(ui, visiveis.contains(&grupo));
        }
        let com_admin = visiveis.iter().any(|grupo| grupo.admin());
        c.lblSecaoAdministracao.set_visible(ui, com_admin);
        let fica = aba_que_fica(self.data.aba, &permissoes);
        self.data.permissoes = permissoes;
        self.mostrar_a_aba(ui, fica);
    }

    /// O clique num menu: a primeira aba dele que a pessoa vê.
    pub(crate) fn abrir_o_grupo(&mut self, ui: &mut Ui, grupo: Grupo) {
        // O menu sumiu entre o clique e aqui: a marca volta para a aba de antes.
        let aba = primeira_aba(grupo, &self.data.permissoes).unwrap_or(self.data.aba);
        self.mostrar_a_aba(ui, aba);
    }

    /// Mostra a `aba` (e a guarda como a de agora).
    pub(crate) fn mostrar_a_aba(&mut self, ui: &mut Ui, aba: Aba) {
        self.data.aba = aba;
        if let Some(c) = FrmConfiguracoes::components_of(ui, self.form.id) {
            pintar_a_aba(ui, c, aba, &self.data.permissoes);
            // O seletor do Tema (8.13) com a escolha de agora, e o valor no `Data` (o mesmo de novo
            // não volta à escolha).
            if aba == Aba::Tema {
                self.data.tema = Some(super::tema::ligacao::pintar_a_aba(ui, c));
                // O quadro das cores (8.22), embaixo do seletor: entra na primeira vez e é pintado
                // a cada vez.
                super::cores::ligacao::mostrar_em(ui, c.pnlCoresEmbutido.id);
            }
        }
        // A Privacidade (8.16) lê o servidor quando a aba aparece e cai quando ela sai.
        if aba == Aba::Privacidade {
            self.abrir_a_privacidade(ui);
        } else {
            self.fechar_a_privacidade();
        }
    }
}

/// Mostra a `aba`: o menu e a sub-aba marcados, o título e a descrição, as sub-abas do menu (com
/// mais de uma à mostra) e o conteúdo dela.
fn pintar_a_aba(ui: &mut Ui, c: FrmConfiguracoesComponents, aba: Aba, permissoes: &PermissoesDeUso) {
    let grupo = aba.grupo();
    for outro in Grupo::todos() {
        botao_do_grupo(&c, outro).set_checked(ui, outro == grupo);
    }
    let do_grupo = grupo.abas_visiveis(permissoes);
    let com_subabas = do_grupo.len() > 1;
    for outra in todas_as_abas() {
        let botao = botao_da_aba(&c, outra);
        botao.set_visible(ui, com_subabas && do_grupo.contains(&outra));
        botao.set_checked(ui, outra == aba);
    }
    c.lytSubabas.set_visible(ui, com_subabas);
    c.lytCabecalhoConfiguracoes.set_height(
        ui,
        if com_subabas {
            CABECALHO_COM_SUBABAS
        } else {
            CABECALHO_SEM_SUBABAS
        },
    );
    c.lblTituloDoGrupo.set_text(ui, grupo.titulo());
    c.lblDescricaoDaAba.set_text(ui, aba.descricao());

    c.estAbaEmDesenvolvimento.set_visible(ui, !aba.tem_tela());
    c.lytAbaPrivacidade.set_visible(ui, aba == Aba::Privacidade);
    c.lytAbaNotificacoes.set_visible(ui, aba == Aba::Notificacoes);
    c.lytAbaInicializacao.set_visible(ui, aba == Aba::Inicializacao);
    c.lytAbaServidor.set_visible(ui, aba == Aba::Servidor);
    c.lytAbaRegistro.set_visible(ui, aba == Aba::Registro);
    // A tabela dos atalhos de teclado (8.10), toda no form; a versão e os avisos de terceiros (9.3
    // e 9.5) pelo [`super::sobre`].
    c.lytAbaSobre.set_visible(ui, aba == Aba::Sobre);
    if aba == Aba::Sobre {
        super::sobre::mostrar(ui, &c);
    }
    c.lytAbaPerfil.set_visible(ui, aba == Aba::Perfil);
    c.lytAbaTema.set_visible(ui, aba == Aba::Tema);
    // A Qualidade (8.14), toda no form: a escolha de agora a cada vez que a aba aparece.
    c.lytAbaQualidade.set_visible(ui, aba == Aba::Qualidade);
    if aba == Aba::Qualidade {
        super::qualidade::ligacao::pintar_a_aba(ui, c);
    }
    // O Perfil entra a cada vez que a aba aparece e sai com ela (8.7): a senha digitada não fica.
    if aba == Aba::Perfil {
        super::perfil::ligacao::mostrar_em(ui, c.pnlPerfilEmbutido.id);
    } else {
        super::perfil::ligacao::tirar_de(ui, c.pnlPerfilEmbutido.id);
    }
    // O Sistema e Pessoas › Usuários (8.11 e 8.12) também: lidos de novo a cada vez, e a chave
    // digitada não fica.
    // O Sistema › Inteligência artificial (8.17) é o mesmo form, com a outra parte.
    let parte_do_sistema = match aba {
        Aba::Sistema => Some(super::sistema::ParteDoSistema::Geral),
        Aba::Ia => Some(super::sistema::ParteDoSistema::Ia),
        _ => None,
    };
    c.lytAbaSistema.set_visible(ui, parte_do_sistema.is_some());
    c.lytAbaUsuarios.set_visible(ui, aba == Aba::Usuarios);
    if let Some(parte) = parte_do_sistema {
        super::sistema::ligacao::mostrar_em(ui, c.pnlSistemaEmbutido.id, parte);
    } else {
        super::sistema::ligacao::tirar_de(ui, c.pnlSistemaEmbutido.id);
    }
    if aba == Aba::Usuarios {
        super::acessos::ligacao::mostrar_em(ui, c.pnlAcessosEmbutido.id);
    } else {
        super::acessos::ligacao::tirar_de(ui, c.pnlAcessosEmbutido.id);
    }
    // Sessão e periféricos (8.20) e Permissões do Windows (8.9): o mesmo form, cada aba com a parte
    // dela, lido de novo a cada vez que aparece (os periféricos e as permissões mudam fora do app).
    let parte_dos_dispositivos = match aba {
        Aba::Dispositivos => Some(super::dispositivos::ParteDosDispositivos::Sessao),
        Aba::Permissoes => Some(super::dispositivos::ParteDosDispositivos::Permissoes),
        _ => None,
    };
    c.lytAbaDispositivos.set_visible(ui, parte_dos_dispositivos.is_some());
    match parte_dos_dispositivos {
        Some(parte) => super::dispositivos::ligacao::mostrar_em(ui, c.pnlDispositivosEmbutido.id, parte),
        None => super::dispositivos::ligacao::tirar_de(ui, c.pnlDispositivosEmbutido.id),
    }
    match aba {
        Aba::Servidor => {
            embutir_o_servidor(ui, c);
            mostrar_a_midia_so_ao_clicar(ui, c);
        }
        Aba::Inicializacao => conferir_o_iniciar(ui, c),
        // O registro entra na primeira vez e lê de novo a cada vez que a aba aparece (8.3).
        Aba::Registro => super::registro::ligacao::mostrar_em(ui, c.pnlRegistroEmbutido.id),
        _ => {}
    }
    ui.invalidate();
}

/// O assistente do servidor (1.13) entra na aba na primeira vez que ela aparece: o mesmo form e o
/// mesmo ViewModel do primeiro uso. Salvar outro servidor sai da conta (2.4).
fn embutir_o_servidor(ui: &mut Ui, c: FrmConfiguracoesComponents) {
    if servidor_embutido(ui, &c).is_some() {
        return;
    }
    match FrmServidor::create_in(ui, c.pnlServidorEmbutido.id) {
        Ok(servidor) => {
            servidor.form.set_align(ui, aylis::prelude::Align::Client);
            let id = servidor.form.id;
            // O `on_show` não vem com o `create_in`: o assistente começa como se abrisse.
            ui.with_form::<FrmServidor>(id, move |frm, ui| frm.form_show(ui, id, &EventArgs::None));
        }
        Err(erro) => tracing::error!(%erro, "o assistente do servidor não entrou nas Configurações"),
    }
}

/// O assistente do servidor embutido na aba Servidor, se já entrou.
pub fn servidor_embutido(ui: &Ui, c: &FrmConfiguracoesComponents) -> Option<crate::generated::FrmServidorComponents> {
    ui.children(c.pnlServidorEmbutido.id)
        .iter()
        .find_map(|&form| FrmServidor::components_of(ui, form))
}

/// "Limpar cache" (4.6): os anexos baixados saem do disco, fora da thread da tela; o botão fica
/// desligado até acabar, e o texto ao lado diz como foi.
pub(crate) fn limpar_o_cache(ui: &mut Ui, c: FrmConfiguracoesComponents) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    c.btnLimparCache.set_enabled(ui, false);
    c.lblAvisoDoCache.set_text(ui, aylis::tr("Limpando o cache..."));
    c.lblAvisoDoCache
        .set_text_color(ui, ColorRef::token("texto_secundario"));
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let resultado = nucleo.limpar_cache().await;
        poster.post(move |ui| {
            if aberto(ui).is_none_or(|aberto| aberto.form.id != c.form.id) {
                return;
            }
            let (texto, erro) = match resultado {
                Ok(()) => (aylis::tr("O cache foi limpo."), false),
                Err(ErroDoCache::Limpar(_)) => (
                    aylis::tr("Alguns arquivos estavam em uso e saem na próxima abertura do Conversa."),
                    true,
                ),
                Err(_) => (aylis::tr("Não foi possível limpar o cache."), true),
            };
            c.lblAvisoDoCache.set_text(ui, texto);
            c.lblAvisoDoCache
                .set_text_color(ui, ColorRef::token(if erro { "erro" } else { "texto_secundario" }));
            c.btnLimparCache.set_enabled(ui, true);
        });
    });
}

/// A chave "Baixar imagens e vídeos só ao clicar" (MSG-18, 4.22) mostra a preferência do núcleo
/// (a guardada, que volta a cada abertura). O `on_change` deste `set_checked` volta com o mesmo
/// valor, e o [`tocar_na_midia_so_ao_clicar`] o ignora.
fn mostrar_a_midia_so_ao_clicar(ui: &mut Ui, c: FrmConfiguracoesComponents) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    c.swtMidiaSoAoClicar.set_checked(ui, nucleo.midia_so_ao_clicar());
}

/// A pessoa tocou a chave da mídia só ao clicar: vale na hora no chat, e o núcleo a grava nas
/// preferências fora da thread da tela (só a troca do valor guardado chega ao núcleo).
pub(crate) fn tocar_na_midia_so_ao_clicar(ui: &mut Ui, ligar: bool) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if nucleo.midia_so_ao_clicar() != ligar {
        nucleo.definir_midia_so_ao_clicar(ligar);
    }
}

/// A Inicialização apareceu: a chave mostra o que está no Windows (lido fora da thread da tela).
fn conferir_o_iniciar(ui: &mut Ui, c: FrmConfiguracoesComponents) {
    let (Some(nucleo), Some(app)) = (crate::telas::nucleo(ui), chaves(ui)) else {
        c.swtIniciarComOWindows.set_enabled(ui, false);
        mostrar_o_aviso_do_iniciar(
            ui,
            &c,
            Some(aylis::tr("Não foi possível conferir o iniciar com o Windows.")),
        );
        return;
    };
    c.swtIniciarComOWindows.set_enabled(ui, false);
    let poster = ui.poster();
    nucleo.rt().spawn_blocking(move || {
        let situacao = iniciar_com_o_windows::situacao(app.chaves.as_ref(), &app.exe);
        if let Err(erro) = &situacao {
            tracing::warn!(%erro, "o iniciar com o Windows não foi conferido");
        }
        poster.post(move |ui| {
            if aberto(ui).is_none_or(|aberto| aberto.form.id != c.form.id) {
                return;
            }
            match situacao {
                Ok(situacao) => {
                    // O valor antes da chave: o `on_change` do código não volta ao Windows.
                    guardar_o_iniciar(ui, &c, Some(situacao.ligado()));
                    c.swtIniciarComOWindows.set_checked(ui, situacao.ligado());
                    c.swtIniciarComOWindows.set_enabled(ui, true);
                    mostrar_o_aviso_do_iniciar(ui, &c, None);
                }
                Err(_) => {
                    guardar_o_iniciar(ui, &c, None);
                    mostrar_o_aviso_do_iniciar(
                        ui,
                        &c,
                        Some(aylis::tr("Não foi possível conferir o iniciar com o Windows.")),
                    );
                }
            }
        });
    });
}

/// A pessoa mexeu na chave: o valor vai ao Windows (fora da thread da tela). Se não for, a chave
/// volta e o aviso diz.
pub(crate) fn definir_o_iniciar(ui: &mut Ui, c: FrmConfiguracoesComponents, ligar: bool) {
    let (Some(nucleo), Some(app)) = (crate::telas::nucleo(ui), chaves(ui)) else {
        c.swtIniciarComOWindows.set_checked(ui, !ligar);
        return;
    };
    c.swtIniciarComOWindows.set_enabled(ui, false);
    let poster = ui.poster();
    nucleo.rt().spawn_blocking(move || {
        let resultado = iniciar_com_o_windows::definir(app.chaves.as_ref(), &app.exe, ligar);
        if let Err(erro) = &resultado {
            tracing::warn!(%erro, ligar, "o iniciar com o Windows não mudou");
        }
        poster.post(move |ui| {
            if aberto(ui).is_none_or(|aberto| aberto.form.id != c.form.id) {
                return;
            }
            c.swtIniciarComOWindows.set_enabled(ui, true);
            if resultado.is_ok() {
                guardar_o_iniciar(ui, &c, Some(ligar));
                mostrar_o_aviso_do_iniciar(ui, &c, None);
            } else {
                // O Windows ficou como estava (`!ligar`, o valor guardado): a chave volta.
                c.swtIniciarComOWindows.set_checked(ui, !ligar);
                mostrar_o_aviso_do_iniciar(
                    ui,
                    &c,
                    Some(aylis::tr("Não foi possível mudar o iniciar com o Windows.")),
                );
            }
        });
    });
}

/// Guarda no `Data` o que o Windows tem no `Run`. Mudar a chave pelo código também dispara o
/// `on_change` (como na VCL): o handler só leva ao Windows a troca desse valor (sem isso, a volta
/// da recusa gravava de novo, sem fim, e a conferência regravava o comando de outro executável).
/// Roda nas respostas do `poster`, fora de um handler do form: o `with_form` é na hora.
fn guardar_o_iniciar(ui: &mut Ui, c: &FrmConfiguracoesComponents, ligado: Option<bool>) {
    ui.with_form::<FrmConfiguracoes>(c.form.id, move |frm, _ui| frm.data.iniciar = ligado);
}

fn mostrar_o_aviso_do_iniciar(ui: &mut Ui, c: &FrmConfiguracoesComponents, aviso: Option<String>) {
    c.lblAvisoDoIniciar.set_visible(ui, aviso.is_some());
    c.lblAvisoDoIniciar.set_text(ui, aviso.unwrap_or_default());
}

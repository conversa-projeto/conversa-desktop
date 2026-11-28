//! A janela principal no form (`forms/principal.json`): o que mexe nos componentes do
//! `frmPrincipal`. Troca o login pela conta (2.2), marca o botão da seção e passa à página dela,
//! põe o número do contador e traz a janela para a frente. As regras ficam no [`super`] (sem o Aylis), e os handlers no
//! `src/forms/principal.rs` (o arquivo que a IDE liga ao form).

use aylis::prelude::*;
use conversa_dados::{AvisosDeMensagem, Nucleo};
use conversa_modelo::aviso::total_de_nao_lidas;
use conversa_modelo::presenca::EstadoPresenca;
use time::OffsetDateTime;

use super::{DicaDaBandeja, Secao, dica_da_bandeja, hora_local, texto_do_contador};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::generated::{Button, FrmConversas, FrmLogin, FrmPrincipal, FrmPrincipalComponents};
use crate::telas::Ponte;

/// Os itens do menu da bandeja (o texto do `mniAbrirConversa` e do `mniSairDoConversa` do
/// `pmnBandeja`, o `popup_menu` do `trayIcone` em `forms/principal.json`), que o `on_menu` do ícone
/// recebe.
pub const MENU_ABRIR: &str = "Abrir Conversa";
pub const MENU_SAIR: &str = "Sair do Conversa";

/// Os botões da barra, cada um com a sua seção.
fn botoes(c: &FrmPrincipalComponents) -> [(Secao, Button); 5] {
    [
        (Secao::Configuracoes, c.btnConfiguracoes),
        (Secao::Chat, c.btnChat),
        (Secao::Atividades, c.btnAtividades),
        (Secao::Chamadas, c.btnChamadas),
        (Secao::Anexos, c.btnAnexos),
    ]
}

/// A seção do `botao` da barra (o `sender` do clique), se for um deles.
pub fn secao_do_botao(ui: &Ui, botao: ComponentId) -> Option<Secao> {
    let c = FrmPrincipal::components(ui)?;
    botoes(&c)
        .into_iter()
        .find(|(_, b)| b.id == botao)
        .map(|(secao, _)| secao)
}

/// Mostra a `secao`: marca o botão dela (e só ele) e passa à página dela. Também é a troca pelo
/// código (o clique numa notificação, Etapa 2.20) e pelo teclado (o Ctrl+, das Configurações,
/// 8.2). Fora do Chat, os menus da mensagem abertos fecham, sem ação nem foco: na raiz da janela
/// (IR-73), eles ficariam por cima da página nova (o clique no botão da barra já os fecha, por fora).
pub fn mostrar_secao(ui: &mut Ui, secao: Secao) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    if secao != Secao::Chat
        && let Some((chat, _)) = crate::telas::chat::ligacao::aberto(ui)
    {
        crate::telas::chat::acoes::fechar_tudo(ui, &chat);
    }
    for (outra, botao) in botoes(&c) {
        botao.set_checked(ui, outra == secao);
    }
    c.tabSecoes.set_tab_index(ui, secao.pagina() as i64);
    if secao == Secao::Chat {
        // O chat aberto volta a aparecer: o que chegou enquanto a pessoa estava em outra seção
        // fica visto agora (3.10).
        crate::telas::olhar_de_novo(ui);
    }
    if secao == Secao::Chamadas {
        // O histórico entra na página na primeira vez e lê de novo a cada volta (6.16).
        crate::telas::chamadas::ligacao::mostrar(ui);
    }
    if secao == Secao::Atividades {
        // A lista entra na página na primeira vez e lê de novo a cada volta (8.4).
        crate::telas::atividades::ligacao::mostrar(ui);
    } else {
        // Fora da seção, o WS 61 relê só o contador (e a lista já lida), como o web.
        crate::telas::atividades::ligacao::sair_da_secao(ui);
    }
    if secao == Secao::Anexos {
        // A galeria entra na página na primeira vez e lê de novo a cada volta (8.26).
        crate::telas::anexos::ligacao::mostrar(ui);
    }
    if secao == Secao::Configuracoes {
        // As Configurações entram na página na primeira vez, na aba de antes (8.2).
        crate::telas::configuracoes::ligacao::mostrar(ui);
    } else {
        // O Perfil sai com a seção: a senha digitada não fica num campo escondido (8.7).
        crate::telas::configuracoes::ligacao::sair_da_secao(ui);
    }
}

/// Abre a conversa ao lado da lista, na seção Chat, pelo caminho do clique na linha (3.13: a que já
/// está aberta recarrega), **só se ela está na lista da conta** (as arquivadas também). O link do
/// `conversa://` (5.8, o [`super::links`]) e o toast (o clique e o "Responder", 5.3 e 5.4,
/// `telas::toasts::ligacao`) passam por aqui. `Ok(false)`: a conversa não é da lista, e nada abre
/// nem muda de seção.
pub fn abrir_a_conversa_da_conta(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<bool, aylis::Error> {
    if !nucleo.conversas().atuais().iter().any(|c| c.id == conversa_id) {
        return Ok(false);
    }
    mostrar_secao(ui, Secao::Chat);
    crate::telas::chat::ligacao::abrir(ui, nucleo, conversa_id).map(|_| true)
}

/// A seção à mostra (a página do `tabSecoes`).
pub fn secao_atual(ui: &Ui) -> Secao {
    FrmPrincipal::components(ui).map_or(Secao::Chat, |c| Secao::da_pagina(c.tabSecoes.tab_index(ui)))
}

/// Mostra a entrada certa para a sessão de agora (2.2): sem sessão, o login; com ela, a conta. É
/// o que a janela faz ao abrir, depois do assistente do servidor.
pub fn mostrar_entrada(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return; // os testes de tela sem o núcleo: a conta, como no form
    };
    if nucleo.sessao().atual().is_some() {
        mostrar_conta(ui);
    } else {
        mostrar_login(ui, &nucleo);
    }
}

/// O login (o `frmLogin` embutido no `pnlEntrada`) no lugar da barra e das seções. Já aberto, só
/// mostra o servidor de agora (o assistente pode ter acabado de salvar); o cadastro aberto dá
/// lugar a ele.
pub fn mostrar_login(ui: &mut Ui, nucleo: &Nucleo) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    fechar_a_lista(ui, &c);
    c.pnlBarra.set_visible(ui, false);
    c.lytAbaDoMenu.set_visible(ui, false);
    c.tabSecoes.set_visible(ui, false);
    c.pnlEntrada.set_visible(ui, true);
    let aberto = ui.children(c.pnlEntrada.id).first().copied();
    match aberto.filter(|&form| FrmLogin::components_of(ui, form).is_some()) {
        Some(login) => crate::telas::login::ligacao::atualizar_servidor(ui, login),
        None => voltar_ao_login(ui, nucleo, None),
    }
}

/// O cadastro (o `frmCadastro`, 2.5) no lugar do login, pelo "Criar conta".
pub fn mostrar_cadastro(ui: &mut Ui, nucleo: &Nucleo) {
    trocar_a_entrada(ui, "o cadastro", |ui, pai| {
        crate::telas::cadastro::ligacao::embutir(ui, pai, nucleo).map(|_| ())
    });
}

/// O login no lugar do que estiver no `pnlEntrada` (o cadastro, 2.5). Com `conta_criada`, o login
/// da conta nova vai no campo, com o aviso de sucesso.
pub fn voltar_ao_login(ui: &mut Ui, nucleo: &Nucleo, conta_criada: Option<&str>) {
    trocar_a_entrada(ui, "o login", |ui, pai| {
        crate::telas::login::ligacao::embutir(ui, pai, nucleo, conta_criada).map(|_| ())
    });
}

/// Libera o que está no `pnlEntrada` (o ViewModel e a ponte caem junto) e põe a tela nova.
fn trocar_a_entrada(ui: &mut Ui, tela: &str, embutir: impl FnOnce(&mut Ui, ComponentId) -> Result<(), aylis::Error>) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    let abertos: Vec<ComponentId> = ui.children(c.pnlEntrada.id).to_vec();
    for form in abertos {
        ui.free(form);
    }
    if let Err(erro) = embutir(ui, c.pnlEntrada.id) {
        tracing::error!(%erro, tela, "a tela de entrada não abriu");
    }
}

/// A conta: a barra (ou a aba dela, se a pessoa a ocultou) e as seções, no Chat. O login, se
/// estava aberto, cai (e o ViewModel e a ponte dele com ele).
pub fn mostrar_conta(ui: &mut Ui) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    let login: Vec<ComponentId> = ui.children(c.pnlEntrada.id).to_vec();
    for form in login {
        ui.free(form);
    }
    let oculto = crate::telas::nucleo(ui).is_some_and(|nucleo| nucleo.menu_oculto());
    c.pnlEntrada.set_visible(ui, false);
    aplicar_o_menu(ui, &c, oculto);
    c.tabSecoes.set_visible(ui, true);
    abrir_a_lista(ui, &c);
    mostrar_secao(ui, Secao::Chat);
}

/// A barra de navegação à mostra ou oculta (GER-10, 2.30; W `NavBar.vue`): oculta, as seções
/// ganham a largura dela, e a aba do `lytAbaDoMenu`, no pé da borda esquerda, a traz de volta.
fn aplicar_o_menu(ui: &mut Ui, c: &FrmPrincipalComponents, oculto: bool) {
    c.pnlBarra.set_visible(ui, !oculto);
    c.lytAbaDoMenu.set_visible(ui, oculto);
}

/// O "Ocultar menu" (`oculto`) e o "Mostrar menu" (2.30): a escolha vai às preferências pelo
/// núcleo (sem ele, vale até fechar), e o foco passa ao botão que aparece no lugar do clicado,
/// para o teclado não ficar num botão que sumiu.
pub fn ocultar_menu(ui: &mut Ui, oculto: bool) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        nucleo.definir_menu_oculto(oculto);
    }
    aplicar_o_menu(ui, &c, oculto);
    let foco = if oculto {
        c.btnMostrarMenu.id
    } else {
        c.btnOcultarMenu.id
    };
    ui.set_focus(foco);
}

/// A lista de conversas (2.6) no `pnlLista`, uma por sessão: já aberta, fica. Sem o núcleo (os
/// testes de tela que não precisam dele), o painel fica vazio.
fn abrir_a_lista(ui: &mut Ui, c: &FrmPrincipalComponents) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let aberta = ui
        .children(c.pnlLista.id)
        .iter()
        .any(|&form| FrmConversas::components_of(ui, form).is_some());
    if aberta {
        return;
    }
    if let Err(erro) = crate::telas::conversas::ligacao::embutir(ui, c.pnlLista.id, &nucleo) {
        tracing::error!(%erro, "a lista de conversas não abriu");
    }
}

/// O fim da sessão tira os visualizadores de PDF (4.18), do Office (4.25) e de vídeo (4.11; as
/// cópias deles saem com o cache), a lista, o chat aberto, os painéis do grupo e das pastas, o
/// histórico de chamadas e as Configurações (o ViewModel e a ponte de cada um caem junto); a
/// próxima conta abre outra lista.
fn fechar_a_lista(ui: &mut Ui, c: &FrmPrincipalComponents) {
    crate::telas::visualizador_pdf::ligacao::fechar(ui);
    crate::telas::visualizador_office::ligacao::fechar(ui);
    crate::telas::visualizador_video::ligacao::fechar(ui);
    crate::telas::dados_do_grupo::ligacao::fechar(ui);
    crate::telas::pastas::ligacao::fechar(ui);
    crate::telas::chat::ligacao::fechar(ui);
    // As janelas de conversa separadas (9.6) também.
    crate::telas::janela_conversa::ligacao::fechar_todas(ui);
    // As janelas do chat de uma ligação (6.29) também.
    crate::telas::chat_da_ligacao::ligacao::fechar_todas(ui);
    // E os chats de ligação expandidos na bolha e no histórico, com as mensagens lidas.
    crate::telas::chat_da_ligacao::ligacao::esquecer_as_expansoes(ui);
    crate::telas::chamadas::ligacao::fechar(ui);
    crate::telas::atividades::ligacao::fechar(ui);
    crate::telas::anexos::ligacao::fechar(ui);
    crate::telas::configuracoes::ligacao::fechar(ui);
    // A pesquisa em todos os chats (8.5) sai antes da lista que ela esconde.
    crate::telas::pesquisa::ligacao::fechar(ui);
    let listas: Vec<ComponentId> = ui
        .children(c.pnlLista.id)
        .iter()
        .copied()
        .filter(|&form| FrmConversas::components_of(ui, form).is_some())
        .collect();
    for form in listas {
        ui.free(form);
    }
}

/// O login à mostra (o `pnlEntrada` visível).
pub fn no_login(ui: &Ui) -> bool {
    FrmPrincipal::components(ui).is_some_and(|c| c.pnlEntrada.visible(ui))
}

/// A janela `principal` segue a sessão do núcleo (2.4): o fim dela (o 401, o vencimento, o "Sair
/// da conta") volta ao login, com o aviso da que expirou, e o vencimento perto avisa pela
/// notificação. O socket fora do ar mostra a faixa (2.18). A dica da bandeja segue as não lidas
/// (2.19). Com a sincronização, o meu avatar segue a minha presença (2.15). A ponte fica no `Data`
/// do form.
pub fn seguir_a_sessao(ui: &Ui, principal: ComponentId, nucleo: &Nucleo) -> Ponte {
    let mut ponte = Ponte::new(ui, principal, nucleo.rt().clone());
    ponte.estado(nucleo.sessao().assinar(), |ui, sessao| {
        mudou_a_sessao(ui, sessao.is_some())
    });
    ponte.estado(nucleo.vencimento(), avisar_o_vencimento);
    ponte.estado(nucleo.conexao().sem_tempo_real().assinar(), mostrar_a_faixa);
    // O fim da sessão esvazia a lista: o contador some, e a dica volta a ser só o nome.
    ponte.estado(nucleo.conversas().assinar(), |ui, conversas| {
        mostrar_as_nao_lidas(ui, total_de_nao_lidas(&conversas))
    });
    // O link do `conversa://` que esperava a lista da sessão abre quando ela chega (5.8).
    ponte.estado(nucleo.conversas().assinar_carregada(), super::links::ao_carregar);
    // A "Nova conversa" da Jump List (9.10) que esperava a lista também.
    ponte.estado(nucleo.conversas().assinar_carregada(), super::jump_list::ao_carregar);
    // O toque no toast pelo ativador COM (IR-19) que esperava a lista também.
    ponte.estado(
        nucleo.conversas().assinar_carregada(),
        crate::telas::toasts::ativacao::ao_carregar,
    );
    // A mensagem nova com a janela sem o foco pisca o botão da barra (5.6).
    ponte.eventos(nucleo.avisos().assinar(), |ui, aviso| {
        crate::telas::principal::barra_de_tarefas::ao_avisar(ui, &aviso)
    });
    // Os toasts de mensagem (5.3): um por conversa.
    if let Some(toasts) = nucleo.toasts() {
        ponte.eventos(toasts.assinar(), |ui, aviso| {
            crate::telas::toasts::ligacao::ao_avisar(ui, &aviso)
        });
    }
    // A conversa aberta (a tela da conversa a diz ao núcleo) vai aos avisos com o foco da janela.
    let avisos = nucleo.avisos().clone();
    ponte.estado(nucleo.uso().situacao().assinar(), move |ui, situacao| {
        avisar_o_foco_em(ui, &avisos, situacao.conversa_aberta)
    });
    // O meu avatar na barra com a minha foto ou a inicial do meu nome (W `inicialUsuario` e o
    // `auth.avatarUrl`, no `NavBar`): a sessão de agora, e de novo a cada troca (a foto nova do
    // Perfil muda o `avatar_identificador` da sessão).
    ponte.estado(nucleo.sessao().assinar(), |ui, sessao| {
        mostrar_meu_nome(ui, sessao.as_ref().map_or("", |s| s.nome.as_str()));
        mostrar_minha_foto(ui, sessao.as_ref().and_then(|s| s.avatar_identificador.clone()));
    });
    if let Some(sync) = nucleo.sincronizacao() {
        // A sessão nova começa com a presença vazia (o fim da outra a limpa), e o meu 60 muda o
        // mapa: o usuário lido a cada mudança basta.
        let usuario = nucleo.usuario();
        ponte.estado(sync.presenca().presencas().assinar(), move |ui, presencas| {
            let eu = *usuario.borrow();
            mostrar_minha_presenca(ui, eu.and_then(|eu| presencas.get(&eu)).map(|p| p.estado));
        });
        // O contador das atividades pendentes na barra (8.4, ATV-02): o fim da sessão o zera.
        ponte.estado(sync.atividades().novas().assinar(), |ui, pendentes| {
            mostrar_atividades(ui, i64::from(pendentes))
        });
    }
    ponte
}

/// A conversa aberta com a janela focada vai aos avisos do núcleo (2.11, doc 07 D15; W
/// `isChatAtivoEFocado`, no `stores/chat.ts`): a mensagem nova nela não avisa nem toca (5.2). Com
/// a janela sem o foco, minimizada ou só na bandeja, nenhuma. Chamado quando a janela ganha ou
/// perde o foco; a troca da conversa aberta chega pela ponte do [`seguir_a_sessao`].
pub fn avisar_o_foco(ui: &Ui, nucleo: &Nucleo) {
    avisar_o_foco_em(ui, nucleo.avisos(), nucleo.uso().situacao().atual().conversa_aberta);
}

fn avisar_o_foco_em(ui: &Ui, avisos: &AvisosDeMensagem, aberta: Option<i64>) {
    // Pelos componentes (o `get` do form não serve: dentro do `form_activate` ele está ocupado).
    let focada = FrmPrincipal::components(ui).is_some_and(|c| crate::telas::olhando_para(ui, c.form.id));
    // Com a principal sem o foco, a conversa da janela separada que a pessoa está olhando (9.6):
    // a regra vale para qualquer janela que mostre a conversa.
    let em_foco = aberta
        .filter(|_| focada)
        .or_else(|| crate::telas::janela_conversa::ligacao::conversa_separada_em_foco(ui));
    avisos.definir_em_foco(em_foco);
}

/// A faixa "sem conexão em tempo real" no alto da janela (2.18, FC-214, GER-02): o núcleo diz
/// quando (o socket ligado e sem conectar há 5 s, fora da regra D14).
fn mostrar_a_faixa(ui: &mut Ui, sem_tempo_real: bool) {
    if let Some(c) = FrmPrincipal::components(ui) {
        c.pnlSemTempoReal.set_visible(ui, sem_tempo_real);
    }
}

/// O nome da sessão no meu avatar da barra: dele sai a inicial (sem sessão, o avatar vazio).
fn mostrar_meu_nome(ui: &mut Ui, nome: &str) {
    if let Some(c) = FrmPrincipal::components(ui) {
        c.avtPerfil.set_display_name(ui, nome);
    }
}

/// O identificador da minha foto na barra (o da sessão de agora), para a foto que chega depois
/// ([`foto_chegou`]) ir só se ainda for a minha, e se a foto está posta no avatar (o `Avatar` do
/// Aylis não diz: os testes perguntam aqui, [`minha_foto_na_barra`]).
#[derive(Default)]
struct MinhaFoto(Option<String>, bool);

/// O meu avatar da barra está com a foto (e não com a inicial).
pub fn minha_foto_na_barra(ui: &Ui) -> bool {
    ui.extension_ref::<MinhaFoto>().is_some_and(|f| f.1)
}

/// A minha foto no avatar da barra (o `avatar_identificador` da sessão, validado pelos
/// [`fotos`](crate::telas::fotos)); sem ela, ou até ela chegar, a inicial.
fn mostrar_minha_foto(ui: &mut Ui, identificador: Option<String>) {
    let foto = identificador
        .as_deref()
        .and_then(|id| crate::telas::fotos::foto(ui, id));
    ui.extension::<MinhaFoto>().0 = identificador;
    por_a_minha_foto(ui, foto);
}

fn por_a_minha_foto(ui: &mut Ui, foto: Option<aylis::core::Image>) {
    let com_foto = foto.is_some();
    let posta = if let Some(c) = FrmPrincipal::components(ui)
        && let Some(a) = ui.get_mut::<aylis::controls::Avatar>(c.avtPerfil.id)
    {
        a.set_picture(foto);
        com_foto
    } else {
        false
    };
    ui.extension::<MinhaFoto>().1 = posta;
    ui.invalidate();
}

/// A foto `identificador` chegou: o meu avatar da barra a recebe, se ainda é a minha.
pub(crate) fn foto_chegou(ui: &mut Ui, identificador: &str) {
    let minha = ui
        .extension_ref::<MinhaFoto>()
        .is_some_and(|f| f.0.as_deref() == Some(identificador));
    if minha {
        let foto = crate::telas::fotos::foto(ui, identificador);
        por_a_minha_foto(ui, foto);
    }
}

/// O meu avatar na barra mostra como os outros me veem (como o web): verde, amarelo ou cinza (o
/// offline, também sem o socket). A dica do botão diz em palavras.
fn mostrar_minha_presenca(ui: &mut Ui, estado: Option<EstadoPresenca>) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    let (bolinha, texto) = match estado {
        Some(EstadoPresenca::Ativo) => (Presence::Online, aylis::tr("Para os outros você aparece ativo")),
        Some(EstadoPresenca::Ausente) => (Presence::Away, aylis::tr("Para os outros você aparece ausente")),
        Some(EstadoPresenca::Offline) | None => (Presence::Offline, aylis::tr("Para os outros você aparece offline")),
    };
    c.avtPerfil.set_presence(ui, bolinha);
    c.btnConfiguracoes
        .set_hint(ui, format!("{}\n{}", aylis::tr("Configurações"), texto));
}

/// A sessão começou ou acabou: a conta ou o login, se a janela ainda não está nele. Entrar pelo
/// login já mostra a conta (o evento dele); aqui, o fim e a sessão que chega por outro caminho.
fn mudou_a_sessao(ui: &mut Ui, com_sessao: bool) {
    match (com_sessao, no_login(ui)) {
        (true, true) => mostrar_conta(ui),
        (false, false) => {
            if let Some(nucleo) = crate::telas::nucleo(ui) {
                mostrar_login(ui, &nucleo);
            }
        }
        _ => {}
    }
}

/// Faltam 15 min ou menos para o token vencer: "Sua sessão vence às hh:mm" na notificação do
/// Windows (DSK-38). Uma vez por sessão: o núcleo só muda o valor quando o vencimento muda.
fn avisar_o_vencimento(ui: &mut Ui, vencimento: Option<OffsetDateTime>) {
    let (Some(vence), Some(c)) = (vencimento, FrmPrincipal::components(ui)) else {
        return;
    };
    let hora = hora_local(vence, conversa_registro::fuso_local(vence));
    c.ntfSessao
        .set_text(ui, aylis::tr_with("Sua sessão vence às {0}", &[&hora]));
    if let Err(erro) = aylis::controls::Notification::show(ui, c.ntfSessao.id) {
        tracing::warn!(%erro, "o aviso do vencimento da sessão não apareceu");
    }
}

/// O contador das atividades pendentes na barra (ATV-02): some sem pendentes e para em "99+".
/// Com a barra oculta, o ponto na aba "Mostrar menu" diz que há pendentes (2.30, como o web).
pub fn mostrar_atividades(ui: &mut Ui, pendentes: i64) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    c.bdgMenuOculto.set_visible(ui, pendentes > 0);
    match texto_do_contador(pendentes) {
        Some(numero) => {
            c.bdgAtividades.set_text(ui, numero);
            c.bdgAtividades.set_visible(ui, true);
        }
        None => c.bdgAtividades.set_visible(ui, false),
    }
}

/// Traz a janela principal para a frente: abre se não estiver aberta e mostra a escondida (na
/// bandeja) ou minimizada (`WindowCommand::Show`, que também a passa à frente). É o clique e o
/// "Abrir Conversa" da bandeja e o pedido de outra instância (TODO 1.17). À mostra, a lista volta
/// a vir de 2 em 2 min e a minha presença, ativa (2.16).
pub fn trazer_para_frente(ui: &mut Ui, principal: ComponentId) {
    // Já aberto, o `show` só sobe o form na pilha do Aylis.
    let _ = ui.show(principal);
    ui.window_command(principal, WindowCommand::Show);
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        nucleo.definir_janela_visivel(true);
    }
    crate::telas::janela_escondida::definir(ui, true);
}

/// O X (ou o Alt+F4) escondeu a janela na bandeja (2.19, DSK-04): a janela some, e o app, a
/// bandeja e o socket seguem (o socket dentro da regra D14). Escondida, a minha presença vai
/// inativa, como na minimizada (2.16). Na primeira vez, o aviso de onde o Conversa ficou
/// (`ntfBandeja`, a notificação do Windows).
pub fn esconder_na_bandeja(ui: &mut Ui, principal: ComponentId, nucleo: &Nucleo) {
    ui.window_command(principal, WindowCommand::Hide);
    // Uma janela de conversa separada à mostra (9.6) segura o app à mostra para a presença.
    nucleo.definir_janela_visivel(crate::telas::janela_conversa::ligacao::alguma_separada_a_mostra(
        ui, None,
    ));
    crate::telas::janela_escondida::definir(ui, false);
    tracing::info!("o X escondeu a janela na bandeja");
    if !nucleo.primeira_vez_na_bandeja() {
        return;
    }
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    if let Err(erro) = aylis::controls::Notification::show(ui, c.ntfBandeja.id) {
        tracing::warn!(%erro, "o aviso da bandeja não apareceu");
    }
}

/// Fechar o app com arquivo subindo (4.2, FC-400; o [`super::enviando_arquivos`]): a janela vem
/// para a frente com a confirmação. "Sair agora" fecha (`sair`); "Manter aberto" (e o
/// Esc, e o X do diálogo) esconde a janela na bandeja, e o envio continua.
pub fn confirmar_a_saida(ui: &mut Ui, principal: ComponentId, sair: impl FnOnce(&mut Ui) + 'static) {
    trazer_para_frente(ui, principal);
    let confirmacao = Confirmacao::new(
        aylis::tr("Há arquivos sendo enviados"),
        aylis::tr(
            "Se o Conversa fechar agora, o envio para no meio, e os arquivos que não terminaram podem não chegar. Aberto, ele fica na bandeja até o envio terminar.",
        ),
    )
    .confirmar_com(aylis::tr("Sair agora"))
    .cancelar_com(aylis::tr("Manter aberto"))
    .perigosa();
    let aberta = dialogos::confirmar(ui, confirmacao, move |ui, sair_mesmo| {
        if sair_mesmo {
            tracing::info!("o app fecha com arquivos sendo enviados (a pessoa confirmou)");
            sair(ui);
        } else if let Some(nucleo) = crate::telas::nucleo(ui) {
            esconder_na_bandeja(ui, principal, &nucleo);
        }
    });
    if let Err(erro) = aberta {
        // Sem a pergunta, o app não fecha no meio do envio: segue na bandeja.
        tracing::error!(%erro, "a confirmação de sair não abriu");
        if let Some(nucleo) = crate::telas::nucleo(ui) {
            esconder_na_bandeja(ui, principal, &nucleo);
        }
    }
}

/// As não lidas (o núcleo conta, sem as arquivadas) no contador do botão da barra de tarefas
/// (`tskBarra`, 5.6, DSK-11, DSK-15) e no selo e na dica do ícone da bandeja (DSK-03, 2.19). O
/// contador some sem não lidas e para em "99+", como o da barra do app; o selo com a descrição que
/// o Narrador lê ("3 mensagens não lidas", o contorno da IR-61) vai pelo [`super::barra_de_tarefas`],
/// e a dica da bandeja diz a frase.
fn mostrar_as_nao_lidas(ui: &mut Ui, nao_lidas: i64) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    let contador = texto_do_contador(nao_lidas).unwrap_or_default();
    c.tskBarra.set_badge(ui, contador.clone());
    c.trayIcone.set_badge(ui, contador);
    super::barra_de_tarefas::mostrar_o_selo(ui, nao_lidas);
    let dica = match dica_da_bandeja(nao_lidas) {
        DicaDaBandeja::SoONome => aylis::tr("Conversa"),
        DicaDaBandeja::UmaNaoLida => aylis::tr("Conversa — 1 mensagem não lida"),
        DicaDaBandeja::NaoLidas(quantas) => {
            aylis::tr_with("Conversa — {0} mensagens não lidas", &[&quantas.to_string()])
        }
    };
    c.trayIcone.set_hint(ui, dica);
}

/// Outra instância do Conversa foi aberta nesta sessão do Windows e repassou os `argumentos`
/// (`conversa_sistema::instancia`): a janela desta vem para a frente, menos com o `--minimizado`
/// (5.7, o [`super::inicio`]); com o link do `conversa://` (5.8), a conversa dele abre (o
/// [`super::links`]), e o link recusado não faz nada. As tarefas da Jump List (9.10, o
/// [`super::jump_list`]): o "Sair do Conversa" fecha o app (como o da bandeja), e a "Nova
/// conversa" traz a janela com a busca da lista. No registro, só quantos são (vêm de fora).
pub fn abrir_de_novo(ui: &mut Ui, argumentos: Vec<String>) {
    let pedido = conversa_sistema::argumentos::ArgumentosDoApp::ler(&argumentos);
    tracing::info!(
        argumentos = argumentos.len(),
        link = pedido.link.is_some(),
        recusados = pedido.recusados,
        nova_conversa = pedido.nova_conversa,
        sair = pedido.sair,
        toque = pedido.toque.is_some(),
        "outra instância pediu a janela"
    );
    if pedido.sair {
        super::jump_list::sair(ui);
        return;
    }
    // O toque no toast que outra instância recebeu do ativador COM (IR-19): quem decide a janela é
    // a ação dele (o "Marcar como lida" e a resposta digitada não a trazem).
    if let Some(toque) = pedido.toque {
        crate::telas::toasts::ativacao::ao_tocar(ui, toque);
        return;
    }
    if !super::inicio::trazer_a_janela(&pedido) {
        if pedido.recusados > 0 {
            tracing::info!("o link do conversa:// não está no formato: nada abre");
        } else {
            tracing::info!("o pedido é do iniciar com o Windows: a janela fica onde está");
        }
        return;
    }
    let Some(principal) = FrmPrincipal::get(ui).map(|f| f.form.id) else {
        return;
    };
    trazer_para_frente(ui, principal);
    if let Some(link) = pedido.link {
        super::links::pedir(ui, link);
    }
    if pedido.nova_conversa {
        super::jump_list::pedir_a_nova_conversa(ui);
    }
}

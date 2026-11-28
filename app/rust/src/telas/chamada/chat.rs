//! O chat da chamada na janela dela (TODO 6.21, FC-719, CHA-18; 6.24, FC-723, CHA-24; W
//! `ChatChamada.vue`, o `garantirChatChamada` do store `call`; K `core/ui` `ChatDaChamada.kt`).
//!
//! - **a pílula do chat** (azul com o painel aberto) abre e fecha o painel à direita da janela,
//!   que cresce para a esquerda o que o painel ocupa (ela fica no canto de cima, à direita);
//! - **sem o grupo ainda** (a chamada sem `conversa_chat_id`): o texto do web ("As mensagens
//!   enviadas aqui ficam num grupo com quem está na chamada.") e um campo. O **primeiro envio**
//!   (o Enter; o Shift+Enter quebra a linha) cria o grupo pelo `PUT /chamada/chat` (o
//!   `garantir_chat` do gerenciador), e a mensagem vai pelo chat completo que abre no lugar. Como
//!   o web: o grupo novo leva o nome dos participantes, e só a ligação feita dentro do chat de
//!   outra ligação reaproveita aquele chat (é o servidor quem decide, doc 01 §9.12);
//! - **com o grupo** (o meu primeiro envio, o `conversa_chat_id` dos dados ou o WS 57
//!   `{acao:"chat"}` de quem criou): o painel é **o próprio chat do app** (o `frmChat`, pelo
//!   [`chat::montar`], com a lista e o campo completos: anexos, respostas, reações...), registrado
//!   como embutido ([`chat::registrar_embutido`]) para os handlers dele acharem a conversa. Fica
//!   sem o que só o chat da principal tem (a gravação, a pesquisa, o agendar, as pastas);
//! - o grupo que ainda não está na lista de conversas da conta (o WS 40 não vai para quem pediu)
//!   é lido de novo (`GET /conversas`) antes de o chat abrir, para ele abrir como grupo;
//! - o fim da chamada (a janela fecha) solta o chat antes do form da janela.
//!
//! O estado fica no `Ui` (há uma janela da chamada por vez).

use aylis::prelude::*;
use conversa_chamada::{EstadoChamada, FaseChamada};

use super::gerenciador;
use crate::generated::{ButtonStyle, FrmChamando, FrmChamandoComponents};
use crate::telas;
use crate::telas::chat::ligacao::{self as chat, ChatEmbutido};

/// O que o painel ocupa na janela (o `width` do `pnlChatDaChamada`).
pub const LARGURA_DO_PAINEL: f64 = 340.0;

/// O painel do chat da janela da chamada, no `Ui`.
#[derive(Default)]
struct PainelDoChat {
    /// A janela com o painel aberto.
    aberto: Option<ComponentId>,
    /// O chat montado no painel e a conversa dele.
    chat: Option<(ComponentId, i64)>,
    /// O primeiro envio está criando o grupo (um pedido só, e o campo fica travado).
    criando: bool,
    /// A lista de conversas está sendo lida de novo para o grupo `i64` aparecer nela.
    lendo_a_lista: Option<i64>,
}

fn painel(ui: &Ui) -> Option<&PainelDoChat> {
    ui.extension_ref::<PainelDoChat>()
}

/// O painel está aberto na janela `form`.
pub fn aberto(ui: &Ui, form: ComponentId) -> bool {
    painel(ui).and_then(|p| p.aberto) == Some(form)
}

/// O chat montado no painel e a conversa dele (para os testes).
pub fn chat_no_painel(ui: &Ui) -> Option<(ComponentId, i64)> {
    painel(ui).and_then(|p| p.chat)
}

/// Como a pílula do chat fica: à mostra e ativa só na ativa (como o web, que mostra o chat com a
/// chamada conectada), azul com o painel aberto, e o nome para o Narrador diz o que ela faz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PilulaDoChat {
    pub visivel: bool,
    pub ativa: bool,
    pub azul: bool,
    pub nome: String,
}

/// A pílula do chat pela fase e pelo painel (a regra, sem a tela).
pub fn pilula_do_chat(fase: FaseChamada, painel_aberto: bool) -> PilulaDoChat {
    let ativa = fase == FaseChamada::Ativa;
    PilulaDoChat {
        visivel: ativa || (painel_aberto && fase == FaseChamada::Encerrando),
        ativa,
        azul: painel_aberto,
        nome: if painel_aberto {
            aylis::tr("Fechar o chat da chamada")
        } else {
            aylis::tr("Abrir o chat da chamada")
        },
    }
}

/// A pílula do chat da janela `c` (o `preencher` do [`super::chamando`] chama depois das outras).
pub fn acertar_a_pilula(ui: &mut Ui, c: &FrmChamandoComponents, fase: FaseChamada) {
    let p = pilula_do_chat(fase, aberto(ui, c.form.id));
    let botao = c.btnChatDaChamada;
    botao.set_visible(ui, p.visivel);
    botao.set_enabled(ui, p.ativa);
    botao.set_accessible_name(ui, p.nome);
    botao.set_style(
        ui,
        if p.azul {
            ButtonStyle::PilulaLigada
        } else {
            ButtonStyle::Pilula
        },
    );
}

/// O estado do gerenciador mudou (pela ponte da janela principal, **antes** do
/// [`super::chamando::ao_mudar`]): sem chamada, o chat sai antes do form da janela; com o grupo
/// conhecido e o painel aberto, o chat dele abre no painel.
pub fn ao_mudar(ui: &mut Ui, estado: &EstadoChamada) {
    if estado.fase == FaseChamada::Inativo {
        limpar(ui);
        return;
    }
    let Some(form) = painel(ui).and_then(|p| p.aberto) else {
        return;
    };
    if let Some(conversa_id) = estado.conversa_chat_id
        && !painel(ui).is_some_and(|p| p.criando)
    {
        abrir_o_grupo(ui, form, conversa_id, None);
    }
}

/// A pílula: abre ou fecha o painel.
pub fn alternar(ui: &mut Ui, form: ComponentId) {
    if aberto(ui, form) {
        fechar_o_painel(ui, form);
    } else {
        abrir_o_painel(ui, form);
    }
}

/// Abre o painel ao lado: o chat do grupo, se ele já existe; senão, o campo do primeiro envio.
pub fn abrir_o_painel(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    if aberto(ui, form) {
        return;
    }
    let Some(atual) = gerenciador(ui).map(|g| g.atual()) else {
        return;
    };
    ui.extension::<PainelDoChat>().aberto = Some(form);
    c.pnlChatDaChamada.set_visible(ui, true);
    crescer(ui, &c, LARGURA_DO_PAINEL);
    mostrar_o_campo(ui, &c, true);
    acertar_a_pilula(ui, &c, atual.fase);
    match atual.conversa_chat_id {
        Some(conversa_id) => abrir_o_grupo(ui, form, conversa_id, None),
        None => {
            ui.set_focus(c.memPrimeiraDaChamada.id);
        }
    }
    tracing::info!(chamada = atual.chamada_id, "o painel do chat da chamada abriu");
}

/// Fecha o painel: o chat sai (o rascunho dele fica, como em qualquer conversa) e a janela volta
/// ao tamanho de antes.
pub fn fechar_o_painel(ui: &mut Ui, form: ComponentId) {
    if !aberto(ui, form) {
        return;
    }
    soltar_o_chat(ui);
    ui.extension::<PainelDoChat>().aberto = None;
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    c.pnlChatDaChamada.set_visible(ui, false);
    crescer(ui, &c, -LARGURA_DO_PAINEL);
    if let Some(fase) = gerenciador(ui).map(|g| g.atual().fase) {
        acertar_a_pilula(ui, &c, fase);
    }
    ui.set_focus(c.btnChatDaChamada.id);
}

/// O Enter no campo sem o grupo (6.21): cria o grupo (uma vez) e manda o `texto` por ele.
pub fn primeiro_envio(ui: &mut Ui, form: ComponentId, texto: String) {
    let texto = texto.trim().to_owned();
    if texto.is_empty() || painel(ui).is_some_and(|p| p.criando) {
        return;
    }
    let (Some(c), Some(g), Some(nucleo)) = (
        FrmChamando::components_of(ui, form),
        gerenciador(ui),
        telas::nucleo(ui),
    ) else {
        return;
    };
    ui.extension::<PainelDoChat>().criando = true;
    c.memPrimeiraDaChamada.set_read_only(ui, true);
    c.lblErroChatDaChamada.set_visible(ui, false);
    c.lblSemChatDaChamada.set_text(ui, aylis::tr("Abrindo o chat..."));
    let poster = ui.poster();
    let leitura = nucleo.clone();
    nucleo.rt().spawn(async move {
        let conversa = g.garantir_chat().await;
        if let Some(id) = conversa
            && !leitura.conversas().atuais().iter().any(|c| c.id == id)
            && let Err(erro) = leitura.conversas().atualizar().await
        {
            tracing::warn!("a lista não veio com o grupo da chamada: {}", erro.para_registro());
        }
        poster.post_to(form, move |ui| depois_de_criar(ui, form, conversa, texto));
    });
}

/// A resposta do `PUT /chamada/chat`: o chat do grupo abre e a mensagem vai; ou o aviso, e o
/// campo volta com o texto.
fn depois_de_criar(ui: &mut Ui, form: ComponentId, conversa: Option<i64>, texto: String) {
    ui.extension::<PainelDoChat>().criando = false;
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    c.memPrimeiraDaChamada.set_read_only(ui, false);
    c.lblSemChatDaChamada
        .set_text(ui, aylis::tr("As mensagens enviadas aqui ficam num grupo com quem está na chamada."));
    let Some(conversa_id) = conversa else {
        c.lblErroChatDaChamada
            .set_text(ui, aylis::tr("Não foi possível abrir o chat da chamada."));
        c.lblErroChatDaChamada.set_visible(ui, true);
        ui.set_focus(c.memPrimeiraDaChamada.id);
        return;
    };
    if !aberto(ui, form) {
        // Fechou o painel enquanto criava: a mensagem não vai sem a pessoa ver onde.
        return;
    }
    c.memPrimeiraDaChamada.set_text(ui, "");
    abrir_o_grupo(ui, form, conversa_id, Some(texto));
}

/// Abre o chat do grupo `conversa_id` no painel e, com o `texto`, manda por ele. O grupo que não
/// está na lista da conta espera a lista ser lida de novo.
fn abrir_o_grupo(ui: &mut Ui, form: ComponentId, conversa_id: i64, texto: Option<String>) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let na_lista = nucleo.conversas().atuais().iter().any(|c| c.id == conversa_id);
    if !na_lista {
        if painel(ui).and_then(|p| p.lendo_a_lista) == Some(conversa_id) {
            return;
        }
        ui.extension::<PainelDoChat>().lendo_a_lista = Some(conversa_id);
        let poster = ui.poster();
        let leitura = nucleo.clone();
        nucleo.rt().spawn(async move {
            if let Err(erro) = leitura.conversas().atualizar().await {
                tracing::warn!("a lista não veio com o grupo da chamada: {}", erro.para_registro());
            }
            poster.post_to(form, move |ui| {
                ui.extension::<PainelDoChat>().lendo_a_lista = None;
                if aberto(ui, form) {
                    montar_o_chat(ui, form, conversa_id, texto);
                }
            });
        });
        return;
    }
    montar_o_chat(ui, form, conversa_id, texto);
}

/// O chat do grupo no painel (o mesmo, se já está), e o `texto` vai por ele.
fn montar_o_chat(ui: &mut Ui, form: ComponentId, conversa_id: i64, texto: Option<String>) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    let chat_id = match chat_no_painel(ui) {
        Some((chat_id, id)) if id == conversa_id => chat_id,
        _ => {
            soltar_o_chat(ui);
            let Some(nucleo) = telas::nucleo(ui) else {
                return;
            };
            let chat_id = match chat::montar(ui, &nucleo, conversa_id, c.lytChatDaChamada.id, false) {
                Ok(chat_id) => chat_id,
                Err(erro) => {
                    tracing::warn!(conversa_id, %erro, "o chat da chamada não abriu no painel");
                    c.lblErroChatDaChamada
                        .set_text(ui, aylis::tr("Não foi possível abrir o chat da chamada."));
                    c.lblErroChatDaChamada.set_visible(ui, true);
                    return;
                }
            };
            chat::registrar_embutido(
                ui,
                ChatEmbutido {
                    janela: form,
                    chat: chat_id,
                    conversa_id,
                },
            );
            ui.extension::<PainelDoChat>().chat = Some((chat_id, conversa_id));
            mostrar_o_campo(ui, &c, false);
            tracing::info!(conversa_id, "o chat da chamada abriu no painel");
            chat_id
        }
    };
    if let Some(texto) = texto {
        chat::com_o_vm(ui, chat_id, move |vm| vm.enviar(texto));
    }
    ui.poster().post(move |ui| {
        if let Some((c, _)) = chat::chat_de(ui, chat_id) {
            ui.set_focus(c.memMensagem.id);
        }
    });
}

/// O campo do primeiro envio (`campo`) ou o chat completo no painel.
fn mostrar_o_campo(ui: &mut Ui, c: &FrmChamandoComponents, campo: bool) {
    c.lytSemChatDaChamada.set_visible(ui, campo);
    c.lytChatDaChamada.set_visible(ui, !campo);
}

/// A janela cresce (ou encolhe) `quanto` para a esquerda: ela fica no canto de cima, à direita.
/// Expandida, fica como está. Sem o lugar da janela (os testes sem janela), só a largura do form.
fn crescer(ui: &mut Ui, c: &FrmChamandoComponents, quanto: f64) {
    let form = c.form.id;
    if ui.is_maximized(form) {
        return;
    }
    // `quanto` é ±LARGURA_DO_PAINEL: cabe no i32.
    #[allow(clippy::cast_possible_truncation, reason = "a largura do painel, 340")]
    let delta = quanto.round() as i32;
    let lugar = ui.window_placement(form).filter(|p| p.width > 0 && p.height > 0);
    let largura = c.form.width(ui);
    c.form.set_width(ui, (largura + quanto).max(0.0));
    // Com a janela de verdade, ela anda para a esquerda o que cresceu.
    if let Some(mut lugar) = lugar {
        lugar.x -= delta;
        lugar.width = u32::try_from(i64::from(lugar.width) + i64::from(delta)).unwrap_or(lugar.width);
        ui.set_window_placement(form, lugar);
    }
}

/// Solta o chat montado no painel, se houver (o painel continua como está).
fn soltar_o_chat(ui: &mut Ui) {
    if let Some((chat_id, _)) = ui.extension::<PainelDoChat>().chat.take() {
        chat::soltar_o_embutido(ui, chat_id);
    }
}

/// O fim da chamada: o chat sai e o painel esquece a janela (que fecha logo depois).
fn limpar(ui: &mut Ui) {
    soltar_o_chat(ui);
    *ui.extension::<PainelDoChat>() = PainelDoChat::default();
}

/// O grupo do chat sumiu da lista (saí dele): o painel volta ao campo, sem o chat.
pub fn chat_sumiu(ui: &mut Ui, embutido: ChatEmbutido) {
    if chat_no_painel(ui).map(|(chat_id, _)| chat_id) != Some(embutido.chat) {
        return;
    }
    soltar_o_chat(ui);
    if let Some(c) = FrmChamando::components_of(ui, embutido.janela) {
        mostrar_o_campo(ui, &c, true);
    }
}

/// A janela da chamada ganhou (`ativa`) ou perdeu o foco: com o chat no painel, ele vê o que está
/// à mostra (3.10) e a conversa dele é a da presença enquanto a janela está no foco.
pub fn ativou(ui: &mut Ui, form: ComponentId, ativa: bool) {
    telas::definir_janela_ativa(ui, form, ativa);
    let Some((chat_id, conversa_id)) = chat_no_painel(ui) else {
        return;
    };
    if ativa {
        chat::agendar_a_olhada(ui, chat_id);
    }
    if let Some(nucleo) = telas::nucleo(ui) {
        let conversa = if ativa {
            Some(conversa_id)
        } else {
            telas::janela_conversa::ligacao::conversa_da_presenca(ui)
        };
        nucleo.definir_conversa_aberta(conversa);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_pilula_do_chat_so_aparece_e_aperta_na_ativa() {
        for fase in [FaseChamada::Chamando, FaseChamada::Conectando, FaseChamada::Inativo] {
            let p = pilula_do_chat(fase, false);
            assert!(!p.visivel && !p.ativa, "{fase:?}");
        }
        let p = pilula_do_chat(FaseChamada::Ativa, false);
        assert!(p.visivel && p.ativa && !p.azul);
        assert_eq!(p.nome, "Abrir o chat da chamada");
    }

    #[test]
    fn a_pilula_fica_azul_com_o_painel_aberto() {
        let p = pilula_do_chat(FaseChamada::Ativa, true);
        assert!(p.azul && p.ativa);
        assert_eq!(p.nome, "Fechar o chat da chamada");
        // Encerrando, o painel aberto continua com a pílula à mostra, sem apertar.
        let p = pilula_do_chat(FaseChamada::Encerrando, true);
        assert!(p.visivel && !p.ativa);
    }
}

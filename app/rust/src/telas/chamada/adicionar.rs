//! A janela "Adicionar à chamada" (TODO 6.19, FC-718, CHA-14; W `CallWindow.vue`, o modal
//! "Adicionar à chamada", e o `contatosNaoNaChamada` do `stores/call.ts`), no form
//! `forms/chamada/adicionar.json`:
//!
//! - abre pela pílula "Adicionar usuário" da janela da chamada, só com a chamada ativa (como o
//!   web), por cima dela (modal), com o foco no filtro;
//! - a lista: os contatos que não estão na chamada (em nenhum status: quem recusou volta pelo
//!   "Chamar de novo" da grade, 6.28), sem mim e sem os bots (não atendem), pelo nome; ninguém
//!   marcado no começo. Sem nenhum, "Nenhum contato disponível para adicionar.";
//! - o "Adicionar" só com alguém marcado: fecha e manda um `PUT /chamada/usuario` por pessoa, em
//!   sequência (o `adicionar` do gerenciador, que relê os dados depois e avisa a recusa do
//!   servidor). Quem foi adicionado aparece na grade com o "Chamando..." (6.28);
//! - o ×, o "Cancelar", o Esc e o fechar da janela saem sem adicionar.
//!
//! A marcação e o filtro são os da [`QuemPrecisaConfirmar`] do `conversa-modelo` (a mesma janela
//! de escolher pessoas), com os contatos no lugar dos membros.

use std::collections::BTreeSet;

use aylis::prelude::*;
use conversa_chamada::FaseChamada;
use conversa_modelo::chamada::Chamada;
use conversa_modelo::confirmacao::QuemPrecisaConfirmar;
use conversa_modelo::conversa::{Contato, MembroConversa, ordenar_membros};

use crate::generated::{CheckBox, FrmAdicionarAChamada, FrmAdicionarAChamadaComponents, Label, Panel};

/// O que a janela aberta guarda (no `Data` do form): a escolha e se o "Adicionar" foi o que
/// fechou.
#[derive(Debug, Default)]
pub struct Escolha {
    pub(crate) quem: QuemPrecisaConfirmar,
    pub(crate) confirmada: bool,
}

/// A janela aberta agora, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<ComponentId>);

/// A janela aberta (para os testes e para não abrir duas).
pub fn aberta(ui: &Ui) -> Option<FrmAdicionarAChamadaComponents> {
    let form = ui.extension_ref::<JanelaAberta>()?.0?;
    FrmAdicionarAChamada::components_of(ui, form)
}

/// Fecha a janela aberta sem adicionar (a chamada acabou).
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberta(ui) {
        ui.set_modal_result(c.form.id, ModalResult::Cancel);
    }
}

/// Os contatos que podem ser adicionados (o `contatosNaoNaChamada` do web): sem quem já está nos
/// dados da chamada (em qualquer status), sem mim e sem os bots, pelo nome. Como membros, para a
/// marcação da [`QuemPrecisaConfirmar`] (o `vinculo_id` não vale aqui: fica 0).
pub fn contatos_fora_da_chamada(contatos: &[Contato], dados: Option<&Chamada>, eu: Option<i64>) -> Vec<MembroConversa> {
    let na_chamada: BTreeSet<i64> = dados
        .map(|d| d.participantes.iter().map(|p| p.usuario_id).collect())
        .unwrap_or_default();
    let mut vistos = BTreeSet::new();
    let mut fora: Vec<MembroConversa> = contatos
        .iter()
        .filter(|c| !c.bot && Some(c.id) != eu && !na_chamada.contains(&c.id) && vistos.insert(c.id))
        .map(|c| MembroConversa {
            vinculo_id: 0,
            usuario_id: c.id,
            nome: c.nome.clone(),
            avatar_url: c.avatar_url.clone(),
        })
        .collect();
    ordenar_membros(&mut fora);
    fora
}

/// Os marcados, na ordem da lista (um `PUT` por pessoa, nessa ordem).
pub fn escolhidos(quem: &QuemPrecisaConfirmar) -> Vec<i64> {
    quem.membros()
        .iter()
        .map(|m| m.usuario_id)
        .filter(|&id| quem.marcado(id))
        .collect()
}

/// A pílula "Adicionar usuário": abre a janela com os contatos fora da chamada (só na ativa). O
/// que já estava aberto fica.
pub fn abrir(ui: &mut Ui) {
    if aberta(ui).is_some() {
        return;
    }
    let Some(g) = super::gerenciador(ui) else {
        return;
    };
    let estado = g.atual();
    if estado.fase != FaseChamada::Ativa {
        return;
    }
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let eu = *nucleo.usuario().borrow();
    let contatos = nucleo.contatos().map(|c| c.outros()).unwrap_or_default();
    let fora = contatos_fora_da_chamada(&contatos, estado.dados.as_ref(), eu);
    if let Err(erro) = abrir_com(ui, fora, move |ui, usuarios| {
        if let Some(g) = super::gerenciador(ui) {
            tracing::info!(quantos = usuarios.len(), "adicionando à chamada");
            g.adicionar(usuarios);
        }
    }) {
        tracing::warn!(%erro, "a janela \"Adicionar à chamada\" não abriu");
    }
}

/// Abre a janela com os `contatos` (nenhum marcado); `ao_adicionar` recebe os marcados quando o
/// "Adicionar" fecha a janela.
pub fn abrir_com(
    ui: &mut Ui,
    contatos: Vec<MembroConversa>,
    ao_adicionar: impl FnOnce(&mut Ui, Vec<i64>) + 'static,
) -> Result<ComponentId, aylis::Error> {
    if let Some(c) = aberta(ui) {
        return Ok(c.form.id);
    }
    let form = ui.create_form_instance("frmAdicionarAChamada")?;
    let Some(c) = FrmAdicionarAChamada::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A janela \"Adicionar à chamada\" não abriu.").into());
    };
    let escolha = Escolha {
        quem: QuemPrecisaConfirmar::new(contatos, Some(&[])),
        confirmada: false,
    };
    ui.with_form::<FrmAdicionarAChamada>(form, move |frm, _| frm.data.escolha = escolha);
    mostrar(ui, form);
    ui.show_modal(form, move |ui, _| {
        ui.extension::<JanelaAberta>().0 = None;
        let escolha = ui
            .form_instance_mut::<FrmAdicionarAChamada>(form)
            .map(|frm| std::mem::take(&mut frm.data.escolha));
        ui.free(form);
        if let Some(escolha) = escolha.filter(|e| e.confirmada && e.quem.pode_confirmar()) {
            ao_adicionar(ui, escolhidos(&escolha.quem));
        }
    })?;
    ui.extension::<JanelaAberta>().0 = Some(form);
    ui.set_focus(c.edtFiltroAdicionar.id);
    Ok(form)
}

/// Lê a escolha da janela `form` (`None`: a janela já foi, ou está com um handler).
fn com_a_escolha<R: 'static>(ui: &mut Ui, form: ComponentId, f: impl FnOnce(&mut Escolha) -> R + 'static) -> Option<R> {
    let saida = std::rc::Rc::new(std::cell::RefCell::new(None));
    let guarda = std::rc::Rc::clone(&saida);
    ui.with_form::<FrmAdicionarAChamada>(form, move |frm, _| {
        *guarda.borrow_mut() = Some(f(&mut frm.data.escolha));
    });
    saida.borrow_mut().take()
}

/// Marca ou desmarca o contato `usuario_id`.
fn alternar(ui: &mut Ui, form: ComponentId, usuario_id: i64) {
    if com_a_escolha(ui, form, move |e| e.quem.alternar(usuario_id)).is_some() {
        mostrar(ui, form);
    }
}

/// O que a janela mostra com a escolha de agora. Fora dos handlers do form (lá dentro, o
/// [`com_a_escolha`] não acha a instância): o form chama [`mostrar_com`] com a escolha na mão.
pub(crate) fn mostrar(ui: &mut Ui, form: ComponentId) {
    let Some(escolha) = com_a_escolha(ui, form, |e| e.quem.clone()) else {
        return;
    };
    if let Some(c) = FrmAdicionarAChamada::components_of(ui, form) {
        mostrar_com(ui, &c, &escolha);
    }
}

/// O aviso no lugar da lista: sem contatos, "Nenhum contato disponível para adicionar."; com o
/// filtro sem ninguém, "Ninguém com “…”".
pub fn aviso_da_lista(quem: &QuemPrecisaConfirmar) -> Option<String> {
    if quem.membros().is_empty() {
        Some(aylis::tr("Nenhum contato disponível para adicionar."))
    } else if quem.visiveis().is_empty() {
        Some(aylis::tr_with("Ninguém com “{0}”", &[&quem.filtro()]))
    } else {
        None
    }
}

/// O [`mostrar`] com a escolha `quem` (de dentro de um handler do form).
pub(crate) fn mostrar_com(ui: &mut Ui, c: &FrmAdicionarAChamadaComponents, quem: &QuemPrecisaConfirmar) {
    let visiveis = quem.visiveis().len();
    let aviso = aviso_da_lista(quem);
    c.lblAvisoAdicionar.set_visible(ui, aviso.is_some());
    if let Some(aviso) = aviso {
        c.lblAvisoAdicionar.set_text(ui, aviso);
    }
    c.edtFiltroAdicionar.set_visible(ui, !quem.membros().is_empty());
    c.lstAdicionar.set_visible(ui, visiveis > 0);
    c.lstAdicionar
        .set_item_count(ui, i64::try_from(visiveis).unwrap_or(i64::MAX));
    c.btnConfirmarAdicionar.set_enabled(ui, quem.pode_confirmar());
    // As linhas à vista são preenchidas de novo depois do handler (a marca e o filtro mudam as
    // linhas sem mudar a quantidade).
    let lista = c.lstAdicionar.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            aylis::controls::VirtualList::refresh(ui, lista);
        }
    });
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDaLinha {
    contato: Panel,
    caixa: CheckBox,
    inicial: Label,
    nome: Label,
}

impl ComponentesDaLinha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            contato: Panel {
                id: achar("pnlContatoAdicionar")?,
            },
            caixa: CheckBox {
                id: achar("chkContatoAdicionar")?,
            },
            inicial: Label {
                id: achar("lblInicialAdicionar")?,
            },
            nome: Label {
                id: achar("lblNomeAdicionar")?,
            },
        })
    }
}

/// Preenche a linha `linha` com o `contato` (o `on_bind`): a caixa, a inicial e o nome. O clique e
/// o Espaço são ligados a cada preenchimento (a cópia não leva as closures do modelo).
pub(crate) fn preencher(ui: &mut Ui, form: ComponentId, linha: ComponentId, contato: &MembroConversa, marcado: bool) {
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha do \"Adicionar à chamada\" não tem os componentes do modelo");
        return;
    };
    l.nome.set_text(ui, contato.nome.as_str());
    l.inicial
        .set_text(ui, crate::telas::chat::quem_precisa_confirmar::inicial(&contato.nome));
    l.caixa.set_checked(ui, marcado);
    let id = contato.usuario_id;
    ui.on(l.contato.id, "on_click", move |ui, _, _| alternar(ui, form, id));
    ui.on(l.contato.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Space
            && !tecla.repeat
        {
            alternar(ui, form, id);
            ui.reply("handled", true);
        }
    });
    ui.invalidate();
}

#[cfg(test)]
mod testes {
    use conversa_modelo::chamada::{ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada};

    use super::*;

    fn contato(id: i64, nome: &str, bot: bool) -> Contato {
        Contato {
            id,
            nome: nome.into(),
            login: String::new(),
            email: None,
            telefone: None,
            avatar_url: None,
            bot,
            criado_em: None,
        }
    }

    fn dados(ids: &[(i64, StatusParticipante)]) -> Chamada {
        Chamada {
            id: 20,
            tipo: TipoChamada::Audio,
            status: StatusChamada::EmAndamento,
            criado_em: None,
            criado_por: Some(7),
            iniciada: None,
            finalizada: None,
            conversa_chat_id: None,
            participantes: ids
                .iter()
                .map(|&(usuario_id, status)| ParticipanteChamada {
                    usuario_id,
                    nome: String::new(),
                    status,
                    entrou_em: None,
                    saiu_em: None,
                    recusou_em: None,
                })
                .collect(),
        }
    }

    #[test]
    fn so_os_contatos_fora_da_chamada_sem_mim_e_sem_os_bots_pelo_nome() {
        let contatos = [
            contato(7, "Eu", false),
            contato(8, "Bruno", false),
            contato(9, "Carla", false),
            contato(10, "Assistente", true),
            contato(11, "Ana", false),
            contato(12, "Duda", false),
            contato(11, "Ana", false),
        ];
        let dados = dados(&[
            (7, StatusParticipante::Entrou),
            (8, StatusParticipante::Entrou),
            // Quem recusou continua nos dados: volta pelo "Chamar de novo" da grade.
            (12, StatusParticipante::Recusou),
        ]);

        let fora = contatos_fora_da_chamada(&contatos, Some(&dados), Some(7));

        let nomes: Vec<&str> = fora.iter().map(|m| m.nome.as_str()).collect();
        assert_eq!(nomes, ["Ana", "Carla"]);
        assert_eq!(
            contatos_fora_da_chamada(&contatos, None, Some(7)).len(),
            4,
            "sem os dados, todos menos eu e o bot"
        );
    }

    #[test]
    fn ninguem_vem_marcado_e_o_adicionar_so_com_alguem() {
        let contatos = [
            contato(8, "Bruno", false),
            contato(9, "Carla", false),
            contato(11, "Ana", false),
        ];
        let mut quem = QuemPrecisaConfirmar::new(contatos_fora_da_chamada(&contatos, None, Some(7)), Some(&[]));
        assert!(!quem.pode_confirmar());
        assert!(escolhidos(&quem).is_empty());

        quem.alternar(9);
        quem.alternar(11);
        assert!(quem.pode_confirmar());
        // Na ordem da lista (pelo nome), não na dos cliques.
        assert_eq!(escolhidos(&quem), [11, 9]);
        // Todos marcados também vão um por um (a `escolha()` daria `None`).
        quem.alternar(8);
        assert_eq!(escolhidos(&quem), [11, 8, 9]);
    }

    #[test]
    fn o_aviso_sem_contatos_e_com_o_filtro_sem_ninguem() {
        let vazio = QuemPrecisaConfirmar::new(Vec::new(), Some(&[]));
        assert_eq!(
            aviso_da_lista(&vazio).as_deref(),
            Some("Nenhum contato disponível para adicionar.")
        );
        let contatos = [contato(8, "Bruno", false)];
        let mut quem = QuemPrecisaConfirmar::new(contatos_fora_da_chamada(&contatos, None, None), Some(&[]));
        assert_eq!(aviso_da_lista(&quem), None);
        quem.filtrar("zé");
        assert_eq!(aviso_da_lista(&quem).as_deref(), Some("Ninguém com “zé”"));
    }
}

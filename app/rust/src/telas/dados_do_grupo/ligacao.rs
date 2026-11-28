//! O painel "Dados do grupo" no form (`forms/dados_do_grupo/dados_do_grupo.json`): embutir o
//! `frmDadosDoGrupo` à direita da conversa (o `lytConversa` da janela principal), um de cada vez, e
//! mostrar nele o estado do [`super::DadosDoGrupoViewModel`]. Os handlers ficam no
//! `src/forms/dados_do_grupo.rs`.
//!
//! As duas listas (os participantes e o "Adicionar pessoas") são como as outras do app: as linhas
//! são cópias do modelo desenhado dentro da `VirtualList`, e os componentes de uma linha são
//! achados pelo nome dentro dela. A linha do contato recebe o foco pelo Tab; o clique, o Enter e o
//! Espaço nela põem a pessoa no grupo.

use std::sync::Arc;

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_dados::{LADO_DO_AVATAR, Nucleo};

use super::{
    BotaoRemover, CandidatoNaTela, CargaDosMembros, DadosDoGrupoViewModel, EstadoDoPainel, EventoDoPainel, GrupoNaTela,
    MembroNaTela, MensagemDoPainel, SemCandidatos,
};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::componentes::estado::PainelDeEstado;
use crate::componentes::{avatar, seletor_de_emojis};
use crate::generated::{Button, FrmDadosDoGrupo, FrmDadosDoGrupoComponents, FrmPrincipal, Label, Panel};
use crate::telas::Ponte;
use crate::telas::chat::midia::OrigemDoAnexo;
use crate::telas::chat::miniaturas;

/// O avatar do grupo, no alto do painel.
const AVATAR_DO_GRUPO: &str = "avtGrupo";
/// O avatar no modelo da linha do participante (e nas cópias).
const AVATAR_DO_PARTICIPANTE: &str = "avtParticipante";
/// O avatar no modelo da linha do contato do "Adicionar pessoas".
const AVATAR_DO_CANDIDATO: &str = "avtCandidato";

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: DadosDoGrupoViewModel,
    _ponte: Ponte,
}

/// O painel aberto e o grupo dele (no `Ui`, como o diálogo aberto dos `dialogos`).
#[derive(Default)]
struct PainelAberto(Option<(ComponentId, i64)>);

/// O painel aberto agora, se houver: o form e o grupo dele.
pub fn aberto(ui: &Ui) -> Option<(FrmDadosDoGrupoComponents, i64)> {
    let (form, conversa_id) = ui.extension_ref::<PainelAberto>().and_then(|p| p.0)?;
    let c = FrmDadosDoGrupo::components_of(ui, form)?;
    Some((c, conversa_id))
}

/// Abre o painel do grupo `conversa_id` à direita da conversa. O do mesmo grupo já aberto fica
/// (só recebe o foco); o de outro grupo dá lugar a este. Devolve o form do painel.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<ComponentId, aylis::Error> {
    if let Some((c, id)) = aberto(ui) {
        if id == conversa_id {
            ui.set_focus(c.edtNome.id);
            return Ok(c.form.id);
        }
        fechar(ui);
    }
    // Um painel à direita de cada vez: o das pastas dá lugar ao do grupo.
    crate::telas::pastas::ligacao::fechar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("O painel do grupo não abriu.").into());
    };
    let c = FrmDadosDoGrupo::create_in(ui, principal.lytConversa.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Right);
    // O avatar novo começa sem foto: a do painel de antes não vale para ele.
    ui.extension::<FotoNoAvatar>().0 = None;
    if let Err(erro) = por_os_avatares(ui, &c) {
        ui.free(c.form.id);
        return Err(erro);
    }
    let estado_dos_membros = match PainelDeEstado::embutir(ui, c.pnlEstadoMembros.id) {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    let vm = DadosDoGrupoViewModel::new(nucleo.clone(), conversa_id);
    c.edtNome.set_text(ui, vm.formulario().nome);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| {
        mostrar(ui, c, estado_dos_membros, estado);
    });
    ponte.eventos(vm.eventos(), move |ui, evento| ao_evento(ui, c, evento));
    ui.with_form::<FrmDadosDoGrupo>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    ui.extension::<PainelAberto>().0 = Some((form, conversa_id));
    ui.extension::<FocoNoEmoji>().0 = false;
    ui.set_focus(c.edtNome.id);
    Ok(form)
}

/// Fecha o painel aberto (o X, a saída do grupo, o grupo que sumiu, o fim da sessão). Fora de um
/// handler do próprio painel: o X fecha pelo [`Poster`](aylis::core::Poster), depois do clique.
pub fn fechar(ui: &mut Ui) {
    if let Some((form, _)) = ui.extension::<PainelAberto>().0.take()
        && ui.contains(form)
    {
        ui.free(form);
    }
}

/// O avatar do app nos três lugares dele: o do grupo e os dos modelos das linhas, antes de as
/// listas fazerem as cópias.
fn por_os_avatares(ui: &mut Ui, c: &FrmDadosDoGrupoComponents) -> Result<(), aylis::Error> {
    for (lugar, nome) in [
        (c.lytAvatarDoGrupo.id, AVATAR_DO_GRUPO),
        (c.lytAvatarParticipante.id, AVATAR_DO_PARTICIPANTE),
        (c.lytAvatarCandidato.id, AVATAR_DO_CANDIDATO),
    ] {
        let id = ui.create(avatar::CLASSE, Some(lugar))?;
        ui.set_name(id, nome)?;
        if let Some(base) = ui.control_mut(id) {
            base.set_align(Align::Client);
            base.set_hit_test(false);
        }
    }
    Ok(())
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela).
fn mostrar(ui: &mut Ui, c: FrmDadosDoGrupoComponents, estado_dos_membros: PainelDeEstado, estado: EstadoDoPainel) {
    if let Some(grupo) = &estado.grupo
        && let Some(id) = ui.find_in(c.lytAvatarDoGrupo.id, AVATAR_DO_GRUPO)
        && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
    {
        a.display_name = grupo.titulo.clone();
        a.emoji = grupo.emoji.clone().unwrap_or_default();
    }
    if let Some(grupo) = &estado.grupo {
        mostrar_a_foto(ui, &c, grupo);
    }
    mostrar_o_avatar(ui, &c, &estado);
    c.edtNome.set_enabled(ui, !estado.renomeando);
    c.btnRenomear.set_enabled(ui, estado.pode_renomear);
    c.btnRenomear.set_text(ui, texto_do_renomear(&estado));
    c.lblParticipantes
        .set_text(ui, texto_de_participantes(estado.membros.len()));
    c.btnSairDoGrupo.set_enabled(ui, estado.pode_sair && !estado.saindo);
    c.btnSairDoGrupo.set_text(ui, texto_do_sair(&estado));
    mostrar_a_mensagem(ui, &c, estado.mensagem.as_ref());
    mostrar_os_participantes(ui, &c, estado_dos_membros, &estado);
    mostrar_o_adicionar(ui, &c, &estado);
    ui.invalidate();
}

/// De onde vem a foto que o avatar do grupo mostra (o painel é um só por vez, e o [`abrir`]
/// começa sem nenhuma): a foto troca só quando a origem muda, para a imagem não ser lida de novo
/// a cada estado.
#[derive(Default)]
struct FotoNoAvatar(Option<OrigemDaFoto>);

#[derive(Clone)]
enum OrigemDaFoto {
    /// A que eu pus agora (o JPEG que subiu), já na tela.
    Posta(Arc<[u8]>),
    /// A do `avatar_url`, pelo identificador validado: pedida aos downloads e, quando chega, no
    /// avatar ([`baixar_a_foto`]).
    Baixada(String),
}

impl OrigemDaFoto {
    fn mesma(&self, outra: &OrigemDaFoto) -> bool {
        match (self, outra) {
            (OrigemDaFoto::Posta(a), OrigemDaFoto::Posta(b)) => Arc::ptr_eq(a, b),
            (OrigemDaFoto::Baixada(a), OrigemDaFoto::Baixada(b)) => a == b,
            _ => false,
        }
    }
}

/// A foto no avatar do alto: a que eu pus (2.23), senão a imagem do grupo baixada (4.7); sem
/// nenhuma, a inicial ou o emoji.
fn mostrar_a_foto(ui: &mut Ui, c: &FrmDadosDoGrupoComponents, grupo: &GrupoNaTela) {
    let origem = match (&grupo.foto, &grupo.imagem) {
        (Some(jpeg), _) => Some(OrigemDaFoto::Posta(Arc::clone(jpeg))),
        (None, Some(identificador)) => Some(OrigemDaFoto::Baixada(identificador.clone())),
        (None, None) => None,
    };
    let guardada = &mut ui.extension::<FotoNoAvatar>().0;
    let mesma = match (&*guardada, &origem) {
        (None, None) => true,
        (Some(antes), Some(agora)) => antes.mesma(agora),
        _ => false,
    };
    if mesma {
        return;
    }
    guardada.clone_from(&origem);
    match origem {
        Some(OrigemDaFoto::Posta(jpeg)) => por_a_foto(ui, c, Some(Image::encoded(jpeg.to_vec()))),
        Some(OrigemDaFoto::Baixada(identificador)) => {
            // Até ela chegar, a inicial: a foto de antes era de outra imagem.
            por_a_foto(ui, c, None);
            baixar_a_foto(ui, identificador);
        }
        None => por_a_foto(ui, c, None),
    }
}

/// Baixa a imagem `identificador` do grupo (os downloads e o cache da 4.5, com a miniatura da
/// 4.7, fora da tela) e a põe no avatar do painel aberto, se ela ainda é a dele. A que não baixa
/// ou não abre deixa a inicial.
fn baixar_a_foto(ui: &mut Ui, identificador: String) {
    let origem = OrigemDoAnexo::Servidor(identificador.clone());
    miniaturas::carregar(ui, origem, LADO_DO_AVATAR, move |ui, pronta| {
        let ainda = matches!(
            &ui.extension::<FotoNoAvatar>().0,
            Some(OrigemDaFoto::Baixada(agora)) if *agora == identificador
        );
        if let Some(pronta) = pronta
            && ainda
            && let Some((c, _)) = aberto(ui)
        {
            por_a_foto(ui, &c, Some(Image::encoded(pronta.bytes)));
        }
    });
}

/// Troca a foto do avatar do alto do painel.
fn por_a_foto(ui: &mut Ui, c: &FrmDadosDoGrupoComponents, foto: Option<Image>) {
    if let Some(id) = ui.find_in(c.lytAvatarDoGrupo.id, AVATAR_DO_GRUPO)
        && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
    {
        a.set_foto(foto);
    }
    ui.invalidate();
}

/// O "Imagem" e o "Emoji" (travados salvando), o "Remover" (com a imagem ou o emoji), o
/// "Salvando..." e o seletor, que recebe o
/// foco ao abrir (as letras vão para a busca dele) e o devolve ao "Emoji" ao fechar. Escolher
/// fecha o seletor e trava o "Emoji" até a resposta (o travado não recebe o foco): o foco volta a
/// ele quando ele destravar, se ninguém o tiver pegado antes.
fn mostrar_o_avatar(ui: &mut Ui, c: &FrmDadosDoGrupoComponents, estado: &EstadoDoPainel) {
    let tem_avatar = estado.grupo.as_ref().is_some_and(|g| g.tem_avatar);
    c.btnImagem.set_enabled(ui, !estado.alterando_avatar);
    c.btnEmoji.set_enabled(ui, !estado.alterando_avatar);
    c.btnRemoverAvatar.set_visible(ui, tem_avatar);
    c.btnRemoverAvatar.set_enabled(ui, !estado.alterando_avatar);
    c.lblSalvandoAvatar.set_visible(ui, estado.alterando_avatar);
    // O painel fica embutido na janela: o foco é o da janela (a raiz).
    let janela = ui.root_of(c.form.id);
    let abriu = estado.escolhendo_emoji && !c.pkrEmoji.visible(ui);
    let fechou_com_o_foco =
        !estado.escolhendo_emoji && c.pkrEmoji.visible(ui) && ui.focused(janela) == Some(c.pkrEmoji.id);
    c.pkrEmoji.set_visible(ui, estado.escolhendo_emoji);
    if abriu {
        ui.extension::<FocoNoEmoji>().0 = false;
        // Os "Recentes" de todos os seletores (7.28).
        seletor_de_emojis::preparar(ui, c.pkrEmoji);
        ui.set_focus(c.pkrEmoji.id);
        return;
    }
    let pendente = {
        let foco = ui.extension::<FocoNoEmoji>();
        foco.0 |= fechou_com_o_foco;
        foco.0
    };
    if pendente && !estado.alterando_avatar {
        ui.extension::<FocoNoEmoji>().0 = false;
        // Ninguém pegou o foco: ou ele sumiu, ou ficou no seletor, já escondido.
        if ui.focused(janela).is_none_or(|foco| foco == c.pkrEmoji.id) {
            ui.set_focus(c.btnEmoji.id);
        }
    }
}

/// O seletor de emoji fechou com o foco nele, para o foco voltar ao "Emoji" quando ele destravar
/// (no `Ui`, como o [`PainelAberto`]: um painel por vez; o `abrir` zera).
#[derive(Default)]
struct FocoNoEmoji(bool);

fn mostrar_a_mensagem(ui: &mut Ui, c: &FrmDadosDoGrupoComponents, mensagem: Option<&MensagemDoPainel>) {
    let (sucesso, erro) = match mensagem {
        Some(MensagemDoPainel::Renomeado) => (Some(aylis::tr("Grupo renomeado com sucesso.")), None),
        Some(MensagemDoPainel::Adicionado) => (Some(aylis::tr("Participante adicionado com sucesso.")), None),
        Some(MensagemDoPainel::Removido) => (Some(aylis::tr("Participante removido com sucesso.")), None),
        Some(MensagemDoPainel::Erro(texto)) => (None, Some(texto.clone())),
        None => (None, None),
    };
    c.pnlSucesso.set_visible(ui, sucesso.is_some());
    c.lblSucesso.set_text(ui, sucesso.unwrap_or_default());
    c.pnlErro.set_visible(ui, erro.is_some());
    c.lblErro.set_text(ui, erro.unwrap_or_default());
}

fn mostrar_os_participantes(
    ui: &mut Ui,
    c: &FrmDadosDoGrupoComponents,
    estado_dos_membros: PainelDeEstado,
    estado: &EstadoDoPainel,
) {
    let com_lista = match &estado.carga {
        CargaDosMembros::Carregando => {
            estado_dos_membros.carregando(ui, "");
            false
        }
        CargaDosMembros::Erro(texto) => {
            let form = c.form.id;
            let tentar: crate::componentes::estado::TentarDeNovo = std::rc::Rc::new(move |ui: &mut Ui| {
                ui.with_form::<FrmDadosDoGrupo>(form, |frm, _| {
                    if let Some(tela) = &frm.data.tela {
                        tela.vm.carregar();
                    }
                });
            });
            estado_dos_membros.erro(ui, texto, Some(tentar));
            false
        }
        CargaDosMembros::Pronta(_) if estado.membros.is_empty() => {
            estado_dos_membros.vazio(ui, &aylis::tr("Nenhum membro"), "", "user");
            false
        }
        CargaDosMembros::Pronta(_) => {
            estado_dos_membros.esconder(ui);
            true
        }
    };
    c.pnlEstadoMembros.set_visible(ui, !com_lista);
    c.lstMembros.set_visible(ui, com_lista);
    let quantos = i64::try_from(estado.membros.len()).unwrap_or(i64::MAX);
    let membros = estado.membros.clone();
    ui.with_form::<FrmDadosDoGrupo>(c.form.id, move |frm, _| frm.data.membros = membros);
    c.lstMembros.set_item_count(ui, quantos);
    VirtualList::refresh(ui, c.lstMembros.id);
}

fn mostrar_o_adicionar(ui: &mut Ui, c: &FrmDadosDoGrupoComponents, estado: &EstadoDoPainel) {
    c.pnlAdicionar.set_visible(ui, estado.adicionar_aberto);
    let vazio = estado.sem_candidatos.map(|motivo| match motivo {
        SemCandidatos::NenhumEncontrado => aylis::tr("Nenhum contato encontrado"),
        SemCandidatos::TodosNoGrupo => aylis::tr("Todos os contatos já estão no grupo"),
    });
    c.lblSemCandidatos.set_visible(ui, vazio.is_some());
    c.lblSemCandidatos.set_text(ui, vazio.unwrap_or_default());
    c.lstCandidatos.set_visible(ui, !estado.candidatos.is_empty());
    let quantos = i64::try_from(estado.candidatos.len()).unwrap_or(i64::MAX);
    let candidatos = estado.candidatos.clone();
    let adicionando = estado.adicionando;
    ui.with_form::<FrmDadosDoGrupo>(c.form.id, move |frm, _| {
        frm.data.candidatos = candidatos;
        frm.data.adicionando = adicionando;
    });
    c.lstCandidatos.set_item_count(ui, quantos);
    // O "Adicionando..." muda sem mudar a quantidade: as linhas à vista são preenchidas de novo.
    VirtualList::refresh(ui, c.lstCandidatos.id);
}

/// O que acontece uma vez no painel (a ponte chama, na thread da tela).
fn ao_evento(ui: &mut Ui, c: FrmDadosDoGrupoComponents, evento: EventoDoPainel) {
    match evento {
        EventoDoPainel::Renomeado(nome) => c.edtNome.set_text(ui, nome),
        EventoDoPainel::BuscaLimpa => c.edtBuscaContato.set_text(ui, ""),
        EventoDoPainel::Saiu | EventoDoPainel::Sumiu => {
            if aberto(ui).is_some_and(|(aberto, _)| aberto.form.id == c.form.id) {
                fechar(ui);
            }
        }
    }
}

/// "Renomear", ou "Salvando..." enquanto vai.
pub fn texto_do_renomear(estado: &EstadoDoPainel) -> String {
    if estado.renomeando {
        aylis::tr("Salvando...")
    } else {
        aylis::tr("Renomear")
    }
}

/// "Sair do grupo", ou "Saindo..." enquanto vai.
pub fn texto_do_sair(estado: &EstadoDoPainel) -> String {
    if estado.saindo {
        aylis::tr("Saindo...")
    } else {
        aylis::tr("Sair do grupo")
    }
}

/// "1 participante" ou "N participantes" (o web põe sempre o plural).
pub fn texto_de_participantes(quantos: usize) -> String {
    if quantos == 1 {
        aylis::tr("1 participante")
    } else {
        aylis::tr_with("{0} participantes", &[&quantos.to_string()])
    }
}

/// O "Adicionar pessoas" (do handler do botão): abre ou fecha a lista, com a busca vazia; aberta,
/// o foco vai à busca (web).
pub fn alternar_adicionar(ui: &mut Ui, c: &FrmDadosDoGrupoComponents, vm: &DadosDoGrupoViewModel) {
    let abrir = !c.pnlAdicionar.visible(ui);
    c.edtBuscaContato.set_text(ui, "");
    vm.alternar_adicionar();
    c.pnlAdicionar.set_visible(ui, abrir);
    if abrir {
        ui.set_focus(c.edtBuscaContato.id);
    }
}

/// A confirmação do "Sair do grupo" (o texto do Kotlin), com o botão vermelho e o foco no
/// "Cancelar"; o "Sair do grupo" dela tira o meu vínculo.
pub fn confirmar_a_saida(ui: &mut Ui, form: ComponentId) -> Result<(), aylis::Error> {
    let confirmacao = Confirmacao::new(
        aylis::tr("Sair do grupo"),
        aylis::tr("Você deixa de receber as mensagens deste grupo e só volta se alguém adicionar você de novo."),
    )
    .confirmar_com(aylis::tr("Sair do grupo"))
    .perigosa();
    dialogos::confirmar(ui, confirmacao, move |ui, sim| {
        if sim {
            ui.with_form::<FrmDadosDoGrupo>(form, |frm, _| {
                if let Some(tela) = &frm.data.tela {
                    tela.vm.sair();
                }
            });
        }
    })
    .map(drop)
}

/// A confirmação do "Remover" (S15; o web remove sem perguntar), com o botão vermelho e o foco no
/// "Cancelar"; o "Remover" dela tira o vínculo `vinculo`.
pub fn confirmar_a_remocao(ui: &mut Ui, form: ComponentId, vinculo: i64, nome: &str) -> Result<(), aylis::Error> {
    let confirmacao = Confirmacao::new(
        aylis::tr("Remover participante"),
        aylis::tr_with(
            "{0} deixa de receber as mensagens deste grupo e só volta se alguém adicionar de novo.",
            &[&nome],
        ),
    )
    .confirmar_com(aylis::tr("Remover"))
    .perigosa();
    dialogos::confirmar(ui, confirmacao, move |ui, sim| {
        if sim {
            ui.with_form::<FrmDadosDoGrupo>(form, move |frm, _| {
                if let Some(tela) = &frm.data.tela {
                    tela.vm.remover(vinculo);
                }
            });
        }
    })
    .map(drop)
}

/// Preenche a linha do participante: o nome, com "(você)" no meu, o "nesta conversa" de quem está
/// com o grupo aberto (2.21), o avatar com a bolinha e o "Remover" (S15), só para quem criou o
/// grupo. O clique do "Remover" é ligado a cada preenchimento, como o da linha do contato.
pub(crate) fn preencher_participante(ui: &mut Ui, form: ComponentId, linha: ComponentId, membro: &MembroNaTela) {
    let (Some(lbl), Some(nesta_conversa), Some(avatar_id), Some(btn_remover)) = (
        ui.find_in(linha, "lblParticipante"),
        ui.find_in(linha, "lblNestaConversa"),
        ui.find_in(linha, AVATAR_DO_PARTICIPANTE),
        ui.find_in(linha, "btnRemoverParticipante"),
    ) else {
        tracing::warn!("a linha do participante não tem os componentes do modelo");
        return;
    };
    let nome = if membro.voce {
        aylis::tr_with("{0} (você)", &[&membro.nome])
    } else {
        membro.nome.clone()
    };
    Label { id: lbl }.set_text(ui, nome);
    Label { id: nesta_conversa }.set_visible(ui, membro.nesta_conversa);
    // A inicial (como o web) e a bolinha (2.15). A foto chega na Etapa 4.
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(avatar_id) {
        a.display_name = membro.nome.clone();
        a.emoji = String::new();
        a.presence = crate::telas::conversas::ligacao::presenca_do_avatar(membro.presenca);
    }
    let remover = Button { id: btn_remover };
    remover.set_visible(ui, membro.remover != BotaoRemover::Escondido);
    remover.set_enabled(ui, membro.remover == BotaoRemover::Livre);
    remover.set_text(ui, texto_do_remover(membro.remover));
    let (vinculo, nome) = (membro.vinculo_id, membro.nome.clone());
    ui.on(remover.id, "on_click", move |ui, _, _| {
        if let Err(erro) = confirmar_a_remocao(ui, form, vinculo, &nome) {
            tracing::warn!("a confirmação do Remover não abriu: {erro}");
        }
    });
    ui.invalidate();
}

/// "Remover", ou "Removendo..." na linha que está saindo (web).
pub fn texto_do_remover(botao: BotaoRemover) -> String {
    if botao == BotaoRemover::Removendo {
        aylis::tr("Removendo...")
    } else {
        aylis::tr("Remover")
    }
}

/// Preenche a linha do contato do "Adicionar pessoas". O clique, o Enter e o Espaço são ligados a
/// cada preenchimento: a cópia não leva as closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher_candidato(ui: &mut Ui, form: ComponentId, linha: ComponentId, candidato: &CandidatoNaTela) {
    let (Some(pnl), Some(lbl), Some(adicionando), Some(avatar_id)) = (
        ui.find_in(linha, "pnlCandidato"),
        ui.find_in(linha, "lblCandidato"),
        ui.find_in(linha, "lblAdicionando"),
        ui.find_in(linha, AVATAR_DO_CANDIDATO),
    ) else {
        tracing::warn!("a linha do contato não tem os componentes do modelo");
        return;
    };
    Label { id: lbl }.set_text(ui, candidato.nome.as_str());
    Label { id: adicionando }.set_visible(ui, candidato.adicionando);
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(avatar_id) {
        a.display_name = candidato.nome.clone();
        a.emoji = String::new();
    }
    let id = candidato.id;
    let painel = Panel { id: pnl };
    ui.on(painel.id, "on_click", move |ui, _, _| adicionar(ui, form, id));
    ui.on(painel.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Space | Key::Enter)
            && !tecla.repeat
        {
            adicionar(ui, form, id);
            ui.reply("handled", true);
        }
    });
}

/// Põe o contato `id` no grupo; com alguém entrando, nada (a lista fica travada).
fn adicionar(ui: &mut Ui, form: ComponentId, id: i64) {
    ui.with_form::<FrmDadosDoGrupo>(form, move |frm, _| {
        if frm.data.adicionando {
            return;
        }
        if let Some(tela) = &frm.data.tela {
            tela.vm.adicionar(id);
        }
    });
}

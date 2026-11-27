//! Criar votação (TODO 7.16, FC-517, ENV-22; W `components/EnqueteModal.vue` e o `criarEnquete`
//! de `stores/chat.ts`; K `feature/chat` `NovaVotacao.kt`):
//!
//! - **"+" › "Votação"** só aparece no grupo e com a permissão `votacao` ([`pode_criar`]; W
//!   `AnexoPopup.vue`, o `comVotacao` e o `permitido.votacao`), antes da "Postagem", na ordem do web;
//! - **a janela "Nova votação"** (`frmNovaVotacao`, `forms/chat/nova_votacao.json`): a "Pergunta"
//!   (até 300), as "Opções" (de 2 a 12, até 200 cada; o × tira a opção, com mais de duas, e "+
//!   Adicionar opção" põe outra até 12), "Permitir várias escolhas" e "Definir data final" (com a
//!   data e a hora, amanhã na próxima hora cheia, e o erro do web enquanto não vale);
//! - **"Criar votação"** só com a pergunta, duas opções preenchidas e a data válida, se pedida
//!   ([`pode_criar_enquete`]); vai o `PUT /enquete` ([`conversa_dados::EnquetesRepositorio::criar`],
//!   com as opções preenchidas e sem os espaços das pontas), com "Criando..." no botão. Deu certo, a
//!   janela fecha e as mensagens da conversa vêm de novo (W `carregarMensagens`); o erro do servidor
//!   fica à mostra na janela.

use aylis::prelude::*;
use conversa_modelo::conversa::{Conversa, TipoConversa};
use conversa_modelo::enquete::{
    MAXIMO_OPCOES_ENQUETE, MINIMO_OPCOES_ENQUETE, pode_criar_enquete, sugestao_prazo_enquete, validar_prazo_enquete,
};
use conversa_modelo::permissoes::{PermissoesDeUso, codigo};
use time::{OffsetDateTime, UtcOffset};

use super::enquete::{ler_os_campos, texto_do_erro_do_prazo};
use super::ligacao;
use crate::generated::{Button, Edit, FrmChatComponents, FrmNovaVotacao, FrmNovaVotacaoComponents, Layout};
use crate::telas;

/// A votação pode ser criada na `conversa`: só no grupo (o servidor recusa na direta: "Votação só
/// pode ser criada em grupos.") e com a permissão de uso `votacao` (o 403 do servidor).
pub fn pode_criar(conversa: Option<&Conversa>, permissoes: &PermissoesDeUso) -> bool {
    conversa.is_some_and(|c| c.tipo == TipoConversa::Grupo) && permissoes.pode(codigo::VOTACAO)
}

/// A janela aberta agora, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<ComponentId>);

/// A janela "Nova votação" aberta (para os testes e para não abrir duas).
pub fn janela(ui: &Ui) -> Option<FrmNovaVotacaoComponents> {
    let form = ui.extension_ref::<JanelaAberta>()?.0?;
    FrmNovaVotacao::components_of(ui, form)
}

/// Fecha a janela sem criar (o chat dela fechou).
pub fn fechar(ui: &mut Ui) {
    if let Some(v) = janela(ui) {
        ui.set_modal_result(v.form.id, ModalResult::Cancel);
    }
}

/// As 12 linhas de opção da janela: a linha, o campo e o × de cada uma, na ordem.
pub fn linhas(v: &FrmNovaVotacaoComponents) -> [(Layout, Edit, Button); MAXIMO_OPCOES_ENQUETE] {
    [
        (v.lytOpcao1, v.edtOpcao1, v.btnRemoverOpcao1),
        (v.lytOpcao2, v.edtOpcao2, v.btnRemoverOpcao2),
        (v.lytOpcao3, v.edtOpcao3, v.btnRemoverOpcao3),
        (v.lytOpcao4, v.edtOpcao4, v.btnRemoverOpcao4),
        (v.lytOpcao5, v.edtOpcao5, v.btnRemoverOpcao5),
        (v.lytOpcao6, v.edtOpcao6, v.btnRemoverOpcao6),
        (v.lytOpcao7, v.edtOpcao7, v.btnRemoverOpcao7),
        (v.lytOpcao8, v.edtOpcao8, v.btnRemoverOpcao8),
        (v.lytOpcao9, v.edtOpcao9, v.btnRemoverOpcao9),
        (v.lytOpcao10, v.edtOpcao10, v.btnRemoverOpcao10),
        (v.lytOpcao11, v.edtOpcao11, v.btnRemoverOpcao11),
        (v.lytOpcao12, v.edtOpcao12, v.btnRemoverOpcao12),
    ]
}

/// Quantas opções a janela mostra.
fn quantas(ui: &Ui, v: &FrmNovaVotacaoComponents) -> usize {
    linhas(v).iter().filter(|(linha, _, _)| linha.visible(ui)).count()
}

/// Os textos das opções à mostra, na ordem.
pub fn opcoes(ui: &Ui, v: &FrmNovaVotacaoComponents) -> Vec<String> {
    linhas(v)
        .iter()
        .filter(|(linha, _, _)| linha.visible(ui))
        .map(|(_, campo, _)| campo.text(ui))
        .collect()
}

/// Mostra as primeiras `n` opções (o × só com mais de duas; o "+ Adicionar opção" até 12).
fn mostrar_as_opcoes(ui: &mut Ui, v: &FrmNovaVotacaoComponents, n: usize) {
    let n = n.clamp(MINIMO_OPCOES_ENQUETE, MAXIMO_OPCOES_ENQUETE);
    for (i, (linha, campo, remover)) in linhas(v).into_iter().enumerate() {
        linha.set_visible(ui, i < n);
        remover.set_visible(ui, i < n && n > MINIMO_OPCOES_ENQUETE);
        if i >= n {
            campo.set_text(ui, "");
        }
    }
    v.lytAdicionarOpcao.set_visible(ui, n < MAXIMO_OPCOES_ENQUETE);
}

/// O "+" › "Votação" do chat `c` (W `mostrarEnquete = true`): a janela vazia, com duas opções e a
/// sugestão da data final, e o foco na pergunta. Sem a permissão (mudou com o menu aberto), nada.
pub(crate) fn abrir(ui: &mut Ui, c: &FrmChatComponents, pode: bool, conversa_id: i64) -> Result<(), aylis::Error> {
    if !pode || janela(ui).is_some() {
        return Ok(());
    }
    let form = ui.create_form_instance("frmNovaVotacao")?;
    let Some(v) = FrmNovaVotacao::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A janela da votação não abriu.").into());
    };
    let (chat, campo) = (c.form.id, c.memMensagem.id);
    ui.with_form::<FrmNovaVotacao>(form, move |frm, _| {
        frm.data.chat = Some(chat);
        frm.data.conversa_id = conversa_id;
        frm.data.criando = false;
    });
    mostrar_as_opcoes(ui, &v, MINIMO_OPCOES_ENQUETE);
    let agora = super::virada::agora(ui);
    let sugestao = sugestao_prazo_enquete(agora, conversa_registro::fuso_local(agora));
    v.dtePrazoVotacao.set_date(
        ui,
        aylis::prelude::Date::parse_iso(&format!(
            "{:04}-{:02}-{:02}",
            sugestao.year(),
            u8::from(sugestao.month()),
            sugestao.day()
        )),
    );
    v.tmePrazoVotacao.set_time(
        ui,
        aylis::prelude::Time::parse_iso(&format!("{:02}:{:02}", sugestao.hour(), sugestao.minute())),
    );
    conferir(ui, &v);
    ui.show_modal(form, move |ui, resultado| {
        ui.extension::<JanelaAberta>().0 = None;
        ui.free(form);
        if matches!(resultado, ModalResult::Ok) {
            // A votação nova chega com as mensagens relidas (W `carregarMensagens`), além do WS 2.
            ligacao::com_o_vm(ui, chat, super::ChatViewModel::recarregar);
        }
        if ui.contains(campo) {
            ui.set_focus(campo);
        }
    })?;
    ui.extension::<JanelaAberta>().0 = Some(form);
    ui.set_focus(v.edtPergunta.id);
    Ok(())
}

/// O que a janela pede agora: a pergunta, as opções, várias escolhas e a data final (se pedida).
struct Pedido {
    pergunta: String,
    opcoes: Vec<String>,
    multipla: bool,
    encerra_em: Option<OffsetDateTime>,
}

/// Confere a janela `v` com o relógio de agora (W `erroDoPrazo` e `valida`): a data final e o erro
/// dela só com "Definir data final"; o "Criar votação" desligado enquanto não vale (e enquanto
/// cria). Devolve o pedido, quando vale.
fn conferir_o_pedido(ui: &mut Ui, v: &FrmNovaVotacaoComponents) -> Option<Pedido> {
    let com_prazo = v.chkComPrazo.checked(ui);
    v.lytPrazoVotacao.set_visible(ui, com_prazo);
    let agora = super::virada::agora(ui);
    let fuso: UtcOffset = conversa_registro::fuso_local(agora);
    let quando = ler_os_campos(v.dtePrazoVotacao.date(ui), v.tmePrazoVotacao.time(ui));
    let erro = if com_prazo {
        validar_prazo_enquete(quando, agora, fuso)
    } else {
        None
    };
    let texto = erro.map(texto_do_erro_do_prazo).unwrap_or_default();
    v.lblErroPrazoVotacao.set_visible(ui, !texto.is_empty());
    v.lblErroPrazoVotacao.set_text(ui, texto);
    let pergunta = v.edtPergunta.text(ui);
    let opcoes = opcoes(ui, v);
    let valida = pode_criar_enquete(&pergunta, &opcoes, erro);
    let criando = ui
        .form_instance_mut::<FrmNovaVotacao>(v.form.id)
        .is_some_and(|frm| frm.data.criando);
    v.btnCriarVotacao.set_enabled(ui, valida && !criando);
    valida.then(|| Pedido {
        pergunta,
        opcoes,
        multipla: v.chkMultipla.checked(ui),
        encerra_em: quando
            .filter(|_| com_prazo)
            .map(|q| q.assume_offset(fuso).to_offset(UtcOffset::UTC)),
    })
}

/// Confere a janela `v` (a cada mudança dos campos).
pub(crate) fn conferir(ui: &mut Ui, v: &FrmNovaVotacaoComponents) {
    let _ = conferir_o_pedido(ui, v);
}

/// "+ Adicionar opção" (W `opcoes.push('')`): a próxima linha, com o foco nela.
pub(crate) fn adicionar(ui: &mut Ui, v: &FrmNovaVotacaoComponents) {
    let n = quantas(ui, v);
    if n >= MAXIMO_OPCOES_ENQUETE {
        return;
    }
    mostrar_as_opcoes(ui, v, n + 1);
    if let Some((_, campo, _)) = linhas(v).get(n) {
        ui.set_focus(campo.id);
    }
    conferir(ui, v);
}

/// O × da opção do botão `botao` (W `opcoes.splice(indice, 1)`): as de baixo sobem, e a última linha
/// sai. Com duas, nada (o × nem aparece).
pub(crate) fn remover(ui: &mut Ui, v: &FrmNovaVotacaoComponents, botao: ComponentId) {
    let n = quantas(ui, v);
    let linhas = linhas(v);
    let Some(indice) = linhas.iter().position(|(_, _, remover)| remover.id == botao) else {
        return;
    };
    if n <= MINIMO_OPCOES_ENQUETE || indice >= n {
        return;
    }
    for i in indice..n - 1 {
        let abaixo = linhas[i + 1].1.text(ui);
        linhas[i].1.set_text(ui, abaixo);
    }
    mostrar_as_opcoes(ui, v, n - 1);
    conferir(ui, v);
}

/// "Criar votação" (W `criar`): confere de novo e manda o `PUT /enquete`, com "Criando..." no
/// botão. Deu certo, a janela fecha; o erro do servidor fica à mostra.
pub(crate) fn criar(ui: &mut Ui, v: &FrmNovaVotacaoComponents) {
    let form = v.form.id;
    let Some(conversa_id) = ui
        .form_instance_mut::<FrmNovaVotacao>(form)
        .filter(|frm| !frm.data.criando)
        .map(|frm| frm.data.conversa_id)
    else {
        return;
    };
    let Some(pedido) = conferir_o_pedido(ui, v) else {
        return;
    };
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    ui.with_form::<FrmNovaVotacao>(form, |frm, _| frm.data.criando = true);
    v.btnCriarVotacao.set_enabled(ui, false);
    v.btnCriarVotacao.set_text(ui, aylis::tr("Criando..."));
    v.pnlErroVotacao.set_visible(ui, false);
    let poster = ui.poster();
    let servidor = telas::login::nome_do_servidor(&nucleo);
    let leitura = nucleo.clone();
    nucleo.rt().spawn(async move {
        let resultado = match leitura.sincronizacao() {
            Some(sync) => sync
                .enquetes()
                .criar(
                    conversa_id,
                    &pedido.pergunta,
                    &pedido.opcoes,
                    pedido.multipla,
                    pedido.encerra_em,
                )
                .await
                .map_err(|erro| crate::mensagens::erro_api(&erro, &servidor)),
            None => Err(aylis::tr("Não foi possível criar a votação")),
        };
        poster.post_to(form, move |ui| depois_de_criar(ui, form, resultado));
    });
}

/// A resposta do `PUT /enquete`: a janela fecha, ou o erro aparece e o botão volta.
fn depois_de_criar(ui: &mut Ui, form: ComponentId, resultado: Result<i64, String>) {
    ui.with_form::<FrmNovaVotacao>(form, |frm, _| frm.data.criando = false);
    let Some(v) = FrmNovaVotacao::components_of(ui, form) else {
        return;
    };
    match resultado {
        Ok(_) => ui.set_modal_result(form, ModalResult::Ok),
        Err(texto) => {
            v.btnCriarVotacao.set_text(ui, aylis::tr("Criar votação"));
            v.lblErroVotacao.set_text(ui, texto);
            v.pnlErroVotacao.set_visible(ui, true);
            conferir(ui, &v);
        }
    }
}

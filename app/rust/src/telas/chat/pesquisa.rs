//! A pesquisa na conversa (TODO 8.6, FC-524, PES-01, MSG-06; W o campo e os resultados do
//! `components/ChatHeader.vue` e o `chat.buscarNaConversa`; K `feature/chat`
//! `PesquisaNaConversa.kt` e o `ChatViewModel.pesquisar`):
//!
//! - **a barra:** o "Pesquisar na conversa" do cabeçalho abre (e fecha) a barra embaixo dele, o
//!   `frmPesquisaNaConversa` (`forms/chat/pesquisa_na_conversa.json`), no alto do `lytMensagens`
//!   do chat, com o campo "Pesquisar nesta conversa" já com o foco. O Enter (ou a lupa) pesquisa;
//!   o Esc (ou o ×) fecha e limpa, e o foco volta ao campo de mensagem;
//! - **o pedido:** o `GET /pesquisar?texto=&conversa=<esta>` fora da thread da tela
//!   ([`conversa_dados::MensagensRepositorio::pesquisar`]); uma pesquisa nova faz a resposta da
//!   anterior não valer. Nada do termo vai ao registro;
//! - **os resultados**, embaixo da barra (empurram a lista, como os do web, que ficam dentro do
//!   cabeçalho): a contagem "N resultados para “termo”" ou "Nenhuma mensagem com “termo”" (o termo
//!   da última pesquisa feita, não o que está no campo), e cada um com quem mandou ("Você" nas
//!   minhas), quando foi e o trecho com o termo destacado (o `highlight` do `Label`, sobre o
//!   `item_selecionado` da paleta: o `bg-primary-100` do web). O texto vai como texto, nunca como
//!   marcação. Até 5 linhas à mostra (o `max-h-64` do web), e a lista rola;
//! - **os chats das ligações** feitas nesta conversa também vêm (o servidor manda, com o
//!   `conversa_id` do chat; **não se filtra pela conversa**, o erro do Android), com o selo "no
//!   chat da ligação";
//! - **ir à mensagem:** o clique, o Enter e o Espaço na linha vão à mensagem com a faixa de
//!   destaque (o [`salto`] da 7.8); a do chat de uma ligação abre aquela conversa, já na
//!   mensagem. Os resultados ficam abertos na mesma conversa, como no web.
//!
//! A ordem é a do web: ele inverte o que o servidor manda (as 100 mais recentes, da mais antiga à
//! mais nova; doc 01 §10.11), e a mais nova fica em cima.

use std::collections::HashMap;

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_modelo::chat::resumo_da_mensagem;
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::pesquisa_na_conversa::{quando_foi, texto_para_pesquisa, trecho_com_termo};
use time::{OffsetDateTime, UtcOffset};

use super::{citacao, ligacao, salto};
use crate::generated::{Badge, FrmChatComponents, FrmPesquisaNaConversa, FrmPesquisaNaConversaComponents, Label};
use crate::telas;

/// Quantas linhas de resultado ficam à mostra antes de a lista rolar (W `max-h-64`, 16rem).
pub const LINHAS_A_MOSTRA: usize = 5;
/// A altura da barra com o divisor de baixo (`pnlBarraPesquisa` e `pnlDivisorPesquisa` do form).
pub const ALTURA_DA_BARRA: f64 = 49.0;
/// A altura da contagem com o divisor de baixo (`lblContagemPesquisa` e `pnlDivisorContagem`).
pub const ALTURA_DA_CONTAGEM: f64 = 29.0;
/// A altura de cada linha de resultado (o `item_height` da `lstResultadosPesquisa`).
pub const ALTURA_DA_LINHA: f64 = 52.0;

/// Uma linha da lista de resultados, pronta para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinhaDoResultado {
    pub mensagem_id: i64,
    /// A conversa da mensagem: esta, ou o chat de uma ligação feita nela.
    pub conversa_id: i64,
    /// "Você" nas minhas; o nome de quem mandou nas outras.
    pub autor: String,
    /// De um chat de ligação feita nesta conversa: o selo "no chat da ligação".
    pub da_ligacao: bool,
    /// Hoje, `HH:MM`; outro dia, `dd/MM HH:MM` (com `/aa` em outro ano).
    pub quando: String,
    /// O texto a partir de pouco antes do termo (ou o tipo da mensagem sem texto).
    pub trecho: String,
}

/// A linha do resultado `mensagem` da pesquisa do `termo` na conversa `aqui`, para a conta `eu`
/// (W `resultadosBusca`; K `LinhaResultadoPesquisa`). `agora` e o `fuso` dão o "quando".
pub fn linha_do_resultado(
    mensagem: &Mensagem,
    termo: &str,
    aqui: i64,
    eu: i64,
    agora: OffsetDateTime,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> LinhaDoResultado {
    let autor = if mensagem.remetente_id == eu {
        aylis::tr("Você")
    } else {
        mensagem.remetente.clone()
    };
    let trecho = match texto_para_pesquisa(mensagem) {
        Some(texto) => trecho_com_termo(&texto, termo),
        None => citacao::texto_da_citacao(&resumo_da_mensagem(mensagem)),
    };
    LinhaDoResultado {
        mensagem_id: mensagem.id,
        conversa_id: mensagem.conversa_id,
        autor,
        da_ligacao: aqui > 0 && mensagem.conversa_id != aqui,
        quando: quando_foi(mensagem.data_efetiva(), agora, fuso),
        trecho,
    }
}

/// A pesquisa do chat aberto (no `Data` do `frmPesquisaNaConversa`; W `termoPesquisado` e
/// `resultadosBuscaConversa`; K `PesquisaNaConversa`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PesquisaNaConversa {
    conversa_id: i64,
    /// O termo da última pesquisa feita (o campo pode ter mudado depois).
    termo: String,
    /// O número do último pedido; o que está no ar, se houver.
    pedidos: u64,
    no_ar: Option<u64>,
    /// As linhas da última resposta, na ordem da tela; `None` antes da primeira.
    linhas: Option<Vec<LinhaDoResultado>>,
    /// O texto do erro da última pesquisa.
    erro: Option<String>,
}

impl PesquisaNaConversa {
    /// A pesquisa da conversa `conversa_id`, ainda sem nada pesquisado.
    pub fn da_conversa(conversa_id: i64) -> Self {
        Self {
            conversa_id,
            ..Self::default()
        }
    }

    pub fn conversa_id(&self) -> i64 {
        self.conversa_id
    }

    /// O termo da última pesquisa feita.
    pub fn termo(&self) -> &str {
        &self.termo
    }

    /// Esperando a resposta.
    pub fn buscando(&self) -> bool {
        self.no_ar.is_some()
    }

    /// As linhas da última resposta (nenhuma antes dela).
    pub fn linhas(&self) -> &[LinhaDoResultado] {
        self.linhas.as_deref().unwrap_or_default()
    }

    /// Pesquisar o `termo` do campo: o número do pedido e o termo sem os espaços das pontas, para
    /// mandar ao servidor. O termo em branco limpa a pesquisa e não pede nada (W
    /// `buscarNaConversa`).
    pub fn pesquisar(&mut self, termo: &str) -> Option<(u64, String)> {
        let termo = termo.trim();
        if termo.is_empty() {
            self.limpar();
            return None;
        }
        self.pedidos += 1;
        self.no_ar = Some(self.pedidos);
        self.termo = termo.to_owned();
        self.erro = None;
        Some((self.pedidos, self.termo.clone()))
    }

    /// Chegou a resposta do pedido `pedido`: as mensagens como o servidor manda (da mais antiga à
    /// mais nova), ou o texto do erro. A de um pedido que não é o último não vale. As linhas ficam
    /// na ordem do web (a mais nova em cima), para a conta `eu`. Devolve se valeu.
    pub fn chegou(
        &mut self,
        pedido: u64,
        resposta: Result<Vec<Mensagem>, String>,
        eu: i64,
        agora: OffsetDateTime,
        fuso: impl Fn(OffsetDateTime) -> UtcOffset,
    ) -> bool {
        if self.no_ar != Some(pedido) {
            return false;
        }
        self.no_ar = None;
        match resposta {
            Ok(mensagens) => {
                let linhas: Vec<LinhaDoResultado> = mensagens
                    .iter()
                    .rev()
                    .map(|m| linha_do_resultado(m, &self.termo, self.conversa_id, eu, agora, &fuso))
                    .collect();
                self.linhas = Some(linhas);
                self.erro = None;
            }
            Err(erro) => {
                self.linhas = Some(Vec::new());
                self.erro = Some(erro);
            }
        }
        true
    }

    /// Sem pesquisa (o × e o Esc; W `limparPesquisa`): o pedido no ar deixa de valer.
    pub fn limpar(&mut self) {
        *self = Self::da_conversa(self.conversa_id);
    }

    /// O texto em cima dos resultados, se eles aparecem: "Pesquisando…" enquanto espera; o erro;
    /// "Nenhuma mensagem com “termo”"; "1 resultado para “termo”" ou "N resultados para “termo”".
    /// `None` antes de pesquisar (o painel fica escondido).
    pub fn contagem(&self) -> Option<String> {
        if self.buscando() {
            return Some(aylis::tr("Pesquisando…"));
        }
        if let Some(erro) = &self.erro {
            return Some(erro.clone());
        }
        let linhas = self.linhas.as_ref()?;
        let termo = self.termo.as_str();
        Some(match linhas.len() {
            0 => aylis::tr_with("Nenhuma mensagem com “{0}”", &[&termo]),
            1 => aylis::tr_with("1 resultado para “{0}”", &[&termo]),
            n => aylis::tr_with("{0} resultados para “{1}”", &[&n, &termo]),
        })
    }

    /// A altura da barra com o que aparece embaixo dela: a contagem e até
    /// [`LINHAS_A_MOSTRA`] linhas.
    pub fn altura(&self) -> f64 {
        if self.contagem().is_none() {
            return ALTURA_DA_BARRA;
        }
        let linhas = if self.buscando() {
            0
        } else {
            self.linhas().len().min(LINHAS_A_MOSTRA)
        };
        ALTURA_DA_BARRA + ALTURA_DA_CONTAGEM + ALTURA_DA_LINHA * linhas as f64
    }
}

/// A barra da pesquisa de cada chat, pelo form do chat (no `Ui`): o da principal e o de cada
/// janela separada (9.6) têm a sua. O form que sai leva a dele ([`fechou`]).
#[derive(Default)]
struct PesquisasDosChats(HashMap<ComponentId, FrmPesquisaNaConversaComponents>);

/// O chat `form` saiu: a barra dele sai do registro (o form dela já saiu com ele).
pub(crate) fn fechou(ui: &mut Ui, form: ComponentId) {
    ui.extension::<PesquisasDosChats>().0.remove(&form);
}

/// O chat (o form) da barra `barra`, se ela é de um chat aberto.
fn chat_da_barra(ui: &Ui, barra: ComponentId) -> Option<ComponentId> {
    ui.extension_ref::<PesquisasDosChats>()?
        .0
        .iter()
        .find(|(_, p)| p.form.id == barra)
        .map(|(chat, _)| *chat)
}

/// O chat `c` da conversa `conversa_id` acaba de abrir: a barra entra no alto do `lytMensagens`
/// dele (antes da faixa do chat e da lista), escondida.
pub(crate) fn preparar(ui: &mut Ui, c: &FrmChatComponents, conversa_id: i64) -> Result<(), aylis::Error> {
    let p = FrmPesquisaNaConversa::create_in(ui, c.lytMensagens.id)?;
    p.form.set_align(ui, Align::Top);
    p.form.set_visible(ui, false);
    p.form.set_height(ui, ALTURA_DA_BARRA);
    // O primeiro dos filhos encaixados no alto fica mais em cima.
    ui.set_child_index(p.form.id, 0)?;
    if let Some(frm) = ui.form_instance_mut::<FrmPesquisaNaConversa>(p.form.id) {
        frm.data.pesquisa = PesquisaNaConversa::da_conversa(conversa_id);
    }
    ui.extension::<PesquisasDosChats>().0.insert(c.form.id, p);
    Ok(())
}

/// O form do chat da principal, se houver (o que as funções sem o chat usam).
fn da_principal(ui: &Ui) -> Option<ComponentId> {
    ligacao::aberto(ui).map(|(c, _)| c.form.id)
}

/// A barra da pesquisa do chat da principal, se houver (os testes mexem nela).
pub fn barra(ui: &Ui) -> Option<FrmPesquisaNaConversaComponents> {
    barra_de(ui, da_principal(ui)?)
}

/// A barra da pesquisa do chat `chat` (o da principal ou o de uma janela separada), se houver.
pub fn barra_de(ui: &Ui, chat: ComponentId) -> Option<FrmPesquisaNaConversaComponents> {
    ui.extension_ref::<PesquisasDosChats>()
        .and_then(|p| p.0.get(&chat).copied())
        .filter(|p| ui.contains(p.form.id))
}

/// A barra do chat da principal à mostra agora.
pub fn aberta(ui: &Ui) -> bool {
    da_principal(ui).is_some_and(|chat| aberta_em(ui, chat))
}

/// A barra do chat `chat` à mostra agora.
pub fn aberta_em(ui: &Ui, chat: ComponentId) -> bool {
    barra_de(ui, chat).is_some_and(|p| p.form.visible(ui))
}

/// A pesquisa do chat da principal agora (para os testes).
pub fn pesquisa(ui: &Ui) -> Option<PesquisaNaConversa> {
    pesquisa_de(ui, da_principal(ui)?)
}

/// A pesquisa do chat `chat` agora (para os testes).
pub fn pesquisa_de(ui: &Ui, chat: ComponentId) -> Option<PesquisaNaConversa> {
    let p = barra_de(ui, chat)?;
    ui.form_instance::<FrmPesquisaNaConversa>(p.form.id)
        .map(|frm| frm.data.pesquisa.clone())
}

/// O "Pesquisar na conversa" do cabeçalho do chat `chat`: abre a barra fechada e fecha a aberta.
pub fn alternar(ui: &mut Ui, chat: ComponentId) {
    if aberta_em(ui, chat) {
        fechar(ui, chat);
    } else {
        abrir(ui, chat);
    }
}

/// Abre a barra da pesquisa do chat `chat`, com o foco no campo (o que já estava pesquisado fica).
pub fn abrir(ui: &mut Ui, chat: ComponentId) {
    let Some(p) = barra_de(ui, chat) else {
        return;
    };
    p.form.set_visible(ui, true);
    mostrar(ui, &p);
    ui.set_focus(p.edtPesquisaNaConversa.id);
    marcar_o_botao(ui, chat, true);
}

/// Fecha a barra do chat `chat` e limpa a pesquisa (W `limparPesquisa`): o campo esvazia, os
/// resultados somem e o foco volta ao campo de mensagem dele.
pub fn fechar(ui: &mut Ui, chat: ComponentId) {
    let Some(p) = barra_de(ui, chat) else {
        return;
    };
    if let Some(frm) = ui.form_instance_mut::<FrmPesquisaNaConversa>(p.form.id) {
        frm.data.pesquisa.limpar();
    }
    p.edtPesquisaNaConversa.set_text(ui, "");
    mostrar(ui, &p);
    p.form.set_visible(ui, false);
    marcar_o_botao(ui, chat, false);
    if let Some((c, _)) = ligacao::chat_de(ui, chat) {
        ui.set_focus(c.memMensagem.id);
    }
}

/// O Esc e o × da barra `barra`: fecha a do chat dela.
pub(crate) fn fechar_a_barra(ui: &mut Ui, barra: ComponentId) {
    if let Some(chat) = chat_da_barra(ui, barra) {
        fechar(ui, chat);
    }
}

/// O "Pesquisar na conversa" do chat `chat` marcado com a barra aberta.
fn marcar_o_botao(ui: &mut Ui, chat: ComponentId, aberta: bool) {
    if let Some((c, _)) = ligacao::chat_de(ui, chat) {
        c.btnPesquisar.set_checked(ui, aberta);
    }
}

/// O Enter no campo ou a lupa (`form` é o da barra): pesquisa o que está no campo, fora da thread
/// da tela. O campo em branco limpa os resultados.
pub(crate) fn pesquisar_o_campo(ui: &mut Ui, form: ComponentId) {
    let Some(p) = FrmPesquisaNaConversa::components_of(ui, form) else {
        return;
    };
    let termo = p.edtPesquisaNaConversa.text(ui);
    let Some(frm) = ui.form_instance_mut::<FrmPesquisaNaConversa>(form) else {
        return;
    };
    let pedido = frm.data.pesquisa.pesquisar(&termo);
    let conversa_id = frm.data.pesquisa.conversa_id();
    mostrar(ui, &p);
    let Some((pedido, termo)) = pedido else {
        return;
    };
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let Some(mensagens) = nucleo.mensagens().cloned() else {
        // Sem o banco não há repositório: a pesquisa responde vazia, sem ficar "Pesquisando…".
        chegou(ui, form, pedido, Ok(Vec::new()));
        return;
    };
    let poster = ui.poster();
    let leitura = nucleo.clone();
    nucleo.rt().spawn(async move {
        let resposta = mensagens.pesquisar(&termo, conversa_id).await.map_err(|erro| {
            tracing::debug!(conversa_id, erro = %erro.para_registro(), "a pesquisa na conversa não veio");
            crate::mensagens::erro_api(&erro, &telas::login::nome_do_servidor(&leitura))
        });
        poster.post_to(form, move |ui| chegou(ui, form, pedido, resposta));
    });
}

/// A resposta do pedido `pedido` chegou à tela: os resultados aparecem, se ele ainda vale.
fn chegou(ui: &mut Ui, form: ComponentId, pedido: u64, resposta: Result<Vec<Mensagem>, String>) {
    let eu = telas::nucleo(ui)
        .and_then(|n| *n.usuario().borrow())
        .unwrap_or_default();
    let agora = OffsetDateTime::now_utc();
    let valeu = ui.form_instance_mut::<FrmPesquisaNaConversa>(form).is_some_and(|frm| {
        frm.data
            .pesquisa
            .chegou(pedido, resposta, eu, agora, conversa_registro::fuso_local)
    });
    if valeu && let Some(p) = FrmPesquisaNaConversa::components_of(ui, form) {
        mostrar(ui, &p);
    }
}

/// A barra mostra o estado da pesquisa: a contagem, as linhas e a altura.
fn mostrar(ui: &mut Ui, p: &FrmPesquisaNaConversaComponents) {
    let Some(frm) = ui.form_instance::<FrmPesquisaNaConversa>(p.form.id) else {
        return;
    };
    let contagem = frm.data.pesquisa.contagem();
    let quantas = if frm.data.pesquisa.buscando() {
        0
    } else {
        frm.data.pesquisa.linhas().len()
    };
    let altura = frm.data.pesquisa.altura();
    p.pnlResultadosPesquisa.set_visible(ui, contagem.is_some());
    p.lblContagemPesquisa.set_text(ui, contagem.unwrap_or_default());
    p.pnlDivisorContagem.set_visible(ui, quantas > 0);
    p.lstResultadosPesquisa.set_visible(ui, quantas > 0);
    p.lstResultadosPesquisa
        .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
    p.form.set_height(ui, altura);
    let lista = p.lstResultadosPesquisa.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            VirtualList::refresh(ui, lista);
        }
    });
}

/// Preenche a cópia da linha `indice` da lista com a `linha` (o `on_bind`), com o `termo`
/// destacado no trecho. O clique, o Enter e o Espaço são ligados a cada preenchimento: a cópia não
/// leva as closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher(
    ui: &mut Ui,
    p: &FrmPesquisaNaConversaComponents,
    indice: usize,
    linha: &LinhaDoResultado,
    termo: &str,
) {
    let lista = p.lstResultadosPesquisa.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(painel), Some(autor), Some(selo), Some(quando), Some(trecho)) = (
        parte(ui, p.pnlResultadoPesquisa.id),
        parte(ui, p.lblAutorResultado.id),
        parte(ui, p.bdgChatDaLigacao.id),
        parte(ui, p.lblQuandoResultado.id),
        parte(ui, p.lblTrechoResultado.id),
    ) else {
        tracing::warn!("a linha da pesquisa não tem os componentes do modelo");
        return;
    };
    Label { id: autor }.set_text(ui, linha.autor.as_str());
    Badge { id: selo }.set_visible(ui, linha.da_ligacao);
    Label { id: quando }.set_text(ui, linha.quando.as_str());
    let trecho = Label { id: trecho };
    trecho.set_text(ui, linha.trecho.as_str());
    trecho.set_highlight(ui, termo);
    let (mensagem_id, conversa_id) = (linha.mensagem_id, linha.conversa_id);
    let Some(chat) = chat_da_barra(ui, p.form.id) else {
        return;
    };
    ui.on(painel, "on_click", move |ui, _, _| {
        abrir_o_resultado(ui, chat, mensagem_id, conversa_id)
    });
    ui.on(painel, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Enter | Key::Space)
            && !tecla.repeat
        {
            ui.reply("handled", true);
            abrir_o_resultado(ui, chat, mensagem_id, conversa_id);
        }
    });
}

/// O resultado escolhido no chat `chat`: a mensagem desta conversa vai ao meio da lista dele,
/// destacada (a pesquisa fica aberta, como no web); a do chat de uma ligação abre aquela conversa
/// na principal, na mensagem (o chat da principal sai, com a barra). Depois do evento: a outra
/// conversa libera este form.
fn abrir_o_resultado(ui: &mut Ui, chat: ComponentId, mensagem_id: i64, conversa_id: i64) {
    ui.poster().post(move |ui| {
        let Some((_, aqui)) = ligacao::chat_de(ui, chat) else {
            return;
        };
        if conversa_id == aqui {
            salto::ir_para_a_mensagem_no_chat(ui, chat, mensagem_id);
            return;
        }
        let Some(nucleo) = telas::nucleo(ui) else {
            return;
        };
        match salto::abrir_na_mensagem(ui, &nucleo, conversa_id, mensagem_id) {
            Ok(true) => {}
            Ok(false) => tracing::debug!(conversa_id, "o chat da ligação do resultado não está na lista"),
            Err(erro) => tracing::warn!(conversa_id, "o chat da ligação do resultado não abriu: {erro}"),
        }
    });
}

#[cfg(test)]
mod testes {
    use conversa_modelo::mensagem::{Conteudo, StatusTranscricao, TipoConteudo};
    use time::macros::{datetime, offset};

    use super::*;

    const AQUI: i64 = 42;
    const CHAT_DA_LIGACAO: i64 = 44;
    const EU: i64 = 7;

    fn fuso(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    fn agora() -> OffsetDateTime {
        datetime!(2026-11-24 18:00 UTC)
    }

    fn mensagem(id: i64, conversa_id: i64, remetente_id: i64, texto: &str) -> Mensagem {
        let conteudo = |tipo, conteudo: &str| Conteudo {
            id: Some(id * 10),
            ordem: 1,
            tipo,
            conteudo: conteudo.to_owned(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::de(0),
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        };
        Mensagem {
            id,
            remetente_id,
            remetente: String::from(if remetente_id == EU { "Ana" } else { "Bruno" }),
            conversa_id,
            inserida: datetime!(2026-11-24 13:05 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos: if texto.is_empty() {
                vec![conteudo(TipoConteudo::Imagem, "abc")]
            } else {
                vec![conteudo(TipoConteudo::Texto, texto)]
            },
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    #[test]
    fn a_linha_tem_o_autor_o_selo_o_quando_e_o_trecho() {
        let minha = linha_do_resultado(
            &mensagem(1, AQUI, EU, "a reunião é hoje"),
            "reuniao",
            AQUI,
            EU,
            agora(),
            fuso,
        );
        assert_eq!(minha.autor, "Você");
        assert!(!minha.da_ligacao);
        assert_eq!(minha.quando, "10:05");
        assert_eq!(minha.trecho, "a reunião é hoje");

        let da_ligacao = linha_do_resultado(
            &mensagem(2, CHAT_DA_LIGACAO, 8, "reunião"),
            "reunião",
            AQUI,
            EU,
            agora(),
            fuso,
        );
        assert_eq!(da_ligacao.autor, "Bruno");
        assert!(da_ligacao.da_ligacao, "a do chat da ligação leva o selo");
        assert_eq!(da_ligacao.conversa_id, CHAT_DA_LIGACAO, "e abre a conversa dela");

        let sem_texto = linha_do_resultado(&mensagem(3, AQUI, 8, ""), "x", AQUI, EU, agora(), fuso);
        assert_eq!(sem_texto.trecho, "Imagem", "sem texto, o tipo");
    }

    #[test]
    fn a_pesquisa_mostra_a_mais_nova_em_cima_sem_filtrar_a_conversa() {
        let mut p = PesquisaNaConversa::da_conversa(AQUI);
        assert_eq!(p.contagem(), None, "antes de pesquisar, nada");
        assert_eq!(p.altura(), ALTURA_DA_BARRA);

        let (pedido, termo) = p.pesquisar("  reunião ").expect("vai ao servidor");
        assert_eq!(termo, "reunião");
        assert!(p.buscando());
        assert_eq!(p.contagem().as_deref(), Some("Pesquisando…"));
        assert_eq!(p.altura(), ALTURA_DA_BARRA + ALTURA_DA_CONTAGEM);

        // Como o servidor manda: da mais antiga à mais nova, com a do chat da ligação no meio.
        let resposta = vec![
            mensagem(10, AQUI, 8, "reunião 1"),
            mensagem(20, CHAT_DA_LIGACAO, 8, "reunião 2"),
            mensagem(30, AQUI, EU, "reunião 3"),
        ];
        assert!(p.chegou(pedido, Ok(resposta), EU, agora(), fuso));
        let ids: Vec<i64> = p.linhas().iter().map(|l| l.mensagem_id).collect();
        assert_eq!(
            ids,
            [30, 20, 10],
            "a mais nova em cima, todas (a do chat da ligação também)"
        );
        assert_eq!(p.contagem().as_deref(), Some("3 resultados para “reunião”"));
        assert_eq!(p.altura(), ALTURA_DA_BARRA + ALTURA_DA_CONTAGEM + 3.0 * ALTURA_DA_LINHA);
    }

    #[test]
    fn a_resposta_de_uma_pesquisa_velha_nao_vale() {
        let mut p = PesquisaNaConversa::da_conversa(AQUI);
        let (velha, _) = p.pesquisar("um").expect("vai");
        let (nova, _) = p.pesquisar("dois").expect("vai");
        assert!(!p.chegou(velha, Ok(vec![mensagem(1, AQUI, 8, "um")]), EU, agora(), fuso));
        assert!(p.buscando(), "a nova ainda espera");
        assert!(p.chegou(nova, Ok(Vec::new()), EU, agora(), fuso));
        assert_eq!(p.contagem().as_deref(), Some("Nenhuma mensagem com “dois”"));
        // Limpar faz a que estiver no ar não valer.
        let (no_ar, _) = p.pesquisar("três").expect("vai");
        p.limpar();
        assert!(!p.chegou(no_ar, Ok(Vec::new()), EU, agora(), fuso));
        assert_eq!(p.contagem(), None);
    }

    #[test]
    fn o_termo_em_branco_limpa_e_nao_pede_nada() {
        let mut p = PesquisaNaConversa::da_conversa(AQUI);
        let (pedido, _) = p.pesquisar("oi").expect("vai");
        assert!(p.chegou(pedido, Ok(vec![mensagem(1, AQUI, 8, "oi")]), EU, agora(), fuso));
        assert_eq!(p.contagem().as_deref(), Some("1 resultado para “oi”"));
        assert_eq!(p.pesquisar("   "), None);
        assert_eq!(p.contagem(), None, "limpou");
        assert!(p.linhas().is_empty());
    }

    #[test]
    fn o_erro_aparece_no_lugar_da_contagem_e_ate_5_linhas_ficam_a_mostra() {
        let mut p = PesquisaNaConversa::da_conversa(AQUI);
        let (pedido, _) = p.pesquisar("oi").expect("vai");
        assert!(p.chegou(pedido, Err("Sem conexão.".into()), EU, agora(), fuso));
        assert_eq!(p.contagem().as_deref(), Some("Sem conexão."));
        let (pedido, _) = p.pesquisar("oi").expect("vai");
        let muitas = (1..=12).map(|n| mensagem(n, AQUI, 8, "oi")).collect();
        assert!(p.chegou(pedido, Ok(muitas), EU, agora(), fuso));
        assert_eq!(p.linhas().len(), 12);
        assert_eq!(
            p.altura(),
            ALTURA_DA_BARRA + ALTURA_DA_CONTAGEM + LINHAS_A_MOSTRA as f64 * ALTURA_DA_LINHA
        );
    }
}

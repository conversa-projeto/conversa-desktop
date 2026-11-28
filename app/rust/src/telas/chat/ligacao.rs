//! A conversa aberta no form (`forms/chat/chat.json`): embutir o `frmChat` no `lytConversa` da
//! janela principal (no lugar do "Selecione uma conversa.", dentro da zona de soltar arquivos:
//! [`super::soltar`]), uma conversa de cada vez, e mostrar
//! nele o estado do [`super::ChatViewModel`]. Os handlers ficam no `src/forms/chat/chat.rs`.
//!
//! Quem abre: o clique, o Enter e o Espaço na linha da lista e a direta que a "Nova conversa"
//! criou. A linha da conversa aberta fica marcada na lista. Fecha com o fim da sessão e quando a
//! conversa sai da lista.
//!
//! As mensagens (3.3) ficam na `lstMensagens`, a `VirtualList` com `anchor: end` (abre no fim e
//! segue o fim) e `measure_items` (cada linha mede a bolha preenchida; IR-01 e IR-02). A lista que
//! chega é comparada com a da tela ([`super::comparar_listas`]): as anteriores entram com o
//! `insert_items(0, n)`, que deixa o primeiro item à vista no mesmo pixel, e a tela não pula. As
//! mensagens ficam no `Data` do form antes de a lista refazer as linhas (o `on_bind` lê de lá).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};

use aylis::controls::{AppLink, ImageView, ScrollAlign, VirtualList};
use aylis::core::{FontSpec, FontWeight, TextStyle};
use aylis::prelude::*;
use conversa_dados::{AnexoLocal, ListaDeMensagens, Nucleo, PostagemAMostra, ProgressoDosEnvios};
use conversa_modelo::audio::texto_antes_dos_audios;
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::chat::{
    ArranjoDaLinha, RotuloDia, TipoExibicao, classificar_mensagem, formatar_dia, rotulo_dia,
    separar_conteudos_da_citacao,
};
use conversa_modelo::destaque_codigo::{eh_linguagem_markdown, eh_linguagem_mermaid};
use conversa_modelo::mensagem::{Mensagem, TipoConteudo};
use conversa_modelo::permissoes::codigo;
use conversa_modelo::presenca::{SubtituloPresenca, VistoPorUltimo};
use conversa_modelo::tabela_csv::{eh_linguagem_tabela, montar_tabela};
use conversa_modelo::texto::abre_no_navegador;
use conversa_modelo::tipo_de_anexo::formatar_tamanho;

use super::{
    AnexoNoCampo, AoChegar, BolhaDeChamada, CabecalhoDoChat, ChatViewModel, ColunaDoStatus, DetalheDaChamada,
    EstadoDasPostagens, EstadoDoChat, EventoDoChat, LONGE_DO_FIM, LinhaUltimas, Marcador, MensagensDoChat,
    MudancaNaLista, NO_FIM, PERTO_DO_FIM, ParteDaBolha, RecusaDosAnexos, RespostaAMensagem, RespostaAPostagem,
    ResumoDaPostagem, SituacaoDaChamada, StatusEntrega, SubtituloDoChat, Trecho, VisualDosBlocos, a_marcar_como_vista,
    a_ultimas_segura, ao_chegar, arranjo_da_linha, bolha_de_chamada, coluna_do_status, comparar_listas,
    distancia_do_fim, fim_a_mostra, hora_da_mensagem, linhas_da_bolha, markdown_da_bolha, nome_e_detalhe,
    partes_da_bolha, partes_do_conteudo, por_cento_do_envio, respostas_do_cartao,
};
use super::{
    acoes, audio, barra_de_gravacao, citacao, confirmacao, enquete, marcas, mencoes, midia, miniaturas, postagem,
    reacoes, salto, soltar, transcricao, virada,
};
use super::{algo_a_mostra, reacao_a_avisar};
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::componentes::{avatar, faixa};
use crate::generated::{
    Button, FrmChat, FrmChatComponents, FrmPrincipal, Icon, IconStyle, Label, LabelStyle, Layout, Markdown, Panel,
    PanelStyle, ProgressBar,
};
use crate::telas::Ponte;
use crate::telas::{self, camera, conversas, dados_do_grupo, fotos, pastas};
// A bolha e o seletor das figurinhas (7.13).
use super::figurinhas;

/// A bolha ocupa até esta fração da largura da linha (como o web).
pub(crate) const LARGURA_DA_BOLHA: f32 = 0.75;

/// A bolha de chamada tem de 220 a 320 de largura (o `minWidth` e o `maxWidth` do web com o chat
/// da ligação fechado).
const LARGURA_MINIMA_DA_CHAMADA: f32 = 220.0;
const LARGURA_MAXIMA_DA_CHAMADA: f32 = 320.0;

/// O bloco de código na bolha (7.14): o padding dele no `Markdown` do Aylis (10 de cada lado) e a
/// largura mínima, para a faixa de cima (a linguagem e o "Copiar", IR-86) caber.
const PADDING_DO_BLOCO: f32 = 10.0;
const LARGURA_MINIMA_DO_BLOCO: f32 = 180.0;
/// O bloco com prévia (o ```md, o ```csv e o ```tsv; IR-86, 7.32): o padding da prévia no
/// `Markdown` do Aylis (12 de cada lado) e a largura mínima, para a faixa com o
/// "Visualizar"/"Código" caber.
const PADDING_DA_PREVIA: f32 = 12.0;
const LARGURA_MINIMA_COM_PREVIA: f32 = 260.0;

/// O vão entre o conteúdo e a hora ao lado dele (o `gap-x-3` do web).
const VAO_DA_HORA: f32 = 12.0;

/// O avatar da conversa, no cabeçalho.
const AVATAR: &str = "avtChat";

/// A margem entre o título e a pílula "Bot" (a esquerda dela, no form).
const ANTES_DA_PILULA: f64 = 8.0;

/// Na abertura com não lidas, a primeira delas fica no alto da lista, com este respiro acima (3.15).
const RESPIRO_NO_ALTO: f32 = 8.0;

/// Quantas das que chegaram no fim são medidas para saber se a linha "Últimas" segura a lista
/// (3.15): mais que isso de uma vez passa da tela, e a lista estimada já basta.
const MEDIR_AO_CHEGAR: usize = 20;

/// O que as linhas mostram além da mensagem, do `Data` do form: as ocultas reveladas (3.6), antes
/// de qual mensagem vai a linha "Últimas" (3.15) e o que os cartões das postagens mostram (3.18).
pub(crate) struct EstadoDasLinhas<'a> {
    pub(crate) reveladas: &'a HashSet<i64>,
    pub(crate) ultimas: Option<i64>,
    pub(crate) postagens: &'a EstadoDasPostagens,
}

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: ChatViewModel,
    _ponte: Ponte,
}

/// O chat aberto e a conversa dele (no `Ui`, como o painel do grupo).
#[derive(Default)]
struct ChatAberto(Option<(ComponentId, i64)>);

/// O chat aberto agora, se houver: o form e a conversa dele.
pub fn aberto(ui: &Ui) -> Option<(FrmChatComponents, i64)> {
    let (form, conversa_id) = ui.extension_ref::<ChatAberto>().and_then(|c| c.0)?;
    let c = FrmChat::components_of(ui, form)?;
    Some((c, conversa_id))
}

/// Uma conversa aberta numa janela própria (9.6, FC-903, CON-10, DSK-16): o form da janela, o do
/// chat dentro dela e a conversa. O [`aberto`] continua sendo o chat da janela principal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatSeparado {
    pub janela: ComponentId,
    pub chat: ComponentId,
    pub conversa_id: i64,
}

/// As janelas separadas abertas, uma por conversa (no `Ui`).
#[derive(Default)]
struct ChatsSeparados(Vec<ChatSeparado>);

/// As janelas separadas abertas agora.
pub fn separados(ui: &Ui) -> Vec<ChatSeparado> {
    ui.extension_ref::<ChatsSeparados>()
        .map(|s| s.0.clone())
        .unwrap_or_default()
}

/// A janela separada da conversa `conversa_id`, se estiver aberta.
pub fn separado_da_conversa(ui: &Ui, conversa_id: i64) -> Option<ChatSeparado> {
    separados(ui).into_iter().find(|s| s.conversa_id == conversa_id)
}

/// A janela separada cujo form é `janela`, se for uma.
pub fn separado_da_janela(ui: &Ui, janela: ComponentId) -> Option<ChatSeparado> {
    separados(ui).into_iter().find(|s| s.janela == janela)
}

/// O chat `chat` está fora da janela principal: numa janela separada ou embutido (o painel da
/// chamada, a janela do chat da ligação). Os dois ficam sem o que só o chat da principal tem.
pub fn separado(ui: &Ui, chat: ComponentId) -> bool {
    separados(ui).iter().any(|s| s.chat == chat) || embutidos(ui).iter().any(|e| e.chat == chat)
}

/// Um chat montado dentro de outra tela (6.21, 6.24, 6.29; CHA-18, CHA-24, CHA-26): o painel do
/// chat na janela da chamada e a janela só de leitura do chat de uma ligação. `janela` é o form
/// raiz onde ele está. Não entra nas janelas separadas: o fim dele é de quem o montou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatEmbutido {
    pub janela: ComponentId,
    pub chat: ComponentId,
    pub conversa_id: i64,
}

/// Os chats embutidos abertos (no `Ui`).
#[derive(Default)]
struct ChatsEmbutidos(Vec<ChatEmbutido>);

/// Os chats embutidos abertos agora.
pub fn embutidos(ui: &Ui) -> Vec<ChatEmbutido> {
    ui.extension_ref::<ChatsEmbutidos>()
        .map(|e| e.0.clone())
        .unwrap_or_default()
}

/// Guarda o chat embutido (o mesmo chat, se já estava, sai antes).
pub(crate) fn registrar_embutido(ui: &mut Ui, embutido: ChatEmbutido) {
    let lista = &mut ui.extension::<ChatsEmbutidos>().0;
    lista.retain(|e| e.chat != embutido.chat);
    lista.push(embutido);
}

/// Tira o chat embutido `chat` do registro, solta o form dele e acerta a conversa aberta do núcleo
/// (a presença): a do chat que a pessoa olha agora, se houver. Devolve o que ele tinha.
pub(crate) fn soltar_o_embutido(ui: &mut Ui, chat: ComponentId) -> Option<ChatEmbutido> {
    let lista = &mut ui.extension::<ChatsEmbutidos>().0;
    let indice = lista.iter().position(|e| e.chat == chat)?;
    let embutido = lista.remove(indice);
    soltar_o_chat(ui, embutido.chat, embutido.conversa_id);
    if let Some(nucleo) = telas::nucleo(ui) {
        nucleo.definir_conversa_aberta(telas::janela_conversa::ligacao::conversa_da_presenca(ui));
    }
    Some(embutido)
}

/// Guarda a janela separada (a da mesma conversa, se havia, sai do registro).
pub(crate) fn registrar_separado(ui: &mut Ui, separado: ChatSeparado) {
    let lista = &mut ui.extension::<ChatsSeparados>().0;
    lista.retain(|s| s.conversa_id != separado.conversa_id);
    lista.push(separado);
}

/// Tira a janela `janela` do registro e devolve o que ela tinha.
pub(crate) fn tirar_separado(ui: &mut Ui, janela: ComponentId) -> Option<ChatSeparado> {
    let lista = &mut ui.extension::<ChatsSeparados>().0;
    let indice = lista.iter().position(|s| s.janela == janela)?;
    Some(lista.remove(indice))
}

/// O chat `chat`, onde quer que esteja (na principal ou numa janela separada), e a conversa dele.
/// Os handlers do próprio chat usam este, e não o [`aberto`], para não confundir os dois (9.6).
pub fn chat_de(ui: &Ui, chat: ComponentId) -> Option<(FrmChatComponents, i64)> {
    let da_principal = ui
        .extension_ref::<ChatAberto>()
        .and_then(|c| c.0)
        .filter(|(form, _)| *form == chat)
        .map(|(_, id)| id);
    let conversa_id = da_principal
        .or_else(|| {
            separados(ui)
                .into_iter()
                .find(|s| s.chat == chat)
                .map(|s| s.conversa_id)
        })
        .or_else(|| {
            embutidos(ui)
                .into_iter()
                .find(|e| e.chat == chat)
                .map(|e| e.conversa_id)
        })?;
    Some((FrmChat::components_of(ui, chat)?, conversa_id))
}

/// O chat da janela `janela` (o form raiz): o da principal ou o da separada.
pub fn chat_da_janela(ui: &Ui, janela: ComponentId) -> Option<(FrmChatComponents, i64)> {
    if let Some(s) = separado_da_janela(ui, janela) {
        return chat_de(ui, s.chat);
    }
    // O chat do painel da chamada (6.24) também recebe a tecla da janela dele.
    if let Some(e) = embutidos(ui).into_iter().find(|e| e.janela == janela) {
        return chat_de(ui, e.chat);
    }
    aberto(ui).filter(|(c, _)| ui.root_of(c.form.id) == janela)
}

/// Um chat aberto da conversa `conversa_id` (o da principal primeiro), se houver.
fn chat_aberto_da_conversa(ui: &Ui, conversa_id: i64) -> Option<ComponentId> {
    aberto(ui)
        .filter(|(_, id)| *id == conversa_id)
        .map(|(c, _)| c.form.id)
        .or_else(|| separado_da_conversa(ui, conversa_id).map(|s| s.chat))
}

/// Todos os chats abertos (o da principal e os das janelas separadas), com a conversa de cada um.
pub fn todos(ui: &Ui) -> Vec<(FrmChatComponents, i64)> {
    let mut chats: Vec<(FrmChatComponents, i64)> = aberto(ui).into_iter().collect();
    chats.extend(separados(ui).into_iter().filter_map(|s| chat_de(ui, s.chat)));
    chats.extend(embutidos(ui).into_iter().filter_map(|e| chat_de(ui, e.chat)));
    chats
}

/// Abre a conversa `conversa_id` ao lado da lista. A mesma já aberta fica; outra dá lugar a esta,
/// e o painel do grupo de outra conversa fecha (o painel acompanha a conversa aberta). O foco vai
/// para o campo de mensagem, nas duas (3.19, ENV-12; W `App.vue`, o `focarInput` a cada conversa
/// ativa), depois do evento que abriu: o Espaço da linha da lista abre no `key_down`, e o texto
/// dele, que a plataforma entrega logo depois, não entra no campo. Devolve o form do chat.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<ComponentId, aylis::Error> {
    if let Some((c, id)) = aberto(ui) {
        if id == conversa_id {
            // A mesma conversa: as recentes de novo, como o web (3.13, FC-314).
            com_o_vm(ui, c.form.id, ChatViewModel::recarregar);
            ui.poster().post(focar_o_campo);
            return Ok(c.form.id);
        }
        fechar(ui);
    }
    if dados_do_grupo::ligacao::aberto(ui).is_some_and(|(_, grupo)| grupo != conversa_id) {
        dados_do_grupo::ligacao::fechar(ui);
    }
    // Entre duas diretas o painel das pastas fica, com as da nova; fora da direta, fecha (3.21).
    pastas::ligacao::acompanhar(ui, nucleo, conversa_id);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("A conversa não abriu.").into());
    };
    // O chat fica dentro da zona de soltar arquivos, embaixo da camada dela (4.14).
    let zona = principal.zonConversa.id;
    soltar::preparar(ui, zona)?;
    let form = montar(ui, nucleo, conversa_id, zona, true)?;
    principal.estConversa.set_visible(ui, false);
    principal.zonConversa.set_visible(ui, true);
    ui.extension::<ChatAberto>().0 = Some((form, conversa_id));
    conversas::ligacao::marcar_a_aberta(ui, Some(conversa_id));
    // O painel das pastas que ficou aberto da direta de antes marca o botão do chat novo.
    pastas::ligacao::marcar_o_botao(ui);
    ui.poster().post(focar_o_campo);
    Ok(form)
}

/// Monta um chat da conversa `conversa_id` dentro de `pai` (9.6: a zona da janela principal ou a
/// janela própria da conversa) e devolve o form dele. Com `na_principal`, ele vai para baixo da
/// camada de soltar da principal (4.14) e ganha a gravação, a pesquisa, o agendar e as marcas das
/// pastas; o chat embutido (o painel da chamada, o chat da ligação) fica sem eles. Quem chama
/// guarda onde o chat ficou (o [`ChatAberto`] ou o registro dos embutidos).
pub(crate) fn montar(
    ui: &mut Ui,
    nucleo: &Nucleo,
    conversa_id: i64,
    pai: ComponentId,
    na_principal: bool,
) -> Result<ComponentId, aylis::Error> {
    montar_em(ui, nucleo, conversa_id, pai, na_principal, na_principal)
}

/// O [`montar`] da janela separada (9.6): fora da camada de soltar da principal, mas com a
/// gravação, a pesquisa, o agendar e as marcas das pastas, cada um com o estado deste chat.
pub(crate) fn montar_separado(
    ui: &mut Ui,
    nucleo: &Nucleo,
    conversa_id: i64,
    pai: ComponentId,
) -> Result<ComponentId, aylis::Error> {
    montar_em(ui, nucleo, conversa_id, pai, false, true)
}

/// O [`montar`]: `completo` dá ao chat a gravação, a pesquisa, o agendar e as marcas das pastas.
fn montar_em(
    ui: &mut Ui,
    nucleo: &Nucleo,
    conversa_id: i64,
    pai: ComponentId,
    na_principal: bool,
    completo: bool,
) -> Result<ComponentId, aylis::Error> {
    let c = FrmChat::create_in(ui, pai)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    // O `tmrAudio` acompanha o player (4.8).
    audio::ligar(ui, &c);
    // Os menus da mensagem (7.2).
    acoes::ligar(ui, &c);
    // O "+" › "Código", a faixa das peças de código e o "Emoji" do campo (7.29, 7.31, 7.28).
    super::codigo_no_campo::ligar(ui, &c);
    // O `tmrVirada` refaz os rótulos do dia na meia-noite (3.8).
    virada::ligar(ui, &c);
    // O `tmrDestaque` apaga o destaque do "Ir para a mensagem" (7.8).
    salto::ligar(ui, &c);
    // O `tmrDetalheStatus` e o painel do detalhe do status no ✓ (7.23).
    super::detalhe_do_status::ligar(ui, &c);
    let embaixo = if na_principal {
        soltar::por_o_chat_embaixo(ui, c.form.id)
    } else {
        Ok(())
    };
    let painel = match embaixo
        .and_then(|()| por_o_avatar(ui, &c))
        // O avatar da dica de quem reagiu (7.3).
        .and_then(|()| reacoes::ligar(ui, &c))
        .and_then(|()| PainelDeEstado::embutir(ui, c.pnlEstadoMensagens.id))
    {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    let vm = ChatViewModel::new(nucleo.clone(), conversa_id);
    // A gravação de voz (4.9), a pesquisa na conversa (8.6), o agendar (7.24) e as marcas das
    // pastas (3.22) guardam o estado por chat (9.6): o da principal e o de cada janela separada.
    if completo {
        // A barra da gravação de voz (4.9), escondida até o "Gravar áudio".
        if let Err(erro) = barra_de_gravacao::preparar(ui, &c, &vm, nucleo) {
            tracing::warn!(%erro, "a barra da gravação não entrou: o chat abre sem gravar");
        }
        // A barra da pesquisa na conversa (8.6), escondida até o "Pesquisar na conversa".
        if let Err(erro) = super::pesquisa::preparar(ui, &c, conversa_id) {
            tracing::warn!(%erro, "a barra da pesquisa não entrou: o chat abre sem pesquisar");
        }
    } else {
        c.btnPesquisar.set_visible(ui, false);
        c.btnGravar.set_visible(ui, false);
    }
    // As câmeras ligadas, para o "Câmera" do "+" (4.24), sem abrir nenhuma.
    camera::ligacao::conferir_as_cameras(ui, nucleo);
    // As permissões do Windows (8.9), para o aviso do gravar, da câmera e do chamar.
    telas::permissoes::conferir(ui);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, estado));
    // A lista que está na tela, para comparar com a que chega.
    let na_tela = Mutex::new(ListaDeMensagens::default());
    ponte.estado(vm.mensagens(), move |ui, mensagens| {
        mostrar_as_mensagens(ui, c, painel, &na_tela, mensagens);
    });
    ponte.eventos(vm.eventos(), move |ui, evento| ao_evento(ui, form, evento));
    if completo {
        // As marcas das pastas nas bolhas da direta (3.22).
        marcas::acompanhar(&mut ponte, nucleo, c, conversa_id);
    }
    // O "Transcrever" de cada áudio segue o repositório e os recursos do servidor (4.13).
    transcricao::acompanhar(&mut ponte, nucleo, c);
    if completo {
        // O relógio das agendadas ao lado do microfone (7.24).
        super::agendadas::acompanhar(ui, &mut ponte, &vm, c);
    }
    // As bolhas das votações seguem o repositório delas (7.15).
    enquete::acompanhar(ui, &mut ponte, nucleo, c);
    // O "Resumir conversa" segue a IA do servidor (7.21).
    super::resumo::ligar_o_botao(&mut ponte, nucleo, c);
    if let Some(progresso) = vm.progresso_dos_envios() {
        ponte.estado(progresso, move |ui, progresso| mostrar_o_progresso(ui, c, progresso));
    }
    ui.with_form::<FrmChat>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    Ok(form)
}

/// O foco no campo de mensagem do chat aberto, se houver (3.19: o painel do grupo fechou).
pub fn focar_o_campo(ui: &mut Ui) {
    if let Some((c, _)) = aberto(ui) {
        ui.set_focus(c.memMensagem.id);
    }
}

/// Uma tecla que nenhum controle usou e subiu até a janela principal (3.19, ENV-12; W
/// `aoTeclarForaDoCampo`, no `MessageInput.vue`, que ouve o `keydown` no documento e deixa de fora
/// o evento já tratado): a letra, o número, o símbolo ou o Espaço digitado fora de um campo de texto
/// vai para o campo de mensagem do chat aberto, no fim. O foco muda aqui, no `key_down`, e o
/// caractere, que a plataforma entrega logo depois (o `text_input`), entra no campo. O Espaço do
/// botão, da linha da lista, da aba e da caixa de marcar não chega aqui: eles o usam. Fica de fora:
/// - o atalho: Ctrl ou Alt sem o outro (o AltGr chega como Ctrl+Alt no Windows e dá texto, como o
///   @) e a tecla Windows, a mesma regra da plataforma para mandar o texto;
/// - o foco num campo de texto, inclusive no próprio campo;
/// - o campo que não recebe o foco: o escondido (outra seção) ou o desabilitado.
///
/// O web confere se o campo está coberto (o `elementFromPoint` no meio dele), porque o modal de
/// lá não segura o `keydown`. Aqui, o menu aberto e o diálogo modal ficam com a tecla antes, e ela
/// não chega à janela. A composição do IME não passa pelo `key_down`: o texto vem pronto, para quem
/// tem o foco.
pub fn levar_a_tecla_ao_campo(ui: &mut Ui, janela: ComponentId, tecla: &KeyEvent) {
    let m = tecla.modifiers;
    let atalho = m.ctrl != m.alt || m.meta;
    let caractere = match tecla.key {
        Key::Char(c) => !c.is_control(),
        Key::Space => true,
        _ => false,
    };
    if atalho || !caractere || ui.wants_text_input(janela) {
        return;
    }
    // O chat da própria janela: o da principal ou o de uma janela separada (9.6).
    let Some((c, _)) = chat_da_janela(ui, janela) else {
        return;
    };
    let campo = c.memMensagem.id;
    if ui.set_focus(campo)
        && let Some(memo) = ui.get_mut::<aylis::controls::Memo>(campo)
    {
        memo.select(usize::MAX, usize::MAX);
    }
}

/// Fecha o chat aberto (o fim da sessão, a conversa que saiu da lista, outra conversa): volta o
/// "Selecione uma conversa.", a lista desmarca a linha, o áudio da conversa para (4.8, ANX-10) e
/// a câmera aberta por ele fecha, desligada (4.24). Os menus da mensagem abertos fecham antes
/// (7.2): na raiz da janela (IR-73), eles não saem com o form. A janela de encaminhar aberta
/// (7.25) fecha sem encaminhar: ela é modal e ficaria por cima do login. O perfil da pessoa da
/// direta (8.8) também.
pub fn fechar(ui: &mut Ui) {
    camera::ligacao::fechar(ui);
    super::encaminhar::fechar(ui);
    // As janelas das agendadas (7.24) também são modais.
    super::agendadas::fechar(ui);
    // O "Quem precisa confirmar" (7.19, 7.26) também.
    super::quem_precisa_confirmar::fechar(ui);
    // O seletor de figurinhas (7.13) também: modal, sem o chat a quem mandar.
    figurinhas::fechar(ui);
    // As janelas da votação (7.15 e 7.16) também.
    enquete::fechar(ui);
    super::nova_votacao::fechar(ui);
    crate::telas::perfil_usuario::ligacao::fechar(ui);
    if let Some((form, conversa_id)) = ui.extension::<ChatAberto>().0.take() {
        soltar_o_chat(ui, form, conversa_id);
    }
    if let Some(principal) = FrmPrincipal::components(ui) {
        // Sem conversa, a zona some, e soltar arquivos não faz nada (4.14).
        principal.zonConversa.set_visible(ui, false);
        principal.estConversa.set_visible(ui, true);
    }
    conversas::ligacao::marcar_a_aberta(ui, None);
}

/// Solta o chat `form` da conversa `conversa_id` (o da principal, pelo [`fechar`], ou o de uma
/// janela separada, 9.6): o áudio dela para, os menus da mensagem fecham e o form sai.
pub(crate) fn soltar_o_chat(ui: &mut Ui, form: ComponentId, conversa_id: i64) {
    // O mesmo áudio pode estar tocando pela outra janela da mesma conversa: só para se ela não
    // continua aberta em outro chat.
    let em_outro = chat_aberto_da_conversa(ui, conversa_id).is_some_and(|outro| outro != form);
    if !em_outro {
        audio::parar_se_for_da_conversa(ui, conversa_id);
    }
    super::privado::fechou(ui, form);
    // As peças de código, o seletor de emoji do campo e a janela de código dele (7.29, 7.31).
    super::codigo_no_campo::fechou(ui, form);
    // O estado por chat da gravação, da pesquisa, do agendar (as janelas modais dele fecham) e
    // das marcas das pastas (9.6).
    super::agendadas::fechou(ui, form);
    barra_de_gravacao::fechou(ui, form);
    super::pesquisa::fechou(ui, form);
    marcas::fechou(ui, form);
    if let Some(c) = FrmChat::components_of(ui, form) {
        acoes::fechar_tudo(ui, &c);
    }
    if ui.contains(form) {
        ui.free(form);
    }
}

/// O avatar do app nos lugares dele (a IDE não conhece a classe): o do cabeçalho e o do modelo da
/// linha de resposta das postagens (3.18), antes de a lista fazer as cópias das linhas. O da
/// resposta fica sobre o `fundo` das respostas, a mesma cor do `avatar_fundo`: o círculo dele é
/// o `superficie` (o `fill` do controle vale por cima da paleta), para não sumir.
fn por_o_avatar(ui: &mut Ui, c: &FrmChatComponents) -> Result<(), aylis::Error> {
    // O avatar novo começa sem foto (o form é novo: a foto que chegar para outro chat não vale
    // para ele).
    ui.extension::<FotoDoCabecalho>().0.remove(&c.form.id);
    let id = ui.create(avatar::CLASSE, Some(c.lytAvatarChat.id))?;
    ui.set_name(id, AVATAR)?;
    let da_resposta = ui.create(avatar::CLASSE, Some(c.lytAvatarResposta.id))?;
    for id in [id, da_resposta] {
        if let Some(base) = ui.control_mut(id) {
            base.set_align(Align::Client);
            base.set_hit_test(false);
        }
    }
    ui.set_prop(da_resposta, "fill", "superficie")?;
    Ok(())
}

/// O que acontece uma vez no chat (a ponte chama, na thread da tela).
fn ao_evento(ui: &mut Ui, form: ComponentId, evento: EventoDoChat) {
    match evento {
        EventoDoChat::Sumiu => {
            if aberto(ui).is_some_and(|(c, _)| c.form.id == form) {
                fechar(ui);
            } else if let Some(s) = separados(ui).into_iter().find(|s| s.chat == form) {
                // A conversa da janela separada sumiu (9.6): a janela fecha.
                telas::janela_conversa::ligacao::fechar(ui, s.janela);
            } else if let Some(e) = embutidos(ui).into_iter().find(|e| e.chat == form) {
                // O grupo da chamada sumiu (saí dele): o painel da chamada ou a janela do chat da
                // ligação soltam o chat (6.24, 6.29).
                telas::chat_da_ligacao::ligacao::sumiu(ui, e);
            }
        }
        EventoDoChat::Erro(texto) => {
            if let Some(c) = FrmChat::components_of(ui, form) {
                faixa::mostrar_erro(ui, c.bnrAvisoChat, &texto);
            }
        }
        EventoDoChat::NaoEnviada(motivo) => {
            if let Some(c) = FrmChat::components_of(ui, form) {
                let texto = motivo.unwrap_or_else(|| aylis::tr("Não foi possível enviar a mensagem."));
                faixa::mostrar_erro(ui, c.bnrErroCampo, &texto);
            }
        }
        EventoDoChat::AnexosRecusados(recusa) => {
            if let Some(c) = FrmChat::components_of(ui, form) {
                faixa::mostrar_erro(ui, c.bnrErroCampo, &texto_da_recusa(&recusa));
            }
        }
        EventoDoChat::GravacaoFalhou => {
            if let Some(c) = FrmChat::components_of(ui, form) {
                faixa::mostrar_erro(ui, c.bnrErroCampo, &aylis::tr("Não foi possível salvar o áudio."));
            }
        }
        EventoDoChat::Aviso { titulo, mensagem } => {
            if let Err(erro) = crate::componentes::dialogos::avisar(ui, titulo, mensagem, |_| {}) {
                tracing::warn!("o aviso do chat não abriu: {erro}");
            }
        }
        // O chat passa para a conversa que recebeu a encaminhada, pelo caminho do clique na lista
        // (a direta que acabou de ser criada já está nela). Depois deste evento: este chat dá
        // lugar ao outro.
        EventoDoChat::Encaminhada(conversa_id) => ui.poster().post(move |ui| {
            let Some(nucleo) = telas::nucleo(ui) else {
                return;
            };
            match telas::principal::ligacao::abrir_a_conversa_da_conta(ui, &nucleo, conversa_id) {
                Ok(true) => {}
                Ok(false) => tracing::debug!(conversa_id, "a conversa da encaminhada não está na lista"),
                Err(erro) => tracing::warn!(conversa_id, "a conversa da encaminhada não abriu: {erro}"),
            }
        }),
        // "Responder no privado" (7.22): o chat passa para a direta, com a mensagem pendente.
        EventoDoChat::NoPrivado {
            conversa_id,
            mensagem_id,
        } => ui
            .poster()
            .post(move |ui| super::privado::abrir_a_direta(ui, form, conversa_id, mensagem_id)),
        // A mensagem do salto já está no banco (7.8): ao meio da lista, agora ou quando a lista
        // com ela chegar.
        EventoDoChat::IrPara(mensagem_id) => salto::chegou(ui, form, mensagem_id),
        // O texto do rascunho voltou (7.18): ao campo, se ele ainda está vazio.
        EventoDoChat::Rascunho(texto) => super::rascunho::restaurar(ui, form, texto),
    }
}

/// O motivo dos arquivos que ficaram de fora da faixa (4.3): os tipos sem a permissão, com os
/// nomes do web (W `NOMES_ANEXO`), e o que passa de 1 GB, com o nome dele (o texto do Kotlin).
pub fn texto_da_recusa(recusa: &RecusaDosAnexos) -> String {
    let mut frases = Vec::new();
    if !recusa.barrados.is_empty() {
        let nomes: Vec<String> = recusa
            .barrados
            .iter()
            .map(|&c| match c {
                codigo::IMAGEM => aylis::tr("imagens"),
                codigo::VIDEO => aylis::tr("vídeos"),
                codigo::AUDIO => aylis::tr("áudios"),
                _ => aylis::tr("arquivos"),
            })
            .collect();
        frases.push(aylis::tr_with(
            "Você não tem permissão para enviar {0}.",
            &[&nomes.join(", ")],
        ));
    }
    if let Some(nome) = &recusa.grande {
        frases.push(aylis::tr_with("{0} passa de 1 GB e não pode ser enviado.", &[nome]));
    }
    frases.join(" ")
}

/// O Enter do campo e o botão de enviar do chat `form` (3.9): o `texto` e os arquivos da faixa
/// (4.3) vão para a fila, o campo fica vazio e a faixa de erro do campo sai (como o `erro` do
/// web). Só espaços, sem arquivo, não vai, e o campo fica como está.
///
/// O envio e a limpeza vão juntos para depois do handler: o campo limpo dispara o `on_change`
/// dele, que, com um handler do form rodando, o Aylis deixaria para depois (o aviso "adiado").
/// Uma segunda tecla antes disso acha o campo (e a faixa) já vazios e não manda de novo.
pub(crate) fn enviar(ui: &mut Ui, form: ComponentId, texto: String) {
    mandar(ui, form, texto, None);
}

/// O "Agendar" da janela "Agendar mensagem" do chat `form` (7.24, FC-514; W `enviarAgendada`): o
/// que está no campo agora vai como no [`enviar`], com o horário `quando`.
pub(crate) fn agendar(ui: &mut Ui, form: ComponentId, quando: time::OffsetDateTime) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let texto = c.memMensagem.text(ui);
    mandar(ui, form, texto, Some(quando));
}

/// O [`enviar`] e o [`agendar`]: com `quando`, a agendada.
fn mandar(ui: &mut Ui, form: ComponentId, texto: String, quando: Option<time::OffsetDateTime>) {
    ui.poster().post(move |ui| {
        let Some(c) = FrmChat::components_of(ui, form) else {
            return;
        };
        let com_anexos = com_o_chat(ui, form, |frm| !frm.data.anexos.is_empty()).unwrap_or(false);
        // A encaminhada do "Responder no privado" (7.22) vai mesmo sem texto.
        let do_privado = super::privado::no_campo(ui, form);
        // As peças de código da faixa (7.31) também vão sem texto.
        let com_codigo = super::codigo_no_campo::no_campo(ui, form);
        if c.memMensagem.text(ui) != texto || (texto.trim().is_empty() && !com_anexos && !do_privado && !com_codigo) {
            return;
        }
        // O atalho que ficou no fim vira emoji (7.29, ENV-02), e as menções escolhidas vão como
        // `@[Nome](id)` (7.11).
        let do_campo = conversa_modelo::atalhos_de_emoji::substituir_atalho_no_fim(&texto);
        let para_o_servidor =
            com_o_chat(ui, form, move |frm| mencoes::para_o_servidor(frm, &do_campo)).unwrap_or(texto);
        // Cada peça de código vira um bloco ``` próprio depois do texto, e a faixa delas esvazia.
        let para_o_servidor = super::codigo_no_campo::juntar_e_esvaziar(ui, form, &para_o_servidor);
        com_o_vm(ui, form, move |vm| match quando {
            Some(quando) => vm.agendar(para_o_servidor, quando),
            None => vm.enviar(para_o_servidor),
        });
        c.memMensagem.set_text(ui, "");
        ui.with_form::<FrmChat>(form, |frm, ui| mencoes::esvaziar(ui, frm));
        c.btnEnviar.set_visible(ui, false);
        faixa::esconder(ui, c.bnrErroCampo);
    });
}

/// O texto do campo mudou: o botão de enviar aparece só com algo para enviar (W `temConteudo`):
/// texto ou arquivo na faixa (`com_anexos`, 4.3).
pub(crate) fn campo_mudou(ui: &mut Ui, c: &FrmChatComponents, com_anexos: bool) {
    // A encaminhada do "Responder no privado" (7.22) também é algo para enviar.
    // As peças de código da faixa (7.31) também.
    let algo = com_anexos
        || super::privado::no_campo(ui, c.form.id)
        || super::codigo_no_campo::no_campo(ui, c.form.id)
        || !c.memMensagem.text(ui).trim().is_empty();
    if c.btnEnviar.visible(ui) != algo {
        c.btnEnviar.set_visible(ui, algo);
    }
    // O "Gravar áudio" fica no lugar dele com o campo vazio (4.9).
    barra_de_gravacao::mostrar_o_botao(ui, c, algo);
    // O "Agendar mensagem" com algo no campo; vazio, o relógio das agendadas (7.24).
    super::agendadas::mostrar_os_botoes(ui, c, algo);
}

/// A faixa de anexos acima do campo (4.3, FC-401, ANX-01; K `FilaAnexos`): um cartão por arquivo,
/// na ordem, que rola de lado; vazia, escondida. Os arquivos ficam no `Data` do form antes de a
/// lista refazer os cartões (o `on_bind` lê de lá); a mesma lista não refaz nada. O botão de
/// enviar acompanha (só arquivos também vão).
fn mostrar_os_anexos(ui: &mut Ui, c: &FrmChatComponents, anexos: Vec<AnexoNoCampo>) {
    let form = c.form.id;
    let quantos = anexos.len();
    let mudou = com_o_chat(ui, form, move |frm| {
        if frm.data.anexos == anexos {
            return false;
        }
        frm.data.anexos = anexos;
        true
    });
    if mudou != Some(true) {
        return;
    }
    c.lytAnexosDoCampo.set_visible(ui, quantos > 0);
    c.lstAnexosDoCampo
        .set_item_count(ui, i64::try_from(quantos).unwrap_or(i64::MAX));
    VirtualList::refresh(ui, c.lstAnexosDoCampo.id);
    campo_mudou(ui, c, quantos > 0);
}

/// Preenche o cartão do arquivo `anexo`, o item `indice` da faixa do campo (o `on_bind` dela): a
/// miniatura da imagem (ou o ícone do tipo, como o Kotlin), o nome, o tamanho legível e o
/// "Remover <nome>". O clique troca a cada preenchimento (o cartão passa a outro arquivo).
pub(crate) fn preencher_o_anexo(ui: &mut Ui, c: &FrmChatComponents, indice: usize, anexo: &AnexoNoCampo) {
    let lista = c.lstAnexosDoCampo.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(miniatura), Some(icone), Some(nome), Some(tamanho), Some(remover)) = (
        parte(c.imgMiniaturaAnexo.id),
        parte(c.icoAnexoDoCampo.id),
        parte(c.lblNomeAnexo.id),
        parte(c.lblTamanhoAnexo.id),
        parte(c.btnRemoverAnexo.id),
    ) else {
        return;
    };
    let com_miniatura = anexo.miniatura.is_some();
    if let Some(imagem) = ui.get_mut::<ImageView>(miniatura) {
        imagem.set_picture(
            anexo
                .miniatura
                .as_ref()
                .map(|jpeg| aylis::core::Image::encoded(jpeg.to_vec())),
        );
    }
    crate::generated::Image { id: miniatura }.set_visible(ui, com_miniatura);
    let icone = Icon { id: icone };
    icone.set_visible(ui, !com_miniatura);
    icone.set_icon(ui, icone_do_anexo(&anexo.anexo));
    Label { id: nome }.set_text(ui, anexo.anexo.nome.as_str());
    Label { id: tamanho }.set_text(ui, formatar_tamanho(anexo.anexo.tamanho));
    let remover = Button { id: remover };
    remover.set_hint(ui, aylis::tr_with("Remover {0}", &[&anexo.anexo.nome]));
    let (form, caminho) = (c.form.id, anexo.anexo.caminho.clone());
    ui.on(remover.id, "on_click", move |ui, _, _| {
        let caminho = caminho.clone();
        com_o_vm(ui, form, move |vm| vm.remover_anexo(&caminho));
    });
}

/// O ícone do arquivo sem miniatura na faixa do campo (K `iconeDoArquivo`): imagem, áudio, vídeo,
/// PDF ou o arquivo genérico.
pub fn icone_do_anexo(anexo: &AnexoLocal) -> &'static str {
    match anexo.tipo {
        TipoConteudo::Imagem => "material:image",
        TipoConteudo::Audio | TipoConteudo::GravacaoAudio => "material:audio_file",
        _ if anexo.eh_video() => "material:play_circle",
        _ if anexo.extensao.eq_ignore_ascii_case("pdf") => "material:picture_as_pdf",
        _ => "material:draft",
    }
}

/// O "Anexar" ("+") do campo (4.24, 7.13, 7.20; W `AnexoPopup.vue`): o menu acima do botão, com os
/// itens que valem agora, na ordem do web: "Arquivo" (algum tipo de anexo), "Câmera" (a permissão
/// de imagem e alguma câmera ligada), "Figurinha" (a permissão de uso `figurinha`; no web ela fica
/// numa aba do seletor de emojis, que o campo ainda não tem), "Votação" (7.16: só no grupo, com a
/// permissão `votacao`) e "Postagem" (só no grupo, com a permissão `postagem`). O "Código" (7.29,
/// sem permissão própria, como no web) está sempre: o "+" abre sempre o menu (até a 7.29, com só o
/// "Arquivo", ia direto ao diálogo) e fica à mostra mesmo sem nenhuma permissão de anexo, postagem,
/// votação ou confirmação (até 2026-11-28 ele sumia, e o "Código" com ele; W `MessageInput.vue`,
/// o botão sem `v-if`). A "Localização" do web entra com a linha dela no `TODO.md`.
pub(crate) fn abrir_o_mais(ui: &mut Ui, c: &FrmChatComponents, estado: &EstadoDoChat) {
    let com_a_camera = camera::mostra_a_camera(
        estado.pode_fotografar,
        estado.pode_gravar_video,
        camera::ligacao::cameras_conhecidas(ui).len(),
    );
    let com_a_figurinha = figurinhas::pode_mandar(ui);
    let com_a_votacao = estado.pode_criar_votacao;
    let com_a_postagem = estado.pode_postar;
    // "Confirmar leitura" (7.19): a permissão `confirmacao`, fora da direta com bot.
    let com_a_confirmacao = estado.acoes.pedir_confirmacao;
    c.mniArquivo.set_visible(ui, estado.pode_anexar);
    c.mniCamera.set_visible(ui, com_a_camera);
    c.mniFigurinha.set_visible(ui, com_a_figurinha);
    c.mniVotacao.set_visible(ui, com_a_votacao);
    c.mniPostagem.set_visible(ui, com_a_postagem);
    c.mniConfirmarLeitura.set_visible(ui, com_a_confirmacao);
    // No canto de cima do botão: o menu abre para cima, porque o campo fica no pé da janela.
    let canto = ui
        .absolute_rect(c.btnAnexar.id)
        .map_or(PointF::ZERO, |r| PointF::new(r.x, r.y));
    aylis::controls::PopupMenu::popup(ui, c.pmnMais.id, canto);
}

/// O "Câmera" do "+": a câmera abre por cima da janela, ligada, e a foto ou o vídeo (ANX-20) vai
/// por este chat. As permissões são conferidas de novo (podem ter mudado com o menu aberto).
pub(crate) fn abrir_a_camera(ui: &mut Ui, vm: &ChatViewModel) {
    let estado = vm.estado();
    let (pode_foto, pode_video) = {
        let estado = estado.borrow();
        (estado.pode_fotografar, estado.pode_gravar_video)
    };
    if !pode_foto && !pode_video {
        return;
    }
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    // O Windows bloqueia a câmera (8.9): o aviso no lugar dela.
    if telas::permissoes::avisar_se_bloqueado(ui, conversa_modelo::permissoes_do_windows::Uso::Fotografar) {
        return;
    }
    if let Err(erro) = camera::ligacao::abrir(ui, &nucleo, vm.enviador_de_capturas(), pode_foto, pode_video) {
        tracing::warn!(%erro, "a câmera não abriu");
    }
}


/// Roda `f` com o ViewModel do chat do form `form` (os handlers e o "Tentar de novo").
pub(crate) fn com_o_vm(ui: &mut Ui, form: ComponentId, f: impl FnOnce(&ChatViewModel) + 'static) {
    ui.with_form::<FrmChat>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            f(&tela.vm);
        }
    });
}

/// Roda `f` com o form do chat `form` e devolve o que ela devolveu (`None`: o form já foi, ou
/// está ocupado com um handler e `f` fica para depois dele).
pub(crate) fn com_o_chat<R: 'static>(
    ui: &mut Ui,
    form: ComponentId,
    f: impl FnOnce(&mut FrmChat) -> R + 'static,
) -> Option<R> {
    let saida = Rc::new(RefCell::new(None));
    let guarda = Rc::clone(&saida);
    ui.with_form::<FrmChat>(form, move |frm, _| {
        *guarda.borrow_mut() = Some(f(frm));
    });
    saida.borrow_mut().take()
}

/// Os chats que já pediram para ver o que está à mostra nesta volta da tela.
#[derive(Default)]
struct OlhadasAgendadas(HashSet<ComponentId>);

/// O chat `form` vê o que está à mostra: os botões de rolagem acompanham a distância do fim (3.15)
/// e as mensagens de outros à mostra vão como vistas (3.10). Depois do handler, quando a lista já
/// pôs as linhas no lugar. Vários pedidos na mesma volta (uma linha nova, a roda, a lista que
/// chegou, a janela que ganhou o foco) viram um só.
///
/// Quem pede: o `on_bind` da lista (uma linha entrou à vista, inclusive rolando pela barra ou pelo
/// teclado, e a lista que chegou, que sempre refaz linhas), a roda sobre a lista, a lista que mudou
/// de tamanho e a janela que voltou. A `VirtualList` não avisa a rolagem em si (IR-38): a linha
/// cortada que fica inteira sem a roda nem linha nova espera o próximo pedido.
pub(crate) fn agendar_a_olhada(ui: &mut Ui, form: ComponentId) {
    if !ui.extension::<OlhadasAgendadas>().0.insert(form) {
        return;
    }
    ui.poster().post(move |ui| {
        ui.extension::<OlhadasAgendadas>().0.remove(&form);
        if let Some(c) = FrmChat::components_of(ui, form) {
            atualizar_a_rolagem(ui, &c);
        }
        marcar_as_vistas(ui, form);
    });
}

/// A janela perdeu o foco (3.15; doc 03 §7.11): com a linha "Últimas" na tela, a próxima mensagem
/// de outra pessoa a leva para cima dela ([`LinhaUltimas::perdeu_o_foco`]).
pub fn perdeu_o_foco(ui: &mut Ui) {
    if let Some((c, _)) = aberto(ui) {
        com_o_chat(ui, c.form.id, |frm| frm.data.ultimas.perdeu_o_foco());
    }
}

/// "Ir para o final" e "Há novas mensagens" (3.15, MSG-05): a lista do chat `form` vai ao fim,
/// sem animação (a `VirtualList` não anima a rolagem, IR-39). Depois do handler do clique: com
/// ele rodando, as linhas novas esperariam para ser preenchidas.
pub(crate) fn ir_ao_fim(ui: &mut Ui, form: ComponentId) {
    ui.poster().post(move |ui| {
        let Some(c) = FrmChat::components_of(ui, form) else {
            return;
        };
        if let Some(ultima) = usize::try_from(c.lstMensagens.item_count(ui))
            .ok()
            .and_then(|n| n.checked_sub(1))
        {
            VirtualList::scroll_to_item(ui, c.lstMensagens.id, ultima, ScrollAlign::End, 0.0);
        }
        agendar_a_olhada(ui, form);
    });
}

/// Quanto falta para o fim da lista do chat ([`distancia_do_fim`]).
fn distancia_da_lista(ui: &Ui, c: &FrmChatComponents) -> f32 {
    let lista = c.lstMensagens.id;
    let Some(ultima) = usize::try_from(c.lstMensagens.item_count(ui))
        .ok()
        .and_then(|n| n.checked_sub(1))
    else {
        return 0.0;
    };
    let Some((inicio, tamanho)) = VirtualList::item_span(ui, lista, ultima) else {
        return 0.0;
    };
    let altura = ui.control(lista).map_or(0.0, |l| l.bounds().height);
    distancia_do_fim(inicio + tamanho, VirtualList::scroll_offset(ui, lista), altura)
}

/// Os botões de rolagem do chat (3.15, MSG-05): "Ir para o final" longe do fim ([`LONGE_DO_FIM`]);
/// "Há novas mensagens" enquanto houver o aviso, que sai com a lista de volta perto do fim
/// ([`PERTO_DO_FIM`]).
fn atualizar_a_rolagem(ui: &mut Ui, c: &FrmChatComponents) {
    let distancia = distancia_da_lista(ui, c);
    let longe = distancia > LONGE_DO_FIM;
    if c.btnIrAoFinal.visible(ui) != longe {
        c.btnIrAoFinal.set_visible(ui, longe);
    }
    let perto = distancia <= PERTO_DO_FIM;
    let novas = com_o_chat(ui, c.form.id, move |frm| {
        if perto {
            frm.data.ha_novas = false;
        }
        frm.data.ha_novas
    });
    if let Some(novas) = novas
        && c.btnNovasMensagens.visible(ui) != novas
    {
        c.btnNovasMensagens.set_visible(ui, novas);
    }
    ajustar_o_chip(ui, c);
}

/// Quantas não lidas a conversa tem agora, pela lista das conversas (o contador do servidor).
fn nao_lidas_da_conversa(ui: &Ui, conversa_id: i64) -> i32 {
    telas::nucleo(ui)
        .and_then(|n| {
            n.conversas()
                .atuais()
                .iter()
                .find(|c| c.id == conversa_id)
                .map(|c| c.nao_lidas)
        })
        .unwrap_or(0)
}

/// A abertura (3.15, MSG-03; W `posicionarEIndicar`), uma vez, com a primeira carga feita e a
/// lista já com o que ela trouxe: com não lidas, a linha "Últimas" vai antes da primeira
/// ([`LinhaUltimas::na_abertura`]) e ela fica no alto da lista, com [`RESPIRO_NO_ALTO`] acima;
/// sem, a lista continua no fim (a `anchor: end`). Daí em diante, o que está à mostra pode ser
/// visto.
fn posicionar_na_abertura(ui: &mut Ui, c: &FrmChatComponents, lista: &[Mensagem], eu: i64) {
    let form = c.form.id;
    let Some((false, conversa_id)) = com_o_chat(ui, form, |frm| {
        (frm.data.posicionou, frm.data.tela.as_ref().map(|t| t.vm.conversa_id()))
    }) else {
        return;
    };
    let nao_lidas = conversa_id.map_or(0, |id| nao_lidas_da_conversa(ui, id));
    let ultimas = LinhaUltimas::na_abertura(lista, eu, nao_lidas);
    com_o_chat(ui, form, move |frm| {
        frm.data.posicionou = true;
        frm.data.ultimas = ultimas;
    });
    let indice = ultimas.antes_de().and_then(|id| lista.iter().position(|m| m.id == id));
    if let Some(indice) = indice {
        let id = c.lstMensagens.id;
        // A linha da primeira não lida ganha a "Últimas" (e cresce): preenchida e medida de novo.
        VirtualList::refresh(ui, id);
        VirtualList::scroll_to_item(ui, id, indice, ScrollAlign::Start, RESPIRO_NO_ALTO);
    }
    agendar_a_olhada(ui, form);
}

/// Chegaram as mensagens do índice `inicio` em diante no fim da lista (3.15, MSG-03 e MSG-05; W o
/// `watch` das mensagens do `MessageList.vue` e do `useScrollManager.ts`). Antes de elas entrarem:
/// a distância do fim e se a pessoa está olhando. A linha "Últimas" segue as regras
/// ([`LinhaUltimas::chegaram`]); a lista vai ao fim, fica ou avisa ([`ao_chegar`]). Antes da
/// abertura, só a minha leva ao fim (as que chegam durante a carga são da abertura).
fn chegaram_no_fim(ui: &mut Ui, c: &FrmChatComponents, m: &MensagensDoChat, inicio: usize, linha: AntesDeChegar) {
    let id = c.lstMensagens.id;
    let quantas = m.lista.len();
    let distancia = distancia_da_lista(ui, c);
    let olhando = telas::olhando_para(ui, id);
    // A primeira linha à vista e onde ela está: para a lista ficar onde está.
    let primeira = VirtualList::visible(ui, id).first().copied().and_then(|i| {
        VirtualList::item_span(ui, id, i).map(|(comeco, _)| (i, comeco - VirtualList::scroll_offset(ui, id)))
    });
    // Com a lista no fim, a `anchor: end` a leva ao novo fim já na entrada delas.
    let deslocamento = VirtualList::scroll_offset(ui, id);
    let novas = m.lista.get(inicio..).unwrap_or_default();
    let minha = m.lista.last().is_some_and(|n| n.remetente_id == m.eu);
    let mut ultimas = linha.ultimas;
    let antiga = ultimas.antes_de();
    let mudou = linha.posicionou && ultimas.chegaram(novas, m.eu, olhando, distancia);
    if mudou {
        com_o_chat(ui, c.form.id, move |frm| frm.data.ultimas = ultimas);
    }
    VirtualList::insert_items(ui, id, inicio, quantas - inicio);
    if mudou && let Some(anterior) = antiga.and_then(|a| m.lista.iter().position(|n| n.id == a)) {
        // A linha que tinha a "Últimas" fica sem ela (e encolhe).
        preencher_a_linha(ui, c, anterior, &m.lista, (m.eu, m.grupo), linha.estado(ultimas));
        VirtualList::invalidate_sizes(ui, id, anterior, 1);
    }
    if !linha.posicionou {
        if minha {
            VirtualList::scroll_to_item(ui, id, quantas - 1, ScrollAlign::End, 0.0);
        }
        return;
    }
    let segura = !minha
        && distancia <= PERTO_DO_FIM
        && a_linha_segura(ui, c, m, (inicio, deslocamento), ultimas, linha.nao_lidas);
    match ao_chegar(minha, distancia, segura) {
        AoChegar::Rolar => VirtualList::scroll_to_item(ui, id, quantas - 1, ScrollAlign::End, 0.0),
        AoChegar::Ficar => {
            if let Some((i, topo)) = primeira {
                VirtualList::scroll_to_item(ui, id, i, ScrollAlign::Start, topo);
            }
        }
        AoChegar::AvisarNovas => {
            com_o_chat(ui, c.form.id, |frm| frm.data.ha_novas = true);
        }
    }
}

/// O que a chegada no fim precisa do form, lido antes de a lista mudar.
struct AntesDeChegar<'a> {
    ultimas: LinhaUltimas,
    posicionou: bool,
    reveladas: &'a HashSet<i64>,
    postagens: &'a EstadoDasPostagens,
    /// As não lidas da conversa (a linha "Últimas" só segura a lista com não lidas).
    nao_lidas: i32,
}

impl<'a> AntesDeChegar<'a> {
    fn estado(&self, ultimas: LinhaUltimas) -> EstadoDasLinhas<'a> {
        EstadoDasLinhas {
            reveladas: self.reveladas,
            ultimas: ultimas.antes_de(),
            postagens: self.postagens,
        }
    }
}

/// A linha "Últimas" segura a lista onde está ([`a_ultimas_segura`]): ela ainda conta (a conversa
/// tem não lidas), estava à mostra com a lista rolada `deslocamento` (antes de as novas entrarem)
/// e a lista no fim a tiraria da tela. As que chegaram (do índice `inicio` em diante, até
/// [`MEDIR_AO_CHEGAR`]) são medidas antes (até lá, a altura delas é a estimada), para o fim do
/// conteúdo ser o de verdade.
fn a_linha_segura(
    ui: &mut Ui,
    c: &FrmChatComponents,
    m: &MensagensDoChat,
    (inicio, deslocamento): (usize, f32),
    ultimas: LinhaUltimas,
    nao_lidas: i32,
) -> bool {
    let id = c.lstMensagens.id;
    let Some(indice) = ultimas
        .antes_de()
        .filter(|_| nao_lidas > 0)
        .and_then(|a| m.lista.iter().position(|n| n.id == a))
    else {
        return false;
    };
    let quantas = m.lista.len();
    for i in inicio.max(quantas.saturating_sub(MEDIR_AO_CHEGAR))..quantas {
        VirtualList::measure_item(ui, id, i, 0.0);
    }
    let (Some((comeco, _)), Some((ultima, tamanho))) = (
        VirtualList::item_span(ui, id, indice),
        VirtualList::item_span(ui, id, quantas - 1),
    ) else {
        return false;
    };
    let topo = comeco + topo_das_ultimas(ui, c, indice);
    let altura = ui.control(id).map_or(0.0, |l| l.bounds().height);
    a_ultimas_segura(topo, deslocamento, ultima + tamanho, altura)
}

/// Onde a "Últimas" começa dentro da linha do item `indice`: depois do padding da linha e do
/// separador de dia, quando ele aparece. Pelas medidas do form, não pelo `bounds`: a linha que
/// acabou de ser preenchida ainda não passou pelo layout.
fn topo_das_ultimas(ui: &Ui, c: &FrmChatComponents, indice: usize) -> f32 {
    let lista = c.lstMensagens.id;
    let da_linha = ui.control(c.pnlMensagem.id).map_or(0.0, |cb| cb.padding().top);
    let dia = VirtualList::part(ui, lista, indice, c.lytDia.id)
        .and_then(|p| ui.control(p))
        .filter(|cb| cb.visible())
        .map_or(0.0, |cb| cb.height() + cb.margins().vertical());
    da_linha + dia
}

/// Com a pessoa olhando ([`telas::olhando_para`]: a janela com o foco, não minimizada, o chat à
/// mostra), as mensagens com o fim à mostra ([`fim_a_mostra`]) que ainda não foram vistas
/// ([`a_marcar_como_vista`]) vão ao ViewModel, e as postagens à mostra com respostas não lidas
/// ([`PostagemAMostra::da`], 3.12) também. Minimizada, sem foco ou na bandeja, nada vai. Antes da
/// abertura pôr a lista no lugar (3.15), também não: a linha "Últimas" é decidida com as não lidas
///
/// Na mesma olhada, as minhas com reação de outra pessoa que têm algum pedaço à mostra
/// ([`algo_a_mostra`], [`reacao_a_avisar`]) concluem a atividade da reação (ATV-05; W
/// `validarMensagensCompletamenteVisiveis`, o `reacoesVistas`): o repositório manda cada uma uma
/// vez por quantidade de reações.
/// de antes.
fn marcar_as_vistas(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.lstMensagens.id;
    if !telas::olhando_para(ui, lista) || com_o_chat(ui, form, |frm| frm.data.posicionou) != Some(true) {
        return;
    }
    let altura = ui.control(lista).map_or(0.0, |l| l.bounds().height);
    let deslocamento = VirtualList::scroll_offset(ui, lista);
    let posicoes: Vec<(usize, f32, f32)> = VirtualList::visible(ui, lista)
        .into_iter()
        .filter_map(|i| {
            VirtualList::item_span(ui, lista, i).map(|(inicio, tamanho)| (i, inicio - deslocamento, tamanho))
        })
        .collect();
    let a_mostra: Vec<usize> = posicoes
        .iter()
        .filter(|&&(_, topo, tamanho)| fim_a_mostra(topo, tamanho, altura))
        .map(|&(i, _, _)| i)
        .collect();
    let com_algo: Vec<usize> = posicoes
        .iter()
        .filter(|&&(_, topo, tamanho)| algo_a_mostra(topo, tamanho, altura))
        .map(|&(i, _, _)| i)
        .collect();
    if com_algo.is_empty() {
        return;
    }
    ui.with_form::<FrmChat>(form, move |frm, _| {
        let reacoes: Vec<(i64, i64)> = com_algo
            .iter()
            .filter_map(|&i| frm.data.mensagens.get(i))
            .filter_map(|m| reacao_a_avisar(m, eu))
            .collect();
        let eu = frm.data.eu;
        if let Some(tela) = &frm.data.tela {
            tela.vm.avisar_reacoes_vistas(reacoes);
        }
        let linhas = || a_mostra.iter().filter_map(|&i| frm.data.mensagens.get(i));
        let ids: Vec<i64> = linhas().filter(|m| a_marcar_como_vista(m, eu)).map(|m| m.id).collect();
        // A postagem à mostra com respostas não lidas (3.12): as respostas, fora do fluxo.
        let postagens: Vec<PostagemAMostra> = linhas().filter_map(PostagemAMostra::da).collect();
        if let Some(tela) = &frm.data.tela {
            tela.vm.marcar_vistas(ids);
            tela.vm.visualizar_postagens(postagens);
        }
    });
}

/// As mensagens na tela (a ponte chama, na thread da tela): o painel de estado com a lista vazia,
/// a pílula do topo e a lista, que recebe só o que mudou.
fn mostrar_as_mensagens(
    ui: &mut Ui,
    c: FrmChatComponents,
    painel: PainelDeEstado,
    na_tela: &Mutex<ListaDeMensagens>,
    m: MensagensDoChat,
) {
    let form = c.form.id;
    let vazia = m.lista.is_empty();
    match (&m.falha, m.carregando) {
        (Some(falha), _) if vazia => {
            let tentar: TentarDeNovo =
                std::rc::Rc::new(move |ui: &mut Ui| com_o_vm(ui, form, ChatViewModel::tentar_de_novo));
            painel.erro(ui, falha, Some(tentar));
        }
        (_, true) if vazia => painel.carregando(ui, &aylis::tr("Carregando mensagens")),
        _ => painel.esconder(ui),
    }
    c.pnlEstadoMensagens.set_visible(ui, painel.visivel(ui));
    // A pílula do topo: carregando as anteriores, ou o "Tentar de novo" quando não vieram.
    let falharam = m.anteriores_falharam && !m.carregando_anteriores;
    c.lytAnteriores
        .set_visible(ui, !vazia && (m.carregando_anteriores || falharam));
    c.actAnteriores.set_visible(ui, m.carregando_anteriores);
    c.actAnteriores.set_active(ui, m.carregando_anteriores);
    c.lblAnteriores.set_visible(ui, m.carregando_anteriores);
    c.btnAnteriores.set_visible(ui, falharam);

    // As respostas das postagens antes da lista (3.18): a lista nova é preenchida com elas (a
    // minha que foi sai da fila junto com a postagem relida).
    let (locais, todas) = (Arc::clone(&m.respostas_locais), Arc::clone(&m.todas_as_respostas));
    let postagens = com_o_chat(ui, form, move |frm| {
        frm.data.postagens.trocar_as_respostas(locais, todas)
    });
    let trocou = {
        let mut guarda = na_tela.lock().unwrap_or_else(PoisonError::into_inner);
        (!Arc::ptr_eq(&guarda, &m.lista)).then(|| std::mem::replace(&mut *guarda, Arc::clone(&m.lista)))
    };
    if let Some(antiga) = trocou {
        aplicar_a_lista(ui, &c, &antiga, &m);
    }
    repreencher_as_postagens(ui, &c, &postagens.unwrap_or_default());
    // A primeira carga feita (a lista vazia que falhou espera o "Tentar de novo").
    if m.carregou && m.falha.is_none() {
        posicionar_na_abertura(ui, &c, &m.lista, m.eu);
    }
    // A mensagem do "Ir para a mensagem" que esperava a lista (7.8).
    salto::depois_da_lista(ui, &c);
    // Os botões de rolagem e as vistas, com a lista no lugar.
    agendar_a_olhada(ui, form);
    ui.invalidate();
}

/// A lista nova na `lstMensagens`, que recebe só o que mudou desde a `antiga`: as anteriores no
/// topo, as que chegaram no fim ([`chegaram_no_fim`]), o conteúdo que mudou; outra lista, inteira.
fn aplicar_a_lista(ui: &mut Ui, c: &FrmChatComponents, antiga: &[Mensagem], m: &MensagensDoChat) {
    let form = c.form.id;
    let mudanca = comparar_listas(antiga, &m.lista);
    let (lista, eu, grupo, quantas) = (Arc::clone(&m.lista), m.eu, m.grupo, m.lista.len());
    // As mensagens no form antes de a lista refazer as linhas (o `on_bind` lê de lá).
    let (reveladas, ultimas, posicionou, conversa_id, postagens) = com_o_chat(ui, form, move |frm| {
        frm.data.mensagens = lista;
        frm.data.eu = eu;
        frm.data.grupo = grupo;
        (
            frm.data.reveladas.clone(),
            frm.data.ultimas,
            frm.data.posicionou,
            frm.data.tela.as_ref().map(|t| t.vm.conversa_id()),
            frm.data.postagens.clone(),
        )
    })
    .unwrap_or_default();
    let antes_de_chegar = |ui: &Ui| AntesDeChegar {
        ultimas,
        posicionou,
        reveladas: &reveladas,
        postagens: &postagens,
        nao_lidas: conversa_id.map_or(0, |id| nao_lidas_da_conversa(ui, id)),
    };
    let id = c.lstMensagens.id;
    match mudanca {
        MudancaNaLista::Pontas {
            antes,
            depois,
            conteudo,
        } => {
            if antes > 0 {
                // A que era a primeira pode perder o separador e o nome: a de antes dela agora é
                // do mesmo dia (ou de quem mandou). A linha é preenchida e medida de novo, e
                // encolhe por cima. A lista deixaria o topo dela no mesmo pixel, e a bolha subiria;
                // fica no lugar a linha de baixo (e com ela a bolha e o resto da tela).
                let de_baixo = (antiga.len() > 1)
                    .then(|| VirtualList::item_span(ui, id, 1))
                    .flatten()
                    .map(|(inicio, _)| inicio - VirtualList::scroll_offset(ui, id));
                VirtualList::insert_items(ui, id, 0, antes);
                let estado = EstadoDasLinhas {
                    reveladas: &reveladas,
                    ultimas: ultimas.antes_de(),
                    postagens: &postagens,
                };
                preencher_a_linha(ui, c, antes, &m.lista, (eu, grupo), estado);
                VirtualList::invalidate_sizes(ui, id, antes, 1);
                if let Some(distancia) = de_baixo {
                    VirtualList::scroll_to_item(ui, id, antes + 1, ScrollAlign::Start, distancia);
                }
            }
            if depois > 0 {
                let linha = antes_de_chegar(ui);
                chegaram_no_fim(ui, c, m, antiga.len() + antes, linha);
            }
            if conteudo {
                VirtualList::refresh(ui, id);
            }
        }
        // A primeira mensagem da conversa vazia (depois da abertura): chegou no fim.
        MudancaNaLista::Outra if antiga.is_empty() && posicionou => {
            let linha = antes_de_chegar(ui);
            chegaram_no_fim(ui, c, m, 0, linha);
        }
        MudancaNaLista::Outra => {
            c.lstMensagens
                .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
            VirtualList::refresh(ui, id);
        }
    }
}

/// Preenche a linha do item `indice` de `lista` (o `on_bind` da `lstMensagens`): o que vai antes
/// da bolha (o separador de dia, a linha "Últimas" de 3.15, o espaço e o nome no grupo; 3.8) e a
/// bolha.
pub(crate) fn preencher_a_linha(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    lista: &[Mensagem],
    (eu, grupo): (i64, bool),
    estado: EstadoDasLinhas<'_>,
) {
    let (Some(mensagem), Some(arranjo)) = (
        lista.get(indice),
        arranjo_da_linha(lista, indice, eu, grupo, conversa_registro::fuso_local),
    ) else {
        return;
    };
    // O botão de ações volta depois, na linha sob o mouse (7.2).
    acoes::preencher(ui, c, indice);
    // As reações embaixo da bolha (7.3); a oculta fica sem.
    reacoes::preencher(ui, c, indice, mensagem, eu);
    // A confirmação de leitura, antes das reações, na mesma linha (7.19).
    confirmacao::preencher(ui, c, indice, mensagem, eu);
    let ultimas = estado.ultimas == Some(mensagem.id);
    if classificar_mensagem(mensagem) == TipoExibicao::Postagem {
        // O cartão diz de quem é a postagem (W `BolhaPostagem.vue`): o nome não vai acima dele.
        let arranjo = ArranjoDaLinha {
            remetente: false,
            ..arranjo
        };
        preencher_o_arranjo(ui, c, indice, mensagem, arranjo, ultimas);
        preencher_o_cartao(ui, c, indice, mensagem, eu, estado.postagens);
        marcas::preencher(ui, c, indice, &[], false, 0.0);
    } else {
        preencher_o_arranjo(ui, c, indice, mensagem, arranjo, ultimas);
        preencher_a_bolha(ui, c, indice, mensagem, eu, estado.reveladas.contains(&mensagem.id));
    }
}

/// O separador de dia ("Hoje", "Ontem" ou a data, numa pílula da largura do texto), a linha
/// "Últimas" (com `ultimas`), o espaço a mais quando muda o remetente e o nome dele, na linha do
/// item `indice`.
fn preencher_o_arranjo(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    arranjo: ArranjoDaLinha,
    ultimas: bool,
) {
    let lista = c.lstMensagens.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(dia), Some(pilula), Some(rotulo), Some(linha_ultimas), Some(vao), Some(remetente)) = (
        parte(c.lytDia.id),
        parte(c.pnlDia.id),
        parte(c.lblDia.id),
        parte(c.lytUltimas.id),
        parte(c.lytVaoRemetente.id),
        parte(c.lblRemetente.id),
    ) else {
        return;
    };
    Layout { id: linha_ultimas }.set_visible(ui, ultimas);
    Layout { id: dia }.set_visible(ui, arranjo.dia.is_some());
    if let Some(data) = arranjo.dia {
        // O dia de hoje pelo relógio da tela (o `tmrVirada` refaz as linhas quando ele vira, 3.8).
        let hoje = virada::hoje(ui);
        let rotulo = Label { id: rotulo };
        rotulo.set_text(
            ui,
            match rotulo_dia(data, hoje) {
                RotuloDia::Hoje => aylis::tr("Hoje"),
                RotuloDia::Ontem => aylis::tr("Ontem"),
                RotuloDia::Data(data) => formatar_dia(data),
            },
        );
        let largura = largura_do_rotulo(ui, rotulo) + folga_horizontal(ui, pilula) + 2.0;
        Panel { id: pilula }.set_width(ui, f64::from(largura.ceil()));
    }
    Layout { id: vao }.set_visible(ui, arranjo.mudou_remetente);
    let remetente = Label { id: remetente };
    remetente.set_visible(ui, arranjo.remetente);
    remetente.set_text(
        ui,
        if arranjo.remetente {
            mensagem.remetente.clone()
        } else {
            String::new()
        },
    );
}

/// Preenche a linha do item `indice` com `mensagem` (o `on_bind` da `lstMensagens`): a bolha do
/// lado de quem mandou, com o texto no `Markdown` (escapado: W1; [`super::markdown_da_bolha`]) e
/// a largura do texto até [`LARGURA_DA_BOLHA`] da linha. A oculta (3.6) usa a bolha dela, com o
/// conteúdo à mostra quando `revelada`; a chamada (3.7), a dela; a só de emojis (3.20), a dela.
pub(crate) fn preencher_a_bolha(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    eu: i64,
    revelada: bool,
) {
    let lista = c.lstMensagens.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let minha = mensagem.remetente_id == eu;
    let oculta = mensagem.oculta();
    let chamada = bolha_de_chamada(mensagem);
    let tipo = classificar_mensagem(mensagem);
    let emoji = tipo == TipoExibicao::Emoji;
    // A imagem sozinha tem a bolha dela (4.7).
    let imagem = tipo == TipoExibicao::Imagem;
    // A figurinha sozinha também (7.13).
    let figurinha = tipo == TipoExibicao::Figurinha;
    // A votação, no lugar do marcador da 3.14 (7.15).
    let votacao = tipo == TipoExibicao::Enquete;
    // Só a bolha do tipo e do lado da mensagem fica à mostra (o cartão da postagem também sai).
    let (propria, outra) = if chamada.is_some() {
        (c.pnlChamadaPropria.id, c.pnlChamadaOutro.id)
    } else if oculta {
        (c.pnlOcultaPropria.id, c.pnlOcultaOutro.id)
    } else if emoji {
        (c.pnlEmojiPropria.id, c.pnlEmojiOutro.id)
    } else if figurinha {
        (c.pnlFigurinhaPropria.id, c.pnlFigurinhaOutro.id)
    } else if imagem {
        (c.pnlImagemPropria.id, c.pnlImagemOutro.id)
    } else if votacao {
        (c.pnlEnquetePropria.id, c.pnlEnqueteOutro.id)
    } else {
        (c.pnlBolhaPropria.id, c.pnlBolhaOutro.id)
    };
    let escolhida = if minha { propria } else { outra };
    let mut bolha = None;
    for modelo in bolhas_da_linha(c).into_iter().chain([c.pnlPostagem.id]) {
        let Some(id) = parte(ui, modelo) else {
            return;
        };
        let mostrar = modelo == escolhida;
        Panel { id }.set_visible(ui, mostrar);
        if mostrar {
            bolha = Some(Panel { id });
        }
    }
    let Some(bolha) = bolha else {
        return;
    };
    preencher_a_falha(ui, c, indice, mensagem, minha);
    let Some(coluna) = preencher_o_status(ui, c, indice, coluna_do_status(mensagem, minha, chamada.is_some())) else {
        return;
    };
    // A largura: a do conteúdo mais o padding da bolha, até a máxima (o texto quebra nela). O
    // `auto_size` da bolha dá a altura, não a largura. A de chamada fica entre as larguras dela. Na
    // minha, a coluna do status sai da máxima: as duas juntas ficam na mesma fração da linha (o
    // `max-w` do web vale para a bolha com o status).
    let disponivel = VirtualList::item_extent(ui, lista) - folga_horizontal(ui, c.pnlMensagem.id);
    let maxima = ((disponivel * LARGURA_DA_BOLHA).floor() - coluna).max(1.0);
    // Onde a hora ao lado do conteúdo ainda cabe (a folga de arredondamento da largura, 2).
    let cabe = maxima - folga_horizontal(ui, bolha.id) - 2.0;
    let hora = hora_da_mensagem(mensagem, conversa_registro::fuso_local);
    let mut limites = (0.0, f32::MAX);
    let do_conteudo = if let Some(chamada) = &chamada {
        let Some(pecas) = PecasDaChamada::da_linha(ui, c, indice, minha) else {
            return;
        };
        limites = (LARGURA_MINIMA_DA_CHAMADA, LARGURA_MAXIMA_DA_CHAMADA);
        let conteudo = preencher_a_chamada(ui, &pecas, &mensagem.remetente, chamada);
        // "Ligar de novo" (6.6): o clique na bolha liga nesta conversa, com o tipo dela.
        ligar_pela_bolha(ui, c.form.id, bolha, chamada.tipo);
        // "Ver chat da chamada" (6.29), embaixo dos textos.
        // Expandido, o chat da ligação dentro da bolha, que fica na largura máxima.
        let ver_chat = ligar_o_ver_chat(ui, c, &pecas, mensagem.id, chat_da_ligacao(mensagem));
        if ver_chat == f32::MAX {
            limites.1 = f32::MAX;
        }
        // A hora embaixo, à direita (W `BolhaChamada`).
        pecas.hora.set_text(ui, &hora);
        conteudo.max(largura_do_rotulo(ui, pecas.hora)).max(ver_chat)
    } else if oculta {
        let Some(pecas) = PecasDaOculta::da_linha(ui, c, indice, minha) else {
            return;
        };
        // O clique e a tecla trocam a cada preenchimento (a linha passa a outra mensagem).
        let (form, mensagem_id, painel) = (c.form.id, mensagem.id, bolha.id);
        ui.on(painel, "on_click", move |ui, _, _| {
            alternar_a_oculta(ui, form, painel, mensagem_id)
        });
        ui.on(painel, "on_key_down", move |ui, _, args| {
            teclado_na_oculta(ui, form, painel, mensagem_id, args)
        });
        // O texto revelado recebe o mouse: o *link* abre e não oculta (3.16; W
        // `BolhaExcluida.vue`, o `CONTROLES`), e o clique fora dele oculta, como o da bolha. O
        // `on_link` chega antes do `on_click` do mesmo clique (os dois vão para a fila de eventos,
        // nessa ordem); o botão que desce zera a marca (o `on_link` sem o clique depois, como o
        // do toque longo, não a deixa presa).
        let no_link = Rc::new(Cell::new(false));
        let texto = pecas.conteudo.id;
        ui.on(texto, "on_pointer_down", {
            let no_link = Rc::clone(&no_link);
            move |_, _, _| no_link.set(false)
        });
        ui.on(texto, "on_link", {
            let no_link = Rc::clone(&no_link);
            move |ui, _, args| {
                no_link.set(true);
                abrir_o_link(ui, args);
            }
        });
        ui.on(texto, "on_click", move |ui, _, _| {
            if !no_link.replace(false) {
                alternar_a_oculta(ui, form, painel, mensagem_id);
            }
        });
        // A votação revelada mostra o resumo (7.15; W EnqueteResumo.vue).
        let partes = if revelada {
            enquete::partes_da_oculta(ui, c.form.id, mensagem).unwrap_or_else(|| partes_do_conteudo(mensagem))
        } else {
            Vec::new()
        };
        let conteudo = preencher_a_oculta(ui, &pecas, &partes, revelada);
        // Fechada, a hora vai ao lado do "Mensagem oculta"; revelada, embaixo do conteúdo.
        por_a_hora(ui, pecas.hora, &hora, conteudo, !revelada, cabe)
    } else if emoji {
        let Some(pecas) = PecasDoEmoji::da_linha(ui, c, indice, minha) else {
            return;
        };
        preencher_o_emoji(ui, &pecas, mensagem, &hora)
    } else if figurinha {
        let Some(pecas) = figurinhas::PecasDaFigurinha::da_linha(ui, c, indice, minha) else {
            return;
        };
        figurinhas::preencher_a_bolha(ui, &pecas, mensagem, &hora)
    } else if imagem {
        // A bolha da imagem tem a largura da imagem com a moldura (4.7).
        let Some(largura) = miniaturas::preencher_a_imagem_sozinha(ui, c, indice, mensagem, minha, &hora, maxima)
        else {
            return;
        };
        limites = (largura, largura);
        0.0
    } else if votacao {
        // A bolha da votação tem a largura do web (7.15).
        let Some(largura) = enquete::preencher_a_bolha(ui, c, indice, mensagem, minha, &hora, maxima) else {
            return;
        };
        limites = (largura, largura);
        0.0
    } else {
        let (modelo, modelo_antes, modelo_da_hora) = if minha {
            (c.mdTextoPropria.id, c.mdTextoAntesPropria.id, c.lblHoraPropria.id)
        } else {
            (c.mdTextoOutro.id, c.mdTextoAntesOutro.id, c.lblHoraOutro.id)
        };
        let (Some(id), Some(id_antes), Some(hora_id)) =
            (parte(ui, modelo), parte(ui, modelo_antes), parte(ui, modelo_da_hora))
        else {
            return;
        };
        // A citação (7.4, 7.7), em cima do conteúdo; sempre, para a linha que passou a outra
        // mensagem esconder a da de antes.
        let citacao = citacao::preencher(ui, c, indice, mensagem, minha, cabe);
        // Embaixo dela, só o que é da própria mensagem (7.7, 7.25; W `conteudosProprios`, K
        // `separarConteudosDaCitacao`): a encaminhada não repete a cópia do que a citação mostra.
        // Sem nada próprio, a bolha fica com a citação e a hora (nunca o marcador do vazio).
        let com_citacao = citacao::citada_por(mensagem).is_some();
        let so_a_propria;
        let mensagem = if com_citacao {
            so_a_propria = Mensagem {
                conteudos: separar_conteudos_da_citacao(mensagem).proprios,
                ..mensagem.clone()
            };
            &so_a_propria
        } else {
            mensagem
        };
        let sem_proprios = com_citacao && mensagem.conteudos.is_empty();
        // Os áudios (4.8), cada um com o player e a hora dele (W `BolhaPadrao.vue`, que também põe
        // a hora no player e embaixo da bolha); a bolha só de áudio não leva o texto nem a hora
        // dela (o `somenteAudio` do web).
        let audios = audio::preencher(ui, c, indice, mensagem, minha, &hora, cabe);
        let so_audio = audios > 0.0 && audio::so_de_audio(mensagem);
        let rotulo = Label { id: hora_id };
        rotulo.set_visible(ui, !so_audio);
        // O texto embaixo dos áudios ou, quando vem antes deles, em cima (o web mostra os conteúdos
        // na ordem): o `Markdown` de cima, antes do lugar dos áudios, e o de baixo; o outro sai da
        // bolha. Depois, as imagens e os arquivos (4.7, 4.10); sem texto, os dois saem. Cada tipo
        // só aparece no lugar dele: o áudio não vira o marcador do texto nem peça.
        let (partes, pecas) = if so_audio || sem_proprios {
            (Vec::new(), Vec::new())
        } else if audios > 0.0 {
            midia::bolha_na_ordem(&audio::sem_os_audios(mensagem))
        } else {
            // Na ordem do `ordem` (o web intercala): o texto depois de uma peça vai entre as peças.
            midia::bolha_na_ordem(mensagem)
        };
        let antes = audios > 0.0 && texto_antes_dos_audios(mensagem);
        let (usado, outro) = if antes { (id_antes, id) } else { (id, id_antes) };
        let outro = Markdown { id: outro };
        outro.set_visible(ui, false);
        outro.set_text(ui, String::new());
        let texto = Markdown { id: usado };
        texto.set_visible(ui, !partes.is_empty());
        // O Shift+F10 no texto (com o foco do clique nele) abre o menu da mensagem (7.2).
        acoes::ligar_o_teclado(ui, c.form.id, id);
        acoes::ligar_o_teclado(ui, c.form.id, id_antes);
        let conteudo = if partes.is_empty() {
            texto.set_text(ui, String::new());
            0.0
        } else {
            preencher_o_texto(ui, texto, &partes)
        };
        // Sempre, para a linha que passou a outra mensagem esconder as peças da de antes.
        let conteudo = conteudo.max(miniaturas::preencher_as_pecas(
            ui, c, indice, mensagem, minha, &pecas, cabe,
        ));
        let conteudo = if so_audio {
            audios
        } else {
            // O texto curto (uma linha, até 60) leva a hora ao lado (W `BolhaTextoCurto`, K `TextoCurto`).
            let curta = tipo == TipoExibicao::TextoCurto;
            por_a_hora(ui, rotulo, &hora, conteudo, curta, cabe).max(audios)
        };
        conteudo.max(citacao)
    };
    let (minima, teto) = limites;
    let largura = (do_conteudo + folga_horizontal(ui, bolha.id) + 2.0)
        .ceil()
        .clamp(minima, teto)
        .min(maxima);
    bolha.set_width(ui, f64::from(largura));
    // As bolinhas das pastas (3.22): na minha, atrás do status; na de outra pessoa, depois da bolha.
    marcas::preencher(ui, c, indice, &mensagem.pastas, minha, largura);
}

/// A linha "Não enviada" embaixo da minha que falhou (3.9; K `Bolhas.kt`), com o "Reenviar" e o
/// "Apagar" dela. Os cliques trocam a cada preenchimento (a linha passa a outra mensagem).
fn preencher_a_falha(ui: &mut Ui, c: &FrmChatComponents, indice: usize, mensagem: &Mensagem, minha: bool) {
    let lista = c.lstMensagens.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(linha), Some(reenviar), Some(apagar)) = (
        parte(c.lytFalhaPropria.id),
        parte(c.btnReenviarPropria.id),
        parte(c.btnApagarPropria.id),
    ) else {
        return;
    };
    let falhou = minha && mensagem.falhou;
    Layout { id: linha }.set_visible(ui, falhou);
    if !falhou {
        return;
    }
    let (form, id_local) = (c.form.id, mensagem.id);
    ui.on(reenviar, "on_click", move |ui, _, _| {
        com_o_vm(ui, form, move |vm| vm.reenviar(id_local));
    });
    ui.on(apagar, "on_click", move |ui, _, _| {
        com_o_vm(ui, form, move |vm| vm.apagar(id_local));
    });
}

/// A barra do envio embaixo da minha com anexos (4.2, FC-400; W `UploadIndicador.vue`), na linha
/// do item `indice`: a fração que já subiu e o número em por cento, enquanto a fila sobe os
/// arquivos dela (`fracao`); sem, escondida. Fica fora da bolha, como a linha "Não enviada".
pub(crate) fn preencher_o_envio(ui: &mut Ui, c: &FrmChatComponents, indice: usize, fracao: Option<f32>) {
    let lista = c.lstMensagens.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(linha), Some(numero), Some(barra)) = (
        parte(c.lytEnvioPropria.id),
        parte(c.lblEnvioPropria.id),
        parte(c.prgEnvioPropria.id),
    ) else {
        return;
    };
    Layout { id: linha }.set_visible(ui, fracao.is_some());
    if let Some(fracao) = fracao {
        let por_cento = por_cento_do_envio(fracao);
        Label { id: numero }.set_text(ui, format!("{por_cento}%"));
        ProgressBar { id: barra }.set_value(ui, f64::from(por_cento));
    }
}

/// A fila mudou a fração de alguma das minhas com anexos (4.2): o `Data` do form guarda a nova
/// (o `on_bind` lê de lá), e as linhas à vista das que mudaram são preenchidas de novo. A que
/// ganhou ou perdeu a barra muda de altura: a lista mede de novo só ela.
fn mostrar_o_progresso(ui: &mut Ui, c: FrmChatComponents, progresso: ProgressoDosEnvios) {
    ui.with_form::<FrmChat>(c.form.id, move |frm, ui| {
        let antes = std::mem::replace(&mut frm.data.progresso, progresso);
        let agora = &frm.data.progresso;
        let mudaram = antes
            .keys()
            .chain(agora.keys())
            .filter(|id| antes.get(id) != agora.get(id))
            .copied()
            .collect::<HashSet<i64>>();
        let lista = c.lstMensagens.id;
        for id in mudaram {
            // As minhas na fila ficam no fim da lista.
            let Some(indice) = frm.data.mensagens.iter().rposition(|m| m.id == id) else {
                continue;
            };
            preencher_o_envio(ui, &c, indice, agora.get(&id).copied());
            if antes.contains_key(&id) != agora.contains_key(&id) {
                VirtualList::invalidate_sizes(ui, lista, indice, 1);
            }
        }
        ui.invalidate();
    });
}

/// A linha da minha, com a coluna do status à direita da bolha (3.11, MSG-08; W `MessageBubble.vue`,
/// K `IconeStatus`). Os cinco ícones estão no form, cada um com o desenho e a cor dele; aqui só
/// fica à mostra o do status (nenhum na de chamada). Devolve a largura que a coluna toma da linha
/// (zero na de outra pessoa), ou `None` sem as peças.
fn preencher_o_status(ui: &mut Ui, c: &FrmChatComponents, indice: usize, coluna: ColunaDoStatus) -> Option<f32> {
    let lista = c.lstMensagens.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (linha, status) = (parte(c.lytLinhaPropria.id)?, parte(c.lytStatusPropria.id)?);
    let icones = [
        (parte(c.icoEnviando.id)?, StatusEntrega::Enviando),
        (parte(c.icoEnviada.id)?, StatusEntrega::Enviada),
        (parte(c.icoEntregue.id)?, StatusEntrega::Entregue),
        (parte(c.icoLida.id)?, StatusEntrega::Lida),
        (parte(c.icoFalhou.id)?, StatusEntrega::Falhou),
    ];
    let minha = coluna != ColunaDoStatus::Nenhuma;
    Layout { id: linha }.set_visible(ui, minha);
    for (id, deste) in icones {
        Icon { id }.set_visible(ui, coluna == ColunaDoStatus::Icone(deste));
    }
    let largura = ui
        .control(status)
        .map_or(0.0, |cb| cb.width() + cb.margins().horizontal());
    Some(if minha { largura } else { 0.0 })
}

/// "Ligar de novo" na bolha da ligação (6.6, FC-705; K `Bolhas.kt`, o `clickable { aoLigar(tipo) }`):
/// o clique liga nesta conversa com o tipo da bolha, quando o cabeçalho deixa (a permissão do tipo,
/// e nunca para um bot). O clique troca a cada preenchimento (a linha passa a outra mensagem).
fn ligar_pela_bolha(ui: &mut Ui, form: ComponentId, bolha: Panel, tipo: TipoChamada) {
    bolha.set_cursor(ui, CursorShape::Pointer);
    bolha.set_hint(ui, aylis::tr("Ligar de novo"));
    ui.on(bolha.id, "on_click", move |ui, _, _| {
        let alvo = com_o_chat(ui, form, |frm| {
            let tela = frm.data.tela.as_ref()?;
            let cabecalho = tela.vm.estado().borrow().cabecalho.clone()?;
            Some((tela.vm.conversa_id(), cabecalho))
        })
        .flatten();
        let Some((conversa_id, cabecalho)) = alvo else {
            return;
        };
        let pode = match tipo {
            TipoChamada::Audio => cabecalho.chamada_de_voz,
            TipoChamada::Video => cabecalho.chamada_de_video,
        };
        if pode {
            ui.poster()
                .post(move |ui| crate::telas::chamada::ligar_na_conversa(ui, conversa_id, tipo));
        }
    });
}

/// As peças da bolha de chamada de um lado, na linha de um item.
struct PecasDaChamada {
    /// O círculo atrás do ícone, da cor da situação.
    fundo_do_icone: Panel,
    icone: Icon,
    textos: Layout,
    titulo: Label,
    /// O remetente com a duração ou o status (fora do grupo).
    detalhe: Label,
    /// Uma linha por participante (no grupo).
    participantes: Label,
    hora: Label,
    /// "Ver chat da chamada" (6.29), só com o `chat_chamada_id`.
    ver_chat: Label,
    /// O chat da ligação expandido (CHA-26), em texto, e o "Abrir o chat completo".
    chat: Label,
    abrir_completo: Label,
}

impl PecasDaChamada {
    fn da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Option<Self> {
        let lista = c.lstMensagens.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        let modelos = if minha {
            [
                c.pnlIconeChamadaPropria.id,
                c.icoChamadaPropria.id,
                c.lytTextosChamadaPropria.id,
                c.lblTituloChamadaPropria.id,
                c.lblDetalheChamadaPropria.id,
                c.lblParticipantesChamadaPropria.id,
                c.lblHoraChamadaPropria.id,
                c.lblVerChatChamadaPropria.id,
                c.lblChatLigacaoPropria.id,
                c.lblAbrirChatCompletoPropria.id,
            ]
        } else {
            [
                c.pnlIconeChamadaOutro.id,
                c.icoChamadaOutro.id,
                c.lytTextosChamadaOutro.id,
                c.lblTituloChamadaOutro.id,
                c.lblDetalheChamadaOutro.id,
                c.lblParticipantesChamadaOutro.id,
                c.lblHoraChamadaOutro.id,
                c.lblVerChatChamadaOutro.id,
                c.lblChatLigacaoOutro.id,
                c.lblAbrirChatCompletoOutro.id,
            ]
        };
        let [
            fundo,
            icone,
            textos,
            titulo,
            detalhe,
            participantes,
            hora,
            ver_chat,
            chat,
            abrir_completo,
        ] = modelos.map(parte);
        Some(Self {
            fundo_do_icone: Panel { id: fundo? },
            icone: Icon { id: icone? },
            textos: Layout { id: textos? },
            titulo: Label { id: titulo? },
            detalhe: Label { id: detalhe? },
            participantes: Label { id: participantes? },
            hora: Label { id: hora? },
            ver_chat: Label { id: ver_chat? },
            chat: Label { id: chat? },
            abrir_completo: Label { id: abrir_completo? },
        })
    }
}

/// O chat da ligação da mensagem (6.29; W `BolhaChamada`, o `chatId`): o `chat_chamada_id` do
/// conteúdo da chamada, que o servidor só manda a quem é membro do chat.
fn chat_da_ligacao(mensagem: &Mensagem) -> Option<i64> {
    let conteudo = mensagem.conteudos.iter().find(|c| c.tipo == TipoConteudo::Chamada)?;
    crate::telas::chat_da_ligacao::tem_chat(conteudo.chat_chamada_id)
}

/// "Ver chat da chamada" na bolha da ligação (6.29, CHA-26; W `BolhaChamada`): só com o chat; o
/// clique expande o chat dentro da bolha, só para ler, e vira "Esconder o chat da chamada"; com
/// ele aberto, "Abrir o chat completo" abre o grupo na principal (os textos têm o mouse: o clique
/// neles não liga de novo). Devolve a largura do texto (0 sem o chat; `f32::MAX` expandido: a bolha
/// fica na máxima). Os cliques trocam a cada preenchimento (a linha passa a outra mensagem).
fn ligar_o_ver_chat(
    ui: &mut Ui,
    c: &FrmChatComponents,
    pecas: &PecasDaChamada,
    mensagem_id: i64,
    chat: Option<i64>,
) -> f32 {
    use crate::telas::chat_da_ligacao::{self as chat_da_ligacao, ligacao as expansoes};
    let lista = c.lstMensagens.id;
    let texto = chat.and_then(|_| expansoes::texto_expandido(ui, lista, mensagem_id));
    let expandido = texto.is_some();
    pecas.ver_chat.set_visible(ui, chat.is_some());
    pecas
        .ver_chat
        .set_text(ui, chat_da_ligacao::texto_do_alternar(expandido));
    pecas.chat.set_visible(ui, expandido);
    pecas.chat.set_text(ui, texto.unwrap_or_default());
    pecas.abrir_completo.set_visible(ui, expandido);
    let form = c.form.id;
    ui.on(pecas.ver_chat.id, "on_click", move |ui, _, _| {
        if let Some(chat) = chat {
            ui.poster()
                .post(move |ui| alternar_o_chat_da_ligacao(ui, form, mensagem_id, chat));
        }
    });
    ui.on(pecas.abrir_completo.id, "on_click", move |ui, _, _| {
        if let Some(chat) = chat {
            ui.poster().post(move |ui| expansoes::abrir_na_principal(ui, chat));
        }
    });
    if chat.is_none() {
        return 0.0;
    }
    if expandido {
        return f32::MAX;
    }
    let margens = ui
        .control(pecas.ver_chat.id)
        .map_or(0.0, |cb| cb.margins().horizontal());
    largura_do_rotulo(ui, pecas.ver_chat) + margens
}

/// Expande ou recolhe o chat da ligação na bolha da mensagem `mensagem_id` do chat `form`.
fn alternar_o_chat_da_ligacao(ui: &mut Ui, form: ComponentId, mensagem_id: i64, chat: i64) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let redesenhar: crate::telas::chat_da_ligacao::ligacao::Redesenhar =
        Rc::new(move |ui: &mut Ui, mensagem_id: i64| redesenhar_a_bolha(ui, form, mensagem_id));
    crate::telas::chat_da_ligacao::ligacao::alternar(ui, c.lstMensagens.id, mensagem_id, chat, redesenhar);
}

/// A bolha da mensagem `mensagem_id` preenchida de novo (o chat da ligação abriu, fechou ou chegou)
/// e a linha medida de novo (a altura muda).
fn redesenhar_a_bolha(ui: &mut Ui, form: ComponentId, mensagem_id: i64) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let achada = Rc::new(RefCell::new(None));
    let saida = Rc::clone(&achada);
    ui.with_form::<FrmChat>(form, move |frm, _| {
        let Some(indice) = frm.data.mensagens.iter().position(|m| m.id == mensagem_id) else {
            return;
        };
        let revelada = frm.data.reveladas.contains(&mensagem_id);
        *saida.borrow_mut() = frm
            .data
            .mensagens
            .get(indice)
            .map(|m| (indice, m.clone(), frm.data.eu, revelada));
    });
    let Some((indice, mensagem, eu, revelada)) = achada.take() else {
        return;
    };
    preencher_a_bolha(ui, &c, indice, &mensagem, eu, revelada);
    VirtualList::invalidate_sizes(ui, c.lstMensagens.id, indice, 1);
    ui.invalidate();
}

/// A bolha de chamada: o ícone do tipo na cor da situação (os estilos do tema), o título e, fora
/// do grupo, o `remetente` com o detalhe; no grupo, a linha de cada participante. Devolve a
/// largura do conteúdo.
fn preencher_a_chamada(ui: &mut Ui, p: &PecasDaChamada, remetente: &str, chamada: &BolhaDeChamada) -> f32 {
    let (fundo, icone, detalhe) = match chamada.situacao {
        SituacaoDaChamada::Encerrada => (
            PanelStyle::IconeChamadaEncerrada,
            IconStyle::ChamadaEncerrada,
            LabelStyle::DetalheChamada,
        ),
        SituacaoDaChamada::Falhou => (
            PanelStyle::IconeChamadaFalhou,
            IconStyle::ChamadaFalhou,
            LabelStyle::DetalheChamadaFalhou,
        ),
        SituacaoDaChamada::Outra => (PanelStyle::IconeChamada, IconStyle::Chamada, LabelStyle::DetalheChamada),
    };
    p.fundo_do_icone.set_style(ui, fundo);
    p.icone.set_style(ui, icone);
    p.icone.set_icon(
        ui,
        match chamada.tipo {
            TipoChamada::Video => "video",
            TipoChamada::Audio => "phone",
        },
    );
    p.titulo.set_text(ui, titulo_da_chamada(chamada));
    p.detalhe.set_visible(ui, !chamada.em_grupo);
    p.detalhe.set_style(ui, detalhe);
    p.detalhe
        .set_text(ui, nome_e_detalhe(remetente, &texto_do_detalhe(&chamada.detalhe)));
    let linhas: Vec<String> = chamada
        .participantes
        .iter()
        .map(|(nome, detalhe)| nome_e_detalhe(nome, &texto_do_detalhe(detalhe)))
        .collect();
    p.participantes.set_visible(ui, chamada.em_grupo);
    p.participantes.set_text(ui, linhas.join("\n"));

    // O cabeçalho: o ícone, o vão e o maior dos textos; no grupo, também a linha mais larga.
    let margens = |id: ComponentId| ui.control(id).map_or(0.0, |cb| cb.margins().horizontal());
    let mut textos = largura_do_rotulo(ui, p.titulo);
    if !chamada.em_grupo {
        textos = textos.max(largura_do_rotulo(ui, p.detalhe));
    }
    let cabecalho = largura_por_fora(ui, p.fundo_do_icone.id) + margens(p.textos.id) + textos;
    let estilo = TextStyle {
        font: ui.font_of(p.participantes.id),
        ..TextStyle::default()
    };
    let participantes = linhas
        .iter()
        .map(|linha| ui.measure_text(linha, &estilo).width)
        .fold(0.0_f32, f32::max)
        + margens(p.participantes.id)
        + folga_horizontal(ui, p.participantes.id);
    if chamada.em_grupo {
        cabecalho.max(participantes)
    } else {
        cabecalho
    }
}

/// O título da bolha de chamada (os textos do web, acentuados como no Kotlin).
pub(crate) fn titulo_da_chamada(chamada: &BolhaDeChamada) -> String {
    match (chamada.tipo, chamada.em_grupo) {
        (TipoChamada::Video, true) => aylis::tr("Chamada de vídeo em grupo"),
        (TipoChamada::Video, false) => aylis::tr("Chamada de vídeo"),
        (TipoChamada::Audio, true) => aylis::tr("Chamada de áudio em grupo"),
        (TipoChamada::Audio, false) => aylis::tr("Chamada de áudio"),
    }
}

/// O texto do que vem depois do nome na bolha de chamada.
fn texto_do_detalhe(detalhe: &DetalheDaChamada) -> String {
    match detalhe {
        DetalheDaChamada::Duracao(duracao) => duracao.clone(),
        DetalheDaChamada::Recusada => aylis::tr("Recusada"),
        DetalheDaChamada::Perdida => aylis::tr("Perdida"),
        DetalheDaChamada::Cancelada => aylis::tr("Cancelada"),
        DetalheDaChamada::Recusou => aylis::tr("Recusou"),
        DetalheDaChamada::Desconectou => aylis::tr("Desconectou"),
        DetalheDaChamada::Nenhum => String::new(),
    }
}

/// Põe as `partes` no `Markdown` `texto`, escapadas (W1), e devolve a largura da linha mais larga
/// com o padding do texto.
/// Os modelos das bolhas da linha, de todos os tipos e dos dois lados: a de texto, a só de
/// emojis, a da figurinha (7.13), a oculta e a de chamada. A bolha mostra só a sua; o cartão da postagem esconde todas.
pub(crate) fn bolhas_da_linha(c: &FrmChatComponents) -> [ComponentId; 14] {
    [
        c.pnlBolhaOutro.id,
        c.pnlBolhaPropria.id,
        c.pnlEmojiOutro.id,
        c.pnlEmojiPropria.id,
        c.pnlFigurinhaOutro.id,
        c.pnlFigurinhaPropria.id,
        c.pnlOcultaOutro.id,
        c.pnlOcultaPropria.id,
        c.pnlChamadaOutro.id,
        c.pnlChamadaPropria.id,
        c.pnlImagemOutro.id,
        c.pnlImagemPropria.id,
        c.pnlEnqueteOutro.id,
        c.pnlEnquetePropria.id,
    ]
}

/// As peças da bolha só de emojis de um lado, na linha de um item.
struct PecasDoEmoji {
    texto: Label,
    /// A pílula atrás da hora, da cor da bolha do lado.
    pilula: Panel,
    hora: Label,
}

impl PecasDoEmoji {
    fn da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Option<Self> {
        let lista = c.lstMensagens.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        let modelos = if minha {
            [c.lblEmojiPropria.id, c.pnlHoraEmojiPropria.id, c.lblHoraEmojiPropria.id]
        } else {
            [c.lblEmojiOutro.id, c.pnlHoraEmojiOutro.id, c.lblHoraEmojiOutro.id]
        };
        let [texto, pilula, hora] = modelos.map(parte);
        Some(Self {
            texto: Label { id: texto? },
            pilula: Panel { id: pilula? },
            hora: Label { id: hora? },
        })
    }
}

/// A bolha só de emojis (3.20, MSG-14; W `BolhaEmoji.vue`, K `BolhaEmoji`): o texto grande, sem
/// fundo, e a hora embaixo, numa pílula da cor da bolha do lado (o `MensagemStatus` com a variante
/// `emoji`). A pílula fica na largura da hora. Devolve a largura do conteúdo, a do texto: um emoji
/// em 36 tem uns 48, e a pílula da hora uns 45.
fn preencher_o_emoji(ui: &mut Ui, p: &PecasDoEmoji, mensagem: &Mensagem, hora: &str) -> f32 {
    let texto = mensagem.conteudos.first().map_or("", |c| c.conteudo.as_str());
    p.texto.set_text(ui, texto);
    p.hora.set_text(ui, hora);
    let pilula = largura_do_rotulo(ui, p.hora) + folga_horizontal(ui, p.pilula.id) + 2.0;
    p.pilula.set_width(ui, f64::from(pilula.ceil()));
    largura_do_rotulo(ui, p.texto)
}

pub(crate) fn preencher_o_texto(ui: &mut Ui, texto: Markdown, partes: &[ParteDaBolha]) -> f32 {
    let linhas = linhas_da_bolha(partes, texto_do_marcador);
    texto.set_text(ui, markdown_da_bolha(&linhas));
    largura_das_linhas(ui, texto.id, &linhas) + folga_horizontal(ui, texto.id)
}

/// O clique num *link* da bolha (3.16, MSG-11; o `on_link` do `Markdown`, com o endereço): só
/// `http` e `https` abrem, no navegador padrão (o `AppLink`); o resto (`javascript:`, `file:`…)
/// fica sem efeito. A bolha só monta *links* `http`/`https` ([`super::markdown_da_bolha`]), e a
/// conferência aqui vale para o que vier por outro caminho. O endereço é conteúdo de mensagem: não
/// vai ao registro, nem no erro (o do `AppLink` traz o endereço).
pub(crate) fn abrir_o_link(ui: &mut Ui, args: &EventArgs) {
    let EventArgs::Text(endereco) = args else {
        return;
    };
    if !abre_no_navegador(endereco) {
        tracing::warn!("um link da bolha que não é http nem https não foi aberto");
        return;
    }
    if AppLink::open_url(ui, endereco).is_err() {
        tracing::warn!("o link da bolha não abriu no navegador");
    }
}

/// As peças da bolha oculta de um lado, na linha de um item.
struct PecasDaOculta {
    /// "Mensagem oculta" pequeno, em cima do conteúdo revelado.
    cabecalho: Label,
    /// O conteúdo revelado.
    conteudo: Markdown,
    /// O ícone e o "Mensagem oculta" da oculta fechada.
    fechada: Layout,
    icone: Icon,
    rotulo: Label,
    painel: Panel,
    hora: Label,
}

impl PecasDaOculta {
    fn da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Option<Self> {
        let lista = c.lstMensagens.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        let modelos = if minha {
            [
                c.lblReveladaPropria.id,
                c.mdReveladaPropria.id,
                c.lytOcultaPropria.id,
                c.icoOcultaPropria.id,
                c.lblOcultaPropria.id,
                c.pnlOcultaPropria.id,
                c.lblHoraOcultaPropria.id,
            ]
        } else {
            [
                c.lblReveladaOutro.id,
                c.mdReveladaOutro.id,
                c.lytOcultaOutro.id,
                c.icoOcultaOutro.id,
                c.lblOcultaOutro.id,
                c.pnlOcultaOutro.id,
                c.lblHoraOcultaOutro.id,
            ]
        };
        let [cabecalho, conteudo, fechada, icone, rotulo, painel, hora] = modelos.map(parte);
        Some(Self {
            cabecalho: Label { id: cabecalho? },
            conteudo: Markdown { id: conteudo? },
            fechada: Layout { id: fechada? },
            icone: Icon { id: icone? },
            rotulo: Label { id: rotulo? },
            painel: Panel { id: painel? },
            hora: Label { id: hora? },
        })
    }
}

/// A oculta fechada (o ícone e "Mensagem oculta") ou revelada (o "Mensagem oculta" pequeno e o
/// conteúdo original), com a dica do clique. Fechada, o conteúdo não fica no `Markdown`. Devolve a
/// largura do conteúdo: a do ícone com o rótulo, fechada; a maior entre o cabeçalho e o texto,
/// revelada.
fn preencher_a_oculta(ui: &mut Ui, p: &PecasDaOculta, partes: &[ParteDaBolha], revelada: bool) -> f32 {
    p.fechada.set_visible(ui, !revelada);
    p.cabecalho.set_visible(ui, revelada);
    p.conteudo.set_visible(ui, revelada);
    let dica = if revelada {
        aylis::tr("Clique para ocultar o conteúdo")
    } else {
        aylis::tr("Clique para ver o conteúdo")
    };
    p.painel.set_hint(ui, dica);
    if revelada {
        let texto = preencher_o_texto(ui, p.conteudo, partes);
        largura_do_rotulo(ui, p.cabecalho).max(texto)
    } else {
        p.conteudo.set_text(ui, String::new());
        largura_por_fora(ui, p.icone.id) + largura_do_rotulo(ui, p.rotulo)
    }
}

/// Põe a `hora` no `rotulo` dela, embaixo do conteúdo e à direita, e devolve a largura do
/// conteúdo com ela. Com `ao_lado` (o conteúdo de uma linha) e se couber em `cabe`, a hora sobe
/// para a linha do conteúdo, depois de um vão (o `-mt` e o `gap-x-3` do web).
pub(crate) fn por_a_hora(ui: &mut Ui, rotulo: Label, hora: &str, conteudo: f32, ao_lado: bool, cabe: f32) -> f32 {
    rotulo.set_text(ui, hora);
    let largura = largura_do_rotulo(ui, rotulo);
    let junto = conteudo + VAO_DA_HORA + largura;
    if ao_lado && junto <= cabe {
        let altura = ui.control(rotulo.id).map_or(0.0, |cb| cb.height());
        rotulo.set_margins(ui, [0.0, -altura, 0.0, 0.0].into());
        junto
    } else {
        rotulo.set_margins(ui, Bounds::ZERO);
        conteudo.max(largura)
    }
}

/// A largura de um controle de largura fixa (a do form) com as margens. Não é a do `bounds`: a
/// linha que acabou de ser preenchida ainda não passou pelo layout, e o `bounds` dela é o padrão.
fn largura_por_fora(ui: &Ui, id: ComponentId) -> f32 {
    ui.control(id).map_or(0.0, |cb| cb.width() + cb.margins().horizontal())
}

/// A largura do texto do rótulo, na fonte com que ele se mede (`Label::measure`).
pub(crate) fn largura_do_rotulo(ui: &Ui, rotulo: Label) -> f32 {
    let estilo = TextStyle {
        font: ui.font_of(rotulo.id),
        ..TextStyle::default()
    };
    ui.measure_text(&rotulo.text(ui), &estilo).width + folga_horizontal(ui, rotulo.id)
}

/// O clique na oculta: revela ou oculta de novo o conteúdo da mensagem `mensagem_id`, na linha
/// onde está o `painel`. A linha é preenchida de novo e medida de novo (a altura muda).
fn alternar_a_oculta(ui: &mut Ui, form: ComponentId, painel: ComponentId, mensagem_id: i64) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.lstMensagens.id;
    let Some(indice) = VirtualList::index_of(ui, lista, painel) else {
        return;
    };
    // A linha é preenchida fora do form: dentro, os eventos que ela dispara na lista esperariam.
    let alternada = Rc::new(RefCell::new(None));
    let saida = Rc::clone(&alternada);
    ui.with_form::<FrmChat>(form, move |frm, _| {
        let revelada = !frm.data.reveladas.remove(&mensagem_id) && frm.data.reveladas.insert(mensagem_id);
        let mensagem = frm.data.mensagens.get(indice).filter(|m| m.id == mensagem_id);
        *saida.borrow_mut() = mensagem.map(|m| (m.clone(), frm.data.eu, revelada));
    });
    let Some((mensagem, eu, revelada)) = alternada.take() else {
        return;
    };
    preencher_a_bolha(ui, &c, indice, &mensagem, eu, revelada);
    VirtualList::invalidate_sizes(ui, lista, indice, 1);
    ui.invalidate();
}

/// Os `Markdown` das bolhas com os blocos de código como no chat (o `code_header` do form,
/// IR-86): os dos dois lados, os de antes dos áudios, os da oculta revelada e o do cartão da
/// postagem. (O da resposta da postagem, numa lista de dentro, tem só a faixa: sem recolher e sem
/// prévia, a altura dele não muda.)
fn markdowns_com_blocos(c: &FrmChatComponents) -> [ComponentId; 7] {
    [
        c.mdTextoAntesOutro.id,
        c.mdTextoOutro.id,
        c.mdReveladaOutro.id,
        c.mdTextoAntesPropria.id,
        c.mdTextoPropria.id,
        c.mdReveladaPropria.id,
        c.mdTextoPostagem.id,
    ]
}

/// Devolve aos `Markdown` da linha `indice` o aberto e o "Código" dos blocos da mensagem
/// `mensagem_id` (o `code_open` e o `code_raw`; IR-86, MSG-15 e MSG-26): a lista reaproveita a
/// linha para outra mensagem e mede a altura numa cópia, e as duas precisam do que o clique mudou.
/// Só troca o que mudou (trocar refaz o layout do texto).
pub(crate) fn preencher_os_blocos(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem_id: Option<i64>,
    blocos: &HashMap<i64, VisualDosBlocos>,
) {
    let visual = mensagem_id.and_then(|id| blocos.get(&id));
    let abertos = visual.map(VisualDosBlocos::abertos).unwrap_or_default();
    let como_codigo = visual.map(VisualDosBlocos::como_codigo).unwrap_or_default();
    for modelo in markdowns_com_blocos(c) {
        let Some(id) = VirtualList::part(ui, c.lstMensagens.id, indice, modelo) else {
            continue;
        };
        for (propriedade, valor) in [("code_open", &abertos), ("code_raw", &como_codigo)] {
            let igual =
                matches!(ui.get_prop(id, propriedade), Ok(aylis::core::PropValue::String(atual)) if atual == *valor);
            if !igual && let Err(erro) = ui.set_prop(id, propriedade, valor.clone()) {
                tracing::warn!("o estado dos blocos de código não foi para a bolha: {erro}");
            }
        }
    }
}

/// O clique numa faixa de um bloco de código da bolha (o `on_code_toggle` do `Markdown`
/// `markdown`, com o `aviso` `open:2`, `close:2`, `view:2` ou `raw:2`; IR-86): o form guarda o que
/// mudou na mensagem da linha (`mensagem_de` dá o id da mensagem do item), e a linha é medida de
/// novo, depois do handler (a altura muda). O `Markdown` já se redesenhou sozinho.
pub(crate) fn bloco_alternado(
    ui: &mut Ui,
    form: ComponentId,
    markdown: ComponentId,
    aviso: &str,
    mensagem_de: impl Fn(usize) -> Option<i64>,
    blocos: &mut HashMap<i64, VisualDosBlocos>,
) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.lstMensagens.id;
    let Some(indice) = VirtualList::index_of(ui, lista, markdown) else {
        return;
    };
    let Some(mensagem_id) = mensagem_de(indice) else {
        return;
    };
    let visual = blocos.entry(mensagem_id).or_default();
    if !visual.aplicar(aviso) {
        return;
    }
    if visual.vazio() {
        blocos.remove(&mensagem_id);
    }
    ui.poster().post(move |ui| {
        VirtualList::invalidate_sizes(ui, lista, indice, 1);
        ui.invalidate();
    });
}

/// O Enter e o Espaço na oculta com o foco: o mesmo que o clique (como o web).
fn teclado_na_oculta(ui: &mut Ui, form: ComponentId, painel: ComponentId, mensagem_id: i64, args: &EventArgs) {
    let EventArgs::Key(tecla) = args else {
        return;
    };
    let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
    if !(matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador) {
        return;
    }
    if !tecla.repeat {
        alternar_a_oculta(ui, form, painel, mensagem_id);
    }
    ui.reply("handled", true);
}

/// A largura da linha mais larga, medida como o `Markdown` `id` desenha: o texto e o *link* na
/// fonte do corpo, a menção em seminegrito e o marcador em itálico.
fn largura_das_linhas(ui: &Ui, id: ComponentId, linhas: &[Vec<Trecho>]) -> f32 {
    let corpo = fonte_do_markdown(ui, id);
    let medir = |texto: &str, font: FontSpec| {
        ui.measure_text(
            texto,
            &TextStyle {
                font,
                ..TextStyle::default()
            },
        )
        .width
    };
    linhas
        .iter()
        .map(|linha| {
            linha
                .iter()
                .enumerate()
                .map(|(j, trecho)| match trecho {
                    // O recuo vai com o espaço fixo, da largura de um espaço (o tab, quatro).
                    Trecho::Texto(texto) if j == 0 => {
                        let resto = texto.trim_start_matches([' ', '\t']);
                        let recuo: usize = texto[..texto.len() - resto.len()]
                            .chars()
                            .map(|c| if c == '\t' { 4 } else { 1 })
                            .sum();
                        medir(&format!("{}{resto}", "\u{A0}".repeat(recuo)), corpo.clone())
                    }
                    // O *link* só ganha a cor e o sublinhado: a fonte é a do corpo.
                    Trecho::Texto(texto) | Trecho::Link { texto, .. } => medir(texto, corpo.clone()),
                    Trecho::Mencao { nome, .. } => medir(
                        &format!("@{nome}"),
                        FontSpec {
                            weight: FontWeight::SemiBold,
                            ..corpo.clone()
                        },
                    ),
                    Trecho::Marcador(texto) => medir(
                        texto.trim(),
                        FontSpec {
                            italic: true,
                            ..corpo.clone()
                        },
                    ),
                    // O bloco de código (7.14): a linha mais larga na fonte `mono` do tema, a 92%
                    // do corpo (a do `Markdown` do Aylis), com o padding do bloco. Os de prévia
                    // (IR-86) cabem os dois visuais: o ```md também com a linha mais larga no
                    // corpo, o ```csv/```tsv também com a tabela (7.32), e a faixa de cima com o
                    // "Visualizar"/"Código". A bolha corta no teto dela.
                    Trecho::Codigo { conteudo, linguagem } => {
                        let linguagem = linguagem.as_deref();
                        let mono = ui
                            .theme_of(id)
                            .fonts
                            .get("mono")
                            .cloned()
                            .unwrap_or_else(|| FontSpec::new("monospace", 13.0));
                        let mono = FontSpec {
                            size: corpo.size * 0.92,
                            ..mono
                        };
                        let mais_larga = |fonte: &FontSpec| {
                            conteudo
                                .lines()
                                .map(|linha| medir(&linha.replace('\t', "    "), fonte.clone()))
                                .fold(0.0_f32, f32::max)
                        };
                        let codigo = mais_larga(&mono) + 2.0 * PADDING_DO_BLOCO;
                        if eh_linguagem_markdown(linguagem) {
                            let previa = mais_larga(&corpo) + 2.0 * PADDING_DA_PREVIA;
                            codigo.max(previa).max(LARGURA_MINIMA_COM_PREVIA)
                        } else if let Some(desenho) = eh_linguagem_mermaid(linguagem)
                            .then(|| {
                                // O ```mermaid entendido (IR-10, 9.9): o desenho na largura
                                // natural, na fonte do diagrama (90% do corpo), como o Aylis o
                                // monta; o que não se entende é só código.
                                aylis::markdown::mermaid::natural_width(
                                    conteudo,
                                    corpo.size * 0.9,
                                    &mut |texto: &str, tamanho: f32| {
                                        medir(
                                            texto,
                                            FontSpec {
                                                size: tamanho,
                                                ..corpo.clone()
                                            },
                                        )
                                    },
                                )
                            })
                            .flatten()
                        {
                            codigo
                                .max(desenho + 2.0 * PADDING_DA_PREVIA)
                                .max(LARGURA_MINIMA_COM_PREVIA)
                        } else if let Some(tabela) = linguagem
                            .filter(|l| eh_linguagem_tabela(Some(*l)))
                            .and_then(|l| montar_tabela(conteudo, l))
                        {
                            let negrito = FontSpec {
                                weight: FontWeight::Bold,
                                ..corpo.clone()
                            };
                            let colunas: f32 = (0..tabela.cabecalho.len())
                                .map(|i| {
                                    let corpo_da_coluna = tabela
                                        .corpo
                                        .iter()
                                        .filter_map(|linha| linha.get(i))
                                        .map(|celula| medir(celula, corpo.clone()))
                                        .fold(0.0_f32, f32::max);
                                    let titulo = medir(&tabela.cabecalho[i], negrito.clone());
                                    // O padding da célula do `Markdown` (8 de cada lado) e a borda.
                                    titulo.max(corpo_da_coluna).max(24.0) + 18.0
                                })
                                .sum();
                            codigo
                                .max(colunas + 2.0 * PADDING_DA_PREVIA)
                                .max(LARGURA_MINIMA_COM_PREVIA)
                        } else {
                            codigo.max(LARGURA_MINIMA_DO_BLOCO)
                        }
                    }
                })
                .sum::<f32>()
        })
        .fold(0.0_f32, f32::max)
}

/// A fonte do corpo do `Markdown` `id`, como ele mede a altura: a fonte resolvida do controle, no
/// tamanho próprio dele ou no da fonte `default` do tema, na escala de texto da vista.
fn fonte_do_markdown(ui: &Ui, id: ComponentId) -> FontSpec {
    let resolvida = ui.font_of(id);
    let do_tema = ui
        .theme_of(id)
        .fonts
        .get("default")
        .map_or(FontSpec::default().size, |f| f.size);
    let (propria, escala) = ui
        .control(id)
        .map_or((None, 1.0), |cb| (cb.font().size, cb.text_scale()));
    FontSpec {
        size: propria.unwrap_or(do_tema) * escala,
        ..resolvida
    }
}

/// O padding próprio de `id` dos dois lados (o do form).
pub(crate) fn folga_horizontal(ui: &Ui, id: ComponentId) -> f32 {
    ui.control(id).map_or(0.0, |cb| cb.padding().horizontal())
}

/// As peças do cartão da postagem (3.18), na linha de um item.
struct PecasDoCartao {
    cartao: Panel,
    /// "· Ana" (ou "· Você") depois do "Postagem".
    autor: Label,
    titulo: Label,
    texto: Markdown,
    hora: Label,
    contagem: Label,
    /// O selo "N novas" e o texto dele.
    novas: Panel,
    rotulo_das_novas: Label,
    ver_todas: Button,
    /// Onde ficam as linhas das respostas: a cópia do modelo (escondida) e, depois dela, as cópias
    /// dela, uma por resposta.
    respostas: Layout,
    modelo_da_resposta: Layout,
    responder: Button,
}

impl PecasDoCartao {
    fn da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<Self> {
        let lista = c.lstMensagens.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        Some(Self {
            cartao: Panel {
                id: parte(c.pnlPostagem.id)?,
            },
            autor: Label {
                id: parte(c.lblAutorPostagem.id)?,
            },
            titulo: Label {
                id: parte(c.lblTituloPostagem.id)?,
            },
            texto: Markdown {
                id: parte(c.mdTextoPostagem.id)?,
            },
            hora: Label {
                id: parte(c.lblHoraPostagem.id)?,
            },
            contagem: Label {
                id: parte(c.lblContagemPostagem.id)?,
            },
            novas: Panel {
                id: parte(c.pnlNovasPostagem.id)?,
            },
            rotulo_das_novas: Label {
                id: parte(c.lblNovasPostagem.id)?,
            },
            ver_todas: Button {
                id: parte(c.btnVerTodasPostagem.id)?,
            },
            respostas: Layout {
                id: parte(c.lytRespostasPostagem.id)?,
            },
            modelo_da_resposta: Layout {
                id: parte(c.lytRespostaPostagem.id)?,
            },
            responder: Button {
                id: parte(c.btnResponderPostagem.id)?,
            },
        })
    }
}

/// O cartão da postagem (3.12 e 3.18, MSG-21 e MSG-22; W `BolhaPostagem.vue`, K `BolhaPostagem`)
/// na linha do item `indice`, na largura da linha, de quem quer que seja: o "Postagem · autor", o
/// título, o conteúdo e a hora; embaixo, a contagem, o selo das novas, o "Ver todas", as respostas
/// ([`super::respostas_do_cartao`]) e o "Responder à postagem". As bolhas, a coluna do status e a
/// linha da falha da linha ficam escondidas.
fn preencher_o_cartao(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    postagem: &Mensagem,
    eu: i64,
    estado: &EstadoDasPostagens,
) {
    let lista = c.lstMensagens.id;
    for modelo in bolhas_da_linha(c) {
        if let Some(id) = VirtualList::part(ui, lista, indice, modelo) {
            Panel { id }.set_visible(ui, false);
        }
    }
    preencher_a_falha(ui, c, indice, postagem, false);
    let (Some(_), Some(p)) = (
        preencher_o_status(ui, c, indice, ColunaDoStatus::Nenhuma),
        PecasDoCartao::da_linha(ui, c, indice),
    ) else {
        return;
    };
    let aberta = estado.abertas.contains(&postagem.id);
    let todas = estado.todas.get(&postagem.id).map(|t| t.as_slice());
    let Some(respostas) = respostas_do_cartao(postagem, aberta, todas, &estado.locais) else {
        return;
    };
    p.cartao.set_visible(ui, true);
    let autor = if postagem.remetente_id == eu {
        aylis::tr("Você")
    } else {
        postagem.remetente.clone()
    };
    p.autor.set_text(ui, format!("· {autor}"));
    let titulo = postagem
        .postagem
        .as_ref()
        .and_then(|r| r.titulo.as_deref())
        .map(str::trim)
        .unwrap_or_default();
    p.titulo.set_visible(ui, !titulo.is_empty());
    p.titulo.set_text(ui, titulo);
    preencher_o_texto(ui, p.texto, &partes_da_bolha(postagem));
    p.hora
        .set_text(ui, hora_da_mensagem(postagem, conversa_registro::fuso_local));
    p.contagem.set_text(ui, texto_da_contagem(respostas.total));
    p.novas.set_visible(ui, respostas.novas > 0);
    if respostas.novas > 0 {
        p.rotulo_das_novas.set_text(ui, texto_das_novas(respostas.novas));
        let largura = largura_do_rotulo(ui, p.rotulo_das_novas) + folga_horizontal(ui, p.novas.id) + 2.0;
        p.novas.set_width(ui, f64::from(largura.ceil()));
    }
    p.ver_todas.set_visible(ui, respostas.ver_todas.is_some());
    if let Some(aberta) = respostas.ver_todas {
        p.ver_todas.set_text(
            ui,
            if aberta {
                aylis::tr("Mostrar menos")
            } else {
                aylis::tr_with("Ver todas as {0}", &[&respostas.total])
            },
        );
    }
    let copias = copias_das_respostas(ui, p.respostas.id, p.modelo_da_resposta.id, respostas.visiveis.len());
    for (copia, resposta) in copias.into_iter().zip(&respostas.visiveis) {
        preencher_a_resposta(ui, c, copia, resposta, eu);
    }
    // O "Responder" da que o campo responde fica marcado (W `respondendoAqui`); a minha ainda
    // saindo não tem id para receber resposta (K `habilitado`).
    let respondendo = estado.respondendo == Some(postagem.id);
    p.responder.set_checked(ui, respondendo);
    p.responder.set_text(
        ui,
        if respondendo {
            aylis::tr("Respondendo no campo de mensagem")
        } else {
            aylis::tr("Responder à postagem")
        },
    );
    p.responder.set_enabled(ui, postagem.id > 0);
    // Os cliques trocam a cada preenchimento (a linha passa a outra mensagem).
    let (form, postagem_id) = (c.form.id, postagem.id);
    // O botão é `checkable` (o tema só pinta o `checked` assim) e o clique o alternaria: quem
    // responde fica marcado, mesmo clicando de novo.
    let responder = p.responder;
    ui.on(responder.id, "on_click", move |ui, _, _| {
        responder.set_checked(ui, true);
        responder_a_postagem(ui, form, postagem_id);
    });
    ui.on(p.ver_todas.id, "on_click", move |ui, _, _| {
        alternar_as_respostas(ui, form, postagem_id);
    });
}

/// As linhas das `quantas` respostas no `lugar` delas: as cópias do `modelo` (a cópia escondida da
/// linha de resposta do form, o primeiro filho do `lugar`) que já estão lá, mais as que faltarem;
/// as que sobram ficam escondidas, para a próxima postagem que passar pela linha. A linha da
/// resposta é desenhada no form (`lytRespostaPostagem`); o código só faz as cópias, porque a
/// quantidade muda de uma postagem para outra e o modelo da `VirtualList` é um só. Os áudios (4.8)
/// e as imagens e os arquivos da bolha (4.7, 4.10) usam o mesmo jeito.
pub(crate) fn copias_das_respostas(
    ui: &mut Ui,
    lugar: ComponentId,
    modelo: ComponentId,
    quantas: usize,
) -> Vec<ComponentId> {
    let mut copias: Vec<ComponentId> = ui.children(lugar).iter().copied().filter(|&f| f != modelo).collect();
    while copias.len() < quantas {
        match ui.clone_component(modelo, Some(lugar)) {
            Ok(id) => copias.push(id),
            Err(erro) => {
                tracing::warn!(erro = %erro, "a linha de resposta da postagem não foi copiada");
                break;
            }
        }
    }
    for (i, &id) in copias.iter().enumerate() {
        Layout { id }.set_visible(ui, i < quantas);
    }
    copias.truncate(quantas);
    copias
}

/// Em `copia`, uma cópia de `modelo` (`Ui::clone_component`), a peça que corresponde a `peca` do
/// modelo: o mesmo caminho pelos índices dos filhos (a cópia guarda a ordem deles), como o
/// `VirtualList::part` faz nas linhas da lista. Sem procurar pelo nome em texto.
pub(crate) fn peca_da_copia(
    ui: &Ui,
    modelo: ComponentId,
    peca: ComponentId,
    copia: ComponentId,
) -> Option<ComponentId> {
    let mut caminho = Vec::new();
    let mut atual = peca;
    while atual != modelo {
        let pai = ui.parent(atual)?;
        caminho.push(ui.children(pai).iter().position(|&f| f == atual)?);
        atual = pai;
    }
    caminho
        .iter()
        .rev()
        .try_fold(copia, |em, &i| ui.children(em).get(i).copied())
}

/// Uma resposta no cartão (W `BolhaPostagem.vue`, `data-resposta`), na `copia` da linha de
/// resposta: o avatar, o nome ("Você" na minha) e a hora, e o conteúdo ou "Mensagem apagada". A
/// minha ainda na fila (id local, negativo) leva o relógio do "Enviando"; a que falhou, a linha
/// "Não enviada" com o "Reenviar" e o "Apagar" (como a bolha que falhou, 3.9).
fn preencher_a_resposta(ui: &mut Ui, c: &FrmChatComponents, copia: ComponentId, resposta: &Mensagem, eu: i64) {
    let peca = |modelo: ComponentId| peca_da_copia(ui, c.lytRespostaPostagem.id, modelo, copia);
    let (
        Some(nome),
        Some(hora),
        Some(enviando),
        Some(texto),
        Some(apagada),
        Some(falha),
        Some(reenviar),
        Some(apagar),
        Some(lugar_do_avatar),
    ) = (
        peca(c.lblNomeResposta.id),
        peca(c.lblHoraResposta.id),
        peca(c.icoEnviandoResposta.id),
        peca(c.mdTextoResposta.id),
        peca(c.lblApagadaResposta.id),
        peca(c.lytFalhaResposta.id),
        peca(c.btnReenviarResposta.id),
        peca(c.btnApagarResposta.id),
        peca(c.lytAvatarResposta.id),
    )
    else {
        return;
    };
    let local = resposta.id < 0;
    Label { id: nome }.set_text(
        ui,
        if resposta.remetente_id == eu {
            aylis::tr("Você")
        } else {
            resposta.remetente.clone()
        },
    );
    Label { id: hora }.set_text(ui, hora_da_mensagem(resposta, conversa_registro::fuso_local));
    Icon { id: enviando }.set_visible(ui, local && !resposta.falhou);
    let oculta = resposta.oculta();
    Label { id: apagada }.set_visible(ui, oculta);
    let texto = Markdown { id: texto };
    texto.set_visible(ui, !oculta);
    if oculta {
        texto.set_text(ui, String::new());
    } else {
        preencher_o_texto(ui, texto, &partes_da_bolha(resposta));
    }
    let falhou = local && resposta.falhou;
    Layout { id: falha }.set_visible(ui, falhou);
    if falhou {
        let (form, id_local) = (c.form.id, resposta.id);
        ui.on(reenviar, "on_click", move |ui, _, _| {
            com_o_vm(ui, form, move |vm| vm.reenviar(id_local));
        });
        ui.on(apagar, "on_click", move |ui, _, _| {
            com_o_vm(ui, form, move |vm| vm.apagar(id_local));
        });
    }
    // A inicial de quem respondeu (W `inicialNome(resposta.remetente)`); a foto chega na Etapa 4.
    if let Some(&id) = ui.children(lugar_do_avatar).first()
        && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
    {
        a.display_name = resposta.remetente.clone();
        a.emoji = String::new();
    }
}

/// "Responder à postagem" (3.18, MSG-22): a postagem `postagem_id` vai para a faixa acima do campo
/// (o ViewModel decide; a faixa vem no estado), e o foco vai para o campo (W `focarCampo`).
fn responder_a_postagem(ui: &mut Ui, form: ComponentId, postagem_id: i64) {
    ui.with_form::<FrmChat>(form, move |frm, _| {
        if let (Some(tela), Some(postagem)) = (&frm.data.tela, frm.data.mensagens.iter().find(|m| m.id == postagem_id))
        {
            tela.vm.responder_postagem(postagem);
        }
    });
    if let Some(c) = FrmChat::components_of(ui, form) {
        ui.set_focus(c.memMensagem.id);
    }
}

/// O "Ver todas as N" e o "Mostrar menos" da postagem `postagem_id` (3.18; W `alternarTodas`):
/// abrindo, as respostas dela vão ser buscadas de novo (até virem, ficam as 2 últimas). A linha é
/// preenchida e medida de novo.
fn alternar_as_respostas(ui: &mut Ui, form: ComponentId, postagem_id: i64) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let alternou = com_o_chat(ui, form, move |frm| {
        let aberta = frm.data.postagens.alternar(postagem_id);
        if aberta
            && let (Some(tela), Some(postagem)) =
                (&frm.data.tela, frm.data.mensagens.iter().find(|m| m.id == postagem_id))
        {
            tela.vm.abrir_as_respostas(postagem);
        }
    });
    if alternou.is_some() {
        repreencher_as_postagens(ui, &c, &HashSet::from([postagem_id]));
    }
}

/// As linhas das postagens `ids` preenchidas e medidas de novo (as respostas, o "Ver todas" ou o
/// "Responder" delas mudaram). A que não está à mostra só é medida de novo quando aparecer.
fn repreencher_as_postagens(ui: &mut Ui, c: &FrmChatComponents, ids: &HashSet<i64>) {
    if ids.is_empty() {
        return;
    }
    let Some((lista, conta, reveladas, ultimas, postagens)) = com_o_chat(ui, c.form.id, |frm| {
        (
            Arc::clone(&frm.data.mensagens),
            (frm.data.eu, frm.data.grupo),
            frm.data.reveladas.clone(),
            frm.data.ultimas.antes_de(),
            frm.data.postagens.clone(),
        )
    }) else {
        return;
    };
    let id = c.lstMensagens.id;
    for (i, _) in lista.iter().enumerate().filter(|(_, m)| ids.contains(&m.id)) {
        let estado = EstadoDasLinhas {
            reveladas: &reveladas,
            ultimas,
            postagens: &postagens,
        };
        preencher_a_linha(ui, c, i, &lista, conta, estado);
        VirtualList::invalidate_sizes(ui, id, i, 1);
    }
    ui.invalidate();
}

/// A faixa "Respondendo à postagem de …" acima do campo (3.18; W `data-respondendo-postagem`), com
/// o título ou o resumo da postagem embaixo; sem `respondendo`, escondida. O "Responder" da
/// postagem de antes e o da de agora são preenchidos de novo.
fn mostrar_a_faixa_da_postagem(ui: &mut Ui, c: &FrmChatComponents, respondendo: Option<&RespostaAPostagem>) {
    c.pnlRespondendoPostagem.set_visible(ui, respondendo.is_some());
    if let Some(r) = respondendo {
        c.lblRespondendoPostagem
            .set_text(ui, aylis::tr_with("Respondendo à postagem de {0}", &[&r.remetente]));
        c.lblResumoRespondendo.set_text(ui, texto_do_resumo(&r.resumo));
    }
    let id = respondendo.map(|r| r.postagem_id);
    let mudaram = com_o_chat(ui, c.form.id, move |frm| frm.data.postagens.trocar_a_respondida(id));
    repreencher_as_postagens(ui, c, &mudaram.unwrap_or_default());
}

/// A faixa da citação acima do campo (7.4; W `MessageInput.vue`, a `mensagemRespondendo`): quem
/// mandou a mensagem e o resumo dela, com o × "Cancelar resposta"; sem `citando`, escondida.
fn mostrar_a_faixa_da_resposta(ui: &mut Ui, c: &FrmChatComponents, citando: Option<&RespostaAMensagem>) {
    c.pnlRespondendoMensagem.set_visible(ui, citando.is_some());
    if let Some(r) = citando {
        c.lblRespondendoMensagem.set_text(ui, r.remetente.as_str());
        c.lblResumoRespondendoMensagem.set_text(ui, texto_do_resumo(&r.resumo));
    }
}

/// A contagem das respostas do cartão (W `BolhaPostagem.vue`).
pub fn texto_da_contagem(total: i32) -> String {
    match total {
        i32::MIN..=0 => aylis::tr("Nenhuma resposta ainda"),
        1 => aylis::tr("1 resposta"),
        n => aylis::tr_with("{0} respostas", &[&n]),
    }
}

/// O selo das respostas não lidas do cartão (W `BolhaPostagem.vue`).
pub fn texto_das_novas(novas: i32) -> String {
    if novas == 1 {
        aylis::tr("1 nova")
    } else {
        aylis::tr_with("{0} novas", &[&novas])
    }
}

/// A segunda linha da faixa da resposta (W `postagem?.titulo || resumoMensagem(...)`).
pub fn texto_do_resumo(resumo: &ResumoDaPostagem) -> String {
    match resumo {
        ResumoDaPostagem::Titulo(texto) | ResumoDaPostagem::Texto(texto) => texto.clone(),
        ResumoDaPostagem::Imagem => aylis::tr("Imagem"),
        ResumoDaPostagem::Audio => aylis::tr("Áudio"),
        ResumoDaPostagem::Arquivo => aylis::tr("Arquivo"),
    }
}

/// O texto do marcador (os da prévia da lista, 2.6; o do tipo desconhecido é o do Kotlin). Na
/// bolha, em itálico; cada linha do texto é uma linha da bolha.
pub fn texto_do_marcador(marcador: Marcador) -> String {
    match marcador {
        Marcador::Oculta => aylis::tr("Mensagem oculta"),
        Marcador::Imagem => aylis::tr("Imagem"),
        Marcador::AnexoOuChamada => aylis::tr("Anexo ou chamada"),
        Marcador::Figurinha => aylis::tr("Figurinha"),
        // A votação tem a bolha dela (7.15); o marcador fica para onde ela vai como texto (a
        // votação dentro de outra mensagem, que o servidor não cria).
        Marcador::Votacao => aylis::tr("📊 Votação"),
        Marcador::Localizacao => aylis::tr("Localização"),
        Marcador::Desconhecido => aylis::tr("Conteúdo que esta versão ainda não mostra"),
    }
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela). Antes de a lista ter a
/// conversa, o cabeçalho fica como está.
fn mostrar(ui: &mut Ui, c: FrmChatComponents, estado: EstadoDoChat) {
    mostrar_a_faixa_da_postagem(ui, &c, estado.respondendo.as_ref());
    mostrar_a_faixa_da_resposta(ui, &c, estado.citando.as_ref());
    postagem::mostrar_a_faixa(ui, &c, estado.postando);
    super::confirmacao::mostrar_a_faixa(ui, &c, estado.confirmando.as_ref());
    super::privado::mostrar_a_faixa(ui, &c, estado.encaminhando.as_ref(), !estado.anexos.is_empty());
    let algo_no_campo = !estado.anexos.is_empty()
        || estado.encaminhando.is_some()
        || super::codigo_no_campo::no_campo(ui, c.form.id)
        || !c.memMensagem.text(ui).trim().is_empty();
    mostrar_os_anexos(ui, &c, estado.anexos);
    // O "Emoji" do campo, com a permissão `emoji` (7.28).
    super::codigo_no_campo::mostrar_o_emoji(ui, &c);
    // O "+" fica sempre, como no web (GER-09, decisão de 2026-11-28): o "Código" não tem
    // permissão; cada item do menu segue a sua no `abrir_o_mais`.
    barra_de_gravacao::permitir(ui, &c, estado.pode_gravar, algo_no_campo);
    // A agendada não responde postagem: o servidor recusa (7.24).
    super::agendadas::permitir(
        ui,
        &c,
        estado.pode_agendar && estado.respondendo.is_none(),
        algo_no_campo,
    );
    let Some(cab) = estado.cabecalho else {
        return;
    };
    // A foto da pessoa ou a imagem do grupo (CON-09, CON-15), senão o emoji do grupo ou a inicial.
    // A foto é trocada sempre: a de antes pode ser de outra conversa ou de outra imagem.
    let guardadas = &mut ui.extension::<FotoDoCabecalho>().0;
    match &cab.foto {
        Some(identificador) => {
            guardadas.insert(c.form.id, identificador.clone());
        }
        None => {
            guardadas.remove(&c.form.id);
        }
    }
    let foto = cab.foto.as_deref().and_then(|id| fotos::foto(ui, id));
    if let Some(id) = ui.find_in(c.lytAvatarChat.id, AVATAR)
        && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
    {
        a.display_name = cab.titulo.clone();
        a.emoji = cab.emoji.clone().unwrap_or_default();
        a.presence = conversas::ligacao::presenca_do_avatar(cab.presenca);
        a.set_foto(foto);
    }
    // O avatar do grupo abre o "Dados do grupo"; o da direta, o perfil da pessoa (8.8), sem dica,
    // como o web.
    // Na janela separada (9.6), o avatar do grupo não abre o painel da principal.
    let abre = !cab.grupo || !separado(ui, c.form.id);
    c.pnlAvatar.set_cursor(
        ui,
        if abre {
            CursorShape::Pointer
        } else {
            CursorShape::Default
        },
    );
    c.pnlAvatar.set_hint(
        ui,
        if cab.grupo && abre {
            aylis::tr("Dados do grupo")
        } else {
            String::new()
        },
    );
    c.lblTitulo.set_text(ui, cab.titulo.as_str());
    c.bdgBot.set_visible(ui, cab.com_bot);
    ajustar_o_titulo(ui, &c);
    c.btnChamadaVoz.set_visible(ui, cab.chamada_de_voz);
    c.btnChamadaVideo.set_visible(ui, cab.chamada_de_video);
    // O "Compartilhar tela" (CHA-02): só com a captura no app (sem ela, a `CapturaAusente`).
    c.btnChamadaTela.set_visible(
        ui,
        cab.compartilhar_tela && crate::telas::chamada::pode_compartilhar_tela(ui),
    );
    // Na janela separada (9.6), sem os painéis da principal: o "Participantes e anexos" e as
    // "Pastas de mensagens" ficam escondidos (W `ChatHeader.vue` com o `popout`).
    let na_principal = !separado(ui, c.form.id);
    c.btnParticipantes.set_visible(ui, cab.grupo && na_principal);
    // As pastas só existem na direta (3.21).
    c.btnPastas.set_visible(ui, !cab.grupo && na_principal);
    mostrar_o_subtitulo(ui, &c, &cab);
    ui.invalidate();
}

/// O identificador da foto que o avatar do cabeçalho de cada chat mostra agora (o do último
/// estado), pelo form do chat (o da janela principal e os das janelas separadas), para a foto que
/// chega depois ([`foto_chegou`]) ir só ao cabeçalho de que ainda é.
#[derive(Default)]
struct FotoDoCabecalho(std::collections::HashMap<ComponentId, String>);

/// A foto `identificador` chegou ([`fotos`]): o avatar do cabeçalho de cada chat que ainda a
/// mostra a recebe. O chat que já fechou sai da lista.
pub(crate) fn foto_chegou(ui: &mut Ui, identificador: &str) {
    let forms: Vec<ComponentId> = ui
        .extension_ref::<FotoDoCabecalho>()
        .map(|f| {
            f.0.iter()
                .filter(|(_, id)| id.as_str() == identificador)
                .map(|(form, _)| *form)
                .collect()
        })
        .unwrap_or_default();
    for form in forms {
        let Some(c) = FrmChat::components_of(ui, form) else {
            ui.extension::<FotoDoCabecalho>().0.remove(&form);
            continue;
        };
        let foto = fotos::foto(ui, identificador);
        if let Some(id) = ui.find_in(c.lytAvatarChat.id, AVATAR)
            && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(id)
        {
            a.set_foto(foto);
        }
    }
    ui.invalidate();
}

/// O título vai até onde cabe e termina em "…", com a pílula "Bot" logo depois dele (como o web):
/// o `auto_size` do Label encolhe ao texto, mas não para na borda da linha.
pub(crate) fn ajustar_o_titulo(ui: &mut Ui, c: &FrmChatComponents) {
    let pilula = if c.bdgBot.visible(ui) {
        c.bdgBot.width(ui) + ANTES_DA_PILULA
    } else {
        0.0
    };
    // Antes do primeiro layout, a linha não tem largura: 0 é "sem limite", e o `on_resize` da
    // linha acerta depois.
    let livre = (c.lytLinhaTitulo.width(ui) - pilula).max(0.0);
    // Só quando muda: gravar a propriedade pede outra passada do layout (o `update_layout` refaz
    // até assentar).
    if (c.lblTitulo.max_width(ui) - livre).abs() >= 0.5 {
        c.lblTitulo.set_max_width(ui, livre);
    }
}

/// A segunda linha: só um dos textos à mostra, cada um na cor dele (o form decide a cor).
fn mostrar_o_subtitulo(ui: &mut Ui, c: &FrmChatComponents, cab: &CabecalhoDoChat) {
    let mut gravando = None;
    let mut digitando = None;
    let mut nesta_conversa = None;
    let mut comum = None;
    match &cab.subtitulo {
        SubtituloDoChat::Nenhum => {}
        SubtituloDoChat::Atividade { nomes, gravando: true } => {
            gravando = Some(texto_da_atividade(cab.grupo, nomes, true));
        }
        SubtituloDoChat::Atividade { nomes, gravando: false } => {
            digitando = Some(texto_da_atividade(cab.grupo, nomes, false));
        }
        SubtituloDoChat::Membros(nomes) => comum = Some(nomes.join(", ")),
        SubtituloDoChat::Presenca(presenca @ SubtituloPresenca::NestaConversa(_)) => {
            nesta_conversa = texto_da_presenca(presenca);
        }
        SubtituloDoChat::Presenca(presenca) => comum = texto_da_presenca(presenca),
    }
    c.actGravando.set_visible(ui, gravando.is_some());
    c.actGravando.set_active(ui, gravando.is_some());
    c.actDigitando.set_visible(ui, digitando.is_some());
    c.actDigitando.set_active(ui, digitando.is_some());
    mostrar_a_atividade_no_campo(ui, c, gravando.as_deref(), digitando.as_deref());
    let com_texto = gravando.is_some() || digitando.is_some() || nesta_conversa.is_some() || comum.is_some();
    // A janela separada (9.6) acompanha o título (a conversa renomeada também).
    telas::janela_conversa::ligacao::titulo_mudou(ui, c.form.id, cab.titulo.as_str());
    for (rotulo, texto) in [
        (c.lblGravando, gravando),
        (c.lblDigitando, digitando),
        (c.lblNestaConversa, nesta_conversa),
        (c.lblSubtitulo, comum),
    ] {
        rotulo.set_visible(ui, texto.is_some());
        rotulo.set_text(ui, texto.unwrap_or_default());
    }
    c.lytSubtitulo.set_visible(ui, com_texto);
}

/// Acima do campo, como no web (`MessageInput.vue`, 3.17): a linha na borda de cima do campo, na
/// cor de quem grava (vence) ou de quem digita, pulsando; e, com o chat no fim, o chip com os
/// pontinhos e o texto do cabeçalho ([`ajustar_o_chip`]). O form desenha; aqui só se decide.
fn mostrar_a_atividade_no_campo(ui: &mut Ui, c: &FrmChatComponents, gravando: Option<&str>, digitando: Option<&str>) {
    let texto = gravando.or(digitando);
    let com_atividade = texto.is_some();
    let gravacao = gravando.is_some();
    if c.lytLinhaAtividade.visible(ui) != com_atividade {
        c.lytLinhaAtividade.set_visible(ui, com_atividade);
        // O pulso (em laço) só anda com a linha à mostra: escondida, ela pintaria à toa.
        if com_atividade {
            if let Err(erro) = ui.start_animation(c.anmPulsoAtividade.id) {
                tracing::debug!("o pulso da linha de quem digita não começou: {erro}");
            }
        } else {
            ui.stop_animations(c.lytLinhaAtividade.id);
        }
    }
    c.lytLinhaGravando.set_visible(ui, gravacao);
    c.lytLinhaDigitando.set_visible(ui, com_atividade && !gravacao);
    c.actChipGravando.set_visible(ui, gravacao);
    c.actChipGravando.set_active(ui, gravacao);
    c.actChipDigitando.set_visible(ui, com_atividade && !gravacao);
    c.actChipDigitando.set_active(ui, com_atividade && !gravacao);
    c.lblChipAtividade.set_text(ui, texto.unwrap_or_default());
    ajustar_o_chip(ui, c);
}

/// O chip de quem digita ou grava: à mostra com a linha da atividade e o chat no fim ([`NO_FIM`],
/// como o web), na largura do texto. O `Panel` não encolhe aos filhos (IR-42): a largura soma o
/// padding do chip, os pontinhos com a margem e o texto, até a largura da área.
fn ajustar_o_chip(ui: &mut Ui, c: &FrmChatComponents) {
    let mostrar = c.lytLinhaAtividade.visible(ui) && distancia_da_lista(ui, c) <= NO_FIM;
    if mostrar {
        let por_fora = |id: ComponentId, ui: &Ui| ui.control(id).map_or(0.0, |cb| cb.margins().horizontal());
        let pontos = c.actChipDigitando.width(ui) as f32 + por_fora(c.actChipDigitando.id, ui);
        let padding = ui
            .control(c.pnlChipAtividade.id)
            .map_or(0.0, |cb| cb.padding().horizontal());
        let texto = ui.preferred_size(c.lblChipAtividade.id).width;
        let area = ui.control(c.lytAtividadeAcima.id).map_or(0.0, |cb| {
            (cb.bounds().width - cb.padding().horizontal() - por_fora(c.pnlChipAtividade.id, ui)).max(0.0)
        });
        let mut largura = (padding + pontos + texto).ceil();
        // Antes do primeiro layout, a área não tem largura: sem limite, e a rolagem acerta depois.
        if area > 0.0 {
            largura = largura.min(area);
        }
        if (c.pnlChipAtividade.width(ui) - f64::from(largura)).abs() >= 0.5 {
            c.pnlChipAtividade.set_width(ui, f64::from(largura));
        }
    }
    if c.pnlChipAtividade.visible(ui) != mostrar {
        c.pnlChipAtividade.set_visible(ui, mostrar);
    }
}

/// "Digitando..." e "Gravando áudio..." na direta; no grupo, quem (os textos do web, com o
/// singular do Kotlin para uma pessoa a mais).
pub fn texto_da_atividade(grupo: bool, nomes: &[String], gravando: bool) -> String {
    if !grupo {
        return if gravando {
            aylis::tr("Gravando áudio...")
        } else {
            aylis::tr("Digitando...")
        };
    }
    let (uma, varias) = if gravando {
        (aylis::tr("está gravando áudio"), aylis::tr("estão gravando áudio"))
    } else {
        (aylis::tr("está digitando"), aylis::tr("estão digitando"))
    };
    match nomes {
        [] => String::new(),
        // Sem letra própria, o modelo fica fora do catálogo de textos.
        [a] => format!("{a} {uma}..."),
        [a, b] => aylis::tr_with("{0} e {1} {2}...", &[a, b, &varias]),
        [a, b, c] => aylis::tr_with("{0}, {1} e {2} {3}...", &[a, b, c, &varias]),
        [a, b, c, _] => aylis::tr_with("{0}, {1}, {2} e outra 1 pessoa {3}...", &[a, b, c, &varias]),
        [a, b, c, resto @ ..] => aylis::tr_with(
            "{0}, {1}, {2} e outras {3} pessoas {4}...",
            &[a, b, c, &resto.len().to_string(), &varias],
        ),
    }
}

/// A presença do outro da direta, como o web; `None` sem nada a dizer.
pub fn texto_da_presenca(presenca: &SubtituloPresenca) -> Option<String> {
    // "ausente · visto por último ..." (web `17c49a4`).
    let com_visto = |texto: String, visto: &Option<VistoPorUltimo>| match visto {
        Some(visto) => format!("{texto} · {}", texto_do_visto(visto)),
        None => texto,
    };
    match presenca {
        SubtituloPresenca::NestaConversa(visto) => Some(com_visto(aylis::tr("nesta conversa"), visto)),
        SubtituloPresenca::AtivoAgora => Some(aylis::tr("ativo agora")),
        SubtituloPresenca::Ausente(visto) => Some(com_visto(aylis::tr("ausente"), visto)),
        SubtituloPresenca::Visto(visto) => Some(texto_do_visto(visto)),
        SubtituloPresenca::Nenhum => None,
    }
}

fn texto_do_visto(visto: &VistoPorUltimo) -> String {
    match visto {
        VistoPorUltimo::Hoje { hora } => aylis::tr_with("visto por último hoje às {0}", &[hora]),
        VistoPorUltimo::Ontem { hora } => aylis::tr_with("visto por último ontem às {0}", &[hora]),
        VistoPorUltimo::Em { data, hora } => aylis::tr_with("visto por último em {0} às {1}", &[data, hora]),
    }
}

/// O avatar do grupo e o "Participantes e anexos" (dos handlers do form): o "Dados do grupo" à
/// direita (2.14). Na direta, nada.
pub fn abrir_o_grupo(ui: &mut Ui, vm: &ChatViewModel) -> Result<(), aylis::Error> {
    let Some(nucleo) = crate::telas::nucleo(ui).filter(|_| vm.grupo()) else {
        return Ok(());
    };
    dados_do_grupo::ligacao::abrir(ui, &nucleo, vm.conversa_id()).map(drop)
}

/// O "Pastas de mensagens" do cabeçalho (do handler do form; 3.21): abre ou fecha o painel das
/// pastas à direita. No grupo, nada (o botão nem aparece). O botão fica marcado com o painel
/// aberto, depois do clique (o clique também muda a marca dele).
pub fn alternar_as_pastas(ui: &mut Ui, vm: &ChatViewModel) -> Result<(), aylis::Error> {
    let Some(nucleo) = crate::telas::nucleo(ui).filter(|_| !vm.grupo()) else {
        return Ok(());
    };
    let resultado = pastas::ligacao::alternar(ui, &nucleo, vm.conversa_id());
    ui.poster().post(pastas::ligacao::marcar_o_botao);
    resultado
}

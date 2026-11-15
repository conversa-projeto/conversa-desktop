//! A transcrição embaixo de cada áudio (TODO 4.13, FC-409, ANX-12; W `TranscricaoAudio.vue`; K o
//! `TranscricaoNaBolha` do `Audio.kt`), com o [`TranscricoesRepositorio`] do núcleo:
//!
//! - concluída: o texto (ou "(nenhuma fala reconhecida)"), como texto, nunca como HTML;
//! - processando: a roda e "Transcrevendo...", e a consulta a cada 3 s até terminar (a pedida por
//!   outra pessoa também);
//! - senão, com o transcritor no servidor: o "Transcrever" ("Não foi possível transcrever. Tentar
//!   de novo" depois do erro), desligado enquanto o pedido está no ar. Sem o transcritor (o `GET
//!   /recursos` da 4.12, ou o 400 ao pedir), o botão some, e o já transcrito continua;
//! - o motivo do erro do transcritor, ou o da API que não respondeu, embaixo (o `mensagemErro` do
//!   web);
//! - a minha ainda saindo (`local:`) não tem.
//!
//! O resultado vai ao banco em todas as mensagens com o mesmo áudio, e a lista refaz as linhas. Os
//! pedidos no ar, os erros e a recusa (o estado do repositório) e os recursos do servidor refazem
//! as linhas à vista pela ponte do chat.

use std::collections::HashMap;

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_dados::{EstadoDasTranscricoes, Nucleo, PREFIXO_LOCAL, TranscricoesRepositorio};
use conversa_modelo::mensagem::{Conteudo, StatusTranscricao};

use super::ligacao::peca_da_copia;
use crate::generated::{ActivityIndicator, Button, FrmChatComponents, Label, Layout};
use crate::telas::ponte::Ponte;

/// O que fica embaixo do áudio, no lugar da transcrição.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParteDaTranscricao {
    /// O texto da transcrição concluída.
    Texto(String),
    /// A roda e "Transcrevendo...".
    Transcrevendo,
    /// O "Transcrever" (ou o "Tentar de novo"), desligado enquanto o pedido está no ar.
    Botao { texto: String, ligado: bool },
    /// Nada (sem o transcritor, e nada transcrito).
    Nada,
}

/// A transcrição de um áudio na bolha: a parte e o erro embaixo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VistaDaTranscricao {
    pub parte: ParteDaTranscricao,
    pub erro: Option<String>,
}

/// O que a bolha mostra da transcrição do áudio `conteudo`: `None` esconde o lugar (a minha ainda
/// saindo, ou sem o transcritor e sem nada a mostrar). `desligada`: o servidor não tem o
/// transcritor; `estado`: o do repositório; `erro_da_api`: o pedido que não foi.
pub fn vista_da_transcricao(
    conteudo: &Conteudo,
    desligada: bool,
    estado: &EstadoDasTranscricoes,
    erro_da_api: Option<&str>,
) -> Option<VistaDaTranscricao> {
    let identificador = conteudo.conteudo.as_str();
    if identificador.is_empty() || identificador.starts_with(PREFIXO_LOCAL) {
        return None;
    }
    let parte = match conteudo.transcricao_status {
        StatusTranscricao::Concluida => ParteDaTranscricao::Texto(if conteudo.transcricao.trim().is_empty() {
            aylis::tr("(nenhuma fala reconhecida)")
        } else {
            conteudo.transcricao.clone()
        }),
        StatusTranscricao::Processando => ParteDaTranscricao::Transcrevendo,
        StatusTranscricao::Erro if !desligada => ParteDaTranscricao::Botao {
            texto: aylis::tr("Não foi possível transcrever. Tentar de novo"),
            ligado: !estado.pedindo.contains(identificador),
        },
        StatusTranscricao::Nenhuma if !desligada => ParteDaTranscricao::Botao {
            texto: aylis::tr("Transcrever"),
            ligado: !estado.pedindo.contains(identificador),
        },
        StatusTranscricao::Erro | StatusTranscricao::Nenhuma => ParteDaTranscricao::Nada,
    };
    let erro = estado
        .erros
        .get(identificador)
        .cloned()
        .or_else(|| erro_da_api.map(str::to_owned));
    (parte != ParteDaTranscricao::Nada || erro.is_some()).then_some(VistaDaTranscricao { parte, erro })
}

/// O que o chat aberto guarda (no `Ui`): o erro da API de cada pedido que não foi, até o próximo, e
/// o último estado que refez as linhas.
#[derive(Default)]
struct TranscricoesDoChat {
    form: Option<ComponentId>,
    erros_da_api: HashMap<String, String>,
    visto: Option<(bool, EstadoDasTranscricoes)>,
}

/// O guardado do chat `form` (o de outro chat é esquecido).
fn do_chat(ui: &mut Ui, form: ComponentId) -> &mut TranscricoesDoChat {
    let guardado = ui.extension::<TranscricoesDoChat>();
    if guardado.form != Some(form) {
        *guardado = TranscricoesDoChat {
            form: Some(form),
            ..TranscricoesDoChat::default()
        };
    }
    guardado
}

/// As peças da transcrição de um áudio (as de uma cópia do modelo).
#[derive(Clone, Copy)]
struct PecasDaTranscricao {
    lugar: Layout,
    texto: Label,
    transcrevendo: Layout,
    roda: ActivityIndicator,
    botao: Button,
    erro: Label,
}

impl PecasDaTranscricao {
    fn da_copia(ui: &Ui, c: &FrmChatComponents, minha: bool, copia: ComponentId) -> Option<Self> {
        let (modelo, pecas) = if minha {
            (
                c.lytAudioPropria.id,
                [
                    c.lytTranscricaoPropria.id,
                    c.lblTranscricaoPropria.id,
                    c.lytTranscrevendoPropria.id,
                    c.actTranscrevendoPropria.id,
                    c.btnTranscreverPropria.id,
                    c.lblErroTranscricaoPropria.id,
                ],
            )
        } else {
            (
                c.lytAudioOutro.id,
                [
                    c.lytTranscricaoOutro.id,
                    c.lblTranscricaoOutro.id,
                    c.lytTranscrevendoOutro.id,
                    c.actTranscrevendoOutro.id,
                    c.btnTranscreverOutro.id,
                    c.lblErroTranscricaoOutro.id,
                ],
            )
        };
        let [lugar, texto, transcrevendo, roda, botao, erro] = pecas.map(|peca| peca_da_copia(ui, modelo, peca, copia));
        Some(Self {
            lugar: Layout { id: lugar? },
            texto: Label { id: texto? },
            transcrevendo: Layout { id: transcrevendo? },
            roda: ActivityIndicator { id: roda? },
            botao: Button { id: botao? },
            erro: Label { id: erro? },
        })
    }
}

/// A transcrição do áudio `conteudo` na cópia `copia` do modelo (o `on_bind`, pelo
/// `audio::preencher`). A processando passa a ser consultada.
pub(crate) fn preencher(ui: &mut Ui, c: &FrmChatComponents, minha: bool, copia: ComponentId, conteudo: &Conteudo) {
    let Some(p) = PecasDaTranscricao::da_copia(ui, c, minha, copia) else {
        return;
    };
    let transcricoes = crate::telas::nucleo(ui).and_then(|n| n.transcricoes().cloned());
    let vista = transcricoes.as_ref().and_then(|t| {
        let form = c.form.id;
        let erro_da_api = do_chat(ui, form).erros_da_api.get(&conteudo.conteudo).cloned();
        vista_da_transcricao(conteudo, t.desligada(), &t.estado().atual(), erro_da_api.as_deref())
    });
    p.lugar.set_visible(ui, vista.is_some());
    let Some(vista) = vista else {
        return;
    };
    let parte = &vista.parte;
    p.texto.set_visible(ui, matches!(parte, ParteDaTranscricao::Texto(_)));
    p.transcrevendo
        .set_visible(ui, *parte == ParteDaTranscricao::Transcrevendo);
    p.roda.set_active(ui, *parte == ParteDaTranscricao::Transcrevendo);
    p.botao
        .set_visible(ui, matches!(parte, ParteDaTranscricao::Botao { .. }));
    match parte {
        ParteDaTranscricao::Texto(texto) => p.texto.set_text(ui, texto.clone()),
        ParteDaTranscricao::Transcrevendo => {
            if let Some(transcricoes) = &transcricoes {
                transcricoes.acompanhar(&conteudo.conteudo);
            }
        }
        ParteDaTranscricao::Botao { texto, ligado } => {
            p.botao.set_text(ui, texto.clone());
            p.botao.set_enabled(ui, *ligado);
            let (form, identificador) = (c.form.id, conteudo.conteudo.clone());
            ui.on(p.botao.id, "on_click", move |ui, _, _| {
                transcrever(ui, form, &identificador)
            });
        }
        ParteDaTranscricao::Nada => {}
    }
    p.erro.set_visible(ui, vista.erro.is_some());
    p.erro.set_text(ui, vista.erro.unwrap_or_default());
}

/// "Transcrever" / "Tentar de novo": o pedido vai fora da tela; o que não foi fica embaixo.
fn transcrever(ui: &mut Ui, form: ComponentId, identificador: &str) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(transcricoes) = nucleo.transcricoes().cloned() else {
        return;
    };
    do_chat(ui, form).erros_da_api.remove(identificador);
    let poster = ui.poster();
    let (identificador, leitura) = (identificador.to_owned(), nucleo.clone());
    nucleo.rt().spawn(async move {
        let erro = transcricoes
            .transcrever(&identificador)
            .await
            .err()
            .map(|erro| crate::mensagens::erro_api(&erro, &crate::telas::login::nome_do_servidor(&leitura)));
        poster.post_to(form, move |ui| {
            if let Some(erro) = erro {
                do_chat(ui, form).erros_da_api.insert(identificador, erro);
            }
            refazer_as_linhas(ui, form);
        });
    });
}

/// O form do chat acaba de abrir: os pedidos, os erros, a recusa e os recursos do servidor refazem
/// as linhas à vista.
pub(crate) fn acompanhar(ponte: &mut Ponte, nucleo: &Nucleo, c: FrmChatComponents) {
    let Some(transcricoes) = nucleo.transcricoes().cloned() else {
        return;
    };
    let form = c.form.id;
    let (estado, recursos) = (transcricoes.estado().assinar(), nucleo.recursos().recursos().assinar());
    let repositorio = transcricoes.clone();
    ponte.estado(estado, move |ui, _| mudou(ui, form, &repositorio));
    ponte.estado(recursos, move |ui, _| mudou(ui, form, &transcricoes));
}

/// O estado do repositório ou os recursos mudaram: refaz as linhas, se mudou o que elas mostram.
fn mudou(ui: &mut Ui, form: ComponentId, transcricoes: &TranscricoesRepositorio) {
    let agora = (transcricoes.desligada(), transcricoes.estado().atual());
    let guardado = do_chat(ui, form);
    if guardado.visto.as_ref() != Some(&agora) {
        guardado.visto = Some(agora);
        refazer_as_linhas(ui, form);
    }
}

/// As linhas à vista são preenchidas e medidas de novo (o lugar da transcrição muda de altura).
fn refazer_as_linhas(ui: &mut Ui, form: ComponentId) {
    if let Some(c) = crate::generated::FrmChat::components_of(ui, form)
        && ui.contains(c.lstMensagens.id)
    {
        VirtualList::refresh(ui, c.lstMensagens.id);
    }
}

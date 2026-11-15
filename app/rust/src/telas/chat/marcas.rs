//! As marcas das pastas nas bolhas do chat da direta (TODO 3.22, FC-318, MSG-23; W
//! `MessageBubble.vue` e o `pastasDaMensagem` do `MessageList.vue`; K `MarcasDePasta`): até três
//! bolinhas na cor da pasta, das pastas da mensagem que estão na lista da conversa, na ordem da
//! mensagem ([`marcas_da_mensagem`]).
//!
//! - **Na minha**, atrás do ✓ do status, sobrepostas e mais claras, sem mudar a altura da linha; a
//!   dica diz em que pastas ela está ("Na pasta Trabalho, Receitas"). A de chamada, que não tem o ✓,
//!   mostra as bolinhas no mesmo lugar (o web as põe lado a lado, clicáveis);
//! - **na de outra pessoa**, ao lado da bolha, embaixo, lado a lado; o clique abre a pasta (a
//!   [`crate::telas::pasta_aberta`]), e a dica tem o nome dela ("Pasta Trabalho").
//!
//! As marcas vêm da mensagem (o `pastas` do banco, que o `PastasRepositorio` muda ao pôr, tirar e no
//! WS 67), e a cor e o nome, da lista de pastas da conversa: a direta lê a lista ao abrir (o
//! `usarConversa` do web), e a lista que muda (outra cor, outro nome, a pasta que sumiu) refaz as
//! linhas. A conversa que não é direta não tem marcas.
//!
//! As bolinhas ficam no form (`lytPastasPropria` dentro da coluna do status e `lytPastasOutro` na
//! linha, os dois `FlowLayout`), com margens negativas para não mudar a altura da linha nem mexer no
//! resto do modelo. Na de outra pessoa, a largura da bolha só se sabe ao preenchê-la: o código põe
//! a margem esquerda das bolinhas depois dela.
//!
//! "Ver na conversa", da pasta aberta, também passa por aqui ([`mostrar_a_mensagem`]).

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::prelude::*;
use conversa_dados::{Nucleo, PastasPorConversa};
use conversa_modelo::pasta::{Pasta, marcas_da_mensagem, rgb_da_cor};

use crate::generated::{FlowLayout, FrmChat, FrmChatComponents, Panel};
use crate::telas::Ponte;

/// O vão entre a bolha de outra pessoa e as bolinhas dela (o `gap` da linha do web).
const VAO_DAS_MARCAS: f32 = 4.0;

/// As pastas da conversa do chat aberto, para o `on_bind` das linhas (no `Ui`: a lista do form não
/// muda por isso). Valem para o form que as recebeu.
#[derive(Default)]
struct PastasDoChat {
    form: Option<ComponentId>,
    pastas: Vec<Pasta>,
}

/// O chat `c` da conversa `conversa_id` acaba de abrir: na direta, lê as pastas da conversa e
/// acompanha a lista delas (a ponte é a do chat e cai com ele).
pub(crate) fn acompanhar(ponte: &mut Ponte, nucleo: &Nucleo, c: FrmChatComponents, conversa_id: i64) {
    let Some(repositorio) = nucleo.pastas() else {
        return;
    };
    if !crate::telas::pastas::e_direta(nucleo, conversa_id) {
        return;
    }
    let lista = repositorio.pastas().assinar();
    let leitura = nucleo.clone();
    nucleo.rt().spawn(async move {
        if let Some(pastas) = leitura.pastas() {
            // A falha fica no registro (o repositório já a registra): sem a lista, sem marcas.
            let _ = pastas.carregar(conversa_id).await;
        }
    });
    ponte.estado(lista, move |ui, mapa: PastasPorConversa| {
        lista_mudou(ui, c, mapa.get(&conversa_id).cloned());
    });
}

/// A lista de pastas da conversa mudou: as linhas à vista são preenchidas de novo (a cor, o nome,
/// a pasta que sumiu).
fn lista_mudou(ui: &mut Ui, c: FrmChatComponents, pastas: Option<Vec<Pasta>>) {
    let pastas = pastas.unwrap_or_default();
    let guardadas = ui.extension::<PastasDoChat>();
    if guardadas.form == Some(c.form.id) && guardadas.pastas == pastas {
        return;
    }
    guardadas.form = Some(c.form.id);
    guardadas.pastas = pastas;
    if ui.contains(c.lstMensagens.id) {
        VirtualList::refresh(ui, c.lstMensagens.id);
    }
}

/// As pastas da conversa do chat `form` (vazia fora da direta, ou antes de a lista chegar).
fn pastas_do_chat(ui: &Ui, form: ComponentId) -> Vec<Pasta> {
    ui.extension_ref::<PastasDoChat>()
        .filter(|p| p.form == Some(form))
        .map(|p| p.pastas.clone())
        .unwrap_or_default()
}

/// A cor da bolinha: a da pasta (dado do servidor; a que não for `#rrggbb` vale a principal do
/// tema, doc 01 §10.17), mais clara (`alfa`, de 0 a 100). A da pasta vai como `#RRGGBBAA`: a cor
/// gravada em tempo de execução não aceita o `#hex/NN` do tema (IR-48); a principal fica com o
/// nome (`primaria/NN`), que acompanha o tema.
pub fn cor_da_marca(cor: &str, alfa: u8) -> String {
    let alfa = alfa.min(100);
    match rgb_da_cor(cor) {
        Some(rgb) => format!("#{rgb:06X}{:02X}", (u32::from(alfa) * 255 + 50) / 100),
        None => format!("primaria/{alfa}"),
    }
}

/// A dica das bolinhas da minha: em que pastas ela está.
pub fn dica_da_minha(pastas: &[&Pasta]) -> String {
    let nomes: Vec<&str> = pastas.iter().map(|p| p.nome.as_str()).collect();
    aylis::tr_with("Na pasta {0}", &[&nomes.join(", ")])
}

/// A dica da bolinha na de outra pessoa (o clique abre a pasta).
pub fn dica_da_marca(pasta: &Pasta) -> String {
    aylis::tr_with("Pasta {0}", &[&pasta.nome])
}

/// As bolinhas da linha do item `indice`, com as pastas `ids` da mensagem (vazio: nenhuma, como no
/// cartão da postagem). Na de outra pessoa, elas ficam depois da bolha de `largura`.
pub(crate) fn preencher(ui: &mut Ui, c: &FrmChatComponents, indice: usize, ids: &[i64], minha: bool, largura: f32) {
    let lista = c.lstMensagens.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(propria), Some(outra)) = (parte(ui, c.lytPastasPropria.id), parte(ui, c.lytPastasOutro.id)) else {
        return;
    };
    let modelos = if minha {
        [c.pnlMarcaPropria1.id, c.pnlMarcaPropria2.id, c.pnlMarcaPropria3.id]
    } else {
        [c.pnlMarcaOutro1.id, c.pnlMarcaOutro2.id, c.pnlMarcaOutro3.id]
    };
    let Some(bolinhas) = modelos
        .into_iter()
        .map(|modelo| parte(ui, modelo).map(|id| Panel { id }))
        .collect::<Option<Vec<_>>>()
    else {
        return;
    };
    let pastas = if ids.is_empty() {
        Vec::new()
    } else {
        pastas_do_chat(ui, c.form.id)
    };
    let marcas = marcas_da_mensagem(ids, &pastas);
    let (lugar, sem_uso) = if minha {
        (FlowLayout { id: propria }, FlowLayout { id: outra })
    } else {
        (FlowLayout { id: outra }, FlowLayout { id: propria })
    };
    sem_uso.set_visible(ui, false);
    lugar.set_visible(ui, !marcas.is_empty());
    if marcas.is_empty() {
        return;
    }
    let dica_da_minha = dica_da_minha(&marcas);
    let conversa_id = marcas[0].conversa_id;
    for (indice, bolinha) in bolinhas.into_iter().enumerate() {
        let Some(pasta) = marcas.get(indice) else {
            bolinha.set_visible(ui, false);
            continue;
        };
        bolinha.set_visible(ui, true);
        if minha {
            bolinha.set_fill(ui, cor_da_marca(&pasta.cor, 70));
            bolinha.set_hint(ui, dica_da_minha.as_str());
        } else {
            bolinha.set_fill(ui, cor_da_marca(&pasta.cor, 80));
            bolinha.set_hint(ui, dica_da_marca(pasta));
            let pasta_id = pasta.id;
            // A linha passa a outra mensagem: o clique troca a cada preenchimento.
            ui.on(bolinha.id, "on_click", move |ui, _, _| {
                ui.poster().post(move |ui| abrir_a_pasta(ui, conversa_id, pasta_id));
            });
        }
    }
    if !minha {
        // Depois da bolha: a margem esquerda é a largura dela (as outras, as do form).
        let margens = ui.control(outra).map(|cb| cb.margins()).unwrap_or_default();
        lugar.set_margins(
            ui,
            format!(
                "{},{},{},{}",
                largura + VAO_DAS_MARCAS,
                margens.top,
                margens.right,
                margens.bottom
            ),
        );
    }
}

/// O clique na bolinha: a pasta abre por cima do chat.
fn abrir_a_pasta(ui: &mut Ui, conversa_id: i64, pasta_id: i64) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if let Err(erro) = crate::telas::pasta_aberta::ligacao::abrir(ui, &nucleo, conversa_id, pasta_id) {
        tracing::warn!("a pasta não abriu: {erro}");
    }
}

/// "Ver na conversa" (da pasta aberta): a mensagem `mensagem_id` no meio da lista do chat aberto, se
/// ela já está carregada. Devolve se achou. A que ainda não foi carregada espera o "Ir para a
/// mensagem" (7.8, FC-505), que busca em volta dela.
pub(crate) fn mostrar_a_mensagem(ui: &mut Ui, mensagem_id: i64) -> bool {
    let Some((c, _)) = super::ligacao::aberto(ui) else {
        return false;
    };
    let Some(indice) = ui
        .form_instance::<FrmChat>(c.form.id)
        .and_then(|frm| frm.data.mensagens.iter().position(|m| m.id == mensagem_id))
    else {
        return false;
    };
    VirtualList::scroll_to_item(ui, c.lstMensagens.id, indice, ScrollAlign::Center, 0.0);
    super::ligacao::agendar_a_olhada(ui, c.form.id);
    true
}

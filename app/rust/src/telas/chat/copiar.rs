//! O "Copiar" do menu da mensagem (TODO 7.10, FC-507, ENV-19; W `MessageBubble.vue`
//! `copiarMensagem` e o alvo do clique do `MensagemAcoes.vue`; K `ChatViewModel.copiar` e
//! `AcoesMensagem.kt`; doc 03 §7.4).
//!
//! - **O item** aparece na mensagem com texto ou imagem ([`copia`], a regra do Kotlin); o web o
//!   mostra sempre e, sem nada, não copia nada;
//! - **o que se copia depende de onde foi o clique** ([`o_que_copiar`]): numa imagem (da bolha ou da
//!   citação), aquela imagem; com o texto da mensagem selecionado, só a seleção (a seleção parcial
//!   do `Markdown`, IR-03); no texto, os textos; no resto da bolha (o botão de ações, a hora, a
//!   borda), a primeira imagem e, sem ela, os textos;
//! - **os textos** vão como vieram, um por linha (o *markdown* cru, como o web e o Kotlin); a
//!   seleção vai como aparece, com o espaço fixo do recuo e da linha vazia de volta a espaço comum;
//! - **o texto** vai pelo `ClipboardService` do Aylis, o mesmo do "Copiar" do `Markdown` e do Ctrl+C
//!   do campo (nos testes, um falso; sem janela, nenhum); **a imagem**, pelo "Copiar imagem" do
//!   visualizador (4.7, [`copiar_a_origem`]), na [`AreaDeTransferencia`] do `conversa-sistema` (o
//!   contorno da IR-04: o PNG, os pixels e o arquivo), com a falsa nos testes;
//! - sem aviso, como no web ("silently fail"): o registro diz se copiou, sem o conteúdo.
//!
//! [`AreaDeTransferencia`]: conversa_sistema::AreaDeTransferencia

use std::collections::HashMap;

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa_modelo::mensagem::{Mensagem, TipoConteudo};

use super::midia::{OrigemDoAnexo, origem_do_conteudo};
use crate::generated::FrmChatComponents;
use crate::telas::visualizador::ligacao::copiar_a_origem;

/// O espaço fixo que a bolha põe no recuo e na linha vazia do texto (`ligacao`).
const ESPACO_FIXO: char = '\u{A0}';

/// Onde foi o clique que abriu o menu (W `AlvoCopia`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AlvoDaCopia {
    /// Nem no texto nem numa imagem: o botão de ações, a hora, a borda da bolha.
    #[default]
    Nada,
    /// No texto da mensagem.
    Texto,
    /// Numa imagem da bolha ou da citação: aquela imagem.
    Imagem(OrigemDoAnexo),
}

/// O que o "Copiar" do menu aberto leva em conta: onde foi o clique e o texto que estava
/// selecionado na mensagem quando o menu abriu (o clique no "Copiar" tira o foco do texto, e a
/// seleção some com ele).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CopiaDoMenu {
    pub alvo: AlvoDaCopia,
    pub selecao: Option<String>,
}

/// O que vai para a área de transferência.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Copia {
    Texto(String),
    Imagem(OrigemDoAnexo),
}

/// A mensagem tem o que copiar (K `AcoesMensagem.kt`, `temTexto`): um texto ou uma imagem.
pub fn copia(mensagem: &Mensagem) -> bool {
    mensagem
        .conteudos
        .iter()
        .any(|c| matches!(c.tipo, TipoConteudo::Texto | TipoConteudo::Imagem))
}

/// O que copiar da `mensagem` com o menu aberto em `menu` (W `copiarMensagem`; K
/// `ChatViewModel.copiar`): a imagem do clique; senão, a seleção; senão, no clique fora do texto,
/// a primeira imagem com a origem válida; senão, os textos, pela ordem, um por linha. `None`: nada
/// a copiar.
pub fn o_que_copiar(mensagem: &Mensagem, menu: &CopiaDoMenu) -> Option<Copia> {
    if let AlvoDaCopia::Imagem(origem) = &menu.alvo {
        return Some(Copia::Imagem(origem.clone()));
    }
    if let Some(selecao) = menu.selecao.as_deref().filter(|s| !s.trim().is_empty()) {
        return Some(Copia::Texto(selecao.to_owned()));
    }
    let mut conteudos: Vec<_> = mensagem.conteudos.iter().collect();
    conteudos.sort_by_key(|c| c.ordem);
    if menu.alvo == AlvoDaCopia::Nada
        && let Some(origem) = conteudos
            .iter()
            .filter(|c| c.tipo == TipoConteudo::Imagem)
            .find_map(|c| origem_do_conteudo(mensagem, c))
    {
        return Some(Copia::Imagem(origem));
    }
    let textos: Vec<&str> = conteudos
        .iter()
        .filter(|c| c.tipo == TipoConteudo::Texto)
        .map(|c| c.conteudo.as_str())
        .collect();
    let texto = textos.join("\n");
    (!texto.trim().is_empty()).then_some(Copia::Texto(texto))
}

/// O texto selecionado como ele aparece: o espaço fixo do recuo volta a espaço comum, e a linha
/// vazia (só o espaço fixo) fica vazia.
pub fn sem_espaco_fixo(selecao: &str) -> String {
    selecao
        .split('\n')
        .map(|linha| {
            if linha.chars().all(|c| c == ESPACO_FIXO) {
                String::new()
            } else {
                linha.replace(ESPACO_FIXO, " ")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// As imagens das peças das linhas à mostra (a cópia do painel de cada uma), no `Ui`: o clique
/// direito numa delas copia aquela imagem. O preenchimento da peça põe e tira
/// ([`registrar_a_imagem`]).
#[derive(Default)]
struct ImagensDasPecas(HashMap<ComponentId, OrigemDoAnexo>);

/// O painel `painel` (uma peça da linha) mostra a imagem de `origem` agora; `None`: não mostra
/// imagem (o vídeo, o arquivo, a imagem sem origem válida).
pub(crate) fn registrar_a_imagem(ui: &mut Ui, painel: ComponentId, origem: Option<&OrigemDoAnexo>) {
    let imagens = &mut ui.extension::<ImagensDasPecas>().0;
    match origem {
        Some(origem) => {
            imagens.insert(painel, origem.clone());
        }
        None => {
            imagens.remove(&painel);
        }
    }
}

/// Os textos da mensagem nas linhas do chat: o da bolha, o de antes das peças e o da postagem.
fn textos_da_linha(c: &FrmChatComponents) -> [ComponentId; 5] {
    [
        c.mdTextoOutro.id,
        c.mdTextoPropria.id,
        c.mdTextoAntesOutro.id,
        c.mdTextoAntesPropria.id,
        c.mdTextoPostagem.id,
    ]
}

/// Os trechos de texto entre as peças da linha `indice` (a bolha na ordem, `midia::bolha_na_ordem`):
/// o `Markdown` de cada cópia da peça, o último filho dela.
fn trechos_da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Vec<ComponentId> {
    let lista = c.lstMensagens.id;
    [c.lytAnexosOutro.id, c.lytAnexosPropria.id]
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, lista, indice, modelo))
        .flat_map(|lugar| ui.children(lugar).to_vec())
        .filter_map(|copia| ui.children(copia).last().copied())
        .filter(|&id| ui.get::<aylis::prelude::Markdown>(id).is_some())
        .collect()
}

/// Onde caiu o clique em `peca`, da linha `indice` (W `alvoDoClique`: `closest('img')` e
/// `[data-conteudo-texto]`): no texto da mensagem, numa imagem (a peça ou algo dentro dela) ou em
/// nenhum dos dois.
pub(crate) fn alvo_da_peca(ui: &Ui, c: &FrmChatComponents, indice: usize, peca: ComponentId) -> AlvoDaCopia {
    let lista = c.lstMensagens.id;
    if textos_da_linha(c)
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, lista, indice, modelo))
        .any(|texto| texto == peca)
        || trechos_da_linha(ui, c, indice).contains(&peca)
    {
        return AlvoDaCopia::Texto;
    }
    let Some(imagens) = ui.extension_ref::<ImagensDasPecas>() else {
        return AlvoDaCopia::Nada;
    };
    let linha = VirtualList::item(ui, lista, indice);
    let mut atual = Some(peca);
    while let Some(id) = atual.filter(|&id| Some(id) != linha) {
        if let Some(origem) = imagens.0.get(&id) {
            return AlvoDaCopia::Imagem(origem.clone());
        }
        atual = ui.parent(id);
    }
    AlvoDaCopia::Nada
}

/// O texto selecionado na mensagem da linha `indice` (o primeiro texto dela com seleção), como ele
/// aparece ([`sem_espaco_fixo`]).
pub(crate) fn selecao_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<String> {
    let lista = c.lstMensagens.id;
    textos_da_linha(c)
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, lista, indice, modelo))
        .chain(trechos_da_linha(ui, c, indice))
        .filter(|&id| ui.control(id).is_some_and(|cb| cb.visible()))
        .filter_map(|id| {
            ui.get::<aylis::prelude::Markdown>(id)
                .map(|texto| texto.selected_text())
        })
        .find(|selecao| !selecao.is_empty())
        .map(|selecao| sem_espaco_fixo(&selecao))
}

/// Põe a `copia` na área de transferência: o texto pelo serviço do Aylis, a imagem pelo "Copiar
/// imagem" do visualizador (fora da tela). Sem aviso; o registro não leva o conteúdo.
pub(crate) fn copiar(ui: &mut Ui, copia: Copia) {
    match copia {
        Copia::Texto(texto) => match ui.services_mut().clipboard.as_mut() {
            Some(area) => {
                area.set_text(&texto);
                tracing::info!("o texto da mensagem foi copiado");
            }
            None => tracing::info!("o texto não copiou: sem a área de transferência"),
        },
        Copia::Imagem(origem) => copiar_a_origem(ui, origem),
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::mensagem::{Conteudo, StatusTranscricao};
    use time::macros::datetime;

    use super::*;

    const FOTO: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";
    const OUTRA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn conteudo(ordem: i32, tipo: TipoConteudo, texto: &str) -> Conteudo {
        Conteudo {
            id: None,
            ordem,
            tipo,
            conteudo: texto.into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id: 10,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: datetime!(2026-11-15 10:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos,
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    fn menu(alvo: AlvoDaCopia, selecao: Option<&str>) -> CopiaDoMenu {
        CopiaDoMenu {
            alvo,
            selecao: selecao.map(str::to_owned),
        }
    }

    fn servidor(identificador: &str) -> OrigemDoAnexo {
        OrigemDoAnexo::Servidor(identificador.into())
    }

    #[test]
    fn o_item_aparece_com_texto_ou_imagem() {
        assert!(copia(&mensagem(vec![conteudo(1, TipoConteudo::Texto, "Oi")])));
        assert!(copia(&mensagem(vec![conteudo(1, TipoConteudo::Imagem, FOTO)])));
        for tipo in [
            TipoConteudo::Arquivo,
            TipoConteudo::Audio,
            TipoConteudo::GravacaoAudio,
            TipoConteudo::Figurinha,
            TipoConteudo::Enquete,
            TipoConteudo::Localizacao,
        ] {
            assert!(!copia(&mensagem(vec![conteudo(1, tipo, "x")])), "{tipo:?}");
        }
    }

    #[test]
    fn o_que_se_copia_depende_de_onde_foi_o_clique() {
        let com_foto = mensagem(vec![
            conteudo(9, TipoConteudo::Texto, "A planta"),
            conteudo(4, TipoConteudo::Imagem, FOTO),
            conteudo(6, TipoConteudo::Imagem, OUTRA),
            conteudo(2, TipoConteudo::Texto, "**da sala**"),
        ]);
        // Na imagem: aquela imagem.
        assert_eq!(
            o_que_copiar(&com_foto, &menu(AlvoDaCopia::Imagem(servidor(OUTRA)), None)),
            Some(Copia::Imagem(servidor(OUTRA)))
        );
        // Fora do texto e da imagem: a primeira imagem, pela ordem.
        assert_eq!(
            o_que_copiar(&com_foto, &menu(AlvoDaCopia::Nada, None)),
            Some(Copia::Imagem(servidor(FOTO)))
        );
        // No texto: os textos, pela ordem, como vieram.
        assert_eq!(
            o_que_copiar(&com_foto, &menu(AlvoDaCopia::Texto, None)),
            Some(Copia::Texto("**da sala**\nA planta".into()))
        );
        // A seleção vale mais que o texto todo e que a primeira imagem, mas não que a imagem do
        // clique.
        for alvo in [AlvoDaCopia::Texto, AlvoDaCopia::Nada] {
            assert_eq!(
                o_que_copiar(&com_foto, &menu(alvo, Some("plan"))),
                Some(Copia::Texto("plan".into()))
            );
        }
        assert_eq!(
            o_que_copiar(&com_foto, &menu(AlvoDaCopia::Imagem(servidor(FOTO)), Some("plan"))),
            Some(Copia::Imagem(servidor(FOTO)))
        );
        // A seleção só de espaços não conta.
        assert_eq!(
            o_que_copiar(&com_foto, &menu(AlvoDaCopia::Texto, Some(" \n "))),
            Some(Copia::Texto("**da sala**\nA planta".into()))
        );
    }

    #[test]
    fn sem_imagem_valida_vao_os_textos_e_sem_nada_nada_vai() {
        let invalida = mensagem(vec![
            conteudo(1, TipoConteudo::Imagem, "local:C:/fotos/a.png"),
            conteudo(2, TipoConteudo::Imagem, "../../segredo"),
            conteudo(3, TipoConteudo::Texto, "Bom dia"),
        ]);
        assert_eq!(
            o_que_copiar(&invalida, &CopiaDoMenu::default()),
            Some(Copia::Texto("Bom dia".into()))
        );
        let arquivo = mensagem(vec![conteudo(1, TipoConteudo::Arquivo, FOTO)]);
        assert_eq!(o_que_copiar(&arquivo, &CopiaDoMenu::default()), None);
        let vazio = mensagem(vec![conteudo(1, TipoConteudo::Texto, "  ")]);
        assert_eq!(o_que_copiar(&vazio, &menu(AlvoDaCopia::Texto, None)), None);
    }

    #[test]
    fn a_selecao_volta_o_espaco_fixo_a_espaco_comum() {
        assert_eq!(
            sem_espaco_fixo("Pauta:\n\u{A0}\u{A0}orçamento\n\u{A0}\nfim"),
            "Pauta:\n  orçamento\n\nfim"
        );
        assert_eq!(sem_espaco_fixo("sem nada"), "sem nada");
    }
}

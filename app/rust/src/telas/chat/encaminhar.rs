//! A janela "Encaminhar mensagem" (TODO 7.9, FC-506, ENV-08; W `ForwardMessageModal.vue`; K
//! `feature/chat` `Encaminhar.kt`), no form `forms/chat/encaminhar.json`.
//!
//! - abre pelo "Encaminhar" do menu da mensagem (7.2), por cima da janela (modal), com o foco na
//!   busca;
//! - em cima, a mensagem escolhida (o `resumoMensagem` do web) e, embaixo, a lista dos destinos: as
//!   conversas (menos a da mensagem) e os contatos sem a direta comigo
//!   ([`destinos_para_encaminhar`]), com o título, a descrição e a etiqueta do web ("Conversa", em
//!   azul, ou "Contato", em verde);
//! - a busca filtra a cada letra, no título e na descrição; sem nada, "Nenhum destino
//!   encontrado.";
//! - o clique na linha (ou o Enter e o Espaço com o foco nela) escolhe: a janela fecha e o
//!   ViewModel do chat encaminha ([`ChatViewModel::encaminhar`](super::ChatViewModel::encaminhar));
//! - o ×, o Esc e o fechar da janela saem sem encaminhar, e o foco volta para onde estava.

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::encaminhar::{
    DestinoEncaminhar, RecusaDoEncaminhar, corresponde_a_busca, destinos_para_encaminhar,
};
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::permissoes::codigo;

use super::ligacao::{self, texto_do_resumo};
use super::resumo_da_mensagem;
use crate::generated::{FrmEncaminhar, FrmEncaminharComponents, Label, Panel};

/// Uma linha da lista (W `DestinoLista`): o destino, o título, a descrição e a etiqueta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinhaDoDestino {
    pub destino: DestinoEncaminhar,
    pub titulo: String,
    pub descricao: String,
    /// A etiqueta "Contato" (em verde); senão, "Conversa" (em azul).
    pub contato: bool,
}

impl LinhaDoDestino {
    /// Os textos do web: o grupo sem nome é "Grupo sem nome"; a direta sem nome, "Conversa
    /// direta"; a descrição diz o que a linha é ("Grupo existente", "Conversa direta existente")
    /// ou, no contato, o e-mail (sem ele, "Novo chat direto").
    pub fn de(destino: DestinoEncaminhar) -> Self {
        let (titulo, descricao, contato) = match &destino {
            DestinoEncaminhar::ParaConversa { titulo, grupo, .. } => {
                let padrao = if *grupo {
                    aylis::tr("Grupo sem nome")
                } else {
                    aylis::tr("Conversa direta")
                };
                let descricao = if *grupo {
                    aylis::tr("Grupo existente")
                } else {
                    aylis::tr("Conversa direta existente")
                };
                (titulo.clone().unwrap_or(padrao), descricao, false)
            }
            DestinoEncaminhar::ParaContato { nome, email, .. } => (
                nome.clone(),
                email.clone().unwrap_or_else(|| aylis::tr("Novo chat direto")),
                true,
            ),
        };
        Self {
            destino,
            titulo,
            descricao,
            contato,
        }
    }
}

/// O que a janela aberta guarda (no `Data` do form): o chat de onde a mensagem sai, a mensagem,
/// os destinos, os que a busca deixa e o escolhido.
#[derive(Debug, Default)]
pub struct Escolha {
    chat: Option<ComponentId>,
    mensagem_id: i64,
    todas: Vec<LinhaDoDestino>,
    filtradas: Vec<LinhaDoDestino>,
    escolhido: Option<DestinoEncaminhar>,
}

impl Escolha {
    /// A janela da mensagem `mensagem_id`, com os `destinos` e sem busca (o chat entra no
    /// [`abrir`]).
    pub fn new(mensagem_id: i64, destinos: Vec<DestinoEncaminhar>) -> Self {
        let todas: Vec<LinhaDoDestino> = destinos.into_iter().map(LinhaDoDestino::de).collect();
        Self {
            chat: None,
            mensagem_id,
            filtradas: todas.clone(),
            todas,
            escolhido: None,
        }
    }

    /// O "Buscar destino" com o `termo` (W `destinosFiltrados`).
    pub fn buscar(&mut self, termo: &str) {
        self.filtradas = self
            .todas
            .iter()
            .filter(|l| corresponde_a_busca(&l.titulo, &l.descricao, termo))
            .cloned()
            .collect();
    }

    /// As linhas à mostra.
    pub fn quantas(&self) -> usize {
        self.filtradas.len()
    }

    /// A linha `indice` à mostra.
    pub fn linha(&self, indice: usize) -> Option<&LinhaDoDestino> {
        self.filtradas.get(indice)
    }

    /// Escolhe a linha `indice` à mostra; `false` se ela não existe.
    pub fn escolher(&mut self, indice: usize) -> bool {
        self.escolhido = self.filtradas.get(indice).map(|l| l.destino.clone());
        self.escolhido.is_some()
    }
}

/// A janela aberta agora, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<ComponentId>);

/// A janela de encaminhar aberta (para os testes e para não abrir duas).
pub fn aberta(ui: &Ui) -> Option<FrmEncaminharComponents> {
    let form = ui.extension_ref::<JanelaAberta>()?.0?;
    FrmEncaminhar::components_of(ui, form)
}

/// Fecha a janela aberta sem encaminhar: o chat que ela encaminharia fechou (o fim da sessão, a
/// conversa que saiu da lista, outra conversa). Dentro de um evento, ela fecha quando ele termina.
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberta(ui) {
        ui.set_modal_result(c.form.id, ModalResult::Cancel);
    }
}

/// Abre a janela para a `mensagem` do chat `chat`, com os destinos de agora. `foco`: o que tinha o
/// foco antes do menu; ele volta para lá se a janela fecha sem escolher. Devolve o form aberto.
pub fn abrir(
    ui: &mut Ui,
    chat: ComponentId,
    nucleo: &Nucleo,
    mensagem: &Mensagem,
    foco: Option<ComponentId>,
) -> Result<ComponentId, aylis::Error> {
    if let Some(c) = aberta(ui) {
        return Ok(c.form.id);
    }
    let eu = nucleo.usuario().borrow().unwrap_or_default();
    let contatos = nucleo.contatos().map(|c| c.outros()).unwrap_or_default();
    let destinos = destinos_para_encaminhar(&nucleo.conversas().atuais(), &contatos, mensagem.conversa_id, eu);
    let form = ui.create_form_instance("frmEncaminhar")?;
    let Some(c) = FrmEncaminhar::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A janela de encaminhar não abriu.").into());
    };
    c.lblResumoSelecionada
        .set_text(ui, texto_do_resumo(&resumo_da_mensagem(mensagem)));
    let escolha = Escolha {
        chat: Some(chat),
        ..Escolha::new(mensagem.id, destinos)
    };
    let quantas = escolha.quantas();
    ui.with_form::<FrmEncaminhar>(form, move |frm, _| frm.data.escolha = escolha);
    mostrar_as_linhas(ui, &c, quantas);
    ui.show_modal(form, move |ui, _| {
        ui.extension::<JanelaAberta>().0 = None;
        let escolha = ui
            .form_instance_mut::<FrmEncaminhar>(form)
            .map(|frm| std::mem::take(&mut frm.data.escolha));
        ui.free(form);
        // Sem a escolha (a janela fechada sem escolher, ou sem a instância do form), o foco volta.
        match escolha.and_then(|e| Some((e.chat?, e.mensagem_id, e.escolhido?))) {
            Some((chat, mensagem_id, destino)) => {
                ligacao::com_o_vm(ui, chat, move |vm| vm.encaminhar(mensagem_id, destino));
            }
            None => {
                if let Some(foco) = foco.filter(|&f| ui.contains(f) && ui.control(f).is_some_and(|cb| cb.visible())) {
                    ui.set_focus(foco);
                }
            }
        }
    })?;
    ui.extension::<JanelaAberta>().0 = Some(form);
    ui.set_focus(c.edtBuscaDestino.id);
    Ok(form)
}

/// A lista com `quantas` linhas e, sem nenhuma, o "Nenhum destino encontrado." no lugar dela. As
/// linhas à vista são preenchidas de novo depois do handler (a busca muda as linhas sem mudar a
/// quantidade; o `on_bind` dentro do handler do form ficaria adiado).
pub(crate) fn mostrar_as_linhas(ui: &mut Ui, c: &FrmEncaminharComponents, quantas: usize) {
    let vazia = quantas == 0;
    c.lblNenhumDestino.set_visible(ui, vazia);
    c.lstDestinos.set_visible(ui, !vazia);
    c.lstDestinos
        .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
    let lista = c.lstDestinos.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            aylis::controls::VirtualList::refresh(ui, lista);
        }
    });
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDaLinha {
    destino: Panel,
    titulo: Label,
    descricao: Label,
    etiqueta: Label,
}

impl ComponentesDaLinha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            destino: Panel {
                id: achar("pnlDestino")?,
            },
            titulo: Label {
                id: achar("lblTituloDestino")?,
            },
            descricao: Label {
                id: achar("lblDescricaoDestino")?,
            },
            etiqueta: Label {
                id: achar("lblEtiquetaDestino")?,
            },
        })
    }
}

/// Preenche a linha `linha` (a `indice` à mostra) com o `destino` (o `on_bind`). O clique, o Enter
/// e o Espaço são ligados a cada preenchimento: a cópia não leva as closures do modelo, e o novo
/// substitui o anterior. A etiqueta é a do web: "Conversa" na cor primária e "Contato" no verde
/// (o `online` da paleta, o `success` do web).
pub(crate) fn preencher(ui: &mut Ui, form: ComponentId, linha: ComponentId, indice: usize, destino: &LinhaDoDestino) {
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha do encaminhar não tem os componentes do modelo");
        return;
    };
    l.titulo.set_text(ui, destino.titulo.as_str());
    l.descricao.set_text(ui, destino.descricao.as_str());
    let (etiqueta, cor) = if destino.contato {
        (aylis::tr("Contato"), "online")
    } else {
        (aylis::tr("Conversa"), "primaria")
    };
    l.etiqueta.set_text(ui, etiqueta);
    l.etiqueta.set_text_color(ui, ColorRef::token(cor));
    ui.on(l.destino.id, "on_click", move |ui, _, _| escolher(ui, form, indice));
    ui.on(l.destino.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Enter | Key::Space)
            && !tecla.repeat
        {
            ui.reply("handled", true);
            escolher(ui, form, indice);
        }
    });
    ui.invalidate();
}

/// A linha `indice` à mostra foi escolhida: a janela fecha, e o chat encaminha (no fechar).
fn escolher(ui: &mut Ui, form: ComponentId, indice: usize) {
    let escolheu = ui
        .form_instance_mut::<FrmEncaminhar>(form)
        .is_some_and(|frm| frm.data.escolha.escolher(indice));
    if escolheu {
        ui.set_modal_result(form, ModalResult::Ok);
    }
}

/// O texto do aviso quando o encaminhamento não vai (o título é "Erro ao encaminhar mensagem", o
/// `erro` do web): sem a permissão `encaminhar`; sem a de algum tipo encaminhado (os nomes do web,
/// W `NOMES_ANEXO`, com a figurinha e a localização), como a recusa dos arquivos da faixa; e a
/// original sem nada que vá.
pub fn texto_da_recusa(recusa: &RecusaDoEncaminhar) -> String {
    match recusa {
        RecusaDoEncaminhar::SemPermissao => aylis::tr("Você não tem permissão para encaminhar mensagens."),
        RecusaDoEncaminhar::Tipos(codigos) => {
            let nomes: Vec<String> = codigos
                .iter()
                .map(|&c| match c {
                    codigo::IMAGEM => aylis::tr("imagens"),
                    codigo::VIDEO => aylis::tr("vídeos"),
                    codigo::AUDIO => aylis::tr("áudios"),
                    codigo::FIGURINHA => aylis::tr("figurinhas"),
                    codigo::LOCALIZACAO => aylis::tr("localizações"),
                    _ => aylis::tr("arquivos"),
                })
                .collect();
            aylis::tr_with("Você não tem permissão para enviar {0}.", &[&nomes.join(", ")])
        }
        RecusaDoEncaminhar::Vazia => aylis::tr("Esta mensagem não tem o que encaminhar."),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn conversa(id: i64, titulo: Option<&str>, grupo: bool) -> DestinoEncaminhar {
        DestinoEncaminhar::ParaConversa {
            conversa_id: id,
            titulo: titulo.map(Into::into),
            grupo,
        }
    }

    fn contato(id: i64, nome: &str, email: Option<&str>) -> DestinoEncaminhar {
        DestinoEncaminhar::ParaContato {
            contato_id: id,
            nome: nome.into(),
            email: email.map(Into::into),
        }
    }

    #[test]
    fn as_linhas_tem_os_textos_do_web() {
        let linhas: Vec<(String, String, bool)> = [
            conversa(1, Some("Equipe"), true),
            conversa(2, None, true),
            conversa(3, Some("Bruno"), false),
            conversa(4, None, false),
            contato(9, "Carla", Some("carla@exemplo.com")),
            contato(10, "Davi", None),
        ]
        .into_iter()
        .map(LinhaDoDestino::de)
        .map(|l| (l.titulo, l.descricao, l.contato))
        .collect();
        let esperadas = [
            ("Equipe", "Grupo existente", false),
            ("Grupo sem nome", "Grupo existente", false),
            ("Bruno", "Conversa direta existente", false),
            ("Conversa direta", "Conversa direta existente", false),
            ("Carla", "carla@exemplo.com", true),
            ("Davi", "Novo chat direto", true),
        ]
        .map(|(t, d, c)| (t.to_owned(), d.to_owned(), c));
        assert_eq!(linhas, esperadas);
    }

    #[test]
    fn a_busca_filtra_e_a_escolha_e_da_linha_a_mostra() {
        let mut escolha = Escolha::new(
            42,
            vec![
                conversa(1, Some("Equipe"), true),
                conversa(3, Some("Bruno"), false),
                contato(9, "Carla", Some("carla@exemplo.com")),
            ],
        );
        assert_eq!(escolha.quantas(), 3);
        escolha.buscar("direta");
        assert_eq!(escolha.quantas(), 1, "a descrição também conta");
        escolha.buscar(" CARLA@ ");
        assert_eq!(escolha.linha(0).map(|l| l.titulo.as_str()), Some("Carla"));
        assert!(escolha.escolher(0));
        assert_eq!(escolha.escolhido, Some(contato(9, "Carla", Some("carla@exemplo.com"))));
        assert!(!escolha.escolher(1), "fora da lista à mostra");
        assert_eq!(escolha.escolhido, None);
        escolha.buscar("ninguém");
        assert_eq!(escolha.quantas(), 0);
        escolha.buscar("");
        assert_eq!(escolha.quantas(), 3);
    }

    #[test]
    fn a_recusa_diz_o_que_falta_com_os_nomes_do_web() {
        assert_eq!(
            texto_da_recusa(&RecusaDoEncaminhar::SemPermissao),
            "Você não tem permissão para encaminhar mensagens."
        );
        assert_eq!(
            texto_da_recusa(&RecusaDoEncaminhar::Tipos(vec![codigo::IMAGEM, codigo::LOCALIZACAO])),
            "Você não tem permissão para enviar imagens, localizações."
        );
        assert_eq!(
            texto_da_recusa(&RecusaDoEncaminhar::Tipos(vec![codigo::ARQUIVO, codigo::FIGURINHA])),
            "Você não tem permissão para enviar arquivos, figurinhas."
        );
        assert_eq!(
            texto_da_recusa(&RecusaDoEncaminhar::Vazia),
            "Esta mensagem não tem o que encaminhar."
        );
    }
}

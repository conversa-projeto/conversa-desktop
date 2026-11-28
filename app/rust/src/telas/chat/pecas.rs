//! O campo de mensagem rico (ENV-21, ENV-28; FC-415, FC-416, FC-526; W `editor/pecas.ts`, o
//! `PecaAnexo`, o `PecaFigurinha`, o `PecaCodigo` e o `blocosDoDocumento`): os arquivos, o código e
//! a figurinha são peças no meio do texto do campo, no cursor, e saem na ordem do campo.
//!
//! - **O editor** é o `Memo` do campo com os objetos embutidos (a IR-30, na `aylis-conversa`): cada
//!   peça é um caractere do texto, e o cursor, a seleção, o Backspace, o desfazer e o refazer a
//!   tratam como uma letra; o clique a seleciona e o arrasto a muda de lugar. Cada peça fica numa
//!   linha só dela, como os blocos do web.
//! - **O desenho** de cada peça é uma cópia de um modelo do form (`lytModelosDoCampo`, escondido):
//!   o cartão do arquivo (a miniatura ou o ícone, o nome, o tamanho e o "Remover"), o do código (a
//!   linguagem, as linhas, a prévia, "Editar código" e "Remover código") e o da figurinha. A cópia é
//!   filha do campo, que a põe no lugar; ela sai quando o campo se esvazia (o envio) ou o chat fecha.
//! - **Os arquivos** continuam chegando pelo ViewModel (o diálogo, o soltar, o colar, o rascunho:
//!   o `anexos` do estado): cada um que entra vira uma peça no cursor; o que sai dele (o "Remover")
//!   sai do texto. O desfazer devolve a peça com o arquivo dela.
//! - **O envio** ([`partes_do_envio`]): os trechos de texto (as menções no formato do servidor, cada
//!   trecho como o `fecharTexto` do web) e as peças, na ordem; o código vai como um texto ``` só
//!   dele, como o web.
//! - **O rascunho** (7.18): o texto com as peças marcadas ([`texto_do_rascunho`]), e a volta
//!   ([`restaurar`]) põe cada uma no lugar; o arquivo chega depois, lido do disco, e entra na marca
//!   dele.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use aylis::controls::{ImageView, Memo};
use aylis::prelude::*;
use conversa_dados::ParteDoEnvio;
use conversa_modelo::campo_rico::{ParteDoCampo, PecaSalva, rascunho_do_campo, trecho_do_envio};
use conversa_modelo::codigo_no_campo::CodigoNoCampo;
use conversa_modelo::tipo_de_anexo::formatar_tamanho;

use super::{AnexoNoCampo, codigo_no_campo, figurinhas, ligacao, mencoes};
use crate::generated::{Button, FrmChat, FrmChatComponents, Icon, Label, Lottie};

/// O tamanho de cada peça no campo (o do modelo no form).
const ARQUIVO: (f32, f32) = (216.0, 52.0);
const CODIGO: (f32, f32) = (288.0, 96.0);
const FIGURINHA: (f32, f32) = (72.0, 72.0);

/// O que a peça é.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TipoDaPeca {
    Arquivo(AnexoNoCampo),
    Codigo(CodigoNoCampo),
    Figurinha(String),
}

/// Uma peça do campo: a chave dela no `Memo`, o que ela é e a cópia do modelo que a desenha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peca {
    pub chave: String,
    pub tipo: TipoDaPeca,
    pub componente: ComponentId,
}

/// As peças de cada chat aberto (a principal e as janelas separadas), pelo form, e os arquivos do
/// estado na última vez (o que saiu dele sai do texto).
#[derive(Default)]
struct PecasDosCampos {
    por_form: HashMap<ComponentId, Vec<Peca>>,
    arquivos: HashMap<ComponentId, Vec<PathBuf>>,
    proxima: u64,
}

/// A chave da peça de um arquivo, pelo caminho (o mesmo arquivo não entra duas vezes).
pub fn chave_do_arquivo(caminho: &Path) -> String {
    format!("arquivo:{}", caminho.display())
}

fn nova_chave(ui: &mut Ui, tipo: &str) -> String {
    let estado = ui.extension::<PecasDosCampos>();
    estado.proxima += 1;
    format!("{tipo}:{}", estado.proxima)
}

/// As peças do chat `form` (todas, também as que saíram do texto e o Ctrl+Z pode devolver).
fn todas(ui: &Ui, form: ComponentId) -> Vec<Peca> {
    ui.extension_ref::<PecasDosCampos>()
        .and_then(|e| e.por_form.get(&form).cloned())
        .unwrap_or_default()
}

/// A peça `chave` do chat `form`.
pub fn peca(ui: &Ui, form: ComponentId, chave: &str) -> Option<Peca> {
    todas(ui, form).into_iter().find(|p| p.chave == chave)
}

/// As chaves das peças que estão no texto do campo `campo`, na ordem.
fn chaves(ui: &Ui, campo: ComponentId) -> Vec<String> {
    ui.get::<Memo>(campo).map(Memo::object_keys).unwrap_or_default()
}

/// As peças que estão no campo do chat `form`, na ordem do texto.
pub fn no_campo(ui: &Ui, form: ComponentId) -> Vec<Peca> {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return Vec::new();
    };
    let todas = todas(ui, form);
    chaves(ui, c.memMensagem.id)
        .into_iter()
        .filter_map(|chave| todas.iter().find(|p| p.chave == chave).cloned())
        .collect()
}

/// As peças de arquivo que estão no campo do chat `form`, na ordem do texto, cada uma com a cópia
/// da parte `modelo` do cartão do arquivo (o nome, o "Remover"...).
pub fn partes_dos_arquivos(ui: &Ui, form: ComponentId, modelo: ComponentId) -> Vec<ComponentId> {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return Vec::new();
    };
    no_campo(ui, form)
        .into_iter()
        .filter(|p| matches!(p.tipo, TipoDaPeca::Arquivo(_)))
        .filter_map(|p| parte_da_copia(ui, c.pnlAnexoDoCampo.id, p.componente, modelo))
        .collect()
}

/// O campo do chat `form` tem alguma peça: o envio vai mesmo sem texto, e o botão de enviar
/// aparece.
pub fn tem_pecas(ui: &Ui, form: ComponentId) -> bool {
    FrmChat::components_of(ui, form).is_some_and(|c| !chaves(ui, c.memMensagem.id).is_empty())
}

/// A cópia de `parte` (um componente do modelo `modelo`) dentro da `copia` do modelo: pelo
/// caminho dos índices dos filhos, que a cópia guarda.
pub fn parte_da_copia(ui: &Ui, modelo: ComponentId, copia: ComponentId, parte: ComponentId) -> Option<ComponentId> {
    let mut caminho = Vec::new();
    let mut atual = parte;
    while atual != modelo {
        let pai = ui.parent(atual)?;
        caminho.push(ui.children(pai).iter().position(|&f| f == atual)?);
        atual = pai;
    }
    let mut alvo = copia;
    for i in caminho.into_iter().rev() {
        alvo = *ui.children(alvo).get(i)?;
    }
    Some(alvo)
}

/// O modelo e o tamanho da peça `tipo`.
fn modelo_de(c: &FrmChatComponents, tipo: &TipoDaPeca) -> (ComponentId, (f32, f32)) {
    match tipo {
        TipoDaPeca::Arquivo(_) => (c.pnlAnexoDoCampo.id, ARQUIVO),
        TipoDaPeca::Codigo(_) => (c.pnlCodigoDoCampo.id, CODIGO),
        TipoDaPeca::Figurinha(_) => (c.pnlFigurinhaDoCampo.id, FIGURINHA),
    }
}

/// Põe a peça no cursor do campo do chat `c` (ou na marca dela, se o texto já a tem: o rascunho
/// que voltou), com a cópia do modelo.
fn por(ui: &mut Ui, c: &FrmChatComponents, chave: String, tipo: TipoDaPeca) -> bool {
    let form = c.form.id;
    let (modelo, (largura, altura)) = modelo_de(c, &tipo);
    let Ok(copia) = ui.clone_component(modelo, Some(c.memMensagem.id)) else {
        tracing::warn!("a peça do campo não foi copiada do modelo");
        return false;
    };
    let _ = ui.set_prop(copia, "align", PropValue::Enum("none".into()));
    let peca = Peca {
        chave: chave.clone(),
        tipo,
        componente: copia,
    };
    preencher(ui, c, &peca);
    ui.extension::<PecasDosCampos>()
        .por_form
        .entry(form)
        .or_default()
        .push(peca);
    Memo::insert_object(ui, c.memMensagem.id, &chave, Some(copia), largura, altura)
}

/// Preenche a cópia da `peca` (o arquivo, o código ou a figurinha) e liga os botões dela.
fn preencher(ui: &mut Ui, c: &FrmChatComponents, peca: &Peca) {
    let (form, copia, chave) = (c.form.id, peca.componente, peca.chave.clone());
    match &peca.tipo {
        TipoDaPeca::Arquivo(anexo) => {
            let parte = |modelo: ComponentId| parte_da_copia(ui, c.pnlAnexoDoCampo.id, copia, modelo);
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
            icone.set_icon(ui, ligacao::icone_do_anexo(&anexo.anexo));
            Label { id: nome }.set_text(ui, anexo.anexo.nome.as_str());
            Label { id: tamanho }.set_text(ui, formatar_tamanho(anexo.anexo.tamanho));
            let remover = Button { id: remover };
            remover.set_hint(ui, aylis::tr_with("Remover {0}", &[&anexo.anexo.nome]));
            let caminho = anexo.anexo.caminho.clone();
            ui.on(remover.id, "on_click", move |ui, _, _| {
                let (caminho, chave) = (caminho.clone(), chave.clone());
                // Depois do clique (o botão é da peça, que muda de lugar no campo).
                ui.poster().post(move |ui| {
                    tirar(ui, form, &chave);
                    ligacao::com_o_vm(ui, form, move |vm| vm.remover_anexo(&caminho));
                });
            });
        }
        TipoDaPeca::Codigo(codigo) => {
            let parte = |modelo: ComponentId| parte_da_copia(ui, c.pnlCodigoDoCampo.id, copia, modelo);
            let (Some(rotulo), Some(previa), Some(editar), Some(remover)) = (
                parte(c.lblLinguagemCodigo.id),
                parte(c.lblPreviaCodigo.id),
                parte(c.btnEditarCodigo.id),
                parte(c.btnRemoverCodigo.id),
            ) else {
                return;
            };
            Label { id: rotulo }.set_text(ui, codigo_no_campo::rotulo_da_peca(codigo));
            Label { id: previa }.set_text(ui, codigo.previa());
            let editar_chave = chave.clone();
            ui.on(editar, "on_click", move |ui, _, _| {
                let chave = editar_chave.clone();
                ui.poster()
                    .post(move |ui| codigo_no_campo::editar_a_peca(ui, form, &chave));
            });
            ui.on(remover, "on_click", move |ui, _, _| {
                let chave = chave.clone();
                ui.poster().post(move |ui| tirar(ui, form, &chave));
            });
        }
        TipoDaPeca::Figurinha(id) => {
            if let Some(lottie) = parte_da_copia(ui, c.pnlFigurinhaDoCampo.id, copia, c.lotFigurinhaDoCampo.id) {
                figurinhas::mostrar_no_lottie(ui, Lottie { id: lottie }, id);
            }
        }
    }
}

/// Tira a peça `chave` do texto do chat `form` (o Ctrl+Z a devolve) e põe o foco no campo.
pub(crate) fn tirar(ui: &mut Ui, form: ComponentId, chave: &str) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    Memo::remove_object(ui, c.memMensagem.id, chave);
    focar(ui, &c);
}

fn focar(ui: &mut Ui, c: &FrmChatComponents) {
    if c.memMensagem.visible(ui) && c.memMensagem.enabled(ui) {
        ui.set_focus(c.memMensagem.id);
    }
}

/// O código no cursor do campo do chat `form` (o "Inserir na mensagem" da janela de código).
pub fn inserir_codigo(ui: &mut Ui, form: ComponentId, codigo: CodigoNoCampo) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let chave = nova_chave(ui, "codigo");
    focar(ui, &c);
    por(ui, &c, chave, TipoDaPeca::Codigo(codigo));
}

/// O código da peça `chave` trocado (o "Salvar" da janela, editando): a peça fica no lugar dela.
/// A que saiu do texto no meio tempo volta no cursor.
pub(crate) fn trocar_codigo(ui: &mut Ui, form: ComponentId, chave: &str, codigo: CodigoNoCampo) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let atual = {
        let estado = ui.extension::<PecasDosCampos>();
        let Some(peca) = estado
            .por_form
            .get_mut(&form)
            .and_then(|l| l.iter_mut().find(|p| p.chave == chave))
        else {
            inserir_codigo(ui, form, codigo);
            return;
        };
        peca.tipo = TipoDaPeca::Codigo(codigo);
        peca.clone()
    };
    preencher(ui, &c, &atual);
    if !chaves(ui, c.memMensagem.id).iter().any(|k| k == chave) {
        focar(ui, &c);
        Memo::insert_object(ui, c.memMensagem.id, chave, Some(atual.componente), CODIGO.0, CODIGO.1);
    }
    // O texto não mudou, mas a peça sim: o rascunho acompanha.
    ui.with_form::<FrmChat>(form, |frm, ui| super::rascunho::acompanhar(ui, frm));
}

/// A figurinha `id` no cursor do campo do chat `form` (W: com algo no campo, a figurinha entra
/// nele, como uma peça).
pub fn inserir_figurinha(ui: &mut Ui, form: ComponentId, id: &str) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let chave = nova_chave(ui, "figurinha");
    focar(ui, &c);
    por(ui, &c, chave, TipoDaPeca::Figurinha(id.to_owned()));
}

/// Os arquivos do estado do chat `c` (4.3: o diálogo, o soltar, o colar, o rascunho) no campo: o
/// novo entra no cursor (ou na marca dele, vindo do rascunho); o que já é peça troca a miniatura;
/// o que saiu do estado sai do texto.
pub(crate) fn acompanhar_os_arquivos(ui: &mut Ui, c: &FrmChatComponents, anexos: &[AnexoNoCampo]) {
    let form = c.form.id;
    let agora: Vec<PathBuf> = anexos.iter().map(|a| a.anexo.caminho.clone()).collect();
    let antes = ui
        .extension::<PecasDosCampos>()
        .arquivos
        .insert(form, agora.clone())
        .unwrap_or_default();
    for anexo in anexos {
        let chave = chave_do_arquivo(&anexo.anexo.caminho);
        let tipo = TipoDaPeca::Arquivo(anexo.clone());
        let trocada = {
            let estado = ui.extension::<PecasDosCampos>();
            estado
                .por_form
                .get_mut(&form)
                .and_then(|l| l.iter_mut().find(|p| p.chave == chave))
                .map(|p| {
                    let mudou = p.tipo != tipo;
                    p.tipo = tipo.clone();
                    (p.clone(), mudou)
                })
        };
        match trocada {
            Some((peca, mudou)) => {
                if mudou {
                    preencher(ui, c, &peca);
                }
                // Tirado do campo antes (o "Remover") e escolhido de novo: volta no cursor.
                if !chaves(ui, c.memMensagem.id).contains(&chave) {
                    Memo::insert_object(
                        ui,
                        c.memMensagem.id,
                        &chave,
                        Some(peca.componente),
                        ARQUIVO.0,
                        ARQUIVO.1,
                    );
                }
            }
            None => {
                por(ui, c, chave, tipo);
            }
        }
    }
    let ficaram: HashSet<&PathBuf> = agora.iter().collect();
    for saiu in antes.iter().filter(|c| !ficaram.contains(c)) {
        Memo::remove_object(ui, c.memMensagem.id, &chave_do_arquivo(saiu));
    }
}

/// O campo do chat `form` foi esvaziado (o envio, o fechar): as cópias das peças saem.
pub(crate) fn esvaziar(ui: &mut Ui, form: ComponentId) {
    let estado = ui.extension::<PecasDosCampos>();
    let pecas = estado.por_form.remove(&form).unwrap_or_default();
    estado.arquivos.remove(&form);
    for peca in pecas {
        if ui.contains(peca.componente) {
            ui.free(peca.componente);
        }
    }
}

/// O campo do chat `frm` no envio (W `blocosDoDocumento`): os trechos de texto (o atalho de emoji
/// que ficou no fim vira emoji, as menções vão como `@[Nome](id)`, cada trecho sem os espaços do
/// fim das linhas e sem as linhas vazias das pontas; o vazio sai) e as peças, na ordem; o código
/// vai como um texto ``` só dele.
pub(crate) fn partes_do_envio(ui: &Ui, frm: &FrmChat) -> Vec<ParteDoEnvio> {
    let Some(memo) = ui.get::<Memo>(frm.memMensagem.id) else {
        return Vec::new();
    };
    let pecas = todas(ui, frm.form.id);
    let documento = memo.document();
    let ultima = documento.len().saturating_sub(1);
    documento
        .into_iter()
        .enumerate()
        .filter_map(|(i, parte)| {
            if parte.object.is_empty() {
                let texto = if i == ultima {
                    conversa_modelo::atalhos_de_emoji::substituir_atalho_no_fim(&parte.text)
                } else {
                    parte.text
                };
                return trecho_do_envio(&mencoes::para_o_servidor(frm, &texto)).map(ParteDoEnvio::Texto);
            }
            let peca = pecas.iter().find(|p| p.chave == parte.object)?;
            Some(match &peca.tipo {
                TipoDaPeca::Arquivo(anexo) => ParteDoEnvio::Arquivo(anexo.anexo.clone()),
                TipoDaPeca::Codigo(codigo) => ParteDoEnvio::Texto(codigo.bloco()),
                TipoDaPeca::Figurinha(id) => ParteDoEnvio::Figurinha(id.clone()),
            })
        })
        .collect()
}

/// O [`partes_do_envio`] do chat `form`, fora de um handler dele (vazio: o form já foi).
pub(crate) fn partes_do_chat(ui: &mut Ui, form: ComponentId) -> Vec<ParteDoEnvio> {
    let saida = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let guarda = std::rc::Rc::clone(&saida);
    ui.with_form::<FrmChat>(form, move |frm, ui| {
        *guarda.borrow_mut() = partes_do_envio(ui, frm);
    });
    saida.take()
}

/// O campo do chat `frm` como o rascunho guarda (7.18): o texto com as menções no formato do
/// servidor e cada peça marcada no lugar dela.
pub(crate) fn texto_do_rascunho(ui: &Ui, frm: &FrmChat) -> String {
    let Some(memo) = ui.get::<Memo>(frm.memMensagem.id) else {
        return String::new();
    };
    let pecas = todas(ui, frm.form.id);
    let partes: Vec<ParteDoCampo> = memo
        .document()
        .into_iter()
        .filter_map(|parte| {
            if parte.object.is_empty() {
                return Some(ParteDoCampo::Texto(mencoes::para_o_servidor(frm, &parte.text)));
            }
            let peca = pecas.iter().find(|p| p.chave == parte.object);
            Some(ParteDoCampo::Peca(match peca.map(|p| &p.tipo) {
                Some(TipoDaPeca::Arquivo(anexo)) => PecaSalva::Arquivo(anexo.anexo.caminho.display().to_string()),
                Some(TipoDaPeca::Codigo(codigo)) => PecaSalva::do_codigo(codigo),
                Some(TipoDaPeca::Figurinha(id)) => PecaSalva::Figurinha(id.clone()),
                // O arquivo do rascunho que ainda não voltou do disco: a marca fica.
                None => PecaSalva::Arquivo(parte.object.strip_prefix("arquivo:")?.to_owned()),
            }))
        })
        .collect();
    rascunho_do_campo(&partes)
}

/// O rascunho que voltou no campo vazio do chat `c` (7.18), já sem as menções cruas: os trechos
/// entram como digitados, e cada peça no lugar dela (o arquivo, só a marca, até ele chegar do
/// disco pelo estado). Devolve quantas peças entraram (cada uma avisa o `on_change`).
pub(crate) fn restaurar(ui: &mut Ui, c: &FrmChatComponents, partes: Vec<ParteDoCampo>) -> usize {
    let campo = c.memMensagem.id;
    let mut pecas = 0;
    for parte in partes {
        match parte {
            ParteDoCampo::Texto(texto) => {
                if let Some(memo) = ui.get_mut::<Memo>(campo) {
                    memo.insert_text(&texto);
                }
            }
            ParteDoCampo::Peca(PecaSalva::Arquivo(caminho)) => {
                let chave = chave_do_arquivo(Path::new(&caminho));
                if Memo::insert_object(ui, campo, &chave, None, ARQUIVO.0, ARQUIVO.1) {
                    pecas += 1;
                }
            }
            ParteDoCampo::Peca(PecaSalva::Codigo { linguagem, codigo }) => {
                let chave = nova_chave(ui, "codigo");
                if por(ui, c, chave, TipoDaPeca::Codigo(CodigoNoCampo::new(linguagem, codigo))) {
                    pecas += 1;
                }
            }
            ParteDoCampo::Peca(PecaSalva::Figurinha(id)) => {
                let chave = nova_chave(ui, "figurinha");
                if por(ui, c, chave, TipoDaPeca::Figurinha(id)) {
                    pecas += 1;
                }
            }
        }
    }
    pecas
}

/// Os arquivos do rascunho terminaram de voltar: a marca do que não voltou (sumiu do disco, o tipo
/// sem a permissão) sai do campo do chat `form`.
pub(crate) fn sem_os_arquivos_que_nao_voltaram(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let pecas = todas(ui, form);
    for chave in chaves(ui, c.memMensagem.id) {
        if chave.starts_with("arquivo:") && !pecas.iter().any(|p| p.chave == chave) {
            Memo::remove_object(ui, c.memMensagem.id, &chave);
        }
    }
}

/// O chat `form` fechou: as peças saem com ele.
pub(crate) fn fechou(ui: &mut Ui, form: ComponentId) {
    esvaziar(ui, form);
}

//! A galeria dos anexos no form (`forms/anexos/anexos.json`; TODO 8.15 e 8.26): embutir o
//! `frmAnexos` na página da seção Anexos (`tabAnexos` da janela principal) na primeira vez que ela
//! aparece, ler de novo a cada volta, e mostrar o estado do [`super::GaleriaViewModel`]. Os
//! handlers ficam no `src/forms/anexos/anexos.rs`.
//!
//! A lista é como as outras do app: as linhas são cópias do modelo desenhado dentro da
//! `VirtualList`, e as peças de uma linha são achadas pelo nome dentro dela. Cada linha é um anexo
//! (os filtros que não são "Imagens") ou uma fileira da grade das imagens (de 3 a 6 células, pela
//! largura da página: `colunas_da_grade`). Os cliques são ligados a cada preenchimento: a cópia não
//! leva as closures do modelo.
//!
//! As miniaturas das imagens vêm do cache dos anexos pelo identificador validado (o
//! `miniaturas::carregar` do chat, fora da tela) e ficam no `Data` do form enquanto ele vive. Com a
//! "mídia só ao clicar" (4.22) ligada, a galeria não baixa nada: fica o ícone, e o clique abre.

use std::collections::HashMap;

use aylis::controls::{ImageView, VirtualList};
use aylis::core::Image;
use aylis::prelude::*;
use conversa_dados::{ImagemPronta, LADO_DA_MINIATURA_DA_BOLHA, Nucleo};
use conversa_modelo::anexos_da_conversa::{
    AnexoDaConversa, DirecaoAnexos, FiltroAnexos, colunas_da_grade, data_do_anexo, detalhe_do_anexo, linhas_da_grade,
};
use conversa_modelo::mensagem::TipoConteudo;
use conversa_modelo::tipo_de_anexo::formatar_tamanho;
use time::OffsetDateTime;

use super::{
    ALTURA_DA_LINHA, AoAbrir, CargaDaGaleria, EstadoDaGaleria, FOLGA_DA_GRADE, GaleriaViewModel, PERTO_DO_FIM,
    ao_abrir, icone_do_anexo, nome_para_baixar, texto_do_nome, texto_do_vazio, titulo_da_conversa,
};
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::generated::{Button, FrmAnexos, FrmAnexosComponents, FrmPrincipal, Icon, Label, Layout, Panel};
use crate::telas::chat::midia::{ImagemDaConversa, OrigemDoAnexo};
use crate::telas::chat::miniaturas;
use crate::telas::principal::Secao;
use crate::telas::{Ponte, arquivos, visualizador, visualizador_office};

/// Quantas células a fileira da grade tem no modelo (`pnlCelulaAnexo1` a `6`).
pub const CELULAS_NO_MODELO: usize = 6;
/// Quantas miniaturas ficam na memória do form; passou disso, saem todas (as à vista voltam do
/// cache no próximo preenchimento).
const MINIATURAS_GUARDADAS: usize = 240;
/// O que a lista ocupa além das células: a barra de rolagem e as margens da fileira.
const FORA_DA_GRADE: f32 = 12.0 + 12.0;

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: GaleriaViewModel,
    _ponte: Ponte,
}

/// A miniatura de uma imagem da galeria.
#[derive(Clone)]
pub(crate) enum MiniaturaDaGaleria {
    Carregando,
    Pronta(Image),
    Falhou,
}

/// O que a lista mostra agora (no `Data` do form; o `on_bind` preenche a linha `i` com isto).
#[derive(Default)]
pub(crate) struct Galeria {
    /// Os anexos, na ordem do servidor.
    pub(crate) itens: Vec<AnexoDaConversa>,
    /// As imagens em grade (o filtro "Imagens").
    pub(crate) em_grade: bool,
    /// As células de cada fileira da grade.
    pub(crate) colunas: usize,
    /// O lado de cada célula, com as margens.
    pub(crate) lado: f32,
    /// `0`: todas as conversas (cada item mostra a dele).
    pub(crate) conversa: i64,
    /// O título de cada conversa da lista da conta (o nome da direta).
    pub(crate) titulos: HashMap<i64, String>,
    /// As miniaturas, pelo identificador.
    pub(crate) miniaturas: HashMap<String, MiniaturaDaGaleria>,
}

impl Galeria {
    /// Quantas linhas a lista tem.
    pub(crate) fn linhas(&self) -> usize {
        if self.em_grade {
            linhas_da_grade(self.itens.len(), self.colunas)
        } else {
            self.itens.len()
        }
    }
}

/// A galeria embutida na seção Anexos, se já foi aberta nesta sessão.
pub fn aberto(ui: &Ui) -> Option<FrmAnexosComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.tabAnexos.id)
        .iter()
        .find_map(|&form| FrmAnexos::components_of(ui, form))
}

/// A seção Anexos apareceu: a galeria entra na página dela (na primeira vez da sessão) e lê de
/// novo. Sem o núcleo (os testes de tela que não precisam dele), a página fica vazia.
pub fn mostrar(ui: &mut Ui) {
    if let Some(form) = garantir(ui) {
        com_o_vm(ui, form, GaleriaViewModel::carregar);
    }
}

/// O "Ver anexos" do painel do grupo (8.15): a seção Anexos, já escolhida na conversa
/// `conversa_id` (o chip com o nome dela e o "×" que volta a todas).
pub fn mostrar_da_conversa(ui: &mut Ui, conversa_id: i64) {
    let Some(form) = garantir(ui) else {
        return;
    };
    // A escolha começa a leitura; a da troca de seção não pede outra (já há uma em andamento).
    com_o_vm(ui, form, move |vm| vm.escolher_conversa(conversa_id));
    crate::telas::principal::ligacao::mostrar_secao(ui, Secao::Anexos);
}

/// O fim da sessão: a galeria sai (o ViewModel, a ponte e as miniaturas caem junto); a próxima
/// conta abre a dela.
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        ui.free(c.form.id);
    }
}

/// O form da galeria, embutido agora se ainda não estava.
fn garantir(ui: &mut Ui) -> Option<ComponentId> {
    let nucleo = crate::telas::nucleo(ui)?;
    match aberto(ui) {
        Some(c) => Some(c.form.id),
        None => match embutir(ui, &nucleo) {
            Ok(form) => Some(form),
            Err(erro) => {
                tracing::error!(%erro, "a galeria dos anexos não abriu");
                None
            }
        },
    }
}

fn embutir(ui: &mut Ui, nucleo: &Nucleo) -> Result<ComponentId, aylis::Error> {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("Os anexos não abriram.").into());
    };
    let c = FrmAnexos::create_in(ui, principal.tabAnexos.id)?;
    c.form.set_align(ui, "client");
    let painel = match PainelDeEstado::embutir(ui, c.pnlEstadoAnexos.id) {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    let vm = GaleriaViewModel::new(nucleo.clone());
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar_o_estado(ui, c, painel, estado));
    ui.with_form::<FrmAnexos>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    Ok(form)
}

/// Chama `agir` com o ViewModel da galeria `form`, se ela ainda está aberta.
pub(crate) fn com_o_vm(ui: &mut Ui, form: ComponentId, agir: impl FnOnce(&GaleriaViewModel) + 'static) {
    ui.with_form::<FrmAnexos>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            agir(&tela.vm);
        }
    });
}

/// Os botões da direção, cada um com a sua.
pub(crate) fn botoes_da_direcao(c: &FrmAnexosComponents) -> [(DirecaoAnexos, Button); 3] {
    [
        (DirecaoAnexos::Todos, c.btnDirecaoTodos),
        (DirecaoAnexos::Enviados, c.btnEnviados),
        (DirecaoAnexos::Recebidos, c.btnRecebidos),
    ]
}

/// Os botões do tipo, cada um com o seu.
pub(crate) fn botoes_do_tipo(c: &FrmAnexosComponents) -> [(FiltroAnexos, Button); 5] {
    [
        (FiltroAnexos::Todos, c.btnTiposTodos),
        (FiltroAnexos::Imagens, c.btnImagens),
        (FiltroAnexos::Arquivos, c.btnArquivos),
        (FiltroAnexos::Audios, c.btnAudios),
        (FiltroAnexos::Gravacoes, c.btnGravacoes),
    ]
}

/// Os botões marcados pelo estado (o clique do Aylis troca o `checked` do botão `checkable`; o
/// estado põe de volta).
pub(crate) fn marcar_os_filtros(ui: &mut Ui, c: &FrmAnexosComponents, direcao: DirecaoAnexos, filtro: FiltroAnexos) {
    for (d, botao) in botoes_da_direcao(c) {
        botao.set_checked(ui, d == direcao);
    }
    for (f, botao) in botoes_do_tipo(c) {
        botao.set_checked(ui, f == filtro);
    }
}

/// O título de cada conversa da lista da conta.
fn titulos_das_conversas(ui: &Ui) -> HashMap<i64, String> {
    crate::telas::nucleo(ui)
        .map(|nucleo| {
            nucleo
                .conversas()
                .atuais()
                .into_iter()
                .map(|c| (c.id, c.titulo()))
                .collect()
        })
        .unwrap_or_default()
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela).
fn mostrar_o_estado(ui: &mut Ui, c: FrmAnexosComponents, painel: PainelDeEstado, estado: EstadoDaGaleria) {
    marcar_os_filtros(ui, &c, estado.direcao, estado.filtro);
    let titulos = titulos_das_conversas(ui);
    let com_conversa = estado.conversa != 0;
    c.pnlConversaAnexos.set_visible(ui, com_conversa);
    if com_conversa {
        let titulo = titulo_da_conversa(estado.conversa, titulos.get(&estado.conversa).map(String::as_str));
        c.lblConversaAnexos.set_text(ui, titulo.as_str());
        c.lblConversaAnexos.set_hint(ui, titulo.as_str());
    }
    match &estado.carga {
        CargaDaGaleria::Carregando => painel.carregando(ui, &aylis::tr("Carregando...")),
        CargaDaGaleria::Erro(texto) => {
            let form = c.form.id;
            let tentar: TentarDeNovo =
                std::rc::Rc::new(move |ui: &mut Ui| com_o_vm(ui, form, GaleriaViewModel::carregar));
            painel.erro(ui, texto, Some(tentar));
        }
        CargaDaGaleria::Pronta if estado.itens.is_empty() => {
            painel.vazio(ui, &texto_do_vazio(), "", "attach");
        }
        CargaDaGaleria::Pronta => painel.esconder(ui),
    }
    let com_lista = estado.carga == CargaDaGaleria::Pronta && !estado.itens.is_empty();
    c.pnlEstadoAnexos.set_visible(ui, !com_lista);
    c.lstAnexos.set_visible(ui, com_lista);

    // A grade: a largura da página (a lista pode estar escondida e sem a largura dela ainda).
    let em_grade = estado.filtro.em_grade();
    let largura = ui.control(c.form.id).map_or(0.0, |f| f.bounds().width);
    let util = (largura - FORA_DA_GRADE).max(120.0);
    let colunas = colunas_da_grade(util);
    let lado = (util / colunas as f32).floor();
    let quantas = if em_grade {
        linhas_da_grade(estado.itens.len(), colunas)
    } else {
        estado.itens.len()
    };
    let altura = if em_grade { lado } else { ALTURA_DA_LINHA };
    c.lstAnexos.set_sizes(ui, vec![altura.to_string(); quantas].join(";"));
    let itens = estado.itens;
    let conversa = estado.conversa;
    ui.with_form::<FrmAnexos>(c.form.id, move |frm, _| {
        let galeria = &mut frm.data.galeria;
        galeria.itens = itens;
        galeria.em_grade = em_grade;
        galeria.colunas = colunas;
        galeria.lado = lado;
        galeria.conversa = conversa;
        galeria.titulos = titulos;
        if galeria.miniaturas.len() > MINIATURAS_GUARDADAS {
            galeria.miniaturas.clear();
        }
    });
    c.lstAnexos
        .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
    VirtualList::refresh(ui, c.lstAnexos.id);
    ui.invalidate();
}

/// As peças de uma linha da lista (uma cópia do modelo).
#[derive(Clone, Copy)]
pub(crate) struct Linha {
    pub(crate) item: Panel,
    pub(crate) imagem: ComponentId,
    pub(crate) icone: Icon,
    pub(crate) nome: Label,
    pub(crate) detalhe: Label,
    pub(crate) autor: Label,
    pub(crate) abrir_mensagem: Button,
    pub(crate) baixar: Button,
    pub(crate) grade: Layout,
}

impl Linha {
    pub(crate) fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        Some(Self {
            item: Panel {
                id: ui.find_in(linha, "pnlItemAnexo")?,
            },
            imagem: ui.find_in(linha, "imgIconeAnexo")?,
            icone: Icon {
                id: ui.find_in(linha, "icnIconeAnexo")?,
            },
            nome: Label {
                id: ui.find_in(linha, "lblNomeAnexo")?,
            },
            detalhe: Label {
                id: ui.find_in(linha, "lblDetalheAnexo")?,
            },
            autor: Label {
                id: ui.find_in(linha, "lblAutorAnexo")?,
            },
            abrir_mensagem: Button {
                id: ui.find_in(linha, "btnAbrirMensagemAnexo")?,
            },
            baixar: Button {
                id: ui.find_in(linha, "btnBaixarAnexo")?,
            },
            grade: Layout {
                id: ui.find_in(linha, "lytGradeAnexo")?,
            },
        })
    }
}

/// As peças de uma célula da grade (`coluna` de 0 a 5).
#[derive(Clone, Copy)]
struct Celula {
    painel: Panel,
    imagem: ComponentId,
    icone: Icon,
}

impl Celula {
    fn de(ui: &Ui, linha: ComponentId, coluna: usize) -> Option<Self> {
        let n = coluna + 1;
        Some(Self {
            painel: Panel {
                id: ui.find_in(linha, &format!("pnlCelulaAnexo{n}"))?,
            },
            imagem: ui.find_in(linha, &format!("imgCelulaAnexo{n}"))?,
            icone: Icon {
                id: ui.find_in(linha, &format!("icnCelulaAnexo{n}"))?,
            },
        })
    }
}

/// Preenche a `linha` da lista com o anexo `indice` (ou a fileira `indice` da grade). Perto do
/// fim, pede a próxima página.
pub(crate) fn preencher_linha(
    ui: &mut Ui,
    form: ComponentId,
    linha: ComponentId,
    galeria: &mut Galeria,
    indice: usize,
) {
    let Some(l) = Linha::de(ui, linha) else {
        tracing::warn!("a linha dos anexos não tem as peças do modelo");
        return;
    };
    if galeria.em_grade {
        l.item.set_visible(ui, false);
        l.grade.set_visible(ui, true);
        preencher_a_fileira(ui, form, linha, galeria, indice);
    } else {
        l.grade.set_visible(ui, false);
        l.item.set_visible(ui, true);
        if let Some(anexo) = galeria.itens.get(indice).cloned() {
            preencher_o_item(ui, form, l, galeria, &anexo);
        }
    }
    ui.invalidate();
}

/// O item da lista: a miniatura (ou o ícone do tipo), o nome, o tamanho com a data (e a conversa,
/// na lista de todas), quem mandou, e os botões.
fn preencher_o_item(ui: &mut Ui, form: ComponentId, l: Linha, galeria: &mut Galeria, anexo: &AnexoDaConversa) {
    let nome = texto_do_nome(anexo);
    l.nome.set_text(ui, nome.as_str());
    l.nome.set_hint(ui, nome.as_str());
    let agora = OffsetDateTime::now_utc();
    let fuso = conversa_registro::fuso_local(agora);
    let hoje = agora.to_offset(fuso).date();
    let data = anexo
        .criado_em
        .map(|momento| data_do_anexo(momento, conversa_registro::fuso_local(momento), hoje))
        .unwrap_or_default();
    let conversa = (galeria.conversa == 0)
        .then(|| anexo.nome_da_conversa(galeria.titulos.get(&anexo.conversa_id).map(String::as_str)));
    l.detalhe.set_text(
        ui,
        detalhe_do_anexo(&formatar_tamanho(anexo.tamanho), &data, conversa.as_deref()),
    );
    l.autor.set_text(ui, anexo.autor_nome.trim());
    let miniatura = if anexo.tipo == TipoConteudo::Imagem {
        miniatura(ui, form, galeria, anexo)
    } else {
        None
    };
    l.icone.set_icon(ui, icone_do_anexo(anexo));
    l.icone.set_visible(ui, miniatura.is_none());
    if let Some(view) = ui.get_mut::<ImageView>(l.imagem) {
        view.set_picture(miniatura);
    }

    let (conversa_id, mensagem_id) = (anexo.conversa_id, anexo.mensagem_id);
    ui.on(l.abrir_mensagem.id, "on_click", move |ui, _, _| {
        abrir_a_mensagem(ui, conversa_id, mensagem_id)
    });
    let (identificador, nome_do_arquivo) = (anexo.identificador.como_texto().to_owned(), nome_para_baixar(anexo));
    ui.on(l.baixar.id, "on_click", move |ui, _, _| {
        arquivos::ligacao::baixar(ui, identificador.clone(), nome_do_arquivo.clone());
    });
    let alvo = anexo.clone();
    ui.on(l.item.id, "on_click", move |ui, _, _| abrir(ui, form, alvo.clone()));
    let alvo = anexo.clone();
    ui.on(l.item.id, "on_key_down", move |ui, _, args| {
        if enter_ou_espaco(ui, args) {
            abrir(ui, form, alvo.clone());
        }
    });
}

/// A fileira `indice` da grade: as células das imagens dela, do tamanho da coluna; as que sobram
/// ficam escondidas.
fn preencher_a_fileira(ui: &mut Ui, form: ComponentId, linha: ComponentId, galeria: &mut Galeria, indice: usize) {
    let lado_da_celula = (galeria.lado - FOLGA_DA_GRADE).max(1.0);
    for coluna in 0..CELULAS_NO_MODELO {
        let Some(celula) = Celula::de(ui, linha, coluna) else {
            continue;
        };
        let posicao = indice * galeria.colunas + coluna;
        let anexo = (coluna < galeria.colunas)
            .then(|| galeria.itens.get(posicao).cloned())
            .flatten();
        let Some(anexo) = anexo else {
            celula.painel.set_visible(ui, false);
            continue;
        };
        celula.painel.set_visible(ui, true);
        celula.painel.set_width(ui, f64::from(lado_da_celula));
        celula.painel.set_hint(ui, texto_do_nome(&anexo).as_str());
        let miniatura = miniatura(ui, form, galeria, &anexo);
        celula.icone.set_visible(ui, miniatura.is_none());
        if let Some(view) = ui.get_mut::<ImageView>(celula.imagem) {
            view.set_picture(miniatura);
        }
        let alvo = anexo.clone();
        ui.on(celula.painel.id, "on_click", move |ui, _, _| {
            abrir(ui, form, alvo.clone())
        });
        ui.on(celula.painel.id, "on_key_down", move |ui, _, args| {
            if enter_ou_espaco(ui, args) {
                abrir(ui, form, anexo.clone());
            }
        });
    }
}

/// O Enter ou o Espaço sem modificador (sem repetir): a tecla fica tratada.
fn enter_ou_espaco(ui: &mut Ui, args: &EventArgs) -> bool {
    let EventArgs::Key(tecla) = args else {
        return false;
    };
    let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
    if matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador {
        ui.reply("handled", true);
        return !tecla.repeat;
    }
    false
}

/// A miniatura da imagem `anexo`, se já chegou; senão, o pedido (uma vez por identificador) e
/// `None` (a linha fica com o ícone até ela chegar). Com a "mídia só ao clicar", nada é pedido.
fn miniatura(ui: &mut Ui, form: ComponentId, galeria: &mut Galeria, anexo: &AnexoDaConversa) -> Option<Image> {
    let chave = anexo.identificador.como_texto().to_owned();
    match galeria.miniaturas.get(&chave) {
        Some(MiniaturaDaGaleria::Pronta(imagem)) => return Some(imagem.clone()),
        Some(MiniaturaDaGaleria::Carregando | MiniaturaDaGaleria::Falhou) => return None,
        None => {}
    }
    if crate::telas::nucleo(ui).is_none_or(|nucleo| nucleo.midia_so_ao_clicar()) {
        return None;
    }
    galeria.miniaturas.insert(chave.clone(), MiniaturaDaGaleria::Carregando);
    let origem = OrigemDoAnexo::Servidor(chave.clone());
    miniaturas::carregar(ui, origem, LADO_DA_MINIATURA_DA_BOLHA, move |ui, pronta| {
        // Depois de quem pediu: o pedido sai de dentro do preenchimento da lista.
        ui.poster().post(move |ui| miniatura_chegou(ui, form, chave, pronta));
    });
    None
}

/// A miniatura `chave` chegou (ou não abriu): guardada no form, e as linhas à vista de novo.
fn miniatura_chegou(ui: &mut Ui, form: ComponentId, chave: String, pronta: Option<ImagemPronta>) {
    let miniatura = match pronta {
        Some(pronta) => MiniaturaDaGaleria::Pronta(Image::encoded(pronta.bytes)),
        None => MiniaturaDaGaleria::Falhou,
    };
    let Some(frm) = ui.form_instance_mut::<FrmAnexos>(form) else {
        return;
    };
    frm.data.galeria.miniaturas.insert(chave, miniatura);
    if let Some(c) = FrmAnexos::components_of(ui, form) {
        VirtualList::refresh(ui, c.lstAnexos.id);
        ui.invalidate();
    }
}

/// O clique no anexo (ou na célula da grade), depois do clique: a troca de seção e as janelas
/// mexem na tela inteira.
fn abrir(ui: &mut Ui, form: ComponentId, anexo: AnexoDaConversa) {
    ui.poster().post(move |ui| abrir_agora(ui, form, anexo));
}

fn abrir_agora(ui: &mut Ui, form: ComponentId, anexo: AnexoDaConversa) {
    let identificador = anexo.identificador.como_texto().to_owned();
    let nome = nome_para_baixar(&anexo);
    match ao_abrir(&anexo) {
        AoAbrir::Imagem => abrir_a_imagem(ui, form, &anexo),
        AoAbrir::Arquivo(tipo) => {
            let extensao = anexo.extensao_do_arquivo();
            if tipo == crate::telas::chat::midia::TipoDoArquivo::Pdf {
                arquivos::ligacao::abrir_o_pdf(ui, identificador, nome);
            } else if visualizador_office::abre_no_app(&extensao) {
                arquivos::ligacao::abrir_o_documento(ui, identificador, nome, extensao);
            } else {
                let para_abrir = arquivos::nome_para_abrir(&nome, &extensao);
                arquivos::ligacao::abrir(ui, identificador, para_abrir, tipo);
            }
        }
        AoAbrir::NaMensagem => abrir_a_mensagem_agora(ui, anexo.conversa_id, anexo.mensagem_id),
        AoAbrir::Baixar => arquivos::ligacao::baixar(ui, identificador, nome),
    }
}

/// A imagem no visualizador, com as imagens da lista à volta (W `abrirImagem`: a galeria são as
/// imagens que vieram, na ordem da lista).
fn abrir_a_imagem(ui: &mut Ui, form: ComponentId, anexo: &AnexoDaConversa) {
    let Some(frm) = ui.form_instance::<FrmAnexos>(form) else {
        return;
    };
    let imagens: Vec<&AnexoDaConversa> = frm
        .data
        .galeria
        .itens
        .iter()
        .filter(|a| a.tipo == TipoConteudo::Imagem)
        .collect();
    let atual = imagens
        .iter()
        .position(|a| a.anexo_id == anexo.anexo_id && a.mensagem_id == anexo.mensagem_id)
        .unwrap_or(0);
    let galeria: Vec<ImagemDaConversa> = imagens
        .into_iter()
        .map(|a| ImagemDaConversa {
            mensagem_id: a.mensagem_id,
            ordem: 0,
            origem: Some(OrigemDoAnexo::Servidor(a.identificador.como_texto().to_owned())),
            nome: texto_do_nome(a),
            legenda: String::new(),
        })
        .collect();
    if galeria.is_empty() {
        return;
    }
    if let Err(erro) = visualizador::ligacao::abrir(ui, galeria, atual) {
        tracing::warn!(%erro, "o visualizador da galeria não abriu");
    }
}

/// O "Abrir mensagem" (W `open-message`): a conversa do anexo abre na seção Chat, na mensagem
/// dele, se for da lista da conta. Depois do clique: a troca de seção mexe na janela inteira.
fn abrir_a_mensagem(ui: &mut Ui, conversa_id: i64, mensagem_id: i64) {
    ui.poster()
        .post(move |ui| abrir_a_mensagem_agora(ui, conversa_id, mensagem_id));
}

fn abrir_a_mensagem_agora(ui: &mut Ui, conversa_id: i64, mensagem_id: i64) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    match crate::telas::chat::salto::abrir_na_mensagem(ui, &nucleo, conversa_id, mensagem_id) {
        Ok(true) => {}
        Ok(false) => tracing::info!("a conversa do anexo não está na lista da conta"),
        Err(erro) => tracing::warn!(%erro, "a mensagem do anexo não abriu"),
    }
}

/// A lista pôs a linha `indice` à vista: perto do fim, a próxima página (se houver).
pub(crate) fn perto_do_fim(galeria: &Galeria, indice: usize) -> bool {
    indice + PERTO_DO_FIM >= galeria.linhas()
}

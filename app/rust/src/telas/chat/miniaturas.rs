//! As imagens nas bolhas do chat (4.7, FC-404, ANX-04; W `BolhaImagem.vue` e o
//! `MessageContent.vue`; K `Anexos.kt`): as miniaturas, guardadas no `Ui`, e as peças das bolhas
//! (as regras estão no [`super::midia`]).
//!
//! - **A miniatura** sai do arquivo do cache (o download da 4.5, pelo identificador validado) ou
//!   do arquivo do computador (a minha otimista, `local:`), preparada fora da tela
//!   ([`conversa_dados::preparar_a_imagem`], no `spawn_blocking`). Fica na memória pela chave da
//!   origem, as [`MINIATURAS_GUARDADAS`] mais recentes; a que sai é lida de novo do cache quando
//!   a bolha volta. A `Image` do Aylis é a mesma enquanto a miniatura fica (o canvas a guarda
//!   decodificada pelo id dela).
//! - **Quando chega**, as linhas das mensagens com aquela imagem são medidas de novo (a bolha
//!   passa do tamanho de "carregando" ao da imagem) e, as que estão à vista, preenchidas de novo;
//!   a galeria do visualizador aberto também.
//! - **A que não abre** (o download que falhou, o arquivo que não é imagem) fica com o ícone da
//!   imagem quebrada, até o chat abrir de novo.
//! - **O vídeo** (4.11) usa a mesma foto da bolha padrão, com o primeiro quadro e o "play" por
//!   cima ([`super::video`]); a miniatura dele fica aqui também, na chave do vídeo.
//! - **A mídia só ao clicar** (4.22, MSG-18; W `deveBloquear`/`liberar` do `MessageContent.vue`):
//!   com a opção ligada ([`Nucleo::midia_so_ao_clicar`](conversa_dados::Nucleo::midia_so_ao_clicar)),
//!   a imagem e o vídeo do servidor ficam com o ícone e "Clique para abrir" (ou "Clique para
//!   carregar"), sem download, até o clique ([`espera_o_clique`]); o clique libera aquele anexo
//!   ([`liberar_se_espera`]) e a bolha baixa, e o clique seguinte abre. A do computador (a minha
//!   otimista, o `localUrl` do web) e a que já está na memória não esperam.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use aylis::controls::{ImageView, VirtualList};
use aylis::core::Image;
use aylis::prelude::*;
use conversa_dados::{ImagemPronta, LADO_DA_MINIATURA_DA_BOLHA, preparar_a_imagem};
use conversa_modelo::mensagem::Mensagem;

use super::ligacao::{self, copias_das_respostas, peca_da_copia};
use super::midia::{
    OrigemDoAnexo, PecaDaBolha, chave_do_video, galeria_da_conversa, imagem_sozinha, posicao_na_galeria,
    tamanho_na_bolha,
};
use super::video::{self, PecasDaFoto};
use crate::generated::{FrmChat, FrmChatComponents, Icon, Label, Layout, Markdown, Panel};
use crate::telas::arquivos::ligacao::PecasDaLinha;
use crate::telas::{self, arquivos, visualizador};

/// Quantas miniaturas ficam na memória.
pub const MINIATURAS_GUARDADAS: usize = 96;
/// O ícone da imagem que ainda não chegou.
const ICONE_CARREGANDO: &str = "material:image";
/// O ícone da imagem que não abriu.
const ICONE_QUEBRADA: &str = "material:broken_image";

/// Os anexos que a pessoa liberou com o clique (4.22), pela chave da origem: valem até fechar o
/// app (o mesmo anexo noutra mensagem também baixa).
#[derive(Default)]
struct Liberadas(HashSet<String>);

/// A mídia de `origem` espera o clique (4.22): a mídia só ao clicar ligada, o anexo do servidor
/// (o do computador não gasta a rede), ainda não liberado e sem a `chave` (a da imagem, ou a do
/// primeiro quadro do vídeo) na memória.
pub(crate) fn espera_o_clique(ui: &Ui, origem: Option<&OrigemDoAnexo>, chave: &str) -> bool {
    let Some(origem) = origem.filter(|o| matches!(o, OrigemDoAnexo::Servidor(_))) else {
        return false;
    };
    let ligada = telas::nucleo(ui).is_some_and(|n| n.midia_so_ao_clicar());
    ligada
        && !ui
            .extension_ref::<Liberadas>()
            .is_some_and(|l| l.0.contains(&origem.chave()))
        && !ui
            .extension_ref::<Miniaturas>()
            .is_some_and(|m| m.itens.contains_key(chave))
}

/// O clique na mídia que espera ([`espera_o_clique`]): libera o anexo e preenche de novo as bolhas
/// com ele, depois do handler (agora elas baixam). `false`: não esperava, e o clique é o de sempre.
pub(crate) fn liberar_se_espera(ui: &mut Ui, origem: Option<&OrigemDoAnexo>, chave: &str) -> bool {
    if !espera_o_clique(ui, origem, chave) {
        return false;
    }
    let Some(origem) = origem else {
        return false;
    };
    let liberada = origem.chave();
    ui.extension::<Liberadas>().0.insert(liberada.clone());
    ui.poster().post(move |ui| miniatura_chegou(ui, &liberada));
    true
}

/// O texto da imagem que espera o clique (o "Toque para abrir" do web, com o clique).
fn clique_para_abrir() -> String {
    aylis::tr("Clique para abrir")
}

/// Uma miniatura: carregando, pronta (a imagem e o tamanho original) ou a que não abriu.
#[derive(Debug, Clone)]
pub enum Miniatura {
    Carregando,
    Pronta { imagem: Image, original: (u32, u32) },
    Falhou,
}

impl Miniatura {
    /// O tamanho original, se está pronta.
    pub fn original(&self) -> Option<(u32, u32)> {
        match self {
            Miniatura::Pronta { original, .. } => Some(*original),
            _ => None,
        }
    }

    fn imagem(&self) -> Option<Image> {
        match self {
            Miniatura::Pronta { imagem, .. } => Some(imagem.clone()),
            _ => None,
        }
    }
}

/// As miniaturas na memória, pela chave da origem ([`OrigemDoAnexo::chave`]), com a ordem de uso.
#[derive(Default)]
pub struct Miniaturas {
    itens: HashMap<String, Miniatura>,
    uso: VecDeque<String>,
}

impl Miniaturas {
    /// A miniatura da `chave`, se está na memória (a do vídeo também: [`super::video`]).
    pub(super) fn buscar(&self, chave: &str) -> Option<Miniatura> {
        self.itens.get(chave).cloned()
    }

    pub(super) fn guardar(&mut self, chave: String, miniatura: Miniatura) {
        self.uso.retain(|c| *c != chave);
        self.uso.push_back(chave.clone());
        self.itens.insert(chave, miniatura);
        while self.uso.len() > MINIATURAS_GUARDADAS {
            if let Some(velha) = self.uso.pop_front() {
                self.itens.remove(&velha);
            }
        }
    }

    /// Quantas estão na memória (as carregando inclusive).
    pub fn quantas(&self) -> usize {
        self.itens.len()
    }
}

/// A miniatura de `origem`: a que já está na memória ou, sem ela, "carregando", com o pedido feito
/// agora (a resposta volta pelo [`miniatura_chegou`]).
pub fn miniatura(ui: &mut Ui, origem: &OrigemDoAnexo) -> Miniatura {
    let chave = origem.chave();
    if let Some(m) = ui.extension::<Miniaturas>().itens.get(&chave) {
        return m.clone();
    }
    ui.extension::<Miniaturas>()
        .guardar(chave.clone(), Miniatura::Carregando);
    carregar(ui, origem.clone(), LADO_DA_MINIATURA_DA_BOLHA, move |ui, pronta| {
        let miniatura = match pronta {
            Some(pronta) => Miniatura::Pronta {
                original: (pronta.largura_original, pronta.altura_original),
                imagem: Image::encoded(pronta.bytes),
            },
            None => Miniatura::Falhou,
        };
        ui.extension::<Miniaturas>().guardar(chave.clone(), miniatura);
        miniatura_chegou(ui, &chave);
    });
    Miniatura::Carregando
}

/// A miniatura de `origem` se já está na memória (sem pedir).
pub fn miniatura_guardada(ui: &Ui, origem: &OrigemDoAnexo) -> Option<Miniatura> {
    ui.extension_ref::<Miniaturas>()?.itens.get(&origem.chave()).cloned()
}

/// Prepara a imagem de `origem` com até `lado` pixels fora da tela: o download pelo cache (o
/// identificador) ou o arquivo do computador; `ao_chegar` recebe a imagem (ou `None`, se não abriu)
/// na thread da tela. Sem o núcleo (o form sem o app), `None` na hora.
pub fn carregar(
    ui: &mut Ui,
    origem: OrigemDoAnexo,
    lado: u32,
    ao_chegar: impl FnOnce(&mut Ui, Option<ImagemPronta>) + Send + 'static,
) {
    preparar_fora_da_tela(ui, origem, move |caminho| preparar_a_imagem(caminho, lado), ao_chegar);
}

/// O miolo do [`carregar`]: o arquivo de `origem` (o download pelo cache, ou o do computador) passa
/// pelo `preparar` no `spawn_blocking`, e `ao_chegar` recebe o que saiu (ou `None`) na thread da
/// tela. O visualizador prepara assim a imagem com os quadros do GIF animado (IR-11).
pub fn preparar_fora_da_tela<T: Send + 'static>(
    ui: &mut Ui,
    origem: OrigemDoAnexo,
    preparar: impl FnOnce(&std::path::Path) -> Result<T, String> + Send + 'static,
    ao_chegar: impl FnOnce(&mut Ui, Option<T>) + Send + 'static,
) {
    let Some(nucleo) = telas::nucleo(ui) else {
        ao_chegar(ui, None);
        return;
    };
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let caminho = match origem {
            OrigemDoAnexo::Servidor(identificador) => nucleo.downloads().baixar(&identificador).await.ok(),
            OrigemDoAnexo::Local(caminho) => Some(caminho),
        };
        let pronta = match caminho {
            Some(caminho) => tokio::task::spawn_blocking(move || preparar(&caminho))
                .await
                .ok()
                .and_then(|preparada| match preparada {
                    Ok(pronta) => Some(pronta),
                    Err(erro) => {
                        tracing::info!(%erro, "a imagem do anexo não abriu");
                        None
                    }
                }),
            None => None,
        };
        poster.post(move |ui| ao_chegar(ui, pronta));
    });
}

/// A miniatura `chave` chegou: as linhas do chat aberto com ela são medidas de novo e, as à vista,
/// preenchidas de novo; a galeria do visualizador aberto também.
pub fn miniatura_chegou(ui: &mut Ui, chave: &str) {
    visualizador::ligacao::miniatura_chegou(ui, chave);
    // Em todos os chats abertos: o da principal e os das janelas separadas (9.6).
    for (c, _) in ligacao::todos(ui) {
        refazer_as_linhas(ui, &c, chave);
    }
}

/// As linhas do chat `c` com a miniatura `chave` são medidas de novo e, as à vista, preenchidas.
fn refazer_as_linhas(ui: &mut Ui, c: &FrmChatComponents, chave: &str) {
    let chave = chave.to_owned();
    let saida = Rc::new(std::cell::RefCell::new(None));
    let guarda = Rc::clone(&saida);
    ui.with_form::<FrmChat>(c.form.id, move |frm, _| {
        let linhas: Vec<(usize, Mensagem)> = frm
            .data
            .mensagens
            .iter()
            .enumerate()
            .filter(|(_, m)| usa_a_chave(m, &chave))
            .map(|(i, m)| (i, m.clone()))
            .collect();
        *guarda.borrow_mut() = Some((linhas, frm.data.eu, frm.data.reveladas.clone()));
    });
    let Some((linhas, eu, reveladas)) = saida.borrow_mut().take() else {
        return;
    };
    let lista = c.lstMensagens.id;
    for (indice, mensagem) in linhas {
        if VirtualList::item(ui, lista, indice).is_some() {
            ligacao::preencher_a_bolha(ui, c, indice, &mensagem, eu, reveladas.contains(&mensagem.id));
        }
        VirtualList::invalidate_sizes(ui, lista, indice, 1);
    }
    ui.invalidate();
}

/// A `mensagem` mostra a imagem da `chave` (ou o primeiro quadro do vídeo, 4.11), nela ou na
/// citação?
fn usa_a_chave(mensagem: &Mensagem, chave: &str) -> bool {
    let usa = |m: &Mensagem| {
        m.conteudos
            .iter()
            .filter_map(|c| super::midia::origem_do_conteudo(m, c))
            .any(|o| o.chave() == chave || chave_do_video(&o) == chave)
    };
    // As imagens dos níveis da citação também (7.7).
    usa(mensagem) || (mensagem.referencia.is_some() && super::citacao::mensagens_dos_niveis(mensagem).iter().any(usa))
}

/// Põe a miniatura de `origem` na `imagem` e o ícone certo no `icone` (escondido com a imagem
/// pronta), e a dica no `painel`. A que espera o clique (4.22) fica com o ícone e o `clique`, sem
/// pedir nada. Devolve o tamanho original, se a imagem está pronta.
fn mostrar_a_miniatura(ui: &mut Ui, pecas: [ComponentId; 4], origem: Option<&OrigemDoAnexo>) -> Option<(u32, u32)> {
    let [painel, imagem, icone, clique] = pecas;
    let espera = origem.is_some_and(|o| espera_o_clique(ui, Some(o), &o.chave()));
    let rotulo = Label { id: clique };
    rotulo.set_visible(ui, espera);
    if espera {
        if let Some(view) = ui.get_mut::<ImageView>(imagem) {
            view.set_picture(None);
        }
        let icone = Icon { id: icone };
        icone.set_visible(ui, true);
        icone.set_icon(ui, ICONE_CARREGANDO);
        rotulo.set_text(ui, clique_para_abrir());
        Panel { id: painel }.set_hint(ui, clique_para_abrir());
        return None;
    }
    Panel { id: painel }.set_hint(ui, aylis::tr("Abrir a imagem"));
    let miniatura = match origem {
        Some(origem) => miniatura(ui, origem),
        None => Miniatura::Falhou,
    };
    if let Some(view) = ui.get_mut::<ImageView>(imagem) {
        view.set_picture(miniatura.imagem());
    }
    let icone = Icon { id: icone };
    icone.set_visible(ui, miniatura.imagem().is_none());
    icone.set_icon(
        ui,
        if matches!(miniatura, Miniatura::Falhou) {
            ICONE_QUEBRADA
        } else {
            ICONE_CARREGANDO
        },
    );
    miniatura.original()
}

/// A bolha de imagem sozinha (`TipoExibicao::Imagem`; W `BolhaImagem.vue`, K `BolhaImagem`) na
/// linha `indice`: a imagem no tamanho dela ([`tamanho_na_bolha`], até `largura_maxima` com a
/// moldura), a hora por cima, embaixo à direita, numa pílula escura, e o clique (ou o Enter) que
/// abre o visualizador nela. Devolve a largura da bolha, ou `None` sem as peças.
pub(crate) fn preencher_a_imagem_sozinha(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    minha: bool,
    hora: &str,
    largura_maxima: f32,
) -> Option<f32> {
    let lista = c.lstMensagens.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let modelos = if minha {
        [
            c.pnlImagemPropria.id,
            c.imgImagemPropria.id,
            c.icoImagemPropria.id,
            c.pnlHoraImagemPropria.id,
            c.lblHoraImagemPropria.id,
            c.lblCliqueImagemPropria.id,
        ]
    } else {
        [
            c.pnlImagemOutro.id,
            c.imgImagemOutro.id,
            c.icoImagemOutro.id,
            c.pnlHoraImagemOutro.id,
            c.lblHoraImagemOutro.id,
            c.lblCliqueImagemOutro.id,
        ]
    };
    let [bolha, imagem, icone, pilula, rotulo, clique] = modelos.map(|m| parte(ui, m));
    let (bolha, imagem, icone, pilula, rotulo, clique) = (bolha?, imagem?, icone?, pilula?, rotulo?, clique?);
    let (ordem, origem) = imagem_sozinha(mensagem)?;
    let moldura = ligacao::folga_horizontal(ui, bolha);
    let original = mostrar_a_miniatura(ui, [bolha, imagem, icone, clique], origem.as_ref());
    let (largura, altura) = tamanho_na_bolha(original, largura_maxima - moldura);
    let bolha_panel = Panel { id: bolha };
    bolha_panel.set_height(ui, f64::from(altura + moldura));
    let rotulo = Label { id: rotulo };
    rotulo.set_text(ui, hora);
    let pilula_largura = ligacao::largura_do_rotulo(ui, rotulo) + ligacao::folga_horizontal(ui, pilula) + 2.0;
    Panel { id: pilula }.set_width(ui, f64::from(pilula_largura.ceil()));
    ligar_a_abertura(ui, c.form.id, bolha, mensagem.id, ordem, origem, None);
    Some(largura + moldura)
}

/// As imagens e os arquivos (4.10) da bolha padrão, depois do texto, na linha `indice` (uma cópia
/// do modelo por peça, com a foto ou a linha do arquivo à mostra; as que sobram ficam escondidas
/// para a próxima mensagem da linha). Devolve a largura da mais larga (0 sem peças).
pub(crate) fn preencher_as_pecas(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    minha: bool,
    pecas: &[PecaDaBolha],
    largura_maxima: f32,
) -> f32 {
    preencher_as_pecas_em(ui, c, indice, mensagem, minha, pecas, largura_maxima, None)
}

/// As imagens, os vídeos e os arquivos de um nível da citação (7.7) no `lugar` das peças dele, como
/// os da bolha ([`preencher_as_pecas`]: as cópias da peça da linha). A `citada` é o nível como
/// mensagem (o id dela, do servidor); o clique numa imagem abre a galeria da conversa nela ou, se a
/// citada não está carregada, a galeria só das imagens dela.
#[allow(
    clippy::too_many_arguments,
    reason = "as mesmas peças da bolha, com o lugar do nível"
)]
pub(crate) fn preencher_as_pecas_da_citacao(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    citada: &Mensagem,
    minha: bool,
    pecas: &[PecaDaBolha],
    largura_maxima: f32,
    lugar: ComponentId,
) -> f32 {
    preencher_as_pecas_em(ui, c, indice, citada, minha, pecas, largura_maxima, Some(lugar))
}

/// As peças no lugar delas na bolha ou, com `no_lugar`, no de um nível da citação.
#[allow(
    clippy::too_many_arguments,
    reason = "as peças da bolha e o lugar, que muda na citação"
)]
fn preencher_as_pecas_em(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    minha: bool,
    pecas: &[PecaDaBolha],
    largura_maxima: f32,
    no_lugar: Option<ComponentId>,
) -> f32 {
    let lista = c.lstMensagens.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (modelos, do_arquivo) = if minha {
        (
            [
                c.lytAnexosPropria.id,
                c.lytPecaPropria.id,
                c.pnlFotoPropria.id,
                c.imgFotoPropria.id,
                c.icoFotoPropria.id,
                c.pnlPlayFotoPropria.id,
                c.lblCliqueFotoPropria.id,
            ],
            [
                c.pnlArquivoPropria.id,
                c.icoArquivoPropria.id,
                c.lblArquivoPropria.id,
                c.btnAbrirPropria.id,
                c.btnBaixarPropria.id,
                c.btnSalvarComoPropria.id,
            ],
        )
    } else {
        (
            [
                c.lytAnexosOutro.id,
                c.lytPecaOutro.id,
                c.pnlFotoOutro.id,
                c.imgFotoOutro.id,
                c.icoFotoOutro.id,
                c.pnlPlayFotoOutro.id,
                c.lblCliqueFotoOutro.id,
            ],
            [
                c.pnlArquivoOutro.id,
                c.icoArquivoOutro.id,
                c.lblArquivoOutro.id,
                c.btnAbrirOutro.id,
                c.btnBaixarOutro.id,
                c.btnSalvarComoOutro.id,
            ],
        )
    };
    let [
        Some(lugar),
        Some(modelo),
        Some(foto),
        Some(imagem),
        Some(icone),
        Some(play),
        Some(clique),
    ] = modelos.map(|m| parte(ui, m))
    else {
        return 0.0;
    };
    let [
        Some(linha),
        Some(ico),
        Some(nome),
        Some(abrir),
        Some(baixar),
        Some(salvar_como),
    ] = do_arquivo.map(|m| parte(ui, m))
    else {
        return 0.0;
    };
    // O `Markdown` do trecho de texto entre as peças (a bolha na ordem, `midia::bolha_na_ordem`).
    let Some(trecho) = parte(
        ui,
        if minha {
            c.mdTrechoPropria.id
        } else {
            c.mdTrechoOutro.id
        },
    ) else {
        return 0.0;
    };
    let lugar = no_lugar.unwrap_or(lugar);
    Layout { id: lugar }.set_visible(ui, !pecas.is_empty());
    let copias = copias_das_respostas(ui, lugar, modelo, pecas.len());
    // Na citação, a galeria da citada, se ela não está carregada na conversa.
    let citada = no_lugar.map(|_| Rc::new(mensagem.clone()));
    let mut mais_larga = 0.0_f32;
    for (copia, peca) in copias.into_iter().zip(pecas) {
        let na_copia = |ui: &Ui, peca: ComponentId| peca_da_copia(ui, modelo, peca, copia);
        let (Some(foto), Some(linha)) = (na_copia(ui, foto), na_copia(ui, linha)) else {
            continue;
        };
        // A cópia que mostrava uma imagem pode passar a vídeo ou a arquivo (7.10).
        super::copiar::registrar_a_imagem(ui, foto, None);
        // O trecho de texto (a cópia pode passar de texto a mídia e de volta).
        let trecho = na_copia(ui, trecho).map(|id| Markdown { id });
        if let PecaDaBolha::Texto(partes) = peca {
            Panel { id: foto }.set_visible(ui, false);
            Panel { id: linha }.set_visible(ui, false);
            let Some(texto) = trecho else {
                continue;
            };
            texto.set_visible(ui, true);
            // Os eventos não vão na cópia: o *link* e o Shift+F10, como no texto da bolha.
            ui.on(texto.id, "on_link", move |ui, _, args| ligacao::abrir_o_link(ui, args));
            super::acoes::ligar_o_teclado(ui, c.form.id, texto.id);
            mais_larga = mais_larga.max(ligacao::preencher_o_texto(ui, texto, partes));
            continue;
        }
        if let Some(texto) = trecho {
            texto.set_visible(ui, false);
            texto.set_text(ui, String::new());
        }
        let arquivo = match peca {
            PecaDaBolha::Imagem { .. } | PecaDaBolha::Video(_) | PecaDaBolha::Texto(_) => None,
            PecaDaBolha::Arquivo(arquivo) => Some(arquivo),
        };
        Panel { id: foto }.set_visible(ui, arquivo.is_none());
        Panel { id: linha }.set_visible(ui, arquivo.is_some());
        if let Some(arquivo) = arquivo {
            let pecas_da_linha = (
                na_copia(ui, ico),
                na_copia(ui, nome),
                na_copia(ui, abrir),
                na_copia(ui, baixar),
                na_copia(ui, salvar_como),
            );
            let (Some(icone), Some(nome), Some(abrir), Some(baixar), Some(salvar_como)) = pecas_da_linha else {
                continue;
            };
            let pecas_da_linha = PecasDaLinha {
                icone,
                nome,
                abrir,
                baixar,
                salvar_como,
            };
            let largura =
                arquivos::ligacao::preencher_a_linha(ui, pecas_da_linha, arquivo, c.dlgSalvarComo.id, largura_maxima);
            mais_larga = mais_larga.max(largura);
            continue;
        }
        let pecas_da_foto = (
            na_copia(ui, imagem),
            na_copia(ui, icone),
            na_copia(ui, play),
            na_copia(ui, clique),
        );
        let (Some(imagem), Some(icone), Some(play), Some(clique)) = pecas_da_foto else {
            continue;
        };
        let painel = Panel { id: foto };
        let original = match peca {
            // O vídeo (4.11): o primeiro quadro com o "play", e o clique no visualizador de vídeo.
            PecaDaBolha::Video(video) => {
                let pecas = PecasDaFoto {
                    painel: foto,
                    imagem,
                    icone,
                    play,
                    clique,
                    minha,
                };
                video::preencher_o_video(ui, c, pecas, video)
            }
            PecaDaBolha::Imagem { ordem, origem } => {
                Panel { id: play }.set_visible(ui, false);
                let original = mostrar_a_miniatura(ui, [foto, imagem, icone, clique], origem.as_ref());
                ligar_a_abertura(ui, c.form.id, foto, mensagem.id, *ordem, origem.clone(), citada.clone());
                original
            }
            PecaDaBolha::Arquivo(_) | PecaDaBolha::Texto(_) => continue,
        };
        let (largura, altura) = tamanho_na_bolha(original, largura_maxima);
        painel.set_width(ui, f64::from(largura));
        painel.set_height(ui, f64::from(altura));
        mais_larga = mais_larga.max(largura);
    }
    mais_larga
}

/// O clique e o Enter (ou o Espaço) em `painel` abrem o visualizador na imagem `ordem` da
/// mensagem `mensagem_id` (trocam a cada preenchimento: a linha passa a outra mensagem). A imagem
/// de `origem` que espera o clique (4.22) baixa em vez de abrir.
fn ligar_a_abertura(
    ui: &mut Ui,
    form: ComponentId,
    painel: ComponentId,
    mensagem_id: i64,
    ordem: i32,
    origem: Option<OrigemDoAnexo>,
    citada: Option<Rc<Mensagem>>,
) {
    // O "Copiar" do menu aberto pelo clique direito nesta imagem copia ela (7.10).
    super::copiar::registrar_a_imagem(ui, painel, origem.as_ref());
    let no_clique = origem.clone();
    let citada_no_clique = citada.clone();
    ui.on(painel, "on_click", move |ui, _, _| {
        abrir_ou_liberar(
            ui,
            form,
            mensagem_id,
            ordem,
            no_clique.as_ref(),
            citada_no_clique.as_deref(),
        );
    });
    ui.on(painel, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        // O Shift+F10 abre o menu da mensagem (7.2).
        if super::acoes::tecla_do_menu(ui, form, painel, tecla) {
            return;
        }
        if matches!(tecla.key, Key::Enter | Key::Space) && !tecla.repeat {
            ui.reply("handled", true);
            abrir_ou_liberar(ui, form, mensagem_id, ordem, origem.as_ref(), citada.as_deref());
        }
    });
}

/// A imagem que espera o clique baixa ([`liberar_se_espera`]); a outra abre no visualizador.
fn abrir_ou_liberar(
    ui: &mut Ui,
    form: ComponentId,
    mensagem_id: i64,
    ordem: i32,
    origem: Option<&OrigemDoAnexo>,
    citada: Option<&Mensagem>,
) {
    let chave = origem.map(OrigemDoAnexo::chave).unwrap_or_default();
    if !liberar_se_espera(ui, origem, &chave) {
        abrir_na_galeria(ui, form, mensagem_id, ordem, citada);
    }
}

/// Abre o visualizador na imagem `ordem` da mensagem `mensagem_id`, com a galeria da conversa
/// (as imagens das mensagens carregadas, sem as ocultas). Depois do handler: o visualizador fica
/// por cima da janela. Com a `citada` (7.7) que não está carregada na conversa, a galeria só das
/// imagens dela.
fn abrir_na_galeria(ui: &mut Ui, form: ComponentId, mensagem_id: i64, ordem: i32, citada: Option<&Mensagem>) {
    let saida = Rc::new(std::cell::RefCell::new(None));
    let guarda = Rc::clone(&saida);
    ui.with_form::<FrmChat>(form, move |frm, _| {
        *guarda.borrow_mut() = Some(galeria_da_conversa(&frm.data.mensagens));
    });
    let Some(mut galeria) = saida.borrow_mut().take() else {
        return;
    };
    let mut posicao = posicao_na_galeria(&galeria, mensagem_id, ordem);
    if posicao.is_none()
        && let Some(citada) = citada
    {
        galeria = galeria_da_conversa(std::slice::from_ref(citada));
        posicao = posicao_na_galeria(&galeria, mensagem_id, ordem);
    }
    let Some(posicao) = posicao else {
        return;
    };
    ui.poster().post(move |ui| {
        if let Err(erro) = visualizador::ligacao::abrir(ui, galeria, posicao) {
            tracing::warn!(%erro, "o visualizador não abriu");
        }
    });
}

//! O tema nas janelas (TODO 8.13): os dois temas do app guardados no `Ui`, a troca pelo
//! `Ui::set_shared_theme` do Aylis (um `Ui` só para todas as janelas: a principal, os
//! visualizadores, a chamada recebida; a barra de título do Windows acompanha o escuro) e o
//! "Seguir o Windows" pelo `TemaDoWindows` do `conversa-sistema` (o contorno da IR-15).
//!
//! - **No começo** (o `montar` do app): o [`preparar`] guarda o claro do projeto, monta o escuro
//!   e aplica o tema guardado, antes de a primeira janela aparecer.
//! - **O "Seguir o Windows"**: o `main` dá o tema dos apps do Windows ([`usar_o_tema_do_windows`];
//!   nos testes, o falso). Com ele escolhido, a escuta fica ligada: o aviso chega na thread dela,
//!   que lê o Windows ali mesmo (fora da tela) e leva o valor à tela pelo `Poster`. Com outro tema,
//!   a escuta cai.
//! - **A aba** (o `lytAbaTema` das Configurações): o [`pintar_a_aba`] põe a escolha no seletor e
//!   o [`escolher`] guarda e aplica.
//! - **As cores** (TODO 8.22 e 9.12): a paleta do projeto, guardada no começo, com as cores do tema
//!   pronto e as editadas à mão por cima ([`aplicar_as_cores`], pelo `Ui::set_palette`: o tema em
//!   uso é recalculado, e os outros a recebem no `set_shared_theme`). O quadro das cores, embutido
//!   na aba, é o `telas::configuracoes::cores`.

use std::sync::Arc;

use aylis::core::palette::Palette;
use aylis::core::{Theme, Ui};
use conversa_modelo::aparencia::PreferenciaTema;
use conversa_modelo::cores_personalizadas::{CoresPersonalizadas, ModoDasCores};
use conversa_modelo::temas_prontos::{TemaPronto, cores_do_tema};
use conversa_sistema::tema_do_windows::{EscutaDoTema, TemaDoWindows};

use super::{ARQUIVO_DO_ESCURO, indice_do_tema, montar_o_escuro, paleta_com_as_cores};
use crate::generated::FrmConfiguracoesComponents;

/// Os temas do app e o Windows (uma extensão do `Ui`).
#[derive(Default)]
struct TemasDoApp {
    claro: Option<Arc<Theme>>,
    /// `None`: o arquivo do escuro faltou ou não se leu (o app fica no claro).
    escuro: Option<Arc<Theme>>,
    windows: Option<Arc<dyn TemaDoWindows>>,
    /// A escuta das trocas do Windows, só com o "Seguir o Windows" escolhido.
    escuta: Option<Box<dyn EscutaDoTema>>,
    /// A paleta do projeto (a do `.aylisproj`), guardada no começo: as cores do tema pronto vão
    /// por cima dela, e o "Padrão" volta a ela.
    paleta_do_projeto: Option<Palette>,
}

/// Guarda o claro do projeto (o tema em uso ao abrir), monta o escuro e aplica o tema guardado.
pub fn preparar(ui: &mut Ui) {
    let claro = Arc::new(ui.theme().clone());
    let escuro = ler_o_cabecalho_do_escuro(ui).map(|cabecalho| Arc::new(montar_o_escuro(&claro, &cabecalho)));
    // A paleta do projeto é a de antes de qualquer cor por cima (preparar de novo não a perde).
    let projeto = ui
        .extension_ref::<TemasDoApp>()
        .and_then(|temas| temas.paleta_do_projeto.clone())
        .unwrap_or_else(|| ui.palette().clone());
    let temas = ui.extension::<TemasDoApp>();
    temas.claro = Some(claro);
    temas.escuro = escuro;
    temas.paleta_do_projeto = Some(projeto);
    aplicar_as_cores(ui);
    aplicar_o_escolhido(ui);
}

fn ler_o_cabecalho_do_escuro(ui: &Ui) -> Option<Theme> {
    let Some(bytes) = ui.services().resources.as_ref().and_then(|r| r.read(ARQUIVO_DO_ESCURO)) else {
        tracing::warn!(
            arquivo = ARQUIVO_DO_ESCURO,
            "o tema escuro não está no pacote: o app fica no claro"
        );
        return None;
    };
    let lido = String::from_utf8(bytes)
        .map_err(|erro| erro.to_string())
        .and_then(|texto| aylis::json::load_theme(&texto).map_err(|erro| erro.to_string()));
    match lido {
        Ok(tema) => Some(tema),
        Err(erro) => {
            tracing::warn!(%erro, arquivo = ARQUIVO_DO_ESCURO, "o tema escuro não se leu: o app fica no claro");
            None
        }
    }
}

/// O tema dos apps do Windows para o "Seguir o Windows" (o `main`: o do sistema; os testes: o
/// falso). Sem ele, o "Seguir o Windows" fica no claro. Aplica de novo o tema escolhido.
pub fn usar_o_tema_do_windows(ui: &mut Ui, windows: Option<Arc<dyn TemaDoWindows>>) {
    let temas = ui.extension::<TemasDoApp>();
    temas.escuta = None;
    temas.windows = windows;
    aplicar_o_escolhido(ui);
}

/// O tema escolhido agora (sem o núcleo, o padrão).
pub fn escolhido(ui: &Ui) -> PreferenciaTema {
    crate::telas::nucleo(ui).map_or_else(PreferenciaTema::default, |nucleo| nucleo.aparencia().tema())
}

/// A escolha da pessoa na aba: guarda (fora da thread da tela) e aplica em todas as janelas.
pub fn escolher(ui: &mut Ui, tema: PreferenciaTema) {
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        nucleo.aparencia().definir(tema);
    }
    tracing::info!(tema = tema.chave(), "o tema escolhido mudou");
    aplicar_o_escolhido(ui);
}

/// O tema pronto escolhido agora (8.22; sem o núcleo, o "Padrão").
pub fn tema_pronto_escolhido(ui: &Ui) -> &'static TemaPronto {
    crate::telas::nucleo(ui).map_or_else(|| TemaPronto::de(None), |nucleo| nucleo.aparencia().tema_pronto())
}

/// A escolha do tema pronto (8.22): guarda (fora da thread da tela) e põe as cores dele em todas
/// as janelas.
pub fn escolher_o_tema_pronto(ui: &mut Ui, tema: &'static TemaPronto) {
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        nucleo.aparencia().definir_tema_pronto(tema);
    }
    tracing::info!(tema_pronto = tema.id, "o tema pronto escolhido mudou");
    aplicar_as_cores(ui);
}

/// A paleta do projeto com as cores do tema pronto por cima, em todas as janelas de uma vez (o
/// `Ui` é um só): o tema em uso é recalculado agora, e o outro (claro ou escuro) recebe a paleta
/// quando entrar. A mesma paleta de agora não repinta.
pub fn aplicar_as_cores(ui: &mut Ui) {
    let Some(projeto) = ui
        .extension_ref::<TemasDoApp>()
        .and_then(|temas| temas.paleta_do_projeto.clone())
    else {
        return;
    };
    let pronto = tema_pronto_escolhido(ui);
    // As editadas à mão (9.12) vêm depois das do tema pronto: valem por cima delas.
    let minhas = cores_personalizadas(ui);
    let mut claro: Vec<(&str, &str)> = cores_do_tema(pronto, false);
    claro.extend(minhas.claro.iter().map(|(token, cor)| (token.as_str(), cor.as_str())));
    let mut escuro: Vec<(&str, &str)> = cores_do_tema(pronto, true);
    escuro.extend(minhas.escuro.iter().map(|(token, cor)| (token.as_str(), cor.as_str())));
    let paleta = paleta_com_as_cores(&projeto, claro, escuro);
    if *ui.palette() == paleta {
        return;
    }
    tracing::info!(tema_pronto = pronto.id, "as cores das janelas mudaram");
    ui.set_palette(paleta);
    super::super::cores::ligacao::repintar_se_aberto(ui);
    // A cor do selo do Aylis mudou, e ele o refaz (com o número): o da descrição vai por cima (DSK-15).
    crate::telas::principal::barra_de_tarefas::refazer_o_selo(ui);
}

/// As cores editadas à mão agora (9.12; sem o núcleo, nenhuma).
pub fn cores_personalizadas(ui: &Ui) -> CoresPersonalizadas {
    crate::telas::nucleo(ui)
        .map(|nucleo| nucleo.aparencia().cores_personalizadas())
        .unwrap_or_default()
}

/// O modo das cores que a pessoa edita: o do tema de agora.
pub fn modo_de_agora(ui: &Ui) -> ModoDasCores {
    ModoDasCores::de(ui.theme().dark)
}

/// A pessoa editou a cor do `token` no tema de agora (9.12): guarda (fora da thread da tela) e põe
/// em todas as janelas. `false`: recusada (o token não é editável ou a cor não é cheia) ou a mesma.
pub fn definir_cor(ui: &mut Ui, token: &str, cor: &str) -> bool {
    let modo = modo_de_agora(ui);
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return false;
    };
    if !nucleo.aparencia().definir_cor(modo, token, cor) {
        return false;
    }
    tracing::info!(token, modo = modo.chave(), "uma cor do app foi editada");
    aplicar_as_cores(ui);
    true
}

/// "Restaurar" (9.12): as cores dos `tokens` no tema de agora (`None`: todas) voltam às do tema
/// pronto, em todas as janelas. `false`: nenhuma estava editada.
pub fn restaurar_cores(ui: &mut Ui, tokens: Option<&[&str]>) -> bool {
    let modo = modo_de_agora(ui);
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return false;
    };
    if !nucleo.aparencia().restaurar_cores(modo, tokens) {
        return false;
    }
    tracing::info!(
        modo = modo.chave(),
        todas = tokens.is_none(),
        "cores do app restauradas"
    );
    aplicar_as_cores(ui);
    true
}

/// A aba Tema apareceu: o seletor com a escolha de agora (o valor fica no `Data` do form).
pub fn pintar_a_aba(ui: &mut Ui, c: FrmConfiguracoesComponents) -> PreferenciaTema {
    let tema = escolhido(ui);
    c.segTema.set_item_index(ui, indice_do_tema(tema));
    tema
}

/// A escuta do Windows está ligada (o "Seguir o Windows" escolhido e o Windows escutando).
pub fn escutando_o_windows(ui: &Ui) -> bool {
    ui.extension_ref::<TemasDoApp>()
        .is_some_and(|temas| temas.escuta.is_some())
}

fn aplicar_o_escolhido(ui: &mut Ui) {
    let tema = escolhido(ui);
    let windows_no_escuro = if tema == PreferenciaTema::Sistema {
        escutar_o_windows(ui)
    } else {
        ui.extension::<TemasDoApp>().escuta = None;
        None
    };
    aplicar(ui, tema.escuro(windows_no_escuro));
}

/// Liga a escuta, se ainda não está, e lê o Windows agora (`None`: sem o tema do Windows).
fn escutar_o_windows(ui: &mut Ui) -> Option<bool> {
    let poster = ui.poster();
    let temas = ui.extension::<TemasDoApp>();
    let windows = temas.windows.clone()?;
    if temas.escuta.is_none() {
        let fonte = Arc::downgrade(&windows);
        temas.escuta = windows.escutar(Box::new(move || {
            // Na thread da escuta: o Windows é lido aqui, e a tela recebe só o valor.
            let no_escuro = fonte.upgrade().and_then(|windows| windows.apps_no_escuro());
            poster.post(move |ui| o_windows_mudou(ui, no_escuro));
        }));
        if temas.escuta.is_none() {
            tracing::warn!("a troca do tema do Windows não é escutada: o app segue o tema de agora");
        }
    }
    windows.apps_no_escuro()
}

/// O aviso da escuta, já na tela: vale só se o "Seguir o Windows" continua escolhido (a pessoa
/// pode ter trocado antes de o aviso chegar).
fn o_windows_mudou(ui: &mut Ui, no_escuro: Option<bool>) {
    if escolhido(ui) != PreferenciaTema::Sistema || !escutando_o_windows(ui) {
        return;
    }
    tracing::info!(?no_escuro, "o tema do Windows mudou");
    aplicar(ui, PreferenciaTema::Sistema.escuro(no_escuro));
}

/// Troca o tema de todas as janelas, se ele muda.
fn aplicar(ui: &mut Ui, escuro: bool) {
    if ui.theme().dark == escuro {
        return;
    }
    let Some(temas) = ui.extension_ref::<TemasDoApp>() else {
        return;
    };
    let tema = if escuro {
        temas.escuro.clone()
    } else {
        temas.claro.clone()
    };
    let Some(tema) = tema else {
        tracing::warn!(escuro, "o tema pedido não está pronto: as janelas ficam como estão");
        return;
    };
    tracing::info!(escuro, "o tema das janelas mudou");
    ui.set_shared_theme(tema);
    // O quadro das cores mostra as do modo de agora.
    super::super::cores::ligacao::repintar_se_aberto(ui);
}

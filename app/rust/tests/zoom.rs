//! Teste da 8.21 (`TODO.md`, FC-820, DSK-27, DSK-33): o zoom da interface e os formatos fixos.
//!
//! - o app liga as teclas e a roda do zoom do Aylis (Ctrl+=, Ctrl+−, Ctrl+0, Ctrl+roda) e abre no
//!   normal;
//! - o zoom de 150% (o que a plataforma põe com cinco Ctrl+=) vai às preferências no tique do
//!   `tmrZoom` e volta na próxima abertura, sem mudar o tamanho da janela; o Ctrl+0 (100%) volta
//!   ao normal também no arquivo;
//! - o zoom fora dos limites do app (de 50% a 300%) volta ao limite;
//! - as datas e as horas têm o formato pt-BR fixo: nenhum código lê a localidade do sistema.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, Ui};
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::zoom;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_sessao::PreferenciasStore;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

fn preferencias(caminho: &Path) -> Arc<PreferenciasStore> {
    Arc::new(PreferenciasStore::abrir(caminho.to_path_buf()).expect("preferências"))
}

/// Um núcleo só com as preferências do teste (sem servidor: a janela fica no assistente, o que
/// não importa ao zoom).
fn nucleo(rt: &tokio::runtime::Runtime, caminho: &Path) -> Nucleo {
    Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(preferencias(caminho)),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo")
}

fn abrir_a_janela(ui: &mut Ui) -> ComponentId {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 760.0);
    }
    ui.process_posted();
    ui.update_layout();
    janela
}

fn tamanho(ui: &Ui, janela: ComponentId) -> (f32, f32) {
    let base = ui.control(janela).expect("a janela");
    (base.width(), base.height())
}

/// Espera o arquivo das preferências ter o `zoom` (a gravação é numa tarefa à parte).
fn esperar_no_arquivo(caminho: &Path, zoom: Option<u16>) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if caminho.exists() && preferencias(caminho).ler().zoom == zoom {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[test]
fn o_zoom_de_150_sobrevive_a_reabrir_e_a_janela_nao_muda_de_tamanho() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");

    let mut h = conversa::app_com(nucleo(&rt, &caminho)).expect("o app abre").headless();
    let ui = &mut h.ui;
    assert!(ui.zoom_keys(), "as teclas e a roda do zoom ligadas");
    assert!((ui.zoom() - 1.0).abs() < f32::EPSILON, "abre no normal");
    let janela = abrir_a_janela(ui);
    let antes = tamanho(ui, janela);
    let principal = FrmPrincipal::components(ui).expect("a janela principal");
    assert!(principal.tmrZoom.enabled(ui), "o tique do zoom ligado");

    // Cinco Ctrl+= na plataforma (de 10 em 10%): 150%.
    for _ in 0..5 {
        let atual = ui.zoom();
        ui.set_zoom(atual + 0.1);
    }
    zoom::conferir(ui);
    ui.process_posted();
    ui.update_layout();
    assert_eq!(tamanho(ui, janela), antes, "o app não mexe no tamanho da janela");
    assert!(esperar_no_arquivo(&caminho, Some(150)), "o 150% chega ao arquivo");
    drop(h);

    // A próxima abertura: outro núcleo, o mesmo arquivo; o zoom vem antes da primeira janela.
    let mut h = conversa::app_com(nucleo(&rt, &caminho))
        .expect("o app abre de novo")
        .headless();
    let ui = &mut h.ui;
    assert!((ui.zoom() - 1.5).abs() < 0.001, "o 150% volta: {}", ui.zoom());
    let janela = abrir_a_janela(ui);
    assert_eq!(tamanho(ui, janela), antes, "a janela com o mesmo tamanho");

    // O Ctrl+0 volta ao normal, e o arquivo também ("nunca mudou").
    ui.set_zoom(1.0);
    zoom::conferir(ui);
    assert!(esperar_no_arquivo(&caminho, None), "o normal sai do arquivo");
}

#[test]
fn o_zoom_fora_dos_limites_do_app_volta_ao_limite() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let mut h = conversa::app_com(nucleo(&rt, &caminho)).expect("o app abre").headless();
    let ui = &mut h.ui;
    abrir_a_janela(ui);

    ui.set_zoom(4.0);
    zoom::conferir(ui);
    assert!((ui.zoom() - 3.0).abs() < 0.001, "o máximo é 300%: {}", ui.zoom());
    assert!(esperar_no_arquivo(&caminho, Some(300)));

    ui.set_zoom(0.3);
    zoom::conferir(ui);
    assert!((ui.zoom() - 0.5).abs() < 0.001, "o mínimo é 50%: {}", ui.zoom());
    assert!(esperar_no_arquivo(&caminho, Some(50)));
}

#[test]
fn sem_o_nucleo_o_app_abre_no_normal_com_as_teclas_do_zoom() {
    let h = conversa::app().expect("o app abre").headless();
    assert!(h.ui.zoom_keys());
    assert!((h.ui.zoom() - 1.0).abs() < f32::EPSILON);
}

/// Os arquivos `.rs` de uma pasta, com as subpastas.
fn fontes(pasta: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            fontes(&caminho, saida);
        } else if caminho.extension().is_some_and(|e| e == "rs") {
            saida.push(caminho);
        }
    }
}

/// DSK-33 (3.8): as datas e as horas saem dos formatos fixos do `conversa-modelo`, nunca da
/// localidade do Windows. Nenhum fonte do app nem dos crates lê a localidade (o `Ui::locale` do
/// Aylis, as funções de data do Windows) nem formata com ela.
#[test]
fn as_datas_tem_o_formato_pt_br_fixo_e_ninguem_le_a_localidade_do_sistema() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut arquivos = Vec::new();
    fontes(&raiz.join("app/rust/src"), &mut arquivos);
    fontes(&raiz.join("crates"), &mut arquivos);
    assert!(arquivos.len() > 50, "os fontes foram achados ({})", arquivos.len());
    let proibidos = [
        ".locale()",
        "LocaleInfo",
        "GetDateFormat",
        "GetTimeFormat",
        "GetLocaleInfo",
        "GetUserDefaultLocaleName",
        "sys_locale",
    ];
    let mut achados = Vec::new();
    for arquivo in &arquivos {
        let texto = std::fs::read_to_string(arquivo).expect("o fonte");
        for proibido in proibidos {
            if texto.contains(proibido) {
                achados.push(format!("{}: {proibido}", arquivo.display()));
            }
        }
    }
    assert!(achados.is_empty(), "a localidade do sistema nos formatos: {achados:?}");

    // E o formato é o do pt-BR, qualquer que seja o idioma do Windows.
    let dia = time::macros::date!(2026 - 10 - 05);
    assert_eq!(conversa_modelo::chat::formatar_dia(dia), "seg., 05/10/2026");
    let momento = time::macros::datetime!(2026-10-05 15:07 UTC);
    assert_eq!(
        conversa_modelo::chat::hora_no_fuso(momento, time::UtcOffset::UTC),
        "15:07"
    );
}

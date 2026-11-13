//! Teste da 2.19 (`TODO.md`, FC-227, DSK-04): o que o núcleo guarda da bandeja nas preferências.
//!
//! - o X esconde na bandeja até a pessoa desligar (sem as preferências, também), e a troca vale
//!   na hora;
//! - o aviso da primeira vez sai uma vez só: a marca vai ao arquivo, fora da thread de quem
//!   pergunta, e o núcleo da próxima abertura não avisa de novo; sem as preferências, uma vez por
//!   abertura; a marca que não grava volta a avisar na próxima abertura.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_sessao::PreferenciasStore;

fn nucleo(preferencias: Option<Arc<PreferenciasStore>>) -> Nucleo {
    Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias,
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo")
}

fn abrir(caminho: &Path) -> Arc<PreferenciasStore> {
    Arc::new(PreferenciasStore::abrir(caminho.to_path_buf()).expect("preferências"))
}

/// Espera a marca chegar ao arquivo (a gravação é numa tarefa à parte).
async fn esperar_a_marca_no_arquivo(caminho: &Path) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if abrir(caminho).ler().aviso_da_bandeja_visto {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_aviso_da_bandeja_sai_uma_vez_e_fica_guardado() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert!(primeiro.fechar_para_a_bandeja(), "ligado até a pessoa desligar");
    assert!(primeiro.primeira_vez_na_bandeja(), "a primeira vez avisa");
    assert!(
        !primeiro.primeira_vez_na_bandeja(),
        "o segundo X não avisa, nem antes de a marca chegar ao disco"
    );
    assert!(
        esperar_a_marca_no_arquivo(&caminho).await,
        "a marca não chegou ao arquivo"
    );
    assert!(!primeiro.primeira_vez_na_bandeja());
    drop(primeiro);

    // A próxima abertura do app: outro núcleo, o mesmo arquivo.
    let segundo = nucleo(Some(abrir(&caminho)));
    assert!(!segundo.primeira_vez_na_bandeja(), "já visto, não avisa de novo");
    assert!(segundo.fechar_para_a_bandeja());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_fechar_para_a_bandeja_segue_a_preferencia_na_hora() {
    let pasta = tempfile::tempdir().expect("pasta");
    let preferencias = abrir(&pasta.path().join("preferencias.json"));
    preferencias
        .alterar(|p| p.fechar_para_a_bandeja = false)
        .expect("grava");
    let nucleo = nucleo(Some(Arc::clone(&preferencias)));
    assert!(!nucleo.fechar_para_a_bandeja(), "desligado, o X fecha o app");
    preferencias.alterar(|p| p.fechar_para_a_bandeja = true).expect("grava");
    assert!(
        nucleo.fechar_para_a_bandeja(),
        "a troca nas Configurações vale sem reabrir"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_as_preferencias_o_x_esconde_e_avisa_uma_vez_por_abertura() {
    let primeiro = nucleo(None);
    assert!(primeiro.fechar_para_a_bandeja());
    assert!(primeiro.primeira_vez_na_bandeja());
    assert!(!primeiro.primeira_vez_na_bandeja());
    drop(primeiro);
    let segundo = nucleo(None);
    assert!(
        segundo.primeira_vez_na_bandeja(),
        "sem onde guardar, a próxima abertura avisa de novo"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_marca_que_nao_grava_volta_a_avisar_na_proxima_abertura() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let preferencias = abrir(&caminho);
    // O caminho das preferências vira uma pasta: a gravação falha.
    std::fs::create_dir(&caminho).expect("pasta no lugar do arquivo");
    let primeiro = nucleo(Some(Arc::clone(&preferencias)));
    assert!(primeiro.primeira_vez_na_bandeja());
    assert!(!primeiro.primeira_vez_na_bandeja(), "nesta abertura, uma vez só");
    // A tentativa de gravar roda à parte; falhando, nada muda na memória.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!preferencias.ler().aviso_da_bandeja_visto);
    drop(primeiro);
    let segundo = nucleo(Some(preferencias));
    assert!(segundo.primeira_vez_na_bandeja());
}

//! Teste da 8.21 (`TODO.md`, FC-820, DSK-27): o que o núcleo guarda do zoom da interface.
//!
//! - o normal (100%) até mudar; o novo vale na hora, vai ao arquivo fora da thread de quem muda e
//!   volta no núcleo da próxima abertura;
//! - mudanças seguidas deixam no arquivo a última; o mesmo de agora não grava; o normal fica no
//!   arquivo como "nunca mudou";
//! - o valor fora dos limites (um arquivo mexido à mão) volta ao limite, e o zoom não mexe nas
//!   outras chaves;
//! - sem as preferências, o zoom vale até fechar.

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

/// Espera o arquivo ter o `zoom` (a gravação é numa tarefa à parte).
async fn esperar_no_arquivo(caminho: &Path, zoom: Option<u16>) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if caminho.exists() && abrir(caminho).ler().zoom == zoom {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_zoom_vale_na_hora_e_volta_na_proxima_abertura() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert_eq!(primeiro.zoom().percentual(), 100, "o normal até mudar");

    // O normal de novo não grava nada.
    primeiro.zoom().definir(100);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!caminho.exists(), "nada mudou, nada foi gravado");

    primeiro.zoom().definir(150);
    assert_eq!(primeiro.zoom().percentual(), 150, "vale na hora");
    assert!(
        esperar_no_arquivo(&caminho, Some(150)).await,
        "o 150% chegou ao arquivo"
    );
    drop(primeiro);

    // A próxima abertura: outro núcleo, o mesmo arquivo.
    let segundo = nucleo(Some(abrir(&caminho)));
    assert_eq!(segundo.zoom().percentual(), 150);

    // Três mudanças seguidas, sem esperar a gravação: o arquivo fica com a última.
    segundo.zoom().definir(160);
    segundo.zoom().definir(170);
    segundo.zoom().definir(120);
    assert!(esperar_no_arquivo(&caminho, Some(120)).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(abrir(&caminho).ler().zoom, Some(120), "a última ganha");

    // O normal sai do arquivo ("nunca mudou").
    segundo.zoom().definir(100);
    assert!(esperar_no_arquivo(&caminho, None).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_zoom_fora_dos_limites_volta_ao_limite_e_nao_mexe_nas_outras_chaves() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    std::fs::write(&caminho, r#"{"menu_oculto":true,"tema":"escuro","zoom":900}"#).expect("o arquivo de antes");
    let nucleo = nucleo(Some(abrir(&caminho)));
    assert_eq!(nucleo.zoom().percentual(), 300, "o 900% mexido à mão é o máximo");

    nucleo.zoom().definir(10);
    assert_eq!(nucleo.zoom().percentual(), 50, "o mínimo é 50%");
    assert!(esperar_no_arquivo(&caminho, Some(50)).await);
    let guardadas = abrir(&caminho).ler();
    assert!(guardadas.menu_oculto, "a barra oculta ficou");
    assert_eq!(guardadas.tema.as_deref(), Some("escuro"), "o tema ficou");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_as_preferencias_o_zoom_vale_ate_fechar() {
    let nucleo = nucleo(None);
    nucleo.zoom().definir(130);
    assert_eq!(nucleo.zoom().percentual(), 130);
}

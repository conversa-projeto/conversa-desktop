//! Teste da 2.30 (`TODO.md`, FC-229, GER-10): o que o núcleo guarda da barra de navegação oculta.
//!
//! - à mostra até a pessoa ocultar; a escolha vale na hora, vai ao arquivo fora da thread de quem
//!   muda e volta no núcleo da próxima abertura;
//! - cliques seguidos deixam no arquivo o último; repetir o que já vale não grava;
//! - sem as preferências, ou com a gravação que falha, a escolha vale até fechar.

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

/// Espera o arquivo ter a barra `oculta` (a gravação é numa tarefa à parte).
async fn esperar_no_arquivo(caminho: &Path, oculta: bool) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if abrir(caminho).ler().menu_oculto == oculta {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_barra_oculta_vale_na_hora_e_volta_na_proxima_abertura() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert!(!primeiro.menu_oculto(), "à mostra até a pessoa ocultar");

    // Mostrar a que já está à mostra não grava nada.
    primeiro.definir_menu_oculto(false);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!caminho.exists(), "nada mudou, nada foi gravado");

    primeiro.definir_menu_oculto(true);
    assert!(primeiro.menu_oculto(), "vale na hora");
    assert!(
        esperar_no_arquivo(&caminho, true).await,
        "a escolha não chegou ao arquivo"
    );
    drop(primeiro);

    // A próxima abertura do app: outro núcleo, o mesmo arquivo.
    let segundo = nucleo(Some(abrir(&caminho)));
    assert!(segundo.menu_oculto(), "a próxima abertura começa com a barra oculta");

    // Três cliques seguidos, sem esperar a gravação: o arquivo fica com o último.
    segundo.definir_menu_oculto(false);
    segundo.definir_menu_oculto(true);
    segundo.definir_menu_oculto(false);
    assert!(!segundo.menu_oculto());
    assert!(esperar_no_arquivo(&caminho, false).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!abrir(&caminho).ler().menu_oculto, "o último clique ganha");
    drop(segundo);
    assert!(!nucleo(Some(abrir(&caminho))).menu_oculto());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_onde_guardar_a_barra_oculta_vale_ate_fechar() {
    let sem_preferencias = nucleo(None);
    assert!(!sem_preferencias.menu_oculto());
    sem_preferencias.definir_menu_oculto(true);
    assert!(sem_preferencias.menu_oculto(), "vale nesta abertura");
    drop(sem_preferencias);
    assert!(!nucleo(None).menu_oculto(), "a próxima abertura volta à mostra");

    // O caminho das preferências vira uma pasta: a gravação falha.
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let preferencias = abrir(&caminho);
    std::fs::create_dir(&caminho).expect("pasta no lugar do arquivo");
    let primeiro = nucleo(Some(Arc::clone(&preferencias)));
    primeiro.definir_menu_oculto(true);
    assert!(primeiro.menu_oculto(), "vale nesta abertura mesmo sem gravar");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!preferencias.ler().menu_oculto, "a gravação que falha não muda nada");
    drop(primeiro);
    assert!(!nucleo(Some(preferencias)).menu_oculto());
}

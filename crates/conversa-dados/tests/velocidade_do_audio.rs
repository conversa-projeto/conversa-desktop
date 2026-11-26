//! Teste da 9.8 (`TODO.md`, FC-422, ANX-18; W `useAudioPlayer.ts`, o `conversa.velocidadeAudio`):
//! o que o núcleo guarda da velocidade dos áudios.
//!
//! - 1x até a pessoa trocar; a escolha vale na hora, vai ao arquivo fora da thread de quem muda e
//!   volta no núcleo da próxima abertura (a velocidade sobrevive a reabrir);
//! - cliques seguidos deixam no arquivo o último; repetir a de agora não grava;
//! - a que não é do botão (no arquivo ou pedida) vira 1x, e a chave não mexe nas outras;
//! - sem as preferências, a escolha vale até fechar.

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

/// Espera o arquivo ter a `velocidade` (a gravação é numa tarefa à parte).
async fn esperar_no_arquivo(caminho: &Path, velocidade: f64) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if abrir(caminho).ler().velocidade_do_audio == Some(velocidade) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_velocidade_vale_na_hora_e_sobrevive_a_reabrir() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert_eq!(primeiro.velocidade_do_audio(), 1.0, "1x até a pessoa trocar");

    // A de agora não grava nada.
    primeiro.definir_velocidade_do_audio(1.0);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!caminho.exists(), "nada mudou, nada foi gravado");

    primeiro.definir_velocidade_do_audio(1.5);
    assert_eq!(primeiro.velocidade_do_audio(), 1.5, "vale na hora");
    assert!(
        esperar_no_arquivo(&caminho, 1.5).await,
        "a escolha não chegou ao arquivo"
    );
    assert!(!primeiro.midia_so_ao_clicar(), "a outra escolha não muda");
    drop(primeiro);

    // A próxima abertura do app: outro núcleo, o mesmo arquivo.
    let segundo = nucleo(Some(abrir(&caminho)));
    assert_eq!(segundo.velocidade_do_audio(), 1.5, "a próxima abertura começa em 1,5x");

    // Três cliques seguidos, sem esperar a gravação: o arquivo fica com o último.
    segundo.definir_velocidade_do_audio(2.0);
    segundo.definir_velocidade_do_audio(3.0);
    segundo.definir_velocidade_do_audio(1.0);
    assert_eq!(segundo.velocidade_do_audio(), 1.0);
    assert!(esperar_no_arquivo(&caminho, 1.0).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        abrir(&caminho).ler().velocidade_do_audio,
        Some(1.0),
        "o último clique ganha"
    );
    drop(segundo);
    assert_eq!(nucleo(Some(abrir(&caminho))).velocidade_do_audio(), 1.0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_velocidade_estranha_vira_1x_e_sem_preferencias_vale_ate_fechar() {
    // Um arquivo com uma velocidade que o botão não tem: 1x, e as outras chaves ficam.
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    std::fs::write(&caminho, r#"{"menu_oculto":true,"velocidade_do_audio":1.25}"#).expect("o arquivo");
    let estranho = nucleo(Some(abrir(&caminho)));
    assert_eq!(estranho.velocidade_do_audio(), 1.0);
    assert!(estranho.menu_oculto());
    // A pedida fora do botão também vira 1x.
    estranho.definir_velocidade_do_audio(2.0);
    estranho.definir_velocidade_do_audio(0.25);
    assert_eq!(estranho.velocidade_do_audio(), 1.0);
    assert!(esperar_no_arquivo(&caminho, 1.0).await);
    assert!(abrir(&caminho).ler().menu_oculto, "a chave não mexe nas outras");
    drop(estranho);

    let sem_preferencias = nucleo(None);
    assert_eq!(sem_preferencias.velocidade_do_audio(), 1.0);
    sem_preferencias.definir_velocidade_do_audio(3.0);
    assert_eq!(sem_preferencias.velocidade_do_audio(), 3.0, "vale nesta abertura");
    drop(sem_preferencias);
    assert_eq!(nucleo(None).velocidade_do_audio(), 1.0, "a próxima abertura volta a 1x");
}

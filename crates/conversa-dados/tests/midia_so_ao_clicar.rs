//! Teste da 4.22 (`TODO.md`, FC-414, MSG-18; K `core/data` `rede/EconomiaDados.kt`): o que o núcleo
//! guarda da mídia só ao clicar.
//!
//! - desligada até a pessoa ligar; a escolha vale na hora, vai ao arquivo fora da thread de quem
//!   muda e volta no núcleo da próxima abertura;
//! - cliques seguidos deixam no arquivo o último; repetir o que já vale não grava;
//! - o arquivo de antes, sem a chave, começa desligado, e a chave não mexe nas outras;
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

/// Espera o arquivo ter a mídia só ao clicar `ligada` (a gravação é numa tarefa à parte).
async fn esperar_no_arquivo(caminho: &Path, ligada: bool) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if abrir(caminho).ler().midia_so_ao_clicar == ligada {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_midia_so_ao_clicar_vale_na_hora_e_volta_na_proxima_abertura() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert!(!primeiro.midia_so_ao_clicar(), "desligada até a pessoa ligar");

    // Desligar a que já está desligada não grava nada.
    primeiro.definir_midia_so_ao_clicar(false);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!caminho.exists(), "nada mudou, nada foi gravado");

    primeiro.definir_midia_so_ao_clicar(true);
    assert!(primeiro.midia_so_ao_clicar(), "vale na hora");
    assert!(
        esperar_no_arquivo(&caminho, true).await,
        "a escolha não chegou ao arquivo"
    );
    assert!(!primeiro.menu_oculto(), "a outra escolha não muda");
    drop(primeiro);

    // A próxima abertura do app: outro núcleo, o mesmo arquivo.
    let segundo = nucleo(Some(abrir(&caminho)));
    assert!(segundo.midia_so_ao_clicar(), "a próxima abertura começa ligada");

    // Três cliques seguidos, sem esperar a gravação: o arquivo fica com o último.
    segundo.definir_midia_so_ao_clicar(false);
    segundo.definir_midia_so_ao_clicar(true);
    segundo.definir_midia_so_ao_clicar(false);
    assert!(!segundo.midia_so_ao_clicar());
    assert!(esperar_no_arquivo(&caminho, false).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!abrir(&caminho).ler().midia_so_ao_clicar, "o último clique ganha");
    drop(segundo);
    assert!(!nucleo(Some(abrir(&caminho))).midia_so_ao_clicar());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_arquivo_de_antes_comeca_desligado_e_sem_preferencias_vale_ate_fechar() {
    // O arquivo de uma versão de antes da 4.22, sem a chave: desligada, e as outras ficam.
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    std::fs::write(&caminho, r#"{"menu_oculto":true,"tema":"escuro"}"#).expect("o arquivo de antes");
    let antigo = nucleo(Some(abrir(&caminho)));
    assert!(!antigo.midia_so_ao_clicar());
    assert!(antigo.menu_oculto());
    antigo.definir_midia_so_ao_clicar(true);
    assert!(esperar_no_arquivo(&caminho, true).await);
    let gravado = abrir(&caminho).ler();
    assert!(gravado.menu_oculto && gravado.tema.as_deref() == Some("escuro"));
    drop(antigo);

    let sem_preferencias = nucleo(None);
    assert!(!sem_preferencias.midia_so_ao_clicar());
    sem_preferencias.definir_midia_so_ao_clicar(true);
    assert!(sem_preferencias.midia_so_ao_clicar(), "vale nesta abertura");
    drop(sem_preferencias);
    assert!(!nucleo(None).midia_so_ao_clicar(), "a próxima abertura volta desligada");
}

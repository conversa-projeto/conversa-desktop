//! Teste da 8.13 (`TODO.md`, FC-805, CFG-02; ≈ K `PreferenciasRepositorio.kt`, o `tema`): o que o
//! núcleo guarda do tema.
//!
//! - o claro até a pessoa escolher; a escolha vale na hora, vai ao arquivo fora da thread de quem
//!   muda, com a chave do Kotlin, e volta no núcleo da próxima abertura;
//! - cliques seguidos deixam no arquivo o último; repetir o que já vale não grava;
//! - a chave desconhecida (de outra versão) é o claro, e a escolha não mexe nas outras chaves;
//! - sem as preferências, a escolha vale até fechar.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::aparencia::PreferenciaTema;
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

/// Espera o arquivo ter o tema com a `chave` (a gravação é numa tarefa à parte).
async fn esperar_no_arquivo(caminho: &Path, chave: &str) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if abrir(caminho).ler().tema.as_deref() == Some(chave) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_tema_vale_na_hora_e_volta_na_proxima_abertura() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert_eq!(
        primeiro.aparencia().tema(),
        PreferenciaTema::Claro,
        "o claro até escolher"
    );

    // O claro de novo não grava nada.
    primeiro.aparencia().definir(PreferenciaTema::Claro);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!caminho.exists(), "nada mudou, nada foi gravado");

    primeiro.aparencia().definir(PreferenciaTema::Escuro);
    assert_eq!(primeiro.aparencia().tema(), PreferenciaTema::Escuro, "vale na hora");
    assert!(
        esperar_no_arquivo(&caminho, "escuro").await,
        "a escolha não chegou ao arquivo"
    );
    drop(primeiro);

    // A próxima abertura: outro núcleo, o mesmo arquivo.
    let segundo = nucleo(Some(abrir(&caminho)));
    assert_eq!(segundo.aparencia().tema(), PreferenciaTema::Escuro);

    // Três cliques seguidos, sem esperar a gravação: o arquivo fica com o último.
    segundo.aparencia().definir(PreferenciaTema::Claro);
    segundo.aparencia().definir(PreferenciaTema::Escuro);
    segundo.aparencia().definir(PreferenciaTema::Sistema);
    assert!(esperar_no_arquivo(&caminho, "sistema").await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        abrir(&caminho).ler().tema.as_deref(),
        Some("sistema"),
        "o último clique ganha"
    );
    drop(segundo);
    assert_eq!(
        nucleo(Some(abrir(&caminho))).aparencia().tema(),
        PreferenciaTema::Sistema
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_chave_desconhecida_e_o_claro_e_sem_preferencias_vale_ate_fechar() {
    // Uma chave de outra versão: o claro, e as outras chaves ficam.
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    std::fs::write(&caminho, r#"{"menu_oculto":true,"tema":"alto-contraste"}"#).expect("o arquivo de antes");
    let antigo = nucleo(Some(abrir(&caminho)));
    assert_eq!(antigo.aparencia().tema(), PreferenciaTema::Claro);
    antigo.aparencia().definir(PreferenciaTema::Escuro);
    assert!(esperar_no_arquivo(&caminho, "escuro").await);
    assert!(abrir(&caminho).ler().menu_oculto, "a outra chave fica");
    drop(antigo);

    let sem_preferencias = nucleo(None);
    assert_eq!(sem_preferencias.aparencia().tema(), PreferenciaTema::Claro);
    sem_preferencias.aparencia().definir(PreferenciaTema::Escuro);
    assert_eq!(
        sem_preferencias.aparencia().tema(),
        PreferenciaTema::Escuro,
        "vale nesta abertura"
    );
    drop(sem_preferencias);
    assert_eq!(
        nucleo(None).aparencia().tema(),
        PreferenciaTema::Claro,
        "a próxima abertura volta ao claro"
    );
}

/// O tema pronto das cores (8.22), como o tema: vale na hora, vai ao arquivo com a chave do web e
/// volta na próxima abertura; a chave desconhecida é o "Padrão".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_tema_pronto_vale_na_hora_e_volta_na_proxima_abertura() {
    use conversa_modelo::temas_prontos::{TEMA_PADRAO, TemaPronto};

    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    std::fs::write(&caminho, r#"{"tema_pronto":"dracula"}"#).expect("o arquivo de antes");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert_eq!(
        primeiro.aparencia().tema_pronto().id,
        TEMA_PADRAO,
        "a desconhecida é o padrão"
    );

    primeiro
        .aparencia()
        .definir_tema_pronto(TemaPronto::de(Some("whatsapp")));
    assert_eq!(primeiro.aparencia().tema_pronto().id, "whatsapp", "vale na hora");
    let inicio = Instant::now();
    while abrir(&caminho).ler().tema_pronto.as_deref() != Some("whatsapp") {
        assert!(
            inicio.elapsed() < Duration::from_secs(10),
            "a escolha não chegou ao arquivo"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        primeiro.aparencia().tema(),
        PreferenciaTema::Claro,
        "o claro/escuro não muda"
    );
    drop(primeiro);

    let segundo = nucleo(Some(abrir(&caminho)));
    assert_eq!(segundo.aparencia().tema_pronto().id, "whatsapp");
}

//! Teste da 8.20 (`TODO.md`, FC-818, CFG-03, DSK-30): o que o núcleo guarda dos periféricos
//! escolhidos (o microfone, a saída e a câmera).
//!
//! - o padrão de cada tipo até escolher; a escolha vale na hora, vai ao arquivo fora da thread de
//!   quem escolhe e volta no núcleo da próxima abertura;
//! - a saída escolhida é a mesma dos sons (o `saida_dos_sons`, 5.2): os sons a leem;
//! - escolhas seguidas deixam no arquivo a última; a mesma escolha não grava; o "Padrão do
//!   Windows" fica como "nunca escolheu"; as outras chaves ficam;
//! - sem as preferências, a escolha vale até fechar.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::perifericos::{PerifericosEscolhidos, TipoDePeriferico};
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

/// Espera o arquivo ter os `escolhidos` (a gravação é numa tarefa à parte).
async fn esperar_no_arquivo(caminho: &Path, escolhidos: &PerifericosEscolhidos) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if caminho.exists() && abrir(caminho).ler().perifericos() == *escolhidos {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_escolha_vale_na_hora_e_volta_na_proxima_abertura() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    std::fs::write(&caminho, r#"{"tema":"escuro","sons_mudos":true}"#).expect("o arquivo de antes");
    let primeiro = nucleo(Some(abrir(&caminho)));
    assert_eq!(primeiro.perifericos().escolhidos(), PerifericosEscolhidos::default());

    // O padrão de novo não grava nada.
    primeiro.perifericos().escolher(TipoDePeriferico::Microfone, None);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        std::fs::read_to_string(&caminho).expect("o arquivo"),
        r#"{"tema":"escuro","sons_mudos":true}"#,
        "nada mudou, nada foi gravado"
    );

    let p = primeiro.perifericos();
    p.escolher(TipoDePeriferico::Microfone, Some("Fone USB".into()));
    p.escolher(TipoDePeriferico::Saida, Some("Alto-falantes".into()));
    p.escolher(TipoDePeriferico::Camera, Some(r"\\?\usb#cam2".into()));
    let esperado = PerifericosEscolhidos {
        microfone: Some("Fone USB".into()),
        saida: Some("Alto-falantes".into()),
        camera: Some(r"\\?\usb#cam2".into()),
    };
    assert_eq!(p.escolhidos(), esperado, "vale na hora");
    assert!(
        esperar_no_arquivo(&caminho, &esperado).await,
        "a escolha chegou ao arquivo"
    );
    let guardadas = abrir(&caminho).ler();
    assert_eq!(
        guardadas.saida_dos_sons.as_deref(),
        Some("Alto-falantes"),
        "a saída dos sons"
    );
    assert!(
        guardadas.sons_mudos && guardadas.tema.as_deref() == Some("escuro"),
        "as outras ficaram"
    );
    drop(primeiro);

    // A próxima abertura: outro núcleo, o mesmo arquivo.
    let segundo = nucleo(Some(abrir(&caminho)));
    assert_eq!(segundo.perifericos().escolhidos(), esperado);

    // Escolhas seguidas, sem esperar a gravação: o arquivo fica com a última; o padrão é `null`.
    segundo
        .perifericos()
        .escolher(TipoDePeriferico::Microfone, Some("Microfone".into()));
    segundo.perifericos().escolher(TipoDePeriferico::Microfone, None);
    let depois = PerifericosEscolhidos {
        microfone: None,
        ..esperado
    };
    assert!(esperar_no_arquivo(&caminho, &depois).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(abrir(&caminho).ler().microfone_escolhido, None, "a última ganha");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_as_preferencias_a_escolha_vale_ate_fechar() {
    let nucleo = nucleo(None);
    nucleo
        .perifericos()
        .escolher(TipoDePeriferico::Camera, Some("cam".into()));
    assert_eq!(nucleo.perifericos().escolhidos().camera.as_deref(), Some("cam"));
}

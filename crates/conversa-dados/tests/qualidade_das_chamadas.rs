//! Teste da 8.14 (`TODO.md`, FC-807, CFG-06; ≈ K `PreferenciasRepositorio.kt`, o `chamada`): o que
//! o núcleo guarda da qualidade das chamadas.
//!
//! - o padrão do web no computador até a pessoa escolher; a escolha vale na hora (e chega a quem
//!   assina), vai ao arquivo fora da thread de quem muda, no texto do Kotlin, e volta no núcleo da
//!   próxima abertura;
//! - repetir o que já vale não grava nem avisa; o "Restaurar padrão" volta ao padrão;
//! - o texto de outra versão fica no padrão no que não se reconhece, e a escolha não mexe nas outras
//!   chaves; sem as preferências, vale até fechar.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::config_chamada::{BandaVideo, ConfigChamada, QualidadeAudio};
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

/// Espera o arquivo ter o `texto` (a gravação é numa tarefa à parte).
async fn esperar_no_arquivo(caminho: &Path, texto: &str) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) {
        if abrir(caminho).ler().config_chamada.as_deref() == Some(texto) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_qualidade_vale_na_hora_avisa_quem_assina_e_volta_na_proxima_abertura() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let n = nucleo(Some(abrir(&caminho)));
    let qualidade = n.qualidade_das_chamadas();
    assert_eq!(qualidade.atual(), ConfigChamada::PADRAO);
    let mut assinante = qualidade.assinar();
    assinante.borrow_and_update();

    let musica = ConfigChamada {
        qualidade_audio: QualidadeAudio::Musica,
        banda: BandaVideo::Economica,
        ..ConfigChamada::PADRAO
    };
    assert!(qualidade.definir(musica));
    assert_eq!(qualidade.atual(), musica, "na hora");
    assert!(assinante.has_changed().expect("o canal"), "quem assina fica sabendo");
    assert_eq!(*assinante.borrow_and_update(), musica);
    assert!(esperar_no_arquivo(&caminho, &musica.para_texto()).await);
    assert!(!qualidade.definir(musica), "a mesma não grava");
    assert!(!assinante.has_changed().expect("o canal"), "nem avisa");
    drop(n);

    let de_novo = nucleo(Some(abrir(&caminho)));
    assert_eq!(
        de_novo.qualidade_das_chamadas().atual(),
        musica,
        "volta na próxima abertura"
    );
    assert!(de_novo.qualidade_das_chamadas().restaurar_padrao());
    assert_eq!(de_novo.qualidade_das_chamadas().atual(), ConfigChamada::PADRAO);
    assert!(esperar_no_arquivo(&caminho, &ConfigChamada::PADRAO.para_texto()).await);
    assert!(!de_novo.qualidade_das_chamadas().restaurar_padrao(), "já no padrão");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_texto_de_outra_versao_fica_no_padrao_e_sem_preferencias_vale_ate_fechar() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let preferencias = abrir(&caminho);
    preferencias
        .alterar(|p| {
            p.config_chamada = Some("audio=alta;fps=60;nova=1".into());
            p.tema = Some("escuro".into());
        })
        .expect("grava");
    let n = nucleo(Some(abrir(&caminho)));
    assert_eq!(
        n.qualidade_das_chamadas().atual(),
        ConfigChamada {
            qualidade_audio: QualidadeAudio::Alta,
            ..ConfigChamada::PADRAO
        },
        "o que não se reconhece (60 quadros) fica no padrão"
    );
    assert!(n.qualidade_das_chamadas().definir(ConfigChamada {
        quadros: 30,
        ..ConfigChamada::PADRAO
    }));
    assert!(
        esperar_no_arquivo(
            &caminho,
            &ConfigChamada {
                quadros: 30,
                ..ConfigChamada::PADRAO
            }
            .para_texto()
        )
        .await
    );
    assert_eq!(abrir(&caminho).ler().tema.as_deref(), Some("escuro"), "o resto fica");

    let sem = nucleo(None);
    assert!(sem.qualidade_das_chamadas().definir(ConfigChamada {
        cancelamento_eco: false,
        ..ConfigChamada::PADRAO
    }));
    assert!(
        !sem.qualidade_das_chamadas().atual().cancelamento_eco,
        "vale até fechar"
    );
}

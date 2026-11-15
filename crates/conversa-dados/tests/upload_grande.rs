//! Teste da 4.2 (`TODO.md`, FC-400): um arquivo de 200 MB sobe sem estourar a memória, e o mesmo
//! arquivo de novo não sobe. O arquivo fica numa pasta temporária (apagada no fim); o servidor
//! falso (`AnexosFalsos`) confere os bytes pelo resumo, sem guardá-los
//! (`descartar_corpos_acima`), porque ele roda neste mesmo processo e a memória medida é a do
//! processo inteiro: um alocador que conta os bytes vivos e o pico.
//!
//! O teste fica sozinho neste binário (o alocador é global, e outro teste em paralelo mexeria no
//! pico).

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use conversa_dados::{AnexoLocal, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{AnexosFalsos, ResumoFnv, ServidorHttpFalso, sincronizacao_vazia};

/// Conta os bytes alocados agora e o maior valor desde o último [`zerar_o_pico`].
struct Contador;

static VIVOS: AtomicUsize = AtomicUsize::new(0);
static PICO: AtomicUsize = AtomicUsize::new(0);

// SAFETY: repassa ao alocador do sistema, só contando.
unsafe impl GlobalAlloc for Contador {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: o mesmo contrato do `GlobalAlloc::alloc`.
        let ponteiro = unsafe { System.alloc(layout) };
        if !ponteiro.is_null() {
            let agora = VIVOS.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            PICO.fetch_max(agora, Ordering::Relaxed);
        }
        ponteiro
    }

    unsafe fn dealloc(&self, ponteiro: *mut u8, layout: Layout) {
        // SAFETY: o mesmo contrato do `GlobalAlloc::dealloc`.
        unsafe { System.dealloc(ponteiro, layout) };
        VIVOS.fetch_sub(layout.size(), Ordering::Relaxed);
    }

    unsafe fn realloc(&self, ponteiro: *mut u8, layout: Layout, novo: usize) -> *mut u8 {
        // SAFETY: o mesmo contrato do `GlobalAlloc::realloc`.
        let outro = unsafe { System.realloc(ponteiro, layout, novo) };
        if !outro.is_null() {
            if novo >= layout.size() {
                let agora = VIVOS.fetch_add(novo - layout.size(), Ordering::Relaxed) + (novo - layout.size());
                PICO.fetch_max(agora, Ordering::Relaxed);
            } else {
                VIVOS.fetch_sub(layout.size() - novo, Ordering::Relaxed);
            }
        }
        outro
    }
}

#[global_allocator]
static ALOCADOR: Contador = Contador;

/// O pico passa a ser o que está vivo agora; devolve esse valor (a base da medida).
fn zerar_o_pico() -> usize {
    let agora = VIVOS.load(Ordering::Relaxed);
    PICO.store(agora, Ordering::Relaxed);
    agora
}

const MB: usize = 1024 * 1024;
const TAMANHO: usize = 200 * MB;
/// O teto do que o envio pode somar à memória: o arquivo nunca entra inteiro (os pedaços de 64 KiB
/// no canal, os *buffers* do cliente HTTP e do servidor falso).
const TETO: usize = 16 * MB;
const EU: i64 = 7;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn um_arquivo_de_200_mb_sobe_sem_estourar_a_memoria_e_de_novo_nao_sobe() {
    let servidor = ServidorHttpFalso::subir().await;
    servidor.descartar_corpos_acima(MB);
    let falsos = AnexosFalsos::novo(&servidor);
    servidor.despachar({
        let falsos = falsos.clone();
        move |r| falsos.responder(r).or_else(|| sincronizacao_vazia(r))
    });
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-7".to_string()),
            usuario_id: EU,
            nome: "Ana Souza".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    let mut usuario = nucleo.usuario();
    tokio::time::timeout(Duration::from_secs(5), usuario.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");

    // O arquivo de 200 MB, escrito de 1 MB em 1 MB (cada bloco com o número dele: nenhum igual).
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let caminho = pasta.path().join("backup.bin");
    let mut resumo = ResumoFnv::novo();
    {
        let mut arquivo = std::io::BufWriter::new(std::fs::File::create(&caminho).expect("cria"));
        let mut bloco = vec![0u8; MB];
        for numero in 0..(TAMANHO / MB) {
            for (i, byte) in bloco.iter_mut().enumerate() {
                *byte = (i.wrapping_mul(7) ^ numero) as u8;
            }
            bloco[..8].copy_from_slice(&(numero as u64).to_le_bytes());
            resumo.juntar(&bloco);
            arquivo.write_all(&bloco).expect("escreve");
        }
        arquivo.flush().expect("grava");
    }
    let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
    assert_eq!(anexo.tamanho, TAMANHO as u64);

    let progresso = Arc::new(AtomicU64::new(0));
    let base = zerar_o_pico();
    let enviado = tokio::time::timeout(
        Duration::from_secs(300),
        nucleo.anexos().enviar(&anexo, None, {
            let progresso = Arc::clone(&progresso);
            Arc::new(move |bytes| progresso.store(bytes, Ordering::Relaxed))
        }),
    )
    .await
    .expect("o envio terminou")
    .expect("enviado");
    let pico = PICO.load(Ordering::Relaxed).saturating_sub(base);
    println!(
        "o envio de 200 MB somou no máximo {:.1} MB à memória",
        pico as f64 / MB as f64
    );
    assert!(
        pico < TETO,
        "o envio somou {pico} bytes à memória (o teto é {TETO}): o arquivo não foi em streaming"
    );
    assert!(!enviado.ja_existia);
    assert_eq!(enviado.tamanho, TAMANHO as u64);
    assert_eq!(progresso.load(Ordering::Relaxed), TAMANHO as u64);
    // Os bytes chegaram todos, iguais e na ordem.
    let objeto = falsos
        .objeto(&enviado.identificador)
        .expect("o objeto no armazenamento");
    assert_eq!(objeto.tamanho, TAMANHO as u64);
    assert_eq!(objeto.resumo, resumo.valor());
    assert_eq!(falsos.status(&enviado.identificador), Some(1));

    // O mesmo arquivo de novo: o SHA-256 dá o mesmo identificador, e nada sobe.
    let de_novo = tokio::time::timeout(
        Duration::from_secs(120),
        nucleo.anexos().enviar(&anexo, None, Arc::new(|_| {})),
    )
    .await
    .expect("terminou")
    .expect("pronto");
    assert!(de_novo.ja_existia);
    assert_eq!(de_novo.identificador, enviado.identificador);
    assert_eq!(falsos.envios(), 1, "os 200 MB subiram de novo");
    drop(pasta);
    assert!(!caminho.exists(), "o arquivo temporário ficou");
}

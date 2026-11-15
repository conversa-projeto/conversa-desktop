//! O "Não perturbe" nos sons (TODO 5.10, FC-614, DSK-07), com o relógio controlado e a saída falsa
//! (nenhum teste toca som): com o modo ligado, nenhuma mensagem toca; ao acabar o prazo, volta
//! sozinho (ninguém desliga). O "não incomodar", a apresentação e a tela cheia do Windows também
//! calam; a sessão bloqueada, não. Os avisos chegam pelo caminho do app (o `Sons::iniciar`, com o
//! canal dos avisos), e o modo é o do núcleo (`Nucleo::nao_perturbe`, com o relógio dele).

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration as Espera;

use conversa_dados::{Aviso, ConfigDoNucleo, Nucleo};
use conversa_midia::{SaidaFalsa, Sons};
use conversa_modelo::nao_perturbe::PrazoDoNaoPerturbe;
use conversa_modelo::sistema::Atencao;
use conversa_sessao::PreferenciasStore;
use conversa_testes::RelogioControlado;
use time::macros::{datetime, offset};
use time::{Duration, UtcOffset};
use tokio::sync::broadcast;

const PRAZO: Espera = Espera::from_secs(5);
/// O que o teste espera para ter certeza de que um som **não** saiu.
const NADA_TOCA: Espera = Espera::from_millis(250);
const BRASILIA: UtcOffset = offset!(-3);

/// Manda um lote e espera os sons chegarem a `quantos` (ou, para o que não toca, um pouco).
async fn lote(avisos: &broadcast::Sender<Aviso>, saida: &SaidaFalsa, quantos: usize) {
    let antes = saida.quantos();
    avisos.send(Aviso::Mostrar(vec![50, 51])).expect("o canal dos avisos");
    if quantos == antes {
        tokio::time::sleep(NADA_TOCA).await;
    } else {
        let prazo = tokio::time::Instant::now() + PRAZO;
        while saida.quantos() < quantos {
            assert!(tokio::time::Instant::now() < prazo, "o som não saiu em 5 s");
            tokio::time::sleep(Espera::from_millis(10)).await;
        }
    }
    assert_eq!(saida.quantos(), quantos);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn com_o_modo_ligado_nenhuma_mensagem_toca_e_ao_acabar_o_prazo_volta_sozinho() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let preferencias = Arc::new(PreferenciasStore::abrir(caminho.clone()).expect("preferências"));
    let relogio = RelogioControlado::em(datetime!(2026-11-15 14:00 UTC));
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias: Some(Arc::clone(&preferencias)),
            relogio: Some(Arc::new(relogio.clone())),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let saida = SaidaFalsa::default();
    let sons = Sons::com_o_nao_perturbe(
        Arc::new(saida.clone()),
        Some(Arc::clone(&preferencias)),
        nucleo.nao_perturbe().clone(),
    );
    let (avisos, ouvidos) = broadcast::channel(16);
    let tarefa = sons.iniciar(nucleo.rt(), ouvidos);

    // Desligado: toca.
    lote(&avisos, &saida, 1).await;

    // Ligado por 1 hora: nenhum lote toca, do começo ao último segundo do prazo.
    let fim = nucleo.nao_perturbe().ligar(PrazoDoNaoPerturbe::UmaHora, BRASILIA);
    assert_eq!(fim, datetime!(2026-11-15 15:00 UTC));
    nucleo.nao_perturbe().gravar().expect("gravado");
    assert!(nucleo.nao_perturbe().calado_agora());
    lote(&avisos, &saida, 1).await;
    relogio.avancar(Duration::minutes(30));
    lote(&avisos, &saida, 1).await;
    relogio.avancar(Duration::minutes(29) + Duration::seconds(59));
    lote(&avisos, &saida, 1).await;
    assert!(!sons.ao_avisar(&Aviso::Mostrar(vec![52])), "nem pelo ao_avisar direto");
    assert_eq!(saida.quantos(), 1);

    // O prazo acaba: volta sozinho, sem ninguém desligar.
    relogio.avancar(Duration::seconds(1));
    assert!(!nucleo.nao_perturbe().calado_agora());
    lote(&avisos, &saida, 2).await;

    // O prazo ficou nas preferências (o app aberto de novo continuaria calado até as 15h).
    assert_eq!(
        PreferenciasStore::abrir(caminho)
            .expect("reabrir")
            .ler()
            .nao_perturbe_ate,
        Some(fim.unix_timestamp())
    );

    // O Windows: o "não incomodar", a apresentação e a tela cheia calam; a sessão bloqueada, não.
    let windows = Arc::new(Mutex::new(Atencao::Livre));
    let fonte = Arc::clone(&windows);
    nucleo
        .nao_perturbe()
        .ouvir_o_windows(Arc::new(move || *fonte.lock().unwrap_or_else(PoisonError::into_inner)));
    let mut tocados = 2;
    for (atencao, toca) in [
        (Atencao::NaoPerturbe, false),
        (Atencao::Apresentacao, false),
        (Atencao::TelaCheia, false),
        (Atencao::Ausente, true),
        (Atencao::Livre, true),
    ] {
        *windows.lock().unwrap_or_else(PoisonError::into_inner) = atencao;
        if toca {
            tocados += 1;
        }
        lote(&avisos, &saida, tocados).await;
    }

    // O modo de novo, até as 8h: a noite toda calada; às 8h, volta.
    relogio.definir(datetime!(2026-11-15 23:00 -3));
    let manha = nucleo.nao_perturbe().ligar(PrazoDoNaoPerturbe::AteAsOito, BRASILIA);
    assert_eq!(manha, datetime!(2026-11-16 08:00 -3));
    relogio.avancar(Duration::hours(8) + Duration::minutes(59));
    lote(&avisos, &saida, tocados).await;
    relogio.avancar(Duration::minutes(1));
    lote(&avisos, &saida, tocados + 1).await;
    tarefa.abort();
}

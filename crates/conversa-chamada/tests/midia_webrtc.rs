//! A `MidiaWebRtc` do `conversa-webrtc` no papel da `MidiaChamada` (TODO 6.4): a ponte só troca os
//! tipos. Com o motor falso e o MediaMTX na memória, no tempo pausado: nada abre o microfone, nada
//! sai do processo.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use conversa_chamada::{EtapaVideo, MidiaChamada, MidiaLocal};
use conversa_modelo::chamada::ServidoresIce;
use conversa_webrtc::falsos::{Diario, IceFixo, MediaMtxFalso, MotorFalso};
use conversa_webrtc::{ConfigDaMidia, MidiaWebRtc};

fn midia(microfone: bool, camera: bool) -> (Diario, Arc<dyn MidiaChamada>) {
    let diario = Diario::default();
    let ice = ServidoresIce {
        servidores: Vec::new(),
        somente_relay: false,
    };
    let midia = MidiaWebRtc::new(
        Arc::new(MotorFalso::new(diario.clone(), microfone, camera)),
        Arc::new(MediaMtxFalso::new(diario.clone())),
        Arc::new(IceFixo::new(ice, diario.clone())),
        tokio::runtime::Handle::current(),
        ConfigDaMidia::default(),
    );
    (diario, Arc::new(midia))
}

#[tokio::test(start_paused = true)]
async fn a_midia_de_verdade_publica_assina_e_encerra_pela_trait() {
    let (diario, midia) = midia(true, true);

    assert!(!midia.ausente());
    assert_eq!(midia.abrir_local(true).await, MidiaLocal::AudioVideo);
    midia.publicar(10, 7).await.expect("publicou");
    midia
        .sincronizar(10, BTreeSet::from([8]), false)
        .await
        .expect("sincronizou");
    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    let etapas = Arc::new(Mutex::new(Vec::new()));
    let guardar = Arc::clone(&etapas);
    let camera = midia
        .ativar_video(
            true,
            Arc::new(move |e| guardar.lock().unwrap_or_else(PoisonError::into_inner).push(e)),
        )
        .await
        .expect("ativou");
    midia.apagar_os_recursos();
    midia.encerrar();
    tokio::time::sleep(std::time::Duration::from_millis(1)).await;

    assert!(camera);
    assert_eq!(
        *etapas.lock().unwrap_or_else(PoisonError::into_inner),
        [EtapaVideo::Camera, EtapaVideo::Enviando, EtapaVideo::Recebendo]
    );
    assert_eq!(diario.com("WHIP"), ["WHIP call-10-u-7", "WHIP call-10-u-7"]);
    assert_eq!(diario.com("WHEP"), ["WHEP call-10-u-8", "WHEP call-10-u-8"]);
    assert_eq!(diario.com("fechar local"), ["fechar local"]);
}

#[tokio::test(start_paused = true)]
async fn sem_microfone_a_trait_diz_nenhuma_e_o_publicar_falha() {
    let (diario, midia) = midia(false, false);

    assert_eq!(midia.abrir_local(false).await, MidiaLocal::Nenhuma);
    let falha = midia.publicar(10, 7).await.expect_err("sem nada para publicar");

    assert!(falha.0.contains("nada para publicar"), "{falha}");
    assert!(diario.com("WHIP").is_empty());
}

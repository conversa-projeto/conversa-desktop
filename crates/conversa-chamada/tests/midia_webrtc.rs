//! A `MidiaWebRtc` do `conversa-webrtc` no papel da `MidiaChamada` (TODO 6.4): a ponte só troca os
//! tipos. Com o motor falso e o MediaMTX na memória, no tempo pausado: nada abre o microfone, nada
//! sai do processo.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use conversa_chamada::{EtapaVideo, MidiaChamada, MidiaLocal};
use conversa_modelo::chamada::ServidoresIce;
use conversa_webrtc::falsos::{Diario, IceFixo, MediaMtxFalso, MotorFalso};
use conversa_webrtc::{BandaVideo, ConfigDaMidia, MidiaWebRtc, QualidadeAudio};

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

/// A qualidade das chamadas (TODO 8.14) seguida pela mídia: a escolhida antes vale desde a
/// publicação, e a troca durante a chamada chega na hora ao envio da publicação no ar.
#[tokio::test(start_paused = true)]
async fn a_midia_segue_a_qualidade_escolhida_tambem_durante_a_chamada() {
    let diario = Diario::default();
    let ice = ServidoresIce {
        servidores: Vec::new(),
        somente_relay: false,
    };
    let motor = Arc::new(MotorFalso::new(diario.clone(), true, false));
    let webrtc = MidiaWebRtc::new(
        Arc::clone(&motor) as _,
        Arc::new(MediaMtxFalso::new(diario.clone())),
        Arc::new(IceFixo::new(ice, diario.clone())),
        tokio::runtime::Handle::current(),
        ConfigDaMidia::default(),
    );
    let rt = tokio::runtime::Handle::current();
    let qualidade = conversa_dados::QualidadeDasChamadasRepositorio::new(None, rt.clone());
    qualidade.definir(ConfigDaMidia {
        qualidade_audio: QualidadeAudio::Alta,
        ..ConfigDaMidia::default()
    });
    let seguindo = conversa_chamada::seguir_a_qualidade(&webrtc, &qualidade, &rt);
    assert_eq!(
        webrtc.config().qualidade_audio,
        QualidadeAudio::Alta,
        "a de agora, logo"
    );

    let midia: Arc<dyn MidiaChamada> = Arc::new(webrtc.clone());
    assert_eq!(midia.abrir_local(false).await, MidiaLocal::Audio);
    midia.publicar(10, 7).await.expect("publicou");
    let publicacao = motor.conexoes_de("publicação").pop().expect("a publicação");
    assert_eq!(publicacao.limites().map(|l| l.qualidade_audio.bitrate()), Some(64_000));

    // A pessoa troca na aba com a chamada no ar.
    qualidade.definir(ConfigDaMidia {
        qualidade_audio: QualidadeAudio::Normal,
        banda: BandaVideo::Economica,
        ..ConfigDaMidia::default()
    });
    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    let limites = publicacao.limites().expect("os limites de novo");
    assert_eq!(limites.qualidade_audio.bitrate(), 32_000, "na hora");
    assert_eq!(limites.banda.bitrate(), Some(500_000));

    seguindo.abort();
    midia.encerrar();
}

/// O áudio enviado (registro `2026-11-28-62`): o motor falso diz o nível, e a `MidiaWebRtc` o passa
/// pela trait só com a publicação conectada; o encerrar o tira.
#[tokio::test(start_paused = true)]
async fn o_audio_enviado_vem_do_motor_so_com_a_publicacao_conectada() {
    let diario = Diario::default();
    let ice = ServidoresIce {
        servidores: Vec::new(),
        somente_relay: false,
    };
    let motor = Arc::new(MotorFalso::new(diario.clone(), true, false));
    let midia: Arc<dyn MidiaChamada> = Arc::new(MidiaWebRtc::new(
        Arc::clone(&motor) as _,
        Arc::new(MediaMtxFalso::new(diario.clone())),
        Arc::new(IceFixo::new(ice, diario.clone())),
        tokio::runtime::Handle::current(),
        ConfigDaMidia::default(),
    ));
    motor.captar(0.0, 0.0);
    assert_eq!(midia.audio_enviado().await, None, "sem publicação");

    assert_eq!(midia.abrir_local(false).await, MidiaLocal::Audio);
    midia.publicar(10, 7).await.expect("publicou");
    let silencio = midia.audio_enviado().await.expect("as estatísticas");
    assert!(silencio.com_fonte);
    assert_eq!((silencio.nivel, silencio.energia_total), (0.0, 0.0));

    motor.captar(0.08, 0.25);
    let fala = midia.audio_enviado().await.expect("as estatísticas");
    assert_eq!((fala.nivel, fala.energia_total, fala.pacotes), (0.08, 0.25, 100));

    midia.encerrar();
    assert_eq!(midia.audio_enviado().await, None, "encerrada");
}

//! A `MidiaWebRtc` (TODO 6.3 a 6.5, FC-702 a FC-704; o porte das regras do `MidiaWebRtc.kt`) com o
//! motor falso e o MediaMTX na memória, no tempo pausado do `tokio`: o `GET /api/ice` antes de cada
//! conexão, uma publicação só (S48), as repetições do WHEP 404, a assinatura registrada antes da
//! resposta, a conexão que falha refeita sozinha (só ela), os prazos para conectar e o encerrar que
//! não deixa nada aberto. Nada abre o microfone, nada sai do processo.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use conversa_modelo::Segredo;
use conversa_modelo::chamada::{ServidorIce, ServidoresIce};
use conversa_webrtc::falsos::{Diario, IceFixo, MediaMtxFalso, MotorFalso, RESPOSTA_COM_VIDEO};
use conversa_webrtc::{
    ConfigDaMidia, EstadoDaConexao, EtapaDoVideo, INTERVALO_AUDIO, MidiaAberta, MidiaWebRtc, QualidadeAudio,
    TENTATIVAS_AUDIO, TENTATIVAS_VIDEO, TipoDeConexao,
};

struct Cenario {
    diario: Diario,
    motor: Arc<MotorFalso>,
    mtx: Arc<MediaMtxFalso>,
    ice: IceFixo,
    midia: MidiaWebRtc,
}

fn ice() -> ServidoresIce {
    ServidoresIce {
        servidores: vec![ServidorIce {
            urls: vec!["turn:h:3478?transport=udp".into()],
            usuario: Some("1791:7".into()),
            credencial: Some(Segredo::new("credencial")),
        }],
        somente_relay: true,
    }
}

fn cenario(microfone: bool, camera: bool) -> Cenario {
    let diario = Diario::default();
    let motor = Arc::new(MotorFalso::new(diario.clone(), microfone, camera));
    let mtx = Arc::new(MediaMtxFalso::new(diario.clone()));
    let ice = IceFixo::new(ice(), diario.clone());
    let midia = MidiaWebRtc::new(
        Arc::clone(&motor) as _,
        Arc::clone(&mtx) as _,
        Arc::new(ice.clone()),
        tokio::runtime::Handle::current(),
        ConfigDaMidia::default(),
    );
    Cenario {
        diario,
        motor,
        mtx,
        ice,
        midia,
    }
}

async fn andar(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

fn participantes(ids: &[i64]) -> BTreeSet<i64> {
    ids.iter().copied().collect()
}

/// Publicando na chamada 10 como o usuário 1, com o microfone.
async fn publicado(c: &Cenario) {
    assert_eq!(c.midia.abrir_local(false).await, MidiaAberta::Audio);
    c.midia.publicar(10, 1).await.expect("publicou");
}

#[tokio::test(start_paused = true)]
async fn publicar_busca_o_ice_antes_da_conexao_e_publica_no_caminho_da_chamada() {
    let c = cenario(true, false);

    publicado(&c).await;

    assert_eq!(
        c.diario.linhas(),
        [
            "abrir microfone",
            "ice",
            "conexão publicação",
            "oferta publicação",
            "WHIP call-10-u-1",
            "resposta publicação"
        ]
    );
    let publicacao = &c.motor.conexoes_de("publicação")[0];
    assert_eq!(publicacao.ice, ice());
    assert_eq!(publicacao.tipo, TipoDeConexao::Publicacao { estereo: false });
    // O Opus a 32 kbps (o padrão) vai no `RtpSender` depois da resposta.
    let limites = publicacao.limites().expect("aplicou os limites");
    assert_eq!(limites.qualidade_audio, QualidadeAudio::Normal);
    assert_eq!(limites.qualidade_audio.bitrate(), 32_000);
}

/// A qualidade escolhida durante a chamada (TODO 8.14): o bitrate novo vai na hora ao envio da
/// publicação no ar (sem refazer a conexão); o estéreo da "Música" vai na oferta da próxima
/// publicação (o `com_opus_estereo` do `sdp.rs`); a mesma de agora não mexe em nada.
#[tokio::test(start_paused = true)]
async fn a_qualidade_nova_vale_na_hora_no_envio_e_o_estereo_na_proxima_oferta() {
    let c = cenario(true, false);
    publicado(&c).await;
    let publicacao = Arc::clone(&c.motor.conexoes_de("publicação")[0]);

    let alta = ConfigDaMidia {
        qualidade_audio: QualidadeAudio::Alta,
        ..ConfigDaMidia::default()
    };
    c.midia.aplicar_config(alta);
    assert_eq!(c.midia.config(), alta);
    let limites = publicacao.limites().expect("os limites de novo");
    assert_eq!(limites.qualidade_audio.bitrate(), 64_000, "o Opus a 64 kbps, na hora");
    assert_eq!(c.motor.conexoes_de("publicação").len(), 1, "a mesma conexão");

    let musica = ConfigDaMidia {
        qualidade_audio: QualidadeAudio::Musica,
        ..ConfigDaMidia::default()
    };
    c.midia.aplicar_config(musica);
    assert_eq!(publicacao.limites().map(|l| l.qualidade_audio.bitrate()), Some(128_000));
    assert_eq!(
        publicacao.tipo,
        TipoDeConexao::Publicacao { estereo: false },
        "a oferta já foi: o estéreo fica para a próxima"
    );

    // A próxima publicação (outra chamada) já sai com o estéreo na oferta.
    c.midia.encerrar();
    publicado(&c).await;
    let proxima = c.motor.conexoes_de("publicação").pop().expect("a nova publicação");
    assert_eq!(proxima.tipo, TipoDeConexao::Publicacao { estereo: true });
    assert_eq!(proxima.limites().map(|l| l.qualidade_audio.bitrate()), Some(128_000));

    // Sem publicação no ar, só guarda.
    c.midia.encerrar();
    c.midia.aplicar_config(ConfigDaMidia::default());
    assert_eq!(c.midia.config(), ConfigDaMidia::default());
}

#[tokio::test(start_paused = true)]
async fn nunca_publica_duas_vezes_da_mesma_instancia() {
    let c = cenario(true, false);
    c.midia.abrir_local(false).await;

    // Dois pedidos juntos: uma publicação só.
    let (a, b) = tokio::join!(c.midia.publicar(10, 1), c.midia.publicar(10, 1));
    assert!(a.is_ok() && b.is_ok());
    // E outro com ela no ar.
    andar(10_000).await;
    c.midia.publicar(10, 1).await.expect("ok");

    assert_eq!(c.diario.com("WHIP"), ["WHIP call-10-u-1"]);
    assert_eq!(c.motor.conexoes_de("publicação").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_publicacao_que_falha_e_refeita_e_a_anterior_sai_antes() {
    let c = cenario(true, false);
    publicado(&c).await;
    let primeira = Arc::clone(&c.motor.conexoes_de("publicação")[0]);

    primeira.avisar(EstadoDaConexao::Falhou);
    andar(1).await;

    let publicacoes = c.motor.conexoes_de("publicação");
    assert_eq!(publicacoes.len(), 2);
    assert!(primeira.fechada());
    assert!(!publicacoes[1].fechada());
    // A anterior sai (fechada e com o DELETE da sessão) antes de a nova abrir: nunca duas no ar.
    let linhas = c.diario.linhas();
    let fechou = linhas.iter().position(|l| l == "fechar publicação");
    let abriu = linhas.iter().rposition(|l| l == "conexão publicação");
    assert!(fechou < abriu, "{linhas:?}");
    assert_eq!(c.diario.com("DELETE"), ["DELETE /webrtc/call-10-u-1/whip/1"]);
    assert_eq!(c.diario.com("WHIP").len(), 2);
    // O aviso atrasado da que saiu não refaz mais nada.
    primeira.avisar(EstadoDaConexao::Falhou);
    andar(5_000).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_publicacao_que_cai_espera_2_s_e_so_e_refeita_se_nao_voltar() {
    let c = cenario(true, false);
    publicado(&c).await;
    let primeira = Arc::clone(&c.motor.conexoes_de("publicação")[0]);

    // Caiu e voltou dentro dos 2 s: nada muda.
    primeira.avisar(EstadoDaConexao::Desconectada);
    andar(1_000).await;
    primeira.avisar(EstadoDaConexao::Conectada);
    andar(5_000).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 1);

    // Caiu e não voltou: refeita aos 2 s.
    primeira.avisar(EstadoDaConexao::Desconectada);
    andar(1_900).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 1);
    andar(200).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 2);
    assert!(primeira.fechada());
}

#[tokio::test(start_paused = true)]
async fn sem_conectar_no_prazo_publica_de_novo_com_prazo_cada_vez_maior() {
    let c = cenario(true, false);
    c.motor.sem_conectar_sozinho();
    publicado(&c).await;

    andar(2_900).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 1);
    andar(200).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 2, "3 s depois da resposta");
    andar(5_800).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 2);
    andar(400).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 3, "mais 6 s");
    andar(9_700).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 3);
    andar(400).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 4, "mais 10 s");

    // Conectou: o prazo volta ao começo, e nada mais é refeito.
    let ultima = Arc::clone(&c.motor.conexoes_de("publicação")[3]);
    ultima.avisar(EstadoDaConexao::Conectada);
    andar(60_000).await;
    assert_eq!(c.motor.conexoes_de("publicação").len(), 4);
}

#[tokio::test(start_paused = true)]
async fn whep_404_com_video_repete_40_vezes_a_cada_1_s() {
    let c = cenario(true, false);
    c.mtx.ausente("call-10-u-7", u32::MAX);
    let trilhas = c.midia.trilhas();

    c.midia
        .sincronizar(10, participantes(&[7]), true)
        .await
        .expect("sincronizou");

    andar(500).await;
    assert_eq!(c.diario.com("WHEP").len(), 1);
    andar(38_000).await;
    assert_eq!(c.diario.com("WHEP").len(), 39);
    andar(1_000).await;
    assert_eq!(c.diario.com("WHEP").len() as u32, TENTATIVAS_VIDEO);
    assert!(!trilhas.borrow().remotos[&7].falhou, "{:?}", trilhas.borrow());
    andar(1_000).await;
    assert_eq!(c.diario.com("WHEP").len() as u32, TENTATIVAS_VIDEO, "nenhuma a mais");
    assert!(trilhas.borrow().remotos[&7].falhou);
}

#[tokio::test(start_paused = true)]
async fn whep_404_so_com_audio_repete_12_vezes_a_cada_800_ms() {
    let c = cenario(true, false);
    c.mtx.ausente("call-10-u-7", u32::MAX);
    c.mtx.ausente("call-10-u-8", 2);
    let trilhas = c.midia.trilhas();

    c.midia
        .sincronizar(10, participantes(&[7, 8]), false)
        .await
        .expect("sincronizou");

    // O 8 publicou na terceira tentativa, 1,6 s depois.
    andar(1_500).await;
    assert!(!trilhas.borrow().remotos[&8].conectado);
    andar(200).await;
    assert!(trilhas.borrow().remotos[&8].conectado);
    let do_8 = c.diario.com("WHEP call-10-u-8").len();
    assert_eq!(do_8, 3);
    // O 7 nunca publicou: desiste depois de 12 × 0,8 s.
    andar(u64::from(TENTATIVAS_AUDIO) * INTERVALO_AUDIO.as_millis() as u64).await;
    assert_eq!(c.diario.com("WHEP call-10-u-7").len() as u32, TENTATIVAS_AUDIO);
    assert!(trilhas.borrow().remotos[&7].falhou);
    assert!(!trilhas.borrow().remotos[&8].falhou);
}

#[tokio::test(start_paused = true)]
async fn a_assinatura_esta_registrada_antes_da_resposta() {
    let c = cenario(true, false);
    c.mtx.responder("call-10-u-7", RESPOSTA_COM_VIDEO);
    let trilhas = c.midia.trilhas();

    c.midia
        .sincronizar(10, participantes(&[7]), true)
        .await
        .expect("sincronizou");
    andar(1).await;

    // A trilha de vídeo chega no meio do `setRemoteDescription` (a resposta): já tem onde ficar.
    let assinatura = &c.motor.conexoes_de("assinatura de 7")[0];
    assert_eq!(assinatura.tipo, TipoDeConexao::Assinatura { video: true });
    assert_eq!(assinatura.resposta().as_deref(), Some(RESPOSTA_COM_VIDEO));
    let sete = trilhas.borrow().remotos[&7];
    assert!(sete.conectado && sete.com_video, "{sete:?}");
    // E fica: o vídeo veio, nada é refeito.
    andar(20_000).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn quem_publica_so_audio_fica_sem_video_e_nao_e_refeito() {
    let c = cenario(true, false);
    let trilhas = c.midia.trilhas();

    // A resposta padrão do MediaMTX falso não tem vídeo.
    c.midia
        .sincronizar(10, participantes(&[7]), true)
        .await
        .expect("sincronizou");
    andar(20_000).await;

    let sete = trilhas.borrow().remotos[&7];
    assert!(sete.conectado && !sete.com_video, "{sete:?}");
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn conectou_e_o_video_prometido_nao_veio_assina_de_novo_em_5_s() {
    let c = cenario(true, false);
    c.mtx.responder("call-10-u-7", RESPOSTA_COM_VIDEO);
    c.motor.sem_conectar_sozinho();
    c.midia
        .sincronizar(10, participantes(&[7]), true)
        .await
        .expect("sincronizou");
    andar(1).await;

    c.motor.conexoes_de("assinatura de 7")[0].avisar(EstadoDaConexao::Conectada);
    andar(4_900).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 1);
    andar(200).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 2);
}

#[tokio::test(start_paused = true)]
async fn ice_failed_refaz_so_a_conexao_daquele_participante() {
    let c = cenario(true, false);
    c.midia
        .sincronizar(10, participantes(&[7, 8]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    let buscas = c.ice.buscas();
    let sete = Arc::clone(&c.motor.conexoes_de("assinatura de 7")[0]);
    let oito = Arc::clone(&c.motor.conexoes_de("assinatura de 8")[0]);

    sete.avisar(EstadoDaConexao::Falhou);
    andar(1_900).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 1);
    andar(200).await;

    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 2);
    assert_eq!(c.motor.conexoes_de("assinatura de 8").len(), 1);
    assert!(sete.fechada());
    assert!(!oito.fechada());
    // Uma conexão nova, um `GET /api/ice` novo; e o DELETE da sessão antiga.
    assert_eq!(c.ice.buscas(), buscas + 1);
    assert_eq!(c.diario.com("DELETE").len(), 1);
    assert_eq!(c.diario.com("WHEP call-10-u-8").len(), 1);
    assert!(c.midia.trilhas().borrow().remotos[&7].conectado);
}

#[tokio::test(start_paused = true)]
async fn a_assinatura_sem_conectar_no_prazo_e_refeita() {
    let c = cenario(true, false);
    c.motor.sem_conectar_sozinho();
    c.midia
        .sincronizar(10, participantes(&[7]), false)
        .await
        .expect("sincronizou");

    andar(2_900).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 1);
    andar(200).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 2);
    andar(5_800).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 2);
    andar(400).await;
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 3, "6 s na segunda vez");
}

#[tokio::test(start_paused = true)]
async fn sincronizar_solta_quem_saiu_e_assina_quem_entrou() {
    let c = cenario(true, false);
    c.midia
        .sincronizar(10, participantes(&[7, 8]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    let sete = Arc::clone(&c.motor.conexoes_de("assinatura de 7")[0]);

    c.midia
        .sincronizar(10, participantes(&[8, 9]), false)
        .await
        .expect("sincronizou");
    andar(1).await;

    assert!(sete.fechada());
    assert_eq!(c.diario.com("DELETE"), ["DELETE /webrtc/call-10-u-7/whep/1"]);
    let remotos: Vec<i64> = c.midia.trilhas().borrow().remotos.keys().copied().collect();
    assert_eq!(remotos, [8, 9]);
    // O 8, que continuou, não foi refeito.
    assert_eq!(c.motor.conexoes_de("assinatura de 8").len(), 1);

    c.midia.desconectar(9);
    andar(1).await;
    assert!(c.motor.conexoes_de("assinatura de 9")[0].fechada());
}

#[tokio::test(start_paused = true)]
async fn o_ice_vem_antes_de_cada_conexao() {
    let c = cenario(true, false);
    publicado(&c).await;
    c.midia
        .sincronizar(10, participantes(&[7, 8]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    c.motor.conexoes_de("assinatura de 7")[0].avisar(EstadoDaConexao::Falhou);
    andar(3_000).await;

    assert_eq!(c.motor.conexoes().len(), 4);
    assert_eq!(c.ice.buscas(), 4);
    // Cada conexão, na linha dela, vem depois de um "ice" que ainda não tinha sido usado.
    let mut sem_uso = 0;
    for linha in c.diario.linhas() {
        if linha == "ice" {
            sem_uso += 1;
        } else if linha.starts_with("conexão") {
            assert!(sem_uso > 0, "{linha} sem um GET /api/ice antes");
            sem_uso -= 1;
        }
    }
}

#[tokio::test(start_paused = true)]
async fn encerrar_no_meio_da_publicacao_nao_deixa_nada_aberto() {
    let c = cenario(true, false);
    c.midia.abrir_local(false).await;
    c.motor.demorar_a_oferta(Duration::from_secs(1));
    let midia = c.midia.clone();
    let publicacao = tokio::spawn(async move { midia.publicar(10, 1).await });

    andar(100).await;
    c.midia.encerrar();
    andar(10_000).await;

    assert!(publicacao.await.expect("tarefa").is_err());
    assert!(c.motor.conexoes_de("publicação")[0].fechada());
    assert!(c.diario.com("WHIP").is_empty());
    assert_eq!(c.diario.com("fechar local"), ["fechar local"]);
    // De novo: nada muda.
    c.midia.encerrar();
    assert_eq!(c.diario.com("fechar local").len(), 2);
    assert!(c.diario.com("DELETE").is_empty());
}

#[tokio::test(start_paused = true)]
async fn depois_de_encerrar_os_avisos_atrasados_nao_reabrem_nada() {
    let c = cenario(true, false);
    publicado(&c).await;
    c.midia
        .sincronizar(10, participantes(&[7]), false)
        .await
        .expect("sincronizou");
    andar(1).await;

    c.midia.encerrar();
    for conexao in c.motor.conexoes() {
        conexao.avisar(EstadoDaConexao::Falhou);
    }
    andar(30_000).await;

    assert_eq!(c.motor.conexoes().len(), 2);
    assert!(c.motor.conexoes().iter().all(|c| c.fechada()));
    assert!(c.midia.trilhas().borrow().remotos.is_empty());
    // A sessão nova começa do zero: publicar de novo abre uma publicação nova.
    c.midia.abrir_local(false).await;
    c.midia.publicar(11, 1).await.expect("publicou");
    assert_eq!(c.diario.com("WHIP"), ["WHIP call-10-u-1", "WHIP call-11-u-1"]);
}

#[tokio::test(start_paused = true)]
async fn apagar_os_recursos_e_depois_encerrar_apaga_uma_vez_so() {
    let c = cenario(true, false);
    publicado(&c).await;
    c.midia
        .sincronizar(10, participantes(&[7]), false)
        .await
        .expect("sincronizou");
    andar(1).await;

    c.midia.apagar_os_recursos();
    andar(1).await;
    assert_eq!(
        c.diario.com("DELETE"),
        ["DELETE /webrtc/call-10-u-1/whip/1", "DELETE /webrtc/call-10-u-7/whep/2"]
    );
    c.midia.encerrar();
    andar(1).await;

    assert_eq!(c.diario.com("DELETE").len(), 2);
    assert!(c.motor.conexoes().iter().all(|c| c.fechada()));
}

#[tokio::test(start_paused = true)]
async fn sem_microfone_nao_publica_nada() {
    let c = cenario(false, true);

    assert_eq!(c.midia.abrir_local(true).await, MidiaAberta::Nenhuma);
    assert!(c.midia.publicar(10, 1).await.is_err());

    assert!(c.diario.com("WHIP").is_empty());
    assert_eq!(c.ice.buscas(), 0);
    // Sem microfone, a câmera nem abre.
    assert!(c.diario.com("abrir câmera").is_empty());
    // E sem câmera, com o microfone, só o áudio.
    let so_audio = cenario(true, false);
    assert_eq!(so_audio.midia.abrir_local(true).await, MidiaAberta::Audio);
}

#[tokio::test(start_paused = true)]
async fn o_mudo_vai_para_o_motor_so_com_o_microfone_aberto() {
    let c = cenario(true, false);
    c.midia.microfone(false);
    assert_eq!(c.motor.microfone_ligado(), None);

    c.midia.abrir_local(false).await;
    c.midia.microfone(false);
    assert_eq!(c.motor.microfone_ligado(), Some(false));
}

type AoEtapa = Arc<dyn Fn(EtapaDoVideo) + Send + Sync>;

fn etapas() -> (Arc<Mutex<Vec<EtapaDoVideo>>>, AoEtapa) {
    let vistas = Arc::new(Mutex::new(Vec::new()));
    let guardar = Arc::clone(&vistas);
    let ao_etapa = Arc::new(move |etapa| {
        guardar.lock().unwrap_or_else(PoisonError::into_inner).push(etapa);
    });
    (vistas, ao_etapa)
}

#[tokio::test(start_paused = true)]
async fn ativar_o_video_com_camera_republica_e_assina_todos_com_video() {
    let c = cenario(true, true);
    publicado(&c).await;
    c.midia
        .sincronizar(10, participantes(&[7]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    let (vistas, ao_etapa) = etapas();

    let camera = c.midia.ativar_video(true, ao_etapa).await.expect("ativou");

    assert!(camera);
    assert_eq!(
        *vistas.lock().unwrap_or_else(PoisonError::into_inner),
        [EtapaDoVideo::Camera, EtapaDoVideo::Enviando, EtapaDoVideo::Recebendo]
    );
    let publicacoes = c.motor.conexoes_de("publicação");
    assert_eq!(publicacoes.len(), 2);
    assert!(publicacoes[0].fechada() && !publicacoes[1].fechada());
    let assinaturas = c.motor.conexoes_de("assinatura de 7");
    assert_eq!(assinaturas.len(), 2);
    assert_eq!(assinaturas[1].tipo, TipoDeConexao::Assinatura { video: true });
}

#[tokio::test(start_paused = true)]
async fn ativar_o_video_sem_camera_so_assiste() {
    let c = cenario(true, false);
    publicado(&c).await;
    let (vistas, ao_etapa) = etapas();

    let camera = c.midia.ativar_video(true, ao_etapa).await.expect("ativou");

    assert!(!camera);
    assert_eq!(
        *vistas.lock().unwrap_or_else(PoisonError::into_inner),
        [EtapaDoVideo::Camera, EtapaDoVideo::Recebendo]
    );
    assert_eq!(c.motor.conexoes_de("publicação").len(), 1);
    // Quem entra depois já é assinado com vídeo.
    c.midia
        .sincronizar(10, participantes(&[7]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    assert_eq!(
        c.motor.conexoes_de("assinatura de 7")[0].tipo,
        TipoDeConexao::Assinatura { video: true }
    );
}

// --- O som dos outros (TODO 6.14, 6.15, CHA-23) ---

#[tokio::test(start_paused = true)]
async fn o_som_desligado_cala_as_assinaturas_de_agora_e_as_que_vierem() {
    let c = cenario(true, false);
    publicado(&c).await;
    c.midia
        .sincronizar(10, participantes(&[7]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    let sete = Arc::clone(&c.motor.conexoes_de("assinatura de 7")[0]);
    assert!(sete.som_ligado(), "o som dos outros começa ligado");
    assert!(c.midia.som_ligado());

    c.midia.som(false);
    assert!(!sete.som_ligado());
    assert!(!c.midia.som_ligado());
    assert!(
        c.motor.conexoes_de("publicação")[0].som_ligado(),
        "a publicação não recebe som: nada muda nela"
    );

    // Quem entra depois já nasce calado.
    c.midia
        .sincronizar(10, participantes(&[7, 8]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    assert!(!c.motor.conexoes_de("assinatura de 8")[0].som_ligado());

    // A assinatura refeita (o ICE falhou) também.
    sete.avisar(EstadoDaConexao::Falhou);
    andar(2_100).await;
    let refeita = c.motor.conexoes_de("assinatura de 7");
    assert_eq!(refeita.len(), 2);
    assert!(!refeita[1].som_ligado());

    c.midia.som(true);
    assert!(refeita[1].som_ligado());
    assert!(c.motor.conexoes_de("assinatura de 8")[0].som_ligado());
}

#[tokio::test(start_paused = true)]
async fn encerrar_volta_o_som_dos_outros_ao_ligado() {
    let c = cenario(true, false);
    publicado(&c).await;
    c.midia.som(false);
    c.midia.encerrar();
    assert!(c.midia.som_ligado(), "a próxima chamada não nasce muda");

    publicado(&c).await;
    c.midia
        .sincronizar(10, participantes(&[7]), false)
        .await
        .expect("sincronizou");
    andar(1).await;
    let assinaturas = c.motor.conexoes_de("assinatura de 7");
    assert!(assinaturas.last().is_some_and(|a| a.som_ligado()));
}

/// Duas chamadas seguidas na mesma mídia (registro `2026-11-28-61`: no app, a segunda não abria o
/// microfone): o fim de cada uma fecha todas as conexões antes de soltar o microfone e a câmera, e
/// a próxima abre os dois de novo, publica e assina como a primeira.
#[tokio::test(start_paused = true)]
async fn a_segunda_chamada_abre_o_microfone_de_novo_e_o_fim_fecha_tudo() {
    let c = cenario(true, true);
    for (vez, chamada) in [(1_usize, 10_i64), (2, 11)] {
        assert_eq!(
            c.midia.abrir_local(true).await,
            MidiaAberta::AudioVideo,
            "chamada {vez}"
        );
        c.midia.publicar(chamada, 1).await.expect("publicou");
        c.midia
            .sincronizar(chamada, participantes(&[7]), true)
            .await
            .expect("sincronizou");
        andar(1).await;
        c.midia.apagar_os_recursos();
        c.midia.encerrar();
        andar(1).await;

        assert_eq!(c.diario.com("abrir microfone").len(), vez, "chamada {vez}");
        assert_eq!(c.diario.com("abrir câmera").len(), vez, "chamada {vez}");
        assert!(c.motor.conexoes().iter().all(|c| c.fechada()), "chamada {vez}");
        assert_eq!(c.diario.com("fechar local").len(), vez, "chamada {vez}");
        // As conexões fecham antes do microfone e da câmera soltos.
        let linhas = c.diario.linhas();
        let fechar_local = linhas.iter().rposition(|l| l == "fechar local").expect("fechar local");
        let ultimo_fechar = linhas
            .iter()
            .rposition(|l| l.starts_with("fechar ") && l != "fechar local")
            .expect("fechar conexão");
        assert!(ultimo_fechar < fechar_local, "{linhas:?}");
        assert!(c.midia.trilhas().borrow().remotos.is_empty());
    }
    assert_eq!(c.diario.com("WHIP"), ["WHIP call-10-u-1", "WHIP call-11-u-1"]);
    assert_eq!(c.motor.conexoes_de("publicação").len(), 2);
    assert_eq!(c.motor.conexoes_de("assinatura de 7").len(), 2);
}

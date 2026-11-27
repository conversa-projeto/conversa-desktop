//! O texto do SDP e a ordem dos codecs (TODO 6.5, FC-704, FC-807; ≈ K `SdpOpus.kt`
//! `comOpusEstereo`, `FabricaWebRtc.kt` `ordenarGravaveis`, `MidiaWebRtc.kt` `sdpEnviaVideo`).
//!
//! - O MediaMTX só grava **H264 e VP9** (não grava o VP8, o padrão do WebRTC; doc 01 §9.10): os dois
//!   vão primeiro na preferência do transceptor de vídeo, e o resto fica na ordem que veio.
//! - O Opus estéreo da qualidade "Música" vai no `a=fmtp` da oferta (`stereo=1;sprop-stereo=1`, como
//!   o `sdpComOpusEstereo` do web). O teto de bitrate do Opus (32/64/128 kbps) vai no `RtpSender`
//!   depois da resposta ([`crate::QualidadeAudio::bitrate`]).
//! - Quem publica só áudio não manda vídeo: a resposta do WHEP diz se vem vídeo ([`sdp_envia_video`]),
//!   e só então vale esperar a trilha.
//!
//! Só operações de texto, sem *regex*.

const RTPMAP: &str = "a=rtpmap:";

/// Os codecs que o MediaMTX grava, na ordem de preferência.
pub const GRAVAVEIS: [&str; 2] = ["video/H264", "video/VP9"];

/// H264 e VP9 primeiro; o resto na ordem que veio (a ordenação é estável).
pub fn ordenar_gravaveis<T>(mut codecs: Vec<T>, mime: impl Fn(&T) -> &str) -> Vec<T> {
    codecs.sort_by_key(|codec| {
        GRAVAVEIS
            .iter()
            .position(|g| g.eq_ignore_ascii_case(mime(codec)))
            .unwrap_or(GRAVAVEIS.len())
    });
    codecs
}

/// Pede Opus estéreo na oferta (`stereo=1;sprop-stereo=1` no `a=fmtp` do Opus). Sem Opus, ou já
/// estéreo, fica igual. Mantém as quebras de linha que vieram.
pub fn com_opus_estereo(sdp: &str) -> String {
    let quebra = if sdp.contains("\r\n") { "\r\n" } else { "\n" };
    let linhas: Vec<&str> = sdp.split(quebra).collect();
    // "a=rtpmap:111 opus/48000/2" → "111"
    let tipo = linhas.iter().find_map(|linha| {
        let resto = linha.strip_prefix(RTPMAP)?;
        let (tipo, codec) = resto.split_once(' ')?;
        let opus = codec.get(..10).is_some_and(|c| c.eq_ignore_ascii_case("opus/48000"));
        (!tipo.is_empty() && opus).then_some(tipo)
    });
    let Some(tipo) = tipo else {
        return sdp.to_owned();
    };
    let prefixo = format!("a=fmtp:{tipo} ");
    linhas
        .iter()
        .map(|linha| {
            if linha.starts_with(&prefixo) && !linha.contains("stereo=1") {
                format!("{linha};stereo=1;sprop-stereo=1")
            } else {
                (*linha).to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(quebra)
}

/// A resposta do MediaMTX manda vídeo? (`m=video` com porta ≠ 0, sem `recvonly`/`inactive`, e com
/// a trilha: o MediaMTX responde `a=sendonly` mesmo sem vídeo no caminho; só o `msid`/`ssrc` diz
/// que vem.)
pub fn sdp_envia_video(sdp: &str) -> bool {
    let mut dentro_do_video = false;
    let mut envia = false;
    let mut tem_trilha = false;
    for linha in sdp.lines().map(str::trim) {
        if let Some(midia) = linha.strip_prefix("m=") {
            if dentro_do_video && envia && tem_trilha {
                return true;
            }
            let mut partes = midia.split(' ');
            dentro_do_video = partes.next() == Some("video") && partes.next() != Some("0");
            envia = dentro_do_video;
            tem_trilha = false;
        } else if dentro_do_video && (linha == "a=recvonly" || linha == "a=inactive") {
            envia = false;
        } else if dentro_do_video && (linha.starts_with("a=msid:") || linha.starts_with("a=ssrc:")) {
            tem_trilha = true;
        }
    }
    dentro_do_video && envia && tem_trilha
}

#[cfg(test)]
mod testes {
    use super::*;

    // Os testes do `SdpOpusTest.kt` (a oferta com Opus e RED).
    fn oferta() -> String {
        [
            "v=0",
            "m=audio 9 UDP/TLS/RTP/SAVPF 111 63",
            "a=rtpmap:111 opus/48000/2",
            "a=fmtp:111 minptime=10;useinbandfec=1",
            "a=rtpmap:63 red/48000/2",
            "a=fmtp:63 111/111",
            "",
        ]
        .join("\r\n")
    }

    #[test]
    fn pede_estereo_so_no_fmtp_do_opus_e_uma_vez_so() {
        let estereo = com_opus_estereo(&oferta());

        assert!(estereo.contains("a=fmtp:111 minptime=10;useinbandfec=1;stereo=1;sprop-stereo=1\r\n"));
        assert!(estereo.contains("a=fmtp:63 111/111\r\n"));
        assert_eq!(com_opus_estereo(&estereo), estereo);
    }

    #[test]
    fn sem_opus_a_oferta_fica_igual() {
        let sem_opus = "v=0\r\nm=video 9 UDP/TLS/RTP/SAVPF 96\r\na=rtpmap:96 VP8/90000\r\na=fmtp:96 x=1\r\n";

        assert_eq!(com_opus_estereo(sem_opus), sem_opus);
    }

    #[test]
    fn com_quebra_so_de_n_e_opus_em_maiusculas() {
        let oferta = "v=0\na=rtpmap:109 OPUS/48000/2\na=fmtp:109 useinbandfec=1\n";

        assert_eq!(
            com_opus_estereo(oferta),
            "v=0\na=rtpmap:109 OPUS/48000/2\na=fmtp:109 useinbandfec=1;stereo=1;sprop-stereo=1\n"
        );
    }

    // Os testes do `WhipWhepTest.kt` que são de SDP e de codec.
    #[test]
    fn codecs_gravaveis_primeiro_h264_vp9_e_o_resto_na_ordem() {
        let codecs = vec![
            "video/VP8",
            "video/rtx",
            "video/VP9",
            "video/H264",
            "video/AV1",
            "video/H264",
        ];

        assert_eq!(
            ordenar_gravaveis(codecs, |c| c),
            [
                "video/H264",
                "video/H264",
                "video/VP9",
                "video/VP8",
                "video/rtx",
                "video/AV1"
            ]
        );
        // O mime da libwebrtc pode vir em outra caixa.
        assert_eq!(
            ordenar_gravaveis(vec!["video/vp8", "video/h264"], |c| c),
            ["video/h264", "video/vp8"]
        );
    }

    #[test]
    fn sdp_com_video_so_conta_se_o_mediamtx_manda_video() {
        let audio = "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=sendonly\r\n";
        let trilha = "a=ssrc:2934213912 cname:mediamtx\r\na=msid:mediamtx video\r\n";
        let com_video = format!("{audio}m=video 9 UDP/TLS/RTP/SAVPF 96\r\n{trilha}a=sendonly\r\n");
        let video_recusado = format!("{audio}m=video 0 UDP/TLS/RTP/SAVPF 96\r\na=inactive\r\n");
        let video_inativo = format!("{audio}m=video 9 UDP/TLS/RTP/SAVPF 96\r\na=inactive\r\n");
        let video_no_meio =
            format!("v=0\r\nm=video 9 UDP 96\r\n{trilha}a=sendonly\r\nm=audio 9 UDP 111\r\na=sendonly\r\n");
        // Como o MediaMTX responde a quem pede vídeo de um caminho só com áudio (conferido no dev).
        let video_sem_trilha = format!("{audio}m=video 9 UDP/TLS/RTP/SAVPF 96\r\na=sendonly\r\n");

        assert!(!sdp_envia_video(audio));
        assert!(sdp_envia_video(&com_video));
        assert!(!sdp_envia_video(&video_recusado));
        assert!(!sdp_envia_video(&video_inativo));
        assert!(sdp_envia_video(&video_no_meio));
        assert!(!sdp_envia_video(&video_sem_trilha));
    }
}

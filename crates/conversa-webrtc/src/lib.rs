//! A mídia da chamada (≈ `:core:webrtc` do Kotlin): a *trait* `MidiaChamada`, o
//! `ClienteWhipWhep`, o `DetectorDeFala` e a `MidiaWebRtc` sobre a libwebrtc da LiveKit (ADR 0004,
//! protótipo P3). Usa o `conversa-dados`; do Aylis, só o `aylis-media`, para o `FrameSink` (doc 07
//! §2). Entra na Etapa 6 do `TODO.md`.

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}

# I4 — Build real do Iron nesta máquina e a libwebrtc da LiveKit para Rust

## 1. Build real (2026-11-08)

- Máquina: Windows 11 Pro 10.0.22621; Rust **1.99.0** stable `x86_64-pc-windows-msvc` (o Iron pede `rust-version = 1.88`, edição 2024).
- Onde: worktree `C:\Users\danie\Desktop\GIT\iron-conversa` (branch `iron-conversa`, do `db6f961`), criada para as mudanças do Conversa no Iron (decisão do responsável).
- Comando: `cargo build -p ola_nome` (exemplo `examples/OlaNome`, renderizador Direct2D).
- Resultado: **sucesso em 2 min 16 s**, do zero (inclui baixar e compilar as dependências); `target/` com **1,4 GB**; `target/debug/ola_nome.exe` com **12,6 MB** em debug (o Iron anuncia ~2 MB em release com Direct2D, `docs/medidas.md`).
- Espaço livre no C: depois do build: 25,9 GB (antes: 27,7 GB).
- Perfil de desenvolvimento do workspace do Iron: dependências otimizadas (`opt-level = 2`) e sem depuração; o código do Iron com `opt-level = 1` (`Cargo.toml` da raiz do Iron). O app do Conversa deve copiar esse perfil para a tela acompanhar o monitor no debug.

## 2. libwebrtc da LiveKit para Rust (pesquisa de 2026-11-08)

Fontes: <https://github.com/livekit/rust-sdks>, <https://docs.rs/libwebrtc/latest/libwebrtc/>, <https://docs.rs/crate/livekit/0.7.45/source/src/platform_audio/mod.rs>, notas de versão em <https://releases.sh/livekit/livekit-rust-sdks/highlights>.

- **Versões:** `libwebrtc` 0.4.0 e `livekit` 0.10.1 (2026-11-04); `libwebrtc` depende de `webrtc-sys` ^0.3.53. As notas de versão citam a atualização do `webrtc-sys` para a libwebrtc **m144** (não confirmado na página do crate).
- **Uso sem o servidor da LiveKit:** o crate `libwebrtc` expõe `PeerConnectionFactory` (`IceServer`, `RtcConfiguration`, `IceTransportsType`), `PeerConnection` (`OfferOptions`, `AnswerOptions`, `OnTrack`, `OnDataChannel`), `rtp_transceiver`, `data_channel` e não depende de `livekit-protocol`/`livekit-signaling`: a sinalização pode ser própria (WHIP/WHEP por HTTP). Métodos exatos (criar oferta, `add_transceiver`, política `relay`) **não conferidos** — protótipo da Etapa 0.
- **Áudio do sistema com AEC:** o `PlatformAudio` do crate `livekit` usa o *Audio Device Module* do WebRTC ("WASAPI" no Windows) e tem `set_echo_cancellation`, `set_noise_suppression`, `set_auto_gain_control` (com o APM em software quando não há o do hardware). Fica no crate `livekit`, não no `libwebrtc`: conferir no protótipo se dá para usá-lo sem o resto do SDK. O Zed (editor) relatou ter perdido microfone e AEC quando tirou a libwebrtc no Windows GNU — o alvo do Conversa é **MSVC**.
- **Captura de tela/janela:** `desktop_capturer` (`DesktopCapturer`, `CaptureSource`, `DesktopCaptureSourceType`) no Windows, Linux e macOS.
- **Codecs:** o `build.rs` mostra codificadores H264/H265/AV1 por hardware (VAAPI, NVIDIA, Jetson); VP8/VP9/Opus vêm da libwebrtc (conhecimento geral; conferir no protótipo que o SDP oferece **H264 ou VP9** — o MediaMTX só grava esses — e Opus).
- **Binário:** o `build.rs` do `webrtc-sys` baixa um pré-compilado quando não há um local (`download_webrtc()`); `LK_CUSTOM_WEBRTC` aponta para um build próprio. Plataformas: Windows (MSVC, `/std:c++20`), macOS, Linux (clang ≥ 21 para o artefato hermético), iOS, Android. Licença dos crates: Apache-2.0; a libwebrtc do Google é BSD-3 (conhecimento geral).
- **Para o Conversa:** fixar versão e SHA-256 do binário baixado (regra do Iron para ferramentas baixadas; vale também aqui), ou guardar o binário num cache próprio e apontar `LK_CUSTOM_WEBRTC`.

**Por que essa opção pesa mais no Rust do que pesava no Delphi:** no FMX, a libwebrtc nativa exigia um *shim* C e foi estimada em 8–14 semanas (ADR 0002 do FMX). Em Rust ela vem pronta como crate, com a mesma API de objetos que o app Kotlin já usa (`PeerConnectionFactory`, transceivers, `ClienteWhipWhep`, `SdpOpus`, `DetectorDeFala` em `conversa-android-kotlin/core/webrtc`), e o vídeo remoto entra no Iron pelo `FrameSink` do `VideoPlayer`.

# I3 — Iron: mídia, WebView, rede, armazenamento, notificações e licenças

Varredura de 2026-11-08 no Iron `db6f961`. Caminhos relativos à raiz do repositório do Iron. "(conhecimento geral)" marca o que não veio do código.

**Resumo:** o Iron toca e grava mídia localmente e tem navegador embutido, mas não tem WebRTC, cancelamento de eco, supressão de ruído nem captura de tela. Cliente HTTP genérico e WebSocket para a API ficam para o app.

## 1. `iron-media`

- Áudio: decodificado pelo `symphonia` 0.5 e tocado pelo `cpal` 0.18 (WASAPI) (`crates/iron-media/Cargo.toml:11-12`, `src/capture.rs:1-3`). Vídeo e câmera: Media Foundation com decodificação pelo D3D11 (`src/mf.rs:1-3, 42-70`). FFmpeg não é usado; há o gancho `register_decoder` (`src/video.rs:135-141`).

| Formato | Situação | Onde |
|---|---|---|
| MP3, AAC/M4A, WAV, FLAC, OGG Vorbis | toca | `audio.rs:39` |
| **Opus (OGG/WebM)** | **não toca**: sem decodificador Opus nas features do symphonia nem no `Cargo.lock`; a extensão `opus` está em `AUDIO_ONLY` (`components.rs:30`), mas cai no symphonia e dá "codec de áudio não suportado" | `audio.rs:78-80` |
| **WebM** | o symphonia não tem o demuxer MKV; no `VideoPlayer` vai para o Media Foundation e só funciona se o Windows tiver as extensões (VP9…), sem teste no repositório | `lib.rs:27` |
| MP4 H.264 + AAC | garantido no Media Foundation | `lib.rs:27` |

- Velocidade: `VideoPlayer.rate` (fora de 1 o som fica mudo; `components.rs:243-245`); o `MediaPlayer` não tem velocidade.
- Posição e duração: `MediaPlayer::seek/position/duration` (`components.rs:143-155`) e o mesmo no `VideoPlayer` (`:488-530`).
- Só arquivo ou bytes, sem URL: `MediaSource::{File, Bytes}` (`video.rs:108-111`); o Media Foundation exige `path.exists()` (`mf.rs:159`).
- Microfone (`Microphone`, `capture::AudioInput`): `device` (`capture::input_devices()`, `capture.rs:26`); nível de pico 0–1 (`microphone.rs:38`, `capture.rs:308-311`); **gravação só em WAV PCM 16 bits**, na memória (`capture.rs:118-131, 141`); som do PC por `loopback:<saída>` (`capture.rs:12-18`).
- Câmera: `CameraView` (`camera`, `quality`, `resolution`, `mirror`, foto PNG; `camera_view.rs:292-303, 117`), quadro atual por `CameraView::frame` (`:112`); sem tela, `camera::open_camera_with` → `VideoDecoder` com quadros BGRA (`camera.rs:185`); `cameras()` (`camera.rs:141`); macOS/iOS: "ainda não" (`camera.rs:9`).
- Saída: `AudioOutput` (saídas, `on_devices_changed`; `sound.rs:18-31`); `output` dos players toca em uma ou várias saídas com volume e atraso (`output.rs:57`).
- Ganchos para um WebRTC externo: PCM de entrada por `AudioInput::tap()`/`Tap::take` (48 kHz estéreo, até 1 s; `output.rs:228-265`) e `AudioMixer::take_samples` (até 5 s; `sound.rs:357`); PCM de saída por um `AudioSource` do app em `AudioPlayer::open_on` (`audio.rs:24, 261`); **vídeo remoto por `VideoPlayer::sink` → `FrameSink::push_frame`, de qualquer thread** (`components.rs:567`, `video.rs:214`).
- Codificação: só `mf::write_mp4` (H.264 só de vídeo, 2 Mbps fixos, para arquivo; `mf.rs:593-646`).
- **Não encontrado:** codificação Opus/VP8/VP9/H.264 em fluxo; cancelamento de eco, supressão de ruído, ganho automático; captura de tela ou janela (DesktopDuplication, GraphicsCapture); WebRTC.

## 2. `iron-webview`

- O controle `WebView` descreve a página (`crates/iron-webview/src/lib.rs:34-55`); a vista é criada pelo `wry` 0.57 (WebView2 no Windows; `crates/iron-platform-winit/Cargo.toml:27,78`; `src/native.rs:186-224`).
- `url` (HTTPS) ou `html`; `eval(js)` (`lib.rs:98`; `native.rs:253-260`); página → Rust por `window.ipc.postMessage` → `on_message`, filtrado por `allowed_origins` (`lib.rs:129-137, 188-195`); `allowed_navigation` + `on_blocked`.
- O builder do wry só configura posição, visibilidade, IPC, navegação e fim de carga (`native.rs:191-206`). **Não encontrados:** `with_headers`, `with_initialization_script`, `WebContext` (pasta de dados), devtools, cookies, **`PermissionRequested`** (microfone/câmera/tela ficam com o comportamento padrão do WebView2, que costuma perguntar ao usuário — conhecimento geral).
- A página é uma janela filha sobre o controle: o Iron não desenha por cima dela; criar um WebView2 "é lento e bloqueia" (`native.rs:105-109`).
- Plataformas: Windows testado; macOS/iOS "escrito" (`docs/testes-em-dispositivos.md:21`); Linux WebKitGTK só X11; Android sem `onPermissionRequest` (`IronActivity.java:1573-1586`). O guia `docs/lottie-svg-markdown-webview.md:131-136` está desatualizado.
- O carregador do WebView2 vai ligado estaticamente (`webview2-com-sys-0.39.1/src/lib.rs:17`); precisa do **WebView2 Runtime** instalado.

## 3. Rede

- `HttpService`: **só GET**, sem cabeçalhos nem autenticação (`crates/iron-core/src/platform.rs:426-428`; `Ui::http_get` em `tasks.rs:136`), com `ureq` 3 + rustls, 4 threads, até 64 MB, User-Agent fixo (`crates/iron-platform-winit/src/http.rs:27-66`); só o mapa usa (`crates/iron-controls-charts/src/map.rs:174`). REST com POST e token: do app (`ureq` 3.5 já está no `Cargo.lock`).
- WebSocket/TLS: `tungstenite` 0.26 com rustls; na fachada, raízes webpki (`crates/iron/Cargo.toml:80`); no `iron-host`, raízes do sistema + uma CA extra (`crates/iron-host/src/transport.rs:61-92`; o `iron-host` é só binário). `iron::backend::connect_backend` (`crates/iron/src/backend.rs:47`) fala o protocolo do Iron, não serve de cliente de chat.
- Dados de API: não há componente REST; o `ClientDataSet` carrega JSON (`load_json`, `append_json`, `load_columns`; `crates/iron-data/src/json.rs:125-141`) e o delta sai por `delta_to_json` (`:97`).

## 4. Armazenamento local

- **Não encontrados:** SQLite (só num teste em Python), componente de configuração, DPAPI, Credential Manager, keyring. Diretriz do Iron: "nada de banco no frontend" — vale para os componentes, não para o código do app.
- Pastas: `app_data_dir(app)` → `%LOCALAPPDATA%\<app>` (`crates/iron-controls-base/src/recorder.rs:29`); `placements.json` (`crates/iron-platform-winit/src/placements.rs:3-31`).
- Segredos do próprio Iron em **JSON sem cifra** em `%LOCALAPPDATA%\iron` (`crates/iron-tools/src/devkeys.rs:30-61`, `mcp.rs:64,78`, `packages.rs:8`).

## 5. Notificações

- Local: `Notification` (`crates/iron-controls-base/src/system.rs:799-856`) pelo `ToastNotificationManager`; registra o AppUserModelID em `HKCU` (`crates/iron-platform-winit/src/notify.rs:1-66`); clique só com o processo vivo (sem ativador COM).
- Remoto: `PushNotifications` (FCM, APNs, Web Push, WNS, UnifiedPush; `docs/push.md`); no Windows é WNS e exige MSIX (`windows_push.rs:23,70`; `push.md:52`); nunca recebeu no Windows.
- `PushTrigger`, `WakeAppAction`, `NotifyAction` montam o "tocando", feitos "sem áudio nem vídeo" (`AJUSTES-PENDENTES.md:243-252`); falta o toque no desktop.

## 6. Anexos e figurinhas

- `DocViewer` (`crates/iron-docview/src/lib.rs:5-10`): PDF (hayro), XLSX/XLS/ODS/CSV, DOCX/ODT só com o texto; abre só por `file` (`viewer.rs:135-145`): o anexo baixado vai para um arquivo antes.
- `Markdown`: CommonMark com tabelas, `on_link`, imagens só do projeto.
- `Lottie`: Lottie JSON (`load_json`, `crates/iron-vector/src/controls.rs:112`), 55 emojis animados Noto (CC BY 4.0); sem texto, imagens, efeitos, expressões; `.tgs` não encontrado.
- `Svg`: sem texto, filtros nem `clipPath`.
- Úteis: `ChatView`, `ChatBubble`, `Waveform`, `RecordButton`, `LevelMeter`, `EmojiPicker`, `Uploader` (o envio é do app), `MediaCard`.

## 7. Dependências e licenças

- `deny.toml:30-49` do Iron: só licenças permissivas + MPL-2.0 (GPL/LGPL não passam); `sources` (`:59-62`) só crates.io (dependência por git recusada). Vale para o repositório do Iron; o app tem a política dele.
- Conferidas: windows, ureq, tungstenite, rustls, ring, skia-safe, onig, roxmltree, webview2-com-sys (MIT/Apache/ISC). Não conferidas: symphonia (provavelmente MPL-2.0), cpal, wry, hayro, calamine.
- Em tempo de execução no Windows: WebView2 Runtime; Media Foundation (falta nas edições "N" sem o Media Feature Pack — conhecimento geral); D3D11, D2D, WASAPI; runtime padrão do MSVC (sem `crt-static`).
- A fachada `iron` liga por padrão 3D, MCP, remoto etc. (`crates/iron/Cargo.toml:13`): app enxuto com `default-features = false`.

## 8. Pendências do Iron que afetam o plano

Câmera no macOS/iOS falta, no Linux não conferida; WebView no macOS nunca testado; push no Windows nunca recebeu; loopback de áudio no Android não conferido; decisão registrada de que as peças de chamada não envolvem "áudio ou vídeo nem transmissão" (`docs/historico-decisoes.md:257`).

## 9. Avaliação: de onde viria o WebRTC

1. **WebView2 com a página de chamada do web:** Chromium com a pilha WebRTC completa (AEC, NS, AGC, Opus/VP8/VP9/H.264, ICE/TURN, `getDisplayMedia`) — conhecimento geral. Faltaria no Iron: tratar o `PermissionRequested`, script/token antes da carga, pasta de dados. Limitações: controles do Iron não ficam por cima do vídeo; interface da chamada em HTML; exige rota "chamada embutida" no web.
2. **libwebrtc da LiveKit** (crates `libwebrtc`/`webrtc-sys`): pilha nativa completa, inclusive processamento de áudio e captura de tela; vídeo remoto para `FrameSink::push_frame`; WHIP/WHEP por HTTP do app. Custo: dezenas de MB; binário pré-compilado baixado no build (fixar versão e hash). Detalhe em I4.
3. **webrtc-rs ou str0m** (Rust puro): só transporte (ICE, DTLS, SRTP); codecs, AEC/NS e captura de tela viriam de fora. O maior trabalho.

Para as mensagens (REST + wss), o app usa bibliotecas próprias (ex.: `ureq`/`reqwest` e `tungstenite`/`tokio-tungstenite`) e devolve os resultados à tela por `post`.

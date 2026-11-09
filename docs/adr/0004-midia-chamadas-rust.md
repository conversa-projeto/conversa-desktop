# ADR 0004 — Pilha de mídia das chamadas no cliente desktop em Rust

- **Status:** **proposto** — a decisão depende do protótipo P3 da Etapa 0 do `TODO.md`. Substitui o ADR 0002 (mídia no cliente Delphi), que fica como histórico.
- **Data:** 2026-11-08
- **Base:** `docs/auditoria-2026-11/04-auditoria-iron.md` §3.6, `07-plano-nova-base.md` §3.7 e §6, `apoio/I3` §9, `apoio/I4` §2

## Contexto
- O Iron toca e grava mídia localmente (`iron-media`: symphonia + cpal, Media Foundation) e tem um `WebView` (wry/WebView2), mas **não tem WebRTC, cancelamento de eco, supressão de ruído nem captura de tela** (`apoio/I3` §1).
- O `iron-media` aceita quadros de vídeo vindos de fora em qualquer thread (`VideoPlayer::sink` → `FrameSink::push_frame`) e expõe o PCM de entrada e de saída (`apoio/I3` §1): dá para ligar uma pilha WebRTC externa à tela.
- O servidor exige: TURN (com `iceTransportPolicy` mandada pelo `GET /api/ice`, `relay` quando força o TURN: `conversa/src/chamadas.ts:659`); WHIP/WHEP em `<base>/webrtc/call-<chamada>-u-<usuario>`; vídeo **H264 ou VP9** para gravar; áudio Opus.
- O app Kotlin resolveu a mídia com a libwebrtc (`io.github.webrtc-sdk`) em `core/webrtc` (`FabricaWebRtc`, `ClienteWhipWhep`, `SdpOpus`, `DetectorDeFala`, `MidiaWebRtc`). Em Rust existe a libwebrtc da LiveKit como crate (`libwebrtc` 0.4.0, `webrtc-sys`), com a mesma API de objetos (`apoio/I4` §2).

## Opções

| Opção | Resumo | Esforço (ordem de grandeza) |
|---|---|---|
| **A — libwebrtc da LiveKit** | Crates `libwebrtc`/`webrtc-sys` (Apache-2.0; libwebrtc do Google, BSD-3); sinalização própria WHIP/WHEP pelo `reqwest`; áudio pelo *Audio Device Module* (WASAPI) com AEC/NS/AGC; tela pelo `desktop_capturer`; vídeo no `FrameSink`. Porte direto do `core/webrtc` do Kotlin | 3–6 semanas |
| B — WebView2 com o módulo de chamada do web | Form de chamada com o `WebView` do Iron numa rota "chamada embutida" do web; ponte `postMessage` ↔ Rust; precisa da IR-24 (permissões, script antes da carga, pasta de dados) e da rota no web | 2–4 semanas + IR-24 + rota no web |
| C — webrtc-rs ou str0m | Só transporte; codecs, AEC/NS e captura viriam de fora | 16–30+ semanas (descartada) |

## Decisão (proposta)
**Prototipar a opção A primeiro.** Se ela atender aos critérios abaixo, adotá-la; senão, prototipar a B. A C fica descartada. Em qualquer caso, a mídia fica atrás da *trait* `MidiaChamada` (`conversa-webrtc`) e o `GerenciadorChamadas` (`conversa-chamada`) não muda.

**Critérios do protótipo P3 (todos obrigatórios):**
1. áudio nos dois sentidos entre o desktop e o web, em redes diferentes, pelo TURN;
2. com alto-falante, **sem eco** para o outro lado (AEC do ADM funcionando sem o resto do SDK da LiveKit, ou com o crate `livekit` só para o áudio);
3. vídeo da câmera nos dois sentidos, o remoto num `FrameSink` do Iron; tela só por ação explícita;
4. a gravação aparece no MediaMTX (H264 ou VP9 + Opus);
5. o binário da libwebrtc é obtido com versão e SHA-256 fixos (ou de um cache próprio por `LK_CUSTOM_WEBRTC`), e as licenças passam no `cargo deny`;
6. o tamanho do instalador e o tempo de build ficam registrados (o disco desta máquina é curto).

**Licença do que vem dentro do binário (2026-11-09, registro `2026-11-09-10`):** o `cargo deny` passa nos crates (Apache-2.0), mas o binário pré-compilado (`webrtc-a545de4`, `ffmpeg_branding = "Chrome"`, `rtc_use_h264 = true`) traz o **FFmpeg** (LGPL, o decodificador H.264) e o **OpenH264** (BSD-2), entre os 26 componentes do `LICENSE.md` dele. O responsável aceitou a exceção à regra "nada de GPL/LGPL ligado ao app" ("Ok, prossiga, pode fazer", resposta à pergunta que tinha "aceitar" como primeira opção), com estas condições:
- o app continua MIT e de código aberto, com o build reproduzível pelo README (quem recebe o instalador pode religar a libwebrtc, como pede a LGPL);
- o `LICENSE.md` do binário vai nos avisos de terceiros do "Sobre" e do instalador (TODO 9.5);
- antes do primeiro instalador publicado, rever as patentes do H.264 (o OpenH264 compilado do código não traz a licença de patentes do binário da Cisco) e a alternativa de uma libwebrtc própria sem H.264 (VP9 + Opus, que o MediaMTX também grava; só em CI: `depot_tools`, ~30 GB).

## Consequências (se A for aceita)
- A interface da chamada é 100% Iron, com controles por cima do vídeo (IR-25).
- O desktop e o Android passam a ter o mesmo desenho de mídia: uma correção numa ponta se copia na outra.
- O build baixa (ou lê do cache) um binário de dezenas de MB; o instalador cresce na mesma medida.
- A libwebrtc precisa ser atualizada de tempos em tempos (versão do crate da LiveKit).
- A rota "chamada embutida" no web deixa de ser necessária (era a pendência do Bloco M do FMX).

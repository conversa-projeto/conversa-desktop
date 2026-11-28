# 2026-11-28 · 01 · A mídia das chamadas ligada no app e a hora na bolha enviada

- **Fluxo:** Chamadas (etapa 6); cita "Repositório e build" (o `+crt-static`)
- **Tipo:** build | correção
- **Itens:** `TODO.md` 6.4, 6.5; CHA-01, CHA-03, CHA-04, CHA-10, CHA-11, CHA-20, CFG-06, DSK-30
- **Branch:** `iron`
- **Commits:** o deste registro

## Contexto
O responsável decidiu ligar a mídia ("Pode ligar o +crt-static", 2026-11-28): a libwebrtc da LiveKit vem com o CRT estático (`/MT`), e sem o `+crt-static` o link dá LNK2038 (registro `2026-11-26-31`). E pediu a hora e o ✓ legíveis no balão enviado, que com as cores do web (registro `2026-11-27-I0`) ficou azul `#0066CC`.

## O que foi feito
- `.cargo/config.toml`: `[target.x86_64-pc-windows-msvc] rustflags = ["-C", "target-feature=+crt-static"]`, para todo o workspace.
- `app/rust/Cargo.toml`: o `conversa-webrtc` com a feature `nativa`.
- `app/rust/src/main.rs`: a `MidiaWebRtc` com o `MotorLiveKit`, o `ClienteWhipWhep` (o HTTP do núcleo e `<servidor>/webrtc/` do servidor de agora), o `ConversaApi` como fonte do ICE e o runtime do núcleo, no lugar da `MidiaAusente`; o `seguir_a_qualidade` com a qualidade das Configurações.
- O binário da libwebrtc (`webrtc-a545de4`, 428 MB) estava só no `.cache` da worktree `conversa-desktop-r8-a`: copiado para o `.cache` do checkout principal (fora do git), sem baixar.
- A bolha enviada: os nomes `hora_bolha_propria`, `status_entregue_propria` (`texto_bolha_propria/65`) e `status_lida_propria` (`texto_bolha_propria`) na paleta do `app/Conversa.aylisproj`, e os 19 componentes `...Propria` do `app/forms/chat/chat.json` com eles.

## Como foi verificado
- `cargo build -p conversa` do zero com o `+crt-static`: passa (5 min 18 s); o executável tem 92 MB (debug). O app abre.
- A bateria, o clippy e o teste real de chamada (👤) ainda não rodaram.

## Pendências / próximos passos
- A captura da tela (`CapturaWebRtc`/`CapturaLiveKit`) ainda não está montada no `main.rs`; a pré-conexão segue desligada na `MidiaWebRtc` (registro `2026-11-27-A0`).
- Rodar a bateria inteira com o `+crt-static` e o `cargo deny`; conferir o instalador (sem o `vcruntime`).
- O teste real: uma chamada de voz e de vídeo com o web.

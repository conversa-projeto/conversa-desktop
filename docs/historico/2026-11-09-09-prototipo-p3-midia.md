# 2026-11-09 · 09 · Protótipo P3: libwebrtc da LiveKit, WHIP e WHEP pelo TURN

- **Fluxo:** Planejamento e documentação (cita também: Etapa 6.3 e 6.4)
- **Tipo:** código | build | decisão
- **Itens:** `TODO.md` 0.7 (e notas em 6.3 e 6.4); FC-119; ADR 0004 (opção A, decisão 7); doc 01 §9.5, §9.9 e §9.10; S41
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
A decisão 7 autorizou o protótipo da opção A do ADR 0004: os crates `libwebrtc`/`webrtc-sys` da LiveKit, que ligam uma libwebrtc pré-compilada de dezenas de MB. Antes da chamada de teste com o web (que toca como chamada real e precisa de alguém ouvindo em cada ponta), provar o que dá para provar sozinho: o binário fixo e conferido, o build no Windows, os codecs e a ida e volta pelo MediaMTX e pelo TURN do servidor de desenvolvimento, sem microfone, sem câmera e sem chamada.

## O que foi feito
- `ferramentas/prototipo-midia/` (descartável, **fora do *workspace***: `Cargo.lock` e `target/` próprios):
  - `Cargo.toml`: `libwebrtc = "=0.4.0"` (`webrtc-sys` 0.3.53, `WEBRTC_TAG` `webrtc-a545de4`) e a sinalização com a pilha do P2 (`rustls` + `ring`, `reqwest` 0.13 `rustls-no-provider`, `tokio`, `serde_json`, `futures-util`).
  - `baixar-webrtc.ps1`: baixa `webrtc-win-x64-release.zip` da release da LiveKit para `.cache\livekit-webrtc\<tag>\`, confere o SHA-256 (`862403FC…FF46146`, o *digest* publicado na release), extrai e marca; recusa uma pasta sem a marca (o `build.rs` baixaria sozinho, sem conferir). Salvo com BOM: sem ele, o PowerShell 5.1 estragava os acentos.
  - `.cargo/config.toml`: `LK_CUSTOM_WEBRTC` apontando para o cache; `+crt-static` (a libwebrtc vem com `/MT`; sem isso, LNK2038); e o contorno `-DNTDDI_WIN11_GE=0x0A000010` (o binário foi compilado com o Windows SDK 10.0.26100; com o 10.0.22621 desta máquina a ponte em C++ não compila).
  - `src/main.rs` (`codecs`: codecs, codificadores e o ADM do sistema sem abrir o microfone) e `src/loopback.rs` (tom de 440 Hz e vídeo sintético por WHIP, assistidos por WHEP, pelo TURN, em `prototipo-p3-u-<usuário>`, que não é `call-*`; estatísticas; `DELETE` das sessões). Opções de diagnóstico `--turn-host`, `--coleta` e `--politica`.
  - `LEIA.md`: como rodar, o que faz, o resultado e o que define para o `conversa-webrtc`.
- `Cargo.toml` da raiz: `exclude` também do `ferramentas/prototipo-midia` (o `--workspace` do dia a dia não baixa nem compila a libwebrtc). O `Cargo.lock` da raiz ficou como estava (o cargo tirou sozinho as entradas do tempo em que o protótipo foi membro).
- `.gitignore`: `/ferramentas/prototipo-midia/target/` e `/.cache/`.
- `TODO.md`: 0.7 marcada (abaixo) e notas do P3 na 6.3 (a coleta, `GatherOnce`, o SDP montado) e na 6.4 (o `Location`).
- Registro `2026-11-09-08`: o commit do clone limpo (`6d54795`) preenchido.

## Como foi verificado
Contra o servidor de desenvolvimento (`https://localhost`), conta `teste.android.a` (usuário 1; o primeiro login criou o dispositivo 262, reaproveitado nos seguintes). Detalhes e números no `LEIA.md`:
- **Build:** debug ~45 s; *release* do zero 83 s; exe *release* 22,9 MB (9,5 MB comprimido); `target/` de 4,5 GB em debug. `cargo clippy --all-targets -- -D warnings` e `cargo fmt --check` limpos no protótipo; `cargo deny --manifest-path ferramentas/prototipo-midia/Cargo.toml --config deny.toml check licenses bans sources` limpo.
- **Codecs:** Opus; H264, VP9, AV1, VP8 só em software (nenhum codificador por hardware). ADM do sistema: sobe sem abrir o microfone, 1 microfone e 2 alto-falantes, AEC do aparelho `true`.
- **TURN em loopback:** com `turn:localhost:3478` (o que o `/api/ice` manda para `https://localhost`) e com `127.0.0.1`, nenhum candidato em 20 s; com `--politica all`, só candidatos `host`, e o TURN por TCP com erro 701. Pelo IP da placa (`--turn-host 192.168.2.6`), candidatos `relay/udp` em ~55 ms.
- **Ida e volta (pelo IP da placa):** WHIP e WHEP `201` em 3–12 ms, conexões em 214–405 ms, par `relay/udp` até o MediaMTX (`172.30.0.20:8189`); **H264** (OpenH264 → FFmpeg) e **VP9** (libvpx) com 140–143 quadros 640×360 em 10 s, 0 perdidos; o tom de volta em **439,9–440,0 Hz**; `DELETE` → 200. Log do MediaMTX: `2 tracks (H264, Opus)` e `(VP9, Opus)`.
- **Coleta:** com o prazo de 40 s, ela só chegou a `Complete` em ~39,8 s (STUN e TURN esgotando o tempo pelas outras interfaces); com a conexão, assim que ela sobe.
- **Primeiro quadro:** ~1,0 s depois da resposta WHEP; ~2,2 s para quem entra com a publicação no ar há mais de um minuto.
- ⚠️ Nada que pareça ação real: nenhuma chamada criada, nenhum toque, nenhuma gravação (caminho fora de `call-*`), nenhuma mensagem; o microfone e a câmera não foram abertos.

## Decisões
- **Binário pelo cache próprio** (`LK_CUSTOM_WEBRTC` + `baixar-webrtc.ps1` com o SHA-256), não pelo download do `build.rs`, que não confere nada.
- **Protótipo fora do *workspace***, para o build do dia a dia não pagar a libwebrtc; no app, ela entra só no `conversa-webrtc`.
- **`GatherOnce`** e **SDP montado com os candidatos** (a 0.4.0 não expõe o `local_description`), sem *fork* do `webrtc-sys`.
- A **licença do binário** (FFmpeg LGPL e OpenH264 dentro dele) e o **TURN fora do loopback no desenvolvimento** ficam para o responsável (abaixo).

## Pendências / próximos passos
- ⛔ **Licença:** o `LICENSE.md` do binário lista 26 componentes, entre eles o FFmpeg (decodificador H.264; `ffmpeg_branding = "Chrome"`, `rtc_use_h264 = true` no `args.gn`), LGPL, contra a regra "nada de GPL/LGPL ligado ao app", e o OpenH264 (BSD-2; as patentes do H.264 não vêm com ele). Opções: aceitar (o app é MIT e de código aberto: o LGPL permite religar), compilar a libwebrtc sem H.264 (VP9 + Opus, que o MediaMTX grava; exige o `depot_tools`, ~30 GB e horas: só em CI) ou a reserva B (WebView2).
- ⛔ **Windows SDK 10.0.26100** (Visual Studio Installer, com administrador), para tirar o contorno do `NTDDI_WIN11_GE`.
- ⛔ **TURN no desenvolvimento:** servidor por um endereço da rede local, com o certificado do mkcert cobrindo esse nome (mexe no repositório do servidor).
- ⚠️ 👤 A chamada desktop ↔ web (microfone, alto-falante com AEC, câmera, `FrameSink`) e a gravação no MediaMTX: avisar o responsável antes; precisa de alguém ouvindo em cada ponta.
- Pergunta ainda aberta: criar contas `teste.windows.a/b` ou seguir com as `teste.android.*`.

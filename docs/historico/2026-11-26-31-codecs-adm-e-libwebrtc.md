# 2026-11-26 · 31 · Etapa 6.5: os codecs, o Opus, o ADM e a libwebrtc de verdade

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código e build
- **Itens:** `TODO.md` 6.5 (e o `GatherOnce` da 6.3, a fábrica única da 6.4); FC-704, FC-807; ADR 0004
- **Branch:** `lote/2026-11-26-r8-a`
- **Commits:** `641b878`; o SDP e a qualidade (`src/sdp.rs`, `src/config.rs`) foram no `bad0d8e` (o da 6.3/6.4), porque a `MidiaWebRtc` os usa; as marcas no `TODO.md` no commit do registro `-32`

## Contexto
A 0.7 parou na parte nativa: o binário da LiveKit foi compilado com o Windows SDK 10.0.26100, e o SDK da máquina antiga (10.0.22621) não compilava a ponte em C++ do `webrtc-sys` (o P3 tinha um contorno, `-DNTDDI_WIN11_GE=0x0A000010`). **O SDK 10.0.26100 está instalado nesta máquina** (`C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0`, o único): conferir se compila e, se compilar, ligar a mídia de verdade atrás da *trait*.

## O que foi feito
### O SDP e a qualidade (no commit da 6.3/6.4)
- **`crates/conversa-webrtc/src/sdp.rs` (novo):** o `ordenar_gravaveis` (H264 e VP9 primeiro, o resto na ordem: o MediaMTX não grava o VP8), o `com_opus_estereo` (o `SdpOpus.kt`: `stereo=1;sprop-stereo=1` só no `a=fmtp` do Opus, uma vez só, mantendo as quebras) e o `sdp_envia_video` (o do `MidiaWebRtc.kt`).
- **`src/config.rs` (novo):** a `ConfigDaMidia` (≈ K `ConfigChamada`): o eco, o ruído e o ganho ligados por padrão; a `QualidadeAudio` com o Opus a **32/64/128 kbps** (a "Música" estéreo); a câmera 360p/720p a 15/24 quadros e a banda. A tela que escolhe é da 8.5; até lá, o padrão do web.

### A libwebrtc (este commit)
- **`Cargo.toml` da raiz:** `libwebrtc = "=0.4.0"` e `webrtc-sys = "=0.3.53"` no `[workspace.dependencies]`, as versões do P3. **Fora do `conversa-webrtc`.**
- **`crates/conversa-webrtc/Cargo.toml`:** a feature `nativa` (`dep:libwebrtc`, `dep:webrtc-sys`), desligada por padrão: o build e os testes do dia a dia **não compilam nem baixam** a libwebrtc (o `Cargo.lock` tem os crates dela, por serem dependências opcionais de um membro; +29 pacotes, entre eles o `cxx`, o `webrtc-sys-build` e o que ele usa para baixar, `reqwest` 0.12 e `quinn`).
- **`.cargo/config.toml` (novo, na raiz; fora do `conversa-webrtc`):** só o `LK_CUSTOM_WEBRTC` (relativo à raiz) para o cache conferido por SHA-256 pelo `ferramentas/prototipo-midia/baixar-webrtc.ps1` (`webrtc-a545de4`, `862403FC…46146`, 109,1 MB; extraído, 537 MB em `.cache/`, fora do git). Sem ele, o `build.rs` do `webrtc-sys-build` baixaria o mesmo arquivo sem conferir nada.
- **`deny.toml` (fora do `conversa-webrtc`):** `features = ["conversa-webrtc/nativa"]` no `[graph]`: o `cargo deny check` confere sempre os crates da libwebrtc (Apache-2.0) e os do `build.rs`. O que vem dentro do binário (o FFmpeg LGPL e o OpenH264) é a exceção aceita em 2026-11-09 (ADR 0004, registro `2026-11-09-10`), que o `cargo deny` não enxerga.
- **`src/lib.rs`:** o teste `versoes_fixas_da_libwebrtc` confere o `Cargo.lock` (`libwebrtc` 0.4.0, `webrtc-sys` 0.3.53, `webrtc-sys-build` 0.3.21) e a tag e o SHA-256 do `baixar-webrtc.ps1`.
- **`src/nativa.rs` (novo; só com a feature):** o `MotorLiveKit`:
  - **uma fábrica por processo** (`OnceLock`, criada na primeira chamada e nunca trocada: a libwebrtc tem as threads e o ADM dela);
  - **o ADM do Windows (WASAPI):** a fábrica pega o ADM da plataforma (`acquire_platform_adm`), com a reprodução ligada (o áudio de quem fala sai no alto-falante, e o cancelamento de eco tem a referência do que tocou) e a **gravação desligada até abrir o microfone**. O microfone é a trilha do ADM (`create_device_audio_track`), que a ponte da LiveKit cria com o **cancelamento de eco, a supressão de ruído e o ganho automático ligados** (o APM da libwebrtc, o do Chrome; `webrtc-sys` 0.3.53, `src/peer_connection_factory.cpp`). A 0.4.0 não deixa escolher cada um: a `ConfigDaMidia` que pedir menos só vai ao registro;
  - **a conexão:** os servidores do ICE de cada conexão, o `relay` e o `GatherOnce`; os avisos ligados ao criar (os candidatos e a coleta para a `EsperaColeta`, o estado, a trilha de vídeo); a publicação só de envio (o microfone; a câmera com o `set_codec_preferences` dos graváveis); a assinatura só de recepção (o `OfferOptions` com `None`, senão a 0.4.0 a deixaria inativa);
  - **a oferta:** o `create_offer`, o Opus estéreo (na "Música" e em toda assinatura, como o Kotlin), o `set_local_description`, a espera da coleta e o SDP com os candidatos; sem candidato nenhum, a falha diz isso;
  - **os limites:** o teto do Opus (32/64/128 kbps) e, no vídeo, os quadros e a banda, no `RtpSender` depois da resposta;
  - **o registro:** o estado, os tipos dos candidatos e o tempo da coleta; o erro da libwebrtc só pelo tipo (a mensagem pode trazer uma linha do SDP); o erro de candidato com a URL do TURN, sem a credencial;
  - **a câmera:** a libwebrtc 0.4.0 da LiveKit **não captura a câmera** (só a tela, pelo `desktop_capturer`): o `abrir_camera` diz que não há câmera, e a chamada de vídeo sai só com o áudio (o *fallback* do gerenciador). A captura é da 6.18.
- **Não há DLL:** a libwebrtc é ligada estática (o `webrtc.lib` do binário); o "DLL por caminho completo" da 6.5 não se aplica.

## Como foi verificado
- **A parte nativa compila com o SDK 10.0.26100**, sem o contorno do P3: `cargo check -p conversa-webrtc --features nativa --tests` em 116 s (a ponte em C++ do `webrtc-sys` do zero, com o binário no cache).
- **E liga:** `cargo test -p conversa-webrtc --features nativa --lib nativa`, com `RUSTFLAGS=-C target-feature=+crt-static` e um target próprio (`target\nativa`, 1,5 GB), em 197 s do zero; o executável de teste tem 22 MB. Os 3 testes passam:
  - a `RtcConfiguration` com o TURN, o `relay` e o `GatherOnce`;
  - **a fábrica de verdade sobe com o ADM, sem abrir o microfone**, uma só, com o H264 primeiro depois da ordenação, o VP9 e o Opus nos codecs de envio;
  - **uma assinatura de verdade monta a oferta sem rede** (sem TURN): 20 candidatos `host`, o `recvonly`, o Opus estéreo e o `a=end-of-candidates`, com a coleta completa em menos de 0,2 s. Não fala com servidor nenhum.
- `cargo clippy -p conversa-webrtc --features nativa --all-targets -- -D warnings` e a checagem de produção (`--lib`, sem `unwrap`/`expect`/`panic`) limpos.
- `cargo deny check` (com a feature no `[graph]`): `advisories ok, bans ok, licenses ok, sources ok`.
- Unidade: o Opus a 32/64/128 kbps e só a "Música" estéreo; o padrão (o eco, o ruído e o ganho ligados, 360p a 15); os do `SdpOpusTest.kt` (2) e mais 1 (só `\n` e `OPUS` em maiúsculas); os codecs e o "a resposta manda vídeo?" do `WhipWhepTest.kt`; as versões fixas.
- As provocações e a bateria estão no registro `-32`.
- ⚠️ **Não feito:** a gravação no MediaMTX do servidor de desenvolvimento e o "sem eco com alto-falante" (6.34) pedem uma chamada real e alguém ouvindo: esperam o responsável. As linhas ficam `[ ]`.

## Decisões
- **A feature `nativa`, desligada por padrão:** a libwebrtc é um binário de 109 MB e C++ que leva 2 min para compilar; o `--workspace` do dia a dia (e as outras rodadas) não precisam dela. A lógica toda está fora da feature e é testada sempre.
- **O `+crt-static` fica fora do `.cargo/config.toml`:** a libwebrtc vem com o CRT estático (`/MT`); sem o `+crt-static`, o link dá LNK2038. Ele vale para o executável inteiro, e pôr no `.cargo/config.toml` mudaria o build de todos os crates, do app e do instalador (sem o `vcruntime` dinâmico). **Decisão do responsável** antes de levar a mídia ao app; por enquanto, só os testes da feature o usam, num target próprio.
- **O ADM com a reprodução ligada desde a fábrica:** a fábrica só nasce na primeira chamada (no `abrir_local` ou na primeira conexão), e o ADM abre a saída, não o microfone. Sem a reprodução, a LiveKit usa o dispositivo sintético e nada toca (P3).
- **A mesma trilha do ADM para o eco, o ruído e o ganho:** a 0.4.0 só expõe a trilha com os três ligados; separar pediria a fonte própria (`NativeAudioSource`) e o APM à parte (`native::apm`), com o áudio capturado por fora. Fica para a 8.5, se a tela de qualidade pedir.

## Pendências / próximos passos
- ⛔ **A mídia no app (`main.rs`):** decidir o `+crt-static` no executável (o `.cargo/config.toml` ou o `aylis-tool`), e então trocar a `MidiaAusente` pela `MidiaWebRtc` com o `MotorLiveKit` (o `conversa` com a feature `nativa` do `conversa-webrtc`). O instalador (9.x) passa a levar a libwebrtc (~22 MB no executável, pelo P3).
- **A câmera (6.18):** a libwebrtc 0.4.0 da LiveKit não a captura; a fonte própria (Media Foundation pelo `windows`, ou um crate de captura) empurra os quadros num `NativeVideoSource`. Sem IR: o vídeo remoto vai ao `FrameSink` do `aylis-media` como no P3.
- **O ADR 0004 continua "proposto":** os critérios 1–3 e 6 (áudio e vídeo com o web entre redes, sem eco, a gravação, o tamanho do instalador) são os ⚠️ 👤 que esperam o responsável. O 5 (versão e SHA-256 fixos, licenças no `cargo deny`) está cumprido aqui.
- Os testes da feature `nativa` não estão no `verificar.ps1` nem na bateria (pedem o cache e o `+crt-static`): `$env:RUSTFLAGS='-C target-feature=+crt-static'; $env:CARGO_TARGET_DIR='target\nativa'; cargo test -p conversa-webrtc --features nativa --lib nativa`.

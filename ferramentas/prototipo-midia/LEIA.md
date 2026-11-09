# Protótipo P3: mídia das chamadas (libwebrtc da LiveKit)

Etapa 0.7 do `TODO.md` (FC-119; opção A do ADR 0004, decisão 7). Programa **descartável**: prova que os crates `libwebrtc`/`webrtc-sys` da LiveKit compilam, ligam e falam com o MediaMTX do servidor de desenvolvimento como o cliente desktop vai falar. O que ele provou vai para o `conversa-webrtc` na Etapa 6 (6.3 e 6.4).

**Ainda não é a chamada:** o microfone, o alto-falante com cancelamento de eco, a câmera e a chamada com o web ficam para os testes ⚠️ 👤 da 0.7 (tocam como chamada real; precisam de uma pessoa em cada ponta).

## Como rodar

O protótipo fica **fora do *workspace*** da raiz (`exclude` no `Cargo.toml` de lá): `Cargo.lock` e `target/` próprios, e o cargo roda **de dentro desta pasta**, para valer o `.cargo/config.toml`.

```powershell
# 1. Baixa a libwebrtc pré-compilada para .cache\livekit-webrtc\ (fora do git), confere o SHA-256 e extrai
powershell -ExecutionPolicy Bypass -File ferramentas\prototipo-midia\baixar-webrtc.ps1

cd ferramentas\prototipo-midia
# 2. Codecs e dispositivos de áudio (não abre o microfone)
cargo run -- codecs

# 3. Ida e volta pelo MediaMTX (contas: docs/desenvolvimento/servidor-de-dev.md §3)
$env:CONVERSA_LOGIN = 'teste.android.a'
$env:CONVERSA_SENHA = '<senha da conta de teste>'
cargo run -- loopback --turn-host <IP da placa de rede>     # --video vp9, --segundos N

# 4. O mesmo, com o vídeo recebido numa janela do Iron (e a captura do que ela desenhou)
$env:IRON_SNAPSHOT = "$env:TEMP\p3-captura"                   # opcional: grava janelaP3.png
cargo run --release -- loopback --turn-host <IP da placa de rede> --janela
```

- `CONVERSA_SERVIDOR` (padrão `https://localhost`) e `CONVERSA_DISPOSITIVO_ID` (para reaproveitar o dispositivo; sem ele, cada login cria um no servidor) são opcionais.
- **`--turn-host` é necessário no desenvolvimento**: o `/api/ice` responde o TURN com o host do pedido (`turn:localhost:3478`), e a libwebrtc nativa não alcança o TURN em endereço de loopback (abaixo). O host trocado é só o das URLs; a credencial do TURN não depende dele.
- Diagnóstico: `--coleta N` (quanto esperar a coleta de ICE; padrão 5 s, como o web e o Android) e `--politica all|relay` (padrão: a do servidor).
- O programa nunca escreve o token, a senha, a credencial do TURN nem o SDP (que leva o `ice-pwd`).
- O Iron entra pela junção `app/.iron/sdk` (a mesma do app; README, "Como compilar"), só para leitura: `iron-core`, `iron-controls-base`, `iron-media` e `iron-platform-winit` com `d2d` e `diagnostics` (o `IRON_SNAPSHOT`, que o app só liga com a feature `dev`).
- Requisitos de build: Rust MSVC e os Build Tools do Visual Studio. O binário da LiveKit foi compilado com o **Windows SDK 10.0.26100**; com o 10.0.22621 a ponte em C++ do `webrtc-sys` não compila (`FILE_INFO_BY_HANDLE_CLASS`), e o `.cargo/config.toml` traz o contorno (`-DNTDDI_WIN11_GE=0x0A000010`) até o SDK certo ser instalado.

## O que ele faz

**`codecs`:** cria a fábrica, lista os codecs de envio e de recebimento e os codificadores de vídeo (software, hardware), e sobe o ADM do sistema **com a gravação e a reprodução desligadas** (o microfone não abre) só para contar os dispositivos e ver se o aparelho tem AEC/AGC/NS.

**`loopback`:**
1. `POST /api/login` e `GET /api/ice` (com `Bearer`; `urls` em lista ou texto; a `iceTransportPolicy` do servidor).
2. Publicação: uma `PeerConnection` com uma trilha de áudio e uma de vídeo, só envio (o MediaMTX recusa mais de uma de cada, 406). O áudio é um tom de 440 Hz (48 kHz, mono, quadros de 10 ms, `NativeAudioSource` com fila de 100 ms, que dá o ritmo); o vídeo, uma barra vermelha andando sobre um degradê cinza (640×360 I420, 15 quadros/s, `NativeVideoSource`). Codecs de vídeo na ordem do web (`preferirCodecsGravaveis`): o pedido (H264 ou VP9), o outro gravável e o resto.
3. Oferta → `set_local_description` → espera a coleta → `POST <servidor>/webrtc/prototipo-p3-u-<usuário>/whip` (`application/sdp`) → resposta → espera conectar. O caminho não começa por `call-`: o MediaMTX não grava, e nenhuma rota de chamada é usada (ninguém recebe toque nem aviso).
4. Assinatura: outra `PeerConnection` com áudio e vídeo `recvonly` (como o web), o `on_track` ligado antes da resposta, `POST …/whep` (404 = ainda não publicado: tenta de novo). As trilhas que chegam vão para `NativeVideoStream`/`NativeAudioStream`, que contam quadros e resolução, e a frequência do áudio pelas subidas por zero.
5. Estatísticas das duas conexões (codec, codificador, decodificador, perdas, o par de candidatos escolhido), `DELETE` das duas sessões pelo `Location` e fecha.

**`loopback --janela`** (`janela.rs`): o mesmo, com um form do Iron montado no código (`Form` + `VideoPlayer` com `align: client`, sem o `.ironproj`) na thread principal, e a mídia noutra thread, no runtime do tokio. Cada quadro recebido sai da `NativeVideoStream` em I420, vira BGRA pela libyuv da própria libwebrtc (`to_argb(VideoFormatType::ARGB)`, que na memória é B, G, R, A) e vai para o `FrameSink` do `VideoPlayer::sink`, que aceita qualquer thread e pede a repintura (o contorno da IR-25). A barra do vídeo sintético é vermelha para conferir a ordem dos canais. A mídia acaba e a janela fecha (pelo `Waker` do `run_with_pump`); fechar a janela antes encerra a mídia no próximo ciclo, com os `DELETE`.

A fábrica fica sem o ADM do sistema: a LiveKit usa um dispositivo de áudio sintético que puxa o áudio recebido a cada 10 ms (`synthetic_audio_device.cpp`), e nada sai no alto-falante.

## Resultado (2026-11-09, servidor de desenvolvimento em `https://localhost`, `teste.android.a`)

| Prova | Resultado |
|---|---|
| Build | debug em ~45 s ao entrarem as dependências da sinalização; *release* do zero em 83 s, com o binário no cache. Exe debug 29,4 MB; *release* **22,9 MB** (9,5 MB comprimido; o app do P1 tem 10,2 MB). `target/` de 4,5 GB em debug. Cache da libwebrtc: 537 MB (zip de 109 MB) |
| Codecs da fábrica | áudio: Opus, RED, G722, PCMU/PCMA; vídeo, envio: VP8, H264, AV1, VP9, H265; codificadores **só em software** (`[VP8, H264, AV1, VP9]`; hardware: nenhum) |
| ADM do sistema | sobe em 165–442 ms sem abrir o microfone; 1 microfone, 2 alto-falantes; AEC do aparelho `true`, AGC/NS `false` (a documentação do crate diz `false` no desktop) |
| TURN em `localhost` | **nenhum candidato** em 20 s; com `--politica all`, 20 candidatos `host` e nenhum do TURN, e o TURN por TCP com erro 701 "Failed to establish connection". Com `127.0.0.1`, o mesmo. Com o IP da placa (`192.168.2.6`), funciona. Fora daqui, um `TcpClient` do .NET chega ao coturn pelos dois endereços: a libwebrtc liga cada soquete ao IP de uma interface e deixa o loopback fora da coleta (o filtro padrão dela; a ponte da LiveKit não expõe as opções de rede da fábrica) |
| Coleta (pelo IP da placa, `relay`) | 4 candidatos `relay/udp` em **53–61 ms**; a coleta só chega a `Complete` quando a conexão sobe (os TCP do TURN são cancelados, erro 701) ou, sozinha, em **~40 s** (STUN e TURN esgotando o tempo pelas outras interfaces). Esperar a coleta inteira, como o web, custa sempre o limite de 5 s |
| WHIP / WHEP | `201 Created` em 3–12 ms; `Location` **a partir da raiz do MediaMTX** (`/prototipo-p3-u-1/whip/<id>`, sem o `/webrtc` do nginx, como o Kotlin já trata); WHEP aceito na 1ª tentativa; `DELETE` → 200 nas duas |
| Conexão | publicação e assinatura conectadas em 214–405 ms depois da resposta; par escolhido `relay/udp` (até o TURN por UDP) → `host/udp 172.30.0.20:8189` (o MediaMTX) |
| H264 | sai em `profile-level-id=42001f` pelo **OpenH264**, volta em `42e01f` pelo **FFmpeg**; 140 quadros 640×360 em 10 s, 0 perdidos, 0 congelamentos. O OpenH264 avisa uma vez, no 1º quadro, "Actual input framerate 0" |
| VP9 | `profile-id=0`, **libvpx** nos dois lados; 143 quadros, 0 perdidos |
| MediaMTX | `stream is available and online, 2 tracks (H264, Opus)` e `(VP9, Opus)`: os dois codecs que ele grava |
| Áudio | Opus; o tom volta em **439,9–440,0 Hz** com RMS 5646–5648 (enviado 5657); 0 pacotes perdidos (654 amostras ocultadas numa das rodadas, ~14 ms) |
| Primeiro quadro | ~1,0 s depois da resposta WHEP com a publicação recém-aberta; **~2,2 s** para quem entra com a publicação no ar há mais de um minuto (espera o próximo quadro-chave). Primeiro som em 0,2–0,4 s |
| Janela do Iron (`--janela`) | H264: **143 de 143** quadros entregues ao `FrameSink` em 10 s; VP9: 79 de 79 (janela fechada aos ~18 s de 30: "a janela foi fechada", `DELETE` → 200 nas duas sessões, saída 0). Todos em I420; conversão para BGRA em **0,12–0,14 ms** por quadro 640×360. Captura (`IRON_SNAPSHOT`, Direct2D, escala de 150%): 960×540, o vídeo ocupando o form, a barra em R 254 / G 0 / B 0 e o degradê de 2 a 228 de cima para baixo |
| Build com o Iron | *release* em 2 min 42 s (o Iron e a libwebrtc do zero, o binário no cache); exe **28,9 MB** (11,8 MB comprimido; sem o Iron, 22,9 MB); `target/` de 1,6 GB só em *release*. `cargo deny` limpo com os crates do Iron |

## O que isso define para o `conversa-webrtc`

- **Binário:** a tag e o SHA-256 fixos no nosso cache, com o `LK_CUSTOM_WEBRTC`; o `build.rs` do `webrtc-sys-build` baixaria o mesmo arquivo sem conferir nada. `+crt-static` para o executável inteiro (a libwebrtc vem com `/MT`; sem isso, LNK2038).
- **Coleta:** `GatherOnce` sempre (o padrão da LiveKit, `GatherContinually`, nunca chega a `Complete`); mandar a oferta 1 s depois do primeiro candidato do TURN ou na coleta completa, até 5 s (o `EsperaColeta` do Kotlin, TODO 6.3), porque a coleta inteira não termina antes da conexão.
- **SDP sem *trickle*:** a 0.4.0 só expõe o `current_local_description`, vazio até a resposta, e a oferta do `create_offer` não traz candidato; o SDP que vai ao MediaMTX é a oferta com os candidatos do `on_ice_candidate` (`sdp_com_candidatos`). A outra saída é expor o `local_description` na ponte (o C++ já existe em `peer_connection.cpp`), o que seria manter um *fork* do `webrtc-sys`.
- **Desenvolvimento:** o TURN precisa de um endereço que não seja loopback. Para o app de verdade, o caminho é o servidor de desenvolvimento por um IP da rede local, com o certificado do mkcert cobrindo esse IP. O certificado de hoje (`conversa/bin/setup-cert.bat`) cobre `localhost`, `127.0.0.1` e `192.168.2.5`, o IP antigo desta máquina: basta gerá-lo de novo com o IP atual, ou reservar o `.5` no roteador (registro `2026-11-09-10`). O `--turn-host` é só do protótipo.
- **Codecs:** H264 por software (OpenH264) basta no Windows desta máquina, e o VP9 (libvpx) é a reserva gravável; não há codificador por hardware no binário.
- **Vídeo na tela:** o `FrameSink` do Iron basta para o vídeo remoto, sem mexer no Iron: converter na thread que lê a trilha (a libyuv faz em ~0,1 ms) e empurrar; o `VideoPlayer` mostra o último quadro e repinta. Os controles por cima do vídeo e o vídeo local em miniatura continuam na IR-25. A decodificação por hardware daria quadros fora de I420 (aqui, nenhum): nesse caso, o `conversa-webrtc` converte pelo tipo concreto (`as_nv12`, `as_native`…), que o `VideoFrameBufferExt` também atende. O `to_argb` não se chama direto no `Box<dyn VideoBuffer>`: o traço que o tem é privado do crate.
- **Áudio:** sem o ADM do sistema, nada toca e nada grava; numa chamada, o ADM do sistema (`acquire_platform_adm`) com o AEC do aparelho, a conferir com alguém ouvindo.
- **Licença:** os crates são Apache-2.0 (`cargo deny` limpo), mas o binário traz o **FFmpeg** (LGPL; o decodificador H.264) e o **OpenH264** (BSD-2, sem a licença de patentes do binário da Cisco). O responsável aceitou essa exceção à regra "nada de GPL/LGPL ligado ao app" em 2026-11-09, com condições: o `LICENSE.md` do binário nos avisos de terceiros e as patentes revistas antes do primeiro instalador (ADR 0004; TODO 9.5).

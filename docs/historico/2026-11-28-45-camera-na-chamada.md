# 2026-11-28 · 45 · A câmera nas chamadas: os quadros do Media Foundation na libwebrtc

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código | teste
- **Itens:** `TODO.md` 6.18; FC-716, CHA-11, CHA-12, CHA-16; DSK-30 (a câmera escolhida); registros `2026-11-26-31`, `2026-11-28-01`, `2026-11-28-43` e `2026-11-28-44`
- **Branch:** `iron`
- **Commits:** o deste registro

## Contexto
O ensaio real (registros `-43` e `-44`) provou o áudio do microfone de verdade chegando ao web pelo TURN, mas a câmera não abria: o `MotorLiveKit::abrir_camera` devolvia `false` sempre, porque a libwebrtc 0.4.0 da LiveKit não captura a câmera (só a tela, pelo `desktop_capturer`), e o ensaio saía com o código 5. A libwebrtc aceita uma fonte de vídeo própria: a `NativeVideoSource`, com o `capture_frame` de quadros I420.

## O que foi feito
- **`crates/conversa-webrtc/src/camera.rs` (novo, puro, sempre compilado):**
  - `camera_para_abrir`: a câmera escolhida nas Configurações › Chamadas e dispositivos (DSK-30), se está ligada; senão a primeira da lista (a padrão do Windows); sem câmera, `None`;
  - `escolher_formato`: o formato nativo mais perto da qualidade (o menor tamanho que cobre a resolução pedida, ou o maior abaixo dela; os quadros que alcançam o pedido, com folga de meio quadro, os mais perto; no empate, NV12, YUY2 e os comprimidos);
  - `nv12_para_i420` e `yuy2_para_i420` (a cor do YUY2 pela média das duas linhas), com os passos de origem e de destino, a largura e a altura pares (`tamanho_par`) e nada escrito se o quadro ou o destino forem curtos.
- **`crates/conversa-webrtc/src/camera_nativa.rs` (novo; feature `nativa`, Windows):** a `CapturaDaCamera`, numa thread própria (`conversa-camera`) com o COM (MTA) e o Media Foundation dela:
  - a lista pelo `MFEnumDeviceSources` (`VIDCAP`), com o *symbolic link*, o mesmo identificador do `aylis_media::cameras` das Configurações;
  - o `IMFMediaSource` da câmera (`ActivateObject`), o `IMFSourceReader` com o `MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING` (decodifica o MJPG e converte as cores), o formato nativo escolhido e a saída em NV12 ou, se recusar, YUY2;
  - cada quadro (`ReadSample` síncrono, `ConvertToContiguousBuffer`, `Lock`) vira um `I420Buffer` e vai ao `capture_frame`, com o tempo desde o começo;
  - abrir espera o primeiro quadro (até 8 s) e devolve o erro do Windows (a mensagem e o HRESULT; para o `0xC00D3704`, a dica de outro app com a câmera ou da sessão travada ou remota);
  - parar (ou soltar) espera a thread sair e chama o `Shutdown` da fonte: a câmera é solta;
  - o registro leva o tamanho, os quadros e o tipo do formato, nunca o nome nem o identificador da câmera.
- **`crates/conversa-webrtc/src/nativa.rs`:**
  - `abrir_camera` (Windows): a câmera escolhida (o novo `MotorLiveKit::com_camera_escolhida`, lido a cada abertura), no tamanho e nos quadros da `ConfigDaMidia`; com o primeiro quadro, cria a `NativeVideoSource` e a trilha `video0` (`create_video_track`) e devolve `true`; fora do Windows continua sem câmera;
  - `camera(false)` (a câmera desligada na chamada, o "Apenas assistir") desliga a trilha, para a captura e solta a câmera; `camera(true)` volta a capturar na mesma fonte (a trilha publicada não muda);
  - `fechar_local` solta a câmera junto com o microfone;
  - a publicação já levava a trilha de vídeo quando havia (com o H264 e o VP9 primeiro, `set_codec_preferences`), e o `aplicar_limites` os quadros e a banda: nada mudou ali.
- **`crates/conversa-webrtc/Cargo.toml`:** o `windows` (o 0.62.2 que já está no `Cargo.lock`, com o `Win32_Media_MediaFoundation` e o `Win32_System_Com`) só no Windows e só com a `nativa`. Nada novo baixado; o `Cargo.lock` só ganha a aresta.
- **`app/rust/src/main.rs`:** o `MotorLiveKit` do app lê a câmera escolhida do `PerifericosRepositorio` do núcleo.
- O motor falso, a `MidiaWebRtc` e o gerenciador não mudaram.

## Como foi verificado
- Com o `CARGO_TARGET_DIR` em `%USERPROFILE%\.aylis\target-ensaio-midia`:
  - `cargo test -p conversa-webrtc -p conversa-chamada`: tudo passa (os do motor falso como antes), com os 5 novos do `camera.rs`: `abre_a_escolhida_se_esta_ligada_e_senao_a_primeira`, `o_formato_e_o_tamanho_pedido_com_os_quadros_e_o_nv12_no_empate`, `o_nv12_separa_o_u_e_o_v_e_respeita_os_passos`, `o_yuy2_tira_o_y_e_faz_a_media_da_cor_das_duas_linhas` e `o_tamanho_impar_perde_a_ultima_coluna_e_o_quadro_curto_nao_escreve`;
  - `cargo test -p conversa-webrtc --features nativa`: 26 na biblioteca (os 3 da libwebrtc de verdade também), tudo passa;
  - `cargo clippy -D warnings` do `conversa-webrtc` com e sem a `nativa`, e do `conversa` com `--all-targets`: sem aviso; `cargo fmt --check` do `conversa-webrtc` e do `conversa`: passa;
  - `cargo build -p conversa --example ensaio_de_midia`: compila.
- **Ensaio real, uma vez (autorizado pelo responsável):** `CONVERSA_LOGIN=teste.windows.a` (a senha lida da tabela por script, sem imprimir), `CONVERSA_PARA=teste.web`, `ENSAIO_SEGUNDOS=40`; chamada 7, o web não atendeu (recusou aos 30 s). **Saiu com o código 5: a câmera não abriu.**
  - a câmera achada e aberta pelo Media Foundation: `o formato da câmera largura=640 altura=480 quadros=30.0 tipo=Yuy2 formatos=10` (a "USB2.0 PC CAMERA", só até 640×480) e `a câmera da chamada abriu largura=640 altura=480 tipo=Nv12`; o Frame Server registrou a abertura e o `SetOutputType` (YUY2 640×480) com `hr=0x0`;
  - o primeiro `ReadSample` falhou: `a leitura da câmera: Falha do Hardware MFT ao iniciar streaming devido à falta de recursos de hardware. (0xC00D3704)` (`MF_E_HW_MFT_FAILED_START_STREAMING`), e a câmera foi solta (`quadros=0`);
  - no mesmo minuto, o `Kernel-Power` registrou transições da sessão por `RemoteConnection`, e o `LogonUI` estava rodando: a sessão estava travada (e em conexão remota), o caso em que o Windows não dá o fluxo da câmera local; a privacidade da câmera estava liberada (`Allow` no usuário, no computador e nos apps da área de trabalho);
  - o resto como no `-44`: `microfone: aberto`, `publicação: conectada`; no MediaMTX, `is publishing to path 'call-7-u-1'`, `stream is available and online, 1 track (Opus)` e o web lendo `1 track (Opus)`. Sem a câmera, a publicação sai só com o áudio (o *fallback*), como antes.

## Decisões
- A captura fica no `conversa-webrtc` (e não no `conversa-midia`): é dele que a `NativeVideoSource` e a trilha dependem, e o `conversa-webrtc` não depende do `conversa-midia` (doc 07 §2).
- A conversão é em Rust puro (testável sem câmera), e não pelo `yuv_helper` da libwebrtc; o leitor do Media Foundation faz o resto (o MJPG e as cores).
- Abrir espera o primeiro quadro: a câmera que abre e não manda nada (a tela travada) conta como sem câmera, e a chamada segue só com o áudio.
- Mudar a resolução ou os quadros no meio da chamada vale na próxima abertura da câmera (como já dizia o `aplicar_config`).

## Pendências / próximos passos
- **Rodar o ensaio de novo com a sessão destravada e local** (sem a conexão remota), com o mesmo comando do `-43`; esperado: `câmera: aberto`, `publicação: conectada` e, no `docker logs mediamtx --since 2m`, o `call-N-u-1` com **2 tracks (H264 ou VP9, Opus)**. Se o `0xC00D3704` voltar com a sessão destravada, conferir se outro app está com a câmera.
- O vídeo recebido na tela (o `FrameSink` do `aylis-media`) e o "Trocar câmera" no meio da chamada continuam na 6.18.

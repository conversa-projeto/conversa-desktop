# 2026-11-28 · 32 · O vídeo da câmera: segurar grava, arrastar trava

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.24 (a linha do vídeo, antes ⛔ IR-57); ANX-20; FC-426; ENV-21; IR-57 (contorno no app, sem mexer no Aylis); pedido 9 do `docs/aylis/pedidos-ao-aylis.md`
- **Branch:** `iron`
- **Commits:** (a preencher)

## Contexto
No web (`CameraModal.vue`), o "+" › Câmera tira a foto com o clique e grava o vídeo segurando o botão (`MediaRecorder`, WebM): segurar 300 ms começa, soltar para, arrastar para fora do botão trava a gravação ("Gravação travada: clique para parar") e o próximo clique para; sem a permissão de foto, o clique liga e desliga. Gravando, o tempo aparece no alto do visor, com o ponto vermelho, e o "Trocar de câmera" some. Depois, a prévia toca o vídeo, com a legenda, o "Refazer" e o "Enviar", que manda na hora o vídeo e a legenda na mesma mensagem.

No desktop, a 4.24 fez só a foto: o `CameraView` do Aylis não grava vídeo (IR-57), e a linha do vídeo ficou ⛔. Desde a `2026-11-28-01`, o app liga a libwebrtc da LiveKit, mas a câmera das chamadas é outra captura (a da mídia da chamada); a câmera do "+" continua o `CameraView`. O caminho escolhido foi gravar pelo que o app já tem, sem crate novo: os quadros que o `CameraView` já mostra e o Media Foundation do Windows, que o `aylis-media` já usa para tocar vídeo (e que já tinha o `write_mp4` de teste, com o `IMFSinkWriter`).

O formato: o web grava WebM (VP9 e Opus); o servidor decide o vídeo pela extensão do anexo (doc 01, item 80: `mp4`, `webm`, `ogg`, `mov`, `m4v`, `mkv`), e o MP4 H.264 + AAC toca no web, no Kotlin e no próprio desktop. O codificador H.264 e o AAC são os do Windows (não vão no instalador); o Windows "N" sem o *Media Feature Pack* não os tem, e aí a gravação avisa "Não foi possível gravar o vídeo.".

## O que foi feito
- **`crates/conversa-midia/src/gravador_de_video.rs` (novo):** o `GravadorDeVideo`:
  - `iniciar(destino, som)` abre a thread do codificador; o arquivo abre no primeiro quadro, no tamanho dele (o H.264 pede largura e altura pares: a coluna ou a linha ímpar sai, `tamanho_par`);
  - `quadro(QuadroDaCamera)` (na tela, a cada volta do relógio da câmera) manda o quadro por um canal de 4: o que o codificador não acompanha fica de fora, e nada se acumula na memória. O instante é o da chegada (o `quadro_em` dos testes recebe o instante). O `QuadroDaCamera` leva os pixels emprestados (`Box<dyn AsRef<[u8]> + Send>`), sem cópia na tela; BGRA ou RGBA (`OrdemDasCores`);
  - `terminar()` fecha o microfone (o `Captura::terminar` grava o WAV), lê o som, converte para mono de 48 kHz (`som_para_o_video`, a média dos canais e a interpolação linear), escreve o AAC em pedaços de 1024 amostras e fecha o arquivo (`Finalize`); devolve a duração. Sem nenhum quadro, ou com erro, o arquivo sai do disco;
  - solto sem o `terminar`, o vídeo é jogado fora: o microfone fecha na hora, e uma thread curta espera o codificador e apaga o arquivo (a tela não espera);
  - o Media Foundation (`mod mf`, só no Windows): o `IMFSinkWriter` com a trilha H.264 (2,5 Mbit/s, 30 quadros por segundo anunciados, a entrada RGB32 de cima para baixo) e, com microfone, a AAC (48 kHz, mono, 128 kbit/s, a entrada PCM de 16 bits); o `MFStartup`/`MFShutdown` num guarda (`MfLigado`) que solta depois do escritor; o `ler_mp4` (o tamanho, a duração e se há som, pelo `IMFSourceReader`, sem decodificar), para os testes. Fora do Windows, a gravação recusa.
- **`crates/conversa-midia/Cargo.toml`:** o `windows` 0.62 com o `Win32_Media_MediaFoundation` e o `Win32_System_Com` (a mesma versão e as mesmas features que o `aylis-media` já liga: nada novo no `Cargo.lock`). **`lib.rs`:** os `pub use`.
- **`app/rust/src/telas/camera/mod.rs`:**
  - o `Camera` ganhou o `gravar(ui, visor, destino)` (por padrão, recusa) e o trait `GravacaoDaCamera` (`quadro(ui, visor)` e `terminar()`; solta, joga fora);
  - o `CameraDoSistema` leva o microfone (o escolhido nas Configurações, o mesmo da gravação de voz; o `ConfigDaCamera::do_sistema(microfone)`): o `gravar` abre o microfone (sem ele, o vídeo vai sem som, como no web) e o `GravadorDeVideo`; a `GravacaoDoSistema` pega o `CameraView::frame` de agora, só se for um quadro novo (o `time` do quadro), e passa a imagem compartilhada (`PixelsDoQuadro`, sem cópia);
  - o `Obturador` (`Solto`, `Apertado { desde }`, `Gravando { travada }`) com o `apertar`, o `segurando` (os 300 ms, `SEGURAR_PARA_GRAVAR`), o `soltar`, o `sair` e o `clicar_pelo_teclado`, e a `AcaoDoObturador` (`Fotografar`, `Gravar`, `Parar`): a regra do `apertar`/`soltar`/`sair` do web;
  - o `dica_do_obturador` (os textos do web), o `nome_do_video` (`video-<ms>.mp4`) e o `mostra_a_camera` com a permissão de imagem **ou** a de vídeo.
- **`app/rust/src/telas/camera/ligacao.rs`:** a sessão com as permissões, o obturador, a gravação e o arquivo dela:
  - o apertar (só o botão principal), o andar (fora do tamanho do botão: desiste da foto ou trava) e o soltar; o clique do teclado (o Espaço, o Enter) tira a foto ou, só com o vídeo, liga e desliga; o clique do mouse é ignorado ali (`ui.click_pointer()`), porque o apertar e o soltar já trataram;
  - o `tmrGravacao` (33 ms, ligado só enquanto aperta com a permissão de vídeo ou grava): os 300 ms, o quadro de agora e o tempo (`00:05`, o `formatar_duracao`);
  - o `mostrar_o_obturador`: a dica embaixo e no botão, o botão vermelho (`Button.obturador_gravando`), o tempo com os pontos vermelhos, o "Trocar de câmera" escondido gravando;
  - parar: a câmera desliga, e o vídeo fecha fora da tela (`spawn_blocking`) e é descrito para o envio; a prévia mostra o `vidPrevia` (no lugar da imagem), que toca sozinho; o clique pausa e continua (a dica "Pausar"/"Reproduzir"); o áudio do chat para;
  - o "Refazer" solta o player e apaga o vídeo; o "Enviar" manda o vídeo e a legenda pelo `enviar_com_legenda` da 4.24 (o vídeo na ordem 1, tipo 3, e a legenda na 2);
  - fechar gravando (o "Fechar", o Esc, o chat que fecha, a janela escondida) joga o vídeo fora; a câmera que cai gravando também; a janela escondida pausa a prévia do vídeo.
- **`app/rust/src/forms/camera/camera.rs`:** os handlers novos (o `pointer_down`/`move`/`up` do botão, o `tmrGravacao_timer`, o clique e o fim do `vidPrevia`); o clique do botão vai ao `clicou`.
- **`app/forms/camera/camera.json`:** os eventos do `btnTirarFoto`; o `lytSobreOVisor` (por cima do visor, sem pegar o mouse) com o `pnlTempoGravacao` (o `ActivityIndicator` em `gravando_audio` e o `lblTempoGravacao`, no `fundo_camera/60`, o `bg-black/60` do web); o `vidPrevia` (`VideoPlayer`) na prévia; o `tmrGravacao`.
- **`app/themes/conversa-claro.json`:** o `Button.obturador_gravando` (o `gravando_audio`, o vermelho da gravação de voz, com o anel em `sobre_primaria`). Sem cor nova.
- **`app/rust/src/telas/chat/mod.rs`:** o `pode_gravar_video` (a permissão `video`) no estado do chat. **`telas/chat/ligacao.rs`:** o "Câmera" do "+" com a permissão de imagem ou de vídeo, e as duas vão ao `abrir` da câmera. **`app/rust/src/lib.rs`:** a câmera do sistema com o microfone da gravação.
- **`app/locales/pt-BR.json`:** os 6 textos novos (os do web).
- O `aylis-tool generate` refez o `app/rust/generated/` (o `camera_camera.rs`, o `ButtonStyle::ObturadorGravando`) e o `app/code-sync.json`.
- **Docs:** a IR-57 no doc 09 (o contorno do vídeo e os limites dele; o "Pronto quando" continua) e o pedido 9 do `pedidos-ao-aylis.md` (o que o Aylis poderia ter).

## Como foi verificado
- **`crates/conversa-midia/tests/video_da_camera.rs` (novo, 4, com o Media Foundation de verdade e sem câmera):** os quadros feitos no teste e o som do `MicrofoneFalso`:
  - `dois_segundos_de_quadros_e_som_dao_um_mp4_de_dois_segundos_com_som`: 60 quadros de 321×240 em 2 s e 2 s de som dão um MP4 (`ftyp`) de 320×240, com a trilha de som e ~2 s, pelo leitor do Media Foundation; o microfone fecha e o WAV sai do disco;
  - `sem_microfone_o_video_vai_sem_som`; `jogado_fora_o_video_sai_do_disco_e_o_microfone_fecha`; `sem_nenhum_quadro_nao_ha_video`.
- **`gravador_de_video.rs` (3 de unidade):** o tamanho par, os pixels RGBA em BGRA sem a coluna ímpar, o som em mono de 48 kHz.
- **`telas/camera/mod.rs` (5 novos de unidade):** o "Câmera" só com o vídeo; o nome do vídeo; o clique curto fotografa e segurar grava até soltar; arrastar trava e o próximo clique para; só com o vídeo, o clique liga e desliga; as dicas do web.
- **`app/rust/tests/camera_no_chat.rs` (4 novos sem janela, com a câmera falsa, que ganhou a `GravacaoFalsa`: conta os quadros e grava um vídeo falso no fim, que o decodificador falso do `conversa-midia` abre na prévia; nenhum teste abre a câmera de verdade):**
  - `segurar_grava_o_video_e_soltar_para_e_o_clique_curto_tira_a_foto`: o clique curto tira uma foto só; até os 300 ms não grava; depois grava, com o tempo (`00:00`, `00:01`), a dica, o botão vermelho, sem o "Trocar de câmera", e os quadros vão; soltar para, a câmera desliga, o microfone fecha e a prévia toca o `video-<ms>.mp4`, com o foco na legenda;
  - `arrastar_para_fora_trava_e_o_proximo_clique_para`: dentro do botão segue; fora, "Gravação travada: clique para parar"; soltar fora não para; o próximo clique para, sem gravar outro nem tirar foto;
  - `o_enviar_manda_o_video_e_a_legenda_na_mesma_mensagem_e_o_refazer_apaga`: o "Refazer" apaga o vídeo e liga de novo; o "Enviar" manda `[{ordem 1, tipo 3, o vídeo}, {ordem 2, tipo 1, "olha o vídeo"}]`, o anexo `video-<ms>.mp4` com a extensão `mp4`;
  - `so_com_o_video_o_clique_liga_e_desliga_e_fechar_gravando_joga_fora`: o "Câmera" aparece só com a permissão de vídeo; o clique liga e desliga, nunca foto; pelo mouse, apertar liga e soltar não para; o Esc gravando joga o vídeo fora, nada vai e nada fica no disco.
  - Os de antes seguem, com a dica nova ("Clique para tirar uma foto, segure para gravar um vídeo") e o "sem a permissão" sem a de imagem nem a de vídeo (só a de vídeo agora basta).
- **As fotos** (`fotos_da_camera`, `--ignored`): `camera-gravando.png` (o tempo `00:03` com os pontos vermelhos, o botão vermelho e a dica) e `camera-previa-video.png` (o vídeo falso na prévia, com a legenda). A primeira saiu com o botão ainda branco: a troca de cor do botão é uma transição, e a foto sem o relógio andando a pegava no começo; a foto agora pinta uma vez antes de o relógio andar.
- **Provocações: 15, e 15 pegas** (cada arquivo restaurado e o hash conferido, com a data atualizada): segurar que nunca grava; o arrastar que não trava; o soltar que para a travada; o clique do mouse que não é ignorado no `on_click` (só com o vídeo, parava na hora); parar sem desligar a câmera; o "Câmera" com as duas permissões (`&&`); a permissão de vídeo sempre desligada; a prévia do vídeo com a imagem; fechar gravando sem jogar fora (`mem::forget`); o "Trocar de câmera" à mostra gravando; o quadro que não vai ao vídeo; o relógio que não liga ao apertar; o vídeo jogado fora que fica no disco; o som que não entra no MP4; a coluna ímpar que não sai.
  - Duas não foram pegas na primeira volta e os testes ficaram mais fortes: o `&&` das permissões (o `escolher` dos testes dispara o item escondido; o `abrir_a_camera` dos testes agora confere o "Câmera" à mostra) e o arquivo jogado fora (o teste conferia antes de o codificador criar o arquivo; agora manda quadros até o arquivo existir).
- `cargo fmt`; o `clippy -D warnings` no `conversa-midia` (todos os alvos) e no `conversa` (a biblioteca e o `camera_no_chat`); o de produção (sem `unwrap`/`expect`/`panic`) nos dois. O `clippy` do `conversa` inteiro para em código de outros (`telas/chat/midia.rs`, o `redundant_closure`, e o `controles_da_chamada.rs`), de fora deste assunto.
- `cargo build -p conversa`; os testes do `conversa-midia` (todos) e os do `conversa` com o target próprio (`target-camera`). Falham, de fora deste assunto e sem passar pela câmera: o `miniatura` da chamada (de unidade), o `arrastar_para_a_pasta` (o estilo da linha da pasta), o `avisos_de_terceiros` (o `cargo deny list`), o `chat_da_chamada` e o `janela_separada` (trabalho de outros em andamento), o `compartilhar_a_tela`, o `controles_da_chamada`, o `instancia_unica`, o `status_no_chat` e o `textos_e_cores` (os textos das velocidades do vídeo e uma cor do visualizador do Office); o `codigo_no_chat` não compila (trabalho de outro); o `quadros_da_chamada` ficou parado e foi interrompido. O `detalhe_do_status` e o `pasta_aberta`, que falharam na bateria cheia, passaram sozinhos.

## Decisões
- **MP4 H.264 + AAC pelo Media Foundation, sem crate novo:** o `windows` já estava no `Cargo.lock` com as mesmas features (o `aylis-media`). O web manda WebM, mas o servidor aceita o MP4 como vídeo, e ele toca em todos os clientes.
- **Os quadros pela tela:** o `CameraView` não entrega os quadros a quem grava; o `CameraView::frame` (público) dá o quadro de agora na thread da tela, e a imagem é compartilhada (`Arc`), então o relógio de 33 ms só passa a referência. Uma câmera de 30 quadros por segundo perde alguns quadros pelo descompasso do relógio; o vídeo fica com o tempo certo (o instante da chegada).
- **O som no fim:** o `AudioInput` do `aylis-media` só entrega o som no `stop_recording` (o WAV inteiro na memória); o `Tap` tem o teto de 1 s e completa com silêncio. O som entra no arquivo depois dos quadros (o MP4 do Media Foundation não exige as trilhas intercaladas; o leitor confere a trilha e a duração).
- **O clique do mouse no botão é ignorado no `on_click`** (o `click_pointer`): o apertar e o soltar já trataram; senão, só com o vídeo, o clique que vem do soltar pararia a gravação que o apertar começou.
- **O microfone abre só ao gravar** (o web abre junto da câmera, com o `audio: true`): o microfone fica aberto o mínimo, como na gravação de voz.

## Pendências / próximos passos
- **IR-57 (o Aylis):** a gravação no próprio `CameraView` (na thread da câmera, com o som aos pedaços), no pedido 9.
- **👤 a gravação de verdade:** segurar o botão com a webcam e o microfone, soltar, ver a prévia e mandar; o vídeo chega no web e toca com o som. Passo a passo: o app com o servidor de desenvolvimento; "+" › Câmera; segurar o botão redondo 3 s falando; soltar; a prévia toca (o clique pausa); "Enviar" com uma legenda; no web, o vídeo toca com o som, com a legenda embaixo. E o arrastar para fora, que trava, e o clique que para.
- A prévia do vídeo não tem a barra do `<video controls>` do web (só o clique pausa e continua).
- O vídeo só grava no Windows (no Linux, o GStreamer; no macOS, o AVFoundation, depois).

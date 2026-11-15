# 2026-11-15 · 12 · Etapa 4.9: a gravação de voz

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.9 (as quatro primeiras linhas; a 👤 fica) e a linha da 4.19 "A gravação do microfone com a duração e a onda medidas no envio"; FC-406, FC-421; ANX-11; IR-08 (contorno); IR-56 e S55 (novas)
- **Branch:** `lote/2026-11-15-r3-a` (da `iron` em `a88095b`)
- **Commits:** _(preencher)_

## Contexto
O web grava pelo botão do microfone à direita do campo vazio (`MessageInput.vue`, só com a permissão `audio`) e pela barra que toma o lugar do campo (`BarraGravacao.vue`, `useAudioRecorder.ts`):
- apertar começa a gravar. Soltar depois de 300 ms (`HOLD_THRESHOLD_MS`) envia; o clique curto trava a barra. Sair de cima do botão segurando também trava;
- a barra tem "Descartar", "Ouvir gravação"/"Parar preview" (pausada), o ponto vermelho, o tempo, a onda, "Pausar gravação"/"Continuar gravação" e "Enviar áudio";
- o `POST /conversa/gravando` vai na hora e a cada 2,5 s enquanto a barra está aberta (também pausada);
- a gravação vai sozinha, como `audio-<ms>.webm`, e leva a `postagemRespondendo`.

O Kotlin (`core/media` `GravadorAudio.kt`; `feature/chat` `Gravacao.kt` e `GravacaoTest.kt`) grava em trechos: pausar fecha o trecho e o microfone, e o envio junta os trechos.

No Aylis, o `AudioInput` do `aylis-media` só grava WAV (IR-08), guarda tudo na memória e não pausa (IR-56, nova).

## O que foi feito
- **`crates/conversa-midia/src/gravador.rs` (novo):**
  - o microfone atrás de uma interface: o `Microfone` abre uma `Captura`, que dá o nível e termina num arquivo. Soltar a `Captura` sem terminar descarta e fecha o microfone. O `MicrofoneDoSistema` é o `AudioInput` do Aylis (o aparelho padrão), aberto só por trecho. O `SemMicrofone` sempre recusa;
  - o `GravadorAudio`: `iniciar(arquivo)`, `parar()` (a duração; o trecho sem som sai do disco), `descartar()`, `nivel()` e `gravando()`;
  - o `ler_wav` (PCM de 16 bits, pedaço por pedaço do RIFF) e o `juntar_trechos` (os trechos em ordem, num WAV mono na taxa do primeiro; recusa a lista vazia, a taxa diferente, o trecho que não abre e o resultado sem som; o destino pela metade sai);
  - o formato é o contorno da IR-08: WAV PCM de 16 bits, mono (`EXTENSAO_DA_GRAVACAO`, `MIME_DA_GRAVACAO`).
- **`crates/conversa-midia/src/gravador_falso.rs` (novo):** o `MicrofoneFalso` dos testes. Ele conta as aberturas e os fechamentos, diz se está aberto, pode falhar, dá um nível que varia e escreve um tom de 440 Hz em 8 kHz com a duração pedida. Nenhum teste abre o microfone de verdade.
- **`app/rust/src/telas/chat/gravacao.rs` (novo):** as regras e o `ControleGravacao` (K `ControleGravacao`):
  - o `ao_soltar` (a regra dos 300 ms, `SEGURAR`), o `tempo_da_gravacao` ("m:ss"), o `nome_da_gravacao` (`audio-<ms>.wav`) e o `niveis_da_onda` (gravando, os últimos 48 níveis; pausada, a gravação inteira em até 48 barras);
  - o estado: `Parada`, `Gravando { travada }` e `Pausada`;
  - a gravação abre uma pasta só dela (`gravacao-<ms>-<n>`), com um trecho por vez. Pausar fecha o trecho e o microfone; continuar abre outro. O tempo da barra soma os trechos fechados pela duração medida do arquivo e anda no relógio da tela;
  - "Ouvir gravação" junta os trechos em `ouvir.wav` e toca pelo `PlayerAudio` do app, com a chave `<conversa>:gravacao` (o chat que fecha para a prévia, como os áudios). De novo, pausa ou continua; abrindo, desiste;
  - "Enviar áudio" fecha o trecho, para o aviso e junta os trechos fora da tela (`spawn_blocking`) em `audio-<ms>.wav`. O `AnexoLocal::descrever` dá o tipo 5 e o envio da 4.19 mede a duração e a onda no `PUT /anexo`. Ficam só o arquivo final, que a fila lê. A gravação que não se junta apaga a pasta e avisa;
  - o aviso de gravando: uma tarefa no runtime que chama o `avisar_gravando` na hora e a cada 2,5 s, até o envio, o descarte ou o chat fechar;
  - o `ControleGravacao` solto (o chat fechou) descarta o trecho, fecha o microfone, para o aviso e apaga a pasta;
  - a pasta das gravações é `%LOCALAPPDATA%\Conversa\cache\gravacoes`. O app começa **sem microfone** (`ConfigDaGravacao::sem_microfone`); só o `main` põe o do sistema, pelo `conversa::usar_os_aparelhos_do_sistema` (`app/rust/src/lib.rs` e `main.rs`). Os testes põem o falso pelo `usar_na_gravacao`, e o teste que esquecer vê o "não abriu", nunca o microfone de verdade.
- **`app/rust/src/telas/chat/barra_de_gravacao.rs` (novo):** o que mexe nos componentes:
  - o `btnGravar` só aparece com o campo vazio, sem arquivo na faixa e com a permissão `audio` (o `EstadoDoChat::pode_gravar`);
  - apertar (o botão principal) começa a gravar; o soltar segue a regra dos 300 ms; sair do botão segurando trava. O soltar do mouse não vira clique (o botão já saiu da tela com a barra); o clique do teclado (Enter ou Espaço) começa já travado;
  - o microfone que não abre mostra "Não foi possível iniciar a gravação" na faixa do campo (o texto do web). A gravação que não vira arquivo, "Não foi possível salvar o áudio." (o Kotlin);
  - a barra (o `frmGravacao`, embutido no `lytBarraCampo` de cada chat aberto) toma o lugar do campo e dos botões dele. O `tmrGravacao` (100 ms) atualiza o tempo, mede o nível e mostra a prévia. O ponto pulsa gravando e fica cinza pausado. Pausada, a barra fica com a borda neutra e a onda é a barra da prévia (clicar busca). Fechada, o campo volta com o foco.
- **`app/forms/chat/gravacao.json` (novo, `frmGravacao`) e `app/rust/src/forms/chat/gravacao.rs`:** a barra e os handlers.
- **`app/forms/chat/chat.json`:** o `btnGravar` ("Gravar áudio", ícone `mic`) no `lytColunaEnviar`, depois do "Enviar". **`app/rust/src/forms/chat/chat.rs`:** o clique, o apertar, o mover e o soltar dele.
- **`app/rust/src/telas/chat/mod.rs`:** o `pode_gravar` no estado do chat; o `EnviadorDeGravacoes` (a gravação vai sozinha numa mensagem, com a postagem respondida, que sai da faixa como no web); o evento `GravacaoFalhou`. **`ligacao.rs`:** prepara a barra ao abrir o chat e mostra o botão com o campo e a permissão. **`audio.rs`:** o `player` do app aberto para a barra.
- **`app/themes/conversa-claro.json`:** os estilos `Panel.barra_gravacao`, `Panel.barra_gravacao_pausada`, `Panel.ponto_gravando`, `Panel.ponto_pausado`, `Button.descartar_gravacao` e `Button.continuar_gravacao`, com as cores da paleta (`gravando_audio`, `superficie`, `divisor`, `texto_secundario`, `danger_soft`, `erro`).
- **`app/locales/pt-BR.json`:** os 9 textos novos, os do web e o do Kotlin.
- **`app/Conversa.aylisproj`:** o `frmGravacao`. O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`.
- **`crates/conversa-midia/Cargo.toml`:** o `tempfile` só nos testes.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-56. **`08-pendencias-servidor.md`:** a S55.

## Como foi verificado
- **`crates/conversa-midia` (6 novos, no `gravador.rs`):** o gravador com o falso (abre só no `iniciar`, fecha no `parar` e no `descartar`, recusa o segundo `iniciar`, o microfone que falha); o trecho sem som sai; o `juntar_trechos` soma as durações e recusa a lista vazia e a taxa diferente; o `ler_wav` recusa o que não é PCM de 16 bits.
- **`app/rust/src/telas/chat/gravacao.rs` (5 de unidade):** a regra dos 300 ms (0,299 trava, 0,3 envia), o tempo "m:ss", o nome, as barras da onda e o app sem o `main`, que não tem microfone.
- **`app/rust/tests/gravacao_no_chat.rs` (novo, 7 sem janela e as fotos):** o chat com o servidor falso, o `MicrofoneFalso`, o `AbridorFalso` no player e o `MedidorDoSistema` de verdade no núcleo:
  - **`segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso`:** abrir o chat não abre o microfone; apertar abre e mostra a barra; o aviso vai e repete; soltar depois de 2 s envia uma mensagem só com o conteúdo tipo 5 `audio-<ms>.wav`, e o `PUT /anexo` leva a extensão `wav`, a duração 2,0 e 48 barras da onda; o microfone fecha, o aviso para e o campo volta;
  - **`o_clique_curto_trava_e_a_barra_pausa_ouve_continua_e_envia_os_trechos_juntos`:** o clique curto trava; os textos e os estilos da barra; a onda com o nível do microfone a cada tique; pausar fecha o microfone; "Ouvir gravação" toca o `ouvir.wav` ("Parar preview" abrindo e tocando, o ícone `stop`), de novo pausa; continuar para a prévia e abre o microfone de novo; o envio junta os dois trechos (a duração soma);
  - **`descartar_nao_manda_nada_e_apaga_os_trechos`;**
  - **`fechar_o_chat_gravando_fecha_o_microfone_e_nada_vai`;**
  - **`sair_de_cima_do_botao_segurando_trava_e_o_teclado_comeca_travado`;**
  - **`o_microfone_que_nao_abre_avisa_na_faixa_e_nao_fica_gravando`;**
  - **`o_botao_so_aparece_com_o_campo_vazio_e_a_permissao_de_audio`:** o texto e o arquivo na faixa trocam o botão pelo "Enviar"; sem a permissão `audio`, nem o botão nem o clique escondido abrem o microfone;
  - **`fotos_da_gravacao`** (ignorado; roda com `--ignored`): `chat-gravar.png`, `chat-gravacao.png` e `chat-gravacao-pausada.png`, no `target/fotos` comum.
- **As fotos:** a primeira da barra gravando tinha uma barra só na onda (o `advance(3.2)` dava um tique só); o teste passou a andar um tique por vez, e a onda corre como no app.
- **Provocações: 14, e 12 pegas** (cada arquivo restaurado e o hash conferido):
  - a regra dos 300 ms trocada; o segurar que não envia; sair do botão que não trava;
  - a gravação descrita como áudio comum (tipo 4); o aviso que não repete; o aviso que não para;
  - continuar que não volta a gravar; o botão sem a permissão; o microfone que não abre sem o aviso;
  - o "Descartar" que envia; a junção que fica só com o último trecho; o WAV que não é PCM de 16 bits aceito.
- Passaram duas, e as duas mudaram o código:
  - o guarda do "clique depois do soltar": no soltar, o botão já saiu da tela com a barra, e o Aylis não gera o clique. Era código morto e saiu (o `soltou_em`);
  - a onda da barra com zeros no lugar do nível: nenhum teste olhava a onda gravando. O `o_clique_curto_…` agora confere as barras a cada tique (o começo vazio, as últimas com o nível do falso). A provocação, de novo, foi pega (as 48 barras em zero).
- **O teste instável:** na primeira volta inteira, o `o_clique_curto_…` falhou uma vez: o player abre a prévia numa thread, e o teste lia os abertos na hora. Agora ele espera a prévia abrir.
- `cargo fmt`, os dois `clippy` (`-D warnings` e o de produção) no `conversa-midia` e no `conversa`, e os testes dos dois pacotes: tudo verde.
- **A linha "Teste:" 👤** (uma gravação do desktop toca no web e no Android) fica para o responsável: precisa de alguém falando no microfone e ouvindo nos outros dois.

## Decisões
- **WAV mono (IR-08):** sem gravar comprimido no Aylis, a gravação vai em WAV PCM de 16 bits, mono, na taxa do microfone (~5,8 MB por minuto em 48 kHz). O web e o Android tocam WAV. Com a IR-08, troca só o `GravadorAudio`.
- **Trechos (IR-56):** um `AudioInput` por trecho; pausar fecha o microfone (o "microfone só enquanto grava" e o Kotlin; o web deixa o `MediaRecorder` aberto pausado). Os trechos e a prévia são escritos na thread da tela (o som já está na memória: poucos milissegundos); o envio junta fora dela.
- **Sem mínimo de duração:** como o web, segurar 300 ms e soltar envia o que gravou. Só a gravação sem som não vai.
- **O aviso continua pausado:** como o web, o `POST /conversa/gravando` repete enquanto a barra está aberta. Sem o "parou" no servidor, quem recebe apaga o aviso pelo tempo (S55).
- **A gravação leva a postagem respondida**, como o web, e não leva o texto do campo (o botão só aparece com o campo vazio).
- **O tempo e a regra dos 300 ms andam no `ui.time()`:** os testes avançam o relógio da tela, sem dormir.

## Pendências / próximos passos
- **IR-08 e IR-56:** com o Aylis gravando comprimido, no disco e com pausa, saem o `juntar_trechos` e o WAV.
- **S55:** com o "parou" no servidor, o envio e o descarte avisam na hora.
- **As gravações enviadas ficam em `cache\gravacoes`** (a fila de envio e a minha otimista leem o arquivo): limpá-las com o "Limpar cache" e no fim da sessão, quando a mensagem já saiu.
- **👤 a linha "Teste:"** com o web e o Android.

## App legado (remendos opcionais)
_(nada)_

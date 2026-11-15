# 2026-11-15 · 32 · Etapa 4.7: "Copiar imagem (Ctrl+C)"

- **Fluxo:** Anexos e mídia (etapa 4); cita "Aylis (antes Iron)" (a IR-66 nova e a escrita no contorno da IR-04, no doc 09)
- **Tipo:** código
- **Itens:** `TODO.md` 4.7 ("Copiar imagem (Ctrl+C)", que era ⛔ pela IR-04, e o "Teste:" das teclas do visualizador); FC-404; ANX-04; doc 03 §7.1; IR-04 (a escrita); IR-66 (nova)
- **Branch:** `lote/2026-11-15-r4-c` (saída da `iron` em `c609854`)
- **Commits:** `b95350a` (o código, os testes e este registro); o seguinte marca o `TODO.md` e preenche este campo

## Contexto
O "Copiar imagem (Ctrl+C)" do visualizador estava ⛔ desde a 4.7 (registro `2026-11-15-01`): o `ClipboardService` do Aylis só escreve texto (IR-04), e o Ctrl+C ficava no visualizador sem fazer nada. A 4.15 (registro `2026-11-15-20`) abriu o contorno da IR-04 no `conversa-sistema`, mas só para ler. Esta rodada pediu a escrita: o `CF_DIB`/`CF_DIBV5` e, se o web e o Windows esperarem, o formato "PNG"; o Ctrl+C e o item do menu do visualizador copiam a imagem aberta.

**Como o web faz** (`361716d`):
- `utils/copiarImagem.ts`: baixa a imagem pela URL e põe na área um `ClipboardItem` com dois formatos: o `image/png` (o único formato de imagem que o navegador aceita; o que não é PNG passa pelo `canvas`) e o `text/html` com `<img src="data:...">` do arquivo original. O comentário explica o HTML: no PNG, o GIF perde a animação; pelo HTML, ele chega inteiro a quem cola HTML (o próprio Conversa, pelo `gifDoHtml`).
- `composables/useImageViewer.ts`: o Ctrl+C (`(ctrlKey || metaKey) && key === 'c'`, com o `preventDefault`) copia a imagem aberta; não vale com o vídeo. A falha é silenciosa (`// Silently fail`): sem aviso.
- `components/ImageViewerModal.vue`: o botão com o `title` "Copiar imagem (Ctrl+C)" nos controles, depois do divisor e antes do "Fechar", e o menu de contexto da imagem com o item "Copiar imagem".
- O que mais usa o `copiarImagem`: o "Copiar" do menu da bolha de uma mensagem com imagem (`MessageBubble.vue`, o `copiarMensagem`). Esse é o 7.10 do `TODO.md` (o menu da bolha): fica para lá, agora com a escrita pronta.

**O Windows:** quem cola lê o formato que entende. O Office, o Paint.NET, o navegador e a ferramenta de captura leem o "PNG" registrado (com a transparência); o Paint e os programas antigos, o `CF_DIB`; o colar do próprio app (4.15) lê o `CF_DIBV5` primeiro.

## O que foi feito
- **`crates/conversa-modelo/src/sistema.rs`:** o `ImagemParaCopiar` (os pixels em RGBA, o PNG, o arquivo original e o tipo dele; o `Debug` sem os bytes) e o `PIXELS_PARA_COPIAR_NO_MAXIMO` (64 megapixels, o mesmo limite do colar).
- **`crates/conversa-dados/src/imagens.rs`:** o `imagem_para_copiar(caminho)`, que lê o arquivo do cache e dá a imagem **inteira** (não a do visualizador, reduzida a 4096): girada pelo EXIF, o primeiro quadro do GIF, o PNG como veio quando não gira (senão, o PNG dos pixels), e o original com o tipo (PNG, JPEG, GIF, BMP). O WebP não copia (o `image` daqui não o lê). O tamanho é conferido pelo cabeçalho, antes de decodificar.
- **`crates/conversa-sistema/src/copiar_imagem.rs`** (novo): a escrita na área do Windows.
  - As funções puras que montam os bytes: `dibv5_da_imagem` (o `BITMAPV5HEADER` de 32 bits, as máscaras BGRA e a do alfa, sRGB, de baixo para cima), `dib_da_imagem` (o `BITMAPINFOHEADER` de 24 bits, cada linha completada até 4 bytes, a transparência pintada sobre o branco) e `html_da_imagem` (o "HTML Format": o cabeçalho com as posições em bytes e o `<img>` com o original num `data:`).
  - O `no_windows::escrever`: monta os bytes **antes** de abrir a área (ela fica com o app o menor tempo possível); abre a área com uma janela só de mensagens como dona (sem dona, o `SetClipboardData` falha depois do `EmptyClipboard`), com até 5 tentativas de 10 ms se outro programa a segura; esvazia; e põe o "PNG", o `CF_DIBV5`, o `CF_DIB` e o "HTML Format", nessa ordem. Cada formato vai num `GlobalAlloc` que passa a ser do sistema; o que não entra é solto. Basta um formato entrar: a falha dos outros vai ao registro, sem o conteúdo.
- **`crates/conversa-sistema/src/area_de_transferencia.rs`:** o *trait* ganhou o `copiar_imagem(&ImagemParaCopiar)`; a área do Windows chama o `copiar_imagem.rs`. A documentação do módulo deixou de dizer "só lê".
- **`crates/conversa-sistema/Cargo.toml`:** o `base64` (o do *workspace*), para o `data:` do HTML.
- **`crates/conversa-testes/src/area_falsa.rs`:** a `AreaFalsa` guarda as imagens copiadas (`copiadas()`), passa a ter a imagem para colar (como a do Windows) e pode recusar as próximas cópias (`recusar_copias`, a área presa por outro programa).
- **`app/forms/visualizador/visualizador.json`:**
  - o botão `btnCopiar` (o ícone `material:content_copy`, a dica "Copiar imagem (Ctrl+C)") nos controles, depois do divisor e antes do "Fechar", como no web; o `pnlControles` foi de 212 a 248 de largura;
  - o menu `pmnImagem` com o item "Copiar imagem" (o atalho Ctrl+C à direita), ligado pelo `popup_menu` do palco (`lytPalco`): o clique direito na imagem (e no fundo) o abre.
- **`app/rust/src/forms/visualizador/visualizador.rs`:** o Ctrl+C do `form_key_down` copia (o `key === 'c'` do web: com o Shift, não; o Ctrl+Alt é o AltGr); o `btnCopiar_click`, o `pmnImagem_popup` (o item só habilitado com a imagem que pode ser copiada), o `mniCopiarImagem_click` e o `pmnImagem_close` (o contorno da IR-66, abaixo).
- **`app/rust/src/telas/visualizador/ligacao.rs`:** o `copiar_a_imagem` (a origem da imagem à mostra; o download da 4.5, que sai do cache, ou o arquivo da minha otimista; o `imagem_para_copiar` e a escrita fora da tela, no `spawn_blocking`; o registro diz se copiou, sem o conteúdo) e o `pode_copiar` (a imagem com origem que não falhou; a que ainda carrega também, como o web, que copia pela URL). O `posicionar` habilita o botão.
- **`app/rust/src/telas/chat/colar.rs`:** o `area(ui)` ficou `pub(crate)`: o visualizador escreve na mesma área que o colar lê.
- **`app/locales/pt-BR.json`:** "Copiar imagem" e "Copiar imagem (Ctrl+C)", os textos do web.
- **`app/rust/generated/`, `app/code-sync.json`, `app/assets/icons/material.txt`:** o `aylis-tool generate` (os handlers novos e o ícone).
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a escrita no contorno da IR-04 e a **IR-66** nova (abaixo).

### A IR-66: o menu fechado não devolve o foco
Ao escolher o "Copiar imagem" pelo teclado no teste, as setas e o Esc do visualizador pararam: o foco da janela ficou em ninguém. O `open_overlay` do `menus.rs` do Aylis põe o foco na camada do menu, e o `MenuOverlay::close` some com ela sem devolvê-lo. Vale para todo `PopupMenu` e `MainMenu`. O contorno: o `on_close` do menu do visualizador devolve o foco ao palco. Os outros menus do app (o do campo, no Esc e no clique fora, e o das conversas) ficam para quem mexer neles; a proposta e o "pronto quando" estão no doc 09.

## Como foi verificado
- **Nenhum teste escreve na área de transferência de verdade:** os do app usam a `AreaFalsa` (`colar::usar_a_area`), e os do `conversa-sistema` só chamam as funções puras. A escrita no Windows fica 👤 (linha nova na 4.7).
- **`crates/conversa-sistema/src/copiar_imagem.rs`, 4 testes de unidade:**
  - `o_dibv5_volta_pelo_colar_com_o_alfa_e_o_cabecalho_certo`: o cabeçalho de 124 bytes campo a campo (as máscaras, o sRGB, a intenção), a primeira linha guardada é a de baixo, em BGRA, e o `imagem_do_dib` do colar devolve a mesma imagem;
  - `o_dib_de_24_bits_volta_pelo_colar_com_o_enchimento_e_a_transparencia_no_branco`: o enchimento da linha e o azul com metade do alfa sobre o branco;
  - `a_imagem_vazia_errada_ou_grande_demais_nao_vai`;
  - `o_html_tem_as_posicoes_certas_e_a_imagem_original_num_data`: as quatro posições do cabeçalho apontam para o `<html>`, o fim e os marcadores do trecho, e o `data:` devolve o GIF (o que o `gifDoHtml` do web acha).
- **`crates/conversa-dados/src/imagens.rs`, 5 testes de unidade:** o JPEG (os pixels inteiros, o PNG deles e o original), o PNG que não gira (o arquivo como está, com a transparência), o GIF (o primeiro quadro e o GIF inteiro), a orientação do EXIF (um JPEG de 30 × 20 com a orientação 6 sai 20 × 30) e o WebP, o que não é imagem, o arquivo que não existe e o PNG de 9000 × 8000 (recusado pelo cabeçalho).
- **`app/rust/tests/imagens_no_chat.rs`:**
  - `copiar_imagem_pelo_ctrl_c_pelo_botao_e_pelo_menu_poe_a_imagem_inteira_na_area` (novo): o Ctrl+C copia a paisagem inteira (400 × 300, de cima para baixo: o céu em cima, o mar embaixo), com o BMP original e o PNG dos mesmos pixels, do cache (o servidor entregou uma vez só); o visualizador fica e o campo não recebe nada; o Ctrl+Shift+C não copia; o botão e o item do menu do clique direito copiam a mesma imagem, e o foco volta ao palco depois do menu; o → e o Ctrl+C copiam o retrato (300 × 400); a área presa por outro programa não copia nem avisa; a quebrada deixa o botão e o item desabilitados, e o Ctrl+C não copia; o Esc no menu fecha só o menu;
  - `a_minha_otimista_mostra_o_arquivo_do_computador_sem_download` (acrescido): o "Copiar imagem" da otimista copia o arquivo do computador, sem download;
  - `o_visualizador_abre_na_imagem_com_a_galeria_sem_as_ocultas_e_as_teclas_e_o_mouse`: o Ctrl+C (sem a área) não fecha nem vai ao campo;
  - `fotos_das_imagens`: mais a foto do menu aberto.
- **`app/rust/src/telas/visualizador/ligacao.rs`, 1 teste de unidade:** `so_copia_a_imagem_com_origem_que_nao_falhou` (nada aberto, a imagem sem origem e a que não abriu não copiam; a aberta, a que ainda carrega, a otimista e a que tem a falha de outra imagem, sim).
- **O limite:** o `a_imagem_vazia_errada_ou_grande_demais_nao_vai` passou a montar a imagem de 8192 × 8192 (cabe, justo os 64 megapixels) e a de 8193 × 8192 (não cabe), com os bytes certos: sem isso, a provocação que tira o limite passava.
- **Comandos** (o `CARGO_TARGET_DIR` comum, com os `.rs` tocados antes de cada chamada):
  - `cargo fmt -p conversa-modelo -p conversa-sistema -p conversa-testes -p conversa-dados -p conversa` e `cargo fmt --check`: limpos;
  - `cargo clippy -p conversa-modelo -p conversa-sistema -p conversa-testes -p conversa-dados -p conversa --all-targets -- -D warnings`: limpo (o `chunks_exact_to_as_chunks` pediu o `as_chunks::<4>()` nos dois laços);
  - o *clippy* de produção (`--lib --bins -- -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::todo -D clippy::unimplemented`): limpo;
  - `cargo test -p conversa-modelo -p conversa-sistema -p conversa-testes -p conversa-dados -p conversa`: **844 passaram, 0 falharam**, 32 ignorados (as fotos e os de servidor de verdade).
- **Provocações: 15 de 15 pegas** (o `provocar-lote.ps1`, que troca o trecho, roda o alvo, restaura e confere o *hash*):
  - `copiar_imagem.rs` (6): o DIBV5 em RGBA no lugar de BGRA; as linhas de cima para baixo (sem o `.rev()`); a transparência sobre o preto no DIB; a posição do trecho do HTML 2 bytes depois; o limite de pixels tirado (`<= u64::MAX`); o DIB sem o enchimento da linha;
  - `imagens.rs` (3): a cópia sem a orientação do EXIF; o limite de pixels desligado; o arquivo original sempre como o PNG;
  - `ligacao.rs` (3): o `pode_copiar` sem olhar a falha (pego no teste de unidade); o botão sempre habilitado; a otimista lendo outro arquivo (pegas no `imagens_no_chat`);
  - `visualizador.rs` (3): o item do menu sempre habilitado; o Ctrl+Shift+C copiando; o `pmnImagem_close` sem devolver o foco (pegas no `imagens_no_chat`).
  - Quatro casos precisaram de outra troca, porque o PowerShell não passa ao script um argumento vazio nem as aspas de dentro (o limite, o enchimento, o PNG original e o arquivo da otimista): refeitos com trechos sem aspas, todos pegos.
- **Fotos** (`fotos_das_imagens`, com o `CONVERSA_FOTOS`), olhadas: `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop\target\fotos\lote-c-r4\depois\visualizador.png` (o botão de copiar entre o divisor e o "Fechar", com o mesmo branco dos outros) e `visualizador-menu-copiar.png` (o menu "Copiar imagem" com o "Ctrl+C" à direita, no ponto do clique, por cima da imagem).

## Decisões
- **Quatro formatos:** o "PNG" (o do web, e o que os programas novos leem com a transparência), o `CF_DIBV5` (o que o colar do app lê primeiro; o alfa como veio), o `CF_DIB` de 24 bits sobre o branco (os programas que não entendem o alfa mostrariam preto onde é transparente) e o "HTML Format" com o original (o GIF inteiro, como o web). O `CF_BITMAP` não vai: o Windows o sintetiza do DIB.
- **A imagem inteira, do arquivo:** o visualizador mostra a imagem reduzida a 4096; a cópia lê de novo o arquivo do cache, como o web baixa de novo a URL. A que ainda carrega também copia (o download é o mesmo).
- **Sem aviso, como o web:** nem a cópia feita nem a falha aparecem na tela; o registro diz qual foi, sem o conteúdo.
- **O menu do clique direito vale no palco todo** (o `popup_menu` do `lytPalco`): o web abre o menu só em cima da imagem. A imagem do palco não recebe o ponteiro (o `hit_test` dela é falso, para a roda e o arrasto chegarem ao palco), e o clique direito no fundo não faz mal: o item fica desabilitado sem imagem.
- **O botão desabilitado na que não abriu:** o web deixa o botão sempre ativo (a cópia falha calada). Aqui ele fica cinza, como o "−" no zoom mínimo.
- **O WebP não copia:** o `image` do app não o lê (a 4.7 já o manda como está ao canvas). Fica no registro, sem aviso.
- **Nenhuma IR nova para a escrita:** é o mesmo contorno da IR-04, agora nos dois sentidos.

## Pendências / próximos passos
- 👤 copiar no visualizador e colar no Paint, no Word e no web (a linha nova da 4.7).
- O "Copiar" do menu da bolha com imagem (7.10) pode usar o mesmo `imagem_para_copiar` e o `copiar_imagem`.
- A IR-66 nos outros menus do app (o `pmnCampo` no Esc e no clique fora; o `pmnConversa`).

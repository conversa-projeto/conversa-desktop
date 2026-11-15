# 2026-11-15 · 18 · Etapa 4.23: o zoom no ponto do ponteiro

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código (testes)
- **Itens:** `TODO.md` 4.23; FC-420; ANX-04 (doc 03); IR-12 (a pinça); a 4.7 (o visualizador, registro `2026-11-15-01`)
- **Branch:** `lote/2026-11-15-r3-b`
- **Commits:** `e65c877` (os testes e o registro); a marca no `TODO.md` no commit seguinte

## Contexto
O web amplia a imagem do visualizador em torno do ponteiro (o `ajustarZoomImagem` do `useImageViewer.ts`, pela roda e pela pinça do *touchpad*, que o navegador entrega como a roda com o Ctrl). O Kotlin faz o mesmo com a pinça (`ZoomImagem`, com o `ZoomImagemTest.kt`).

O zoom da roda no ponto do ponteiro já veio no visualizador da 4.7 (`frmVisualizador`): o `lytPalco_wheel` passa o ponto em relação ao meio do palco ao `Visualizador::ajustar_o_zoom`, que move a imagem para o ponto sob o ponteiro ficar parado. Faltava conferir essa parte, portar o teste do Kotlin e marcar a linha. O pedido deste lote deixa a pinça para a IR-12 (o visualizador de imagens do Aylis), com ⛔ na linha.

## O que foi feito
- **Conferido** no `app/rust/src/forms/visualizador/visualizador.rs` (`lytPalco_wheel`) e no `app/rust/src/telas/visualizador/{mod.rs,ligacao.rs}` (`relativo_ao_meio`, `ajustar_o_zoom`): a roda para cima aproxima e para baixo afasta, um passo do web por vez, com o foco no ponto do ponteiro; até 100%, a imagem volta ao meio; o + e o − e os botões usam o meio do palco. Nada mudou no código.
- **O `ZoomImagemTest.kt` portado** para os testes de unidade de `telas/visualizador/mod.rs` (o `na_tela` do Kotlin vira o `na_tela` do teste: o ponto da imagem sem zoom no palco, com a origem no meio):
  - `a_roda_no_meio_amplia_sem_deslocar` ("pinça no centro amplia sem deslocar");
  - `a_roda_fora_do_meio_mantem_o_ponto_e_de_novo_noutro_ponto_ja_ampliado` ("pinça fora do centro mantém sob os dedos o ponto que estava lá"): a cada passo, de 100% a 300% num ponto e de 300% a 1000% noutro (os passos 0,2, 0,5 e 1 do web), e de volta um passo;
  - `ate_cem_por_cento_volta_ao_meio_e_o_zoom_para_no_maximo` ("voltar a 1x volta ao centro e o zoom para em 5x"): até 100% e abaixo dele, no meio; o zoom para nos 3000% do web (o Kotlin para em 5x), e a roda no máximo não mexe a imagem.
  - **Não portado:** "arrasto não deixa a imagem ampliada sair da tela". O web não limita o arrasto (o `iniciarArrasto` só soma o movimento), e o desktop segue o web.
- **A pinça** fica ⛔ na linha (IR-12), como pede o lote. O que se viu ao conferir, para quem pegar a IR-12:
  - o web não trata a pinça: o navegador a entrega como a roda com o Ctrl, e o `zoomImagemPorRoda` a trata como a roda;
  - o `lytPalco_wheel` também não olha o Ctrl: a roda com o Ctrl amplia no ponto, como a roda. O *touchpad* de precisão do Windows costuma mandar a pinça aos programas assim (a roda com o Ctrl), e então ela já amplia no ponto dos dedos; isso só se confere num *touchpad* de verdade (👤), e nenhum teste daqui o simula;
  - o Aylis já tem o `on_gesture` (o `GestureEvent`: a escala e o centro dos dois dedos, da tela de toque e do *touchpad* do macOS), que o visualizador não usa. A pinça de dois dedos na tela de toque viria por ele (o web não tem).

## Como foi verificado
- `cargo test -p conversa --lib visualizador`: 18 passam (os 3 novos e os 15 da 4.7). `cargo test -p conversa --test imagens_no_chat`: 4 passam, 1 ignorado (a foto).
- O teste sem janela da 4.7 (`app/rust/tests/imagens_no_chat.rs`, `o_visualizador_abre_na_imagem_com_a_galeria_sem_as_ocultas_e_as_teclas_e_o_mouse`) já confere a roda de verdade, pelo `ui.wheel` no ponto a um quarto da imagem: 120% e o ponto relativo igual, e a roda para baixo de volta a 100%.
- `cargo fmt --check`, o `cargo clippy -p conversa --all-targets -- -D warnings` e o *clippy* de produção sem `unwrap`/`expect`/`panic` limpos.
- **Provocações: 9 de 9 pegas:**
  - no `Visualizador` (pelos testes de unidade): a proporção do passo invertida; o `<= 1.0` da volta ao meio trocado por `< 1.0`; o foco da vertical ignorado; o limite do zoom trocado pelo `max` (sem teto); o passo de 0,2 parando em 200% no lugar de 300%; a volta ao meio que mantém a horizontal;
  - na ligação e no form (pelo `imagens_no_chat`): o `relativo_ao_meio` sem tirar o meio do palco; a direção da roda invertida; o foco sempre no meio (0, 0).

## Decisões
- **Sem limite no arrasto**, como o web (o Kotlin limita): a matriz de paridade manda seguir o web.

## Pendências / próximos passos
- A pinça (IR-12): conferir num *touchpad* de verdade a roda com o Ctrl (👤) e, se for o caso, ligar o `on_gesture` do Aylis ao palco.

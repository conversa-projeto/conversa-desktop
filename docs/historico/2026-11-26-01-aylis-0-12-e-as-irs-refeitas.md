# 2026-11-26 · 01 · O Aylis 0.12.0 na `aylis-conversa`, com as IRs do chat refeitas

- **Fluxo:** Aylis (antes Iron); cita "Repositório e build" (o app na 0.12.0, registro `2026-11-26-02`)
- **Tipo:** código (no Aylis) | build | documentação
- **Itens:** IR-01, IR-02, IR-03, IR-06 (doc 09); `TODO.md` 3.1
- **Branch:** `iron` (este repositório); `aylis-conversa` (a worktree do Aylis), com as branches de trabalho `conversa-ir01`, `conversa-ir03` e `conversa-ir06`
- **Commits:** na `aylis-conversa`: `f64ccc9f` (IR-01 e IR-02), `fb848272` (IR-03) e o merge `942b9593`, `ca383efb` (o teste da lista do chat com a bolha de Markdown), `4efcc32b` (IR-06) e o merge `1a7b5d8a`, e o commit dos rótulos, do catálogo e da documentação (campo preenchido no commit seguinte); neste repositório, o do registro `2026-11-26-02`

## Contexto
O trabalho passou para outra máquina (o usuário `daniel-araujo`; a anterior era `danie`). Nela, o Aylis está em `C:\Users\daniel-araujo\GIT\e-rust\aylis`, na 0.12.0 (`e231c750`, 25/11), e não havia a worktree `aylis-conversa` nem a junção `app/.aylis/sdk`. O app usava a 0.2.0-beta.5 (`3255a77`) mais o commit `f71de57` da `aylis-conversa` (IR-01, IR-02, IR-03 e IR-06, registro `2026-11-15-59`), que nunca foi enviado: ele só existia na máquina antiga e se perdeu. A `main` do Aylis não tem essas APIs com nome nenhum (levantamento de 25/11, a tabela do doc 09). Pedido do responsável: "Atualize o Conversa-Desktop para a versão atual do Aylis" e "veja tudo aquilo que foi alterado desde a versão utilizada no projeto, e faça correções no nosso projeto".

## O que foi feito
- **A worktree:** `git worktree add -b aylis-conversa ../aylis-conversa e231c750` (em `C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa`), e a junção `app\.aylis\sdk` até ela (`mklink /J`). A árvore principal do Aylis não foi mexida.
- **As quatro IRs refeitas sobre a 0.12.0**, pelos registros `2026-11-13-16` a `-19` (os mesmos nomes do registro, que o app já usa), cada uma numa worktree e numa branch próprias, por três agentes ao mesmo tempo, e juntadas na `aylis-conversa`:
  - **IR-01 e IR-02** (`f64ccc9f`; `aylis-core` `ui.rs`, `component.rs`, `layout.rs`, `messages.rs`; `aylis-controls-base` `recycler.rs`; a fachada exporta `ListAnchor`, `LoadMoreAt` e `ScrollAlign`): `anchor`, `load_more_at` com o `on_load_previous`, `scroll_to(index, align, offset)`, `insert_items`, `invalidate_sizes`, `item_extent`, `scroll_offset`, `measure_items` e `measure_item(index, width)`; no núcleo, `Ui::queue_message`, `Component::free_method` e `Ui::content_height`. Diferenças do registro de 13/11: a barra é o `scroll_bar` que a 0.12.0 já tem (enum `none`/`auto`/`always`; o app trocou o `true` por `always`); o campo privado `anchor` da seleção com o Shift virou `shift_from`; o `offset` do `scroll_to` conta para dentro a partir da borda escolhida. Dos defeitos antigos, o da lista que começava vazia ainda estava lá (corrigido); o da área pelo tamanho desenhado já tinha saído. 20 + 5 + 5 testes; 30 provocações, todas pegas.
  - **IR-03** (`fb848272`; `aylis-markdown` `lib.rs`, `layout.rs`, testes `markdown.rs` e `text_height.rs`; `resources/test-inputs.json`): `auto_size` pelo `LayoutHooks::auto_height` (altura igual no Skia e no DirectWrite em cinco larguras), `selectable`, `spans` com o `on_span_click`, os estilos `Markdown.mention`/`link`/`highlight` com a variante, e a seleção que some com o foco. 22 testes; 19 provocações, todas pegas.
  - **O teste da lista do chat com a bolha** (`ca383efb`): o `a_chat_list_measures_each_bubble_by_its_text`, que esperava as duas IRs juntas. 5 provocações, todas pegas.
  - **IR-06** (`4efcc32b`; `aylis-controls-base` `memo.rs`, `memo_code.rs` e o novo `memo_chat.rs`; teste `memo_chat.rs`): a altura sem a calha dos números e o layout só quando o número de linhas muda (a 0.12.0 já tinha o resto da altura), `submit_on_enter` com o `on_submit`, `suggest_triggers` (cada caractere é um gatilho), `on_suggest`, `show_suggestions`/`Memo::suggest`, `on_suggestion_pick`, a lista `MemoSuggestions` e o `highlight_words` com o `Memo.highlight`. 8 testes do registro e os vizinhos do Memo; 44 provocações, todas pegas.
- **O que ficou comigo depois das junções:** os rótulos de `load_more_at`, `measure_items`, `selectable`, `spans`, `submit_on_enter`, `suggest_triggers` e `highlight_words` nos 12 idiomas (`crates/aylis-ide/resources/locales/properties.tsv`), o catálogo (`update-catalog`: `resources/components.json` e `crates/aylis/tests/catalog_enums.rs`), as seções "Chat" e "Campo de mensagem de chat (Memo)" em `docs/funcionamento.md`, o "Texto de chat" em `docs/lottie-svg-markdown-webview.md` e a seção "Pedidos do cliente desktop do Conversa" em `docs/ajustes-pendentes.md` (as quatro IRs, os achados e o que o app ainda contorna).

## Como foi verificado
- Os testes de cada IR na worktree dela, com uma pasta de `target` própria (abaixo), mais `aylis --test classes` e o *check* do `wasm32-unknown-unknown` nos crates mexidos; o *clippy* com `-D warnings` limpo nas linhas novas.
- Depois do `update-catalog`: `aylis-remote --test catalog` e `aylis --test catalog_enums` (resultado no registro `2026-11-26-02`).
- O app inteiro contra a `aylis-conversa` com as quatro: registro `2026-11-26-02`.
- A bateria completa "antes do commit" do Aylis (doc 09 §1: `cargo test --workspace --exclude aylis-platform-winit`, `giant_screen`, `cargo ndk`) **não** foi rodada: o responsável pediu builds só quando forem necessários. Fica pendente.

## Decisões
- Refazer as IRs no lugar de adaptar o app para viver sem elas: sem elas, o `frmChat` nem carrega (175 testes do app falhavam só por isso), e os registros de 13/11 descrevem cada parte com os testes.
- Cada IR numa worktree própria para os agentes não se atrapalharem. **Armadilha achada:** as worktrees do Aylis desta máquina dividem o `C:\Users\daniel-araujo\.aylis\target`, e cópias da mesma árvore trocam os artefatos entre si (erro falso e teste que passa sem a mudança). A partir disso, cada uma usou o `CARGO_TARGET_DIR` próprio (`target-ir01`, `-ir03`, `-ir06`, `target-conversa`).
- A `HEAD` do Aylis não está limpa no `rustfmt` nem no *clippy* com `-D warnings` (Rust 1.100): o código novo segue o estilo ao redor, sem formatar os crates inteiros.

## Pendências / próximos passos
- A bateria completa "antes do commit" do Aylis na `aylis-conversa`.
- O autor do Aylis confere a seção "Pedidos do cliente desktop do Conversa" do `ajustes-pendentes.md` e decide o que entra na `main` (o push e a junção são dele).
- A IDE instalada (0.12.0 pura) não carrega o `frmChat`, o `frmPastas` e o `frmPastaAberta`, porque não tem as propriedades das IRs. Para o designer desses forms, é preciso a IDE compilada da `aylis-conversa`.

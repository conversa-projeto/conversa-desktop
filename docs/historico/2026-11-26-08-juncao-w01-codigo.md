# 2026-11-26 · 08 · A junção da w01 da rajada (código e Markdown na bolha, 7.14)

- **Fluxo:** Repositório e build; cita "Ações sobre mensagens (etapa 7)" (o registro `2026-11-24-71`)
- **Tipo:** build | teste
- **Itens:** `TODO.md` 7.14 (as marcas continuam com o `97a891b`); IR-86 e IR-87 (doc 09)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w01`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A rajada de 2026-11-24 fez 20 branches ao mesmo tempo, uma por assunto, todas saídas da `base` (a rodada 7 juntada, que entrou na `iron` pelos registros `2026-11-26-05` a `-07`), e **sem build**: o código não foi compilado, os testes não rodaram e não houve provocação. Elas entram uma a uma, revisadas, compiladas e testadas (pedido do responsável).

## O que foi feito
- **Revisão** (2 commits, 9 arquivos): o bloco de código e o ```` ```md ```` formatado na bolha (`app/rust/src/telas/chat/mod.rs` e `ligacao.rs`), o porte do realce do Kotlin (`crates/conversa-modelo/src/destaque_codigo.rs`, pedido na linha da 7.14 e usado pelo rótulo e pelo tipo da linguagem), o `remover_blocos_de_codigo` (`texto.rs`), o teste `app/rust/tests/codigo_no_chat.rs`, o registro 71 e as IR-86/87. Nada solto.
- **O merge:** só os gerados (os nossos, refeitos pelo `aylis-tool generate`) e o detalhe das IR-86/87 no doc 09 (os dois lados) chocaram.
- **No Aylis 0.12:** compilou sem mudança.

## Como foi verificado
- `cargo build -p conversa --tests` sem erro nem aviso; `cargo test -p conversa-modelo` (198) e os testes `codigo_no_chat`, `chat`, `mensagens_do_chat`, `mencoes` e `colar` passam.
- **Provocações (as que a rajada não fez):** tirar a linguagem da cerca do bloco (sem realce) e mandar o ```` ```md ```` como código: os dois testes do `codigo_no_chat` falham; desfeitas (com a data do arquivo atualizada), passam.

## Pendências / próximos passos
- 👤 a foto `chat-codigo` (ignorada) com alguém olhando; as IR-86 e IR-87 com o autor do Aylis.

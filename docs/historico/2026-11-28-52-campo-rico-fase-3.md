# 2026-11-28 · 52 · Campo rico, fase 3: arrastar a peça para mudar a ordem

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** ENV-21, ENV-28; FC-415; IR-30
- **Branch:** `iron` (o arrasto em si está na `aylis-conversa`, no `3a4af4bf`)
- **Commits:** (preencher)

## Contexto
No web, cada peça do campo é `draggable`: arrastá-la muda a ordem dela no documento (e o arrasto de dentro do campo não vira "enviar arquivo"). O pedido deixava a fase 3 condicionada ao custo no editor.

## O que foi feito
- O custo foi baixo e o arrasto veio junto com a IR-30 (registro `2026-11-28-50`): no `Memo`, o botão apertado numa peça a seleciona; passando de 4 px, vira arrasto, com um traço na cor `primary` onde ela cai; ao soltar, o caractere da peça sai do lugar e entra no ponto solto, num passo só do desfazer, com o `on_change` (`memo_objects.rs`: `press_object`, `drag_object`, `drop_object`).
- No app, os modelos das peças deixam o mouse passar para o campo (`hit_test: false` no painel e nas partes, menos nos botões; o cabeçalho do código, `lytCabecalhoCodigoDoCampo`, também ganhou o `hit_test: false` na fase 2), então pegar a peça em qualquer lugar fora dos botões arrasta.
- O arrasto é dentro do campo, pelo mouse do Aylis: não passa pelo arrasto do sistema nem pela camada "solte para enviar" da conversa (o problema do web com o `arrastoNoCampo` não aparece aqui).

## Como foi verificado
- `app/rust/tests/envio_de_anexos.rs`, `arrastar_uma_peca_muda_a_ordem_dela_no_envio`: o texto e o PDF no campo; o PDF arrastado do meio dele até o começo da primeira linha vai para o começo do documento, e o `PUT /mensagem` leva o arquivo na ordem 1 e o texto na 2.
- No Aylis, o `clicking_selects_the_object_and_dragging_moves_it` (`crates/aylis-controls/tests/memo_objects.rs`), com o Ctrl+Z que desfaz o arrasto inteiro.
- Provocação: o `pointer_up` do `Memo` sem o `drop_object` (a peça não muda de lugar) é pego pelo teste do app.

## Decisões
- O arrasto fica no `Memo` (o componente cuida do próprio ciclo, como pede o `CLAUDE.md` do Aylis), e não no app.

## Pendências / próximos passos
- 👤 conferir o arrasto com o mouse de verdade (o limiar de 4 px e o traço de onde cai).
- O arrasto não rola o campo sozinho quando o mouse passa da borda (com o campo no `max_height`, solta-se no que está à vista).

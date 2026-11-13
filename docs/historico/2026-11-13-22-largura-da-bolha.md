# 2026-11-13 · 22 · A bolha acompanha a largura da lista

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** correção
- **Itens:** `TODO.md` 3.3 (a largura da bolha, da linha da IR-02); FC-301
- **Branch:** `iron`
- **Commits:** `8aa464f` (a correção, o teste e este registro); a marca no `TODO.md` e este campo no seguinte

## Contexto
Na 3.3 (registro `2026-11-13-21`), a largura da bolha passou a ser calculada no `on_bind`: o texto medido na fonte do rótulo, até 75% da largura das linhas. Com `wrap`, o `Label` do Aylis não tem largura automática.

Um teste da 3.3 falhou ao rodar com a 3.4 (`mensagens_do_chat.rs`): "a comprida vai até 75% da largura", com a bolha de 208 px numa linha de 736 px.

A causa está na `VirtualList` (`aylis-controls-base/src/recycler.rs`). A lista guarda a medida de cada item por largura e, quando a largura muda, **mede as linhas de novo sem chamar o `on_bind`**. A largura da bolha ficava a do momento em que a linha foi preenchida. Isso acontece em dois casos:
- as mensagens chegam antes de a lista ter a largura final (o primeiro layout). Por isso o teste só falhava às vezes;
- a janela muda de tamanho, ou o painel do grupo abre ao lado. Numa janela mais estreita, a bolha ficava **mais larga que a lista**.

## O que foi feito
- **`app/forms/chat/chat.json`:** o `on_resize` da `lstMensagens` (`lstMensagens_resize`).
- **`app/rust/src/forms/chat/chat.rs`:**
  - o `Data` guarda a largura das linhas em que as bolhas foram preenchidas;
  - o handler `lstMensagens_resize`: com outra largura de linha (`VirtualList::item_extent`), chama o `VirtualList::refresh`. Ele preenche as linhas de novo e mede outra vez, e o primeiro item à vista fica no mesmo pixel. Uma mudança só de altura não refaz nada.
- **O código gerado:** `aylis-tool generate`, com `app/code-sync.json` e `app/rust/generated/*`, seguido do `cargo fmt -p conversa`.

## Como foi verificado
- **`app/rust/tests/mensagens_do_chat.rs`:** no teste de abrir e rolar, a janela fica 300 px mais estreita e depois volta. A cada vez, a bolha comprida fica entre 60% e 75% da largura da lista.
  - Os dois testes passaram quatro vezes seguidas.
- **Provocação:** sem o `refresh` no `on_resize`, o teste falha ("com a janela de 800: a comprida … width: 528.0 … na lista … width: 496.0"). Desfeita, com a data atualizada e o hash conferido.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (139 s), junto com a 3.4 (registro `2026-11-13-23`). Passaram 667 testes e ficaram 5 ignorados (os do servidor de desenvolvimento). O `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".

## Decisões
- **O `refresh` no `on_resize` da lista, no app:** é o jeito que a IR-02 já oferece, sem mexer no Aylis. A outra saída seria a lista chamar o `on_bind` de novo quando a largura muda. Ela fica anotada como sugestão para a IR-02 (na `aylis-conversa`, que espera a autorização do responsável).

## Pendências / próximos passos
- Sugestão para a IR-02: a `VirtualList` com `measure_items` preencher de novo (`on_bind`) as linhas medidas numa largura velha, e não só medi-las. Hoje cada app que calcula algo pela largura precisa do `on_resize`.

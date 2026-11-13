# 2026-11-13 · 18 · IR-02: a `VirtualList` medindo cada item pelo modelo, na `aylis-conversa`

- **Fluxo:** Aylis (antes Iron)
- **Tipo:** código (no Aylis) | documentação
- **Itens:** IR-02 (doc 09); `TODO.md` 3.1 (IR-02) e 3.3 (a altura das bolhas)
- **Branch:** `iron`; na `aylis-conversa`, sem commit (o commit espera a autorização do responsável, doc 00 §4)
- **Commits:** (preencher) (neste repositório); na `aylis-conversa`, nenhum ainda

## Contexto
A bolha de mensagem tem altura variável: texto (o `Markdown` da IR-03), imagem, citação, reações, rodapé. Com a `VirtualList` de antes, o app teria de calcular cada altura antes de mostrar (`set_sizer` com `measure_text_wrapped`), repetindo a conta que o layout já faz. O Kotlin não precisa disso (o Compose mede cada item); o doc 09 propôs `measure_item(index, width)`: montar o modelo fora da tela, chamar o `on_bind` e devolver a altura do layout, com cache por índice e largura.

O obstáculo: no Aylis, o componente fica "ocupado" (fora do `Ui`) enquanto um método dele roda, e o `on_bind` é entregue depois que a lista volta. Um `on_bind` disparado de dentro da lista não acharia a linha: o `VirtualList::item` não acha a lista, e o `part` do acesso gerado passa pelo `invoke`, que responde "ocupado". A medida tem de vir **depois** dos handlers, com a lista livre.

## O que foi feito
Na worktree `C:\Users\danie\Desktop\GIT\aylis-conversa` (branch `aylis-conversa`), seguindo o `CLAUDE.md` do Aylis:

- `crates/aylis-core/src/ui.rs`: **`Ui::queue_message(id, mensagem)`**, uma mensagem para o componente que entra na fila dos eventos, na ordem: chega ao `message` dele depois dos handlers dos eventos agendados antes. Se a fila andar com ele ainda ocupado (um handler no meio), ela espera ele voltar. A fila virou um `enum Pending` (evento ou mensagem).
- `crates/aylis-core/src/component.rs`: **`Component::free_method(nome) -> Option<FreeMethod>`**, um método do registro que roda com o componente livre: o `Ui::invoke` chama a função no lugar do `invoke` de sempre, e ela fala com o componente por `send_message`. O padrão passa ao `inner` (a `DataRepeater`, que embrulha a lista). `FreeMethod` exportado no `lib.rs`.
- `crates/aylis-core/src/messages.rs`: a mensagem "não há como medir o item (fora da lista ou sem modelo)", em inglês e espanhol.
- `crates/aylis-controls-base/src/recycler.rs` (`VirtualList`):
  - **`measure_items`** (na lista vertical de uma coluna): o tamanho de cada item é o do modelo preenchido. Depois de preencher as linhas, o `sync` agenda a medida (`queue_message`) atrás dos `on_bind`. A medida põe na linha a largura do item e pega o `preferred_size`: com o `auto_size` do modelo, a altura do conteúdo; sem ele, a desenhada. Somam-se as margens do modelo, e a medida fica guardada por item e largura. Um item ainda não medido vale a estimativa (`item_height`, `sizes` ou o `set_sizer`);
  - a medida que chega mantém o primeiro item à vista no mesmo pixel. O item do `scroll_to` volta ao lugar pedido com a altura medida, e com `anchor: end` no fim, a lista continua no fim. As linhas que passaram a caber são preenchidas e medidas na volta seguinte;
  - `insert_items` anda as medidas com os itens. `invalidate_sizes` (o app mexeu na linha), `refresh` e o `resync` da `DataRepeater` (dados novos) e a largura nova medem as linhas à vista de novo; até lá, a medida antiga vale como estimativa, e a tela não pula;
  - **`measure_item(index, width)`** (método do registro, por `free_method`; `VirtualList::measure_item` no Rust): uma cópia escondida do modelo recebe os `bindings` e o `on_bind` (o `item` e o `part` devolvem a cópia), e depois é medida. Devolve o tamanho com as margens, guardado por item e largura (a segunda vez não chama o `on_bind`). Sem `width`, mede na largura de um item; nela, com `measure_items`, a medida já entra nas posições;
  - **defeito antigo corrigido de passagem:** o `sync` dava a cada linha os `bindings` e o `on_bind` (agendado) em seguida. Os `bindings` da linha seguinte mudam propriedades, o que faz a fila andar, e o `on_bind` da anterior era entregue com a lista ainda ocupada: o handler não achava a linha. Agora os valores de todas vão primeiro e os `on_bind` depois.
- Testes:
  - `crates/aylis-core/tests/busy.rs`: a mensagem chega depois do handler, a mensagem para um componente ocupado espera ele voltar (sem se perder nem chegar duas vezes) e o método livre devolve o que o handler fez (chamando um método do próprio componente pelo `invoke`);
  - `crates/aylis-controls/tests/virtual_list.rs`: `bindings_and_on_bind_fill_the_same_rows` (o defeito antigo), `measure_items_takes_the_height_of_the_filled_template`, `measured_lists_open_at_the_end_and_scroll_to_the_measured_item`, `inserting_at_the_top_keeps_the_measures_and_the_pixel`, `measure_item_fills_a_hidden_copy_and_keeps_the_measure_by_index_and_width` (inclusive pelo `invoke`, com o handler achando o corpo pelo `part` da própria lista), `changed_sizes_and_widths_are_measured_again` e `the_measure_takes_the_width_without_the_scroll_bar_gutter` (três peças de 128 num `FlowLayout` sem espaço: quebram em duas linhas na largura certa, 382, e caberiam numa só em 392, a largura sem descontar a calha da barra);
  - `crates/aylis-dbcontrols/tests/virtual_list.rs`: a `DataRepeater` com `measure_items` (a altura vem de um campo, pelos `bindings`), o `measure_item` chegando à lista de dentro e o registro alterado medido de novo;
  - `crates/aylis-markdown/tests/markdown.rs`: `a_chat_list_measures_each_bubble_by_its_text`, a lista do chat com a bolha de `Markdown` (`auto_size`, `spans: mention`, `selectable` desligada) e a barra de rolagem: cada linha da altura do texto pintado, encostadas, e a última no fim.
- `crates/aylis-ide/resources/locales/properties.tsv`: o rótulo de `measure_items` ("Medir os itens") nos 12 idiomas.
- `resources/components.json` (`update_catalog`), `docs/funcionamento.md` (a `VirtualList`, "Tamanho medido pelo modelo"), `docs/criar-componente.md` (o `queue_message` e o `free_method`) e as páginas da Landing que a ferramenta gerou com conteúdo novo (as outras voltaram como estavam).
- `docs/ajustes-pendentes.md` da worktree: o item da IR-02 na seção "Pedidos do cliente desktop do Conversa".
- Neste repositório: doc 09 (a IR-02 feita na worktree), `TODO.md` 3.1 e 3.3 e este registro.

## Como foi verificado
- `cargo test -p aylis-core --test busy` (5) e `--test tree` (12); `-p aylis-controls --test virtual_list` (19); `-p aylis-dbcontrols --test virtual_list` (4); `-p aylis-markdown --test markdown` (9). Depois do catálogo e das docs refeitos: `-p aylis-ide --test ide` (54), `-p aylis-remote --test catalog` e `-p aylis --test classes`.
- **Provocações** (cada parte quebrada de propósito, o teste dela rodado, o arquivo restaurado com a data atual e o mesmo hash), 21, todas pegas:
  - no núcleo: a mensagem na frente da fila, a mensagem a um componente ocupado jogada fora, o `invoke` sem o `free_method` e o `free_method` sem passar ao `inner` (a `DataRepeater`);
  - na lista: os `bindings` e o `on_bind` intercalados de novo, a medida não agendada, a medida sem prender a posição, o `scroll_to` sem voltar ao item, o alvo do `scroll_to` que nunca sai, o `insert_items` sem andar as medidas, o `invalidate_sizes`, o `refresh` e o `resync` sem medir de novo, a medida guardada sem a largura, sem as margens e sem o conteúdo (só a altura desenhada), o `item` sem a cópia do `measure_item`, o `measure_item` sem entrar nas posições e sem olhar a medida guardada;
  - a largura da medida: sem descontar a calha da barra **passou** na primeira rodada (a bolha de `Markdown` de 40 mensagens curtas tem a mesma altura em 342 e em 352). Daí o teste do `FlowLayout`, que pega essa e também uma largura 10 maior que a da linha.
- A bateria inteira do Aylis vai junto com a da IR-06, antes do pedido de commit das quatro (o `TODO.md` 3.1 tem a linha **Teste** dela).

## Decisões
- **Medir depois dos handlers, não dentro da lista:** disparar o `on_bind` na hora, com a lista ocupada, quebraria o `part` do acesso gerado (passa pelo `invoke`) e qualquer handler que chame um método da lista. A mensagem na fila dos eventos é o jeito geral, e serve para outros componentes que dependem do que os handlers fizeram.
- **`measure_items` na lista, além do `measure_item`:** o `set_sizer` não tem o `Ui`, então não chamaria o `measure_item`. Com a propriedade, a lista mede sozinha cada item que aparece, como o Compose; o `measure_item` fica para medir um item fora da tela.
- **Medida guardada por item com a largura:** guarda só a última largura de cada item. Uma medida de outra largura (ou que precisa ser refeita) vale como estimativa até a linha ser medida de novo, para a tela não pular.
- **Só na vertical de uma coluna:** a altura vem do `auto_size` do modelo. Na horizontal e na grade, os tamanhos continuam como antes.
- **O núcleo mudou** (`queue_message`, `free_method`): o doc 09 já previa o `aylis-core` na IR-02. Fica anotado para o autor do Aylis no `ajustes-pendentes.md`.

## Pendências / próximos passos
- 👤 Autorizar o commit da IR-01, da IR-03 e da IR-02 na `aylis-conversa` (pode ir junto com a IR-06).
- O autor do Aylis confirma no `ajustes-pendentes.md` (inclusive as duas peças do núcleo).
- No app (3.3 e 3.5): a lista do chat com `measure_items`, o modelo da bolha com `auto_size` e o `on_bind` preenchendo pelo `part`; `invalidate_sizes` quando a imagem de uma mensagem carrega ou chega uma reação.

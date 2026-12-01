# Alterações na `aylis-conversa`

Para o desenvolvedor do Aylis: tudo o que a branch `aylis-conversa` mudou no Aylis, para o cliente desktop do Conversa. Diz o que mudou, por que mudou e o que isso muda para quem já usa o Aylis. Levantado em 2026-11-30, só pela leitura dos diffs da worktree `C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa`. A worktree não foi alterada: sem merge, sem rebase e sem checkout.

Os números IR-nn são as pendências do app (`docs/auditoria-2026-11/09-pendencias-iron.md`). Os números de pedido são os da lista `docs/aylis/pedidos-ao-aylis.md`.

---

## 1. Resumo

- **Base:** `e231c750` ("A Landing regenerada pelo publish da 0.12.0", 2026-11-25), a **0.12.0** da `main`.
- **Branch:** `aylis-conversa`. Os commits ficaram só nesta máquina; o push é do autor do Aylis.
- **Commits:** 10 (8 de trabalho e 2 merges das branches de trabalho `conversa-ir03` e `conversa-ir06`).
- **Tamanho:** 35 arquivos, +7464 / −317 linhas (`git diff --stat e231c750..HEAD`).
- **IRs atendidas (10):** IR-01, IR-02, IR-03, IR-06, IR-30, IR-86, IR-87, IR-10, IR-142, IR-143.
- **O que precisa de atenção antes de juntar na `main`:** a `origin/main` já tem 8 commits novos. A junção tem **conflito em 6 arquivos**. O conflito que pesa é o do `Memo`: a 0.13.0 trocou o texto por um `TextBuffer` em pedaços, e os dois submódulos novos daqui usam o texto como `String`. Os detalhes estão na §4.

### Tabela das IRs

| IR | O que resolve | Commits | Crates tocados |
|---|---|---|---|
| IR-01 | `VirtualList` de chat: ancorar no fim, pedir as anteriores no começo, inserir no topo sem a tela pular, `scroll_to` com alinhamento e deslocamento, refazer as somas de um trecho | `f64ccc9f`; rótulos, catálogo e documentação em `4792104e` | `aylis-controls-base` (`recycler.rs`, `lib.rs`), `aylis` (prelude), `aylis-ide` (traduções), `resources/components.json` |
| IR-02 | Medir o item da `VirtualList` pelo próprio modelo preenchido (`measure_items`, `measure_item`) | `f64ccc9f`; teste com a IR-03 em `ca383efb`; documentação em `4792104e` | `aylis-core` (`ui.rs`, `component.rs`, `layout.rs`, `messages.rs`, `lib.rs`), `aylis-controls-base` (`recycler.rs`), testes em `aylis-controls`, `aylis-core`, `aylis-dbcontrols`, `aylis-markdown` |
| IR-03 | `Markdown` como texto da bolha: `auto_size` pela altura do texto, `selectable`, `spans` + `on_span_click`, estilos `Markdown.mention`/`link`/`highlight` | `fb848272` (merge `942b9593`); documentação em `4792104e` | `aylis-markdown` (`lib.rs`, `layout.rs`, `parse.rs`, `Cargo.toml`), `Cargo.lock`, `resources/test-inputs.json` |
| IR-06 | `Memo` como campo de mensagem: altura sem a calha, `submit_on_enter`, sugestões por gatilho (`@`), `highlight_words` | `4efcc32b` (merge `1a7b5d8a`); documentação em `4792104e` | `aylis-controls-base` (`memo.rs`, `memo_code.rs`, novo `memo_chat.rs`, `lib.rs`) |
| IR-30 | Objetos (peças) no meio do texto do `Memo` | `3a4af4bf`, teste a mais em `956cfcb4` | `aylis-controls-base` (`memo.rs`, `memo_code.rs`, `memo_chat.rs`, novo `memo_objects.rs`, `lib.rs`), catálogo, docs |
| IR-86 | Bloco de código do `Markdown` como no chat: faixa, recolher/expandir, prévia `md`/`csv`/`tsv` | `c11f0253` | `aylis-markdown` (`layout.rs`, `lib.rs`), `aylis-core` (`messages.rs`), traduções, catálogo |
| IR-87 | Realce de HTML/XML/SVG, CSS e Bash/sh | `c11f0253` | `aylis-controls-base` (`syntax.rs`) |
| IR-10 | Desenho de diagramas Mermaid (fluxograma e sequência) na prévia do bloco | `c11f0253` | `aylis-markdown` (novo `mermaid.rs`, `layout.rs`, `lib.rs`) |
| IR-142 | Cores do realce e fundo do bloco de código pelo tema; operadores do SQL com cor | `c11f0253` | `aylis-markdown` (`layout.rs`), `aylis-controls-base` (`syntax.rs`) |
| IR-143 | Pacotes de ícones de traço (`# stroke:`) e a regra par-ímpar (`# fill-rule: evenodd`) | `c11f0253` | `aylis-core` (`icons.rs`) |

### Os commits, em ordem

| Commit | Data | Pais | Assunto |
|---|---|---|---|
| `f64ccc9f` | 2026-11-25 | `e231c750` | `VirtualList` ancorada no fim e medida pelo modelo (IR-01, IR-02) |
| `fb848272` | 2026-11-25 | `e231c750` | `Markdown` como texto da bolha (IR-03) |
| `942b9593` | 2026-11-25 | `f64ccc9f` + `fb848272` | merge da IR-03 |
| `ca383efb` | 2026-11-25 | `942b9593` | o teste da lista do chat que mede cada bolha pelo texto (IR-02 com IR-03) |
| `4efcc32b` | 2026-11-25 | `e231c750` | `Memo` como campo de mensagem (IR-06) |
| `1a7b5d8a` | 2026-11-25 | `ca383efb` + `4efcc32b` | merge da IR-06 |
| `4792104e` | 2026-11-26 | `1a7b5d8a` | rótulos (12 idiomas), catálogo e documentação das IR-01, 02, 03 e 06 |
| `3a4af4bf` | 2026-11-28 | `4792104e` | objetos no meio do texto do `Memo` (IR-30) |
| `956cfcb4` | 2026-11-28 | `3a4af4bf` | teste do cursor na ponta do objeto (IR-30) |
| `c11f0253` | 2026-11-28 | `956cfcb4` | blocos de código, Mermaid, cores do realce e ícones de traço (IR-86, IR-87, IR-10, IR-142, IR-143) |

> **Uma nota sobre a origem.** As IR-01, IR-02, IR-03 e IR-06 já tinham sido feitas em 13/11 sobre a 0.2.0-beta.5, no commit `f71de57`. Esse commit se perdeu na troca de máquina e as IRs foram refeitas sobre a 0.12.0, com os mesmos nomes de API (registro do app `2026-11-26-01`). Nos documentos do app, as IR-86, IR-87 e IR-10 ainda aparecem como "sem commit e sem build" (27/11). Elas entraram no `c11f0253` em 28/11, com os testes do `aylis-markdown` passando (registro `2026-11-28-40`).

---

## 2. Por IR, em detalhe

### 2.1 IR-01: a `VirtualList` de chat (commit `f64ccc9f`)

**O problema no app.** A lista de mensagens (o chat) precisa:

- abrir no fim;
- seguir o fim quando chega mensagem e a pessoa está no fim;
- avisar perto do **topo** para buscar as mensagens antigas;
- inserir as antigas no começo **sem a tela pular**;
- rolar até uma mensagem (citação, "ir para a mensagem", pesquisa) com alinhamento e deslocamento;
- refazer a altura de um item que mudou (a imagem que carregou, a reação nova).

A `VirtualList` da 0.12.0 não ancorava no fim e só avisava "carregar mais" no fim. O `scroll_to(n)` levava o item ao topo, sem fração. Não havia como refazer as somas de um trecho só.

**Arquivos e mudanças:**

- `crates/aylis-controls-base/src/recycler.rs` (+702 / −44, o grosso da IR):
  - **Tipos novos (públicos):**
    - `pub enum ListAnchor { Start (padrão), End }`, com `PropEnum` (`"start"`, `"end"`);
    - `pub enum LoadMoreAt { End (padrão), Start, Both }`, com `PropEnum` (`"end"`, `"start"`, `"both"`);
    - `pub enum ScrollAlign { Start (padrão), Center, End }`, com `PropEnum` (`"start"`, `"center"`, `"end"`).
  - **Tipo novo (privado):** `struct Measure { width, size, fresh }`, da IR-02.
  - **Campos novos do `VirtualList`:**
    - públicos: `anchor: ListAnchor`, `load_more_at: LoadMoreAt` e `measure_items: bool` (este é da IR-02);
    - privados: `load_previous_fired`, `measured`, `measure_queued`, `measuring`, `measure_copies`, `synced`, `at_end` e `target`.
  - **Campos privados renomeados:**
    - o antigo `load_more_at: Option<usize>` (a quantidade em que o `on_load_more` já avisou) virou `load_more_fired`, para liberar o nome à propriedade pública;
    - o antigo `anchor: Option<usize>` (o começo da escolha com Shift) virou `shift_from`.
  - **Funções públicas novas no Rust:**
    - `VirtualList::scroll_to_item(ui: &mut Ui, list: ComponentId, index: usize, align: ScrollAlign, offset: f32)`;
    - `VirtualList::insert_items(ui: &mut Ui, list: ComponentId, at: usize, count: usize)`;
    - `VirtualList::invalidate_sizes(ui: &mut Ui, list: ComponentId, from: usize, count: usize)`;
    - `VirtualList::item_extent(ui: &Ui, list: ComponentId) -> f32`: a largura de cada item, sem a calha da barra (na horizontal, a altura);
    - `VirtualList::scroll_offset(ui: &Ui, list: ComponentId) -> f32`;
    - `VirtualList::measure_item(...)`, da IR-02 (§2.2).
  - **Funções públicas alteradas:**
    - `VirtualList::scroll_to(ui, list, index)` mantém a assinatura e agora chama `scroll_to_item(.., ScrollAlign::Start, 0.0)`;
    - `VirtualList::item_span` agora soma o vão do `anchor: end` (`lead`), e o começo menos o `scroll_offset` é sempre o pixel na área;
    - `VirtualList::item` também devolve a cópia do `measure_item` durante a medida (IR-02).
  - **Funções privadas novas:** `lead`, `extent`, `pin`, `settle`, `target_offset`, `note_end`, `resize_lines`, `insert`, `invalidate` e `scroll_to_target`.
  - **Mensagens internas:**
    - `ScrollTo(usize)` passou a ser `ScrollTo(usize, ScrollAlign, f32)`;
    - novas: `InsertItems(usize, usize)`, `InvalidateSizes(usize, usize)`, `MeasureRows` e `MeasureItem { index, width, step, reply }`.
  - **No registro (`properties!`):**
    - propriedades novas `anchor: ListAnchor` (Behavior), `load_more_at: LoadMoreAt` (Behavior) e `measure_items: bool` (Behavior);
    - evento novo `on_load_previous: i64`.
  - **Métodos do registro (`methods()`):**
    - `scroll_to` mudou de `(index: Int)` para `(index: Int, align: Enum(ScrollAlign), offset: Float)`, com `.types(&["", "ScrollAlign", ""], "")`;
    - novos: `insert_items(at: Int, count: Int)` e `invalidate_sizes(from: Int, count: Int)`;
    - novo, da IR-02: `measure_item(index: Int, width: Float) -> Float`.
  - **`invoke`:**
    - o `scroll_to` aceita 1 a 3 argumentos: sem `align`, ou com `Null`, vale `start`; sem `offset`, vale 0; o `offset` aceita `Float` ou `Int`;
    - `insert_items` e `invalidate_sizes` exigem dois inteiros ≥ 0, senão dão o erro `"informe o índice do item"`.
  - **`on_set`:**
    - `anchor` liga o `at_end` e faz o `sync`;
    - `scroll_bar` faz o `sync` (outra largura dos itens);
    - `measure_items` entra na lista que refaz as somas;
    - o `item_count` que cresce não zera mais as somas (só soma os novos);
    - a lista que diminui esquece as medidas além da quantidade (`measured.truncate`) e zera o `load_previous_fired`;
    - o `sync` agora roda sempre depois da primeira arrumação (`synced`), e não só com linhas já criadas.
  - **`LayoutHooks::arrange`:** soma o `lead` (os itens encostados no fim com `anchor: end`). O toque para deslizar a linha também desconta o `lead`.
  - **`wheel`, arrasto da barra e `ensure_visible`:** zeram o `target` e chamam o `note_end` (a lista ancorada só segue o fim se a pessoa parou no fim).
- `crates/aylis-controls-base/src/lib.rs`: o `pub use recycler::{…}` passa a exportar `ListAnchor`, `LoadMoreAt` e `ScrollAlign`.
- `crates/aylis/src/lib.rs` (prelude): exporta `ListAnchor`, `LoadMoreAt` e `ScrollAlign`.
- `crates/aylis/tests/catalog_enums.rs` (em `4792104e`): confere os três enums no prelude.
- `resources/components.json` (em `4792104e`, pelo `update-catalog`), nas classes `VirtualList` e `DataRepeater`:
  - entram `anchor` (`enum(ListAnchor:start|end)`), `load_more_at` (`enum(LoadMoreAt:end|start|both)`), `measure_items` (`bool`) e `on_load_previous` (`event:int`);
  - entram os métodos `scroll_to(index:int,align:enum(ScrollAlign:start|center|end),offset:float)` (`invoke:void`), `insert_items(at:int,count:int)` (`invoke:void`), `invalidate_sizes(from:int,count:int)` (`invoke:void`) e `measure_item(index:int,width:float)` (`invoke:float`);
  - **sai** `scroll_to(index:int)`.
- `crates/aylis-ide/resources/locales/properties.tsv` (em `4792104e`): rótulos de `load_more_at` e `measure_items` nos 12 idiomas. O `anchor` já tinha rótulo.

**Comportamento:**

- **`anchor: end`:**
  - abre no fim;
  - com poucos itens, eles ficam encostados no fim: o vão (`lead`) vai antes do primeiro, no `arrange`, no `item_span` e no toque;
  - com a lista no fim (até 0,5 pt do máximo), segue o fim quando chega item, quando a área cresce e quando chega medida;
  - com a pessoa mais acima, nada pula.
- **`load_more_at`:**
  - `end`: o `on_load_more` de sempre, com a quantidade;
  - `start`: o `on_load_previous` (quantidade), quando a primeira linha pedida está a `LOAD_MORE_AHEAD` do começo;
  - `both`: os dois;
  - cada lado avisa uma vez por quantidade; a quantidade que diminui (filtro, recarga) libera o aviso de novo.
- **`insert_items(at, count)`:**
  - com `item_count` próprio (sem `RowSource`), a quantidade cresce `count`;
  - andam junto: as linhas (sem `on_bind` de novo), o `bound`, os `appeared_items`, a linha deslizada, o `item_index`, a seleção múltipla, as medidas e o alvo do `scroll_to`;
  - as somas dos itens novos entram no lugar e as de depois andam pelo tamanho deles (sem refazer a lista inteira, quando as somas estavam em dia);
  - o primeiro item à vista fica **no mesmo pixel**; com `anchor: end` no fim, a lista continua no fim;
  - `count = 0` não faz nada, e `at` maior que a quantidade vale o fim.
- **`invalidate_sizes(from, count)`:**
  - as medidas do trecho viram estimativa (com `measure_items`, os itens à vista são medidos de novo);
  - as somas só do trecho são refeitas, e o resto anda pela diferença;
  - o primeiro item à vista fica no lugar.
- **`scroll_to(index, align, offset)`:**
  - `start` põe o item a `offset` abaixo do topo, `center` a `offset` abaixo do meio, e `end` a `offset` acima do fim;
  - o índice além da quantidade vale o último;
  - o pedido fica guardado (`target`) e é refeito a cada `sync` enquanto houver itens à vista por medir; a rolagem da pessoa o cancela.
- **A quantidade que cresce no fim** (lista infinita, mensagem nova) só soma os novos. Isso supõe que o tamanho dos que ficam não mudou: quem muda tamanho zera as somas.
- **Ordem do `on_bind` (vale para todo mundo):** os `item_bindings` de **todas** as linhas novas são aplicados primeiro, e só depois vão os `on_bind`. Antes ia linha por linha: os `item_bindings` de uma linha faziam a fila andar, e o `on_bind` da linha anterior chegava com a lista ocupada (o handler não achava a linha).
- **Defeito corrigido de passagem:** a lista que começava vazia não criava as linhas quando o `item_count` crescia depois.
- **A barra:** é a `scroll_bar` que já existia na 0.12.0. O `item_extent` dá a largura do item sem a calha dela.

**Compatibilidade:**

- As propriedades novas vêm com o comportamento de antes por padrão (`anchor: start`, `load_more_at: end`, `measure_items: false`).
- **Muda para todos:**
  - a ordem `item_bindings`/`on_bind` (agora todos os valores primeiro);
  - a lista vazia que cresce passa a criar as linhas;
  - o `item_count` que cresce não refaz as somas da lista inteira;
  - mudar o `scroll_bar` faz um `sync`.
- **O método `scroll_to` do registro mudou de assinatura** no catálogo (de 1 para 3 parâmetros). No `invoke`, a chamada com um argumento continua valendo. É preciso conferir o acesso tipado gerado nas 8 linguagens: quem chamava `scroll_to(i)` pelo gerado pode passar a ver três parâmetros.
- O Rust `VirtualList::scroll_to(ui, list, index)` não mudou de assinatura.
- Os campos privados renomeados (`anchor` → `shift_from`, `load_more_at` → `load_more_fired`) não aparecem fora do crate. O nome `anchor` agora é um campo **público** de outro tipo (`ListAnchor`).

**Testes** (`crates/aylis-controls/tests/virtual_list.rs`, os da IR-01):

| Teste | O que confere |
|---|---|
| `inserting_60_at_the_top_keeps_the_same_item_on_the_same_pixel` | com 100 mil itens de altura variável, 60 inseridos no topo deixam o mesmo item no mesmo pixel (o "pronto quando" da IR) |
| `the_end_anchor_opens_at_the_end_and_follows_only_when_at_the_end` | abre no fim; segue o fim só quando está no fim |
| `with_the_end_anchor_few_items_rest_at_the_end` | poucos itens encostados no fim |
| `near_the_start_it_asks_for_the_previous_once` | o `on_load_previous` uma vez por quantidade, e não ao abrir no fim |
| `scroll_to_puts_the_item_at_the_start_the_center_or_the_end` | os três alinhamentos com deslocamento |
| `invalidate_sizes_redoes_the_sums_and_keeps_the_first_visible_item` | as somas do trecho refeitas e o primeiro à vista no lugar |
| `the_scroll_bar_has_its_gutter_and_drags_the_list` | a calha da barra e o arrasto |

Segundo o registro do app `2026-11-26-01`, as IR-01 e IR-02 tiveram 30 provocações, todas pegas.

**O que fica de fora:** o `scroll_by` (rolar por pontos), que é o pedido 18 (§5).

### 2.2 IR-02: medir o item pelo modelo (commits `f64ccc9f` e `ca383efb`)

**O problema no app.** A bolha de mensagem tem texto, imagem, citação, reações e rodapé. Sem medir pelo modelo, o app teria de calcular a altura de cada bolha à parte (`set_sizer` + `measure_text_wrapped`), por tipo.

**Arquivos e mudanças:**

- `crates/aylis-core/src/ui.rs`:
  - **tipo privado novo:** `enum Pending { Event(ComponentId, String, EventArgs, Option<(ComponentId, ClickPointer)>), Message(ComponentId, Box<dyn Any>) }`, com o `target()`. O `pending` do `Ui` passou de uma tupla para `Vec<Pending>`;
  - **API nova:** `pub fn queue_message(&mut self, id: ComponentId, message: impl Any)`. A mensagem entra na fila dos eventos e chega ao `Component::message` **depois** dos handlers agendados antes dela. Se a fila andar com o componente ocupado (um método dele no meio), a mensagem espera, como os eventos. Conta no `EVENTS_PER_ROUND`;
  - **`process_events`** entrega as duas variantes. A limpeza dos componentes liberados filtra pelo `target()`;
  - **`Ui::invoke`:** antes do `with_component`, se `component.free_method(method)` devolver uma função, chama `free(self, id, &args)` com o componente **livre** (dentro do `Ui`).
- `crates/aylis-core/src/component.rs`:
  - **método novo no trait, com padrão:** `fn free_method(&self, name: &str) -> Option<FreeMethod>`. O padrão repassa ao `inner()`;
  - **tipo novo:** `pub type FreeMethod = fn(&mut crate::Ui, ComponentId, &[PropValue]) -> std::result::Result<PropValue, String>`.
- `crates/aylis-core/src/lib.rs`: exporta `FreeMethod`.
- `crates/aylis-core/src/layout.rs`: **API nova** `pub fn content_height(&self, id: ComponentId, width: f32) -> Option<f32>`. É a altura do `auto_size` de `id` na largura `width`, dentro dos limites do controle (`clamp_height`).
- `crates/aylis-core/src/messages.rs`: a mensagem `"não há como medir o item (fora da lista ou sem modelo)"`, com EN e ES.
- `crates/aylis-controls-base/src/recycler.rs`:
  - `measure_items` (a propriedade);
  - `VirtualList::measure_item(ui: &mut Ui, list: ComponentId, index: usize, width: f32) -> Option<f32>`;
  - as funções privadas `measure_row`, `measure_rows`, `measure_item_step`, `measures`, `measure_of`, `needs_measure`, `store_measure` e `stale_measures`;
  - a função livre `measure_item_method` e o `free_method` do `VirtualList` (só para `"measure_item"`);
  - `row_of`, `index_of` e `row_part` reconhecem a cópia escondida;
  - `ensure_template` não confunde as cópias com o modelo;
  - `line_size` usa a medida;
  - `variable()` passa a valer com `measure_items`;
  - `forget_items` marca as medidas como velhas.

**Comportamento:**

- **`measure_items`:**
  - vale só na vertical de uma coluna (`measures()`);
  - depois dos `on_bind`, uma mensagem `MeasureRows` entra na fila **atrás deles** (`queue_message`);
  - as linhas à vista ainda não medidas nessa largura são medidas: com o `auto_size` do modelo, a altura do conteúdo (`Ui::content_height`) na largura do item menos as margens; sem `auto_size`, a altura desenhada. As margens verticais entram na conta;
  - a medida fica guardada por item e largura;
  - enquanto um item não foi medido, vale a estimativa (`item_height`, `sizes` ou o `set_sizer`);
  - a medida que chega não move o primeiro item à vista (`pin`/`settle`); o `scroll_to` e o `anchor: end` usam a altura medida;
  - as linhas que passam a caber são preenchidas e medidas na volta seguinte.
- **`measure_item(index, width)`:**
  - uma cópia escondida do modelo (`visible: false`, `align: none`, uma por tipo de modelo, guardada) recebe os `item_bindings`;
  - o `on_bind` é disparado **com a lista livre**, e nele o `item` e o `part` devolvem a cópia;
  - a cópia é medida, e o resultado inclui as margens;
  - `width = 0` vale a largura de um item da lista (`item_extent`);
  - a segunda vez na mesma largura devolve a medida guardada, sem `on_bind`;
  - na largura dos itens e com `measure_items`, a medida já entra nas posições;
  - devolve `None` fora da lista (índice além da quantidade), no designer ou sem modelo; o registro dá o erro traduzido.
- Pelo registro, `measure_item` roda pelo `free_method`, com a lista livre (o handler do `on_bind` consegue chamar `invoke` na lista).

**Compatibilidade:**

- `measure_items` vem desligado por padrão.
- `free_method` é um método novo no trait `Component`, com padrão: só quebra quem já tiver um método com esse nome.
- `queue_message` e `content_height` são só acréscimos.
- O `pending` mudou de tipo, mas é privado.

**Testes:**

| Arquivo | Teste | O que confere |
|---|---|---|
| `aylis-controls/tests/virtual_list.rs` | `bindings_and_on_bind_fill_the_same_rows` | os `item_bindings` e o `on_bind` preenchem as mesmas linhas (a ordem nova) |
| | `measure_items_takes_the_height_of_the_filled_template` | a altura do modelo preenchido |
| | `measured_lists_open_at_the_end_and_scroll_to_the_measured_item` | `anchor: end` e `scroll_to` com as alturas medidas |
| | `inserting_at_the_top_keeps_the_measures_and_the_pixel` | o `insert_items` leva as medidas e mantém o pixel |
| | `measure_item_fills_a_hidden_copy_and_keeps_the_measure_by_index_and_width` | a cópia escondida e o cache por índice e largura |
| | `changed_sizes_and_widths_are_measured_again` | o modelo `FlowLayout` cuja altura depende da largura é medido de novo quando muda |
| | `the_measure_takes_the_width_without_the_scroll_bar_gutter` | a largura da medida sem a calha |
| `aylis-core/tests/busy.rs` | `a_queued_message_arrives_after_the_handlers` | o `queue_message` chega depois dos handlers |
| | `a_message_to_a_busy_component_waits_for_it` | a mensagem espera o componente ocupado |
| | `a_free_method_returns_what_the_handler_did` | o `free_method` pelo `invoke` |
| `aylis-dbcontrols/tests/virtual_list.rs` | `a_data_repeater_measures_each_record_by_its_template` | a `DataRepeater` com `measure_items`: a altura vem de um campo pelos `item_bindings`; o `measure_item` chega à lista de dentro, também pelo `invoke`; o registro alterado é medido de novo |
| `aylis-markdown/tests/markdown.rs` (`ca383efb`) | `a_chat_list_measures_each_bubble_by_its_text` | a lista com `measure_items`, `anchor: end` e a barra, e a bolha com o `Markdown` (`auto_size`, `spans: mention`, `selectable` desligada) preenchida pelo `part` no `on_bind`: cada linha tem a altura do texto pintado mais o padding, as linhas encostadas, e a última no fim |

**O que fica de fora:** o estado de um controle da linha que a medida enxergue (pedido 20). A medida usa a cópia, e o que o clique mudou na linha não vai para ela. O app guarda esse estado e o devolve no `on_bind`.

### 2.3 IR-03: o `Markdown` como texto da bolha (commits `fb848272`, merge `942b9593`)

**O problema no app.** A bolha de mensagem precisa de texto rico **selecionável**, com altura pelo conteúdo e trechos clicáveis (a menção leva ao perfil). O `Label` não seleciona. O `Markdown` selecionava, mas rolava por dentro e não tinha altura automática.

**Arquivos e mudanças:**

- `crates/aylis-markdown/src/lib.rs`:
  - **propriedades novas no registro:**
    - `selectable: bool` (Behavior, **padrão `true`**);
    - `spans: String` (Behavior, padrão vazio);
  - **evento novo:** `on_span_click: String`;
  - **campos privados novos:** `measured` (o cache da medida: a chave do texto e das fontes, a largura e a altura);
  - **`impl LayoutHooks for Markdown`**, com `auto_height` (e `layout_hooks()` devolve `Some(self)`). Com `auto_size`, dá a altura do texto inteiro na largura menos o padding, mais o padding:
    - o layout é montado como na pintura: a mesma função `palette(...)` e o `ui.measure_text` (o serviço de texto da plataforma);
    - o `source` é lido pelo serviço de recursos;
    - as imagens entram pelo texto alternativo;
  - **funções privadas novas:** `auto_sized()` (com `auto_size` e `align` `top`/`bottom`/`most_top`/`most_bottom`/`none`), `max_scroll()` (0 com `auto_sized`) e `palette(ui, id, theme, font, text)`, uma função só para a pintura e para a medida;
  - **funções alteradas:**
    - `markdown()` passou a receber um leitor `&dyn Fn(&str) -> Option<Vec<u8>>` em vez do `PaintCtx`;
    - `hash(text, size, theme)` virou `hash(text, key)`;
    - `select_all` não faz nada sem `selectable`;
    - o `sync("selectable")` liga ou desliga o `can_focus` e limpa a seleção e o menu;
  - **`pointer_down`:** sem `selectable`, não começa seleção nem abre o menu Copiar; o botão direito só abre o menu com `selectable`;
  - **`key_down`:** o Ctrl+C e o Ctrl+A só com `selectable`;
  - **cursor:** o de texto só com `selectable`;
  - **`click`:** o link cujo esquema está em `spans` vai ao `on_span_click`; o resto continua no `on_link`;
  - **`focus_exit` (novo):** tira a seleção e o menu;
  - **`wheel`, a barra e o arrasto:** usam o `max_scroll()`; com `auto_sized`, não rola por dentro (a roda passa à lista de fora);
  - **pintura:**
    - a paleta vem do `palette(...)`, com `ctx.style.font` e **a cor do texto do estilo resolvido** (`ctx.style.text`: a variante e o `text_color`);
    - o fundo do achado do `highlight` vem de `palette.highlight`;
    - a chave do cache passou a ser `hash(text, theme + palette:? + lang)`;
  - de passagem, os `if let` aninhados viraram *let chains* (o clippy novo).
- `crates/aylis-markdown/src/layout.rs`:
  - **`Palette`**, campos públicos novos: `highlight: Color` (padrão `warning` a 40%), `spans: Vec<String>` e `span: SpanLook`;
  - **tipo novo:** `pub struct SpanLook { color, background: Option<Color>, weight: FontWeight, italic: bool }`, com `SpanLook::default_for(link)` (a cor do link, seminegrito, fundo da cor a 12%);
  - **API nova:**
    - `Palette::apply_parts(&mut self, theme: &Theme, variant: &str)`: aplica os estilos do tema `Markdown.link` (o `text` dá a cor dos links), `Markdown.mention` (`text`, `fill`, `font_weight` e `italic` da menção) e `Markdown.highlight` (o `fill` do achado), e por cima `Markdown.<variante>.<parte>`;
    - `Palette::is_span(&self, url)` e a livre `is_span(schemes: &[String], url: &str) -> bool`;
    - `span_schemes(spans: &str) -> Vec<String>`: separa por vírgula, espaço ou `;`, passa a minúsculas e tira o `:` do fim;
    - `Palette::shape_key()`: o que muda o tamanho, sem as cores (a chave da medida);
  - **layout do texto:** o link dos `spans` sai sem sublinhado, com a cor, o fundo, o peso e o itálico do `SpanLook`.
- `crates/aylis-markdown/src/parse.rs`: só *let chains* (sem mudança de comportamento).
- `crates/aylis-markdown/Cargo.toml`: `[target.'cfg(windows)'.dev-dependencies] aylis-d2d`, para o teste da altura no DirectWrite.
- `Cargo.lock`: o `aylis-d2d` entre as dependências do `aylis-markdown`.
- `resources/test-inputs.json`: `"aylis-markdown/text_height": ["resources/fonts/inter/Inter[opsz,wght].ttf"]`.
- `resources/components.json` (em `4792104e`, no `Markdown`): `selectable` (`bool`), `spans` (`string`) e `on_span_click` (`event:string`).
- `properties.tsv` (em `4792104e`): `selectable` e `spans` nos 12 idiomas.

**Comportamento:**

- **`auto_size`:**
  - a altura é a do texto mais o padding, igual à da pintura (Skia e DirectWrite);
  - largura interna ≤ 0 dá só o padding;
  - a medida fica guardada pelo texto, pelas fontes e pela largura;
  - com `align: client` (ou outro que estica), o controle continua rolando por dentro.
- **`selectable: false`:**
  - sem seleção, sem Ctrl+A, sem Ctrl+C e sem o menu Copiar;
  - sem foco (o Tab não para em cada bolha);
  - os links e os `spans` continuam respondendo.
- **`spans: "mention"`:**
  - `[@Ana](mention:42)` vira trecho com estilo; o clique vai ao `on_span_click` com o endereço inteiro (`mention:42`);
  - o esquema não diferencia maiúsculas; `mention` sem `:` não é trecho.
- **Estilos do tema:** a variante do controle vale por cima (`Markdown.own.mention`: a bolha da própria mensagem). Um `fill` transparente no `Markdown.mention` tira o fundo.
- **Foco:** o foco saindo tira a seleção. Selecionar noutra bolha não deixa duas seleções.

**Compatibilidade:**

- `selectable` liga por padrão (como antes), e `spans` vem vazio.
- **Muda para todos os `Markdown`:**
  - a cor do texto passa a vir do estilo resolvido (antes era a `text` do tema): a variante e o `text_color` passam a valer;
  - a fonte do corpo vem do `ctx.style.font`, com o `font_size` próprio e o `text_scale`;
  - a monoespaçada do código troca pela fonte do controle quando a família foi escolhida no controle ou num pai (antes: quando o `monospace_font` não era "monospace");
  - o foco saindo tira a seleção;
  - os estilos `Markdown.link` e `Markdown.highlight` do tema, se existirem, mudam a cor dos links e do achado.
- **API pública do crate:** `Palette` ganhou campos públicos. Quem monta `Palette { .. }` por literal fora do crate quebra; o `Palette::from_theme` não quebra.

**Testes:**

| Arquivo | Teste | O que confere |
|---|---|---|
| `tests/markdown.rs` | `the_highlight_has_the_color_of_the_theme` | o achado no `fill` do `Markdown.highlight` (sem ele, o aviso de sempre) |
| | `auto_size_takes_the_height_of_the_text` | cresce com o texto, diminui com a largura; em cinco larguras é a da pintura (fonte do tema, `font_size`, família no controle); a roda não rola |
| | `mentions_have_the_theme_look_and_their_own_event` | o estilo da menção, o `on_span_click` com o endereço e o `on_link` do link comum; a variante `own` por cima |
| | `without_selectable_nothing_is_selected_but_links_still_work` | sem seleção, sem Ctrl+A/C (nem com o foco religado pelo app), sem menu, sem foco; o link responde |
| | `the_selection_goes_away_when_the_focus_leaves` | a seleção some com o foco |
| `tests/text_height.rs` (só Windows) | `the_bubble_height_is_the_same_in_skia_and_directwrite` | com a Inter embutida, a altura do layout é a da pintura e é a mesma no Skia e no DirectWrite |
| `src/layout.rs` (`mod tests`) | `the_text_parts_come_from_the_theme` | a menção sem estilo (cor do link, seminegrito, fundo leve); com `Markdown.mention`, `link` e `highlight`; a variante por cima; o esquema sem maiúsculas |

Segundo o registro do app `2026-11-26-01`: 22 testes e 19 provocações, todas pegas.

**O que fica de fora:** as imagens entram na altura pelo texto alternativo (o tamanho só se sabe ao decodificar).

### 2.4 IR-06: o `Memo` como campo de mensagem (commits `4efcc32b`, merge `1a7b5d8a`)

**O problema no app.** O campo de mensagem do chat precisa:

- crescer com o texto até um máximo;
- enviar com Enter, com o Shift+Enter quebrando a linha;
- abrir a lista de menções no `@`, ancorada no cursor;
- destacar as menções escolhidas.

O app contornava com `on_key_down`, `suppress_key` e a altura calculada no `on_change`.

**Arquivos e mudanças:**

- `crates/aylis-controls-base/src/memo_chat.rs` (**novo**, 583 linhas), um submódulo `chat` do `memo`:
  - `pub(super) struct ChatState { request, query, popup, kind, marks }`;
  - **API nova no Rust:** `Memo::suggest(ui: &mut Ui, memo: ComponentId, items: Vec<Suggestion>) -> bool`;
  - funções `pub(super)`: `trigger_mode`, `chat_changed`, `chat_follow`, `close_request`, `chat_key`, `chat_message`, `invoke_show_suggestions`, `chat_freed`, `word_marks`, `word_colors` e `paint_word_marks`;
  - funções privadas: `trigger_start`, `free_list`, `take_suggestions`, `place_list`, `mark_suggestion` e `accept_trigger`;
  - `fn find_words(text, words) -> Vec<(usize, usize)>`;
  - **componente novo público:** `pub struct MemoSuggestions`, a lista do gatilho:
    - `leaf_control!("MemoSuggestions")`; métodos `items()` e `active()`;
    - `impl Popup` com `dies_with = Some(owner)` e `closes_on_outside_press = true`;
    - fica por cima do form, como filho da raiz.
- `crates/aylis-controls-base/src/memo.rs`:
  - **campos públicos novos:** `submit_on_enter: bool` (padrão `false`), `suggest_triggers: String` (padrão vazio) e `highlight_words: String` (padrão vazio);
  - **campos privados novos:** `chat: chat::ChatState` e `grown_rows: Cell<usize>`;
  - **função nova** `gutter_for(lines, measure) -> f32`: a largura da calha dos números, a mesma conta da pintura, que passou a usá-la;
  - **no registro:**
    - `submit_on_enter: bool` (Behavior), `suggest_triggers: String` (Behavior) e `highlight_words: String as List` (Text);
    - eventos `on_submit: String`, `on_suggest: String` e `on_suggestion_pick: i64`;
  - **`methods()` (novo no Memo):** `show_suggestions(items: String, kind: String)`;
  - **`invoke` (novo no Memo):** `show_suggestions`; o resto dá erro `"Memo não tem o método '…'"`;
  - **`captures_key`:** com `submit_on_enter`, também o Enter com Ctrl;
  - **`key_down`:** chama o `chat_key` antes do `code_key`; a lista do editor só filtra fora do modo gatilho;
  - **`changed()`:**
    - com `auto_size` e `wrap`, o `ctx.invalidate()` só quando o número de linhas visuais muda (`grown_rows`);
    - chama o `chat_changed`;
  - **`activity()`:** chama o `chat_follow`;
  - **`on_set("text")`:** fecha o pedido;
  - **`focus_exit`:** fecha o pedido;
  - **`message` e `notification` (novos):** repassam ao `chat_message` e ao `chat_freed`;
  - **`LayoutHooks::auto_height`:** com `wrap`, a largura de quebra desconta a calha dos números (`gutter_for`); a `max_height` limita, e daí o texto rola com o cursor à vista;
  - **pintura:** as palavras do `highlight_words` (o fundo antes do texto e o texto de novo na cor do destaque, recortado).
- `crates/aylis-controls-base/src/memo_code.rs`:
  - `kind_badge` passou a `pub(super)` (a lista nova usa);
  - a lista de sugestões do editor só é pintada fora do modo gatilho.
- `crates/aylis-controls-base/src/lib.rs`: exporta `MemoSuggestions`.
- `resources/components.json` (em `4792104e`): em `Memo` **e** `CodeEditor`, as propriedades `submit_on_enter` (`bool`), `suggest_triggers` (`string`) e `highlight_words` (`list`), e os eventos `on_submit` (`event:string`), `on_suggest` (`event:string`) e `on_suggestion_pick` (`event:int`); em `Memo`, o método `show_suggestions(items:string,kind:string)` (`invoke:void`).
- `properties.tsv` (em `4792104e`): `submit_on_enter`, `suggest_triggers` e `highlight_words` nos 12 idiomas.

**Comportamento:**

- **`submit_on_enter`:**
  - o Enter e o Ctrl+Enter (ou Cmd+Enter) disparam o `on_submit` com o texto inteiro;
  - o Shift+Enter quebra a linha; o Alt+Enter não envia;
  - segurar o Enter não envia de novo (`event.repeat`);
  - o Enter não chega ao `default_button`;
  - com a lista do gatilho aberta, o Enter aceita a sugestão.
- **`suggest_triggers` (ex.: `"@"`; cada caractere é um gatilho):**
  - **quando abre:** o gatilho só vale no começo de uma palavra (começo do texto, depois de espaço ou de `(`). O `@` de um e-mail não pede. Com seleção, não pede;
  - **o que o app recebe:** o `on_suggest` leva o trecho do gatilho ao cursor, a cada trecho novo;
  - **como o app responde:** pelo método `show_suggestions(itens, tipo)` (os nomes separados por `;`, já filtrados, na ordem; `tipo` `person` mostra a inicial num círculo, outro tipo mostra o `kind_badge`) ou pelo `Memo::suggest` (cada `Suggestion` com `detail` à direita e `insert`, o texto que entra, como `@[Nome](id)`). A lista vazia esconde a lista. Sem pedido aberto, a resposta não faz nada;
  - **onde a lista aparece:** a `MemoSuggestions` fica no form, ancorada no gatilho:
    - embaixo da linha do cursor, ou em cima quando não cabe;
    - sem lugar inteiro de nenhum lado, encolhe do lado com mais espaço;
    - recua na borda direita;
    - tem 32 pt por linha, até 6 linhas e 260 pt de largura;
    - `follow` no campo;
  - **teclas e mouse na lista:** setas, PageUp e PageDown marcam; Enter ou Tab (sem Shift) aceitam; Esc fecha; o mouse marca e o clique escolhe;
  - **ao aceitar:** o trecho, do gatilho ao fim da palavra, vira o gatilho e o nome (ou o `insert`), com um espaço depois. Se já vem um espaço, o cursor passa por ele. Dispara o `on_suggestion_pick` com o índice e o `on_change`;
  - **o que fecha o pedido:** o Esc, a quebra de linha, o cursor fora do trecho, o foco saindo, o `text` trocado pelo código, o clique fora e a lista liberada por fora.
- **A lista do `CodeEditor`** (sem gatilho) fica como era.
- **`highlight_words`:**
  - as palavras separadas por `;` são marcadas só inteiras: `@Ana` não marca o começo de `@Anabela`, e `a@Ana` não marca;
  - a mais comprida ganha, e a que se sobrepõe sai;
  - as cores vêm do estilo `Memo.highlight` e do `Memo.<variante>.highlight` (`fill` e `text`); sem eles, a `primary` sobre a `primary` a 14%;
  - as marcas ficam guardadas pela chave do texto e das palavras.

**Compatibilidade:**

- As três propriedades vêm desligadas.
- **Muda para todos os `Memo`:**
  - com `auto_size` + `wrap` + `line_numbers`, a altura passa a descontar a calha (antes quebrava na largura sem ela);
  - com `auto_size` + `wrap`, o layout só é refeito quando o número de linhas muda (antes, a cada tecla);
  - o `Memo` passa a ter `methods()`, `invoke`, `message` e `notification`;
  - o `CodeEditor` herda as propriedades no catálogo, mas não o `show_suggestions` (o catálogo dele não lista).
- `MemoSuggestions` é público, mas **não foi registrado como classe** no catálogo (é uma peça interna da lista).

**Testes** (`crates/aylis-controls/tests/memo_chat.rs`, **novo**, 8, mais 1 no submódulo):

| Teste | O que confere |
|---|---|
| `the_height_follows_the_lines_up_to_max_height` | a altura acompanha as linhas até a `max_height`, sem a calha |
| `enter_submits_and_shift_enter_breaks_the_line` | Enter e Ctrl+Enter enviam, Shift+Enter quebra, a repetição não envia, o `default_button` não recebe |
| `the_trigger_asks_and_the_pick_replaces_the_segment` | o `on_suggest`, a resposta e a troca do trecho |
| `what_closes_the_request` | cada um dos fechamentos |
| `the_list_is_anchored_at_the_trigger` | a lista embaixo, em cima, encolhida e recuada |
| `one_space_after_the_name_and_the_rust_api` | um espaço só, e o `Memo::suggest` |
| `the_highlighted_words_use_the_theme_style` | as cores do `Memo.highlight` |
| `the_names_are_in_the_registry` | as propriedades, os eventos e os métodos no registro; o IR-30 acrescentou os métodos dos objetos |
| `memo_chat.rs` (`mod tests`): `whole_words_and_the_longest_first` | o `find_words` |

Segundo o registro do app: 44 provocações, todas pegas.

**O que fica de fora:** a lista mostra a inicial, não a foto do contato (a foto é do app).

### 2.5 Rótulos, catálogo e documentação das IR-01, 02, 03 e 06 (commit `4792104e`)

- `crates/aylis-ide/resources/locales/properties.tsv`: **7 linhas novas**, cada uma nos 12 idiomas (`load_more_at`, `measure_items`, `selectable`, `spans`, `submit_on_enter`, `suggest_triggers` e `highlight_words`), todas no fim do arquivo.
- `resources/components.json`: o resultado do `update-catalog` (as entradas das §§2.1 a 2.4).
- `crates/aylis/tests/catalog_enums.rs`: `ListAnchor`, `LoadMoreAt` e `ScrollAlign`.
- `docs/funcionamento.md`: duas seções novas, "Chat (ancorar no fim e medir pelo modelo)" (na `VirtualList`) e "Campo de mensagem de chat (Memo)".
- `docs/lottie-svg-markdown-webview.md`: o parágrafo "Texto de chat" do `Markdown`.
- `docs/ajustes-pendentes.md`: a seção "Pedidos do cliente desktop do Conversa (branch `aylis-conversa`, 26/11/2026)". Ela anota três achados de passagem: as worktrees da mesma máquina dividem o `%USERPROFILE%\.aylis\target`, o que dá erro falso e teste que passa sem a mudança; a `HEAD` base não está limpa no `rustfmt` nem no clippy `-D warnings` do Rust 1.100; e quatro contornos do app que o Aylis 0.12 quase cobre (instância única, `RequestAttention`, `start_with_login`, `UrlScheme`).

### 2.6 IR-30: objetos no meio do texto do `Memo` (commits `3a4af4bf` e `956cfcb4`)

**O problema no app.** No web (Tiptap), o campo de mensagem tem peças no meio do texto (imagem, arquivo, figurinha, código, localização). A peça é apagada como um caractere, com o desfazer, e os blocos vão na ordem do campo (ENV-21, ENV-28). O app mostrava as peças numa faixa acima do campo e os blocos de código depois do texto.

**Arquivos e mudanças:**

- `crates/aylis-controls-base/src/memo_objects.rs` (**novo**, 611 linhas), o submódulo `objects` do `memo`:
  - constantes: `FIRST = 0xF0000`, `COUNT = 0xFFFE` (U+F0000 a U+FFFFD), `GAP = 3.0` (a folga em cima e embaixo do objeto) e `DRAG_START = 4.0`;
  - `pub(super) struct Entry { ch, key, component, width, height }`, `struct Drag { index, from, drop }` e `pub(super) struct ObjectsState { list, next, placed, drag, chrome }`;
  - **registro público novo:** `pub struct MemoPart { pub text: String, pub object: String }` (serde, `#[serde(default)]`) e `pub const MEMO_PART: RecordInfo` (`"MemoPart"`: `text` e `object` como `String`);
  - **`pub(super) struct Geometry { lh, count, tops: Option<Vec<f32>> }`**, com `uniform`, `top`, `height`, `total` e `at`. Sem objetos, `tops` é `None` e a conta é a de sempre (`i * lh`);
  - **API nova no Rust:**
    - `Memo::insert_object(ui: &mut Ui, memo: ComponentId, key: &str, component: Option<ComponentId>, width: f32, height: f32) -> bool`;
    - `Memo::remove_object(ui: &mut Ui, memo: ComponentId, key: &str) -> bool`;
    - `Memo::set_object_size(ui: &mut Ui, memo: ComponentId, key: &str, width: f32, height: f32) -> bool`;
    - `fn object_keys(&self) -> Vec<String>`;
    - `fn document(&self) -> Vec<MemoPart>`;
    - `fn object_component(&self, key: &str) -> Option<ComponentId>`;
  - funções `pub(super)`: `object_entry`, `is_object`, `has_objects`, `without_objects`, `object_width`, `slice_width`, `forget_objects`, `objects_freed`, `geometry`, `object_rows`, `index_in_object_row`, `sync_objects`, `arrange_objects`, `invoke_objects`, `press_object`, `drag_object`, `drop_object`, `drop_mark` e `paint_objects_after`;
  - funções privadas: `register_object`, `object_edited`, `insert_object_now`, `remove_object_now`, `set_object_size_now` e `object_at`.
- `crates/aylis-controls-base/src/memo.rs`:
  - `struct Row` ganhou o campo `object: Option<char>`;
  - o campo `objects: objects::ObjectsState`;
  - **`build_rows`:** a linha do texto com objeto vai ao `object_rows`, com cada objeto numa linha só dele;
  - a chave das linhas inclui o caractere e as medidas dos objetos;
  - o atalho das linhas sem quebra não vale com objetos;
  - **`row_of`:** o começo de um objeto logo depois de um texto da mesma linha é o fim desse texto (o `956cfcb4` testa isso);
  - **`insert`:** o digitado e o colado perdem os caracteres de objetos registrados;
  - **`prev_word` e `next_word`:** o objeto é uma palavra só dele (o Ctrl+Backspace para nele);
  - **`index_in_row`, `index_at` e `move_vertical`:**
    - a linha de objeto tem conta própria;
    - todas as contas de y passam pelo `geometry(...)` (`top`, `height`, `at`, `total`);
    - a seta que cai numa linha de objeto entre dois textos passa à seguinte;
  - **`copy`:** tira os objetos;
  - **`changed`, `activity`, `on_set`, `wheel`, `pointer_up` e `resized` (novo):** chamam o `sync_objects`;
  - **`text` trocado de fora:** o `forget_objects` esquece os objetos que não estão no texto;
  - **mouse:**
    - `pointer_down` chama o `press_object` (clique simples, sem Shift) antes do resto;
    - `pointer_move` chama o `drag_object`;
    - `pointer_up` chama o `drop_object`;
  - **`paint_after` (novo):** a seleção por cima dos componentes dos objetos;
  - **`LayoutHooks::arrange` (novo):** o `arrange_objects`, que devolve `None` sem objetos;
  - **`auto_height`:** com objetos, a altura é a soma das linhas pelo `Geometry`;
  - **pintura:**
    - as linhas à vista são contadas pelas alturas (`shown`);
    - a linha de objeto sem componente fica marcada por um retângulo leve;
    - o cursor tem a altura da linha dele (`caret_h`);
    - o arrasto mostra onde o objeto cai (um traço na `primary`);
    - o depurador, a dica, as alças, a calha e as barras passam pelo `geometry`;
  - **`methods()`:**
    - `insert_object(key: String, component: Component, width: Float, height: Float)`;
    - `remove_object(key: String) -> Bool`;
    - `set_object_size(key: String, width: Float, height: Float) -> Bool`;
    - `object_keys() -> List`;
    - `document() -> RecordList(MemoPart)`;
  - **reexportação:** `pub use objects::{MEMO_PART, MemoPart}`.
- `crates/aylis-controls-base/src/memo_code.rs`: o `index_rect` usa o `slice_width` e o `geometry` (a altura da linha do objeto).
- `crates/aylis-controls-base/src/memo_chat.rs`:
  - um objeto separa as palavras como um espaço no `trigger_start`;
  - o `@` logo depois de um objeto pede as sugestões.
- `crates/aylis-controls-base/src/lib.rs`: exporta `MEMO_PART` e `MemoPart`.
- `resources/components.json`:
  - em `$records`, entra `MemoPart` (`text`, `object`);
  - em `Memo`, entram os métodos `insert_object(key:string,component:component,width:float,height:float)` (`invoke:void`), `remove_object(key:string)` (`invoke:bool`), `set_object_size(key:string,width:float,height:float)` (`invoke:bool`), `object_keys()` (`invoke:list`) e `document()` (`invoke:records(MemoPart)`).
- `docs/funcionamento.md`: o parágrafo "Objetos no meio do texto".
- `docs/ajustes-pendentes.md`: o item da IR-30.

**Comportamento:**

- **O objeto no texto:** cada objeto é um caractere da área de uso privado suplementar A, ligado à chave do app, a um componente filho do Memo e às medidas. O cursor, as setas, a seleção, o Backspace e o Delete, o desfazer e o refazer o tratam como uma letra.
- **O caractere:** o próximo livre, que nenhum objeto usa e que não aparece no texto. Um caractere da faixa colado por fora, sem registro, é texto comum.
- **Na tela:**
  - o objeto fica numa linha só dele (um bloco: o texto de antes e o de depois vão às linhas de cima e de baixo);
  - a altura da linha é a do objeto mais 2 × `GAP` (no mínimo a da linha);
  - a largura é a dele, até a da área do texto;
  - o componente é posto pelo `arrange` (local ao Memo), com `clip_children` ligado e alinhado pelo `h_align`;
  - o componente de um objeto que saiu do texto fica com tamanho zero até o Ctrl+Z;
  - os outros filhos ficam no canto, com o tamanho deles.
- **`insert_object(chave, …)`:**
  - entra no cursor, no lugar da seleção, como um passo do desfazer, com o `on_change`;
  - com a chave já no texto, só troca o componente e as medidas;
  - a chave vazia dá erro;
  - sem caractere livre, dá erro.
- **`remove_object(chave)`:** um passo do desfazer (o Ctrl+Z devolve); devolve `false` se a chave não está no texto.
- **`set_object_size`:** troca as medidas (a prévia da imagem que chegou).
- **`object_keys()`:** as chaves na ordem, separadas por `;` no registro.
- **`document()`:** as partes na ordem, como JSON de `MemoPart`. Os trechos de texto guardam as quebras de linha.
- **Mouse:**
  - o clique simples num objeto o seleciona (o Backspace apaga);
  - com o botão apertado e 4 pt de movimento, vira arrasto;
  - soltar noutro lugar muda o objeto de lugar (um passo do desfazer, com o `on_change`), e ele fica selecionado lá;
  - em `read_only`, não move.
- **Seleção:** o objeto selecionado fica com a cor da seleção a 40% por cima do componente (com foco ou com o menu aberto).
- **Área de transferência:** o digitado e o colado não trazem objetos, e o copiar os tira.
- **O componente liberado:** o objeto fica sem desenho (o lugar continua).
- **Detalhe interno:** no evento do próprio Memo, o `Ui` não acha o estilo dele (o componente está fora do `Ui`). O padding e a fonte vêm da última pintura ou do último `auto_size` (`chrome`).

**Compatibilidade:**

- Sem objeto inserido, todas as contas são as de antes: `Geometry` uniforme, `arrange` `None`, nenhum caractere filtrado.
- O que vale para todos: o `Memo` agora implementa `paint_after`, `resized` e `LayoutHooks::arrange` (que devolve `None` sem objetos).

**Testes** (`crates/aylis-controls/tests/memo_objects.rs`, **novo**, 7):

| Teste | O que confere |
|---|---|
| `objects_go_in_at_the_caret_and_come_out_in_order` | a entrada no cursor e o `document()`/`object_keys()` na ordem |
| `each_object_takes_its_own_line_and_the_component_is_placed_there` | a linha própria, o lugar do componente, a caixa que cresce, o objeto mais largo que o texto; com o `956cfcb4`, o cursor antes do objeto fica no fim do texto de antes e o de depois na linha de baixo |
| `backspace_removes_the_object_like_a_character_and_undo_brings_it_back` | o apagar e o desfazer |
| `selection_typing_and_the_clipboard_treat_objects_as_characters` | a seleção, o digitar e o copiar |
| `clicking_selects_the_object_and_dragging_moves_it` | o clique e o arrasto |
| `the_arrows_pass_the_object_line_and_the_mention_works_after_an_object` | as setas e o `@` depois do objeto |
| `text_set_from_outside_forgets_the_objects_and_a_freed_component_leaves_the_place` | o `text` de fora e o componente liberado |

Também foi estendido o `the_names_are_in_the_registry` (`memo_chat.rs`), com os cinco métodos novos.

Segundo o commit, rodaram a bateria do `aylis-controls-base`, do `aylis-controls` e do `aylis-remote`, o `giant_screen` em release e o `cargo check --target x86_64-linux-android` com o clang do NDK 27. **Não rodou o `wasm32`** (o alvo não está instalado).

**O que fica de fora:**

- o objeto no meio da linha (hoje sempre um bloco, como no web);
- a cópia do objeto pela área de transferência;
- sem `wrap`, a rolagem de lado que segue o cursor só move o componente no evento seguinte;
- os eventos `on_piece_click`/`on_piece_removed` da proposta original não vieram: o clique é do componente da peça, e o app lê o `document()` e o `on_change`.

### 2.7 IR-86: o bloco de código do `Markdown` como no chat (commit `c11f0253`)

**O problema no app.** A bolha inteira é um `Markdown`. O bloco de código no meio dela não tinha:

- a faixa com a linguagem e o "Copiar" (o "Copiado!" por 2 s do web);
- a altura máxima com degradê e "Expandir código"/"Recolher código";
- a prévia de `md` e de CSV/TSV.

O código longo ocupava a tela toda, a tabela CSV não aparecia e a linguagem ia numa linha em itálico acima do bloco (MSG-15, MSG-26).

**Arquivos e mudanças:**

- `crates/aylis-markdown/src/lib.rs`:
  - **propriedades novas:**

    | Propriedade | Tipo | Categoria | Padrão |
    |---|---|---|---|
    | `code_header` | `bool` | Appearance | `false` |
    | `code_max_height` | `f32` | Appearance | `0` (sem limite) |
    | `code_previews` | `String` | Behavior | vazio |
    | `code_open` | `String` | Data | vazio |
    | `code_raw` | `String` | Data | vazio |

  - **evento novo:** `on_code_toggle: String`;
  - **campo privado:** `copied_at: Cell<Option<f64>>`;
  - **API nova:** `pub fn toggle_code(&mut self, n: usize, action: CodeAction)`;
  - **`palette(...)`:** monta o `code_blocks` com `CodeLabels::translated()` e o `header_bg` = cor `border`;
  - **`pointer_down`:** o clique num `CodeButton` não começa seleção;
  - **`click`:**
    - o `CodeButton` chama o `toggle_code`;
    - dispara o `on_code_toggle` com `"open:N"`, `"close:N"`, `"view:N"` ou `"raw:N"`;
    - chama o `ctx.invalidate()`;
  - **cursor:** a mãozinha sobre o botão;
  - **pintura:**
    - `draw_copy` ganhou o parâmetro `header: Option<&CodeLabels>`: na faixa, o "Copiar" é só texto pequeno à direita, e o "Copiado!" fica verde por 2 s, contados da primeira pintura depois do clique (`request_frame_at`);
    - `draw_item` pinta `Item::Fade` (o degradê da cor transparente à cheia) e `Item::CodeButton`.
- `crates/aylis-markdown/src/layout.rs`:
  - **tipos novos públicos:**
    - `pub struct CodeBlocks { max_height, previews: Vec<String>, open: Vec<usize>, raw: Vec<usize>, header_bg: Color, labels: CodeLabels }`;
    - `pub struct CodeLabels { no_language, copy, copied, expand, collapse, view, code }`. O `Default` em português ("code", "Copiar", "Copiado!", "Expandir código", "Recolher código", "Visualizar", "Código"), e o `CodeLabels::translated()` passa cada texto pelo `aylis_core::tr` (o dicionário do app);
    - `pub enum CodeAction { Expand, Collapse, View, Code }`, com `name()` (`"open"`, `"close"`, `"view"`, `"raw"`);
  - **funções públicas novas:**
    - `block_numbers(list: &str) -> Vec<usize>` (em ordem, sem repetir);
    - `block_list(numbers: &[usize]) -> String`;
    - `csv_rows(text, separator) -> Vec<Vec<String>>`;
    - `csv_separator(text) -> char`;
    - `csv_table(text, separator) -> Option<Vec<Block>>`;
    - `Layout::code_button_at(p) -> Option<(usize, CodeAction)>`;
  - **`Palette.code_blocks: Option<CodeBlocks>`** (novo campo público);
  - **`Item`:**
    - a variante `Copy { rect, text }` passou a `Copy { rect, text, header: bool }`;
    - variantes novas: `Fade { rect, color }` e `CodeButton { rect, label, block, action, active, bar }`;
    - o `Item::rect()` cobre as novas;
  - **`Builder`:**
    - campos `code_index` (o número do bloco) e `in_preview`;
    - funções novas: `page_code` (o bloco de página, saído do código que já existia, com o realce pelo `CodeColors` da IR-142) e `chat_code` (a faixa, o conteúdo ou a prévia, o recolhido);
    - funções privadas: `clip_items` (corta o recolhido) e `preview_blocks`;
    - com `code_blocks`, os blocos seguidos de linguagens diferentes **não** viram abas;
  - o `apply_parts` lê também o estilo `Markdown.code_header` (o `fill` é o fundo das faixas);
  - o `shape_key()` inclui o `code_blocks`.
- `crates/aylis-core/src/messages.rs`: os textos "Copiado!", "Expandir código", "Recolher código", "Visualizar" e "Código", com EN e ES.
- `resources/components.json`: no `Markdown`, `code_header` (`bool`), `code_max_height` (`float`), `code_previews` (`string`), `code_open` (`string`), `code_raw` (`string`) e `on_code_toggle` (`event:string`).
- `properties.tsv`: `code_header`, `code_max_height`, `code_open`, `code_previews` e `code_raw` nos 12 idiomas, no meio do arquivo, em ordem alfabética.
- `docs/lottie-svg-markdown-webview.md`: o parágrafo dos blocos de código como num chat.

**Comportamento:**

- **Numeração:** cada bloco tem o número da ordem no texto (0, 1…). Os blocos de dentro de uma prévia não contam.
- **Faixa (`code_header`, fora do `editor_look`):** a linguagem (ou "code"), o "Visualizar"/"Código" de quem tem prévia e o "Copiar", sem abas.
- **`code_max_height`:**
  - o bloco mais alto fica recolhido na altura, com degradê e a faixa "Expandir código";
  - aberto (número em `code_open`), mostra o "Recolher código".
- **`code_previews`:**
  - `md`/`markdown` aparece formatado; o link dos `spans` escrito nele é só texto (não imita a menção nem vai ao `on_span_click`), e o bloco de código de dentro fica como numa página;
  - `csv`/`tsv` aparece como tabela:
    - as aspas e a quebra de linha dentro delas;
    - `\r\n` e `\r`;
    - as linhas vazias ficam de fora;
    - o separador `;` ou vírgula pelo número de colunas;
    - a primeira linha é o cabeçalho;
    - as linhas curtas ganham células vazias;
    - a coluna de números, de reais (`R$`) ou de porcentagens fica à direita;
  - com o número em `code_raw`, mostra o código;
  - o "Copiar" copia sempre o texto original.
- **Numa lista virtual:** quem preenche a linha guarda o `code_open`/`code_raw` e os devolve no `on_bind` (a medida usa outra cópia), e pede o `invalidate_sizes`.

**Compatibilidade:**

- Desligada por padrão (`code_header: false`): o bloco de página continua como era (o "Copiar" no canto, as abas).
- **API pública do crate:**
  - `Item::Copy` ganhou o campo `header`, e o `Item` ganhou variantes: quebra o `match` exaustivo e o `Item::Copy { rect, text }` sem `..` fora do crate;
  - `Palette` ganhou campo público (veja a §2.3).

**Testes:**

- em `src/layout.rs`:
  - `the_chat_code_block_has_a_header_with_the_language_and_copy`;
  - `a_tall_chat_code_block_collapses_and_expands` (mede 240 mais a faixa);
  - `csv_and_tsv_blocks_show_as_tables_with_view_and_code`;
  - `md_blocks_preview_without_spans`;
  - `block_numbers_read_and_write_the_lists`;
- em `src/lib.rs` (`editor_look_tests`): `the_code_toggles_change_the_lists`.

**O que fica de fora:** a rolagem horizontal da linha longa (continua o "…"), que é parte do pedido 6.

### 2.8 IR-87 e IR-142 (parte do realce): o `syntax.rs` (commit `c11f0253`)

**O problema no app.** O realce do Aylis não tinha HTML/XML, CSS nem Bash, e o bloco dessas linguagens saía sem cor na bolha. Os operadores do SQL também saíam sem cor (no web, o `hljs-operator` sai na cor dos números).

**Arquivo:** `crates/aylis-controls-base/src/syntax.rs` (+244 / −9).

- **`struct Def`:** campo novo `mode: Mode`. As tabelas que já existiam ficam com `Mode::Code`.
- **`enum Mode` (privado):** `Code`, `Markup`, `Css` e `Shell`.
- **Tabelas novas:**
  - `MARKUP`: `html`, `htm`, `xhtml`, `xml`, `svg`, `xaml`;
  - `CSS`: `css`, sem diferença de maiúsculas, `important` como palavra e `Attr::At`;
  - `BASH`: `bash`, `sh`, `shell`, `zsh`, `shellscript`, com as palavras do shell e os comandos embutidos como primitivos.
- **`pub const LANGUAGES`:** passou de `[&str; 10]` a `[&str; 13]`, com `"html"`, `"css"` e `"bash"`.
- **`enum Carry` (`pub(crate)`):** variante nova `Tag` (a tag aberta que continua na linha de baixo).
- **Função nova** `markup_spans(def, line, carry)`:
  - a tag sai como `Keyword`, o atributo como `Type` e o valor como `String`;
  - a entidade (`&amp;`) sai como `Number`;
  - o `<!-- -->` sai como `Comment` e continua nas linhas de baixo;
  - o texto entre as tags fica sem cor (o `'` de "don't" não abre texto).
- **No laço comum:**
  - Shell: o `#` só abre comentário no começo de palavra (depois de espaço, `;`, `|`, `&`, `(` ou `)`); as variáveis `$x`, `${x}` e `$#`/`$?`/`$@`… saem como `Function`;
  - CSS: a cor `#fff` (fora do seletor) sai como `Number`; o `-` faz parte do nome; o seletor antes do `{` sai como `Keyword`, a propriedade antes do `:` como `Type` e o `@media` como `Function`;
  - SQL (IR-142): os operadores `*=<>!+-/%|` saem como `Number`.

**Compatibilidade:**

- **Muda para todos os que usam o `syntax`** (o `Memo`/`CodeEditor` com `syntax`, o `Markdown`):
  - o SQL passa a pintar os operadores na cor dos números;
  - `html`, `css`, `bash` e os apelidos passam a ter realce (antes, texto sem cor).
- O tipo do `LANGUAGES` mudou de tamanho: só quebra quem escreveu o tipo `[&str; 10]`.

**Testes** (`crates/aylis-controls/tests/editing_extras.rs`):

- o `sql_is_built_in_and_case_insensitive` ganhou duas linhas (`*` e `=` como `Number`);
- novo `html_css_and_bash_are_built_in`:
  - HTML: a tag, o atributo, o valor, o `'` do texto, a entidade, o comentário, a tag aberta na linha de baixo e o `<?xml version=...?>`;
  - CSS: o seletor, a propriedade, o valor, o comentário, o `background-color`, o `#1e90ff` e o `@media`;
  - Bash: o `echo`, o texto, o comentário, o `if`/`fi`, o `$#` (que não é comentário) e o `${HOME}`.

**O que fica de fora:** o gancho para o app dar as cores de um bloco por fora (a outra metade da proposta da IR-87). O realce do Aylis bastou.

### 2.9 IR-142 (parte do tema): as cores do realce e o fundo do bloco pelo tema (commit `c11f0253`)

**O problema no app.** No tema escuro, as palavras-chave do SQL saíam em azul e o fundo do bloco em cinza (`surface_2`). No web, saem em vermelho ou rosa, com o fundo quase preto (o `github.css` do highlight.js).

**Arquivo:** `crates/aylis-markdown/src/layout.rs`.

- **Tipo novo:** `pub struct CodeColors { text, keyword, type_, string, number, comment, function }` (todos `Option<Color>`, com `Default` e `PartialEq`):
  - `CodeColors::from_theme(theme)` lê as cores do tema `code_text`, `code_keyword`, `code_type`, `code_string`, `code_number`, `code_comment` e `code_function`;
  - `plain(around)` dá o texto sem realce;
  - `color(kind, dark, around)` dá a cor do tema ou, sem ela, a do `syntax::color` (Light+/Dark+).
- **`Palette`:**
  - campo novo `code_colors: CodeColors`;
  - o `code_bg` passa a ser a cor `code_background` do tema, ou a `surface_2` sem ela.
- **O bloco de página** (`page_code`) e o do chat pintam pelo `code_colors`.

**Compatibilidade:** o tema que não tem as cores `code_*` fica como era. O tema que já tivesse uma cor chamada `code_background` (ou `code_*`) passa a mudar o bloco.

**Teste:** `code_colors_come_from_the_theme_when_it_has_them` (`src/layout.rs`). O tema padrão dá `CodeColors::default()`.

### 2.10 IR-10: o desenho do Mermaid (commit `c11f0253`)

**O problema no app.** O bloco ```` ```mermaid ```` mostrava só o código. O web e o Kotlin desenham o diagrama (ANX-08).

**Arquivos e mudanças:**

- `crates/aylis-markdown/src/mermaid.rs` (**novo**, 1401 linhas; `pub mod mermaid` no `lib.rs`), um renderizador próprio, sem a biblioteca do Mermaid e sem navegador:
  - **tipos públicos:** `Diagram { Flowchart(Flowchart), Sequence(Sequence) }`, `Direction { Down, Up, Right, Left }`, `NodeShape { Rect, Round, Stadium, Diamond, … }`, `Node`, `Edge`, `Flowchart`, `Participant`, `NotePlace`, `Step`, `Sequence`, `Tone` (os papéis de cor que quem desenha tira da paleta), `Shape` (com `bounds()`) e `Drawing`;
  - **funções públicas:**
    - `parse(code: &str) -> Option<Diagram>`;
    - `draw(diagram, font_size, measure) -> Drawing`;
    - `draw_fit(diagram, font_size, max_width, measure) -> Drawing`: mais largo que `max_width`, refaz numa fonte menor, até a metade;
    - `natural_width(code, font_size, measure) -> Option<f32>`: a largura natural, que a bolha pede;
    - `clip_to_shape(shape, rect, toward) -> PointF`;
    - `flowchart_ranks(fc) -> (Vec<usize>, Vec<bool>)`;
    - o tipo `Measure<'m> = dyn FnMut(&str, f32) -> f32 + 'm`;
  - **limites:** `MAX_NODES = 150`, `MAX_EDGES = 300`, `MAX_PARTICIPANTS = 30` e `MAX_STEPS = 300`. Acima deles, fica o código (o layout é quadrático no pior caso);
  - **o que entende no fluxograma:**
    - `graph`/`flowchart` com `TD`/`TB`/`BT`/`LR`/`RL`;
    - as formas `A`, `A[ ]`, `A( )`, `A([ ])`, `A(( ))` e `A{ }`; as outras saem como retângulo;
    - as ligações `-->`, `---`, `-.->`, `==>`, `<-->`, `--o` e `--x`, com os rótulos `|texto|` e `-- texto -->`;
    - o `&`, o `;` e os rótulos entre aspas;
    - pula as linhas `classDef`, `class`, `style`, `linkStyle`, `click` e `subgraph`/`end` (o grupo não é desenhado, os nós dele sim);
  - **o que entende na sequência:**
    - `participant`/`actor` (com `as`);
    - as mensagens `->>`, `-->>`, `->`, `-->`, `-x`, `--x`, `-)` e `--)`, com o `+`/`-`;
    - as notas `left of`/`right of`/`over`;
    - pula as linhas `loop`/`alt`/`else`/`opt`/`par`/`and`/`rect`/`critical`/`break`/`end`, `autonumber`, `activate` e `deactivate`;
  - **layout:** em camadas (um Sugiyama curto): a camada pelo caminho mais longo, os ciclos quebrados pela busca em profundidade, um ponto em cada camada que a ligação longa atravessa, a ordem pelo baricentro e a posição puxada para o meio, sem sobrepor.
- `crates/aylis-markdown/src/layout.rs`:
  - `Item::Outline { rect, radius, color, width }` e `Item::Path { points, closed, fill, stroke, width, dashed }` (variantes novas);
  - `Builder::diagram(...)`: o desenho num fundo de bloco, centrado, com as cores da paleta (o nó no tom do link, as ligações na cor apagada, a nota no fundo do achado);
  - o `chat_code` tenta o `mermaid::parse` quando `mermaid` está no `code_previews`; dentro da prévia de um `md`, o ```` ```mermaid ```` também vira desenho.
- `crates/aylis-markdown/src/lib.rs`: o `draw_item` pinta o `Outline` (`stroke_rect`) e o `Path` (o caminho com preenchimento e traço; tracejado de 4 × 3 vezes a espessura).

**Comportamento:**

- Com `mermaid` no `code_previews`, o bloco entendido ganha o "Visualizar" (o desenho) e o "Código" (o texto como veio). O "Copiar" copia o original.
- O que não se entende, ou com `mermaid` fora da lista, fica só com o código, sem o "Visualizar" e sem erro.

**Compatibilidade:** só vale com `code_header` e `mermaid` no `code_previews`. As variantes novas do `Item` são a mesma ressalva da §2.7.

**Testes:**

- `src/mermaid.rs` (14):
  - `reads_a_flowchart_with_shapes_and_labels`, `reads_the_link_kinds`, `reads_groups_chains_and_skips_styles`, `reads_quoted_labels_and_the_header`, `what_is_not_understood_is_none`, `reads_a_sequence_diagram`;
  - `ranks_follow_the_longest_path_and_break_cycles`, `top_down_layers_go_down_without_overlap`, `the_direction_turns_the_drawing`, `edges_start_and_end_on_the_borders`, `cycles_and_self_loops_draw`, `the_diamond_contains_its_text`, `a_wide_drawing_shrinks_to_fit`, `draws_a_sequence_diagram`;
- `src/layout.rs`: `a_mermaid_block_previews_the_drawing`, `a_mermaid_sequence_previews_the_drawing`, `a_mermaid_block_not_understood_keeps_the_code`, `a_mermaid_inside_an_md_preview_draws` e `a_wide_mermaid_drawing_fits_the_block`.

**O que fica de fora (pedido 27):**

- a moldura do `subgraph` e dos blocos da sequência;
- o `autonumber` e as barras da ativação;
- as ligações curvas;
- os outros tipos (classe, estado, Gantt, pizza, ER);
- o tema `%%{init}%%`.

### 2.11 IR-143: ícones de traço e a regra par-ímpar (commit `c11f0253`)

**O problema no app.** Os ícones do web são o Heroicons outline (traço de 1,5, pontas e junções redondas), e os do Heroicons mini/solid têm furos (`fill-rule="evenodd"`). O `aylis-icons` só aceitava caminhos preenchidos com a regra não zero.

**Arquivo:** `crates/aylis-core/src/icons.rs` (+81 / −8).

- **`pub struct Icon`:** campo público novo `stroke_width: f32`. 0 é o padrão de antes (`size / 12`, 2 na grade de 24). O `draw` usa a espessura do pacote quando é > 0, nunca abaixo de 1 pixel.
- **`Icon::from_svg`** e o ícone embutido `gear()`: põem `stroke_width: 0.0`.
- **`pub struct IconPack`:** campos públicos novos `stroke: Option<f32>` e `even_odd: bool`.
- **`IconPack::build(d)`:**
  - a linha pode trazer, depois do caminho e de uma tabulação, a espessura daquele ícone;
  - num pacote de traço, o caminho vai ao `stroke` (com a espessura do ícone ou a do pacote);
  - com `even_odd` (só nos preenchidos), o `path.even_odd = true`.
- **`IconPack::subset`:** escreve as linhas `# stroke: N` e `# fill-rule: evenodd`.
- **`parse_pack`:**
  - aceita `# stroke: <espessura>` (> 0, senão dá o erro `"stroke inválido: …"`);
  - aceita `# fill-rule: evenodd|nonzero` (outro valor dá `"fill-rule inválido: …"`);
  - a documentação da função foi atualizada.

**Compatibilidade:**

- O pacote sem as linhas novas continua preenchido e não zero.
- **API pública:**
  - `Icon` e `IconPack` ganharam campos públicos: quem os monta por literal (`Icon { stroke, fill, size }`) fora do `aylis-core` quebra;
  - um pacote que já tivesse um comentário começando por `# stroke:` ou `# fill-rule:` com outro valor passa a dar erro (antes era comentário).

**Testes** (`icons::tests`, novos):

- `pacote_de_contorno_traca_com_a_espessura_do_cabecalho`: a espessura do cabeçalho e a de cada ícone, e o `subset` que guarda as duas;
- `pacote_sem_stroke_continua_preenchido`: o preenchido de sempre, o `stroke: zero` recusado, o `evenodd` e o `subset` dele.

**O que fica de fora:** os botões da miniatura da barra de tarefas do app continuam com o Material preenchido, porque o app pinta só o preenchimento. Isso volta no pedido 24.

### 2.12 Verificação feita e o que não foi feito

- **IR-01, 02, 03 e 06:** os testes do registro e os vizinhos, com provocações (registro do app `2026-11-26-01`). **A bateria completa "antes do commit" do Aylis ficou pendente.**
- **IR-30:** a bateria do `aylis-controls-base`, do `aylis-controls` e do `aylis-remote`, o `giant_screen` em release e o check Android. O `wasm32` não rodou.
- **`c11f0253`:**
  - `cargo test -p aylis-markdown` (o commit fala em 49);
  - `cargo test -p aylis-core icons`;
  - `aylis-remote --test catalog` (`the_components_catalog_matches_the_registry`);
  - `every_language_has_the_same_keys` (registro `2026-11-28-40`);
  - não rodou a bateria inteira, o `giant_screen`, o `wasm32` nem o `cargo ndk`.
- Tudo compilado com um `CARGO_TARGET_DIR` próprio (`%USERPROFILE%\.aylis\target-conversa`), por causa do `target` dividido entre as worktrees.

---

## 3. Arquivo por arquivo (`git diff --stat e231c750..HEAD`)

| Arquivo | + / − | Motivo |
|---|---|---|
| `Cargo.lock` | +1 | `aylis-d2d` como dependência de teste do `aylis-markdown` (IR-03) |
| `crates/aylis-controls-base/src/lib.rs` | +2 / −2 | exporta `ListAnchor`, `LoadMoreAt`, `ScrollAlign` (IR-01), `MemoSuggestions` (IR-06), `MEMO_PART` e `MemoPart` (IR-30) |
| `crates/aylis-controls-base/src/memo.rs` | +274 / −65 | as propriedades, os eventos, os métodos e os ganchos do chat (IR-06) e dos objetos (IR-30); `gutter_for`; as alturas por `Geometry` |
| `crates/aylis-controls-base/src/memo_chat.rs` | +583 (novo) | o campo de mensagem: Enter que envia, gatilho e lista `MemoSuggestions`, `highlight_words` (IR-06); o gatilho depois de objeto (IR-30) |
| `crates/aylis-controls-base/src/memo_code.rs` | +10 / −6 | `kind_badge` `pub(super)`, a lista do editor fora do modo gatilho (IR-06), o `index_rect` com o `Geometry` (IR-30) |
| `crates/aylis-controls-base/src/memo_objects.rs` | +611 (novo) | os objetos no meio do texto e o registro `MemoPart` (IR-30) |
| `crates/aylis-controls-base/src/recycler.rs` | +702 / −44 | a `VirtualList` de chat (IR-01) e a medida pelo modelo (IR-02) |
| `crates/aylis-controls-base/src/syntax.rs` | +244 / −9 | HTML/XML/SVG, CSS e Bash (IR-87); os operadores do SQL (IR-142) |
| `crates/aylis-controls/tests/editing_extras.rs` | +47 | `html_css_and_bash_are_built_in` e os operadores do SQL |
| `crates/aylis-controls/tests/memo_chat.rs` | +495 (novo) | os 8 testes da IR-06 (e os métodos da IR-30 no registro) |
| `crates/aylis-controls/tests/memo_objects.rs` | +298 (novo) | os 7 testes da IR-30 |
| `crates/aylis-controls/tests/virtual_list.rs` | +464 / −2 | os 14 testes das IR-01 e IR-02 |
| `crates/aylis-core/src/component.rs` | +14 | `Component::free_method` e o tipo `FreeMethod` (IR-02) |
| `crates/aylis-core/src/icons.rs` | +81 / −8 | ícones de traço e a regra par-ímpar, com os testes (IR-143) |
| `crates/aylis-core/src/layout.rs` | +8 | `Ui::content_height` (IR-02) |
| `crates/aylis-core/src/lib.rs` | +1 / −1 | exporta `FreeMethod` |
| `crates/aylis-core/src/messages.rs` | +12 | o erro do `measure_item` (IR-02); "Copiado!", "Expandir código", "Recolher código", "Visualizar", "Código" (IR-86), com EN e ES |
| `crates/aylis-core/src/ui.rs` | +44 / −6 | a fila `Pending` com mensagens, `Ui::queue_message` e o `free_method` no `Ui::invoke` (IR-02) |
| `crates/aylis-core/tests/busy.rs` | +102 | os 3 testes do `queue_message` e do `free_method` |
| `crates/aylis-dbcontrols/tests/virtual_list.rs` | +56 | a `DataRepeater` com `measure_items` (IR-02) |
| `crates/aylis-ide/resources/locales/properties.tsv` | +12 | os rótulos das 12 propriedades novas nos 12 idiomas |
| `crates/aylis-markdown/Cargo.toml` | +4 | `aylis-d2d` como dev-dependency só no Windows (teste da altura) |
| `crates/aylis-markdown/src/layout.rs` | +1053 / −78 | `SpanLook`, partes do tema (IR-03); `CodeBlocks`, `CodeLabels`, `CodeAction`, CSV/TSV, prévia (IR-86); `CodeColors` (IR-142); o desenho do Mermaid e as peças `Outline`/`Path` (IR-10); os testes |
| `crates/aylis-markdown/src/lib.rs` | +365 / −76 | `auto_size`, `selectable`, `spans`, `on_span_click`, `focus_exit` (IR-03); `code_*`, `on_code_toggle`, `toggle_code` (IR-86); a pintura das peças novas (IR-10) |
| `crates/aylis-markdown/src/mermaid.rs` | +1401 (novo) | o leitor e o desenho dos diagramas Mermaid, com 14 testes (IR-10) |
| `crates/aylis-markdown/src/parse.rs` | +8 / −8 | só *let chains* (clippy), sem mudança de comportamento |
| `crates/aylis-markdown/tests/markdown.rs` | +326 / −3 | os 6 testes da IR-03 e da lista do chat (IR-02 + IR-03) |
| `crates/aylis-markdown/tests/text_height.rs` | +55 (novo) | a altura no Skia e no DirectWrite (IR-03, só Windows) |
| `crates/aylis/src/lib.rs` | +3 / −3 | o prelude com `ListAnchor`, `LoadMoreAt` e `ScrollAlign` |
| `crates/aylis/tests/catalog_enums.rs` | +3 | os três enums no prelude |
| `docs/ajustes-pendentes.md` | +86 | a seção dos pedidos do cliente desktop do Conversa (IR-01, 02, 03, 06, 86, 87, 10, 30 e os achados) |
| `docs/funcionamento.md` | +51 | a `VirtualList` de chat, o `Memo` de chat e os objetos no meio do texto |
| `docs/lottie-svg-markdown-webview.md` | +39 | o `Markdown` como texto de chat, os blocos de código de chat e o Mermaid |
| `resources/components.json` | +6 / −6 (linhas longas) | o catálogo pelo `update-catalog`: `VirtualList`, `DataRepeater`, `Memo`, `CodeEditor`, `Markdown` e o registro `MemoPart` |
| `resources/test-inputs.json` | +3 | a fonte Inter como entrada do teste `text_height` |

Total: 35 arquivos, +7464 / −317.

---

## 4. A junção com a `origin/main`

### 4.1 O que a `main` tem de novo desde `e231c750`

```
2c4ef219 A rolagem da roda como a de uma página nativa e a rolagem pelo botão do meio
b2cc7b69 A Landing regenerada pelo publish da 0.13.0
601ae0d0 O aviso do curve25519-dalek 4 ignorado com o motivo (o AVX-512 só no nightly)
f3293dd6 0.13.0: a grade de 1 milhão de linhas, o Memo em pedaços, a saída de 10 bits e HDR e a cor do vídeo
8b92fa1d A grade de 1 milhão de linhas, o Memo em pedaços, a saída de 10 bits e HDR e a cor do vídeo
c7810ad1 A Landing regenerada pelo publish da 0.12.1
fefbb9e3 0.12.1: os testes de desempenho extremos, o decoder do vídeo e a grade de 1000 células
27cc4388 Os testes de desempenho extremos e o que eles acharam; o decoder do vídeo, a grade de 1000 células e a janela fantasma
```

São 8 commits (191 arquivos). A `main` está na **0.13.0**.

### 4.2 A simulação

Rodei `git merge-tree --write-tree --name-only origin/main HEAD` (git 2.56.1). A simulação não mexe no índice, na árvore nem nas refs. Saiu com 1 (há conflito).

**Arquivos tocados pelos dois lados (15):**

- Juntam sozinhos (9): `Cargo.lock`, `crates/aylis-core/src/component.rs`, `crates/aylis-core/src/lib.rs`, `crates/aylis-core/src/ui.rs`, `crates/aylis-markdown/Cargo.toml`, `crates/aylis-markdown/src/lib.rs`, `crates/aylis/src/lib.rs`, `crates/aylis/tests/catalog_enums.rs` e `resources/test-inputs.json`.
- **Têm conflito de texto (6):**

| Arquivo | Blocos | O que é |
|---|---|---|
| `crates/aylis-controls-base/src/lib.rs` | 1 | a linha `pub use memo::{…}`: a `main` acrescentou `pub use text_buffer::TextBuffer;`, e aqui entram `MEMO_PART`, `MemoPart` e `MemoSuggestions`. Fica a união |
| `crates/aylis-controls-base/src/memo.rs` | 10 | o "Memo em pedaços" da `main` (`8b92fa1d`) contra os objetos e o chat daqui (`prev_word`, `next_word`, `index_at`, `move_vertical`, o clique na calha, a pintura do cursor e das linhas, a dica, a calha) |
| `crates/aylis-controls-base/src/memo_code.rs` | 1 | o `index_rect`: a `main` mede com `self.slice(...)` (o `Cow` do `TextBuffer`), e aqui com `slice_width` + `geometry` |
| `crates/aylis-ide/resources/locales/properties.tsv` | 1 | os dois lados acrescentaram linhas no fim (a `main` 19, aqui 7). Fica a união |
| `resources/components.json` | 2 | as linhas `CodeEditor` (a `main` acrescentou `highlight_line_budget_ms`) e `VideoPlayer`/`VideoScope`/`VirtualList` (a `main` mudou o vídeo e criou o `VideoScope`). Melhor refazer pelo `update-catalog` depois de juntar o código |
| `docs/ajustes-pendentes.md` | 1 (grande) | as duas seções acrescentadas no mesmo lugar (a `main` 515 linhas, aqui 85). Fica a união |

### 4.3 O conflito que pesa: o `Memo` em pedaços

No `8b92fa1d` (0.13.0), a `main`:

- trocou o `Memo.text` de `String` por `TextBuffer`, um texto em pedaços (`crates/aylis-controls-base/src/text_buffer.rs`), sem `Index<Range>`, sem `find` e com `contains(&str)`;
- passou as linhas visuais a `type Rows = Shifted<Row>` (com `at()` e `iter_from()`, em vez de `Vec<Row>` e `rows[i]`);
- criou o caminho das linhas enormes (`LONG_ROW`, `blocks_of`, `visible_part`, `caret_x_cache`).

Os dois submódulos novos daqui foram escritos para o `Memo` da 0.12.0 e **não aparecem como conflito de texto**, porque são arquivos novos. Mas usam o que a `main` mudou:

- **`memo_objects.rs`:**
  - `self.text.contains(ch)` com um `char`;
  - `self.text.find(ch)` e `self.text[..byte]`;
  - `self.text.chars()` (este existe no `TextBuffer`);
  - `geometry(&self, rows: &[Row], …)` e `object_rows(…, rows: &mut Vec<Row>)`;
  - o literal `Row { …, object: … }`.
- **`memo_chat.rs`:**
  - `&self.text[..self.byte_at(self.caret)]`;
  - `EventArgs::Text(self.text.clone())` (agora um `TextBuffer`, não uma `String`);
  - `find_words(&self.text, …)`, que espera `&str`.
- **`struct Row`:** daqui ganhou o campo `object: Option<char>`. A `main` tem os próprios literais de `Row` (o `impl Shift for Row` e o `build_rows` novo), que precisam do campo novo.

**Conclusão:** além dos 6 arquivos com marcas de conflito, a junção pede portar o `memo_objects.rs`, o `memo_chat.rs` e o `Geometry` para o `TextBuffer` e o `Shifted<Row>`. Isto vem da leitura do código; não compilei, porque não podia mexer na worktree. Os testes `memo_chat.rs`, `memo_objects.rs` e `editing_extras.rs` conferem o resultado.

**O resto se junta sem conflito:**

- `recycler.rs` (`VirtualList`), o `aylis-markdown` (o único ponto em comum é o `ctx.resource_image` da `main` no `lib.rs`, outra linha), `mermaid.rs`, `syntax.rs`, `icons.rs` e o núcleo (`ui.rs` e `component.rs`, outras linhas).
- A rolagem da roda da `main` (`2c4ef219`, `wheel_glide.rs`) não toca o `recycler.rs` nem o `aylis-markdown`. Vale conferir à mão o `anchor: end` e o `measure_items` com a roda nova.

---

## 5. Pedidos que continuam abertos

Da lista `docs/aylis/pedidos-ao-aylis.md`, o que **não** foi feito na `aylis-conversa`. Os marcados com "(resolvido no app)" têm contorno completo no Conversa, mas a lista registra o que faria sentido o Aylis ter de forma genérica.

1. Ativador COM do toast no Windows (resolvido no app; IR-19)
2. Resposta digitada no toast (resolvido no app; IR-19)
3. Saber se o `Avatar` tem foto e uma inicial só
4. `Popover` que abre sem tomar o foco
5. A largura do `Lottie` se perde na cópia da linha da `VirtualList` (IR-123)
6. Bloco de código do `Markdown` como no chat: **só a rolagem horizontal da linha longa** (o resto foi feito, IR-86)
8. GIF animado no `ImageView` e a pinça do touchpad para o controle (contorno no app; falta o GIF na bolha e o WebP animado; IR-11, IR-12)
9. Gravar vídeo da câmera (resolvido no app; IR-57)
11. Seletor de emoji sem o grupo das bandeiras (IR-13)
12. Botões na miniatura da barra de tarefas: ícone do catálogo, escondido/travado, lista que muda (IR-80)
13. Descrição acessível do contador da barra de tarefas (IR-61)
14. Conferência com o Narrador (IR-26)
15. Instalador: atalho do Menu Iniciar com o AppUserModelID e a limpeza na desinstalação (IR-132 a IR-134)
17. `remember_placement` por instância e a posição centrada sobre um form que não é o dono
18. Rolar a `VirtualList` por pontos (`scroll_by`, ou o `scroll_offset` gravável)
19. Cartão que abre com o mouse parado (*hover card*; IR-47, IR-72, IR-73)
20. Estado de um controle na linha da `VirtualList` que a medida enxergue
22. Captura da tela ou de uma janela com o seletor do sistema e o som do computador
23. Linha da `VirtualList` que cresce com uma lista dentro (resolvido no app para texto; falta para conteúdo rico)
24. Um ícone do catálogo em pixels, sem controle (`Ui::icon_rgba`)
25. `GridLayout` que divide a altura entre as linhas
26. O controle leve de vídeo da chamada (IR-25)
27. O resto do Mermaid: molduras de `subgraph` e blocos, `autonumber`, ativação, curvas e outros tipos (IR-10)
30. O som do `VideoPlayer` fora de 1x e a documentação do `volume`
31. O alinhamento horizontal no `Label` com `markup` (e o alinhamento por parágrafo)

(O pedido 16 foi conferido: já existe no Aylis e não há o que pedir. Os pedidos 7, 10, 21, 28 e 29 foram feitos por inteiro, e o 6 em parte.)

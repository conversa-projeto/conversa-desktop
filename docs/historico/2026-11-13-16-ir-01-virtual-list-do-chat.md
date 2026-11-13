# 2026-11-13 · 16 · IR-01: a `VirtualList` do chat, na `aylis-conversa`

- **Fluxo:** Aylis (antes Iron)
- **Tipo:** código (no Aylis) | documentação
- **Itens:** IR-01 (doc 09); `TODO.md` 3.1 (IR-01, partes 1 a 3, e o teste da IR-01)
- **Branch:** `iron`; na `aylis-conversa`, sem commit (o commit espera a autorização do responsável, doc 00 §4)
- **Commits:** `4382f88` (neste repositório); na `aylis-conversa`, nenhum ainda

## Contexto
A Etapa 3 começa pela 3.1: as pendências do Aylis que a lista de mensagens precisa. Sem a IR-01 não há lista de mensagens boa (doc 04, R4): a `VirtualList` do Aylis não ancorava no fim, só avisava "carregar mais" no fim, perdia a fração rolada ao inserir no começo, o `refresh()` refazia as somas inteiras e ela não desenhava barra. O Kotlin resolve com `LazyColumn` + `ManterNoTopo`; o web, com o `useScrollManager`.

## O que foi feito
Na worktree `C:\Users\danie\Desktop\GIT\aylis-conversa` (branch `aylis-conversa`, sobre o `3255a77`), seguindo o `CLAUDE.md` do Aylis (nomes em inglês, texto em pt-BR, tudo com nome no registro):

- `crates/aylis-controls-base/src/recycler.rs`:
  - `anchor` (`start`/`end`, enum `ListAnchor`): com `end`, a lista abre no fim, poucos itens ficam encostados embaixo (como a conversa que começa), e a lista no fim continua no fim quando chegam itens ou quando a área cresce; com a pessoa lendo mais acima, nada pula;
  - `load_more_at` (`end`/`start`/`both`, enum `LoadMoreAt`) e o evento novo `on_load_previous`, perto do começo, uma vez por quantidade (para buscar as mensagens antigas);
  - os métodos do registro `scroll_to(index, align, offset)` (`start`/`center`/`end`, enum `ScrollAlign`), `insert_items(at, count)` e `invalidate_sizes(from, count)`, com as funções do Rust de mesmo nome (`VirtualList::scroll_to_item`, `insert_items`, `invalidate_sizes`):
    - `insert_items` move as linhas junto com os itens (a linha continua com o mesmo item, sem `on_bind` de novo) e devolve o primeiro item à vista ao mesmo pixel, guardando o item e a fração rolada (`pinned`);
    - `invalidate_sizes` refaz as somas só do trecho e desloca o resto pela diferença;
  - `scroll_bar`: a barra de rolagem com a cor do tema (`text_muted`), numa calha própria que se arrasta (o clique vai primeiro aos filhos, então a barra não pode ficar por cima das linhas; os itens ficam 10 px mais estreitos);
  - `VirtualList::item_extent` (a largura de cada item, sem a calha: a medida para a altura de um texto que quebra) e `scroll_offset`;
  - dois defeitos antigos corrigidos de passagem:
    - a lista que começava vazia não criava as linhas quando `item_count` crescia (só o `resized` sincronizava; agora vale depois da primeira medida, `synced`);
    - a lista media a área pelo tamanho desenhado (`height`) e não pelo real (`bounds`): ocupando o form (`align: client`, como vai ser a lista de mensagens), ela não acompanhava a janela.
- `crates/aylis-controls-base/src/lib.rs`: exporta `ListAnchor`, `LoadMoreAt` e `ScrollAlign`.
- `crates/aylis-controls/tests/virtual_list.rs`: 7 testes novos (12 no arquivo):
  - `inserting_60_at_the_top_keeps_the_same_item_on_the_same_pixel` (o "pronto quando" do doc 09: 100 mil itens de altura variável, rolados com uma fração do item de cima já passada do topo);
  - `the_end_anchor_opens_at_the_end_and_follows_only_when_at_the_end` (inclusive a lista que ocupa o form e a janela que cresce);
  - `with_the_end_anchor_few_items_rest_at_the_end`;
  - `near_the_start_it_asks_for_the_previous_once`;
  - `scroll_to_puts_the_item_at_the_start_the_center_or_the_end` (pelo `invoke`, como o JSON e o protocolo usam);
  - `invalidate_sizes_redoes_the_sums_and_keeps_the_first_visible_item`;
  - `the_scroll_bar_has_its_gutter_and_drags_the_list`.
- `crates/aylis-ide/resources/locales/properties.tsv`: os rótulos de `load_more_at` ("Carregar mais em") e `scroll_bar` ("Barra de rolagem") nos 12 idiomas (o `anchor` já tinha, "Âncora").
- `resources/components.json` (`update_catalog`), `docs/funcionamento.md` (a seção da `VirtualList`, "Chat") e as páginas da Landing refeitas (`docs`: `VirtualList.md`, `DataRepeater.md` e o guia `funcionamento.md`; as outras 232 páginas e 4 imagens que a ferramenta regravou sem mudança de conteúdo, só o fim de linha, ou com a data e a GPU desta máquina, voltaram como estavam).
- `docs/ajustes-pendentes.md` da worktree: a seção "Pedidos do cliente desktop do Conversa", com a IR-01 e um achado de passagem que não foi mexido (duas linhas `sizes` no `properties.tsv`; a página da `VirtualList` mostra "Tamanhos da câmera").
- Neste repositório: doc 09 (a IR-01 feita na worktree), `TODO.md` 3.1 e este registro.

## Como foi verificado
- `cargo test -p aylis-controls --test virtual_list`: 12 passam; `cargo test -p aylis-dbcontrols --test virtual_list` (a `DataRepeater`, que embrulha a lista): 3 passam.
- **Provocações** (cada parte nova quebrada de propósito, o teste dela rodado, o arquivo restaurado com a data atual e o mesmo hash): as 8 pegas — o `insert` sem mover o item preso, o `restore` sem seguir o fim, sem o `on_load_previous`, o `center` errado, o `invalidate_sizes` sem refazer as somas, a barra sem a calha, a guarda antiga (a lista que começa vazia) e a área pelo tamanho desenhado.
- Bateria "antes do commit" do Aylis (doc 09 §1), avisada antes (o Aylis mudou), na worktree com as mudanças:

  | Passo | Comando | Resultado |
  |---|---|---|
  | 1 | `cargo test --workspace --exclude aylis-platform-winit --no-fail-fast` | 318 executáveis: **1293 passam, 10 falham, 38 ignorados**; nenhuma falha no que mudou |
  | 2 | `cargo test --release -p aylis-controls --test giant_screen` | passou |
  | 3 | `cargo check -p aylis-controls-base -p aylis-controls --target wasm32-unknown-unknown` | passou |
  | 4 | `cargo ndk -t x86_64 -P 26 check -p aylis-controls-base -p aylis-controls` | passou |

  Os testes que olham o que mudou passam: `virtual_list` (12 e os 3 da `DataRepeater`), os rótulos da IDE (`aylis-ide --test ide`, 54), o catálogo (`aylis-remote --test catalog`) e as classes (`aylis --test classes`). As 10 falhas, comparadas com a linha de base de 2026-11-09 (registro `2026-11-09-05`):
  - **da máquina, já na linha de base (5):** `aylis-host` `sessions_in_python`, `sessions_in_java`, `java`, `python_backend_with_sqlite_round_trip` e `a_python_backend_sends_from_other_threads_and_posts_to_the_main_one` (sem Python; Java 8 antes do 17 no `PATH`);
  - **do código do Aylis, já na linha de base (1) e com a mesma causa (1):** `aylis-demos` `every_web_class_is_in_exactly_one_family` e `aylis-build` `the_page_registers_only_the_light_families` (teste novo desde o Iron): as famílias da documentação ao vivo saem vazias da fachada (`crates/aylis/src/lib.rs`, não mexida);
  - **da placa de vídeo (2):** `aylis-3d --test gpu` (crate que não existia no Iron), "GPU: Parent device is lost"; sozinho, falha 1 dos 6;
  - **intermitente (1):** `aylis-ide --test mcp` `an_agent_drives_the_project_over_mcp`, conexão TCP local derrubada (`ConnectionReset`); sozinho, os 4 passam.
- Espaço: o `target/` do app foi limpo antes (`cargo clean`, 6,2 GB; o da worktree já tinha 4,3 GB); o C: ficou com 17,2 GB livres no fim.

## Decisões
- `anchor` com `start`/`end`, não `top`/`bottom` (a proposta do doc 09): a lista também é horizontal, e `start`/`end` valem nos dois sentidos, como o `orientation`.
- Os anteriores num evento próprio (`on_load_previous`) em vez de o `on_load_more` dizer o lado: o argumento do `on_load_more` continua a quantidade, e quem já usa a lista infinita não muda.
- A barra numa calha, não por cima: no Aylis o clique chega primeiro aos filhos, e uma barra por cima das linhas não receberia o arrasto.
- O commit na `aylis-conversa` espera a autorização do responsável. Enquanto isso o app já enxerga a mudança, porque depende da worktree pelo caminho (a junção `app/.aylis/sdk`), e a 3.1 segue com a IR-03, a IR-02 e a IR-06 na mesma worktree.

## Pendências / próximos passos
- 👤 Autorizar o commit da IR-01 na `aylis-conversa` (pode ir junto com a IR-03, a IR-02 e a IR-06).
- O autor do Aylis confirma no `ajustes-pendentes.md` (e decide o rótulo duplicado de `sizes`).
- A lista de mensagens (3.4 em diante) usa `anchor: end`, `load_more_at: start`, `insert_items` e `scroll_to`.

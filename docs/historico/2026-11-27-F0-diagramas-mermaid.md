# 2026-11-27 · F0 · Etapa 9.9: os diagramas Mermaid desenhados nos blocos (IR-10)

- **Fluxo:** Extras e distribuição (etapa 9); também Aylis (antes Iron; worktree `aylis-conversa`)
- **Tipo:** código
- **Itens:** TODO 9.9; FC-511; ANX-08; IR-10; pedidos ao Aylis 10 e 27 (`docs/aylis/pedidos-ao-aylis.md`)
- **Branch:** `iron` (checkout principal) e `aylis-conversa` (a worktree do Aylis do app)
- **Commits:** — (sem commit e **sem build**, pela regra do responsável de 2026-11-27: a sessão principal compila e testa tudo no fim)

## Contexto
O desktop mostrava só o código do bloco ```` ```mermaid ````; o web desenha o diagrama no "Visualizar" do bloco (`composables/useMermaid.ts`, com a biblioteca do Mermaid; o inválido fica como código) e também o ```` ```mermaid ```` de dentro de um ```` ```md ```` (`substituirMermaidNoHtml`); o Kotlin tem o `DiagramaMermaid.kt`. O bloco de código do `Markdown` do Aylis acabou de ganhar a faixa com o "Visualizar"/"Código" (IR-86, registro `2026-11-27-60`, sem commit): o Mermaid entra no mesmo lugar.

**Sem baixar nada:** nada de JavaScript do Mermaid nem crate novo. O Aylis tem o `aylis-vector` (Lottie e SVG), mas desenhar pelo SVG pediria gerar o SVG do diagrama, o mesmo trabalho do layout mais uma volta; o `Markdown` já desenha pelo `Canvas` (o `fill_path`/`stroke_path` com tracejado existem). Então o desenho é um renderizador próprio, no `aylis-markdown`, para o subconjunto mais usado.

## O que foi feito

### Na `aylis-conversa` (sem commit e sem build)
Descrito por inteiro aqui porque os commits da worktree não saem da máquina (CLAUDE.md, "Aylis").

- **`crates/aylis-markdown/src/mermaid.rs`** (novo; `pub mod mermaid` no `lib.rs`):
  - a leitura (`parse(code) -> Option<Diagram>`):
    - **fluxograma** (`graph`/`flowchart`, `TD`/`TB`/`BT`/`LR`/`RL`, o sentido vazio é `TD`; o resto da linha do cabeçalho depois do `;` são comandos): os nós `A`, `A[ ]`, `A( )`, `A([ ])`, `A(( ))`/`A((( )))`, `A{ }` e as outras formas (`[[ ]]`, `[( )]`, `{{ }}`, `[/ /]`, `[\ \]`, `>texto]`) como retângulo; o texto entre aspas (com o fechamento dentro dele), o `<br>` como quebra e as entidades `#quot;`/`&quot;`/`&amp;`/`&lt;`/`&gt;`; a classe `:::nome` pulada; as ligações `-->`, `--->`, `---`, `-.->`, `-.-`, `==>`, `===`, `<-->`, `--o`, `--x` (`Edge`: `arrow`, `both`, `dashed`, `thick`), o rótulo `-->|texto|` e `-- texto -->` (`-. texto .->`, `== texto ==>`); a cadeia na mesma linha, o `&` (`A --> B & C`) e o `;` fora dos textos; o nó definido depois troca o texto;
    - as linhas puladas: `classDef`, `class`, `style`, `linkStyle`, `click`, `subgraph`, `end`, `direction`, `accTitle`/`accDescr`, os comentários `%%` (e o `%%{init}%%`) e o cabeçalho YAML (`---`/`title:`/`---`);
    - **sequência** (`sequenceDiagram`): `participant`/`actor` (com `as`), as mensagens `->>`, `-->>`, `->`, `-->`, `-x`, `--x`, `-)`, `--)` (o `+`/`-` da ativação sai do destino), a mensagem para si mesmo, as notas `Note left of A`/`right of A`/`over A` e `over A,B`; puladas: `autonumber`, `activate`, `deactivate`, `title`, `loop`, `alt`, `else`, `opt`, `par`, `and`, `rect`, `critical`, `break`, `box`, `option`, `end`;
    - **o que não se entende dá `None`** (outro tipo: classe, estado, Gantt, pizza, ER...; uma linha que não se lê; mais de 150 nós, 300 ligações, 30 participantes ou 300 passos): o bloco fica só com o código, sem o "Visualizar", como o web faz com o inválido;
  - o desenho (`draw`, `draw_fit`, `natural_width`), com peças de papéis (`Shape`: `Rect`, `Polygon`, `Polyline`, `Text`; `Tone`: `Node`, `NodeBorder`, `Line`, `Text`, `Note`, `NoteBorder`, `Background`) e tudo proporcional à fonte:
    - **fluxograma em camadas** (um Sugiyama curto): as ligações de volta pela busca em profundidade (o ciclo conta ao contrário: `flowchart_ranks`), a camada pelo caminho mais longo (Kahn), um ponto de passagem em cada camada que a ligação longa atravessa, a ordem pelo baricentro dos vizinhos (6 voltas, descendo e subindo) e a posição puxada para a média dos vizinhos sem sobrepor (`place`: a média do empurrão para a direita e para a esquerda; 4 voltas); o vão entre as camadas cabe o rótulo da ligação, posto no trecho do meio dela, com o fundo do bloco atrás; o `BT` e o `RL` espelham; a ligação sai da borda da forma (`clip_to_shape`: o retângulo, o losango e o círculo) e termina na base da ponta (o triângulo cheio); a volta para o mesmo nó é um laço à direita (embaixo, de lado); o losango é o menor que contém o texto (x/a + y/b ≤ 1);
    - **sequência**: as caixas dos participantes em cima e embaixo (como o Mermaid), as linhas da vida tracejadas, a distância entre os centros que cabe as caixas, os textos das mensagens e as notas de lado, as mensagens de cima para baixo (a resposta tracejada), a mensagem para si mesmo num laço, as notas no tom do achado;
    - o `draw_fit`: mais largo que o espaço, de novo numa fonte menor (até a metade); o `natural_width` dá a largura para a bolha do app;
  - testes (14): `reads_a_flowchart_with_shapes_and_labels`, `reads_the_link_kinds`, `reads_groups_chains_and_skips_styles`, `reads_quoted_labels_and_the_header`, `what_is_not_understood_is_none`, `reads_a_sequence_diagram`, `ranks_follow_the_longest_path_and_break_cycles`, `top_down_layers_go_down_without_overlap`, `the_direction_turns_the_drawing`, `edges_start_and_end_on_the_borders`, `cycles_and_self_loops_draw`, `the_diamond_contains_its_text`, `a_wide_drawing_shrinks_to_fit`, `draws_a_sequence_diagram`.
- **`crates/aylis-markdown/src/layout.rs`** (por cima da IR-86 do outro agente, com edições pequenas):
  - `Item::Outline` (a borda de um retângulo) e `Item::Path` (o polígono fechado ou a linha de vários trechos, com o fundo, a borda e o tracejado); o `Item::rect` deles;
  - no `chat_code`: com o `mermaid` no `previews` e o texto entendido, o bloco tem prévia (o `has_preview` no lugar do `preview.is_some()` da pílula) e o "Visualizar" mostra o desenho (o `diagram`); o "Código" e o que não se entende continuam pelo `page_code`;
  - no `block`: o ```` ```mermaid ```` de dentro da prévia de um `md` (o `in_preview`), com o `mermaid` no `previews`, também vira desenho; o que não se entende fica como código de página;
  - o `Builder::diagram`: o fundo do bloco, o desenho centrado (o `draw_fit` na largura menos 12 de cada lado; a fonte a 90% do corpo), as cores da paleta (o nó no tom do link a 12% com a borda a 80%, as ligações na cor apagada, o texto na do bloco, a nota no fundo do achado, a borda da nota na `border`); os textos com a separação de cópia (o primeiro leva a de antes, os outros um espaço);
  - testes: `a_mermaid_block_previews_the_drawing`, `a_mermaid_sequence_previews_the_drawing`, `a_mermaid_block_not_understood_keeps_the_code`, `a_mermaid_inside_an_md_preview_draws`, `a_wide_mermaid_drawing_fits_the_block`.
- **`crates/aylis-markdown/src/lib.rs`**: o `pub mod mermaid`; o desenho do `Outline` (`stroke_rect`) e do `Path` (o `aylis_core::Path` com `fill_path`/`stroke_path`, tracejado 4/3 vezes a espessura); a documentação do `code_previews` com o `mermaid`.
- `docs/lottie-svg-markdown-webview.md` (o `mermaid` no `code_previews`) e `docs/ajustes-pendentes.md` da worktree (a IR-10, para o autor do Aylis).
- Sem propriedade nova (o `mermaid` é mais um valor do `code_previews`): o `components.json`, o `properties.tsv` e as traduções não mudam.

### No app
- `app/forms/chat/chat.json`: o `mermaid` no `code_previews` dos 7 `Markdown` das bolhas (`"md, markdown, csv, tsv, mermaid"`); `aylis-tool generate app/Conversa.aylisproj`.
- `app/rust/src/telas/chat/ligacao.rs`: a largura da bolha com o ```` ```mermaid ```` entendido é a do desenho (`aylis::markdown::mermaid::natural_width`, na fonte a 90% do corpo, como o Aylis monta) mais o padding da prévia, no mínimo a da faixa com o "Visualizar" (260); o `eh_linguagem_mermaid` do `conversa-modelo` (já existia).
- `app/rust/src/telas/chat/mod.rs`: a documentação do `escrever_o_bloco_de_codigo` com o Mermaid.
- `app/rust/tests/codigo_no_chat.rs`: `o_bloco_mermaid_aparece_desenhado_e_o_codigo_mostra_o_texto` (o form pede o `mermaid`; os nós e o rótulo desenhados, sem o código cru; a bolha com 260 ou mais; o `pie` como código e um só "Visualizar"; o clique no "Código" mostra o texto, guarda o `code_raw` e tira pelo menos 5 caminhos) e a foto `fotos_do_mermaid_no_chat` (`--ignored`: o fluxograma e um diagrama de sequência em `target/fotos/chat-mermaid.png`).

## Como foi verificado
- **Nada compilado nem rodado** (regra do responsável de 2026-11-27). A sessão principal deve rodar, com o `CARGO_TARGET_DIR` próprio para o Aylis:
  - na `aylis-conversa`: `cargo test -p aylis-markdown` (os 14 do `mermaid.rs` e os 5 `a_mermaid_*` do `layout.rs`), `cargo clippy -p aylis-markdown --all-targets -- -D warnings` (pode reclamar de `needless_range_loop` no `place` e no `along_at`) e a bateria "antes do commit" do Aylis (doc 09 §1);
  - no app: `cargo test -p conversa --test codigo_no_chat`, `cargo fmt -p conversa` e a foto `cargo test -p conversa --test codigo_no_chat fotos_do_mermaid -- --ignored` (olhar o `chat-mermaid.png`: o TODO 9.9 pede "um diagrama do web aparece desenhado").
- **Provocações a fazer** (cada uma deve fazer o teste falhar; desfazer e conferir a data do arquivo, CLAUDE.md):
  1. tirar o `mermaid` do `code_previews` do `chat.json` → o `o_bloco_mermaid_aparece_desenhado_*` falha (o nó não aparece; o código cru sim);
  2. no `chat_code`, voltar o `if has_preview` para `if preview.is_some()` → o `a_mermaid_block_previews_the_drawing` falha (sem botões);
  3. no `node`, tirar o ramo do texto entre aspas (sempre o primeiro fechamento) → o `reads_quoted_labels_and_the_header` falha (o "um ] dois");
  4. no `mark_back_edges`, não marcar a volta (`1 => {}`) → o `ranks_follow_the_longest_path_and_break_cycles` falha (o Kahn não chega ao C);
  5. no `node_size`, o losango com `a = p` → o `the_diamond_contains_its_text` falha;
  6. no `draw_fit`, sem o segundo `draw` → o `a_wide_drawing_shrinks_to_fit` e o `a_wide_mermaid_drawing_fits_the_block` falham;
  7. no `draw_flowchart`, sem as passagens das ligações longas (a cadeia só com `u` e `v`) → o `edges_start_and_end_on_the_borders` falha (2 pontos);
  8. no `sequence`, sem o `trim_start_matches(['+', '-'])` → o `reads_a_sequence_diagram` falha (o participante "+C");
  9. no `ligacao.rs`, sem o ramo do mermaid → a largura cai para a do código (o "a faixa com o Visualizar cabe" ainda passa pelo mínimo de 260: provocar com um fluxograma largo, `graph LR` com três nós compridos, e conferir a bolha mais larga com o ramo).

## Decisões
- **Renderizador próprio no `aylis-markdown`**, não no `aylis-vector` (SVG): o `Markdown` já desenha os blocos pelo `Canvas`, e o desenho fica nas peças do `Layout` (a medida da altura, o corte do bloco recolhido, a seleção dos textos e a pintura por um caminho só).
- **Só o subconjunto mais usado**; o resto (a moldura do `subgraph` e dos `loop`/`alt`, a ativação, a numeração, as curvas, os outros tipos e o tema do `%%{init}%%`) fica para depois. Uma linha estranha derruba o desenho inteiro (fica o código), para não desenhar um diagrama errado.
- As cores são da paleta do tema (o link, a apagada, o achado, a `border`), sem cor solta: no tema escuro saem do mesmo jeito.
- A bolha pede a largura natural do desenho; acima do teto dela, o Aylis refaz o desenho numa fonte menor (até a metade) e, ainda maior, o que passar fica cortado.
- `ANX-08` como `t` na página dos recursos: o fluxograma e a sequência estão escritos; falta compilar e testar.

## Pendências / próximos passos
- Compilar, rodar os testes e as provocações e olhar a foto (a sessão principal).
- A moldura do `subgraph` (o título e o retângulo em volta dos nós) e dos blocos da sequência (`loop`, `alt`, `opt`, `par`), a numeração do `autonumber`, as barras da ativação: um pedido novo ao Aylis (o 27 do `docs/aylis/pedidos-ao-aylis.md`).
- Os outros tipos (classe, estado, Gantt, pizza, ER, jornada): continuam só código.
- Commit na `aylis-conversa` com a bateria "antes do commit" (o hash aqui e no doc 09).

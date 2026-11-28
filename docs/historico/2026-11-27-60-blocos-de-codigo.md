# 2026-11-27 · 60 · Etapas 7.14 e 7.32: o bloco de código com a faixa, o recolher, a prévia e a tabela CSV (IR-86 e IR-87)

- **Fluxo:** Ações sobre mensagens (etapa 7); também Aylis (antes Iron; worktree `aylis-conversa`)
- **Tipo:** código
- **Itens:** TODO 7.14 (o cabeçalho, o "Copiar"/"Copiado!", o "Expandir código"/"Recolher código") e 7.32 (a tabela como visual do bloco); FC-510, FC-529; MSG-15, MSG-26; IR-86, IR-87; pedidos ao Aylis 6, 7 e 20 (`docs/aylis/pedidos-ao-aylis.md`)
- **Branch:** `iron` (checkout principal) e `aylis-conversa` (a worktree do Aylis do app)
- **Commits:** — (sem commit e **sem build**, pela regra do responsável de 2026-11-27: a sessão principal compila e testa tudo no fim)

## Contexto
O Markdown e o realce da bolha estavam prontos (`97a891b`, registro `2026-11-24-71`), com o contorno da IR-86: a linguagem numa linha em itálico acima do bloco, o "Copiar" do canto do Aylis e o bloco sempre inteiro. Faltavam, como no web (`MessageContent.vue`, `BolhaCodigo.vue`, `utils/codeBlocks.ts`, `utils/tabelaCsv.ts`):
- a faixa de cima com a linguagem (ou "code") e o "Copiar"/"Copiado!" (2 s);
- o recolhido em 240 (`max-h-60`) com o degradê e o "Expandir código"/"Recolher código";
- o "Visualizar"/"Código" do ```` ```md ```` e a tabela do ```` ```csv ````/```` ```tsv ```` (MSG-26: os números à direita, o "Copiar" dos dados originais);
- o realce de sql, html, css e bash (IR-87).

**Por que no Aylis, e não no app:** a bolha inteira é um `Markdown` só, e o bloco fica no meio do texto, desenhado pelo controle. O contorno no app pediria partir a bolha em vários controles criados no código (um por bloco, com a faixa por cima) dentro da linha da lista virtual, contra a regra do visual no form; a faixa por links do Markdown (`[Expandir](esquema:…)`) não resolve o "Copiar" do bloco recolhido nem a tabela. O doc 09 já trazia a proposta no `Markdown` (IR-86) e no `syntax.rs` (IR-87).

## O que foi feito

### Na `aylis-conversa` (sem commit e sem build)
Descrito por inteiro aqui porque os commits da worktree não saem da máquina (CLAUDE.md, "Aylis").

- **IR-86**, `crates/aylis-markdown/src/layout.rs`:
  - `Palette::code_blocks: Option<CodeBlocks>`: `max_height`, `previews` (as linguagens, em minúsculas), `open` e `raw` (os números dos blocos), `header_bg` e os `labels` (`CodeLabels`, pelo `aylis_core::tr`: "code", "Copiar", "Copiado!", "Expandir código", "Recolher código", "Visualizar", "Código"); o `shape_key` (a chave da medida da altura) passa a levar o `code_blocks`;
  - `Item::Copy` com o `header` (na faixa: só o texto); `Item::Fade` (o degradê); `Item::CodeButton` (o "Visualizar"/"Código" e a faixa de baixo, com o número do bloco e o `CodeAction`); `Layout::code_button_at`;
  - o `Builder` numera os blocos (`code_index`) e, com o `code_blocks`, monta cada um pelo `chat_code`: a faixa (o `text-[10px]`, o `py-1` e o `px-3` do web; a pílula do "Visualizar"/"Código" à esquerda do "Copiar"), o conteúdo (o código, pelo `page_code`, que é o bloco de página de antes, agora com o `copy` e o `radius`; ou a prévia) e, mais alto que o `max_height`, o corte (`clip_items`), o degradê de 48 e a faixa de baixo. Sem as abas por linguagem;
  - a prévia (`preview_blocks`): o `md`/`markdown` pelo próprio `parse`, montado com o `in_preview` (os blocos de código de dentro ficam como numa página, sem número, e o link dos `spans`, como `[@Ana](mention:7)`, `<mention:8>` ou a referência `[r]: mention:9`, vira só texto); o `csv`/`tsv` pelo `csv_table` (`csv_rows`, `csv_separator`, `table_number`: as regras do `tabelaCsv.ts`, com a quebra de dentro da célula como quebra de verdade);
  - o `Markdown.code_header` do tema (o `fill`) dá o fundo das faixas; sem ele, a cor `border`;
  - testes: `the_chat_code_block_has_a_header_with_the_language_and_copy`, `a_tall_chat_code_block_collapses_and_expands` (o "pronto quando" da IR: 240 mais a faixa, e o aberto inteiro), `csv_and_tsv_blocks_show_as_tables_with_view_and_code`, `md_blocks_preview_without_spans` e `block_numbers_read_and_write_the_lists`.
- **IR-86**, `crates/aylis-markdown/src/lib.rs`: as propriedades `code_header`, `code_max_height`, `code_previews`, `code_open`, `code_raw` e o evento `on_code_toggle` (`open:N`, `close:N`, `view:N`, `raw:N`); o `toggle_code` (a lista muda e o layout é refeito; `ctx.invalidate`); o "Copiado!" da faixa por 2 s (o `copied_at`, contado da primeira pintura depois do clique, com o `request_frame_at`); o desenho do `Fade` (um `Brush::Linear`) e do `CodeButton`; o cursor de mão e o clique que não começa seleção. Teste: `the_code_toggles_change_the_lists`.
- **IR-86**, o resto: `crates/aylis-core/src/messages.rs` (os textos novos em inglês e espanhol), `crates/aylis-ide/resources/locales/properties.tsv` (os rótulos das 5 propriedades nas 12 línguas), `resources/components.json` (o catálogo do `Markdown`, à mão, na ordem do `properties!`: o `aylis-tool update-catalog` pede o Aylis compilado) e `docs/lottie-svg-markdown-webview.md`.
- **IR-87**, `crates/aylis-controls-base/src/syntax.rs`: o `Mode` da tabela `Def` (`Code` nas 10 de antes; `Markup`, `Css` e `Shell` nas novas) e as tabelas `MARKUP` (`html`, `htm`, `xhtml`, `xml`, `svg`, `xaml`), `CSS` e `BASH` (`bash`, `sh`, `shell`, `zsh`, `shellscript`); o `markup_spans` (a tag, o atributo, o valor, a entidade e o `<!-- -->`; a tag aberta continua pelo `Carry::Tag`); no CSS, o seletor antes do `{`, a propriedade antes do `:` (com o `-` no nome) e a cor `#fff`; no shell, as variáveis e o `#` só no começo de uma palavra. O `LANGUAGES` com 13. O SQL já tinha vindo da `main` (0.12.0). Teste: `html_css_and_bash_are_built_in` (`crates/aylis-controls/tests/editing_extras.rs`).
- `docs/ajustes-pendentes.md` da worktree: as duas IRs, para o autor do Aylis.

### No app
- `app/forms/chat/chat.json`: nos `Markdown` das bolhas (`mdTextoAntesOutro`, `mdTextoOutro`, `mdReveladaOutro`, `mdTextoPostagem`, `mdTextoAntesPropria`, `mdTextoPropria`, `mdReveladaPropria`), `code_header: true`, `code_max_height: 240`, `code_previews: "md, markdown, csv, tsv"` e o `on_code_toggle` (`mdTexto_code_toggle`); no da resposta da postagem (`mdTextoResposta`, numa lista de dentro), só o `code_header` (sem recolher nem prévia, a altura não muda). `aylis-tool generate app/Conversa.aylisproj` (o handler novo no `generated/mod.rs`, no `forms.json` e no `code-sync.json`).
- `app/rust/src/telas/chat/mod.rs`:
  - o `escrever_o_bloco_de_codigo` só cerca o bloco (a linha em itálico saiu; o ```` ```md ```` vai cercado, como foi escrito, e a prévia é do `Markdown`); o `markdown_sem_mencoes` saiu (a prévia do Aylis não deixa o `mention:` virar menção);
  - `VisualDosBlocos` (o aberto e o "Código" de uma mensagem: `aplicar`, `abertos`, `como_codigo`, `vazio`);
  - testes: os dois do bloco com o Markdown novo, `o_bloco_md_vai_cercado_e_a_previa_nao_tem_mencao_de_mentira` e `o_bloco_csv_vai_cercado_e_a_previa_e_a_tabela` (a prévia montada pelo `Layout` do Aylis, como a bolha monta) e `o_visual_dos_blocos_guarda_os_abertos_e_os_em_codigo`.
- `app/rust/src/telas/chat/ligacao.rs`:
  - a largura da bolha com bloco de prévia cabe os dois visuais e a faixa (`LARGURA_MINIMA_COM_PREVIA`, 260): o md também na fonte do corpo; o csv/tsv também com a tabela (o `montar_tabela` do `conversa-modelo`, coluna a coluna);
  - `preencher_os_blocos` (o `code_open`/`code_raw` da mensagem nos `Markdown` da linha, só quando muda) e `bloco_alternado` (o clique guarda no form e pede o `invalidate_sizes` depois do handler).
- `app/rust/src/forms/chat/chat.rs`: o `Data::blocos` (por id da mensagem), o handler `mdTexto_code_toggle` e o `preencher_os_blocos` no `lstMensagens_bind` (também na cópia que mede).
- `app/rust/tests/codigo_no_chat.rs`: os dois testes de antes com o Markdown novo (a faixa desenhada, as propriedades do form, o "Visualizar" do md); `o_bloco_longo_fica_recolhido_e_o_clique_abre_e_fecha` (40 linhas: recolhido, o clique no "Expandir código" onde foi desenhado abre, a linha reaproveitada continua aberta, o "Recolher código" fecha) e `a_tabela_csv_aparece_e_o_codigo_mostra_os_dados` (as células, a largura da faixa, o "Código" com os dados como vieram, e o realce do html).
- `docs/auditoria-2026-11/09-pendencias-iron.md` (IR-86 e IR-87), `docs/aylis/pedidos-ao-aylis.md` (linhas 6 e 7; a 20, nova: o estado de um controle na linha da `VirtualList` não chega à cópia que mede), `TODO.md` (7.14 e 7.32) e a página dos recursos (`estado-desktop.json`: MSG-15 e MSG-26 em `t`).

## Como foi verificado
- **Nada compilado nem rodado** (regra do responsável): a sessão principal compila e roda a bateria do app e, no Aylis, `cargo test -p aylis-markdown`, `cargo test -p aylis-controls --test editing_extras`, `cargo test -p aylis-remote --test catalog` (o catálogo editado à mão), o teste dos rótulos das propriedades da IDE e o `messages.rs` (`every_language_has_the_same_keys`), com o `CARGO_TARGET_DIR` próprio (`%USERPROFILE%\.aylis\target-conversa`).
- O `chat.json` lido de novo como JSON depois da edição; o `aylis-tool generate` rodou sem erro.

### Provocações a fazer (cada uma com o teste que deve falhar; desfazer com a data nova)
1. `layout.rs`, `chat_code`: tirar o `clip_items` → `a_tall_chat_code_block_collapses_and_expands` (a linha 39 aparece) e, no app, `o_bloco_longo_fica_recolhido_e_o_clique_abre_e_fecha` (o "x40" desenhado).
2. `layout.rs`, `chat_code`: trocar `!blocks.raw.contains(&n)` por `true` → `csv_and_tsv_blocks_show_as_tables_with_view_and_code` (com o `raw`, ainda a tabela) e, no app, `a_tabela_csv_aparece_e_o_codigo_mostra_os_dados`.
3. `layout.rs`, `inlines`: tirar o `unlinked` da prévia → `md_blocks_preview_without_spans` e, no app, `o_bloco_md_vai_cercado_e_a_previa_nao_tem_mencao_de_mentira` (o `mention:7` vira link).
4. `layout.rs`, `blocks`: tirar o `&& self.pal.code_blocks.is_none()` das abas → `the_chat_code_block_has_a_header_with_the_language_and_copy` (aparecem abas).
5. `layout.rs`, `table_number`: devolver sempre `false` → `csv_and_tsv_blocks_show_as_tables_with_view_and_code` (a coluna dos números à esquerda).
6. `lib.rs`, `toggle_code`: trocar o `true` do `Expand` por `false` → `the_code_toggles_change_the_lists`.
7. `syntax.rs`: tirar o `comment_here` (o `#` abre comentário em qualquer lugar) → `html_css_and_bash_are_built_in` (o `fi` depois do `$#` sai como comentário).
8. `syntax.rs`, `markup_spans`: não guardar o `Carry::Tag` → `html_css_and_bash_are_built_in` (o `src` da linha de baixo).
9. `syntax.rs`: tirar o `css_selector` → `html_css_and_bash_are_built_in` (o `a` do `a {`).
10. `ligacao.rs`, `preencher_os_blocos`: não pôr nada → `o_bloco_longo_fica_recolhido_e_o_clique_abre_e_fecha` ("o form devolve o aberto à linha", depois do `refresh`).
11. `chat.json`: tirar o `code_header` do `mdTextoOutro` → `o_bloco_do_web_vai_cercado_com_a_linguagem_acima_e_sai_com_o_realce` (a propriedade e a faixa desenhada).
12. `ligacao.rs`: `LARGURA_MINIMA_COM_PREVIA` em 180 → `a_tabela_csv_aparece_e_o_codigo_mostra_os_dados` (a bolha mais estreita que 260; se a tabela já passar de 260, encolher os dados do teste).
13. `mod.rs`, `VisualDosBlocos::aplicar`: o `close` sem remover → `o_visual_dos_blocos_guarda_os_abertos_e_os_em_codigo`.
14. `ligacao.rs`, `bloco_alternado`: não pedir o `invalidate_sizes` → a conferir: `o_bloco_longo_fica_recolhido_e_o_clique_abre_e_fecha` mede o `Markdown`, que cresce sozinho (o `ctx.invalidate`); se passar, medir a linha (a altura da medida guardada da lista) e anotar aqui.

## Decisões
- A IR no Aylis, não o contorno no app (o motivo no "Contexto"). O estado do aberto e do "Código" fica no app (o form) e volta ao `Markdown` pelo `code_open`/`code_raw` no `on_bind`, porque a lista virtual mede a altura numa cópia da linha (pedido 20).
- A tabela do CSV é feita no Aylis (`csv_table`), com as regras do `tabelaCsv.ts`: o `conversa-modelo` não chega ao Aylis, e o Markdown da tabela (o `tabela_para_markdown`) não daria o "Código" nem o "Copiar" do original. As duas leituras ficam com os mesmos casos de teste.
- O "Copiar" e os outros textos novos do Aylis vão pelo `tr`: com o dicionário do app, o texto do próprio Aylis em português (a chave) quando o app não tem a tradução.

## Pendências / próximos passos
- Compilar, rodar os testes e as provocações; a foto `chat-codigo.png` (`--ignored`) para olhar a faixa, o recolhido e a tabela (👤).
- A rolagem horizontal da linha longa e da tabela larga (o web rola; aqui a linha termina em "…" e a tabela encolhe as colunas).
- O commit na `aylis-conversa` (depois da bateria "antes do commit" do Aylis) e, no app, o commit com este registro.

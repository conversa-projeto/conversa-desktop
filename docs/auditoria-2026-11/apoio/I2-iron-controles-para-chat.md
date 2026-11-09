# I2 — Iron: controles para um chat

Varredura de 2026-11-08 no Iron `db6f961` (só leitura do código). Caminhos relativos à raiz do repositório do Iron.

## 1. Lista de mensagens

**`ChatView`** (`crates/iron-controls-base/src/chat.rs:104`)
- `ChatMessage`: `id`, `author`, `text`, `time`, `mine`, `status` (none, pending, sent, delivered, read, failed), `reply` (autor e texto citados), `system`.
- Propriedade `show_authors`; evento `on_message_click` (id).
- API só em Rust: `add_message`, `message_mut`, `remove_message`, `clear`, `scroll_to_end` (as mensagens não são propriedade: não vão ao JSON nem ao protocolo).
- Fica preso no fim se já estava no fim (`stick_bottom`); só desenha o visível (l. 305); avatar com inicial, citação, ícones de status.
- **Lacunas:** só texto puro (sem imagem, áudio, reações, links, formatação); não seleciona nem copia; sem barra de rolagem; sem "carregar mais" no topo nem `scroll_to(id)`; clique só do botão esquerdo (sem menu por mensagem); cada mudança mede **todas** as mensagens (`relayout`, l. 176-240: O(n) por mensagem nova); cor do "lido" fixa (`#7DD3FC`, l. 389).

**`VirtualList`** (`crates/iron-controls-base/src/recycler.rs:60`) — o "modelo de item"
- Modelo = primeiro filho da lista ou um form inteiro (`item_form`), como um TFrame; linhas recicladas (+2 de folga).
- Propriedades `item_count`, `item_height`, `sizes` (`80;120;...`), `bindings` (`lblNome=nome`), `orientation`, `columns`; eventos `on_bind` (índice) e `on_load_more` (a 5 itens do fim).
- API: `item()`, `visible()`, `set_source(RowSource)`, `refresh`, `scroll_to(index)` (item no topo), `set_sizer(Fn(usize)->f32)`, `item_span`.
- Desempenho: teste com 1 milhão de itens (`crates/iron-controls/tests/virtual_list.rs:57`); exemplo `crates/iron-platform-winit/examples/infinite_list.rs`.
- Altura variável: o app calcula antes (pelo `sizer`, medindo com `ui.measure_text_wrapped`, `crates/iron-core/src/ui.rs:1509`); `refresh()` não refaz as somas das alturas (só `set_sizer` ou mudar propriedade; l. 226-240, 405-407).
- **Lacunas:** sem modo invertido/ancorado no fim (`scroll_to(último)` chega ao fim porque a posição é limitada); `on_load_more` só no fim, nunca no topo; inserir no começo só mantém a posição com `scroll_to(n)`, perdendo a fração rolada; sem barra de rolagem.

**Outros:** `DataRepeater` (`crates/iron-dbcontrols`, a mesma lista ligada a dataset); `Frame` (`basic.rs:329`, o TFrame), `Ui::create_form`, `clone_component`; `ScrollBox` (`containers.rs:43`, não virtualizado: `scroll_position`, `on_scroll`, `on_end_reached`, `scroll_into_view`, `pull_to_refresh`, `smooth`); `ChatBubble` (`quasar.rs:1453`, balão avulso sem altura automática); `ListView` (`lists.rs:688`, título/detalhe/imagem em altura fixa, sem contador).

## 2. Texto

- **`Label`** (`basic.rs:529`): `wrap`, `trimming`, `auto_size` (altura pelo texto, l. 628), `highlight`; `markup` só `<b>`, `<code>`, `<br>` (l. 686), com "Cascadia Code" fixa no código (l. 736); `hit_test=false`: não seleciona nem copia.
- **`Markdown`** (`crates/iron-markdown/src/lib.rs:30`): CommonMark com tabelas, riscado e listas de tarefas; blocos de código com realce (Rust, Python, JSON, Pascal, TS/JS, C#, Java, Go, C/C++; `syntax.rs`), abas por linguagem e botão Copiar; links por `on_link`; imagens pelo `ctx.resource` (`layout.rs:768`; URL remota não conferida); seleção com o mouse, Ctrl+C/Ctrl+A e menu Copiar. Rola por dentro, **sem altura automática** (só `content_height()` em Rust); sem menções. O texto copiável é o item 34 do `AJUSTES-PENDENTES.md` (feito, esperando o autor).
- `RichEditor` com `read_only` mostra HTML simples.
- **Emoji colorido:** Direct2D desenha com `D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT` (`crates/iron-d2d/src/lib.rs:1464`) e pega a Segoe UI Emoji pelo fallback do DirectWrite; Skia usa o `Paragraph` com as fontes do sistema (`iron-skia/src/lib.rs:46,110`); nos modos de texto `layout`/`core`, caractere que as fontes do projeto não têm volta para o renderizador (`crates/iron-core/src/textcore.rs:9-11`). Risco: a Noto Color Emoji está no catálogo (`resources/fonts/notocoloremoji`), mas o `core` desenha pelo contorno (`textcore.rs:294-302`), sem letra colorida — registrar a Noto como fonte do projeto no `core` pode sair sem cor (não testado).
- **`EmojiPicker`** (`emoji.rs:60`): `filter`, `recent`, `max_recent`, `on_select`; busca em português e inglês, 9 grupos + recentes; 1.897 emojis (`resources/emoji/emoji.tsv`, `iron-tool emoji`). **Tom de pele: não encontrado** (o `.tsv` tira as variações e o `emoji.rs` não aplica o tom).

## 3. Campo de digitação

- **`Memo`** (`memo.rs:36`): `wrap`, `placeholder`, `border`, `max_length`, `spellcheck` + `language` (`ISpellChecker` no Windows, `textassist_win.rs`), `autocomplete`, `sel_*`, `on_change`.
  - Enter sempre insere linha (l. 1204): para enviar, `on_key_down` + `ui.suppress_key()` (`crates/iron-core/src/keyflow.rs:43`), conferindo o Shift.
  - Sem altura automática: calcular no `on_change` com `measure_text_wrapped`.
  - Menção com @: `Memo::show_suggestions(Vec<Suggestion>, start)` e `index_rect` (`memo_code.rs:359,446`) servem, mas são API do editor de código, não testada para isso; `set_highlights` (l. 352) destaca. O `AutoComplete` (`autocomplete.rs:23`) é de uma linha.
- **`RichEditor`** (`rich_editor.rs:783`): negrito, itálico, sublinhado, riscado, link, títulos, listas, `toolbar`, `html`, `on_change`; **sem** código em linha, menção, corretor; cola só texto puro.
- **Colar imagem/arquivo: não encontrado** (área de transferência só `get_text`/`set_text`, `crates/iron-core/src/platform.rs:42-45`). Arrastar do sistema chega pelo `Ui::drop_files` (`crates/iron-core/src/input.rs:290`), mas só `FileInput`, `FileDropZone` e `Uploader` aceitam.
- **IME:** só `Ime::Commit` (`crates/iron-platform-winit/src/lib.rs:1452`); sem Preedit nem `set_ime_cursor_area` (o texto em composição não aparece no campo).

## 4. Imagens

- Decodificação pelo renderizador: Direct2D pelo WIC e só o primeiro quadro (`iron-d2d/src/lib.rs:2005-2010`; PNG, JPEG, BMP, GIF, TIFF, ICO; WebP/HEIC conforme os codecs do Windows, não conferido); Skia: PNG, JPEG, WebP…
- **GIF animado: não encontrado.**
- Limites: 16.384 px por lado e 100 megapixels (`crates/iron-core/src/image.rs:15-19`); cache padrão de 96 MB e 256 arquivos.
- `ImageView` (`image.rs:16`): `image` (asset), `set_picture(Image)` para bytes baixados, `fit`, `radius` (redonda com metade do lado).
- `Avatar` (`widgets.rs:361`): `display_name`, `image`, `presence`, `set_picture`, iniciais e cor pelo nome; `AvatarGroup`.
- Miniatura: não há gerador (o `fit` reduz na pintura, com a imagem inteira decodificada).
- **Visualizador de imagem com zoom e arrasto: não encontrado** (o `DocViewer` faz isso só para documentos; `CropBox` recorta).
- `Svg` (`crates/iron-vector/src/controls.rs:211`): `source`, `color`, `fit`, `highlight`, `zoom_to`.
- `Lottie` (`controls.rs:67`): `source` (`noto:nome`, 55 animações), `playing`, `repeat`, `speed`, `position`, `fit`; sem texto, imagens, efeitos, expressões; sem evento de fim; licença CC BY 4.0 (crédito no app).

## 5. Outros controles

- Menus: `PopupMenu` (`menus.rs:250`; propriedade `popup_menu` de qualquer controle ou `PopupMenu::popup(ui, menu, at)`), `MenuItem` (`icon`, `shortcut`, `checked`, `danger`), `MainMenu` (desenhada pelo Iron).
- Abas e painéis: `TabControl`, `TabStrip`, `NavigationDrawer` (`navigation.rs:41`), `SideSheet` (`platform.rs:365`), `NavigationRail`, `Splitter` (`containers.rs:470`), `Expander`, `AppBar`, `TitleBar`.
- Diálogos sem bloquear: `MessageDialog`, `message_dlg`, `confirm`, `show_message` (`system.rs:410-609`).
- Avisos na janela: `Snackbar` (`feedback.rs:41`), `notify()` (pilha, `feedback.rs:389`), `toast()` (`system.rs:697`, cores fixas), `Banner`.
- Dica: `hint` (balão depois de ~1 s, `crates/iron-core/src/input.rs:220`).
- Contadores: `Badge` com `target` (`widgets.rs:87`); número na barra de tarefas (`taskbar.rs`) e na bandeja (`tray.rs`).
- Ícones: `Icon` e `Button.icon` (`pacote:nome`): Material Symbols (~3.900; normal, rounded, sharp) e Fluent (~2.500) em `resources/icons`; SVG próprio por `register_icon` (`docs/fontes-e-icones.md`).
- Progresso: `ProgressBar`, `ProgressCircle`, `SkeletonLoader`, `ActivityIndicator` com `kind=dots` (serve de "digitando", `widgets.rs:718`).
- Áudio na conversa: `Waveform` (`chat.rs:407`; `set_peaks`/`set_samples`, `position`, `duration`, `seek_bar`, `on_seek`), `SeekBar`, `TrackBar`, `LevelMeter`, `RecordButton`.
- Mídia (`crates/iron-media`): `MediaPlayer`, `VideoPlayer`, `Microphone`, `CameraView`, `AudioMixer` (detalhe em I3).
- Documentos: `DocViewer` (PDF, XLSX/XLS/ODS/CSV, texto de DOCX/ODT; sem PPTX).
- Também: `MapView` (OpenStreetMap, marcadores), `Chart`, `WebView` (WebView2 por cima do canvas), `Uploader`, `MediaCard`.

## 6. Tema

- Mais de 30 temas prontos (`docs/temas.md`).
- Cores do tema (`crates/iron-core/src/theme.rs`): `background`, `surface`, `surface_2`, `text`, `text_muted`, `primary` (+ `_hover`, `_pressed`, `_soft`, `_container`), `on_primary`, `border`, `success`, `warning`, `danger`, `info` (+ `_soft`), `selection`, `focus_ring`, `presence_*`.
- Paleta própria: tema JSON (`base`, `colors`, `fonts`, `styles`) ou `colors` do `.ironproj` com valor `dark`/`light` e opacidade (`nome/NN`) (`crates/iron-core/src/palette.rs`; `ui.set_palette`); cor escrita por nome é recalculada quando o tema troca.
- Diretriz do Iron: nenhuma cor ou fonte fixa no código dos controles (`ctx.colors`, `ctx.font`).
- Trocar em execução: `ui.set_theme(...)` (`ui.rs:1258`), `theme` por controle, mistura por classe.
- **Seguir o claro/escuro do sistema: não encontrado.** Importar estilo do FMX: não (cores passadas à mão; `docs/design/cores.md` deste repositório).

## 7. Animações

- `Ui::animate` (qualquer propriedade numérica ou de cor; `crates/iron-core/src/anim.rs:331`), `FloatAnimation`/`ColorAnimation` com gatilho, curvas (`cubic-bezier`), `Ui::transition` (esmaecer, deslizar; `transition.rs:76`).
- Gaveta e `SideSheet` não animam sozinhos; `ChatView` não anima a entrada.
- "Parado não gasta": o relógio só roda com animação; o `Lottie` pede quadro só enquanto toca; o `ActivityIndicator` pede quadro enquanto `active` (desligar quando o "digitando" acabar).

## 8. Lacunas para um chat (resumo)

1. Nenhuma lista de mensagens com conteúdo composto (o `ChatView` é só texto): o caminho é `VirtualList` + modelo de item + alturas calculadas pelo app.
2. A `VirtualList` não ancora no fim, não avisa no topo e não mede os itens.
3. Texto selecionável numa lista: o `Label` não seleciona; o `Markdown` não ajusta a altura.
4. Área de transferência só com texto.
5. IME sem composição no campo.
6. Sem editor rico com menção e código em linha; o `Memo` não cresce sozinho.
7. GIF animado e visualizador de imagem com zoom: não encontrados.
8. Seletor de emoji sem tom de pele; cor do emoji depende do renderizador.
9. Sem seguir o tema do sistema.
10. Sem pilha de chamadas de voz/vídeo.

Pendências do Iron que tocam nisso (`AJUSTES-PENDENTES.md`): a camada de rolagem que a `VirtualList` e o `Memo` vão usar (perto da l. 569); a altura da linha muda quando o emoji cai na fonte do sistema (l. 709).

# 2026-11-28 · 50 · Campo rico, fase 1: os objetos no meio do texto do `Memo` (IR-30)

- **Fluxo:** Aylis (antes Iron; worktree `aylis-conversa`)
- **Tipo:** código
- **Itens:** IR-30, FC-416, FC-415, FC-526; ENV-21, ENV-28; TODO 4.16, 7.1; pedido 21 ao Aylis
- **Branch:** `aylis-conversa` (no Aylis); `iron` (os documentos daqui)
- **Commits:** `641be08` (os documentos daqui); `3a4af4bf` e `956cfcb4` (o teste do cursor na ponta do objeto; na `aylis-conversa`, sem push: o push é do autor do Aylis)

## Contexto
O responsável decidiu resolver o FC-416 com o campo completo, como o web (o Tiptap do `MessageInput.vue`): a imagem, o vídeo, o áudio, o arquivo, a figurinha e o código são peças no meio do texto, apagadas como um caractere, com a seleção, o desfazer e o refazer, e saem na ordem do campo. O campo do desktop era o `Memo` (com a IR-06) e a faixa de anexos e a do código acima dele. A fase 1 é o que falta no Aylis: o editor com objetos embutidos (a IR-30). A fase 2 troca o campo do app (registro `2026-11-28-51`).

Como os commits da `aylis-conversa` não saem da máquina, a IR vai descrita aqui com os testes, para ser refeita se o commit se perder (registro `2026-11-26-01`).

## O que foi feito
Na `aylis-conversa`, um submódulo novo do `Memo`, `crates/aylis-controls-base/src/memo_objects.rs`, com os ganchos no `memo.rs`, no `memo_code.rs` (o `index_rect`) e no `memo_chat.rs` (o gatilho):

- **o modelo:** cada objeto é um caractere do texto, da área de uso privado suplementar A (U+F0000 a U+FFFFD), registrado com a chave do app, o componente que o desenha (um filho do Memo) e a largura e a altura. O cursor, as setas, a seleção, o Backspace e o Delete, o desfazer e o refazer (o `splice` e os passos do `memo_code.rs`) tratam o objeto como uma letra, sem caminho próprio. O Ctrl+Backspace e o Ctrl+Delete param no objeto (uma "palavra" só dele);
- **as linhas:** o `Row` ganhou o `object`; o `build_rows` põe cada objeto numa linha só dele (um bloco, como no web: o texto de antes e o de depois ficam nas linhas de cima e de baixo), e o `row_of` dá a ponta do objeto à linha do texto vizinho (o cursor depois da letra, não ao lado do objeto). As linhas passam a ter alturas (`Geometry`: o topo de cada uma; sem objeto, a conta de sempre, `i × lh`, sem lista); a pintura, o mouse, as setas (a linha do objeto entre dois textos é pulada), a roda, a barra, o `auto_size` e o `index_rect` (a lista do `@`) usam a altura de cada linha;
- **o componente no lugar:** o `arrange` do Memo põe cada componente na linha do objeto (a largura até a do texto), recortado pela caixa (`clip_children`); o de um objeto fora do texto fica sem tamanho (volta com o Ctrl+Z). O lugar é acertado nos eventos (`sync_objects`: o texto, o cursor, a roda, a barra, o tamanho), com a rolagem que segue o cursor feita ali também. Achado: no evento do próprio Memo o `Ui` não acha o estilo dele (o componente está fora do `Ui`, e o `style_padding` dá zero), então o padding e a fonte vêm da última pintura ou do último `auto_size`;
- **o mouse:** o clique num objeto o seleciona (a seleção pinta por cima do componente, no `paint_after`), e arrastá-lo muda o lugar dele no texto, num passo só do desfazer (a fase 3 do pedido; o traço na cor `primary` mostra onde ele cai);
- **o que entra e o que sai:** o digitado e o colado não trazem caracteres de objeto (um objeto só entra pelo método), e o copiar os tira do texto; o `@` logo depois de um objeto pede as sugestões (o objeto separa como um espaço);
- **a API, com nome no registro:** os métodos `insert_object(chave, componente, largura, altura)` (no cursor, no lugar da seleção, um passo do desfazer, com o `on_change`; a chave já no texto só troca o componente e as medidas), `remove_object(chave)`, `set_object_size(chave, largura, altura)`, `object_keys()` (as chaves na ordem) e `document()` (o registro `MemoPart`, `{text, object}`, na ordem), com os atalhos `Memo::insert_object`, `Memo::remove_object` e `Memo::set_object_size` no Rust e o `Memo::document()`/`object_keys()`/`object_component()`. O `text` trocado pelo código esquece os objetos que não estão nele (o desfazer também foi esquecido); o componente liberado deixa o objeto sem desenho. O app cria e libera os componentes;
- o catálogo (`resources/components.json`, pelo `update-catalog`), a seção "Objetos no meio do texto" no `docs/funcionamento.md` e o item no `docs/ajustes-pendentes.md` da worktree.

Aqui: o doc 09 (a IR-30), o pedido 21 do `docs/aylis/pedidos-ao-aylis.md`, o `TODO.md` (4.16 decidido; 7.1, a IR-30), a página (`ENV-21` e `ENV-28` em andamento).

## Como foi verificado
- `crates/aylis-controls/tests/memo_objects.rs`, 7 testes sem janela: o objeto no cursor e o documento na ordem (com o `on_change`, a mesma chave que não entra duas vezes e os métodos pelo nome); a linha do objeto e o componente nela, a caixa que cresce e o objeto largo cortado na largura; o Backspace, o Delete, as setas, o Ctrl+Z e o Ctrl+Y e o `remove_object`; a seleção, o Ctrl+A/C/V (o objeto não vai nem vem pela área de transferência), digitar por cima e o Ctrl+Backspace; o clique que seleciona, o Backspace que apaga e o arrasto que muda de lugar (com o Ctrl+Z que o desfaz inteiro); as setas que passam a linha do objeto e a menção depois de um objeto; o `text` trocado de fora, o componente liberado e o `set_object_size`. O `the_names_are_in_the_registry` do `memo_chat.rs` confere os métodos novos.
- Provocações: o colar sem o filtro dos objetos (o caractere colado virava outro objeto) é pego pelo teste da área de transferência; o `row_of` sem a regra da ponta (o cursor ia para o lado do objeto) passava nos 7 testes, e o teste da linha ganhou a conferência do lugar do cursor (`956cfcb4`), que a pega. Achados no caminho: o `sync_objects` sem o padding guardado (o componente no canto) e o duplo clique falso do teste do arrasto (o relógio parado; o teste anda o relógio).
- `cargo test -p aylis-controls-base -p aylis-controls -p aylis-remote` (com o catálogo), `cargo test --release -p aylis-controls --test giant_screen` (passou com a máquina livre; com o build do app ao mesmo tempo, tudo ficou duas vezes mais lento, inclusive o que não é Memo), o clippy do `aylis-controls-base` sem aviso novo (os de antes ficam: a `HEAD` não é limpa no Rust 1.100) e o `cargo check --target x86_64-linux-android` com o clang do NDK 27 (o `cargo-ndk` não está instalado).
- Não rodado: o `wasm32` (o alvo `wasm32-unknown-unknown` não está mais instalado, e baixar não foi permitido) e o `aylis-tool test-all` inteiro.

## Decisões
- **Uma extensão do `Memo`, não o `RichEditor` nem uma classe nova:** o campo do chat já é o `Memo` (o Enter que envia, o `@`, as palavras destacadas, a IME, o colar e o desfazer da IR-06); uma classe nova refaria tudo isso. O objeto como caractere reaproveita o cursor, a seleção e o desfazer do Memo sem um modelo novo.
- **O objeto como bloco** (uma linha só dele), como o `group: 'block'` das peças do web; o objeto no meio da linha fica para o autor do Aylis decidir.
- **O componente é do app** (o *frame* do form), e o Memo só o põe no lugar: o desenho fica no form, como pede o `CLAUDE.md`.
- O `on_piece_click`/`on_piece_removed` da proposta não vieram: o clique é do componente da peça (o "×"), e o app lê o `document()` no envio e o `on_change` a cada mudança.
- Commit na `aylis-conversa` pela decisão de 2026-11-15 (registro `2026-11-15-60`), só com os arquivos da IR-30: as mudanças de outras sessões que estavam na árvore (IR-86, IR-87, IR-10) ficaram como estavam, e os dois arquivos que elas também mexem (`docs/ajustes-pendentes.md`, `resources/components.json`) entraram só com as linhas daqui.

## Pendências / próximos passos
- A fase 2 (registro `2026-11-28-51`): o campo do app com as peças no cursor, o envio na ordem e o rascunho.
- O `wasm32` da IR-30 quando o alvo voltar a ser instalado.

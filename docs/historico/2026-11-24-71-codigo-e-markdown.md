# 2026-11-24 · 71 · Etapa 7.14: o código e o Markdown na bolha

- **Fluxo:** Mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.14; FC-510; MSG-15; IR-03 (usada); IR-86 e IR-87 (novas)
- **Branch:** `rajada/2026-11-24-1-w01` (rajada 1, agente w01; sem build)
- **Commits:** `97a891b` (o código, os testes e o registro); as marcas do `TODO.md` no commit seguinte

## Contexto
O web separa a mensagem em texto e blocos de código (`utils/codeBlocks.ts`) e mostra cada bloco com o cabeçalho (a linguagem, "Copiar"/"Copiado!"), o realce do highlight.js e, acima de 240 px, o "Expandir código"/"Recolher código" (`MessageContent.vue`). O ```` ```md ```` aparece formatado (`useMarkdown.ts`, com o DOMPurify). O Kotlin porta o realce num tokenizador próprio (`DestaqueCodigo.kt`) e desenha o bloco no `BlocoCodigo.kt`.

Aqui, a separação dos blocos (`separar_blocos_de_codigo`, a regra do `fecharBloco`) e o `pareceCodigo`/`cercaCodigo` já existiam (3.5 e 4.15). Faltavam o realce, o resto do porte e a bolha. Até este bloco, a bolha escapava tudo: o bloco aparecia com as crases.

## O que foi feito
- **`crates/conversa-modelo/src/destaque_codigo.rs` (novo):** o porte do `DestaqueCodigo.kt`: `destacar_codigo` (js/ts, python, sql, json, css, bash/sh, csharp/cs, pascal/delphi e o xml/html), `tem_destaque`, `eh_linguagem_markdown`, `eh_linguagem_mermaid` e o `rotulo_da_linguagem` ("code" sem ela). As posições são em bytes (o Kotlin conta em `Char`). Os 7 testes do `DestaqueCodigoTest.kt`, um a um, e 3 a mais (acentos, as pontas do código, o rótulo).
- **`crates/conversa-modelo/src/texto.rs`:** o `remover_blocos_de_codigo` (W `removerBlocosCodigo`) e o teste `os_blocos_do_web`, com os casos do `parseCodeBlocks` e das funções derivadas do `codeBlocks.test.ts` que ainda não estavam aqui.
- **A bolha (`app/rust/src/telas/chat/mod.rs`):**
  - o `Trecho::Codigo`: o `linhas_da_bolha` põe cada bloco numa linha só dele, sem as quebras que o separam do texto (no web, o bloco é um `div`); o texto em volta segue a regra de sempre (`linhas_do_texto`);
  - o `markdown_da_bolha` escreve o bloco como bloco do Markdown, com uma linha em branco antes e depois (`escrever_o_bloco_de_codigo`): a linguagem em itálico numa linha acima (o cabeçalho, contorno da IR-86) e o código entre cercas maiores que qualquer fileira de crases dele (`cerca_de_codigo`): nada de dentro fecha o bloco, e o código aparece como foi escrito (W1). O `Markdown` do Aylis (IR-03) desenha o fundo, o realce e o "Copiar"/"Copiado";
  - o ```` ```md ```` vai formatado, como o "Visualizar" do web: o Markdown cru, com as menções de mentira desarmadas (`markdown_sem_mencoes`: o `mention:` de um *link* vira `mention%3A`, senão `[@Ana](mention:7)` viraria a menção da bolha, com o cartão de outra pessoa). O HTML não vira nada (o `Markdown` do Aylis o ignora), o *link* só abre com `http`/`https` (`abrir_o_link`) e a imagem só vem dos recursos do app, nunca da rede.
- **`app/rust/src/telas/chat/ligacao.rs`:** o `largura_das_linhas` mede o bloco: a linha mais larga na fonte `mono` do tema, a 92% do corpo (a do `Markdown`), com o padding de 10 dos lados e a largura mínima de 180 (o "Copiar" do canto). A bolha corta no teto dela.
- **Testes:**
  - `mod.rs`: o caso do bloco do teste W1 (`o_texto_da_mensagem_aparece_como_foi_escrito...`) passou a ser a cerca que não abre bloco (o espaço antes da linguagem) e a de tis; três testes novos: `o_bloco_de_codigo_fica_numa_linha_so_dele_e_vira_bloco_do_markdown` (lido pelo `parse` do Aylis: os blocos com a linguagem e o texto exatos, os rótulos em itálico), `a_mensagem_so_de_codigo_e_o_bloco_colado_nas_crases` e `o_bloco_md_vai_formatado_sem_mencao_de_mentira`;
  - `app/rust/tests/codigo_no_chat.rs` (novo): o chat sem janela com quatro mensagens (o bloco do web com texto em volta, a minha só de sql, o md e o sem linguagem): o Markdown de cada bolha, a largura e o **realce** (o `const` e o `// um` desenhados em cores diferentes); e o `fotos_do_codigo_no_chat`, ignorado, que grava `target/fotos/chat-codigo.png`.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-86 (o cabeçalho, o "Copiado!" por 2 s, a altura máxima com "Expandir código"/"Recolher código" e a rolagem horizontal) e a IR-87 (o realce do Aylis sem sql, xml/html, css e bash, e sem cores de fora).

## Como foi verificado
Rajada sem build: só o `rustfmt` nos arquivos mexidos (sem erro de sintaxe). Nada compilou nem rodou. Provocações: não feitas (rajada sem build).

## Decisões
- **O bloco no `Markdown` da bolha, não um frame próprio:** a bolha já é um `Markdown` (IR-03) com o bloco de código pronto (fundo, realce, "Copiar"/"Copiado", seleção e cópia). Um frame por bloco, numa linha da `VirtualList` com número variável de blocos, pediria componentes criados pelo código. O que falta do web fica na IR-86, com o contorno.
- **O realce é o do Aylis**, não o porte do Kotlin: o `Markdown` não aceita cores de fora. O porte fica no `conversa-modelo` como a regra do projeto (os testes do Kotlin passam por ele) e para quando a IR-87 der o gancho. Com isso, sql, html, css e bash saem sem cor (IR-87).
- **O md sem o "Código":** o web alterna "Visualizar"/"Código" no cabeçalho do bloco md; aqui o md vai sempre formatado (o cabeçalho é a IR-86). O "Copiar texto" do menu da mensagem copia o Markdown cru.
- **O mermaid** continua como código (o diagrama é de outro item).

## Pendências
- `TODO.md` 7.14, "Cabeçalho..., Expandir código/Recolher código": ⛔ IR-86 (o resto da linha está feito: a linguagem acima, o "Copiar"/"Copiado" e o realce do Aylis).
- `TODO.md` 7.14, **Teste:** "um bloco de código do web aparece com o realce": o `codigo_no_chat.rs` confere o realce do js sem janela; olhar a foto (👤) fica para o agente do build e para o responsável.
- Um bloco md com uma cerca sem fechar dentro engole o resto da bolha (o Markdown cru vai como veio).

## Para o agente do build
- **Sem compilar:** tudo deste registro. Os pontos de que não tenho certeza:
  - `ligacao.rs`, `largura_das_linhas`: o `ui.theme_of(id).fonts.get("mono")` (o mesmo `fonts.get` do `fonte_do_markdown`) e o `FontSpec::new("monospace", 13.0)` (`aylis::core::FontSpec`);
  - `mod.rs`: o `linhas_da_bolha` faz `let mut t = t.as_str();` sobre o `String` do segmento (sombra do mesmo nome); o `bloco_de_codigo` devolve `Option<(&str, Option<&str>)>`;
  - o `match` do `largura_das_linhas` ganhou o braço `Trecho::Codigo`; se houver outro `match` sobre o `Trecho` em código de outra rajada, ele precisa do braço;
  - `codigo_no_chat.rs`: o `Op::Text { text, style, .. }` e o `style.color` do `RecordingCanvas` (como o `fonte_desenhada` do `emojis_no_chat.rs`); o "const" desenhado sozinho depende de o Aylis partir o trecho por cor (o realce do `typescript` do `syntax.rs`).
- **Testes a rodar:** `cargo test -p conversa-modelo destaque_codigo`, `cargo test -p conversa-modelo texto`, `cargo test -p conversa --lib telas::chat` (os de bolha do `mod.rs`, o W1 inclusive) e `cargo test -p conversa --test codigo_no_chat`.
- **Foto:** `cargo test -p conversa --test codigo_no_chat fotos -- --ignored` → `target/fotos/chat-codigo.png`: olhar o rótulo em itálico acima do bloco, o "Copiar" no canto, o realce do js, o sql sem cor (IR-87) e o md com o título e a lista.
- **Nada no form, no tema nem nos textos:** o gerador não precisa refazer nada por este bloco.

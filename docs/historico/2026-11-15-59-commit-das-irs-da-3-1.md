# 2026-11-15 · 59 · O commit das quatro IRs da Etapa 3.1 na `aylis-conversa`

- **Fluxo:** Aylis (antes Iron)
- **Tipo:** código (no Aylis) e documentação
- **Itens:** `TODO.md` 3.1 (IR-01, IR-03, IR-02, IR-06 e a linha dos contornos); IR-01, IR-02, IR-03, IR-06 (doc 09)
- **Branch:** `iron` (este repositório); `aylis-conversa` (a worktree do Aylis)
- **Commits:** `f71de57` na `aylis-conversa`; o deste registro, neste repositório, no campo abaixo depois do commit

## Contexto
As quatro pendências da Etapa 3.1 foram feitas na `aylis-conversa` em 2026-11-13 (registros `2026-11-13-16` a `-19`), com a bateria do Aylis rodada com as quatro juntas (`-19`). O commit lá esperava a autorização do responsável (`CLAUDE.md`, "Aylis"). Enquanto isso, o app usava as quatro pela junção `app/.aylis/sdk`, sem contorno. Em 2026-11-15 o responsável autorizou: "Pode fazer os commit".

## O que foi feito
- **Na `aylis-conversa`, o commit `f71de57`** ("Chat do Conversa: a VirtualList, o Markdown e o Memo (IR-01, IR-02, IR-03, IR-06)"), sobre o `3255a77`. Tem 33 arquivos, com 3614 linhas a mais e 117 a menos:
  - IR-01 e IR-02: `crates/aylis-controls-base/src/recycler.rs` e `lib.rs`, `crates/aylis-core/src/{component,lib,messages,ui}.rs`, e os testes `crates/aylis-controls/tests/virtual_list.rs`, `crates/aylis-dbcontrols/tests/virtual_list.rs` e `crates/aylis-core/tests/busy.rs`;
  - IR-03: `crates/aylis-markdown/{Cargo.toml,src/layout.rs,src/lib.rs}`, `tests/markdown.rs` e o novo `tests/text_height.rs`, com o `Cargo.lock` (o `aylis-d2d` nas dependências de teste no Windows);
  - IR-06: `crates/aylis-controls-base/src/{memo.rs,memo_code.rs}` e os novos `src/memo_chat.rs` e `crates/aylis-controls/tests/memo_chat.rs`;
  - as traduções das propriedades na IDE (`crates/aylis-ide/resources/locales/properties.tsv`), o catálogo (`resources/components.json`), as docs (`docs/{ajustes-pendentes,criar-componente,funcionamento,lottie-svg-markdown-webview}.md`) e as cópias delas na Landing (`examples/Landing/assets/docs/`).
- **Sem push e sem junção na `main` do Aylis:** isso é só do autor do Aylis.
- **Ficaram de fora 229 arquivos** que o `git status` mostra como modificados, quase todos `examples/Landing/assets/docs/componentes/*.md`. Com `core.autocrlf=true` e `--ignore-cr-at-eol` eles não têm diferença: é só o fim de linha da cópia de trabalho. Não foram revertidos, porque a árvore é compartilhada (`CLAUDE.md` do Aylis, "Várias sessões na mesma árvore").
- **`TODO.md` 3.1:**
  - as linhas da IR-01, da IR-03, da IR-02 e da IR-06 marcadas com o `f71de57`;
  - a linha "Para cada IR sem commit autorizado, usar o contorno…" marcada como "não foi preciso".
- **Doc 09:** a tabela das IR diz "com commit `f71de57`" nas quatro.

## Como foi verificado
- **A bateria "antes do commit" do Aylis**, a do registro `2026-11-13-19`, com as quatro IRs juntas:
  1. `cargo test --workspace --exclude aylis-platform-winit`: 1320 passam e 9 falham, todas da linha de base;
  2. `giant_screen` em release: passou;
  3. `wasm32`: passou;
  4. `cargo ndk`: passou.
- **A bateria não foi rodada de novo**, porque o código das IRs não mudou desde então. O `git diff --ignore-cr-at-eol` mostra só os 30 arquivos dela e os 3 novos. As datas dos fontes são as das provocações de 2026-11-13, que restauram o arquivo com a data atual.
- **Os testes do app** já rodam com essas quatro IRs desde a Etapa 3, pela junção. A junção da rodada 5 (`2026-11-15-48`) passou com 1435 testes.

## Decisões
- **Um commit só para as quatro.** O `recycler.rs` tem a IR-01 e a IR-02 misturadas, e a bateria foi rodada com as quatro juntas.
- **O corte (7.6, critério 9)** pede o Aylis fixo num commit conhecido da `aylis-conversa`: agora é o `f71de57`.

## Pendências / próximos passos
- 👤 **Com o autor do Aylis:** o push e a junção na `main` das quatro IRs, e as outras pendências com contorno em uso (IR-68, IR-72 e IR-73).
- Os registros `2026-11-13-16` a `-19` dizem "sem commit lá". Ficam como estão, porque são o histórico daquele dia. Este registro fecha o assunto.

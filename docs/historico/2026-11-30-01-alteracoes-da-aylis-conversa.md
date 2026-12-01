# 2026-11-30 · 01 · As alterações da `aylis-conversa` para o desenvolvedor do Aylis

- **Fluxo:** Aylis (antes Iron)
- **Tipo:** documentação
- **Itens:** IR-01, IR-02, IR-03, IR-06, IR-10, IR-30, IR-86, IR-87, IR-142, IR-143 (doc 09)
- **Branch:** `iron`; a worktree `aylis-conversa` em `c11f0253`, base `e231c750` (0.12.0)
- **Commits:** o deste registro

## Contexto
O responsável pediu a lista completa das alterações feitas na `aylis-conversa`, "em mínimos detalhes", para enviar ao desenvolvedor do Aylis, e que ela suba no repositório `conversa-desktop` (não no do Aylis: o push no `e-rust/aylis` segue sendo do autor do Aylis).

## O que foi feito
- `docs/aylis/alteracoes-na-aylis-conversa.md`: o resumo (10 commits, 8 de trabalho e 2 de junção; 35 arquivos, +7464/−317), por IR o problema no app, o que mudou arquivo por arquivo, a API (assinaturas, propriedades com tipo e padrão, eventos, catálogo e traduções), o comportamento, a compatibilidade, os testes e o que ficou de fora; a lista de todos os arquivos; a junção simulada com a `origin/main` (só leitura) e os pedidos ainda abertos.
- `docs/aylis/patches-aylis-conversa/`: os 8 patches (`git format-patch e231c750..c11f0253`) e um `LEIA.md` com a ordem e o `git am`. Assim o trabalho também fica guardado fora desta máquina (a perda do `f71de57` da máquina antiga, registro `2026-11-26-01`).

## Como foi verificado
- Os diffs lidos commit a commit; a junção com a `origin/main` simulada com o `git merge-tree`, sem mexer na worktree.

## O que o desenvolvedor precisa saber (do documento)
- **A junção com a `main` de hoje (0.13.0) tem conflito em 6 arquivos:** `memo.rs` (10 blocos), `lib.rs` e `memo_code.rs` do `aylis-controls-base`, `properties.tsv`, `components.json` (melhor refazer pelo `update-catalog`) e `docs/ajustes-pendentes.md`. Na 0.13.0 o texto do `Memo` virou um `TextBuffer`: o `memo_chat.rs` e o `memo_objects.rs` da branch, que usam `String`, precisam ser portados.
- **Mudanças de comportamento e de API para todos:** a ordem dos valores e dos `on_bind` na `VirtualList`; a cor do texto do `Markdown` pelo estilo; o realce de HTML, CSS, Bash e dos operadores do SQL; o `scroll_to` da `VirtualList` de 1 para 3 parâmetros; campos e variantes públicos novos em `Item`, `Palette`, `Icon` e `IconPack`.

## Pendências
- O `pedidos-ao-aylis.md` e o doc 09 ainda dizem "sem commit" para as IR-86, IR-87, IR-10, IR-142 e IR-143, que já estão no `c11f0253`.
- A bateria completa "antes do commit" do Aylis não rodou para as IRs refeitas em 2026-11-26 nem para o `c11f0253`.

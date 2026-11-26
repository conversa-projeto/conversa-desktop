# 2026-11-26 · 23 · A junção da w16 da rajada (atalhos de teclado, 8.10; zoom e formatos, 8.21)

- **Fluxo:** Repositório e build; cita "Atividades, pesquisa, perfil e configurações (etapa 8)" (o registro `2026-11-24-86`)
- **Tipo:** build | código | teste
- **Itens:** `TODO.md` 8.10 e 8.21 (as marcas continuam com o `059f827` e o `1595383`; a do Ctrl+Shift+F marcada aqui); IR-116 e IR-117 (doc 09)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w16`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A 16ª das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`).

## O que foi feito
- **Revisão** (4 commits, 25 arquivos): os atalhos da janela principal pelo `ApplicationEvents` `appAtalhos` (Ctrl+F, Ctrl+K/Ctrl+N, Ctrl+Shift+N, Alt+↑/↓ e Ctrl+Tab, Ctrl+,, Ctrl+Shift+M; o mapa no `conversa-modelo` `atalhos.rs`, o despacho no `telas/principal/atalhos.rs`) com a tabela no "Sobre" das Configurações; o zoom da interface guardado no aparelho (50 % a 300 %, o `tmrZoom` acompanhando o zoom que a plataforma muda, IR-116; `zoom.rs` no modelo e no `conversa-dados`), com os testes. Nada solto.
- **Os choques:** os textos, os módulos do modelo e as IR-116/117 no doc 09 (entre a IR-110 e a IR-123). No `app/forms/principal.json`, a w16 (saída de antes da 0.12) trazia o `tmrNaoPerturbe` junto com os dois componentes novos dela; ele saiu na atualização para a 0.12 (o contorno da IR-64, trocado pelo `on_context` da bandeja; registro `2026-11-26-02`) e não voltou: ficaram só o `tmrZoom` e o `appAtalhos`.
- **O Ctrl+Shift+F, que a w16 deixou esperando a 8.5:** com a pesquisa em todos os chats já na `iron` (w13, registro `2026-11-26-20`), o atalho vale quando o "Pesquisar em todos os chats" da lista está à mostra e clica nele (abre a janela com o que estiver na busca, na seção do chat); a linha "Ctrl+Shift+F — Pesquisar em todos os chats" entrou na tabela do "Sobre" (`app/forms/configuracoes/configuracoes.json`, o `lytAtalhoPesquisarTodos`) e o "Ctrl+Shift+F" no catálogo. O teste do `app/rust/tests/atalhos.rs` passou a conferir que ele abre a pesquisa.
- **No Aylis 0.12:** compilou sem outra mudança.

## Como foi verificado
- `cargo build -p conversa --tests`, o clippy com `-D warnings`, o de produção sem `unwrap`/`expect`/`panic` e o `cargo fmt --check` limpos.
- `atalhos`, `configuracoes`, `textos_e_cores`, `zoom` (o do app e o do `conversa-dados`) e os do `conversa-modelo` (294) e do `conversa-sessao` passam.
- **Provocações:** o Ctrl+Shift+F novo que não vale (o `sem_o_foco_na_janela_principal_os_atalhos_dela_nao_valem_e_o_mudo_pede_chamada` falha), o zoom guardado fora dos limites (o teste do modelo e o `o_zoom_fora_dos_limites_volta_ao_limite_e_nao_mexe_nas_outras_chaves` falham) e o Ctrl+Shift+N como "nova conversa" (o `cada_combinacao_da_lista_do_dsk_12_e_o_seu_atalho` falha); desfeitas, passam.

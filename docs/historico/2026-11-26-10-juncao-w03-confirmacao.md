# 2026-11-26 · 10 · A junção da w03 da rajada (confirmação de leitura, 7.19 e 7.26)

- **Fluxo:** Repositório e build; cita "Ações sobre mensagens (etapa 7)" (o registro `2026-11-24-73`)
- **Tipo:** build | correção | teste
- **Itens:** `TODO.md` 7.19 e 7.26 (as marcas continuam com o `efe73ab`)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w03`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A terceira das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`).

## O que foi feito
- **Revisão** (2 commits, 14 arquivos): o chip "Confirmar leitura" / "Leitura confirmada" / "Aguardando confirmação" / "Confirmada por N de T" embaixo da bolha (`app/rust/src/telas/chat/confirmacao.rs`, o `chat.json` e os textos), o "Pedir confirmação de leitura" no menu da mensagem (`acoes.rs`), as regras do `Confirmacao.kt` (`conversa-modelo`), as rotas (`conversa-rede`) e o `conversa-dados`, com os testes. O modal "Quem precisa confirmar" do grupo fica `[ ]`. Nada solto.
- **O choque com a w02:** no `crates/conversa-rede/src/api.rs`, as rotas das enquetes (w02) e as da confirmação (w03), as duas, uma depois da outra.
- **No Aylis 0.12:** o `estilo_do_chip` devolve o `ButtonStyle` (`Reacao`/`ReacaoReagiu`) no lugar do texto, com o teste de unidade dele, e o `tests/confirmacao_no_chat.rs` compara com o `ButtonStyle::ReacaoReagiu`.

## Como foi verificado
- `cargo build -p conversa --tests` sem erro nem aviso; os testes `confirmacao_no_chat`, `acoes_da_mensagem`, `mensagens_do_chat`, os de unidade da `confirmacao` e os do `conversa-modelo`, do `conversa-dados` e do `conversa-rede` passam.
- **Provocações:** o clique no chip que confirma só quando não deve (dois testes do `confirmacao_no_chat` falham) e o "Pedir confirmação" sem o prazo de 24 h (o `pedir_depois_so_na_minha_salva_visivel_nao_oculta_sem_pedido_e_ate_24_h` falha); desfeitas, passam.

## Pendências / próximos passos
- O modal "Quem precisa confirmar" (7.19 e 7.26); 👤 pedir e confirmar com o web do outro lado.

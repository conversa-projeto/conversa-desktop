# 2026-11-26 · 11 · A junção da w04 da rajada (criar postagem, 7.20)

- **Fluxo:** Repositório e build; cita "Ações sobre mensagens (etapa 7)" (o registro `2026-11-24-74`)
- **Tipo:** build | correção | teste
- **Itens:** `TODO.md` 7.20 (a marca continua com o `a68c913`)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w04`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A quarta das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`).

## O que foi feito
- **Revisão** (2 commits, 13 arquivos): o "+" › "Postagem" do grupo com a faixa "Postagem: as respostas ficam embaixo dela", o "Título (opcional)" e o "Não postar" (`app/forms/chat/chat.json`, `app/rust/src/telas/chat/postagem.rs`, o tema e os textos), a mensagem seguinte como postagem no envio (`conversa-dados` `envio.rs`) e o título aparado e cortado em 150 (`conversa-modelo` `mensagem.rs`), com os testes. Nada solto.
- **O choque com a w03:** a lista dos módulos do chat no `app/rust/src/telas/chat/ligacao.rs`, com o `confirmacao` (w03) e o `postagem` (w04).
- **O defeito do teste que nunca rodou:** o `no_grupo_o_mais_tem_postagem_e_a_proxima_mensagem_vira_a_postagem_com_o_titulo` esperava o cartão da postagem na linha 1, e ele ficava na 0. O servidor falso do `app/rust/tests/postagem_nova.rs` datava a mensagem nova antes da que já estava no grupo (a 100 às 14:40; a nova, a 300, às 14:00 na lista e às 14:30 na resposta do `PUT`), e o chat ordena pela data. Agora a data cresce com o id (`inserida(id)`, das 10h em diante, uma hora a cada 60 ids), na lista e na resposta, como no servidor. O código do app não mudou.

## Como foi verificado
- `cargo build -p conversa --tests` sem erro nem aviso; `postagem_nova` (o do app e o do `conversa-dados`), `confirmacao_no_chat`, `mensagens_do_chat`, `chat`, `rascunho`, `mencoes`, `acoes_da_mensagem`, `envio` e o `conversa-modelo` passam.
- **Provocações:** o título sem aparar (o `o_titulo_da_postagem_sai_aparado_cortado_em_150_e_o_vazio_vira_nenhum` falha) e o "+ › Postagem" fora do grupo (o `na_direta_e_sem_a_permissao_o_mais_nao_tem_postagem` falha); desfeitas, passam.

## Pendências / próximos passos
- 👤 a postagem criada no desktop aparece no web com as respostas.

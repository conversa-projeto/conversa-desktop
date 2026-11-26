# 2026-11-26 · 12 · A junção da w05 da rajada (responder no privado, 7.22; detalhe do status, 7.23)

- **Fluxo:** Repositório e build; cita "Ações sobre mensagens (etapa 7)" (o registro `2026-11-24-75`)
- **Tipo:** build | teste
- **Itens:** `TODO.md` 7.22 e 7.23 (a parte de dados) (as marcas continuam com o `86b1b48` e o `2a354c6`)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w05`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A quinta das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`).

## O que foi feito
- **Revisão** (4 commits, 16 arquivos): o "Responder no privado" no menu da mensagem (só no grupo, na de outra pessoa, com as permissões `responder` e `encaminhar`) abrindo a direta com a mensagem pendente como encaminhada (`app/rust/src/telas/chat/privado.rs`, `acoes.rs`, `mod.rs`, o `chat.json` e o envio no `conversa-dados`); o `GET /mensagem/status/detalhe` e o mapeamento da direta e do grupo (`conversa-modelo` `detalhe_do_status.rs`), sem o painel (fica `[ ]`). Nada solto.
- **Os choques com a w03 e a w04** (de sentido, juntados à mão):
  - `app/rust/src/telas/chat/mod.rs`: o envio do campo e o das capturas tiram, de uma vez, a postagem nova (w04) **e** a encaminhada do privado (w05); o "Responder" da postagem limpa as duas faixas; os dois módulos (`postagem` e `privado`);
  - `app/rust/src/telas/chat/ligacao.rs`: as duas faixas acima do campo (a postagem só no grupo, a do privado só na direta) e o "algo no campo" com a encaminhada;
  - `app/rust/src/telas/chat/acoes.rs`: o menu com o "Responder no privado" (w05) e o "Pedir confirmação de leitura" (w03), no comentário e na conta dos itens;
  - `crates/conversa-dados/src/mensagens.rs` e `crates/conversa-modelo/src/lib.rs`: as funções e os módulos dos dois lados.
- **No Aylis 0.12:** compilou sem mudança.

## Como foi verificado
- `cargo build -p conversa --tests` sem erro nem aviso; `responder_no_privado`, `postagem_nova`, `confirmacao_no_chat`, `acoes_da_mensagem`, `encaminhar`, `rascunho`, `mensagens_do_chat`, os de unidade do app (201) e os do `conversa-dados`, do `conversa-modelo` e do `conversa-rede` passam.
- **Provocações:** o "Responder no privado" também na própria mensagem (o `o_item_fica_so_no_grupo_na_mensagem_de_outra_pessoa_depois_do_responder` falha) e a seção "Recebida por" com as já vistas (o teste de unidade das seções e o `o_detalhe_traz_as_datas_de_cada_destinatario_na_ordem_do_servidor` falham); desfeitas, passam.

## Pendências / próximos passos
- O painel do detalhe do status no ✓ (7.23); ⚠️ 👤 a citação chegando na direta do web.

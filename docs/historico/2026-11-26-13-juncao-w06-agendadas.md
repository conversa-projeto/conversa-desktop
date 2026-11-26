# 2026-11-26 · 13 · A junção da w06 da rajada (agendar e cancelar a agendada, 7.24)

- **Fluxo:** Repositório e build; cita "Ações sobre mensagens (etapa 7)" (o registro `2026-11-24-76`)
- **Tipo:** build | correção | teste
- **Itens:** `TODO.md` 7.24 (as marcas continuam com o `db3bb12`)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w06`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A sexta das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`).

## O que foi feito
- **Revisão** (2 commits, 19 arquivos): o "Agendar mensagem" (a janela `frmAgendar`, amanhã às 08:00, entre 5 minutos e 1 ano), a agendada fora do chat até a hora, o relógio com o número ao lado do microfone abrindo "Mensagens agendadas" (`frmAgendadas`) com o "Cancelar" (`app/rust/src/telas/chat/agendadas.rs`, os dois forms, o `chat.json`, o tema e os textos), o envio com o `visivel_em` (`conversa-dados` `envio.rs`) e as regras do `Agendamento.kt` (`conversa-modelo` `agendamento.rs`), com os testes. Nada solto.
- **Os choques com a w03 a w05** (de sentido, juntados à mão):
  - `app/rust/src/telas/chat/mod.rs`: na fila de envio, primeiro a resposta no privado (w05), depois a agendada (w06) e, por fim, a postagem nova, a citação e o resto; o `pode_postar` (w04) e o `pode_agendar` (w06) no estado do campo;
  - `crates/conversa-dados/src/envio.rs`: o `por_na_fila_agendada` (w06) passou a receber também a postagem nova (w04), e o pedido leva os dois (`postagem` e `visivel_em`);
  - `app/rust/src/telas/chat/ligacao.rs`: o estilo do campo pelo `agendadas::acertar_o_campo` (que já conta o "Anexar"); `app/locales/pt-BR.json`: as chaves dos dois lados, em ordem.
- **A adaptação à 0.12** (`app/rust/src/telas/chat/agendadas.rs` e `app/rust/tests/ocultar.rs`):
  - o estilo do campo como `MemoStyle` (as quatro variantes do tema), guardado como `Option<MemoStyle>`;
  - a "Data" e a "Hora" da janela são `Option<Date>`/`Option<Time>` do Aylis: a sugestão entra pelo `Date::parse_iso`/`Time::parse_iso`, e o que a pessoa escolheu volta ao texto da regra (`texto_da_data`, `texto_da_hora`), que continua no `conversa-modelo`, sem o Aylis, com os testes dele.
- **O defeito do teste que nunca rodou:** a w06 tirou a agendada do chat e trocou a contagem das linhas de 4 para 3 em parte do `ocultar.rs`, mas não no fim do `o_ocultar_pede_a_confirmacao_do_web_e_cancelar_nao_oculta` nem no `ocultar_manda_o_delete_e_a_bolha_vira_mensagem_oculta`: os dois passam a esperar 3.

## Como foi verificado
- `cargo build -p conversa --tests` sem erro nem aviso; `ocultar` (com o agendar e a lista), `responder_no_privado`, `postagem_nova`, `confirmacao_no_chat`, `mensagens_do_chat`, `rascunho`, `chat`, `acoes_da_mensagem`, os de unidade do app (204), o `conversa-dados` (o `agendar` com 4) e o `conversa-modelo` passam.
- **Provocações:** sem a antecedência mínima de 5 minutos (o `no_minimo_5_minutos_e_no_maximo_1_ano` falha) e a agendada que falhou fora do chat (o `a_agendada_que_falhou_fica_no_chat_com_o_reenviar` falha); desfeitas, passam.

## Decisões
- **A agendada vence a postagem nova** na fila de envio (como a w06 deixou): com as duas faixas, a mensagem vai agendada, sem o título. O web não junta as duas (o "Agendar" fica no campo comum); se for preciso, a ordem muda aqui.

## Pendências / próximos passos
- 👤 a agendada saindo na hora no web.

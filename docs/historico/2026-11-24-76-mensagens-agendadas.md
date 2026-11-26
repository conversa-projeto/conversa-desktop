# 2026-11-24 · 76 · Etapa 7.24: agendar mensagem e cancelar a agendada

- **Fluxo:** Mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.24; FC-514; ENV-13, ENV-14, MSG-17 (sem IR nova; sem S nova: IR-96, IR-97 e S71 reservadas e não usadas)
- **Branch:** `rajada/2026-11-24-1-w06` (rajada 1, agente w06; da base `3235f83`)
- **Commits:** `db3bb12` (código, testes e registro); marcas no `TODO.md` no commit seguinte

## Contexto
O web agenda a mensagem pelo relógio à esquerda do "Enviar" (`AgendarMensagemModal.vue`: amanhã às 08:00, de 5 minutos a 1 ano, o `visivel_em` em ISO UTC) e, desde o `7322e83`, tira as agendadas que ainda não saíram do chat: elas ficam no relógio com o número ao lado do microfone, que abre "Mensagens agendadas" com o "Cancelar" (`MensagensAgendadasModal.vue`). O Kotlin faz o mesmo (`Agendamento.kt`, `StatusEAgendamento.kt`, `CampoMensagem.kt`). O servidor aceita o `visivel_em` no `PUT /mensagem` e apaga de vez a agendada que ainda não saiu no `DELETE /mensagem` (doc 01 §10.8 e §10.9). O desktop já guardava o `visivel_em` e já apagava a agendada pelo "Ocultar" (7.5), mas a mostrava no fim do chat e não tinha como agendar.

## O que foi feito
- **`crates/conversa-modelo/src/agendamento.rs` (novo; ≈ K `Agendamento.kt`):**
  - a sugestão (amanhã às 08:00 no fuso local), a validação (de 5 minutos a 1 ano, o ano do calendário local; o 29 de fevereiro vira 28), o instante local, o `visivel_em` em ISO UTC cortado no minuto (`2026-10-09T11:00:00.000Z`, o `toISOString` do web);
  - os campos da janela (a data ISO do `DateEdit` e a hora `HH:MM` do `TimeEdit`), lidos e escritos;
  - a separação das agendadas (`separar_agendadas`: fora do chat até a hora, na ordem do horário; na hora exata, já saiu; a que falhou fica no chat, com o "Reenviar");
  - o prazo da lista (`quando_prazo`: hoje, amanhã, `12/10 18:00` ou `05/01/2027 08:00`);
  - os testes do `AgendamentoTest.kt` que valem aqui (os do detalhe do status são da 7.23), mais o 29 de fevereiro, o ISO, os campos e a agendada que falhou.
- **`crates/conversa-dados/src/envio.rs`:** o `EnvioMensagens::agendar` (o texto, os arquivos e a citação, como o envio de sempre, com o `visivel_em` no corpo e na otimista, que já fica na ordem do horário). O `por_na_fila` virou o `por_na_fila_agendada` com o horário opcional, e o `por_na_fila` de antes chama ele com `None` (os outros envios não mudaram).
- **`crates/conversa-dados/tests/agendar.rs` (novo):** com o servidor falso, o `visivel_em` no `PUT`, a otimista e a real com o horário, a mensagem de agora sem a chave e a agendada que responde com a citação.
- **`app/rust/src/telas/chat/agendadas.rs` (novo):**
  - `separar` e `ate_a_saida`: a junção das mensagens do ViewModel tira as agendadas da lista do chat (`MensagensDoChat::agendadas`) e acorda na hora da próxima, que entra no chat (W `useAgora(proximaAgendada)`);
  - os botões: o `btnAgendar` ("Agendar mensagem") com algo no campo, a permissão `agendar` e fora da resposta de postagem; o `btnAgendadas` (o relógio com o número, "1 mensagem agendada"/"N mensagens agendadas") com o campo vazio e alguma agendada. Os dois ficam na coluna nova `lytColunaAgendar`, à esquerda da do "Enviar"; com ela à mostra, o campo usa os estilos novos `campo_mensagem_com_agendar` e `campo_mensagem_sem_anexar_com_agendar` (o texto acaba antes dos dois botões);
  - a janela "Agendar mensagem" (`frmAgendar`): amanhã às 08:00, o erro do web a cada mudança ("O envio deve ser no mínimo 5 minutos no futuro", "O envio não pode ser mais de 1 ano no futuro", "Data/hora inválida") e o "Agendar" desligado enquanto não vale; o "Agendar" confere de novo com o relógio da hora do clique (como o Kotlin) e manda o que está no campo nessa hora, como o "Enviar" (as menções, os arquivos da faixa, a citação);
  - a janela "Mensagens agendadas" (`frmAgendadas`): o prazo, o resumo e o "Cancelar" com a confirmação da 7.5 ("Cancelar mensagem agendada", "Cancelar envio", "Voltar"); a lista acompanha as agendadas e fecha quando a última sai;
  - as duas janelas fecham com o chat (`ligacao::fechar`).
- **`app/rust/src/telas/chat/mod.rs`:** o `pode_agendar` no estado, as `agendadas` nas mensagens, o `visivel_em` no `ParaEnviar`, o `ChatViewModel::agendar` (o `enviar` e ele passam pelo `mandar`) e o `ChatViewModel::cancelar_agendada` (o `DELETE`, ou a fila para a que ainda não subiu; a recusa vira o aviso "Não foi possível cancelar" com o texto do servidor).
- **`app/rust/src/telas/chat/ligacao.rs`:** o `agendar` (o `enviar` e ele passam pelo `mandar`), os botões no `campo_mudou` e no `mostrar`, o estilo do campo pelo `acertar_o_campo` (no `mostrar_o_anexar`), o `acompanhar` na abertura e o `fechar` das janelas.
- **Forms:** `app/forms/chat/agendar.json` e `app/forms/chat/agendadas.json` (novos, declarados no `.aylisproj`), com os handlers em `app/rust/src/forms/chat/agendar.rs` e `agendadas.rs`; no `chat.json`, só a coluna `lytColunaAgendar` (com o `btnAgendar` e o `btnAgendadas`) depois da `lytColunaEnviar`; os handlers `btnAgendar_click` e `btnAgendadas_click` no `chat.rs`, logo depois do `btnEnviar_click`.
- **Tema:** `Button.relogio_das_agendadas`, `Button.cancelar_agendada` e os dois estilos do campo com a coluna.
- **Textos:** 16 chaves novas no `pt-BR.json` (as do web e do Kotlin).
- **`app/rust/tests/ocultar.rs`:** a agendada da 7.5 agora fica no relógio. O teste dela passa pela lista ("a agendada fica no relógio e o cancelar da lista a apaga"), entra o "o agendar abre com amanhã às 8 e recusa menos de 5 minutos", e as fotos ganham o relógio, a lista, o campo com o "Agendar" e a janela de agendar.

## Como foi verificado
Rajada sem build: nada foi compilado nem rodado. Só o `rustfmt --edition 2024` nos arquivos Rust mexidos (a edição 2021 do pedido não lê os `let` encadeados do projeto) e o `JSON.parse` nos forms, no tema, no `.aylisproj` e nos textos (chaves na ordem).

Provocações: não feitas (rajada sem build).

## Para o agente do build
- **Gerar código:** forms novos `frmAgendar` (`FrmAgendar`, com `dteData` `DateEdit`, `tmeHora` `TimeEdit`, `lblErroAgendar`, `btnConfirmarAgendar`, `btnCancelarAgendar`, `btnFecharAgendar`...) e `frmAgendadas` (`FrmAgendadas`, com `lstAgendadas` e o modelo da linha `pnlLinhaAgendada`, `lblPrazoAgendada`, `lblResumoAgendada`, `btnCancelarAgendada`); no `frmChat`, `lytColunaAgendar`, `btnAgendar`, `btnAgendadas`. O `TimeEdit` ainda não era usado no app: o gerador cria o `TimeEdit.rs` (o código usa `time(ui)` e `set_time(ui, …)`, como o `date`/`set_date` do `DateEdit`).
- **APIs de que não tenho certeza:** o `on_change` do `DateEdit`/`TimeEdit` quando o valor muda pelo código (o `change_args` do Aylis diz que sim; o teste da janela depende disso para o erro aparecer); o `Duration::try_from(time::Duration)` em `ate_a_saida`; a ordem das colunas com `align: right` (a nova deve ficar à esquerda da do "Enviar", como o "Cancelar" do `frmConfirmacao`); o ícone `material:schedule`; a cor `erro/10` no tema.
- **Pode não compilar:** os empréstimos do `ui.extension::<Agendamento>()` em `agendadas.rs`; o `#[allow(clippy::too_many_arguments, reason = …)]` no `por_na_fila_agendada` (sete argumentos: talvez o clippy nem reclame, e o `allow` fique sobrando).
- **Testes a rodar:** `cargo test -p conversa-modelo agendamento`; `cargo test -p conversa-dados --test agendar`; `cargo test -p conversa --lib agendadas`; `cargo test -p conversa --test ocultar` (o comportamento da 7.5 mudou: a agendada não está mais no chat).
- **Fotos:** `cargo test -p conversa --test ocultar fotos -- --ignored` (novas: `ocultar-depois-relogio-das-agendadas`, `-agendadas`, `-campo-com-o-agendar`, `-agendar`). Olhar: o relógio com o número dentro do campo, à esquerda do microfone; o texto do campo sem passar por baixo dos botões; a janela de agendar (a "Data", a "Hora", o erro, os botões); a linha da lista com o "Cancelar" vermelho.

## Decisões
- O "Agendar mensagem" é um botão à vista, como o do web (o Kotlin usa o toque longo no "Enviar"). O relógio com o número usa o botão com o número ao lado do ícone (a linha do `TODO.md`), e não o selo por cima do ícone do web.
- A agendada que falhou fica no chat, com o "Reenviar" e o "Apagar" da bolha: no relógio ninguém a veria falhar.
- O "Cancelar" de uma agendada que ainda está na fila (o id local) só a tira da fila, como o "Apagar".

## Pendências
- A linha **Teste** da 7.24 ("a agendada sai na hora no web") depende do servidor de verdade e de uma pessoa: fica `[ ]` com 👤.
- O "Cancelando..." do botão durante o `DELETE` (W) não foi feito: a linha sai quando o servidor responde.

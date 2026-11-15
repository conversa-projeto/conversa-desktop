# 2026-11-15 · 60 · Commit sem esperar confirmação, também na `aylis-conversa`

- **Fluxo:** Aylis (antes Iron)
- **Tipo:** decisão
- **Itens:** doc 00 §4 (decisão 4); doc 09 §1 (regra 7); `CLAUDE.md` ("Git" e "Aylis")
- **Branch:** `iron`
- **Commits:** o deste registro, no campo abaixo depois do commit

## Contexto
Desde a decisão 4 do doc 00 (aceita em 2026-11-09), cada commit na worktree do framework, primeiro a `iron-conversa` e depois a `aylis-conversa`, esperava a autorização do responsável. Por isso as quatro IRs da Etapa 3.1 ficaram dois dias prontas e sem commit, até o `f71de57` (registro `2026-11-15-59`).

Logo depois de autorizar esse commit, o responsável disse: "Não precisa esperar confirmação pra commit".

## O que foi feito
- **`CLAUDE.md`, seção "Git":**
  - os commits saem sem esperar confirmação, sempre por assunto e com o registro;
  - o push da `iron` para o `origin` está autorizado a cada commit, como já valia desde 2026-11-10;
  - as operações destrutivas e o push para outros remotos continuam só com autorização.
- **`CLAUDE.md`, seção "Aylis":** o commit na `aylis-conversa` sai sem pedir, quando a IR está pronta e a bateria "antes do commit" passa. O push e a junção na `main` do Aylis continuam só do autor do Aylis.
- **Doc 00 §4 (decisão 4) e doc 09 §1 (regra 7):** a mudança marcada com 🆕.

## Como foi verificado
- Só documentação: as quatro passagens conferidas uma a uma depois da troca.

## Decisões
- **O que muda:** só o commit.
- **O que continua com o responsável:**
  - o push e a junção na `main` do Aylis, que são do autor do Aylis e não do responsável do Conversa;
  - o remoto `fmx`, que é só leitura;
  - apagar branch ou worktree e reescrever o histórico.
- **As linhas do `TODO.md`** com "⛔ commit no Iron com a autorização do responsável" (6.1, 7.1 e 8.1) não foram mexidas agora, porque três lotes trabalham nessas seções. Elas valem com a regra nova: o ⛔ delas sai quando a linha for feita.

## Pendências / próximos passos
- Tirar o "⛔ commit … com a autorização do responsável" das linhas 6.1, 7.1 e 8.1 do `TODO.md` quando cada uma for feita.

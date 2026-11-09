# 2026-11-09 · 13 · Decisões 4, 6, 8 e 10 da Etapa 0 e o começo da Etapa 1

- **Fluxo:** Planejamento e documentação
- **Tipo:** decisão
- **Itens:** `TODO.md` 0.1 (decisões 4, 6, 8 e 10; registrar no ADR e no histórico; o teste da 0.1); ADR 0003 (decisões abertas 1–4; D13/D14); doc 00 §4
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
As decisões 4, 6, 8 e 10 do doc 00 §4 esperavam o responsável desde a auditoria de novembro. Com os protótipos P1–P4 prontos, perguntei: "Começo a Etapa 1 com as recomendações valendo para as decisões em aberto?". O responsável respondeu: "Sim, começa a Etapa 1".

## O que foi feito
- **Decisões aceitas como recomendadas:**
  - **4, commits no Iron:** commits locais na `iron-conversa` a cada IR pronta; push e junção na `main` do Iron só pelo autor do Iron. Cada commit na `iron-conversa` continua pedindo a autorização do responsável, como já diz o `CLAUDE.md`.
  - **6:** reconfirmados para o Rust o D13 (não guardar a senha; login uma vez por dia até o S13) e o D14 (fechar o WebSocket ao bloquear, suspender, depois de 10 min parado e no primeiro 401, enquanto o servidor não tem S2/S18).
  - **8, abrir as pendências do servidor e do web:** aceita. Abrir cada *issue* publica em outro repositório, então a lista passa pelo responsável antes de abrir (0.9).
  - **10:** valem as escolhas E1–E9 do doc 07 §11 e as prioridades que mudaram em relação ao Android.
- `docs/adr/0003-rust-iron.md`:
  - o status passa a "aceito";
  - as quatro decisões abertas ganham a resposta (1 já estava; 2 com o `conversa-desktop`; 3 com a decisão 4; 4 com a autorização da Etapa 0);
  - o item 6 da decisão ganha a reconfirmação do D13/D14.
- `docs/auditoria-2026-11/00-LEIAME.md` §4: as linhas 4, 6, 8 e 10 com a resposta e a data.
- `TODO.md`:
  - na 0.1, as decisões 4, 6, 8 e 10, o registro no ADR, o registro no histórico e o teste marcados;
  - o "Estado" do topo atualizado.
- Registro `2026-11-09-12`: o campo "Commits" preenchido (`38009e7`).

## Como foi verificado
- O teste da 0.1 ficou atendido:
  - o ADR 0003 tem as decisões abertas respondidas e entra neste commit;
  - os ADR 0001 e 0002 já diziam "substituído por 0003/0004" (`26ef7d6`);
  - este registro.
- Só documentação: nada compilado, Iron sem mudança.

## Decisões
- A resposta vale como as recomendações do doc 00 §4, sem mudança.
- Na decisão 8, a "publicação" (abrir *issue* no `conversa` e no `conversa-web`) fica para quando o responsável vir a lista: é ação em outro repositório, visível para outras pessoas.

## Pendências / próximos passos
- 0.9: montar a lista das *issues* (S2+S18, S13, S4/S45/S22/S28…, W1–W5) e mostrar ao responsável antes de abrir.
- Etapa 0, ainda com o responsável: o SDK 10.0.26100 (administrador) e os testes 👤 da 0.7 (chamada desktop ↔ web, vídeo) e da 0.8 (ouvir o P4).
- Etapa 1, a seguir.

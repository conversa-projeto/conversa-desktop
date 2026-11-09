# 2026-11-08 · 01 · Auditoria de novembro: cliente desktop em Rust + Iron

- **Fluxo:** Planejamento e documentação (cita também: Iron; Sincronização com servidor e web; Repositório e build)
- **Tipo:** documentação | decisão
- **Itens:** ADR 0003, ADR 0004; docs 00–09 de `docs/auditoria-2026-11/`; IR-01…IR-30; S1–S49
- **Branch:** `iron` (criada da `nova-base`); no Iron, a worktree `iron-conversa` (branch `iron-conversa`, do `db6f961`)
- **Commits:** `26ef7d6` (documentação da auditoria); o hash e as marcas do `TODO.md` no commit seguinte

## Contexto
O responsável pediu uma versão desktop do projeto sobre o framework **Iron** (`C:\Users\danie\Desktop\GIT\iron`), clonando o `conversa-windows-fmx` na pasta `conversa-desktop`, com o mesmo levantamento feito no Kotlin e no FMX, "acrescentando apenas o conhecimento do Iron". Decisões dele no mesmo dia: Rust; Windows primeiro; Delphi "congelar como referência, mas, a maior referencia deve vir da versão Web e da Versão Kotlin"; "Pode alterar o Iron, fazendo é claro, uma worktree nova (iron-conversa)".

## O que foi feito
- Clone em `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop`; branch `iron` a partir da `nova-base`.
- Worktree do Iron `C:\Users\danie\Desktop\GIT\iron-conversa` (branch `iron-conversa`, do `db6f961`), sem mudanças no Iron; build do exemplo `OlaNome` nela (2 min 16 s, `target/` com 1,4 GB).
- `docs/contrato/openapi.json` trocado pela cópia do servidor de desenvolvimento (123 operações, igual ao do Android).
- `docs/auditoria-2026-11/`:
  - `00-LEIAME.md` (índice, resumo, decisões pendentes);
  - `01-contrato-servidor-atual.md` (cópia do doc do Android sincronizado até `331083b`, com as anotações de desktop do FMX revalidadas no `331083b`, marcadas com 🖥️);
  - `02-mudancas-desde-a-auditoria-fmx.md` (servidor `779c8ed`→`331083b`, web `e8d82cb`→`1dab7dd`, lições do Kotlin);
  - `03-inventario-web.md` (178 funcionalidades; §7 de desktop);
  - `04-auditoria-iron.md` (83 necessidades: ✅ 31, 🟡 27, ⬜ 24, 1 do app; R1–R9);
  - `05-matriz-paridade.md` (178 funcionalidades × Kotlin × Iron × fase: Kotlin ✅ 151, Iron ✅ 129 / 🟡 37 / ⬜ 8; 109 prontas dos dois lados; DSK-01…DSK-41);
  - `06-fila-de-correcoes.md` (221 FCs, 83 P0, com o mapa FMX → novo; ~16–22 semanas até o corte, ~24–32 até a paridade essencial);
  - `07-plano-nova-base.md` (D1–D20, crates, componentes, fases, critérios, riscos, protótipos P1–P4, escolhas de detalhe E1–E9);
  - `08-pendencias-servidor.md` (S1–S49 numa numeração só; W1–W5);
  - `09-pendencias-iron.md` (IR-01…IR-30 e as regras para mexer no Iron);
  - `apoio/LEIA.md`, `I1`–`I4` (varredura do Iron e da libwebrtc com `arquivo:linha`).
- `docs/adr/0003-rust-iron.md` (direção aceita) e `docs/adr/0004-midia-chamadas-rust.md` (proposto); os ADRs 0001 e 0002 marcados como substituídos.
- `CLAUDE.md` e `README.md` reescritos para Rust + Iron; `TODO.md` novo (o da base Delphi foi para `docs/auditoria-2026-10/TODO-base-delphi.md`).
- `docs/desenvolvimento/servidor-de-dev.md` (certificado com `rustls`, build do Rust, limites de teste com o Iron); `docs/design/cores.md` (as cores viram a paleta do projeto Iron); aviso de "substituído" no topo dos docs 00–08 de `docs/auditoria-2026-10/` e do TODO antigo; `docs/historico/_modelo.md` e `indice.md` (seção "Iron").
- Revisão cruzada no fim (2026-11-09): etapas do TODO casadas com as fases do doc 07; IR-13 sem tom de pele (como o web e o FC-418); IR-09 com 1×, 1,5×, 2× e 3×; IR-23 (assinatura e atualização) na etapa 9; critério de acessibilidade = 8; "doc 00 §4" nas decisões; destino do TODO antigo alinhado no doc 06 (FC-006, FC-009); no `TODO.md`, marcados os itens da 0.2 que este commit conclui.

## Como foi verificado
- Contagens com `grep`/`awk` (placar do doc 04, IDs do doc 03 × matriz do doc 05, números FC sem repetição no doc 06).
- Evidências do Iron conferidas no código do `db6f961` (`arquivo:linha` nos `apoio/I1`–`I3`); build real (`apoio/I4` §1).
- Pendências do servidor revalidadas no `331083b` e no web `1dab7dd` (doc 08).
- `curl --ssl-no-revoke https://localhost/api/docs/json` contra o servidor de desenvolvimento, com a validação do certificado ligada.

## Decisões
- Rust + Iron substitui a base Delphi (ADR 0003); arquitetura dos crates = módulos do Kotlin; Iron pela worktree.
- Mídia: libwebrtc da LiveKit, com protótipo antes (ADR 0004).
- Numeração única das pendências do servidor (S1–S42 do Android; S43–S49 para as S17–S24 do FMX que colidiam).
- Etapas do `TODO.md` com a mesma numeração do TODO do FMX (doc 07 §7), para as seções do índice continuarem valendo.
- Toque de chamada no desktop: 45 s, sem tocar nem recusar com o usuário longe, pendente antiga não recusada (E1, contorno da S44).
- Pendências novas do Iron achadas na matriz: IR-29 (trajeto no `MapView`) e IR-30 (campo de mensagem com peças).
- Preservação do FMX: neste clone faltam a branch `legado/abril-2026` e a tag `legado-v1-final`; o commit `9678749` está na `origin/chamada` e os *stashes* em `docs/legado/stashes/` (recriar no FC-002).

## Pendências / próximos passos
- As decisões do doc 00 §4 (Etapa 0, `delphi/`, repositório no GitHub, commits no Iron, ferramentas do Iron, D11/D13, protótipo de mídia, pendências no servidor, push).
- Nada foi enviado ao GitHub.

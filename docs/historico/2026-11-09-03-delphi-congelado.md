# 2026-11-09 · 03 · Nova base Delphi congelada em `delphi/`

- **Fluxo:** Repositório e build (cita também: Planejamento e documentação)
- **Tipo:** configuração | decisão
- **Itens:** FC-002 (concluído); decisão 2 da Etapa 0 (concluída); `TODO.md` 0.1 e 0.2
- **Branch:** `iron`
- **Commits:** `17a93c7` (`git mv` e docs); o hash no commit seguinte

## Contexto
Resto da decisão 2: tirar a nova base Delphi da raiz para o Rust nascer lá (doc 07 §2, D2). A preservação (branch `legado/abril-2026`, tags `legado-v1-final` e `delphi-nova-base-final`) já tinha sido feita e enviada (registro `2026-11-09-02`). O responsável autorizou: "Pode mover".

## O que foi feito
- `git mv` de 37 arquivos, sem mudar conteúdo (todas as renomeações 100% iguais):
  - `app/` → `delphi/app/` (5), `core/` → `delphi/core/` (15), `ui/` → `delphi/ui/` (4), `build/` → `delphi/build/` (2);
  - `testes/*.pas`, `ConversaTestes.dpr`, `ConversaTestes.dproj` → `delphi/testes/` (9);
  - `ferramentas/verificar-uses/` → `delphi/ferramentas/verificar-uses/` (2).
- Ficaram onde estavam: `legado/` (app de abril), `testes/fixtures/` (31 JSON, usados pelo Rust), `ferramentas/prototipo-ws/`, `docs/legado/stashes/`.
- Antes de mover: nenhum arquivo não versionado ou ignorado nessas pastas (`git status --ignored`), então nada ficou para trás.
- `delphi/LEIA.md` novo: o que é, que não entra no build nem na base nova, onde está o estado original, como compilar se precisar (de dentro de `delphi/`) e o aviso de que os docs citam os caminhos antigos.
- Os caminhos relativos do Delphi continuam valendo (as pastas mudaram juntas: `..\core`, `..\ui`, `..\bin` nos `.dproj`/`.dpr`; `%~dp0..` nos `.cmd`; o `verificar.mjs` toma como raiz a pasta dois níveis acima dele). Os testes acham as *fixtures* subindo as pastas a partir do `.exe` até `testes\fixtures`, a da raiz. **Não compilado** (Delphi Community nesta máquina: só pelo IDE).
- Documentos: `CLAUDE.md` (situação e tabela "Onde está cada coisa"), `README.md` (links e "Como compilar"), `docs/desenvolvimento/servidor-de-dev.md` §6.2, `docs/adr/0003-rust-iron.md` (decisão aberta 1 resolvida), `docs/auditoria-2026-11/00-LEIAME.md` §4 linha 2, `TODO.md` (decisão 2 e FC-002).

## Situação das referências de preservação
- Existem e estão no `conversa-desktop`: branch `legado/abril-2026` e tag `legado-v1-final` (`9678749`); tag `delphi-nova-base-final` (`b1f5283`).
- **Não existem mais como referências:** as 27 tags `legado/stash-NN` e a tag `legado/alteracao-base` de outubro (estavam só no clone antigo, que não existe mais). Sobrevivem como patches de texto em `docs/legado/stashes/`.

## Como foi verificado
- `git ls-files` sem `.pas`/`.dpr`/`.dproj` fora de `delphi/` e `legado/`; 38 arquivos em `delphi/` (37 + `LEIA.md`).
- `git rev-parse delphi-nova-base-final^{commit}` = `b1f5283`; `git diff b1f5283 e3cb279` (o commit anterior ao `git mv`) fora de `docs/` e dos `.md` da raiz: vazio, ou seja, a tag guarda o mesmo código que foi movido.
- `git diff --cached -M --name-status`: só `R100`.

## Decisões
- A nova base Delphi fica em `delphi/`, fora do build, e não é corrigida nem evoluída; o original é a tag `delphi-nova-base-final`.
- Os docs de outubro e de novembro continuam citando os caminhos antigos (`core/…`, `app/…`); o `delphi/LEIA.md` explica o prefixo. Não foram reescritos.

## Pendências / próximos passos
- A raiz agora está livre para o *workspace* Cargo (0.2, FC-004).

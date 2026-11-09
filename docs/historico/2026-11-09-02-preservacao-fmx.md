# 2026-11-09 · 02 · Preservação do FMX no `conversa-desktop`

- **Fluxo:** Repositório e build
- **Tipo:** configuração
- **Itens:** FC-002 (parte da preservação), FC-003; decisão 2 da Etapa 0 (parte); `TODO.md` 0.2 e 0.3
- **Branch:** `iron`; criadas a branch `legado/abril-2026` e as tags `legado-v1-final` e `delphi-nova-base-final`
- **Commits:** `ec24495` (registro e docs); o hash no commit seguinte

## Contexto
A preservação de outubro (branch `legado/abril-2026`, tag `legado-v1-final`) foi feita num clone que não existe mais e nunca chegou ao GitHub (registro `2026-11-08-01`). Depois da criação do `conversa-desktop` (registro `2026-11-09-01`), o responsável autorizou: "Pode enviar...".

## O que foi feito
- `git cat-file -t 9678749` → `commit` (o commit da preservação de outubro, "Usa wss://host/ws/ no WebSocket…", 2026-10-09; já está na história da `iron` e na `fmx/chamada`).
- `git branch legado/abril-2026 9678749`.
- `git tag -a legado-v1-final 9678749 -m "Estado final do app FMX antes da nova base"`.
- `git tag -a delphi-nova-base-final b1f5283 -m "Último estado da nova base Delphi (congelada)"` (`b1f5283` = ponta da `nova-base`, igual à `fmx/nova-base`; último commit Delphi antes dos docs da auditoria).
- `git push origin legado/abril-2026 delphi-nova-base-final legado-v1-final` (o `origin` é o `conversa-desktop`).
- `TODO.md` (decisão 2, 0.2 e 0.3), `docs/auditoria-2026-11/00-LEIAME.md` §4 linha 2, índice.

## Como foi verificado
- `git rev-parse` das três referências locais (`9678749`, `9678749`, `b1f5283`).
- `git ls-remote origin` com a branch e as duas tags apontando para os mesmos commits.

## Decisões
- A preservação vai para o `conversa-desktop` (privado). Nada foi enviado ao `conversa-windows-fmx` (remoto `fmx`).

## Pendências / próximos passos
- O resto da decisão 2: o `git mv` da nova base Delphi para `delphi/` (FC-002) espera o responsável.
- As 27 tags `legado/stash-NN` e a `legado/alteracao-base` não existem mais como referências: sobrevivem só como patches em `docs/legado/stashes/` (registrar na conclusão do FC-002).
- A `iron-conversa` do Iron não foi enviada: não tem mudanças (`db6f961` já está no `e-rust/iron`), e o push no repositório do Iron é do autor dele.

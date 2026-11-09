# 2026-11-09 · 01 · Repositório `conversa-desktop` no GitHub

- **Fluxo:** Repositório e build (cita também: Planejamento e documentação)
- **Tipo:** decisão | configuração
- **Itens:** decisões 3 e 9 da Etapa 0 (`TODO.md` 0.1 e 0.3; doc 00 §4); FC-003
- **Branch:** `iron`
- **Commits:** `33ef274` (registro e docs); o hash no commit seguinte

## Contexto
Depois do commit da auditoria (`26ef7d6`, `1923fc7`), a pergunta foi para onde enviar a branch `iron`: o `conversa-windows-fmx` ou um repositório novo (decisão 3). Resposta do responsável: "Crie um novo repositório, consegue? Na mesma organização, e privado...".

## O que foi feito
- Criado `github.com/conversa-projeto/conversa-desktop`, **privado**, com a descrição "Cliente desktop do Conversa em Rust com o framework Iron (Windows primeiro)" (`gh repo create`, conta do responsável, admin da organização).
- Remotos do clone: o `origin` antigo (`conversa-windows-fmx`) renomeado para `fmx`; `origin` novo apontando para o `conversa-desktop`.
- Push só da branch `iron` (com toda a história que veio do FMX), que vira a branch padrão do repositório novo. As outras branches (`main`, `chamada`, `nova-base`) continuam só no `conversa-windows-fmx`.
- `TODO.md`: decisões 3 e 9 marcadas; 0.3 com os remotos e o push da preservação (branch `legado/abril-2026`, tags) para depois do FC-002.
- `docs/auditoria-2026-11/00-LEIAME.md` §4 (linhas 3 e 9), `README.md` (ecossistema) e `CLAUDE.md` (seção "Git", remotos).

## Como foi verificado
- `gh repo view conversa-projeto/conversa-desktop --json visibility` → `PRIVATE`.
- `git remote -v`; `git ls-remote origin` com a `iron` no mesmo commit local.

## Decisões
- Repositório próprio para o desktop, privado, na mesma organização; o `conversa-windows-fmx` fica como a base Delphi congelada (remoto `fmx`, só leitura).

## Pendências / próximos passos
- Push da branch `legado/abril-2026` e das tags `delphi-nova-base-final` e `legado-v1-final` depois do FC-002, com autorização.
- A `iron-conversa` do Iron continua sem publicar: o CI e outros computadores não compilam o app até ela estar acessível (risco R2 do doc 04).

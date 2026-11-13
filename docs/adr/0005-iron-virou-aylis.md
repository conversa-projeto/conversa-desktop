# ADR 0005 — O Iron virou o Aylis

- **Status:** **aceito** em 2026-11-13 pelo responsável ("Sim, migre"). Complementa o ADR 0003 (Rust + Iron), que continua valendo com o framework sob o nome novo.
- **Data:** 2026-11-13
- **Base:** registro `docs/historico/2026-11-13-01-migracao-para-o-aylis.md`; `CLAUDE.md` do Aylis (`C:\Users\danie\Desktop\GIT\aylis\CLAUDE.md`)

## Contexto
- Em 2026-11-12, entre 19:34 e 19:43, o framework Iron passou a se chamar **Aylis**:
  - o repositório é o `https://github.com/e-rust/aylis`, com um clone em `C:\Users\danie\Desktop\GIT\aylis`;
  - o histórico é novo: 11 commits desde 2026-11-09, e o `main` está no `3255a77` (0.2.0-beta.5);
  - os crates viraram `aylis-*`, os forms `{"aylis": 1, ...}` e o projeto `.aylisproj`;
  - a IDE instalada saiu de `AppData\Local\Programs\iron` para `Programs\aylis` (com `aylis-ide.exe`, `aylis-tool.exe` e `aylis-migrate.exe`).
- As pastas `iron`, `iron-conversa` e `iron-tabernaculo` saíram da máquina. A junção `app/.iron/sdk` ficou apontando para o nada, e o app parou de compilar ("no matching package named `iron` found").
- Na `iron-conversa` nada tinha mudado (`db6f961`, sem commit). Nenhuma IR do doc 09 foi feita nela, então não há trabalho do Iron a levar para o Aylis.
- O `aylis-migrate` converte projetos entre versões do formato do próprio Aylis. Ele ainda não tem nenhum salto e não lê `.ironproj`.

## Decisão
O app passa a depender do **Aylis**, pelo mesmo esquema de antes:
- **A worktree `aylis-conversa`** (branch `aylis-conversa`, criada do `main` em `3255a77`), em `C:\Users\danie\Desktop\GIT\aylis-conversa`. A árvore principal do Aylis não é mexida.
- **A junção `app/.aylis/sdk`** até ela, fora do git, e o `exclude = ["app/.aylis"]` no workspace.
- **O `"sdk": ".aylis/sdk"` no `app/Conversa.aylisproj`.** Com uma pasta fixa na chave `sdk`, o gerador do Aylis escreve o caminho relativo no `Cargo.toml` e **não refaz a junção**. Isso acaba com a armadilha do Iron: o "Gerar código" da IDE instalada trocava a junção para o SDK da instalação (registros `2026-11-09-17` e `2026-11-10-03`).
- **A conversão foi feita à mão**, já que o `aylis-migrate` não cobre o Iron:
  - `iron` virou `aylis` no código, nos testes, nos exemplos, nos protótipos, nas regras de dependência e na configuração;
  - os forms e os ícones ganharam a chave e o cabeçalho do formato novo;
  - o código foi gerado de novo pelo `aylis-tool` (`GENERATOR_VERSION` 11).
- **Os handlers vão para a pasta do form:** o gerador do Aylis põe o arquivo de cada form numa pasta igual à do `.json` (`app/rust/src/forms/<tela>/<form>.rs`). Ele moveu os 10 arquivos sem mudar o código.
- **O que não muda:**
  - a branch deste repositório continua `iron`;
  - os nomes `IR-nn` do doc 09 e os documentos da auditoria de novembro ficam como estão, porque registram o tempo do Iron;
  - o `04-auditoria-iron.md` e o `09-pendencias-iron.md` mantêm o nome;
  - as regras de antes valem para o Aylis: commit na worktree só com a autorização do responsável, e push e junção na `main` só pelo autor.

## Consequências
- O app compila e testa contra o Aylis 0.2.0-beta.5 (`verificar.ps1` limpo, 570 testes). Do `db6f961` do Iron ao `3255a77` do Aylis, o que o app usa só mudou de nome; os únicos ajustes vieram dos handlers na pasta do form (o registro conta).
- As ferramentas MCP `iron` e `iron-sessao` apontavam para a instalação antiga. Até haver um MCP do Aylis ligado a esta conversa, os forms são editados no arquivo, com o projeto fechado na IDE, e o código é gerado pelo `aylis-tool generate`.
- Atualizar o Aylis do app quer dizer trazer commits da `main` do Aylis para a `aylis-conversa` de propósito, rodar os testes do app e registrar.

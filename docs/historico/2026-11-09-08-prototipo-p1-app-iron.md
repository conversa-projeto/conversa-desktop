# 2026-11-09 · 08 · Protótipo P1: o projeto Iron do app e a volta da rede à janela

- **Fluxo:** Planejamento e documentação (cita também: Repositório e build, Fundação)
- **Tipo:** código | build | decisão
- **Itens:** `TODO.md` 0.5 e o último item da 0.6; FC-100, FC-007 (README e `servidor-de-dev.md`), FC-118; doc 07 §2, §10 P1, D3, D5; doc 09 §1.8
- **Branch:** `iron`
- **Commits:** `52fc22f`; o clone limpo e o `code-sync.json` atualizado no commit seguinte

## Contexto
O P1 da Etapa 0 prova o projeto Iron do app antes dos crates da Fundação: o `.ironproj` com a paleta do `docs/design/cores.md`, o `app/rust/` com lib + bin, o Iron pela worktree `iron-conversa` (sem mudança nela), o Direct2D no Windows e a janela principal vazia com o ícone de bandeja. O último item do P2 (registro 07) dependia dele: levar um resultado da rede à janela por `Poster::post_to`.

## O que foi feito
- **Projeto criado pelo `iron-tool new`** do `iron-tool` compilado da `iron-conversa` (`db6f961`), numa pasta fora do repositório, e copiado para `app/`:
  - `app/Conversa.ironproj`: form principal `frmPrincipal` (`forms/principal.json`, criado no início), tema `Windows 11 Light`, fonte Inter, `pt-BR`, publicação (`Conversa` 0.1.0, ícone `assets/images/icone.png`), renderizador `d2d` no Windows e as 63 cores do `colors` (as 10 do tema do Iron apontando para a paleta e os 53 tokens da `cores.md` §7.2; regra na nova §7.8 da `cores.md`).
  - `app/forms/principal.json`: 1100×720, título "Conversa", o `TrayIcon` `trayIcone` (dica "Conversa", menu "Abrir Conversa;-;Sair do Conversa", `on_click` e `on_menu`).
  - `app/assets/`: a fonte Inter (com o `OFL.txt`) e o ícone, o `public/logo.png` do `conversa-web` (400×400) reduzido para 256×256, o maior que o build do Iron embute no exe.
  - `app/rust/`: `Cargo.toml` (pacote `conversa`, lib + bin, `iron` com `default-features = false` e só a *feature* `tray`, `d2d` no bloco `iron:render`, `dev = ["iron/dev"]`, `iron-build`; os perfis gerados saíram porque num membro o cargo os ignora: ficam no `Cargo.toml` da raiz), `build.rs`, `src/lib.rs` (`app()`), `src/main.rs`, `generated/` (refeito pelo `iron-tool generate`; os arquivos de controle dele, `components/index`, `recorded`, `sources` e `version`, ficam no git como nos exemplos do próprio Iron).
  - `app/code-sync.json`: as ligações dos eventos aos handlers que o gerador mantém.
  - `app/rust/src/forms/principal.rs`: os handlers da bandeja (clique e "Abrir Conversa" trazem a janela para a frente; "Sair do Conversa" fecha o form principal e, com ele, o app).
- **Testes sem janela** `app/rust/tests/janela_principal.rs` (`conversa::app()`): as cores do tema batem com a paleta; o título e o menu da bandeja; "Sair do Conversa" fecha o form; um `post_to` de outra thread só muda o título depois do `process_posted`.
- **A rede na janela (0.6):** `app/rust/examples/rede_na_janela.rs`, com `rustls` (`ring`), `reqwest` (`rustls-no-provider`) e `tokio` só como `[dev-dependencies]` (as mesmas do `ferramentas/prototipo-rede`). Um runtime do tokio numa thread própria faz `GET /api/usuario/permissoes` sem token, e o resultado volta ao título da janela por `Poster::post_to`; `--fechar-em N` fecha sozinho.
- **Workspace:** `members` com `app/rust` e **`exclude = ["app/.iron"]`**. A junção `app/.iron/sdk` fica dentro da pasta do *workspace*, e o cargo tomava os 27 crates do Iron por membros (`cargo metadata --no-deps`). O `cargo clippy --workspace` lintava o `iron-build` (5 erros), e o `cargo test --workspace` rodaria os testes do Iron, contra o combinado de 2026-11-09. O `Cargo.lock` passa a ter o grafo do app.
- **`cargo fmt --check` sem `--all`:** o `--all` inclui as dependências por caminho e passava pelo Iron mesmo com o `exclude`. Trocado no `CLAUDE.md`, no `rustfmt.toml`, no `TODO.md`, no doc 06 (FC-100 e FC-102), no README e no `servidor-de-dev.md`. O `generated/mod.rs` sai do gerador fora do estilo do `rustfmt`, então a regra é rodar `cargo fmt` depois de cada `iron-tool generate` (`CLAUDE.md`).
- **`.gitattributes`:** `/app/rust/generated/** text eol=lf`, porque o `iron-tool` compara byte a byte os arquivos de controle do gerador, que não têm extensão (`index`, `version`; `crates/iron-project/src/bindings.rs:546, 662`). Com o CRLF do `core.autocrlf`, um clone limpo os daria por desatualizados.
- **`deny.toml`:** `wildcards = "allow"`, como no do Iron. Com o app no grafo, o `wildcards = "deny"` dava 13 erros nas dependências por caminho entre os crates do Iron (sem `publish = false`, o `allow-wildcard-paths` não vale para elas).
- **Documentação:**
  - README, "Como compilar": requisitos, o `iron-tool` da `iron-conversa`, a junção, os comandos e o disco.
  - `docs/desenvolvimento/servidor-de-dev.md`: o Delphi da §2 resumido numa linha; o resultado do P2 sobre a revogação; os números do P1 na §6.1.
  - `docs/design/cores.md` §7.8: a regra da paleta do projeto Iron.
  - Doc 09 §1.8: a resposta sobre o caminho do Iron.
  - `CLAUDE.md`: a armadilha do `exclude`.

## Como foi verificado
- `cargo build -p conversa` do zero em 119 s; `cargo build --release` em 97 s. Exe de **11,8 MB** em debug e **10,2 MB** em release (10.740.736 bytes, sem LTO nem `strip`). O build do Iron não avisou mais do ícone depois da troca para 256×256.
- `iron-tool generate app\Conversa.ironproj`: acrescentou os *stubs* dos handlers e a *feature* `tray`, e a linha do `iron` continuou em `../.iron/sdk/crates/iron` (TODO 0.5: nenhum dos dois caminhos do doc 09 §1.8).
- `cargo test --workspace`: só os testes do app e do protótipo (4 de tela passam; nenhum do Iron). `cargo clippy --workspace --all-targets -- -D warnings` e `cargo clippy -p conversa --all-targets --features dev -- -D warnings` limpos; `cargo fmt --check` limpo; `cargo deny check` com `advisories ok, bans ok, licenses ok, sources ok` (15 avisos de versão duplicada e 6 licenças da lista do Iron que o grafo não usa).
- `rede_na_janela --fechar-em 4` com `IRON_SNAPSHOT` (build `dev`), contra o servidor de desenvolvimento: resultado `HTTP 401` pronto em 0,80 s; o job rodou na thread da tela em 0,94 s (título "Conversa — servidor: HTTP 401"); a janela fechou 4 s depois, código 0. A janela e o ícone de bandeja apareceram na tela por ~5 s.
- Captura `frmPrincipal.png` de 1650×1080 (1100×720 a 150%): as 1710 amostras são `#F5F5F5`, o `fundo` da paleta (teste 👤 do TODO 0.5 pela captura).
- O `target/` somou 6,2 GB (debug 5,3 GB, release 0,9 GB); 20,8 GB livres no C: depois.
- **Clone limpo (TODO 0.2 e 0.5, depois do `52fc22f`):** `git clone --branch iron` no scratchpad, seguindo o README.
  - O `iron-tool generate` criou a junção `app/.iron/sdk` → `iron-conversa`. Depois do `cargo fmt`, o `generated/mod.rs` ficou igual ao commitado.
  - Mudaram só o `code-sync.json` e as horas em `recorded`/`sources`. O `code-sync.json` commitado ainda tinha os hashes dos *stubs* vazios, porque o `generate` não tinha rodado depois de os handlers ganharem corpo. Atualizado no repositório no commit seguinte. As horas mudam em todo clone, como nos exemplos do Iron.
  - `cargo build --workspace` do zero em 132 s; `cargo test --workspace` com os 4 testes de tela passando; `cargo deny check` limpo; `target/` de 1,6 GB.
  - O `conversa.exe` do clone abriu a janela "Conversa" em 0,75 s (respondendo, 61 MB) e fechou com código 0 pelo `WM_CLOSE`.
  - O clone foi apagado depois (a junção primeiro).

## Decisões
- **Tema base `Windows 11 Light`** (escolha minha no P1, revisável): a paleta cobre as cores de papel; o resto (hover, foco, rolagem) vem do tema. O escuro fica para a Etapa 2 (`cores.md` §7.5).
- **Nomes das cores em `snake_case`** do token da `cores.md`, alfa em `#RRGGBBAA`. Os tokens "só no doc" e os "só do desktop" ficam de fora por enquanto (`cores.md` §7.8).
- **Ícone:** o logo do `conversa-web` reduzido para 256×256, até haver um ícone próprio do desktop (`.ico` com vários tamanhos fica para a Etapa 9, publicação).
- **A rede do protótipo fica num exemplo**, com dependências só de desenvolvimento: o app não depende do `reqwest` (a rede será do `conversa-rede`, Etapa 1).
- **O `generated/` é formatado pelo `cargo fmt`** em vez de ficar fora dele: um `#[rustfmt::skip]` no `mod generated` tiraria do fmt também o `src/forms/`, que o `generated/mod.rs` inclui.

## Pendências / próximos passos
- Depois de mexer em handler ou form: `iron-tool generate` e `cargo fmt` antes do commit, para o `code-sync.json` acompanhar o código.
- 0.7 (P3, mídia das chamadas; avisar antes da chamada de teste) e 0.8 (P4).

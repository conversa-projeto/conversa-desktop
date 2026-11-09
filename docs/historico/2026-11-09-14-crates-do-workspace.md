# 2026-11-09 · 14 · Etapa 1.2: os 11 crates do núcleo e as regras de dependência

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.1 (o espaço e a `iron-conversa`; o adiamento das IR) e 1.2; FC-101; doc 07 §2 e D6
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
A Etapa 1 começou em 2026-11-09 (registro `2026-11-09-13`). A 1.2 cria os crates do núcleo do doc 07 §2, os mesmos módulos do Kotlin, com as regras de quem pode depender de quem. A 1.1 abre a etapa com a conferência do disco e da worktree do Iron.

## O que foi feito
- **1.1:**
  - 36,4 GB livres no C:; a `iron-conversa` limpa no `db6f961`.
  - As quatro IR da etapa (IR-28, IR-16, IR-18 e IR-23) ficam para depois. Cada uma pede a bateria "antes do commit" do Iron (o `target/` dela passou de 24,9 GB na 0.4, e roda por horas) e a autorização do commit (decisão 4). Até o responsável pedir, o app usa os contornos do doc 09 §2.
- **1.2, crates em `crates/`:**
  - `conversa-modelo`, `-rede`, `-banco`, `-sessao`, `-registro`, `-dados`, `-midia`, `-webrtc`, `-chamada`, `-sistema` e `-testes`.
  - Cada um tem o `Cargo.toml`, o `src/lib.rs` com o papel do crate (≈ o módulo do Kotlin e a linha do `TODO.md` em que entra) e um teste, que confere a própria regra de dependência.
- `crates/regras-de-dependencia.rs`: a tabela das regras e a conferência de um `Cargo.toml`. Cada crate o inclui no teste com `include!`; assim nenhum crate depende de outro para provar a regra.
  - **A conferência recusa:**
    - uma dependência interna fora da regra;
    - o Iron fora do `iron-media` na `midia` e no `webrtc`;
    - um crate novo fora da tabela;
    - a forma `[dependencies.nome]`, que a leitura não entende.
  - **Acrescentado ao doc 07 §2:**
    - `sistema` só de `modelo` e `registro`;
    - a `chamada` também usa a `midia` e o `webrtc`, porque o `GerenciadorChamadas` é o dono da mídia;
    - o `testes` usa todos;
    - os testes podem ter o `conversa-testes` em `[dev-dependencies]`.
- `conversa-modelo`: o `Relogio` (a hora em UTC, injetada como o `Clock` do Kotlin) e o `RelogioDoSistema`.
- `conversa-testes`:
  - `fixtures::ler`, `ler_json` e `nomes`, da pasta `testes/fixtures/`. Só aceitam nomes simples, sem pasta nem `..`.
  - O `RelogioControlado`: os clones dividem a mesma hora; ele avança e pode ser posto num momento.
  - O tempo dos *timers* é o do tokio (`start_paused`), anotado no crate.
  - Os *fakes* da `ConversaApi` e do socket entram com elas (1.8 e 1.14).
- `Cargo.toml` da raiz:
  - os 11 crates em `members`, um a um (o arquivo das regras fica em `crates/`, e um `crates/*` o pegaria);
  - `[workspace.dependencies]` com os crates internos, o `serde_json` e o `time`.
- `Cargo.lock`: o `time` e as dependências dele (`deranged`, `num-conv`, `powerfmt`, `time-core`, `time-macros`).
- `docs/auditoria-2026-11/07-plano-nova-base.md` §2: as regras acrescentadas e onde está a conferência.
- `TODO.md`:
  - 1.1: a primeira linha marcada e a nota do adiamento das IR;
  - 1.2: as três linhas marcadas;
  - a linha do `conversa-testes` dividida: os *fakes* ficam com ⛔ para a 1.8 e a 1.14.

## Como foi verificado
- `cargo test --workspace`: todos passam, com os 4 testes sem janela do app. O `conversa-testes` tem 13 testes:
  - as regras, com casos que têm de falhar (`should_panic`);
  - as *fixtures*: as 31 são JSON, e `../Cargo.toml` e `sub/login.json` são recusados;
  - o relógio.
- **Provocado de propósito:** com `conversa-dados.workspace = true` no `conversa-rede`, o teste dele falhou com "conversa-rede não pode depender de conversa-dados (doc 07 §2)". Desfeito em seguida.
- `cargo tree -p <crate> -e normal,build`: nenhum crate do núcleo puxa o Iron. Os internos são só os esperados (o `testes` puxa o `modelo`). Sem ciclos.
- `cargo clippy --workspace --all-targets -- -D warnings` e `cargo fmt --check` limpos.
- **Iron:** sem mudança e sem os testes dele.

## Decisões
- **As regras num arquivo incluído:** um teste por crate, sem dependência entre os crates só para testar.
- **Os acréscimos às regras** do doc 07 (`sistema`, `chamada` e `testes`) seguem o Kotlin: o `:feature:chamada` usa o `:core:webrtc`.
- **IR da 1.1 adiadas,** com os contornos da própria seção, até o responsável pedir a bateria do Iron.

## Pendências / próximos passos
- 1.3: o `ferramentas/verificar.ps1`.
- 1.4: o `conversa-registro`.
- IR-28, IR-16, IR-18 e IR-23 no Iron, quando o responsável pedir: avisar antes da bateria.

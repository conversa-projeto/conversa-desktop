# 2026-11-09 · 05 · Linha de base da bateria do Iron no `db6f961`

- **Fluxo:** Iron
- **Tipo:** build | decisão
- **Itens:** `TODO.md` 0.4; FC-117; decisão 1 da Etapa 0
- **Branch:** `iron`; na `iron-conversa`, nada mudou (`db6f961`, sem commit)
- **Commits:** (preencher)

## Contexto
O responsável autorizou a Etapa 0 ("Ok, as outras duas estão autorizadas... Pode iniciar o desenvolvimento...", 2026-11-09: decisões 1 e 7). A 0.4 pede a bateria "antes do commit" do Iron rodada **sem nenhuma mudança** na worktree, para que as falhas que já existem não sejam atribuídas depois às IR-nn do app.

Depois da rodada o responsável perguntou por que havia coisa de Android: a checagem `cargo ndk` é só parte da bateria do Iron (compila os crates do Iron para Android; não toca no projeto Kotlin, que continua sem alteração no `35fd51d`). Combinado em seguida: **sem mudança no Iron, nada de rodar os testes do Iron**. A bateria só volta quando uma IR for de fato necessária, com aviso antes.

## O que foi feito
Na `C:\Users\danie\Desktop\GIT\iron-conversa` (branch `iron-conversa`, `db6f961`, `git status` limpo), Rust 1.99.0, `cargo-ndk` 4.1.2, `ANDROID_NDK_HOME` = NDK `30.0.16248370` só na sessão do *script*:

| Passo | Comando | Resultado | Tempo |
|---|---|---|---|
| 1 | `cargo test --workspace --exclude iron-platform-winit` | **falhou** (101): parou no 1º alvo com falha, o `iron-demos --test demos` | 480 s (compilação + testes) |
| 1b | o mesmo com `--no-fail-fast` | 298 executáveis de teste: **1142 passam, 6 falham, 36 ignorados**; 4 alvos com falha | 210 s |
| 2 | `cargo test --release -p iron-controls --test giant_screen` | passou | 67 s |
| 3 | `cargo check --target wasm32-unknown-unknown -p` `iron-core`, `iron-controls-base`, `iron-controls`, `iron-controls-charts`, `iron-media`, `iron-vector`, `iron-platform-winit`, `iron` | os 8 passam | 1–57 s cada |
| 4 | `cargo ndk -t x86_64 -P 26 check -p` (os mesmos 8) | os 8 passam | 1–188 s cada (`iron-platform-winit` 188 s) |

**Falhas que já existem no `db6f961`** (nenhuma tem a ver com o app):

| Alvo | Teste | Causa |
|---|---|---|
| `iron-demos --test demos` | `every_web_class_is_in_exactly_one_family` | **do código**: `demos.rs:23`, `iron_tools::publish::demo_families()` não tem a família `Standard`/`standard` |
| `iron-host --test bridge` | `sessions_in_python`, `sessions_in_java` | **da máquina**: sem Python (só o atalho da Microsoft Store em `WindowsApps\python.exe`) e o Java 8 antes do 17 no `PATH` |
| `iron-host --test languages` | `java` | **da máquina**: `UnsupportedClassVersionError` (classe do Java 17, versão 61, rodando no Java 8) |
| `iron-host --test python_backend` | `python_backend_with_sqlite_round_trip`, `a_python_backend_sends_from_other_threads_and_posts_to_the_main_one` | **da máquina**: sem Python ("o backend terminou sem mandar {"cmd": "run", …}") |

**Espaço:** o `target/` da worktree chegou a **24,9 GB** (22,6 GB só do passo 1); o C: foi de 36,4 GB livres a 12,6 GB. No fim, `cargo clean` na worktree (38.056 arquivos, 24,9 GB) → 35,7 GB livres.

Os registros de cada passo ficaram na pasta temporária da sessão (fora do repositório).

## Como foi verificado
- `git -C …\iron-conversa status --short` vazio antes e depois; `git rev-parse --short HEAD` = `db6f961`.
- Os totais vêm das linhas `test result:` do registro do passo 1b; as causas, das mensagens de cada `panicked at`.

## Decisões
- A linha de base vale como está: as 5 falhas do `iron-host` são do ambiente (Python e Java) e não afetam o app, que não usa as pontes de linguagem do Iron. Instalar Python ou trocar o `PATH` do Java não é preciso para o Conversa.
- Testes do Iron só quando o Iron mudar (pedido do responsável depois desta rodada).

## Pendências / próximos passos
- Quando houver uma IR (Etapa 1.1 em diante): avisar antes, rodar a mesma bateria e comparar com esta tabela.
- A falha do `iron-demos` é do autor do Iron (não é IR do Conversa).

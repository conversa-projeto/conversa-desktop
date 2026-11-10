# 2026-11-10 · 03 · A IDE do Iron reaberta e os registros dela em dia

- **Fluxo:** Repositório e build
- **Tipo:** configuração
- **Itens:** o projeto Iron do app (`app/`); a junção `app/.iron/sdk` (registro `2026-11-09-17`)
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O responsável pediu para reabrir a IDE do Iron com a mesma correção da sessão do Tabernáculo. A correção (dela, para o usuário inteiro) foi esta: a IDE que o MCP abre nasce sem o `CARGO_HOME` e o `RUSTUP_HOME`, e o `cargo` dela caía no rustup de `C:\Users\danie\.rustup`, sem versão padrão. O "Verificar ambiente" dizia "Rust (cargo) não encontrado". Ela pôs `default_toolchain = "1.99.0-x86_64-pc-windows-msvc"` no `settings.toml` daquele rustup; nada mudou em `C:\Rust`. Aqui só faltava reabrir: a IDE antiga ainda tinha o ambiente completo.

## O que foi feito
- **A IDE:** fechada por "Arquivo → Sair" (nada por salvar) e aberta de novo pelo MCP, com o `app/Conversa.ironproj`. O "Verificar ambiente" da nova diz Windows "pronto", com o cargo 1.99.0 e o linker do MSVC (não usei o "Corrigir…": no Rust, ele instalaria um terceiro rustup).
- **A junção de novo:** ao abrir, a IDE nova refez o código e trocou a junção `app/.iron/sdk` para o SDK da instalação (`AppData\Local\Programs\iron\iron`). Refeita para a `iron-conversa` (`rmdir` só da junção e `mklink /J`). O `generated/mod.rs` reescrito voltou ao do commit com o `cargo fmt`.
- **`app/code-sync.json` e `app/rust/generated/components/recorded`:** o que a IDE gravou ao abrir. O `code-sync.json` passou a conhecer o `frmPrincipal.form_show` da 1.13 (estava com a marca antiga), e o `recorded`, as marcas dos fontes de agora (o `servidor.rs` com 5619 bytes). Os dois já iam no controle de versão.
- **`.gitignore`:** o `app/rust/generated/components/checked.json`, novo: o cache da verificação dos forms, com as marcas de hora de cada arquivo (`iron-project/src/check.rs`). Muda a cada máquina e a cada abertura; sem ele, a IDE só confere tudo de novo.
- **`CLAUDE.md`:** a armadilha da junção agora diz que **abrir** o projeto na IDE instalada também pode trocá-la.

## Como foi verificado
- `dir /AL app\.iron`: `sdk [C:\Users\danie\Desktop\GIT\iron-conversa]`.
- `git diff app/rust/generated/mod.rs` vazio depois do `cargo fmt`.
- O diálogo "Verificar ambiente" da IDE nova (lido pelo MCP, sem clicar em nada além de "Fechar").

## Decisões
- **O `checked.json` fica fora do controle de versão; o `recorded` continua dentro.** O `recorded` já estava no repositório desde a 0.6, e o `code-sync.json` depende dele para saber em que linguagem um handler mudou. O `checked.json` é só cache.

## Pendências / próximos passos
- Depois de cada abertura do projeto na IDE instalada, conferir a junção (`dir /AL app\.iron`).

# 2026-11-09 · 06 · *Workspace* Cargo, toolchain fixa, `cargo-deny` e fim de linha

- **Fluxo:** Repositório e build
- **Tipo:** build | configuração
- **Itens:** `TODO.md` 0.2 (*Workspace* Cargo e build reprodutível); FC-004; DSK-26
- **Branch:** `iron`
- **Commits:** `37137d5` (junto com o P2, registro 07); o `exclude = ["app/.iron"]` e o `wildcards = "allow"` vieram no P1 (registro 08)

## Contexto
Primeiro código Rust do repositório (o protótipo P2, registro `2026-11-09-07`): precisa do *workspace* na raiz, da versão do Rust fixa e da conferência de licenças antes de entrar qualquer dependência.

## O que foi feito
- `Cargo.toml` (raiz): *workspace* `resolver = "3"`, por enquanto com o membro `ferramentas/prototipo-rede` (o `app/rust` entra no P1, os `crates/*` na Etapa 1.2); `[workspace.package]` (versão 0.1.0, edição 2024, `rust-version` 1.88, MIT, `publish = false`); perfis copiados do Iron: `dev` com `debug = "line-tables-only"`, dependências com `opt-level = 2` e sem depuração, e os crates que pintam o quadro (`iron-core`, `iron-controls*`, `iron-skia`, `iron-d2d`, `iron-platform-winit`) com `opt-level = 1`.
- `rust-toolchain.toml`: `1.99.0`, perfil mínimo + `rustfmt` e `clippy`, alvo `x86_64-pc-windows-msvc`.
- `rustfmt.toml`: `max_width = 120`.
- `deny.toml`: partindo do do Iron (o app liga o Iron inteiro): mesmas licenças aceitas (permissivas, MPL-2.0 e as de fonte; nada de GPL/LGPL/AGPL), `yanked = "deny"`, `unmaintained = "workspace"`, só o crates.io, versão `*` proibida e caminho permitido; conferido para Windows, Linux e macOS.
- `cargo-deny` 0.20.2 instalado (`cargo install cargo-deny --locked`, 274 s) em `C:\Rust\cargo\bin`.
- `Cargo.lock` versionado.
- `.gitignore`: o bloco do Delphi que ignorava **todo** `*.json` e `*.png` (o `conversa.json` do legado guarda a senha) ficou só em `legado/` e `delphi/` (os forms, traduções e ícones do Iron são JSON e PNG); entram `/target/` e `**/.iron/` (a junção `.iron/sdk` até o Iron desta máquina).
- `.gitattributes`: `/legado/Conversa.dproj -text` (o arquivo foi guardado sem normalizar e o Git o vê como binário; com a regra `*.dproj text eol=crlf` ele aparecia modificado em todo clone, com os **mesmos bytes** do índice: `git hash-object --no-filters` = `git rev-parse :legado/Conversa.dproj` = `97f5f2a`); `*.rs`, `*.toml`, `Cargo.lock`, `*.ironproj` e os JSON de `app/` com LF também na cópia de trabalho (é o que o cargo, o rustfmt e o `iron-tool` escrevem); fontes, áudio e vídeo como binários.

## Como foi verificado
- `cargo build -p prototipo-rede`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo fmt --all` sem aviso.
- `cargo deny check` → código 0; avisos só de `getrandom` 0.2 (via `ring`) e 0.4 (via `tungstenite`) e de licenças da lista que ainda não aparecem (vão aparecer com o Iron).
- `git status`: o `legado/Conversa.dproj` não aparece mais modificado; `git check-attr text eol` nos arquivos novos dá `eol: lf`.

## Decisões
- **O Iron não vai para `[workspace.dependencies]`.** O "Gerar código" do Iron reescreve a linha do `iron` no `app/rust/Cargo.toml` com o caminho `../.iron/sdk/...` (`iron-conversa/crates/iron-project/src/codegen.rs:58-99`), uma junção que o próprio `iron-tool` cria até a pasta onde ele foi compilado. Por isso o `iron-tool` deste app é **o compilado da `iron-conversa`** (`cargo build --release -p iron-tools` lá), e nunca outro: assim a junção aponta para a worktree. O TODO 0.2 previa `path = "../../iron-conversa/..."` na raiz; ficou registrado o caminho real.
- Licenças iguais às do Iron, para o `cargo deny` do app não reprovar o que o autor do Iron já aceitou.

## Pendências / próximos passos
- O teste da 0.2 (clone limpo com a `iron-conversa` ao lado: `cargo build`/`test` e `cargo deny check`) fica para depois do P1, com o `app/rust`.

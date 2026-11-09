# 2026-11-09 · 04 · Ferramentas para a bateria do Iron

- **Fluxo:** Iron (cita também: Planejamento e documentação)
- **Tipo:** configuração | decisão
- **Itens:** decisão 5 da Etapa 0; `TODO.md` 0.4 (só a preparação; a linha de base não foi rodada); FC-117 (parte)
- **Branch:** `iron`; na `iron-conversa`, nada mudou
- **Commits:** `b789021` (registro e docs); o hash no commit seguinte

## Contexto
A bateria "antes do commit" do Iron (`CLAUDE.md` da `iron-conversa`, "Antes do commit") pede `cargo check --target wasm32-unknown-unknown` e `cargo ndk -t x86_64 -P 26 check` dos crates mexidos. Nada disso estava instalado. Longe do computador, o responsável perguntou: "vc consegue fazer a instalação sozinho?".

## O que foi feito
- `rustup target add wasm32-unknown-unknown` (componente `rust-std` do canal estável).
- `cargo install cargo-ndk --locked` → `cargo-ndk` 4.1.2 em `C:\Rust\cargo\bin` (34 s; com ele vêm `cargo-ndk-env`, `cargo-ndk-runner` e `cargo-ndk-test`).
- `rustup target add x86_64-linux-android`: não estava na decisão 5, mas o `cargo ndk -t x86_64` da bateria não funciona sem ele.
- Nada foi gravado nas variáveis do Windows: o `ANDROID_NDK_HOME` vai na sessão do shell que roda a bateria (`%LOCALAPPDATA%\Android\Sdk\ndk\30.0.16248370`).
- Docs: `TODO.md` (decisão 5 e 0.4), `docs/auditoria-2026-11/00-LEIAME.md` §4 linha 5, `docs/auditoria-2026-11/09-pendencias-iron.md` §1, `docs/desenvolvimento/servidor-de-dev.md` §6.1.

## Como foi verificado
- `rustup target list --installed`: `wasm32-unknown-unknown`, `x86_64-linux-android`, `x86_64-pc-windows-msvc`.
- `cargo ndk --version` → `cargo-ndk 4.1.2`.
- Um crate vazio na pasta temporária da sessão (fora do projeto e do Iron): `cargo check --target wasm32-unknown-unknown` e, com o `ANDROID_NDK_HOME` na sessão, `cargo ndk -t x86_64 -P 26 check` terminam sem erro.
- Espaço livre no C: 38,3 GB antes, 38,1 GB depois.

## Decisões
- Instalar os alvos e o `cargo-ndk` agora, antes da autorização da Etapa 0 (decisão 1), porque não mexem no projeto nem no Iron.

## Pendências / próximos passos
- A linha de base da bateria do Iron no `db6f961` (resto da 0.4) depende da decisão 1.

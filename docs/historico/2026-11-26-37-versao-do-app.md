# 2026-11-26 · 37 · Etapa 9.3: a versão do app no exe, no instalador e no Sobre

- **Fluxo:** Extras e distribuição (etapa 9)
- **Tipo:** código | build
- **Itens:** TODO 9.3 (FC-906, DSK-20); IR-135 (nova), IR-23; rodada 8, lote C
- **Branch:** `lote/2026-11-26-r8-c` (saída da `iron` em `3b9428c`)
- **Commits:** (preencher)

## Contexto
A 9.3 pede a versão automática no exe e no instalador, a mesma nos dois e mostrada no "Sobre"; a assinatura Authenticode espera o certificado do responsável.

## O que o Aylis 0.12 já faz (conferido no código da `aylis-conversa`, só leitura)
- O `aylis-build` (o `build.rs` do app chama o `aylis_build::project()`) grava os dados de versão do `.exe` (`RT_VERSION`: o `ProductVersion` e o `FileVersion` em texto, os 4 números na parte fixa, o fabricante e o produto) a partir do `publish.version` do `.aylisproj` (`VersionInfo::of_project`), ou da última tag do git com o `publish.version_from_git_tag`.
- O `aylis-tool publish --installer` põe a mesma versão no instalador (NSIS: `VIProductVersion` e o `DisplayVersion` da desinstalação; Inno: `AppVersion`; o nome `Conversa-<versão>-setup.exe`), pelo `Project::version`.
- O app em Rust tem a do `Cargo.toml` do workspace (`version = "0.1.0"`, `CARGO_PKG_VERSION`). São dois lugares: a **IR-135** (doc 09) pede o `publish.version_from_cargo`.
- A assinatura já existe na 0.12 (`aylis-tools` `codesign.rs`: o `signtool` com o certificado da máquina, nas Opções da IDE, nunca no projeto; o `.exe` antes de entrar no instalador e o instalador depois). Falta só o certificado: ⛔ do responsável (doc 09, IR-23 atualizada).

## O que foi feito
- **`app/rust/src/telas/configuracoes/sobre.rs` (novo):** `VERSAO` (o `CARGO_PKG_VERSION`) e o "Versão {0}" do quadro novo do Sobre.
- **`app/forms/configuracoes/configuracoes.json`:** o quadro `pnlVersao` no alto da aba Sobre ("Conversa" e a versão, que o código põe), antes da tabela dos atalhos (que ganhou a margem de cima).
- **`app/locales/pt-BR.json`:** "Versão {0}".
- **`app/rust/tests/sobre.rs` (novo):** `a_versao_e_a_mesma_no_cargo_no_projeto_e_no_exe` (o `publish.version` do `.aylisproj` = o `Cargo.toml`; sem a versão da tag do git; o `ProductVersion` e o `FileVersion` dos dados de versão do `conversa.exe` = a mesma, lidos do executável que o teste recebe pelo `CARGO_BIN_EXE_conversa`) e `o_sobre_mostra_a_versao_e_todos_os_avisos_de_terceiros` (o "Versão 0.1.0" na tela).

## Como foi verificado
- `cargo test -p conversa --test sobre`: os 2 passam (o `ProductVersion` e o `FileVersion` do `conversa.exe` lidos como "0.1.0").
- **Provocações (2 de 2 pegas):** o `publish.version` do `.aylisproj` em "0.1.1" (o `a_versao_e_a_mesma…` falha: "o publish.version do Conversa.aylisproj (a do instalador) é a do Cargo.toml do workspace"); a contagem da lista zerada no `sobre::mostrar` (o teste da tela falha, registro `-38`). Cada arquivo restaurado da cópia, com a data atualizada e o *hash* conferido. A leitura dos dados de versão do `.exe` não foi provocada à parte (mudar a versão do workspace refaz o build inteiro): o teste só passa se achar o `ProductVersion` e o `FileVersion` no executável com o valor certo.
- A foto do Sobre: `target\fotos-r8-c\sobre-versao-e-avisos.png` (registro `-40`).
- A bateria do lote: registro `2026-11-26-40`.

## Decisões
- A versão continua escrita nos dois lugares (`Cargo.toml` e `.aylisproj`), presa pelo teste, até a IR-135: sem mexer no Aylis, a tag do git (`version_from_git_tag`) seria a única fonte automática, e o repositório não tem tag (a publicação pararia).

## Pendências / próximos passos
- ⛔ A assinatura Authenticode e o teste `Get-AuthenticodeSignature`: o certificado é do responsável (nas Opções da IDE do Aylis, fora do Git).
- IR-135, quando o Aylis tiver o `version_from_cargo`.

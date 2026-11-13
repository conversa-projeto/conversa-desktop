# 2026-11-13 · 01 · O app migrado do Iron para o Aylis

- **Fluxo:** Aylis (antes Iron; worktree `aylis-conversa`)
- **Tipo:** build | decisão
- **Itens:** ADR 0005; README ("Como compilar"); `CLAUDE.md` ("Aylis (antes Iron)"); doc 09 (nota)
- **Branch:** `iron`; no Aylis, `aylis-conversa` (criada do `main` em `3255a77`, sem commit)
- **Commits:** (preencher)

## Contexto
- Ao retomar a 2.14, o app não compilava: "no matching package named `iron` found". A junção `app/.iron/sdk` apontava para a `iron-conversa`, que tinha saído da máquina.
- Em 2026-11-12 o Iron passou a se chamar **Aylis** (`github.com/e-rust/aylis`, clone em `C:\Users\danie\Desktop\GIT\aylis`), com histórico novo (`main` em `3255a77`, 0.2.0-beta.5). As pastas `iron`, `iron-conversa` e `iron-tabernaculo` sumiram, e a IDE instalada foi para `AppData\Local\Programs\aylis`.
- O responsável autorizou a migração ("Sim, migre") e pediu para seguir depois dela com o trabalho de antes.

## O que foi feito
- **A worktree `aylis-conversa`** (`git -C ...\aylis worktree add ..\aylis-conversa -b aylis-conversa main`), sem nenhuma outra mudança na árvore do Aylis.
- **A junção e o projeto:**
  - `app/.iron` virou `app/.aylis`, fora do git, com a junção `app/.aylis/sdk` até a worktree;
  - `git mv app/Conversa.ironproj app/Conversa.aylisproj`, com `"aylis_project": 1` e `"sdk": ".aylis/sdk"`.
- **Os nomes** (script único, na ordem `IRON_`, `.ironproj`, `iron_project`, `iron_`, `_iron`, `iron` e `Iron`):
  - o código do app (`src`, `tests`, `examples`, `build.rs`) e dos crates, as ferramentas (`verificar.ps1`, `cobertura.ps1` e os protótipos), os `Cargo.toml`, o `.gitignore`, o `.gitattributes` e o `deny.toml`;
  - os 11 forms com a chave `"aylis": 1`, e o cabeçalho `# aylis-icons 1` do `app/assets/icons/fluent.txt`;
  - à mão, o que o script não pegava: os textos `\naylis = {` e `\naylis-media = {` e os nomes dos testes no `conversa-testes`; o `aylis_permitido` e o `dep == "aylis" || dep.starts_with("aylis-")` no `crates/regras-de-dependencia.rs`; o `.aylis` que o `certificado_sempre_validado` pula.
- **O `Cargo.toml` da raiz:** `exclude = ["app/.aylis", "ferramentas/prototipo-midia"]`, e os perfis dos crates do Aylis com os nomes novos (`aylis-core`, `aylis-controls*`, `aylis-skia`, `aylis-d2d`, `aylis-platform-winit`), os mesmos do repositório do Aylis.
- **O código gerado de novo** pelo `aylis-tool generate app/Conversa.aylisproj` (`GENERATOR_VERSION` 11):
  - o `app/rust/generated/` novo (com o `classes.json`) e o `app/code-sync.json`;
  - **os handlers mudaram de lugar:** o gerador põe o arquivo de cada form numa pasta igual à do `.json` (`src/forms/<tela>/<form>.rs`) e moveu os 10 arquivos, sem mudar o código (conferido arquivo a arquivo). Só o `principal.rs` ficou na raiz, como o `principal.json`;
  - **os módulos ganharam a pasta no nome** (`generated::componentes_componentes`, `generated::conversas_conversas`...). O único uso fora do gerado era o `tests/componentes.rs`;
  - o `include_bytes!` do ícone na vitrine (`src/forms/componentes/componentes.rs`) ganhou um `../`, porque o arquivo desceu uma pasta.
- **Os documentos:** ADR 0005; o README ("Como compilar", com a primeira vez num clone limpo); o `CLAUDE.md` (a seção "Aylis (antes Iron)", os comandos e as armadilhas); a nota no doc 09; e este fluxo no índice, com o nome novo.

## Como foi verificado
- `cargo test --workspace --no-run` compila tudo sem aviso. Antes, dois erros, os dois da mudança de pasta: o `include_bytes!` da vitrine e o `generated::componentes` do `tests/componentes.rs`. Nenhum veio da API do Aylis: entre o `db6f961` do Iron e o `3255a77`, o que o app usa mudou só de nome.
- `ferramentas/verificar.ps1` passa (168 s): fmt, *clippy* com aviso valendo como erro, produção sem `unwrap`/`expect`/`panic`, os testes do *workspace* (570 passam e 5 são ignorados, os que pedem o servidor de desenvolvimento) e o `cargo deny`. O `cargo deny` só avisa: licenças da lista que nenhuma dependência usa, e crates repetidos.
- As 29 provocações da 2.14 (`provocar214.js conferir`) ainda acham o trecho nos lugares novos.
- `cargo metadata --no-deps`: nenhum crate `aylis-*` entre os membros.
- `dir /AL app\.aylis`: a junção continua na `aylis-conversa` depois do `generate`.
- O `ferramentas/prototipo-midia` (fora do *workspace*, com a libwebrtc) não foi compilado. Só os caminhos dele foram trocados, e os quatro crates que ele usa existem na worktree.

## Decisões
- **Migrar à mão:** o `aylis-migrate` só converte entre versões do formato do Aylis, e ainda não tem nenhum salto.
- **`"sdk": ".aylis/sdk"` no projeto:** com uma pasta fixa, o gerador escreve o caminho e não mexe na junção. Era a armadilha do Iron, que trocava a junção pela instalação a cada "Gerar código".
- **O que não muda de nome:** a branch `iron`, os `IR-nn` do doc 09 e os documentos da auditoria de novembro. Eles registram o tempo do Iron.
- **O MCP do Iron:** as ferramentas `iron` e `iron-sessao` eram da instalação antiga. Os forms passam a ser editados no arquivo, com o projeto fechado na IDE, e o código é gerado pelo `aylis-tool`.
- **O cache incremental desligado na migração** (`CARGO_INCREMENTAL=0`): o disco chegou a 7,4 GB livres durante o build. O `target\debug\incremental` (1,4 GB) foi apagado, porque é só cache.

## Pendências / próximos passos
- Voltar ao teste da 2.14 (as provocações e o `verificar.ps1`) e seguir para a 2.15.
- Quando houver um MCP do Aylis ligado a esta conversa, conferir as regras do `CLAUDE.md` sobre editar o projeto aberto.

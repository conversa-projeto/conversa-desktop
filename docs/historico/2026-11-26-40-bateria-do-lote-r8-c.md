# 2026-11-26 · 40 · A bateria do lote C da rodada 8 e os textos de exemplo do telefone

- **Fluxo:** Extras e distribuição (etapa 9)
- **Tipo:** correção | documentação
- **Itens:** TODO 9.2, 9.3, 9.5 (os hashes); 8.19 (os textos de exemplo); rodada 8, lote C
- **Branch:** `lote/2026-11-26-r8-c` (saída da `iron` em `3b9428c`)
- **Commits:** `e0e1e13` (a mensagem saiu com um BOM no começo, do `Set-Content` do PowerShell 5.1)

## Contexto
O fim do lote C (registros `-37` a `-39`): a bateria inteira e os hashes nos itens do TODO. No caminho, o `textos_e_cores` falhava já na saída da `iron` (`3b9428c`): o `acessos.json` da junção da w18 (registro `2026-11-26-27`) tem três textos de exemplo dos campos do telefone (os `hint` "voip.empresa.com", "wss://voip.empresa.com:8089/ws" e "turns:voip.empresa.com:443") fora do catálogo.

## O que foi feito
- **`app/locales/pt-BR.json`:** os três textos de exemplo, com o valor igual à chave (são endereços de exemplo, não traduzem).
- **`TODO.md`** e o registro `-39`: o hash `62be48d` no lugar do marcador.

## Como foi verificado
- `cargo test --workspace --no-fail-fast` (com o `CARGO_TARGET_DIR` da worktree), no estado do `62be48d` mais este catálogo: **2013 passam, 0 falham, 74 ignorados** (as fotos e os manuais), em 236 binários de teste; nenhum precisou repetir.
- Antes: o `textos_e_cores` `todo_texto_da_interface_esta_no_catalogo` falhava com os três textos (a provocação é a própria falha de antes); depois, passa.
- `cargo clippy --workspace --all-targets -- -D warnings`, o *clippy* de produção (sem `unwrap`/`expect`/`panic`), `cargo fmt --check` e `cargo deny check`: limpos.
- `cargo run -p avisos-de-terceiros -- --conferir`: os avisos em dia.

## Fotos
- `C:\Users\daniel-araujo\GIT\conversa\conversa-desktop-r7-c\target\fotos-r8-c\sobre-versao-e-avisos.png` (o Sobre inteiro: a versão, os atalhos e o começo da lista dos avisos).

## Pendências / próximos passos
- As do `-37` a `-39`: o certificado (9.3), as patentes do H.264 (9.5), o NSIS na máquina e o teste numa conta sem administrador (9.2), as IR-132 a IR-135, a libwebrtc do lote A nos avisos.

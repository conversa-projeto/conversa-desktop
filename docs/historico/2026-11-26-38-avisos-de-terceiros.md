# 2026-11-26 · 38 · Etapa 9.5: os avisos de terceiros no Sobre e no instalador

- **Fluxo:** Extras e distribuição (etapa 9)
- **Tipo:** código | build
- **Itens:** TODO 9.5 (FC-907, DSK-32; doc 07 D19; ADR 0004 e registro `2026-11-09-10`); rodada 8, lote C
- **Branch:** `lote/2026-11-26-r8-c` (saída da `iron` em `3b9428c`)
- **Commits:** (preencher)

## Contexto
A 9.5 pede a lista das licenças dos crates e dos binários, gerada do `Cargo.lock`, no "Sobre" e no instalador, com o `LICENSE.md` inteiro do binário da libwebrtc (a condição da exceção do ADR 0004), os pacotes de ícones e um teste que confere que toda dependência do `cargo deny list` aparece. O mesmo commit leva a versão no Sobre (9.3, registro `2026-11-26-37`): as duas mexem nas mesmas linhas do form.

## A ferramenta: o `cargo deny list`, não o `cargo about`
- O `cargo about` não está na máquina (`cargo about` → "no such command"); instalá-lo seria baixar um crate e compilá-lo (pedido de licença ao responsável, fora desta rodada).
- O `cargo deny` 0.22.1 já está (é o `cargo deny check` de todo commit) e o `cargo deny list --format json --layout crate` dá, para cada crate do grafo, a licença que ele **conferiu** (pela declaração e pelo arquivo), com as mesmas plataformas do `deny.toml` (Windows, Linux, macOS) e as dependências de teste. É a lista que o `cargo deny check` aprova: uma fonte só para a regra e para os avisos.
- O que o `cargo about` faria a mais (o texto da licença de cada crate) sai do `cargo metadata` (a expressão SPDX declarada, o repositório e a pasta do pacote) e dos arquivos de licença do próprio pacote no cache do cargo (`LICENSE*`, `LICENCE*`, `COPYING*`, `NOTICE*`, `COPYRIGHT*`, a pasta `LICENSES/`), cada texto igual uma vez só. Nada é baixado: o `cargo metadata --offline --locked`.

## O que foi feito
- **`ferramentas/avisos-de-terceiros/` (novo membro do workspace; `Cargo.toml` da raiz):** o gerador (`cargo run -p avisos-de-terceiros`; `-- --conferir` só confere). Junta o `cargo deny list` (fora os crates do workspace), o `cargo metadata` e o `app/avisos/outros.json`, e grava:
  - `app/avisos/terceiros.tsv` (25 KB): o nome, a versão, a licença, a origem (`crates.io`, `Aylis`, sem caminho da máquina) e o tipo; embutido no app;
  - `app/avisos/AVISOS-DE-TERCEIROS.txt` (858 KB): a lista com o endereço de cada um e, no fim, os 288 textos de licença (`[T1]`…), que vai ao lado do executável no instalador (registro `2026-11-26-39`).
  - Hoje: 508 crates (os do Aylis pela worktree, com o `LICENSE` da raiz dela), 4 outros. 52 crates não trazem o arquivo da licença no pacote (só a declaração no `Cargo.toml`, quase todos `MIT OR Apache-2.0`): a linha diz a licença e aponta o texto padrão do SPDX (o `cargo about` poria o texto padrão; aqui não há de onde tirar a linha de direitos autorais que o MIT pede).
- **`app/avisos/outros.json` (novo):** o que não é crate: a libwebrtc (BSD-3-Clause, com o `LICENSE.md` inteiro do binário: o FFmpeg LGPL-2.1 e o OpenH264 BSD-2 entre os componentes), só quando o crate `webrtc-sys` está no grafo (`quando_houver_o_crate`), lendo o arquivo do `${LK_CUSTOM_WEBRTC:-.cache/livekit-webrtc/webrtc-a545de4/win-x64-release}/LICENSE.md` (o cache do lote A da rodada 8); as figurinhas Animated Noto Emoji (CC-BY-4.0, o `LICENSE-noto.txt`); os ícones Fluent (MIT) e Material Symbols (Apache-2.0) pelo cabeçalho `#|` do `fluent.txt` e do `material.txt` que o "Gerar código" grava; a fonte Inter (OFL-1.1, o `OFL.txt`). Os sons (`app/assets/sons/`) são do próprio Projeto Conversa (do web, MIT; registro `2026-11-15-21`) e não entram. O OpenStreetMap da 9.5 entra quando o app mostrar mapa (a 8.23 ainda não usa).
- **`.gitattributes`:** `/app/avisos/** text eol=lf` (o gerador grava LF e o `--conferir` compara).
- **A aba Sobre (`app/forms/configuracoes/configuracoes.json`):** o quadro "Avisos de terceiros" depois dos atalhos: o texto (o arquivo completo na pasta de instalação), a contagem e a `VirtualList` `lstAvisos` (360 px, 44 por linha, a barra `auto`): o nome com a versão, a origem (e o tipo, fora dos crates) e a licença à direita. Os nomes e as licenças vêm de dados (não do form), como o teste dos textos pede.
- **`app/rust/src/telas/configuracoes/sobre.rs` (novo):** a lista embutida (`include_str!` do TSV; lida uma vez, `OnceLock`), o `mostrar` (a contagem e o `set_item_count`) e o `preencher` da linha pelo `VirtualList::part`; o `lstAvisos_bind` no `forms/configuracoes/configuracoes.rs`; o `ligacao.rs` chama o `mostrar` quando a aba Sobre aparece.
- **`app/locales/pt-BR.json`:** "Avisos de terceiros", o texto do quadro, "{0} componentes" e a descrição nova da aba ("A versão do app, os atalhos de teclado e os avisos de terceiros", também no `tests/configuracoes.rs`).
- **Testes:** `app/rust/tests/avisos_de_terceiros.rs` (2): toda dependência do `cargo deny list` (fora o workspace) está na lista do Sobre com a mesma versão e cada licença achada, nenhuma sobra, e cada uma tem a linha no `AVISOS-DE-TERCEIROS.txt`; a libwebrtc no Sobre só com o `webrtc-sys` no grafo e, com ele, o `LICENSE.md` do binário (o texto do arquivo, não a nota) com o FFmpeg e o OpenH264. `app/rust/tests/sobre.rs` `o_sobre_mostra_a_versao_e_todos_os_avisos_de_terceiros` (a tela: uma linha por aviso, a primeira preenchida) e 2 de unidade no `sobre.rs`.

## Como foi verificado
- `cargo run -p avisos-de-terceiros` (508 crates, 4 outros, 288 textos) e `-- --conferir` (sai com 0 com os arquivos gerados).
- `cargo test -p conversa --test avisos_de_terceiros --test sobre --test configuracoes --test textos_e_cores` e os 2 de unidade do `sobre.rs`: passam.
- **Provocações (7 de 7 pegas, além das 2 do registro `-37`; a contagem zerada conta nas duas):** no `terceiros.tsv`, um crate tirado ("fora do Sobre: ab_glyph 0.2.32"), um a mais ("no Sobre sem estar no grafo"), a licença trocada ("a licença Apache-2.0 não está em MIT") e uma libwebrtc sem o `webrtc-sys` ("a libwebrtc no Sobre só com o webrtc-sys no grafo"); no `AVISOS-DE-TERCEIROS.txt`, a linha de um crate trocada ("fora do AVISOS-DE-TERCEIROS.txt"); no `sobre.rs`, a contagem da lista zerada ("uma linha por aviso") e a licença na peça errada da linha (o teste da tela). Cada arquivo restaurado da cópia, com a data atualizada e o *hash* conferido.
- A foto: `target\fotos-r8-c\sobre-versao-e-avisos.png` (`cargo test -p conversa --test sobre fotos -- --ignored`, com o `CONVERSA_FOTOS`): a versão, a tabela dos atalhos e a lista ("512 componentes", os recursos primeiro, a licença à direita, a barra da lista).
- `cargo clippy` (as duas), `cargo fmt --check` e `cargo deny check`: limpos. A bateria: registro `2026-11-26-40`.

## Decisões
- O `cargo deny list`, e não o `cargo about` (acima). O teste roda o `cargo deny list` (precisa do `cargo-deny`, como o `verificar.ps1`): toda mudança no `Cargo.lock` que traga ou tire um crate falha o teste até o `cargo run -p avisos-de-terceiros` (a mensagem diz isso).
- A lista do Sobre leva todas as plataformas do `deny.toml` (os crates só do Linux e do macOS também): é a mesma lista que o `cargo deny check` aprova, e uma por plataforma não muda a regra.
- O TSV e não JSON: o app não depende do `serde_json` (só os testes).

## Pendências / próximos passos
- **A libwebrtc (lote A da rodada 8):** quando o `conversa-webrtc` passar a depender do `webrtc-sys`, o teste falha até rodar o gerador com o binário no cache (ou com o `LK_CUSTOM_WEBRTC`); conferir na junção se o cache ficou em `.cache/livekit-webrtc/webrtc-a545de4/win-x64-release/LICENSE.md` e ajustar o `outros.json` se não. Os crates da LiveKit (Apache-2.0) entram sozinhos, pelo `Cargo.lock`.
- **As patentes do H.264** (o item da 9.5 que fica com o responsável): ver o TODO.
- 👤 olhar a foto do Sobre (o caminho no registro `2026-11-26-40`).

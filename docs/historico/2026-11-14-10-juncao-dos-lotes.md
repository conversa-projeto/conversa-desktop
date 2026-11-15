# 2026-11-14 · 10 · A junção dos lotes da rodada de 2026-11-14

- **Fluxo:** Repositório e build; cita os fluxos "Mensagens (etapa 3)", "Anexos e mídia (etapa 4)" e "Aylis (antes Iron)" (o doc 09, sem mudança no Aylis)
- **Tipo:** build | correção
- **Itens:** `TODO.md` 3.22, 3.23, 4.2, 4.3, 4.4, 4.5, 4.6 e 4.12 (só juntados: as marcas `✔` continuam com os commits dos lotes); IR-48 e IR-50 (doc 09)
- **Branch:** `iron` (as branches `lote/2026-11-14-a`, `-b` e `-c`, saídas do `285b183`)
- **Commits:** `d230509` (merge do lote C), `c8c225f` (merge do lote A), `c039610` (merge do lote B), `7048292` (as correções da junção)

## Contexto
Na rodada de 2026-11-14, três agentes programaram ao mesmo tempo, cada um na sua worktree e na sua branch, todas saídas da `iron` em `285b183`:
- **lote C** (`lote/2026-11-14-c`, 4 commits): 4.5 e 4.6, o download, o cache e os dados locais (registros `2026-11-14-08` e `-09`), só nos crates;
- **lote A** (`lote/2026-11-14-a`, 6 commits): 3.22, 4.12 e 3.23, a pasta aberta e as marcas nas bolhas, os recursos do servidor e as sugestões de pasta pela IA (registros `-02`, `-03` e `-04`);
- **lote B** (`lote/2026-11-14-b`, 6 commits): 4.4, 4.2 e 4.3, o tipo de conteúdo, o envio pela fila com a barra na bolha e o "Anexar" no campo (registros `-05`, `-06` e `-07`).

Um quarto agente juntou as três na `iron`, nesta ordem, cada uma com `git merge --no-ff` (sem rebase, squash nem cherry-pick: os hashes das marcas `✔` do `TODO.md` continuam valendo), refez os gerados, rodou a verificação completa e fez o push.

## O que foi feito
- **Os três merges** (a escolha de lado de cada choque está na mensagem de cada um):
  - `d230509` lote C: sem choque;
  - `c8c225f` lote A: o `docs/historico/indice.md` (a 4.12 depois da 4.5 e da 4.6); o `ConfigDoNucleo`, o `Interno` e os métodos do `Nucleo` (os recursos do A ao lado do cache e dos downloads do C), os exports do `conversa-dados` e as seções do `api.rs` juntaram sozinhos;
  - `c039610` lote B: o `indice.md` (a seção da etapa 4 na ordem do `TODO.md`: 4.2, 4.3, 4.4, 4.5, 4.6, 4.12); o `app/locales/pt-BR.json` (a união, 323 chaves, na ordem do `sort()` do JS: o "Analisando…" antes do "Anexar", o "Se o Conversa fechar agora…" antes do "Selecionar"); o `conversa-dados/src/lib.rs` (os downloads do C e os exports novos do envio do B); o `telas/chat/ligacao.rs` (o `abrir` do chat liga as marcas das pastas, 3.22, e depois o progresso dos envios, 4.2); o doc 09 (a IR-48 e a IR-50 depois da IR-47, na tabela e no detalhe). O `chat.json`, o `forms/chat/chat.rs`, o `telas/chat/mod.rs`, o tema, o `nucleo.rs`, o `api.rs`, o `Cargo.toml`, o `Cargo.lock` e o servidor falso do `conversa-testes` juntaram sozinhos. Os gerados em choque ficaram com o lado da `iron` no merge e foram refeitos neste commit.
- **Os gerados refeitos** pelo `aylis-tool generate app/Conversa.aylisproj` e o `cargo fmt -p conversa`: o `app/code-sync.json` e, em `app/rust/generated/components/`, o `classes.json`, o `forms.json`, o `recorded` e o `sources` (o `chat_chat` com o `OpenDialog`, o `ProgressBar` e o `Image` do lote B ao lado do `FlowLayout` do lote A; os handlers do `dlgAnexos`, do `lstAnexosDoCampo` e do `btnAnexar`; o `material:draft` citado). Os `.rs` gerados, que o git juntou sozinho, saíram iguais do gerador. O `fluent.txt` e o `material.txt` só trocaram o fim de linha e foram restaurados: o conteúdo é o da junção (o `sparkle` do A no `fluent.txt`; no `material.txt`, os do campo e os da faixa de anexos, todos usados pelos forms ou pelo `icone_do_anexo`).
- **Doc 09:** a IR-50 entrou também na lista da etapa 9 (§4), depois da IR-48; a IR-49 e a IR-51 a IR-53 ficaram sem uso, sem renumerar.
- **A foto da junção** (`app/rust/tests/envio_de_anexos.rs`): nenhum lote via a bolinha da pasta (3.22, A) e a barra do envio (4.2, B) no mesmo chat. O servidor falso do B ganhou o `com_pastas` (o `GET /pastas` da direta com a "Trabalho", vermelha, e a "Receitas", compartilhada pelo Bruno, e a mensagem do Bruno nas duas; desligado nos outros testes), e o teste ignorado `foto_das_pastas_com_o_envio` confere as duas bolinhas ao lado da bolha do Bruno antes e depois de a barra chegar aos 50% e grava `target/fotos/pastas-e-envio.png`.

## Como foi verificado
- `ferramentas/verificar.ps1` na `iron` juntada (o `find … -exec touch` antes de cada comando cargo: o target comum dá o mesmo hash aos crates das worktrees), verde na primeira rodada, sem nenhuma correção de código:
  - formatação, o *clippy* com `-D warnings` e o de produção (sem `unwrap`/`expect`/`panic`): ok;
  - `cargo test --workspace`: **894 passaram, 0 falharam, 20 ignorados**, em 125 binários (antes da rodada: 785 e 14; os 6 ignorados novos são as fotos dos lotes A e B). Nenhum teste falhou, nem os que os lotes viram estourar o prazo com a máquina ocupada (`mensagens_do_chat.rs`, `menu_oculto.rs`, `conversas.rs`);
  - `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.
- De novo com a foto da junção: o mesmo, com **894, 0 e 21** (a foto nova é ignorada).
- As fotos dos três lotes refeitas na `iron` juntada (`cargo test -p conversa --test pasta_aberta --test sugestoes_de_pastas --test pastas_no_chat --test envio_de_anexos --test criar_grupo --test dados_do_grupo fot -- --ignored`) e olhadas: `pastas-marcas.png` (as bolinhas, com o "Anexar" no campo), `pasta-aberta.png`, `pasta-aberta-selecao.png`, `pastas.png`, `pastas-menu.png`, `sugestoes-analisando.png`, `sugestoes.png`, `envio-na-bolha.png` (a barra, com as bolinhas do form escondidas), `envio-fechar.png`, `anexos-no-campo.png`, `grupo-imagem.png`, `criar-grupo-imagem.png` e a nova `pastas-e-envio.png`. Nada cortado nem fora do lugar pela junção.

## Decisões
- Os gerados não foram juntados à mão: o merge ficou com um lado, e o gerador refez tudo depois do último merge.
- As ligações entre o B e o C que não eram precisas para compilar ficaram para depois (abaixo).

## Pendências / próximos passos
- **O `existe: true` do `PUT /anexo`** (4.2, lote B) traz a URL de leitura: mandá-la ao `DownloadsRepositorio::guardar_url` (4.5, lote C), para a bolha recém-enviada não pedir outra.
- **A `FotoPosta` do painel do grupo** (a imagem da 2.23, lote B) passar pelos downloads e pelo cache da 4.5.
- **Duas cópias do limite de 1 GiB:** o `LIMITE_DO_ANEXO` do `conversa-dados::anexos` (B) e o `TAMANHO_MAXIMO_DO_ANEXO` do `conversa-modelo::caminho_de_anexo` (C). Ficar com um só.
- **A otimista com `local:` + caminho** (`PREFIXO_LOCAL`, 4.2): o `DownloadsRepositorio` já recusa o que não é `^[0-9a-f]{64}$` antes de tudo, então ela não vira pedido nem caminho; as bolhas de anexo (4.7 em diante) mostram o arquivo local dela sem passar pelo download.

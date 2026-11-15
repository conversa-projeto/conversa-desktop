# 2026-11-15 · 10 · As ligações dos anexos que a junção deixou (a URL de leitura e o limite)

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.2 (duas linhas novas); FC-400, FC-403; ANX-02, ANX-14; as pendências do registro `2026-11-14-10` (a junção dos lotes da rodada 1)
- **Branch:** `lote/2026-11-15-c`
- **Commits:** `2a57a98` (as ligações); as marcas no `TODO.md` no commit seguinte

## Contexto
A junção da rodada 1 (registro `2026-11-14-10`) juntou o envio (4.2, lote B) e os downloads (4.5, lote C) sem ligar os dois, e deixou duas pendências para este lote:
- o `PUT /anexo` do que já existe (`existe: true`) devolve na `upload_url` a URL de **leitura** (o `GET` assinado, 600 s; doc 01 §8.2, pegadinha 38), que o envio jogava fora: a bolha recém-enviada pedia outra ao `GET /anexo`;
- duas cópias do limite de 1 GiB: o `LIMITE_DO_ANEXO` do `conversa-dados::anexos` (B) e o `TAMANHO_MAXIMO_DO_ANEXO` do `conversa-modelo::caminho_de_anexo` (C).

O Kotlin (`AnexosRepositorio.kt`) guarda a URL do que existe com o `guardarUrl`, depois do confirmar (o arquivo está no armazenamento). O web não tem o cache de URLs.

## O que foi feito
- **`TODO.md` 4.2:** as duas linhas novas, antes da linha do **Teste**.
- **`crates/conversa-dados/src/anexos.rs`:**
  - o `AnexosRepositorio::new(api, downloads)` recebe o `DownloadsRepositorio` do núcleo;
  - o `pedir_a_url` toma a geração das URLs antes do `PUT /anexo` e, quando o que existe termina **pronto** (o `upload_status` 1, ou o confirmar que acha o objeto), entrega a `upload_url` ao `DownloadsRepositorio` com essa geração;
  - o pendente que recomeça pela URL de envio desta sessão não guarda a de leitura;
  - o passo 2 do comentário do módulo conta a URL de leitura;
  - sai o `LIMITE_DO_ANEXO`: o envio usa o `TAMANHO_MAXIMO_DO_ANEXO` do `conversa-modelo`.
- **`crates/conversa-dados/src/downloads.rs`:** o `guardar_url` passa pelo `guardar_url_pedida_em(identificador, url, geracao)` (do *crate*), e o `geracao_das_urls` fica visível no *crate*.
- **`crates/conversa-dados/src/nucleo.rs`:** o `DownloadsRepositorio` é montado antes do `AnexosRepositorio`, que o recebe.
- **`crates/conversa-dados/src/lib.rs`:** sai o `LIMITE_DO_ANEXO` da lista do `pub use`.
- **`crates/conversa-modelo/src/caminho_de_anexo.rs`:**
  - o comentário do `TAMANHO_MAXIMO_DO_ANEXO` diz quem o usa (o envio, a faixa do campo e o download) e o 400 do servidor;
  - um teste de unidade prende o valor ao do servidor (`TAMANHO_MAXIMO` do `src/anexos.ts`: 1 GiB, não 1 GB).
- **`app/rust/src/telas/chat/mod.rs`:** a faixa do campo (4.3) e os testes dela usam o `TAMANHO_MAXIMO_DO_ANEXO`.

## Como foi verificado
- **`crates/conversa-dados/tests/anexos.rs`** (com o `AnexosFalsos`, que dá a URL de leitura ao que já existe):
  - *o que já estava pronto deixa a URL de leitura para a bolha* (novo):
    - o novo que sobe não deixa URL: a do `PUT /anexo` é a de envio, e o `url` dos downloads vai ao `GET /anexo`;
    - o mesmo conteúdo de novo, pronto no servidor: o `url` devolve a de leitura do `existe`, sem outro `GET /anexo`;
  - *a URL de leitura que chega depois do fim da sessão não fica* (novo): o `limpar` dos downloads entre o `PUT /anexo` e o `GET /anexo/existe` (pelo despachante do servidor falso), e o `url` não a acha;
  - *o pendente que já tem o objeto é confirmado* (mais uma parte): confirmado, a de leitura fica;
  - *a rede que cai no meio recomeça pela URL desta sessão* (mais uma parte): o que recomeçou a subida não guarda a de leitura;
  - *o grande demais nem é lido* (mais uma parte): 1 GiB exato passa do limite e vai ler o arquivo.
- **`conversa-modelo`:** o `o_maior_anexo_e_o_do_servidor`.
- **Os testes completos:** `cargo test -p conversa -p conversa-dados -p conversa-modelo` deu 610 passados, 0 falhas e 19 ignorados; o teste novo do `conversa-modelo` rodou à parte (entrou depois).
- **A checagem:**
  - `cargo fmt --check` passou;
  - `cargo clippy -p conversa -p conversa-dados -p conversa-modelo --all-targets -- -D warnings` e o de produção (`--lib --bins`, sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented`) saíram limpos.
  - `cargo check --workspace --all-targets` passou: nenhum outro crate usava o `LIMITE_DO_ANEXO`.
- **Provocações: 9 de 9 pegas.** Cada troca foi feita e o teste rodado, e o arquivo voltou depois (o texto conferido):
  - o pronto que não guarda a URL de leitura; o que recomeça a subida que também a guarda; a geração de depois do pedido (o `guardar_url` de agora); os downloads que guardam a URL de qualquer geração; a URL de envio do novo tomada pela de leitura (`tests/anexos.rs`);
  - o envio que recusa o de 1 GiB exato; o envio sem o limite antes de ler (`tests/anexos.rs`);
  - o limite em 1 GB, e não 1 GiB (o teste de unidade do `conversa-modelo`);
  - a faixa do campo que deixa de fora o de 1 GiB exato (os testes de unidade do chat, no app).

## Decisões
- **Só o pronto guarda a URL de leitura** (como o Kotlin, depois do confirmar): o pendente que recomeça a subida tem a de leitura vencendo enquanto sobe (os 600 s contam do `PUT /anexo`), e o `guardar_url` a daria por boa por 600 s a partir de agora.
- **A geração de antes do `PUT /anexo`:** o fim da sessão não espera o envio no meio; a URL que chega depois dele não fica para a próxima conta, a mesma regra do `url` dos downloads.
- **O limite fica no `conversa-modelo`**, como o pedido da rodada: é o crate de baixo, que o envio, o download e o app já usam; o nome que fica é o de lá.

## Pendências / próximos passos
- **Para quem junta as branches:**
  - o `conversa_dados::LIMITE_DO_ANEXO` não existe mais: o código dos outros lotes que o usar troca para o `conversa_modelo::caminho_de_anexo::TAMANHO_MAXIMO_DO_ANEXO` (o mesmo valor);
  - o `AnexosRepositorio::new` pede agora o `DownloadsRepositorio` (só o `Nucleo::montar` o chama);
  - o `Nucleo::montar` monta o `DownloadsRepositorio` antes do `AnexosRepositorio`.
- A `FotoPosta` do painel do grupo (2.23) pelos downloads e pelo cache da 4.5, a outra pendência do registro `2026-11-14-10`, não era deste lote.

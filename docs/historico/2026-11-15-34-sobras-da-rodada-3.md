# 2026-11-15 · 34 · Etapa 4: as sobras da junção da rodada 3 (o "Abrir" do PDF, as pastas da gravação e da câmera no cache, a S57 na tabela)

- **Fluxo:** Anexos e mídia (etapa 4); cita "Sincronização com servidor e web" (a S57 na tabela do doc 08)
- **Tipo:** código + documentação
- **Itens:** `TODO.md` 4.6, 4.18 e 5.2 (uma linha nova em cada); FC-956, FC-411, FC-613; DSK-31; S57
- **Branch:** `lote/2026-11-15-r4-c` (saída da `iron` em `c609854`)
- **Commits:** `d8d371c` (o código, os testes, o doc 08 e este registro); o seguinte marca o `TODO.md` e preenche este campo

## Contexto
A junção da rodada 3 (registro `2026-11-15-23`, "Pendências") deixou três sobras para esta rodada:
1. o "Abrir no programa do sistema" do visualizador de PDF chama o `AppLink::open_url` com o caminho da cópia, e os outros (o vídeo, os do Office e o "Abrir" da linha) usam o `open_app`. A cópia com a marca da internet é a mesma: igualar;
2. as gravações de voz (4.9) e as fotos da câmera (4.24) já enviadas ficam em `cache\gravacoes` e `cache\camera`, ao lado do cache dos anexos, e não saem no "Limpar cache" nem com o tempo, como o `cache\anexos\colados` da 4.15 sai;
3. a S57 está no doc 08, mas fora da tabela de prioridades (§5).

## O que foi feito
- **O "Abrir" do PDF** (`app/rust/src/telas/visualizador_pdf/ligacao.rs`, `abrir_no_sistema`): a cópia com o nome e a marca vai ao programa do sistema pelo `AppLink::open_app`, como nos outros. No Windows os dois chegam ao `ShellExecuteW`; o `open_app` é o "abra este arquivo", e o `open_url`, o "abra este endereço".
- **As gravações e as fotos da câmera no cache** (`crates/conversa-dados/src/cache_de_anexos.rs`):
  - as pastas passam para dentro do cache dos anexos, como a das coladas: o `CacheDeAnexos::pasta_das_gravacoes` (`<cache>\gravacoes`) e o `pasta_da_camera` (`<cache>\camera`), e as funções `caminho_padrao_das_gravacoes` e `caminho_padrao_da_camera` (`%LOCALAPPDATA%\Conversa\cache\anexos\gravacoes` e `…\camera`), exportadas no `lib.rs`;
  - o `limpar` (o "Limpar cache" e o fim da sessão) apaga as duas, junto com os abertos e as coladas (o `apagar_tudo`);
  - na abertura, o `apagar_o_que_vai_velho` (antes `apagar_os_colados_velhos`) passa pelas três pastas e tira o que tem mais de uma semana (`VIDA_DO_COLADO`): a colada e a foto pelo arquivo, a gravação pela pasta inteira dela (os trechos, a prévia e o arquivo que foi). A idade da gravação é a do arquivo mais novo dentro dela ou a da pasta, a que for mais nova (o `ultima_mudanca`): a prévia regravada por cima não muda a data da pasta;
  - a cota continua só com os anexos: as três pastas ficam fora dela (a mensagem da fila sem rede espera o arquivo).
- **O microfone e a câmera** (`app/rust/src/telas/chat/gravacao.rs`, `ConfigDaGravacao::sem_microfone`; `app/rust/src/telas/camera/mod.rs`, `ConfigDaCamera::sem_camera`): a pasta padrão é a do cache (`caminho_padrao_das_gravacoes` e `caminho_padrao_da_camera`), com a pasta temporária do sistema quando não há `%LOCALAPPDATA%`, como antes. O `do_sistema` do `main` usa a mesma.
- **A S57 na tabela** (`docs/auditoria-2026-11/08-pendencias-servidor.md`): a ordem 6 da §5 passa a ter a S57, com a S55 e a S56 (a higiene e a evolução); a linha no histórico do doc.

## Como foi verificado
- **`crates/conversa-dados/src/cache_de_anexos.rs`, 2 testes de unidade novos:**
  - `as_gravacoes_e_as_fotos_da_camera_ficam_no_cache_fora_da_cota_e_saem_no_limpar`: as duas pastas dentro do cache e as padrões dentro do cache padrão; uma gravação (o trecho e a prévia) e uma foto (o quadro e a foto) não contam no `ocupado`; o `limpar` leva tudo;
  - `a_gravacao_e_a_foto_esquecidas_saem_na_abertura_e_as_da_semana_ficam`: a gravação de mais de uma semana sai inteira, a da semana fica, e a mais velha com a prévia regravada ontem fica inteira; o quadro e a foto velhos saem, a foto da semana fica (a data da pasta posta com o `FILE_FLAG_BACKUP_SEMANTICS`).
- **O app, 2 testes de unidade com mais uma conferência:** `sem_o_main_o_app_nao_tem_microfone` e `sem_o_main_o_app_nao_tem_camera`: a pasta padrão é filha do cache padrão dos anexos.
- **`app/rust/tests/visualizador_pdf.rs`:** o programa do sistema falso guarda o que chegou pelo `open_app` (os arquivos) e o que chegou pelo `open_url` (os endereços, que respondem com erro). O "Abrir" entrega a cópia ao `open_app` e nada ao `open_url`; com o programa que recusa, aparece o aviso "Não foi possível abrir o PDF. Tente baixar o arquivo." e o botão dele o fecha, sem outro pedido ao programa. Nenhum programa abre.
- **Comandos** (o `CARGO_TARGET_DIR` comum, com os `.rs` tocados antes de cada chamada):
  - `cargo fmt -p conversa-dados -p conversa` e `cargo fmt --check`: limpos;
  - `cargo clippy -p conversa-dados -p conversa --all-targets -- -D warnings` e o *clippy* de produção (`--lib --bins` com o `unwrap_used`, o `expect_used`, o `panic`, o `todo` e o `unimplemented`): limpos;
  - `cargo test -p conversa-dados -p conversa`: **653 passaram, 0 falharam**, 33 ignorados (as fotos e os de servidor de verdade).
- **Provocações: 11 de 11 pegas** (o `provocar-lote.ps1`):
  - `cache_de_anexos.rs` (8, pegas nos testes de unidade): a pasta das gravações fora da lista do que vai (2 testes); a da câmera fora (2); o `limpar` só com os abertos e as coladas, como antes; a idade da gravação pelo arquivo mais velho (`min` no lugar do `max`); a pasta da gravação apagada como arquivo (`if false`); a `pasta_das_gravacoes` na das coladas; o `caminho_padrao_das_gravacoes` na da câmera; o velho e o novo trocados (`>` no lugar do `<`, 2 testes);
  - `gravacao.rs` e `camera/mod.rs` (2, pegas nos testes de unidade do app): a pasta padrão de volta a `cache\gravacoes` e `cache\camera`, fora do cache dos anexos;
  - `visualizador_pdf/ligacao.rs` (1, pega no `visualizador_pdf`): o `open_url` de volta.

## Decisões
- **Como as coladas:** o pedido era fazer igual ao `colados`, e o `colados` não olha a fila. O "Limpar cache" e o fim da sessão levam tudo; a mensagem que ainda está na fila sem rede fica sem o arquivo e falha, como a da captura colada (registro `2026-11-15-20`: colar ou gravar sem rede e limpar o cache antes de a rede voltar). Com o tempo, a semana é bem mais que a espera da fila.
- **Dentro do cache, não ao lado:** a pasta do cache é a que o `limpar` conhece; pôr as duas dentro dela, como a das coladas, evita outra lista de pastas no núcleo.
- **As pastas antigas** (`%LOCALAPPDATA%\Conversa\cache\gravacoes` e `…\cache\camera`) ficam onde estão: o app ainda não foi publicado, e só as máquinas de desenvolvimento as têm. Nesta máquina elas não foram apagadas.

## Pendências / próximos passos
- Nenhuma nova.

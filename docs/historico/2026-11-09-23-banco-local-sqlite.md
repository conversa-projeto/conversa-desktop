# 2026-11-09 · 23 · Etapa 1.11: banco local SQLite

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.11; FC-110; doc 07 D12
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
O `conversa-banco` estava vazio, só com o teste das regras de dependência. As referências, do Kotlin (`core/database`):
- `ConversaBanco.kt`, `Entidades.kt` e `Daos.kt`;
- o esquema exportado do Room na versão 13 (`schemas/…/13.json`);
- os testes `BancoTest.kt` e `MigracoesTest.kt`.

## O que foi feito
- **Dependência:** `rusqlite` 0.41 com `bundled` e `array`, no `Cargo.toml` da raiz.
  - O `bundled` compila o SQLite junto, sem depender do `sqlite3` do sistema.
  - O `array` dá o `rarray(?)`, que passa uma lista de ids como um parâmetro só.
  - O `rusqlite` 0.41 pede o Rust 1.89, acima do `rust-version` 1.88 do *workspace*. O `muda` e o `tray-icon` do Iron já pediam o 1.90, e o *toolchain* fixo é o 1.99.
  - O `cargo deny` passou (licenças MIT).
- **`crates/conversa-banco/src/lib.rs`:**
  - `Banco::abrir(caminho)` cria a pasta;
  - `Banco::abrir_padrao()` usa o `caminho_padrao()`, que é `%LOCALAPPDATA%\Conversa\conversa.db` (fora do Windows, a pasta de dados do XDG);
  - `Banco::em_memoria()` é para os testes;
  - os *pragmas*: WAL, `foreign_keys = ON` (o Room também liga) e `synchronous = FULL`;
  - `versao()`, `ao_mudar(aviso)` e `apagar_tudo()`;
  - `ErroBanco`: `Sqlite`, `VersaoMaisNova`, `SemPasta` e `Pasta`;
  - `Tabela`, para o aviso.
  - **Como funciona:** uma conexão atrás de um `Mutex`. Cada escrita é uma transação `IMMEDIATE`, e o aviso sai depois do *commit*, fora do `Mutex`.
- **`esquema.rs`:**
  - `MIGRACOES` e `VERSAO`; a `V1` é o esquema do Room na versão 13, com os mesmos nomes de tabela, coluna e índice;
  - `migrar`: em cada passo, lê o `user_version` dentro da transação, aplica a migração e grava a versão nova;
  - `APAGAR_TUDO`.
- **`entidades.rs`:** as 11 entidades do Kotlin, mais `MensagemCompleta` e `PastasDaMensagem`.
  - Os campos em `snake_case`; as datas em `OffsetDateTime` UTC.
  - As URLs de avatar são `UrlAssinada`, cujo `Debug` não mostra a assinatura.
  - As pastas e a intensidade do áudio são listas de números.
- **`colunas.rs`:** os formatos das colunas, iguais aos do Room:
  - `Ms`: milissegundos desde 1970, o que passa do milissegundo fica de fora, como no `toEpochMilli`;
  - as listas como texto separado por vírgula;
  - as URLs como texto;
  - `ids()`, para o `rarray`.
- **As consultas dos 9 DAOs em `impl Banco`:** `conversas.rs`, `mensagens.rs`, `contatos.rs`, `atividades.rs`, `chamadas.rs`, `envios.rs` e `estado.rs` (estado da sincronização, resumo e rascunho).
  - Os nomes seguem o Kotlin: `substituir_conversas`, `aplicar_fixadas`, `marcar_arquivada`, `salvar_completas`, `atualizar_status_da_minha`, `atualizar_transcricao`, `nao_lidas_de_outros`, `inserir_envio`…
  - `CURSOR_MENSAGENS` = `"mensagens_novas_ate"`, a chave do Kotlin.
- **Testes:**
  - `tests/banco.rs` (21): os três casos do `BancoTest.kt`, cada entidade com todos os campos, e as regras dos DAOs: arquivar desfixa, as não lidas não ficam negativas, o status agregado só vale para as minhas, a transcrição só nos áudios, as respostas de postagem fora do fluxo, a notificação…
    - Também a ordem dos filhos, a fila sem repetir, o aviso, o banco entre *threads*, o arquivo reaberto e o `apagar_tudo` sem texto no arquivo.
  - Unitários (10): o esquema contra o `13.json`, as chaves estrangeiras, o `APAGAR_TUDO` com todas as tabelas, a migração (versão 2 de mentira, erro no meio, versão mais nova, reabrir) e os formatos das colunas.

## Diferenças em relação ao Room do Kotlin
1. **A versão começa em 1.** As 12 migrações do Room são o caminho do Android até a versão 13, e o desktop já nasce nela.
2. **Sem a `room_master_table`.** O Room confere o esquema pelo *hash* (`e32136f1…`) ao abrir. Aqui, quem confere é o teste `o_esquema_e_o_do_room_na_versao_13`, com as colunas escritas do `13.json` e não do código.
3. **Banco de versão mais nova não abre** (`VersaoMaisNova`) e o arquivo não é mexido. Quem abriu decide; como é um cache, dá para apagar e recomeçar.
4. **O `@Upsert` da mensagem é um `ON CONFLICT (id) DO UPDATE`.**
   - Com as chaves estrangeiras ligadas, um `REPLACE` apagaria a linha e levaria junto os conteúdos e as reações.
   - Nas tabelas sem filhos, o `INSERT OR REPLACE` dá a mesma linha final.
5. **Os conteúdos e as reações voltam pela `ordem`.** O `@Relation` do Room não garante ordem.
   - Na lista, um empate é decidido pelo id: na conversa, no contato e no histórico de chamadas.
6. **Nos campos, tipos próprios; nas colunas, o mesmo texto do Kotlin.** As pastas e a intensidade são `Vec` nos campos, e a URL é `UrlAssinada`.
7. **No lugar do `Flow`, o `ao_mudar`.** O banco não conhece o `tokio` nem a tela. A camada de dados (1.15) liga o aviso a um `watch` e relê.
8. **O `apagar_tudo` faz também o `VACUUM` e o *checkpoint* do WAL.** O `clearAllTables` não garante que o texto apagado saia do arquivo.
9. **`synchronous = FULL`.** O Android usa o `NORMAL` no WAL, e o FULL é a escolha daqui para a mensagem otimista e a fila não se perderem com o computador desligando.

## Como foi verificado
- `ferramentas\verificar.ps1`: "Tudo certo", com formatação, *clippy* `-D warnings`, 244 testes (eram 214) e `cargo deny`.
- **Provocações** (cada uma desfeita depois):
  - `foreign_keys = false`: o teste das mensagens falha na conferência do `ON DELETE CASCADE`;
  - o padrão da coluna `chamada` trocado para 1: `o_esquema_e_o_do_room_na_versao_13` falha;
  - o filtro `remetenteId` tirado do status: o teste do status agregado falha.
- O teste `o_arquivo_reaberto_continua_com_os_dados` usa um arquivo de verdade, numa pasta temporária: a pasta é criada, a versão continua 1 ao reabrir, e depois do `apagar_tudo` nem o arquivo nem o WAL têm o texto da mensagem.

## Decisões
- **Os nomes das colunas são os do Room (`camelCase`).** Assim o esquema se compara coluna a coluna, e as consultas do Kotlin servem quase como estão.
- **As chamadas são síncronas, com uma conexão só.** É um cliente de desktop com poucas escritas, e o `spawn_blocking` do `tokio` basta. Se a leitura esperar demais pela escrita, uma segunda conexão só de leitura entra depois (o WAL já permite).
- **As entidades ficam no banco e o mapeamento para o domínio fica no `conversa-dados`**, como os repositórios do Kotlin.

## Pendências / próximos passos
- **O teste de migração a partir da versão anterior:** ⛔ até existir a versão 2 do esquema (TODO 1.11).
- **A 1.12:** a sessão segura com DPAPI e as preferências.

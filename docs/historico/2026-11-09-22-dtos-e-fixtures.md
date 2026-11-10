# 2026-11-09 · 22 · Etapa 1.10: DTOs, mapeadores e *fixtures* do contrato

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.10 (e duas linhas novas nas 8.18 e 8.19); FC-108; doc 07 D9 e §8 critério 1; S12
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
A 1.8 trouxe só os DTOs da sessão. A 1.10 traz o resto do contrato. As referências:
- Kotlin, `core/network`: `*Dtos.kt`, `Mapeadores.kt`, `LocalizacaoJson.kt`, `ConversaJson.kt` e o `DesserializacaoTest.kt`;
- Kotlin, `core/model`: os tipos do domínio;
- doc 01: os campos que mudaram depois do Kotlin (recursos, parâmetros de IA, `criado_em` da conta) e as regras do tipo 9, conferidas no servidor (`mensagens.ts`, `localizacaoValida`).

## O que foi feito
- **`conversa-modelo`** (`atividade`, `chamada`, `conversa`, `enquete`, `localizacao`, `mensagem`, `pasta`, `resumo`; `protegido.rs` com `Segredo` e `UrlAssinada`):
  - os tipos do domínio do Kotlin, com as datas em `OffsetDateTime` UTC;
  - os enums com `de(codigo)`/`codigo()` e o padrão para código desconhecido;
  - as regras pequenas: `titulo`, `fixada`, `oculta`, `data_efetiva`, `fechada`, `perdida`, `trajeto`…
  - 12 testes.
- **`conversa-rede/src/json.rs`**, os conversores tolerantes (≈ `ConversaJson`):
  - `nulo_e_padrao` e a macro `padrao!` (o padrão que não é o `Default`: `tipo` 1, `true`, `"offline"`, `"all"`, `"24h"`, `"processando"`);
  - `id_flexivel`/`id_flexivel_opcional`, `texto_ou_lista`;
  - `ler_instante`/`escrever_instante` e `data`/`data_opcional`;
  - `Campo<T>` (ausente, `null` de propósito ou valor);
  - `de_texto` para o JSON dentro do texto.
- **`conversa-rede/src/dto/`**:
  - `usuario`, `conversa`, `mensagem`, `anexo`, `chamada`, `sistema`, `pastas` e `ia`, mais o `sessao` da 1.8, agora com o `criado_em` da conta e o `aberto` tolerante a `null`;
  - tudo reexportado em `dto::*`;
  - senha, token, chave e credencial são `Segredo`; as URLs do MinIO são `UrlAssinada`; o pedido de troca de senha tem o `Debug` sem as senhas.
- **`dto/mapeadores.rs`**: os `para_modelo` do Kotlin, mais `ResumoDto::do_modelo` e `ler_chamada_da_mensagem`.
  - Na conversa, entram também o `emoji` e a `chamada`, que o mapeador do Kotlin não passa.
- **`dto/localizacao.rs`**: `ler_localizacao` e `localizacao_para_json`, com as chaves na ordem do web.
  - O nome do ponto vai sem espaços nas pontas e com até 300 unidades UTF-16. O servidor confere com o `length` do JavaScript, e um corte por caractere passaria do limite com emoji.
- **`testes/fixtures/`**: 18 novas, escritas dos exemplos do doc 01, sem segredo:
  - `mensagens-atuais` (postagem com as últimas respostas, confirmação com lista, tipo 9, áudio com duração e picos, chat da ligação, pastas repetidas, tipo 99);
  - `conversas-atuais` (emoji, `chamada`, descrição com espaços, avatar assinado), `contatos-atuais` (bot, `criado_em`);
  - `presenca`, `conversa-presentes`, `privacidade`, `espaco`;
  - `permissoes-uso` (com `uso`, `bot`, `espaco` fracionado), `atividades-pendentes` (tipo 5 e tipo desconhecido);
  - `parametros-atuais` (os `ia_*`), `recursos` (`ia: false, conhecimento: true`);
  - `sip-pabx`, `pastas`, `pastas-sugestao`, `resumo`, `usuario`, `cadastro-fechado`, `chamadas-historico-atual`.
- **`crates/conversa-rede/tests/desserializacao.rs`** (26 testes):
  - a tabela *fixture* → DTO, em que uma *fixture* sem linha reprova;
  - os casos do `DesserializacaoTest.kt`, adaptados às *fixtures* daqui;
  - os das *fixtures* novas;
  - o JSON dos pedidos (`null` só de propósito, postagem, confirmação, referência, prazo da enquete).
- **`conversa-testes/src/fixtures.rs`**:
  - `segredos_em`: as chaves de segredo só com os valores de mentira, `X-Amz-Signature=ASSINATURA`, `X-Amz-Credential=CREDENCIAL`, sem `X-Amz-Security-Token` e nenhum JWT além do `TOKEN_FALSO`;
  - `higienizar`, que troca os segredos;
  - os testes `nenhuma_fixture_tem_segredo`, `higienizar_troca_os_segredos_e_deixa_o_resto` e `a_procura_acha_o_segredo_de_verdade`.
- **`ferramentas/capturar-fixtures`** (novo membro do *workspace*, com `LEIA.md`):
  - só GET, com `CONVERSA_TOKEN` ou com login por variável de ambiente;
  - higieniza e confere cada resposta e grava em `target/fixtures-capturadas/`;
  - com `CONVERSA_CONVERSA`, captura também as rotas da conversa (o `GET /mensagens` marca como recebidas: está no `LEIA.md`).
- **`TODO.md`**:
  - 1.10 marcada;
  - os hashes do 1.9 (`3f13774`);
  - uma linha nova na 8.18 (os DTOs das rotas de administração) e outra na 8.19 (os de `/sip/usuario`).
- **Doc 06**: o "Como ficou" do FC-108.

## Como foi verificado
- `ferramentas\verificar.ps1`: "Tudo certo", com formatação, *clippy* `-D warnings`, 214 testes (eram 158) e `cargo deny`.
- **Provocações** (cada uma desfeita depois):
  - uma *fixture* `zz-provocacao.json` com `X-Amz-Signature=abc` e sem DTO: `toda_fixture_tem_um_dto` e `nenhuma_fixture_tem_segredo` falham;
  - o histórico sem o filtro `conversa_id > 0`: o teste do mapeador e o `pendentes_sem_usuarios_e_historico` falham.
- **A ferramenta de captura contra o servidor de desenvolvimento**, com um token inválido:
  - a rota pública (`/cadastro`) foi gravada pelo TLS validado (a CA do mkcert);
  - as outras foram puladas com 401;
  - nada mudou no servidor.
- Sem credencial, a ferramenta para com a mensagem do `LEIA.md`.

## Decisões
- **Os DTOs num espaço só** (`dto::*`), como o pacote `dto` do Kotlin. Os módulos ficam por área só para organizar.
- **Data inválida é erro de leitura do DTO, não `None`**, como no Kotlin. Uma data que não se lê é um formato novo do servidor, e esse erro precisa aparecer.
- **`LoginResposta.token` continua obrigatório.** Sem o campo, a leitura falha. Vazio, a `ConversaApi::login` dá `RespostaInvalida`, a mesma saída do Kotlin.
- **As rotas de administração ficam para as telas delas** (8.18, 8.19), com linha própria no TODO: o Kotlin não tem essas telas, e a 1.10 seguiu os DTOs dele.
- **As *fixtures* antigas ficam como estão.** Elas são o servidor de outubro (o `nova` no lugar do `pendente`, o tipo 9 de antes da localização) e servem de teste de tolerância. As atuais têm nome próprio (`*-atuais`).
- **A captura grava fora de `testes/fixtures/`**, para alguém conferir antes de versionar (nomes e textos das contas de teste vêm como estão).

## Pendências / próximos passos
- **A captura com as contas de teste:** fica para quando for útil, porque pede login no dev (o limite do nginx vale para a rede inteira).
- **A 1.11:** o banco local SQLite.

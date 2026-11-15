# 2026-11-15 · 39 · As sobras da rodada 4: o id negativo fora do mapeamento, o corte de 1 GiB com teste, a S50 na tabela

- **Fluxo:** Anexos e mídia (etapa 4); cita "Mensagens e chat" (a fila de envio, 3.9), "Sincronização com servidor e web" (a S50 na tabela do doc 08) e "Notificações e integração com o Windows" (as pendências do `-36`)
- **Tipo:** correção, teste e documentação
- **Itens:**
  - `TODO.md` 4.26 (o id negativo), 4.5 (o corte de 1 GiB), 3.9 (a S50) e 5.11 (as pendências do `-36`), uma linha nova em cada;
  - FC-307 (a fila de envio), FC-403 (o download), FC-405, FC-404 e FC-407 (o player, a imagem e o arquivo); S50; os registros `2026-11-15-35` e `-36` ("Pendências").
- **Branch:** `lote/2026-11-15-r5-a` (lote A da rodada 5; o quarto agente junta na `iron`)
- **Commits:** `84b222c` (o código, os testes, o doc 08, este registro e a linha no índice); as linhas no `TODO.md` e este campo no seguinte

## Contexto
O fecho da Etapa 4 (registro `2026-11-15-35`) e a junção da rodada 4 (`-36`) deixaram, nas "Pendências":
1. **o id negativo** é a única marca da minha mensagem ainda saindo: o player (`arquivo_local`, `telas/chat/audio.rs`), a imagem e o arquivo (`origem_do_conteudo`, `telas/chat/midia.rs`) só abrem o `local:<caminho>` com ele. Nada no mapeamento recusava a mensagem do servidor com o id negativo: um servidor que a mandasse com o `local:` de um arquivo do computador passaria;
2. **o corte de 1 GiB no download** (`downloads.rs`, o `Content-Length` grande demais e o corpo que passa do limite) não tinha teste;
3. **a S50** estava no doc 08, mas fora da tabela de prioridades (§5);
4. **as pendências do `-36`** que fossem do app: fazer as que coubessem e anotar as outras.

## O que foi feito

### 1. O id ≤ 0 do servidor fica de fora no mapeamento
- **`conversa-rede`** (`dto/mapeadores.rs`): o `MensagemDto::tem_id_do_servidor` (o id maior que 0), com a regra no doc do módulo; o `PostagemDto::para_modelo` deixa de fora as últimas respostas com o id ≤ 0 (o resumo da postagem é lido de volta do banco por ele).
- **`conversa-dados`** (`mapeadores.rs`):
  - o `mensagem_para_entidade` passa a devolver `Option`: a mensagem com o id ≤ 0 não vira linha. No banco, ela ainda trocaria a minha otimista de mesmo id;
  - o `so_as_do_servidor` filtra as listas que não vão ao banco;
  - o registro diz só o id e a conversa ("ficou de fora"), nunca o conteúdo.
- **Os caminhos:**
  - a carga do chat (`mensagens.rs`, o `trazer`) e a postagem relida depois de vista: o `filter_map`;
  - a sincronização (`sincronizacao.rs`): o `buscar` filtra antes de contar as novas de outra pessoa (a negativa não avisa nem toca) e o `salvar` pelo `filter_map`;
  - as respostas da postagem (3.18, `respostas_da_postagem`) e a pasta aberta (3.22, `PastasRepositorio::mensagens`): o `so_as_do_servidor`;
  - a troca pela real depois do envio (`envio.rs`): a real buscada com o id ≤ 0 também fica de fora (o `and_then`).
- **O `PUT /mensagem` aceito com o id ≤ 0** (`envio.rs`, `trocar_pela_real`): antes, a otimista era gravada com esse id (o `com_o_id_real`). Ficava como uma ainda saindo para sempre, e o id 0 ou o −2 trocaria outra otimista. Agora a otimista sai, com a linha dela na fila: ela não sai de novo, porque a mensagem está no servidor, e a real vem na próxima leitura da conversa. O registro diz só os ids.
- **Testes:**
  - `conversa-dados`, de unidade: `a_mensagem_do_servidor_com_o_id_negativo_ou_zero_fica_de_fora` (o −3 e o 0 fora, a lista filtrada na ordem, a resposta −2 fora do resumo da postagem);
  - `conversa-dados/tests/mensagens.rs`: `a_mensagem_do_servidor_com_o_id_negativo_fica_de_fora_no_banco_nas_respostas_e_na_pasta`, com o `local:` em todas: só a com o id do servidor no banco, nas respostas e na pasta;
  - `conversa-dados/tests/sincronizacao.rs`: `a_mensagem_com_o_id_negativo_nao_vai_ao_banco_nem_avisa`, numa conversa sem nada salvo e com a do Bruno não lida;
  - `conversa-dados/tests/envio.rs`: `o_put_aceito_com_o_id_menor_ou_igual_a_zero_nao_vira_a_real_e_nao_sai_de_novo` (o −1 e o 0; o novo modo `ComOId` do servidor falso);
  - **os três caminhos no app** (`app/rust/tests/audio_no_chat.rs`): `a_mensagem_do_servidor_com_o_id_negativo_nao_entra_e_o_local_dela_nao_abre_no_player_na_imagem_nem_no_arquivo`. O servidor manda três mensagens com o id −3, −4 e 0 e o `local:` de arquivos que existem no computador: um áudio (o player), uma imagem e um arquivo. Só a do Bruno com o id do servidor entra no chat; nada abre, nada toca, nada baixa.
- O `origem_do_conteudo` e o `arquivo_local` continuam com a regra deles (o `local:` só com o id < 0), agora atrás do mapeamento: os testes de unidade deles (`midia.rs`, `audio.rs`) seguem como estavam.

### 2. O corte de 1 GiB no download, com teste
- `crates/conversa-dados/tests/downloads.rs`: `o_armazenamento_que_diz_mais_de_1_gib_para_nos_cabecalhos_sem_gravar_nada`.
  - O servidor falso do `conversa-testes` escreve o `Content-Length` pelo corpo e não mente o tamanho. A URL assinada passa a apontar para um armazenamento de TCP cru, numa thread do teste (`armazenamento_que_mente_o_tamanho`, com o campo `externo` no `Armazenamento`). Ele responde com o `Content-Length` de 1 GiB + 1 byte e um pedaço do corpo, e segura a conexão aberta.
  - O teste confere:
    - o download volta `Corrompido` em menos de 5 s, sem esperar o corpo;
    - nada fica no cache, nem o temporário;
    - o pedido chega sem `Authorization`;
    - não sai outra URL.
- **O corpo que passa do limite sem o `Content-Length`** (o *chunked*: o laço que soma os pedaços, a segunda metade do corte) **fica sem teste**. O teste teria de escrever 1 GiB no disco do temporário, no computador em que três lotes compilam no mesmo target, e calcular o SHA-256 do 1 GiB num *build* de desenvolvimento. Fica anotado na linha nova da 4.5. Um limite configurável só para o teste mudaria o código de produção por ele.

### 3. A S50 na tabela do doc 08
- `docs/auditoria-2026-11/08-pendencias-servidor.md` §5, a ordem 5 ("Robustez para todos os clientes"), com a S51. A mensagem que sai duas vezes quando a resposta se perde é robustez, como o anexo que não ganha outra URL. Mais uma linha no histórico do documento.

### 4. As pendências do `-36` que são do app
Nenhuma cabe sem uma decisão do responsável. Ficam anotadas (👤) na linha nova da 5.11:
- **A sessão bloqueada que não cala, e o `Atencao::pode_avisar` sem uso** (`conversa-modelo/src/sistema.rs`).
  - Hoje, o `NaoPerturbe::calado_agora` (`conversa-sessao`) não cala com a sessão bloqueada: a pessoa que volta acha os toasts na Central.
  - O `pode_avisar`, que calaria (`Ausente`), não tem uso.
  - Tirar o `pode_avisar` ou passar a usá-lo é a mesma decisão. Por isso ele fica como está.
- **O som do WS 64.** A resposta a uma postagem dá o toast (5.9), e o som segue o lote de mensagens (5.2). Tocar ou não na resposta é uma escolha de produto, que o registro `-36` deixou para o responsável.
- **O teste herdado do FMX na 5.3 contra o DSK-07.** O teste diz que, com o "não perturbe" do Windows, o toast vai "em silêncio para a Central". O DSK-07 e o que a 5.10 fez dizem "sem toast". A linha da 5.3 continua 👤, e o texto dela muda com a decisão.
- **O `conversa-sistema` em 78,4% das linhas.** São as chamadas ao Windows sem teste: o toast, o registro, a área e o piscar. Separar o que chama o sistema do que decide só vale se a medida do núcleo passar a cobrar esse crate. A decisão é da Q.1 (o quarto agente mede na junção).
- Os 👤 do `-36` (o toast, as ações, o "não perturbe" e o `conversa://` de verdade) seguem nas linhas de origem.

## Como foi verificado
- **Os testes do bloco:**
  - `cargo test -p conversa-dados`: os de unidade dos mapeadores, `envio`, `downloads`, `mensagens`, `sincronizacao`, `pastas` e `postagens_vistas`;
  - `cargo test -p conversa --test audio_no_chat --test respostas_da_postagem --test pasta_aberta`;
  - as baterias no fim do bloco: `cargo test -p conversa-rede -p conversa-dados`, **481 passaram, 0 falharam** (5 ignorados); `cargo test -p conversa`, **398 passaram no app, 0 falharam** (33 ignorados; eram 397 antes do bloco).
- `cargo fmt --check`; `cargo clippy -p conversa-rede -p conversa-dados -p conversa --all-targets -- -D warnings`; a regra de produção (`--lib --bins` com `-D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::todo -D clippy::unimplemented`): limpos.
- Nenhuma ação real: o servidor e o armazenamento são os falsos dos testes (o de TCP cru escuta só no `127.0.0.1`), e o abridor de arquivos e o player são os falsos do app (os do `audio_no_chat`).

### Provocações
Cada uma troca um trecho do código, roda o teste que devia pegá-la e devolve o arquivo (o `provocar-varios.ps1`, com o `git diff` limpo no fim). **10 de 10 pegas**, todas por asserção (nenhuma por não compilar):

| # | A troca | Onde | O teste que pegou |
|---|---|---|---|
| 1 | o mapeamento aceita o id ≤ 0 (o `do_servidor` sempre verdadeiro) | `conversa-dados/src/mapeadores.rs` | `a_mensagem_do_servidor_com_o_id_negativo_ou_zero_fica_de_fora` |
| 2 | a mesma troca, no app | o mesmo | `a_mensagem_do_servidor_com_o_id_negativo_nao_entra_e_o_local_dela_nao_abre_…` |
| 3 | o id 0 passa por do servidor (`>= 0`) | `conversa-rede/src/dto/mapeadores.rs` | `a_mensagem_do_servidor_com_o_id_negativo_ou_zero_fica_de_fora` |
| 4 | as últimas respostas da postagem sem o filtro | o mesmo | o mesmo |
| 5 | o `PUT` aceito com o id ≤ 0 vira a real (o `if` só abaixo de −1000) | `envio.rs` | `o_put_aceito_com_o_id_menor_ou_igual_a_zero_nao_vira_a_real_e_nao_sai_de_novo` |
| 6 | a sincronização conta a negativa como nova (o `buscar` sem o filtro) | `sincronizacao.rs` | `a_mensagem_com_o_id_negativo_nao_vai_ao_banco_nem_avisa` |
| 7 | as respostas da postagem sem o filtro | `mensagens.rs` | `a_mensagem_do_servidor_com_o_id_negativo_fica_de_fora_no_banco_nas_respostas_e_na_pasta` |
| 8 | a pasta aberta sem o filtro | `pastas.rs` | o mesmo |
| 9 | o download lê o corpo de mais de 1 GiB (o corte só em `u64::MAX`) | `downloads.rs` | `o_armazenamento_que_diz_mais_de_1_gib_para_nos_cabecalhos_sem_gravar_nada` |
| 10 | o corte de 1 GiB um byte acima (`> TAMANHO_MAXIMO_DO_ANEXO + 1`) | `downloads.rs` | o mesmo |

## Decisões
- **Recusar a mensagem inteira, não só o `local:`.** O pedido deixava as duas saídas. A mensagem com o id ≤ 0 não é do servidor, e no banco ela trocaria uma otimista. Sem ela, nada a mostrar dá errado: o servidor de verdade nunca manda esse id (o `id serial4` da tabela `mensagem`, `migracoes/000.sql:41` do servidor, começa em 1).
- **O `PUT` aceito com o id ≤ 0: a otimista sai.** Gravá-la com esse id deixava uma "ainda saindo" que nunca sai, e trocá-la pela real é impossível sem o id. Ficar com a otimista como enviada duplicaria a mensagem quando a real chegasse. Sem nenhuma, a mensagem fica de fora do chat até a próxima leitura da conversa, e o servidor de verdade nunca faz isso.
- **A metade *chunked* do corte de 1 GiB fica sem teste** (acima), anotada.

## Pendências / próximos passos
- 👤 As quatro decisões do item 4, com o responsável.
- O corte de 1 GiB do corpo sem o `Content-Length`: um teste quando houver um lugar para gravar 1 GiB à toa (ou o limite configurável, se o responsável preferir).

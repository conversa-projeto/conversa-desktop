# 2026-11-13 · 34 · Etapa 3.12: as respostas de postagem não prendem o contador

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.12 (as três linhas); FC-316, MSG-22 (o mínimo); S17
- **Branch:** `iron`
- **Commits:** (preencher) (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
As respostas de uma postagem (§10.15 do doc 01) são mensagens comuns com `postagem_id`. Elas ficam fora do fluxo do chat, embaixo da postagem, mas **contam nas não lidas da conversa**. Com a 3.10, o desktop marca como vistas só as mensagens do fluxo. Então, num grupo com resposta de postagem não lida, o contador ficava preso: abrir a conversa não o zerava.

As referências:
- **Web** (`BolhaPostagem.vue`): ao montar a bolha, ou quando o `nao_lidas` dela muda, com a conversa aberta e a janela com o foco:
  1. zera o `nao_lidas` na hora;
  2. manda o `POST /postagem/visualizar`;
  3. recarrega as conversas.
- **Kotlin** (`MensagensRepositorio.visualizarPostagem`, chamado pelo `ChatViewModel.marcarLidas` com as mensagens à vista):
  - a chave é o par (postagem, resposta mais recente), guardado num conjunto: a mesma não vai de novo, e uma resposta nova vai;
  - desconta o contador antes do `POST`, e relê a postagem depois do sucesso;
  - na falha, solta a chave.

As outras duas partes da TODO já estavam feitas:
- o `postagem` no DTO, na 1.10 (`e8115c8`), com a volta pelo banco na 3.3;
- o WS 64 e os ids do WS 3 fora do fluxo, procurados uma vez só (S17), na sincronização (`cbdd32d`). Os testes são `ws64_de_outra_pessoa_rele_a_postagem_e_a_lista_e_avisa_a_resposta_a_minha_nao` e `ws3_com_resposta_de_postagem_que_nao_esta_no_fluxo_busca_uma_vez_so`.

## O que foi feito

### `conversa-rede`
- **`api.rs`:** `visualizar_postagem(postagem_id) -> Result<i32, ErroApi>`, o `POST /postagem/visualizar {postagem_id}` (§10.15, rota 81). Volta o `vistas` do servidor. Os DTOs (`VisualizarPostagemRequisicao`, `RespostasVistasDto`) já existiam.

### `conversa-dados`
- **`mensagens.rs`:**
  - `PostagemAMostra { postagem_id, ultima_resposta }`, a chave do Kotlin;
  - `PostagemAMostra::da(mensagem)`: a postagem do servidor (id positivo) com `nao_lidas > 0`, de qualquer pessoa (a minha também: as respostas é que são de outros);
  - `MensagensRepositorio::visualizar_postagens(conversa_id, postagens)` faz, para cada postagem:
    1. reserva a chave nas `Vistas` da conta (o conjunto da 3.10 ganhou as postagens; a mesma não vai de novo, nem com o pedido no ar);
    2. manda o `POST`;
    3. **depois** da resposta, desconta do contador da conversa o que o servidor marcou (`vistas`) e relê a postagem (`GET /mensagens?mensagemreferencia=<postagem>&mensagensprevias=0&mensagensseguintes=0`). As duas coisas vão numa gravação só, com a geração da conta.
  - Na falha (ou com a tarefa abortada), a `ReservaDePostagem` solta a chave, só se a conta ainda é a mesma.
  - `Vistas::da_geracao` junta o "esquecer a conta anterior" das duas.
- **`lib.rs`:** exporta o `PostagemAMostra`.

### O app
- **`telas/chat/ligacao.rs`, `marcar_as_vistas`:** junto das mensagens a marcar, as postagens à mostra com respostas não lidas vão ao ViewModel. A regra é a mesma da 3.10: a pessoa olhando (a janela com o foco, não minimizada, o chat à mostra) e o fim da linha à mostra. Os mesmos pedidos: o `on_bind`, a roda, o tamanho da lista e a janela que volta. A postagem relida pelo WS 64 refaz a linha, e o `on_bind` pede de novo.
- **`telas/chat/mod.rs`:** `ChatViewModel::visualizar_postagens`, fora da thread da tela, como o `marcar_vistas`.
- Nada no visual: a bolha de postagem é a 3.18.

## Como foi verificado
- **`crates/conversa-dados/tests/postagens_vistas.rs` (novo)**, com o banco em memória e um servidor falso que guarda as respostas e as não lidas de cada postagem:
  - **`cada_postagem_vai_uma_vez_e_o_contador_desce_pelo_que_o_servidor_marcou`:**
    - a minha postagem e a do Bruno entram pela resposta mais recente, e a mensagem comum não;
    - o pedido de novo com a primeira no ar não vai, e antes da resposta o contador fica;
    - depois da resposta, o contador desce pelo que o servidor marcou e a postagem relida sai da lista das à mostra;
    - uma resposta nova muda a chave e vai de novo;
    - a sem id ou otimista não vai.
  - **`a_que_falhou_vai_de_novo_e_a_conta_que_saiu_nao_grava`:**
    - a que falhou (500) fica com o contador, e vai de novo;
    - a conta sai com o `POST` no ar: nada volta ao banco;
    - a conta seguinte pede de novo.
  - Passou 3 vezes seguidas.
- **`app/rust/tests/postagem_no_chat.rs` (novo)**, `abrir_o_grupo_com_resposta_de_postagem_nao_lida_zera_o_contador` (**o Teste: "abrir um grupo com resposta de postagem não lida zera o contador"**). Usa a janela, o núcleo de verdade e o servidor e o socket falsos:
  - o grupo abre com a postagem do Bruno e duas respostas não lidas;
  - sem o foco, nada vai;
  - com o foco, a postagem vai uma vez e o contador zera, sem laço;
  - uma resposta nova (o WS 64 pelo socket) vai de novo, e o contador volta a zero;
  - minimizada, a resposta nova conta e fica; restaurada, vai.
  - Passou 3 vezes seguidas.
- **Os vizinhos continuam verdes:** `vistas_no_chat`, `status_no_chat`, `chat`, `mensagens_do_chat`, e no núcleo `vistas`, `mensagens` e `sincronizacao`.
- **10 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - no núcleo (8), pegas pelo `postagens_vistas`:
    1. a postagem sem novas também vai;
    2. a chave sem a resposta mais recente (a resposta nova não iria);
    3. a mesma vai de novo;
    4. a sem id vai;
    5. o contador não desce;
    6. a postagem não é relida;
    7. a que falhou fica presa;
    8. a conta seguinte herda as pedidas;
  - na tela (2), pegas pelo `postagem_no_chat`:
    9. a tela não pede;
    10. o ViewModel não manda.
- **`ferramentas/verificar.ps1`:** passou inteiro (a formatação, o *clippy*, a produção sem `unwrap`, os testes e o `cargo deny`):
  - 719 testes passaram (eram 716: os três novos), nenhum falhou e 7 ignorados;
  - os 3 avisos de adiado de sempre.

## Decisões
- **O contador desce pelo que o servidor marcou, depois da resposta** (o `vistas` do `POST`), como na 3.10 e no `marcarPostagensVistas` do Kotlin.
  - O web e o `visualizarPostagem` do Kotlin descontam antes. Mas a falha deixaria o contador errado até a próxima sincronização, e o servidor sabe quantas eram de fato (a de outro aparelho já lida não conta duas vezes).
- **A mesma regra de "visto" das mensagens** (a pessoa olhando, o fim à mostra):
  - o web usa a montagem da bolha (a lista virtual dele pode montar fora da tela);
  - no desktop, o fim da postagem à mostra é o fim das respostas que a bolha da 3.18 mostra.
- **A chave do Kotlin** (postagem e resposta mais recente): sem a resposta mais recente, a resposta nova nunca iria; sem a chave, a tela pediria a cada volta até a postagem relida chegar.

## Pendências / próximos passos
- **A bolha da postagem** (o cartão, o selo "N novas", as respostas, o "Responder à postagem") é a 3.18. Até lá, a postagem aparece como a bolha da mensagem dela.
- **"Marcar como lida" pela notificação** (`marcarPostagensVistas` do Kotlin, FC-610) fica com a 5.9.
- **Próximo:** a 3.13 (abrir a conversa por *link* ou notificação recarregando as mensagens).

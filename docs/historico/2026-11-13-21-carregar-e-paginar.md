# 2026-11-13 · 21 · Etapa 3.3: carregar e paginar as mensagens

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.3; FC-301, MSG-01; usa a IR-01 e a IR-02 (na `aylis-conversa`, sem commit)
- **Branch:** `iron`
- **Commits:** `cce229d` (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A 3.2 deixou o `lytMensagens` vazio no chat. A 3.3 traz as mensagens pelo `GET /mensagens` (doc 01 §10.4) para a lista do chat:
- abre no fim;
- carrega as anteriores no topo **sem a tela pular**;
- mede cada bolha pelo próprio texto.

As referências são o `MensagensRepositorio.kt` e o `ManterNoTopo.kt` do Kotlin e o `useScrollManager.ts`, o `utils/ordemMensagens.ts` e o `MessageList.vue` do web.

A lista usa duas IR que estão na `aylis-conversa`, feitas e sem commit (esperam a autorização do responsável):
- a IR-01: o `anchor: end`, o `load_more_at: start` e o `insert_items`, que deixa o primeiro item à vista no mesmo pixel;
- a IR-02: o `measure_items`, que mede cada linha pelo modelo preenchido.

## O que foi feito
- **O banco (`crates/conversa-banco/src/mensagens.rs`):**
  - **o fluxo do chat** fica na ordem do web: pela data efetiva e, no empate, pelo id. As otimistas (id negativo) vão no fim, e as respostas de postagem ficam fora;
  - **a referência:** o `primeira_salva` e o `ultima_salva` passaram a ser a primeira e a última **nessa ordem**, e não o menor e o maior id, porque o servidor pagina pela posição da referência. Ficam de fora as otimistas e as respostas de postagem;
  - a sincronização já usava o `ultima_salva` e acompanha a mudança.
- **O mapeador (`crates/conversa-dados/src/mapeadores.rs`):** `entidade_para_mensagem`, a linha do banco de volta para a `Mensagem`.
  - A citação, a postagem, a confirmação e os usuários das reações leem pelos mesmos DTOs do servidor.
  - A coluna que não lê fica de fora, com o motivo no registro e sem o conteúdo.
- **`crates/conversa-dados/src/mensagens.rs` (novo): o `MensagensRepositorio`** (`Nucleo::mensagens()`, quando há banco). O banco é a fonte da tela, e a rede só acrescenta.
  - `carregar_recentes`: as 80 mais recentes (`RECENTES`).
  - `carregar_anteriores`: as 60 até a primeira salva (`PAGINA`), sem a repetida.
  - `carregar_seguintes`: as 60 a partir da última salva, para depois de um salto (7.8).
  - A `Pagina` diz quantas chegaram e se era a ponta: veio menos que o pedido, não há mais nada para aquele lado.
  - `observar(conversa_id)`: a lista do banco de agora, e de novo a cada escrita nas mensagens (as cargas, a sincronização, o envio). A observação cai com quem a guarda.
  - A resposta que chega depois de a conta sair não é gravada.
- **`crates/conversa-testes/src/conversa_falsa.rs` (novo): a `ConversaFalsa`**, uma conversa de até 1.439 mensagens no servidor falso.
  - O `GET /api/mensagens` dela responde como o servidor: pela posição da referência, com ela junto, no máximo 100 de cada lado.
  - As mensagens se alternam entre a Ana (7) e o Bruno (8), e uma a cada sete tem o texto comprido.
  - O `sincronizacao_vazia` responde também o `/api/mensagens` com `[]`, para os testes que abrem um chat sem se importar com as mensagens.
- **O form (`app/forms/chat/chat.json`):** o `lytMensagens` ganhou estes componentes:
  - **`bnrAvisoChat`:** a faixa de erro;
  - **`lstMensagens`:** a `VirtualList` com `anchor: end`, `load_more_at: start`, `measure_items` e a barra de rolagem;
    - o modelo da linha é o `pnlMensagem`, com as duas bolhas (`pnlBolhaOutro` à esquerda e `pnlBolhaPropria` à direita, nas cores `bolha_outro` e `bolha_propria`);
    - cada bolha tem `auto_size` e um rótulo com `wrap`;
  - **`pnlEstadoMensagens`:** o painel de estado (carregando e erro);
  - **`lytAnteriores`:** a pílula do topo, com "Carregando mensagens anteriores" e o anel, ou o "Tentar de novo";
  - **o tema:** o estilo `Button.pilula`.
- **`app/rust/src/telas/chat/mod.rs`:** a parte das mensagens no `ChatViewModel`.
  - `MensagensDoChat`: a lista, quem sou eu, se carrega, a falha e o estado das anteriores (carregando, falharam, no começo).
  - A primeira carga sai ao abrir. As anteriores saem quando a lista chega perto do topo.
    - O pedido que chega antes da primeira carga terminar espera por ela, porque a lista só avisa uma vez por quantidade.
    - No começo da conversa, não pede mais nada.
  - `comparar_listas` diz o que mudou entre a lista da tela e a nova: as anteriores e as novas nas pontas (e se o meio mudou), ou outra coisa.
  - `texto_da_bolha`: o texto dos conteúdos, ou um marcador ("Mensagem oculta", "Imagem", "Figurinha", "📊 Votação", "Anexo ou chamada"). Nunca uma bolha vazia.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - `mostrar_as_mensagens`:
    - o painel de estado só com a lista vazia ("Carregando mensagens" ou o erro com "Tentar de novo");
    - a pílula do topo;
    - a lista: as anteriores entram com `insert_items(0, n)` e as novas com `insert_items` no fim; o que mudou no meio, com `refresh`; o resto, com a quantidade nova e `refresh`.
  - `preencher_a_bolha` (o `on_bind`): o lado de quem mandou, o texto e a largura da bolha.
  - O erro das anteriores vai para a faixa.
- **`app/rust/src/forms/chat/chat.rs`:** o `Data` guarda as mensagens à mostra e a minha conta, e há três handlers novos: `lstMensagens_bind`, `lstMensagens_load_previous` e `btnAnteriores_click`.
- **Os textos (`app/locales/pt-BR.json`):** "Carregando mensagens anteriores", "Carregar as mensagens anteriores" e "Mensagem oculta" (os do web).

## Como foi verificado
- **`crates/conversa-banco/tests/banco.rs`:** `a_ordem_do_chat_e_a_referencia_da_paginacao` (a ordem, as otimistas no fim e nunca como referência, a resposta de postagem fora).
- **`crates/conversa-dados/src/mapeadores.rs`:** 2 testes de unidade novos, e um que já existia ganhou a volta da linha.
  - As mensagens da *fixture*, com todos os tipos de conteúdo, voltam do banco iguais às do `GET /mensagens`.
  - A coluna que não lê fica de fora, e a mensagem continua.
- **`crates/conversa-dados/tests/mensagens.rs` (novo):** 5 testes com a `ConversaFalsa`.
  - Abrir traz as recentes, e rolar traz as anteriores até o começo, com os pedidos certos.
  - Sem nada salvo, as anteriores e as seguintes são as recentes.
  - Depois de um salto, rolar para baixo traz as seguintes até a mais nova.
  - A lista segue o banco, e a observação cai com quem a guarda.
  - A resposta que chega depois de a conta sair não é gravada.
- **`app/rust/tests/mensagens_do_chat.rs` (novo):** 2 testes sem janela, com 1.000 mensagens.
  - **Abrir e rolar:**
    - abre com as 80 recentes no fim, a mais nova encostada embaixo;
    - cada bolha do lado de quem mandou e da largura do texto; a comprida mais alta e até 75% da largura;
    - rola com a roda até a mensagem 1, com todas as 1.000 na lista em ordem e os pedidos de 60 em 60;
    - entre uma volta da roda e outra, a mensagem do topo **não sai do pixel dela** (±0,5), nem quando as anteriores entram, nem quando as bolhas novas são medidas;
    - no começo, rolar mais não pede nada;
    - leva 3,3 s no debug.
  - **As falhas:**
    - a primeira carga que falha mostra o erro com "Tentar de novo", e o clique traz as recentes;
    - as anteriores que falham vão para a faixa, e a pílula mostra o "Tentar de novo", que as traz.
- **2 testes de unidade** em `telas::chat`: a bolha provisória (texto, marcador, nunca vazia, `<b>` como texto) e a comparação das listas.
- **Provocações:**
  - as anteriores entrando com `set_item_count` e `refresh` em vez do `insert_items`: o teste da rolagem falha ("a tela pulou na volta 11: a mensagem 924 estava em 40 e foi para None");
  - o "Tentar de novo" da pílula sempre escondido: o teste das falhas falha.
  - As duas foram desfeitas com a data atualizada e o hash conferido.
- **`crates/conversa-testes/src/conversa_falsa.rs`:** 1 teste da própria `ConversaFalsa` (as respostas pela posição da referência).
- **`ferramentas/verificar.ps1`:** "Tudo certo" (159 s), na segunda vez. Passaram 666 testes: os 653 da 3.2 e 13 novos. Ficaram 5 ignorados (os do servidor de desenvolvimento), e o `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".
  - A primeira vez falhou na formatação e em dois testes da 3.2 (ver as Decisões).

## Decisões
- **A referência pela ordem do web, e não pelo id:** o servidor acha a referência pela posição dela na ordem da conversa. A data efetiva é a `visivel_em` ou, sem ela, a `inserida`: a mensagem agendada fica fora da ordem do id, e o maior id não é a última da lista. A sincronização usa o mesmo `ultima_salva` e passou a seguir a mesma regra.
- **O "Tentar de novo" na pílula:** a `VirtualList` avisa uma vez por quantidade. Se as anteriores falham, a lista não pede de novo sozinha, e por isso a pílula do topo oferece o botão. O erro vai para a faixa, como os outros erros do chat.
- **A bolha provisória:** só o texto (como texto, nunca HTML; W1) ou um marcador do tipo. As bolhas de verdade (a citação, as reações, os anexos, a hora, o status) chegam com a 3.4 e as seguintes.
- **A largura da bolha é calculada no código:** com `wrap`, o `Label` do Aylis não tem largura automática. O `on_bind` mede as linhas do texto na fonte do rótulo e põe a largura da bolha até 75% da linha; a altura vem do `auto_size`, pela IR-02.
- **O `sincronizacao_vazia` com `/api/mensagens`:** os testes antigos que abrem o chat recebiam 500 da fila e roubavam respostas dela. Agora as mensagens vêm vazias.
- **O título nos testes da 3.2 (`app/rust/tests/chat.rs`) agora é esperado:** a primeira verificação falhou em dois testes, com o título vazio logo depois de o chat abrir.
  - A causa: o cabeçalho chega pela ponte (a tarefa `juntar` calcula, e a entrega é sempre pelo `post_to`, doc 07 §3.8). Três conferências liam o título no mesmo instante em que o form aparecia e ganhavam essa corrida na 3.2.
  - Com as tarefas das mensagens no mesmo runtime, a corrida passou a ser perdida sempre. O app não mudou: o título chega na entrega seguinte.
  - As três conferências agora esperam o título, como as do subtítulo já faziam. Passaram cinco vezes seguidas.

## Pendências / próximos passos
- 👤 Numa janela de verdade: rolar até o começo de uma conversa com mais de 1.000 mensagens, sem travar nem pular.
- **As agendadas** aparecem na lista por enquanto. A 7.24 as tira do chat até a hora.
- **As seguintes depois de um salto:** o repositório já tem o `carregar_seguintes`, testado. A lista só carrega no topo (`load_more_at: start`) até a 7.8 (FC-505, ir para a mensagem).
- **O `invalidate_sizes`** quando a imagem carrega ou chega uma reação vem com as bolhas da 3.4 em diante.
- O commit das IR-01, IR-02, IR-03 e IR-06 na `aylis-conversa` espera a autorização do responsável.
- Próximo: 3.4, o modelo de mensagem completo.

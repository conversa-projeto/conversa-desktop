# 2026-11-13 · 37 · Etapa 3.15: a linha "Últimas" e os botões de rolagem

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.15 (as duas linhas e o Teste das regras portadas; o Teste 👤 manual fica aberto); FC-310, MSG-03, MSG-05; doc 03 §7.11; IR-39 e IR-40 (novas, doc 09)
- **Branch:** `iron`
- **Commits:** `fc2bd48` (o código, os testes, o doc 09 e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
O web marca o lugar onde as não lidas começam com a linha "Últimas" (`MessageList.vue`, o `primeiroIdNaoLidoSnapshot` e o `posicionarEIndicar`). A rolagem da lista segue o `useScrollManager.ts`:
- a mensagem que chega leva a lista ao fim só perto dele (`LIMIAR_AUTO_SCROLL`, 500 px), e a minha sempre;
- longe do fim, a que chega fica no "Há novas mensagens";
- a mais de 1000 px do fim aparece o "Ir para o final" (`distanteDoFinal`).

As regras da linha (doc 03 §7.11):
- ao abrir com não lidas, a linha fica acima da primeira não lida, e ela vai para o alto da lista;
- com a janela sem o foco, a mensagem que chega cria a linha acima dela, e as seguintes não a movem;
- depois de a janela perder o foco, a próxima leva a linha;
- com a janela focada e a lista a até 500 px do fim, não há linha (a pessoa já vê);
- a linha à mostra segura a lista quando ir ao fim a tiraria da tela.

## O que foi feito
- **`crates/conversa-dados/src/mensagens.rs`, o `EmDia`:**
  - a lista observada conta os avisos de mudança do banco e publica até qual aviso já releu;
  - `EmDia::esperar` espera a releitura dos avisos de até agora, por no máximo 2 s (`ESPERA_DA_RELEITURA`): o banco travado não segura quem espera;
  - por quê: a carga das recentes dizia "carregou" antes de a releitura publicar o que ela gravou, e a abertura decidiria a linha com a lista de antes.
- **`app/rust/src/telas/chat/mod.rs`, as regras (sem tela):**
  - `PERTO_DO_FIM` (500), `LONGE_DO_FIM` (1000) e `distancia_do_fim`;
  - `LinhaUltimas` com `na_abertura`, `chegaram` e `perdeu_o_foco`;
  - `ao_chegar` (rolar, ficar ou avisar) e `a_ultimas_segura`.
- **`app/rust/src/telas/chat/mod.rs`, o ViewModel:**
  - `MensagensDoChat.carregou`: a primeira carga feita, com a lista já relida;
  - a carga das recentes espera o `EmDia` antes de dizer que terminou;
  - o `juntar_as_mensagens` lê a carga antes da lista.
- **`app/forms/chat/chat.json`, o visual no form:**
  - na linha da lista, depois do separador de dia, o `lytUltimas`: o traço na cor `separador_nao_lidas` e o rótulo "Últimas" (11, médio, `primaria`) sobre o fundo;
  - na área das mensagens, o `btnNovasMensagens` ("Há novas mensagens" e a seta, no meio, embaixo) e o `btnIrAoFinal` (o círculo com a seta, à direita, embaixo, com a dica "Ir para o final").
- **`app/themes/conversa-claro.json`:** os estilos `Button.ha_novas` (a pílula azul, sombra grande, fonte 12) e `Button.ir_ao_final` (o círculo na cor da superfície, com o contorno e a sombra média), como os do web.
- **`app/locales/pt-BR.json`:** os três textos novos.
- **`app/rust/src/forms/chat/chat.rs`:**
  - o `Data` ganhou `ultimas`, `posicionou` e `ha_novas`;
  - o `on_bind` passa a linha "Últimas" ao preenchimento;
  - os cliques dos dois botões.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - **A abertura** (`posicionar_na_abertura`), uma vez, com a primeira carga feita: a linha antes da primeira não lida (pelo contador da conversa na lista, o do servidor) e ela no alto, com 8 px de respiro. Sem não lidas, a lista fica no fim.
  - **A chegada no fim** (`chegaram_no_fim`): a distância do fim e o "olhando" são medidos antes de as novas entrarem, e então:
    - a linha segue as regras;
    - a lista vai ao fim, fica no mesmo pixel ou avisa;
    - a linha que perdeu a "Últimas" é preenchida e medida de novo.
  - **A conversa vazia** que recebe a primeira mensagem depois da abertura conta como chegada.
  - **Os botões** (`atualizar_a_rolagem`) acompanham a distância do fim a cada olhada (o antigo `agendar_as_vistas` virou `agendar_a_olhada`).
  - **"Ir para o final" e "Há novas mensagens"** levam ao fim (`ir_ao_fim`).
  - **Antes da abertura, nada é marcado como visto:** a linha é decidida com as não lidas de antes.
  - O `mostrar_as_mensagens` foi dividido: a lista (`aplicar_a_lista`), depois a abertura, depois a olhada.
- **`app/rust/src/forms/principal.rs`:** a janela que perde o foco ou minimiza avisa o chat (`perdeu_o_foco`).

## Como foi verificado
- **8 testes de unidade** (`telas/chat/mod.rs`). Quatro foram portados dos testes do indicador do web (`tests/unit/MessageList.test.ts`); os outros cobrem várias de uma vez, a decisão da chegada, a linha que segura e a distância.
  - O "trocar de conversa limpa o indicador" do web vale por construção: cada conversa abre o seu `frmChat`, e a linha está no `Data` dele.
- **`crates/conversa-dados/tests/mensagens.rs`**, `depois_da_espera_a_lista_ja_tem_o_que_a_carga_gravou`: cinco cargas seguidas, e a lista em dia logo depois de cada espera.
- **`app/rust/tests/ultimas_no_chat.rs`, novo** (o Teste "teste das regras portado", com a tela, sem janela, com o servidor e o socket falsos):
  1. ao abrir com não lidas, a linha só na primeira, ela a 8 px do alto e o "Ir para o final" à mostra;
  2. ao abrir sem não lidas, nenhuma linha, e a lista no fim;
  3. sem o foco, a que chega cria a linha, a seguinte não a move, e depois do `on_deactivate` a próxima a leva;
  4. olhando perto do fim, nenhuma linha, e a lista vai ao fim;
  5. longe do fim, o "Ir para o final" e o "Há novas mensagens" aparecem e levam ao fim. O aviso também sai quando a lista volta para perto do fim. O texto do botão cabe na largura dele;
  6. a linha à mostra segura a lista quando chegam mais mensagens do que cabem na tela.
  - Passou 4 vezes seguidas.
- **Os testes que já existiam:**
  - o `vistas_no_chat.rs` foi ajustado: a abertura com 4 não lidas agora mostra a primeira delas no alto, não o fim, e o ajudante recebe qual linha deve estar à mostra;
  - os outros do chat passaram sem mudança.
- **Achado pelo teste 6:** com `anchor: end` e a lista no fim, o `insert_items` já leva a lista ao novo fim. A conta "a linha está à mostra?" passou a usar o deslocamento de antes da entrada, e "ficar" põe de volta a primeira linha à vista no mesmo pixel.
- **Achado pela foto:** o "Há novas mensagens" saía cortado ("Há novas mensage…") com 172 de largura.
  - O `auto_size` do `Button` não mede a largura na faixa de baixo (IR-40). Por isso, a largura do form passou a 196.
  - O teste confere que a largura pedida (`preferred_size`) cabe na declarada, na métrica sem janela e na do desenho.
- **As fotos** (`fotos_da_linha_e_dos_botoes`, ignorado; `target/fotos/chat-ultimas.png` e `chat-botoes.png`) foram mandadas ao responsável. Elas mostram a linha acima da primeira não lida e, longe do fim, os dois botões.
- **13 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  1. a abertura sem a linha;
  2. a abertura sem levar a primeira não lida ao alto;
  3. a linha nunca à mostra;
  4. a que chega nunca mexe na linha;
  5. a janela que perde o foco não avisa o chat;
  6. longe do fim, sem o aviso de novas;
  7. o "Ir para o final" nunca aparece;
  8. o aviso não sai perto do fim;
  9. a linha medida com o deslocamento de depois da entrada;
  10. a lista segura não fica onde estava;
  11. o texto do botão fora do catálogo (pego pelo `textos_e_cores`);
  12. o botão estreito demais para o texto;
  13. a espera do `EmDia` que não espera (pego pelo teste do `conversa-dados`).
- **`ferramentas/verificar.ps1`:** passou inteiro (a formatação, o *clippy*, a produção sem `unwrap`, os testes e o `cargo deny`):
  - 737 testes passaram (eram 722: os 15 novos), nenhum falhou e 8 ignorados (eram 7: o das fotos);
  - os 3 avisos de adiado de sempre.
  - A primeira rodada parou na formatação de dois arquivos do `conversa-dados` (o `cargo fmt` tinha rodado só no `conversa`). Depois do `cargo fmt -p conversa-dados`, ele passou inteiro.

## Decisões
- **Diferenças do web:**
  - a linha que chega só vai para uma mensagem ainda não vista (no web, a de outra pessoa basta);
  - com várias de uma vez, ela vai antes da primeira não vista de outra pessoa. No web, vai antes da última, porque o `watch` do `MessageList.vue` olha só a última, e as anteriores do lote ficariam acima da linha sem terem sido lidas;
  - a rolagem dos dois botões salta, sem animação (a `VirtualList` não anima: IR-39).
- **Antes da abertura, nada é marcado como visto (`posicionou`):** marcar antes faria o contador da conversa cair, e a abertura ficaria sem a linha.
- **Quantas das que chegam são medidas:** até 20 delas antes de decidir se a linha segura a lista. Mais que isso de uma vez já passa da tela, e a altura estimada basta.
- **A largura do "Há novas mensagens" no form** (196, com o teste): é o contorno da IR-40.

## Pendências / próximos passos
- **Teste 👤 manual** com a janela sem o foco: alguém olha a linha "Últimas" de verdade.
- **IR-39** (a rolagem animada) e **IR-40** (o `auto_size` do botão na faixa), no doc 09, para a Etapa 9.
- **Depois do salto (7.5, FC-505):** o "Ir para o final" do web recarrega as recentes quando a lista não está nas mais novas. Isso entra com o salto.
- **Próximo:** a 3.16 (os *links*).

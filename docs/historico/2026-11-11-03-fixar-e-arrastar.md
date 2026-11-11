# 2026-11-11 · 03 · Etapa 2.10: fixar, desafixar e arrastar as fixadas

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-207; TODO 2.10; CON-03
- **Branch:** `iron`
- **Commits:** (preencher); as marcas do TODO no commit seguinte

## Contexto
É o décimo item da Etapa 2. A lista (2.6) já mostrava as fixadas primeiro, com o alfinete, e o banco já sabia aplicar a ordem delas (`Banco::aplicar_fixadas`, da 1.12). Faltavam a chamada ao servidor, o menu e o arraste.

Referências:
- **Web**, a primeira:
  - `stores/chat.ts`: `salvarFixadas` (a ordem nova na hora, o `PATCH` e, no erro, o `GET /conversas`), `fixarConversa` (entra no fim) e `moverFixada` (antes ou depois do alvo; sem mudança, sem chamada);
  - `components/ChatSidebar.vue`: o arraste (`podeArrastar`: a fixada, sem termo; `sobreArraste`: a metade de cima ou a de baixo; a linha azul; a arrastada com `opacity-50`) e o menu com "Fixar"/"Desafixar".
- **Kotlin (`reescrita`):** `core/model` `ListaConversas.kt` (`fixadasAoFixar`, `fixadasAoDesafixar`, `fixadasAtuais` sem as arquivadas) e `core/data` `ConversasRepositorio.kt` (o `salvarFixadas` e os testes do `ConversasRepositorioTest.kt`).
- **Contrato:** doc 01 §11 (`PATCH /conversa/fixadas`: a lista inteira, posição = índice + 1; a fixada que não vem deixa de ser); o servidor (`src/conversas.ts`, `ordenarFixadas`) não manda evento nenhum. Doc 03 CON-03 e §7.2.

## O que foi feito
- **`conversa-modelo`** (`lista.rs`): `fixadas` (as de agora, na ordem, sem as arquivadas), `fixadas_ao_fixar` (no fim), `fixadas_ao_desafixar` e `fixadas_ao_mover` (antes do alvo ou, com `depois`, depois dele; o alvo ou a arrastada que não é fixada deixa a ordem como está).
- **`conversa-rede`** (`api.rs`): `ordenar_fixadas`, o `PATCH /conversa/fixadas` com o `FixadasDto`.
- **`conversa-dados`** (`ConversasRepositorio`): `fixar`, `desafixar` e `mover_fixada`, pelo `mudar_fixadas`:
  - sem mudança, nada vai ao servidor;
  - a ordem nova vale na hora (no banco, que a lista segue; sem banco, na lista da memória);
  - o pedido vai por uma **fila** (`enviar_em_ordem`, uma tarefa no runtime do núcleo, com `mpsc` e a resposta por `oneshot`): na ordem das mudanças, cada um depois da resposta do outro. A cópia local muda e o pedido entra na fila sob a mesma trava (`mudar`), então a ordem da fila é a das mudanças;
  - se o servidor recusa, o erro volta para quem pediu, e o `GET /conversas` traz a lista dele de volta **no fim da fila** (com outro pedido na fila, a recarga espera: ele já mudou a lista local e leva a lista inteira).
- **App, a tela** (`forms/conversas/conversas.json`, tudo no form):
  - o `pmnConversa` (`PopupMenu` do Iron) com o `mniFixar` e o `mniDesafixar`, ligado no `popup_menu` da linha;
  - na linha da conversa, por cima de tudo, o `lytSoltar` (`align: contents`, escondido) com as duas metades que recebem o arraste (`pnlSoltarAntes`, de 26 px, e `pnlSoltarDepois`), cada uma com a linha de posição de 2 px na cor `primaria` (`pnlLinhaAntes` em cima, `pnlLinhaDepois` embaixo).
  - Textos: "Fixar" e "Desafixar" no `locales/pt-BR.json`.
- **App, o ViewModel** (`telas/conversas/mod.rs`): no item, `arquivada` e `arrastavel` (a fixada, só sem termo); `fixar`, `desafixar` e `mover_fixada`, sem aviso na falha (como o web; o registro guarda o erro, e a ordem do servidor volta).
- **App, a ligação** (`telas/conversas/ligacao.rs`) e o form (`forms/conversas.rs`):
  - o `pmnConversa_popup` acha a conversa da linha (`indice_da_linha`) e mostra "Fixar" ou "Desafixar"; os itens chamam o ViewModel. A arquivada fica sem menu até a 2.11;
  - cada linha liga, a cada preenchimento, o `on_drag_start` (só a fixada sem termo é `draggable`; o texto do arraste é `fixada:<id>`), o `on_drag_end` e, nas metades, o `on_drag_over` e o `on_drag_drop`;
  - o arraste em andamento fica no `Data` do form (`Arraste`: a fixada e a metade sob o mouse). As linhas à vista mostram o estado dele: a arrastada com opacidade 0,5, as outras fixadas com as metades à mostra, e a da metade sob o mouse com a linha de posição. A linha preenchida no meio do arraste já aparece certa (o `ContextoDaLinha`).

## Como foi verificado
- `crates/conversa-modelo/src/lista.rs`, 2 testes novos: o do Kotlin (fixar no fim, desafixar, a arquivada de fora) e os do arraste do web (as duas metades, o mesmo lugar, o alvo que não é fixada, a arrastada que não é).
- `crates/conversa-dados/tests/fixadas.rs` (novo), 6 testes com o banco e o servidor falso: a lista inteira em cada `PATCH`; soltar antes e depois e os cinco casos sem mudança, sem chamada; a ordem nova antes da resposta e a do servidor de volta no erro (o `PATCH` e o `GET`, nessa ordem); duas mudanças seguidas valendo as duas na hora, com a segunda chegando ao servidor só depois da resposta (atrasada) da primeira, e o servidor com a ordem da tela; o erro no meio da fila com a recarga só no fim (`PATCH`, `PATCH`, `GET`); sem o banco, a ordem na memória.
- `app/rust/src/telas/conversas/mod.rs`, 1 teste novo: só a fixada sem termo arrasta, e a arquivada vem marcada.
- `app/rust/tests/fixar_e_arrastar.rs` (novo), 3 testes sem janela, com o mouse e o teclado do Iron:
  - **o menu:** o clique direito na que não é fixada mostra só "Fixar", e ela entra no fim; na fixada, só "Desafixar", e ela volta para o lugar das outras; a lista inteira em cada `PATCH`;
  - **o arraste:** a arrastada apagada e as outras fixadas recebendo (a que não é, não); a linha de posição segue a metade sob o mouse (em cima e embaixo do "Um", depois em cima do "Dois"); soltar em cima vai para antes, embaixo para depois; o mesmo lugar e o Esc não mandam nada; a que não é fixada não arrasta, nem a fixada com termo;
  - **o erro:** a ordem nova na hora e a do servidor de volta, com a recarga.
- Provocações (`provocar210.js`, `provocar210b.js`, `provocar210c.js` e `provocar210d.js` no rascunho da sessão), cada uma desfeita com a data nova e conferida pelo hash; as 16 pegas:
  - **no modelo e no núcleo:** fixar no começo; soltar ignorando a metade de baixo; sem mudança, chamar a API; o erro sem a recarga; sem a ordem nova na hora; o endereço errado (`conversa/fixada`);
  - **na fila:** cada pedido saindo sem esperar o outro (a primeira versão não compilava e foi refeita); a recarga no meio da fila; a segunda mudança esperando a resposta da primeira para valer na tela (as três depois da fila, com as do núcleo de cima refeitas no código novo);
  - **no ViewModel:** o arraste com termo; a que não é fixada arrastando;
  - **na ligação e no form:** as outras fixadas sem receber; a linha de posição na metade errada; soltar sempre antes; o fim do arraste sem limpar (a primeira versão não compilava e foi refeita, `provocar210b.js`, até um teste pegar); o menu sem olhar a conversa.
- `ferramentas\verificar.ps1`: tudo certo na terceira volta (a formatação, o *clippy*, a produção sem `unwrap`, 531 testes e o `cargo deny`). A primeira pegou dois `&` a mais no `fixadas.rs` (*clippy*) e o teste do cofre da 2.4 (registro `2026-11-11-04`); a segunda, a corrida dos `PATCH` trocados, que trouxe a fila (ver "Decisões").

## Decisões
- **As mudanças da lista vão ao servidor por uma fila, uma depois da resposta da outra.** A primeira verificação completa pegou, no teste sem janela, os dois `PATCH` de duas ações seguidas chegando trocados ao servidor (cada ação da tela é uma tarefa, e duas requisições ao mesmo tempo chegam em qualquer ordem). Como cada `PATCH` leva a lista inteira, o servidor ficava com a ordem antiga, e a tela com a nova. O web e o Kotlin têm a mesma corrida (cada ação chama a API sem esperar a anterior). Aqui, a fila guarda a ordem das mudanças, sem atrasar a tela: cada mudança vale na hora, e só o envio espera. A recarga do erro espera o fim da fila, senão apagaria da tela as mudanças que ainda estão a caminho. O arquivar (2.11) entra na mesma fila: ele também desfixa.
- **O "sobre qual metade" vem de duas áreas que recebem, e não da posição do mouse.** No Iron, o `on_drag_over` só vem quando o destino muda, e o `on_drag_drop` não diz onde o mouse está (os ganchos com a posição, `drop_hover` e `drop_receive`, são só de componente próprio). As duas metades no form dão o mesmo resultado do web (`clientY` acima ou abaixo do meio) sem mexer no Iron e sem desenho em código. Elas só aparecem durante o arraste: fora dele, o mouse fica com a linha, e o *hover* dela continua.
- **A falha ao fixar ou mover não mostra aviso, como no web.** A ordem do servidor volta na hora (a recarga), e o erro vai ao registro. O Kotlin mostra o texto do erro num aviso passageiro; a faixa de aviso da janela (GER-01) ainda não está na janela principal.
- **Só o menu e o arraste.** O botão "Mais opções" no *hover*, o teclado (Shift+F10, a tecla Menu) e o menu no ponto, recuado para caber, são da 2.12; o "Arquivar"/"Desarquivar", da 2.11 (até lá, a arquivada não tem menu).
- **"Fixar" na que já é fixada a leva para o fim**, como o web (o menu só oferece o "Fixar" para a que não é).
- **O `PATCH` das fixadas não avisa as outras sessões** (o servidor não manda evento): o web e o Kotlin veem a ordem nova na próxima carga (S43; no desktop, ao focar a janela, 2.7).

## Pendências / próximos passos
- 2.11: "Arquivar"/"Desarquivar" no mesmo menu (o `PATCH /conversa/arquivada`).
- 2.12: o resto do menu (o ponto do clique recuado, o botão no *hover*, o teclado, o Esc).
- O teste à mão "reordenar no desktop aparece no web", com o servidor de desenvolvimento, fica com o responsável (👤).

# 2026-11-13 · 32 · Etapa 3.10: marcar como visualizada

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código e documentação
- **Itens:** `TODO.md` 3.10 (as três linhas); FC-308, MSG-04; doc 03 §7.11; S9; IR-38 (nova, doc 09); IR-35 (anotada)
- **Branch:** `iron`
- **Commits:** (preencher) (o código, os testes, o doc 09 e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A 3.10 marca como vistas as mensagens de outras pessoas que aparecem na tela. O web (`useScrollManager.ts`, `validarMensagensCompletamenteVisiveis`):
- só com a janela focada (`document.hasFocus()`), e de novo quando ela volta a ter o foco;
- só a mensagem com o fim à mostra (`totalmenteVisivel || fimVisivel`, com 2 px de folga);
- um `POST /mensagem/visualizar {conversa, mensagem}` por mensagem (a rota marca uma só, S9);
- o contador da conversa desce **depois** do sucesso (`stores/chat.ts`, `marcarMensagensComoVisualizadas`).

O Kotlin (`MensagensRepositorio.marcarLida`) é otimista e guarda as já pedidas (`jaPedidas`). O desktop segue o web no momento (depois da resposta) e o Kotlin no conjunto das já pedidas.

O doc 03 §7.11 diz o que é "focada" no desktop: o app ativo, a janela que mostra a conversa ativa e não minimizada; minimizada ou só na bandeja, sem foco.

## O que foi feito

### `conversa-rede`
- **`api.rs`:** `visualizar_mensagem(conversa_id, mensagem_id)`, o `POST /mensagem/visualizar` autenticado (o `MarcarStatusRequisicao` e o `SucessoDto` já existiam). O cliente HTTP não repete o POST.

### `conversa-banco`
- **`mensagens.rs`:** `marcar_vistas_por_mim(conversa_id, ids)`, numa transação só, com um aviso (`Mensagem`, `Conversa`):
  - marca vistas as da conversa que ainda não estavam vistas;
  - as não lidas da conversa descem quantas mudaram, nunca abaixo de zero. A que a sincronização já trouxe vista não desconta de novo.

### `conversa-dados`
- **`mensagens.rs`, `MensagensRepositorio::marcar_vistas(conversa_id, ids)`:**
  - um POST por mensagem, na ordem;
  - fica de fora a otimista (id negativo) e a já pedida nesta conta, marcada ou ainda no ar. A tela pede de novo a cada rolagem, e a lista dela chega um pouco depois do banco: sem o conjunto, a mesma iria duas vezes (como o `jaPedidas` do Kotlin);
  - a que falhou sai do conjunto e vai de novo no pedido seguinte. A reserva sai também se a tarefa cair no meio;
  - o conjunto zera quando a conta muda (a geração do banco), e a resposta que chega depois de a conta sair não volta ao banco (`no_banco_da_conta`);
  - o registro leva só os ids e as quantidades.

### O app
- **`telas/mod.rs`:**
  - `definir_janela_ativa`: o Aylis avisa o foco (`on_activate`/`on_deactivate`) mas não responde quem está com ele, então o app guarda as janelas com o foco (uma extensão do `Ui`). Começa sem nenhuma, até a janela receber o foco;
  - `olhando_para(ui, id)`: a janela do controle com o foco, não minimizada (`Ui::is_minimized`), e ele e os pais à mostra (a seção do chat aberta);
  - `olhar_de_novo`: o chat aberto vê de novo o que está à mostra.
- **`forms/principal.rs` e `principal.json`:**
  - o `on_deactivate` novo (`form_deactivate`);
  - o `form_activate` guarda o foco e olha de novo, e o `form_restore` olha de novo.
- **`telas/principal/ligacao.rs`:** voltar à seção do chat olha de novo.
- **`telas/chat/mod.rs`:**
  - `a_marcar_como_vista`: de outra pessoa, no servidor (id positivo), não vista e não saindo;
  - `fim_a_mostra`: o fim da linha dentro da lista, com 2 de folga, como o web;
  - `ChatViewModel::marcar_vistas`, que manda ao repositório fora da thread da tela. A tarefa não cai com o chat: a resposta ainda acerta o banco e o contador.
- **`telas/chat/ligacao.rs`:**
  - `agendar_as_vistas`: depois do handler, com vários pedidos na mesma volta virando um só;
  - `marcar_as_vistas`: com a pessoa olhando, as linhas à vista com o fim à mostra, filtradas pela regra, vão ao ViewModel.
- **`forms/chat/chat.rs` e `chat.json`:**
  - o `on_bind` da lista pede (uma linha entrou à vista: abrindo, rolando, a lista que chegou);
  - o `on_wheel` novo (`lstMensagens_wheel`) pede;
  - o `on_resize` pede.
- **A IR-38 (nova, doc 09):** a `VirtualList` não avisa a rolagem, e o contorno é o desses pedidos. Fica de fora a linha cortada que fica inteira pela barra ou pelo teclado sem linha nova entrar: ela espera o próximo pedido.
- **A IR-35 (anotada no doc 09):** o Aylis já tem o `on_minimize`, o `on_restore` e o `Ui::is_minimized`. Falta só a janela encoberta.
- **`CLAUDE.md`:** a linha do doc 09 diz que da IR-38 em diante as pendências são do Aylis.
- **O gerado** (`app/code-sync.json`, `app/rust/generated/`) refeito pelo `aylis-tool generate`.

## Como foi verificado
- **`conversa-banco`, `as_vistas_descem_as_nao_lidas_so_pelas_que_eram_nao_vistas`:** a já vista e a de outra conversa não descontam; um aviso só; de novo, nada desconta.
- **`conversa-dados`, `tests/vistas.rs` (novo, 2)**, com o servidor falso:
  - `cada_vista_vai_uma_vez_e_o_contador_desce_depois_da_resposta`: o pedido de novo com o POST no ar não manda nada; antes da resposta, o banco e o contador não mudam; depois, vistas e o contador em zero; de novo, e com a otimista, nada vai;
  - `a_que_falhou_vai_de_novo_e_a_conta_que_saiu_nao_grava`: o 500 deixa a mensagem não vista, e o pedido seguinte manda só ela; a conta que sai com um POST no ar não grava; a conta seguinte pede todas de novo.
- **Testes de unidade** (`telas/chat/mod.rs`, 2): a regra de quem vai e a do fim à mostra.
- **`app/rust/tests/vistas_no_chat.rs` (novo, 2)**, com a janela, o núcleo de verdade e o servidor falso, que conta as não lidas pelas mensagens dele. O foco, a minimizada e a restaurada são os avisos que a plataforma daria:
  - `so_com_a_janela_ativa_marca_e_o_contador_desce` (**o Teste: "com a janela minimizada, nada é marcado; ao focar, marca"**):
    - sem o foco, nada vai; com ele, as três do Bruno vão, uma vez cada, a minha não, e o contador vai a zero;
    - minimizada (com o foco), a que chega fica, e a restaurada manda;
    - sem o foco, a que chega fica, e o foco de novo manda;
    - olhando, a que chega já vai;
    - nas Configurações, a que chega fica, e de volta ao chat vai;
  - `so_vai_a_que_aparece_com_o_fim_e_a_roda_e_a_subida_mostram_as_outras`:
    - 40 mensagens, com a última cortada embaixo (30 fora) e as três de cima fora da tela: com o foco, nada vai;
    - a roda desce o resto sem linha nova, e a última vai;
    - subir até o começo manda as três de cima, uma vez cada.
  - Os dois passaram 3 vezes seguidas na forma final (e 5 antes do passo da seção).
- **16 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - na tela (12):
    1. o foco não conta;
    2. a minimizada não conta;
    3. o chat escondido (outra seção) conta;
    4. o foco que sai não é guardado;
    5. o foco que volta não olha de novo;
    6. a restaurada não olha de novo;
    7. a seção do chat que volta não olha de novo;
    8. a minha também vai;
    9. a já vista vai;
    10. a cortada embaixo conta;
    11. a linha nova não pede;
    12. a roda não pede;
  - no núcleo (3):
    13. a já pedida vai de novo com o POST no ar;
    14. a marcada sai do conjunto (vai de novo);
    15. a conta nova não zera o conjunto;
  - no banco (1):
    16. a já vista desconta de novo.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (180 s); 713 passaram: os 706 da 31 e os 7 novos (1 do banco, 2 do núcleo, 2 de unidade, 2 de tela); os mesmos 7 ignorados; os 3 "adiado" de antes. Depois do gerador refeito, os 2 de tela passaram de novo.

## Decisões
- **O contador desce depois da resposta**, pelas linhas que mudaram no banco, como o web (o Kotlin desconta antes). O web relê a lista das conversas depois de marcar; o desktop não. O desconto local acerta o número na hora, e a lista vem de novo no foco e de 2 em 2 min (2.7).
- **"Olhando" = o foco, sem minimizar, com o chat à mostra.** A janela começa sem o foco, até o primeiro `on_activate` (o mesmo aviso de que a recarga da 2.7 já depende). Os testes de tela que não avisam o foco não marcam nada, como antes. Na janela de verdade, conferir na validação que a primeira abertura marca sem precisar trocar de janela.
- **A já pedida não vai de novo nesta conta**, nem se a sincronização a trouxer não vista (o servidor já marcou).
- **O pedido de ver vem dos eventos da lista e da janela**, não de um relógio: sem a rolagem da lista (IR-38), o `on_bind` e o `on_wheel` cobrem a roda, a linha nova e a lista que chega.

## Pendências / próximos passos
- **Fechar o toast ao zerar** (TODO 3.10) fica com a Etapa 5, que traz o toast.
- **A IR-38**, o `on_scroll` da `VirtualList` (P3).
- **Próximo:** a 3.11 (os status de entrega).

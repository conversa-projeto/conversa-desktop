# 2026-11-13 · 35 · Etapa 3.13: abrir a conversa recarregando as mensagens

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.13 (a primeira linha e o primeiro **Teste:**; o do toast fica na Etapa 5); FC-314, CON-12
- **Branch:** `iron`
- **Commits:** (preencher) (o código, o teste e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A FC-314 pede que abrir uma conversa (pela lista, pelo toast ou por *link*) **recarregue as mensagens**: a que chegou com a conversa fechada, ou com o socket fora, tem de aparecer já carregada.

As referências:
- **Web:** o `abrirConversaPorId` (`App.vue`, o clique na notificação) e o clique na lista passam pelo `selecionarConversa` (`stores/chat.ts`). Ele sempre faz o `GET /mensagens` das recentes, mesmo com a conversa já aberta.
- **Kotlin** (`ConversaNavHost.abrirConversa`): troca o chat aberto pelo pedido. A mesma conversa sem mensagem para mostrar fica como está.

Antes da 3.13, o desktop fazia isto:
- a conversa diferente já recarregava: o chat novo começa pelas recentes (`Cargas::recentes`, desde a 3.3);
- o clique na conversa que **já estava aberta** não fazia nada.

## O que foi feito
- **`telas/chat/mod.rs`:**
  - `ChatViewModel::recarregar()`, as recentes de novo, com a lista na tela enquanto isso:
    - a que falhou com a lista vazia tenta de novo, como o "Tentar de novo";
    - com as recentes no caminho, nada (o `recarregando`, novo na `Carga`).
  - `Cargas::recentes` solta o `recarregando` na resposta e na falha.
  - O começo da conversa que já tinha chegado (`inicio`) continua: as recentes de novo não sabem dele.
  - A falha com a lista à mostra vira o aviso de erro do chat, como na primeira carga.
- **`telas/chat/ligacao.rs`, `abrir`:** a mesma conversa chama o `recarregar`, no mesmo chat (sem fechar e abrir de novo). É a entrada única do clique na lista, do Enter e do Espaço na linha e da direta da "Nova conversa". Depois, serão também a do toast (FC-603, Etapa 5) e a do *link* (FC-617).
- **`?mensagem=` (ir à mensagem):** fica com o salto (FC-505, Etapa 7), que precisa da carga em volta da mensagem.

## Como foi verificado
- **`app/rust/tests/abrir_conversa.rs` (novo)**, `abrir_pela_lista_traz_a_que_chegou_com_a_conversa_fechada_e_o_clique_na_aberta_recarrega` (**o Teste: "abrir pela lista uma conversa que recebeu mensagem enquanto estava fechada mostra a mensagem nova já carregada"**). Usa a janela, o núcleo de verdade, o servidor falso e o socket mudo, e clica na linha da lista:
  - a direta abre com as duas;
  - o grupo dá lugar a ela, e chega uma na direta sem aviso: fechada, a direta não é pedida;
  - de volta pela lista, a direta abre com a nova já carregada;
  - com a direta aberta, chega outra sem aviso: ela não aparece sozinha. O clique na linha traz as recentes de novo, no mesmo chat;
  - dois cliques com o servidor lento fazem um pedido só;
  - o clique seguinte pede de novo. Com 500, a lista fica como estava;
  - depois da falha, o clique recarrega.
  - Passou 3 vezes seguidas.
- **Os vizinhos continuam verdes:** `chat` (a mesma conversa não abre outro chat), `mensagens_do_chat`, `vistas_no_chat`, `envio_no_chat`, `postagem_no_chat` e `status_no_chat`.
- **5 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  1. a mesma conversa não recarrega;
  2. a mesma conversa abre outro chat;
  3. dois cliques pedem duas vezes;
  4. a resposta não solta o `recarregando`;
  5. a falha não solta o `recarregando`.
- **`ferramentas/verificar.ps1`:** passou inteiro (a formatação, o *clippy*, a produção sem `unwrap`, os testes e o `cargo deny`):
  - 720 testes passaram (eram 719: o novo), nenhum falhou e 7 ignorados;
  - os 3 avisos de adiado de sempre.

## Decisões
- **O clique na conversa aberta recarrega, como o web.** O Kotlin deixa a mesma conversa como está. Mas o socket pode ter perdido um aviso, e o toast da Etapa 5 abre a conversa da mensagem nova mesmo com ela aberta: o pedido é barato e é a rede de segurança da FC-314. Com as recentes no caminho, o clique não pede outra vez.
- **No mesmo chat**, sem fechar e abrir: fechar e abrir de novo piscaria a lista e perderia a rolagem.

## Pendências / próximos passos
- **O Teste do toast** (⚠️ clique num toast abre a conversa com a mensagem nova já carregada) fica no fecho da Etapa 5 (FC-603). O toast vai chamar o mesmo `abrir`.
- **Abrir pelo toast ou pelo *link*** também precisa mostrar a seção do chat e trazer a janela à frente (Etapa 5, FC-603 e FC-617).
- **Próximo:** a 3.14.

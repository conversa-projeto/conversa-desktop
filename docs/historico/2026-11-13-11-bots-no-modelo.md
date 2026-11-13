# 2026-11-13 · 11 · Etapa 2.27: os bots no modelo

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-221; TODO 2.27 (e as linhas da 3.2); CON-16; S27
- **Branch:** `iron`
- **Commits:** `13bef54` (o código, os testes e os docs); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
O servidor tem bots de IA: usuários comuns, sem login, que respondem na direta, quando mencionados num grupo e quando respondem a eles (servidor `ef13c22`). A rota dos contatos é a única que diz quem é bot (`bot: true`), e o desktop já guarda esse campo desde a 1.10 (`e8115c8`: o DTO, o banco e o `Contato`). O bot nunca atende uma chamada e nunca confirma uma leitura, mas o servidor ainda o põe na lista padrão de confirmação e não recusa a chamada para ele (S27, doc 08).

Todo o visível da 2.27 mora em telas que ainda não existem: a pílula "Bot" e os botões de chamada ficam no cabeçalho do chat (3.2), ligar é a 6.6 e pedir confirmação é a 7.19. Este registro põe no `conversa-modelo` as regras que essas telas vão usar, como o Kotlin tem no `core/model`.

Referências:
- **Web:** `components/ChatHeader.vue` (`conversaComBot`: não é grupo e o destinatário é um contato com `bot`; a pílula "Bot" com a dica "Responde com a IA").
- **Kotlin:** `core/model` `Confirmacao.kt` (`listaDeConfirmacao`) e `ConfirmacaoTest.kt`; `feature/chat` `ChatViewModel.kt` (`comBot`, os `bots` vindos dos contatos, o "Quem precisa confirmar" sem eles) e `ChatTela.kt` (sem os botões de chamada na direta com bot); `feature/chamada` `TelaChamada.kt` (os bots fora da lista de quem chamar para a chamada).

## O que foi feito
- `crates/conversa-modelo/src/conversa.rs`:
  - `ids_dos_bots(contatos)`: os ids dos contatos marcados `bot`;
  - `Conversa::com_bot(bots)`: a direta cujo destinatário é um bot. O grupo nunca é, nem com bot dentro (web e Kotlin).
- `crates/conversa-modelo/src/confirmacao.rs` (novo; o resto do `Confirmacao.kt` entra com a 7.19): `lista_de_confirmacao(escolhidos, outros, bots)`. A lista escolhida perde os bots; o "todos" (`None`) vira a lista dos outros membros sem os bots quando há bot no grupo, e fica `None` (o servidor pede a todos) quando não há. Sem isso, o "Confirmada por N de T" de um grupo com bot nunca fecharia.
- `TODO.md`: as linhas do cabeçalho na 3.2 ganham a pílula "Bot" (com a dica do web) e a falta dos botões de chamada na direta com bot; a 6.6 ("sem chamada para bot") e a 7.19 ("bot fora: S27") já diziam o resto.
- Os docs: o CON-16 no doc 05 (🟡 2.27) e o FC-221 no doc 06 ("Como ficou").

## Como foi verificado
- `conversa-modelo`, 3 testes novos (60 no crate):
  - `os_bots_vem_dos_contatos_e_so_a_direta_com_um_deles_e_com_bot`: os ids pelos contatos; a direta com o bot, com uma pessoa e sem destinatário; o grupo com um destinatário que é bot;
  - `sem_bot_o_todos_fica_sem_lista_e_com_bot_vira_a_lista_sem_ele`: os três casos do `ConfirmacaoTest.kt`;
  - `a_lista_escolhida_fica_na_ordem_e_mesmo_vazia_vai_como_lista`: a ordem da escolha; a escolha só com o bot vira a lista vazia; o bot que não está no grupo não muda o "todos".
- **As provocações** (`provocar227.js`, no rascunho da sessão): 10, todas pegas por um teste (nenhuma por erro de compilação), com o fonte de volta a cada uma: o grupo com bot; a pessoa como bot; a direta sem destinatário como bot; todos os contatos como bots; a lista escolhida com os bots; o "todos" com bot sem lista; o "todos" sem bot virando lista; os bots que ficam; a ordem invertida; o bot de fora do grupo que conta.
- Antes, um `cargo clean` (o disco tinha 7,2 GB livres; depois, 11,7 GB).
- `ferramentas\verificar.ps1`: tudo certo em 350 s (a formatação, o *clippy*, a produção sem `unwrap`, os 636 testes do workspace e o `cargo deny`; no fim, 7,1 GB livres).

## Decisões
- **As regras agora, as telas com as etapas delas**: as telas da 3.2, da 6.6 e da 7.19 recebem as funções prontas e testadas, como o Kotlin tem no `core/model`; as linhas do TODO dizem onde cada parte entra.
- **O conjunto dos bots vem dos contatos**, e não de um campo da conversa: o servidor não marca a conversa, e o web e o Kotlin fazem assim.
- **A escolha só com o bot vai como lista vazia**, e não como "todos": quem escolheu só o bot não pediu a ninguém que confirme (Kotlin).

## Pendências / próximos passos
- A pílula "Bot" e os botões de chamada no cabeçalho do chat (3.2); nada de ligar para bot nem de chamá-lo para uma chamada (6.6); o "Quem precisa confirmar" sem bots (7.19); o selo "Bot" na lista de Pessoas (Etapa 8).
- 👤 A conferência com um bot no servidor de desenvolvimento, com o cabeçalho (o teste da 2.27).

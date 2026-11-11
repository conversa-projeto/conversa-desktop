# 2026-11-11 · 06 · Etapa 2.12: o menu da conversa

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-209; TODO 2.12; CON-05; IR-36 e IR-37 (novas)
- **Branch:** `iron`
- **Commits:** `7e82d0f`; as marcas do TODO no commit seguinte

## Contexto
É o 12º item da Etapa 2. O menu da linha já existia: o `pmnConversa`, com "Fixar"/"Desafixar" (2.10) e "Arquivar"/"Desarquivar" (2.11), pelo clique direito. Faltavam três coisas: o botão "Mais opções" no *hover*, o teclado (Shift+F10 e a tecla Menu) e o teste sem janela por teclado.

Referências:
- **Web**, a primeira (`components/ChatSidebar.vue`):
  - o clique direito abre o menu no ponto do clique, recuado para caber na janela (8 px da borda);
  - no *hover* da linha aparece o botão "Mais opções" (três pontos, 24 px, `title` "Mais opções"), que abre o mesmo menu no ponto do clique. Ao lado dele vem o "Abrir em nova janela" (CON-10, FC-903, Etapa 9). Os dois só aparecem em janela de 768 px ou mais (`md:`);
  - o web não tem teclado no menu da lista: nem Shift+F10, nem a tecla Menu. O doc 03 §7.4 pede os dois para o desktop.
- **Kotlin (`reescrita`):** o menu é por toque longo, e não há *hover*. Nada a portar.
- **O Iron**, conferido na `iron-conversa`:
  - **o menu:** o `ui.open_popup_menu(alvo, ponto)` (`iron-core`, `input.rs:1100`) sobe pelos pais até achar o `popup_menu` e dispara o `on_popup` com a origem. O `push_level` (`iron-controls-base`, `menus.rs:371`) já põe o menu dentro da janela, sem margem;
  - **o fechamento:** o `MenuOverlay` fecha com o Esc, com o item escolhido, com o clique fora e com a perda de foco. Não fecha quando a janela muda de tamanho;
  - **o foco:** depois de fechar (o `close`, `menus.rs:444`), o foco fica em nenhum. Não volta para quem abriu o menu;
  - **a tecla Menu:** o `winit` a entrega como `NamedKey::ContextMenu`, e o Iron a traduz para `Key::Unknown` (`iron-platform-winit`, `input.rs:36-77`). O app não tem como reconhecê-la.

## O que foi feito
- **O form** (`app/forms/conversas/conversas.json`):
  - o `pnlItem` (a linha) ganhou o `can_focus` e o `tab_stop`: a linha recebe o foco pelo Tab;
  - o `btnMaisOpcoes`, novo: ícone `more` de 16 px, 24 px de largura, à direita da linha, com o `hint` "Mais opções" e escondido. Fica fora do Tab (`tab_stop: false`): pelo teclado, o menu abre pelo Shift+F10 na linha.
- **O tema** (`app/themes/conversa-claro.json`):
  - o `Panel.item_lista` ganhou o estado `focused`: a borda de 2 px na `primaria`. O Iron só pinta esse estado quando o foco veio do teclado;
  - o `Button.mais_opcoes`, novo: transparente, com o ícone na cor `icone_discreto` e o fundo `campo_entrada` no *hover* e no clique, como o `hover:bg-surface-200` do web.
- **O texto:** "Mais opções" no `locales/pt-BR.json`, igual ao web.
- **O form e a ligação:**
  - **O estado** (`forms/conversas.rs`): o `Data` ganhou o `sob_o_mouse` (a conversa da linha sob o mouse), que vai no `ContextoDaLinha` a cada preenchimento. Assim a linha preenchida de novo (a recarga, o tempo real) mantém o botão.
  - **O mouse** (`telas/conversas/ligacao.rs`, `ligar_o_menu_e_o_arraste`): o `on_pointer_enter` e o `on_pointer_leave` da linha e do botão chamam o `mudar_o_mouse`. Ele guarda a conversa e acerta o botão das linhas à mostra. O botão entra na conta porque o *hover* do Iron é de um alvo só: passar da linha para o botão é um `leave` da linha.
  - **O botão:** o `on_click` chama o `abrir_o_menu_pelo_botao`, que abre o menu da linha logo abaixo do botão.
  - **O teclado:** o `on_key_down` da linha chama o `teclado_na_linha`. O Shift+F10 (sem Ctrl nem Alt) abre o menu abaixo da linha, 12 px depois do começo (`RECUO_DO_MENU_PELO_TECLADO`), e engole a tecla (`ui.reply("handled", true)`).
- **O código gerado** pela IDE (pelo MCP): `generated/` e `code-sync.json`. A junção `app/.iron/sdk`, que a IDE trocou de novo, foi refeita para a `iron-conversa`.
- **Doc 09:** IR-36 (a tecla Menu) e IR-37 (o menu não fecha quando a janela muda de tamanho, e o foco não volta).

## Como foi verificado
- `app/rust/tests/menu_da_conversa.rs` (novo), 2 testes sem janela. O servidor falso serve as conversas (três fixadas) e recebe os dois `PATCH`:
  - **o mouse:**
    - o "Mais opções" aparece só na linha sob o mouse, sai com o mouse e passa para a linha seguinte;
    - não some com o mouse em cima dele;
    - fica na linha preenchida de novo.

    O botão do "Dois" abre o menu com "Desafixar" e "Arquivar", e o "Desafixar" leva o "Dois" para baixo das fixadas, com `{"conversas":[1,3]}`.
  - **o teclado:**
    - o Tab chega à linha;
    - o F10 sozinho não abre;
    - o Shift+F10 abre o menu da linha com o foco, e o Esc fecha sem mandar nada;
    - de novo pelo Shift+F10, as setas e o Enter: o "Arquivar" leva o "Dois" para "Arquivadas (1)", com `{"conversa":2,"arquivada":true}`.
- O teste passou 3 vezes seguidas.
- Provocações (`provocar212.js` no rascunho da sessão), cada uma desfeita com a data nova e conferida pelo hash. As 7 foram pegas:
  - **o mouse:**
    - o botão não aparece;
    - o botão some com o mouse nele;
    - a linha preenchida de novo perde o botão;
    - o botão não abre o menu;
  - **o teclado:**
    - o F10 sozinho abre;
    - o Shift+F10 não abre;
  - **no form:** a linha fora do Tab.
- `ferramentas\verificar.ps1`: tudo certo na primeira volta: a formatação, o *clippy*, a produção sem `unwrap`, 546 testes e o `cargo deny`.

## Decisões
- **O clique direito fica como estava.** O Iron já abre o menu no ponto do clique e o põe dentro da janela, sem margem. O web deixa 8 px; a diferença é de 8 px na borda, e o Iron não tem a margem como opção.
- **O "Mais opções" abre o menu logo abaixo dele**, e não no ponto do clique dentro do botão, como o web. O botão tem 24 px, então a diferença é de poucos pixels, e o menu fica alinhado ao botão.
- **O "Mais opções" aparece no *hover* em qualquer largura.** O web só o mostra a partir de 768 px, porque abaixo disso a tela dele é a do celular. A janela do desktop tem no mínimo 720 px e não tem o layout do celular.
- **O Shift+F10 é o caminho do teclado.** A tecla Menu não chega ao app (IR-36); o Shift+F10 faz o mesmo no Windows. O menu abre abaixo da linha, 12 px depois do começo, para não cobrir a linha.
- **A borda de foco da linha só aparece pelo teclado.** O Iron não pinta o estado `focused` quando o foco veio do mouse. Por isso o clique na linha não deixa borda.
- **O "Mais opções" fica fora do Tab.** O Tab passa de linha em linha, e o Shift+F10 abre o menu da linha. Com o botão no Tab, cada linha pediria dois Tabs, e o botão só aparece no *hover*.
- **Os pontinhos de "digitando" e "gravando" ficam com o botão à mostra.** O botão tem uma coluna só dele, à direita, e não cobre nada. O web também mostra os dois juntos.
- **O foco que não volta depois do menu fica para o Iron (IR-37).** O app não tem como saber do Esc, e devolver o foco só nos itens resolveria metade. Depois do menu, o Tab recomeça do começo da janela.

## Pendências / próximos passos
- **Enter/Espaço na linha abre a conversa:** vem com a tela da conversa (3.2, FC-300).
- **"Abrir em nova janela"** no menu e no *hover*: FC-903 (Etapa 9).
- **IR-36:** a tecla Menu, quando o Iron a reconhecer.
- **IR-37:** o menu que fecha quando a janela muda de tamanho, e o foco que volta para a linha.
- 👤 Conferência à mão, numa janela de verdade: o *hover*, o botão, o Shift+F10, a tecla Menu (que não abre) e a borda de foco.

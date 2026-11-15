# 2026-11-15 · 44 · Etapa 7.2: o menu de ações da mensagem

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.2; FC-500; ENV-20; GER-05; IR-72 e IR-73 (novas); IR-13, IR-36, IR-45 e IR-47 (contornos já conhecidos)
- **Branch:** `lote/2026-11-15-r5-c` (da `iron`, `a285a1e`; rodada 5, lote C)
- **Commits:** `0d56c63` (o menu, o registro e o índice); as marcas no `TODO.md` no commit seguinte

## Contexto
O web abre o menu da mensagem pelo clique direito na bolha e pelo botão de ações (a seta) que aparece com o mouse sobre ela (`MessageBubble.vue`, `components/MensagemAcoes.vue`). O menu tem as reações rápidas (👍 ❤️ 😂 😮 😢 👏 🔥) com o "Mais emojis", e as ações da mensagem. O Ctrl + clique direito abre só a barra das reações, centrada no clique (`abrirReacoesRapidas`). O Kotlin tem o mesmo menu em `feature/chat` `AcoesMensagem.kt`, com o `podeAbrirMenu` e o teste dele.

Este bloco traz o menu, a barra e o jeito de abrir e fechar. O que cada item faz vem nas linhas seguintes: a reação na 7.3, o "Responder" na 7.4 e o "Ocultar" na 7.5. Os itens sem linha feita ficam fora do menu até a linha deles: o "Responder no privado" (7.22), o "Encaminhar" (7.9), o "Copiar" (7.10) e o "Pedir confirmação de leitura" (7.26).

## O que foi feito
- **`crates/conversa-modelo/src/reacoes.rs` (novo):** o `REACOES_RAPIDAS`, os sete emojis do web, na ordem. O resto do `Reacoes.kt` vem com a 7.3.
- **O form do chat (`app/forms/chat/chat.json`):**
  - **o botão de ações** (`btnAcoesMensagem`, a seta `keyboard_arrow_down`) no fim do modelo da linha, escondido; o código o põe ao lado da bolha da linha sob o mouse;
  - **o menu** (`popAcoesMensagem`, um `Popover`): os sete emojis e o "Mais emojis" (`lytEmojisDoMenu`, `btnEmojiMenu0`…`6`, `btnMaisEmojisMenu`), o divisor, o "Responder" (`btnResponderMensagem`), o divisor e o "Ocultar" em vermelho (`pnlDivisorOcultar`, `btnOcultarMensagem`);
  - **a barra das reações** (`popReacoesRapidas`): os sete emojis e o "Mais emojis" numa linha (`lytReacoesRapidas`, `btnReacaoRapida0`…`6`, `btnMaisEmojisRapidos`);
  - **a lista "Mais emojis"** (`popMaisEmojis`, com o `EmojiPicker` `pkrReacao`): o seletor que o app já usa no campo (o contorno da IR-13); o seletor como o do web é a 7.28;
  - **o `EventInterceptor` `itcMensagens`**, com `scope: application` (IR-72), para o clique direito e o mouse que entra e sai das peças das linhas.
  - Os emojis são `checkable`: o tema pinta o `checked` (o emoji em que eu já reagi) só no botão marcável.
  - Os componentes novos vão no fim dos filhos do form e do modelo da linha; nada que existia mudou de nome ou de lugar.
- **`app/themes/conversa-claro.json`:** os estilos `Button.acoes_da_mensagem` (a seta, redonda, com o fundo no *hover*), `Button.emoji_do_menu` (redondo, com o `checked` na `primaria/20`) e `Button.mais_emojis`.
- **`app/rust/src/telas/chat/acoes.rs` (novo):**
  - **as regras:** o `abre_o_menu` (W `mensagem.id > 0 && !ehChamada && !ehExcluida`; K `podeAbrirMenu`); o `itens_do_menu`, com as permissões `REAGIR`, `RESPONDER` e `OCULTAR` (W `auth.pode`) e o "Ocultar" só na minha; sem item nenhum, sem menu e sem botão; o `ja_reagi` (W `jaReagi`);
  - **o lugar:** o `lugar_do_menu` (W `calcularPosicao`: embaixo do botão se couber, senão em cima, senão no meio; pela esquerda do botão na de outra pessoa e pela direita na minha e na postagem; sem sair da janela, com a `MARGEM` de 8); o `lugar_da_barra` (centrada no clique, logo acima; embaixo, se não couber); o `lugar_da_lista_perto_da_barra` (W `abrirPickerDasReacoes`);
  - **o botão de ações:** com o mouse sobre uma linha, ele vai para o lado da bolha (à direita da bolha da outra pessoa, à esquerda da minha; na postagem, no canto de dentro do cartão) e fica na linha do menu aberto. O `on_bind` da linha o esconde (a linha pode ter passado a outra mensagem), e ele volta depois, uma vez por volta da tela (`agendar_o_botao`);
  - **abrir:** o clique direito na bolha (o dia, o nome e o espaço ao lado não abrem); o Ctrl + clique direito abre a barra; o clique no botão abre e, com o menu dele aberto, fecha (W `toggleMenu`; o clique que fechou o menu pelo "clique fora" não o reabre: `JANELA_DO_ALTERNAR`, 0,4 s); com o texto da bolha selecionado, o clique direito é do próprio texto (o "Copiar" do `Markdown`) até o "Copiar" do menu (7.10);
  - **o teclado:** o Shift+F10 com o foco no texto (`ligar_o_teclado`, nos dois `Markdown` da bolha) ou na imagem (`miniaturas.rs`) abre o menu da mensagem. A tecla de menu não chega ao app (IR-36): fica o Shift+F10;
  - **fechar:** o clique fora e o Esc (o próprio `Popover`), a roda sobre a lista (`lstMensagens_wheel`) e a ação escolhida. Sem ação, o foco volta para onde estava (o texto do Shift+F10);
  - **um menu por vez:** abrir um tira o outro (o menu, a barra e a lista); o menu do campo e o do "+" fecham com o clique direito na bolha (o clique fora deles), e o menu da mensagem fecha com o clique no campo;
  - **o "Mais emojis":** o menu (ou a barra) sai e a lista abre no lugar dele, com a mesma mensagem; o Esc na lista fecha a lista (o `EmojiPicker` sozinho só limparia a busca);
  - **a ação:** o `escolher` fecha os menus e leva a ação à mensagem; a reação, o "Responder" e o "Ocultar" chegam com as linhas deles.
- **`app/rust/src/telas/chat/mod.rs`:** as permissões das ações no `EstadoDoChat`.
- **`app/rust/src/telas/chat/ligacao.rs`:** o `acoes::ligar` na abertura do chat, o `acoes::preencher` no preenchimento da linha e o teclado nos textos; o `bolhas_da_linha` passa a `pub(crate)`.
- **`app/rust/src/forms/chat/chat.rs`:** o `itcMensagens_intercept` (o clique direito e o mouse nas peças da lista, filtrados pelo `acoes::na_lista`), o `btnAcoesMensagem_click` e a roda que fecha o menu.
- **`app/locales/pt-BR.json`:** os nove textos novos (a dica do botão, "Mais emojis" e os nomes dos sete emojis, para a dica e o Narrador).
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-72 e a IR-73.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (com a classe `EventInterceptor`), e o `app/assets/icons/material.txt` ganhou o `keyboard_arrow_down`.

## Como foi verificado
- **`app/rust/src/telas/chat/acoes.rs` (10 testes de unidade):**
  - a minha tem as reações, o "Responder" e o "Ocultar"; a de outra pessoa não tem o "Ocultar";
  - sem menu na chamada, na oculta e na que ainda não tem o id do servidor (o `podeAbrirMenu` do `AcoesMensagemTest.kt`); a postagem e a imagem têm menu;
  - as permissões tiram os itens, e sem nenhum não há menu; os divisores separam os grupos, e o "Ocultar" sozinho fica sem;
  - os emojis em que eu reagi ficam marcados;
  - o menu abre embaixo do botão, em cima quando não cabe, pela direita na minha, sem sair da janela; a barra fica centrada no clique, acima, e embaixo no topo; a lista sai da barra, acima ou embaixo.
- **`app/rust/tests/acoes_da_mensagem.rs` (novo, 5 sem janela e as fotos):** o chat da direta com o Bruno (a dele, a minha com a minha reação 😂, a chamada e a oculta), com o servidor e o socket falsos, pelo mouse e pelo teclado do Aylis:
  - **`o_clique_direito_na_bolha_abre_o_menu_com_os_itens_de_cada_mensagem`:** na dele, os emojis e o "Responder", sem o divisor do "Ocultar"; na minha, também o "Ocultar" e o 😂 marcado; a chamada e a oculta não abrem; o clique ao lado da bolha não abre; o clique fora fecha;
  - **`ctrl_e_clique_direito_abre_so_a_barra_das_reacoes_centrada_no_clique`:** só a barra, centrada no clique e acima dele, com o 😂 marcado na minha; o "Mais emojis" troca a barra pela lista, que sai junto da barra; o Esc fecha a lista; o Ctrl + clique direito na chamada não abre;
  - **`o_botao_de_acoes_aparece_com_o_mouse_e_abre_e_fecha_o_menu`:** o botão aparece só na linha sob o mouse (à direita da bolha dele, à esquerda da minha), não aparece na chamada; o clique abre, o clique de novo fecha; a roda fecha;
  - **`shift_f10_no_texto_da_mensagem_abre_o_menu_e_o_esc_devolve_o_foco`:** o F10 sozinho não abre; o Shift+F10 no texto da dele abre o menu dela, e o Esc fecha e devolve o foco ao texto; no texto da minha, o menu com o "Ocultar";
  - **`o_menu_do_campo_e_o_do_mais_e_o_da_mensagem_nao_ficam_juntos`:** o menu do campo tira o da mensagem, e o clique direito na bolha tira o do campo e o do "+" (aberto pelo código: o "+" sem câmera abriria o diálogo de arquivos de verdade).
- **As fotos** (`fotos_do_menu_de_acoes`, ignorado; `cargo test -p conversa --test acoes_da_mensagem fotos -- --ignored`), em `target/fotos/`, olhadas uma a uma:
  - `acoes-antes.png`: o chat antes, sem menu e sem botão;
  - `acoes-botao.png`: a seta ao lado da bolha do Bruno, com o mouse sobre ela;
  - `acoes-menu-outra.png`: o menu da dele, embaixo da seta, pela esquerda;
  - `acoes-menu-minha.png`: o menu da minha, pela direita, com o 😂 marcado e o "Ocultar" em vermelho sob o mouse;
  - `acoes-barra.png`: a barra do Ctrl + clique direito, acima do clique, com o 😂 marcado;
  - `acoes-mais-emojis.png`: a lista de emojis no lugar da barra;
  - `acoes-com-a-gravacao.png`: o menu da última mensagem com a barra da gravação: o menu termina acima dela, sem cobrir o campo.
- `cargo fmt`, `cargo clippy -p conversa -p conversa-modelo --all-targets -- -D warnings` e a regra de produção (`unwrap`/`expect`/`panic`/`todo`/`unimplemented`) sem aviso; `textos_e_cores` passa; `cargo test -p conversa` inteiro passa.
- **Provocações: 12 de 13 pegas** (`provocar-lote.ps1`, uma por vez, com o arquivo restaurado e conferido depois de cada uma):
  - pegas: o menu na mensagem sem id do servidor (1), na oculta (2), o emoji marcado sem eu ter reagido (3), a barra fora do centro do clique (4), o menu da minha pela esquerda (5), o Ctrl + clique direito tratado como clique simples (6), outra tecla no lugar do Shift+F10 (7), o clique de novo no botão reabrindo o menu (8), o foco que não volta (9), o emoji nunca marcado (10), o interceptor sem as peças das linhas (11);
  - a 1, a 2, a 3, a 8 e a 10 bateram, na primeira rodada, no `target/` comum com os outros lotes compilando (o "`unresolved import conversa_modelo::reacoes`" de um build que não era o desta worktree) e foram repetidas: as cinco pegas;
  - **não pega:** o divisor do "Ocultar" aparecendo quando ele é o único item (12): o teste do form só abria menus com mais de um grupo. A regra saiu da ligação para o `ItensDoMenu::divisores`, com o teste de unidade `os_divisores_separam_os_grupos_e_o_ocultar_sozinho_fica_sem`, e a mesma provocação na regra nova (12') foi pega.

## Decisões
- **Os três menus são `Popover` do form,** sem pintura própria. O `PopupMenu` não tem como pôr a fila de emojis numa linha nem o divisor do "Ocultar" com o vermelho; o `Popover` aceita os componentes do form.
- **O `EventInterceptor` do app inteiro (IR-72):** os eventos do Aylis não sobem aos pais, e a bolha tem peças por cima (o texto, as imagens, os áudios). O interceptor do form não vê as linhas da `VirtualList` (cada uma é um escopo de nomes), e o do app filtra pela lista do chat.
- **O `Popover` aberto pelo app (IR-73):**
  - ele abre preso à lista e vai ao lugar certo pelo `set_rect`, com o `follow` no primeiro filho dele, para o layout não o levar de volta nem o mostrar fechado (IR-47);
  - os eventos dos componentes dos popovers são ligados no código (`acoes::ligar`), porque aberto na raiz da janela eles não acham os handlers do `FrmChat`;
  - quem fecha pelo app só esconde e devolve o popover ao form (`guardar`), sem o `Popover::close`: o `on_close` dele rodava no meio do `popup` do menu seguinte (o `set_parent` anda a fila) e o fechava.
- **O 😂 marcado na foto:** o tema pinta o `checked` com uma transição. A foto pinta uma vez antes de avançar o relógio (a transição começa na primeira pintura); sem isso, saía o estado do começo da transição, sem o fundo.
- **O ❤️ sai preto** no Direct2D (o emoji com o FE0F, IR-45): o mesmo do resto do app.
- **O "Ocultar"** fica separado do resto pelo divisor (W `border-t`), menos quando é o único item.

## Pendências / próximos passos
- A reação (7.3), o "Responder" (7.4) e o "Ocultar" (7.5) ligam o `escolher` às ações.
- Os itens "Responder no privado" (7.22), "Encaminhar" (7.9), "Copiar" (7.10) e "Pedir confirmação de leitura" (7.26) entram no menu com as linhas deles; o "sem Encaminhar em votação" (FC-518) vale quando o "Encaminhar" chegar.
- A tecla de menu (IR-36): fica o Shift+F10.
- A IR-72 e a IR-73: quando o Aylis tiver, o interceptor volta ao escopo do form, o menu abre pelo `popup_at` e os handlers voltam ao JSON.

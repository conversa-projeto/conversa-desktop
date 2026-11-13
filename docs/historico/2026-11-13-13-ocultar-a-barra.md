# 2026-11-13 · 13 · Etapa 2.30: ocultar a barra de navegação

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-229; TODO 2.30; GER-10
- **Branch:** `iron`
- **Commits:** (preenchido no commit seguinte)

## Contexto
O web (`9c6e8a6`) deixa ocultar a barra de navegação no computador. O "Ocultar menu" do pé da barra a esconde; oculta, uma aba fina no pé da borda esquerda ("Mostrar menu") a traz de volta, com um ponto vermelho se há atividades pendentes. A escolha fica no navegador (`conversa.menuOculto`). O Kotlin não tem: o celular não tem a barra vertical. O desktop é sempre tela larga, então vale aqui.

O doc 05 punha o GER-10 na F7, com as configurações de aparência; o TODO o pôs na 2.30, junto da barra (FC-228). É só a barra e uma preferência, sem tela de configuração.

Referência: **web** `components/NavBar.vue` (o botão `h-8 w-8` arredondado no pé da barra; a aba `fixed bottom-2 left-0`, `h-10 w-4`, cantos da direita arredondados, borda e o ponto `bg-danger-500` no canto de cima; a chave `conversa.menuOculto`).

## O que foi feito
- **No form** (`app/forms/principal.json`):
  - o `lytPeDaBarra` no pé da `pnlBarra`, com o `btnOcultarMenu` (32 × 32, o ícone `fluent:panel-left-contract`, a dica "Ocultar menu");
  - a camada `lytAbaDoMenu` (alinhamento `contents`, por cima de tudo, sem pegar os cliques) com o `lytPeDaAba` e a aba `pnlAbaDoMenu`: 16 × 40, a 8 px do pé, os cantos da direita arredondados (`radius: [0, 8, 8, 0]`), o fundo da barra e a borda do divisor;
  - dentro da aba, o `btnMostrarMenu` (a seta `chevron-right`, a dica "Mostrar menu");
  - o ponto `bdgMenuOculto`, o `Badge` sem texto preso à aba, na cor de perigo, como o do web.
- **No tema** (`app/themes/conversa-claro.json`): os estilos `Button.ocultar_menu` (redondo, com o fundo do *hover* da barra) e `Button.aba_do_menu` (só a cor do ícone muda no *hover*).
- **Os textos** "Mostrar menu" e "Ocultar menu" no `app/locales/pt-BR.json`; o ícone novo no `app/assets/icons/fluent.txt` (o gerador do Aylis o copia do pacote).
- **A preferência:** `crates/conversa-sessao/src/preferencias.rs` ganha `menu_oculto` (falso até a pessoa ocultar). Como o do web, vale para todas as contas.
- **O núcleo** (`crates/conversa-dados/src/nucleo.rs`):
  - `menu_oculto()` lê o valor da memória, carregado das preferências ao montar;
  - `definir_menu_oculto(oculto)` vale na hora, e a gravação vai às preferências fora da thread da tela (`spawn_blocking`);
  - a gravação lê o valor de quando grava, dentro da trava das preferências, então dois cliques seguidos deixam no arquivo o último;
  - repetir o que já vale não grava.
- **A tela** (`app/rust/src/telas/principal/ligacao.rs`):
  - `ocultar_menu(ui, oculto)` guarda pelo núcleo, troca a barra pela aba e passa o foco ao botão que aparece no lugar do clicado;
  - o `mostrar_conta` abre com a escolha guardada;
  - o `mostrar_login` esconde as duas;
  - o `mostrar_atividades` mostra o ponto na aba com pendentes.
- **Os handlers:** `btnOcultarMenu_click` e `btnMostrarMenu_click` em `app/rust/src/forms/principal.rs`; o gerado e o `code-sync.json` foram refeitos pelo `aylis-tool generate`.
- **O exemplo** `app/rust/examples/janela_principal.rs`: a captura `principal-chat-menu-oculto-1280x800.png`, com o clique do mouse no "Ocultar menu".
- **Os docs:** o GER-10 no doc 05 (✅ 2.30 e a nota da troca de fase) e o FC-229 no doc 06 ("Como ficou").

## Como foi verificado
- **`app/rust/tests/menu_oculto.rs`** (novo), `a_barra_oculta_sobrevive_a_reabrir_o_app`: três aberturas do app, cada uma com um núcleo novo, as mesmas preferências, o servidor e o socket falsos.
  - **Primeira abertura:**
    - a barra à mostra e o "Ocultar menu" no pé dela;
    - o clique do mouse a esconde, e a lista passa a começar na borda;
    - a aba fica em (0, 672), 16 × 40, com o foco e sem o anel (o foco veio do mouse);
    - fora da aba, a camada não pega o clique (três pontos conferidos com o `hit_test`), e na aba quem pega é o botão;
    - com atividades pendentes, o ponto aparece no canto de cima da aba; sem elas, some;
    - a escolha chega ao arquivo.
  - **Segunda abertura:**
    - começa com a aba;
    - o "Sair da conta" leva ao login, sem a barra e sem a aba;
    - entrar de novo traz a aba;
    - o Enter na aba traz a barra, com o foco e o anel no "Ocultar menu";
    - a volta chega ao arquivo.
  - **Terceira abertura:** a barra à mostra.
- **`conversa-dados/tests/menu_oculto.rs`** (novo), 2 testes:
  - vale na hora e volta na próxima abertura; repetir não grava; três cliques seguidos deixam o último;
  - sem as preferências, ou com a gravação que falha, vale até fechar.
- **`conversa-sessao/tests/sessao.rs`:** a chave nova grava, volta e tem o padrão quando falta.
- **As provocações** (`provocar230.js`, no rascunho da sessão): 19, todas pegas por um teste (nenhuma por erro de compilação), com o fonte de volta a cada uma:
  - **as preferências:** começar oculta;
  - **o núcleo:**
    - não ler a escolha guardada;
    - não guardar, ou guardar o contrário;
    - repetir e gravar;
    - só valer depois de gravar;
  - **a tela:**
    - a barra que não some, ou sem a aba;
    - não guardar a escolha;
    - o foco que fica, ou o foco trocado;
    - abrir esquecendo a escolha;
    - o login com a aba;
    - sem o ponto, ou o ponto sempre;
  - **o form:**
    - a camada e o pé da aba pegando os cliques (`hit_test: true`);
    - a aba no alto;
    - o "Ocultar menu" no alto.
  - Na primeira rodada, as duas do `hit_test` só tiravam o `"hit_test": false` e sobraram: o `Layout` do Aylis já nasce sem pegar cliques (`aylis-controls-base` `basic.rs`), então a troca não mudava nada. Com `true`, foram pegas.
- **As capturas do exemplo** (`--capturas`, no rascunho da sessão): a aba com os cantos da direita arredondados, a seta e o ponto. Antes de o exemplo clicar pelo mouse, o foco posto pelo código mostrava o anel do teclado sobre a aba inteira. O Aylis só mostra o anel quando o foco veio do teclado (`Ui::focus_visible`), e o teste confere os dois casos.
- **A limpeza:** um `cargo clean` antes, a pedido (4,6 GiB; o disco foi de 7,7 GB para 12,3 GB livres).
- **`ferramentas\verificar.ps1`:** "Tudo certo" (322 s, compilando do zero depois do `cargo clean`). Passaram 640 testes, com 5 ignorados (os do servidor de desenvolvimento), e o `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".

## Decisões
- **O ícone do "Ocultar menu"** é o `panel-left-contract` do Fluent (o painel da esquerda recolhendo): o pacote não tem a seta dupla do web, e o ícone do painel diz o mesmo. A aba usa a seta simples, como o web.
- **A escolha vale para todas as contas**, como o `localStorage` do web, e fica nas preferências, que sobrevivem ao "Sair da conta".
- **O foco passa ao botão que aparece:** o web não move o foco, mas no desktop o botão clicado some e o teclado ficaria sem lugar. Pelo mouse, o anel não aparece.
- **A borda da aba também passa pelo lado esquerdo** (o web não tem `border-l`): o `Panel` tem uma espessura de borda só, e a linha de 1 px na beira da janela quase não se vê.
- **O *hover* que alarga a aba** (`hover:w-5` do web) ficou de fora: mexeria no layout a cada passada do mouse. Só a cor da seta muda.

## Pendências / próximos passos
- O ponto da aba e o contador da barra recebem as pendentes quando as atividades chegarem (Etapa 7); hoje o `mostrar_atividades` só é chamado pelos testes e pelo exemplo.
- A conferência visual com o web fica para quem valida (a captura `principal-chat-menu-oculto-1280x800.png`).

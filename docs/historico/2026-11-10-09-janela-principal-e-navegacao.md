# 2026-11-10 · 09 · Etapa 2.1: janela principal e navegação

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-228; TODO 2.1; GER-06, ATV-02 (o contador), PRE-02 (a bolinha do próprio avatar), DSK-22 (teclado na barra); IR-32 (nova)
- **Branch:** `iron`
- **Commits:** `ed625fb` (a janela, o tema, os testes e os docs); as marcas do TODO no commit seguinte

## Contexto
Este é o primeiro item da Etapa 2 (F1): a janela principal, com a barra lateral e a seção Chat. O Chat traz a lista e a conversa lado a lado, e as próximas telas (login, lista de conversas, chat) vão preenchê-lo.

Referências:
- W `App.vue` e `components/NavBar.vue`: a ordem, os textos, o "Em desenvolvimento" e o "Selecione uma conversa.";
- K `app` `principal/PrincipalTela.kt`: a barra inferior do celular (Conversas, Chamadas, Atividades, Configurações).

**Tudo no form, por decisão do responsável** ("Quero tudo via fonte, exceto em extremo CASO!"). A tela inteira fica no JSON do form, com as classes do Iron, os estilos do tema e os nomes da paleta. O código só decide.

## O que foi feito
- **O tema do projeto num arquivo** (`app/themes/conversa-claro.json`, apontado pelo `theme` do `Conversa.ironproj`; antes era o nome "Windows 11 Light"):
  - a base é o Windows 11 claro, mais a fonte `barra` (11) e o estilo `Button.secao`;
  - `Button.secao` imita o item da barra do web: fundo `menu_lateral`, texto `texto_titulo`, sem borda, sombra nem canto;
  - o mouse por cima e o toque deixam o fundo `item_pressionado`;
  - **marcado**, o fundo vira `superficie` e o texto `primaria`;
  - as cores do projeto (`colors`) continuam valendo por cima do arquivo.
- **O form** (`app/forms/principal.json`):
  - **`pnlBarra`** (`Panel` de 64 px à esquerda, `menu_lateral`, com o divisor `divisor` de 1 px à direita), com:
    - em cima, o `lytPerfil`: o `btnConfiguracoes` (sem texto, dica "Configurações") com o `avtPerfil` (o `Avatar` do Iron, 44 px, `avatar_fundo`/`avatar_letra`) no meio;
    - depois, um `Button` por seção, no estilo `secao`, com o ícone em cima e `checkable`: `btnChat` (ícone `chat`, marcado ao abrir), `btnAtividades` (`bell`), `btnChamadas` (`phone`) e `btnAnexos` (`attach`), todos no handler `btnSecao_click`;
    - o **`bdgAtividades`**, o `Badge` `live` (a pílula vermelha do web) preso ao `btnAtividades` e escondido sem pendentes.
  - **`tabSecoes`**, um `TabControl` sem as abas (`show_tabs: false`), com uma página (`TabItem`) por seção, na ordem da barra:
    - o **Chat** (`tabChat`): o `pnlLista` (290 px, `superficie`, sem borda e sem canto, com o divisor `divisor_lista` de 1 px à direita, como o `border-r` do web) e o `lytConversa`, com o `estConversa` ("Selecione uma conversa.");
    - as outras seções: um `EmptyState` com o "Em desenvolvimento".
  - o mínimo de 720×480 e a vista `estreita` (até 899 px, a lista com 240 px).
- **O código da janela** (`app/rust/src/forms/principal.rs`), só a lógica:
  - `mostrar_secao` marca só o botão da seção e mostra a página dela;
  - `secao_atual`;
  - `mostrar_atividades` põe o texto do contador e o esconde em 0;
  - o handler `btnSecao_click` acha a seção pelo botão do clique. Com isso, o clique no botão já marcado não o desmarca, e a troca pelo código acompanha a barra.
- **As regras** (`app/rust/src/telas/principal.rs`):
  - a `Secao`, com o id do web (`config`, `chat`, `atividades`, `chamadas`, `anexos`) e a página de cada uma;
  - `texto_do_contador`: nada em 0 e "99+" acima de 99, como no `NavBar.vue`;
  - `colunas(largura)` diz a lista (290 ou 240 px) e se um painel da direita cabe ao lado da conversa inteira (360 px). O painel tem 320 px e traz os dados do grupo e as pastas, nas Etapas 3 e 7;
  - as medidas mínimas da janela.
- Os textos novos em `app/locales/pt-BR.json`: "Chat", "Atividades", "Chamadas", "Anexos", "Configurações", "Selecione uma conversa.", "Em desenvolvimento".
- `generated/` foi refeito pela IDE do Iron, pelo MCP `iron-sessao` (abrir, "Gerar código", fechar). Ele traz as classes `Avatar`, `Badge`, `TabControl` e `TabItem` e o registro do `btnSecao_click`. Depois de cada vez:
  - a junção `app/.iron/sdk` voltou para a `iron-conversa` (a IDE a troca, como já registrado);
  - rodei o `cargo fmt`.
- **O exemplo `app/rust/examples/janela_principal.rs`**:
  - abre a janela de verdade, com uma pessoa de exemplo na barra (a inicial e a bolinha `online`) e 3 atividades;
  - grava as capturas pelo `Ui::render_png`, o desenho da plataforma;
  - espera meio segundo depois de cada troca de seção, porque as cores do estilo mudam com animação.
- **O teste das cores** (`app/rust/tests/textos_e_cores.rs`) também procura cor solta nos temas do projeto (`themes/`).
- Docs:
  - doc 09: IR-32 nova, na tabela, na seção e na ordem da Etapa 9; o título e o `CLAUDE.md` vão até IR-32;
  - doc 06: FC-228, "Como ficou";
  - doc 07 §4: a barra como ficou;
  - doc 05: GER-06;
  - `TODO.md`: a 2.1 marcada, e uma linha nova no fecho da Etapa 8, para conferir que o "Em desenvolvimento" saiu.

## Como foi verificado
- **`app/rust/tests/navegacao.rs`**, 7 testes sem janela:
  - a janela abre no Chat, com a barra de 64 px à esquerda, a lista e a conversa encostadas e os botões empilhados sob o avatar;
  - o **clique** em cada seção (descer e subir no meio do botão) mostra só a página dela e marca só o botão dela, e o clique no botão já marcado não o desmarca;
  - o **teclado**: o Enter no botão com o foco escolhe a seção, o Tab vai ao próximo botão (o contador não fica no caminho) e o Espaço escolhe;
  - o **contador**: "3", "99+" para 150 e escondido em 0, preso ao botão das Atividades;
  - a troca pelo código marca o botão;
  - a **janela estreita** (1280, 1100, 900, 899, 800 e 720 px) deixa a lista do tamanho que `colunas` diz, e a conversa com 360 px ou mais;
  - a janela não fica menor que 720×480.
- **Provocações:**
  - a vista `estreita` com a lista em 250 px no JSON fez o teste da janela estreita falhar; desfeita, ele passou;
  - o `btnSecao_click` sem o `mostrar_secao` fez falhar os testes do clique e do teclado; o arquivo voltou com a data atualizada, e eles passaram.
- Testes de unidade: `telas::principal::testes`, 5 testes:
  - os ids do web na ordem da barra e as páginas;
  - o contador;
  - as colunas nas larguras de corte;
  - a conversa mínima;
  - o painel da direita.
- `textos_e_cores` (3 testes, agora com os temas) e `janela_principal` (4 testes).
- **Capturas** (`cargo run -p conversa --example janela_principal -- --capturas target/capturas`), conferidas na tela:
  - `principal-chat-1280x800.png`: a barra cinza com o avatar "A" e a bolinha verde, o Chat marcado em branco com o nome em azul, o "3" vermelho no sino, a lista branca com o divisor e "Selecione uma conversa." no meio da conversa;
  - `principal-chat-720x480.png`: a lista em 240 px e a conversa inteira;
  - `principal-atividades-1280x800.png`: as Atividades marcadas, o Chat desmarcado e o "Em desenvolvimento".
- **O que as capturas mostraram, e já foi corrigido:**
  - o `Layout` não pinta o `fill`, e a lista sumia no fundo; ela virou um `Panel`;
  - o `Panel` vem do tema com borda e canto redondo; ganhou `stroke_width` e `radius` 0;
  - a captura logo depois da troca saía com as cores da animação pela metade; daí a espera no exemplo.
- `ferramentas/verificar.ps1` (formatação, *clippy*, produção sem `unwrap`/`expect`/`panic`, testes e `cargo deny`): tudo certo, antes do `ed625fb`.

## Decisões
- **Os itens e os textos do web, não os do TODO:**
  - o TODO e o doc 07 §4 diziam Conversas, Chamadas, Atividades, Pesquisa e Configurações;
  - o web, a primeira referência, tem o avatar (Configurações), **Chat**, Atividades, Chamadas e **Anexos**;
  - o Kotlin tem Conversas, Chamadas, Atividades e Configurações;
  - **Pesquisa não é item da barra** em nenhum dos dois: a pesquisa em todos os chats fica na lista de conversas (PES-02, 8.5). O doc 07 §4 ganhou a nota.
- **A barra é montada no form, com as classes do Iron** (`Button`, `Badge`, `Avatar`, `TabControl`), não com uma classe do app desenhada pelo código. Dois motivos:
  - a decisão do responsável;
  - o `NavigationRail` do Iron não tem o contador por item nem o cabeçalho com o avatar (IR-32).

  O jeito do web fica no estilo `secao` do tema do projeto. A primeira versão desta 2.1, uma classe `BarraLateral` com `paint` próprio, foi desfeita antes do commit.
- **O tema vira um arquivo do projeto** (`themes/`), para os estilos próprios do Conversa (a variante `secao` e as que vierem), sempre com os nomes da paleta. A paleta continua no `.ironproj`. O tema escuro (`themes/conversa-escuro.json`) entra com o 8.13 (DSK-13).
- **As seções são páginas de um `TabControl` sem abas**, e o código só troca o índice. A página de cada seção é o lugar onde a etapa dela põe a tela.
- **A janela estreita é uma vista do form** (o recurso de "breakpoints" do Iron, `views` no JSON), e não código no `on_resize`: o designer mostra e edita a vista. As medidas ficam também em `telas::principal`, e o teste confere que as duas batem, porque os painéis da direita, que ainda não existem, vão precisar da regra no código.
- **O "Em desenvolvimento" é andaime:**
  - o doc 05 diz que o GER-06 não se replica;
  - aqui ele só ocupa as seções até a etapa de cada uma: Configurações na 2.x e na 8, Atividades na 8, Chamadas na 6 e Anexos na 7;
  - o fecho da Etapa 8 confere que saiu.

## O que ficou diferente do web
- **A seção marcada não tem o traço de 1 px à esquerda.** No web é o `w-px bg-primary-500`, mas o estilo do tema do Iron só tem a borda em volta (IR-32); ficam o fundo e a cor.
- **O contador fica no canto de cima do botão** (o canto do `Badge`), e não colado no sino.
- **O avatar mostra só a inicial:** o `Avatar` do Iron põe duas iniciais (IR-31), então o código passa só a primeira (`inicial_do_nome`), como no web.
- **As setas não andam pela barra:** o caminho é o Tab, com o Enter ou o Espaço. Cada seção é um botão, como no web.
- **O nome do botão não leva as pendentes:** o leitor de tela lê o `Badge` à parte. A conferência com o Narrador fica para o fecho da etapa (Q.3).

## Pendências / próximos passos
- Os dados de verdade na barra entram assim:
  - o nome, a foto e a presença da pessoa, com a sessão (2.2–2.4) e a presença (2.x);
  - as atividades pendentes, com as atividades (8.4).
- A lista de conversas (FC-204) vai para o `pnlLista`, e a conversa (Etapa 3) para o `lytConversa`.
- 👤 Conferir a barra com o Narrador (Q.3, no fecho da etapa) e a janela no tema escuro (a paleta escura é proposta; DSK-13, 8.13).
- IR-32 no Iron, se valer a pena (P3).

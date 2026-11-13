# 2026-11-13 · 20 · Etapa 3.2: tela de chat e cabeçalho

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.2 e as linhas da Etapa 2 que esperavam esta tela: 2.12 (Enter e Espaço na linha), 2.13 (abrir o grupo criado), 2.14 (o avatar do grupo no cabeçalho), 2.15 (a bolinha no cabeçalho), 2.21 (o subtítulo "nesta conversa") e 2.27 (a pílula "Bot" e as chamadas na direta com bot); FC-300, CON-09; FC-213, FC-216, FC-221; o botão do FC-505 (travado)
- **Branch:** `iron`
- **Commits:** `1610c93` (a tela, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A 3.2 abre a Etapa 3 na tela: a conversa aberta ao lado da lista, com o cabeçalho do web (`components/ChatHeader.vue`) e do Kotlin (`feature/chat` `ChatTela.kt`, `ChatViewModel.kt`).

Várias linhas da Etapa 2 estavam com ⛔ "depende da tela da conversa" ou "o cabeçalho é da Etapa 3". As mensagens (3.3) e o campo de mensagem (3.9) chegam depois. As IR que eles usam (IR-01, IR-02, IR-03 e IR-06) estão na `aylis-conversa`, sem commit: esperam a autorização do responsável. Nada desta 3.2 depende delas.

## O que foi feito
- **O form `app/forms/chat/chat.json` (`frmChat`, novo; `auto_create: false` no `.aylisproj`):** a tela toda no form, com as classes do Aylis e os estilos do tema.
  - O cabeçalho (`pnlCabecalho`, na cor `topo`) tem o avatar clicável (`pnlAvatar`, com o `AvatarConversa` do app no `lytAvatarChat`). Ao lado dele vêm os textos:
    - a linha do título: o `lblTitulo`, que encolhe ao texto, e a pílula `bdgBot`;
    - embaixo, o subtítulo: os pontinhos de gravando e de digitando e quatro rótulos, cada um na sua cor (gravando, digitando, "nesta conversa" e o comum).
  - À direita, os botões "Pesquisar na conversa", "Participantes e anexos", "Chamada de vídeo" e "Chamada de voz", com o estilo `acao_do_chat`.
  - Embaixo do cabeçalho, o divisor e o `lytMensagens`, que a 3.3 enche.
- **O tema (`app/themes/conversa-claro.json`):** `Badge.bot` (o fundo `item_selecionado`, como a pílula do web) e `Button.acao_do_chat` (transparente, com o *hover* e o *pressed* em `item_pressionado`).
- **`app/rust/src/telas/chat/mod.rs` (novo):** as regras e o `ChatViewModel`.
  - `montar_cabecalho` decide o título, o emoji do grupo, a bolinha do outro da direta, a pílula (`Conversa::com_bot`, só a direta), o subtítulo e as chamadas:
    - o subtítulo segue esta ordem: quem grava, quem digita, os participantes do grupo (pelo nome, na ordem do núcleo) e a presença do outro da direta (`subtitulo_presenca`, da 2.21);
    - as chamadas aparecem só com a permissão de cada uma (2.20) e nunca na direta com bot (2.27).
  - O ViewModel junta a lista, os contatos (os bots), a presença, quem está com a conversa aberta, as permissões e o que só ele muda: os participantes e a atividade.
  - Ao abrir, a conversa vira a aberta no núcleo (`definir_conversa_aberta`: o WS 63 leva o `conversa_id`, e os avisos dela ficam quietos). Abrir também pede o `GET /conversa/presentes`.
  - O grupo pede os participantes quando aparece na lista (o grupo recém-criado pode abrir antes) e de novo a cada WS 40 dele.
  - A conversa que sai da lista manda o `Sumiu`, e o chat fecha. O `Drop` desmarca a aberta, se outra não abriu antes.
- **`app/rust/src/telas/chat/ligacao.rs` (novo):** a parte que mexe nos componentes.
  - `abrir` embute o form no `lytConversa`, no lugar do "Selecione uma conversa.". A mesma conversa fica; outra dá lugar a ela. Também fecha o painel do grupo que for de outra conversa.
  - `fechar`; `aberto`.
  - `definir_atividade` segue o molde do `definir_sinais` da lista, para a 3.17.
  - `mostrar` e `ajustar_o_titulo`: o `max_width` do título é a largura da linha menos a pílula.
  - `texto_da_atividade` e `texto_da_presenca` usam os textos do web.
  - `abrir_o_grupo` atende o avatar e o "Participantes e anexos".
- **`app/rust/src/forms/chat/chat.rs` (novo):** os handlers `pnlAvatar_click`, `btnParticipantes_click` e `lytLinhaTitulo_resize`.
- **A lista (`telas/conversas/ligacao.rs`, `forms/conversas/conversas.json`):**
  - o clique na linha, o Enter e o Espaço (sem modificador, sem a repetição) abrem a conversa, e a direta da "Nova conversa" (`DiretaAberta`) abre também;
  - a linha da conversa aberta tem o `pnlAberta` (o fundo `item_selecionado`, como o web), guardado no `Data` do form para a linha preenchida de novo.
- **A principal (`telas/principal/ligacao.rs`):** o fim da sessão fecha o chat junto com a lista.
- **Criar grupo (`telas/criar_grupo/ligacao.rs`):** o grupo pronto fecha a janela e abre no chat.
- **Os textos (`app/locales/pt-BR.json`):** 20 novos, em pt-BR, com os do web acentuados.
  - Os modelos sem letra (`{0} {1}...`, `{0} · {1}`) ficam no `format!`, fora do catálogo.

## Como foi verificado
- **`app/rust/tests/chat.rs` (novo):** 5 testes sem janela, com o banco em memória, o servidor e o socket falsos.
  - O clique abre o grupo ao lado da lista, com a linha marcada e o núcleo sabendo qual está aberta. O cabeçalho mostra os participantes. O avatar e o "Participantes e anexos" abrem o painel. O mesmo clique não abre outro chat. Outra conversa dá lugar ao chat do grupo, e o painel do grupo fecha.
  - O Enter abre a direta: a presença (ativo, depois ausente pelo WS 60), o "nesta conversa" pelo WS 63 (o de outra conversa não conta) e quem digita e quem grava, que vencem a presença. O Espaço abre o grupo, e no grupo aparecem os nomes de quem digita.
  - As chamadas seguem as permissões (só a de voz). Na direta com bot, a pílula fica logo depois do nome, no meio da linha, sem chamadas. O título comprido termina na borda da linha e encolhe com a janela, no mesmo quadro (`update_layout`, como a plataforma). Os textos ficam no meio do cabeçalho, com e sem subtítulo.
  - A direta que a "Nova conversa" criou abre no chat.
  - O WS 40 do grupo traz os participantes de novo (o de outra conversa não pede nada). O grupo que sai da lista fecha o chat, e o fim da sessão fecha o chat da direta.
- **`app/rust/tests/criar_grupo.rs`:** o grupo criado abre no chat, com o título.
- **3 testes de unidade** do `montar_cabecalho` (`telas::chat`).
- **Provocações:**
  - sem o Enter e o Espaço na linha, o teste da direta falha ("o Enter abre");
  - o layout de antes (o `lytTextos` com `vert_center` e `auto_size`) deixa os textos de −22 a 78, fora do cabeçalho, e dois testes falham.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (136 s). Passaram 653 testes (os 645 da 2.31, os 5 de `app/rust/tests/chat.rs` e os 3 de unidade de `telas/chat/mod.rs`; o do grupo criado que abre entrou num teste que já existia), com 5 ignorados (os do servidor de desenvolvimento), e o `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".

## Decisões
- **O layout dos textos no form, sem `auto_size`:** o `lytTextos` fica `client`, o subtítulo encaixa embaixo e a linha do título ocupa o resto, com o texto no meio (`v_align`). A pílula tem altura própria, com `self_align: center`.
  - O primeiro desenho usava `vert_center` com `auto_size`, mas o Aylis só mede a altura de quem encaixa em cima, embaixo ou solto. O `lytTextos` ficava com a altura de fábrica (100), e o título ia para fora do cabeçalho.
  - O teste agora confere o bloco dos textos (dentro do cabeçalho, na altura do avatar), e não o centro do `lytTextos`, que estava sempre no meio.
- **O `max_width` do título é do código:** o `auto_size` do `Label` encolhe ao texto, mas não para na borda da linha. O título vai até onde cabe e termina em "…", com a pílula logo depois, como no web.
  - O `on_resize` da linha acerta o limite só quando ele muda.
  - Gravar a propriedade já pede outra passada do layout (`Ui::set_prop`): um `invalidate_form` explícito não fez diferença, provocado pelo teste da janela estreita, e saiu.
- **Os textos do web:**
  - "Chamada de vídeo" com acento (o web escreve "video");
  - o "..." no fim de quem digita e grava;
  - para uma pessoa a mais, o singular do Kotlin, "e outra 1 pessoa" (o web diz "outras 1 pessoas").
- **Os participantes do subtítulo:** na ordem do núcleo (pelo nome, como o Kotlin), comigo entre eles (o web e o Kotlin também).
- **Os botões das próximas etapas:**
  - as chamadas aparecem pelas regras delas, mas ficam travadas até a Etapa 6;
  - o "Pesquisar na conversa" fica travado até a Etapa 7 (FC-505);
  - o avatar da direta não faz nada por enquanto (o perfil da pessoa é da Etapa 8).
- **O painel do grupo acompanha a conversa aberta:** abrir outra conversa fecha o "Dados do grupo" de outro grupo.
- **Quem digita e quem grava** vêm pela 3.17 (os WS 4 e 5). Até lá, só o `definir_atividade`, que os testes usam.

## Pendências / próximos passos
- 👤 Numa janela de verdade: o cabeçalho com um título comprido, a pílula e as cores dos textos do subtítulo.
- O teste 👤 da 2.22 ("nesta conversa · visto por último" no cabeçalho), no fecho da Etapa 3 (TODO, linha da 3.x).
- As chamadas (Etapa 6), a pesquisa (FC-505, Etapa 7), o perfil pelo avatar da direta (Etapa 8) e o "Quem precisa confirmar" sem os bots (7.19).
- O doc 05 é recontado no fecho da Etapa 3, como no da Etapa 2.
- Próximo: 3.3, o `MensagensRepositorio` e a lista de mensagens no `lytMensagens` (com a `VirtualList` da IR-01).

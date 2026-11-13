# 2026-11-13 · 26 · Etapa 3.6: a mensagem oculta

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.6 (a bolha, o clique e o teclado, e o teste do WS 3); FC-304; MSG-16
- **Branch:** `iron`
- **Commits:** `6e27be2` (a bolha, o teste e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
Até a 3.5, a mensagem oculta (`excluida_em` preenchido) aparecia na bolha de texto com o marcador "Mensagem oculta" em itálico. O web (`components/BolhaExcluida.vue`) e o Kotlin (`BolhaOculta`, em `feature/chat/Bolhas.kt`) dão a ela uma bolha própria:
- o ícone e "Mensagem oculta" em itálico, sem o texto;
- o clique revela o conteúdo original, ainda marcado como oculto, e outro clique oculta de novo;
- no web, o Enter e o Espaço com o foco também, e a dica diz o que o clique faz.

Quem oculta em outro lugar troca a bolha daqui pelo WS 3. A sincronização já tratava isso desde a Etapa 1: o WS 3 pede o `GET /mensagem/status`, que traz o `excluida_em`, e o banco avisa a lista.

## O que foi feito
- **`app/themes/conversa-claro.json`:** os estilos `Panel.bolha_oculta_outro` e `Panel.bolha_oculta_propria`:
  - o fundo da bolha de cada lado;
  - a borda tracejada (`border_style: dashed`) em `icone_discreto` ou `primaria`;
  - cantos de 12, como o `rounded-xl` do web;
  - com o foco, a borda de 2 px em `primaria`.
  
  Sem cor nova (`docs/design/cores.md` §7.8).
- **`app/forms/chat/chat.json`:** no modelo da linha da `lstMensagens`, a bolha da oculta de cada lado (`pnlOcultaOutro`, `pnlOcultaPropria`), com:
  - o "Mensagem oculta" pequeno (10, itálico) do conteúdo revelado (`lblRevelada*`);
  - o conteúdo revelado num `Markdown` (`mdRevelada*`), sem seleção nem clique: o clique é da bolha;
  - a linha da oculta fechada (`lytOculta*`), com o ícone `eye-off` e "Mensagem oculta" em itálico;
  - `can_focus`, `tab_stop`, o cursor de mão e a dica "Clique para ver o conteúdo".
- **`app/locales/pt-BR.json`:** "Clique para ver o conteúdo" e "Clique para ocultar o conteúdo", os textos do web.
- **O código gerado:** `aylis-tool generate`, com `app/code-sync.json` e `app/rust/generated/*`; depois, `cargo fmt -p conversa`.
- **`app/rust/src/telas/chat/mod.rs`:** `partes_do_conteudo`, as partes da mensagem oculta ou não. A `partes_da_bolha` continua dando só o marcador para a oculta, e a revelada usa as do conteúdo.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - o `preencher_a_bolha` escolhe uma das quatro bolhas, pelo tipo e pelo lado, e recebe se a oculta está revelada;
  - a largura da oculta fechada é a do ícone com o rótulo; a da revelada, a maior entre o cabeçalho e o texto (`preencher_o_texto`, o mesmo da bolha de texto);
  - fechada, o `Markdown` do conteúdo fica vazio;
  - o clique, o Enter e o Espaço sem modificador alternam (`alternar_a_oculta`, `teclado_na_oculta`). A linha é preenchida de novo e medida de novo (`invalidate_sizes`).
- **`app/rust/src/forms/chat/chat.rs`:** `Data.reveladas`, os ids das ocultas reveladas enquanto o chat está aberto. O `on_bind` passa adiante se a mensagem está ali.

## Como foi verificado
- **`telas::chat`:** o teste das partes ganhou a oculta revelada (o texto; a imagem com a legenda).
- **`app/rust/tests/mensagens_do_chat.rs`, `ocultar_em_outro_lugar_troca_a_bolha_pelo_ws_3_e_o_clique_revela`:** duas mensagens fixas no servidor falso, uma do Bruno e uma minha.
  - O socket falso manda o WS 3 da do Bruno, e o servidor falso responde o `GET /mensagem/status` com o `excluida_em`. A bolha vira a da oculta, do lado dele; a minha fica como está.
  - Fechada:
    - "Mensagem oculta" sai desenhado em itálico, e o texto não sai;
    - a borda é tracejada, e o rótulo cabe na bolha;
    - a dica é "Clique para ver o conteúdo".
  - O clique no meio da bolha revela "segredo do Bruno", com o "Mensagem oculta" menor em cima. A bolha e a linha dela crescem, e a linha de baixo não fica por cima. A dica passa a "Clique para ocultar o conteúdo".
  - Com a lista refeita (`VirtualList::refresh`), a revelada continua revelada.
  - Com o foco na bolha, o Enter oculta de novo (a altura volta, e o texto some), e o Espaço revela.
- **7 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - a linha sem a medida nova;
  - o `on_bind` sem a revelada;
  - sem o Espaço;
  - o tema sem o tracejado;
  - a fechada com o conteúdo à mostra;
  - a largura sem o ícone;
  - sem a bolha da oculta.
  
  A primeira passou na primeira rodada: o teste só olhava a altura da bolha. Sem a medida nova, a bolha cresce, mas a linha fica com a altura antiga e a de baixo a cobre. O teste passou a conferir a linha, e a provocação foi pega.
- **O aviso "evento adiado":** na primeira versão, a linha era preenchida dentro do `with_form`. Com o form ocupado, o evento que isso dispara na lista esperava, e o Aylis avisava. Agora o `with_form` só alterna e devolve a mensagem, e o preenchimento vem depois, fora dele. O teste não deixa mais o aviso.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (140 s).
  - Passaram 680 testes, 1 a mais que os 679 da 3.5, e ficaram 5 ignorados (os do servidor de desenvolvimento).
  - O `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".

## Decisões
- **O visual no form e no tema:** duas bolhas a mais no modelo da linha e dois estilos tracejados no tema, sem desenho próprio (regra "Visual no form").
- **O ícone `eye-off`:** o do web é o "proibido" (um círculo cortado), que o Aylis não tem. O "olho cortado" é o `VisibilityOff` do Kotlin.
- **O fundo cheio:** o web pinta o fundo da bolha translúcido. A paleta não tem a bolha com transparência; o fundo cheio é o do Kotlin, e a borda tracejada já diferencia a oculta.
- **Sem seleção no conteúdo revelado:** como no web (`select-none`), o clique em qualquer ponto da bolha alterna. O Copiar chega com o menu da 7.10, e a 7.2 não dá menu à oculta.
- **A revelada vale enquanto o chat está aberto:** fica no `Data` do form, que cai com ele, como o estado do componente no web. Com outra conversa, todas voltam a fechadas.
- **O "sem menu e sem reações" e a citação:**
  - o menu da 7.2 já exclui a oculta;
  - as reações (7.3) e a citação (7.7) ganharam a linha da oculta no `TODO.md`;
  - a galeria do visualizador (Etapa 4) já está "sem ocultas".

## Pendências / próximos passos
- **3.8 (hora e remetente):** a oculta do outro no grupo também mostra o nome, e a oculta, a hora.
- **3.11 (status de entrega):** a oculta também mostra os vistos (o `MensagemStatus` do web).
- **O conteúdo revelado** mostra só o texto e os marcadores. A imagem, o anexo e a votação revelados chegam com as bolhas deles (Etapa 4 e 7.15).
- Próximo: 3.7, a bolha de chamada.

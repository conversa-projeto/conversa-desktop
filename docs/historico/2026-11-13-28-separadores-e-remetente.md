# 2026-11-13 · 28 · Etapa 3.8: os separadores de dia, o remetente e a hora

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.8 (os rótulos do dia, o nome no grupo e a hora local, e o teste); FC-306; MSG-02
- **Branch:** `iron`
- **Commits:** a preencher (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
Até a 3.7, as bolhas vinham uma atrás da outra, sem o dia, sem quem mandou e sem a hora. O web (`components/MessageList.vue` e `MessageBubble.vue`) e o Kotlin (`montarItensChat` e `rotuloDia` em `core/model/Chat.kt`; o `FORMATO_DIA` em `feature/chat/ChatTela.kt`) mostram:
- um separador antes da primeira mensagem de cada dia;
- o nome de quem mandou, no grupo;
- a hora em cada bolha.

O `TODO.md` citava o `Texto.kt` do `core/model` como referência do Kotlin. Os rótulos ficam no `Chat.kt` e no `ChatTela.kt`; o `Texto.kt` não tem o dia.

## O que foi feito
- **`crates/conversa-modelo/src/chat.rs`:**
  - `arranjar_a_linha`: o arranjo de uma linha a partir do remetente e do dia dela e da anterior:
    - o dia, quando a anterior é de outro dia ou não existe;
    - o nome, só no grupo, nas dos outros, quando o remetente muda (um dia novo começa de novo);
    - o espaço a mais quando o remetente muda no mesmo dia.
  - `rotulo_dia`: "Hoje", "Ontem" ou a data, comparando as datas, não as 24 horas.
  - `formatar_dia` ("seg., 05/10/2026") e `hora_no_fuso` ("23:05"), com os formatos pt-BR fixos, sem a localidade do Windows.
- **`app/rust/src/telas/chat/mod.rs`:**
  - `arranjo_da_linha` e `hora_da_mensagem` partem da data efetiva da mensagem (o `visivel_em` da agendada, senão o `inserida`) no fuso passado: o `conversa_registro::fuso_local` na tela e um fixo nos testes;
  - o `MensagensDoChat` ganhou o `grupo`, que o `ChatViewModel` tira da lista das conversas quando abre.
- **`app/forms/chat/chat.json`, no modelo da linha:**
  - o separador, `lytDia` (40 de altura) com a pílula `pnlDia` (24 de altura, raio 12, em `separador_data`) e o `lblDia` em 12, `texto_secundario`;
  - o espaço da troca de remetente, `lytVaoRemetente` (9);
  - o nome, `lblRemetente`, em 12, peso médio, `primaria`, recuado 10, acima da bolha;
  - a hora de cada bolha (`lblHoraOutro`/`lblHoraPropria`, `lblHoraOcultaOutro`/`lblHoraOcultaPropria`, `lblHoraChamadaOutro`/`lblHoraChamadaPropria`), em 11, `hora_bolha`, alinhada à direita.
- **`app/locales/pt-BR.json`:** "Hoje" (o "Ontem" já existia).
- **O código gerado:** `aylis-tool generate`, com `app/code-sync.json` e `app/rust/generated/*`; depois, `cargo fmt -p conversa`.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - `preencher_a_linha`, o `on_bind`: o arranjo (o separador, com a pílula da largura do rótulo, o espaço e o nome) e a bolha;
  - a hora, posta por `por_a_hora`: no texto curto e na oculta fechada, ao lado do conteúdo, depois de um vão de 12, quando cabe (a margem de cima negativa sobe a hora para a linha do texto, como o `-mt` do web); senão, embaixo, à direita;
  - a bolha da chamada também ganha a hora, embaixo;
  - quando as anteriores entram, a que era a primeira é preenchida e medida de novo: ela pode perder o separador e o nome, porque a de antes dela agora é do mesmo dia;
  - **sem salto:** a lista deixa no mesmo pixel o topo da linha que encolheu, e a bolha subiria (31 px no teste: os 40 do separador menos os 9 do espaço). Fica no lugar a linha de baixo (`scroll_to_item` com a distância de antes), e a lista mantém isso enquanto mede.
- **`app/rust/src/forms/chat/chat.rs`:** o `Data` guarda o `grupo`, e o `lstMensagens_bind` chama o `preencher_a_linha`.
- **`docs/design/cores.md` §7.8:** as cores usadas (`separador_data`, `texto_secundario`, `primaria` e `hora_bolha`), sem cor nova.

## Como foi verificado
- **`conversa-modelo`:** 4 testes novos:
  - o separador na primeira de cada dia, com o mesmo dia mudando nos fusos -3, UTC e +9;
  - o nome só nas dos outros, no grupo, quando o remetente muda;
  - "Hoje", "Ontem" e a data pela data de hoje, inclusive na virada do mês e do ano;
  - a data e a hora nos formatos pt-BR, com a semana de domingo a sábado.
- **`telas::chat`:** 2 testes novos:
  - o arranjo da data efetiva no fuso, com a agendada no dia do `visivel_em`, e sem o nome na direta;
  - a hora da data efetiva.
- **`app/rust/tests/mensagens_do_chat.rs`:**
  - `o_grupo_tem_o_separador_de_dia_o_nome_quando_muda_quem_manda_e_a_hora`: seis mensagens do grupo "Projeto", de três dias (há três dias, ontem e hoje) e três pessoas, uma minha e uma de duas linhas. O esperado sai do dia local de cada uma. O teste confere:
    - o separador na primeira de cada dia, com o rótulo, a pílula no meio da linha e o rótulo cabendo nela;
    - o nome nas dos outros quando muda quem manda, acima da bolha, em `primaria` e peso médio;
    - o espaço na troca de remetente;
    - a hora de cada uma, na linha do texto curto, embaixo do comprido, e encostada no padding da direita.
  - `as_anteriores_do_mesmo_dia_tiram_o_separador_sem_a_bolha_pular`: no topo, com as anteriores falhando, a primeira tem o separador. Pelo "Tentar de novo", as 59 de antes entram, e a bolha dela não sai do pixel em nenhuma volta da tela. Sem a correção, ela subia de 156 para 125.
  - **O teste da rolagem** (`abrir_traz_as_recentes_no_fim_e_rolar_ate_o_comeco_nao_pula`) mede a bolha, não a linha (a linha que perde o separador encolhe por cima). Ele confere também que, na direta, não aparece o nome.
  - **O teste da oculta (3.6)** confere a hora na linha do rótulo, depois do vão, e a bolha terminando nela mais o padding.
- **O teste da rolagem esperava a medida da mensagem comprida.** Ele lia a altura da 994 logo que ela ficava à vista, antes de a lista medir a linha (a medida vem na fila, depois do `on_bind`). Numa das rodadas, as duas linhas ainda tinham a altura estimada ("48 contra 48"). Agora ele espera a medida.
- **15 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - sem a compensação do salto, no teste das anteriores e no da rolagem ("a mensagem 921 estava em 100 e foi para 69");
  - o separador sempre à mostra;
  - o nome sempre à mostra;
  - sem o espaço da troca de remetente;
  - a hora sempre embaixo, no teste do grupo e no da oculta;
  - a pílula sem o padding;
  - "Ontem" no lugar de "Hoje";
  - a que era a primeira sem ser preenchida de novo;
  - o `grupo` que não chega ao form, o que não vem do ViewModel e o que não vai ao `on_bind`;
  - o dia e a hora em UTC, nos testes de unidade.

  A do salto, no teste da rolagem, caiu antes, na leitura da altura da 994 (a corrida acima). Com a espera, foi pega.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (169 s).
  - Passaram 691 testes, 8 a mais que os 683 da 3.7, e ficaram 5 ignorados (os do servidor de desenvolvimento).
  - Os avisos "evento adiado" da `lstMensagens` continuam só no binário do chat (25; eram 29 na 3.7), sem aviso novo.

## Decisões
- **"Hoje", "Ontem" e "seg., 05/10/2026", como o `TODO.md` e o Kotlin.** O web mostra a data com o dia da semana, sem o "Hoje" e o "Ontem".
- **O nome só quando muda quem manda, acima da bolha,** como o Kotlin e o `TODO.md`. O web repete o nome dentro de cada bolha dos outros. Um dia novo mostra o nome de novo, porque o separador fica entre as duas.
- **O espaço a mais na troca de remetente** (9), do web, também na direta.
- **O dia e a hora pela data efetiva**, como o Kotlin. O web usa o `inserida`; a agendada fica no dia em que aparece, o mesmo da ordem.
- **A hora na mesma cor dos dois lados** (`hora_bolha`), como no Kotlin.
- **O `grupo` vem da lista das conversas quando o chat abre.** O tipo não muda, e todo caminho até o chat passa por uma conversa da lista: o clique, a "Nova conversa" e o grupo criado (o núcleo recarrega a lista antes).
- **A primeira linha da lista sempre tem o separador**, como no web e no Kotlin. Com as anteriores, ela o perde, e a correção do salto mantém a tela parada.

## Pendências / próximos passos
- **"Hoje" depois da meia-noite:** com o chat aberto na virada do dia, os rótulos ficam como estavam até a lista refazer as linhas. Anotado no `TODO.md` (3.8).
- **A comparação visual com o web** (as capturas dos dois) fica com o responsável, como as das outras bolhas.
- **3.11 (status de entrega):** os vistos vão ao lado da hora.
- Próximo: 3.9, o envio de texto.

# 2026-11-13 · 06 · Etapa 2.18: a faixa "sem conexão em tempo real"

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-214; TODO 2.18; GER-02; W4 (doc 08)
- **Branch:** `iron`
- **Commits:** `24ad689` (o código, os testes e os docs); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
É o 18º item da Etapa 2. Até aqui, com o servidor fora do ar, o socket tentava de novo pelo *backoff* (1.14) e nada avisava: a lista ficava parada, sem dizer por quê. A regra D14 (2.17) fecha o socket de propósito, e esse fechamento não é falta de conexão.

Referências:
- **Web**, a primeira (`App.vue`, `stores/chat.ts`):
  - a faixa vermelha no alto, 5 s depois de o socket cair com a sessão aberta; some quando ele volta;
  - o texto sem acento ("Conexao em tempo real indisponivel — usando atualizacao periodica", o W4 do doc 08);
  - com o socket fora, a cada 8 s as mensagens novas e as chamadas pendentes (o `iniciarPolling`).
- **Kotlin (`reescrita`)** (`core/data` `tempoReal/ConexaoTempoReal.kt`):
  - o `semTempoReal`: deveria estar ligado e não está conectado há mais de 5 s;
  - o *polling* de 8 s só nesse período (o `atualizacaoPeriodica`);
  - o "Tentar agora" da faixa chama o `reconectarAgora`.

## O que foi feito
- **A conexão** (`crates/conversa-dados/src/conexao.rs`):
  - o `RealtimeClient` passa a ficar dentro da `ConexaoTempoReal` (o `new` o recebe; o `iniciar`, não), e o `iniciar` liga duas tarefas: a decisão do socket (a da 2.17, agora `decidir`) e a vigia do socket fora do ar;
  - o `ligado` (o socket deveria estar aberto: com sessão e fora da regra, ou com chamada), que a decisão põe a cada mudança;
  - a vigia (`vigiar_o_ar`): ligado e sem `Conectado` é "fora do ar". Depois de `ConfigDaConexao::faixa_depois` (5 s), o `sem_tempo_real` liga e a linha `WARN` "o tempo real está fora do ar: a faixa aparece" vai ao registro; a cada `ConfigDaConexao::atualizar_fora_do_ar_a_cada` (8 s), a busca numa tarefa à parte, a primeira um período depois de cair. Conectado ou desligado, a faixa sai ("o tempo real voltou: a faixa sai") e a busca para;
  - o `sem_tempo_real()` (o que a janela olha) e o `tentar_agora()` (≈ K `tentarAgora`): o `reconectar_agora` do cliente, com a linha "a faixa pediu para tentar agora"; conectado, não faz nada.
- **A sincronização** (`sincronizacao.rs`): a doc do `atualizacao_periodica` (as mensagens novas e as chamadas pendentes, que já existia desde a 1.15) diz quem chama e quando.
- **O núcleo** (`nucleo.rs`): a conexão montada com o cliente, e as duas tarefas dela na lista do núcleo.
- **A janela** (`app/forms/principal.json`, `app/themes/conversa-claro.json`, `app/locales/pt-BR.json`):
  - o `pnlSemTempoReal` no alto da janela, invisível, na cor `aviso_conexao`: o "Tentar agora" (`btnTentarAgora`) à direita, e no meio o ícone `warning` (`icoSemTempoReal`) e o texto do web acentuado (`lblSemTempoReal`), os dois em `texto_aviso_conexao`;
  - o estilo `Button.faixa` do tema: transparente, contornado e com o texto em `texto_aviso_conexao`, com o `superficie` no *hover*;
  - os dois textos no catálogo.
- **O código da tela** (`app/rust/src/telas/principal/ligacao.rs`, `app/rust/src/forms/principal.rs`): a ponte da sessão mostra e esconde a faixa pelo `sem_tempo_real`, e o `btnTentarAgora_click` chama o `tentar_agora`. O `aylis-tool generate` e o `cargo fmt -p conversa` refizeram o `generated/` e o `code-sync.json`.
- **Os docs:** o FC-214 no doc 06, o GER-02 e o CON-13 no doc 05, e o uso do `aviso_conexao` e do `texto_aviso_conexao` no `docs/design/cores.md` §7.

## Como foi verificado
- `crates/conversa-dados/tests/sem_tempo_real.rs` (novo), 4 testes pelo núcleo, com o socket falso, o servidor falso da ressincronização e os eventos do sistema falsos (a faixa depois de 600 ms, a busca a cada 200 ms; o *backoff* de 60 s nunca vence):
  - **o socket que cai:** logo depois, nenhuma busca; antes do prazo, sem faixa; depois dele, a faixa (e não antes do prazo); fora do ar, as mensagens novas e as chamadas pendentes a cada período, sem as atividades, e nada abre sozinho; o "Tentar agora" abre na hora, a faixa sai, a busca para, e uma conexão só; no registro, a linha `WARN` da faixa, a do "Tentar agora" e a da volta, uma vez cada;
  - **o "Tentar agora" com o socket conectado** não abre outra conexão nem manda nada pela de agora;
  - **o socket que volta antes do prazo** não chega a mostrar a faixa;
  - **a regra D14 e o fim da sessão:** fechado pela regra, sem faixa e sem a busca de 8 s; com a faixa à mostra, a regra que fecha a tira, e o fim da sessão também (a busca para e nada abre).
- `app/rust/tests/sem_tempo_real.rs` (novo), sem janela, com o núcleo de verdade e o socket falso: conectado, sem a faixa; o socket cai e a faixa aparece depois do prazo, com o texto acentuado e o botão; o clique no "Tentar agora" abre o socket, e a faixa some.
- Os testes de antes: o `tests/regra_d14.rs` com os tempos novos da `ConfigDaConexao`; o teste da própria conexão (2.17) com o cliente no `new`; o `textos_e_cores` com os textos e as cores da faixa.
- **As provocações** (`provocar218.js`, no rascunho da sessão): 25, com o fonte de volta (data nova e hash conferido) a cada uma:
  - **pegas (24):** na vigia, o "fora" sem olhar o ligado ou o estado, a faixa na hora, nunca, sem sair ou repetida (essa virou um laço que encheu a saída de linhas `WARN`, e o teste caiu), a busca sumida, na hora, uma vez só ou sem parar, as três linhas do registro (e a da faixa em `INFO`), o ligado que não vai e a vigia que não roda; no "Tentar agora", sem a guarda do conectado e sem o `reconectar_agora`; a busca de 8 s sem as mensagens ou sem as chamadas; os tempos que não chegam do núcleo; na janela, a ponte que não liga, a faixa ao contrário, o botão que não tenta e o form sem o handler;
  - **sobreviveu (1), equivalente:** o form com a faixa já à mostra. A ponte entrega o valor de agora ao ligar (o `mark_changed` do `Ponte::estado`) e esconde a faixa antes de a janela aparecer; o `"visible": false` do form é só o desenho do designer.
- `ferramentas\verificar.ps1`: tudo certo em 345 s (a formatação, o *clippy*, a produção sem `unwrap`, os 601 testes do workspace com os do app e o `cargo deny`). Antes, um `cargo clean` (o disco tinha 10,0 GB livres).

## Decisões
- **O "fora do ar" olha o socket que devia estar ligado**, não o `fechado_pela_regra`: o `ligado` já é falso com a regra fechando e sem sessão, e cobre também a chamada (com ela, o socket fica ligado mesmo com a pessoa longe). É o `_ligada` do Kotlin.
- **A vigia é uma tarefa à parte** da decisão do socket, como os dois `launch` do Kotlin: o estado do cliente muda a cada tentativa (conectando, aguardando), e a decisão não precisa acordar com isso.
- **A primeira busca é um período depois de cair** (o `delay` antes do laço no Kotlin): o web roda o `setInterval` o tempo todo e pula com o socket conectado, então a primeira vem em até 8 s, nunca na hora.
- **A busca de 8 s não traz as atividades**, como o web e o Kotlin; a da regra D14 (30 s) traz, porque ali o socket fica fechado por muito tempo.
- **O "Tentar agora" com o socket conectado não faz nada**: o `reconectar_agora` derrubaria o socket bom. Sem sessão ou com a regra fechando, o cliente não tem token, e ele também não faz nada.
- **A faixa é um `Panel` com `Icon`, `Label` e `Button`**, não o `Banner` do Aylis: o `Banner` não tem botão de ação, e a faixa do web é a cor cheia (o `aviso_conexao`), não o fundo claro da variante `danger`. Tudo no form e no tema, sem `paint` próprio.
- **O texto escuro** (`texto_aviso_conexao`, #410002 no claro) no lugar do branco do FMX, que reprova no contraste (`docs/design/cores.md` §7.3).
- **Os tempos ficam na `ConfigDaConexao`** (5 s e 8 s, os do web), para os testes encurtarem.

## Pendências / próximos passos
- ⚠️ 👤 O aceite do FC-214 com o servidor de desenvolvimento (`docker stop api`: a faixa em ~5 s; `docker start api`: ela some e a lista ressincroniza). O servidor é compartilhado com outras sessões, então fica para o responsável.
- 👤 Olhar a faixa na janela de verdade (o tamanho do texto, o botão e o *hover*): os testes conferem o que aparece, não o desenho.
- O tema escuro (§7.5 do `cores.md`) já tem os valores escuros do `aviso_conexao` e do `texto_aviso_conexao`.

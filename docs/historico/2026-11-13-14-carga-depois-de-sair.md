# 2026-11-13 · 14 · A resposta no ar não volta depois do "Sair da conta"

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** correção
- **Itens:** TODO 2.4 (linha nova), achado no fecho da Etapa 2 (2.31); FC-202, FC-958; AUT-05, W2
- **Branch:** `iron`
- **Commits:** (no commit seguinte)

## Contexto
No fecho da Etapa 2, o `verificar` falhou uma vez em `app/rust/tests/bandeja.rs`, no `a_dica_da_bandeja_diz_quantas_nao_lidas_e_volta_ao_nome_sem_sessao`: depois do "Sair da conta", a dica do ícone da bandeja ficou "Conversa — 3 mensagens não lidas", quando devia voltar a "Conversa". Rodando sozinho, o teste passava.

A causa: um pedido ao servidor que estava no ar quando a conta saiu gravava a resposta **depois** do `apagar_tudo`. Os pedidos da carga e da ressincronização não sabiam que a conta tinha saído:
- o `GET /conversas` do `ConversasRepositorio::atualizar` e do `SyncManager::sincronizar_conversas`;
- o `GET /usuario/contatos` do `ContatosRepositorio::atualizar`;
- as mensagens novas, com o cursor, e as relidas pelos eventos 3, 7, 8, 64 e 65.

O `apagar_tudo` limpava o banco, e a resposta atrasada punha de volta a lista, os contatos ou até o conteúdo das mensagens. O aviso do banco a levava à tela, e a dica da bandeja contava as não lidas de uma conta que já tinha saído. Isso fere a W2 e a regra de segurança da etapa: os dados da conta saem com ela (FC-958). Os dados voltavam ao disco, e o próximo login, até de outra pessoa, os acharia lá.

A presença já se protegia: ela compara o usuário antes e depois do pedido (`crates/conversa-dados/src/presenca.rs`).

**Reproduzido** por um teste novo do núcleo, que falhava sempre: a resposta do `GET /conversas` com 400 ms de atraso e o "Sair da conta" no meio.

## O que foi feito
- **A geração dos dados da conta**, no banco (`crates/conversa-banco/src/lib.rs`):
  - um contador (`RwLock<u64>`) que o `apagar_tudo` avança com a trava de escrita, antes de apagar;
  - `geracao()` lê o valor de agora: quem vai gravar a resposta de um pedido o anota **antes** de pedir;
  - `na_geracao(geracao, fazer)` grava só se a geração ainda é a anotada e devolve `None` se a conta saiu. Ele segura a trava de leitura enquanto grava, então o `apagar_tudo` espera a gravação acabar e apaga depois: as duas coisas nunca se cruzam;
  - não é reentrante: o `fazer` e os avisos do `ao_mudar` não chamam a geração (está no comentário).
- **O `no_banco_da_conta`** (`crates/conversa-dados/src/no_banco.rs`): como o `no_banco`, fora das threads do runtime, mas pelo `na_geracao`. Ele devolve `Gravacao::Feita`, `DeOutraConta` (vai ao registro como informação, sem dados) ou `Falhou`.
- **Quem grava resposta do servidor** passa a anotar a geração antes e gravar por ele:
  - `ConversasRepositorio::atualizar` (`conversas.rs`):
    - também confere o usuário antes e depois do pedido, como a presença: com o banco ou sem ele, a resposta de outra conta não vai à tela nem marca a lista como carregada;
    - com o banco, a resposta de `DeOutraConta` é jogada fora, e o banco que falha continua publicando a lista na memória (como antes).
  - `ContatosRepositorio::atualizar` (`contatos.rs`): `true` só quando gravou.
  - `SyncManager` (`sincronizacao.rs`):
    - `sincronizar_conversas`;
    - `sincronizar_mensagens_novas_travado`: anota a geração antes de ler o cursor e a passa ao `buscar_seguintes`, ao `salvar` e ao `avancar_cursor`. Se a conta saiu, a busca das conversas seguintes para, o cursor fica e não há aviso de mensagem nova;
    - `reler` (eventos 7, 8, 64 e 65) e `atualizar_status` (evento 3), com a busca do que falta e o status.
  - As gravações de ação da pessoa (fixar, arquivar, sair do grupo) ficam como estavam: elas só mudam ou tiram linhas que já existem, e com o banco apagado não trazem nada de volta.

## Como foi verificado
- **Novos testes:**
  - `crates/conversa-banco/tests/banco.rs`:
    - `a_gravacao_de_uma_geracao_anterior_ao_apagar_tudo_nao_entra`;
    - `o_apagar_tudo_espera_a_gravacao_conferida_e_apaga_depois`: uma thread grava pelo `na_geracao` com 300 ms de espera; o `apagar_tudo` espera, e no fim o banco está vazio e a gravação voltou feita.
  - `crates/conversa-dados/tests/conversas.rs`, `a_carga_no_ar_quando_a_sessao_acaba_nao_volta_ao_banco`: o `GET /conversas` com 400 ms de atraso e o "Sair da conta" no meio. No fim, nem o banco nem a tela têm a lista. Antes da correção, **falhava sempre**.
  - `crates/conversa-dados/tests/sincronizacao.rs`, `o_que_estava_no_ar_quando_a_conta_saiu_nao_volta_ao_banco`:
    - a ressincronização com três respostas lentas (800 ms) no ar: as mensagens da conversa 42, a lista e os contatos;
    - a conta sai no meio;
    - no fim, o banco não tem a lista, os contatos, a mensagem nem o cursor;
    - a conversa 50 não é pedida, e não há aviso de mensagem nova.
- **As provocações** (com o fonte de volta e o hash conferido a cada uma):
  - **o `na_geracao` que não confere:**
    - o teste da sincronização falha ("a lista voltou");
    - o das conversas continua passando, porque a conferência do usuário segura sozinha;
    - sem as duas, ele falha ("a lista voltou ao banco");
  - **só a conferência do usuário fora:** o das conversas passa, e o banco segura sozinho;
  - **o `apagar_tudo` que não avança a geração:** falham o `a_gravacao_de_uma_geracao_anterior_ao_apagar_tudo_nao_entra` e o da sincronização.
- **A estabilidade:** o teste da bandeja que falhava às vezes passou 15 vezes seguidas, e os dois novos do núcleo, 10 vezes cada.
- **`ferramentas\verificar.ps1`:** "Tudo certo" (150 s). Passaram 645 testes (os 640 da 2.30, os 4 desta correção e o do login sem token do fecho, 2.31), com 5 ignorados (os do servidor de desenvolvimento), e o `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".

## Decisões
- **A trava no próprio banco, e não um cancelamento das tarefas.** Cancelar os pedidos no ar no "Sair da conta" deixaria de fora as tarefas soltas (`spawn`) dos eventos e as que chegam no fim do caminho. A geração confere no último passo, na hora de gravar, e com a mesma trava do `apagar_tudo`, então nenhuma ordem de chegada escapa.
- **A geração, e não o usuário, no banco:** o mesmo usuário pode sair e entrar de novo enquanto um pedido está no ar. A geração muda a cada `apagar_tudo`, e o usuário, nesse caso, não.
- **A leitura fica livre:** só a gravação de resposta do servidor confere. Ler o banco depois de a conta sair não traz nada, porque ele já está vazio.

## Pendências / próximos passos
- Os repositórios das próximas etapas que gravarem resposta do servidor seguem o mesmo jeito: anotar a geração antes do pedido e gravar pelo `no_banco_da_conta`. Na Etapa 3, isso vale para as mensagens da conversa aberta, a fila de envio e o rascunho. A linha está no fecho da Etapa 3 (3.24, Segurança).

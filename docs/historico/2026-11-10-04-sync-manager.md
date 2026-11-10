# 2026-11-10 · 04 · Etapa 1.15: `SyncManager`

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.15; FC-113; doc 01 §6.7, §9.8, §10.4, §10.5, §10.10, §10.15, §11.2, §15.1; S3, S17, S47
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O núcleo já tinha o banco local (1.11), o cliente HTTP (1.8) e o tempo real (1.14), mas nada que os ligasse: o servidor não guarda fila de eventos, e o que acontece com o socket fechado se perde (§6.7). A 1.15 é a ressincronização a cada conexão e o tratamento dos eventos que mudam o banco. As referências:
- **Kotlin:** `core/data` `SyncManager.kt` e `SyncManagerTest.kt` (os 9 casos portados), `MapeadoresEntidade.kt`, e os repositórios de presença, contatos e atividades (só o que a sincronização usa);
- **Web:** `stores/chat.ts` (a reconexão e o *polling* de 8 s; o web não busca mensagens no `onopen`, por isso os passos 6 e 7 do §6.7 são recomendação, que o Kotlin e o desktop seguem);
- **Contrato:** o cursor do `/mensagens/novas` (§10.10), o status agregado (§10.5), as respostas de postagem fora do fluxo (§10.15) e o resumo de chamada que só chega pelo WS 3 (§9.8).

## O que foi feito
- **`conversa-testes/src/servidor_http.rs`:** o `ServidorHttpFalso` ganhou o `despachar` (o `Dispatcher` do `MockWebServer`): uma função escolhe a resposta pela requisição, e o que ela não responde vai para a fila de antes. A ressincronização pede seis rotas em paralelo, e a fila não diria qual resposta é de qual. Mais o `recebidas_em(método, caminho)` e um teste.
- **`conversa-rede`:**
  - `api.rs`: as rotas da sincronização (`contatos`, `contatos_presenca`, `conversas`, `mensagens(conversa, referência, prévias, seguintes)`, `mensagens_novas(desde)`, `status_mensagens(conversa, ids)` com os ids em CSV, `chamadas_pendentes`, `atividades_novas`), todas autenticadas;
  - `json.rs` e `dto/mensagem.rs`: os DTOs da mensagem (referência, postagem, confirmação, reações e os usuários delas) também viram JSON (`Serialize`, com as datas no formato do servidor), porque o banco guarda essas partes em JSON e os mesmos DTOs as leem de volta.
- **`conversa-modelo/src/presenca.rs` (novo):** `EstadoPresenca` (`ativo`, `ausente`, `offline`, pelo texto exato) e `PresencaContato` (o estado e o "visto por último").
- **`conversa-dados` (novos):**
  - `no_banco.rs`: cada acesso ao banco (síncrono, o `rusqlite`) roda no `spawn_blocking`, fora das threads da rede; a falha vai ao registro com o nome da operação, nunca com os dados;
  - `mapeadores.rs`: do DTO para a linha (conversa, mensagem com conteúdos e reações, contato), com 5 testes, entre eles o da volta: as partes em JSON leem de volta iguais pelos mesmos DTOs;
  - `presenca.rs`, `contatos.rs` e `atividades.rs`: o mínimo dos repositórios do Kotlin. A presença relê `GET /contatos/presenca` guardando a minha (a lista não a traz) e esquece quem digitava numa conversa que recebeu mensagem; os contatos trocam a cópia local; o contador da aba Atividades (nunca negativo; a falha deixa o que havia). O resto (o 60, o 63, o 4 e o 5 com a expiração, a lista de atividades) é das Etapas 2 e 8;
  - `sincronizacao.rs`: o `SyncManager`.
    - **`iniciar()`:** três tarefas, que guardam o `SyncManager` por `Weak` e são abortadas quando ele sai. A primeira ressincroniza a cada `Conectado`, também se já estava conectado ao iniciar (o `StateFlow` do Kotlin entrega o valor atual). A segunda é o *debounce* do WS 2: um canal de 1, e a busca sai 300 ms depois do último. A terceira trata os eventos. Chamar de novo não faz nada.
    - **`ressincronizar()`:** uma por vez (uma trava do tokio, a mesma da busca do WS 2 e do WS 3: S3, S47), com as seis partes juntas (`tokio::join!`): mensagens novas, conversas, presença, atividades, chamadas pendentes e contatos. Uma parte que falha não derruba as outras.
    - **Mensagens novas:** `GET /mensagens/novas?desde=<cursor>`. Para cada conversa, as mensagens depois da última salva, de 100 em 100: a página cheia busca a seguinte, até 10 páginas; o resto vem quando a conversa abre. Sem nada salvo, as 80 últimas. Depois relê a lista e avisa as conversas com mensagem nova de outra pessoa ainda não lida (`novas_de_outros`, para as notificações da Etapa 5).
    - **O cursor** é o maior `ate`, guardado como veio, e nunca volta.
    - **Os eventos:** o 3 busca o que falta (o resumo de chamada) e lembra até 200 ids fora do fluxo. Ele aplica o status só nas minhas mensagens (o agregado não pode sobrescrever o meu status nas dos outros) e o oculto em todas, e relê a lista. O 7, o 8 e o 65 releem a mensagem, só se ela está no banco. O 64 relê a postagem e a lista e avisa a resposta de outra pessoa (`respostas_de_postagem`, FC-610), não a minha. O 40 relê a lista, o 61 o contador e o 66 os contatos. Evento perdido na fila (`Lagged`) ressincroniza.
    - **O resto:** `chamadas_pendentes` (avisa a cada sincronização, mesmo com a lista igual; quem consome é o gerenciador da Etapa 6), `atualizacao_periodica()` (quem chama é a `ConexaoTempoReal`, Etapa 2) e `limpar()`.
- **`Cargo.toml` do `conversa-dados`:** o banco, o modelo, a rede, a sessão, o registro, o `serde_json` e o tokio; nos testes, o `conversa-testes`, o `time` e o relógio do tokio. As regras de dependência do doc 07 §2 continuam (teste `regras`).

## Como foi verificado
- **`conversa-dados/tests/sincronizacao.rs` (18):** o `SyncManager` com o `ServidorHttpFalso` (uma resposta por rota), o `SocketFalso` (o estado e os eventos de verdade, pelo `RealtimeClient` do `Nucleo`) e o banco na memória. No lugar do `coVerify` dos DAOs, o teste confere o que ficou gravado.
  - Os 9 do `SyncManagerTest.kt`: ressincronizar busca tudo e avança o cursor; a falha numa parte não derruba as outras; conectar sincroniza e os eventos (61, 66, 40) releem; vários WS 2 viram uma busca; o WS 3 grava o status só nas minhas e o oculto em todas; o WS 3 com id que falta busca as mensagens; a resposta de postagem é buscada uma vez só; o WS 64 avisa a resposta de outra pessoa e não a minha; o aviso das novas de outros não conta as minhas nem as lidas.
  - E 9 daqui:
    - já conectado ao iniciar ressincroniza, e cada reconexão também (iniciar duas vezes não dobra nada);
    - o 7, o 8 e o 65 releem só a mensagem que está no banco;
    - o cursor fica com uma conversa faltando e avança depois;
    - o cursor nunca volta;
    - a página cheia busca a seguinte;
    - ressincronizar de novo não duplica (o conteúdo é trocado, não somado);
    - `limpar()`;
    - a presença relida guarda a minha;
    - o contador fica se a busca falha.
  - O da 1.15, "três WS 2 seguidos → uma busca", confere também que a busca esperou a pausa.
  - Sem o relógio parado do tokio: o servidor falso é TCP de verdade, e com o relógio parado o tokio adianta o tempo quando o runtime só espera E/S, então os prazos do `reqwest` poderiam vencer no meio de uma resposta. Os testes esperam pelo que acontece, até 5 s.
  - **Estabilidade:** 6 rodadas seguidas sem falha (1,2 s cada).
- **Provocados:** 9 trechos trocados um por vez, e cada um derrubou o seu teste:
  - a pausa do *debounce* em 0;
  - o cursor avançando com conversa faltando;
  - o cursor voltando;
  - o status com outro usuário no meu lugar;
  - o fora do fluxo esquecido;
  - o aviso contando as lidas;
  - sem o `mark_changed` (já conectado não sincroniza);
  - sem a paginação;
  - o aviso da minha resposta.

  Restaurado da cópia com data nova, e o *hash* conferido igual ao original.
- **`conversa-dados/tests/sincronizacao_desenvolvimento.rs` (`--ignored`, ⚠️, uns 2 min):** no servidor de desenvolvimento, pelo TLS do app. Dois logins, `teste.android.c` (recebe) e `teste.android.b` (manda), com as senhas lidas do guia do Kotlin por um script, sem mostrar, e apagadas do ambiente no fim.
  - Com o socket da C desligado por 120 s, a B mandou 3 mensagens na direta 8, e nada chegou à C.
  - Ao religar, as 3 chegaram ao banco, uma vez cada, e outra ressincronização não mudou nada.
  - Conectada, a 4ª chegou sozinha pelo WS 2.
  - No fim, a C marcou as 4 como lidas.

  Passou (ids 1250–1253; 127 s). No lugar de "derrubar a rede", o socket desligado de propósito: o que importa é o socket fora enquanto as mensagens chegam.
- `ferramentas/verificar.ps1`: "Tudo certo". `cargo test --workspace`: 360 passaram, 5 ignorados (os de servidor de dev).

## Decisões
- **O cursor só avança quando todas as conversas da lista chegaram inteiras ao banco** (diferente do Kotlin, que grava o maior `ate` mesmo com uma busca falhando). Com o cursor adiantado, a conversa cuja busca falhou sai do `/mensagens/novas` sem as mensagens terem vindo, e só voltariam ao abrir a conversa. Ficar com o cursor custa uma busca repetida, que é idempotente (`salvar_completas` troca a linha).
- **O cursor nunca volta:** um `ate` menor que o atual, ou que não é data, não muda nada ("nunca para o futuro" do TODO: o `ate` é sempre o do servidor, nunca o relógio local).
- **Paginação até 10 páginas** de 100 (o Kotlin busca uma só): o desktop fica conectado por dias, e uma volta de suspensão longa pode ter mais de 100 mensagens numa conversa.
- **A busca do WS 3 passa pela mesma trava** da ressincronização (no Kotlin, ela corre solta): "uma busca por vez por conversa" (S3, S47).
- **`chamadas_pendentes` é um `Estado<Option<…>>` que avisa a cada sincronização** (o `alterar` avisa mesmo com a lista igual), como o `SharedFlow(replay = 1)` do Kotlin: quem chega depois vê a última, e a reconexão reavalia as pendentes (Etapa 6).
- **O `SyncManager` ainda não está no `Nucleo`:** o banco local é aberto com a sessão, e o login é da Etapa 2 (`ConfigDoNucleo` diz o mesmo). Ele é montado com o que precisa (`novo(rt, api, tempo_real, banco, usuario, config)`), e a 2.x o liga ao núcleo.

## Pendências / próximos passos
- `GET /chamadas/pendentes` → `GerenciadorChamadas::avaliar_pendentes`: ⛔ Etapa 6 (FC-700); até lá, só a busca.
- O 62 (enquetes) e o 67 (pastas), e o `recarregarAbertas` das pastas na ressincronização: Etapa 7.
- Ressincronizar ao desbloquear e retomar: a 1.18 (FC-116) liga os eventos do sistema.
- O *polling* de 8 s com o socket fora (`atualizacao_periodica`) e o token da sessão no socket: a `ConexaoTempoReal` da Etapa 2.
- O `SyncManager` no `Nucleo`, com o banco da sessão e o usuário: Etapa 2 (login).

# 2026-11-10 · 07 · Etapa 1.18: eventos do sistema

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.18; FC-116; DSK-14, DSK-24 (e a base de DSK-07, DSK-34, DSK-35, MSG-04 e PRE-02); IR-18 pelo contorno
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O desktop fica conectado o dia todo, e o computador suspende, bloqueia e troca de rede. Depois da suspensão, o socket de antes está morto mesmo parecendo aberto: só o *ping* (até 40 s) ou o *backoff* (até 30 s) o perceberiam. A 1.14 deixou o `reconectar_agora()` pronto, e a 1.15 a ressincronização a cada conexão. Faltava quem avisasse. O Iron ainda não tem o `SystemEvents` (IR-18): vai o contorno, atrás de `cfg(windows)`. Nem o web nem o Kotlin têm esses eventos (no Android, o ciclo de vida faz esse papel); a tabela das reações segue o DSK-24 do doc 05.

## O que foi feito
- **`conversa-modelo::sistema`:** `EventoDoSistema` (suspendeu, retomou, sessão bloqueada e desbloqueada, rede caiu e voltou, cada um com o nome do registro) e `Atencao` (livre, ausente, tela cheia, apresentação, não perturbe; `pode_avisar`). Ficam no modelo porque o `conversa-dados` não pode depender do `conversa-sistema` (doc 07 §2).
- **`conversa-sistema::eventos`:**
  - **A *trait*:** `EventosDoSistema` com `assinar()` (o `broadcast` do tokio, só as mudanças), `segundos_sem_entrada()`, `atencao()` e `tem_rede()`.
  - **No Windows, `EventosDoWindows`:** uma thread própria (`conversa-sistema`), com uma janela de cima invisível (fora da barra de tarefas). Ela recebe:
    - o `WM_POWERBROADCAST` (pedido também pelo `RegisterSuspendResumeNotification`);
    - o `WM_WTSSESSION_CHANGE` (`WTSRegisterSessionNotification`; o de outra sessão é ignorado);
    - os avisos de rede do `NotifyRouteChange2` e do `NotifyIpInterfaceChange`, repassados à janela por `PostMessageW`, com o número da janela como contexto e nenhum ponteiro para a memória.
  - **A rede:** a conferência sai 1 s depois do último aviso (as rotas e o DHCP chegam em rajada). Há rede quando existe rota padrão (`0.0.0.0/0` ou `::/0`) numa interface ligada que não é a de *loopback* (`GetIpForwardTable2` + `GetIfEntry2`). A rede de agora é guardada no começo, sem evento.
  - **Só as mudanças:** o bloqueio repetido não conta. A retomada vem em par (a automática e a do usuário): a segunda só conta 60 s depois, se não houve suspensão no meio.
  - **As perguntas:** a entrada pelo `GetLastInputInfo` (com a volta do contador), a atenção pelo `SHQueryUserNotificationState`.
  - **O resto:** nada de *polling* (o FMX olhava a cada 100 ms, #75). O `Drop` desliga os avisos, destrói a janela e espera a thread. Cada aviso pode falhar sozinho (`AvisosLigados`, no registro: "eventos do sistema ligados"). Nos outros sistemas, `ligar()` devolve uma fonte que nunca avisa.
  - **O pânico** não atravessa a janela (`catch_unwind`).
- **`conversa-testes::SistemaFalso`:** o *fake* (`acontecer`, `ficar_sem_entrada`, `definir_atencao`, `assinantes`). Tem um `assinar` próprio, além do da *trait*, para os testes do `conversa-dados`, que não enxerga o `conversa-sistema`.
- **`conversa-dados::sistema`:** a `ReacaoAoSistema` e o `reagir_ao_sistema(rt, eventos, tempo_real, sincronização)`:
  - retomar e a rede voltar reabrem o socket na hora;
  - o desbloqueio ressincroniza com o socket aberto e reabre fora do ar;
  - suspender, bloquear e a rede cair só vão ao registro: fechar o socket nesses casos é a regra D14 (FC-609), e a presença, o FC-215, ambos na Etapa 2;
  - a ressincronização sai numa tarefa à parte;
  - eventos perdidos na fila reabrem o socket.

  Cada evento vai ao registro com a hora da linha: `evento do sistema evento=… reacao=… socket=…`.
- **`Nucleo::ouvir_o_sistema`:** guarda a tarefa, troca a fonte se chamado de novo e aborta a tarefa quando o núcleo sai. Ainda sem o `SyncManager`, que entra no núcleo na Etapa 2: até lá, quem o tem usa o `reagir_ao_sistema`.
- **App:**
  - `conversa::ouvir_o_sistema(&nucleo)` (`app/rust/src/lib.rs`): liga e entrega ao núcleo; sem os eventos, o app segue com o *backoff* e o *ping*.
  - `main.rs` o chama depois de montar o núcleo e o larga antes de fechar o runtime.
  - O projeto não estava aberto na IDE (que tinha sido fechada): os fontes do app foram editados direto, e a junção `app/.iron/sdk` foi conferida (continua na `iron-conversa`).

## Como foi verificado
- **`conversa-sistema`:**
  - 5 testes de unidade: as transições e a tabela da atenção.
  - 6 testes com o Windows de verdade (`tests/eventos.rs`): os avisos ligados e as perguntas; o bloqueio de uma vez só e só desta sessão; a suspensão e o par da retomada; a rede depois da rajada com a conferência falsa; dois ligados separados; sair desliga a janela e fecha o canal. Nesta máquina, a rede de verdade deu "com rede".
- **`conversa-dados`:**
  - 1 teste de unidade: a tabela.
  - 8 com o *fake* e o socket falso (`tests/eventos_do_sistema.rs`, cada um começando pela captura do registro): retomar reabre mesmo aberto; a rede voltar não espera o *backoff* de 60 s; o desbloqueio aberto não reabre e fora do ar reabre; suspender, bloquear e a rede cair só no registro; sem sessão nada abre; os perdidos reabrem; ouvir de novo troca a fonte e o núcleo largado para; o canal fechado encerra a tarefa.
  - 1 no `tests/sincronizacao.rs`: o desbloqueio ressincroniza sem reabrir; retomar reabre e a conexão nova ressincroniza; o bloqueio não busca nada.
- **App:** `tests/eventos_do_sistema.rs` liga os eventos do Windows ao núcleo com o `conversa::ouvir_o_sistema`, manda à janela a suspensão e a volta, e o socket do núcleo reabre na hora; largar desliga a janela.
- **Provocados (11), cada um derrubou o seu teste e foi restaurado** (o *hash* conferido):
  - no `conversa-sistema`: a retomada repetida contando, o bloqueio de outra sessão valendo, a rede conferida sem esperar a rajada e o aviso de bloqueio não pedido;
  - no `conversa-dados`: o desbloqueio sempre reabrindo, a ressincronização que não sai, o retomar sem reabrir, o evento fora do `INFO`, os perdidos sem reabrir e o ouvir de novo sem largar a tarefa antiga;
  - no app: o núcleo sem receber os eventos.

  O evento fora do `INFO` passou na primeira vez: o teste via a linha, mas não o nível (a captura pega todos). O teste passou a exigir o `INFO`, e a provocação foi pega.
- **Total:** 25 testes novos (2 no modelo, 11 no `conversa-sistema`, 1 no `conversa-testes`, 10 no `conversa-dados` e 1 no app).
- `verificar.ps1`: "Tudo certo" (176 s). `cargo test --workspace`: 409 passaram (eram 384), 5 ignorados.

## Decisões
- **Uma thread e uma janela próprias, em vez do `on_message` do `hwnd` do form** (o contorno que o TODO sugeria): não depende do Iron nem da tela, roda fora da thread da tela, e o teste manda mensagens a ela como o Windows mandaria. É uma janela de cima (não `HWND_MESSAGE`), porque só as de cima recebem o `WM_POWERBROADCAST` do sistema.
- **A rede pela rota padrão numa interface ligada**, e não pelo `NotifyNetworkConnectivityHintChange`, que só existe a partir do Windows 10 2004 (o D4 aceita o 1809), nem pelo `INetworkListManager` (COM com eventos, bem mais código). Adaptadores virtuais sem rota padrão (Hyper-V, WSL, Docker) não contam como rede.
- **A atenção não é evento:** o Windows não avisa a mudança do `SHQueryUserNotificationState`, e quem precisa (o toast e o som, Etapa 5) pergunta na hora. O "não perturbe" do Windows 11 segura os toasts por conta própria; o `QUNS_QUIET_TIME` é o das horas de silêncio.
- **Os tipos no `conversa-modelo` e a *trait* no `conversa-sistema`**, como pede o TODO. A presença da Etapa 2 (segundos sem entrada, no `conversa-dados`) vai precisar perguntar à *trait*. Fica para ela decidir entre mover a *trait* para o modelo e receber a pergunta como função.

## Pendências / próximos passos
- **👤 à mão, pelo responsável:** Win+L e desbloquear, suspender e voltar, desligar o Wi-Fi ou o cabo e ligar de novo, ficar parado. Cada evento aparece no registro com a hora ("evento do sistema"), e o "reconectar agora" do tempo real logo depois nos que reabrem. Win+L e suspender travam a sessão de quem roda.
- **Etapa 2:** o `SyncManager` no `Nucleo` passa a ir para o `reagir_ao_sistema`; a regra D14 (FC-609) fecha o socket ao bloquear, ao suspender e depois de 10 min sem entrada; a presença (FC-215) usa os segundos sem entrada e o bloqueio.
- **Etapa 5:** o toast e o som perguntam a `atencao()` (FC-614).

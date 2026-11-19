# 2026-11-15 · 50 · Etapa 6.11: as chamadas pendentes

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código, testes e documentação
- **Itens:** `TODO.md` 6.11 (e a linha da 1.15 que ficou ⛔); FC-710; CHA-08; E1 (o contorno da S44)
- **Branch:** `lote/2026-11-15-r6-a`
- **Commits:** `0a75b41` (o wip com o rascunho do registro e a linha do índice da 6.7), `0abf458` (o wip com o código, antes do desligamento) e `ad53894` (a verificação, as provocações, o registro e o índice; o rascunho do registro no `0a75b41` era só texto)

## Contexto
A sincronização (1.15, registro `2026-11-10-04`) já buscava o `GET /chamadas/pendentes` e guardava a lista num `Estado` (o `SyncManager::chamadas_pendentes`, o `SharedFlow(replay = 1)` do Kotlin), que avisa a cada busca:
- ao conectar e ao reconectar (o `ressincronizar` de cada `Conectado`);
- ao voltar da suspensão e ao desbloquear (o `ressincronizar` da 1.18, ou a regra D14 que reabre o socket);
- no *polling* com o socket fora do ar (`atualizacao_periodica`, a cada 8 s) e com o socket fechado pela regra D14 (`atualizacao_com_o_socket_fechado`, a cada 30 s).

O gerenciador (6.2, registro `2026-11-15-41`) já tinha o `avaliar_pendentes`: a pendente com mais de 25 s vira perdida **sem recusar** (o web e o Kotlin recusam; o desktop não, para não cortar o toque do celular: E1, o contorno da S44), e a nova toca. Faltava ligar uma coisa à outra: a linha da 1.15 ficou ⛔ esperando o gerenciador. A 6.7 (registro `2026-11-15-49`) pôs a pessoa longe: com ela longe, a pendente nova não toca nem recusa.

## O que foi feito
- **`crates/conversa-chamada/src/gerenciador.rs`:**
  - a `PecasDaChamada` ganhou, no fim, o `pendentes` (um `watch::Receiver<Option<Vec<ChamadaPendente>>>`); o `do_nucleo` assina o `chamadas_pendentes` da sincronização do núcleo (sem banco não há sincronização, e o `watch` fica sem quem mande);
  - uma tarefa que vive com o gerenciador (no `Vida`, abortada com ele) leva cada lista ao `avaliar_pendentes`, numa tarefa à parte, como o `collect { launch { avaliarPendentes(it) } }` do Kotlin. A lista de agora também conta ao nascer (o `replay = 1`), e o `None` do fim da sessão não faz nada;
  - os comentários do módulo, do `Vida` e do `avaliar_pendentes` dizem de onde vêm as listas.
- **Nada mudou nas regras:** a idade continua a do Kotlin (`agora − criado_em > 25 s`: com 25 s exatos, ainda toca); a pendente sem `criado_em` toca; a repetida, a que já toca e a lembrada não tocam de novo; com a pessoa longe, a nova não toca nem recusa e não fica lembrada (toca na volta, se ainda tiver até 25 s).
- **Nenhuma rota nova** no `api.rs` (o `chamadas_pendentes` é da 1.15).

## Como foi verificado
- **`crates/conversa-chamada/tests/pendentes.rs` (novo, 11, no tempo pausado):**
  - a lista da sincronização chega sozinha, e a pendente nova toca (um `dados` só);
  - a mesma lista de novo (o `Estado` avisa a cada busca) não toca duas vezes;
  - com 25 s, ainda toca; com 25 s e 1 ms, vira perdida sem `dados` e sem `recusar`, e nem a próxima busca nem o 51 atrasado tocam (o 51 da chamada lembrada só lê os dados para ver se foi um "Chamar de novo", 6.2);
  - a idade conta da hora de criação no servidor (30 s antes: perdida; 10 s antes: toca);
  - a pendente sem a hora de criação toca;
  - suspenso, a lista não toca; voltando em 10 s, a próxima toca; voltando em 40 s, não toca nem recusa, e o 51 atrasado também não;
  - a lista de antes de o gerenciador nascer também conta;
  - a lista sem a chamada que toca e o `None` do fim da sessão não param o toque;
  - sem o gerenciador, ninguém ouve a lista (a tarefa acaba com ele).
- **`crates/conversa-chamada/tests/comum/mod.rs`:** a cena ganhou o `pendentes` (o `Estado` da sincronização, falso), o `montar_com_pendentes` e o `sincronizou`.
- **`app/rust/tests/chamada_recebida.rs` (+2), com o núcleo, o banco em memória e o servidor falso:**
  - a ressincronização que acha a pendente de 5 s abre a janela da recebida e toca, sem o 51 e sem recusar;
  - a de 40 s não abre, não toca, não busca os dados e não recusa, e o 51 atrasado dela também não toca.
- `cargo fmt`; `cargo clippy -p <crate> --all-targets -- -D warnings` e a regra de produção no `conversa-chamada` e no `conversa`; os testes dos dois; `cargo test -p conversa` no fim do bloco (608 passaram e 38 são ignorados, as fotos e os de servidor de verdade). Depois do desligamento de 2026-11-15, tudo de novo em 2026-11-17, com o `target` sem os executáveis de teste.
- **Provocações: 10 de 11 pegas** (o `provocar-lote.ps1`, cada uma restaurada):
  - **no `pendentes.rs`:**
    - a lista que nunca chega ao `avaliar_pendentes`;
    - o `>=` no lugar do `>` (os 25 s exatos);
    - o limite de 35 s;
    - a perdida sem ficar lembrada (o 51 atrasado tocava);
    - a tarefa das pendentes fora do `Vida` (ela ficava viva sem o gerenciador);
    - a pendente sem a hora tratada como antiga;
    - a idade contada ao contrário;
    - a pessoa longe ignorada;
  - **no `chamada_recebida` (o app):** o `do_nucleo` sem as pendentes da sincronização (nem a de 5 s abria, e o 51 atrasado da de 40 s tocava);
  - **no `sem_tempo_real` (`conversa-dados`):** o *polling* com o socket fora do ar sem as pendentes.
  - **Escapou 1:** tirar do `avaliar_pendentes` a guarda da chamada que já toca (`chamada_id == Some(pendente.id)`). É uma troca equivalente: o `recebida` confere o mesmo logo no começo (o 51 repetido, 6.9) e não faz nada. A guarda fica, como no Kotlin, para não chegar ao `recebida`.
- **O *doctest* do `conversa` (0 testes)** caiu duas vezes na verificação: o `rustdoc` roda depois de o cargo soltar a trava do `target` comum, e o `libconversa_dados` da vez tinha sido refeito por outro lote no meio (E0463, "extern location does not exist"). Nas tentativas seguintes, sozinho: a primeira caiu do mesmo jeito, e a segunda passou (`test result: ok`, 0 testes).
- ⚠️ 👤 **Não feito (toca como chamada real e pede o computador suspenso pelo responsável):** ligar com o desktop suspenso e retomar em 10 s (toca) e em 40 s (não toca, não manda `recusar` e aparece como perdida quando o servidor marcar). As duas idades estão nos testes com o relógio controlado; a linha fica `[ ]` no `TODO.md`.

## Decisões
- **O gerenciador ouve a sincronização, e não o contrário.** O `conversa-dados` não conhece o `conversa-chamada` (doc 07 §2): o `Estado` da sincronização é a fonte, e o gerenciador o assina, como no Kotlin.
- **Uma tarefa por lista, como o Kotlin.** A avaliação espera os dados da chamada pela rede; a lista seguinte não espera a anterior. A repetida não duplica: a chamada já está aberta (`chamada_id`) antes de a primeira esperar.
- **A lista de agora conta ao nascer.** O gerenciador do app nasce antes do login, mas, se nascer depois da primeira busca, a pendente ainda toca (se tiver até 25 s).
- **A lista não para o que toca.** Quem para é o 52, o 53/54 com o meu id, os 45 s ou a pessoa que sai; a lista que não traz a chamada pode ser só uma busca antes de o servidor gravar.

## Pendências / próximos passos
- **O ⚠️ 👤 da suspensão** (6.11): avisar o responsável antes, porque toca como chamada real.
- **S44** no servidor (o desktop continua sem recusar a pendente antiga).
- **Para quem junta as branches:** a `PecasDaChamada` ganhou o `pendentes` no fim (depois do `pessoa_longe` da 6.7), e a cena dos testes do `conversa-chamada` mudou junto.

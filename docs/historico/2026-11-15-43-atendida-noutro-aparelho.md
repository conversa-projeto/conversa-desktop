# 2026-11-15 · 43 · Etapa 6.10: atendida ou recusada em outro aparelho

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código (testes) e documentação
- **Itens:** `TODO.md` 6.10; FC-709; CHA-07; S48 (contorno); S62 (nova)
- **Branch:** `lote/2026-11-15-r5-b`
- **Commits:** `9bc5bad` (os testes, o registro e a S62; a regra veio no `b109708`, 6.2); as marcas no `TODO.md` no commit seguinte

## Contexto
O servidor manda o WS 53 (recusou) e o WS 54 (entrou) também a quem recusou ou atendeu, em todas as conexões dele (`src/chamadas.ts:195-197` e `:210-212` do servidor): é assim que os outros aparelhos da mesma conta param de tocar. O web faz o mesmo (`src/stores/call.ts:1950-1990` em `361716d`: o 53 e o 54 com o meu id em `recebendo`, fora do `atendendoAqui`, param de tocar e soltam a mídia), e o Kotlin também (`GerenciadorChamadas.kt`). No desktop, o atender passa logo a `Conectando`, que faz o papel do `atendendoAqui`.

A regra veio com o porte do gerenciador (`recusou` e `entrou`, em `crates/conversa-chamada/src/gerenciador.rs`, registro `2026-11-15-41`). Com o meu id enquanto toca (ou com os dados a caminho), o desktop:
- para de tocar e volta a `Inativo`;
- não manda nada ao servidor;
- não abre o microfone nem a câmera e não publica (S48: a publicação daqui derrubaria a do aparelho que atendeu).

Este bloco prova a regra e registra o que falta no servidor.

## O que foi feito
- **`crates/conversa-chamada/tests/outro_aparelho.rs` (novo, 7):** os testes da regra.
- **`docs/auditoria-2026-11/08-pendencias-servidor.md`:** a **S62** 🆕. O 53 e o 54 a mim mesmo não dizem de qual aparelho vieram. O desktop decide pela fase: tocando, é outro aparelho; em `Conectando`, é o eco do meu `entrar`. Os dois aparelhos atendendo quase juntos ficam os dois na chamada. O pedido: o `dispositivo_id` no 53 e no 54, e o 409 no segundo `entrar` do mesmo usuário.

## Como foi verificado
- **Os testes, com o relógio pausado e os falsos:**
  - o 54 com o meu id numa chamada de vídeo tocando: o estado volta ao padrão; só o `dados 20` foi ao servidor; nada de `abrir` nem de `publicar`; o toque parou; os toasts e as janelas fecharam; a regra D14 volta a valer;
  - o 53 com o meu id: o mesmo;
  - com os dados a caminho, o 54 para antes de tocar, e os dados que chegam depois não tocam (a geração mudou);
  - depois, os 45 s não recusam, e o 51 repetido não toca;
  - o 53 e o 54 com o meu id de **outra** chamada não param a que toca;
  - o 54 do meu próprio `entrar` (em `Conectando`) não derruba, e na chamada ativa o 53 e o 54 com o meu id não mudam nada;
  - chamando, o 53 e o 54 com o meu id não mexem na chamada que fiz.
- `cargo fmt -p conversa-chamada`; `cargo clippy -p conversa-chamada --all-targets -- -D warnings`; a regra de produção; `cargo test -p conversa-chamada`; `cargo test -p conversa` no fim do bloco.
- **Provocações (8 de 8 pegas):** o 54 com o meu id sem parar; o 53 com o meu id sem parar; a atendida em outro aparelho sem ficar lembrada (o 51 repetido tocaria de novo); o eco do meu `entrar` derrubando o `Conectando`; o 53 e o 54 com o meu id de outra chamada parando a que toca (duas); publicar ao parar (o jeito do web, que publica enquanto toca); recusar no servidor ao parar.
- ⚠️ **O teste com a mesma conta no web e no desktop** (atender no web para o toque do desktop) **não foi feito**: toca como chamada real, e o desktop ainda não toca nem tem a janela da recebida (6.7). Fica `[ ]` com 👤 no `TODO.md`.

## Decisões
- A regra olha a fase, não o aparelho (o servidor não diz qual foi, S62). O `Recebendo` conta mesmo antes dos dados chegarem: o 54 que chega enquanto os dados vêm já para.
- A chamada atendida em outro aparelho fica lembrada (`encerrar(true)`): o 51 atrasado dela não toca de novo.

## Pendências / próximos passos
- S62 no servidor.
- 👤 O teste com a mesma conta no web e no desktop, depois da 6.7 (⚠️ avisar o responsável antes: toca como chamada real).

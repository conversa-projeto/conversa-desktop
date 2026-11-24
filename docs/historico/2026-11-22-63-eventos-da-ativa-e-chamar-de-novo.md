# 2026-11-22 · 63 · Etapas 6.13 e 6.20: os eventos da chamada ativa e o "Chamar de novo"

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** testes e documentação
- **Itens:** `TODO.md` 6.13 e 6.20; FC-712, FC-724; CHA-10, CHA-25
- **Branch:** `lote/2026-11-22-r7-a`
- **Commits:** `fcafef3` (os testes e o registro; o rascunho dos dois testes do `conversa-chamada` já estava no `wip` `8e50d7c`); as marcas no `TODO.md` no commit seguinte

## Contexto
**6.13, os eventos da chamada ativa** (doc 01 §9.2 e §9.4). O gerenciador da 6.2 (registro `2026-11-15-41`) já tratava cada um:
- **54** de quem entra: na ativa, sincroniza com retentativas (o `sincronizar_com_retentativas`, que assina quem "Entrou" pela mídia); chamando, fica ativa;
- **55**: solta quem saiu (o `desconectar` da mídia), lê os dados (`GET /chamada/dados`) e, sem mais ninguém "Entrou", sai (`POST /chamada/sair`). O servidor não manda o 52 nesse caso (S11);
- **53** do outro numa 1:1 ativa: lê os dados e, sem ninguém com quem falar, sai;
- **52**: encerra aqui, sem avisar o servidor;
- **o monitor**: a cada 4 s (`INTERVALO_MONITOR`), só chamando ou na ativa, lê os dados e confere se acabou.

Os testes da 6.2 cobriam esses eventos na recebida atendida, com a mídia falsa no papel da mídia de verdade. Até a 6.4 (o ADR 0004 continua proposto), a chamada que o app tem é a de quem liga, **sem a mídia** (a 6.6, registro `2026-11-22-61`). O pedido da rodada 7: um teste por evento, no relógio controlado, nessa chamada.

**6.20, o "Chamar de novo"** (doc 01 §9.14, doc 02 §4.3; K `GerenciadorChamadas.kt` `chamadoDeNovo`). O 51 de uma chamada que este computador já recusou ou deixou passar lê os dados e toca se o meu status voltou a pendente, com o `recusou_em` preenchido e a chamada em andamento. A encerrada pelo 52 nem consulta. O gerenciador da 6.2 já fazia isso (`chamado_de_novo`, e a lista `finalizadas` das encerradas pelo 52), e os 3 testes do Kotlin estão no `crates/conversa-chamada/tests/gerenciador.rs` desde então, com os mesmos nomes:
- `chamar_de_novo_51_depois_de_recusar_toca_de_novo_quando_o_servidor_diz_que_fui_chamado_outra_vez`;
- `_51_repetido_depois_de_recusar_sem_recusa_registrada_no_servidor_nao_toca`;
- `chamar_de_novo_numa_chamada_que_ja_acabou_nao_toca`.

Faltavam os outros jeitos de a chamada ficar para trás (a que tocou 45 s sem ninguém, a pendente velha da 6.11, a encerrada pelo 52) e o caminho da tela.

## O que foi feito
Nenhuma linha de código de produção: o comportamento já existia. Os testes novos provam cada caminho, e as provocações provam que os testes pegam.

### 6.13: `crates/conversa-chamada/tests/eventos_da_ativa.rs` (novo, 8)
No tempo pausado do `tokio`, na chamada que liguei sem a mídia (a mídia falsa com o `ausente` e sem nada aberto), atendida pelo 54:
- **o 54** de um terceiro: `sincronizar [8, 9]`, sem nenhuma ida ao servidor além dos dados;
- **o 55 do único outro:** o `GET /chamada/dados`, o `desconectar 8` e um `sair 10`; a chamada volta ao `Inativo`;
- **o 55 em grupo, com alguém que "Entrou":** só solta quem saiu (`desconectar 9`), e a chamada continua;
- **o 55 em grupo, sem mais ninguém que "Entrou"** (o terceiro ainda pendente, tocando): sai (S11);
- **o 53 do outro numa 1:1 ativa:** sai, e nada toca;
- **o 52 na ativa:** encerra sem nada ao servidor, e a regra D14 volta (`ativa() == Some(false)`);
- **o monitor:** na ativa, uma leitura dos dados a cada 4 s (3 em 12 s); depois do 52, nenhuma em 60 s;
- **sem chamada e tocando:** 60 s sem chamada não vão ao servidor; tocando, só os dados do 51 até os 45 s, e depois do "Recusar", só o `recusar`.

### 6.20: `crates/conversa-chamada/tests/chamar_de_novo.rs` (novo, 5)
- **a que tocou 45 s sem ninguém** (o `recusar 20 nao_atendeu`) e foi chamada de novo: toca;
- **a pendente velha** (mais de 25 s, perdida sem recusar, 6.11) e chamada de novo: toca;
- **a encerrada pelo 52:** o 51 seguinte nem faz o `GET /chamada/dados`;
- **a que acabou no servidor** (sem o 52 aqui), com o meu status de "chamado de novo": uma leitura dos dados só, a do "Chamar de novo"; a chamada nem abre para ler outra vez. Veio da provocação 11, abaixo;
- **chamada de novo e recusada outra vez:** um `recusar` por vez que tocou, mesmo com dois cliques.

### A tela (`app/rust/tests`)
- **`iniciar_chamada.rs` (6.13, +2):** com o núcleo, o socket falso e o servidor HTTP falso:
  - na 1:1 atendida, o 55 do Bruno com os dados dizendo que ele saiu: o `GET /chamada/dados`, **um** `POST /chamada/sair {"id":10}`, e a janela de "chamando" fecha;
  - o 52 na ativa fecha a janela sem nenhum `POST`.
- **`chamada_recebida.rs` (6.20, +2):**
  - recusada pela janela, a mesma chamada volta pelo 51 com os dados do "Chamar de novo": a janela abre de novo e toca, e o `recusar` fica um só;
  - o 51 repetido sem o "Chamar de novo" (o servidor ainda diz que recusei): lê os dados e não abre nem toca.

## Como foi verificado
- `cargo fmt`; os dois `clippy` do `conversa-chamada` e do `conversa`.
- `cargo test -p conversa-chamada --test eventos_da_ativa --test chamar_de_novo`: 8 e 5 passam.
- `cargo test -p conversa --test iniciar_chamada --test chamada_recebida`: 15 e 19 passam.
- `cargo test -p conversa-chamada -p conversa --no-fail-fast` no fim do bloco: os 91 binários de teste passam. Os *doctests* (não há nenhum) caíram com o E0463 do target comum, nas duas rodadas (a do bloco 62 e esta); rodados sozinhos (`--doc`), passam.
- **Provocações: 12 de 12 pegas**, todas no `gerenciador.rs` (`provocar-lote.ps1`, cada uma restaurada):
  1. o monitor não lê os dados na ativa;
  2. alguém tocando segura a ativa (contra a S11);
  3. o "Chamar de novo" pede o `recusou_em` vazio;
  4. a encerrada pelo 52 consulta os dados;
  5. o 54 na ativa não sincroniza;
  6. o 55 não solta quem saiu (o `desconectar`);
  7. o 53 na ativa não confere os dados;
  8. o 52 não encerra a chamada de agora;
  9. o monitor a cada 8 s;
  10. sem ninguém "Entrou", encerra sem o `sair` (pega pela tela, `iniciar_chamada`);
  11. o "Chamar de novo" sem olhar se a chamada acabou: **passou na primeira rodada.** A conferência do `recebida` (a chamada que acabou não toca) cobre o mesmo caso, e nada tocava; a diferença era uma segunda leitura dos dados, com a chamada aberta no meio. Ganhou o teste `a_que_acabou_no_servidor_le_os_dados_uma_vez_so`, e a provocação passou a ser pega;
  12. toca com a recusa valendo (pega pela tela, `chamada_recebida`).
- **Sem foto nova:** nada à mostra mudou; as janelas são as da 6.6 e da 6.7.
- ⚠️ 👤 **Não feito (toca como chamada real):** o outro sair numa 1:1 encerra no desktop (6.13); recusar no desktop e "Chamar de novo" no web toca de novo (6.20). As linhas ficam `[ ]`.

## Decisões
- **Os testes da 6.13 na chamada de quem liga, sem a mídia.** É a chamada que o app tem até a 6.4. Os mesmos eventos com a mídia já estavam no `gerenciador.rs` (6.2), na recebida atendida.
- **O "a cada 4 s" conta as leituras dos dados**, depois das retentativas do 54 (1 s e 2 s depois), para não misturar as duas.
- **A dupla conferência do "Chamar de novo" fica.** O `chamado_de_novo` e o `recebida` olham os dois se a chamada acabou; o primeiro poupa a segunda leitura e a abertura da chamada. O teste novo prova a economia, não só o "não toca".

## Pendências / próximos passos
- **6.13 e 6.20, o ⚠️ 👤:** avisar o responsável antes; precisam de outra conta no web.
- **6.4 (a mídia):** com ela, o 54 assina de verdade, e os testes daqui continuam valendo com a mídia falsa.
- **Para quem junta as branches:** só testes e docs; nada no código de produção.

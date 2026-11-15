# 2026-11-15 · 41 · Etapa 6.2: o gerenciador de chamadas

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** `TODO.md` 6.2 (e a ligação com a 2.4 e a 2.17); FC-700; DSK-41; doc 07 §3.6, D17; S44, S48 (contornos)
- **Branch:** `lote/2026-11-15-r5-b` (lote B da rodada 5, criada da `iron` em `a285a1e`)
- **Commits:** `b109708` (o código e o registro); as marcas no `TODO.md` no commit seguinte

## Contexto
A Etapa 6 começa pela máquina de estados da chamada. O ADR 0004 (a mídia) ainda está proposto, então esta rodada faz só o que não depende da mídia:
- o `GerenciadorChamadas`, o dono único da chamada;
- a mídia, o toque, os toasts e as janelas atrás de *traits*, com os falsos;
- nada da libwebrtc nem da LiveKit é ligado ao app, e o `conversa-webrtc` fica como estava.

A referência é o Kotlin (`feature/chamada`: `GerenciadorChamadas.kt`, `EstadoChamada.kt`, `GerenciadorChamadasTest.kt`, branch `reescrita`), conferido com o `stores/call.ts` do web.

## O que foi feito
- **`crates/conversa-chamada/src/estado.rs` (novo):** o `EstadoChamada`, a fonte única. Ele leva:
  - a fase (`Inativo`, `Chamando`, `Recebendo`, `Conectando`, `Ativa`, `Encerrando`), a chamada, os dados (os participantes) e quem ligou;
  - a mídia local, o microfone, a câmera, o `ativa_desde` e o pedido de vídeo (WS 56);
  - o chat da chamada, o modo de exibição, as telas compartilhadas, quem escolhe a tela, os ponteiros e a etapa do vídeo (FC-728).
  - O `tocando()` é o "está tocando" (`Recebendo` com os dados já lidos).
  - O `resumo_para_registro()` dá a linha do registro: ids, fases e mídia, **sem nomes**.
  - O `convidados_aguardando` é o mesmo do Kotlin (6.13).
  - O `AvisoChamada` leva o que a tela mostra: "já em chamada", o microfone indisponível e a falha com o texto do servidor.
- **`crates/conversa-chamada/src/pecas.rs` (novo):** as peças que o gerenciador manda:
  - `MidiaChamada`: abrir, publicar, sincronizar, reassinar, desconectar, ligar o vídeo com as etapas, o microfone, a câmera, o `apagar_os_recursos` (o `DELETE` do WHIP e do WHEP) e o `encerrar`;
  - `ToqueChamada` (o `Toque::Recebida` e o `Toque::Chamando`), `ToastsChamada` e `JanelasChamada`;
  - `SinaisDaChamada`, o WS 57 de saída, feito pelo `RealtimeClient`.
- **`crates/conversa-chamada/src/remoto.rs` (novo):** as `ChamadasRemotas` e o `ChamadasRepositorio` sobre a `ConversaApi`. O `requisicao_de_iniciar` põe quem liga na lista, sem repetir, e tira a conversa ≤ 0. O `recusar` só manda `nao_atendeu` quando é `true`.
- **`crates/conversa-chamada/src/gerenciador.rs` (novo):** o porte do `GerenciadorChamadas.kt`.
  - **Uma coisa por vez:** tudo roda num runtime de uma thread só (`no_proprio_runtime`, a thread `conversa-chamada`), como o `limitedParallelism(1)` do Kotlin e o JavaScript do web. Cada espera da rede guarda a geração e confere, na volta, se a chamada ainda é a mesma.
  - **O trabalho da chamada** morre com ela: os tempos, o monitor de 4 s, as sincronizações e o ponteiro. O que encerra roda fora dele.
  - **A fonte única dos eventos 51–57:** o gerenciador assina o socket; a sincronização do `conversa-dados` não trata nenhum deles (o comentário dela agora diz isso).
  - **O `encerrar()` idempotente**, na ordem do doc 07 §3.6: o `DELETE` do WHIP e do WHEP, a mídia, o toque, os toasts, as janelas e, por último, o estado. A segunda vez não faz nada.
  - **O desligar** passa por `Encerrando`: apaga os recursos e solta a mídia antes, manda o `cancelar` ou o `sair` e espera até 3 s.
  - **O toque** sai do estado, em `definir`: `tocando()` → `Toque::Recebida`; `Chamando` com a chamada criada → `Toque::Chamando`; o resto para.
  - **A regra D14:** fora de `Inativo`, o `AoMudarChamadaAtiva` avisa o núcleo, só quando muda.
  - **`do_nucleo`** monta o gerenciador do app: as rotas, o socket, o usuário, a regra D14 (`ConexaoTempoReal::definir_chamada_ativa`) e o fim da sessão (`Nucleo::ligar_a_chamada`).
  - O porte inteiro do Kotlin: ligar, atender (com a publicação antes do `entrar`, FC-729, esperando no máximo 2 s), recusar, os 51–57, o pedido de vídeo de 15 s, ligar o vídeo com as etapas, o microfone, a câmera, adicionar, chamar de novo (FC-726), o chat, a tela, o ponteiro, a somente recepção e o modo de exibição.
- **`crates/conversa-chamada/src/falsos.rs` (novo):** os falsos das peças e das rotas, com um `Diario` comum na ordem (o teste do `encerrar` confere a ordem por ele) e portões para segurar uma resposta no meio.
- **`crates/conversa-rede/src/api.rs`** (na seção das chamadas): `iniciar_chamada`, `dados_chamada`, `entrar_chamada`, `recusar_chamada`, `sair_chamada`, `cancelar_chamada`, `ativar_video_chamada`, `adicionar_usuario_chamada`, `chamar_novamente` e `chat_chamada`. **`dto/chamada.rs`:** o `ChamarNovamenteRequisicao`.
- **`crates/conversa-dados/src/fim.rs`:** a `ChamadaDaSessao`, que o `Encerramento` chama logo depois de fechar o socket e antes de acabar com a sessão (o mesmo jeito dos toasts, do lote A da rodada 4). O núcleo guarda só a referência fraca (`Nucleo::ligar_a_chamada`). Os comentários da regra D14 (`conexao.rs`, `nucleo.rs`) agora dizem quem liga e desliga.
- **`testes/fixtures/`:** `chamada-acao.json` (o `{id}`), `chamada-chat.json`, `chamada-iniciada.json` e `chamada-recebida.json`, no formato do doc 01 §9, com as linhas na tabela do `desserializacao.rs`.

## Como foi verificado
- **`crates/conversa-chamada/tests/gerenciador.rs` (novo, 96):** o porte do `GerenciadorChamadasTest.kt`, no tempo pausado do `tokio`. As adaptações:
  - o 5xx sem texto do Kotlin virou o 403 com o texto da permissão, mais um teste do 500 que vira "falhou" sem detalhe;
  - os 30 s viraram 45 s;
  - a pendente antiga não recusa (espera nenhum REST);
  - o fim da sessão vem pelo gancho.
  Os testes novos do desktop:
  - o `encerrar` na ordem, e a segunda vez sem nada;
  - o 52 repetido encerra uma vez só;
  - o `DELETE` antes de soltar a mídia, e o servidor depois;
  - durante o `Encerrando`, o 51 de outra é ocupado, e o 52 encerra na hora;
  - o desligar com o `iniciar` no meio cancela a chamada que nasceu;
  - o desligar no `Conectando`, e o `entrar` que volta depois não reabre;
  - o atender que só vale tocando (nem com os dados a caminho);
  - os eventos sem chamada não abrem nada;
  - o toque acompanha o estado, e a regra D14 liga e desliga uma vez por chamada;
  - o resumo do registro sem nomes;
  - o fim da sessão lembra a chamada que tocava (o 51 atrasado só confere o "Chamar de novo").
- **`crates/conversa-chamada/tests/com_o_nucleo.rs` (novo, 6):** o `do_nucleo` sobre o núcleo de verdade, com o socket falso e o servidor HTTP falso:
  - cada rota sai com o método, o caminho, o corpo e o token do contrato, e a resposta vira o modelo;
  - o 403 volta com o texto do servidor;
  - o 51 do socket toca, o repetido não busca os dados de novo, e o recusar vai uma vez só;
  - com a chamada, a sessão bloqueada não fecha o socket, e o 52 deixa a regra fechar;
  - o "Sair da conta" acaba com a chamada antes de voltar, na ordem das peças, sem REST;
  - o 401 também acaba com a chamada.
- **`crates/conversa-chamada/tests/registro.rs` (novo, 1):** cada mudança vai ao registro como resumo, sem os nomes (num binário só dele, começando pela captura).
- **`crates/conversa-dados/tests/chamada_no_fim_da_sessao.rs` (novo, 3):** o gancho é chamado com o socket já fechado e a sessão ainda aberta, pelo "Sair da conta" e pelo 401, uma vez só; a chamada que já saiu não é chamada.
- **`src/gerenciador.rs` (2 de unidade):** os números do sinal 57 aceitam o texto, como no Kotlin; a lista das chamadas lembradas fica em 32, sem repetir.
- **`crates/conversa-rede/tests/desserializacao.rs`:** as 4 *fixtures* novas leem com o DTO delas.
- `cargo fmt -p conversa-chamada -p conversa-dados -p conversa-rede`; `cargo clippy -p conversa-chamada -p conversa-dados -p conversa-rede --all-targets -- -D warnings`; a regra de produção (`--lib --bins`, sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented`); `cargo test -p conversa-chamada -p conversa-dados -p conversa-rede`; `cargo test -p conversa` no fim do bloco.
- **Provocações (13; 12 de 13 pegas na primeira vez, 13 de 13 depois da correção):**
  - pegas: o `encerrar` sem fechar os toasts; sem fechar as janelas; sem a guarda (a segunda vez faria tudo de novo); sem avisar a regra D14 (o socket fechou com a sessão bloqueada); o `Encerramento` sem chamar a chamada (o "Sair da conta" e o 401); sem conferir a geração; os 45 s sem conferir a fase (recusaria depois de atender); o `recusar` com `PUT`; o `nao_atendeu: false` no corpo; o nome no resumo do registro; o fim da sessão sem lembrar a chamada; o `ChamarNovamenteRequisicao` com o campo errado;
  - **escapou na primeira vez:** o toque de 30 s (o do Kotlin). Os testes dos 45 s andavam `TEMPO_TOCANDO - 1 s`, e mudar a constante mudava o teste junto. Agora eles andam 44 s fixos e conferem a constante; refeita, a provocação é pega.
- Nenhum teste liga, toca, abre o microfone ou fala com o servidor de desenvolvimento.

## Decisões
- **O toque, os toasts e as janelas são mandados pelo gerenciador** (no Android, eles observam o estado). Assim, o `encerrar` tem uma ordem que dá para testar. O toque de verdade fica para a 6.7.
- **O "está tocando" da 6.7** é o `EstadoChamada::tocando()`. O gerenciador manda o `Toque::Recebida` no `definir` (`gerenciador.rs`), e a janela da recebida deve seguir o mesmo estado (o `estado()` do gerenciador). O `telas::principal::nao_perturbe::chamada_recebida(ui)` (5.10) fica como está até lá.
- **A regra do usuário longe da S44** fica para a 6.7: com a sessão bloqueada ou 10 min parado, parar de tocar sem recusar. É a janela e o toque que sabem disso; o gerenciador só toca 45 s.
- **O gerenciador não entra no `app/rust/src/main.rs` nesta rodada.** Sem a janela da recebida (6.7), ele recusaria as chamadas de verdade sozinho, aos 45 s, sem ninguém ver tocar. A 6.7 o cria com o `GerenciadorChamadas::do_nucleo` e as peças de verdade.
- **O fim da sessão pelo gancho do `Encerramento`**, sem o gerenciador vigiar o usuário (o Kotlin vigia o `usuario`). O `conversa-dados` não pode depender do `conversa-chamada`; por isso a *trait* `ChamadaDaSessao` fica nele, e o núcleo guarda só a referência fraca.
- **A pendente antiga** (mais de 25 s) vira perdida **sem** recusar, para não cortar o toque do celular (o contorno da S44). O `avaliar_pendentes` existe e está testado, mas só a 6.11 liga as pendentes da sincronização a ele.
- **Os falsos ficam no `conversa-chamada` (`pub mod falsos`)**, e não no `conversa-testes`: o `conversa-testes` não depende do `conversa-chamada`, e as telas da 6.7 vão usá-los nos testes sem janela.
- **As *fixtures* das ações da chamada** estão no formato do doc 01 §9: o `ferramentas/capturar-fixtures` só captura os GET, e nenhuma ação de chamada pode ir ao servidor de desenvolvimento nesta rodada.

## Pendências / próximos passos
- 6.4: a `MidiaChamada` de verdade (o WHIP/WHEP; o `apagar_os_recursos` é o `DELETE`).
- 6.7: a janela da recebida e o toque, a regra do usuário longe (S44), e o gerenciador no `main.rs`.
- 6.11: ligar o `SyncManager::chamadas_pendentes` ao `avaliar_pendentes`.
- Capturar as respostas das ações da chamada no servidor de desenvolvimento quando os testes com outra conta forem autorizados (⚠️ tocam como chamada real).

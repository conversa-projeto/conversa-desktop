# 2026-11-13 · 04 · Etapa 2.16: a minha presença pelo WS 63

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-215; TODO 2.16; PRE-02, DSK-34 e o uso do DSK-14; W6 (doc 08, novo)
- **Branch:** `iron`
- **Commits:** _(a preencher)_

## Contexto
É o 16º item da Etapa 2. Até aqui o desktop não mandava a minha presença: o servidor me via ativo, sem conversa, enquanto o socket estava aberto (a 2.15 só mostrava como os outros me veem). A 1.18 já trazia os eventos do sistema (bloqueio e desbloqueio da sessão, suspensão) e os segundos sem entrada (`GetLastInputInfo`), sem ninguém que os usasse.

Referências:
- **Web**, a primeira (`stores/chat.ts`, o `enviarPresenca`, o tipo 63):
  - manda `{tipo:63, ativo, conversa_id}` só quando muda (o `ultimaPresenca`);
  - 30 s sem mexer na página, vai ausente com a conversa aberta (`17c49a4`); com a aba escondida, sem a conversa (o `conversa_id: null` do servidor `331083b`);
  - manda logo depois do login do socket (`chat.ts:817-831`): é o W6 abaixo.
- **Kotlin (`reescrita`)** (`core/data` `presenca/UsoDoApp.kt`, `tempoReal/ConexaoTempoReal.kt` e os testes):
  - o `logado`: a presença só vai depois do meu WS 60, e de novo a cada login;
  - o `pausar`: com o app escondido, não mede o parado, e a volta começa em uso.
- **O servidor** (`websocket.ts:100-110,127,134`):
  - o 63 sem o usuário da conexão não faz nada: o que chega enquanto o servidor confere o token do login se perde;
  - o login põe `{ativo:true, conversa:null}` e só então manda o meu 60.

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/presenca.rs`):
  - o `TEMPO_PARADO` (30 s) e a `SituacaoDoApp`: a janela à mostra, a sessão bloqueada e a conversa aberta;
  - a `MinhaPresenca::de(situação, parado)`: ativo com a janela à mostra, a sessão desbloqueada e sem estar parado; a conversa só com a janela à mostra e a sessão desbloqueada, mesmo parado.
- **O uso do app** (`crates/conversa-dados/src/uso.rs`, novo; ≈ K `UsoDoApp.kt`):
  - a situação e o parado como `Estado`; os `definir_*` só mexem quando muda;
  - o `medir_a_entrada(fonte)` liga o laço que lê os segundos sem entrada:
    - com 30 s, parado, e lido de novo a cada 1 s (a volta aparece em até 1 s);
    - em uso, dorme até completar os 30 s;
    - com a janela escondida ou a sessão bloqueada, não lê nada e o parado volta a falso (o `pausar` do Kotlin); a mudança da situação acorda o laço;
    - o sistema que não diz os segundos conta como em uso (lido de novo a cada 30 s);
    - a fonte nova troca a antiga;
  - o `ouvir_o_bloqueio(eventos)`: o bloqueio e o desbloqueio da sessão vêm dos eventos do sistema (1.18).
- **O socket** (`crates/conversa-rede/src/tempo_real/cliente.rs`): o `RealtimeClient::conexao()`, o número da conexão aberta (a `geracao` dela), `None` sem conexão.
- **A presença** (`crates/conversa-dados/src/presenca.rs`):
  - o meu WS 60 guarda a conexão em que chegou (`logado_em`); o fim da sessão esquece;
  - o `enviar_a_minha`: a tarefa que manda o 63 quando muda a presença desejada, que é a conexão junto com a presença. Só vai com o meu 60 na conexão aberta, e a conexão nova manda de novo depois do 60 dela.
- **A sincronização** (`sincronizacao.rs`): o `enviar_a_minha_presenca(uso)`, que liga a tarefa uma vez só (a segunda chamada não liga outra, senão a presença iria em dobro); o braço do 60 passa a conexão.
- **O núcleo** (`nucleo.rs`, `lib.rs`, `sistema.rs`):
  - o `UsoDoApp` com o `ConfigDoUso` no `ConfigDoNucleo`; o envio é ligado depois do `iniciar` da sincronização;
  - o `definir_janela_visivel` vai também ao uso; o `definir_conversa_aberta` novo (para a tela da conversa, Etapa 3), o `uso()` e o `medir_a_entrada`;
  - o `ouvir_o_sistema` liga o bloqueio do uso;
  - a tabela dos eventos do `sistema.rs` diz que o bloqueio vai ao uso.
- **O app:**
  - `app/rust/src/lib.rs`: a fonte dos segundos sem entrada é o `segundos_sem_entrada` do `conversa-sistema`, por um `Weak` (o núcleo não segura a thread dos eventos depois que o `main` a solta);
  - `app/forms/principal.json`: o `on_minimize` e o `on_restore` do `frmPrincipal`;
  - `app/rust/src/forms/principal.rs`: o `form_minimize` e o `form_restore` chamam o `definir_janela_visivel`. É a primeira chamada dele no app: a recarga de 2 min da lista (2.7) também passa a parar com a janela minimizada;
  - o código gerado de novo pelo `aylis-tool generate`, e `cargo fmt -p conversa`.
- **O socket falso** (`crates/conversa-testes/src/socket_falso.rs`): o `ja_chegados()`, o que o cliente já mandou, sem esperar.
- **Os docs:**
  - o W6 no doc 08 §4 (e o histórico dele);
  - o PRE-02, o DSK-14 e o DSK-34 no doc 05; o "Como ficou" do FC-215 no doc 06.

## Como foi verificado
- `crates/conversa-dados/tests/minha_presenca.rs` (novo), 2 testes com o socket falso e o servidor falso da ressincronização:
  - **a regra do login:**
    - o 60 de outra pessoa não deixa ir; o meu 60 manda (ativo, conversa 42);
    - o meu 60 de novo e a mesma conversa não mandam nada;
    - minimizar manda (inativo, sem conversa), e trocar de conversa escondida não manda nada;
    - a queda e a volta sozinha: nada antes do 60 da conexão nova, nem minimizando nesse meio; o 60 manda a de agora;
    - ligar o envio duas vezes não manda em dobro; o fim da sessão esquece o login;
  - **pelo núcleo**, com o banco, a sessão salva, os eventos do sistema falsos e a fonte da entrada que o teste "mexe" (parado depois de 1 s): a conversa aberta, minimizar e restaurar, o parado (ausente ainda na conversa) e a volta, o Win+L (inativo e sem conversa; parado com a sessão bloqueada não muda nada) e o desbloqueio.
- 6 testes do uso com o relógio controlado (`start_paused`):
  - parado aos 30 s e a volta em até 1 s, com uma leitura por segundo parado e nenhuma no meio dos 30 s em uso;
  - escondido ou bloqueado, sem leitura, e a volta;
  - sem a fonte, ou com o sistema que não diz, nunca parado (lido de 30 em 30 s);
  - a fonte nova troca a antiga; o bloqueio pelos eventos; a conta da próxima leitura.
- 1 teste do modelo (a regra pela janela, pela sessão e pelo parado) e o número da conexão no `crates/conversa-rede/tests/tempo_real.rs`: nenhum abrindo, um diferente a cada conexão, nenhum esperando e logo depois do `desconectar`.
- `app/rust/tests/minha_presenca.rs` (novo), sem janela, com o banco em memória: nada antes do meu 60; depois dele, ativo e sem conversa; o `on_minimize` do `frmPrincipal` manda inativo, e de novo não manda nada; o `on_restore` manda ativo.
- `crates/conversa-dados/tests/eventos_do_sistema.rs`: os eventos agora têm dois assinantes (a reação do socket e o uso).
- **As provocações** (`provocar216.js`, no rascunho da sessão): 38, **todas pegas**, cada fonte de volta conferido pelo *hash* e com a data nova:
  - o modelo (4): o parado que não tira o ativo, a conversa escondida que vai, o bloqueio que não conta, a situação que começa escondida;
  - o uso (11):
    - o parado que nunca chega, o que não volta logo, a leitura sem parar em uso;
    - escondido, a leitura da entrada e o parado guardado; o sistema que não diz e para de ler;
    - a mudança que não acorda o laço, a fonte nova que não troca a antiga, o bloqueio que não bloqueia, a janela e a conversa que não mudam;
  - a presença (8): sem esperar o 60, o 60 da conexão antiga valendo na nova, o 60 de outro contando, mandar sempre, o fim da sessão que não esquece o login, e o 60, a situação e o parado que não acordam o envio;
  - a sincronização (3): o envio que nunca liga, o que liga em dobro, o 60 sem a conexão;
  - o núcleo (5): sem o envio, a janela, a conversa, o bloqueio e a fonte que não chegam ao uso;
  - o socket (2): o número sem a conexão e o mesmo número em toda conexão;
  - o app (1): a fonte que segura o sistema (a janela dos eventos não sai);
  - o form e a tela (4): sem o `on_minimize`, sem o `on_restore`, e os handlers que não avisam.

  O "60 da conexão antiga valendo na nova" escapou da primeira rodada: nada acordava a tarefa entre a conexão nova e o 60 dela. O teste ganhou o minimizar nesse meio, e a segunda rodada pegou.
- `ferramentas\verificar.ps1`: limpo (a formatação, o *clippy*, a produção sem `unwrap`, os 87 binários de teste e o `cargo deny`). Antes das provocações, um `cargo clean` (o disco tinha 6,3 GB livres).

## Decisões
- **Só depois do meu 60 nesta conexão** (o `logado` do Kotlin), e não logo depois do login, como o web: o 63 que chega enquanto o servidor confere o token se perde (W6). O 60 vem depois de o servidor pôr a conexão no usuário.
- **A conexão junto com a presença mandada:** a conexão nova manda de novo mesmo com a mesma presença, e mesmo que a queda e a volta passem rápido demais para a tarefa ver o socket fora. Por isso a tarefa não segue o estado do socket: o 60 da conexão nova é que a acorda.
- **O parado é a entrada do computador todo** (o `GetLastInputInfo` da 1.18, como pede a linha da 2.16), não só a da janela, como no web (que só ouve a página). Com a janela à mostra e a pessoa em outro programa, ela continua ativa: está no computador.
- **Escondida ou bloqueada, o parado volta a falso** e a entrada não é lida (o `pausar` do Kotlin): a presença já vai inativa, e a volta começa em uso.
- **Dois assinantes dos eventos do sistema:** a reação do socket (1.18) e o uso do app. O aviso do uso que fica para trás nos eventos tem outro texto ("ficou para trás"), para não se misturar com o da reação.
- **O sistema que não diz os segundos sem entrada** (`None`) conta como em uso: melhor aparecer ativo que ausente por erro.

## Pendências / próximos passos
- A conversa aberta: quem chama o `definir_conversa_aberta` é a tela da conversa (Etapa 3). Até lá, o 63 vai sempre sem conversa.
- Esconder na bandeja (2.19) chama o `definir_janela_visivel(false)`.
- Com várias janelas (FC-903, Etapa 9), vale a janela ativa que mostra a conversa (E4).
- O W6 no web (e, se o servidor quiser, guardar o 63 que chega antes do fim do login).
- 👤 A conferência à mão com outra conta no web: ativo, ausente 30 s depois, e o "nesta conversa" que some ao minimizar e ao Win+L (o Win+L é feito pelo responsável).

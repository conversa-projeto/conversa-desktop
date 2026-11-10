# 2026-11-10 · 01 · Etapa 1.14: `RealtimeClient`

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.14 (e a linha do *fake* do socket da 1.2, e o teste que sobrou da 1.13); FC-112; DSK-39; doc 07 D11, D14, §3.2; doc 01 §6; S46
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O núcleo já tinha o TLS (1.7), o cliente HTTP (1.8), o aviso de sessão expirada (1.9) e o endereço do servidor com o `ServidorRepositorio` (1.13), mas não tinha tempo real. As referências:
- **Kotlin:**
  - `core/network` `RealtimeClient.kt` (a geração, o *backoff*, o *ping*) e `EventoSocket.kt`;
  - `RealtimeClientTest.kt` (com o `MockWebServer` e o `webSocketUpgrade`) e `EventoSocketParserTest.kt`.
- **Web:** `stores/chat.ts` (os tipos que chegam e os que vão).
- **Contrato:** doc 01 §6 (o login sem confirmação, os tipos, os *payloads* do §6.6) e S46 (o *ping* vazio do Bun).

As regras do projeto que pesam aqui: a validação de certificado nunca é desligada, e o registro não leva token nem conteúdo.

## O que foi feito
- **`conversa-rede/src/tempo_real/evento.rs` (novo):**
  - `tipo`: as constantes do contrato (`ERRO = 0`, `LOGIN = 1`, …, `PRESENCA = 63`, …, `PASTAS_ATUALIZADAS = 67`);
  - `EventoSocket`, um caso por tipo (0, 2, 3, 4, 5, 7, 8, 9, 40, 51–57, 60–67) mais `Desconhecido { tipo, json }`;
  - `EventoSocket::ler` nunca falha: JSON quebrado, tipo novo ou campo obrigatório faltando viram `Desconhecido`. Os ids vêm em número ou em texto;
  - o 57 passa os `dados` como vieram (`acao_do_sinal` corta a ação para o registro); o 60 traz o `estado` e o `visto_em`; o 67, as `mensagens` e a `acao` (`AcaoDaPasta`);
  - `resumo()` com os textos do `resumoParaRegistro` do Kotlin, e o `Debug` do evento é esse resumo: nada do conteúdo vai ao registro por engano.
- **`conversa-rede/src/tempo_real/cliente.rs` (novo):** o `RealtimeClient`.
  - **Estado e eventos:** `EstadoConexao { Desconectado, Conectando, Conectado, Aguardando }` num `watch` (`assinar_estado`) e os eventos num `broadcast` de 256 (`assinar`).
  - **Ligar:** `conectar(token)` (o mesmo token, abrindo ou aberto, não faz nada; outro token reabre: o servidor não aceita outro login na mesma conexão), `desconectar()` e `reconectar_agora()` (para a 1.18).
  - **A conexão:** abre no `ws()` do servidor de agora, dentro do prazo da 1.7; manda o login (`{"tipo":1,"token":…}`) antes de tudo; repassa os eventos; o tipo 9 vai ao registro como aviso.
  - **Geração:** sobe a cada abertura, troca de token, desligamento e login recusado. A abertura que termina depois de substituída fecha ("obsoleta"); a mensagem que chega numa geração velha fecha a conexão; a queda de uma geração velha não reagenda nada.
  - **Nunca dois sockets:** a conexão nova espera a anterior fechar (até 4 s, `PRAZO_DO_FECHAMENTO` × 2), ou cancela a que ainda abria.
  - **Ping:** vazio, a cada `intervalo_do_ping` (20 s). Se o *pong* do anterior não voltou, a conexão cai e reconecta (morta em 20–40 s). O *pong* aos *pings* do servidor, inclusive os vazios, sai no `flush`.
  - **Backoff:** `espera_com(n, sorteio)` = `min(30 s, 1 s × 2^n)` mais até 20 % sorteados; as falhas seguidas voltam a zero ao conectar.
  - **Sessão expirada:** o tipo 0 desliga sem reconectar e avisa o `AvisoDeSessao` da 1.9; o `antes_de_tudo` registrado ali fecha o socket no 401 de qualquer rota, antes de o erro voltar.
  - **Servidor:** vigia o `ServidorRepositorio` (`watch`). Com um token, trocar o servidor reabre na hora no novo, sem esperar o *backoff*; a troca para o mesmo endereço não reabre (ver "Ocorrências").
  - **Envio:** só `enviar_presenca` (63) e `enviar_sinal` (57), que devolvem `false` sem socket aberto. O registro leva só o resumo.
  - **A costura do abridor (`AbrirSocket`):** no app, o `Tls`; nos testes, o *fake*. `ConfigTempoReal` (o intervalo do *ping*, o prazo e a função da espera) também é trocável.
  - Soltar o último `RealtimeClient` fecha o socket.
- **`conversa-rede/src/tls.rs`:** `destino_wss` (só `wss`, com host e porta; o `ws://` é `EnderecoInvalido`), usado também pelo `abrir_websocket` da 1.7; `conectar_sem_prazo` ficou `pub(crate)` para o abridor do tempo real.
- **`conversa-rede/Cargo.toml`:** `futures-util` (`sink`), o `tokio` com `macros` e `time`, e o `test-util` nos testes (o relógio parado).
- **`conversa-testes/src/socket_falso.rs` (novo):** o `SocketFalso`, um `AbrirSocket` que abre um fluxo na memória com um servidor WebSocket de verdade (o `tungstenite`) do outro lado.
  - Recusar as próximas aberturas, segurar a abertura no meio, contar as pedidas, as abertas e o máximo de abertas.
  - Cada abertura é uma `ConexaoFalsa`: o que o cliente mandou (`texto`, `fim` com o código do *close*), e o servidor manda, fecha, cai sem *close*, manda *ping* ou fica mudo (`silenciar`, a conexão morta que não fecha).
- **`conversa-dados/src/nucleo.rs`:** o `Nucleo` monta **um** `RealtimeClient` (`Nucleo::tempo_real`) sobre o `ServidorRepositorio` e o `AvisoDeSessao`. A `ConfigDoNucleo` ganhou `tempo_real` e `abrir_socket` (para os testes).
- **`testes/fixtures/eventos-socket.json` (novo):** um *payload* de cada tipo, do doc 01 §6.6, também na tabela da `desserializacao.rs`.
- **Testes:**
  - `conversa-rede/tests/evento_socket.rs` (12): os casos do `EventoSocketParserTest.kt` e um de cada tipo da *fixture*;
  - `conversa-rede/tests/tempo_real.rs` (16), com o relógio parado do tokio: o login, a reconexão quando o servidor fecha ou a conexão cai, o tipo 0, o mesmo token e outro token, desligar e soltar, a geração velha, o *ping* e o *pong*, o *backoff*, o 401, a troca de servidor, a presença e o sinal, e o abridor do app (só `wss` e o certificado autoassinado recusado);
  - `conversa-rede/tests/tempo_real_registro.rs` (1, num binário próprio: o `RegistroCapturado` não convive com outros testes em paralelo, pela *cache* de interesse do `tracing`): o registro não leva o token, o nome, o texto, o emoji nem os campos desconhecidos;
  - `conversa-rede/tests/tempo_real_desenvolvimento.rs` (1, ignorado): no servidor de desenvolvimento, com **um** login de uma conta de teste pelas variáveis de ambiente. O evento é o 66, que o `PATCH /usuario` com o **mesmo** nome manda a todas as conexões abertas: nada muda na conta, e nenhuma outra conta recebe mensagem. Os sockets são contados num abridor em volta do `Tls` do app;
  - `conversa-dados/tests/tempo_real.rs` (2): o `RealtimeClient` do `Nucleo` troca de servidor sem reiniciar e fecha o socket antes de o erro do 401 voltar.
- **`app/rust/tests/tela_de_exemplo.rs`** (pelo MCP da IDE): a contagem das tarefas do `tokio` parte das do núcleo, que agora tem o vigia do servidor.
- **`CLAUDE.md`:** as armadilhas do Windows SDK e da data do arquivo restaurado (ver "Ocorrências").

## Como foi verificado
- **`ferramentas\verificar.ps1`:** "Tudo certo" (formatação, *clippy* `-D warnings`, `cargo deny`; 335 testes, eram 301: 34 novos, e 4 ignorados, os do servidor de desenvolvimento). Na última rodada, depois do retoque do teste do vigia, falhou uma vez um teste antigo, o do registro do HTTP (1.8: faltou a primeira linha), pela mesma *cache* do `tracing` do `tempo_real_registro.rs`; ele passou nas 8 rodadas seguintes, e a correção é o registro `2026-11-10-02`.
- **No servidor de desenvolvimento:** `tempo_real_desenvolvimento` (`--ignored`) passou em 307 s, com a conta `teste.android.c` e um login só.
  - Conectou e recebeu o 66.
  - O `docker restart api` levou a "Aguardando". Houve uma tentativa ainda com a API subindo, e depois "Conectado" de novo, com o 66 chegando: 3 aberturas no total, nunca duas abertas.
  - 300 s parado: nenhuma mudança de estado, nenhuma abertura nova, e o 66 chegou.
  - Desligar fechou o socket.
- **Provocações** (cada uma reprova o teste dela; o original restaurado e conferido pelo *hash*, com a data de agora):
  1. **o vigia sem a trava do endereço:** `a_troca_para_o_mesmo_servidor_nao_reabre_o_socket` (2 aberturas);
  2. **o *pong* que não volta não derruba** (`esperando_pong` nunca fica `true`): `manda_ping_a_cada_20_s_e_o_pong_que_nao_volta_derruba_a_conexao`;
  3. **o tipo 0 tratado como evento comum:** `o_tipo_0_encerra_a_sessao_e_nao_fica_reconectando`;
  4. **as falhas seguidas não voltam a zero ao conectar:** `a_espera_entre_as_tentativas_cresce_e_volta_ao_comeco_depois_de_conectar`;
  5. **sem o vigia do servidor:** `sem_servidor_espera_e_trocar_o_servidor_reconecta_no_novo` e, no `conversa-dados`, `trocar_o_servidor_fecha_o_socket_do_anterior_e_conecta_no_novo`;
  6. **o login no registro:** `no_registro_nao_vai_o_token_nem_o_conteudo`;
  7. **o `antes_de_tudo` da sessão sem fechar o socket:** `o_401_de_qualquer_rota_fecha_o_socket_antes_de_tudo` e, no `conversa-dados`, `o_401_do_rest_fecha_o_socket_antes_de_o_erro_voltar`.

## Decisões
- **O abridor é uma costura, e o app só tem o `Tls`.** Testar o cliente sem um servidor TLS confiável pedia ou desligar a validação, ou trocar o transporte. O `SocketFalso` só existe no crate dos testes, e o abridor do app recusa o `ws://` (teste).
- **A conexão nova espera a anterior.** O critério "nunca dois sockets abertos" (D14) é testado com o máximo de abertas, então a troca não pode deixar a velha fechando em paralelo com a nova.
- **A troca para o mesmo servidor não reabre.** O vigia guarda o endereço da última abertura.
- **O `Debug` do evento é o resumo.** Um `tracing::debug!("{evento:?}")` esquecido não vaza o conteúdo.
- **Um `RealtimeClient` por `Nucleo`.** A `ConexaoTempoReal` do Kotlin (ligar o token da sessão ao socket) é da Etapa 2, com o login.

## Ocorrências
- **Corrida no vigia do servidor** (achada pela bateria inteira: `trocar_o_servidor_fecha_o_socket_do_anterior_e_conecta_no_novo`, do `conversa-dados`, falhava às vezes com "a conexão acabou antes do texto"): salvar o servidor e chamar o `conectar` logo em seguida fazia o vigia ver a troca depois e reabrir o socket. Corrigido com o endereço da última abertura. Com o relógio parado (uma thread só), o vigia roda antes de a conexão começar e a corrida não aparece; o teste `a_troca_para_o_mesmo_servidor_nao_reabre_o_socket` prova o mesmo mecanismo sem depender da sorte (o vigia vê o mesmo endereço já conectado).
- **A restauração depois de uma provocação manteve a data antiga do arquivo** (`Copy-Item` do PowerShell), e o cargo continuou usando a biblioteca compilada com a provocação: um teste "falhou sem provocação". A cópia agora é restaurada com a data de agora; a armadilha foi para o `CLAUDE.md`.
- **O Windows SDK sumiu no meio do trabalho.** Nesta máquina ele estava em `C:\Embarcadero\` (o `KitsRoot10` do registro do Windows apontava para lá), e a pasta foi apagada numa limpeza do disco. O sintoma enganava: o rustc dizia "`link.exe` not found" (no Bash, caía no `link` do Git), e o `ring` não achava o `stddef.h`. A pedido do responsável, o SDK 10.0.22621 foi reinstalado no lugar padrão, `C:\Program Files (x86)\Windows Kits\10`, só com o C++ para desktop x64 e as ferramentas de assinatura (o instalador da Microsoft guardado no cache do Windows; o registro das versões apagadas tirado antes). A armadilha foi para o `CLAUDE.md`.

## Pendências / próximos passos
- **Etapa 2:** ligar o token da sessão ao socket (a `ConexaoTempoReal`) e a presença (63) à janela.
- **1.15:** o `SyncManager` assina os eventos e ressincroniza ao conectar.
- **1.18:** chamar o `reconectar_agora` ao desbloquear, retomar e a rede voltar.
- **Etapa 6:** os sinais (57) da chamada.

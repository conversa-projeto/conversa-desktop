# 2026-11-28 · 43 · O ensaio da mídia real das chamadas, sem tela

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.4, 6.5 e 6.18 (a prova da mídia de verdade); registro `2026-11-28-01`
- **Branch:** `iron`
- **Commits:** o deste registro

## Contexto
O registro `2026-11-28-01` ligou a `MidiaWebRtc` com o `MotorLiveKit` no `main.rs`. Falta provar, contra o servidor de desenvolvimento (`https://localhost`), que o desktop abre o microfone e a câmera de verdade, publica numa chamada de vídeo e recebe a mídia do outro lado. A tela do computador está bloqueada: o ensaio não pode usar janela nem clique, e tem de usar o mesmo núcleo, a mesma mídia e o mesmo gerenciador do app.

## O que foi feito
- `app/rust/examples/ensaio_de_midia.rs` (novo), rodado com `cargo run -p conversa --example ensaio_de_midia`:
  - a entrada pelo ambiente: `CONVERSA_LOGIN`, `CONVERSA_SENHA` (nunca impressa; o token também não), `CONVERSA_PARA` (o login do outro lado), `CONVERSA_SERVIDOR` (padrão `https://localhost`), `ENSAIO_SEGUNDOS` (padrão 120) e `ENSAIO_ECOAR=1` (o registro do app também no terminal);
  - o `conversa_dados::Nucleo` com as preferências e o registro do app (com o `Sigilo`) numa pasta temporária nova, guardada no fim para o diagnóstico (o caminho sai na primeira linha), e a sessão só na memória; o TLS do sistema, com a validação ligada;
  - o login pelo `AutenticacaoRepositorio`, o outro lado pelo `GET /usuario/contatos` (o login), e a conversa direta pelo `ConversasRepositorio::obter_ou_criar_direta`;
  - a mídia montada como no `main.rs` (a `MidiaWebRtc` com o `MotorLiveKit`, o `ClienteWhipWhep` e o `ConversaApi`, e o `seguir_a_qualidade`), com duas espias que só anotam e passam adiante: o `MotorDoEnsaio` (o microfone e a câmera abriram? o estado de cada conexão pelo rótulo, e as trilhas de vídeo que chegam) e a `MidiaDoEnsaio` (o `abrir_local`, o `publicar` e o `sincronizar`, pela ponte `impl MidiaChamada for MidiaWebRtc`);
  - o `GerenciadorChamadas::do_nucleo` com o toque calado (só anota qual tocaria), sem toast, sem janela e com a `CapturaAusente`; a chamada pelo `ligar(TipoChamada::Video, …)`, como o botão do chat;
  - uma linha a cada 5 s (a fase, quem está, o microfone, a câmera, a publicação, o que chega de cada um, o toque e o socket) e os avisos do gerenciador; sai antes se a chamada acabar;
  - no fim, o `desligar` (cancela ou sai), a espera da fase voltar a inativo, o `encerrar` e o `sair_da_conta`;
  - os códigos de saída: 0 (o microfone e a câmera abriram e a publicação conectou), 1 (configuração, núcleo ou servidor), 2 (login recusado), 3 (o outro lado ou a conversa), 4 (o microfone não abriu), 5 (a câmera não abriu), 6 (a publicação falhou ou não conectou), com todos os motivos impressos.

## Como foi verificado
- `cargo build -p conversa --example ensaio_de_midia` e `cargo clippy -p conversa --example ensaio_de_midia -- -D warnings` com o `CARGO_TARGET_DIR` em `%USERPROFILE%\.aylis\target-ensaio-midia`: passam, sem aviso.
- `cargo fmt -p conversa --check`: passa.
- Com uma conta inexistente (`CONVERSA_LOGIN=ensaio.nao.existe.<n>`): `ensaio: FALHOU (código 2): o login foi recusado: Servidor 401: Usuário não encontrado!`, código 2; o TLS do `https://localhost` validou (o 401 veio do servidor); nada além do `POST /api/login` saiu; a senha não aparece no registro nem nas preferências da pasta temporária.
- O ensaio de verdade (a câmera, o microfone e a chamada que toca no web) **não foi rodado aqui**: fica com a sessão principal.

## Decisões
- Um exemplo do app, e não um crate novo: o app já depende do `conversa-webrtc` com a `nativa` e do `conversa-chamada`, e os exemplos usam as dependências de desenvolvimento (`tempfile`, `conversa-sessao`, `tracing-subscriber`).
- As espias ficam por fora (o `Motor` e a `MidiaChamada`), sem mexer na `MidiaWebRtc` nem no gerenciador: o ensaio mede o mesmo caminho do app.
- A publicação só conta como feita com o `publicar` aceito **e** a conexão `publicação` chegando a `Conectada`.

## Pendências / próximos passos
- **A câmera não abre no `MotorLiveKit`**: o `abrir_camera` da libwebrtc 0.4.0 devolve `false` sempre (TODO 6.18, `crates/conversa-webrtc/src/nativa.rs`). Até a fonte de vídeo própria, o ensaio publica só o áudio e sai com o código 5 ("a câmera não abriu").
- A `MidiaWebRtc` não conta o áudio recebido nem avisa o primeiro áudio (`audio_remoto_chegou` e `primeiro_audio_remoto` ficam no padrão; a `pre_conexao` é `false`): o que chega do outro lado aparece pela assinatura (`conectado`) e pelo vídeo (`vídeo chegando`, as trilhas contadas).
- Rodar o ensaio contra o web (sessão principal) e anotar o resultado aqui ou num registro novo.

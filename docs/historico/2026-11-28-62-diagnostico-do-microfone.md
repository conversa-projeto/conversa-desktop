# 2026-11-28 · 62 · O diagnóstico do microfone: o registro e o aviso sem som

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código | teste
- **Itens:** `TODO.md` 6.5 e 6.15; FC-704, FC-714; DSK-30 (o microfone escolhido), DSK-21 (o registro do app); defeito relatado pelo responsável na release `v0.1.0-teste.3`; registros `2026-11-28-43` e `2026-11-28-61`
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O responsável testou a `v0.1.0-teste.3` em duas máquinas: numa o microfone funcionou; na outra, não, embora o alto-falante funcione. Sem nada no registro do app sobre o microfone, não havia como saber o porquê. O pedido teve duas partes:
1. linhas no registro para diagnosticar o microfone, nos pontos certos da mídia e do gerenciador;
2. um aviso na janela da chamada quando o microfone está ligado e não chega som, e outro quando ele não abre.

## O que foi feito
- **O registro da mídia** (`crates/conversa-webrtc/src/nativa.rs`):
  - **na criação da fábrica e a cada abertura do microfone:** os dispositivos de gravação e de reprodução que o ADM vê, com o índice e o nome (`recording_device_name`/`playout_device_name` da LiveKit 0.4.0), a contagem (negativa = o ADM não iniciado, com um `warn` extra com o `is_platform_adm_active` e as referências) e se a gravação e a reprodução estão ligadas e iniciadas;
  - **o microfone escolhido nas Configurações (DSK-30) agora vai para o ADM:** antes, a chamada sempre usava o padrão de comunicação do Windows (o da libwebrtc), qualquer que fosse a escolha. O `MotorLiveKit::com_microfone_escolhido` lê a escolha a cada abertura, acha o dispositivo pelo nome (`dispositivo_pelo_nome` no `motor.rs`: o mesmo nome, sem diferença de maiúsculas, ou um contendo o outro) e chama o `set_recording_device` antes de ligar a gravação (com a gravação iniciada, o ADM do Windows recusa a troca; se estiver, o `stop_recording` vem antes). O registro diz a escolha, o índice aplicado ou a recusa, ou que o escolhido não está na lista do ADM;
  - **o resultado de cada passo:** o `set_adm_recording_enabled(true)` (ligada e iniciada depois dele), a trilha criada (o id, o estado e se está ligada), o mudo (`set_enabled` e se foi aceito) e o fechar;
  - **as estatísticas da publicação** (`Conexao::audio_enviado`, nova no `motor.rs`, com o padrão `None`): o `media-source` de áudio (o `audioLevel` e o `totalAudioEnergy`) e o `outbound-rtp` de áudio (`packetsSent`, `bytesSent`) do `get_stats` da `PeerConnection`. Só números, nunca o som.
- **A mídia** (`crates/conversa-webrtc/src/midia.rs`): o `MidiaWebRtc::audio_enviado` (só com a publicação conectada) e uma linha do resultado do `abrir_local` ("microfone aberto, câmera …" ou o `warn` de que não abriu).
- **O motor falso** (`crates/conversa-webrtc/src/falsos.rs`) passa a informar o nível: `MotorFalso::definir_audio_enviado` e `MotorFalso::captar(nivel, energia)`; a `ConexaoFalsa` da publicação devolve o que ele diz.
- **A regra no núcleo** (`crates/conversa-chamada/src/microfone.rs`, novo): a `VigiaDoMicrofone`, amostra a amostra:
  - só vigia com a chamada ativa, o microfone aberto e ligado e a publicação conectada; fora disso, o aviso some e a conta recomeça (o mudo de propósito nunca avisa);
  - sem som é a amostra em que o `totalAudioEnergy` não cresceu e o `audioLevel` ficou até `NIVEL_MINIMO` (0,0001); sem o `media-source` nas estatísticas, sem som é não ter saído pacote novo;
  - avisa depois de `SEM_SOM_POR` (5 s) seguidos sem som; a primeira amostra com som tira o aviso.
- **O gerenciador** (`crates/conversa-chamada/src/gerenciador.rs`):
  - a vigia nasce junto com o monitor (chamando ou ativa) e lê o `MidiaChamada::audio_enviado` (novo na *trait*, padrão `None`; a ponte do `webrtc.rs` converte) a cada `INTERVALO_DO_MICROFONE` (1 s);
  - a cada 5 leituras, uma linha no registro ("microfone ligado: nível …, energia …, pacotes …, bytes …"); o `warn` quando o aviso aparece e a linha quando sai;
  - o `EstadoChamada` ganhou o `microfone_sem_som` e o `microfone_falhou` (também no resumo do registro). O `microfone_falhou` liga quando atendo e o microfone não abre (antes, a chamada seguia só recebendo, sem aviso nenhum) e quando o "Ativar microfone" falha; desliga quando ele abre;
  - o mudo tira o aviso na hora e vai para o registro.
- **A janela da chamada:**
  - `app/forms/chamada/chamando.json`: o `pnlAvisoDoMicrofone` no alto, abaixo do cabeçalho, com o fundo `aviso_conexao` e o texto `texto_aviso_conexao` (os da faixa "sem conexão em tempo real"; nada de cor nova). O título `lblAvisoDoMicrofone` e a dica `lblDicaDoMicrofone`;
  - `app/rust/src/telas/chamada/chamando.rs`: o `aviso_do_microfone(estado)` só escolhe o título ("Não foi possível usar o microfone" ou "Seu microfone não está captando som"); a regra é do gerenciador;
  - `app/locales/pt-BR.json`: os três textos.
- **O app** (`app/rust/src/main.rs`): o `MotorLiveKit` com o `com_microfone_escolhido` lendo os periféricos do núcleo.
- **O ensaio** (`app/rust/examples/ensaio_de_midia.rs`): o `ENSAIO_MICROFONE` (o nome do microfone a pôr no ADM) e, na linha de 5 s, o áudio enviado e quantas leituras ficaram sem som (e a maior sequência delas).
- **A aba "Registro do app":** já tinha o "Abrir pasta" (a `%LOCALAPPDATA%\Conversa\registro`, um `AAAA-MM-DD.log` por dia) e o "Copiar diagnóstico". Não mudou.

## Como o responsável pega o registro da outra máquina
- Configurações › Registro do app › **Abrir pasta**: abre `%LOCALAPPDATA%\Conversa\registro`; o arquivo do dia é o `2026-11-28.log` (por exemplo). Mandar o arquivo.
- Ou **Copiar diagnóstico**, com o "Só avisos e erros" **desligado** (com ele ligado, só os `W`/`E` vão, e as linhas dos dispositivos e do nível são `I`).
- Para o diagnóstico: abrir o app, fazer uma ligação de uns 15 s falando e mandar o registro.

## Como foi verificado
- **Testes novos:**
  - `crates/conversa-chamada/src/microfone.rs` (unidade): o nível zero por 5 s avisa; o som que volta tira; o mudo nunca avisa e a conta recomeça; sem as estatísticas, nada; sem a fonte, valem os pacotes; o nível acima do mínimo é som;
  - `crates/conversa-chamada/tests/microfone.rs` (o gerenciador, com a mídia falsa informando o nível, no tempo pausado): 5 s sem som com o microfone ligado avisam e o som que volta tira; o mudo tira na hora e nunca avisa; sem estatísticas, nada; o microfone que não abre ao atender liga o `microfone_falhou`;
  - `crates/conversa-chamada/tests/midia_webrtc.rs`: o áudio enviado vem do `MotorFalso` pela `MidiaWebRtc` só com a publicação conectada, e o encerrar o tira;
  - `crates/conversa-webrtc/src/motor.rs`: o `dispositivo_pelo_nome`;
  - `app/rust/src/telas/chamada/chamando.rs`: o `aviso_do_microfone`;
  - `app/rust/tests/controles_da_chamada.rs` (sem janela): `o_microfone_sem_som_mostra_o_aviso_na_janela_e_o_mudo_ou_o_som_o_tiram` (o gerenciador do núcleo com a mídia falsa em silêncio: o aviso aparece depois de 5 s, o mudo o tira e, com som, não volta) e `o_aviso_do_microfone_pelo_estado_na_janela`; as fotos `chamada-microfone-sem-som.png` e `chamada-microfone-nao-abriu.png` no `fotos_dos_controles`.
- **O ensaio real** (`teste.windows.a` → `teste.web`, `https://localhost`, chamadas 15 a 18; o outro lado não atendeu e recusou):
  ```text
  I/webrtc::nativa ADM na criação da fábrica: gravação (2) [0: Microfone (USB2.0 MIC); 1: Microfone (High Definition Audio Device)]; reprodução (2) [0: Fones de ouvido (High Definition Audio Device); 1: Saída Digital (High Definition Audio Device)]; gravação ligada: false, iniciada: false; reprodução ligada: true, iniciada: false
  I/webrtc::nativa microfone: sem escolha nas Configurações; em uso o padrão de comunicação do Windows
  I/webrtc::nativa microfone: set_adm_recording_enabled(true) → gravação ligada: true, iniciada: false
  I/webrtc::nativa microfone: trilha audio0 criada (Live, ligada: true)
  I/webrtc::midia mídia local: microfone aberto, câmera aberta
  I/chamada::gerenciador microfone ligado: nível 0.0000, energia 0.000013, pacotes 179, bytes 10438 chamada=15
  I/chamada::gerenciador microfone ligado: nível 0.0018, energia 0.000022, pacotes 931, bytes 26560 chamada=15
  I/webrtc::nativa microfone: fechado (a gravação do ADM desligada)
  ```
  Com o `ENSAIO_MICROFONE` (chamadas 17 e 18):
  ```text
  I/webrtc::nativa microfone: o escolhido nas Configurações (Microfone (USB2.0 MIC)) foi aplicado ao ADM: 0: Microfone (USB2.0 MIC)
  I/webrtc::nativa microfone: o escolhido nas Configurações (Microfone (High Definition Audio Device)) foi aplicado ao ADM: 1: Microfone (High Definition Audio Device)
  ```
  A energia subiu em todas (de 0,000013 a 0,000036 em 25 s, numa sala quieta, sem falar perto do microfone), com os pacotes a ~50 por segundo. Na chamada 16, sem som em 2 de 27 leituras, no máximo 1 seguida (o aviso pede 5); na 17, 0 de 22; na 18, 2 de 12, no máximo 2 seguidas. Código de saída 0 em todas.
- **A bateria:** `cargo test --no-fail-fast -p conversa-webrtc -p conversa-chamada -p conversa`: 1.184 passaram e 1 falhou, o `rascunho.rs` (`trocar_de_conversa_e_voltar_mantem_o_rascunho_e_o_envio_o_apaga`, um aviso de digitando a mais, ora na linha 568, ora na 586), que não toca em chamada e passa sozinho (3 de 3): é intermitente com a máquina carregada, e fica como pendência; `cargo clippy -p conversa-webrtc -p conversa-chamada --all-targets`, o mesmo do `conversa-webrtc` com `--features nativa` e `cargo clippy -p conversa --all-targets`, todos com `-D warnings`; `cargo fmt --check`; `aylis-tool generate app/Conversa.aylisproj` e `cargo fmt -p conversa`. Tudo com o `CARGO_TARGET_DIR=%USERPROFILE%\.aylis\target-ensaio-midia`.

## Decisões
- **A regra no gerenciador, a tela só mostra:** a vigia é testada sem janela e sem libwebrtc; a janela só escolhe o texto pelo estado.
- **Os nomes dos aparelhos vão para o registro:** são do hardware ("Microfone (USB2.0 MIC)"), nada da pessoa, e são o que mais ajuda no diagnóstico. O nível vai só em números.
- **Uma leitura por segundo, uma linha a cada cinco:** o aviso precisa de 5 s seguidos, e o registro não enche (12 linhas por minuto de chamada).
- **Sem a escolha, fica o padrão de comunicação do Windows:** a ponte da 0.4.0 só troca o dispositivo por índice ou GUID, sem voltar ao padrão; quem tira a escolha durante a sessão segue com o posto antes até reabrir o app (fica no registro).

## Pendências / próximos passos
- **A hipótese para a outra máquina:** a chamada usava o padrão **de comunicação** do Windows, que pode ser outro microfone (desligado, ou de um fone ausente) que não o padrão. Com esta versão, o microfone escolhido nas Configurações passa a valer; o registro da outra máquina vai dizer qual é a lista, qual ficou em uso e se a energia sobe.
- O `rascunho.rs` intermitente sob carga (o `trocar_de_conversa_e_voltar_mantem_o_rascunho_e_o_envio_o_apaga`, um aviso de "digitando" a mais), sem relação com esta alteração.
- A saída de som escolhida nas Configurações ainda não vai para o ADM nas chamadas (o `set_playout_device`): fica para quando aparecer o pedido.
- Numa sala muito silenciosa, com a supressão de ruído, o nível pode ficar no mínimo por alguns segundos (o ensaio viu no máximo 2 leituras seguidas). Se o aviso aparecer à toa, subir o `SEM_SOM_POR` ou olhar só os pacotes.

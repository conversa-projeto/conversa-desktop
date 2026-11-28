# 2026-11-28 · 61 · O microfone na segunda chamada: o ADM morria com a última conexão

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** correção | teste
- **Itens:** `TODO.md` 6.5; FC-704; defeito relatado pelo responsável na release `v0.1.0-teste.2`; registros `2026-11-26-31`, `2026-11-27-A0`, `2026-11-27-E0`, `2026-11-28-43` e `2026-11-28-45`
- **Branch:** `iron`
- **Commits:** o deste registro

## Contexto
Com o app aberto, a primeira ligação funcionava e a segunda saía sem microfone ("microfone indisponível"). O pedido era achar a causa no motor ou na mídia, corrigir e provar com o ensaio real em duas chamadas no mesmo processo.

## Causa
Quando a **última `PeerConnection` do processo é solta**, a libwebrtc 0.4.0 da LiveKit **termina o ADM** da plataforma (o `Terminate`). O `AdmProxy` do `webrtc-sys` 0.3.53 não cria o ADM de novo e tem um `Init` que não faz nada, então o ADM do Windows ficava morto até o app fechar. O `recording_devices()` e o `playout_devices()` passavam de 2 para **-1** logo depois do `drop` da publicação, no `MidiaWebRtc::encerrar`. Na chamada seguinte, o `abrir_microfone` via `<= 0` e respondia "nenhum dispositivo de gravação". Pelo mesmo motivo, o som dos outros também não tocaria na segunda chamada.

As outras suspeitas foram descartadas:
- **O `set_adm_recording_enabled(false)`:** não muda a contagem. A instrumentação deu `rec_devs=2` antes e depois do `fechar_local` com a âncora, e -1 já antes dele sem ela.
- **A `MidiaWebRtc` e o gerenciador:** fecham tudo direito. Todas as conexões fecham e são soltas, e o `fechar_local` vem depois. O problema é justamente que soltar a última conexão leva o ADM junto.

O defeito apareceu com a pré-conexão, o `som` e a câmera, mas não vem deles: vale para qualquer chamada que termina com a última conexão do processo.

Como foi achado: uma linha temporária no `nativa.rs` registrou o estado do ADM em cada passo (abrir, conexão criada, antes e depois do `pc.close()`, `fechar_local`). A contagem caiu para -1 entre o `close` (ainda 2) e o `fechar_local`, ou seja, no `drop` da conexão. A linha foi retirada.

## O que foi feito
- **`crates/conversa-webrtc/src/nativa.rs`:**
  - **A âncora:** a `ANCORA`, uma `PeerConnection` vazia (sem transceptor nem ICE, que não abre porta nem fala com ninguém), nasce junto com a fábrica no `fabrica()` e nunca é fechada nem solta. Assim o ADM fica vivo do começo ao fim do processo. Se a libwebrtc recusar a âncora, sai um aviso no registro.
  - **O aviso do microfone:** o `abrir_microfone` agora separa o ADM não iniciado (`recording_devices() < 0`: "o ADM do sistema não está iniciado") da máquina sem microfone (`== 0`).
  - **A documentação:** o topo do módulo explica a âncora.
- **Testes novos no `nativa.rs`:**
  - `a_ancora_nasce_com_a_fabrica`;
  - `o_adm_sobrevive_a_ultima_conexao_da_chamada`, com `#[ignore]` porque **abre o microfone de verdade**, sem rede. Ele faz duas chamadas: em cada uma, abre o microfone, cria a publicação com a oferta, fecha, solta a conexão e chama o `fechar_local`. Depois de cada uma, confere que os dispositivos não mudaram. Comando: `cargo test -p conversa-webrtc --features nativa --lib -- --ignored o_adm`.
- **Teste novo com o motor falso:** `crates/conversa-webrtc/tests/midia.rs`, `a_segunda_chamada_abre_o_microfone_de_novo_e_o_fim_fecha_tudo`. São duas chamadas seguidas na mesma `MidiaWebRtc`, e em cada uma:
  - o microfone e a câmera abrem de novo;
  - todas as conexões fecham antes do `fechar local`;
  - as trilhas ficam vazias;
  - publica e assina como na primeira.
- **O ensaio:** `app/rust/examples/ensaio_de_midia.rs` ganhou o `ENSAIO_CHAMADAS=N`, com N chamadas seguidas no mesmo processo:
  - cada chamada é desligada de verdade e só termina quando a fase volta a inativo;
  - há uma pausa de 3 s entre elas, e o placar zera a cada uma;
  - no fim de cada chamada sai a linha "chamada k de N: microfone …, câmera …";
  - com N > 1, o código de saída mostra só se o microfone (4) e a câmera (5) abriram em todas, porque o outro lado não precisa atender. Com N = 1, nada muda.

## Como foi verificado
- **O ensaio real antes da correção** (`ENSAIO_CHAMADAS=2`, `ENSAIO_SEGUNDOS=15`, `teste.windows.a` → `teste.web`, `https://localhost`):
  ```text
  ensaio: chamada 1 de 2: microfone aberto, câmera aberto
  ensaio: chamada 2 de 2: ligando (vídeo) para o usuário 3; até 15 s
  ensaio: a chamada acabou antes do prazo
  [   0s] fase: inativo | quem: — | microfone: não abriu | câmera: não tentado (desligada) | publicação: não começou | …
  ensaio: chamada 2 de 2: microfone não abriu, câmera não tentado
  ensaio: FALHOU (código 4) em alguma das 2 chamadas
  ```
  O registro do app mostrou "microfone indisponível: nenhum dispositivo de gravação".
- **O ensaio real depois da correção** (as chamadas 13 e 14):
  ```text
  [  15s] fase: chamando (chamada 13) | quem: 1 entrou, 3 pendente | microfone: aberto | câmera: aberto | publicação: conectada | …
  ensaio: chamada 1 de 2: microfone aberto, câmera aberto
  [  15s] fase: chamando (chamada 14) | quem: 1 entrou, 3 pendente | microfone: aberto | câmera: aberto | publicação: conectada | …
  ensaio: chamada 2 de 2: microfone aberto, câmera aberto
  ensaio: OK: o microfone e a câmera abriram nas 2 chamadas
  ```
  O código de saída foi 0.
- **A provocação do teste nativo:** com a âncora tirada, o `o_adm_sobrevive_a_ultima_conexao_da_chamada` falha com "o ADM morreu com a conexão da chamada 1", `left: (-1, -1)`, `right: (2, 2)`. Com a âncora, passa. Outra tentativa mostrou que uma conexão sem trilha alguma, ao ser solta, não derruba o ADM: o teste precisa do microfone aberto e da publicação, por isso fica com `#[ignore]`.
- **A bateria:**
  - `cargo test -p conversa-webrtc -p conversa-chamada` passou;
  - `cargo test -p conversa-webrtc --features nativa --lib nativa`: 4 passaram e 1 ficou ignorado;
  - `cargo clippy -p conversa-webrtc -p conversa-chamada --all-targets -- -D warnings`, o mesmo com `--features nativa` e `cargo clippy -p conversa --examples -- -D warnings`: limpos;
  - `cargo fmt --check`: limpo.
  - Tudo foi rodado com `CARGO_TARGET_DIR=%USERPROFILE%\.aylis\target-ensaio-midia`.

## Decisões
- **A âncora, e não fabricar o ADM de novo:** a 0.4.0 não deixa iniciar o ADM de novo pela ponte (o `Init` do proxy não faz nada, e o `acquire_platform_adm` não recria um ADM que já existe). Segurar uma conexão vazia é o menor jeito de manter o ADM, e ele já era pensado para viver o processo inteiro (uma fábrica só).
- **O teste com o microfone de verdade fica fora da bateria (`#[ignore]`):** a bateria não abre o microfone. O teste com o motor falso cobre a parte da `MidiaWebRtc`.

## Pendências / próximos passos
- Conferir no app instalado, com duas ligações seguidas e o outro lado atendendo, que o som dos outros também toca na segunda (pela causa, deve tocar).
- Ao trocar a libwebrtc da LiveKit de versão, conferir se o ADM ainda morre com a última conexão (o teste `--ignored o_adm`).

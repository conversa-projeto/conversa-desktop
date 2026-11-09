# 2026-11-09 · 12 · Protótipo P4: o áudio gravado no web (WebM e Ogg com Opus) no motor de áudio do Iron

- **Fluxo:** Planejamento e documentação (cita também: Etapa 4.1 e 4.x `PlayerAudio`)
- **Tipo:** código | decisão
- **Itens:** `TODO.md` 0.8 e 4.1 (contorno da IR-07); FC-120; IR-07 (doc 09); doc 03 ANX-10
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O web grava a voz em `audio/webm` com Opus (`useAudioRecording.ts`), e o Iron não toca esse áudio: o symphonia dele não tem Opus nem o demuxer WebM (IR-07, P0). O P4 escolhe o caminho e prova a duração e a posição. A gravação do `MediaRecorder` não traz a duração (doc 03 ANX-10).

## O que foi feito
- `ferramentas/prototipo-audio/` (novo, membro do *workspace*):
  - `Cargo.toml`, com:
    - o `iron-media` pela junção `app/.iron/sdk`, só para leitura;
    - o `symphonia` 0.5 com `mkv` e `ogg`;
    - a `unsafe-libopus` 0.2;
    - o `ogg` 0.9.
  - `src/fonte.rs`: a `FonteOpus`, uma `AudioSource` do `iron-media` para Opus em WebM/Matroska ou Ogg:
    - lê o `OpusHead` (canais e *pre-skip*);
    - conta a duração pelos cabeçalhos dos pacotes;
    - busca reabrindo a leitura e pulando pacotes, com 80 ms de *pre-roll*;
    - libera o decodificador no `Drop`.
  - `src/main.rs`, com três comandos:
    - `verificar`: o `SymphoniaSource` de hoje, as durações, a decodificação, a linha do tempo dos tons e a precisão da busca;
    - `player`: pelo `AudioPlayer::open` do Iron, mudo a não ser com `--ouvir`;
    - `ogg`: passa o Opus do WebM para um Ogg pela RFC 7845.
  - `gravador/`: `servidor.mjs` (Node, só em `127.0.0.1`, nomes fixos) e `pagina.html`. A página grava como o web, com `new MediaRecorder(stream)` e `start(250)`, um tom sintético de 440, 880 e 660 Hz, sem microfone.
  - `amostras/web-chromium.webm` (47.639 bytes) e `amostras/web-chromium-remux.opus` (47.343 bytes).
  - `LEIA.md`.
- `Cargo.toml` da raiz: o protótipo entra em `members`; o `Cargo.lock` ganha as dependências novas.
- `docs/auditoria-2026-11/09-pendencias-iron.md`, na IR-07:
  - o caminho escolhido;
  - o contorno sem mexer no Iron;
  - o cuidado com o `n_frames` do `mkv`;
  - na tabela, o contorno no lugar de "nenhum".
- `TODO.md`:
  - 0.8: quatro itens marcados; o 👤 ganhou o comando;
  - 4.1: a IR-07 passa a ter contorno.
- Registro `2026-11-09-11`: o campo "Commits" preenchido (`18919d9`).

## Como foi verificado
- **Gravação**, no navegador do app (Chromium 152), pela página local:
  - saiu `audio/webm;codecs=opus`, estéreo, 48 kHz, 11 partes, sem duração no contêiner;
  - `audio/ogg;codecs=opus` não é suportado pelo Chromium.
- **`verificar`**, no WebM e no Ogg:
  - **`MediaPlayer` do Iron hoje:** "codec de áudio não suportado".
  - **Duração:** 2,940 s contados (no Ogg, o contêiner também declara 141.120 amostras); decodificado igual, em ~10 ms (~300× o tempo real).
  - **Linha do tempo:** som a partir de 0,009 s; 440,0 Hz até 1,006 s; 880,0 Hz até 2,006 s; 660,0 Hz até o fim.
  - **Busca para a frente e para trás:** erro de 0,00 ms, em ~3 ms cada; voltar a 0 dá as mesmas amostras.
- **`player`** (mudo, volume 0):
  - duração 2,940 s; posições 0,25 / 0,50 / 0,75 / 1,00 s;
  - busca para 2 s → 2,25 s;
  - `on_end` aos 1,942 s de relógio (esperado 1,940).
- **Qualidade:** `cargo clippy -p prototipo-audio --all-targets -- -D warnings` e `cargo fmt --check` limpos.
- **Licenças:** `cargo deny check licenses bans sources` limpo, com a `unsafe-libopus` e o `ogg` (BSD-3) e o `symphonia-format-mkv` (MPL-2.0).
- **Disco:** no meio do trabalho, o disco caiu a 7,9 GB livres.
  - Os caches daqui foram apagados: o `target/` da raiz (0,6 GB) e o do P3 (2,0 GB). O disco voltou a 11 GB.
  - O crescimento vinha de fora deste projeto: o `target/` de uma worktree do `tabernaculo` em uso por outra sessão, o `iron-tabernaculo`, o disco do Docker (20,6 GB) e um instalador do Visual Studio na Temp. Nada disso foi mexido.
- **Iron:** não mudou, e os testes dele não rodaram.
- ⚠️ **Nada que pareça ação real:** nenhuma mensagem e nenhuma conta usada; o microfone não foi aberto; o `player` tocou mudo.

## Decisões
- **Decodificador: `unsafe-libopus`**:
  - Rust puro, sem C nem CMake, o que serve ao wasm e ao Android do Iron;
  - sem símbolos C, então não briga com a libopus de dentro da libwebrtc no mesmo exe;
  - BSD-3.
  - O `opusic-sys` (a libopus de verdade) precisaria de CMake.
  - Fica para a IR-07 rever a manutenção do crate: ele é de 2023 e traduz a libopus 1.3.1.
- **Duração e busca pelos pacotes**, não pelo contêiner: o WebM do navegador não tem duração nem índice.
- **Contorno até a IR-07:** a própria `AudioSource` no `AudioPlayer::open`, sem o componente `MediaPlayer`. Isso tira o "sem contorno" da IR-07 no doc 09.

## Pendências / próximos passos
- 👤 Ouvir as amostras e um áudio de voz gravado no web por uma conta de teste (`player … --ouvir`).
- IR-07 no Iron (Etapa 4.1): o Opus atrás de um componente provedor, o vídeo WebM/VP9 pelo Media Foundation e a conta do `n_frames` do `mkv`. ⛔ commit no Iron com a autorização do responsável.
- O vídeo da câmera do web (`video/webm;codecs=vp9,opus`) não entrou no P4.

# Protótipo P4: o áudio gravado no web no motor de áudio do Iron

Etapa 0.8 do `TODO.md` (FC-120; IR-07 do doc 09). Programa **descartável**. Ele prova que o `audio-<ts>.webm` que o web grava (Opus num WebM, sem duração) e o mesmo Opus num Ogg tocam pelo `iron-media`, com duração, posição e busca certas, **sem mexer no Iron**. O caminho vai para a IR-07 (no Iron) ou para o contorno no app (Etapa 4, `PlayerAudio`).

## Como rodar

O protótipo é membro do *workspace* da raiz (como o P2):

```powershell
cargo run -p prototipo-audio -- verificar ferramentas\prototipo-audio\amostras\web-chromium.webm
cargo run -p prototipo-audio -- verificar ferramentas\prototipo-audio\amostras\web-chromium-remux.opus
cargo run -p prototipo-audio -- player ferramentas\prototipo-audio\amostras\web-chromium.webm            # mudo
cargo run -p prototipo-audio -- player ferramentas\prototipo-audio\amostras\web-chromium.webm --ouvir   # 👤 alto-falante
cargo run -p prototipo-audio -- ogg <entrada.webm> <saida.opus>
```

Comandos:
- **`verificar`** mostra:
  - o que o `SymphoniaSource` do Iron faz com o arquivo hoje;
  - a duração declarada pelo contêiner e a contada pelos pacotes;
  - o tempo para decodificar tudo;
  - a linha do tempo do tom de teste;
  - a precisão da busca: 250 ms antes de cada troca de tom, a troca tem de aparecer 250 ms depois, buscando para a frente e para trás.
- **`player`** toca pelo `AudioPlayer` do Iron (o motor do `MediaPlayer`). Sem `--ouvir`, toca com volume 0, sem som. Ele acompanha a posição, busca para 2 s depois de 1 s tocado e espera o `on_end`.
- **`ogg`** passa os pacotes Opus de um WebM para um Ogg (RFC 7845: `OpusHead`, `OpusTags`, granulo por página). É o contêiner que o Firefox grava.

### As amostras (`amostras/`)

`gravador/` grava como o web grava (`useAudioRecording.ts`: `new MediaRecorder(stream)` sem opções, `start(250)`), mas de um tom sintético, **sem microfone e sem mensagem**: 440 Hz, 880 Hz e 660 Hz, 1 s cada, pelo Web Audio. Para gravar de novo:

```powershell
node ferramentas\prototipo-audio\gravador\servidor.mjs
# abrir http://127.0.0.1:8765/ num Chromium e clicar em "Gravar as amostras"
```

O servidor só escuta em `127.0.0.1` e grava com nomes fixos. Sai sozinho no fim, ou depois de 3 minutos.

- `web-chromium.webm`: o `MediaRecorder` do Chromium 152 (o navegador do app Claude).
- `web-chromium-remux.opus`: o mesmo Opus, num Ogg feito pelo comando `ogg`.

O Chromium não grava Ogg (`isTypeSupported('audio/ogg;codecs=opus')` falso), e o Firefox não está instalado nesta máquina. O app Android grava AAC em `.m4a`, que o symphonia do Iron já toca.

## O caminho

| Parte | Escolha | Por quê |
|---|---|---|
| Contêiner | symphonia 0.5 com `mkv` e `ogg` | A versão do Iron: as *features* se somam à dele. O `mkv` entrega o `CodecPrivate` (o `OpusHead`) no `extra_data` |
| Opus | **`unsafe-libopus` 0.2** (libopus 1.3.1 pelo c2rust, BSD-3) | Rust puro: sem C nem CMake, o que serve ao wasm e ao Android do Iron. O `opusic-sys`/`symphonia-adapter-libopus` compila a libopus com CMake, que esta máquina não tem. **Sem símbolos C** (`#[no_mangle]`), então não briga com a libopus de dentro do binário da libwebrtc no mesmo executável |
| Duração | soma de `opus_packet_get_nb_samples` de cada pacote, menos o *pre-skip* | O WebM do `MediaRecorder` não traz a duração. Contar os pacotes não decodifica nada |
| Busca | reabre a leitura, pula pacotes inteiros até 80 ms antes do alvo, decodifica dali e descarta até o ponto exato | O `mkv` do symphonia só busca para a frente quando não há índice (*Cues*), e o WebM do navegador não tem. Os 80 ms são o *pre-roll* da RFC 7845 §4.6 |
| Saída | `AudioSource` própria no `AudioPlayer::open` do `iron-media` | O motor do `MediaPlayer` (cpal, mistura a 48 kHz, posição, `on_end`), sem mexer no Iron |

## Resultado (2026-11-09)

| Prova | Resultado |
|---|---|
| Gravação no Chromium 152 | `audio/webm;codecs=opus`, estéreo, 48 kHz, 47.639 bytes, 11 partes; **sem duração** no contêiner; *pre-skip* 0 |
| `MediaPlayer` do Iron hoje | abre o contêiner (com o `mkv` e o `ogg` ligados aqui), mas falha com "codec de áudio não suportado": falta o Opus (IR-07) |
| Duração | **2,940 s** contados pelos pacotes em 0,4 ms (com a abertura); igual ao decodificado. No Ogg, o contêiner também declara 141.120 amostras (2,940 s) |
| Decodificação | 2,940 s em ~10 ms (~300× o tempo real), em debug com as dependências otimizadas; 0 pacotes recusados |
| Linha do tempo | som a partir de 0,009 s; 440,0 Hz até 1,006 s; 880,0 Hz até 2,006 s; 660,0 Hz até o fim. Igual no WebM e no Ogg |
| Busca | para 1,756 s e depois para trás, para 0,756 s: a troca de tom aparece em 250,0 ms, **erro de 0,00 ms**; busca e 0,5 s lidos em ~3 ms. Voltar a 0 e ler tudo dá as mesmas amostras da primeira leitura |
| `AudioPlayer` do Iron (mudo) | duração 2,940 s; posição 0,250 / 0,500 / 0,750 / 1,000 s; busca para 2 s → 2,250 s; `on_end` aos **1,942 s** de relógio (esperado 1,940) |
| Licenças | `unsafe-libopus` e `ogg` BSD-3, `symphonia-format-mkv` MPL-2.0; `cargo deny check licenses bans sources` limpo |

## O que isso define

- **Para a IR-07 (no Iron):**
  - um decodificador de áudio plugável no `SymphoniaSource`, ou uma fonte Opus registrada por extensão (`webm`, `ogg`, `opus`), atrás de um componente provedor;
  - a duração contada pelos pacotes quando o contêiner não traz;
  - a busca com *pre-roll*.
  - Cuidado com o `n_frames` do `mkv` do symphonia: quando o WebM declara a duração, ele vem na base de tempo do contêiner (ms), não em amostras.
- **Contorno no app até lá:** o `PlayerAudio` do `conversa-midia` (Etapa 4) toca pela própria `FonteOpus` no `AudioPlayer::open`, sem o componente `MediaPlayer`.
- **Vídeo WebM/VP9 da câmera do web:** fica com o Media Foundation (IR-07, no `VideoPlayer`), fora deste protótipo.
- ⚠️ 👤 Falta alguém **ouvir** (`player … --ouvir`) as amostras e um áudio de voz de verdade gravado no web por uma conta de teste.

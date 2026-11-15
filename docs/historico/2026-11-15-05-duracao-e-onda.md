# 2026-11-15 · 05 · Etapa 4.19: a duração e a onda dos áudios

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.19; FC-421; ANX-10, ANX-11
- **Branch:** `lote/2026-11-15-b` (lote B da rodada 2, a partir do `iron` em `048d7c2`)
- **Commits:** `0ba03b6` (o código, os testes e este registro); as marcas no `TODO.md` no commit seguinte

## Contexto
O servidor guarda a duração e a onda de cada áudio (`anexo_audio`, `ef13c22`): quem envia mede, e quem recebe mostra as duas sem baixar o arquivo. O web mede no navegador (`utils/dadosAudio.ts`: decodifica, a duração com 2 casas e os picos de 48 trechos de 0 a 100) e desenha a onda no lugar da barra (`OndaAudio.vue`). O Kotlin faz o mesmo com o `MedidorAudio.kt` (o pico de cada janela de 10 ms, todos os canais juntos) e o `DadosAudio.kt`, com o teste.

Os áudios do desktop já tocavam (4.8, registro `2026-11-15-03`), com a duração do servidor, mas iam sem os dados, e a barra era sempre a fina.

## O que foi feito
- **`crates/conversa-modelo/src/audio.rs`:** o `DadosAudio.kt` do que ainda faltava: `BARRAS_ONDA` (48), `DURACAO_MAXIMA_AUDIO` (24 h), `arredondar_duracao`, `picos` e as `alturas_da_onda` da bolha (de 0 a 1, com o mínimo de 12% do `OndaAudio.vue`). Os testes do `DadosAudioTest.kt` (os da velocidade ainda não: a velocidade do player é a 9.8).
- **`crates/conversa-dados/src/audio.rs`:** o `MedidorDeAudio` (K `MedidorAudio`), que o `ConfigDoAudio` leva (`medidor`), e o `TAMANHO_MAXIMO_PARA_MEDIR` (30 MiB, o limite do web e do Kotlin).
- **`crates/conversa-dados/src/anexos.rs`:** o `AnexosRepositorio` recebe o medidor e ganha o `medir_o_audio`: só os tipos 4 e 5, até 30 MiB, fora do runtime (`spawn_blocking`). O registro leva só se mediu e o tempo.
- **`crates/conversa-dados/src/envio.rs`:** antes de subir cada áudio, o envio mede uma vez (K `subirAnexos`). A duração e a onda vão no `PUT /anexo` e na otimista (o banco, `gravar_dados_audio`, e a mensagem que a troca pela real grava). A tentativa seguinte usa as da otimista, sem medir de novo; o que não deu para medir vai sem as duas, como antes.
- **`crates/conversa-midia/src/medidor.rs`** (novo): o `MedidorDoSistema`, com o `medir_fonte`. Ele decodifica pela `abrir_fonte` da 4.8 (o Opus pela `FonteOpus`, o resto pelo Symphonia do Aylis) e guarda o pico de cada janela de 10 ms. A duração sai das amostras contadas, como o `audio.duration` do web; passou de 24 h, não vai. O crate passa a usar o `conversa-dados` e o `conversa-modelo` (o que o doc 07 §2 já permitia).
- **`app/rust/src/main.rs`:** o app passa o `MedidorDoSistema` ao núcleo.
- **`app/rust/src/telas/chat/audio.rs`:** com a `intensidade` do conteúdo, a barra do áudio é a onda (o `Waveform` sem o `seek_bar`, pintado até a posição, e busca como antes); sem ela, a barra fina com o polegar. A duração antes de tocar já vinha do servidor (4.8). Os conteúdos já liam a `duracao` e a `intensidade` do servidor e do banco (o mapeador e as colunas da Etapa 1).

## Como foi verificado
- `cargo fmt`; `cargo clippy -p conversa -p conversa-dados -p conversa-modelo -p conversa-midia --all-targets -- -D warnings` e a regra de produção (sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented` em `--lib --bins`): limpos.
- Testes novos:
  - `conversa-modelo` (o `DadosAudioTest.kt`): os picos de cada trecho relativos ao mais alto (o sinal não conta, o silêncio dá zero, menos amostras que barras deixa zeros no fim, a rampa sobe até 100); a duração com 2 casas; as alturas da onda com o mínimo de 12%;
  - `conversa-midia` (`medidor.rs`): a rampa estéreo dá 2 s e a onda subindo; o silêncio tem duração e a onda zerada; o vazio, a taxa zero e os canais zero não medem; 24 h vão, um segundo a mais não, e o muito longo para de ler logo depois das 24 h; o WebM do Chromium (o do protótipo P4) mede 2,94 s e 48 barras; o que não é áudio e o arquivo que não existe não medem;
  - `crates/conversa-dados/tests/envio_com_anexos.rs`: o áudio vai com a duração e a onda no `PUT /anexo` (nas duas tentativas, com a primeira subida cortada no meio) e a foto sem elas; a otimista mostra as duas antes de o servidor responder, e a real continua com elas; o medidor roda uma vez só. Subindo de primeira, a real (a otimista com o id real) também leva a medida. O áudio que não se mede vai sem as duas. Só os tipos 4 e 5, até 30 MiB, são medidos;
  - `app/rust/tests/audio_no_chat.rs`: com a onda, a barra é a onda (as alturas certas), a duração aparece antes de tocar e nada baixa; sem ela, a barra fina sem a onda de exemplo; tocando, a onda pinta até a posição.
- **Foto** (`cargo test -p conversa --test audio_no_chat fotos -- --ignored`), olhada: `target/fotos/chat-audio-onda.png`. O áudio do Bruno com a onda, tocando (a parte tocada em `primaria`), o arquivo sem a onda (a barra fina) e o meu com a onda.
- **Provocações:** 15 de 15 pegas, cada uma restaurada (o hash conferido):
  - no `conversa-modelo`: o sinal contando nos picos; o fim do trecho sem o limite das amostras; a duração arredondada para baixo; a onda sem o mínimo de 12%;
  - no medidor: ler tudo depois das 24 h; a duração pela taxa sem os canais; o vazio medido;
  - no `AnexosRepositorio`: medir o que não é áudio; medir acima de 30 MiB;
  - no envio: medir de novo na tentativa seguinte; a medida fora da otimista em memória; a medida gravada em outra linha do banco; o `PUT /anexo` sem a medida;
  - na tela: a barra fina com a onda; a onda vazia.
  - A da otimista em memória (`c.duracao = None`) sobreviveu na primeira rodada: o teste cortava a primeira subida, e a segunda passada lia a medida do banco. Entrou o `subindo_de_primeira_a_real_tambem_leva_a_medida`, e ela foi pega na segunda rodada.

## Decisões
- **O medidor fica no `conversa-midia`**, onde estão os decodificadores, e o envio o recebe pelo `ConfigDoAudio` (o `MedidorDeAudio` do `conversa-dados`): o `conversa-dados` não decodifica, e os testes passam um falso.
- **O `AnexosRepositorio` mede** (o tipo, o limite de 30 MiB e a thread), e o envio só decide de onde vêm os dados (a otimista ou o medidor) e grava. O `EnvioMensagens::new` não ganhou mais um parâmetro.
- **A duração das amostras decodificadas**, e não a do contêiner: o WebM do navegador não a traz (4.8), e o web faz o mesmo.
- **As cores da onda são as do `Waveform` do Aylis** (a tocada em `primaria`, o resto no texto discreto), as mesmas nas duas bolhas. O web pinta a minha com as cores da bolha enviada; o `Waveform` não tem estilo por bolha. Sem cor nova.

## Pendências / próximos passos
- **⛔ A gravação do microfone (4.9):** o envio já mede o tipo 5 pelo mesmo caminho; falta o gravador.
- **👤 Teste:** o áudio do desktop aparecer no web com a onda (enviar um arquivo de áudio pelo desktop ao servidor de desenvolvimento e abrir a conversa no web).

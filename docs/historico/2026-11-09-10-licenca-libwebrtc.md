# 2026-11-09 · 10 · Licença do binário da libwebrtc e o TURN no desenvolvimento

- **Fluxo:** Planejamento e documentação
- **Tipo:** decisão | documentação
- **Itens:** `TODO.md` 0.7 (licença do que vem dentro do binário; TURN em loopback) e 9.5; ADR 0004; FC-119
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O P3 (registro `2026-11-09-09`) deixou duas pendências para o responsável:
- a **licença** do que vem dentro do binário pré-compilado da libwebrtc da LiveKit. O `cargo deny` só vê os crates (Apache-2.0). O `LICENSE.md` do binário lista 26 componentes, entre eles o **FFmpeg** (o decodificador H.264; `ffmpeg_branding = "Chrome"`, `rtc_use_h264 = true` no `args.gn`), LGPL. Isso fere a regra do `CLAUDE.md` "nada de GPL/LGPL ligado ao app";
- o **TURN em loopback**, que a libwebrtc nativa não usa. Ficava a dúvida se o certificado do mkcert do servidor precisaria mudar para a chamada de teste.

## O que foi feito
- **Decisão da licença.** A pergunta tinha três opções, nesta ordem: aceitar a LGPL (o app é MIT e de código aberto, e a LGPL permite religar a biblioteca); compilar uma libwebrtc própria sem H.264; ou a reserva B (WebView2). A resposta do responsável foi "Ok, prossiga, pode fazer", entendida como a primeira opção, e isso foi dito a ele na hora.
  Registros da decisão:
  - `docs/adr/0004-midia-chamadas-rust.md`: parágrafo "Licença do que vem dentro do binário", com as três condições:
    - o app continua MIT, de código aberto e com o build reproduzível;
    - o `LICENSE.md` do binário vai nos avisos de terceiros (9.5);
    - antes do primeiro instalador publicado, rever as patentes do H.264 e a alternativa de uma libwebrtc sem H.264.
  - `CLAUDE.md`, na linha do `cargo deny check`: a **única exceção** à regra, com a data, o ADR e este registro.
  - `deny.toml`: o comentário do cabeçalho diz que a exceção não passa pelo `cargo-deny`, que só vê os crates.
  - `TODO.md`:
    - 0.7: a linha da licença marcada;
    - 9.5: o `LICENSE.md` inteiro do binário na lista de licenças;
    - 9.5: uma linha nova para a revisão das patentes e da libwebrtc sem H.264 antes do primeiro instalador.
- **Certificado.** Conferido o certificado do mkcert do servidor, sem mudar nada:
  - ele é gerado pelo `conversa/bin/setup-cert.bat` com o IP digitado;
  - cobre `localhost`, `127.0.0.1` e `192.168.2.5`, o IP que esta máquina tinha (hoje `192.168.2.6`).
  - Na 0.7, a linha do TURN em loopback foi marcada com o que fica para o app.
- Registro `2026-11-09-09`: o campo "Commits" preenchido (`ca754ed`).

## Como foi verificado
- O `LICENSE.md` e o `args.gn` do binário no cache (`.cache/livekit-webrtc/webrtc-a545de4/`) foram lidos: 26 componentes, com o FFmpeg (LGPL) e o OpenH264 (BSD-2).
- O certificado do mkcert foi lido (nomes alternativos) e comparado com o IP atual da placa (`ipconfig`).
- Nada foi compilado nem executado. Nenhum arquivo do servidor foi mudado.

## Decisões
- **Exceção da LGPL aceita**, só para o que vem dentro do binário da libwebrtc da LiveKit (FFmpeg e OpenH264), com as condições do ADR 0004. Para qualquer outra dependência, a regra "nada de GPL/LGPL ligado ao app" continua igual.
- **O certificado fica como está.** O P3 não precisa dele: o web fica em `https://localhost` e o protótipo troca o host do TURN com `--turn-host`. O app (6.3) não reescreve o TURN que o `/api/ice` manda. Para ele, ficam duas opções, na hora da chamada de teste:
  - rodar de novo o `setup-cert.bat` com o IP atual;
  - ou reservar o `.5` no DHCP do roteador.

## Pendências / próximos passos
- 9.5: o `LICENSE.md` do binário nos avisos de terceiros; a revisão das patentes do H.264 antes do primeiro instalador publicado.
- ⛔ Windows SDK 10.0.26100 (com administrador).
- 0.7: o vídeo recebido num `FrameSink` do Iron; a chamada de teste com o web (⚠️ avisar antes; 👤 uma pessoa em cada ponta).

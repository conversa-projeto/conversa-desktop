# 2026-11-28 · 44 · O TURN em localhost: a mídia real não juntava candidato nenhum

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** correção | teste
- **Itens:** `TODO.md` 6.3, 6.4; CHA-01, CHA-11
- **Branch:** `iron`
- **Commits:** o deste registro

## Contexto
O ensaio da mídia real (registro `2026-11-28-43`, `app/rust/examples/ensaio_de_midia.rs`), com o microfone de verdade e a chamada atendida pelo web (`teste.web`, só assistindo), mostrou que o desktop **não publicava**: `publicação: oferta pronta depois de 5000 ms de coleta (candidatos: nenhum)` e, no MediaMTX, `no stream is available on path 'call-5-u-1'`. O servidor de desenvolvimento manda o TURN com o nome que o cliente usou para a API (`turn:localhost:3478`, `chamadas.ts`), só pelo relay. O coturn respondia (STUN pelo UDP e TCP no `127.0.0.1` e no `::1`, testado), mas a libwebrtc abre os sockets nos endereços das placas de rede e ignora o loopback: não alcança um TURN em `localhost`.

## O que foi feito
- `crates/conversa-webrtc/src/ice.rs`: `sem_loopback` troca o host de `turn:` em `localhost`, `127.0.0.1` ou `[::1]` pelo IP de rede desta máquina (`ip_desta_maquina`, um socket UDP conectado a `192.0.2.1`, sem mandar pacote), onde o Docker também publica o coturn. O `turns:` fica (o TLS confere o nome); sem IP, nada muda. Em produção o TURN vem com o domínio de verdade e nada muda.

## Como foi verificado
- Teste de unidade `o_turn_em_localhost_vira_o_ip_da_maquina_e_o_resto_fica`; clippy e fmt do `conversa-webrtc`.
- **Ensaio real (chamada 6, tela travada, sem clique no desktop):** microfone aberto, `publicação: conectada`; no MediaMTX, `is publishing to path 'call-6-u-1'`, `stream is available and online, 1 track (Opus)` e o web `is reading from path 'call-6-u-1', 1 track (Opus)`. **O áudio do microfone real vai do desktop ao web.**

## Pendências
- **A câmera nas chamadas:** a libwebrtc 0.4.0 não captura a câmera (`MotorLiveKit::abrir_camera` devolve `false`, TODO 6.18); o ensaio sai com o código 5. Próximo passo: os quadros da câmera do app numa fonte de vídeo da libwebrtc.
- O web no navegador do app não tem câmera nem microfone (o painel bloqueia): o caminho web → desktop fica para um teste com o web num navegador comum.
- Pendência do servidor (doc 08): anunciar um TURN alcançável no desenvolvimento, em vez do nome da API.

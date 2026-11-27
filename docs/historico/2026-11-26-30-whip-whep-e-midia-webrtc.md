# 2026-11-26 · 30 · Etapa 6.4: o cliente WHIP/WHEP e a `MidiaWebRtc`

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** `TODO.md` 6.4 (e a parte pura da 6.3 e da 6.5); FC-703; S48
- **Branch:** `lote/2026-11-26-r8-a`
- **Commits:** `bad0d8e` (junto com o da 6.3, registro `-29`); a fábrica única no `641b878` (registro `-31`); as marcas no `TODO.md` no commit do registro `-32`

## Contexto
A mídia da chamada pelo MediaMTX (doc 01 §9.9; doc 07 §3.7; K `core/webrtc` `ClienteWhipWhep.kt` e `MidiaWebRtc.kt`). O gerenciador (6.2) já decidia **quando** publicar, assinar e soltar, atrás da *trait* `MidiaChamada` (`crates/conversa-chamada/src/pecas.rs`), com a `MidiaAusente` no app até aqui. Faltava o **como**: o WHIP e o WHEP, as repetições, o refazer, a sessão que o encerrar troca.

A *trait* fica no `conversa-chamada`, e o `conversa-chamada` depende do `conversa-webrtc` (doc 07 §2; `crates/regras-de-dependencia.rs`): o `conversa-webrtc` não pode implementá-la. A `MidiaWebRtc` tem a mesma forma, com os tipos dela, e a ponte (`impl MidiaChamada for MidiaWebRtc`) fica no `conversa-chamada`. **A assinatura da *trait* não mudou.**

## O que foi feito
### O cliente WHIP/WHEP (`crates/conversa-webrtc/src/whip.rs`, novo)
- O `ClienteWhipWhep` sobre o `ClienteHttp` do app: `POST <base>/webrtc/call-<chamada>-u-<id>/whip` (ou `/whep`) com a oferta como `application/sdp`, prazo de 10 s. **Sem Bearer**: o `ClienteHttp` só põe o token na API (`<base>/api/`), e o certificado é validado como em todo o resto. A base vem do servidor configurado **na hora** (`BaseDaMidia`, o `ServerConfig::webrtc`).
- O `Location` vira o recurso da sessão pelo `recurso_da_sessao` (o do Kotlin): o MediaMTX responde a partir da raiz **dele** (`/call-1-u-7/whip/<id>`, conferido no P3), e o recurso fica embaixo da base; aceita também o endereço completo, o caminho já com o prefixo (inclusive com o servidor num subcaminho) e o relativo.
- O WHEP 404 é `FalhaWhip::StreamAusente`; o resto, `Recusa(status)`, `SemServidor` ou `Rede`. O `DELETE` não espera nem falha (a falha só vai ao registro do `ClienteHttp`). O `SessaoWhip` não mostra o SDP no `Debug` (o `ice-pwd`).
- A *trait* `Sinalizacao` (o `ClienteWhipWhep`; o `MediaMtxFalso` nos testes das repetições, no tempo pausado).
- **`crates/conversa-rede/src/http/mod.rs`:** o `HeaderValue` do `reqwest` reexportado, para o tipo `application/sdp`. **Fora do `conversa-webrtc`.**

### O motor (`src/motor.rs`, novo)
O que a libwebrtc faz, atrás de *traits*: o `Motor` (o microfone, a câmera, o mudo, as conexões, o fechar) e a `Conexao` (a oferta com os candidatos, a resposta, os limites de envio, o fechar). Os avisos (`AvisosDaConexao`: o estado e a trilha de vídeo que chega) vão **no pedido da conexão**, ligados ao criar. O de verdade é o `MotorLiveKit` (registro `-31`).

### A `MidiaWebRtc` (`src/midia.rs`, novo; o porte do `MidiaWebRtc.kt`)
- **Publicação:** o `GET /api/ice`, a conexão só de envio, a oferta, o WHIP no `call-<chamada>-u-<eu>`, a resposta e os limites (o Opus a 32 kbps no padrão). **Uma publicação só (S48):** um `publicar` com a mesma publicação no ar ou a caminho não abre outra (o MediaMTX troca a anterior pela nova, e o outro lado cairia), e a que é refeita descarta a anterior (fechada, com o `DELETE` da sessão) **antes** de abrir a nova.
- **Assinatura:** uma conexão só de recepção por participante, **registrada antes da resposta** (a entrada do participante e o "vem vídeo?" da resposta, `sdp_envia_video`, ficam prontos antes do `setRemoteDescription`; a trilha que chega no meio dele já tem onde ficar). O WHEP que falha tenta de novo: com vídeo, 40 × 1 s; só o áudio, 12 × 0,8 s (as constantes do Kotlin). Quem publica só áudio fica sem vídeo (o avatar), e não é refeito.
- **Refazer, só aquela conexão:** a assinatura que falha (ICE `failed`) ou cai (`disconnected`) é refeita 2 s depois, se não voltar; a que não conecta no prazo depois da resposta é refeita com o prazo crescendo (3 s, 6 s, 10 s; zera ao conectar); a que conectou com o vídeo prometido e sem a trilha, em 5 s. O mesmo para a publicação.
- **`sincronizar`:** solta quem saiu, assina quem falta e refaz quem falhou ou está sem vídeo numa chamada que passou a ter vídeo (e não volta de vídeo para áudio). **`ativar_video`:** abre a câmera, republica com ela (se abriu) e assina todos de novo com vídeo, contando as etapas (`Camera`, `Enviando`, `Recebendo`); sem câmera, só assiste.
- **A sessão:** cada operação e cada vigia é uma tarefa da sessão; o `encerrar` troca a sessão, aborta as tarefas, fecha as conexões (com o `DELETE` das sessões que ainda tiverem), o microfone e a câmera. Toda volta da rede confere a sessão e a conexão; um aviso atrasado de uma conexão que saiu não muda nada. O `apagar_os_recursos` tira os recursos ao apagar (o `encerrar` seguinte não apaga de novo).
- **A trava** (o `Mutex` do estado) só guarda o estado: nunca fica presa durante a rede, nem enquanto o motor ou uma conexão trabalham (os avisos da libwebrtc chegam de outras threads e também a pegam). O fechar das conexões e o `DELETE` saem fora dela.
- **Sem microfone, a câmera nem abre** (o gerenciador não publica a `Nenhuma`; a chamada só recebe). Diferença do Kotlin, que abriria a câmera e não a publicaria.
- `trilhas()`: um `watch` com cada participante (conectado, falhou, com vídeo), para a tela da chamada (6.15, 6.18).

### Os falsos (`src/falsos.rs`, novo)
O `MotorFalso` (as conexões guardadas para o teste avisar os estados; por padrão, conecta ao receber a resposta e, na assinatura com vídeo, avisa a trilha antes, como a libwebrtc), o `MediaMtxFalso` (o WHIP/WHEP na memória, com o 404 das primeiras vezes), o `IceFixo` e o `Diario`. No crate, como os do `conversa-chamada`, para a ponte ser provada lá.

### A ponte (`crates/conversa-chamada/src/webrtc.rs`, novo; **fora do `conversa-webrtc`**)
`impl MidiaChamada for MidiaWebRtc`: troca a `MidiaAberta` pela `MidiaLocal`, a `EtapaDoVideo` pela `EtapaVideo` e a `FalhaWebRtc` pela `FalhaDaMidia`. O `crates/conversa-chamada/Cargo.toml` passa a depender do `conversa-webrtc` (as regras já permitiam) e o `lib.rs` ganha o `mod webrtc`.

## Como foi verificado
- **`crates/conversa-webrtc/tests/whip_whep.rs` (novo, 6), contra o servidor HTTP falso do `conversa-testes` com o `ClienteHttp` de verdade:** os 3 do `WhipWhepTest.kt` que são de HTTP (publicar como `application/sdp` no caminho, com a resposta e o recurso; o 404 e o 406; o `DELETE` que ignora a falha), cada um conferindo que **não vai Bearer**; mais 1 (sem servidor nada sai, e a base é lida a cada pedido) e os 2 do ICE (registro `-29`). Os outros 4 do `WhipWhepTest.kt` (o `Location`, os codecs, o "a resposta manda vídeo?" e o nome do caminho) estão em `src/whip.rs` e `src/sdp.rs`, com os mesmos casos.
- **`crates/conversa-webrtc/tests/midia.rs` (novo, 21), no tempo pausado:** o ICE antes da conexão e o caminho; nunca publicar duas vezes (dois pedidos juntos e um com ela no ar); a publicação que falha refeita com a anterior saindo antes; a que cai espera 2 s e não é refeita se voltar; os prazos 3 s, 6 s, 10 s; o WHEP 404 com vídeo (40 × 1 s) e só com áudio (12 × 0,8 s, e o que publicou na terceira); a assinatura registrada antes da resposta; quem publica só áudio; o vídeo prometido que não veio (5 s); o ICE `failed` que refaz **só** aquele participante (com o ICE novo e o `DELETE` da antiga); a assinatura sem conectar no prazo; o sincronizar que solta e assina; o ICE antes de cada conexão; o encerrar no meio da publicação; os avisos atrasados depois do encerrar; o apagar e o encerrar que apagam uma vez só; sem microfone; o mudo; o ativar o vídeo com e sem câmera.
- **`crates/conversa-webrtc/tests/com_http.rs` (novo, 1), no relógio de verdade:** com o motor falso e o HTTP de verdade, a publicação e a assinatura do 7 (com um 404 antes): a ordem dos pedidos (`GET /api/ice` com o token, `POST …/whip` sem, `GET /api/ice`, os dois `POST …/whep` sem) e os dois `DELETE` nos `Location` (`/webrtc/call-10-u-1/whip/s1`, `/webrtc/call-10-u-7/whep/s2`).
- **`crates/conversa-chamada/tests/midia_webrtc.rs` (novo, 2):** a ponte pela *trait* (abrir, publicar, sincronizar, ativar o vídeo com as etapas, apagar, encerrar) e sem microfone.
- As provocações e a bateria estão no registro `-32`.
- ⚠️ 👤 **Não feito:** derrubar a rede 10 s numa chamada e ouvir o áudio voltar (toca como chamada real; espera o responsável). A linha fica `[ ]`.

## Decisões
- **A `MidiaWebRtc` atrás de um `Motor`**, e não direto na libwebrtc: a lógica (quando repetir, refazer, soltar) é a parte que o Kotlin levou meses para acertar, e precisa de teste no tempo pausado, sem rede e sem microfone. A libwebrtc entra só no `MotorLiveKit`.
- **"Nunca publicar duas vezes" como regra do `publicar`**: o Kotlin troca a publicação a cada `publicar`; aqui o segundo pedido com a mesma publicação no ar ou a caminho não faz nada. O gerenciador pede uma vez por chamada (o "Ligar" e o "Atender"); a pré-conexão da 6.23 vai publicar mudo antes do clique e não pode abrir outra no clique.
- **Ficou para as linhas próprias:** a troca da publicação sem intervalo ao ligar o vídeo (6.32, FC-728: aqui a anterior sai antes, e o áudio falha por um instante), o indicador de fala (6.25), a qualidade no registro a cada 15 s e o quadro preto da câmera desligada (6.18).

## Pendências / próximos passos
- **A mídia no app:** o `main.rs` continua com a `MidiaAusente`. Ligar a `MidiaWebRtc` com o `MotorLiveKit` pede o `+crt-static` no executável (registro `-31`): ⛔ até o responsável decidir. Para ligar, no lugar da `MidiaAusente`: a `MidiaWebRtc::new` com o `MotorLiveKit`, o `ClienteWhipWhep` sobre o `ClienteHttp` do núcleo (com a base do `ServerConfig::webrtc` do servidor de agora), a `ConversaApi` do núcleo como `FonteDoIce`, o runtime do núcleo e a `ConfigDaMidia::default()`.
- 6.4, o ⚠️ 👤 (avisar o responsável antes).

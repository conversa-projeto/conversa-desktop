# 2026-11-28 · 20 · Os controles do vídeo: na bolha, a velocidade, o volume até 200% e a tela cheia

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** ANX-05, TODO 4.11 (FC-408), pedido 30 ao Aylis
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O vídeo da conversa já tocava no visualizador (registro `2026-11-15-15`), mas ficaram de fora do
`PlayerVideo.vue` do web o vídeo tocando na própria bolha, a velocidade, o volume até 200% e a tela
cheia (a linha da 4.11). Pedido da rodada de 2026-11-28, na ordem: a bolha, a velocidade, o volume e
a tela cheia.

O web (`components/PlayerVideo.vue`, `MessageContent.vue`, `ImageViewerModal.vue`):
- na bolha (sem o `completo`): o clique toca ou pausa ali mesmo, dois cliques entram na tela cheia;
  a barra tem o tocar, o tempo, a posição, o "Baixar vídeo", o "Abrir no visualizador" (que pausa e
  abre) e o "Tela cheia";
- no visualizador (`completo`): mais o volume de 0 a 200% (de 5 em 5%, o ganho do Web Audio acima de
  100%, a barra e o "%" em vermelho) e a velocidade num menu, `VELOCIDADES = [0.25, 0.5, 0.75, 1,
  1.25, 1.5, 1.75, 2, 2.5, 3]` com o rótulo "1,5x". **Não é a regra dos áudios** (1x, 1,5x, 2x e 3x):
  o desktop segue a do vídeo do web.

## O que foi feito
- **A bolha** (`app/rust/src/telas/chat/video.rs`; o modelo em `app/forms/chat/chat.json`, o
  `vidFotoOutro`/`vidFotoPropria` e o `pnlBarraVideoOutro`/`pnlBarraVideoPropria` no fim do
  `pnlFoto*`, e o `tmrVideoNaBolha`):
  - o clique (e o Espaço) toca ou pausa num `VideoPlayer` por cima do quadro, com a barra embaixo
    ("Pausar"/"Reproduzir", o tempo "mm:ss / mm:ss", "Abrir no visualizador" e "Tela cheia"); o
    arquivo é a mesma cópia com o nome do primeiro quadro, sem baixar de novo;
  - um vídeo por vez em todos os chats (o `NaBolha`); a linha reaproveitada por outra mensagem para o
    player, e a mesma mensagem de novo continua; o chat fechado esquece;
  - um som por vez: o vídeo que começa para o áudio do chat, e o áudio que começa pausa o vídeo
    (`audio::alternar` chama o `video::pausar_na_bolha`);
  - o "Abrir no visualizador", o Enter e o duplo clique (este em tela cheia) pausam a bolha e o
    visualizador continua de onde ela estava (`abrir_do_chat_em` com o `Inicio`; a busca vai no
    `on_ready`, porque o player recomeça o relógio ao abrir o arquivo);
  - o que não decodifica (o primeiro quadro não saiu), o erro do player e o que não baixa vão ao
    visualizador, que diz o motivo; o "Clique para carregar" (4.22) continua antes de tudo;
  - o fim do vídeo volta ao "Reproduzir" pela posição na duração (o relógio do player só para na
    pintura dele, que pode não vir com a linha fora da tela), e o clique seguinte começa do início.
- **O visualizador** (`app/forms/visualizador_video/visualizador_video.json`,
  `app/rust/src/telas/visualizador_video/{mod.rs,ligacao.rs}`,
  `app/rust/src/forms/visualizador_video/visualizador_video.rs`):
  - **a velocidade:** o botão "1x" e o menu `pmnVelocidadeVideo` com as dez do web (a escolhida
    marcada), pelo `rate` do `VideoPlayer`;
  - **o volume até 200%:** a barra `trkVolumeVideo` de 0 a 2, de 5 em 5% (`volume_da_barra`), o "%"
    ao lado e, acima de 100%, o "%" e a barra em `erro`; o "Silenciar" segue o `alternarMudo` do web
    (o `Som`: o mudo volta ao volume de antes, o zero é o mudo e volta a 100%). O `AudioPlayer` do
    Aylis já aceita o ganho até 2;
  - **a tela cheia:** o "Tela cheia"/"Sair da tela cheia" e o duplo clique no vídeo põem a janela
    principal em tela cheia (`WindowCommand::SetFullscreen`), sem a barra de cima; o Esc sai dela
    antes de fechar, e fechar a devolve;
  - o clique no vídeo toca ou pausa (W `cliqueNoVideo`).
- Os textos novos em `app/locales/pt-BR.json` ("Abrir no visualizador", "Tela cheia", "Sair da tela
  cheia", "Volume"); o ícone `material:open_in_full` no `app/assets/icons/material.txt` (pelo
  gerador); os gerados do `aylis-tool generate`.
- `docs/aylis/pedidos-ao-aylis.md`, pedido 30: o som fora de 1x (o `VideoPlayer` cala o som fora do
  `rate` 1) e a documentação do `volume` (diz "de 0 a 1"; o `AudioPlayer` limita a 2).

## Como foi verificado
- `cargo build -p conversa` no target próprio (`target-video`).
- `cargo test -p conversa --test video_no_chat` (servidor, armazenamento, socket e decodificador
  falsos, sem janela): o primeiro teste agora toca na bolha (o tempo andando, pausar pelo clique,
  continuar pela barra), abre pelo "Abrir no visualizador" de onde a bolha estava, confere o volume
  (150% em `erro`, o mudo e a volta, o zero e a volta a 100%), a velocidade (o menu marcado, o relógio
  a 1,5x), a tela cheia (os pedidos à janela, a barra de cima, o Esc que sai antes de fechar, o duplo
  clique) e o duplo clique na bolha em tela cheia; o novo `um_video_por_vez_na_bolha_e_o_audio_do_chat_o_pausa`
  (o pausar do áudio, o WebM que vai ao visualizador sem tocar na bolha, o fim e o recomeço).
- Os testes de unidade de `telas::visualizador_video` (os rótulos, o volume da barra, o `Som`).
- `cargo clippy -p conversa --lib -- -D warnings`: nada no código desta alteração (o único aviso é o
  `redundant_closure` de `telas/chat/midia.rs:254`, que já está no `HEAD`).
- **Onde rodou:** o checkout principal não compilava nesta hora, por causa das mudanças de outros
  agentes ainda em andamento (`telas/visualizador_office/ligacao.rs`, `forms/principal.rs`,
  `tests/codigo_no_chat.rs`). O `HEAD` também não compilava: faltava o `let eu` em
  `telas/chat/ligacao.rs` (`marcar_as_vistas`), que outro agente já tinha corrigido no checkout sem
  commit. Por isso, os testes rodaram numa worktree só para isso,
  `C:\Users\daniel-araujo\GIT\conversa\wt-video` (o `HEAD` mais as cópias destes arquivos, o
  gerado pelo `aylis-tool generate` e, só lá, aquela linha do `let eu`), no target
  `target-video`. O commit saiu do checkout principal, só com estes arquivos.
- **Provocações (2 de 2 pegas):** (1) o volume limitado a 100% outra vez (`VOLUME_MAXIMO = 1.0`): o
  teste de unidade ("de 5 em 5%") e o `o_video_vai_na_bolha…` ("o ganho no player", 1,0 em vez de
  1,5) falharam; (2) o clique na bolha abrindo o visualizador, como antes (o player da bolha
  ignorado): `o_video_vai_na_bolha…` ("o vídeo abre na bolha") e
  `um_video_por_vez_na_bolha…` falharam. Cada arquivo voltou e foi conferido igual ao do checkout
  (hash e `cmp`).

## Decisões
- A velocidade é a do vídeo do web (dez opções num menu), não a dos áudios.
- Fora de 1x o vídeo anda sem som (o Aylis cala; pedido 30). O web toca com som.
- A tela cheia é a da janela principal inteira, sem a barra de cima do visualizador (o web põe a
  caixa do player em tela cheia, com a barra do player). A da bolha abre o visualizador em tela
  cheia, de onde a bolha estava.
- O player da bolha fica no modelo do form (o `VideoPlayer` no fim do `pnlFoto*`, por cima do quadro);
  pausado, o quadro do player fica e o "play" grande não volta (está por baixo do player); o tocar é o
  da barra.

## Pendências / próximos passos
- Ficou de fora da barra da bolha: a posição que busca e o "Baixar vídeo" (ficam no visualizador e
  no menu da mensagem); o vídeo na galeria do visualizador de imagens.
- 👤 Ver e ouvir de verdade: um MP4 tocando na bolha e no visualizador, o volume acima de 100% (sem
  estourar demais), a velocidade (sem som fora de 1x) e a tela cheia num monitor e de volta. Passo a
  passo: abrir uma conversa com um vídeo do web, clicar no vídeo (toca na bolha), "Abrir no
  visualizador" (continua do mesmo ponto), mexer no volume até 200%, escolher 1,5x, "Tela cheia",
  Esc (sai), Esc (fecha), e o duplo clique na bolha (abre em tela cheia).

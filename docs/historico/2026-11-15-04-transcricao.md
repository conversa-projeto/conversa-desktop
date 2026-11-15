# 2026-11-15 · 04 · Etapa 4.13: a transcrição dos áudios

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.13 e o **Teste** da 4.12; FC-409; ANX-12; FC-419 (os recursos do servidor)
- **Branch:** `lote/2026-11-15-b` (lote B da rodada 2, a partir do `iron` em `048d7c2`)
- **Commits:** `a36b7e6` (o código, os testes e este registro); as marcas no `TODO.md` no commit seguinte

## Contexto
Com os áudios tocando no chat (4.8, registro `2026-11-15-03`), faltava a transcrição embaixo de cada um. O web tem o `TranscricaoAudio.vue`: o texto da concluída (ou "(nenhuma fala reconhecida)"), "Transcrevendo..." com a consulta a cada 3 s, o "Transcrever" (ou "Não foi possível transcrever. Tentar de novo") só com o transcritor no servidor, e o erro embaixo. O Kotlin faz o mesmo com o `TranscricoesRepositorio.kt` (o resultado no banco, em todas as mensagens com o mesmo áudio) e o `TranscricaoNaBolha` do `Audio.kt`.

O Teste da 4.12 ("sem transcritor, o 'Transcrever' some e o já transcrito continua") esperava esta parte.

## O que foi feito
- **`crates/conversa-rede/src/api.rs`:** a seção nova "Anexos: transcrição (doc 01 §8)", logo depois da "Anexos: envio", com o `pedir_transcricao` (`PUT /anexo/transcricao {identificador}`) e o `transcricao` (`GET /anexo/transcricao?identificador=`). Os DTOs já existiam (`TranscricaoDto`, `IdentificadorDto`).
- **`crates/conversa-dados/src/transcricoes.rs`** (novo): o `TranscricoesRepositorio` (K `TranscricoesRepositorio.kt`):
  - o `transcrever` manda o `PUT`. O pedido repetido enquanto o primeiro está no ar não sai, e o motivo do erro anterior sai. A resposta vai ao banco (`atualizar_transcricao`, que já existia) em todas as mensagens com o áudio;
  - o "processando" é consultado a cada 3 s pelo `acompanhar` (no máximo 1.200 vezes, como o Kotlin), que também serve à transcrição pedida por outra pessoa;
  - o `desligada` junta o `GET /recursos` (4.12) e o 400 do servidor sem transcritor, que vale até o fim da sessão;
  - o motivo do erro do transcritor (status 3) fica no estado (`EstadoDasTranscricoes`, com os pedidos no ar e a recusa);
  - a troca de usuário limpa tudo e larga as consultas. A resposta de outra conta não vai ao banco (a geração do banco);
  - o texto transcrito é conteúdo de mensagem: não vai ao registro.
- **`crates/conversa-dados/src/audio.rs`** (novo): o `ConfigDoAudio` (o intervalo da consulta, 3 s; os testes passam um menor), um campo só no `ConfigDoNucleo` (o `audio`), que a 4.19 vai usar também. O `Nucleo` monta o repositório quando há banco (`Nucleo::transcricoes()`).
- **O form (`app/forms/chat/chat.json`):** o lugar da transcrição no fim do modelo do áudio das duas bolhas (`lytTranscricaoOutro` e `lytTranscricaoPropria`): o texto (com quebra de linha), a roda com "Transcrevendo...", o botão e o erro. O botão é sublinhado (o `font_underline` do form), como no web e no Kotlin. O tema ganhou o `Button.transcrever` (em `texto_secundario`, com a fonte `transcricao` de 11, o `labelSmall` do Kotlin, para o "Tentar de novo" caber numa linha) e o catálogo, os quatro textos do web.
- **`app/rust/src/telas/chat/transcricao.rs`** (novo):
  - o `vista_da_transcricao` decide o que aparece embaixo de cada áudio. Concluída, o texto, como texto (nunca HTML); processando, a roda; senão, o botão, se o servidor tem transcritor. O erro vai embaixo. A minha ainda saindo (`local:`) não tem;
  - o `audio::preencher` preenche a transcrição de cada cópia;
  - a ponte do chat segue o estado do repositório e os recursos do servidor e refaz as linhas à vista quando o que elas mostram muda;
  - o pedido que a API não aceitou deixa o texto dela embaixo do áudio (o `mensagemErro` do web), até o próximo pedido.

## Como foi verificado
- `cargo fmt`; `cargo clippy -p conversa-dados -p conversa-rede -p conversa --all-targets -- -D warnings` e a regra de produção (sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented` em `--lib --bins`): limpos.
- Testes novos:
  - `crates/conversa-dados/tests/transcricoes.rs` (servidor falso), os quatro do Kotlin e mais um:
    - pedir, consultar a cada intervalo (a primeira consulta espera o intervalo) e gravar o texto nas duas mensagens com o mesmo áudio, e parar ao terminar;
    - os recursos sem o transcritor desligam antes de pedir, e os da conta seguinte, com ele, ligam;
    - o 400 desliga; o `limpar` e o fim da sessão religam;
    - o erro do transcritor guarda o motivo, e tentar de novo o limpa;
    - o pedido repetido no ar não sai (um `PUT` só);
  - `app/rust/tests/audio_no_chat.rs` (sem janela, com o servidor falso), três novos e um a mais no da minha ainda saindo:
    - "Transcrever" desliga com o pedido no ar, "Transcrevendo..." com a roda ativa, e o texto chega embaixo do áudio pela consulta;
    - **o Teste da 4.12:** sem o transcritor, o botão some; o já transcrito continua, o vazio diz "(nenhuma fala reconhecida)", e o "processando" pedido por outra pessoa mostra a roda e recebe o texto. Nada é pedido;
    - o erro do transcritor dá o "Tentar de novo" com o motivo; o 400 tira o botão e deixa o texto do servidor;
    - a minha ainda saindo não tem transcrição (a minha que já foi tem o botão).
- **Foto** (`cargo test -p conversa --test audio_no_chat fotos -- --ignored`), olhada: `target/fotos/chat-audio-transcricao.png`. Mostra o texto embaixo do áudio do Bruno, outro "Transcrevendo..." com a roda, o "Transcrever" na minha e o "Não foi possível transcrever. Tentar de novo". As fotos da 4.8 passam a mostrar o "Transcrever" embaixo de cada áudio.
- **Provocações:** 15 de 15 pegas, cada uma restaurada (o hash conferido):
  - no repositório (`transcricoes`): o pedido repetido no ar saindo de novo; o motivo do erro anterior que não sai; a consulta que não começa depois do "processando"; o 400 que não desliga; a recusa e os recursos sem transcritor fora do `desligada`; a consulta que não para ao terminar; a troca de usuário que não limpa; o motivo do status 3 que não fica;
  - na tela (`audio_no_chat`): a minha ainda saindo com transcrição; o botão ligado com o pedido no ar; o erro da API que não aparece (o da leitura e o da gravação); a processando que chega na mensagem e não é consultada; a ponte que não segue o estado do repositório.
- Numa das rodadas completas, `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https` falhou uma vez (o `chat.json` e o tema mudaram no meio da compilação); passou sozinho e nas duas rodadas seguintes do binário inteiro.
- O `a_bolha_so_de_audio_nao_leva_o_texto_nem_a_hora_dela` (da 4.8) falhou duas vezes em umas dez rodadas, com a máquina cheia (a bolha com 208 em vez de 282). O `abrir_o_chat` do teste voltava na mesma volta em que a lista mudava de largura, antes do `refresh` que o `lstMensagens_resize` deixa para depois. Ele agora dá mais três voltas antes de devolver o chat (o app faz o mesmo na volta seguinte da tela). Um `refresh` seguido de uma, duas ou três voltas mantém os 282: a transcrição não muda a largura.

## Decisões
- **O erro da API embaixo do áudio**, como o web (o `mensagemErro`), e não na faixa do chat como o Kotlin. O 400 do servidor sem transcritor também tira o botão (o Kotlin), e o texto do servidor fica embaixo.
- **O botão desligado até o resultado ir ao banco** (o Kotlin o liga antes): ele não pisca com o "Transcrever" antes do "Transcrevendo...".
- **O repositório só existe com o banco** (como as mensagens): o resultado vai às mensagens dele.
- **A consulta segue enquanto a sessão for a mesma**, mesmo com o chat fechado (o Kotlin, no escopo do app): o texto já está no banco quando a conversa abre de novo.

## Pendências / próximos passos
- **👤 Teste:** com o transcritor no servidor de desenvolvimento, o texto aparecer embaixo do áudio (depende do serviço lá).
- A onda e a duração gravadas no envio: 4.19.

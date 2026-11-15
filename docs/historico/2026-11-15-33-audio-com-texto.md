# 2026-11-15 · 33 · Etapa 4.8: a bolha de áudio com texto (as duas conferências visuais da rodada 2)

- **Fluxo:** Anexos e mídia (etapa 4); cita "Aylis (antes Iron)" (a IR-67 nova, no doc 09)
- **Tipo:** código
- **Itens:** `TODO.md` 4.8 (duas linhas novas: a hora duas vezes e o texto antes do áudio); FC-405; ANX-10; IR-67 (nova)
- **Branch:** `lote/2026-11-15-r4-c` (saída da `iron` em `c609854`)
- **Commits:** `8ef3573` (o código, os testes e este registro); o seguinte marca o `TODO.md` e preenche este campo

## Contexto
A junção da rodada 2 (registro `2026-11-15-11`) pôs na mesma bolha o áudio da 4.8, a imagem da 4.7 e o arquivo da 4.10 e deixou duas conferências visuais para esta rodada:
1. a bolha de áudio com texto mostra a hora duas vezes (no player e embaixo da bolha);
2. os áudios aparecem em cima do texto mesmo quando o texto vinha antes deles.

O pedido: ver no web o que ele faz nos dois casos e fazer igual.

**Como o web faz** (`conversa-web`, `components/BolhaPadrao.vue`, `MessageContent.vue` e `MensagemStatus.vue`):
- o `BolhaPadrao` passa pelos `mensagem.conteudos` **na ordem** e põe cada um no `MessageContent`: o texto vira texto, o áudio vira o player (`AudioPlayerGravacao`/`AudioPlayerArquivo`), a imagem e o arquivo, as peças deles. Não há lugar fixo para o áudio: o texto que vem antes fica em cima;
- cada player recebe o `#audio-status`, um `MensagemStatus` com a hora (a variante `padrao`), e, depois de todos os conteúdos, a bolha põe outro `MensagemStatus`, só quando ela não é só de áudio (`v-if="!somenteAudio"`). A bolha com áudio e texto mostra a hora **duas vezes**, no player e embaixo.

## O que foi feito
- **A hora duas vezes:** é o que o web faz. Nada mudou; o teste novo confere as duas horas, para ninguém tirar uma achando que é engano.
- **O texto antes do áudio:**
  - `crates/conversa-modelo/src/audio.rs`: o `texto_antes_dos_audios(mensagem)`, verdadeiro quando algum conteúdo do texto (nem áudio, nem imagem, nem arquivo, que têm o lugar deles) vem antes do primeiro áudio à mostra. A bolha tem um texto só: o primeiro conteúdo dele decide, e o texto que vier depois do áudio vai junto (no web, ele ficaria embaixo).
  - `app/forms/chat/chat.json`: um segundo `Markdown` em cada bolha, **antes** do lugar dos áudios (`mdTextoAntesOutro` e `mdTextoAntesPropria`), escondido, com as mesmas propriedades do de baixo e o mesmo `on_link`. Nenhum componente existente mudou de nome nem de ordem.
  - `app/rust/src/telas/chat/ligacao.rs` (`preencher_a_bolha`): com áudio e o texto antes, o texto vai ao `Markdown` de cima; senão, ao de baixo, como antes. O outro sai da bolha, vazio (a linha que passa a outra mensagem não fica com o texto da de antes).
  - `app/rust/generated/`, `app/code-sync.json`: o `aylis-tool generate`.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a **IR-67** nova (abaixo).

### A IR-67: por que um segundo `Markdown`
A primeira ideia era trocar a ordem do texto e dos áudios na linha da lista. O Aylis não deixa, de dois jeitos (lido no código da `aylis-conversa`):
- o `MostTop`, que o layout encaixa antes do `Top`, poria o texto em cima sem mexer na ordem, mas o `auto_size` (o `auto_height_of` do `layout.rs`) só soma os filhos `Top` e `Bottom`: a bolha ficaria baixa demais;
- o `set_child_index` na linha muda a ordem, mas o `VirtualList::part` acha a peça da linha pelo caminho dos índices dos filhos do modelo: depois da troca, ele devolveria o texto no lugar dos áudios.

O contorno é o segundo `Markdown`. A proposta e o "pronto quando" estão no doc 09.

## Como foi verificado
- **`crates/conversa-modelo/src/audio.rs`, 1 teste de unidade:** `o_texto_vai_em_cima_dos_audios_quando_vem_antes_deles` (o texto antes e fora da ordem da lista; o áudio antes; o texto entre dois áudios; a localização e a figurinha contam como texto; a imagem e o arquivo antes não puxam o texto; sem áudio, só de áudio e a oculta).
- **`app/rust/tests/audio_no_chat.rs`:**
  - `o_texto_que_vem_antes_do_audio_fica_em_cima_dele_e_o_de_depois_embaixo_como_no_web` (novo): quatro mensagens, o texto antes e depois do áudio, na do Bruno e na minha; o texto no `Markdown` certo e o outro escondido e vazio; a hora no player e embaixo da bolha; a ordem na tela (o texto em cima do áudio ou embaixo, a hora no fim) e tudo dentro da bolha;
  - `a_bolha_com_texto_audio_imagem_e_arquivo_mostra_cada_um_no_seu_lugar`: o texto da mensagem com tudo vem antes do áudio (a ordem 1); agora a ordem conferida é o texto, o áudio, as peças e a hora;
  - `a_bolha_so_de_audio_nao_leva_o_texto_nem_a_hora_dela`: a só de áudio não mostra nenhum dos dois textos; o "Ouve este" (a ordem 1, antes do áudio) fica no de cima;
  - `fotos_do_texto_e_do_audio` (nova): a foto das quatro mensagens.
- **Comandos** (o `CARGO_TARGET_DIR` comum, com os `.rs` tocados antes de cada chamada):
  - `cargo fmt -p conversa-modelo -p conversa` e `cargo fmt --check`: limpos;
  - `cargo clippy -p conversa-modelo -p conversa --all-targets -- -D warnings` e o *clippy* de produção (`--lib --bins` com o `unwrap_used`, o `expect_used`, o `panic`, o `todo` e o `unimplemented`): limpos;
  - `cargo test -p conversa-modelo -p conversa`: **489 passaram, 0 falharam**, 32 ignorados (as fotos e os de servidor de verdade).
- **Provocações: 6 de 6 pegas** (o `provocar-lote.ps1`):
  - `audio.rs` do `conversa-modelo` (3, pegas no teste de unidade): o texto depois do áudio contado como antes (`>` no lugar do `<`); a imagem e o arquivo contados como texto; o último áudio no lugar do primeiro;
  - `ligacao.rs` do chat (3, pegas no `audio_no_chat`, três testes cada): a regra invertida; os dois `Markdown` trocados; o outro `Markdown` que não sai da bolha.
  - Não provocado: o `set_text` que esvazia o `Markdown` que sai. Ele só importa na linha reaproveitada por outra mensagem, que o teste não monta; escondido, o texto que sobrasse não aparece.
- **Fotos** (`CONVERSA_FOTOS`, `cargo test -p conversa --test audio_no_chat fotos -- --ignored`), olhadas antes e depois:
  - `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop\target\fotos\lote-c-r4\antes\chat-bolha-com-tudo.png`: o player em cima e o "Segue o áudio, a foto da praia e o contrato." embaixo dele, embora o texto seja a ordem 1;
  - `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop\target\fotos\lote-c-r4\depois\chat-bolha-com-tudo.png`: o texto em cima, depois o player, a praia, o contrato e a hora;
  - `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop\target\fotos\lote-c-r4\antes\chat-audio-transcricao.png` e `...\depois\chat-audio-transcricao.png`: iguais (só áudios, com a transcrição embaixo de cada um; nada a mudar);
  - `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop\target\fotos\lote-c-r4\depois\chat-texto-e-audio.png` (nova): "Primeiro o texto, depois o áudio" em cima do player, "O áudio veio antes deste texto" embaixo dele, o mesmo nas minhas; a hora no player e embaixo de cada bolha.

## Decisões
- **A hora duas vezes fica**, como o web. A só de áudio continua com uma (a do player).
- **O caso comum é o do web:** o `enviarMensagemComConteudos` do `stores/chat.ts` do web põe o texto primeiro (a ordem 1) e os arquivos depois. O texto com um arquivo de áudio que vem do web, então, é o texto antes do áudio: era o caso que o app mostrava ao contrário.
- **Um texto só por bolha:** com o editor de blocos do web (os `blocos`, na ordem em que foram compostos), dá para mandar texto, áudio e texto de novo, e o web mostraria os três na ordem; aqui o texto todo vai ao lugar do primeiro.
- **As imagens e os arquivos não mudaram:** seguem embaixo do texto e dos áudios, que é o que o envio comum do web produz (o texto antes dos arquivos). Pelo editor de blocos, a imagem pode vir antes do texto; fica como pendência (abaixo), fora do que a rodada pediu.

## Pendências / próximos passos
- A IR-67 no Aylis (doc 09).
- A imagem e o arquivo que vêm antes do texto (ou antes do áudio) ainda aparecem embaixo: o mesmo caso, com as peças. Com a IR-67 resolvida, a bolha pode seguir a ordem inteira.

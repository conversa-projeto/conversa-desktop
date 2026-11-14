# 2026-11-14 · 05 · Etapa 4.4: o tipo de conteúdo do anexo

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.4; FC-402; ANX-03
- **Branch:** `lote/2026-11-14-b`
- **Commits:** (preencher)

## Contexto
O `PUT /anexo` leva o `tipo` do conteúdo (doc 01 §8.1): imagem 2, arquivo 3, áudio 4, gravação 5. O servidor não tem tipo de vídeo: o vídeo vai como arquivo, e o web, o Kotlin e o servidor contam como vídeo o conteúdo 3 com a extensão `mp4`, `webm`, `ogg`, `mov`, `m4v` ou `mkv` (`mensagens.ts`, `EXTENSOES_VIDEO`; a permissão "video" sai daí).

O web decide pelo MIME do navegador (`stores/chat.ts`: `image/` → 2, `audio/` → 4, o resto → 3), e o Kotlin também (`tipoPorMime` do `Chat.kt`, chamado pelo `FontesArquivo.kt`). No Windows, o MIME sai da extensão do nome. O `TODO.md` pede mais: pelo conteúdo (a assinatura) e pelo MIME.

**A 4.4 veio antes da 4.2**, fora da ordem do `TODO.md`: o `tipo` do `PUT /anexo` da 4.2 sai daqui.

## O que foi feito
- **`crates/conversa-modelo/src/tipo_de_anexo.rs` (novo):**
  - o `classificar_arquivo(nome, cabeca, gravacao)`: a gravação do microfone é sempre 5; o resto, pela assinatura dos primeiros 64 KiB (`TAMANHO_DA_CABECA`) e, sem assinatura conhecida, pela extensão;
  - as assinaturas:
    - imagem: PNG, JPEG, GIF, WebP, BMP (com o tamanho do cabeçalho DIB conferido: "BM" no começo de um texto não é bitmap), ICO e AVIF;
    - áudio: MP3 (com e sem ID3; as etiquetas ID3 são puladas em laço, e o que vem depois delas pode ser FLAC ou AAC), AAC (ADTS), FLAC, WAV, AIFF, AMR, MIDI, M4A, Ogg com Opus, Vorbis, Speex ou FLAC, e o WebM e o Matroska só com trilhas de áudio;
    - vídeo: MP4, MOV, WebM, Matroska, Ogg com Theora, AVI, 3GP e MPEG;
    - o resto: PDF, ZIP, RAR, 7z, gzip, OLE (o `doc` e o `xls` antigos), HEIC e TIFF;
  - o MP4 genérico (`isom`, `mp42`…) olha as trilhas (`hdlr` `vide` ou `soun`) quando o `moov` está na cabeça. Sem elas, a extensão desempata (`.m4a` é áudio). O mesmo vale para o 3GP do celular antigo e para o Matroska;
  - a extensão do envio: a do nome, se for do formato (`jpeg` fica `jpeg`); senão, a do formato (a foto `foto.txt` vai `png`; o vídeo `filme.bin` vai `mp4`, e quem recebe mostra o tocador; o PDF `musica.mp3` vai `pdf`). No ZIP e no OLE, a extensão do nome diz o documento (`docx`, `xlsx`) e fica, se não for a de uma mídia (o ZIP `filme.mp4` vai `zip` e não passa por vídeo). **O nome do arquivo nunca muda**;
  - sem assinatura, vale o MIME da extensão (`mime_pela_extensao`), e só para o áudio: a imagem sem assinatura vai como arquivo (decisões);
  - o `extensao_do_nome` (≈ K `extensaoDe`): sem a pasta, depois do último ponto, minúscula, até 10 caracteres (a coluna `extensao` é `varchar(10)`);
  - o `mime_do_envio`, para o `Content-Type` do envio da 4.2: o HTML, o SVG, o XML e o *script* vão como `application/octet-stream` (a URL assinada abre direto do armazenamento, e um HTML com o MIME dele rodaria lá);
  - o `TipoDoArquivo::eh_video`.
- **`crates/conversa-modelo/src/permissoes.rs`:** a `EXTENSOES_DE_VIDEO` ficou `pub(crate)`, para as duas regras usarem a mesma lista.
- **`crates/conversa-dados/src/anexos.rs` (novo):**
  - o `AnexoLocal` (≈ K `AnexoLocal` do `FontesArquivo.kt`): o caminho, o nome, o tamanho, o tipo, a extensão e o MIME;
  - o `AnexoLocal::descrever(caminho, gravacao)`: lê o tamanho e só os primeiros 64 KiB do arquivo, e recusa a pasta (é disco: quem chama roda fora da thread da tela);
  - o `nome_seguro` (≈ K `nomeSeguro`): sem a pasta, sem caracteres de controle nem `:`, nunca vazio, `.` ou `..`, e com até 255 caracteres (a coluna `nome` é `varchar(255)`), guardando a extensão.
- **`crates/conversa-dados/src/lib.rs`:** exporta o `AnexoLocal`, o `LIMITE_DO_NOME` e o `nome_seguro`.

## Como foi verificado
- **`conversa-modelo` (`tipo_de_anexo`, 11 novos):**
  - as imagens, os áudios e os vídeos pela assinatura, com a extensão e o MIME;
  - a gravação sempre 5, com e sem assinatura;
  - o resto como arquivo (o `docx` com o MIME dele, o HEIC e o TIFF);
  - **a extensão errada:** a foto `.txt`, o MP3 `.png`, o vídeo `.bin`, o PDF `.mp3`, o ZIP `.mp4`, o texto `.png`, a extensão em maiúsculas e o arquivo sem extensão;
  - sem assinatura: o WMA vai como áudio, o MP4 de lixo continua vídeo para quem recebe, o SVG vai como arquivo e sem o MIME dele no envio;
  - o MP4 sem trilhas na cabeça desempata pela extensão; com vídeo e som, é vídeo;
  - 6.000 etiquetas ID3 seguidas não estouram a pilha;
  - a extensão do nome e o MIME do envio.
- **`conversa-dados` (`anexos`, 5 novos, com arquivos numa pasta temporária):**
  - a foto `foto.txt` descrita como imagem `png`;
  - o arquivo maior que a cabeça tem o tamanho todo e o tipo pelo começo;
  - a pasta e o arquivo que não existe não são anexo;
  - o nome seguro nunca sai da pasta, e o nome comprido encurta guardando a extensão.
- `cargo fmt`, os dois *clippy* (o `--all-targets -D warnings` e o de produção sem `unwrap`/`expect`/`panic`) e os testes do `conversa-modelo` (92) e do `conversa-dados` (todos) passaram.
- **Provocações: 15, e 15 pegas** (cada arquivo restaurado e o hash conferido):
  - no modelo: o áudio por extensão trocado pela imagem; a imagem como arquivo; a gravação como áudio; a extensão sem o limite de 10; o HTML com o MIME dele no envio; a extensão do nome sempre mantida; o contêiner mantendo a extensão de mídia; a etiqueta ID3 maior que a cabeça; o que vem depois do ID3 sem ser áudio; o BMP sem conferir o DIB; a trilha de vídeo contada como som;
  - nos dados: o nome com caracteres de controle; a pasta aceita como arquivo; o nome comprido sem guardar a extensão; o nome com a pasta do Windows.
  - Na primeira rodada passou uma: a etiqueta ID3 maior que a cabeça devolvendo "sem assinatura". O teste usava o nome `.mp3`, e a extensão dava o mesmo tipo. O teste agora usa `.bin`, e a troca foi pega.
- **A linha "Teste:"** desta seção pede só os testes por tipo e o da extensão errada: feita com os testes acima.

## Decisões
- **O conteúdo decide antes da extensão:** a foto com a extensão errada chega como foto, e o PDF chamado `.mp3` não vira um tocador quebrado em quem recebe. O web e o Kotlin decidem só pelo MIME da extensão.
- **A extensão do envio é a do formato quando o nome tem outra:** é ela que o web, o Kotlin e o servidor leem para decidir o vídeo (e a permissão "video"). O nome do arquivo fica como a pessoa deu.
- **A imagem sem assinatura vai como arquivo**, e o SVG também: quem recebe não a mostraria (o desktop e o Android não mostram SVG), e o SVG é texto que pode levar *script*. O web manda o SVG como imagem.
- **O HEIC e o TIFF vão como arquivo:** quase nenhum lado os mostra.
- **Sem assinatura, a extensão de áudio vale áudio:** há formatos que a assinatura daqui não conhece (o WMA, por exemplo), e o tocador de quem recebe pode abrir.
- **O MIME vem de uma tabela no código**, e não do registro do Windows: o resultado é o mesmo em toda máquina e cabe num teste.
- **Um perfil de build só deste lote (`lote-b`), no target comum:** os quatro agentes usam o mesmo `CARGO_TARGET_DIR`, e o cargo dá aos crates do *workspace* o mesmo nome de artefato em todas as worktrees (o *hash* usa o caminho relativo à raiz). Um build do lote C pôs no `target/debug` o `conversa-modelo` dele (com o `caminho_de_anexo.rs` e sem o `tipo_de_anexo.rs`), e os testes deste lote compilaram contra ele. Os comandos deste lote passaram a usar `cargo <comando> --config "profile.lote-b.inherits='dev'" --profile lote-b` (o `clippy` só aceita o `--config` depois do comando): os artefatos ficam em `target/lote-b/`, no mesmo target, e nenhum lote pisa no outro. As provocações usam uma cópia do script com o perfil.

## Pendências / próximos passos
- **A 4.2** (o envio) usa o `AnexoLocal` e o `mime_do_envio`.
- **Para quem junta as branches:** os testes de cada lote podem ter rodado com crates de outro lote no `target/debug` comum; a verificação completa na `iron`, depois da junção, é a que vale.

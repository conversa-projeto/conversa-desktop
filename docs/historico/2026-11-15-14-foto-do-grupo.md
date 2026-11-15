# 2026-11-15 · 14 · Etapa 4.7: a foto do grupo pelos downloads

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.7 (a linha da foto do grupo, pendência da junção da rodada 1); FC-404; ANX-04; FC-217 (2.23); S45
- **Branch:** `lote/2026-11-15-r3-a` (da `iron` em `a88095b`)
- **Commits:** `9e47315`

## Contexto
O painel "Dados do grupo" (2.14, 2.23) mostrava a imagem do grupo só quando eu a tinha posto com o painel aberto (a `FotoPosta`, o JPEG que subiu). A imagem de outro membro, ou a que já estava antes de o painel abrir, ficava na inicial: o `avatar_url` esperava os downloads da Etapa 4 (o comentário do `GrupoNaTela`).

O web põe o `avatar_url` (a URL assinada do objeto, que vale 600 s) direto na `<img>`. O servidor põe o identificador do anexo no fim do nome do objeto (`conversa/<data>/<identificador>`, `src/anexos.ts:111`), e o `GET /anexo?identificador=` dá a URL de qualquer anexo pronto (`urlAnexo`).

## O que foi feito
- **`app/rust/src/telas/dados_do_grupo/mod.rs`:**
  - o `identificador_da_imagem(avatar_url)`: o último pedaço do caminho, sem a consulta e o `#`, só se casar com `^[0-9a-f]{64}$` (S45). O resto (maiúsculas, um caractere a mais ou a menos, a barra no fim, a extensão, o `..`) não vira pedido nem caminho no cache;
  - o `GrupoNaTela::imagem`: o identificador da imagem do grupo, sem o emoji (o emoji tira a imagem);
  - o `FotoPosta::e_a_do_grupo` passou a usar o `identificador_da_imagem` (o mesmo critério, agora com a validação).
- **`app/rust/src/telas/dados_do_grupo/ligacao.rs`:**
  - a foto do avatar do alto tem uma origem: a que eu pus (`Posta`, na hora, como antes) ou a do `avatar_url` (`Baixada`, pelo identificador). Ela troca só quando a origem muda;
  - a `Baixada` passa pelo `miniaturas::carregar` da 4.7: o `downloads().baixar` da 4.5 (o cache, ou o `GET /anexo` e o armazenamento, com o SHA-256 conferido) e o `preparar_a_imagem` fora da tela, em até `LADO_DO_AVATAR` (256 px). Até chegar, a inicial. A que chega só vai ao avatar se ainda for a do painel aberto (o emoji, o "Remover" ou outra imagem no meio a descartam). A que não baixa ou não abre deixa a inicial;
  - o painel que abre começa sem foto (a do painel de antes não vale para o avatar novo).
- **`app/rust/tests/dados_do_grupo.rs`:** o servidor falso com o `DownloadsFalsos` e o núcleo com o cache dos anexos.

## Como foi verificado
- **`app/rust/src/telas/dados_do_grupo/mod.rs` (1 novo, 1 aumentado):**
  - `o_identificador_da_imagem_e_o_fim_do_avatar_url_validado`: com a consulta, sem ela, com o `#`, e oito que não valem;
  - `a_foto_que_eu_pus_so_aparece_enquanto_ela_e_a_imagem_do_grupo`: também a `imagem` do estado (a de qualquer membro, nunca com o emoji, só com o identificador válido).
- **`app/rust/tests/dados_do_grupo.rs` (3 novos):**
  - **`a_imagem_do_grupo_vem_pelos_downloads_e_fica_no_cache`:** o grupo da lista com o `avatar_url` de outro membro; o painel mostra a imagem, com um `GET /anexo` e uma entrega do objeto, e ela fica em `cache\<identificador>`; fechado e aberto de novo, mostra a do cache sem outro pedido; o emoji a tira;
  - **`a_imagem_que_chega_depois_do_emoji_nao_volta_ao_avatar`:** o armazenamento segura a imagem 800 ms; o emoji no meio; ela chega (no cache) e não vai ao avatar;
  - **`o_avatar_url_sem_identificador_valido_nao_pede_nada`:** o identificador em maiúsculas: nenhum `GET /anexo`, nada no cache, a inicial no avatar e o "Remover" à mostra (o grupo tem imagem).
- Os testes de antes do painel (o "Imagem" que sobe e aparece na hora, o emoji, o "Remover") seguem iguais.
- **Provocações: 12, e 12 pegas** (cada arquivo restaurado e o hash conferido):
  - na tela: a imagem que chega depois do emoji posta assim mesmo (sem o `ainda`); a imagem do `avatar_url` que não é pedida; o painel aberto de novo com a origem do de antes (sem o reinício no `abrir`); a origem baixada que nunca é a mesma (o download repetido a cada estado: dois `GET /anexo`); o `avatar_url` ignorado; o "sem imagem" que não limpa o avatar; a origem que não é guardada; a foto posta que não aparece;
  - nas regras: o emoji que não tira a imagem; o identificador sem a validação (só não vazio); a validação do caminho inteiro; o `e_a_do_grupo` que aceita qualquer imagem.
- **As P4 a P12 rodaram depois, numa segunda volta:** na primeira, o disco caiu para 8,1 GB livres no meio da P3, sem executável de teste com mais de 60 min para apagar, e parei de compilar. Com o disco em 19 GB, rodaram as nove. Duas foram repetidas: a P4 deu o E0599 da corrida do `target` comum (o `enviar_com_legenda` de outro lote), e a P10 não compilou na primeira forma (`!nome.is_empty().then(...)`, a precedência do `!`); com os parênteses, foi pega.
- `cargo fmt`, os dois `clippy` (`-D warnings` e o de produção) no `conversa`, e os testes dele: tudo verde.

## Decisões
- **Pelo identificador, e não pela URL do `avatar_url`:** a URL assinada vale 600 s a partir de quando a lista foi lida, e o download não sabe a idade dela. No Garage (o armazenamento do servidor desde o `d9b2646`), a URL vencida volta 400 `InvalidRequest`, e não o 403 do MinIO que o download renova. O `GET /anexo` dá uma URL nova, e o cache evita o pedido nas próximas vezes.
- **A que eu pus continua primeiro:** aparece na hora, sem esperar o download.
- **A lista das conversas** continua com a inicial ou o emoji nos grupos com imagem: a linha não baixa avatares ainda (a mesma regra serve a ela, e aos avatares das pessoas, quando entrarem).

## Pendências / próximos passos
- Os avatares da lista das conversas, do cabeçalho do chat e das pessoas (o `avatar_url` dos contatos e dos membros) pelo mesmo caminho.
- **Achado de fora deste bloco:** o `DownloadsRepositorio::baixar` (4.5) renova a URL guardada só no 403 do MinIO. Com o Garage, a URL vencida volta 400, e o download falha em vez de pedir outra. A URL guardada é trocada 1 min antes de vencer, então o caso é raro. Fica para quem mexer na 4.5.

## App legado (remendos opcionais)
_(nada)_

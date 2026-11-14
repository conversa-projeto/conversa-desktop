# 2026-11-14 · 08 · Etapa 4.5: as URLs assinadas e o cache dos anexos

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.5; FC-403; ANX-14; DSK-31 (o identificador validado); S45 e S4 (doc 08)
- **Branch:** `lote/2026-11-14-c` (lote C da rodada de 2026-11-14, saída da `iron` em `285b183`)
- **Commits:** (preencher)

## Contexto
Para mostrar ou abrir um anexo, o app pede a URL assinada ao servidor e baixa o arquivo dela (doc 01 §8.3):
- `GET /anexo?identificador=` devolve `{url}`, um GET assinado do MinIO que vale **600 s**;
- o servidor não confere se a conta participa de alguma conversa com o anexo (S4): o identificador inteiro é a chave do anexo;
- o servidor aceita **qualquer texto** como identificador (S45) e o põe no nome do objeto. Um conteúdo `..\..\x` viraria caminho fora do cache se o app o usasse direto (o FMX antigo fazia isso, doc 04 #26).

O Kotlin guarda a URL até 1 min antes de vencer (`AnexosRepositorio.url`, `esquecerUrl`) e baixa para o cache com um `.part` renomeado no fim, pedindo outra URL uma vez no 403 (`ArquivosLocais.baixar`). O web guarda a URL pela validade que vem nela (`X-Amz-Date` + `X-Amz-Expires`, `useAttachments.ts`), com a mesma margem de 1 min. Nenhum dos dois confere o SHA-256 do que baixou.

Este bloco traz o núcleo do download, sem tela: as bolhas de imagem, áudio e vídeo (4.7, 4.8, 4.11) e o "Baixar" (4.10) vão usá-lo. A cota, a limpeza LRU, o lugar do cache no `%LOCALAPPDATA%` e o "Limpar cache" são da 4.6 (registro `2026-11-14-09`).

## O que foi feito
- **`crates/conversa-modelo/src/caminho_de_anexo.rs` (novo):** o que de um anexo pode virar caminho de arquivo.
  - **`IdentificadorDeAnexo`:** só existe pelo `validar`, que aceita só `^[0-9a-f]{64}$` (64 caracteres de `0-9` e `a-f`; nada de maiúsculas, espaços, barras, pontos nem quebra de linha). O `como_texto` dá o inteiro. O `Debug` e o `resumo` mostram só os 8 primeiros: o inteiro dá a URL do anexo a qualquer conta (S4) e é o conteúdo da mensagem, que não vai ao registro.
  - **`e_identificador_valido`:** a mesma regra, para quem só quer saber. **O lote B usa esta validação** no envio (4.2).
  - **`nome_de_arquivo_seguro`:** o `nome` do servidor pronto para nome de arquivo no Windows (≈ K `nomeSeguro`, com as regras do Windows): só a última parte (sem subir nem descer pastas); os caracteres de controle, os de direção do texto (que disfarçam a extensão) e os proibidos (`<>:"/\|?*`; o `:` abriria um *stream* alternativo) viram `_`; sem os espaços do começo e os pontos e espaços do fim; `CON`, `NUL.txt`, `com1.log` ganham um `_`; até 150 caracteres, mantendo a extensão; o vazio vira "arquivo". O cache não usa o nome; quem salva com ele é o "Baixar" (4.10).
  - **`TAMANHO_MAXIMO_DO_ANEXO`:** 1 GiB (doc 01 §8.2).
- **`crates/conversa-rede/src/api.rs`:** a seção nova `// --- Anexos: baixar (doc 01 §8) ---`, depois da "Sistema", com o `url_do_anexo`: `GET /anexo?identificador=`, só com o `IdentificadorDeAnexo` (o tipo obriga a validar antes de a URL ser montada). Volta o `UrlAnexoDto` que já existia (`dto/anexo.rs`, com a *fixture* `anexo-url.json` desde a 1.10): o `dto/anexo.rs` não mudou. Os tipos vão pelo caminho inteiro (`conversa_modelo::caminho_de_anexo::…`, `crate::dto::UrlAnexoDto`), para não mexer nos `use` do começo do arquivo, que os outros lotes também mudam.
- **`crates/conversa-dados/src/downloads.rs` (novo):** o `DownloadsRepositorio`, no núcleo (`nucleo.downloads()`).
  - **`url(identificador)`:** a guardada enquanto serve, ou outra do `GET /anexo`. Fica na memória pelo identificador (o conteúdo não muda; a URL vence), por 600 s − 60 s a partir de quando chegou, pelo relógio do núcleo (o `Relogio`, que os testes controlam).
  - **`guardar_url` e `esquecer_url`:** a URL de leitura que veio por outro caminho (a resposta `existe` do `PUT /anexo`, os itens do `GET /anexos`) vale os mesmos 600 s; a esquecida (a imagem que não carregou) faz a próxima vir do servidor.
  - **`baixar(identificador)`:** devolve o arquivo no cache e, se ele ainda não está lá:
    1. pede a URL (a guardada ou outra);
    2. baixa aos pedaços pela URL assinada, **sem o `Authorization`** (o cliente HTTP só põe o token embaixo do `/api/` do servidor configurado, 1.8), e grava num temporário em outra thread (`spawn_blocking`), calculando o SHA-256 enquanto grava (`sha2`, em *streaming*: o arquivo não fica na memória);
    3. o `sync_all` antes do renomear (depois de uma queda de energia, o cache não fica com um arquivo pela metade);
    4. **só renomeia para `<cache>\<identificador>` se o SHA-256 for o identificador**. O que não confere, o que passa de 1 GiB (pelo `Content-Length` ou contando os bytes) e o que a rede derrubou não entram no cache, e o temporário some (o `Parcial` se apaga quando largado: também no download largado no meio).
  - **A URL vencida:** o 403 do MinIO esquece a URL e pede outra **uma vez**; o segundo 403 volta como erro.
  - **O identificador** passa pelo `validar` antes de tudo, em todas as entradas (`url`, `baixar`, `guardar_url`, `esquecer_url`): o inválido não vira pedido, caminho nem chave, e só "identificador de anexo recusado (S45)" vai ao registro.
  - **`ErroDownload`:** `IdentificadorInvalido`, `Url` (o `GET /anexo`: 404, 400 do upload não concluído, a rede), `Baixar` (a URL assinada), `Corrompido`, `Disco` e `SemCache`.
  - **O erro do MinIO** fica com o status como veio: ele responde em XML (`<Error>…`), que a classificação da API tomaria pela página do nginx (`ServidorIndisponivel`). O 502 a 504 é o armazenamento fora.
- **`crates/conversa-dados/src/cache_de_anexos.rs` (novo):** o `CacheDeAnexos`, uma pasta com um arquivo por anexo, de nome igual ao identificador validado.
  - O temporário é `<identificador>.<n>.parcial`, na mesma pasta (o renomear fica no mesmo disco).
  - O `guardar` confere e renomeia com uma trava: se outro download do mesmo anexo chegou antes, fica o que já está (o conteúdo é o mesmo, e ele pode estar aberto), e o temporário é apagado.
  - Ao abrir, os `.parcial` que sobraram de um app fechado no meio somem.
- **`crates/conversa-dados/src/nucleo.rs`:** o `ConfigDoNucleo::cache_de_anexos` (`None` por enquanto no app; o `do_sistema` abre a pasta na 4.6) e o `Nucleo::downloads`.
- **`crates/conversa-dados/src/lib.rs`:** os módulos e os `pub use` (`CacheDeAnexos`, `ErroDoCache`, `DownloadsRepositorio`, `ErroDownload`).
- **`Cargo.toml` e `crates/conversa-dados/Cargo.toml`:** o `sha2 = "0.10"` (as linhas combinadas com o lote B, iguais nos dois). O `sha2` 0.10.9 já estava no `Cargo.lock` (vinha por outras dependências); o lock ganhou só a linha do `conversa-dados`.

## Como foi verificado
- **`crates/conversa-modelo/src/caminho_de_anexo.rs` (4 novos):**
  - só o SHA-256 em hexadecimal minúsculo passa (recusados: o vazio, `..\..\x`, `../../x`, `C:\Windows\x`, as maiúsculas, 63 e 65 caracteres, com `\n`, com espaço, com `g`, `z`, `.`, `/`, o `é` que fecha 64 bytes, o `%2e%2e%2f`);
  - o `Debug` mostra só o começo;
  - o nome: só a última parte, os proibidos, o `:` do *stream*, a quebra de linha, a marca de direção, os nomes de aparelho, os pontos do fim, o vazio;
  - o nome comprido: cortado em 150 com a extensão, sem ponto nem espaço no fim.
- **`crates/conversa-dados/src/cache_de_anexos.rs` (2) e `downloads.rs` (1):** os parciais que sobraram somem ao abrir; o segundo `guardar` fica com o primeiro; o resumo em hexadecimal minúsculo.
- **`crates/conversa-dados/tests/downloads.rs` (novo, 10):** o núcleo com um servidor falso que faz a API (`GET /anexo`, com a assinatura `s<n>` em cada URL) e o MinIO (`/storage/conversa/2026/11/14/<identificador>`, com o 403 em XML da URL vencida):
  - **`baixa_para_o_cache_com_o_sha256_conferido_e_sem_o_token_na_url_assinada`:** 155 kB baixados para `<cache>\<identificador>`, sem temporário sobrando; o `GET /anexo` com o identificador e o `Bearer`, o GET da URL assinada sem `Authorization`; o segundo pedido vem do cache, sem rede;
  - **`a_url_fica_guardada_ate_1_min_antes_dos_600_s`:** a mesma URL até os 539 s, outra aos 540; a esquecida dá outra; a guardada por fora vale sem pedido;
  - **`a_url_vencida_e_trocada_por_outra_uma_vez`:** o 403 da `s1` e o download pela `s2`;
  - **`a_segunda_url_vencida_para_no_erro`:** dois `GET /anexo`, dois downloads, o 403 no erro e nada no cache;
  - **`o_identificador_que_nao_e_sha256_e_recusado_sem_pedido_e_sem_arquivo`** (a linha "Teste:"): o `..\..\x`, o `../../x`, o `..\..\..\Windows\System32\drivers\etc\hosts`, o `C:\Users\Public\x` e os quase SHA-256 são recusados no `baixar` e no `url`, ignorados no `guardar_url` e no `esquecer_url`; nenhum pedido sai, o cache fica vazio e nada aparece fora dele;
  - **`o_arquivo_corrompido_no_download_nao_entra_no_cache`** (a linha "Teste:"): o conteúdo trocado volta `Corrompido`, sem o anexo nem o temporário; com o servidor certo, o original baixa;
  - **`a_conexao_que_cai_no_download_nao_deixa_arquivo`**, **`o_anexo_que_o_servidor_nao_tem_volta_o_erro_da_api`** (o 404 com o texto, sem ir ao MinIO), **`dois_downloads_do_mesmo_anexo_ficam_com_um_arquivo`** (a bolha e o visualizador ao mesmo tempo) e **`sem_a_pasta_do_cache_nada_baixa`**.
- **Provocações: 13 de 13 pegas** (cada uma desfeita, conferida com o hash e testada de novo):
  1. o `b'a'..=b'f'` virou `b'a'..=b'z'` (aceitar o `g`): `so_o_sha256_em_hexadecimal_minusculo_e_aceito`;
  2. o `len() ==` virou `<=` (aceitar o curto, inclusive o vazio): o mesmo teste;
  3. o `validar` aceitando tudo: `o_identificador_que_nao_e_sha256_e_recusado_sem_pedido_e_sem_arquivo`;
  4. sem conferir o SHA-256: `o_arquivo_corrompido_no_download_nao_entra_no_cache`;
  5. a URL guardada pelos 600 s inteiros, sem a margem: `a_url_fica_guardada_ate_1_min_antes_dos_600_s`;
  6. sem renovar no 403: `a_url_vencida_e_trocada_por_outra_uma_vez` e `a_segunda_url_vencida_para_no_erro`;
  7. o `esquecer_url` e o 403 sem esquecer a URL: os mesmos três;
  8. o que já está no cache baixado de novo: `baixa_para_o_cache_…` (o segundo pedido foi à rede);
  9. o `<` virou `<=` na validade (a URL servindo no segundo exato em que deixa de servir): `a_url_fica_guardada_…`;
  10. o temporário sem apagar: `o_arquivo_corrompido_…` ("nem o anexo nem o temporário");
  11. o segundo `guardar` por cima do primeiro: `guardar_renomeia_e_o_segundo_fica_com_o_primeiro`;
  12. os parciais que sobraram sem apagar ao abrir: `os_parciais_que_sobraram_somem_ao_abrir`;
  13. o parâmetro `id` no lugar de `identificador` (o servidor falso só assina com o `identificador`; sem ele, dá o 500 de rota desconhecida): seis testes de `downloads.rs`.
  - **Sem provocação:** o limite de 1 GiB (provar pediria baixar mais de 1 GiB ou um `Content-Length` falso; o falso do `conversa-testes` sempre manda o tamanho certo).
- `cargo fmt`; `cargo clippy -p <crate> --all-targets -- -D warnings` e a regra de produção (sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented`) no `conversa-modelo`, no `conversa-rede` e no `conversa-dados`: limpos. `cargo test -p conversa-modelo -p conversa-rede -p conversa-dados`: tudo passou (85 do modelo, os da rede, 38 da biblioteca do `conversa-dados` e os 10 novos). A verificação completa (`ferramentas/verificar.ps1`) é do agente que junta os lotes.
- **O `target` dividido com os outros lotes:** os crates de duas worktrees do mesmo repositório têm o mesmo hash no cargo (o caminho conta a partir da raiz do *workspace*), e um lote que compila depois do outro troca o `.rlib` dele. Uma rodada de testes compilou contra o `conversa-modelo` de outro lote ("could not find `caminho_de_anexo`"); depois de atualizar a data dos fontes deste bloco, tudo compilou e passou. Quem junta os lotes não tem o problema (uma worktree só).
- **Sem tela neste bloco:** nenhuma foto.

## Decisões
- **O identificador validado é um tipo** (`IdentificadorDeAnexo`), não um `String` conferido: a rota (`url_do_anexo`) e o cache só o recebem já validado, e o compilador não deixa um caminho pular a conferência. As entradas públicas do repositório recebem o texto (o `conteudo` da mensagem, como veio) e validam primeiro.
- **A validade da URL conta de quando ela chegou** (600 s − 60 s), como o Kotlin. O web lê o `X-Amz-Date` da URL: com o relógio do computador adiantado ou atrasado, os dois erram; o 403 de uma URL que venceu antes da hora é renovado uma vez de qualquer jeito.
- **Conferir o SHA-256 do que baixou** (o web e o Kotlin não conferem): o identificador é o SHA-256 do conteúdo (doc 01 §8.2), então o arquivo que não confere não é aquele anexo (corrompido no caminho, ou um servidor que troca o conteúdo). Ele não entra no cache, e o cache nunca guarda um arquivo pela metade.
- **O limite de 1 GiB no download:** o SHA-256 só confere no fim, e sem limite um servidor podia encher o disco antes disso.
- **O erro do MinIO fora da classificação da API:** o corpo dele é XML, e o `ErroApi::classificar` acharia que é a página do nginx (o 403 viraria "servidor indisponível" e a URL vencida não seria renovada). O status fica como veio.
- **Sem juntar dois downloads do mesmo anexo:** os dois baixam, e o segundo `guardar` fica com o primeiro. Baixar duas vezes ao mesmo tempo é raro (a bolha e o visualizador), e juntar pediria uma trava por identificador.
- **O cache é uma pasta com o identificador por nome** (`<cache>\<identificador>`, a linha do `TODO.md` e o doc 07 §3.5); o nome do anexo nunca entra no caminho. A pasta de verdade (`%LOCALAPPDATA%\Conversa\cache\anexos`) é da 4.6.
- **A linha do registro do cliente HTTP** mostra o caminho da URL assinada, que tem o identificador no fim (`/storage/conversa/AAAA/MM/DD/<identificador>`), sem a assinatura. É assim desde a 1.8 e no Kotlin (`RegistroHttp`); este bloco não mudou a camada HTTP. O que este código registra leva só os 8 primeiros caracteres.

## Pendências / próximos passos
- **A 4.6:** a pasta no `%LOCALAPPDATA%`, a cota com a limpeza LRU, o "Limpar cache" e o fim da sessão apagando o cache (registro `2026-11-14-09`).
- **O "Baixar" para `Downloads\Conversa`** (4.10) entra neste repositório, copiando do cache com o `nome_de_arquivo_seguro` e o Mark-of-the-Web.
- **As telas** (4.7 em diante) chamam o `baixar` no runtime do núcleo e mostram o arquivo do caminho devolvido.

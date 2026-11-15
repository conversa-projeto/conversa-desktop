# 2026-11-15 · 31 · Etapa 4.5: a URL vencida do Garage

- **Fluxo:** Anexos e mídia (etapa 4); cita "Sincronização com servidor e web" (a nota do Garage no doc 01)
- **Tipo:** correção
- **Itens:** `TODO.md` 4.5 (linha nova) e, do mesmo defeito, o envio da 4.2; FC-403; ANX-14; o achado do lote A da rodada 3 (registro `2026-11-15-14`)
- **Branch:** `lote/2026-11-15-r4-c` (saída da `iron` em `c609854`)
- **Commits:** `fbc6549` (o código, os testes e este registro), o commit seguinte (a marca no `TODO.md` e este campo)

## Contexto
O servidor trocou o MinIO pelo Garage no `d9b2646`, e o servidor de desenvolvimento usa o Garage desde a rodada 2 de 2026-11-15 (memória "Garage no dev"). As URLs continuam pré-assinadas S3, mas a resposta à URL vencida mudou:
- o MinIO respondia **403** `AccessDenied` ("Request has expired");
- o Garage responde **400** `InvalidRequest` ("Date is too old") e deixa o 403 para a assinatura que não confere.

O `DownloadsRepositorio::baixar` (4.5) só esquecia a URL e pedia outra no 403. Com o Garage, o download da URL vencida falhava em vez de renovar. O lote A da rodada 3 achou o defeito (registro `2026-11-15-14`), e a junção o deixou para esta rodada (registro `2026-11-15-23`). O caso é raro: a URL guardada é trocada 1 min antes dos 600 s. Mas acontece com a URL que chega por outro caminho (o `existe` do `PUT /anexo`) e com o relógio do computador adiantado ou atrasado.

**Como as referências fazem:**
- **Kotlin** (`reescrita`, `0c22e37`): o `urlAssinadaRecusada(codigo)` do `AnexosRepositorio.kt` vale para o 400 e o 403. O `ArquivosLocais.baixar` esquece a URL e tenta **uma vez** mais; o `FetcherAnexo` (as imagens) faz o mesmo; o envio (`incluir`) também pede outra uma vez com o 400 e o 403.
- **Web** (`361716d`): o `renovarAnexoUrl` do `useAttachments.ts` não olha o status. Qualquer erro ao carregar a mídia apaga a URL e pede outra, uma vez a cada 60 s por anexo. Desde o Garage, ele também lê a validade da própria URL (`X-Amz-Date` + `X-Amz-Expires`).

O desktop segue o Kotlin: o 400 e o 403 da URL assinada renovam uma vez, e a recusa da nova é o erro, sem laço. O mesmo defeito estava no `PUT` do envio (4.2), que só tratava o 403 como URL vencida: foi corrigido junto, pela mesma função.

## O que foi feito
- **`crates/conversa-rede/src/api.rs`:**
  - `url_assinada_recusada(status)` (nova, pública; não é rota): o 400 do Garage e o 403 do MinIO. A documentação diz o que cada armazenamento responde.
  - O `enviar_ao_armazenamento` (o `PUT` dos bytes, 4.2) devolve o `UrlVencida` por ela, e não só no 403.
- **`crates/conversa-dados/src/downloads.rs`:** o `baixar` renova a URL uma vez quando o armazenamento a recusa pela `url_assinada_recusada`. O registro leva o status da recusa. A documentação do módulo e do `ErroDownload::Baixar` fala dos dois armazenamentos.
- **`crates/conversa-dados/src/anexos.rs`:** só a documentação do envio (o `Subiu::UrlVencida` e o passo 3), para dizer o 400 e o 403.
- **`crates/conversa-testes/src/anexos_falsos.rs`:** o `recusar_envios_como_o_garage(quantos)`, o 400 do Garage aos próximos envios (o `recusar_envios` continua com o 403).
- **`docs/auditoria-2026-11/01-contrato-servidor-atual.md` §8.3:** a nota 🆕 `d9b2646` do Garage, com o 400 da vencida. O resto do documento ainda diz MinIO: a troca de nome fica para a próxima conferência do servidor.

## Como foi verificado
- **`crates/conversa-dados/tests/downloads.rs`:** o armazenamento falso do teste responde à URL vencida como cada um: o 403 do MinIO (`MINIO`) ou o 400 do Garage (`GARAGE`, com o XML do `InvalidRequest`), por assinatura. Quatro testes novos:
  - `a_url_vencida_do_garage_e_trocada_por_outra_uma_vez` (o **400**): a primeira URL volta 400, o download esquece, pede outra e baixa por ela (as assinaturas `s1` e `s2`); o arquivo entra no cache, e o segundo pedido não vai à rede;
  - `o_400_do_garage_que_volta_depois_de_renovar_para_no_erro` (o **400 depois de renovar**): todas as URLs voltam 400. O erro é o 400, com duas URLs pedidas e nada no cache; o download seguinte tenta com a guardada e renova de novo, também uma vez só;
  - `a_recusa_da_url_nova_e_o_erro_mesmo_com_outro_status`: o 400 e depois o 403 não pedem a terceira URL; o download seguinte renova e baixa;
  - `o_404_do_armazenamento_nao_pede_outra_url`: o resto dos erros não renova.
  - O caso do **403** continua com os dois que já havia (`a_url_vencida_e_trocada_por_outra_uma_vez` e `a_segunda_url_vencida_para_no_erro`), agora com o status dado pelo teste.
- **`crates/conversa-dados/tests/anexos.rs`, `a_url_vencida_do_garage_e_renovada_uma_vez`:** o `PUT` com o 400 do Garage sobe pela URL nova (o servidor como o S51 pede); o 400 que volta com a URL nova é o `UrlRecusada`, com duas tentativas e nenhuma a mais.
- **`crates/conversa-rede/tests/erro_api.rs`, `a_url_assinada_recusada_e_o_400_do_garage_e_o_403_do_minio`:** só o 400 e o 403; o 200, o 401, o 404, o 409, o 500, o 502 e o 503, não.
- `cargo test -p conversa-dados --test downloads --test anexos` (21 e 13 passaram) e `-p conversa-rede --test erro_api` (9); `cargo fmt`; `cargo clippy -p conversa-rede -p conversa-dados -p conversa-testes --all-targets -- -D warnings` e a regra de produção, limpos.
- **Provocações: 10 de 10 pegas** (`provocar-lote.ps1`, cada arquivo restaurado e o hash conferido):
  - o download que só renova no 403; o download que nunca renova; a `url_assinada_recusada` sem o 400; com o 404; sem o 403 (pega pelo envio do MinIO); com o 401 (pega pelo teste da função);
  - o `PUT` do envio que só toma o 403 por vencida;
  - a renovação sem esquecer a URL guardada (o download pede a mesma);
  - a recusa da URL nova do envio virando `Pendente`;
  - o erro do armazenamento sempre com o 403 (o 400 e o 404 somem).
- A provocação que faria o laço (renovar sem o `renovou`) não foi rodada: com todas as URLs recusadas, o teste não termina. Os testes do "uma vez só" contam as URLs pedidas, e o `renovou` voltando a falso é pego pelo mesmo motivo que o "nunca renova".

## Decisões
- **O 400 e o 403, como o Kotlin**, e não "qualquer erro", como o web: o web não tem o status de uma `<img>` que não carregou. O 404 do objeto que sumiu e a rede que cai não pedem outra URL.
- **A recusa da URL nova é o erro**, sem esquecer a guardada, como o `ArquivosLocais.baixar` do Kotlin: o download seguinte tenta com ela e, recusada, renova de novo, uma vez.
- **O envio (4.2) entrou junto:** é o mesmo defeito, na mesma URL assinada, e o Kotlin trata os dois pela mesma função. A linha nova fica na 4.5 e cita a 4.2.
- **Ler a validade da própria URL** (o `X-Amz-Date` + `X-Amz-Expires` do web) não foi feito: o desktop guarda a hora em que recebeu a URL e troca 1 min antes dos 600 s, como o Kotlin.

## Pendências / próximos passos
- O doc 01 ainda diz MinIO fora da §8.3 (a tabela dos serviços, os volumes, a pegadinha 40): fica para a conferência semanal do servidor.

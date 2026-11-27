# 2026-11-26 · 32 · A mídia da chamada: as provocações, a bateria e as marcas no TODO

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** documentação e verificação
- **Itens:** `TODO.md` 6.3, 6.4, 6.5 (e a nota da 6.18)
- **Branch:** `lote/2026-11-26-r8-a`
- **Commits:** o deste registro (as marcas no `TODO.md` e os hashes nos registros `-29` a `-31`)

## Contexto
O fecho do lote A da rodada 8 (a mídia da chamada, registros `2026-11-26-29` a `-31`, commits `bad0d8e` e `641b878`): uma provocação por regra testada, a bateria inteira e as linhas do `TODO.md`.

## O que foi feito
- **`TODO.md`:** 6.3, 6.4 e 6.5 marcadas com os commits; os ⚠️ 👤 ficam `[ ]` com a nota de que esperam o responsável (tocam como chamada real); uma linha nova na 6.4, **ligar a mídia no `main.rs`**, com o ⛔ do `+crt-static`; na 6.18, a nota 🆕 de que a libwebrtc 0.4.0 não captura a câmera.
- **Os registros `-29` a `-31`:** os hashes no campo **Commits**.

## Como foi verificado
### As provocações: 41 de 41 pegas
Cada uma quebra o código, roda o teste, restaura os bytes originais e atualiza a data do arquivo (a armadilha do `CLAUDE.md`), conferindo o SHA-256 depois. Todas compilaram e foram restauradas.

**Uma rodada falsa, refeita.** A primeira rodada do script rodou o `cargo` na pasta de partida do PowerShell (outra worktree, a `conversa-desktop-r7-a`, só leitura: o `git status` dela continuou limpo), e não nesta: as 31 "pegas" eram o erro "não há esse teste", e as 9 de unidade passavam com o código antigo de lá (e o build dela foi parar no target daqui, sem mexer em nada lá). O script ganhou o `Set-Location` e a conferência de que algum teste rodou (o `test result:` na saída), e a rodada foi refeita do zero. E o restaurar por texto mudou o `baixar-webrtc.ps1` (o BOM): passou a restaurar os bytes, e o arquivo voltou pelo `git checkout`.

1. a coleta sem a folga de 1 s depois do TURN (4 testes do `coleta.rs`);
2. o limite da coleta em 6 s;
3. o candidato do TURN sem o espaço do fim (`typ relay` no fim da linha);
4. o transporte do candidato sem minúsculas;
5. o SDP sem o `a=end-of-candidates`;
6. o `relay` sem servidor;
7. o usuário do TURN no resumo do registro;
8. sem o `GET /api/ice`, forçar o `relay`;
9. o Opus estéreo duas vezes;
10. o VP9 antes do H264;
11. o "manda vídeo?" sem conferir a trilha;
12. o `Location` com o prefixo `/webrtc/` virando prefixo duplo (2 testes);
13. a oferta como `text/plain`;
14. o 404 do WHEP como recusa;
15. o `DELETE` que falha derruba;
16. o caminho sem o `-u-` (pego pelo `com_http.rs`);
17. 41 tentativas do WHEP com vídeo;
18. 1 s entre as tentativas só com áudio;
19. publicar duas vezes da mesma instância (S48);
20. a publicação anterior que não sai ao refazer;
21. a assinatura que só sabe do vídeo depois da resposta (a trilha que chega no `setRemoteDescription` se perde);
22. refazer sem esperar os 2 s;
23. o ICE `failed` de um participante refazendo todos;
24. o segundo prazo para conectar de 5 s (2 testes: a publicação e a assinatura);
25. o encerrar que não fecha a publicação;
26. o encerrar que não fecha as assinaturas;
27. o apagar os recursos sem tirá-los (o `DELETE` duas vezes);
28. a câmera aberta sem o microfone;
29. o mudo sem o microfone aberto;
30. ligar o vídeo sem republicar;
31. ligar o vídeo sem marcar a chamada com vídeo;
32. a assinatura sem o `GET /api/ice`;
33. o vídeo prometido esperado por 6 s;
34. republicar a publicação que voltou sozinha;
35. o sincronizar que não solta quem saiu;
36. a assinatura refeita sem ganhar prazo;
37. a publicação sem os limites do Opus;
38. o Opus "alta" a 48 kbps;
39. o SHA-256 do binário mudado no `baixar-webrtc.ps1`;
40. a ponte trocando a `AudioVideo` pela `Audio` (pega no `conversa-chamada`);
41. **na libwebrtc de verdade** (`--features nativa`, com o `+crt-static`): o `GatherContinually` no lugar do `GatherOnce`. Pego pelo teste da configuração; e a oferta de verdade passou a levar os 5 s inteiros da espera (o que o P3 viu), em vez de menos de 0,2 s.

### A bateria
- Antes de cada commit: `cargo clippy --workspace --all-targets -- -D warnings`, a checagem de produção (`--lib --bins` sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented`), o mesmo com a feature `nativa` no `conversa-webrtc`, e o `cargo fmt --check`: limpos. O `bad0d8e` foi conferido no estado dele (sem a parte nativa e com o `Cargo.lock` dele).
- `cargo deny check` (com a feature no `[graph]`): limpo.
- `cargo test --workspace --no-fail-fast` no fim, sobre o `641b878` (25 min, com as outras rodadas compilando ao mesmo tempo): todos os binários passam, menos dois do app (`app/`, que este lote não toca: `git diff 3b9428c -- app` vazio):
  - `sons_e_foco::a_conversa_aberta_com_a_janela_focada_nao_toca_e_a_sem_foco_toca`: falhou sob carga e **passa sozinho** (o mesmo tipo dos dois instáveis já conhecidos);
  - `textos_e_cores::todo_texto_da_interface_esta_no_catalogo`: **falha também sozinho, e vem da `iron` (`3b9428c`)** (o `app/` e o `pt-BR.json` são os de lá; não rodei na `iron` para conferir): os exemplos `turns:voip.empresa.com:443`, `voip.empresa.com` e `wss://voip.empresa.com:8089/ws` da tela de acessos (`app/forms/configuracoes/acessos.json`, `app/rust/src/telas/configuracoes/acessos/mod.rs`, a junção da w17/w18) estão no `pt-BR.json` sem valor. Fica para quem juntou aquela rodada; nada aqui.

## Decisões
- **Os testes da feature `nativa` ficam fora da bateria e do `verificar.ps1`:** pedem o cache da libwebrtc (537 MB) e o `+crt-static` num target próprio (1,5 GB), e levam 3 min do zero. O comando está no registro `-31`.

## Pendências / próximos passos
- Para quem junta: fora de `crates/conversa-webrtc`, este lote mexe em `Cargo.toml` e `Cargo.lock` da raiz, `.cargo/config.toml` (novo), `deny.toml`, `crates/conversa-rede/src/api.rs` (a rota `ice`), `crates/conversa-rede/src/http/mod.rs` (o `HeaderValue`), `crates/conversa-chamada/Cargo.toml`, `crates/conversa-chamada/src/lib.rs`, `crates/conversa-chamada/src/webrtc.rs` (novo), `crates/conversa-chamada/tests/midia_webrtc.rs` (novo), o `TODO.md` (6.3, 6.4, 6.5, 6.18) e o `docs/historico/indice.md`.
- Os ⚠️ 👤 da 6.3, 6.4 e 6.5 e o ⛔ da mídia no app (registros `-30` e `-31`).

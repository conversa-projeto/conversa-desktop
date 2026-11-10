# 2026-11-10 · 02 · Os testes do registro num binário só deles

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** correção
- **Itens:** TODO 1.8, 1.9 e 1.14 (os testes do registro); `conversa-testes` (`RegistroCapturado`)
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
Na última rodada do `verificar.ps1` da 1.14, falhou uma vez `o_registro_tem_uma_linha_por_requisicao_sem_token_nem_corpo` (`tests/http.rs`, da 1.8). Faltava a primeira linha, a do `GET …/usuario/permissoes → 200`, e as outras cinco estavam lá, inclusive duas do mesmo ponto de registro (o `debug!` do `http/registro.rs`). Sozinho, o binário passou em 8 rodadas seguidas. Era o mesmo problema que a 1.14 já tinha contornado, pondo o teste do registro do `RealtimeClient` num binário próprio (`tempo_real_registro.rs`).

**A causa.** O `tracing` guarda, para cada ponto de registro, se algum assinante o ouve, e o nível máximo que alguém ouve. O `RegistroCapturado` é um assinante da thread do teste (`set_default`). Quando um teste **sem** captura, em outra thread, passa por um ponto pela primeira vez bem na hora em que a captura de outro teste começa, o ponto pode ficar marcado como "ninguém ouve" até a próxima captura começar, e a linha some. No `http.rs`, os outros 19 testes passam pelos mesmos pontos sem captura.

## O que foi feito
- **`crates/conversa-rede/tests/registro.rs`** (era o `tempo_real_registro.rs`): todos os testes do registro do `conversa-rede`, e só eles, cada um **começando** pela captura (antes de montar o cenário):
  - do `http.rs`: `servidor_fora_do_ar_e_sem_conexao_depois_das_tentativas` e `o_registro_tem_uma_linha_por_requisicao_sem_token_nem_corpo`;
  - do `erro_api.rs`: `o_erro_cru_do_banco_vai_ao_registro_sem_os_valores_e_nao_a_tela` e `os_textos_da_pessoa_nao_vao_ao_registro_de_novo`;
  - o do `RealtimeClient`: `no_registro_nao_vai_o_token_nem_o_conteudo`.

  Os testes são os mesmos; só mudou a captura para a primeira linha. Num binário em que todo teste captura antes de qualquer requisição, todo ponto é visto pela primeira vez com uma captura já instalada, e o nível máximo nunca baixa.
- **`http.rs` e `erro_api.rs`:** sem esses testes e sem os `use` que sobraram; o cabeçalho do `http.rs` aponta para o `registro.rs`. Os comentários do `comum/mod.rs`, do `comum/tempo_real.rs` e do `tempo_real.rs` também.
- **`crates/conversa-testes/src/registro_capturado.rs`:** a regra na documentação: começar o teste pela captura, num binário em que nenhum teste sem captura passe pelos mesmos pontos.
- **`CLAUDE.md`:** a armadilha "uma linha some do `RegistroCapturado`".
- **A 1.14:** o *hash* `5619f03` no registro `2026-11-10-01` e nas linhas da 1.14 do `TODO.md`.

## Como foi verificado
- `cargo test -p conversa-rede --test registro --test http --test erro_api`: 5, 19 (e 1 ignorado) e 8, todos passando.
- `ferramentas\verificar.ps1`: "Tudo certo" (335 testes, os mesmos de antes, e 4 ignorados).
- A corrida não foi reproduzida de propósito: ela depende de duas threads se cruzarem num intervalo de microssegundos, e o teste antigo passou em 8 rodadas seguidas. A correção tira a condição (nenhum teste sem captura no binário), em vez de diminuir a chance.

## Decisões
- **Um binário para os testes do registro, em vez de um assinante global.** Um assinante global, instalado uma vez e mandando cada linha para a captura da thread, ainda teria a mesma corrida no momento de ser instalado. Com todos os testes do binário capturando desde a primeira linha, a corrida não tem por onde acontecer.

## Pendências / próximos passos
- Teste novo que olha o registro vai para o `tests/registro.rs` (ou para um binário em que todos os testes capturem).

# 2026-11-26 · 44 · Etapas 7.15 e 7.16: as provocações, as fotos e a bateria

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** documentação
- **Itens:** `TODO.md` 7.15 e 7.16; FC-516, FC-517; MSG-20, ENV-22
- **Branch:** `lote/2026-11-26-r9-a` (rodada 9, lote A)
- **Commits:** `PREENCHER` (este registro, as marcas no `TODO.md` e os hashes dos registros `2026-11-26-42` e `-43`)

## Contexto
O fecho do lote A da rodada 9: a bolha da votação (registro `2026-11-26-42`) e a janela "Nova votação" (registro `2026-11-26-43`), no commit `5f0e752`.

## O que foi feito
- **`TODO.md`:** na 7.15, as linhas 2 e 3 (a bolha; a data final, o encerrar, o 🏆 e a oculta) com `[x]`; a linha **Teste:** fica `[ ]` pelo ⚠️ 👤 (votar no desktop e conferir no web espera o responsável), com a parte automática anotada. Na 7.16, a primeira linha com `[x]`; a linha **Teste:** fica `[ ]` (a votação criada no desktop aparece no web: espera o responsável).
- Os hashes nos registros `2026-11-26-42` e `-43`.

## Como foi verificado
### As provocações
Cada uma quebrou o código, rodou o teste que devia pegar, voltou o arquivo (com a data nova) e conferiu o hash:

Refeitas na retomada de 2026-11-27 (a sessão do agente foi interrompida pelo desligamento da máquina antes de anotar as dele):
- o voto com só a opção tocada, sem o `votos_ao_tocar` (a lista inteira): o `a_bolha_mostra_a_votacao_e_votar_manda_a_lista_inteira` falha;
- o "Encerrar votação" que encerra mesmo com o "Cancelar" da confirmação: **não foi pega**. O `encerrar_pede_a_confirmacao_e_a_encerrada_tem_o_cadeado_e_o_trofeu` (`app/rust/tests/votacao_no_chat.rs`) ganhou o caso do "Cancelar" (o diálogo fecha e nenhum `POST /enquete/encerrar` sai) antes do "Encerrar"; com ele, a provocação é pega;
- o "Votação" do "+" também na direta: o `na_direta_e_sem_a_permissao_o_mais_nao_tem_votacao` falha.

### As fotos
Pelo renderizador da janela, fora da tela (`CONVERSA_`chat-votacao.png`, `chat-votacao-encerrar.png`, `chat-votacao-encerrada.png`, `chat-votacao-data-final.png` e `chat-nova-votacao.png`, em `target\fotos-r9-a` (fora do Git).`), com `cargo test -p conversa --test votacao_no_chat fotos -- --ignored`:

`chat-votacao.png`, `chat-votacao-encerrar.png`, `chat-votacao-encerrada.png`, `chat-votacao-data-final.png` e `chat-nova-votacao.png`, em `target\fotos-r9-a` (fora do Git).

### A bateria
Os 9 testes do `votacao_no_chat` passam; o clippy com `-D warnings` e o `cargo fmt --check` limpos. A bateria inteira (`cargo test --workspace --no-fail-fast`) rodou na junção da rodada 9 (registro `2026-11-27-01`), com o lote B junto.

## Decisões
- Nenhuma nova (as da bolha e da janela estão nos registros `-42` e `-43`).

## Pendências / próximos passos
- ⚠️ 👤 votar no desktop e conferir no web, e criar no desktop e ver no web, com as contas de teste: esperam o responsável.
- 👤 olhar as fotos.

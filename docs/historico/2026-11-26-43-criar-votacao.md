# 2026-11-26 · 43 · Etapa 7.16: criar votação

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.16; FC-517; ENV-22
- **Branch:** `lote/2026-11-26-r9-a` (rodada 9, lote A; sai da `iron` em `6eb12b2`)
- **Commits:** `PREENCHER` (o mesmo da bolha, registro `2026-11-26-42`); as marcas no `TODO.md` e o fecho no registro `2026-11-26-44`

## Contexto
A regra de criar (`pode_criar_enquete`, `validar_prazo_enquete`, `sugestao_prazo_enquete`) e o `EnquetesRepositorio::criar` (`PUT /enquete`) vieram da rajada 1 (registro `2026-11-24-72`). Faltava o "Votação" no "+" do campo e a janela. A referência é o `EnqueteModal.vue` do web (o `criarEnquete` do `stores/chat.ts` relê as mensagens depois) e o `AnexoPopup.vue` (a ordem dos itens e o `comVotacao`); o Kotlin tem o `NovaVotacao.kt`.

A bolha da votação (7.15) entrou no mesmo commit: as duas mexem nos mesmos arquivos gerados, no `chat.json` e no catálogo.

## O que foi feito
- **`app/forms/chat/chat.json`:** o `mniVotacao` ("Votação", o ícone `bar_chart`) no `pmnMais`, antes da "Postagem", na ordem do `AnexoPopup.vue` (Arquivo, Câmera, Figurinha, Votação, Postagem).
- **`app/forms/chat/nova_votacao.json` (novo, `frmNovaVotacao`) e `app/rust/src/forms/chat/nova_votacao.rs`:** a janela "Nova votação", modal: a "Pergunta" (`max_length` 300, "Ex.: Onde vamos almoçar?"), as "Opções" (12 linhas no form, as duas primeiras à mostra; cada uma com "Opção N", `max_length` 200 e o × "Remover opção N"), "+ Adicionar opção", "Permitir várias escolhas" e "Definir data final" com as dicas do web, a data e a hora (o `DateEdit` e o `TimeEdit` do Aylis) com o erro, o painel do erro do servidor, "Cancelar" e "Criar votação". O Esc fecha.
- **`app/rust/src/telas/chat/nova_votacao.rs` (novo):**
  - `pode_criar`: só o grupo e a permissão `votacao` (W `comVotacao` e `permitido.votacao`);
  - `abrir`: a janela vazia, duas opções, a sugestão de amanhã na próxima hora cheia nos campos da data, o foco na pergunta;
  - `conferir` a cada mudança: a data só com "Definir data final", o erro dela (os textos do web) e o "Criar votação" só quando vale (`pode_criar_enquete`) e sem pedido no ar;
  - `adicionar` (até 12, com o foco na nova) e `remover` (as de baixo sobem; com duas, o × some);
  - `criar`: "Criando..." no botão e o `PUT /enquete` fora da thread da tela (as opções preenchidas e sem os espaços das pontas, pelo repositório; a data em UTC); deu certo, a janela fecha e as mensagens da conversa vêm de novo (W `carregarMensagens`); o erro do servidor (o texto dele, ou "Não foi possível criar a votação") aparece na janela e o botão volta.
- **`app/rust/src/telas/chat/mod.rs`:** o `pode_criar_votacao` no estado do chat.
- **`app/rust/src/telas/chat/ligacao.rs`:** o "+" mostra o "Votação" com ele (e aparece só com ele, como com a "Postagem"); o `fechar` do chat fecha a janela.
- **`app/rust/src/forms/chat/chat.rs`:** o `mniVotacao_click` abre a janela depois do handler, com a permissão conferida de novo.

## Como foi verificado
- `app/rust/tests/votacao_no_chat.rs`: o "+" do grupo com o "Votação" entre a "Figurinha" e a "Postagem"; a janela (os textos, o foco, as duas opções, o "Criar votação" só com a pergunta e duas opções, adicionar até 12 e remover subindo as de baixo, várias escolhas e a data final) e o `PUT /enquete` com a pergunta e as opções aparadas, a múltipla e a data; a votação criada aparece no chat com a bolha; o erro do servidor na janela, com o botão de volta; na direta e sem a permissão, nada de "Votação" (e o clique chamado assim mesmo não abre).
- As provocações, as fotos e a bateria estão no registro `2026-11-26-44`.

## Decisões
- **12 linhas fixas no form**, escondidas a partir da terceira, em vez de cópias feitas pelo código: a janela é um form só (sem a `VirtualList`), e o acesso tipado a cada campo fica direto.
- **A janela fecha com a resposta**, não antes: o erro do servidor fica nela, como no web.

## Pendências / próximos passos
- ⚠️ 👤 a votação criada no desktop aparece no web: espera o responsável (as contas de teste no servidor de desenvolvimento).

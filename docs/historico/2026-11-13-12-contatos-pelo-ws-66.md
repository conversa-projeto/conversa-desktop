# 2026-11-13 · 12 · Etapa 2.28: os contatos pelo WS 66, com a segunda leitura

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-222; TODO 2.28; CON-11; AUT-11; S34
- **Branch:** `iron`
- **Commits:** `f90d8da` (o código, o teste e os docs); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
O servidor avisa pelo WebSocket (`{"tipo":66}`) quando uma conta é criada, renomeada ou excluída, e o cliente relê `GET /usuario/contatos`. O desktop já fazia isso desde a 1.15 (`cbdd32d`): o 66 e cada (re)conexão releem os contatos pelo `SyncManager`, e o `criado_em` ("Usuário desde") vem com os contatos e fica no banco desde a 1.10 (`e8115c8`).

Faltava o S34 (doc 08): o servidor manda o 66 de dentro da transação que grava a conta, e a leitura que chega antes do `COMMIT` ainda vê o nome velho. O contorno indicado é ler de novo com um pequeno atraso (~1 s).

Referências:
- **Web:** `stores/chat.ts` (no 66, `carregarContatos()` na hora, uma vez só); `types/api.ts` (`ContatosAtualizados: 66`).
- **Kotlin:** `core/data` `SyncManager.kt` (`EventoSocket.ContatosAtualizados -> escopo.launch { contatos.atualizar() }`, uma vez só) e `SyncManagerTest.kt`.

## O que foi feito
- `crates/conversa-dados/src/sincronizacao.rs`:
  - `ConfigSincronizacao::segunda_leitura_dos_contatos` (padrão 1 s);
  - o 66 relê na hora, como antes, e agenda a segunda leitura (`agendar_a_segunda_leitura_dos_contatos`): espera, confere que a sessão é a mesma do 66 e relê;
  - uma rajada de 66 deixa uma segunda leitura só: a nova troca a que esperava (`abort`);
  - a tarefa guarda o `SyncManager` fraco e é abortada no `Drop`; a sessão que acabou ou mudou na espera não lê.
- Os docs: o CON-11 e o AUT-11 no doc 05, o FC-222 no doc 06 ("Como ficou") e o contorno do S34 no doc 08.

## Como foi verificado
- `conversa-dados/tests/sincronizacao.rs`, 1 teste novo (20 no arquivo): `o_66_rele_os_contatos_na_hora_e_de_novo_um_pouco_depois_uma_vez_so`, com o servidor falso e a segunda leitura em 500 ms:
  - o 66 lê na hora; a segunda leitura, uns 500 ms depois, traz o contato que entrou no meio (Davi);
  - três 66 em rajada fazem três leituras na hora e uma só depois;
  - a sessão que acaba na espera não faz a segunda leitura;
  - sem sessão, só a leitura na hora.
- **As provocações** (`provocar228.js`, no rascunho da sessão): 6, todas pegas por um teste (nenhuma por erro de compilação), com o fonte de volta a cada uma: sem a segunda leitura; a segunda leitura sem esperar; a rajada que não troca a que espera; a sessão que mudou e lê; sem sessão e lê; a espera padrão de 10 s.
- Antes, um `cargo clean` (o disco tinha 6,7 GB livres; depois, 11,7 GB).
- `ferramentas\verificar.ps1`: tudo certo em 360 s (a formatação, o *clippy*, a produção sem `unwrap`, os 637 testes do workspace e o `cargo deny`; no fim, 7,1 GB livres).

## Decisões
- **Duas leituras, e não uma atrasada**: a leitura na hora é a do web e do Kotlin e mostra a mudança logo quando o servidor já gravou; a segunda cobre o S34 sem esperar o servidor mudar.
- **Uma segunda leitura por rajada**: a criação em lote de contas (`PUT /usuario/novo` várias vezes) não vira uma fila de leituras atrasadas.
- **A busca não relê**: o doc 08 sugere reler também ao abrir a busca; no desktop a busca lê os contatos do banco, que essas leituras mantêm em dia.

## Pendências / próximos passos
- 👤 Renomear uma conta no web e ver o desktop mudar sem reiniciar, no servidor de desenvolvimento (o teste da 2.28, no fechamento da 2.31).
- O "Usuário desde" na tela (perfil e lista de Pessoas) entra com a Etapa 8.

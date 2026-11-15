# 2026-11-15 · 26 · Etapa 5.5: fechar o toast

- **Fluxo:** Notificações e integração com o Windows (etapa 5)
- **Tipo:** código
- **Itens:** `TODO.md` 5.5; FC-605; NOT-03; doc 03 §7.8; S43 (a leitura em outro aparelho, percebida ao recarregar a lista); 2.4 (o `Encerramento`: o 401, o vencimento e o "Sair da conta"); AUT-05; 5.6 (o contador da barra no fim da sessão)
- **Branch:** `lote/2026-11-15-r4-a`
- **Commits:** `f5c95ea` (o código, o registro e o índice); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
O web tira a notificação da conversa quando ela é lida, arquivada ou aberta (doc 03 §7.8), e o Kotlin cancela as da conta ao sair. O servidor não avisa a leitura feita em outro aparelho (S43): o desktop só a percebe quando recarrega o `GET /conversas` (ao focar e a cada ~2 min, 2.17), e é aí que o toast da conversa zerada tem que sair. No fim da sessão (o 401, o vencimento e o "Sair da conta", o `Encerramento` da 2.4), nenhum toast da conta pode ficar na central, nem sair um que ainda estava a caminho (a foto baixando).

O `ToastAberto` e o `MotivoDoFechamento` do `conversa-modelo` já tinham vindo com a 5.3 (com os testes de unidade); faltava ligá-los.

## O que foi feito
- **`crates/conversa-dados/src/toasts.rs`:**
  - as peças ganharam o `uso` (o `UsoDoApp`, que diz a conversa aberta na tela);
  - duas tarefas novas no `iniciar`: a da lista (o `ConversasRepositorio::assinar`), que fecha o toast da conversa cujo contador **passou** a zero, da arquivada e da que saiu da lista (o `ToastAberto::ao_mudar_a_lista`, com o contador anotado quando o toast abriu); e a da conversa aberta (a `situacao` do uso do app), que fecha o toast da conversa que acabou de abrir, pela lista, pelo toast ou pelo link;
  - o `AvisoDeToast::FecharTodos` e o `ToastsDeMensagem::fechar_todos`: sobe a geração (o toast a caminho, com a marca da geração anterior, não sai), esquece as marcas, os abertos e as chaves avisadas da conta e avisa o app;
  - a marca do toast a caminho virou `(geração, marca da conversa)`.
- **`crates/conversa-dados/src/fim.rs`:** o `Encerramento` ganhou os `toasts` e chama o `fechar_todos` logo depois de `sessao.encerrar`, antes de apagar os dados da conta (o 401, o vencimento e o "Sair da conta" passam por ele).
- **`crates/conversa-dados/src/nucleo.rs`:** o `uso` nas peças dos toasts e os `toasts` no `Encerramento`.
- **`app/rust/src/telas/toasts/ligacao.rs`:** o `FecharTodos` tira da central cada toast da tela e solta os forms deles (o `fechar` de cada conversa do `ToastsNaTela`).
- O contador da barra de tarefas e o selo da bandeja já zeravam no fim da sessão desde a 5.6 (`db0dd59`): nada a mudar, só conferido no teste do app.

## Como foi verificado
- **`crates/conversa-dados/tests/toasts.rs` (+4, 12 ao todo; o servidor falso ganhou a lista trocável e a falha do `GET /conversas`):**
  - *fecha quando a conversa é lida em outro aparelho:* com os toasts da 50 e da 51, a lista recarregada com o contador da 50 zerado fecha só o dela;
  - *fecha ao arquivar e ao abrir:* a lista com a 50 arquivada fecha o dela; a 51 aberta pelo uso do app fecha o dela;
  - *"Sair da conta" fecha todos e o toast a caminho não sai:* com o toast da 50 esperando a foto (o atraso de 800 ms), o `sair_da_conta` manda o `FecharTodos`, e o da 50 não sai depois;
  - *o 401 fecha todos:* o `GET /conversas` com 401 encerra a sessão e manda o `FecharTodos`.
- **`app/rust/tests/toasts.rs` (+1, 5 ao todo; o servidor falso ganhou a lista trocável, como o da `barra_de_tarefas.rs`):** com o `ToastsDoSistema` falso, os toasts da direta e do grupo; a lista recarregada com a direta zerada tira o dela da central; o "Sair da conta" tira o do grupo e solta os dois forms (`frmToast` e `frmToast2`), e o contador da barra fica vazio.
- **A bateria:** `cargo test -p conversa-dados -p conversa --lib --bins --tests`: 659 passam, nenhum falha (32 ignorados, os de sempre; os dois não têm *doctest*); `cargo fmt`, os dois `clippy` (com `-D warnings` em todos os alvos e sem `unwrap`/`expect`/`panic` na lib e nos executáveis) limpos no `conversa-dados` e no `conversa`.
- **Provocações (11 de 11 pegas, `provocar-lote.ps1`, cada uma restaurada):** no `conversa-dados`, a lista mudada que não fecha, a conversa aberta que não fecha, o fim da sessão que não sobe a geração, o `fechar_todos` que não avisa o app, o `Encerramento` que não chama o `fechar_todos`, o `Encerramento` sem os toasts (no `nucleo.rs`), o contador zerado que não fecha (no `ToastAberto` do `conversa-modelo`), o toast aberto sem o contador anotado e o toast a caminho conferido sem a geração; no app, o `FecharTodos` ignorado e o fechar todos que pula o primeiro.
- **Sem foto:** o toast é do Windows, fora da janela; nada mudou no desenho do app.
- **Nenhum teste mostra toast nem toca som:** o falso no lugar do Windows.

## Decisões
- **Fecha o contador que *passa* a zero, não o que já era zero:** o toast da resposta a uma postagem (5.9) pode abrir numa conversa sem não lidas; ele fecha quando a conversa for aberta, arquivada ou tiver outra mensagem lida, não na primeira volta da lista.
- **Arquivar fecha por dois caminhos:** o `Aviso::Fechar` (a arquivada aqui, na hora) e a lista (a arquivada em outro aparelho, no recarregar). O segundo também cobre o primeiro, se o aviso se perder.
- **O fim da sessão esquece as chaves avisadas:** a próxima conta (ou a mesma, de novo) começa do zero; o toast da mensagem já avisada pode voltar depois de entrar de novo, se ela ainda não foi lida.
- **O toast a caminho não sai depois do fim da sessão:** a geração sobe antes de apagar os dados, e o `emitir` confere a geração com a marca da conversa.

## Pendências / próximos passos
- **5.5 Teste ⚠️ 👤:** ler no web apaga o toast do desktop no próximo recarregamento (≤ 2 min ou ao focar), com o toast de verdade (alguém olha a central).
- **S43:** com o aviso de leitura do servidor, o toast fecha na hora, pelo mesmo `ao_mudar_a_lista`.

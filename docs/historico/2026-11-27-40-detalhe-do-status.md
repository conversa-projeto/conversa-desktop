# 2026-11-27 · 40 · Etapa 7.23: o painel do detalhe do status no ✓

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** TODO 7.23; FC-513; MSG-09; pedidos ao Aylis 4 e 19 (`docs/aylis/pedidos-ao-aylis.md`); IR-47, IR-72, IR-73
- **Branch:** `iron` (checkout principal, sem commit: a sessão principal junta, compila e testa)
- **Commits:** — (sem commit e **sem build**, pela regra do responsável de 2026-11-27)

## Contexto
O mapeamento dos dados do detalhe (`conversa_modelo::detalhe_do_status`, `MensagensRepositorio::status_detalhe`) ficou pronto em `2a354c6` (registro `2026-11-24-75`). Faltava a tela: o mouse parado 300 ms no ✓ da minha mensagem (e o clique nele) abre o painel com quem recebeu, viu e ouviu, e as horas (W `components/DetalheStatusMensagem.vue` e o `abrirStatus` do `MessageBubble.vue`; K `feature/chat` `StatusEAgendamento.kt`).

## O que foi feito
- `app/forms/chat/chat.json`:
  - a coluna do status (`lytStatusPropria`) passa a receber o mouse (sem o `hit_test: false`; os ícones dentro continuam sem);
  - o `Popover` `popDetalheStatus` (240 de largura, como o `w-60` do web; `padding` 8): o `lytDetalheStatus` com o aviso `lblAvisoDetalheStatus` ("Carregando...", o erro) e a lista `lstDetalheStatus` (linhas de 20, com o `lblTituloDetalheStatus` à esquerda e o `lblHoraDetalheStatus` à direita);
  - o `Timer` `tmrDetalheStatus` (300 ms, um disparo).
- `aylis-tool generate app/Conversa.aylisproj` (os componentes novos no `app/rust/generated/`).
- `app/rust/src/telas/chat/detalhe_do_status.rs` (novo):
  - as linhas do painel (`linhas_do_detalhe`): na direta, as etapas "Enviada", "Recebida", "Visualizada", "Ouvida" (só no áudio) e "Oculta" (só na oculta), com a hora ou "Aguardando"; no grupo, a "Oculta" em cima e as seções "Visualizada por (N)", "Recebida por (N)" e "Aguardando (N)", com o nome e a hora. A hora é a do `hora_do_status`, no fuso local, só na tela;
  - a altura acompanha as linhas até 256 (o `max-h-64` do web), e o painel fica acima do ✓, com a borda direita na dele (`bottom-full right-0`), ou embaixo sem espaço;
  - o mouse que entra e sai das peças chega pelo `itcMensagens` (IR-72): sobre o ✓ da minha já salva e com o ícone à mostra (fora da de chamada), o `tmrDetalheStatus` arma; o disparo, com o mouse ainda no mesmo ✓, abre. Sair do ✓ para fora do painel fecha (no web, o painel é filho do ✓); o clique simples abre na hora ou fecha, e fechado pelo clique não reabre pelo mouse parado até o mouse sair do ✓;
  - cada abertura pede o `GET /mensagem/status/detalhe` de agora (W `onMounted`) no `tokio`, e a resposta volta pelo `post_to`; a recusa vira "Não foi possível carregar o status." (o texto do web);
  - o `Popover` abre preso à lista, vai para o lugar e segue o primeiro filho, e volta escondido ao form ao fechar (o mesmo jeito dos menus da mensagem: IR-47, IR-73). Ele toma o foco ao abrir: pelo mouse parado, o foco volta logo para quem tinha (o campo); pelo clique, fica no painel, e o Esc fecha (o foco volta ao fechar);
  - testes do módulo: as linhas da direta e do grupo, a altura e o lugar.
- `app/rust/src/telas/chat/mod.rs`: o `pub mod detalhe_do_status`.
- `app/rust/src/telas/chat/ligacao.rs`: o `detalhe_do_status::ligar` no `montar` (o `on_timer`, o `on_close` e o `on_bind`).
- `app/rust/src/forms/chat/chat.rs`: no `itcMensagens_intercept`, o `detalhe_do_status::viu` antes do filtro da lista (o mouse no painel e, com ele aberto, fora da lista); a roda sobre a lista fecha o painel.
- `app/rust/src/telas/chat/acoes.rs`: o menu da mensagem que abre e o `fechar_tudo` fecham o painel.
- `app/locales/pt-BR.json`: "Aguardando", "Aguardando ({0})", "Detalhe do status", "Enviada", "Não foi possível carregar o status.", "Oculta", "Ouvida", "Recebida", "Recebida por ({0})", "Visualizada" e "Visualizada por ({0})".
- `app/rust/tests/detalhe_do_status.rs` (novo, sem janela, com o servidor e o socket falsos e o relógio falso do `Ui`):
  - o mouse parado no ✓: com 0,2 s, nada (nem o pedido); com 0,35 s, o painel com as três etapas da direta ("Visualizada" com "Aguardando"), acima do ✓ e pela direita, e o foco onde estava; sair do ✓ fecha; sair antes dos 300 ms não abre;
  - o clique abre na hora, o clique de novo fecha (e não reabre parado), o Esc fecha, e cada abertura pede de novo;
  - a recusa mostra o aviso do web;
  - no grupo, "Visualizada por (1)" com o Bruno e a hora, e "Aguardando (1)" com a Carla.
- `docs/aylis/pedidos-ao-aylis.md`: o pedido 4 (o `Popover` sem tomar o foco) conferido no código e com o contorno; o 19, o cartão que abre com o mouse parado.
- `docs/apresentacao/gerador/estado-desktop.json` e a página gerada: MSG-09 em "Pronto (falta compilar e testar)".

## Como foi verificado
- **Sem build** (regra do responsável de 2026-11-27): nada compilado nem rodado. O `chat.json` e o `pt-BR.json` conferidos como JSON válidos (`node`), e o `aylis-tool generate` rodou.
- A conferir pela sessão principal: `cargo test -p conversa --test detalhe_do_status`, os testes do módulo (`cargo test -p conversa detalhe_do_status`), os do chat que tocam o ✓ e o status (`reacoes_no_chat`, `acoes_da_mensagem`, `pastas_no_chat`, `chat`), o `textos_e_cores`, o `cargo clippy -p conversa --all-targets -- -D warnings` e o `cargo fmt -p conversa` (o gerador e as linhas longas do módulo).
- **Provocações a fazer** depois do build: tirar o `abrir` do `passou` (o teste do mouse parado falha); trocar o `ESPERA_DO_HOVER` do `set_interval` por 0 (o "antes dos 300 ms" falha); tirar o `fechar` do `acertar` (o "fora do ✓, fecha" falha); tirar a volta do foco no `posicionar` (o "o foco não foi para o painel" falha). Restaurar e atualizar a data dos arquivos.

## Decisões
- O painel é o `Popover` (como o `TODO.md` sugere), e não um painel sem mouse como a dica de quem reagiu: no grupo, a lista rola, e o Esc fecha o aberto pelo clique.
- O mouse que sai do ✓ fecha também o aberto pelo clique, como no web (o `mouseleave` chama o `fecharStatus`).
- O apertar fora do `Popover` já o fecha (o clique fora): o soltar no mesmo ✓, logo depois, não o reabre (o mesmo cuidado do menu da mensagem).

## Pendências / próximos passos
- Compilar, rodar os testes, as provocações e o `cargo fmt`; preencher o commit.
- O painel não acompanha a rolagem: a roda fecha (como a dica de quem reagiu).
- Pedido 4 ao Aylis (o `Popover` sem tomar o foco): hoje o campo perde e ganha o foco ao abrir pelo mouse parado.

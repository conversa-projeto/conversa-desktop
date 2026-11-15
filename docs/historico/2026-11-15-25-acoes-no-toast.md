# 2026-11-15 · 25 · Etapa 5.4: as ações no toast, "Marcar como lida" e "Responder"

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (o contorno da IR-19 para o "Responder", doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 5.4; FC-604; NOT-02; IR-19 (o contorno das ações sem texto); 3.9 (a fila de envio); S9 (um pedido por mensagem)
- **Branch:** `lote/2026-11-15-r4-a`
- **Commits:** `d8337f5` (o código, o registro e o índice); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
O Kotlin põe dois botões na notificação de mensagem (`notificacoes/AcoesNotificacaoReceiver.kt`): "Marcar como lida", que manda as não lidas da conversa ao `POST /mensagem/visualizar` e tira a notificação, e "Responder", com o texto digitado na própria notificação, que vai pela fila de envio e deixa a conversa lida. O web não tem botões (a notificação do navegador só abre a conversa).

O toast do Windows tem botões, e o `Notification` do Aylis também (o `actions`, com o toque no `on_action` pelo identificador), mas não o campo de texto do toast (a IR-19). O contorno do doc 09 §2 é a ação sem texto: o "Responder" abre a conversa com o campo focado.

## O que foi feito
- **`crates/conversa-dados/src/toasts.rs`:** as peças ganharam as `mensagens` e o `envio` (`nucleo.rs`: os toasts só existem com os dois, como com o banco e a sincronização), e o `ToastsDeMensagem` ganhou:
  - o `marcar_como_lida(conversa)`: o toast fecha, e as não lidas de outra pessoa da conversa (até `LIMITE_DA_LEITURA`, 500) vão às `MensagensRepositorio::marcar_vistas` (um `POST /mensagem/visualizar` por mensagem, S9; só depois da resposta a mensagem fica vista no banco e as não lidas da conversa descem; a já pedida não vai de novo); devolve quantas ficaram vistas;
  - o `responder(conversa, texto)`: o texto vai pela fila de envio (`EnvioMensagens::enviar_texto`, 3.9: a otimista na hora, o `PUT /mensagem` pela tarefa da fila) e a conversa fica lida, como o Kotlin. O app ainda não o chama: espera o texto do toast (IR-19).
- **`app/forms/toasts/toast.json`:** o `on_action` do `ntfMensagem` (`ntfMensagem_action`). O gerado (`aylis-tool generate` e `cargo fmt -p conversa`): o `code-sync.json`, o `generated/mod.rs` e os índices do gerador.
- **`app/rust/src/forms/toasts/toast.rs`:** o `ntfMensagem_action`, que posta o `ao_tocar_no_botao` com a conversa do form e o identificador do botão.
- **`app/rust/src/telas/toasts/mod.rs`:** o `ACAO_LIDA` ("lida"), o `ACAO_RESPONDER` ("responder") e o `acoes_do_toast()`, os botões no formato do `actions` do `Notification`, com os textos pelo `aylis::tr` (o `actions` não é uma propriedade traduzível do form).
- **`app/rust/src/telas/toasts/ligacao.rs`:** o toast sai com os botões; o `ao_tocar_no_botao`: o "Marcar como lida" chama o `marcar_como_lida` do núcleo no *runtime*, sem trazer a janela nem abrir a conversa; o "Responder" faz o mesmo que o clique (fecha o toast, traz a janela, mostra o Chat e abre a conversa, com o campo focado); o desconhecido só vai ao registro.
- **`app/locales/pt-BR.json`:** "Marcar como lida" e "Responder".
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** na IR-19, o contorno das ações sem texto em uso desde a 5.4.

## Como foi verificado
- **`crates/conversa-dados/tests/toasts.rs` (+2, 8 ao todo):**
  - *"Marcar como lida" vê as não lidas de outros e fecha o toast:* com duas do Bruno e uma minha na conversa, o `marcar_como_lida` devolve 2, o toast fecha (`AvisoDeToast::Fechar`), e chegam dois `POST /mensagem/visualizar` (um por mensagem), sem a minha; de novo, nada a marcar e nenhum pedido;
  - *"Responder" vai pela fila de envio e marca a conversa como lida:* o toast fecha, a não lida vai ao `POST /mensagem/visualizar`, e o `PUT /mensagem` chega com a conversa e o texto; o texto só com espaços não vai.
- **`app/rust/src/telas/toasts/mod.rs` (+1):** os botões, "lida:Marcar como lida;responder:Responder".
- **`app/rust/tests/toasts.rs` (+1, 4 ao todo; o primeiro agora confere os botões no pedido):** com o `ToastsDoSistema` falso, o toque em "Marcar como lida" manda a não lida ao servidor, tira o toast e não abre a conversa; o toque em "Responder" abre a conversa com o campo de mensagem focado e tira o toast.
- **A bateria:** `cargo test -p conversa-dados -p conversa`: 654 passam, nenhum falha (32 ignorados, os de sempre); o `--doc` dos dois não liga pelo `target` em comum (o `rlib` do `conversa_modelo` de outro lote some no meio), e nenhum dos dois tem *doctest*; `cargo fmt`, os dois `clippy` (com `-D warnings` em todos os alvos e sem `unwrap`/`expect`/`panic` na lib e nos executáveis) limpos no `conversa-dados` e no `conversa`.
- **Provocações (10 de 10 pegas, `provocar-lote.ps1`, cada uma restaurada):** no `conversa-dados`, só a não lida mais nova marcada, o "Marcar como lida" que não fecha o toast, o "Responder" que não marca a conversa como lida e o "Responder" com outro texto; no app, os botões trocados, o toast sem botões, o "Marcar como lida" que abre a conversa, o "Responder" que só marca como lida, o botão com outra conversa e o botão sem o identificador (o `on_action` sem o texto).
- **Sem foto:** os botões são do toast do Windows, fora do form; nada mudou no desenho da janela.
- **Nenhum teste mostra toast nem toca som:** o falso no lugar do Windows.

## Decisões
- **"Marcar como lida" não abre a janela:** é para quem não quer parar o que está fazendo (como o Kotlin). O toast fecha antes de a resposta do servidor chegar; a mensagem que falhar fica não lida e volta pela tela quando a conversa abrir.
- **"Responder" é o clique, por enquanto:** sem o campo de texto do toast (IR-19), abrir a conversa com o campo focado é o mais perto de responder. O `responder` do núcleo já está pronto (pela fila de envio, com a conversa lida depois), para quando o Aylis der o texto no `on_action`.
- **Os textos dos botões pelo `tr` no código:** o `actions` do `Notification` não é traduzível no form, e os textos têm que estar no catálogo.

## Pendências / próximos passos
- **5.4 Teste ⚠️ 👤:** responder pelo toast de verdade chega no web, e o "Marcar como lida" zera o contador nos dois lados (alguém olha os dois aparelhos).
- **IR-19:** com o texto do toast no `on_action`, o "Responder" do app chama o `ToastsDeMensagem::responder` com ele (o botão ganha o campo, como o Kotlin).
- **Para quem junta as branches:** o `toast.json` ganhou o `on_action` (o gerado vem junto); o `pt-BR.json` ganhou os dois textos.

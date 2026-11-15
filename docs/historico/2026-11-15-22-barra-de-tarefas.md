# 2026-11-15 · 22 · Etapa 5.6: a barra de tarefas, com o contador e o piscar

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (o contorno da IR-20 em uso e a IR-61 nova, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 5.6 (e a nota na 5.1); FC-616; DSK-11, DSK-15, DSK-03 (o selo da bandeja); IR-20 (o contorno), IR-61 (nova); 2.19 (a dica da bandeja)
- **Branch:** `lote/2026-11-15-r3-c`
- **Commits:** `db0dd59` (o código, o doc 09 e este registro); as marcas do `TODO.md` no commit seguinte

## Contexto
O web não tem contador fora da página (a aba do navegador não mostra número), e o desktop segue os requisitos de desktop do doc 05: o DSK-11 (o contador de não lidas no botão da barra de tarefas, sem as arquivadas, e o piscar na mensagem nova e na chamada recebida), o DSK-15 (o contador com a descrição acessível, zerado ao iniciar e ao sair) e o DSK-03 (a dica e o selo da bandeja). A dica da bandeja já dizia as não lidas desde a 2.19 (`mostrar_a_dica_da_bandeja`, pelo `total_de_nao_lidas` do modelo, que já não conta as arquivadas).

O Aylis tem o `Taskbar` (o `badge` e o `badge_color`; o número no selo sobre o ícone, pelo `ITaskbarList3::SetOverlayIcon`) e o `badge` do `TrayIcon`, mas não pisca a janela (IR-20; o contorno do doc 09 §2 é o `FlashWindowEx` pelo `hwnd`).

## O que foi feito
- **`app/forms/principal.json`:** o `Taskbar` `tskBarra` (não visual, no form principal) com o `badge_color` na cor `badge_nao_lidas` da paleta, e a mesma cor no selo do `trayIcone`. O gerado (`aylis-tool generate` e `cargo fmt -p conversa`): a classe `Taskbar` nova em `app/rust/generated/components/classes/`, o form, o `code-sync.json` e os índices do gerador.
- **`app/rust/src/telas/principal/ligacao.rs`:** o `mostrar_a_dica_da_bandeja` virou o `mostrar_as_nao_lidas`: o mesmo total (sem as arquivadas) vai ao contador do `tskBarra` e ao selo do `trayIcone` pelo `texto_do_contador` (o da barra do app: some sem não lidas e para em "99+"), e a dica continua com a frase. O fim da sessão esvazia a lista, e os três voltam ao começo (sem número; "Conversa"). No `seguir_a_sessao`, a ponte dos avisos do núcleo (`nucleo.avisos().assinar()`) chama o piscar.
- **`app/rust/src/telas/principal/barra_de_tarefas.rs` (novo):**
  - o `usar_o_piscar(ui, piscar, hwnd)`: quem pisca (o *trait* `PiscarJanela`) e como achar o `hwnd` do form, na extensão do `Ui` (o jeito do `usar_a_area` da 4.15);
  - o `ao_avisar(ui, aviso)`: o `Aviso::Mostrar` com conversa pisca o botão algumas vezes se a pessoa não está olhando a janela (o `olhando_para` do form principal: sem o foco, minimizada ou na bandeja); o lote vazio e o `Fechar` não piscam;
  - o `piscar_pela_chamada(ui, tocando)`: a entrada da Etapa 6 (a chamada recebida pisca sem parar, mesmo com a janela focada; ao atender, recusar ou perder, para);
  - sem nada ligado (os outros testes de tela) ou sem o `hwnd` (a janela ainda não existe), nada pisca.
- **`app/rust/src/telas/principal/mod.rs`:** o `pub mod barra_de_tarefas`.
- **`app/rust/src/main.rs`:** no Windows, o `usar_o_piscar` com o `conversa_sistema::piscar::do_sistema()` e o `aylis::platform::win::hwnd`.
- **`crates/conversa-sistema/src/piscar.rs` (novo; `lib.rs` com o `pub mod` e a linha na lista):** o *trait* `PiscarJanela` (`piscar(hwnd, piscada)` e `parar(hwnd)`), a `Piscada` (`Algumas`, `Continua`), o `PISCADAS_DA_MENSAGEM` (3) e o `do_sistema()`: o `FlashWindowEx` com o `FLASHW_TRAY | FLASHW_TIMERNOFG` (o botão pisca três vezes e fica aceso até a janela vir para a frente) na mensagem, o `FLASHW_ALL | FLASHW_TIMER` (a barra de título e o botão, sem parar) na chamada e o `FLASHW_STOP` no parar. Fora do Windows, nada (ainda). O `Cargo.toml` ganhou só o comentário (o `Win32_UI_WindowsAndMessaging` já estava).
- **`crates/conversa-testes/src/piscar_falso.rs` (novo; `lib.rs` com o `mod`, o `pub use` e a linha na lista):** o `PiscarFalso`, que guarda os pedidos (`PedidoDePiscar::Piscar(hwnd, piscada)` e `Parar(hwnd)`), com o `pedidos()` e o `tirar()`.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** na IR-20, o contorno em uso desde a 5.6 (a tabela e o detalhe, com o "pronto quando"); a **IR-61** nova (a tabela, o detalhe e a ordem, na Etapa 5).
- **`TODO.md`:** na 5.1, a nota de que o contorno da IR-20 está em uso (no commit das marcas).

## Como foi verificado
- **`app/rust/tests/barra_de_tarefas.rs` (novo, 3, sem janela e sem piscar a barra):**
  - *o contador bate com a soma da lista:* com a lista da *fixture* trocada pelo servidor falso (a direta com 3, a arquivada com 5 e o grupo com 2), o contador do `tskBarra`, o selo da bandeja e a dica dizem 5, o mesmo que o `texto_do_contador(total_de_nao_lidas(..))` da lista do núcleo (a arquivada não conta); com 122, "99+" no contador e no selo e "Conversa — 122 mensagens não lidas" na dica; com uma, "1" e "1 mensagem não lida"; só com a arquivada, sem número e "Conversa"; e o fim da sessão (o `sair_da_conta`) zera os três;
  - *a mensagem nova sem o foco pisca, e a chamada pisca até parar:* pelo caminho de verdade (o WS 2, a sincronização e os avisos do núcleo) e com o `PiscarFalso` e um `hwnd` de mentira: abrir não pisca; com a janela sem o foco, a mensagem pisca `Algumas`; com o foco, avisa e não pisca; com o foco e minimizada, pisca; de volta e sem o foco, pisca; o lote vazio e o `Fechar` não piscam; a chamada pisca `Continua` com a janela focada, e o fim dela pede o `Parar`;
  - *sem o piscar ligado, nada pisca nem cai:* o app sem o `usar_o_piscar` passa pelos avisos e pela chamada; com o piscar e sem o `hwnd`, nenhum pedido.
- **`crates/conversa-sistema/src/piscar.rs` (1):** os sinais do `FLASHWINFO` de cada piscada (sem chamar o `FlashWindowEx`).
- **A bateria:** `cargo fmt`, os dois `clippy` (`--all-targets -D warnings` e o de produção sem `unwrap`/`expect`/`panic`) do `conversa`, do `conversa-sistema` e do `conversa-testes`, e o `cargo test` dos três: tudo verde (60 binários de teste, 367 testes, nenhuma falha; os ignorados são as fotos e os de máquina). Numa das rodadas, com a máquina ocupada, o `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https` (`mensagens_do_chat.rs:1397`, "o `[abrir](javascript:z)` desenhado") falhou uma vez e passou nas sete seguintes (sozinho e com o binário inteiro): é do desenho da bolha (3.x), que este bloco não toca, e fica anotado para quem junta.
- **Provocações (12 de 12 pegas, `provocar-lote.ps1`, cada uma restaurada):** no `ligacao.rs`, o contador com o número cru (sem o "99+" e com o 0), o selo da bandeja vazio, o contador que nunca some (`max(1)`) e a ponte dos avisos sem o piscar; no `barra_de_tarefas.rs`, o piscar com a janela focada (`if false` no `olhando`), o lote vazio piscando, a mensagem piscando sem parar (`Continua`), o fim da chamada piscando em vez de parar, a chamada invertida e o `hwnd` que falta virando 0; no `conversa-modelo`, o total contando a arquivada; no `piscar.rs`, a mensagem piscando a barra de título (`FLASHW_ALL`).
- **Sem foto:** o contador e o selo são desenhados pelo Windows (o `SetOverlayIcon` da barra e o ícone da bandeja), fora do form; o `render_png` do Aylis não os mostra, e nada mudou no desenho da janela.
- **Nenhum teste pisca a barra:** o `do_sistema()` só roda no app; os testes usam o `PiscarFalso`.

## Decisões
- **O selo da bandeja também mostra o número** (o DSK-03 pede "dica e selo com as não lidas"), na mesma cor do contador da barra (`badge_nao_lidas`, a do contador da lista), no lugar do vermelho padrão do Aylis.
- **O piscar segue o `Aviso` do núcleo** (o mesmo dos sons e do toast): a conversa aberta com a janela focada nem avisa (2.11); com a janela focada, outra conversa avisa e não pisca, porque a pessoa está olhando o app. O mudo dos sons (5.2) não apaga o piscar.
- **O botão aceso até o foco** (`FLASHW_TIMERNOFG` com 3 piscadas): o Windows apaga sozinho quando a janela vem para a frente, sem o app pedir o `FLASHW_STOP`. A chamada pede o `parar` porque pisca mesmo com a janela focada.
- **A descrição acessível do contador** ("3 mensagens não lidas", DSK-15) depende do Aylis (IR-61, sem contorno: o `SetOverlayIcon` pelo `hwnd` brigaria com o do `Taskbar`); a linha ficou separada no TODO, com ⛔. A frase está na dica da bandeja.
- **O contador zerado no fim da sessão** já vem daqui (a lista vazia do `Encerramento`), o que a 5.5 pede junto com os toasts ("zerar o contador da barra de tarefas no fim da sessão"); a linha é da 5.5 e fica para ela.

## Pendências / próximos passos
- **5.6 Teste 👤:** "ao focar, para de piscar" pede alguém olhando a barra de tarefas.
- **IR-61 🆕:** com a descrição no `Taskbar`, o app põe nela a frase da dica.
- **IR-20:** com o `WindowCommand::Flash` no Aylis, o app troca o `conversa-sistema` pelo comando.
- **Etapa 6:** a chamada recebida chama o `barra_de_tarefas::piscar_pela_chamada(ui, true)` ao tocar e `false` ao atender, recusar ou perder.
- **Para quem junta as branches:** o `principal.json` ganhou o `tskBarra` depois do `trayIcone` e o `badge_color` no `trayIcone` (o gerado vem junto: rodar o `aylis-tool generate` de novo depois de juntar os forms); o `principal/ligacao.rs` trocou o nome da função da dica (`mostrar_as_nao_lidas`) e ganhou a ponte dos avisos no `seguir_a_sessao`; o `principal/mod.rs` ganhou o `pub mod barra_de_tarefas`; o `main.rs` ganhou o `usar_o_piscar` depois do `usar_a_area`; o `conversa-sistema` e o `conversa-testes` ganharam um `mod` e uma linha na lista do `lib.rs` cada.

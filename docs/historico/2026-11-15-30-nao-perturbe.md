# 2026-11-15 · 30 · Etapa 5.10: o "Não perturbe"

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (a IR-64 nova, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 5.10; FC-614; DSK-07; doc 07 D15; IR-18 (o contorno da 1.18: o `SHQueryUserNotificationState` do `conversa-sistema`); IR-20 (o `piscar_pela_chamada` da 5.6); IR-64 🆕
- **Branch:** `lote/2026-11-15-r4-b`
- **Commits:** `d99d6d6` (o código, o registro, o índice e o doc 09); o seguinte marca o `TODO.md` e preenche este campo

## Contexto
O DSK-07 pede o "não perturbe" do desktop: um modo do próprio app, com prazo, no menu da bandeja (2.19), e o respeito ao "não incomodar", à apresentação e à tela cheia do Windows, sem toast nem som de mensagem; as chamadas, configuráveis (tocar ou só piscar). O web não tem o modo. O estado do Windows já chegava ao app desde a 1.18 (`EventosDoSistema::atencao`, o `SHQueryUserNotificationState`, o contorno da IR-18), sem ninguém usar.

O pedido do lote: **uma função só** diz se o app está calado agora, juntando o modo do app e o Windows, com o relógio por parâmetro; o `sons.rs` pergunta a ela; o toast (5.3) é do lote A, que liga nela.

## O que foi feito
- **`crates/conversa-modelo/src/nao_perturbe.rs` (novo), as regras sem relógio nem disco:**
  - `PrazoDoNaoPerturbe` (`MeiaHora`, `UmaHora`, `DuasHoras`, `AteAsOito`) com o `fim(agora, fuso)`: o "até as 8h" é o próximo 08:00 na hora local (hoje se ainda é madrugada, amanhã depois);
  - `silencio(modo_ate, atencao, agora) -> Option<MotivoDoSilencio>`: o modo do app até o fim do prazo (`agora < ate`) e, sem ele, o `NaoPerturbe`, a `Apresentacao` e a `TelaCheia` do Windows; o `Livre` e o `Ausente` não calam;
  - `ChamadaNoSilencio` (`Tocar`, o padrão, ou `SoPiscar`) e `aviso_da_chamada(silencio, escolha) -> AvisoDaChamada` (`TocarEPiscar` ou `SoPiscar`).
- **`crates/conversa-sessao/src/preferencias.rs`:** no fim da struct, com `#[serde(default)]`, o `nao_perturbe_ate` (o fim, em segundos Unix) e o `chamada_so_pisca_no_silencio`.
- **`crates/conversa-sessao/src/nao_perturbe.rs` (novo), o `NaoPerturbe`:** o modo na memória (lido das preferências ao montar), o relógio do núcleo e a fonte do estado do Windows (`ouvir_o_windows`, um `Fn() -> Atencao`; o `ouve_o_windows` diz se ela foi ligada). O `ligar(prazo, fuso)` e o `desligar` valem na hora; o `gravar` leva à preferência (o prazo que acabou sai). **`NaoPerturbe::calado_agora()`** é a função única; o `motivo_agora`, o porquê; o `aviso_da_chamada_agora`, o da Etapa 6. **`lib.rs`:** o `pub mod` e o `pub use`.
- **`crates/conversa-dados/src/nucleo.rs`:** o núcleo monta o `NaoPerturbe` com as preferências e o relógio dele, e o entrega em **`Nucleo::nao_perturbe()`**.
- **`crates/conversa-midia/src/sons.rs`:** o `Sons::com_o_nao_perturbe(saida, preferencias, nao_perturbe)`; o `ao_avisar` não toca quando o `motivo_agora` diz que está calado (depois do mudo), e o registro diz só o motivo (`debug`). O `Sons::novo` segue sem o modo (os testes da 5.2). **`Cargo.toml`:** o `time` com as macros nos testes (o `Cargo.lock`, uma linha).
- **`app/forms/principal.json`:** o `trayIcone` passou do `menu_items` ao `popup_menu` `pmnBandeja` (no fim dos filhos do form, sem mexer nos outros): "Abrir Conversa", o separador, **"Não perturbe"** com os filhos "Por 30 minutos", "Por 1 hora", "Por 2 horas", "Até as 8h" e "Desligar" (escondido), o separador e "Sair do Conversa"; o `tmrNaoPerturbe` (30 s, desligado). O "Abrir Conversa" e o "Sair do Conversa" continuam pelo `on_menu` com o texto (`MENU_ABRIR`, `MENU_SAIR`). Os textos novos no `pt-BR.json`; o `generated/` e o `code-sync.json` pelo `aylis-tool generate`.
- **`app/rust/src/telas/principal/nao_perturbe.rs` (novo):** `ligar`, `desligar`, `conferir` (no `form_show` e no tique: o prazo que acabou sai da memória e do arquivo) e `mostrar` (o item diz "Não perturbe até 15:00", na hora local, com a marca; o "Desligar" e o tique só com o modo ligado). O disco num `spawn_blocking`. A **`chamada_recebida(ui) -> AvisoDaChamada`**, pronta para a Etapa 6: pisca a barra de tarefas sempre (o `barra_de_tarefas::piscar_pela_chamada`) e diz se o toque sai.
- **`app/rust/src/forms/principal.rs`:** os handlers dos cinco itens e do `tmrNaoPerturbe`; o `form_show` chama o `conferir`. **`principal/mod.rs`:** o `pub mod nao_perturbe`. **`ligacao.rs`:** a nota dos `MENU_ABRIR`/`MENU_SAIR`.
- **`app/rust/src/lib.rs`:** o `ouvir_o_sistema` liga o `nucleo.nao_perturbe().ouvir_o_windows(...)` à `atencao()` dos eventos do sistema (fraca: o núcleo não segura a thread). **`main.rs`:** os sons pelo `Sons::com_o_nao_perturbe` com o modo do núcleo.

## Como foi verificado
- **`conversa-modelo` (6 novos):** os prazos curtos contam de agora; o "até as 8h" é a próxima manhã local (às 22h, de madrugada, às 8h em ponto, às 10h e na virada do ano); o modo vale até o último segundo e não no fim; o Windows cala no "não incomodar", na apresentação e na tela cheia, e não no `Livre` nem no `Ausente`, e o modo do app vence; a chamada no silêncio toca ou só pisca pela escolha; cada motivo tem um nome no registro.
- **`conversa-sessao` (4 novos):** ligado cala até o prazo e volta sozinho (e o desligar antes também); o Windows cala junto com o modo; a chamada no silêncio segue a escolha; o prazo e a escolha ficam nas preferências só pelo `gravar`, voltam na abertura seguinte, e o vencido sai do arquivo.
- **`crates/conversa-midia/tests/nao_perturbe.rs` (novo, 1): *com o modo ligado, nenhuma mensagem toca; ao acabar o prazo, volta sozinho*** — com o `RelogioControlado` do núcleo e a `SaidaFalsa` (nenhum som de verdade): desligado toca; "Por 1 hora" às 14:00 UTC cala até 14:59:59 (nem o `ao_avisar` direto toca); às 15:00 volta sozinho, sem ninguém desligar; as preferências guardam o prazo; o "não incomodar", a apresentação e a tela cheia do Windows calam, a sessão bloqueada não; o "até as 8h" das 23:00 cala até as 08:00.
- **`app/rust/tests/nao_perturbe.rs` (novo, 4, sem janela, com o relógio controlado e o servidor falso):**
  - *com o modo ligado pelo menu, o app cala e, ao acabar o prazo, volta sozinho*: o clique direito no ícone abre o menu da bandeja (a janela dele), o cabeçalho "Não perturbe" não se escolhe, o clique na linha "Por 1 hora" fecha o menu e liga o modo até as 15:00 (o item diz até quando, com a marca; o "Desligar" aparece; o tique liga; o arquivo guarda); meia hora depois o tique não muda nada; às 15:00 o modo volta sozinho antes do tique, e o tique põe o menu e o arquivo como antes;
  - *o prazo da última abertura volta no menu, e o "Desligar" desliga* (no menu e no arquivo);
  - *o prazo que acabou com o app fechado não cala e sai do arquivo ao abrir*;
  - *a chamada pisca sempre e, no silêncio, só toca sem a escolha de só piscar* (com o `PiscarFalso`: nada pisca de verdade): fora do silêncio, toca; no modo do app com o padrão, toca; com o "só piscar", só pisca; o "não incomodar" do Windows também; a sessão ausente, não.
- **Foto:** `foto_do_menu_da_bandeja_com_o_nao_perturbe` (ignorada) → `target/fotos/bandeja-nao-perturbe.png`, olhada: o "✓ Não perturbe até 19:30" (a hora local da máquina, UTC−4) cabe nos 220 px do menu, os prazos e o "Desligar" recuados, os separadores no lugar.
- **Os vizinhos ajustados:** o `janela_principal` conferia o `menu_items` da bandeja e passou a conferir o `popup_menu` (o `pmnBandeja`, os itens de cima e os do "Não perturbe", na ordem); o `eventos_do_sistema` confere que o `ouvir_o_sistema` liga o estado do Windows ao modo (o `ouve_o_windows`).
- **A bateria:** os testes do `conversa-modelo`, `conversa-sessao`, `conversa-dados`, `conversa-midia`, `conversa-sistema` e a do app inteira (`cargo test -p conversa`): verdes. O `bandeja` (3) mostra que o "Abrir Conversa" e o "Sair do Conversa" seguem pelo `on_menu` com o `popup_menu`. Os *doctests* do `conversa-dados` e do app caíram uma vez com o `E0432` (outro lote compilando os mesmos crates no `target/` comum) e passaram de novo. `cargo fmt` e os dois `clippy` (`--all-targets -D warnings` e o de produção sem `unwrap`/`expect`/`panic`) do `conversa-modelo`, `conversa-sessao`, `conversa-dados`, `conversa-midia` e `conversa`: verdes.
- **A primeira rodada da bateria** caiu no `link.exe` sem disco (o C: em 357 MB); o coordenador liberou o disco e ela rodou de novo.
- **Provocações: 15 de 15 pegas** (`provocar-lote.ps1`, cada uma desfeita e conferida):
  - no `conversa-modelo`: o modo valendo no segundo do fim (`<=`); o `Ausente` calando; a tela cheia sem calar; o "só piscar" fora do silêncio (o teste do app); o "até as 8h" às 8h em ponto ficando para hoje;
  - no `conversa-sessao`: o `ligado_ate` sem o vencimento (o teste do `conversa-midia` **não** a pegou, porque o `silencio` também olha o prazo; o do `conversa-sessao` e o do app pegaram); o `gravar` sem tirar o vencido;
  - no `conversa-midia`: o `sons.rs` sem perguntar ao modo;
  - no app: o item sem a marca; o "Desligar" sempre à mostra; o tique sempre desligado; o `conferir` sem tirar o vencido; a chamada sem piscar; o `form_show` sem o `conferir`; o `ouvir_o_sistema` sem ligar o Windows ao modo (o `eventos_do_sistema` pega).
- ⚠️👤 **A conferência à mão** (ligar pelo menu da bandeja, ver o item "até", a mensagem chegando calada, o "não incomodar" do Windows calando, e o modo voltando no fim do prazo) é do responsável.

## Decisões
- **O `Ausente` (a sessão bloqueada, o protetor de tela) não cala:** a pessoa pode estar perto e ouvir, como no web e no celular; o pedido cita o "não incomodar", a apresentação e a tela cheia. O `Atencao::pode_avisar` da 1.18 (que cala o `Ausente`) fica sem uso: a regra é o `silencio`.
- **O modo do app vence o Windows** no motivo (o registro diz "o não perturbe do app").
- **A chamada no silêncio toca por padrão** (perder uma chamada é pior que ouvir); o "só piscar" fica nas preferências, e a tela da escolha é das Configurações (Etapa 8).
- **Os prazos:** 30 minutos, 1 hora, 2 horas e "Até as 8h" (a noite: o próximo 08:00 local). O item do menu diz "Não perturbe até HH:MM" (cabe nos 220 px; o prazo mais longo não passa de um dia).
- **O modo vive no núcleo** (`Nucleo::nao_perturbe()`), não na tela: o som (no `tokio`) e o toast (na tela) perguntam à mesma função, e o relógio é o do núcleo (o controlado nos testes).
- **O tique de 30 s** é o contorno da IR-64 (o menu da bandeja não avisa antes de abrir): o modo volta sozinho na hora (a decisão olha o relógio), e o tique só põe o menu e o arquivo em dia.

## Pendências / próximos passos
- **5.10 Teste ⚠️👤:** a conferência à mão (ligar pelo menu da bandeja, a mensagem chega calada, o "não incomodar" do Windows cala, o modo volta no fim do prazo).
- **Doc 05 (5.11):** o DSK-03 e o DSK-07 ganham o "Não perturbe" (a linha do DSK-03 ainda diz que ele falta).
- **Para quem junta o toast (5.3, lote A):** o toast pergunta a **`nucleo.nao_perturbe().calado_agora()`** (`conversa_sessao::NaoPerturbe::calado_agora`, pelo `Nucleo::nao_perturbe()`) antes de sair; `true` = sem toast. O motivo, para o registro, é o `motivo_agora()` (`MotivoDoSilencio::nome`).
- **Etapa 6:** a chamada recebida chama o `telas::principal::nao_perturbe::chamada_recebida(ui)` (pisca sempre; o `AvisoDaChamada` diz se o toque sai).
- **Etapa 8:** a escolha "chamada no silêncio: tocar ou só piscar" nas Configurações (`NaoPerturbe::definir_chamada_no_silencio` + `gravar`).
- **IR-64:** com o `on_popup` no menu da bandeja, o app tira o `tmrNaoPerturbe` e põe o menu em dia ao abrir.
- **Para quem junta as branches:** o `forms/principal.json` trocou o `menu_items` do `trayIcone` pelo `popup_menu` e ganhou o `pmnBandeja` e o `tmrNaoPerturbe` no fim dos filhos; o `PreferenciasStore` ganhou dois campos no fim; o `Nucleo` ganhou o `nao_perturbe()` (depois do `menu_oculto()`); o `sons.rs` ganhou o `com_o_nao_perturbe`; o `lib.rs` do app, o `ouvir_o_windows` no `ouvir_o_sistema`; o `main.rs`, os sons pelo `com_o_nao_perturbe`; os testes `janela_principal` (o menu da bandeja) e `eventos_do_sistema` (o `ouve_o_windows`) mudaram.

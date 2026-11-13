# 2026-11-13 · 07 · Etapa 2.19: a bandeja e o encerramento

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-227; TODO 2.19; DSK-03, DSK-04
- **Branch:** `iron`
- **Commits:** `a275d0c` (o código, os testes e os docs); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
É o 19º item da Etapa 2. A bandeja existe desde a 0.5 ("Abrir Conversa" e "Sair do Conversa"), mas o X da janela principal fechava o app: no Aylis, fechar o form principal encerra o aplicativo (doc 04 §3.5). Num app que é o aviso das mensagens em segundo plano (sem FCM no desktop, NOT-04), o X precisa esconder a janela na bandeja, e só o "Sair do Conversa" fecha de verdade.

Referências:
- **Web e Kotlin:** não têm bandeja (a aba do navegador e o app do celular ficam abertos sozinhos). O comportamento vem do doc 03 §7 (DSK-03, DSK-04), do doc 07 §3.9 e do FMX (FC-215 do FMX, #27).
- **Aylis:** o `CloseRequested` do Windows (o X e o Alt+F4, que o Windows manda como o X) chama o `Ui::close` do form, que pergunta ao `on_close_query`; o `cancel_close` mantém o form aberto, e o `WindowCommand::Hide` esconde a janela sem fechar o form. O `TrayIcon` usa o `tray-icon` 0.25.1.

## O que foi feito
- **As preferências** (`crates/conversa-sessao/src/preferencias.rs`): o `fechar_para_a_bandeja` (ligado até a pessoa desligar; a escolha fica nas Configurações, FC-804) e o `aviso_da_bandeja_visto`.
- **O núcleo** (`crates/conversa-dados/src/nucleo.rs`):
  - o `fechar_para_a_bandeja()`: a preferência, lida a cada X (a troca vale na hora); sem as preferências, ligado;
  - o `primeira_vez_na_bandeja()`: `true` uma vez só. A marca vai às preferências numa tarefa do runtime (`spawn_blocking`), fora da thread da tela; um `AtomicBool` evita o segundo aviso antes de ela chegar ao disco. Se a gravação falhar, a linha `WARN` vai ao registro, e o aviso volta na próxima abertura;
  - a doc do `conexao()` sem a menção velha ao `fechado_pela_regra`.
- **O form** (`app/forms/principal.json`, `app/locales/pt-BR.json`): o `on_close_query` do `frmPrincipal` e a notificação `ntfBandeja` (a segunda do app, `notification_id` 2) com o texto "O Conversa continua aberto na bandeja. Para sair, clique com o botão direito no ícone e escolha “Sair do Conversa”."; no catálogo, esse texto e os dois da dica.
- **O código da tela:**
  - `app/rust/src/forms/principal.rs`: o `saindo` no `Data`; o `form_close_query` (saindo, sem o núcleo ou com a preferência desligada, deixa fechar; senão, `cancel_close` e esconde); o "Sair do Conversa" e o assistente fechado sem salvar (`sair_do_app`) marcam o `saindo` antes de fechar;
  - `app/rust/src/telas/principal/ligacao.rs`: o `esconder_na_bandeja` (o `Hide`, a janela não mais à mostra no núcleo, a linha "o X escondeu a janela na bandeja" e, na primeira vez, a `ntfBandeja`); o `trazer_para_frente` (o clique, o "Abrir Conversa" e a outra instância) marca a janela à mostra; a ponte da sessão põe a dica do ícone pelas não lidas;
  - `app/rust/src/telas/principal/mod.rs`: a regra `dica_da_bandeja` (só o nome, uma não lida, N não lidas).
  - O `aylis-tool generate` e o `cargo fmt -p conversa` refizeram o `generated/` e o `code-sync.json`.
- **Os docs:** o FC-227 no doc 06 ("Como ficou"), o DSK-03 e o DSK-04 no doc 05.

## Como foi verificado
- `crates/conversa-dados/tests/bandeja.rs` (novo), 4 testes pelo núcleo: o aviso sai uma vez e a marca chega ao arquivo (o núcleo da próxima abertura não avisa); a preferência desligada e religada vale na hora; sem as preferências, o X esconde e o aviso sai uma vez por abertura; a marca que não grava (o arquivo virou pasta) não muda nada na memória e volta a avisar na próxima abertura.
- `app/rust/tests/bandeja.rs` (novo), 3 testes sem janela, com o núcleo de verdade, o socket falso e um serviço de notificações falso:
  - **o X** (o `ui.close`, o que a plataforma chama no X e no Alt+F4) não fecha: o form e o app seguem, o pedido à janela é o `Hide`, a presença vai inativa, a notificação 2 com o texto sai uma vez, a marca chega ao arquivo, e o socket segue com a mesma conexão; o clique no ícone pede o `Show` e marca à mostra; o segundo X esconde sem outro aviso; o "Sair do Conversa" fecha a janela e pede o fim do app (`close_requested`);
  - **com a preferência desligada**, o X fecha e encerra, sem `Hide` e sem aviso;
  - **a dica** diz "Conversa — N mensagens não lidas" com a lista da *fixture* e volta a "Conversa" depois do "Sair da conta".
- A regra da dica em `telas/principal` (`a_dica_da_bandeja_diz_quantas_nao_lidas`) e as preferências novas no `conversa-sessao/tests/sessao.rs` (o padrão, a gravação e a chave que falta).
- Os testes de antes: o `janela_principal.rs` (o "Sair" sem o núcleo, agora pelo `on_close_query` adiado) e o `assistente_do_servidor.rs` (fechar o assistente sem salvar fecha o app, com o núcleo).
- **O ícone que sai e o Explorer que reinicia** (leitura do código, `tray-icon` 0.25.1, `src/platform_impl/windows/mod.rs`): o `Drop` do `TrayIcon` faz o `NIM_DELETE` (o fim do app solta a bandeja do Aylis), e a janela escondida dele trata o `TaskbarCreated` (tira e registra o ícone de novo), com o `ChangeWindowMessageFilterEx` para a mensagem chegar.
- **As provocações** (`provocar219.js`, no rascunho da sessão): 27, todas pegas, com o fonte de volta (data nova e hash conferido) a cada uma:
  - **no núcleo (6):** o X que ignora a preferência, o X que fecha sem as preferências, o aviso que ignora o visto, sem a guarda da abertura (o teste do app não pega, porque o segundo X vem depois de a marca chegar ao disco; o do núcleo pega), o aviso que nunca sai e a marca que não grava;
  - **nas preferências (2):** o X que fecha por padrão e o aviso já visto por padrão;
  - **no form (2):** o `on_close_query` sem o handler e a notificação com o número da do vencimento;
  - **nos handlers (6):** o X que não cancela, que ignora a preferência e que ignora o `saindo`; o "Sair do Conversa" que não marca; o assistente que não marca e o que não fecha (o teste do assistente pega os dois);
  - **na ligação (9):** o X que não esconde, a janela escondida sem a presença, o aviso a cada X, o aviso que não sai, o aviso errado (o do vencimento), a janela trazida sem a presença, a dica que não liga, a dica sem o número e a dica que não vai ao ícone;
  - **na regra (2):** uma não lida no plural e zero com número (o teste da regra e o do app).
- `ferramentas\verificar.ps1`: tudo certo em 370 s (a formatação, o *clippy*, a produção sem `unwrap`, os 609 testes do workspace com os do app e o `cargo deny`). Antes, um `cargo clean` (o disco tinha 9,5 GB livres; depois, 11,7 GB).

## Decisões
- **O X esconde por padrão**, como o FMX e o comum dos mensageiros de desktop: é a bandeja que avisa das mensagens sem FCM. A escolha fica na preferência, e a tela dela é das Configurações (FC-804, Etapa 8).
- **O aviso da primeira vez é a notificação do Windows** (a mesma `Notification` do aviso do vencimento, 2.4), não o balão do ícone: o toast do Windows 10/11 já é o lugar das notificações do app, com o mesmo `app_id`.
- **O "saindo" fica no `Data` do form**, e não numa pergunta ao núcleo: o "Sair do Conversa" roda dentro de um handler do próprio form, e o Aylis adia o `on_close_query` até ele terminar (a instância está emprestada); a marca já está lá quando a pergunta roda.
- **Escondida conta como minimizada** para a presença e a recarga da lista (2.16, 2.7): o `definir_janela_visivel(false)`; o socket continua pela regra D14.
- **"Não perturbe"** fica para o FC-614 (Etapa 5): o menu do `TrayIcon` não tem item desabilitado, e um item que não faz nada confundiria.
- **O selo** no ícone vem com o contador da barra de tarefas (FC-616, TODO 5.6): o mesmo número, a mesma regra.
- **A dica** é texto nosso (o web e o Kotlin não têm bandeja), com o plural certo e sem as arquivadas.

## Pendências / próximos passos
- ⚠️ 👤 Reiniciar o Explorer com o app aberto e ver o ícone voltar (a barra de tarefas some por alguns segundos).
- 👤 Olhar na máquina: o X e o Alt+F4 escondem, o aviso aparece uma vez, o clique traz a janela, a dica com as não lidas, e o "Sair do Conversa" tira o ícone e encerra o processo.
- O "Sair do Conversa" com chamada ativa sai da chamada antes (Etapa 6, `GerenciadorChamadas`).
- A escolha do "fechar para a bandeja" nas Configurações (FC-804).

# 2026-11-28 · 23 · O ativador COM do toast e a resposta digitada no próprio toast

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (a IR-19, doc 09, resolvida no app, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** CON-12, DSK-05; IR-19 (o ativador COM e a resposta digitada); `TODO.md` 5.4 (a nota do "Responder" com o texto) e 5.8 (duas linhas novas); `docs/aylis/pedidos-ao-aylis.md` linhas 1 e 2
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O toast de conversa já abria a conversa pelo protocolo `conversa://`, também com o app fechado (registro `2026-11-27-07`). Faltavam duas coisas da IR-19: o **"Marcar como lida" com o app fechado**, que não fazia nada (o `foreground` só chega pelo `Activated`, com o app aberto), e a **resposta digitada no próprio toast** (o `<input>`). As duas pedem o ativador COM: o app desktop sem pacote só recebe os botões em segundo plano e o texto do campo por um servidor COM do `INotificationActivationCallback`. O responsável decidiu **resolver internamente** e anotar para o desenvolvedor do Aylis.

## O que foi feito
- **`crates/conversa-sistema/src/ativador.rs` (novo):**
  - **o formato dos botões:** `argumentos_da_acao` (`toast;acao=lida;conversa=42`, `toast;acao=responder;conversa=42`) e o `ler_toque`, que valida (só as duas ações; o id só com dígitos, sem zero na frente, positivo, dentro do `i64`) e tira os espaços das pontas do texto (o vazio vira `None`);
  - **o `ToqueNoToast`** (os argumentos e os campos, como o `Activate` entrega) e o repasse a outra instância (`para_repassar`: o `--toque-do-toast=<args>` e o `--entrada-do-toast=<id>=<valor>`; o id do campo só com letras, dígitos, `_` e `-`);
  - **o registro** (`registrar_se_preciso`, pelas `ChavesDoUsuario`, no `HKCU`): o `Software\Classes\CLSID\{396B42E1-AC6F-46FF-9EF5-74B7EDA1473B}\LocalServer32` com `"<exe>" -ToastActivated` (o de outro executável que existe fica, como no protocolo; o quebrado é trocado) e o `CustomActivator` do `Software\Classes\AppUserModelId\Conversa.Desktop` com o CLSID;
  - **a fábrica** (`ligar`, só no Windows): o `IClassFactory` e o `INotificationActivationCallback` pelo `#[implement]` do `windows-core`, registrados pelo `CoRegisterClassObject` (`CLSCTX_LOCAL_SERVER`, `REGCLS_MULTIPLEUSE`) numa thread própria do MTA (os toques chegam numa thread do COM, sem o laço de mensagens do Aylis); o `AtivadorLigado` tira a fábrica (`CoRevokeClassObject`) ao sair. No registro do app, só quantos campos vieram, nunca o texto.
- **`crates/conversa-sistema/src/toast.rs`:** o `PedidoDeToast` ganha o `campo_de_texto` (o `<input id type="text" placeHolderContent>`, antes dos botões), as `acoes_em_segundo_plano` (o `activationType="background"` com os argumentos, que vencem o link) e a `acao_do_campo` (o `hint-inputId`). Dois testes do XML.
- **`crates/conversa-sistema/src/argumentos.rs`:** o `ArgumentosDoApp` ganha o `ativador` (o `-ToastActivated`; o `-Embedding`/`/Embedding` do COM fica de fora) e o `toque` (o repassado); os dois sobem sem janela (o `minimizado`), e o `--sair` vale sobre eles. Dois testes.
- **`crates/conversa-sistema/Cargo.toml`:** a *feature* `Win32_UI_Notifications` do `windows` e o `windows-core = "0.62"` (o código do `#[implement]` chama o `windows_core` pelo nome; o 0.62.2 já estava no `Cargo.lock`, nada baixado). **`src/lib.rs`:** o módulo.
- **`app/rust/src/telas/toasts/ativacao.rs` (novo):** o `ao_tocar` (o toque da fábrica ou o repassado): antes da lista da sessão, guarda (o `ao_carregar`, pela ponte da janela principal, trata na ordem); só a conversa da lista da conta; "Marcar como lida" pelo `marcar_como_lida` da `ligacao` (sem janela); "Responder" com texto pelo `ToastsDeMensagem::responder` (a fila de envio e a conversa lida, sem janela); sem texto, o `ao_clicar` (a janela vem e a conversa abre com o campo focado).
- **`app/rust/src/telas/toasts/servico.rs`:** o `ToastsEmSilencio::com_o_ativador` e o `pedido_pelo_ativador` (no toast de conversa, o campo "Digite uma mensagem", o "Marcar como lida" e o "Responder" em segundo plano; o corpo continua pelo link); o `entregar` ignora os argumentos do ativador se o `Activated` também os mandar; o `usar_os_toasts_do_sistema(ui, ativador)`.
- **`app/rust/src/telas/toasts/mod.rs`:** o `CAMPO_DA_RESPOSTA` (`resposta`) e o módulo; **`ligacao.rs`:** o `marcar_como_lida` visível no crate e os comentários.
- **`app/rust/src/telas/principal/ligacao.rs`:** o `abrir_de_novo` trata o toque repassado antes de trazer a janela (quem decide é a ação); a ponte chama o `ativacao::ao_carregar` com a lista. **`inicio.rs`:** o toque dos argumentos do começo também espera a lista.
- **`app/rust/src/main.rs`:**
  - **a instância única com o `-ToastActivated`:** com o Conversa já aberto, o `repassar_o_toque` liga a fábrica, espera o toque por até 10 s e o repassa (sem núcleo nem janela); sem toque, sai sem repassar;
  - **a primeira instância:** o `registrar_o_ativador` (antes da janela; a instância de teste do `CONVERSA_INSTANCIA` não mexe e fica sem o ativador) e o `ligar_o_ativador` (o toque volta à tela pelo `Poster`), que vive até o fim do `run`; os toasts usam o ativador só se o registro e a fábrica ligaram.
- **`crates/conversa-dados/src/toasts.rs`:** só o comentário do `responder` (o texto vem do ativador).
- **Testes do app:** `app/rust/tests/toasts.rs` (o `PUT /mensagem` no servidor falso e o `com_o_ativador_o_campo_e_os_botoes_em_segundo_plano_marcam_como_lida_e_respondem_sem_abrir`) e `app/rust/tests/protocolo_conversa.rs` (`o_toque_do_ativador_com_o_app_fechado_sobe_na_bandeja_e_espera_a_lista`).
- **Docs:** `docs/aylis/pedidos-ao-aylis.md` (linhas 1 e 2: o que o app resolveu e o que ainda faria sentido o Aylis ter), doc 09 (a IR-19: a linha da tabela e um 🆕), `TODO.md` (a nota na 5.4 e duas linhas na 5.8), `docs/apresentacao/gerador/estado-desktop.json` (CON-12 e DSK-05) e a página gerada.

## As ações com o app aberto e com ele fechado (com o ativador)
| Toque | App aberto ou na bandeja | App fechado |
|---|---|---|
| Corpo do toast | o link pelo protocolo (sem mudança, `2026-11-27-07`) | o app começa com o link |
| "Marcar como lida" | a fábrica da primeira instância → o núcleo marca, sem janela | o COM começa o app com o `-ToastActivated -Embedding` → sobe na bandeja → a fábrica recebe → marca quando a lista chega |
| "Responder" com texto | a fábrica → a fila de envio e a conversa lida, sem janela | o mesmo, na bandeja |
| "Responder" vazio | a fábrica → a janela vem e a conversa abre com o campo focado | sobe na bandeja e, com a lista, a janela vem com a conversa |
| O COM começou outro processo mesmo com o app aberto | o processo novo liga a fábrica, recebe e repassa pela instância única (1.17) | — |

## Como foi verificado
- `cargo build -p conversa` (target `target-com`): passa.
- `cargo test -p conversa-sistema`: 77 da biblioteca (os novos: 5 do `ativador`, 2 do `toast`, 2 do `argumentos`) e os de integração, passam.
- `cargo test -p conversa --test toasts --test protocolo_conversa --test registro_dos_toasts`: 15, 6 e 1, passam; `cargo test -p conversa --lib toasts`: 5, passam.
- `cargo clippy -p conversa-sistema -p conversa`: nenhum aviso nos arquivos desta mudança. O `-D warnings` do conjunto não fechou por coisas de outros agentes no mesmo checkout (o `selo.rs` com o `chunks_exact`, o `codigo_no_chat.rs` que não compilava, avisos no `chat/ligacao.rs` e no `chat/midia.rs`).
- `cargo test -p conversa --test instancia_unica`: o `abrir_duas_vezes_…` e o `o_sair_da_jump_list_…` falham **pelo tempo** (a segunda instância leva de 7 a 14 s, e o teste pede menos de 5 s). Não é desta mudança: o caminho que eles testam não mudou (o `--sair` sai antes de tudo o que é novo), e o mesmo executável com o `--sair` à mão sai em 1 s; o que demora é a primeira execução de cada executável recém-ligado (93 MB, com a libwebrtc estática), e os outros agentes mudavam arquivos a cada rodada, então todo teste começava com um executável novo. Fica para a sessão principal conferir com o checkout parado.
- **Provocações** (quebrar, ver falhar, restaurar com a data atualizada e conferir com o `cmp`):
  1. `toast.rs`: as ações do ativador no `foreground` em vez do `background` → falha o `com_o_ativador_o_campo_vem_antes_…`;
  2. `argumentos.rs`: o `-Embedding` deixa de ser ignorado → falha o `o_comeco_pelo_ativador_sobe_na_bandeja_…` (o `-Embedding` vira um ignorado);
  3. `ativador.rs`: o `ler_toque` sem a recusa do zero na frente → falha o `os_argumentos_ruins_nao_sao_um_toque` (o `conversa=0` passava);
  4. `telas/toasts/ativacao.rs`: sem a conferência da conversa na lista da conta → falha o `com_o_ativador_…` do `tests/toasts.rs` (a resposta à conversa 999 foi para a fila: 2 envios em vez de 1).
  Os quatro restaurados (`cmp` igual, `touch`), e o teste do app passa de novo.
- **Não foi mostrado nenhum toast de verdade nem gravado nada no registro de quem roda:** os testes usam o `ToastsDoSistema` falso, as `ChavesNaMemoria` e chamam o `ao_tocar` como a fábrica chamaria; a fábrica COM e o registro de verdade ficam para o 👤 abaixo.

## Decisões
- **No app, sem o Aylis** (decisão do responsável): a fábrica numa thread própria do MTA não precisa do laço de mensagens do Aylis; o registro vai pelas `ChavesDoUsuario` que o protocolo e o iniciar com o Windows já usam.
- **O corpo continua pelo protocolo:** já funcionava com o app fechado e dá o foco à janela (o processo novo repassa com o `AllowSetForegroundWindow`); o ativador fica para o que roda sem janela.
- **A ação e a conversa nos argumentos do botão,** não no form do toast: com o app fechado, não há form.
- **A primeira instância sempre liga a fábrica** (com o ativador registrado): com o app aberto, o toque chega direto, sem processo novo. O repasse pela instância única fica para a corrida do começo e para a fábrica que não ligou.
- **Com o app fechado, ele fica na bandeja depois do toque** (como o iniciar com o Windows), em vez de sair: os toasts seguintes continuam chegando. Sair depois do toque pediria esperar o envio e o `POST /mensagem/visualizar` antes de fechar (anotado nas pendências).
- **O registro antes da janela, na thread principal:** são poucos valores no `HKCU`, e o serviço dos toasts precisa saber se o ativador ligou ao ser posto.
- **A instância de teste fica sem o ativador:** a fábrica e o CLSID são do app de verdade; os botões dela ficam como antes (pelo `Activated` e pelo link).
- **O `-ToastActivated` sem toque em 10 s:** a instância repassadora sai sem repassar (alguém rodou o comando à mão).

## Pendências / próximos passos
- **👤 O teste de verdade (o responsável; mostra toasts, grava no registro do usuário e abre o app):**
  1. Abrir o Conversa compilado (não a instância de teste): conferir no `regedit` o `HKCU\Software\Classes\CLSID\{396B42E1-AC6F-46FF-9EF5-74B7EDA1473B}\LocalServer32` (o `"<exe>" -ToastActivated`) e o `CustomActivator` em `HKCU\Software\Classes\AppUserModelId\Conversa.Desktop`; no registro do app, "o ativador do toast está ligado".
  2. Com a janela sem o foco, mandar pelo web (conta B) uma mensagem à conta A: o toast tem o campo "Digite uma mensagem" e os botões "Marcar como lida" e "Responder".
  3. Clicar em "Marcar como lida": a janela fica onde está e a conversa fica lida no web.
  4. Outra mensagem: digitar "teste do toast" no campo e clicar em "Responder" (ou Enter): a mensagem chega ao web, a conversa fica lida, a janela não vem.
  5. Outra mensagem: "Responder" com o campo vazio: a janela vem com a conversa e o campo focado.
  6. Sair pelo "Sair do Conversa" da bandeja (conferir no Gerenciador de Tarefas que o processo fechou), mandar outra mensagem e, na Central de Notificações (Win+N), clicar em "Marcar como lida": o Conversa sobe só na bandeja (sem janela) e, depois de carregar, a conversa fica lida no web.
  7. Sair de novo, mandar outra, digitar no campo do toast da central e "Responder": o app sobe na bandeja e a resposta chega ao web.
  8. Repetir o 6 com o corpo do toast: o app abre na conversa (o protocolo, sem mudança).
  9. Anotar se o Windows mostrou algum aviso, se o toque se perdeu na primeira vez (o COM pode demorar a achar a fábrica) ou se abriu um segundo ícone na bandeja.
- **Sair depois do toque com o app fechado** (em vez de ficar na bandeja), se o responsável preferir.
- **O instalador (Etapa 9):** gravar o mesmo `LocalServer32` e o `CustomActivator` (e tirar na desinstalação); hoje é o app que grava ao abrir.
- **No Aylis (o pedido nas linhas 1 e 2):** o mesmo de forma genérica; quando vier, o app troca o `ativador.rs` por ele.
- O cenário `incomingCall` da IR-19 continua de fora.

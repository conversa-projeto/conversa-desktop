# 2026-11-10 · 06 · Etapa 1.17: base da janela e Windows

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.17; FC-115; DSK-09, DSK-10, DSK-25, DSK-28; IR-16 e IR-23 pelos contornos (TODO 1.1, última linha)
- **Branch:** `iron`
- **Commits:** (preencher)

## O que foi feito
- **Manifesto (o contorno da IR-23):** `app/rust/conversa.manifest` (PerMonitorV2 com o `true/pm`, `supportedOS` do Windows 10/11, `asInvoker`), embutido pelo `build.rs` do app (`/MANIFEST:EMBED`, `/MANIFESTINPUT`, `/MANIFESTUAC:NO`, só nos executáveis). O ícone do `iron-build` é outro recurso e não se mistura. O "Gerar código" só cria o `build.rs` se faltar.
- **AppUserModelID:** `conversa_sistema::processo::marcar_aumid(conversa::AUMID)` (`Conversa.Desktop`) no começo do `main`, antes de qualquer janela.
- **Instância única (o contorno da IR-16):** `conversa_sistema::instancia`.
  - A primeira fica com o *mutex* `Local\Conversa.Desktop` (um por sessão do Windows) e uma janela só de mensagens, criada na thread da tela e atendida pelo laço do Iron.
  - A próxima acha o *mutex* e manda os argumentos pelo `WM_COPYDATA` (com a marca "CONV", até 64 KiB, UTF-8). Antes dá à primeira o direito de passar à frente (`AllowSetForegroundWindow`) e sai **antes de montar o núcleo**: nenhum socket.
  - O pedido de fora sem a marca, grande demais ou quebrado é recusado. O que chega antes do `ao_receber` fica guardado (até 16).
  - Com a primeira presa, a próxima desiste em 5 s e sai com erro (nunca vira outra).
  - Na primeira, o pedido volta à tela pelo `Poster` e chama `principal::abrir_de_novo`, que traz a janela (`ui.show` + `WindowCommand::Show`, que restaura a minimizada e passa à frente). O "Abrir Conversa" da bandeja usa o mesmo. No registro, só quantos argumentos vieram.
  - O nome pode ser trocado por `CONVERSA_INSTANCIA` **só no build de desenvolvimento** (`cfg!(debug_assertions)`), para o teste do executável não esbarrar num Conversa aberto.
- **Posição e tamanho:** `remember_placement` no `frmPrincipal` (pela IDE). O Iron guarda em `%LOCALAPPDATA%\conversa\placements.json` e descarta a posição de um monitor que sumiu ou com a barra de título fora da tela (`restore_placement`).
- **Bandeja:** já estava desde o P1 (0.5), com "Abrir Conversa" e "Sair do Conversa" e o teste `janela_principal`.
- **Barra de título:** a do sistema (a borda padrão do form). A `TitleBar` do Iron fica para uma decisão de design do responsável.
- **`conversa-dados`:** "núcleo montado" no registro, ao fim do `Nucleo::montar` (a ordem do começo e a prova do teste).
- **`examples/toast_de_teste.rs`:** mostra um toast de verdade com o AUMID, para a conferência 👤 (não rodado aqui).

## Como foi verificado
- `conversa-sistema`: 4 testes de unidade e 8 com o Windows de verdade (`tests/instancia.rs`): o repasse, o fechamento, os nomes separados, os guardados, o pedido de fora, a primeira presa, argumentos demais e o AUMID.
- App: `tests/base_da_janela.rs` (7) e `tests/instancia_unica.rs` (2).
  - O primeiro lê o manifesto dentro do `.exe` e confere a posição lembrada, a regra do monitor que sumiu, a janela trazida pelo pedido e pela bandeja e os nomes do processo.
  - O segundo abre o `conversa.exe` de verdade como segunda instância: repassou e saiu em 0,7 s, sem "núcleo montado" no registro e sem os argumentos nele. Com a primeira presa, desistiu em 5 s.
- **Provocados:**
  - sem a marca, o *mutex* ignorado e os guardados perdidos (`conversa-sistema`);
  - sem o manifesto, os argumentos no registro, sem o `WindowCommand::Show` e o núcleo montado antes da instância.

  Esse último só foi pego depois que entrou o "núcleo montado": a pasta das preferências não servia de prova. Cada provocação derrubou o seu teste, e tudo foi restaurado (pela IDE nos fontes abertos; o *hash* conferido no `instancia.rs`).
- `verificar.ps1`: "Tudo certo" (141 s). `cargo test --workspace`: 384 passaram, 5 ignorados.
- O "Gerar código" trocou a junção `app/.iron/sdk` para o SDK instalado. Ela foi refeita para a `iron-conversa` e conferida.

## Pendências
- **👤 dois monitores (100% e 150%):** arrastar a janela entre eles e conferir o tamanho certo.
- **⚠️ 👤 o toast:** `cargo run -p conversa --example toast_de_teste`, e conferir o nome "Conversa" no alto do toast (registra o AUMID em `HKCU\Software\Classes\AppUserModelId\Conversa.Desktop`).
- **👤 abrir o app duas vezes de verdade:** a janela aberta vem para a frente, também minimizada ou na bandeja.
- Os argumentos repassados (o `conversa://`) são usados na Etapa 5; o AUMID no atalho, na Etapa 9.

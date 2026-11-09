# I1 — Iron: modelo de app, threads, janelas, sistema, empacotamento e testes

Varredura de 2026-11-08 no Iron `db6f961`. Caminhos relativos à raiz do repositório do Iron.

## 1. Modelo de app

Exemplo completo: `examples/OlaNome/`.
- `OlaNome.ironproj` (JSON): form principal, forms com `auto_create`, `locale`, renderizador por plataforma (`render.windows = d2d`).
- `forms/principal.json`: componentes, eventos ligados por nome (`"on_click": "btn_saudar_click"`).
- `rust/build.rs`: `iron_build::project()` embute forms, temas e assets no exe.
- `rust/src/lib.rs`: `app()` → `Application::bundled(iron::include_project!())` + `generated::register`.
- `rust/src/main.rs`: `app()?.run()`, com `windows_subsystem = "windows"` no release.
- `rust/src/forms/<form>.rs`: o código do usuário — `impl FrmX { handlers }` e o estado da janela em `struct Data`.
- `rust/generated/`: só leitura; a struct de cada form (`create`, `create_in`, `components`, `get`/`get_mut`, `find_*`) e o acesso tipado (`self.edtNome.text(ui)`, `self.lblResposta.set_text(ui, …)`).
- Handler: `(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs)`; os eventos que pedem resposta devolvem `Result<(), String>`.

Linha de comando (`crates/iron-tools/src/main.rs`): `iron-tool new <pasta> <nome> rust`, `generate`, `check`, `run` (compila com a feature `dev`), `publish [--installer]`.

**Crates externos: sim.** O `Cargo.toml` é do usuário; o gerador (`crates/iron-project/src/codegen.rs:1084-1199`, `sync_cargo`) só mexe nas `features` da linha `iron =` com `default-features = false`, no bloco `# iron:render … # iron:render-end`, nas linhas `# pacote do iron` e no `path` do Iron. O exemplo ERP usa `rusqlite` (`examples/ERP/rust/Cargo.toml`). O Iron entra por `path` local (instalação da IDE ou repositório; `codegen.rs:58`); não há publicação no crates.io (versão 0.1.0).

Teste sem janela (`examples/OlaNome/rust/tests/saudar.rs`): `ola_nome::app()` monta o `Ui` sem abrir janela; `ui.find_path("frmPrincipal.btnSaudar")`, `ui.fire(id, "on_click", &EventArgs::None)`, `set_prop`/`get_prop`.

## 2. Threads e assincronia

- O `Ui` não é `Send`. Volta à tela: `ui.poster()` → `Poster::post` (`crates/iron-core/src/post.rs:42`); o `poster` pode ser obtido antes do `run()`.
- `post_to(dono, …)` descarta o trabalho se o form já foi liberado (`crates/iron-core/src/tasks.rs:25`).
- `ui.background(dono, trabalho, fim)`: trabalho numa thread, fim na tela (`tasks.rs:67`).
- `ui.spawn_local(dono, future, fim)` (`tasks.rs:89`): executor próprio na thread da UI (não é tokio). Futures prontos: `ui.http_get` (ureq), `choose_files`, `request_permissions`, `print_pages`.
- Timers: componente `Timer` (`interval`, `precision` normal/high/exact, `background`; `crates/iron-controls-base/src/system.rs:15-66`) e `ui.set_timeout`/`clear_timeout` (`crates/iron-core/src/timers.rs:140`).
- **Tokio integrado: não encontrado** (só por dentro do Bluetooth, `crates/iron-platform-winit/src/desktop_bluetooth.rs`). reqwest/tungstenite assíncronos pedem um runtime próprio numa thread, com os resultados voltando por `poster.post`.
- Diálogos não bloqueiam: `message_dlg` responde por callback (`docs/threads.md:106-110`).
- Diretriz do Iron: eventos reentrantes, um handler por vez; thread é escolha do programador e volta por `post`/`post_to` (`CLAUDE.md`).

## 3. Janelas

- Cada form é uma janela: `ui.show`, `ui.show_modal` (`crates/iron-core/src/forms.rs:203,211`); o modal não bloqueia, só tira a entrada dos forms abertos antes.
- Várias instâncias do mesmo form: `create_form_instance` (`forms.rs:159`), nome `frmX2`; exemplo `examples/Abas`. Janela dona: `set_form_owner` (`forms.rs:444`).
- `Form` (`crates/iron-controls-base/src/basic.rs:105-225`): `topmost`, `show_in_taskbar`, `border_style` (`sizeable`, `single`, `none`, `custom` + `TitleBar` própria, `titlebar.rs`), `window_state` (normal, maximizada, minimizada, tela cheia), `position`, `monitor`, `min_*`/`max_*`, `remember_placement` (`%LOCALAPPDATA%\<app>\placements.json`, `crates/iron-platform-winit/src/placements.rs`); eventos `on_show`, `on_close`, `on_close_query`, `on_activate`, `on_deactivate`; método `move_to_monitor`.
- `WindowCommand` (`crates/iron-core/src/window.rs:22-48`): Minimize, Maximize, Restore, Hide, Show, SetTopmost, StartDrag/StartResize, MoveTo, MoveToMonitor — **só pela API Rust** (`ui.window_command`), sem nome no registro.
- Monitores: `ui.monitors()`, `ui.form_monitor()`, componente `Screen` (`crates/iron-controls-device/src/sensors.rs:852`); `ScaleFactorChanged` tratado (`crates/iron-platform-winit/src/lib.rs:2513`). Teste com DPI misto: não encontrado.
- **Fechar o form principal encerra o app** (`forms.rs:262-266`): para ficar na bandeja, cancelar no `on_close_query` e esconder com `WindowCommand::Hide`.

## 4. Integração com o sistema

| Recurso | Situação no Iron |
|---|---|
| Bandeja | `TrayIcon` (`crates/iron-controls-base/src/tray.rs`): ícone (animado), `hint`, `badge` (ponto ou número), `menu_items` (`Abrir;-;Sair`), `menu_theme`; eventos `on_click`, `on_dbl_click`, `on_menu`; menu desenhado pelo Iron. O crate `tray-icon` só entra no Windows e no macOS (`crates/iron-platform-winit/Cargo.toml`); o `CLASS_PLATFORMS` lista o Linux, mas lá a dependência não existe |
| Toast | `Notification` (`system.rs:739-893`; `crates/iron-platform-winit/src/notify.rs`): WinRT `ToastNotificationManager`, `title`, `text`, `image`, `actions` (`id:Texto;…` → `on_action`), `on_click`, `progress`, `ongoing`, `notification_id` (substitui), form desenhado como imagem; registra o AppUserModelID em `HKCU\Software\Classes\AppUserModelId` na primeira vez (`app_id` padrão `iron.<nome>`). **O clique só chega com o processo vivo** (ativador COM não encontrado); **sem campo de resposta**; serviço só no Windows e no Android (`lib.rs:766-787`); no Linux/macOS vira aviso dentro do app |
| Push | `PushNotifications` (`docs/push.md`): no Windows é WNS e exige MSIX, que o Iron não gera; nunca recebeu de verdade (`docs/testes-em-dispositivos.md:91`). Não se aplica ao Conversa (o servidor só tem FCM) |
| Barra de tarefas | `Taskbar` (`taskbar.rs`), só Windows: progresso, `badge` no botão, botões na miniatura (`on_button`), jump list (`tasks`, abre o app com argumentos) |
| Acesso ao Win32 | `iron_platform_winit::win::{hwnd, on_message}` (`crates/iron-platform-winit/src/win32.rs:79,105`): HWND do form e interceptação das mensagens |
| FlashWindow | não encontrado (dá para chamar pelo `hwnd`) |
| Instância única | não encontrado |
| Deep link | `AppLink.on_link` recebe argumentos com `://` (`crates/iron-platform-winit/src/links.rs:22-29`); registrar o protocolo no Windows: não encontrado (`deep_links` só no Android) |
| Iniciar com o sistema | só pelo instalador NSIS/Inno (`publish.windows.autostart` grava em `HKCU\…\Run`, `crates/iron-tools/src/win_installer.rs:325,499`); em tempo de execução, nada |
| Suspensão, bloqueio, inatividade | nada pronto; só a constante `WM_POWERBROADCAST` (`win32.rs:55`); WTS e `GetLastInputInfo` não encontrados |
| Área de transferência | **só texto** (`crates/iron-core/src/platform.rs:42`; arboard sem features); imagem, arquivos e HTML não |
| Soltar arquivos de fora | sim: `DroppedFile` → `ui.drop_files` (`lib.rs:1325`), `FileDropZone`, `FileInput`, `Uploader`; arrastar do app para fora: não encontrado |
| Abrir/salvar arquivo | `OpenDialog`/`SaveDialog` (rfd, `system.rs:280-359`); `iron_core::files::read/write` |
| Abrir URL | `AppLink.open_url` (ShellExecuteW) |
| Atalhos | `MenuItem.shortcut`, `Form.key_preview`, `ApplicationEvents.on_key_down`, `HotkeyEdit`; globais (`RegisterHotKey`): não encontrado |
| Acessibilidade | AccessKit → UI Automation no Windows (`crates/iron-platform-winit/src/access.rs`); nunca conferido com leitor de tela |
| Traduções do app | `locales/<idioma>.json`, `ui.tr`, `iron::tr`/`tr_with` de qualquer thread, `Application::set_language` ao vivo (`crates/iron-project/src/i18n.rs`) |
| Corretor e sugestão | `spellcheck`/`autocomplete`/`language` no `Edit` e no `Memo`; no Windows, `ISpellChecker` e `TextPredictionGenerator` (`docs/funcionamento.md` "Correção e sugestão de texto") |
| Gravação de uso | `EventRecorder` (`.ironrec`, campos de senha como `*`) e `Analytics`; nada vai para a rede |

## 5. Empacotamento

- `publish` (`crates/iron-tools/src/publish.rs:206-239`): `cargo build --release` → `dist\desktop\<App>.exe`, exe único (forms e assets embutidos); arquivos extras (DLLs) por `publish.windows.files`.
- Tamanho (`docs/medidas.md:10-12`, `docs/renderizadores.md:30-34,133`): ~**2 MB** com Direct2D (o padrão no Windows) × ~18,6–19 MB com Skia.
- Instaladores: `.msi` pelo WiX (por máquina, MajorUpgrade; `publish.rs:253-303`); `nsis` e `inno` por usuário, com autostart, atalho, `close_running` e `data_dir` (`win_installer.rs`).
- Ícone: PNG/SVG vira `.ico` num `.res` (`crates/iron-build/src/lib.rs:415-439`).
- **Não encontrados:** MSIX; assinatura Authenticode (o `codesign` de `publish.rs:1742` é do iOS); atualização automática; manifesto do Windows (o build só põe o ícone); AppUserModelID no processo e nos atalhos (só o do toast).
- Linux: `--target linux` pelo WSL, com `.deb`. macOS: nunca rodou.

## 6. Testes e como um agente opera o app

- **A. Sem janela, no processo:** `cargo test` com `app()`, `find_path`, `set_prop`, `get_prop`, `fire` (§1).
- **B. Roteiros:** `iron-tool script <proj> roteiro.json --output estado.json` (`crates/iron-remote/src/script.rs:1-33`): `click`, `key`, `item`, `drag`, `event`, `set`, `locate`, `close`, `wait` e o `state` lido no fim; em Rust roda no processo do app com `dev`, sem PNG. Exemplos em `examples/scripts/`.
- **C. Imagens:** `IRON_SNAPSHOT=pasta` (com `IRON_BENCH=N`) grava o último quadro de cada janela (build com `dev`; `lib.rs:54-60,2293`); `ui.render_png` (`crates/iron-core/src/paint.rs:220`).
- **D. Com a IDE aberta:** MCP da IDE (`iron-tool mcp`): `open_project`, `build`, `run`, `output`, `stop`, e `app_command` (`crates/iron-ide/src/mcp.rs:127-138`) pelo canal cifrado `iron-devlink`: `tree`, `props`, `set`, `click`, `type`, `key`, `items`, `click_item`, `focus`, `data`, `close`, **`snapshot` (o form em PNG base64, `crates/iron/src/dev.rs:122-137`)**, `trace`, `profile_take`.
- **E. Sem a IDE, inclusive publicado:** componente `McpServer` com `expose_ui` (`docs/mcp.md`; `crates/iron-remote/src/mcp/mod.rs:522-540`): `ui_forms`, `ui_tree`, `ui_get`, `ui_items`, `ui_rows`, `ui_data`, `ui_set`, `ui_click`, `ui_click_item`, `ui_type`, `ui_key`, `ui_invoke`; `McpTool` filhas viram ferramentas do domínio do app; HTTP em `127.0.0.1` com Bearer token; `on_call` audita/recusa. Confirmado pelo autor em 08/11 (`AJUSTES-CONCLUIDOS.md:1222-1237`). Limitações: sem captura de tela, sem mouse por coordenada/hover/roda, sem esconder/mostrar janela, só desktop; **lê campos de senha** — restringir com `forms` e deixar só no build de desenvolvimento.
- **F. Gravações:** `EventRecorder` (`crates/iron-controls-base/src/recorder.rs`).

**Caminho prático para um agente sem mouse:** lógica e telas em `cargo test` (A) e roteiros (B); no desenvolvimento, o `McpServer` com `expose_ui` (E) para ler a árvore, clicar e digitar; para ver a tela, `IRON_SNAPSHOT` (C) ou o `snapshot` pela IDE (D).

## 7. Maturidade (o que afeta o Conversa)

`AJUSTES-PENDENTES.md` (feito, esperando o autor confirmar): `AppLink` (93-108; falta compartilhar no desktop), `BackgroundService` (109-116), Push/`PushTrigger`/`WakeAppAction` (223-252; o toque no desktop não foi feito), NSIS/Inno e `iron::tr` (1187-1204), redimensionar pela borda e `min_*` (1099-1130), abas entre janelas (18-54), `set_prop` passa a disparar `on_change` (1703-1715; muda o comportamento dos handlers), segunda janela do mesmo form vira `frmX2` (1737-1742), buracos do MCP da IDE (1784-1796), política de versões adiada (1095).

`docs/testes-em-dispositivos.md`: macOS nunca rodou (15); bandeja e notificações no macOS só "escritas" (27); push no Windows/Linux nunca recebeu (91); leitor de tela e IME nunca conferidos (118-135); câmera no macOS falta (23); câmera e GStreamer no Linux não conferidos (109, 114).

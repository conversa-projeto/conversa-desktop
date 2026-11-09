# 04 — Auditoria do Iron para o cliente desktop do Conversa

**Data:** 2026-11-08 · **Iron:** `C:\Users\danie\Desktop\GIT\iron`, commit `db6f961` (2026-11-08), o mesmo da worktree `iron-conversa`.
**Método:**
- três varreduras do código do Iron (modelo de app e sistema; controles para chat; mídia, rede e WebView), com `arquivo:linha` — relatórios em `apoio/I1`, `I2`, `I3`;
- build real nesta máquina (`cargo build -p ola_nome`, sucesso em 2 min 16 s) — `apoio/I4` §1;
- pesquisa da libwebrtc da LiveKit para Rust, que decide as chamadas — `apoio/I4` §2;
- cruzamento com o que o Conversa precisa: o contrato (doc 01), as 178 funcionalidades do web (doc 03), os requisitos de desktop do FMX (`docs/auditoria-2026-10/05`, WIN-01–WIN-33) e o que o app Kotlin já implementou.

**Decisões do responsável que valem aqui (2026-11-08):** código do app em **Rust**; **Windows primeiro**; a base Delphi fica congelada como referência, com o **web e o Kotlin como referência principal**; **pode alterar o Iron**, sempre na worktree `iron-conversa`.

Legenda: ✅ o Iron já resolve · 🟡 resolve em parte · ⬜ não tem · **IR-nn** = pendência do Iron (doc 09) · **app** = fica no código do Conversa (crate próprio) · **ext** = biblioteca de terceiros no app.

---

## 1. O que é o Iron, em uma página

- Framework de interface em Rust no molde do Delphi: forms em JSON (`forms/*.json`), componentes com ancestral comum (`ControlBase` + `Component`), propriedades e eventos por nome, `Align`/`Anchors`/`Margins`, temas, camada de dados (`ClientDataSet`) e uma IDE feita com o próprio Iron. Roda no Windows, Linux, macOS, Android, iOS e navegador.
- **Renderizador no Windows:** Direct2D (padrão; exe de ~2 MB em release) ou Skia; o desenho tem de sair igual nos dois.
- **Idade e maturidade:** começou em **25/10/2026**; o repositório público tem 2 commits; um autor (Eduardo, `e-rust`). Muitos recursos estão "feitos, esperando o autor confirmar" (`AJUSTES-PENDENTES.md`, 1.895 linhas) e várias coisas nunca rodaram fora do Windows (`docs/testes-em-dispositivos.md`: macOS nunca rodou; leitor de tela e IME nunca conferidos).
- **Diretrizes que afetam quem estende o Iron** (`CLAUDE.md` do Iron): núcleo sem sistema operacional; toda operação expressável como classe + propriedade + valor (vale para JSON, protocolo, API C e 7 clientes); nada de banco no frontend; biblioteca de terceiros por componente provedor; cores só do tema; repintura do núcleo; listas virtualizadas; "parado não gasta"; classe nova completa (registro em três lugares, catálogo, traduções, exemplo, documentação, teste); antes do commit, testes do workspace, `giant_screen`, `wasm32` e Android (`cargo ndk`).
- **Como o app depende do Iron:** por `path` local (instalação da IDE ou repositório); não há crate publicado (`I1 §1`).

## 2. Como um app Iron é feito (e o que isso muda para o Conversa)

- Projeto `Conversa.ironproj` + `forms/*.json` (o visual) + `rust/` (o código): `build.rs` embute forms, temas e assets; `generated/` (só leitura) tem as structs dos forms e o acesso tipado (`self.lblNome.set_text(ui, …)`); os handlers ficam em `rust/src/forms/<form>.rs` (`I1 §1`).
- **Crates externos à vontade** no `Cargo.toml` do app (o gerador só mexe em linhas marcadas): `tokio`, `reqwest`/`ureq`, `tokio-tungstenite`, `rusqlite`, `serde`, `libwebrtc`… (`I1 §1`).
- **Threads:** o `Ui` não é `Send`; a volta à tela é por `Poster::post`/`post_to` (descarta se o form já foi liberado). Não há tokio integrado: o app sobe um runtime próprio numa thread e devolve os resultados por `post` (`I1 §2`). É o mesmo desenho do Kotlin (coroutines → `StateFlow` → Compose), trocando o `StateFlow` por mensagens postadas na thread da tela.
- **Testes sem janela:** `app()` monta o `Ui` sem abrir janela; o teste acha componentes pelo caminho, muda propriedades e dispara eventos (`I1 §6`). Para um agente operar o app rodando: `McpServer` com `expose_ui` (árvore, clicar, digitar, ler dados) e `IRON_SNAPSHOT`/`snapshot` para ver a tela. **Isso resolve o bloqueio que o FMX tinha** (não compilar nem testar sozinho): aqui dá para compilar, testar e operar o app por linha de comando.

---

## 3. Necessidade × Iron

### 3.1 Fundação

| Necessidade | Iron hoje | Avaliação | Caminho | Evidência |
|---|---|---|---|---|
| Compilar e testar por linha de comando | `cargo build`/`cargo test`, `iron-tool run/publish/script` | ✅ | — | I4 §1, I1 §1, §6 |
| Trabalho em segundo plano e volta à tela | `post`/`post_to`, `background`, `spawn_local`, `Timer` | ✅ | tokio do **app** numa thread + `post_to` | I1 §2 |
| Cliente HTTP com token, JSON, upload em fluxo | `HttpService` só GET, sem cabeçalhos | ⬜ (de propósito) | **ext** (`reqwest` com `rustls`, ou `ureq`) | I3 §3 |
| WebSocket `wss` com reconexão | `tungstenite` só por dentro do Iron | ⬜ | **ext** (`tokio-tungstenite`) + máquina de estados do **app** (como o `RealtimeClient` do Kotlin) | I3 §3 |
| TLS com a CA do mkcert (desenvolvimento) | o Iron usa raízes webpki | — (do app) | **ext**: `rustls` com as raízes do sistema (`rustls-platform-verifier` ou `rustls-native-certs`); protótipo na Etapa 0 (o `curl` do Windows recusa o certificado do mkcert pela checagem de revogação: conferir que o verificador escolhido não faz o mesmo) | I3 §3, doc 02 |
| Banco local (cache, fila de envio, rascunhos) | nada (diretriz: "nada de banco no frontend", que vale para os componentes) | ⬜ | **ext** `rusqlite` (o exemplo ERP do Iron já usa) | I3 §4 |
| Token protegido | nada; o Iron guarda os próprios segredos em JSON sem cifra | ⬜ | **app**: DPAPI no Windows (`windows` crate), *keyring* nos outros sistemas | I3 §4 |
| Registro do app (log com redação) | `EventRecorder`/`Analytics` (uso, não diagnóstico) | 🟡 | **ext** `tracing` + gravação diária com redação (como o `:core:registro` do Kotlin) | I1 §4 |
| Pastas de dados | `app_data_dir` → `%LOCALAPPDATA%\<app>` | ✅ | config em `%APPDATA%`, cache em `%LOCALAPPDATA%` | I3 §4 |
| Textos da interface em pt-BR | `locales/<idioma>.json`, `iron::tr` | ✅ | textos do web (doc 03 §6) | I1 §4 |

### 3.2 Interface geral

| Necessidade | Iron hoje | Avaliação | Caminho | Evidência |
|---|---|---|---|---|
| Tema com as cores do FMX, claro e escuro | tema JSON / paleta do `.ironproj`, cores por nome, troca em execução | ✅ | paleta a partir de `docs/design/cores.md` | I2 §6 |
| Seguir o claro/escuro do Windows | não encontrado | ⬜ | **IR-15** | I2 §6 |
| Temas prontos e cores dos balões (CFG-10, `8b43965`) | troca de tema e paleta em execução | ✅ | **app** | I2 §6 |
| Ícones | Material Symbols e Fluent offline, SVG próprio | ✅ | — | I2 §5 |
| Menus, menu de contexto, diálogos, avisos | `PopupMenu`, `MenuItem`, `MessageDialog`, `Snackbar`, `Banner`, `hint` | ✅ | — | I2 §5 |
| Barra de título própria | `border_style = custom` + `TitleBar` | ✅ | — | I1 §3 |
| Painéis, abas, divisor | `NavigationRail`, `SideSheet`, `Splitter`, `TabControl`, `Expander` | ✅ | — | I2 §5 |
| Animações discretas | `Ui::animate`, `transition`; parado não gasta | ✅ | — | I2 §7 |
| Avatar com presença, contador | `Avatar` (`presence`), `Badge` | ✅ | — | I2 §4, §5 |
| Acessibilidade (Narrador, teclado) | AccessKit → UI Automation; Tab/Shift+Tab; nunca conferido com leitor de tela | 🟡 | conferir na Etapa 1 (**IR-26**, teste) | I1 §4 |
| Zoom da interface (Ctrl+= / Ctrl+−) | não conferido | 🟡 | conferir (escala do `Ui`) | — |

### 3.3 Lista de conversas e chat

| Necessidade | Iron hoje | Avaliação | Caminho | Evidência |
|---|---|---|---|---|
| Lista de conversas (avatar, nome, prévia, hora, não lidas, fixada, seções) | `VirtualList` com modelo de item + `bindings`; `ListView` sem contador | ✅ | `VirtualList` com um form de item | I2 §1 |
| **Lista de mensagens** com bolhas compostas (texto, imagem, áudio, reações, citação), altura variável | `ChatView` só texto (e O(n) por mensagem); `VirtualList` com `sizer` | 🟡 | `VirtualList` + modelos de bolha; **IR-01** (ancorar no fim, carregar no topo mantendo a posição, rolar até um item com deslocamento, refazer alturas de um trecho, barra de rolagem) | I2 §1 |
| Altura de cada bolha | o app mede com `measure_text_wrapped` | 🟡 | **IR-02** (medir um modelo de item fora da tela) ou cálculo no **app** | I2 §1 |
| Texto da mensagem selecionável e copiável | `Label` não seleciona; `Markdown` seleciona mas não tem altura automática | ⬜ | **IR-03** (texto rico selecionável com altura automática e trechos clicáveis: link, menção) | I2 §2, §8 |
| Markdown, blocos de código com realce e Copiar, tabelas | `Markdown` (CommonMark, tabelas, realce de 9 linguagens, Copiar) | 🟡 | usar o `Markdown` + **IR-03** (altura automática); linguagens que faltarem: **IR-03** | I2 §2 |
| Tabelas CSV/TSV (MSG-26, `3689155`) | tabela do `Markdown`; `DataGrid` | 🟡 | **app** (converter para tabela) | I2 §2 |
| Mermaid (diagramas em bloco de código) | não encontrado | ⬜ | **IR-10** (P3; o Kotlin já tem) | — |
| Emoji colorido no texto | Direct2D com fonte colorida (Segoe UI Emoji) | ✅ no Windows | risco no modo de texto `core` com a Noto (**IR-13**) | I2 §2 |
| Seletor de emoji (todos, recentes, busca pt/en) | `EmojiPicker` (1.897), sem tom de pele | 🟡 | **IR-13** (conferir a lista do web; sem tons de pele, como o web) | I2 §2 |
| Figurinhas (Lottie, pacote Noto do web) | `Lottie` (55 emojis Noto, sem evento de fim) | 🟡 | carregar o pacote do web por `load_json`; **IR-14** (conferir os recursos do Lottie usados, evento de fim) | I2 §4 |
| Imagens (PNG, JPEG, WebP), miniatura, avatar redondo | `ImageView` (`set_picture`, `fit`, `radius`), WIC | ✅ | miniatura gerada pelo **app** | I2 §4 |
| GIF (e WebP) animado | só o primeiro quadro | ⬜ | **IR-11** | I2 §4 |
| Visualizador de imagens com zoom, arrastar e galeria | não encontrado | ⬜ | **IR-12** | I2 §4 |
| Áudio: tocar, posição, onda, velocidade (ANX-10, `f351190`) | `MediaPlayer` + `Waveform`; sem velocidade no `MediaPlayer` | 🟡 | **IR-09** (velocidade) | I3 §1, I2 §5 |
| **Áudio gravado no web (WebM/Opus)** | **não toca** (sem Opus nem WebM no symphonia) | ⬜ | **IR-07** (P0: todo áudio gravado no web é `audio/webm`) | I3 §1, doc 03 ANX-11 |
| Vídeo MP4/H.264 na bolha e no visualizador | `VideoPlayer` (Media Foundation) | ✅ | — | I3 §1 |
| Vídeo WebM (VP9/Opus: câmera do web, `77c7821`) | depende das extensões do Windows | 🟡 | **IR-07** | I3 §1 |
| PDF e Office | `DocViewer` (PDF; planilhas; DOCX/ODT só texto; sem PPTX) | 🟡 | usar; o resto abre no programa do sistema | I3 §6 |
| Localização e trajeto (conteúdo tipo 9) | `MapView` (OpenStreetMap, marcadores) | 🟡 | **IR-29** (o `MapView` só desenha marcadores: conferido na matriz do doc 05) | I2 §5 |
| Digitando / gravando | `ActivityIndicator` (`dots`) | ✅ | desligar ao parar (parado não gasta) | I2 §5 |
| Enquete, confirmação de leitura, postagem, pastas | controles comuns | ✅ | **app** (modelos de bolha) | — |

### 3.4 Campo de mensagem e anexos

| Necessidade | Iron hoje | Avaliação | Caminho | Evidência |
|---|---|---|---|---|
| Campo multilinha que cresce, Enter envia, Shift+Enter quebra | `Memo` sem altura automática; Enter sempre quebra (tratável no `on_key_down`) | 🟡 | **IR-06** (altura automática e envio no Enter) | I2 §3 |
| Corretor ortográfico pt-BR | `spellcheck` com o corretor do Windows | ✅ | — | I1 §4, I2 §3 |
| Menção com `@` e lista sugerida | API de sugestões do editor de código, não testada para isso | 🟡 | **IR-06** | I2 §3 |
| Campo rico do web (peças de anexo e de código no texto, ENV-21) | `RichEditor` sem código em linha nem menção | ⬜ | **IR-30** (P2); antes, `Memo` + fila de anexos (como o Kotlin fez antes do FC-416) | I2 §3, doc 03 |
| **Colar imagem e arquivo** (GER-04/WIN-17) | área de transferência só texto | ⬜ | **IR-04** (P0) | I1 §4, I2 §3 |
| Copiar imagem | idem | ⬜ | **IR-04** | I1 §4 |
| Soltar arquivos do Explorer no chat | `ui.drop_files`, `FileDropZone`, `Uploader` | ✅ | — | I1 §4 |
| Arrastar anexo do app para o Explorer | não encontrado | ⬜ | **IR-27** (P3) | I1 §4 |
| IME (composição) | só o texto final | 🟡 | **IR-05** (P2; o pt-BR quase não usa) | I2 §3 |
| Gravar mensagem de voz (tipo 5) | `Microphone` grava só WAV PCM na memória | 🟡 | **IR-08** (gravar comprimido: AAC/M4A ou Opus) | I3 §1 |
| Foto e vídeo da câmera (ANX-20) | `CameraView` (foto PNG, quadros); vídeo só H.264 sem áudio para arquivo | 🟡 | foto ✅; vídeo com áudio: **IR-08** | I3 §1 |
| Abrir/salvar arquivo, abrir com o programa do sistema | `OpenDialog`/`SaveDialog`, `AppLink.open_url` | ✅ | — | I1 §4 |

### 3.5 Integração com o desktop

| Necessidade (requisito WIN do FMX) | Iron hoje | Avaliação | Caminho | Evidência |
|---|---|---|---|---|
| Bandeja com menu e contador (WIN-03) | `TrayIcon` (`badge`, `menu_items`, eventos) | ✅ (Windows/macOS) | — | I1 §4 |
| Fechar (X) ≠ sair (WIN-04) | fechar o principal encerra o app; `on_close_query` + `Hide` | 🟡 | **app** (cancelar e esconder; IR-22 dá nome no registro a esconder/mostrar/topo/piscar) | I1 §3 |
| Toast de mensagem com ações (WIN-05, NOT-02) | `Notification` (toast WinRT, `actions`, `on_click`, substituir por id) | 🟡 | **IR-19** (resposta no toast; clique com o app fechado — menos urgente, o app fica na bandeja) | I1 §4 |
| Chamada recebida em destaque | janela própria `topmost` | ✅ | form próprio no topo + toque em loop | I1 §3 |
| Contador e progresso na barra de tarefas (WIN-11/15) | `Taskbar` (`badge`, progresso, botões, jump list) | ✅ | — | I1 §4 |
| Piscar na barra de tarefas (WIN-11) | não encontrado (há o `hwnd`) | ⬜ | **IR-20** | I1 §4 |
| Instância única com repasse de argumentos (WIN-09) | não encontrado | ⬜ | **IR-16** (P0) | I1 §4 |
| Protocolo `conversa://` (CON-12, WIN-28) | `AppLink.on_link` recebe; registrar no Windows não existe | 🟡 | **IR-17** | I1 §4 |
| Iniciar com o Windows (WIN-08) | só pelo instalador | 🟡 | **IR-21** (ligar/desligar em execução) | I1 §4, §5 |
| Suspender, bloquear sessão, ociosidade, rede (WIN-14/24, D13, presença) | nada pronto | ⬜ | **IR-18** (P0) | I1 §4 |
| Janela flutuante da chamada, conversa em janela separada (CON-10) | vários forms, `topmost`, instâncias do mesmo form | ✅ | — | I1 §3 |
| Posição das janelas, vários monitores, DPI (WIN-10) | `remember_placement`, `monitors`, `ScaleFactorChanged` | ✅ (DPI misto não testado) | conferir | I1 §3 |
| Atalhos de teclado (WIN-12, doc 03 §7.1) | `shortcut`, `key_preview`, `on_key_down` | ✅ | — | I1 §4 |
| Sons (mensagem, toque, chamando) e dispositivo de saída (WIN-06) | `MediaPlayer`, `AudioOutput` | ✅ | — | I3 §1 |
| "Não perturbe" do Windows (WIN-07) | não encontrado | ⬜ | **app** (`SHQueryUserNotificationState`) ou **IR-18** | — |

### 3.6 Chamadas

| Necessidade | Iron hoje | Avaliação | Caminho | Evidência |
|---|---|---|---|---|
| Pilha WebRTC (ICE/TURN relay, WHIP/WHEP, Opus, H.264/VP9 para gravar) | nada | ⬜ | **ext** `libwebrtc` da LiveKit (ADR 0004; protótipo na Etapa 0) | I3 §9, I4 §2 |
| Cancelamento de eco, supressão de ruído, ganho | nada | ⬜ | **ext** (ADM/APM da libwebrtc) | I3 §1, I4 §2 |
| Mostrar vídeo remoto e a prévia local | `VideoPlayer::sink` → `FrameSink::push_frame` (de qualquer thread) | 🟡 | **IR-25** (superfície de vídeo leve: sem controles de player, espelho, `cover`, cantos) | I3 §1 |
| Compartilhar tela com seletor | nada no Iron | ⬜ | **ext** (`desktop_capturer` da libwebrtc) + seletor no **app** | I4 §2 |
| Escolher microfone, alto-falante, câmera (WIN-30) | `input_devices`, `AudioOutput`, `cameras()` | 🟡 | a libwebrtc usa os próprios dispositivos: alinhar no protótipo | I3 §1 |
| Indicador de fala | nível do microfone | 🟡 | **ext** (`audioLevel` da libwebrtc, como o `DetectorDeFala` do Kotlin) | — |
| Alternativa: chamada pela página do web num WebView2 | `WebView` (wry) sem tratar permissões nem script inicial | 🟡 | **IR-24** (só se o ADR 0004 cair na opção de reserva) | I3 §2 |

### 3.7 Distribuição e testes

| Necessidade | Iron hoje | Avaliação | Caminho | Evidência |
|---|---|---|---|---|
| Exe pequeno, assets embutidos | exe único, ~2 MB com Direct2D | ✅ | + a libwebrtc (dezenas de MB) | I1 §5 |
| Instalador por usuário (WIN-18) | NSIS/Inno por usuário com autostart, atalho, `close_running` | ✅ | — | I1 §5 |
| Manifesto (PerMonitorV2, Windows 10/11) e AppUserModelID no processo e no atalho (WIN-28) | só o ícone; AUMID só do toast | ⬜ | **IR-23** | I1 §5 |
| Assinatura de código (WIN-20) | não encontrado | ⬜ | **IR-23** (P2) | I1 §5 |
| Atualização automática (WIN-19) | não encontrado | ⬜ | **IR-23** (P2) ou **app** | I1 §5 |
| Teste sem janela, roteiros | ✅ | ✅ | — | I1 §6 |
| Um agente operar e **ver** o app rodando | `McpServer` (sem imagem), `snapshot` só pela IDE, `IRON_SNAPSHOT` | 🟡 | **IR-28** (`ui_snapshot` no `McpServer`) | I1 §6 |

---

## 4. Placar

Contando as linhas das tabelas da §3 (83 necessidades; a do TLS, que é só do app, fica fora da conta):

| | Quantas | Quais (resumo) |
|---|---|---|
| ✅ o Iron resolve | 31 | build e testes, threads, pastas, textos, tema, temas prontos, ícones, menus, diálogos, barra de título, painéis, animações, avatar, lista de conversas, emoji colorido no Windows, imagens, vídeo MP4, digitando, enquete/postagem/pastas, corretor, soltar arquivos, abrir/salvar, bandeja, chamada recebida no topo, barra de tarefas, janelas, monitores, atalhos, sons, exe, instalador, testes sem janela |
| 🟡 em parte | 27 | log, acessibilidade, zoom, lista de mensagens, altura das bolhas, Markdown, CSV, seletor de emoji, figurinhas, áudio (velocidade), vídeo WebM, PDF/Office, mapa com trajeto, campo que cresce, menção, IME, gravação de voz, vídeo da câmera, fechar ≠ sair, toast, protocolo, iniciar com o Windows, vídeo da chamada, dispositivos, indicador de fala, WebView para chamada, agente ver a tela |
| ⬜ não tem | 24 | HTTP, WebSocket, banco, token (do app, de propósito), tema do sistema, texto selecionável, Mermaid, GIF animado, visualizador de imagem, **áudio WebM/Opus**, campo rico, **colar e copiar imagem**, arrastar para fora, piscar, **instância única**, **energia/sessão/ociosidade**, "não perturbe", **WebRTC**, AEC, compartilhar tela, manifesto/AUMID, assinatura, atualização automática |

**Leitura:** o que falta no Iron se divide em três grupos.
1. **Coisas que são do app de qualquer jeito** (rede, banco, sessão, log, regras): o Iron não quer tê-las (diretriz "nada de banco no frontend", "a tela é o frontend"). No Kotlin elas também são código próprio (`:core:network`, `:core:database`, `:core:datastore`, `:core:registro`).
2. **Lacunas do Iron que qualquer app de mensagens sente** (IR-01, 03, 04, 07, 16, 18 são P0): viram pendências do Iron, feitas na worktree `iron-conversa` com as regras do Iron (doc 09).
3. **Chamadas:** nada no Iron; a libwebrtc vem de fora (ADR 0004), e o Iron só mostra o vídeo (IR-25).

---

## 5. Riscos de usar o Iron

| # | Risco | Impacto | Mitigação |
|---|---|---|---|
| R1 | **Framework muito novo** (2 semanas de vida pública, um autor) e API em movimento — ex.: `set_prop` passou a disparar `on_change` (`AJUSTES-PENDENTES.md:1703-1715`); política de versões adiada (`:1095`) | Mudanças do Iron quebram o app | Fixar o Iron num commit (a worktree `iron-conversa` é a dependência do app); atualizar de propósito, com os testes do app; registrar cada atualização no histórico |
| R2 | Dependência por `path` local (não há crate publicado) | Build do app depende da pasta do Iron ao lado | Caminho relativo documentado (`../../iron-conversa`); para outra máquina, a branch `iron-conversa` publicada (decisão do responsável) |
| R3 | Recursos "feitos, falta o autor confirmar" | Comportamento pode mudar | Cobrir com testes do app o que o Conversa usa |
| R4 | **Lista de mensagens** é a peça mais exigida do app e a mais incompleta no Iron (IR-01/02/03) | Rolagem, carregar antigas, selecionar texto | Fazer IR-01–03 na Etapa 1, com a medição de desempenho do Iron (`giant_screen`, lista com 1 milhão de itens) |
| R5 | Mudanças no Iron precisam seguir as regras dele (registro, catálogo, traduções em 11 idiomas, docs, testes em wasm e Android) | Custo maior por mudança | Preparar o ambiente (alvo `wasm32`, `cargo-ndk`) na Etapa 0; agrupar as mudanças por crate |
| R6 | Mudanças minhas no Iron podem divergir da `main` dele (outras sessões trabalham lá) | Conflito na hora de juntar | Mudanças pequenas e separadas por assunto na `iron-conversa`; quem junta na `main` é o autor |
| R7 | WebRTC fora do Iron (libwebrtc da LiveKit: binário baixado no build, dezenas de MB) | Chamadas são o maior risco técnico | Protótipo antes (Etapa 0, ADR 0004); a mídia fica atrás de um *trait* (`MidiaChamada`, como no Kotlin) |
| R8 | macOS e Linux pouco testados no Iron | Atrasar a versão Linux/macOS | Decisão do responsável: Windows primeiro; a camada de sistema fica isolada (`conversa-sistema`) |
| R9 | Acessibilidade e IME nunca conferidos | Narrador e teclados asiáticos | Conferir na Etapa 1 (IR-26, IR-05) |

---

## 6. Avaliação: o Iron serve para o Conversa?

**Sim, com condições.**

- **A favor:**
  - compila e testa por linha de comando nesta máquina (o que o Delphi Community impedia);
  - exe pequeno com Direct2D;
  - já traz bandeja, toast, barra de tarefas, janelas `topmost`, temas por paleta, `VirtualList`, Markdown com código, emoji, Lottie Noto, players de mídia, câmera, microfone, mapa, PDF e instaladores por usuário;
  - um agente consegue operar o app pelo `McpServer`;
  - o Rust deixa a libwebrtc nativa ao alcance sem *shim* C (o que no Delphi custava 8–14 semanas).
- **Condições:**
  1. as pendências P0 do Iron (doc 09: IR-01, 03, 04, 07, 16, 18) feitas na worktree `iron-conversa` **antes** das etapas que dependem delas;
  2. o protótipo das chamadas com a libwebrtc (Etapa 0, ADR 0004) passar nos critérios;
  3. o Iron fixado num commit, com atualização deliberada (R1).
- **Comparação rápida com a base Delphi congelada:** a base Delphi não compila nem roda testes nesta máquina, exige *shim* para a libwebrtc e o FFmpeg GPLv3 no legado; a do Iron perde os *frames* FMX prontos (a interface é refeita), mas a referência visual e de comportamento agora é o web e o Kotlin, não o FMX.

---

## 7. O que reaproveitar, e de onde

| De onde | O quê | Para |
|---|---|---|
| **Kotlin** (`conversa-android-kotlin`, branch `reescrita`, ~40 mil linhas, 649 itens do TODO feitos) | Regras puras de `core/model` (texto, menções, "parece código", destaque de código, tabela CSV, agendamento, reações, enquetes, presença, ordenação da lista); DTOs e mapeadores de `core/network`; `RealtimeClient`, `EventoSocket`, `ServerConfig`, `ErroApi`, `Interceptadores`; `SyncManager`, `ConexaoTempoReal`, `EnvioMensagens`, `CicloSessao`, repositórios de `core/data`; `GerenciadorChamadas` (máquina de estados com "geração"), `ClienteWhipWhep`, `SdpOpus`, `DetectorDeFala`, `MidiaChamada`; os testes (como especificação) e as armadilhas do `docs/historico` | `conversa-modelo`, `conversa-rede`, `conversa-dados`, `conversa-chamada`, `conversa-webrtc` (doc 07 §2) — tradução direta para Rust |
| **Web** (`conversa-web`, `1dab7dd`) | Comportamento, textos exatos (doc 03 §6), sons (`notification.mp3`, `toque.mp3`, `chamando.mp3`), o pacote de figurinhas Noto, o protocolo da chamada (pré-conexão, sinais 57) | Toda a interface e as regras de UX |
| **FMX** (`docs/auditoria-2026-10`, `legado/`) | Paleta (`docs/design/cores.md`), requisitos de desktop WIN-01–WIN-33 (viram DSK-xx), ícone do app, o protótipo de WebSocket (`ferramentas/prototipo-ws`: *keepalive*, reconexão, 502 do nginx) | Tema, doc 05, Etapa 0 |
| **Base Delphi** (`nova-base`, congelada) | *Fixtures* JSON reais higienizadas (`testes/fixtures/*.json`, 31 arquivos); a ideia do endereço único (`Conversa.Dominio.Endereco`) e do log com redação | Testes do contrato (recapturar o que mudou, doc 02 §5) |

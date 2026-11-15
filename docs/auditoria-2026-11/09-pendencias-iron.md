# 09 — Pendências do Iron para o Conversa (IR-01 … IR-45)

**Data:** 2026-11-08 · **Base:** doc 04 desta pasta e `apoio/I1`–`I4` · **Iron:** `db6f961`.
**Decisão do responsável (2026-11-08):** o que faltar no Iron pode ser feito **no próprio Iron**, sempre numa worktree nova: `C:\Users\danie\Desktop\GIT\iron-conversa` (branch `iron-conversa`, criada em 2026-11-08 a partir do `db6f961`). A árvore principal do Iron (`C:\Users\danie\Desktop\GIT\iron`) não é tocada: outras sessões trabalham lá.

> 🆕 **2026-11-13: o Iron virou o Aylis** ([ADR 0005](../adr/0005-iron-virou-aylis.md); registro `2026-11-13-01`). Em 2026-11-12 o framework passou a se chamar Aylis (`github.com/e-rust/aylis`, clone em `C:\Users\danie\Desktop\GIT\aylis`), com histórico novo, e a `iron-conversa` saiu da máquina sem nenhuma IR feita nela. Daqui em diante, onde está escrito Iron leia-se Aylis:
> - **A worktree:** `C:\Users\danie\Desktop\GIT\aylis-conversa`, branch `aylis-conversa`, criada do `main` em `3255a77` (0.2.0-beta.5).
> - **Os nomes:** os crates são `aylis-*` (`iron-core` → `aylis-core`, `iron-platform-winit` → `aylis-platform-winit`...), a ferramenta é o `aylis-tool`, e as variáveis são `AYLIS_*` (`AYLIS_SNAPSHOT`, `AYLIS_UPDATE_VISUAL`).
> - **O registro das IR:** vai para o `docs/ajustes-pendentes.md` da worktree.
> - **O caminho do Aylis:** a junção `app/.aylis/sdk`. O `"sdk": ".aylis/sdk"` do `.aylisproj` faz o gerador manter esse caminho, sem trocar a junção.
> - **O que fica igual:** os números IR-01 … IR-37 e o texto abaixo, que registram o tempo do Iron (`db6f961`). Da IR-38 em diante, as pendências já são do Aylis (`3255a77`).
>
> Este documento é o equivalente, para o Iron, do doc 08 (pendências do servidor): o que o Conversa precisa que o Iron tenha, com prioridade, o lugar no Iron, o contorno no app enquanto não existe e como provar que ficou pronto.

---

## 1. Regras para mexer no Iron (resumo do `CLAUDE.md` do Iron)

1. **Onde:** só na worktree `iron-conversa`. Nada na `main` do Iron, nem na pasta `C:\Users\danie\Desktop\GIT\iron`.
2. **Idioma e nomes:** texto em pt-BR (comentários, docs, mensagens, commits); **nomes em inglês** (funções, tipos, propriedades, eventos, testes, chaves de JSON).
3. **Diretrizes de arquitetura:** núcleo (`iron-core`) sem sistema operacional (o que é do sistema vira *trait* de serviço em `platform.rs`, implementado em `iron-platform-winit`); toda operação com nome no registro (propriedade, evento ou método do `invoke`), para valer no JSON, no protocolo, na API C e nos clientes; biblioteca de terceiros por componente provedor; cores só do tema; repintura do núcleo; listas virtualizadas; "parado não gasta"; sem `unsafe` fora de FFI de plataforma/renderizador (com `// SAFETY:`).
4. **Classe nova completa:** registro em `iron_controls::register`, `iron_build::CLASSES` e `iron::classes` (o teste `crates/iron/tests/classes.rs` confere); `iron_build::CLASS_PLATFORMS` se depender de plataforma; `iron-tool update-catalog`; rótulos traduzidos (`iron-tool translations`, 11 idiomas); conteúdo de exemplo em `iron::samples`; `iron-tool docs`; teste. Guia: `docs/criar-componente.md` do Iron.
5. **Antes de cada commit no Iron** (nesta ordem): `cargo test --workspace --exclude iron-platform-winit`; `cargo test --release -p iron-controls --test giant_screen`; `cargo check -p <crate> --target wasm32-unknown-unknown` dos crates mexidos; `cargo ndk -t x86_64 -P 26 check -p <crate>` com `ANDROID_NDK_HOME`; se mudou tela da IDE de propósito, `IRON_UPDATE_VISUAL=1 cargo test -p iron-ide --test visual`.
   - **Preparar nesta máquina (Etapa 0):** `rustup target add wasm32-unknown-unknown`, `rustup target add x86_64-linux-android` e `cargo install cargo-ndk` — **feito em 2026-11-09** (`cargo-ndk` 4.1.2); o NDK `30.0.16248370` já está em `%LOCALAPPDATA%\Android\Sdk\ndk` (`ANDROID_NDK_HOME` só na sessão do shell).
6. **Registro das mudanças no Iron:** cada pendência feita entra no `AJUSTES-PENDENTES.md` da worktree (é onde o Iron registra "o que espera o autor confirmar") e no histórico deste repositório (`docs/historico/`, fluxo "Iron").
7. **Commit e push no Iron:** o `CLAUDE.md` do Iron diz "commit só quando o autor pedir; push também". Proposta (decisão do responsável, doc 00 §4): commits locais na branch `iron-conversa` com a autorização do responsável; push e junção na `main` do Iron só pelo autor do Iron.
8. **O app aponta para a worktree:** no `Cargo.toml` da raiz do *workspace* (`conversa-desktop/`), `iron = { path = "../../iron-conversa/crates/iron", default-features = false, features = [...] }`; no `app/rust/Cargo.toml` gerado pelo Iron, o mesmo caminho fica `../../../../iron-conversa/crates/iron` (quatro níveis). O mesmo vale para o `iron-build`. Conferir no protótipo P1 (FC-100) qual dos dois o `iron-tool generate` respeita. 🆕 **Resposta (P1, 2026-11-09): nenhum dos dois.** O gerador escreve `iron = { path = "../.iron/sdk/crates/iron", … }` (e o `iron-build` igual) no `app/rust/Cargo.toml`, e `app/.iron/sdk` é uma junção, fora do git, até a pasta de onde o `iron-tool` foi compilado (`iron_root()`, `crates/iron-project/src/codegen.rs:39`; a junção em `ensure_sdk_link`, `:120`). Por isso o `iron-tool` usado é o compilado da `iron-conversa` (`target\release\iron-tool.exe` dela), e o `Cargo.toml` da raiz tem `exclude = ["app/.iron"]`: sem ele, os crates da junção viravam membros do *workspace*. Passo a passo: README, "Como compilar". Atualizar o Iron do app = trazer commits da `main` do Iron para a `iron-conversa` de propósito, rodar os testes do app e registrar no histórico (risco R1 do doc 04).

---

## 2. Resumo

| # | Pendência | Prioridade | Crate(s) do Iron | Bloqueia (etapa do TODO) | Contorno no app enquanto não existe |
|---|---|---|---|---|---|
| IR-01 🆕 feita na worktree, sem commit (`2026-11-13-16`) | `VirtualList` para chat: ancorar no fim, carregar no topo mantendo a posição, rolar até item com deslocamento, refazer alturas de um trecho, barra de rolagem | **P0** | `iron-controls-base` (`recycler.rs`) | 3 (mensagens) | nenhum bom (o `ChatView` é só texto e O(n)) |
| IR-02 🆕 feita na worktree, sem commit (`2026-11-13-18`) | Medir a altura de um item pelo próprio modelo (fora da tela) | P1 | `iron-controls-base`, `iron-core` | 3 | o app calcula com `measure_text_wrapped` |
| IR-03 🆕 feita na worktree, sem commit (`2026-11-13-17`) | Texto rico **selecionável** com altura automática e trechos clicáveis (link, menção, código em linha), para as bolhas; `Markdown` com `auto_size` | **P0** | `iron-controls-base`, `iron-markdown` | 3 | `Label` sem seleção + "Copiar texto" no menu |
| IR-04 | Área de transferência com **imagem**, **arquivos** e HTML (ler e gravar) + evento de colar no `Memo` | **P0** | `iron-core` (`platform.rs`), `iron-platform-winit` | 4 (anexos) | 🆕 contorno no colar do campo desde a 4.15: o `conversa-sistema` (`area_de_transferencia.rs`) lê os arquivos (`CF_HDROP`), a imagem (`CF_DIBV5`/`CF_DIB`) e o texto no Ctrl+V, no Shift+Insert e no "Colar" do menu do campo; o HTML, gravar imagem e o colar fora do campo continuam sem (registro `2026-11-15-20`) |
| IR-05 | IME com composição no campo e posição da janela do IME | P2 | `iron-platform-winit`, `iron-controls-base` | — | só o texto final |
| IR-06 🆕 feita na worktree, sem commit (`2026-11-13-19`) | `Memo` de chat: altura automática até um máximo, `submit_on_enter` (Shift+Enter quebra), sugestões ancoradas no cursor (menção `@`) | P1 | `iron-controls-base` (`memo.rs`) | 3, 7 | `on_key_down` + `suppress_key`; altura calculada no `on_change` |
| IR-07 | **Tocar WebM e Opus** (áudio gravado no web, vídeo da câmera do web) no `MediaPlayer` e no `VideoPlayer` | **P0** | `iron-media` | 4 | a própria `AudioSource` (WebM/Ogg + Opus) no `AudioPlayer::open` do `iron-media`, sem o componente `MediaPlayer` (provado no P4, 2026-11-09) |
| IR-08 | Gravar comprimido: voz em AAC/M4A (ou Opus/WebM) e vídeo com áudio | P1 | `iron-media` | 4 | WAV (grande: ~11 MB por minuto em 48 kHz estéreo) |
| IR-09 | Velocidade de reprodução no `MediaPlayer` (1×, 1,5×, 2× e 3×, como o web), com o tom preservado | P2 | `iron-media` | — (ANX, P2; feita na F8) | sem velocidade |
| IR-10 | Mermaid (diagrama) nos blocos de código do `Markdown` | P3 | `iron-markdown` | — (P3; F8) | mostrar o código |
| IR-11 | GIF e WebP **animados** no `ImageView` | P1 | `iron-core` (imagem), `iron-d2d`, `iron-skia` | 4 | primeiro quadro |
| IR-12 | Visualizador de imagens (zoom, arrastar, galeria com setas, girar) | P1 | `iron-controls-base` | 4 | abrir no programa do sistema |
| IR-13 | Emoji: lista e grupos do `EmojiPicker` iguais aos do web (sem tons de pele nem bandeiras, como o web), emoji colorido garantido nos modos de texto do projeto | P2 | `iron-controls-base` (`emoji.rs`), `iron-core` (`textcore.rs`) | 7 | Segoe UI Emoji pelo Direct2D |
| IR-14 | `Lottie`: conferir o pacote de figurinhas Noto do web (recursos usados), evento de fim | P1 | `iron-vector` | 7 | só as 55 do Iron |
| IR-15 | Seguir o claro/escuro do sistema (e avisar quando muda) | P2 | `iron-core`, `iron-platform-winit` | 8 | escolha manual |
| IR-16 | **Instância única** com repasse dos argumentos à instância aberta | **P0** | `iron` (`Application`), `iron-platform-winit` | 5 (desktop) | *mutex* + `WM_COPYDATA` pelo `hwnd` no app |
| IR-17 | Registrar o protocolo `conversa://` no Windows (e no instalador) | P2 | `iron-platform-winit`, `iron-tools` | 5 | chave em `HKCU\Software\Classes` pelo app; 🆕 em uso desde a 5.8 (`conversa-sistema` `protocolo.rs`; registro `2026-11-15-29`) |
| IR-18 | **Eventos do sistema:** suspender/retomar, bloquear/desbloquear a sessão, segundos sem uso, rede caiu/voltou, "não perturbe"/apresentação | **P0** | `iron-core` (serviço), `iron-platform-winit` | 2 (presença), 5 | `on_message` do `hwnd` no app (só Windows) |
| IR-19 | Toast: resposta digitada ("Responder"), clique com o app fechado (ativador COM), cenário de chamada; 🆕 (5.2) o toast em silêncio (o `priority: low` não chega ao Windows) | P1 | `iron-platform-winit` (`notify.rs`) | 5 | ações sem texto; janela própria para a chamada; 🆕 o silêncio pelo serviço de notificações do app (`conversa-sistema` `toast.rs`, desde a 5.3; registro `2026-11-15-24`) |
| IR-20 | Piscar na barra de tarefas (`FlashWindowEx`) | P1 | `iron-core` (`WindowCommand`), `iron-platform-winit` | 5 | `FlashWindowEx` pelo `hwnd` no app; 🆕 em uso desde a 5.6 (`conversa-sistema` `piscar.rs`; registro `2026-11-15-22`) |
| IR-21 | Iniciar com o sistema ligado/desligado em execução | P1 | `iron`, `iron-platform-winit` | 5 | `HKCU\…\Run` pelo app; 🆕 em uso desde a 5.7 (`conversa-sistema` `iniciar_com_o_windows.rs`; registro `2026-11-15-28`) |
| IR-22 | Comandos de janela (esconder, mostrar, por cima, piscar) com nome no registro (método `invoke`) | P2 | `iron-controls-base` (`Form`) | — | `ui.window_command` em Rust |
| IR-23 | Distribuição: manifesto do Windows (PerMonitorV2, Windows 10/11), AppUserModelID no processo e no atalho, assinatura Authenticode no `publish`, atualização automática | P1 (manifesto, AUMID) · P2 (assinatura, atualização) | `iron-build`, `iron-tools` | 9 | manifesto pelo `build.rs` do app |
| IR-24 | `WebView`: conceder microfone/câmera/tela (`PermissionRequested`), script antes da carga, pasta de dados | P3 (só se o ADR 0004 cair na reserva) | `iron-platform-winit` (`native.rs`), `iron-webview` | 6 | — |
| IR-25 | Superfície de vídeo leve para quadros de fora (WebRTC): sem controles de player, espelho, `cover`, cantos arredondados, troca de quadro sem cópia extra | **P0** para a etapa 6 | `iron-media` | 6 (chamadas) | `VideoPlayer::sink` |
| IR-26 | Acessibilidade conferida com o Narrador (nomes, papéis, foco) nos controles que o Conversa usa | P1 | `iron-platform-winit` (`access.rs`) | todas | — |
| IR-27 | Arrastar um anexo do app para o Explorer | P3 | `iron-platform-winit` | — | "Salvar como…" |
| IR-28 | `ui_snapshot` no `McpServer` (a janela em PNG), para um agente ver o app sem a IDE | P1 | `iron-remote` (`mcp/mod.rs`) | todas (testes) | `IRON_SNAPSHOT` com o build `dev` |
| IR-29 | `MapView`: linha de trajeto (polyline com a rota), imagens de satélite com as ruas por cima, ajustar à área do trajeto | P2 | `iron-controls-charts` (`map.rs`) | 8 (MSG-25, ENV-30) | só os marcadores + "Abrir no Google Maps" |
| IR-30 | Campo de mensagem com **peças**: blocos não-texto (anexo, figurinha, código, localização) e menção no meio do texto, apagados como um caractere, arrastáveis, com desfazer | P2 | `iron-controls-base` (`RichEditor`/`memo.rs`) | 4 (ENV-21), 7 (ENV-28) | `Memo` + faixa de anexos acima do campo (como o Kotlin antes do FC-416) |
| IR-31 🆕 | Componentes base no jeito do app: `MessageDialog`/`confirm` (Esc, foco na variante perigo, texto do "Cancelar", sem ícone), `Snackbar` com as cores do tema, `Avatar` (inicial pelo grafema, cor própria, volta para a inicial quando a imagem falha), `menu_items` e `helper` traduzíveis | P3 | `iron-controls-base` (`system.rs`, `feedback.rs`, `widgets.rs`), `iron-core` (`i18n.rs`) | — (contornos prontos na 1.6) | `frmConfirmacao`, `Banner` e `AvatarConversa` do app (`app/rust/src/componentes/`) |
| IR-32 🆕 | `NavigationRail` com contador por item (com o nome acessível) e um cabeçalho em cima (o avatar da pessoa); estilo com a borda de um lado só | P3 | `iron-controls-base` (`platform.rs`), `iron-core` (`theme.rs`) | — (contorno pronto na 2.1) | a barra montada no form: `Button`s no estilo `secao`, `Badge` e `Avatar` (`forms/principal.json`, `themes/conversa-claro.json`) |

| IR-33 🆕 | `Button.link` do tema base com a borda do botão (o link aparece numa caixa) | P3 | `iron-core` (`theme.rs`) | — (contorno pronto na 2.2) | o estilo `text` (sem borda) no "Trocar" do login (`forms/login/login.json`) |
| IR-34 🆕 | `EmptyState` com o título numa linha só (não quebra): a mensagem longa sai cortada num painel estreito | P3 | `iron-controls-base` (`feedback.rs`) | — (contorno pronto na 2.6) | título curto e a mensagem no `text`, que quebra (`TextosDoEstado::erro`, `app/rust/src/componentes/estado.rs`) |
| IR-35 🆕 | O `Form` não avisa nem diz quando a janela está minimizada ou encoberta (o `document.visibilityState` do web): só há o foco (`on_activate`/`on_deactivate`) | P3 | `iron-platform-winit` (`lib.rs`), `iron-controls-base` (`basic.rs`, os eventos do `Form`) | — (contorno pronto na 2.7) | a recarga periódica da lista segue com a janela minimizada; só a bandeja (2.19) a para (`Nucleo::definir_janela_visivel`) |
| IR-36 🆕 | A tecla Menu (a "tecla de aplicativo") não chega ao app: o `winit` a entrega como `NamedKey::ContextMenu`, e o Iron a traduz para `Key::Unknown` | P3 | `iron-platform-winit` (`input.rs`, a tradução das teclas), `iron-core` (`Key`) | — (contorno pronto na 2.12) | o Shift+F10 na linha com o foco abre o menu (`teclado_na_linha`, `app/rust/src/telas/conversas/ligacao.rs`) |
| IR-37 🆕 | O `PopupMenu` não fecha quando a janela muda de tamanho, e, fechado (Esc, item ou clique fora), não devolve o foco a quem o abriu: o foco fica em nenhum | P3 | `iron-controls-base` (`menus.rs`, o `MenuOverlay`) | — | sem contorno: depois do menu, o Tab recomeça do começo da janela |
| IR-38 🆕 | A `VirtualList` não avisa a rolagem (o `on_scroll` que o `ScrollBox` tem): depois de rolar, quem precisa do que ficou à mostra só tem o `on_bind` (linha nova) e o `on_wheel` (a roda) | P3 | `aylis-controls-base` (`recycler.rs`) | — (contorno pronto na 3.10) | o chat vê o que está à mostra no `on_bind`, no `on_wheel` e no `on_resize` da lista e quando o chat volta a aparecer (registro `2026-11-13-32`) |
| IR-39 🆕 | A `VirtualList` não anima a rolagem: o `scroll_to_item` salta (o web rola animado no "Ir para o final" e no "Há novas mensagens") | P3 | `aylis-controls-base` (`recycler.rs`) | — (contorno pronto na 3.15) | o salto, sem animação (registro `2026-11-13-37`) |
| IR-40 🆕 | O `auto_size` do `Button` não mede a largura encaixado em cima ou embaixo com `self_align` (a faixa fica com a largura declarada): o botão no meio da faixa não acompanha o texto | P3 | `aylis-core` (`layout.rs`, o `auto_size` dos filhos e o `band_width`) | — (contorno pronto na 3.15) | a largura do "Há novas mensagens" no form (196), com o teste conferindo que o texto e a seta cabem (registro `2026-11-13-37`) |
| IR-41 🆕 | O `Markdown` troca o cursor sozinho ao passar o mouse: fora do *link* e do texto selecionável, volta à seta, e o `cursor` do controle (ou o do pai) não vale | P3 | `aylis-markdown` (`lib.rs`, o `pointer_move`) | — (só visual) | nenhum: sobre o texto revelado da oculta, a seta no lugar da mão (registro `2026-11-13-38`) |
| IR-42 🆕 | O `Panel` (e o `Layout`) não encolhe à largura dos filhos: o `auto_size` de um contêiner só dá a altura | P3 | `aylis-core` (`layout.rs`, o `auto_width`), `aylis-controls-base` (`basic.rs`, o `Rectangle`/`Panel`) | — (contorno pronto na 3.17) | a largura do chip de quem digita sai do código: o padding, os pontinhos e o `preferred_size` do texto (`ajustar_o_chip`, registro `2026-11-13-39`) |
| IR-43 🆕 | A sombra do tema (`shadows`) só aceita a cor em hex: nem um nome da paleta nem `nome/NN` | P3 | `aylis-json` (`theme.rs`, o `shadow`) | — (só visual) | nenhum: a linha de quem digita fica sem o brilho do web (o `box-shadow` azul ou vermelho), para não pôr cor solta no tema (registro `2026-11-13-39`) |
| IR-44 🆕 | A cópia (`clone_component`) de um controle que nunca passou pelo layout (um ancestral escondido) leva o tamanho padrão do layout (100) no lado que o encaixe estica, no lugar do declarado no form | P3 | `aylis-core` (`ui.rs`, o `clone_node` copia pelo `get_prop`, que dá o tamanho do layout; o `get_declared_prop` dá o declarado) | — (contorno pronto na 3.18) | o lugar do avatar da resposta da postagem solto (`align: none`, 24×24 em left 0, top 6) no lugar do encaixe em cima (registro `2026-11-13-40`) |
| IR-45 🆕 | O emoji com o seletor de variação 16 (U+FE0F) sai na forma de texto (preto) no Direct2D: a troca de fonte do DirectWrite não olha o FE0F, e o ❤️ (U+2764 + FE0F) vem da fonte de símbolos | P3 | `aylis-d2d` (a troca de fonte do `IDWriteTextLayout`, a do sistema) | — (contorno pronto na 3.20) | o texto da bolha só de emojis na família "Segoe UI Emoji" (os `lblEmoji*` do `chat.json`); no texto das outras bolhas, o ❤️ ainda sai preto (registro `2026-11-13-42`) |
| IR-46 🆕 | Um evento do mesmo form disparado dentro do handler de um evento-pergunta (o `on_exit` que o `set_focus`, ou esconder o campo com o foco, dispara dentro do `on_key_down`) espera o handler e toma o lugar da pergunta: a resposta dele (`handled`) se perde, e a tecla segue (o Esc chega ao `cancel_button`) | P2 | `aylis-core` (`instances.rs`, o `with_form` ocupado chama o `defer_question` sem conferir se a pergunta é a do evento) | — (contorno pronto na 3.21) | o `on_key_down` do campo da pasta nova responde e deixa o resto para depois do handler (`ui.poster().post`, o `terminar_a_criacao`; registro `2026-11-14-01`) |
| IR-47 🆕 | O `Popover` fechado volta a aparecer no próximo layout: o `close` (e o `hide` do clique fora e do Esc) só esconde, o `follow` continua, e o `place_followers` põe nele o `visible` do alvo | P2 | `aylis-controls-base` (`popover.rs`, o `close`/`hide`), `aylis-core` (`layout.rs`, o `place_followers`) | — (contorno pronto na 3.21) | o menu fechado volta para dentro do form, escondido (`guardar_o_menu` do painel das pastas; registro `2026-11-14-01`) |
| IR-48 🆕 | A cor gravada em tempo de execução (`set_fill`, `set_color`…) recusa o hex com opacidade (`#ef4444/80`), que o tema e o JSON do form aceitam: o `set_prop` só resolve pelo tema o que é nome (`nome`, `nome/NN`), e o hex vai ao `Color::from_hex`, que não conhece o `/NN` | P3 | `aylis-core` (`ui.rs`, o `set_prop` das cores; `palette.rs`, o `is_named`) | — (contorno pronto na 3.22) | a cor da bolinha da pasta sai do código como `#RRGGBBAA` (`cor_da_marca`; registro `2026-11-14-02`) |
| IR-49 🆕 | O `DocViewer` não avisa quando a página do meio muda (a rolagem, as teclas) nem quando o zoom muda (a roda com o Ctrl): o `on_change` só vem da aba da planilha | P3 | `aylis-docview` (`viewer.rs`, o `wheel`, o `key_down` e o `zoom_by`) | — (contorno pronto na 4.18) | um `Timer` de 200 ms (`tmrPdf`) lê o `current_page` e o `zoom` e acerta a barra (`atualizar_a_barra`; registros `2026-11-15-09` e `2026-11-15-11`) |
| IR-50 🆕 | O `OpenDialog` com `multiple` junta os caminhos escolhidos com `;` (no `on_select` e no `file_name`), e o `;` vale em nome de arquivo e de pasta: quem recebe não sabe onde um caminho termina | P3 | `aylis-controls-base` (`system.rs`, o `run_file_dialog`) | — (contorno pronto na 4.3) | o app junta de volta o pedaço que não é caminho absoluto (`caminhos_do_dialogo` em `telas/chat`; registro `2026-11-14-07`) |
| IR-51 🆕 | O `DocViewer` pinta a pílula "X / Y" no canto de baixo e o fundo atrás das páginas com cores escritas no código (`#52565D`, o preto com alfa 150, o texto branco), fora do tema, e não há como esconder a pílula | P3 | `aylis-docview` (`viewer.rs`, o `paint_pdf`) | — (sem contorno) | a barra do app mostra a página, como o web; a pílula fica repetida, e as cores dela e do fundo não seguem a paleta (registros `2026-11-15-09` e `2026-11-15-11`) |
| IR-52 🆕 | O `DocViewer::load` do PDF lê o arquivo inteiro (`std::fs::read`) e as medidas das páginas (`pdf::page_sizes`) na thread da tela; só as planilhas e os textos vão para uma thread | P2 | `aylis-docview` (`viewer.rs`, o `load`) | — (contorno parcial na 4.18) | a cópia com o nome sai fora da tela (`spawn_blocking`) e o "Carregando PDF..." aparece antes; o PDF grande ainda prende a tela enquanto é lido (registros `2026-11-15-09` e `2026-11-15-11`) |
| IR-53 🆕 | O `on_error` do `DocViewer` leva o texto do erro com o caminho do arquivo (`"{file}: {e}"`), que traz o nome do anexo; o erro do leitor de PDF vem como texto livre, sem tipo | P3 | `aylis-docview` (`viewer.rs`, o `load` e o `error`) | — (contorno pronto na 4.18) | o app não mostra nem registra o texto do erro: a tela mostra o texto do web e o registro só diz que não abriu (`nao_abriu`; registros `2026-11-15-09` e `2026-11-15-11`) |
| IR-54 🆕 | Só as folhas `FileInput` e `FileDropZone` recebem os arquivos do sistema (o `files_hovering` e o `files_dropped`): nenhum contêiner (`Layout`, `Panel`, o form) tem evento de arquivo passando por cima ou solto, e o `on_change` da zona não leva o ponto | P3 | `aylis-core` (`component.rs`, o `PlatformHooks`; `input.rs`, o `drop_files`/`files_hover`), `aylis-controls-base` (`files.rs`) | — (contorno pronto na 4.14) | o chat aberto fica dentro de uma `FileDropZone` (`zonConversa`, `hit_test: false`), que esvazia o `files` a cada arquivo solto (registro `2026-11-15-08`) |
| IR-55 🆕 | O arrasto de arquivos do sistema não tem posição: o winit 0.30 manda o `HoveredFile`/`DroppedFile` sem o ponto (e nenhum `CursorMoved` durante o arrasto no Windows), e a plataforma usa a última posição que o mouse teve na janela; vem um evento por arquivo | P2 | `aylis-platform-winit` (`lib.rs`, o `HoveredFile`/`DroppedFile`) | — (contorno pronto na 4.14) | a camada de soltar só aparece quando a posição velha cai sobre a conversa; o arquivo solto em outro ponto da seção chega à zona pela procura de reserva do `drop_files` (registro `2026-11-15-08`) |
| IR-56 🆕 | O `AudioInput` do `aylis-media` guarda a gravação inteira na memória (`Vec<i16>`), não pausa (só começa e para) e só escreve WAV no fim, nos canais do aparelho | P2 | `aylis-media` (`capture.rs`, o `start_recording`/`stop_recording`) | — (contorno pronto na 4.9) | a gravação de voz é feita em trechos: pausar fecha o trecho (e o microfone), continuar abre outro, e o `juntar_trechos` do `conversa-midia` junta tudo num WAV mono para ouvir e para enviar (registro `2026-11-15-12`) |
| IR-57 🆕 | O `CameraView` só tira foto em PNG, na thread da tela (o `photo` pede o `Ui` e codifica ali), sem JPEG nem qualidade; não grava vídeo (nem com áudio); o erro da câmera aparece pintado no visor com o texto técnico do sistema | P2 | `aylis-media` (`camera_view.rs`, o `photo` e o `paint`) | 4.24 (o vídeo da câmera) | a foto: o quadro em PNG vira JPEG 92 fora da tela (`foto_em_jpeg` do `conversa-midia`); o erro: o visor some e o texto do app aparece no lugar; o vídeo da câmera fica ⛔ (registro `2026-11-15-13`) |
| IR-58 🆕 | O vídeo do `aylis-media` sem o que o app precisa: o erro do decodificador é texto, sem tipo (o codec que falta × o arquivo estragado); o `set_output_size` do Media Foundation só reduz com a placa de vídeo; o `VideoPlayer` só toca o som que vem do decodificador do vídeo (o Opus do WebM fica de fora); e o crate não exporta o `ImageSource`, o `GpuDevice` e o `FullFrame`, que um decodificador de fora precisa repassar | P3 | `aylis-media` (`video.rs`, o `VideoDecoder::error`/`open`; `mf.rs`, o `set_output_size`; `components.rs`, o `DecodeThread::open`; `lib.rs`, os `pub use`) | — (contornos prontos na 4.11) | o tipo do erro sai do formato (`ErroDoVideo`); o primeiro quadro é reduzido pelos pixels (`reduzir_os_pixels`); o `SomDoWebm` põe o `FonteOpus` da 4.8 por baixo do decodificador do WebM; o decodificador de fora fica sem a placa de vídeo (registro `2026-11-15-15`) |
| IR-59 🆕 | O `DocViewer` mostra do Office só o conteúdo cru: do DOCX e do ODT, o texto (parágrafos, títulos e tabelas), sem imagens, sem a formatação e sem páginas; da planilha, os valores como texto; o PPTX ele não lê | P3 | `aylis-docview` (`office.rs`, o `read_document`/`Block` e o `Sheet`; `viewer.rs`, o `load`) | — (contorno pronto na 4.25) | o "Abrir no programa do sistema" fica na barra do visualizador do Office; o `.pptx` vai direto ao programa do sistema (registro `2026-11-15-19`) |
| IR-60 🆕 | O `Memo` não deixa o app tratar o colar: o Ctrl+V cola sozinho o texto do `ClipboardService` (o `on_paste` só avisa depois), o Shift+Insert não cola, não há menu de contexto padrão nem os comandos (recortar, copiar, colar, selecionar tudo) como métodos, e o `insert_text`/`set_sel_text` não passam pelo desfazer, pela altura do `auto_size` nem pelo `on_change` | P3 | `aylis-controls-base` (`memo.rs`, o `key_down` e o `insert_text`) | — (contorno pronto na 4.15) | o `on_key_down` do campo engole o Ctrl+V e o Shift+Insert; o texto entra pelo `Ui::text_input`, o caminho do digitado; o menu do campo é um `PopupMenu` do form que manda o Ctrl+X/C/V/A ao campo (registro `2026-11-15-20`) |
| IR-61 🆕 | O contador do `Taskbar` não tem descrição própria: o Windows recebe o próprio texto do selo (`3`, `99+`) como a descrição do `SetOverlayIcon`, e o Narrador não diz "3 mensagens não lidas" | P2 | `aylis-controls-base` (`taskbar.rs`), `aylis-core` (`TaskbarSpec`), `aylis-platform-winit` (`win32.rs`, o `apply`) | — (sem contorno) | o selo diz só o número; a frase inteira fica na dica do ícone da bandeja (registro `2026-11-15-22`) |
| IR-62 🆕 | O toque no toast não diz qual toast foi: o `on_click` do `Notification` chega sem argumento (e o `on_action`, só com o identificador do botão), e um `Notification` que mostra vários toasts (o `notification_id` trocado a cada `show`) não sabe de qual veio o toque | P3 | `aylis-controls-base` (`system.rs`, o `Notification`), `aylis-platform-winit` (`notify.rs`, o repasse do toque) | — (contorno pronto na 5.3) | um form por toast: o `frmToast` (só com o `Notification`) é criado por conversa, e o `Data` do form diz a conversa (registro `2026-11-15-24`) |
| IR-64 🆕 | O menu da bandeja não avisa antes de abrir: o `open_menu` do `TrayIcon` monta as linhas do `popup_menu` sem disparar o `on_popup` dele (o menu do form dispara), e o app não põe os itens em dia na hora | P3 | `aylis-controls-base` (`tray.rs`, o `open_menu`) | 5 (DSK-07) | o `tmrNaoPerturbe` (30 s, só com o modo ligado) e o `mostrar` a cada mudança põem o item "Não perturbe" em dia (registro `2026-11-15-30`) |
| IR-66 🆕 | O menu (`PopupMenu` e `MainMenu`) fechado deixa o foco em ninguém: a camada do menu aberto (`MenuOverlay`) toma o foco e, ao fechar (pelo item, pelo Esc ou pelo clique fora), some sem devolvê-lo ao controle que o tinha; as teclas do form param até um clique | P2 | `aylis-controls-base` (`menus.rs`, o `open_overlay` e o `MenuOverlay::close`) | — (contorno pronto na 4.7) | o `on_close` do menu do visualizador devolve o foco ao palco (`pmnImagem_close`); os outros menus do app (o do campo no Esc e no clique fora, o das conversas) ainda ficam sem (registro `2026-11-15-32`) |
| IR-67 🆕 | Não dá para mudar a ordem visual dos filhos numa linha da `VirtualList`: o `auto_size` não soma os encaixados `MostTop`/`MostBottom` (o contêiner fica baixo demais), e o `VirtualList::part` acha a peça da linha pelo caminho dos índices dos filhos do modelo (o `set_child_index` numa linha faz o `part` devolver a peça errada) | P3 | `aylis-core` (`layout.rs`, o `auto_height_of`), `aylis-controls-base` (`recycler.rs`, o `row_part`) | — (contorno pronto na 4.8) | um segundo `Markdown` na bolha, antes do lugar dos áudios, para o texto que vem antes do áudio (`mdTextoAntesOutro`/`mdTextoAntesPropria`; registro `2026-11-15-33`) |

**P0 (seis):** IR-01, IR-03, IR-04, IR-07, IR-16, IR-18 — mais a IR-25 antes da etapa de chamadas.

---

## 3. Detalhe

### IR-01 · P0 · `VirtualList` para chat
- **Problema:** a lista não ancora no fim, só avisa "carregar mais" no fim, perde a fração rolada ao inserir no começo (`scroll_to(n)`), `refresh()` não refaz as somas das alturas e não desenha barra (`apoio/I2` §1, `recycler.rs:226-240, 405-407`).
- **O que o Conversa precisa** (o mesmo que o Kotlin resolveu com `LazyColumn` + `ManterNoTopo`): abrir no fim (ou numa mensagem, com deslocamento), seguir o fim quando chega mensagem e o usuário está no fim, avisar quando chega perto do **topo** para carregar as antigas, inserir no começo **sem a tela pular**, rolar até um item (citação, "ir para a mensagem", pesquisa) com destaque, refazer a altura de um item que mudou (imagem carregou, reação nova).
- **Proposta:** propriedades `anchor = top|bottom`, `load_more_at = end|start|both` (evento `on_load_more` com o lado), método `insert_items(at, count)` que mantém a âncora, `invalidate_sizes(from, count)`, `scroll_to(index, align, offset)`, barra de rolagem do tema. Com nome no registro.
- **Pronto quando:** teste no `crates/iron-controls/tests/virtual_list.rs` com 100 mil itens de altura variável: inserir 60 no topo mantém o mesmo item no mesmo pixel; `giant_screen` sem regressão.
- 🆕 **Feita na `aylis-conversa` em 2026-11-13, sem commit** (o commit espera a autorização do responsável; registro `2026-11-13-16`): `anchor` = `start`|`end` (não `top`|`bottom`: a lista também é horizontal), `load_more_at` = `end`|`start`|`both` com um evento próprio para o começo, `on_load_previous` (o `on_load_more` continua com a quantidade), os métodos `scroll_to(index, align, offset)`, `insert_items(at, count)` e `invalidate_sizes(from, count)`, e `scroll_bar` (a barra numa calha própria, que se arrasta). De passagem: a lista que começava vazia passou a criar as linhas, e a área passou a ser a real (`bounds`), não a desenhada. Teste em `crates/aylis-controls/tests/virtual_list.rs` (o "pronto quando" acima e mais 6).

### IR-02 · P1 · Medir o item pelo modelo
- **Problema:** com altura variável, o app calcula a altura antes (`set_sizer` + `measure_text_wrapped`); uma bolha tem texto, imagem, citação, reações, rodapé.
- **Proposta:** `measure_item(index, width)`: monta o modelo fora da tela, chama o `on_bind` e devolve a altura do layout (com cache por índice e largura).
- **Contorno:** cálculo no app por tipo de bolha (como o Kotlin não precisa, porque o Compose mede).
- 🆕 **Feita na `aylis-conversa` em 2026-11-13, sem commit** (o commit espera a autorização do responsável; registro `2026-11-13-18`): além do `measure_item(index, width)` (uma cópia escondida do modelo, com os `bindings` e o `on_bind`, medida e guardada por item e largura), a propriedade `measure_items`: a lista mede sozinha cada item que aparece, depois que o `on_bind` o preenche (o modelo com `auto_size`), e a medida que chega não move o primeiro item à vista (`scroll_to` e `anchor: end` usam a altura medida). O `on_bind` roda com a lista livre e a medida vem depois, por duas peças novas no núcleo: `Ui::queue_message` (uma mensagem na fila dos eventos, atrás deles) e `Component::free_method` (o `measure_item` pelo `invoke` com a lista livre). De passagem: com `bindings`, o `on_bind` às vezes chegava com a lista ocupada. Testes em `crates/aylis-controls/tests/virtual_list.rs`, `aylis-core/tests/busy.rs`, `aylis-dbcontrols/tests/virtual_list.rs` e a lista do chat com o `Markdown` em `aylis-markdown/tests/markdown.rs`.

### IR-03 · P0 · Texto rico selecionável
- **Problema:** `Label` não seleciona; `Markdown` seleciona e copia, mas rola por dentro e não tem altura automática (`apoio/I2` §2).
- **O que o Conversa precisa:** texto com quebra, negrito/itálico/riscado/código em linha, links clicáveis (`on_link`), menções destacadas e clicáveis (`@Nome` → perfil), destaque de pesquisa, seleção com o mouse e Ctrl+C, altura pelo conteúdo, e o `Markdown` completo (código com realce, tabelas) na mesma bolha.
- **Proposta:** `auto_size` e `selectable` no `Markdown` (ou um `RichText` só de leitura), trechos com estilo do tema (`mention`, `highlight`) e evento `on_span_click` (tipo + valor).
- **Pronto quando:** teste de selecionar e copiar; altura igual em Direct2D e Skia (`partial_paint`).
- 🆕 **Feita na `aylis-conversa` em 2026-11-13, sem commit** (o commit espera a autorização do responsável; registro `2026-11-13-17`), no próprio `Markdown` (sem `RichText` novo): o `auto_size` dá a altura do texto, medida como a pintura mede; `selectable` (desligada, sem seleção e sem foco; os links continuam); `spans: "mention"` faz do link `[@Ana](mention:42)` um trecho sem sublinhado, com o estilo `Markdown.mention` do tema, e o clique vai ao evento `on_span_click` com o endereço inteiro (o tipo e o valor); `Markdown.link` e `Markdown.highlight` no tema; a variante do controle por cima (`Markdown.own.mention`: a bolha da própria mensagem); o foco saindo tira a seleção. Testes em `crates/aylis-markdown/tests/markdown.rs` (o de selecionar e copiar já existia) e `tests/text_height.rs` (a altura do layout igual à da pintura e a mesma no Skia e no DirectWrite, em cinco larguras).

### IR-04 · P0 · Área de transferência completa
- **Problema:** só texto (`crates/iron-core/src/platform.rs:42-45`; arboard sem features).
- **O que o Conversa precisa** (doc 03 §7.3): colar imagem (captura de tela) e arquivos copiados no Explorer (`CF_HDROP`) no campo; colar HTML/tabela (MSG-26); copiar imagem de uma mensagem.
- **Proposta:** `ClipboardService` com `get_image`/`set_image`, `get_files`, `get_html`/`set_html` (Windows: `CF_DIB`/`CF_HDROP`/`CF_HTML`); evento `on_paste` no `Memo`/`Edit` com o tipo do conteúdo (e `suppress` para o app tratar).
- 🆕 **Contorno no app (4.15, 2026-11-15, registro `2026-11-15-20`):** a leitura fica no `conversa-sistema` (`area_de_transferencia.rs`, o crate do Windows), atrás do *trait* `AreaDeTransferencia` (o falso dos testes é a `AreaFalsa` do `conversa-testes`): `OpenClipboard` sem janela dona (até 5 tentativas de 10 ms, se outro programa a segura), o `CF_HDROP` pelo `DragQueryFileW`, o `CF_UNICODETEXT` e o `CF_DIBV5`/`CF_DIB` pelo `GlobalLock`, com o DIB virando RGBA de cima para baixo (`imagem_do_dib`: 1 a 32 bits, as máscaras, o alfa da V5; o comprimido e o maior que 64 megapixels não saem). A ordem é a do web (os arquivos, o texto, e a imagem só sem texto: o Excel e o Word põem uma figura junto). O campo engole o Ctrl+V e o Shift+Insert no `on_key_down` (a IR-60) e lê fora da tela; a imagem vira `print-<ms>.png` no cache (`CacheDeAnexos::guardar_colada`). Fica sem: colar HTML (a tabela, MSG-26, é da 7.x), gravar imagem na área ("Copiar imagem", 7.10) e o colar fora do campo. **Pronto quando** o Aylis tiver o proposto acima: o app troca o `conversa-sistema` pelo `ClipboardService` e pelo `on_paste`.
- 🆕 **A escrita da imagem (4.7, 2026-11-15, registro `2026-11-15-32`):** o "Copiar imagem (Ctrl+C)" do visualizador escreve pelo mesmo *trait* (`AreaDeTransferencia::copiar_imagem`; a `AreaFalsa` guarda a cópia nos testes). O `conversa-sistema` (`copiar_imagem.rs`) abre a área com uma janela só de mensagens como dona (sem dona, o `SetClipboardData` falha depois do `EmptyClipboard`) e põe quatro formatos: o "PNG" registrado (o do web, com a transparência), o `CF_DIBV5` de 32 bits com o alfa, o `CF_DIB` de 24 bits sobre o branco e o "HTML Format" com o arquivo original num `data:` (o GIF inteiro, como o `text/html` do web). Os bytes são montados por funções puras, com teste (o `CF_DIBV5` e o `CF_DIB` voltam pelo `imagem_do_dib` do colar). Fica sem: o WebP (o `image` daqui não o lê) e o "Copiar" da bolha de imagem (7.10). **Pronto quando** o `ClipboardService` tiver o `set_image` (e o `set_html`): o app troca o `copiar_imagem.rs` por ele.

### IR-05 · P2 · IME
- Só `Ime::Commit` (`crates/iron-platform-winit/src/lib.rs:1452`). Preedit no campo e `set_ime_cursor_area`. Pouco usado em pt-BR; necessário para nomes em japonês/chinês.

### IR-06 · P1 · `Memo` de chat
- Altura automática (`auto_size`, `max_height`), `submit_on_enter` (evento `on_submit`; Shift+Enter e Ctrl+Enter quebram), sugestões ancoradas no cursor para `@` (a API `show_suggestions` do editor de código, generalizada), destaque das menções no campo (`set_highlights`).
- 🆕 **Feita na `aylis-conversa` em 2026-11-13, sem commit** (o commit espera a autorização do responsável; registro `2026-11-13-19`), num submódulo do `Memo` (`memo_chat.rs`): `auto_size` com a altura de todas as linhas até a `max_height` (o form refaz o layout só quando o número de linhas muda); `submit_on_enter` com o evento `on_submit` (o **Ctrl+Enter envia**, como no web, `editor/pecas.ts`; o Shift+Enter quebra; o Enter não chega ao `default_button`); `suggest_triggers` (o `@` no começo de uma palavra) com os eventos `on_suggest` (o trecho com o gatilho) e `on_suggestion_pick`, a resposta pelo `show_suggestions(itens, tipo)` ou pelo `Memo::suggest` no Rust, e a lista por cima do form ancorada no gatilho (em cima do campo quando não cabe embaixo); e `highlight_words` no lugar do `set_highlights` (as palavras acompanham o texto; estilo `Memo.highlight` do tema). Testes em `crates/aylis-controls/tests/memo_chat.rs`.

### IR-07 · P0 · WebM e Opus
- **Problema:** o symphonia do Iron não tem Opus nem o demuxer MKV/WebM; o `VideoPlayer` cai no Media Foundation, que depende das extensões instaladas (`apoio/I3` §1).
- **Por que é P0:** o web grava a voz como `audio/webm` (Opus) (`conversa-web/src/composables/useAudioRecording.ts:13`) e o vídeo da câmera como `video/webm;codecs=vp9,opus` (`CameraModal.vue:235-239`): sem isso o desktop não toca a maior parte dos áudios do sistema.
- **Proposta:** decodificador Opus (libopus, BSD-3, por um crate de *binding*, ou um decodificador em Rust) + demuxer WebM/Matroska (feature `mkv` do symphonia) atrás de um componente provedor (diretriz do Iron); vídeo WebM/VP9 pelo Media Foundation quando houver o codec, com aviso claro quando não houver.
- **Pronto quando:** `audio-<ts>.webm` gravado no web e `.ogg`/`.opus` tocam no `MediaPlayer` com posição e duração certas (a gravação WebM do navegador não traz a duração: doc 03 ANX-10).
- **Caminho escolhido (P4, 2026-11-09; registro `2026-11-09-12`; `ferramentas/prototipo-audio/`):**
  - **Demuxer:** features `mkv` e `ogg` do symphonia 0.5, que já é a versão do Iron.
  - **Decodificador:** **`unsafe-libopus` 0.2**, a libopus 1.3.1 traduzida para Rust pelo c2rust (BSD-3).
    - Não precisa de C nem de CMake, o que serve ao wasm e ao Android do Iron. Nesta máquina não há CMake, e o `opusic-sys`/`symphonia-adapter-libopus` precisaria dele.
    - Não exporta símbolos C (`#[no_mangle]`): não briga com a libopus que vem dentro do binário da libwebrtc no mesmo executável.
  - **Duração:** contada pela soma das amostras de cada pacote (`opus_packet_get_nb_samples`, sem decodificar), porque o WebM do `MediaRecorder` não traz a duração.
  - **Busca:** reabre a leitura e pula pacotes inteiros até 80 ms antes do alvo (o *pre-roll* da RFC 7845), porque o demuxer `mkv` só busca para a frente sem o índice (*Cues*). Erro medido de 0,00 ms, para a frente e para trás.
  - **Atenção:** com uma duração declarada no WebM, o `n_frames` do `mkv` do symphonia vem em unidades da base de tempo do contêiner (ms), não em amostras. A conta do `SymphoniaSource` (`n_frames / sample_rate`) daria errado.
  - **Hoje:** com o `mkv` ligado, o `SymphoniaSource` do Iron abre o contêiner, mas falha com "codec de áudio não suportado".
- **Contorno sem mexer no Iron (provado no P4):** o app entrega a própria `AudioSource` (WebM/Ogg + Opus) ao `AudioPlayer::open` do `iron-media`. É o mesmo motor de saída do `MediaPlayer`, com posição, busca e `on_end`; só não passa pelo componente `MediaPlayer`, que abre o arquivo pelo `SymphoniaSource`.
- 🆕 **Contorno em uso desde 2026-11-15 (TODO 4.8, registro `2026-11-15-03`):** a `FonteOpus` do P4 está no `crates/conversa-midia/src/fonte_opus.rs`, atrás do `PlayerAudio` do app (o `abrir_fonte` escolhe entre ela e o `SymphoniaSource` pela extensão, e tenta o outro se o primeiro falhar). Com a IR-07 no Aylis, o `abrir_fonte` passa a ser só o `SymphoniaSource`.

### IR-08 · P1 · Gravar comprimido
- `Microphone` grava só WAV PCM em memória (`capture.rs:118-131`). Proposta: gravar AAC/M4A pelo Media Foundation (o Android grava M4A) ou Opus/WebM, em arquivo, com o nível para a onda; vídeo com áudio para a câmera (ANX-20).

### IR-09 · P2 · Velocidade no `MediaPlayer`
- O web tem velocidade do áudio: 1×, 1,5×, 2× e 3× (`f351190`; doc 06 FC-422). Proposta: `rate` com *time-stretch* (tom preservado).

### IR-10 · P3 · Mermaid
- O web e o Kotlin desenham Mermaid nos blocos de código. Fase tardia.

### IR-11 · P1 · GIF/WebP animado
- Direct2D decodifica só o primeiro quadro pelo WIC (`iron-d2d/src/lib.rs:2005-2010`). Proposta: animação de quadros no `ImageView` (o relógio só roda enquanto visível: "parado não gasta").

### IR-12 · P1 · Visualizador de imagens
- Componente `ImageViewer`: zoom (roda, pinça, duplo clique), arrastar, ajustar à janela, setas para a galeria, girar, fundo escuro, Esc fecha; eventos para "Baixar", "Encaminhar", "Ir para a mensagem".

### IR-13 · P2 · Emoji
- Conferir a lista e os grupos do web ("todos os emojis", `d202c06`) e garantir cor no modo de texto `core` (`textcore.rs:294-302`).
- **Tom de pele não é pedido ao Iron:** o web não tem tons de pele nem bandeiras, e o FC-418 segue o web para a reação não se dividir (👍 e 👍🏽 virariam chips diferentes). O `EmojiPicker` já tira as variações (`resources/emoji/emoji.tsv`), o que serve como está.

### IR-14 · P1 · Figurinhas no `Lottie`
- O web usa só o pacote Noto (`d202c06`). Conferir cada figurinha do pacote do web no `Lottie` do Iron (sem texto, imagens, efeitos nem expressões); evento `on_end`; carregar de arquivo do cache.

### IR-15 · P2 · Tema do sistema
- Ler o claro/escuro do Windows (`AppsUseLightTheme`) e avisar na troca.

### IR-16 · P0 · Instância única
- **Problema:** nada no Iron. Duas instâncias = dois WebSockets do mesmo usuário (eventos em dobro, presença errada).
- **Proposta:** `Application::single_instance(id)` → se já há uma, manda os argumentos e sai; a primeira recebe `on_second_instance(args)` e traz a janela. Windows: *mutex* nomeado por sessão + janela de mensagem/`WM_COPYDATA` (ou *named pipe*); Linux/macOS: *socket* local.

### IR-17 · P2 · Protocolo `conversa://`
- Registrar `HKCU\Software\Classes\conversa` (app e instalador) e entregar no `AppLink.on_link` (que já recebe argumentos com `://`).
- 🆕 **Contorno no app (5.8, 2026-11-15, registro `2026-11-15-29`):** o `conversa-sistema` (`protocolo.rs`) grava, pelas `ChavesDoUsuario` da 5.7 (nos testes, um falso), a chave `HKCU\Software\Classes\conversa` (o "(Padrão)" `URL:Conversa`, o `URL Protocol` vazio, o `DefaultIcon` e o `shell\open\command` com `"<exe>" "%1"`), no começo do app (`main.rs`, num `spawn_blocking`), só quando ela falta ou aponta para um executável que não existe mais: a de outro executável que existe (o instalador, Etapa 9) fica. O link chega como argumento, à primeira instância ou pela instância única da 1.17 (o `WM_COPYDATA` da IR-16), e não pelo `AppLink`: o `ler_link` aceita só `conversa://conversa/<id>` com o `?mensagem=<id>` opcional (ids numéricos). **Pronto quando** o Aylis registrar o protocolo e entregar o link com a instância única: o app troca a chave e o repasse por ele, com os mesmos testes do `ler_link`.

### IR-18 · P0 · Eventos do sistema
- **Por que é P0:** a presença (WS 63: ativo/ausente, `conversa_id: null` ao sair) e a regra de desktop × celular (D14 do plano: fechar o WebSocket ao bloquear/suspender/ocioso enquanto o servidor não tiver S2/S18) dependem disso; a reconexão precisa saber quando a máquina voltou e quando a rede voltou.
- **Proposta:** serviço `SystemEvents` (componente não visual) com `on_suspend`, `on_resume`, `on_session_lock`, `on_session_unlock`, `idle_seconds()`, `on_network_changed`, `quiet_hours()`/"não perturbe" (`SHQueryUserNotificationState`). Windows: `WM_POWERBROADCAST`, `WTSRegisterSessionNotification`, `GetLastInputInfo`, `NotifyAddrChange`/`INetworkListManager`.

### IR-19 · P1 · Toast completo
- Resposta digitada (`<input>` do toast) com o texto no `on_action`; ativação com o app fechado (ativador COM com o AUMID); cenário `incomingCall` (botões grandes, som em loop) — a chamada recebida pode continuar numa janela própria no topo.
- 🆕 **O toast em silêncio (5.2, 2026-11-15, registro `2026-11-15-21`):** o som de mensagem é do app (o `conversa-midia`, uma vez por lote, com o mudo e a saída escolhida), e o web mostra o toast com `silent: true` (`utils/sound.ts`). No Aylis, o `SystemNotification` não tem como pedir o silêncio no Windows: o `priority: low` diz "Silenciosa, só na lista" (`aylis-core` `platform.rs`), mas o `notify.rs` monta o XML sem o `<audio silent="true"/>` e sem olhar a prioridade, e o Windows toca o som dele junto com o do app. **Proposta:** o `NotificationPriority::Low` (ou um `silent: bool` no `SystemNotification` e no `Notification`) põe o `<audio silent="true"/>` no XML do toast. **Sem contorno no app** (o som do Windows é por app nas Configurações do sistema, e o app não mexe nelas): até lá, quem tiver o som de notificação do Windows ligado ouve os dois. O toast é da 5.3, que achou um contorno (🆕 abaixo).
- 🆕 **Contorno no app (5.3, 2026-11-15, registro `2026-11-15-24`):** o serviço de notificações do Aylis é trocável (o *trait* `NotificationService`, em `ui.services_mut().notifications`) e o Aylis só põe o dele quando o app não pôs nenhum. O app põe o dele antes do `app.run()` (`app/rust/src/telas/toasts/servico.rs`, o `ToastsEmSilencio`): o `SystemNotification` do Aylis vira o pedido do `conversa-sistema` (`toast.rs`), que monta o mesmo XML do `notify.rs` (o `launch`, a imagem com o `hint-crop` redondo, as ações, o `Tag` e o `Activated` pelo WinRT, o AUMID no `HKCU` na primeira vez) e põe o `<audio silent="true"/>` na prioridade baixa. O `Notification` continua sendo quem mostra (as propriedades, o `show`, o `cancel`, o `on_click` e o `on_action`), e o toque volta ao componente pelo `Poster`, como no Aylis. A imagem do cache de anexos (sem extensão) vai por uma cópia temporária com a extensão do tipo (PNG, JPEG ou GIF; o WebP fica de fora). Fica sem: a resposta digitada e a ativação com o app fechado (o resto desta IR). **Pronto quando** o Aylis puser o `<audio silent="true"/>` na prioridade baixa (ou um `silent`): o app tira o `usar_os_toasts_do_sistema` do `main` e o `toast.rs`, e os testes dos toasts passam a olhar o `SystemNotification` (o falso fica no lugar do serviço do Aylis).
- 🆕 **As ações sem texto (5.4, 2026-11-15, registro `2026-11-15-25`):** o toast de mensagem sai com "Marcar como lida" e "Responder" (o `actions` do `Notification`, o toque no `on_action`); o "Responder" abre a conversa com o campo focado. O `ToastsDeMensagem::responder` do núcleo (pela fila de envio, com a conversa lida depois) já está pronto: **pronto quando** o `on_action` trouxer o texto digitado no toast (o `<input>` do XML), o app o chama com ele.

### IR-20 · P1 · Piscar
- `WindowCommand::Flash { count, until_focus }` + método no registro.
- 🆕 **Contorno no app (5.6, 2026-11-15, registro `2026-11-15-22`):** o `conversa-sistema` (`piscar.rs`) chama o `FlashWindowEx` pelo `hwnd` do form (o `aylis::platform::win::hwnd`), atrás do *trait* `PiscarJanela` (o falso dos testes é o `PiscarFalso` do `conversa-testes`): a mensagem nova com a janela sem o foco pisca o botão três vezes e o deixa aceso até o foco (`FLASHW_TRAY | FLASHW_TIMERNOFG`); a chamada recebida (Etapa 6, pelo `piscar_pela_chamada` do app) pisca a barra de título e o botão sem parar (`FLASHW_ALL | FLASHW_TIMER`) até o `FLASHW_STOP`. **Pronto quando** o Aylis tiver o `WindowCommand::Flash`: o app troca o `conversa-sistema` pelo comando, e o teste `barra_de_tarefas` confere os mesmos pedidos.

### IR-21 · P1 · Iniciar com o sistema
- `Application::autostart()`/`set_autostart(bool, args)` (Windows: `HKCU\…\Run`; Linux: `~/.config/autostart`; macOS: *login item*).
- 🆕 **Contorno no app (5.7, 2026-11-15, registro `2026-11-15-28`):** o `conversa-sistema` (`iniciar_com_o_windows.rs`) grava e apaga o valor `Conversa` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`"<exe>" --minimizado`, o caminho entre aspas) pelas `ChavesDoUsuario` (`chaves_do_usuario.rs`: `RegGetValueW`, `RegSetKeyValueW`, `RegDeleteKeyValueW`; nos testes, um falso), e diz se está ligado e se com este executável. O `--minimizado` abre o app com a janela escondida pelo `Ui::set_start_hidden` do Aylis (que já existe). Quem liga e desliga é a tela das Configurações (FC-804, Etapa 8). **Pronto quando** o Aylis tiver o `set_autostart`: o app troca o `conversa-sistema` por ele, com os mesmos testes.

### IR-22 · P2 · Comandos de janela no registro
- `invoke(form, "hide" | "show" | "set_topmost" | "flash")`, como pede a diretriz "a tela é o frontend".

### IR-23 · Distribuição
- **P1:** manifesto (PerMonitorV2, `supportedOS` Windows 10/11, `asInvoker`), `SetCurrentProcessExplicitAppUserModelID` e o mesmo AUMID no atalho do instalador (o toast mostra o nome certo e agrupa).
- **P2:** assinatura Authenticode no `publish` (certificado do responsável); atualização automática (verificar a versão publicada — o servidor não expõe: S49 do doc 08 —, baixar, validar a assinatura, reiniciar).

### IR-24 · P3 · `WebView` para chamada (só na reserva do ADR 0004)
- `PermissionRequested` (conceder microfone/câmera/tela à própria origem), script antes da carga (token), pasta de dados do WebView2 (`WebContext`).

### IR-25 · P0 (etapa 6) · Superfície de vídeo
- `VideoPlayer::sink` → `FrameSink::push_frame` já aceita quadros de qualquer thread (`apoio/I3` §1). Falta um controle leve para a chamada: sem barra de player, `mirror`, `fit = cover|contain`, `radius`, quadro I420 convertido sem cópia extra, nome e indicador de fala por cima (controles do Iron por cima do vídeo — o que o `WebView` não permite).

### IR-26 · P1 · Acessibilidade conferida
- Login → conversa → mensagem → atender chamada com o Narrador e só o teclado (critério 8 do plano, "Acessibilidade"). O Iron nunca conferiu com leitor de tela (`docs/testes-em-dispositivos.md:118-135`).

### IR-27 · P3 · Arrastar para fora
- Arrastar um anexo do chat para o Explorer (`DoDragDrop` com `CF_HDROP`).

### IR-28 · P1 · `ui_snapshot` no `McpServer`
- Hoje o `McpServer` não captura a tela (`apoio/I1` §6). Uma ferramenta `ui_snapshot(form)` com `ui.render_png` deixa um agente **ver** o app sem a IDE — o que faltava para testar a interface sozinho.

### IR-29 · P2 · Trajeto no `MapView`
- O `MapView` desenha só marcadores (`crates/iron-controls-charts/src/map.rs`, conferido na matriz do doc 05). O web desenha o trajeto de carro (a linha do OSRM guardada no conteúdo tipo 9), tem Satélite/Mapa (Esri World Imagery com as ruas por cima) e amplia num visualizador (doc 03, MSG-25/ENV-30).
- Proposta: camada de linha (`polyline` em lat/lng, cor e espessura do tema), camada de imagens trocável (OSM/satélite), `fit_bounds`. Serviços públicos (OSM, OSRM, Nominatim, Esri): S36 do doc 08.

### IR-30 · P2 · Campo de mensagem com peças
- O web usa o Tiptap: imagem, vídeo, áudio, arquivo, figurinha, código e localização são blocos no meio do texto, a menção é uma peça, e o editor cuida de apagar como um caractere, selecionar, desfazer e arrastar (doc 03, ENV-21/ENV-28). O `RichEditor` do Iron não tem peças nem menção (doc 04 §3.4).
- Proposta: "peças" (*inline objects*) no `RichEditor` com um modelo de documento (texto + peças com id e tipo), desenho da peça pelo app (componente filho), eventos `on_piece_click`/`on_piece_removed`, e a lista de sugestões ancorada no cursor (a mesma da IR-06).
- Contorno até lá (o Kotlin fez o mesmo antes de decidir o FC-416): `Memo` + faixa de anexos acima do campo; código e localização enviados sozinhos.

### IR-31 · P3 · Componentes base no jeito do app 🆕 (TODO 1.6, 2026-11-09)
Achado ao fazer os componentes base (registro `2026-11-09-18`). Nada bloqueia: o app tem os contornos, e a IR só serve para eles virarem do Iron.
- **`MessageDialog`/`confirm`** (`iron-controls-base`, `system.rs`): não fecha com o Esc (só pelo X); na variante perigo o foco fica no botão vermelho, e um Enter sem pensar confirma; o texto do "Cancelar" é fixo (o web troca: "Voltar", "Cancelar envio"); põe um ícone que o web e o Kotlin não têm. Contorno: o `frmConfirmacao` e o `componentes::dialogos` do app.
- **`Snackbar`** (`feedback.rs`): as cores são dele, fora da paleta. Contorno: o `Banner` com a variante `danger` e o `danger_soft` da paleta (`componentes::faixa`).
- **`Avatar`** (`widgets.rs`): as iniciais são dois caracteres (o web e o Kotlin usam um grafema, e um emoji inteiro), a cor vem do nome (o Conversa usa a do tema) e a imagem que não se lê fica em branco (deve voltar para a inicial). Contorno: a classe `AvatarConversa` do app.
- **`menu_items` da `TrayIcon`** fora do `TRANSLATABLE` (`iron-core`, `i18n.rs`): o menu da bandeja não segue o idioma. Contorno: hoje só há pt-BR; o teste `textos_e_cores` já põe os itens no catálogo.
  - 🆕 2026-11-10 (TODO 2.5, registro `2026-11-10-14`): o mesmo com o **`helper` do `Edit`** (a ajuda embaixo do campo, como o "Pelo menos 4 caracteres." do cadastro). O teste `textos_e_cores` também a põe no catálogo.
- **Pronto quando:** cada componente com teste no Iron; o app troca o contorno pelo componente sem mudar o que o teste `componentes` confere.

### IR-32 · P3 · Trilho de navegação com contador e cabeçalho 🆕 (TODO 2.1, 2026-11-10)
Achado ao fazer a janela principal (registro `2026-11-10-09`). Nada bloqueia: o app tem o contorno.
- O `NavigationRail` (`iron-controls-base`, `platform.rs`) só tem `items`, `icons`, `item_index` e o `fab_icon`, com `on_change` e `on_fab`. Falta o **contador por item** (as atividades pendentes, ATV-02, com o "99+" do web): o `Badge` do Iron se prende a um controle (`target`), e os itens do trilho são só desenho. Falta também um **cabeçalho** no lugar do FAB: o web põe em cima o avatar da pessoa, com a bolinha da presença (PRE-02), que abre as Configurações.
- Contorno, todo no form (`forms/principal.json`): um `Button` por seção (ícone em cima, `checkable`) no estilo `secao` do tema do projeto (`themes/conversa-claro.json`: o fundo do menu, o da superfície e a cor principal quando marcado), o `Badge` `live` preso ao botão das Atividades e o `Avatar` sobre o botão das Configurações. O contador fica fora do nome do botão (o leitor de tela lê o `Badge` à parte).
- Também falta no estilo do tema a **borda de um lado só**: o web marca a seção escolhida com um traço de 1 px à esquerda (`w-px bg-primary-500`), e o `StyleProps` só tem a borda em volta. Sem ele, a escolhida fica só com o fundo e a cor.
- **Pronto quando:** o trilho do Iron tem o contador por item (texto, "99+") no nome acessível e um cabeçalho (um controle filho), ou o estilo aceita a borda de um lado; o app troca o contorno sem mudar o que o teste `navegacao` confere.

### IR-33 · P3 · O `Button.link` com a borda do botão 🆕 (TODO 2.2, 2026-11-10)
Achado na captura do login (registro `2026-11-10-11`). Nada bloqueia: o app tem o contorno.
- O estilo `Button.link` do tema base (`iron-core`, `theme.rs`) troca o fundo e a cor do texto, mas não tira a borda do botão. No tema do Windows 11 claro, o link sai numa caixa de 1 px; o `Button.text`, logo abaixo no mesmo arquivo, zera a borda.
- Contorno: o "Trocar" do login usa o estilo `text` (`forms/login/login.json`).
- **Pronto quando:** o `Button.link` não tem borda em nenhum tema; o app volta ao `link`, e a captura do login sai igual.

### IR-34 · P3 · O título do `EmptyState` numa linha só 🆕 (TODO 2.6, 2026-11-10)
Achado na captura do erro da lista de conversas (registro `2026-11-10-15`). Nada bloqueia: o app tem o contorno.
- O `EmptyState` (`iron-controls-base`, `feedback.rs`, `paint`) desenha o título numa caixa de 26 px de altura, sem quebra; só o `text` quebra (numa caixa de 40 px). No painel da lista (290 px), "O servidor encontrou um erro. Tente de novo." sai como "O servidor encontrou um...". O Kotlin põe a mensagem no título (`EstadoErro`), e lá o texto quebra.
- Contorno: o `TextosDoEstado` ganhou o `erro` (título curto); com ele, a mensagem vai para o `text` (`PainelDeEstado::erro_com_titulo`). A lista usa "Erro ao carregar"; as outras telas seguem com a mensagem no título.
- **Pronto quando:** o título do `EmptyState` quebra linha (e a altura das caixas acompanha o texto); o app volta à mensagem no título, e a captura `lista-erro` sai inteira.

### IR-35 · P3 · O `Form` não diz se a janela está minimizada 🆕 (TODO 2.7, 2026-11-10)
Achado na 2.7 (registro `2026-11-10-16`). Nada bloqueia: o app tem o contorno.
- O contorno da S43 recarrega a lista a cada ~2 min com a janela à mostra (o web olha o `document.visibilityState`). O `Form` do Iron tem o `on_activate`/`on_deactivate`, que vêm do foco (`iron-platform-winit`, `lib.rs`, `WindowEvent::Focused`), mas nenhum evento nem consulta para a janela minimizada ou encoberta. O `winit` sabe (`is_minimized`, `WindowEvent::Occluded`), e o Iron só usa isso por dentro (os diálogos com a dona minimizada).
- Contorno: o núcleo recebe a visibilidade do app (`Nucleo::definir_janela_visivel`), que começa à mostra; a bandeja (2.19) a desliga ao esconder a janela. Minimizada, a lista segue vindo de novo a cada 2 min (um `GET /conversas`, sem mexer na tela).
- **Pronto quando:** o `Form` tem os eventos de minimizar e restaurar (ou um evento de visibilidade com o estado) e a consulta `minimized`, no desktop; o app para a recarga com a janela minimizada.
- 🆕 2026-11-13: o Aylis (`3255a77`) já tem o `on_minimize` e o `on_restore` do `Form` e a consulta `Ui::is_minimized`. O app usa os eventos na presença (2.16, registro `2026-11-13-04`) e a consulta na leitura (3.10, registro `2026-11-13-32`). Falta só a janela encoberta (o `Occluded` do `winit`).

### IR-36 · P3 · A tecla Menu não chega ao app 🆕 (TODO 2.12, 2026-11-11)
Achado na 2.12 (registro `2026-11-11-06`). Nada bloqueia: o app tem o contorno.
- O doc 03 §7.4 pede o Shift+F10 e a tecla Menu para abrir o menu da conversa. O `winit` entrega a tecla Menu como `NamedKey::ContextMenu`, mas a tradução das teclas do Iron (`iron-platform-winit`, `input.rs:36-77`, a função `key`) não a conhece, e ela chega como `Key::Unknown`. O `Key` do `iron-core` não tem uma variante para ela.
- Contorno: o Shift+F10 na linha com o foco abre o menu (`teclado_na_linha`, `app/rust/src/telas/conversas/ligacao.rs`).
- **Pronto quando:** o `Key` tem a tecla Menu (por exemplo, `Key::ContextMenu`), traduzida do `winit`; melhor ainda, ela abre o `popup_menu` do componente com o foco, como o clique direito, sem código no app. O app passa a abrir o menu da linha também por ela.

### IR-37 · P3 · O menu não fecha ao mudar o tamanho e não devolve o foco 🆕 (TODO 2.12, 2026-11-11)
Achado na 2.12 (registro `2026-11-11-06`). Nada bloqueia; não há contorno.
- O `MenuOverlay` (`iron-controls-base`, `menus.rs`) fecha com o Esc, com o item escolhido, com o clique fora e com a perda de foco (`focus_exit`), mas não quando a janela muda de tamanho: o menu fica onde estava, e pode sair da janela. O web fecha o menu da bolha com a rolagem da lista (doc 03 §7.4).
- O `close` (`menus.rs:444`) libera o *overlay* e avisa o dono (`MenuClosed`), mas não devolve o foco a quem o abriu. Depois do Esc (ou do item), o foco fica em nenhum, e o Tab recomeça do começo da janela. Quem abriu o menu pelo Shift+F10 na linha perde o lugar na lista.
- Sem contorno no app: devolver o foco só nos itens (o app não sabe do Esc) resolveria metade, e a linha muda de lugar quando o item mexe na lista.
- **Pronto quando:** o menu fecha quando a janela muda de tamanho; ao fechar, o foco volta ao componente que tinha o foco antes de o menu abrir (se ainda existir). O teste `app/rust/tests/menu_da_conversa.rs` passa a conferir o foco na linha depois do Esc, sem o `tab_ate_a_linha`.

### IR-38 · P3 · A `VirtualList` não avisa a rolagem 🆕 (TODO 3.10, 2026-11-13)
Achado na 3.10 (registro `2026-11-13-32`), já no tempo do Aylis. Nada bloqueia: o app tem o contorno.
- O chat marca como vistas as mensagens que aparecem com o fim à mostra; o web reavalia a cada rolagem (o `@scroll` do contêiner). A `VirtualList` (`aylis-controls-base`, `recycler.rs`) só tem o `on_bind`, o `on_load_more` e o `on_load_previous`. O `ScrollBox` tem o `on_scroll`, mas a lista não é um `ScrollBox`.
- Contorno: o chat pede para ver o que está à mostra no `on_bind` (uma linha entrou à vista, pela roda, pela barra ou pelo teclado), no `on_wheel` da lista (a roda, que o Aylis entrega aos controles sob o ponteiro, subindo pelos pais, antes de a lista rolar), no `on_resize` dela e quando o chat volta a aparecer. Fica de fora a linha cortada que fica inteira pela barra ou pelo teclado sem linha nova entrar: ela espera o próximo pedido.
- **Pronto quando:** a `VirtualList` tem um `on_scroll` (o deslocamento novo, como o do `ScrollBox`), disparado pela roda, pela barra, pelo teclado e pelo deslize; o app troca o `on_wheel` por ele.

### IR-39 · P3 · A `VirtualList` não anima a rolagem 🆕 (TODO 3.15, 2026-11-13)
Achado na 3.15 (registro `2026-11-13-37`). Nada bloqueia: o app tem o contorno.
- O "Ir para o final" e o "Há novas mensagens" do web rolam animados até o fim (o `rolarParaFinalAnimado` do `useScrollManager.ts`, com *easing*). O `scroll_to_item` da `VirtualList` (`aylis-controls-base`, `recycler.rs`) salta direto para o lugar.
- Contorno: o salto. A lista chega ao mesmo lugar, só sem a animação.
- **Pronto quando:** o `scroll_to_item` tem a opção de rolar animado (com o tempo do tema e sem animação quando o sistema pede menos movimento), e as linhas que passam no caminho não ficam para trás; o app usa a opção nos dois botões.

### IR-40 · P3 · O `auto_size` do `Button` não vale na faixa de cima ou de baixo 🆕 (TODO 3.15, 2026-11-13)
Achado na 3.15 (registro `2026-11-13-37`). Nada bloqueia: o app tem o contorno.
- O "Há novas mensagens" fica no meio da faixa de baixo da lista (`align: bottom` com `self_align: center`), com a largura do texto e da seta, como no web (`px-4`). O layout (`aylis-core`, `layout.rs`) só mede a largura do `auto_size` de quem encaixa à esquerda, à direita ou solto (`none`). Na faixa de cima ou de baixo com `self_align`, o `band_width` usa a largura declarada.
- Contorno: a largura no form (196), com folga para o texto e a seta. O teste `ultimas_no_chat.rs` confere que a largura que o botão pede (`preferred_size`) cabe na declarada, na métrica sem janela e na do desenho (a foto). Com outra língua, a largura é revista.
- **Pronto quando:** o filho com `auto_size` e `self_align` diferente de `stretch`, encaixado em cima ou embaixo, fica com a largura do conteúdo (dentro do `min_width` e do `max_width`); o app tira a largura do form.

### IR-41 · P3 · O cursor do `Markdown` fora do *link* 🆕 (TODO 3.16, 2026-11-13)
Achado na 3.16 (registro `2026-11-13-38`). Nada bloqueia: é só o cursor.
- Na oculta revelada (3.6), o texto revelado passou a receber o mouse, para o *link* abrir sem ocultar a bolha (o `CONTROLES` do `BolhaExcluida.vue` do web). A bolha tem `"cursor": "pointer"` no form, e no web a bolha inteira tem o cursor de clique.
- O `pointer_move` do `Markdown` (`aylis-markdown`, `lib.rs`) escolhe o cursor sozinho: a mão no *link*, o de texto sobre o texto selecionável e, no resto, a seta (`CursorShape::Default`), por cima do `cursor` que o form deu ao controle.
- **Pronto quando:** fora do *link* e do texto selecionável, o `Markdown` usa o `cursor` declarado nele (o padrão continua a seta); o app põe `"cursor": "pointer"` no `mdReveladaOutro` e no `mdReveladaPropria`.

### IR-42 · P3 · Contêiner na largura dos filhos 🆕 (TODO 3.17, 2026-11-13)
Achado na 3.17 (registro `2026-11-13-39`).
- O chip de quem digita, acima do campo (W `MessageInput.vue`), é um `Panel` com os pontinhos e o texto, e no web ele tem a largura do conteúdo.
- O `auto_size` do Aylis mede a largura só dos controles que se medem (o `Label`, o `Button`); num contêiner, ele só soma a altura dos filhos encaixados em cima e embaixo.
- **Contorno:** o `ajustar_o_chip` (`app/rust/src/telas/chat/ligacao.rs`) soma o padding do chip, os pontinhos com a margem e o `preferred_size` do texto, até a largura da faixa.
- **Pronto quando:** um `Panel` ou `Layout` com `auto_size`, encaixado à esquerda, à direita, solto ou com `self_align`, fica com a largura dos filhos encaixados à esquerda e à direita (mais o do meio, com a largura que ele mede) e o padding. O app tira o `ajustar_o_chip` e põe `auto_size` no `pnlChipAtividade`.

### IR-43 · P3 · Sombra do tema com a cor da paleta 🆕 (TODO 3.17, 2026-11-13)
Achado na 3.17 (registro `2026-11-13-39`). Só visual.
- No web, a linha de quem digita, na borda do campo, tem um brilho (`box-shadow` em três camadas, na cor primária ou na de perigo, de 40% a 8%).
- As cores do app vêm só da paleta (`docs/design/cores.md`), mas a sombra do tema só aceita a cor em hex (`aylis-json`, `theme.rs`, o `shadow`). Por isso a linha ficou sem o brilho, só com a cor e o pulso.
- **Pronto quando:** a `color` de uma sombra do tema aceita um nome da paleta e o `nome/NN` (como as cores dos estilos, pelo `resolve_in`), e a sombra de um controle pode ter o `spread`. O app ganha as sombras `brilho_digitando` e `brilho_gravando` no tema e as põe no meio da linha.

### IR-44 · P3 · A cópia de um controle que nunca passou pelo layout 🆕 (TODO 3.18, 2026-11-13)
Achado na 3.18 (registro `2026-11-13-40`).
- As respostas do cartão da postagem são cópias (`clone_component`) da linha modelo `lytRespostaPostagem`, desenhada no form e escondida.
- O `Ui::get_prop` de `width`/`height` devolve o tamanho que o layout deu quando o controle está visível e o encaixe dele estica aquele lado (o `Width` do Delphi, relatório L13 do Tabernáculo). Com um ancestral escondido, o controle nunca passou pelo layout, e o tamanho é o padrão (100).
- O `clone_node` (`aylis-core`, `ui.rs`) copia pelo `get_prop`: o lugar do avatar (`align: top` com `self_align: start`, 24 de largura no form) saía com 100 na cópia, e o nome e a hora ficavam longe do avatar.
- **Contorno:** o `lytAvatarResposta` solto (`align: none`, left 0, top 6, 24×24), direto na linha.
- **Pronto quando:** a cópia leva o tamanho declarado (o `clone_node` pelo `get_declared_prop`, ou o `get_prop` sem o tamanho do layout num controle que ainda não passou por ele). O app pode voltar o avatar ao encaixe em cima.

### IR-45 · P3 · O emoji com o FE0F sai preto no Direct2D 🆕 (TODO 3.20, 2026-11-13)
Achado na 3.20 (registro `2026-11-13-42`), na foto da bolha só de emojis.
- O ❤️ é o U+2764 seguido do seletor de variação 16 (U+FE0F), que pede a forma colorida. Sozinho, o U+2764 tem a forma de texto.
- O Direct2D desenha com o `D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT` (os outros emojis saem coloridos), mas a troca de fonte do DirectWrite (a do sistema) escolhe a fonte pelo caractere, sem olhar o FE0F: o coração vem da fonte de símbolos, preto. O Chrome trata o FE0F por conta própria.
- **Contorno:** o texto da bolha só de emojis na família "Segoe UI Emoji". No Linux e no macOS, sem essa fonte, vale a troca de fonte do sistema. No texto das outras bolhas (o `Markdown`), o ❤️ ainda sai preto.
- **Pronto quando:** a sequência com o FE0F vai para a fonte de emoji colorida no `aylis-d2d`, e também a sequência com ZWJ que começa num caractere de texto, como o ❤️‍🔥. Um caminho é um `IDWriteFontFallback` montado com o `IDWriteFontFallbackBuilder`, que põe essas sequências na "Segoe UI Emoji". Outro é trocar a família nesses trechos do `IDWriteTextLayout`. Feito isso, o app tira a família da bolha de emojis.

### IR-46 · P2 · Evento adiado dentro de um evento-pergunta toma o lugar dela 🆕 (TODO 3.21, 2026-11-14)
Achado na 3.21 (registro `2026-11-14-01`), no teste do painel das pastas: o Esc no nome da pasta nova fechava o painel.
- O `on_key_down` é um evento-pergunta (o `ask` empilha a pergunta, e o `handled` da resposta para a tecla). O handler do `frmPastas` escondia o campo e punha o foco no "Nova pasta": o campo perde o foco, e o `on_exit` dele (handler do mesmo form) dispara no meio do handler da tecla.
- O form está ocupado: o `with_form` guarda o `on_exit` para depois e, como há uma pergunta em andamento (`asking()`), chama o `defer_question`. A pergunta adiada é a da tecla, e não a do `on_exit`: o `ask` devolve `Deferred`, e o `handled` que o handler respondeu se perde. A resposta passa a ser a do `on_exit` (vazia) quando ele roda: a tecla segue o caminho, ninguém a trata, e o Esc vai ao `cancel_button` (o X do painel).
- **Contorno:** o `edtNovaPasta_key_down` só responde e deixa o resto para depois do handler (`ui.poster().post` com o `terminar_a_criacao`). O campo da linha (o "Renomear") não tem o problema: os handlers dele são closures (`ui.on`), que não passam pelo `with_form`.
- **Pronto quando:** o `with_form` só adia a pergunta quando o evento guardado é o da pergunta (o `question_is_for(sender, evento)` já existe; falta o nome do evento no `with_form`), e um evento comum guardado no meio de uma pergunta não toca nela. Com o teste: o `on_key_down` que muda o foco dentro do form responde `handled`, e a tecla para.

### IR-47 · P2 · O `Popover` fechado volta a aparecer 🆕 (TODO 3.21, 2026-11-14)
Achado na 3.21 (registro `2026-11-14-01`), no menu da pasta: depois do "Renomear", o menu reabria sozinho.
- O `Popover::popup` põe o menu na raiz da janela e o prende ao alvo (`ui.follow`). O `close` e o `hide` (o clique fora, o Esc) só escondem: o `follow` continua.
- No próximo layout, o `place_followers` reposiciona os presos e põe neles `set_visible(shown)`, a visibilidade do alvo (o `shown_rect`, que olha os pais e não o próprio alvo). O menu fechado aparece de novo junto do "⋯".
- Os outros que usam o `follow` (a lista do `ComboBox`, o calendário, a cor) liberam a janela ao fechar e não têm o problema.
- **Contorno:** o menu fechado volta para dentro do form, escondido (`guardar_o_menu`, no fechar e no `on_close`); fora da raiz, o `place_followers` não o vê.
- **Pronto quando:** o `close`/`hide` do `Popover` desliga o `follow` (ou o `place_followers` só mexe na posição dos que estão à mostra). Com o teste: abrir, fechar, refazer o layout, e o `is_open` continua falso. O app tira o `guardar_o_menu`.

### IR-48 · P3 · A cor em tempo de execução não aceita o `#hex/NN` 🆕 (TODO 3.22, 2026-11-14)
Achado na 3.22 (registro `2026-11-14-02`), no teste das bolinhas das pastas: a bolinha da pasta vermelha não mudava de cor, e o registro dizia "cor inválida: '#ef4444/80'".
- O `palette::resolve_in` aceita o hex com a opacidade (`#2563EB/15`), e o tema e o JSON do form passam por ele.
- O `Ui::set_prop` de uma propriedade de cor só passa pelo tema o que o `is_named` diz que é nome (não começa com `#`). O hex segue como texto e chega ao `Color::from_str`, que só conhece `#RGB`, `#RRGGBB` e `#RRGGBBAA`.
- **Contorno:** a cor da bolinha sai do código já com o alfa (`#RRGGBBAA`, o `cor_da_marca` do `telas::chat::marcas`). A da principal do tema continua com o nome (`primaria/70`), que acompanha o modo escuro.
- **Pronto quando:** o `set_prop` de cor resolve também o `#hex/NN` (pelo `resolve_color`, sem guardar nome). Com o teste: `set_fill("#ef4444/80")` dá o vermelho com o alfa 204. O app pode voltar ao `#hex/NN`.

### IR-49 · P3 · O `DocViewer` não avisa a rolagem nem o zoom 🆕 (TODO 4.18, 2026-11-15)
Achado na 4.18 (registro `2026-11-15-09`), ao pôr a página e o zoom na barra do visualizador de PDF; o número veio na junção da rodada 2 (registro `2026-11-15-11`).
- O web mostra na barra a página do meio ("X / Y") e o zoom. O `DocViewer` muda os dois sozinho: a rolagem (a roda, as setas, o PageUp/PageDown, o Home e o End) e a roda com o Ctrl (o `zoom_by`, de 10% em 10%).
- Os eventos dele são o `on_load`, o `on_error` e o `on_change`, e o `on_change` só vem do clique na aba da planilha. A página atual (`current_page`) e o `zoom` se leem, mas ninguém avisa quando mudam.
- **Contorno:** um `Timer` de 200 ms (`tmrPdf`, ligado só com o PDF aberto) lê os dois e acerta a barra (`atualizar_a_barra`, em `telas/visualizador_pdf/ligacao.rs`).
- **Pronto quando:** o `DocViewer` dispara um evento quando a página do meio muda e quando o zoom muda pela roda ou pelo teclado (o `on_change` com a página, ou um `on_page`/`on_zoom`). Com o teste: rolar até a segunda página dispara o evento com a página 1. O app tira o `tmrPdf`.

### IR-50 · P3 · O `OpenDialog` com vários arquivos junta os caminhos com `;` 🆕 (TODO 4.3, 2026-11-14)
Achado na 4.3 (registro `2026-11-14-07`), ao ler o `run_file_dialog` para o "Anexar" do campo.
- O `FileDialogService::show` devolve a lista (`Vec<String>`), mas o `run_file_dialog` a junta com `;` para o `file_name` e o `on_select` (`EventArgs::Text`). O `;` vale no nome de arquivo e de pasta (no Windows e nos outros): `C:\Notas;fiscais\março.pdf` chega partido.
- **Contorno:** o app separa no `;` e devolve ao caminho de antes o pedaço que não é absoluto (`caminhos_do_dialogo`, em `telas/chat`). O diálogo do sistema dá caminhos absolutos, e o nome não tem `:` no Windows nem `/` nos outros: um pedaço absoluto sempre começa outro caminho. A separação só olha o texto (sem ir ao disco).
- **Pronto quando:** o `OpenDialog` entrega a lista como lista (o `file_names`, lido no `on_select`, ou um `EventArgs` com a lista), sem juntar. Com o teste: escolher `a;b.txt` e `c.txt` dá dois caminhos. O app tira o `caminhos_do_dialogo`.

### IR-51 · P3 · A pílula da página do `DocViewer` não some e tem cores fora do tema 🆕 (TODO 4.18, 2026-11-15)
Achado na 4.18 (registro `2026-11-15-09`), na foto do visualizador de PDF; o número veio na junção da rodada 2 (registro `2026-11-15-11`).
- O `paint_pdf` pinta o fundo atrás das páginas em `#52565D` e, no canto de baixo, a pílula "X / Y" (preto com alfa 150 e o texto branco de 12 px), com cores escritas no código, fora do tema e da paleta.
- A barra do app já mostra a página, como o web: a pílula repete a informação, e não há propriedade para escondê-la.
- **Contorno:** nenhum (cobrir a pílula pediria pintura própria); as cores ficam anotadas como do `DocViewer` em `docs/design/cores.md` (a 4.18).
- **Pronto quando:** o `DocViewer` tem uma propriedade para a pílula da página (`page_indicator: false`) e pega o fundo e a pílula do tema (os papéis do estilo, como o `Waveform`). Com o teste: com a pílula desligada, a pintura não tem o texto "1 / N". O app desliga a pílula e põe o fundo numa cor da paleta.

### IR-52 · P2 · O `load` do PDF lê o arquivo na thread da tela 🆕 (TODO 4.18, 2026-11-15)
Achado na 4.18 (registro `2026-11-15-09`), ao ler o `DocViewer::load`; o número veio na junção da rodada 2 (registro `2026-11-15-11`).
- O `load` lê o arquivo inteiro (`std::fs::read`) e as medidas das páginas (`pdf::page_sizes`) na thread da tela; só as planilhas e os textos vão para a thread `aylis-docview`. As páginas são desenhadas fora (o `Renderer`).
- O anexo vai até 1 GiB (`TAMANHO_MAXIMO_DO_ANEXO`): um PDF grande prende a tela enquanto é lido, contra a regra de nenhuma E/S na thread da interface (FC-114, DSK-29).
- **Contorno parcial:** a cópia com o nome sai fora da tela (o `spawn_blocking` do `abrir`), e o "Carregando PDF..." já está à mostra quando o `load` começa; a leitura em si continua na tela.
- **Pronto quando:** o `load` do PDF lê e mede numa thread (como o das planilhas), com o `Loading` até o `on_load`, e joga fora o resultado se outro arquivo foi pedido no meio. Com o teste: o `load` volta antes de o arquivo ser lido, e o `on_load` chega depois. O app não muda (já espera o `on_load`).

### IR-53 · P3 · O erro do `DocViewer` traz o caminho do arquivo 🆕 (TODO 4.18, 2026-11-15)
Achado na 4.18 (registro `2026-11-15-09`); o número veio na junção da rodada 2 (registro `2026-11-15-11`).
- O `on_error` leva o texto do erro, e o da leitura é `"{file}: {e}"`: o caminho, com o nome do anexo (conteúdo da mensagem; CLAUDE.md, "Segurança"). O erro do leitor de PDF vem como texto livre, sem tipo.
- Quem quer registrar o motivo não tem como separar o tipo (o arquivo que não existe, o PDF estragado, o protegido, o formato que não lê) do caminho.
- **Contorno:** o app não mostra nem registra o texto do erro: a tela mostra o texto do web ("Não foi possível abrir o PDF. Tente baixar o arquivo.") e o registro só diz que não abriu (`nao_abriu`).
- **Pronto quando:** o erro do `DocViewer` tem um tipo (o `io::ErrorKind` da leitura, o estragado, o protegido, o formato) sem o caminho. Com o teste: o arquivo que não existe dá o `NotFound` e um texto sem o caminho. O app passa a registrar o tipo.

### IR-54 · P3 · Arquivo do sistema só numa folha 🆕 (TODO 4.14, 2026-11-15)
Achado na 4.14 (registro `2026-11-15-08`), ao pôr a camada "Solte para enviar o arquivo" sobre a conversa (W `useDragAndDrop.ts`: o `dragenter`/`drop` no `<main>`, que tem o chat dentro).
- O `PlatformHooks` (`files_hovering`, `files_dropped`) só é usado pelo `FileInput` e pela `FileDropZone`, e os dois são folhas: desenham a moldura deles (borda tracejada, o ícone de envio e a lista dos escolhidos) e abrem o diálogo no clique. Um `Layout`, um `Panel` ou o form não têm evento de arquivo.
- O `Ui::files_hover` procura quem aceita subindo pelos pais do controle sob o ponto; o `Ui::drop_files` faz o mesmo e, sem ninguém, procura o primeiro controle à mostra que aceite (a procura de reserva).
- A zona junta em `files` os que entraram e só dispara o `on_change` quando a lista muda: o mesmo arquivo solto de novo não avisa. O `on_change` leva os caminhos juntados com `;` (a IR-50) e não leva o ponto.
- **Contorno:** o chat aberto fica dentro da `zonConversa` (uma `FileDropZone` com `hit_test: false`, `cursor: default` e `title` vazio, no `lytConversa`), por baixo do `frmSoltarArquivos`, a camada. O chat cobre a moldura da zona. A cada arquivo solto, o app esvazia o `files` (`set_prop_quiet`). Os caminhos passam pelo `caminhos_do_dialogo`. Sem conversa, a zona fica escondida.
- **Pronto quando:** qualquer controle pode receber os arquivos do sistema: um `on_files_enter`/`on_files_leave`/`on_files_drop` com a lista e o ponto (como o `dragenter`/`drop` do DOM), sem a moldura. Com o teste: um `Layout` com um filho recebe o arquivo solto sobre o filho. O app tira a `zonConversa` e põe o evento no `lytConversa`.

### IR-55 · P2 · O arrasto do sistema sem a posição do mouse 🆕 (TODO 4.14, 2026-11-15)
Achado na 4.14 (registro `2026-11-15-08`), ao ler o `aylis-platform-winit` para "solto sobre o campo entra no ponto do mouse" (W `aoSoltarNoCampo`, o `posAtCoords`).
- O winit 0.30 manda o `HoveredFile` e o `DroppedFile` sem o ponto. No Windows, durante o arrasto do sistema (OLE), a janela também não recebe o `CursorMoved`. A plataforma do Aylis usa o `pointer` da janela, a última posição que o mouse teve nela antes do arrasto (em geral, perto da borda por onde ele saiu para buscar o arquivo).
- Vem um evento por arquivo: cada `HoveredFile` chama o `files_hover` com a lista até ali, e cada `DroppedFile` chama o `files_hover(None)` e o `drop_files` só com aquele arquivo.
- Efeito no app: a camada de soltar aparece só se a posição velha cai sobre a conversa (não segue o mouse). O ponto do campo onde o arquivo cairia não existe (e o campo é o simplificado, com a faixa de anexos: FC-416).
- **Contorno:** a zona aceita o arquivo solto em qualquer ponto da seção das conversas com a conversa aberta (a procura de reserva do `drop_files` passa só pelos controles à mostra: em outra seção, nada). Os arquivos vão para a faixa na ordem dos eventos.
- **Pronto quando:** a plataforma passa a posição real e a lista inteira de uma vez (o winit 0.31 troca o `HoveredFile`/`DroppedFile` pelo `DragEntered`/`DragMoved`/`DragDropped`/`DragLeft`, com o ponto e a lista; ou um `IDropTarget` próprio). Com o teste: o `files_hover` acompanha o ponto do `DragMoved`. O app mostra a camada só sobre a conversa, como o web, e o "no ponto do mouse" volta à 4.14 com o campo completo (FC-416).

### IR-56 · P2 · A gravação do microfone inteira na memória, sem pausa 🆕 (TODO 4.9, 2026-11-15)
Achado na 4.9 (registro `2026-11-15-12`), ao montar o `GravadorAudio` (W `useAudioRecorder.ts`, o `MediaRecorder` com `pause`/`resume`; K `GravadorAudio.kt`, em trechos).
- O `AudioInput` (`capture.rs`) junta as amostras num `Vec<i16>` enquanto `start_recording` vale e só escreve o arquivo no `stop_recording(caminho)`, em WAV PCM de 16 bits, na taxa e nos canais do aparelho. Uma hora em 48 kHz estéreo são ~690 MB de memória antes de qualquer byte ir ao disco.
- Não há pausa: o `start_recording` de novo começa outra gravação do zero.
- Junto da IR-08 (só WAV): a gravação de voz enviada é grande (~5,8 MB por minuto em 48 kHz mono).
- **Contorno:** o `GravadorAudio` do `conversa-midia` grava em trechos (um `AudioInput` aberto por trecho; o microfone fecha na pausa). Pausar fecha o trecho; continuar abre outro; "Ouvir gravação" e "Enviar áudio" juntam os trechos (`juntar_trechos`, mono, na taxa do primeiro) num WAV. O envio junta fora da tela (`spawn_blocking`).
- **Pronto quando:** o `AudioInput` escreve a gravação no disco enquanto grava (um `WavWriter` ou o comprimido da IR-08), com `pause_recording`/`resume_recording` e, de preferência, mono quando pedido. Com o teste: gravar, pausar, continuar e parar dá um arquivo só, com a soma das durações. O app tira o `juntar_trechos` (fica o `GravadorAudio` com a mesma interface).

### IR-57 · P2 · A câmera só tira foto em PNG e não grava vídeo 🆕 (TODO 4.24, 2026-11-15)
Achado na 4.24 (registro `2026-11-15-13`), ao montar a câmera do "+" (W `CameraModal.vue`: a foto em `canvas.toBlob(..., 'image/jpeg', 0.92)` e o vídeo pelo `MediaRecorder` do mesmo `stream`, com o áudio).
- `CameraView::photo(ui, id, caminho)` (`camera_view.rs`) grava o quadro só em PNG (compressão rápida), e na thread da tela: ele pede o `Ui` e codifica ali. Uma foto de 1280×960 são alguns MB e alguns milissegundos com a tela parada; não há JPEG nem qualidade.
- Não há gravação de vídeo: o `CameraView` só mostra os quadros e tira a foto. A IR-08 trata do áudio comprimido e cita o vídeo; falta o caminho dos quadros da câmera (e do microfone junto) até um arquivo (MP4 H.264/AAC pelo Media Foundation, ou WebM).
- A câmera que não abre pinta "⚠ {erro}" no visor, com o texto do sistema (que traz o caminho do aparelho).
- **Contorno:** a foto sai do `CameraView` em PNG e vira o JPEG de qualidade 92 fora da tela (`foto_em_jpeg` do `conversa-midia`, pelo `image`); o PNG sai do disco. No erro, o app esconde o visor e mostra o texto dele ("Não foi possível abrir a câmera. Confira a permissão de câmera do Windows."). **O vídeo da câmera fica ⛔** (o "segure para gravar um vídeo" do web): o "Câmera" do "+" aparece só com a permissão de imagem.
- **Pronto quando:** o `CameraView` tira a foto fora da tela, em PNG ou JPEG com a qualidade pedida (`photo_to(caminho, formato, qualidade)` com o aviso de pronto, como o `on_photo`), e grava vídeo com o áudio do microfone (`start_recording`/`stop_recording` com o arquivo, o formato e o tempo), sem segurar os quadros na memória. O erro vai só para o `on_error`, sem texto no visor (ou com um `error_text` do app). Com teste: a foto em JPEG abre com o tamanho do quadro; gravar 2 s dá um arquivo com ~2 s de vídeo e áudio.

### IR-58 · P3 · O vídeo do `aylis-media` sem o tipo do erro, sem reduzir na CPU e sem o som de fora 🆕 (TODO 4.11, 2026-11-15)
Achado na 4.11 (registro `2026-11-15-15`), ao pôr o primeiro quadro na bolha e o `VideoPlayer` no visualizador (W `PlayerVideo.vue`; K `ReprodutorVideo.kt`).
- **O erro sem tipo:** o `open` do `VideoDecoderFactory` e o `VideoDecoder::error` dão `String`. O texto do Media Foundation para o WebM sem as extensões de vídeo VP9 e o do MP4 estragado são parecidos, e o do sistema traz o caminho (com o nome do anexo; CLAUDE.md, "Segurança"). O app não sabe se diz "instale o codec" ou "o arquivo não abre".
- **O `set_output_size` sem a placa:** o `MediaFoundation` só reduz o quadro com o `GpuDevice` (o processador de vídeo do D3D11); sem ele, entrega o quadro inteiro em BGRA. O primeiro quadro de um vídeo de 1080p sai com 8 MB de pixels para uma miniatura de 640.
- **O som só do decodificador do vídeo:** o `VideoPlayer` toca o `audio()` do decodificador que abriu o vídeo (o `DecodeThread::open`). O Media Foundation do Windows pode não ler o Opus do WebM da câmera do web, e o player não aceita uma fonte de som de fora (o `FonteOpus` da 4.8).
- **Os tipos que faltam:** o `aylis-media` não exporta o `ImageSource`, o `GpuDevice` e o `FullFrame`. Um decodificador que embrulha outro (o do som do WebM) não consegue repassar o `set_gpu_device` nem o `full_frame`, e o vídeo do WebM sai pela CPU.
- **Contornos:** o tipo do erro sai do formato (`ErroDoVideo` no `conversa-midia`: o WebM que não abre é o codec, o resto "não abre"), e nem o texto nem o caminho vão à tela ou ao registro; o primeiro quadro que chega maior é reduzido pelos pixels (`reduzir_os_pixels`, a média de cada bloco, fora da tela); o `SomDoWebm` (registrado no `main`) embrulha o decodificador do Media Foundation para o `.webm`/`.mkv`, entrega o vídeo dele e o som pelo `FonteOpus` (o arquivo inteiro na memória, como na 4.8), e cai no som do Media Foundation se o Opus não abrir; sem o `GpuDevice`, o WebM sai pela CPU.
- **Pronto quando:** o erro do vídeo tem tipo (`CodecMissing`, `Unsupported`, `Io(kind)`, `Corrupt`) e um texto sem o caminho; o `MediaFoundation` reduz pela CPU quando não há placa (o `IMFTransform` de redimensionar ou o `VideoProcessorMFT`); o `VideoPlayer` aceita uma fonte de som à parte (um `audio_source` ou um `on_open_audio`); e o crate exporta os tipos do `VideoDecoder`. Com o teste: o `.webm` sem o VP9 dá o `CodecMissing`; o `set_output_size(80, 48)` sem a placa entrega 80×48; o player com a fonte de som de fora toca o som dela. O app tira o `reduzir_os_pixels` e o `SomDoWebm` e passa a mostrar o motivo pelo tipo.

### IR-59 · P3 · O `DocViewer` mostra do Office só o conteúdo cru 🆕 (TODO 4.25, 2026-11-15)
Achado na 4.25 (registro `2026-11-15-19`), ao pôr o `DocViewer` no "Abrir" do `.docx` e do `.xlsx` (W `VisualizadorOffice.vue`, com o `@silurus/ooxml`, que desenha o documento como o Office).
- **O texto sem o documento:** do DOCX e do ODT, o `read_document` guarda só os parágrafos (com o nível do título) e as tabelas (o `Block`): sem as imagens, sem o negrito, o itálico, as cores, as fontes e o alinhamento, e sem as páginas (o texto corre numa coluna; o `page_count` é 0). O web mostra as páginas, a página atual e o total, e o "Página inteira"/"Ajustar à largura".
- **A planilha sem a formatação:** o `Sheet` tem só o nome e as linhas de texto: sem o formato das células (cor, negrito, número, data), sem as larguras das colunas do arquivo e sem as células mescladas.
- **O PPTX:** não é lido (o `load` não conhece a extensão). O web mostra os slides.
- **Contorno:** o visualizador do Office tem o "Abrir no programa do sistema" na barra (a cópia para abrir da 4.21), também quando o `DocViewer` não lê; o `.pptx` vai direto ao programa do sistema (E6).
- **Pronto quando:** o DOCX sai com as imagens e a formatação básica (negrito, itálico, tamanho, alinhamento), em páginas, com o `page_count` e o `current_page` como no PDF; a planilha com o formato das células e as mesclas; o PPTX com os slides. Com o teste de cada formato. O app passa a mostrar a página e o total na barra, como no PDF, e o `.pptx` no visualizador.

### IR-60 · P3 · O colar do `Memo` não é do app 🆕 (TODO 4.15, 2026-11-15)
Achado na 4.15 (registro `2026-11-15-20`), ao ligar o colar de arquivos, imagem e código no campo de mensagem (W `aoColarNoChat`, o `handlePaste` do editor com o `preventDefault`).
- O `Memo::key_down` trata o Ctrl+V sozinho: lê o texto do `ClipboardService`, cola e só depois dispara o `on_paste` com o que entrou. Não há como trocar o que entra (o código cercado) nem tratar o que não é texto. O Shift+Insert (o colar do Windows) cai no `_ => return`, e o Ctrl+Insert e o Shift+Delete também.
- Não há menu de contexto padrão no `Memo` (o clique direito só abre a correção do `spellcheck`), e recortar, copiar, colar e selecionar tudo não são métodos (`methods()` só tem o `show_suggestions` e o `hide_suggestions`): um menu do app não tem o que chamar.
- O `insert_text` e o `set_sel_text` mudam o texto direto: sem o passo do desfazer (`begin_edit`/`end_edit`), sem o `grow` do `auto_size` e sem o `on_change`. O `set_prop("text")` dispara a mudança, mas apaga o histórico do desfazer.
- **Contorno:** o `memMensagem_key_down` responde `handled` ao Ctrl+V e ao Shift+Insert (com a área do sistema; sem ela, o Shift+Insert vira o Ctrl+V do campo) e lê a área fora da tela (`telas/chat/colar.rs`). O texto volta pelo `Ui::text_input` com o foco no campo, o caminho do IME: o desfazer, a altura e o `on_change` vêm junto, mas o colado entra como digitação (um passo só com o que foi digitado menos de 1 s antes, no mesmo ponto). O menu do campo é o `pmnCampo` do form (Recortar, Copiar, Colar, Selecionar tudo, com os atalhos à direita), ligado pelo `popup_menu` do campo; cada item manda a tecla (Ctrl+X/C/V/A) ao campo depois do clique, pelo `Ui::key_down`.
- **Pronto quando:** o `on_paste` vira pergunta antes de colar (com o `suppress`, como o `on_key_down`), com o tipo do conteúdo (a IR-04); o `Memo` cola no Shift+Insert, copia no Ctrl+Insert e recorta no Shift+Delete; `cut`/`copy`/`paste`/`select_all` como métodos; o `insert_text` passa a ser uma edição (passo próprio no desfazer, `grow` e `on_change`); e, se o Aylis quiser, um menu de contexto padrão (`context_menu: true`). Com o teste: o `on_paste` que responde `suppress` deixa o texto como estava, e o `insert_text` se desfaz com um Ctrl+Z. O app tira o `pmnCampo` (ou fica com ele só pelos textos) e o `text_input`.

### IR-61 · P2 · A descrição do contador da barra de tarefas 🆕 (TODO 5.6, 2026-11-15)
Achado na 5.6 (registro `2026-11-15-22`), ao ligar o contador de não lidas no botão da janela (DSK-11, DSK-15).
- O `Taskbar` tem o `badge` (o texto do selo) e o `badge_color`, e o `apply` do `win32.rs` passa o próprio `badge` como a descrição do `ITaskbarList3::SetOverlayIcon`. O Narrador lê "3" (ou "99+") e não "3 mensagens não lidas", como pede o DSK-15. Não há propriedade para a descrição.
- **Proposta:** um `badge_description` (ou `badge_hint`) no `Taskbar` e no `TaskbarSpec`, que vai ao `SetOverlayIcon` (vazio: o próprio `badge`, como hoje).
- **Sem contorno no app:** chamar o `SetOverlayIcon` pelo `hwnd` brigaria com o do Aylis, que refaz o selo a cada mudança. Até lá, o selo diz o número, e a dica do ícone da bandeja diz a frase ("Conversa — 3 mensagens não lidas", 2.19).
- **Pronto quando:** o `Taskbar` tiver a descrição; o app põe nela a frase da dica, e o teste `barra_de_tarefas` confere a descrição com o contador.

### IR-62 · P3 · O toque no toast não diz qual toast 🆕 (TODO 5.3, 2026-11-15)
Achado na 5.3 (registro `2026-11-15-24`), ao ligar o clique do toast de mensagem (um toast por conversa, FC-603).
- O `Notification` tem um `notification_id` só, e o `show` manda o toast com ele; o toque volta ao componente pelo `on_click` (sem argumento) ou pelo `on_action` (com o identificador do botão). Com um `Notification` para todas as conversas (o `notification_id` trocado antes de cada `show`), o toque não diz de qual conversa era o toast, e o `cancel` só tira o do número de agora.
- **Proposta:** o `on_click` e o `on_action` com o `notification_id` do toast tocado (um `EventArgs` com o número e os argumentos), e o `cancel` com o número (`cancel_id(ui, id, numero)`), ou um `tag` em texto no `Notification` que volta no toque.
- **Contorno:** um form por toast. O `frmToast` (`app/forms/toasts/toast.json`, só com o `ntfMensagem`, fora da barra de tarefas) é criado por conversa pelo `create_form_instance` e guarda a conversa no `Data`; o `on_click` lê a conversa do form, e fechar o toast solta o form (`app/rust/src/telas/toasts/ligacao.rs`).
- **Pronto quando:** o toque disser o toast; o app fica com um `Notification` só e tira o `frmToast` (o teste `toasts` confere o mesmo clique).

### IR-64 · P3 · O menu da bandeja não avisa antes de abrir 🆕 (TODO 5.10, 2026-11-15)
Achado na 5.10 (registro `2026-11-15-30`), ao pôr o "Não perturbe" no menu do ícone da bandeja (DSK-07).
- O `TrayIcon` com o `popup_menu` abre o menu no `open_menu` (`tray.rs`): lê os `MenuItem` visíveis (`menu_entries`) e mostra a lista, sem disparar o `on_popup` do `PopupMenu`. O menu do form dispara o `on_popup` antes de abrir (`menus.rs`: "dá para habilitar/esconder itens conforme o alvo"); o da bandeja, não. O app não sabe que o menu vai abrir, e o item "Não perturbe até 15:00" pode estar velho (o prazo que acabou com o menu fechado).
- **Proposta:** o `open_menu` dispara o `on_popup` do `popup_menu` (com o `TrayIcon` como a origem) antes do `menu_entries`, como o menu do form.
- **Contorno no app:** o `tmrNaoPerturbe` confere o prazo de 30 em 30 s só com o modo ligado, e cada mudança (os itens, o `form_show`) chama o `mostrar`. A decisão de calar não depende do menu: olha o relógio na hora.
- **Pronto quando:** o menu da bandeja disparar o `on_popup`; o app troca o tique pelo `on_popup` do `pmnBandeja`, e o teste `nao_perturbe` abre o menu depois do fim do prazo e vê o item em dia sem o tique.

### IR-66 · P2 · O menu fechado não devolve o foco 🆕 (TODO 4.7, 2026-11-15)
Achado na 4.7 (registro `2026-11-15-32`), ao pôr o menu "Copiar imagem" no clique direito do visualizador: depois de escolher o item, as setas e o Esc do visualizador pararam.
- O `open_overlay` do `menus.rs` cria a camada do menu (`MenuOverlay`, que pode ter o foco) e chama `set_focus` nela. O `MenuOverlay::close` só faz `free` dela e avisa o dono (`MenuClosed`): o foco que estava num controle do form não volta, e o `focused` da janela fica `None`. Vale para o `PopupMenu` (o clique direito e o `PopupMenu::popup`) e para o `MainMenu`.
- O efeito no app: depois de usar um menu, nenhuma tecla chega ao form (o `on_key_down` do form não é chamado sem foco nele), até o usuário clicar num controle. Quem usa o teclado (e o Narrador) perde o lugar.
- **Contorno:** o `on_close` do menu (ele chega pelo item, pelo Esc, pelo clique fora e pelo foco perdido) devolve o foco ao controle certo. Feito no visualizador (`pmnImagem_close` → o palco, `lytPalco`). Os outros menus do app ficam sem por enquanto: o do campo de mensagem (`pmnCampo`: o item põe o foco no campo antes de mandar a tecla, mas o Esc e o clique fora o deixam em ninguém) e o das conversas (`pmnConversa`).
- **Proposta:** a camada guarda o `focused` de antes ao abrir e o devolve ao fechar, se o controle ainda existe e pode ter foco (como o Windows faz com o menu de contexto, que nem tira o foco da janela).
- **Pronto quando:** o teste dos menus abre um `PopupMenu` com o foco num `Edit`, fecha pelo item, pelo Esc e pelo clique fora, e o foco volta ao `Edit` nos três. O app tira o `pmnImagem_close`.

### IR-67 · P3 · A ordem visual dos filhos numa linha da lista 🆕 (TODO 4.8, 2026-11-15)
Achado na conferência visual da rodada 2 (registro `2026-11-15-33`): a bolha padrão do chat tem os filhos fixos (os áudios, o texto, as peças, a hora), e o web mostra os conteúdos na `ordem` deles. Para o texto que vem antes do áudio ficar em cima, a linha precisaria mudar a ordem visual de dois filhos, e as duas saídas do Aylis não servem (lido no código da `aylis-conversa`, sem teste do Aylis):
- **O `MostTop`:** no `layout.rs`, os `MostTop` são encaixados antes dos `Top`, então pôr o texto em `MostTop` o levaria para cima dos áudios sem mexer na ordem. Mas o `auto_height_of` (a altura do `auto_size`) só soma os filhos `Top` e `Bottom` (`matches!(c.align(), Align::Top | Align::Bottom)`): o `MostTop` e o `MostBottom` ficam de fora, e a bolha, com `auto_size`, ficaria baixa demais. Parece engano, porque o `dock` encaixa os quatro do mesmo jeito.
- **O `set_child_index` na linha:** o `VirtualList::part` (o `row_part` do `recycler.rs`) acha a peça da linha refazendo nela o caminho dos índices dos filhos do **modelo** ("a cópia guarda a ordem dos filhos"). Trocar a ordem numa linha faz o `part` devolver a peça vizinha (o texto no lugar dos áudios), no preenchimento e em tudo que procura a peça depois (o player que avança, a transcrição).
- **Contorno:** um segundo `Markdown` na bolha, antes do lugar dos áudios (`mdTextoAntesOutro` e `mdTextoAntesPropria`, no `chat.json`), com as mesmas propriedades e o mesmo `on_link`; o preenchimento usa um dos dois e esconde o outro. Serve só para o texto em volta dos áudios: as imagens e os arquivos seguem embaixo do texto.
- **Proposta:** o `auto_height_of` somar os `MostTop` e os `MostBottom` (o mais simples); ou o `row_part` achar a peça por identidade (um mapa modelo → cópia guardado no `clone_component`), o que também deixaria o app usar o `set_child_index` nas linhas.
- **Pronto quando:** o teste do `layout.rs` mede um contêiner com `auto_size` e um filho `MostTop` com a altura dele; ou o teste da `VirtualList` troca a ordem de dois filhos numa linha e o `part` continua achando a peça certa. O app tira o segundo `Markdown`.

---

## 4. Ordem sugerida (casada com o `TODO.md`)

1. **Etapa 0:** preparar o ambiente do Iron (`wasm32`, `cargo-ndk`) e rodar a bateria "antes do commit" do Iron na `iron-conversa` sem mudanças (linha de base). ✔ 2026-11-09 no `db6f961`: 1142 testes passam e 6 falham antes de qualquer IR (1 do código, `iron-demos` `every_web_class_is_in_exactly_one_family`; 5 da máquina, no `iron-host`: sem Python e com o Java 8 no `PATH`); `giant_screen`, wasm e `cargo ndk` passam (`docs/historico/2026-11-09-05-linha-de-base-do-iron.md`). Combinado com o responsável: a bateria só volta quando uma IR for de fato necessária, com aviso antes.
2. **Etapa 1:** IR-28 (para testar o resto), IR-16, IR-18, IR-23 (manifesto e AUMID).
3. **Etapa 3:** IR-01, IR-03, IR-02, IR-06.
4. **Etapa 4:** IR-04, IR-07, IR-11, IR-12, IR-08.
5. **Etapa 5:** IR-19, IR-20, IR-21, IR-17, IR-61, IR-62, IR-64.
6. **Etapa 6:** IR-25 (e IR-24 só se a reserva do ADR 0004 for usada).
7. **Etapa 7** (F4, ações): IR-13, IR-14; IR-30 se o campo rico entrar antes do corte.
8. **Etapa 8** (F7): IR-15, IR-29; IR-26 conferida por inteiro (o Narrador é testado a cada etapa, mas a conferência completa fica aqui).
9. **Etapa 9** (F8, depois do corte): IR-23 (assinatura e atualização), IR-09, IR-10, IR-22, IR-05, IR-27, IR-31, IR-32, IR-33, IR-34, IR-35, IR-36, IR-37, IR-38, IR-39, IR-40, IR-41, IR-42, IR-43, IR-44, IR-45, IR-46, IR-47, IR-48, IR-49, IR-50, IR-51, IR-52, IR-53, IR-54, IR-55, IR-56, IR-57, IR-58, IR-59, IR-60, IR-66, IR-67.

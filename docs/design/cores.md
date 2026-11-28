# Cores do Conversa (fonte: este cliente Windows FMX)

> **Este app é a fonte de verdade visual do Conversa.** O app Android
> (`conversa-android-kotlin/docs/design/cores.md`) usa **estas** cores, e não as do cliente web.
> **Toda cor nova entra primeiro aqui** (hex, ARGB, papel e `arquivo:linha`), depois no código do
> FMX e só então no Android.
>
> **2026-11-08 — base Rust + Iron (ADR 0003):** as cores continuam valendo e este arquivo continua
> sendo a fonte. Os tokens do §7 (pensados para a unit `Conversa.Cores.pas` do Delphi) passam a ser
> a **paleta do projeto Iron** (`app/Conversa.ironproj`), com os mesmos nomes de papel, no claro e no
> escuro; "código do FMX" acima passa a ser "paleta do app desktop". Os `arquivo:linha` das §3–§6
> apontam para o app de abril (`legado/`), que fica congelado.
>
> **2026-11-27 — as cores do web (pedido do responsável):** a paleta do desktop passou a ter os
> valores do `conversa-web/src/style.css` (o `:root` no claro e o `.dark` no escuro), com o mesmo
> papel de cada nome, e o realce do código os do highlight.js do web (o `github.css` e as regras
> `.dark .hljs-*`). Os valores das §4–§7.7 ficam como histórico do FMX; **os de agora são os da
> §7.9** (registro `docs/historico/2026-11-27-I0-cores-do-web.md`).

| | |
|---|---|
| Data | **2026-10-08** |
| HEAD conferido | `4759ba54547b7a6a73a4bf693663fd752439da2d` (`4759ba5`, branch `chamada`) |
| Origem deste texto | `conversa-android-kotlin/docs/design/cores.md` (levantamento de 2026-10-06, com acréscimos até 2026-10-08), reconferido nesta árvore |

Caminhos relativos a `conversa-windows-fmx/`, salvo indicação.

## 1. Fonte

| Item | Valor |
|---|---|
| Repositório | `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-windows-fmx` |
| HEAD analisado | `4759ba5` — "feat: Integra chamadas com WebRTC (audio + video) via MediaMTX" (2026-04-26) |
| Árvore de trabalho | `Conversa.Dados.pas` e `src/chamada/Conversa.Chamada.WebRTC.pas` **staged**, sem commit. Não há nenhuma alteração de cor no diff (`git diff --cached` sem `Color`, `cla…`, `$FF…` nem `TAlphaColor`). Fora do git: DLLs em `bin/`, `docs/historico/` e `docs/todo.md`. |
| Primeira análise | 2026-10-06 (pelo repositório Android) |
| Conferência desta versão | 2026-10-08 (§2.1) |
| Ignorado | `conversa-windows-fmx - Copia`, `__history`, `__recovery`, `Win32/Win64/Android64`, `*.dcu`, `bin/` (exceto `bin/tema`), `src/chat/chat/skia` (biblioteca Skia4Delphi), `lib/AES`, `lib/audio`, `lib/bird-socket-client`, `conversa-webrtc/` (app de teste separado), `teste/` |

No escopo: **59 `.fmx`** (41 com cor gravada, 230 linhas de cor) e **93 `.pas`** (12 com cor fixa, 44 linhas, sem contar o PSS).

### Mudanças recentes de cor (git log)

Últimos 15 commits: `4759ba5`, `ebe5cb9`, `784c989`, `3d57153`, `50724b7`, `bb6c031`, `e7aed82`, `3b73c9d`, `f2442c7`, `a084ef2`, `5936215`, `34ae54b`, `2ceca9f`, `bfd9d9a`, `1baab7d`.

- **`ebe5cb9` (2026-02-03) "Padroniza design visual do item de chamada"**: a única mudança de cor recente.
  - O item da lista de chamadas passou de `claWhite` para `claWhitesmoke`.
  - O hover passou de `White→#E6E6E6` para `Whitesmoke→White`, "alinhando com o padrão de Contatos e Novo Grupo".
  - Isso indica o **padrão atual dos itens de listagem secundária**: fundo `#F5F5F5` com hover `#FFFFFF`.
- `3d57153` (2026-02-02) criou as telas de histórico e detalhe de chamada (cores `#333333/#666666/#999999`, `#00C853`, `#FF5252`).
- `bin/tema/*.pss` e `src/pss/PascalStyleScript.pas` não mudam de cor desde 2024.
  - Último commit relevante: `7327be8` (2024-08-29) "PSS - Correção de Warning", que pôs o `Exit` em `RegisterObject`.
  - `2fed0f5` (2025-10-13) mexeu no PSS só para comentar três variáveis sem uso (`PascalStyleScript.pas:287-289`). Não mexe em cor.

## 2. Método

1. Listagem de todos os `.fmx` e `.pas` do app (fora das pastas ignoradas).
2. Extração por script de toda linha `Fill.Color`, `Stroke.Color`, `TextSettings.FontColor`, `StartValue/StopValue` de `TColorAnimation` e `ShadowColor`, com o nome e a classe do componente dono e o `arquivo:linha`.
3. Busca em `.pas` por `$FFxxxxxx`, `TAlphaColors.*`, `TAlphaColorF.Create`, `MakeColor` e `claXxx`.
4. Busca de **shapes sem `Fill.Color` gravado**. No FMX o valor padrão não é salvo no `.fmx`.
   - Padrão de `TShape` (`TRectangle`, `TCircle`, `TPath`): **Fill `$FFE0E0E0`**, Stroke `$FF000000`.
   - Padrão de `TText.TextSettings.FontColor`: **`claBlack`**.
   - Esses defaults contam como cor efetiva (marcados "default FMX").
5. Leitura do sistema de tema `PascalStyleScript` (`src/pss/PascalStyleScript.pas`) e dos arquivos `bin/tema/{default,claro,escuro}.pss`.
6. Nomes `claXxx` convertidos com os valores de `System.UITypes` (`TAlphaColorRec`).
7. Conversão: o FMX usa `AARRGGBB` (`xFF007DFF` no `.fmx`, `$FF007DFF` no `.pas`) → `#RRGGBB`. Alfa diferente de `FF` é anotado.
   - Em Delphi o token fica `TAlphaColor($FF007DFF)`; no Android (Compose), `Color(0xFF007DFF)`. A ordem dos bytes é a mesma.

Não existem `.style`, `.fsf`, `.vsf`, `TStyleBook` nem estilos embutidos com cor. Os `StyleLookup` usados são os do estilo padrão da plataforma (§6.5). `res/` só contém `nova_mensagem.wav`. README e docs não descrevem cores.

### 2.1 Conferência desta versão (2026-10-08)

- **157 linhas conferidas** com script (cada `arquivo:linha` desta §4 contra a cor esperada): 155 linhas de **51 cores diferentes** (todas as citadas na §4) e as 2 linhas do PSS. Resultado: **157 OK, 0 falhas**.
- **14 shapes "default FMX"** conferidos: continuam sem `Fill.Color` gravado (`Conversa.Login.fmx:18,45`, `chat.editor.fmx:13`, `Conversa.Chamada.view.fmx:7,16`, `chat.separador.data.fmx:5`, `chat.ultima.fmx:5`, `Conversa.Principal.fmx:18,69,144,212,304`, `Conversa.Chamada.Usuario.view.fmx:46`).
- **Contagens refeitas** para `#007DFF` (22), `#007FFF` (7), `#F5F5F5` (41), `#C8C8C8` (4), `#E6E6E6` (3), `#141414` (4), `#646464` (4), `#808080` (8) e `#333333` (7): todas batem.
- **Varredura completa**: toda cor que aparece nos `.fmx` e `.pas` do escopo está na §4. Nenhuma cor nova desde a primeira análise.
- **Correções em relação ao texto do Android:**
  1. `#545454` (`chat.editor.texto.fmx:161`) é o **placeholder "Mensagem"** (`txtMensagem: TText`), visível só com o campo vazio (`chat.editor.texto.pas:111`). Não é o texto digitado.
     - O texto digitado (`mmMensagem: TMemo`) usa a cor do estilo padrão da plataforma (§6.5).
  2. `#FF0000`: faltavam `src/visualizadormidia/Conversa.Visualizador.Midia.pas:144` (hover do fechar do visualizador) e `chat.editor.audio.fmx:176` (`StopValue` da animação de gravação).
  3. `#FFFFFF` e `#000000`: as contagens do Android eram só de `.fmx`. Agora os `.pas` aparecem separados.
  4. O PSS não está 100% inerte: `default.pss` **é lido** na partida (só não é aplicado). Ver "Achado importante" abaixo.
  5. Contraste de preto sobre `#CFE7FF`: ~16,5:1 (o texto anterior dizia ~17:1).

### Achado importante: o tema PSS está DESLIGADO

- `TPascalStyleScript.RegisterObject` começa com `Result := Self; Exit;` (`src/pss/PascalStyleScript.pas:521-522`). Nenhum objeto é registrado e nada é aplicado.
- `LoadFromFile` (que carregaria `claro.pss`/`escuro.pss`) **não é chamado em lugar nenhum**. `claro.pss` e `escuro.pss` não são citados em nenhum `.pas`, `.dpr`, `.dproj` ou `.fmx`.
- Logo, **as cores reais são as dos `.fmx` + `.pas`**. Detalhes do motor em §6.3.
- Os `.pss` são histórico (nov/2024), mas úteis:
  - `default.pss` é um *snapshot* das cores de runtime da época (confirma, por exemplo, `#E0E0E0` nos campos de login: `Login.rctFundo.lytCenter.rctUsuario`/`rctSenha`);
  - `escuro.pss` é a **única pista de um modo escuro** pretendido.

| Token PSS | `claro.pss` | `escuro.pss` | `default.pss` |
|---|---|---|---|
| `fundo` | `#F0F0F0` | `#323232` | `#F0F0F0` |
| `fundo_claro_1` | `#FAFAFA` | `#3C3C3C` | `#FAFAFA` |
| `fundo_escuro` | `#F0F0F0` | `#282828` | `#C8C8C8` |
| `primaria` | `#007FFF` | `#007FFF` | `#007FFF` |
| `primaria_clara` | `#007FFF` α `0x50` (31%) | idem | idem |

**Conclusão: o FMX não tem modo escuro ativo.** O esquema escuro da §7 é **PROPOSTA** derivada de `escuro.pss`.

## 3. Valores dos nomes `claXxx` usados

| Nome FMX | ARGB | Hex |
|---|---|---|
| `claWhite` | `$FFFFFFFF` | `#FFFFFF` |
| `claWhitesmoke` | `$FFF5F5F5` | `#F5F5F5` |
| `claSnow` | `$FFFFFAFA` | `#FFFAFA` |
| `claGainsboro` | `$FFDCDCDC` | `#DCDCDC` |
| `claLightgray` | `$FFD3D3D3` | `#D3D3D3` |
| `claSilver` | `$FFC0C0C0` | `#C0C0C0` |
| `claGray` | `$FF808080` | `#808080` |
| `claDimgray` | `$FF696969` | `#696969` |
| `claBlack` | `$FF000000` | `#000000` |
| `claNull` | `$00000000` | transparente |
| `claRed` | `$FFFF0000` | `#FF0000` |
| `claLightcoral` | `$FFF08080` | `#F08080` |
| `claGreen` | `$FF008000` | `#008000` |
| `claLime` | `$FF00FF00` | `#00FF00` |
| `claBlue` | `$FF0000FF` | `#0000FF` |
| `claLightblue` | `$FFADD8E6` | `#ADD8E6` |
| `claLightsteelblue` | `$FFB0C4DE` | `#B0C4DE` |

## 4. Paleta completa

Ocorrências = declarações explícitas em `.fmx` (inclusive `TColorAnimation` e `ShadowColor`) + atribuições em `.pas`. "+N default" = shapes e textos sem cor gravada, que herdam o default do FMX.

### 4.1 Paleta principal (uso recorrente)

| Hex | ARGB original | Papel | Onde (evidência) | Ocorr. |
|---|---|---|---|---|
| `#007DFF` | `xFF007DFF` / `$FF007DFF` | **Primária / marca**: ícones de ação, badge de não lidas, letra do avatar, "visualizada", botão primário | `chat.editor.fmx:53` pthEnviar, `:98` pthMicrofone; `chat.editor.texto.fmx:59` pthEmoji, `:106` pthAnexo; `chat.editor.audio.fmx:74,139,164`; `Conversa.Chat.Listagem.Item.fmx:92` rctCount (badge), `:45` txtAbreviatura; `Conversa.Principal.fmx:322` txtUserLetra; `Conversa.Chamada.Detalhe.fmx:209` rctBtnChamar, `:31` crclIcone; `chat.mensagem.pas:165` (check azul "visualizada"); `chat.editor.audio.pas:206`; `Conversa.Chamada.Detalhe.pas:130`; avatares em Contatos/Novo Grupo/Chamadas | 22 (19 `.fmx` + 3 `.pas`) |
| `#007FFF` | `xFF007FFF` | **Primária (variante)**: praticamente idêntica a `#007DFF` (diferença de 2 no canal G, imperceptível). Usada em telas mais antigas e no PSS (`primaria`) | `Conversa.Login.fmx:84` rctBotaoEntrar; `Conversa.Notificacao.Item*.fmx` rctFundo (×3); `Conversa.Conexao.AvisoInicioSistema.fmx:106`, `Conversa.Configurar.Conexao.fmx:142`, `Novo.Grupo.fmx:113` (texto dos botões "Salvar"/"Configurações") | 7 (+PSS) |
| `#FFFFFF` | `claWhite` / `TAlphaColors.White` | Superfície: lista de conversas, item de conversa, cards/diálogos, texto/ícone sobre primária | `Conversa.Chat.Listagem.fmx:22` rctListaConversas; `Conversa.Chat.Listagem.Item.fmx:6` rctFundo, `:109` txtCount; `Conversa.Conteudo.fmx:13` rctTitulo; `Conversa.Configurar.Conexao.fmx:13` rctCenter; `Conversa.Conexao.AvisoInicioSistema.fmx:13`; `Conversa.Chamada.view.fmx:33,176` botões redondos; textos sobre azul (`txtBotaoEntrar`, `txtCount`, `txtBtnChamar`, notificações: `Conversa.Notificacao.Item.pas:141,152`, `.Mensagem.pas:142,153`); `Conversa.Chat.Listagem.Item.pas:128` (item não selecionado) | 48 `.fmx` + 10 `.pas` |
| `#F5F5F5` | `claWhitesmoke` | **Fundo do app** (forms/telas), fundo do editor de mensagem, fundo do avatar, botões secundários, campos | `src/base/Conversa.FormularioBase.fmx:7,16` (form base); `Conversa.Login.fmx:6`; `Conversa.Chat.fmx:6`, `Conversa.Chat.Listagem.fmx:13`; `chat.editor.fmx:8` rtgFundo; `crclFoto` em todos os itens; `rctBotaoCancelar/Salvar`; itens de Contatos/Novo Grupo/Chamadas (`ebe5cb9`); `Conversa.Configurar.Conexao.pas:90` (fim do hover) | 41 (+1 `.pas`) |
| `#000000` | `claBlack` / `TAlphaColors.Black` (+ default FMX de `TText`) | Texto da bolha, ícones neutros (menu lateral, mic/vídeo na chamada), loading, "X" da barra de título | `Conversa.Principal.fmx:61,135,203,277` ícones do menu; `Conversa.Chamada.view.fmx:71,111,204,232`; `Conversa.Chamada.Usuario.view.fmx:76`; `Conversa.Loading.Pontos.frame.fmx:16,35,56`; `chat.conteudo.mensagem.audio.fmx:15` crclAction; `PopupMenu.fmx:32` sombra; `PopupMenu.Item.fmx:42`; `Conversa.FormularioBase.pas:352-353` e `Conversa.Visualizador.Midia.pas:149-150` (X do fechar) | 15 `.fmx` + 4 `.pas` (+todos os TText sem cor) |
| `#E0E0E0` | `xFFE0E0E0` + default `TShape` | Campo de entrada (login, editor), barra inferior da chamada, separador de data, "ir para última", botão secundário cinza, botões do menu lateral | `Conversa.Chamada.Detalhe.fmx:186` rctBtnVoltar (explícito); default: `Conversa.Login.fmx:18,45` rctUsuario/rctSenha, `chat.editor.fmx:13` rtgEditor, `Conversa.Chamada.view.fmx:16` rtgBarraInferior, `chat.separador.data.fmx:5`, `chat.ultima.fmx:5`, `Conversa.Principal.fmx:18,69,144,212,304`; `default.pss` confirma `#FFE0E0E0` | 1 (+~14 default) |
| `#C8C8C8` | `xFFC8C8C8` | Barra de título da janela e **menu lateral** (rail de navegação) | `src/base/Conversa.FormularioBase.fmx:39` rctTitleBar, `:136`; `Conversa.Principal.fmx:13` rctMenuLateral; `Conversa.Visualizador.Midia.fmx:173` | 4 |
| `#CFE7FF` | `$FFCFE7FF` | **Bolha da própria mensagem** (lado direito) | `src/chat/chat/frames/chat.mensagem.pas:101` (`CorFundo`, `TLado.Direito`) | 1 |
| `#EDEDED` | `$FFEDEDED` | **Bolha da mensagem do outro** (lado esquerdo) | `src/chat/chat/frames/chat.mensagem.pas:102` (`TLado.Esquerdo`) | 1 |
| `#E3F1FF` | `$FFE3F1FF` | **Conversa selecionada** na lista | `src/chat/Conversa.Chat.Listagem.Item.pas:126` (`Selecionado`) | 1 |
| `#E6E6E6` | `xFFE6E6E6` | Hover/pressionado de item (conversa, participante, usuário) | `Conversa.Chat.Listagem.Item.fmx:131` (`ColorAnimation1`, `White→#E6E6E6`, disparada em `.pas:107-118`); `Conversa.Chamada.Participante.Item.fmx:87`; `Conversa.Chamada.Usuarios.Listagem.Item.fmx:87` | 3 |
| `#141414` | `xFF141414` | **Texto primário** (nome na lista) | `Conversa.Chat.Listagem.Item.fmx:66` lblNome; `Conversa.Contatos.Listagem.Item.fmx:65`; `Novo.Grupo.Usuario.Item.fmx:66`; `Conversa.Chamada.Listagem.Item.fmx:244` | 4 |
| `#646464` | `xFF646464` | **Texto secundário** (prévia da última mensagem, status) | `Conversa.Chat.Listagem.Item.fmx:85` txtMensagem; `Conversa.Chamada.Listagem.Item.fmx:261`; `Conversa.Chamada.Participante.Item.fmx:66`; `Conversa.Chamada.Usuarios.Listagem.Item.fmx:66` | 4 |
| `#808080` | `claGray` / `TAlphaColors.Gray` | Ícones/texto discretos: status pendente/recebida (✓/✓✓ cinza), "digitando…", ícone iniciar chamada | `chat.mensagem.fmx:66`, `chat.mensagem.pas:147,156`; `Conversa.Chat.fmx:170` pthIniciarChamada, `:212` txtNomeDigitando; `Conversa.Conteudo.fmx:149`; `Conversa.Notificacao.Item.Chamada.fmx:66,154` | 8 |
| `#FF0000` | `claRed` / `TAlphaColors.Red` | Perigo genérico: hover do botão fechar janela, gravando áudio, alertas de mic/vídeo, ícone de erro de conexão, chamada recusada | `Conversa.FormularioBase.pas:347`; `Conversa.Visualizador.Midia.pas:144`; `chat.editor.audio.fmx:176` (animação), `:190`, `.pas:173`; `Conversa.Chamada.view.fmx:164,283`; `Conversa.Conexao.AvisoInicioSistema.fmx:154,160`; `Conversa.Chamada.BarraTitulo.fmx:59,228`; `Conversa.Chamada.Listagem.Item.fmx:218` | 12 (+1 bandeja, §4.3) |
| `#333333` | `xFF333333` | Texto de título/valor (telas novas: Detalhe de chamada, Sobre) | `Conversa.Chamada.Detalhe.fmx:63,103,126,149,172,203`; `Conversa.Sobre.fmx:27` | 7 |

### 4.2 Cores de apoio e pontuais

| Hex | ARGB original | Papel | Onde | Ocorr. |
|---|---|---|---|---|
| `#F0F0F0` | `xFFF0F0F0` | Cabeçalho (toolbar) da conversa aberta | `src/chat/Conversa.Chat.fmx:13` rctTitulo | 1 (+PSS `fundo`) |
| `#FAFAFA` | só PSS | `fundo_claro_1` (lista de conversas em 2024). **Não é usado hoje** (a lista é `#FFFFFF`) | `bin/tema/claro.pss:10` | 0 |
| `#DCDCDC` | `claGainsboro` | Borda do popup menu, borda do avatar no painel de conteúdo | `lib/popupmenu/PopupMenu.fmx:17`; `Conversa.Conteudo.fmx:41` | 2 |
| `#DBDBDB` | `xFFDBDBDB` | Divisor (linhas) | `src/novo/grupo/Novo.Grupo.fmx:191,202` | 2 |
| `#000000` α `0x32` (20%) | `x32000000` | Divisor vertical lista/conversa | `src/chat/Conversa.Chat.Listagem.fmx:2527` lnSeparador | 1 |
| `#999999` | `xFF999999` | Rótulos (label) na tela de detalhe | `Conversa.Chamada.Detalhe.fmx:92,115,138,161` | 4 |
| `#9E9E9E` | `xFF9E9E9E` | Duração / data-hora (terciário) no item de chamada | `Conversa.Chamada.Listagem.Item.fmx:276,291` | 2 |
| `#666666` | `xFF666666` | Texto secundário (Detalhe, Sobre) | `Conversa.Chamada.Detalhe.fmx:74`; `Conversa.Sobre.fmx:37,47` | 3 |
| `#545454` | `xFF545454` | **Placeholder "Mensagem"** do editor (corrigido em 2026-10-08: não é o texto digitado) | `chat.editor.texto.fmx:161` txtMensagem (`TText`, some quando há texto: `chat.editor.texto.pas:111`) | 1 |
| `#4B4B4B` | `xFF4B4B4B` | Ícone "remover anexo" | `chat.anexo.item.fmx:111`; `chat.editor.anexo.item.fmx:110` | 2 |
| `#696969` | `claDimgray` | Nome no painel de conteúdo | `Conversa.Conteudo.fmx:137` | 1 |
| `#C0C0C0` | `claSilver` | Ícone "ir para última mensagem" | `chat.ultima.fmx:24` | 1 |
| `#B0C4DE` | `claLightsteelblue` | Separador "mensagens não lidas"; fundo dos botões de gravação de áudio | `chat.separador.lidas.fmx:7`; `chat.editor.audio.fmx:31,95` | 3 |
| `#FFFAFA` | `claSnow` | Item do popup menu (o hover anima `#FFFFFF→#F5F5F5`) | `lib/popupmenu/PopupMenu.Item.fmx:5,18-19` | 1 |
| `#E6F2FF` | `MakeColor(230,242,255)` | Hover do botão "Salvar" (configuração de conexão) | `src/configuracoes/Conversa.Configurar.Conexao.pas:85` | 1 |
| `#0000EE` | `TAlphaColorF(0,0,238/255)` | **Link** em mensagem | `chat.conteudo.texto.pas:172` | 1 |
| `#551A8B` | `TAlphaColorF(85,26,139)/255` | Link depois do clique (visitado) | `chat.conteudo.texto.pas:106` | 1 |
| `#000000` α 50% | `txtHora.Opacity = 0.5` | **Hora dentro da bolha** (texto preto com opacidade 0,5) | `chat.mensagem.fmx:50,53` txtHora (Opacity 0,5, fonte 10) | 1 |
| `#FFFFFF` α ~10% | `TAlphaColorF.Create(255,255,255,0.1)` | Hover de maximizar/minimizar da barra de título. Resultado provável com clamp do RGB em 1,0: `#1AFFFFFF` (incerto) | `Conversa.FormularioBase.pas:364,379`; `Conversa.Visualizador.Midia.pas:156,172` | 4 |
| `#000000` α `0x64` (39%) | `x64000000` | Scrim de modal | `src/principal/Conversa.ModalView.fmx:7` | 1 |
| `#000000` α `0xC8` (78%) | `xC8000000` | Fundo do visualizador de mídia | `src/visualizadormidia/Conversa.Visualizador.Midia.fmx:5` | 1 |
| `#F08080` | `claLightcoral` | Faixa de aviso "sem conexão" (texto branco) | `Conversa.Tela.Inicial.view.fmx:2471` rctAvisoConexao | 1 |
| `#00FF00` | `claLime` | Check de seleção de usuário (Novo Grupo) | `Novo.Grupo.Usuario.Item.fmx:97` | 1 |
| `#0000FF` | `claBlue` | Ícone "chamada realizada" (lista/barra); cor inicial da animação de loading | `Conversa.Chamada.Listagem.Item.fmx:150`; `Conversa.Chamada.BarraTitulo.fmx:160`; `Conversa.Loading.Pontos.frame.fmx:29,50,71` | 5 |

### 4.3 Chamadas e notificações

| Hex | ARGB original | Papel | Onde | Ocorr. |
|---|---|---|---|---|
| `#F5F5F5` + `#E0E0E0` | herdado / default | A tela de chamada é **clara**: fundo do form base `#F5F5F5`, barra inferior `#E0E0E0`, avatar do participante `#E0E0E0` com ícone preto | `Conversa.Chamada.view.fmx:7,16`; `Conversa.Chamada.Usuario.view.fmx:46,76` | — |
| `#FFFFFF` / `#000000` | `claWhite` / `claBlack` | Botões redondos mic/vídeo: fundo branco, ícone preto | `Conversa.Chamada.view.fmx:33,71,111,176,204,232` | 6 |
| `#D44242` | `xFFD44242` | **Encerrar chamada** (círculo), ícone branco | `Conversa.Chamada.view.fmx:295` | 1 |
| `#008000` | `claGreen` | **Atender chamada** (círculo, tela de chamada); ícones atender/recebida | `Conversa.Chamada.view.fmx:348`; `Conversa.Chamada.BarraTitulo.fmx:130,176`; `Conversa.Chamada.Listagem.Item.fmx:166` | 4 |
| `#85FF85` | `xFF85FF85` | Barra de título "em chamada" (faixa verde) | `src/chamada/Conversa.Chamada.BarraTitulo.fmx:6` | 1 |
| `#00D26A` | `$FF00D26A` | Waveform de áudio | `src/chamada/Conversa.Chamada.Waveform.pas:45` | 1 |
| `#00C853` | `$FF00C853` | Ícone "recebida" na tela de **detalhe** | `Conversa.Chamada.Detalhe.pas:135` | 1 |
| `#FF5252` | `$FFFF5252` | Ícone "perdida/recusada" na tela de **detalhe** | `Conversa.Chamada.Detalhe.pas:139` | 1 |
| `#007FFF` | `xFF007FFF` | Fundo do toast de notificação (mensagem e chamada) | `Conversa.Notificacao.Item.fmx:8`, `.Mensagem.fmx:4`, `.Chamada.fmx:4` | 3 |
| `#1B8DFF` | `xFF1B8DFF` | Avatar no toast de mensagem | `Conversa.Notificacao.Item.fmx:100`; `.Mensagem.fmx:96` | 2 |
| `#ADD8E6` | `claLightblue` | Hora no toast | `Conversa.Notificacao.Item.fmx:155`; `.Mensagem.fmx:151` | 2 |
| `#D3D3D3` | `claLightgray` | Tipo de chamada no toast | `Conversa.Notificacao.Item.Chamada.fmx:142` | 1 |
| `#4CAF50` | `xFF4CAF50` | Avatar no toast de chamada | `Conversa.Notificacao.Item.Chamada.fmx:93` | 1 |
| `#E53935` | `xFFE53935` | Botão **Recusar** (toast de chamada) | `Conversa.Notificacao.Item.Chamada.fmx:170` | 1 |
| `#43A047` | `xFF43A047` | Botão **Atender** (toast de chamada) | `Conversa.Notificacao.Item.Chamada.fmx:193` | 1 |
| `#FF0000` / `#FFFFFF` | `TAlphaColors` | Ícone da bandeja (contador sobreposto) | `lib/windows/Conversa.Windows.Overlay.pas:111,120` | 2 |

### 4.4 Papéis sem equivalente no FMX

- **Indicador online:** não existe cor de presença no FMX (nenhum componente "online"). O Android usa `#43A047` provisório (§9, pergunta 1).
- **Modo escuro:** só `bin/tema/escuro.pss`, inativo.
- **Botão danger com texto:** não existe botão vermelho com texto além de "Recusar" (`#E53935`).
- **Destaque de código e Markdown:** o FMX não renderiza blocos de código nem Markdown. Os papéis usados no Android estão na §7.6.

## 5. Contraste (WCAG): atenção

| Combinação | Razão | Observação |
|---|---|---|
| `#FFFFFF` sobre `#007DFF` | 3,9:1 | Passa só para texto grande e ícones (≥3:1). O FMX usa assim (badge, botões). Manter, mas evitar texto pequeno branco em `#007DFF`. |
| `#FFFFFF` sobre `#007FFF` (toast) | 3,8:1 | Idem. |
| `#000000` sobre `#CFE7FF` | 16,5:1 | OK |
| `#000000` sobre `#EDEDED` | 17,9:1 | OK |
| `#141414` sobre `#FFFFFF` | 18,4:1 | OK |
| `#646464` sobre `#FFFFFF` | 5,9:1 | OK |
| `#333333` sobre `#F5F5F5` | 11,6:1 | OK |
| `#666666` sobre `#F5F5F5` | 5,3:1 | OK |
| `#545454` sobre `#E0E0E0` (placeholder) | 5,7:1 | OK |
| `#FFFFFF` sobre `#D44242` | 4,5:1 | OK (no limite) |
| `#FFFFFF` sobre `#E53935` | 4,2:1 | Só texto grande/negrito ("Recusar"). |
| `#FFFFFF` sobre `#43A047` | 3,3:1 | Só texto grande/negrito ("Atender"). |
| `#FFFFFF` sobre `#F08080` | 2,6:1 | **Reprova.** Faixa "sem conexão". Proposta: texto `#410002` (§7.2, `TextoAvisoConexao`). |
| `#ADD8E6` sobre `#007FFF` (hora no toast) | 2,5:1 | **Reprova** para texto pequeno. *Acrescentado em 2026-10-08.* |
| `#D3D3D3` sobre `#007FFF` (tipo no toast) | 2,6:1 | **Reprova** para texto pequeno. *Acrescentado em 2026-10-08.* |
| `#808080` sobre `#F0F0F0` ("digitando…" no cabeçalho) | 3,5:1 | Reprova para texto pequeno (precisa 4,5:1). *Acrescentado em 2026-10-08.* |
| `#9E9E9E` sobre `#F5F5F5` (duração/data no item de chamada) | 2,5:1 | **Reprova.** O Android usa `textoTerciario` em 17 lugares. *Acrescentado em 2026-10-08.* |
| `#999999` sobre `#F5F5F5` (rótulos do detalhe) | 2,6:1 | **Reprova.** *Acrescentado em 2026-10-08.* |

Os cinzas terciários (`#9E9E9E`, `#999999`) e o `#808080` em texto pequeno ficam abaixo do mínimo. Ver §9, pergunta 17.

## 6. Como as cores são aplicadas hoje no FMX

Resumo: **não há tema**. Cada cor está gravada no `.fmx` da tela ou atribuída no `.pas`, sem nome de papel. O motor de tema (PSS) existe, mas está desligado. Uma parte das cores efetivas nem está escrita: vem dos defaults do FMX.

### 6.1 Cores gravadas nos `.fmx` (a maioria)

- **230 linhas de cor em 41 dos 59 `.fmx`** do app: `Fill.Color`, `Stroke.Color`, `TextSettings.FontColor`, `ShadowColor` e `StartValue/StopValue` de `TColorAnimation`.
- Os valores aparecem de três jeitos: nome (`claWhitesmoke`), hex (`xFF007DFF`) ou animação (`ColorAnimation1: White→#E6E6E6`, `Conversa.Chat.Listagem.Item.fmx:125-132`).
- A mesma cor de papel se repete em muitos arquivos. `claWhite` aparece 48 vezes e `claWhitesmoke` 41.
- Variantes quase iguais convivem: `#007DFF`/`#007FFF`, `#DBDBDB`/`#DCDCDC`, `#E3F1FF`/`#E6F2FF`, `#646464`/`#666666`/`#696969`, `#999999`/`#9E9E9E`.
- Os frames herdam de `TFrameBase` (`src/base/Conversa.FrameBase.pas`) e os forms de `TFormularioBase` (`src/base/Conversa.FormularioBase.pas`). As cores do form base (fundo `#F5F5F5` e barra de título `#C8C8C8`) vêm de `Conversa.FormularioBase.fmx:7,16,39,136` e são herdadas (`inherited rctFundo`).

### 6.2 Cores fixas no código (`.pas`)

44 linhas em 12 units. Nenhuma passa pelo PSS:

| Unit | Linhas | O que faz | Cores |
|---|---|---|---|
| `src/chat/Conversa.Chat.Listagem.Item.pas` | 125-128 | Conversa selecionada / não selecionada | `$FFE3F1FF` / `TAlphaColors.White` |
| `src/base/Conversa.FormularioBase.pas` | 343-355 | Hover do botão fechar: fundo vermelho e X branco; ao sair, X preto e fundo transparente | `TAlphaColors.Red/White/Black`, `TAlphaColorF(255,255,255,0)` |
| `src/base/Conversa.FormularioBase.pas` | 362-385 | Hover de maximizar/minimizar | `TAlphaColorF(255,255,255,0.1)` / transparente |
| `src/visualizadormidia/Conversa.Visualizador.Midia.pas` | 140-178 | Mesma barra de título, duplicada no visualizador | idem |
| `src/chat/chat/frames/chat.mensagem.pas` | 98-104, 147, 156, 165 | Fundo da bolha por lado; cor do ✓/✓✓ por status | `$FFCFE7FF`, `$FFEDEDED`, `TAlphaColors.Gray`, `$FF007DFF` |
| `src/chat/chat/frames/chat.editor.audio.pas` | 173, 206 | Microfone gravando / parado | `TAlphaColors.Red` / `$FF007DFF` |
| `src/chat/chat/frames/chat.conteudo.texto.pas` | 106, 172 | Link e link visitado | `TAlphaColorF` → `#0000EE`, `#551A8B` |
| `src/chamada/Conversa.Chamada.Detalhe.pas` | 124-141 | Ícone realizada/recebida/perdida | `$FF007DFF`, `$FF00C853`, `$FFFF5252` |
| `src/chamada/Conversa.Chamada.Waveform.pas` | 45 | Cor da waveform | `$FF00D26A` |
| `src/configuracoes/Conversa.Configurar.Conexao.pas` | 83-91 | Hover do "Salvar" | `MakeColor(230,242,255)` / `TAlphaColors.Whitesmoke` |
| `src/notificacao/Conversa.Notificacao.Item.pas`, `.Item.Mensagem.pas` | 141-153 / 142-154 | Texto do toast (layout e negrito) | `TAlphaColors.White` |
| `lib/windows/Conversa.Windows.Overlay.pas` | 107-120 | Ícone da bandeja desenhado no canvas | `TAlphaColors.Red/White/Null` |

### 6.3 O motor PSS (`src/pss/PascalStyleScript.pas`)

**Como funcionaria:**

- `TPascalStyleScript` guarda um JSON com `tema.cores` (nome → cor) e `schema` (id do componente → propriedade → valor).
  - O id é o **caminho do componente**, por exemplo `Login.rctFundo.lytCenter.rctUsuario`.
  - O valor pode citar um token: `@cores.fundo`.
- Cada form e frame se registra no construtor: `Conversa.FormularioBase.pas:318` e `Conversa.FrameBase.pas:40` (`RegisterObject(Self, GetPSSClassName)`).
- Ao aplicar, o motor percorre os filhos e anima cada cor até o valor do tema (`TAnimator.AnimateColor`, 0,25 s, linha 336).
- Só cobre `TBrush.Color`, `TStrokeBrush.Color/Kind` e `TTextSettings.FontColor/Font` (registro nas linhas 187-190).

**O que acontece hoje:**

| Passo | Onde | Efeito |
|---|---|---|
| `TPascalStyleScript.Start` | `Conversa.Inicializacoes.pas:37` | Cria a instância na partida, antes de `Application.Initialize`. |
| `Create` → `LoadDefault` | `PascalStyleScript.pas:183, 199-202` | **Lê** `.\tema\default.pss` (constante na linha 148). O diretório atual é a pasta do exe (`DefinirDiretorio`, `lib/windows/Conversa.Windows.Utils.pas:200-203`), então o arquivo lido é `bin/tema/default.pss`. |
| Arquivo ausente | `PascalStyleScript.pas:601-602` | `raise Exception.Create('Arquivo de tema não encontrado!')`. **Sem `bin/tema/default.pss` o app não inicia**, mesmo sem usar nada dele. |
| `RegisterObject` | `PascalStyleScript.pas:521-522` | `Result := Self; Exit;`: não registra nem aplica nada (desde `7327be8`, 2024-08-29). |
| `LoadFromFile` | `PascalStyleScript.pas:204-207` | Nunca é chamado. `claro.pss` e `escuro.pss` nunca são lidos. |
| `InternalApply` / `SaveDefault` | `PascalStyleScript.pas:422-433, 632-635` | Nunca rodam, porque só são alcançados por `LoadFromFile` e `RegisterObject`. Se rodassem, **regravariam** `default.pss` em `bin/tema`. |

### 6.4 Cores fixas que ignoram o PSS

Mesmo que o PSS fosse religado, estas cores continuariam fora dele:

- **Toda atribuição em `.pas`** (§6.2). O PSS só aplica na criação, e o código sobrescreve depois. Exemplos:
  - `src/chat/Conversa.Chat.Listagem.Item.pas:126-128`: seleção `$FFE3F1FF` / `White`;
  - `src/base/Conversa.FormularioBase.pas:343-355`: hover do fechar `Red/White/Black`;
  - `chat.mensagem.pas:101-102`: cores das bolhas.
- **Animações de hover** gravadas no `.fmx` (`TColorAnimation.StartValue/StopValue`: `Conversa.Chat.Listagem.Item.fmx:130-131`, `PopupMenu.Item.fmx:18-19`, `chat.editor.audio.fmx:176`, `Conversa.Loading.Pontos.frame.fmx:29,50,71`). O PSS não registra `TColorAnimation`.
- **`ShadowColor`** (`PopupMenu.fmx:32`), **atributos de texto** (`TTextAttribute` nas notificações e nos links) e **desenho em canvas** (bandeja, waveform).
- **Componentes sem `Name`**: o PSS pula filhos sem nome (linhas 410 e 564).

### 6.5 Defaults do FMX que contam como cor efetiva

- **`TShape` sem `Fill.Color` gravado** → `#E0E0E0`. Exemplos: campos do login, editor, barra inferior da chamada, separador de data, "ir para última", botões do menu lateral e avatar do participante (lista conferida na §2.1).
  - Stroke padrão `#000000` quando não há `Stroke.Kind = None` (por exemplo, `chat.ultima.fmx:5` `rtgUltima`).
- **`TText` sem `FontColor`** → `#000000`. É o texto das bolhas e de vários rótulos.
- **Controles com estilo da plataforma** (o app não tem `TStyleBook`): a cor do texto, a seleção, o cursor e a barra de rolagem vêm do estilo padrão do FMX no Windows.
  - `TEdit` com `StyleLookup = 'transparentedit'`: `Conversa.Login.fmx:30,58`, `Conversa.Configurar.Conexao.fmx:62`.
  - `TMemo mmMensagem`: o fundo do estilo é removido em `chat.editor.texto.pas:82-84`; o texto digitado fica com a cor do estilo.
  - `TListBox` com `'transparentlistboxstyle'` (×5) e `'scrollboxstyle'` (`ImageViewerFrame.fmx:17`).
  - Não foi verificado em execução (§9, pergunta 7).

### 6.6 Consequências

- Trocar uma cor de papel (por exemplo, a primária) exige editar dezenas de `.fmx` e `.pas`.
- Variantes quase iguais (§6.1) nasceram dessa dispersão.
- Um modo escuro é inviável sem antes centralizar: hoje teria que ser feito tela por tela.
- O PSS cria uma dependência de arquivo na partida (`default.pss`) sem entregar nada.

## 7. Proposta para centralizar

Vale para a evolução deste cliente ou para uma nova base FMX. **Nada disto está implementado.**

### 7.1 Unit de tokens `Conversa.Cores.pas`

- **Uma unit só** com todas as cores, nomeadas pelo **papel** (não pela cor): `BolhaPropria`, não `AzulClaro`.
- **Mesmos papéis do Android.** O Android tem `ConversaCores` + `MaterialTheme.colorScheme` (`core/ui/.../tema/Cores.kt`); aqui ficam em PascalCase (`bolhaPropria` → `BolhaPropria`). A correspondência completa está na §7.7.
- **Um record `TConversaCores`** e duas constantes tipadas:
  - `CoresClaro`: o visual atual, fiel à §4;
  - `CoresEscuro`: **proposta**, derivada de `escuro.pss` e do escuro do Android.
- **Acesso por função:** `Cores.ItemSelecionado`. Trocar de tema = `DefinirTema(TConversaTema.Escuro)`, que avisa as telas por `TMessageManager`.
- **Comentário de origem** em cada valor do claro (`arquivo:linha` da §4), para rastrear.

### 7.2 Tokens (claro atual e escuro proposto)

**Base.** No Android são papéis do Material 3.

| Token Delphi | Claro | Escuro (proposta) | Origem no FMX |
|---|---|---|---|
| `Primaria` | `#007DFF` | `#007DFF` | `chat.editor.fmx:53` |
| `SobrePrimaria` | `#FFFFFF` | `#FFFFFF` | `Conversa.Chat.Listagem.Item.fmx:109` |
| `Fundo` | `#F5F5F5` | `#323232` (`escuro.pss` `fundo`) | `Conversa.FormularioBase.fmx:7` |
| `Superficie` | `#FFFFFF` | `#3C3C3C` (`fundo_claro_1`) | `Conversa.Chat.Listagem.fmx:22` |
| `Topo` | `#F0F0F0` | `#323232` (proposta; ver §9, pergunta 16) | `Conversa.Chat.fmx:13` |
| `MenuLateral` | `#C8C8C8` | `#282828` (`fundo_escuro`) | `Conversa.Principal.fmx:13` |
| `TextoPrimario` | `#141414` | `#F0F0F0` | `Conversa.Chat.Listagem.Item.fmx:66` |
| `TextoSecundario` | `#646464` | `#B4B4B4` | `Conversa.Chat.Listagem.Item.fmx:85` |
| `TextoTitulo` | `#333333` | `#F0F0F0` | `Conversa.Chamada.Detalhe.fmx:63` |
| `Divisor` | `#DBDBDB` | `#464646` | `Novo.Grupo.fmx:191` |
| `Erro` | `#E53935` | `#EF5350` | `Conversa.Notificacao.Item.Chamada.fmx:170` |
| `SobreErro` | `#FFFFFF` | `#FFFFFF` | — |
| `TextoAvisoConexao` | `#410002` (proposta; o FMX usa branco) | `#FFDAD6` | `Conversa.Tela.Inicial.view.fmx:2471` |

**Tokens do app** (os de `ConversaCores` no Android). "Só no doc" = papel do `cores.md` do Android que não está em `Cores.kt`.

| Token Delphi | Claro | Escuro (proposta) | Origem no FMX |
|---|---|---|---|
| `BolhaPropria` | `#CFE7FF` | `#16406B` | `chat.mensagem.pas:101` |
| `BolhaOutro` | `#EDEDED` | `#3C3C3C` | `chat.mensagem.pas:102` |
| `TextoBolhaPropria` | `#000000` | `#F0F0F0` | default TText |
| `TextoBolhaOutro` | `#000000` | `#F0F0F0` | default TText |
| `HoraBolha` | `$80000000` (preto 50%) | `$99FFFFFF` | `chat.mensagem.fmx:50,53` |
| `StatusEntregue` (pendente e recebida) | `#808080` | `#9E9E9E` | `chat.mensagem.pas:147,156` |
| `StatusLida` | `#007DFF` | `#4DA3FF` | `chat.mensagem.pas:165` |
| `Link` | `#0000EE` | `#8AB4F8` | `chat.conteudo.texto.pas:172` |
| `LinkVisitado` (só no doc) | `#551A8B` | `#C58AF9` | `chat.conteudo.texto.pas:106` |
| `BadgeNaoLidas` | `#007DFF` | `#007DFF` | `Conversa.Chat.Listagem.Item.fmx:92` |
| `TextoBadge` | `#FFFFFF` | `#FFFFFF` | `Conversa.Chat.Listagem.Item.fmx:109` |
| `ItemSelecionado` | `#E3F1FF` | `#2B3A4A` | `Conversa.Chat.Listagem.Item.pas:126` |
| `ItemPressionado` | `#E6E6E6` | `#464646` | `Conversa.Chat.Listagem.Item.fmx:131` |
| `DivisorLista` | `$32000000` | `$33FFFFFF` | `Conversa.Chat.Listagem.fmx:2527` |
| `SeparadorNaoLidas` | `#B0C4DE` | `#3A4A5E` | `chat.separador.lidas.fmx:7` |
| `SeparadorData` | `#E0E0E0` | `#464646` | `chat.separador.data.fmx:5` (default) |
| `CampoEntrada` | `#E0E0E0` | `#464646` | `chat.editor.fmx:13`, login (default) |
| `TextoCampo` (placeholder) | `#545454` | `#DCDCDC` | `chat.editor.texto.fmx:161` |
| `IconeAcao` | `#007DFF` | `#007DFF` | editor (enviar/mic/emoji/anexo) |
| `IconeNeutro` (só no doc) | `#000000` | `#F0F0F0` | menu lateral, chamada |
| `IconeDiscreto` | `#808080` | `#9E9E9E` | `Conversa.Chat.fmx:170` |
| `AvatarFundo` | `#F5F5F5` | `#464646` | `crclFoto` |
| `AvatarLetra` | `#007DFF` | `#4DA3FF` | `Conversa.Chat.Listagem.Item.fmx:45` |
| `TextoTerciario` | `#9E9E9E` | `#8C8C8C` | `Conversa.Chamada.Listagem.Item.fmx:276` |
| `Digitando` (só no doc) | `#808080` | `#9E9E9E` | `Conversa.Chat.fmx:212` |
| `GravandoAudio` | `#FF0000` | `#FF5252` | `chat.editor.audio.pas:173` |
| `FundoBotaoGravacao` (só no doc) | `#B0C4DE` | `#3A4A5E` | `chat.editor.audio.fmx:31,95` |
| `ChamadaFundo` | `#F5F5F5` | `#282828` | form base (tela de chamada clara) |
| `ChamadaBarraInferior` | `#E0E0E0` | `#3C3C3C` | `Conversa.Chamada.view.fmx:16` |
| `ChamadaBotao` | `#FFFFFF` | `#464646` | `Conversa.Chamada.view.fmx:33` |
| `ChamadaIconeBotao` | `#000000` | `#F0F0F0` | `Conversa.Chamada.view.fmx:71` |
| `ChamadaEncerrar` | `#D44242` | `#D44242` | `Conversa.Chamada.view.fmx:295` |
| `ChamadaAtender` | `#008000` | `#43A047` | `Conversa.Chamada.view.fmx:348` |
| `ChamadaAlerta` (só no doc) | `#FF0000` | `#FF5252` | `Conversa.Chamada.view.fmx:164` |
| `ChamadaEmAndamento` | `#85FF85` | `#2E7D32` | `Conversa.Chamada.BarraTitulo.fmx:6` |
| `Waveform` | `#00D26A` | `#00D26A` | `Conversa.Chamada.Waveform.pas:45` |
| `ChamadaRealizada` | `#007DFF` | `#4DA3FF` | `Conversa.Chamada.Detalhe.pas:130` |
| `ChamadaRecebida` | `#00C853` | `#00C853` | `Conversa.Chamada.Detalhe.pas:135` |
| `ChamadaPerdida` | `#FF5252` | `#FF5252` | `Conversa.Chamada.Detalhe.pas:139` |
| `NotificacaoFundo` (só no doc) | `#007FFF` | `#007FFF` | `Conversa.Notificacao.Item.fmx:8` |
| `NotificacaoAvatar` (só no doc) | `#1B8DFF` | `#1B8DFF` | `Conversa.Notificacao.Item.fmx:100` |
| `NotificacaoHora` (só no doc) | `#ADD8E6` | `#ADD8E6` | `Conversa.Notificacao.Item.fmx:155` |
| `NotificacaoAvatarChamada` (só no doc) | `#4CAF50` | `#4CAF50` | `Conversa.Notificacao.Item.Chamada.fmx:93` |
| `BotaoRecusar` | `#E53935` | `#E53935` | `Conversa.Notificacao.Item.Chamada.fmx:170` |
| `BotaoAtender` | `#43A047` | `#43A047` | `Conversa.Notificacao.Item.Chamada.fmx:193` |
| `AvisoConexao` | `#F08080` | `#8C1D18` | `Conversa.Tela.Inicial.view.fmx:2471` |
| `SelecaoCheck` (só no doc) | `#00FF00` hoje → sugerido `#43A047` | `#66BB6A` | `Novo.Grupo.Usuario.Item.fmx:97` |
| `OverlayModal` | `$64000000` | `$64000000` | `Conversa.ModalView.fmx:7` |
| `FundoVisualizadorMidia` | `$C8000000` | `$C8000000` | `Conversa.Visualizador.Midia.fmx:5` |
| `FundoCamera` | `#000000` | `#000000` | o `claBlack` da §4 (não há câmera no FMX); a câmera do "+" (TODO 4.24, `forms/camera/camera.json`) |
| `Online` | `#43A047` (**provisório**, não existe no FMX) | `#43A047` | — (§9, pergunta 1) |
| `Ausente` | `#FFB300` (**provisório**, não existe no FMX; o do Android) | `#FFB300` | — (§9, pergunta 18; Android `Cores.kt` `ausente`) |

**Tokens só do desktop.** Não existem no Android (barra de título própria, popup, bandeja). A coluna "Sugestão" propõe reaproveitar um token existente quando a diferença é imperceptível ou pequena. Isso precisa de aprovação (§9, pergunta 15).

| Token Delphi | Claro (hoje) | Sugestão | Origem |
|---|---|---|---|
| `BarraTitulo` | `#C8C8C8` | mesmo valor de `MenuLateral` | `Conversa.FormularioBase.fmx:39,136`; `Conversa.Visualizador.Midia.fmx:173` |
| `IconeBarraTitulo` | `#000000` (X); `#FFFFFF` no hover do fechar | `IconeNeutro` / `SobreErro` | `Conversa.FormularioBase.pas:345-353` |
| `BotaoFecharHover` | `#FF0000` | manter (convenção de janela) | `Conversa.FormularioBase.pas:347`; `Conversa.Visualizador.Midia.pas:144` |
| `BotaoJanelaHover` | `$1AFFFFFF` (provável) | manter | `Conversa.FormularioBase.pas:364,379` |
| `PopupFundo` | `#FFFAFA` | `Superficie` (`#FFFFFF`) | `PopupMenu.Item.fmx:5` |
| `PopupItemHover` | `#FFFFFF → #F5F5F5` | `Superficie → Fundo` | `PopupMenu.Item.fmx:18-19` |
| `PopupBorda` / `BordaAvatar` | `#DCDCDC` | `Divisor` (`#DBDBDB`) | `PopupMenu.fmx:17`; `Conversa.Conteudo.fmx:41` |
| `Sombra` | `#000000` | manter | `PopupMenu.fmx:32` |
| `NomePainelConteudo` | `#696969` | `TextoSecundario` (`#646464`) | `Conversa.Conteudo.fmx:137` |
| `TextoSecundarioDetalhe` | `#666666` | `TextoSecundario` (`#646464`) | `Conversa.Chamada.Detalhe.fmx:74`; `Conversa.Sobre.fmx:37,47` |
| `RotuloDetalhe` | `#999999` | `TextoTerciario` (`#9E9E9E`) | `Conversa.Chamada.Detalhe.fmx:92` |
| `IconeIrUltima` | `#C0C0C0` | manter | `chat.ultima.fmx:24` |
| `IconeRemoverAnexo` | `#4B4B4B` | manter | `chat.anexo.item.fmx:111` |
| `BotaoSalvarHover` | `#E6F2FF` | `ItemSelecionado` (`#E3F1FF`) | `Conversa.Configurar.Conexao.pas:85` |
| `TextoBotaoLegado` | `#007FFF` | `Primaria` (`#007DFF`) | `Conversa.Configurar.Conexao.fmx:142` e outros |
| `LoadingPonto` | `#000000 ↔ #0000FF` (animação) | `IconeNeutro ↔ Primaria` | `Conversa.Loading.Pontos.frame.fmx:16,29` |
| `NotificacaoTipoChamada` | `#D3D3D3` | manter (ver contraste, §5) | `Conversa.Notificacao.Item.Chamada.fmx:142` |
| `BandejaContador` / `TextoBandeja` | `#FF0000` / `#FFFFFF` | manter | `lib/windows/Conversa.Windows.Overlay.pas:111,120` |

O escuro dos tokens só do desktop segue o token sugerido. Os marcados "manter" ficam iguais ou ainda precisam de definição.

### 7.3 Exemplo de unit (15 tokens)

Recorte com 15 dos tokens. A unit real tem todos os da §7.2, na mesma ordem nos dois temas: em Delphi, uma constante de record precisa listar os campos na ordem da declaração.

```pascal
unit Conversa.Cores;

{ Tokens de cor do Conversa. Fonte e regras: docs/design/cores.md.
  Mesmos papéis do Android (ConversaCores / MaterialTheme.colorScheme), em PascalCase.
  Nenhuma cor fora desta unit. }

interface

uses
  System.UITypes,
  System.Messaging;

type
  TConversaTema = (Claro, Escuro);

  TConversaCores = record
    Primaria: TAlphaColor;
    SobrePrimaria: TAlphaColor;
    Fundo: TAlphaColor;
    Superficie: TAlphaColor;
    Topo: TAlphaColor;
    TextoPrimario: TAlphaColor;
    TextoSecundario: TAlphaColor;
    BolhaPropria: TAlphaColor;
    BolhaOutro: TAlphaColor;
    HoraBolha: TAlphaColor;
    ItemSelecionado: TAlphaColor;
    ItemPressionado: TAlphaColor;
    CampoEntrada: TAlphaColor;
    ChamadaEncerrar: TAlphaColor;
    Online: TAlphaColor;
  end;

  /// Enviada por DefinirTema; as telas reaplicam as cores.
  TMensagemTemaAlterado = class(TMessage);

const
  CoresClaro: TConversaCores = (
    Primaria:        $FF007DFF; // chat.editor.fmx:53
    SobrePrimaria:   $FFFFFFFF; // claWhite sobre a primária
    Fundo:           $FFF5F5F5; // claWhitesmoke, Conversa.FormularioBase.fmx:7
    Superficie:      $FFFFFFFF; // Conversa.Chat.Listagem.fmx:22
    Topo:            $FFF0F0F0; // Conversa.Chat.fmx:13
    TextoPrimario:   $FF141414; // Conversa.Chat.Listagem.Item.fmx:66
    TextoSecundario: $FF646464; // Conversa.Chat.Listagem.Item.fmx:85
    BolhaPropria:    $FFCFE7FF; // chat.mensagem.pas:101
    BolhaOutro:      $FFEDEDED; // chat.mensagem.pas:102
    HoraBolha:       $80000000; // txtHora: preto com Opacity 0,5
    ItemSelecionado: $FFE3F1FF; // Conversa.Chat.Listagem.Item.pas:126
    ItemPressionado: $FFE6E6E6; // Conversa.Chat.Listagem.Item.fmx:131
    CampoEntrada:    $FFE0E0E0; // default de TShape (login, editor)
    ChamadaEncerrar: $FFD44242; // Conversa.Chamada.view.fmx:295
    Online:          $FF43A047  // PROVISÓRIO: não existe no FMX (§9, pergunta 1)
  );

  // PROPOSTA: o FMX não tem modo escuro (base: bin/tema/escuro.pss)
  CoresEscuro: TConversaCores = (
    Primaria:        $FF007DFF;
    SobrePrimaria:   $FFFFFFFF;
    Fundo:           $FF323232; // escuro.pss "fundo"
    Superficie:      $FF3C3C3C; // escuro.pss "fundo_claro_1"
    Topo:            $FF323232;
    TextoPrimario:   $FFF0F0F0;
    TextoSecundario: $FFB4B4B4;
    BolhaPropria:    $FF16406B;
    BolhaOutro:      $FF3C3C3C;
    HoraBolha:       $99FFFFFF;
    ItemSelecionado: $FF2B3A4A;
    ItemPressionado: $FF464646;
    CampoEntrada:    $FF464646;
    ChamadaEncerrar: $FFD44242;
    Online:          $FF43A047
  );

/// Cores do tema em uso.
function Cores: TConversaCores;
function TemaAtual: TConversaTema;
/// Troca o tema e avisa as telas (TMensagemTemaAlterado).
procedure DefinirTema(const Tema: TConversaTema);

implementation

var
  FTema: TConversaTema = TConversaTema.Claro;

function Cores: TConversaCores;
begin
  if FTema = TConversaTema.Escuro then
    Result := CoresEscuro
  else
    Result := CoresClaro;
end;

function TemaAtual: TConversaTema;
begin
  Result := FTema;
end;

procedure DefinirTema(const Tema: TConversaTema);
begin
  if Tema = FTema then
    Exit;
  FTema := Tema;
  TMessageManager.DefaultManager.SendMessage(nil, TMensagemTemaAlterado.Create);
end;

end.
```

Uso, no lugar das cores fixas de hoje:

```pascal
// Conversa.Chat.Listagem.Item.pas:125-128 (hoje: $FFE3F1FF / TAlphaColors.White)
if Value then
  rctFundo.Fill.Color := Cores.ItemSelecionado
else
  rctFundo.Fill.Color := Cores.Superficie;

// chat.mensagem.pas:98-104 (hoje: $FFCFE7FF / $FFEDEDED)
case Value of
  TLado.Direito:  Result := Cores.BolhaPropria;
  TLado.Esquerdo: Result := Cores.BolhaOutro;
end;
```

### 7.4 Como aplicar nas telas

| Caminho | Cobre | Limites |
|---|---|---|
| **Por código (recomendado)** — `procedure AplicarCores; virtual;` em `TFormularioBase` e `TFrameBase`, chamado no construtor (no lugar do `RegisterObject` do PSS, `FormularioBase.pas:318` e `FrameBase.pas:40`) e ao receber `TMensagemTemaAlterado`. Cada tela atribui `Fill.Color`, `Stroke.Color`, `FontColor` e os `StartValue/StopValue` das `TColorAnimation` a partir de `Cores`. | Tudo: shapes, textos, animações, canvas, atributos de texto. | Código repetitivo por tela, mas explícito, com verificação do compilador e sem RTTI. |
| **Marcação no `.fmx` + aplicador genérico** (variante do anterior): no `TagString` do componente (hoje não usado no app), escrever o papel, por exemplo `Fill=Superficie;Stroke=Divisor`. Um `AplicarCoresPorMarcacao(Raiz)` percorre os filhos e resolve o nome do token por RTTI do record. | Shapes e textos sem escrever código por tela. | Erro de digitação só aparece em execução (validar com um teste que percorre os forms); animações e canvas continuam por código. |
| **`TStyleBook`** (estilo FMX) | Controles com estilo: `TEdit`, `TMemo`, `TListBox`, barra de rolagem, seleção, cursor (§6.5). | **Não cobre `TRectangle`, `TCircle`, `TPath` e `TText`**, que não têm `StyleLookup` e são a maior parte do visual deste app. Usar só para os controles nativos, com as cores dos tokens. |
| **Religar o PSS** | Em tese, tudo que é `TBrush`, `TStrokeBrush` e `TTextSettings`. | Ids por caminho de componente (quebram ao renomear), anima toda cor ao aplicar, regrava `default.pss` em `bin`, não cobre `.pas`, animações e canvas (§6.4). **Não recomendado.** Decidir se remove (§9, pergunta 13). |

Ordem sugerida de migração:

1. Criar `Conversa.Cores.pas` com todos os tokens da §7.2 (claro = valores atuais; nada muda na tela).
2. Trocar as 44 linhas de `.pas` (§6.2) por `Cores.Xxx`.
3. Tela por tela, mover as cores do `.fmx` para `AplicarCores` (ou para a marcação). O valor no `.fmx` fica só como prévia do designer, igual ao token claro.
4. Criar o `TStyleBook` dos controles nativos com os tokens.
5. Só então ligar o escuro (`DefinirTema`), depois de aprovado (§9, pergunta 9).

### 7.5 Tema escuro

- **Claro** = o visual atual, sem mudança.
- **Escuro** = proposta do Android (`conversa-android-kotlin/docs/design/cores.md` §6.2 e `core/ui/.../tema/Cores.kt`, `EsquemaEscuro` e `ConversaCoresEscuro`). Valores na coluna "Escuro" da §7.2.
- Do FMX vêm só `#323232`, `#3C3C3C`, `#282828` e `#007FFF` (`escuro.pss`). O resto é proposta.
- No Android o escuro existe no código, mas está **desligado** (`ConversaTema(escuro = false)`). No FMX, ligar só depois da aprovação e da migração (§7.4).

### 7.6 Destaque de código, Markdown e outros papéis derivados

O FMX não tem blocos de código, Markdown nem Mermaid (§4.4). O Android criou esses papéis **sem cor nova**, reaproveitando tokens. Se o FMX ganhar essas funções, deve usar os **mesmos tokens**.

**Destaque de código** (Android: `feature/chat/.../BlocoCodigo.kt`, `textoDestacado`):

| Papel | Token Delphi | Claro | Escuro (proposta) |
|---|---|---|---|
| Palavra-chave, tag de XML/HTML | `Primaria` | `#007DFF` | `#007DFF` (*) |
| Texto entre aspas | `ChamadaAtender` | `#008000` | `#43A047` |
| Comentário (itálico) | `TextoTerciario` | `#9E9E9E` | `#8C8C8C` |
| Número | `ChamadaEncerrar` | `#D44242` | `#D44242` |
| Atributo de XML/HTML | `Link` | `#0000EE` | `#8AB4F8` |
| Cabeçalho do bloco ("js", "Copiar") | fundo `CampoEntrada`, linguagem `TextoTerciario`, "Copiar" `IconeAcao`, "Copiado!" `ChamadaAtender` | — | — |

(*) O `cores.md` do Android dá `#4DA3FF` para a palavra-chave no escuro. Mas o código usa `colorScheme.primary`, que no escuro é `#007DFF`. Aqui vale o código. Ver §9, pergunta 12.

**Markdown formatado** (Android: `coresDoMarkdown`):

| Papel | Token Delphi |
|---|---|
| Texto | `TextoPrimario` |
| Fundo do código e da tabela | `CampoEntrada` |
| Divisórias; fundo do "Visualizar"/"Código" | `DivisorLista` |
| Link | `Primaria` |
| Alertas do GitHub | nota `Primaria`; dica `ChamadaAtender`; importante `Link`; aviso `AvisoConexao`; cuidado `ChamadaEncerrar` |

**Mermaid** (Android: `DiagramaMermaid.kt:86-106`, `themeVariables`):

| Variável | Token Delphi |
|---|---|
| `background`, `tertiaryColor` | `Superficie` |
| `primaryColor`, `noteBkgColor` | `CampoEntrada` |
| `primaryTextColor`, `textColor`, `noteTextColor` | `TextoPrimario` |
| `primaryBorderColor` | `Primaria` |
| `secondaryColor` | `DivisorLista` |
| `lineColor` | `TextoTerciario` |

**Outros papéis derivados no Android** (sem cor nova; registrados em `conversa-android-kotlin/docs/historico/`):

| Papel | Token |
|---|---|
| Botões da chamada desligados (mic/câmera) e faixa "Reconectando…" | `ChamadaEncerrar`, com ícone/texto branco |
| Faixa da chamada minimizada | `ChamadaAtender` |
| Contorno de quem está falando | `ChamadaEmAndamento` |
| Ponteiros na tela compartilhada (`id % 5`) | `ChamadaPerdida`, `Primaria`, `ChamadaRecebida`, `AvisoConexao`, `Link` |
| Seta do histórico realizada / recebida / perdida; nome da perdida | `ChamadaRealizada` / `ChamadaRecebida` / `ChamadaPerdida` |
| Resumo de chamada na conversa: encerrada / falhou | `ChamadaRecebida` / `ChamadaPerdida` |
| Áudio "não ouvido" | `Waveform` |
| Selo de mensagem agendada | `CampoEntrada` (fundo) + `IconeAcao` (texto e ícone) |
| Enquete (marcadores e barra) | `Primaria` (fundo da barra = primária com transparência) |

### 7.7 Correspondência com o Android

Para os dois clientes ficarem iguais. No Android, os tokens do app são lidos com `ConversaTema.cores.xxx` (ou `LocalConversaCores.current.xxx`) e os do Material com `MaterialTheme.colorScheme.xxx`. "Só no doc" = o papel está no `cores.md` do Android, mas não em `Cores.kt`.

| Papel | Android | Delphi (`Cores.`) |
|---|---|---|
| Primária / marca | `colorScheme.primary` | `Primaria` |
| Texto e ícone sobre a primária | `colorScheme.onPrimary` | `SobrePrimaria` |
| Fundo das telas | `colorScheme.background` | `Fundo` |
| Superfície (lista, cards, diálogos) | `colorScheme.surface` | `Superficie` |
| Cabeçalho da conversa | `colorScheme.surfaceContainer` (escuro sem valor próprio) | `Topo` |
| Menu lateral / rail | `colorScheme.surfaceContainerHighest` (doc: `menuLateral`) | `MenuLateral` |
| Texto primário | `colorScheme.onSurface` (doc: `textoPrimario`) | `TextoPrimario` |
| Texto secundário | `colorScheme.onSurfaceVariant` (doc: `textoSecundario`) | `TextoSecundario` |
| Título (Detalhe, Sobre) | só no doc: `textoTitulo` | `TextoTitulo` |
| Divisor | `colorScheme.outlineVariant` (doc: `divisor`) | `Divisor` |
| Erro | `colorScheme.error` | `Erro` |
| Texto sobre erro | `colorScheme.onError` | `SobreErro` |
| Texto da faixa "sem conexão" | `colorScheme.onErrorContainer` | `TextoAvisoConexao` |
| Verde de apoio | `colorScheme.tertiary` (= `#43A047`) | `BotaoAtender` |
| Bolha própria | `ConversaCores.bolhaPropria` (= `primaryContainer`) | `BolhaPropria` |
| Bolha do outro | `ConversaCores.bolhaOutro` | `BolhaOutro` |
| Texto da bolha própria / do outro | `ConversaCores.textoBolhaPropria` / `.textoBolhaOutro` | `TextoBolhaPropria` / `TextoBolhaOutro` |
| Hora na bolha | `ConversaCores.horaBolha` | `HoraBolha` |
| Status pendente/entregue | `ConversaCores.statusEntregue` | `StatusEntregue` |
| Status lida | `ConversaCores.statusLida` | `StatusLida` |
| Link / visitado | `ConversaCores.link` / só no doc: `linkVisitado` | `Link` / `LinkVisitado` |
| Badge de não lidas / texto | `ConversaCores.badgeNaoLidas` / `.textoBadge` | `BadgeNaoLidas` / `TextoBadge` |
| Item selecionado | `ConversaCores.itemSelecionado` (= `secondaryContainer`) | `ItemSelecionado` |
| Item pressionado (hover) | `ConversaCores.itemPressionado` | `ItemPressionado` |
| Divisor lista/conversa | `ConversaCores.divisorLista` | `DivisorLista` |
| Separador "não lidas" / de data | `ConversaCores.separadorNaoLidas` / `.separadorData` | `SeparadorNaoLidas` / `SeparadorData` |
| Campo de entrada | `ConversaCores.campoEntrada` (= `surfaceContainerHigh`) | `CampoEntrada` |
| Placeholder do campo | `ConversaCores.textoCampo` | `TextoCampo` |
| Ícone de ação / neutro / discreto | `ConversaCores.iconeAcao` / só no doc: `iconeNeutro` / `ConversaCores.iconeDiscreto` | `IconeAcao` / `IconeNeutro` / `IconeDiscreto` |
| Avatar: fundo / letra | `ConversaCores.avatarFundo` / `.avatarLetra` | `AvatarFundo` / `AvatarLetra` |
| Texto terciário | `ConversaCores.textoTerciario` | `TextoTerciario` |
| "Digitando…" | só no doc: `digitando` | `Digitando` |
| Gravando áudio / fundo dos botões de gravação | `ConversaCores.gravandoAudio` / só no doc: `fundoBotaoGravacao` | `GravandoAudio` / `FundoBotaoGravacao` |
| Chamada: fundo / barra inferior | `ConversaCores.chamadaFundo` / `.chamadaBarraInferior` | `ChamadaFundo` / `ChamadaBarraInferior` |
| Chamada: botão / ícone do botão | `ConversaCores.chamadaBotao` / `.chamadaIconeBotao` | `ChamadaBotao` / `ChamadaIconeBotao` |
| Encerrar / atender (tela de chamada) | `ConversaCores.chamadaEncerrar` / `.chamadaAtender` | `ChamadaEncerrar` / `ChamadaAtender` |
| Alerta de mic/vídeo | só no doc: `chamadaAlerta` | `ChamadaAlerta` |
| Em chamada (faixa) | `ConversaCores.chamadaEmAndamento` | `ChamadaEmAndamento` |
| Waveform | `ConversaCores.waveform` | `Waveform` |
| Histórico: realizada / recebida / perdida | `ConversaCores.chamadaRealizada` / `.chamadaRecebida` / `.chamadaPerdida` | `ChamadaRealizada` / `ChamadaRecebida` / `ChamadaPerdida` |
| Toast: fundo / avatar / hora / avatar de chamada | só no doc: `notificacaoFundo` / `notificacaoAvatar` / `notificacaoHora` / `notificacaoAvatarChamada` | `NotificacaoFundo` / `NotificacaoAvatar` / `NotificacaoHora` / `NotificacaoAvatarChamada` |
| Recusar / atender (toast) | `ConversaCores.botaoRecusar` / `.botaoAtender` | `BotaoRecusar` / `BotaoAtender` |
| Faixa "sem conexão" | `ConversaCores.avisoConexao` (= `errorContainer`) | `AvisoConexao` |
| Check de seleção | só no doc: `selecaoCheck` | `SelecaoCheck` |
| Scrim de modal | `ConversaCores.overlayModal` | `OverlayModal` |
| Fundo do visualizador de mídia | `ConversaCores.fundoVisualizadorMidia` | `FundoVisualizadorMidia` |
| Online | `ConversaCores.online` (provisório) | `Online` |
| Ausente | `ConversaCores.ausente` (provisório) | `Ausente` |
| Barra de título, popup, bandeja, hovers de janela | — (só desktop) | ver "Tokens só do desktop" (§7.2) |

### 7.8 Paleta do projeto Iron (`app/Conversa.ironproj`, desde 2026-11-09)

O protótipo P1 da Etapa 0 levou os tokens da §7.2 para o `colors` do projeto Iron (registro `docs/historico/2026-11-09-08-prototipo-p1-app-iron.md`):

- **Nome:** o token em `snake_case`, sem o "Token Delphi" (`BolhaPropria` → `bolha_propria`, `HoraBolha` → `hora_bolha`).
- **Valor:** `{"light": "#…", "dark": "#…"}` com as colunas "Claro" e "Escuro (proposta)"; um valor só quando os dois são iguais (`primaria`, `waveform`…).
- **Alfa:** o `$AARRGGBB` do Delphi vira `#RRGGBBAA` (`HoraBolha` `$80000000` → `#00000080`; `DivisorLista` `$32000000` → `#00000032`; `OverlayModal` `$64000000` → `#00000064`).
- **Entraram:** todos os tokens das tabelas "Base" e "Tokens do app" da §7.2 (53), **menos** os "só no doc", que entram quando uma tela precisar deles. Os "Tokens só do desktop" ficam de fora até a decisão da §9, pergunta 15.
- **Cores do tema do Iron apontando para a paleta:** `background` → `fundo`, `surface` → `superficie`, `text` → `texto_primario`, `text_muted` → `texto_secundario`, `border` → `divisor`, `primary` → `primaria`, `on_primary` → `sobre_primaria`, `danger` → `erro`, `on_danger` → `sobre_erro`, `presence_online` → `online`. Assim os controles do Iron usam a paleta sem cor solta nos forms.
- **Acrescentados em 2026-11-09 (TODO 1.6):**
  - o token `ausente` (`#FFB300`, da tabela "Tokens do app");
  - o papel `presence_away` → `ausente` (a bolinha de "ausente" do avatar);
  - o papel `danger_soft` → `{"light": "erro/10", "dark": "erro/16"}`: o fundo da faixa de erro (`Banner` na variante `danger`). É o `erro` com transparência, sem cor nova (como os papéis derivados da §7.6), na mesma proporção do tema do Iron (10 % no claro, 16 % no escuro).
- **Acrescentado em 2026-11-10 (TODO 2.5):** o papel `success_soft` → `{"light": "online/10", "dark": "online/16"}`, o fundo do aviso de sucesso ("Conta criada com sucesso!" no login, o `success-50` do web). É o verde de apoio (`online`, `#43A047`) com transparência, sem cor nova, na proporção do `danger_soft`. O texto do aviso fica no `texto_primario`: o verde sobre o próprio fundo dá cerca de 3,1:1, abaixo dos 4,5:1 do texto pequeno.
- **Acrescentado em 2026-11-13 (TODO 2.15):** o papel `presence_offline` → `icone_discreto`. É a bolinha cinza do "offline" no avatar da barra (PRE-02): só o próprio avatar mostra o offline, como o `bg-surface-400` do web (`IndicadorPresenca.vue`, `com-offline`). É o mesmo cinza que o `AvatarConversa` já usava para o offline, sem cor nova.
- **Usados em 2026-11-13 (TODO 2.18):** o `aviso_conexao` e o `texto_aviso_conexao` na faixa "sem conexão em tempo real" (o `pnlSemTempoReal` do `principal.json`): o fundo, o ícone, o texto e o botão "Tentar agora" (o estilo `Button.faixa` do tema, contornado no `texto_aviso_conexao`, com o `superficie` no *hover*). O texto escuro da proposta da §7.2 no lugar do branco do FMX, que reprova no contraste (2,6:1, §7.3). Sem cor nova.
- **Usados em 2026-11-13 (TODO 3.6):** a bolha da mensagem oculta, nos estilos `Panel.bolha_oculta_outro` e `Panel.bolha_oculta_propria` do tema (`app/themes/conversa-claro.json`): o fundo da bolha de cada lado (`bolha_outro`, `bolha_propria`), a borda tracejada de 1 px (`icone_discreto` na do outro, como o `border-surface-400` do web; `primaria` na própria, no lugar do `border-primary-300`), a de 2 px em `primaria` com o foco, e o ícone e os textos em `texto_terciario` (o `textoTerciario` do Kotlin). O web pinta o fundo translúcido (`bg-recebida/60`, `bg-enviada/50`); aqui fica o fundo cheio, como no Kotlin. Sem cor nova.
- **Usados em 2026-11-13 (TODO 3.7):** a bolha de chamada, nos estilos do tema: o ícone (`Icon.chamada*`) em `chamada_recebida` na encerrada, `chamada_perdida` na recusada ou perdida e `icone_discreto` nas outras; o círculo atrás dele (`Panel.icone_chamada*`) na mesma cor com 15% (`chamada_recebida/15`, `chamada_perdida/15`, `icone_discreto/15`, o `corIcone.copy(alpha = 0.15f)` do Kotlin); o nome com a duração (`Label.detalhe_chamada*`) em `hora_bolha`, ou em `chamada_perdida` quando falhou. As mesmas cores dos dois lados, como no Kotlin (o web troca os tons na bolha própria, sobre o degradê). Os 15% são derivados pelo `/NN` da paleta; sem cor nova.
- **Usados em 2026-11-13 (TODO 3.8):** o separador de dia (o `pnlDia` do `chat.json`) numa pílula em `separador_data`, a mesma da pílula das anteriores (3.3) e o `separadorData` do Kotlin, com o rótulo em `texto_secundario`; o nome de quem mandou, no grupo (`lblRemetente`), em `primaria`; a hora de cada bolha em `hora_bolha`, nos dois lados, como no Kotlin. Sem cor nova.
- **Usados em 2026-11-13 (TODO 3.20):** a bolha só de emojis (os `pnlEmoji*` do `chat.json`) fica sem fundo (`transparent`), como no web. A hora vai numa pílula com o fundo da bolha do lado (`bolha_outro`, `bolha_propria`; o `bg-recebida` e o `bg-enviada` do web, sem o degradê da enviada), com o texto em `hora_bolha`. O emoji em `texto_primario` (só a forma de texto, sem cor própria, usa a cor). Sem cor nova.
- **Usados em 2026-11-14 (TODO 3.21):** o painel "Pastas" (`forms/pastas/pastas.json`) no `superficie`, com os divisores em `divisor`/`divisor_lista`, o título em `texto_titulo`, o nome em `texto_primario`, o número e o ícone de pessoas em `texto_secundario`. A linha (`Panel.linha_pasta`) e os itens do menu da pasta (`Button.item_menu`, `Panel.item_menu`) acendem em `item_pressionado` no *hover*; o foco da linha e do item é a borda de 2 px em `primaria`; o "Excluir" (`Button.item_menu_perigo`) em `erro`; o botão "Pastas de mensagens" do chat, marcado com o painel aberto, em `item_pressionado` com o ícone em `texto_titulo` (o `checked` do `Button.acao_do_chat`). **A cor da pasta é dado do servidor, não do tema** (o campo `cor`, até 20 caracteres): as oito do web ficam em `conversa_modelo::pasta::CORES_PASTA` (`""`, `#ef4444`, `#f59e0b`, `#22c55e`, `#06b6d4`, `#3b82f6`, `#a855f7`, `#ec4899`, as do Tailwind que o `PainelPastas.vue` usa) e o código as aplica no ícone da pasta e nas bolinhas do menu (`Panel.cor_pasta`); a vazia, ou fora de `#rrggbb`, é a `primaria`. O anel da cor atual em `texto_secundario` (o `ring-surface-600` do web). Sem cor nova na paleta.
- **Usados em 2026-11-14 (TODO 3.22):** as bolinhas das pastas nas bolhas (`Panel.marca_pasta`, em `primaria`) levam a cor da pasta mais clara: 70% na minha, atrás do status, e 80% na de outra pessoa (a cor da pasta como `#RRGGBBAA`, IR-48; a vazia, `primaria/70` e `primaria/80`). A pasta aberta (`forms/pasta_aberta/pasta_aberta.json`): o topo em `superficie` com o divisor em `divisor` e `divisor_lista`, o "Voltar ao chat" (`Button.voltar_ao_chat`) em `primaria` com o *hover* em `item_pressionado`, o ícone na cor da pasta, o nome em `texto_titulo` e a contagem em `texto_secundario`; a lista no `fundo`, com as bolhas, a hora e o separador de dia do chat; a mensagem selecionada (`Panel.mensagem_da_pasta_selecionada`) em `primaria/25` com a borda em `primaria/60` (o `bg-primary-500/25 ring-primary-500/60` do web); a pílula da seleção (`Panel.pilula_da_selecao`) em `superficie` com a borda em `divisor` e a sombra do tema, o "Tirar da pasta" (`Button.tirar_da_pasta`) em `erro`; a linha da pasta aberta no painel (`Panel.linha_pasta_aberta`) em `item_pressionado`. Sem cor nova.
- **Usados em 2026-11-14 (TODO 3.23):** as sugestões da IA, no pé do painel "Pastas" (`pnlSugestoes` do `forms/pastas/pastas.json`):
  - o divisor em `divisor` e o título "Sugestões da IA" em `texto_secundario`;
  - o "Sugerir pastas" (`Button.sugerir_pastas`) em `texto_primario`, com a borda em `divisor` e o *hover* em `item_pressionado`;
  - o texto do estado em `texto_secundario`, ou em `erro` quando a análise falha;
  - o cartão de cada sugestão (`Panel.sugestao_pasta`) em `campo_entrada`. O autor e o nome da pasta em `texto_titulo`, o texto em `texto_primario`;
  - o ícone da pasta na cor dela (dado do servidor, como na 3.21; a vazia é a `primaria`);
  - o ✓ (`Button.aceitar_sugestao`) em `online`, um ícone (gráfico, contraste perto de 3:1, o mínimo para gráfico), e o ✕ (`Button.ignorar_sugestao`) em `texto_secundario`, os dois com o *hover* em `item_pressionado`;
  - o "Aceitar todas" (`Button.aceitar_todas`) em `primaria` com o texto em `sobre_primaria`, e o *hover* e o clique em `primaria/85` e `primaria/70`.

  Sem cor nova.
- **Usados em 2026-11-15 (TODO 4.14):** a camada de soltar arquivos sobre a conversa (`forms/chat/soltar_arquivos.json`):
  - o fundo em `primaria/20` (o `bg-primary-500/20` do web);
  - o cartão (`Panel.camada_soltar`) em `superficie`, com a borda tracejada de 2 px em `primaria` e a sombra `lg` do tema;
  - o círculo do ícone (`Panel.icone_soltar`) em `primaria/10`, com a nuvem em `primaria`;
  - o texto "Solte para enviar o arquivo" em `texto_titulo`.

  Sem cor nova.
- **Usados em 2026-11-15 (TODO 4.18):** o visualizador de PDF (`forms/visualizador_pdf/visualizador_pdf.json`):
  - o fundo em `fundo_visualizador_midia` (o `#000000C8` do visualizador de mídia do FMX; o web usa `bg-black/85`), à mostra enquanto o PDF carrega e quando ele não abre;
  - a barra de cima em `menu_lateral`, a barra de título do visualizador do FMX (§6.2, `Conversa.Visualizador.Midia.pas`; o web e o Kotlin a pintam escura). O nome, a página e os botões em `texto_titulo` (cerca de 7,5:1 sobre o `menu_lateral`), nos estilos `Button.barra_do_visualizador` (redondo) e `Button.zoom_do_visualizador` (o número do zoom), com o *hover* em `item_pressionado`;
  - a pílula do "Carregando PDF..." e do erro (`Panel.estado_do_visualizador`) em `superficie`, com a sombra `md` e o texto em `texto_primario` (o web escreve em branco translúcido sobre o fundo escuro).

  As páginas, o cinza atrás delas e a pílula da página no canto são desenhados pelo `DocViewer` do Aylis, com cores dele, fora do tema (IR-51; registro `2026-11-15-09`). Sem cor nova.
- **Usados em 2026-11-15 (TODO 4.8):** o player de áudio nas bolhas (`lytAudioOutro` e `lytAudioPropria` do `chat.json`): o "Ouvir"/"Pausar" (`Button.tocar_audio`) em `texto_secundario`, com o *hover* em `item_pressionado` e o ícone em `texto_titulo`; o do áudio de outra pessoa ainda não ouvido (`Button.tocar_audio_nao_ouvido`) em `waveform` (o verde do `text-success-500` do web; o `waveform` do Kotlin); a roda do download em `primaria`; o nome do arquivo, o tempo e a hora em `hora_bolha`; a barra (o `Waveform` com `seek_bar`) nos papéis do tema (`text` e `primary`, a `primaria` tocando). Sem cor nova.
- **Usados em 2026-11-15 (TODO 4.13):** a transcrição embaixo do áudio (`lytTranscricaoOutro` e `lytTranscricaoPropria` do `chat.json`): o texto na cor do texto da bolha do lado (`texto_bolha_outro`, `texto_bolha_propria`); "Transcrevendo..." e o erro em `hora_bolha`, com a roda em `primaria`; o "Transcrever" (`Button.transcrever`), sublinhado como no web e no Kotlin, em `texto_secundario`, com o *hover* e o pressionado em `texto_titulo` e o desligado em `texto_secundario/50`. Sem cor nova.
- **Usados em 2026-11-15 (TODO 4.19):** a onda do áudio com a `intensidade` (o `Waveform` sem o `seek_bar`, nas duas bolhas): as barras nos papéis do tema do `Waveform` do Aylis, a parte tocada em `primary` (a `primaria`) e o resto no `text_muted` a 45%. O web pinta a da minha bolha com as cores da bolha enviada; o `Waveform` não tem estilo por bolha. Sem cor nova.
- **Usados em 2026-11-15 (TODO 4.11):** o vídeo na bolha e o visualizador de vídeo (`forms/visualizador_video/visualizador_video.json`):
  - o "play" redondo por cima do primeiro quadro (`Panel.play_do_video`, os `pnlPlayFoto*` do `chat.json`) em `overlay_modal` (o preto translúcido; o web usa `bg-black/60`, `PlayerVideo.vue`), 56 × 56 como o `h-14 w-14` do web, com o triângulo em `sobre_primaria` (branco); sem o quadro, o fundo da foto é o da imagem que carrega;
  - o visualizador com as cores do de PDF: o fundo em `fundo_visualizador_midia`, as barras de cima e de baixo em `menu_lateral`, os botões em `Button.barra_do_visualizador`, o tempo em `texto_titulo` e a pílula do "Carregando vídeo" e dos avisos em `Panel.estado_do_visualizador`;
  - a posição (o `TrackBar`) nos papéis do tema (`primary`, a `primaria`).

  Sem cor nova.
- **Usados em 2026-11-15 (TODO 4.22):** a mídia que espera o clique (os `lblClique*` do `chat.json`, por cima da foto da bolha): o "Clique para abrir" e o "Clique para carregar" em `texto_secundario` (o `text-surface-500` do web), logo abaixo do ícone do meio, que fica no `icone_discreto` da foto que carrega (a imagem e a câmera de vídeo, o `text-surface-400` do web). O fundo é o da foto (o da bolha). O web pinta o vídeo bloqueado de preto (`bg-black/80`); aqui ele fica como a imagem, no fundo da bolha. Sem cor nova.
- **Acrescentado e usados em 2026-11-15 (TODO 4.24):** a câmera do "+" (`forms/camera/camera.json`):
  - o token `fundo_camera` (`#000000`, o `claBlack` da §4; o `bg-black` do `CameraModal.vue` do web, que cobre a tela). O `fundo_visualizador_midia` (`#000000C8`) deixava a conversa à mostra atrás do visor; aqui o fundo é opaco, no form, no visor (`CameraView`) e atrás da prévia;
  - o título, o "Fechar", o "Trocar de câmera", o "Refazer", a dica e o aviso de erro em `sobre_primaria` (o branco), a dica a 60% (o `text-white/60` do web); os botões no estilo `Button.visualizador` do visualizador de imagens;
  - o obturador (`Button.obturador`) em `sobre_primaria`, com a borda de 4 px em `sobre_primaria/40` (o web faz um anel branco de 4 px com o círculo branco dentro; o `Button` tem uma borda só, e a translúcida separa o anel do miolo), 85% no *hover*, 70% pressionado e 40% de opacidade enquanto a câmera não está pronta;
  - o "Enviar" da prévia (`Button.enviar_da_camera`) em `primaria`, redondo;
  - a legenda (`Edit.legenda_da_camera`) em `sobre_primaria/15` com o texto em `sobre_primaria` (o `bg-white/15 text-white` do web), 20% com o foco, sem o sublinhado do Windows 11.
- **Usados em 2026-11-15 (TODO 4.25):** o visualizador do Office (`forms/visualizador_office/visualizador_office.json`), com as cores do de PDF: o fundo em `fundo_visualizador_midia`, a barra de cima em `menu_lateral` com o nome em `texto_titulo` e os botões em `Button.barra_do_visualizador`, e a pílula do "Preparando o documento..." e do erro em `Panel.estado_do_visualizador`. A planilha (a grade, o cabeçalho das colunas e as abas) e o texto são desenhados pelo `DocViewer` do Aylis nos papéis do tema (o `surface` do fundo, o `border` da grade, o `background` do cabeçalho e da barra das abas, o `text_muted` das letras e dos números das linhas e o `primary` da aba escolhida), sem as cores escritas no código da IR-51 (que são só do PDF). Sem cor nova.
- **Usados em 2026-11-15 (TODO 7.2 e 7.3):** o menu da mensagem e as reações (`chat.json`). O botão de ações (`Button.acoes_da_mensagem`, a seta) em `item_pressionado/60` com a seta em `texto_secundario`, e no *hover* em `item_pressionado` com a seta em `texto_titulo`; os menus (`Popover`) nos papéis do tema; os emojis do menu e da barra (`Button.emoji_do_menu`) com o *hover* em `item_pressionado` e o marcado (eu reagi) em `primaria/20`; o "Mais emojis" (`Button.mais_emojis`) em `texto_terciario`; o "Ocultar" em `erro` (o `Button.item_menu_perigo` da 3.21). Os chips das reações (`Button.reacao`) no `campo_entrada` com a borda `divisor` e o texto `texto_secundario`; o meu (`Button.reacao_reagiu`) na `bolha_propria` com a borda `primaria` (o `reacao-reagiu` do web, azul claro com a borda azul); o *hover* em `item_pressionado` e `item_selecionado`. A dica de quem reagiu (`pnlQuemReagiu`) no `superficie` com a borda `divisor` e a sombra do tema, o nome em `texto_primario`, a hora em `texto_secundario` e o círculo da inicial em `item_selecionado` (o `bg-primary-100` do web). A lista do "+N" (`Button.item_reacao`) em `texto_primario`, a minha (`Button.item_reacao_reagiu`) em `primaria`, com os nomes em `texto_secundario` e o *hover* em `item_pressionado`. Sem cor nova.
- **Usados em 2026-11-15 (TODO 7.4):** o responder (`chat.json`). A faixa da citação acima do campo (`pnlRespondendoMensagem`) com as cores da faixa da postagem (3.18): o fundo `superficie`, a barra `primaria` à esquerda, quem mandou em `primaria`, o resumo em `texto_secundario` e o × no `Button.acao_do_chat`. A citação na bolha (`Panel.citacao_outro` e `Panel.citacao_propria`, com a borda só à esquerda, 4 px): na de outra pessoa, o fundo `texto_bolha_outro/6`, a borda `primaria` e o título em `texto_secundario` (o `bg-black/[0.06]`, o `border-primary-400` e o `text-surface-500` do web); na minha, o fundo `texto_bolha_propria/8`, a borda `texto_bolha_propria/40` e o título em `texto_bolha_propria/70` (o `bg-enviada-texto/[0.08]`, o `border-enviada-texto/40` e o `text-enviada-texto/70` do web). O texto da citada na cor do texto da bolha; a citada oculta em itálico, em `texto_secundario` na de outra pessoa e em `texto_bolha_propria/70` na minha. Sem cor nova.
- **Usados em 2026-11-15 (TODO 7.7):** a citação recursiva (`chat.json`): os níveis de 2 a 5 (`pnlCitacao2Outro` … `pnlCitacao5Propria`) com os mesmos estilos da 7.4 (`Panel.citacao_outro` e `Panel.citacao_propria`), um dentro do outro; o título em `texto_secundario` (de outra pessoa) e `texto_bolha_propria/70` (minha), o texto na cor do texto da bolha, a oculta em itálico. Sem cor nova.
- **Usados em 2026-11-15 (TODO 7.9):** a janela de encaminhar (`forms/chat/encaminhar.json`): o fundo em `superficie`; a "Mensagem selecionada" num painel `fundo` com a borda `divisor`, o rótulo em `primaria` e o resumo em `texto_secundario`; o título em `heading` e o subtítulo em `texto_secundario`; a lista dos destinos com a borda `divisor`, as linhas no estilo `Panel.item_lista` e o divisor em `divisor_lista`, o nome em `texto_primario` e a descrição em `texto_secundario`; a etiqueta da linha (a pílula) em `campo_entrada`, com o texto em `primaria` na conversa e em `online` no contato (o `bg-surface-200` com o `text-primary-500` e o `text-success-600` do web; o verde sobre o cinza dá cerca de 3:1, como no web, num texto de 11 px em negrito); o "Encaminhar" do menu da mensagem no `Button.item_menu` da 7.2. Sem cor nova.
- **Usados em 2026-11-15 (TODO 7.10):** o "Copiar" do menu da mensagem (`btnCopiarMensagem` do `chat.json`, com o ícone `content_copy`) no `Button.item_menu` da 7.2, como o "Responder" e o "Encaminhar". Sem cor nova.
- **Usados em 2026-11-22 (TODO 7.8):** o destaque da mensagem do "Ir para a mensagem" (o `pnlMensagem` do `chat.json`, a linha inteira): `Panel.mensagem_destacada` em `texto_titulo/15` (o `bg-surface-800/15` do web: o cinza-escuro do texto a 15%, escuro no tema claro) por 1,5 s, `Panel.mensagem_destacada_sumindo` em `texto_titulo/7` por 0,35 s, e de volta ao `Panel.mensagem_do_chat` (sem fundo, como era). Sem cor nova.
- **Usados em 2026-11-24 (TODO 8.6):** a pesquisa na conversa (`forms/chat/pesquisa_na_conversa.json`). A barra e os resultados no `superficie` com os divisores em `divisor`; a linha no `Panel.item_lista`; o autor em `texto_primario`, o quando e o trecho em `texto_secundario`; o selo "no chat da ligação" (`Badge`) com o fundo `item_pressionado` e o texto `texto_secundario`; o termo destacado no trecho pelo `highlight` do `Label`, com a cor `highlight` do projeto apontando para o apelido `item_selecionado` (no `.aylisproj`). Ir à mensagem usa o destaque da 7.8. Sem cor nova.
- **Usados em 2026-11-22 (TODO 7.11):** as menções (`chat.json` e o tema). No campo, a menção escolhida em `primaria` com o fundo `primaria/12` (`Memo.highlight`); a lista do "@" nos papéis do tema (a do `Memo`). Na bolha de outra pessoa, a menção em `primaria`, seminegrito, com o fundo `primaria/10` (`Markdown.mention`; o `text-primary-600 bg-primary-50` do web); na minha, em `texto_bolha_propria/90` com o fundo `texto_bolha_propria/20` (`Markdown.bolha_propria.mention`, com o estilo `bolha_propria` nos dois textos da minha; o `text-enviada-texto/90 bg-enviada-texto/20` do web). O cartão do contato (`pnlCartaoMencao`) no `superficie` com a borda `divisor`, o canto de 12 e a sombra `lg` (o `bg-surface-base border-surface-200 rounded-xl shadow-lg` do web), o avatar com as cores do componente e o nome em `texto_primario`. Sem cor nova.
- **Temas prontos (2026-11-24, TODO 8.22):** os temas "Teams", "WhatsApp" e "Messenger" do web (`temasPredefinidos.ts`) trocam, em execução, os valores de tokens que já existem nesta paleta: a `primaria` (com o `badge_nao_lidas` e o `icone_acao`), o `item_selecionado`, os balões (`bolha_propria`, `texto_bolha_propria`, `bolha_outro`) e, quando o tema os tem, os fundos (`superficie`, `topo`, `fundo`, `menu_lateral`, `divisor`). **As cores desses temas são dados do web, como as cores das pastas** (`conversa_modelo::temas_prontos`), escolhidos pela pessoa; não entram na paleta nem viram token, e o "Padrão" é esta paleta como está. A regra 2 da §8 vale para a paleta do app, que não muda. Sem cor nova.
- **Tema base:** `Windows 11 Light`, escolhido no P1 (revisável). As cores que a paleta não cobre (hover dos botões, foco, rolagem…) vêm dele. O escuro (§7.5) fica para a Etapa 2.
- **Conferido:** o teste sem janela `app/rust/tests/janela_principal.rs` confere as cores do tema contra esta tabela, e a captura da janela (`IRON_SNAPSHOT`) deu `#F5F5F5` em todas as amostras.

Cor nova: entra aqui primeiro (§8) e depois no `colors` do `.ironproj`, com o mesmo nome em `snake_case`.

### 7.9 As cores do web (desde 2026-11-27)

O escuro do desktop era o `escuro.pss` do FMX (cinzas `#323232`, `#3C3C3C`, `#282828`); o web é
quase preto. A paleta do `app/Conversa.aylisproj` passou a ter os valores do
`conversa-web/src/style.css` (o `:root` e o `.dark`), nome por nome, pelo papel que cada um faz no
web (a classe que o componente do web usa no mesmo lugar). Os papéis dos fundos são os mesmos do
`conversa_modelo::temas_prontos` (8.22): assim o "Padrão" do desktop dá as cores do web, e os
temas prontos trocam os mesmos nomes que o web troca.

| Nome da paleta | Papel | Variável do web | Claro | Escuro |
|---|---|---|---|---|
| `fundo` | área das mensagens, quadros | `surface-100` (`bg-surface-100` do `MessageList`) | `#F5F6F7` | `#1A1C1D` |
| `superficie` | janelas, menus, cartões | `surface-base` | `#FFFFFF` | `#0E1011` |
| `topo` | cabeçalho das telas | `surface-base` | `#FFFFFF` | `#0E1011` |
| `menu_lateral` | barra de navegação, lista, faixa do bloco de código | `surface-200` (`NavBar`, `ChatSidebar`) | `#EFF1F2` | `#232627` |
| `divisor` | bordas | `surface-300` | `#E6E8EA` | `#2E3133` |
| `divisor_lista` | divisor entre as linhas | `surface-300` (`border-b` da lista) | `#E6E8EA` | `#2E3133` |
| `item_pressionado` | *hover* das linhas e botões | `surface-300` (`hover:bg-surface-300` da lista) | `#E6E8EA` | `#2E3133` |
| `item_selecionado` | a conversa aberta na lista | `surface-50` (`bg-surface-50` da conversa ativa) | `#FCFCFD` | `#141617` |
| `campo_entrada` | campos, chips, cartões | `surface-200` | `#EFF1F2` | `#232627` |
| `separador_data` | pílula do dia | `surface-300` / `dark:surface-200` | `#E6E8EA` | `#232627` |
| `avatar_fundo` | círculo do avatar | `surface-400` | `#DADDDF` | `#3E4143` |
| `avatar_letra` | inicial do avatar | `surface-700` | `#4A4F52` | `#C5C8CA` |
| `presence_offline` | bolinha do offline | `surface-400` (`IndicadorPresenca`) | `#DADDDF` | `#3E4143` |
| `texto_primario` | texto | `surface-800` (o `body`) | `#2C2F30` | `#E0E2E3` |
| `texto_titulo` | títulos | `surface-900` | `#1A1D1E` | `#F0F1F2` |
| `texto_secundario` | horários, legendas, dicas | `surface-500` | `#A0A4A7` | `#8A8F92` |
| `texto_terciario` | textos apagados | `surface-500` (o `surface-400` do web some como texto) | `#A0A4A7` | `#8A8F92` |
| `icone_discreto` | ícones discretos | `surface-500` | `#A0A4A7` | `#8A8F92` |
| `texto_campo` | texto digitado | `surface-800` | `#2C2F30` | `#E0E2E3` |
| `bolha_propria` | balão enviado | `--bolha-enviada` (`primary-600`) | `#0066CC` | `#0066CC` |
| `texto_bolha_propria` | texto do balão enviado | `--bolha-enviada-texto` | `#FFFFFF` | `#FFFFFF` |
| `bolha_outro` | balão recebido | `--bolha-recebida` (`surface-300` / `.dark` `surface-200`) | `#E6E8EA` | `#232627` |
| `texto_bolha_outro` | texto do balão recebido | `surface-800` | `#2C2F30` | `#E0E2E3` |
| `hora_bolha` | hora no balão recebido | `surface-500` (no enviado, o web usa `enviada-texto/65`) | `#A0A4A7` | `#8A8F92` |
| `status_entregue` | ✓ entregue | `surface-500` | `#A0A4A7` | `#8A8F92` |
| `primaria`, `icone_acao`, `link` | botões, links, foco | `primary-500` | `#007FFF` | `#007FFF` |
| `status_lida`, `chamada_realizada` | ✓✓ lida, chamada feita | `primary-500` / `dark:primary-400` | `#007FFF` | `#4D96FF` |
| `badge_nao_lidas` | contador de não lidas | `primary-600` (`bg-primary-600` da lista) | `#0066CC` | `#0066CC` |
| `separador_nao_lidas` | linha das não lidas | `primary-500/60` | `#007FFF99` | `#007FFF99` |
| `erro` | erros, excluir | `danger-600` / `dark:danger-400` | `#E11D48` | `#FB7185` |
| `online` | presença, sucesso | `success-500` | `#10B981` | `#10B981` |
| `ausente` | presença ausente | `warning-500` | `#F59E0B` | `#F59E0B` |
| papel `highlight` | o termo achado na pesquisa | `primary-500` a 20 % (era o `item_selecionado`) | `primaria/20` | `primaria/20` |

Os estilos do tema que pintavam o azul claro com o `item_selecionado` (a atividade pendente, o selo
do bot, o *hover* das reações, o filtro marcado, o periférico escolhido) passaram para
`primaria/10` (o `bg-primary-50` do web), porque o `item_selecionado` agora é o fundo neutro da
conversa aberta. As cores da chamada (`chamada_*`), o `aviso_conexao`, o `gravando_audio` e as fixas
(`overlay_modal`, `fundo_visualizador_midia`, `fundo_camera`, `waveform`) não mudaram.

**O realce do código** (o `Markdown` das bolhas; IR-142 na `aylis-conversa`, pedido 28 do
`docs/aylis/pedidos-ao-aylis.md`): o Aylis lê os papéis `code_background`, `code_text`,
`code_keyword`, `code_type`, `code_string`, `code_number`, `code_comment` e `code_function` do
tema, e a paleta os aponta para nomes dela. Os valores são os do `highlight.js/styles/github.css`
(claro) e das regras `.dark .hljs-*` do `style.css` (escuro); o fundo é o `bg-surface-50` do
`<pre>` do `MessageContent.vue`, e a faixa de cima (o estilo `Markdown.code_header`) o
`bg-surface-200`.

| Nome da paleta | Papel do Aylis | Classe do highlight.js | Claro | Escuro |
|---|---|---|---|---|
| `codigo_fundo` | `code_background` | `bg-surface-50` do `<pre>` | `#FCFCFD` | `#141617` |
| `codigo_texto` | `code_text` | `.hljs` | `#24292E` | `#E6EDF3` |
| `codigo_palavra_chave` | `code_keyword` | `hljs-keyword`, `hljs-type` | `#D73A49` | `#FF7B72` |
| `codigo_atributo` | `code_type` | `hljs-attr`, `hljs-attribute` (as chaves do JSON, os atributos do HTML e as propriedades do CSS) | `#005CC5` | `#79C0FF` |
| `codigo_texto_literal` | `code_string` | `hljs-string`, `hljs-regexp` | `#032F62` | `#A5D6FF` |
| `codigo_numero` | `code_number` | `hljs-number`, `hljs-operator`, `hljs-literal` | `#005CC5` | `#79C0FF` |
| `codigo_comentario` | `code_comment` | `hljs-comment` | `#6A737D` | `#8B949E` |
| `codigo_funcao` | `code_function` | `hljs-title.function_` | `#6F42C1` | `#D2A8FF` |

O `*`, o `=` e os outros operadores do SQL saem na cor dos números, como o `hljs-operator` (o
`syntax.rs` da `aylis-conversa` os marca como `Number` só no SQL). Diferenças que ficam: a tag do
HTML sai na cor da palavra-chave (no web, `hljs-name`, verde), os tipos do SQL e do Rust na do
atributo (no web, vermelho e roxo) e as funções do SQL (`COUNT`) em roxo (no web, `hljs-built_in`,
laranja), porque o realce do Aylis tem sete tipos de trecho e o highlight.js, mais.

## 8. Regras

1. **Cor nova entra primeiro aqui.** Se faltar um papel:
   1. procurar no FMX (§4);
   2. registrar aqui (hex, ARGB, papel, `arquivo:linha`);
   3. criar o token em `Conversa.Cores.pas` (quando existir);
   4. só então usar.

   O Android copia daqui (`conversa-android-kotlin/docs/design/cores.md` e `Cores.kt`).
2. **Não usar as cores do web**: nem a paleta do cliente web, nem cores padrão de bibliotecas web. Também não usar os estilos prontos da Embarcadero (por exemplo, estilos escuros) como fonte de cor.
3. **Não gravar cor solta em `.fmx` nem em `.pas`.**
   - Toda cor vem de um token (`Cores.Xxx`).
   - O valor que fica no `.fmx` é só a prévia do designer e deve ser igual ao token claro.
   - Enquanto a unit não existir: cor nova só se já estiver na §4, citando o papel.
4. **Primária única: `#007DFF`.** `#007FFF` é legado (login, notificações, PSS): trocar ao mexer na tela.
5. **Cores puras de "nome HTML"** (`claRed #FF0000`, `claGreen #008000`, `claBlue #0000FF`, `claLime #00FF00`) são **legado**. Ao mexer, usar os equivalentes já presentes no FMX mais novo (`#E53935`/`#FF5252`, `#43A047`/`#00C853`, `#007DFF`), salvo decisão contrária (§9, perguntas 3–6).
6. **Variantes quase iguais** (§6.1) não ganham token próprio sem motivo. Preferir o token existente (tabela "Tokens só do desktop", §7.2).
7. **Não religar o PSS** sem decisão (§9, pergunta 13).
8. **Alterou cor no FMX?** Atualizar este documento (com o hash do commit) e avisar o Android, para manter a §7.7 em dia.

## 9. Perguntas em aberto / incertezas

Respostas já existentes estão marcadas com **Situação (2026-10-08)**. As fontes são `conversa-android-kotlin/docs/historico/`, o `TODO.md` e o código do Android.

1. **Indicador online:** o FMX não tem. Definir a cor (proposta provisória `#43A047`) ou omitir.
   - **Situação:** o Android adotou `#43A047` provisório (`historico/2026-10-07-01-cores-do-fmx.md`, "Decisões"; `Cores.kt` `online`; bolinha em `core/ui/.../Avatar.kt:76`). Falta a decisão definitiva e a cor no FMX.
2. **`#007DFF` vs `#007FFF`:** duas primárias quase idênticas. Proposta: unificar em `#007DFF` (mais usada e mais recente).
   - **Situação:** o Android decidiu "primária única `#007DFF`" (mesmo histórico). No FMX ainda convivem as duas (§4.1).
3. **Verde de atender:** `claGreen #008000` (tela de chamada) vs `#43A047` (toast) vs `#00C853` (detalhe). Proposta: `#43A047` para botões e `#00C853` para o ícone "recebida"; `#008000` só para fidelidade literal.
   - **Situação:** o Android mantém os três como no FMX (`chamadaAtender #008000` no claro, `botaoAtender #43A047`, `chamadaRecebida #00C853`). Não houve decisão.
4. **Vermelhos:** `#FF0000` (vários), `#D44242` (encerrar), `#E53935` (recusar), `#FF5252` (perdida). Proposta: `Erro = #E53935`, encerrar chamada `#D44242`, perdida `#FF5252`.
   - **Situação:** o Android implementou assim (`error #E53935`). Também usa `chamadaEncerrar` para os botões desligados e a faixa "Reconectando…" (`TelaChamada.kt:711,886`). O `#FF0000` segue em `gravandoAudio`.
5. **Ícones do histórico de chamadas inconsistentes:** a lista usa `claBlue/claGreen/claRed` (`Conversa.Chamada.Listagem.Item.fmx:150,166,218`); o detalhe usa `#007DFF/#00C853/#FF5252` (`Conversa.Chamada.Detalhe.pas:130-139`). Proposta: seguir o detalhe.
   - **Situação:** o Android segue o detalhe (`HistoricoChamadas.kt:302-305`; `historico/2026-10-08-12-…`). Falta alinhar a lista do FMX.
6. **`claLime #00FF00`** no check de seleção do Novo Grupo é berrante/legado. Confirmar se troca por `#43A047`.
   - **Situação:** sem decisão; o Android não tem esse token no código.
7. **Defaults do FMX:**
   - `#E0E0E0` (fill de `TShape`) e `#000000` (`TText`) foram inferidos pelo default do framework, não lidos do arquivo. `default.pss` (snapshot de 2024) confirma `#E0E0E0` nos campos de login.
   - O estilo da plataforma (Windows) define a cor do texto de `TEdit`/`TMemo`/`TListBox`. Isso não foi verificado em execução (§6.5).
8. **Hover da barra de título:** `TAlphaColorF.Create(255,255,255,0.1)` passa 255 onde se espera 0..1. O resultado provável (com clamp) é branco 10% (`#1AFFFFFF`), quase invisível sobre `#C8C8C8`. Corrigir para `TAlphaColorF.Create(1,1,1,0.1)` ou definir outro hover (token `BotaoJanelaHover`).
9. **Modo escuro:** tudo na coluna "Escuro" da §7.2 é proposta. Só `#323232/#3C3C3C/#282828/#007FFF` vêm de `escuro.pss` (inativo).
   - **Situação:** no Android o escuro existe no código, mas está **desligado** até aprovação (`historico/2026-10-07-01-…`; `TODO.md` 1.5). A escolha "Sistema / Claro / Escuro" está pendente (`TODO.md:839`).
10. **Tela de chamada:** o FMX é claro; apps móveis costumam usar chamada escura.
    - **Situação:** o Android manteve a chamada **clara**, como no FMX (`TelaChamada.kt:246` usa `chamadaFundo #F5F5F5`). É uma decisão de fato, não formalizada.
11. **Cabeçalho:** `Conversa.Chat.fmx:13` usa `#F0F0F0`, mas `Conversa.Conteudo.fmx:13` usa `#FFFFFF`. Proposta: cabeçalho = `#F0F0F0` (`Topo`).
    - **Situação:** sem decisão.
12. **Destaque de código (§7.6):** o Android reaproveita tokens da paleta (azul, verde de atender, cinza terciário, vermelho de encerrar, link), no Markdown e no Mermaid também. Confirmar ou propor outro esquema.
    - **Situação:** implementado no Android (`74ce225`, `26f4ea2`; `historico/2026-10-08-27-…`, `-35-…`, `-36-…`), aguardando confirmação.
    - Há uma divergência: o `cores.md` do Android dá `#4DA3FF` para a palavra-chave no escuro, mas o código usa a primária (`#007DFF`).

*Perguntas novas, deste documento (2026-10-08):*

13. **PSS:** remover ou reaproveitar? Hoje ele só cria uma dependência: o app não inicia sem `bin/tema/default.pss` (§6.3), e nada é aplicado. Proposta: remover quando `Conversa.Cores.pas` existir (§7.4).
14. **`TextoCampo`:** `#545454` é o placeholder, não o texto digitado (§2.1). O texto digitado deve usar `TextoPrimario`? No Android o token `textoCampo` existe, mas não é usado.
15. **Tokens só do desktop:** aprovar as unificações sugeridas na §7.2. Por exemplo, `#DCDCDC → Divisor`, `#666666/#696969 → TextoSecundario`, `#999999 → TextoTerciario`, `#E6F2FF → ItemSelecionado`, `#FFFAFA → Superficie`, `#0000FF` do loading → `Primaria`.
16. **Escuro do cabeçalho:** o `EsquemaEscuro` do Android não define `surfaceContainer` e cai no padrão do Material 3, que não é cor do FMX. Proposta: `Topo` escuro = `#323232` (o `default.pss` mapeava o cabeçalho para `@cores.fundo`). Alinhar o Android.
17. **Contraste dos cinzas:** `#9E9E9E`, `#999999` e `#808080` em texto pequeno reprovam (§5). Manter a fidelidade ou escurecer (por exemplo, `TextoTerciario` → `#757575`, que é cor nova)?
18. **Presença "ausente":** o FMX não tem presença nem cor amarela. O desktop usa o âmbar provisório do Android, `#FFB300` nos dois temas (a pergunta 13 do `cores.md` do Android). Confirmar a cor junto com a do `Online` (pergunta 1).
19. **Fundo do avatar igual ao fundo do app:** o `AvatarFundo` (`#F5F5F5`) é o mesmo `Fundo` das telas, então o círculo do avatar sem foto some quando ele fica direto no fundo (vitrine da 1.6, `TODO.md`): só a letra aparece, como no FMX, onde a lista também é `#F5F5F5`. O web pinta o círculo de cinza (`bg-surface-400`) com a letra escura (`text-surface-700`). Manter o FMX ou dar ao círculo uma cor que se veja no fundo? A decisão pode esperar a lista de conversas (Etapa 3), onde o avatar aparece de verdade.

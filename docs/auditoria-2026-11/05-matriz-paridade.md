# 05 — Matriz de paridade do novo cliente desktop (Rust + Iron)

**Data:** 2026-11-08; a coluna "Desktop hoje" revista em 2026-11-10, no fecho da Etapa 1 (F0), em 2026-11-13, no fecho da Etapa 2 (F1), em 2026-11-15, no fecho da Etapa 3 (F2), e em 2026-11-15, no fecho da Etapa 4 (F3).

**O quê:** uma linha por funcionalidade do inventário do web (doc 03, **178 IDs**), com a situação no Kotlin, o que o Iron já oferece, o caminho no desktop e a fase do plano (doc 07 §7); depois, os requisitos próprios do desktop (**DSK-01 a DSK-41**).

**Escopo:** o cliente novo em Rust + Iron, Windows primeiro (doc 07 §1). O cliente Delphi/FMX está congelado e serviu só de consulta: a lista WIN-01 a WIN-33 do `docs/auditoria-2026-10/05-matriz-paridade.md` virou DSK-01 a DSK-33, com o texto sem nada do Delphi.

**Bases:**

| Base | Onde | Commit | Papel |
|---|---|---|---|
| Web | `conversa-web` | `1dab7dd` (HEAD) | referência de comportamento 1 (doc 03) |
| Kotlin | `conversa-android-kotlin`, branch `reescrita` | `35fd51d` (HEAD) | referência 2: coluna "Nova base" da matriz do Android (`docs/auditoria-2026-10/05-matriz-paridade.md`) conferida com o `TODO.md` |
| Iron | worktree `C:\Users\danie\Desktop\GIT\iron-conversa` | `db6f961` | o que existe hoje (doc 04 e doc 09) |
| Servidor | contrato dos docs 01 e 08 | `331083b` | o que o servidor faz hoje (S1–S49, doc 08) |
| Desktop | `conversa-desktop`, branch `iron` | `0ff64b9` (a junção da rodada 4: a Etapa 4 fechada, com a cobertura da F3, e a Etapa 5 em curso) | o que o app já faz: "Desktop hoje", com o commit e o teste na célula, revisto no fecho de cada etapa (§6, item 1); fecho da Etapa 1 no registro `2026-11-10-08`, da Etapa 2 no `2026-11-13-15`, da Etapa 3 no `2026-11-15-07` e da Etapa 4 no `2026-11-15-35` (a cobertura da F3 no `2026-11-15-36`) |

Também usados: a §7 do doc 03 (comportamentos de desktop, revalidada contra o `1dab7dd`; as referências "doc 03 §7.x" são dela), doc 04 (auditoria do Iron), doc 07 (plano: decisões D-nn e fases F0–F8), doc 08 (pendências do servidor), doc 09 (pendências do Iron, IR-01 a IR-28) e o `apoio/I2-iron-controles-para-chat.md`.

---

## 1. Legenda

### Prioridade

**P0** = obrigatório para substituir o app atual (o Delphi; o corte é o fim da F6 com todos os P0, doc 07 §7) · **P1** = paridade essencial · **P2** = paridade completa · **P3** = opcional ou avaliar · **—** = não replicar. São as definições da matriz do Android.

A base é a prioridade da matriz do Android; **↑** e **↓** marcam a que foi ajustada ao desktop, com o motivo na §3. Célula com duas prioridades (partes do mesmo item) conta, no resumo, pela primeira.

### Kotlin (coluna "Nova base" da matriz do Android, conferida com o `TODO.md`)

| Símbolo | Significado |
|---|---|
| ✅ | Pronto na `reescrita` (`35fd51d`) |
| 🟡 | Pronto em parte; a célula diz o que falta |
| ⛔ | Bloqueado por algo fora do app (Firebase, servidor ou decisão) |
| ⬜ | Ainda não feito (etapa futura ou fora do TODO) |
| ➖ | Não se aplica ao celular ou foi decidido não fazer |

Depois do símbolo: a seção do `TODO.md` · o módulo com a classe principal (`feature/…`, `core/…`, `app/…`) · o commit, quando há. "falta conferir…" é um teste que ficou pendente (emulador, servidor de IA).

### Iron (`db6f961`)

| Símbolo | Significado |
|---|---|
| ✅ pronto | O Iron já tem o necessário, ou o item não depende dele (rede, banco, regra do app) |
| 🟡 com ajuste | A peça existe, mas falta um IR-nn ou um contorno no app para o item ficar como no web |
| ⬜ falta | Sem um IR-nn ou um componente novo, o item não sai |
| ➖ | Não se aplica ao desktop; a coluna Caminho diz a adaptação |

A rede, o SQLite, a DPAPI e a mídia da chamada (`libwebrtc`, ADR 0004) são **app** ou **ext** e não pesam nesta coluna; os itens que dependem da mídia externa estão contados na §5.6.

### Caminho

`Componente` = do Iron · **app** = código nosso nos crates `conversa-*` (doc 07 §2) · **ext** = crate ou biblioteca de fora · **IR-nn** em negrito = pendência do Iron (doc 09) que o item espera; IR-nn sem negrito = risco ou melhoria que não bloqueia · "a conferir" = não verificado nem no código do Iron nem nos docs.

### Fase (doc 07 §7)

| Fase | Escopo |
|---|---|
| F0 | Fundação (app Iron vazio com tema, janela e bandeja; registro; sessão DPAPI; `ConversaApi`; `RealtimeClient` com reconexão; SQLite) |
| F1 | Sessão e conversas (servidor, login, lista viva, contatos, grupos, "Sair", regra D14) |
| F2 | Mensagens: núcleo (lista virtual, paginação, envio otimista, status, oculta, chamada, *links*, digitando, respostas de postagem) |
| F3 | Anexos (imagens, áudios, vídeos, arquivos, visualizador, PDF, transcrição, arrastar e soltar, colar) |
| F4 | Ações (menu, reações, responder, encaminhar, ocultar, menções, figurinhas, código e Markdown, agendar, votação, rascunho, resumos) |
| F5 | Notificações e Windows (toasts com resposta, sons, "não perturbe", contador, piscar, iniciar com o Windows, instância única com *deep link*) |
| F6 | Chamadas (`GerenciadorChamadas` + mídia do ADR 0004; tela por ação explícita, ponteiro, histórico) |
| F7 | Restante (atividades, pesquisa, perfil, configurações, mapa) |
| F8 | Extras e distribuição (janela de conversa separada, SIP, instalador assinado, atualização automática) |

"—" = sem fase própria (coberto por outro item, ou não replicar). Célula com duas fases conta, no resumo, pela primeira.

### Desktop hoje

⬜ não feito (todas as linhas, hoje) · 🟡 feito em parte · ✅ feito, com evidência (§6) · ➖ não se aplica.

---

## 2. Matriz principal (178 funcionalidades)

### 2.1 AUT — Autenticação, sessão, perfil (11)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| AUT-01 | Login | P0 | ✅ 2.1 · `feature/auth` (`LoginTela`) | ✅ | form do Iron (`Edit`, `Button`); **app**: `conversa-rede` (`POST /login` com o `dispositivo_id` salvo) e `conversa-sessao` (token com DPAPI, DSK-23) | F1 | 🟡 2.2: o núcleo (`conversa-dados/tests/login.rs`, 6 testes; a senha fora do registro em `login_registro.rs`) e a tela embutida na janela (`app/rust/tests/tela_de_login.rs`, 7 testes sem janela; capturas do exemplo `tela_de_login`); falta o login contra o servidor de desenvolvimento (👤) |
| AUT-02 | Cadastro ("Criar conta", escondido com o cadastro fechado) | P1 | ✅ 2.4 · `feature/auth` (`CadastroTela`) · `f427612` | ✅ | form; **app** (`GET /cadastro`) | F1 | 🟡 2.5: "Crie sua conta" (`forms/cadastro/cadastro.json`) com os limites (nome 100, login 50, e-mail 100) e as conferências do Kotlin; `PUT /usuario` com os campos cortados, sem a senha nem o e-mail no registro; o 500 do e-mail repetido vira "E-mail já cadastrado."; a conta criada volta ao login com o usuário e o aviso; o "Criar conta" some com o cadastro fechado (o `GET /cadastro`, a primeira linha da 2.26) (`conversa-dados/tests/cadastro.rs`, 4 testes; `app/rust/tests/tela_de_cadastro.rs`, 4 sem janela; capturas do exemplo `tela_de_login`); falta o cadastro e o cadastro fechado no servidor de desenvolvimento (👤) |
| AUT-03 | Sessão resiliente (401 → login; outro erro → tenta de novo) | P0 | ✅ 1.8, 2.3 · `core/data` (`CicloSessao`, `SessaoRepositorio`) · falta conferir que não há notificação depois do logout | ✅ | **app**: interceptador do `reqwest`; no primeiro 401, fechar o WebSocket antes de tudo (DSK-35) | F1 | 🟡 2.4: o 401 fecha o socket, acaba com a sessão, apaga os dados da conta e volta ao login com "Sua sessão expirou. Entre novamente."; nunca entra sozinho de novo; os outros erros mantêm a sessão (`conversa-dados/tests/fim_da_sessao.rs`, 6 testes; `app/rust/tests/fim_da_sessao.rs`, 3 sem janela); a carga do início da sessão com repetição vem com a lista (2.6); falta o token invalidado no servidor de desenvolvimento (👤) |
| AUT-04 | Registro do dispositivo (`PATCH /dispositivo`) | P1 ↓ | ✅ 2.2 · `core/data` (`AutenticacaoRepositorio`) | ✅ | **app**: nome do computador (≤ 50), `modelo: 'Desktop'`, versão do sistema (≤ 15) e `plataforma: 'Windows'`, sem `token_fcm` (doc 03 §7.12) | F1 | 🟡 2.3: o ciclo da sessão manda o `PATCH` a cada sessão nova (login e sessão guardada), cortado nos limites e sem o `token_fcm` (`conversa-dados/tests/dispositivo.rs`, 5 testes; o corte no `conversa-modelo`, o computador no `conversa-sistema`); falta conferir a linha no banco de desenvolvimento (👤) |
| AUT-05 | Logout ("Sair da conta") | P0 | ✅ 2.3 · `core/data` (`CicloSessao`) | ✅ | **app**: encerra a chamada, fecha o socket, apaga o token, limpa toasts e cache, mantém o `dispositivo_id`; diferente de "Sair do Conversa" (DSK-04) | F1 | 🟡 2.4: "Sair da conta" no pé das Configurações (estilo `perigo` do tema): fecha o socket, apaga o token, o cofre e o banco local (conversas, mensagens, rascunhos e resumos, W2), mantém o `dispositivo_id` e o último login, volta ao login sem aviso; nada vai ao servidor; trocar de servidor também sai da conta (testes no `fim_da_sessao.rs` do núcleo e do app); o cache de anexos sai junto desde a 4.6 (`8b41289`; `conversa-dados/tests/downloads.rs`, `sair_da_conta_apaga_o_cache_e_as_urls`; registro `2026-11-14-09`); a chamada, os toasts e o contador entram nas Etapas 6 e 5 |
| AUT-06 | Editar perfil (nome, e-mail) | P1 | ✅ 8.3 · `feature/config` (`PerfilTela`) · `143d8d6` | ✅ | form | F7 | ⬜ |
| AUT-07 | Alterar senha | P1 | ✅ 8.3 · `143d8d6` | ✅ | form (`Edit` de senha) | F7 | ⬜ |
| AUT-08 | Avatar (enviar, recortar, remover) | P1 | ✅ 8.3 · `core/data` (`PreparadorAvatar`) · `143d8d6` | ✅ | `OpenDialog`, `CropBox`, `ImageView`; JPEG 256×256 no **app** | F7 | ⬜ |
| AUT-09 | Permissões do sistema do usuário (mostrar Sistema e Acessos) | P2 | ✅ 8.5 · `afd3269` | ✅ | **app** (`GET /usuario/permissoes`) | F7 | ⬜ |
| AUT-10 | Ver perfil de outro usuário | P1 | ✅ 8.4 · `core/ui` (`PerfilUsuario`) · `4d53ba8` | ✅ | `SideSheet` ou form próprio | F7 | ⬜ |
| AUT-11 | "Usuário desde" | P3 | ✅ 8.3–8.5 · `08e2e77` | ✅ | **app** | F7 | 🟡 o `criado_em` vem com os contatos e fica no banco desde a 1.10 (`e8115c8`; conferido na 2.28, registro `2026-11-13-12`); o texto no perfil e na lista de Pessoas entra com as telas da Etapa 8 |

### 2.2 CON — Conversas (18)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| CON-01 | Lista de conversas (avatar, presença, prévia, não lidas, fixadas, arquivadas, "Chamadas (N)", digitando e gravando) | P0 | ✅ 2.6 · `feature/conversas` (`ConversasTela`), `core/model` (`ListaConversas`) · `08e2e77`, `04c5c14` | ✅ | `VirtualList` com form de item, `Avatar` (`presence`), `Badge`, `ActivityIndicator` | F1 | 🟡 2.6: a lista do banco local com o `GET /conversas` (`forms/conversas/conversas.json`, a linha toda no form): a prévia, a hora pela data, a ordem, o alfinete, o ícone de grupo, o contador, "Chamadas (N)" e "Arquivadas (N)" recolhíveis, os pontinhos de digitando e gravando, o vazio e o erro com "Tentar de novo"; testes `conversa-modelo` `lista`/`texto`, `conversa-dados/tests/conversas.rs` e `app/rust/tests/lista_de_conversas.rs` (provocados), capturas do exemplo `lista_de_conversas`. Faltam o tempo real (2.7), a presença (2.15), a foto (Etapa 4), o clique para abrir (Etapa 3) e a comparação com o web (👤); registro `2026-11-10-15` |
| CON-02 | Filtro local e "Nova conversa" | P1 | ✅ 2.7 · `feature/conversas` (`NovaConversa`) | ✅ | `Edit` + `VirtualList` | F1 | 🟡 2.9: o "Pesquisar..." no topo da lista (`edtBusca`, estilo `busca` do tema) filtra pelo título e pela prévia sem diferenciar acentos (`conversa_modelo::lista::buscar`); com termo, uma lista só, com a etiqueta "Arquivada", e a "Nova conversa" com os contatos sem direta; o clique limpa a busca e abre a direta, com o aviso e "Tentar de novo" na falha (S8); testes `app/rust/tests/busca_e_nova_conversa.rs` e os da `lista.rs` (provocados). A bolinha dos contatos acende desde a 2.15 (registro `2026-11-13-03`). Falta a conferência com o web (👤); registro `2026-11-11-02` |
| CON-03 | Fixar, desafixar e reordenar (arrastar) | P1 | ✅ 2.8 · `feature/conversas` | ✅ | `PopupMenu` (`popup_menu`, `on_popup`); o arraste com o `draggable`, o `accepts_drops` e os `on_drag_*` (conferido na 2.10): o `on_drag_over` só vem na troca de destino e o `on_drag_drop` não traz a posição, então a linha tem duas metades que recebem, à mostra só durante o arraste | F1 | 🟡 2.10: o menu com "Fixar"/"Desafixar" (a fixada entra no fim); a fixada (sem termo) arrasta para antes ou depois de outra, com a linha de posição na metade sob o mouse e a arrastada apagada; `PATCH /conversa/fixadas` com a lista inteira, a ordem nova na hora e a do servidor de volta no erro (`GET /conversas`); sem mudança, sem chamada; testes `app/rust/tests/fixar_e_arrastar.rs`, `crates/conversa-dados/tests/fixadas.rs` e os da `lista.rs` (provocados). Falta a conferência com o web (👤: reordenar no desktop aparece no web); registro `2026-11-11-03` |
| CON-04 | Arquivar e desarquivar | P1 | ✅ 2.8 · `199ce1b` | ✅ | `PopupMenu`; seção "Arquivadas (N)" | F1 | 🟡 2.11: "Arquivar"/"Desarquivar" no menu da linha (na arquivada, só "Desarquivar"); `PATCH /conversa/arquivada` pela fila das fixadas, com a arquivada e a desfixada na hora e a lista do servidor de volta no erro; a regra dos avisos no núcleo (`conversa_modelo::aviso`, `AvisosDeMensagem`: a arquivada não avisa nem conta, e o aviso dela fecha ao arquivar); testes `app/rust/tests/arquivar.rs`, `crates/conversa-dados/tests/arquivar.rs` e `avisos.rs` e os da `aviso.rs` (provocados). Faltam o toast e o som da Etapa 5 e a conferência à mão (👤); registro `2026-11-11-05` |
| CON-05 | Menu de contexto da conversa | P1 | ✅ 2.8 | ✅ | `PopupMenu` no clique direito e no botão "Mais opções" do *hover*; o `ui.open_popup_menu` pelo botão e pelo teclado (conferido na 2.12). A tecla Menu não chega (IR-36), e o menu não fecha ao mudar o tamanho nem devolve o foco (IR-37) | F1 | 🟡 2.12: o clique direito no ponto do clique (o Iron o põe dentro da janela); o "Mais opções" só na linha sob o mouse (`btnMaisOpcoes`, estilo `mais_opcoes` do tema), mantido na linha preenchida de novo, que abre o menu abaixo dele; a linha no Tab, com a borda de foco pelo teclado, e o Shift+F10 que abre o menu dela; o Esc fecha; os itens das 2.10 e 2.11; teste `app/rust/tests/menu_da_conversa.rs` (provocado). Faltam a tecla Menu (IR-36), o Enter/Espaço que abre a conversa (3.2), o "Abrir em nova janela" (FC-903) e a conferência à mão (👤); registro `2026-11-11-06` |
| CON-06 | Obter ou criar conversa direta | P0 | ✅ 2.9 · `core/data` (`ConversasRepositorio`) | ✅ | **app** | F1 | 🟡 2.8: `ConversasRepositorio::obter_ou_criar_direta` (a existente sem pedido; senão `PUT /conversa`, a pessoa e o contato, e a lista de novo); a direta incompleta (S8) fica guardada, e a nova tentativa só põe os membros nela; teste `conversa-dados/tests/contatos_e_direta.rs` (provocado). A "Nova conversa" (2.9) já a usa, com o aviso e o "Tentar de novo"; falta abrir a conversa criada (3.2) e os outros usos (o membro no cabeçalho, a menção, encaminhar e responder no privado); registros `2026-11-11-01` e `2026-11-11-02` |
| CON-07 | Criar grupo (nome, membros, imagem ou emoji) | P1 | ✅ 2.10 · `feature/conversas` (`CriarGrupo`) | ✅ | form, `EmojiPicker`, `OpenDialog`; Esc cancela | F1 | 🟡 2.13: o "Novo grupo" ao lado do "Pesquisar..." (`btnNovoGrupo`, estilo `acao_da_busca` do tema) abre o `frmCriarGrupo` por cima da janela, com os textos e as conferências do web, o filtro sem acento, os marcados sempre à vista e o Esc que fecha; `ConversasRepositorio::criar_grupo` (`PUT /conversa {descricao, tipo:2}`, depois eu e cada membro, um por vez, e a lista de novo); o grupo pela metade (S8) diz quem ficou de fora, e o "Tentar de novo" (`completar_grupo`) põe só os que faltam; testes `crates/conversa-dados/tests/criar_grupo.rs`, `app/rust/tests/criar_grupo.rs` e os do ViewModel (provocados). Faltam a imagem e o emoji (2.23), abrir o grupo criado (3.2), esconder o botão sem a permissão (2.20) e a conferência com o web (👤); registro `2026-11-11-07` |
| CON-08 | Dados do grupo: renomear, adicionar e remover membros | P1 | 🟡 2.10 · `feature/conversas` (`Membros`) · remover outro membro ⛔ (S15) | ✅ | `SideSheet` "Dados do grupo" | F1 | 🟡 2.14: o "Dados do grupo" do menu da linha (só no grupo) embute o `frmDadosDoGrupo` à direita da conversa, um de cada vez; renomear (`PATCH /conversa`, o nome sem os espaços, também pelo Enter), os participantes pelo nome com "(você)" (de novo a cada WS 40 do grupo), o "Adicionar pessoas" com a busca sem acento, um por vez, e o "Sair do grupo" com a confirmação do Kotlin (`DELETE /conversa/usuario?id=<meu vínculo>`); sem o "Remover" dos outros (S15, como o Kotlin); o painel fecha quando o grupo sai da lista e no fim da sessão; testes `crates/conversa-dados/tests/dados_do_grupo.rs`, `app/rust/tests/dados_do_grupo.rs`, os do modelo e os do ViewModel. As provocações rodaram em 2026-11-13 (registro `2026-11-13-02`), e a bolinha de cada participante veio com a 2.15 (registro `2026-11-13-03`). Faltam o cabeçalho do chat (Etapa 3), os anexos (FC-809) e a conferência com o web (👤); registro `2026-11-11-08` |
| CON-09 | Cabeçalho do chat (avatar, presença, membros, digitando, botões) | P0 | ✅ 3.1 · `feature/chat` (`ChatTela`) | ✅ | `AppBar`, `Avatar`, `ActivityIndicator`; pesquisa no próprio cabeçalho (PES-01) | F2 | 🟡 3.2: o `frmChat` (`forms/chat/chat.json`) no lugar do "Selecione uma conversa.", uma conversa de cada vez (o clique, o Enter e o Espaço na linha); o cabeçalho com o avatar (no grupo, abre o "Dados do grupo"), a bolinha, o subtítulo (os membros, quem digita ou grava, a presença e, desde o fecho, "nesta conversa · visto por último"), a pílula "Bot" e os botões (as chamadas pela permissão, travadas até a Etapa 6; o "Pesquisar" até a Etapa 7); `1610c93`; testes `app/rust/tests/chat.rs` (6, provocados) e os do `montar_cabecalho`. Falta conferir numa janela de verdade o título comprido, a pílula e as cores do subtítulo (👤); registros `2026-11-13-20` e `2026-11-15-07` |
| CON-10 | Abrir a conversa em outra janela | P2 ↑ | ⬜ etapa 9 (Bubbles, avaliar) | ✅ | vários forms e instâncias do mesmo form, `remember_placement`; **app**: um processo, um socket, um cache (DSK-16, DSK-39) | F8 | ⬜ |
| CON-11 | Contatos (relidos no WS 66 e na reconexão) | P0 | ✅ 2.9 · `core/data` (`ContatosRepositorio`) · `08e2e77` | ✅ | **app** | F1 | 🟡 2.8: o `ContatosRepositorio` segue o banco (relido na ressincronização e no WS 66, 1.15), sem o próprio usuário, e de novo a cada troca de sessão; o próprio pelo `eu`; teste `conversa-dados/tests/contatos_e_direta.rs` (provocado). Faltam as telas que os mostram (2.9, o @ na Etapa 3); registro `2026-11-11-01`. Na 2.28, o 66 relê na hora e de novo 1 s depois (S34: uma vez só por rajada, e não se a sessão mudou), teste `conversa-dados/tests/sincronizacao.rs` (provocado); registro `2026-11-13-12` |
| CON-12 | Abrir a conversa pela notificação ou por âncora (`conversa://conversa/<id>?mensagem=<id>`) | P0 | ✅ 3.11 · `app/navegacao` · `2a4cc59` | 🟡 | clique no toast com o app aberto ✅ (`Notification`, `on_click`); `AppLink.on_link` ✅; repasse à instância aberta **IR-16**; registro do protocolo **IR-17**; clique com o app fechado **IR-19** | F2/F5 | 🟡 3.13: abrir pela lista recarrega as mensagens, também a que já está aberta; `e50a1e9`; teste `app/rust/tests/abrir_conversa.rs` (5 provocações). Faltam o salto ao `?mensagem=` (FC-505, Etapa 7), o `conversa://` (FC-617) e o clique no toast (FC-603), os dois da Etapa 5; registro `2026-11-13-35` |
| CON-13 | Conversa atualizada em tempo real (WS 40) | P0 | ✅ 2.6 · `core/data` (`SyncManager`) | ✅ | **app** (`RealtimeClient` sobre **ext** `tokio-tungstenite`) | F1 | 🟡 2.7: o socket ligado pelo ciclo da sessão (o token de cada sessão); com o banco, a sincronização no núcleo (a ressincronização a cada conexão e os WS 2, 3 e 40 trazem a lista de novo, e quem não veio sai); o contorno da S43, o foco da janela e a cada 2 min à mostra, sem aviso na tela; testes `conversa-dados/tests/tempo_real_da_lista.rs` e `app/rust/tests/lista_de_conversas.rs` (provocados). Faltam a conferência com o web (⚠️ outra conta, 👤), o envio e a leitura (Etapa 3); a faixa sem tempo real veio na 2.18 (registro `2026-11-13-06`); minimizada, a recarga continua (IR-35); registro `2026-11-10-16` |
| CON-14 | Resumo da conversa por IA | P2 | ✅ 8.8 · `feature/chat` (`ResumoConversa`) · `110f742` · falta conferir com um servidor de IA | ✅ | `SideSheet`; só com `recursos.ia` | F4 | ⬜ |
| CON-15 | Imagem ou emoji do grupo | P2 | ✅ 2.10 · `feature/conversas` (`EscolhaAvatarGrupo`) · `04c5c14`, `943dbdb` | ✅ | `EmojiPicker`, `OpenDialog`, `Avatar` | F1 | 🟡 2.23: o emoji no lugar da inicial na lista e no painel (desde a 2.6 e a 2.14); "Emoji" e "Remover" no painel do grupo (vai na hora, `PATCH /conversa` com os dois campos) e no "Criar grupo" (vai depois dos membros), com o `EmojiPicker` do Aylis; testes `crates/conversa-dados/tests/dados_do_grupo.rs`, `criar_grupo.rs` e os de tela (provocados); registro `2026-11-13-10`. 4.2 e 4.7: a "Imagem" no painel e no "Criar grupo" (o quadrado do meio, 256×256 em JPEG, sobe e é confirmada antes do `PATCH`), e o painel mostra a imagem posta por qualquer membro, pelos downloads e pelo cache; `04344ab` e `9e47315`; testes `conversa-dados/tests/anexos.rs` (`a_imagem_do_grupo_sobe_no_quadrado_do_meio_com_256_em_jpeg`) e `app/rust/tests/dados_do_grupo.rs` (`a_imagem_escolhida_sobe_em_jpeg_vai_ao_grupo_e_aparece_no_avatar`, `a_imagem_do_grupo_vem_pelos_downloads_e_fica_no_cache`); registros `2026-11-14-06` e `2026-11-15-14`. Faltam a foto na lista das conversas e no cabeçalho do chat (a lista ainda mostra a inicial ou o emoji) e a conferência com o web (👤) |
| CON-16 | Conversa com bot de IA (pílula "Bot") | P2 | ✅ 2.9 · `9594d53` | ✅ | `Chip` | F1 | 🟡 2.27: o `bot` dos contatos (desde a 1.10, no banco e no modelo) e as regras no `conversa-modelo`: `ids_dos_bots`, `Conversa::com_bot` (só a direta) e a `lista_de_confirmacao` sem os bots (S27; do `Confirmacao.kt`), com testes provocados; registro `2026-11-13-11`. A pílula e os botões de chamada entram com o cabeçalho do chat (3.2), a chamada sem bot na 6.6 e a confirmação na 7.19 |
| CON-17 | Pastas de mensagens na direta (criar, renomear, cor, compartilhar, excluir; WS 67) | P2 | ✅ 7.14 · `feature/chat` (`Pastas`) · `2a58133` | ✅ | `SideSheet`, `ColorPicker` | F4 | 🟡 3.21: o `PastasRepositorio` (`conversa-dados/src/pastas.rs`, no `SyncManager`) e o painel "Pastas de mensagens" do cabeçalho da direta: criar (até 60), renomear, a cor (a paleta do web), compartilhar e excluir com a confirmação; o WS 67 relê a lista; `07b143d`; testes `conversa-dados/tests/pastas.rs` e `app/rust/tests/pastas_no_chat.rs` (23 de 24 provocações pegas). Falta ver a pasta compartilhada aparecer no web (👤); registro `2026-11-14-01` |
| CON-18 | Sugestões de pasta pela IA | P3 | ✅ 7.14 · `b8695b5` · falta conferir com um servidor de IA | ✅ | — | F4 | 🟡 3.23: com a IA ligada (`Nucleo::recursos()`), "Sugerir pastas" (`POST /pastas/sugerir` com as ignoradas, e `GET /pastas/sugestao` a cada 2 s), o ✓, o ✕ (as ignoradas no banco local, por pessoa e conversa, apagadas ao sair) e o "Aceitar todas"; `6ace5ae`; testes `conversa-dados/tests/sugestoes_de_pastas.rs` e `app/rust/tests/sugestoes_de_pastas.rs`. Falta a conferência com um servidor de IA de verdade (👤); registro `2026-11-14-04` |

### 2.3 MSG — Mensagens: exibição e leitura (26)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| MSG-01 | Carregamento e paginação nos dois sentidos | P0 | ✅ 3.2 · `core/data` (`MensagensRepositorio`), `core/ui` (`ManterNoTopo`) | 🟡 | `VirtualList` + **IR-01** (abrir no fim, carregar no topo sem a tela pular) | F2 | 🟡 3.3: o `MensagensRepositorio` (80 prévias ao abrir, 60 para cima, 60 para baixo depois de um salto, a referência pela primeira e pela última salvas, a ordem do web) e a `lstMensagens` da IR-01 (`anchor: end`, as anteriores pelo `insert_items` sem a tela pular, a altura pela IR-02); `cce229d` e `c1234c0`; testes `conversa-dados/tests/mensagens.rs` e `app/rust/tests/mensagens_do_chat.rs` (`abrir_traz_as_recentes_no_fim_e_rolar_ate_o_comeco_nao_pula`, com 1.000 mensagens; provocados). Falta rolar até o começo uma conversa de verdade com mais de 1.000 (👤); registros `2026-11-13-21` e `2026-11-13-29` |
| MSG-02 | Separadores de dia e nome do remetente no grupo | P0 | ✅ 3.6 | ✅ | item próprio na `VirtualList` | F2 | 🟡 3.8: "Hoje", "Ontem" e "seg., 05/10/2026" fixos em pt-BR, a hora local só na tela, o nome só nas recebidas de grupo quando muda o remetente; `3764e21`; testes `conversa_modelo::chat` (o fuso e a virada do dia) e `app/rust/tests/mensagens_do_chat.rs`. Faltam refazer o "Hoje" na virada do dia com o chat aberto e a comparação com o web (👤); registro `2026-11-13-28` |
| MSG-03 | Linha "Últimas" (não lidas) | P1 | ✅ 3.9 | ✅ | item na lista; regra do foco da janela (doc 03 §7.11) | F2 | 🟡 3.15: a linha "Últimas" com as regras do web (sem a linha com a janela focada e perto do fim; reposta ao perder o foco); `fc2bd48`; os testes do indicador do web portados e `app/rust/tests/ultimas_no_chat.rs` (13 provocações). Falta olhar a linha com a janela sem foco (👤); registro `2026-11-13-37` |
| MSG-04 | Marcar como visualizada (só as visíveis, com a janela focada) | P0 | ✅ 3.8 | 🟡 | `VirtualList` (`visible()`) e o foco do form ✅; sessão bloqueada e ausência **IR-18** (contorno pelo `hwnd`) | F2 | 🟡 3.10: `POST /mensagem/visualizar` só da de outra pessoa que aparece com o fim à mostra, com a janela ativa e não minimizada, uma chamada por mensagem (S9); o foco, a restaurada e a volta à seção olham de novo; o contador desce depois da resposta; `8661a9b`; testes `app/rust/tests/vistas_no_chat.rs` (`so_com_a_janela_ativa_marca_e_o_contador_desce`), `conversa-dados/tests/vistas.rs` e o do banco (16 provocações). Falta fechar o toast ao zerar (5.5, Etapa 5); registro `2026-11-13-32` |
| MSG-05 | "Ir para o final" e "Há novas mensagens" | P1 | ✅ 3.9 | 🟡 | **IR-01** (seguir o fim); `Badge` | F2 | 🟡 3.15: o "Ir para o final" e o "Há novas mensagens" no form e no tema; rolar ao fim só perto do fim; `fc2bd48`; teste `app/rust/tests/ultimas_no_chat.rs` (`longe_do_fim_o_ir_para_o_final_e_o_ha_novas_mensagens_levam_ao_fim`). A rolagem salta, sem animação (IR-39), e a largura do "Há novas mensagens" fica no form (IR-40); registro `2026-11-13-37` |
| MSG-06 | Ir para uma mensagem (contexto e destaque) | P1 | ✅ 7.5 · `2a4cc59`, `923297f` | 🟡 | **IR-01** (`scroll_to` com deslocamento; inserir no topo sem pular); faixa com `Ui::animate` | F4 | ⬜ |
| MSG-07 | Classificação das bolhas (oculta, chamada, imagem, figurinha, código, emoji, referência, curta, padrão) | P0 | ✅ 3.3 · `feature/chat` (`Bolhas`), `core/model` (`Mensagem`) | 🟡 | um form de item por tipo de bolha; altura **IR-02** (contorno: cálculo no app); texto **IR-03** (contorno: `Label` sem seleção); GIF animado **IR-11** (contorno: primeiro quadro) | F2–F4 | 🟡 3.5: o `classificar_mensagem` com a prioridade do web (`conversa_modelo::chat`, `0185713`, os 7 testes portados, provocados) e as bolhas no form: a de texto (o `Markdown` da IR-03, selecionável, sempre como texto, `e5faa61`), a oculta, a de chamada, a de postagem, a de emojis e o marcador da votação; testes `app/rust/tests/mensagens_do_chat.rs` (`as_bolhas_mostram_o_texto_como_foi_escrito`); registros `2026-11-13-24` e `2026-11-13-25`. 4.7, 4.8, 4.10 e 4.11: a bolha só da imagem, com a hora por cima, e a imagem embaixo do texto na bolha padrão (`6b3b3ac`), o áudio no player, com o texto de antes em cima dele (`759d4ec` e `8ef3573`; um segundo `Markdown` na bolha, o contorno da IR-67), a linha do arquivo com o "Baixar" e o "Salvar como…" (`6df9055`) e o vídeo com o primeiro quadro e o "play" (`d4a12bb`); testes `app/rust/tests/imagens_no_chat.rs` (`a_imagem_sozinha_vira_a_bolha_de_imagem_com_a_hora_por_cima_e_a_com_texto_fica_embaixo_dele`), `audio_no_chat.rs` (`a_bolha_com_texto_audio_imagem_e_arquivo_mostra_cada_um_no_seu_lugar`, `o_texto_que_vem_antes_do_audio_fica_em_cima_dele_e_o_de_depois_embaixo_como_no_web`), `baixar_arquivos.rs` (`a_linha_do_arquivo_tem_o_icone_o_nome_e_os_botoes_e_o_invalido_fica_sem_eles`) e `video_no_chat.rs` (`o_video_vai_na_bolha_com_o_primeiro_quadro_e_toca_no_visualizador`); registros `2026-11-15-01`, `2026-11-15-02`, `2026-11-15-03`, `2026-11-15-15` e `2026-11-15-33`. O GIF fica no primeiro quadro (o contorno da IR-11); faltam as bolhas da figurinha, do código e da citação (Etapa 7) |
| MSG-08 | Ícone de status (enviando → ✓ → ✓✓ → ✓✓ azul) | P0 | ✅ 3.8 | ✅ | `Icon` | F2 | 🟡 3.11: o relógio, o ✓, o ✓✓ e o ✓✓ na cor primária, ao lado da bolha (a otimista com o relógio, a que falhou com o erro); `d89bd6f`; teste `app/rust/tests/status_no_chat.rs` (`o_icone_segue_o_status_e_o_ws3_troca_na_hora`, 16 provocações). Falta a leitura num web de verdade (👤); registro `2026-11-13-33` |
| MSG-09 | Detalhe do status (quem recebeu, viu, ouviu) | P2 | ✅ 7.10 · `feature/chat` (`StatusEAgendamento`) · `f3cab38` | ✅ | popup no *hover* de 300 ms (`Timer` + form; doc 03 §7.4) | F4 | ⬜ |
| MSG-10 | Status em tempo real (WS 3) | P0 | ✅ 3.8 | ✅ | **app** | F2 | 🟡 3.11: o WS 3 traz o `GET /mensagem/status` só das minhas (o `excluida_em` de todas), e a tela refaz a linha que muda; `cbdd32d` (o núcleo) e `d89bd6f` (a tela); testes `conversa-dados/tests/sincronizacao.rs` (`ws3_atualiza_o_status_so_nas_minhas_mensagens_e_o_oculto_em_todas`) e `app/rust/tests/status_no_chat.rs`. Falta a conferência com o web (👤); registro `2026-11-13-33` |
| MSG-11 | Links clicáveis | P1 | ✅ 3.9 | ⬜ | **IR-03** (trechos clicáveis no texto da bolha) | F2 | 🟡 3.16: as regras do `parseLinks` (`conversa_modelo::texto`, com os testes do web e do Kotlin) e o `on_link` do `Markdown`, que abre no navegador **só** `http` e `https`; `e980dee`; teste `app/rust/tests/mensagens_do_chat.rs` (`os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https`; 20 provocações). Faltam o cursor fora do *link* na oculta revelada (IR-41) e a comparação com o web (👤); registro `2026-11-13-38` |
| MSG-12 | Menções `@[Nome](id)` (cartão no *hover*, clique abre a direta) | P1 | ✅ 7.7 · `core/model` (`Mencoes`) · `76a7357` | ⬜ | **IR-03** (menção destacada e clicável); cartão no *hover*: popup do app | F4 | ⬜ |
| MSG-13 | Mensagem de chamada (tipo 6) | P0 | ✅ 3.5 | ✅ | form de bolha | F2 | 🟡 3.7: o JSON do tipo 6, com as datas sem o ISO-Z (`e8115c8`), e a bolha com os textos e as cores do web e o "Ligar de novo" travado até a Etapa 6 (`c04d388`); testes `conversa-rede/tests/desserializacao.rs` e `app/rust/tests/mensagens_do_chat.rs` (`a_chamada_tem_a_bolha_com_o_tipo_a_situacao_e_os_participantes`). Falta a comparação visual com o web (👤); registro `2026-11-13-27` |
| MSG-14 | Mensagem só de emojis (fonte grande) | P2 | ✅ 3.3 | ✅ | emoji colorido pelo Direct2D (risco no modo de texto `core`: IR-13) | F2 | ✅ 3.20: a detecção pelas propriedades do Unicode (`conversa_modelo::chat::eh_so_emoji`, `0185713`: o tom de pele, a família com ZWJ, o FE0F e as bandeiras) e a bolha grande sem fundo (`c0e8e2e`); testes `chat::testes::so_emojis` e `app/rust/tests/emojis_no_chat.rs`; registro `2026-11-13-42` |
| MSG-15 | Blocos de código (realce, copiar, recolher, Markdown, Mermaid) | P1 (código e Markdown) · P2 (Mermaid) | ✅ 7.9 · `feature/chat` (`BlocoCodigo`, `DiagramaMermaid`) · `74ce225`, `26f4ea2`, `cba9d66` | 🟡 | `Markdown` (realce de 9 linguagens, Copiar) + **IR-03** (altura automática; linguagens que faltam); Mermaid **IR-10** | F4 | ⬜ |
| MSG-16 | Mensagem oculta ("Mensagem oculta", revelar com clique, Enter ou Espaço) | P0 | ✅ 3.4 | ✅ | form de bolha | F2 | 🟡 3.6: a bolha tracejada "Mensagem oculta", revelada pelo clique, pelo Enter e pelo Espaço, sem menu nem reações; o WS 3 troca a bolha; `6e27be2`; teste `app/rust/tests/mensagens_do_chat.rs` (`ocultar_em_outro_lugar_troca_a_bolha_pelo_ws_3_e_o_clique_revela`, 7 provocações); registro `2026-11-13-26`. 4.7: a galeria do visualizador sem as ocultas (`6b3b3ac`; `app/rust/tests/imagens_no_chat.rs`, `o_visualizador_abre_na_imagem_com_a_galeria_sem_as_ocultas_e_as_teclas_e_o_mouse`; registro `2026-11-15-01`). Falta a citação da oculta (Etapa 7) |
| MSG-17 | Agendadas (relógio no campo, folha "Mensagens agendadas") | P2 | ✅ 7.10 · `f3cab38` | ✅ | `SideSheet` | F4 | ⬜ |
| MSG-18 | Modo conexão lenta | P3 | ✅ 4.10 · `core/data` (`EconomiaDados`) · `d9d03f1` | ➖ | não há `navigator.connection` no desktop: omitir ou opção manual "baixar mídia só ao clicar" (doc 03 §7.10); rede tarifada pela WinRT: a conferir | F3 | 🟡 4.22: a opção manual "baixar mídia só ao clicar" (a preferência `midia_so_ao_clicar`, pelo `Nucleo::definir_midia_so_ao_clicar`, vale na hora): a imagem e o vídeo recebidos ficam com o ícone e "Clique para abrir"/"Clique para carregar" até o clique, que baixa só aquele anexo; a do computador, a que já está na memória e a foto do grupo não esperam, e o áudio só baixa no *play*, como o web; `9efb8eb` e `12f7ddd`; testes `app/rust/tests/midia_so_ao_clicar.rs` (`com_a_opcao_a_imagem_e_o_video_esperam_o_clique_e_o_clique_baixa`), `conversa-dados/tests/midia_so_ao_clicar.rs` (`a_midia_so_ao_clicar_vale_na_hora_e_volta_na_proxima_abertura`) e `app/rust/tests/dados_do_grupo.rs` (`a_imagem_do_grupo_nao_espera_o_clique_da_midia_so_ao_clicar`); registros `2026-11-15-17` e `2026-11-15-23`. Falta a chave nas Configurações (⛔ a tela é o FC-804, Etapa 8); detectar a rede tarifada do Windows, opcional, não foi feito |
| MSG-19 | Citação de resposta e de encaminhada (recursiva até 5) | P1 | ✅ 7.5 · `2a4cc59` | ✅ | forms aninhados no item | F4 | ⬜ |
| MSG-20 | Bolha de votação (tipo 8, WS 62) | P1 (marcador P0) | ✅ 7.12 · `feature/chat` (`BolhaEnquete`) · `b6d8631` | ✅ | controles comuns (`ProgressBar`, `CheckBox`) | F4 (marcador F2) | 🟡 3.14 (o marcador da F2): "📊 Votação" e "Abra a votação no web", nunca a bolha vazia; `ec590eb`; teste `app/rust/tests/mensagens_do_chat.rs` (`a_votacao_aparece_com_o_marcador_e_onde_votar`, 3 provocações). A bolha de votação é a 7.12 (F4); registro `2026-11-13-36` |
| MSG-21 | Confirmação de leitura na bolha (WS 8, WS 65) | P1 | ✅ 3.8 · `32de350` | ✅ | `Chip` | F2 | ⬜ o `TODO.md` pôs a confirmação de leitura na 7.19 (FC-521, Etapa 7), com o ENV-24; a lista sem os bots (S27) já está no `conversa-modelo` (2.27) |
| MSG-22 | Postagem em grupo com as respostas embaixo (WS 64) | P0 (contador) · P1 | ✅ 7.13 · `feature/chat` (`BolhaPostagem`) · `2033b39`; o contador (FC-316) na 8.7 | ✅ | form de bolha | F2 (contador) · F4 | 🟡 3.12 (o contador) e 3.18 (o cartão): o `POST /postagem/visualizar` quando a postagem aparece e o WS 64 (`86e393c`); o cartão na largura toda, com as 2 últimas respostas, o "Ver todas as N"/"Mostrar menos" e o "Responder à postagem" (`59712ea`); testes `app/rust/tests/postagem_no_chat.rs` (`abrir_o_grupo_com_resposta_de_postagem_nao_lida_zera_o_contador`), `respostas_da_postagem.rs` e `conversa-dados/tests/postagens_vistas.rs`. Falta ver a resposta do desktop embaixo da postagem no web (👤); registros `2026-11-13-34` e `2026-11-13-40` |
| MSG-23 | Marcas das pastas na bolha | P3 | ✅ 7.14 · `2a58133` | ✅ | — | F4 | 🟡 3.22: até 3 bolinhas na cor da pasta, na minha atrás do ✓ e na de outra pessoa depois da bolha, mudadas pelo WS 67; `245761c`; testes `app/rust/tests/pasta_aberta.rs` e `conversa-dados/tests/pastas.rs`. A cor vai como `#RRGGBBAA` (IR-48); falta pôr na pasta no web e ver a bolha marcada (👤); registro `2026-11-14-02` |
| MSG-24 | Pasta aberta por cima do chat | P2 | ✅ 7.14 · `2a58133` | ✅ | `VirtualList` (50 por página) | F4 | 🟡 3.22: o `frmPastaAberta` por cima do chat (`GET /pasta/mensagens`, 50 por página), o "Ver na conversa" e o "Tirar da pasta" (uma ou várias); `245761c`; teste `app/rust/tests/pasta_aberta.rs`. Faltam o "Ver na conversa" com a mensagem que o chat não carregou (7.8) e pôr na pasta pelo chat (7.27); registro `2026-11-14-02` |
| MSG-25 | Localização e trajeto na conversa (tipo 9) | P1 | ✅ 4.12 · `feature/chat` (`LocalizacaoNaConversa`, `Mapa`) · `eaa4f42` | 🟡 | `MapView` (OpenStreetMap, marcadores) ✅; o trajeto é a **IR-29**: o `MapView` não desenha linha (conferido em `iron-controls-charts/src/map.rs`, só marcadores); satélite: a conferir | F7 | ⬜ |
| MSG-26 | Tabelas CSV e TSV nos blocos de código | P3 | ✅ 7.9 · `core/model` (`TabelaCsv`) · `9db5551` | 🟡 | tabela do `Markdown` + **IR-03**; conversão no **app** (porte do `TabelaCsv`) | F4 | ⬜ |

### 2.4 ENV — Composição e ações (30)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| ENV-01 | Enviar texto (otimista, fila, reenviar) | P0 | ✅ 3.7 · `core/data` (`EnvioMensagens`) | 🟡 | `Memo` + **IR-06** (Enter envia, altura automática; contorno `on_key_down` + `suppress_key`); IME: IR-05 (P2) | F2 | ✅ 3.9: a otimista e a linha da fila numa transação, a tarefa que manda na ordem e espera sem rede, a troca pela real, "Não enviada" com "Reenviar" e "Apagar", o 403 com o motivo acima do campo e o `Memo` da IR-06 (Enter envia, Shift+Enter quebra, a altura automática); `b84d484` e `36702aa`; testes `conversa-dados/tests/envio.rs` (`sem_rede_espera_e_sai_quando_o_servidor_volta_uma_vez_e_na_ordem`, `a_fila_que_ficou_sai_na_abertura_seguinte`) e `app/rust/tests/envio_no_chat.rs`. No fecho, a conta que sai com um arquivo subindo não mexe na fila da seguinte (`envio_com_anexos.rs`); registros `2026-11-13-30`, `2026-11-13-31` e `2026-11-15-07` |
| ENV-02 | Atalhos de emoji (`:)` → 🙂) | P2 ↑ | ✅ 7.11 · `core/model` (`Atalhos`) · `c2a31d6` | ✅ | `on_change` do `Memo` | F4 | ⬜ |
| ENV-03 | Seletor de emoji | P2 ↑ | ✅ teclado do sistema; nas reações, `core/ui` (`SeletorEmojis`) · `5d17a71` | 🟡 | `EmojiPicker` + **IR-13** (lista do web, sem tons de pele) | F4 | ⬜ |
| ENV-04 | Figurinhas Lottie (pacote Noto, `noto/<nome>`) | P1 | ✅ 7.8 · `core/model` (`Figurinhas`) · `61d6a2c`, `a7a6c8a` | 🟡 | `Lottie` + **IR-14** (conferir o pacote do web; evento de fim) | F4 | ⬜ |
| ENV-05 | Menções no campo (`@` → lista) | P1 | ✅ 7.7 · `76a7357` | 🟡 | **IR-06** (sugestões no cursor, destaque no campo) | F4 | ⬜ |
| ENV-06 | Responder | P0 | ✅ 7.3 · `cdfb8cf` | ✅ | faixa acima do campo | F4 | ⬜ |
| ENV-07 | Responder no privado | P2 | ✅ 7.6 · `19add2b` | ✅ | — | F4 | ⬜ |
| ENV-08 | Encaminhar | P1 | ✅ 7.6 · `feature/chat` (`Encaminhar`) · `19add2b` | ✅ | form de destino | F4 | ⬜ |
| ENV-09 | Colar texto longo → janela de código; texto com cara de código entra cercado | P2 ↑ | ✅ 7.11 · `core/model` (`PareceCodigo`) · `c2a31d6` | 🟡 | texto ✅ (`get_text`); o evento de colar no `Memo` e a tabela colada (HTML) **IR-04** (contorno: Ctrl+V no `on_key_down`) | F4 | 🟡 4.15 (o código colado): pelo Ctrl+V, pelo Shift+Insert e pelo menu do campo, o texto com cara de código entra cercado com a linguagem (o `colagem_de_texto` e o `parece_codigo` do `conversa-modelo`, o porte do `codeBlocks.ts`), e o resto como veio; a área do Windows lida pelo `conversa-sistema` (o contorno da IR-04), e o texto entra pelo caminho do digitado (o contorno da IR-60); `249e34f`; testes `parece_codigo::testes` (os do web e do Kotlin) e `app/rust/tests/colar.rs` (`o_texto_colado_com_cara_de_codigo_entra_cercado_e_o_resto_como_veio`); registro `2026-11-15-20`. Faltam o texto com mais de 10 linhas na "Inserir código" (⛔ a janela é o FC-515, 7.29) e a tabela colada (o HTML, com o MSG-26, Etapa 7) |
| ENV-10 | Janela "Inserir código" | P2 ↑ | ✅ 7.11 · `feature/chat` (`InserirCodigo`) | ✅ | `Memo` monoespaçado + `ComboBox`; Ctrl+Enter envia | F4 | ⬜ |
| ENV-11 | Colar imagem (captura de tela) | P1 ↑ | ✅ 4.10 · `d9d03f1` | ⬜ | **IR-04** (imagem na área de transferência) | F3 | 🟡 4.15: o Ctrl+V, o Shift+Insert e o "Colar" do menu do campo põem a captura de tela (o `CF_DIBV5`/`CF_DIB`, só quando não vem texto junto) na faixa de anexos como `print-<ms>.png`, sem enviar, junto dos arquivos copiados no Explorer; o colar troca o "Gravar áudio" pelo "Enviar" e não entra com a barra da gravação à mostra; tudo pelo contorno da IR-04 (o `conversa-sistema` lê a área do Windows, atrás do `AreaDeTransferencia`); `249e34f` e `12f7ddd`; testes `app/rust/tests/colar.rs` (`colar_arquivos_e_a_captura_de_tela_os_poe_na_faixa_na_ordem_sem_enviar`, `o_colar_troca_o_gravar_pelo_enviar_e_nao_entra_com_a_barra_da_gravacao`, com a `AreaFalsa`) e os do DIB no `conversa-sistema` (`area_de_transferencia::testes`); registros `2026-11-15-20` e `2026-11-15-23`. Faltam a captura de verdade (Win+Shift+S, 👤) e a IR-04 no Aylis (sem commit) |
| ENV-12 | Atalhos de teclado do campo (Enter, Shift+Enter, Tab, letra fora do campo) | P1 ↑ | ➖ não previsto (teclado físico) | ✅ | `key_preview`, `on_key_down`, `suppress_key` | F2 | ✅ 3.19: a tecla que nenhum controle usou vai para o fim do campo (sem o Ctrl e o Alt, com o AltGr; nem com a busca, outra seção ou o menu); o Esc fecha o painel; o foco volta ao campo ao trocar de conversa e ao responder; o Enter, o Shift+Enter e o Tab do campo vêm da 3.9; `0fe6d0c`; teste `app/rust/tests/teclado_do_chat.rs` (26 provocações em duas rodadas); registro `2026-11-13-41` |
| ENV-13 | Agendar mensagem (`visivel_em`) | P2 | ✅ 7.10 · `core/model` (`Agendamento`) · `f3cab38` | ✅ | `Calendar` e `TimePicker` existem no catálogo do Iron (`iron-build`); o comportamento: a conferir (não avaliados no doc 04) | F4 | ⬜ |
| ENV-14 | Cancelar agendada | P2 | ✅ 7.4, 7.10 · `f3cab38` | ✅ | — | F4 | ⬜ |
| ENV-15 | Digitando (enviar e receber) | P1 | ✅ 3.10 | ✅ | `ActivityIndicator` (`dots`), desligado ao parar | F2 | 🟡 3.17: o `POST /conversa/digitando` a cada 2,5 s (o último adiado, não perdido) e os WS 4 e 5 com a expiração de 4 s, no cabeçalho, na linha da lista e acima do campo (a linha na borda e o chip, como o web); `bc19756`; testes `conversa-dados/src/digitando.rs`, `conversa-dados/tests/digitando.rs` (o relógio parado), `app/rust/tests/chat.rs` e `envio_no_chat.rs`. A largura do chip pelo código (IR-42) e a linha sem o brilho (IR-43); falta a conferência com o web (👤); registro `2026-11-13-39` |
| ENV-16 | Gravando áudio (indicador) | P1 | ✅ 4.6 · `399bae5` | ✅ | `ActivityIndicator` | F3 | 🟡 3.17 (o receber): o WS 5 mostra "Gravando áudio..." no cabeçalho, na linha da lista e acima do campo, e vence o digitando; `bc19756`; `app/rust/tests/chat.rs`; registro `2026-11-13-39`. 4.9 (o mandar): o `POST /conversa/gravando` na hora em que a barra da gravação abre e a cada 2,5 s, também pausada, até o envio, o descarte ou o chat fechar (o servidor não tem o "parou": S55); `a40b0f0`; testes `app/rust/tests/gravacao_no_chat.rs` (`segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso`, `fechar_o_chat_gravando_fecha_o_microfone_e_nada_vai`); registro `2026-11-15-12`. Falta ver o aviso do desktop no web, junto da gravação de verdade da 4.9 (👤) |
| ENV-17 | Reações (até 5 por pessoa, chips, "+N", quem reagiu) | P0 | ✅ 7.2 · `core/model` (`Reacoes`) · `52d6d03`, `5d17a71` | 🟡 | `Chip`, `PopupMenu` ✅; "Mais emojis": `EmojiPicker` + **IR-13**; *tooltip* com foto: popup do app | F4 | ⬜ |
| ENV-18 | Ocultar mensagem (com confirmação) | P0 | ✅ 7.4 · `52d6d03` | ✅ | `confirm` com o foco em Cancelar | F4 | ⬜ |
| ENV-19 | Copiar (texto, imagem) | P1 | ✅ 7.6 · `52d6d03` | 🟡 | texto ✅ (`set_text`); trecho selecionado **IR-03**; imagem **IR-04** | F4 | ⬜ |
| ENV-20 | Menu de ações da mensagem (clique direito, Ctrl + clique direito, botão no *hover*) | P0 | ✅ 7.1 · `feature/chat` (`AcoesMensagem`) · `52d6d03` | ✅ | `PopupMenu`; barra de reações num popup do app (doc 03 §7.4) | F4 | ⬜ |
| ENV-21 | Campo de mensagem rico (anexo, figurinha e menção no meio do texto) | P1 | ⛔ 4.11 · decisão FC-416 | ⬜ | o `RichEditor` não tem peças nem menção: **IR-30** (P2); antes, `Memo` + fila de anexos (doc 04 §3.4) | F3 | ⬜ ⛔ 4.16 e 4.17: a decisão do FC-416 (campo completo × simplificado) espera o responsável, e o campo com peças no meio do texto é a IR-30 (Etapa 7); até lá, o campo simplificado: o `Memo` com a faixa de anexos acima dele (4.3, 4.14, 4.15; ANX-01) |
| ENV-22 | Criar votação (só em grupo) | P1 | ✅ 7.12 · `feature/chat` (`NovaVotacao`) · `b6d8631` | ✅ | form | F4 | ⬜ |
| ENV-23 | Rascunho por conversa | P1 ↑ | ✅ 7.11 · `core/data` (`RascunhosRepositorio`) · `217be62`, `d615b0b` | ✅ | **app** (SQLite) | F4 | ⬜ |
| ENV-24 | Pedir confirmação de leitura no envio | P1 | ✅ 3.8 · `32de350` | ✅ | — | F2 | ⬜ o `TODO.md` pôs o pedido de confirmação de leitura na 7.19 (FC-521, Etapa 7), com o MSG-21 |
| ENV-25 | Sugestão de texto da IA (Tab aceita, Esc descarta) | P3 | ✅ 8.8 · `feature/chat` (`SugestaoIa`) · `f392ce4` · falta conferir com um servidor de IA | 🟡 | texto-fantasma no cursor do `Memo`: a conferir (não avaliado no doc 04); contorno: chip acima do campo, como o Kotlin | F7 | ⬜ |
| ENV-26 | Criar postagem em grupo | P1 | ✅ 7.13 · `2033b39` | ✅ | — | F4 | ⬜ |
| ENV-27 | Pedir confirmação depois do envio (até 24 h) | P2 | ✅ 7.1 · `32de350` | ✅ | — | F4 | ⬜ |
| ENV-28 | Código como peça no campo | P3 | ⛔ 4.11 · decisão FC-416 | ⬜ | depende do campo rico (ENV-21) | F4 | ⬜ |
| ENV-29 | Selecionar mensagens e pôr na pasta (arrastar, Ctrl, Esc) | P2 | ✅ 7.14 · `2a58133` (toque longo › "Selecionar") | 🟡 | seleção de vários itens na `VirtualList` com arraste e Ctrl: a conferir (não avaliado no doc 04) | F4 | ⬜ |
| ENV-30 | Enviar localização ou trajeto | P2 | ✅ 4.12 · `feature/chat` (`EnviarLocalizacao`) · `e0d3300` | 🟡 | `MapView` ✅; trajeto sem linha (IR-29); "minha posição": a API de localização do Windows, a conferir | F7 | ⬜ |

### 2.5 ANX — Anexos e mídia (20)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| ANX-01 | Fila de anexos (no web, substituída pelo ENV-21) | P0 | ✅ 4.2 · `feature/chat` (`Anexos`) · `389e66d` | ✅ | `OpenDialog` (vários), `ImageView` | F3 | 🟡 4.3: o "Anexar" do campo (só com algum tipo permitido) abre o `OpenDialog` com vários arquivos; a faixa acima do campo, na ordem escolhida, com a miniatura da imagem ou o ícone do tipo, o nome, o tamanho e o "Remover"; o tipo sem a permissão, o de mais de 1 GB e o repetido ficam de fora com o motivo; o texto primeiro e os arquivos na ordem da faixa, numa mensagem só (também na resposta à postagem), e o erro num upload derruba a mensagem inteira; os caminhos que o `OpenDialog` junta com `;` separados pelo app (o contorno da IR-50); `83a3f2b`; testes `app/rust/tests/envio_de_anexos.rs` (`os_arquivos_escolhidos_entram_na_faixa_na_ordem_e_vao_com_o_texto`, `sem_a_permissao_o_tipo_fica_de_fora_com_o_aviso_e_sem_nenhuma_o_anexar_some`) e `conversa-dados/tests/envio_com_anexos.rs` (`a_mensagem_com_arquivos_mostra_os_locais_sobe_e_vai_na_ordem`, `o_arquivo_que_sumiu_derruba_a_mensagem_inteira`); registro `2026-11-14-07`. Faltam os três arquivos chegando ao web na ordem, com o servidor de desenvolvimento (👤), os encaminhados e a figurinha nos lugares deles (7.9, 7.13) e a IR-50 no Aylis (sem commit) |
| ANX-02 | Upload com SHA-256 (sem repetir), URL assinada e progresso | P0 | ✅ 4.1 · `core/data` (`AnexosRepositorio`) | ✅ | `ProgressBar` e o progresso no `Taskbar`; **app** (`sha2`, envio em *streaming*); com upload ativo, confirmar ao fechar a janela principal (no lugar do `beforeunload`, doc 03 §7.8) | F3 | 🟡 4.2: o `AnexosRepositorio` (o SHA-256 aos pedaços fora do runtime → `PUT /anexo`; o `PUT` em *streaming* na URL assinada, sem o `Authorization`; o `POST /anexo/confirmar`; o `existe` pendente refeito, W3); a URL vencida pedida de novo uma vez, também o 400 do Garage; o mesmo arquivo não sobe de novo; o pronto deixa a URL de leitura para a bolha; um limite só de 1 GiB; na fila de envio, com a barra e o número embaixo da minha bolha; fechar com envio ativo pergunta "Há arquivos sendo enviados" ("Sair agora" ou "Manter aberto", que esconde na bandeja); `04344ab`, `2a57a98` e `fbc6549`; testes `conversa-dados/tests/anexos.rs` (`o_arquivo_novo_sobe_pelo_sha256_sem_o_token_e_confirma`, `o_mesmo_arquivo_de_novo_nao_sobe`, `a_url_vencida_do_garage_e_renovada_uma_vez`), `upload_grande.rs` (`um_arquivo_de_200_mb_sobe_sem_estourar_a_memoria_e_de_novo_nao_sobe`) e `app/rust/tests/envio_de_anexos.rs` (`a_barra_do_envio_aparece_embaixo_da_minha_anda_e_some_quando_ela_vai`, `fechar_com_arquivo_subindo_pergunta_e_manter_aberto_esconde_a_janela`); registros `2026-11-14-06`, `2026-11-15-10` e `2026-11-15-31`. Com o servidor de hoje, o pendente sem a URL da sessão não ganha outra (S51). Falta o progresso no `Taskbar`, que este Caminho pede e o `TODO.md` não tem |
| ANX-03 | Tipo de conteúdo por arquivo (gravação = 5) | P0 | ✅ 4.2 · `389e66d` | ✅ | **app** | F3 | ✅ 4.4: imagem → 2, áudio → 4, gravação → 5 e o resto → 3 (o vídeo como arquivo, com a extensão de vídeo), pela assinatura dos primeiros 64 KiB e, sem ela, pela extensão só para o áudio; a extensão do envio é a do formato quando o nome tem outra (`conversa_modelo::tipo_de_anexo::classificar_arquivo`, `conversa_dados::AnexoLocal::descrever`); `2400c74`; testes `tipo_de_anexo::testes` (`arquivo_com_extensao_errada_vai_pelo_conteudo`, `a_gravacao_do_microfone_e_sempre_cinco`) e os 5 do `anexos` do `conversa-dados`; a gravação do microfone vai como tipo 5 desde a 4.9 (`a40b0f0`; `app/rust/tests/gravacao_no_chat.rs`, `segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso`); registros `2026-11-14-05` e `2026-11-15-12` |
| ANX-04 | Visualizador de imagens e vídeos (galeria, zoom, legenda) | P0 | ✅ 4.4 · `0168bd6`, `b3bcb0c` | ⬜ | **IR-12** (contorno: abrir no programa do sistema); vídeo pelo `VideoPlayer` | F3 | 🟡 4.7: sem a IR-12, um form do app no lugar do programa do sistema (o `frmVisualizador`, por cima da janela): a galeria da conversa sem as ocultas, o zoom do web (a roda no ponto do ponteiro, o duplo clique, + e −), o arrasto, ← e →, a legenda, o Esc e o clique no fundo, que fecham com o foco de volta ao campo, e o "Copiar imagem (Ctrl+C)", também no botão e no menu, pelo contorno da IR-04 na escrita; o vídeo abre no `frmVisualizadorVideo` (4.11, ANX-05); `6b3b3ac`, `b95350a` e `e65c877` (o `ZoomImagemTest.kt` portado); testes `app/rust/tests/imagens_no_chat.rs` (`o_visualizador_abre_na_imagem_com_a_galeria_sem_as_ocultas_e_as_teclas_e_o_mouse`, `copiar_imagem_pelo_ctrl_c_pelo_botao_e_pelo_menu_poe_a_imagem_inteira_na_area`, só com a área falsa) e os do zoom em `telas/visualizador` (`o_zoom_no_ponto_deixa_o_ponto_parado`, `a_roda_fora_do_meio_mantem_o_ponto_e_de_novo_noutro_ponto_ja_ampliado`); registros `2026-11-15-01`, `2026-11-15-18` e `2026-11-15-32`. Faltam a pinça e o girar (IR-12), o GIF animado (IR-11; hoje o primeiro quadro), o vídeo na galeria (4.11), a IR-66 no Aylis (o foco depois do menu, com contorno) e colar a imagem copiada no Paint, no Word e no web (👤) |
| ANX-05 | Vídeo na conversa (prévia e play) | P1 | ✅ 4.4 · `0168bd6` | 🟡 | MP4/H.264 pelo `VideoPlayer` ✅; WebM da câmera do web **IR-07**; miniatura do primeiro quadro: a conferir | F3 | 🟡 4.11: o `ReprodutorVideo` do `conversa-midia` dá o primeiro quadro na bolha, com o "play" (o vídeo baixa inteiro: S56), e o `frmVisualizadorVideo` toca o MP4/H.264 pelo `VideoPlayer` do Aylis (começa tocando; "Pausar"/"Reproduzir", o tempo, a posição, o som, o Espaço, o Esc, o "Abrir" e o "Baixar vídeo"); o WebM sem o VP9 avisa "Para tocar este vídeo, instale as Extensões de Vídeo VP9 da Microsoft Store.", e o som do WebM vem da `FonteOpus` (o `SomDoWebm`: os contornos da IR-07 e da IR-58); `d4a12bb`; testes `app/rust/tests/video_no_chat.rs` (`o_video_vai_na_bolha_com_o_primeiro_quadro_e_toca_no_visualizador`, `o_webm_sem_o_codec_o_que_nao_baixa_e_o_invalido_nao_tocam`), `conversa-midia/tests/video.rs` (`o_som_do_webm_vem_da_fonte_opus_e_o_video_do_decodificador_de_baixo`) e `video_do_sistema.rs` (`o_media_foundation_da_o_primeiro_quadro_de_um_mp4_h264`); registro `2026-11-15-15`. Faltam o que ficou de fora do `PlayerVideo.vue` (o volume até 200%, a velocidade, a tela cheia, o vídeo tocando na bolha e na galeria; 4.11) e alguém olhar e ouvir um MP4 e um WebM do web (👤) |
| ANX-06 | Visualizador de PDF | P2 | ✅ 4.10 · `feature/chat` (`VisualizadorPdf`) · `d9d03f1` | ✅ | `DocViewer` | F3 | 🟡 4.18: o `frmVisualizadorPdf` por cima da janela, com o `DocViewer` do Aylis: a cópia do anexo com o nome em `cache\abertos` (sai com o anexo e no fim da sessão), "X / Y", o zoom do web (50% a 300%), o "Baixar" da linha, o "Abrir no programa do sistema" (pela cópia com a marca da internet, 4.21), o "Fechar (Esc)" com o foco de volta ao campo e os textos de erro do web; o "Abrir" da linha do PDF abre este visualizador; `65a9838`, `d6d6ea9` e `044ba64`; testes `app/rust/tests/visualizador_pdf.rs` (`um_pdf_de_tres_paginas_abre_e_navega_e_o_esc_devolve_o_campo`, `o_pdf_estragado_e_o_que_saiu_do_cache_mostram_o_texto_do_web`, `o_fim_da_sessao_fecha_o_visualizador_e_apaga_a_copia_com_o_nome`) e `baixar_arquivos.rs` (`o_abrir_do_pdf_mostra_o_visualizador_do_app_com_o_baixar_da_linha`); registros `2026-11-15-09`, `2026-11-15-11` e `2026-11-15-16`. Faltam, no Aylis, a pílula da página repetida e as cores dela e do fundo fora da paleta (IR-51, sem contorno) e o PDF grande que prende a tela enquanto é lido (IR-52, contorno parcial) |
| ANX-07 | HTML isolado | P3 | ✅ 4.10 · `d9d03f1` | ✅ | navegador padrão a partir de um arquivo temporário (`AppLink.open_url`), sem token nem cookies da sessão, com "Ver fonte" no app (doc 03 §7.12) | F3 | 🟡 4.21: o "Abrir" do HTML entrega ao navegador padrão só o caminho da cópia em `cache\abertos`, com a marca da internet (`ZoneId=3`) e sempre terminada na extensão do tipo (o `.hta` abre como `.hta.html`, sem confirmação), sem o token, o endereço nem os cookies; nada na `Downloads`; o texto do web quando não abre; o "Ver fonte" é o do navegador (Ctrl+U: no desktop, o do web não se aplica); `044ba64`; testes `app/rust/tests/html_isolado.rs` (`o_html_abre_no_navegador_pela_copia_temporaria_sem_o_token_nem_o_endereco`, `o_nome_que_roda_algo_abre_como_html_sem_a_confirmacao_e_o_htm_fica_htm`, com o programa do sistema falso); registro `2026-11-15-16`. Falta ver o navegador de verdade abrir a cópia (nenhum teste o abre; a conferência da segurança na 4.26) |
| ANX-08 | Markdown e Mermaid em blocos (= MSG-15) | P2 | ✅ = MSG-15 (7.9) | 🟡 | = MSG-15 (**IR-03**, **IR-10**) | F4 | ⬜ |
| ANX-09 | Download (salvar, abrir) | P0 | ✅ 4.7 · `core/data` (`DownloadsRepositorio`) | ✅ | `SaveDialog`; **app**: copiar do cache, Mark-of-the-Web, identificador validado (DSK-31); arrastar para o Explorer: IR-27 (P3) | F3 | ✅ 4.10: a linha do arquivo na bolha (o ícone do tipo, o nome, o "Abrir" do PDF, do HTML e dos do Office, o "Baixar" e o "Salvar como…"); a cópia do cache, nunca movida, para a `Downloads\Conversa` com o nome sanitizado, sem repetir nem escrever por cima, e o `Zone.Identifier` (`ZoneId=3`, sem a URL assinada) pelo `conversa-sistema`; a confirmação "Baixar este arquivo?" nos tipos perigosos; o aviso "Arquivo salvo" com o "Abrir" e o "Abrir pasta"; o "Não foi possível baixar"; `6df9055`; testes `app/rust/tests/baixar_arquivos.rs` (`o_baixar_copia_do_cache_para_a_pasta_com_a_marca_da_internet_e_o_aviso_abre_o_arquivo_e_a_pasta`, `o_tipo_perigoso_pede_confirmacao_antes_e_o_aviso_nao_oferece_o_abrir`, `o_salvar_como_grava_onde_a_pessoa_escolheu_e_o_anexo_que_o_servidor_nao_tem_avisa`) e, à mão, o `Get-Item -Stream *` com o `ZoneId=3` no arquivo salvo; registro `2026-11-15-02`. O arrastar para o Explorer é a IR-27 (P3, não bloqueia) |
| ANX-10 | Player de áudio (um por vez, posição, onda, "não ouvido") | P0 | ✅ 4.5 · `core/media` (`PlayerAudio`) · `1ceaad0`, `2f0b29d` | ⬜ | `MediaPlayer` e `Waveform` ✅ para M4A e MP3; **IR-07**: a voz gravada no web (`audio/webm`, Opus) não toca | F3 | 🟡 4.8: o `PlayerAudio` único do `conversa-midia` (um áudio por vez, a posição, "atual / total"), que toca também o WebM/Opus do web pela `FonteOpus` (o contorno da IR-07); a bolha com o *play*/pausa, a roda do download, a barra que busca e o não ouvido em verde, com o `POST /mensagem/reproduzir` uma vez, no primeiro *play* do áudio de outra pessoa; para ao sair da conversa; com a `intensidade` do servidor, a barra é a onda, pintada até a posição (4.19); o texto de antes do áudio fica em cima dele (o contorno da IR-67); `759d4ec`, `0ba03b6`, `d6d6ea9` e `8ef3573`; testes `app/rust/tests/audio_no_chat.rs` (`o_do_bruno_baixa_toca_e_deixa_de_ser_verde_com_um_post_so`, `um_por_vez_e_no_fim_o_tempo_volta_ao_total_que_o_player_achou`, `com_a_onda_gravada_a_barra_e_a_onda_e_sem_ela_a_barra_fina`), `conversa-midia/tests/player.rs` (`um_audio_por_vez_com_a_posicao_e_a_duracao`) e `conversa-dados/tests/reproduzidas.rs` (`o_banco_marca_na_hora_e_o_post_vai_uma_vez`); registros `2026-11-15-03`, `2026-11-15-05`, `2026-11-15-11` e `2026-11-15-33`. Faltam alguém ouvir um áudio gravado no web, com a duração certa e o "Ouvida" no web (👤), parar ao entrar em chamada (Etapa 6) e a IR-07 no Aylis (sem commit) |
| ANX-11 | Gravação de áudio (segurar, travar, pausar, ouvir antes) | P0 | ✅ 4.6 · `core/media` (`GravadorAudio`) · `399bae5`, `2f0b29d` | 🟡 | `Microphone`, `RecordButton`, `LevelMeter` ✅; só grava WAV na memória: **IR-08** (comprimido) | F3 | 🟡 4.9: o "Gravar áudio" no campo vazio, com a permissão `audio`: segurar 300 ms e soltar envia; o clique curto (ou sair do botão segurando, ou o teclado) trava a barra com "Descartar", "Pausar gravação", "Ouvir gravação" e "Enviar áudio"; o `GravadorAudio` do `conversa-midia` em trechos, com o microfone só enquanto grava (atrás do `Microfone`, com o falso nos testes); tipo 5 `audio-<ms>.wav`, com a duração e a onda da 4.19; `a40b0f0`; testes `app/rust/tests/gravacao_no_chat.rs` (`segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso`, `o_clique_curto_trava_e_a_barra_pausa_ouve_continua_e_envia_os_trechos_juntos`, `descartar_nao_manda_nada_e_apaga_os_trechos`) e o da regra dos 300 ms (`a_regra_dos_300_ms_segurar_envia_e_o_clique_curto_trava`); registro `2026-11-15-12`. Faltam o formato comprimido (IR-08; hoje o WAV mono, ~11 MB por minuto), a pausa sem fechar o microfone (IR-56; hoje os trechos) e uma gravação de verdade tocada no web e no Android, com a onda no web (👤, 4.9 e 4.19) |
| ANX-12 | Transcrição de áudio | P1 | ✅ 4.8 · `f5d1501`, `db8bc35` | ✅ | — | F3 | 🟡 4.13: o `TranscricoesRepositorio` (o `PUT /anexo/transcricao` e o `GET` a cada 3 s, o texto em todas as mensagens com o mesmo áudio, desligado pelo `GET /recursos` ou pelo 400); embaixo de cada áudio, o texto, "Transcrevendo..." com a roda, o "Transcrever"/"Tentar de novo" e o erro; sem o transcritor, o botão some e o já transcrito fica; `a36b7e6`; testes `app/rust/tests/audio_no_chat.rs` (`transcrever_desliga_o_botao_mostra_a_roda_e_o_texto_chega_embaixo_do_audio`, `sem_transcritor_o_botao_some_e_o_ja_transcrito_continua`) e `conversa-dados/tests/transcricoes.rs` (`pedir_acompanhar_a_cada_intervalo_e_gravar_o_texto_em_todas_as_mensagens_com_o_audio`); registro `2026-11-15-04`. Falta o texto de um transcritor de verdade no servidor de desenvolvimento (👤) |
| ANX-13 | Página de Anexos (filtros, grade, paginação) | P2 | 🟡 8.6 · `feature/chat` (`AnexosDaConversaTela`) · falta a de todas as conversas (FC-424) | ✅ | `VirtualList` em grade (`columns`) | F7 | ⬜ |
| ANX-14 | URLs assinadas e renovação | P0 | ✅ 4.3 | ✅ | **app** | F3 | ✅ 4.5: o `DownloadsRepositorio` (o `GET /anexo` → `{url}`, guardada por identificador até 1 min antes dos 600 s; o 403 do MinIO e o 400 do Garage pedem outra uma vez, sem laço, também no `PUT` do envio; o 404 não renova); o download sem o token para um temporário, com o SHA-256 conferido antes de entrar no cache; só `^[0-9a-f]{64}$` vira caminho, cache ou URL (o `IdentificadorDeAnexo`, S45); o envio pronto deixa a URL de leitura (4.2); `e280e0e`, `2a57a98` e `fbc6549`; testes `conversa-dados/tests/downloads.rs` (`a_url_fica_guardada_ate_1_min_antes_dos_600_s`, `a_url_vencida_e_trocada_por_outra_uma_vez`, `a_url_vencida_do_garage_e_trocada_por_outra_uma_vez`, `o_identificador_que_nao_e_sha256_e_recusado_sem_pedido_e_sem_arquivo`, `o_arquivo_corrompido_no_download_nao_entra_no_cache`) e `anexos.rs` (`o_que_ja_estava_pronto_deixa_a_url_de_leitura_para_a_bolha`); registros `2026-11-14-08`, `2026-11-15-10` e `2026-11-15-31` |
| ANX-15 | Pré-visualização de imagem antes de enviar | P3 | ✅ a fila de anexos mostra a prévia (4.2) | ✅ | `ImageView` | — | ✅ 4.3 e 4.24: a faixa de anexos acima do campo mostra a miniatura de cada imagem antes de enviar (o ícone do tipo nos outros arquivos), e a foto da câmera aparece na prévia, com a legenda, antes do "Enviar"; `83a3f2b` e `7a5df17`; testes `app/rust/tests/envio_de_anexos.rs` (`os_arquivos_escolhidos_entram_na_faixa_na_ordem_e_vao_com_o_texto`) e `camera_no_chat.rs` (`a_foto_vai_em_jpeg_com_a_legenda_depois_numa_mensagem_so`); registros `2026-11-14-07` e `2026-11-15-13` |
| ANX-16 | Visualizador do Office (`.docx`, `.xlsx`, `.pptx`) | P3 | ➖ no celular, "Abrir com…" | 🟡 | `DocViewer` (planilhas; DOCX e ODT só o texto; sem PPTX); o resto abre no programa do sistema; visualizador próprio ou programa do sistema: decisão (doc 03 §7.12) | F3 | 🟡 4.25 (pela E6): o "Abrir" do `.docx` e do `.xlsx` abre o `frmVisualizadorOffice` (no molde do de PDF: o nome, o "Baixar" da linha, o "Abrir no programa do sistema" e o "Fechar (Esc)"), com o `DocViewer` do Aylis lendo a cópia para abrir, com a marca da internet; o `.pptx` vai ao programa do sistema; "Preparando o documento..." e o texto do web quando não lê; `64b64d2`; testes `app/rust/tests/visualizador_office.rs` (`a_planilha_e_o_texto_abrem_no_app_pela_copia_para_abrir`, `o_pptx_vai_ao_programa_do_sistema_e_o_estragado_mostra_o_texto_do_web`) e `baixar_arquivos.rs` (`o_abrir_do_docx_mostra_o_visualizador_do_office_e_o_abrir_dele_entrega_a_copia`); registro `2026-11-15-19`. Do DOCX, só o texto, sem imagens, formatação nem páginas, e o PPTX fora do app: falta a IR-59 no Aylis (P3, sem commit; o contorno é o "Abrir no programa do sistema" na barra) |
| ANX-17 | Espaço usado | P3 | ✅ 8.3 · `feature/config` (`Armazenamento`) · `08e2e77` | ✅ | — | F7 | ⬜ |
| ANX-18 | Velocidade do áudio (1x a 3x) | P3 | ✅ 4.5 · `08e2e77` | 🟡 | **IR-09** | F8 | ⬜ |
| ANX-19 | Áudios em sequência | P3 | ✅ 4.5 · `core/model` (`AudiosEmSequencia`) · `8935111` | ✅ | `on_end` do `MediaPlayer` (`iron-media/src/components.rs:95`) | F3 | ✅ 4.20: o áudio que termina toca o próximo da mesma mensagem ou o primeiro da mensagem de baixo (sem áudio nela, ou oculta, para), pelo caminho do clique, que baixa e marca o ouvido; o áudio pedido, tocado de novo ou pausado antes do tique tem a vez (o `proximo_audio` do `conversa-modelo`, o porte do `AudiosEmSequencia.kt`); `b447c26`; testes `conversa_modelo::audio` (`o_seguinte_da_mesma_mensagem_vem_antes_da_mensagem_de_baixo`, `para_quando_a_mensagem_de_baixo_nao_tem_audio_ou_esta_oculta`) e `app/rust/tests/audio_no_chat.rs` (`o_audio_que_termina_toca_o_seguinte_da_mensagem_e_depois_o_de_baixo`, `a_sequencia_nao_passa_na_frente_do_audio_pedido_no_meio`); registro `2026-11-15-06` |
| ANX-20 | Câmera no "+": foto ou vídeo, com prévia e legenda | P3 | ✅ 4.2 · `feature/chat` (`CameraDoCampo`) · `0128e8a` | 🟡 | `CameraView`: foto ✅; vídeo com áudio **IR-08** | F3 | 🟡 4.24 (a foto): o "+" com "Arquivo" e "Câmera" (com a permissão `imagem` e uma câmera ligada; senão, o diálogo direto); o `frmCamera` com o `CameraView` do Aylis atrás de uma interface (o falso nos testes): a câmera só liga pelo clique e desliga ao tirar a foto, ao fechar, no Esc e com o chat que fecha; o quadro PNG vira o JPEG 92 do web fora da tela (`foto-<ms>.jpg`, o contorno da IR-57); a prévia com "Adicione uma legenda...", "Refazer" e "Enviar", que manda a foto e depois a legenda numa mensagem só; `7a5df17`; testes `app/rust/tests/camera_no_chat.rs` (`o_mais_tem_arquivo_e_camera_e_a_camera_so_liga_pelo_clique`, `a_foto_vai_em_jpeg_com_a_legenda_depois_numa_mensagem_so`, `refazer_apaga_a_foto_e_liga_de_novo_e_o_esc_fecha_sem_mandar_nada`) e `conversa-dados/tests/envio_com_anexos.rs` (`a_legenda_da_camera_vai_depois_da_foto`); registro `2026-11-15-13`. Faltam o vídeo com áudio (⛔ IR-57 e IR-08) e uma foto de verdade chegando ao web com a legenda depois (⚠️ 👤: a webcam liga) |

### 2.6 PES — Pesquisa (2)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| PES-01 | Pesquisa na conversa (inclui os chats das ligações) | P1 | ✅ 8.2 · `feature/chat` (`PesquisaNaConversa`) · `28cef66`, `923297f` | 🟡 | `Edit` no cabeçalho e `Label` com `highlight` ✅; ir até o resultado **IR-01** | F7 | ⬜ |
| PES-02 | Pesquisa em todos os chats | P1 | ✅ 8.2 · `feature/pesquisa` (`PesquisaTela`) · `28cef66` | ✅ | `VirtualList`, `Label` com `highlight` | F7 | ⬜ |

### 2.7 CHA — Chamadas (27)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| CHA-01 | Iniciar chamada de voz ou de vídeo | P0 | ✅ 6.4 · `feature/chamada` (`Ligar`, `GerenciadorChamadas`), `core/webrtc` · `cf43b1f` | ✅ | botões; mídia pela **ext** `libwebrtc` (ADR 0004, protótipo P3) | F6 | ⬜ |
| CHA-02 | Iniciar compartilhando a tela | P3 | ⬜ etapa 9 | 🟡 | seletor de tela no **app**; captura pela **ext** (`desktop_capturer` da libwebrtc); vídeo **IR-25** | F6 | ⬜ |
| CHA-03 | Chamada recebida (toque, aviso, janela, 30 s) | P0 | ✅ 6.5 · `feature/chamada` (`SistemaChamada`) | 🟡 | form próprio `topmost` e toque em loop ✅; toast de chamada **IR-19**; piscar **IR-20** | F6 | ⬜ |
| CHA-04 | Atender (sem mídia se falhar; "Atender só assistindo") | P0 | ✅ 6.5 | ✅ | mídia pela **ext** `libwebrtc` | F6 | ⬜ |
| CHA-05 | Recusar | P0 | ✅ 6.5 | ✅ | **app** | F6 | ⬜ |
| CHA-06 | Ocupado → recusa automática com `nao_atendeu` | P0 | ✅ 6.6 · `ceeec72` | ✅ | **app** (`conversa-chamada`) | F6 | ⬜ |
| CHA-07 | Atendida ou recusada em outro aparelho (WS 53/54) | P0 | ✅ 6.6 · `ceeec72` | ✅ | **app** | F6 | ⬜ |
| CHA-08 | Chamadas pendentes ao conectar (> 25 s → perdida) | P0 | ✅ 6.6 · `ceeec72` | ✅ | **app** | F6 | ⬜ |
| CHA-09 | Cancelar enquanto chama | P0 | ✅ 6.2 · `ceeec72` | ✅ | **app** | F6 | ⬜ |
| CHA-10 | Entrada e saída dos outros, fim, sincronização a cada 4 s | P0 | ✅ 6.7 · `ceeec72` | ✅ | **app** | F6 | ⬜ |
| CHA-11 | Controles (microfone, câmera, saída, sair; "Conectando o vídeo...") | P0 | ✅ 6.9 · `feature/chamada` (`TelaChamada`) · `5b4032f` · falta o teste com TalkBack em aparelho | 🟡 | botões e `Switch` ✅; vídeo nos tiles **IR-25**; mídia pela **ext** `libwebrtc` | F6 | ⬜ |
| CHA-12 | Modos de exibição (grade, destaque, tela única) | P1 | ✅ 6.11 · `cf43b1f` | 🟡 | layout dos tiles ✅; vídeo **IR-25** (quadros da **ext** `libwebrtc`) | F6 | ⬜ |
| CHA-13 | Janela flutuante e barra da chamada | P1 | ✅ 6.12 (Picture-in-Picture) · `add5196` | ✅ | form `topmost`, sem borda (`TitleBar`), arrastável e redimensionável (doc 03 §7.6) | F6 | ⬜ |
| CHA-14 | Adicionar participante | P1 | ✅ 6.13 | ✅ | — | F6 | ⬜ |
| CHA-15 | Compartilhar a tela (com o áudio do sistema) | P2 ↑ | ⬜ etapa 9 | 🟡 | captura pela **ext** (`desktop_capturer` da libwebrtc; áudio do sistema por *loopback*: a conferir); seletor no **app**; vídeo **IR-25** | F6 | ⬜ |
| CHA-16 | Troca de áudio para vídeo (WS 56, "Apenas assistir / Transmitir também", 15 s) | P1 | ✅ 6.11 · `cf43b1f`, `af5d9e1` | 🟡 | diálogo com prazo ✅; vídeo **IR-25** (câmera pela **ext** `libwebrtc`) | F6 | ⬜ |
| CHA-17 | Ponteiro remoto (WS 57; `escolhendo`, `vendo`) | P2 | ✅ 6.13 · `5b4032f` | 🟡 | enviar com o mouse ✅; desenhar por cima do vídeo **IR-25** | F6 | ⬜ |
| CHA-18 | Chat da chamada | P2 | ✅ 6.13 · `18495c2` | ✅ | painel lateral (`Splitter`, `SideSheet`) | F6 | ⬜ |
| CHA-19 | Indicador de fala | P2 | ✅ 6.13 · `core/webrtc` (`DetectorDeFala`) | ✅ | anel no tile e no `Avatar`; nível pela **ext** (`audioLevel` da `libwebrtc`) | F6 | ⬜ |
| CHA-20 | Qualidade da chamada (ruído, eco, ganho, bitrate, resolução, fps) | P2 | ✅ 8.5 · `feature/config` (`QualidadeChamadas`) · `705ee2e` | ✅ | form; o cancelamento de eco em si é obrigatório (doc 07 §8, critério 6) e vem da **ext** (APM da `libwebrtc`) | F7 | ⬜ |
| CHA-21 | Somente recepção | P2 | ✅ 6.13 | ✅ | mídia pela **ext** `libwebrtc` | F6 | ⬜ |
| CHA-22 | Histórico de chamadas (abas, filtros, "ligar de novo") | P0 | ✅ 6.10 · `feature/chamada` (`HistoricoChamadas`) · `b952923` | ✅ | `TabControl`, `VirtualList` | F6 | ⬜ |
| CHA-23 | Áudio remoto estável (independe da janela) | P0 | ✅ 6.12 · `add5196` | ✅ | **ext** (ADM da `libwebrtc`, WASAPI) | F6 | ⬜ |
| CHA-24 | Chat completo da chamada | P2 | ✅ 6.13 · `3a9f39d` | ✅ | o form do chat num painel (`Frame`); depende do MSG-01 (IR-01) | F6 | ⬜ |
| CHA-25 | Convidados fora da chamada na grade ("Chamando...", "Chamar de novo") | P2 | ✅ 6.13 · `15844e4` | ✅ | tiles | F6 | ⬜ |
| CHA-26 | Chat da ligação só leitura (bolha e histórico) | P2 | ✅ 3.5, 6.10 · `e773a8e` | ✅ | — | F6 | ⬜ |
| CHA-27 | Chamada já conectada enquanto toca (pré-conexão) | P2 ↑ | 🟡 6.x (FC-729) · `f2e2b10`: atende já publicando; não prepara a chamada durante o toque | ✅ | **app** (`GerenciadorChamadas`; doc 03 §5.10) com a **ext** `libwebrtc`; decisão: publicar enquanto toca abre microfone e câmera antes de atender; o mínimo é pré-assinar mudo e publicar no clique (doc 03 §7.12) | F6 | ⬜ |
| **Gravação** | Publicar o vídeo em H264/VP9 (o MediaMTX não grava VP8) | P0 | ✅ 6.1 · `cf43b1f` | ✅ | **ext** `libwebrtc` (preferência de codec; doc 07 §3.7) | F6 | ⬜ |

> A linha **Gravação** não é um ID do doc 03 (vem da matriz do Android) e fica fora das contagens.

### 2.8 SIP — Telefonia (ramal) (6)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| SIP-01 | Ramal (só leitura: ramal, estado do registro, "Reconectar") | P2 | ⬜ etapa 9 | ✅ | form | F8 | ⬜ |
| SIP-02 | Registro automático | P3 | ⬜ etapa 9 · spike Linphone × PJSIP pendente | ✅ | **ext**: pilha SIP sobre WSS — a conferir (não há decisão; nada de GPL ligado, D19) | F8 | ⬜ |
| SIP-03 | Discador com DTMF | P3 | ⬜ etapa 9 | ✅ | form pequeno `topmost` e arrastável (doc 03 §7.7) | F8 | ⬜ |
| SIP-04 | Chamada SIP recebida | P3 | ⬜ etapa 9 | ✅ | a janela de chamada recebida (CHA-03); mídia pela **ext** `libwebrtc` | F8 | ⬜ |
| SIP-05 | Mídia do SIP pelo STUN e TURN do PABX | P3 | ⬜ etapa 9 | ✅ | **ext** `libwebrtc` | F8 | ⬜ |
| SIP-06 | Ramal de cada pessoa pelo administrador (permissão `sip`) | P3 | ⬜ etapa 9 (FC-817) | ✅ | form | F8 | ⬜ |

### 2.9 NOT — Notificações (6)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| NOT-01 | Som de mensagem (menos a conversa aberta e focada, e as arquivadas) | P0 | ✅ 5.4 · `app/notificacoes` (`NotificadorMensagens`) · `199ce1b` | ✅ | `MediaPlayer` (`notification.mp3`); "janela focada" pelo foco do form (doc 03 §7.11) | F5 | ⬜ |
| NOT-02 | Notificação por conversa (título, corpo resumido, avatar, ações) | P0 | ✅ 5.4 · `ef281e4`, `6f9a298` | 🟡 | `Notification` (toast, substituir por id, `on_click`) ✅; "Responder" digitado **IR-19**; AUMID **IR-23** | F5 | ⬜ |
| NOT-03 | Fechar a notificação ao ler ou arquivar | P1 | ✅ 5.6 · `199ce1b` | ✅ | `cancel(id)` do toast (`iron-platform-winit/src/notify.rs:131`); tirar da Central de Notificações: a conferir | F5 | ⬜ |
| NOT-04 | Avisos com o app em segundo plano (no web e no Android: push FCM) | P1 ↓ | 🟡 5.9 (A): conexão própria em segundo plano, `f4a9be3`; FCM ⛔ (5.1) | ➖ | sem FCM no desktop: app residente na bandeja (DSK-03, DSK-08) com o socket aberto e *polling* com o socket fechado pela regra D14 (DSK-36) | F5 | ⬜ |
| NOT-05 | Notificação de chamada | P0 | ✅ 6.5 · `ceeec72` | 🟡 | janela `topmost` ✅; toast de chamada **IR-19**; piscar **IR-20** | F6 | ⬜ |
| NOT-06 | Pedido de permissão (notificação, microfone, câmera) | P2 ↓ | ✅ 5.3 e a tela Permissões (8.5, `ee1237c`) | ➖ | app Win32 não tem pedido de permissão por app: estado na Privacidade do Windows e `ms-settings:` (CFG-04) | F7 | ⬜ |

### 2.10 PRE — Presença (3)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| PRE-01 | Presença: ativo, ausente, offline (`GET /contatos/presenca`, WS 60) | P0 | ✅ 2.11 · `core/data` (`PresencaRepositorio`) · `c7bef01` | ✅ | `Avatar` (`presence`) | F1 | 🟡 2.15: o `PresencaRepositorio` com a lista a cada conexão e o WS 60 (o estado, ou o `online` do servidor antigo; o `visto_em` que não vem fica o de antes); a bolinha verde e a amarela na direta da lista, nos contatos da "Nova conversa" e nos participantes do painel do grupo, e o offline sem bolinha; testes `crates/conversa-dados/tests/presenca.rs`, `app/rust/tests/presenca.rs` e os de unidade (provocados). Faltam o cabeçalho do chat (Etapa 3) e a conferência com o web (👤); registro `2026-11-13-03` |
| PRE-02 | Presença enviada pelo cliente (WS 63) e o próprio status | P0 ↑ | ✅ 2.11 · `core/data` (`UsoDoApp`) · `c7bef01`, `7726b40` | ⬜ | **IR-18** (bloqueio, ociosidade, suspensão; contorno pelo `hwnd`); janela visível, minimizada ou na bandeja pelo form; regra no **app** (DSK-34) | F1 | 🟡 2.15: o próprio status no avatar da barra (verde, amarelo ou o cinza do offline, `presence_offline`), com "Para os outros você aparece ..." na dica do botão; sem o socket, o meu fica offline (o `onclose` do web); registro `2026-11-13-03`. 🟡 2.16: o WS 63 só quando muda, depois do meu WS 60 em cada conexão (W6), pela janela à mostra (minimizar e restaurar no form), o bloqueio da sessão e os 30 s parado (`UsoDoApp`, `crates/conversa-dados/src/uso.rs`); testes `crates/conversa-dados/tests/minha_presenca.rs`, `app/rust/tests/minha_presenca.rs` e os de unidade com o relógio controlado (provocados); registro `2026-11-13-04`. Faltam a conversa aberta (Etapa 3), a bandeja (2.19), várias janelas (E4, Etapa 9) e a conferência com o web (👤) |
| PRE-03 | "Visto por último" e "nesta conversa" | P2 | ✅ 2.11 · `7726b40` | ✅ | — | F1 | 🟡 2.21: o `subtitulo_presenca` no `conversa-modelo` ("nesta conversa", "ativo agora", "ausente" e o "visto por último" de hoje, de ontem ou com a data, no fuso do dia em que foi; com o visto no ausente e no "nesta conversa" com a pessoa ausente, web `17c49a4`), com os casos do Kotlin; quem está com cada conversa aberta no `PresencaRepositorio` (o `GET /conversa/presentes` da conversa que a tela abre, cada WS 63, e de novo a cada conexão); o "nesta conversa" nos participantes do painel do grupo; testes `crates/conversa-dados/tests/presentes.rs` e `app/rust/tests/presenca.rs`; registro `2026-11-13-09`. No cabeçalho do chat desde a 3.2; no fecho da Etapa 3, o ausente com a direta aberta fica "nesta conversa · visto por último hoje às HH:MM" (`app/rust/tests/chat.rs`, `o_ausente_com_a_conversa_aberta_mostra_quando_foi_visto`, 3 provocações; registro `2026-11-15-07`). Falta o B parado 30 s num web de verdade (👤) |

### 2.11 ATV — Atividades (5)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| ATV-01 | Tela de atividades | P1 | ✅ 8.1 · `feature/atividades` (`AtividadesTela`) · `84a6ec3`, `2219208` | ✅ | `VirtualList` | F7 | ⬜ |
| ATV-02 | Contador de novas (WS 61) | P1 | ✅ 8.1 · `84a6ec3` | ✅ | `Badge` na `NavigationRail` | F7 | ⬜ |
| ATV-03 | Gerar chamada perdida (`nao_atendeu: true`) | P0 | ✅ 6.5, 6.6 · `ceeec72` | ✅ | **app** | F6 | ⬜ |
| ATV-04 | Concluir a atividade à mão | P1 | ✅ 8.1 · `2219208` | ✅ | — | F7 | ⬜ |
| ATV-05 | Reação vista na tela conclui a atividade | P1 | ✅ 8.1 · `2219208` | ✅ | `VirtualList` (`visible()`) | F7 | ⬜ |

### 2.12 CFG — Configurações e administração (14)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| CFG-01 | Configurações (menus e abas; no desktop, mais Servidor, Notificações e sons, Inicialização) | P1 | ✅ 8.5 · `feature/config` (`ConfiguracoesTela`) · `afd3269` | ✅ | `NavigationRail` ou `TabControl`; Ctrl+, abre (DSK-12) | F7 | ⬜ |
| CFG-02 | Tema claro e escuro | P2 | ✅ 8.5 · `5214cce` (padrão Claro) | 🟡 | paleta clara e escura ✅; seguir o Windows **IR-15** | F7 | ⬜ |
| CFG-03 | Dispositivos (sessão atual; microfones, saídas, câmeras) | P3 | ⬜ fora do TODO (P3) | ✅ | listar: `input_devices`, `AudioOutput`, `cameras()`; "Sessão atual" com o nome do computador, "Desktop", a versão e a plataforma. Para a paridade basta listar (o web não escolhe; doc 03 §7.9); escolher é o DSK-30 | F7 | ⬜ |
| CFG-04 | Permissões | P2 ↓ | ✅ 8.5 · `feature/config` (`PermissoesTela`) · `ee1237c` | ✅ | **app**: estado da Privacidade do Windows e botões `ms-settings:` (`AppLink.open_url`); ler o estado: a conferir (doc 03 §7.9) | F7 | ⬜ |
| CFG-05 | Cores personalizadas | P3 | ➖ só as cores do `cores.md` | ✅ | paleta em execução (`ui.set_palette`); doc 03 §7.9: paridade mínima claro/escuro, com a permissão `cores`; regra do projeto: só as cores de `docs/design/cores.md` | F8 | ⬜ |
| CFG-06 | Qualidade das chamadas (= CHA-20) | P2 | ✅ 8.5 · `705ee2e` | ✅ | = CHA-20 | F7 | ⬜ |
| CFG-07 | Sistema: parâmetros do servidor (permissão `parametros`) | P2 | 🟡 8.5 · `afd3269`, `f427612` · falta a seção "Inteligência artificial" (FC-812) | ✅ | form | F7 | ⬜ |
| CFG-08 | Acessos: permissões por pessoa (permissão `permissoes`) | P2 | ✅ 8.5 · `feature/config` (`AcessosTela`) · `91d5681`, `08e2e77` | ✅ | lista de pessoas que se abre, `CheckBox` | F7 | ⬜ |
| CFG-09 | Privacidade | P2 | ✅ 8.5 · `feature/config` (`PrivacidadeTela`) · `ab62486`, `7726b40` | ✅ | `Switch` | F7 | ⬜ |
| CFG-10 | Temas prontos e cores dos balões | P3 ↑ | ➖ só as cores do FMX | ✅ | troca de tema e paleta em execução (doc 04 §3.2); doc 03 §7.9: temas com tokens sobrepostos gravados localmente; decisão: a regra das cores do projeto | F8 | ⬜ |
| CFG-11 | Usuários: cadastrar pessoas e bots | P3 | ⬜ 8.5 · avaliar (FC-815) | ✅ | form | F7 | ⬜ |
| CFG-12 | Bots de IA (instruções, ferramentas, conhecimento, permissões) | P3 | ⬜ 8.5 · avaliar (FC-815) | ✅ | form | F7 | ⬜ |
| CFG-13 | Ferramentas externas dos bots | P3 | ⬜ 8.5 · avaliar (FC-815) | ✅ | form (`Memo` para o JSON) | F7 | ⬜ |
| CFG-14 | Base de conhecimento dos bots | P3 | ⬜ 8.5 · avaliar (FC-815) | ✅ | `OpenDialog` e lista | F7 | ⬜ |

### 2.13 GER — UX geral (10)

| ID | Funcionalidade | Prioridade | Kotlin | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|---|
| GER-01 | Erro global (mensagens amigáveis) | P0 | ✅ 1.5 · `core/ui` (`AvisosGlobais`) | ✅ | `Snackbar`, `Banner` | F0 | 🟡 `2084d96` e `3f13774`: a faixa de erro (`app/rust/tests/componentes.rs`, `a_faixa_de_erro_aparece_e_o_x_esconde`) e o texto amigável do `ErroApi` (`conversa-rede`, `erro::testes`). Na Etapa 2, ligado às telas dela: o erro em linha no login, no cadastro, no "Criar grupo" e nos dados do grupo, com o texto do servidor ou o amigável (`tela_de_login.rs`, `a_recusa_aparece_no_cartao_e_o_botao_volta`; `tela_de_cadastro.rs`; `criar_grupo.rs`, `sem_a_permissao_a_mensagem_do_servidor_e_o_esc_fecha`; `dados_do_grupo.rs`), a lista com o "Tentar de novo" (`lista_de_conversas.rs`, `o_erro_da_carga_mostra_tentar_de_novo_e_ele_carrega_de_novo`) e a faixa do tempo real (GER-02). O erro ao fixar ou arquivar só volta a ordem do servidor, sem aviso, como o web (`ChatSidebar.vue`, só o `console.error`). Segue em cada tela das próximas etapas |
| GER-02 | Faixa "Conexão em tempo real indisponível" | P1 | ✅ 2.11 | ✅ | `Panel` com `Icon`, `Label` e `Button` (o `Banner` não tem botão de ação) | F1 | 🟡 2.18: o socket ligado e sem conectar há 5 s (fora da regra D14) mostra a faixa no alto da janela, com o "Tentar agora", e busca as mensagens novas e as chamadas pendentes a cada 8 s até voltar (`conversa-dados/tests/sem_tempo_real.rs`, 4 testes; `app/rust/tests/sem_tempo_real.rs`; registro `2026-11-13-06`). Falta o aceite com `docker stop api` (⚠️ 👤) |
| GER-03 | Diálogo de confirmação próprio (variante perigo) | P1 | ✅ 1.5 · `core/ui` (`Dialogos`) | ✅ | `MessageDialog` ou `confirm` (foco em Cancelar nas destrutivas: a conferir) | F0 | ✅ `2084d96`: `app/rust/tests/componentes.rs` (`a_confirmacao_perigosa_comeca_no_cancelar_e_o_esc_cancela`, `o_enter_aciona_o_botao_com_foco`, `um_dialogo_novo_responde_nao_ao_anterior`) |
| GER-04 | Arrastar e soltar arquivos ("Solte para enviar o arquivo") | P1 | ✅ 4.9 (receber compartilhamento) · `1fbfc38` | ✅ | `ui.drop_files`, `FileDropZone` | F3 | 🟡 4.14: o chat dentro de uma `FileDropZone` (escondida sem conversa); arquivos do Explorer por cima da conversa mostram a camada "Solte para enviar o arquivo" (o `frmSoltarArquivos`, sem a frase antiga da prévia), e os soltos vão para a faixa do campo na ordem, pelo caminho do "Anexar", sem enviar; em outra seção, nada; os contornos da IR-54 e da IR-55; `31fd744`; testes `app/rust/tests/arrastar_e_soltar.rs` (`soltar_tres_arquivos_sobre_a_conversa_mostra_a_camada_e_os_poe_na_faixa_na_ordem_sem_enviar`, `solto_fora_da_conversa_entra_sem_a_camada_e_sem_conversa_nada`); registro `2026-11-15-08`. Faltam alguém soltar três arquivos do Explorer de verdade (👤), o solto sobre o campo entrar no ponto do mouse (⛔ IR-55 e o campo completo, FC-415) e as IR-54 e IR-55 no Aylis |
| GER-05 | Menu de contexto (clique direito; menu nativo só nos campos) | P1 ↑ | ✅ toque longo (2.8, 7.1) | ✅ | `PopupMenu` | F1 | 🟡 2.12 (`7e82d0f`): o menu da linha da conversa pelo clique direito no ponto do clique, pelo "Mais opções" da linha sob o mouse e pelo Shift+F10, e o Esc fecha (`app/rust/tests/menu_da_conversa.rs`: `o_mais_opcoes_aparece_so_na_linha_sob_o_mouse_e_abre_o_menu_dela`, `shift_f10_na_linha_com_o_foco_abre_o_menu_e_esc_fecha`; os itens em `fixar_e_arrastar.rs` e `arquivar.rs`). Falta: a tecla Menu (**IR-36**), o foco de volta na linha (IR-37), o menu das mensagens (F4) e a conferência 👤 numa janela de verdade (fecho da Etapa 2, registro `2026-11-13-15`) |
| GER-06 | Tela "Em desenvolvimento" | — | ➖ não replicar | ➖ | não replicar | — | ➖ a 2.1 usa a tela como andaime nas seções que ainda não existem; sai com a etapa de cada uma (conferido no fecho da Etapa 8, 8.27) |
| GER-07 | Avatares com fallback (inicial, inclusive emoji) | P0 | ✅ 1.5 · `core/ui` (`Avatar`) | ✅ | `Avatar` (iniciais e cor pelo nome; inicial que é emoji: a conferir) | F0 | ✅ `2084d96`: `app/rust/tests/componentes.rs` (`os_avatares_mostram_a_inicial_o_emoji_e_a_presenca`) e os testes do grafema no `componentes/avatar.rs` (acento, tom de pele, família, bandeira) |
| GER-08 | Recursos do servidor (`GET /recursos`) | P2 | ✅ 8.8 · `core/data` (`RecursosRepositorio`) · `db8bc35` | ✅ | **app** | F7 | 🟡 4.12: o `RecursosRepositorio`, pelo `Nucleo::recursos()`: o `GET /recursos` no começo de cada sessão e a cada reconexão do socket (S10); sem resposta, fica o que se sabia e tenta de novo a cada 30 s; o fim da sessão esquece; as sugestões de pasta só com a IA (`6ace5ae`) e o "Transcrever" só com o transcritor (4.13); `e09bdac`; testes `conversa-dados/tests/recursos.rs` (`os_recursos_chegam_a_cada_sessao_e_o_fim_da_sessao_esquece`, `cada_reconexao_le_de_novo_e_sem_resposta_fica_o_que_se_sabia_ate_conseguir`) e `app/rust/tests/audio_no_chat.rs` (`sem_transcritor_o_botao_some_e_o_ja_transcrito_continua`); registros `2026-11-14-03` e `2026-11-15-04`. Faltam o resumo, que se esconde sem a IA (Etapa 7), e a conferência no próprio servidor de desenvolvimento, sem o transcritor (👤) |
| GER-09 | Permissões de uso (esconder, travar, mostrar o 403) | P1 | ✅ 8.9 · `core/ui` (`PermissoesDeUsoLocal`) · `946c410` | ✅ | **app**; o 403 no envio já na F2 (doc 07 §3.4) | F7 | 🟡 2.20: o `PermissoesDeUso` no `conversa-modelo` (com o código de cada anexo) e o `GET /usuario/permissoes` a cada sessão e a cada volta da janela, presas ao usuário (`Nucleo::permissoes`); a lista esconde o "Novo grupo" sem a `grupo`; o 403 mostra a mensagem do servidor (`ErroApi`, 1.12); as ações das Etapas 3 a 8 conferem cada uma com a tela delas. Na Etapa 4: o "Anexar" só com algum tipo permitido, e o tipo sem a permissão fica fora da faixa com o motivo (`envio_de_anexos.rs`, `sem_a_permissao_o_tipo_fica_de_fora_com_o_aviso_e_sem_nenhuma_o_anexar_some`); o "Gravar áudio" só com a `audio` (`gravacao_no_chat.rs`, `o_botao_so_aparece_com_o_campo_vazio_e_a_permissao_de_audio`); a "Câmera" do "+" só com a `imagem` (`camera_no_chat.rs`, `sem_a_permissao_de_imagem_ou_sem_camera_o_mais_abre_direto_o_dialogo`) |
| GER-10 | Ocultar a barra de navegação no computador | P3 ↑ | ➖ só no web (tela larga) | ✅ | `NavigationRail` recolhível | F7 | ✅ 2.30 (F1): "Ocultar menu" no pé da barra e a aba "Mostrar menu" no pé da borda esquerda, com o ponto das atividades pendentes; a escolha nas preferências (`menu_oculto`, pelo núcleo). Testes `app/rust/tests/menu_oculto.rs` (sobrevive a reabrir o app), `conversa-dados/tests/menu_oculto.rs` e `conversa-sessao/tests/sessao.rs`, provocados; registro `2026-11-13-13` |

---

## 3. Ajustes ao desktop

### 3.1 Prioridade diferente da do Android

Nas outras 160 linhas a prioridade é a da matriz do Android.

| ID | Android | Desktop | Motivo |
|---|---|---|---|
| AUT-04 | P0 | P1 ↓ | Sem FCM no desktop, o `PATCH /dispositivo` não leva `token_fcm`: só dá nome, modelo e versão ao aparelho, e o app funciona sem ele. É o P1 do FMX. |
| CON-10 | P3 | P2 ↑ | Conversa em janela própria é uso comum no computador (WIN-16, P2 no FMX); no celular era o Bubbles, "avaliar". |
| ENV-02 | P3 | P2 ↑ | Com teclado físico não há o painel de emojis do teclado do celular; os atalhos de texto são o caminho rápido. P2 no FMX. |
| ENV-03 | P3 | P2 ↑ | No celular o teclado do sistema já traz os emojis; no computador o seletor do app é o caminho principal, como no web. P2 no FMX. |
| ENV-09 | P3 | P2 ↑ | Colar texto longo e código (de editor, terminal) é frequente no computador. P2 no FMX. |
| ENV-10 | P3 | P2 ↑ | Pelo mesmo motivo do ENV-09. P2 no FMX. |
| ENV-11 | P2 | P1 ↑ | Captura de tela + Ctrl+V é o jeito comum de mandar imagem no computador. P1 no FMX. |
| ENV-12 | P3 | P1 ↑ | Teclado físico: Enter envia e Shift+Enter quebra a linha; sem isso o campo não serve. No Android não se aplicava (Kotlin ➖); P2 no FMX. |
| ENV-23 | P2 | P1 ↑ | Mesma prioridade do FMX (P1): no computador se troca de conversa com o texto pela metade. |
| CHA-15 | P3 | P2 ↑ | Compartilhar a tela é uso típico do computador, e o doc 07 põe a "tela por ação explícita" na F6; continua fora do corte (P2). |
| CHA-27 | P3 | P2 ↑ | O `GerenciadorChamadas` do desktop nasce agora (porte do Kotlin, D17): fazer a pré-conexão do web (doc 03 §5.10) desde o início custa menos que encaixar depois; o Kotlin só tem a metade (FC-729). |
| NOT-04 | P0 | P1 ↓ | Sem FCM no desktop: o aviso em segundo plano é o app residente na bandeja com a regra D14 (DSK-03, DSK-08, DSK-35, DSK-36), já P0 nos DSK. P1 no FMX. |
| NOT-06 | P0 | P2 ↓ | App Win32 não tem pedido de permissão por app como o do Android 13; só mostrar o estado e levar à Privacidade do Windows (CFG-04). P2 no FMX. |
| PRE-02 | P1 | P0 ↑ | O tipo 63 com `conversa_id: null` é parte da regra D14 (doc 08 §2.2, item 2): sem ele, o usuário aparece com a conversa aberta o dia todo e o contorno de S2/S18 não fecha. Entra no corte. |
| CFG-04 | P1 | P2 ↓ | Como o NOT-06: a tela só mostra o estado da Privacidade do Windows e abre o `ms-settings:`. P2 no FMX. |
| CFG-10 | — | P3 ↑ | Não se aplicava no Android (só as cores do `cores.md`). O Iron troca a paleta em execução, mas a regra do projeto continua: P3 até o responsável decidir. |
| GER-05 | — | P1 ↑ | O clique direito é o caminho principal das ações no computador (no Android, o toque longo, sem linha própria). P1 no FMX. |
| GER-10 | — | P3 ↑ | Só existe no web com tela larga, e o desktop é sempre tela larga. No Android não se aplicava. |

### 3.2 Fase diferente da do Android

| ID | Android | Desktop | Motivo |
|---|---|---|---|
| CON-14 | F7 | F4 | o doc 07 põe os resumos na F4 |
| MSG-22 | F4 | F2 (contador) · F4 | o doc 07 põe as respostas de postagem na F2; o contador é o FC-316 do Kotlin |
| MSG-25 | F3 | F7 | o doc 07 põe o mapa na F7 |
| ENV-12 | — | F2 | vai junto do envio (ENV-01) |
| ENV-30 | F4 | F7 | o doc 07 põe o mapa na F7 |
| ANX-18 | F3 | F8 | o doc 07 põe o IR-09 na F8 |
| CHA-02 | F8 | F6 | o doc 07 põe a tela por ação explícita na F6 |
| CHA-15 | F8 | F6 | o doc 07 põe a tela por ação explícita na F6 |
| CHA-17 | F8 | F6 | o doc 07 põe o ponteiro na F6 |
| NOT-06 | F1 | F7 | sem pedido de permissão no primeiro uso; fica com as configurações (CFG-04) |
| CFG-10 | — | F8 | extra, depende de decisão |
| GER-05 | — | F1 | vem com o menu da lista de conversas (CON-05) |
| GER-10 | — | F7 | vem com as configurações de aparência; 🆕 entrou antes, na F1 (TODO 2.30, registro `2026-11-13-13`): é só a barra e uma preferência, sem tela de configuração |

### 3.3 DSK diferente do WIN

| DSK | WIN (prioridade · fase) | DSK (prioridade · fase) | Motivo |
|---|---|---|---|
| DSK-03 | P0 · F1 | P0 · F0 | Fase: o doc 07 põe a bandeja na F0 ("app Iron vazio (tema, janela, bandeja)"). |
| DSK-09 | P1 · F0 | P0 ↑ · F0 | Prioridade: dois processos são dois sockets do mesmo usuário, o que quebra a regra D14 (DSK-39) e repete sons e toasts (S47); o doc 07 põe o IR-16 na F0. |
| DSK-14 | P2 · F5 | P0 ↑ · F1 | Prioridade e fase: é a base da regra D14 (DSK-34, DSK-35) e do MSG-04; o doc 07 põe a regra D14 na F1 e o IR-18 na F0. |
| DSK-18 | P1 · F0 | P1 · F0 (AUMID) · F8 | Fase: o AUMID do atalho vem na F0 (IR-23); o instalador assinado, na F8 (doc 07 §7). |
| DSK-23 | P0 · F1 | P0 · F0 | Fase: o doc 07 põe a "sessão DPAPI" na F0. |
| DSK-24 | P0 · F1 | P0 · F0 | Fase: o doc 07 põe o `RealtimeClient` "conectando com reconexão" na F0. |
| DSK-25 | P0 · F0 | P2 ↓ · F0 | Prioridade: no FMX o P0 vinha dos 64 bits, que agora são o DSK-26; o Iron já tem `border_style = custom` + `TitleBar`, e a barra do sistema também serve. |
| DSK-28 | P3 · F8 | P3 · F5 (protocolo) · F8 | Fase: o protocolo (IR-17) vem na F5 com o *deep link*; o resto, na F8. |
| DSK-31 | P2 · F3 | P0 (identificador validado) ↑ · P2 (cache) · F3 | Prioridade: validar o identificador do anexo é critério de aceite global (doc 07 §8, item 2) e S45 🔒; o cache com limite continua P2. |

---

## 4. Requisitos próprios do desktop (DSK)

O que o desktop precisa e o doc 03 não tem (o web não roda como app residente). DSK-nn = WIN-nn para os 33 primeiros, na mesma ordem; o texto foi generalizado (sem Delphi nem FMX). Os DSK não entram nas contagens das funcionalidades; têm a própria na §5.7. Coluna "Desktop hoje": como na §2, com a evidência na célula (desde o fecho da Etapa 1).

### 4.1 DSK-01 a DSK-33 (= WIN-01 a WIN-33)

| ID | Requisito | Prioridade | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|
| DSK-01 | Configurar o servidor: um campo "Endereço do servidor" do qual derivam `/api/`, `/ws/` (com a barra final) e `/webrtc/`; "Testar conexão" (401 com `{error}` sem token prova que é o Conversa); assistente na primeira execução e aba "Servidor" depois; trocar de servidor = sair da conta | P0 | ✅ | **app** (`ServerConfig`, doc 07 §3.1); form do Iron | F0 | 🟡 `bdc211f`: a derivação e o "Testar conexão" (`conversa-rede`: `servidor::testes`, `tests/servidor.rs`) e o assistente na primeira execução (`app/rust/tests/assistente_do_servidor.rs`); faltam "trocar de servidor = sair da conta" (2.4) e a aba "Servidor" (FC-804) |
| DSK-02 | TLS com validação sempre ligada, pelas raízes do sistema; no desenvolvimento, a CA do mkcert instalada no repositório do usuário; nada de "aceitar tudo"; a mesma pilha para REST, WebSocket e mídia | P0 | ✅ | **ext** `rustls` + `rustls-platform-verifier` (D10, D11); protótipo P2 com o certificado do mkcert (doc 07 §10); o `curl` do Windows recusa esse certificado pela checagem de revogação, e o verificador escolhido não pode fazer o mesmo (doc 04 §3.1) | F0 | 🟡 `2a2d397`: REST e WebSocket pela mesma pilha, sem jeito de aceitar tudo (`conversa-rede/tests/tls.rs`: `o_rest_recusa_o_certificado_autoassinado`, `o_websocket_recusa_o_certificado_autoassinado`, `conecta_ao_servidor_de_desenvolvimento_pela_ca_do_mkcert`; `certificado_sempre_validado.rs`); a mídia na F6 |
| DSK-03 | Ícone na bandeja: menu "Abrir Conversa", "Não perturbe" e "Sair do Conversa"; dica e selo com as não lidas; clique abre, clique direito mostra o menu; volta sozinho se o Explorer reiniciar | P0 | ✅ | `TrayIcon` (`badge`, `menu_items`); voltar depois do reinício do Explorer: a conferir | F0 | 🟡 `52fc22f` e `45b089c`: a bandeja com "Abrir Conversa" e "Sair do Conversa"; 2.19: o clique traz a janela, e a dica diz quantas não lidas, sem as arquivadas (`app/rust/tests/bandeja.rs`); a volta depois do Explorer é do `tray-icon` 0.25.1 (o `TaskbarCreated`), a ver na máquina (⚠️ 👤); faltam o "Não perturbe" (FC-614) e o selo (FC-616, F5) |
| DSK-04 | Fechar (X, Alt+F4) esconde na bandeja (aviso na primeira vez, configurável); "Sair do Conversa" encerra de verdade (sai da chamada, fecha o socket); "Sair da conta" é outra coisa (AUT-05) | P0 | 🟡 | **app** (`on_close_query` + esconder: no Iron, fechar o form principal encerra o app; doc 04 §3.5) | F1 | 🟡 2.19: o X e o Alt+F4 escondem na bandeja (o `fechar_para_a_bandeja` das preferências, ligado por padrão), com o aviso na primeira vez pela notificação do Windows (a marca nas preferências); o socket segue, e a presença vai inativa; "Sair do Conversa" fecha o app e tira o ícone (`crates/conversa-dados/tests/bandeja.rs`, `app/rust/tests/bandeja.rs`); falta a escolha nas Configurações (FC-804) e sair da chamada (Etapa 6) |
| DSK-05 | Notificações nativas do sistema (toast na Central de Notificações), uma por conversa, com "Responder" e "Marcar como lida"; chamada com destaque próprio (D15) | P1 | 🟡 | `Notification` + **IR-19** (resposta digitada, clique com o app fechado) + **IR-23** (AUMID) | F5 | ⬜ |
| DSK-06 | Sons do web (`notification.mp3`, `toque.mp3`, `chamando.mp3`), mudo geral e por conversa, volume e dispositivo de saída | P1 | ✅ | `MediaPlayer`, `AudioOutput` | F5 | ⬜ |
| DSK-07 | "Não perturbe" do app (no menu da bandeja, com prazo) e respeito ao "não perturbe", à apresentação e à tela cheia do sistema: sem toast nem som; chamadas configuráveis | P2 | ⬜ | **IR-18** (`quiet_hours()`, proposta do doc 09) ou **app** (`SHQueryUserNotificationState`) | F5 | ⬜ |
| DSK-08 | Iniciar com o sistema (ligado por padrão no instalador), aberto minimizado na bandeja; ligar e desligar nas Configurações | P1 | 🟡 | **IR-21** (contorno: `HKCU\…\Run` pelo app); o instalador do Iron já põe o início com o sistema (doc 04 §3.7) | F5 | ⬜ |
| DSK-09 | Instância única por sessão do sistema: a segunda abertura traz a janela da primeira, repassa os argumentos (deep link) e sai; nunca dois processos, e dois sockets, do mesmo usuário | P0 ↑ | ⬜ | **IR-16** (contorno: *mutex* + `WM_COPYDATA` pelo `hwnd`) | F0 | ✅ `45b089c`: `app/rust/tests/instancia_unica.rs` (`abrir_duas_vezes_repassa_a_primeira_e_sai_sem_montar_o_nucleo`, `com_a_primeira_presa_a_segunda_desiste_e_nao_abre`), os 8 do `conversa-sistema/tests/instancia.rs` e o `base_da_janela.rs` (a janela vem para a frente) |
| DSK-10 | Vários monitores e DPI alto: PerMonitorV2; janelas secundárias (chamada, conversa separada, visualizador) e avisos no monitor da principal; posição lembrada; testar de 100 % a 200 % e a troca entre monitores de escalas diferentes | P1 | 🟡 | `remember_placement`, `monitors`, `ScaleFactorChanged` ✅ (DPI misto não testado); manifesto **IR-23** | F0 | 🟡 `45b089c`: o PerMonitorV2 no manifesto e a posição lembrada (`app/rust/tests/base_da_janela.rs`: `o_executavel_tem_o_manifesto_per_monitor_v2_windows_10_e_as_invoker`, `a_janela_principal_lembra_a_posicao_e_o_tamanho`, `a_posicao_num_monitor_que_sumiu_ou_fora_da_tela_nao_vale`); faltam as janelas secundárias e o teste 👤 com dois monitores |
| DSK-11 | Barra de tarefas: contador de não lidas (sem as arquivadas) e piscar em mensagem nova (algumas vezes) e em chamada recebida (até atender ou recusar) | P1 | 🟡 | `Taskbar` (`badge`) ✅; piscar **IR-20** (contorno: `FlashWindowEx`) | F5 | ⬜ |
| DSK-12 | Atalhos de teclado globais: Ctrl+F (pesquisar na conversa), Ctrl+Shift+F (em todos), Ctrl+K ou Ctrl+N (nova conversa), Ctrl+Shift+N (novo grupo), Alt+↑/↓ ou Ctrl+Tab (trocar de conversa), Ctrl+, (configurações), Esc (fechar painel), Ctrl+Shift+M (mudo na chamada), zoom (DSK-27); tabela dos atalhos em "Sobre". São melhoria sobre o web, que não tem atalhos globais | P1 | ✅ | `shortcut`, `key_preview`, `on_key_down` | F7 | ⬜ |
| DSK-13 | Tema claro e escuro com as cores centralizadas (tokens do `docs/design/cores.md`), seguindo o sistema se a pessoa quiser; nada gravado na pasta do executável | P2 | 🟡 | paleta do `.ironproj` ✅; seguir o sistema **IR-15** | F7 | 🟡 `2084d96`: as cores só da paleta, nos dois temas (`app/rust/tests/textos_e_cores.rs`; `janela_principal.rs`: `as_cores_do_tema_vem_da_paleta_do_conversa`); seguir o sistema e a escolha na F7 |
| DSK-14 | Ociosidade e ausência: segundos sem entrada e bloqueio da sessão, num laço leve; base da presença (DSK-34), do fechamento do socket (DSK-35) e de não marcar como visualizada com o usuário longe (MSG-04) | P0 ↑ | ⬜ | **IR-18** (`idle_seconds()`, `on_session_lock`, proposta do doc 09; contorno: `GetLastInputInfo` e `WTSRegisterSessionNotification`) | F1 | 🟡 `582cc3f`: os segundos sem entrada e o bloqueio só desta sessão, sem *polling* (`conversa-sistema/tests/eventos.rs`). Usados pela presença desde a 2.16 (o `UsoDoApp`: 30 s parado, lido de novo a cada 1 s; escondida ou bloqueada, não lê; registro `2026-11-13-04`) e, desde a 2.17, pela regra D14: o "longe" de 10 min, lido também com a janela escondida (registro `2026-11-13-05`); o MSG-04 depois |
| DSK-15 | Contador da barra de tarefas com descrição acessível ("3 mensagens não lidas"), zerado ao iniciar e ao sair | P1 | 🟡 | `Taskbar` (`badge`) ✅; descrição para o Narrador: a conferir (IR-26) | F5 | ⬜ |
| DSK-16 | Janela de conversa separada: um processo, um socket e um cache para todas as janelas (= CON-10) | P2 | ✅ | vários forms (`remember_placement`); **app** (DSK-39) | F8 | ⬜ |
| DSK-17 | Arrastar arquivos do Explorer para a conversa e para o campo, e colar arquivos copiados no Explorer (além de imagem) | P1 | 🟡 | soltar ✅ (`ui.drop_files`, `FileDropZone`); colar arquivos **IR-04** | F3 | 🟡 4.14 e 4.15: os arquivos arrastados do Explorer por cima da conversa mostram a camada "Solte para enviar o arquivo" e entram na faixa do campo, na ordem, sem enviar (os contornos da IR-54 e da IR-55); os arquivos copiados no Explorer (o `CF_HDROP`) e a captura de tela entram na faixa pelo Ctrl+V, pelo Shift+Insert e pelo menu do campo, pelo contorno da IR-04 (o `conversa-sistema` lê a área do Windows); `31fd744` e `249e34f`; testes `app/rust/tests/arrastar_e_soltar.rs` (`soltar_tres_arquivos_sobre_a_conversa_mostra_a_camada_e_os_poe_na_faixa_na_ordem_sem_enviar`) e `colar.rs` (`colar_arquivos_e_a_captura_de_tela_os_poe_na_faixa_na_ordem_sem_enviar`); registros `2026-11-15-08` e `2026-11-15-20`. Faltam o solto sobre o campo no ponto do mouse (⛔ IR-55 e o campo completo, FC-415), as IR-04, IR-54 e IR-55 no Aylis e alguém arrastar e colar do Explorer de verdade (👤) |
| DSK-18 | Instalador por usuário (sem administrador), atalho no Menu Iniciar com o AppUserModelID, opção de iniciar com o sistema, desinstalação limpa (tira o início automático e o ícone); configuração em `%APPDATA%`, cache em `%LOCALAPPDATA%` | P1 | 🟡 | `iron-tool publish --installer` ✅ (NSIS ou Inno, por usuário); AUMID no atalho **IR-23** | F0 (AUMID) · F8 | 🟡 `45b089c`: o AUMID no processo (`conversa-sistema/tests/instancia.rs`: `o_aumid_fica_marcado_no_processo`); faltam o toast 👤 (TODO 1.17) e o instalador (F8) |
| DSK-19 | Atualização automática: verificar a versão no início e de tempos em tempos, baixar, validar a assinatura e reiniciar | P2 | ⬜ | **IR-23** (P2) ou **app**; onde publicar a versão: S49 (doc 08) | F8 | ⬜ |
| DSK-20 | Assinatura de código do executável, das bibliotecas e do instalador; versão, empresa e descrição preenchidas | P2 | ⬜ | **IR-23** (P2); certificado do responsável | F8 | ⬜ |
| DSK-21 | Registro e diagnóstico: níveis, arquivo diário com rotação, sem token, senha nem conteúdo de mensagem; falhas não tratadas com a pilha; "Abrir pasta do registro" e "Copiar diagnóstico" em "Sobre" | P1 | 🟡 | **ext** `tracing` + `conversa-registro` (`Sigilo`, como o `:core:registro` do Kotlin); o `EventRecorder` do Iron é de uso, não de diagnóstico (doc 04 §3.1) | F0 | 🟡 `4f98e4c`: níveis, arquivo diário com rotação, a redação e o *panic* com a pilha (`conversa-registro`: `tests/redacao.rs`, `tests/panico.rs`, `arquivos::testes`); "Abrir pasta do registro" e "Copiar diagnóstico" na Etapa 8 |
| DSK-22 | Acessibilidade: tudo operável pelo teclado (foco visível, Tab, Enter e Espaço, Esc), dicas nos ícones, contraste AA, escala de texto do sistema e leitura pelo Narrador (doc 07 §8, critério 8) | P1 | 🟡 | AccessKit → UI Automation, nunca conferido com leitor de tela: **IR-26** | todas | ⬜ |
| DSK-23 | Credenciais: só o token, cifrado no cofre do sistema (DPAPI no Windows); nunca a senha, nem com cifra reversível; "Sair da conta" apaga | P0 | ✅ | **app** `conversa-sessao` (DPAPI pelo crate `windows`; D13) | F0 | 🟡 `7b222a4`: só o token, com a DPAPI (`conversa-sessao/tests/sessao.rs`: `grava_cifrado_e_le_de_volta_igual`, `com_a_dpapi_fechar_e_abrir_mantem_a_sessao`; `regras::nenhuma_funcao_recebe_a_senha`); faltam o "Sair da conta" da tela (2.4) e o teste 👤 em outra conta do Windows |
| DSK-24 | Suspensão, troca de rede e reconexão: espera de 1 s a 30 s com *jitter*, ressincronização ao conectar (doc 01 §6.7), *polling* de 8 s com o socket fora, reconexão na hora ao retomar e quando a rede volta | P0 | 🟡 | **ext** `tokio-tungstenite` + `RealtimeClient` e `SyncManager` no **app** (D11); retomar e rede **IR-18** | F0 | 🟡 `5619f03`, `cbdd32d` e `582cc3f`: a espera de 1 s a 30 s com *jitter* (`conversa-rede/tests/tempo_real.rs`: `a_espera_entre_as_tentativas_cresce_e_volta_ao_comeco_depois_de_conectar`), a ressincronização ao conectar (`conversa-dados/tests/sincronizacao.rs`) e a reconexão na hora ao retomar e com a rede (`tests/eventos_do_sistema.rs` do `conversa-dados` e do app); faltam o *polling* de 8 s (Etapa 2) e o teste 👤 (TODO 1.18) |
| DSK-25 | Janela principal com barra de título (própria ou do sistema) que respeita o Snap Layouts, o arrastar, o duplo clique, o menu do sistema (Alt+Espaço) e as cores do tema | P2 ↓ | ✅ | `border_style = custom` + `TitleBar` (doc 04 §3.2); Snap Layouts: a conferir | F0 | 🟡 `45b089c`: a barra do sistema (decisão da 1.17), com o Snap, o arrastar e o Alt+Espaço do próprio Windows; sem teste: a conferência 👤 e as cores do tema ficam com a decisão de design |
| DSK-26 | Alvo único x64 e dependências nativas coerentes (todas x64, com versão fixa) | P0 | ✅ | `x86_64-pc-windows-msvc` (D3); binário da libwebrtc com versão e SHA-256 fixos (D19) | F0 | 🟡 o alvo único fixado no `rust-toolchain.toml` (registro `2026-11-09-06`); a libwebrtc com versão e SHA-256 fixos na F6 |
| DSK-27 | Zoom da interface: Ctrl+= / Ctrl+− / Ctrl+0 e Ctrl+roda, sem mudar o tamanho da janela, valendo também nas janelas secundárias | P3 | 🟡 | escala do `Ui`: a conferir (doc 04 §3.2) | F7 | ⬜ |
| DSK-28 | Integração com o shell: AppUserModelID fixo, atalho no Menu Iniciar, Jump List ("Nova conversa", "Sair") e protocolo `conversa://` (CON-12) | P3 | 🟡 | Jump List no `Taskbar` ✅; AUMID **IR-23**; protocolo **IR-17** | F5 (protocolo) · F8 | ⬜ |
| DSK-29 | Rede e disco fora da thread da interface: toda E/S em tarefas, com "carregando" e cancelamento; a tela só aplica o resultado | P0 | ✅ | `tokio` numa thread própria + `Poster::post_to` (D7, D8) | F0 | ✅ `bc9195d`: `app/rust/tests/servidor_lento.rs` e a conferência da 1.16 (registro `2026-11-10-05`); o "carregando" no `PainelDeEstado` (`componentes.rs`, `os_estados_trocam_e_o_tentar_de_novo_volta_ao_carregando`) |
| DSK-30 | Dispositivos de áudio e vídeo: escolher microfone, alto-falante e câmera, lembrar a escolha, seguir o dispositivo de comunicação padrão do sistema e reagir a fone conectado ou desconectado. É melhoria sobre o web, que usa sempre o padrão do sistema (doc 03 §7.9) | P1 | 🟡 | `input_devices`, `AudioOutput`, `cameras()` ✅; a libwebrtc usa os próprios dispositivos: alinhar no protótipo P3 (doc 04 §3.6) | F6 | ⬜ |
| DSK-31 | Dados locais e cache: cache em `%LOCALAPPDATA%` com limite e limpeza (LRU); salvar = copiar, nunca mover, com Mark-of-the-Web e aviso para extensões perigosas; todo identificador vindo do servidor validado antes de virar caminho de arquivo (S45 🔒) | P0 (identificador validado) ↑ · P2 (cache) | ✅ | `app_data_dir` ✅; **app** (`conversa-dados`, `conversa-sistema`; doc 07 §3.5) | F3 | 🟡 4.5, 4.6 e 4.10: só `^[0-9a-f]{64}$` vira caminho, cache ou URL (o `IdentificadorDeAnexo`, S45), e o nome do servidor passa pelo `nome_de_arquivo_seguro`; o cache em `%LOCALAPPDATA%\Conversa\cache\anexos`, com a cota de 2 GiB que tira os usados há mais tempo, o "Limpar cache" no núcleo e o fim da sessão que o apaga; o banco, o cofre e o registro no perfil local, as preferências no móvel e nada na pasta do exe; salvar copia do cache, nunca move, com o `Zone.Identifier` (`ZoneId=3`) e a confirmação nas extensões perigosas; `e280e0e`, `8b41289` e `6df9055`; testes `conversa-dados/tests/downloads.rs` (`o_identificador_que_nao_e_sha256_e_recusado_sem_pedido_e_sem_arquivo`, `passar_da_cota_apaga_os_usados_ha_mais_tempo`, `sair_da_conta_apaga_o_cache_e_as_urls`), `dados_locais.rs` (`os_dados_ficam_no_perfil_local_as_preferencias_no_movel_e_nada_na_pasta_do_exe`) e `app/rust/tests/baixar_arquivos.rs` (`o_baixar_copia_do_cache_para_a_pasta_com_a_marca_da_internet_e_o_aviso_abre_o_arquivo_e_a_pasta`, `o_tipo_perigoso_pede_confirmacao_antes_e_o_aviso_nao_oferece_o_abrir`); registros `2026-11-14-08`, `2026-11-14-09` e `2026-11-15-02`. Faltam o botão "Limpar cache" nas Configurações (FC-804, Etapa 8) e o teste do app instalado, que não escreve em `Program Files` (⛔ o instalador é o FC-909, Etapa 9) |
| DSK-32 | Avisos de licença de terceiros em "Sobre" e no instalador | P2 | ✅ | **app** (lista das licenças das dependências; o `cargo-deny` confere, D19) | F8 | ⬜ |
| DSK-33 | Idioma e formatos: só pt-BR, como o web, com os textos centralizados e datas e horas em formato pt-BR fixo (não pela localidade do sistema) | P2 | ✅ | `locales/pt-BR.json` e `iron::tr`; formatos no **app** (`time`) | todas | 🟡 `2084d96`: os textos no `pt-BR.json`, sem literal no código (`app/rust/tests/textos_e_cores.rs`); segue em cada fase |

### 4.2 DSK-34 em diante (doc 08 §2.2 e doc 07 D13/D14)

O contorno combinado do doc 08 §2.2 para as bloqueantes S2/S18 (push suprimido pelo desktop conectado) e S13 (JWT de 12 h sem renovação), que a lista WIN não tinha. Valem enquanto o servidor não fizer o pedido do doc 08 §2.3; quando fizer, rever (§6).

| ID | Requisito | Prioridade | Iron | Caminho | Fase | Desktop hoje |
|---|---|---|---|---|---|---|
| DSK-34 | Presença pelo tipo 63, mandada só quando muda: `ativo` com a janela visível, a sessão desbloqueada e entrada nos últimos 30 s; `conversa_id` da conversa aberta enquanto a janela está visível, mesmo parada; **`conversa_id: null`** ao minimizar, esconder na bandeja ou bloquear a sessão (doc 08 §2.2, item 2; D14) | P0 | ⬜ | **IR-18**; minimizar e esconder pelo form; `ConexaoTempoReal` no **app** | F1 | 🟡 2.16: a regra no `MinhaPresenca::de` e no `UsoDoApp`, o envio no `PresencaRepositorio` (só depois do meu WS 60 na conexão, W6); minimizar e restaurar pelo `on_minimize` e o `on_restore` do form; o bloqueio pelos eventos do sistema; registro `2026-11-13-04`. Faltam esconder na bandeja (2.19) e a conversa aberta (Etapa 3) |
| DSK-35 | Fechar o WebSocket ao bloquear a sessão, ao suspender, depois de 10 min sem entrada e **no primeiro 401** (antes de qualquer outra coisa: o servidor só confere o token no login do socket); reabrir ao desbloquear, ao retomar e na primeira entrada, com a sequência de reconexão do doc 01 §6.7 (doc 08 §2.2, item 3; D14) | P0 | ⬜ | **IR-18**; `ConexaoTempoReal` no **app** | F1 | 🟡 o primeiro 401 fecha o socket antes de o erro voltar (1.9 e 1.14, `o_401_do_rest_fecha_o_socket_antes_de_o_erro_voltar`), e o fim da sessão fecha antes de tudo (2.4, `fim.rs`). 2.17: a regra D14 na `ConexaoTempoReal` (`conversa-dados/src/conexao.rs`) fecha ao bloquear, ao suspender e depois de 10 min sem entrada (mesmo minimizada), e reabre ao desbloquear, ao retomar e na primeira entrada, sem esperar o *backoff*; a conexão nova ressincroniza (1.15) e manda a minha presença (2.16) (`conversa-dados/tests/regra_d14.rs`, 6 testes; registro `2026-11-13-05`). Falta a conferência com o celular (⚠️ 👤) |
| DSK-36 | Com o socket fechado: *polling* REST a cada 30–60 s de `/mensagens/novas?desde=`, `/chamadas/pendentes` e `/atividades/novas`, com notificação local (doc 08 §2.2, item 4; D14) | P0 | ✅ | **app** (`SyncManager`); o toast do DSK-05 | F1 | 🟡 2.17: com o socket fechado pela regra, a cada 30 s, as mensagens novas, as chamadas pendentes e as atividades (`SyncManager::atualizacao_com_o_socket_fechado`); a primeira um período depois de fechar, e nenhuma depois de reabrir (`regra_d14.rs`; registro `2026-11-13-05`). Falta o toast (DSK-05, Etapa 5) |
| DSK-37 | Aviso nas Configurações: "Com o Conversa aberto e em uso neste computador, o celular não recebe notificações"; opcional, escolher o tempo da regra dos 10 min (doc 08 §2.2, item 5; D14) | P1 | ✅ | texto no `pt-BR.json` | F1 | ⬜ ⛔ a aba é o FC-804 (Etapa 8): o texto está no "Fazer" do FC-804 e entra no `pt-BR.json` com ela, porque o catálogo não guarda texto que nenhuma tela usa (`textos_e_cores.rs`; 2.17) |
| DSK-38 | Sessão sem renovação (S13): ler o `exp` do JWT e avisar ~15 min antes pela bandeja ("Sua sessão vence às hh:mm"); ao vencer, fechar o socket (DSK-35) e pedir login (doc 08 §2.2, item 6; D13) | P0 | ✅ | `TrayIcon` ou `Notification`; **app** (`conversa-sessao`) | F1 | 🟡 `7b222a4`: o `exp` lido do JWT (`conversa-sessao`, `jwt::testes::le_o_exp`). 2.4: a hora conferida a cada 30 s pelo relógio do sistema; a 15 min do `exp`, "Sua sessão vence às hh:mm" no `Notification` do form (`ntfSessao`, hora local); no `exp`, o socket fecha e a janela volta ao login com "Sua sessão expirou"; a sessão guardada vencida acaba ao abrir (`o_vencimento_avisa_15_minutos_antes_e_acaba_com_a_sessao_no_exp`, `perto_do_exp_a_notificacao_avisa_a_hora_em_que_a_sessao_vence`); falta ver a notificação de verdade do Windows (👤) |
| DSK-39 | Um WebSocket por instância: as janelas extras (conversa separada, chamada) usam o mesmo socket e o mesmo cache; o WS 2 repetido (S47) não repete som nem toast (doc 08 §2.2, item 1; D14) | P0 | ✅ | **app** (uma `ConexaoTempoReal` por processo); a segunda instância é o DSK-09 | F0 | 🟡 `5619f03`: um `RealtimeClient` por núcleo, que não abre outro socket com o mesmo token (`conversa-rede/tests/tempo_real.rs`: `conectar_de_novo_com_o_mesmo_token_nao_abre_outro_socket`), e a segunda instância não monta o núcleo (DSK-09); faltam as janelas extras (F8) e o som e o toast sem repetir (F5) |
| DSK-40 | Login sempre com o `dispositivo_id` salvo (sem ele, cada login cria um dispositivo novo) e nunca relogar em laço (S14); a senha não fica guardada para relogar sozinho (doc 08 §2.2, item 6; D13) | P0 | ✅ | **app** (`conversa-sessao`, `AutenticacaoRepositorio`) | F1 | 🟡 `7b222a4`: o `dispositivo_id` de cada conta guardado e mantido no sair (`conversa-sessao/tests/sessao.rs`: `o_dispositivo_de_cada_conta_fica_no_sair_da_conta`); o login manda o da conta digitada (2.2, `conversa-dados/tests/login.rs`: `o_proximo_login_reenvia_o_dispositivo_da_conta`); nunca relogar sozinho: a senha não fica em lugar nenhum. 2.4: o fim da sessão (401, vencimento, "Sair da conta") mantém o `dispositivo_id` e não entra de novo (`fim_da_sessao.rs`: um `POST /login` só) |
| DSK-41 | Com uma chamada em andamento, o socket fica aberto mesmo quando a regra D14 mandaria fechar (a `ConexaoTempoReal` conecta "quando a regra D14 deixa — ou com chamada ativa", doc 07 §3.2) | P0 | ✅ | **app** (`ConexaoTempoReal`, `GerenciadorChamadas`) | F6 | 🟡 2.17: com chamada (`Nucleo::definir_chamada_ativa`), a regra não fecha; a chamada que acaba com a sessão bloqueada fecha (`regra_d14.rs`; registro `2026-11-13-05`). Quem liga e desliga é o `GerenciadorChamadas` (Etapa 6) |

---

## 5. Resumo

Contagens tiradas das linhas da §2 (178 IDs; a linha "Gravação" fora). Prioridade e fase pela primeira da célula.

### 5.1 Por área

| Área | Total | Kotlin ✅ | 🟡 | ⛔ | ⬜ | ➖ | Iron ✅ | 🟡 | ⬜ | ➖ |
|---|---|---|---|---|---|---|---|---|---|---|
| AUT | 11 | 11 | 0 | 0 | 0 | 0 | 11 | 0 | 0 | 0 |
| CON | 18 | 16 | 1 | 0 | 1 | 0 | 16 | 2 | 0 | 0 |
| MSG | 26 | 26 | 0 | 0 | 0 | 0 | 15 | 8 | 2 | 1 |
| ENV | 30 | 27 | 0 | 2 | 0 | 1 | 17 | 10 | 3 | 0 |
| ANX | 20 | 18 | 1 | 0 | 0 | 1 | 12 | 6 | 2 | 0 |
| PES | 2 | 2 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 0 |
| CHA | 27 | 24 | 1 | 0 | 2 | 0 | 20 | 7 | 0 | 0 |
| SIP | 6 | 0 | 0 | 0 | 6 | 0 | 6 | 0 | 0 | 0 |
| NOT | 6 | 5 | 1 | 0 | 0 | 0 | 2 | 2 | 0 | 2 |
| PRE | 3 | 3 | 0 | 0 | 0 | 0 | 2 | 0 | 1 | 0 |
| ATV | 5 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| CFG | 14 | 6 | 1 | 0 | 5 | 2 | 13 | 1 | 0 | 0 |
| GER | 10 | 8 | 0 | 0 | 0 | 2 | 9 | 0 | 0 | 1 |
| **Total** | **178** | **151** | **5** | **2** | **14** | **6** | **129** | **37** | **8** | **4** |

### 5.2 Prioridade × Kotlin

| Prioridade | ✅ | 🟡 | ⛔ | ⬜ | ➖ | Total |
|---|---|---|---|---|---|---|
| P0 | 51 | 0 | 0 | 0 | 0 | 51 |
| P1 | 51 | 2 | 1 | 0 | 1 | 55 |
| P2 | 37 | 3 | 0 | 3 | 0 | 43 |
| P3 | 12 | 0 | 1 | 11 | 4 | 28 |
| — | 0 | 0 | 0 | 0 | 1 | 1 |
| **Total** | **151** | **5** | **2** | **14** | **6** | **178** |

### 5.3 Prioridade × Iron

| Prioridade | ✅ | 🟡 | ⬜ | ➖ | Total |
|---|---|---|---|---|---|
| P0 | 37 | 11 | 3 | 0 | 51 |
| P1 | 38 | 12 | 4 | 1 | 55 |
| P2 | 34 | 8 | 0 | 1 | 43 |
| P3 | 20 | 6 | 1 | 1 | 28 |
| — | 0 | 0 | 0 | 1 | 1 |
| **Total** | **129** | **37** | **8** | **4** | **178** |

Kotlin ✅ e Iron ✅ ao mesmo tempo: **109** (falta só escrever o app). P0 com o Iron fora do ✅: **14** de 51 (CON-12 🟡, MSG-01 🟡, MSG-04 🟡, MSG-07 🟡, ENV-01 🟡, ENV-17 🟡, ANX-04 ⬜, ANX-10 ⬜, ANX-11 🟡, CHA-03 🟡, CHA-11 🟡, NOT-02 🟡, NOT-05 🟡, PRE-02 ⬜).

### 5.4 Por fase

| Fase | Total | P0 | P1 | P2 | P3 | Iron ✅ | Iron 🟡 | Iron ⬜ | Iron ➖ | Kotlin ✅ |
|---|---|---|---|---|---|---|---|---|---|---|
| F0 | 3 | 2 | 1 | 0 | 0 | 3 | 0 | 0 | 0 | 3 |
| F1 | 22 | 9 | 10 | 3 | 0 | 20 | 1 | 1 | 0 | 21 |
| F2 | 20 | 12 | 7 | 1 | 0 | 13 | 6 | 1 | 0 | 19 |
| F3 | 20 | 8 | 6 | 1 | 5 | 11 | 4 | 4 | 1 | 18 |
| F4 | 35 | 4 | 12 | 15 | 4 | 22 | 11 | 2 | 0 | 34 |
| F5 | 4 | 2 | 2 | 0 | 0 | 2 | 1 | 0 | 1 | 3 |
| F6 | 28 | 14 | 4 | 9 | 1 | 20 | 8 | 0 | 0 | 25 |
| F7 | 34 | 0 | 13 | 12 | 9 | 28 | 5 | 0 | 1 | 26 |
| F8 | 10 | 0 | 0 | 2 | 8 | 9 | 1 | 0 | 0 | 1 |
| — | 2 | 0 | 0 | 0 | 1 | 1 | 0 | 0 | 1 | 1 |
| **Total** | **178** | **51** | **55** | **43** | **28** | **129** | **37** | **8** | **4** | **151** |

P0 com fase depois do corte (F7 ou F8): **nenhum**.

### 5.5 IR-nn que bloqueiam (negrito na coluna Caminho)

Ordem: mais funcionalidades P0 + P1 bloqueadas primeiro.

| IR-nn | O quê | Prioridade (doc 09) · fase (doc 07) | P0 | P1 | P2 | P3 | Total | P0 e P1 bloqueados | DSK que dependem |
|---|---|---|---|---|---|---|---|---|---|
| **IR-03** | texto rico selecionável | P0 · F2 | 1 | 4 | 1 | 1 | 7 | MSG-07, MSG-11, MSG-12, MSG-15, ENV-19 | — |
| **IR-19** | toast completo | P1 · F5 | 4 | 0 | 0 | 0 | 4 | CON-12, CHA-03, NOT-02, NOT-05 | DSK-05 |
| **IR-01** | `VirtualList` para chat | P0 · F2 | 1 | 3 | 0 | 0 | 4 | MSG-01, MSG-05, MSG-06, PES-01 | — |
| **IR-25** | superfície de vídeo | P0 · F6 | 1 | 2 | 2 | 1 | 6 | CHA-11, CHA-12, CHA-16 | — |
| **IR-18** | eventos do sistema | P0 · F0 | 2 | 0 | 0 | 0 | 2 | MSG-04, PRE-02 | DSK-07, DSK-14, DSK-24, DSK-34, DSK-35 |
| **IR-20** | piscar | P1 · F5 | 2 | 0 | 0 | 0 | 2 | CHA-03, NOT-05 | DSK-11 |
| **IR-06** | `Memo` de chat | P1 · F2 | 1 | 1 | 0 | 0 | 2 | ENV-01, ENV-05 | — |
| **IR-07** | WebM e Opus | P0 · F3 | 1 | 1 | 0 | 0 | 2 | ANX-10, ANX-05 | — |
| **IR-04** | área de transferência completa | P0 · F3 | 0 | 2 | 1 | 0 | 3 | ENV-11, ENV-19 | DSK-17 |
| **IR-23** | distribuição: manifesto, AUMID, assinatura, atualização | P1 · F0 (manifesto, AUMID); P2 · F8 (assinatura, atualização) | 1 | 0 | 0 | 0 | 1 | NOT-02 | DSK-05, DSK-10, DSK-18, DSK-19, DSK-20, DSK-28 |
| **IR-16** | instância única | P0 · F0 | 1 | 0 | 0 | 0 | 1 | CON-12 | DSK-09 |
| **IR-02** | medir o item pelo modelo | P1 · F2 | 1 | 0 | 0 | 0 | 1 | MSG-07 | — |
| **IR-08** | gravar comprimido | P1 · F3 | 1 | 0 | 0 | 1 | 2 | ANX-11 | — |
| **IR-11** | GIF/WebP animado | P1 · F3 | 1 | 0 | 0 | 0 | 1 | MSG-07 | — |
| **IR-12** | visualizador de imagens | P1 · F3 | 1 | 0 | 0 | 0 | 1 | ANX-04 | — |
| **IR-13** | emoji: lista do web, sem tons de pele | P2 · F4 | 1 | 0 | 1 | 0 | 2 | ENV-17 | — |
| **IR-17** | protocolo `conversa://` | P2 · F5 | 1 | 0 | 0 | 0 | 1 | CON-12 | DSK-28 |
| **IR-10** | Mermaid | P3 · F8 | 0 | 1 | 1 | 0 | 2 | MSG-15 | — |
| **IR-14** | figurinhas no `Lottie` | P1 · F4 | 0 | 1 | 0 | 0 | 1 | ENV-04 | — |
| **IR-21** | iniciar com o sistema | P1 · F5 | 0 | 0 | 0 | 0 | 0 | — | DSK-08 |
| **IR-26** | acessibilidade conferida | P1 · F7 | 0 | 0 | 0 | 0 | 0 | — | DSK-22 |
| **IR-09** | velocidade no `MediaPlayer` | P2 · F8 | 0 | 0 | 0 | 1 | 1 | — | — |
| **IR-15** | tema do sistema | P2 · F7 | 0 | 0 | 1 | 0 | 1 | — | DSK-13 |

**Os que mais bloqueiam P0 e P1:** IR-03 (5: 1 P0, 4 P1), IR-19 (4: 4 P0, 0 P1), IR-01 (4: 1 P0, 3 P1), IR-25 (3: 1 P0, 2 P1). Contando os DSK P0 e P1, sobem o IR-18 (+4 DSK) e o IR-23 (+3 DSK).

Sem nenhuma linha que dependa deles (em negrito): IR-05, IR-22, IR-24, IR-27, IR-28 (o IR-28 é ferramenta de teste; o IR-24, só da reserva B; o IR-05 e o IR-27 aparecem sem negrito, como melhoria, no ENV-01 e no ANX-09; o IR-22 não aparece).

**Item à frente do IR-nn de que depende** (prioridade do item maior que a do IR-nn, ou fase do item antes da do IR-nn):

| Item | Prioridade · fase | IR-nn | O quê | IR-nn: prioridade · fase | Diferença |
|---|---|---|---|---|---|
| CON-12 | P0 · F2/F5 | **IR-17** | protocolo `conversa://` | P2 · F5 | prioridade e fase |
| CON-12 | P0 · F2/F5 | **IR-19** | toast completo | P1 · F5 | prioridade e fase |
| MSG-07 | P0 · F2–F4 | **IR-02** | medir o item pelo modelo | P1 · F2 | prioridade |
| MSG-07 | P0 · F2–F4 | **IR-11** | GIF/WebP animado | P1 · F3 | prioridade e fase |
| MSG-15 | P1 · F4 | **IR-10** | Mermaid | P3 · F8 | prioridade e fase |
| ENV-01 | P0 · F2 | **IR-06** | `Memo` de chat | P1 · F2 | prioridade |
| ENV-17 | P0 · F4 | **IR-13** | emoji: lista do web, sem tons de pele | P2 · F4 | prioridade |
| ANX-04 | P0 · F3 | **IR-12** | visualizador de imagens | P1 · F3 | prioridade |
| ANX-08 | P2 · F4 | **IR-10** | Mermaid | P3 · F8 | prioridade e fase |
| ANX-11 | P0 · F3 | **IR-08** | gravar comprimido | P1 · F3 | prioridade |
| CHA-03 | P0 · F6 | **IR-19** | toast completo | P1 · F5 | prioridade |
| CHA-03 | P0 · F6 | **IR-20** | piscar | P1 · F5 | prioridade |
| NOT-02 | P0 · F5 | **IR-19** | toast completo | P1 · F5 | prioridade |
| NOT-02 | P0 · F5 | **IR-23** | distribuição: manifesto, AUMID, assinatura, atualização | P1 · F0 (manifesto, AUMID); P2 · F8 (assinatura, atualização) | prioridade |
| NOT-05 | P0 · F6 | **IR-19** | toast completo | P1 · F5 | prioridade |
| NOT-05 | P0 · F6 | **IR-20** | piscar | P1 · F5 | prioridade |

### 5.6 Dependem da mídia externa (`libwebrtc`, ADR 0004, protótipo P3)

**14** funcionalidades (P0: 4 · P1: 2 · P2: 5 · P3: 3): CHA-01, CHA-02, CHA-04, CHA-11, CHA-12, CHA-15, CHA-16, CHA-19, CHA-20, CHA-21, CHA-23, CHA-27, SIP-04, SIP-05, mais a linha "Gravação". Se o protótipo P3 falhar, a reserva é a opção B do doc 07 §6 (WebView2, IR-24).

### 5.7 DSK: prioridade × Iron

| Prioridade | ✅ | 🟡 | ⬜ | ➖ | Total |
|---|---|---|---|---|---|
| P0 | 12 | 2 | 4 | 0 | 18 |
| P1 | 3 | 10 | 0 | 0 | 13 |
| P2 | 4 | 1 | 3 | 0 | 8 |
| P3 | 0 | 2 | 0 | 0 | 2 |
| — | 0 | 0 | 0 | 0 | 0 |
| **Total** | **19** | **15** | **7** | **0** | **41** |

### 5.8 Desktop hoje

No fecho da Etapa 1 (F0), 2026-11-10 (registro `2026-11-10-08`):

- **Funcionalidades (§2):** ✅ **2** (GER-03, GER-07), 🟡 **1** (GER-01) e ⬜ **175**. São as três da F0; as outras são das fases seguintes.
- **DSK (§4):** ✅ **2** (DSK-09, DSK-29), 🟡 **16** e ⬜ **23**. O 🟡 diz na célula o que falta: quase sempre a tela de uma fase seguinte ou um teste 👤.

Os testes manuais em aberto da Etapa 1 (👤, `TODO.md` 1.17 e 1.18) não mudam nenhum ✅ daqui: as linhas que dependem deles ficaram 🟡.

No fecho da Etapa 2 (F1), 2026-11-13 (registro `2026-11-13-15`):

- **Funcionalidades (§2):** ✅ **3** (GER-03, GER-07 e GER-10, que veio da F7 para a 2.30), 🟡 **25**, ➖ **1** (GER-06) e ⬜ **149**. Todas as linhas da F1 saíram do ⬜ e ficaram 🟡, cada uma com o que falta na célula:
  - a conferência 👤 com o servidor de desenvolvimento ou o web;
  - ou a parte que espera a tela de outra etapa (o cabeçalho do chat, na 3.2; a imagem do grupo, com o FC-400).
  - O AUT-11 e o GER-09 (F7) e o GER-01 (F0) também estão 🟡.
- **DSK (§4):** ✅ **2** (DSK-09, DSK-29), 🟡 **21** e ⬜ **18**. Os DSK da F1 estão 🟡 (DSK-04, DSK-14, DSK-34 a DSK-36, DSK-38 e DSK-40), menos o DSK-37, que é ⛔ até a aba das Configurações (FC-804, Etapa 8). O DSK-41 (F6) já tem a regra.

No fecho da Etapa 3 (F2), 2026-11-15 (registro `2026-11-15-07`):

- **Funcionalidades (§2):** ✅ **6** (as três de antes, o MSG-14, o ENV-01 e o ENV-12), 🟡 **46**, ➖ **1** e ⬜ **125**. Das 20 linhas da F2, 3 estão ✅ e 15 🟡, cada uma com o que falta na célula:
  - a conferência 👤 com o web ou o servidor de desenvolvimento;
  - ou a parte de outra etapa (o toast da Etapa 5 no CON-12 e no MSG-04, a galeria e as bolhas de anexo da Etapa 4, a citação da Etapa 7);
  - ou uma IR do Aylis com contorno (IR-39 a IR-43).
- As outras duas da F2, o MSG-21 e o ENV-24 (a confirmação de leitura), continuam ⬜: o `TODO.md` as pôs na 7.19 (FC-521).
- Também saíram do ⬜ as linhas da F4 que a Etapa 3 adiantou: o CON-17 e o CON-18 (as pastas e as sugestões), o MSG-23 e o MSG-24 (as marcas e a pasta aberta), o MSG-20 (o marcador) e o ENV-16 (quem grava, só o receber). O PRE-03 (F1) ganhou o cabeçalho.
- O que a Etapa 4 já tinha feito (na 4.2, 4.3, 4.5, 4.6 e 4.12) entrou no fecho dela, abaixo.
- **DSK (§4):** sem mudança (nenhum DSK é da F2).

No fecho da Etapa 4 (F3), 2026-11-15 (registro `2026-11-15-35`):

- **Funcionalidades (§2):** ✅ **11** (as seis de antes e, da Etapa 4, o ANX-03, o ANX-09, o ANX-14, o ANX-15 e o ANX-19), 🟡 **62**, ➖ **1** e ⬜ **104**. Das 20 linhas da F3, 4 estão ✅ e 15 🟡, cada uma com o que falta na célula:
  - a conferência 👤 com o web, o Android ou o servidor de desenvolvimento (os arquivos na ordem, o áudio do web e a gravação do desktop tocados, o MP4 e o WebM, a captura de tela, o arrastar do Explorer, a transcrição, a foto da câmera; no ANX-07, o navegador de verdade);
  - ou uma IR do Aylis sem commit, com o contorno do app: a IR-04 (o `conversa-sistema` lê e escreve a área do Windows), a IR-07 (a `FonteOpus` e o `SomDoWebm` do `conversa-midia`), a IR-08 (o WAV), a IR-11 (o primeiro quadro), a IR-12 (o `frmVisualizador` do app, no lugar do programa do sistema) e as novas da etapa (IR-50 a IR-60, IR-66 e IR-67; a IR-51, sem contorno);
  - ou a parte de outra etapa (a chave da mídia só ao clicar nas Configurações, FC-804; o vídeo da câmera, IR-57).
  - O ANX-02 só espera o progresso no `Taskbar`, que o Caminho pede e o `TODO.md` não tem.
- A outra da F3, o ENV-21 (o campo rico), continua ⬜: a decisão do FC-416 (4.16) espera o responsável, e o campo com peças é a IR-30 (Etapa 7).
- Também saíram do ⬜ as linhas que a Etapa 4 adiantou: o ANX-15 (a prévia antes de enviar; fase —), que ficou ✅, e o ENV-09 (o código colado, F4) e o GER-08 (os recursos do servidor, F7), 🟡. Sem mudar de símbolo, ganharam a parte da Etapa 4 o MSG-07 (as bolhas de imagem, áudio, arquivo e vídeo), o MSG-16 (a galeria sem as ocultas), o ENV-16 (o aviso de quem grava), o CON-15 (a imagem do grupo), o AUT-05 (o cache de anexos no fim da sessão) e o GER-09 (as permissões do "Anexar", da gravação e da câmera).
- **DSK (§4):** ✅ **2** (DSK-09, DSK-29), 🟡 **23** e ⬜ **16**. Os dois DSK da F3 estão 🟡: o DSK-17 (arrastar e colar arquivos), com o ponto do mouse ⛔ (IR-55) e o 👤, e o DSK-31 (dados locais e cache), com o teste do app instalado ⛔ (o instalador, FC-909, Etapa 9) e o botão "Limpar cache" (FC-804, Etapa 8).
- O que a Etapa 5 já fez (na 5.2 e na 5.6: os sons, o contador e o piscar) fica para o fecho dela.

### 5.9 "a conferir"

Funcionalidades com algum ponto "a conferir" no Caminho (13; o CON-03 saiu na 2.10): MSG-18, MSG-25, ENV-13, ENV-25, ENV-29, ENV-30, ANX-05, CHA-15, SIP-02, NOT-03, CFG-04, GER-03, GER-07. DSK (4): DSK-03, DSK-15, DSK-25, DSK-27.

---

## 6. Como manter

1. **A cada fase (doc 07 §8, critério 10).** Ao fechar uma fase, rever as linhas dela e dos DSK da mesma fase. "Desktop hoje" só vira ✅ com **evidência** na célula: o commit do `conversa-desktop` e o teste (nome do `cargo test` ou do teste de interface) ou o roteiro manual com a data. Sem evidência, fica 🟡. A coluna Kotlin é a referência de comportamento, não evidência do desktop.
2. **Quando um IR-nn fechar** na `iron-conversa`: procurar `**IR-nn**` nesta matriz, rever o Iron e o Caminho de cada linha e anotar o commit do Iron. Trocar o commit fixado do Iron (critério 9) = rever a coluna Iron inteira e o cabeçalho.
3. **Quando o web mudar** (depois do `1dab7dd`): o doc 03 recebe os 🆕 e os IDs novos; cada ID novo entra aqui na mesma área, com todas as colunas; um ID que mudou de comportamento tem as colunas revistas, e o "Desktop hoje" volta para 🟡 se o desktop já tinha feito.
4. **Quando o servidor mudar** (depois do `331083b`): rever os docs 01 e 08 e as linhas que citam S-nn. Com o S2/S18 e o S13 resolvidos (doc 08 §2.3), os DSK-34 a DSK-38 e o DSK-40 mudam ou saem (a regra D14 deixa de valer); o NOT-04 e o AUT-04 também.
5. **Quando o Kotlin andar:** a coluna Kotlin segue a coluna "Nova base" da matriz do Android e o `TODO.md`; atualizar junto o HEAD no cabeçalho.
6. **Conferência a cada revisão:** uma linha por ID do doc 03 na §2, sem repetição, e o resumo recontado a partir da tabela (as §3 e §5 também citam IDs no começo da linha; por isso a contagem olha só a §2). Na pasta `docs/auditoria-2026-11`:

   ```bash
   P='(AUT|CON|MSG|ENV|ANX|PES|CHA|SIP|NOT|PRE|ATV|CFG|GER)-[0-9]+'
   awk '/^## 2\./,/^## 3\./' 05-matriz-paridade.md | grep -oE "^\| $P " | grep -oE "$P" | sort > /tmp/m.txt
   grep -oE "^(\*\*|### |- \*\*)$P" 03-inventario-web.md | grep -oE "$P" | sort -u > /tmp/d.txt
   uniq -d /tmp/m.txt          # vazio: nenhum ID repetido
   wc -l /tmp/m.txt /tmp/d.txt # os dois com o total do doc 03
   diff /tmp/m.txt /tmp/d.txt  # vazio: os mesmos IDs
   ```

   O padrão do doc 03 pega só as definições (`**ID Nome**` na §3, `### ID` e `- **ID` nas seções dos commits), não as citações como "(e não CFG-15)".

---

## 7. Inconsistências e pontos a conferir

1. **NOT-04, status do Kotlin contraditório.** A matriz do Android diz ⛔ (FCM), mas o `TODO.md` tem a 5.9 (A), conexão própria em segundo plano, feita (`f4a9be3`), e o teste "app fechado + mensagem → notificação chega" marcado. Aqui ficou 🟡: feito sem FCM, FCM ⛔ (5.1).
2. **IDs do doc 03 × matriz do Android:** nenhum faltando nem sobrando (178 = 178, mesma numeração). Cinco IDs não estão na §3 do doc 03, só nas seções dos commits: ENV-21, ENV-22, MSG-20 e CHA-24 (§10) e ENV-23 (§12).
3. **§7 do doc 03 × esta matriz:** nada do que a §7.14 diz que "vale no desktop" ficou ➖ aqui, e os ➖ da coluna Iron (MSG-18, NOT-04, NOT-06, GER-06) são os da §7.13. Pela §7.9, o CFG-03 só precisa listar os dispositivos (o web não escolhe; escolher é melhoria, DSK-30) e como ler o estado das permissões do Windows (CFG-04) não foi confirmado. O web mostra "Imagens mostrarao uma previa antes de enviar" ao arrastar, texto antigo que o desktop não deve copiar (§7.2, GER-04).
4. **Prioridade do item × do IR-nn** (tabela da §5.5): o CON-12 (P0 · F2/F5) depende do IR-17 (P2) e do IR-19 (P1); o MSG-07 (P0 · F2–F4) depende do IR-02 (P1) e do IR-11 (P1); o MSG-15 (P1 · F4) depende do IR-10 (P3); o ENV-01 (P0 · F2) depende do IR-06 (P1); o ENV-17 (P0 · F4) depende do IR-13 (P2); o ANX-04 (P0 · F3) depende do IR-12 (P1); o ANX-08 (P2 · F4) depende do IR-10 (P3); o ANX-11 (P0 · F3) depende do IR-08 (P1); o CHA-03 (P0 · F6) depende do IR-19 (P1) e do IR-20 (P1); o NOT-02 (P0 · F5) depende do IR-19 (P1) e do IR-23 (P1); o NOT-05 (P0 · F6) depende do IR-19 (P1) e do IR-20 (P1). Ou o IR-nn sobe, ou o item aceita o contorno do Caminho (abrir no programa do sistema, gravar WAV, janela própria sem o toast de chamada, primeiro quadro do GIF…). O ENV-17 só depende do IR-13 no "Mais emojis", e o MSG-15 e o ANX-08, do IR-10 no Mermaid. Decisão do responsável.
5. **Fase do item × do IR-nn:** o CON-12 (P0 · F2/F5) depende do IR-17 (F5) e do IR-19 (F5); o MSG-07 (P0 · F2–F4) depende do IR-11 (F3); o MSG-15 (P1 · F4) depende do IR-10 (F8); o ANX-08 (P2 · F4) depende do IR-10 (F8). O CON-12 começa na F2 (âncora dentro do app) e só a parte de fora (protocolo, toast) espera a F5; o Mermaid vai com o contorno "mostrar o código" até o IR-10.
6. **Doc 09 × doc 07.** As etapas do doc 09 casam com as fases pelo doc 07 §7 (1 = F0, 2 = F1, 3 = F2, 4 = F3, 5 = F5, 6 = F6, 7 = F4, 8 = F7, 9 = F8). A coluna "Bloqueia" do doc 09 diz a etapa que precisa do IR-nn; a contradição é fazê-lo "Depois" dela. Na tabela do doc 09, o IR-09 bloqueia a etapa 4 (F3), mas a ordem sugerida (doc 09 §4) o põe em "Depois" e o doc 07, na F8 (aqui o ANX-18 ficou na F8); o IR-10, o IR-13 e o IR-14 bloqueiam a etapa 7 (F4), o doc 07 põe o IR-13 e o IR-14 na F4 e o IR-10 na F8, e a ordem sugerida deixa os três em "Depois"; o IR-15 (etapa 8 = F7) e o IR-26 (todas) também estão em "Depois", e o doc 07 os põe na F7. O IR-16 bloqueia a etapa 5 e é feito antes, na etapa 1 (F0), pela ordem e pelo doc 07: sem contradição. Aqui valeram as fases do doc 07. ✅ **Resolvido (2026-11-09):** a ordem do doc 09 §4 agora tem as etapas 7, 8 e 9 (IR-13/14 na 7; IR-15, IR-29 e a conferência da IR-26 na 8; IR-09, IR-10, IR-22, IR-05, IR-27 na 9), e a coluna "Bloqueia" do IR-09 e do IR-10 passou a "— (F8)".
7. ✅ **Resolvido (2026-11-09):** "pastas" saiu da F1 do doc 07 (as pastas são de mensagens, F4).
8. ✅ **Resolvido (2026-11-09):** trajeto no mapa (MSG-25, ENV-30) virou a **IR-29** (P2, etapa 8) no doc 09.
9. ✅ **Resolvido (2026-11-09):** campo rico (ENV-21, ENV-28) virou a **IR-30** (P2) no doc 09, com o `Memo` + faixa de anexos como contorno.
10. ✅ **Encaminhado (2026-11-09):** pilha SIP = escolha E9 do doc 07 §11 (decidir na F8 com protótipo: SIP sobre WSS, mídia pela libwebrtc, nada de GPL).
11. **WIN-25 e WIN-26** perdem quase todo o peso no Rust: x64 é o alvo único (D3) e o Iron já tem a barra de título própria; por isso o DSK-25 desceu para P2 (§3.3).
12. **Kotlin ✅ com teste pendente:** CHA-11 (TalkBack em aparelho; e o FC-730, "avaliar o vídeo da câmera inteiro", ainda aberto no `TODO.md`), CON-14, CON-18 e ENV-25 (servidor de IA), AUT-03 e AUT-05 (sem notificação depois do logout). Contados como ✅, como na matriz do Android.
13. **Numeração das decisões:** o doc 08 §2.2 (item 3, "10 min sem entrada (D13)") e o doc 09 (IR-18, "D13 do plano") chamam de D13 a regra de fechar o socket, que o doc 07 numera **D14** (no doc 07, D13 é a sessão). O doc 08 diz manter as "decisões D11 e D13 do FMX"; aqui valeu a numeração do doc 07. ✅ **Resolvido (2026-11-09):** o doc 09 (IR-18) diz D14, e o doc 08 §2.2 diz "D13 do FMX = D14 do doc 07".
14. **Não avaliados no doc 04** e marcados "a conferir": seleção de vários itens na `VirtualList` (ENV-29; o arrastar do CON-03 foi conferido na 2.10: funciona com os eventos de arraste do Iron e duas metades no form, registro `2026-11-11-03`), texto-fantasma no `Memo` (ENV-25), `Calendar` e `TimePicker` (ENV-13, só vistos no catálogo do `iron-build`), escala do `Ui` para o zoom (DSK-27). A lista completa está na §5.9.


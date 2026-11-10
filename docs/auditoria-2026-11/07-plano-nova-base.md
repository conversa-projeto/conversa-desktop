# 07 — Plano da nova base do cliente desktop (Rust + Iron)

**Data:** 2026-11-08 · **Base:** docs 01–04, 08 e 09 desta pasta e `apoio/I1`–`I4`.
**Referências de comportamento, nesta ordem:** o `conversa-web` (`1dab7dd`) e o app Kotlin (`conversa-android-kotlin`, branch `reescrita`, `35fd51d`). A base Delphi (`nova-base` e `legado/`) fica **congelada**: serve para consulta (decisão do responsável, 2026-11-08).
**Objetivo:** um cliente desktop nativo, Windows primeiro, em paridade com o web, que fique o dia todo na bandeja sem atrapalhar os outros aparelhos do usuário, construído sobre o Iron e com a mesma arquitetura do app Kotlin, para que uma regra resolvida num lado se copie no outro.
**Status:** **proposta**. A troca de base (ADR 0003) e a pilha de mídia (ADR 0004) dependem do responsável.

---

## 1. Decisões estruturais

| # | Decisão | Escolha proposta | Motivo |
|---|---|---|---|
| D1 | Base | **Recomeçar em Rust com o Iron.** O Delphi (a `nova-base` e o `legado/`) fica congelado, só para consulta (ADR 0003) | Decisão do responsável (2026-11-08). O Delphi Community não compila por linha de comando (a nova base FMX não podia ser verificada aqui); o Rust compila, testa e roda nesta máquina (`apoio/I4` §1) |
| D2 | Onde | **Mesmo repositório** (`conversa-desktop`, clone do `conversa-windows-fmx`), branch **`iron`** a partir da `nova-base`. Na Etapa 0: a nova base Delphi vai para `delphi/` (`git mv`, fora do build; tag `delphi-nova-base-final`); o `legado/` (app de abril) fica onde está; o Rust nasce na raiz (`Cargo.toml`, `crates/`, `app/`) | Histórico, *issues* e docs num lugar só, como no Android (`app-legado/`) e no FMX (`legado/`). Nome do repositório no GitHub: decisão do responsável (doc 00 §4) |
| D3 | Linguagem e ferramentas | **Rust estável** (1.99 nesta máquina; o Iron pede 1.88, edição 2024), alvo `x86_64-pc-windows-msvc`, *workspace* do Cargo, `rust-toolchain.toml` fixando a versão, `Cargo.lock` versionado | O Iron é Rust; MSVC é o alvo em que a libwebrtc tem microfone e AEC (`apoio/I4` §2) |
| D4 | Sistemas | **Windows 10 (1809+) e 11, x64 primeiro.** Tudo o que é do sistema fica em `conversa-sistema`, atrás de *traits*, com `cfg(windows)`; Linux e macOS depois, sem reescrever o resto | Decisão do responsável ("Windows primeiro"). O Iron já roda nos três |
| D5 | Interface | **Iron:** forms em JSON (`app/forms/*.json`), handlers em Rust (`app/rust/src/forms/*.rs`), paleta do projeto a partir de `docs/design/cores.md`, textos em `app/locales/pt-BR.json` com os textos do web (doc 03 §6) | A tela é o frontend; cores e textos centralizados (FMX #72/#90) |
| D6 | Arquitetura | **Os mesmos módulos do Kotlin, como crates** (§2): núcleo sem Iron (testável sem janela), telas no projeto Iron. Estado de cada tela num *ViewModel* simples (struct + canal), sem E/S nos handlers | Paridade com o Kotlin: a mesma regra no mesmo lugar dos dois lados; testes do núcleo sem tela |
| D7 | Threads | **`tokio` (multi-thread) numa thread própria**, criado no `main` antes do Iron; a volta à tela é **sempre** por `Poster::post_to(form, …)` (o `Ui` não é `Send`; `post_to` descarta se o form já foi liberado). CPU pesado sem rede: `iron::background`. Nenhuma E/S na thread da interface | O Iron não traz tokio (`apoio/I1` §2); mesmo desenho do Kotlin (coroutines → `StateFlow` → Compose) |
| D8 | Canais de estado | `tokio::sync::watch` para "estado atual" (≈ `StateFlow`) e `broadcast` para eventos (≈ `SharedFlow`); uma ponte por form assina e entrega por `post_to` | Multi-assinante, último valor, sem objeto global; cancelamento ao fechar o form |
| D9 | Serialização | `serde` + DTOs explícitos por rota (doc 01), conversores tolerantes (id número/texto, campo ausente, `null`), datas ISO-8601 UTC com `Z` (`time`), mapeadores DTO → modelo; **testes com *fixtures* JSON reais** (`testes/fixtures/`, higienizadas) | O contrato é a fonte da verdade; nunca deduzir do código legado |
| D10 | HTTP | **`reqwest` com `rustls`** e verificação pelas **raízes do sistema** (`rustls-platform-verifier`), `Authorization: Bearer` por interceptador, UTF-8, *timeouts*, repetição só em idempotentes, 401 → "sessão expirada" (e fechar o socket: doc 08 §2.2), HTML do nginx → "Servidor indisponível" | Nunca desligar a validação; a CA do mkcert fica no repositório do usuário. Confirmar no protótipo P2 que o verificador aceita o mkcert sem a checagem de revogação que derrubou o `curl` (`apoio/I4`, doc 01 §1) |
| D11 | Tempo real | **`tokio-tungstenite`** (mesmo `rustls`) numa tarefa do tokio; estados e regras do `RealtimeClient` do Kotlin (§3.2): geração por conexão, *ping* do protocolo a cada 20 s, *backoff* `min(30 s, 1 s × 2^n)` com *jitter*, ressincronização ao conectar, *polling* de 8 s com o socket fora | Corrige de uma vez as falhas de reconexão do FMX (#2, #3, #5, #29) com a solução que o Kotlin já validou |
| D12 | Persistência | **SQLite com `rusqlite`** (`bundled`) em `%LOCALAPPDATA%\Conversa\conversa.db` (cache, cursores, fila de envio, rascunhos), migrações versionadas no código; preferências em `%APPDATA%\Conversa\preferencias.json` gravado de forma atômica | Abre com o histórico; envio otimista; o mesmo esquema do Room do Kotlin |
| D13 | Sessão | **Só o token**, cifrado com **DPAPI** (`CryptProtectData`, escopo do usuário; crate `windows`); **nunca a senha**; `dispositivo_id` salvo e mandado em todo login; aviso ~15 min antes do `exp` e login de novo ao vencer (doc 08 §2.2, item 6) | Regra de segurança do projeto; S13 sem *refresh token* (doc 08) |
| D14 | Desktop × celular | **Enquanto não houver S2/S18 no servidor:** um socket por instância; presença pelo tipo 63 (ativo com a janela visível e entrada nos últimos 30 s; `conversa_id: null` ao minimizar, esconder na bandeja ou bloquear); **fechar o WebSocket ao bloquear a sessão, ao suspender, depois de 10 min sem entrada e no primeiro 401**, com *polling* REST de 30–60 s nesse período; aviso nas Configurações | Sem isso, o desktop sempre conectado deixa o celular sem push (doc 08 §2) |
| D15 | Notificações | Mensagem: **toast** do Iron (`Notification`), uma por conversa, com "Responder" e "Marcar como lida" (IR-19), som e contador na bandeja e na barra de tarefas; chamada recebida: **janela própria no topo** (botões grandes, toque em loop) + toast; respeitar o "não perturbe" do Windows (IR-18) | Destaque para chamada; Central de Notificações para mensagem |
| D16 | Mídia das chamadas | *Trait* `MidiaChamada`; **preferência: libwebrtc da LiveKit** (crate `libwebrtc`), com o desenho do `:core:webrtc` do Kotlin; **reserva: WebView2** com o módulo de chamada do web. **Protótipo P3 antes de decidir** (ADR 0004) | Em Rust a libwebrtc vem pronta e com a mesma API do Kotlin (`apoio/I4` §2); no Delphi ela custava 8–14 semanas |
| D17 | Gerenciador de chamadas | **Porte do `GerenciadorChamadas` do Kotlin** (fases `Inativo`, `Chamando`, `Recebendo`, `Conectando`, `Ativa`, `Encerrando`), dono único da chamada e da mídia, toda transição com teste | O Kotlin já resolveu os casos do web (pré-conexão, chamar de novo, WS 56/57); copiar a regra, não reinventar |
| D18 | Iron | Dependência **por caminho** da worktree `../iron-conversa` (branch `iron-conversa`), `default-features = false` e só as *features* usadas; o que faltar vira **IR-nn** (doc 09), feito na worktree, com as regras do Iron | Decisão do responsável; isola o app das mudanças da `main` do Iron (risco R1 do doc 04) |
| D19 | Build e distribuição | `cargo build --release`; `iron-tool publish --installer` (instalador por usuário); manifesto (PerMonitorV2, Windows 10/11) e AppUserModelID (IR-23); binário da libwebrtc com versão e SHA-256 fixos; `cargo-deny` com licenças permissivas (nada de GPL/LGPL ligado); assinatura e atualização automática na fase final | O mesmo cuidado de licença do Iron; ~MBs em vez do FFmpeg GPL do FMX |
| D20 | Qualidade | `cargo test` no *workspace*; `cargo clippy -- -D warnings`; `cargo fmt --check`; testes obrigatórios para DTOs, mapeadores, `RealtimeClient`, `SyncManager`, fila de envio, máquina de estados da chamada, sessão e validação de identificador; testes de tela sem janela (`app()` do Iron) nos fluxos principais; registro com `tracing` e **redação** (como o `Sigilo` do Kotlin) | 0 testes no app atual; o Iron já dá teste de tela sem janela (`apoio/I1` §6) |

---

## 2. Estrutura

```
conversa-desktop/
├── Cargo.toml              workspace: crates/* + app/rust; perfil dev copiado do Iron (dependências opt-level 2)
├── rust-toolchain.toml     versão fixa do Rust (MSVC)
├── deny.toml               licenças e origens permitidas (cargo-deny)
├── crates/
│   ├── conversa-modelo     ≈ :core:model     tipos do domínio (Conversa, Mensagem, Conteudo, Usuario, Chamada,
│   │                                         Atividade, Enquete, Pasta…), enums do contrato, regras puras
│   │                                         (bolhas, menções, blocos de código, ordenação). Sem rede, sem Iron.
│   ├── conversa-rede       ≈ :core:network   ServerConfig, ConversaApi (reqwest), DTOs serde + mapeadores, ErroApi,
│   │                                         RealtimeClient (tokio-tungstenite) + EventoSocket (tipos do doc 01 §6)
│   ├── conversa-banco      ≈ :core:database  rusqlite: tabelas, migrações, consultas; nada de rede
│   ├── conversa-sessao     ≈ :core:datastore SessaoStore (token com DPAPI), PreferenciasStore (JSON atômico)
│   ├── conversa-dados      ≈ :core:data      repositórios, SyncManager, EnvioMensagens, ConexaoTempoReal (presença,
│   │                                         regra D14), AnexosRepositorio, DownloadsRepositorio, RascunhosRepositorio…
│   ├── conversa-midia      ≈ :core:media     GravadorAudio, PlayerAudio, ReprodutorVideo (sobre o iron-media)
│   ├── conversa-webrtc     ≈ :core:webrtc    MidiaChamada (trait), FabricaWebRtc, ClienteWhipWhep, SdpOpus,
│   │                                         DetectorDeFala, MidiaWebRtc (libwebrtc da LiveKit; ADR 0004)
│   ├── conversa-chamada    ≈ :feature:chamada (lógica)  GerenciadorChamadas, EstadoChamada — sem tela
│   ├── conversa-registro   ≈ :core:registro  tracing → arquivo diário com rotação; Sigilo (redação de token,
│   │                                         senha, conteúdo de mensagem); ResumoDoErro
│   ├── conversa-sistema    (só desktop)      instância única, energia/sessão/ocioso, inicialização com o sistema,
│   │                                         protocolo conversa://, piscar, "não perturbe", Mark-of-the-Web —
│   │                                         contornos até as IR-16/17/18/20/21 existirem no Iron
│   └── conversa-testes     ≈ :core:testing   fakes da ConversaApi e do socket, fixtures, relógio controlado
├── app/                    projeto Iron (≈ app/ + feature/* do Kotlin)
│   ├── Conversa.ironproj   paleta (docs/design/cores.md), idioma, ícone, publicação
│   ├── forms/              principal.json (a casca) e uma pasta por tela: servidor/, login/, chat/, chamada/,
│   │                       visualizador/, configuracoes/…; componentes/ (os forms dos componentes base)
│   ├── themes/             o tema do projeto (estilos próprios, só com os nomes da paleta; TODO 2.1)
│   ├── locales/pt-BR.json  textos (os do web, doc 03 §6)
│   ├── assets/             sons, ícones, figurinhas
│   └── rust/               Cargo.toml (lib + bin), build.rs (iron-build), src/main.rs (tokio + composição),
│                           src/forms/*.rs (só o Data e os handlers, onde o Iron exige), src/telas/<tela>/
│                           (mod.rs: regras e ViewModel; ligacao.rs: o que mexe no form), src/componentes/,
│                           tests/ (telas sem janela). Uma pasta por tela: CLAUDE.md, "Convenções" (2026-11-10)
├── testes/fixtures/        JSON do contrato capturado do servidor de desenvolvimento, higienizado
├── ferramentas/            captura de fixtures, publicação, prototipo-ws (do FMX, referência)
├── delphi/                 a nova base Delphi congelada (D2), fora do build
├── legado/                 o app Delphi de abril (já está aqui), fora do build
└── docs/
```

**Regras de dependência:** `modelo` não depende de ninguém; `rede`, `banco`, `sessao`, `registro` dependem só de `modelo`; `dados` junta os quatro; `midia`, `webrtc` e `chamada` usam `dados`; **só o `app/` depende do Iron** (o `conversa-midia` e o `conversa-webrtc` podem usar o `iron-media` direto para tocar e para o `FrameSink`). Assim o núcleo compila e testa sem janela e sem o Iron.

Acrescentado na Etapa 1.2 (2026-11-09, registro `2026-11-09-14`):
- `sistema` depende só de `modelo` e `registro`;
- a `chamada` também usa a `midia` e o `webrtc`, porque o `GerenciadorChamadas` é o dono da mídia;
- o `testes` pode usar todos.

As regras estão em `crates/regras-de-dependencia.rs`. O teste de cada crate inclui esse arquivo e confere o próprio `Cargo.toml`.

> **Pegadinha a conferir na Etapa 0:** o `Cargo.toml` gerado pelo Iron diz que a IDE reescreve a linha do `iron` e o bloco `iron:render` a cada "Gerar código" (`examples/OlaNome/rust/Cargo.toml`). Confirmar que o `iron-tool generate` mantém o caminho da worktree `iron-conversa`.

---

## 3. Componentes centrais

### 3.1 `ServerConfig` (endereço do servidor)

- Um campo só, **"Endereço do servidor"** (ex.: `https://conversa.empresa.com`, sem `/api` e sem `:443`). Dele derivam:
  - API: `<base>/api/`;
  - WebSocket: `wss://<host>[:porta]/ws/` (barra final obrigatória; `/ws` recebe 301, que o cliente não segue);
  - mídia: `<base>/webrtc/`.
- "Testar conexão": uma rota protegida sem token deve responder **401 com `{error}`** (prova que é um servidor Conversa); HTML = não é a API; erro de TLS = certificado não confiável (instruções do mkcert para desenvolvimento). `GET /recursos` para saber o que o servidor tem (S10 parcial, doc 08).
- Trocar de servidor = sair da conta. Primeira execução: assistente; depois, aba "Servidor" nas Configurações.

### 3.2 `RealtimeClient` (`conversa-rede`) e `ConexaoTempoReal` (`conversa-dados`)

```
estado: Desconectado → Conectando → Conectado → (queda) → Aguardando(backoff) → Conectando …
- conecta com sessão válida e quando a regra D14 deixa (usuário presente) — ou com chamada ativa
- ao abrir: {"tipo":1,"token":…}; o servidor não confirma o login (doc 01 §6); erro chega como tipo 0
- cada conexão tem uma geração; mensagens e quedas de gerações antigas são ignoradas
- ping do protocolo a cada 20 s; conexão morta = erro na leitura ou pong que não volta
- backoff min(30 s, 1 s × 2^n) + jitter; reconecta na hora ao desbloquear, retomar ou a rede voltar (IR-18)
- ao entrar em Conectado: presença (tipo 63) e SyncManager::ressincronizar()
- socket fora por mais de 5 s: faixa "Conexão em tempo real indisponível" e polling de 8 s
- texto → parser → EventoSocket (enum, um caso por tipo do doc 01 §6, mais Desconhecido{tipo, json}) → broadcast
```

A `ConexaoTempoReal` decide **quando** conectar (sessão, regra D14, chamada ativa) e manda a presença (tipo 63) **só quando muda**: `ativo` com a janela visível, a sessão desbloqueada e entrada nos últimos 30 s; `conversa_id` da conversa aberta com a janela visível; `null` ao minimizar, esconder ou bloquear (doc 02 §4; servidor `331083b`).

### 3.3 `SyncManager`

Na (re)conexão, ao desbloquear/retomar e no *polling*, **em paralelo e de forma idempotente** (sequência do doc 01 §6.7):
1. `GET /mensagens/novas?desde=<cursor>` → para cada `{conversa_id, mensagem_id}`, buscar o que falta com referência = última mensagem **salva** → SQLite → avançar o cursor (`ate`, nunca para o futuro).
2. `GET /conversas` → SQLite (adotando sempre `mensagens_sem_visualizar` do servidor; respostas de postagem fora do contador: FC-316, S17).
3. `GET /contatos/presenca` → presença; `GET /usuario/contatos` → contatos.
4. `GET /atividades/novas` → contador.
5. `GET /chamadas/pendentes` → `GerenciadorChamadas::avaliar_pendentes`.

O WS 2 (sem `conversa_id`, possivelmente repetido: S3/S47) é só um **gatilho** de sincronização incremental, com *debounce* e uma busca por vez por conversa.

### 3.4 `EnvioMensagens`

- Mensagem otimista (id negativo, relógio) gravada no SQLite antes de qualquer rede; o texto nunca se perde.
- Fila persistente processada por uma tarefa: anexos primeiro (§3.5), depois `PUT /mensagem` com os conteúdos na ordem; troca do id negativo pelo real.
- Erro definitivo (4xx, ou N erros de servidor) → "falhou" com "Reenviar"/"Apagar"; sem rede, espera. 403 de permissão de uso → aviso do motivo (doc 02 §4).

### 3.5 Anexos (`AnexosRepositorio`, `DownloadsRepositorio`)

- **Upload:** SHA-256 em *streaming* (`sha2`) → `PUT /anexo` (JSON) → se não existe, `PUT` em *streaming* na URL assinada (sem `Authorization`, em até 300 s, pedindo outra se vencer) → `POST /anexo/confirmar?identificador=`. Tipos pelo conteúdo; gravação de voz = tipo 5.
- **Download:** `GET /anexo` → URL assinada (cache até 1 min antes dos 600 s) → temporário → validar → renomear para `cache\<identificador validado>`; URL vencida → pedir outra uma vez. Cota e LRU no cache.
- **Salvar:** copiar (nunca mover) para a pasta escolhida (padrão `Downloads\Conversa`), com **Mark-of-the-Web** (`Zone.Identifier`) e aviso para extensões perigosas.
- **Validar todo identificador** vindo do servidor antes de usá-lo como caminho de arquivo (S45).

### 3.6 `GerenciadorChamadas` (`conversa-chamada`)

```
            ┌────────── iniciar() ──────────┐
 Inativo ───┤                               ▼
            │  WS51/pendente ──► Recebendo ──atender()──► Conectando ──WHIP ok──► Ativa
            │                     │  │ 30 s / ocupado → recusar(nao_atendeu)        │
            │                     │  └ 53/54 com meu id (outro aparelho) → Inativo   │
            │                     └ recusar() ─────────────────────────► Encerrando ─► Inativo
            └─► Chamando ──54 de outro──► Ativa ── 52 | sair() | ninguém "Entrou" após 55 | 53 em 1:1 ─► Encerrando
                  └ cancelar() / 45 s sem atender ───────────────────────────────► Encerrando
```

- **Porte do Kotlin** (`feature/chamada/GerenciadorChamadas.kt`, `EstadoChamada.kt`): um `watch::Sender<EstadoChamada>` é a única fonte de verdade (fase, participantes, mídia local, microfone, câmera, `ativa_desde`, pedido de vídeo, chat da chamada, modo de exibição, tela compartilhada, ponteiros).
- Regras do web e do contrato: ocupado → `recusar {nao_atendeu:true}` sem tocar; 51 da própria chamada ou repetido → ignorar; 51 da chamada atual (participante novo) → só sincronizar; pendente > 25 s → perdida (sem recusar: E1 do §11); tempo de toque do desktop 45 s e nada de tocar com o usuário longe (E1, S44); 55 → `GET /chamada/dados` → sair se ninguém mais "Entrou" (o servidor não manda 52: S11); sincronização a cada 4 s; WS 56 → "Apenas assistir / Transmitir também" (15 s); WS 57 (`tela`, `ponteiro`, `chat`, `escolhendo`, `vendo`).
- **Aprendido no Kotlin e no web desde outubro** (doc 02 §4): pré-conexão enquanto toca (mídia conectada e muda, a voz sai no clique), "chamar de novo" toca de novo (FC-724), lista de URLs ICE, modos grade/destaque/única.
- Conferir a geração na volta de cada chamada de rede (uma chamada encerrada não reabre por uma resposta atrasada).
- `encerrar()` idempotente: `DELETE` dos recursos WHIP/WHEP → mídia → toque → toasts → janelas → estado.
- **Toda transição com teste** (inclusive eventos fora de ordem e repetidos), com relógio controlado (`conversa-testes`).

### 3.7 Mídia da chamada (`conversa-webrtc`, ADR 0004)

Desenho do `:core:webrtc` do Kotlin sobre a libwebrtc da LiveKit:
- uma `PeerConnectionFactory` por processo, criada sob demanda; áudio pelo *Audio Device Module* (WASAPI) com **cancelamento de eco, supressão de ruído e ganho automático** ligados;
- `PublicadorWhip`: PC só de envio (áudio + vídeo opcional), preferência de codec **H264, VP9** (o MediaMTX só grava esses) e Opus (32/64/128 kbps conforme a configuração); câmera 360p/720p a 15/24 fps; tela por `desktop_capturer` **só por ação explícita**;
- `AssinanteWhep` por participante: PC só de recebimento, registrado **antes** do `setRemoteDescription`;
- ICE: `GET /api/ice` a cada PC (lista de URLs), com a `iceTransportPolicy` que ele mandar (`relay` quando o servidor força o TURN: `conversa/src/chamadas.ts:659`), como o web; coleta única com espera até 5 s ou 1 s depois do primeiro candidato do TURN (FC-702), sem *trickle*;
- retentativas: WHEP 404 → vídeo 40 × 1 s, áudio 12 × 0,8 s; ICE `failed` → refazer o PC daquele participante;
- vídeo remoto e local → `FrameSink::push_frame` do `iron-media` (IR-25); nível de fala por `DetectorDeFala`.

### 3.8 Ponte entre o núcleo e o Iron

```rust
// main.rs (esboço)
let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;   // thread(s) do tokio
let nucleo = Nucleo::montar(rt.handle().clone(), config)?;                   // repositórios, socket, chamadas
iron::run(app_conversa(nucleo));                                            // thread da interface

// numa tela (no form_show): a Ponte fica no Data do form, assina e devolve à interface pelo Poster
let mut ponte = Ponte::new(ui, self.form.id, nucleo.rt().clone());
ponte.estado_no_form(vm.estado(), FrmConversas::mostrar_lista);   // watch::Receiver<EstadoDaTela<…>>
self.data.ponte = Some(ponte);
// por dentro, uma tarefa no tokio: `while origem.changed().await.is_ok() { poster.post_to(form, …) }`
```

> **Corrigido em 2026-11-09 (registro `2026-11-09-17`):** o `post_to` do Iron não devolve nada. Ele descarta calado a entrega para um form liberado (`iron-core/src/tasks.rs:25`), e o `close` só esconde: quem libera é o `free`. Por isso, a tarefa não para pela entrega. Ela para pelo `Drop` da `Ponte`, que cai com o `Data` quando o Iron libera o form. O form que deve parar ao fechar chama `ui.free` no `on_close`. Mudanças seguidas viram uma entrega só, com o valor mais novo. A implementação está em `app/rust/src/telas/ponte.rs`, e o exemplo em `frmExemplo`.

- Handler de clique **nunca** espera rede: chama o núcleo (`rt.spawn`) e volta; o resultado chega pelo canal.
- Listas grandes por `VirtualList` (IR-01/IR-02); a tela recebe modelos imutáveis.

### 3.9 Integração com o Windows (`conversa-sistema` + Iron)

| Comportamento | Com o quê |
|---|---|
| Bandeja com menu ("Abrir Conversa", "Não perturbe", "Sair do Conversa") e contador | `TrayIcon` do Iron |
| X fecha para a bandeja; "Sair da conta" separado de "Sair do Conversa" | `on_close_query` + esconder |
| Contador na barra de tarefas | `Taskbar` do Iron |
| Piscar em mensagem e chamada | IR-20 (contorno: `FlashWindowEx` pelo `hwnd`) |
| Instância única com repasse de argumentos e `conversa://` | IR-16 / IR-17 (contorno: *mutex* + `WM_COPYDATA`; `HKCU\Software\Classes`) |
| Iniciar com o Windows (minimizado) | IR-21 (contorno: `HKCU\…\Run`) |
| Suspender, bloquear, ocioso, rede, "não perturbe" (regra D14, presença) | IR-18 (contorno: `on_message` do `hwnd`, `WTSRegisterSessionNotification`, `GetLastInputInfo`, `SHQueryUserNotificationState`) |
| DPI PerMonitorV2, vários monitores, posição das janelas | manifesto (IR-23), `remember_placement` |
| Janela de conversa separada (CON-10), chamada flutuante no topo | vários forms, `topmost` |
| Atalhos de teclado (doc 03 §7) | `shortcut`, `key_preview` |

---

## 4. Janelas e navegação

```
Primeira execução ─► Servidor (assistente) ─► Login ─► Cadastro
                                     └───────► Principal (barra lateral):
                                                ├── Conversas ──► Chat(conversa, mensagem?) ──► Dados do grupo / Perfil do outro / Anexos
                                                │                    └──► Visualizador (imagens, vídeo, PDF/planilha: DocViewer)
                                                ├── Chamadas (histórico) ──► Chat
                                                ├── Atividades (contador) ──► Chat(mensagem)
                                                ├── Pesquisa
                                                └── Configurações ──► Perfil / Aparência / Notificações e sons / Chamadas e dispositivos /
                                                                      Inicialização / Servidor / Sistema* / Acessos* / Ramal SIP / Sobre
Janelas próprias: chamada (flutuante, no topo, arrastável), chamada recebida (no topo), conversa separada (CON-10),
visualizador (opcional em janela). Bandeja e toasts.
Entrada externa: argumentos / conversa://conversa/<id>?mensagem=<id> → instância já aberta (IR-16).
* só com a permissão correspondente.
```

As abas de Configurações seguem as do Kotlin (`feature/config`), com as do desktop (Inicialização, Dispositivos de áudio e vídeo).

**A barra, como ficou (TODO 2.1, 2026-11-10, registro `2026-11-10-09`):** a ordem e os textos do web (`NavBar.vue`): o avatar da pessoa (abre as Configurações), Chat, Atividades (contador), Chamadas e Anexos; o Ramal entra com o SIP (Etapa 9). A Pesquisa do desenho acima **não** é um item da barra: o web e o Kotlin põem a pesquisa em todos os chats na lista de conversas (PES-02, 8.5).

---

## 5. O que reaproveitar

| De onde | O quê | Como |
|---|---|---|
| **Kotlin** (`reescrita`) | Regras e desenho de `RealtimeClient`, `ConexaoTempoReal`, `SyncManager`, `EnvioMensagens`, repositórios, `GerenciadorChamadas`/`EstadoChamada`, `:core:webrtc` (`ClienteWhipWhep`, `SdpOpus`, `DetectorDeFala`), `Sigilo` | Porte para Rust com os **mesmos nomes** de tipos e funções (em português, como no Kotlin) e os **mesmos testes** como especificação |
| **Web** (`1dab7dd`) | Comportamento, textos (doc 03 §6), `stores/call.ts` (protocolo da chamada), figurinhas Noto, emojis | Referência de comportamento; textos copiados |
| **Iron** | `TrayIcon`, `Taskbar`, `Notification`, `ChatBubble`, `Waveform`, `RecordButton`, `LevelMeter`, `EmojiPicker`, `Lottie`, `Markdown`, `DocViewer`, `MediaPlayer`, `CameraView`, `Microphone`, `VirtualList` (com IR-01) | Componentes prontos; o que falta, IR-nn (doc 09) |
| **Delphi** (congelado) | `docs/design/cores.md` (as cores são deste app), *fixtures* que ainda valem (recapturar: doc 02 §5), a lista WIN-01–WIN-33 (vira DSK-xx no doc 05), o protótipo `ferramentas/prototipo-ws/` (o que o servidor faz com *ping*), a bancada WHIP/WHEP | Consulta; **nenhum código Delphi entra na nova base** |

---

## 6. Pilha de mídia das chamadas (ADR 0004 — decidir depois do protótipo P3)

| Opção | Como | Prós | Contras | Esforço (ordem de grandeza) |
|---|---|---|---|---|
| **A — libwebrtc da LiveKit** (preferência) | Crates `libwebrtc`/`webrtc-sys` (Apache-2.0; libwebrtc do Google, BSD-3), sinalização própria WHIP/WHEP por `reqwest`, vídeo no `FrameSink` do Iron | Motor do Chrome (AEC3, NS, AGC, NetEQ, controle de banda), captura de tela, H264/VP9 + Opus; **mesma API de objetos do Kotlin** (porte direto do `:core:webrtc`); interface da chamada 100% Iron, com controles por cima do vídeo | Binário pré-compilado baixado no build (dezenas de MB; fixar versão e SHA-256); o ADM com AEC fica no crate `livekit` (conferir se dá para usar sem o resto do SDK); atualizar a libwebrtc de tempos em tempos | **3–6 semanas** |
| B — WebView2 com o módulo de chamada do web (reserva) | Form da chamada com o `WebView` do Iron numa rota "chamada embutida" do web; ponte `postMessage` ↔ Rust | Paridade mantida pelo web; nenhuma DLL de mídia nossa; H.264 licenciado no Edge | IR-24 (permissões, script antes da carga, pasta de dados); interface da chamada em HTML; nada do Iron por cima do vídeo; 150–300 MB por instância; **exige a rota no web** e passar o token | 2–4 semanas + IR-24 + rota no web |
| C — webrtc-rs ou str0m (Rust puro) | Só transporte (ICE, DTLS, SRTP) | Sem binário de fora | Codecs, AEC/NS e captura de tela viriam de fora: na prática, escrever um motor de VoIP (o erro do FMX com Pion) | 16–30+ semanas (descartada) |

**Protótipo P3 (Etapa 0), antes de investir:** opção A com áudio nos dois sentidos via TURN entre o desktop e o web, em redes diferentes, com alto-falante (sem eco), e a gravação conferida no MediaMTX. Se A falhar (AEC sem o SDK, binário, licença), protótipo da B. A *trait* `MidiaChamada` isola a escolha do resto do app.

**Em qualquer opção, o que fica em Rust/Iron:** o gerenciador de chamadas (§3.6), toque, chamada recebida no topo, bandeja, barra de tarefas, atalhos, "ocupado", pendentes e histórico.

---

## 7. Fases

| Fase | Entrega demonstrável | Itens (doc 06) | Iron (doc 09) |
|---|---|---|---|
| **F0 Fundação** | *Workspace* com o app Iron vazio (tema, janela, bandeja), registro com redação, preferências, sessão DPAPI, `ConversaApi` tipada, `RealtimeClient` conectando **com reconexão**, SQLite, testes e *clippy* rodando | FC-100… | IR-28, IR-16, IR-18, IR-23 (manifesto, AUMID) |
| **F1 Sessão e conversas** | Servidor e login; lista de conversas viva (fixar, arquivar, presença, digitando); contatos; grupos; "Sair"; regra D14 | FC-200… | — |
| **F2 Mensagens núcleo** | Chat com lista virtual, paginação correta, envio otimista, status, oculta, bolha de chamada, *links*, digitando, respostas de postagem | FC-300… | IR-01, IR-02, IR-03, IR-06 |
| **F3 Anexos** | Enviar e receber imagens, áudios (gravação tipo 5), vídeos e arquivos; visualizador; PDF; transcrição; arrastar e soltar; colar | FC-400… | IR-04, IR-07, IR-08, IR-11, IR-12 (IR-30 para o campo rico: decidida no FC-416 e feita na etapa 7 se entrar antes do corte; até lá, o contorno) |
| **F4 Ações** | Menu (clique direito, botão de ações), reações, responder, encaminhar, ocultar, menções, figurinhas, código/Markdown, agendar, votação, rascunho, resumos | FC-500… | IR-13, IR-14 |
| **F5 Notificações e Windows** | Toasts com resposta, sons, "não perturbe", contador, piscar, iniciar com o Windows, instância única com *deep link* | FC-600… | IR-17, IR-19, IR-20, IR-21 |
| **F6 Chamadas** | `GerenciadorChamadas` + mídia do ADR 0004; recebida/efetuada, grupo, vídeo, tela por ação explícita, ponteiro, histórico | FC-700… | IR-25 (IR-24 só na reserva) |
| **F7 Restante** | Atividades, pesquisa, perfil, configurações (inclusive Sistema e Acessos), mapa | FC-800… | IR-15, IR-26, IR-29 |
| **F8 Extras e distribuição** | Janela de conversa separada, SIP, instalador assinado, atualização automática, Linux/macOS | FC-900… | IR-23 (assinatura, atualização), IR-09, IR-10, IR-05, IR-22, IR-27 |

**Corte para substituir o app Delphi:** fim da F6 com todos os P0.

**Fases × etapas do `TODO.md`** (a mesma numeração de etapas do TODO do FMX, para o índice do histórico continuar valendo): Etapa 0 = decisões, repositório e protótipos P1–P4; Etapa 1 = F0; 2 = F1; 3 = F2; 4 = F3; 5 = F5; 6 = F6; 7 = F4 (as ações vêm depois das chamadas); 8 = F7; 9 = F8.

---

## 8. Critérios de aceite globais

1. **Contrato:** todo DTO tem teste de desserialização com JSON real (*fixture* do doc 01 ou capturado do servidor de desenvolvimento).
2. **Segurança:** validação de certificado sempre ligada; sem senha salva; só o token, com DPAPI; sem token, senha ou conteúdo de mensagem no registro; identificador de anexo validado; vídeo e tela nunca enviados sem ação explícita.
3. **Responsividade:** nenhuma E/S na thread da interface (teste com servidor lento: a janela continua respondendo).
4. **Tempo real:** derrubar a API, suspender o PC e trocar de rede → reconecta sozinho e recupera o que perdeu, sem duplicar.
5. **Outros aparelhos:** com o desktop na bandeja, bloqueado ou parado há 10 min, o celular volta a receber push (regra D14).
6. **Chamadas:** a matriz manual de testes de chamada passa (sem eco no alto-falante), e a gravação aparece no servidor.
7. **Desktop:** bandeja com "Sair"; instância única; DPI e vários monitores; atalhos do doc 03 §7.
8. **Acessibilidade:** login → conversa → mensagem → atender chamada operável só pelo teclado e lido pelo Narrador (IR-26).
9. **Código:** `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` e `cargo deny check` limpos; Iron fixo num commit conhecido da `iron-conversa`.
10. **Paridade:** doc 05 atualizado a cada fase, com evidência por item marcado ✅.

---

## 9. Riscos e mitigação

| Risco | Impacto | Mitigação |
|---|---|---|
| Iron jovem e mudando (R1–R9 do doc 04) | Quebra entre versões; componente que falta no meio de uma fase | Iron fixo na worktree; IR-nn antes da fase que precisa (doc 09 §4); testes de tela do app rodando a cada atualização do Iron |
| Mudanças no Iron divergem da `main` do Iron | Retrabalho ao juntar | Mudanças pequenas, com as regras do Iron (doc 09 §1), registradas no `AJUSTES-PENDENTES.md`; junção pelo autor do Iron |
| Servidor sem S2/S18 e S13 | Desktop sempre conectado deixa o celular sem push; login diário | Regra D14 e D13; pedir S2/S18 e S13 (doc 08 §2.3) |
| Pilha de mídia | Maior risco técnico (eco, TURN, binário) | Protótipo P3 na Etapa 0; *trait* `MidiaChamada`; reserva WebView2 |
| Áudios do web em WebM/Opus | O desktop não toca a voz gravada no web | IR-07 na F3 (P0); protótipo P4 |
| TLS do `rustls` com o mkcert | "Não conecta" no desenvolvimento | Protótipo P2; nunca desligar a validação |
| `Ui` não é `Send` + tokio | Erros de concorrência na tela | Ponte única (§3.8), `post_to`, testes de tela sem janela |
| Contrato em movimento | Retrabalho | DTOs isolados + *fixtures* + revisão semanal (`TODO.md`) |
| Disco quase cheio (o `target/` passa de 1,4 GB; a libwebrtc soma mais) | Build interrompido | Conferir o espaço antes de builds longos; `cargo clean` no fim; parar abaixo de ~1 GB |
| Volume (178 funcionalidades) | Prazo | P0 → P1 → P2; não perseguir P3 antes do corte |

---

## 10. Protótipos recomendados (Etapa 0, antes de tudo)

1. **P1 — Build:** *workspace* com o app Iron vazio (paleta, janela, bandeja) dependendo do Iron pela worktree `iron-conversa`; `cargo test`, `clippy`, `fmt`; tamanho do exe em *release*; confirmar que o `iron-tool generate` mantém o caminho do Iron (§2).
2. **P2 — Rede e tempo real:** `reqwest` com `rustls-platform-verifier` fazendo login em `https://localhost/api/` com o certificado do mkcert (sem desligar nada); `tokio-tungstenite` em `wss://localhost/ws/` mandando `{tipo:1}`, recebendo um WS 2 enviado pelo web, sobrevivendo a 5 minutos ocioso (*ping*) e a `docker restart api`; o resultado chega à janela por `post_to`.
3. **P3 — Chamada (ADR 0004):** libwebrtc da LiveKit publicando o microfone por WHIP via TURN numa chamada criada pelo web, assistindo o web por WHEP, com alto-falante e sem eco, gravação conferida no MediaMTX e vídeo do web num `FrameSink`.
4. **P4 — Áudio do web:** tocar um `audio/webm` (Opus) gravado no web, para escolher o caminho da IR-07.

> Os protótipos usam só o servidor de desenvolvimento e as contas de teste; a chamada do P3 é entre duas contas de teste (avisar antes, porque toca como chamada real).

---

## 11. Escolhas de detalhe (recomendação; o responsável pode rever)

Levantadas na revalidação dos docs 01 e 03 (§7.14 do doc 03). Sem resposta do responsável, vale a recomendação.

| # | Pergunta | Recomendação | Por quê |
|---|---|---|---|
| E1 | Depois de 30 s tocando sem resposta: `recusar {nao_atendeu:true}` (como o web) ou só parar de tocar? | **Contorno da S44 (doc 08):** no desktop, tocar **45 s** antes de recusar (o celular e o web, com 30 s, decidem primeiro, e o WS 53 a si mesmo para o desktop); com o usuário longe (sessão bloqueada, parado há mais de 10 min ou socket fechado pela D14), **não tocar nem recusar**; pendente achada ao abrir ou no *polling*, mesmo com mais de 25 s, **não recusar** (o web recusa: `conversa-web/src/stores/call.ts:2071-2074`), só mostrar como perdida quando o servidor marcar | O primeiro aparelho a recusar derruba o toque de todos (doc 01, pegadinha 119); um desktop sem ninguém na frente não pode cortar o celular. O ajuste certo é no servidor (S44) |
| E2 | Fechar o WebSocket com o usuário longe? | **Sim** (D14) | Única forma de liberar o push dos outros aparelhos sem S2/S18 |
| E3 | Pré-conexão enquanto toca: o web abre microfone **e câmera** e publica com as trilhas desligadas (`conversa-web/src/stores/call.ts:743-770`); a luz da webcam acende antes de atender | **Microfone sim, com a trilha desligada; câmera só depois de atender** (conferir o que o Kotlin faz) | Atender sem atraso no áudio; a câmera ligada sem ação do usuário fere a regra de vídeo do projeto |
| E4 | O tipo 63 leva uma conversa por conexão: com várias janelas de conversa (CON-10), qual mandar? | **A da janela visível que teve o foco por último** | É a que o usuário está olhando |
| E5 | Barra de reações no macOS (Ctrl + clique já é o clique direito lá) | Decidir quando chegar ao macOS (Cmd + clique direito é a candidata) | Windows primeiro |
| E6 | Office: abrir no programa do sistema ou visualizador próprio? | **Os dois:** `DocViewer` do Iron para PDF, planilhas e o texto do DOCX; "Abrir com o programa padrão" sempre à mão | O `DocViewer` não desenha DOCX/PPTX como o web |
| E7 | Escolher dispositivos (microfone, câmera, saída), iniciar com o sistema, ficar na bandeja, notificação que fica na tela | **Sim** para dispositivos (o Iron lista entradas, câmeras e saídas), bandeja e iniciar com o sistema (minimizado); notificação que fica na tela **só a de chamada** | Comportamento de desktop (doc 03 §7) |
| E8 | Guardar a senha no cofre do sistema? | **Não**, nunca (D13); login de novo quando o token vencer | Regra de segurança do projeto; pedir o S13 |
| E9 | Pilha SIP do desktop (SIP-01…06, P2/P3, F8) | **Decidir na F8**, com um protótipo: SIP sobre WSS como o `sip.js` do web, mídia pela mesma libwebrtc das chamadas, licença permissiva (nada de GPL ligado: D19) | O Android ainda não fechou o *spike* Linphone × PJSIP; os dois candidatos dele têm GPL |

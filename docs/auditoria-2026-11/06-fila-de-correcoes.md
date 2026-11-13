# 06 — Fila de trabalho (FC) do cliente desktop novo (Rust + Iron)

**Data:** 2026-11-09 · **Plano:** `07-plano-nova-base.md` (decisões D1–D20, crates do §2, componentes do §3, fases F0–F8 do §7, critérios do §8, protótipos P1–P4 do §10) — esta fila casa com ele item a item.
**Base:** docs 01–04, 08 e 09 desta pasta; a fila do Android (`conversa-android-kotlin/docs/auditoria-2026-10/06-fila-de-correcoes.md`, com as notas até 2026-10-27) e a do FMX (`docs/auditoria-2026-10/06-fila-de-correcoes.md`, 2026-10-08); o `TODO.md` e o código do Kotlin (branch `reescrita`, `35fd51d`).
**Referências de comportamento:** o web (`conversa-web`, `1dab7dd`) e o Kotlin. O Delphi (a nova base e o `legado/`) fica **congelado**, só para consulta; nada dele entra na solução.
**Status:** proposta, como o plano (ADR 0003 aceito quanto à direção, com decisões abertas; ADR 0004 depende do protótipo P3). Ainda não há código Rust do app: o `TODO.md` novo vai seguir esta fila, bloco a bloco.

## Como ler

- Cada item: `FC-nnn · título` — **prioridade · fase · destino · depende de**; depois **Fazer**, **Aceite** (teste ou verificação concreta) e **Ref.**
- **Prioridade:** **P0** bloqueia substituir o app Delphi (corte: fim da F6 com todos os P0, doc 07 §7) · **P1** paridade essencial · **P2** paridade completa · **P3** opcional (não perseguir antes do corte).
- **Fase:** F0–F8 do doc 07 §7. "Etapa 0" = antes da F0: decisões, repositório, preparar o Iron e os protótipos P1–P4 (doc 07 §10).
- **Cada item fica no bloco da fase em que começa.** Por isso alguns números vêm de outra faixa (ex.: FC-609 na F1, FC-902 na F6, FC-319 na F7): a regra de numeração (§0) vale mais que a faixa. Dentro de cada bloco, a ordem é a ordem sugerida de execução.
- **Destino:** os crates do doc 07 §2 (`conversa-modelo`, `conversa-rede`, `conversa-banco`, `conversa-sessao`, `conversa-dados`, `conversa-midia`, `conversa-webrtc`, `conversa-chamada`, `conversa-registro`, `conversa-sistema`, `conversa-testes`), `app/` (forms, handlers, telas, `locales/pt-BR.json`), a raiz do *workspace*, `docs/`, `ferramentas/`, `testes/fixtures/`, ou **Iron** (worktree `iron-conversa`, só por uma IR-nn do doc 09).
- **Referências cruzadas:** `Dn` = decisão do doc 07 §1; `IR-nn` = pendência do Iron (doc 09); `Sn` = pendência do servidor (doc 08, numeração única S1–S49); `Wn` = achado no web (doc 08 §4); `AUT-01`, `CON-…`, `MSG-…` etc. = funcionalidade do web (doc 03); `WIN-nn` = requisito de desktop do FMX (`docs/auditoria-2026-10/05-matriz-paridade.md`), que é o **DSK-nn** do doc 05 desta pasta (mesmo número); `#n` = problema do app FMX (`docs/auditoria-2026-10/04`); `§x` = seção do contrato (doc 01).
- **K** = `conversa-android-kotlin` (branch `reescrita`). `K core/network RealtimeClient.kt` é o arquivo `RealtimeClient.kt` do módulo `core/network` (o caminho do pacote, `src/main/kotlin/com/conversa/app/…`, fica de fora: ache pelo nome). Os testes do Kotlin (`…Test.kt`) são a **especificação** do porte (doc 07 §5).
- **W** = `conversa-web/src` em `1dab7dd` (os sons e as figurinhas estão em `conversa-web/public/`).
- **Desktop (doc 03 §7.n)** = os comportamentos de desktop do web na §7 do doc 03 desta pasta (7.1–7.13 com a numeração do FMX, revalidados no web `1dab7dd`; 7.14 = o que o texto do Android dá como "não se aplica" e vale no desktop).
- **Segurança vale em todos os itens** (CLAUDE.md; doc 07 §8 item 2): validação de certificado sempre ligada; nunca guardar a senha; só o token, com DPAPI; nada de token, senha ou conteúdo de mensagem no registro; identificador validado antes de virar caminho de arquivo; vídeo e tela nunca enviados sem ação explícita.
- Testes que tocam como coisa real (chamada entre duas contas de teste, toast, mensagem para outra conta): **avisar o responsável antes**.
- Marque `[x]` ao concluir e anote o commit (`✔ abc1234`).

---

## 0. Numeração

### 0.1 Regras

1. **Mesmo item do Android → mesmo número FC do Android**, para uma correção num lado se achar no outro.
2. **Item só de desktop que já existia no FMX → o número do FMX**, se não colidir com um número do Android de outro assunto. Se colidir, **número novo no mesmo bloco**, depois do maior número usado pelos dois (tabela 0.2).
3. **Item novo** (nem no Android nem no FMX) → número novo no bloco, depois do maior usado pelos dois.
4. Itens do Android que **não se aplicam** ao desktop não entram (§0.5); o número fica com o assunto do Android e não é reaproveitado.
5. Itens do **Iron não se duplicam**: o FC cita a IR-nn do doc 09 em "Depende de" (resumo no Bloco N).
6. Números nunca são reaproveitados. Daqui em diante, cada bloco continua depois do maior número da coluna "Maior" da tabela 0.2 (ou do maior criado aqui).

### 0.2 Faixas por bloco

| Bloco | Fase | Android usa | FMX usava | Maior dos dois | Criados nesta fila |
|---|---|---|---|---|---|
| A | Etapa 0 | 001–007 | 001–008 | 008 | 009 |
| B | — | 010–021 | 020–032 | — | — (não se aplica) |
| C | F0 (e Etapa 0) | 100–113 | 100–115 | 115 | 116–120 |
| D | F1 | 200–226 | 200–215 | 226 | 227–229 |
| E | F2 | 300–319 | 300–316 | 319 | 320 |
| F | F3 | 400–426 | 400–416 | 426 | 427 |
| G | F4 | 500–529 | 500–520 | 529 | — |
| H | F5 | 600–610 | 600–612 | 612 | 613–617 |
| I | F6 | 700–731 | 700–724 | 731 | — |
| J | F7 | 800–817 | 800–810 | 817 | 818–821 |
| K | F8 | 900–904 | 900–908 | 908 | 909–912 |
| L | contínuo | 950–955 | 950–955 | 955 | 956–959 |

### 0.3 Mapa FMX → novo

**Mesmo número e mesmo assunto** (o conteúdo agora é o do Rust/Iron): FC-001–004, FC-008, FC-100–108, FC-114, FC-115, FC-200–214, FC-300–315, FC-400–410, FC-413–416, FC-500–520, FC-604, FC-609, FC-702–716, FC-719–722, FC-800–805, FC-808, FC-809, FC-905–908, FC-950, FC-951, FC-953.

**Mudaram de número, foram juntados ou saíram:**

| FMX (2026-10-08) | Assunto no FMX | Novo | Por quê |
|---|---|---|---|
| FC-005 | Arquivar a documentação antiga | **FC-006** | É o FC-006 do Android; o FC-005 do Android é "limpar o lixo versionado" |
| FC-006 | README e "como compilar" | **FC-006** (README) + **FC-007** (como compilar) | O Android separa os dois |
| FC-007 | `CLAUDE.md`, histórico e ADRs | **FC-009** | O FC-007 do Android é "como compilar" |
| FC-020–FC-032 | Remendos no app Delphi atual | — | Bloco B não se aplica (Delphi congelado; os remendos continuam na fila de outubro, para quem usar o app de abril) |
| FC-107 | Cliente HTTP tipado (com o erro padrão) | **FC-107** + **FC-109** | O erro padrão é o FC-109 do Android |
| FC-109 | Banco local | **FC-110** | É o FC-110 do Android (o FC-109 do Android é o erro padrão) |
| FC-110 | Sessão segura | **FC-111** | É o FC-111 do Android |
| FC-111 | Tempo real | **FC-112** | É o FC-112 do Android |
| FC-112 | Sincronização | **FC-113** | É o FC-113 do Android |
| FC-113 | *Logger* e diagnóstico | **FC-953** | O registro do app do Kotlin (`:core:registro`) é o FC-953 (observabilidade), que no FMX era o "diagnóstico"; o FC-113 do Android é a ressincronização |
| FC-215 | Bandeja e encerramento | **FC-227** | O FC-215 do Android é a presença ativo/ausente |
| FC-316 | Teclado do chat | **FC-320** | O FC-316 do Android são as respostas de postagem (P0) |
| FC-411 | Colar | **FC-412** | É o FC-412 do Android (ENV-11) |
| FC-412 | PDF | **FC-411** | É o FC-411 do Android (ANX-06) |
| FC-600 | Decidir toast × janela própria | — | Resolvido pelo D15 (toast para mensagem, janela própria para chamada); o teste (AUMID, "não perturbe", tela cheia) foi para o aceite do FC-603 |
| FC-601 | Notificação de mensagem | **FC-603** | É o FC-603 do Android (notificação com o app aberto, pelo WebSocket) |
| FC-602 | Quando notificar e tocar | **FC-603** (juntado) | Mesmo item do Android |
| FC-603 | Fechar a notificação | **FC-605** | É o FC-605 do Android (NOT-03) |
| FC-605 | Sons | **FC-613** | O FC-605 do Android é "fechar a notificação" |
| FC-606 | "Não perturbe" | **FC-614** | O FC-606 do Android são os canais de notificação |
| FC-607 | Iniciar com o Windows | **FC-615** | O FC-607 do Android são as permissões pedidas em contexto |
| FC-608 | Barra de tarefas: contador e piscar | **FC-616** | O FC-608 do Android são os atalhos de conversa |
| FC-610 | Protocolo `conversa://` | **FC-617** | O FC-610 do Android é a notificação de resposta a postagem |
| FC-611 | Inatividade | **FC-215** + **FC-609** (juntado) | Os 30 s parado são da presença (FC-215); os 10 min, da regra D14 (FC-609) |
| FC-612 | Privacidade do Windows | **FC-806** | É o FC-806 do Android (permissões, CFG-04) |
| FC-700 | Protótipo e ADR da pilha de mídia | **FC-119** | O FC-700 do Android é o gerenciador de chamadas; o protótipo foi para a Etapa 0 (doc 07 §10, P3) |
| FC-701 | Gerenciador de chamadas | **FC-700** | É o FC-700 do Android |
| FC-717 | Adicionar participante | **FC-718** | É o FC-718 do Android; o FC-717 do Android (CHA-13) virou a janela flutuante |
| FC-718 | Compartilhar a tela | **FC-902** | É o FC-902 do Android (CHA-02, CHA-15); no desktop fica na F6 |
| FC-719 | Chat da chamada (CHA-18 e CHA-24) | **FC-719** + **FC-723** | O Android separa o painel simples (719) do chat completo (723) |
| FC-723 | Qualidade da chamada | **FC-807** | É o FC-807 do Android (CFG-06, CHA-20) |
| FC-724 | Matriz de testes manuais de chamada | **FC-955** | É o FC-955 do Android; o FC-724 do Android é o "chamar de novo" |
| FC-806 | Dispositivos | **FC-818** | O FC-806 do Android são as permissões |
| FC-807 | Atalhos de teclado | **FC-819** | O FC-807 do Android é a qualidade das chamadas |
| FC-810 | Zoom e formatos | **FC-820** | O FC-810 do Android é a privacidade |
| FC-900 | Janela de conversa separada | **FC-903** | É o FC-903 do Android (CON-10) |
| FC-901 | Configuração SIP | **FC-900** | É o FC-900 do Android (SIP-01) |
| FC-902 | Telefonia SIP | **FC-901** | É o FC-901 do Android (SIP-02…05) |
| FC-903 | Cores personalizadas | **FC-904** | É o FC-904 do Android (CFG-05) |
| FC-904 | Instalador | **FC-909** | O FC-904 do Android é a cor de destaque |
| FC-952 | Segurança | **FC-958** | O FC-952 do Android é o R8 |
| FC-954 | Matriz de testes manuais do desktop | **FC-957** | O FC-954 do Android é a política do Play |
| FC-955 | Dados locais | **FC-956** | O FC-955 do Android é a matriz de testes de chamada |

### 0.4 Números criados nesta fila

| FC | Assunto | De onde |
|---|---|---|
| FC-009 | `CLAUDE.md`, `TODO.md`, histórico e auditoria no Git | FMX FC-007 |
| FC-116 | Eventos do sistema (`conversa-sistema`) | doc 07 §3.9, IR-18 (novo) |
| FC-117 | Preparar o Iron na worktree (linha de base) | doc 09 §1.5 e §4 (novo) |
| FC-118 | Protótipo P2 (rede e tempo real) | doc 07 §10 (novo) |
| FC-119 | Protótipo P3 (mídia, ADR 0004) | FMX FC-700 |
| FC-120 | Protótipo P4 (áudio WebM/Opus do web) | doc 07 §10 (novo) |
| FC-227 | Bandeja e encerramento | FMX FC-215 |
| FC-228 | Janela principal e navegação | doc 07 §4 (novo; o Android tinha só a linha 2.5 do TODO) |
| FC-229 | Ocultar a barra de navegação (GER-10) | web `9c6e8a6` (novo; só computador) |
| FC-320 | Teclado do chat | FMX FC-316 |
| FC-427 | Visualizador do Office (ANX-16) | web `9c6e8a6` (novo; o Android não tem FC) |
| FC-613–FC-617 | Sons, "não perturbe", iniciar com o Windows, barra de tarefas, `conversa://` | FMX FC-605–608, FC-610 |
| FC-818–FC-820 | Dispositivos, atalhos, zoom | FMX FC-806, 807, 810 |
| FC-821 | Temas prontos e cores dos balões (CFG-10) | web `8b43965` (novo) |
| FC-909 | Instalador | FMX FC-904 |
| FC-910 | Linux e macOS | doc 07 D4 e F8 (novo) |
| FC-911 | IME com composição (IR-05) | doc 07 §7 F8 (novo) |
| FC-912 | Arrastar um anexo para o Explorer (IR-27) | doc 07 §7 F8 (novo) |
| FC-956–FC-958 | Dados locais, matriz do desktop, segurança | FMX FC-955, 954, 952 |
| FC-959 | Consumo com o app parado na bandeja | doc 07 "Objetivo" (novo) |

### 0.5 Itens do Android que não se aplicam

- **FC-005** (limpar o lixo versionado): conferido em 2026-11-09 com `git ls-files` na branch `iron`: não há lixo versionado; o `.gitignore` do Rust está no FC-004.
- **FC-010–FC-021** (Bloco B: remendos do APK antigo).
- **FC-600** (Firebase), **FC-601** (registrar o token FCM), **FC-602** (tratar o push do FCM; a notificação por conversa está no FC-603): o desktop não usa FCM (doc 01 §7; doc 08 §2).
- **FC-606** (canais de notificação do Android).
- **FC-607** (pedir `POST_NOTIFICATIONS`, *full-screen intent* e bateria em contexto): o app Win32 não tem pedido de permissão por app; o estado e os atalhos `ms-settings:` ficam no FC-806.
- **FC-608** (atalhos de conversa do inicializador, AND-09); a Jump List do Windows é o FC-908.
- **FC-701** (Core-Telecom).
- **FC-952** (R8 e `signingConfig`); a assinatura do desktop é o FC-906.
- **FC-954** (política do Play).
- **Em parte** (o item entra, a parte do Android não): FC-104 (*edge-to-edge*, voltar preditivo), FC-106 (`network_security_config` → `rustls`), FC-111 (Keystore → DPAPI), FC-410 (`ACTION_SEND` → arrastar e soltar), FC-713 (proximidade e rotas do Telecom), FC-717 (PiP → janela flutuante), FC-902 (`MediaProjection` → captura da libwebrtc), FC-903 (Bubbles → janela de conversa separada).

### 0.6 Juntados

- A parte de **recebimento** do FC-215 do Android (`/contatos/presenca`, WS 60 com estado, cores) está no **FC-213**; aqui o FC-215 é o **envio** da minha presença (WS 63).
- **FC-816** do Android (Permissões e Acessos depois da junção `usuarios` → `permissoes`) está no **FC-813**: o app novo já nasce depois da junção.
- FMX FC-601 + FC-602 → FC-603; FMX FC-611 → FC-215 + FC-609 (tabela 0.3).

---

## Bloco A — Decisão e repositório (Etapa 0)

> Só com a autorização do responsável para começar a Etapa 0 (ADR 0003, decisão aberta 4). A branch `iron` já existe (é a atual, criada da `nova-base`).

- [ ] **FC-001 · ADR 0003 e as decisões abertas** — P0 · Etapa 0 · `docs/adr/` · depende de: —
  - **Fazer:** o ADR 0003 já está escrito ("aceito quanto à direção", 2026-11-08, ainda não commitado) e o 0004 está proposto. Colher do responsável as quatro decisões abertas do ADR 0003 (onde fica o Delphi; nome do repositório no GitHub; commits na `iron-conversa`; autorização da Etapa 0) e reconfirmar para o Rust as decisões de sessão sem senha e de desktop × celular (D13, D14; doc 08 §6 item 3). Marcar os ADR 0001/0002 como substituídos.
  - **Aceite:** ADR 0003 com as decisões abertas respondidas e commitado; ADR 0001/0002 com "substituído por 0003/0004"; registro no histórico (fluxo "Planejamento e documentação").
  - **Ref.:** doc 07 §1; ADR 0003; doc 08 §2.2 e §6; K `docs/adr/0001-nova-base.md`.

- [ ] **FC-002 · Preservar e congelar o Delphi em `delphi/`** — P0 · Etapa 0 · raiz do repositório · depende de: FC-001
  - **Fazer:** tag `delphi-nova-base-final` no último commit Delphi da `nova-base` (`b1f5283`); `git mv` da nova base (`app/`, `core/`, `ui/`, os `.pas`/`.dpr`/`.dproj` de `testes/`, `build/`, `ferramentas/verificar-uses/`) para `delphi/`, fora do build; ficam onde estão o `legado/`, o `testes/fixtures/` (o Rust usa), o `ferramentas/prototipo-ws/` (referência) e o `docs/legado/stashes/` (27 patches). **Conferir antes** onde estão a branch `legado/abril-2026`, a tag `legado-v1-final`, as 27 tags `legado/stash-NN` e a `legado/alteracao-base`: este clone (feito do GitHub, ver o *reflog*) **não as tem**, e o `origin` também não (`git ls-remote`, 2026-11-09). Se o clone original sumiu, recriar a branch e a tag em `9678749` (que está no histórico) e registrar que as tags dos *stashes* só sobrevivem como patch de texto.
  - **Aceite:** nenhum `.pas`/`.dpr`/`.dproj` fora de `delphi/` e `legado/` (`git ls-files | grep -E '\.(pas|dpr|dproj)$'`); a tag aponta para o commit anterior ao `git mv`; situação das tags de preservação registrada no histórico.
  - **Ref.:** doc 07 D2 e §2; ADR 0003 (decisão aberta 1); `TODO.md` antigo 0.2; K FC-002 (`app-legado/`).

- [ ] **FC-003 · Publicar** — P0 · Etapa 0 · GitHub · depende de: FC-001, FC-002 · ⛔ o push é feito pelo responsável
  - **Fazer:** push da `iron` e da tag `delphi-nova-base-final`; o que faltar da preservação (FC-002); decidir o nome do repositório (`conversa-windows-fmx` × `conversa-desktop`) e o `origin`; publicar a branch `iron-conversa` do Iron, se o responsável e o autor do Iron quiserem (sem ela, nenhum outro computador nem o CI compila o app: risco R2 do doc 04).
  - **Aceite:** branch e tags no `origin` (`git ls-remote`).
  - **Ref.:** ADR 0003 (decisões abertas 2 e 3); doc 04 R2.

- [ ] **FC-004 · Raiz do *workspace* Cargo e build reprodutível** — P0 · Etapa 0 · raiz · depende de: FC-002
  - **Fazer:** `Cargo.toml` do *workspace* (membros `crates/*` e `app/rust`; perfil `dev` copiado do Iron, dependências com `opt-level = 2`; `[workspace.dependencies]` com o Iron pela worktree); `rust-toolchain.toml` com a versão fixa (MSVC; nesta máquina 1.99; o Iron pede ≥ 1.88, edição 2024); `Cargo.lock` versionado; `.gitignore` com `target/`; `deny.toml` (licenças permissivas, nada de GPL/LGPL ligado; origens permitidas); `.gitattributes` para o fim de linha (o `legado/Conversa.dproj` aparece modificado só por isso e não entra em commit).
  - **Aceite:** um clone limpo com a `iron-conversa` ao lado roda `cargo build --workspace` e `cargo test --workspace`; `cargo deny check` limpo.
  - **Ref.:** doc 07 D3, D18, D19, §2; Iron `examples/OlaNome/rust/Cargo.toml`; K FC-004.

- [ ] **FC-006 · Marcar a documentação de outubro como substituída e reescrever o README** — P1 · Etapa 0 · `docs/`, `README.md` · depende de: FC-001
  - **Fazer:** aviso no topo de cada documento de `docs/auditoria-2026-10/` ("substituído pela auditoria de novembro; base Delphi congelada") e no `TODO.md` antigo (movido para `docs/auditoria-2026-10/TODO-base-delphi.md`); README: o que é, "em reescrita em Rust + Iron", links para `docs/auditoria-2026-11/00-LEIAME.md` (ainda não existe), o CLAUDE.md e o TODO.
  - **Aceite:** README novo; nenhum documento de outubro sem o aviso (`grep -L`).
  - **Ref.:** ADR 0003 "Consequências"; K FC-006.

- [ ] **FC-007 · Como compilar (Rust + Iron)** — P1 · Etapa 0 · `README.md`, `docs/desenvolvimento/servidor-de-dev.md` · depende de: FC-004, FC-117
  - **Fazer:** seção "Como compilar": `rustup` com a *toolchain* MSVC (Build Tools do Visual Studio), a worktree `C:\Users\danie\Desktop\GIT\iron-conversa` (caminho relativo usado pelo Cargo), `iron-tool`, os comandos do CLAUDE.md, a CA do mkcert no repositório do usuário, o disco (parar abaixo de ~1 GB; `cargo clean` no fim); trocar no `servidor-de-dev.md` o que é do Delphi pelo do Rust.
  - **Aceite:** seguindo o README num clone limpo, chega-se a `cargo test` passando e ao app abrindo.
  - **Ref.:** CLAUDE.md "Build e testes"; K FC-007.

- [ ] **FC-009 · `CLAUDE.md`, `TODO.md`, histórico e a auditoria de novembro no Git** — P0 · Etapa 0 · raiz, `docs/` · depende de: FC-001
  - **Fazer:** commitar o CLAUDE.md já reescrito para Rust/Iron, os docs `docs/auditoria-2026-11/` e os ADR 0003/0004 (hoje não rastreados), com o registro no histórico; escrever o `TODO.md` novo a partir desta fila (uma linha por ação, com linhas **Teste:**) e mover o antigo para `docs/auditoria-2026-10/TODO-base-delphi.md`.
  - **Aceite:** `git status` sem os docs da auditoria não rastreados; `TODO.md` novo com as etapas na ordem da §"Ordem macro"; hash no histórico.
  - **Ref.:** CLAUDE.md "Como trabalhar com o `TODO.md`"; FMX FC-007.

- [ ] **FC-008 · Branches e histórico** — P2 · Etapa 0 · repositório · depende de: FC-003 · ⛔ só com autorização
  - **Fazer:** decidir sobre o fonte proprietário `src/fmx/FMX.Platform.Win.pas` no histórico público (#94): reescrever o histórico (quebra clones) ou não. As branches `keen-buck` e `vigorous-lichterman` do FMX não estão neste clone nem no `origin` (conferido em 2026-11-09): nada a apagar aqui.
  - **Aceite:** decisão registrada no histórico.
  - **Ref.:** FMX FC-008; `TODO.md` antigo 0.10.

## Bloco B — Remendos no app atual

> **Não se aplica.** O app Delphi (nova base e `legado/`) está congelado (ADR 0003) e esta fila é do cliente novo; os remendos do app de abril seguem, se alguém precisar, no Bloco B da fila de outubro (`docs/auditoria-2026-10/06`, FC-020–FC-032).

---

## Bloco C — Fundação (F0)

> Detalhes no doc 07 §2–§3. Todo item produz código **com testes**. Também da F0, no Bloco L: **FC-950** (testes) e **FC-953** (registro com redação). Os quatro primeiros itens são da Etapa 0 (doc 07 §10) e decidem o resto: o FC-119 decide o ADR 0004.

- [ ] **FC-117 · Preparar o Iron na worktree e tirar a linha de base** — P0 · Etapa 0 · Iron (`iron-conversa`) · depende de: FC-001
  - **Fazer:** conferir o espaço livre no C:; `rustup target add wasm32-unknown-unknown`; `cargo install cargo-ndk`; `ANDROID_NDK_HOME` apontando para o NDK `30.0.16248370` (`%LOCALAPPDATA%\Android\Sdk\ndk`); rodar na `iron-conversa`, **sem mudanças**, a bateria "antes do commit" do doc 09 §1.5 (`cargo test --workspace --exclude iron-platform-winit`; `cargo test --release -p iron-controls --test giant_screen`; `cargo check --target wasm32-unknown-unknown` e `cargo ndk -t x86_64 -P 26 check` de um crate de cada tipo); anotar tempos, espaço usado e falhas que já existem; `cargo clean` no fim.
  - **Aceite:** registro no histórico (fluxo "Iron") com o resultado de cada comando no `db6f961`; as falhas preexistentes listadas, para não serem atribuídas às IR-nn depois.
  - **Ref.:** doc 09 §1.5 e §4 item 1; doc 04 R5.

- [ ] **FC-100 · Projeto Iron do app (protótipo P1)** — P0 · Etapa 0 · `app/`, raiz · depende de: FC-004, FC-117
  - **Fazer:** `app/Conversa.ironproj` (paleta de `docs/design/cores.md`, idioma pt-BR, ícone, publicação); `app/rust` (lib + bin, `build.rs` com o `iron-build`, `src/main.rs`); janela principal vazia com o tema e o ícone de bandeja; Iron pela worktree, `default-features = false`, renderizador Direct2D no Windows.
  - **Aceite:** `cargo build` e `--release`, `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo fmt --check` passam (🆕 2026-11-09: sem `--all`, que inclui as dependências por caminho, o Iron); tamanho do exe em *release* anotado; depois de `iron-tool generate` (ou "Gerar código" na IDE), **a linha do `iron` continua apontando para a `iron-conversa`** (pegadinha do doc 07 §2); a janela abre com a cor de fundo da paleta.
  - **Ref.:** doc 07 §10 P1, D3, D5, D18; doc 04 §2.

- [ ] **FC-118 · Protótipo P2: rede e tempo real** — P0 · Etapa 0 · `ferramentas/` (descartável) · depende de: FC-100
  - **Fazer:** `reqwest` com `rustls-platform-verifier` fazendo login em `https://localhost/api/` com o certificado do mkcert, **sem desligar nada**; `tokio-tungstenite` em `wss://localhost/ws/` mandando `{"tipo":1,"token":…}` (tipo como número), recebendo um WS 2 mandado pelo web, aguentando 5 min ocioso (*ping*) e um `docker restart api`; o resultado chega à janela por `post_to`. Contas de teste do servidor de desenvolvimento.
  - **Aceite:** as quatro provas acima registradas no histórico, inclusive o que o verificador faz com a checagem de revogação que derruba o `curl` do Windows; decisão registrada entre `rustls-platform-verifier` e `rustls-native-certs`.
  - **Ref.:** doc 07 §10 P2, D10, D11; `ferramentas/prototipo-ws/` (o que o servidor faz com *ping*); doc 01 §1 e §6.7.

- [ ] **FC-119 · Protótipo P3: mídia das chamadas e ADR 0004** — P0 · Etapa 0 · `ferramentas/` (descartável), `docs/adr/` · depende de: FC-100, FC-118; IR-24 (só se a reserva B for testada) · ⚠️ avisar antes: a chamada entre duas contas de teste toca como real
  - **Fazer:** opção A (libwebrtc da LiveKit: crates `libwebrtc`/`webrtc-sys`) publicando o microfone por WHIP via TURN numa chamada criada pelo web, assistindo o web por WHEP, com alto-falante; o vídeo do web num `FrameSink` (`VideoPlayer::sink`, contorno da IR-25). Se A falhar (AEC sem o SDK, binário, licença), protótipo da B (WebView2 com a página de chamada do web; IR-24 e uma rota no web).
  - **Aceite:** os 6 critérios do ADR 0004: áudio nos dois sentidos desktop ↔ web em redes diferentes pelo TURN; **sem eco** com alto-falante; vídeo nos dois sentidos com o remoto no `FrameSink` e tela só por ação explícita; gravação no MediaMTX (H264 ou VP9 + Opus); binário com versão e SHA-256 fixos e `cargo deny` limpo; tamanho do instalador e tempo de build registrados. ADR 0004 aceito (ou a B escolhida, com o motivo).
  - **Ref.:** doc 07 §6, §10 P3, D16; ADR 0004; doc 04 §3.6; K `core/webrtc` (`FabricaWebRtc.kt`, `ClienteWhipWhep.kt`, `SdpOpus.kt`); W `stores/call.ts`; FMX FC-700.

- [ ] **FC-120 · Protótipo P4: áudio gravado no web** — P0 · Etapa 0 · `ferramentas/`, doc 09 · depende de: FC-100, FC-117
  - **Fazer:** tocar no `MediaPlayer` do Iron um `audio-<ts>.webm` (Opus) gravado no web e um `.ogg`/`.opus`, testando os caminhos da IR-07 (feature `mkv` do symphonia + decodificador Opus por *binding* da libopus ou em Rust); conferir a duração (a gravação WebM do navegador não traz a duração: doc 03 ANX-10) e a licença.
  - **Aceite:** um áudio do web toca com posição e duração certas num programa de teste; caminho escolhido registrado na IR-07 do doc 09.
  - **Ref.:** doc 07 §10 P4; doc 09 IR-07; W `composables/useAudioRecording.ts`.

- [ ] **FC-101 · Crates do *workspace*** — P0 · F0 · `crates/*` · depende de: FC-100
  - **Fazer:** os 11 crates do doc 07 §2, cada um com um teste; as regras de dependência (`modelo` sem dependência interna; `rede`, `banco`, `sessao`, `registro` só de `modelo`; `dados` junta os quatro; `midia`, `webrtc`, `chamada` usam `dados`; só o `app/` depende do Iron, além do `iron-media` em `midia`/`webrtc`); o `conversa-testes` com os *fakes* da `ConversaApi` e do socket, as *fixtures* e o relógio controlado.
  - **Aceite:** `cargo tree` confirma as regras (nenhum crate do núcleo puxa o `iron`); sem ciclos; `cargo test --workspace` passa sem abrir janela.
  - **Ref.:** doc 07 §2, D6; K CLAUDE.md "Estrutura dos módulos"; K `core/testing` `Testes.kt`.

- [ ] **FC-102 · Qualidade automática e CI** — P0 · F0 · raiz, `ferramentas/`, `.github/` · depende de: FC-101; IR-28
  - **Fazer:** um script (`ferramentas/verificar.ps1`, nome a decidir) que roda `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (com os testes de tela sem janela, `app()` do Iron) e `cargo deny check`; o mesmo no GitHub Actions (`windows-latest`) — ⛔ só com a `iron-conversa` acessível ao CI (FC-003); IR-28 (`ui_snapshot` no `McpServer`) para um agente ver a janela nos testes manuais.
  - **Aceite:** o script sai com erro quando um teste falha ou há aviso do *clippy*; um PR mostra o status (quando o CI existir).
  - **Ref.:** doc 07 D20, §8 item 9; doc 04 §2 e R2; K `.github/workflows/android.yml`; FMX FC-102.

- [ ] **FC-103 · Composição e ponte do núcleo para o Iron** — P0 · F0 · `app/rust` (`main.rs`, `telas/`), `conversa-dados` · depende de: FC-101
  - **Fazer:** runtime `tokio` *multi-thread* criado no `main` antes do Iron; `Nucleo::montar(handle, config)` com os repositórios, o socket e as chamadas; `watch` para estado atual e `broadcast` para eventos (D8); uma ponte por form que assina e entrega por `Poster::post_to` e para quando o form fecha; um *ViewModel* por tela (struct + canal), handlers sem E/S; estado de tela Carregando/Conteúdo/Vazio/Erro (≈ `UiState`). CPU pesado sem rede: `iron::background`.
  - **Aceite:** tela de exemplo com teste sem janela: o estado muda no núcleo e a tela mostra; fechar o form encerra a tarefa da ponte sem vazamento nem *panic*. O `post_to` do Iron não devolve nada: quem encerra é o `Drop` da ponte, que cai com o `Data` do form liberado (corrigido em 2026-11-09, registro `2026-11-09-17`).
  - **Ref.:** doc 07 D6–D8, §3.8; K `core/ui` `UiState.kt`, `EventosUnicos.kt`; FMX FC-103 (barramento).

- [ ] **FC-104 · Design: paleta, textos e componentes base** — P0 · F0 · `app/` (`Conversa.ironproj`, `locales/pt-BR.json`, forms) · depende de: FC-100
  - **Fazer:** os tokens de `docs/design/cores.md` §7 na paleta do projeto Iron (claro; escuro como proposta); `locales/pt-BR.json` com os textos do web acentuados (doc 03 §6; W4); componentes: avatar com a inicial pelo grafema (emoji incluso) e cor estável, que some para a inicial quando a imagem falha (GER-07; `Avatar` do Iron com `presence`); diálogo de confirmação com variante perigo, foco em "Cancelar", Esc/Enter (GER-03; `MessageDialog`); faixa de aviso não modal (GER-01; `Banner`/`Snackbar`); estados Carregando/Vazio/Erro.
  - **Aceite:** tela de exemplo com todos os componentes (teste sem janela e captura); nenhum literal de cor nos forms e no código (só nomes da paleta) e nenhum texto de interface fora do `locales` (conferido por `grep`).
  - **Como ficou (2026-11-09, registro `2026-11-09-18`):** o avatar é uma classe do app (`AvatarConversa`), e não o `Avatar` do Iron (duas letras, cor pelo nome, imagem que falha fica em branco); a confirmação é um form do projeto (`frmConfirmacao`), e não o `MessageDialog` (sem Esc, foco no botão vermelho, "Cancelar" fixo); a faixa é o `Banner`, e não o `Snackbar` (cores fora da paleta). As três diferenças estão na IR-31. O "`grep`" do aceite é o teste `textos_e_cores`.
  - **Ref.:** doc 07 D5; doc 04 §3.2; K `core/ui` `Cores.kt`, `Tema.kt`, `Avatar.kt`, `Dialogos.kt`, `AvisosGlobais.kt`; W `components/DialogoConfirmacao.vue`; FMX #72, #90.

- [ ] **FC-105 · Endereço do servidor (`ServerConfig`)** — P0 · F0 · `conversa-rede`, `conversa-sessao`, `app/` · depende de: FC-107, FC-111
  - **Fazer:** um campo só, "Endereço do servidor" (sem `/api` e sem `:443`); derivar `<base>/api/`, `wss://host[:porta]/ws/` (barra final obrigatória: `/ws` recebe 301, que o cliente não segue) e `<base>/webrtc/`; "Testar conexão": rota protegida sem token → 401 com `{error}` (é um Conversa), HTML (não é a API), erro de TLS (certificado não confiável, com o guia do mkcert); `GET /recursos` para saber o que o servidor tem (FC-419); assistente na primeira execução e aba "Servidor" (FC-804); trocar de servidor = sair da conta.
  - **Aceite:** testes da derivação (`https://x` → `wss://x/ws/`; `http://x:8080` → `ws://x:8080/ws/`; barra final; `:443` removido); trocar o servidor reconfigura REST, WebSocket e mídia sem reiniciar.
  - **Ref.:** doc 07 §3.1; K `core/network` `ServerConfig.kt` (+ `ServerConfigTest.kt`); K `feature/auth` `ServidorViewModel.kt`; WIN-01.
  - **Como ficou (2026-11-09, registro `2026-11-09-25`):**
    - `ServerConfig` no `conversa-rede` (`servidor.rs`), com a derivação do Kotlin. Recusa também o espaço no meio e o usuário/senha no endereço;
    - "Testar conexão" (`testar_servidor`): só o 401 com `error` é um Conversa. **Diferente do Kotlin:** o `http://` não é testado (`SemTls`), sem *fallback* para HTTP e sem confiar no certificado na primeira vez; o certificado recusado dá o motivo e o guia do mkcert;
    - `ConversaApi::recursos` (`GET /recursos`), para o FC-419;
    - o endereço fica no `ServidorRepositorio` (`conversa-dados`), a fonte única. O REST lê a base a cada requisição; o WebSocket (FC-112) e a mídia assinam a troca;
    - o assistente do primeiro uso é o `frmServidor` com o `ServidorViewModel`, aberto pela janela principal quando não há servidor; fechar sem salvar fecha o app. A aba "Servidor" fica no FC-804;
    - "trocar de servidor = sair da conta" espera o "Sair da conta" do FC-202 (TODO 2.4): o `salvar` já diz quando o servidor é outro (`TrocaDeServidor::Outro`).
    - **2026-11-10 (registro `2026-11-10-13`):** o assistente salva pelo `Nucleo::trocar_servidor`. Com a sessão aberta, outro servidor sai da conta antes de salvar, e o mesmo servidor escrito de outro jeito mantém a sessão (`conversa-dados/tests/fim_da_sessao.rs`).

- [ ] **FC-106 · TLS correto** — P0 · F0 · `conversa-rede` · depende de: FC-118
  - **Fazer:** `rustls` com as raízes do sistema (o verificador escolhido no FC-118), para a CA do mkcert valer no desenvolvimento; **proibido** aceitar qualquer certificado (nenhum `danger_accept_invalid_certs` ou verificador próprio que aceite tudo); certificado não confiável → mensagem clara com o guia do mkcert. O mesmo verificador no `reqwest` e no `tokio-tungstenite`.
  - **Aceite:** conecta ao servidor de desenvolvimento com a CA instalada; recusa, com a mensagem, um servidor TLS local de certificado autoassinado (teste automatizado); `grep` sem `danger_` no código.
  - **Como ficou (2026-11-09, registro `2026-11-09-19`):**
    - `conversa_rede::tls::Tls` é a configuração única do REST e do WebSocket, com o `ring` na própria configuração, sem nada instalado no processo;
    - o núcleo devolve o motivo do certificado recusado, e o app monta a mensagem pelo catálogo (`mensagens.rs`);
    - a confiança no primeiro uso do `ConfiancaServidor.kt` (só no debug do Android) **não** entrou;
    - o "`grep`" do aceite é o teste `certificado_sempre_validado`, que também barra um verificador próprio.
  - **Ref.:** doc 07 D10; K `core/network` `ConfiancaServidor.kt` (+ teste); WIN-02.

- [ ] **FC-107 · Cliente HTTP** — P0 · F0 · `conversa-rede` · depende de: FC-101, FC-953
  - **Fazer:** **um** `reqwest::Client` (REST, WHIP/WHEP, downloads e uploads em *streaming*) com `rustls`; `Authorization: Bearer` por camada (nunca nas URLs assinadas); UTF-8; *query* codificada; *timeouts*; repetição só em idempotentes; `ConversaApi` tipada (as rotas do doc 01); cada requisição no registro com tempo e status, **sem token nem corpo**.
  - **Aceite:** testes com servidor HTTP falso local: sucesso, 401, `{error}`, HTML 502, 503, *timeout*, JSON inválido, acentos e emoji de ida e volta; o registro de um teste não contém o token.
  - **Ref.:** doc 07 D10; K `core/network` `ConversaApi.kt`, `Interceptadores.kt`, `RegistroHttp.kt`, `RedeTest.kt`; FMX #24, #25, #39.
  - **Como ficou (2026-11-09, registro `2026-11-09-20`):**
    - `conversa_rede::http::ClienteHttp`, com as camadas de endereço (a base da API lida a cada requisição), token (só na `/api/` do servidor configurado e fora das rotas públicas), repetição (só GET e HEAD sem resposta) e registro (uma linha por requisição, sem cabeçalho nem corpo);
    - o que veio fora do 2xx volta como `FalhaHttp::Status`, com o corpo: a classificação para a tela (sessão expirada, servidor indisponível, "aguarde") é o FC-109 (TODO 1.9);
    - a `ConversaApi` com as rotas da sessão; o *fake* é o `ServidorHttpFalso` do `conversa-testes`, e o teste do registro usa o `RegistroCapturado` (o `tracing` sem a redação, para o `Sigilo` não esconder um vazamento).

- [ ] **FC-109 · Tratamento de erro padrão (`ErroApi`)** — P0 · F0 · `conversa-rede`, `conversa-dados` · depende de: FC-107
  - **Fazer:** erro do servidor é `{error}` (§3); 401 → evento global "sessão expirada" (rotas públicas não disparam) e **fechar o socket antes de tudo** (doc 08 §2.2 item 3); HTML do nginx (502/504) → "Servidor indisponível"; 503 do login (limite do nginx, HTML) e 429 → "aguarde" (S14); 403 de permissão de uso → a mensagem do servidor (GER-09); 400/404/500 → mensagem amigável + registro.
  - **Aceite:** um teste de mapeamento por caso; com o token invalidado no servidor, o app fecha o socket e vai ao login (FC-202).
  - **Ref.:** K `core/network` `ErroApi.kt`; doc 01 §3; doc 08 §2.2.
  - **Como ficou (2026-11-09, registro `2026-11-09-21`):**
    - `conversa_rede::ErroApi` (`SessaoExpirada`, `Servidor`, `ServidorIndisponivel`, `MuitasTentativas`, `SemConexao`, `Certificado`, `ServidorNaoConfigurado`, `RespostaInvalida`, `Interno`), classificado do `FalhaHttp` pela `Rota` da requisição: o 401 só é sessão expirada nas rotas autenticadas, e o 503 em HTML só é o limite no login;
    - o `AvisoDeSessao` é o evento global: o `ClienteHttp` avisa no 401 de uma requisição que levou o token (um aviso por token; o 401 de um token já trocado não derruba a sessão nova), e as ações `antes_de_tudo` rodam antes de o erro voltar (o socket fecha ali na 1.14);
    - o texto do servidor só vai para a tela quando é para a pessoa (`texto_do_servidor`); o 5xx e os textos que o servidor gera sozinho (validação de esquema, JSON malformado, rota inexistente) ficam com a mensagem própria e vão ao registro sem os valores entre aspas;
    - os textos da tela são os do Kotlin, no `app` (`mensagens::erro_api`); o certificado recusado usa o aviso da 1.7;
    - falta o teste de ponta a ponta (o token invalidado leva ao login), que depende da tela de login (FC-202) e fica para o fecho da Etapa 2.
    - **2026-11-10 (registro `2026-11-10-13`):** feito com o servidor falso. O 401 fecha o socket antes de o erro voltar, e a janela vai ao login com "Sua sessão expirou. Entre novamente." (`conversa-dados/tests/fim_da_sessao.rs`, `app/rust/tests/fim_da_sessao.rs`). Falta (👤) o mesmo com o token invalidado no servidor de desenvolvimento.

- [ ] **FC-108 · Modelos do contrato (DTOs, mapeadores, *fixtures*)** — P0 · F0 · `conversa-rede`, `conversa-modelo`, `testes/fixtures/`, `ferramentas/` · depende de: FC-101
  - **Fazer:** `serde` com um DTO por rota (doc 01), nomes do JSON do servidor; conversores tolerantes (id número ou texto; campo ausente; `null`; `urls` do ICE em texto ou lista); datas ISO-8601 UTC com `Z` (`time`), com a exceção do JSON do conteúdo tipo 6 (§9.8); campos que somem quando vazios com padrão; mapeadores DTO → `conversa-modelo`. *Fixtures*: as 31 da `nova-base` em `testes/fixtures/` mais o que mudou desde `779c8ed` (presença com estado, `chamada`/`emoji` da conversa, tipo 9, permissões de uso, enquete com prazo, confirmação com lista…; doc 02 §5), capturadas do servidor de desenvolvimento com as contas de teste e **higienizadas**; ferramenta de captura em `ferramentas/`.
  - **Aceite:** um teste de desserialização por DTO com *fixture* real (critério 1 do doc 07 §8); `grep` nas *fixtures* sem token, assinatura de URL nem credencial.
  - **Ref.:** doc 07 D9; K `core/network` `*Dtos.kt`, `Mapeadores.kt`, `ConversaJson.kt`, `DesserializacaoTest.kt`; S12.
  - **Como ficou (2026-11-09, registro `2026-11-09-22`):**
    - os tipos do domínio no `conversa-modelo` (conversa, mensagem, chamada, atividade, enquete, resumo, pasta, localização), com `Segredo` e `UrlAssinada`, cujo `Debug` não mostra a senha nem a assinatura;
    - os DTOs do Kotlin em `conversa_rede::dto`, num espaço só, mais o que o Kotlin não tem (`conhecimento` dos recursos, os `ia_*` dos parâmetros, o `criado_em` da conta); as rotas de administração (bots, conhecimento, ferramentas, `/usuario/novo`, `/sip/usuario`) entram com as telas delas (TODO 8.18, 8.19);
    - os conversores tolerantes em `conversa_rede::json`: o `null` e o campo ausente viram o padrão, o id vem em número ou texto, o `urls` do ICE em texto ou lista, e as datas aceitam o `Z`, outro fuso, nenhum fuso e o espaço; nos pedidos, o `null` de propósito é o `Campo::Nulo`;
    - os mapeadores (`para_modelo`), o tipo 6 (`ler_chamada_da_mensagem`) e o tipo 9 (`ler_localizacao`, `localizacao_para_json`), este com o nome em até 300 unidades UTF-16, como o servidor confere;
    - 18 *fixtures* novas, escritas dos exemplos do doc 01; as 31 antigas são do servidor de outubro e conferem a tolerância;
    - `tests/desserializacao.rs` com a tabela *fixture* → DTO (*fixture* sem DTO reprova) e, no `conversa-testes`, o `segredos_em`, que reprova *fixture* com segredo de verdade, e o `higienizar`;
    - a ferramenta `ferramentas/capturar-fixtures` grava as respostas do servidor de desenvolvimento já higienizadas; a captura com as contas de teste ainda não foi feita (pede login no dev).

- [ ] **FC-110 · Banco local (SQLite)** — P0 · F0 · `conversa-banco` · depende de: FC-101
  - **Fazer:** `rusqlite` (`bundled`) em `%LOCALAPPDATA%\Conversa\conversa.db`: conversas, mensagens, conteúdos, reações, usuários e contatos, atividades, histórico de chamadas, fila de envio, rascunhos, resumos, cursor de sincronização (`ate`); migrações versionadas no código; nada de rede.
  - **Aceite:** inserir e ler cada entidade; migração testada a partir de um banco criado na versão anterior (quando houver a segunda); o mesmo esquema do Room do Kotlin, com as diferenças anotadas.
  - **Ref.:** doc 07 D12; K `core/database` `ConversaBanco.kt`, `Entidades.kt`, `Daos.kt`, `MigracoesTest.kt`; FMX #68.
  - **Como ficou (2026-11-09, registro `2026-11-09-23`):**
    - `conversa-banco` com o `rusqlite` 0.41 (`bundled`): `Banco::abrir_padrao` em `%LOCALAPPDATA%\Conversa\conversa.db`, com WAL, chaves estrangeiras e `synchronous = FULL` (a mensagem otimista e a fila não se perdem);
    - o esquema é o do Room na versão 13, com os mesmos nomes; o teste `o_esquema_e_o_do_room_na_versao_13` compara tabela a tabela com o `13.json`. As diferenças estão no `esquema.rs`: a versão começa em 1 e não há a `room_master_table`;
    - as consultas dos 9 DAOs do Kotlin em `impl Banco`, síncronas (do `tokio`, pelo `spawn_blocking`), e o `ao_mudar` no lugar do `Flow`: depois de cada escrita, as tabelas que mudaram;
    - as migrações no `PRAGMA user_version`, uma transação por versão. O mecanismo foi testado com uma versão 2 de mentira; o teste com a segunda versão de verdade fica para quando ela existir;
    - `apagar_tudo` (o "Sair da conta") esvazia as tabelas e faz o `VACUUM`, e o texto apagado não fica no arquivo (teste).

- [ ] **FC-111 · Sessão segura (DPAPI) e preferências** — P0 · F0 · `conversa-sessao` · depende de: FC-101
  - **Fazer:** `SessaoStore` com **só o token**, cifrado por DPAPI (`CryptProtectData`, escopo do usuário; crate `windows`); **nunca a senha**, nem com cifra reversível; `dispositivo_id` salvo por conta e mantido no "Sair da conta"; `exp` do JWT lido para o aviso do FC-202; `PreferenciasStore` em `%APPDATA%\Conversa\preferencias.json` gravado de forma atômica (temporário + renomear).
  - **Aceite:** fechar e abrir mantém a sessão; o arquivo não contém o token em texto (`grep` do token); `CryptUnprotectData` em outra conta do Windows falha (teste manual registrado); gravação interrompida não corrompe as preferências (teste).
  - **Ref.:** doc 07 D13; K `core/datastore` `SessaoStore.kt`, `Cifrador.kt`, `PreferenciasStore.kt`, `SessaoStoreTest.kt`; WIN-23; FMX #6, #92; S13.
  - **Como ficou (2026-11-09, registro `2026-11-09-24`):**
    - `SessaoStore` em `%LOCALAPPDATA%\Conversa\sessao.dat`: o JSON da sessão (token e dados do usuário) cifrado pela `Dpapi` (escopo do usuário, sem janela, com a entropia `conversa.sessao`). A pasta local não acompanha o perfil móvel;
    - a `Sessao` (`conversa_modelo::sessao`) não tem campo de senha, e um teste reprova uma função ou campo `senha` no crate;
    - `PreferenciasStore` em `%APPDATA%\Conversa\preferencias.json`, com o `dispositivo_id` de cada conta (pelo login) e as chaves que esta versão não conhece mantidas; as duas gravações são atômicas (temporário, `sync_all`, renomear);
    - `expiracao(&sessao)` lê o `exp` do JWT para o aviso do FC-202;
    - falta o teste manual em outra conta do Windows: o exemplo `conferir-sessao` do crate grava numa conta e tenta ler na outra.

- [ ] **FC-112 · `RealtimeClient` (WebSocket)** — P0 · F0 · `conversa-rede` · depende de: FC-106, FC-108; S46
  - **Fazer:** `tokio-tungstenite` com o mesmo `rustls`; `wss://host/ws/`; ao abrir, `{"tipo":1,"token":…}` com `tipo` **número** (§6.5); sem confirmação de login (tipo 0 → sessão expirada; tipo 9 → registrar); **geração** por conexão (mensagens e quedas de gerações antigas ignoradas); *ping* do protocolo a cada 20 s (conexão morta = erro na leitura ou *pong* que não volta); *pong* aos *pings* do servidor, inclusive os vazios; *backoff* `min(30 s, 1 s × 2^n)` + *jitter*; reconectar na hora ao desbloquear, retomar ou a rede voltar (FC-116); `EventoSocket` com um caso por tipo (0, 2, 3, 4, 5, 7, 8, 9, 40, 51–57, 60–67) mais `Desconhecido{tipo, json}`, e ação desconhecida do 57 ignorada (doc 02 §4.5); envio só dos tipos 1, 57 e 63; `watch` do estado + `broadcast` dos eventos; **um socket por instância** (D14); no registro, o resumo do evento, nunca o conteúdo.
  - **Aceite:** testes do parser com um *payload* real por tipo; testes da máquina de estados com relógio controlado (geração antiga, *backoff*); no servidor de desenvolvimento: `docker restart api` → reconecta sozinho; 5 min ocioso → continua recebendo; nunca dois sockets abertos.
  - **Ref.:** doc 07 D11, §3.2; doc 01 §6; K `core/network` `RealtimeClient.kt`, `EventoSocket.kt`, `RealtimeClientTest.kt`, `EventoSocketParserTest.kt`; W `stores/chat.ts`; FMX #2, #3, #5, #29.
  - **Como ficou (2026-11-10, registro `2026-11-10-01`):**
    - `conversa_rede::RealtimeClient`, com a máquina do Kotlin (geração, *backoff* com *jitter*, *ping* de 20 s e o *pong* que não volta derrubando a conexão em 20–40 s). O `Nucleo` monta o seu e o liga ao `ServidorRepositorio`: trocar o servidor fecha o socket do anterior e abre no novo na hora;
    - o abridor é uma costura (`AbrirSocket`): no app, só o `Tls` da 1.7, que só abre `wss` (sem *fallback* para `ws`) e valida o certificado; nos testes, o `SocketFalso` do `conversa-testes`, um servidor WebSocket de verdade num fluxo na memória. Assim os testes rodam com o relógio parado do tokio, sem desligar a validação;
    - **nunca dois sockets**: a conexão nova espera a anterior fechar, ou cancela a que ainda abria;
    - o tipo 0 e o 401 do REST passam pelo `AvisoDeSessao` da 1.9: o socket fecha antes de tudo e não reconecta com o token vencido;
    - `EventoSocket::ler` nunca falha (o desconhecido vira `Desconhecido`), e o `Debug` do evento é o resumo do Kotlin: o registro não leva o conteúdo nem o token (teste);
    - o aceite do servidor de desenvolvimento passou (`tempo_real_desenvolvimento`, `--ignored`): o `docker restart api` reconecta sozinho, 5 min parado continua recebendo, nunca dois sockets;
    - quem liga o token da sessão ao socket (a `ConexaoTempoReal` do Kotlin) é da Etapa 2; reconectar ao desbloquear, retomar e a rede voltar é o FC-116 (`reconectar_agora` já existe).

- [ ] **FC-113 · Ressincronização (`SyncManager`)** — P0 · F0 · `conversa-dados` · depende de: FC-110, FC-112; S3, S17, S47
  - **Fazer:** ao conectar, ao desbloquear/retomar e no *polling*, em paralelo e de forma idempotente (doc 01 §6.7): `GET /mensagens/novas?desde=<cursor>` → buscar o que falta com referência = última mensagem **salva** → SQLite → avançar o cursor (`ate`, nunca para o futuro); `GET /conversas` (adotar `mensagens_sem_visualizar`); `GET /contatos/presenca` e `GET /usuario/contatos`; `GET /atividades/novas`; `GET /chamadas/pendentes` → `GerenciadorChamadas::avaliar_pendentes`. O WS 2 (sem `conversa_id`, possivelmente repetido) é só **gatilho**, com *debounce* e uma busca por vez por conversa.
  - **Aceite:** derrubar a rede por 2 min, mandar mensagens pelo web e religar → tudo aparece, sem duplicar; três WS 2 seguidos → uma busca (teste com *fakes*).
  - **Ref.:** doc 07 §3.3; K `core/data` `SyncManager.kt`, `SyncManagerTest.kt`; FMX #19, #20, #44.
  - **Como ficou (2026-11-10, registro `2026-11-10-04`):**
    - `conversa_dados::SyncManager`: ressincroniza a cada `Conectado` (também se já estava conectado ao iniciar), uma por vez, com as seis partes em paralelo; uma parte que falha não derruba as outras;
    - mensagens: o que falta depois da última salva, de 100 em 100 (até 10 páginas; sem nada salvo, as 80 últimas); o cursor é o maior `ate`, como veio, e **só avança com todas as conversas da lista gravadas** (o Kotlin avança mesmo com uma busca falhando) e nunca volta;
    - o WS 2 é gatilho com *debounce* de 300 ms; a busca do WS 2 e a do WS 3 passam pela trava da ressincronização (uma busca por vez);
    - WS 3 (o que falta, o status só nas minhas, o oculto em todas, as respostas de postagem lembradas), 7/8/65 (relê a mensagem se está no banco), 64 (avisa a resposta de outra pessoa), 40, 61 e 66; o `Lagged` ressincroniza;
    - o acesso ao banco no `spawn_blocking`; os mapeadores DTO → linha; o mínimo da presença, dos contatos e das atividades;
    - o aceite passou: "três WS 2 seguidos → uma busca" com os *fakes*, e no servidor de desenvolvimento (`sincronizacao_desenvolvimento`, `--ignored`) as mensagens mandadas com o socket fora apareceram ao religar, sem duplicar;
    - falta: `avaliar_pendentes` (FC-700, Etapa 6), o 62 e o 67 (Etapa 7), ressincronizar ao desbloquear/retomar (FC-116), o *polling* com o socket fora e o `SyncManager` no `Nucleo` com o banco da sessão (Etapa 2).

- [ ] **FC-114 · Nenhuma E/S na thread da interface** — P0 · F0 · `app/`, todos os crates · depende de: FC-103
  - **Fazer:** rede e disco só no runtime do `tokio`; handler de clique chama o núcleo (`rt.spawn`) e volta; resultado pelo canal; sem `unwrap()`/`expect()` em produção fora de invariantes comentadas (CLAUDE.md).
  - **Aceite:** com um servidor falso que demora 30 s, a janela continua respondendo (arrastar, rolar, clicar) e mostra "carregando" (critério 3 do doc 07 §8; teste sem janela com o *fake* lento + verificação manual).
  - **Ref.:** doc 07 D7, §3.8; WIN-29; FMX #24.
  - **Como ficou (2026-11-10, registro `2026-11-10-05`):**
    - a conferência do app: os handlers só chamam o ViewModel, e a rede e o disco das telas rodam no `rt.spawn`/`spawn_blocking`; o único disco da thread principal é o do começo, antes de a janela existir (a pasta do registro, as preferências, os forms do desenvolvimento);
    - o `verificar.ps1` tem o passo "Produção sem unwrap, expect nem panic" (o *clippy* só nas bibliotecas e nos executáveis); a invariante comentada leva `#[allow(clippy::expect_used, reason = "invariante: …")]` (os dois padrões do `Sigilo`);
    - o `ServidorLento` no `conversa-testes` (aceita, lê e não responde por 30 s, nem o *handshake* do TLS);
    - o aceite sem janela passou (`app/rust/tests/servidor_lento.rs`): o clique volta na hora, a tela mostra "Testando...", o que outra thread posta roda logo com a rede esperando (o maior atraso, 5,6 ms), o aviso aparece no prazo, e fechar no meio fecha na hora; provocado com o `block_on` no clique;
    - falta a conferência à mão (👤): arrastar, mudar o tamanho e clicar na janela com um endereço que não responde.

- [ ] **FC-115 · Base de janela e Windows** — P0 · F0 · `app/`, `conversa-sistema` · depende de: FC-100; IR-16, IR-23
  - **Fazer:** manifesto (PerMonitorV2, `supportedOS` Windows 10/11, `asInvoker`) e AppUserModelID no processo (IR-23; contorno: manifesto pelo `build.rs` do app); **instância única** por sessão do Windows com repasse dos argumentos (IR-16; contorno: *mutex* nomeado + `WM_COPYDATA` pelo `hwnd`), a segunda instância traz a janela e sai; posição e tamanho lembrados conferindo se o monitor ainda existe (`remember_placement`); ícone na bandeja com "Abrir Conversa" e "Sair do Conversa" (o resto no FC-227); barra de título: a do sistema ou a `TitleBar` do Iron (decisão de design; o FMX tinha a própria, WIN-25).
  - **Aceite:** abrir duas vezes traz a janela existente e não abre outro socket; arrastar entre monitores com 100% e 150% mantém o tamanho certo; um toast de teste mostra o nome "Conversa" (AUMID).
  - **Ref.:** doc 07 §3.9; doc 09 IR-16, IR-23; WIN-09, WIN-10, WIN-25, WIN-28; FMX #28, #79.
  - **Como ficou (2026-11-10, registro `2026-11-10-06`):**
    - o manifesto pelo `build.rs` do app (PerMonitorV2, Windows 10/11, `asInvoker`), lido de dentro do `.exe` no teste; o AUMID `Conversa.Desktop` no começo do `main`;
    - a instância única no `conversa-sistema` (*mutex* `Local\Conversa.Desktop` + `WM_COPYDATA` com a marca, até 64 KiB): a segunda repassa e sai antes de montar o núcleo, e com a primeira presa desiste em 5 s; o teste abre o `conversa.exe` de verdade como segunda instância;
    - a janela vem para a frente pelo pedido e pela bandeja (`WindowCommand::Show`); `remember_placement` no `frmPrincipal`; a barra de título é a do sistema;
    - falta à mão (👤): dois monitores com 100% e 150%, o toast com o nome "Conversa" (`examples/toast_de_teste.rs`) e abrir o app duas vezes de verdade.

- [ ] **FC-116 · Eventos do sistema (`conversa-sistema`)** — P0 · F0 · `conversa-sistema` · depende de: FC-101; IR-18
  - **Fazer:** *trait* com suspender, retomar, bloquear e desbloquear a sessão, segundos sem entrada, rede caiu/voltou e "não perturbe"/apresentação, entregues ao núcleo por canal; implementação do Windows pelo `SystemEvents` da IR-18 quando existir, ou pelo contorno (`on_message` do `hwnd`: `WM_POWERBROADCAST`, `WTSRegisterSessionNotification`, `GetLastInputInfo`, `NotifyAddrChange`, `SHQueryUserNotificationState`), atrás de `cfg(windows)`; nada de *polling* de 100 ms (FMX #75).
  - **Aceite:** testes com *fake*; à mão: Win+L, suspender e voltar, desligar a rede e ficar parado — cada evento aparece no registro com a hora.
  - **Ref.:** doc 07 §3.9, D4; doc 09 IR-18; WIN-14, WIN-24.
  - **Como ficou (2026-11-10, registro `2026-11-10-07`):**
    - os tipos (`EventoDoSistema`, `Atencao`) no `conversa-modelo`, porque o `conversa-dados` não enxerga o `conversa-sistema`; a *trait* `EventosDoSistema` no `conversa-sistema` (o `broadcast` só com as mudanças, e as perguntas `segundos_sem_entrada`, `atencao` e `tem_rede`);
    - no Windows, uma thread e uma janela de cima invisível próprias, em vez do `on_message` do form: `WM_POWERBROADCAST` (+ `RegisterSuspendResumeNotification`), `WM_WTSSESSION_CHANGE` (só desta sessão), `NotifyRouteChange2`/`NotifyIpInterfaceChange` com a conferência 1 s depois da rajada (rota padrão numa interface ligada), `GetLastInputInfo` e `SHQueryUserNotificationState`; nenhum *polling*;
    - o núcleo reage (`conversa_dados::reagir_ao_sistema`, `Nucleo::ouvir_o_sistema`): retomar e a rede voltar reabrem o socket na hora; o desbloqueio ressincroniza com o socket aberto e reabre fora do ar; o resto só no registro (a regra D14 é o FC-609); cada evento no registro em `INFO`;
    - o `SistemaFalso` no `conversa-testes`; 25 testes novos, do Windows de verdade ao socket do núcleo (provocados);
    - falta à mão (👤): Win+L, suspender, a rede e ficar parado; o `SyncManager` entra no `Nucleo` (e na reação) na Etapa 2.

## Bloco D — Sessão, conversas, contatos, presença (F1)

> A regra D14 (desktop × celular) é da F1 (doc 07 §7) e fica aqui com o número do Android e do FMX: **FC-609**. As permissões de uso (**FC-814**) também começam aqui, para cada ação já nascer conferida.

- [ ] **FC-228 · Janela principal e navegação** — P0 · F1 · `app/` · depende de: FC-104, FC-115
  - **Fazer:** barra lateral (`NavigationRail`) com Conversas, Chamadas, Atividades (contador), Pesquisa e Configurações (e Ramal, com SIP); lista e conversa lado a lado; janela estreita reduz colunas e painéis, sem virar o layout de celular do web.
  - **Aceite:** teste sem janela navegando por todas as seções; captura em 1280×800 e na largura mínima.
  - **Como ficou (2026-11-10, registro `2026-11-10-09`):** tudo no form (`forms/principal.json`): a barra com um `Button` por seção no estilo `secao` do tema do projeto (`themes/conversa-claro.json`), o `Badge` do contador e o `Avatar`, e as seções como páginas de um `TabControl` sem abas; não o `NavigationRail` do Iron (sem contador por item nem o avatar em cima: IR-32). A ordem e os textos são os do web: o avatar (Configurações), Chat, Atividades (com o contador), Chamadas e Anexos. Não há o item Pesquisa: nem o web nem o Kotlin têm (a pesquisa em todos os chats fica na lista de conversas, PES-02, 8.5). A janela estreita (abaixo de 900 px) é a vista `estreita` do form: a lista passa de 290 para 240 px; a janela não fica menor que 720×480. As seções sem tela ainda mostram o "Em desenvolvimento" do web, até a etapa de cada uma.
  - **Ref.:** doc 07 §4; Desktop (doc 03 §7.13); W `components/NavBar.vue`; K `app` `PrincipalTela.kt`.

- [ ] **FC-200 · Login** (AUT-01) — P0 · F1 · `conversa-dados`, `app/` · depende de: FC-105, FC-109, FC-111; S14
  - **Fazer:** `POST /login {login, senha, dispositivo_id}` → guardar o token e `dispositivo.id`; textos do web ("Usuário", "Senha", "Entrar"/"Entrando..."); assíncrono, erro em linha; `trim()`; 503/429 → "aguarde" (em desenvolvimento todos os clientes chegam com o IP do gateway: S14); a senha só passa pela memória e não vai para o registro.
  - **Aceite:** login, "Sair do Conversa", reabrir → entra direto, sem pedir senha; o registro não tem a senha (teste).
  - **Ref.:** K `core/data` `AutenticacaoRepositorio.kt`; K `feature/auth` `LoginViewModel.kt` (+ teste); W `components/LoginForm.vue`, `stores/auth.ts`; FMX #4, #46.
  - **Como ficou (2026-11-10, registro `2026-11-10-11`):**
    - no núcleo (`conversa-dados`), a `SessaoRepositorio` (a sessão de agora, guardada no cofre com a DPAPI e lida de volta ao abrir; o token dela vai nas requisições e no `Sigilo` do registro) e a `AutenticacaoRepositorio` (`entrar`, `ultimo_login`). O `dispositivo_id` vai pela conta digitada, e o login digitado fica nas preferências, para o campo;
    - a tela é o `frmLogin` (`forms/login/login.json`), embutido na janela principal no lugar da barra e das seções enquanto não há sessão. É o cartão do web (logo, "Conversa", "Usuário", "Senha", o erro em linha no `danger_soft`, "Entrar"/"Entrando..."), mais o servidor atual e o "Trocar" do Kotlin;
    - a senha só sai do campo no "Entrar", direto para o ViewModel e o núcleo, e o form cai ao entrar;
    - os textos: "Informe o usuário e a senha." (Kotlin) em branco; o do servidor ("Senha incorreta!"); "Erro ao efetuar login" (web) na recusa sem texto para a pessoa; o 503 do nginx e o 429 pedem para aguardar; o certificado recusado traz o guia do mkcert;
    - o "Criar conta" é a FC-203 (2.5). O socket e o `PATCH /dispositivo` ficam para o ciclo da sessão (FC-201, 2.3), e o "Sair da conta" para a 2.4.

- [ ] **FC-201 · Dispositivo** (AUT-04) — P0 · F1 · `conversa-dados`, `conversa-sistema` · depende de: FC-200
  - **Fazer:** a cada início de sessão, `PATCH /dispositivo {id, nome, modelo, versao_so, plataforma}` **sem `token_fcm`**: nome do computador (≤ 50), `modelo: "Desktop"`, versão do Windows (ex.: `10.0.22621`, ≤ 15), `plataforma: "Windows"` (≤ 15); acima do limite dá 500.
  - **Aceite:** linha do dispositivo conferida no banco de desenvolvimento; teste dos cortes de tamanho.
  - **Ref.:** doc 01 §7.3; K `core/data` `sessao/CicloSessao.kt`; FMX #86.
  - **Como ficou (2026-11-10, registro `2026-11-10-12`):**
    - o `conversa-sistema` descreve o computador (`computador::descricao`): o nome na rede (`GetComputerNameExW`), `Desktop`, a versão pelo `RtlGetVersion` (só os números) e `Windows`. A `DescricaoDoAparelho` e os limites ficam no `conversa-modelo`, porque o `conversa-dados` não pode depender do `conversa-sistema`; o `main` entrega a descrição ao núcleo (`ConfigDoNucleo.aparelho`);
    - o ciclo da sessão (`conversa-dados/src/ciclo.rs`, ≈ K `IniciadorSessao`) chama o `AutenticacaoRepositorio::registrar_dispositivo` a cada sessão nova (outra conta ou outro dispositivo), no login e ao abrir com a sessão guardada;
    - o `PATCH` vai cortado nos limites (contando caracteres), sem o campo vazio e sem o `token_fcm`; sem o `dispositivo_id`, nada vai; a falha só vai ao registro;
    - testes: `conversa-dados/tests/dispositivo.rs` (5), mais os do corte (`conversa-modelo`) e o deste computador (`conversa-sistema`);
    - o socket não entrou no ciclo: ele vem com a `ConexaoTempoReal` na 2.7, e a regra D14 na 2.17;
    - falta (👤) conferir a linha no banco de desenvolvimento, com uma conta de teste.

- [ ] **FC-202 · Sessão resiliente e saída** (AUT-03, AUT-05) — P0 · F1 · `conversa-dados`, `app/` · depende de: FC-109, FC-111, FC-112; S13
  - **Fazer:** 401 em qualquer lugar → fechar o socket, depois login com "Sua sessão expirou. Entre novamente."; outros erros mantêm a sessão e tentam de novo; aviso pela bandeja ~15 min antes do `exp` ("Sua sessão vence às hh:mm") e, ao vencer, fechar o socket e pedir login; nunca relogar em laço (S14). "**Sair da conta**" (≠ "Sair do Conversa"): encerrar a chamada, fechar o socket, apagar toasts, contador, cache de anexos, banco, rascunhos e resumos da conta (W2), manter o `dispositivo_id`.
  - **Aceite:** depois de sair, nenhuma notificação chega e o banco da conta não existe mais; com o token invalidado no servidor, o app avisa e volta ao login, e o socket já está fechado (o celular volta a receber push).
  - **Ref.:** doc 07 D13; doc 08 §2.2 item 6; K `core/data` `SessaoRepositorio.kt`, `sessao/CicloSessao.kt`; FMX #4.
  - **Como ficou (2026-11-10, registro `2026-11-10-13`):**
    - **Um caminho só no núcleo** para os três fins (`conversa-dados/src/fim.rs`): o 401 (pelo `AvisoDeSessao`), o vencimento do token e o "Sair da conta". Nesta ordem:
      1. o socket fecha;
      2. a sessão acaba (`SessaoRepositorio::encerrar`, com o `MotivoDoFim`): o token sai das requisições e o cofre é apagado;
      3. o banco local é apagado, com as conversas, as mensagens, os rascunhos e os resumos (W2).

      O `dispositivo_id` fica. Como no Kotlin, o fim pelo 401 e pelo vencimento também apaga os dados.
    - **Os outros erros mantêm a sessão:** 500, 502 em HTML e sem rede. As repetições são as do cliente HTTP. A carga do início da sessão com repetição entra com a lista (2.6).
    - **O vencimento:** a hora é conferida a cada 30 s pelo relógio do sistema, que acerta depois de o computador suspender.
      - A 15 min do `exp`, o `Nucleo::vencimento()` traz a hora, e a janela mostra "Sua sessão vence às hh:mm" no `ntfSessao` (`Notification` do form).
      - No `exp`, a sessão acaba. A sessão guardada que já venceu acaba ao abrir.
    - **A tela:**
      - o fim volta ao login, e o expirado traz "Sua sessão expirou. Entre novamente.";
      - nunca entra sozinho de novo: a senha não fica guardada;
      - o "Sair da conta" fica no pé das Configurações, no estilo `perigo` do tema, como o "Sair" do web, e nada vai ao servidor.
    - **Trocar de servidor** sai da conta (FC-105).
    - **Testes:** 6 no núcleo, 3 na janela sem janela e 1 da hora local, todos provocados.
    - **Falta:**
      - na etapa de cada um, a chamada (6), os toasts e o contador (5) e o cache de anexos (4);
      - 👤 o token invalidado no servidor de desenvolvimento e o push do celular;
      - 👤 ver a notificação de verdade no Windows.

- [ ] **FC-203 · Cadastro** (AUT-02) — P1 · F1 · `app/`, `conversa-dados` · depende de: FC-200; S7
  - **Fazer:** "Crie sua conta" com os limites (nome 100, login 50, e-mail 100); `PUT /usuario {nome, login, email, senha}`; e-mail duplicado (500 com a mensagem do Postgres hoje) → "E-mail já cadastrado".
  - **Aceite:** cadastro novo entra; duplicado mostra o texto (teste com o *fake* e no servidor de desenvolvimento).
  - **Ref.:** K `feature/auth` `CadastroViewModel.kt` (+ teste); W `components/RegisterForm.vue`.
  - **Como ficou (2026-11-10, registro `2026-11-10-14`):**
    - **As regras** no `conversa-modelo` (`cadastro.rs`): os limites e as conferências do Kotlin, nesta ordem: "Preencha todos os campos.", "Informe um e-mail válido.", "A senha deve ter pelo menos 4 caracteres.".
    - **O núcleo** (`AutenticacaoRepositorio::cadastrar`): os campos vão cortados nos limites, e a senha como foi digitada. O registro só leva o login. O 500 com "email" no texto (S7) vira o `ErroCadastro::EmailJaCadastrado`; o resto volta com o texto do servidor.
    - **A tela** `frmCadastro` (`forms/cadastro/cadastro.json`), o mesmo cartão do login, toda no form: os quatro campos com o `max_length`, a ajuda "Pelo menos 4 caracteres." na senha, o erro no painel `danger_soft`, o "Cadastrar" e o "Já tem conta? Entrar". O Enter passa de campo e, na senha, cadastra.
    - **A conta criada não entra sozinha:** volta ao login com o usuário no campo e "Conta criada com sucesso!" no painel `success_soft` (cor nova da paleta), como no Kotlin.
    - **Testes:** 2 de regras, 4 do núcleo, 1 do registro, 5 de unidade no app e 4 de tela sem janela, todos provocados.
    - **Falta (👤):** o cadastro novo e o repetido no servidor de desenvolvimento.

- [ ] **FC-204 · Lista de conversas** (CON-01) — P0 · F1 · `conversa-modelo`, `conversa-dados`, `app/` · depende de: FC-110, FC-113, FC-228; S16, S17
  - **Fazer:** do banco local, numa `VirtualList` com um form de item; `GET /conversas`; ordem: fixadas por `fixada_ordem`, depois `mensagem_id` desc; título `descricao || nome || "Conversa #id"`; prévia como o web (`@Nome`, `Código (linguagem)`, "Sem mensagens", resumo por tipo, nunca caminho de arquivo); contador oculto nas arquivadas; hora: hoje `HH:mm`, "Ontem", `dd/MM/aa`, comparando a **data** (FMX #82); bolinha de presença; alfinete; pontinhos de digitando.
  - **Aceite:** comparação lado a lado com o web nos casos do doc 03 CON-01; teste das regras de ordem e prévia portado do Kotlin.
  - **Ref.:** K `core/model` `ListaConversas.kt` (+ `ListaConversasTest.kt`); K `feature/conversas` `ConversasViewModel.kt`; W `components/ChatSidebar.vue`.
  - **Como ficou (2026-11-10, registro `2026-11-10-15`):**
    - **As regras** no `conversa-modelo` (`lista.rs`, `texto.rs`): a prévia (nunca o caminho do arquivo), a hora pela data, a ordem e as seções, com os casos do `ListaConversasTest.kt`.
    - **O núcleo** (`ConversasRepositorio`): a lista segue o banco (cada escrita na tabela `conversa` a relê). A cópia local aparece antes da rede, e o `GET /conversas` a troca. O erro volta para a tela, e o fim da sessão limpa a lista.
    - **A tela** `frmConversas` (`forms/conversas/conversas.json`), a linha toda no form:
      - o avatar (o `AvatarConversa` do app), o título, a hora, o alfinete, o ícone de grupo com "Conversa em grupo" (FC-219), a prévia e o contador;
      - os pontinhos de digitando e de gravando, o gravando por cima (FC-224);
      - "Chamadas (N)" (FC-218) e "Arquivadas (N)", recolhíveis.
    - **O estado:** o painel com o carregando, o vazio "Nenhuma conversa ainda" e o erro. O título do erro é curto, "Erro ao carregar", com a mensagem embaixo (IR-34).
    - **Testes:** 13 de regras, 6 do núcleo, 3 de unidade e 4 de tela sem janela; 8 provocações pegas.
    - **Falta:**
      - o tempo real (FC-205) e a presença (2.15);
      - a foto do avatar (Etapa 4) e o clique que abre a conversa (FC-300);
      - a captura do erro depois da correção;
      - a comparação lado a lado com o web (👤).

- [ ] **FC-205 · Lista em tempo real** (CON-13) — P0 · F1 · `conversa-dados` · depende de: FC-204; S43
  - **Fazer:** WS 2, 3, 40 e 61, envio e leitura atualizam sem *spinner*; conversa que o usuário deixou sai da lista; contorno da S43: recarregar `GET /conversas` ao focar a janela e a cada ~2 min com ela visível.
  - **Aceite:** mensagem e leitura feitas no web aparecem na lista em ≤ 2 s com o socket aberto; fixar no web aparece no desktop ao focar a janela.
  - **Ref.:** doc 08 S43; K `core/data` `ConversasRepositorio.kt`.
  - **Como ficou (2026-11-10, registro `2026-11-10-16`):**
    - **O socket** é do ciclo da sessão (`conversa-dados/src/ciclo.rs`): liga com o token de cada sessão, reabre com outro token e desliga no fim.
    - **A sincronização** (`SyncManager`) entrou no núcleo, com o banco: a ressincronização a cada conexão e os WS 2, 3 e 40 trazem a lista de novo, pelo banco, sem *spinner*; quem não veio sai. O 61 só mexe nas atividades, como no web e no Kotlin.
    - **O contorno da S43** (`conversa-dados/src/recarga.rs`): o foco da janela (`on_activate` do `frmPrincipal`), se a última recarga tem mais de 10 s, e a cada 2 min com a janela à mostra. Minimizada, a recarga continua (IR-35).
    - **Testes:** 4 do núcleo e 1 de tela sem janela; 6 provocações pegas.
    - **Falta:** a conferência com o web (⚠️ outra conta, 👤); o envio e a leitura (Etapa 3); a faixa sem tempo real e a D14 (2.17).

- [ ] **FC-206 · Filtro e "Nova conversa"** (CON-02) — P1 · F1 · `app/` · depende de: FC-204, FC-210
  - **Fazer:** "Pesquisar..." filtrando a lista; arquivadas com etiqueta; seção "Nova conversa" com os contatos sem direta.
  - **Aceite:** teste sem janela do filtro (com acentos) e da seção.
  - **Ref.:** K `feature/conversas` `NovaConversa.kt`; W `components/ChatSidebar.vue`.
  - **Como ficou (2026-11-11, registro `2026-11-11-02`):**
    - **A busca** (`conversa_modelo::lista`): `normalizar_busca` (a NFD sem as marcas Mn, em minúsculas), `conversa_combina`, `contato_combina` e `buscar`, que junta as seções e separa os contatos sem direta. O termo em branco volta às seções.
    - **A tela:** o `edtBusca` no topo do `frmConversas`; com termo, a etiqueta "Arquivada" e, no fim, a "Nova conversa" (só com algum contato). O clique limpa a busca e abre a direta (2.8); a falha mostra o aviso com "Tentar de novo", que termina a mesma conversa.
    - **Testes:** 4 de regra, 2 do ViewModel e 3 sem janela; provocações no registro.
    - **Falta:** a bolinha dos contatos (2.15) e abrir a conversa criada (3.2).

- [ ] **FC-207 · Fixar, desafixar e reordenar** (CON-03) — P1 · F1 · `conversa-dados`, `app/` · depende de: FC-204
  - **Fazer:** menu + arrastar uma fixada sobre outra com a linha indicadora (metade de cima = antes); sem arraste com termo no filtro; `PATCH /conversa/fixadas {conversas:[ids na ordem]}` com a lista inteira, otimista, com *rollback* por `GET /conversas`; sem mudança, sem chamada.
  - **Aceite:** reordenar no desktop aparece no web; erro do servidor (*fake*) volta a ordem.
  - **Ref.:** Desktop (doc 03 §7.2); K `core/data` `ConversasRepositorio.kt`.
  - **Como ficou (2026-11-11, registro `2026-11-11-03`):**
    - **O núcleo:** `conversa_modelo::lista` (`fixadas`, `fixadas_ao_fixar`, `fixadas_ao_desafixar`, `fixadas_ao_mover`) e o `ConversasRepositorio` (`fixar`, `desafixar`, `mover_fixada`): a lista inteira no `PATCH`, a ordem nova na hora (no banco ou na memória) e o `GET /conversas` no erro; sem mudança, sem chamada. Os pedidos vão por uma fila, na ordem das mudanças, um depois da resposta do outro (duas mudanças seguidas chegavam trocadas ao servidor), e a recarga do erro espera o fim da fila.
    - **A tela:** o `pmnConversa` com "Fixar"/"Desafixar"; a fixada (sem termo) arrasta, e as duas metades da linha, à mostra só durante o arraste, dizem antes ou depois, com a linha de posição; a arrastada fica com opacidade 0,5. No erro, sem aviso, como o web.
    - **Testes:** 2 de regra, 6 do núcleo, 1 do ViewModel e 3 sem janela; provocações no registro.
    - **Falta:** a conferência com o web (👤); o "Arquivar" no menu (2.11) e o resto do menu (2.12).

- [ ] **FC-208 · Arquivar** (CON-04) — P1 · F1 · `conversa-dados`, `app/` · depende de: FC-204
  - **Fazer:** `PATCH /conversa/arquivada {conversa, arquivada}`; arquivada não notifica, não toca som, não conta e fecha o toast existente; seção "Arquivadas (N)".
  - **Aceite:** mensagem numa arquivada não gera toast nem som (teste com *fake* + manual).
  - **Ref.:** K `core/model` `ListaConversas.kt`; W `stores/chat.ts`.
  - **Como ficou (2026-11-11, registro `2026-11-11-05`):**
    - **O núcleo:** `ConversasRepositorio::arquivar` pela fila da 2.10 (a data de agora e a desfixada na hora, no banco ou na memória; no erro, o `GET /conversas` no fim da fila). A regra fica em `conversa_modelo::aviso`: as conversas que avisam (não a arquivada, nem a aberta com a janela focada), os avisos que fecham e o total sem as arquivadas. O `AvisosDeMensagem` (`Nucleo::avisos()`) passa cada lote da sincronização pela regra e solta `Aviso::Mostrar` (um som por lote) e `Aviso::Fechar` (ao arquivar).
    - **A tela:** "Arquivar" e "Desarquivar" no `pmnConversa`; na arquivada, só "Desarquivar", como o web. No erro, sem aviso.
    - **Testes:** 3 de regra, 8 do núcleo (5 do arquivar e 3 dos avisos, pelo socket e pela sincronização) e 2 sem janela; provocações no registro.
    - **Falta:** o toast e o som que seguem os `Aviso` (Etapa 5); os outros fechamentos (5.5); a conferência à mão depois da Etapa 5 (👤).

- [ ] **FC-209 · Menu da conversa** (CON-05) — P1 · F1 · `app/` · depende de: FC-207, FC-208
  - **Fazer:** clique direito no ponto do clique (recuado para caber), botão "Mais opções" no *hover*, Shift+F10/tecla Menu, Esc fecha; itens "Fixar"/"Desafixar" + "Arquivar"/"Desarquivar" (e "Abrir em nova janela" quando o FC-903 existir); Enter/Espaço no item abre a conversa.
  - **Aceite:** teste sem janela por teclado (Shift+F10, setas, Enter, Esc).
  - **Ref.:** Desktop (doc 03 §7.4); W `components/ChatSidebar.vue`.
  - **Como ficou (2026-11-11, registro `2026-11-11-06`):**
    - **O clique direito** fica como estava: o Iron já abre o menu no ponto do clique e o põe dentro da janela.
    - **O "Mais opções"** (`btnMaisOpcoes`) aparece só na linha sob o mouse, em qualquer largura, e abre o menu logo abaixo dele. O `sob_o_mouse` do form o mantém na linha preenchida de novo.
    - **O teclado:** a linha entra no Tab, com a borda de foco só pelo teclado. O Shift+F10 nela abre o menu abaixo da linha; as setas, o Enter e o Esc são os do menu do Iron.
    - **Testes:** 2 sem janela (`menu_da_conversa.rs`); 7 provocações pegas.
    - **Falta:**
      - a tecla Menu (IR-36);
      - o Enter/Espaço na linha, que abre a conversa (3.2, FC-300);
      - o "Abrir em nova janela" (FC-903);
      - o foco de volta na linha depois do menu (IR-37);
      - a conferência à mão (👤).

- [ ] **FC-210 · Contatos e conversa direta** (CON-06, CON-11) — P0 · F1 · `conversa-dados`, `app/` · depende de: FC-113; S8
  - **Fazer:** `GET /usuario/contatos` (sem o próprio usuário); reaproveitar a direta (`tipo=1 && destinatario_id`); senão `PUT /conversa {descricao:"", tipo:1}` → `PUT /conversa/usuario` para mim **e** para o contato → recarregar; falha parcial com aviso.
  - **Aceite:** abrir a direta duas vezes não cria duas; falha no segundo `PUT` (*fake*) mostra o aviso.
  - **Ref.:** K `core/data` `ContatosRepositorio.kt`, `ConversasRepositorio.kt`; FMX #60, #74.
  - **Como ficou (2026-11-11, registro `2026-11-11-01`):**
    - **Os contatos** (`ContatosRepositorio`) seguem o banco, sem o próprio usuário e por nome; o próprio sai pelo `eu`. A troca de sessão separa o novo.
    - **A direta** (`ConversasRepositorio::obter_ou_criar_direta`): a existente sem pedido; senão `PUT /conversa {descricao:"", tipo:1}`, a pessoa, o contato e o `GET /conversas`. A falha depois de criar volta como `ErroDaDireta::Incompleta`, e a nova tentativa só põe os membros na mesma conversa (sem órfã nova).
    - **Testes:** 1 de regra e 5 do núcleo; 6 provocações pegas.
    - **Falta:** o aviso na tela, com a "Nova conversa" (2.9).

- [ ] **FC-211 · Criar grupo** (CON-07) — P1 · F1 · `app/`, `conversa-dados` · depende de: FC-210; S8
  - **Fazer:** textos e regras do web ("Criar grupo", "Nome do grupo", ≥ 1 participante, Esc cancela); `PUT /conversa {descricao, tipo:2}` → `PUT /conversa/usuario` para cada membro, **inclusive o criador**; abrir o grupo criado.
  - **Aceite:** grupo criado aparece no web com todos; teste do *ViewModel*.
  - **Ref.:** K `feature/conversas` `CriarGrupo.kt` (+ `CriarGrupoViewModelTest.kt`); W `components/CreateGroupModal.vue`.
  - **Como ficou (2026-11-11, registro `2026-11-11-07`):**
    - **O núcleo:** `ConversasRepositorio::criar_grupo` manda o `PUT /conversa` com o nome sem os espaços, depois eu e cada membro, um por vez, e a lista de novo. Se um membro falha, o `ErroDoGrupo::Incompleto` diz quem falta, e o `completar_grupo` põe só esses no mesmo grupo.
    - **A tela:** o `frmCriarGrupo`, aberto pelo "Novo grupo" da lista, com os textos e as conferências do web e o Esc que fecha. O ViewModel (`telas/criar_grupo`) mantém os marcados à vista fora do filtro, como o Kotlin. No grupo pela metade, a janela diz quem ficou de fora, trava o nome e a lista e troca o "Criar" por "Tentar de novo".
    - **Testes:** 3 do núcleo, 3 do ViewModel e 3 sem janela; 16 provocações pegas.
    - **Falta:**
      - abrir o grupo criado (3.2, FC-300);
      - a imagem do grupo (FC-217: o emoji veio com a 2.23, registro `2026-11-13-10`; a imagem espera o FC-400);
      - esconder o "Novo grupo" sem a permissão `grupo` (2.20, FC-814);
      - 👤 o grupo criado aparece no web com todos.

- [ ] **FC-212 · Dados do grupo** (CON-08) — P1 · F1 · `app/`, `conversa-dados` · depende de: FC-211; S15
  - **Fazer:** painel à direita aberto pelo avatar do grupo no cabeçalho: renomear (`PATCH /conversa {id, descricao}`); participantes com bolinha e "(você)"; adicionar; remover com `DELETE /conversa/usuario?id=<conversa_usuario_id>` (**não** o `usuario_id`); "Sair do grupo"; anexos do grupo (FC-809).
  - **Aceite:** remover um membro some no web; teste do mapeamento `conversa_usuario_id`.
  - **Ref.:** K `feature/conversas` `membros/Membros.kt`; W `components/ChatHeader.vue`.
  - **Como ficou (2026-11-11, registro `2026-11-11-08`):**
    - **O núcleo:** o `ConversasRepositorio` traz os `membros` pelo nome, com o id do vínculo, e tem o `renomear_grupo`, o `adicionar_membro` e o `sair_do_grupo`. Este último tira o **meu vínculo** (o `meu_vinculo`, e não o meu id), e a conversa some da lista na hora.
    - **A tela:** o `frmDadosDoGrupo`, embutido à direita da conversa e aberto pelo "Dados do grupo" do menu da linha (só no grupo), um de cada vez. Ele tem o nome com o "Renomear" (e o Enter), os participantes pelo nome com "(você)", o "Adicionar pessoas" com a busca, e o "Sair do grupo" com a confirmação do Kotlin. Os participantes vêm de novo a cada WS 40 do grupo, e o painel fecha quando o grupo sai da lista e no fim da sessão.
    - **Sem o "Remover" dos outros:** o servidor só aceita o próprio vínculo (S15), como no Kotlin.
    - **Testes:** 2 do modelo, 5 do núcleo, 3 do ViewModel e 5 sem janela. As provocações e o `verificar.ps1` ficaram para a volta da pausa, e rodaram em 2026-11-13 (registro `2026-11-13-02`: 29 das 30 pegas).
    - **A bolinha da presença** de cada participante veio com a 2.15 (FC-213, registro `2026-11-13-03`).
    - **Falta:**
      - abrir pelo avatar no cabeçalho do chat (Etapa 3);
      - os anexos do grupo (FC-809);
      - 👤 a conferência com o web.

- [ ] **FC-213 · Presença dos contatos** (PRE-01, PRE-02) — P0 · F1 · `conversa-modelo`, `conversa-dados`, `app/` · depende de: FC-112, FC-113
  - **Fazer:** `GET /contatos/presenca` ao conectar + WS 60 `{usuario_id, online, estado, visto_em}` (guardar o último `visto_em`; `null` não apaga; chega também o meu próprio estado); bolinha verde (ativo) e amarela (ausente, proposta de `cores.md`) na lista, no cabeçalho, nos contatos e no painel do grupo; só contatos de conversa direta.
  - **Aceite:** com uma conta no web ativa, parada 30 s e fechada, o desktop mostra verde, amarela e offline (manual); teste do repositório.
  - **Ref.:** K `core/data` `presenca/PresencaRepositorio.kt` (+ teste); K `core/model` `Presenca.kt`; W `components/IndicadorPresenca.vue`; FMX #45.
  - **Como ficou (2026-11-13, registro `2026-11-13-03`):**
    - **O núcleo:** o `PresencaRepositorio` relê a lista a cada conexão (a ressincronização, que guarda o meu estado) e recebe o WS 60 pelo `SyncManager`: o `estado`, ou o `online` do servidor antigo; o `visto_em` que não vem, ou não é data, deixa o de antes (`PresencaContato::do_status`). Sem o socket, o meu estado some, como o `onclose` do web.
    - **A tela:** a bolinha verde (ativo) e a amarela (ausente) na direta da lista, nos contatos da "Nova conversa" e nos participantes do painel do grupo (eu também); o offline fica sem bolinha. O meu avatar na barra mostra como os outros me veem, com o cinza do offline (`presence_offline` → `icone_discreto`) e a dica "Para os outros você aparece ...".
    - **Testes:** 3 do repositório, 2 do modelo, 1 de unidade na lista (e o do painel com a bolinha) e 1 sem janela, mais o tema e o avatar que começa offline; as provocações estão no registro.
    - **Falta:**
      - a bolinha do cabeçalho do chat (Etapa 3);
      - 👤 a conferência com o web (ativo, parado 30 s e fechado).

- [ ] **FC-215 · Minha presença pelo WS 63** (PRE-02) — P0 · F1 · `conversa-dados` (`ConexaoTempoReal`), `conversa-sistema` · depende de: FC-112, FC-116; S22
  - **Fazer:** mandar `{tipo:63, ativo, conversa_id}` **só quando muda** e logo depois de cada login no socket: `ativo:true` com a janela **visível**, a sessão desbloqueada e entrada nos últimos **30 s**; `conversa_id` = a conversa aberta enquanto a janela estiver visível, mesmo parada; **`conversa_id: null`** ao minimizar, esconder na bandeja ou bloquear (desde o `331083b`, sem o `null` a pessoa fica "nesta conversa" o dia todo). Com várias janelas (FC-903), vale a janela ativa que mostra a conversa.
  - **Aceite:** testes da regra com relógio controlado; à mão, com outra conta no web: ativo → ausente 30 s depois → "nesta conversa" some ao minimizar e ao Win+L.
  - **Ref.:** doc 07 §3.2, D14; doc 08 §2.2 item 2; doc 02 §4.6; K `core/data` `tempoReal/ConexaoTempoReal.kt`, `presenca/UsoDoApp.kt`; W `stores/chat.ts` (tipo 63); FMX FC-611.
  - **Como ficou (2026-11-13, registro `2026-11-13-04`):**
    - **A regra** (`MinhaPresenca::de`, no `conversa-modelo`): ativo com a janela à mostra, a sessão desbloqueada e sem 30 s parado; a conversa aberta só com a janela à mostra e a sessão desbloqueada, mesmo parado.
    - **O uso do app** (`UsoDoApp`, `crates/conversa-dados/src/uso.rs`): a janela pelo `definir_janela_visivel` (o `on_minimize` e o `on_restore` do `frmPrincipal`), o bloqueio pelos eventos do sistema (1.18) e o parado pelo `GetLastInputInfo`, lido de novo a cada 1 s depois de parado; escondida ou bloqueada, não lê, e a volta começa em uso.
    - **O envio** (`PresencaRepositorio::enviar_a_minha`): só quando muda, e só depois do meu WS 60 na conexão aberta (`RealtimeClient::conexao()`), porque o servidor descarta o 63 que chega antes de ele terminar o login (W6, doc 08); a conexão nova manda de novo.
    - **Testes:** 2 do núcleo com o socket falso (a regra do login; a janela, a conversa, o bloqueio e o parado pelo núcleo), 6 do uso com o relógio controlado, 1 do modelo, 1 sem janela (minimizar e restaurar) e o número da conexão no `tempo_real.rs`; as provocações estão no registro.
    - **Falta:**
      - a conversa aberta (a tela da conversa, Etapa 3), esconder na bandeja (2.19) e várias janelas (E4, FC-903);
      - 👤 a conferência com o web (ativo, ausente 30 s depois, e o "nesta conversa" que some ao minimizar e ao Win+L).

- [ ] **FC-609 · Desktop × celular: regra D14** — P0 · F1 · `conversa-dados` (`ConexaoTempoReal`) · depende de: FC-112, FC-113, FC-116, FC-215; S2, S18, S44
  - **Fazer:** **fechar o WebSocket** ao bloquear a sessão, ao suspender, depois de **10 min** sem entrada e no primeiro 401; com ele fechado, *polling* REST de 30–60 s (`/mensagens/novas`, `/chamadas/pendentes`, `/atividades/novas`) com notificação local; reabrir e ressincronizar ao desbloquear, ao retomar e na primeira entrada; manter aberto com chamada ativa; aviso nas Configurações: "Com o Conversa aberto e em uso neste computador, o celular não recebe notificações" (opcional: escolher o tempo).
  - **Aceite:** com o desktop aberto e a sessão bloqueada (ou parado há 10 min), uma mensagem gera push no celular; ao voltar, o desktop recupera tudo sem duplicar (critério 5 do doc 07 §8). Remover quando o servidor tiver S2/S18.
  - **Ref.:** doc 07 D14, §3.2; doc 08 §2.2 itens 3–5; K `app` `conexao/ConexaoEmSegundoPlano.kt` (a conexão sem FCM); FMX #15.
  - **Como ficou (2026-11-13, registro `2026-11-13-05`):**
    - **A decisão do socket** (`ConexaoTempoReal`, `crates/conversa-dados/src/conexao.rs`, ≈ K `ConexaoTempoReal.kt`): liga com o token da sessão (depois de o ciclo pôr o usuário) quando a pessoa está no computador, ou com chamada; o motivo de fechar é o `MotivoDoFechamento` do `conversa-modelo` (suspenso, sessão bloqueada, 10 min sem entrada).
    - **As entradas:** a suspensão pela reação aos eventos do sistema (na mesma tarefa: ao retomar, ela sabe se a regra tinha fechado; os eventos perdidos tiram a suspensão), o bloqueio pelo uso do app (2.16) e o "longe" pelo `GetLastInputInfo`, lido também com a janela escondida. A chamada pelo `Nucleo::definir_chamada_ativa` (quem liga é a Etapa 6).
    - **Fechado pela regra:** a cada 30 s, as mensagens novas, as chamadas pendentes e as atividades pelo REST (`SyncManager::atualizacao_com_o_socket_fechado`), a primeira um período depois de fechar; reabrir ressincroniza pela conexão nova. O `fechado_pela_regra` fica para a faixa da 2.18.
    - **O primeiro 401** já fechava o socket antes de tudo (1.9, 1.14; o fim da sessão, 2.4).
    - **Testes:** 6 do núcleo com o socket falso, os eventos falsos e a fonte da entrada (`crates/conversa-dados/tests/regra_d14.rs`), 7 do uso com o relógio controlado, 1 da própria conexão (o socket espera o usuário da sessão), 1 do modelo e a tabela das reações; as 45 provocações estão no registro.
    - **Falta:**
      - o toast das mensagens que chegam com o socket fechado (FC-603, Etapa 5);
      - o aviso nas Configurações (FC-804, Etapa 8): o `textos_e_cores` não aceita no catálogo texto que nenhuma tela usa;
      - ⚠️ 👤 a conferência com o celular do responsável (o critério de aceite acima);
      - tirar a regra quando o servidor tiver o S2/S18.

- [ ] **FC-214 · Faixa "sem conexão em tempo real"** (GER-02) — P1 · F1 · `app/`, `conversa-dados` · depende de: FC-112
  - **Fazer:** depois de 5 s sem socket (e fora da regra D14), "Conexão em tempo real indisponível — usando atualização periódica" (acentuado; W4), com "Tentar agora"; *polling* de 8 s só nesse período.
  - **Aceite:** `docker stop api` → faixa em ~5 s; ao voltar, some e ressincroniza.
  - **Ref.:** doc 07 §3.2; W `App.vue`; K `core/ui` `AvisosGlobais.kt`.
  - **Como ficou (2026-11-13, registro `2026-11-13-06`):**
    - **No núcleo** (`ConexaoTempoReal`, `crates/conversa-dados/src/conexao.rs`, ≈ K `ConexaoTempoReal.kt`): uma vigia à parte olha se o socket devia estar ligado (com sessão e fora da regra D14, ou com chamada) e o estado do `RealtimeClient`. Sem conectar há 5 s, o `sem_tempo_real` liga (a faixa); enquanto isso, a cada 8 s, as mensagens novas e as chamadas pendentes (`SyncManager::atualizacao_periodica`), a primeira um período depois de cair. Conectado, ou fora do "ligado" (a regra fechou, a sessão acabou), a faixa sai e a busca para.
    - **O "Tentar agora"** (`ConexaoTempoReal::tentar_agora`) abre o socket já, sem o *backoff*; com ele conectado, não faz nada.
    - **Na janela** (`app/forms/principal.json`): o `pnlSemTempoReal` no alto, na cor `aviso_conexao` com o texto `texto_aviso_conexao` (o contraste do `docs/design/cores.md` §7.2), o ícone de aviso, o texto do web acentuado e o botão no estilo `faixa` do tema; a ponte da sessão mostra e esconde.
    - **Testes:** 4 do núcleo com o socket falso e o servidor falso (`crates/conversa-dados/tests/sem_tempo_real.rs`) e 1 do app sem janela (`app/rust/tests/sem_tempo_real.rs`); as provocações estão no registro.
    - **Falta:** ⚠️ 👤 o aceite com o servidor de desenvolvimento (`docker stop api`), que é compartilhado com outras sessões, e olhar a faixa na janela de verdade.

- [ ] **FC-227 · Bandeja e encerramento** (WIN-03, WIN-04) — P0 · F1 · `app/` · depende de: FC-115, FC-202
  - **Fazer:** menu da bandeja "Abrir Conversa", "Não perturbe" (FC-614), "Sair do Conversa"; clique simples abre; dica com o número de não lidas; o X fecha para a bandeja (configurável, aviso na primeira vez) pelo `on_close_query`; Alt+F4 = X; "Sair do Conversa" encerra o processo e tira o ícone; o ícone volta se o Explorer reiniciar (conferir no `TrayIcon` do Iron; senão `TaskbarCreated`).
  - **Aceite:** sair pelo menu encerra o processo e o ícone some; reiniciar o Explorer não perde o ícone; X esconde e mantém o socket (dentro da regra D14).
  - **Ref.:** doc 07 §3.9; doc 04 §3.5; FMX #27; FMX FC-215.
  - **Como ficou (2026-11-13, registro `2026-11-13-07`):**
    - **O X e o Alt+F4** chegam ao `on_close_query` do `frmPrincipal` (o `CloseRequested` do Aylis chama o `Ui::close`). Com o `fechar_para_a_bandeja` das preferências ligado (o padrão; a escolha fica nas Configurações, FC-804), o handler cancela o fechamento e esconde a janela (`WindowCommand::Hide`): o app, a bandeja e o socket seguem (o socket dentro da regra D14), e a presença vai inativa, como na minimizada. Na primeira vez, a notificação do Windows `ntfBandeja` diz onde o Conversa ficou, e o `aviso_da_bandeja_visto` vai às preferências fora da thread da tela (`Nucleo::primeira_vez_na_bandeja`).
    - **"Sair do Conversa"** (e o assistente do servidor fechado sem salvar) marca o `saindo` do form antes de fechar: o `on_close_query` deixa passar, fechar o principal encerra o app, e o `Drop` do `tray-icon` tira o ícone. O clique e o "Abrir Conversa" trazem a janela e a marcam à mostra.
    - **A dica do ícone** segue a lista: "Conversa", "Conversa — 1 mensagem não lida" ou "Conversa — N mensagens não lidas" (o `total_de_nao_lidas`, sem as arquivadas). O selo no ícone vem com o contador da barra de tarefas (FC-616, TODO 5.6).
    - **O Explorer que reinicia:** o `tray-icon` 0.25.1 que o Aylis usa já trata o `TaskbarCreated` (tira e registra o ícone de novo); falta só ver na máquina (⚠️ 👤).
    - **"Não perturbe":** o item entra no menu com o FC-614 (Etapa 5); o menu do `TrayIcon` não tem item desabilitado.
    - **Testes:** 4 do núcleo (`crates/conversa-dados/tests/bandeja.rs`), 3 do app sem janela com a notificação falsa (`app/rust/tests/bandeja.rs`) e a regra da dica (`telas/principal`); as provocações estão no registro.

- [ ] **FC-814 · Permissões de uso** (GER-09) — P1 · F1 · `conversa-modelo`, `conversa-dados`, `app/` · depende de: FC-200; S28
  - **Fazer:** `GET /usuario/permissoes` no início da sessão; esconder ou travar cada ação que a pessoa não pode, em cada tela que nascer depois desta; 403 da rota → a mensagem do servidor, sem quebrar; no perfil, mandar só as chaves que mudaram.
  - **Aceite:** com uma conta de teste sem `enviar_anexo` (por exemplo), o botão some e um envio forçado mostra a mensagem do 403 (antes, copiar `permissao_usuario` e restaurar no `psql` depois).
  - **Ref.:** doc 02 §4.7; K `core/model` `PermissoesDeUso.kt` (+ teste); K `core/ui` `PermissoesDeUsoLocal.kt`; W `utils/permissoesUso.ts`.
  - **Como ficou (2026-11-13, registro `2026-11-13-08`; a base, o resto com cada tela):**
    - **O modelo** (`conversa-modelo::permissoes`): os códigos do servidor (`codigo::GRUPO`, `codigo::IMAGEM`…), o `PermissoesDeUso` (tudo pode enquanto não carregou, como o web; carregada, só as da lista), o `codigo_do_anexo` (imagem, áudio e a gravação, figurinha, vídeo pelo `mime` ou pela extensão, arquivo, como o servidor confere no `PUT /mensagem`) e os `anexos_barrados`, na ordem do web, para a mensagem da Etapa 4.
    - **A leitura** (`Nucleo::permissoes`, `PermissoesRepositorio`): o `GET /usuario/permissoes` no começo de cada sessão e a cada volta da janela escondida (o administrador pode ter mudado, como o Kotlin ao voltar à frente). O fim da sessão volta ao padrão; a sessão que muda no meio larga a leitura (a conta seguinte não espera a anterior, e as dela não voltam). Sem resposta, fica o que já se sabia. A leitura é ligada pelo `ConfigDoNucleo::ler_as_permissoes` (o app liga; os testes que não são dela, não: o servidor falso não ganha um pedido a mais).
    - **As telas:** a lista esconde o "Novo grupo" sem a `grupo`. As ações das outras telas conferem com a tela delas (anexos e respostas na Etapa 4, chamadas na 6, o perfil e as Configurações na 8); o 403 já mostra a mensagem do servidor (`ErroApi`, 1.12). O perfil que manda só as chaves que mudaram é da Etapa 8.
    - **Testes:** os 3 do modelo (os casos do Kotlin), 4 do núcleo com o servidor falso (`crates/conversa-dados/tests/permissoes.rs`) e o do app sem janela (`app/rust/tests/permissoes_de_uso.rs`). Falta o aceite no servidor de desenvolvimento, com uma conta sem a permissão (⚠️ 👤: mexe no banco compartilhado).

- [ ] **FC-216 · "Visto por último" e "nesta conversa"** (PRE-03) — P2 · F1 · `conversa-modelo`, `app/` · depende de: FC-213
  - **Fazer:** subtítulo da direta ("nesta conversa", "ativo agora", "ausente", "visto por último hoje/ontem/em dd/MM às HH:MM"); `GET /conversa/presentes` ao abrir e WS 63 `aberta`; " · nesta conversa" nos membros do grupo.
  - **Aceite:** teste do `subtitulo_presenca` com os casos do Kotlin.
  - **Ref.:** K `core/model` `Presenca.kt` (`subtituloPresenca`, + `PresencaTest.kt`).
  - **Como ficou (2026-11-13, registro `2026-11-13-09`):**
    - **O subtítulo** (`conversa-modelo::presenca::subtitulo_presenca`): na ordem do web, "nesta conversa" (com o "visto por último" quando a pessoa está ausente), "ativo agora", "ausente" (com o visto quando se sabe) e o "visto por último" de hoje, de ontem ou `dd/MM` (`dd/MM/aaaa` de outro ano), sempre com a hora. O fuso vem de quem chama, por instante: o visto vai no deslocamento do dia em que foi (o horário de verão de outro dia não muda a hora). Já cobre a parte do modelo do FC-226.
    - **Quem está com a conversa aberta** (`PresencaRepositorio::presentes`): o `GET /conversa/presentes` da conversa que a tela abre (`carregar_presentes`), cada WS 63 `aberta` (o meu, de outro aparelho, não conta) e, a cada conexão do socket, o pedido de novo das conversas pedidas; as que só o 63 trouxe saem. A falha deixa o que havia; a resposta de uma sessão que acabou no meio não fica; o fim da sessão apaga.
    - **O painel do grupo** mostra "nesta conversa" (a cor `primaria`, à direita da linha) em quem está com o grupo aberto, nunca no meu.
    - **Falta** o subtítulo no cabeçalho do chat, com os textos (Etapa 3).

- [ ] **FC-226 · Ausente com o visto por último** (PRE-03, CFG-09) — P2 · F1 · `conversa-modelo` · depende de: FC-216
  - **Fazer:** "ausente · visto por último …" e, com a conversa aberta e a pessoa ausente, "nesta conversa · visto por último …"; texto da Privacidade "…ausente quando ele está escondido ou parado há 30 segundos…". O parado de 30 s do próprio desktop não é opcional aqui: está no FC-215.
  - **Aceite:** com o B parado 30 s no web, o cabeçalho do A mostra "nesta conversa · visto por último hoje às HH:MM".
  - **Ref.:** K FC-226; K `core/model` `Presenca.kt`.

- [ ] **FC-217 · Imagem ou emoji do grupo** (CON-15, GER-07) — P2 · F1 · `app/`, `conversa-dados` · depende de: FC-212, FC-400; S19
  - **Fazer:** mostrar `emoji`/`avatar_url` do grupo em todos os avatares; editar nos dados do grupo e ao criar ("Imagem" com recorte 256 px JPEG, "Emoji", "Remover"; `PATCH /conversa {id, avatar_anexo_id, emoji}`, um tira o outro).
  - **Aceite:** trocar no desktop aparece no web (e o WS 40 atualiza o outro lado).
  - **Ref.:** K `core/data` `AvatarDoGrupo.kt`; K `feature/conversas` `EscolhaAvatarGrupo.kt`.
  - **Como ficou (2026-11-13, registro `2026-11-13-10`):**
    - **O núcleo** (`ConversasRepositorio::alterar_avatar_do_grupo` e o `AvatarDoGrupo`): o `PATCH /conversa` com os dois campos, um deles `null` (os dois no "Remover"), e a lista recarregada. Na criação (`criar_grupo` e `completar_grupo`), o escolhido vai depois dos membros e antes da recarga; se só ele falha, o grupo fica pronto (Kotlin).
    - **O painel do grupo:** o avatar à esquerda com "Emoji" e "Remover" (com a imagem ou o emoji) ao lado, como o web e o Kotlin; o seletor (o `EmojiPicker` do Aylis) abre embaixo, com o foco, e escolher manda na hora, com "Salvando..." e os botões travados; a falha mostra a mensagem do servidor.
    - **O "Criar grupo":** o mesmo avatar no alto (o "G" sem nome), com o "Emoji" e o "Remover"; o Esc com o seletor aberto fecha só ele.
    - **O emoji já aparecia** na lista (2.6) e no painel (2.14); o WS 40 traz o do outro lado (2.7).
    - **Falta:** a imagem ("Imagem", com o recorte de 256 px em JPEG, e a foto nos avatares), que espera o envio de anexo (FC-400, Etapa 4); a lista do `EmojiPicker` igual à do web é a IR-13 (7.28).

- [ ] **FC-218 · Seção "Chamadas (N)" na lista** (CON-01) — P2 · F1 · `conversa-modelo`, `app/` · depende de: FC-204
  - **Fazer:** conversas `chamada:true` não fixadas nem arquivadas, recolhível, antes de "Arquivadas"; com termo no filtro, tudo junto.
  - **Aceite:** teste da montagem das seções.
  - **Ref.:** K `core/model` `ListaConversas.kt`.

- [ ] **FC-219 · Ícone de grupo na lista** (CON-01) — P3 · F1 · `app/` · depende de: FC-204
  - **Fazer:** ícone de pessoas com o nome acessível "Conversa em grupo" no lugar da etiqueta "Grupo".
  - **Aceite:** o Narrador lê "Conversa em grupo".
  - **Ref.:** K FC-219.

- [ ] **FC-220 · Cadastro fechado** (AUT-02) — P2 · F1 · `app/` · depende de: FC-203
  - **Fazer:** `GET /cadastro` → `{aberto}` (pública) antes de mostrar "Não tem conta? Criar conta"; fechado, o link some.
  - **Aceite:** com o cadastro fechado no servidor de desenvolvimento, o link não aparece.
  - **Ref.:** K FC-220.
  - **Como ficou (2026-11-10, com a FC-203, registro `2026-11-10-14`):** o login pergunta o `GET /cadastro` ao abrir e ao trocar de servidor, e o `btnCriarConta` some com o cadastro fechado. Sem resposta, o link fica. Teste sem janela `com_o_cadastro_fechado_o_criar_conta_some` (provocado). Falta (👤) o cadastro fechado no servidor de desenvolvimento.

- [ ] **FC-221 · Bots de IA** (CON-16) — P2 · F1 · `conversa-modelo`, `app/` · depende de: FC-210; S27
  - **Fazer:** `bot` nos contatos e na conversa; pílula "Bot" na direta; nada de ligar para bot; bot fora da lista de confirmação.
  - **Aceite:** com um bot no servidor de desenvolvimento, sem botão de chamada e com a pílula.
  - **Ref.:** K FC-221.
  - **Como ficou (2026-11-13, registro `2026-11-13-11`):**
    - **Os dados:** o `bot` dos contatos já vinha da 1.10 (o DTO, o banco e o `Contato`); a rota dos contatos é a única que marca quem é bot.
    - **As regras** (`conversa-modelo`): `ids_dos_bots(contatos)`; `Conversa::com_bot(bots)`, só a direta com um bot (o grupo com bot não conta, como no web e no Kotlin); `confirmacao::lista_de_confirmacao`, que tira os bots da lista escolhida e troca o "todos" pela lista sem eles quando há bot no grupo (S27). 1 teste em `conversa.rs` e 2 em `confirmacao.rs` (com os casos do `ConfirmacaoTest.kt`); 10 provocações pegas.
    - **Falta (com as telas):** a pílula "Bot" e os botões de chamada no cabeçalho do chat (3.2); nada de ligar para bot (6.6) nem de chamá-lo para uma chamada em andamento; a lista de confirmação sem bots no "Quem precisa confirmar" (7.19); o selo "Bot" na lista de Pessoas (Etapa 8); 👤 a conferência com um bot no servidor de desenvolvimento.

- [ ] **FC-222 · Contatos pelo WS 66 e na reconexão** (CON-11, AUT-11) — P2 · F1 · `conversa-dados` · depende de: FC-113; S34
  - **Fazer:** `{"tipo":66}` → `GET /usuario/contatos`; reler também ao reconectar; guardar o `criado_em` ("Usuário desde").
  - **Aceite:** renomear uma conta no web atualiza o desktop sem reiniciar.
  - **Ref.:** K FC-222; doc 01 §6.6.
  - **Como ficou (2026-11-13, registro `2026-11-13-12`):**
    - **Já vinha da 1.15** (`cbdd32d`): o WS 66 e cada (re)conexão releem `GET /usuario/contatos`; o `criado_em` é guardado no banco desde a 1.10.
    - **A segunda leitura (S34):** o 66 relê na hora e de novo 1 s depois (`ConfigSincronizacao::segunda_leitura_dos_contatos`), porque o servidor avisa de dentro da transação que grava a conta. Uma rajada de 66 deixa uma segunda leitura só, depois do último; a sessão que acabou ou mudou na espera não lê. O web e o Kotlin só leem na hora.
    - **Teste:** `o_66_rele_os_contatos_na_hora_e_de_novo_um_pouco_depois_uma_vez_so` (`conversa-dados/tests/sincronizacao.rs`); 6 provocações pegas.
    - **Falta:** 👤 renomear uma conta no web e ver o desktop mudar (servidor de desenvolvimento).

- [ ] **FC-224 · "Gravando áudio…" na lista** (CON-01, ENV-16) — P3 · F1 · `app/` · depende de: FC-204, FC-312
  - **Fazer:** pontinhos e texto na cor de gravando, com prioridade sobre o "digitando".
  - **Aceite:** gravar no web mostra o texto na lista do desktop.
  - **Ref.:** K FC-224.

- [ ] **FC-229 · Ocultar a barra de navegação** (GER-10) — P3 · F1 · `app/` · depende de: FC-228
  - **Fazer:** botão "Ocultar menu" no pé da barra e "Mostrar menu" para voltar, guardado nas preferências.
  - **Aceite:** a escolha sobrevive a reabrir o app.
  - **Ref.:** doc 03 GER-10; W `components/NavBar.vue`.
  - **Como ficou (2026-11-13, registro `2026-11-13-13`):**
    - **No form:** o `btnOcultarMenu` no pé da `pnlBarra`, e a camada `lytAbaDoMenu` (por cima de tudo, sem pegar os cliques fora da aba) com a aba `pnlAbaDoMenu` (16 × 40, cantos da direita arredondados) e o `btnMostrarMenu` no pé da borda esquerda, e o ponto `bdgMenuOculto` com as atividades pendentes. Estilos `ocultar_menu` e `aba_do_menu` no tema.
    - **A escolha:** `Preferencias::menu_oculto`, pelo `Nucleo::menu_oculto`/`definir_menu_oculto`: vale na hora, e a gravação vai fora da thread da tela, com o valor de quando grava (o último clique ganha). Como no web, vale para todas as contas.
    - **O foco** passa ao botão que aparece no lugar do clicado; sem sessão, nem a barra nem a aba.
    - **Teste:** `a_barra_oculta_sobrevive_a_reabrir_o_app` (app, três aberturas com o mesmo arquivo), os dois do núcleo e o das preferências.

## Bloco E — Mensagens: núcleo (F2)

> Iron da F2: IR-01, IR-02, IR-03, IR-06 (doc 07 §7; doc 09 §4). Sem a IR-01 não há lista de mensagens boa (doc 04 R4).

- [ ] **FC-300 · Tela de chat e cabeçalho** (CON-09) — P0 · F2 · `app/` · depende de: FC-103, FC-204, FC-213
  - **Fazer:** cabeçalho com avatar clicável, bolinha, subtítulo (membros / digitando / gravando / presença), membros por `GET /conversa/usuarios`, "Chamada de voz", "Chamada de vídeo", "Participantes e anexos", "Pesquisar na conversa".
  - **Aceite:** teste sem janela do cabeçalho de direta e de grupo.
  - **Ref.:** K `feature/chat` `ChatTela.kt`, `ChatViewModel.kt`; W `components/ChatHeader.vue`; FMX #23.

- [ ] **FC-301 · Carregar e paginar** (MSG-01) — P0 · F2 · `conversa-dados`, `app/` · depende de: FC-300, FC-110; IR-01, IR-02
  - **Fazer:** `GET /mensagens?conversa&mensagemreferencia&mensagensprevias&mensagensseguintes` (máximo 100); abrir com 80 prévias; 60 para cima; 60 para baixo depois de um salto; referência = primeira/última **salva**; descartar a repetida; parar quando vier menos que o pedido; ordem `coalesce(visivel_em, inserida)`, depois `id`; inserir no topo **sem a tela pular**; "Carregando mensagens…". Altura das bolhas pelo IR-02 ou calculada no app.
  - **Aceite:** rolar até o início de uma conversa com 1.000+ mensagens sem travar nem pular (teste com 1.000 itens *fake* + manual).
  - **Ref.:** doc 09 IR-01, IR-02; K `core/data` `mensagens/MensagensRepositorio.kt`; K `core/ui` `ManterNoTopo.kt` (+ teste); W `composables/useScrollManager.ts`, `utils/ordemMensagens.ts`; FMX #20, #21.

- [ ] **FC-302 · Modelo de mensagem completo** (§10.2) — P0 · F2 · `conversa-modelo`, `conversa-rede` · depende de: FC-108
  - **Fazer:** `remetente` (só o primeiro nome); status `recebida/visualizada/reproduzida` booleanos aqui; `excluida_em`, `visivel_em`, `mensagem_referencia{tipo, mensagem}` recursiva, `reacoes[]`, `postagem`, `pastas`, `confirmacao`; conteúdos 1–9 com `transcricao_*`, `duracao`, `intensidade`; tipo desconhecido vira marcador, nunca bolha vazia; até a F4 a figurinha mostra "Figurinha" e, até a F7, a localização mostra "Localização".
  - **Aceite:** testes com as *fixtures* de mensagens (inclusive tipos 6–9 e um desconhecido).
  - **Ref.:** K `core/model` `Mensagem.kt`; K `core/network` `MensagemDtos.kt`.

- [ ] **FC-303 · Classificação das bolhas** (MSG-07) — P0 · F2 · `conversa-modelo`, `app/` · depende de: FC-302; IR-03
  - **Fazer:** a mesma prioridade do web: oculta > chamada > postagem > imagem > enquete (tipo 8, mesmo com referência) > figurinha > código > emoji > com referência > texto curto > padrão; texto **selecionável** com quebra e trechos clicáveis (IR-03; contorno: `Label` + "Copiar texto" no menu); texto de mensagem sempre como texto, nunca como HTML (W1).
  - **Aceite:** testes portados de `classificarMensagem.ts` (os do Kotlin); um texto com `<b>` aparece literal.
  - **Ref.:** W `utils/classificarMensagem.ts`; K `core/model` `Chat.kt` (`classificarMensagem`, + `ChatTest.kt`); K `feature/chat` `Bolhas.kt`.

- [ ] **FC-304 · Mensagem oculta** (MSG-16) — P0 · F2 · `app/` · depende de: FC-303
  - **Fazer:** "Mensagem oculta" + clique (ou Enter/Espaço com foco) para revelar; sem menu e sem reações; fora da galeria; citação de oculta aparece como "Mensagem oculta".
  - **Aceite:** ocultar no web troca a bolha no desktop pelo WS 3.
  - **Ref.:** W `components/BolhaExcluida.vue`; FMX #17.

- [ ] **FC-305 · Bolha de chamada** (MSG-13) — P0 · F2 · `conversa-modelo`, `app/` · depende de: FC-303
  - **Fazer:** JSON tipo 6 `{chamada_id, tipo, status, iniciada, finalizada, duracao, participantes[]}` com as datas **sem** o padrão ISO-Z (§9.8); textos e cores do web; "Ligar de novo".
  - **Aceite:** teste do parser com as datas do §9.8; comparação visual com o web.
  - **Ref.:** W `components/BolhaChamada.vue`; K `core/model` `HistoricoChamadas.kt` (+ `ResumoDaChamadaTest.kt`).

- [ ] **FC-306 · Separadores e remetente** (MSG-02) — P0 · F2 · `conversa-modelo`, `app/` · depende de: FC-303
  - **Fazer:** "Hoje"/"Ontem"/"seg., 05/10/2026" com formatos pt-BR fixos (não os da localidade do Windows); nome só nas recebidas de grupo, quando muda o remetente; hora local convertida só na tela.
  - **Aceite:** testes com fuso e virada de dia.
  - **Ref.:** K `core/model` `Texto.kt`; FMX #100.

- [ ] **FC-307 · Enviar texto (otimista, com fila)** (ENV-01) — P0 · F2 · `conversa-dados` (`EnvioMensagens`), `app/` · depende de: FC-110, FC-301; IR-06
  - **Fazer:** mensagem otimista (id negativo) gravada no SQLite antes da rede; fila persistente numa tarefa; `PUT /mensagem {conversa_id, conteudos:[{ordem, tipo:1, conteudo}]}` → troca do id; erro definitivo → "Reenviar"/"Apagar"; sem rede, espera; 403 de permissão → o motivo. Campo: Enter envia, Shift+Enter quebra, Tab = 4 espaços, "Digite uma mensagem", altura automática (IR-06; contorno: `on_key_down` + `suppress_key`).
  - **Aceite:** enviar com a API fora → sai sozinha quando ela volta, sem duplicar; fechar o app com uma pendente → sai ao reabrir.
  - **Ref.:** doc 07 §3.4; K `core/data` `mensagens/EnvioMensagens.kt`; K `feature/chat` `CampoMensagem.kt`; W `components/MessageInput.vue`; FMX #47.

- [ ] **FC-308 · Marcar como visualizada** (MSG-04) — P0 · F2 · `conversa-dados` · depende de: FC-301; S9
  - **Fazer:** `POST /mensagem/visualizar {conversa, mensagem}` para cada mensagem de outro, não visualizada e totalmente visível, **só com a janela ativa** e o form que mostra a conversa ativo e não minimizado; reavaliar ao voltar o foco; descontar o contador depois do sucesso; fechar o toast ao zerar.
  - **Aceite:** com a janela minimizada, nada é marcado (o web continua mostrando ✓✓ cinza); ao focar, marca.
  - **Ref.:** Desktop (doc 03 §7.11); W `composables/useScrollManager.ts`; K `core/data` `mensagens/MensagensRepositorio.kt`; FMX #18, #53.

- [ ] **FC-309 · Status de entrega** (MSG-08, MSG-10) — P0 · F2 · `conversa-dados`, `app/` · depende de: FC-302; S27
  - **Fazer:** relógio/✓/✓✓/✓✓ na cor primária; WS 3 `{grupo, mensagens:"12,13"}` → `GET /mensagem/status?conversa=&mensagem=12,13` (só nas minhas), inclusive `excluida_em`.
  - **Aceite:** ler no web muda o ícone no desktop.
  - **Ref.:** K `core/data` `mensagens/MensagensRepositorio.kt`.

- [ ] **FC-316 · Respostas de postagem não prendem o contador** (MSG-22, mínimo) — P0 · F2 · `conversa-dados`, `conversa-rede` · depende de: FC-301, FC-308; S17
  - **Fazer:** ler `postagem` no DTO; `POST /postagem/visualizar {postagem_id}` quando a postagem aparece; tratar o WS 64; os ids do WS 3 que são respostas (fora do fluxo) são procurados uma vez, nunca em laço.
  - **Aceite:** abrir um grupo com resposta de postagem não lida zera o contador (no Android ficava "1 não lida" para sempre); teste com *fake*.
  - **Ref.:** doc 02 §4.1; K `core/data` `mensagens/MensagensRepositorio.kt` (`visualizarPostagem`).

- [ ] **FC-314 · Abrir conversa por *link* ou notificação** (CON-12) — P0 · F2 · `app/`, `conversa-dados` · depende de: FC-301
  - **Fazer:** abrir a conversa **recarregando as mensagens**; `?mensagem=` vai à mensagem (FC-505). A entrada externa (`conversa://`, instância aberta) é o FC-617.
  - **Aceite:** clique num toast abre a conversa com a mensagem nova já carregada.
  - **Ref.:** K FC-314; W `App.vue`.

- [ ] **FC-315 · Marcador da votação** (MSG-20) — P0 · F2 · `app/` · depende de: FC-303
  - **Fazer:** até a F4, a bolha tipo 8 mostra "📊 Votação" + "Abra a votação no web" (nunca vazia).
  - **Aceite:** uma votação criada no web aparece com o marcador.
  - **Ref.:** K FC-315.

- [ ] **FC-310 · "Últimas" e botões de rolagem** (MSG-03, MSG-05) — P1 · F2 · `app/` · depende de: FC-301; IR-01
  - **Fazer:** as regras do web para a linha "Últimas" (sem linha com a janela focada e a ≤ 500 px do fim; reposicionar ao perder o foco); "Ir para o final"; "Há novas mensagens"; rolar ao fim só se perto do fim.
  - **Aceite:** teste das regras portado; manual com a janela sem foco.
  - **Ref.:** W `components/MessageList.vue`; Desktop (doc 03 §7.11).

- [ ] **FC-311 · *Links*** (MSG-11) — P1 · F2 · `conversa-modelo`, `app/` · depende de: FC-303; IR-03
  - **Fazer:** as regras de `parseLinks` (pontuação, `www.`); abrir no navegador padrão (`AppLink.open_url`) só `http`/`https`.
  - **Aceite:** testes portados das regras; `javascript:` não abre.
  - **Ref.:** W `utils/formatters.ts`; K `core/model` `Texto.kt` (+ `TextoTest.kt`); FMX #56.

- [ ] **FC-312 · Digitando e gravando** (ENV-15, ENV-16) — P1 · F2 · `conversa-dados`, `app/` · depende de: FC-307
  - **Fazer:** `POST /conversa/digitando {id}` a cada 2,5 s (o último adiado, não perdido); WS 4/5 com expiração de 4 s, some quando chega mensagem; textos de grupo do web; bot "digitando" a cada 3 s.
  - **Aceite:** testes do *throttle* e da expiração com relógio controlado.
  - **Ref.:** K `feature/chat` `ChatViewModel.kt`; W `stores/chat.ts`.

- [ ] **FC-317 · Bolha de postagem com respostas** (MSG-22, MSG-07) — P1 · F2 · `app/`, `conversa-dados` · depende de: FC-316
  - **Fazer:** "Postagem · <remetente>", título, contagem ("Nenhuma resposta ainda"/"1 resposta"/"N respostas"), selo "N novas", as 2 últimas, "Ver todas as N"/"Mostrar menos" (`GET /postagem/respostas?id=`), "Mensagem apagada", cartão na largura toda, "Responder à postagem" leva ao campo com a faixa "Respondendo à postagem de <remetente>" (`PUT /mensagem {…, postagem_id}`), avatar em cada resposta.
  - **Aceite:** responder no desktop aparece embaixo da postagem no web.
  - **Ref.:** K `feature/chat` `BolhaPostagem.kt`; W `components/BolhaPostagem.vue`.

- [ ] **FC-320 · Teclado do chat** (ENV-12) — P1 · F2 · `app/` · depende de: FC-307
  - **Fazer:** letra/número/símbolo digitado fora de um campo vai para o campo de mensagem, no fim (ignorar Ctrl/Alt sem AltGr, IME, campo focado, diálogo aberto); Esc fecha painéis; foco no campo ao trocar de conversa e ao responder (`key_preview` do form).
  - **Aceite:** teste sem janela: com o foco na lista, digitar "a" põe "a" no campo.
  - **Ref.:** Desktop (doc 03 §7.1); W `components/MessageInput.vue`; FMX FC-316.

- [ ] **FC-313 · Mensagem só de emojis** (MSG-14) — P2 · F2 · `conversa-modelo`, `app/` · depende de: FC-303
  - **Fazer:** fonte grande, sem fundo; detecção por *code point*.
  - **Aceite:** testes da detecção (com ZWJ e bandeiras).
  - **Ref.:** W `components/BolhaEmoji.vue`; K `core/model` `Emojis.kt`.

- [ ] **FC-318 · Pasta aberta e marcas nas bolhas** (MSG-23, MSG-24) — P2 · F2 · `app/`, `conversa-dados` · depende de: FC-223
  - **Fazer:** até 3 bolinhas na cor da pasta; tela da pasta com `GET /pasta/mensagens` (50 por página, `antes`), "Ver na conversa", "Tirar da pasta" (um ou vários; `DELETE` com corpo JSON), sem "Pedir confirmação" nem "Ocultar".
  - **Aceite:** pôr na pasta no web marca a bolha no desktop (WS 67).
  - **Ref.:** K `feature/chat` `Pastas.kt`; W `components/ChatDaPasta.vue`.

- [ ] **FC-223 · Pastas de mensagens** (CON-17) — P2 · F2 · `conversa-dados`, `app/` · depende de: FC-300; S31, S32, S33
  - **Fazer:** só na direta; painel "Pastas de mensagens" no menu do cabeçalho; criar (nome ≤ 60), renomear, cor (paleta do web), compartilhar com a outra pessoa, excluir (só o dono, com confirmação); WS 67 relê; limites e mensagens do servidor.
  - **Aceite:** criar no desktop aparece no web (pasta compartilhada).
  - **Ref.:** K `core/data` `pastas/PastasRepositorio.kt` (+ teste); W `components/PainelPastas.vue`, `stores/pastas.ts`.

- [ ] **FC-225 · Sugestões de pasta pela IA** (CON-18) — P3 · F2 · `conversa-dados`, `app/` · depende de: FC-223, FC-419; S21, S42
  - **Fazer:** com a IA ligada, "Sugerir pastas"; `POST /pastas/sugerir` (com `ignorar`) e `GET /pastas/sugestao` até sair de "processando"; ✓ põe na pasta, ✕ ignora (guardado por pessoa e conversa); "Aceitar todas"; nada entra sem a pessoa confirmar.
  - **Aceite:** com um servidor de IA, sugerir e aceitar (a conferir: depende de servidor de IA).
  - **Ref.:** K `core/data` `ia/SugestoesRepositorio.kt`; W `components/PainelPastas.vue`.

## Bloco F — Anexos e mídia (F3)

> Iron da F3: IR-04, IR-07, IR-08, IR-11, IR-12 (doc 07 §7). O IR-07 é P0: o web grava a voz em `audio/webm` (Opus).

- [ ] **FC-400 · Upload** (ANX-02) — P0 · F3 · `conversa-dados` (`AnexosRepositorio`), `conversa-rede` · depende de: FC-307; S45; W3
  - **Fazer:** SHA-256 em *streaming* (`sha2`) → `PUT /anexo {identificador, tipo, nome, extensao (≤ 10), tamanho, duracao?, intensidade?}` → se não existe, `PUT` em *streaming* na URL assinada (sem `Authorization`, em até 300 s, pedindo outra se vencer) → `POST /anexo/confirmar?identificador=` (na *query*); `existe` com `upload_status` ≠ concluído → refazer (W3); tudo dentro da fila de envio, com progresso na bolha; fechar o app com upload ativo → confirmar (ou seguir na bandeja).
  - **Aceite:** um arquivo de 200 MB sobe sem estourar a memória; o mesmo arquivo de novo não sobe; a URL vencida no meio é renovada (teste com *fake*).
  - **Ref.:** doc 07 §3.5; doc 01 §8.2; K `core/data` `anexos/AnexosRepositorio.kt` (+ teste); W `services/conversaApi.ts`, `composables/useUploadProgress.ts`; FMX #10, #54.

- [ ] **FC-401 · Anexar arquivos** (ANX-01) — P0 · F3 · `app/` · depende de: FC-400
  - **Fazer:** seletor de arquivos múltiplo (`OpenDialog`); fila na ordem escolhida, com miniaturas e remover; ordem dos conteúdos [encaminhados] → texto → figurinha → arquivos (até a decisão do FC-416); erro em qualquer upload cancela a mensagem inteira.
  - **Aceite:** três arquivos enviados chegam no web na ordem.
  - **Ref.:** K `feature/chat` `Anexos.kt`; W `composables/useAttachments.ts`; FMX #51.

- [ ] **FC-402 · Tipos de conteúdo** (ANX-03) — P0 · F3 · `conversa-modelo` · depende de: FC-400
  - **Fazer:** imagem → 2, áudio → 4, **gravação → 5**, resto → 3 (vídeo = 3 com extensão), pelo conteúdo (assinatura) e pelo MIME.
  - **Aceite:** testes por tipo, inclusive arquivo com extensão errada.
  - **Ref.:** K `core/data` `anexos/ArquivosLocais.kt` (+ teste).

- [ ] **FC-403 · URLs assinadas e cache** (ANX-14) — P0 · F3 · `conversa-dados` (`DownloadsRepositorio`) · depende de: FC-400; S4, S45
  - **Fazer:** `GET /anexo?identificador=` → `{url}`, com cache até 1 min antes dos 600 s e pedido de outra uma vez se vencer; baixar para temporário → conferir o SHA-256 contra o identificador → renomear para `cache\<identificador>`; **aceitar só `^[0-9a-f]{64}$`** antes de usar o identificador em caminho, cache ou URL; nunca montar caminho com o `nome` do servidor sem sanitizar; cota e LRU (FC-956).
  - **Aceite:** identificador `..\..\x` é recusado (teste); arquivo corrompido no download não entra no cache (teste).
  - **Ref.:** doc 07 §3.5; doc 08 S45; K `core/data` `anexos/DownloadsRepositorio.kt` (+ teste); FMX #9, #26.

- [ ] **FC-404 · Imagens** (ANX-04) — P0 · F3 · `app/` · depende de: FC-403; IR-04, IR-11, IR-12
  - **Fazer:** bolha (hora sobre a imagem; miniatura gerada no app); visualizador com a galeria da conversa (sem ocultas), zoom (roda, duplo clique, +/−), ←/→, legenda, "Copiar imagem (Ctrl+C)" (IR-04), Esc fecha; GIF/WebP animado (IR-11; contorno: primeiro quadro); visualizador do Iron (IR-12; contorno: abrir no programa do sistema).
  - **Aceite:** teste sem janela das teclas do visualizador; GIF do web anima (com a IR-11).
  - **Ref.:** W `composables/useImageViewer.ts`, `components/ImageViewerModal.vue`; Desktop (doc 03 §7.1); FMX #98.

- [ ] **FC-405 · Áudio** (ANX-10) — P0 · F3 · `conversa-midia` (`PlayerAudio`), `app/` · depende de: FC-403, FC-120; IR-07
  - **Fazer:** *player* único (um áudio por vez), `mm:ss`, posição; áudio não ouvido em verde; `POST /mensagem/reproduzir {conversa, mensagem}` no primeiro *play*; para ao sair da conversa e ao entrar em chamada; toca o WebM/Opus do web (IR-07); onda e duração do servidor (FC-421).
  - **Aceite:** um áudio gravado no web toca com a duração certa; o web passa a mostrar "Ouvida".
  - **Ref.:** K `core/media` `PlayerAudio.kt`; K `feature/chat` `Audio.kt`; W `composables/useAudioPlayer.ts`, `useAudioManager.ts`; FMX #57.

- [ ] **FC-406 · Gravação de voz** (ANX-11) — P0 · F3 · `conversa-midia` (`GravadorAudio`), `app/` · depende de: FC-400; IR-08
  - **Fazer:** segurar ≥ 300 ms e soltar envia; clique curto trava; barra com "Descartar", "Pausar gravação", "Ouvir gravação", "Enviar áudio"; conteúdo **tipo 5**; `audio-<timestamp>.<ext>`; `POST /conversa/gravando {id}` a cada 2,5 s; formato comprimido (IR-08: AAC/M4A como o Kotlin, ou Opus/WebM; contorno: WAV, ~11 MB por minuto); microfone só enquanto grava.
  - **Aceite:** gravação do desktop toca no web e no Android; teste da regra dos 300 ms.
  - **Ref.:** K `core/media` `GravadorAudio.kt`; K `feature/chat` `Gravacao.kt` (+ `GravacaoTest.kt`); W `composables/useAudioRecording.ts`.

- [ ] **FC-407 · Baixar e salvar** (ANX-09) — P0 · F3 · `conversa-dados`, `conversa-sistema`, `app/` · depende de: FC-403
  - **Fazer:** salvar em `Downloads\Conversa` (ou "Salvar como"), **copiando** do cache (nunca movendo), com Mark-of-the-Web (`Zone.Identifier`), aviso para extensões perigosas, nome sanitizado, "Abrir" e "Abrir pasta"; erro "Não foi possível baixar".
  - **Aceite:** o arquivo salvo tem o `Zone.Identifier` (`Get-Item -Stream`); o cache continua com o original.
  - **Ref.:** doc 07 §3.5; K `core/data` `anexos/DownloadsRepositorio.kt`; FMX #55; WIN-31.

- [ ] **FC-408 · Vídeo** (ANX-05) — P1 · F3 · `conversa-midia` (`ReprodutorVideo`), `app/` · depende de: FC-403; IR-07
  - **Fazer:** primeiro quadro na bolha; reprodução no visualizador (`VideoPlayer`: MP4/H.264 pelo Media Foundation); WebM/VP9 da câmera do web pela IR-07, com aviso claro quando o codec não existir.
  - **Aceite:** um vídeo MP4 e um WebM do web tocam (ou o WebM mostra o aviso).
  - **Ref.:** K `core/media` `ReprodutorVideo.kt`; doc 09 IR-07.

- [ ] **FC-419 · Recursos do servidor** (GER-08) — P2 · F3 · `conversa-dados` · depende de: FC-105
  - **Fazer:** `GET /recursos` → `{transcricao, ia, conhecimento}` uma vez por sessão (e ao reconectar); esconde o que o servidor não tem.
  - **Aceite:** sem transcritor no servidor de desenvolvimento, "Transcrever" some e o já transcrito continua aparecendo.
  - **Ref.:** K `core/data` `sistema/RecursosRepositorio.kt`; W `composables/useRecursos.ts`; S10.

- [ ] **FC-409 · Transcrição** (ANX-12) — P1 · F3 · `conversa-dados`, `app/` · depende de: FC-405, FC-419
  - **Fazer:** "Transcrever" → `PUT /anexo/transcricao {identificador}`; `GET /anexo/transcricao?identificador=` a cada 3 s → `{status 0..3, texto, erro}`.
  - **Aceite:** com transcritor, o texto aparece sob o áudio (a conferir: depende do serviço no servidor de desenvolvimento).
  - **Ref.:** K `core/data` `anexos/TranscricoesRepositorio.kt` (+ teste).

- [ ] **FC-410 · Arrastar e soltar arquivos** (GER-04, WIN-17) — P1 · F3 · `app/` · depende de: FC-401
  - **Fazer:** soltar do Explorer sobre a conversa mostra a camada "Solte para enviar o arquivo" (sem a frase antiga da prévia) e põe os arquivos no campo, sem enviar sozinho; solto sobre o campo entra no ponto do mouse; sem conversa ativa, nada (`ui.drop_files`/`FileDropZone`).
  - **Aceite:** soltar três arquivos do Explorer os põe na fila na ordem.
  - **Ref.:** Desktop (doc 03 §7.2); W `composables/useDragAndDrop.ts`; doc 04 §3.4.

- [ ] **FC-412 · Colar** (ENV-11, ENV-09) — P1 · F3 · `app/`, `conversa-modelo` · depende de: FC-401; IR-04
  - **Fazer:** na ordem do web: arquivos da área de transferência (`CF_HDROP`) e imagem (captura → `print-<ms>.png`) entram como peças; texto com mais de 10 linhas → "Inserir código" já preenchida ("Cancelar" cola o texto como estava); texto com cara de código → cercado com a linguagem; senão texto sem formatação, `@[Nome](id)` vira menção; Ctrl+V, Shift+Insert e o menu.
  - **Aceite:** colar uma captura de tela (Win+Shift+S) põe a imagem no campo; testes de `pareceCodigo` portados.
  - **Ref.:** Desktop (doc 03 §7.3); W `utils/codeBlocks.ts`, `utils/copiarImagem.ts`; K `core/model` `PareceCodigo.kt`; FMX #52.

- [ ] **FC-415 · Campo de mensagem rico** (ENV-21) — P1 · F3 · `app/` · depende de: FC-416
  - **Fazer:** texto e peças (imagem, vídeo, áudio, arquivo, figurinha, código) intercalados, enviados na ordem do campo; Backspace no início de um bloco tira a peça anterior. O `RichEditor` do Iron não tem código em linha nem menção (doc 04 §3.4).
  - **Aceite:** enviar [texto, imagem, texto, figurinha] e conferir a mesma ordem no web.
  - **Ref.:** W `components/MessageInput.vue`, `editor/`; K FC-415.

- [ ] **FC-416 · Decisão de produto: campo completo × simplificado** (ADR) — P1 · F3 · `docs/adr/` · depende de: IR-30 (se o campo completo for escolhido)
  - **Fazer:** decidir com o responsável, de preferência a mesma decisão do Android (que está ⛔ aguardando): simplificado = faixa de anexos + texto, enviado como [anexos…, texto]; completo = igual ao web. Recomendação herdada: começar simplificado (mensagens intercaladas recebidas do web aparecem certas de qualquer forma).
  - **Aceite:** ADR registrado.
  - **Ref.:** K FC-416; K `TODO.md` 4.11.

- [ ] **FC-411 · PDF** (ANX-06) — P2 · F3 · `app/` · depende de: FC-403
  - **Fazer:** `DocViewer` do Iron com o PDF do cache, com "Abrir" (programa do sistema), "Baixar" e Esc; erros com os textos do web.
  - **Aceite:** um PDF de várias páginas abre e navega.
  - **Ref.:** doc 04 §3.3; K `feature/chat` `VisualizadorPdf.kt`; W `components/VisualizadorPdf.vue`.

- [ ] **FC-421 · Duração e onda do áudio** (ANX-10, ANX-11) — P2 · F3 · `conversa-midia`, `conversa-dados` · depende de: FC-405, FC-406
  - **Fazer:** mandar `duracao` e `intensidade` no `PUT /anexo` da gravação; ler nos conteúdos; duração antes de tocar e onda (`Waveform`) sem baixar.
  - **Aceite:** o áudio do desktop aparece no web com a onda; teste do cálculo da intensidade.
  - **Ref.:** K `core/model` `DadosAudio.kt` (+ teste); K `core/data` `MedidorAudio.kt`; W `utils/dadosAudio.ts`.

- [ ] **FC-425 · Áudios em sequência** (ANX-19) — P3 · F3 · `conversa-midia`, `app/` · depende de: FC-405
  - **Fazer:** o áudio que termina toca o próximo da mesma mensagem ou o primeiro da mensagem de baixo.
  - **Aceite:** teste portado de `AudiosEmSequenciaTest.kt`.
  - **Ref.:** K `core/model` `AudiosEmSequencia.kt`.

- [ ] **FC-413 · HTML isolado** (ANX-07) — P3 · F3 · `app/` · depende de: FC-403
  - **Fazer:** abrir no navegador padrão a partir de um arquivo temporário (ou num WebView isolado, sem ponte, sem token e sem cookies).
  - **Aceite:** um `.html` anexado abre fora do app; nenhum token vai junto.
  - **Ref.:** Desktop (doc 03 §7.12); W `components/VisualizadorHtml.vue`.

- [ ] **FC-414 · Rede tarifada** (MSG-18) — P3 · F3 · `conversa-dados`, `app/` · depende de: FC-404
  - **Fazer:** opção manual "baixar mídia só ao clicar" ("Clique para abrir"/"Clique para carregar"); detectar rede tarifada é opcional.
  - **Aceite:** com a opção ligada, imagens não baixam até o clique.
  - **Ref.:** Desktop (doc 03 §7.10); K `core/data` `rede/EconomiaDados.kt`.

- [ ] **FC-420 · Zoom no ponto do ponteiro** (ANX-04) — P3 · F3 · `app/` · depende de: FC-404; IR-12
  - **Fazer:** a roda (e a pinça do *touchpad*) amplia em torno do ponteiro, como o web.
  - **Aceite:** o ponto sob o ponteiro não se move ao ampliar.
  - **Ref.:** K FC-420; K `feature/chat` `ZoomImagemTest.kt`.

- [ ] **FC-426 · Câmera: foto ou vídeo com prévia e legenda** (ANX-20, ENV-21) — P3 · F3 · `app/`, `conversa-midia` · depende de: FC-400; IR-08
  - **Fazer:** "+" › Câmera (`CameraView` do Iron): foto (pronto) ou vídeo com áudio (IR-08); prévia com "Adicione uma legenda...", "Refazer" e "Enviar", que manda na hora [arquivo, legenda]; câmera só por ação explícita.
  - **Aceite:** foto tirada no desktop chega no web com a legenda depois.
  - **Ref.:** K `feature/chat` `CameraDoCampo.kt`; W `components/CameraModal.vue`.

- [ ] **FC-427 · Visualizador do Office** (ANX-16) — P3 · F3 · `app/` · depende de: FC-403
  - **Fazer:** "Abrir" em `.docx`, `.xlsx`, `.pptx`: o `DocViewer` do Iron cobre planilhas e o texto de DOCX/ODT, não PPTX; o resto abre no programa do sistema.
  - **Aceite:** uma planilha abre no app; um `.pptx` abre no programa do sistema.
  - **Ref.:** doc 03 ANX-16; doc 04 §3.3; W `components/VisualizadorOffice.vue`.

## Bloco G — Ações sobre mensagens (F4)

> Iron da F4: IR-13, IR-14 (doc 07 §7); IR-03 e IR-06 já da F2.

- [ ] **FC-500 · Menu de ações** (ENV-20, GER-05) — P0 · F4 · `app/` · depende de: FC-303
  - **Fazer:** clique direito = menu completo (reações rápidas 👍 ❤️ 😂 😮 😢 👏 🔥 + "Mais emojis"; Responder, Responder no privado, Encaminhar, Copiar, Ocultar); **Ctrl + clique direito = só a barra de reações**, centrada no ponto; botão de ações (seta) no *hover*, à esquerda das minhas e à direita das outras; fecha com clique fora, Esc e rolagem; sem menu para chamada, oculta e mensagem sem id real; sem "Encaminhar" em votação (FC-518); menu nativo só nos campos de texto.
  - **Aceite:** teste sem janela dos itens por tipo de mensagem; abrir pelo teclado (Shift+F10) também.
  - **Ref.:** Desktop (doc 03 §7.4); W `components/MensagemAcoes.vue`, `MessageBubble.vue`; K `feature/chat` `AcoesMensagem.kt` (+ teste).

- [ ] **FC-501 · Reações** (ENV-17) — P0 · F4 · `conversa-dados`, `app/` · depende de: FC-500
  - **Fazer:** `PUT /mensagem/reacao {mensagem_id, emoji}` otimista → `{acao:"add"|"remove"}`; WS 7; chips com contagem e destaque se eu reagi; *tooltip* com foto, nome e hora; no máximo **5 emojis por pessoa** ("Você já reagiu com 5 emojis nesta mensagem.", conferido antes); 5 chips + "+N"; emoji ≤ 10 *code points*.
  - **Aceite:** testes portados de `ReacoesTest.kt`; reagir no desktop aparece no web.
  - **Ref.:** K `core/model` `Reacoes.kt`; Desktop (doc 03 §7.4).

- [ ] **FC-502 · Responder** (ENV-06) — P0 · F4 · `conversa-dados`, `app/` · depende de: FC-500, FC-307
  - **Fazer:** barra acima do campo; `mensagem_referencia {tipo:1, origem_mensagem_id}` (`origem_mensagem_id` = a mensagem respondida, §10.3); a otimista já mostra a citação.
  - **Aceite:** responder no desktop aparece citado no web.
  - **Ref.:** W `utils/messageReferences.ts`; K `feature/chat` `ChatViewModel.kt`.

- [ ] **FC-503 · Ocultar** (ENV-18) — P0 · F4 · `conversa-dados`, `app/` · depende de: FC-500
  - **Fazer:** confirmação com os textos exatos do web (foco em "Cancelar"); `DELETE /mensagem?id=` → com `excluida_em` (oculta) ou sem (agendada, que some) → "Cancelar mensagem agendada" nesse caso.
  - **Aceite:** ocultar no desktop vira "Mensagem oculta" no web.
  - **Ref.:** K FC-503; W `components/DialogoConfirmacao.vue`.

- [ ] **FC-504 · Citação recursiva** (MSG-19) — P1 · F4 · `conversa-modelo`, `app/` · depende de: FC-502
  - **Fazer:** até 5 níveis; "Encaminhado de <nome>"; não repetir conteúdos (`semCopiasDaReferencia`).
  - **Aceite:** testes portados.
  - **Ref.:** W `utils/messageReferences.ts`.

- [ ] **FC-505 · Ir para a mensagem** (MSG-06) — P1 · F4 · `conversa-dados`, `app/` · depende de: FC-301; IR-01
  - **Fazer:** contexto 30/30 (senão 120/120), centralizar e destacar; erro "Não foi possível localizar esta mensagem no contexto da conversa.".
  - **Aceite:** clicar numa citação antiga leva à mensagem destacada.
  - **Ref.:** K FC-505.

- [ ] **FC-506 · Encaminhar** (ENV-08) — P1 · F4 · `app/`, `conversa-dados` · depende de: FC-500; S28
  - **Fazer:** "Encaminhar mensagem" com busca (conversas + contatos sem direta); `tipo:2`; conteúdos reordenados 1..n; conferir a permissão de uso (S28: encaminhar dribla no servidor).
  - **Aceite:** encaminhar uma imagem chega no web como encaminhada.
  - **Ref.:** K `feature/chat` `Encaminhar.kt` (+ teste).

- [ ] **FC-507 · Copiar** (ENV-19) — P1 · F4 · `app/` · depende de: FC-500; IR-03, IR-04
  - **Fazer:** texto (com seleção parcial, IR-03) e imagem como PNG (IR-04); o que se copia depende de onde foi o clique.
  - **Aceite:** colar no Bloco de Notas e no Paint traz o texto e a imagem.
  - **Ref.:** Desktop (doc 03 §7.4); FMX #49.

- [ ] **FC-508 · Menções** (ENV-05, MSG-12) — P1 · F4 · `conversa-modelo`, `app/` · depende de: FC-307; IR-03, IR-06
  - **Fazer:** "@" abre até 6 contatos (↑/↓, Enter/Tab, Esc), ancorados no cursor (IR-06); `@[Nome](id)` no envio; `@Nome` destacado com cartão no *hover* e clique que abre a direta (IR-03).
  - **Aceite:** testes portados de `mencoesTexto.ts`.
  - **Ref.:** W `utils/mencoesTexto.ts`, `components/MencaoLink.vue`; K `core/model` `Mencoes.kt` (+ teste).

- [ ] **FC-509 · Figurinhas (bolha e seletor)** (ENV-04) — P1 · F4 · `app/` · depende de: FC-417; IR-14
  - **Fazer:** tipo 7 `pacote/nome`; bolha de 160 px; seletor; animar só enquanto visível (parado não gasta); respeitar "reduzir animações".
  - **Aceite:** mandar uma figurinha do desktop anima no web.
  - **Ref.:** K `feature/chat` `Figurinhas.kt`; W `components/BolhaFigurinha.vue`, `FigurinhaLottie.vue`.

- [ ] **FC-417 · Pacote Noto do web** (ENV-04) — P1 · F4 · `app/assets/`, `conversa-modelo` · depende de: —; IR-14; S5
  - **Fazer:** embutir as 55 figurinhas do web (`public/figurinhas/noto/`, ids `noto/<nome>`), com o crédito "Animated Noto Emoji © Google, CC BY 4.0"; seletor só com elas; os pacotes antigos só para desenhar mensagens antigas (a conferir se o desktop precisa deles); conferir cada uma no `Lottie` do Iron (IR-14). No Android foi P0 porque quebrou o que existia; aqui nasce certo.
  - **Aceite:** as 55 abrem no `Lottie`; uma figurinha do web aparece animada no desktop e vice-versa.
  - **Ref.:** doc 02 §4.2; K `core/model` `Figurinhas.kt` (+ teste); W `utils/figurinhasNoto.ts`.

- [ ] **FC-510 · Código e Markdown** (MSG-15) — P1 · F4 · `conversa-modelo`, `app/` · depende de: FC-303; IR-03
  - **Fazer:** porte de `codeBlocks.ts` com testes; cabeçalho com a linguagem, "Copiar"/"Copiado!", destaque de sintaxe, "Expandir código"/"Recolher código"; Markdown renderizado (`Markdown` do Iron com altura automática, IR-03).
  - **Aceite:** testes portados; um bloco de código do web aparece com o realce.
  - **Ref.:** W `utils/codeBlocks.ts`, `composables/useMarkdown.ts`; K `feature/chat` `BlocoCodigo.kt`; K `core/model` `DestaqueCodigo.kt`.

- [ ] **FC-516 · Bolha de votação** (MSG-20) — P1 · F4 · `conversa-dados`, `app/` · depende de: FC-315
  - **Fazer:** `GET /enquete?id=` com cache e leituras simultâneas juntadas; única/múltipla; contagem, barra e votantes; votar com a lista completa (`POST /enquete/votar`); WS 62 relê só se carregada; data final, "Encerrar votação", "🔒 Votação encerrada", 🏆; votação oculta revelada como resumo.
  - **Aceite:** votar no desktop atualiza o web; testes portados de `EnquetesTest.kt`.
  - **Ref.:** K `core/model` `Enquetes.kt`; K `core/data` `enquetes/EnquetesRepositorio.kt`; W `components/BolhaEnquete.vue`, `stores/enquetes.ts`, `utils/prazoEnquete.ts`.

- [ ] **FC-517 · Criar votação** (ENV-22) — P1 · F4 · `app/` · depende de: FC-516
  - **Fazer:** "+" › "Votação" (só grupo): pergunta (≤ 300), 2–12 opções (≤ 200), "Permitir várias escolhas", data final opcional; `PUT /enquete`; erro do servidor à mostra.
  - **Aceite:** votação criada no desktop aparece no web.
  - **Ref.:** K `feature/chat` `NovaVotacao.kt`; W `components/EnqueteModal.vue`.

- [ ] **FC-518 · Esconder "Encaminhar" em votação** — P1 · F4 · `app/` · depende de: FC-500
  - **Fazer:** o servidor recusa tipo 8 em `PUT /mensagem` (400).
  - **Aceite:** o item não aparece no menu de uma votação.
  - **Ref.:** K FC-518.

- [ ] **FC-519 · Rascunho por conversa** (ENV-23) — P1 · F4 · `conversa-dados` (`RascunhosRepositorio`), `conversa-banco` · depende de: FC-110, FC-307
  - **Fazer:** texto com menções, anexos e resposta pendente no banco local por conversa; restaurar ao abrir; apagar ao enviar e no "Sair da conta" (W2).
  - **Aceite:** trocar de conversa e voltar mantém o rascunho; sair da conta apaga.
  - **Ref.:** K `core/data` `rascunhos/RascunhosRepositorio.kt` (+ teste); W `services/rascunhos.ts`; FMX #48.

- [ ] **FC-521 · Confirmação de leitura** (ENV-24, MSG-21) — P1 · F4 · `conversa-dados`, `app/` · depende de: FC-500; S25, S27
  - **Fazer:** pedir pelo "+" › "Confirmar leitura" (com a lista "Quem precisa confirmar" em grupo); na bolha, "Confirmar leitura" → "Leitura confirmada" (`POST /mensagem/confirmar`); quem enviou vê "Aguardando confirmação"/"Confirmada por N de T"; WS 8 e 65; o 403 com a mensagem do web.
  - **Aceite:** pedir no desktop e confirmar no web muda a bolha do desktop.
  - **Ref.:** K `core/model` `Confirmacao.kt` (+ teste); W `components/ConfirmacaoLeituraModal.vue`.

- [ ] **FC-522 · Criar postagem** (ENV-26) — P1 · F4 · `app/` · depende de: FC-317
  - **Fazer:** "+" › "Postagem" (só grupo), faixa "Postagem: as respostas ficam embaixo dela" com "Título (opcional)" (≤ 150) e "Não postar"; a próxima mensagem vira a postagem.
  - **Aceite:** postagem criada no desktop aparece no web com respostas.
  - **Ref.:** K FC-522.

- [ ] **FC-811 · Resumo da conversa por IA** (CON-14) — P2 · F4 · `conversa-dados`, `app/` · depende de: FC-419; S21
  - **Fazer:** "Resumir conversa" (só com `recursos.ia`); períodos "Últimas 24 horas", "7 dias", "30 dias", "Últimas 400 mensagens"; `POST /conversa/resumo` e `GET /conversa/resumo?id=` a cada 2 s; assuntos, pendências e "Ver na conversa"; último resumo por conversa no banco, apagado no "Sair da conta" (W2). (O doc 07 §7 põe "resumos" na F4; entendido como este item.)
  - **Aceite:** com um servidor de IA, resumir e ir à mensagem (a conferir: depende de servidor de IA).
  - **Ref.:** K `core/data` `ia/ResumosRepositorio.kt`; K `feature/chat` `ResumoConversa.kt`; W `components/ResumoConversaModal.vue`, `services/resumosSalvos.ts`.

- [ ] **FC-512 · Responder no privado** (ENV-07) — P2 · F4 · `app/` · depende de: FC-502, FC-210
  - **Fazer:** só em grupo e em mensagem de outro: abre a direta com a citação.
  - **Aceite:** a citação chega na direta no web.
  - **Ref.:** K FC-512.

- [ ] **FC-513 · Detalhe do status** (MSG-09) — P2 · F4 · `app/` · depende de: FC-309
  - **Fazer:** *hover* de 300 ms no ✓ (e clique): direta "Enviada/Recebida/Visualizada/Ouvida/Oculta/Aguardando"; grupo "Visualizada por (N)"…; `GET /mensagem/status/detalhe?id=` (aqui são **datas**).
  - **Aceite:** teste do mapeamento; *hover* abre o detalhe.
  - **Ref.:** W `components/DetalheStatusMensagem.vue`; K `feature/chat` `StatusEAgendamento.kt`.

- [ ] **FC-514 · Agendar e cancelar agendada** (ENV-13, ENV-14, MSG-17) — P2 · F4 · `conversa-modelo`, `app/` · depende de: FC-307
  - **Fazer:** "Agendar mensagem" (padrão amanhã 08:00; entre 5 min e 1 ano; `visivel_em` em ISO UTC); a agendada fica fora do chat até a hora; relógio com o número ao lado do microfone abre "Mensagens agendadas" com "Cancelar".
  - **Aceite:** testes portados de `AgendamentoTest.kt`; agendada sai na hora no web.
  - **Ref.:** K `core/model` `Agendamento.kt`.

- [ ] **FC-520 · Encaminhada de encaminhada** (MSG-19) — P2 · F4 · `conversa-modelo` · depende de: FC-504
  - **Fazer:** na citação aninhada, não repetir o que a citação de baixo já mostra.
  - **Aceite:** teste portado.
  - **Ref.:** K FC-520.

- [ ] **FC-525 · Pedir confirmação depois do envio** (ENV-27) — P2 · F4 · `app/` · depende de: FC-521
  - **Fazer:** "Pedir confirmação de leitura" no menu (minha mensagem salva, não oculta, até 24 h); em grupo, o modal; `POST /mensagem/pedir-confirmacao`; erro "Não foi possível pedir a confirmação".
  - **Aceite:** pedir no desktop gera a atividade no web.
  - **Ref.:** K FC-525.

- [ ] **FC-527 · Selecionar mensagens e pôr na pasta** (ENV-29) — P2 · F4 · `app/` · depende de: FC-223
  - **Fazer:** "Selecionar" no menu (e clique direito na seleção, `d244fc8`); barra "N selecionadas" com "Pôr na pasta" e "×"; só ids > 0; `PUT /pasta/mensagens` (até 500).
  - **Aceite:** três mensagens selecionadas aparecem na pasta no web.
  - **Ref.:** W `composables/useSelecaoMensagens.ts`; K FC-527.

- [ ] **FC-418 · Seletor de emojis como o do web** (ENV-03, ENV-17) — P2 · F4 · `app/` · depende de: FC-500; IR-13
  - **Fazer:** sem tons de pele, bandeiras nem FE0F sobrando (a reação não pode se dividir da do web); "Pesquisar emoji", categorias e "Recentes" (até 32); conferir a lista do `EmojiPicker` do Iron com a do web (`public/emojis/`).
  - **Aceite:** reagir com o mesmo emoji no web e no desktop soma no mesmo chip.
  - **Ref.:** W `composables/useEmojis.ts`; K `core/ui` `SeletorEmojis.kt`; K `core/model` `Emojis.kt`.

- [ ] **FC-515 · Extras do campo** (ENV-02, ENV-09, ENV-10) — P3 · F4 · `app/`, `conversa-modelo` · depende de: FC-307, FC-412
  - **Fazer:** atalhos `:)` → 🙂 (fora de código); janela "Inserir código" (seletor de linguagens do web, Ctrl+Enter envia, Esc = Cancelar).
  - **Aceite:** testes portados de `emojiAtalhos.ts`.
  - **Ref.:** W `utils/emojiAtalhos.ts`, `components/CodigoModal.vue`; K `feature/chat` `InserirCodigo.kt`.

- [ ] **FC-523 · Sugestão de texto da IA** (ENV-25) — P3 · F4 · `conversa-dados`, `app/` · depende de: FC-419
  - **Fazer:** `POST /ia/sugestao` depois de 600 ms parado, com ≥ 3 caracteres e o cursor no fim; Tab aceita (como o web no computador); chave "Sugerir a continuação ao digitar" na Privacidade.
  - **Aceite:** com um servidor de IA, a sugestão aparece e o Tab aceita (a conferir: depende de servidor de IA).
  - **Ref.:** W `composables/useSugestaoIa.ts`; K `feature/chat` `SugestaoIa.kt`.

- [ ] **FC-526 · Código como peça no campo** (ENV-28) — P3 · F4 · `app/` · depende de: FC-416
  - **Fazer:** "Inserir na mensagem" na janela de código: no campo simplificado, o bloco cercado entra como texto no cursor; no completo, a peça com prévia.
  - **Aceite:** o bloco chega no web como código.
  - **Ref.:** K FC-526.

- [ ] **FC-529 · Tabelas CSV e TSV** (MSG-26) — P3 · F4 · `conversa-modelo`, `app/` · depende de: FC-510
  - **Fazer:** porte de `tabelaCsv.ts` com os testes; a tabela como terceiro visual do bloco de código ("Visualizar", rolagem horizontal, "Copiar" com os dados originais; `DataGrid` ou tabela do `Markdown`); colar tabela abre "Inserir código" já com a linguagem.
  - **Aceite:** testes portados de `TabelaCsvTest.kt`.
  - **Ref.:** W `utils/tabelaCsv.ts`; K `core/model` `TabelaCsv.kt`.

## Bloco H — Notificações e Windows (F5)

> Iron da F5: IR-17, IR-19, IR-20, IR-21 (doc 07 §7). A instância única (IR-16) já veio no FC-115 e a regra D14 no FC-609.

- [ ] **FC-603 · Toast de mensagem** (NOT-01, NOT-02) — P0 · F5 · `app/`, `conversa-dados` · depende de: FC-113, FC-115, FC-613; IR-23; S3, S47
  - **Fazer:** toast do Iron (`Notification`), **um por conversa** (substitui pelo id), título = nome completo do remetente (ou "Nova mensagem"), corpo = resumo do web por tipo ("Imagem", "Gravação de áudio", "Áudio", "Figurinha", "Votação", "Arquivo", `@Nome`, `Código (linguagem)`), avatar, `HH:mm`; quem notifica: não minhas, não da conversa aberta com a janela focada, não arquivadas; o conteúdo vem do `GET /mensagens` depois do `/mensagens/novas` (o WS 2 não diz a conversa); chave por `mensagem_id`, para o WS 2 repetido não repetir; clique abre a conversa recarregando (FC-314). Teste herdado do FMX FC-600: AUMID, "não perturbe" e tela cheia.
  - **Aceite:** com o web mandando três mensagens em duas conversas, dois toasts e um som; com a conversa aberta e focada, nenhum; com o "não perturbe" do Windows, o toast vai em silêncio para a Central (comportamento registrado).
  - **Ref.:** doc 07 D15; Desktop (doc 03 §7.8); W `stores/chat.ts`, `utils/sound.ts`; K `app` `notificacoes/NotificadorMensagens.kt`; FMX #42, #76.

- [ ] **FC-604 · Ações no toast: "Responder" e "Marcar como lida"** (NOT-02) — P1 · F5 · `app/`, `conversa-dados` · depende de: FC-603; IR-19
  - **Fazer:** "Marcar como lida" (`POST /mensagem/visualizar` das não lidas) e "Responder" com o texto digitado no toast (IR-19; contorno: ações sem texto, "Responder" abre a conversa); a resposta passa pela fila de envio (FC-307).
  - **Aceite:** responder pelo toast chega no web; "Marcar como lida" zera o contador nos dois lados.
  - **Ref.:** doc 09 IR-19; K `app` `notificacoes/AcoesNotificacaoReceiver.kt`.

- [ ] **FC-605 · Fechar o toast** (NOT-03) — P1 · F5 · `app/` · depende de: FC-603; S43
  - **Fazer:** ao zerar o contador da conversa (inclusive pela leitura em outro aparelho, percebida ao recarregar `/conversas`: S43), ao arquivar e ao abrir a conversa.
  - **Aceite:** ler no web apaga o toast do desktop no próximo recarregamento (≤ 2 min ou ao focar).
  - **Ref.:** Desktop (doc 03 §7.8); doc 08 S43.

- [ ] **FC-613 · Sons** (WIN-06, NOT-01) — P1 · F5 · `conversa-midia`, `app/assets/` · depende de: FC-103
  - **Fazer:** os arquivos do web como recursos (`notification.mp3`, `toque.mp3`, `chamando.mp3`, `aguardando.mp3`); um som por lote; mudo global (por conversa: a conferir no web); dispositivo de saída (`AudioOutput`); o toast vai em silêncio (o som é do app).
  - **Aceite:** um lote de três mensagens toca uma vez; com o mudo, nenhuma.
  - **Ref.:** W `utils/sound.ts`, `public/*.mp3`; FMX FC-605.

- [ ] **FC-616 · Barra de tarefas: contador e piscar** (WIN-11, WIN-15) — P1 · F5 · `app/`, `conversa-sistema` · depende de: FC-204; IR-20
  - **Fazer:** contador (`Taskbar` do Iron), sem as arquivadas, com descrição acessível ("3 mensagens não lidas"); piscar em mensagem nova com a janela sem foco e contínuo em chamada recebida (IR-20; contorno: `FlashWindowEx` pelo `hwnd`); o mesmo contador na bandeja (FC-227).
  - **Aceite:** o contador bate com a soma da lista; ao focar, para de piscar.
  - **Ref.:** doc 04 §3.5; FMX #41; FMX FC-608.

- [ ] **FC-615 · Iniciar com o Windows** (WIN-08) — P1 · F5 · `conversa-sistema`, `app/` · depende de: FC-227; IR-21
  - **Fazer:** opção nas Configurações › Inicialização (padrão ligado no instalador), abrindo minimizado na bandeja (`--minimizado`); IR-21 (contorno: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).
  - **Aceite:** reiniciar o Windows com a opção ligada deixa o app na bandeja, sem janela.
  - **Ref.:** doc 09 IR-21; FMX FC-607.

- [ ] **FC-617 · Protocolo `conversa://` e entrada externa** (CON-12, WIN-28) — P1 · F5 · `conversa-sistema`, `app/` · depende de: FC-115, FC-314; IR-16, IR-17
  - **Fazer:** registrar `conversa://` em `HKCU\Software\Classes` (IR-17; também no instalador); `conversa://conversa/<id>?mensagem=<id>` chega à instância aberta (IR-16) e abre a conversa; argumentos validados (só ids numéricos).
  - **Aceite:** `start conversa://conversa/12?mensagem=345` com o app aberto abre a conversa na mensagem; com o app fechado, abre e vai à mensagem.
  - **Ref.:** doc 07 §4; doc 09 IR-16, IR-17; FMX FC-610.

- [ ] **FC-610 · Notificação de resposta a postagem** (NOT-02) — P1 · F5 · `app/` · depende de: FC-603, FC-316
  - **Fazer:** WS 64 → "<nome> respondeu a uma postagem", exceto com a conversa aberta, arquivada ou resposta minha.
  - **Aceite:** responder a uma postagem no web gera o toast no desktop.
  - **Ref.:** K FC-610.

- [ ] **FC-614 · "Não perturbe"** (WIN-07) — P2 · F5 · `conversa-dados`, `conversa-sistema`, `app/` · depende de: FC-603, FC-116, FC-227; IR-18
  - **Fazer:** modo do app com prazo no menu da bandeja; respeitar o "não incomodar", a apresentação e a tela cheia do Windows (`SHQueryUserNotificationState`, pela IR-18 ou o contorno): sem toast nem som de mensagem; chamadas configuráveis (tocar ou só piscar).
  - **Aceite:** com o modo ligado, nenhuma mensagem toca; ao acabar o prazo, volta sozinho.
  - **Ref.:** doc 07 D15; FMX FC-606.

## Bloco I — Chamadas (F6)

> Antes da F6: ADR 0004 decidido (FC-119). Iron da F6: IR-25 (P0 para esta fase); IR-24 só se a reserva do ADR 0004 for usada. Em qualquer opção, o gerenciador, o toque, a chamada recebida, a bandeja, os atalhos, o ocupado, as pendentes e o histórico ficam em Rust/Iron (doc 07 §6). **Avisar o responsável antes de cada teste com outra conta: toca como chamada real.**

- [ ] **FC-700 · `GerenciadorChamadas`** — P0 · F6 · `conversa-chamada` · depende de: FC-112, FC-113; S11
  - **Fazer:** porte do Kotlin: fases `Inativo`, `Chamando`, `Recebendo`, `Conectando`, `Ativa`, `Encerrando`; um `watch::Sender<EstadoChamada>` como única fonte (participantes, mídia local, microfone, câmera, `ativa_desde`, pedido de vídeo, chat, modo de exibição, tela, ponteiros); dono único da chamada e da mídia (*trait* `MidiaChamada`); geração conferida na volta de cada chamada de rede; `encerrar()` idempotente (`DELETE` WHIP/WHEP → mídia → toque → toasts → janelas → estado); fonte única dos eventos 51–57.
  - **Aceite:** testes de **todas** as transições, inclusive eventos fora de ordem e repetidos, com relógio controlado, portados de `GerenciadorChamadasTest.kt`.
  - **Ref.:** doc 07 §3.6, D17; K `feature/chamada` `GerenciadorChamadas.kt`, `EstadoChamada.kt`; W `stores/call.ts`; FMX #7, #8, #30, #32, #61, #62.

- [ ] **FC-702 · ICE/TURN** — P0 · F6 · `conversa-webrtc` · depende de: FC-119, FC-108; S41
  - **Fazer:** `GET /api/ice` (camelCase) **antes de cada** PC; `urls` em lista (ou texto); a `iceTransportPolicy` que vier (`relay` quando o servidor força o TURN); coleta única até 5 s ou 1 s depois do primeiro candidato do TURN, sem *trickle*.
  - **Aceite:** chamada entre redes diferentes com áudio nos dois lados; tempo da oferta medido (no Kotlin caiu de 5,3 s para 1,3 s).
  - **Ref.:** doc 07 §3.7; K `core/webrtc` `FabricaWebRtc.kt` (`EsperaColeta`, + `EsperaColetaTest.kt`); W `stores/call.ts`; FMX #12.

- [ ] **FC-703 · WHIP/WHEP** — P0 · F6 · `conversa-webrtc` · depende de: FC-702; S4, S48
  - **Fazer:** publicar em `<base>/webrtc/call-<chamada>-u-<eu>/whip`, assistir `…-u-<outro>/whep` (sem Bearer); ler o `Location` e `DELETE` ao sair; WHEP 404 → vídeo 40 × 1 s, áudio 12 × 0,8 s; assinante registrado **antes** do `setRemoteDescription`; uma *factory* por processo; trava só para estado, nunca durante a rede; ICE `failed` → refazer o PC daquele participante; nunca publicar duas vezes da mesma instância.
  - **Aceite:** testes do cliente WHIP/WHEP com servidor falso, portados de `WhipWhepTest.kt`; derrubar a rede 10 s numa chamada → volta sozinha.
  - **Ref.:** K `core/webrtc` `ClienteWhipWhep.kt`, `MidiaWebRtc.kt`; FMX #31.

- [ ] **FC-704 · Mídia correta (codec gravável e áudio limpo)** — P0 · F6 · `conversa-webrtc` · depende de: FC-703
  - **Fazer:** preferência de codec **H264 → VP9** (o MediaMTX não grava VP8) e Opus (32/64/128 kbps, FC-807); áudio pelo ADM (WASAPI) com cancelamento de eco, supressão de ruído e ganho automático ligados; binário da libwebrtc com versão e SHA-256 fixos; licenças no `cargo deny`.
  - **Aceite:** a gravação aparece no MediaMTX; sem eco com alto-falante (matriz FC-955).
  - **Ref.:** doc 07 §3.7; K `core/webrtc` `SdpOpus.kt` (+ teste); FMX #13, #14, #35–#38, #63–#65.

- [ ] **FC-705 · Iniciar** (CHA-01) — P0 · F6 · `conversa-chamada`, `app/` · depende de: FC-700, FC-703
  - **Fazer:** "Chamada de voz"/"Chamada de vídeo" no cabeçalho; `PUT /chamada/iniciar {tipo, usuarios:[{id}] (incluindo eu), conversa_id}` com o `tipo` como o web manda; membros por `/conversa/usuarios`; `chamando.mp3` em loop; "Já existe uma chamada em andamento"; desfazer em erro; câmera só se a pessoa escolheu vídeo; sem chamada para bot; 45 s sem atender → cancelar.
  - **Aceite:** ligar do desktop para o web toca no web e conecta ao atender.
  - **Ref.:** K `feature/chamada` `Ligar.kt` (+ `LigarViewModelTest.kt`); W `stores/call.ts`.

- [ ] **FC-706 · Chamada recebida** (CHA-03, NOT-05) — P0 · F6 · `conversa-chamada`, `app/` · depende de: FC-700, FC-613, FC-616; IR-19, IR-20; S44
  - **Fazer:** WS 51 → `GET /chamada/dados?id=`; **janela própria no topo** sem roubar o teclado ("<nome> está ligando...", "Vídeo + Áudio"/"Somente Áudio", botões grandes) + toast; `toque.mp3` em loop que **só para** ao atender, recusar ou encerrar; piscar (IR-20); "×" só esconde; **toca 45 s** e então recusa com `nao_atendeu` (escolha E1 do doc 07 §11, contorno da S44: o celular e o web, com 30 s, decidem primeiro); com o usuário longe (sessão bloqueada, parado há mais de 10 min, socket fechado pela D14), **não toca nem recusa**.
  - **Aceite:** ligar do web toca no desktop com a janela no topo; recusar para o toque no web e no celular; com um celular de teste tocando junto, o desktop não corta o toque dele antes dos 30 s do celular; com a sessão bloqueada, o desktop não recusa.
  - **Ref.:** doc 07 D15, §3.6; W `components/IncomingCallModal.vue`, `composables/useCallPopup.ts`; FMX #61.

- [ ] **FC-707 · Atender e recusar** (CHA-04, CHA-05) — P0 · F6 · `conversa-chamada` · depende de: FC-706
  - **Fazer:** `POST /chamada/entrar {id}`; *fallback* vídeo+áudio → só áudio → só recepção; "Atender só assistindo"; recusar = **um** `POST /chamada/recusar`.
  - **Aceite:** atender sem câmera entra só com áudio; teste do *fallback*.
  - **Ref.:** K `feature/chamada` `GerenciadorChamadas.kt`.

- [ ] **FC-708 · Ocupado** (CHA-06) — P0 · F6 · `conversa-chamada` · depende de: FC-700
  - **Fazer:** 51 durante outra chamada → `recusar {nao_atendeu:true}` sem tocar; 51 da chamada atual (participante novo) → só sincronizar; 51 repetido → ignorar.
  - **Aceite:** testes das três regras.
  - **Ref.:** doc 07 §3.6; FMX #32.

- [ ] **FC-709 · Atendida ou recusada em outro aparelho** (CHA-07) — P0 · F6 · `conversa-chamada` · depende de: FC-706; S48
  - **Fazer:** 53/54 com o meu id enquanto toca → parar e voltar a `Inativo`, sem REST e sem publicar.
  - **Aceite:** com a mesma conta no web e no desktop, atender no web para o toque do desktop.
  - **Ref.:** FMX #30.

- [ ] **FC-710 · Pendentes** (CHA-08) — P0 · F6 · `conversa-chamada` · depende de: FC-113, FC-706; S44
  - **Fazer:** `GET /chamadas/pendentes` (sem `usuarios`) ao conectar, ao reconectar, ao voltar da suspensão e no *polling* da regra D14; mais de 25 s → perdida **sem recusar** (o web recusa, `conversa-web/src/stores/call.ts:2071-2074`; o desktop não, para não cortar o toque do celular: escolha E1 do doc 07 §11, S44); senão, tocar (se o usuário estiver presente).
  - **Aceite:** ligar com o desktop suspenso e retomar em 10 s → toca; em 40 s → não toca, não manda `recusar` e aparece como perdida quando o servidor marcar.
  - **Ref.:** K `feature/chamada` `GerenciadorChamadas.kt` (`IDADE_MAXIMA_PENDENTE_MS`).

- [ ] **FC-711 · Cancelar e sair** (CHA-09) — P0 · F6 · `conversa-chamada`, `app/` · depende de: FC-705
  - **Fazer:** `POST /chamada/cancelar {id}` enquanto chama; `sair` na ativa; comandos únicos para a janela, a bandeja e os botões da miniatura da barra de tarefas.
  - **Aceite:** cancelar para o toque no web; sair pela miniatura encerra.
  - **Ref.:** K FC-711.

- [ ] **FC-712 · Eventos da chamada ativa** (CHA-10) — P0 · F6 · `conversa-chamada` · depende de: FC-703; S11
  - **Fazer:** 54 → assinar; 55 → tirar o participante e `GET /chamada/dados` → **sair se ninguém mais "Entrou"** (o servidor não manda o 52 nesse caso); 53 em 1:1 → encerrar; 52 → encerrar; sincronizar a cada 4 s.
  - **Aceite:** testes de cada evento; o outro sair numa 1:1 encerra no desktop.
  - **Ref.:** doc 01 §9.2; K `feature/chamada` `GerenciadorChamadas.kt`.

- [ ] **FC-713 · Áudio e dispositivos da chamada** (CHA-11, CHA-23, WIN-30) — P0 · F6 · `conversa-webrtc`, `conversa-midia` · depende de: FC-704, FC-818
  - **Fazer:** mudo por *flag* na trilha; saída escolhida; escolha de dispositivos lembrada; seguir o dispositivo de comunicação padrão; reagir a fone conectado/desconectado; parar o áudio de mensagem ao entrar; áudio remoto estável por participante, independente da janela.
  - **Aceite:** tirar o fone no meio da chamada passa para o alto-falante sem cair.
  - **Ref.:** doc 04 §3.6 (a libwebrtc usa os próprios dispositivos: alinhar no FC-119); FMX #96.

- [ ] **FC-714 · Controles da chamada** (CHA-11) — P0 · F6 · `app/` · depende de: FC-700; IR-25
  - **Fazer:** cabeçalho ("Chamando..."/"Em chamada"/"Encerrando...", duração `mm:ss`, tipo, pessoas); pílulas com estado — microfone, câmera e som **vermelhos quando desligados**; tela, chat e ponteiro **azuis quando ligados**; atalhos (ex.: Ctrl+Shift+M para o mudo, FC-819); acessível pelo teclado e pelo Narrador (FC-951).
  - **Aceite:** teste sem janela dos estados das pílulas; atender e desligar só pelo teclado.
  - **Ref.:** K `feature/chamada` `TelaChamada.kt` (+ teste); W `components/CallControlButton.vue`.

- [ ] **FC-715 · Histórico de chamadas** (CHA-22) — P0 · F6 · `conversa-dados`, `app/` · depende de: FC-110
  - **Fazer:** `GET /chamadas?participante=0&de=&ate=`; "Todas"/"Perdidas" (perdida = recebida em que eu não entrei); busca por contato; período; "Hoje"/"Ontem"/data; "Ligar novamente".
  - **Aceite:** testes portados de `HistoricoChamadasTest.kt`.
  - **Ref.:** K `core/model` `HistoricoChamadas.kt`; FMX #33.

- [ ] **FC-717 · Janela flutuante e "voltar para a chamada"** (CHA-13) — P1 · F6 · `app/` · depende de: FC-714
  - **Fazer:** form próprio sem borda, no topo (opcional), arrastável pelo cabeçalho e redimensionável (mínimo 320×240; posição inicial no canto superior direito da tela, 420×350); minimizar/expandir; faixa "voltar para a chamada" na janela principal; botões na miniatura da barra de tarefas (mudo, câmera, sair).
  - **Aceite:** arrastar a janela para outro monitor; fechar a principal para a bandeja não derruba a chamada.
  - **Ref.:** Desktop (doc 03 §7.6); W `CallWindow.vue`, `components/CallBar.vue`; K `feature/chamada` `BannerChamada.kt`.

- [ ] **FC-716 · Vídeo** (CHA-12, CHA-16) — P1 · F6 · `conversa-webrtc`, `app/` · depende de: FC-704, FC-714; IR-25
  - **Fazer:** câmera (360p/720p a 15/24 fps, FC-807) só por ação explícita; grade (1–4 colunas)/destaque/tela única; "Ativar vídeo" (`POST /chamada/video`); WS 56 → "Apenas assistir / Transmitir também" (15 s); trocar câmera; vídeo no controle leve da IR-25 (sem barra de *player*, espelho, `cover`/`contain`).
  - **Aceite:** subir de áudio para vídeo no meio da chamada; o web vê a câmera e a gravação tem vídeo.
  - **Ref.:** doc 09 IR-25; K `core/ui` `QuadroVideo.kt`.

- [ ] **FC-718 · Adicionar participante** (CHA-14) — P1 · F6 · `conversa-chamada`, `app/` · depende de: FC-700
  - **Fazer:** "Adicionar à chamada"; `PUT /chamada/usuario {chamada_id, usuario_id}` um por vez.
  - **Aceite:** o terceiro recebe a chamada no web.
  - **Ref.:** W `components/AddUserToCallModal.vue`; FMX FC-717.

- [ ] **FC-724 · "Chamar de novo" precisa tocar** (CHA-25) — P0 · F6 · `conversa-chamada` · depende de: FC-706
  - **Fazer:** um WS 51 de uma chamada que este aparelho já recusou ou perdeu → `GET /chamada/dados` e tocar se o meu status voltou a pendente, com `recusou_em` preenchido e a chamada em andamento; as encerradas pelo 52 nem consultam.
  - **Aceite:** os 3 testes do Kotlin portados; recusar no desktop e "Chamar de novo" no web toca de novo.
  - **Ref.:** doc 02 §4.3; K `feature/chamada` `GerenciadorChamadas.kt` (`chamadoDeNovo`).

- [ ] **FC-725 · Chat da chamada reaproveitado** (CHA-18, CHA-24) — P1 · F6 · `conversa-chamada`, `app/` · depende de: FC-719; S20
  - **Fazer:** abrir o `conversa_id` que vier no `PUT /chamada/chat` (pode ser a conversa de origem, sem WS 40); avisar no 403.
  - **Aceite:** ligação feita dentro do chat de outra ligação abre o chat certo.
  - **Ref.:** K FC-725.

- [ ] **FC-729 · Chamada já conectada enquanto toca** (CHA-27) — P2 · F6 · `conversa-chamada`, `conversa-webrtc` · depende de: FC-707; S48
  - **Fazer:** seguir o protocolo do web (doc 03 §5.10) com o mínimo: publicar o **áudio** antes do `entrar` (o Kotlin espera a publicação até 2 s), assinar mudo enquanto toca consumindo o áudio com volume zero (`30035bb`), a voz sai no clique; som de espera (`aguardando.mp3`, até 10 s) até o primeiro áudio do outro lado; **câmera nunca antes do clique**. O doc 07 §3.6 lista a pré-conexão entre as lições.
  - **Aceite:** com o web ligando, o som de espera do web ao atender no desktop fica perto do medido no Kotlin (1,24 s); a mesma conta no web e no desktop tocando juntos não derruba a publicação de quem atendeu.
  - **Ref.:** doc 02 §4.4; K FC-729; K `TODO.md` 6.5; W `stores/call.ts`.

- [ ] **FC-719 · Chat da chamada (painel simples)** (CHA-18) — P2 · F6 · `app/` · depende de: FC-714
  - **Fazer:** o grupo é criado no **primeiro clique no campo** (`PUT /chamada/chat {id}` → `{conversa_id}`) e abre o chat completo (FC-723); WS 57 `{acao:"chat"}`; Enter envia, Shift+Enter quebra.
  - **Aceite:** escrever no chat da chamada do desktop aparece no web.
  - **Ref.:** K `core/ui` `ChatDaChamada.kt`; W `components/ChatDaChamada.vue`.

- [ ] **FC-723 · Chat completo da chamada** (CHA-24) — P2 · F6 · `app/` · depende de: FC-719, FC-300
  - **Fazer:** com o grupo existente, o painel usa a própria tela de chat (lista e campo completos).
  - **Aceite:** mandar uma imagem no chat da chamada.
  - **Ref.:** K FC-723.

- [ ] **FC-720 · Indicador de fala** (CHA-19) — P2 · F6 · `conversa-webrtc`, `app/` · depende de: FC-716
  - **Fazer:** `DetectorDeFala` (nível > 0,02, segura 400 ms, anel verde) pelo `audioLevel` da libwebrtc.
  - **Aceite:** testes portados de `DetectorDeFalaTest.kt`.
  - **Ref.:** K `core/webrtc` `DetectorDeFala.kt`; W `composables/useFalaChamada.ts`; FMX #66.

- [ ] **FC-721 · Somente recepção** (CHA-21) — P2 · F6 · `conversa-chamada` · depende de: FC-707
  - **Fazer:** entrar sem dispositivos; "Ativar microfone"/"Ativar câmera" depois.
  - **Aceite:** entrar sem microfone ouve o outro lado.
  - **Ref.:** K FC-721.

- [ ] **FC-722 · Tela e ponteiro remotos** (CHA-17) — P2 · F6 · `app/` · depende de: FC-716; IR-25
  - **Fazer:** a tela compartilhada em destaque; ponteiros com nome e cor (`id % 5`); mandar o ponteiro pelo mouse (WS 57 `{acao:"ponteiro", alvo, x, y}`, relativos à imagem, no máximo a cada 40 ms).
  - **Aceite:** o ponteiro do desktop aparece na tela do web que compartilha.
  - **Ref.:** Desktop (doc 03 §7.12); K FC-722.

- [ ] **FC-726 · Convidados fora da chamada** (CHA-25) — P2 · F6 · `app/`, `conversa-chamada` · depende de: FC-724
  - **Fazer:** na grade, "Chamando..." e "Não atendeu" com "Chamar de novo" (`POST /chamada/chamar-novamente {chamada_id, usuario_id}`); WS 57 `{acao:"participantes"}` → reler `GET /chamada/dados`.
  - **Aceite:** chamar de novo pelo desktop toca no web.
  - **Ref.:** K FC-726.

- [ ] **FC-727 · Chat da ligação só leitura** (CHA-26, MSG-13, CHA-22) — P2 · F6 · `app/` · depende de: FC-305, FC-715
  - **Fazer:** "Ver chat da chamada"/"Esconder o chat da chamada" na bolha da ligação (`chat_chamada_id`) e no histórico (`conversa_chat_id`); "Ninguém escreveu no chat da chamada."; "Abrir o chat completo"; conteúdos como no chat.
  - **Aceite:** abrir o chat de uma ligação antiga pela bolha.
  - **Ref.:** K FC-727.

- [ ] **FC-731 · Vídeo e tela: conectando, escolhendo e vendo** (CHA-11, CHA-17, CHA-15) — P2 · F6 · `conversa-chamada`, `app/` · depende de: FC-716
  - **Fazer:** "Conectando o vídeo..." até o primeiro quadro; WS 57 `escolhendo` → "Ana está escolhendo a tela..." até `tela`, `ativa:false` ou a pessoa sair; ao ver a tela de alguém, mandar uma vez `{acao:"vendo", alvo}`.
  - **Aceite:** o web compartilha a tela; o desktop mostra "… está escolhendo a tela...", depois a tela, e o web mostra o desktop com ✓ em "Vendo sua tela:".
  - **Ref.:** K FC-731; K `feature/chamada` `EstadoChamada.kt`.

- [ ] **FC-902 · Compartilhar a tela por ação explícita** (CHA-02, CHA-15) — P2 · F6 · `conversa-webrtc`, `app/` · depende de: FC-716; IR-25; S4, S28
  - **Fazer:** seletor de monitor ou janela (`desktop_capturer` da libwebrtc) **só por clique**; indicador permanente e "Parar"; `escolhendo` ao abrir a escolha e `{acao:"tela"}` ao começar; "Vendo sua tela:" com quem já vê; prioridade Nitidez/Fluidez (FC-807); áudio do sistema opcional (a conferir na libwebrtc); iniciar chamada já com a tela (CHA-02).
  - **Aceite:** nenhuma captura sem o clique (teste do gerenciador); o web vê a tela e o ponteiro do web aparece no desktop.
  - **Ref.:** doc 07 §3.7; doc 04 §3.6; FMX #1; FMX FC-718.

- [ ] **FC-728 · Etapas ao ligar o vídeo** (CHA-16) — P3 · F6 · `app/` · depende de: FC-716
  - **Fazer:** "Abrindo a câmera...", "Enviando o vídeo...", "Recebendo o vídeo dos participantes..."; republicar sem derrubar o áudio.
  - **Aceite:** ligar o vídeo não corta o áudio (manual).
  - **Ref.:** K FC-728.

- [ ] **FC-730 · Vídeo da câmera inteiro** (CHA-11) — P3 · F6 · `app/` · depende de: FC-716; IR-25
  - **Fazer:** seguir o web (`object-contain`, sem corte) com o `fit = contain` da IR-25.
  - **Aceite:** uma câmera 4:3 aparece inteira num *tile* 16:9.
  - **Ref.:** K FC-730.

## Bloco J — Atividades, pesquisa, perfil, configurações (F7)

> Iron da F7: IR-15, IR-26 (doc 07 §7). A localização (FC-319, FC-528) é o "mapa" da F7.

- [ ] **FC-804 · Configurações** (CFG-01) — P1 · F7 · `app/` · depende de: FC-228
  - **Fazer:** janela ou painel (Ctrl+,) com as abas do doc 07 §4, em menus com sub-abas como o web (`f351190`): Perfil / Aparência / Notificações e sons / Chamadas e dispositivos / Inicialização / Servidor / Privacidade / Sistema* / Acessos* / Ramal SIP / Registro do app / Sobre (* só com a permissão); rótulos não selecionáveis.
    - **O aviso da regra D14** (FC-609, TODO 2.17), em "Notificações e sons": "Com o Conversa aberto e em uso neste computador, o celular não recebe notificações. Ao bloquear a sessão, suspender o computador ou ficar 10 minutos sem usá-lo, o celular volta a receber." O texto entra no `app/locales/pt-BR.json` com a aba (o catálogo não aceita texto que nenhuma tela usa).
  - **Aceite:** teste sem janela abrindo cada aba; as com permissão somem sem ela.
  - **Ref.:** K `feature/config` `ConfiguracoesTela.kt`, `SubTela.kt`; W `components/ProfileSettingsModal.vue`.

- [ ] **FC-800 · Atividades** (ATV-01, ATV-02, ATV-04, ATV-05) — P1 · F7 · `conversa-dados`, `app/` · depende de: FC-113; S26
  - **Fazer:** item "Atividades" com contador (`99+`) de **pendentes**; `GET /atividades?antes=&limite=30`; `GET /atividades/novas`; `POST /atividade/concluir`, `POST /atividades/reacoes-vistas`; tipo 5 (pedido de confirmação); WS 61; textos e selos do web; ir para a mensagem.
  - **Aceite:** uma menção no web aparece em Atividades e some ao ler no chat.
  - **Ref.:** K `core/data` `atividades/AtividadesRepositorio.kt` (+ teste); K `core/model` `Atividades.kt`; W `stores/atividades.ts`, `components/AtividadesPage.vue`.

- [ ] **FC-801 · Pesquisa em todos os chats** (PES-02) — P1 · F7 · `conversa-dados`, `app/` · depende de: FC-505; W1
  - **Fazer:** `GET /pesquisar?texto=&conversa=<id|0>`; resultados agrupados; termo destacado **escapando o texto** (o web tem o W1); ir para a mensagem (inclusive em outra conversa).
  - **Aceite:** pesquisar um termo dentro de uma mensagem com `<img onerror>` mostra o texto literal.
  - **Ref.:** K `feature/pesquisa` `PesquisaViewModel.kt` (+ teste); W `components/PesquisaAvancada.vue`, `utils/destacarTermos.ts`.

- [ ] **FC-524 · Pesquisa na conversa e destaque** (PES-01, MSG-06) — P2 · F7 · `app/`, `conversa-dados` · depende de: FC-801
  - **Fazer:** painel com "N resultados para “termo”"/"Nenhuma mensagem com “termo”", autor, quando e trecho destacado; inclui os chats das ligações feitas na conversa (selo "no chat da ligação": **não filtrar por `conversa_id`**, o erro do Android); ir à mensagem com a faixa de destaque.
  - **Aceite:** um termo escrito no chat de uma ligação aparece na pesquisa da conversa e abre a conversa certa.
  - **Ref.:** K `feature/chat` `PesquisaNaConversa.kt`; K FC-524.

- [ ] **FC-802 · Perfil** (AUT-06, AUT-07, AUT-08) — P1 · F7 · `conversa-dados`, `app/` · depende de: FC-400, FC-814
  - **Fazer:** nome/e-mail (`PATCH /usuario {id, …}`, só as chaves que mudaram); senha (`POST /alterar-senha {senha_atual, senha}`, mínimo 6; nada dela no registro); avatar (256×256 JPEG 85% → upload → `avatar_anexo_id`).
  - **Aceite:** trocar o avatar aparece no web; teste do *ViewModel*.
  - **Ref.:** K `core/data` `perfil/PerfilRepositorio.kt`; K `feature/config` `PerfilViewModel.kt` (+ teste); W `utils/imageResize.ts`.

- [ ] **FC-803 · Perfil de outro usuário** (AUT-10, AUT-11) — P1 · F7 · `app/` · depende de: FC-802
  - **Fazer:** foto, nome, "E-mail", "Telefone" ("Não informado"), "Usuário desde", "Ver anexos", "Ligar" (não para bot).
  - **Aceite:** abrir pelo avatar na direta.
  - **Ref.:** W `components/UserInfoModal.vue`; K `core/ui` `PerfilUsuario.kt`.

- [ ] **FC-806 · Permissões do Windows** (CFG-04, NOT-06) — P1 · F7 · `conversa-sistema`, `app/` · depende de: FC-804
  - **Fazer:** estado do acesso a microfone, câmera e notificações (Privacidade do Windows; como ler o "Permitir que aplicativos da área de trabalho…": a conferir) com botões que abrem `ms-settings:privacy-microphone`, `ms-settings:privacy-webcam` e `ms-settings:notifications`; aviso no momento do uso quando bloqueado (gravar, chamar, toast).
  - **Aceite:** com o microfone bloqueado no Windows, gravar mostra o aviso e o botão abre a página certa.
  - **Ref.:** Desktop (doc 03 §7.9); K `feature/config` `PermissoesTela.kt`; FMX FC-612.

- [ ] **FC-819 · Atalhos de teclado** (WIN-12) — P1 · F7 · `app/` · depende de: FC-228
  - **Fazer:** Ctrl+F (na conversa), Ctrl+Shift+F (todos), Ctrl+K/Ctrl+N (nova conversa), Ctrl+Shift+N (novo grupo), Alt+↑/↓ ou Ctrl+Tab (trocar de conversa), Ctrl+, (configurações), Esc (fechar), Ctrl+Shift+M (mudo na chamada); tabela no "Sobre". O web não tem atalhos globais: é melhoria (os do campo e dos painéis são paridade e estão nos itens deles).
  - **Aceite:** teste sem janela de cada atalho.
  - **Ref.:** Desktop (doc 03 §7.1); K `core/model` `Atalhos.kt`; FMX FC-807.

- [ ] **FC-813 · Acessos com as permissões de uso** (CFG-08) — P1 · F7 · `app/`, `conversa-dados` · depende de: FC-808, FC-814; S35
  - **Fazer:** as permissões de uso (`uso` no `GET /permissoes`) numa lista de pessoas que se abre, com os grupos e os nomes curtos do web (`localizacao` em "Enviar"; "Pessoas"); espaço usado, "Usuário desde" e selo "Bot" na lista; as próprias marcadas ficam travadas (inclui o FC-816 do Android).
  - **Aceite:** tirar uma permissão de uma conta de teste no desktop vale no web (restaurar depois pelo `psql`).
  - **Ref.:** K `feature/config` `AcessosTela.kt` (+ `AcessosViewModelTest.kt`); W `components/ConfiguracaoAcessos.vue`.

- [ ] **FC-805 · Tema** (CFG-02, WIN-13) — P2 · F7 · `app/` · depende de: FC-104; IR-15
  - **Fazer:** claro / escuro / seguir o Windows (IR-15; contorno: `AppsUseLightTheme` + `WM_SETTINGCHANGE`), em todas as janelas.
  - **Aceite:** trocar o tema do Windows com o app aberto troca o app.
  - **Ref.:** K `core/model` `Aparencia.kt` (+ teste); W `composables/useTheme.ts`.

- [ ] **FC-807 · Qualidade das chamadas** (CFG-06, CHA-20) — P2 · F7 · `conversa-modelo`, `app/` · depende de: FC-704
  - **Fazer:** as opções e os padrões de desktop do web: redução de ruído, eco e ganho (ligados); áudio 32/64/128 kbps (estéreo na próxima chamada); câmera 360p/720p/1080p (720p) e 15/24/30 fps (24); banda Automático/0,5/3 Mbps; tela Nitidez (até 15 fps)/Fluidez (até 30 fps); "Restaurar padrão"; valem na hora durante a chamada.
  - **Aceite:** teste do modelo; mudar o *bitrate* aparece no SDP (teste do `SdpOpus`).
  - **Ref.:** K `core/model` `ConfigChamada.kt`; K `feature/config` `QualidadeChamadas.kt`; W `composables/useConfigChamada.ts`; FMX FC-723.

- [ ] **FC-808 · Sistema e Acessos** (CFG-07, CFG-08, AUT-09) — P2 · F7 · `app/`, `conversa-dados` · depende de: FC-804, FC-814
  - **Fazer:** visíveis conforme `GET /usuario/permissoes`; `GET/PATCH /parametros`; `GET /permissoes`, `PUT/DELETE /permissao/usuario`; textos do web.
  - **Aceite:** com a conta administradora de teste, as duas abas aparecem e salvam.
  - **Ref.:** K `feature/config` `SistemaTela.kt`, `AcessosTela.kt`; W `components/ConfiguracaoSistema.vue`.

- [ ] **FC-809 · Anexos da conversa** (ANX-13) — P2 · F7 · `app/`, `conversa-dados` · depende de: FC-403
  - **Fazer:** `GET /anexos?conversa=&direcao=&tipos=&antes=&limite=60`; filtros, grade, paginação; também no painel do grupo.
  - **Aceite:** a grade bate com a do web.
  - **Ref.:** K `feature/chat` `AnexosDaConversaTela.kt` (+ testes); W `components/AnexosPage.vue`.

- [ ] **FC-810 · Privacidade** (CFG-09) — P2 · F7 · `app/` · depende de: FC-804
  - **Fazer:** "Aparecer offline", "Mostrar o visto por último", "Mostrar quando estou na conversa" (textos do web); `GET /usuario/privacidade`, `PATCH /usuario`; com "Aparecer offline", as outras desabilitadas.
  - **Aceite:** com "Aparecer offline", o web vê o desktop offline.
  - **Ref.:** K `feature/config` `PrivacidadeTela.kt` (+ teste); W `components/ConfiguracaoPrivacidade.vue`.

- [ ] **FC-812 · Sistema › Inteligência artificial** (CFG-07) — P2 · F7 · `app/` · depende de: FC-808; S39
  - **Fazer:** endereço, modelo, token ("O token salvo nunca é mostrado."), "Testar conexão"; servidor de embeddings (endereço, token, "Testar embeddings"). O doc 01 diz que o desktop deve ter as telas de administração, como o web.
  - **Aceite:** salvar e testar com a conta administradora (o token nunca volta na tela nem no registro).
  - **Ref.:** doc 01 (administração, 🖥️); K `feature/config` `SistemaTela.kt`; W `components/ConfiguracaoSistema.vue`.

- [ ] **FC-815 · Administração de usuários, bots, ferramentas e conhecimento** (CFG-11…14) — P2 · F7 · `app/` · depende de: FC-808; S29, S30
  - **Fazer:** as telas do web (Usuários, Bots, Ferramentas, Conhecimento), com as mensagens do servidor.
  - **Aceite:** criar um usuário e um bot de teste pelo desktop.
  - **Ref.:** W `components/ConfiguracaoUsuarios.vue`, `ConfiguracaoBots.vue`, `ConfiguracaoFerramentas.vue`, `ConfiguracaoConhecimento.vue`.

- [ ] **FC-817 · Telefonia (SIP) de cada pessoa pelo administrador** (SIP-06) — P2 · F7 · `app/` · depende de: FC-813; S40
  - **Fazer:** com a permissão `sip`, a aba "Telefonia (SIP)" no painel da pessoa: ramal, senha, domínio, WebSocket, usuário de autenticação, nome de exibição, TURN do PABX, ativo; `GET`/`PUT`/`DELETE /sip/usuario`; as senhas nunca voltam.
  - **Aceite:** configurar o ramal de uma conta de teste e vê-lo na aba Voip dela (FC-900).
  - **Ref.:** W `components/ConfiguracaoSipUsuario.vue`; K FC-817.

- [ ] **FC-818 · Dispositivos** (CFG-03, WIN-30) — P2 · F7 · `conversa-sistema`, `conversa-webrtc`, `app/` · depende de: FC-804, FC-119
  - **Fazer:** "Sessão atual" (nome do computador, "Desktop", versão do Windows, "Windows"); lista de microfones, saídas e câmeras com "Atualizar lista" e as etiquetas "Padrão"/"Comunicação"; **escolha** lembrada (melhoria em relação ao web), aplicada na chamada e na gravação.
  - **Aceite:** escolher outro microfone vale na próxima gravação e na próxima chamada.
  - **Ref.:** Desktop (doc 03 §7.9); FMX FC-806.

- [ ] **FC-820 · Zoom da interface e formatos** (WIN-27, WIN-33) — P2 · F7 · `app/` · depende de: FC-104
  - **Fazer:** Ctrl+= / Ctrl+− / Ctrl+0 e Ctrl+roda sem mudar o tamanho da janela (escala do `Ui`: a conferir no Iron, doc 04 §3.2); datas sempre em pt-BR fixo.
  - **Aceite:** zoom de 150% sobrevive a reabrir; a janela não muda de tamanho.
  - **Ref.:** FMX FC-810.

- [ ] **FC-821 · Temas prontos e cores dos balões** (CFG-10) — P3 · F7 · `app/` · depende de: FC-805
  - **Fazer:** os temas prontos do web e as cores próprias dos balões, pela troca de paleta em execução do Iron; sempre a partir dos tokens de `docs/design/cores.md`.
  - **Aceite:** trocar o tema pronto muda todas as janelas abertas.
  - **Ref.:** doc 03 CFG-10; W `utils/temasPredefinidos.ts`, `components/ConfiguracaoCores.vue`; doc 04 §3.2.

- [ ] **FC-319 · Localização na conversa** (MSG-25) — P1 · F7 · `conversa-modelo`, `app/` · depende de: FC-302; S36; IR-29 (trajeto)
  - **Fazer:** conteúdo tipo 9 (`{"pontos":[…],"rota"?,"distancia"?,"duracao"?}`); bolha com mapa (`MapView` do Iron, *tiles* do OSM com User-Agent do app e "© OpenStreetMap"; o trajeto como linha: a conferir no `MapView`); abrir num mapa externo; fórmulas de distância e tempo do web; rótulo "Localização" nas prévias, citações e atividades.
  - **Aceite:** testes portados de `LocalizacaoTest.kt` e `LocalizacaoJsonTest.kt`; um trajeto do web aparece com a linha.
  - **Ref.:** K `core/model` `Localizacao.kt`, `ProjecaoMapa.kt`; K `feature/chat` `LocalizacaoNaConversa.kt`; W `components/BolhaLocalizacao.vue`, `utils/localizacao.ts`.

- [ ] **FC-528 · Enviar localização ou trajeto** (ENV-30) — P2 · F7 · `conversa-dados`, `app/` · depende de: FC-319; S36, S37; IR-29
  - **Fazer:** "+" › "Localização" (permissão de uso `localizacao`); Local ou Trajeto; busca de endereço (Nominatim), coordenadas digitadas, rota de carro (OSRM); posição do computador só se o Windows tiver (a conferir); JSON no formato que o servidor confere, sem `null`.
  - **Aceite:** um trajeto mandado do desktop abre no web.
  - **Ref.:** K `feature/chat` `EnviarLocalizacao.kt` (+ teste); K `core/data` `mapas/MapasRepositorio.kt`; W `services/mapas.ts`.

- [ ] **FC-423 · Espaço usado** (ANX-17) — P3 · F7 · `app/` · depende de: FC-802; S38
  - **Fazer:** `GET /usuario/espaco` → "Armazenamento" no Perfil, com o texto do web.
  - **Aceite:** o número bate com o do web.
  - **Ref.:** K `feature/config` `Armazenamento.kt`.

- [ ] **FC-424 · Anexos de todas as conversas** (ANX-13) — P3 · F7 · `app/` · depende de: FC-809
  - **Fazer:** `GET /anexos?conversa=0`, com o nome da conversa em cada item; o web tem a aba Anexos na barra.
  - **Aceite:** a lista mostra anexos de duas conversas diferentes.
  - **Ref.:** W `components/AnexosPage.vue`; K FC-424.

## Bloco K — Extras e distribuição (F8)

> Iron da F8: IR-23 (assinatura e atualização), IR-09, IR-10, IR-05, IR-27 (doc 07 §7).

- [ ] **FC-909 · Instalador** (WIN-18) — P1 · F8 · `app/` (publicação), `ferramentas/` · depende de: FC-615, FC-617; IR-23
  - **Fazer:** `iron-tool publish --installer` por usuário, sem administrador; atalho no Menu Iniciar com o mesmo AUMID; o protocolo `conversa://` e a inicialização com o Windows; o binário da libwebrtc (ou o *bootstrapper* do WebView2 na reserva do ADR 0004); desinstalação limpa (dados do usuário só se ele pedir).
  - **Aceite:** instalar numa conta sem administrador, abrir pelo Menu Iniciar, receber um toast com o nome certo e desinstalar sem sobras em `Program Files`.
  - **Ref.:** doc 07 D19; doc 04 §3.7; FMX FC-904.

- [ ] **FC-906 · Versão e assinatura de código** (WIN-20) — P2 · F8 · `app/`, `ferramentas/` · depende de: FC-909; IR-23
  - **Fazer:** versão automática no exe e no instalador; assinatura Authenticode no `publish` com o certificado do responsável (fora do Git).
  - **Aceite:** `Get-AuthenticodeSignature` válido no exe e no instalador.
  - **Ref.:** doc 09 IR-23; FMX #85.

- [ ] **FC-905 · Atualização automática** (WIN-19) — P2 · F8 · `app/`, `conversa-dados` · depende de: FC-906; IR-23; S49
  - **Fazer:** procurar a versão nova (proposta do doc 08 S49: as *releases* do GitHub, como o `publicar.ps1` do Android), baixar, conferir a assinatura e o *hash*, reiniciar.
  - **Aceite:** uma versão de teste publicada atualiza um app instalado.
  - **Ref.:** doc 08 S49; K `publicar.ps1`, `docs/desenvolvimento/versoes-e-release.md`.

- [ ] **FC-907 · Avisos de terceiros** (WIN-32) — P2 · F8 · `app/` (Sobre), instalador · depende de: FC-004
  - **Fazer:** lista das licenças dos crates e binários (libwebrtc BSD-3, crates da LiveKit Apache-2.0, figurinhas Noto CC BY 4.0, OpenStreetMap…), gerada a partir do `Cargo.lock` (ferramenta a escolher), no "Sobre" e no instalador.
  - **Aceite:** toda dependência do `cargo deny list` aparece no "Sobre".
  - **Ref.:** doc 07 D19; FMX #36.

- [ ] **FC-903 · Janela de conversa separada** (CON-10, WIN-16) — P2 · F8 · `app/` · depende de: FC-300, FC-209
  - **Fazer:** "Abrir em nova janela" (menu e *hover* da lista): um form por conversa, reaproveitado se já aberto, 900×700 centrado na principal, posição lembrada; **mesmo processo, mesmo socket e mesmo banco** (sem som nem toast em dobro); "conversa aberta e focada" considera qualquer janela (FC-215, FC-308, FC-603); chamadas pela principal; botões do cabeçalho funcionando (encaminhados à principal) ou escondidos — não copiar a falha do web.
  - **Aceite:** com a conversa aberta na janela separada e focada, uma mensagem nela não gera toast; um só socket no servidor.
  - **Ref.:** Desktop (doc 03 §7.5); W `chat-popup.ts`, `components/ChatPopup.vue`; FMX FC-900.

- [ ] **FC-900 · Ramal SIP (só leitura)** (SIP-01) — P2 · F8 · `app/`, `conversa-dados` · depende de: FC-804
  - **Fazer:** `GET /sip`: o ramal, o estado do registro e "Reconectar", como a aba Voip do web (quem configura é o administrador, FC-817); as rotas `PUT`/`PATCH /sip` não existem mais.
  - **Aceite:** o ramal configurado pelo administrador aparece.
  - **Ref.:** W `components/ConfiguracaoVoip.vue`; K FC-900; FMX FC-901.

- [ ] **FC-422 · Velocidade do áudio** (ANX-18) — P3 · F8 · `conversa-midia`, `app/` · depende de: FC-405; IR-09
  - **Fazer:** botão 1x → 1,5x → 2x → 3x, a mesma para todos os áudios, guardada no aparelho; tom preservado (IR-09).
  - **Aceite:** a velocidade sobrevive a reabrir; voz sem tom de esquilo.
  - **Ref.:** doc 09 IR-09; K FC-422.

- [ ] **FC-511 · Mermaid** (ANX-08) — P3 · F8 · `app/` · depende de: FC-510; IR-10
  - **Fazer:** diagrama nos blocos `mermaid` (IR-10; contorno: mostrar o código).
  - **Aceite:** um diagrama do web aparece desenhado.
  - **Ref.:** doc 09 IR-10; K `feature/chat` `DiagramaMermaid.kt`; W `composables/useMermaid.ts`.

- [ ] **FC-908 · Jump List** (WIN-28) — P3 · F8 · `app/` · depende de: FC-909
  - **Fazer:** "Nova conversa" e "Sair do Conversa" no menu do ícone da barra de tarefas (`Taskbar` do Iron).
  - **Aceite:** clicar em "Nova conversa" na Jump List abre a seção.
  - **Ref.:** doc 04 §3.5; FMX FC-908.

- [ ] **FC-901 · Telefonia SIP** (SIP-02…05) — P3 · F8 · `conversa-webrtc` ou crate novo, `app/` · depende de: FC-900
  - **Fazer:** protótipo antes (pilha nativa sobre WSS ou WebView2 com `sip.js`; licenças); mídia pelo STUN/TURN **do PABX** (`turn_server`, `turn_user`, `turn_password` do `GET /sip`); destino com o número ou o endereço SIP; discador pequeno no topo, arrastável (288 px).
  - **Aceite:** ligar para um ramal de teste (a conferir: depende de um PABX de teste).
  - **Ref.:** Desktop (doc 03 §7.7); W `stores/sip.ts`, `components/SipDialerModal.vue`; K FC-901.

- [ ] **FC-904 · Cores personalizadas** (CFG-05) — P3 · F8 · `app/` · depende de: FC-821
  - **Fazer:** editar cores por grupo e tema, gravadas localmente, sobre os tokens de `cores.md`; "Restaurar".
  - **Aceite:** uma cor mudada vale em todas as janelas.
  - **Ref.:** W `composables/useCoresPersonalizadas.ts`; FMX FC-903.

- [ ] **FC-911 · IME com composição** — P3 · F8 · `app/` · depende de: FC-307; IR-05
  - **Fazer:** composição no campo e posição da janela do IME (IR-05).
  - **Aceite:** digitar em japonês pelo IME do Windows mostra a composição no campo.
  - **Ref.:** doc 09 IR-05; doc 04 R9.

- [ ] **FC-912 · Arrastar um anexo para o Explorer** — P3 · F8 · `app/` · depende de: FC-407; IR-27
  - **Fazer:** arrastar do chat para uma pasta copia o arquivo (com Mark-of-the-Web).
  - **Aceite:** o arquivo aparece na pasta com o `Zone.Identifier`.
  - **Ref.:** doc 09 IR-27.

- [ ] **FC-910 · Linux e macOS** — P3 · F8 · `conversa-sistema`, `conversa-sessao`, `app/` · depende de: o corte (fim da F6)
  - **Fazer:** implementar as *traits* de `conversa-sistema` (logind/D-Bus e `NSWorkspace` para a regra D14; Secret Service e Keychain no lugar da DPAPI; autostart; protocolo) e conferir o Iron nos dois sistemas (o macOS nunca rodou: doc 04 §1).
  - **Aceite:** o fluxo login → conversa → mensagem num Linux (a conferir a máquina de teste).
  - **Ref.:** doc 07 D4; doc 08 §2.2 item 3; doc 04 R8.

## Bloco L — Qualidade transversal (contínuo, desde a F0)

- [ ] **FC-950 · Testes** — P0 · F0 (contínuo) · todos os crates, `app/rust/tests/` · depende de: FC-101; IR-28
  - **Fazer:** unitários de DTOs, mapeadores, parsers (WS, datas, código, menções, classificação), regras de domínio, `RealtimeClient`, `SyncManager`, fila de envio, sessão, validação de identificador e máquina de estados da chamada — os testes do Kotlin portados como especificação; telas principais com teste sem janela (`app()` do Iron); meta ≥ 70% no núcleo e no gerenciador (ferramenta de cobertura a escolher).
  - **Aceite:** `cargo test --workspace` limpo a cada commit; a cobertura medida a cada fase.
  - **Ref.:** doc 07 D20, §8 item 9; K FC-950.
  - **Como ficou na F0 (2026-11-10, registro `2026-11-10-08`):**
    - a ferramenta: a instrumentação do próprio rustc com o `llvm-profdata`/`llvm-cov` do LLVM 23 já instalado, pelo `ferramentas/cobertura.ps1` (nada foi instalado);
    - os testes do Kotlin da Etapa 1 portados (13 arquivos; o `MigracoesTest` espera a segunda versão do esquema, e o `PresencaRepositorioTest` e o `AtividadesRepositorioTest` são das Etapas 2 e 8);
    - cobertura do núcleo: **92,5%** das linhas (90,2% das regiões); a do gerenciador de chamadas começa na Etapa 6.
  - **Como ficou na F1 (2026-11-13, registro `2026-11-13-15`):**
    - os testes do Kotlin da Etapa 2 portados: 14 dos 15 arquivos da `reescrita` (`eeaa568`), com o que fica para depois: o digitando (3.17), a fila de envio (Etapa 3), o rascunho na lista (7.18), a imagem do grupo (FC-400) e as partes de Sistema e Acessos (Etapa 8). O "login sem token não guarda nada" ganhou o teste que faltava (`conversa-dados/tests/login.rs`);
    - o 15º, o da barra de pesquisa do Android (`BarraConversasTest`), não se aplica: o desktop tem o campo do web, sempre à mostra;
    - cobertura do núcleo: **93,9%** das linhas (92,1% das regiões), com 11 514 linhas medidas (eram 8 019 na F0).

- [ ] **FC-953 · Registro do app e diagnóstico** — P0 · F0 (a tela, na F7, é P1) · `conversa-registro`, `app/` · depende de: FC-101
  - **Fazer:** `tracing` → arquivo diário em `%LOCALAPPDATA%\Conversa\registro\AAAA-MM-DD.log`, com rotação (o Kotlin guarda 7 dias, até 60 MB); **`Sigilo`**: redação de token, senha e conteúdo de mensagem por padrão; `ResumoDoErro` (classe, mensagem, causas); *panic* com pilha; o que entra: HTTP (tempos, status), tempo real (eventos sem conteúdo), sessão, sincronização, fila, notificações, chamadas e mídia (ICE, WHIP/WHEP), energia, rede e sessão do Windows. Tela "Registro do app" (últimas entradas, só avisos e erros, "Abrir pasta", "Copiar diagnóstico", apagar).
  - **Aceite:** teste de redação (um token, uma senha e um texto de mensagem não aparecem no arquivo); um *panic* provocado fica registrado com a pilha.
  - **Ref.:** doc 07 §2; K `core/registro` `Sigilo.kt`, `ArquivosDoRegistro.kt`, `ResumoDoErro.kt` (+ testes); K `feature/config` `RegistroTela.kt`; WIN-21; FMX #67, #84; FMX FC-113.

- [ ] **FC-958 · Segurança** — P0 · F0 (contínuo) · todos · depende de: FC-953
  - **Fazer:** conferir a cada fase: nada de token/senha/conteúdo no registro (teste do FC-953); identificador validado (FC-403); Mark-of-the-Web (FC-407); validação de certificado sempre ligada (FC-106); vídeo e tela só por ação explícita (testes do gerenciador: nenhuma captura sem o comando); DLLs (a da libwebrtc, se houver) carregadas por caminho completo; `cargo deny` (licenças e avisos de segurança).
  - **Aceite:** lista de conferência por fase registrada no histórico, com os testes que a provam.
  - **Ref.:** doc 07 §8 item 2; CLAUDE.md "Segurança"; FMX FC-952.
  - **Como ficou na F0 (2026-11-10, registro `2026-11-10-08`):** a lista da F0 com os testes que a provam: o registro sem token, senha nem conteúdo; o certificado sempre validado; só o token, com a DPAPI, e nenhuma função que receba a senha; as entradas de fora validadas (o `WM_COPYDATA` e os avisos do sistema); o `cargo deny` limpo. O identificador validado (FC-403), o Mark-of-the-Web (FC-407), a captura só por ação explícita e a DLL da libwebrtc entram nas Etapas 4 e 6.
  - **Como ficou na F1 (2026-11-13, registro `2026-11-13-15`):** a lista da F1 com os testes que a provam:
    - a senha fora do registro e do disco, no login e no cadastro, aceitos e recusados;
    - o 401 fecha o socket antes de o erro voltar, acaba com a sessão e apaga os dados da conta;
    - o "Sair da conta" apaga tudo menos o `dispositivo_id`, e a resposta que estava no ar não traz nada de volta: a geração do banco, achada e corrigida neste fecho (registro `2026-11-13-14`, `f2e71ab`);
    - só a conversa aberta no WS 63, e `null` com a janela minimizada ou a sessão bloqueada;
    - o login sem token não guarda nada;
    - as da F0 continuam no `verificar.ps1`, e o `cargo deny` limpo.

- [ ] **FC-951 · Acessibilidade** (WIN-22) — P0 · F2–F6 (as telas da F7 entram como P1) · `app/` · depende de: FC-104; IR-26
  - **Fazer:** componentes focáveis, Tab/Shift+Tab, foco visível, nome acessível em todo ícone, contraste AA, conferência com o Narrador (IR-26).
  - **Aceite:** login → conversa → mensagem → atender chamada só pelo teclado e lido pelo Narrador (critério 8 do doc 07 §8).
  - **Ref.:** doc 09 IR-26; FMX #71.

- [ ] **FC-955 · Matriz de testes manuais de chamada** — P1 · F6 · `docs/testes/chamadas.md` · depende de: FC-704
  - **Fazer:** rede (Wi-Fi, cabo, redes diferentes, TURN por UDP e TCP), suspender e bloquear durante a chamada, Bluetooth e fone com fio, 1:1 e grupo de 4, subir para vídeo, adicionar, atender em outro aparelho, chamada de mais de 1 h (credencial TURN de 1 h: doc 08 §6 item 2), gravação conferida no servidor; a mesma matriz do Android onde couber.
  - **Aceite:** matriz preenchida com data e resultado antes do corte.
  - **Ref.:** K `docs/testes/chamadas.md`; FMX FC-724.

- [ ] **FC-956 · Dados locais** (WIN-31) — P1 · F3 · `conversa-dados`, `conversa-banco` · depende de: FC-403
  - **Fazer:** cache de anexos em `%LOCALAPPDATA%` (não no perfil móvel), com cota e limpeza LRU; nada na pasta do exe; preferências em `%APPDATA%`; "Limpar cache" nas Configurações.
  - **Aceite:** passar da cota apaga os mais antigos; o app instalado não escreve em `Program Files`.
  - **Ref.:** doc 07 D12, §3.5; FMX #68; FMX FC-955.

- [ ] **FC-957 · Matriz de testes manuais do desktop** — P1 · F5–F8 · `docs/testes/desktop.md` · depende de: FC-115, FC-227, FC-609
  - **Fazer:** Windows 10 e 11; 100/125/150/200%; vários monitores; suspender e bloquear (regra D14 com o celular); servidor fora; troca de rede; instalação limpa; Explorer reiniciado; duas instâncias.
  - **Aceite:** matriz preenchida antes do corte (critérios 4, 5 e 7 do doc 07 §8).
  - **Ref.:** FMX FC-954.

- [ ] **FC-959 · Consumo com o app parado** — P2 · F5 · `app/`, todos · depende de: FC-227, FC-609
  - **Fazer:** o app fica o dia todo na bandeja: nada de temporizador rodando com a janela escondida (diretriz "parado não gasta" do Iron), animações e figurinhas paradas fora da tela, *polling* só o da regra D14.
  - **Aceite:** 8 h na bandeja com CPU média perto de 0% e memória estável (medido com o Gerenciador de Tarefas ou `Get-Process`, registrado).
  - **Ref.:** doc 07 "Objetivo"; doc 04 §1; FMX #75.

---

## Bloco M — Itens que dependem do servidor (doc 08)

> Pedir ao servidor na ordem do doc 08 §5 (S2/S18 e S13 primeiro). Abrir *issues* no `conversa` ⛔ depende de aprovação do responsável.

| FC | Depende de | Impacto no desktop (doc 08) | O que o cliente faz enquanto isso |
|---|---|---|---|
| FC-609, FC-112, FC-215 | **S2 + S18** | **Bloqueia** | Regra D14 (FC-609) e presença pelo 63 (FC-215); remover a D14 quando o servidor mudar |
| FC-111, FC-202 | **S13** | **Bloqueia** | Só o token; aviso ~15 min antes do `exp`; login de novo ao vencer (um por dia) |
| FC-403, FC-703, FC-902 | S4 🔒 | Atrapalha | Defesa em profundidade; tela só por ação explícita |
| FC-403, FC-400 | S45 🔒 | Atrapalha | `^[0-9a-f]{64}$` e SHA-256 conferido |
| FC-215 | S22 🔒 | Atrapalha | Mandar só a conversa aberta (o servidor não confere) |
| FC-814, FC-506, FC-902 | S28 🔒 | Atrapalha | Conferir no cliente o que o servidor deixa passar |
| FC-205, FC-605, FC-309 | S43 | Atrapalha (forte) | Recarregar `/conversas` ao focar e a cada ~2 min; apagar toasts das conversas zeradas |
| FC-706, FC-710 | S44 | Atrapalha | Tempo de toque e recusa com o usuário longe (ver "Dúvidas") |
| FC-113, FC-603 | S3, S47 | Atrapalha | WS 2 como gatilho com *debounce*; toast chaveado por `mensagem_id` |
| FC-703, FC-709, FC-729 | S48 | Atrapalha | Publicar só depois do próprio `entrar` (ou só o áudio, mudo, na pré-conexão); parar no 54 com o meu id |
| FC-316, FC-204 | S17 | Atrapalha | FC-316 |
| FC-705, FC-712 | S11 | Atrapalha | `tipo` como o web; sair no 55 se ninguém mais "Entrou" |
| FC-108 | S12 | Atrapalha | *Fixtures* reais e revisão semanal do contrato |
| FC-200 | S14 | Atrapalha | "aguarde"; nunca relogar em laço |
| FC-203, FC-109 | S7 | Atrapalha | "E-mail já cadastrado" pelo texto do 500 |
| FC-210, FC-211 | S8 | Atrapalha | Aviso de falha parcial |
| FC-308 | S9 | Atrapalha | Uma chamada por mensagem |
| FC-702 | S41 | Atrapalha | Oferta 1 s depois do primeiro candidato do TURN |
| FC-221, FC-309, FC-521 | S27 | Atrapalha | Bot fora da confirmação e da chamada |
| FC-105, FC-419 | S10 | Atrapalha | `GET /recursos` |
| FC-905 | S49 | Indiferente | *Releases* do GitHub |
| FC-112 | S46 | Indiferente | *Ping* próprio de 20 s |
| FC-204 | S16 | Atrapalha | Prévia montada no cliente |
| FC-212 | S15 | Indiferente | "Sair do grupo" com o próprio vínculo |
| FC-217 | S19 | Atrapalha | Mandar só anexo próprio e concluído |
| FC-725 | S20 | Atrapalha (raro) | Abrir o `conversa_id` que vier; avisar no 403 |
| FC-811, FC-225 | S21, S42 | Atrapalha | Guardar no banco local; ignoradas no cliente |
| FC-521 | S25 | Atrapalha | Mensagens do servidor |
| FC-800 | S26 | Indiferente | `pendente` |
| FC-812, FC-815 | S29, S30, S39 🔒 | Indiferente | Telas de administração como o web |
| FC-223, FC-318 | S31, S32, S33 | Atrapalha | Reler a pasta inteira no WS 67 |
| FC-222 | S34 | Atrapalha | Reler contatos de novo depois de alguns segundos (a conferir) |
| FC-813 | S35 | Indiferente | O app nasce depois da junção |
| FC-319, FC-528 | S36 🔒, S37 | Atrapalha | User-Agent próprio e cache; JSON sem `null` |
| FC-423 | S38 | Indiferente | Mostrar como o servidor manda |
| FC-817 | S40 🔒 | Atrapalha | Senhas nunca voltam à tela |
| FC-417, FC-509 | S5 | Indiferente | Pacote embutido |

Sem efeito no desktop: S1 (push de chamada: o desktop não usa push; as chamadas chegam pelo WS e pelo *polling* da D14), S6, S23 e S24 (só Android).

## Bloco N — Dependências do Iron (doc 09)

> As IR-nn são feitas na worktree `iron-conversa`, com as regras do Iron (doc 09 §1), antes da fase que precisa delas. O detalhe, o contorno e o "pronto quando" de cada uma estão no doc 09; aqui só onde cada uma entra.

| IR | Prioridade | FCs que dependem | Precisa até |
|---|---|---|---|
| IR-01 `VirtualList` para chat | **P0** | FC-301, FC-310, FC-505 | F2 |
| IR-02 Medir o item pelo modelo | P1 | FC-301 | F2 |
| IR-03 Texto rico selecionável | **P0** | FC-303, FC-311, FC-507, FC-508, FC-510 | F2 |
| IR-04 Área de transferência completa | **P0** | FC-412, FC-507, FC-404 | F3 |
| IR-05 IME | P2 | FC-911 | F8 |
| IR-06 `Memo` de chat | P1 | FC-307, FC-508 | F2 |
| IR-07 WebM e Opus | **P0** | FC-405, FC-408 (caminho escolhido no FC-120) | F3 |
| IR-08 Gravar comprimido | P1 | FC-406, FC-426 | F3 |
| IR-09 Velocidade no `MediaPlayer` | P2 | FC-422 | F8 |
| IR-10 Mermaid | P3 | FC-511 | F8 |
| IR-11 GIF/WebP animado | P1 | FC-404 | F3 |
| IR-12 Visualizador de imagens | P1 | FC-404, FC-420 | F3 |
| IR-13 Emoji (lista do web, sem tons de pele) | P2 | FC-418 | F4 |
| IR-14 Figurinhas no `Lottie` | P1 | FC-417, FC-509 | F4 |
| IR-15 Tema do sistema | P2 | FC-805 | F7 |
| IR-16 Instância única | **P0** | FC-115, FC-617 | F0 |
| IR-17 Protocolo `conversa://` | P2 | FC-617 | F5 |
| IR-18 Eventos do sistema | **P0** | FC-116 (e por ele FC-215, FC-609, FC-614) | F0 |
| IR-19 Toast completo | P1 | FC-604, FC-706 | F5 |
| IR-20 Piscar | P1 | FC-616, FC-706 | F5 |
| IR-21 Iniciar com o sistema | P1 | FC-615 | F5 |
| IR-22 Comandos de janela no registro | P2 | FC-227 (opcional; hoje pelo Rust) | — |
| IR-23 Manifesto, AUMID, assinatura, atualização | P1 · P2 | FC-115, FC-603 (manifesto e AUMID) · FC-906, FC-905, FC-909 | F0 · F8 |
| IR-24 `WebView` para a chamada | P3 (só na reserva) | FC-119 (opção B) | F6, se a B |
| IR-25 Superfície de vídeo | **P0** na F6 | FC-714, FC-716, FC-722, FC-730, FC-902 | F6 |
| IR-26 Acessibilidade conferida | P1 | FC-951 | F7 |
| IR-27 Arrastar para fora | P3 | FC-912 | F8 |
| IR-28 `ui_snapshot` no `McpServer` | P1 | FC-102, FC-950 | F0 |
| IR-29 Trajeto no `MapView` | P2 | FC-319, FC-528 | F7 |
| IR-30 Campo com peças | P2 | FC-416 | F3 (decisão) |

Linha de base antes de qualquer IR: **FC-117**.

---

## Ordem macro e estimativa grosseira (1 dev Rust experiente)

> O `TODO.md` segue esta ordem, com as etapas do doc 07 §7 (a numeração do TODO do FMX, para o índice do histórico continuar valendo): Etapa 0 = Bloco A + protótipos; 1 = F0; 2 = F1; 3 = F2; 4 = F3; **5 = F5; 6 = F6; 7 = F4** (as ações sobre mensagens vêm depois das chamadas); 8 = F7; 9 = F8. É a mesma ordem da coluna "etapa do TODO" do doc 09 §2.

| Etapa | Fase | Blocos e Iron | Estimativa |
|---|---|---|---|
| 0 | — | A + FC-117–FC-120 (preparar o Iron e os protótipos P1–P4; o P3 sozinho leva 1–2 semanas) | 1,5–3 semanas |
| 1 | F0 | C + FC-950, FC-953, FC-958 · IR-28, IR-16, IR-18, IR-23 (manifesto, AUMID) | 3–4 semanas |
| 2 | F1 | D | 2–3 semanas |
| 3 | F2 | E · IR-01, IR-02, IR-03, IR-06 (as mais pesadas do Iron) | 3–4 semanas |
| 4 | F3 | F + FC-956 · IR-04, IR-07, IR-08, IR-11, IR-12 | 3–4 semanas |
| 5 | F5 | H + FC-957, FC-959 · IR-17, IR-19, IR-20, IR-21 | 1,5–2 semanas |
| 6 | F6 | I + FC-955 · IR-25 | 4–7 semanas (mídia na opção A: **3–6 semanas**, doc 07 §6; na reserva B, 2–4 + IR-24 + a rota no web) |
| 7 | F4 | G · IR-13, IR-14 | 2–3 semanas |
| 8 | F7 | J + FC-951 conferida · IR-15, IR-26 | 2–3 semanas |
| 9 | F8 | K · IR-23 (assinatura, atualização), IR-09, IR-10, IR-05, IR-22, IR-27 | sob demanda (instalador, assinatura e atualização: 1–2 semanas; Linux/macOS: a avaliar) |

> Com as ações (F4) na Etapa 7, o corte "fim da F6 com todos os P0" inclui os P0 do Bloco G (4 itens): eles entram junto da Etapa 6, antes do corte.

**Marco "substitui o app Delphi"** (corte do doc 07 §7: fim da F6 com todos os P0): ordem de grandeza **~16–22 semanas**.

**Marco "paridade essencial com o web"** (+ todos os P1 e a F7): **~24–32 semanas**.

> As estimativas são ordens de grandeza, não compromisso. Elas assumem o P3 bem-sucedido na opção A, as IR-nn sem retrabalho grande na junção com a `main` do Iron (riscos R1 e R6 do doc 04) e o porte direto das regras e dos testes do Kotlin. Elas não contam o servidor: sem S2/S18 e S13, o app fica com a regra D14 e o login diário.

---

## Dúvidas e pontos a conferir

1. ✅ **Resolvido (2026-11-09):** tempo de toque e recusa por tempo seguem o contorno da S44 — escolha E1 do doc 07 §11: 45 s no desktop; com o usuário longe, não tocar nem recusar; pendente achada ao abrir ou no *polling* não é recusada (FC-706, FC-710).
2. ✅ **Resolvido (2026-11-09):** o doc 03 desta pasta ganhou a §7 de desktop do FMX, revalidada no `1dab7dd` (7.1–7.13, com a mesma numeração, e a 7.14 nova). As citações "doc 03 §7.n" desta fila apontam para ele.
3. ✅ **Resolvido (2026-11-09):** etapas = as do doc 07 §7 (Etapa 7 = F4), que são as do doc 09 §2; a "Ordem macro" acima foi alinhada.
4. ✅ **Resolvido (2026-11-09):** o doc 09 §1.8 traz os dois caminhos (raiz: `../../iron-conversa/…`; `app/rust/Cargo.toml`: `../../../../iron-conversa/…`). Conferir no FC-100 qual o `iron-tool generate` respeita.
5. **Preservação do FMX.** Este clone (`conversa-desktop`) foi feito do GitHub e não tem a branch `legado/abril-2026`, a tag `legado-v1-final`, as 27 tags `legado/stash-NN` nem a `legado/alteracao-base`; o `origin` também não as tem (o clone original não está em `C:\Users\danie\Desktop\GIT`). O que importa está a salvo: o commit `9678749` (o app de abril com a correção do `wss`) está na `origin/chamada`, e os 27 *stashes* estão versionados em `docs/legado/stashes/`. No FC-002, recriar aqui a branch e a tag em `9678749` (doc 00 §4, decisão 2).
6. **"resumos" na F4** (doc 07 §7): entendido como o resumo da conversa por IA (FC-811). Se for o resumo por tipo nas prévias, ele já está no FC-204/FC-603 e o FC-811 volta para a F7.
7. ✅ **Resolvido (2026-11-09):** o doc 00 existe; o doc 05 numera os requisitos de desktop como DSK-nn = WIN-nn (mesmo número), então as referências WIN-nn desta fila valem como DSK-nn.
8. ✅ **Resolvido (2026-11-09):** o doc 04 §7 foi corrigido para 31 arquivos.
9. **Ping do WebSocket:** o doc 07 (D11) e o Kotlin (`RedeModulo.kt`) usam 20 s; o doc 01 §6.7 e o doc 08 S46 falam em ~30 s ("como o Android", que hoje é 20 s). Esta fila segue o doc 07.
10. **Prioridades que mudaram em relação ao Android**, por causa do desktop: FC-215 (P1 → P0: sem ela o desktop aparece ativo o dia todo), FC-609 (P0, como D14), FC-417 (P0 → P1: aqui nasce certo), FC-519 (P2 → P1, como no FMX), FC-812/FC-815/FC-817 (P3 → P2: o doc 01 diz que o desktop deve ter a administração, como o web), FC-953 (P1 → P0: a redação é regra de segurança da F0). A confirmar com o responsável.
11. **Mapa no desktop** (doc 08 §6 item 5): a fila traz o FC-319/FC-528 na F7, como o doc 07 ("mapa"); o S36 (serviços públicos do OSM) e a posição do computador ficam a conferir.
12. **Itens puxados para a F1:** o FC-609 (regra D14) e o FC-814 (permissões de uso) entram na F1, para a regra valer desde a primeira conexão e cada tela já nascer conferida. O doc 07 §7 cita a D14 na F1, mas não cita as permissões de uso. Se o responsável preferir, o FC-814 passa para a F7, junto com o FC-813.
13. **CI:** o GitHub Actions não alcança a worktree local do Iron (risco R2 do doc 04). Por isso o CI do FC-102 está ⛔ até a `iron-conversa` ser publicada (FC-003). Até lá, a qualidade fica no script local.

## Conferência (2026-11-09)

- **Números FC repetidos nos cabeçalhos dos itens:** nenhum (`grep -o '^- \[ \] \*\*FC-[0-9]\{3\}' | sort | uniq -d` vazio). São 221 itens.
- **Referências soltas:** todo FC citado em "depende de", nas tabelas 0.3 e 0.4 e nos Blocos M e N existe como item.
- **IRs P0 do doc 09 nos "depende de":** IR-01 (FC-301, FC-310, FC-505), IR-03 (FC-303, FC-311, FC-507, FC-508, FC-510), IR-04 (FC-404, FC-412, FC-507), IR-07 (FC-405, FC-408), IR-16 (FC-115, FC-617), IR-18 (FC-116, FC-614), IR-25 (FC-714, FC-716, FC-722, FC-730, FC-902). Também aparecem as IR-02, 05, 06, 08–17, 19–21, 23, 24 (na reserva), 26, 27 e 28. A IR-22 (P2, opcional) fica só na tabela N.
- **Fases com itens:** Etapa 0 (13), F0 (19), F1 (30), F2 (23), F3 (24), F4 (30), F5 (11), F6 (33), F7 (24), F8 (14). A contagem é pelo primeiro campo "fase" do cabeçalho; os itens contínuos (FC-951, FC-957) contam na fase em que começam.
- **Itens por bloco:** A 8 · B 0 · C 21 · D 30 · E 22 · F 23 · G 30 · H 9 · I 32 · J 24 · K 14 · L 8 = 221.
- **P0 por bloco:** A 5 · C 21 · D 11 · E 13 · F 8 · G 4 · H 1 · I 16 · L 4 = 83. Nenhum P0 começa depois da F6 e a parte P0 dos itens contínuos (FC-951, FC-953) termina até a F6, o que fecha com o corte do doc 07 §7.

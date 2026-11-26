# TODO — Cliente desktop Conversa (Rust + Iron, Windows primeiro)

> **Como usar:** cada linha é **uma ação concreta**, pequena (de 5 min a 2 h), que dá para marcar como feita.
> **Ao concluir:** marcar `[x]` **assim que terminar o item** e anotar o commit ao lado (`✔ abc1234`); sem commit, a data e quem fez (`✔ 2026-11-09, responsável`).
> As linhas **Teste:** provam que a seção terminou. Só passe para a seção seguinte com elas marcadas.
> Itens bloqueados: deixar `[ ]` e acrescentar `⛔ motivo` na mesma linha. Fez algo que não está aqui? Inclua a linha no lugar certo e registre no histórico (`CLAUDE.md`).
> **Avisos nas linhas:**
> - ⚠️ = avisar o responsável **antes**: o teste parece ação real (chamada que toca, toast, mensagem para outra conta, push no celular).
> - 👤 = só se prova com o app rodando e **uma pessoa olhando ou ouvindo** (eco, toque, som, Narrador, imagem, vários monitores): o agente prepara, pede ao responsável e anota o resultado.
>
> **Referências:**
> - `FC-xxx` = item da fila (`docs/auditoria-2026-11/06-fila-de-correcoes.md`)
> - `IR-nn` = pendência do Iron (`09`; regras para mexer no Iron no §1 dele)
> - `Sn` = pendência do servidor e `Wn` = achado no web (`08`)
> - `AUT-01`, `CON-…`, `MSG-…`, `ENV-…`, `ANX-…`, `PES-…`, `CHA-…`, `SIP-…`, `NOT-…`, `PRE-…`, `ATV-…`, `CFG-…`, `GER-…` = funcionalidade do web (`03`/`05`); "doc 03 §7.n" = comportamento de desktop do web
> - `DSK-nn` = requisito de desktop (`05` §4; é o `WIN-nn` da fila e do FMX, com o mesmo número)
> - `Dn` = decisão do plano (`07` §1); `En` = escolha de detalhe (`07` §11); `P1`–`P4` = protótipos (`07` §10)
> - `§x` = contrato do servidor (`01`)
> - `K` = app Kotlin (`../conversa-android-kotlin`, branch `reescrita`): `K core/data X.kt` é o arquivo `X.kt` do módulo (ache pelo nome); os testes do Kotlin (`…Test.kt`) são a **especificação** do porte. `W` = `../conversa-web/src` (sons e figurinhas em `public/`)
>
> **Ordem:** seguir as etapas na ordem (doc 07 §7): 0 = decisões, repositório e protótipos; 1 = F0; 2 = F1; 3 = F2; 4 = F3; 5 = F5; 6 = F6; **7 = F4** (as ações sobre mensagens vêm depois das chamadas); 8 = F7; 9 = F8. Dentro de cada etapa, a ordem das linhas é a sugerida; onde a fila listava um item antes de outro do qual ele depende, a ordem aqui já foi corrigida (nota na seção).
> **Segurança (vale em todas as linhas):** certificado sempre validado (nada de "aceitar tudo"); nunca guardar a senha, nem com cifra reversível; só o token, com DPAPI; nada de token, senha ou conteúdo de mensagem no registro; identificador vindo do servidor validado antes de virar caminho de arquivo; vídeo e tela **nunca** enviados sem ação explícita.
> **Iron:** o que faltar é uma IR-nn, feita **só** na worktree `C:\Users\danie\Desktop\GIT\iron-conversa` (nunca na árvore principal `C:\Users\danie\Desktop\GIT\iron`), com a bateria "antes do commit" do Iron (doc 09 §1.5), registrada no `AJUSTES-PENDENTES.md` da worktree e no histórico (fluxo "Iron"); commit na `iron-conversa` só com a autorização do responsável; push e junção na `main` do Iron, só pelo autor do Iron.
> 🆕 **Aylis (2026-11-13):** o Iron passou a se chamar **Aylis** ([ADR 0005](docs/adr/0005-iron-virou-aylis.md)). Nas linhas abaixo, onde está escrito Iron, leia-se Aylis:
> - **Pastas:** a `iron-conversa` é a `C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa` (branch `aylis-conversa`), e a árvore principal é a `C:\Users\daniel-araujo\GIT\e-rust\aylis`.
> - **Nomes:** os crates `iron-*` são `aylis-*`, o `iron-tool` é o `aylis-tool`, e o `AJUSTES-PENDENTES.md` é o `docs/ajustes-pendentes.md` da worktree.
> - **Histórico:** o fluxo é "Aylis (antes Iron)".
>
> As regras são as mesmas.
> **Disco:** o C: já chegou a menos de 1 GB. Conferir o espaço antes de builds longos e parar abaixo de ~1 GB; `cargo clean` no fim de uma sessão longa; nunca apagar nada fora do projeto.
> **Estado em 2026-11-09:** auditoria pronta (`docs/auditoria-2026-11/`, docs 00–09); ADR 0003 aceito, com as decisões abertas respondidas; ADR 0004 com a exceção da licença aceita. Etapa 0: protótipos P1–P4 feitos. Faltam os testes 👤 (0.7 e 0.8), o SDK 10.0.26100 (administrador) e as *issues* da 0.9 (a lista passa pelo responsável). A Etapa 1 começou em 2026-11-09 (responsável: "Sim, começa a Etapa 1"): 1.2 a 1.9 prontas (crates, `verificar.ps1`, `conversa-registro`, núcleo e ponte, design e componentes base, TLS, cliente HTTP, erro padrão); as IR da 1.1 seguem pelos contornos.

---

## Etapa 0 — Decisões, repositório, Iron e protótipos

> Bloco A da fila + FC-117–FC-120 (preparar o Iron e os protótipos P1–P4). Nada da 0.2 em diante começa sem a decisão 1 da 0.1. A branch `iron` já existe (é a atual, criada da `nova-base`).

### 0.1 Decisões do responsável (FC-001; doc 00 §4)
- [x] ADR 0003 escrito ("aceito quanto à direção", 2026-11-08) e ADR 0004 proposto ✔ 2026-11-08, sem commit (o commit é a 0.2)
- [x] Decisão 1 — autorizar a Etapa 0 (repositório + protótipos P1–P4; o P3 é uma chamada de verdade entre duas contas de teste e toca como chamada real) ✔ 2026-11-09 (responsável: "Ok, as outras duas estão autorizadas... Pode iniciar o desenvolvimento..."; o aviso antes do P3 continua valendo)
- [x] Decisão 2 — onde fica o Delphi: `git mv` da nova base Delphi para `delphi/` com a tag `delphi-nova-base-final` (o `legado/` fica onde está) e recriar aqui a branch `legado/abril-2026` e a tag `legado-v1-final` em `9678749` — a preservação (branch e tags) feita e enviada em 2026-11-09 (responsável: "Pode enviar..."); o `git mv` para `delphi/` feito no mesmo dia (responsável: "Pode mover") ✔ 17a93c7
- [x] Decisão 3 — repositório no GitHub: criar o `conversa-desktop`, **privado**, na organização `conversa-projeto` ✔ 2026-11-09 (responsável: "Crie um novo repositório, consegue? Na mesma organização, e privado..."); `origin` = `conversa-desktop`, o `conversa-windows-fmx` virou o remoto `fmx`
- [x] Decisão 4 — commits no Iron: commits locais na `iron-conversa` a cada IR pronta, com a autorização dele; push e junção na `main` do Iron só pelo autor do Iron ✔ 2026-11-09, a recomendação (responsável: "Sim, começa a Etapa 1", à pergunta "Começo a Etapa 1 com as recomendações valendo para as decisões em aberto?"); cada commit na `iron-conversa` continua pedindo a autorização dele
- [x] Decisão 5 — ferramentas para mexer no Iron: instalar o alvo `wasm32-unknown-unknown` e o `cargo-ndk` ✔ 2026-11-09 (responsável: "vc consegue fazer a instalação sozinho?"); instalado também o alvo `x86_64-linux-android` (0.4)
- [ ] Decisão 6 — reconfirmar para o Rust as decisões do FMX: não guardar a senha (login uma vez por dia até o S13; D13, E8) e fechar o WebSocket ao bloquear, suspender, depois de 10 min parado e no primeiro 401 enquanto o servidor não tem S2/S18 (D14, E2; doc 08 §6 item 3) ✔ 2026-11-09, reconfirmadas (a recomendação, na mesma resposta da decisão 4)
- [x] Decisão 7 — mídia (ADR 0004): autorizar o protótipo da libwebrtc da LiveKit, que baixa um binário pré-compilado de dezenas de MB no build ✔ 2026-11-09 (junto com a decisão 1)
- [x] Decisão 8 — abrir as pendências no servidor (S2+S18, S13, S45, S28, S4…) e no web (W1–W5) ✔ 2026-11-09, aceita a recomendação "abrir" (na mesma resposta da decisão 4); abrir as *issues* publica em outros repositórios, então a lista de cada uma passa pelo responsável antes (0.9)
- [x] Decisão 9 — push da branch `iron` com os documentos ✔ 2026-11-09, para o `conversa-desktop` (junto com a decisão 3)
- [ ] Decisão 10 — escolhas de detalhe E1–E9 (doc 07 §11) e as prioridades que mudaram em relação ao Android (doc 06 "Dúvidas" 10: FC-215 e FC-953 sobem para P0; FC-417 desce para P1; FC-519 sobe para P1; FC-812/FC-815/FC-817 sobem para P2) ✔ 2026-11-09, valem as recomendações (na mesma resposta da decisão 4)
- [x] Registrar as respostas no ADR 0003 (decisões abertas 1–4) e as reconfirmações de D13/D14
- [x] Marcar os ADR 0001 e 0002 como "substituído por 0003/0004" ✔ 26ef7d6
- [x] Registrar as decisões no histórico (fluxo "Planejamento e documentação")
- [x] **Teste:** ADR 0003 com as decisões abertas respondidas e commitado; ADR 0001/0002 com "substituído por 0003/0004"; registro no histórico

### 0.2 Repositório (FC-009, FC-006, FC-002, FC-004)

> Depende das decisões 1 e 2. Commitar só os arquivos do assunto (`git commit -- <arquivos>`); o `legado/Conversa.dproj` aparece modificado só por fim de linha e não entra em commit nenhum. O FC-005 do Android (lixo versionado) não se aplica: conferido em 2026-11-09 (doc 06 §0.5).

#### Documentação no Git (FC-009, FC-006)
- [x] Reescrever o `CLAUDE.md` para Rust + Iron ✔ 2026-11-08, sem commit (doc 06 FC-009: "já reescrito")
- [x] Escrever os docs da auditoria de novembro (`docs/auditoria-2026-11/`, 00–09 e `apoio/`) e os ADR 0003/0004 ✔ 2026-11-08/09, sem commit (doc 06 FC-009: "hoje não rastreados")
- [x] Escrever o `TODO.md` novo a partir da fila (este arquivo, escrito em 2026-11-09) ✔ 26ef7d6
- [x] TODO antigo fora da raiz: movido com `git mv` para `docs/auditoria-2026-10/TODO-base-delphi.md`, com o aviso de congelado; a fila (FC-006, FC-009) alinhada a esse lugar ✔ 26ef7d6
- [x] Aviso no topo de cada documento de `docs/auditoria-2026-10/` ("substituído pela auditoria de novembro; base Delphi congelada"), do 00 ao 08 e no TODO antigo (FC-006) ✔ 26ef7d6
- [x] README: o que é, "em reescrita em Rust + Iron", links para `docs/auditoria-2026-11/00-LEIAME.md`, o `CLAUDE.md` e o `TODO.md` (FC-006) ✔ 26ef7d6
- [x] Commit da documentação: `CLAUDE.md`, `README.md`, `TODO.md`, o TODO antigo movido, `docs/auditoria-2026-11/`, `docs/adr/0001`–`0004`, os avisos de `docs/auditoria-2026-10/` e o resto do registro `2026-11-08-01` (sem o `legado/Conversa.dproj`) ✔ 26ef7d6
- [x] Preencher o hash no campo **Commits** do registro `docs/historico/2026-11-08-01-auditoria-rust-iron.md` ✔ no commit seguinte ao 26ef7d6
- [x] **Teste:** `git status` sem os docs da auditoria não rastreados; `TODO.md` novo com as etapas na ordem da "Ordem macro" do doc 06; hash no histórico (FC-009) ✔ 2026-11-09
- [x] **Teste:** README novo; `grep -L -i substitu docs/auditoria-2026-10/*.md` vazio (FC-006) ✔ 2026-11-09

#### Delphi congelado em `delphi/` (FC-002)
- [x] Conferir onde estão a branch `legado/abril-2026`, a tag `legado-v1-final`, as 27 tags `legado/stash-NN` e a `legado/alteracao-base` ✔ conferido em 2026-11-09 (doc 06 FC-002 e "Dúvidas" 5): nem este clone nem o `origin` (`git ls-remote`) as têm; o `9678749` está na `origin/chamada`; os 27 *stashes* estão em `docs/legado/stashes/`
- [x] Criar a tag anotada no último commit Delphi da `nova-base`, antes do `git mv`: `git tag -a delphi-nova-base-final b1f5283 -m "Último estado da nova base Delphi (congelada)"` ✔ 2026-11-09
- [x] Conferir que o `9678749` existe (`git cat-file -t 9678749`: `commit`, já na história da `iron`) e recriar a preservação: `git branch legado/abril-2026 9678749` e `git tag -a legado-v1-final 9678749 -m "Estado final do app FMX antes da nova base"` (doc 00 §4, decisão 2) ✔ 2026-11-09
- [x] Listar o que vai para `delphi/`: `app/`, `core/`, `ui/`, os `.pas`/`.dpr`/`.dproj` de `testes/`, `build/` e `ferramentas/verificar-uses/` (`git ls-files` dessas pastas) ✔ 2026-11-09: 37 arquivos, nenhum não versionado nessas pastas
- [x] `git mv` dessa lista para `delphi/`, fora do build; ficam onde estão o `legado/`, o `testes/fixtures/` (o Rust usa), o `ferramentas/prototipo-ws/` (referência) e o `docs/legado/stashes/` ✔ 17a93c7 (37 renomeações sem mudança de conteúdo; `delphi/LEIA.md` novo)
- [x] Commitar e registrar no histórico (fluxo "Repositório e build") a situação das tags de preservação: as 27 tags dos *stashes* e a `legado/alteracao-base` só sobrevivem como patch de texto ✔ 17a93c7 (registro `2026-11-09-03`)
- [x] **Teste:** `git ls-files | grep -E '\.(pas|dpr|dproj)$' | grep -v -E '^(delphi|legado)/'` vazio; `git rev-parse delphi-nova-base-final^{commit}` = o commit anterior ao `git mv`; situação das tags registrada no histórico ✔ 2026-11-09: vazio; a tag = `b1f5283`, e do `b1f5283` ao commit anterior ao `git mv` (`e3cb279`) só mudou documentação (`git diff b1f5283 e3cb279` fora de `docs/` e dos `.md` da raiz: vazio)

#### *Workspace* Cargo e build reprodutível (FC-004, DSK-26)
- [x] `Cargo.toml` da raiz: *workspace* com os membros `crates/*` e `app/rust`; perfil `dev` copiado do Iron (dependências com `opt-level = 2`); `[workspace.dependencies]` com o Iron pela worktree (`path = "../../iron-conversa/crates/iron"`, `default-features = false`; o mesmo para o `iron-build`; doc 09 §1.8) ✔ 2026-11-09, com o membro `ferramentas/prototipo-rede` (o `app/rust` entra no P1, os `crates/*` na 1.2). O Iron **não** vai para `[workspace.dependencies]`: o "Gerar código" reescreve a linha do `iron` com `../.iron/sdk/…`, a junção que o `iron-tool` da `iron-conversa` cria (registro `2026-11-09-06`)
- [x] `rust-toolchain.toml` com a versão fixa e o alvo `x86_64-pc-windows-msvc` (nesta máquina, 1.99; o Iron pede ≥ 1.88, edição 2024) ✔ 2026-11-09 (`1.99.0`; mais o `rustfmt.toml` com 120 colunas)
- [x] `Cargo.lock` versionado; `.gitignore` com `target/` (revisar o `.gitignore` herdado do Delphi) ✔ 2026-11-09: o `*.json`/`*.png` global do Delphi ficou só em `legado/` e `delphi/`; `/target/` e `**/.iron/`
- [x] `deny.toml`: licenças permissivas, nada de GPL/LGPL ligado ao app, origens permitidas; conferir se o `cargo-deny` está instalado (`cargo deny --version`) ✔ 2026-11-09: não estava; `cargo-deny` 0.20.2 instalado; licenças iguais às do Iron; `cargo deny check` passa
- [x] `.gitattributes` para o fim de linha (o `legado/Conversa.dproj` aparece modificado só por isso) ✔ 2026-11-09: `/legado/Conversa.dproj -text` (mesmos bytes do índice); LF na cópia para `*.rs`, `*.toml`, `Cargo.lock`, `*.ironproj` e os JSON de `app/`
- [x] Commitar e registrar no histórico (fluxo "Repositório e build") ✔ registro `2026-11-09-06`
- [x] **Teste:** um clone limpo com a `iron-conversa` ao lado roda `cargo build --workspace` e `cargo test --workspace`; `cargo deny check` limpo (refazer depois da 0.5, com o `app/rust`) ✔ 2026-11-09, no `52fc22f`: clone no scratchpad pelo README (`iron-tool generate` criou a junção; `cargo fmt` deixou o `generated/mod.rs` igual ao commitado); build do zero em 132 s; 4 testes de tela passam; `cargo deny check` limpo; `target/` de 1,6 GB (registro `2026-11-09-08`)

### 0.3 Publicar e histórico público (FC-003, FC-008)

> Push só com a autorização do responsável. Remotos: `origin` = `conversa-desktop` (privado); `fmx` = `conversa-windows-fmx` (Delphi, só leitura; a `fmx/chamada` tem o `9678749`). Sem a `iron-conversa` publicada, nenhum outro computador nem o CI compila o app (risco R2 do doc 04).

- [x] Nome do repositório e o `origin`: `conversa-desktop`, privado; o remoto antigo renomeado para `fmx` ✔ 2026-11-09 (decisão 3)
- [x] Push da `iron` para o `conversa-desktop` (`git push -u origin iron`; vira a branch padrão) ✔ 2026-11-09
- [x] Push da branch `legado/abril-2026` e das tags `delphi-nova-base-final` e `legado-v1-final` para o `conversa-desktop` (`git push origin legado/abril-2026 delphi-nova-base-final legado-v1-final`) ✔ 2026-11-09 (responsável: "Pode enviar...")
- [ ] Publicar a branch `iron-conversa` do Iron, se o responsável e o autor do Iron quiserem ⛔ decisão deles (em 2026-11-09 ela ainda não tem mudanças: está no `db6f961`, que já existe no `e-rust/iron`; o push lá é do autor do Iron)
- [x] **Teste:** branch e tags no `origin` (`git ls-remote origin`) (FC-003) ✔ 2026-11-09: `iron`, `legado/abril-2026` (`9678749`), `legado-v1-final` (`9678749`), `delphi-nova-base-final` (`b1f5283`)
- [x] Conferir as branches `keen-buck` e `vigorous-lichterman` do FMX ✔ conferido em 2026-11-09 (doc 06 FC-008): não estão neste clone nem no `origin`; nada a apagar aqui
- [ ] Decidir sobre o fonte proprietário `src/fmx/FMX.Platform.Win.pas` no histórico público: reescrever o histórico (quebra clones) ou não ⛔ só com autorização do responsável
- [ ] **Teste:** decisão do histórico público registrada no histórico (FC-008)

### 0.4 Preparar o Iron e tirar a linha de base (FC-117)

> Depende da decisão 5. A worktree `iron-conversa` fica **sem mudanças** nesta seção: a linha de base é do `db6f961`.

- [x] Conferir o espaço livre no C: e parar abaixo de ~1 GB ✔ 2026-11-09 (38,3 GB livres antes; 38,1 GB depois)
- [x] `rustup target add wasm32-unknown-unknown` ✔ 2026-11-09
- [x] `cargo install cargo-ndk` ✔ 2026-11-09 (`cargo-ndk` 4.1.2, `--locked`, 34 s)
- [x] `rustup target add x86_64-linux-android` (o `cargo ndk -t x86_64` da bateria precisa dele) ✔ 2026-11-09
- [x] `ANDROID_NDK_HOME` apontando para o NDK `30.0.16248370` (`%LOCALAPPDATA%\Android\Sdk\ndk\30.0.16248370`) na sessão do shell que roda a bateria ✔ 2026-11-09: conferido com um crate vazio fora do projeto (`cargo check --target wasm32-unknown-unknown` e `cargo ndk -t x86_64 -P 26 check` passam); a variável não fica gravada no Windows
- [x] Conferir a worktree: `git -C C:\Users\danie\Desktop\GIT\iron-conversa status` limpo, branch `iron-conversa` e `git rev-parse HEAD` = `db6f961` ✔ 2026-11-09
- [x] Na `iron-conversa`: `cargo test --workspace --exclude iron-platform-winit` (anotar tempo, espaço usado e falhas) ✔ 2026-11-09: 1142 passam, 6 falham (1 do código no `iron-demos`, 5 da máquina no `iron-host`: sem Python, Java 8 no `PATH`); 480 s; `target/` de 22,6 GB
- [x] `cargo test --release -p iron-controls --test giant_screen` (anotar) ✔ 2026-11-09: passa, 67 s
- [x] `cargo check --target wasm32-unknown-unknown` de um crate de cada tipo (anotar quais e o resultado) ✔ 2026-11-09: os 8 (`iron-core`, `-controls-base`, `-controls`, `-controls-charts`, `-media`, `-vector`, `-platform-winit`, `iron`) passam
- [x] `cargo ndk -t x86_64 -P 26 check` de um crate de cada tipo (anotar quais e o resultado) ✔ 2026-11-09: os mesmos 8 passam
- [x] `cargo clean` na worktree no fim ✔ 2026-11-09 (24,9 GB)
- [x] Registrar no histórico (fluxo "Iron") o resultado de cada comando no `db6f961`, com tempos, espaço e as falhas que já existem ✔ registro `2026-11-09-05`
- [x] **Teste:** registro no histórico com o resultado de cada comando e as falhas preexistentes listadas (para não serem atribuídas às IR-nn depois) ✔ 2026-11-09
- [x] Combinado depois da rodada: sem mudança no Iron, os testes do Iron não rodam; a bateria só volta com uma IR de fato necessária, com aviso antes ✔ 2026-11-09 (responsável: "Não estamos alterando nada no iron, certo? Então não precisamos rodar testes no PROJETO IRON, certo?")
- [x] 🆕 Migrar o app do Iron para o Aylis (o Iron mudou de nome em 2026-11-12, e a `iron-conversa` saiu da máquina): a worktree `aylis-conversa` do `3255a77`, a junção `app/.aylis/sdk`, o `"sdk": ".aylis/sdk"` no `.aylisproj`, `iron` → `aylis` em todo o código, e o código gerado de novo (ADR 0005, registro `2026-11-13-01`) ✔ 0a2a3d7 (responsável: "Sim, migre")
- [x] **Teste:** `verificar.ps1` contra o Aylis: fmt, *clippy*, 570 testes e `cargo deny` ✔ 0a2a3d7

### 0.5 Protótipo P1: projeto Iron do app (FC-100, FC-007)
- [x] `app/Conversa.ironproj`: paleta de `docs/design/cores.md`, idioma pt-BR, ícone, publicação (FC-100) ✔ 2026-11-09 (criado pelo `iron-tool new` da `iron-conversa`; 63 cores: as 10 do tema do Iron apontando para os 53 tokens da `cores.md` §7.2, regra na nova §7.8; tema base `Windows 11 Light`; ícone = logo do web em 256×256)
- [x] `app/rust/`: lib + bin, `build.rs` com o `iron-build`, `src/main.rs` (doc 07 §2) ✔ 2026-11-09 (os perfis gerados saíram: num membro o cargo os ignora)
- [x] Iron pela worktree (`default-features = false`, só as *features* usadas), renderizador Direct2D no Windows ✔ 2026-11-09 (*feature* `tray`; `d2d` no bloco `iron:render`)
- [x] Janela principal vazia com o tema e o ícone de bandeja ✔ 2026-11-09 (`frmPrincipal` 1100×720; `trayIcone` com "Abrir Conversa" e "Sair do Conversa"; testes sem janela em `app/rust/tests/janela_principal.rs`)
- [x] Rodar `iron-tool generate` (ou "Gerar código" na IDE) e conferir que a linha do `iron` continua apontando para a `iron-conversa`; anotar qual dos dois caminhos ele respeita (`../../` na raiz ou `../../../../` no `app/rust/Cargo.toml`; doc 09 §1.8) ✔ 2026-11-09: **nenhum dos dois**; o gerador escreve `../.iron/sdk/crates/iron`, e `app/.iron/sdk` é a junção até a pasta de onde o `iron-tool` foi compilado (doc 09 §1.8 atualizado). Daí o `exclude = ["app/.iron"]` no `Cargo.toml` da raiz (sem ele, os crates do Iron viravam membros do *workspace*)
- [x] Anotar o tamanho do exe em *release*; registrar o P1 no histórico ✔ 2026-11-09: 10,2 MB (10.740.736 bytes, sem LTO nem `strip`; 11,8 MB em debug); registro `2026-11-09-08`
- [x] **Teste:** `cargo build`, `cargo build --release`, `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo fmt --check` passam (FC-100) ✔ 2026-11-09 (mais o `clippy` com `--features dev` e o `cargo deny check`; o `fmt` sem `--all`, que passaria pelo Iron)
- [x] **Teste:** 👤 a janela abre com a cor de fundo da paleta (app rodando: alguém olha, ou captura pelo `IRON_SNAPSHOT` do build `dev`) (FC-100) ✔ 2026-11-09 pela captura: 1650×1080 (150%), as 1710 amostras `#F5F5F5`
- [x] README → "Como compilar": `rustup` com a *toolchain* MSVC (Build Tools do Visual Studio), a worktree `C:\Users\danie\Desktop\GIT\iron-conversa` (caminho relativo usado pelo Cargo), `iron-tool`, os comandos do `CLAUDE.md`, a CA do mkcert no repositório do usuário, o disco (parar abaixo de ~1 GB; `cargo clean` no fim) (FC-007) ✔ 2026-11-09 (com o `iron-tool generate` que cria a junção e o `cargo fmt` depois)
- [x] `docs/desenvolvimento/servidor-de-dev.md`: trocar o que é do Delphi pelo do Rust (FC-007) ✔ 2026-11-09 (§2 com o resultado do P2; §6.1 com os números do P1)
- [x] **Teste:** 👤 seguindo o README num clone limpo, chega-se a `cargo test` passando e ao app abrindo (alguém olha a janela) (FC-007) ✔ 2026-11-09, no mesmo clone da 0.2: `cargo test` passa; o `conversa.exe` do clone abriu a janela "Conversa" em 0,75 s (respondendo, 61 MB) e fechou com código 0 pelo `WM_CLOSE`. Ninguém olhou a janela: a imagem conferida foi a captura do `IRON_SNAPSHOT` (fundo `#F5F5F5`, linha acima)

### 0.6 Protótipo P2: rede e tempo real (FC-118)

> Programa descartável em `ferramentas/`. Contas de teste: `docs/desenvolvimento/servidor-de-dev.md` §3 (as senhas nunca entram no repositório nem no registro).

- [x] `reqwest` com `rustls-platform-verifier`: `POST https://localhost/api/login` com uma conta de teste e o certificado do mkcert, **sem desligar nada**; registrar só o tamanho do token ✔ 2026-11-09 (`ferramentas/prototipo-rede/`; token de 172 caracteres; `https://[::1]` e o nome da máquina recusados com `NotValidForName`)
- [x] Conferir o que o verificador faz com a checagem de revogação que derruba o `curl` do Windows (lá, `curl --ssl-no-revoke`; aqui, a validação não pode cair) ✔ 2026-11-09: confere a revogação do certificado final e ignora "revogação desconhecida" (`rustls-platform-verifier` 0.7.1, `windows.rs:162-164, 459-466`)
- [x] `tokio-tungstenite` com o mesmo `rustls` em `wss://localhost/ws/`, mandando `{"tipo":1,"token":…}` com o `tipo` como número (§6.5) ✔ 2026-11-09 (101 em 5–17 ms; WS 60 do próprio usuário em 0–11 ms)
- [x] ⚠️ Avisar antes: mandar uma mensagem pelo web com outra conta de teste e conferir o WS 2 no protótipo ✔ 2026-11-09 (avisado no chat; mandada pela API da `teste.android.c` para a `teste.android.a`; WS 2 de 93 bytes nas duas conexões)
- [x] Ficar 5 min ocioso (*ping*) e conferir que a conexão continua (o que o servidor faz com *ping*: `ferramentas/prototipo-ws/`; doc 01 §1 e §6.7) ✔ 2026-11-09: mais de 6 min; sem ping próprio, o servidor manda ping de 0 bytes a cada 101–104 s (doc 01 §6.7 e pegadinha 120 atualizados)
- [x] `docker restart api` e conferir a reconexão (cuidado com as variáveis antigas do *docker compose* no shell: `docs/desenvolvimento/servidor-de-dev.md`) ✔ 2026-11-09: reconexão em 1,2 s, ou 502 do nginx na 1ª tentativa e conexão 2,4 s depois
- [x] Levar o resultado à janela do P1 por `Poster::post_to` ✔ 2026-11-09: `app/rust/examples/rede_na_janela.rs` (`GET /api/usuario/permissoes` sem token num runtime do tokio em thread própria; 401 no título da janela em 0,94 s; registro `2026-11-09-08`)
- [x] Decidir entre `rustls-platform-verifier` e `rustls-native-certs` e registrar o motivo ✔ 2026-11-09: `rustls-platform-verifier`, com o `ring` (registro `2026-11-09-07`)
- [x] Registrar as provas no histórico ✔ registro `2026-11-09-07` e `ferramentas/prototipo-rede/LEIA.md`
- [x] **Teste:** as quatro provas registradas (login com o mkcert sem desligar a validação; WS 2 recebido; 5 min ocioso; `docker restart api`), com o comportamento da checagem de revogação e a decisão do verificador ✔ 2026-11-09

### 0.7 Protótipo P3: mídia das chamadas e ADR 0004 (FC-119)

> Depende da decisão 7 e da 0.6. Programa descartável em `ferramentas/`. A IR-24 só entra se a reserva B for testada. A libwebrtc soma dezenas de MB ao `target/`.

- [x] Conferir o espaço no C: antes de baixar a libwebrtc; parar abaixo de ~1 GB ✔ 2026-11-09 (conferido antes de cada build longo: 17,6 GB livres com o binário já no cache; o `target/` do protótipo chegou a 4,5 GB em debug e mais 1,1 GB em *release*; com o disco perto dos 10 GB, os dois foram apagados com `cargo clean`)
- [x] Opção A: crates `libwebrtc`/`webrtc-sys` da LiveKit, com o binário em versão e SHA-256 fixos (ou de um cache próprio por `LK_CUSTOM_WEBRTC`) ✔ 2026-11-09: `libwebrtc` `=0.4.0` (`webrtc-sys` 0.3.53, `WEBRTC_TAG` `webrtc-a545de4`) e o cache conferido pelo `ferramentas/prototipo-midia/baixar-webrtc.ps1` (o `build.rs` da LiveKit baixaria sem conferir nada); `+crt-static` obrigatório (a libwebrtc vem com `/MT`)
- [ ] ⛔ Windows SDK 10.0.26100 (Visual Studio Installer, com administrador; o responsável instala): o binário foi compilado com ele e a ponte em C++ não compila com o 10.0.22621 desta máquina. Até lá, o contorno `NTDDI_WIN11_GE` do `.cargo/config.toml` do protótipo
- [x] Loopback sem chamada: tom de 440 Hz e vídeo sintético publicados por WHIP e assistidos por WHEP pelo TURN, num caminho fora de `call-*` (sem gravação, sem toque, sem microfone nem câmera) ✔ 2026-11-09: H264 (OpenH264 → FFmpeg) e VP9 (libvpx), par `relay/udp`, 0 pacotes perdidos, o tom de volta em 439,9 Hz; o MediaMTX aceitou `(H264, Opus)` e `(VP9, Opus)` (`ferramentas/prototipo-midia/LEIA.md`)
- [x] O TURN em endereço de loopback não serve à libwebrtc nativa: com `https://localhost`, o `/api/ice` manda `turn:localhost:3478` e a coleta não acha candidato nenhum (o loopback fica fora da coleta e a ponte não deixa mudar isso); pelo IP da placa (`--turn-host 192.168.2.6` no protótipo), funciona. Para a chamada de teste com o web: servidor de desenvolvimento por um endereço da rede local, com o certificado do mkcert cobrindo esse nome ✔ 2026-11-09 (conferido, nada mudado): o certificado do mkcert, gerado pelo `conversa/bin/setup-cert.bat` com o IP digitado, já cobre `localhost`, `127.0.0.1` e `192.168.2.5`, o IP antigo desta máquina (hoje `.6`). Para o P3 não precisa mexer: o web fica em `https://localhost` e o protótipo usa `--turn-host`. Para o app (6.3), que não reescreve o TURN, fica: rodar de novo o `setup-cert.bat` com o IP atual, ou reservar o `.5` no DHCP do roteador (registro `2026-11-09-10`)
- [ ] Sinalização própria por `reqwest`: `GET /api/ice`, publicar o microfone por WHIP via TURN numa chamada criada pelo web e assistir o web por WHEP, com alto-falante (K `core/webrtc` `FabricaWebRtc.kt`, `ClienteWhipWhep.kt`, `SdpOpus.kt`; W `stores/call.ts`) — a sinalização já passou no loopback; falta o microfone numa chamada de verdade (⚠️ aviso antes)
- [ ] Áudio pelo ADM com cancelamento de eco: conferir se dá sem o resto do SDK da LiveKit (ou com o crate `livekit` só para o áudio) — o ADM do sistema sobe pela `libwebrtc` sozinha (`acquire_platform_adm`, sem abrir o microfone) e diz ter AEC do aparelho (`builtin_aec_is_available` = `true`); falta ouvir
- [x] Vídeo do web num `FrameSink` (`VideoPlayer::sink`, contorno da IR-25) ✔ 2026-11-09: o caminho WHEP → `FrameSink` provado com o vídeo sintético do loopback (`loopback --janela`; `ferramentas/prototipo-midia/src/janela.rs`). O Iron entra só para leitura: form montado no código, a mídia noutra thread. Quadros I420 → BGRA pela libyuv da libwebrtc em 0,12–0,14 ms. H264 143/143 e VP9 79/79 quadros na janela; a captura do `IRON_SNAPSHOT` mostra o vídeo com as cores certas; fechar a janela no meio encerra as sessões (registro `2026-11-09-11`). O vídeo da **câmera** do web fica no 👤 abaixo
- [x] `cargo deny check` com as licenças (Apache-2.0 da LiveKit, BSD-3 da libwebrtc); anotar o tamanho que o binário soma ao instalador e o tempo de build ✔ 2026-11-09: `cargo deny check licenses bans sources` limpo no protótipo (só os crates); exe *release* de 22,9 MB (9,5 MB comprimido; o app do P1 tem 10,2 MB); build *release* do zero em 83 s com o binário já no cache; cache da libwebrtc com 537 MB (o zip tem 109 MB)
- [x] Licença do que vem **dentro** do binário (o `cargo deny` não vê): o `LICENSE.md` dele lista 26 componentes, entre eles o **FFmpeg** (decodificador H.264; `ffmpeg_branding = "Chrome"`, `rtc_use_h264 = true`), LGPL, contra a regra "nada de GPL/LGPL ligado ao app", e o OpenH264 (BSD-2, mas sem a licença de patentes do binário da Cisco) ✔ 2026-11-09: **exceção aceita** pelo responsável ("Ok, prossiga, pode fazer"), com as condições do ADR 0004 (app MIT de código aberto e reproduzível; o `LICENSE.md` do binário nos avisos de terceiros, 9.5; rever as patentes e a libwebrtc sem H.264 antes do primeiro instalador publicado); `CLAUDE.md` e `deny.toml` atualizados (registro `2026-11-09-10`)
- [ ] ⚠️ **Avisar o responsável antes da chamada de teste:** é uma chamada entre duas contas de teste e toca como chamada real
- [ ] 👤 Chamada desktop ↔ web em redes diferentes pelo TURN, áudio nos dois sentidos, com alto-falante: o outro lado não ouve eco (só se prova com uma pessoa ouvindo em cada ponta)
- [ ] 👤 Vídeo da câmera nos dois sentidos, o remoto no `FrameSink` (alguém olha as duas telas); tela só por ação explícita
- [ ] Conferir a gravação no MediaMTX do servidor de desenvolvimento (H264 ou VP9 + Opus)
- [ ] Se A falhar (AEC sem o SDK, binário, licença): protótipo da B (WebView2 com a página de chamada do web; IR-24 na worktree) ⛔ a B exige uma rota "chamada embutida" no web (outro repositório: aprovação do responsável)
- [ ] Escrever o resultado no ADR 0004 e mudar o status (A aceita, ou a B escolhida com o motivo); registrar no histórico
- [ ] **Teste:** os 6 critérios do ADR 0004 passam: áudio nos dois sentidos desktop ↔ web em redes diferentes pelo TURN; **sem eco** com alto-falante; vídeo nos dois sentidos com o remoto no `FrameSink` e tela só por ação explícita; gravação no MediaMTX; binário com versão e SHA-256 fixos e `cargo deny` limpo; tamanho do instalador e tempo de build registrados

### 0.8 Protótipo P4: áudio gravado no web (FC-120)
- [x] Gravar no web um `audio-<ts>.webm` (Opus) com uma conta de teste e separar um `.ogg`/`.opus` de teste (W `composables/useAudioRecording.ts`) ✔ 2026-11-09, sem microfone e sem mensagem: a mesma chamada do web (`new MediaRecorder(stream)` sem opções, `start(250)`), no Chromium 152 do navegador do app, sobre um tom sintético de 440, 880 e 660 Hz (`ferramentas/prototipo-audio/gravador/`). Saiu `audio/webm;codecs=opus`, estéreo, 47.639 bytes, sem duração. O Chromium não grava Ogg (`isTypeSupported` falso) e o Firefox não está instalado, então o `.opus` é o mesmo Opus passado para Ogg pelo protótipo (`amostras/`). O áudio de voz de uma conta de teste fica para o 👤 abaixo
- [x] Programa de teste em `ferramentas/` tocando no `MediaPlayer` do Iron pelos caminhos da IR-07: feature `mkv` do symphonia + decodificador Opus por *binding* da libopus ou em Rust ✔ 2026-11-09: `ferramentas/prototipo-audio/` (membro do *workspace*). Usa o symphonia 0.5 com `mkv` e `ogg` e a **`unsafe-libopus`** (libopus em Rust: sem C nem CMake, sem símbolos C que briguem com a libwebrtc). A `FonteOpus` é uma `AudioSource` do `iron-media`, tocada pelo `AudioPlayer::open`, o motor do `MediaPlayer`; o componente `MediaPlayer` só toca com a IR-07, porque abre pelo `SymphoniaSource`, que diz "codec de áudio não suportado". Pelo `AudioPlayer`, no mudo: duração de 2,940 s, posição certa, busca e `on_end` aos 1,942 s (esperado 1,940)
- [x] Conferir a duração (a gravação WebM do navegador não traz a duração: doc 03 ANX-10) e a licença (libopus BSD-3) ✔ 2026-11-09: a duração é contada pela soma das amostras dos pacotes (2,940 s, igual ao decodificado), sem decodificar, em 0,4 ms. A busca reabre e pula pacotes, com 80 ms de *pre-roll*, e erra 0,00 ms para a frente e para trás. Licenças: `unsafe-libopus` e `ogg` BSD-3, `symphonia-format-mkv` MPL-2.0; `cargo deny check licenses bans sources` limpo
- [x] Registrar o caminho escolhido na IR-07 do doc 09 e no histórico ✔ 2026-11-09 (doc 09 IR-07: caminho e contorno; registro `2026-11-09-12`)
- [ ] **Teste:** 👤 um áudio do web toca com posição e duração certas no programa de teste (alguém ouve): `cargo run -p prototipo-audio -- player <arquivo> --ouvir`, com as amostras e com um áudio de voz gravado no web por uma conta de teste

### 0.9 Pedidos ao servidor e ao web (doc 08 §5) — ⛔ abrir *issues* depende de aprovação do responsável (decisão 8)
- [ ] 1 · S2 + S18 — push e presença por aparelho; o desktop conectado (mesmo "ausente") não pode segurar o push dos outros ⛔ aprovação
- [ ] 2 · S13 — sessão sem renovação nem logout (*refresh token*, `POST /logout`) ⛔ aprovação
- [ ] 3 · 🔒 S4 (MediaMTX e `GET /anexo`), S45 (identificador do anexo), S22 (tipo 63 com conversa alheia), S28 (itens 1, 5 e 8), S29, S39, S40 (itens 2 e 3), S36 ⛔ aprovação
- [ ] 4 · S43, S44, S47, S48, S3 — coerência entre os aparelhos do mesmo usuário ⛔ aprovação
- [ ] 5 · S7, S8, S9, S11, S12, S14, S17, S41, S27, S46 — robustez ⛔ aprovação
- [ ] 6 · S1, S5, S6, S10, S15, S16, S19, S20, S21, S25, S26, S30, S31, S32, S33, S34, S35, S37, S38, S40 (itens 1 e 4), S42, S49 — higiene e evolução ⛔ aprovação
- [ ] Web: W1 (pesquisa com `v-html` sem escapar), W2 (logout não apaga rascunhos nem resumos), W3 (nunca chama `POST /anexo/confirmar`), W4 (textos sem acento), W5 (logout não limpa o `token_fcm`) ⛔ aprovação (outro repositório)
- [ ] Levar S43–S49 para o doc 08 do Android e atualizar as referências antigas S17–S24 dos docs de outubro (doc 08 §6 item 4) ⛔ outro repositório e decisão do responsável
- [ ] **Teste:** cada pedido aprovado aberto, com o link anotado no doc 08 ⛔ depende da aprovação

---
## Etapa 1 — Fundação (F0)

> Bloco C (FC-101–FC-116) e, do Bloco L, o FC-953 (o crate de registro), o começo do FC-950 (testes) e do FC-958 (segurança). Iron: IR-28, IR-16, IR-18, IR-23 (manifesto e AUMID).
> **Entrega (doc 07 §7):** *workspace* com o app Iron vazio (tema, janela, bandeja), registro com redação, preferências, sessão DPAPI, `ConversaApi` tipada, `RealtimeClient` conectando **com reconexão**, SQLite, testes e *clippy* rodando.
> **Ordem corrigida:** o FC-953 (registro) vem antes do FC-107 (o cliente HTTP depende dele); o FC-105 vem depois do FC-107 e do FC-111 (a fila o lista antes deles).

### 1.1 Iron da etapa (IR-28, IR-16, IR-18, IR-23)
- [x] Conferir o espaço no C: (parar abaixo de ~1 GB) e que a `iron-conversa` está limpa, no commit da linha de base da 0.4 ✔ 2026-11-09: 36,4 GB livres; `iron-conversa` limpa no `db6f961`
> **2026-11-09:** as quatro IR abaixo mexem no Iron. Cada uma pede a bateria "antes do commit" do Iron (o `target/` dela passou de 24,9 GB na 0.4, e roda por horas) e a autorização do commit (decisão 4). Até o responsável pedir, o app segue pelos contornos da última linha desta seção.
- [ ] IR-28 no Iron (worktree `iron-conversa`): ferramenta `ui_snapshot(form)` no `McpServer` (`iron-remote`, `mcp/mod.rs`) com `ui.render_png`, a janela em PNG para um agente ver o app sem a IDE; teste; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável
- [ ] IR-16 no Iron (worktree `iron-conversa`): `Application::single_instance(id)` (se já há uma instância, manda os argumentos e sai) e `on_second_instance(args)` na primeira, que traz a janela; no Windows, *mutex* nomeado por sessão + janela de mensagem/`WM_COPYDATA` (ou *named pipe*); com nome no registro; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-18 no Iron (worktree `iron-conversa`): serviço `SystemEvents` (componente não visual, classe nova completa: doc 09 §1.4) com `on_suspend`, `on_resume`, `on_session_lock`, `on_session_unlock`, `idle_seconds()`, `on_network_changed` e `quiet_hours()`; o núcleo só com a *trait* em `platform.rs`, o Windows em `iron-platform-winit` (`WM_POWERBROADCAST`, `WTSRegisterSessionNotification`, `GetLastInputInfo`, `NotifyAddrChange`/`INetworkListManager`, `SHQueryUserNotificationState`); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-23 (parte P1) no Iron (worktree `iron-conversa`): manifesto do Windows (PerMonitorV2, `supportedOS` Windows 10/11, `asInvoker`) e `SetCurrentProcessExplicitAppUserModelID` pelo `iron-build`/`iron-tools` (o AUMID no atalho do instalador fica na Etapa 9); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] Para cada IR ainda sem commit autorizado, usar no app o contorno do doc 09 §2 (IR-16: *mutex* + `WM_COPYDATA` pelo `hwnd`; IR-18: `on_message` do `hwnd`; IR-23: manifesto pelo `build.rs` do app; IR-28: `IRON_SNAPSHOT` com o build `dev`) e anotar no histórico qual foi usado
- [ ] **Teste:** a bateria do Iron passa com as quatro IR, sem falha nova em relação à linha de base da 0.4; as quatro estão no `AJUSTES-PENDENTES.md`
- [ ] **Teste:** um agente obtém o PNG da janela do app pelo `ui_snapshot` do `McpServer` (IR-28)

### 1.2 Crates do *workspace* (FC-101)
- [x] Criar os 11 crates do doc 07 §2 em `crates/` (`conversa-modelo`, `conversa-rede`, `conversa-banco`, `conversa-sessao`, `conversa-registro`, `conversa-dados`, `conversa-midia`, `conversa-webrtc`, `conversa-chamada`, `conversa-sistema`, `conversa-testes`), cada um com um teste ✔ b9fb252: o teste de cada um confere a própria regra de dependência; o `conversa-modelo` ganha o `Relogio`
- [x] Regras de dependência nos `Cargo.toml`: `modelo` sem dependência interna; `rede`, `banco`, `sessao` e `registro` só de `modelo`; `dados` junta os quatro; `midia`, `webrtc` e `chamada` usam `dados`; só o `app/` depende do `iron` (além do `iron-media` em `midia`/`webrtc`) (doc 07 D6; K `CLAUDE.md` "Estrutura dos módulos") ✔ b9fb252, em `crates/regras-de-dependencia.rs`, que cada crate inclui no teste. Acrescentados: `sistema` só de `modelo` e `registro`; a `chamada` também usa a `midia` e o `webrtc` (o `GerenciadorChamadas` é o dono da mídia); o `testes` usa todos
- [x] `conversa-testes`: leitura das *fixtures* de `testes/fixtures/` e relógio controlado (K `core/testing` `Testes.kt`) ✔ b9fb252: `fixtures::ler`/`ler_json`/`nomes` (só nomes simples, sem `..`) e `RelogioControlado`; o tempo dos *timers* é o do tokio (`start_paused`)
- [x] `conversa-testes`: *fakes* da `ConversaApi` e do socket — o da `ConversaApi` ✔ 2026-11-09 (registro `2026-11-09-20`): o `ServidorHttpFalso` (≈ `MockWebServer`; o cliente de verdade aponta para ele) e o `RegistroCapturado` (o `tracing` do teste sem a redação); o do socket ✔ 5619f03 (registro `2026-11-10-01`): o `SocketFalso` (um `AbrirSocket` que abre um fluxo na memória com um servidor WebSocket de verdade do outro lado: recusar, segurar a abertura, mandar, fechar, cair, silenciar, contar os abertos)
- [x] **Teste:** `cargo tree` confirma as regras (nenhum crate do núcleo puxa o `iron`), sem ciclos; `cargo test --workspace` passa sem abrir janela ✔ b9fb252 (registro `2026-11-09-14`)

### 1.3 Qualidade automática e CI (FC-102)
- [x] Script `ferramentas/verificar.ps1` (nome a decidir) que roda `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (com os testes de tela sem janela, `app()` do Iron) e `cargo deny check` ✔ 26b0481: roda os quatro mesmo depois de uma falha (`-Parar` para no primeiro), sai com 1 se algum falhou e não começa com menos de 1 GB livre
- [x] Registrar no histórico como um agente vê a janela nos testes manuais: `ui_snapshot` da IR-28 (ou o `IRON_SNAPSHOT` do build `dev`, enquanto a IR-28 não tiver commit) ✔ 26b0481 (registro `2026-11-09-15`): o `IRON_SNAPSHOT`; com a IDE aberta pelo MCP `iron-sessao`, também o `app_command` `{"cmd": "tree"}`
- [ ] O mesmo script no GitHub Actions (`windows-latest`; modelo: K `.github/workflows/android.yml`) ⛔ só com a `iron-conversa` acessível ao CI (FC-003; doc 06 "Dúvidas" 13)
- [x] **Teste:** o script sai com erro quando um teste falha e quando há aviso do *clippy* (provocar cada caso de propósito e desfazer) ✔ 26b0481 (registro `2026-11-09-15`): limpo → 0; teste falhando → 1; variável sem uso → 1 (só o *clippy* pega; os testes passam)
- [ ] **Teste:** um PR mostra o status do CI ⛔ quando o CI existir

### 1.4 Registro do app: o crate (FC-953, DSK-21)

> A parte P0 (redação) é da F0; a tela "Registro do app" é P1 e fica na Etapa 8. Vem antes do FC-107, que registra cada requisição.

- [x] `conversa-registro`: `tracing` → arquivo diário em `%LOCALAPPDATA%\Conversa\registro\AAAA-MM-DD.log`, com rotação (o Kotlin guarda 7 dias, até 60 MB) (K `core/registro` `ArquivosDoRegistro.kt` + teste) ✔ 4f98e4c (registro `2026-11-09-16`): a camada do `tracing` (`CamadaDoRegistro`), fila com uma thread que grava, partes de 5 MB (`AAAA-MM-DD.2.log`), 7 dias e 60 MB; o dia é o do fuso local; o zip para enviar fica com a tela (Etapa 8)
- [x] `Sigilo`: redação de token, senha e conteúdo de mensagem **por padrão** (K `Sigilo.kt` + teste) ✔ 4f98e4c: os segredos em uso, `Bearer …` e as chaves sensíveis em toda linha; os campos do `tracing` de nome sensível (`texto`, `conteudo`, `senha`, `token`, `sdp`…) saem `***` seja qual for o valor; `Sigiloso` para valores avulsos
- [x] `ResumoDoErro` (classe, mensagem, causas) (K `ResumoDoErro.kt` + teste) e *panic* com a pilha no registro ✔ 4f98e4c: `resumo_do_erro` (o tipo vai só no erro de fora: o Rust não tem o tipo das causas) e `Registro::capturar_panicos`, que grava na hora e desiste do arquivo em 1 s se a trava estiver presa
- [x] O que entra no registro: HTTP (tempos, status), tempo real (eventos sem conteúdo), sessão, sincronização, fila, notificações, chamadas e mídia (ICE, WHIP/WHEP), energia, rede e sessão do Windows; nunca token, senha nem conteúdo de mensagem ✔ 4f98e4c: a convenção na documentação do crate (`lib.rs`); cada etapa registra o seu
- [x] **Teste:** um token, uma senha e um texto de mensagem não aparecem no arquivo (teste de redação) ✔ 4f98e4c: `tests/redacao.rs`, provocado sem o token no `Sigilo` e sem esconder os campos (os dois falham)
- [x] **Teste:** um *panic* provocado fica registrado com a pilha ✔ 4f98e4c: `tests/panico.rs` (mensagem, lugar, pilha com a função, e o token escondido)

### 1.5 Composição e ponte do núcleo para o Iron (FC-103)
- [x] `app/rust/src/main.rs`: runtime `tokio` *multi-thread* criado antes do Iron (doc 07 D7) ✔ b9c262c (registro `2026-11-09-17`): o registro, o `tokio` (threads `tokio`), o `Nucleo` e o Iron; no fim, `shutdown_timeout` de 2 s e `descarregar`. O executável abriu, o X fechou, e o registro guardou o "o app fechou"
- [x] `Nucleo::montar(handle, config)` em `conversa-dados`, com os repositórios, o socket e as chamadas (o que ainda não existe é ligado na etapa dele) ✔ b9c262c: por enquanto o runtime e o registro (`ConfigDoNucleo`); as telas o pegam do `Ui` (`telas::nucleo`, `app_com`)
- [x] `watch` para o estado atual e `broadcast` para os eventos (doc 07 D8) ✔ b9c262c: `Estado<T>` (guarda o valor sem assinante; valor igual não avisa) e `Eventos<T>` (64 na fila)
- [x] Uma ponte por form em `app/rust/src/telas/`: assina os canais, entrega por `Poster::post_to` e para quando o form fecha (doc 07 §3.8) ✔ b9c262c: a `Ponte`, no `Data` do form. O `post_to` do Iron **não** devolve falso (descarta calado): quem para é o `Drop` da ponte, com o form liberado, e o `close` só esconde (o form que para ao fechar chama `ui.free`). Mudanças seguidas viram uma entrega, com o valor mais novo
- [x] Um *ViewModel* por tela (struct + canal), handlers sem E/S; estado de tela Carregando/Conteúdo/Vazio/Erro (≈ K `core/ui` `UiState.kt`; eventos únicos ≈ `EventosUnicos.kt`); CPU pesado sem rede em `iron::background` ✔ b9c262c: `EstadoDaTela` e o `ExemploViewModel` (as últimas linhas do registro, o disco num `spawn_blocking`); eventos únicos = `Eventos` + `Ponte::eventos`; a regra do `iron::background` na documentação de `telas`
- [x] **Teste:** tela de exemplo com teste sem janela: o estado muda no núcleo e a tela mostra; fechar o form encerra a tarefa da ponte sem vazamento nem *panic* ✔ b9c262c: `tests/tela_de_exemplo.rs` (o `frmExemplo`: linha nova + "Recarregar"; fechar libera o form e zera as tarefas do `tokio`) e `tests/ponte.rs` (provocado: sem o `Drop`, a tarefa fica viva; sem a fila de uma, 359 entregas para mil mudanças)

### 1.6 Design: paleta, textos e componentes base (FC-104, GER-01, GER-03, GER-07)
- [x] Tokens de `docs/design/cores.md` §7 na paleta do `Conversa.ironproj` (claro; escuro como proposta) (K `core/ui` `Cores.kt`, `Tema.kt`) ✔ 2084d96 (registro `2026-11-09-18`): a paleta já vinha da 0.5; entraram o `ausente` (`#FFB300`, provisório, cores.md §9 pergunta 18), o `presence_away` e o `danger_soft` (o `erro` a 10 %/16 %, sem cor nova)
- [x] `locales/pt-BR.json` com os textos do web, acentuados (doc 03 §6; o web tem textos sem acento: W4) ✔ 2084d96: os 47 textos das telas de hoje (forms, `tr("...")` do código e o menu da bandeja), com o valor igual ao texto; cada tela nova traz os dela do doc 03 §6, e o teste `textos_e_cores` cobra
- [x] Avatar: inicial pelo grafema (emoji incluso), cor estável, volta para a inicial quando a imagem falha (GER-07; `Avatar` do Iron com `presence`; K `Avatar.kt`) ✔ 2084d96: a classe `AvatarConversa` do app (`componentes/avatar.rs`, criada pelo código), com o grafema do `unicode-segmentation`, o emoji do grupo, a foto cortada no círculo, as cores `avatar_fundo`/`avatar_letra` e a bolinha de presença; o `Avatar` do Iron não serve (IR-31)
- [x] Diálogo de confirmação com variante perigo, foco em "Cancelar", Esc e Enter (GER-03; `MessageDialog`; K `Dialogos.kt`; W `components/DialogoConfirmacao.vue`) ✔ 2084d96: o `frmConfirmacao` do projeto e o `componentes::dialogos` (`confirmar`, `avisar`; os dois textos trocáveis; um diálogo novo responde "não" ao anterior); o `MessageDialog` não serve (IR-31)
- [x] Faixa de aviso não modal (GER-01; `Banner`/`Snackbar`; K `AvisosGlobais.kt`) e os componentes de estado Carregando/Vazio/Erro ✔ 2084d96: `componentes::faixa` no `Banner` (até o ×; uma nova toma o lugar) e o `PainelDeEstado`, o `frmEstado` embutido na tela (`mostrar` recebe o `EstadoDaTela` da ponte; "Tentar de novo" quando a tela sabe tentar)
- [x] Tela de exemplo com todos os componentes ✔ 2084d96: o `frmComponentes` (a vitrine; nenhum menu leva a ela) e o exemplo `vitrine`, que abre a janela num estado e fecha sozinho
- [x] **Teste:** a tela de exemplo passa no teste sem janela e na captura (`ui_snapshot` ou `IRON_SNAPSHOT`) ✔ 2084d96: `tests/componentes.rs` (8: avatares no canvas que grava, foco e Esc/Enter dos diálogos, o × da faixa e o "Tentar de novo" clicados onde foram desenhados, os estados, fechar libera); a captura pelo `IRON_SNAPSHOT` mostrou três ajustes (o painel embutido cobria o cartão, o diálogo branco e o "Cancelar" discreto do web), feitos e conferidos
- [x] **Teste:** nenhum literal de cor nos forms e no código (só nomes da paleta) e nenhum texto de interface fora do `locales` (`grep`) ✔ 2084d96: `tests/textos_e_cores.rs` (a lista de textos é a do Iron, a mesma do "Atualizar traduções"; setters de texto com literal; `#hex` nos forms e `Color::rgb`/`from_hex`/`"#…"` no código)

### 1.7 TLS correto (FC-106, DSK-02)
- [x] `conversa-rede`: `rustls` com as raízes do sistema, pelo verificador escolhido na 0.6, para a CA do mkcert valer no desenvolvimento (K `core/network` `ConfiancaServidor.kt` + teste) ✔ 2a2d397 (registro `2026-11-09-19`): `conversa_rede::tls::Tls::do_sistema`, com o `ring` na própria configuração (nada instalado no processo) e o `rustls-platform-verifier`; TLS 1.2 e 1.3, sem ALPN. A confiança no primeiro uso do Kotlin (só no debug de lá) não entra: aqui a validação nunca cai, e o caminho é a CA do mkcert
- [x] O mesmo verificador no `reqwest` e no `tokio-tungstenite` ✔ 2a2d397: `Tls::cliente_http` (o `ClientConfig` pronto no `reqwest`) e `Tls::abrir_websocket` (TCP → `tokio-rustls` → *upgrade*), com um prazo de 10 s; o `Tls::conectar` serve à mídia depois
- [x] Certificado não confiável → mensagem clara com o guia do mkcert ✔ 2a2d397: o núcleo diz o motivo (`CertificadoRecusado`: autoridade desconhecida, outro endereço, fora da validade, revogado, outro), achado nas causas do erro do `reqwest` e do `tokio-rustls`; o app monta o aviso (`mensagens::certificado_recusado`: título, mensagem com o endereço e o guia, pelo catálogo). A tela "Servidor" da 1.13 mostra
- [x] **Certificado sempre validado:** nenhum `danger_accept_invalid_certs` nem verificador próprio que aceite tudo ✔ 2a2d397
- [x] **Teste:** conecta ao servidor de desenvolvimento com a CA instalada; um teste automatizado recusa, com a mensagem, um servidor TLS local de certificado autoassinado ✔ 2a2d397: `crates/conversa-rede/tests/tls.rs` (certificado gerado na hora pelo `rcgen`: o REST e o WebSocket recusam com "autoridade desconhecida", e o servidor não vê nenhum *handshake* terminar) e `mensagens.rs` (a mensagem de cada motivo, com o guia do mkcert); o do servidor de desenvolvimento roda com `--ignored` (401 pelo REST, *upgrade* do WebSocket, `[::1]` recusado como "outro endereço"): passou
- [x] **Teste:** `grep` sem `danger_` no código ✔ 2a2d397: `tests/certificado_sempre_validado.rs` procura no código Rust do *workspace* `danger_accept`, `.dangerous(`, `::danger`, `ServerCertVerifier`/`Verified`, `accept_invalid` e `NoCertificateVerification` (fora dos comentários); provocado com um `danger_accept_invalid_certs(true)`, falhou, e foi desfeito

### 1.8 Cliente HTTP (FC-107)
- [x] **Um** `reqwest::Client` para REST, WHIP/WHEP, downloads e uploads em *streaming*, com o `rustls` da 1.7 ✔ 6482058 (registro `2026-11-09-20`): `conversa_rede::http::ClienteHttp` sobre o `Tls::cliente_http`, HTTP/1.1, sem seguir redirecionamento; `enviar` devolve a `Resposta` com o corpo por ler aos pedaços (`parte`), e `Requisicao::corpo_em_partes` manda um *stream* com o `Content-Length` (o PUT assinado do MinIO exige)
- [x] `Authorization: Bearer` por camada (K `Interceptadores.kt`), **nunca** nas URLs assinadas; UTF-8; *query* codificada; *timeouts*; repetição só nos métodos idempotentes ✔ 6482058: o token só vai à API do servidor configurado (esquema, servidor, porta e caminho embaixo de `/api/`) e nunca nas rotas `publica()`; o `Authorization` não entra por fora da camada; a base da API é lida a cada requisição (trocar o servidor vale na seguinte); a *query* em UTF-8 com `%20`; 15 s para conectar, 30 s por leitura, 50 s de conexão ociosa (o nginx fecha com 65 s); repetição só de GET e HEAD, só quando a conexão falhou antes da resposta (neste servidor o PUT cria)
- [x] `ConversaApi` tipada com as rotas do doc 01 (K `core/network` `ConversaApi.kt`): o esqueleto e as rotas de sessão aqui; cada etapa acrescenta as rotas que usa ✔ 6482058: `login` (sem token na resposta = resposta inválida), `cadastro`, `cadastrar` e `minhas_permissoes`, com os DTOs da sessão (`dto::sessao`) e o `Token`, cujo `Debug` não mostra o valor
- [x] Cada requisição no registro com tempo e status, **sem token nem corpo** (K `RegistroHttp.kt`) ✔ 6482058: uma linha quando a resposta acaba (método, `resumo_da_url` com só os valores numéricos da *query*, status, tempo e tamanhos), `debug`/`info`/`warn` pelo status; o erro do JSON sem os textos que vieram; o erro do `reqwest` sem a URL
- [x] Testes com servidor HTTP falso local, portados de K `RedeTest.kt` ✔ 6482058: `crates/conversa-rede/tests/http.rs` (21) sobre o `ServidorHttpFalso` do `conversa-testes`, mais o `--ignored` contra o servidor de desenvolvimento (passou)
- [x] **Teste:** sucesso, 401, `{error}`, HTML 502, 503, *timeout*, JSON inválido, acentos e emoji de ida e volta passam; o registro de um teste não contém o token ✔ 6482058: todos esses e mais o token fora do storage, do WHIP e de outro servidor, o redirecionamento não seguido, o GET repetido e o POST não, o servidor fora do ar e o download e o upload em partes; o registro (com as linhas do `hyper_util`) sem o token, o `Bearer`, a senha, a assinatura e o texto pesquisado. Provocado: o token num campo do registro e o token mandado ao storage (os testes falham)

### 1.9 Tratamento de erro padrão (FC-109, GER-09)
- [x] `ErroApi` em `conversa-rede` (K `core/network` `ErroApi.kt`): o erro do servidor é `{error}` (doc 01 §3) ✔ 3f13774 (registro `2026-11-09-21`): `ErroApi::classificar(FalhaHttp, Rota)` com a `Rota` (autenticada, pública ou o login); a `ConversaApi` devolve `ErroApi`; `texto_do_servidor()` só quando o `{error}` é para a pessoa
- [x] 401 → evento global "sessão expirada" (rotas públicas não disparam) e **fechar o socket antes de tudo** (doc 08 §2.2 item 3) ✔ 3f13774: `AvisoDeSessao` (`antes_de_tudo` roda na hora, antes de o erro voltar: o `RealtimeClient` da 1.14 fecha o socket ali; `assinar` para o resto do app); o `ClienteHttp` avisa no 401 de uma requisição que levou o token, um aviso por token, e não avisa se o token já foi trocado no meio (login novo)
- [x] HTML do nginx (502/504) → "Servidor indisponível"; 503 do login (limite do nginx, HTML) e 429 → "aguarde" (S14); 403 de permissão de uso → a mensagem do servidor (GER-09); 400/404/500 → mensagem amigável + registro ✔ 3f13774: os textos do Kotlin em `app/rust/src/mensagens.rs` (`erro_api`, pelo catálogo); o 5xx, a validação de esquema, o JSON malformado e a rota inexistente ficam com a mensagem própria e vão ao registro sem os valores entre aspas
- [x] **Teste:** um teste de mapeamento por caso ✔ 3f13774: 8 de unidade no `erro.rs`, 1 do aviso, 10 de integração (`tests/erro_api.rs`) e 2 dos textos no app. Provocado: avisar mesmo com o token trocado (o teste falha)
- [x] **Teste:** com o token invalidado no servidor, o app fecha o socket e vai ao login ✔ d3f3ef9 (2.4, registro `2026-11-10-13`): com o servidor falso, o 401 fecha o socket antes de o erro voltar e a janela vai ao login com "Sua sessão expirou. Entre novamente." (`o_401_fecha_o_socket_acaba_a_sessao_e_apaga_os_dados_da_conta`, `o_401_volta_ao_login_com_o_aviso_de_sessao_expirada`; provocados); o mesmo com o servidor de desenvolvimento é 👤 no fecho da Etapa 2 (2.31)

### 1.10 Modelos do contrato: DTOs, mapeadores, *fixtures* (FC-108)
- [x] DTOs `serde` em `conversa-rede`, um por rota do doc 01, com os nomes do JSON do servidor (K `*Dtos.kt`, `ConversaJson.kt`) ✔ e8115c8 (registro `2026-11-09-22`): todos os DTOs do Kotlin (`dto::{sessao, usuario, conversa, mensagem, anexo, chamada, sistema, pastas, ia}`), num espaço só (`dto::MensagemDto`), mais os campos que o Kotlin não tem (`conhecimento` dos recursos, os `ia_*` dos parâmetros, o `criado_em` da conta); senha, token, chave e credencial do TURN e do SIP como `Segredo`, URL do MinIO como `UrlAssinada` (o `Debug` não mostra). As rotas de administração (bots, conhecimento, ferramentas, `/usuario/novo`, `/sip/usuario`) entram com as telas delas (8.18, 8.19)
- [x] Conversores tolerantes: id número ou texto; campo ausente; `null`; `urls` do ICE em texto ou lista; campos que somem quando vazios, com padrão ✔ e8115c8: `conversa_rede::json` (`nulo_e_padrao`, `padrao!` para o padrão que não é o `Default`, `id_flexivel`, `texto_ou_lista`, campo desconhecido ignorado); nos pedidos, `None` não vai e o `null` de propósito é o `Campo::Nulo` (imagem/emoji do grupo, telefone)
- [x] Datas ISO-8601 UTC com `Z` (`time`), com a exceção do JSON do conteúdo tipo 6 (doc 01 §9.8) ✔ e8115c8: `ler_instante` aceita o `Z`, outro fuso, nenhum fuso (UTC) e o espaço no lugar do `T`; sempre em UTC; `escrever_instante` como o servidor
- [x] Mapeadores DTO → `conversa-modelo` (K `Mapeadores.kt`) ✔ e8115c8: os tipos do domínio no `conversa-modelo` (conversa, mensagem, chamada, atividade, enquete, resumo, pasta, localização) e os `para_modelo` em `dto/mapeadores.rs` (descrição sem espaços e vazia = sem; conteúdos pela `ordem`; pastas em ordem e sem repetir; histórico com `conversa_id` 0 = sem conversa; ICE só por relay com `relay` em qualquer caixa), o resumo de volta (`ResumoDto::do_modelo`), o tipo 6 (`ler_chamada_da_mensagem`) e o tipo 9 (`ler_localizacao` e `localizacao_para_json`, com o nome em até 300 unidades UTF-16, como o `length` que o servidor confere)
- [x] Ferramenta de captura em `ferramentas/`: pega as respostas do servidor de desenvolvimento com as contas de teste e as **higieniza** (sem token, assinatura de URL nem credencial) ✔ e8115c8: `ferramentas/capturar-fixtures` (`LEIA.md`), só GET, com o token ou o login por variável de ambiente; grava em `target/fixtures-capturadas/` o que passou pelo `fixtures::higienizar` e pelo `fixtures::segredos_em` do `conversa-testes`. Rodada contra o servidor de desenvolvimento com um token inválido (a pública gravada, as outras puladas com 401); a captura com as contas de teste fica para quando precisar (login no dev: o limite do nginx vale para a rede inteira)
- [x] *Fixtures*: as 31 da `nova-base` em `testes/fixtures/` mais o que mudou desde `779c8ed` (presença com estado, `chamada`/`emoji` da conversa, tipo 9, permissões de uso, enquete com prazo, confirmação com lista…; doc 02 §5) ✔ e8115c8: 18 novas, dos exemplos do doc 01 (`*-atuais`, `presenca`, `permissoes-uso`, `atividades-pendentes`, `pastas`, `pastas-sugestao`, `resumo`, `recursos`, `privacidade`, `espaco`, `sip-pabx`, `usuario`, `cadastro-fechado`, `conversa-presentes`); as 31 antigas ficam como estão e conferem a tolerância ao servidor de outubro
- [x] Um teste de desserialização por DTO com *fixture* real (K `DesserializacaoTest.kt`) ✔ e8115c8: `crates/conversa-rede/tests/desserializacao.rs` (26), com os casos do Kotlin e os das *fixtures* novas; mais 48 de unidade no `conversa-rede` e 12 no `conversa-modelo`
- [x] **Teste:** todo DTO tem teste com *fixture* real (critério 1 do doc 07 §8); `grep` nas *fixtures* sem token, assinatura de URL nem credencial ✔ e8115c8: `toda_fixture_tem_um_dto` (cada *fixture* da pasta na tabela, lida pelo DTO dela) e `nenhuma_fixture_tem_segredo` (chaves de segredo só com os valores de mentira, `X-Amz-Signature=ASSINATURA`, `X-Amz-Credential=CREDENCIAL`, nenhum JWT além do de mentira). Provocado: uma *fixture* com assinatura de verdade e sem DTO, e o histórico sem o filtro do `conversa_id` (os três testes falham)

### 1.11 Banco local SQLite (FC-110)
- [x] `conversa-banco`: `rusqlite` (`bundled`) em `%LOCALAPPDATA%\Conversa\conversa.db`, migrações versionadas no código, nada de rede (K `core/database` `ConversaBanco.kt`) ✔ e67536a (registro `2026-11-09-23`): `rusqlite` 0.41 (`bundled`, `array`); `Banco::abrir`/`abrir_padrao`/`em_memoria` com WAL, chaves estrangeiras e `synchronous = FULL`; a versão no `PRAGMA user_version`, cada migração numa transação (`esquema::MIGRACOES`), e banco de versão mais nova não abre; chamadas síncronas (do `tokio`, pelo `spawn_blocking`) e o `ao_mudar` no lugar do `Flow`
- [x] Tabelas de conversas, mensagens, conteúdos, reações, usuários e contatos (K `Entidades.kt`, `Daos.kt`) ✔ e67536a: `conversa`, `mensagem`, `conteudo`, `reacao` e `contato` (que é também a dos usuários, como no Kotlin), com as consultas dos DAOs em `impl Banco` (`substituir_conversas`, `aplicar_fixadas`, `marcar_arquivada`, `salvar_completas`, `atualizar_status_da_minha`, `nao_lidas_de_outros`…)
- [x] Tabelas de atividades, histórico de chamadas, fila de envio, rascunhos, resumos e cursor de sincronização (`ate`) ✔ e67536a: `atividade`, `chamada_historico`, `envio_pendente`, `rascunho`, `resumo` e `sync_estado` (o cursor na chave `CURSOR_MENSAGENS`, a do Kotlin); `apagar_tudo` (o `clearAllTables`) com `VACUUM`, para o "Sair da conta" não deixar texto no arquivo
- [x] Anotar as diferenças em relação ao esquema do Room do Kotlin ✔ e67536a: no `esquema.rs` e no registro (a versão começa em 1; sem a `room_master_table`; listas e URLs assinadas em tipos próprios nos campos, com a coluna igual; o `@Upsert` da mensagem como `ON CONFLICT … DO UPDATE`; os conteúdos e as reações pela `ordem`)
- [x] **Teste:** inserir e ler cada entidade; o mesmo esquema do Room, com as diferenças anotadas ✔ e67536a: `tests/banco.rs` (21, com os casos do `BancoTest.kt`) e `o_esquema_e_o_do_room_na_versao_13`, que compara tabelas, colunas, padrões, chaves e índices com o `13.json`; o mecanismo de migração testado com uma versão 2 de mentira (`uma_versao_nova_leva_o_banco_da_anterior`, `migracao_com_erro_nao_muda_a_versao`)
- [x] **Teste:** migração a partir de um banco criado na versão anterior (K `MigracoesTest.kt`) ✔ 53947a0 (a segunda versão do esquema veio com a 7.18, registro `2026-11-22-69`): `a_versao_2_leva_o_banco_da_1` cria um banco na versão 1 com uma linha em cada tabela, migra e confere que tudo ficou; `a_versao_2_e_a_do_room_com_o_rascunho_por_conta` confere o esquema novo

### 1.12 Sessão segura (DPAPI) e preferências (FC-111, DSK-23, DSK-38, DSK-40)
- [x] `SessaoStore` em `conversa-sessao` com **só o token**, cifrado por DPAPI (`CryptProtectData`, escopo do usuário; crate `windows`) (K `core/datastore` `SessaoStore.kt`, `Cifrador.kt`) ✔ 7b222a4 (registro `2026-11-09-24`): o JSON da sessão (token e dados do usuário, como o `SessaoGravada` do Kotlin) cifrado pela `Dpapi` (`CryptProtectData` no escopo do usuário, sem janela, com a entropia `conversa.sessao`; crate `windows` 0.62) em `sessao.dat` na pasta local (`caminho_padrao_da_sessao`); gravação atômica; arquivo de outra conta, alterado ou de outro formato dá `ErroSessao::Ilegivel`, que quem chama trata como sem sessão
- [x] **Nunca guardar a senha**, nem com cifra reversível: nenhuma API do `SessaoStore` recebe a senha ✔ 7b222a4: a `Sessao` (`conversa_modelo::sessao`) não tem campo de senha e nenhuma função a recebe; o teste `nenhuma_funcao_recebe_a_senha` reprova parâmetro ou campo `senha` (provocado)
- [x] `dispositivo_id` salvo por conta e mantido no "Sair da conta" (DSK-40); `exp` do JWT lido para o aviso do FC-202 (DSK-38) ✔ 7b222a4: `Preferencias::dispositivos` por conta (`chave_do_login`: sem espaços nas pontas, em minúsculas), com `dispositivo_de` e `guardar_dispositivo`; o `SessaoStore::limpar` só apaga a sessão; `expiracao`/`expiracao_do_token` leem o `exp` da carga (a assinatura é do servidor); o aviso 15 min antes fica com o FC-202
- [x] `PreferenciasStore` em `%APPDATA%\Conversa\preferencias.json`, gravado de forma atômica (temporário + renomear) (K `PreferenciasStore.kt`) ✔ 7b222a4: `PreferenciasStore` com os campos do Kotlin que valem no desktop (servidor, último login, dispositivos, tema, chamada, sugestões da IA) e as chaves desconhecidas mantidas; `alterar` grava (temporário `.tmp`, `sync_all`, renomear) e, se falhar, nada muda; arquivo ilegível volta ao padrão
- [x] Portar `SessaoStoreTest.kt` ✔ 7b222a4: `tests/sessao.rs` (10): os três casos do Kotlin com o cifrador falso, mais os da DPAPI de verdade e os das preferências
- [x] **Teste:** fechar e abrir mantém a sessão; o arquivo não contém o token em texto (`grep` do token); gravação interrompida não corrompe as preferências ✔ 7b222a4: `com_a_dpapi_fechar_e_abrir_mantem_a_sessao` (o arquivo sem o token, sem pedaço dele, sem o nome e sem o e-mail; outra entropia não abre), `a_gravacao_interrompida_nao_mexe_no_arquivo`, `o_temporario_que_sobrou_nao_atrapalha` e `gravacao_que_falha_nao_muda_nada` (provocados)
- [ ] **Teste:** `CryptUnprotectData` em outra conta do Windows falha — teste manual feito pelo responsável (precisa de outra conta do Windows), registrado no histórico ⛔ espera o responsável: o exemplo `conferir-sessao` do `conversa-sessao` grava numa conta e tenta ler na outra (o passo a passo está no começo de `crates/conversa-sessao/examples/conferir-sessao.rs`)

### 1.13 Endereço do servidor (FC-105, DSK-01)
- [x] `ServerConfig` em `conversa-rede` (K `core/network` `ServerConfig.kt` + `ServerConfigTest.kt`): um campo só, "Endereço do servidor" (sem `/api` e sem `:443`) ✔ bdc211f (registro `2026-11-09-25`): `conversa_rede::ServerConfig::a_partir_de` (sem esquema, `https://`; só http(s), com host; tira o `api` do fim, a *query* e o fragmento; mantém o subcaminho). Mais restrito que o Kotlin: recusa espaço no meio e usuário/senha no endereço (`https://ana:senha@x`), que iriam parar nas preferências e no registro
- [x] Derivar `<base>/api/`, `wss://host[:porta]/ws/` (barra final obrigatória: `/ws` recebe 301, que o cliente não segue) e `<base>/webrtc/` ✔ bdc211f: `api()`, `ws()` (`wss`/`ws` conforme a base) e `webrtc()`, derivados uma vez ao montar; a igualdade e o `Display` são pela base
- [x] "Testar conexão": rota protegida sem token → 401 com `{error}` (é um Conversa); HTML (não é a API); erro de TLS (certificado não confiável, com o guia do mkcert; a validação nunca é desligada) ✔ bdc211f: `testar_servidor` (`GET usuario/permissoes`, pública para o cliente, prazo de 10 s) dá `ResultadoDoTeste`: `Conversa` só com o 401 com `error`; HTML, 200, 404, 301 e 500 = `NaoEConversa`; 502–504 = `Indisponivel`; `Certificado` com o motivo e o guia do mkcert (o certificado autoassinado de verdade no teste); `HostNaoEncontrado` pelo DNS só depois da falha; `http://` não é testado (`SemTls`): sem *fallback* para HTTP e sem confiar no certificado na primeira vez (diferente do Kotlin)
- [x] `GET /recursos` para saber o que o servidor tem (usado pelo FC-419; S10) ✔ bdc211f: `ConversaApi::recursos` (rota autenticada) com o `RecursosDto` da 1.10; quem usa é o FC-419
- [x] Assistente na primeira execução (K `feature/auth` `ServidorViewModel.kt`); a aba "Servidor" fica no FC-804 (Etapa 8) ✔ bdc211f: `frmServidor` (designer) + `ServidorViewModel` (`telas::servidor`): o endereço como será usado embaixo do campo, "Testar conexão" e "Salvar" (testa antes e só grava o `Conversa`), um teste por vez, Enter salva e Esc cancela; a janela principal abre o assistente (modal) quando não há servidor, e fechar sem salvar fecha o app (no Kotlin, voltar da primeira tela sai); a aba Servidor das Configurações embute o mesmo `frmServidor` ✔ b762de6 (8.2)
- [x] Trocar o servidor reconfigura REST, WebSocket e mídia sem reiniciar ✔ bdc211f: `conversa_dados::ServidorRepositorio` é a fonte única: o `ClienteHttp` lê a base da API a cada requisição (`endereco_da_api`); o WebSocket (1.14) e a mídia (Etapa 6) leem o `atual()` a cada conexão e assinam a troca (`assinar()`, `watch`); salvar grava nas preferências antes de trocar na memória
- [x] Trocar de servidor = sair da conta ✔ d3f3ef9 (2.4): o assistente salva pelo `Nucleo::trocar_servidor`, que sai da conta antes de gravar outro servidor (`trocar_para_outro_servidor_sai_da_conta_e_o_mesmo_nao`)
- [x] **Teste:** testes da derivação (`https://x` → `wss://x/ws/`; `http://x:8080` → `ws://x:8080/ws/`; barra final; `:443` removido) ✔ bdc211f: os 8 casos do `ServerConfigTest.kt` (com mais endereços recusados: espaço no meio, `file://`, usuário/senha) e mais 3 (`Debug` e texto, só o `https` usa TLS, o campo `error`) no `conversa-rede/src/servidor.rs` (provocado: sem o `set_scheme`, 5 falham)
- [x] **Teste:** trocar o servidor reconfigura REST, WebSocket e mídia sem reiniciar ✔ bdc211f: `trocar_o_servidor_reconfigura_rest_websocket_e_midia_sem_reiniciar` (`conversa-dados/tests/servidor.rs`): dois servidores falsos, a requisição seguinte vai ao novo (com o token), e quem assina recebe o `ws`/`webrtc` novos (provocado: com o endereço congelado, falha); a reconexão de verdade do socket é o teste da 1.14

### 1.14 `RealtimeClient` (FC-112, DSK-39)
- [x] `tokio-tungstenite` com o `rustls` da 1.7, em `wss://host/ws/` (da 1.13); ao abrir, `{"tipo":1,"token":…}` com `tipo` **número** (§6.5); sem confirmação de login: tipo 0 → sessão expirada; tipo 9 → registrar ✔ 5619f03 (registro `2026-11-10-01`): `conversa_rede::RealtimeClient`; o abridor do app (`AbrirSocket` do `Tls`) só abre `wss` (`destino_wss`: o `ws://` é recusado, sem *fallback*), com o certificado validado; o login é a primeira mensagem, antes de tudo o que estiver na fila; o tipo 0 desliga sem reconectar e avisa a sessão expirada pelo `AvisoDeSessao` da 1.9 (o mesmo caminho do 401, que fecha o socket antes de o erro voltar); o tipo 9 vai ao registro como aviso
- [x] **Geração** por conexão: mensagens e quedas de gerações antigas ignoradas ✔ 5619f03: a geração sobe a cada abertura, troca de token, desligamento e login recusado; a conexão que abre depois de substituída fecha ("obsoleta"), a mensagem que chega numa geração velha fecha a conexão, e a queda de uma geração velha não reagenda nada
- [x] *Ping* do protocolo a cada 20 s (conexão morta = erro na leitura ou *pong* que não volta); *pong* aos *pings* do servidor, inclusive os vazios (S46; 20 s × "~30 s" do doc 01: doc 06 "Dúvidas" 9) ✔ 5619f03: o *ping* vazio a cada `intervalo_do_ping` (20 s); se o *pong* do anterior não voltou no próximo, a conexão cai (morta em 20–40 s) e reconecta; o *pong* do `tungstenite` sai no `flush` logo depois do *ping* do servidor
- [x] *Backoff* `min(30 s, 1 s × 2^n)` + *jitter*; reconectar na hora ao desbloquear, retomar ou a rede voltar (ligado na 1.18) ✔ 5619f03: `espera_com` (até 20 % a mais, sorteado), as falhas seguidas voltam a zero ao conectar; `reconectar_agora()` já existe e a 1.18 o chama nos eventos do sistema; trocar o servidor reconecta na hora no novo, sem esperar
- [x] `EventoSocket` com um caso por tipo (0, 2, 3, 4, 5, 7, 8, 9, 40, 51–57, 60–67) mais `Desconhecido{tipo, json}`; ação desconhecida do 57 ignorada (doc 02 §4.5) (K `core/network` `EventoSocket.kt`) ✔ 5619f03: `EventoSocket::ler` nunca falha (JSON quebrado, tipo novo ou campo obrigatório faltando viram `Desconhecido`); ids em número ou texto; o 57 passa os `dados` como vieram, e quem trata a chamada (Etapa 6) ignora a ação que não conhece; o 60 com `estado` e `visto_em` e o 67 com `mensagens` e `acao` (servidor de outubro)
- [x] Envio só dos tipos 1, 57 e 63; `watch` do estado + `broadcast` dos eventos; **um socket por instância** (D14); no registro, o resumo do evento, nunca o conteúdo nem o token ✔ 5619f03: `enviar_presenca` (63) e `enviar_sinal` (57), que devolvem `false` sem socket aberto; `assinar_estado` (`Desconectado`/`Conectando`/`Conectado`/`Aguardando`) e `assinar` (256 na fila); a conexão nova espera a anterior fechar (ou cancela a que ainda abria), então nunca há duas; o `Debug` do evento é o `resumo()` (os textos do `resumoParaRegistro` do Kotlin); o `Nucleo` monta o seu (`Nucleo::tempo_real`), e a `ConexaoTempoReal` que liga o token da sessão é da Etapa 2
- [x] Portar `RealtimeClientTest.kt` e `EventoSocketParserTest.kt` ✔ 5619f03: `conversa-rede/tests/tempo_real.rs` (16), `tempo_real_registro.rs` (1, num binário próprio: o `RegistroCapturado` não convive com outros testes em paralelo; desde o registro `2026-11-10-02`, no `registro.rs`, com os outros testes do registro) e `evento_socket.rs` (12), sobre o `SocketFalso` do `conversa-testes` (o `MockWebServer` com `webSocketUpgrade` do Kotlin: um servidor WebSocket de verdade num fluxo na memória)
- [x] **Teste:** parser com um *payload* real por tipo; máquina de estados com relógio controlado (geração antiga, *backoff*) ✔ 5619f03: `testes/fixtures/eventos-socket.json` (um de cada tipo, do doc 01 §6.6, também na tabela da `desserializacao.rs`) e os testes com o relógio parado do tokio (`start_paused`): a abertura atrasada de uma geração velha, a espera que cresce e volta ao começo, o *pong* que não volta em 40 s
- [x] **Teste:** no servidor de desenvolvimento, `docker restart api` → reconecta sozinho; 5 min ocioso → continua recebendo; nunca dois sockets abertos ✔ 5619f03: `conversa-rede/tests/tempo_real_desenvolvimento.rs` (`--ignored`, uns 6 min, **um** login de uma conta de teste por `CONVERSA_LOGIN`/`CONVERSA_SENHA`): o evento é o 66 que o `PATCH /usuario` com o mesmo nome manda a todas as conexões; o `docker restart api` derrubou o socket, que reconectou sozinho (3 aberturas, uma de cada vez); 300 s parado sem reconectar, e o 66 chegou; os sockets contados em volta do `Tls` do app (nunca dois). Passou com a `teste.android.c`
- [x] **Teste:** trocar o servidor no `ServidorRepositorio` fecha o socket do anterior e conecta no novo, sem reiniciar (o resto do aceite da 1.13) ✔ 5619f03: `conversa-dados/tests/tempo_real.rs` (o `RealtimeClient` do `Nucleo`: fecha com 1000 e abre no novo, o mesmo servidor escrito de outro jeito não reabre, nunca dois abertos; e o 401 do REST fecha o socket antes de o erro voltar)

### 1.15 Ressincronização: `SyncManager` (FC-113)
- [x] `SyncManager` em `conversa-dados` (K `core/data` `SyncManager.kt`): ao conectar, ao desbloquear/retomar e no *polling*, em paralelo e de forma idempotente (doc 01 §6.7) ✔ cbdd32d (registro `2026-11-10-04`): `conversa_dados::SyncManager`; `iniciar()` ressincroniza a cada `Conectado` (também se já estava conectado), `ressincronizar()` é uma por vez, com as seis partes juntas (`tokio::join!`), e a parte que falha não derruba as outras; ao desbloquear/retomar liga a 1.18, e o *polling* (`atualizacao_periodica`) quem chama é a `ConexaoTempoReal` da Etapa 2; o banco no `spawn_blocking`; ainda fora do `Nucleo` (o banco abre com a sessão, Etapa 2)
- [x] Mensagens: `GET /mensagens/novas?desde=<cursor>` → buscar o que falta com referência = última mensagem **salva** → SQLite → avançar o cursor (`ate`, nunca para o futuro) ✔ cbdd32d: de 100 em 100 depois da última salva (a página cheia busca a seguinte, até 10; sem nada salvo, as 80 últimas); o cursor é o maior `ate`, como veio, só avança com todas as conversas gravadas (o Kotlin avança mesmo com uma falhando) e nunca volta; `novas_de_outros` avisa as conversas com mensagem nova de outra pessoa não lida (Etapa 5)
- [x] `GET /conversas` (adotar `mensagens_sem_visualizar`); `GET /contatos/presenca` e `GET /usuario/contatos`; `GET /atividades/novas` ✔ cbdd32d: a lista troca a local (o `nao_lidas` é o do servidor); o mínimo do `PresencaRepositorio` (relê guardando a minha; esquece quem digitava), do `ContatosRepositorio` e do `AtividadesRepositorio` (o contador); o resto deles nas Etapas 2 e 8
- [x] `GET /chamadas/pendentes` → `GerenciadorChamadas::avaliar_pendentes` ✔ ad53894 (6.11, registro `2026-11-15-50`): a `PecasDaChamada::pendentes` assina o `chamadas_pendentes`, e cada lista vai ao `avaliar_pendentes` — a busca ✔ cbdd32d: `chamadas_pendentes()`, um `Estado<Option<Vec<ChamadaPendente>>>` que avisa a cada sincronização (o `SharedFlow(replay = 1)` do Kotlin)
- [x] WS 2 (sem `conversa_id`, possivelmente repetido) é só **gatilho**: *debounce* e uma busca por vez por conversa (S3, S47) ✔ cbdd32d: canal de 1 e a busca 300 ms depois do último; a do WS 2 e a do WS 3 passam pela trava da ressincronização. Os outros eventos: 3 (o que falta, o status só nas minhas, o oculto em todas, as respostas de postagem lembradas), 7/8/65 (relê a mensagem que está no banco), 64 (avisa a resposta de outra pessoa), 40, 61 e 66; o `Lagged` ressincroniza; o 62 e o 67 são da Etapa 7
- [x] Portar `SyncManagerTest.kt` ✔ cbdd32d: `conversa-dados/tests/sincronizacao.rs`, os 9 do Kotlin e mais 9 (já conectado ao iniciar e a reconexão, 7/8/65, o cursor que fica e que não volta, a página cheia, sem duplicar, `limpar`, a presença, o contador), sobre o `ServidorHttpFalso` com o `despachar` novo (uma resposta por rota), o `SocketFalso` e o banco na memória; 9 provocações, cada uma derrubou o seu teste; mais os 5 dos mapeadores
- [x] **Teste:** três WS 2 seguidos → uma busca (teste com *fakes*) ✔ cbdd32d: `tres_ws2_seguidos_viram_uma_busca_so` (e a busca espera a pausa; com a pausa em 0, falha)
- [x] **Teste:** ⚠️ derrubar a rede por 2 min, mandar mensagens pelo web com outra conta de teste e religar → tudo aparece no banco local, sem duplicar ✔ cbdd32d: `conversa-dados/tests/sincronizacao_desenvolvimento.rs` (`--ignored`): o socket da `teste.android.c` desligado por 120 s, a `teste.android.b` mandou 3 pela API (o que o web faz); ao religar, as 3 no banco, uma vez cada, e outra ressincronização não mudou nada; conectada, a 4ª chegou pelo WS 2; no fim, a C marcou as 4 como lidas

### 1.16 Nenhuma E/S na thread da interface (FC-114, DSK-29)
- [x] Rede e disco só no runtime do `tokio`; o handler de clique chama o núcleo (`rt.spawn`) e volta; o resultado vem pelo canal da 1.5 ✔ bc9195d (registro `2026-11-10-05`): conferido no app; os handlers só chamam o ViewModel, e o "Testar conexão", o "Salvar" (com as preferências no `spawn_blocking`) e a leitura do registro rodam fora da tela; o único disco da thread principal é o do começo, antes de a janela existir (a pasta do registro, as preferências, os forms do desenvolvimento)
- [x] Sem `unwrap()`/`expect()` em produção fora de invariantes comentadas (`CLAUDE.md`); conferir com `grep` ✔ bc9195d: com o *clippy* em vez do `grep` (que não separa teste de produção): o passo "Produção sem unwrap, expect nem panic" do `verificar.ps1` (`--lib --bins`, `-D clippy::unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`); a invariante leva `#[allow(clippy::expect_used, reason = "invariante: …")]` (os dois padrões do `Sigilo`); o `conversa-testes` é código de teste e fica de fora com o motivo (provocado: um `unwrap()` no `no_banco.rs` é recusado)
- [x] Servidor falso que demora 30 s, no `conversa-testes` ✔ bc9195d: `ServidorLento` (aceita, lê e não responde por `DEMORA_DO_SERVIDOR_LENTO`, nem o *handshake* do TLS; conta as conexões), com um teste
- [x] **Teste:** com o servidor falso lento, a tela continua respondendo e mostra "carregando" (teste sem janela; critério 3 do doc 07 §8) ✔ bc9195d: `app/rust/tests/servidor_lento.rs` (2): o clique em "Testar conexão" volta em menos de 200 ms e a tela mostra "Testando..." com o campo e os botões desligados; com o pedido parado na rede, o que o tokio posta roda logo (o maior atraso, 5,6 ms); o prazo de 10 s vence e o aviso aparece; o Esc no meio fecha na hora (provocado: com `block_on` no clique, "o clique esperou a rede: 10.0057863s")
- [ ] **Teste:** 👤 a mesma conferência à mão: arrastar, rolar e clicar na janela com o servidor lento (alguém usa a janela) ⛔ precisa de alguém na janela: no assistente, o endereço `10.255.255.1` (não responde) e "Testar conexão"; durante o "Testando..." (10 s), arrastar, mudar o tamanho e clicar (registro `2026-11-10-05`)

### 1.17 Base de janela e Windows (FC-115, DSK-09, DSK-10, DSK-25, DSK-28)
- [x] Manifesto (PerMonitorV2, `supportedOS` Windows 10/11, `asInvoker`) e AppUserModelID no processo: pela IR-23 da 1.1 ou pelo contorno no `build.rs` do app ✔ 45b089c (registro `2026-11-10-06`): pelo contorno, `app/rust/conversa.manifest` embutido pelo `build.rs` (`/MANIFEST:EMBED`); o AUMID `Conversa.Desktop` (`conversa::AUMID`) marcado no começo do `main` (`conversa_sistema::processo`)
- [x] **Instância única** por sessão do Windows com repasse dos argumentos (IR-16, ou o contorno *mutex* nomeado + `WM_COPYDATA`): a segunda instância traz a janela e sai ✔ 45b089c: pelo contorno, `conversa_sistema::instancia` (`Local\Conversa.Desktop` + janela de mensagens atendida pelo laço do Iron; o pedido com marca, até 64 KiB); a segunda sai antes de montar o núcleo; a primeira traz a janela (`principal::abrir_de_novo`, `WindowCommand::Show`); os argumentos ficam para a Etapa 5
- [x] Posição e tamanho lembrados, conferindo se o monitor ainda existe (`remember_placement`) ✔ 45b089c: no `frmPrincipal`; o Iron descarta a posição de um monitor que sumiu (teste)
- [x] Ícone na bandeja com "Abrir Conversa" e "Sair do Conversa" (o resto do menu é o FC-227) ✔ desde o P1 (0.5, teste `janela_principal`); o "Abrir Conversa" agora também restaura a minimizada (45b089c)
- [x] Barra de título: a do sistema; a `TitleBar` do Iron só se o responsável decidir assim (decisão de design; o FMX tinha a própria, DSK-25) ✔ a do sistema (a borda padrão do form)
- [x] **Teste:** abrir duas vezes traz a janela existente e não abre outro socket ✔ 45b089c: `app/rust/tests/instancia_unica.rs` abre o `conversa.exe` como segunda instância (repassa, sai em 0,7 s, sem "núcleo montado" no registro) e com a primeira presa (desiste em 5 s); `base_da_janela.rs` (a janela vem para a frente) e os 8 do `conversa-sistema/tests/instancia.rs` (provocados)
- [ ] **Teste:** 👤 arrastar entre monitores com 100% e 150% mantém o tamanho certo (precisa de dois monitores e de alguém olhando) ⛔ precisa de alguém com dois monitores (o manifesto já está: teste `base_da_janela`)
- [ ] **Teste:** ⚠️ 👤 um toast de teste mostra o nome "Conversa" (AUMID) (alguém olha o toast) ⛔ precisa de alguém olhando: `cargo run -p conversa --example toast_de_teste` (registro `2026-11-10-06`)

### 1.18 Eventos do sistema: `conversa-sistema` (FC-116, DSK-14, DSK-24)
- [x] *Trait* em `conversa-sistema` com suspender, retomar, bloquear e desbloquear a sessão, segundos sem entrada, rede caiu/voltou e "não perturbe"/apresentação, entregues ao núcleo por canal (doc 07 §3.9, D4) ✔ 582cc3f (registro `2026-11-10-07`): `conversa_sistema::EventosDoSistema` (o `broadcast` só com as mudanças; `segundos_sem_entrada`, `atencao`, `tem_rede`); os tipos (`EventoDoSistema`, `Atencao`) no `conversa-modelo::sistema`, porque o núcleo não enxerga o `conversa-sistema`
- [x] Implementação do Windows atrás de `cfg(windows)`: o `SystemEvents` da IR-18 ou o contorno (`on_message` do `hwnd`: `WM_POWERBROADCAST`, `WTSRegisterSessionNotification`, `GetLastInputInfo`, `NotifyAddrChange`, `SHQueryUserNotificationState`); nada de *polling* de 100 ms (FMX #75) ✔ 582cc3f: `EventosDoWindows`, numa thread e janela de cima invisível próprias (em vez do `on_message` do form: não depende do Iron e se testa sem a tela); `WM_POWERBROADCAST` + `RegisterSuspendResumeNotification`, `WM_WTSSESSION_CHANGE` só desta sessão, `NotifyRouteChange2`/`NotifyIpInterfaceChange` com a conferência 1 s depois da rajada (rota padrão numa interface ligada), `GetLastInputInfo`, `SHQueryUserNotificationState`; nenhum *polling*
- [x] *Fake* no `conversa-testes` e os testes com ele ✔ 582cc3f: `conversa_testes::SistemaFalso` (`acontecer`, `ficar_sem_entrada`, `definir_atencao`)
- [x] Ligar os eventos ao `RealtimeClient` (reconectar na hora ao desbloquear, retomar e a rede voltar) e ao `SyncManager` (ressincronizar ao desbloquear e retomar); cada evento no registro com a hora ✔ 582cc3f: `conversa_dados::reagir_ao_sistema` e `Nucleo::ouvir_o_sistema`: retomar e a rede voltar reabrem na hora (a conexão nova ressincroniza); o desbloqueio ressincroniza com o socket aberto e reabre fora do ar; suspender, bloquear e a rede cair só no registro (a D14 é a 2.17); cada evento no registro em `INFO`, com a reação; o `main` liga pelo `conversa::ouvir_o_sistema`; o `SyncManager` vai à reação quando entrar no `Nucleo` (Etapa 2)
- [x] **Teste:** os testes com o *fake* passam ✔ 582cc3f: 8 no `conversa-dados/tests/eventos_do_sistema.rs` e 1 no `sincronizacao.rs`; mais 6 com o Windows de verdade (`conversa-sistema/tests/eventos.rs`) e o do app, da janela ao socket do núcleo (`app/rust/tests/eventos_do_sistema.rs`); 11 provocações, todas pegas
- [ ] **Teste:** à mão — Win+L, suspender e voltar, desligar a rede e ficar parado: cada evento aparece no registro com a hora (Win+L e suspender travam a sessão: feitos pelo responsável) ⛔ precisa do responsável: procurar "evento do sistema" no registro do dia (registro `2026-11-10-07`)

### 1.19 Fecho da Etapa 1
- [x] Testes (FC-950, seção Q.1): os testes do Kotlin dos itens desta etapa portados; cobertura do núcleo medida e registrada ✔ 8ef014d (registro `2026-11-10-08`): 13 dos 16 arquivos de teste do Kotlin da etapa portados (o `MigracoesTest` ⛔ até a segunda versão do esquema, 🆕 portado na 7.18 ✔ 53947a0; o `PresencaRepositorioTest` e o `AtividadesRepositorioTest` nas Etapas 2 e 8); cobertura do núcleo 92,5% das linhas e 90,2% das regiões (`ferramentas/cobertura.ps1`)
- [x] Segurança (FC-958, seção Q.2): conferir e registrar no histórico, com os testes que provam — registro sem token, senha nem conteúdo (1.4); certificado sempre validado (1.7); só o token, com DPAPI, e nunca a senha (1.12); `cargo deny` limpo ✔ 8ef014d: a lista da F0 no registro `2026-11-10-08`, com os testes de cada regra (e as entradas de fora validadas: o `WM_COPYDATA` e os avisos do sistema); `cargo deny` "advisories ok, bans ok, licenses ok, sources ok"
- [x] Doc 05: marcar o que a etapa entrega, com evidência (critério 10 do doc 07 §8) ✔ 8ef014d: "Desktop hoje" com o commit e o teste na célula, e a coluna nova nas tabelas dos DSK; GER-03, GER-07, DSK-09 e DSK-29 ✅; GER-01 e 16 DSK 🟡, com o que falta escrito
- [x] **Teste:** entrega da F0 (doc 07 §7): o app abre com tema, janela e bandeja; registro com redação; preferências; sessão DPAPI; `ConversaApi` tipada; `RealtimeClient` conectando com reconexão; SQLite; o script da 1.3 limpo ✔ 8ef014d: cada parte com o teste que a prova (registro `2026-11-10-08`); o `conversa.exe` aberto de verdade (janela principal, bandeja e o assistente sem servidor; fechar o assistente fecha o app, saída 0); `verificar.ps1` "Tudo certo" (71 s), 409 testes

---
## Etapa 2 — Sessão, conversas, contatos e presença (F1)

> Bloco D, com a regra D14 (FC-609) e as permissões de uso (FC-814) puxadas para cá (doc 06 "Dúvidas" 12). Iron: nenhuma IR nesta etapa (doc 09 §4).
> **Entrega (doc 07 §7):** servidor e login; lista de conversas viva (fixar, arquivar, presença, digitando); contatos; grupos; "Sair"; regra D14.
> **Ordem corrigida:** o FC-210 (contatos) vem antes do FC-206, que depende dele. Dois itens dependem de etapas posteriores e ficam com a parte afetada ⛔: FC-217 (imagem do grupo precisa do FC-400, Etapa 4) e FC-224 (precisa do FC-312, Etapa 3).
> **Segurança:** a senha só passa pela memória (nunca no disco nem no registro); só o token, com DPAPI; o 401 fecha o socket antes de tudo.

### 2.1 Janela principal e navegação (FC-228)
- [x] Barra lateral (`NavigationRail`) com Conversas, Chamadas, Atividades (com contador), Pesquisa e Configurações (Ramal só com SIP, Etapa 9) (W `components/NavBar.vue`; K `app` `PrincipalTela.kt`) ✔ ed625fb: os itens e os textos do web: o avatar (Configurações), Chat, Atividades (contador, "99+"), Chamadas e Anexos. Sem Pesquisa, que fica na lista (PES-02, 8.5). Tudo no form (`forms/principal.json`), não no `NavigationRail` (IR-32): um `Button` por seção no estilo `secao` do tema novo do projeto (`themes/conversa-claro.json`), o `Badge` e o `Avatar`. As seções são páginas de um `TabControl` sem abas, e as que ainda não têm tela mostram o "Em desenvolvimento" (andaime, conferido no fecho da Etapa 8)
- [x] Lista e conversa lado a lado; janela estreita reduz colunas e painéis, sem virar o layout de celular do web (doc 07 §4; doc 03 §7.13) ✔ ed625fb: lista de 290 px ao lado da conversa. A vista `estreita` do form (até 899 px) passa a lista para 240. O mínimo é de 720×480. `telas::principal::colunas` traz a regra dos painéis da direita (Etapas 3 e 7)
- [x] **Teste:** teste sem janela navegando por todas as seções; captura em 1280×800 e na largura mínima ✔ ed625fb: `tests/navegacao.rs`, 7 testes: clique, teclado (Enter, Tab, Espaço), contador, troca pelo código, larguras e mínimo. As capturas saem do exemplo `janela_principal` (Chat em 1280×800 e em 720×480, Atividades em 1280×800) e foram conferidas na tela. A conferência com o Narrador fica para o Q.3
- [x] Uma pasta por tela, como o console do Tabernáculo (pedido do responsável, 2026-11-10): `forms/<tela>/*.json`; `src/forms/<form>.rs` só com o `Data` e os handlers; `src/telas/<tela>/{mod.rs, ligacao.rs}`. A regra está no `CLAUDE.md`, em "Convenções" ✔ 9d25972: servidor, exemplo e componentes em pastas, e a casca `principal.json` na raiz. Provado com a IDE (salvar e gerar na subpasta) e com a provocação do caminho antigo. Nenhum comportamento mudou

### 2.2 Login (FC-200, AUT-01)
- [x] `AutenticacaoRepositorio` em `conversa-dados` (K `core/data` `AutenticacaoRepositorio.kt`): `POST /login {login, senha, dispositivo_id}` → guardar só o token (DPAPI, 1.12) e o `dispositivo.id`; `trim()` no login ✔ 58f386d: mais a `SessaoRepositorio` (a sessão de agora, lida do cofre ao abrir; o token nas requisições e no `Sigilo` do registro). O `dispositivo_id` vai pela conta digitada, e o login digitado fica nas preferências, para o campo
- [x] **A senha só passa pela memória:** nunca no disco, nunca no registro ✔ 58f386d: a senha fica no `Edit` até o "Entrar", vai ao ViewModel e ao corpo do `POST /login` (`Debug` `***`) e é largada; o form do login é liberado ao entrar. Testes: nem a senha nem o token em texto nos arquivos (`conversa-dados/tests/login.rs` e `app/rust/tests/tela_de_login.rs`)
- [x] Tela de login com os textos do web ("Usuário", "Senha", "Entrar"/"Entrando..."), assíncrona, erro em linha (K `feature/auth` `LoginViewModel.kt` + teste; W `components/LoginForm.vue`, `stores/auth.ts`) ✔ 58f386d: o `frmLogin` (`forms/login/login.json`), todo no form, embutido na janela principal no lugar da barra e das seções enquanto não há sessão. É o cartão do web, mais o servidor atual e o "Trocar" do Kotlin. "Informe o usuário e a senha." em branco, sem ir ao servidor. Capturas no exemplo `tela_de_login`. O "Trocar" com o estilo `text`: o `link` do Iron sai com borda (IR-33)
- [x] 503/429 → "aguarde" (em desenvolvimento todos os clientes chegam com o IP do gateway: S14) ✔ 58f386d: os dois viram `MuitasTentativas` ("Muitas tentativas. Aguarde um minuto e tente de novo."), teste `o_limite_de_tentativas_pede_para_aguardar`
- [x] **Teste:** login, "Sair do Conversa", reabrir → entra direto, sem pedir senha ✔ 58f386d: `reabrir_o_app_entra_direto_sem_a_senha` (o núcleo) e `com_a_sessao_guardada_vai_direto_a_conta_e_sem_ela_o_login_lembra_o_usuario` (a janela), sem um segundo `POST /login`. O login contra o servidor de desenvolvimento fica com o responsável 👤
- [x] **Teste:** o registro não tem a senha (teste automatizado) ✔ 58f386d: `conversa-dados/tests/login_registro.rs` captura o `tracing` inteiro, antes da redação, num login recusado e num aceito (provocado: com a senha na linha, falha)

### 2.3 Dispositivo (FC-201, AUT-04)
- [x] A cada início de sessão, `PATCH /dispositivo {id, nome, modelo, versao_so, plataforma}` **sem `token_fcm`** (K `core/data` `sessao/CicloSessao.kt`; doc 01 §7.3) ✔ 6fb7e11: o ciclo da sessão (`conversa-dados/src/ciclo.rs`, ≈ K `IniciadorSessao`) chama o `AutenticacaoRepositorio::registrar_dispositivo` a cada sessão nova (outra conta ou outro dispositivo), no login e ao abrir com a sessão guardada; sem o `dispositivo_id`, nada vai; a falha só vai ao registro; o `ConfigDoNucleo.aparelho` liga o ciclo (o `main` passa o computador). O socket não entrou: é a 2.7
- [x] Valores pelo `conversa-sistema`: nome do computador (≤ 50), `modelo: "Desktop"`, versão do Windows (ex.: `10.0.22621`, ≤ 15), `plataforma: "Windows"` (≤ 15); cortar no limite (acima dele o servidor dá 500) ✔ 6fb7e11: `conversa_sistema::computador::descricao` (`GetComputerNameExW` com o nome DNS, `RtlGetVersion` só com os números); a `DescricaoDoAparelho` e os limites no `conversa-modelo` (o `conversa-dados` não pode usar o `conversa-sistema`), com o corte contando caracteres; o campo vazio não vai
- [ ] **Teste:** teste dos cortes de tamanho; linha do dispositivo conferida no banco de desenvolvimento — os cortes ✔ 6fb7e11 (`conversa-dados/tests/dispositivo.rs`, 5 testes provocados; 2 no `conversa-modelo`, 1 no `conversa-sistema`); 👤 falta a linha no banco de desenvolvimento (precisa entrar com uma conta de teste)

### 2.4 Sessão resiliente e saída (FC-202, AUT-03, AUT-05)
- [x] 401 em qualquer lugar → fechar o socket, depois login com "Sua sessão expirou. Entre novamente."; outros erros mantêm a sessão e tentam de novo; nunca relogar em laço (S14) (K `core/data` `SessaoRepositorio.kt`) ✔ d3f3ef9 (registro `2026-11-10-13`): o `encerrar_no_401` do núcleo (`conversa-dados/src/fim.rs`) acaba com a sessão a cada aviso do `AvisoDeSessao` (o socket já fechou no 401, desde a 1.9), apaga os dados da conta e a janela volta ao login com o aviso (`ErroDoLogin::SessaoExpirou`); 500, 502 em HTML e sem rede mantêm a sessão, com as repetições do cliente HTTP (a carga do início da sessão com repetição vem com a lista, 2.6); nunca entra sozinho de novo (um `POST /login` só)
- [x] Aviso pela bandeja ~15 min antes do `exp` ("Sua sessão vence às hh:mm"); ao vencer, fechar o socket e pedir login (S13: login de novo uma vez por dia; a senha nunca é guardada) ✔ d3f3ef9: o `vigiar_o_vencimento` confere a hora a cada 30 s pelo relógio do sistema (acerta depois de suspender); a 15 min do `exp`, o `Nucleo::vencimento()` e a notificação do Windows no form (`ntfSessao`, `Notification`, com a hora local); no `exp`, o fim; a sessão guardada vencida acaba ao abrir. A notificação de verdade na tela fica 👤 (nos testes sem janela, o Iron a mostra dentro do app)
- [x] "**Sair da conta**" (≠ "Sair do Conversa"): encerrar a chamada, fechar o socket, apagar toasts, contador, cache de anexos, banco, rascunhos e resumos da conta (W2), manter o `dispositivo_id` (o que ainda não existe é ligado na etapa dele: chamada na 6, toasts na 5, anexos na 4) ✔ d3f3ef9: o `btnSairDaConta` no pé das Configurações (estilo `perigo` do tema) chama o `Nucleo::sair_da_conta`: fecha o socket, apaga o token, o cofre e o banco local (conversas, mensagens, rascunhos e resumos), mantém o `dispositivo_id` e o último login, e nada vai ao servidor; a chamada (6.x), os toasts e o contador (5.5) e o cache de anexos (4.6) têm linha na etapa deles; 🆕 a chamada ✔ b109708 (6.2: a `ChamadaDaSessao` do `Encerramento`, logo depois do socket)
- [x] Trocar de servidor = sair da conta (o resto da 1.13): quando o `ServidorRepositorio::salvar` devolver `TrocaDeServidor::Outro`, chamar o "Sair da conta" antes de entrar no novo ✔ d3f3ef9: o `Nucleo::trocar_servidor`, com a sessão aberta, sai da conta antes de salvar outro servidor; o mesmo servidor, escrito de outro jeito, mantém a sessão
- [x] **Teste:** depois de sair, nenhuma notificação chega e o banco da conta não existe mais ✔ d3f3ef9: `sair_da_conta_fecha_o_socket_e_apaga_tudo_menos_o_dispositivo` (o banco vazio, o cofre apagado, o socket fechado e sem reabrir) e `sair_da_conta_nas_configuracoes_volta_ao_login_sem_aviso` (provocados); com o socket fechado nada chega, e o teste dos toasts depois de sair entra no fecho da Etapa 5 (5.11) — 🆕 ✔ ffa7d41 (5.11): `app/rust/tests/toasts.rs` `depois_do_sair_da_conta_nenhum_toast_chega_e_os_abertos_somem` (os abertos somem da central, e nada é buscado, mostrado nem tocado; no núcleo, `sair_da_conta_fecha_todos_e_o_toast_a_caminho_nao_sai` e `o_401_fecha_todos_os_toasts`)
- [x] A resposta do servidor que estava no ar quando a conta saiu não volta ao disco nem à tela (W2, FC-958; achado no fecho da Etapa 2, 2.31: a dica da bandeja contava as não lidas da conta que saiu): o `apagar_tudo` passa a uma geração nova, e quem grava a resposta de um pedido grava só na geração em que pediu (`Banco::na_geracao`, `no_banco_da_conta`): conversas, contatos, mensagens novas, cursor, status e relidas ✔ f2e71ab (registro `2026-11-13-14`): `banco.rs` (2), `conversas.rs` (`a_carga_no_ar_quando_a_sessao_acaba_nao_volta_ao_banco`) e `sincronizacao.rs` (`o_que_estava_no_ar_quando_a_conta_saiu_nao_volta_ao_banco`), provocados; o da bandeja passou 15 vezes seguidas
- [x] **Teste:** com o token invalidado no servidor, o app avisa e volta ao login, e o socket já está fechado; fazer também o teste pendente da 1.9 (FC-109) ✔ d3f3ef9: com o servidor falso (`conversa-dados` e app, `fim_da_sessao.rs`; a 1.9 marcada); com o servidor de desenvolvimento, 👤 no fecho da Etapa 2 (2.31)
- [ ] **Teste:** ⚠️ 👤 com o token invalidado, o celular volta a receber push (precisa do celular do responsável com o Conversa) ⛔ espera o responsável (o celular dele com o Conversa)

### 2.5 Cadastro (FC-203, AUT-02)
- [x] Tela "Crie sua conta" com os limites (nome 100, login 50, e-mail 100) (K `feature/auth` `CadastroViewModel.kt` + teste; W `components/RegisterForm.vue`) ✔ 9802a98 (registro `2026-11-10-14`): o `frmCadastro` (`forms/cadastro/cadastro.json`), o mesmo cartão do login, com o `max_length` de cada campo, a ajuda "Pelo menos 4 caracteres." e o erro no cartão; as conferências do Kotlin no `conversa-modelo` (`cadastro.rs`); o Enter passa de campo e, na senha, cadastra; a conta criada volta ao login com o usuário e "Conta criada com sucesso!" (`success_soft`, cor nova da paleta)
- [x] `PUT /usuario {nome, login, email, senha}`; e-mail duplicado (hoje 500 com a mensagem do Postgres: S7) → "E-mail já cadastrado"; a senha não vai para o registro ✔ 9802a98: o `AutenticacaoRepositorio::cadastrar` manda os campos cortados nos limites; o registro só leva o login (nem a senha nem o e-mail); o 500 com "email" no texto vira o `ErroCadastro::EmailJaCadastrado`, e o resto volta com o texto do servidor
- [ ] **Teste:** cadastro novo entra; duplicado mostra o texto (teste com o *fake* e no servidor de desenvolvimento) — com o *fake* ✔ 9802a98 (`conversa-dados/tests/cadastro.rs`, 4; `login_registro.rs`; `app/rust/tests/tela_de_cadastro.rs`, 4 sem janela; todos provocados; capturas do exemplo `tela_de_login`); 👤 falta o servidor de desenvolvimento (cria uma conta de teste: no fecho da Etapa 2, 2.31)

### 2.6 Lista de conversas (FC-204, CON-01)
- [x] Regras em `conversa-modelo` (K `core/model` `ListaConversas.kt` + `ListaConversasTest.kt`): ordem fixadas por `fixada_ordem`, depois `mensagem_id` desc; título `descricao || nome || "Conversa #id"` ✔ c4d03c8: `conversa-modelo/src/lista.rs` (o título já estava no `Conversa::titulo`)
- [x] Prévia como o web: `@Nome`, `Código (linguagem)`, "Sem mensagens", resumo por tipo, nunca caminho de arquivo (S16: prévia montada no cliente) ✔ c4d03c8: `PreviaConversa` e o `texto.rs` (menção e bloco de código, sem `regex`); anexo e chamada aparecem como "Anexo ou chamada"
- [x] Hora: hoje `HH:mm`, "Ontem", `dd/MM/aa`, comparando a **data** (FMX #82); contador oculto nas arquivadas ✔ c4d03c8: `rotulo_data` com o fuso local na tela; `nao_lidas_na_lista`
- [x] Tela: do banco local, numa `VirtualList` com um form de item; `GET /conversas`; bolinha de presença, alfinete, pontinhos de digitando (K `feature/conversas` `ConversasViewModel.kt`; W `components/ChatSidebar.vue`) ✔ c4d03c8: o `ConversasRepositorio` segue o banco; o `frmConversas` (`forms/conversas/conversas.json`) com a linha toda no form, o avatar do app no modelo da linha; o vazio e o erro pelo `PainelDeEstado` (o título do erro curto, IR-34). A presença chega na 2.15 e o digitando e o gravando com os WS 4 e 5 (3.17, FC-312): a tela já os mostra (`definir_sinais`), e a 3.17 os ligou (✔ bc19756). A foto do avatar entra na Etapa 4, e o clique que abre a conversa na Etapa 3 (FC-300)
- [x] **Teste:** testes de ordem e prévia portados do Kotlin ✔ c4d03c8: `lista.rs` (7) e `texto.rs` (6); mais 6 do núcleo (`conversa-dados/tests/conversas.rs`), 3 de unidade e 4 de tela sem janela (`app/rust/tests/lista_de_conversas.rs`); 8 provocações pegas
- [ ] **Teste:** comparação lado a lado com o web nos casos do doc 03 CON-01 (capturas dos dois) 👤 as do desktop estão no exemplo `lista_de_conversas` (`--capturas`); falta a do web e a conferência
- [ ] Refazer a captura `lista-erro` depois da correção do título (IR-34) ⛔ em 2026-11-10 a sessão do Windows ficou lenta depois da espera, e a janela do exemplo não aparecia (registro `2026-11-10-15`); refazer com a máquina normal

### 2.7 Lista em tempo real (FC-205, CON-13)
- [x] `ConversasRepositorio` (K `core/data` `ConversasRepositorio.kt`): WS 2, 3, 40 e 61, envio e leitura atualizam sem *spinner*; conversa que o usuário deixou sai da lista ✔ 99fdeb1: o `SyncManager` no núcleo, com o banco; a ressincronização a cada conexão e os WS 2, 3 e 40 trazem a lista pelo banco, e quem não veio sai. O 61 só mexe nas atividades, como no web e no Kotlin. O envio e a leitura entram na Etapa 3 e passam pelo banco, que a lista segue
- [x] Contorno da S43: recarregar `GET /conversas` ao focar a janela e a cada ~2 min com ela visível ✔ 99fdeb1: a `RecargaDaLista` (`conversa-dados/src/recarga.rs`), pelo `on_activate` do `frmPrincipal` (mínimo de 10 s) e a cada 2 min à mostra, sem aviso. A bandeja (2.19) chama o `definir_janela_visivel(false)`; minimizada, continua (IR-35)
- [x] `ConexaoTempoReal` (doc 07 §3.2): o ciclo da sessão (`conversa-dados/src/ciclo.rs`, da 2.3) liga o socket com o token a cada sessão nova e o desliga no fim; a regra D14 entra na 2.17 (decisão da 2.3, registro `2026-11-10-12`) ✔ 99fdeb1: sempre ligado; outro token reabre, a mesma sessão não; teste `conversa-dados/tests/tempo_real_da_lista.rs`
- [ ] **Teste:** ⚠️ mensagem e leitura feitas no web (outra conta de teste) aparecem na lista em ≤ 2 s com o socket aberto 👤 manda mensagem para outra conta: fica para o responsável. O caminho (o socket, o WS 2 e 3, o banco, a lista) está testado com os *fakes* (99fdeb1)
- [ ] **Teste:** fixar no web aparece no desktop ao focar a janela 👤 com o servidor de desenvolvimento. O foco sem aviso está testado com os *fakes* (`app/rust/tests/lista_de_conversas.rs`, 99fdeb1)

### 2.8 Contatos e conversa direta (FC-210, CON-06, CON-11)
- [x] `ContatosRepositorio` (K `core/data` `ContatosRepositorio.kt`): `GET /usuario/contatos`, sem o próprio usuário ✔ c17a3c3: segue o banco (a ressincronização e o WS 66 trocam a cópia local), os outros sem o próprio usuário e o próprio pelo `eu`; relido a cada troca de sessão
- [x] Abrir a direta: reaproveitar a existente (`tipo=1 && destinatario_id`); senão `PUT /conversa {descricao:"", tipo:1}` → `PUT /conversa/usuario` para mim **e** para o contato → recarregar; falha parcial com aviso (S8) ✔ c17a3c3: `ConversasRepositorio::obter_ou_criar_direta`; a incompleta volta como `ErroDaDireta::Incompleta`, fica guardada e a nova tentativa só põe os membros nela. O aviso na tela vem com a "Nova conversa" (2.9)
- [x] **Teste:** abrir a direta duas vezes não cria duas; falha no segundo `PUT` (*fake*) mostra o aviso ✔ c17a3c3: no núcleo (`conversa-dados/tests/contatos_e_direta.rs`, 5 testes; 6 provocações pegas). O aviso na tela fica no teste da 2.9

### 2.9 Filtro e "Nova conversa" (FC-206, CON-02)
- [x] "Pesquisar..." filtrando a lista; arquivadas com etiqueta (W `components/ChatSidebar.vue`) ✔ cf960b3: o `edtBusca` no topo do `frmConversas` (estilo `busca` do tema); a busca sem acento no `conversa_modelo::lista::buscar` (como o Kotlin; o web só ignora as maiúsculas), pelo título e pela prévia que a linha mostra; com termo, uma lista só, com a etiqueta "Arquivada"
- [x] Seção "Nova conversa" com os contatos sem direta (K `feature/conversas` `NovaConversa.kt`) ✔ cf960b3: só com termo e com algum contato, no fim da lista, como o web; os contatos pelo nome, login ou e-mail. O clique limpa a busca e abre a direta (2.8); a bolinha acende com a presença (2.15)
- [x] O aviso da direta incompleta (S8) na tela, com "Tentar de novo" (da 2.8) ✔ cf960b3: o diálogo "Não foi possível abrir a conversa", com o nome na incompleta; o "Tentar de novo" termina a mesma conversa
- [x] **Teste:** teste sem janela do filtro (com acentos) e da seção ✔ cf960b3: `app/rust/tests/busca_e_nova_conversa.rs` (3), mais 4 da regra (`lista.rs`) e 2 do ViewModel; 8 provocações pegas

### 2.10 Fixar, desafixar e reordenar (FC-207, CON-03)
- [x] "Fixar"/"Desafixar" pelo menu; `PATCH /conversa/fixadas {conversas:[ids na ordem]}` com a lista inteira, otimista, com *rollback* por `GET /conversas`; sem mudança, sem chamada ✔ d130e4f: o `pmnConversa` (`PopupMenu` do Iron) na linha, com "Fixar" ou "Desafixar"; no núcleo, os pedidos vão por uma fila, na ordem das mudanças, um depois da resposta do outro (duas mudanças seguidas chegavam trocadas ao servidor), e a recarga do erro espera o fim da fila. A arquivada fica sem menu até a 2.11
- [x] Arrastar uma fixada sobre outra com a linha indicadora (metade de cima = antes); sem arraste com termo no filtro (doc 03 §7.2) ✔ d130e4f: com os eventos de arraste do Iron; como o `on_drag_over` só vem na troca de destino e o `on_drag_drop` não traz a posição, a linha tem duas metades que recebem, à mostra só durante o arraste, com a linha de posição de cada uma; a arrastada fica com opacidade 0,5. Tudo no form
- [ ] **Teste:** reordenar no desktop aparece no web; erro do servidor (*fake*) volta a ordem — o erro com o *fake* ✔ d130e4f (`conversa-dados/tests/fixadas.rs`, 6, e `app/rust/tests/fixar_e_arrastar.rs`, 3 sem janela, com o menu e o arraste; 16 provocações pegas); 👤 falta reordenar no desktop e conferir no web (com o servidor de desenvolvimento: no fecho da Etapa 2, 2.31)

### 2.11 Arquivar (FC-208, CON-04)
- [x] `PATCH /conversa/arquivada {conversa, arquivada}`; seção "Arquivadas (N)" (K `core/model` `ListaConversas.kt`) — a seção recolhível já veio com a 2.6 (c4d03c8) ✔ fb0185a: pela fila das fixadas (2.10), com a arquivada e a desfixada na hora e a lista do servidor de volta no erro; "Arquivar"/"Desarquivar" no menu da linha (na arquivada, só "Desarquivar", como o web)
- [x] Arquivada não notifica, não toca som, não conta e fecha o toast existente (regra no núcleo; toast e som são da Etapa 5) ✔ fb0185a: `conversa_modelo::aviso` e o `AvisosDeMensagem` (`Nucleo::avisos()`): cada lote da sincronização vira `Aviso::Mostrar` (um som por lote), sem a arquivada nem a aberta com a janela focada; `Aviso::Fechar` ao arquivar; `total_de_nao_lidas` sem as arquivadas (para a 5.6)
- [x] **Teste:** mensagem numa arquivada não gera toast nem som (teste com *fake*) ✔ fb0185a: `conversa-dados/tests/avisos.rs` (3, pelo socket falso e a sincronização), `tests/arquivar.rs` (5), 3 da regra (`aviso.rs`) e `app/rust/tests/arquivar.rs` (2 sem janela); 11 provocações pegas
- [ ] **Teste:** 👤 a mesma conferência à mão, depois da Etapa 5 (alguém confere que não há toast nem som) — o automático com o toast e o som falsos ✔ ffa7d41 (5.11): `app/rust/tests/toasts.rs` `a_arquivada_nao_da_toast_nem_som_e_arquivar_tira_o_toast_da_conversa`; 👤 falta a conferência na janela e no alto-falante de verdade

### 2.12 Menu da conversa (FC-209, CON-05)
- [x] Clique direito no ponto do clique (recuado para caber), botão "Mais opções" no *hover*, Shift+F10/tecla Menu, Esc fecha (doc 03 §7.4) ✔ 7e82d0f: o clique direito como estava (o Iron já põe o menu dentro da janela); o `btnMaisOpcoes` só na linha sob o mouse (o `sob_o_mouse` do form o mantém na linha preenchida de novo), que abre o menu abaixo dele; a linha no Tab, com a borda de foco pelo teclado, e o Shift+F10 nela; o Esc do menu do Iron
- [ ] A tecla Menu abre o menu da linha com o foco ⛔ IR-36 (o Iron a traduz para `Key::Unknown`; o Shift+F10 faz o mesmo)
- [x] Itens "Fixar"/"Desafixar" e "Arquivar"/"Desarquivar" ("Abrir em nova janela" entra com o FC-903, Etapa 9) ✔ 7e82d0f: os das 2.10 e 2.11, pelo clique direito, pelo botão e pelo Shift+F10
- [x] Enter/Espaço na linha abre a conversa ✔ 1610c93 (na 3.2: sem modificador e sem a repetição da tecla; `app/rust/tests/chat.rs`)
- [x] **Teste:** teste sem janela por teclado (Shift+F10, setas, Enter, Esc) ✔ 7e82d0f: `app/rust/tests/menu_da_conversa.rs` (2 testes, o mouse e o teclado; 7 provocações pegas). O foco não volta para a linha depois do menu (IR-37)
- [ ] **Teste:** 👤 numa janela de verdade: o *hover*, o botão, o Shift+F10 e a borda de foco

### 2.13 Criar grupo (FC-211, CON-07)
- [x] Tela com os textos e regras do web ("Criar grupo", "Nome do grupo", ≥ 1 participante, Esc cancela) (K `feature/conversas` `CriarGrupo.kt`; W `components/CreateGroupModal.vue`) ✔ df3014a
- [x] `PUT /conversa {descricao, tipo:2}` → `PUT /conversa/usuario` para cada membro, **inclusive o criador**; falha parcial com aviso (S8): quem ficou de fora, e o "Tentar de novo" põe só os que faltam ✔ df3014a
- [x] Abrir o grupo criado ✔ 1610c93 (na 3.2: o grupo pronto fecha a janela e abre no chat; `app/rust/tests/criar_grupo.rs`)
- [x] **Teste:** portar `CriarGrupoViewModelTest.kt` (3 do núcleo, 3 do ViewModel e 3 sem janela; 16 provocações pegas) ✔ df3014a
- [ ] **Teste:** 👤 o grupo criado no desktop aparece no web com todos

### 2.14 Dados do grupo (FC-212, CON-08)
- [x] Painel à direita (K `feature/conversas` `membros/Membros.kt`; W `components/PainelGrupo.vue`), aberto pelo "Dados do grupo" do menu da linha (só no grupo) ✔ ef4577b
- [x] Abrir pelo avatar do grupo no cabeçalho (W `components/ChatHeader.vue`) ✔ 1610c93 (na 3.2; também pelo "Participantes e anexos")
- [x] Renomear (`PATCH /conversa {id, descricao}`); participantes com "(você)", de novo a cada WS 40 do grupo; adicionar ✔ ef4577b
- [x] A bolinha nos participantes (na 2.15, FC-213; eu também, como o web) ✔ 4038366
- [ ] Remover outro membro ⛔ o servidor só aceita o próprio vínculo (S15): sem o botão, como o Kotlin
- [x] "Sair do grupo" com o próprio vínculo (`DELETE /conversa/usuario?id=<vínculo>`, **não** o `usuario_id`) (S15) ✔ ef4577b
- [ ] Anexos do grupo ⛔ são o FC-809 (Etapa 8)
- [x] **Teste:** teste do mapeamento `conversa_usuario_id` (2 do modelo, 5 do núcleo, 3 do ViewModel e 5 sem janela, ✔ ef4577b); `verificar.ps1` limpo (✔ 0a2a3d7) e 29 das 30 provocações pegas, com a troca de participante na mesma quantidade no teste (a do `fechar` no fim da sessão sozinho, não: o `Sumiu` também fecha o painel) ✔ 7e3877e
- [ ] **Teste:** 👤 o nome novo e quem entrou aparecem no web, e a saída daqui tira o grupo da lista do web

### 2.15 Presença dos contatos (FC-213, PRE-01, PRE-02)
- [x] `PresencaRepositorio` (K `core/data` `presenca/PresencaRepositorio.kt` + teste; K `core/model` `Presenca.kt`): `GET /contatos/presenca` ao conectar + WS 60 `{usuario_id, online, estado, visto_em}`; guardar o último `visto_em` (`null` não apaga); chega também o meu próprio estado; só contatos de conversa direta; sem o socket, o meu some (o `onclose` do web) ✔ 4038366
- [x] Bolinha verde (ativo) e amarela (ausente, proposta de `cores.md`) na lista, nos contatos e no painel do grupo (W `components/IndicadorPresenca.vue`); o offline sem bolinha ✔ 4038366
- [x] A bolinha no cabeçalho do chat ✔ 1610c93 (na 3.2, a do outro da direta; o grupo não tem)
- [x] O meu status no avatar da barra (PRE-02; W `NavBar.vue`): verde, amarelo ou o cinza do offline (`presence_offline`), com a dica "Para os outros você aparece ..." no botão ✔ 4038366
- [x] **Teste:** teste do repositório (3 do núcleo, 2 do modelo, 1 da lista e 1 sem janela; 24 provocações, todas pegas) ✔ 4038366
- [ ] **Teste:** com uma conta no web ativa, parada 30 s e fechada, o desktop mostra verde, amarela e offline (manual, conferível pelo `ui_snapshot`)

### 2.16 Minha presença pelo WS 63 (FC-215, PRE-02, DSK-34)
- [x] Na `ConexaoTempoReal` (K `core/data` `tempoReal/ConexaoTempoReal.kt`, `presenca/UsoDoApp.kt`): mandar `{tipo:63, ativo, conversa_id}` **só quando muda** e logo depois de cada login no socket (no desktop, o `PresencaRepositorio::enviar_a_minha`, depois do meu WS 60 em cada conexão: o servidor descarta o 63 que chega antes, W6) ✔ cb8d190
- [x] `ativo:true` com a janela **visível**, a sessão desbloqueada e entrada nos últimos **30 s** (eventos da 1.18): o `UsoDoApp`, com o `on_minimize` e o `on_restore` do form e o `GetLastInputInfo` ✔ cb8d190
- [x] `conversa_id` = a conversa aberta enquanto a janela estiver visível, mesmo parada; **`conversa_id: null`** ao minimizar, esconder na bandeja ou bloquear (desde o `331083b`); só a conversa aberta (o servidor não confere: S22). O `Nucleo::definir_conversa_aberta` está pronto: quem chama é a tela da conversa (Etapa 3); a bandeja chama o `definir_janela_visivel` (2.19) ✔ cb8d190
- [ ] Com várias janelas (FC-903, Etapa 9), vale a janela ativa que mostra a conversa (E4) ⛔ as janelas da conversa são da Etapa 9
- [x] **Teste:** testes da regra com relógio controlado (6 do uso, 2 do núcleo, 1 do modelo e 1 sem janela; 38 provocações, todas pegas) ✔ cb8d190
- [ ] **Teste:** à mão, com outra conta no web: ativo → ausente 30 s depois → "nesta conversa" some ao minimizar e ao Win+L (o Win+L é feito pelo responsável)

### 2.17 Desktop × celular: regra D14 (FC-609, DSK-35, DSK-36, DSK-41)
- [x] **Fechar o WebSocket** ao bloquear a sessão, ao suspender, depois de **10 min** sem entrada e no primeiro 401 (doc 07 D14, §3.2; K `app` `conexao/ConexaoEmSegundoPlano.kt`) ✔ ffc92b3 (a `ConexaoTempoReal` do `conversa-dados`; o primeiro 401 já fechava antes de tudo, 1.9 e 1.14)
- [x] Com ele fechado, *polling* REST de 30–60 s (`/mensagens/novas`, `/chamadas/pendentes`, `/atividades/novas`) ✔ ffc92b3 (a cada 30 s); a notificação local é o toast do FC-603 🆕 ✔ 3755148 (5.3: o toast segue os avisos da sincronização, com o socket aberto ou fechado; teste `com_o_socket_fechado_pela_regra_d14_o_toast_vem_pela_atualizacao`) — no app 🆕 ✔ ffa7d41 (5.11): `app/rust/tests/toasts.rs` `com_o_socket_fechado_pela_regra_d14_o_polling_traz_o_toast_e_o_som_e_o_nao_perturbe_cala` (a bandeja e a sessão bloqueada, o toast e o som pelo *polling*, sem repetir, calados pelo "não perturbe" até o prazo do relógio controlado)
- [x] Reabrir e ressincronizar ao desbloquear, ao retomar e na primeira entrada; manter aberto com chamada ativa (ligar na Etapa 6) ✔ ffc92b3 (a conexão nova ressincroniza, 1.15; o `Nucleo::definir_chamada_ativa` espera o `GerenciadorChamadas`); 🆕 ligado ✔ b109708 (6.2: o `GerenciadorChamadas::do_nucleo` avisa a regra fora de `Inativo`; teste `com_a_chamada_o_socket_fica_aberto_e_ao_acabar_a_regra_volta_a_valer`)
- [x] Aviso nas Configurações "Com o Conversa aberto e em uso neste computador, o celular não recebe notificações" (opcional: escolher o tempo) ✔ b762de6 (8.2: o quadro "O celular" na aba Notificações e sons, com o texto do "Fazer" do FC-804; o "escolher o tempo" opcional não foi feito: os 10 minutos são do servidor)
- [x] **Teste:** testes da regra com relógio controlado e o *fake* dos eventos do sistema ✔ ffc92b3 (6 pelo núcleo em `tests/regra_d14.rs`, 7 do uso, 1 da conexão, 1 do modelo; 45 provocações pegas)
- [ ] **Teste:** ⚠️ 👤 com o desktop aberto e a sessão bloqueada (ou parado há 10 min), uma mensagem gera push no celular; ao voltar, o desktop recupera tudo sem duplicar (critério 5 do doc 07 §8; precisa do celular do responsável)
- [ ] Remover a regra quando o servidor tiver S2/S18 ⛔ depende do servidor (seção "Dependências do servidor")

### 2.18 Faixa "sem conexão em tempo real" (FC-214, GER-02)
- [x] Depois de 5 s sem socket (e fora da regra D14), "Conexão em tempo real indisponível — usando atualização periódica" (acentuado; W4), com "Tentar agora" (W `App.vue`; K `core/ui` `AvisosGlobais.kt`) ✔ 24ad689 (a vigia da `ConexaoTempoReal` e o `pnlSemTempoReal` do `principal.json`)
- [x] *Polling* de 8 s só nesse período ✔ 24ad689 (as mensagens novas e as chamadas pendentes, a primeira um período depois de cair)
- [x] **Teste:** com o servidor e o socket falsos ✔ 24ad689: 4 pelo núcleo (`conversa-dados/tests/sem_tempo_real.rs`) e 1 sem janela (`app/rust/tests/sem_tempo_real.rs`); 25 provocações, 24 pegas e 1 equivalente
- [ ] **Teste:** ⚠️ 👤 `docker stop api` → faixa em ~5 s; ao voltar, some e ressincroniza (o servidor de desenvolvimento é compartilhado com outras sessões); olhar a faixa na janela de verdade

### 2.19 Bandeja e encerramento (FC-227, DSK-03, DSK-04)
- [x] Menu da bandeja "Abrir Conversa" e "Sair do Conversa"; clique simples abre; dica com o número de não lidas ✔ a275d0c (a dica pelo `total_de_nao_lidas`, sem as arquivadas; o selo vem com o FC-616, 5.6)
- [ ] O item "Não perturbe" no menu da bandeja ⛔ o item é ligado no FC-614 (Etapa 5): o menu do `TrayIcon` não tem item desabilitado
- [x] O X fecha para a bandeja (configurável, aviso na primeira vez) pelo `on_close_query`; Alt+F4 = X ✔ a275d0c (o `fechar_para_a_bandeja` das preferências, ligado; a escolha na tela é do FC-804; o aviso é a notificação `ntfBandeja`). A 8.2 (✔ b762de6) não pôs a escolha: o web e o Kotlin não a têm, e o lote não a pediu
- [x] "Sair do Conversa" encerra o processo e tira o ícone ✔ a275d0c (fechar o principal encerra o app, e o `Drop` do `tray-icon` tira o ícone; sair da chamada antes ⛔ Etapa 6)
- [x] O ícone volta se o Explorer reiniciar: conferir no `TrayIcon` do Iron; senão, `TaskbarCreated` (doc 04 §3.5) ✔ a275d0c (conferido no código: o `tray-icon` 0.25.1 do Aylis trata o `TaskbarCreated`; ver na máquina é o teste ⚠️ abaixo)
- [x] **Teste:** sair pelo menu encerra o processo e o ícone some; X esconde e mantém o socket (dentro da regra D14) ✔ a275d0c: 4 pelo núcleo (`conversa-dados/tests/bandeja.rs`) e 3 sem janela (`app/rust/tests/bandeja.rs`, o fim do app pelo `close_requested`); 27 provocações pegas
- [ ] **Teste:** 👤 na janela de verdade: o X e o Alt+F4 escondem, o aviso aparece uma vez, o clique traz a janela, a dica com as não lidas, e o "Sair do Conversa" tira o ícone e encerra o processo
- [ ] **Teste:** ⚠️ reiniciar o Explorer não perde o ícone (avisar antes: a barra de tarefas some por alguns segundos)

### 2.20 Permissões de uso (FC-814, GER-09)
- [x] `PermissoesDeUso` em `conversa-modelo` (K `core/model` `PermissoesDeUso.kt` + teste; W `utils/permissoesUso.ts`): `GET /usuario/permissoes` no início da sessão (e a cada volta da janela escondida, `Nucleo::permissoes`) ✔ 79cce5e
- [x] No `app/`, a conferência por tela (≈ K `core/ui` `PermissoesDeUsoLocal.kt`): esconder ou travar cada ação que a pessoa não pode, **em cada tela que nascer depois desta** (nesta etapa, o "Novo grupo" sem a `grupo`) ✔ 79cce5e
- [x] 403 da rota → a mensagem do servidor, sem quebrar (o `ErroApi` da 1.12; provado em `criar_grupo.rs`) ✔ 79cce5e; no perfil, mandar só as chaves que mudaram ⛔ o perfil é da Etapa 8
- [x] **Teste:** antes, copiar `permissao_usuario` (restaurar no `psql` depois); com uma conta de teste sem `enviar_anexo`, o botão some e um envio forçado mostra a mensagem do 403 ⛔ o botão de anexo é da Etapa 4: até lá, provar com uma ação desta etapa — provado com o "Novo grupo" e o servidor falso (`app/rust/tests/permissoes_de_uso.rs`, `crates/conversa-dados/tests/permissoes.rs`) ✔ 79cce5e; no servidor de desenvolvimento ⚠️ 👤 (mexe no banco compartilhado)

### 2.21 "Visto por último" e "nesta conversa" (FC-216, PRE-03)
- [x] `subtitulo_presenca` em `conversa-modelo` (K `core/model` `Presenca.kt` `subtituloPresenca` + `PresencaTest.kt`): "nesta conversa", "ativo agora", "ausente", "visto por último hoje/ontem/em dd/MM às HH:MM" ✔ 99625b8 (o visto no fuso do dia em que foi)
- [x] `GET /conversa/presentes` ao abrir e WS 63 `aberta`; " · nesta conversa" nos membros do grupo ✔ 99625b8 (`PresencaRepositorio::presentes`, também a cada conexão; à direita da linha no painel); o subtítulo no cabeçalho do chat ✔ 1610c93 (na 3.2: "nesta conversa", em destaque, na direta)
- [x] **Teste:** teste do `subtitulo_presenca` com os casos do Kotlin ✔ 99625b8 (e `conversa-dados/tests/presentes.rs`, `app/rust/tests/presenca.rs`; 33 provocações pegas)

### 2.22 Ausente com o visto por último (FC-226, PRE-03, CFG-09)
- [x] "ausente · visto por último …" e, com a conversa aberta e a pessoa ausente, "nesta conversa · visto por último …" (K FC-226) ✔ 99625b8 (o `SubtituloPresenca` da 2.21; os textos vão com o cabeçalho, Etapa 3)
- [x] Texto da Privacidade "…ausente quando ele está escondido ou parado há 30 segundos…" no `locales` (a aba é da Etapa 8); o parado de 30 s do próprio desktop não é opcional: está na 2.16 ✔ b762de6 (8.2: o quadro "Status" na aba Conta › Privacidade)
- [ ] **Teste:** com o B parado 30 s no web, o cabeçalho do A mostra "nesta conversa · visto por último hoje às HH:MM" 👤 com o web de verdade (fica para o responsável). O caminho está testado com o socket falso no fecho da Etapa 3 (4b2ac41): o WS 60 ausente com o `visto_em` e o WS 63 dão o texto em destaque, e o ativo o tira (`app/rust/tests/chat.rs`, `o_ausente_com_a_conversa_aberta_mostra_quando_foi_visto`, 3 provocações pegas)

### 2.23 Imagem ou emoji do grupo (FC-217, CON-15, GER-07)
- [x] Mostrar `emoji`/`avatar_url` do grupo em todos os avatares (K `core/data` `AvatarDoGrupo.kt`) ✔ fc18240: o emoji na lista (2.6), no painel do grupo (2.14) e agora no "Criar grupo"; a foto (`avatar_url`) entra com os downloads da Etapa 4, como a das outras listas (2.6)
- [x] Editar nos dados do grupo e ao criar: "Emoji" e "Remover"; `PATCH /conversa {id, avatar_anexo_id, emoji}` (um tira o outro) (K `feature/conversas` `EscolhaAvatarGrupo.kt`) ✔ fc18240: o `alterar_avatar_do_grupo` e o avatar da criação (depois dos membros, também no "Tentar de novo"); no painel, vai na hora, com "Salvando..."; o seletor é o `EmojiPicker` do Aylis
- [x] "Imagem" com recorte 256 px JPEG; só anexo próprio e concluído (S19) ✔ 04344ab (na 4.2: o "Imagem" abre o diálogo de arquivo; o quadrado do meio, 256×256, JPEG 85%; no painel sobe na hora e vai no `PATCH`, no "Criar grupo" sobe ao criar, antes do grupo; a imagem sobe e é confirmada antes do `PATCH`; até os downloads (4.5), o avatar do painel mostra o JPEG que subiu enquanto ele é a imagem do grupo)
- [ ] **Teste:** trocar no desktop aparece no web (e o WS 40 atualiza o outro lado) — o emoji com o *fake* ✔ fc18240 (`conversa-dados/tests/criar_grupo.rs` e `dados_do_grupo.rs`; `app/rust/tests/criar_grupo.rs` e `dados_do_grupo.rs`, sem janela; 44 provocações pegas); 👤 falta conferir com o web no servidor de desenvolvimento (no fecho da Etapa 2, 2.31); a imagem com o *fake* ✔ 04344ab (`app/rust/tests/dados_do_grupo.rs` e `criar_grupo.rs`, com o diálogo de arquivo falso; 👤 conferir com o web junto com o emoji)

### 2.24 Seção "Chamadas (N)" na lista (FC-218, CON-01)
- [x] Conversas `chamada:true` não fixadas nem arquivadas, recolhível, antes de "Arquivadas"; com termo no filtro, tudo junto (K `core/model` `ListaConversas.kt`) ✔ c4d03c8 (feito com a 2.6): `separar_secoes` e o cabeçalho no form; o "com termo, tudo junto" entra com o filtro (2.9)
- [x] **Teste:** teste da montagem das seções ✔ c4d03c8: `lista.rs` `as_secoes_chamadas_e_arquivadas`, `telas/conversas` `as_secoes_ficam_no_fim_fechadas_e_abrem_com_as_conversas_delas` e o clique no teste de tela

### 2.25 Ícone de grupo na lista (FC-219, CON-01)
- [x] Ícone de pessoas com o nome acessível "Conversa em grupo" no lugar da etiqueta "Grupo" ✔ c4d03c8 (feito com a 2.6): o `icoGrupo` (`fluent:people`, dica "Conversa em grupo")
- [ ] **Teste:** 👤 o Narrador lê "Conversa em grupo" (alguém ouve o Narrador)

### 2.26 Cadastro fechado (FC-220, AUT-02)
- [x] `GET /cadastro` → `{aberto}` (pública) antes de mostrar "Não tem conta? Criar conta"; fechado, o link some ✔ 9802a98 (feito com a 2.5): o login pergunta ao abrir e ao trocar de servidor; sem resposta, o link fica; teste sem janela `com_o_cadastro_fechado_o_criar_conta_some` (provocado)
- [ ] **Teste:** com o cadastro fechado no servidor de desenvolvimento, o link não aparece (reabrir o cadastro depois)

### 2.27 Bots de IA (FC-221, CON-16)
- [x] `bot` nos contatos e na conversa; pílula "Bot" na direta (K FC-221) — o `bot` nos contatos (1.10, `e8115c8`) e na conversa ✔ 13bef54 (`ids_dos_bots` e `Conversa::com_bot`, só a direta); a pílula ✔ 1610c93 (na 3.2: logo depois do nome, com "Responde com a IA")
- [ ] Nada de ligar para bot; bot fora da lista de confirmação (S27) — a regra da lista ✔ 13bef54 (`confirmacao::lista_de_confirmacao`, do `Confirmacao.kt`); os botões de chamada do cabeçalho somem na direta com bot ✔ 1610c93 (3.2); ⛔ as outras telas: ligar (6.6) e o "Quem precisa confirmar" (7.19)
- [ ] **Teste:** com um bot no servidor de desenvolvimento, sem botão de chamada e com a pílula — as regras com testes ✔ 13bef54 (`conversa-modelo`, 3; 10 provocações pegas); a tela sem janela, sem chamadas e com a pílula ✔ 1610c93 (`app/rust/tests/chat.rs`); ⛔ 👤 um bot no servidor de desenvolvimento

### 2.28 Contatos pelo WS 66 e na reconexão (FC-222, CON-11, AUT-11)
- [x] `{"tipo":66}` → `GET /usuario/contatos`; reler também ao reconectar (S34: reler de novo depois de alguns segundos, a conferir); guardar o `criado_em` ("Usuário desde") (doc 01 §6.6) ✔ f90d8da: o 66 e a releitura a cada (re)conexão já vinham da 1.15 (`cbdd32d`), e o `criado_em` fica no banco desde a 1.10 (`e8115c8`); agora o 66 relê na hora e de novo 1 s depois (S34), uma vez só por rajada e não se a sessão mudou na espera
- [ ] **Teste:** renomear uma conta no web atualiza o desktop sem reiniciar — com o *fake* ✔ f90d8da (`conversa-dados/tests/sincronizacao.rs`, `o_66_rele_os_contatos_na_hora_e_de_novo_um_pouco_depois_uma_vez_so`; 6 provocações pegas); 👤 falta renomear no web com o servidor de desenvolvimento (no fecho da Etapa 2, 2.31)

### 2.29 "Gravando áudio…" na lista (FC-224, CON-01, ENV-16)
- [x] Pontinhos e texto na cor de gravando, com prioridade sobre o "digitando" ✔ bc19756 (na 3.17, registro `2026-11-13-39`): na linha, os pontinhos vermelhos com a dica "Gravando áudio..." (como o web; o Kotlin troca a prévia pelo texto), e o gravando vence
- [ ] **Teste:** gravar no web mostra o texto na lista do desktop — com o socket falso ✔ bc19756 (`tests/chat.rs`, o WS 5 na linha da direta); 👤 falta gravar no web com o servidor de desenvolvimento

### 2.30 Ocultar a barra de navegação (FC-229, GER-10)
- [x] Botão "Ocultar menu" no pé da barra e "Mostrar menu" para voltar, guardado nas preferências (W `components/NavBar.vue`) ✔ c37c6e7 (registro `2026-11-13-13`): o `btnOcultarMenu` no pé da barra e a aba `pnlAbaDoMenu` no pé da borda esquerda, com o ponto das atividades; a escolha no `menu_oculto` das preferências, para todas as contas
- [x] **Teste:** a escolha sobrevive a reabrir o app ✔ c37c6e7: `app/rust/tests/menu_oculto.rs` (três aberturas com as mesmas preferências, o mouse e o teclado, o "Sair da conta" e o ponto), `conversa-dados/tests/menu_oculto.rs` (2) e `conversa-sessao/tests/sessao.rs`; 19 provocações pegas

### 2.31 Fecho da Etapa 2
- [ ] Fazer o **Teste** pendente da 1.9 (token invalidado → socket fechado e login), agora com o FC-202: com o servidor falso, feito na 2.4 (`d3f3ef9`); falta 👤 o mesmo com o servidor de desenvolvimento (invalidar o token de uma conta de teste) e o push do celular (2.4)
- [ ] 👤 Com o servidor de desenvolvimento: um cadastro novo e um repetido (2.5), e o cadastro fechado esconde o link (2.26; reabrir depois). Com o servidor falso, feitos (`9802a98`)
- [ ] 👤 Com o servidor de desenvolvimento e o web: fixar, desafixar e arrastar as fixadas no desktop aparece no web na próxima carga (2.10; o servidor não avisa as outras sessões, S43). Com o servidor falso, feito (`d130e4f`)
- [x] Segurança (FC-958, Q.2): a senha não aparece no registro nem no disco (2.2, 2.5); o 401 fecha o socket antes de tudo (2.4); só a conversa aberta no 63 (2.16); registrar no histórico com os testes ✔ 51b9974 (registro `2026-11-13-15`, "Segurança da F1"): a lista com os testes de cada regra, mais o login sem token (`o_login_sem_o_token_nao_entra_nem_guarda_nada`, novo) e os dados da conta que saem com ela, com a resposta no ar que voltava ao banco, achada no fecho e corrigida antes (`f2e71ab`, registro `2026-11-13-14`); o `cargo deny` limpo
- [ ] Acessibilidade (FC-951, Q.3): 👤 login e lista de conversas só pelo teclado e com o Narrador (alguém ouve) — o teclado ✔ 51b9974 (registro `2026-11-13-15`, "Acessibilidade"): `tela_de_login.rs`, `navegacao.rs`, `menu_da_conversa.rs` (Shift+F10), `menu_oculto.rs` e o Esc e o Enter dos diálogos; 👤 falta o Narrador; a tecla Menu ⛔ IR-36 e o foco de volta na linha ⛔ IR-37
- [x] Doc 05: marcar o que a etapa entrega, com evidência ✔ 51b9974: GER-05 🟡, GER-01 com o que a etapa ligou, DSK-37 ⬜ com o ⛔, o cabeçalho e a §5.8 recontados por *script* (§2: 3 ✅, 25 🟡, 1 ➖, 149 ⬜; §4: 2 ✅, 21 🟡, 18 ⬜); nenhuma linha da F1 vira ✅ sem os 👤
- [ ] **Teste:** entrega da F1 (doc 07 §7): servidor e login; lista de conversas viva (fixar, arquivar, presença, digitando); contatos; grupos; "Sair"; regra D14; o script da 1.3 limpo — com o servidor e o socket falsos ✔ 51b9974 (registro `2026-11-13-15`, "Entrega da F1": a evidência de cada parte; o `verificar.ps1` "Tudo certo", 645 testes); os eventos do digitando são da 3.17 (✔ bc19756); 👤 faltam os das linhas 1 a 3 e os de cada item com o servidor de desenvolvimento e o web

---
## Etapa 3 — Mensagens: núcleo (F2)

> Bloco E. Iron: IR-01, IR-03, IR-02, IR-06 (as mais pesadas; sem a IR-01 não há lista de mensagens boa: doc 04 R4).
> **Entrega (doc 07 §7):** chat com lista virtual, paginação correta, envio otimista, status, oculta, bolha de chamada, *links*, digitando, respostas de postagem.
> **Ordem corrigida:** o FC-223 (pastas) vem antes do FC-318, que depende dele. O FC-225 depende do FC-419 (Etapa 4) e fica ⛔ até lá.
> **Segurança:** texto de mensagem sempre como texto, nunca como HTML (W1); só `http`/`https` abrem no navegador; conteúdo de mensagem nunca no registro.

### 3.1 Iron da etapa (IR-01, IR-03, IR-02, IR-06)
- [x] Conferir o espaço no C: (parar abaixo de ~1 GB) ✔ 4382f88 (20,3 GB livres no começo da IR-01; `cargo clean` do app antes da bateria, 17,2 GB no fim)
- [x] IR-01, parte 1 (worktree `iron-conversa`, `iron-controls-base` `recycler.rs`): propriedades `anchor = top|bottom` e `load_more_at = end|start|both`, com o evento `on_load_more` dizendo o lado ✔ 4382f88 (na `aylis-conversa`, sem commit lá: `anchor` = `start`|`end`, e o começo num evento próprio, `on_load_previous`; registro `2026-11-13-16`)
- [x] IR-01, parte 2: `insert_items(at, count)` mantendo a âncora e `invalidate_sizes(from, count)` refazendo as somas das alturas ✔ 4382f88 (na `aylis-conversa`, sem commit lá)
- [x] IR-01, parte 3: `scroll_to(index, align, offset)` e barra de rolagem do tema ✔ 4382f88 (na `aylis-conversa`, sem commit lá)
- [x] IR-01 no Iron (worktree `iron-conversa`): `VirtualList` para chat com as partes acima, todas com nome no registro; teste em `crates/iron-controls/tests/virtual_list.rs`; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável — feito na `aylis-conversa` (teste, bateria, `ajustes-pendentes.md` e registro `2026-11-13-16`, ✔ 4382f88); commit na `aylis-conversa` ✔ f71de57, autorizado pelo responsável em 2026-11-15 (registro `2026-11-15-59`; sem push, que é do autor do Aylis)
- [x] IR-03 no Iron (worktree `iron-conversa`, `iron-controls-base`/`iron-markdown`): `auto_size` e `selectable` no `Markdown` (ou um `RichText` só de leitura), trechos com estilo do tema (`mention`, `highlight`) e evento `on_span_click` (tipo + valor); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável — feito na `aylis-conversa`, no próprio `Markdown` (testes, provocações, `ajustes-pendentes.md` e registro `2026-11-13-17`, ✔ eaa0003); a bateria vai junto com a da IR-02 e da IR-06 (a linha **Teste** da bateria, abaixo); commit na `aylis-conversa` ✔ f71de57, autorizado pelo responsável em 2026-11-15 (registro `2026-11-15-59`; sem push, que é do autor do Aylis)
- [x] IR-02 no Iron (worktree `iron-conversa`, `iron-controls-base`/`iron-core`): `measure_item(index, width)` monta o modelo fora da tela, chama o `on_bind` e devolve a altura do layout, com cache por índice e largura; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável — feito na `aylis-conversa`: o `measure_item` e a propriedade `measure_items` (a lista mede sozinha cada item depois do `on_bind`), com `Ui::queue_message` e `Component::free_method` no núcleo (testes, provocações, `ajustes-pendentes.md` e registro `2026-11-13-18`, ✔ 14d0f05); a bateria vai junto com a da IR-06 (a linha **Teste** da bateria, abaixo); commit na `aylis-conversa` ✔ f71de57, autorizado pelo responsável em 2026-11-15 (registro `2026-11-15-59`; sem push, que é do autor do Aylis)
- [x] IR-06 no Iron (worktree `iron-conversa`, `memo.rs`): `Memo` de chat com `auto_size`/`max_height`, `submit_on_enter` (evento `on_submit`; Shift+Enter e Ctrl+Enter quebram), sugestões ancoradas no cursor para `@` (a `show_suggestions` do editor de código, generalizada) e `set_highlights` para as menções; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável — feito na `aylis-conversa` (`memo_chat.rs`): `auto_size`/`max_height`, `submit_on_enter` com `on_submit` (o Ctrl+Enter **envia**, como no web: `editor/pecas.ts`), `suggest_triggers` com `on_suggest`/`on_suggestion_pick` e a lista por cima do form ancorada no gatilho (`show_suggestions(itens, tipo)` e `Memo::suggest`), e `highlight_words` no lugar do `set_highlights` (testes, provocações, `ajustes-pendentes.md` e registro `2026-11-13-19`, ✔ 1ce9fa1); a bateria vai na linha **Teste** abaixo; commit na `aylis-conversa` ✔ f71de57, autorizado pelo responsável em 2026-11-15 (registro `2026-11-15-59`; sem push, que é do autor do Aylis)
- [x] Para cada IR sem commit autorizado, usar o contorno do doc 09 §2 (IR-02: altura calculada com `measure_text_wrapped`; IR-03: `Label` sem seleção + "Copiar texto" no menu; IR-06: `on_key_down` + `suppress_key` e altura no `on_change`; a IR-01 não tem contorno bom) e anotar no histórico ✔ f71de57: não foi preciso, as quatro têm commit na `aylis-conversa` (registro `2026-11-15-59`)
- [x] **Teste:** IR-01 — com 100 mil itens de altura variável, inserir 60 no topo mantém o mesmo item no mesmo pixel; `giant_screen` sem regressão ✔ 4382f88 (`inserting_60_at_the_top_keeps_the_same_item_on_the_same_pixel`, provocado; `giant_screen` em release passou)
- [x] **Teste:** IR-03 — teste de selecionar e copiar; altura igual em Direct2D e Skia (`partial_paint`) ✔ eaa0003 (`the_text_is_selectable_and_copyable` e `without_selectable_nothing_is_selected_but_links_still_work`; `text_height.rs`: a altura do layout é a da pintura e a mesma no Skia e no DirectWrite, em cinco larguras; provocados)
- [x] **Teste:** a bateria do Iron passa com as quatro IR, sem falha nova em relação à linha de base (a do Aylis, na `aylis-conversa`: 1320 passam e 9 falham, todas da linha de base; `giant_screen`, `wasm32` e `cargo ndk` passaram; registro `2026-11-13-19`) ✔ afabf04

### 3.2 Tela de chat e cabeçalho (FC-300, CON-09)
- [x] Form do chat com o *ViewModel* (K `feature/chat` `ChatTela.kt`, `ChatViewModel.kt`; W `components/ChatHeader.vue`) ✔ 1610c93: o `frmChat` (`forms/chat/chat.json`) embutido no `lytConversa`, no lugar do "Selecione uma conversa.", uma conversa de cada vez; o clique, o Enter e o Espaço na linha abrem, e a linha da aberta fica marcada (`pnlAberta`); a aberta vai ao núcleo (`definir_conversa_aberta`); fecha quando a conversa sai da lista e com o fim da sessão
- [x] Abrir a direta que a "Nova conversa" criou (o `EventoDaLista::DiretaAberta`, da 2.9) ✔ 1610c93 (e o grupo criado, da 2.13)
- [x] Cabeçalho: avatar clicável (abre o painel da 2.14), bolinha, subtítulo (membros / digitando / gravando / presença, da 2.21), membros por `GET /conversa/usuarios`; na direta com bot, a pílula "Bot" ao lado do nome, com a dica "Responde com a IA" (`Conversa::com_bot`, da 2.27; W `ChatHeader.vue`) ✔ 1610c93: os participantes também a cada WS 40 do grupo; quem digita e quem grava pelo `definir_atividade`, que a 3.17 trocou pela presença (✔ bc19756); o avatar da direta não abre nada até o perfil (Etapa 8)
- [x] Botões "Chamada de voz", "Chamada de vídeo" (ligados na Etapa 6; nenhum na direta com bot, 2.27), "Participantes e anexos" e "Pesquisar na conversa" (FC-505, Etapa 7) ✔ 1610c93: as chamadas pela permissão de cada uma (2.20), à mostra e travadas até a Etapa 6 (🆕 ligadas na 6.6, bc31462); o "Pesquisar" travado até a Etapa 7; o "Participantes e anexos" só no grupo, abrindo o painel da 2.14
- [x] **Teste:** teste sem janela do cabeçalho de direta e de grupo ✔ 1610c93 (`app/rust/tests/chat.rs`, 5; 3 de unidade do `montar_cabecalho`; 2 provocações pegas: o Enter e o layout dos textos)
- [ ] **Teste:** 👤 numa janela de verdade: o cabeçalho com um título comprido, a pílula "Bot" e as cores do subtítulo

### 3.3 Carregar e paginar (FC-301, MSG-01)
- [x] `MensagensRepositorio` (K `core/data` `mensagens/MensagensRepositorio.kt`): `GET /mensagens?conversa&mensagemreferencia&mensagensprevias&mensagensseguintes` (máximo 100); abrir com 80 prévias; 60 para cima; 60 para baixo depois de um salto ✔ cce229d (registro `2026-11-13-21`): `conversa-dados/src/mensagens.rs` (`Nucleo::mensagens()`), o banco como fonte da tela e o `observar` da conversa aberta; as seguintes (`carregar_seguintes`) prontas e testadas, ligadas na tela com o salto (7.8) 🆕 c02ee8c: o salto da 7.8 não precisou delas (traz as páginas de trás para a frente até a mensagem, sem buraco; o `trazer_ate`)
- [x] Referência = primeira/última mensagem **salva**; descartar a repetida; parar quando vier menos que o pedido; ordem `coalesce(visivel_em, inserida)`, depois `id` (W `utils/ordemMensagens.ts`) ✔ cce229d: o `primeira_salva` e o `ultima_salva` do banco pela ordem do chat (não pelo id), sem as otimistas nem as respostas de postagem; a sincronização usa a mesma
- [x] Lista de mensagens na `VirtualList` da IR-01: abrir no fim, carregar no topo **sem a tela pular** (K `core/ui` `ManterNoTopo.kt` + teste; W `composables/useScrollManager.ts`); "Carregando mensagens…" ✔ cce229d: o `lstMensagens` com `anchor: end` e `load_more_at: start`; as anteriores pelo `insert_items`; a pílula "Carregando mensagens anteriores" no topo, com "Tentar de novo" quando falham; a bolha provisória (o texto como texto ou um marcador) até a 3.5
- [x] Altura das bolhas pela IR-02 ou calculada no app (🆕 pela IR-02: `measure_items` na lista, o modelo da bolha com `auto_size` e o `on_bind` preenchendo pelo `part`; `invalidate_sizes` quando a imagem carrega ou chega reação; registro `2026-11-13-18`) ✔ cce229d: a altura pela IR-02; a largura da bolha calculada no `on_bind` (até 75% da linha); o `invalidate_sizes` vem com as bolhas de imagem e de reação; a largura acompanha a lista (o `on_resize` refaz as linhas) ✔ 8aa464f (registro `2026-11-13-22`)
- [x] **Teste:** rolar até o início com 1.000 itens *fake* sem travar nem pular (teste sem janela) ✔ cce229d (`app/rust/tests/mensagens_do_chat.rs`, 2, com a `ConversaFalsa`: até a mensagem 1 em 3,3 s, a do topo no mesmo pixel a cada volta; 2 provocações pegas)
- [ ] **Teste:** 👤 rolar até o início de uma conversa com 1.000+ mensagens sem travar nem pular (alguém rola e olha)
- [x] O teste de rolagem (`abrir_traz_as_recentes_no_fim_e_rolar_ate_o_comeco_nao_pula`) deixa 14 avisos "evento de frmPrincipal.frmChat.lstMensagens adiado" (já na verificação da 3.5; registro `2026-11-13-27`): ver qual handler do form está rodando quando a lista dispara o evento e se algo chega atrasado à tela ✔ c1234c0 (registro `2026-11-13-29`): era o `lstMensagens_resize`, que chamava o `refresh` dentro dele; os `on_bind` chegavam depois da medida, e a linha ficava com a medida do conteúdo antigo. O `refresh` vai para a fila, e os avisos sumiram (25 na 3.8)
- [x] A linha do tamanho da bolha depois de a lista mudar de largura ✔ c1234c0: o teste da rolagem confere as linhas à vista depois de abrir e a cada largura da janela (provocado: com o `refresh` dentro do handler, uma linha 39 px mais baixa que a bolha)
- [x] Fotos das telas do chat sem janela, com o renderizador: `fotos_do_chat` (ignorado; `cargo test -p conversa --test mensagens_do_chat fotos -- --ignored`), em `target/fotos` ou na pasta do `CONVERSA_FOTOS` ✔ c1234c0 (o grupo e a direta; servem às comparações com o web da 3.7 e da 3.8)

### 3.4 Modelo de mensagem completo (FC-302, doc 01 §10.2)
- [x] `Mensagem` em `conversa-modelo` (K `core/model` `Mensagem.kt`; K `core/network` `MensagemDtos.kt`): `remetente` (só o primeiro nome); status `recebida/visualizada/reproduzida` booleanos; `excluida_em`, `visivel_em` ✔ e8115c8 (da 1.10, registro `2026-11-09-22`; conferido na 3.4, registro `2026-11-13-23`)
- [x] `mensagem_referencia{tipo, mensagem}` recursiva, `reacoes[]`, `postagem`, `pastas`, `confirmacao` ✔ e8115c8 (da 1.10; a volta pelo banco com a 3.3, cce229d)
- [x] Conteúdos 1–9 com `transcricao_*`, `duracao`, `intensidade`; tipo desconhecido vira marcador, nunca bolha vazia; a figurinha mostra "Figurinha" até a Etapa 7 e a localização mostra "Localização" até a Etapa 8 ✔ e8115c8 (os conteúdos) e bc82507 (os marcadores: `partes_da_bolha`, uma parte por conteúdo; o desconhecido com "Conteúdo que esta versão ainda não mostra", do Kotlin)
- [x] **Teste:** testes com as *fixtures* de mensagens (inclusive tipos 6–9 e um desconhecido) ✔ e8115c8 (`conversa-rede/tests/desserializacao.rs`) e bc82507 (`as_mensagens_das_fixtures_nunca_dao_bolha_vazia` em `telas::chat`)

### 3.5 Classificação das bolhas (FC-303, MSG-07)
- [x] `classificar_mensagem` em `conversa-modelo` com a prioridade do web: oculta > chamada > postagem > imagem > enquete (tipo 8, mesmo com referência) > figurinha > código > emoji > com referência > texto curto > padrão (W `utils/classificarMensagem.ts`; K `core/model` `Chat.kt` + `ChatTest.kt`) ✔ 0185713 (registro `2026-11-13-24`): `conversa_modelo::chat`, com a localização do web depois da figurinha, a citação só quando a citada existe e o texto curto contado em UTF-16; a detecção dos emojis (3.20) veio junto
- [x] Bolhas no `app/` (K `feature/chat` `Bolhas.kt`): texto **selecionável** com quebra e trechos clicáveis (IR-03; contorno: `Label` + "Copiar texto" no menu) ✔ e5faa61 (registro `2026-11-13-25`): a bolha de texto é o `Markdown` da IR-03 (`selectable`, sem parar no Tab), com as menções como trecho `mention:` (o clique e o visual do web na 7.11; os *links* na 3.16) e o marcador em itálico; a bolha de cada tipo chega na etapa dela (oculta 3.6, chamada 3.7, postagem 3.18, emojis 3.20, código e Markdown 7.14)
- [x] Texto de mensagem sempre como texto, **nunca como HTML** (W1) ✔ e5faa61: `markdown_da_bolha` escapa toda a pontuação ASCII; o recuo e a linha vazia com o espaço fixo (U+00A0; o Copiar da 7.10 precisa devolvê-lo como espaço)
- [x] **Teste:** testes portados de `classificarMensagem.ts` (os do Kotlin) ✔ 0185713 (`chat::testes`, 7, com os casos do web que o Kotlin não tem: a localização e o 𝔸 que vale 2; 3 provocações pegas)
- [x] **Teste:** um texto com `<b>` aparece literal ✔ e5faa61 (`telas::chat`: 13 textos maldosos lidos pelo `aylis::markdown::parse` dão um parágrafo só, sem formatação; `mensagens_do_chat.rs` `as_bolhas_mostram_o_texto_como_foi_escrito`: o `<b>` desenhado literal; 5 provocações pegas)

### 3.6 Mensagem oculta (FC-304, MSG-16)
- [x] Bolha "Mensagem oculta" + clique (ou Enter/Espaço com foco) para revelar; sem menu e sem reações; fora da galeria; citação de oculta aparece como "Mensagem oculta" (W `components/BolhaExcluida.vue`) ✔ 6e27be2 (registro `2026-11-13-26`): a bolha tracejada pelo tema (`Panel.bolha_oculta_*`, sem cor nova), com o `eye-off` e "Mensagem oculta" em itálico; revelada, o conteúdo original com o "Mensagem oculta" pequeno em cima, e a dica do web em cada estado. O "sem menu" já está na 7.2, a galeria "sem ocultas" na 4.7, e as reações e a citação ganharam a linha delas (7.3, 7.7); a hora, o nome e os vistos chegam com a 3.8 e a 3.11
- [x] **Teste:** ocultar no web troca a bolha no desktop pelo WS 3 ✔ 6e27be2 (`mensagens_do_chat.rs` `ocultar_em_outro_lugar_troca_a_bolha_pelo_ws_3_e_o_clique_revela`: o WS 3 do socket falso com o `excluida_em` do `GET /mensagem/status`; o clique, a lista refeita, o Enter e o Espaço; 7 provocações pegas)

### 3.7 Bolha de chamada (FC-305, MSG-13)
- [x] Parser do JSON tipo 6 `{chamada_id, tipo, status, iniciada, finalizada, duracao, participantes[]}` com as datas **sem** o padrão ISO-Z (§9.8) (K `core/model` `HistoricoChamadas.kt` + `ResumoDaChamadaTest.kt`) ✔ e8115c8 (feito na 1.10, registro `2026-11-09-22`): o `ler_chamada_da_mensagem` do `conversa-rede`; o `ResumoDaChamadaTest.kt` citado é o do resumo do histórico de chamadas, e o parser da mensagem é o `lerChamadaDaMensagem` do Kotlin
- [x] Bolha com os textos e cores do web e "Ligar de novo" (ligado na Etapa 6) (W `components/BolhaChamada.vue`) ✔ c04d388 (registro `2026-11-13-27`): o ícone do tipo num círculo da cor da situação (os estilos `*chamada*` do tema, o fundo a 15% pelo `/15`, sem cor nova), o título em peso médio, o nome com a duração (`formatar_duracao`) ou o status, em vermelho quando falhou, e no grupo uma linha por participante (o texto do Kotlin, sem os ícones do web); de 220 a 320 de largura; as mesmas cores dos dois lados, como no Kotlin. O clique ("Ligar de novo") fica com a Etapa 6 (🆕 ligado na 6.6, bc31462), e o "Ver chat da chamada" com a 6.29; a hora e os vistos chegam com a 3.8 e a 3.11. Corrige a largura do ícone da oculta (3.6), que vinha do `bounds` antes do layout
- [x] **Teste:** teste do parser com as datas do §9.8 ✔ e8115c8 (`desserializacao.rs` `resumo_da_chamada_no_conteudo_tipo_6_com_datas_sem_fuso`, `mapeadores.rs`); a bolha sem janela ✔ c04d388 (`mensagens_do_chat.rs` `a_chamada_tem_a_bolha_com_o_tipo_a_situacao_e_os_participantes`: a direta encerrada, a minha perdida e a de grupo; as cores, o peso, os textos dentro da bolha e as larguras; 9 provocações pegas)
- [ ] **Teste:** 👤 comparação visual com o web (capturas dos dois)

### 3.8 Separadores e remetente (FC-306, MSG-02)
- [x] "Hoje"/"Ontem"/"seg., 05/10/2026" com formatos pt-BR fixos, não os da localidade do Windows (K `core/model` `Texto.kt`) ✔ 3764e21 (🆕 a referência do Kotlin é o `rotuloDia` do `core/model/Chat.kt` e o `FORMATO_DIA` do `feature/chat/ChatTela.kt`; o `Texto.kt` não tem o dia; registro `2026-11-13-28`)
- [x] Nome só nas recebidas de grupo, quando muda o remetente; hora local convertida só na tela ✔ 3764e21 (o dia e a hora pela data efetiva; o espaço a mais na troca de remetente, como o web; as anteriores do mesmo dia tiram o separador da que era a primeira sem a bolha pular)
- [x] **Teste:** testes com fuso e virada de dia ✔ 3764e21
- [x] "Hoje" depois da meia-noite: com o chat aberto na virada do dia, os rótulos ficam como estavam até a lista refazer as linhas (refazer na virada) ✔ c9be2e4 (`telas/chat/virada.rs`: o `tmrVirada` do `chat.json`, de um disparo, para a próxima meia-noite local, com um segundo de folga e o horário de verão; no disparo, se o dia virou, a lista refaz as linhas à mostra, e ele arma de novo. Parado com a janela escondida (`janela_escondida.rs`); a volta refaz se o dia mudou. O rótulo pelo relógio da tela; teste sem janela com o `RelogioControlado` em `app/rust/tests/virada_do_dia.rs`; registro `2026-11-15-57`. A pasta aberta, 3.22, e a lista das conversas têm o mesmo "hoje" e ficam para quando alguém mexer nelas)
- [ ] **Teste:** 👤 comparação visual com o web (capturas dos dois)

### 3.9 Enviar texto: otimista, com fila (FC-307, ENV-01)
- [x] `EnvioMensagens` em `conversa-dados` (doc 07 §3.4; K `core/data` `mensagens/EnvioMensagens.kt`): mensagem otimista (id negativo) gravada no SQLite antes da rede; fila persistente numa tarefa ✔ b84d484 (registro `2026-11-13-30`): a otimista e a linha da fila numa transação (`Banco::por_na_fila`); a tarefa acorda com a mensagem nova, a sessão, o socket que conecta e a espera (10 s a 5 min); a ordem das otimistas por `abs(id)`
- [x] `PUT /mensagem {conversa_id, conteudos:[{ordem, tipo:1, conteudo}]}` → troca do id; erro definitivo → "Reenviar"/"Apagar"; sem rede, espera; 403 de permissão → o motivo ✔ b84d484: a troca pela real de uma vez (`GET /mensagens` só dela; sem ela, a otimista com o id do servidor), com a geração de antes do PUT; 5xx e 429 contam até 5 e marcam "falhou"; outro 4xx desiste na hora, e o 403 vai às `recusas()` com o motivo; `reenviar`/`descartar` no `EnvioMensagens`. A resposta perdida depois de gravar duplica: S50 (doc 08)
- [x] A S50 (a mensagem que sai duas vezes quando a resposta do `PUT` se perde) na tabela de prioridades do doc 08 (§5, ordem 5, com a S51; pendência da rodada 4) ✔ 84b222c (registro `2026-11-15-39`)
- [x] A bolha que falhou: "Não enviada" com "Reenviar" e "Apagar" embaixo (K `Bolhas.kt`, o `TextButton` na cor de erro); o motivo da recusa (403) acima do campo, como o `erro` do W `MessageInput.vue` ✔ 36702aa (registro `2026-11-13-31`): o `lytFalhaPropria` no form, logo abaixo da minha que falhou; a faixa `bnrErroCampo` com o motivo do servidor (ou "Não foi possível enviar a mensagem."), fechada no envio seguinte. O relógio da otimista fica com a 3.11
- [x] Campo de mensagem (K `feature/chat` `CampoMensagem.kt`; W `components/MessageInput.vue`): Enter envia, Shift+Enter quebra, Tab = 4 espaços, "Digite uma mensagem", altura automática (IR-06; contorno: `on_key_down` + `suppress_key`) (🆕 pela IR-06: o `Memo` com `auto_size`, `max_height` e `submit_on_enter`, o envio no `on_submit` e o campo limpo com `text` vazio; o Ctrl+Enter também envia, como no web; registro `2026-11-13-19`) ✔ 36702aa: o `memMensagem` (até 160) com o botão de enviar dentro dele, embaixo à direita, como no web (o `Button.enviar` e o `Memo.campo_mensagem` no tema); só espaços não manda; o envio vai para depois do handler, com a guarda do texto igual (dois Enter mandam uma); a lista vai até a minha pelo remetente (W `useScrollManager`). Teste: `tests/envio_no_chat.rs` (4 e as fotos)
- [x] **Teste:** enviar com a API fora → sai sozinha quando ela volta, sem duplicar ✔ b84d484 (no núcleo: `crates/conversa-dados/tests/envio.rs`, `sem_rede_espera_e_sai_quando_o_servidor_volta_uma_vez_e_na_ordem`)
- [x] **Teste:** fechar o app com uma pendente → sai ao reabrir ✔ b84d484 (no núcleo: `a_fila_que_ficou_sai_na_abertura_seguinte`, com o banco em arquivo e dois núcleos)

### 3.10 Marcar como visualizada (FC-308, MSG-04)
- [x] `POST /mensagem/visualizar {conversa, mensagem}` para cada mensagem de outro, não visualizada e totalmente visível, **só com a janela ativa** e o form da conversa ativo e não minimizado (doc 03 §7.11); uma chamada por mensagem (S9) ✔ 8661a9b (registro `2026-11-13-32`): a linha com o fim à mostra (2 de folga, como o web), de outra pessoa, no servidor e não vista; "olhando" = a janela com o foco (`on_activate`/`on_deactivate`), não minimizada e o chat à mostra; o `on_bind`, a roda e o resize da lista pedem (a `VirtualList` não avisa a rolagem: IR-38); a já pedida não vai de novo nesta conta
- [x] Reavaliar ao voltar o foco; descontar o contador depois do sucesso; fechar o toast ao zerar (o toast é da Etapa 5) ✔ 8661a9b: o foco, a restaurada e a volta à seção do chat olham de novo; as não lidas descem no banco pelas que mudaram, depois da resposta; fechar o toast ao zerar fica na 5.5 (já tem a linha)
- [x] **Teste:** com a janela minimizada, nada é marcado (o web continua mostrando ✓✓ cinza); ao focar, marca ✔ 8661a9b: `vistas_no_chat.rs` (`so_com_a_janela_ativa_marca_e_o_contador_desce`, `so_vai_a_que_aparece_com_o_fim_e_a_roda_e_a_subida_mostram_as_outras`), `vistas.rs` do núcleo e o do banco, com 16 provocações; o ✓✓ no web, na validação

### 3.11 Status de entrega (FC-309, MSG-08, MSG-10)
- [x] Relógio/✓/✓✓/✓✓ na cor primária (o relógio inclui a otimista saindo da fila da 3.9, que hoje é a bolha comum) ✔ d89bd6f (registro `2026-11-13-33`): os cinco ícones no form (Material Symbols, `status_entregue`/`status_lida`/`erro`), a coluna de 14 + 4 fora da bolha, a de chamada com a coluna vazia; a que falhou com o erro (Kotlin)
- [x] WS 3 `{grupo, mensagens:"12,13"}` → `GET /mensagem/status?conversa=&mensagem=12,13` (só nas minhas), inclusive `excluida_em`; bot fora da confirmação (S27) ✔ d89bd6f: o núcleo já fazia (cbdd32d, `ws3_atualiza_o_status_so_nas_minhas_mensagens_e_o_oculto_em_todas`); a tela refaz a linha que muda. S27 anotada: o ✓✓ é o agregado do servidor, e a lista sem bots entra com a confirmação (Etapa 7)
- [x] **Teste:** ler no web muda o ícone no desktop ✔ d89bd6f: `status_no_chat.rs` (`o_icone_segue_o_status_e_o_ws3_troca_na_hora`, com o WS 3 do socket falso), o do modelo e o de unidade, com 16 provocações; a leitura no web de verdade, na validação

### 3.12 Respostas de postagem não prendem o contador (FC-316, MSG-22 mínimo)
- [x] Ler `postagem` no DTO; `POST /postagem/visualizar {postagem_id}` quando a postagem aparece (K `MensagensRepositorio.kt` `visualizarPostagem`) ✔ 86e393c (registro `2026-11-13-34`): o DTO já lia (e8115c8); o `visualizar_postagens` do núcleo, uma vez por (postagem, resposta mais recente), com a regra das vistas da 3.10; o contador desce pelo `vistas` do servidor, depois da resposta, e a postagem é relida
- [x] Tratar o WS 64; os ids do WS 3 que são respostas (fora do fluxo) são procurados uma vez, nunca em laço (S17) ✔ 86e393c: já feito na sincronização (cbdd32d, `ws64_de_outra_pessoa_rele_a_postagem_e_a_lista_e_avisa_a_resposta_a_minha_nao` e `ws3_com_resposta_de_postagem_que_nao_esta_no_fluxo_busca_uma_vez_so`); a postagem relida pelo 64 refaz a linha, e a tela pede de novo
- [x] **Teste:** abrir um grupo com resposta de postagem não lida zera o contador (teste com *fake*) ✔ 86e393c: `postagem_no_chat.rs` (`abrir_o_grupo_com_resposta_de_postagem_nao_lida_zera_o_contador`, com o WS 64 e a minimizada) e `postagens_vistas.rs` do núcleo, com 10 provocações

### 3.13 Abrir conversa por *link* ou notificação (FC-314, CON-12)
- [x] Abrir a conversa **recarregando as mensagens**; `?mensagem=` vai à mensagem (o salto é o FC-505, Etapa 7); a entrada externa (`conversa://`, instância aberta) é o FC-617 (Etapa 5) ✔ e50a1e9 (registro `2026-11-13-35`): a outra conversa já recarregava (o chat novo começa pelas recentes); a que já está aberta recarrega no mesmo chat (`ChatViewModel::recarregar`, como o `selecionarConversa` do web), um pedido por vez; o `?mensagem=` fica com o salto 🆕 c02ee8c: ligado na 7.8 (`links::pedir` salta)
- [x] **Teste:** abrir pela lista uma conversa que recebeu mensagem enquanto estava fechada mostra a mensagem nova já carregada ✔ e50a1e9: `abrir_conversa.rs` (o socket mudo, o clique na linha; também a aberta, os dois cliques e a falha), com 5 provocações
- [ ] **Teste:** ⚠️ clique num toast abre a conversa com a mensagem nova já carregada — 🆕 com o toast falso ✔ 3755148 (`app/rust/tests/toasts.rs`: o toque no corpo abre a conversa no Chat com a mensagem do toast carregada); 👤 com o toast de verdade, no fecho da Etapa 5 — conferido no fecho ✔ ffa7d41 (5.11): o teste é o `o_clique_abre_a_conversa_e_com_ela_aberta_e_focada_nao_ha_toast` (e, com a janela na bandeja, `com_a_janela_na_bandeja_o_clique_e_o_responder_trazem_a_janela_e_o_marcar_como_lida_nao`); o 👤 continua

### 3.14 Marcador da votação (FC-315, MSG-20)
- [x] Até a Etapa 7, a bolha tipo 8 mostra "📊 Votação" + "Abra a votação no web" (nunca vazia) ✔ ec590eb (registro `2026-11-13-36`): as duas linhas em itálico, uma linha da bolha para cada (`texto_do_marcador` e `linhas_da_bolha`); a prévia da lista continua só com "📊 Votação"
- [x] **Teste:** uma votação criada no web aparece com o marcador ✔ ec590eb: `mensagens_do_chat.rs` (`a_votacao_aparece_com_o_marcador_e_onde_votar`, o conteúdo tipo 8 como o web cria: o Markdown, o itálico no desenho e as duas linhas de altura) e a foto do grupo, com 3 provocações

### 3.15 "Últimas" e botões de rolagem (FC-310, MSG-03, MSG-05)
- [x] Linha "Últimas" com as regras do web: sem linha com a janela focada e a ≤ 500 px do fim; reposicionar ao perder o foco (W `components/MessageList.vue`; doc 03 §7.11) ✔ fc2bd48 (registro `2026-11-13-37`): a linha no form (o traço e o rótulo na linha da lista); a abertura com não lidas põe a linha acima da primeira e ela no alto; a que chega segue as regras, e a linha à mostra segura a lista; a carga espera a lista relida (`EmDia`), e nada é visto antes da abertura
- [x] "Ir para o final"; "Há novas mensagens"; rolar ao fim só se perto do fim ✔ fc2bd48: os dois botões no form e no tema; a rolagem salta, sem animação (IR-39), e a largura do "Há novas mensagens" fica no form (IR-40)
- [x] **Teste:** teste das regras portado ✔ fc2bd48: os 4 testes do indicador do web (`MessageList.test.ts`) e mais 4 nas regras; `ultimas_no_chat.rs` com a tela (6 testes e as fotos); o do `EmDia` no `conversa-dados`; 13 provocações
- [ ] **Teste:** 👤 manual com a janela sem foco (alguém olha a linha "Últimas")

### 3.16 *Links* (FC-311, MSG-11)
- [x] Regras de `parseLinks` (pontuação, `www.`) em `conversa-modelo` (W `utils/formatters.ts`; K `core/model` `Texto.kt` + `TextoTest.kt`) ✔ e980dee (registro `2026-11-13-38`): `separar_texto` (as menções primeiro, os *links* entre elas), `separar_links` com o `\s` do JavaScript e a pontuação do fim do web, `destino_do_link` e `abre_no_navegador`; no Kotlin, as regras ficam no `Chat.kt`
- [x] Abrir no navegador padrão (`AppLink.open_url`) **só `http`/`https`**, pelo `on_link` do `Markdown` (🆕 a IR-03 deixou o `on_span_click` para as menções, `mention:id`; registro `2026-11-13-17`) ✔ e980dee: o `abrir_o_link` do `ligacao.rs`, ligado ao `on_link` dos dois lados no form; o *link* na cor `primaria` e sublinhado; o endereço não vai ao registro
- [x] **Teste:** testes portados das regras; `javascript:` não abre ✔ e980dee: os do web e do Kotlin no `texto.rs`, o W1 com os *links*, `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https` (com o serviço de *links* falso) e a foto; 20 provocações pegas
- [x] 🆕 Os *links* da oculta revelada (3.6) abrem sem ocultar a bolha (W `BolhaExcluida.vue`, o `CONTROLES`): o texto revelado recebe o mouse, com o `on_link` e um `on_click` que oculta só fora do *link*; o cursor fora do *link* fica com a IR-41 (registro `2026-11-13-38`) ✔ e980dee: `na_oculta_revelada_o_link_abre_e_nao_oculta`

### 3.17 Digitando e gravando (FC-312, ENV-15, ENV-16)
- [x] `POST /conversa/digitando {id}` a cada 2,5 s (o último adiado, não perdido) (K `feature/chat` `ChatViewModel.kt`; W `stores/chat.ts`) ✔ bc19756 (registro `2026-11-13-39`): o `AvisoDeDigitando` (`conversa-dados`), com a janela numerada e o pendente; o `ao_digitar` do campo (só com algo além de espaços) e o `reiniciar` na mensagem que vai; o `avisar_gravando` fica pronto para a gravação (4.6)
- [x] WS 4/5 com expiração de 4 s, some quando chega mensagem; textos de grupo do web; bot "digitando" a cada 3 s ✔ bc19756: a expiração numerada no `PresencaRepositorio::marcar` (o aviso seguinte recomeça a conta; o meu não conta; a mensagem nova e o fim da sessão limpam); o `atividade_na_conversa` pelo nome (o do contato, o do participante ou "Usuário #id", em ordem de nome) com os textos do web no cabeçalho
- [x] Voltar à 2.29 (FC-224, "Gravando áudio…" na lista) e fazer o que esperava este item ✔ bc19756: a 2.29 marcada
- [x] 🆕 Acima do campo, como no web (`MessageInput.vue`): a linha na borda de cima do campo, azul ou vermelha, pulsando, e, com o chat no fim (`usuarioNoFimDoChat`, 56 px), o chip com os pontinhos e o texto do cabeçalho; a largura do chip pelo código (IR-42) e a linha sem o brilho (IR-43) (registro `2026-11-13-39`) ✔ bc19756: a faixa `lytAtividadeAcima` no alto do `pnlCampo`, a `lytLinhaAtividade` sobre o campo e a `FloatAnimation` do pulso, tudo no form; `o_chip_de_quem_digita_so_aparece_com_a_lista_no_fim` e as fotos `chat-digitando.png` e `chat-gravando.png`
- [x] **Teste:** testes do *throttle* e da expiração com relógio controlado ✔ bc19756: 4 do *throttle* (`src/digitando.rs`) e 5 da expiração (`tests/digitando.rs`) com o relógio do tokio parado; 2 com o socket e o servidor falsos; 3 de unidade; a direta e o grupo com a tela (`tests/chat.rs`); o envio (`tests/envio_no_chat.rs`); o chip só no fim (`tests/ultimas_no_chat.rs`); 30 provocações pegas

### 3.18 Bolha de postagem com respostas (FC-317, MSG-22, MSG-07)
- [x] Cartão na largura toda: "Postagem · <remetente>", título, contagem ("Nenhuma resposta ainda"/"1 resposta"/"N respostas"), selo "N novas", avatar em cada resposta (K `feature/chat` `BolhaPostagem.kt`; W `components/BolhaPostagem.vue`) ✔ 59712ea (registro `2026-11-13-40`): o `pnlPostagem` no form no lugar da bolha, com o cabeçalho, o texto, a hora, a contagem e o selo; as respostas são cópias da linha modelo `lytRespostaPostagem` do form, com o avatar no lugar solto (IR-44)
- [x] As 2 últimas respostas, "Ver todas as N"/"Mostrar menos" (`GET /postagem/respostas?id=`), "Mensagem apagada" ✔ 59712ea: o `respostas_do_cartao` e o `EstadoDasPostagens` (só as linhas que mudaram são repreenchidas); a busca uma vez por resumo, de novo a cada abertura e quando chega resposta com o cartão aberto
- [x] "Responder à postagem" leva ao campo com a faixa "Respondendo à postagem de <remetente>" (`PUT /mensagem {…, postagem_id}`) ✔ 59712ea: o botão marcado (estilo `responder_postagem`), o foco no campo e o ×; a minha na fila embaixo da postagem, com o relógio ou com "Não enviada", "Reenviar" e "Apagar", até a postagem relida (`trocar_a_resposta`, numa transação)
- [ ] **Teste:** responder no desktop aparece embaixo da postagem no web 👤 com o servidor de desenvolvimento e uma conta de teste (manda mensagem: fica para o responsável). O caminho está testado com os *fakes* (59712ea): o `PUT` com o `postagem_id` e a postagem relida (`conversa-dados/tests/envio.rs`, `conversa-banco/tests/banco.rs`) e a tela (`app/rust/tests/respostas_da_postagem.rs`, 4 sem janela e as fotos)

### 3.19 Teclado do chat (FC-320, ENV-12)
- [x] `key_preview` do form: letra/número/símbolo digitado fora de um campo vai para o campo de mensagem, no fim (ignorar Ctrl/Alt sem AltGr, IME, campo focado, diálogo aberto) (doc 03 §7.1) ✔ 0fe6d0c (sem o `key_preview`: a tecla que nenhum controle usou sobe até o `on_key_down` da janela, como o `keydown` do web sem o `defaultPrevented`; o Espaço também, fora do botão e da linha da lista, que o usam)
- [x] Esc fecha painéis; foco no campo ao trocar de conversa e ao responder ✔ 0fe6d0c (o X do painel do grupo é o `cancel_button`: o menu aberto fica com o Esc antes; o foco volta ao campo; o "Responder" já punha o foco desde a 3.18)
- [x] **Teste:** teste sem janela: com o foco na lista, digitar "a" põe "a" no campo ✔ 0fe6d0c (`teclado_do_chat.rs`, 2: a letra no fim, o AltGr, o Ctrl, o Backspace, o Espaço, a busca, outra seção, o menu e o Esc do painel; 26 provocações em duas rodadas)

### 3.20 Mensagem só de emojis (FC-313, MSG-14)
- [x] Detecção por *code point* em `conversa-modelo` (K `core/model` `Emojis.kt`); bolha com fonte grande, sem fundo (W `components/BolhaEmoji.vue`) — a detecção ✔ 0185713 (com a 3.5: `conversa_modelo::chat::eh_so_emoji`, a regra do web pelas propriedades do Unicode); a bolha ✔ c0e8e2e (`pnlEmoji*` sem fundo, o texto em 36 com a linha de 1,25, a hora na pílula da cor da bolha; a família "Segoe UI Emoji" contorna a IR-45; `emojis_no_chat.rs`, 12 de 13 provocações pegas)
- [x] **Teste:** testes da detecção (com ZWJ e bandeiras) ✔ 0185713 (`chat::testes::so_emojis`: tom de pele, família com ZWJ, ❤️ com FE0F, 🇧🇷; o 1️⃣ e só FE0F/ZWJ não contam)

### 3.21 Pastas de mensagens (FC-223, CON-17)
- [x] `PastasRepositorio` (K `core/data` `pastas/PastasRepositorio.kt` + teste; W `stores/pastas.ts`): só na direta; criar (nome ≤ 60), renomear, cor (paleta do web), compartilhar com a outra pessoa, excluir (só o dono, com confirmação) ✔ 07b143d (`conversa-dados/src/pastas.rs`, no `SyncManager`; as cores do web em `conversa_modelo::pasta::CORES_PASTA`, dado e não tema; `tests/pastas.rs`, 4, com o servidor falso do `src/pastas.ts`)
- [x] WS 67 relê a pasta inteira (S31, S32, S33); limites e mensagens do servidor ✔ 07b143d (relê a lista da conversa já lida, sem aplicar o aviso; a ressincronização relê as lidas; a recusa traz o texto do servidor, no aviso com o título da ação)
- [x] Painel "Pastas de mensagens" no menu do cabeçalho (W `components/PainelPastas.vue`) ✔ 07b143d (o botão da direta, marcado com o painel aberto; a lista, a pasta nova, o menu do "⋯"; contornos da IR-46 e da IR-47; `pastas_no_chat.rs`, 4 sem janela e as fotos; 23 de 24 provocações pegas)
- [ ] **Teste:** criar no desktop aparece no web (pasta compartilhada) 👤 com o servidor de desenvolvimento e uma conta de teste (fica para o responsável). O caminho está testado com os *fakes* (07b143d): o `PUT` com o corpo do web e o WS 67 relendo a lista (`conversa-dados/tests/pastas.rs`, `app/rust/tests/pastas_no_chat.rs`)

### 3.22 Pasta aberta e marcas nas bolhas (FC-318, MSG-23, MSG-24)
- [x] Até 3 bolinhas na cor da pasta nas bolhas ✔ 245761c (as marcas no banco, mudadas por pôr, tirar, excluir e o WS 67; na minha atrás do ✓, na de outra pessoa depois da bolha, abrindo a pasta; a cor como `#RRGGBBAA`, contorno da IR-48)
- [x] Tela da pasta com `GET /pasta/mensagens` (50 por página, `antes`), "Ver na conversa", "Tirar da pasta" (um ou vários; `DELETE` com corpo JSON), sem "Pedir confirmação" nem "Ocultar" (K `feature/chat` `Pastas.kt`; W `components/ChatDaPasta.vue`) ✔ 245761c (o `frmPastaAberta` por cima do chat, aberto pela linha do painel e pela bolinha; Ctrl + clique e a pílula; o menu da mensagem; o Esc; "Ver na conversa" da não carregada fica com a 7.8; `pasta_aberta.rs`, 3 sem janela e as fotos; 14 de 14 provocações pegas) 🆕 c02ee8c: a não carregada salta pela 7.8
- [ ] **Teste:** pôr na pasta no web marca a bolha no desktop (WS 67) 👤 com o servidor de desenvolvimento e o web (fica para o responsável). O caminho está testado com os *fakes* (245761c): o WS 67 `incluir`/`tirar` muda as bolinhas na tela (`app/rust/tests/pasta_aberta.rs`) e as marcas no banco (`conversa-dados/tests/pastas.rs`)

### 3.23 Sugestões de pasta pela IA (FC-225, CON-18)
- [x] Com a IA ligada, "Sugerir pastas"; `POST /pastas/sugerir` (com `ignorar`) e `GET /pastas/sugestao` até sair de "processando" (K `core/data` `ia/SugestoesRepositorio.kt`) ✔ 6ace5ae (o "IA ligada" que esperava o FC-419 veio da 4.12, pelo `Nucleo::recursos()`; o `PastasRepositorio::sugerir` consulta a cada 2 s; a seção no pé do painel "Pastas", com o botão apagado durante a análise e o erro em vermelho; fechar o painel larga a análise)
- [x] ✓ põe na pasta, ✕ ignora (guardado por pessoa e conversa, no banco local: S21, S42); "Aceitar todas"; nada entra sem a pessoa confirmar ✔ 6ace5ae (as ignoradas no `sync_estado`, na chave `sugestoes_ignoradas.<usuário>.<conversa>`, com as últimas 2000, apagadas ao sair da conta; o "Aceitar todas" faz uma chamada por pasta e para na recusa; 3 testes de dados, 3 sem janela e as fotos; 16 de 16 provocações pegas)
- [ ] **Teste:** com um servidor de IA, sugerir e aceitar 👤 com um servidor de IA de verdade (a conferir no de desenvolvimento; fica para o responsável). O caminho está testado com os *fakes* (6ace5ae): o pedido com as ignoradas, as consultas até ficar pronta, o ✓, o ✕ e o "Aceitar todas" (`conversa-dados/tests/sugestoes_de_pastas.rs`, `app/rust/tests/sugestoes_de_pastas.rs`)

### 3.24 Fecho da Etapa 3
- [x] Fazer o **Teste** pendente da 2.22 (FC-226: "nesta conversa · visto por último" no cabeçalho) ✔ 4b2ac41 (registro `2026-11-15-07`): `chat.rs` `o_ausente_com_a_conversa_aberta_mostra_quando_foi_visto`, com o socket falso e a hora no fuso local; o web de verdade fica 👤 na linha da 2.22
- [x] Segurança (FC-958, Q.2): texto como texto, nunca HTML (3.5); só `http`/`https` (3.16); conteúdo de mensagem fora do registro (conferir o registro de uma sessão com envio e recebimento); o que grava resposta do servidor (as mensagens da conversa aberta, a fila de envio, o rascunho) anota a geração do banco antes de pedir e grava pelo `no_banco_da_conta`, para nada voltar depois do "Sair da conta" (registro `2026-11-13-14`); registrar no histórico ✔ 4b2ac41 (registro `2026-11-15-07`, "Segurança da F2"): a lista com os testes de cada regra; o registro de todas as threads numa sessão com login, arquivo, envio e WS 2 (`registro_do_chat.rs`, novo); o achado do fecho: a fila de envio gravava o arquivo que subiu, a tentativa e o "falhou" sem a geração, e a mensagem da conta que saiu ia com o token da seguinte (a mesma id local); corrigido, com a barra que some no fim da sessão (`envio_com_anexos.rs`, `a_conta_que_sai_com_o_arquivo_subindo_nao_mexe_na_fila_da_seguinte`); o rascunho é da 7.18; 12 de 13 provocações pegas
- [ ] Acessibilidade (FC-951, Q.3): 👤 abrir uma conversa e mandar uma mensagem só pelo teclado e com o Narrador (alguém ouve) — o teclado ✔ 4b2ac41 (registro `2026-11-15-07`, "Acessibilidade"): o Enter e o Espaço na linha (`chat.rs`), o Enter que envia (`envio_no_chat.rs`), a letra fora do campo e o Esc do painel (`teclado_do_chat.rs`), a oculta pelo Enter e pelo Espaço (`mensagens_do_chat.rs`); 👤 falta o Narrador
- [x] Testes (FC-950, Q.1): cobertura medida e registrada ✔ d6d6ea9 (registro `2026-11-15-11`, na `iron` juntada: 94,3% das linhas e 93,0% das regiões do núcleo; `ferramentas/cobertura.ps1 -Limpar`)
- [x] Doc 05: marcar o que a etapa entrega, com evidência ✔ 4b2ac41: as 20 linhas da F2 (3 ✅: MSG-14, ENV-01 e ENV-12; 15 🟡 com o que falta; o MSG-21 e o ENV-24 ⬜, na 7.19), as da F4 que a etapa adiantou (CON-17, CON-18, MSG-20, MSG-23, MSG-24, ENV-16) e o PRE-03; o cabeçalho e a §5.8 recontados por *script* (§2: 6 ✅, 46 🟡, 1 ➖, 125 ⬜; §4 sem mudança)
- [ ] **Teste:** entrega da F2 (doc 07 §7): chat com lista virtual, paginação correta, envio otimista, status, oculta, bolha de chamada, *links*, digitando, respostas de postagem; o script da 1.3 limpo — com o servidor e o socket falsos ✔ 4b2ac41 (registro `2026-11-15-07`, "Entrega da F2": a evidência de cada parte); o script da 1.3 (o `verificar.ps1`) limpo na `iron` juntada ✔ d6d6ea9 (registro `2026-11-15-11`: 1003 passaram, 0 falharam, 30 ignorados; o `cargo deny` ok); 👤 faltam os de cada item com o web (3.3, 3.7, 3.11, 3.18)

---
## Etapa 4 — Anexos e mídia (F3)

> Bloco F + FC-956 (dados locais, do Bloco L). Iron: IR-04, IR-07, IR-11, IR-12, IR-08 (a IR-07 é P0: o web grava a voz em `audio/webm` com Opus). A IR-30 (campo com peças) fica na Etapa 7, como no doc 09 §4; aqui só a decisão (FC-416).
> **Entrega (doc 07 §7):** enviar e receber imagens, áudios (gravação tipo 5), vídeos e arquivos; visualizador; PDF; transcrição; arrastar e soltar; colar.
> **Ordem corrigida:** o FC-416 (decisão) vem antes do FC-415, que depende dele. O FC-412 usa a janela "Inserir código" do FC-515 (Etapa 7): essa parte fica ⛔.
> **Segurança:** identificador de anexo aceito só se casar com `^[0-9a-f]{64}$` (S45), antes de virar caminho, cache ou URL; SHA-256 conferido no download; arquivo salvo com Mark-of-the-Web; `Authorization` nunca na URL assinada; câmera e microfone só por ação explícita; nenhum token sai com um HTML anexado.

### 4.1 Iron da etapa (IR-04, IR-07, IR-11, IR-12, IR-08)
- [x] Conferir o espaço no C: (parar abaixo de ~1 GB) ✔ 166465f (registro `2026-11-15-35`: conferido no começo de cada bloco da rodada 4, com o target comum dos três lotes; abaixo de 10 GB, só os executáveis de teste com mais de uma hora saíram, 116 de uma vez; no pior momento, 347 MB livres, e nenhum cargo deste lote rodou até voltar; no fim, 8,0 GB e nenhum cargo mais; nenhum `cargo clean`)
- [ ] IR-04 no Iron (worktree `iron-conversa`, `iron-core` `platform.rs` + `iron-platform-winit`): `ClipboardService` com `get_image`/`set_image`, `get_files` e `get_html`/`set_html` (Windows: `CF_DIB`/`CF_HDROP`/`CF_HTML`) e evento `on_paste` no `Memo`/`Edit` com o tipo do conteúdo (e `suppress` para o app tratar); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável
- [ ] IR-07 no Iron (worktree `iron-conversa`, `iron-media`): decodificador Opus (o caminho escolhido no P4, 0.8) + demuxer WebM/Matroska (feature `mkv` do symphonia) atrás de um componente provedor; vídeo WebM/VP9 pelo Media Foundation quando houver o codec, com aviso claro quando não houver; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-11 no Iron (worktree `iron-conversa`, `iron-core`/`iron-d2d`/`iron-skia`): GIF e WebP animados no `ImageView`, com o relógio rodando só enquanto visível ("parado não gasta"); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-12 no Iron (worktree `iron-conversa`, `iron-controls-base`): componente `ImageViewer` (classe nova completa: doc 09 §1.4) com zoom (roda, pinça, duplo clique), arrastar, ajustar à janela, setas para a galeria, girar, fundo escuro, Esc fecha e eventos para "Baixar", "Encaminhar" e "Ir para a mensagem"; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-08 no Iron (worktree `iron-conversa`, `iron-media`): gravar comprimido em arquivo — voz em AAC/M4A pelo Media Foundation (como o Android) ou Opus/WebM, com o nível para a onda; vídeo com áudio para a câmera; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [x] Para cada IR sem commit autorizado, usar o contorno do doc 09 §2 (IR-11: primeiro quadro; IR-12: abrir no programa do sistema; IR-08: WAV, ~11 MB por minuto; IR-07: a `FonteOpus` do P4 no `AudioPlayer::open`, sem o componente `MediaPlayer`; IR-04 não tem contorno) e anotar no histórico — 🆕 a IR-04 ganhou contorno, em uso desde a 4.15 (✔ 249e34f): a área de transferência do Windows lida pelo `conversa-sistema` (`AreaDeTransferencia`; registro `2026-11-15-20`) ✔ 166465f (registro `2026-11-15-35`, "os contornos", cada um conferido no código e nos testes: IR-11, o primeiro quadro do GIF e o WebP como está (`imagens.rs`); IR-12, um form do app, o `frmVisualizador` (4.7, 4.23), no lugar do programa do sistema; IR-08, o WAV mono em trechos (`gravador.rs`, 4.9); IR-07, a `FonteOpus` no áudio (4.8) e o `SomDoWebm` no vídeo (4.11); IR-04, a área do Windows pelo `conversa-sistema`, agora também na escrita do "Copiar imagem" (✔ b95350a))
- [ ] **Teste:** IR-07 — `audio-<ts>.webm` gravado no web e um `.ogg`/`.opus` tocam no `MediaPlayer` com posição e duração certas
- [ ] **Teste:** a bateria do Iron passa com as cinco IR, sem falha nova em relação à linha de base

### 4.2 Upload (FC-400, ANX-02)
- [x] `AnexosRepositorio` em `conversa-dados` (doc 07 §3.5; doc 01 §8.2; K `core/data` `anexos/AnexosRepositorio.kt` + teste): SHA-256 em *streaming* (`sha2`) → `PUT /anexo {identificador, tipo, nome, extensao (≤ 10), tamanho, duracao?, intensidade?}` ✔ 04344ab (`crates/conversa-dados/src/anexos.rs`; o SHA-256 aos pedaços de 64 KiB fora do runtime; mais de 1 GiB nem é lido)
- [x] Se não existe, `PUT` em *streaming* na URL assinada (**sem `Authorization`**, em até 300 s, pedindo outra se vencer) → `POST /anexo/confirmar?identificador=` (na *query*); `existe` com `upload_status` ≠ concluído → refazer (W3) ✔ 04344ab (um canal de 4 pedaços até o cliente HTTP, sem o prazo de leitura e vigiado pelo tempo sem andar; o SHA-256 conferido antes do último pedaço; o 403 pede outra URL uma vez; o pendente e o que falhou passam pelo confirmar e recomeçam pela URL desta sessão, 270 s; sem ela, o servidor de hoje não dá outra: **S51**, nova no doc 08)
- [x] Tudo dentro da fila de envio (3.9), com progresso na bolha (W `composables/useUploadProgress.ts`); fechar o app com upload ativo → confirmar (ou seguir na bandeja) ✔ 04344ab (`EnvioMensagens::enviar_com_anexos` e o `progresso()`; a barra e o número embaixo da minha bolha, fora dela; o "Sair" e o X sem a bandeja perguntam "Há arquivos sendo enviados", com "Sair agora" e "Manter aberto", que esconde na bandeja)
- [x] Voltar à 2.23 (FC-217, imagem do grupo) e fazer a parte que esperava o upload ✔ 04344ab (o "Imagem" no painel e no "Criar grupo"; ver a 2.23)
- [x] O `existe: true` do `PUT /anexo` que termina pronto entrega a `upload_url` (a de leitura) ao `DownloadsRepositorio::guardar_url` (4.5): a bolha recém-enviada não pede outra (K `AnexosRepositorio.kt`, o `guardarUrl` depois do confirmar; pendência da junção, registro `2026-11-14-10`) ✔ 2a57a98 (o pronto, pelo status 1 ou pelo confirmar; com a geração das URLs de antes do `PUT /anexo`, e a que chega depois do fim da sessão não fica; o pendente que recomeça a subida não a guarda; 2 testes novos e 2 partes novas em `tests/anexos.rs`; registro `2026-11-15-10`)
- [x] Um limite só de 1 GiB: o `TAMANHO_MAXIMO_DO_ANEXO` do `conversa-modelo` (sai o `LIMITE_DO_ANEXO` do `conversa-dados`; pendência da junção, registro `2026-11-14-10`) ✔ 2a57a98 (o envio, a faixa do campo e o download; o valor preso ao do servidor por um teste, e 1 GiB exato ainda é anexo; 9 de 9 provocações pegas no bloco)
- [x] **Teste:** um arquivo de 200 MB sobe sem estourar a memória; o mesmo arquivo de novo não sobe; a URL vencida no meio é renovada (teste com *fake*) ✔ 04344ab (`conversa-dados/tests/upload_grande.rs`: 200 MB num temporário somam menos de 16 MB ao pico, e de novo não sobem; `anexos.rs` (10), `envio_com_anexos.rs` (3), `app/rust/tests/envio_de_anexos.rs` (3); a URL vencida renovada com o `AnexosFalsos` como o S51 pede; 15 de 15 provocações pegas)

### 4.3 Anexar arquivos (FC-401, ANX-01)
- [x] Seletor de arquivos múltiplo (`OpenDialog`); fila na ordem escolhida, com miniaturas e remover (K `feature/chat` `Anexos.kt`; W `composables/useAttachments.ts`) ✔ 83a3f2b (o "Anexar" do campo, só com algum tipo permitido; a faixa acima do campo, como a do Kotlin, até o FC-416/FC-415: a miniatura da imagem ou o ícone do tipo, o nome, o tamanho e o "Remover"; o tipo sem a permissão, o de mais de 1 GB e o repetido ficam de fora com o motivo; os caminhos que o `OpenDialog` junta com `;` separados no caminho absoluto: **IR-50**, nova no doc 09)
- [x] Ordem dos conteúdos [encaminhados] → texto → figurinha → arquivos (até a decisão do FC-416); erro em qualquer upload cancela a mensagem inteira ✔ 83a3f2b (o texto primeiro e os arquivos na ordem da faixa, numa mensagem só, também na resposta à postagem; os encaminhados (7.9) e a figurinha (7.13) entram nos lugares deles quando chegarem; o erro num upload derruba a mensagem inteira pela fila da 4.2, teste `o_arquivo_que_sumiu_derruba_a_mensagem_inteira`)
- [ ] **Teste:** três arquivos enviados chegam no web na ordem 👤 com o servidor de desenvolvimento e o web; com o *fake* ✔ 83a3f2b: três arquivos chegam ao `PUT /mensagem` na ordem, com o texto primeiro (`app/rust/tests/envio_de_anexos.rs`, 3 testes, e `conversa-dados/tests/envio_com_anexos.rs`, a resposta à postagem; 15 de 15 provocações pegas)

### 4.4 Tipos de conteúdo (FC-402, ANX-03)
- [x] Em `conversa-modelo`/`conversa-dados` (K `core/data` `anexos/ArquivosLocais.kt` + teste): imagem → 2, áudio → 4, **gravação → 5**, resto → 3 (vídeo = 3 com extensão), pelo conteúdo (assinatura) e pelo MIME ✔ 2400c74 (`conversa_modelo::tipo_de_anexo::classificar_arquivo`: a assinatura dos primeiros 64 KiB e, sem ela, a extensão, só para o áudio; a extensão do envio é a do formato quando o nome tem outra; `conversa_dados::AnexoLocal::descrever` e o `nome_seguro`; feita antes da 4.2, que usa o tipo)
- [x] **Teste:** testes por tipo, inclusive arquivo com extensão errada ✔ 2400c74 (11 no `tipo_de_anexo` e 5 no `anexos` do `conversa-dados`, com arquivos numa pasta temporária; 15 de 15 provocações pegas)

### 4.5 URLs assinadas e cache (FC-403, ANX-14)
- [x] `DownloadsRepositorio` (K `core/data` `anexos/DownloadsRepositorio.kt` + teste): `GET /anexo?identificador=` → `{url}`, com cache até 1 min antes dos 600 s e pedido de outra uma vez se vencer ✔ e280e0e (`conversa-dados/src/downloads.rs`, no núcleo; o `url_do_anexo` na seção "Anexos: baixar" do `api.rs`; a URL na memória por identificador, com o `guardar_url` e o `esquecer_url`; o 403 do MinIO esquece a URL e pede outra uma vez; registro `2026-11-14-08`)
- [x] Baixar para temporário → conferir o SHA-256 contra o identificador → renomear para `cache\<identificador>` ✔ e280e0e (o `CacheDeAnexos`; aos pedaços pela URL assinada sem o `Authorization`, o SHA-256 enquanto grava, o `sync_all` e o renomear; até 1 GiB; o `.parcial` some no erro e ao abrir)
- [x] **Aceitar só `^[0-9a-f]{64}$`** antes de usar o identificador em caminho, cache ou URL (S45, S4); nunca montar caminho com o `nome` do servidor sem sanitizar ✔ e280e0e (o `IdentificadorDeAnexo` de `conversa_modelo::caminho_de_anexo`, que o lote B usa no envio; o `nome_de_arquivo_seguro` para o "Baixar" da 4.10)
- [x] **Teste:** identificador `..\..\x` é recusado; arquivo corrompido no download não entra no cache (testes) ✔ e280e0e (`tests/downloads.rs`, 10 com o servidor falso da API e do MinIO, e 7 de unidade; 13 de 13 provocações pegas)
- [x] A URL vencida do Garage (o 400 `InvalidRequest`; o MinIO dava 403) renova o download uma vez, como o 403, sem laço; o mesmo no `PUT` do envio da 4.2 (K `urlAssinadaRecusada`; o achado do lote A da rodada 3, registro `2026-11-15-14`) ✔ fbc6549 (a `url_assinada_recusada` do `conversa-rede`; `tests/downloads.rs` com o 400, o 403, o 400 que volta depois de renovar, os dois juntos e o 404 que não renova; o 400 no envio em `tests/anexos.rs`; a nota do Garage no doc 01 §8.3; 10 de 10 provocações pegas; registro `2026-11-15-31`)
- [x] **Teste:** o corte de 1 GiB no download: o armazenamento que diz mais de 1 GiB no `Content-Length` dá `Corrompido` sem gravar nada (pendência do fecho da Etapa 4, registro `2026-11-15-35`) ✔ 84b222c (`tests/downloads.rs` `o_armazenamento_que_diz_mais_de_1_gib_para_nos_cabecalhos_sem_gravar_nada`, com um armazenamento de TCP cru na thread do teste, que mente o tamanho e segura a conexão; o pedido sem o `Authorization`; 2 de 2 provocações; o corpo sem o `Content-Length` que passa de 1 GiB, o *chunked*, fica sem teste: o teste escreveria 1 GiB no disco; registro `2026-11-15-39`)

### 4.6 Dados locais (FC-956, DSK-31)
- [x] Cache de anexos em `%LOCALAPPDATA%` (não no perfil móvel), com cota e limpeza LRU; nada na pasta do exe; preferências em `%APPDATA%` (doc 07 D12, §3.5) ✔ 8b41289 (`%LOCALAPPDATA%\Conversa\cache\anexos`, aberto no `do_sistema`; a cota de 2 GiB tira os usados há mais tempo pela data de modificação, sem índice, e o anexo que acabou de entrar fica; nada mudou de lugar: o banco, o cofre e o registro já no perfil local, as preferências no móvel; `tests/dados_locais.rs`; registro `2026-11-14-09`)
- [x] "Limpar cache" no núcleo; o botão nas Configurações entra com o FC-804 (Etapa 8) ✔ 8b41289 (o `Nucleo::limpar_cache`: os anexos, os temporários e as URLs; a geração barra o download e a URL do meio; o que não apagou deixa a marca, e a próxima abertura termina; o `ocupado` para o botão); o botão na aba Servidor › "Dados deste computador" ✔ b762de6 (8.2)
- [x] O fim da sessão apaga o cache de anexos da conta: o `Encerramento` do núcleo (`conversa-dados/src/fim.rs`, 2.4) chama o "Limpar cache" depois do banco (o 401, o vencimento e o "Sair da conta"; W2, AUT-05) ✔ 8b41289 (também na troca de servidor; um teste para cada um dos três)
- [x] As gravações de voz (4.9) e as fotos da câmera (4.24) dentro do cache dos anexos (`gravacoes` e `camera`, como o `colados` da 4.15): saem no "Limpar cache", no fim da sessão e, esquecidas, depois de uma semana (pendência da junção da rodada 3) ✔ d8d371c (a gravação sai pela pasta inteira, com a idade do arquivo mais novo dela; fora da cota; o microfone e a câmera pelo `caminho_padrao_das_gravacoes` e o `caminho_padrao_da_camera`; 2 testes novos no `cache_de_anexos.rs` e a pasta padrão conferida nos do app; 10 de 10 provocações; as pastas antigas `cache\gravacoes` e `cache\camera` ficam; registro `2026-11-15-34`)
- [x] **Teste:** passar da cota apaga os mais antigos (teste) ✔ 8b41289 (`passar_da_cota_apaga_os_usados_ha_mais_tempo` com o servidor falso, e 5 de unidade no `cache_de_anexos.rs`; 15 de 15 provocações pegas)
- [ ] **Teste:** o app instalado não escreve em `Program Files` ⛔ o instalador é o FC-909 (Etapa 9): fazer lá

### 4.7 Imagens (FC-404, ANX-04)
- [x] Bolha com a hora sobre a imagem; miniatura gerada no app ✔ 6b3b3ac (a imagem sozinha na bolha dela, a hora numa pílula embaixo à direita; com texto, a imagem embaixo do texto na bolha padrão; a miniatura do cache da 4.5 pelo `preparar_a_imagem`, girada pelo EXIF; o identificador inválido fica com a imagem quebrada, sem pedido; `tests/imagens_no_chat.rs`; registro `2026-11-15-01`)
- [x] Visualizador (IR-12; contorno: abrir no programa do sistema) com a galeria da conversa (sem ocultas), zoom (roda, duplo clique, +/−), ←/→, legenda, Esc fecha (W `composables/useImageViewer.ts`, `components/ImageViewerModal.vue`; doc 03 §7.1) ✔ 6b3b3ac (sem a IR-12, um form do app no lugar do programa do sistema: `frmVisualizador`, com o zoom do web no ponto do ponteiro, o arrasto, o clique no fundo e o foco de volta ao campo; a pinça e o girar esperam a IR-12)
- [x] "Copiar imagem (Ctrl+C)" pela IR-04 ✔ b95350a (pelo contorno da IR-04, agora também na escrita: o "PNG", o `CF_DIBV5`, o `CF_DIB` sobre o branco e o "HTML Format" com o original, como o web; o Ctrl+C, o botão dos controles e o item do menu do clique direito copiam a imagem inteira, do cache, girada pelo EXIF; a que não abriu deixa o botão e o item desabilitados; IR-66 nova, o foco de volta ao palco depois do menu; `copiar_imagem_pelo_ctrl_c_pelo_botao_e_pelo_menu_poe_a_imagem_inteira_na_area`, só com a área falsa; 15 de 15 provocações; registro `2026-11-15-32`)
- [ ] **Teste:** 👤 copiar uma imagem no visualizador e colar no Paint, no Word e no web (a escrita na área do Windows de verdade; os testes só usam a área falsa)
- [x] GIF/WebP animado pela IR-11 (contorno: primeiro quadro) ✔ 6b3b3ac (o contorno: o primeiro quadro do GIF pelo `image`; o WebP vai como está ao canvas, também parado; a animação espera a IR-11)
- [x] A minha otimista com `local:` mostra o arquivo do computador: a miniatura sai do arquivo e nunca vira download (pendência da junção da rodada 1) ✔ 6b3b3ac (só no id local, negativo; o `local:` que vem do servidor fica sem origem)
- [x] A foto do grupo (`FotoPosta`, `telas/dados_do_grupo`) pelos downloads e pelo cache da 4.5, com a miniatura da 4.7, e não só a que eu pus com o painel aberto (pendência da junção da rodada 1) ✔ 9e47315 (o identificador no fim do `avatar_url`, só `^[0-9a-f]{64}$`; o `miniaturas::carregar` pelos downloads e pelo cache; a que eu pus segue na hora; a que chega depois do emoji não volta; o identificador inválido não pede nada; 3 testes em `tests/dados_do_grupo.rs`; 12 de 12 provocações pegas, as 9 últimas numa segunda volta, com o disco de volta, `740cb89`; registro `2026-11-15-14`)
- [x] **Teste:** teste sem janela das teclas do visualizador ✔ 6b3b3ac (`o_visualizador_abre_na_imagem_com_a_galeria_sem_as_ocultas_e_as_teclas_e_o_mouse`: +, = e −, ← e → que param nas pontas, o Esc, o Ctrl+C e as letras que não vazam, a roda e o arrasto; 14 de 15 provocações pegas, a outra pelos testes de unidade) — 🆕 o Ctrl+C passou a copiar a imagem (✔ b95350a): o teste novo do copiar confere o Ctrl+C, o Ctrl+Shift+C que não copia, o botão e o menu
- [ ] **Teste:** 👤 um GIF do web anima (com a IR-11; alguém olha) ⛔ espera a IR-11; hoje o primeiro quadro, conferido no teste de unidade com um GIF de dois quadros

### 4.8 Áudio (FC-405, ANX-10)
- [x] `PlayerAudio` em `conversa-midia` (K `core/media` `PlayerAudio.kt`): *player* único (um áudio por vez), `mm:ss`, posição; toca o WebM/Opus do web (IR-07) ✔ 759d4ec (`conversa_midia::PlayerAudio`, com a `FonteOpus` do P4 para o WebM/Ogg do web: o contorno da IR-07; o tempo "atual / total" no `conversa_modelo::audio`)
- [x] Bolha (K `feature/chat` `Audio.kt`; W `composables/useAudioPlayer.ts`, `useAudioManager.ts`): áudio não ouvido em verde; `POST /mensagem/reproduzir {conversa, mensagem}` no primeiro *play* ✔ 759d4ec (o modelo do áudio nas duas bolhas do `chat.json`; o `POST` só no áudio de outra pessoa e depois do download, como o Kotlin, uma vez por mensagem)
- [x] Para ao sair da conversa e ao entrar em chamada (a chamada liga na Etapa 6); onda e duração do servidor (FC-421, 4.19) ✔ 759d4ec (para ao sair da conversa; o `telas::chat::audio::parar` fica pronto para a Etapa 6; a duração do servidor já vale; a onda é a 4.19)
- [x] A bolha com texto, áudio, imagem e arquivo mostra cada um só no seu lugar: o áudio no player, em cima; o texto sem o marcador do áudio; a imagem e o arquivo nas peças da 4.7 e da 4.10; a hora embaixo (a junção da rodada 2) ✔ d6d6ea9 (`audio_no_chat.rs`, `a_bolha_com_texto_audio_imagem_e_arquivo_mostra_cada_um_no_seu_lugar`, na do outro e na minha; as fotos `chat-bolha-com-tudo.png` e `chat-bolha-com-tudo-outro.png`; 4 de 4 provocações; registro `2026-11-15-11`) — 🆕 o áudio fica em cima só quando vem antes do texto (✔ 8ef3573, a linha abaixo)
- [x] Conferência visual da rodada 2: a bolha de áudio com texto mostra a hora duas vezes, no player e embaixo da bolha; conferido no web, que faz igual (W `BolhaPadrao.vue`: o `#audio-status` em cada player e o `MensagemStatus` embaixo, fora da só de áudio); fica como está ✔ 8ef3573 (o teste novo do `audio_no_chat` confere as duas horas; registro `2026-11-15-33`)
- [x] Conferência visual da rodada 2: os áudios apareciam em cima do texto mesmo quando o texto vinha antes; agora na ordem dos conteúdos, como o web (o `BolhaPadrao.vue` passa pelos `conteudos` na ordem) ✔ 8ef3573 (o `texto_antes_dos_audios` do `conversa-modelo`; um segundo `Markdown` na bolha, antes dos áudios, pela IR-67 nova; as imagens e os arquivos seguem embaixo; `o_texto_que_vem_antes_do_audio_fica_em_cima_dele_e_o_de_depois_embaixo_como_no_web`, as fotos `chat-bolha-com-tudo.png` e `chat-texto-e-audio.png` antes e depois; 6 de 6 provocações; registro `2026-11-15-33`)
- [ ] **Teste:** 👤 um áudio gravado no web toca com a duração certa (alguém ouve); o web passa a mostrar "Ouvida" (o comportamento tem o `app/rust/tests/audio_no_chat.rs`, com o servidor e o *player* falsos; falta alguém ouvir um áudio de verdade)

### 4.9 Gravação de voz (FC-406, ANX-11)
- [x] `GravadorAudio` em `conversa-midia` (K `core/media` `GravadorAudio.kt`): formato comprimido (IR-08: AAC/M4A como o Kotlin, ou Opus/WebM; contorno: WAV); **microfone só enquanto grava** ✔ a40b0f0 (`conversa_midia::GravadorAudio` em trechos, o microfone atrás do `Microfone`, com o `MicrofoneFalso` dos testes; WAV mono, o contorno da IR-08; a pausa e a memória do `AudioInput` são a IR-56; o app começa sem microfone e só o `main` põe o do sistema)
- [x] Interação (K `feature/chat` `Gravacao.kt` + `GravacaoTest.kt`): segurar ≥ 300 ms e soltar envia; clique curto trava; barra com "Descartar", "Pausar gravação", "Ouvir gravação", "Enviar áudio" ✔ a40b0f0 (o `btnGravar` no campo vazio com a permissão `audio`; sair do botão segurando e o teclado travam; a barra é o `frmGravacao`, com a prévia no player do app, o tempo e a onda do nível)
- [x] Conteúdo **tipo 5**, nome `audio-<timestamp>.<ext>`; `POST /conversa/gravando {id}` a cada 2,5 s ✔ a40b0f0 (`audio-<ms>.wav`, com a postagem respondida; o aviso na hora e a cada 2,5 s, também pausada, até o envio, o descarte ou o chat fechar; S55: o servidor não tem o "parou")
- [x] **Teste:** teste da regra dos 300 ms ✔ a40b0f0 (o `ao_soltar` de unidade e `app/rust/tests/gravacao_no_chat.rs`, 7 sem janela e as fotos `chat-gravar.png`, `chat-gravacao.png` e `chat-gravacao-pausada.png`; 12 de 14 provocações pegas, e as duas que passaram mudaram o código; registro `2026-11-15-12`)
- [ ] **Teste:** 👤 uma gravação do desktop toca no web e no Android (alguém fala no microfone e ouve nos outros dois) (o caminho tem o `app/rust/tests/gravacao_no_chat.rs`, com o microfone falso e o servidor falso, a40b0f0; falta a gravação de verdade, em WAV, tocada nos outros dois)

### 4.10 Baixar e salvar (FC-407, ANX-09, DSK-31)
- [x] Salvar em `Downloads\Conversa` (ou "Salvar como"), **copiando** do cache (nunca movendo) (doc 07 §3.5; K `DownloadsRepositorio.kt`) ✔ 6df9055 (a linha do arquivo na bolha com o "Baixar" e o "Salvar como…"; `conversa_sistema::arquivos::salvar_copia`, sem repetir nem escrever por cima, o igual reaproveitado; o "Salvar como" por um temporário)
- [x] **Mark-of-the-Web** (`Zone.Identifier`) pelo `conversa-sistema`; aviso para extensões perigosas; nome sanitizado ✔ 6df9055 (`ZoneId=3`, sem a URL assinada; a confirmação "Baixar este arquivo?" pela lista do Gerenciador de Anexos do Windows, `extensao_perigosa`; o `nome_de_arquivo_seguro` da 4.5)
- [x] "Abrir" e "Abrir pasta"; erro "Não foi possível baixar" ✔ 6df9055 (o "Abrir" da linha no PDF, no HTML e nos do Office, pelo programa do sistema; o aviso "Arquivo salvo" com o "Abrir" e o "Abrir pasta"; o PDF passa ao visualizador do app na 4.18, em `telas::arquivos::ligacao::abrir`)
- [x] O "Abrir" do PDF na linha abre o visualizador do app (4.18) com o arquivo do cache e o "Baixar" da linha na barra dele, sem passar pela pasta nem pelo programa do sistema (a ligação pedida pela junção da rodada 2) ✔ d6d6ea9 (`telas::arquivos::ligacao::abrir_o_pdf`; o que não baixa é o "Não foi possível baixar"; `baixar_arquivos.rs`, `o_abrir_do_pdf_mostra_o_visualizador_do_app_com_o_baixar_da_linha`; 3 de 3 provocações; registro `2026-11-15-11`)
- [x] **Teste:** o arquivo salvo tem o `Zone.Identifier` (`Get-Item -Stream`); o cache continua com o original ✔ 6df9055 (`app/rust/tests/baixar_arquivos.rs`: a marca lida do *stream* e o cache com os bytes do original, sem a marca; à mão, o `Get-Item -Stream *` no arquivo da foto mostrou o `Zone.Identifier` com `ZoneId=3`)

### 4.11 Vídeo (FC-408, ANX-05)
- [x] `ReprodutorVideo` em `conversa-midia` (K `core/media` `ReprodutorVideo.kt`): primeiro quadro na bolha; reprodução no visualizador (`VideoPlayer`: MP4/H.264 pelo Media Foundation) ✔ d4a12bb (o `primeiro_quadro` pelo decodificador registrado, reduzido pelos pixels sem a placa de vídeo (IR-58); a bolha com o quadro e o "play", pela cópia com o nome e a marca da internet em `cache\abertos` (o vídeo baixa inteiro: S56); o `frmVisualizadorVideo` por cima da janela, começando a tocar, com "Pausar"/"Reproduzir", o tempo, a posição, o som, o Espaço, o Esc, o "Abrir" e o "Baixar vídeo"; `app/rust/tests/video_no_chat.rs`; registro `2026-11-15-15`)
- [x] WebM/VP9 da câmera do web pela IR-07, com aviso claro quando o codec não existir ✔ d4a12bb (a conferência antes do player: "Para tocar este vídeo, instale as Extensões de Vídeo VP9 da Microsoft Store.", com o "Abrir" da cópia; o som do WebM pelo `FonteOpus` da 4.8 (`SomDoWebm`, o contorno da IR-58))
- [ ] O que ficou de fora do `PlayerVideo.vue` do web: o volume até 200%, a velocidade, a tela cheia, o vídeo tocando na própria bolha e o vídeo na galeria do visualizador de imagens (4.11, registro `2026-11-15-15`)
- [ ] **Teste:** 👤 um vídeo MP4 e um WebM do web tocam, ou o WebM mostra o aviso (alguém olha e ouve) — sem janela ✔ d4a12bb (3 testes com o decodificador falso e as fotos `video-no-chat.png`, `visualizador-video.png` e `visualizador-video-sem-codec.png`; o primeiro quadro de um MP4 de verdade pelo Media Foundation em `crates/conversa-midia/tests/video_do_sistema.rs`); falta alguém olhar e ouvir um MP4 e um WebM do web

### 4.12 Recursos do servidor (FC-419, GER-08)
- [x] `RecursosRepositorio` (K `core/data` `sistema/RecursosRepositorio.kt`; W `composables/useRecursos.ts`): `GET /recursos` → `{transcricao, ia, conhecimento}` uma vez por sessão e ao reconectar (S10); esconde o que o servidor não tem ✔ e09bdac (`conversa_dados::RecursosRepositorio`, pelo `Nucleo::recursos()`: lê no começo de cada sessão e a cada reconexão do socket; sem resposta, fica o que já se sabia e tenta de novo a cada 30 s; o fim da sessão esquece. O esconder fica com cada tela, pelo `ia_ligada()` e pelo `recursos()`: as sugestões de pasta agora, o "Transcrever" na 4.13 e o resumo na Etapa 7)
- [x] Voltar à 3.23 (FC-225, sugestões de pasta pela IA) e fazer a parte que esperava este item ✔ 6ace5ae (a seção das sugestões só aparece com a IA ligada)
- [x] **Teste:** sem transcritor no servidor de desenvolvimento, "Transcrever" some e o já transcrito continua aparecendo (depois da 4.13) ✔ a36b7e6 (com o servidor falso respondendo como o de desenvolvimento sem o transcritor: `sem_transcritor_o_botao_some_e_o_ja_transcrito_continua`, em `app/rust/tests/audio_no_chat.rs`, e o 400 no `o_erro_do_transcritor_e_a_recusa_do_servidor_aparecem_embaixo`; o repositório, em `crates/conversa-dados/tests/transcricoes.rs`. 👤 No próprio servidor de desenvolvimento, conferir na comparação visual)

### 4.13 Transcrição (FC-409, ANX-12)
- [x] "Transcrever" → `PUT /anexo/transcricao {identificador}`; `GET /anexo/transcricao?identificador=` a cada 3 s → `{status 0..3, texto, erro}` (K `core/data` `anexos/TranscricoesRepositorio.kt` + teste) ✔ a36b7e6 (`conversa_dados::TranscricoesRepositorio`, pelo `Nucleo::transcricoes()`, com 5 testes; embaixo de cada áudio, o texto, "Transcrevendo..." com a roda, o "Transcrever"/"Tentar de novo" e o erro, com 3 testes sem janela e a foto `chat-audio-transcricao.png`)
- [ ] **Teste:** com transcritor, o texto aparece sob o áudio (a conferir: depende do serviço no servidor de desenvolvimento) 👤 depende do transcritor no servidor de desenvolvimento; o caminho inteiro (pedir, "Transcrevendo...", a consulta e o texto embaixo) passa com o servidor falso em `transcrever_desliga_o_botao_mostra_a_roda_e_o_texto_chega_embaixo_do_audio` (a36b7e6)

### 4.14 Arrastar e soltar arquivos (FC-410, GER-04, DSK-17)
- [x] Soltar do Explorer sobre a conversa mostra a camada "Solte para enviar o arquivo" (sem a frase antiga da prévia) e põe os arquivos no campo, sem enviar sozinho (`ui.drop_files`/`FileDropZone`; W `composables/useDragAndDrop.ts`; doc 03 §7.2) ✔ 31fd744 (o chat dentro da `zonConversa`, uma `FileDropZone`; a camada é o `frmSoltarArquivos`, form próprio, e só aparece quando a última posição do mouse cai sobre a conversa (IR-55); os soltos vão para a faixa do campo na ordem, pelo caminho do "Anexar": `telas/chat/soltar.rs`; IR-54 e IR-55 no doc 09)
- [ ] Solto sobre o campo entra no ponto do mouse; sem conversa ativa, nada — "sem conversa ativa, nada" ✔ 31fd744 (a zona some com o chat; em outra seção, nada) ⛔ o ponto do mouse: o Aylis não sabe onde o mouse está no arrasto do sistema (IR-55), e o campo é o simplificado, com a faixa (FC-416); voltar aqui com o campo completo (FC-415)
- [ ] **Teste:** 👤 soltar três arquivos do Explorer os põe na fila na ordem (alguém arrasta); sem janela ✔ 31fd744: os eventos que a plataforma manda põem os três na faixa na ordem, sem enviar (`app/rust/tests/arrastar_e_soltar.rs`, 2 testes e a foto `soltar-arquivos.png`; 13 de 13 provocações pegas)

### 4.15 Colar (FC-412, ENV-11, ENV-09)
- [x] Pela IR-04, na ordem do web: arquivos da área de transferência (`CF_HDROP`) e imagem (captura → `print-<ms>.png`) entram no campo (como peças com o campo completo; na faixa de anexos com o simplificado: FC-416) ✔ 249e34f (registro `2026-11-15-20`): o contorno da IR-04 no `conversa-sistema` (o `CF_HDROP`, o texto e o `CF_DIBV5`/`CF_DIB`, atrás do `AreaDeTransferencia`); os arquivos e a captura vão à faixa, sem enviar; a captura vira `print-<ms>.png` em `cache\colados` (fora da cota; sai no limpar e depois de 7 dias); a imagem só sem texto (o Office põe uma figura junto)
- [x] Texto com cara de código → cercado com a linguagem (K `core/model` `PareceCodigo.kt`; W `utils/codeBlocks.ts`); senão texto sem formatação, `@[Nome](id)` vira menção; Ctrl+V, Shift+Insert e o menu ✔ 249e34f: o `colagem_de_texto` do `conversa-modelo`, numa linha própria com o campo já escrito; o texto entra pelo caminho do digitado (o desfazer, a altura e o `on_change`; IR-60, nova); o `@[Nome](id)` fica como texto no campo simplificado e sai como menção (o chip é da 7.11; 🆕 2095c1b: entra como `@Nome` destacado, uma menção escolhida); o menu do campo (`pmnCampo`: recortar, copiar, colar, selecionar tudo); a tabela copiada (o ` ```tsv `) é da 7.x
- [ ] Texto com mais de 10 linhas → "Inserir código" já preenchida ("Cancelar" cola o texto como estava) ⛔ a janela é o FC-515 (Etapa 7): voltar aqui na Etapa 7
- [x] **Teste:** testes de `pareceCodigo` portados ✔ 249e34f: `parece_codigo::testes` (19: o `codeBlocks.test.ts` do web, o `RegexNoAndroidTest` do Kotlin, a linguagem e o `colagem_de_texto`), o DIB (8), a captura no cache (2) e `app/rust/tests/colar.rs` (4 sem janela, com a `AreaFalsa`, e a foto `menu-do-campo.png`); 15 de 15 provocações pegas
- [x] O colar com a gravação de voz (4.9) no mesmo campo: o texto ou os arquivos colados trocam o "Gravar áudio" pelo "Enviar", e o campo vazio o traz de volta; com a barra da gravação à mostra, o Ctrl+V e o Shift+Insert não entram no campo escondido nem na faixa, e o "Descartar" devolve o campo com o foco (a junção da rodada 3) ✔ 12f7ddd (`colar.rs`, `o_colar_troca_o_gravar_pelo_enviar_e_nao_entra_com_a_barra_da_gravacao`, com o `MicrofoneFalso` e a `AreaFalsa`; 4 de 4 provocações; registro `2026-11-15-23`)
- [ ] **Teste:** 👤 colar uma captura de tela (Win+Shift+S) põe a imagem no campo (alguém faz a captura) — sem janela ✔ 249e34f (a captura falsa vira o PNG na faixa); falta a captura de verdade, com alguém olhando

### 4.16 Decisão: campo completo × simplificado (FC-416, ADR)
- [ ] Levar a decisão ao responsável, de preferência a mesma do Android (que está ⛔ aguardando): simplificado = faixa de anexos + texto, enviado como [anexos…, texto]; completo = igual ao web, com a IR-30. Recomendação herdada: começar simplificado (mensagens intercaladas recebidas do web aparecem certas de qualquer forma) ⛔ aguardando o responsável
- [ ] Escrever o ADR em `docs/adr/` com a decisão
- [ ] **Teste:** ADR registrado

### 4.17 Campo de mensagem rico (FC-415, ENV-21)
- [ ] Com o simplificado: o contorno do doc 09 IR-30 (`Memo` + faixa de anexos acima do campo; código e localização enviados sozinhos)
- [ ] Com o completo: texto e peças (imagem, vídeo, áudio, arquivo, figurinha, código) intercalados, enviados na ordem do campo; Backspace no início de um bloco tira a peça anterior ⛔ depende da decisão do FC-416 e da IR-30 (Etapa 7): o `RichEditor` do Iron não tem peças, código em linha nem menção (doc 04 §3.4)
- [ ] **Teste:** enviar [texto, imagem, texto, figurinha] e conferir a mesma ordem no web ⛔ só com o campo completo

### 4.18 PDF (FC-411, ANX-06)
- [x] `DocViewer` do Iron com o PDF do cache, com "Abrir" (programa do sistema), "Baixar" e Esc; erros com os textos do web (doc 04 §3.3; K `feature/chat` `VisualizadorPdf.kt`; W `components/VisualizadorPdf.vue`) ✔ 65a9838 (o `frmVisualizadorPdf` por cima da janela inteira, com a entrada `telas::visualizador_pdf::ligacao::abrir` para a bolha do arquivo; a cópia do anexo com o nome em `cache\abertos\<identificador>`, sempre `.pdf`, que sai com o anexo e no fim da sessão; "X / Y" e o zoom do web, de 50% a 300%, com 100% = a página na largura até 900 px; o "Baixar" de quem abre, à espera da 4.10; "Abrir no programa do sistema"; "Carregando PDF..." e "Não foi possível abrir o PDF. Tente baixar o arquivo."; a *feature* `docview`, 42 pacotes, `cargo deny` ok; registro `2026-11-15-09`)
- [x] O "Abrir no programa do sistema" do visualizador de PDF pelo `AppLink::open_app`, como o vídeo, o Office e a linha do arquivo (pendência da junção da rodada 3) ✔ d8d371c (a mesma cópia com a marca; o abridor falso do `visualizador_pdf` separa o `open_app` do `open_url` e confere o aviso quando o programa recusa; 1 de 1 provocação; registro `2026-11-15-34`)
- [x] **Teste:** um PDF de várias páginas abre e navega ✔ 65a9838 (`app/rust/tests/visualizador_pdf.rs`, 3 sem janela e a foto `visualizador-pdf.png`: três páginas, End/Home/PageDown, o zoom e a roda com o Ctrl, o "Abrir" e o "Baixar", o Esc que devolve o foco ao campo, o PDF estragado e o fim da sessão; 2 de unidade no cache; 19 de 19 provocações pegas)

### 4.19 Duração e onda do áudio (FC-421, ANX-10, ANX-11)
- [x] Mandar `duracao` e `intensidade` no `PUT /anexo` da gravação (K `core/data` `MedidorAudio.kt`) ✔ 0ba03b6 (os arquivos de áudio: o `MedidorDoSistema` do `conversa-midia` pelo `MedidorDeAudio` do núcleo; o envio mede cada áudio uma vez, até 30 MiB, e manda no `PUT /anexo` e na otimista; o tipo 5 passa pelo mesmo caminho)
- [x] A medida do áudio da conta que saiu não grava na mensagem da seguinte: a duração e a onda pelo `no_banco_da_conta` com a geração da 3.24, e o envio para se a conta saiu durante a medida (o defeito da junção da 4.19 com a 3.24) ✔ d6d6ea9 (`envio_com_anexos.rs`, `a_medida_do_audio_da_conta_que_saiu_nao_grava_na_mensagem_da_seguinte`, com o `MedidorLento`; 2 de 2 provocações; registro `2026-11-15-11`)
- [x] A gravação do microfone com a duração e a onda medidas no envio ✔ a40b0f0 (a gravação da 4.9 vai pelo mesmo envio: o `PUT /anexo` leva a duração e as 48 barras, conferidas em `segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso`; registro `2026-11-15-12`)
- [x] Ler nos conteúdos; duração antes de tocar e onda (`Waveform`) sem baixar (K `core/model` `DadosAudio.kt` + teste; W `utils/dadosAudio.ts`) ✔ 0ba03b6 (os conteúdos já liam as duas; com a `intensidade`, a barra do áudio é a onda, pintada até a posição; a foto `chat-audio-onda.png`)
- [ ] **Teste:** teste do cálculo da intensidade; o áudio do desktop aparece no web com a onda — o cálculo ✔ 0ba03b6 (os testes do `DadosAudioTest.kt` no `conversa-modelo`, os do medidor no `conversa-midia` e os do envio); 👤 o áudio enviado pelo desktop ao servidor de desenvolvimento, aberto no web com a onda

### 4.20 Áudios em sequência (FC-425, ANX-19)
- [x] O áudio que termina toca o próximo da mesma mensagem ou o primeiro da mensagem de baixo (K `core/model` `AudiosEmSequencia.kt`) ✔ b447c26 (o `proximo_audio` do `conversa-modelo`; o `Terminou` do player toca o próximo pelo caminho do clique, que baixa e marca o ouvido; o áudio pedido, tocado de novo ou pausado antes do tique tem a vez)
- [x] **Teste:** teste portado de `AudiosEmSequenciaTest.kt` ✔ b447c26 (os dois no `conversa-modelo`, com mais casos; no `audio_no_chat`, a sequência na mesma mensagem e na de baixo, a parada e as guardas)

### 4.21 HTML isolado (FC-413, ANX-07)
- [x] Abrir no navegador padrão a partir de um arquivo temporário (ou num WebView isolado, sem ponte, **sem token e sem cookies**) (doc 03 §7.12; W `components/VisualizadorHtml.vue`) ✔ 044ba64 (o "Abrir" da bolha entrega ao programa do sistema só o caminho da cópia em `cache\abertos`, sempre terminada na extensão do tipo: o `x.hta` com a extensão `html` abre como `x.hta.html`, sem confirmação; nada na `Downloads`; o texto do web quando não abre; o "Ver fonte" é o do navegador)
- [x] A cópia em `cache\abertos` que vai para o programa do sistema (o "Abrir no programa do sistema" do visualizador de PDF e o "Abrir" do HTML e dos do Office) com a marca da internet do "Baixar" (o `Zone.Identifier` com `ZoneId=3`, sem a URL assinada), pelo `copia_para_abrir` (pendência da junção da rodada 2) ✔ 044ba64 (o fluxo lido nos testes do HTML, do Office e do PDF; o cache sem a marca)
- [x] **Teste:** um `.html` anexado abre fora do app; nenhum token vai junto ✔ 044ba64 (o `html_isolado`, com o programa do sistema falso: o caminho sem o token, o endereço nem a URL assinada; o arquivo igual ao anexo; nenhum navegador abre)

### 4.22 Rede tarifada (FC-414, MSG-18)
- [x] Opção manual "baixar mídia só ao clicar" ("Clique para abrir"/"Clique para carregar"); detectar rede tarifada é opcional (doc 03 §7.10; K `core/data` `rede/EconomiaDados.kt`) ✔ 9efb8eb (a preferência `midia_so_ao_clicar` no `PreferenciasStore` e o `Nucleo::definir_midia_so_ao_clicar`, que vale na hora; a imagem e o vídeo do servidor ficam com o ícone e o texto até o clique, que baixa aquele anexo, e o clique seguinte abre; a do computador e a que já está na memória não esperam; detectar a rede tarifada do Windows, opcional, não foi feito)
- [ ] A opção "baixar mídia só ao clicar" nas Configurações ⛔ a tela existe desde a 8.2 (✔ b762de6), mas a chave não estava entre as que a rodada 6 ligou: até lá, só no núcleo e no `preferencias.json`; o web e o Kotlin não têm a chave (detectam a rede lenta)
- [x] **Teste:** com a opção ligada, imagens não baixam até o clique ✔ 9efb8eb (o `midia_so_ao_clicar` do app: a imagem sozinha, a da bolha com texto e o vídeo esperam, nada baixa até o clique, o clique baixa só aquele, a minha otimista e o que está na memória não esperam; o do `conversa-dados`: a preferência vale na hora e volta na próxima abertura)
- [x] A foto do grupo (4.7) não espera o clique, como o web: o `deveBloquear` do `MessageContent.vue` só segura a imagem e o vídeo das bolhas, e o `PainelGrupo.vue` põe o `avatar_url` direto; o áudio (o gravado da 4.9 também) só baixa no *play* (a junção da rodada 3) ✔ 12f7ddd (`dados_do_grupo.rs`, `a_imagem_do_grupo_nao_espera_o_clique_da_midia_so_ao_clicar`; 1 de 1 provocação; registro `2026-11-15-23`)

### 4.23 Zoom no ponto do ponteiro (FC-420, ANX-04)
- [ ] A roda (e a pinça do *touchpad*) amplia em torno do ponteiro, como o web (IR-12) ✔ e65c877 (a roda: feita no visualizador da 4.7, registro `2026-11-15-01`, e conferida: um passo do web por vez, o ponto sob o ponteiro parado, de volta ao meio até 100%) ⛔ a pinça: IR-12 (o Aylis já tem o `on_gesture` de dois dedos, que o visualizador não usa; o touchpad do Windows costuma mandar a pinça como a roda com o Ctrl, que o visualizador trata como a roda, mas isso só se confere num touchpad de verdade, 👤)
- [x] **Teste:** o ponto sob o ponteiro não se move ao ampliar (portar `ZoomImagemTest.kt`) ✔ e65c877 (três testes de unidade em `telas/visualizador`: no meio, sem deslocar; fora do meio, o ponto parado a cada passo, de novo noutro ponto já ampliado; até 100% de volta ao meio e o máximo de 3000%; o limite do arrasto do Kotlin não foi portado: o web não limita)

### 4.24 Câmera: foto ou vídeo com prévia e legenda (FC-426, ANX-20, ENV-21)
- [x] "+" › Câmera (`CameraView` do Iron): foto, ou vídeo com áudio (IR-08); **câmera só por ação explícita** (K `feature/chat` `CameraDoCampo.kt`; W `components/CameraModal.vue`) ✔ 7a5df17 (a foto: o "+" com "Arquivo" e "Câmera", com a permissão `imagem` e uma câmera ligada, senão o diálogo direto; o `frmCamera` com o `CameraView` do Aylis atrás de uma interface, com o falso nos testes: liga só pelo "Câmera" e desliga ao tirar a foto, ao fechar, no Esc e com o chat que fecha; o quadro PNG vira o JPEG 92 do web fora da tela, `foto-<ms>.jpg`; `tests/camera_no_chat.rs`; registro `2026-11-15-13`; o vídeo na linha de baixo)
- [ ] O vídeo com áudio da câmera ("segure para gravar um vídeo" do web, com a permissão `video`) ⛔ IR-57: o `CameraView` não grava vídeo (e a IR-08, o áudio comprimido); até lá, só a foto
- [x] Prévia com "Adicione uma legenda...", "Refazer" e "Enviar", que manda na hora [arquivo, legenda] ✔ 7a5df17 (o "Refazer" apaga a foto e liga de novo; o "Enviar" e o Enter mandam a foto e depois a legenda aparada numa mensagem só, pelo `enviar_com_legenda` do `conversa-dados`, com a postagem respondida; a foto não enviada sai do disco ao fechar; 15 de 15 provocações pegas)
- [ ] **Teste:** ⚠️ 👤 uma foto tirada no desktop chega no web com a legenda depois (avisar antes: a webcam liga; alguém na frente)

### 4.25 Visualizador do Office (FC-427, ANX-16)
- [x] "Abrir" em `.docx`, `.xlsx`, `.pptx`: o `DocViewer` do Iron cobre planilhas e o texto de DOCX/ODT; PPTX e o resto abrem no programa do sistema (E6; doc 04 §3.3; W `components/VisualizadorOffice.vue`) ✔ 64b64d2 (o `frmVisualizadorOffice` por cima da janela, no molde do de PDF: o nome, o "Baixar" da linha, o "Abrir no programa do sistema" e o "Fechar (Esc)"; o `DocViewer` lê a cópia para abrir da 4.21; "Preparando o documento..." e o texto do web quando não lê; o `.pptx` vai ao programa do sistema pela cópia; do DOCX, só o texto, sem imagens, formatação nem páginas: IR-59)
- [x] **Teste:** uma planilha abre no app; um `.pptx` abre no programa do sistema ✔ 64b64d2 (`app/rust/tests/visualizador_office.rs`, com o abridor falso: a planilha com as duas abas e o `.docx` no app, pela cópia com a marca da internet; o `.pptx` no programa do sistema, sem o visualizador; o estragado e o que saiu do cache com o texto do web; as teclas, o foco, o "Baixar", o "Abrir" e o fim da sessão; o "Abrir" do `.docx` do `baixar_arquivos` passou ao visualizador)

### 4.26 Fecho da Etapa 4
- [x] Segurança (FC-958, Q.2): identificador validado (4.5); SHA-256 conferido; Mark-of-the-Web (4.10); `Authorization` fora da URL assinada (4.2); microfone e câmera só por ação explícita (4.9, 4.24); HTML sem token (4.21); registrar no histórico com os testes ✔ 166465f (registro `2026-11-15-35`, "Segurança da F3": a lista com os testes de cada ponto e os lugares em que um identificador do servidor vira caminho, procurados por `grep`; o achado do fecho: o player tocava o `local:` de qualquer áudio, também o do servidor (um caminho de rede mandaria o login do Windows a outra máquina), e agora só o da minha ainda saindo, como a imagem e o arquivo (`audio_no_chat.rs` `o_audio_do_servidor_com_um_caminho_local_nao_abre_arquivo_do_computador` e um de unidade); a marca da internet conferida inteira, sem a URL assinada, também no "Baixar"; 6 de 6 provocações; pendências: o id negativo vindo do servidor e o corte de 1 GiB no download sem teste)
- [x] A mensagem do servidor com o id ≤ 0 (a marca da minha ainda saindo, a única com que o player, a imagem e o arquivo abrem o `local:`) fica de fora no mapeamento (pendência do fecho da Etapa 4, registro `2026-11-15-35`) ✔ 84b222c (o `MensagemDto::tem_id_do_servidor` do `conversa-rede`; no `conversa-dados`, o `mensagem_para_entidade` com `Option` e o `so_as_do_servidor`: não vai ao banco, não avisa, não entra nas respostas da postagem nem na pasta, e o `PUT` aceito com esse id tira a otimista; 4 testes no núcleo e 1 no app com os três caminhos, em `audio_no_chat.rs`; 8 de 8 provocações; registro `2026-11-15-39`)
- [ ] Acessibilidade (FC-951, Q.3): 👤 anexar e abrir um anexo só pelo teclado e com o Narrador (alguém ouve)
- [x] Testes (FC-950, Q.1): cobertura medida e registrada ✔ 0ff64b9 (registro `2026-11-15-36`, na `iron` juntada da rodada 4: 93,0% das linhas e 91,9% das regiões do núcleo; o `conversa-sistema` em 78,4% das linhas, pelas chamadas ao Windows que nenhum teste toca; `ferramentas/cobertura.ps1 -Limpar`)
- [x] Doc 05: marcar o que a etapa entrega, com evidência ✔ 166465f: as 20 linhas da F3 (4 ✅: ANX-03, ANX-09, ANX-14 e ANX-19; 15 🟡 com o que falta, o 👤 com o web, a IR com o contorno ou a parte de outra etapa; o ENV-21 ⬜, o FC-416 e a IR-30), o ANX-15 ✅ e as que a etapa adiantou (MSG-07, MSG-16, ENV-09, ENV-16, CON-15, AUT-05, GER-08, GER-09, DSK-17 e DSK-31, 🟡); o cabeçalho e a §5.8 recontados por *script* (§2: 11 ✅, 62 🟡, 1 ➖, 104 ⬜; §4: 2 ✅, 23 🟡, 16 ⬜)
- [x] **Teste:** entrega da F3 (doc 07 §7): enviar e receber imagens, áudios (gravação tipo 5), vídeos e arquivos; visualizador; PDF; transcrição; arrastar e soltar; colar; o script da 1.3 limpo — com o servidor e o socket falsos ✔ 166465f (registro `2026-11-15-35`, "Entrega da F3": a evidência de cada parte); o script da 1.3 (o `verificar.ps1`) limpo nesta branch, antes da junção: "Tudo certo", 1138 testes passaram, 0 falharam, 37 ignorados, o `cargo deny` ok; 👤 faltam as trocas com o web de verdade no servidor de desenvolvimento: o "Copiar imagem" colado no Paint, no Word e no web (4.7), a gravação tocada no web e no Android (4.9), o MP4 e o WebM do web (4.11), a captura de tela de verdade (4.15), a onda no web (4.19), o HTML no navegador de verdade (4.21) e a pinça num *touchpad* (4.23)

---
## Etapa 5 — Notificações e Windows (F5)

> Bloco H; começam aqui as matrizes FC-957 e FC-959 (seção "Qualidade"). Iron: IR-19, IR-20, IR-21, IR-17. A instância única (IR-16) já veio na 1.17 e a regra D14 na 2.17.
> **Entrega (doc 07 §7):** toasts com resposta, sons, "não perturbe", contador, piscar, iniciar com o Windows, instância única com *deep link*.
> **Ordem corrigida:** o FC-613 (sons) vem antes do FC-603, que depende dele.
> **Segurança:** argumentos do `conversa://` validados (só ids numéricos); conteúdo de mensagem vai ao toast, nunca ao registro.
> ⚠️ Os testes desta etapa mostram toasts e tocam sons de verdade: avisar o responsável antes.

### 5.1 Iron da etapa (IR-19, IR-20, IR-21, IR-17)
- [ ] IR-19 no Iron (worktree `iron-conversa`, `iron-platform-winit` `notify.rs`): toast com resposta digitada (`<input>` do toast, texto no `on_action`), ativação com o app fechado (ativador COM com o AUMID) e cenário `incomingCall` (botões grandes, som em loop); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável
- [ ] IR-20 no Iron (worktree `iron-conversa`, `iron-core` `WindowCommand` + `iron-platform-winit`): `WindowCommand::Flash { count, until_focus }` + método no registro; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-21 no Iron (worktree `iron-conversa`, `iron` + `iron-platform-winit`): `Application::autostart()`/`set_autostart(bool, args)` (Windows: `HKCU\…\Run`; Linux: `~/.config/autostart`; macOS: *login item*); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-17 no Iron (worktree `iron-conversa`, `iron-platform-winit` + `iron-tools`): registrar `HKCU\Software\Classes\conversa` (pelo app e pelo instalador) e entregar no `AppLink.on_link`; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] Para cada IR sem commit autorizado, usar o contorno do doc 09 §2 (IR-19: ações sem texto e janela própria para a chamada; IR-20: `FlashWindowEx` pelo `hwnd`; IR-21: `HKCU\…\Run` pelo app; IR-17: chave em `HKCU\Software\Classes` pelo app) e anotar no histórico — 🆕 o contorno da IR-20 em uso desde a 5.6 (✔ db0dd59: o `FlashWindowEx` pelo `hwnd` no `conversa-sistema` `piscar.rs`; registro `2026-11-15-22`) — 🆕 o contorno da IR-21 em uso desde a 5.7 (✔ 8612946: o valor no `HKCU\…\Run` pelo `conversa-sistema` `iniciar_com_o_windows.rs`; registro `2026-11-15-28`); 🆕 o contorno da IR-17 em uso desde a 5.8 (✔ 5c3716b: a chave em `HKCU\Software\Classes\conversa` pelo `conversa-sistema` `protocolo.rs`; registro `2026-11-15-29`)
- [ ] **Teste:** a bateria do Iron passa com as quatro IR, sem falha nova em relação à linha de base

### 5.2 Sons (FC-613, DSK-06, NOT-01)
- [x] Os arquivos do web como recursos em `app/assets/` (`notification.mp3`, `toque.mp3`, `chamando.mp3`; W `public/*.mp3`, `utils/sound.ts`) ✔ bbdb225 — em `app/assets/sons/`, o mesmo SHA-256 do web (MIT do projeto, sem marca de terceiro); o de mensagem também no executável
- [ ] 👤 O `aguardando.mp3`: o ID3 dele é de um toque de terceiro ("V's Phone Ringtone", marcas do iTunes), sem licença à vista; o responsável confirma a origem (ou escolhe outro som) antes da Etapa 6
- [x] Em `conversa-midia`: um som por lote; mudo global; dispositivo de saída (`AudioOutput`) ✔ bbdb225 — o `Sons` (`sons.rs`) segue os `Aviso` do núcleo, com o `sons_mudos` e a `saida_dos_sons` das preferências; o MP3 pelo `aylis-media`, sem *feature* nova; o mudo por conversa não existe no web nem no servidor (S57); o app agora diz a conversa aberta com a janela focada ao `definir_em_foco`
- [x] A S57 na tabela de prioridades do doc 08 (§5, ordem 6, com a S55 e a S56; pendência da junção da rodada 3) ✔ d8d371c (registro `2026-11-15-34`)
- [x] O toast vai em silêncio (o som é do app) ✔ 3755148 — 🆕 o contorno da IR-19 (5.3): o serviço de notificações do app no lugar do do Aylis manda o `<audio silent="true"/>` na prioridade baixa (`conversa-sistema` `toast.rs`, `telas/toasts/servico.rs`); 👤 ouvir que só toca o som do app
- [x] **Teste:** um lote de três mensagens toca uma vez; com o mudo, nenhuma (teste com *fake*) ✔ bbdb225 — `crates/conversa-midia/tests/sons.rs` (3) e `app/rust/tests/sons_e_foco.rs` (o foco da janela); provocações 12 de 12
- [ ] **Teste:** ⚠️ 👤 a mesma conferência com mensagens reais do web (alguém ouve)

### 5.3 Toast de mensagem (FC-603, NOT-01, NOT-02)
- [x] Toast do Iron (`Notification`), **um por conversa** (substitui pelo id): título = nome completo do remetente (ou "Nova mensagem"), corpo = resumo do web por tipo ("Imagem", "Gravação de áudio", "Áudio", "Figurinha", "Votação", "Arquivo", `@Nome`, `Código (linguagem)`), avatar, `HH:mm` (K `app` `notificacoes/NotificadorMensagens.kt`; W `stores/chat.ts`) ✔ 3755148 — um `frmToast` por conversa (o número é a conversa + 1000; a IR-62 🆕: o clique não diz qual toast), o título "Nome · HH:mm" (a hora local), o corpo pelo `resumo_do_toast` do `conversa-modelo`, a foto do contato (senão a da conversa) pelo cache de anexos, em até 3 s; o `deve_mostrar` é onde o "não perturbe" (5.10) liga — 🆕 ligado na junção da rodada 4 ✔ 0ff64b9: calado (o modo do app ou o "não incomodar", a apresentação e a tela cheia do Windows), nenhum toast sai, os contadores continuam e a mensagem calada não aparece depois (registro `2026-11-15-36`); a `avatar_url` do servidor com `local:` ou `file:` não vira caminho (o ícone do app)
- [x] Quem notifica: não minhas, não da conversa aberta com a janela focada, não arquivadas (2.11) (doc 07 D15; doc 03 §7.8) — a regra já está no núcleo (`AvisosDeMensagem`, fb0185a): o toast segue os `Aviso`, e a tela da conversa (Etapa 3) diz a aberta pelo `definir_em_foco` ✔ 3755148 — o `ToastsDeMensagem` (`conversa-dados` `toasts.rs`) segue os `Aviso` e confere de novo a aberta e focada e a arquivada antes de sair
- [x] O conteúdo vem do `GET /mensagens` depois do `/mensagens/novas` (o WS 2 não diz a conversa); chave por `mensagem_id`, para o WS 2 repetido não repetir (S3, S47) ✔ 3755148 — a não lida de outra pessoa mais nova do banco local (depois da sincronização); a já avisada (ou mais velha) e a já lida não repetem
- [x] Clique abre a conversa recarregando (FC-314, 3.13); ligar o toast ao *polling* da regra D14 (a parte ⛔ da 2.17) ✔ 3755148 — o clique fecha o toast, traz a janela, mostra o Chat e abre pelo `chat::ligacao::abrir` (recarrega a aberta, foca o campo); o *polling* passa pela mesma sincronização e pelos mesmos avisos — 🆕 desde a junção ✔ 0ff64b9, pelo mesmo caminho do link do `conversa://` (5.8, o `abrir_a_conversa_da_conta`): a conversa fora da lista da conta não abre (a janela vem, a seção fica); com a janela na bandeja (o X ou o `--minimizado` da 5.7), o clique e o "Responder" a trazem
- [ ] **Teste:** ⚠️ com o web mandando três mensagens em duas conversas, dois toasts e um som; com a conversa aberta e focada, nenhum — 🆕 com o falso ✔ 3755148 (`crates/conversa-dados/tests/toasts.rs`, 6, e `app/rust/tests/toasts.rs`, 3: um por conversa, o segundo troca o primeiro, a chave por `mensagem_id`, o resumo por tipo, a minha, a aberta e focada e a arquivada sem toast, o clique); 🆕 o som e o toast juntos com o falso ✔ 0ff64b9 (`app/rust/tests/toasts.rs`, a junção: um lote em duas conversas dá um som e um toast em cada, e a aberta e focada nem um nem outro); 👤 com o web e o toast de verdade (alguém olha e ouve)
- [ ] **Teste:** ⚠️ herdado do FMX FC-600: o toast mostra o nome "Conversa" (AUMID); com o "não perturbe" do Windows, vai em silêncio para a Central; com tela cheia, comportamento registrado (o "não perturbe" e a tela cheia do Windows são ligados pelo responsável) 👤 — o AUMID "Conversa.Desktop" e o nome "Conversa" vão no pedido (conferido com o falso, ✔ 3755148) — 🆕 o desktop segue o DSK-07 e a 5.10, não o FMX: com o "não incomodar", a apresentação ou a tela cheia do Windows, nem toast nem som (o toast nem é pedido, e não vai à Central), conferido com o Windows falso ✔ 0ff64b9 (registro `2026-11-15-36`); 👤 a conferência com o Windows de verdade

### 5.4 Ações no toast: "Responder" e "Marcar como lida" (FC-604, NOT-02)
- [x] "Marcar como lida": `POST /mensagem/visualizar` das não lidas (K `app` `notificacoes/AcoesNotificacaoReceiver.kt`) ✔ d8337f5 — o `ToastsDeMensagem::marcar_como_lida` fecha o toast e manda as não lidas de outras pessoas pelas `marcar_vistas` (uma por pedido, S9), sem abrir a janela
- [x] "Responder" com o texto digitado no toast (IR-19; contorno: ações sem texto, "Responder" abre a conversa); a resposta passa pela fila de envio (3.9) ✔ d8337f5 — pelo contorno: o "Responder" abre a conversa com o campo focado; o `ToastsDeMensagem::responder` (a fila de envio e a conversa lida depois) já está pronto, e o texto digitado no toast ⛔ IR-19
- [ ] **Teste:** ⚠️ responder pelo toast chega no web; "Marcar como lida" zera o contador nos dois lados — 🆕 com o falso ✔ d8337f5 (`crates/conversa-dados/tests/toasts.rs`: o `POST /mensagem/visualizar` das não lidas de outros e o `PUT /mensagem` da resposta; `app/rust/tests/toasts.rs`: os dois botões); 👤 com o web e o toast de verdade

### 5.5 Fechar o toast (FC-605, NOT-03)
- [x] Fechar ao zerar o contador da conversa (inclusive pela leitura em outro aparelho, percebida ao recarregar `/conversas`: S43), ao arquivar e ao abrir a conversa (doc 03 §7.8) ✔ f5c95ea — o `ToastsDeMensagem` segue a lista (o `ToastAberto` do `conversa-modelo`: o contador que passa a zero, a arquivada e a que saiu da lista) e a conversa aberta do uso do app (pela lista, pelo toast ou pelo link); o `Aviso::Fechar` fecha a arquivada aqui na hora; o toast a caminho da conversa que fechou não sai
- [x] Fechar todos os toasts da conta e zerar o contador da barra de tarefas no fim da sessão: o `Encerramento` do núcleo (`conversa-dados/src/fim.rs`, 2.4; o 401, o vencimento e o "Sair da conta"; AUT-05) ✔ f5c95ea — o `Encerramento` chama o `ToastsDeMensagem::fechar_todos` logo depois de encerrar a sessão: o app tira todos da central e solta os forms, e o toast a caminho não sai; o contador da barra e o selo da bandeja zeram desde a 5.6 (db0dd59), conferido no teste do app
- [ ] **Teste:** ⚠️ ler no web apaga o toast do desktop no próximo recarregamento (≤ 2 min ou ao focar) — 🆕 com o falso ✔ f5c95ea (`crates/conversa-dados/tests/toasts.rs`: a lida em outro aparelho, a arquivada, a aberta, o "Sair da conta" com o toast a caminho e o 401; `app/rust/tests/toasts.rs`: a lista zerada e o fim da sessão tiram os toasts da central); 👤 com o web e o toast de verdade (alguém olha a central)

### 5.6 Barra de tarefas: contador e piscar (FC-616, DSK-11, DSK-15)
- [x] Contador (`Taskbar` do Iron), sem as arquivadas; o mesmo contador na dica da bandeja (2.19) (doc 04 §3.5) ✔ db0dd59 — o `tskBarra` e o selo da bandeja ("99+", sem número com zero, zerados no fim da sessão), na cor `badge_nao_lidas`; a dica com a frase
- [ ] A descrição acessível do contador ("3 mensagens não lidas") ⛔ IR-61 🆕 (o Aylis passa o próprio número como a descrição do `SetOverlayIcon`; sem contorno); até lá, a frase fica na dica da bandeja
- [x] Piscar em mensagem nova com a janela sem foco e contínuo em chamada recebida (IR-20; contorno: `FlashWindowEx` pelo `hwnd`) ✔ db0dd59 — `telas/principal/barra_de_tarefas.rs` segue os `Aviso` do núcleo; a chamada é o `piscar_pela_chamada`, pronto para a Etapa 6
- [x] **Teste:** o contador bate com a soma da lista (teste) ✔ db0dd59 — `app/rust/tests/barra_de_tarefas.rs` (3: o contador, o piscar com o `PiscarFalso` e sem o piscar ligado) e os sinais do `piscar.rs`; provocações 12 de 12
- [ ] **Teste:** 👤 ao focar, para de piscar (alguém olha a barra de tarefas)

### 5.7 Iniciar com o Windows (FC-615, DSK-08)
- [x] `--minimizado` abre na bandeja, sem janela; ligar/desligar pela IR-21 (contorno: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) ✔ 8612946 — `telas/principal/inicio.rs` (o `set_start_hidden` e o núcleo como na bandeja; o repassado por outra instância não traz a janela); o valor `Conversa` (`"<exe>" --minimizado`) pelo `conversa-sistema` `iniciar_com_o_windows.rs`, atrás do `ChavesDoUsuario`; quem liga e desliga é a tela da Etapa 8
- [x] Opção nas Configurações › Inicialização ✔ b762de6 (8.2: a chave "Iniciar com o Windows" lê o `Run` a cada vez que a aba aparece e grava ou apaga o valor do Conversa, com o `--minimizado`, pelas `ChavesDoUsuario` que o `main` passa; a recusa volta a chave e mostra o aviso; a instância de teste não mexe no `Run`); o padrão ligado no instalador é do FC-909 (Etapa 9)
- [x] **Teste:** o valor gravado (o caminho entre aspas e o `--minimizado`), ligar e desligar com o falso das chaves, e o `--minimizado` sem janela (teste) ✔ 8612946 — 7 no `conversa-sistema` (nenhum escreve no registro do Windows) e `app/rust/tests/iniciar_com_o_windows.rs` (3); provocações 13 de 13
- [ ] **Teste:** 👤 reiniciar o Windows com a opção ligada deixa o app na bandeja, sem janela — feito pelo responsável (reinicia o computador)

### 5.8 Protocolo `conversa://` e entrada externa (FC-617, CON-12, DSK-28)
- [x] Registrar `conversa://` em `HKCU\Software\Classes` (IR-17; também no instalador, Etapa 9) ✔ 5c3716b — o `conversa-sistema` `protocolo.rs` grava a chave (o `URL Protocol`, o ícone e o `"<exe>" "%1"`) pelas `ChavesDoUsuario`, no começo do app, só quando falta ou aponta para um executável que não existe (a do instalador fica); a instância de teste não mexe
- [x] `conversa://conversa/<id>?mensagem=<id>` chega à instância aberta (IR-16, 1.17) e abre a conversa (3.13); **argumentos validados: só ids numéricos** ✔ 5c3716b — o `ler_link` só aceita o formato exato (o recusado não faz nada, nem traz a janela); `telas/principal/links.rs` abre a conversa da lista da conta na seção Chat, e o link do começo espera a lista; o `?mensagem=` fica para o FC-505 🆕 c02ee8c: ligado na 7.8
- [x] **Teste:** as entradas ruins (o id vazio, negativo, com letras, enorme, `..`, `%2F`, outro esquema, parâmetro a mais, texto depois do id) não abrem nada nem vão ao registro do app; o link bom abre a conversa com o app aberto e no começo (teste) ✔ 5c3716b — 10 no `conversa-sistema` (nenhum escreve no registro do Windows), `app/rust/tests/protocolo_conversa.rs` (4) e `protocolo_registro.rs` (1); provocações 15 de 15
- [ ] **Teste:** 👤 `start conversa://conversa/12?mensagem=345` com o app aberto abre a conversa na mensagem; com o app fechado, abre e vai à mensagem (o salto à mensagem é o FC-505, Etapa 7: até lá, só a conversa) 🆕 c02ee8c: o salto está ligado e testado pelo `links::pedir` (`ir_para_a_mensagem.rs`, sem o `start`); o `start` de verdade fica com o responsável

### 5.9 Notificação de resposta a postagem (FC-610, NOT-02)
- [x] WS 64 → "<nome> respondeu a uma postagem", exceto com a conversa aberta, arquivada ou resposta minha (K FC-610) ✔ 475d4fc — o `ToastsDeMensagem` segue as `respostas_de_postagem` da sincronização (que já não avisa a minha): o título é o grupo (senão "Grupo") com a hora da chegada, sem foto (como o web), e o toast passa pelo mesmo `emitir` das mensagens (a aberta e focada e a arquivada não saem; um por conversa); o som do WS 64, que o web toca, não toca (anotado no registro)
- [ ] **Teste:** ⚠️ responder a uma postagem no web gera o toast no desktop — 🆕 com o falso ✔ 475d4fc (`crates/conversa-dados/tests/toasts.rs`: o toast com o nome, e nenhum com a minha, a aberta e focada e a arquivada; `app/rust/tests/toasts.rs`: o toast do grupo com o corpo do web); 👤 com o web e o toast de verdade (alguém olha a central)

### 5.10 "Não perturbe" (FC-614, DSK-07)
- [x] Modo do app com prazo, ligado ao item "Não perturbe" do menu da bandeja (2.19) (doc 07 D15) ✔ d99d6d6 — o `pmnBandeja` do `trayIcone` com "Não perturbe" › 30 minutos, 1 hora, 2 horas, "Até as 8h" e "Desligar" (o item diz "Não perturbe até HH:MM", com a marca); o `NaoPerturbe` do núcleo (`Nucleo::nao_perturbe()`, com o relógio dele) guarda o prazo nas preferências e volta sozinho no fim; o `tmrNaoPerturbe` põe o menu em dia (o contorno da IR-64)
- [x] Respeitar o "não incomodar", a apresentação e a tela cheia do Windows (`SHQueryUserNotificationState`, pela IR-18 ou o contorno): sem toast nem som de mensagem; chamadas configuráveis (tocar ou só piscar) ✔ d99d6d6 — a função única **`NaoPerturbe::calado_agora`** (o modo do app e o Windows, pelo contorno da 1.18 ligado no `ouvir_o_sistema`; a sessão bloqueada não cala); o som da 5.2 pergunta a ela (`Sons::com_o_nao_perturbe`), e o toast da 5.3 e o da 5.9 também, desde a junção (✔ 0ff64b9, a linha abaixo); a chamada no silêncio toca (o padrão) ou só pisca, pronta para a Etapa 6 (`telas::principal::nao_perturbe::chamada_recebida`); a escolha nas Configurações é da Etapa 8
- [x] O toast calado: o da mensagem (5.3) e o da resposta a uma postagem (5.9) perguntam ao `calado_agora` antes de sair (o `deve_mostrar`); calado, nenhum sai, o contador da conversa e o da barra continuam contando, e o registro diz o motivo, nunca o conteúdo; a mensagem que chegou calada não aparece depois (o web não tem o modo, e o doc 07 D15 não diz outra coisa) ✔ 0ff64b9 — a junção da rodada 4 (registro `2026-11-15-36`): `app/rust/tests/toasts.rs` com o relógio controlado (o modo "Por 1 hora": nenhum toast nem som; às 15:00 o próximo sai sozinho) e o Windows falso (o "não incomodar", a apresentação e a tela cheia calam; a sessão bloqueada não); provocações 16 de 16
- [x] **Teste:** com o modo ligado, nenhuma mensagem toca; ao acabar o prazo, volta sozinho (teste com relógio controlado) ✔ d99d6d6 — `crates/conversa-midia/tests/nao_perturbe.rs` (o relógio controlado e a saída falsa: nenhum som de verdade) e `app/rust/tests/nao_perturbe.rs` (4, pelo menu da bandeja; o `PiscarFalso`); 6 no `conversa-modelo` e 4 no `conversa-sessao`; provocações 15 de 15
- [ ] **Teste:** ⚠️👤 conferência à mão: ligar pelo menu da bandeja, a mensagem chega calada, o "não incomodar" do Windows cala, e o modo volta no fim do prazo — feito pelo responsável

### 5.11 Fecho da Etapa 5
- [x] Fazer os **Testes** pendentes: 2.11 (arquivada sem toast nem som, 👤), 3.13 (clique no toast abre a conversa), a notificação local do *polling* da regra D14 (2.17) e o da 2.4 (depois do "Sair da conta", nenhum toast chega e os abertos somem) ✔ ffa7d41: 3 novos sem janela em `app/rust/tests/toasts.rs`, com o toast falso, a `SaidaFalsa` e o relógio controlado (a arquivada, o *polling* da D14 com o "não perturbe", o "Sair da conta"); o da 3.13 já existia; 12 de 12 provocações pegas; os 👤 da 2.11, da 3.13 e da 2.17 seguem nas linhas de origem
- [x] Começar as matrizes manuais do desktop (FC-957, Q.4) e do consumo parado (FC-959, Q.5) ✔ 8952ebc: o `docs/testes/desktop.md` com as 15 linhas da Q.4 (as colunas de data, quem e resultado vazias; o preenchimento é 👤) e a conferência da Q.5 no código, um por um (registro `2026-11-15-38`); a medida de 8 h segue 👤 na Q.5
- [ ] 👤 As pendências do app da junção da rodada 4 (registro `2026-11-15-36`), anotadas no registro `2026-11-15-39` (84b222c), esperam o responsável: a sessão bloqueada que não cala e o `Atencao::pode_avisar` sem uso; o som do WS 64; o teste herdado do FMX na 5.3 ("em silêncio para a Central") contra o DSK-07 ("sem toast"); o `conversa-sistema` em 78,4% das linhas (a decisão da Q.1)
- [x] Segurança (FC-958, Q.2): argumentos do `conversa://` validados (5.8); nenhum conteúdo de mensagem no registro dos toasts; registrar no histórico ✔ a1eda36 (registro `2026-11-15-40`, "Segurança da F5", com os testes de cada ponto: os argumentos pelos da 5.8, o `protocolo.rs` e o `argumentos.rs` do `conversa-sistema`, o `protocolo_conversa.rs` e o `protocolo_registro.rs` do app; o texto e o nome de quem mandou fora do registro pelo `app/rust/tests/registro_dos_toasts.rs`, com o `tracing` de todas as threads capturado no mostrar, no trocar, no fechar, nas ações (também o "Responder" com o texto, do núcleo), na resposta a uma postagem, no calado pelo "não perturbe" e no fim da sessão, 10 de 10 provocações; o AUMID no `HKCU` só pelo `main`: o `toast::do_sistema` só no `usar_os_toasts_do_sistema`, que só o `main.rs` chama, e o `app()` e os testes com o falso)
- [ ] Acessibilidade (FC-951, Q.3): 👤 o contador da barra de tarefas e os toasts lidos pelo Narrador (alguém ouve)
- [x] Doc 05: marcar o que a etapa entrega, com evidência ✔ a1eda36: as quatro da F5 na §2 (NOT-01 a NOT-04, 🟡) e os sete DSK da F5 (DSK-05 a DSK-08, DSK-11, DSK-15 e DSK-28, 🟡), cada um com o que falta (o 👤, a IR com o contorno, a parte das Etapas 6, 8 ou 9); o MSG-04 ✅ (só esperava o toast fechar ao zerar); a parte da Etapa 5 no CON-12, no AUT-05, no CON-04, no DSK-09, no DSK-36 e no DSK-39; o DSK-03 com o selo e o "Não perturbe"; o cabeçalho e a §5.8 recontados por *script* (§2: 12 ✅, 65 🟡, 1 ➖, 100 ⬜; §4: 2 ✅, 30 🟡, 9 ⬜)
- [x] **Teste:** entrega da F5 (doc 07 §7): toasts com resposta, sons, "não perturbe", contador, piscar, iniciar com o Windows, instância única com *deep link*; o script da 1.3 limpo — com o servidor, o socket, o toast, o som, as chaves do Windows e o piscar falsos ✔ a1eda36 (registro `2026-11-15-40`, "Entrega da F5": a evidência de cada parte); o script da 1.3 (o `verificar.ps1`) limpo nesta branch, antes da junção: "Tudo certo (378 s)", 1237 testes passaram, 0 falharam, 38 ignorados, o `cargo deny` ok; ⛔ o texto digitado no "Responder" e o clique com o app fechado (IR-19, 5.1; o "Responder" abre a conversa); 👤 faltam o web e o Windows de verdade: o toast mandado pelo web, com as ações, o fechar e a resposta a uma postagem, olhado na central (5.3, 5.4, 5.5, 5.9), o nome "Conversa" e o "não perturbe" e a tela cheia do Windows de verdade (5.3), ouvir os sons (5.2), o "não perturbe" à mão (5.10), o piscar que para ao focar (5.6), reiniciar o Windows com o iniciar ligado (5.7) e o `start conversa://…` (5.8)

---
## Etapa 6 — Chamadas (F6)

> Bloco I + FC-955 (matriz de chamadas, do Bloco L). Antes: ADR 0004 decidido (0.7). Iron: IR-25 (P0 nesta etapa); IR-24 só se a reserva B do ADR 0004 for usada. Em qualquer opção, o gerenciador, o toque, a chamada recebida, a bandeja, os atalhos, o ocupado, as pendentes e o histórico ficam em Rust/Iron (doc 07 §6).
> **Entrega (doc 07 §7):** `GerenciadorChamadas` + mídia do ADR 0004; recebida/efetuada, grupo, vídeo, tela por ação explícita, ponteiro, histórico.
> **Ordem corrigida:** o FC-719 (chat da chamada) vem antes do FC-725, que depende dele. O FC-713 (P0) depende do FC-818 (Etapa 8, P2): a parte "escolha de dispositivos lembrada" fica ⛔ até lá.
> **Segurança:** câmera só depois de atender ou por escolha de vídeo (E3), nunca antes do clique; tela **só por clique**, com indicador permanente e "Parar"; binário da libwebrtc com versão e SHA-256 fixos e DLL carregada por caminho completo; nada de SDP, credencial do TURN ou token no registro (só o resumo: ICE, WHIP/WHEP).
> ⚠️ **Avisar o responsável antes de cada teste com outra conta: toca como chamada real.** Os testes de áudio e vídeo são 👤 (precisam de uma pessoa ouvindo ou olhando em cada ponta).

### 6.1 Iron da etapa (IR-25; IR-24 só na reserva)
- [ ] Conferir o espaço no C: (parar abaixo de ~1 GB; a libwebrtc soma dezenas de MB ao `target/`)
- [ ] IR-25 no Iron (worktree `iron-conversa`, `iron-media`): controle leve de vídeo para a chamada sobre o `VideoPlayer::sink`/`FrameSink::push_frame` — sem barra de *player*, `mirror`, `fit = cover|contain`, `radius`, quadro I420 convertido sem cópia extra, nome e indicador de fala por cima (classe nova completa: doc 09 §1.4); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável
- [ ] IR-24 no Iron (worktree `iron-conversa`, `iron-platform-winit` `native.rs` + `iron-webview`): `PermissionRequested` (microfone/câmera/tela só para a própria origem), script antes da carga, pasta de dados do WebView2 (`WebContext`); bateria do Iron; registrar no `AJUSTES-PENDENTES.md`; ⛔ só se o ADR 0004 escolher a reserva B; ⛔ commit no Iron com a autorização do responsável
- [ ] Enquanto a IR-25 não tiver commit autorizado, usar o contorno `VideoPlayer::sink` e anotar no histórico (o contorno já foi provado no P3: `ferramentas/prototipo-midia/src/janela.rs`, `mostrar_quadro` no `loopback.rs`)
- [ ] **Teste:** a bateria do Iron passa, sem falha nova em relação à linha de base; 👤 um quadro I420 de teste aparece espelhado, com `cover` e cantos arredondados (alguém olha, ou captura pelo `ui_snapshot`)

### 6.2 `GerenciadorChamadas` (FC-700)
- [x] Porte do Kotlin em `conversa-chamada` (K `feature/chamada` `GerenciadorChamadas.kt`, `EstadoChamada.kt`; doc 07 §3.6, D17): fases `Inativo`, `Chamando`, `Recebendo`, `Conectando`, `Ativa`, `Encerrando` ✔ b109708 (registro `2026-11-15-41`): `gerenciador.rs` e `estado.rs`, num runtime de uma thread só; as rotas da chamada no `api.rs`; as diferenças do desktop (o toque de 45 s, a pendente antiga sem recusar) no registro; ainda fora do `main.rs` (a 6.7 o cria, com a janela da recebida)
- [x] Um `watch::Sender<EstadoChamada>` como única fonte (participantes, mídia local, microfone, câmera, `ativa_desde`, pedido de vídeo, chat, modo de exibição, tela, ponteiros) ✔ b109708: o `Estado<EstadoChamada>` do núcleo (`GerenciadorChamadas::estado()`); o "está tocando" da 6.7 é o `EstadoChamada::tocando()`
- [x] Dono único da chamada e da mídia (*trait* `MidiaChamada`); geração conferida na volta de cada chamada de rede; fonte única dos eventos 51–57 ✔ b109708: a mídia, o toque, os toasts, as janelas e o sinal 57 atrás das *traits* de `pecas.rs`, com os falsos (`falsos.rs`); a sincronização do `conversa-dados` não trata nenhum dos 51–57
- [x] `encerrar()` idempotente: `DELETE` WHIP/WHEP → mídia → toque → toasts → janelas → estado ✔ b109708 (teste `o_encerrar_segue_a_ordem_e_a_segunda_vez_nao_faz_nada`, com o diário dos falsos)
- [x] Ligar ao resto: socket aberto com chamada ativa (regra D14, 2.17; DSK-41) e "Sair da conta" encerra a chamada (2.4) ✔ b109708: o `GerenciadorChamadas::do_nucleo` liga a regra D14 e a `ChamadaDaSessao` do `Encerramento` (o "Sair da conta", o 401 e o vencimento, sem REST, logo depois do socket); testes com o núcleo em `tests/com_o_nucleo.rs` e `conversa-dados/tests/chamada_no_fim_da_sessao.rs`
- [x] Portar `GerenciadorChamadasTest.kt` ✔ b109708 (`crates/conversa-chamada/tests/gerenciador.rs`; as adaptações no registro)
- [x] **Teste:** testes de **todas** as transições, inclusive eventos fora de ordem e repetidos, com relógio controlado ✔ b109708: 96 no tempo pausado do `tokio`, 6 com o núcleo, 1 do registro e 3 do fim da sessão; 13 provocações pegas (uma só depois de corrigir o teste dos 45 s)

### 6.3 ICE/TURN (FC-702)
- [ ] `GET /api/ice` (camelCase) **antes de cada** PC; `urls` em lista (ou texto); a `iceTransportPolicy` que vier (`relay` quando o servidor força o TURN) (K `core/webrtc` `FabricaWebRtc.kt`; doc 07 §3.7)
- [ ] Coleta única até 5 s ou 1 s depois do primeiro candidato do TURN, sem *trickle* (K `EsperaColeta` + `EsperaColetaTest.kt`; S41). No P3 os candidatos do TURN vieram em ~55 ms, e a coleta só termina quando a conexão sobe ou, sozinha, em ~40 s (STUN e TURN esgotando o tempo pelas outras interfaces): esperar a coleta inteira custa sempre o limite
- [ ] `continual_gathering_policy = GatherOnce` (com o padrão da LiveKit, `GatherContinually`, a coleta nunca chega a `Complete`) e o SDP da oferta montado com os candidatos do `on_ice_candidate`: a `libwebrtc` 0.4.0 só expõe o `current_local_description`, vazio até a resposta (P3, `ferramentas/prototipo-midia/src/loopback.rs`)
- [ ] **Teste:** testes da espera da coleta portados
- [ ] **Teste:** ⚠️ 👤 chamada entre redes diferentes com áudio nos dois lados (alguém ouve em cada ponta); tempo da oferta medido e registrado (no Kotlin caiu de 5,3 s para 1,3 s)

### 6.4 WHIP/WHEP (FC-703)
- [ ] `conversa-webrtc` (K `core/webrtc` `ClienteWhipWhep.kt`, `MidiaWebRtc.kt`): publicar em `<base>/webrtc/call-<chamada>-u-<eu>/whip`, assistir `…-u-<outro>/whep` (**sem Bearer**); ler o `Location` e `DELETE` ao sair (o `Location` vem da raiz do MediaMTX, `/<caminho>/whip/<id>`, sem o `/webrtc` do nginx: conferido no P3)
- [ ] WHEP 404 → repetir (vídeo 40 × 1 s, áudio 12 × 0,8 s); assinante registrado **antes** do `setRemoteDescription`
- [ ] Uma *factory* por processo; trava só para estado, nunca durante a rede; ICE `failed` → refazer o PC daquele participante; nunca publicar duas vezes da mesma instância (S48)
- [ ] **Teste:** testes do cliente WHIP/WHEP com servidor falso, portados de `WhipWhepTest.kt`
- [ ] **Teste:** ⚠️ 👤 derrubar a rede 10 s numa chamada → volta sozinha (alguém ouve o áudio voltar)

### 6.5 Mídia correta: codec gravável e áudio limpo (FC-704)
- [ ] Preferência de codec **H264 → VP9** (o MediaMTX não grava VP8) e Opus (32/64/128 kbps, FC-807) (K `core/webrtc` `SdpOpus.kt` + teste)
- [ ] Áudio pelo ADM (WASAPI) com cancelamento de eco, supressão de ruído e ganho automático ligados
- [ ] Binário da libwebrtc com versão e SHA-256 fixos; DLL (se houver) carregada por caminho completo; licenças no `cargo deny`
- [ ] **Teste:** ⚠️ a gravação aparece no MediaMTX do servidor de desenvolvimento
- [ ] **Teste:** ⚠️ 👤 sem eco com alto-falante (matriz FC-955, 6.34; uma pessoa ouvindo do outro lado)

### 6.6 Iniciar (FC-705, CHA-01)
- [x] "Chamada de voz"/"Chamada de vídeo" no cabeçalho (3.2) e "Ligar de novo" na bolha (3.7); membros por `/conversa/usuarios` ✔ bc31462 (registro `2026-11-22-61`): os dois botões do `chat.json` ligados (só o `on_click` e o `enabled`); a bolha da ligação com o cursor de mão e a dica "Ligar de novo", pelo código, sem componente novo no chat; 🆕 o "Ligar novamente" do histórico (6.16) também liga, com as mesmas pessoas e o tipo, sem abrir a conversa; o `Ligar` do `conversa-chamada` busca os membros do grupo na hora
- [x] `PUT /chamada/iniciar {tipo, usuarios:[{id}] (incluindo eu), conversa_id}` com o `tipo` como o web manda (S11); "Já existe uma chamada em andamento"; desfazer em erro (K `feature/chamada` `Ligar.kt` + `LigarViewModelTest.kt`) ✔ bc31462: eu no fim da lista; os avisos do gerenciador num diálogo com o "OK" e os textos do Kotlin; o erro do servidor fecha a janela, para o toque e mostra o motivo
- [x] `chamando.mp3` em loop; câmera só se a pessoa escolheu vídeo; sem chamada para bot; 45 s sem atender → cancelar ✔ bc31462: até a 6.4 (ADR 0004 proposto), sem a mídia: a chamada sai só com a sinalização, e o vídeo só vai no `tipo` (a câmera nunca abre); a janela de "chamando" (`frmChamando`, sem dona, o "×" minimiza) com "Chamando...", para quem, o tipo e o "Cancelar"
- [x] **Teste:** portar `LigarViewModelTest.kt` ✔ bc31462 (`crates/conversa-chamada/tests/ligar.rs`, 9 no tempo pausado; 1 de unidade; `app/rust/tests/iniciar_chamada.rs`, 7 sem janela e as fotos; 12 de 12 provocações pegas)
- [ ] **Teste:** ⚠️ 👤 ligar do desktop para o web toca no web e conecta ao atender — não feito: toca como chamada real (avisar o responsável antes); sem a mídia (6.4), o desktop não teria som. O pedido, a janela e o toque estão nos testes com os falsos (bc31462)

### 6.7 Chamada recebida (FC-706, CHA-03, NOT-05)
- [x] WS 51 → `GET /chamada/dados?id=`; **janela própria no topo** sem roubar o teclado ("<nome> está ligando...", "Vídeo + Áudio"/"Somente Áudio", botões grandes) + toast (IR-19) (W `components/IncomingCallModal.vue`, `composables/useCallPopup.ts`) ✔ 1529228 (registro `2026-11-15-49`; o código foi no wip 10b210f): o `frmChamadaRecebida`, sem dona (aparece com a principal minimizada ou na bandeja) e fechado por `ui.free` (🆕 IR-74); o toast com "Atender" e "Recusar" pelo contorno da IR-19; a tela segue o `EstadoChamada` do gerenciador, ligado no `main.rs`; o 51 não diz o tipo nem o nome (🆕 S64): a janela espera os dados
- [x] `toque.mp3` em loop que **só para** ao atender, recusar ou encerrar; piscar (IR-20); "×" só esconde ✔ 1529228: o `ToqueDoComputador` sobre o `LacoDoSistema` (o `aylis-media` em laço), na saída dos sons; no "não perturbe" com o só piscar, a janela abre e pisca, sem som e sem toast; o mudo das mensagens não cala a chamada; o clique no toast traz a janela escondida com o foco (🆕 IR-75)
- [x] **Toca 45 s** e então recusa com `nao_atendeu` (E1, contorno da S44); com o usuário longe (sessão bloqueada, parado há mais de 10 min, socket fechado pela D14), **não toca nem recusa** ✔ b109708 (os 45 s, 6.2) e 1529228 (a pessoa longe): a `pessoa_longe` do núcleo (o motivo da D14 sem contar a chamada); a que tocava para sem recusar e sem ficar lembrada quando a pessoa sai
- [x] **Teste:** testes das regras de tempo e de "usuário longe" com relógio controlado ✔ 1529228 (`crates/conversa-chamada/tests/longe.rs`, 8; `tests/toque.rs`, 3; `com_o_nucleo.rs`, +1; `regra_d14.rs`; `app/rust/tests/chamada_recebida.rs`, 10 sem janela e as fotos; 13 de 13 provocações pegas)
- [ ] **Teste:** ⚠️ 👤 ligar do web toca no desktop com a janela no topo; recusar para o toque no web e no celular (alguém olha e ouve) — não feito: toca como chamada real (avisar o responsável antes); a janela, o toque, o toast e o piscar estão nos testes com os falsos (1529228)
- [ ] **Teste:** ⚠️ 👤 com um celular de teste tocando junto, o desktop não corta o toque dele antes dos 30 s do celular; com a sessão bloqueada (feito pelo responsável), o desktop não recusa — não feito: toca como chamada real e pede a sessão bloqueada pelo responsável; as duas regras estão no `longe.rs` e no `com_o_nucleo.rs` (1529228)

### 6.8 Atender e recusar (FC-707, CHA-04, CHA-05)
- [ ] `POST /chamada/entrar {id}`; *fallback* vídeo+áudio → só áudio → só recepção; "Atender só assistindo" — 🆕 o "Atender" e o "Atender só assistindo" da janela da recebida vão ao `entrar` do gerenciador ✔ 1529228 (6.7); falta o *fallback* da mídia (o ADR 0004 continua proposto): até a 6.4, a mídia é a ausente, e a chamada atendida fica `Ativa` sem som; 🆕 a janela de "chamando" da 6.6 (bc31462) serve a ela, com o "Sair da chamada", até a janela da chamada (6.13/6.15). O *fallback* (vídeo e áudio → só áudio → só recepção) e o teste dele dependem da mídia (6.4), registro `2026-11-22-62`
- [x] Recusar = **um** `POST /chamada/recusar` ✔ 1a18b45 (registro `2026-11-22-62`): o gerenciador já fazia um só (6.2: o `recusar` só age tocando); provado pela tela, com dois cliques na janela, dois toques no toast e os dois juntos (`app/rust/tests/chamada_recebida.rs`, +3)
- [ ] **Teste:** teste do *fallback*; ⚠️ atender sem câmera entra só com áudio — ⛔ depende da mídia (6.4, ADR 0004 proposto): sem ela não há o que cair de vídeo para áudio; o recusar de um pedido só está provado (1a18b45)

### 6.9 Ocupado (FC-708, CHA-06)
- [x] 51 durante outra chamada → `recusar {nao_atendeu:true}` sem tocar; 51 da chamada atual (participante novo) → só sincronizar; 51 repetido → ignorar ✔ b109708 (o `recebida` do gerenciador, 6.2) e 15996f8 (registro `2026-11-15-42`): o ocupado vale de `Chamando` a `Encerrando` e com os dados da primeira a caminho; a outra fica lembrada, e o 51 repetido dela não recusa de novo
- [x] **Teste:** testes das três regras ✔ 15996f8 (`crates/conversa-chamada/tests/ocupado.rs`, 15; 8 provocações pegas)

### 6.10 Atendida ou recusada em outro aparelho (FC-709, CHA-07)
- [x] 53/54 com o meu id enquanto toca → parar e voltar a `Inativo`, sem REST e sem publicar (S48) ✔ b109708 (o `recusou` e o `entrou` do gerenciador, 6.2) e 9bc5bad (registro `2026-11-15-43`): vale também com os dados a caminho; a chamada fica lembrada, e o 51 atrasado dela não toca. O eco do meu `entrar` (`Conectando`) não derruba; o servidor não diz de qual aparelho veio (🆕 S62)
- [ ] **Teste:** teste da regra ✔ 9bc5bad (`crates/conversa-chamada/tests/outro_aparelho.rs`, 7; 8 provocações pegas); 👤 ⚠️ com a mesma conta no web e no desktop, atender no web para o toque do desktop: não foi feito, porque toca como chamada real (o desktop toca desde a 6.7, 1529228): avisar o responsável antes

### 6.11 Pendentes (FC-710, CHA-08)
- [x] `GET /chamadas/pendentes` (sem `usuarios`) ao conectar, ao reconectar, ao voltar da suspensão e no *polling* da regra D14: ligar o `avaliar_pendentes` que ficou ⛔ na 1.15 ✔ ad53894 (registro `2026-11-15-50`): as buscas já eram da sincronização (1.15, 1.18, 2.17, 2.18); o gerenciador assina o `Estado` dela (`PecasDaChamada::pendentes`, pelo `do_nucleo`) e avalia cada lista numa tarefa à parte, como o Kotlin; a lista de antes de ele nascer também conta, e o `None` do fim da sessão não faz nada
- [x] Mais de 25 s → perdida **sem recusar** (o web recusa; o desktop não, para não cortar o toque do celular: E1, S44); senão, tocar (se o usuário estiver presente) (K `GerenciadorChamadas.kt` `IDADE_MAXIMA_PENDENTE_MS`) ✔ b109708 (a regra, 6.2) e ad53894 (ligada à sincronização): 25 s exatos ainda tocam (o `>` do Kotlin); a perdida fica lembrada, e o 51 atrasado dela não toca; com a pessoa longe (6.7), a nova não toca nem recusa e toca na volta, se ainda tiver até 25 s
- [x] **Teste:** testes das idades com relógio controlado ✔ ad53894 (`crates/conversa-chamada/tests/pendentes.rs`, 11; `app/rust/tests/chamada_recebida.rs`, +2 com o núcleo; 10 de 11 provocações pegas)
- [ ] **Teste:** ⚠️ 👤 ligar com o desktop suspenso e retomar em 10 s → toca; em 40 s → não toca, não manda `recusar` e aparece como perdida quando o servidor marcar (suspender: feito pelo responsável) — não feito: toca como chamada real e pede o computador suspenso pelo responsável; as duas idades estão no `pendentes.rs` com o relógio controlado (ad53894)

### 6.12 Cancelar e sair (FC-711, CHA-09)
- [x] `POST /chamada/cancelar {id}` enquanto chama; `sair` na ativa ✔ 1a18b45 (registro `2026-11-22-62`): o `desligar` do gerenciador (6.2) pelo botão vermelho da janela de "chamando" (6.6); um pedido só com dois cliques; o `chamando.mp3` para; "Encerrando..." com o botão travado; o sair faz o histórico aberto ler de novo
- [x] Comandos únicos para a janela, a bandeja e os botões da miniatura da barra de tarefas ✔ 1a18b45: o `telas::chamada::desligar` nos três. Na bandeja, o "Cancelar a chamada"/"Sair da chamada" no alto do menu enquanto a janela está aberta (do form dela, sem mexer no `principal.json`). Na miniatura, o `on_button` do `tskChamando` já liga, mas sem botão à mostra: o `Taskbar` do Aylis só lê o ícone do disco e não esconde nem trava botões (🆕 IR-80); o "×" minimiza
- [ ] **Teste:** ⚠️ 👤 cancelar para o toque no web; sair pela miniatura encerra — não feito: toca como chamada real (avisar o responsável antes), e a miniatura espera a IR-80. A janela, a bandeja, o `on_button`, o cancelar, o sair e o "×" estão nos testes com os falsos (`app/rust/tests/iniciar_chamada.rs`, +6; 1a18b45)

### 6.13 Eventos da chamada ativa (FC-712, CHA-10)
- [x] 54 → assinar; 55 → tirar o participante e `GET /chamada/dados` → **sair se ninguém mais "Entrou"** (o servidor não manda o 52 nesse caso: S11); 53 em 1:1 → encerrar; 52 → encerrar; sincronizar a cada 4 s (doc 01 §9.2) ✔ fcafef3 (registro `2026-11-22-63`): o gerenciador da 6.2 já fazia tudo; provado na chamada que liguei sem a mídia (até a 6.4), com o monitor de 4 s só chamando ou na ativa (sem chamada e tocando, nenhum temporizador vai ao servidor)
- [ ] **Teste:** testes de cada evento; ⚠️ o outro sair numa 1:1 encerra no desktop — os testes de cada evento ✔ fcafef3 (`crates/conversa-chamada/tests/eventos_da_ativa.rs`, 8, no relógio controlado; na tela, o 55 e o 52 na janela de "chamando", `app/rust/tests/iniciar_chamada.rs`, +2); 👤 o ⚠️ não feito: toca como chamada real (avisar o responsável antes)

### 6.14 Áudio e dispositivos da chamada (FC-713, CHA-11, CHA-23, DSK-30)
- [ ] Mudo por *flag* na trilha; saída escolhida; seguir o dispositivo de comunicação padrão; reagir a fone conectado/desconectado (alinhar com os dispositivos da libwebrtc: doc 04 §3.6)
- [ ] Parar o áudio de mensagem ao entrar (4.8); áudio remoto estável por participante, independente da janela
- [ ] Escolha de dispositivos lembrada ⛔ depende do FC-818 (Etapa 8): voltar aqui na Etapa 8
- [ ] **Teste:** ⚠️ 👤 tirar o fone no meio da chamada passa para o alto-falante sem cair (alguém tira o fone e ouve)

### 6.15 Controles da chamada (FC-714, CHA-11)
- [ ] Cabeçalho ("Chamando..."/"Em chamada"/"Encerrando...", duração `mm:ss`, tipo, pessoas) (K `feature/chamada` `TelaChamada.kt` + teste; W `components/CallControlButton.vue`)
- [ ] Pílulas com estado: microfone, câmera e som **vermelhos quando desligados**; tela, chat e ponteiro **azuis quando ligados**
- [ ] Atalhos (ex.: Ctrl+Shift+M para o mudo; o resto no FC-819, Etapa 8); acessível pelo teclado e pelo Narrador (FC-951)
- [ ] **Teste:** teste sem janela dos estados das pílulas; atender e desligar só pelo teclado

### 6.16 Histórico de chamadas (FC-715, CHA-22)
- [x] `GET /chamadas?participante=0&de=&ate=`; "Todas"/"Perdidas" (perdida = recebida em que eu não entrei) (K `core/model` `HistoricoChamadas.kt`) ✔ 87c0ab2 (código no `f872b3b`; registro `2026-11-15-51`): o `HistoricoChamadasRepositorio` e a rota no `api.rs`; "Perdidas" como o Kotlin (o status 5 do web nunca vem); o período em dias UTC no servidor é a S65, contornada na tela
- [x] Busca por contato; período; "Hoje"/"Ontem"/data; "Ligar novamente" — na seção Chamadas da barra lateral (2.1) ✔ 87c0ab2 (o `frmChamadas` na página da seção, lido de novo a cada volta; o clique abre a conversa): o "Ligar novamente" fica à mostra para quem pode ligar daquele tipo e **desligado** até a 6.6 (🆕 ligado na 6.6, bc31462); o "Ver chat da chamada" é da 6.29; a releitura no fim de uma chamada ✔ 55c5591 (a junção da rodada 6, registro `2026-11-18-58`: 1,5 s depois de a fase do gerenciador da 6.7 voltar ao `Inativo`, como o Kotlin; a pendente que vira perdida, 6.11, só entra na próxima leitura)
- [x] **Teste:** testes portados de `HistoricoChamadasTest.kt` ✔ 87c0ab2: os 4 do `HistoricoChamadasTest.kt` e mais 2 no `conversa-modelo`, 3 no `conversa-dados` (com a resposta real higienizada), 3 de unidade e 5 sem janela no app (`historico_de_chamadas.rs`) e as fotos; 16 de 16 provocações pegas

### 6.17 Janela flutuante e "voltar para a chamada" (FC-717, CHA-13)
- [ ] Form próprio sem borda, no topo (opcional), arrastável pelo cabeçalho e redimensionável (mínimo 320×240; posição inicial no canto superior direito da tela, 420×350); minimizar/expandir (doc 03 §7.6; W `CallWindow.vue`)
- [ ] Faixa "voltar para a chamada" na janela principal (K `BannerChamada.kt`; W `components/CallBar.vue`); botões na miniatura da barra de tarefas (mudo, câmera, sair)
- [ ] **Teste:** ⚠️ 👤 arrastar a janela para outro monitor; fechar a principal para a bandeja não derruba a chamada (precisa de dois monitores e de alguém olhando)

### 6.18 Vídeo (FC-716, CHA-12, CHA-16)
- [ ] Câmera (360p/720p a 15/24 fps, FC-807) **só por ação explícita**; trocar câmera
- [ ] Grade (1–4 colunas)/destaque/tela única, no controle leve da IR-25 (sem barra de *player*, espelho, `cover`/`contain`) (K `core/ui` `QuadroVideo.kt`)
- [ ] "Ativar vídeo" (`POST /chamada/video`); WS 56 → "Apenas assistir / Transmitir também" (15 s)
- [ ] **Teste:** ⚠️ 👤 subir de áudio para vídeo no meio da chamada; o web vê a câmera e a gravação tem vídeo (alguém olha)

### 6.19 Adicionar participante (FC-718, CHA-14)
- [ ] "Adicionar à chamada"; `PUT /chamada/usuario {chamada_id, usuario_id}` um por vez (W `components/AddUserToCallModal.vue`)
- [ ] **Teste:** ⚠️ o terceiro recebe a chamada no web

### 6.20 "Chamar de novo" precisa tocar (FC-724, CHA-25)
- [x] Um WS 51 de uma chamada que este aparelho já recusou ou perdeu → `GET /chamada/dados` e tocar se o meu status voltou a pendente, com `recusou_em` preenchido e a chamada em andamento; as encerradas pelo 52 nem consultam (doc 02 §4.3; K `chamadoDeNovo`) ✔ fcafef3 (registro `2026-11-22-63`): o `chamado_de_novo` do gerenciador da 6.2; provado depois de recusar, dos 45 s sem atender e da pendente perdida (6.11), e a encerrada pelo 52 sem o `GET`
- [ ] **Teste:** os 3 testes do Kotlin portados; ⚠️ recusar no desktop e "Chamar de novo" no web toca de novo — os 3 do Kotlin ✔ desde a 6.2 (`crates/conversa-chamada/tests/gerenciador.rs`, com os mesmos nomes), e mais 5 no `chamar_de_novo.rs` e 2 na tela (`app/rust/tests/chamada_recebida.rs`: a recusada que abre e toca de novo; o 51 repetido que não toca) ✔ fcafef3; 👤 o ⚠️ não feito: toca como chamada real e precisa do web (avisar o responsável antes)

### 6.21 Chat da chamada: painel simples (FC-719, CHA-18)
- [ ] O grupo é criado no **primeiro clique no campo** (`PUT /chamada/chat {id}` → `{conversa_id}`) e abre o chat completo (FC-723, 6.24); WS 57 `{acao:"chat"}`; Enter envia, Shift+Enter quebra (K `core/ui` `ChatDaChamada.kt`; W `components/ChatDaChamada.vue`)
- [ ] **Teste:** ⚠️ escrever no chat da chamada do desktop aparece no web

### 6.22 Chat da chamada reaproveitado (FC-725, CHA-18, CHA-24)
- [ ] Abrir o `conversa_id` que vier no `PUT /chamada/chat` (pode ser a conversa de origem, sem WS 40); avisar no 403 (S20)
- [ ] **Teste:** ⚠️ ligação feita dentro do chat de outra ligação abre o chat certo

### 6.23 Chamada já conectada enquanto toca (FC-729, CHA-27)
- [ ] Seguir o protocolo do web (doc 03 §5.10) com o mínimo: publicar só o **áudio**, mudo, antes do `entrar` (o Kotlin espera a publicação até 2 s); assinar mudo enquanto toca, consumindo o áudio com volume zero (`30035bb`); a voz sai no clique (S48)
- [ ] Som de espera (`aguardando.mp3`, até 10 s) até o primeiro áudio do outro lado; **câmera nunca antes do clique** (E3)
- [ ] **Teste:** ⚠️ 👤 com o web ligando, o som de espera do web ao atender no desktop fica perto do medido no Kotlin (1,24 s); a mesma conta no web e no desktop tocando juntos não derruba a publicação de quem atendeu (alguém ouve)

### 6.24 Chat completo da chamada (FC-723, CHA-24)
- [ ] Com o grupo existente, o painel usa a própria tela de chat (3.2), com lista e campo completos
- [ ] **Teste:** ⚠️ mandar uma imagem no chat da chamada

### 6.25 Indicador de fala (FC-720, CHA-19)
- [ ] `DetectorDeFala` (nível > 0,02, segura 400 ms, anel verde) pelo `audioLevel` da libwebrtc (K `core/webrtc` `DetectorDeFala.kt`; W `composables/useFalaChamada.ts`)
- [ ] **Teste:** testes portados de `DetectorDeFalaTest.kt`

### 6.26 Somente recepção (FC-721, CHA-21)
- [ ] Entrar sem dispositivos; "Ativar microfone"/"Ativar câmera" depois (só por clique)
- [ ] **Teste:** ⚠️ 👤 entrar sem microfone ouve o outro lado (alguém ouve)

### 6.27 Tela e ponteiro remotos (FC-722, CHA-17)
- [ ] A tela compartilhada em destaque (IR-25); ponteiros com nome e cor (`id % 5`) (doc 03 §7.12)
- [ ] Mandar o ponteiro pelo mouse: WS 57 `{acao:"ponteiro", alvo, x, y}`, relativos à imagem, no máximo a cada 40 ms
- [ ] **Teste:** ⚠️ 👤 o ponteiro do desktop aparece na tela do web que compartilha (alguém olha)

### 6.28 Convidados fora da chamada (FC-726, CHA-25)
- [ ] Na grade, "Chamando..." e "Não atendeu" com "Chamar de novo" (`POST /chamada/chamar-novamente {chamada_id, usuario_id}`); WS 57 `{acao:"participantes"}` → reler `GET /chamada/dados`
- [ ] **Teste:** ⚠️ chamar de novo pelo desktop toca no web

### 6.29 Chat da ligação só leitura (FC-727, CHA-26, MSG-13, CHA-22)
- [ ] "Ver chat da chamada"/"Esconder o chat da chamada" na bolha da ligação (`chat_chamada_id`, 3.7) e no histórico (`conversa_chat_id`, 6.16); "Ninguém escreveu no chat da chamada."; "Abrir o chat completo"; conteúdos como no chat
- [ ] **Teste:** abrir o chat de uma ligação antiga pela bolha

### 6.30 Vídeo e tela: conectando, escolhendo e vendo (FC-731, CHA-11, CHA-17, CHA-15)
- [ ] "Conectando o vídeo..." até o primeiro quadro; WS 57 `escolhendo` → "Ana está escolhendo a tela..." até `tela`, `ativa:false` ou a pessoa sair (K `EstadoChamada.kt`)
- [ ] Ao ver a tela de alguém, mandar uma vez `{acao:"vendo", alvo}`
- [ ] **Teste:** ⚠️ 👤 o web compartilha a tela; o desktop mostra "… está escolhendo a tela...", depois a tela, e o web mostra o desktop com ✓ em "Vendo sua tela:" (alguém olha as duas telas)

### 6.31 Compartilhar a tela por ação explícita (FC-902, CHA-02, CHA-15)
- [ ] Seletor de monitor ou janela (`desktop_capturer` da libwebrtc) **só por clique**; indicador permanente e "Parar" (doc 07 §3.7; S4, S28)
- [ ] `escolhendo` ao abrir a escolha e `{acao:"tela"}` ao começar; "Vendo sua tela:" com quem já vê
- [ ] Prioridade Nitidez/Fluidez (FC-807); áudio do sistema opcional (a conferir na libwebrtc); iniciar chamada já com a tela (CHA-02)
- [ ] **Teste:** nenhuma captura sem o clique (teste do gerenciador)
- [ ] **Teste:** ⚠️ 👤 o web vê a tela e o ponteiro do web aparece no desktop (alguém olha)

### 6.32 Etapas ao ligar o vídeo (FC-728, CHA-16)
- [ ] "Abrindo a câmera...", "Enviando o vídeo...", "Recebendo o vídeo dos participantes..."; republicar sem derrubar o áudio
- [ ] **Teste:** ⚠️ 👤 ligar o vídeo não corta o áudio (manual: alguém ouve)

### 6.33 Vídeo da câmera inteiro (FC-730, CHA-11)
- [ ] Seguir o web (`object-contain`, sem corte) com o `fit = contain` da IR-25
- [ ] **Teste:** 👤 uma câmera 4:3 aparece inteira num *tile* 16:9 (alguém olha, ou captura pelo `ui_snapshot`)

### 6.34 Matriz de testes manuais de chamada (FC-955)
- [ ] Criar `docs/testes/chamadas.md` com a matriz do Android onde couber (K `docs/testes/chamadas.md`): rede (Wi-Fi, cabo, redes diferentes, TURN por UDP e TCP), suspender e bloquear durante a chamada, Bluetooth e fone com fio, 1:1 e grupo de 4, subir para vídeo, adicionar, atender em outro aparelho, chamada de mais de 1 h (credencial TURN de 1 h: doc 08 §6 item 2), gravação conferida no servidor
- [ ] ⚠️ 👤 Preencher a matriz com data e resultado, com o responsável (cada linha é uma chamada real entre contas de teste; suspender e bloquear são feitos por ele)
- [ ] **Teste:** matriz preenchida com data e resultado antes do corte (7.6)

### 6.35 Fecho da Etapa 6
- [ ] Segurança (FC-958, Q.2): nenhuma captura de vídeo nem de tela sem o comando (testes do gerenciador, 6.18 e 6.31); câmera nunca antes do clique (6.23); DLL da libwebrtc por caminho completo e `cargo deny` limpo (6.5); nada de SDP, credencial ou token no registro; registrar no histórico
- [ ] Acessibilidade (FC-951, Q.3): 👤 atender e desligar uma chamada só pelo teclado e com o Narrador (alguém ouve)
- [ ] Testes (FC-950, Q.1): cobertura do núcleo e do gerenciador medida (meta ≥ 70%) e registrada
- [ ] Doc 05: marcar o que a etapa entrega, com evidência
- [ ] **Teste:** entrega da F6 (doc 07 §7): `GerenciadorChamadas` + mídia do ADR 0004; recebida/efetuada, grupo, vídeo, tela por ação explícita, ponteiro, histórico; o script da 1.3 limpo

> O corte para substituir o app Delphi não é aqui: ele vem na 7.6, depois dos 4 P0 do Bloco G (doc 06 "Ordem macro").

---
## Etapa 7 — Ações sobre mensagens (F4) e o corte

> Bloco G. Iron: IR-13, IR-14; IR-30 só se o campo completo (FC-416) entrar antes do corte (doc 09 §4). A IR-03 e a IR-06 já vieram na 3.1.
> **Corte para substituir o app Delphi** (doc 07 §7): fim da F6 com todos os P0. Como a F4 vem depois das chamadas, os 4 P0 do Bloco G (FC-500–FC-503) entram antes do corte (doc 06 "Ordem macro"): 7.2–7.5, e o corte é a 7.6. Eles não dependem das IR desta etapa: a 7.1 pode ficar para depois do corte.
> **Entrega (doc 07 §7):** menu (clique direito, botão de ações), reações, responder, encaminhar, ocultar, menções, figurinhas, código/Markdown, agendar, votação, rascunho, resumos.
> **Ordem corrigida:** o FC-417 (pacote de figurinhas) vem antes do FC-509, que depende dele.
> **Segurança:** encaminhar confere a permissão de uso no cliente (S28: o servidor deixa passar); rascunhos e resumos apagados no "Sair da conta" (W2); conteúdo de mensagem fora do registro.

### 7.1 Iron da etapa (IR-13, IR-14, IR-30 se for o caso)
- [ ] IR-14 no Iron (worktree `iron-conversa`, `iron-vector`): conferir cada figurinha do pacote Noto do web no `Lottie` (sem texto, imagens, efeitos nem expressões), evento `on_end`, carregar de arquivo do cache; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável
- [ ] IR-13 no Iron (worktree `iron-conversa`, `emoji.rs`/`textcore.rs`): lista e grupos do `EmojiPicker` iguais aos do web ("todos os emojis", `d202c06`) e emoji colorido garantido no modo de texto `core`; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [x] Tom de pele fora da IR-13, como no web e no FC-418 (a reação não se divide da do web); o `EmojiPicker` já não tem tom de pele ✔ alinhado na auditoria em 2026-11-09 (doc 09 §3 IR-13)
- [ ] IR-30 no Iron (worktree `iron-conversa`, `RichEditor`/`memo.rs`): "peças" com um modelo de documento (texto + peças com id e tipo), desenho da peça pelo app (componente filho), `on_piece_click`/`on_piece_removed`, apagar como um caractere, arrastar, desfazer, e a lista de sugestões ancorada no cursor (a da IR-06); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ só se o FC-416 (4.16) escolher o campo completo; ⛔ commit no Iron com a autorização do responsável
- [ ] Com a IR-30 pronta, voltar à 4.17 (FC-415) e fazer a parte do campo completo
- [ ] Para cada IR sem commit autorizado, usar o contorno do doc 09 §2 (IR-13: Segoe UI Emoji pelo Direct2D; IR-14: só as 55 do Iron; IR-30: `Memo` + faixa de anexos) e anotar no histórico
- [ ] **Teste:** a bateria do Iron passa, sem falha nova em relação à linha de base

### 7.2 Menu de ações (FC-500, ENV-20, GER-05)
- [x] Clique direito = menu completo: reações rápidas 👍 ❤️ 😂 😮 😢 👏 🔥 + "Mais emojis"; Responder, Responder no privado, Encaminhar, Copiar, Ocultar (K `feature/chat` `AcoesMensagem.kt` + teste; W `components/MensagemAcoes.vue`, `MessageBubble.vue`; doc 03 §7.4) ✔ 0d56c63 (`telas/chat/acoes.rs`, `Popover` do form; o "Mais emojis" abre o `EmojiPicker` do app, contorno da IR-13, e o seletor como o do web é a 7.28; "Responder no privado" (7.22) fica fora do menu até a linha dele; o "Encaminhar" entrou com a 7.9 e o "Copiar" com a 7.10; o "Ocultar" só na minha; contornos da IR-72, interceptor do app inteiro, e da IR-73, eventos dos popovers ligados no código)
- [x] **Ctrl + clique direito = só a barra de reações**, centrada no ponto; botão de ações (seta) no *hover*, à esquerda das minhas e à direita das outras ✔ 0d56c63 (a barra acima do clique, embaixo no topo da janela; a seta aparece só na linha sob o mouse, e o clique de novo nela fecha o menu)
- [x] Fecha com clique fora, Esc e rolagem; sem menu para chamada, oculta e mensagem sem id real; sem "Encaminhar" em votação (FC-518); menu nativo só nos campos de texto ✔ 0d56c63 (um menu por vez, com o do campo e o do "+"; o "sem Encaminhar em votação" vale desde a 7.9 (`acoes::encaminha`); o menu do sistema continua só no campo)
- [x] **Teste:** teste sem janela dos itens por tipo de mensagem; abrir pelo teclado (Shift+F10) também ✔ 0d56c63 (10 de unidade no `acoes.rs` e `app/rust/tests/acoes_da_mensagem.rs`, 5 sem janela e as fotos; o Shift+F10 no texto e na imagem; a tecla de menu não chega ao app, IR-36; 12 de 13 provocações pegas)

### 7.3 Reações (FC-501, ENV-17)
- [x] `PUT /mensagem/reacao {mensagem_id, emoji}` otimista → `{acao:"add"|"remove"}`; WS 7 (K `core/model` `Reacoes.kt`) ✔ 1a654af (`MensagensRepositorio::reagir`: a reação muda no banco antes da resposta, a recusa põe de volta as de antes e a mensagem é relida do servidor; o aviso usa o texto dele; o WS 7 já relia a mensagem, da 2.11)
- [x] Chips com contagem e destaque se eu reagi; *tooltip* com foto, nome e hora; 5 chips + "+N" ✔ 1a654af (`telas/chat/reacoes.rs`, no form: os `FlowLayout` dos chips de cada lado; a dica é um painel do form sem mouse, com a foto pelo download do anexo; o "+N" abre a lista com o clique, e não com o mouse em cima como no web; emojis na "Segoe UI Emoji", o contorno da IR-45)
- [x] A oculta não mostra os chips nem aceita reação (3.6; K `Bolhas.kt`, `if (!mensagem.oculta)`) ✔ 1a654af (sem a linha dos chips, e o `reagir` do ViewModel recusa)
- [x] No máximo **5 emojis por pessoa** ("Você já reagiu com 5 emojis nesta mensagem.", conferido antes); emoji ≤ 10 *code points* ✔ 1a654af (`pode_reagir` no ViewModel, com o aviso do app e nada ao servidor; tirar sempre pode; o emoji fora da regra nem vai)
- [ ] **Teste:** testes portados de `ReacoesTest.kt`; reagir no desktop aparece no web — os portados ✔ 1a654af (`conversa-modelo` `reacoes.rs`, 7; `conversa-dados/tests/reacoes.rs`, 5; `app/rust/tests/reacoes_no_chat.rs`, 6 sem janela e as fotos; 15 de 15 provocações pegas); ⚠️ 👤 falta reagir no desktop e conferir no web (e o contrário), com as contas de teste

### 7.4 Responder (FC-502, ENV-06)
- [x] Barra acima do campo; `mensagem_referencia {tipo:1, origem_mensagem_id}` (`origem_mensagem_id` = a mensagem respondida, §10.3); a otimista já mostra a citação (W `utils/messageReferences.ts`; K `ChatViewModel.kt`) ✔ cb43d6a (a faixa com quem mandou, o resumo, o × "Cancelar resposta" e o Esc; o texto, os arquivos, a gravação e a foto da câmera vão pela fila citando; a citação na bolha com o resumo, a 7.7 traz o conteúdo inteiro; a faixa da postagem e a da citação se excluem; resposta vazia não vai, como o Kotlin)
- [ ] **Teste:** responder no desktop aparece citado no web — os sem janela ✔ cb43d6a (`app/rust/tests/responder.rs`, 4, e as fotos; `envio_com_anexos.rs`, 2; 1 em `respostas_da_postagem.rs`; 18 de 18 provocações pegas); ⚠️ 👤 falta responder no desktop e conferir a citação no web, com as contas de teste

### 7.5 Ocultar (FC-503, ENV-18)
- [x] Confirmação com os textos exatos do web, foco em "Cancelar" (diálogo da 1.6; W `components/DialogoConfirmacao.vue`) ✔ cfbd337 (os textos do `MessageList.excluirMensagem`, as duas de perigo: o botão vermelho e o foco no "Cancelar"/"Voltar", e o Enter sem pensar cancela; o foco volta para onde estava antes do menu)
- [x] `DELETE /mensagem?id=` → com `excluida_em` (oculta) ou sem (agendada, que some) → "Cancelar mensagem agendada" nesse caso ✔ cfbd337 (só depois da resposta; a agendada decidida na hora do clique; a lista das conversas relida, como o Kotlin; a recusa vira o aviso "Não foi possível ocultar" com o texto do servidor)
- [ ] **Teste:** ocultar no desktop vira "Mensagem oculta" no web — os sem janela ✔ cfbd337 (`app/rust/tests/ocultar.rs`, 4, e as fotos; `crates/conversa-dados/tests/ocultar.rs`, 3; 2 de unidade em `acoes.rs`; 15 de 15 provocações pegas); ⚠️ 👤 falta ocultar no desktop e conferir "Mensagem oculta" no web, com as contas de teste

### 7.6 Corte: o app novo substitui o Delphi (doc 07 §7 e §8)
- [ ] Conferir neste TODO que os 83 P0 da fila (doc 06 "Conferência": A 5, C 21, D 11, E 13, F 8, G 4, H 1, I 16, L 4) estão `[x]`, ou ⛔ só por servidor ou pelo responsável; listar no histórico os que não estão
- [ ] Matrizes preenchidas: chamadas (FC-955, 6.34) e desktop (FC-957, Q.4)
- [ ] **Teste:** critério 1 — todo DTO tem teste de desserialização com JSON real
- [ ] **Teste:** critério 2 — segurança: validação de certificado sempre ligada; sem senha salva; só o token, com DPAPI; sem token, senha ou conteúdo de mensagem no registro; identificador de anexo validado; vídeo e tela nunca enviados sem ação explícita (lista do FC-958, Q.2)
- [ ] **Teste:** critério 3 — nenhuma E/S na thread da interface (teste com servidor lento: a janela continua respondendo)
- [ ] **Teste:** critério 4 — derrubar a API, suspender o PC e trocar de rede → reconecta sozinho e recupera o que perdeu, sem duplicar (suspender e trocar de rede: com o responsável)
- [ ] **Teste:** critério 5 — ⚠️ 👤 com o desktop na bandeja, bloqueado ou parado há 10 min, o celular volta a receber push (regra D14; celular do responsável)
- [ ] **Teste:** critério 6 — ⚠️ 👤 a matriz de chamadas passa (sem eco no alto-falante) e a gravação aparece no servidor
- [ ] **Teste:** critério 7 — 👤 bandeja com "Sair"; instância única; DPI e vários monitores; atalhos do doc 03 §7
- [ ] **Teste:** critério 8 — 👤 login → conversa → mensagem → atender chamada só pelo teclado e lido pelo Narrador (FC-951, Q.3)
- [ ] **Teste:** critério 9 — `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` e `cargo deny check` limpos; Iron fixo num commit conhecido da `iron-conversa`
- [ ] **Teste:** critério 10 — doc 05 atualizado em todas as etapas, com evidência por item marcado ✅
- [ ] Registrar o corte no histórico
- [ ] Trocar o app Delphi pelo novo no uso do dia a dia ⛔ decisão do responsável

### 7.7 Citação recursiva (FC-504, MSG-19)
- [x] Até 5 níveis; "Encaminhado de <nome>"; não repetir conteúdos (`semCopiasDaReferencia`; W `utils/messageReferences.ts`) ✔ c98794a (o código no `wip` `cccc06a`; registro `2026-11-15-54`): os níveis um dentro do outro no form (`pnlCitacaoNX`, de 2 a 5), cada um com o título, o texto inteiro e as peças da imagem, do vídeo e do arquivo (`telas/chat/citacao.rs`); a citada com o id <= 0 fica de fora
- [x] A citação de uma oculta mostra "Mensagem oculta", sem o conteúdo (3.6; K `textoDoResumo`, `ResumoCitacao.Oculta`) ✔ c98794a (em qualquer nível, sem o nível de baixo)
- [x] **Teste:** testes portados ✔ c98794a (5 do `ChatTest` do Kotlin e 4 novos no `conversa-modelo`, 1 no mapeador e 6 do app sem janela, `tests/citacao_recursiva.rs`, com as fotos; 14 de 14 provocações pegas)

### 7.8 Ir para a mensagem (FC-505, MSG-06)
- [x] Contexto 30/30 (senão 120/120), centralizar e destacar (`scroll_to` da IR-01); erro "Não foi possível localizar esta mensagem no contexto da conversa." ✔ c02ee8c (código no `ffb457e`; registro `2026-11-22-67`): o `MensagensRepositorio::trazer_ate` usa o 30/30 e o 120/120 para saber se ela existe e traz ao banco as páginas de 99 da primeira salva até ela, sem buraco, no máximo 20 (o `trazerAte` do Kotlin); `telas/chat/salto.rs` põe no meio (`scroll_to_item` com `Center`) e destaca pelos estilos `mensagem_destacada` (1,5 s) e `mensagem_destacada_sumindo` (0,35 s) do tema; a citação de cada nível tem o clique (a encaminhada de fora da lista não vai, W `navegavel`); o erro do web na faixa do chat
- [x] Ligar o `?mensagem=` da 3.13 e do `conversa://` (5.8) ✔ c02ee8c (`links::pedir` abre a conversa e salta; o id ≤ 0 abre sem saltar)
- [x] "Ver na conversa" da pasta aberta (3.22) com a mensagem que o chat ainda não carregou: o mesmo salto (até lá, a pasta fecha e o chat fica onde estava; a carregada vai ao meio da lista) ✔ c02ee8c (a pasta fecha e o chat salta, com o contexto; `pasta_aberta.rs`, `ver_na_conversa_com_a_que_o_chat_nao_carregou_salta_ate_ela`)
- [x] **Teste:** clicar numa citação antiga leva à mensagem destacada ✔ c02ee8c (`app/rust/tests/ir_para_a_mensagem.rs`, 4 sem janela e as fotos `salto-*.png`; `crates/conversa-dados/tests/ir_para_a_mensagem.rs`, 7; 15 de 15 provocações pegas)

### 7.9 Encaminhar (FC-506, ENV-08)
- [x] "Encaminhar mensagem" com busca (conversas + contatos sem direta); `tipo:2`; conteúdos reordenados 1..n (K `feature/chat` `Encaminhar.kt` + teste) ✔ a875c2d (o "Encaminhar" no menu da mensagem, depois do "Responder", fora da votação; a janela do web em `forms/chat/encaminhar.json`, com a busca no título e na descrição; a encaminhada pela fila de envio (3.9), com a otimista, os anexos pelo identificador e a direta criada antes para o contato; o chat passa para o destino; `conversa_modelo::encaminhar`, `EnvioMensagens::encaminhar_mensagem`, `telas/chat/encaminhar.rs`, teste `app/rust/tests/encaminhar.rs`; registro `2026-11-15-55`)
- [x] Conferir a permissão de uso antes de encaminhar (S28: encaminhar dribla no servidor) ✔ a875c2d (a `encaminhar` esconde o item e é conferida de novo na hora de mandar, com a de cada tipo encaminhado; a recusa avisa com os nomes do web, e nada vai; `conferir_o_encaminhar`)
- [ ] **Teste:** encaminhar uma imagem chega no web como encaminhada ⚠️ 👤 com as contas de teste no servidor de desenvolvimento e o web aberto do outro lado (os testes daqui só usam o servidor falso; o pacote com a referência de tipo 2 e os conteúdos está conferido em `app/rust/tests/encaminhar.rs` e no `envio_com_anexos.rs`)

### 7.10 Copiar (FC-507, ENV-19)
- [x] Texto, com seleção parcial (IR-03), e imagem como PNG (IR-04); o que se copia depende de onde foi o clique (doc 03 §7.4) ✔ 8872b0b (o "Copiar" no menu da mensagem, depois do "Encaminhar", na mensagem com texto ou imagem, como no Kotlin; `telas/chat/copiar.rs`: a imagem da peça do clique, inteira em PNG pelo "Copiar imagem" da 4.7; senão, a parte selecionada do texto, com o espaço fixo de volta a espaço comum; senão, a primeira imagem ou os textos pela ordem, como vieram; sem aviso, como no web. O texto vai pela área do Aylis, a mesma do "Copiar" do `Markdown`; testes sem janela com as duas áreas falsas em `app/rust/tests/copiar.rs`; IR-78, a linha vazia da seleção, e IR-79, a seleção que o botão de ações tirava, com o contorno; registro `2026-11-15-56`)
- [ ] **Teste:** 👤 colar no Bloco de Notas e no Paint traz o texto e a imagem (alguém confere) — os testes daqui só usam as áreas falsas (nada vai à área de transferência de verdade)

### 7.11 Menções (FC-508, ENV-05, MSG-12)
- [x] "@" abre até 6 contatos (↑/↓, Enter/Tab, Esc), ancorados no cursor (IR-06); `@[Nome](id)` no envio (K `core/model` `Mencoes.kt` + teste; W `utils/mencoesTexto.ts`) (🆕 pela IR-06: `suggest_triggers: "@"`; o `on_suggest` filtra os contatos da conversa e responde com `show_suggestions(nomes, "person")` ou `Memo::suggest` com o `insert`; o `on_suggestion_pick` guarda a menção; `highlight_words` com as escolhidas; registro `2026-11-13-19`) ✔ 2095c1b (começo no `ffb457e`; registro `2026-11-22-68`): os outros contatos da conta (sem mim, como o Kotlin), pelo nome ou pelo login; a escolhida destacada (`Memo.highlight`) e a que deixa de estar inteira sai; o Esc com a lista aberta fecha só a lista (a faixa do "Responder" fica); o `@[Nome](id)` colado vira escolhida
- [x] `@Nome` destacado com cartão no *hover* e clique que abre a direta (IR-03; W `components/MencaoLink.vue`) ✔ 2095c1b: os estilos `Markdown.mention` e `Markdown.bolha_propria.mention` (o `semi_bold` do tema: IR-85, nova); o cartão (`pnlCartaoMencao`, a foto ou a inicial e o nome) em cima da menção, ou embaixo, pelo trecho sob o mouse refeito do layout (IR-84, nova); eu e quem não está nos contatos sem cartão e sem clique
- [x] **Teste:** testes portados de `mencoesTexto.ts` ✔ 2095c1b (`conversa-modelo` `mencoes::testes`, com os casos do web e do Kotlin; `app/rust/tests/mencoes.rs`, 5 sem janela e as fotos `mencoes-*.png`; `colar.rs`; 14 de 15 provocações pegas)

### 7.12 Pacote Noto do web (FC-417, ENV-04)
- [ ] Embutir as 55 figurinhas do web em `app/assets/` (`public/figurinhas/noto/`, ids `noto/<nome>`), com o crédito "Animated Noto Emoji © Google, CC BY 4.0" (S5) (K `core/model` `Figurinhas.kt` + teste; W `utils/figurinhasNoto.ts`)
- [ ] Seletor só com elas; os pacotes antigos só para desenhar mensagens antigas (a conferir se o desktop precisa deles)
- [ ] Conferir cada uma no `Lottie` do Iron (IR-14)
- [ ] **Teste:** as 55 abrem no `Lottie`; 👤 uma figurinha do web aparece animada no desktop e vice-versa (alguém olha)

### 7.13 Figurinhas: bolha e seletor (FC-509, ENV-04)
- [ ] Tipo 7 `pacote/nome`; bolha de 160 px; seletor (K `feature/chat` `Figurinhas.kt`; W `components/BolhaFigurinha.vue`, `FigurinhaLottie.vue`)
- [ ] Animar só enquanto visível ("parado não gasta"); respeitar "reduzir animações"
- [ ] **Teste:** 👤 mandar uma figurinha do desktop anima no web (alguém olha)

### 7.14 Código e Markdown (FC-510, MSG-15)
- [x] Porte de `codeBlocks.ts` com os testes (W `utils/codeBlocks.ts`; K `core/model` `DestaqueCodigo.kt`) ✔ 97a891b (sem build): `conversa_modelo::destaque_codigo` (o realce do Kotlin, com os 7 testes dele) e o `remover_blocos_de_codigo` com os casos do `codeBlocks.test.ts` que faltavam (o resto já estava no `texto.rs` e no `parece_codigo.rs`)
- [ ] Cabeçalho com a linguagem, "Copiar"/"Copiado!", destaque de sintaxe, "Expandir código"/"Recolher código" (K `feature/chat` `BlocoCodigo.kt`) ⛔ IR-86 (o cabeçalho e o recolher no `Markdown` do Aylis) e IR-87 (sql, html, css e bash sem realce). Feito em 97a891b (sem build): o bloco na bolha como bloco do `Markdown` (realce e "Copiar"/"Copiado" do Aylis), a linguagem em itálico acima; falta o "Expandir"/"Recolher" (o bloco aparece inteiro)
- [x] Markdown renderizado (`Markdown` do Iron com altura automática, IR-03; W `composables/useMarkdown.ts`) ✔ 97a891b (sem build): o ```` ```md ```` vai formatado no `Markdown` da bolha, sem HTML e sem menção de mentira (`markdown_sem_mencoes`); sem o "Visualizar"/"Código" do web (IR-86)
- [x] **Teste:** testes portados; um bloco de código do web aparece com o realce ✔ 97a891b (sem build): `app/rust/tests/codigo_no_chat.rs` (o `const` e o comentário em cores diferentes, sem janela) e a foto `chat-codigo.png` (ignorada; 👤 olhar)

### 7.15 Bolha de votação (FC-516, MSG-20)
- [x] `EnquetesRepositorio` (K `core/data` `enquetes/EnquetesRepositorio.kt`; K `core/model` `Enquetes.kt`; W `stores/enquetes.ts`): `GET /enquete?id=` com cache e leituras simultâneas juntadas; WS 62 relê só se carregada ✔ 328f160 (sem build; registro `2026-11-24-72`): no `SyncManager` (`sync.enquetes()`), com votar, encerrar, a data final e criar; as regras do `Enquetes.kt` e do `prazoEnquete.ts` no `conversa-modelo` `enquete.rs`; as 5 rotas no `api.rs`; o fim da sessão esquece
- [ ] Bolha no lugar do marcador da 3.14 (W `components/BolhaEnquete.vue`, `utils/prazoEnquete.ts`): única/múltipla; contagem, barra e votantes; votar com a lista completa (`POST /enquete/votar`)
- [ ] Data final, "Encerrar votação", "🔒 Votação encerrada", 🏆; votação oculta revelada como resumo
- [ ] **Teste:** testes portados de `EnquetesTest.kt`; votar no desktop atualiza o web — os portados ✔ 328f160 (sem build: 11 de unidade no `enquete.rs` e 5 em `crates/conversa-dados/tests/enquetes.rs`, com o servidor falso); falta a bolha (linhas acima) e ⚠️ 👤 votar no desktop e conferir no web

### 7.16 Criar votação (FC-517, ENV-22)
- [ ] "+" › "Votação" (só grupo): pergunta (≤ 300), 2–12 opções (≤ 200), "Permitir várias escolhas", data final opcional; `PUT /enquete`; erro do servidor à mostra (K `feature/chat` `NovaVotacao.kt`; W `components/EnqueteModal.vue`) — a parte de dados ✔ 328f160 (`EnquetesRepositorio::criar`, `pode_criar_enquete`, `validar_prazo_enquete`, `sugestao_prazo_enquete`); falta a janela `frmNovaVotacao` e o item do "+" (plano no registro `2026-11-24-72`)
- [ ] **Teste:** votação criada no desktop aparece no web

### 7.17 Esconder "Encaminhar" em votação (FC-518)
- [x] Tirar o item do menu (7.2) nas votações: o servidor recusa tipo 8 em `PUT /mensagem` (400) ✔ a875c2d (já na 7.9: `acoes::encaminha` tira o "Encaminhar" da mensagem com o conteúdo tipo 8; conferido na rajada 1, registro `2026-11-24-72`)
- [x] **Teste:** o item não aparece no menu de uma votação ✔ a875c2d (o teste de unidade `a_votacao_nao_se_encaminha_e_sem_a_permissao_o_encaminhar_sai`, em `app/rust/src/telas/chat/acoes.rs`)

### 7.18 Rascunho por conversa (FC-519, ENV-23)
- [x] `RascunhosRepositorio` em `conversa-dados` + tabela no `conversa-banco` (K `core/data` `rascunhos/RascunhosRepositorio.kt` + teste; W `services/rascunhos.ts`): texto com menções, anexos e resposta pendente por conversa ✔ 53947a0 (registro `2026-11-22-69`): a versão 2 do esquema, com a conta na chave do `rascunho` (a chave do web, `usuarioId:conversaId`); `ler`, `guardar` (o vazio apaga; a gravação que ficou para trás não passa por cima; a geração do banco antes da sessão) e `apagar`; os arquivos pelo caminho, lidos de novo ao voltar; `tests/rascunhos.rs` com os casos do `RascunhosRepositorioTest.kt` que valem aqui (o "Rascunho:" da lista é só do Kotlin)
- [x] Restaurar ao abrir; apagar ao enviar e no "Sair da conta" (W2, 2.4) ✔ 53947a0: volta só no que está vazio (o texto sem avisar que estou digitando, com as menções destacadas e o cursor no fim; a citação do "Responder", se ainda está no banco desta conversa; os arquivos pela faixa, com as regras da 4.3); grava 400 ms depois da última mudança e ao fechar o chat; o envio apaga na hora, e o "Sair da conta" apaga com o banco
- [x] **Teste:** trocar de conversa e voltar mantém o rascunho; sair da conta apaga ✔ 53947a0: `app/rust/tests/rascunho.rs` (4, e a foto `rascunho-restaurado.png`); 14 de 15 provocações pegas

### 7.19 Confirmação de leitura (FC-521, ENV-24, MSG-21)
- [ ] Pedir pelo "+" › "Confirmar leitura" (com a lista "Quem precisa confirmar" em grupo; bot fora: S27) (K `core/model` `Confirmacao.kt` + teste; W `components/ConfirmacaoLeituraModal.vue`) — parcial em efe73ab (sem build): o porte do `Confirmacao.kt` com o teste (o `filtrar_membros` do modal já está pronto); falta o menu do "+" (hoje o `btnAnexar` só abre os arquivos; o mesmo menu da 7.16 e da 7.20), a faixa do campo, o `pede_confirmacao` no envio e o modal (registro `2026-11-24-73`)
- [x] Na bolha, "Confirmar leitura" → "Leitura confirmada" (`POST /mensagem/confirmar`); quem enviou vê "Aguardando confirmação"/"Confirmada por N de T"; WS 8 e 65; o 403 com a mensagem do web (S25) ✔ efe73ab (sem build): o chip antes das reações (`btnConfirmacaoOutro`/`btnConfirmacaoPropria`, `telas/chat/confirmacao.rs`), com a caixa só marcada com a resposta (a mensagem relida), a dica de quem confirmou e de quem falta (texto, sem as fotos), os WS 8 e 65 pela releitura que já existia e o aviso "Não foi possível confirmar a leitura" com o texto do servidor
- [ ] **Teste:** pedir no desktop e confirmar no web muda a bolha do desktop 👤 com o web do outro lado; com o servidor falso, `tests/confirmacao_no_chat.rs` e `conversa-dados/tests/confirmacao.rs` (efe73ab, sem build)

### 7.20 Criar postagem (FC-522, ENV-26)
- [x] "+" › "Postagem" (só grupo), faixa "Postagem: as respostas ficam embaixo dela" com "Título (opcional)" (≤ 150) e "Não postar"; a próxima mensagem vira a postagem (K FC-522) ✔ a68c913 (sem build; faixa no chat.json, título no Controle; registro 2026-11-24-74)
- [ ] **Teste:** postagem criada no desktop aparece no web com respostas 👤 precisa do web e das contas de teste

### 7.21 Resumo da conversa por IA (FC-811, CON-14)
- [ ] "Resumir conversa" só com `recursos.ia` (4.12); períodos "Últimas 24 horas", "7 dias", "30 dias", "Últimas 400 mensagens"; `POST /conversa/resumo` e `GET /conversa/resumo?id=` a cada 2 s (K `core/data` `ia/ResumosRepositorio.kt`; K `feature/chat` `ResumoConversa.kt`; W `components/ResumoConversaModal.vue`)
- [ ] Assuntos, pendências e "Ver na conversa" (7.8); último resumo por conversa no banco local (S21), apagado no "Sair da conta" (W2; W `services/resumosSalvos.ts`)
- [ ] **Teste:** com um servidor de IA, resumir e ir à mensagem (a conferir: depende de servidor de IA)

### 7.22 Responder no privado (FC-512, ENV-07)
- [x] Só em grupo e em mensagem de outro: abre a direta (2.8) com a citação (K FC-512) ✔ 86b1b48 (sem build; registro `2026-11-24-75`): o item depois do "Responder", com `responder` e `encaminhar` (W `MensagemAcoes.vue`); a direta achada ou criada fora da tela, e o chat passa para ela com a faixa "Encaminhando de <remetente>" e o foco no campo; o envio vai com o `tipo: 2`, os conteúdos da original primeiro e o comentário depois, mesmo sem texto (`EnvioMensagens::responder_no_privado`, `telas/chat/privado.rs`); as permissões dos tipos copiados conferidas antes (S28)
- [ ] **Teste:** a citação chega na direta no web — os sem janela ✔ 86b1b48 (sem build: `app/rust/tests/responder_no_privado.rs`, 5 e as fotos; de unidade em `acoes.rs`, `privado.rs` e `envio.rs`); ⚠️ 👤 falta responder no privado no desktop e conferir no web, com as contas de teste

### 7.23 Detalhe do status (FC-513, MSG-09)
- [x] Dados do detalhe: `GET /mensagem/status/detalhe?id=` (aqui são **datas**) e o mapeamento: direta "Enviada/Recebida/Visualizada/Ouvida/Oculta/Aguardando"; grupo "Visualizada por (N)", "Recebida por (N)", "Aguardando (N)" (K `core/model` `Agendamento.kt`; W `components/DetalheStatusMensagem.vue`) ✔ 2a354c6 (sem build; registro `2026-11-24-75`): `conversa_modelo::detalhe_do_status` (`etapas_da_direta`, `secoes_do_grupo`, `hora_do_status`), `ConversaApi::status_detalhe` e `MensagensRepositorio::status_detalhe`
- [ ] *Hover* de 300 ms no ✓ (e clique) abre o painel do detalhe com os dados de cima (W `components/DetalheStatusMensagem.vue`, `MessageBubble.vue` `abrirStatus`; K `feature/chat` `StatusEAgendamento.kt`) (o ✓ fica nas linhas da `VirtualList`: o *hover* pelo interceptor `itcMensagens` da 7.2, e o painel num `Popover`)
- [ ] **Teste:** teste do mapeamento; *hover* abre o detalhe (teste sem janela) — o do mapeamento ✔ 2a354c6 (sem build: os portados do `AgendamentoTest.kt` em `detalhe_do_status.rs` e `crates/conversa-dados/tests/detalhe_do_status.rs`, 2); falta o do *hover*, com a tela

### 7.24 Agendar e cancelar agendada (FC-514, ENV-13, ENV-14, MSG-17)
- [x] "Agendar mensagem" (padrão amanhã 08:00; entre 5 min e 1 ano; `visivel_em` em ISO UTC); a agendada fica fora do chat até a hora (K `core/model` `Agendamento.kt`) ✔ db3bb12 (sem build) (`agendamento.rs` no modelo, `EnvioMensagens::agendar` e a janela `frmAgendar`)
- [x] Relógio com o número ao lado do microfone abre "Mensagens agendadas" com "Cancelar" (7.5) ✔ db3bb12 (sem build) (`btnAgendadas` no campo e a janela `frmAgendadas`)
- [ ] **Teste:** testes portados de `AgendamentoTest.kt`; a agendada sai na hora no web 👤 (os testes portados estão no db3bb12, sem build; a saída na hora no web pede o servidor de verdade e uma pessoa)

### 7.25 Encaminhada de encaminhada (FC-520, MSG-19)
- [x] Na citação aninhada, não repetir o que a citação de baixo já mostra (K FC-520) ✔ c98794a (`niveis_da_citacao` tira de cada nível a cópia do de baixo, e a bolha mostra embaixo só os próprios da mensagem)
- [x] **Teste:** teste portado ✔ c98794a (o da encaminhada de encaminhada do `ChatTest` e o da tela, em `tests/citacao_recursiva.rs`)

### 7.26 Pedir confirmação depois do envio (FC-525, ENV-27)
- [x] "Pedir confirmação de leitura" no menu (minha mensagem salva, não oculta, até 24 h); em grupo, o modal; `POST /mensagem/pedir-confirmacao`; erro "Não foi possível pedir a confirmação" (K FC-525) ✔ efe73ab (sem build): o item `btnPedirConfirmacao` depois do "Copiar" (`pode_pedir_confirmacao`, a permissão `confirmacao`, fora da direta com bot); a direta sem a lista; no grupo, por enquanto, todos os outros sem os bots (o "Todos" do modal; o modal é a linha de baixo); o aviso com o texto do servidor
- [ ] Em grupo, o modal "Quem precisa confirmar" antes do pedido (filtro pelo nome, "Todos (N)", um a um; W `components/ConfirmacaoLeituraModal.vue`; K `QuemPrecisaConfirmar`), o mesmo do "+" da 7.19 (linha nova em 2026-11-24, registro `2026-11-24-73`)
- [ ] **Teste:** pedir no desktop gera a atividade no web 👤 com o web do outro lado; com o servidor falso, o item e o pedido em `tests/confirmacao_no_chat.rs` (efe73ab, sem build)

### 7.27 Selecionar mensagens e pôr na pasta (FC-527, ENV-29)
- [x] "Selecionar" no menu (e clique direito na seleção, `d244fc8`); barra "N selecionadas" com "Pôr na pasta" e "×"; só ids > 0; `PUT /pasta/mensagens` (até 500) (W `composables/useSelecaoMensagens.ts`) ✔ bfecd33 (sem build) (o "Selecionar" do menu e o Ctrl + clique, só na direta; a barra é o frame `frmSelecaoNoChat` no alto das mensagens; o "Pôr na pasta" lista as pastas e usa o `PastasRepositorio::por`; o clique direito fora da bolha na selecionada abre o menu dela; o "×", o Esc e a pasta aberta limpam; o arraste do web fica para depois)
- [ ] **Teste:** três mensagens selecionadas aparecem na pasta no web 👤 com o servidor de verdade e o web (o `tests/selecionar_mensagens.rs` confere o `PUT` com as três no servidor falso, bfecd33)

### 7.28 Seletor de emojis como o do web (FC-418, ENV-03, ENV-17)
- [ ] Sem tons de pele, bandeiras nem FE0F sobrando (a reação não pode se dividir da do web); "Pesquisar emoji", categorias e "Recentes" (até 32) (W `composables/useEmojis.ts`; K `core/ui` `SeletorEmojis.kt`; K `core/model` `Emojis.kt`)
- [ ] Conferir a lista do `EmojiPicker` do Iron (IR-13) com a do web (`public/emojis/`)
- [ ] **Teste:** reagir com o mesmo emoji no web e no desktop soma no mesmo chip

### 7.29 Extras do campo (FC-515, ENV-02, ENV-09, ENV-10)
- [ ] Atalhos `:)` → 🙂 (fora de código) (W `utils/emojiAtalhos.ts`)
- [ ] Janela "Inserir código" (seletor de linguagens do web, Ctrl+Enter envia, Esc = Cancelar) (W `components/CodigoModal.vue`; K `feature/chat` `InserirCodigo.kt`)
- [ ] Voltar à 4.15 (FC-412) e ligar o "texto com mais de 10 linhas → Inserir código"
- [ ] **Teste:** testes portados de `emojiAtalhos.ts`

### 7.30 Sugestão de texto da IA (FC-523, ENV-25)
- [ ] `POST /ia/sugestao` depois de 600 ms parado, com ≥ 3 caracteres e o cursor no fim; Tab aceita (como o web no computador) (W `composables/useSugestaoIa.ts`; K `feature/chat` `SugestaoIa.kt`)
- [ ] Chave "Sugerir a continuação ao digitar" na Privacidade (a aba é do FC-804, Etapa 8) ⛔ até a 7.30: a sugestão ainda não existe; a aba Conta › Privacidade já existe (8.2, ✔ b762de6) e a chave entra nela
- [ ] **Teste:** com um servidor de IA, a sugestão aparece e o Tab aceita (a conferir: depende de servidor de IA)

### 7.31 Código como peça no campo (FC-526, ENV-28)
- [ ] "Inserir na mensagem" na janela de código (7.29): no campo simplificado, o bloco cercado entra como texto no cursor; no completo, a peça com prévia (IR-30) — conforme a decisão do FC-416
- [ ] **Teste:** o bloco chega no web como código

### 7.32 Tabelas CSV e TSV (FC-529, MSG-26)
- [ ] Porte de `tabelaCsv.ts` com os testes (K `core/model` `TabelaCsv.kt`)
- [ ] A tabela como terceiro visual do bloco de código ("Visualizar", rolagem horizontal, "Copiar" com os dados originais; `DataGrid` ou tabela do `Markdown`); colar tabela abre "Inserir código" já com a linguagem (7.29)
- [ ] **Teste:** testes portados de `TabelaCsvTest.kt`

### 7.33 Fecho da Etapa 7
- [ ] Segurança (FC-958, Q.2): permissão conferida no encaminhar (7.9); rascunhos e resumos apagados no "Sair da conta"; registrar no histórico
- [ ] Acessibilidade (FC-951, Q.3): 👤 menu de ações e reações pelo teclado (Shift+F10) e com o Narrador (alguém ouve)
- [ ] Testes (FC-950, Q.1): cobertura medida e registrada
- [ ] Doc 05: marcar o que a etapa entrega, com evidência
- [ ] **Teste:** entrega da F4 (doc 07 §7): menu (clique direito, botão de ações), reações, responder, encaminhar, ocultar, menções, figurinhas, código/Markdown, agendar, votação, rascunho, resumos; o script da 1.3 limpo

---
## Etapa 8 — Atividades, pesquisa, perfil e configurações (F7)

> Bloco J + a tela do FC-953 (registro) + a conferência completa do FC-951 (acessibilidade). Iron: IR-15, IR-29; IR-26 conferida por inteiro. A localização (FC-319, FC-528) é o "mapa" da F7.
> **Entrega (doc 07 §7):** atividades, pesquisa, perfil, configurações (inclusive Sistema e Acessos), mapa.
> **Ordem corrigida:** o FC-808 (Sistema e Acessos) vem antes do FC-813, que depende dele. O **Teste** do FC-817 depende do FC-900 (Etapa 9) e fica ⛔ até lá.
> **Segurança:** a senha nova só passa pela memória (nunca no registro); tokens de administração ("O token salvo nunca é mostrado.") e senhas do SIP nunca voltam à tela nem ao registro; termo da pesquisa destacado **escapando o texto** (W1); User-Agent próprio nos serviços públicos de mapa (S36).

### 8.1 Iron da etapa (IR-15, IR-29, IR-26)
- [ ] IR-15 no Iron (worktree `iron-conversa`, `iron-core` + `iron-platform-winit`): ler o claro/escuro do Windows (`AppsUseLightTheme`) e avisar na troca; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável
- [ ] IR-29 no Iron (worktree `iron-conversa`, `iron-controls-charts` `map.rs`): camada de linha (`polyline` em lat/lng, cor e espessura do tema), camada de imagens trocável (OSM/satélite, com as ruas por cima) e `fit_bounds`; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-26 no Iron (worktree `iron-conversa`, `iron-platform-winit` `access.rs`): conferir com o Narrador nomes, papéis e foco nos controles que o Conversa usa; corrigir o que faltar; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] Para cada IR sem commit autorizado, usar o contorno do doc 09 §2 (IR-15: escolha manual; IR-29: só os marcadores + "Abrir no Google Maps") e anotar no histórico
- [ ] **Teste:** 👤 IR-26 — login → conversa → mensagem → atender chamada com o Narrador e só o teclado (alguém ouve o Narrador)
- [ ] **Teste:** a bateria do Iron passa, sem falha nova em relação à linha de base

### 8.2 Configurações (FC-804, CFG-01)
- [x] Janela ou painel (Ctrl+,) com as abas do doc 07 §4, em menus com sub-abas como o web (`f351190`): Perfil / Aparência / Notificações e sons / Chamadas e dispositivos / Inicialização / Servidor / Privacidade / Sistema* / Acessos* / Ramal SIP / Registro do app / Sobre (* só com a permissão: 2.20); rótulos não selecionáveis (K `feature/config` `ConfiguracoesTela.kt`, `SubTela.kt`; W `components/ProfileSettingsModal.vue`) ✔ b762de6 (o `frmConfiguracoes` na seção Configurações da barra, também pelo Ctrl+,; os menus Conta (Perfil, Privacidade), Aparência (Tema), Notificações e sons, Chamadas e dispositivos (Qualidade, Sessão e periféricos, Ramal SIP), Inicialização, Servidor, Registro do app, Sobre e, em "Administração", Sistema e Pessoas (o "Acessos" do doc 07 é o "Pessoas › Usuários" do web); as sub-abas só com mais de uma; cada aba some sem a permissão dela, e a aberta que a perde volta ao Perfil; as abas sem linha feita com o lugar, o título e a descrição do web e o "Em desenvolvimento")
- [x] Ligar o que esperava esta tela: aba Servidor (1.13), aviso da regra D14 (2.17), Inicialização (5.7), "Limpar cache" (4.6), chave da sugestão da IA (7.30) e o texto da Privacidade (2.22) ✔ b762de6 (todas, menos a chave da IA, que fica ⛔ na linha da 7.30 até a sugestão existir)
- [x] **Teste:** teste sem janela abrindo cada aba; as com permissão somem sem ela ✔ b762de6 (`app/rust/tests/configuracoes.rs`: os 13 casos de menu e sub-aba pelo Ctrl+,, as permissões, a Inicialização com as chaves falsas e a aba Servidor; mais os 3 das regras no `telas::configuracoes`)

### 8.3 Tela "Registro do app" (FC-953, a parte P1)
- [x] Aba "Registro do app": últimas entradas, só avisos e erros, "Abrir pasta", "Copiar diagnóstico", apagar (K `feature/config` `RegistroTela.kt`) ✔ df2b937 (o `frmRegistroDoApp` na aba Registro do app das Configurações: as últimas entradas, a mais nova em cima, com a faixa do nível e a pilha do erro; "Desde" com o dia e o tamanho; "Só avisos e erros"; "Atualizar"; "Abrir pasta" pelo `LinkService` do Aylis; "Copiar diagnóstico" pelo `ClipboardService`; "Apagar o registro" com a confirmação perigosa; a leitura e o apagar fora da thread da tela)
- [x] "Copiar diagnóstico" passa pelo `Sigilo` (1.4): nada de token, senha nem conteúdo ✔ df2b937 (o app, o sistema sem o nome do computador, o servidor, o período e as últimas 300 entradas, da mais antiga à mais nova; cada entrada passa pelo `Sigilo` ao ser lida, e o texto inteiro de novo no fim)
- [x] **Teste:** teste sem janela da tela; o diagnóstico copiado de uma sessão com login e mensagens não tem token, senha nem conteúdo ✔ df2b937 (`app/rust/tests/registro_do_app.rs`, com o Explorer e a área de transferência falsos; `app/rust/tests/diagnostico_sem_segredos.rs`, num binário só dele, com o registro como assinante do processo, o login, as mensagens de uma conversa e linhas cruas plantadas; mais os 4 das regras)

### 8.4 Atividades (FC-800, ATV-01, ATV-02, ATV-04, ATV-05)
- [ ] `AtividadesRepositorio` (K `core/data` `atividades/AtividadesRepositorio.kt` + teste; K `core/model` `Atividades.kt`; W `stores/atividades.ts`): `GET /atividades?antes=&limite=30`; `GET /atividades/novas`; `POST /atividade/concluir`, `POST /atividades/reacoes-vistas`; tipo 5 (pedido de confirmação); WS 61
- [ ] Item "Atividades" da barra lateral (2.1) com contador (`99+`) de **pendentes** (S26); tela com os textos e selos do web; ir para a mensagem (7.8) (W `components/AtividadesPage.vue`)
- [ ] **Teste:** uma menção no web aparece em Atividades e some ao ler no chat

### 8.5 Pesquisa em todos os chats (FC-801, PES-02)
- [ ] `GET /pesquisar?texto=&conversa=<id|0>`; resultados agrupados; ir para a mensagem, inclusive em outra conversa (K `feature/pesquisa` `PesquisaViewModel.kt` + teste; W `components/PesquisaAvancada.vue`)
- [ ] Termo destacado **escapando o texto** (o web tem o W1; W `utils/destacarTermos.ts`)
- [ ] **Teste:** pesquisar um termo dentro de uma mensagem com `<img onerror>` mostra o texto literal

### 8.6 Pesquisa na conversa e destaque (FC-524, PES-01, MSG-06)
- [ ] Painel com "N resultados para “termo”"/"Nenhuma mensagem com “termo”", autor, quando e trecho destacado; ir à mensagem com a faixa de destaque (K `feature/chat` `PesquisaNaConversa.kt`)
- [ ] Incluir os chats das ligações feitas na conversa (selo "no chat da ligação"): **não filtrar por `conversa_id`** (o erro do Android)
- [ ] **Teste:** um termo escrito no chat de uma ligação aparece na pesquisa da conversa e abre a conversa certa

### 8.7 Perfil (FC-802, AUT-06, AUT-07, AUT-08)
- [x] `PerfilRepositorio` (K `core/data` `perfil/PerfilRepositorio.kt`; K `feature/config` `PerfilViewModel.kt` + teste): nome/e-mail por `PATCH /usuario {id, …}`, só as chaves que mudaram (2.20). A aba Conta › Perfil já existe nas Configurações, com o "Em desenvolvimento" (8.2, ✔ b762de6) ✔ 725b226 (registro `2026-11-22-64`; o código entrou no *wip* e431a82): `conversa-dados/src/perfil.rs`; o `frmPerfil` embutido na aba a cada vez que ela aparece, com o `PerfilViewModel` (`telas/configuracoes/perfil/`); só vai a chave que a pessoa pode mudar e mudou (pegadinha 76); a sessão guardada acompanha, pelo `SessaoRepositorio::atualizar`
- [x] Senha: `POST /alterar-senha {senha_atual, senha}`, mínimo 6; **nada dela no registro** e nada guardado ✔ 725b226 (as conferências e os textos do web, na ordem dele; a senha só no corpo do pedido; os campos limpam com a troca certa, e o form sai com a aba e com a seção; `perfil_registro.rs` e o `diagnostico_sem_segredos.rs` provam o registro e o diagnóstico sem ela)
- [x] Avatar: 256×256 JPEG 85% → upload (4.2) → `avatar_anexo_id` (W `utils/imageResize.ts`) ✔ 725b226 (a caixa do sistema pelo `OpenDialog` do Aylis; o `preparar_o_avatar` da foto do grupo; "Remover" manda o `null`; a foto da sessão vem pelos downloads)
- [ ] **Teste:** teste do *ViewModel*; trocar o avatar aparece no web — o teste do *ViewModel* ✔ 725b226 (`app/rust/tests/perfil.rs`, 6 sem janela e as fotos; `conversa-dados/tests/perfil.rs`, 7); 👤 o avatar no web, com o servidor de desenvolvimento e uma conta de teste (fica para o responsável). O caminho está testado com os *fakes*: o `PUT /anexo` do `avatar.jpg` e o `PATCH /usuario {id, avatar_anexo_id}`

### 8.8 Perfil de outro usuário (FC-803, AUT-10, AUT-11)
- [ ] Foto, nome, "E-mail", "Telefone" ("Não informado"), "Usuário desde" (2.28), "Ver anexos", "Ligar" (não para bot) (W `components/UserInfoModal.vue`; K `core/ui` `PerfilUsuario.kt`)
- [ ] **Teste:** abrir pelo avatar na direta

### 8.9 Permissões do Windows (FC-806, CFG-04, NOT-06)
- [ ] Estado do acesso a microfone, câmera e notificações (Privacidade do Windows; como ler o "Permitir que aplicativos da área de trabalho…": a conferir), com botões que abrem `ms-settings:privacy-microphone`, `ms-settings:privacy-webcam` e `ms-settings:notifications` (doc 03 §7.9; K `feature/config` `PermissoesTela.kt`)
- [ ] Aviso no momento do uso quando bloqueado (gravar, chamar, toast)
- [ ] **Teste:** com o microfone bloqueado no Windows, gravar mostra o aviso e o botão abre a página certa — bloquear e desbloquear o microfone é mudança no Windows: feito pelo responsável

### 8.10 Atalhos de teclado (FC-819, DSK-12)
- [ ] Ctrl+F (na conversa), Ctrl+Shift+F (todos), Ctrl+K/Ctrl+N (nova conversa), Ctrl+Shift+N (novo grupo), Alt+↑/↓ ou Ctrl+Tab (trocar de conversa), Ctrl+, (configurações), Esc (fechar), Ctrl+Shift+M (mudo na chamada) (doc 03 §7.1; K `core/model` `Atalhos.kt`). O Ctrl+, já abre as Configurações (8.2, ✔ b762de6)
- [ ] Tabela dos atalhos no "Sobre"
- [ ] **Teste:** teste sem janela de cada atalho

### 8.11 Sistema e Acessos (FC-808, CFG-07, CFG-08, AUT-09)
- [ ] Abas visíveis conforme `GET /usuario/permissoes` (2.20); `GET/PATCH /parametros`; `GET /permissoes`, `PUT/DELETE /permissao/usuario`; textos do web (K `feature/config` `SistemaTela.kt`, `AcessosTela.kt`; W `components/ConfiguracaoSistema.vue`). As abas Sistema e Pessoas › Usuários já existem nas Configurações, só para quem administra `parametros` e `permissoes`, com o "Em desenvolvimento" (8.2, ✔ b762de6)
- [ ] **Teste:** com a conta administradora de teste, as duas abas aparecem e salvam (copiar antes o que for mudado e restaurar depois)

### 8.12 Acessos com as permissões de uso (FC-813, CFG-08)
- [ ] As permissões de uso (`uso` no `GET /permissoes`) numa lista de pessoas que se abre, com os grupos e os nomes curtos do web (`localizacao` em "Enviar"; "Pessoas") (K `feature/config` `AcessosTela.kt` + `AcessosViewModelTest.kt`; W `components/ConfiguracaoAcessos.vue`)
- [ ] Espaço usado, "Usuário desde" e selo "Bot" na lista; as próprias marcadas ficam travadas (inclui o FC-816 do Android)
- [ ] **Teste:** tirar uma permissão de uma conta de teste no desktop vale no web (antes, copiar `permissao_usuario`; restaurar depois pelo `psql`)

### 8.13 Tema (FC-805, CFG-02, DSK-13)
- [x] Claro / escuro / seguir o Windows (IR-15; contorno: `AppsUseLightTheme` + `WM_SETTINGCHANGE`), em todas as janelas (K `core/model` `Aparencia.kt` + teste; W `composables/useTheme.ts`). A aba Aparência › Tema já existe nas Configurações, com a permissão `cores` e o "Em desenvolvimento" (8.2, ✔ b762de6) ✔ 66393b1 (registro `2026-11-22-65`): o seletor "Claro / Escuro / Seguir o Windows" na aba; a troca pelo `Ui::set_shared_theme` em todas as janelas de uma vez, e a que abre depois já nasce no tema; o escuro é o claro com as cores escuras da paleta (o `conversa-escuro.json` só com o cabeçalho; **IR-82**); a escolha nas preferências, para o computador; o "Seguir o Windows" lê o `AppsUseLightTheme` (só leitura) e escuta o `WM_SETTINGCHANGE` numa janela de cima invisível só com ele escolhido (`conversa-sistema/src/tema_do_windows.rs`; o falso no `conversa-testes`)
- [ ] **Teste:** teste do modelo; trocar o tema do Windows com o app aberto troca o app — a troca do tema do Windows é feita pelo responsável — o teste do modelo ✔ 66393b1 (`conversa-modelo` `aparencia.rs`, `conversa-dados/tests/aparencia.rs` e `app/rust/tests/tema.rs`, com o `TemaDoWindowsFalso`: o aviso troca o app e outra escolha para de escutar; a janela da escuta com o `WM_SETTINGCHANGE` mandado só a ela, em `conversa-sistema/tests/tema_do_windows.rs`); 👤 a troca do modo dos aplicativos do Windows com o app aberto (fica para o responsável). O caminho está testado com o falso

### 8.14 Qualidade das chamadas (FC-807, CFG-06, CHA-20)
- [ ] Modelo em `conversa-modelo` (K `core/model` `ConfigChamada.kt`; W `composables/useConfigChamada.ts`): redução de ruído, eco e ganho (ligados); áudio 32/64/128 kbps (estéreo na próxima chamada); câmera 360p/720p/1080p (720p) e 15/24/30 fps (24); banda Automático/0,5/3 Mbps; tela Nitidez (até 15 fps)/Fluidez (até 30 fps); "Restaurar padrão"
- [ ] Aba na tela de Configurações (K `feature/config` `QualidadeChamadas.kt`); valem na hora durante a chamada. A aba Chamadas e dispositivos › Qualidade já existe, com a permissão `config_chamadas` e o "Em desenvolvimento" (8.2, ✔ b762de6)
- [ ] **Teste:** teste do modelo; mudar o *bitrate* aparece no SDP (teste do `SdpOpus`, 6.5)

### 8.15 Anexos da conversa (FC-809, ANX-13)
- [ ] `GET /anexos?conversa=&direcao=&tipos=&antes=&limite=60`; filtros, grade, paginação (K `feature/chat` `AnexosDaConversaTela.kt` + testes; W `components/AnexosPage.vue`)
- [ ] Também no painel do grupo: voltar à 2.14 (a parte ⛔ "Anexos do grupo")
- [ ] **Teste:** testes portados; a grade bate com a do web (capturas dos dois)

### 8.16 Privacidade (FC-810, CFG-09)
- [x] "Aparecer offline", "Mostrar o visto por último", "Mostrar quando estou na conversa" (textos do web); `GET /usuario/privacidade`, `PATCH /usuario`; com "Aparecer offline", as outras desabilitadas (K `feature/config` `PrivacidadeTela.kt` + teste; W `components/ConfiguracaoPrivacidade.vue`). A aba Conta › Privacidade já existe, com o quadro "Status" da 2.22 (8.2, ✔ b762de6): as chaves entram nela ✔ f0cde1e (registro `2026-11-22-66`): as três chaves com a descrição do web no quadro "Status"; o `PATCH /usuario` só com a chave tocada (`PerfilRepositorio::alterar_privacidade`); a chave muda na hora e volta na recusa, com o erro do servidor; lida a cada vez que a aba aparece (`telas/configuracoes/privacidade/`); sem a permissão `privacidade`, as três travam com o aviso do web
- [ ] **Teste:** com "Aparecer offline", o web vê o desktop offline — a tela portada ✔ f0cde1e (`app/rust/tests/privacidade.rs`, 4 sem janela e as fotos: o "Aparecer offline" trava as outras e manda `{"id":7,"aparecer_offline":true}`; os da privacidade no `conversa-dados/tests/perfil.rs`); 👤 o web vendo o desktop offline, com o servidor de desenvolvimento e duas contas de teste (fica para o responsável). O caminho está testado com os *fakes*

### 8.17 Sistema › Inteligência artificial (FC-812, CFG-07)
- [ ] Endereço, modelo, token ("O token salvo nunca é mostrado."), "Testar conexão"; servidor de embeddings (endereço, token, "Testar embeddings") (W `components/ConfiguracaoSistema.vue`; S39)
- [ ] **Teste:** salvar e testar com a conta administradora; o token nunca volta na tela nem no registro

### 8.18 Administração de usuários, bots, ferramentas e conhecimento (FC-815, CFG-11…14)
- [ ] Os DTOs e as *fixtures* das rotas de administração: `PUT /usuario/novo`, bots (`/bots`, `/bot`, `/bot/ferramentas`, `/bot/conhecimento`, `/bot/permissoes`), conhecimento (`/conhecimento/*`) e ferramentas (`/ferramentas*`, `/ferramenta*`), com um teste de desserialização cada (a 1.10 trouxe os do Kotlin, que não tem estas telas)
- [ ] As telas do web (Usuários, Bots, Ferramentas, Conhecimento), com as mensagens do servidor (W `components/ConfiguracaoUsuarios.vue`, `ConfiguracaoBots.vue`, `ConfiguracaoFerramentas.vue`, `ConfiguracaoConhecimento.vue`; S29, S30)
- [ ] **Teste:** criar um usuário e um bot de teste pelo desktop (apagar depois)

### 8.19 Telefonia (SIP) de cada pessoa pelo administrador (FC-817, SIP-06)
- [ ] Os DTOs de `GET`/`PUT`/`DELETE /sip/usuario` (o administrador vê só `tem_senha`/`tem_senha_turn`; doc 01 §14), com *fixture* e teste de desserialização
- [ ] Com a permissão `sip`, a aba "Telefonia (SIP)" no painel da pessoa: ramal, senha, domínio, WebSocket, usuário de autenticação, nome de exibição, TURN do PABX, ativo; `GET`/`PUT`/`DELETE /sip/usuario` (W `components/ConfiguracaoSipUsuario.vue`)
- [ ] **As senhas nunca voltam** à tela (S40) nem vão ao registro
- [ ] **Teste:** configurar o ramal de uma conta de teste e vê-lo na aba Voip dela ⛔ a aba é o FC-900 (Etapa 9): fazer lá

### 8.20 Dispositivos (FC-818, CFG-03, DSK-30)
- [ ] "Sessão atual" (nome do computador, "Desktop", versão do Windows, "Windows"; os mesmos valores da 2.3). A aba Chamadas e dispositivos › Sessão e periféricos já existe, com o "Em desenvolvimento" (8.2, ✔ b762de6)
- [ ] Lista de microfones, saídas e câmeras com "Atualizar lista" e as etiquetas "Padrão"/"Comunicação"; **escolha** lembrada (melhoria em relação ao web), aplicada na chamada e na gravação (doc 03 §7.9)
- [ ] Voltar à 6.14 (FC-713) e ligar a escolha lembrada na chamada
- [ ] **Teste:** ⚠️ 👤 escolher outro microfone vale na próxima gravação e na próxima chamada (alguém fala e ouve)

### 8.21 Zoom da interface e formatos (FC-820, DSK-27, DSK-33)
- [ ] Ctrl+= / Ctrl+− / Ctrl+0 e Ctrl+roda sem mudar o tamanho da janela (escala do `Ui`: a conferir no Iron, doc 04 §3.2)
- [ ] Datas sempre em pt-BR fixo (3.8)
- [ ] **Teste:** zoom de 150% sobrevive a reabrir; a janela não muda de tamanho

### 8.22 Temas prontos e cores dos balões (FC-821, CFG-10)
- [ ] Os temas prontos do web e as cores próprias dos balões, pela troca de paleta em execução do Iron, sempre a partir dos tokens de `docs/design/cores.md` (W `utils/temasPredefinidos.ts`, `components/ConfiguracaoCores.vue`; doc 04 §3.2)
- [ ] **Teste:** trocar o tema pronto muda todas as janelas abertas

### 8.23 Localização na conversa (FC-319, MSG-25)
- [ ] Conteúdo tipo 9 (`{"pontos":[…],"rota"?,"distancia"?,"duracao"?}`) e as fórmulas de distância e tempo do web em `conversa-modelo` (K `core/model` `Localizacao.kt`, `ProjecaoMapa.kt`; W `utils/localizacao.ts`)
- [ ] Bolha com mapa (`MapView` do Iron, *tiles* do OSM com User-Agent do app e "© OpenStreetMap"; o trajeto como linha pela IR-29); abrir num mapa externo (K `feature/chat` `LocalizacaoNaConversa.kt`; W `components/BolhaLocalizacao.vue`; S36)
- [ ] Rótulo "Localização" nas prévias, citações e atividades (no lugar do marcador da 3.4)
- [ ] **Teste:** testes portados de `LocalizacaoTest.kt` e `LocalizacaoJsonTest.kt`; 👤 um trajeto do web aparece com a linha (alguém olha)

### 8.24 Enviar localização ou trajeto (FC-528, ENV-30)
- [ ] "+" › "Localização" (permissão de uso `localizacao`); Local ou Trajeto (K `feature/chat` `EnviarLocalizacao.kt` + teste)
- [ ] Busca de endereço (Nominatim), coordenadas digitadas, rota de carro (OSRM), com User-Agent próprio e cache (S36) (K `core/data` `mapas/MapasRepositorio.kt`; W `services/mapas.ts`)
- [ ] Posição do computador só se o Windows tiver (a conferir); JSON no formato que o servidor confere, sem `null` (S37)
- [ ] **Teste:** um trajeto mandado do desktop abre no web

### 8.25 Espaço usado (FC-423, ANX-17)
- [x] `GET /usuario/espaco` → "Armazenamento" no Perfil, com o texto do web (K `feature/config` `Armazenamento.kt`; S38) ✔ 725b226 (registro `2026-11-22-64`: o tamanho em negrito, como o `formatarTamanho` do web; lido de novo a cada vez que a aba aparece; o erro do web quando falha)
- [ ] **Teste:** o número bate com o do web 👤 com o servidor de desenvolvimento, o web e uma conta de teste (fica para o responsável). O caminho está testado com os *fakes* (725b226): o `GET /usuario/espaco` da *fixture* vira "**50.0 MB** usados…" (`app/rust/tests/perfil.rs`)

### 8.26 Anexos de todas as conversas (FC-424, ANX-13)
- [ ] `GET /anexos?conversa=0`, com o nome da conversa em cada item (o web tem a aba Anexos na barra) (W `components/AnexosPage.vue`)
- [ ] **Teste:** a lista mostra anexos de duas conversas diferentes

### 8.27 Fecho da Etapa 8
- [ ] Nenhuma seção da barra mostra mais o "Em desenvolvimento" (GER-06 é "não replicar"; a 2.1 usa a tela até a etapa de cada seção)
- [ ] Acessibilidade conferida por inteiro (FC-951, Q.3, e IR-26): 👤 as telas desta etapa com o Narrador e só pelo teclado (alguém ouve)
- [ ] Segurança (FC-958, Q.2): senha do perfil fora do registro (8.7); tokens e senhas de administração nunca voltam (8.17, 8.19); pesquisa escapada (8.5); diagnóstico sem segredos (8.3); registrar no histórico
- [ ] Testes (FC-950, Q.1): cobertura medida e registrada
- [ ] Doc 05: marcar o que a etapa entrega, com evidência
- [ ] **Teste:** entrega da F7 (doc 07 §7): atividades, pesquisa, perfil, configurações (inclusive Sistema e Acessos), mapa; o script da 1.3 limpo

---

## Etapa 9 — Extras e distribuição (F8)

> Bloco K, depois do corte (7.6). Iron: IR-23 (assinatura e atualização), IR-09, IR-10, IR-22, IR-05, IR-27.
> **Entrega (doc 07 §7):** janela de conversa separada, SIP, instalador assinado, atualização automática, Linux/macOS.
> **Segurança:** certificado de assinatura do responsável **fora do Git**; a atualização confere a assinatura e o *hash* antes de instalar; arquivo arrastado para fora com Mark-of-the-Web; no Linux e no macOS, só o token, no Secret Service ou no Keychain (nunca a senha).

### 9.1 Iron da etapa (IR-23 P2, IR-09, IR-10, IR-22, IR-05, IR-27)
- [ ] IR-23 (parte P2) no Iron (worktree `iron-conversa`, `iron-build`/`iron-tools`): assinatura Authenticode no `publish` (certificado do responsável) e atualização automática (verificar a versão publicada, baixar, validar a assinatura, reiniciar; o servidor não expõe a versão: S49); o mesmo AUMID no atalho do instalador; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico (fluxo "Iron"); ⛔ commit no Iron com a autorização do responsável
- [ ] IR-09 no Iron (worktree `iron-conversa`, `iron-media`): `rate` no `MediaPlayer` com *time-stretch* (tom preservado) — 1×, 1,5×, 2× e 3×, como o web e o FC-422; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-10 no Iron (worktree `iron-conversa`, `iron-markdown`): Mermaid (diagrama) nos blocos de código do `Markdown`; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-22 no Iron (worktree `iron-conversa`, `iron-controls-base` `Form`): `invoke(form, "hide" | "show" | "set_topmost" | "flash")` com nome no registro (opcional: hoje o FC-227 faz pelo Rust); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-05 no Iron (worktree `iron-conversa`, `iron-platform-winit`/`iron-controls-base`): IME com *preedit* no campo e `set_ime_cursor_area`; bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] IR-27 no Iron (worktree `iron-conversa`, `iron-platform-winit`): arrastar um anexo do app para o Explorer (`DoDragDrop` com `CF_HDROP`); bateria do Iron; registrar no `AJUSTES-PENDENTES.md` e no histórico; ⛔ commit no Iron com a autorização do responsável
- [ ] Para cada IR sem commit autorizado, usar o contorno do doc 09 §2 (IR-09: sem velocidade; IR-10: mostrar o código; IR-05: só o texto final; IR-27: "Salvar como…"; IR-23: manifesto pelo `build.rs`) e anotar no histórico
- [ ] **Teste:** a bateria do Iron passa, sem falha nova em relação à linha de base

### 9.2 Instalador (FC-909, DSK-18)
- [ ] `iron-tool publish --installer` por usuário, sem administrador (doc 07 D19; doc 04 §3.7)
- [ ] Atalho no Menu Iniciar com o mesmo AUMID; o protocolo `conversa://` (5.8) e a inicialização com o Windows ligada por padrão (5.7)
- [ ] O binário da libwebrtc (ou o *bootstrapper* do WebView2 na reserva do ADR 0004)
- [ ] Desinstalação limpa (dados do usuário só se ele pedir)
- [ ] Voltar à 4.6 (FC-956) e fazer o **Teste** "o app instalado não escreve em `Program Files`"
- [ ] **Teste:** ⚠️ instalar numa conta sem administrador, abrir pelo Menu Iniciar, receber um toast com o nome certo e desinstalar sem sobras em `Program Files` — a conta sem administrador é do responsável (outra conta do Windows)

### 9.3 Versão e assinatura de código (FC-906, DSK-20)
- [ ] Versão automática no exe e no instalador
- [ ] Assinatura Authenticode no `publish` com o certificado do responsável, **fora do Git** ⛔ o certificado é do responsável
- [ ] **Teste:** `Get-AuthenticodeSignature` válido no exe e no instalador ⛔ com o certificado

### 9.4 Atualização automática (FC-905, DSK-19)
- [ ] Procurar a versão nova pelas *releases* do GitHub (proposta do doc 08 S49, como o `publicar.ps1` do Android: K `publicar.ps1`, `docs/desenvolvimento/versoes-e-release.md`)
- [ ] Baixar, **conferir a assinatura e o *hash***, reiniciar
- [ ] **Teste:** uma versão de teste publicada atualiza um app instalado ⛔ publicar uma *release* só com a autorização do responsável

### 9.5 Avisos de terceiros (FC-907, DSK-32)
- [ ] Lista das licenças dos crates e binários (libwebrtc BSD-3, crates da LiveKit Apache-2.0, figurinhas Noto CC BY 4.0, OpenStreetMap…), gerada a partir do `Cargo.lock` (ferramenta a escolher), no "Sobre" e no instalador (doc 07 D19); com o `LICENSE.md` inteiro do binário da libwebrtc (FFmpeg LGPL, OpenH264 e os outros 24: condição da exceção do ADR 0004)
- [ ] Os pacotes de ícones que o "Gerar código" grava em `app/assets/icons/` (o Fluent, MIT, desde a 2.6, com o cabeçalho da licença no `fluent.txt`) nos avisos de terceiros
- [ ] Antes do primeiro instalador publicado: rever as patentes do H.264 (OpenH264 compilado do código, sem a licença de patentes da Cisco) e a libwebrtc própria sem H.264 (ADR 0004)
- [ ] **Teste:** toda dependência do `cargo deny list` aparece no "Sobre"

### 9.6 Janela de conversa separada (FC-903, CON-10, DSK-16)
- [ ] "Abrir em nova janela" no menu (2.12) e no *hover* da lista: um form por conversa, reaproveitado se já aberto, 900×700 centrado na principal, posição lembrada (doc 03 §7.5; W `chat-popup.ts`, `components/ChatPopup.vue`)
- [ ] **Mesmo processo, mesmo socket e mesmo banco** (sem som nem toast em dobro); "conversa aberta e focada" considera qualquer janela (2.16, 3.10, 5.3; E4 para o 63)
- [ ] Chamadas pela principal; botões do cabeçalho funcionando (encaminhados à principal) ou escondidos — não copiar a falha do web
- [ ] **Teste:** ⚠️ com a conversa aberta na janela separada e focada, uma mensagem nela não gera toast; um só socket no servidor

### 9.7 Ramal SIP, só leitura (FC-900, SIP-01)
- [ ] `GET /sip`: o ramal, o estado do registro e "Reconectar", como a aba Voip do web (W `components/ConfiguracaoVoip.vue`); as rotas `PUT`/`PATCH /sip` não existem mais; item "Ramal" na barra lateral (2.1) e aba "Ramal SIP" (8.2; o lugar já existe em Chamadas e dispositivos, com a permissão `telefonia`: ✔ b762de6)
- [ ] Voltar à 8.19 (FC-817) e fazer o **Teste** que esperava esta aba
- [ ] **Teste:** o ramal configurado pelo administrador aparece

### 9.8 Velocidade do áudio (FC-422, ANX-18)
- [ ] Botão 1x → 1,5x → 2x → 3x, a mesma para todos os áudios, guardada no aparelho; tom preservado (IR-09)
- [ ] **Teste:** a velocidade sobrevive a reabrir; 👤 voz sem tom de esquilo (alguém ouve)

### 9.9 Mermaid (FC-511, ANX-08)
- [ ] Diagrama nos blocos `mermaid` (IR-10; contorno: mostrar o código) (K `feature/chat` `DiagramaMermaid.kt`; W `composables/useMermaid.ts`)
- [ ] **Teste:** um diagrama do web aparece desenhado (captura pelo `ui_snapshot`)

### 9.10 Jump List (FC-908, DSK-28)
- [ ] "Nova conversa" e "Sair do Conversa" no menu do ícone da barra de tarefas (`Taskbar` do Iron; doc 04 §3.5)
- [ ] **Teste:** 👤 clicar em "Nova conversa" na Jump List abre a seção (alguém clica)

### 9.11 Telefonia SIP (FC-901, SIP-02…05)
- [ ] Protótipo antes (E9: SIP sobre WSS como o `sip.js` do web, ou WebView2 com `sip.js`; mídia pela mesma libwebrtc das chamadas; licença permissiva, nada de GPL ligado: D19); registrar a escolha num ADR ⛔ a escolha da pilha é decisão do responsável (E9)
- [ ] Mídia pelo STUN/TURN **do PABX** (`turn_server`, `turn_user`, `turn_password` do `GET /sip`); destino com o número ou o endereço SIP (W `stores/sip.ts`)
- [ ] Discador pequeno no topo, arrastável (288 px) (doc 03 §7.7; W `components/SipDialerModal.vue`)
- [ ] **Teste:** ⚠️ ligar para um ramal de teste ⛔ depende de um PABX de teste (a conferir)

### 9.12 Cores personalizadas (FC-904, CFG-05)
- [ ] Editar cores por grupo e tema, gravadas localmente, sobre os tokens de `cores.md`; "Restaurar" (W `composables/useCoresPersonalizadas.ts`)
- [ ] **Teste:** uma cor mudada vale em todas as janelas

### 9.13 IME com composição (FC-911)
- [ ] Composição no campo e posição da janela do IME (IR-05; doc 04 R9)
- [ ] **Teste:** digitar em japonês pelo IME do Windows mostra a composição no campo — instalar o IME japonês é mudança no Windows: feito pelo responsável

### 9.14 Arrastar um anexo para o Explorer (FC-912)
- [ ] Arrastar do chat para uma pasta copia o arquivo do cache, com Mark-of-the-Web (IR-27; mesma regra da 4.10)
- [ ] **Teste:** 👤 o arquivo aparece na pasta com o `Zone.Identifier` (alguém arrasta; conferir com `Get-Item -Stream`)

### 9.15 Linux e macOS (FC-910)
- [ ] Implementar as *traits* de `conversa-sistema` no Linux (logind/D-Bus para a regra D14; autostart; protocolo) (doc 07 D4; doc 08 §2.2 item 3)
- [ ] `conversa-sessao` no Linux com o Secret Service, **só o token**
- [ ] O mesmo no macOS (`NSWorkspace`, Keychain) e conferir o Iron lá (o macOS nunca rodou: doc 04 §1, R8) ⛔ precisa de uma máquina macOS
- [ ] **Teste:** o fluxo login → conversa → mensagem num Linux ⛔ a conferir a máquina de teste

### 9.16 Fecho da Etapa 9
- [ ] Segurança (FC-958, Q.2): certificado fora do Git (9.3); atualização confere assinatura e *hash* (9.4); Mark-of-the-Web no arrastar (9.14); senhas do SIP nunca voltam; registrar no histórico
- [ ] Acessibilidade (FC-951, Q.3): 👤 a janela separada e o discador com o Narrador (alguém ouve)
- [ ] Doc 05: marcar o que a etapa entrega, com evidência
- [ ] **Teste:** entrega da F8 (doc 07 §7): janela de conversa separada, SIP, instalador assinado, atualização automática, Linux/macOS (as partes ⛔ registradas com o motivo); o script da 1.3 limpo

---
## Qualidade (junto, ao longo de tudo)

> Bloco L. Os itens com lugar certo estão nas etapas: FC-953 (registro) na 1.4 e na 8.3; FC-956 (dados locais) na 4.6; FC-955 (matriz de chamadas) na 6.34. Os contínuos ficam aqui e são conferidos no fecho de cada etapa.

### Q.1 Testes (FC-950)
- [x] Escolher a ferramenta de cobertura (a fila deixa "a escolher") e registrar a escolha no histórico ✔ 8ef014d: a instrumentação do rustc com o `llvm-profdata`/`llvm-cov` do LLVM 23 já instalado (`ferramentas/cobertura.ps1`), sem instalar nada; o `cargo-llvm-cov` só com a autorização do responsável (registro `2026-11-10-08`)
- [ ] Unitários de DTOs, mapeadores, parsers (WS, datas, código, menções, classificação), regras de domínio, `RealtimeClient`, `SyncManager`, fila de envio, sessão, validação de identificador e máquina de estados da chamada — os testes do Kotlin portados como especificação, cada etapa com os seus (Etapa 1 ✔ 8ef014d: 13 arquivos, registro `2026-11-10-08`; Etapa 2 ✔ 51b9974: 14 dos 15 arquivos, registro `2026-11-13-15`)
- [ ] Telas principais com teste sem janela (`app()` do Iron) e captura pelo `ui_snapshot` (IR-28)
- [ ] Medir a cobertura no fecho de cada etapa (meta ≥ 70% no núcleo e no gerenciador de chamadas) e registrar no histórico (Etapa 1 ✔ 8ef014d: 92,5% das linhas do núcleo; Etapa 2 ✔ 51b9974: 93,9%; Etapa 3 ✔ d6d6ea9: 94,3%, com 93,0% das regiões, registro `2026-11-15-11`; Etapa 4 ✔ 0ff64b9: 93,0%, com 91,9% das regiões, registro `2026-11-15-36`; Etapa 5 ✔ 589929a: 93,5%, com 92,4% das regiões, registro `2026-11-15-48`)
- [ ] **Teste:** `cargo test --workspace` limpo a cada commit; a cobertura medida a cada fase (F0 ✔ 8ef014d; F1 ✔ 51b9974; F2 ✔ d6d6ea9; F3 ✔ 0ff64b9; F5 ✔ 589929a)

### Q.2 Segurança (FC-958)
- [ ] Lista de conferência por fase, no histórico: nada de token, senha ou conteúdo no registro (teste do FC-953, 1.4); identificador validado (FC-403, 4.5); Mark-of-the-Web (FC-407, 4.10); validação de certificado sempre ligada (FC-106, 1.7); só o token, com DPAPI, e nunca a senha (FC-111, 1.12); vídeo e tela só por ação explícita (testes do gerenciador: nenhuma captura sem o comando, 6.18 e 6.31); DLLs (a da libwebrtc, se houver) carregadas por caminho completo (F0 ✔ 8ef014d, registro `2026-11-10-08`; F1 ✔ 51b9974, registro `2026-11-13-15`, com a correção `f2e71ab`; F2 ✔ 4b2ac41, registro `2026-11-15-07`, com a geração na medida do áudio da junção ✔ d6d6ea9, registro `2026-11-15-11`)
- [ ] `cargo deny check` (licenças e avisos de segurança) no fecho de cada etapa (Etapa 1 ✔ 8ef014d; Etapa 2 ✔ 51b9974; Etapa 3 ✔ d6d6ea9, na `iron` juntada, registro `2026-11-15-11`; Etapa 4 ✔ 166465f, no `verificar.ps1` do registro `2026-11-15-35`; Etapa 5 ✔ a1eda36, no do registro `2026-11-15-40`)
- [ ] **Teste:** lista de conferência de cada fase registrada no histórico, com os testes que a provam (F0 ✔ 8ef014d; F1 ✔ 51b9974; F2 ✔ 4b2ac41; F3 ✔ 166465f, registro `2026-11-15-35`; F5 ✔ a1eda36, registro `2026-11-15-40`)

### Q.3 Acessibilidade (FC-951, DSK-22)
- [ ] Em cada tela que nascer (desde a Etapa 3; as da Etapa 8 como P1): componentes focáveis, Tab/Shift+Tab, foco visível, nome acessível em todo ícone, contraste AA
- [ ] 👤 Conferência com o Narrador no fecho de cada etapa (alguém ouve o Narrador)
- [ ] **Teste:** 👤 login → conversa → mensagem → atender chamada só pelo teclado e lido pelo Narrador (critério 8 do doc 07 §8), antes do corte (7.6); conferência completa com a IR-26 na 8.27

### Q.4 Matriz de testes manuais do desktop (FC-957)
- [x] Criar `docs/testes/desktop.md`: Windows 10 e 11; 100/125/150/200%; vários monitores; suspender e bloquear (regra D14 com o celular); servidor fora; troca de rede; instalação limpa; Explorer reiniciado; duas instâncias ✔ 8952ebc — 15 linhas (as quatro escalas e o "parado há 10 min" separados), cada uma com o critério do doc 07 §8, a linha do TODO e o teste automático que já cobre a lógica; as colunas de data, quem e resultado vazias (registro `2026-11-15-38`)
- [ ] ⚠️ 👤 Preencher com data e resultado, com o responsável (Windows 10, escalas, monitores, suspender, bloquear e o celular dependem dele), a partir da Etapa 5 — a matriz está pronta para isso (8952ebc), com o "Como preencher" no fim dela
- [ ] Linha "instalação limpa" ⛔ o instalador é o FC-909 (Etapa 9), mas a matriz deve estar preenchida antes do corte (7.6): até lá, registrar como pendente — registrada como pendente na linha 13 da matriz (8952ebc); fica `[ ]` até o instalador
- [ ] **Teste:** matriz preenchida antes do corte (critérios 4, 5 e 7 do doc 07 §8)

### Q.5 Consumo com o app parado (FC-959)
- [x] Conferir, a partir da Etapa 5: nada de temporizador rodando com a janela escondida (diretriz "parado não gasta" do Iron), animações e figurinhas paradas fora da tela, *polling* só o da regra D14 ✔ 8952ebc — a tabela no registro `2026-11-15-38`: escondida, a gravação pausa e o aviso de gravando para, o `tmrPdf` e o `tmrVideo` param (o vídeo pausa), a câmera ao vivo fecha e o relógio da recarga espera a volta (`telas/janela_escondida.rs`; 6 testes, 15 de 15 provocações); ficam o `tmrNaoPerturbe` com o modo ligado, o *polling* da D14 e o `tmrAudio` com o áudio que a pessoa mandou tocar; o resto é passageiro (o digitando, as rodas de carregando) ou justificado (o vencimento do token, o *ping* dentro da D14); a figurinha ainda é só o marcador (a animada da Etapa 7 entra com a mesma regra); o que o Aylis anima e pinta no form escondido é a IR-68
- [ ] Medir 8 h na bandeja com amostras de `Get-Process` (CPU e memória) registradas — combinar o horário com o responsável (o computador fica 8 h ligado com o app) — 👤; de preferência com alguém digitando na conversa aberta durante a medida (a IR-68)
- [ ] **Teste:** 8 h na bandeja com CPU média perto de 0% e memória estável, registrado no histórico

---

## Dependências do servidor (Bloco M) — ⛔

> Pedidos na 0.9, na ordem do doc 08 §5 (S2/S18 e S13 primeiro); abrir *issues* no `conversa` ⛔ depende de aprovação do responsável. Cada linha fica ⛔ até o servidor resolver; quando resolver, rever os FCs da linha e tirar o contorno. Sem efeito no desktop: S1 (o desktop não usa push), S6, S23 e S24 (só Android).

- [ ] **S2 + S18** (bloqueia) — FC-609, FC-112, FC-215 — enquanto isso: regra D14 (2.17) e presença pelo 63 (2.16); quando resolver: **remover a regra D14** ⛔ depende do servidor
- [ ] **S13** (bloqueia) — FC-111, FC-202 — enquanto isso: só o token; aviso ~15 min antes do `exp`; login de novo ao vencer (um por dia; a senha nunca é guardada) ⛔ depende do servidor
- [ ] **S4** 🔒 — FC-403, FC-703, FC-902 — enquanto isso: defesa em profundidade; tela só por ação explícita ⛔ depende do servidor
- [ ] **S45** 🔒 — FC-403, FC-400 — enquanto isso: `^[0-9a-f]{64}$` e SHA-256 conferido ⛔ depende do servidor
- [ ] **S22** 🔒 — FC-215 — enquanto isso: mandar só a conversa aberta (o servidor não confere) ⛔ depende do servidor
- [ ] **S28** 🔒 — FC-814, FC-506, FC-902 — enquanto isso: conferir no cliente o que o servidor deixa passar ⛔ depende do servidor
- [ ] **S43** (atrapalha forte) — FC-205, FC-605, FC-309 — enquanto isso: recarregar `/conversas` ao focar e a cada ~2 min; apagar toasts das conversas zeradas ⛔ depende do servidor — 🆕 o contorno dos toasts ✔ f5c95ea (5.5: o toast da conversa zerada sai no recarregar da lista)
- [ ] **S44** — FC-706, FC-710 — enquanto isso: toque de 45 s e nada de recusar com o usuário longe (E1) ⛔ depende do servidor
- [ ] **S3, S47** — FC-113, FC-603 — enquanto isso: WS 2 como gatilho com *debounce*; toast chaveado por `mensagem_id` ⛔ depende do servidor
- [ ] **S48** — FC-703, FC-709, FC-729 — enquanto isso: publicar só depois do próprio `entrar` (ou só o áudio, mudo, na pré-conexão); parar no 54 com o meu id ⛔ depende do servidor
- [ ] **S17** — FC-316, FC-204 — enquanto isso: o FC-316 (3.12) ⛔ depende do servidor
- [ ] **S11** — FC-705, FC-712 — enquanto isso: `tipo` como o web; sair no 55 se ninguém mais "Entrou" ⛔ depende do servidor
- [ ] **S12** — FC-108 — enquanto isso: *fixtures* reais e revisão semanal do contrato ⛔ depende do servidor
- [ ] **S14** — FC-200 — enquanto isso: "aguarde"; nunca relogar em laço ⛔ depende do servidor
- [ ] **S7** — FC-203, FC-109 — enquanto isso: "E-mail já cadastrado" pelo texto do 500 ⛔ depende do servidor
- [ ] **S8** — FC-210, FC-211 — enquanto isso: aviso de falha parcial ⛔ depende do servidor
- [ ] **S9** — FC-308 — enquanto isso: uma chamada por mensagem ⛔ depende do servidor
- [ ] **S41** — FC-702 — enquanto isso: oferta 1 s depois do primeiro candidato do TURN ⛔ depende do servidor
- [ ] **S27** — FC-221, FC-309, FC-521 — enquanto isso: bot fora da confirmação e da chamada ⛔ depende do servidor
- [ ] **S10** — FC-105, FC-419 — enquanto isso: `GET /recursos` ⛔ depende do servidor
- [ ] **S49** (indiferente) — FC-905 — enquanto isso: *releases* do GitHub ⛔ depende do servidor
- [ ] **S46** (indiferente) — FC-112 — enquanto isso: *ping* próprio de 20 s ⛔ depende do servidor
- [ ] **S16** — FC-204 — enquanto isso: prévia montada no cliente ⛔ depende do servidor
- [ ] **S15** (indiferente) — FC-212 — enquanto isso: "Sair do grupo" com o próprio vínculo ⛔ depende do servidor
- [ ] **S19** — FC-217 — enquanto isso: mandar só anexo próprio e concluído ⛔ depende do servidor
- [ ] **S20** (raro) — FC-725 — enquanto isso: abrir o `conversa_id` que vier; avisar no 403 ⛔ depende do servidor
- [ ] **S21, S42** — FC-811, FC-225 — enquanto isso: guardar no banco local; ignoradas no cliente ⛔ depende do servidor
- [ ] **S25** — FC-521 — enquanto isso: mensagens do servidor ⛔ depende do servidor
- [ ] **S26** (indiferente) — FC-800 — enquanto isso: `pendente` ⛔ depende do servidor
- [ ] **S29, S30, S39** 🔒 (indiferente) — FC-812, FC-815 — enquanto isso: telas de administração como o web ⛔ depende do servidor
- [ ] **S31, S32, S33** — FC-223, FC-318 — enquanto isso: reler a pasta inteira no WS 67 ⛔ depende do servidor
- [ ] **S34** — FC-222 — enquanto isso: reler contatos de novo depois de alguns segundos (a conferir) ⛔ depende do servidor
- [ ] **S35** (indiferente) — FC-813 — enquanto isso: o app nasce depois da junção ⛔ depende do servidor
- [ ] **S36** 🔒, **S37** — FC-319, FC-528 — enquanto isso: User-Agent próprio e cache; JSON sem `null` ⛔ depende do servidor
- [ ] **S38** (indiferente) — FC-423 — enquanto isso: mostrar como o servidor manda ⛔ depende do servidor
- [ ] **S40** 🔒 — FC-817 — enquanto isso: senhas nunca voltam à tela ⛔ depende do servidor
- [ ] **S5** (indiferente) — FC-417, FC-509 — enquanto isso: pacote embutido ⛔ depende do servidor

---

## Revisão periódica (semanal)
- [ ] Marcar o que foi feito neste TODO (com o commit) e conferir que nenhuma linha de uma etapa posterior foi feita antes da sua vez
- [ ] Servidor: `git -C ../conversa fetch` e `git -C ../conversa log HEAD..origin/main --oneline` (só ler); se mudou o contrato → docs 01/02, DTOs e *fixtures* (1.10) e o OpenAPI
- [ ] Doc 08: o que o servidor resolveu libera itens ⛔ (seção "Dependências do servidor"; ex.: S2/S18 → remover a regra D14 da 2.17; S13 → rever a 2.4)
- [ ] Web: `git -C ../conversa-web fetch` e `git -C ../conversa-web log HEAD..origin/main --oneline` → funcionalidade nova entra aqui e no doc 03; conferir W1–W5
- [ ] Kotlin: `git -C ../conversa-android-kotlin fetch` e `git -C ../conversa-android-kotlin log reescrita..origin/reescrita --oneline` → regra ou teste novo que o desktop deve portar entra aqui
- [ ] Matriz de paridade (doc 05): atualizar com o que mudou no web, no Kotlin e aqui, com evidência por item ✅
- [ ] Iron (hoje Aylis): `git -C C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa log --oneline aylis-conversa..main` (só ler); trazer da `main` para a `iron-conversa` **de propósito**, nunca sozinho: rodar a bateria do Iron e os testes do app, registrar no histórico (fluxo "Iron") e no doc 09 ⛔ o commit da junção na `iron-conversa` só com a autorização do responsável
- [ ] Doc 09: IR-nn pronta, contorno que pode sair, IR nova que apareceu
- [ ] Fila (doc 06): conferir que todo FC dela está neste TODO (`grep -o '^- \[ \] \*\*FC-[0-9]\{3\}'` na fila × `grep -o 'FC-[0-9]\{3\}'` aqui, comparados com `comm`)
- [ ] Disco: conferir o espaço livre no C: antes de builds longos e parar abaixo de ~1 GB; `cargo clean` no fim de sessões longas (no projeto e na `iron-conversa`); nunca apagar nada fora do projeto

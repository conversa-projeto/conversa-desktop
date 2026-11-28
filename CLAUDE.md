# CLAUDE.md — conversa-desktop

Instruções para quem trabalha neste repositório, pessoas ou agentes de IA. Leia antes de qualquer alteração.

## O projeto

- Cliente **desktop** do Conversa, em **Rust** com a interface no framework **Aylis** (até 2026-11-12, **Iron**: o mesmo framework, com outro nome; [ADR 0005](docs/adr/0005-iron-virou-aylis.md)), **Windows primeiro** (Linux e macOS depois, pelo mesmo código). Os repositórios irmãos:
  - `../conversa`: servidor Bun + Elysia + Postgres + MinIO + MediaMTX + coturn;
  - `../conversa-web`: cliente web Vue, a **referência de comportamento**;
  - `../conversa-android-kotlin` (branch `reescrita`): o app Android, a **segunda referência** e o **modelo de arquitetura** (os crates daqui espelham os módulos de lá);
  - `C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa`: a worktree do Aylis usada por este app (ver "Aylis").
- **Situação (2026-11-08):** a auditoria de novembro (`docs/auditoria-2026-11/`) trocou a base Delphi FMX por Rust + Iron ([ADR 0003](docs/adr/0003-rust-iron.md), direção aceita pelo responsável em 2026-11-08). O trabalho segue o `TODO.md`, na branch `iron`. O Delphi fica **congelado**, só para consulta: a nova base Delphi em `delphi/` (desde 2026-11-09; o estado original na tag `delphi-nova-base-final`; ver `delphi/LEIA.md`) e o app de abril em `legado/` (branch `legado/abril-2026`, tag `legado-v1-final`). **Nenhum código Delphi entra na nova base.**
- **Referências, nesta ordem:** web → Kotlin → contrato do servidor (doc 01). O Delphi só para ver como algo de Windows foi feito.

## Onde está cada coisa

| O quê | Onde |
|---|---|
| Visão geral, decisão e índice da auditoria | `docs/auditoria-2026-11/00-LEIAME.md` |
| **Contrato do servidor (fonte da verdade)**: rotas, WebSocket, push, anexos, chamadas, pegadinhas (inclusive as de cliente desktop sempre conectado, marcadas com 🖥️) | `docs/auditoria-2026-11/01-contrato-servidor-atual.md` |
| O que mudou no servidor, no web e no Kotlin desde a auditoria do FMX | `docs/auditoria-2026-11/02-mudancas-desde-a-auditoria-fmx.md` |
| Funcionalidades do web (IDs AUT/CON/MSG/ENV/ANX/…) e comportamentos de desktop (§7) | `docs/auditoria-2026-11/03-inventario-web.md` |
| O que o Iron (hoje Aylis) tem e o que falta para o Conversa | `docs/auditoria-2026-11/04-auditoria-iron.md` |
| Paridade web × Kotlin × desktop e requisitos de desktop (DSK-xx) | `docs/auditoria-2026-11/05-matriz-paridade.md` |
| Fila de trabalho (FC-xxx) | `docs/auditoria-2026-11/06-fila-de-correcoes.md` |
| **Arquitetura da nova base** (crates, threads, tempo real, chamadas, fases) | `docs/auditoria-2026-11/07-plano-nova-base.md` |
| Pendências do servidor (S1–S49) e achados no web (W1–W5) | `docs/auditoria-2026-11/08-pendencias-servidor.md` |
| **Pendências do Aylis (IR-01–IR-37 do tempo do Iron; IR-38 em diante, do Aylis)** e regras para mexer no Aylis | `docs/auditoria-2026-11/09-pendencias-iron.md` |
| Relatórios de varredura do Iron com as evidências | `docs/auditoria-2026-11/apoio/` |
| **Passo a passo do trabalho** | `TODO.md` |
| **Histórico de alterações** | `docs/historico/indice.md` + `docs/historico/*.md` |
| Decisões de arquitetura | `docs/adr/NNNN-*.md` (0001/0002 são da base Delphi, substituídos pelos 0003/0004; o 0005 é a troca do Iron pelo Aylis) |
| Cores (este app é a fonte das cores do projeto) | `docs/design/cores.md` |
| Servidor de desenvolvimento, certificado, contas de teste | `docs/desenvolvimento/servidor-de-dev.md` |
| Contrato publicado pelo servidor (OpenAPI) | `docs/contrato/openapi.json` |
| Auditoria de outubro (base Delphi; **substituída**, só histórico) | `docs/auditoria-2026-10/` |
| Documentação antiga do app de abril (não usar como referência) | `docs/legado/` |
| Nova base Delphi congelada (só consulta; fora do build) | `delphi/` (`delphi/LEIA.md`) |

## Regra obrigatória: histórico de alterações

**Toda alteração** gera um registro em `docs/historico/`, **no mesmo commit da alteração**. Vale para código, documentação, configuração, build, dependências, mudanças no Aylis e decisões.

1. **Arquivo de detalhe:** `docs/historico/AAAA-MM-DD-NN-assunto-curto.md`.
   - `NN` é a sequência do dia (01, 02, …); o assunto vai em kebab-case, sem acentos.
   - Use o modelo `docs/historico/_modelo.md`: fluxo, tipo, itens (FC/TODO/IDs/IR/S), branch, commits, contexto, o que foi feito (com arquivos), como foi verificado, decisões e pendências.
2. **Índice:** acrescente **uma linha** em `docs/historico/indice.md`, **na seção do fluxo** correspondente, em ordem cronológica (mais recente embaixo). Formato:
   `- AAAA-MM-DD · [Título](AAAA-MM-DD-NN-assunto.md) — resumo de uma linha`
   - Se a alteração toca mais de um fluxo, registre no fluxo principal e cite os outros no detalhe. Fluxo novo → seção nova no índice.
3. **Commit:** depois de commitar, preencha o hash no campo **Commits** do detalhe (pode ir no commit seguinte).
4. **Mudou o servidor, o web ou o Kotlin?** Registre no fluxo "Sincronização com servidor e web" e atualize os docs afetados (01, 02, 03, 05, 06, 08, `TODO.md`), marcando o que mudou com 🆕 e o commit de origem.
5. **Mudou o Aylis (na `aylis-conversa`)?** Registre no fluxo "Aylis (antes Iron)", com o commit da worktree, e atualize o doc 09.

## Como trabalhar com o `TODO.md`

- Siga a ordem das etapas. Cada linha é uma ação pequena; ao concluir, marque `[x]` e anote o commit (`✔ abc1234`) **assim que terminar o item** (não só no fim da seção).
- Só passe de seção depois de marcar as linhas **Teste:**.
- Ao fazer algo que não está no TODO, inclua a linha no lugar certo (e registre no histórico).
- Itens bloqueados: deixe `[ ]` e acrescente `⛔ motivo` na mesma linha.
- Toda semana: atualize a matriz de paridade (doc 05) e confira se o servidor, o web e o Kotlin mudaram:
  - `git -C ../conversa fetch && git -C ../conversa log HEAD..origin/main --oneline`
  - o mesmo para `../conversa-web` e para `../conversa-android-kotlin` (branch `reescrita`).

## Git

- **Não** misture alterações: commite só os arquivos do assunto (`git commit -- <arquivos>` quando houver outras alterações preparadas). Ex.: o `legado/Conversa.dproj` aparece modificado só por fim de linha; não entra em commit nenhum.
- **Remotos:** `origin` = `github.com/conversa-projeto/conversa-desktop` (privado, criado em 2026-11-09; branch padrão `iron`); `fmx` = `conversa-windows-fmx` (a base Delphi, só leitura: nada daqui vai para lá).
- **Commits:** sem esperar confirmação do responsável (2026-11-15), sempre por assunto e com o registro no histórico. O **push da `iron`** para o `origin` está autorizado a cada commit (desde 2026-11-10).
- Operações destrutivas (apagar branch, `stash drop`, reescrever histórico, apagar arquivos locais não versionados) e o push para outros remotos **só com autorização** do responsável.
- Mensagens no imperativo/descritivas em português ("Corrige …", "Adiciona …"); prefixos `feat:`, `fix:`, `chore:`, `docs:` aceitos.

## Build e testes

- **Rust estável** com o alvo `x86_64-pc-windows-msvc` (versão fixada no `rust-toolchain.toml` a partir da Etapa 0; o Aylis pede 1.88, edição 2024). Nesta máquina: Rust 1.99.0.
- Na raiz do *workspace*:
  - **tudo de uma vez:** `powershell -NoProfile -ExecutionPolicy Bypass -File ferramentas\verificar.ps1` roda a formatação, o *clippy*, a checagem de produção sem `unwrap`/`expect`/`panic` (o *clippy* só nas bibliotecas e nos executáveis), os testes e o `cargo deny`, e sai com 1 se algum falhar (`-Parar` para no primeiro erro)
  - `cargo build` / `cargo build --release`
  - `cargo test --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo fmt --check` (**sem** `--all`: o `--all` inclui as dependências por caminho e passaria pelo Aylis)
  - depois de mexer num form ou num handler: `aylis-tool generate app/Conversa.aylisproj` (ou "Gerar código" na IDE), para o `app/code-sync.json` acompanhar o código, e então `cargo fmt -p conversa`, porque o gerador reescreve o `app/rust/generated/` fora do estilo do `rustfmt`. O `aylis-tool` instalado (`%LOCALAPPDATA%\Programs\aylis\aylis-tool.exe`) serve enquanto for da mesma versão da `aylis-conversa`; senão, o compilado dela (README, "Como compilar")
  - `cargo deny check` (licenças: nada de GPL/LGPL ligado ao app; a **única exceção** aceita é o que vem dentro do binário da libwebrtc da LiveKit, o FFmpeg (LGPL, decodificador H.264) e o OpenH264, que o `cargo deny` não enxerga: decisão de 2026-11-09, ADR 0004 e registro `2026-11-09-10`; o `LICENSE.md` do binário vai nos avisos de terceiros, TODO 9.5)
  - o app com o canal da IDE do Aylis: `aylis-tool run app/Conversa.aylisproj` (feature `dev`); instalador: `aylis-tool publish app/Conversa.aylisproj --installer`.
- **Disco:** o C: já chegou a menos de 1 GB. Conferir o espaço antes de builds longos e **parar abaixo de ~1 GB**; o `target/` passa de 1,4 GB (a libwebrtc soma mais). `cargo clean` no fim de uma sessão longa. Nunca apagar nada fora do projeto.
- Perfil de desenvolvimento copiado do Aylis (dependências com `opt-level = 2`), senão a tela não acompanha o monitor no debug.

## Aylis (antes Iron)

- Em 2026-11-12 o Iron passou a se chamar **Aylis** (`github.com/e-rust/aylis`), com histórico novo; as pastas `iron` e `iron-conversa` saíram da máquina. O app foi migrado em 2026-11-13 ([ADR 0005](docs/adr/0005-iron-virou-aylis.md), registro `2026-11-13-01`).
- **Máquina atual (desde 2026-11-25):** o usuário `daniel-araujo`; o clone do Aylis em `C:\Users\daniel-araujo\GIT\e-rust\aylis`. Na máquina antiga (`C:\Users\danie\Desktop\GIT\...`) ficou o commit `f71de57` da `aylis-conversa`, que se perdeu: as IRs dele foram refeitas (registro `2026-11-26-01`). **Commits da `aylis-conversa` não saem da máquina** (o push é do autor do Aylis): a perda pode se repetir, então a IR nova vai também descrita no registro, com os testes.
- O app depende do Aylis **pelo caminho** da worktree `C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa` (branch `aylis-conversa`, criada do `e231c750`, **0.12.0**, em 2026-11-25), pela junção `app/.aylis/sdk`, com `default-features = false` e só as *features* usadas. O `"sdk": ".aylis/sdk"` do `.aylisproj` faz o gerador escrever esse caminho e **não trocar a junção**.
- **Nunca** mexer na árvore principal do Aylis (`C:\Users\daniel-araujo\GIT\e-rust\aylis`): outras sessões trabalham lá.
- **Compilar ou testar o Aylis numa worktree:** com um `CARGO_TARGET_DIR` próprio (`%USERPROFILE%\.aylis\target-conversa`). As worktrees desta máquina dividem o `%USERPROFILE%\.aylis\target`, e cópias da mesma árvore trocam os artefatos entre si (erro falso e teste que passa sem a mudança; registro `2026-11-26-01`).
- **O MCP do Aylis** (`aylis-tool mcp`; no Claude Code, registrado no escopo do usuário e no `.mcp.json` deste repositório): abrir o projeto com `open_project` (`app\Conversa.aylisproj`) e passar `project` em toda chamada. **Com o projeto aberto na IDE, não gravar os arquivos de `app/` (forms, temas, traduções, `.aylisproj`, handlers) com as ferramentas de arquivo**: pelas ferramentas do MCP (a IDE guarda o que está aberto e perderia a mudança). A IDE instalada é a 0.12.0 pura: o designer não carrega os forms com as propriedades das IRs da `aylis-conversa`.
- **Builds só quando necessários** (pedido do responsável, 2026-11-26): para ver uma tela, a renderização interna do Aylis, sem janela (os testes de foto `--ignored`, com o `CONVERSA_FOTOS`, ou o `aylis::headless`); compilar e rodar a bateria inteira para testar no fim.
- O que faltar no Aylis é uma pendência **IR-nn** (doc 09) e é feita **na worktree**, seguindo o `CLAUDE.md` do Aylis: texto em pt-BR e nomes em inglês; núcleo sem sistema operacional; toda operação com nome no registro; classe nova completa (registro, `CLASSES`, catálogo, traduções, exemplo, docs, teste); a bateria "antes do commit" do Aylis (`cargo test --workspace --exclude aylis-platform-winit`, `giant_screen`, `wasm32`, `cargo ndk`). Detalhe: doc 09 §1.
- **Commit na `aylis-conversa` sem esperar confirmação** (decisão do responsável, 2026-11-15, registro `2026-11-15-60`): IR pronta e a bateria "antes do commit" passando, faz o commit lá. **Push e junção na `main` do Aylis, só pelo autor do Aylis.** Registrar no `docs/ajustes-pendentes.md` da worktree e no histórico daqui (fluxo "Aylis (antes Iron)").
- Atualizar o Aylis do app = trazer commits da `main` do Aylis para a `aylis-conversa` de propósito, rodar os testes do app e registrar.

## Convenções

- **Idioma:** português do Brasil em código de domínio (tipos, funções, campos, como no Kotlin), textos de UI, commits e documentação. Nomes do Rust/serde/Aylis e das bibliotecas ficam como são; campos de DTO com os nomes do JSON do servidor.
- **Contrato:** nunca deduza formatos do código legado. Consulte o doc 01 e, em caso de dúvida, o código do servidor (`../conversa/src`) e o web (`../conversa-web/src`).
- **Segurança:**
  - nunca desligar a validação de certificado (`rustls` com as raízes do sistema). **Exceção pela fixação** (decisão do responsável, 2026-11-28, registro `2026-11-28-60`): quando o sistema recusa, o `crates/conversa-rede/src/certificado_local.rs` fixa a impressão SHA-256 do certificado folha por host. Na rede local (`localhost`, IPs privados, `.local`/`.lan`/`.test`/`.home.arpa`), sozinho na primeira conexão (autoridade desconhecida ou nome que não bate); nos outros hosts, só a autoridade desconhecida e só com o "Confiar" da pessoa na tela do servidor. Outra impressão depois recusa; vencido, revogado e o resto recusam como sempre. É o único verificador próprio do *workspace* (o teste `certificado_sempre_validado` confere);
  - nunca registrar em log token, senha ou conteúdo de mensagem (redação no `conversa-registro`);
  - nunca guardar a senha do usuário, nem em texto nem com cifra reversível; só o token, com DPAPI (ADR 0003);
  - validar todo identificador vindo do servidor antes de usá-lo como caminho de arquivo;
  - vídeo e tela **nunca** são enviados sem ação explícita do usuário.
- **Arquitetura:** os crates e as regras de dependência do doc 07 §2. Só o `app/` depende do Aylis (o `conversa-midia` e o `conversa-webrtc` podem usar o `aylis-media`). Nada de estado global mutável.
- **Uma pasta por tela no app** (2026-11-10, o mesmo jeito do console do Tabernáculo; registro `2026-11-10-10`):
  - `app/forms/<tela>/*.json`: o form da tela e os frames dela. Na raiz fica só a casca (`principal.json`), e os forms dos componentes base ficam em `forms/componentes/`;
  - `app/rust/src/forms/<tela>/<form>.rs`: só o `Data` e os handlers. O Aylis exige esse lugar: um arquivo por form, na mesma pasta e com o nome do `.json` (o gerador do Aylis move o arquivo quando o `.json` muda de pasta);
  - `app/rust/src/telas/<tela>/mod.rs`: as regras e o ViewModel;
  - `app/rust/src/telas/<tela>/ligacao.rs`: o que mexe nos componentes do form;
  - o comum das telas fica em `telas/` (`ponte`, `estado`) e em `componentes/`;
  - o "Novo form" da IDE cria o `.json` na raiz de `forms/`. Com o projeto fechado na IDE, mova-o para a pasta da tela (`git mv`) e acerte o `file` dele no `.aylisproj`.
- **Visual no form:** a tela inteira fica no JSON do form, com as classes do Aylis, os estilos do tema do projeto (`app/themes/`) e os nomes da paleta. O código só decide. Uma classe com `paint` próprio ou `ui.create` só em último caso, com o motivo no registro (decisão do responsável, 2026-11-10).
- **Threads:** o `Ui` do Aylis não é `Send`. Rede e disco no runtime do `tokio` (thread própria); a volta à tela é **sempre** por `Poster::post_to`. Nenhum handler de tela espera rede (teste: `app/rust/tests/servidor_lento.rs`, com o `ServidorLento` do `conversa-testes`). Sem `unwrap()`/`expect()`/`panic!` em código de produção fora de invariantes comentadas, marcadas com `#[allow(clippy::expect_used, reason = "invariante: …")]` (o `verificar.ps1` recusa o resto; o `conversa-testes` é código de teste e fica de fora).
- **Textos de UI:** em `app/locales/pt-BR.json`; quando existir no web, use o mesmo texto (doc 03 §6), acentuado.
- **Cores:** só as de `docs/design/cores.md`, pela paleta do projeto Aylis; nada de cor solta nos forms nem no código.
- **Testes:** DTOs, mapeadores, regras de domínio, `RealtimeClient`, `SyncManager`, fila de envio, sessão e a máquina de estados da chamada sempre com teste; telas principais com teste sem janela (`app()` do Aylis). *Fixtures* JSON em `testes/fixtures/`: exemplos do doc 01 ou respostas do servidor de desenvolvimento com as contas de teste, **higienizadas** (sem token, assinatura de URL nem credencial).
- **Datas:** o servidor manda ISO-8601 UTC com `Z`; converter para o fuso local só na tela; formatos pt-BR fixos.
- **Testes que parecem ação real** (chamada que toca, notificação, mensagem para outra conta): avisar o responsável antes.

## Armadilhas já encontradas (não repetir)

- O `curl` do Windows (Schannel) recusa o certificado do mkcert pela checagem de revogação: use `curl --ssl-no-revoke` (a validação continua ligada). Conferir o mesmo no verificador do `rustls` (protótipo P2).
- O Bash desta máquina come a barra invertida em *heredoc*, `sed` e `printf`: texto com `\` vai pelo editor de arquivos, não pelo shell.
- O `Cargo.toml` gerado pelo Aylis avisa que a IDE reescreve a linha do `aylis` e o bloco `aylis:render` a cada "Gerar código": conferir que o caminho continua `../.aylis/sdk`.
- A junção `app/.aylis/sdk` (até a `aylis-conversa`) fica dentro da pasta do *workspace*: sem o `exclude = ["app/.aylis"]` do `Cargo.toml` da raiz, o cargo toma os crates do Aylis por membros, e `cargo test --workspace` rodaria os testes do Aylis (que só rodam com mudança no Aylis). Conferir com `cargo metadata --no-deps` se aparecer crate `aylis-*` entre os membros.
- No tempo do Iron, o "Gerar código" da IDE **instalada** trocava a junção `app/.iron/sdk` para o SDK da instalação (registros `2026-11-09-17` e `2026-11-10-03`). No Aylis, o `"sdk": ".aylis/sdk"` do `.aylisproj` evita isso: com a chave vazia (ou `local`), o gerador volta a refazer a junção até a instalação. Se acontecer, conferir com `dir /AL app\.aylis` e refazer com `rmdir app\.aylis\sdk` (só a junção) e `mklink /J app\.aylis\sdk C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa`.
- **O Iron sumiu da máquina em 2026-11-12** (virou o Aylis, com histórico novo): a junção quebrada dá "no matching package named `iron` found". A migração está no registro `2026-11-13-01`.
- **`LNK1201` ao ligar um crate qualquer** (o `link.exe` não consegue escrever o `.pdb`): é um `.pdb` de 0 byte deixado por um link interrompido (o `rust-analyzer` da IDE compila no mesmo `target/`). Apagar só aquele `.pdb` em `target\debug\deps` e compilar de novo.
- Variáveis antigas do *docker compose* no shell sobrepõem o `.env` do servidor (`docs/desenvolvimento/servidor-de-dev.md`).
- **"`linker link.exe not found`"** no PowerShell (no Bash, "`link: missing operand`", o `link` do Git) e o `ring` sem o `stddef.h` = **falta o Windows SDK**, não o Visual Studio. O Build Tools 18 só traz o compilador; o SDK fica em `C:\Program Files (x86)\Windows Kits\10` (o `KitsRoot10` em `HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots`). Em 2026-11-10 ele estava em `C:\Embarcadero\` (do RAD Studio), a pasta foi apagada e foi reinstalado no lugar padrão (registro `2026-11-10-01`).
- **Uma linha some do `RegistroCapturado`** (o teste passa sozinho e falha às vezes com os outros): o `tracing` guarda, por ponto de registro, se alguém ouve, e um teste sem captura em outra thread pode marcar o ponto como "ninguém ouve" bem na hora em que a captura começa. Os testes do registro ficam num binário só deles, cada um começando pela captura (`crates/conversa-rede/tests/registro.rs`; registro `2026-11-10-02`).
- **Provocação desfeita com a data antiga:** restaurar o arquivo de uma cópia que guarda a data (`Copy-Item`, `cp -p`) deixa o fonte mais velho que o build, e o cargo segue com o binário **provocado**. Depois de restaurar, atualizar a data (`(Get-Item x).LastWriteTime = Get-Date`, `touch`) e conferir com o `cmp`/hash.

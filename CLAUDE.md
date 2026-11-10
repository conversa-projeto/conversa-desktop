# CLAUDE.md — conversa-desktop

Instruções para quem trabalha neste repositório, pessoas ou agentes de IA. Leia antes de qualquer alteração.

## O projeto

- Cliente **desktop** do Conversa, em **Rust** com a interface no framework **Iron**, **Windows primeiro** (Linux e macOS depois, pelo mesmo código). Os repositórios irmãos:
  - `../conversa`: servidor Bun + Elysia + Postgres + MinIO + MediaMTX + coturn;
  - `../conversa-web`: cliente web Vue, a **referência de comportamento**;
  - `../conversa-android-kotlin` (branch `reescrita`): o app Android, a **segunda referência** e o **modelo de arquitetura** (os crates daqui espelham os módulos de lá);
  - `C:\Users\danie\Desktop\GIT\iron-conversa`: a worktree do Iron usada por este app (ver "Iron").
- **Situação (2026-11-08):** a auditoria de novembro (`docs/auditoria-2026-11/`) trocou a base Delphi FMX por Rust + Iron ([ADR 0003](docs/adr/0003-rust-iron.md), direção aceita pelo responsável em 2026-11-08). O trabalho segue o `TODO.md`, na branch `iron`. O Delphi fica **congelado**, só para consulta: a nova base Delphi em `delphi/` (desde 2026-11-09; o estado original na tag `delphi-nova-base-final`; ver `delphi/LEIA.md`) e o app de abril em `legado/` (branch `legado/abril-2026`, tag `legado-v1-final`). **Nenhum código Delphi entra na nova base.**
- **Referências, nesta ordem:** web → Kotlin → contrato do servidor (doc 01). O Delphi só para ver como algo de Windows foi feito.

## Onde está cada coisa

| O quê | Onde |
|---|---|
| Visão geral, decisão e índice da auditoria | `docs/auditoria-2026-11/00-LEIAME.md` |
| **Contrato do servidor (fonte da verdade)**: rotas, WebSocket, push, anexos, chamadas, pegadinhas (inclusive as de cliente desktop sempre conectado, marcadas com 🖥️) | `docs/auditoria-2026-11/01-contrato-servidor-atual.md` |
| O que mudou no servidor, no web e no Kotlin desde a auditoria do FMX | `docs/auditoria-2026-11/02-mudancas-desde-a-auditoria-fmx.md` |
| Funcionalidades do web (IDs AUT/CON/MSG/ENV/ANX/…) e comportamentos de desktop (§7) | `docs/auditoria-2026-11/03-inventario-web.md` |
| O que o Iron tem e o que falta para o Conversa | `docs/auditoria-2026-11/04-auditoria-iron.md` |
| Paridade web × Kotlin × desktop e requisitos de desktop (DSK-xx) | `docs/auditoria-2026-11/05-matriz-paridade.md` |
| Fila de trabalho (FC-xxx) | `docs/auditoria-2026-11/06-fila-de-correcoes.md` |
| **Arquitetura da nova base** (crates, threads, tempo real, chamadas, fases) | `docs/auditoria-2026-11/07-plano-nova-base.md` |
| Pendências do servidor (S1–S49) e achados no web (W1–W5) | `docs/auditoria-2026-11/08-pendencias-servidor.md` |
| **Pendências do Iron (IR-01–IR-32)** e regras para mexer no Iron | `docs/auditoria-2026-11/09-pendencias-iron.md` |
| Relatórios de varredura do Iron com as evidências | `docs/auditoria-2026-11/apoio/` |
| **Passo a passo do trabalho** | `TODO.md` |
| **Histórico de alterações** | `docs/historico/indice.md` + `docs/historico/*.md` |
| Decisões de arquitetura | `docs/adr/NNNN-*.md` (0001/0002 são da base Delphi, substituídos pelos 0003/0004) |
| Cores (este app é a fonte das cores do projeto) | `docs/design/cores.md` |
| Servidor de desenvolvimento, certificado, contas de teste | `docs/desenvolvimento/servidor-de-dev.md` |
| Contrato publicado pelo servidor (OpenAPI) | `docs/contrato/openapi.json` |
| Auditoria de outubro (base Delphi; **substituída**, só histórico) | `docs/auditoria-2026-10/` |
| Documentação antiga do app de abril (não usar como referência) | `docs/legado/` |
| Nova base Delphi congelada (só consulta; fora do build) | `delphi/` (`delphi/LEIA.md`) |

## Regra obrigatória: histórico de alterações

**Toda alteração** gera um registro em `docs/historico/`, **no mesmo commit da alteração**. Vale para código, documentação, configuração, build, dependências, mudanças no Iron e decisões.

1. **Arquivo de detalhe:** `docs/historico/AAAA-MM-DD-NN-assunto-curto.md`.
   - `NN` é a sequência do dia (01, 02, …); o assunto vai em kebab-case, sem acentos.
   - Use o modelo `docs/historico/_modelo.md`: fluxo, tipo, itens (FC/TODO/IDs/IR/S), branch, commits, contexto, o que foi feito (com arquivos), como foi verificado, decisões e pendências.
2. **Índice:** acrescente **uma linha** em `docs/historico/indice.md`, **na seção do fluxo** correspondente, em ordem cronológica (mais recente embaixo). Formato:
   `- AAAA-MM-DD · [Título](AAAA-MM-DD-NN-assunto.md) — resumo de uma linha`
   - Se a alteração toca mais de um fluxo, registre no fluxo principal e cite os outros no detalhe. Fluxo novo → seção nova no índice.
3. **Commit:** depois de commitar, preencha o hash no campo **Commits** do detalhe (pode ir no commit seguinte).
4. **Mudou o servidor, o web ou o Kotlin?** Registre no fluxo "Sincronização com servidor e web" e atualize os docs afetados (01, 02, 03, 05, 06, 08, `TODO.md`), marcando o que mudou com 🆕 e o commit de origem.
5. **Mudou o Iron (na `iron-conversa`)?** Registre no fluxo "Iron", com o commit da worktree, e atualize o doc 09.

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
- **Push** e operações destrutivas (apagar branch, `stash drop`, reescrever histórico, apagar arquivos locais não versionados) **só com autorização** do responsável.
- Mensagens no imperativo/descritivas em português ("Corrige …", "Adiciona …"); prefixos `feat:`, `fix:`, `chore:`, `docs:` aceitos.

## Build e testes

- **Rust estável** com o alvo `x86_64-pc-windows-msvc` (versão fixada no `rust-toolchain.toml` a partir da Etapa 0; o Iron pede 1.88, edição 2024). Nesta máquina: Rust 1.99.0.
- Na raiz do *workspace*:
  - **tudo de uma vez:** `powershell -NoProfile -ExecutionPolicy Bypass -File ferramentas\verificar.ps1` roda a formatação, o *clippy*, a checagem de produção sem `unwrap`/`expect`/`panic` (o *clippy* só nas bibliotecas e nos executáveis), os testes e o `cargo deny`, e sai com 1 se algum falhar (`-Parar` para no primeiro erro)
  - `cargo build` / `cargo build --release`
  - `cargo test --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo fmt --check` (**sem** `--all`: o `--all` inclui as dependências por caminho e passaria pelo Iron)
  - depois de mexer num form ou num handler: `iron-tool generate app/Conversa.ironproj` (ou "Gerar código" na IDE), para o `app/code-sync.json` acompanhar o código, e então `cargo fmt`, porque o gerador reescreve o `app/rust/generated/mod.rs` fora do estilo do `rustfmt`. O `iron-tool` é o da `iron-conversa` (`target\release\iron-tool.exe` dela; README, "Como compilar")
  - `cargo deny check` (licenças: nada de GPL/LGPL ligado ao app; a **única exceção** aceita é o que vem dentro do binário da libwebrtc da LiveKit, o FFmpeg (LGPL, decodificador H.264) e o OpenH264, que o `cargo deny` não enxerga: decisão de 2026-11-09, ADR 0004 e registro `2026-11-09-10`; o `LICENSE.md` do binário vai nos avisos de terceiros, TODO 9.5)
  - o app com o canal da IDE do Iron: `iron-tool run app/Conversa.ironproj` (feature `dev`); instalador: `iron-tool publish app/Conversa.ironproj --installer` (`iron-conversa/crates/iron-tools/src/main.rs:5-6, 355`).
- **Disco:** o C: já chegou a menos de 1 GB. Conferir o espaço antes de builds longos e **parar abaixo de ~1 GB**; o `target/` passa de 1,4 GB (a libwebrtc soma mais). `cargo clean` no fim de uma sessão longa. Nunca apagar nada fora do projeto.
- Perfil de desenvolvimento copiado do Iron (dependências com `opt-level = 2`), senão a tela não acompanha o monitor no debug.

## Iron

- O app depende do Iron **pelo caminho** da worktree `C:\Users\danie\Desktop\GIT\iron-conversa` (branch `iron-conversa`, criada do `db6f961`), com `default-features = false` e só as *features* usadas.
- **Nunca** mexer na árvore principal do Iron (`C:\Users\danie\Desktop\GIT\iron`): outras sessões trabalham lá.
- O que faltar no Iron é uma pendência **IR-nn** (doc 09) e é feita **na worktree**, seguindo o `CLAUDE.md` do Iron: texto em pt-BR e nomes em inglês; núcleo sem sistema operacional; toda operação com nome no registro; classe nova completa (registro, `CLASSES`, catálogo, traduções, exemplo, docs, teste); a bateria "antes do commit" do Iron (`cargo test --workspace --exclude iron-platform-winit`, `giant_screen`, `wasm32`, `cargo ndk`). Detalhe: doc 09 §1.
- **Commit na `iron-conversa` só com a autorização do responsável; push e junção na `main` do Iron, só pelo autor do Iron.** Registrar no `AJUSTES-PENDENTES.md` da worktree e no histórico daqui (fluxo "Iron").
- Atualizar o Iron do app = trazer commits da `main` do Iron para a `iron-conversa` de propósito, rodar os testes do app e registrar.

## Convenções

- **Idioma:** português do Brasil em código de domínio (tipos, funções, campos, como no Kotlin), textos de UI, commits e documentação. Nomes do Rust/serde/Iron e das bibliotecas ficam como são; campos de DTO com os nomes do JSON do servidor.
- **Contrato:** nunca deduza formatos do código legado. Consulte o doc 01 e, em caso de dúvida, o código do servidor (`../conversa/src`) e o web (`../conversa-web/src`).
- **Segurança:**
  - nunca desligar a validação de certificado (no desenvolvimento, a CA do mkcert instalada no repositório do usuário; `rustls` com as raízes do sistema);
  - nunca registrar em log token, senha ou conteúdo de mensagem (redação no `conversa-registro`);
  - nunca guardar a senha do usuário, nem em texto nem com cifra reversível; só o token, com DPAPI (ADR 0003);
  - validar todo identificador vindo do servidor antes de usá-lo como caminho de arquivo;
  - vídeo e tela **nunca** são enviados sem ação explícita do usuário.
- **Arquitetura:** os crates e as regras de dependência do doc 07 §2. Só o `app/` depende do Iron (o `conversa-midia` e o `conversa-webrtc` podem usar o `iron-media`). Nada de estado global mutável.
- **Uma pasta por tela no app** (2026-11-10, o mesmo jeito do console do Tabernáculo; registro `2026-11-10-10`):
  - `app/forms/<tela>/*.json`: o form da tela e os frames dela. Na raiz fica só a casca (`principal.json`), e os forms dos componentes base ficam em `forms/componentes/`;
  - `app/rust/src/forms/<form>.rs`: só o `Data` e os handlers. O Iron exige esse lugar: um arquivo por form, com o nome do `.json`. Por isso o nome do `.json` não se repete entre as pastas;
  - `app/rust/src/telas/<tela>/mod.rs`: as regras e o ViewModel;
  - `app/rust/src/telas/<tela>/ligacao.rs`: o que mexe nos componentes do form;
  - o comum das telas fica em `telas/` (`ponte`, `estado`) e em `componentes/`;
  - o "Novo form" da IDE cria o `.json` na raiz de `forms/`. Com o projeto fechado na IDE, mova-o para a pasta da tela (`git mv`) e acerte o `file` dele no `.ironproj`.
- **Visual no form:** a tela inteira fica no JSON do form, com as classes do Iron, os estilos do tema do projeto (`app/themes/`) e os nomes da paleta. O código só decide. Uma classe com `paint` próprio ou `ui.create` só em último caso, com o motivo no registro (decisão do responsável, 2026-11-10).
- **Threads:** o `Ui` do Iron não é `Send`. Rede e disco no runtime do `tokio` (thread própria); a volta à tela é **sempre** por `Poster::post_to`. Nenhum handler de tela espera rede (teste: `app/rust/tests/servidor_lento.rs`, com o `ServidorLento` do `conversa-testes`). Sem `unwrap()`/`expect()`/`panic!` em código de produção fora de invariantes comentadas, marcadas com `#[allow(clippy::expect_used, reason = "invariante: …")]` (o `verificar.ps1` recusa o resto; o `conversa-testes` é código de teste e fica de fora).
- **Textos de UI:** em `app/locales/pt-BR.json`; quando existir no web, use o mesmo texto (doc 03 §6), acentuado.
- **Cores:** só as de `docs/design/cores.md`, pela paleta do projeto Iron; nada de cor solta nos forms nem no código.
- **Testes:** DTOs, mapeadores, regras de domínio, `RealtimeClient`, `SyncManager`, fila de envio, sessão e a máquina de estados da chamada sempre com teste; telas principais com teste sem janela (`app()` do Iron). *Fixtures* JSON em `testes/fixtures/`: exemplos do doc 01 ou respostas do servidor de desenvolvimento com as contas de teste, **higienizadas** (sem token, assinatura de URL nem credencial).
- **Datas:** o servidor manda ISO-8601 UTC com `Z`; converter para o fuso local só na tela; formatos pt-BR fixos.
- **Testes que parecem ação real** (chamada que toca, notificação, mensagem para outra conta): avisar o responsável antes.

## Armadilhas já encontradas (não repetir)

- O `curl` do Windows (Schannel) recusa o certificado do mkcert pela checagem de revogação: use `curl --ssl-no-revoke` (a validação continua ligada). Conferir o mesmo no verificador do `rustls` (protótipo P2).
- O Bash desta máquina come a barra invertida em *heredoc*, `sed` e `printf`: texto com `\` vai pelo editor de arquivos, não pelo shell.
- O `Cargo.toml` gerado pelo Iron avisa que a IDE reescreve a linha do `iron` e o bloco `iron:render` a cada "Gerar código": conferir que o caminho da `iron-conversa` continua lá.
- A junção `app/.iron/sdk` (até a `iron-conversa`) fica dentro da pasta do *workspace*: sem o `exclude = ["app/.iron"]` do `Cargo.toml` da raiz, o cargo toma os crates do Iron por membros, e `cargo test --workspace` rodaria os testes do Iron (que só rodam com mudança no Iron). Conferir com `cargo metadata --no-deps` se aparecer crate `iron-*` entre os membros.
- O "Gerar código" (e o "Compilar") da IDE **instalada** (`AppData\Local\Programs\iron`) troca a junção `app/.iron/sdk` para o SDK da instalação, e **abrir** o projeto numa IDE nova também pode (ela refaz o código ao abrir). O app deve ficar na `iron-conversa`. Depois de cada uso, conferir com `dir /AL app\.iron` e, se mudou, refazer com `rmdir app\.iron\sdk` (só a junção) e `mklink /J app\.iron\sdk C:\Users\danie\Desktop\GIT\iron-conversa`, e passar o `cargo fmt` no `generated/mod.rs`. Aconteceu em 2026-11-09 e em 2026-11-10 (registros `2026-11-09-17` e `2026-11-10-03`).
- **`LNK1201` ao ligar um crate qualquer** (o `link.exe` não consegue escrever o `.pdb`): é um `.pdb` de 0 byte deixado por um link interrompido (o `rust-analyzer` da IDE compila no mesmo `target/`). Apagar só aquele `.pdb` em `target\debug\deps` e compilar de novo.
- Variáveis antigas do *docker compose* no shell sobrepõem o `.env` do servidor (`docs/desenvolvimento/servidor-de-dev.md`).
- **"`linker link.exe not found`"** no PowerShell (no Bash, "`link: missing operand`", o `link` do Git) e o `ring` sem o `stddef.h` = **falta o Windows SDK**, não o Visual Studio. O Build Tools 18 só traz o compilador; o SDK fica em `C:\Program Files (x86)\Windows Kits\10` (o `KitsRoot10` em `HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots`). Em 2026-11-10 ele estava em `C:\Embarcadero\` (do RAD Studio), a pasta foi apagada e foi reinstalado no lugar padrão (registro `2026-11-10-01`).
- **Uma linha some do `RegistroCapturado`** (o teste passa sozinho e falha às vezes com os outros): o `tracing` guarda, por ponto de registro, se alguém ouve, e um teste sem captura em outra thread pode marcar o ponto como "ninguém ouve" bem na hora em que a captura começa. Os testes do registro ficam num binário só deles, cada um começando pela captura (`crates/conversa-rede/tests/registro.rs`; registro `2026-11-10-02`).
- **Provocação desfeita com a data antiga:** restaurar o arquivo de uma cópia que guarda a data (`Copy-Item`, `cp -p`) deixa o fonte mais velho que o build, e o cargo segue com o binário **provocado**. Depois de restaurar, atualizar a data (`(Get-Item x).LastWriteTime = Get-Date`, `touch`) e conferir com o `cmp`/hash.

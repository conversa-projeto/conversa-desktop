# ADR 0003 — Cliente desktop em Rust com o Iron (substitui a base Delphi)

- **Status:** **aceito** — a direção em 2026-11-08; as "Decisões abertas" respondidas até 2026-11-09 (abaixo). Substitui o ADR 0001 (nova base Delphi FMX), que fica como histórico.
- **Data:** 2026-11-08
- **Base:** `docs/auditoria-2026-11/00-LEIAME.md`, `04-auditoria-iron.md`, `07-plano-nova-base.md`, `09-pendencias-iron.md`, `apoio/I1`–`I4`

## Contexto
- A auditoria de outubro (`docs/auditoria-2026-10/`) decidiu recomeçar o núcleo do cliente Windows numa nova base Delphi FMX (ADR 0001). A edição instalada do Delphi é a Community, que **não compila por linha de comando**: a nova base foi escrita sem poder ser compilada nem testada nesta máquina.
- Desde então o app Kotlin (`conversa-android-kotlin`, branch `reescrita`) foi reescrito do zero, fechou o comportamento do web em quase tudo e virou, com o web, a referência de comportamento do projeto (doc 02 desta auditoria).
- O responsável quer o desktop sobre o **Iron** (`C:\Users\danie\Desktop\GIT\iron`), um framework de interface em Rust no estilo do Delphi (forms em JSON, componentes com propriedades e eventos, temas), com renderizador Direct2D no Windows, bandeja, toast, barra de tarefas, mídia, WebView e operação por agente (`McpServer`).
- O Iron compila, testa e roda nesta máquina (`apoio/I4` §1). Ele não tem WebRTC, cliente REST/WebSocket, banco local, cofre de segredos nem alguns comportamentos de desktop (doc 04 §3): parte vem de crates do ecossistema Rust, parte vira pendência no próprio Iron (doc 09).

## Decisão
Respostas do responsável em 2026-11-08:
- linguagem: **"Rust (Recomendado)"**;
- sistemas: **"Windows primeiro (Recomendado)"** (Linux e macOS depois, pelo mesmo código);
- Delphi: **"Congelar como referência, mas, a maior referencia deve vir da versão Web e da Versão Kotlin"**;
- Iron: **"Pode alterar o Iron, fazendo é claro, uma worktree nova (iron-conversa)"**.

Portanto:
1. O cliente desktop novo é escrito em **Rust**, com a interface no **Iron**, alvo Windows 10/11 x64 primeiro (`x86_64-pc-windows-msvc`).
2. A arquitetura copia a do app Kotlin, módulo por módulo, como crates (`07-plano-nova-base.md` §2); o núcleo não depende do Iron.
3. A referência de comportamento é o **web**, e depois o **Kotlin**; o Delphi (nova base e `legado/`) fica **congelado**, só para consulta. Nenhum código Delphi entra na nova base.
4. O app depende do Iron **pelo caminho da worktree** `C:\Users\danie\Desktop\GIT\iron-conversa` (branch `iron-conversa`, criada do `db6f961`). O que faltar no Iron é feito lá, com as regras do Iron (`09-pendencias-iron.md` §1). A árvore principal do Iron não é tocada.
5. Segurança como antes: validação de certificado sempre ligada; só o token, com DPAPI; nunca a senha; nada de token, senha ou conteúdo de mensagem no registro.
6. Desktop × celular: enquanto o servidor não tiver S2/S18, o desktop fecha o WebSocket ao bloquear, suspender, depois de 10 min parado e no primeiro 401, e manda a presença com `conversa_id: null` ao sair da janela (`07-plano-nova-base.md` D14; `08-pendencias-servidor.md` §2). **Reconfirmado para o Rust em 2026-11-09** (decisão 6 do doc 00 §4), junto com o D13: a senha não é guardada, nem com cifra reversível, e o login é feito uma vez por dia até o servidor ter o S13.

## Decisões abertas (doc 00 §4) — respondidas
1. **Onde fica o código Delphi:** proposta — na Etapa 0, `git mv` da nova base Delphi para `delphi/` (fora do build), com a tag `delphi-nova-base-final`; o `legado/` fica como está. **Decidido e feito em 2026-11-09** (o responsável: "Pode mover"): ver `delphi/LEIA.md` e o registro `2026-11-09-03`.
2. **Repositório no GitHub:** continuar no `conversa-windows-fmx` (branch `iron`) ou criar `conversa-desktop` e mudar o `origin`. **Decidido em 2026-11-09:** `conversa-desktop` criado, privado, na organização `conversa-projeto`; o `origin` aponta para ele, e o `conversa-windows-fmx` virou o remoto `fmx` (registro `2026-11-09-01`).
3. **Commits no Iron:** o `CLAUDE.md` do Iron diz "commit só quando o autor pedir; push também". Proposta: commits locais na `iron-conversa` com a autorização do responsável, a cada pendência IR-nn pronta; push e junção na `main` do Iron só pelo autor do Iron. **Aceita em 2026-11-09**, com as outras recomendações do doc 00 §4 (o responsável: "Sim, começa a Etapa 1"; registro `2026-11-09-13`): cada commit na `iron-conversa` continua pedindo a autorização dele.
4. **Início da Etapa 0** (protótipos P1–P4) só com a autorização do responsável, como no FMX. **Autorizado em 2026-11-09** (o responsável: "Ok, as outras duas estão autorizadas... Pode iniciar o desenvolvimento..."); os protótipos P1–P4 estão nos registros `2026-11-09-07` a `-12`.

## Alternativas descartadas
- **Seguir a nova base Delphi FMX (ADR 0001):** sem compilação por linha de comando nesta máquina, a base não pode ser verificada nem testada pelo trabalho autônomo; a libwebrtc no Delphi custava 8–14 semanas (ADR 0002).
- **Kotlin Multiplatform / Compose Desktop:** reaproveitaria o código do Android, mas o responsável escolheu o Iron; a JVM e o Compose Desktop têm menos integração nativa (toast, bandeja, DPI) do que o Iron já tem.
- **Tauri/Electron com o web:** paridade imediata, mas é o web numa janela, não o cliente nativo que o projeto quer; o desktop continuaria sem as integrações próprias.
- **Iron publicado (crates.io) em vez da worktree:** o app precisa de mudanças no Iron (doc 09) antes de elas chegarem a uma versão publicada.

## Consequências
- O `CLAUDE.md`, o `TODO.md` e o `README.md` deste repositório passam a falar de Rust/Iron; os docs de outubro (`docs/auditoria-2026-10/`) ficam como histórico, marcados como substituídos.
- Mudanças no Iron entram na worktree `iron-conversa` e precisam do aceite do autor do Iron para ir à `main` dele.
- O app ganha teste automático de verdade (núcleo com `cargo test`; telas sem janela com o `app()` do Iron) e pode ser operado por um agente pelo `McpServer`.
- Risco principal deixa de ser o build e passa a ser a maturidade do Iron (R1–R9 do doc 04) e a mídia das chamadas (ADR 0004).

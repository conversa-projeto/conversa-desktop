# Auditoria do cliente desktop para Rust + Iron — novembro/2026 (LEIA PRIMEIRO)

**Data:** 2026-11-08
**Escopo:** o cliente desktop do Conversa, que passa a ser escrito em **Rust** com a interface no framework **Iron**, **Windows primeiro**. Comparado ao servidor `conversa` (Bun + Elysia, HEAD `331083b`), ao cliente web `conversa-web` (HEAD `1dab7dd`, a referência de comportamento) e ao app Android `conversa-android-kotlin` (branch `reescrita`, HEAD `35fd51d`, a segunda referência e o modelo de arquitetura). O Iron foi lido no `db6f961`.
**Método:** o mesmo da auditoria do Android (`conversa-android-kotlin/docs/auditoria-2026-10/`) e da do FMX (`docs/auditoria-2026-10/`), com o conhecimento do Iron acrescentado:
- contrato do servidor (01) e inventário do web (03) copiados da versão mais nova (a do Android, sincronizada até `331083b`/`1dab7dd`), com as anotações de desktop do FMX revalidadas no `331083b`;
- varredura do Iron em quatro frentes (relatórios `apoio/I1`–`I4`), com `arquivo:linha`;
- build real do Iron nesta máquina (`examples/OlaNome`, sucesso em 2 min 16 s) e pesquisa da libwebrtc da LiveKit para Rust;
- revalidação das pendências do servidor (08) numa numeração única com a do Android.
- **Nenhum código foi escrito**: só documentos nesta pasta, os ADRs 0003/0004 e os guias do repositório (`CLAUDE.md`, `README.md`, `TODO.md`, `docs/desenvolvimento/`, `docs/historico/`). No Iron, só a worktree `iron-conversa` foi criada (sem mudanças).

---

## Documentos desta pasta

| # | Arquivo | Para que serve |
|---|---|---|
| 00 | `00-LEIAME.md` | Este índice, o resumo e a decisão |
| 01 | `01-contrato-servidor-atual.md` | **Fonte da verdade** do contrato do servidor (`331083b`): rotas, WebSocket (tipos até 67), anexos, chamadas, permissões e pegadinhas; as de cliente desktop sempre conectado marcadas com 🖥️ (§19, 119–123) |
| 02 | `02-mudancas-desde-a-auditoria-fmx.md` | O que mudou no servidor, no web e no Kotlin desde a auditoria do FMX (2026-10-08), as lições do Android e o que ficou velho nos docs de outubro |
| 03 | `03-inventario-web.md` | As **178 funcionalidades** do web (IDs AUT/CON/MSG/ENV/ANX/PES/CHA/SIP/NOT/PRE/ATV/CFG/GER), textos de UI, detalhes de WebRTC e os comportamentos de desktop (§7): o checklist de paridade |
| 04 | `04-auditoria-iron.md` | **O que o Iron tem** para o Conversa: 83 necessidades × Iron (✅ 31, 🟡 27, ⬜ 24, 1 do app), riscos R1–R9 e a avaliação "dá para fazer com o Iron?" |
| 05 | `05-matriz-paridade.md` | As 178 funcionalidades × Kotlin × Iron × fase (Kotlin ✅ 151; Iron ✅ 129, 🟡 37, ⬜ 8; **109 prontas dos dois lados**, falta só escrever o app) e os requisitos de desktop DSK-01…DSK-41 |
| 06 | `06-fila-de-correcoes.md` | **A fila de trabalho:** 221 itens FC-xxx (83 P0), com a numeração do Android, o mapa FMX → novo, dependências (FC/IR/S), critério de aceite e a estimativa |
| 07 | `07-plano-nova-base.md` | **Arquitetura:** decisões D1–D20, crates (espelho dos módulos do Kotlin), threads (tokio + `post_to`), tempo real, sincronização, envio, anexos, chamadas, Windows, fases F0–F8, critérios, riscos, protótipos P1–P4 |
| 08 | `08-pendencias-servidor.md` | Pendências do servidor S1–S49 (S1–S42 com os números do Android; as S17–S24 do FMX viraram S43–S49) e do web W1–W5; o contorno combinado das bloqueantes (S2+S18, S13) |
| 09 | `09-pendencias-iron.md` | **Pendências do Iron** IR-01…IR-30 (prioridade, crate, contorno no app, pronto quando) e as regras para mexer no Iron na worktree `iron-conversa` |
| — | `apoio/` | `I1` modelo de app e sistema · `I2` controles para chat · `I3` mídia, rede, WebView, armazenamento · `I4` build real e libwebrtc |
| — | `../adr/0003-rust-iron.md` | A troca da base Delphi por Rust + Iron (direção **aceita** em 2026-11-08) |
| — | `../adr/0004-midia-chamadas-rust.md` | A pilha de mídia das chamadas (**proposto**: libwebrtc da LiveKit, protótipo antes) |

Leitura sugerida: 00 → 07 → 09 → 06, consultando 01/03 durante a implementação e 04/`apoio/` quando o Iron surpreender.

---

## Resumo

### 1. De onde partimos

- **Delphi (congelado):** o app de abril não funciona com o servidor atual (doc 02 da auditoria de outubro, Q1–Q14). A nova base Delphi chegou à Etapa 0 e ao começo da fundação (2026-10-10), sem nunca ter compilado nesta máquina (Delphi Community).
- **Servidor:** de `779c8ed` (auditoria do FMX) a `331083b`: presença ativo/ausente (tipo 63), confirmação de leitura com lista, postagens com respostas, bots de IA, pastas, localização, permissões de uso, ramal SIP pelo administrador, TURN por UDP com TCP de reserva. **123 operações** no OpenAPI, eventos do WebSocket até o tipo **67**, migrações até a **057** (doc 02).
- **Web:** de `e8d82cb` a `1dab7dd`: de 137 para **178 funcionalidades** (doc 03).
- **Kotlin:** reescrito do zero na branch `reescrita`, apresentado em 2026-10-17 e com versão de teste publicada em 2026-11-02. Resolveu o que o web mudou em outubro (respostas de postagem no contador, figurinhas Noto, "chamar de novo", pré-conexão, sinais 57, presença de 30 s): **é o modelo** do desktop (doc 02 §4).

### 2. O Iron dá conta? (doc 04)

**Sim, com condições.** Das 83 necessidades do Conversa, o Iron já atende 31, atende com ajuste 27 e não tem 24 (mais uma que é do app). O que ele não tem se divide em três:
- **do ecossistema Rust** (sem mexer no Iron): HTTP (`reqwest`), WebSocket (`tokio-tungstenite`), TLS com as raízes do sistema (`rustls`), SQLite (`rusqlite`), DPAPI (`windows`), registro (`tracing`), WebRTC (`libwebrtc` da LiveKit);
- **do app** (camada `conversa-sistema`): o que é só do Windows enquanto o Iron não tiver;
- **do Iron** (doc 09): **seis P0** — lista de chat que ancora no fim e carrega no topo (IR-01), texto rico selecionável na bolha (IR-03), área de transferência com imagem e arquivos (IR-04), tocar WebM/Opus gravado pelo web (IR-07), instância única (IR-16), eventos do sistema (suspender, bloquear, ocioso, rede; IR-18) — mais a superfície de vídeo da chamada (IR-25) antes da etapa 6.

Pontos fortes que pesam: compila e testa por linha de comando (o que o Delphi Community não fazia), teste de tela sem janela, agente operando o app pelo `McpServer`, bandeja/toast/barra de tarefas prontos, Direct2D (~2 MB em *release*), e a libwebrtc em Rust com a mesma API que o Kotlin já usa.

### 3. Decisão: **Rust + Iron, com a arquitetura do Kotlin** (ADR 0003)

Respostas do responsável em 2026-11-08: "Rust (Recomendado)"; "Windows primeiro (Recomendado)"; Delphi "Congelar como referência, mas, a maior referencia deve vir da versão Web e da Versão Kotlin"; "Pode alterar o Iron, fazendo é claro, uma worktree nova (iron-conversa)".

- crates que espelham os módulos do Kotlin (`conversa-modelo`, `-rede`, `-banco`, `-sessao`, `-dados`, `-midia`, `-webrtc`, `-chamada`, `-registro`, `-sistema`, `-testes`) e o projeto Iron em `app/`;
- `tokio` numa thread própria e a volta à tela por `Poster::post_to` (o `Ui` do Iron não é `Send`);
- as mesmas regras do Kotlin para o tempo real (geração, *ping*, *backoff*, ressincronização), a sincronização, o envio otimista, os anexos e a máquina de estados da chamada;
- mídia das chamadas pela libwebrtc da LiveKit, **depois do protótipo** (ADR 0004); reserva: WebView2 com o módulo do web;
- Iron pela worktree `iron-conversa`; o que faltar, IR-nn feita lá, com as regras do Iron.

**Tamanho (doc 06):** 221 itens, 83 P0. Ordem de grandeza para 1 dev Rust experiente: **~16–22 semanas** até substituir o app Delphi (fim das chamadas com todos os P0) e **~24–32 semanas** até a paridade essencial com o web. A Etapa 0 (protótipos) leva 1,5–3 semanas e decide a mídia.

### 4. O que depende de você antes de começar

| # | Decisão | Recomendação |
|---|---|---|
| 1 | **Autorizar a Etapa 0** do `TODO.md` (repositório + protótipos P1–P4). O P3 é uma chamada de verdade entre duas contas de teste (toca como chamada real) | Autorizar |
| 2 | **Onde fica o Delphi:** `git mv` da nova base Delphi para `delphi/` com a tag `delphi-nova-base-final` (o `legado/` fica onde está). Neste clone (feito do GitHub) faltam a branch `legado/abril-2026` e a tag `legado-v1-final` da preservação de outubro; o commit delas (`9678749`) está na `origin/chamada` e os 27 *stashes* estão em `docs/legado/stashes/`: dá para recriar as duas aqui | Sim, recriando a branch e a tag. **2026-11-09:** branch `legado/abril-2026` e tags `legado-v1-final` e `delphi-nova-base-final` criadas e enviadas ao `conversa-desktop`; o `git mv` para `delphi/` feito no mesmo dia |
| 3 | **Repositório no GitHub:** seguir no `conversa-windows-fmx` (branch `iron`) ou criar `conversa-desktop` | ✅ **Decidido em 2026-11-09:** `conversa-desktop` criado, privado, na `conversa-projeto` |
| 4 | **Commits no Iron:** o `CLAUDE.md` do Iron diz "commit só quando o autor pedir". Commits locais na `iron-conversa` a cada IR pronta, com a sua autorização; push e junção na `main` do Iron só pelo autor do Iron | Assim. ✅ **Aceita em 2026-11-09** (com as recomendações 6, 8 e 10: "Sim, começa a Etapa 1"); cada commit na `iron-conversa` pede a sua autorização. 🆕 **Mudou em 2026-11-15** ("Não precisa esperar confirmação pra commit"): o commit na `aylis-conversa` sai sem pedir; o push e a junção na `main` continuam do autor do Aylis (registro `2026-11-15-60`) |
| 5 | **Ferramentas para mexer no Iron:** instalar o alvo `wasm32-unknown-unknown` e o `cargo-ndk` (a bateria "antes do commit" do Iron pede os dois) | ✅ **Feito em 2026-11-09** (mais o alvo `x86_64-linux-android`, que o `cargo ndk -t x86_64` pede) |
| 6 | **Reconfirmar para o Rust** as decisões do FMX: não guardar a senha (login uma vez por dia até o S13) e fechar o WebSocket ao bloquear, suspender, depois de 10 min parado e no primeiro 401, enquanto o servidor não tem S2/S18 | Reconfirmar. ✅ **Reconfirmadas em 2026-11-09** (ADR 0003, decisão 6) |
| 7 | **Mídia** (ADR 0004): autorizar o protótipo da libwebrtc da LiveKit (baixa um binário pré-compilado de dezenas de MB no build) | Autorizar |
| 8 | **Abrir as pendências no servidor** (S2+S18, S13, S45, S28, S4…) e no web (W1–W5) | Abrir. ✅ **Aceita em 2026-11-09**; abrir cada *issue* publica em outro repositório, então a lista passa por você antes (`TODO.md` 0.9) |
| 9 | **Push** da branch `iron` com estes documentos | ✅ **Feito em 2026-11-09:** a `iron` foi para o `conversa-desktop` |
| 10 | **Escolhas de detalhe** E1–E9 do doc 07 §11 (toque de 45 s sem recusar com o usuário longe, pré-conexão sem câmera, janela que manda a presença, Office, dispositivos…) e as **prioridades que mudaram** em relação ao Android (doc 06, "Dúvidas" 10: FC-215 e FC-953 sobem para P0; FC-417 desce para P1; FC-519 sobe para P1; FC-812/815/817 sobem para P2) | Valem as recomendações, salvo se você mudar. ✅ **Valendo desde 2026-11-09** |

### 5. Dependências do servidor (detalhe no doc 08)

- **S2 + S18 — push suprimido pelo desktop conectado** (bloqueante): qualquer WebSocket aberto do usuário segura o push de todos os aparelhos, mesmo "ausente". **Agravante novo:** o socket só confere o token no login da conexão; um desktop com a sessão vencida continua conectado e segurando o push.
- **S13 — sessão de 12 h sem renovação nem logout** (bloqueante para um app que fica aberto o dia todo).
- **S45 — validar o identificador do anexo** (o identificador entra no nome do objeto do MinIO sem validação) e **S4 — MediaMTX sem autenticação** (com tela compartilhada, pior).
- **S28 — o servidor não confere a permissão `compartilhar_tela`**; **S47 — WS 2 repetido**; **S48 — uma publicação por usuário** (o web já publica enquanto toca).

### 6. Dependências do Iron (detalhe no doc 09)

- **Etapa 1:** IR-28 (`ui_snapshot` no `McpServer`, para testar o resto), IR-16, IR-18, IR-23 (manifesto e AppUserModelID).
- **Etapa 3:** IR-01, IR-03, IR-02, IR-06. **Etapa 4:** IR-04, IR-07, IR-11, IR-12, IR-08. **Etapa 5:** IR-19, IR-20, IR-21, IR-17. **Etapa 6:** IR-25.

---

## Glossário rápido

- **Iron:** o framework de interface em Rust (`C:\Users\danie\Desktop\GIT\iron`); **`iron-conversa`:** a worktree dele usada por este app.
- **Form:** uma janela do Iron, descrita em JSON (`app/forms/*.json`) com os handlers em Rust.
- **`Poster::post_to`:** o jeito de mandar um resultado de outra thread para a tela de um form (o `Ui` não é `Send`).
- **WHIP/WHEP:** publicar e assistir mídia no MediaMTX por HTTP; **TURN:** o servidor de retransmissão por onde a mídia passa.
- **AEC/NS/AGC:** cancelamento de eco, supressão de ruído, ganho automático.
- **DPAPI:** a cifra do Windows atrelada à conta do usuário, usada para o token.
- **FC-xxx:** item da fila (doc 06); **IR-nn:** pendência do Iron (doc 09); **Sn/Wn:** pendência do servidor/web (doc 08); **DSK-nn:** requisito de desktop (doc 05); **Dn:** decisão do plano (doc 07).

# Histórico de alterações — índice por fluxo

> Uma linha por alteração, na seção do fluxo, em ordem cronológica (mais recente embaixo). O detalhe de cada uma está no arquivo do link.
> Regras de registro: `CLAUDE.md`, seção "Regra obrigatória: histórico de alterações". Modelo: [`_modelo.md`](_modelo.md).
>
> Formato: `- AAAA-MM-DD · [Título](arquivo.md) — resumo`
>
> **Base do app:** até 2026-10-10, os registros são da base **Delphi FMX** (ADR 0001, hoje congelada). A partir de 2026-11-08, da base **Rust + Iron** (ADR 0003, branch `iron`); as seções por etapa seguem a mesma numeração no `TODO.md` novo.

---

## Planejamento e documentação
- 2026-10-08 · [Auditoria inicial do cliente Windows contra o servidor e o web](2026-10-08-01-auditoria-inicial.md) — docs 00–08 + relatórios de apoio; 137 funcionalidades (1 íntegra), 103 problemas (16 críticos), Q1–Q14, S17–S24 novos; recomendação de nova base FMX Win64 (ADR 0001 e 0002 propostos)
- 2026-10-09 · [TODO literal por etapas](2026-10-09-01-todo-detalhado.md) — `TODO.md` com 539 passos em 10 etapas + qualidade + remendos opcionais; 14 itens bloqueados com o motivo
- 2026-10-09 · [Criação do histórico de alterações e do CLAUDE.md](2026-10-09-02-historico-e-claude-md.md) — `docs/historico/` por fluxo + regra obrigatória no `CLAUDE.md`
- 2026-10-09 · [Commit da auditoria e correção do estado do `4759ba5`](2026-10-09-03-commit-da-auditoria.md) — docs commitados em `6d53c23` sem tocar no *staged*; o `4759ba5` já estava no `origin` (push do responsável em 2026-10-08), docs 00/04/06 e TODO corrigidos
- 2026-10-09 · [ADR 0001 aceito e decisões da Etapa 0.1](2026-10-09-04-decisoes-adr-0001.md) — início autorizado; senha não guardada; WebSocket fecha com o usuário longe (10 min); build pelo IDE feito pelo responsável (o `DelphiLSP` fora do IDE exige licença); branch `nova-base`
- 2026-10-09 · [Protótipo do tempo real (WebSocket do WinHTTP)](2026-10-09-06-prototipo-tempo-real.md) — `ferramentas/prototipo-ws/`: 101 com mkcert, WS 2 depois de 325 s ocioso, reconexão em 3,2 s após `docker restart api`; *keepalive* só no *handle* do WebSocket; sem *ping* de aplicação
- 2026-11-08 · [Auditoria de novembro: cliente desktop em Rust + Iron](2026-11-08-01-auditoria-rust-iron.md) — `docs/auditoria-2026-11/` (00–09 + apoio I1–I4), ADR 0003 (direção aceita) e 0004 (proposto), `CLAUDE.md`/`README.md`/`TODO.md` novos; worktree `iron-conversa` do Iron criada; Delphi congelado
- 2026-11-09 · [Protótipo P2: rede e tempo real em Rust](2026-11-09-07-prototipo-p2-rede.md) — `ferramentas/prototipo-rede/`: login com o mkcert sem desligar nada (nomes fora do certificado recusados), WS 2 na hora, pings de 0 bytes do servidor a cada ~104 s, reconexão em 1–3 s após `docker restart api`; `rustls-platform-verifier` + `ring`
- 2026-11-09 · [Protótipo P1: o projeto Iron do app e a volta da rede à janela](2026-11-09-08-prototipo-p1-app-iron.md) — `app/` pelo `iron-tool new` (paleta da `cores.md` no tema, bandeja, Direct2D), 4 testes sem janela, exe de 10,2 MB em release, fundo `#F5F5F5` na captura; o resultado da rede chega ao título por `post_to`; `exclude = ["app/.iron"]` (o Iron virava membro) e `cargo fmt --check` sem `--all`
- 2026-11-09 · [Protótipo P3: libwebrtc da LiveKit, WHIP e WHEP pelo TURN](2026-11-09-09-prototipo-p3-midia.md) — `ferramentas/prototipo-midia/` fora do *workspace*: binário `webrtc-a545de4` por cache próprio com SHA-256, `+crt-static`; tom e vídeo sintéticos por WHIP/WHEP pelo TURN em H264 (OpenH264/FFmpeg) e VP9, 0 perdidos, 440 Hz de volta; TURN em loopback não serve à libwebrtc nativa; coleta só completa na conexão (~40 s sozinha); ⛔ licença do FFmpeg no binário e SDK 26100
- 2026-11-09 · [Licença do binário da libwebrtc e o TURN no desenvolvimento](2026-11-09-10-licenca-libwebrtc.md) — exceção da LGPL aceita só para o FFmpeg e o OpenH264 dentro do binário da LiveKit (ADR 0004, `CLAUDE.md`, `deny.toml`; avisos de terceiros e patentes na 9.5); o certificado do mkcert já cobre o IP antigo (`.5`): nada mudado para o P3
- 2026-11-09 · [Protótipo P3: o vídeo recebido pelo WHEP numa janela do Iron](2026-11-09-11-p3-video-no-framesink.md) — `loopback --janela`: form do Iron montado no código, I420 → BGRA pela libyuv (~0,13 ms) no `FrameSink`; H264 143/143 e VP9 79/79 quadros na janela, cores certas na captura do `IRON_SNAPSHOT`, fechar a janela encerra as sessões; exe de 28,9 MB com o Iron; Iron sem mudança
- 2026-11-09 · [Protótipo P4: o áudio gravado no web no motor de áudio do Iron](2026-11-09-12-prototipo-p4-audio.md) — `ferramentas/prototipo-audio/`: WebM do `MediaRecorder` (sem duração) e Ogg com Opus pelo symphonia `mkv`/`ogg` + `unsafe-libopus` (Rust puro, sem símbolos C); duração pelos pacotes, busca com *pre-roll* (erro 0,00 ms); toca pelo `AudioPlayer` do Iron (contorno da IR-07); 👤 falta ouvir
- 2026-11-09 · [Decisões 4, 6, 8 e 10 da Etapa 0 e o começo da Etapa 1](2026-11-09-13-decisoes-da-etapa-0.md) — recomendações aceitas ("Sim, começa a Etapa 1"): commits locais na `iron-conversa` com autorização, D13/D14 reconfirmados, *issues* do servidor/web com a lista vista antes, E1–E9; ADR 0003 aceito

## Sincronização com servidor e web
_(nada em separado — a auditoria de outubro foi feita com o servidor em `779c8ed` e o web em `e8d82cb`; a de novembro sincronizou com o servidor `331083b`, o web `1dab7dd` e o Kotlin `35fd51d`, no doc 02 dela)_

## Repositório e build
- 2026-10-09 · [Etapa 0 — preservação, `.gitignore` e documentação antiga](2026-10-09-05-etapa-0-repositorio.md) — *staged* commitado (`9678749`); branch `legado/abril-2026`, tag `legado-v1-final`, 27 *stashes* em tags e patches, tag `legado/alteracao-base`; `.gitignore` revisto; docs antigos em `docs/legado/`; README novo; SHA-256 das DLLs
- 2026-11-09 · [Repositório `conversa-desktop` no GitHub](2026-11-09-01-repositorio-conversa-desktop.md) — criado privado na `conversa-projeto`; `origin` aponta para ele, o antigo virou `fmx`; push da `iron` (decisões 3 e 9)
- 2026-11-09 · [Preservação do FMX no `conversa-desktop`](2026-11-09-02-preservacao-fmx.md) — branch `legado/abril-2026` e tags `legado-v1-final` (`9678749`) e `delphi-nova-base-final` (`b1f5283`) recriadas e enviadas
- 2026-11-09 · [Nova base Delphi congelada em `delphi/`](2026-11-09-03-delphi-congelado.md) — `git mv` de `app/`, `core/`, `ui/`, testes Delphi, `build/` e `verificar-uses` (37 arquivos) para `delphi/`; `delphi/LEIA.md`; FC-002 concluído
- 2026-11-09 · [*Workspace* Cargo, toolchain fixa, `cargo-deny` e fim de linha](2026-11-09-06-workspace-cargo.md) — `Cargo.toml` (perfis do Iron), `rust-toolchain.toml` 1.99.0, `rustfmt.toml`, `deny.toml` (licenças do Iron) e `cargo-deny` 0.20.2; `.gitignore` sem o `*.json`/`*.png` global; `.gitattributes` acaba com o `legado/Conversa.dproj` modificado; o Iron entra pela junção `.iron/sdk` do `iron-tool` da worktree
- 2026-11-10 · [A IDE do Iron reaberta e os registros dela em dia](2026-11-10-03-ide-reaberta.md) — a IDE nova (com o rustup do usuário em dia) refez o código ao abrir e trocou a junção, refeita para a `iron-conversa`; o `code-sync.json` e o `recorded` alcançaram a 1.13; o cache `checked.json` no `.gitignore`

## Fundação (etapa 1)
- 2026-10-10 · [Branch `nova-base` e o app atual em `legado/`](2026-10-10-01-nova-base-legado.md) — 261 arquivos com `git mv`; restos locais movidos (nada apagado); `.gitignore` com `**/bin/...` para continuar ignorando os dados do app atual
- 2026-11-09 · [Etapa 1.2: os 11 crates do núcleo e as regras de dependência](2026-11-09-14-crates-do-workspace.md) — `crates/conversa-*` com um teste cada, que confere a própria regra (`crates/regras-de-dependencia.rs`); `Relogio` e `RelogioControlado`, *fixtures*; nenhum crate do núcleo puxa o Iron; IR da 1.1 adiadas (contornos)
- 2026-11-09 · [Etapa 1.4: o crate `conversa-registro`, com o Sigilo e o panic](2026-11-09-16-registro-do-app.md) — camada do `tracing` → arquivo diário (5 MB por parte, 7 dias, 60 MB), fila com uma thread; `Sigilo` em toda linha e campos de nome sensível como `***`; *panic* com a pilha, gravado na hora; testes de redação (provocado duas vezes) e de *panic*
- 2026-11-09 · [Etapa 1.5: o núcleo, a ponte para o Iron e a tela de exemplo](2026-11-09-17-nucleo-e-ponte.md) — `Estado`/`Eventos` e `Nucleo` no `conversa-dados`; `main` com registro → `tokio` → núcleo → Iron; `Ponte` no `Data` do form (o `post_to` não devolve falso: para no `Drop`, com o form liberado; uma entrega na fila); `EstadoDaTela`; `frmExemplo` mostra o registro; junção do SDK refeita
- 2026-11-09 · [Etapa 1.6: paleta, textos e componentes base](2026-11-09-18-design-componentes.md) — `ausente` e `danger_soft` na paleta; `locales/pt-BR.json` (47 textos); `AvatarConversa` (grafema, foto que falha, presença), `frmConfirmacao` (perigo com foco no "Cancelar", Esc/Enter), faixa no `Banner` e `PainelDeEstado`; vitrine com teste sem janela e captura; teste de textos e cores; IR-31
- 2026-11-09 · [Etapa 1.7: TLS correto](2026-11-09-19-tls.md) — `conversa_rede::tls::Tls` (o `ring` na configuração, verificador do sistema, sem ALPN) para o `reqwest` e o WebSocket; motivo do certificado recusado nas causas do erro; aviso com o guia do mkcert no app; servidor autoassinado local recusado; teste que barra qualquer jeito de aceitar tudo (provocado)
- 2026-11-09 · [Etapa 1.8: cliente HTTP e `ConversaApi`](2026-11-09-20-cliente-http.md) — `conversa_rede::http::ClienteHttp` com as camadas de endereço, token (só na `/api/` do servidor), repetição de GET e registro sem token nem corpo; `ConversaApi` com as rotas da sessão; `ServidorHttpFalso` e `RegistroCapturado` no `conversa-testes`; 21 testes portados do `RedeTest.kt` (provocados) e o do servidor de desenvolvimento
- 2026-11-09 · [Etapa 1.9: erro padrão da API e sessão expirada](2026-11-09-21-erro-api.md) — `ErroApi` classificado pela rota (o 401 só encerra a sessão nas autenticadas; o 503 em HTML só é limite no login); `AvisoDeSessao` com as ações antes de tudo (o socket) e um aviso por token; os textos da tela do Kotlin no app; 10 testes de integração (provocados)
- 2026-11-09 · [Etapa 1.10: DTOs, mapeadores e *fixtures* do contrato](2026-11-09-22-dtos-e-fixtures.md) — os tipos do domínio no `conversa-modelo`; os DTOs do Kotlin em `dto::*` com os conversores tolerantes (`json.rs`), os mapeadores e o tipo 6/9; 18 *fixtures* novas; a tabela *fixture* → DTO e a procura de segredos (provocadas); a ferramenta `capturar-fixtures`
- 2026-11-09 · [Etapa 1.11: banco local SQLite](2026-11-09-23-banco-local-sqlite.md) — `conversa-banco` com o `rusqlite` (`bundled`): o esquema do Room na versão 13 (o teste compara com o `13.json`), as consultas dos 9 DAOs, as migrações no `user_version`, o `ao_mudar` no lugar do `Flow` e o `apagar_tudo` com `VACUUM`; as diferenças anotadas
- 2026-11-09 · [Etapa 1.12: sessão com DPAPI e preferências](2026-11-09-24-sessao-dpapi-e-preferencias.md) — `SessaoStore` com a sessão cifrada pela DPAPI (escopo do usuário, entropia própria), sem campo nem função para a senha; `PreferenciasStore` com o `dispositivo_id` por conta; gravação atômica; o `exp` do JWT; o teste manual em outra conta espera o responsável (`conferir-sessao`)
- 2026-11-09 · [Etapa 1.13: endereço do servidor](2026-11-09-25-endereco-do-servidor.md) — `ServerConfig` com a derivação do Kotlin (e sem usuário/senha); "Testar conexão" que só aceita o 401 com `error` e recusa o `http://`; `ServidorRepositorio` como fonte única (o REST lê a cada requisição, o socket e a mídia assinam); `GET /recursos`; o assistente `frmServidor` + `ServidorViewModel` no primeiro uso; 38 testes (provocados)
- 2026-11-10 · [Etapa 1.14: `RealtimeClient`](2026-11-10-01-realtime-client.md) — o WebSocket do Kotlin (geração, *backoff* com *jitter*, *ping* de 20 s, o tipo 0 e o 401 pelo `AvisoDeSessao`), só em `wss` e com o certificado validado; nunca dois sockets; reconecta na troca de servidor; `EventoSocket` com um caso por tipo e o resumo no registro; o `SocketFalso` do `conversa-testes`; 34 testes (provocados) e o do servidor de dev; o Windows SDK reinstalado no lugar padrão
- 2026-11-10 · [Os testes do registro num binário só deles](2026-11-10-02-testes-do-registro.md) — a linha que sumia às vezes do `RegistroCapturado` (a *cache* de interesse do `tracing` com testes sem captura em paralelo): os cinco testes do registro no `tests/registro.rs`, cada um começando pela captura
- 2026-11-10 · [Etapa 1.15: `SyncManager`](2026-11-10-04-sync-manager.md) — a ressincronização a cada conexão (mensagens novas com o cursor que só avança com tudo gravado e nunca volta, paginação, conversas, presença, atividades, chamadas pendentes e contatos, em paralelo, uma por vez); o WS 2 como gatilho com *debounce*; os WS 3, 7, 8, 64, 65, 40, 61 e 66; o `despachar` do servidor falso; 23 testes novos (provocados) e o do servidor de dev
- 2026-11-10 · [Etapa 1.16: nenhuma E/S na thread da tela](2026-11-10-05-sem-es-na-tela.md) — a conferência do app (rede e disco das telas no tokio); o passo "produção sem `unwrap`, `expect` nem `panic`" no `verificar.ps1`, com a invariante marcada pelo `allow` com motivo; o `ServidorLento` (30 s sem resposta, nem o TLS) e o teste sem janela do assistente com ele (provocados)
- 2026-11-10 · [Etapa 1.17: base da janela e Windows](2026-11-10-06-base-da-janela.md) — o manifesto pelo `build.rs` (PerMonitorV2, Windows 10/11, `asInvoker`), o AUMID, a instância única (*mutex* por sessão + `WM_COPYDATA`; a segunda sai antes do núcleo), a posição lembrada e a janela trazida para a frente; o executável aberto duas vezes no teste (provocados)
- 2026-11-10 · [Etapa 1.18: eventos do sistema](2026-11-10-07-eventos-do-sistema.md) — suspender, retomar, bloquear, desbloquear e a rede numa thread e janela próprias do `conversa-sistema` (sem *polling*), os segundos sem entrada e a atenção; o núcleo reabre o socket na hora ao retomar e com a rede de volta, e ressincroniza ao desbloquear; cada evento no registro; o `SistemaFalso`; 25 testes novos, do Windows de verdade ao socket (provocados)
- 2026-11-10 · [Etapa 1.19: fecho da Etapa 1 (F0)](2026-11-10-08-fecho-da-etapa-1.md) — os testes do Kotlin da etapa portados (13 de 16; os outros 3 esperam a Etapa 2, a 8 e a segunda versão do esquema); cobertura do núcleo 92,5% das linhas pelo `ferramentas/cobertura.ps1` (o LLVM já instalado, nada novo); a lista de segurança da F0 com os testes; o doc 05 com o "Desktop hoje" e a evidência (GER-03, GER-07, DSK-09 e DSK-29 ✅); o app aberto de verdade

## Sessão, conversas, contatos e presença (etapa 2)
- 2026-11-10 · [Etapa 2.1: janela principal e navegação](2026-11-10-09-janela-principal-e-navegacao.md) — tudo no form: a barra do web (avatar, Chat, Atividades com o contador, Chamadas, Anexos; sem Pesquisa, que fica na lista) com `Button`s no estilo `secao` do tema novo do projeto (`themes/conversa-claro.json`), `Badge` e `Avatar`; as seções num `TabControl` sem abas; a janela estreita como vista do form (lista de 290 para 240 px, mínimo 720×480); IR-32; 7 testes sem janela (clique, teclado, contador, larguras) e as capturas
- 2026-11-10 · [Uma pasta por tela no app](2026-11-10-10-uma-pasta-por-tela.md) — como o console do Tabernáculo: os forms em `forms/<tela>/` (na raiz só a casca `principal.json`; `forms/componentes/` para os componentes base), `src/forms/<form>.rs` só com o `Data` e os handlers, e `src/telas/<tela>/{mod.rs, ligacao.rs}`; provado com a IDE (salvar e gerar na subpasta) e com uma provocação; a regra no `CLAUDE.md`
- 2026-11-10 · [Etapa 2.2: login](2026-11-10-11-login.md) — `SessaoRepositorio` (o cofre com a DPAPI, lido ao abrir) e `AutenticacaoRepositorio` no núcleo; o `frmLogin` (o cartão do web, com o servidor e o "Trocar" do Kotlin) embutido na janela no lugar das seções; a senha só no campo até o "Entrar"; 503/429 pedem para aguardar; 18 testes (a senha fora do disco e do registro, reabrir entra direto) e as capturas; IR-33
- 2026-11-10 · [Etapa 2.3: dispositivo](2026-11-10-12-dispositivo.md) — o ciclo da sessão no núcleo manda o `PATCH /dispositivo` a cada sessão nova (login e sessão guardada): o nome do computador, `Desktop`, a versão pelo `RtlGetVersion` e `Windows`, cortados nos limites contando caracteres, sem o vazio e sem o `token_fcm`; 8 testes (provocados); o socket fica para a 2.7
- 2026-11-10 · [Etapa 2.4: fim da sessão e "Sair da conta"](2026-11-10-13-fim-da-sessao.md) — o 401, o vencimento do token e o "Sair da conta" acabam com a sessão pelo mesmo caminho do núcleo (o socket fecha, o token e o cofre saem, o banco local é apagado, o `dispositivo_id` fica); o aviso 15 min antes do `exp` no `Notification` do form; o "Sair da conta" no pé das Configurações (estilo `perigo` do tema); trocar de servidor sai da conta; 10 testes (provocados)
- 2026-11-10 · [Etapa 2.5: cadastro ("Crie sua conta")](2026-11-10-14-cadastro.md) — o `frmCadastro` no form (os limites, a ajuda da senha, o erro no cartão), as conferências do Kotlin no `conversa-modelo`, o `PUT /usuario` sem a senha nem o e-mail no registro, o 500 do e-mail repetido como "E-mail já cadastrado."; a conta criada volta ao login com o aviso (`success_soft`, cor nova); o "Criar conta" some com o cadastro fechado (2.26); a sessão passa a ser gravada antes de valer (correção da 2.4); 16 testes (provocados)
- 2026-11-10 · [Etapa 2.6: lista de conversas](2026-11-10-15-lista-de-conversas.md) — as regras do Kotlin no `conversa-modelo` (prévia, hora pela data, ordem, seções "Chamadas (N)" e "Arquivadas (N)"), o `ConversasRepositorio` que segue o banco e troca a cópia local pelo `GET /conversas`, o `frmConversas` com a linha da `VirtualList` toda no form (avatar, alfinete, grupo, contador, pontinhos de digitando e gravando); 26 testes (8 provocações pegas); o título do erro curto na lista (IR-34); a captura do erro corrigido fica para depois (a sessão do Windows lenta)
- 2026-11-10 · [Etapa 2.7: lista em tempo real](2026-11-10-16-lista-em-tempo-real.md) — o socket ligado pelo ciclo da sessão (o token de cada sessão), o `SyncManager` no núcleo com o banco (a ressincronização e os WS 2, 3 e 40 trazem a lista de novo), o contorno da S43 (o foco da janela e a cada 2 min à mostra, sem aviso); 5 testes (6 provocações pegas); a IR-35 (o `Form` não diz se a janela está minimizada); a conferência com o web fica com o responsável (⚠️ outra conta)

## Mensagens (etapa 3)
_(nada ainda)_

## Anexos e mídia (etapa 4)
_(nada ainda)_

## Notificações e integração com o Windows (etapa 5)
_(nada ainda)_

## Chamadas (etapa 6)
_(nada ainda)_

## Ações sobre mensagens (etapa 7)
_(nada ainda)_

## Atividades, pesquisa, perfil e configurações (etapa 8)
_(nada ainda)_

## Extras e distribuição (etapa 9)
_(nada ainda)_

## Qualidade, segurança e publicação
- 2026-10-09 · [Verificador estático das units](2026-10-09-07-verificador-de-uses.md) — `ferramentas/verificar-uses/`: `uses`, identificadores sem unit, blocos, métodos × implementação, `.fmx`; calibrado no legado (1.963 → só acertos reais)
- 2026-11-09 · [Etapa 1.3: o script de verificação e como um agente vê a janela](2026-11-09-15-script-de-verificacao.md) — `ferramentas/verificar.ps1`: fmt, *clippy* `-D warnings`, testes e `cargo deny`, saída 1 com qualquer falha (provocado: teste e aviso); a janela pelo `IRON_SNAPSHOT` e o `app_command` da IDE pelo `iron-sessao`

## Iron (worktree `iron-conversa`)
_(worktree criada em 2026-11-08 a partir do `db6f961`, sem mudanças no Iron ainda; ver o registro da auditoria de novembro)_
- 2026-11-09 · [Ferramentas para a bateria do Iron](2026-11-09-04-ferramentas-do-iron.md) — alvos `wasm32-unknown-unknown` e `x86_64-linux-android` e `cargo-ndk` 4.1.2 instalados (decisão 5); conferidos com um crate vazio
- 2026-11-09 · [Linha de base da bateria do Iron no `db6f961`](2026-11-09-05-linha-de-base-do-iron.md) — 1142 testes passam e 6 falham (1 do código no `iron-demos`, 5 da máquina: sem Python e Java 8 no `PATH`); `giant_screen`, wasm e `cargo ndk` dos 8 crates passam; `target/` de 24,9 GB apagado; testes do Iron só quando o Iron mudar

## App legado (remendos opcionais)
_(nada ainda)_

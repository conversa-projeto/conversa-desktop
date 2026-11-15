# 2026-11-15 · 23 · A junção dos lotes da rodada 3 de 2026-11-15

- **Fluxo:** Repositório e build; cita os fluxos "Anexos e mídia (etapa 4)", "Notificações e integração com o Windows (etapa 5)", "Sincronização com servidor e web" (os docs 08) e "Aylis (antes Iron)" (o doc 09, sem mudança no Aylis)
- **Tipo:** build | teste
- **Itens:** `TODO.md` 4.7 (a foto do grupo), 4.9, 4.11, 4.15, 4.19 (a linha da gravação), 4.21, 4.22, 4.23, 4.24, 4.25, 5.2 e 5.6 (juntados: as marcas `✔` continuam com os commits dos lotes); a foto do grupo com a mídia só ao clicar (4.7 × 4.22); o colar com a barra da gravação (4.15 × 4.9); a linha da foto do grupo com as 12 provocações; S55, S56 e S57 (doc 08); IR-56 a IR-61 (doc 09)
- **Branch:** `iron` (as branches `lote/2026-11-15-r3-c`, `-r3-a` e `-r3-b`, saídas do `a88095b`)
- **Commits:** `ff6f00a` (merge do lote C), `ecac1cd` (merge do lote A), `6e5f06f` (merge do lote B), o commit `fix:` (os testes da junção e este registro), o commit seguinte (as marcas no `TODO.md` e este campo)

## Contexto
Na rodada 3 de 2026-11-15, três agentes programaram ao mesmo tempo, cada um na sua worktree e na sua branch, todas saídas da `iron` em `a88095b`:
- **lote C** (`lote/2026-11-15-r3-c`, 6 commits): 4.15, 5.2 e 5.6 (o colar no campo de mensagem, os sons de mensagem com o mudo e a saída, o contador e o piscar na barra de tarefas; registros `2026-11-15-20` a `-22`);
- **lote A** (`lote/2026-11-15-r3-a`, 7 commits): 4.9 com a linha da gravação da 4.19, 4.24 e a foto do grupo da 4.7 (a gravação de voz, a câmera do "+", a foto do grupo pelos downloads e pelo cache; registros `-12` a `-14`);
- **lote B** (`lote/2026-11-15-r3-b`, 10 commits): 4.11, 4.21, 4.22, 4.23 e 4.25 (o vídeo no chat e o visualizador, o HTML isolado com a marca da internet na cópia de `cache\abertos`, a mídia só ao clicar, o zoom no ponto do ponteiro, o visualizador do Office; registros `-15` a `-19`).

Um quarto agente juntou as três na `iron`, nesta ordem, cada uma com `git merge --no-ff` (sem rebase, squash nem cherry-pick: os hashes das marcas `✔` do `TODO.md` continuam valendo), conferiu os pontos de encontro dos lotes, escreveu os testes que nenhum lote podia escrever sozinho, rodou a verificação completa, tirou as fotos e fez o push. Esta rodada não fecha etapa: a cobertura não foi medida.

## O que foi feito
- **Os três merges** (a escolha de lado de cada choque também está na mensagem de cada um):
  - `ff6f00a` lote C: sem choque.
  - `ecac1cd` lote A, choques com o C, os dois lados guardados:
    - `crates/conversa-midia/Cargo.toml`: uma seção `[dev-dependencies]` só, com a soma (o `tempfile` da gravação e o `conversa-banco`, o `conversa-rede`, o `conversa-testes` e o `tokio` do teste dos sons);
    - `app/rust/src/forms/chat/chat.rs`: o colar e o menu do campo (C) e o "+" com a câmera e o "Gravar áudio" (A) no mesmo `impl`; o `teclar_depois` do C continua fora dele;
    - `app/rust/src/main.rs`: os sons, a área de transferência e o piscar (C) e o `usar_os_aparelhos_do_sistema` (A), no começo do `app_com`;
    - o `Cargo.lock` (as dependências do `conversa-midia` dos dois);
    - os docs 08 e 09: a S55 antes da S57, as IR-56 e IR-57 antes das IR-60 e IR-61, e a lista da etapa 9 com as três (IR-56, IR-57, IR-60);
    - o `app/code-sync.json`, por junção de três vias por *script*.
    - O `chat.json` (266 componentes, sem nome repetido), o `pt-BR.json` (384 chaves, em ordem), o `TODO.md` e o `indice.md` juntaram sem choque.
  - `6e5f06f` lote B, choques com o C e o A, tudo guardado:
    - **`crates/conversa-sessao/src/preferencias.rs`:** os `sons_mudos` e a `saida_dos_sons` (C) e a `midia_so_ao_clicar` (B), cada um com o `#[serde(default)]`, no `Default` também, e o `outras` (o `#[serde(flatten)]` com o resto do JSON) por último;
    - `crates/conversa-midia/Cargo.toml`: uma seção `[dev-dependencies]` só (o `tempfile` dos três); o `Cargo.lock` com o `tokio` do C;
    - `app/rust/src/main.rs`: o `registrar_o_som_do_webm` (B) antes do `app_com`, depois dos sons (C); os aparelhos (A), a área e o piscar (C) dentro dele;
    - `app/rust/src/telas/chat/mod.rs`: os módulos da gravação (A, `barra_de_gravacao` e `gravacao`) e do vídeo (B, `video`);
    - `app/Conversa.aylisproj`: o `frmGravacao` e o `frmCamera` (A) e o `frmVisualizadorVideo` (B); o `frmVisualizadorOffice` (B) e a cor `fundo_camera` (A) juntaram sem choque;
    - `app/locales/pt-BR.json`: os textos dos três, em ordem alfabética, sem chave repetida (399);
    - os docs 08 e 09: a S56 entre a S55 e a S57 (e na prioridade 6, com a S55), as IR-58 e IR-59 entre as IR-57 e IR-60, e a lista da etapa 9 com as cinco;
    - o `docs/design/cores.md` e o `indice.md`: as entradas na ordem do `TODO.md` (4.11, 4.21, 4.22, 4.23, 4.24, 4.25);
    - o `app/code-sync.json`, de novo por três vias.
    - O `chat.json` (274 componentes: o `pmnCampo` do C, o `pmnMais` e o `btnGravar` do A, os `lblClique*` e o "play" do vídeo do B), o tema e o `TODO.md` juntaram sem choque. Os JSON foram conferidos por *script*: válidos, sem nome de componente nem chave repetida, o `pt-BR.json` em ordem.
  - Depois do A e do B, o `app/rust/generated/` foi refeito pelo `aylis-tool generate app/Conversa.aylisproj` e pelo `cargo fmt -p conversa`; o `fluent.txt` e o `material.txt` só trocaram o fim de linha e foram restaurados (o `videocam` do B fica, junto com os ícones do A). O `app/rust/Cargo.toml` continua com o Aylis em `../.aylis/sdk`.
  - O `workspace` compilou de primeira depois dos três (`cargo test --workspace --no-run`, 1 min 4 s): nenhum nome antigo sobrou (o `mostrar_as_nao_lidas` do C, o `EnviadorDeCapturas` e o `por_na_fila` com o `texto_depois` do A já estavam em todos os lugares).
- **Os pontos de encontro dos lotes** (conferidos no código e no web; nenhum defeito de junção apareceu):
  - **o áudio gravado (A) no `PUT /anexo` da 4.19:** a gravação vai como `AnexoLocal` tipo 5 pela mesma fila, e o envio mede a duração e a onda; o teste do A (`gravacao_no_chat.rs`, `segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso`: o `PUT /anexo` com a extensão `wav`, a duração 2,0 e as 48 barras) passou na `iron` juntada;
  - **a mídia só ao clicar (B) contra as bolhas e a foto do grupo (A):** o web só segura a imagem e o vídeo das bolhas (o `deveBloquear` do `MessageContent.vue`); o `PainelGrupo.vue` põe o `avatar_url` direto na `<img>`, sem a opção; o áudio só baixa no *play* (4.8), que já é o clique. O desktop segue o web: a foto do grupo não espera o clique (o teste novo abaixo), a imagem e o vídeo das bolhas esperam (os testes do B), o áudio gravado (A) é uma bolha de áudio como as outras. A foto da câmera (A) que eu mando é a minha otimista do arquivo do computador, que não espera (a regra do B); depois de confirmada, ela passa à origem do servidor e, com a opção ligada e fora da memória, espera o clique, como o web, que limpa o `localUrl` depois do envio;
  - **o som e o piscar (C) contra a conversa aberta e a janela focada:** a câmera (A) e os visualizadores do vídeo e do Office (B) são forms embutidos no `frmPrincipal` (o `create_in`, como o de PDF), por cima do chat: a janela continua focada e a conversa continua aberta para o `definir_em_foco`, como já era com os visualizadores de imagem e de PDF; os testes do C (`sons_e_foco.rs`, `barra_de_tarefas.rs`) passaram na `iron` juntada;
  - **o colar (C) e a gravação e a câmera (A) no mesmo campo:** o `btnGravar` some com o texto ou o arquivo colado e volta com o campo vazio; com a barra da gravação à mostra, o campo está escondido e não pega o foco, então o Ctrl+V e o Shift+Insert não chegam a ele. A legenda da câmera é um `Edit` do `frmCamera`, com o colar de texto do próprio Aylis; o colar do C (arquivos, captura, código) é só do campo do chat. O teste novo abaixo prova o campo e a barra;
  - **o vídeo (B) e a câmera e a gravação (A):** o vídeo da câmera continua ⛔ (IR-57: o `frmCamera` só tira foto, sem botão de vídeo); o vídeo do B só é reconhecido nos conteúdos `Arquivo` com a extensão de vídeo, e a gravação (`.wav`, tipo 5) e a foto (`.jpg`) do A nunca abrem o visualizador de vídeo;
  - **a marca da internet na cópia de `cache\abertos`:** o "Abrir no programa do sistema" do PDF, do HTML, do Office e do vídeo passa todo pelo `telas::arquivos::copia_para_abrir` (o `Zone.Identifier` com `ZoneId=3`, sem a URL);
  - **os aparelhos:** o `app()` e os testes continuam sem microfone, sem câmera, sem sons, sem o piscar e sem o som do WebM: só o `main` chama o `usar_os_aparelhos_do_sistema`, o `Sons::novo` do sistema, o `usar_o_piscar` e o `registrar_o_som_do_webm`.
- **Os testes da junção** (nenhum lote via o outro):
  - `app/rust/tests/dados_do_grupo.rs`, `a_imagem_do_grupo_nao_espera_o_clique_da_midia_so_ao_clicar`: com a `midia_so_ao_clicar` ligada, o painel do grupo baixa e mostra a imagem do grupo, sem clique e sem o "Clique para abrir"; um pedido, uma entrega e o arquivo no cache. 1 de 1 provocação pega (a foto do grupo esperando a opção, como as bolhas).
  - `app/rust/tests/colar.rs`, `o_colar_troca_o_gravar_pelo_enviar_e_nao_entra_com_a_barra_da_gravacao` (com o `MicrofoneFalso` pelo `usar_na_gravacao`, a `AreaFalsa` e o `POST /api/conversa/gravando` no servidor falso): o campo vazio mostra o "Gravar áudio"; o clique abre a barra no lugar do campo, com o microfone aberto, e o campo escondido não pega o foco; o Ctrl+V e o Shift+Insert com a barra não leem a área nem mexem no campo nem na faixa, e a gravação segue; o "Descartar" fecha o microfone e devolve o campo com o foco, sozinho; o texto colado troca o "Gravar áudio" pelo "Enviar", e o campo vazio o traz de volta; os dois arquivos colados vão à faixa com o "Enviar"; o microfone abriu uma vez só, e nada foi enviado. 4 de 4 provocações pegas (o campo que muda sem mexer no botão; a faixa que muda dizendo que não tem anexo; o campo à mostra com a barra; o campo que não volta com o foco).
  - As provocações rodaram pelo `provocar-lote.ps1` (muda, roda o teste, restaura e confere o hash): 5 de 5 pegas, todas restauradas.
- **A linha da foto do grupo:** as 12 provocações do lote A foram pegas (`740cb89`, registro `2026-11-15-14`), mas a linha do `TODO.md` dizia "3 de 3" e a do `indice.md` dizia que as outras 9 esperavam o disco: as duas dizem agora "12 de 12".
- **O 4.5 com o Garage** (o download só pede outra URL no 403 do MinIO; no Garage a URL vencida volta 400, achado pelo lote A) não foi mexido: fica para a rodada 4.

## Como foi verificado
- `ferramentas/verificar.ps1` na `iron` juntada (o `find … -exec touch` antes de cada comando cargo):
  - logo depois dos três merges: formatação, *clippy* com `-D warnings` e o de produção ok; `cargo test --workspace` com **1113 passaram, 0 falharam, 36 ignorados**, em 147 binários (268 s); `cargo deny check` ok; 307 s;
  - de novo no fim, com os dois testes da junção: tudo ok, com **1115 passaram, 0 falharam, 36 ignorados**, em 147 binários (271 s); `cargo deny check` ok (`advisories ok, bans ok, licenses ok, sources ok`); 301 s.
  - A rodada 2 tinha terminado com 1003, 0 e 30 (os 6 ignorados novos são as fotos dos lotes).
  - Nenhum intermitente falhou nas duas rodadas (`mensagens_do_chat`, `menu_oculto`, `conversas`, o dos *links* e os *doctests* passaram de primeira). Nenhum prazo foi mudado nem teste desligado.
- Os testes novos sozinhos, com as provocações acima.
- **As fotos** (`target/fotos/`, refeitas na `iron` juntada pelos testes ignorados e olhadas uma por uma):
  - C: `menu-do-campo.png` (o menu em cima do campo, com os quatro itens, os atalhos e o separador) e `soltar-arquivos.png`;
  - A: `chat-gravar.png` (o microfone no campo vazio), `chat-gravacao.png` e `chat-gravacao-pausada.png` (a barra no lugar do campo, sem o menu nem o "+" por cima), `chat-mais.png` (o menu do "+" com "Arquivo" e "Câmera", em cima do campo), `camera-ao-vivo.png`, `camera-previa.png` e `grupo-imagem.png`;
  - B: `video-no-chat.png`, `visualizador-video.png`, `visualizador-video-sem-codec.png`, `midia-so-ao-clicar.png`, `visualizador-office-planilha.png` e `visualizador-office-texto.png`;
  - as da rodada 2 que tocam o mesmo chat: `chat-bolha-com-tudo.png`, `chat-bolha-com-tudo-outro.png`, `imagens-no-chat.png`, `chat-audio-parado.png`, `chat-audio-tocando.png`, `chat-audio-transcricao.png`, `chat-audio-onda.png`, `chat-audio-sequencia.png`, `visualizador.png`, `visualizador-com-legenda.png`, `anexos-no-campo.png`, `envio-na-bolha.png` e `envio-fechar.png`; e a da junção da rodada 1, `pastas-e-envio.png`.
  - Nada cortado, sobreposto nem fora do lugar pela junção: o campo com o "+", o texto e o microfone (ou o "Enviar", com texto ou arquivos na faixa) igual em todas as fotos do chat; a barra da gravação e o menu do campo nunca aparecem juntos; cada bolha só mostra o que é seu (o vídeo com o "play", a imagem com a hora, o áudio no player, o "Clique para abrir"/"Clique para carregar" só na imagem e no vídeo). Nenhuma correção visual foi precisa.

## Decisões
- Os gerados não foram juntados à mão: cada merge ficou com um lado, e o gerador refez tudo depois.
- A foto do grupo não espera o clique da mídia só ao clicar: o web só segura a imagem e o vídeo das bolhas.
- A minha imagem confirmada passa à origem do servidor e, com a opção ligada, espera o clique como a de qualquer pessoa: é o que o web faz (o `localUrl` sai depois do envio). Não mudou.

## Pendências / próximos passos
- **O download da 4.5 com o Garage:** a URL vencida volta 400 (não 403) e o app não pede outra (achado pelo lote A, registro `2026-11-15-14`; memória "Garage no dev"): rodada 4.
- **A S57 fora da tabela de prioridade do doc 08** (o C a pôs na tabela e no detalhe, sem lugar na lista das prioridades; a S55 e a S56 estão na 6).
- **O "Abrir no programa do sistema" do visualizador de PDF** chama o `AppLink::open_url` com o caminho da cópia; os do vídeo, do Office e do "Abrir" da linha usam o `open_app`. A cópia é a mesma, com a marca; só o caminho até o sistema é diferente: igualar.
- **As pastas de trabalho no cache:** as gravações e as fotos da câmera enviadas ficam em `cache\gravacoes` e `cache\camera` (a fila e a minha otimista leem o arquivo); o `cache\colados` do C já sai no "Limpar cache" e depois de 7 dias, e as duas do A ainda não (registros `2026-11-15-12` e `-13`): limpar do mesmo jeito, quando a mensagem já saiu.
- **O `aguardando.mp3`** não veio do web de propósito (o ID3 é de um toque de terceiro, sem licença à vista; registro `2026-11-15-21`): 👤 a licença.
- **As IR novas** esperam o Aylis: IR-56 (a gravação na memória, sem pausa), IR-57 (a câmera só em PNG e sem vídeo: o vídeo da 4.24 ⛔), IR-58 (o vídeo), IR-59 (o `DocViewer` só com texto), IR-60 (o colar do `Memo`) e IR-61 (a descrição do contador da barra de tarefas).
- **Os 👤 dos lotes** continuam nas linhas deles: a gravação de verdade tocada no web e no Android (4.9), a captura de tela de verdade (4.15), a pinça num *touchpad* (4.23), o MP4 e o WebM do web tocando (4.11), os sons com mensagens reais do web (5.2) e o piscar que para ao focar (5.6).

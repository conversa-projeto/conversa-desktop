# 2026-11-15 · 17 · Etapa 4.22: a mídia só ao clicar

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.22 e a linha nova da opção nas Configurações; FC-414; MSG-18 (doc 03 §7.10); a 4.7 (as miniaturas e o visualizador) e a 4.11 (o vídeo na bolha)
- **Branch:** `lote/2026-11-15-r3-b`
- **Commits:** `9efb8eb` (a mídia só ao clicar); a marca no `TODO.md` no commit seguinte

## Contexto
O web bloqueia a imagem e o vídeo das bolhas com a conexão lenta (o `deveBloquear` do `MessageContent.vue`, pelo `effectiveType` 2g/slow-2g do `useConexao.ts`): no lugar da mídia, um quadro com o ícone e "Toque para abrir" (imagem) ou "Toque para carregar" (vídeo), e o toque libera aquele anexo (`liberar`). A mídia local (o `localUrl` da otimista) nunca espera. O Kotlin faz o mesmo pela rede do Android (`EconomiaDados.kt`: a conexão lenta, ou a economia de dados numa rede medida). Nenhum dos dois tem uma chave numa tela.

O doc 03 §7.10 pede ao desktop uma opção manual "baixar mídia só ao clicar"; detectar a rede tarifada do Windows é opcional. A linha pede "Clique para abrir" e "Clique para carregar" (o clique, no lugar do toque).

## O que foi feito
- **A preferência (`crates/conversa-sessao/src/preferencias.rs`):** o campo `midia_so_ao_clicar` no `Preferencias` (com o `#[serde(default)]`, no fim, antes do `outras`), desligado por padrão. Vale para todas as contas, como a barra oculta. Sem migração: o arquivo de antes lê como desligado.
- **O núcleo (`crates/conversa-dados/src/nucleo.rs`):** o `midia_so_ao_clicar()` e o `definir_midia_so_ao_clicar(ligada)`, no molde do `menu_oculto`: um `AtomicBool` lido das preferências na montagem, que vale na hora; a gravação vai às preferências fora da thread da tela (`spawn_blocking`), com o valor de quando grava (o último clique ganha). Sem preferências (os testes), vale até fechar.
- **As bolhas (`app/rust/src/telas/chat/miniaturas.rs`):**
  - o `espera_o_clique(ui, origem, chave)`: a opção ligada, o anexo do servidor (o do computador, a minha otimista, nunca espera, como o `localUrl` do web), ainda não liberado e sem a miniatura na memória (o que já veio não gasta a rede);
  - a imagem que espera (a sozinha e a da bolha com texto) fica sem pedir nada: o ícone da imagem no meio, o "Clique para abrir" logo abaixo e a dica do painel com o mesmo texto;
  - o clique (e o Enter ou o Espaço) na que espera libera o anexo (`liberar_se_espera`: a extensão `Liberadas`, pela chave da origem, até fechar o app) e preenche de novo as bolhas dele, que agora baixam; o clique seguinte abre o visualizador, como antes.
- **O vídeo (`app/rust/src/telas/chat/video.rs`):** o que espera fica com o ícone da câmera de vídeo (`material:videocam`), o "Clique para carregar" e sem o "play"; o clique carrega o primeiro quadro (o download do vídeo da 4.11), e o seguinte abre o visualizador de vídeo. A chave na memória é a do primeiro quadro (`chave_do_video`).
- **O form (`app/forms/chat/chat.json`):** os rótulos `lblCliqueFotoOutro`/`lblCliqueFotoPropria` (na foto da bolha com texto) e `lblCliqueImagemOutro`/`lblCliqueImagemPropria` (na imagem sozinha): 11 pt, em `texto_secundario`, escondidos, sem pegar o clique, por cima da foto (`align: contents`) com a margem de cima de 64 px, que põe o texto logo abaixo do ícone do meio em qualquer altura (o `gap-2` do web).
- **`app/assets/icons/material.txt`:** o `videocam`, que o gerador acrescenta ao ler o código.
- **`app/locales/pt-BR.json`:** "Clique para abrir" e "Clique para carregar".
- **`docs/design/cores.md`:** a entrada da 4.22 (sem cor nova).
- **A chave nas Configurações:** a tela é o FC-804 (Etapa 8). Até lá, a opção existe no núcleo e no arquivo das preferências (`"midia_so_ao_clicar": true` em `%APPDATA%\Conversa\preferencias.json`); a linha nova ⛔ fica na 4.22.

## Como foi verificado
- **`crates/conversa-dados/tests/midia_so_ao_clicar.rs` (novo, 2):**
  - `a_midia_so_ao_clicar_vale_na_hora_e_volta_na_proxima_abertura`: desligada por padrão, e repetir o que já vale não grava; ligada, vale na hora, sem mexer na barra oculta, e fica gravada; o núcleo novo com o mesmo arquivo começa ligado; três cliques seguidos deixam no arquivo o último;
  - `o_arquivo_de_antes_comeca_desligado_e_sem_preferencias_vale_ate_fechar`: o `preferencias.json` sem o campo (com a barra oculta ligada) lê desligado e mantém o resto; sem preferências, a opção vale até fechar.
- **`app/rust/tests/midia_so_ao_clicar.rs` (novo, 3 sem janela e 1 foto),** com o banco em memória, o cache numa pasta temporária, o servidor, o armazenamento e o socket falsos e o decodificador de vídeo falso (o `video_falso` da 4.11): três mensagens do Bruno (a `praia.bmp` sozinha, "Olha a mata" com a `mata.bmp`, "E o gol" com o `gol.mp4`):
  - `com_a_opcao_a_imagem_e_o_video_esperam_o_clique_e_o_clique_baixa`: as três bolhas mostram o ícone e o texto, sem a imagem, o "play" nem o quadro, e com a dica; nada baixa só por mostrar; o clique na imagem sozinha baixa só ela e não abre o visualizador; o mesmo na da bolha com texto; o clique no vídeo traz o primeiro quadro e o "play", sem abrir o visualizador de vídeo; o segundo clique na imagem liberada abre o visualizador;
  - `sem_a_opcao_baixa_ao_aparecer_e_o_que_esta_na_memoria_nao_espera`: sem a opção, a imagem e o vídeo chegam sem clique, sem o rótulo e com a dica "Abrir a imagem"; ligada a opção depois, o chat fechado e aberto de novo (as linhas feitas do zero) mostra a imagem e o quadro do vídeo que já estão na memória, sem baixar de novo;
  - `a_minha_otimista_nao_espera_o_clique`: com a opção ligada, a imagem que sai do computador (o `PUT /anexo` parado: a otimista fica) aparece sem o rótulo, e as recebidas continuam esperando, sem download;
  - `fotos_da_midia_so_ao_clicar` (ignorado): a foto `target/fotos/midia-so-ao-clicar.png`, conferida: o ícone e o texto juntos no meio das três bolhas (a primeira versão, com o rótulo embaixo, deixava o texto longe do ícone, e o vídeo sem o ícone, até o `videocam` entrar no conjunto de ícones).
- `cargo test -p conversa -p conversa-dados -p conversa-sessao --no-fail-fast`: 612 passam, 28 ignorados (as fotos e o que espera o servidor de desenvolvimento), nenhum falha. Os *doctests* do `conversa` e do `conversa-dados` deram "can't find crate" nessa rodada (outro lote compilou no mesmo `target` no meio) e passaram rodados de novo. `cargo fmt --check`, o `cargo clippy --all-targets -- -D warnings` e o *clippy* de produção sem `unwrap`/`expect`/`panic` limpos no `conversa-sessao`, no `conversa-dados` e no `conversa`.
- **Provocações: 13 de 15 pegas** (os dois `midia_so_ao_clicar`):
  - no núcleo: a leitura das preferências sem a opção; o `swap` trocado pelo `load` (não liga); a gravação sempre desligada;
  - nas bolhas: a do computador esperando também (pega pelo teste da minha otimista, escrito depois da primeira passada, em que escapou); a opção sempre ligada; o liberado ignorado; a memória ignorada (na imagem e, no vídeo, a chave da imagem no lugar da do primeiro quadro: esta escapou na primeira passada, porque o `chat::abrir` da conversa aberta só recarrega e as linhas à mostra ficavam como estavam; o teste passou a fechar o chat e abrir de novo); o clique que não preenche as bolhas de novo; a dica de sempre na que espera; o primeiro clique abrindo o visualizador; o texto da imagem no vídeo; o rótulo do vídeo que não some depois do clique;
  - **escaparam 2:** o `#[serde(default)]` do campo tirado (equivalente: o da `struct` já cobre o campo que falta, como no `menu_oculto`); o "play" do vídeo que espera não escondido de novo (a cópia nova da linha já começa com ele escondido; só a linha reaproveitada de um vídeo já carregado para um que espera o mostraria, e os testes não montam essa troca).

## Decisões
- **Uma escolha da pessoa, não a detecção:** o doc 03 §7.10 pede a opção manual. Detectar a rede tarifada (o custo da conexão do Windows) é opcional e não foi feito; pode entrar depois no mesmo `espera_o_clique`.
- **A galeria do visualizador, aberta pela pessoa, mostra as miniaturas:** o web só bloqueia na bolha (o `deveBloquear` é do `MessageContent.vue`), e o desktop segue o web. Abrir o visualizador numa imagem liberada traz as miniaturas das outras imagens da conversa (e, com elas na memória, as bolhas delas deixam de esperar).
- **O liberado vale até fechar o app**, pelo anexo (o mesmo anexo noutra mensagem também baixa); o web guarda por bolha (o `liberados` do componente). O que já está na memória não espera: não gasta a rede.
- **O vídeo no fundo da bolha:** o web pinta o quadro do vídeo bloqueado de preto; aqui ele fica como a imagem, com a câmera no `icone_discreto`, sem cor nova.

## Pendências / próximos passos
- A chave da opção na tela das Configurações (FC-804, Etapa 8): ⛔ na 4.22.
- Detectar a rede tarifada do Windows (opcional).

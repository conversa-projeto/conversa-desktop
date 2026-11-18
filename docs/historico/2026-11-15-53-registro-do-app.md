# 2026-11-15 · 53 · Etapa 8.3: a tela "Registro do app"

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.3; FC-953 (a parte P1, a tela); DSK-21; FC-958 (o diagnóstico sem segredos)
- **Branch:** `lote/2026-11-15-r6-b` (da `iron`, `4995569`; rodada 6, lote B)
- **Commits:** `df2b937` (quase todo o código entrou no *wip* `534ac27`, quando a sessão terminou em 2026-11-17)

## Contexto
O registro do app (o crate `conversa-registro`, a 1.4) grava desde a Etapa 1, com a redação do `Sigilo`, os arquivos por dia na pasta do app e a limpeza dos de mais de 7 dias. A tela para ver e mandar o registro ficou para a Etapa 8 (a parte P1 do FC-953).

O web não tem essa tela. O Kotlin tem a `RegistroTela.kt` (`feature/config`) e o `RegistroTelaTest.kt`:
- a explicação ("fica só neste aparelho…"), o período e o tamanho;
- "Só avisos e erros", "Atualizar", "Compartilhar" (o diagnóstico) e "Apagar" (com confirmação);
- as últimas entradas, a mais nova em cima, com a faixa da cor do nível à esquerda e o texto em fonte fixa;
- o momento curto (`31/10 15:46:12`) e o tamanho legível (`121 B`, `55 kB`, `4,1 MB`).

A aba "Registro do app" das Configurações (8.2) estava com o "Em desenvolvimento".

## O que foi feito
- **O form `frmRegistroDoApp`** (`app/forms/configuracoes/registro.json`, novo; registrado no `app/Conversa.aylisproj` sem criação automática):
  - **o topo:** a explicação ("Fica só neste computador, por até 7 dias. Não guarda senhas, tokens nem o texto das mensagens…"), o "Desde dd/mm/aaaa · tamanho" e a linha das ações: "Só avisos e erros" (botão marcável, o estilo `filtro_historico` da 6.16) à esquerda; "Atualizar", "Abrir pasta", "Copiar diagnóstico" e "Apagar o registro" (o estilo `perigo`) à direita; o aviso do resultado (copiado, a pasta que não abriu) e a nota "Na tela, a mais nova fica em cima (no máximo 1.500). A pasta do registro tem tudo.";
  - **a lista:** uma `VirtualList` com a linha da entrada: a faixa do nível (erro e falha em `erro`, aviso em `aviso_conexao`, informação em `primaria`, as outras sem faixa, como o Kotlin) e o texto no estilo `mono` do Aylis. A altura de cada linha segue as linhas da entrada (a pilha de um erro), até 40;
  - **o vazio:** "Nada registrado ainda.".
- **As regras** (`app/rust/src/telas/configuracoes/registro/mod.rs`, novo):
  - `ler`: as últimas 4.000 linhas dos arquivos, agrupadas em entradas (o `agrupar_entradas` do `conversa-registro`), no máximo 1.500, a mais nova primeiro, com o texto de cada entrada passado de novo pelo `Sigilo`; o dia do arquivo mais antigo e o tamanho de todos;
  - `eh_problema` (`W`, `E` e `A`), `visiveis`, `momento_curto`, `tamanho_legivel`, `dia_curto`, `texto_da_entrada`;
  - `diagnostico`: "Diagnóstico do Conversa", o app e a versão, o sistema (a plataforma e a versão do Windows, sem o nome do computador), o servidor salvo, o período e o tamanho do registro, e as últimas 300 entradas (as do filtro, se ligado), da mais antiga à mais nova. **O texto inteiro passa pelo `Sigilo` no fim**: os segredos em uso (o token da sessão), o `Bearer …` e os valores das chaves sensíveis.
- **A ligação** (`app/rust/src/telas/configuracoes/registro/ligacao.rs`, novo):
  - o form entra no `pnlRegistroEmbutido` da aba na primeira vez que ela aparece e lê de novo a cada vez (e no "Atualizar"). A leitura vai ao disco fora da thread da tela (o `spawn_blocking` do núcleo), depois de descarregar a fila do registro; uma geração descarta a leitura velha;
  - **"Abrir pasta":** pelo `AppLink::open_app` do Aylis, o `LinkService` da plataforma (o Explorer no app; o falso nos testes). A recusa vira aviso, sem o caminho no registro (ele tem o nome do usuário);
  - **"Copiar diagnóstico":** pelo `ClipboardService` da plataforma (a área do Windows no app; a falsa nos testes). No registro, só o fato;
  - **"Apagar o registro":** a confirmação na variante perigo do `frmConfirmacao` ("Apagar todo o registro deste computador? Não dá para desfazer."); o "Apagar" descarrega a fila, apaga os arquivos (o `apagar_tudo`) e lê de novo;
  - sem o registro (o app em que ele não ligou), a aba mostra o vazio e os botões desligados.
- **Os handlers** (`app/rust/src/forms/configuracoes/registro.rs`, novo): os cinco botões e o `on_bind` da lista.
- **As Configurações** (`app/forms/configuracoes/configuracoes.json`, `app/rust/src/telas/configuracoes/mod.rs` e `ligacao.rs`): o `lytAbaRegistro` com o `pnlRegistroEmbutido`; a aba Registro do app passa a ter tela.
- **`app/rust/Cargo.toml`:** o `tracing-subscriber` (do *workspace*) nas dependências de teste, para o teste do diagnóstico ligar o registro como assinante do processo, como o `main`.
- **`app/locales/pt-BR.json`:** os 12 textos novos, em ordem.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`.

## Como foi verificado
- **`app/rust/src/telas/configuracoes/registro/mod.rs` (4):** o tamanho em bytes abaixo de 1 kB e o momento curto (os do `RegistroTelaTest.kt`); o filtro e o texto da linha; o diagnóstico da mais antiga à mais nova, com o filtro, sem servidor e vazio, e sem o token guardado, a senha num JSON e o `Bearer`.
- **`app/rust/tests/registro_do_app.rs` (novo, 2 sem janela e as fotos):** com o banco em memória, o socket falso, um servidor falso, o registro numa pasta do teste, o Explorer falso e a área de transferência falsa:
  - `a_aba_mostra_as_entradas_filtra_abre_a_pasta_copia_e_apaga`: as quatro entradas, a mais nova em cima, com o momento curto e a pilha do erro na entrada dele; o "Desde"; o "Só avisos e erros"; o diagnóstico copiado (o cabeçalho, o filtro, a ordem); o "Abrir pasta" com a pasta do registro e a recusa; o "Atualizar"; o "Cancelar" que não apaga e o "Apagar" que deixa o "Nada registrado ainda.";
  - `sem_o_registro_a_aba_fica_vazia_e_os_botoes_desligados`;
  - `fotos_do_registro` (ignorado; roda com `--ignored`): `target/fotos/registro-do-app.png` (com entradas) e `registro-do-app-vazio.png`.
- **`app/rust/tests/diagnostico_sem_segredos.rs` (novo, 1, num binário só dele):** o registro do app como assinante do `tracing` do processo, como no `main`; o login (a senha e o token do `login.json`), a lista e as mensagens de uma conversa aberta com um texto que só existe nelas; linhas cruas que escapassem da redação (o token num `Authorization`, a senha num JSON, o token solto) e o texto num campo e o token numa mensagem pelo `tracing`. O diagnóstico copiado tem o cabeçalho e as entradas, e **nenhum** token (nem um pedaço), senha ou conteúdo; a lista da aba também não.
- **`app/rust/tests/configuracoes.rs`:** a aba Registro do app mostra o conteúdo dela, e não mais o "Em desenvolvimento".
- **Provocações: 12, e 12 pegas** (cada arquivo restaurado e o hash conferido), depois de um acerto no teste: o filtro que deixa as informações; a lista na ordem do arquivo; o diagnóstico do mais novo ao mais antigo; o diagnóstico sem o `Sigilo` no fim (pego pelo teste das regras); a leitura sem o `Sigilo` (pego pelo `diagnostico_sem_segredos`, na lista da aba); a área de transferência com o texto vazio; a pasta errada no "Abrir pasta"; o "Apagar" que não apaga; a leitura velha que entra no lugar da nova; o "Apagar o registro" ligado sem entradas; a aba sem o registro embutido. **A primeira volta deixou uma viva:** o "Cancelar" que apagaria. O teste conferia os arquivos logo depois de a confirmação fechar, antes de o apagar (fora da thread da tela) chegar ao disco. Agora ele dá 300 ms ao disco e confere os arquivos e a lista; provocada de novo, pega.
- **A bateria do bloco** (2026-11-18): `cargo fmt --check`; o *clippy* de produção (sem `unwrap`/`expect`/`panic`) sem aviso; o `cargo test -p conversa --no-fail-fast`: 465 passaram, nenhum falhou, 40 ignorados (as fotos). O *clippy* com `-D warnings` de todos os alvos achou dois avisos (um `unwrap_or_else(Sigilo::new)` e uma lista sem recuo num comentário do teste), acertados; depois dele, o *clippy* dos dois tipos ficou limpo e os testes do bloco (`registro_do_app`, `diagnostico_sem_segredos`, `configuracoes`, `textos_e_cores`) passaram de novo.
- **Os *doctests* do app não rodaram** (o app não tem nenhum): no `target` comum, o `cargo test --doc` refaz o `conversa-modelo` só com o `.rmeta` e o `rustdoc` pede o `.rlib` com o mesmo nome ("extern location … does not exist"), também com o outro lote parado. Na 8.2, passaram na terceira volta.

## Decisões
- **O "Abrir pasta" e o "Copiar diagnóstico" pelos serviços da plataforma do Aylis** (o `LinkService` e o `ClipboardService`), que já são *traits*: o app usa os do Windows, e os testes põem os falsos no `ui.services_mut()`. Nenhum teste abre o Explorer nem usa a área de transferência de verdade.
- **O diagnóstico na área de transferência**, e não num arquivo: o "Compartilhar" do Kotlin vira o "Copiar diagnóstico" do pedido, para colar numa conversa com quem vai investigar. A pasta inteira fica no "Abrir pasta".
- **Duas barreiras no diagnóstico:** cada entrada já passou pelo `Sigilo` ao ser gravada e passa de novo ao ser lida; o texto inteiro passa mais uma vez no fim. Uma linha que tenha escapado (de antes de o token ser guardado, de uma biblioteca) não sai.
- **Sem o nome do computador no diagnóstico:** o `PATCH /dispositivo` o manda ao servidor, mas o texto vai para outra pessoa.
- **As cores das faixas do Kotlin**, com os nomes da paleta (o aviso no `aviso_conexao`, como o `avisoConexao` do Kotlin).

## Pendências / próximos passos
- **FC-958 da Etapa 8** (a linha "Segurança" do fim da etapa): o "diagnóstico sem segredos" está provado aqui; a linha junta outros itens (8.5, 8.7, 8.17, 8.19) e fica para o fecho da etapa.

## App legado (remendos opcionais)
_(nada)_

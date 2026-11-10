# 2026-11-10 · 15 · Etapa 2.6: lista de conversas

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-204 (e partes da FC-208, FC-218, FC-219 e FC-224); TODO 2.6, a 2.24, a 2.25 e a primeira parte da 2.11; CON-01; S16, S17. Iron: IR-34 (nova, P3)
- **Branch:** `iron`
- **Commits:** a preencher; as marcas do TODO no commit seguinte

## Contexto
É o sexto item da Etapa 2: a lista de conversas à esquerda, assim que a conta abre.
- Os dados vêm do banco local, e o `GET /conversas` troca a cópia local.
- A lista é uma `VirtualList` com a linha desenhada no form.
- O tempo real (o socket, a 2.7) e os sinais de presença (2.15), digitando e gravando ainda não chegam. A tela já sabe mostrá-los: os sinais entram por uma função só, que o exemplo usa.

Referências:
- **Kotlin (`reescrita`):**
  - `core/model` `ListaConversas.kt`, `Texto.kt` e os testes `ListaConversasTest.kt`/`TextoTest.kt`;
  - `core/data` `ConversasRepositorio.kt`;
  - `feature/conversas` `ConversasViewModel.kt` e `ConversasTela.kt`.
- **Web:**
  - `components/ChatSidebar.vue`: os pontinhos com a dica "Digitando..."/"Gravando áudio...", o "📊 Votação", o ícone de grupo;
  - `utils/formatters.ts` e `utils/codeBlocks.ts`.
- **Contrato:** doc 01 §11.2, o `ultima_mensagem_texto`; doc 08 S16 (a prévia montada no cliente) e S17.

## O que foi feito
- **`conversa-modelo`:**
  - `texto.rs` (novo), as regras de texto das prévias, portadas do web pelo Kotlin:
    - a menção `@[Nome](id)` vira `@Nome`;
    - o bloco de código (3 ou mais crases, com a linguagem opcional) vira "Código (linguagem)";
    - os espaços se juntam;
    - a leitura é feita à mão, sem `regex`.
  - `lista.rs` (novo), as regras da lista:
    - a prévia (`PreviaConversa`: sem mensagens, imagem, figurinha, votação, sem texto, texto). Nunca mostra o caminho do arquivo: o servidor manda `""` para anexo e chamada;
    - o rótulo da hora (`RotuloData`): hoje `HH:mm`, "Ontem", antes `dd/MM/aa`, pela **data** e não por 24 h (FMX #82);
    - a ordem: as fixadas pela `fixada_ordem`, depois a última mensagem desc, e as sem mensagem pelo id desc;
    - as seções (`separar_secoes`): as principais, "Chamadas (N)" (o chat de ligação não fixado) e "Arquivadas (N)";
    - o contador zerado nas arquivadas.
- **`conversa-dados`:**
  - `conversas.rs` (novo), o `ConversasRepositorio` (`Nucleo::conversas()`):
    - segue o banco: a cada escrita na tabela `conversa` (aviso `ao_mudar`), a lista é relida e publicada;
    - `carregar` mostra a cópia local antes da rede;
    - `atualizar` faz o `GET /conversas` e troca a cópia local. O erro volta para a tela, e a lista de antes fica;
    - `assinar_carregada` diz se a primeira carga da sessão já terminou, para separar "carregando" de "nenhuma conversa".
  - `mapeadores.rs`: `entidade_para_conversa`, da linha da tabela para o domínio.
  - `fim.rs`: o fim da sessão (2.4) limpa a lista, e a próxima sessão começa carregando.
- **App, o visual todo no form e no tema:**
  - `forms/conversas/conversas.json` (novo, o `frmConversas`): o painel de estado e a `lstConversas` (`item_height` 54). A linha `pnlLinha` traz:
    - o cabeçalho de seção (`pnlSecao`): a seta fechada ou aberta e o nome em maiúsculas;
    - o item (`pnlItem`): o lugar do avatar, o título, a hora, o alfinete, o ícone de grupo (`fluent:people`, dica "Conversa em grupo"), a prévia, o contador (`Badge` `nao_lidas`) e os pontinhos de digitando e de gravando (`ActivityIndicator` `dots`, com as dicas do web);
    - o divisor.
  - `themes/conversa-claro.json`: os estilos `Panel.item_lista` e `Panel.secao_lista` (o fundo `item_pressionado` no *hover* e no clique) e o `Badge.nao_lidas`.
  - `Conversa.ironproj`: o `frmConversas`, criado pelo código.
  - "Gerar código" pela IDE (MCP `iron-sessao`), com o projeto fechado antes e depois:
    - gerou `generated/components/forms/conversas.rs`, as classes `ActivityIndicator`, `Icon` e `VirtualList`, e o `app/code-sync.json`;
    - gerou também `assets/icons/fluent.txt`, o pacote de ícones Fluent, licença MIT, com o cabeçalho da licença;
    - a junção `app/.iron/sdk` foi refeita para a `iron-conversa` duas vezes, com o `cargo fmt` depois.
  - 14 textos novos no `locales/pt-BR.json`.
- **App, o código:**
  - `telas/conversas/mod.rs` (novo), o `ConversasViewModel`:
    - junta a lista, a carga, o controle (atualizando, erro, seções abertas) e os sinais num `EstadoDaTela<Vec<LinhaDaLista>>`;
    - `iniciar` lê a cópia local e vai ao servidor;
    - `atualizar` é o "Tentar de novo";
    - `alternar(secao)` abre ou fecha uma seção;
    - `definir_sinais` recebe a presença, o digitando e o gravando;
    - o gravando tem prioridade sobre o digitando;
    - a presença só aparece na direta;
    - o alfinete fica escondido nas arquivadas.
  - `telas/conversas/ligacao.rs` (novo):
    - embute o `frmConversas` no `pnlLista` da principal;
    - põe o `AvatarConversa` (classe do app, 1.6) no modelo da linha, antes das cópias. É a única peça criada pelo código, e o motivo está no registro `2026-11-09-18` (IR-31);
    - mostra o estado pelo `PainelDeEstado` (o vazio é "Nenhuma conversa ainda");
    - preenche cada linha no `on_bind`, com a altura de cada uma tirada do form: a do item e a do cabeçalho com o divisor;
    - liga o clique do cabeçalho a cada preenchimento, porque as cópias não levam o que foi ligado ao modelo.
  - `forms/conversas.rs` (novo): o `Data` (a tela e as linhas) e o `lstConversas_bind`.
  - `telas/principal/ligacao.rs`: a conta abre a lista, e o login a tira.
  - `componentes/estado.rs`: o título do erro (`TextosDoEstado::erro` e `PainelDeEstado::erro_com_titulo`):
    - com ele, a mensagem vai para o texto do `EmptyState`, que quebra linha. O título do `EmptyState` não quebra (IR-34);
    - a lista usa "Erro ao carregar", porque com 290 px "O servidor encontrou um erro. Tente de novo." saía cortada no título;
    - as outras telas seguem com a mensagem no título, como no Kotlin.
  - `Cargo.toml` do app: a feature `sync` do `tokio`, para o `select!` que junta os sinais.
- **Testes que já existiam:** o login, o cadastro e o fim da sessão (`tela_de_login.rs`, `tela_de_cadastro.rs`, `fim_da_sessao.rs` e o exemplo `tela_de_login`) respondem ao `GET /conversas` com `[]` fora da fila. Sem isso, a lista aberta pela conta tomaria a resposta preparada para outro pedido.
- **Exemplo novo** `examples/lista_de_conversas.rs`: a lista numa janela de verdade, com o servidor falso, 9 conversas com datas relativas a agora (os três rótulos da hora) e sinais de mentira. Grava:
  - `lista-1280x800.png` e `lista-720x480.png`;
  - `lista-secoes-1280x800.png`;
  - `lista-vazia-1280x800.png` e `lista-erro-1280x800.png`.
- **Doc 09:** a IR-34, o título do `EmptyState` numa linha só (P3, com o contorno).

## Como foi verificado
- `crates/conversa-modelo`:
  - `texto.rs`, 6 testes: a menção, o código com a linguagem, os blocos, a cerca no fim da mensagem, o bloco interno e os espaços;
  - `lista.rs`, 7 testes, os casos do `ListaConversasTest.kt`: a prévia de cada tipo, a mensagem oculta, a ordem, as sem mensagem, o rótulo (com a madrugada, ontem cedo a mais de 24 h e a virada do ano) e as seções.
- `crates/conversa-dados/tests/conversas.rs`, 6 testes:
  - o `GET /conversas` chega ao banco e à tela;
  - qualquer escrita no banco chega à lista;
  - a cópia local aparece antes da rede;
  - o erro volta para a tela, e a lista de antes fica;
  - sem banco, a lista fica na memória;
  - sair da conta esvazia a lista, e a próxima sessão começa carregando.
- `app/rust/src/telas/conversas/mod.rs`, 3 testes de unidade:
  - as seções ficam no fim, fechadas, e abrem com as conversas delas;
  - o item leva o grupo, o alfinete, o contador e os sinais;
  - o estado da lista vazia segue a carga.
- `app/rust/tests/lista_de_conversas.rs`, 4 testes sem janela:
  - a conta abre a lista com as conversas do servidor em ordem (o título, a prévia, o contador, o alfinete, o grupo e "[Arquivadas (1)]"); o clique abre a seção e a conversa dela aparece, e o segundo clique fecha;
  - sem conversas, aparece o vazio;
  - o erro da carga mostra "Erro ao carregar", com a mensagem embaixo, e o "Tentar de novo" carrega de novo;
  - sair da conta tira a lista.
- `app/rust/tests/textos_e_cores.rs`: os textos novos no catálogo.
- Provocações (`provocar-2-6.js` no rascunho da sessão), cada uma desfeita com a data nova e conferida pelo hash. As 8 foram pegas:
  - a ordem sem as fixadas primeiro;
  - o rótulo por 24 h em vez da data (pegou só depois do caso novo de ontem cedo);
  - a lista sem o aviso do banco;
  - o fim da sessão sem limpar a lista;
  - a conta sem abrir a lista;
  - o alfinete sempre escondido;
  - as seções sempre abertas;
  - as linhas fora do `Data` do form.
- As capturas do exemplo foram conferidas antes da correção do erro:
  - as fixadas em cima, com o alfinete;
  - "Ontem" e `dd/MM/aa`;
  - "Ana: Código (kotlin)", "oi @Ana, tudo certo para amanhã?", "Imagem", "📊 Votação", "Figurinha", "Anexo ou chamada", "Sem mensagens";
  - o emoji do grupo no avatar;
  - os contadores, o título longo cortado com "...";
  - as seções fechadas e abertas, a janela mínima e o vazio.

  Foi nessa conferência que apareceu o título do erro cortado.
- A captura do erro **depois** da correção ficou para depois (ver Pendências). A correção está conferida pelo teste de tela: título e texto.
- `ferramentas\verificar.ps1`:
  - a formatação, o *clippy*, a produção sem `unwrap` e o `cargo deny` passaram;
  - nos testes, falhou 1, o `conversa-sistema` `eventos::a_rede_confere_depois_da_rajada_e_avisa_so_a_mudanca`, da 1.x e fora da 2.6. O aviso da rede, que passa pela janela escondida de mensagens, não chegou em 5 s, com a sessão do Windows lenta (ver Pendências);
  - sozinho, esse teste passou 3 vezes em 3 (4 s cada), e o `cargo test --workspace` repetido passou inteiro.

## Decisões
- **A lista segue o banco**, como o Room no Kotlin: a tela não guarda cópia própria, e tudo o que escrever na tabela (a 2.7, o socket) chega sozinho.
- **As seções ficam logo depois da lista**, como no Kotlin. O web as prende ao pé do painel (`mt-auto`). Fica como diferença anotada: a rolagem da `VirtualList` é uma só, e o cabeçalho preso ao pé pediria uma linha de enchimento recalculada a cada mudança de tamanho.
- **As seções começam fechadas** a cada sessão, como no web e no Kotlin.
- **Digitando e gravando são só os pontinhos**, com o texto na dica, como no web (`ChatSidebar.vue`). A prévia continua à mostra.
- **A foto do avatar fica para a Etapa 4** (o download de anexos): por enquanto, a inicial ou o emoji do grupo.
- **O clique no item (abrir a conversa) entra com a tela de chat** (FC-300, Etapa 3).

## Pendências / próximos passos
- **A captura do erro depois da correção.** A sessão do Windows ficou lenta depois da espera das 10:18:
  - um console novo levava segundos ou não abria;
  - o Bash não conseguia criar processos;
  - os serviços DCOM passavam do tempo (eventos 10010 desde as 10:14);
  - a janela do exemplo não chegava a aparecer: ficava invisível e "não respondendo".

  Os testes sem janela passaram. Refazer as capturas (`cargo run -p conversa --example lista_de_conversas -- --capturas target/capturas/lista`) com a máquina normal. Se a janela continuar sem aparecer depois de reiniciar, investigar como pendência do Iron.
- 👤 A comparação lado a lado com o web nos casos do doc 03 CON-01 (as capturas do desktop estão feitas).
- A 2.7 traz o tempo real; a 2.15, a presença; o digitando e o gravando chegam com o socket (2.7).
- 9.5: o pacote de ícones Fluent (MIT) nos avisos de terceiros.

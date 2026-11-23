# 2026-11-22 · 67 · Etapa 7.8: ir para a mensagem

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.8 (as quatro linhas) e 3.22 (o "Ver na conversa" da não carregada); o `?mensagem=` da 3.13 e da 5.8; FC-505; MSG-06
- **Branch:** `lote/2026-11-22-r7-c` (da `iron`, `c6d325e`; rodada 7, lote C)
- **Commits:** `ffb457e` (o código, no *wip* da sessão que terminou em 2026-11-22) e `c02ee8c` (fecha o bloco com este registro); as marcas no `TODO.md` no seguinte (`50ef4b6`); o id fora do registro do `trazer_ate` e o `protocolo_registro` em 2026-11-23, depois da 7.11 (o hash no commit seguinte)

## Contexto
O chat já mostrava as citações (7.4, 7.7), a pasta aberta tinha o "Ver na conversa" (3.22) e o `conversa://conversa/<id>?mensagem=<id>` abria a conversa (3.13, 5.8), mas nenhum dos três ia à mensagem: a citação não tinha clique, o "Ver na conversa" só centralizava a que o chat já tinha carregado, e o `?mensagem=` era ignorado. O web vai à mensagem pelo `irParaMensagem` do `useScrollManager.ts` (o contexto 30/30, o `scrollIntoView` no meio e a faixa `bg-surface-800/15` por 1,5 s), o `carregarContextoMensagem` do `stores/chat.ts` tenta o 120/120 quando o 30/30 não a traz, e o `App.vue` mostra o erro "Não foi possível localizar esta mensagem no contexto da conversa." (sem acento lá); o Kotlin traz ao banco as páginas até ela (`MensagensRepositorio.trazerAte`, no máximo 20) e destaca (`chegouNaMensagem`).

## O que foi feito
- **`crates/conversa-dados/src/mensagens.rs`:** o `MensagensRepositorio::trazer_ate(conversa, mensagem)`:
  - o id ≤ 0 (a marca do id local) não pede nada, e a que já está no fluxo do banco (da conversa, fora das respostas de postagem) devolve `true` sem rede;
  - o contexto 30/30 (`CONTEXTO`) e, sem ela, o 120/120 (`CONTEXTO_AMPLO`), como o web, só para saber se ela existe; a que não vem (ou vem de outra conversa: a referência de outra conversa é só um cursor de data no servidor) devolve `false`, e nada é gravado;
  - a conversa sem nada no banco traz as recentes antes;
  - se o contexto alcança a primeira salva, ele é gravado (sem buraco); senão, as páginas de 99 (`PAGINA_DO_SALTO`) descem da primeira salva até ela, como o Kotlin, no máximo 20 (`MAXIMO_DE_PAGINAS_DO_SALTO`, o `MAXIMO_PAGINAS_SALTO` do Kotlin). O banco é a fonte da tela e o `carregar_anteriores` segue da primeira salva: um contexto solto deixaria um buraco que ninguém enche;
  - tudo na geração do banco de quando começou (`trazer_na_geracao`, o `no_banco_da_conta`): a resposta que chega depois de a conta sair não é gravada. O `trazer` passou a usar o mesmo caminho.
- **`crates/conversa-dados/src/lib.rs`:** as quatro constantes no `pub use` do `mensagens`.
- **`app/rust/src/telas/chat/mod.rs`:**
  - o `EventoDoChat::IrPara(mensagem)` e o texto do erro (`nao_localizada`, o do web acentuado, no `pt-BR.json`);
  - o `ChatViewModel::ir_para_mensagem`: espera a primeira carga, traz ao banco, espera a lista em dia (`EmDia`) e avisa; a que não está no contexto vira o erro do web na faixa do chat, e a rede que falhou, o texto dela. Um salto novo para o anterior, e o `Drop` para o que estiver no caminho;
  - o `pub mod salto`.
- **`app/rust/src/telas/chat/salto.rs`** (novo): a tela do salto.
  - `ir_para_a_mensagem(ui, mensagem)`: a que já está na lista vai na hora; a outra vai ao ViewModel. O id ≤ 0 não vai, venha de onde vier;
  - a que espera (`Salto::pendente`, no `Data` do form) vai ao meio da lista (`VirtualList::scroll_to_item` com `ScrollAlign::Center`, IR-01) quando a lista com ela chegar e a abertura já tiver posto a lista no lugar (`depois_da_lista`, chamado do `mostrar_as_mensagens`);
  - o destaque: a linha inteira (o `pnlMensagem`, da largura da lista, como a faixa do web) no estilo `Panel.mensagem_destacada` do tema por 1,5 s, `Panel.mensagem_destacada_sumindo` por 0,35 s e de volta ao `Panel.mensagem_do_chat`, pelo `tmrDestaque` do form; a linha refeita no meio (o `on_bind`, `preencher`) fica com o estilo da vez; outro salto tira o destaque do anterior;
  - o clique num nível da citação (`clicou_na_citacao`): a resposta é sempre desta conversa; a encaminhada vai só se a conversa dela é esta ou está na lista da conta (W `navegavel`), e a de outra conversa abre aquela (`abrir_na_mensagem`, o caminho do clique na linha) e vai à mensagem (W `open-message`). O nível que não vai fica com o cursor normal, e o que vai, com a mão (no `on_bind`).
- **`app/forms/chat/chat.json`:**
  - os dez painéis dos níveis da citação (`pnlCitacao`, `pnlCitacao2` a `pnlCitacao5`, `Outro` e `Propria`): o `hit_test: false` virou o `on_click: pnlCitacao_click`;
  - o `pnlMensagem` passou do `fill`/`stroke_width`/`radius` escritos ao estilo `mensagem_do_chat` (o mesmo visual: sem fundo, sem borda, sem canto), para o salto trocar o estilo e não a cor;
  - o `tmrDestaque` (um `Timer` de um disparo, desligado), no fim do form, depois do `tmrVirada`. Nada mudou de nome nem de lugar.
  - O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (e `cargo fmt -p conversa` depois); o `material.txt`, que ele reescreve com outro fim de linha, ficou de fora.
- **`app/themes/conversa-claro.json`:** os estilos `Panel.mensagem_do_chat`, `Panel.mensagem_destacada` (`texto_titulo/15`) e `Panel.mensagem_destacada_sumindo` (`texto_titulo/7`), no fim.
- **`app/rust/src/forms/chat/chat.rs`:** o `Data::salto`, o `salto::preencher` no `lstMensagens_bind` e o `pnlCitacao_click`.
- **`app/rust/src/telas/chat/ligacao.rs`:** o `salto::ligar` (o `tmrDestaque`) na abertura, o `IrPara` no `ao_evento`, o `depois_da_lista` e o `com_o_chat` visível no crate.
- **`app/rust/src/telas/chat/citacao.rs`** (os modelos dos níveis visíveis no crate) e **`marcas.rs`** (o `mostrar_a_mensagem` da 3.22 saiu: o salto faz o mesmo e mais).
- **`app/rust/src/telas/pasta_aberta/ligacao.rs`:** o "Ver na conversa" fecha a pasta, foca o campo e vai à mensagem pelo salto (a que o chat não carregou também).
- **`app/rust/src/telas/principal/links.rs`:** o `?mensagem=` do link (3.13, o `conversa://` da 5.8) vai à mensagem depois de abrir a conversa; o registro diz só se havia mensagem e se o salto foi, sem os ids.
- **Testes:** `crates/conversa-dados/tests/ir_para_a_mensagem.rs` e `app/rust/tests/ir_para_a_mensagem.rs` (novos), um teste novo no `app/rust/tests/pasta_aberta.rs` (com o servidor do contexto) e a mensagem de um `assert` do `protocolo_conversa.rs`.

## Como foi verificado
- **`conversa-dados`** (`tests/ir_para_a_mensagem.rs`, 7, com o `ServidorHttpFalso`, a `ConversaFalsa` e o banco em memória): a que já está no banco e o id ≤ 0 não pedem nada; o contexto que alcança a primeira salva é gravado; a longe vem de trás para a frente, sem buraco (as páginas 521, 423, 325, 227 e 129 depois do 30/30, e a lista de 31 a 600); a que não existe tenta o 120/120 e nada é gravado; a conversa vazia traz as recentes antes; a de outra conversa não vale; o contexto que chega depois de a conta sair não é gravado.
- **Sem janela** (`app/rust/tests/ir_para_a_mensagem.rs`, 4, com o app inteiro, o banco em memória e os servidores falsos):
  - o clique numa citação antiga (a resposta à 50 numa conversa de 600) traz as páginas, põe a 50 no meio da lista e destacada, só ela; a lista refeita no meio do destaque continua com ela destacada; o destaque fica mais claro em 1,5 s e some em 0,35 s; a citação que vai tem a mão;
  - a citada que não está no contexto mostra o erro do web na faixa (`bnrAvisoChat`), depois do 30/30 e do 120/120;
  - a encaminhada de um grupo da lista abre o grupo, na mensagem, destacada; a de uma conversa fora da lista fica com o cursor normal e o clique não faz nada;
  - o link com `?mensagem=0` e `-5` é recusado pelo `ler_link`, e o pedido com esses ids abre a conversa sem saltar nem pedir contexto; o `?mensagem=100` salta; com a 100 já na lista, o mesmo link destaca de novo sem pedir nada ao servidor.
- **A pasta aberta** (`app/rust/tests/pasta_aberta.rs`, `ver_na_conversa_com_a_que_o_chat_nao_carregou_salta_ate_ela`): a 1049, que o chat não carregou, vai ao meio do chat, destacada, pelo contexto.
- **15 provocações, 15 pegas** (`provocar-lote.ps1`, cada uma desfeita e conferida pelo *hash*):
  - no `trazer_ate` (`conversa-dados`): o id ≤ 0 aceito (P1), o contexto sempre gravado como se encostasse (P2), sem o 120/120 (P3) e só 3 páginas (P4);
  - no `salto.rs`: o salto sem destaque (P5), a mensagem no começo da lista em vez do meio (P6), o destaque que não passa à segunda etapa (P7), a encaminhada de fora da lista aceita (P8), a encaminhada aberta nesta conversa (P9) e a linha refeita sem o destaque (P14);
  - o erro "não localizada" calado no ViewModel (P10), o salto sem esperar a lista (P11) e o `tmrDestaque` sem ligação (P15), no `telas/chat`;
  - o "Ver na conversa" sem o salto (P12, pego pelo `pasta_aberta`) e o `?mensagem=` do link ignorado (P13).
  - A P14 passou na primeira rodada: os testes só olhavam a linha logo depois do salto, e o `on_bind` só conta quando a linha é refeita. Entrou o `VirtualList::refresh` no meio do destaque (o "refeita, continua destacada"), e ela foi pega. A P5 e a P6 caíram na primeira vez por causa do `target` dividido com os outros lotes (o `conversa.exe` preso e o `conversa-dados` de outro lote); de novo, foram pegas. A P11 e a P15 foram de novo com uma troca não vazia (o PowerShell 5.1 perde o argumento vazio).
- **As fotos** (`fotos_do_salto`, ignorado; `CONVERSA_FOTOS`, `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop\target\fotos`, olhadas uma a uma): `salto-antes.png` (a conversa aberta no fim, com a citação), `salto-destacada.png` (a "Mensagem 50" no meio, com a faixa cinza da largura da lista) e `salto-erro.png` (a faixa vermelha com o texto do web). A troca do `fill` do `pnlMensagem` pelo estilo não mudou o resto da linha (as fotos de depois).
- `cargo fmt`, os dois `cargo clippy` (`-p conversa-dados` e `-p conversa`: `--all-targets -- -D warnings` e a regra de produção) e `cargo test -p conversa-dados` e `-p conversa`: limpos. O `conversa-dados` passa inteiro (345; o `sincronizacao_desenvolvimento` só tem o do servidor de desenvolvimento, ignorado). O `conversa` passa com 518 e 46 ignorados (as fotos e os do servidor de desenvolvimento); na primeira rodada, o `mensagens_do_chat` saiu sem resultado e caíram um do `menu_da_conversa`, um do `midia_so_ao_clicar` (os dois pelo tempo, com 25 s e 52 s de rodada) e o `todo_texto_da_interface_esta_no_catalogo`, e os quatro passaram sozinhos em seguida. Os *doctests* do `conversa` não chegaram a rodar: três vezes o `target` dividido com os outros lotes trocou o `conversa-dados` ou o `conversa-modelo` no meio (o `extern location ... does not exist` e o `trazer_ate` de outro `conversa-dados`); ficam para a rodada inteira do fim do lote. Em 2026-11-23, com os executáveis de teste apagados, o `ir_para_a_mensagem` dos dois *crates* e o `pasta_aberta` passaram de novo, com as fotos refeitas.
- **Depois, na rodada inteira do `conversa` da 7.11 (2026-11-23):** o `protocolo_registro` (5.8) caiu: o link bom `conversa://conversa/42?mensagem=555666777` agora salta, e o id da mensagem, que o teste não deixa ir ao registro, apareceu em duas linhas. Na linha do `trazer_ate` (`a mensagem não está no contexto da conversa` e a de longe demais), o id saiu (fica só a conversa). Na linha do cliente HTTP do pedido (`GET /api/mensagens?conversa=42&mensagemreferencia=555666777&…`), ele fica: o `resumo_da_url` mostra os números da *query* de propósito, como em todo pedido, e o id já passou pela validação do link. O teste passou a aceitar só essa linha (sem o link, só no pedido do salto) e confere que o salto pediu a mensagem; o resto segue fora. Antes não tinha caído porque o pedido do salto chegava depois da janela de 300 ms do teste. Os *doctests* do `conversa` rodaram (nenhum para rodar: `0 passed`), e o `ir_para_a_mensagem` do `conversa-dados` passa (7).

## Decisões
- **As páginas até ela, e não o contexto no lugar da lista** (o web troca a lista inteira pelo contexto e pagina para os dois lados): aqui o banco é a fonte da tela, e o contexto solto deixaria um buraco entre ele e as recentes. O 30/30 e o 120/120 do web ficam para saber se ela existe (e o erro do web sai igual), e o contexto que encosta na primeira salva é gravado de uma vez (o caminho curto). Mais longe que 20 páginas (cerca de 2 000 mensagens), o erro "não localizada", como o Kotlin.
- **O destaque por estilo do tema**, como a seleção da pasta aberta (`mensagem_da_pasta_selecionada`): o código só escolhe o estilo. O `fill` escrito do `pnlMensagem` venceria o estilo, por isso saiu do form (o estilo novo tem o mesmo visual).
- **Duas etapas em vez da transição** do web (0,7 s): o Aylis não anima o fundo de um painel; o `texto_titulo/7` por 0,35 s dá o "some aos poucos".
- **A encaminhada de fora da lista não vai** (W `navegavel`): o servidor não devolve o contexto de uma conversa de que a conta não participa.
- **O registro do link** não leva o id da conversa nem o da mensagem (só se havia mensagem e se o salto foi). O `trazer_ate` também não registra o id da mensagem (ele pode ter vindo de um link de fora); só a linha do pedido no cliente HTTP o leva, como leva os números de todo pedido.

## Pendências / próximos passos
- 👤 **Teste** da 5.8 (`start conversa://conversa/12?mensagem=345` com o app aberto e com o app fechado): abre a conversa e vai à mensagem pelo mesmo `links::pedir` testado aqui, mas o `start` é uma ação real do Windows (fica com o responsável).
- 👤 A comparação visual com o web (o destaque e o erro; as fotos estão na pasta acima).
- A pesquisa na conversa (7.x, o "Pesquisar" do cabeçalho) e as notificações que abrem a mensagem (5.x) podem usar o mesmo `salto::ir_para_a_mensagem`.

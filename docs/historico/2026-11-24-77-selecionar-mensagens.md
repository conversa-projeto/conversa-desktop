# 2026-11-24 · 77 · Etapa 7.27: selecionar mensagens e pôr na pasta

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.27; FC-527; ENV-29 (com o W `d244fc8`, o clique direito na seleção)
- **Branch:** `rajada/2026-11-24-1-w07` (rajada 1, agente w07)
- **Commits:** `bfecd33` (código, testes e registro); o seguinte, com as marcas no `TODO.md`

## Contexto
Na conversa direta, a pessoa seleciona mensagens e as põe numa pasta de uma vez (as pastas são da 3.21, e as marcas nas bolhas e a pasta aberta, da 3.22). O web seleciona arrastando ao lado das bolhas e com o Ctrl + clique (`composables/useSelecaoMensagens.ts`); a barra "N selecionadas" fica no alto das mensagens, com "Pôr na pasta" e o "×" (`MessageList.vue`), e a escolhida recebe as selecionadas pelo `PUT /pasta/mensagens` (`porMensagens` do `stores/pastas.ts`). O `d244fc8` do web acrescentou o clique direito na linha selecionada (`repassarCliqueDireito`). O Kotlin seleciona pelo "Selecionar" do menu da mensagem (`PastasViewModel.selecionar`, `BarraDeSelecao`).

O repositório já tinha o `PastasRepositorio::por` (de 500 em 500, só ids > 0, com as marcas e a releitura da lista), da 3.22. Este bloco traz a tela.

## O que foi feito
- **`app/rust/src/telas/chat/selecao.rs` (novo):**
  - a `Selecao` (as selecionadas na ordem da escolha): o `selecionar` do menu (sem repetir), o `alternar` do Ctrl + clique e o `limpar`; só ids > 0;
  - o `linha_com_menu_mais_perto` (W `repassarCliqueDireito`): na linha selecionada, a selecionada com menu mais perto, ela mesma se tiver; no empate, a de cima;
  - a seleção fica no `Ui` (como o menu da mensagem), presa ao form do chat que a criou: outro chat começa vazio;
  - só na direta (`telas::pastas::e_direta`), como o painel das pastas;
  - a **barra** (`frmSelecaoNoChat`) é criada dentro do `lytMensagens` do chat na primeira seleção, com `align` `contents` e o `hit_test` do form desligado: só a pílula recebe o mouse, e o resto deixa o clique e a roda chegarem à lista. Ela sai com o chat;
  - a **linha selecionada** ganha o estilo `Panel.mensagem_selecionada_no_chat` no `on_bind`, depois do destaque do salto (7.8);
  - **"Pôr na pasta"** abre o `Popover` da barra com as pastas da conversa em ordem (as que o chat da direta já leu para as marcas), o ícone na cor de cada uma e o nome (corta com reticências; a dica tem ele inteiro). Sem pastas, o texto do web. O clique na pasta manda o `PUT` pelo `PastasRepositorio::por`; deu certo, a seleção acaba; a recusa vira o aviso "Não foi possível pôr na pasta" com o texto do servidor, e a seleção fica;
  - o `Popover` aberto vai para a raiz da janela: a lista e o fechar são ligados pelo código (IR-73), e o fechado volta para a barra, escondido (IR-47), como o menu das pastas.
- **`app/forms/chat/selecao.json` (novo, `frmSelecaoNoChat`)** e **`app/rust/src/forms/chat/selecao.rs` (novo):** a pílula (`pnlSelecaoNoChat`, o mesmo estilo `pilula_da_selecao` da pasta aberta) com o `lblSelecionadasNoChat`, o `btnPorNaPasta` e o `btnLimparSelecaoNoChat`; o `popPastasDaSelecao` com o `lblSemPastasDaSelecao` e a `lstPastasDaSelecao` (o modelo `pnlPastaDaSelecao`, `icnPastaDaSelecao` e `lblPastaDaSelecao`). Os handlers: o Esc na barra e o "×" limpam e devolvem o foco ao campo; o "Pôr na pasta" abre ou fecha a lista.
- **O menu da mensagem (`app/rust/src/telas/chat/acoes.rs`, `app/forms/chat/chat.json`):**
  - o item `btnSelecionarMensagem` ("Selecionar", depois do "Copiar"), só na direta e na que ainda não está selecionada (o `pode_selecionar`); a ação nova `AcaoDoMenu::Selecionar`;
  - o **clique direito na seleção** (`d244fc8`): fora da bolha (ou na bolha sem menu, como a chamada e a oculta), na linha selecionada, abre o menu da selecionada com menu mais perto; o "Copiar" desse menu não olha o ponto do clique (é de outra linha). Na linha que não está selecionada, nada muda.
- **`app/rust/src/forms/chat/chat.rs`:** o `lstMensagens_bind` pinta a selecionada; o interceptor passa o Ctrl + clique à seleção (os botões da linha ficam de fora); o Esc no campo limpa a seleção primeiro (W `aoTeclarSelecao`), menos com a lista do "@" aberta.
- **`app/rust/src/telas/pasta_aberta/ligacao.rs`:** abrir uma pasta limpa a seleção do chat (W `abrirPasta`).
- **`app/themes/conversa-claro.json`:** `Panel.mensagem_selecionada_no_chat` (o `primaria/25` com a borda `primaria/60`, o `bg-primary-500/25 ring-1` do web, como o da pasta aberta) e `Button.por_na_pasta` (o texto na `primaria`).
- **`app/locales/pt-BR.json`:** "Nenhuma pasta ainda. Crie no painel de pastas." e "Pôr na pasta" (os textos do web). "Selecionar", "1 selecionada", "{0} selecionadas", "Limpar seleção (Esc)" e "Não foi possível pôr na pasta" já existiam.
- **`app/Conversa.aylisproj`:** o `frmSelecaoNoChat`, depois do `frmPastaAberta`.

## Como foi verificado
Rajada sem build: nada foi compilado nem rodado aqui; só o `rustfmt` nos arquivos mexidos.
- **`app/rust/src/telas/chat/selecao.rs` (3 de unidade):** o selecionar sem repetir e só com id do servidor; o Ctrl + clique que soma e tira e o limpar que diz se havia; a selecionada com menu mais perto (ela mesma, a sem menu, a não selecionada, o empate, nenhuma com menu, fora da lista).
- **`app/rust/tests/selecionar_mensagens.rs` (novo, 4 sem janela e as fotos):** a direta com o Bruno, com o servidor falso das pastas (o `GET /pastas` e o `PUT /pasta/mensagens`, que guarda e pode recusar com o 404) e o socket falso.
  - **`o_selecionar_do_menu_e_o_ctrl_clique_mostram_a_barra_e_a_pasta_recebe_as_tres`:** o "Selecionar" do menu na 100, a barra "1 selecionada" e o fundo da linha; o "Selecionar" some na selecionada; o Ctrl + clique soma a 101 e a 102, tira e põe de novo; o clique sem Ctrl não seleciona; a lista em ordem ("agenda", "Receitas", "Trabalho"), o botão que fecha; a "Receitas" recebe `{"pasta_id":2,"mensagens":[100,101,102]}`, e a seleção acaba.
  - **`a_recusa_vira_o_aviso_e_o_x_o_esc_e_a_pasta_aberta_limpam_a_selecao`:** o 404 vira o aviso com o título e o texto do servidor, e a seleção fica; o "×" limpa e devolve o foco ao campo; o Esc no campo limpa; a pasta aberta limpa.
  - **`o_clique_direito_fora_da_bolha_so_na_selecionada_abre_o_menu_dela`:** sem seleção, o vazio da linha não abre o menu; selecionada, abre, sem o "Selecionar".
  - **`no_grupo_nao_ha_selecao`:** no grupo, nem "Selecionar" nem seleção nem barra.
  - **`fotos_da_selecao_no_chat` (ignorado):** `target/fotos/chat-selecao.png`, `chat-selecao-pastas.png` e `chat-selecao-menu.png`.
- Provocações: não feitas (rajada sem build).

## Decisões
- **O "Selecionar" do menu e o Ctrl + clique**, como o Kotlin e o web; o arraste ao lado das bolhas (o retângulo do web) fica para depois: a linha do `TODO.md` pede o menu e o clique direito, e o arraste pede o retângulo por cima da lista e a rolagem nas bordas.
- **A barra num form próprio** (`forms/chat/selecao.json`) embutido no `lytMensagens`, para mexer o mínimo no `chat.json` (só o item do menu).
- **A seleção no `Ui`**, e não no `Data` do chat: o `chat.rs` é de muitos, e os handlers da barra e as closures do `Popover` precisam dela com o form do chat ocupado.
- **Deu certo, a seleção toda acaba** (W e K `limparSelecao`), mesmo a escolhida no meio do pedido.
- **O "Selecionar" sai da selecionada** (como o menu da pasta aberta); para tirar uma, o Ctrl + clique.

## Pendências
- Linha **Teste:** "três mensagens selecionadas aparecem na pasta no web": 👤 com o servidor de verdade e o web (o teste sem janela confere o `PUT` com as três no servidor falso).
- O arraste para selecionar e o arrastar as selecionadas até a pasta do painel (W `aoArrastarSelecao`) não estão aqui.
- O fim do destaque do "Ir para a mensagem" (o `tmrDestaque`, 7.8) devolve a linha ao estilo sem destaque mesmo selecionada, até o próximo `on_bind`.
- Com a lista das pastas aberta, trocar de conversa pelo teclado deixaria o `Popover` na raiz (o clique fora o fecha antes, no uso normal).

## Para o agente do build
- **Nada foi compilado.** O gerador precisa rodar (`aylis-tool generate app/Conversa.aylisproj` e `cargo fmt -p conversa`): o form novo `frmSelecaoNoChat` (`FrmSelecaoNoChat`, `FrmSelecaoNoChatComponents`, o módulo `chat_selecao`) e o botão novo `btnSelecionarMensagem` do `frmChat`. Conferir que o ícone `material:check_box` entrou no `app/assets/icons/material.txt`.
- **APIs de que não tenho certeza:**
  - o `ControlBase::set_hit_test(false)` no form embutido (pelo `ui.control_mut`): se o form raiz não deixar o clique passar, a lista sob a barra não recebe o mouse no alto (conferir o clique numa mensagem logo abaixo da pílula);
  - o `VirtualList::item` da lista das pastas como alvo do `ui.on(.., "on_click", ..)` e do `ui.click` (o modelo é o `Panel` `pnlPastaDaSelecao`, como o `pnlCompartilharPasta` do menu das pastas);
  - o `"wrap": true` no `Label` do `Popover`;
  - o `ui.get::<aylis::controls::Button>(peca)` para deixar os botões da linha fora do Ctrl + clique.
- **Arquivos em comum:** `app/forms/chat/chat.json` (o item depois do `btnCopiarMensagem`), `app/rust/src/forms/chat/chat.rs` (três chamadas dentro de handlers que já existiam e um `use`), `app/rust/src/telas/chat/acoes.rs` (a ação, o item no `preparar_o_menu` e o clique direito no `soltou_o_botao`), `app/rust/src/telas/chat/mod.rs` (o `pub mod selecao`), o tema, o `pt-BR.json` e o `.aylisproj`. Outros blocos da rajada que mexerem no `ItensDoMenu`, no `AcaoDoMenu` ou nas `pecas` do `preparar_o_menu` (7.22, 7.26) vão se encontrar com estas linhas.
- **Testes a rodar:** `cargo test -p conversa --lib telas::chat::selecao` e `cargo test -p conversa --test selecionar_mensagens`; também `acoes_da_mensagem`, `pasta_aberta` e `pastas_no_chat` (o menu e o clique direito mudaram).
- **Fotos:** `cargo test -p conversa --test selecionar_mensagens fotos -- --ignored` (a pílula no alto, centrada, as linhas selecionadas, a lista das pastas embaixo do botão e o menu com o "Selecionar").

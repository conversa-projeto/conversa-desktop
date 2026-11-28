# 2026-11-27 · 30 · Etapa 7.27: arrastar as mensagens até a pasta e o retângulo da seleção

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** TODO 7.27, FC-527, ENV-29 (e a seleção da pasta aberta, 3.22, MSG-24)
- **Branch:** `iron` (no checkout principal, sem commit: a sessão principal junta e compila)
- **Commits:** — (sem commit e sem build, pela regra do responsável de 2026-11-27)

## Contexto
O `bfecd33` (registro `2026-11-24-77`) fez a seleção pelo menu e pelo Ctrl + clique, a barra "N selecionadas" e o "Pôr na pasta". Do web (`composables/useSelecaoMensagens.ts`, `utils/pastas.ts`, `MessageList.vue`, `PainelPastas.vue`, `ChatDaPasta.vue`, a seção "Pastas de mensagens" do `CLAUDE.md` dele) faltava o arraste: o retângulo ao lado das bolhas e as selecionadas arrastadas até a pasta do painel.

O trabalho começou numa worktree própria (`conversa-desktop-pastas`, branch `lote/2026-11-27-arrastar-para-pasta`) e, pela regra nova do responsável (sem worktree, sem commit, sem build), foi feito no checkout principal, sem compilar. Quando a sessão voltou ao checkout principal, a worktree já tinha sumido (o `git worktree list` não a mostra).

## O que foi feito
- **O retângulo** (`app/rust/src/telas/chat/selecao/retangulo.rs`, novo, submódulo do `selecao.rs`): o porte do `idsNaFaixa` (`ids_na_faixa`) e o `Retangulo`, que guarda o começo (o x no form, o y no conteúdo da lista), o mouse, a seleção de antes (com o Ctrl) e se já passou dos 4 pontos do web. As linhas que ele cruza vêm do `VirtualList::item_span` (a posição no conteúdo), e não das cópias à vista: a linha que sai da vista no meio do arraste continua na faixa, como no web. A caixa é recortada à lista e posta num `Panel` sem alinhamento (`mostrar`). A barra de rolagem (os 12 pontos da direita) não começa o retângulo.
- **No chat** (`telas/chat/selecao.rs`, `forms/chat/chat.rs`, `forms/chat/chat.json`):
  - o `itcMensagens` passa a ver também o `on_pointer_down` e o `on_pointer_move`;
  - o apertar no vazio (a própria linha, fora da bolha e dos botões, ou o fundo da lista), numa linha que não está selecionada, começa o retângulo (`apertou_o_botao`, `no_vazio`). Na bolha, nos botões e na selecionada, não: dali ela é arrastada até a pasta, como o `ALVOS_SEM_SELECAO` do web;
  - o andar define a seleção (`Selecao::definir`, o `selecionar(ids)` do web) e mostra a caixa (`moveu_o_mouse`);
  - o soltar esconde a caixa. O clique sem arrastar e sem o Ctrl limpa; com o Ctrl e sem arrastar, segue o Ctrl + clique de antes (`soltou_o_retangulo`, chamado no começo do `soltou_o_botao`);
  - o `pnlRetanguloSelecao` novo no `lytMensagens`, com o estilo `Panel.retangulo_da_selecao` do tema.
- **Arrastar até a pasta:**
  - a linha selecionada fica `draggable`, menos no meio de um retângulo: o botão apertado nela começaria um arraste (`preencher`, a cada preenchimento). A pílula da barra (`pnlSelecaoNoChat`) também arrasta, com a dica "Arraste até uma pasta" e o cursor de agarrar (`forms/chat/selecao.json`);
  - o `on_drag_start` leva `conversa-mensagens:` e os ids (o `TIPO_ARRASTE_MENSAGENS` do web: `ARRASTE_DE_MENSAGENS`, `dados_do_arraste`, `mensagens_do_arraste`), com o rótulo "1 mensagem" ou "N mensagens";
  - no painel (`telas/pastas/ligacao.rs`, `forms/pastas/pastas.json`), a linha da pasta (`pnlPasta`) tem `accepts_drops`. Durante o arraste:
    - aparece "Solte numa pasta" (`lblSolteNumaPasta`);
    - as linhas ficam com a borda (`Panel.linha_pasta_no_arraste`) e a sob o mouse destaca (`Panel.linha_pasta_sob_o_arraste`, `estilo_da_linha`);
    - outro arraste é recusado (`reject_drop`);
  - soltar põe na pasta pelo mesmo `PUT /pasta/mensagens` do "Pôr na pasta" (`por_as_arrastadas`, e o `escolheu` passou a usar o mesmo `por`). Deu certo, a seleção acaba; a recusa vira o aviso "Não foi possível pôr na pasta";
  - a primeira seleção abre o painel das pastas, como o `watch` do `App.vue` do web (`abrir_o_painel_das_pastas`).
- **Na pasta aberta** (`telas/pasta_aberta/ligacao.rs` e `mod.rs`, `forms/pasta_aberta/pasta_aberta.json`):
  - o mesmo retângulo, ligado à linha e à mensagem (fora da bolha) e ao fundo da `lstPasta`, com o `pnlRetanguloPasta`;
  - o `PastaAbertaViewModel::definir_selecao` (só as que estão na pasta);
  - o "Tirar da pasta" da pílula tira as selecionadas de uma vez, como já fazia.
- Textos novos, iguais aos do web (`app/locales/pt-BR.json`): "Arraste até uma pasta" e "Solte numa pasta".
- Estilos novos no `app/themes/conversa-claro.json`, só com nomes da paleta (`primaria`, `texto_secundario`): `retangulo_da_selecao`, `linha_pasta_no_arraste` e `linha_pasta_sob_o_arraste`.
- O `aylis-tool generate app/Conversa.aylisproj` (0.12.0) rodou depois dos forms. O `cargo fmt` não rodou, pela regra: a sessão principal formata.
- `docs/aylis/pedidos-ao-aylis.md`:
  - a linha 16 foi conferida no código do Aylis. O rótulo do `begin_drag` já segue o mouse no Windows, numa janela própria (`aylis-platform-winit`, `window_input.rs`, `after_input`), e não há nada a pedir;
  - a linha 18 é nova: rolar a `VirtualList` por pontos, para a rolagem sozinha perto da borda.

## Como foi verificado
**Não foi**: sem build, pela regra do responsável. A sessão principal compila e roda:
- os testes de unidade novos:
  - em `telas::chat::selecao`: `o_retangulo_define_a_selecao_sem_repetir_e_so_as_do_servidor` e `o_arraste_leva_os_ids_com_o_tipo_proprio_e_so_aceita_ids_validos`, este com o caso do web `[3, "x", -1, 8]`;
  - em `telas::chat::selecao::retangulo`: `a_faixa_pega_as_linhas_que_cruza_em_qualquer_ordem`, com os casos do `tests/unit/pastas.test.ts` do web, e `juntar_mantem_a_base_e_nao_repete`;
- `app/rust/tests/arrastar_para_a_pasta.rs` (novo, sem janela, com o servidor falso das pastas). Os eventos de ponteiro vão de verdade ao form pela posição (`pointer_down`, `pointer_move` em passos e `pointer_up`):
  - `o_retangulo_ao_lado_das_bolhas_seleciona_o_ctrl_soma_e_o_clique_no_vazio_limpa`:
    - da bolha, nada; do vazio da 100 ao da 101, as duas, com a caixa à mostra no meio e escondida ao soltar;
    - o painel abre;
    - com o Ctrl, a 102 soma;
    - do fundo da lista, só a 100;
    - o clique no vazio limpa;
  - `as_selecionadas_e_a_barra_arrastam_ate_a_pasta_do_painel`:
    - a linha selecionada fica `draggable` e a outra não;
    - no meio do arraste: os dados `conversa-mensagens:100,102`, o "Solte numa pasta", a pasta sob o mouse destacada e a outra com a borda;
    - o `PUT` com as duas e a seleção que acaba;
    - a barra leva a 101 a "Trabalho";
    - solto fora das pastas, nada vai;
  - `na_pasta_aberta_o_retangulo_seleciona_e_a_pilula_tira_varias`: o retângulo e a pílula, o clique no vazio que limpa, o Ctrl que soma e o `DELETE` com as três;
- os que já existiam: `selecionar_mensagens.rs`, `pasta_aberta.rs`, `pastas_no_chat.rs` e `sugestoes_de_pastas.rs`. Neles mudam dois comportamentos: a primeira seleção abre o painel, e o clique sem o Ctrl no vazio da linha não selecionada limpa a seleção;
- o `cargo clippy -p conversa --all-targets -- -D warnings`, o `cargo fmt -p conversa` e o `textos_e_cores`;
- as provocações (quebrar, ver falhar, restaurar e atualizar a data), por exemplo:
  - o `limpa_ao_soltar` sempre falso;
  - o `no_vazio` aceitando a linha selecionada;
  - o `reject_drop` para todo arraste;
  - o `definir_selecao` sem efeito.

## Decisões
- O retângulo fica no `Ui` (na `SelecaoNoChat` do chat e na `RetanguloDaPasta` da pasta aberta), e não no form: os eventos chegam pelo interceptor e por closures.
- Os dados do arraste são texto (`conversa-mensagens:100,102`), porque o arraste do Aylis leva uma `String`. O prefixo faz o papel do tipo próprio do web.
- O `draggable` da selecionada fica desligado enquanto há um retângulo. Senão, a linha apertada, ao entrar na seleção no meio do gesto, começaria o arraste até a pasta.
- A caixa do retângulo é um `Panel` do form (`align: none`), com a posição pelo código. Nada de `paint` próprio.

## Pendências / próximos passos
- Compilar, rodar os testes acima e as provocações, formatar e marcar o hash na 7.27.
- **Fica de fora:** a rolagem sozinha perto da borda do chat durante o retângulo (W `rolarNaBorda`). Falta rolar a `VirtualList` por pontos no Aylis (`docs/aylis/pedidos-ao-aylis.md`, linha 18). A roda rola no meio do arraste, e o retângulo vale nas linhas que saíram da vista.
- **Fica de fora:** o "· arraste até uma pasta" escrito ao lado da contagem na barra (no web, só a partir de `sm`). Aqui vai na dica da pílula, porque a pílula tem largura fixa.
- O teste 👤 da 7.27 (três selecionadas aparecem na pasta no web) continua aberto.

# 2026-11-28 · 30 · Etapa 6.29: o chat da ligação expandido na bolha e no histórico

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.29 (FC-727, CHA-26, MSG-13, CHA-22); pedido 23 ao Aylis; doc 01 §9.7, §9.8
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
Em 2026-11-27 (registro `2026-11-27-C0`), o "Ver chat da chamada" da bolha da ligação e do histórico abria o chat numa janela pequena só de leitura, porque a linha do histórico tinha a altura fixa e a bolha era medida numa cópia (o pedido 23 ao Aylis). O responsável decidiu **resolver**: o chat abre dentro da bolha e dentro da linha, como no web (`ChatDaChamada.vue`, `BolhaChamada.vue`, `ChamadaHistorico.vue`): "Ver chat da chamada" expande, "Esconder o chat da chamada" recolhe, e "Abrir o chat completo" abre o grupo.

Olhando o `VirtualList` da `aylis-conversa` (`aylis-controls-base/src/recycler.rs`): com o `measure_items` (o chat), a lista mede a **própria linha à vista** (`measure_row`, o `content_height` do modelo com `auto_size`) e a cópia só serve para os itens fora da vista (`measure_item`); o `invalidate_sizes(i, 1)` manda medir de novo. Com o `sizes` (o histórico), a altura é a que o app dá. O `Ui::content_height(id, largura)` mede qualquer painel (a soma dos encaixados em cima e embaixo, com o `Label` de `auto_size` e `wrap` quebrando na largura). **Nada falta no Aylis** para um chat em texto: tudo pelo app.

## O que foi feito
- **As regras** (`app/rust/src/telas/chat_da_ligacao/mod.rs`): o `ChatExpandido` (`Carregando`, `Erro`, `Pronto(mensagens)`); o `carregar` (o `GET /mensagens` com `mensagensprevias` 100, o `LIMITE` do web, só as com o id do servidor); o `texto_do_chat` (por mensagem, "Nome · hh:mm" e as linhas dela: o texto aparado e os anexos pelo tipo e pelo nome, "Arquivo · pauta.pdf"; sem as apagadas e as vazias, o `visiveis` do web; "Carregando o chat...", "Não foi possível carregar o chat" e "Ninguém escreveu no chat da chamada."); o `texto_do_alternar` ("Ver chat da chamada"/"Esconder o chat da chamada").
- **O estado das expansões** (`telas/chat_da_ligacao/ligacao.rs`, as `Expansoes` no `Ui`): as linhas abertas por lista (a chave é o id da mensagem no chat e o da chamada no histórico), as mensagens de cada chat (lidas **uma vez por sessão**; de novo só depois de uma falha) e quem redesenha cada lista quando elas chegam (`Redesenhar`); `texto_expandido`, `alternar`, e o `esquecer_as_expansoes` no fim da sessão (`principal/ligacao.rs`; a leitura que volta depois, de outra geração, não entra).
- **Na bolha** (`app/forms/chat/chat.json`: `lblChatLigacaoPropria`/`Outro`, com `auto_size` e `wrap`, e `lblAbrirChatCompletoPropria`/`Outro`, embaixo do "Ver chat"; `telas/chat/ligacao.rs`: as duas peças no `PecasDaChamada`, o `ligar_o_ver_chat` novo, o `alternar_o_chat_da_ligacao` e o `redesenhar_a_bolha`): o clique expande; a bolha fica na largura máxima das bolhas (a de chamada sai do teto de 320) e a linha é medida de novo (`invalidate_sizes`), como a oculta revelada; a cópia que mede passa pelo mesmo `on_bind`, então a linha fora da vista também mede certo.
- **No histórico** (`app/forms/chamadas/chamadas.json`: o `pnlChamadaHistorico` em cima, com 64, e o `pnlChatHistorico` embaixo, com o `lblChatHistorico` e o `lblAbrirChatCompletoHistorico`; `telas/chamadas/ligacao.rs`: `preencher_o_chat`, `acertar_a_altura`, `redesenhar_a_linha`; `telas/chamadas/mod.rs`: `tamanhos_com_os_chats`; `forms/chamadas/chamadas.rs`: o `extras` no `Data`): o botão de chat expande e troca a dica e o nome para o Narrador; no fim do preenchimento o app mede o painel do chat na largura da linha (`content_height`) e, se mudou, põe a altura a mais no `sizes` (depois do `on_bind`, que roda com o form ocupado). A nova leitura do histórico guarda as alturas das abertas.
- "Abrir o chat completo" abre o grupo na janela principal (o `abrir_na_principal`, como o `emit('abrir')` do web). A janela pequena só de leitura (`frmChatDaLigacao`) ficou no código, sem quem a abra.
- Os textos novos no `app/locales/pt-BR.json`; o `generated/` refeito pelo `aylis-tool generate`.

## Como foi verificado
- `cargo build -p conversa` (no target `target-bolha`) passa; o `cargo clippy -p conversa` não aponta nada nos arquivos daqui.
- `app/rust/tests/chat_da_chamada.rs` (9, sem janela, com o servidor e o socket falsos), todos passando:
  - `a_bolha_da_ligacao_expande_o_chat_e_a_linha_cresce` (novo): a 1180 da direta (o fixture só com o conteúdo da ligação; com a localização e o áudio ela é uma bolha comum, por isso o teste da 2026-11-27 não achava o "Ver chat"); expandir mostra "Segue a pauta", "Arquivo · pauta.pdf" e "Recebi, obrigada", troca para "Esconder o chat da chamada", mostra o "Abrir o chat completo", a linha cresce mais de 30 e a bolha tem a altura que o conteúdo pede; um só `GET /mensagens` do grupo; esconder volta à altura de antes; abrir de novo não lê de novo; "Abrir o chat completo" abre o grupo 15 na principal, sem janela pequena;
  - `o_chat_vazio_diz_que_ninguem_escreveu` (novo);
  - `o_historico_expande_o_chat_so_na_ligacao_com_chat_e_a_linha_cresce` (no lugar do de 2026-11-27): só a chamada 60 tem o botão; expandir mostra as mensagens, a dica vira "Esconder o chat da chamada", a linha cresce e o painel do chat tem a altura que ele pede; esconder volta; "Abrir o chat completo" abre o grupo;
  - os 6 do painel da chamada e da janela só de leitura continuam passando.
- De unidade (`cargo test -p conversa --lib`): `o_texto_do_chat_diz_quem_quando_e_o_que`, `o_texto_do_chat_sem_mensagens_carregando_e_na_falha` (no `chat_da_ligacao`) e o `tamanhos_com_os_chats` no `as_linhas_poem_o_dia_antes_de_cada_grupo_e_seguem_o_filtro` (no `chamadas`).
- Os de tela vizinhos: `historico_de_chamadas`, `iniciar_chamada`, `mensagens_do_chat`, `acoes_da_mensagem`, `chamada_recebida` passam. Falham, sem relação com esta mudança (o trabalho em andamento de outros agentes no mesmo checkout): 3 do `controles_da_chamada` (a câmera na chamada de áudio), o `status_no_chat` (as cores do ✓) e o `codigo_no_chat` não compila (o `item_count` em `i64`).
- **Provocações** (cada uma trocada, os testes rodados e desfeita): todas pegas.
  1. `texto_expandido` nunca devolve o texto (nunca expande): os 3 novos falham.
  2. `alternar` sem o `remove` (nunca recolhe): a bolha e o histórico falham.
  3. `alternar` lendo sempre: a bolha falha (dois `GET /mensagens`).
  4. `preencher_o_chat` do histórico com a altura a mais 0: o histórico falha (a linha não cresce).
  5. `redesenhar_a_bolha` sem o `invalidate_sizes`: a bolha falha (a linha não cresce).
  6. `visiveis` sem o filtro: o de unidade falha (a apagada e a vazia aparecem).

**👤 O teste real** (não feito: pede uma ligação com chat, que toca): o passo 7 do registro `2026-11-27-C0`, agora com o chat expandindo na bolha e na linha do histórico, e o "Esconder o chat da chamada".

## Decisões
- **O expandido em texto, não o chat inteiro com as imagens e os áudios** (o web mostra os conteúdos como no chat): um chat inteiro dentro da linha pediria a lista aninhada medida junto com ela (o que sobra do pedido 23). Os anexos aparecem pelo tipo e pelo nome; para ver, "Abrir o chat completo".
- **"Abrir o chat completo" abre o chat de verdade** (o grupo na principal, como o web), não a janela só de leitura.
- O "Ver chat da chamada" do histórico continua o ícone ao lado do "Ligar novamente" (a dica muda para "Esconder o chat da chamada"); o chat fica fora do `pnlChamadaHistorico`: o clique nele não abre a conversa de origem.
- As mensagens ficam guardadas na sessão (o web lê a cada montagem): a mensagem nova no grupo depois da primeira leitura só aparece no "Abrir o chat completo" ou na próxima sessão.

## Pendências / próximos passos
- 👤 o teste real acima.
- Os conteúdos ricos dentro do expandido (o que sobra do pedido 23, se o responsável quiser).
- Sem teste: o `esquecer_as_expansoes` do fim da sessão e a geração que descarta a leitura atrasada.
- A janela só de leitura (`frmChatDaLigacao`) pode sair numa limpeza, se ninguém mais a usar.

# 2026-11-27 · C0 · Etapas 6.21, 6.24 e 6.29: o chat da chamada (painel, completo e só leitura)

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.21 (FC-719, CHA-18), 6.24 (FC-723, CHA-24), 6.29 (FC-727, CHA-26, MSG-13, CHA-22); doc 01 §9.7, §9.8, §9.12
- **Branch:** `iron`
- **Commits:** (sem build e sem commit: a sessão principal compila, testa e commita)

## Contexto
A pílula "Chat da chamada" da janela da chamada estava à mostra e travada desde a 6.15, e a bolha da ligação e o histórico não mostravam o chat da ligação. No web (`CLAUDE.md`, "Chat da chamada" e "Chat da chamada completo"; `ChatChamada.vue`, `ChatDaChamada.vue`, `BolhaChamada.vue`, `ChamadaHistorico.vue`, o `garantirChatChamada` do store `call`):
- o **primeiro envio** pelo painel cria o grupo (`PUT /chamada/chat {id}` → `{conversa_id}`), com o nome dos participantes; só a ligação feita dentro do chat de outra ligação reaproveita aquele chat (é o servidor quem decide, §9.12); os outros sabem pelo WS 57 `{acao:"chat", conversa_id}`;
- na janela principal, o painel usa a mesma lista e o mesmo campo do chat;
- a mensagem da ligação (`chat_chamada_id`, §9.8) e o histórico (`conversa_chat_id`, §9.7) mostram esse chat só para ler, com "Abrir o chat completo" e "Ninguém escreveu no chat da chamada."; o servidor só manda os dois a quem é membro.

O gerenciador já tinha a parte do núcleo desde a 6.2: o `conversa_chat_id` no `EstadoChamada` (dos dados e do WS 57) e o `garantir_chat()` (o `PUT /chamada/chat` uma vez). Pedido do responsável: sem build, sem commit, no checkout principal, com outros agentes mexendo nos mesmos arquivos (edições pequenas).

## O que foi feito
- **O chat embutido** (`app/rust/src/telas/chat/ligacao.rs`): um terceiro registro, além do chat da principal e das janelas separadas (9.6), o `ChatEmbutido` (a janela raiz, o form do chat e a conversa), com `embutidos`, `registrar_embutido` e `soltar_o_embutido` (solta o form e acerta a conversa aberta do núcleo pela `conversa_da_presenca`). O `chat_de`, o `chat_da_janela` (a tecla da janela vai ao campo) e o `todos` olham também os embutidos; o `separado` diz `true` para eles (ficam sem a gravação, a pesquisa, o agendar, as pastas e o painel do grupo, como a janela separada); o `EventoDoChat::Sumiu` de um embutido vai ao `telas::chat_da_ligacao::ligacao::sumiu`. O `conversa_separada_em_foco` (`telas/janela_conversa/ligacao.rs`) conta o chat embutido à vista com a janela no foco: a mensagem nova nele não dá toast.
- **O painel do chat na janela da chamada** (6.21, 6.24; `app/rust/src/telas/chamada/chat.rs`, novo):
  - a pílula (`btnChatDaChamada`, agora com o `on_click`) fica à mostra e ativa **na ativa**, azul com o painel aberto, e o nome para o Narrador diz o que ela faz ("Abrir o chat da chamada"/"Fechar o chat da chamada"): a regra `pilula_do_chat`, aplicada pelo `acertar_a_pilula` no fim do `preencher` do `chamando.rs` (o `pilulas` não mudou, para não pisar na 6.31);
  - o painel (`pnlChatDaChamada`, 340 à direita, no `chamando.json`) abre e fecha; a janela cresce para a esquerda o que ele ocupa (ela fica no canto de cima, à direita), menos expandida;
  - sem o grupo: o texto do web e o campo `memPrimeiraDaChamada` (o `submit_on_enter`: Enter envia, Shift+Enter quebra). O **primeiro envio** chama o `garantir_chat` do gerenciador no runtime do núcleo; o grupo que ainda não está na lista da conta (o WS 40 não vai para quem pediu) faz o `GET /conversas` antes; na volta, o chat abre e a mensagem vai por ele (`vm.enviar`). Na falha, "Não foi possível abrir o chat da chamada." e o campo volta com o texto;
  - com o grupo (o meu envio, o `conversa_chat_id` dos dados ou o WS 57 de quem criou, pelo `ao_mudar`, que roda **antes** do `chamando::ao_mudar` na ponte do `mod.rs`): o painel é **o próprio `frmChat`** (`chat::montar(.., false)`, com a lista e o campo completos), registrado como embutido;
  - o fim da chamada (a fase `Inativo`) solta o chat antes de a janela fechar; o grupo que some (saí dele) volta o painel ao campo;
  - o foco da janela (`form_activate`/`form_deactivate`, novos no `chamando.json`) marca a janela ativa (`definir_janela_ativa`): o chat vê o que está à mostra (3.10) e a conversa dele é a da presença enquanto ela está no foco.
- **A janela do chat da ligação, só leitura** (6.29; `app/forms/chat_da_ligacao/chat_da_ligacao.json`, `app/rust/src/forms/chat_da_ligacao/chat_da_ligacao.rs`, `app/rust/src/telas/chat_da_ligacao/{mod.rs,ligacao.rs}`, novos; o `frmChatDaLigacao` no `Conversa.aylisproj`):
  - o mesmo `frmChat` montado sem o cabeçalho e sem o campo (os conteúdos como no chat: imagens, áudios, arquivos, código), o título "Chat da chamada · <grupo>", "Ninguém escreveu no chat da chamada." no vazio (`ninguem_escreveu`, pelas mensagens do ViewModel), "Abrir o chat completo" (abre o grupo na principal e fecha a janela) e o Esc;
  - uma janela por chat (a aberta vem para a frente); o fim da sessão fecha todas (`principal/ligacao.rs`);
  - **na bolha da ligação** (`chat.json`: `lblVerChatChamadaPropria`/`lblVerChatChamadaOutro`; `PecasDaChamada.ver_chat`, `chat_da_ligacao` e `ligar_o_ver_chat` no `chat/ligacao.rs`): "Ver chat da chamada" só com o `chat_chamada_id` (> 0); o texto recebe o clique (o da bolha, "Ligar de novo", não sai) e entra na largura da bolha;
  - **no histórico** (`chamadas.json`: `btnVerChatHistorico`; `telas/chamadas/ligacao.rs`): o botão com o ícone de chat ao lado do "Ligar novamente", só com o `conversa_chat_id`; o `ChamadaNaLinha` ganhou o `conversa_chat_id` (`crates/conversa-modelo/src/historico_chamadas.rs`).
- Os textos novos no `app/locales/pt-BR.json`; o `aylis-tool generate app/Conversa.aylisproj` refez o `generated/` (sem compilar, sem o `cargo fmt`).

## Como foi verificado
**Nada compilado nem rodado** (pedido do responsável). Escritos para a sessão principal:
- `app/rust/tests/chat_da_chamada.rs` (novo, 8 sem janela, com o servidor e o socket falsos, a mídia falsa e o `LacoFalso`):
  - `na_ativa_a_pilula_abre_o_painel_sem_pedir_o_grupo`;
  - `o_primeiro_envio_cria_o_grupo_e_manda_pelo_chat_do_app` (um `PUT /chamada/chat {id:20}`, o `frmChat` no painel, o `PUT /mensagem` no grupo 15, fechar e abrir sem outro pedido);
  - `o_grupo_criado_por_outro_abre_no_painel_sem_o_pedido` (o WS 57);
  - `a_falha_ao_criar_o_grupo_avisa_e_o_campo_volta`;
  - `o_fim_da_chamada_solta_o_chat_do_painel` (o WS 52);
  - `a_bolha_da_ligacao_abre_o_chat_so_para_ler` (a 1180 do `mensagens-atuais.json`, com o `chat_chamada_id` 15);
  - `o_historico_mostra_o_ver_chat_so_na_ligacao_com_chat` (o `chamadas-historico-atual.json`: a 60 com o chat 15, a 61 sem);
  - `o_mesmo_chat_nao_abre_duas_janelas_e_o_fim_da_sessao_fecha`.
- De unidade: 2 no `telas/chamada/chat.rs` (a pílula), 2 no `telas/chat_da_ligacao/mod.rs` (o vazio e o identificador), 1 no `historico_chamadas.rs` (a linha leva o chat).
- `app/rust/tests/controles_da_chamada.rs`: a pílula do chat saiu do laço das travadas (agora ativa, "Abrir o chat da chamada"); o Tab passa por ela (o limite de 3 Tabs do microfone ao vermelho continua valendo).

**Provocações a fazer** (cada uma deve fazer algum teste falhar):
1. `pilula_do_chat` com `ativa` sempre `false` (a pílula travada).
2. `acertar_a_pilula` sem trocar o estilo para `PilulaLigada`.
3. `abrir_o_painel` chamando o `garantir_chat` logo ao abrir (cria o grupo sem envio).
4. `primeiro_envio` sem o `trim` / sem o `is_empty` (o vazio cria o grupo).
5. `primeiro_envio` sem a trava `criando` (dois Enter, dois `PUT /chamada/chat`).
6. `depois_de_criar` sem o `com_o_vm(.. enviar)` (o grupo nasce e a mensagem não vai).
7. `depois_de_criar` sem o aviso na falha.
8. `ao_mudar` sem abrir o grupo do `conversa_chat_id` (o WS 57 não abre o chat).
9. `ao_mudar` sem o `limpar` no `Inativo` (o chat sobra nos embutidos).
10. A ponte do `chamada/mod.rs` com o `chat::ao_mudar` depois do `chamando::ao_mudar` (o form do chat já foi com a janela).
11. `crescer` sem mudar a largura (a janela não cresce, nem volta).
12. `fechar_o_painel` sem o `soltar_o_chat`.
13. `chat_de` sem olhar os embutidos (os handlers do chat do painel não acham a conversa).
14. `separado` sem os embutidos.
15. `chat_da_ligacao::abrir` sem esconder o `pnlCampo` (a janela deixa escrever).
16. `ninguem_escreveu` devolvendo `false` (o vazio não aparece) e sem o `carregou` (aparece antes da carga).
17. `tem_chat` sem o `> 0`.
18. `ligar_o_ver_chat` sempre à mostra (a bolha sem chat mostra o "Ver chat").
19. `preencher_linha` do histórico com o `ver_chat` sempre à mostra (a 61 mostraria).
20. `linha_do_historico` sem o `conversa_chat_id`.
21. `abrir` sem procurar a aberta (duas janelas do mesmo chat).
22. `abrir_o_completo` sem o `fechar` (a janela fica).
23. `fechar_todas` fora do fim da sessão (`principal/ligacao.rs`).

**👤 O teste real** (não feito: mensagem para outra conta e chamada que toca; avisar o responsável antes), com o servidor de desenvolvimento (`docs/desenvolvimento/servidor-de-dev.md`), a Ana no desktop e o Bruno no web:
1. O Bruno liga do web para a Ana; a Ana atende no desktop. Na janela da chamada, a pílula do chat fica à mostra e ativa.
2. A Ana abre o chat: o painel aparece à direita, a janela cresce para a esquerda e o campo tem o foco; o texto "As mensagens enviadas aqui ficam num grupo com quem está na chamada.".
3. A Ana escreve "Oi" e aperta Enter (com um Shift+Enter antes, para conferir a quebra): no web, o grupo "Ana Souza, Bruno Lima" aparece na lista e o painel do chat da chamada do Bruno mostra a mensagem (6.21 ⚠️).
4. A Ana manda uma imagem pelo "+" do chat do painel: o Bruno a vê no web (6.24 ⚠️).
5. Ao contrário: numa chamada nova, o Bruno escreve primeiro no web; com o painel da Ana aberto, o chat do grupo abre sozinho, sem criar outro grupo.
6. O Bruno sai: a janela fecha sem erro no registro.
7. Na direta Ana–Bruno, a bolha da ligação mostra "Ver chat da chamada"; o clique abre a janela só de leitura com as mensagens e a imagem; "Abrir o chat completo" abre o grupo na principal (6.29). No histórico (seção Chamadas), o ícone de chat da mesma ligação abre a mesma janela.
8. Uma terceira conta que não estava na chamada não vê o "Ver chat da chamada" na bolha nem no histórico.

## Decisões
- **O só leitura numa janela pequena, não expandido dentro da bolha e da linha** (o web expande): a linha do histórico tem a altura fixa, e a bolha mede a linha numa cópia (registro `2026-11-27-60`, o pedido 20 ao Aylis): uma lista de mensagens dentro da linha pediria a medida de dentro. A janela reaproveita o chat inteiro (os conteúdos como no chat), o que o texto expandido só imitaria. Pedido 23 ao Aylis. **A conferir com o responsável.**
- O chat só de leitura marca como vistas as que aparecem enquanto a janela está no foco? Não: a janela do chat da ligação não marca a janela ativa (sem o `on_activate`), e o `olhando_para` só vale com ela; como o web, que não marca no só leitura. O painel da chamada marca (ele é o chat completo, como no web).
- A pílula do chat só na ativa (o web mostra o chat com a chamada conectada); no `Encerrando`, o painel aberto continua, com a pílula sem apertar.
- O 403 do `PUT /chamada/chat` (S20, 6.22) cai no aviso genérico: o `garantir_chat` do gerenciador devolve `None` na falha. O aviso próprio fica com a 6.22.
- O cabeçalho do chat no painel da chamada continua (o nome do grupo e os botões dele); os de ligar dão o "Já existe uma chamada em andamento" do gerenciador.

## Pendências / próximos passos
- Compilar, rodar os testes, as provocações acima e o `cargo fmt -p conversa` (o gerador escreveu o `generated/` fora do estilo).
- O 👤 acima (6.21 ⚠️, 6.24 ⚠️, 6.29).
- A 6.22 (o chat reaproveitado e o aviso no 403).
- O chat embutido não entra na `conversa_da_presenca` (o WS 63): o painel da chamada a acerta no foco da janela, mas a "última janela usada" não o conhece.
- Se o responsável preferir o expandido dentro da bolha, o pedido 23 ao Aylis (ou a medida feita pelo app, como os blocos de código).

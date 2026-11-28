# 2026-11-28 · 11 · A grade da chamada já enquanto toca do outro lado

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.18; CHA-12 (e o CHA-25 enquanto chama)
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
Na janela da chamada (`frmChamando`), enquanto a chamada tocava do outro lado, aparecia o meio antigo (o ícone, para quem e o tipo); os quadros só vinham quando alguém entrava. O agente do registro `2026-11-27-D0` deixou assim de propósito, por medo de a grade não caber na janela de 420×350, e deixou a decisão para o responsável. O web (`CallWindow.vue`) mostra a grade desde o começo: eu e cada convidado com o "Chamando..." (o `convidadosAguardando`). O responsável decidiu **seguir o web**.

## O que foi feito
- **`app/rust/src/telas/chamada/quadros.rs`:**
  - `com_quadros` vale em `Chamando`, `Conectando`, `Ativa` e `Encerrando` (a recebida tem a janela dela; no `Inativo` a janela fecha). O meio antigo fica escondido o tempo todo; os componentes dele continuam no form (os textos ainda são postos, e os testes de ligar os conferem), sem mexer no JSON, que outros agentes editam;
  - **a janela cresce quando a grade não cabe:** `crescimento_para_a_grade(total, colunas, area, janela)` (pura, com teste) calcula quanto falta para as linhas terem 104 px (`LINHA_CONFORTAVEL`: o avatar, a situação, o nome e o padding do quadro), sem passar de 640 px (`ALTURA_MAIOR_DA_JANELA`). O `crescer_para_a_grade` aplica, só quando o número de quadros sobe (o `maior_grade` da janela), nunca com a janela maximizada e nunca para menos: quem encolheu a janela de propósito não a vê crescer de novo até a grade ganhar outro quadro. As linhas da grade já usam a altura nova na mesma passada;
  - `situacao_na_copia` (para os testes): a linha de baixo à mostra num quadro.
- **`app/rust/src/telas/chamada/chamando.rs`:** depois de mostrar a janela, `ui.update_layout()` e o `preencher` de novo: antes de aparecer, a área dos quadros não tem medida, e a grade da chamada que toca ficaria com as linhas mínimas.
- **`app/rust/tests/quadros_da_chamada.rs`:** o servidor falso responde o `PUT /chamada/iniciar` com os dados; o `Cena::ligada(outros)` liga de áudio para o Bruno e os outros; dois testes novos (abaixo).

## Como foi verificado
- `cargo build -p conversa` (target `target-grade`) passou.
- Testes de unidade (`quadros.rs`): `os_quadros_ja_enquanto_toca_e_os_modos_so_no_video_largo` (mudado: chamando, com quadros; recebendo, sem; encerrando, com) e `a_janela_cresce_so_quando_a_grade_nao_cabe_e_ate_o_limite` (novo).
- Sem janela (`tests/quadros_da_chamada.rs`):
  - `enquanto_toca_a_grade_ja_mostra_eu_e_o_convidado_chamando`: chamando, a grade com "Ana Souza (você)" e "Bruno Lima", o Bruno com "Chamando..." e sem o "Chamar de novo", eu sem a linha de baixo, o meio antigo escondido, uma coluna e a janela nos 350;
  - `enquanto_toca_para_muitos_a_janela_cresce_para_a_grade`: chamando para cinco, seis quadros em duas colunas, todos os outros "Chamando...", e a janela maior que 350 e até 640.
- Rodados: `quadros_da_chamada.rs` 9/9, `iniciar_chamada.rs` 15/15 (1 de fotos ignorado), os de unidade de `telas::chamada::quadros` 8/8.
- **Provocações:** (1) tirar o `Chamando` do `com_quadros` → caem `os_quadros_ja_enquanto_toca...`, `enquanto_toca_a_grade_ja_mostra...` e `enquanto_toca_para_muitos...`; (2) a janela não crescer (`if mais > 1000.0`) → cai `enquanto_toca_para_muitos...` ("a janela cresceu: 350"). Desfeitas e conferidas com a bateria de novo.
- `cargo fmt -p conversa --check`: nada nos meus arquivos (só no `barra_de_tarefas.rs`, de outro agente). `cargo clippy -p conversa --no-deps`: nada nos meus arquivos (um no `chat/midia.rs` e um no `conversa-sistema`, de outros agentes desta rodada).
- **Achados fora do assunto (da rodada `2026-11-27-D0`, que não compilou; pelo que conferem, não dependem desta mudança, mas não rodei sem ela):** `controles_da_chamada.rs` tem 3 que caem (`atendida_a_janela_mostra_o_cabecalho...` e `na_chamada_de_audio_a_camera_da_miniatura...`: a pílula da câmera na de áudio virou o "Ativar vídeo", e os testes esperam escondida; `atender_e_desligar_so_pelo_teclado`: o Tab não começa no microfone, com os quadros focáveis na frente), e o de unidade `miniatura::na_de_audio_o_microfone_e_o_sair_e_a_camera_escondida`. Ficam para quem cuida da janela da chamada (a mudança aqui só toca a fase `Chamando`; esses são da `Ativa`).

## Decisões
- **A grade desde o começo**, como o web (decisão do responsável).
- **Crescer a janela, não mudar o mínimo:** com dois quadros (a chamada direta, o caso comum), a área de 222 px da janela de 420×350 já cabe duas linhas de 104; o mínimo de 320×240 fica. Quando a grade passa de duas linhas (cinco pessoas ou mais na largura de 420), a janela cresce na altura até 640 (o web abre a chamada na tela toda; aqui ela segue flutuante, e o "Expandir" faz o resto). Crescer só quando o número de quadros sobe evita brigar com quem redimensiona a janela.

## Pendências / próximos passos
- 👤 Com o servidor de desenvolvimento (toca como chamada real; avisar antes): ligar do desktop para uma conta do web e olhar a grade com "Chamando..." enquanto toca; ligar num grupo de cinco ou mais e ver a janela crescer; atender no web e ver o quadro passar a "na chamada".
- O meio antigo (`lytIconeChamando`, `lblParaQuem`, `lblTipoChamando`) pode sair do form numa rodada sem outros agentes no `chamando.json`.

# 2026-11-27 · D0 · Etapas 6.18, 6.19, 6.25, 6.26 e 6.28: os quadros da chamada, o vídeo, o adicionar e os convidados

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.18, 6.19, 6.25, 6.26 e 6.28; FC-716, FC-718, FC-720, FC-721, FC-726; CHA-12, CHA-16, CHA-14, CHA-25, CHA-19, CHA-21; IR-25 (pedido 26)
- **Branch:** `iron`
- **Commits:** (sem build e sem commit: a sessão principal compila, testa e commita)

## Contexto
A janela da chamada (`frmChamando`) só tinha o meio de quem liga (o ícone, para quem e o tipo), as pílulas e o botão vermelho. Faltavam, na ordem do responsável (as chamadas são a prioridade do desktop):

1. **CHA-12**, os modos de exibição do web (`CallWindow.vue`): a grade, o destaque (um grande e os outros na lateral) e a tela única (só um, com as setas);
2. **CHA-16**, passar de áudio para vídeo: o "Ativar vídeo" e, do outro lado, o "Apenas assistir / Transmitir também" do WS 56 (o `VideoUpgradeModal.vue`). A chamada de áudio que ganha vídeo passa a ser de vídeo na API (o `POST /chamada/video` grava `tipo = 2`, doc 01 §9.2);
3. **CHA-14**, adicionar participante (o modal "Adicionar à chamada" do web);
4. **CHA-25**, os convidados fora da chamada na grade: "Chamando..." e "Não atendeu" com o "Chamar de novo" (o "Chamar de novo" do outro lado já tocava aqui, 6.20);
5. com o tempo que sobrou, **CHA-19** (o indicador de fala) e **CHA-21** (somente recepção).

O núcleo (o `GerenciadorChamadas`) já tinha quase tudo: o `exibir` (modo e destaque), o pedido de vídeo com os 15 s, o `ligar_video`, o `responder_video`, o `adicionar` (um `PUT` por pessoa), o `chamar_novamente`, o 57 `{acao:"participantes"}` e o `convidados_aguardando`, com os testes. Faltava a regra de quem aparece onde e a tela.

Regras do responsável para esta rodada: sem build, sem commit, sem worktree, outros agentes no mesmo checkout (o compartilhar a tela, CHA-02, e o chat da chamada, CHA-18/24/26, também na janela da chamada); edições pequenas, relendo antes; sem a feature `nativa`, sem chamada de verdade.

## O que foi feito

### O núcleo (`crates/conversa-chamada`)
- **`src/quadros.rs` (novo): quem aparece onde**, sem tela, com 12 testes de unidade:
  - `dispor(estado, eu, meu_nome, conectados) -> Disposicao`: o modo em vigor, o quadro grande e os outros. Na **grade**, eu primeiro, os outros na ordem do servidor e os convidados no fim; no **destaque**, o escolhido grande (sem escolha, o primeiro outro; sozinho, eu) e os outros na faixa, sem os convidados; se o escolhido saiu, volta à grade (o `videoDestaque = null` do web); na **tela única**, só o escolhido, e as setas com mais de um. A tela única de quem ainda não chegou (o "Apenas assistir" logo ao atender) espera na grade e vai ao primeiro outro que chegar (o `telaUnicaSolicitada` do web);
  - `conectados_pelos_dados`: até a mídia dizer quem está conectado (o `call.peers` do web), quem está na chamada é quem "Entrou" nos dados; a lista da mídia entra no mesmo parâmetro, sem mudar o resto. Sem repetir (o `PUT /chamada/usuario` não confere a duplicidade);
  - os convidados pelo `convidados_aguardando` (já existia): `Chamando` (tocando) e `NaoAtendeu` (recusou sem nunca ter entrado), sem repetir;
  - `vizinho(estado, eu, conectados, passo)`: as setas da tela única, dando a volta;
  - `colunas_da_grade(total, largura)`: o `gridClass` do web (1 sozinho; 2 lado a lado a partir de 768; até 4, 2; até 6, 3 a partir de 768; mais, 4 a partir de 1024).
- **`src/fala.rs` (novo): o `DetectorDeFala`** (6.25, CHA-19; o `useFalaChamada.ts` do web): o nível acima de 0,02 conta como fala, e a pessoa continua falando 400 ms depois de parar; `medir`, `esquecer` e `falando(agora)`. 4 testes de unidade. **Ninguém o alimenta ainda:** o nível (o `audioLevel` da libwebrtc) vem da mídia, quando ela for ligada.
- **`src/gerenciador.rs`:** ao ligar o vídeo (o "Ativar vídeo" daqui ou a resposta ao WS 56), os `dados` da chamada passam também a `TipoChamada::Video`, como o servidor grava (antes só o `estado.tipo`).
- **`src/lib.rs`:** `pub mod quadros` e `pub mod fala`.
- **`tests/gerenciador.rs`:** `a_chamada_de_audio_que_ganha_video_passa_a_video_tambem_nos_dados` (quem liga anuncia uma vez; quem responde "Apenas assistir" passa os dados a vídeo sem anunciar).

### A tela (`app/`)
- **`forms/chamada/chamando.json`** (edições pequenas, relidas a cada vez):
  - no cabeçalho, os três botões dos modos (`btnModoGrade`, `btnModoDestaque`, `btnModoUnica`, marcáveis, com o estilo novo `modo_da_chamada`);
  - a pílula `btnAdicionarAChamada` (o `person_add`), no `tab_order` e na vista `estreita`;
  - no centro (o padding passou de 24 para 12, e o ícone de quem liga ganhou a margem de cima): o `pnlPedidoDeVideo` ("Vídeo ativado", o texto, "Apenas assistir" e "Transmitir também"); o `lytQuadrosDaChamada` com a grade (`grdQuadrosDaChamada`, uma `GridLayout`) e o destaque (`lytDestaqueDaChamada`: a faixa `grdFaixaDaChamada` à direita, as setas e o `lytQuadroPrincipal`); e o modelo escondido do quadro (`lytModelosDaChamada` › `pnlQuadroDaChamada`: o lugar do avatar, a situação, o "Chamar de novo" e o nome).
- **`forms/chamada/adicionar.json` (novo, `frmAdicionarAChamada`)** e o registro no `Conversa.aylisproj`: o título "Adicionar à chamada", o filtro, a lista com a caixa, a inicial e o nome, o aviso "Nenhum contato disponível para adicionar.", "Cancelar" e "Adicionar".
- **`themes/conversa-claro.json`:** os estilos `Panel.quadro_da_chamada`, `Panel.quadro_do_convidado`, `Panel.pedido_de_video`, `Button.chamar_de_novo`, `Button.modo_da_chamada` e `Button.seta_da_chamada`, só com os nomes da paleta.
- **`rust/src/telas/chamada/quadros.rs` (novo):** copia o modelo do quadro para cada `Quadro` da `Disposicao`, no lugar do modo (o mesmo jeito das respostas da postagem no chat: `copias_das_respostas` e `peca_da_copia`), com o avatar do app (`AvatarConversa`, posto no modelo uma vez por janela, antes das cópias). Até a mídia ligar o vídeo, o quadro mostra a inicial e o nome ("(você)" no meu). Também:
  - o clique (e o Enter/Espaço) num quadro da grade ou da faixa o põe em destaque; no grande, volta à grade; o convidado não tem clique;
  - os modos só na chamada de vídeo, com os quadros e a janela de 400 ou mais (como o web, que os esconde na janela flutuante);
  - as colunas e a altura das linhas da grade pela área (o redimensionar refaz; pedido 25);
  - o "Chamar de novo": um clique por vez em cada convidado até o servidor responder; a recusa sai no aviso, com o texto do servidor ou "Erro ao chamar de novo" (o `erroMsg` do web);
  - o pedido de vídeo: "<nome> ativou o vídeo. Deseja transmitir seu vídeo também?" e os dois botões (o `responder_video`); sem resposta, o gerenciador fica só assistindo em 15 s;
  - a pílula "Adicionar usuário" só na ativa;
  - no meu quadro, entrando sem microfone nem câmera, "Somente recepção" (6.26, CHA-21; as pílulas "Ativar microfone"/"Ativar câmera" já existiam);
  - enquanto chama (ninguém atendeu), fica o meio de antes; a partir de quando alguém entra (ou eu atendo), os quadros.
- **`rust/src/telas/chamada/adicionar.rs` (novo):** os contatos fora da chamada (sem quem está nos dados em qualquer status, sem mim e sem os bots, pelo nome), ninguém marcado, um `PUT` por pessoa na ordem da lista (o `adicionar` do gerenciador, que relê os dados e avisa a recusa); a marcação e o filtro são os da `QuemPrecisaConfirmar` (a mesma janela de escolher pessoas). A janela fecha quando a chamada deixa de estar ativa.
- **`rust/src/telas/chamada/chamando.rs`:**
  - na de áudio, a pílula da câmera é o "Ativar vídeo" (só na ativa, travada enquanto liga; escondida sem a permissão `chamada_video`), e o clique chama o `ligar_video` (a câmera só por esse clique);
  - o `preencher` chama o `quadros::preencher`, e o redimensionar refaz os quadros;
  - o teste da pílula da câmera na de áudio mudou para o "Ativar vídeo".
- **`rust/src/telas/chamada/mod.rs`:** os módulos novos e o `quadros::ao_mudar` na ponte do estado.
- **`rust/src/forms/chamada/chamando.rs`:** os handlers dos modos, das setas, do pedido de vídeo e do "Adicionar usuário"; **`rust/src/forms/chamada/adicionar.rs` (novo):** os do `frmAdicionarAChamada`.
- **`locales/pt-BR.json`:** os textos novos (os do web quando existem).
- `aylis-tool generate app/Conversa.aylisproj` rodado depois dos forms (o `generated/`, o `code-sync.json` e os ícones novos no `assets/icons/material.txt`); sem o `cargo fmt`.

## Como foi verificado
**Nada compilado nem rodado** (pedido do responsável): falta a sessão principal compilar e rodar a bateria (`ferramentas\verificar.ps1`), com o `cargo fmt -p conversa` depois do gerador.

Testes escritos e não rodados:
- `crates/conversa-chamada/src/quadros.rs`: 12 de unidade (a grade com os convidados e a linha repetida, chamando sem ninguém, quem entrou e saiu não é convidado, o destaque com e sem escolha, o destaque de quem saiu, a tela única e a de quem não chegou, as setas, a tela compartilhada, o conectado que os dados não trazem, as colunas);
- `crates/conversa-chamada/src/fala.rs`: 4 de unidade;
- `crates/conversa-chamada/tests/gerenciador.rs`: 1 (os dados passam a vídeo);
- `app/rust/src/telas/chamada/quadros.rs`: 6 de unidade; `adicionar.rs`: 3; `chamando.rs`: o da câmera na de áudio, mudado;
- `app/rust/tests/quadros_da_chamada.rs` (novo, sem janela, com o núcleo, a mídia falsa e o servidor e o socket falsos): a grade ao atender; o "Não atendeu" com o "Chamar de novo" (o corpo do `POST` e a volta a "Chamando..."); o 57 `participantes`; o pedido de vídeo com o "Apenas assistir" (tela única no Bruno, sem anunciar de novo); os modos e o clique nos quadros (destaque, faixa, setas, de volta à grade); o "Ativar vídeo" (o `POST /chamada/video`, os dados a vídeo, os modos); o "Adicionar à chamada" (só Carla e Duda, ninguém marcado, o `PUT` com a Duda).
- O `textos_e_cores.rs` deve pegar os textos novos (todos no catálogo) e nenhuma cor solta.

### Provocações a fazer (cada uma deve derrubar um teste)
1. No `dispor`, pôr os convidados também no destaque → `o_destaque_poe_o_escolhido_grande...` falha.
2. Tirar o `vistos.insert` dos convidados → a linha repetida vira dois quadros (`a_grade_tem_eu_primeiro...`).
3. No destaque de quem saiu, cair no primeiro outro em vez da grade → `o_destaque_de_quem_saiu_volta_a_grade`.
4. Na tela única de quem não chegou, cair em mim em vez da grade → `a_tela_unica_de_quem_ainda_nao_chegou...`.
5. Trocar o `rem_euclid` por `%` no `vizinho` → `as_setas_da_tela_unica_dao_a_volta` (o −1 do primeiro).
6. `colunas_da_grade(2, …)` sempre 2 → `as_colunas_seguem_o_web` e o `columns == 1` da tela.
7. `LIMIAR_DE_FALA` com `>=` → `acima_do_limiar_conta_como_fala...`; o `SEGURA_A_FALA` com `<` → `segura_400_ms...`.
8. Tirar a linha `dados.tipo = TipoChamada::Video` do `ativar_video` → o teste novo do gerenciador e o `o_ativar_video...` da tela.
9. No `contatos_fora_da_chamada`, deixar passar os bots ou quem recusou → `so_os_contatos_fora_da_chamada...` e o teste da tela.
10. O `escolhidos` pela `escolha()` (que dá `None` com todos marcados) → `ninguem_vem_marcado...`.
11. Não travar o "Chamar de novo" (sem o `chamando_de_novo`) → clicar duas vezes manda dois `POST` (a acrescentar ao teste da tela, se a sessão principal quiser).
12. Mostrar os modos na de áudio → `atendida_mostra_a_grade...` (o `btnModoGrade` escondido) e o de unidade dos modos.
13. O clique no grande pondo em destaque em vez de voltar à grade → `o_clique_poe_em_destaque...` e `os_modos_do_cabecalho...`.
14. O "Ativar vídeo" sem conferir a fase → a pílula na chamada que chama (`chamando.camera.visivel`).
15. O "Somente recepção" sem o `quadro.eu` → aparece nos outros (`entrando_sem_microfone...`).

### 👤 O teste real (avisar o responsável antes: toca como chamada real)
Com o servidor de desenvolvimento e duas contas de teste (`docs/desenvolvimento/servidor-de-dev.md`), uma no desktop e uma (ou duas) no web:
1. **Grade e convidados (CHA-25):** do web, ligar para o desktop e mais uma conta que não atende; atender no desktop: a grade com "você", quem ligou e o terceiro com "Chamando..."; deixar o terceiro recusar: "Não atendeu" com o "Chamar de novo"; clicar: toca de novo no web do terceiro, e o quadro volta a "Chamando...".
2. **Modos (CHA-12):** numa chamada de vídeo, os três botões do cabeçalho; destaque, tela única com as setas, o clique nos quadros; estreitar a janela abaixo de 400: os modos somem.
3. **Áudio → vídeo (CHA-16):** numa de áudio, a pílula "Ativar vídeo" no desktop: o web recebe o "Vídeo ativado"; no fim, a mensagem da ligação e o histórico dizem vídeo. Do web, ativar o vídeo: o desktop pergunta; "Apenas assistir" abre a tela única em quem ligou; sem responder, em 15 s fica só assistindo. A câmera só aparece no web com a mídia ligada (6.4).
4. **Adicionar (CHA-14):** na ativa, "Adicionar usuário", marcar um contato e "Adicionar": toca no web dele, e ele aparece na grade com "Chamando...".
5. **Somente recepção (CHA-21):** entrar sem microfone (com a mídia ligada): "Somente recepção" no meu quadro, e o outro lado se ouve aqui.

## Decisões
- **A regra no núcleo** (`conversa_chamada::quadros`), testável sem tela; a janela só copia o modelo do quadro do form (o visual fica no JSON; o código só decide).
- **Enquanto chama, o meio de antes**, e os quadros a partir de quando alguém entra: a janela de 420×350 ficaria cheia com a grade de quem ainda não atendeu. O web mostra a grade já chamando; a conferir com o responsável.
- **O "Ativar vídeo" é a pílula da câmera** na chamada de áudio (o web tem o botão "Vídeo" na barra da chamada de áudio), com a permissão `chamada_video`.
- **O "Adicionar à chamada" é uma janela própria**, com a marcação da `QuemPrecisaConfirmar` (os contatos no lugar dos membros), sem os bots (não atendem; o web os mostra).
- **Os modos escondidos abaixo de 400 de largura**, pelo código (a vista `estreita` esconderia o botão, mas o código também decide quando eles aparecem).

## Pendências / próximos passos
- **Depende da mídia ligada (6.4):** o vídeo no lugar do avatar (o controle leve da IR-25, pedido 26), a lista dos conectados vinda da mídia (no lugar do "Entrou" dos dados), o nível do áudio para o `DetectorDeFala` e o anel verde no quadro (CHA-19 fica parcial), a câmera que abre de verdade no "Ativar vídeo" e no "Transmitir também", e a escuta do "Somente recepção".
- A foto da pessoa no avatar do quadro (hoje só a inicial).
- O pedido 25 ao Aylis (a `GridLayout` que divide a altura entre as linhas); o app calcula a altura da linha.
- Compilar, `cargo fmt -p conversa`, rodar a bateria e as provocações; o 👤 acima.

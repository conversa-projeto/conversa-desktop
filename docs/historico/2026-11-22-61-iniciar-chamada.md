# 2026-11-22 · 61 · Etapa 6.6: iniciar a chamada

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código, testes e documentação
- **Itens:** `TODO.md` 6.6; FC-705; CHA-01
- **Branch:** `lote/2026-11-22-r7-a`
- **Commits:** `bc31462` (o código, os testes e o registro); as marcas no `TODO.md` no commit seguinte

## Contexto
O gerenciador (6.2, registro `2026-11-15-41`) já sabia ligar: o `ligar(tipo, participantes, conversa)` abre a mídia, põe a mim na lista, chama o `PUT /chamada/iniciar`, toca o `chamando.mp3` em laço, cancela em 45 s sem resposta e desfaz tudo em erro. Faltava quem o chamasse:
- os botões "Chamada de voz" e "Chamada de vídeo" do cabeçalho do chat só apareciam, travados (3.2);
- a bolha da ligação (3.7) e o "Ligar novamente" do histórico (6.16) tinham os dados, sem o clique;
- quem liga não via nada na tela.

O ADR 0004 continua proposto, então a mídia do app é a `MidiaAusente` (registro `2026-11-15-49`). Com ela, o `ligar` parava no "Não foi possível acessar o microfone". O pedido da rodada 7: a chamada sai sem a mídia, e a escolha "vídeo" só vai no `tipo` do pedido e no estado; a câmera nunca abre.

As referências:
- **web:** `App.vue` (`solicitarChamada`: a direta com o outro e eu, o grupo com os `usuariosConversaAtiva`; o erro na faixa vermelha), `stores/call.ts` (`iniciarChamada`, o "Ja existe uma chamada em andamento") e o cabeçalho do `CallWindow.vue`/`CallBar.vue` ("Chamando...", "Em chamada", "Encerrando...", o tipo);
- **Kotlin:** `feature/chamada` `Ligar.kt` (o `LigarViewModel`: `ligar`, `ligarPara`, `ligarParaUsuario`, e os textos de `textoDoAviso`), o `LigarViewModelTest.kt` e o `Bolhas.kt` (a bolha da chamada com o `clickable { aoLigar(tipo) }`).

## O que foi feito

### O gerenciador sem a mídia (`crates/conversa-chamada`)
- **`src/pecas.rs`:** o `MidiaChamada::ausente()`, com o padrão `false`. Diz que o app não tem mídia nenhuma.
- **`src/ausente.rs`:** a `MidiaAusente` diz `true`, e o texto do módulo explica o novo caminho do "Ligar".
- **`src/gerenciador.rs` (`Interno::ligar`):**
  - sem o microfone, só avisa e desfaz quando a mídia existe (`!self.midia.ausente()`); com a ausente, segue só com a sinalização, com o `microfone_ligado` e o `camera_ligada` falsos;
  - não publica sem mídia nenhuma (como o `atender` já fazia).
- **`src/gerenciador.rs`:** o `no_runtime` e o `avisar` (`pub(crate)`) para o `Ligar` usar o runtime e o canal de avisos do gerenciador.
- **`src/falsos.rs`:** o `ConfigDaMidiaFalsa::ausente`, para os testes fazerem o papel da `MidiaAusente`.
- **`src/ligar.rs` (novo), o `Ligar` (o porte do `LigarViewModel`):**
  - `ligar(conversa, bots, tipo)`:
    - na direta, o outro e eu; a direta com um bot não liga (o bot nunca atende, 2.27);
    - no grupo, os membros de agora pelo `GET /conversa/usuarios`, buscados no runtime do gerenciador (a tela não espera);
    - a falha da busca sai nos avisos como `Falhou`, com o texto do servidor;
  - `ligar_para(tipo, participantes, conversa)`: o "Ligar novamente";
  - `ligar_para_usuario(usuario, conversa)`: o "Ligar" do perfil (8.4), voz, ele e eu;
  - o `MembrosDaConversa` (*trait*), com a implementação sobre o `ConversasRepositorio`.

### A tela (`app/`)
- **`app/forms/chamada/chamando.json` (novo), o `frmChamando`:** a janela de quem liga, com a tela toda no form e os estilos que a recebida já usa:
  - o círculo verde com o ícone do tipo;
  - "Chamando..." (o título);
  - para quem (cortado com reticências, todos os nomes na dica);
  - o tipo ("Somente Áudio" / "Vídeo + Áudio");
  - o botão vermelho redondo com o rótulo embaixo.

  O projeto ganhou o form depois do `frmChamadaRecebida`.
- **`app/rust/src/telas/chamada/chamando.rs` (novo):**
  - **Abrir:** a janela abre nas fases `Chamando`, `Conectando` e `Ativa`. A recebida atendida também abre: sem a janela da chamada (6.13), seria o único jeito de sair dela.
  - **Os textos:** "Em chamada" e "Sair da chamada" depois de atendida; "Encerrando..." com o botão travado só na que já está aberta (recusar uma recebida não a abre).
  - **Fechar:** fecha no `Inativo` pelo `ui.free` (IR-74). Abre sem dona (o botão próprio na barra de tarefas), e o "×" só minimiza: a chamada continua.
- **`app/rust/src/forms/chamada/chamando.rs` (novo):** o `form_close_query` (recusa o fechar e minimiza) e o `btnDesligar_click`, que posta o comando único.
- **`app/rust/src/telas/chamada/mod.rs`:**
  - o `usar_o_gerenciador` monta o `Ligar` (os membros pelo `ConversasRepositorio` do núcleo) e leva o estado também ao `chamando`;
  - uma ponte dos `avisos()` do gerenciador para um diálogo só com o "OK" (o web mostra a faixa; o Kotlin, o `Snackbar`), com os textos do Kotlin (`texto_do_aviso`);
  - o `ligar_na_conversa(ui, conversa, tipo)`: a conversa da lista da conta e os bots dos contatos;
  - o `ligar_para` (o histórico);
  - o `desligar(ui)`: o comando único do botão vermelho (6.12).
- **`app/forms/chat/chat.json`:** só o `on_click` do `btnChamadaVoz` e do `btnChamadaVideo`, sem o `enabled: false`.
- **`app/rust/src/forms/chat/chat.rs`:** o `btnChamadaVoz_click` e o `btnChamadaVideo_click` postam o `ligar_na_conversa` com o tipo.
- **`app/rust/src/telas/chat/ligacao.rs` (o mínimo no chat):** o `ligar_pela_bolha` liga a bolha da ligação, sem componente novo no `chat.json`:
  - o cursor de mão e a dica "Ligar de novo";
  - o clique liga nesta conversa com o tipo da bolha, se o cabeçalho deixa (a permissão do tipo, e nunca para um bot).
- **`app/forms/chamadas/chamadas.json` e `app/rust/src/telas/chamadas/ligacao.rs`:** o "Ligar novamente" sem o `enabled: false`. O clique vai ao `ligar_para` com o tipo e todos os participantes, sem abrir a conversa (o `@click.stop` do web).
- **`app/locales/pt-BR.json`:** dez textos, em ordem: "Chamada", "Chamando...", "Em chamada", "Encerrando...", "Já existe uma chamada em andamento", "Ligar de novo", "Não foi possível acessar o microfone", "Não foi possível completar a chamada" (e com ": {0}") e "Sair da chamada".
- O `aylis-tool generate` refez o `generated/` e o `code-sync.json`.

## Como foi verificado
- **`crates/conversa-chamada/tests/ligar.rs` (novo, 9, no tempo pausado):**
  - o porte do `LigarViewModelTest.kt`: ligar para a pessoa é voz na direta, com ela e eu (`iniciar audio [7, 9] conversa 3`);
  - a direta liga para o outro e eu, sem buscar os membros, e o `chamando.mp3` toca;
  - o grupo busca os membros e liga com todos, de vídeo;
  - a busca dos membros que falha avisa com o texto do servidor, e nada liga;
  - a direta com um bot não liga;
  - sem a conta da sessão, nada liga;
  - o "Ligar novamente" vai com as mesmas pessoas e o mesmo tipo;
  - sem a mídia, o vídeo vai só no tipo: nada publicado, microfone e câmera fechados, o toque tocando e sem o aviso do microfone;
  - sem a mídia, os 45 s sem resposta cancelam e o toque para.
- **`ligar.rs` (1 de unidade):** o `com_eu` põe a mim no fim, sem repetir.
- **`app/rust/tests/iniciar_chamada.rs` (novo, 7 e as fotos).** Sem janela, com a `MidiaAusente`, o `LacoFalso` (nada toca) e o servidor e o socket falsos:
  - "Chamada de voz" na direta manda `{"tipo":1,"usuarios":[{"id":8},{"id":7}],"conversa_id":42}`. A janela abre sem dona, com "Chamando...", "Bruno Lima" (sem mim), "Somente Áudio", o ícone e o "Cancelar", e o `chamando.mp3` toca;
  - "Chamada de vídeo" vai com o tipo 2, e a chamada fica sem a mídia (câmera e microfone fechados); a janela diz "Vídeo + Áudio";
  - no grupo, os membros vêm do servidor na hora;
  - ligar com a chamada aberta mostra o "Já existe uma chamada em andamento" sem outro `PUT`;
  - o 403 do servidor desfaz tudo (a janela fecha, o toque para) e o diálogo diz o motivo;
  - a bolha de vídeo liga de novo com o tipo 2 (o cursor e a dica);
  - o "Ligar novamente" do histórico manda o tipo e as três pessoas, sem sair da seção.
- **Os testes que mudaram:** o `chat.rs` (os botões de ligar não estão mais travados; o "Pesquisar" continua) e o `historico_de_chamadas.rs` (o "Ligar novamente" ligado).
- **As fotos** (`--ignored`, em `target/fotos`), olhadas uma a uma:
  - `ligar-cabecalho.png`: o cabeçalho da direta com os dois botões ligados e as bolhas da ligação;
  - `chamando-voz.png`, `chamando-video.png`;
  - `chamando-grupo.png`: os nomes cortados com reticências;
  - `chamando-em-chamada.png`: "Em chamada" e "Sair da chamada";
  - `ligar-ja-existe.png`: o aviso.
- `cargo fmt`; os dois `clippy` (`--all-targets -D warnings` e a regra de produção) no `conversa-chamada` e no `conversa`; os testes dos dois; `cargo test -p conversa` no fim do bloco.
- **Provocações (`provocar-lote.ps1`): 12 de 12 pegas.**
  - **No `conversa-chamada`:**
    - a direta com bot liga;
    - o `com_eu` sem mim;
    - a falha dos membros sem o texto do servidor;
    - a mídia ausente volta a avisar o microfone.
  - **No app:**
    - os nomes com o meu;
    - o "Sair da chamada" enquanto chama;
    - o aviso trocado;
    - a bolha de vídeo nunca liga;
    - o histórico sem as pessoas;
    - o vídeo do cabeçalho vira voz;
    - a janela com a principal por dona;
    - a janela aberta que não se refaz.

  A 11ª deu E0432 duas vezes: outro lote compilava o mesmo crate no `target` comum. Pegou na terceira.
- ⚠️ 👤 **Não feito (toca como chamada real):** ligar do desktop para o web, ver tocar lá e conectar ao atender. Fica `[ ]` no `TODO.md`.

## Decisões
- **Sem a mídia, a chamada sai só com a sinalização.** A `MidiaAusente` diz que é ausente, e o gerenciador não confunde isso com o microfone que não abriu: com a mídia de verdade (6.4), o aviso do microfone continua.
- **O `Ligar` fica no `conversa-chamada`, não no app:** é regra (quem entra na chamada) e tem teste no tempo pausado. O app só acha a conversa na lista da conta e os bots nos contatos.
- **Os membros do grupo vêm na hora**, como o Kotlin (o web usa os que já estão na tela). A ordem é a do repositório (pelo nome), comigo entre eles; o servidor não liga para a ordem.
- **A janela de "chamando" também serve à chamada atendida, até a 6.13.** Sem ela, quem atende pelo desktop não teria como sair (só esperar o outro lado). O "×" não desliga (seria fácil desligar sem querer): minimiza.
- **Os avisos do gerenciador viram um diálogo com o "OK"** (o `dialogos::avisar` do app), com os textos do Kotlin (o web diz o mesmo sem acento).
- **A bolha da ligação liga só com a permissão do tipo** (o cabeçalho já sabe a permissão e o bot), como os botões do cabeçalho.

## Pendências / próximos passos
- **6.12:** o mesmo comando do botão vermelho na bandeja e nos botões da miniatura.
- **6.13:** a janela da chamada ativa no lugar da de "chamando" depois de atendida.
- **O ⚠️ 👤 do `TODO.md` (6.6):** avisar o responsável antes, porque toca como chamada real.
- **Para quem junta as branches:**
  - o `MidiaChamada` ganhou o `ausente()` (com padrão), e o `ConfigDaMidiaFalsa`, o campo `ausente`;
  - o `.aylisproj` ganhou o `frmChamando` depois do `frmChamadaRecebida`;
  - o `chat.json` só mudou nos dois botões (o lote C é o dono do resto), e o `chat.rs` dos testes, na volta dos botões do cabeçalho;
  - o `telas/chat/ligacao.rs` ganhou o `ligar_pela_bolha` (uma linha no `preencher_a_bolha` e a função antes do `PecasDaChamada`);
  - o `forms/chat/chat.rs` ganhou os dois handlers no fim do `impl`;
  - o `pt-BR.json` ganhou dez textos.

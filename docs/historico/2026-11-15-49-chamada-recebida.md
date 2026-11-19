# 2026-11-15 · 49 · Etapa 6.7: a chamada recebida

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código, testes e documentação
- **Itens:** `TODO.md` 6.7 (e as notas da 6.8 e da 6.10); FC-706; CHA-03; NOT-05; E1 (o contorno da S44); IR-19 e IR-20 (os contornos); IR-74 e IR-75 (novas); S64 (nova)
- **Branch:** `lote/2026-11-15-r6-a`
- **Commits:** `10b210f` (o wip da pausa do disco cheio, com o código), `0a75b41` (o wip com a linha do índice) e `1529228` (a verificação depois da pausa e as provocações)

## Contexto
O gerenciador de chamadas (6.2, registro `2026-11-15-41`) já buscava os dados no WS 51 e dizia "está tocando" (o `EstadoChamada::tocando`), mas ficava fora do `main.rs`: o toque, os toasts e as janelas eram só *traits* com os falsos. A 6.7 liga tudo isso ao app:
- a janela própria da recebida, no topo e sem roubar o teclado;
- o toast com "Atender" e "Recusar" (o contorno da IR-19);
- o toque em laço e o piscar do botão (o contorno da IR-20);
- a regra da pessoa longe do computador: não toca nem recusa (E1, o contorno da S44).

O ADR 0004 continua proposto. Por isso a mídia é a ausente: o "Atender" vai até o `POST /chamada/entrar`, sem som. O web é a referência da tela:
- `components/IncomingCallModal.vue`: "Chamada recebida", "<nome> está ligando...", "Vídeo + Áudio" ou "Somente Áudio", os botões redondos e o "Atender só assistindo" na de vídeo;
- `composables/useCallPopup.ts`: o toast "<nome> está ligando (Vídeo)".

## O que foi feito

### A pessoa longe (núcleo e gerenciador)
- **`crates/conversa-dados/src/conexao.rs`:** a `ConexaoTempoReal::pessoa_longe()`, um `Estado<Option<MotivoDoFechamento>>`. É o motivo da regra D14 (2.17) calculado **sem contar a chamada**: a sessão bloqueada, sem entrada há 10 min ou o computador suspenso. A regra do socket continua a mesma: com chamada, ele fica aberto.
- **`crates/conversa-chamada/src/gerenciador.rs`:** a `PecasDaChamada` ganhou o `pessoa_longe` (o `do_nucleo` assina o do núcleo).
  - **Longe, o 51 e a pendente nova não tocam nem recusam:** a chamada nem abre e não fica lembrada. Se a pessoa volta e a chamada ainda toca, a pendente seguinte (6.11) ou o 51 de um "Chamar de novo" tocam.
  - **A pessoa que sai enquanto toca:** a tarefa `vigiar_a_pessoa` (no trabalho da chamada) para o toque e fecha o toast e a janela pelo `encerrar(false)`. Não manda nada ao servidor e não lembra a chamada.
  - **O que fica igual:** o ocupado (6.9) ainda recusa a outra chamada, e depois de atender nada muda.
- **O teste do lote B ajustado:** o `com_o_nucleo.rs` esperava que a chamada **tocando** mantivesse o socket aberto com a sessão bloqueada. Agora quem mantém é a chamada atendida, e a tocando para (o teste novo abaixo).

### O toque
- **`crates/conversa-midia/src/toques.rs` (novo):** o `SaidaEmLaco` (*trait*: tocar o toque ou o "chamando" em laço, e parar), com:
  - o `LacoDoSistema`, o de verdade: o `AudioPlayer` do `aylis-media` com o `set_looping`, numa thread por toque. A saída escolhida volta para a padrão se não abrir. O teto é de 120 s, e uma "vez" atômica faz o `parar` vencer um `tocar` ainda abrindo;
  - o `LacoFalso` dos testes, que só guarda o que fez.
- **`crates/conversa-chamada/src/toque.rs` (novo), o `ToqueDoComputador`:**
  - o `ToqueChamada` de verdade sobre o `SaidaEmLaco`;
  - toca na saída dos sons das preferências (5.2);
  - no "não perturbe" com a escolha de só piscar (5.10), a recebida não sai (o mesmo `aviso_da_chamada_agora` do `chamada_recebida`);
  - o mudo das mensagens (`sons_mudos`) não cala a chamada.
- **`crates/conversa-chamada/src/ausente.rs` (novo), a `MidiaAusente`:** a mídia de antes da 6.4. Não abre nada, e o `publicar` diz que falta.
- **`crates/conversa-chamada/Cargo.toml`:** o `conversa-midia` e o `conversa-sessao`, permitidos pelas regras de dependência.

### A tela
- **`app/forms/chamada/recebida.json` (novo), o `frmChamadaRecebida`, com a tela toda no form:**
  - `topmost`, `activate_on_show: false`, `screen_center`, borda simples;
  - o círculo verde com o ícone do tipo;
  - o título, "<nome> está ligando..." (cortado com reticências, com a frase inteira na dica) e o tipo;
  - os dois botões redondos com o rótulo embaixo;
  - o "Atender só assistindo" (só na de vídeo; a janela encolhe 44 sem ele);
  - o `ntfChamada`, número 3, prioridade baixa, fixo.

  Os estilos são do tema (`icone_recebida`, `atender_chamada`, `recusar_chamada`, `so_assistir`, no fim do `conversa-claro.json`), só com cores da paleta. Os textos estão no `pt-BR.json`, os mesmos do web. O projeto ganhou o form no fim da lista.
- **`app/rust/src/forms/chamada/recebida.rs`:** os handlers só postam para o `ligacao`: o "×" (`form_close`), os botões, o clique e os botões do toast.
- **`app/rust/src/telas/chamada/mod.rs` (novo):**
  - o `usar_o_gerenciador(ui, toque, midia, relogio)` monta o `GerenciadorChamadas::do_nucleo` com os toasts e as janelas da tela (postam para a tela) e uma ponte na janela principal que leva o estado ao `ligacao`;
  - o `gerenciador(ui)`;
  - os textos (`texto_de_quem_liga`, com "Alguém" sem o nome; `texto_do_tipo`; `corpo_do_toast`; `acoes_do_toast`) e o ícone do tipo.
- **`app/rust/src/telas/chamada/ligacao.rs` (novo):**
  - **Abrir:** a janela abre quando a chamada toca de verdade e fecha quando deixa de tocar; a chamada nova no lugar da outra troca a janela. Ela abre sem dona (`show_owned` com `None`), então aparece com a principal minimizada ou na bandeja.
  - **Ao abrir:** chama o `nao_perturbe::chamada_recebida` (o botão da principal pisca), e o toast só sai junto do toque e com o serviço de notificações do sistema.
  - **Fechar:** solta o form (`ui.free`, IR-74), tira o toast e apaga o piscar.
  - **O "×":** só esconde, e o toque continua. O clique no toast traz a janela de volta, agora com o foco (IR-75).
  - **Os botões:** só pedem ao gerenciador (`atender`, `atender(true)` no só assistir, `recusar`).
- **`app/rust/src/main.rs`:** o gerenciador de verdade, depois dos toasts e do piscar: o `ToqueDoComputador` sobre o `LacoDoSistema` (o `toque.mp3` e o `chamando.mp3` embutidos), as preferências, o "não perturbe", a `MidiaAusente` e o relógio do sistema. O `app()` e os testes não ligam nada; os testes ligam os falsos.
- **`app/rust/src/telas/janela_escondida.rs`:** a nota de que a chamada recebida continua com a principal escondida (o toque é do gerenciador, e a janela é independente).
- **`app/rust/Cargo.toml`:** o `conversa-chamada`.
- O `aylis-tool generate` refez o `generated/` e o `code-sync.json` e pôs os quatro ícones novos no `material.txt`.

### Documentos
- **Doc 08:** a **S64** 🆕. O 51 não diz o tipo nem o nome de quem liga, então a janela espera o `GET /chamada/dados`.
- **Doc 09:**
  - a **IR-74** 🆕: o `close` pelo código traz outra janela para a frente;
  - a **IR-75** 🆕: não dá para mostrar com o foco, uma vez, o form que abre sem ele;
  - a nota dos contornos da IR-19 e da IR-20 em uso na 6.7.

## Como foi verificado
- **`crates/conversa-chamada/tests/longe.rs` (novo, 8, no tempo pausado):**
  - com cada um dos três motivos, o 51 não toca nem recusa (nem busca os dados, nem lembra);
  - a pendente nova com a pessoa longe não toca, e na volta toca;
  - a pessoa que sai enquanto toca para o toque sem recusar: a ordem do `encerrar` e a chamada não lembrada;
  - a que parou volta a tocar se a pessoa volta a tempo;
  - com os dados a caminho, não chega a tocar;
  - depois de atender, nada muda;
  - o ocupado com a pessoa longe ainda recusa a outra;
  - com a pessoa no computador, os 45 s recusam como "não atendeu".
- **`crates/conversa-chamada/tests/toque.rs` (novo, 3):**
  - a recebida e o chamando tocam em laço, e o parar cala;
  - toca na saída escolhida, e o mudo das mensagens não cala a chamada;
  - no "não perturbe", toca por padrão e, com o só piscar, não sai som.
- **`crates/conversa-chamada/tests/com_o_nucleo.rs` (+1):** com o núcleo de verdade, bloquear a sessão enquanto toca para o toque sem o `recusar`, a regra fecha o socket e a `pessoa_longe` diz "sessão bloqueada".
- **`crates/conversa-dados/tests/regra_d14.rs`:** a `pessoa_longe` diz o motivo também com a chamada aberta (o socket fica), e volta a `None` ao desbloquear.
- **`app/rust/tests/chamada_recebida.rs` (novo, 10 e a foto).** Sem janela, com o servidor e o socket falsos, os toasts do "Windows" falsos, o `PiscarFalso` e o `LacoFalso`: nada toca, nada pisca, nenhum toast de verdade.
  - **O 51:** a janela abre aberta, no topo, sem dona e sem pedir o foco, com os textos, o ícone e a altura de voz; o toast tem o título, o corpo, as ações, o silêncio e o fixo; o toque em laço; o piscar sem parar.
  - **A de vídeo:** o "Atender só assistindo", o texto e a altura; o clique nele entra.
  - **Recusar pela janela:** um `recusar` `{"id":20}` e tudo fecha: o form solto, o toque parado, o toast escondido, o piscar apagado.
  - **Pelo toast:** o "Atender" entra (a chamada fica `Ativa`), e o "Recusar" recusa.
  - **O "×":** só esconde, o toque, o toast e o piscar continuam, e nada vai ao servidor; o clique no toast traz a janela com o foco, e o próximo `show` volta a ser sem o foco; o 52 fecha tudo.
  - **A principal minimizada e na bandeja:** a janela aparece e toca (a `janela_escondida` não cala).
  - **O silêncio com o só piscar:** a janela abre e pisca, sem o toque e sem o toast.
  - **O 52 tocando:** fecha tudo, sem REST.
- **`telas::chamada` (2 de unidade):** os textos como os do web, e "Alguém" sem o nome.
- **As fotos** (`--ignored`, em `target/fotos`), conferidas uma a uma:
  - `chamada-recebida-voz.png`;
  - `chamada-recebida-video.png`;
  - `chamada-recebida-nome-comprido.png`: o nome cortado com reticências, a frase inteira na dica;
  - `chamada-recebida-principal-atras.png`: a janela por cima da principal, com a sombra que o Windows põe, desenhada no teste.
- `cargo fmt`; `cargo clippy -p <crate> --all-targets -- -D warnings` e a regra de produção no `conversa-dados`, no `conversa-midia`, no `conversa-chamada` e no `conversa`; os testes dos quatro; `cargo test -p conversa` no fim do bloco.
- **Provocações: 13 de 13 pegas** (o `provocar-lote.ps1`, cada uma restaurada):
  - **na tela (`chamada_recebida`):**
    - o clique no toast sem o foco;
    - o toast no silêncio e sem ele no toque;
    - o piscar que não apaga no fim;
    - o `close` no lugar do `free` (o form não é solto);
    - o "×" que recusa;
    - o "Atender só assistindo" na de voz;
    - a ação "atender" com outro nome;
    - o "Recusar" do toast que atende;
  - **nos textos (de unidade):** o nome de quem liga tirado de outro participante;
  - **no gerenciador (`longe`):**
    - a pessoa longe ignorada no 51;
    - a chamada lembrada quando a pessoa sai;
  - **no toque (`toque`):** o só piscar que toca;
  - **no núcleo (`regra_d14`):** a `pessoa_longe` contando a chamada.
- **Depois da pausa do disco cheio** (o `target\debug` foi apagado), tudo de novo: o fmt, os dois clippy e os testes dos quatro crates, e o `cargo test -p conversa` inteiro.
  - O primeiro `cargo test -p conversa` caiu por fora do código: o `conversa.exe` preso (os error 5), depois um teste apagado pelo vigia do disco (os error 2).
  - No terceiro, sob a carga dos outros lotes, falharam dois testes da `gravacao_no_chat` ("a mensagem foi", o prazo de espera) e o *doctest* (E0463, a corrida do `target` comum). Sozinhos, passaram: 9 de 9 e o *doctest*.
- ⚠️ 👤 **Não feitos (tocam como chamada real):** ligar do web e ver a janela no topo e ouvir o toque; recusar e ver o toque parar no web e no celular; o celular tocando junto; a sessão bloqueada pelo responsável. Ficam `[ ]` no `TODO.md`.

## Decisões
- **A pessoa longe é a regra D14 sem a chamada.** É a mesma conta (`MotivoDoFechamento::de`), e o socket fechado pela D14 é a pessoa longe por definição: com ele fechado, o 51 nem chega, e a pendente do *polling* (6.11) também não toca.
- **Quem sai enquanto toca para sem recusar e sem lembrar a chamada.** Quem decide é o celular: o primeiro aparelho a recusar derruba o toque de todos (pegadinha 119 do doc 01). A chamada não lembrada pode voltar a tocar pela pendente, se a pessoa voltar antes dos 25 s.
- **O toque decide sozinho o "não perturbe".** Ele pergunta o mesmo `aviso_da_chamada_agora` que o `chamada_recebida` da tela: o gerenciador continua dizendo só "toca" e "para", na ordem dele.
- **No silêncio com o só piscar,** a janela abre (sem o foco, como sempre) e pisca, sem o toque e sem o toast (como as mensagens no silêncio: sem toast). A janela é o único jeito de atender pelo desktop.
- **O mudo das mensagens não cala a chamada** (perder a chamada é pior).
- **A janela abre sem dona e fecha por `ui.free`.** Sem dona, ela não minimiza com a principal; o `close` pelo código traria a principal para a frente (IR-74). O "×" passa pelo `close` do Windows e só esconde (o `close_action` padrão).
- **A tela segue o estado do gerenciador** (a ponte da principal). As ordens `fechar` dos toasts e das janelas do gerenciador também chegam pela fila da tela, na ordem; as duas fecham do mesmo jeito.
- **A foto com a principal atrás é uma montagem no teste:** a foto do Aylis é só o conteúdo de um form, e a sombra é a que o Windows põe. Nada de desenho próprio na tela.

## Pendências / próximos passos
- **6.8:**
  - o *fallback* da mídia (vídeo+áudio → só áudio → só recepção) e o "Atender só assistindo" de verdade;
  - até a 6.4, o "Atender" entra sem som, e a chamada fica `Ativa` sem a janela da chamada (6.13). Ela acaba quando o outro lado sai (55/52) ou com o fim da sessão.
- **IR-74 e IR-75** no Aylis.
- **S64** no servidor.
- **Os 👤 ⚠️ do `TODO.md` (6.7 e 6.10):** avisar o responsável antes, porque tocam como chamada real.
- **Para quem junta as branches:**
  - o `PecasDaChamada` ganhou o `pessoa_longe` no fim, e o teste `com_o_nucleo` mudou;
  - o `conversa-chamada` passou a depender do `conversa-midia` e do `conversa-sessao` (o `Cargo.lock` mudou);
  - o app depende do `conversa-chamada`;
  - o `pt-BR.json` ganhou dez textos (o "Vídeo", o "Atender" e o "Recusar" podem chegar também por outro lote: juntar sem repetir);
  - o tema ganhou quatro estilos no fim;
  - o `.aylisproj` ganhou o `frmChamadaRecebida` no fim;
  - o `main.rs` liga o gerenciador depois dos toasts.

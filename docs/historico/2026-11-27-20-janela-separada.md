# 2026-11-27 · 20 · Etapa 9.6: a conversa em janela separada

- **Fluxo:** Extras e distribuição (etapa 9); toca também o fluxo "Aylis" (o pedido 17 em `docs/aylis/pedidos-ao-aylis.md`, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** TODO 9.6; FC-903; CON-10, DSK-16; doc 03 §7.5 e §7.11 (E4 para o WS 63); 2.12, 2.16, 3.10, 5.3
- **Branch:** `iron` (checkout principal, junto com outros agentes)
- **Commits:** nenhum: **sem build e sem commit**, por regra do responsável. A sessão principal compila, testa e faz o commit.

## Contexto
A 9.6 pede para abrir a conversa numa janela própria, como o `chat-popup.html` do web, mas no mesmo processo, com o mesmo socket e o mesmo banco. O web abre outra conexão: o som toca duas vezes, e os botões de ligar e o "Participantes e anexos" aparecem na janela separada sem ninguém para tratar (doc 03 §7.5). O trabalho começou numa worktree (`conversa-desktop-janela`, branch `lote/2026-11-27-janela-separada`, sem commit nenhum). A regra mudou para o checkout principal, e a worktree e a branch ficaram como estavam, sem uso.

## O que foi feito
- **A janela:** o form `frmJanelaConversa` (`app/forms/janela_conversa/janela_conversa.json`, no `.aylisproj` com `auto_create: false`). Ela é toda uma `FileDropZone` (`zonJanelaConversa`) com o `frmChat` dentro, e os handlers estão em `app/rust/src/forms/janela_conversa/janela_conversa.rs`: o foco, o minimizar e o voltar, o ×, a tecla fora do campo e os arquivos soltos.
- **A ligação** (`app/rust/src/telas/janela_conversa/{mod.rs,ligacao.rs}`):
  - o `abrir`: uma janela por conversa, e a que já está aberta vem para a frente. Ela abre com `create_form_instance` e `show_owned(None)`, sem dona: não fica presa por cima da principal nem minimiza junto. O título é o da conversa;
  - o `posicionar`: o lugar guardado da conversa, se ainda cai num monitor ligado; senão, 900×700 na escala do monitor da principal, no meio dela;
  - o `fechar`: guarda o lugar (`Nucleo::guardar_lugar_da_janela_de_conversa`), solta o chat e o form e refaz o foco. O `fechar_todas` roda no fim da sessão (`principal::ligacao::fechar_a_lista`);
  - o foco: `ativou`, `minimizou` e `principal_ativou`. A `conversa_da_presenca` é a da janela separada ativa; com a principal ativa, a do chat dela; sem nenhuma ativa, a da última usada, se estiver à mostra. Ela vai ao `definir_conversa_aberta`, que é o WS 63. A `conversa_separada_em_foco` vai aos avisos.
- **O chat** (`app/rust/src/telas/chat/ligacao.rs`):
  - o `abrir` foi dividido. O `montar(ui, núcleo, conversa, pai, na_principal)` monta o chat em qualquer pai; o `abrir` cuida só do que é da principal (a zona, o "Selecione uma conversa.", a linha marcada, as pastas);
  - o `aberto` continua sendo o chat da principal, e as janelas separadas ficam num registro: `ChatSeparado`, `separados`, `separado_da_conversa`, `separado_da_janela`, `separado`, `chat_de`, `chat_da_janela` e `todos`;
  - o `soltar_o_chat` é comum ao `fechar` da principal e ao da separada. O áudio da conversa só para se ela não continua aberta na outra janela;
  - o `Sumiu` da conversa fecha a janela separada dela;
  - na separada, o cabeçalho fica sem o "Participantes e anexos" e sem as "Pastas de mensagens", e o avatar do grupo não abre o painel;
  - o `levar_a_tecla_ao_campo` usa o chat da própria janela.
- **O que guarda um chat só no `Ui`** fica fora da separada, com o botão escondido, para ela não tomar o lugar do chat da principal:
  - a gravação de voz: `barra_de_gravacao::permitir` e `mostrar_o_botao`;
  - a pesquisa na conversa: o `btnPesquisar`;
  - o agendar: `agendadas::acertar_o_campo`, `permitir` e `mostrar_os_botoes`;
  - as marcas das pastas: o `marcas::acompanhar`, que não roda;
  - a seleção, que já exigia o chat da principal (`selecao::na_direta`).
- **Os handlers do chat que acertavam o chat errado:**
  - o "Resumir conversa" usa a conversa do próprio ViewModel (`forms/chat/chat.rs`);
  - a sugestão da IA usa o `chat_de` (`telas/chat/sugestao.rs`);
  - o clique na citação vai no chat do clique, pelo `salto::ir_para_a_mensagem_no_chat`;
  - a miniatura que chega refaz as linhas de todos os chats (`miniaturas.rs`);
  - o `audio::parar` atualiza os botões de todos os chats.
- **A lista** (`app/forms/conversas/conversas.json`, `app/rust/src/forms/conversas/conversas.rs` e `app/rust/src/telas/conversas/ligacao.rs`):
  - o item "Abrir em nova janela" (`mniNovaJanela`) no menu da conversa;
  - o botão do mesmo nome (`btnNovaJanela`, `material:open_in_new`) ao lado do "Mais opções", que aparece com o mouse sobre a linha (W `ChatSidebar.vue`).
- **A principal:**
  - o `avisar_o_foco_em` considera a janela separada focada;
  - o `form_activate` chama o `principal_ativou`;
  - minimizar e esconder na bandeja deixam o app à mostra para a presença quando há uma separada à mostra.
- **O lugar guardado:**
  - `conversa_modelo::janela_de_conversa`: o `LugarDaJanela`, o `centrada_sobre`, o `lugar_serve` e a `chave_da_conversa`, com testes;
  - o campo `janelas_de_conversa` no `Preferencias` (`crates/conversa-sessao/src/preferencias.rs`);
  - `Nucleo::lugar_da_janela_de_conversa` e `guardar_lugar_da_janela_de_conversa` (`crates/conversa-dados/src/nucleo.rs`).
- **Os textos:** o "Abrir em nova janela" em `app/locales/pt-BR.json`, igual ao do web.
- **O teste** `app/rust/tests/janela_separada.rs`:
  - a janela separada focada não avisa nem toca, a outra conversa avisa uma vez, e só abre um socket (`abertas() == 1` e `maximo_de_abertas() == 1`);
  - o registro não confunde os dois chats;
  - o cabeçalho da separada;
  - o centro sobre a principal, o lugar guardado no arquivo e reaplicado;
  - o fim da sessão fecha as separadas.
- **O gerador:** `aylis-tool generate app/Conversa.aylisproj` refez o `app/rust/generated/` e o `app/code-sync.json`.
- **A página dos recursos:** o CON-10 e o DSK-16 passaram a `t` no `docs/apresentacao/gerador/estado-desktop.json`, e o `node docs/apresentacao/gerador/gen.js` refez a página.

## Como foi verificado
- **Nada compilado nem rodado** (regra do responsável: sem build). Falta à sessão principal:
  - o `cargo fmt -p conversa`, porque o gerador e o código novo não passaram pelo `rustfmt`;
  - o `cargo clippy -p conversa --all-targets -- -D warnings`;
  - os testes `--test janela_separada`, `--test chat`, `--test lista_de_conversas`, `--test sons_e_foco`, `--test toasts`, `--test textos_e_cores` e os do `conversa-modelo`;
  - as provocações. Por exemplo: tirar o `or_else` do `avisar_o_foco_em` (a primeira asserção do teste deve falhar); fazer o `separado` devolver sempre `false` (o teste do cabeçalho deve falhar); guardar o lugar com o `y` trocado (o teste do lugar deve falhar). Depois, restaurar e atualizar a data do arquivo.

## Decisões
- **O `aberto` continua sendo o chat da principal.** As janelas separadas ficam num registro à parte. Os ~60 lugares que procuram "o chat aberto" são, quase todos, da principal (os painéis, os atalhos, os visualizadores). Os que são chamados pelos handlers do próprio chat passaram ao `chat_de` ou ao form do handler.
- **A janela separada é um chat enxuto.** A gravação, a pesquisa, o agendar e as marcas das pastas guardam no `Ui` o estado de um chat só (extensões únicas). Torná-los por chat é uma refatoração maior e fica para depois, como pendência. Os botões somem, em vez de agir no chat errado.
- **Sem dona** (`show_owned(None)`): com a principal como dona, a janela ficaria por cima dela e minimizaria junto. Por isso o centro é calculado pelo app: o `position: center` do Aylis só centra sobre a dona.
- **O lugar por conversa vai nas preferências do app:** o `remember_placement` do Aylis guarda um lugar só, pelo nome do form. Virou o pedido 17 ao Aylis.
- **A presença sem nenhuma janela ativa:** vale a conversa da última janela usada que está à mostra; senão, a do chat da principal (doc 03 §7.5, a "decisão" do tipo 63).

## Pendências / próximos passos
- Compilar, rodar os testes, fazer as provocações e o commit (sessão principal).
- O título da janela separada não acompanha o nome da conversa trocado depois de abrir.
- A camada "Solte para enviar o arquivo" não aparece na separada: os arquivos soltos entram na faixa, sem o aviso.
- O temporizador da virada do dia (`virada::janela_escondida`/`janela_voltou`) e o das votações (`enquete`, pelo `aberto`) só acompanham o chat da principal. As transcrições e as votações guardam o estado de um form de cada vez e o refazem quando o outro chat pede.
- A gravação, a pesquisa, o agendar e as pastas na janela separada exigem passar as extensões do `Ui` (`BarraDoChat`, `PesquisaDoChat`, `Agendamento`, `PastasDoChat`, `EnquetesDoChat`, `TranscricoesDoChat`) a um estado por chat.
- O teste com a janela de verdade (o lugar em dois monitores, o foco real do Windows) é manual.

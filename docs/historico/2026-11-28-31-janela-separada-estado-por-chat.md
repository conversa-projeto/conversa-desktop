# 2026-11-28 · 31 · A janela separada com a gravação, a pesquisa, o agendar e as marcas das pastas

- **Fluxo:** Extras e distribuição (etapa 9)
- **Tipo:** código
- **Itens:** TODO 9.6; FC-903; CON-10, DSK-16; 4.9 (ANX-11), 8.6 (PES-01), 7.24 (ENV-13, ENV-14), 3.22 (MSG-23), 4.14 (GER-04)
- **Branch:** `iron` (checkout principal, junto com outros agentes)
- **Commits:** (preencher)

## Contexto
O registro `2026-11-27-20` deixou a janela de conversa separada sem a gravação de voz, a pesquisa na conversa, o agendar e as marcas das pastas, porque cada um guardava no `Ui` o estado de um chat só (uma extensão única), e o da separada tomaria o lugar do da principal. O responsável decidiu resolver: passar cada um a um estado por chat, guardado pelo form do chat, e mostrá-los na separada. De quebra, o título da janela que não acompanhava a conversa renomeada e a camada "Solte para enviar o arquivo", que não aparecia nela.

## O que foi feito
- **O estado por chat**, cada um num `HashMap` pelo form do chat (o `ComponentId` do `frmChat`), no `Ui`. As funções sem o chat (as que os testes antigos usam: `barra`, `aberta`, `pesquisa`, `janela_de_agendar`…) continuam valendo para o chat da principal (o `ligacao::aberto`); as novas levam o chat (`barra_de`, `aberta_em`, `pesquisa_de`, `estado_da_gravacao_de`, `janela_de_agendar_de`, `janela_das_agendadas_de`, `agendadas_de`). O chat sem o estado (o embutido no painel da chamada e na janela do chat da ligação) fica sem o botão, como antes:
  - a gravação (`app/rust/src/telas/chat/barra_de_gravacao.rs`): o `BarrasDosChats`; os eventos do `btnGravar` levam o chat do handler (`forms/chat/chat.rs`); a barra acha o chat dela (`chat_da_barra`) para o campo, o erro na faixa e o foco de volta; o `chat_escondido`/`chat_voltou` pausam e retomam a de um chat (a principal escondida, pelo `janela_escondida`; a separada minimizada, pelo `janela_conversa::ligacao::minimizou`);
  - a pesquisa (`telas/chat/pesquisa.rs`): o `PesquisasDosChats`; o `alternar`, o `abrir` e o `fechar` levam o chat, o Esc e o × da barra vão pelo `fechar_a_barra` (`forms/chat/pesquisa_na_conversa.rs`); o botão marcado e o foco de volta são os do próprio chat; o resultado da mesma conversa vai à mensagem no próprio chat (`salto::ir_para_a_mensagem_no_chat`);
  - o agendar (`telas/chat/agendadas.rs`): o `AgendamentosDosChats`; o relógio com o número, o "Agendar mensagem" e as duas janelas modais são do chat que as abriu;
  - as marcas das pastas (`telas/chat/marcas.rs`): o `PastasDosChats`. Na separada, a bolinha mostra a cor e o nome, sem o clique (a pasta abre por cima do chat da principal, a `pasta_aberta`).
- **O fim do chat** (`telas/chat/ligacao.rs`, o `soltar_o_chat`): o `fechou` dos quatro tira o estado do chat que sai; o do agendar fecha antes as janelas modais dele.
- **O `montar`** (`telas/chat/ligacao.rs`): virou o `montar_em` com o `completo` (os quatro). O `montar` continua com a mesma assinatura (a principal, `completo` igual a `na_principal`; os embutidos, sem), e o `montar_separado` é o da janela separada (fora da camada da principal, com os quatro).
- **A camada "Solte para enviar o arquivo"** (`telas/chat/soltar.rs`): uma por zona (`CamadasDeSoltar`); a janela separada põe a dela na `zonJanelaConversa`, com o chat embaixo (`telas/janela_conversa/ligacao.rs`), e o `on_file_enter`/`on_file_leave` da zona (`app/forms/janela_conversa/janela_conversa.json` e os handlers em `forms/janela_conversa/janela_conversa.rs`) a mostram e escondem (`mostrar_a_camada_em`). A da principal segue pelo `mostrar_a_camada`.
- **O título da janela:** o cabeçalho do chat, ao mostrar o título (também o da conversa renomeada), chama o `janela_conversa::ligacao::titulo_mudou`, que acerta o da janela separada.
- **O gerador:** `aylis-tool generate app/Conversa.aylisproj` e `cargo fmt -p conversa` (os dois handlers novos no `app/rust/generated/mod.rs`).
- **O teste** (`app/rust/tests/janela_separada.rs`):
  - o do cabeçalho passou a conferir a pesquisa e a gravação na separada (as pastas e os participantes continuam fora), a barra da pesquisa de cada chat na janela dele e o título da janela igual ao do cabeçalho;
  - o novo `a_principal_e_a_separada_tem_cada_uma_a_sua_pesquisa_gravacao_agendar_e_camada`: o grupo na principal e a direta na separada, ao mesmo tempo. A agendada só da direta dá o relógio "1" só na separada; o "Agendar mensagem" da separada abre a janela dela, e a principal fica sem nenhuma; as duas pesquisas, cada uma com o seu termo e a sua conversa, e o × da separada fecha só a dela; o "Gravar áudio" da separada grava só nela (a da principal parada, com o campo à mostra), e minimizar a separada pausa a dela; a camada de soltar aparece na separada, não na principal; fechar a separada fecha o microfone e tira o estado dela, e a pesquisa da principal continua aberta.
- **A página dos recursos:** o CON-10 e o DSK-16 no `docs/apresentacao/gerador/estado-desktop.json`, e o `node docs/apresentacao/gerador/gen.js`.

## Como foi verificado
- `cargo build -p conversa` no target próprio (`target-janela`). No meio, o checkout não compilou duas vezes por trabalho em andamento de outro agente (a câmera em `telas/camera` e o `abrir_a_camera` do `telas/chat/ligacao.rs`). Esperei, e ele voltou a compilar sem eu mexer. O teste `codigo_no_chat` não compila (`i64` comparado com `usize` na linha 182, arquivo sem mudança desde o `e990687`); não é deste trabalho.
- `cargo test -p conversa`: `--test janela_separada` (5 de 5), `pesquisa_na_conversa`, `gravacao_no_chat`, `ocultar`, `atalhos`, `pastas_no_chat`, `arrastar_e_soltar`, `acoes_da_mensagem`, `reacoes_no_chat`, `chat` e `virada_do_dia` passam. Falham o `pasta_aberta` (`tirar_da_pasta_…`, linha 953: o clique sem o Ctrl limpa a seleção) e o `arrastar_para_a_pasta` (`as_selecionadas_e_a_barra_…`, linha 599), sempre. A seleção e o arraste não usam nenhum dos módulos mexidos aqui; a worktree do Aylis tem 10 arquivos mudados por outro agente (`aylis-core` `messages.rs` e outros). Fica para quem mexe lá conferir.
- `cargo clippy -p conversa --lib --test janela_separada`: nada nos arquivos deste trabalho. `cargo fmt -p conversa`.
- **Provocações** (cada uma desfeita, com a data do arquivo atualizada):
  - a pesquisa volta a ser de um chat só (o `preparar` limpa o registro antes de pôr a sua): o teste do cabeçalho e o novo falham ("a barra da pesquisa é a do chat da principal"; "a barra da principal");
  - o "Gravar áudio" escondido na separada de novo: os dois falham ("a gravação na separada"; "o campo da separada vazio");
  - o agendar de um chat só (o `acompanhar` limpa o registro): **o teste passava**, porque só olhava a separada. Ele passou a conferir também o "Agendar mensagem" da principal com a separada aberta e falhou ("o Agendar da principal"). Desfeita, ele passa.

## Decisões
- **O estado pelo form do chat, e as funções antigas para a principal.** As funções sem o chat são as que os testes de cada recurso já usam (`gravacao_no_chat`, `pesquisa_na_conversa`, `ocultar`, `atalhos`…); elas passam a ler o estado do chat da principal, e nenhum teste antigo muda.
- **O chat embutido continua sem os quatro** (o `montar` com `na_principal == false`): o painel da chamada e a janela do chat da ligação não pediram, e outro agente mexe neles agora.
- **A bolinha das pastas na separada não abre a pasta**: a `pasta_aberta` monta por cima do chat da principal da mesma conversa; abrir na separada exige a pasta aberta por chat (fica como pendência).
- **A camada de soltar por zona**, e não por chat: ela é da janela (a zona), e o chat vai para baixo dela.

## Pendências / próximos passos
- A pasta aberta (o clique na bolinha) e o painel "Pastas de mensagens" na janela separada.
- O temporizador da virada do dia e o das votações continuam acompanhando só o chat da principal (registro `2026-11-27-20`).
- Na bandeja, a principal escondida pausa a gravação só do chat dela; a da separada segue (a separada continua à mostra).
- O teste com a janela de verdade (arrastar um arquivo do Explorer para a separada, gravar com o microfone de verdade) é manual: 👤 abrir uma conversa em nova janela, arrastar um arquivo sobre ela (a camada aparece; solto, vai para a faixa), gravar um áudio nela com outra conversa aberta na principal e renomear o grupo pelo web (o título da janela muda).

# 2026-11-15 · 51 · Etapa 6.16: o histórico de chamadas

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** `TODO.md` 6.16; FC-715; CHA-22; S65 (nova)
- **Branch:** `lote/2026-11-15-r6-b` (da `iron`, `4995569`; rodada 6, lote B)
- **Commits:** `87c0ab2` (o código entrou antes, no `f872b3b`, o wip da pausa)

## Contexto
No web, a seção Chamadas da barra mostra o `ChamadaHistorico.vue`:
- **o topo:** "Todas" e "Perdidas", o "Buscar contato" e o período ("De" e "Até", o `DateInput`);
- **a lista:** em grupos "Hoje", "Ontem" e a data (`dd/mm/aaaa`), na ordem em que o servidor manda;
- **cada linha:** o avatar da outra pessoa, a seta (efetuada ou recebida, na cor da situação), o nome ("Grupo (N)" com mais de duas pessoas, "Desconhecido" sem ninguém), a hora e, embaixo, o tipo com a duração ou a situação ("Recusada", "Perdida", "Cancelada");
- **o clique:** abre a conversa de origem;
- **o "Ligar novamente":** aparece para quem pode ligar daquele tipo (o `auth.pode`);
- **o "Ver chat da chamada":** é da 6.29.

A lista vem do `GET /chamadas` (doc 01 §9), pedida de novo a cada troca do período; "Perdidas" e a busca filtram na tela.

O Kotlin tem o mesmo no `feature/chamada` `HistoricoChamadas.kt`, com as regras no `core/model` `HistoricoChamadas.kt` (e o `HistoricoChamadasTest.kt`). Ele corrige o "Perdidas" do web: o web filtra pelo status 5 da chamada, que o servidor nunca grava, e a aba fica sempre vazia. No Kotlin, perdida é a recebida em que eu não entrei (fiquei tocando ou fui recusado sozinho).

O desktop tinha a seção Chamadas só com o estado vazio ("Em desenvolvimento", o `estChamadas` do `principal.json`).

## O que foi feito
O código deste bloco entrou no `f872b3b`, o *wip* da pausa da rodada 6 (o disco encheu durante a verificação, e o responsável pediu que tudo fosse salvo como estava). O commit do bloco, depois dele, fecha a verificação e este registro.

- **`crates/conversa-modelo/src/historico_chamadas.rs` (novo):** o porte do `HistoricoChamadas.kt`:
  - `filtrar_historico`: "Perdidas" pelo `perdida(eu)` (o do Kotlin) e a busca pelo nome de qualquer outro participante, sem maiúsculas nem acentos (o `normalizar_busca` das conversas);
  - `agrupar_historico`: "Hoje", "Ontem" e a data, pelo dia local de cada chamada (o `RotuloDia` do chat), na ordem que veio;
  - `PeriodoDoHistorico`: o `de` e o `ate` do pedido e o corte na tela (S65, abaixo);
  - `linha_do_historico`: o nome, a seta, a cor da seta e o detalhe de cada linha, com as regras do Kotlin (a recusada e a perdida em vermelho; a cancelada em cinza; a efetuada e a recebida nas cores delas).
- **`crates/conversa-rede/src/api.rs`:** a rota `historico_chamadas(de, ate)`, no fim da seção das chamadas: `GET /chamadas?participante=0&de=&ate=` (o `participante=0` é o "todas as minhas"), com o `ChamadaHistoricoDto` da 1.10.
- **`crates/conversa-dados/src/historico_chamadas.rs` (novo):** o `HistoricoChamadasRepositorio::ler(periodo, fuso)`: pede pelo período, converte para o modelo e tira o que passa do fim do período local.
- **A tela** (`app/forms/chamadas/chamadas.json`, `frmChamadas`, novo; `app/rust/src/forms/chamadas/chamadas.rs`; `app/rust/src/telas/chamadas/`):
  - **onde:** o form entra na página da seção Chamadas (`tabChamadas`) na primeira vez que ela aparece (`create_in`) e lê de novo a cada volta, como o web, que monta o histórico a cada abertura. O fim da sessão tira o form, e a próxima conta abre o dela;
  - **o topo:** o título "Chamadas", o "Todas" e o "Perdidas" (botões marcáveis, com os estilos novos `Button.filtro_historico` e `Button.filtro_perdidas`), o "Buscar contato" e os dois `DateEdit` ("De" e "Até");
  - **a lista:** uma `VirtualList` com a linha do dia (28 px) e a da chamada (64 px), pelo `sizes`. A linha da chamada tem o avatar do app (o `AvatarConversa`, posto no modelo antes das cópias, como na lista das conversas), a seta (`call_made`, `call_received`, `call_missed`, nas cores da paleta), o nome (em vermelho na perdida), a hora e o detalhe ("Vídeo · 02:05", "Áudio · Perdida");
  - **o clique e o Enter na linha:** abrem a conversa de origem na seção Chat (o `abrir_a_conversa_da_conta` da 5.8). A chamada sem conversa, ou de uma que saiu da lista da conta, não abre nada;
  - **o "Ligar novamente":** à mostra para quem pode ligar daquele tipo (o `chamada_audio` ou o `chamada_video`), e **desligado** até a 6.6, que faz a chamada. A troca das permissões refaz a lista;
  - **os estados:** "Carregando" e o erro com o "Tentar de novo" pelo `PainelDeEstado`; a lista vazia com o texto do web ("Nenhuma chamada", ou "Nenhuma chamada perdida" no "Perdidas");
  - **a ordem das respostas:** uma geração descarta a resposta de um período que já mudou.
- **`app/forms/principal.json`:** a `tabChamadas` sem o `estChamadas` (o form entra no lugar dele).
- **`app/themes/conversa-claro.json`:** os estilos `Button.filtro_historico` e `Button.filtro_perdidas`.
- **`app/locales/pt-BR.json`:** os 11 textos novos.
- **`docs/auditoria-2026-11/08-pendencias-servidor.md`:** a S65.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (com a classe `DateEdit`), e o `app/assets/icons/material.txt` ganhou as três setas.

## Como foi verificado
- **`crates/conversa-modelo` (6 novos):** os quatro do `HistoricoChamadasTest.kt` (efetuada, outro participante e grupo; a perdida; o filtro e a busca; os grupos por dia local), mais o período e a linha.
- **`crates/conversa-dados/tests/historico_chamadas.rs` (novo, 3):** com o servidor falso e a resposta real do servidor de desenvolvimento (`testes/fixtures/chamadas-historico.json`, as 25 chamadas, higienizada):
  - sem período, o pedido vai com o `participante=0` e o token, e as 25 voltam na ordem do servidor, com a primeira conferida campo a campo;
  - com o período, o `de` e o `ate` vão pelos dias locais, e o que passa do fim local sai;
  - a recusa do servidor volta como erro, com o texto dele.
- **`app/rust/src/telas/chamadas/mod.rs` (3):** as linhas com o dia antes de cada grupo e o filtro; os textos da linha; o dia do `DateEdit` e quem pode ligar.
- **`app/rust/tests/historico_de_chamadas.rs` (novo, 5 sem janela e as fotos):** com o servidor falso (as datas relativas a hoje, no fuso da máquina) e o socket falso:
  - `a_secao_chamadas_mostra_o_historico_em_grupos_por_dia_e_le_de_novo_a_cada_volta`: os grupos, as linhas, as cores e os ícones das setas, o "Ligar novamente" desligado, e um pedido a cada volta à seção;
  - `perdidas_e_a_busca_filtram_e_o_vazio_tem_o_texto_do_web`: o "Perdidas", a busca sem acento e os dois textos da lista vazia, sem pedido novo;
  - `o_periodo_pede_de_novo_pelos_dias_locais_e_a_tela_corta_o_que_passa`: o "De" e o "Até" pedem de novo, e a tela fica só com o dia escolhido; apagar o período volta às últimas;
  - `o_clique_abre_a_conversa_e_sem_a_permissao_do_video_o_ligar_some`: o clique no grupo abre a conversa dele; sem a `chamada_video`, o "Ligar novamente" some só na de vídeo;
  - `a_falha_mostra_o_tentar_de_novo_e_o_fim_da_sessao_tira_o_historico`: o erro do servidor, o "Tentar de novo" e o "Sair da conta";
  - `fotos_do_historico` (ignorado; roda com `--ignored`): `target/fotos/historico.png`, `historico-perdidas.png`, `historico-busca.png` e `historico-vazio.png`.
- **A primeira rodada das provocações achou um teste instável:** o do período contava os pedidos logo que a tela mudava. O "De" e o "Até" vão juntos, e a resposta do último pode chegar à tela antes de o outro pedido chegar ao servidor. O teste agora espera os pedidos chegarem.
- **Provocações: 16, e 16 pegas** (cada arquivo restaurado e o hash conferido):
  - no modelo: o "Perdidas" sem filtro; o meu nome contando na busca; o dia em UTC; o `ate` pelo dia local; o corte sem o fim; a recusada sem a cor;
  - nos dados: o repositório sem o corte; o `participante=1`;
  - na tela: a seção sem o histórico; o fim da sessão sem tirá-lo; as cores do nome trocadas; o "Ligar novamente" sem a permissão; o período que não pede de novo; sem a geração; o clique que não abre; o "Perdidas" que vira "Todas".
- **As fotos:** a primeira mostrou o círculo do avatar invisível (o `avatar_fundo` é a mesma cor do `fundo`). O form passou para a `superficie`, a cor das outras listas.
- **A linha "Teste:"** é a dos testes portados e sem janela: feita.
- **A bateria do bloco, depois da pausa** (o `target\debug` foi refeito do zero): `cargo fmt --check` nos quatro pacotes; o *clippy* com `-D warnings` (todos os alvos) e o de produção (sem `unwrap`/`expect`/`panic`) no `conversa`, no `conversa-modelo`, no `conversa-rede` e no `conversa-dados`, sem aviso; os testes do `conversa-modelo` (6), do `conversa-dados` (3), do `conversa-rede` (69) e o `cargo test -p conversa` inteiro.
  - o `cargo test -p conversa --no-fail-fast`: 450 passaram, 38 ignorados (as fotos) e 1 falhou, o `textos_e_cores::todo_texto_da_interface_esta_no_catalogo`, pelos textos das Configurações (8.2), que já estavam no *wip* sem o catálogo: o bloco seguinte (8.2) os põe no `locales`. Nenhum teste do histórico falhou;
  - os *doctests* do app não rodaram: o `target` comum, com os três lotes compilando ao mesmo tempo, apagava o `.rlib` do `conversa-modelo` no meio ("extern location … does not exist"), duas vezes;
  - numa volta anterior, o `servidor_lento` falhou uma vez com a máquina cheia (três lotes compilando juntos) e passou sozinho logo depois; um `.pdb` corrompido (LNK1285, o do `ocultar`) foi apagado, como manda a regra.

## Decisões
- **"Perdidas" como o Kotlin, e não como o web:** o status 5 do web nunca vem do servidor. Perdida é a recebida em que eu fiquei tocando ou fui recusado sozinho (o `ChamadaHistorico::perdida` que a 1.10 já trouxe do Kotlin; o status 5, se um dia vier, também conta).
- **S65 (contorno):** o servidor compara o `de` e o `ate` com o dia em UTC (`src/chamadas.ts`). O app manda o `de` como a meia-noite local em UTC e o `ate` como o dia UTC em que o dia local acaba, e corta na tela o que passa do fim local.
- **O "Ligar novamente" desligado, e não escondido:** a 6.6 faz a chamada. Até lá, o botão mostra onde ela vai ficar, e quem não pode ligar daquele tipo já não o vê.
- **Ler de novo a cada volta à seção:** como o web. A releitura 1,5 s depois do fim de uma chamada, do Kotlin, espera o gerenciador no app (6.7).
- **O form em `superficie`:** o `avatar_fundo` é igual ao `fundo`; as listas do app ficam na `superficie`.

## Pendências / próximos passos
- **S65:** quando o servidor aceitar o fuso, mandar o dia local e tirar o corte da tela.
- **6.6:** ligar o "Ligar novamente". **6.29:** o "Ver chat da chamada". **6.7:** ler de novo quando uma chamada acaba.

## App legado (remendos opcionais)
_(nada)_

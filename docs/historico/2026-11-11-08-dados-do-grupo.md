# 2026-11-11 · 08 · Etapa 2.14: dados do grupo

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-212; TODO 2.14; CON-08; S15
- **Branch:** `iron`
- **Commits:** `ef4577b`; as marcas do TODO no commit seguinte

## Contexto
É o 14º item da Etapa 2: o painel "Dados do grupo", com o nome, os participantes, o "Adicionar pessoas" e o "Sair do grupo". A presença dos participantes é da 2.15 (FC-213), o "nesta conversa" da 2.21 (FC-216), a imagem e o emoji da 2.23 (FC-217) e os anexos do grupo do FC-809 (Etapa 8).

**O commit é de uma pausa pedida pelo responsável:** o código e os testes estão prontos e passam, mas as provocações e o `ferramentas\verificar.ps1` ainda não rodaram (ver "Pendências").

Referências:
- **Web**, a primeira (`components/PainelGrupo.vue` e `stores/chat.ts`):
  - **os textos:** "Dados do grupo", "Nome do grupo", "Renomear", "Salvando...", "Grupo renomeado com sucesso.", "Adicionar pessoas", "Buscar contato...", "Nenhum contato encontrado", "Todos os contatos já estão no grupo", "Participante adicionado com sucesso." e "Nenhum membro";
  - **o "Renomear"** só vale com o nome mudado e não vazio, e manda o nome sem os espaços;
  - **o "Adicionar pessoas"** abre a lista dos contatos de fora, com a busca; a busca fica vazia depois de pôr alguém, e a lista continua aberta;
  - **as mensagens** ficam no painel até a próxima ação;
  - o web mostra o "Remover" ao lado dos outros, que sempre volta 403 (S15).
- **Kotlin (`reescrita`)** (`feature/conversas`, `membros/Membros.kt`):
  - os participantes pelo nome (o servidor manda sem ordem);
  - o "Sair do grupo", com a confirmação ("Você deixa de receber as mensagens deste grupo e só volta se alguém adicionar você de novo.") e o botão vermelho, tira o meu vínculo, e a conversa some da lista;
  - sem o "Remover" dos outros;
  - a primeira carga que falha mostra o erro com o "Tentar de novo";
  - o nome com até 100 letras.
- **O servidor:**
  - `GET /conversa/usuarios?conversa=` traz `[{id, usuario_id, nome, avatar_url}]`, sem ordem, e o `id` é o do **vínculo**;
  - `PATCH /conversa {id, descricao}` manda o WS 40 aos outros (e não recusa o nome vazio);
  - `PUT /conversa/usuario`: qualquer membro põe alguém, e os outros recebem o WS 40;
  - `DELETE /conversa/usuario?id=<vínculo>` só aceita o próprio vínculo (S15); o dos outros volta 403 "Acesso negado!". Não manda evento.
  - As linhas do doc 01 para essas rotas estão velhas: hoje são `rotas.ts:106/109/111`.

## O que foi feito
- **A rede** (`crates/conversa-rede/src/api.rs`): `membros(conversa_id)` (`GET conversa/usuarios`), `alterar_conversa` (`PATCH conversa`) e `remover_vinculo(vinculo_id)` (`DELETE conversa/usuario?id=`).
- **O modelo** (`crates/conversa-modelo/src/conversa.rs`): o `ordenar_membros` (pelo nome sem acento nem maiúscula, e o id no empate) e o `meu_vinculo(membros, eu)`, que devolve o id da linha, e não o do usuário.
- **O núcleo** (`crates/conversa-dados/src/conversas.rs`):
  - `membros`, já na ordem;
  - `renomear_grupo`: o nome sem os espaços, e a lista de novo;
  - `adicionar_membro`;
  - `sair_do_grupo(conversa_id, meu_vinculo)`: tira o vínculo, apaga a conversa do banco na hora (ou da lista, sem banco), e a lista vem de novo;
  - no registro, só os ids e o erro (`para_registro`).
- **A tela** (`app/rust/src/telas/dados_do_grupo/`):
  - **o ViewModel** (`mod.rs`, `DadosDoGrupoViewModel`): o `Formulario` (nome, original, carga dos participantes, busca, quem está entrando, mensagem e andamento) junto com a lista das conversas, os contatos e quem sou eu. Ele monta o `EstadoDoPainel` e manda os eventos `Renomeado`, `BuscaLimpa`, `Saiu` e `Sumiu`. As funções puras são o `pode_renomear`, o `candidatos` e o `montar_estado`;
  - **os participantes** vêm do servidor ao abrir, depois de pôr alguém e a cada WS 40 do grupo (ou eventos perdidos). A recarga que falha deixa a lista de antes; só a primeira falha aparece;
  - **um por vez** no "Adicionar pessoas";
  - **o grupo que sai da lista** (a saída daqui, ou pelo celular, que chega pelo WS 40) fecha o painel;
  - **a ligação** (`ligacao.rs`): o `abrir` embute o `frmDadosDoGrupo` à direita do `lytConversa`, um de cada vez. O do mesmo grupo só recebe o foco; o de outro grupo dá lugar ao novo. Ela põe o avatar do app nos três lugares, o `PainelDeEstado` nos participantes e a ponte. O `fechar` é chamado pelo X (pelo `Poster`, depois do clique), pela saída, pelo grupo que sumiu e pelo fim da sessão (`telas/principal/ligacao.rs`, `fechar_a_lista`). O painel aberto fica numa extensão do `Ui`;
  - **as linhas:** "(você)" no meu; a linha do contato entra no Tab, e o clique, o Enter e o Espaço nela põem a pessoa.
- **O form** (`app/forms/dados_do_grupo/dados_do_grupo.json`, novo, e a entrada no `Conversa.ironproj`):
  - 320 de largura, com o divisor à esquerda, o título e o X, o avatar do grupo, o nome (`max_length` 100) com o "Renomear" (`accent`), o "Adicionar pessoas" (`flat`) com a quantidade;
  - a lista do "Adicionar pessoas" com a busca, com borda e escondida;
  - os participantes no meio, com o painel de estado;
  - as mensagens (`success_soft` e `danger_soft`) e o "Sair do grupo" (`perigo`) no rodapé.
  - Os handlers ficam no `app/rust/src/forms/dados_do_grupo.rs`: o X, o nome (com o Enter, que renomeia), o "Renomear", o "Adicionar pessoas", a busca, o "Sair do grupo" e o `on_bind` das duas listas.
- **O menu da linha** (`app/forms/conversas/conversas.json` e `forms/conversas.rs`): o "Dados do grupo", o último item, só no grupo. É por ele que o painel abre até o cabeçalho do chat (Etapa 3).
- **Os textos** no `locales/pt-BR.json`: os do web e do Kotlin, mais "1 participante", "{0} participantes", "{0} (você)", "Saindo...", "Adicionando..." e "O painel do grupo não abriu.".
- **O código gerado** pela IDE (pelo MCP): `generated/` (com o `forms/dados_do_grupo.rs`) e o `code-sync.json`. A junção `app/.iron/sdk`, que a IDE trocou de novo, foi refeita para a `iron-conversa`.

## Como foi verificado
- 2 testes do modelo: a ordem pelo nome sem acento nem maiúscula, e o vínculo que é o id da linha.
- `crates/conversa-dados/tests/dados_do_grupo.rs` (novo), 5 testes com o servidor falso:
  - os membros pelo nome, com o id do vínculo;
  - renomear manda o nome sem os espaços e traz a lista de novo;
  - adicionar põe a pessoa sem pedir a lista;
  - sair tira o meu vínculo (`?id=302`, e não o 7), e a conversa some mesmo com a recarga em 500;
  - o 403 volta com a mensagem, e nada muda.
- 3 testes do ViewModel (`telas::dados_do_grupo::testes`): o "Renomear" só com o nome mudado e não vazio, os candidatos (os de fora, com a busca sem acento) e o estado com o "(você)", o vínculo e o porquê da lista vazia.
- `app/rust/tests/dados_do_grupo.rs` (novo), 5 testes sem janela:
  - **abrir, renomear e fechar:** o menu da direta não tem o "Dados do grupo"; o do grupo abre o painel, com os textos, o nome no campo e o foco nele. Os participantes vêm pelo nome, com "(você)", e "2 participantes" (o singular, "1 participante"). Só os espaços mudados não renomeiam; o Enter renomeia, com `{"id":44,"descricao":"Time"}`, e a lista mostra o nome novo. O 403 mostra "Acesso negado!". O menu do mesmo grupo de novo deixa o mesmo painel, e o X fecha;
  - **o "Adicionar pessoas":** os contatos de fora, com o foco na busca, a busca "CONCEICAO" e o "Nenhum contato encontrado". O clique põe a Carla (o segundo clique não manda outro pedido), e a busca fica vazia. O Espaço põe a Conceição, e vem "Todos os contatos já estão no grupo". Os `PUT` vão na ordem (10, depois 9). O WS 40 de outra conversa não pede os participantes, e o do grupo traz o Davi ("5 participantes"). A recarga que falha deixa a lista;
  - **o "Sair do grupo":** a confirmação com o texto do Kotlin e o botão vermelho; o "Cancelar" não manda nada. O "Sair do grupo" manda `DELETE /api/conversa/usuario?id=307`, o painel fecha, e o grupo sai da lista;
  - **o grupo que sai da lista por outro caminho** (pelo celular: o servidor já não o tem, e chega o WS 40) fecha o painel, sem pedido daqui;
  - **a primeira carga que falha:** o erro "O servidor encontrou um erro. Tente de novo." com o "Tentar de novo"; o "Sair do grupo" travado; o "Tentar de novo" traz os participantes. O fim da sessão ("Sair da conta") fecha o painel.
- Passaram também os testes do menu da conversa, do arquivar e do fim da sessão.
- `cargo fmt --check` e `cargo clippy -D warnings` nos quatro crates mexidos: sem nada.
- **Não rodaram ainda:** as provocações (`provocar214.js` no rascunho da sessão, 29 delas, já escritas) e o `ferramentas\verificar.ps1`. **Rodaram em 2026-11-13** (registro `2026-11-13-02`): o `verificar.ps1` depois da migração para o Aylis, e 29 das 30 provocações pegas, com um caso a mais no teste do "Adicionar pessoas".

## Decisões
- **Por onde abre:** pelo "Dados do grupo" do menu da linha (só no grupo, o último item), até o cabeçalho do chat (Etapa 3). O painel fica à direita da conversa, com 320 de largura, um de cada vez: o do mesmo grupo continua, o de outro grupo dá lugar ao novo.
- **Renomear:** as regras do web, mais o Enter no campo (no desktop, o Enter confirma o campo).
- **Os participantes:** pelo nome (como o Kotlin; o servidor manda sem ordem), com "(você)" no meu e "1 participante" no singular (o web põe sempre o plural). Vêm de novo a cada WS 40 do grupo: o web e o Kotlin só pedem ao abrir, mas o desktop fica aberto, e quem entrou pelo outro lado aparece.
- **Adicionar pessoas:** no próprio painel, com a busca sem acento (o web usa o `includes`), um por vez, e a lista continua aberta.
- **Sem o "Remover" dos outros:** o servidor só aceita o próprio vínculo (S15, doc 08). É como no Kotlin; o web mostra o botão, que sempre volta 403.
- **Sair do grupo:** como no Kotlin, com a confirmação e o botão vermelho. A conversa sai da lista na hora, a lista vem de novo, e o painel fecha. O `Saiu` fecha o painel mesmo se o banco falhar; no caminho normal, o `Sumiu` (a lista sem o grupo) chega antes, e por isso um não aparece sem o outro nos testes.
- **As mensagens** ficam no painel até a próxima ação (web).
- **A primeira carga que falha:** o erro com o "Tentar de novo" (Kotlin); a lista vazia diz "Nenhum membro" (web).
- **O título** é "Dados do grupo" (web; o Kotlin diz "Membros do grupo"), e o nome vai até 100 letras (Kotlin).

## Pendências
- ~~**Ao retomar:** rodar as provocações (`provocar214.js conferir`, depois `rodar`), conferir que todas foram pegas e anotar aqui; rodar o `ferramentas\verificar.ps1`; marcar a linha **Teste:** do TODO.~~ Feito em 2026-11-13 (registro `2026-11-13-02`).
- A abertura pelo cabeçalho do chat (Etapa 3).
- A bolinha da presença nos participantes (2.15).
- 👤 Os testes à mão com o web: o nome novo e quem entrou aparecem lá, e a saída daqui tira o grupo da lista do web.

# 2026-11-27 · 80 · Confirmação de leitura no envio e o "Quem precisa confirmar"

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** TODO 7.19 e 7.26; FC-521, FC-525; ENV-24, ENV-27 (e MSG-21, que já estava); S27 (bot fora da lista)
- **Branch:** `iron`
- **Commits:** (sem build) — escrito sem compilar, sem testar e sem commit; a sessão principal compila, testa e commita

## Contexto
O "+" › "Confirmar leitura" do web (ENV-24) não existia no desktop, e o "Pedir confirmação de leitura" depois do envio (ENV-27) pedia, no grupo, a todos os outros sem os bots, sem a janela "Quem precisa confirmar" (W `ConfirmacaoLeituraModal.vue`). O responsável pediu os dois sem build, com a mesma janela (registro `2026-11-24-73` deixou as linhas no `TODO.md`).

Referências: W `components/ConfirmacaoLeituraModal.vue`, `stores/chat.ts` (`pedirConfirmacao`, `confirmacaoUsuarios`, `confirmacaoNova`, `pedirConfirmacaoDepois`), `MessageInput.vue` (o `data-confirmacao-pendente`), `AnexoPopup.vue` (o item "Confirmar leitura" com a permissão `confirmacao`), `MessageList.vue` (`pedirConfirmacaoDe`); doc 01, `PUT /mensagem` (`pede_confirmacao`, `confirmacao_usuarios`, §10.14) e `POST /mensagem/pedir-confirmacao` (`usuarios`).

## O que foi feito
- **Modelo** (`crates/conversa-modelo/src/confirmacao.rs`): o `PedidoDeConfirmacao` (a lista que vai ao servidor, `None` = todos), o `membros_para_confirmar` (sem mim e sem os bots, pelo nome) e a `QuemPrecisaConfirmar` (a escolha da janela: todos marcados sem escolha anterior, a anterior só com quem ainda é membro, o filtro sem acento que esconde sem desmarcar, o "Todos" que marca ou desmarca todos, o confirmar só com alguém marcado, e a escolha de todos volta `None`, como o web), com 4 testes novos.
- **Fila de envio** (`crates/conversa-dados/src/envio.rs`): o `EnvioMensagens::com_confirmacao(pedido)` devolve uma cópia do envio (a mesma fila e a mesma tarefa) cujas mensagens levam `pede_confirmacao: true` e, com a lista, o `confirmacao_usuarios`; a otimista já tem a confirmação sem ninguém (o chip "Aguardando confirmação"; com a lista, o total dela). Vale para o texto, os anexos, a legenda, a postagem, a resposta, a agendada, a resposta no privado e a figurinha; o encaminhamento não leva. O envio do núcleo fica sem.
- **ViewModel do chat** (`app/rust/src/telas/chat/mod.rs` e `confirmacao.rs`): o `Controle.confirmando` (o grupo e a escolha), a faixa no `EstadoDoChat.confirmando` (`FaixaDaConfirmacao`); `pedir_confirmacao_na_proxima`, `nao_pedir_confirmacao`, `confirmacao_pendente`, `membros_para_confirmar`. A próxima mensagem que sai do chat (o `mandar` do texto e da agendada, as capturas da gravação e da câmera, a figurinha) tira o pedido e o converte na lista do servidor na hora do envio (`pedido_ao_servidor`: na direta, sem lista; no grupo, a escolha sem os bots, ou, com "todos" e bot no grupo, os outros sem o bot, pelo `lista_de_confirmacao` de antes). A fila do chat (`por_na_fila`) usa o `com_confirmacao` em cada mensagem. O `pedir_confirmacao` do menu virou o `pedir_confirmacao_de(id, escolha)`.
- **O "+" e a faixa** (`app/forms/chat/chat.json`, `app/rust/src/forms/chat/chat.rs`, `telas/chat/ligacao.rs`): o item `mniConfirmarLeitura` ("Confirmar leitura", `material:check_circle`) no `pmnMais`, com a permissão `confirmacao` e fora da direta com bot (o mesmo do item do menu, 7.26); o "+" aparece também só com ela. A faixa `pnlConfirmando` acima do campo, depois da da postagem: a barra e o ícone da primária, "A mensagem vai pedir confirmação de leitura" (no grupo, "de todos", "de 1 pessoa", "de N pessoas"), o "Escolher" (só no grupo, reabre a janela com a escolha de agora) e o × "Não pedir confirmação" (desfaz e devolve o foco ao campo). Na direta, o item abre a faixa na hora; no grupo, a janela antes, e o "Pronto" abre a faixa.
- **A janela "Quem precisa confirmar"** (form novo `app/forms/chat/quem_precisa_confirmar.json`, `frmQuemPrecisaConfirmar` no `.aylisproj`; handlers em `app/rust/src/forms/chat/quem_precisa_confirmar.rs`; regras em `app/rust/src/telas/chat/quem_precisa_confirmar.rs`): o título, o "Filtrar por nome", o "Todos (N)" com a caixa, a lista virtual com a caixa, a inicial e o nome, "Carregando participantes" sem membros, "Ninguém com “…”" sem resultado, e o botão "Pronto" (no campo) ou "Pedir confirmação" (depois do envio), desabilitado sem ninguém marcado, e o "Cancelar". O ×, o "Cancelar" e o Esc fecham sem escolher; o fechar do chat (`ligacao::fechar`) também a fecha.
- **ENV-27** (`telas/chat/acoes.rs`, `confirmacao::pedir_depois_do_envio`): no grupo, o "Pedir confirmação de leitura" do menu abre a janela, com todos marcados, e o `POST /mensagem/pedir-confirmacao` leva os escolhidos (`usuarios` sem os bots; com todos e sem bot, sem a lista). Na direta, como antes.
- **Textos** (`app/locales/pt-BR.json`): os do web ("Quem precisa confirmar", "Filtrar por nome", "Filtrar participantes por nome", "Todos ({0})", "Carregando participantes", "Ninguém com “{0}”", "Pedir confirmação", "Pronto", "Escolher", "Não pedir confirmação" e as quatro da faixa) e dois do desktop ("Escolher quem precisa confirmar", a dica do botão; o erro da janela que não abriu).
- `aylis-tool generate app/Conversa.aylisproj` rodado (o `generated/` e o `code-sync.json`); sem `cargo fmt`.

## Como foi verificado
**Nada compilado nem rodado** (pedido do responsável). Os testes escritos:
- `crates/conversa-modelo/src/confirmacao.rs`: `quem_precisa_confirmar_fica_sem_mim_e_sem_os_bots_pelo_nome`, `a_janela_comeca_com_todos_e_todos_marcados_volta_sem_lista`, `a_escolha_anterior_volta_marcada_so_com_quem_ainda_e_membro`, `o_filtro_da_janela_esconde_sem_desmarcar`;
- `app/rust/src/telas/chat/quem_precisa_confirmar.rs`: `a_inicial_e_a_primeira_letra_maiuscula`;
- `crates/conversa-dados/tests/confirmacao_no_envio.rs` (servidor falso): o pedido de todos sem lista e a otimista "Aguardando"; a lista no `confirmacao_usuarios` do texto, da postagem, da agendada e da figurinha; o envio do núcleo e a cópia sem pedido sem os campos;
- `app/rust/tests/confirmacao_no_envio.rs` (sem janela, servidor falso, com um bot entre os membros do grupo): a direta (a faixa, o corpo com `pede_confirmacao` sem lista, a seguinte comum, o ×); o grupo (a janela sem mim e sem o bot, "Todos (2)", o filtro com "Ninguém com “zé”", desmarcar dá "de 1 pessoa" e `confirmacao_usuarios: [8]`, todos dá `[8, 9]` sem o bot); o "Cancelar" sem faixa, o "Pronto" desabilitado sem ninguém, o "Escolher" com a escolha de agora, o Esc; o pedido depois do envio pela janela, com o corpo `{"mensagem_id": 102, "usuarios": [8]}`.

**Provocações a fazer** (cada uma deve derrubar algum teste):
1. no `confirmacao_do_envio`, devolver `(None, …)`: caem os dois testes de dados com pedido e os de tela;
2. não passar o `confirmacao_usuarios` (`None` fixo): cai a lista do teste de dados e os do grupo;
3. tirar o `.filter(|m| … !bots.contains(…))` do `membros_para_confirmar`: caem o teste do modelo e o "Todos (2)" da tela;
4. no `QuemPrecisaConfirmar::escolha`, devolver sempre `Some(marcados)`: cai o teste do modelo e o `[8, 9]` vira a lista sem o "todos" (o teste da tela com todos continua certo só pela regra dos bots: conferir que o do modelo cai);
5. começar a janela sem ninguém marcado (`None => Vec::new()`): caem "todos marcados" do modelo e da tela;
6. não tirar o `confirmando` no `mandar`: a faixa não sai, e a segunda mensagem da direta vai com o pedido;
7. no `pedir_depois_do_envio`, chamar sempre o `pedir_confirmacao(id)`: cai o teste do pedido depois do envio (sem janela, sai o `POST` sem a escolha);
8. tirar o `com_a_confirmacao` do `abrir_o_mais`: o item não aparece (cai o `confirmar_leitura_pelo_mais`);
9. no `btnConfirmarEscolha_click`, não marcar `confirmada`: a janela fecha sem a faixa;
10. no `filtrar`, desmarcar os escondidos: cai o `o_filtro_da_janela_esconde_sem_desmarcar`.

Também: as fotos da faixa e da janela (não escritas; ver pendências) e o teste com o web do outro lado (TODO 7.19 **Teste:**).

## Decisões
- O pedido vai como uma **cópia do `EnvioMensagens`** (`com_confirmacao`), e não como mais um parâmetro em cada método público da fila: os dez caminhos de envio não mudam de assinatura, e a mesma fila e a mesma tarefa continuam sendo usadas.
- A escolha da janela guarda `None` para "todos" (como o web); a lista dos outros sem o bot é calculada **na hora do envio**, com os membros e os bots de então (CON-16, S27).
- A janela mostra os membros que o chat já tem (os do cabeçalho); não espera nem relê o `GET /conversa/usuarios`. Sem eles, "Carregando participantes" e o botão desabilitado.
- O bot não aparece na janela (o web mostra todos os membros; o desktop tira os bots, como a regra S27 do `lista_de_confirmacao`, pedido do responsável).
- A linha da janela tem a inicial num círculo, sem a foto (o web mostra o `avatar_url`): as fotos dos membros não estão baixadas no chat.
- A figurinha e a resposta no privado também levam o pedido (no web, o mesmo `enviarMensagem`).

## Pendências / próximos passos
- Compilar, `cargo fmt -p conversa`, rodar os testes e as provocações acima; corrigir o que o compilador apontar (nomes de acessores gerados, `Send` das closures postadas).
- As fotos (`--ignored`) da faixa e da janela, para conferir o visual.
- O teste com o web do outro lado (TODO 7.19 **Teste:**).
- A foto do membro na linha da janela, quando as fotos dos membros chegarem ao chat.
- Nada novo para o Aylis.

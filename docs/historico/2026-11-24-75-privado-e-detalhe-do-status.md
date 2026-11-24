# 2026-11-24 · 75 · Etapa 7.22 e 7.23: responder no privado e detalhe do status

- **Fluxo:** Ações nas mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.22 e 7.23; FC-512, FC-513; ENV-07, MSG-09; S28
- **Branch:** `rajada/2026-11-24-1-w05` (rajada 1, agente w05)
- **Commits:** `86b1b48` (7.22), `2a354c6` (7.23, a parte de dados)

## Contexto
**7.22.** No grupo, o menu da mensagem de outra pessoa tem "Responder no privado" (W `MensagemAcoes.vue`, `isGroup && !isOwn && pode(Responder) && pode(Encaminhar)`; K `AcoesMensagem.kt`). O web abre (ou cria) a direta com quem mandou (`obterOuCriarConversaDireta`), passa para ela e põe a mensagem no campo como **encaminhada** (`tipoReferenciaPendente = Encaminhada`): a faixa diz "Encaminhando de <remetente>", e o envio leva os conteúdos dela primeiro e o comentário depois, com a `mensagem_referencia {tipo: 2}`; pode ir sem texto (`stores/chat.ts`, `enviarMensagemComConteudos`). O Kotlin faz o mesmo (`responderNoPrivado`, o `encaminharDe` da rota e a `ReferenciaPendente(ENCAMINHAMENTO)`).

**7.23.** O detalhe do status (`DetalheStatusMensagem.vue`; K `StatusEAgendamento.kt` e `Agendamento.kt`): `GET /mensagem/status/detalhe?id=` devolve, por destinatário, as **datas** de recebida, visualizada e reproduzida. Na direta, as etapas "Enviada/Recebida/Visualizada" (e "Ouvida" no áudio, "Oculta" na oculta), com "Aguardando" sem data; no grupo, "Visualizada por (N)", "Recebida por (N)" e "Aguardando (N)", sem as seções vazias.

Rajada 1, sem compilar: o código foi escrito lendo as APIs do app, dos crates e do Aylis; o agente do build compila, roda os testes e tira as fotos.

## O que foi feito
### 7.22 Responder no privado
- **`crates/conversa-dados/src/envio.rs`:** `EnvioMensagens::responder_no_privado(conversa_id, original, texto, anexos, texto_depois)`: os conteúdos da original (`conteudos_para_encaminhar`: renumerados de 1 a n, os anexos pelo identificador, sem subir de novo) e depois o comentário (o texto e os arquivos novos, que sobem pela fila como os do `enviar_com_anexos`; com `texto_depois`, os arquivos antes do texto, como a gravação e a foto da câmera), com a referência de tipo 2 e a otimista já "Encaminhado de". As ordens do comentário saem do `ordens_do_comentario` (com teste de unidade). Uma função própria, e não um parâmetro novo no `por_na_fila`, para não chocar com os outros agentes da rajada que mexem nele.
- **`app/rust/src/telas/chat/acoes.rs`:** o campo `ItensDoMenu::responder_no_privado`, o `responde_no_privado` (grupo, de outra pessoa com o id dela, que abre o menu, e as permissões `responder` e `encaminhar`; a votação também, como no web e no Kotlin: vai só o comentário) e o `itens_na_conversa`, que o `alvo_da_linha` usa (o `itens_do_menu` fica como estava, sem saber da conversa). A ação `AcaoDoMenu::ResponderNoPrivado`, o botão ligado no `ligar` e mostrado no `preparar_o_menu`.
- **`app/rust/src/telas/chat/mod.rs` (ViewModel):**
  - `Controle::encaminhando` e `EstadoDoChat::encaminhando` (a faixa); a citação (7.4), a resposta à postagem (3.18) e a encaminhada se excluem;
  - `responder_no_privado(mensagem_id)`, no grupo: confere as permissões de cada tipo copiado, como o "Encaminhar" (S28; a recusa é o aviso "Erro ao encaminhar mensagem"), acha ou cria a direta fora da tela (`obter_ou_criar_direta`; a falha é o aviso "Não foi possível responder no privado" com o texto do servidor) e avisa a tela (`EventoDoChat::NoPrivado`);
  - `trazer_do_grupo(mensagem)`, na direta: a mensagem fica pendente como encaminhada;
  - o `enviar` vai sem texto com a encaminhada; ela vai pela fila (`ParaEnviar::encaminhada`, tratada antes do `match` do `por_na_fila`) também na gravação e na foto da câmera; o `nao_responder` (× e Esc) tira a encaminhada também (W `cancelarResposta`).
- **`app/rust/src/telas/chat/privado.rs` (novo):** `escolhido` (o item do menu), `abrir_a_direta` (o evento: lê a mensagem do grupo, abre a direta pelo caminho do clique na lista e a deixa pendente lá, com o foco no campo), `mostrar_a_faixa` (o mesmo painel da citação, `pnlRespondendoMensagem`, com o título "Encaminhando de …") e `no_campo` (no `Ui`: o `Data` do form não se lê com um handler dele rodando).
- **`app/rust/src/telas/chat/ligacao.rs`:** o braço do `EventoDoChat::NoPrivado`; a faixa no `mostrar`; o `enviar` e o `campo_mudou` aceitam o campo vazio com a encaminhada (o botão de enviar aparece, W `temConteudo`); o `fechar` tira o chat da lista do `privado`.
- **`app/rust/src/telas/chat/rascunho.rs`:** a citação do rascunho não volta por cima da encaminhada escolhida enquanto ele era lido (W `aplicarRascunho`). A encaminhada não vai para o rascunho: no web ela também não volta (o rascunho só traz a resposta da própria conversa).
- **`app/forms/chat/chat.json`:** o botão `btnResponderNoPrivado` ("Responder no privado", ícone `material:person`, estilo `item_menu`) logo depois do `btnResponderMensagem` no `popAcoesMensagem`, que passou de 168 para 184 de largura (o texto é mais comprido).
- **`app/locales/pt-BR.json`:** "Encaminhando de {0}", "Não foi possível responder no privado", "Responder no privado".
- **Testes (sem rodar):** `app/rust/tests/responder_no_privado.rs` (o apoio copiado do `encaminhar.rs`): o item só no grupo, na de outra pessoa, depois do "Responder"; o clique abre a direta que já existe com a faixa e o foco, e o campo vazio manda só a encaminhada; sem a direta, ela é criada e o comentário vai depois dos conteúdos (a foto pelo identificador, sem subir); o Esc desiste; sem a `encaminhar`, o item some; e o ignorado `fotos_do_responder_no_privado`. De unidade: `acoes.rs` (`o_responder_no_privado_fica_so_no_grupo_na_de_outra_pessoa_com_responder_e_encaminhar`), `privado.rs` (o título da faixa) e `envio.rs` (as ordens do comentário).

### 7.23 Detalhe do status (a parte de dados; a tela fica para depois)
- **`crates/conversa-modelo/src/detalhe_do_status.rs` (novo):** `StatusDestinatario`; `etapas_da_direta` ("Enviada" pelo `visivel_em` ou a `inserida`, "Recebida", "Visualizada", "Ouvida" só no áudio, "Oculta" só na oculta; sem data, a tela mostra "Aguardando"); `secoes_do_grupo` ("Visualizada por", "Recebida por" e "Aguardando", na ordem do servidor e sem as vazias); `hora_do_status` (hoje só a hora; outro dia, "dd/MM HH:mm", no fuso dado). Testes portados do `AgendamentoTest.kt` (direta, grupo e a hora) e um novo (a agendada conta de quando saiu; a meia-noite é a do fuso).
- **`crates/conversa-rede/src/api.rs`:** `status_detalhe(mensagem_id)`, `GET /mensagem/status/detalhe?id=`, logo depois do `status_mensagens` (o DTO `StatusDetalheDto` já existia, com o teste de desserialização da *fixture*; pelo caminho `crate::dto::`, para não mexer na lista de `use` que os outros agentes também mexem).
- **`crates/conversa-dados/src/mensagens.rs`:** `MensagensRepositorio::status_detalhe` (K `statusDetalhe`): a lista do servidor como `StatusDestinatario`, sem banco (a tela pede ao abrir, como o web).
- **Testes (sem rodar):** `crates/conversa-dados/tests/detalhe_do_status.rs` (o id na consulta e as datas da *fixture* do doc 01; a recusa 403 com o texto do servidor) e os de unidade do `conversa-modelo`.
- **Fica `[ ]`:** o *hover* de 300 ms e o clique no ✓ da minha mensagem, com o painel (W `MessageBubble.vue`, `abrirStatus`/`fecharStatus`; K `DetalheStatus`). O ✓ fica nas linhas da `VirtualList`, cujo *hover* chega pelo interceptor `itcMensagens` (7.2), e o painel teria de ser um `Popover` de form próprio; não coube no tempo da rajada. A linha da 7.23 foi dividida no `TODO.md`: a de dados marcada, a da tela aberta.

## Como foi verificado
- Rajada sem build: só o `rustfmt --edition 2024` em cada arquivo `.rs` mexido (passou em todos; a edição 2024 por causa dos `let` encadeados, que o projeto já usa).
- Provocações: não feitas (rajada sem build).

## Decisões
- A encaminhada pendente é um campo próprio do `Controle` (e não um tipo junto da `citando`): a 7.4 e o rascunho (7.18) continuam como estavam.
- A conferência das permissões dos tipos copiados (S28) acontece antes de abrir a direta, como no "Encaminhar" da 7.9 (o web não confere; o servidor só pede o `encaminhar`).

## Para o agente do build
- **Componente novo no form:** `btnResponderNoPrivado` (Button) no `popAcoesMensagem` do `forms/chat/chat.json`; o gerador cria o `c.btnResponderNoPrivado`. Conferir se o ícone `material:person` existe no Aylis (senão, `fluent:person` ou outro da pessoa).
- **APIs de que não tenho certeza:** `aylis::tr_with("Encaminhando de {0}", &[&remetente])` com `remetente: &str`; `ui.form_instance::<FrmChat>(form)` no braço do evento (o mesmo uso do `acoes::escolher`); `ui.focused(principal)` no teste.
- **Testes a rodar:** `cargo test -p conversa --test responder_no_privado`; `cargo test -p conversa --lib telas::chat::acoes telas::chat::privado`; `cargo test -p conversa-dados --lib envio`; e os que tocam no que mudou: `responder.rs`, `encaminhar.rs`, `rascunho.rs`, `acoes_da_mensagem.rs`, `envio_com_anexos.rs`.
- **Fotos:** `cargo test -p conversa --test responder_no_privado -- --ignored fotos_do_responder_no_privado` (`responder-no-privado-menu.png`, `-faixa.png`, `-enviada.png`): conferir que o item cabe no menu de 184 e que a faixa mostra "Encaminhando de Carla".
- O `popAcoesMensagem` ficou com 184 de largura; se outro agente (7.26, "Pedir confirmação de leitura") também mudou, fica a maior.
- **7.23:** `cargo test -p conversa-modelo --lib detalhe_do_status`; `cargo test -p conversa-dados --test detalhe_do_status`. Módulo novo `detalhe_do_status` no `lib.rs` do `conversa-modelo` (depois do `conversa`). Sem tela nova, sem fotos.

## Pendências / próximos passos
- 7.22 **Teste:** a citação chega na direta no web: 👤 com as contas de teste no servidor de desenvolvimento e o web aberto do outro lado.
- 7.23: a tela do detalhe (o *hover* de 300 ms e o clique no ✓, o painel com os textos do web: "Carregando...", "Não foi possível carregar o status.", "Enviada", "Recebida", "Visualizada", "Ouvida", "Oculta", "Aguardando", "Visualizada por ({0})", "Recebida por ({0})", "Aguardando ({0})") e o teste sem janela dela, sobre o `MensagensRepositorio::status_detalhe` e as funções do `conversa_modelo::detalhe_do_status`.

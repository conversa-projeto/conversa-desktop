# 2026-11-15 · 27 · Etapa 5.9: o toast da resposta a uma postagem

- **Fluxo:** Notificações e integração com o Windows (etapa 5)
- **Tipo:** código
- **Itens:** `TODO.md` 5.9; FC-610; NOT-02; o WS 64 (doc 01); W `stores/chat.ts` (`tratarPostagemAtualizada`); K `app` `notificacoes/NotificadorMensagens.kt` (`avisarResposta`)
- **Branch:** `lote/2026-11-15-r4-a`
- **Commits:** `475d4fc` (o código, o registro e o índice); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
O servidor manda o WS 64 quando alguém responde a uma postagem (`conversa_id`, `postagem_id`, `usuario_id`). A sincronização já relia a postagem e a lista e publicava a `RespostaDePostagem` de outra pessoa (a minha, de outro aparelho, não). O web mostra "<nome> respondeu a uma postagem", com o nome do grupo no título (senão "Grupo") e o ícone do app, na notificação da conversa (a mesma etiqueta), menos com a conversa aberta e a janela focada, arquivada ou com a resposta minha. O Kotlin faz o mesmo, como uma linha a mais na notificação da conversa.

O app já sabia desenhar esse toast desde a 5.3 (o `CorpoDoToast::RespostaDePostagem`, o "Grupo" e o "Usuário {0}", com os testes de unidade); faltava o núcleo mandá-lo.

## O que foi feito
- **`crates/conversa-dados/src/toasts.rs`:**
  - as peças ganharam o `relogio` (a hora do toast é a da chegada: o WS 64 não traz a da resposta);
  - a tarefa nova `das_postagens` no `iniciar`, com as `respostas_de_postagem` da sincronização (assinadas antes de ela começar);
  - o `mostrar_a_resposta`: sai sem usuário ou com a resposta minha (a sincronização já não avisa a minha; aqui, de novo); o título é a `descricao` da conversa, o corpo é quem respondeu (o nome do contato, senão só o id), a hora é a de agora, sem foto; o toast passa pelo mesmo `emitir` das mensagens (a aberta e focada e a arquivada não saem, e ele troca o toast que a conversa já tinha).
- **`crates/conversa-dados/src/nucleo.rs`:** o `relogio` nas peças e as `respostas_de_postagem` no `iniciar`.
- Nada mudou no app: o `ToastsDeMensagem` manda o mesmo `AvisoDeToast::Mostrar`, e o título ("Projeto · 14:05", ou "Grupo · 14:05") e o corpo ("Bruno Lima respondeu a uma postagem", ou "Usuário 9 respondeu a uma postagem") já vinham do `telas/toasts/mod.rs`.

## Como foi verificado
- **`crates/conversa-dados/tests/toasts.rs` (+2, 14 ao todo):**
  - *a resposta de outra pessoa tem toast com o nome dela:* o WS 64 do Bruno na 50 dá o toast da 50, sem `mensagem_id`, com o título "Equipe", o corpo `RespostaDePostagem { nome: "Bruno Lima", usuario_id: 8 }`, sem foto e com a hora de agora; o da Carla (fora dos contatos) vai sem o nome;
  - *a minha, a da conversa aberta e focada e a da arquivada não têm:* o WS 64 meu, o da 50 com ela em foco e o da 42 (arquivada) não dão toast; o da 51, sim.
- **`app/rust/tests/toasts.rs` (+1, 6 ao todo):** com o `ToastsDoSistema` falso, o WS 64 do Bruno no grupo "Projeto" dá o toast 1044, com o título "Projeto · HH:mm", o corpo "Bruno Lima respondeu a uma postagem", sem imagem e em silêncio.
- **A bateria:** `cargo test -p conversa-dados -p conversa --lib --bins --tests --no-fail-fast`: 662 passam, nenhum falha (32 ignorados, os de sempre; os dois não têm *doctest*). Na primeira rodada, o `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https` (`app/rust/tests/mensagens_do_chat.rs`, o desenho do link na bolha, fora do assunto) falhou uma vez; passou sozinho logo depois e na bateria inteira de novo (o `target` em comum com os outros lotes é o suspeito). `cargo fmt`, os dois `clippy` (com `-D warnings` em todos os alvos e sem `unwrap`/`expect`/`panic` na lib e nos executáveis) limpos no `conversa-dados` e no `conversa`.
- **Provocações (8 de 9 pegas, `provocar-lote.ps1`, cada uma restaurada):** no `conversa-dados`, a resposta que não vira toast, o título sem o grupo, o nome de outro contato, o usuário trocado pela postagem, a arquivada com toast, a aberta e focada com toast e a hora errada; no app, o corpo com outro texto. **A que passou:** tirar a guarda da resposta minha no `mostrar_a_resposta`; a sincronização já não publica a minha (o teste `ws64_de_outra_pessoa_rele_a_postagem_e_a_lista_e_avisa_a_resposta_a_minha_nao`, em `crates/conversa-dados/tests/sincronizacao.rs`), e a guarda do núcleo fica só por segurança.
- **Sem foto:** o toast é do Windows, fora da janela; nada mudou no desenho do app.
- **Nenhum teste mostra toast nem toca som:** o falso no lugar do Windows.

## Decisões
- **Um toast por conversa, como o web:** a resposta à postagem troca o toast da conversa (a mesma etiqueta do web, `conversa-<id>`); o Kotlin junta as duas na mesma notificação, em linhas, o que o toast do Windows não tem.
- **Sem som no WS 64:** o web toca o som da mensagem também aqui; o som do desktop (5.2) segue os avisos de mensagem, que o WS 64 não dá. Fica anotado para quem cuidar dos sons.
- **"Marcar como lida" no toast da postagem:** marca só as mensagens não lidas da conversa; as respostas da postagem ficam com a tela da postagem (o web marca as respostas ao mostrar a postagem).
- **O fechamento:** o toast da postagem numa conversa sem não lidas fecha ao abrir ou arquivar a conversa, ou no fim da sessão; não fecha na primeira volta da lista (a 5.5 fecha o contador que *passa* a zero).

## Pendências / próximos passos
- **5.9 Teste ⚠️ 👤:** responder a uma postagem no web gera o toast no desktop (alguém olha a central).
- **O som do WS 64**, se o responsável quiser como o web (o "não perturbe", 5.10, vale para ele também).

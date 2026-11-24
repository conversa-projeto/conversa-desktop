# 2026-11-24 · 73 · Etapas 7.19 e 7.26: a confirmação de leitura no chat

- **Fluxo:** Mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.19 e 7.26; FC-521, FC-525; MSG-21, ENV-24, ENV-27; S25, S27 (sem mudança); nenhuma IR nova (a IR-90, a IR-91 e o S68 reservados não foram usados)
- **Branch:** `rajada/2026-11-24-1-w03` (rajada 1, agente w03; da base `3235f83`)
- **Commits:** `efe73ab` (o código, os testes e este registro); o seguinte, com as marcas no `TODO.md`

## Contexto
O servidor tem a confirmação de leitura (doc 01 §10.14): a mensagem pode pedir que quem a recebe confirme a leitura (`pede_confirmacao` no `PUT /mensagem`), quem está na lista confirma (`POST /mensagem/confirmar`) e quem enviou pode passar a pedir depois, até 24 h (`POST /mensagem/pedir-confirmacao`). O objeto `confirmacao` vem em cada mensagem, calculado para quem lê (`pode_confirmar`, `confirmou`), e os WS 8 e 65 avisam as mudanças.

O desktop já lia o objeto (DTO, mapeador, banco: `confirmacaoJson`), já relia a mensagem nos WS 8 e 65 (`SyncManager::reler`) e já tinha a lista sem os bots (`lista_de_confirmacao`, 2.27). Faltavam as regras da tela, as duas rotas, o chip na bolha e o item do menu. Referências: web `MessageBubble.vue`, `MensagemAcoes.vue`, `MessageList.vue` e `ConfirmacaoLeituraModal.vue`; Kotlin `core/model/Confirmacao.kt` (+ `ConfirmacaoTest.kt`), `feature/chat/Confirmacao.kt`, `ChatViewModel` e `MensagensRepositorio`.

Rajada sem build: nada foi compilado nem rodado aqui (só o `rustfmt` nos arquivos). O agente do build compila, roda os testes e tira as fotos.

## O que foi feito
- **`crates/conversa-modelo/src/confirmacao.rs`** (o porte do `Confirmacao.kt`):
  - `ResumoConfirmacao` e `resumo_confirmacao`: "Aguardando confirmação", "Confirmada por N de T" e "Confirmada por N" (sem o total);
  - `ChipDaConfirmacao` e `chip_da_confirmacao`: "Confirmar leitura" (estou na lista e não confirmei), "Leitura confirmada" ou o resumo (quem enviou e quem não está na lista);
  - `falta_confirmar`: quem está na lista e não confirmou;
  - `PRAZO_PEDIR_CONFIRMACAO` (24 h) e `pode_pedir_confirmacao`: a minha, salva, não oculta, sem pedido, de `coalesce(visivel_em, inserida)` até 24 h;
  - `filtrar_membros`: o filtro do "Quem precisa confirmar" (sem acento nem maiúsculas), pronto para o modal que falta;
  - os testes do `ConfirmacaoTest.kt` e mais os do chip.
- **`crates/conversa-rede/src/api.rs`** (na seção das mensagens, depois do `ocultar_mensagem`): `confirmar_leitura` (`POST /mensagem/confirmar`) e `pedir_confirmacao` (`POST /mensagem/pedir-confirmacao`, sem o campo `usuarios` quando é para todos), com os DTOs que já existiam (`MensagemIdDto`, `PedirConfirmacaoRequisicao`, `ConfirmacaoDto`).
- **`crates/conversa-dados/src/mensagens.rs`** (depois do `ocultar`): `MensagensRepositorio::confirmar_leitura` e `pedir_confirmacao`. Os dois mandam a rota e, aceitos, releem a mensagem (`reler_a_mensagem`): a caixa só fica marcada com a resposta, como no web. A recusa não muda nada e volta com o texto do servidor.
- **O chip na bolha** (`app/rust/src/telas/chat/confirmacao.rs`, novo; `app/forms/chat/chat.json`):
  - dois botões novos no modelo da linha, os primeiros filhos das linhas das reações: `btnConfirmacaoOutro` (em `lytReacoesOutro`) e `btnConfirmacaoPropria` (em `lytReacoesPropria`), com o estilo dos chips das reações (`reacao`; depois de confirmar, `reacao_reagiu`);
  - o ícone diz o estado: a caixa vazia (`material:check_box_outline_blank`), a caixa marcada (`material:check_box`) ou o círculo com o ✓ do resumo (`material:check_circle`);
  - o clique no "Confirmar leitura" chama o `ChatViewModel::confirmar_leitura`; nos outros estados, nada;
  - a dica do chip diz quem confirmou (nome e hora, como a dica das reações) e "Falta confirmar" com quem falta. No web é um painel com fotos; aqui é a dica de texto do Aylis, uma linha por pessoa;
  - a oculta fica sem chip; o `reacoes::preencher` passou a mostrar a linha dos chips também quando só há a confirmação, e o `ligacao.rs` chama o `confirmacao::preencher` logo depois das reações.
- **`ChatViewModel`** (`app/rust/src/telas/chat/mod.rs`, depois do `ocultar`):
  - `confirmar_leitura`: só na que tem o id do servidor, me pede e não está oculta; a recusa vira o aviso "Não foi possível confirmar a leitura" com o texto do servidor (o 403 de quem saiu da lista, S25);
  - `pedir_confirmacao`: só na minha que ainda pode pedir e com a permissão; na direta vai sem a lista, e no grupo vai a lista de todos os outros membros sem os bots (`lista_de_confirmacao`); a recusa vira o aviso "Não foi possível pedir a confirmação";
  - a permissão nova das ações, `pedir_confirmacao`: a `confirmacao` do servidor, fora da direta com bot (CON-16).
- **O menu da mensagem** (`app/rust/src/telas/chat/acoes.rs`; `chat.json`): o item `btnPedirConfirmacao` ("Pedir confirmação de leitura", ícone `material:check_circle`) depois do "Copiar", como no web. `ItensDoMenu` e `PermissoesDasAcoes` ganharam o campo `pedir_confirmacao`; o `itens_do_menu_em` recebe a hora (o `itens_do_menu` usa a de agora). Com o item à mostra, o menu fica com 232 de largura em vez de 168 (o texto não cabe; no web o menu cresce com ele).
- **`app/locales/pt-BR.json`:** os 9 textos novos, os do web.

## Testes (escritos, não rodados)
- `crates/conversa-modelo/src/confirmacao.rs`: 7 testes (os 2 que já existiam e mais 5: resumo, chip, "falta confirmar", prazo de pedir, filtro).
- `crates/conversa-dados/tests/confirmacao.rs` (novo, servidor falso): confirmar manda o id e a relida fica confirmada; o 403 não muda nada e traz o texto; pedir manda a lista (e nenhuma, para todos) e a relida passa a pedir; a recusa do pedido não muda nada.
- `app/rust/src/telas/chat/confirmacao.rs`: os textos, o estilo e a dica do chip.
- `app/rust/src/telas/chat/acoes.rs`: o item no menu (só na minha, dentro das 24 h, com a permissão, sem pedido) e os divisores com ele.
- `app/rust/tests/confirmacao_no_chat.rs` (novo, sem janela): o chip nos três casos e a oculta sem; o clique confirma e o chip vira "Leitura confirmada" com a resposta; o 403 avisa com o título do web e o texto do servidor; o item do menu só na minha recente, e o pedido mostra "Aguardando confirmação"; e o teste **ignorado** de fotos `fotos_da_confirmacao`.

## Decisões
- **Um commit de código para as duas etapas:** a 7.19 e a 7.26 mexem nos mesmos trechos (o modelo, as duas rotas, o repositório, o `ChatViewModel`), e separar os pedaços sem o compilador seria arriscado.
- **Grupo sem o modal, por enquanto:** o "Pedir confirmação de leitura" no grupo pede a todos os outros membros sem os bots, o que o "Quem precisa confirmar" do web traz marcado ("Todos"). A escolha um a um é uma linha nova na 7.26.
- **A dica de texto em vez do painel com fotos:** o painel do web é por cima da bolha, como a dica das reações (`pnlQuemReagiu`); fazer outro igual não coube nesta rajada. A dica diz o mesmo, sem as fotos.

## Para o agente do build
- **Componentes novos** no `chat.json` (o gerador cria): `btnConfirmacaoOutro`, `btnConfirmacaoPropria` (os dois no modelo da linha da `lstMensagens`) e `btnPedirConfirmacao` (no `popAcoesMensagem`). Nenhum form novo; o `.aylisproj` não mudou.
- **Módulo novo:** `pub mod confirmacao;` em `app/rust/src/telas/chat/mod.rs`, e o `confirmacao` na lista do `use super::{...}` do `ligacao.rs`.
- **APIs de que não tenho certeza:**
  - `Popover::set_width` gerado (`c.popAcoesMensagem.set_width(ui, f64)`), e se a largura nova vale antes de o `lugar_do_menu` ler o tamanho;
  - `Button::set_icon`/`set_hint`/`set_accessible_name` gerados (vi no `Button.rs` gerado; conferir os nomes depois do `generate`);
  - `aylis::tr_with` com dois `usize` (`&[&quantos, &total]`);
  - `Duration::hours(24)` num `const` (o `time` 0.3 tem como `const fn`);
  - nos testes do app, o índice `lista[0]["confirmacao"] = ...` num `MutexGuard<serde_json::Value>`;
  - se a dica do Aylis mostra as quebras de linha (`\n`) da dica do chip.
- **Testes a rodar:** `cargo test -p conversa-modelo confirmacao`; `cargo test -p conversa-dados --test confirmacao`; `cargo test -p conversa --lib telas::chat::confirmacao telas::chat::acoes`; `cargo test -p conversa --test confirmacao_no_chat`; e os que já existiam do menu e das reações (`acoes_da_mensagem`, `reacoes_no_chat`, `ocultar`), porque `ItensDoMenu` e `PermissoesDasAcoes` ganharam um campo.
- **Fotos a tirar:** `cargo test -p conversa --test confirmacao_no_chat fotos -- --ignored` grava `confirmacao-chips.png`, `confirmacao-menu.png` e `confirmacao-confirmada.png`. Conferir: o chip cabe na linha das reações; o menu de 232 com os emojis (com a largura maior, eles podem passar de 4+4 para 6+2 por linha: se ficar estranho, aumentar o `padding` direito do `lytEmojisDoMenu` só quando o item aparecer, ou a largura fixa); os ícones nos chips.
- **Provocações:** não feitas (rajada sem build).

## Pendências / próximos passos
- **7.19, primeira linha:** o "+" › "Confirmar leitura" precisa do menu do "+" (hoje o `btnAnexar` só abre o diálogo de arquivos; o mesmo menu é o da 7.16 e o da 7.20), da faixa do campo ("A mensagem vai pedir confirmação de leitura", com "Escolher" e "×") e do `pede_confirmacao`/`confirmacao_usuarios` no envio (`EnvioMensagens`, que ainda não os manda).
- **O modal "Quem precisa confirmar"** (filtro, "Todos (N)", um a um; W `ConfirmacaoLeituraModal.vue`; K `QuemPrecisaConfirmar`): serve à primeira linha da 7.19 e ao grupo da 7.26. O `filtrar_membros` já está pronto.
- **O painel de quem confirmou com as fotos** (como a dica das reações), no lugar da dica de texto.
- Os testes 👤 das duas etapas (com o web do outro lado).

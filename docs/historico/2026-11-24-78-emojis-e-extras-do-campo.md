# 2026-11-24 · 78 · Etapa 7.28 e 7.29: o seletor de emojis como o do web e os extras do campo

- **Fluxo:** Ações nas mensagens (etapa 7)
- **Tipo:** código (rajada 1, sem build)
- **Itens:** `TODO.md` 7.28 e 7.29 (e a linha da 4.15 que esperava a 7.29); FC-418, FC-515, FC-412; ENV-02, ENV-03, ENV-09, ENV-10, ENV-17; IR-13 (conferida), IR-100 (nova)
- **Branch:** `rajada/2026-11-24-1-w08` (da base `3235f83`)
- **Commits:** `6ab7331` (7.28)

## Contexto
O web tem um seletor de emojis só (`EmojiPicker.vue`, com o catálogo `public/emojis/pt.json` e o `useEmojis.ts`) no campo, no "Mais emojis" das reações e no emoji do grupo: sem tons de pele, sem bandeiras e sem o FE0F que sobra (a reação não se divide), com "Pesquisar emoji", as categorias e os "Recentes" (até 32, começando por 16 populares). O desktop usa o `EmojiPicker` do Aylis nos três lugares do app que já existem (o "Mais emojis" das reações e o emoji do grupo no "Criar grupo" e nos "Dados do grupo").

Rajada 1: ninguém compila. O código foi escrito lendo as APIs (o `emoji.rs` do Aylis, o acesso gerado `EmojiPicker`, o `Banco::na_geracao`), e só o `rustfmt` conferiu a sintaxe.

## O que foi feito

### 7.28 Seletor de emojis
- **A conferência da lista (IR-13)**, com um *script* que leu as duas: a do Aylis (`aylis-controls-base/data/emoji.tsv`, 1898) e a do web (`pt.json`, 1644). Nenhuma das duas tem tom de pele, e o FE0F é o mesmo nas duas (o 👍 sem ele, o ❤️ com ele: nenhuma diferença). Diferem em 269 bandeiras (o grupo "Bandeiras" do Aylis) e em 15 emojis novos do web (Unicode 16 e 17) que o Aylis não tem. Anotado na IR-13 do doc 09.
- **`crates/conversa-modelo/src/emojis.rs` (novo):** os recentes como os do web (`MAXIMO_EMOJIS_RECENTES` = 32, `EMOJIS_POPULARES` com os 16 do web, `recentes_do_texto`, `texto_dos_recentes`, `usar_emoji_recente`), a chave `CHAVE_DOS_RECENTES` (`emojis_recentes`) do `sync_estado` e o `e_bandeira` (o indicador regional, 🏁 🚩 🎌 🏴 🏳️ e as sequências que começam por eles). 7 testes.
- **`app/rust/src/componentes/seletor_de_emojis.rs` (novo):** os "Recentes" dos três seletores, os mesmos em todos (o web guarda um só no navegador):
  - `preparar(ui, seletor)` põe no `recent` do seletor os recentes da conta; na primeira vez (ou depois do "Sair da conta", pela geração do banco), lê o `sync_estado` fora da tela e põe quando volta;
  - `usou(ui, seletor, emoji)` põe o emoji no começo, devolve ao `recent` e grava fora da tela com o `Banco::na_geracao` (a conta que saiu no meio não grava na próxima). A bandeira devolve `false`: a escolha não é usada e sai do `recent` (o `EmojiPicker` já a tinha posto);
  - `texto_da_pesquisa()`: o "Buscar emoji" do Aylis é o "Pesquisar emoji" do web.
- **Ligações:** o "Mais emojis" (`telas/chat/acoes.rs`: o `preparar` no `abrir_mais_emojis` e o `usou` no `on_select` do `pkrReacao`) e o emoji do grupo (`preparar` ao abrir o seletor em `telas/criar_grupo/ligacao.rs` e `telas/dados_do_grupo/ligacao.rs`; `usou` no `pkrEmoji_select` dos dois forms).
- **Forms:** `"max_recent": 32` no `pkrReacao` (`chat.json`) e nos dois `pkrEmoji`.
- **`app/locales/pt-BR.json`:** `"Buscar emoji": "Pesquisar emoji"` (o `EmojiPicker` desenha o texto do campo de pesquisa pelo `Ui::tr`, que olha primeiro o dicionário do app).
- **IR-100 (nova, doc 09):** os títulos dos grupos saem pelo `messages::t`, que não olha o dicionário do app ("Pessoas" e "Comidas e bebidas" ficam no lugar de "Pessoas e corpo" e "Comida e bebida"); a pesquisa acha pedaço de palavra (o web, só o começo); os ícones da barra são outros. Contorno: só o "Pesquisar emoji".
- **Teste:** `app/rust/tests/seletor_de_emojis.rs` (2): a lista do Aylis sem tom de pele, com o 👍 sem FE0F e o ❤️ com ele, e o `e_bandeira` pegando o grupo das bandeiras inteiro e só ele; o "Mais emojis" com até 32, começando pelos populares, a escolha no começo e no banco, a bandeira recusada e outro `Ui` com o mesmo núcleo lendo os recentes do banco.

## Decisões
- **Os recentes no `sync_estado`** (a migração do banco não está autorizada nesta rajada): texto com os emojis separados por espaço, o formato do `recent` do Aylis. O banco é o da conta: o "Sair da conta" apaga junto, como o resto.
- **A bandeira recusada** em vez de mandada: o web não a oferece (o Windows não a desenha: viram duas letras), e uma reação com ela ficaria com letras no desktop e no web. O grupo continua à mostra no seletor até a IR-13.
- **O botão "Emoji" do campo** (ENV-03, o seletor no campo de mensagem, com a aba "Figurinhas") não estava em nenhuma linha do `TODO.md`; entrou como linha nova `[ ]` na 7.28.

## Para o agente do build
- **Sem compilar:** tudo. Pontos de dúvida:
  - o `crate::generated::EmojiPicker` (o acesso gerado) ao lado do `aylis::prelude::*` no `seletor_de_emojis.rs`: o `use` explícito deve vencer o do *glob*;
  - o `aylis::controls::emoji_list()`/`emoji_groups()` e os campos `group`, `emoji` e `name` do `EmojiInfo` no teste (são `pub` no `aylis-controls-base`, reexportados pelo `aylis-controls`);
  - os `if let … && …` (*let chains*) nos dois `pkrEmoji_select`, com o `&self.data.tela` emprestado e o `self.pkrEmoji` (cópia) no mesmo `if`;
  - no teste, dois `app_com` seguidos com o mesmo núcleo (o primeiro cai no fim do bloco).
- **Testes a rodar:** `cargo test -p conversa-modelo emojis`; `cargo test -p conversa --test seletor_de_emojis`; e os que passam pelo seletor: `--test acoes_da_mensagem`, `--test criar_grupo`, `--test dados_do_grupo`, `--test textos_e_cores` (a chave nova do `pt-BR.json` é usada pelo `tr("Buscar emoji")` do `seletor_de_emojis.rs`).
- **Fotos:** nenhuma tela nova na 7.28 (o seletor é o mesmo); vale olhar o "Mais emojis" com o "Pesquisar emoji" na foto das ações, se houver.
- **Provocações:** não feitas (rajada sem build).

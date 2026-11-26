# 2026-11-24 · 84 · Etapa 8.6: a pesquisa na conversa e o destaque

- **Fluxo:** Mensagens (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.6; FC-524; PES-01; MSG-06. IR-112, IR-113 e S79 reservados e **não usados**.
- **Branch:** `rajada/2026-11-24-1-w14` (rajada 1, agente w14), criada de `3235f83`
- **Commits:** `164751e` (código, testes e registro); marcas no `TODO.md` no commit seguinte

## Contexto
O web pesquisa nas mensagens da conversa pelo campo do cabeçalho (`ChatHeader.vue`, `chat.buscarNaConversa`): o `GET /pesquisar?texto=&conversa=` devolve as 100 mais recentes que têm o termo (sem diferenciar maiúsculas nem acentos, doc 01 §10.11) e, com a conversa, também as dos **chats das ligações** feitas nela, que têm outro `conversa_id`. O Android filtrava a lista pelo `conversa_id` e perdia essas; aqui elas ficam, com o selo "no chat da ligação". O botão "Pesquisar" do cabeçalho do chat estava desligado desde a 3.x.

## O que foi feito
- **`crates/conversa-rede/src/api.rs`:** `pesquisar(texto, conversa_id)`, depois de `respostas_da_postagem` (rota autenticada).
- **`crates/conversa-dados/src/mensagens.rs`:** `MensagensRepositorio::pesquisar(conversa_id, termo)`: o termo sem os espaços das pontas; em branco devolve vazio sem ir à rede (o servidor daria 400); tira as de id local; **não filtra a conversa** e **não grava no banco**.
- **`crates/conversa-modelo/src/pesquisa.rs` (novo):** as regras puras, com testes: o texto da mensagem numa linha (`texto_para_pesquisa`), o lugar do termo sem maiúsculas nem acentos (`posicao_do_termo`, NFD sem as marcas Mn, em caracteres), o trecho que começa 30 caracteres antes do termo com "…" (`trecho_com_termo`, o `ESPACO_ANTES_DO_TERMO` do web) e o "quando" (`quando_foi`: hoje `HH:MM`, outro dia `dd/MM HH:MM`, outro ano `dd/MM/aa HH:MM`, no fuso local). No `chat.rs`, `resumo_da_mensagem` (o tipo da mensagem sem texto).
- **O form `frmPesquisaNaConversa`** (`app/forms/chat/pesquisa_na_conversa.json`, novo, no `.aylisproj` depois do `frmSoltarArquivos`): a barra com o "Fechar pesquisa", o campo "Pesquisar nesta conversa" e o "Pesquisar"; embaixo, a contagem e a lista virtual dos resultados (autor, selo, quando e o trecho com o termo destacado pelo `highlight` do `Label`).
- **`app/rust/src/forms/chat/pesquisa_na_conversa.rs` e `app/rust/src/telas/chat/pesquisa.rs` (novos):**
  - o ViewModel `PesquisaNaConversa` (o termo, o pedido em voo, as linhas, o erro; a resposta de um pedido velho é ignorada; a lista é invertida: a mais nova em cima, como o web);
  - a contagem: "Pesquisando…", "Nenhuma mensagem com “termo”", "1 resultado para “termo”", "N resultados para “termo”" ou o erro;
  - a linha: "Você" nas minhas, o nome do autor nas outras, o selo quando o `conversa_id` não é o da conversa aberta;
  - a barra é criada dentro do `lytMensagens` ao abrir o chat (`preparar`, chamado no `ligacao::abrir`), no topo, escondida; o botão "Pesquisar" (agora `checkable`) abre e fecha; o Enter pesquisa, o Esc fecha, limpa e devolve o foco ao campo de mensagem; a barra cresce até 5 linhas;
  - o clique (ou Enter/Espaço) num resultado: na mesma conversa, `salto::ir_para_a_mensagem` (os resultados ficam abertos, como no web); no chat de uma ligação, `salto::abrir_na_mensagem`, que abre aquela conversa já na mensagem, com a faixa de destaque da 7.8;
  - o erro vai ao registro sem o termo (só a conversa e o erro redigido).
- **`app/forms/chat/chat.json` e `app/rust/src/forms/chat/chat.rs`:** o `btnPesquisar` ligado, `checkable`, com o `btnPesquisar_click`.
- **`app/Conversa.aylisproj`:** a cor `highlight` → `item_selecionado` (o destaque do termo); o form novo.
- **`app/locales/pt-BR.json`:** os oito textos novos, na ordem do catálogo.
- **`docs/design/cores.md`:** a linha "Usados em 2026-11-24 (TODO 8.6)", sem cor nova.
- **Testes:**
  - `crates/conversa-dados/tests/pesquisa_na_conversa.rs` (novo): o pedido com o termo aparado e a conversa; a do chat da ligação (outro `conversa_id`) fica; a de id local sai; nada no banco; o termo em branco não pede nada; o 400 volta como erro com o texto do servidor;
  - `app/rust/tests/pesquisa_na_conversa.rs` (novo, sem janela): a barra abre com o foco no campo e o botão marcado; a contagem, a ordem, "Você", o selo e o termo destacado; **um termo do chat da ligação aparece na pesquisa e abre a conversa certa, na mensagem, destacada** (a linha **Teste:** da 8.6); o resultado desta conversa vai à mensagem e a pesquisa fica; "Nenhuma mensagem com"; o Esc fecha, limpa e devolve o foco; mais o `fotos_da_pesquisa_na_conversa` (ignorado);
  - `app/rust/tests/chat.rs`: o `btnPesquisar` agora ligado.

## Como foi verificado
- **Sem build:** rajada sem cargo; compila no agente do build da rajada 1. Só o `rustfmt --edition 2024` nos arquivos novos e o JSON do catálogo conferido (válido, na ordem).
- Provocações: não feitas (rajada sem build).

## Para o agente do build
- **APIs que podem não existir como escrevi:** `Badge` com `fill`/`text_color` no JSON; `Label::set_highlight`/`highlight` e a cor `highlight` por apelido no `colors` do `.aylisproj`; `ui.set_child_index`; o `checkable` + `set_checked` do `btnPesquisar` postado; `ui.focused(janela)` nos testes; `VirtualList::part` das partes do modelo da linha.
- **Possível duplicata:** o 8.5 pode criar o mesmo `pesquisar` no `api.rs`; ficar com um só (o daqui recebe `texto` e `conversa_id`).
- **Gerar o código** (`app/rust/generated/` e `app/code-sync.json` não foram mexidos): o form novo e o `on_click` do `btnPesquisar`.
- **Testes a rodar:** `cargo test -p conversa-modelo pesquisa`, `cargo test -p conversa-dados --test pesquisa_na_conversa`, `cargo test -p conversa --test pesquisa_na_conversa`, `--test chat` e o teste do catálogo.
- **Fotos a tirar (👤):** `cargo test -p conversa --test pesquisa_na_conversa fotos -- --ignored` (pesquisa-aberta, pesquisa-resultados, pesquisa-na-mensagem, pesquisa-nenhuma), para comparar com o web.

## Decisões
- **A ordem:** o doc 03 diz "do mais antigo ao mais novo", mas o código do web inverte a lista do servidor (a mais nova em cima). Segui o código do web.
- **O lugar do termo sem acentos** (o web só tira as maiúsculas): assim "reuniao" acha e destaca "reunião", como o servidor acha.
- Ao abrir um resultado de outra conversa, a pesquisa é do chat que saiu: o chat novo começa com ela fechada.

## Pendências
- Comparação visual com o web (👤), com as fotos acima.

# 2026-11-27 · I0 · As cores do web no desktop (claro, escuro e o realce do código)

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8); toca o fluxo "Aylis (antes Iron)" (IR-142)
- **Tipo:** código | documentação
- **Itens:** TODO 8.13 (o tema), 8.22 (os temas prontos), 9.12 (as cores da pessoa), 7.14 (MSG-15, o realce); IR-142
- **Branch:** `iron`; na `aylis-conversa`, sem commit
- **Commits:** `a031cd2` (na `aylis-conversa`, sem commit)

## Contexto
O responsável comparou o web e o desktop no tema escuro: o web é quase preto (o `.dark` do
`conversa-web/src/style.css`), e o desktop usava os cinzas do `escuro.pss` do FMX (`#323232` na
área das mensagens e nos quadros, `#3C3C3C` nas janelas e menus, `#282828` na barra). No bloco de
código, o web pinta as palavras-chave do SQL em vermelho ou rosa, o `*` em azul e o fundo escuro
(o `github.css` do highlight.js e as regras `.dark .hljs-*` do `style.css`); o desktop, em azul (as
cores fixas do Light+/Dark+ do Aylis). Pedido: as cores iguais às do web, nos dois temas.

## O que foi feito
- **Paleta** (`app/Conversa.aylisproj`, `colors`): cada nome com o valor da variável do web que faz
  o mesmo papel, do `:root` no claro e do `.dark` no escuro (a tabela da §7.9 do
  `docs/design/cores.md`). Os principais: `fundo` = `surface-100`, `superficie` e `topo` =
  `surface-base`, `menu_lateral` = `surface-200`, `divisor` = `surface-300`, `item_selecionado` =
  `surface-50` (a conversa aberta), `texto_primario` = `surface-800`, `texto_secundario` =
  `surface-500`, `bolha_propria` = `--bolha-enviada` (`primary-600`, `#0066CC`, com o texto
  branco), `bolha_outro` = `--bolha-recebida`, `primaria` = `primary-500` (`#007FFF`), `erro`,
  `online` e `ausente` = `danger`, `success-500` e `warning-500`. O papel `highlight` (o termo
  achado) passou do `item_selecionado` para `primaria/20`.
- **Realce do código:** os nomes novos `codigo_fundo`, `codigo_texto`, `codigo_palavra_chave`,
  `codigo_atributo`, `codigo_texto_literal`, `codigo_numero`, `codigo_comentario` e
  `codigo_funcao`, com os valores do highlight.js, e os papéis `code_*` do Aylis apontando para
  eles; o estilo `Markdown.code_header` (a faixa de cima do bloco) em `menu_lateral` (o
  `bg-surface-200` do web) no `app/themes/conversa-claro.json`.
- **Aylis (IR-142, na `aylis-conversa`, sem commit):**
  - `crates/aylis-markdown/src/layout.rs`: o `CodeColors` (os papéis `code_text`, `code_keyword`,
    `code_type`, `code_string`, `code_number`, `code_comment` e `code_function` do tema, cada um
    opcional) no `Palette`, usado no realce dos blocos; o `code_bg` lê o `code_background` antes da
    `surface_2`. Sem os papéis no tema, nada muda. Teste novo:
    `code_colors_come_from_the_theme_when_it_has_them`;
  - `crates/aylis-controls-base/src/syntax.rs`: no SQL, os operadores (`*`, `=`, `<`, `>`, `!`,
    `+`, `-`, `/`, `%`, `|`) saem como `Number` (o `hljs-operator` tem a cor dos números); o teste
    `sql_is_built_in_and_case_insensitive` (`crates/aylis-controls/tests/editing_extras.rs`)
    confere o `*` e o `=`.
- **Os estilos do tema:** os que usavam o `item_selecionado` como azul claro (a
  `Panel.atividade_pendente`, o `Badge.bot`, o *hover* das reações e da lista do "+N", o filtro
  marcado do histórico, o `Panel.periferico_escolhido`) passaram para `primaria/10` (o
  `bg-primary-50` do web). O escuro não tem estilos próprios: o `montar_o_escuro`
  (`telas/configuracoes/tema/mod.rs`) copia os do claro, e todos os nomes que eles citam têm o
  valor escuro na paleta.
- **Temas prontos** (`crates/conversa-modelo/src/temas_prontos.rs`): o balão enviado sem cor
  própria no tema é o tom 600 nos dois modos (o `--bolha-enviada` do web; no claro era o 100); o
  contador de não lidas no 600; o `link` e o `status_lida` seguem a cor principal; com os fundos,
  o 50 vai também ao `item_selecionado` e ao `codigo_fundo`, o 200 ao `campo_entrada`, o 300 ao
  `divisor_lista`, ao `item_pressionado` e à pílula do dia (200 no escuro) e o 400 ao
  `avatar_fundo` (o `item_selecionado` saiu da escala da cor principal). O "Padrão" continua sem
  nada por cima: a paleta já é a do web. As cores personalizadas (`cores_personalizadas.rs`) só
  citam nomes da paleta e não mudaram.
- **Testes atualizados com os valores novos:** `app/rust/tests/janela_principal.rs`,
  `componentes.rs` (o avatar, o ausente e o erro) e `temas_prontos.rs`; os testes do
  `conversa-modelo::temas_prontos`.
- **Documentação:** `docs/design/cores.md` (o aviso do topo e a §7.9 nova),
  `docs/aylis/pedidos-ao-aylis.md` (pedido 28) e o doc 09 (IR-142).

## Como foi verificado
- `cargo build -p conversa` com o `CARGO_TARGET_DIR` em `%USERPROFILE%\.aylis\target-cores` (o
  app aberto trava o `target` comum): passa (com a árvore de hoje, inclusive o que os outros
  agentes deixaram sem commit).
- `cargo test -p conversa-modelo`: 357 passam. `cargo test -p conversa --test tema --test
  temas_prontos --test janela_principal --test componentes --test configuracoes --test
  status_no_chat`: todos passam (o `tema.rs` com os fundos novos nas constantes).
- `--test textos_e_cores`: o `nenhuma_cor_solta_nos_forms_nem_no_codigo` passa; o
  `todo_texto_da_interface_esta_no_catalogo` falha por textos do catálogo que nenhuma tela usa
  ("Código na mensagem", "Destaque", "Detalhe do status", "Grade", "Mensagem para o chat da
  chamada", "Tela única"), do trabalho de hoje de outros agentes no chat e na chamada, não deste.
- Fora deste trabalho, na mesma árvore: o `--test codigo_no_chat` não compila (`item_count` em
  `i64` contra `usize`, linha 182, o arquivo mexido pelo agente do chat) e o teste da `--lib`
  `telas::chamada::miniatura::testes::na_de_audio_o_microfone_e_o_sair_e_a_camera_escondida`
  falha.
- Na `aylis-conversa`, com o `target-conversa`: `cargo test -p aylis-markdown --lib` (38 passam,
  com o teste novo) e `cargo test -p aylis-controls --test editing_extras sql` (passa).
- Não conferido no app aberto (o responsável testa à mão).

## Decisões
- **O papel de cada nome é o da classe do web no mesmo lugar** (o `bg-surface-100` do
  `MessageList`, o `bg-surface-200` do `NavBar`/`ChatSidebar`, o `bg-surface-50` da conversa ativa,
  o `text-surface-500` dos textos secundários). O `topo` ficou no `surface-base`, como no
  `temas_prontos` (o `ChatHeader` do web é `surface-50`, quase igual).
- **O `texto_terciario` e o `icone_discreto` ficaram no `surface-500`**, e não no `surface-400`:
  o 400 do web (`#DADDDF` no claro, `#3E4143` no escuro) some como texto, e o desktop usa o
  terciário em textos.
- **O realce pelos papéis do tema, não por um tema de cores do editor** (o `code_theme` do
  `Markdown` só vale com o `editor_look`, que muda o bloco inteiro): a paleta do app dá as cores,
  uma por modo, e os temas prontos e as cores da pessoa continuam podendo trocá-las.
- **Os tipos de trecho do Aylis são sete** (`Keyword`, `Type`, `String`, `Number`, `Comment`,
  `Function`, `Plain`); o highlight.js tem mais. O `Type` ficou na cor do `hljs-attr` (as chaves do
  JSON, os atributos do HTML e as propriedades do CSS), o `Function` na do `hljs-title.function_`.
  Ficam diferentes do web a tag do HTML (verde no web), os tipos do SQL e do Rust e as funções do
  SQL (`hljs-built_in`, laranja). Um tipo `Operator` novo mexeria em todos os `match` do realce
  (o `Memo`, o TextMate, os temas do editor): os operadores do SQL foram como `Number`, que tem a
  mesma cor no `github.css`.

## Pendências / próximos passos
- **A bolha enviada agora é azul-escura com o texto branco, nos dois temas:** a hora, o ✓ e o ✓✓
  da minha bolha usam o `hora_bolha`, o `status_entregue` e o `status_lida` (os da bolha recebida),
  que ficam apagados sobre o `#0066CC`. O web usa `text-enviada-texto/65` (o
  `texto_bolha_propria/65`) na enviada. Fica para quem mexe na bolha (`app/forms/chat/chat.json`,
  outro agente hoje): trocar, no lado da minha bolha, o `hora_bolha` e o status por
  `texto_bolha_propria/65`.
- O círculo da inicial na dica de quem reagiu (`telas/chat/reacoes.rs`, o `fill` em
  `item_selecionado`) ficou no fundo neutro; o web usa `bg-primary-100`. Trocar por `primaria/10`
  junto com a bolha.
- As cores da chamada (`chamada_*`) continuam as do FMX; o web usa a escala `chamada-*` (ardósia).
- A IR-142 vai para o autor do Aylis (sem commit na `aylis-conversa`).

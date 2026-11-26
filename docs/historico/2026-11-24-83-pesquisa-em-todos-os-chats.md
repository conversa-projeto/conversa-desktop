# 2026-11-24 · 83 · Etapa 8.5: a pesquisa em todos os chats

- **Fluxo:** Configurações, pesquisa e atividades (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.5; FC-801; PES-02; W1 (doc 08); IR-110 (nova)
- **Branch:** `rajada/2026-11-24-1-w13` (rajada 1, agente w13; sem build)
- **Commits:** `d9471af` (o código, os testes e este registro); as marcas no `TODO.md` no commit seguinte

## Contexto
O web tem a "Pesquisa avançada" por cima da barra das conversas (`components/PesquisaAvancada.vue`), aberta pelo botão "Pesquisar em todos os chats" ao lado do "Pesquisar..." da lista (`ChatSidebar.vue`), que vira o termo inicial. O Enter manda o `GET /pesquisar?texto=&conversa=0` (doc 01 §10.11: só o texto, sem acento nem maiúsculas, no máximo 100, as mais recentes, em ordem crescente) e os resultados aparecem agrupados por conversa, com o título, a contagem, quem mandou, o dia e a hora e o trecho com o termo destacado. O clique leva à mensagem, também em outra conversa (o chat de uma ligação, pegadinha 69).

O destaque do web monta HTML com o texto da mensagem e o põe no `v-html` (o W1 do doc 08: uma mensagem com `<img onerror>` roda na pesquisa de quem a acha). O Kotlin tem o `PesquisaViewModel` e as regras em `core/model` `Pesquisa.kt`. O "Ver na conversa" (o salto e o destaque da mensagem) já estava pronto na 7.8 (`telas/chat/salto.rs`).

## O que foi feito
- **`crates/conversa-rede/src/api.rs`:** a rota `pesquisar(texto, conversa_id)` (`GET /pesquisar`), na seção das mensagens, logo depois das respostas da postagem. O registro HTTP já trocava o texto pesquisado por `…` (`http::registro`).
- **`crates/conversa-dados/src/mensagens.rs`:** o `MensagensRepositorio::pesquisar(texto, conversa_id)`: o termo aparado (em branco não vai, e volta a lista vazia), sem a do id ≤ 0 (a marca da minha ainda saindo), nada no banco e nada marcado; o erro vai ao registro sem o texto. Serve também à 8.6 (com a `conversa` > 0).
- **`crates/conversa-modelo/src/pesquisa.rs` (novo):** as regras puras, do web e do K:
  - `termo_da_pesquisa` (aparado; `None` em branco);
  - `termos_da_pesquisa` e `partes_destacadas` (o `partesDestacadas` do `utils/destacarTermos.ts`: as palavras com 3 letras ou mais, sem maiúsculas nem acentos, letra por letra, com o emoji no lugar). As partes são o texto como veio, nunca HTML nem marcação;
  - `trecho_com_termo` (o `trechoComTermo` do K, com 20 letras antes da primeira palavra achada, sem cortar palavra; a lista tem 290 px);
  - `termo_do_destaque` (o contorno da IR-110, abaixo);
  - `resumo_da_mensagem` (o `resumoMensagem` do web: o texto numa linha, com a menção como `@Nome`; senão "Imagem", "Áudio" ou "Arquivo");
  - `agrupar_por_conversa` (na ordem em que cada conversa aparece primeiro, com o `Conversa::titulo`; fora da lista da conta, "Conversa #id");
  - `data_hora_curta` (`dd/mm/aa hh:mm`, o `formatarDataHoraCurta` do web).
- **A tela** (`app/forms/pesquisa/pesquisa.json`, `frmPesquisa`, novo, declarado no `.aylisproj` logo depois do `frmConversas`; `app/rust/src/forms/pesquisa/pesquisa.rs`; `app/rust/src/telas/pesquisa/`):
  - **o botão:** o `btnPesquisarTodos` (ícone `fluent:options`, dica "Pesquisar em todos os chats", estilo `acao_da_busca`) no `lytBusca` da lista de conversas, entre o campo e o "Novo grupo", como no web. O clique embute o `frmPesquisa` no `pnlLista` da janela principal e esconde a lista de conversas por baixo;
  - **o termo inicial:** o que está no "Pesquisar..." vai ao campo `edtPesquisaTodos` ("Pesquisar em todos os chats...") e já pesquisa;
  - **pesquisar:** o Enter no campo; uma pesquisa nova passa na frente da anterior (a resposta velha não entra). "Pesquisando...", "Nenhum resultado encontrado." e a falha (com "Tentar de novo") no painel de estado;
  - **a lista:** a `lstResultados`, com o título de cada conversa (no `separador_data`, com a contagem num `Badge` logo depois do título) e os resultados (quem mandou, o dia e a hora à direita, o trecho);
  - **o texto é texto (W1):** o trecho vai num `Label` sem `markup` e com o `highlight` do Aylis, que desenha o texto como veio (nem o `&` do atalho some); os outros rótulos dobram o `&`;
  - **ir para a mensagem:** o clique (ou o Enter, ou o Espaço) num resultado abre a conversa dele pela lista da conta e vai à mensagem destacada (`telas::chat::salto::abrir_na_mensagem`, da 7.8), também em outra conversa. A pesquisa fica aberta, como no web (dá para ir a outro resultado); a conversa fora da lista da conta não abre (vai ao registro, como na citação);
  - **cancelar:** o × (`btnCancelarPesquisa`) e o Esc no campo fecham; a lista volta com o "Pesquisar..." limpo (o `@close` do web) e o foco nele. O fim da sessão também fecha (`telas::principal::ligacao::fechar_a_lista`).
- **`app/themes/conversa-claro.json`:** o `Badge.resultados_da_pesquisa` (logo depois do `Badge.bot`).
- **`app/locales/pt-BR.json`:** 5 textos novos ("A pesquisa não abriu.", "Nenhum resultado encontrado.", "Pesquisando...", "Pesquisar em todos os chats", "Pesquisar em todos os chats...").
- **`app/assets/icons/fluent.txt`:** os ícones `options`, `dismiss` e `search`.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-110.

## Como foi verificado
**Sem build** (rajada 1: ninguém compila; o agente do build compila, roda os testes e tira as fotos). Só o `rustfmt` nos arquivos novos e mexidos, e o `JSON.parse` nos JSON. Os testes escritos:
- **`crates/conversa-modelo/src/pesquisa.rs` (11):** o termo em branco; as palavras de 3 letras sem acento, sem repetir, da mais comprida; o destaque sem maiúsculas nem acentos no lugar certo (com emoji antes); cada palavra longe da outra; sem palavra de 3 letras; o HTML da mensagem como texto nas partes e no trecho; o trecho perto da palavra achada sem cortar palavra; o termo do destaque do rótulo; o resumo (texto, imagem, gravação, arquivo); os grupos na ordem e o "Conversa #id"; a data e a hora curtas no fuso.
- **`app/rust/src/telas/pesquisa/mod.rs` (1):** as linhas com o título, a contagem, a data, o destaque e o trecho do HTML como foi escrito; o `sizes`.
- **`crates/conversa-dados/tests/pesquisa.rs` (novo, 3):** o termo vai aparado com a `conversa` 0 e volta na ordem do servidor, sem a do id ≤ 0, sem gravar no banco; o termo em branco não vai; o 400 volta com o texto do servidor.
- **`app/rust/tests/pesquisa_em_todos_os_chats.rs` (novo, 4 sem janela e as fotos):**
  - `o_botao_abre_a_pesquisa_com_o_termo_da_lista_e_mostra_os_grupos`: o termo da lista aparado, o campo, a lista escondida, os grupos `[Projeto 2]` e `[Bruno Lima 1]`, um pedido só com `texto` e `conversa=0`;
  - `pesquisar_um_termo_numa_mensagem_com_img_onerror_mostra_o_texto_literal` (a linha **Teste:** da 8.5): o termo em branco não vai; pelo Enter, o rótulo tem `<img src=x onerror=alert(1)> reunião & café` como foi escrito, sem `markup`, com o destaque `onerror`;
  - `o_clique_num_resultado_abre_a_conversa_dele_na_mensagem_e_a_pesquisa_fica`: o clique abre a 44 e pede a mensagem 12 (`mensagemreferencia`), a pesquisa fica; o Enter em outra linha abre a 42;
  - `sem_resultado_o_painel_de_estado_e_o_x_devolve_a_lista_com_a_busca_limpa`;
  - `fotos_da_pesquisa` (ignorado): `target/fotos/pesquisa-em-todos-os-chats.png`, `-html.png` e `-vazia.png`.
- Provocações: não feitas (rajada sem build).

## Decisões
- **No lugar da lista, não numa janela:** como o web (o `absolute inset-0` sobre a barra). A lista de conversas fica escondida por baixo (o `visible` do form), sem sair: o estado dela (a busca, a rolagem) volta igual.
- **A pesquisa fica aberta depois do clique**, como o web no computador (o `abrirMensagemPesquisa` não fecha a `PesquisaAvancada`); o K, no celular, troca de tela.
- **O destaque de um termo só (IR-110):** o `highlight` do `Label` marca uma frase. O contorno leva a palavra mais comprida da pesquisa que aparece no trecho; sem palavra de 3 letras, a pesquisa inteira (o `destacarTermo` antigo do web). O `markup` foi descartado: não tem fundo e interpreta os `<...>` do texto. As partes do web estão prontas em `partes_destacadas`.
- **O trecho a partir de perto da palavra** (o K), não o começo da mensagem (o web corta só no fim): na lista de 290 px, a palavra no meio de uma mensagem comprida sumiria.
- **Sem S nova:** o limite de 100 sem paginação é o comportamento documentado (§10.11) e o web também não avisa. O S78 reservado não foi usado.

## Para o agente do build
- **Gerar o código:** o form novo `frmPesquisa` (`app/forms/pesquisa/pesquisa.json`) e o botão `btnPesquisarTodos` no `frmConversas`; o gerador cria o `FrmPesquisa`, o `FrmPesquisaComponents`, o `#[path]` do `src/forms/pesquisa/pesquisa.rs` e liga os handlers `btnCancelarPesquisa_click`, `edtPesquisaTodos_key_down`, `lstResultados_bind` e `btnPesquisarTodos_click`.
- **APIs de que não tenho certeza:**
  - `Badge::set_width` e `Badge::set_text` (o gerado tem os dois); o `Badge` com o `margins` [6, 6, 0, 6] dentro do `pnlGrupoResultado` de 28 px;
  - `Label::set_highlight`/`highlight`/`set_markup`/`markup` (gerados);
  - `VirtualList::item_extent` (f32) e `VirtualList::part`, como a pasta aberta;
  - o `Form::set_visible(false)` do `frmConversas` embutido (o foco no `edtBusca` escondido cai pelo `drop_hidden_focus`);
  - `conversa_modelo::lista::normalizar_busca` chamada com um `&str` de `char::encode_utf8`.
- **Os ícones:** o `options`, o `dismiss` e o `search` (o do painel vazio, que só o código usa) entraram à mão no `app/assets/icons/fluent.txt`, copiados do `resources/icons/fluent.txt` da `aylis-conversa`; conferir que o gerador os mantém.
- **Testes a rodar:** `cargo test -p conversa-modelo pesquisa`, `cargo test -p conversa-dados --test pesquisa`, `cargo test -p conversa --lib telas::pesquisa` e `cargo test -p conversa --test pesquisa_em_todos_os_chats`.
- **Fotos:** `cargo test -p conversa --test pesquisa_em_todos_os_chats fotos -- --ignored` (três fotos). Olhar: o título do grupo e a pílula logo depois dele; o fundo do destaque no trecho (a cor `highlight` do tema não existe: vale a `warning` a 35%); a hora à direita sem cortar (92 px).
- **Possível choque:** a 8.6 (pesquisa na conversa) também precisa da rota `GET /pesquisar`; se outro agente pôs a mesma `pesquisar` no `api.rs` ou no `MensagensRepositorio`, fica uma só (a daqui recebe a `conversa`).

## Pendências
- IR-110 (o destaque de vários termos no `Label`).
- Provocações (rajada sem build).

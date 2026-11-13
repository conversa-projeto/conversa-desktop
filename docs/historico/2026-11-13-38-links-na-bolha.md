# 2026-11-13 · 38 · Etapa 3.16: os *links* na bolha

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.16 (as duas linhas, o Teste e a linha nova dos *links* da oculta revelada); FC-311, MSG-11; MSG-16 (a oculta, 3.6); W1 (texto como texto); IR-41 (nova, doc 09)
- **Branch:** `iron`
- **Commits:** `e980dee` (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
No web, o texto da mensagem se separa em texto comum, menções e *links* (`utils/formatters.ts`):
- o `parseTextSegments` acha as menções `@[Nome](id)` primeiro, e o `parseLinks` procura os *links* só no texto entre elas;
- o *link* é o `https?://[^\s<>"]+|www\.[^\s<>"]+`, sem a pontuação do fim (`removerPontuacaoFinal`: `.`, `,`, `;`, `:`, `!`, `?`, `'` e o `)` que não fecha um `(` do próprio *link*);
- o `formatarUrl` põe o `https://` no que começa por `www.`;
- o `MessageContent.vue` mostra o *link* como `<a target="_blank" rel="noopener noreferrer">`, na cor primária (sublinhado ao passar o mouse; na bolha da própria mensagem, sempre sublinhado).

O Kotlin faz o mesmo (`core/model` `Chat.kt`: `separarLinks`, `separarTexto`, `SegmentoTexto.Link.destino`). A IR-03 deixou o clique no *link* do `Markdown` no evento `on_link`, com o endereço, e o da menção no `on_span_click` (registro `2026-11-13-17`).

## O que foi feito
- **`crates/conversa-modelo/src/texto.rs`:**
  - `TrechoDeTexto::Link` (o *link* como está no texto);
  - `separar_texto` (W `parseTextSegments`; K `separarTexto`): as menções primeiro, e os *links* só no texto entre elas;
  - `separar_links` (W `parseLinks`; K `separarLinks`), lido à mão, sem `regex`, como o resto do arquivo: o começo (`https://`, `http://` ou `www.`) em qualquer lugar do texto, pelo menos um caractere depois dele, e o fim no `\s` do JavaScript (os espaços do Unicode e o U+FEFF), no `<`, no `>` ou nas aspas duplas;
  - a pontuação do fim sai como no web (`sem_a_pontuacao_do_fim`), e a busca do próximo segue logo depois do *link*;
  - `destino_do_link` (W `formatarUrl`): o `www.` ganha o `https://`;
  - `abre_no_navegador`: só `http://` e `https://` (sem diferença de maiúsculas, com algo depois do esquema).
- **`app/rust/src/telas/chat/mod.rs`:**
  - `Trecho::Link { texto, destino }` na linha da bolha (o `linhas_da_bolha` usa o `separar_texto`);
  - no `markdown_da_bolha`, o *link* vira `[texto](<destino>)`, os dois escapados. O destino entre `<` e `>` aceita qualquer caractere que o *link* pode ter (ele não tem `<`, `>` nem quebra; o caractere de controle também passa), e o `\&` não deixa o `&amp;` virar `&`.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - `abrir_o_link`: o `on_link` com um endereço que o `abre_no_navegador` aceita vai ao `AppLink::open_url` (o navegador padrão); o resto fica sem efeito;
  - o endereço é conteúdo de mensagem: o registro diz só que não abriu, sem o endereço (o erro do `AppLink` traz o endereço e fica de fora);
  - a medida da largura da bolha mede o *link* na fonte do corpo (o `Markdown` só muda a cor e sublinha).
- **`app/forms/chat/chat.json`:** o `on_link` do `mdTextoOutro` e do `mdTextoPropria`, com os handlers `mdTextoOutro_link` e `mdTextoPropria_link` (`app/rust/src/forms/chat/chat.rs`). O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`.
- **A oculta revelada (3.6) com *links*** (W `BolhaExcluida.vue`: o clique num controle de dentro, o `CONTROLES`, não oculta):
  - o texto revelado (`mdReveladaOutro`, `mdReveladaPropria`) passou a receber o mouse (saiu o `hit_test: false` do form);
  - no `ligacao.rs`, cada preenchimento da oculta liga ao texto revelado o `on_link` (abre pelo `abrir_o_link` e marca que o clique foi no *link*) e o `on_click` (oculta, a não ser que o clique tenha sido no *link*);
  - o `on_link` chega antes do `on_click` do mesmo clique: o `Markdown` dispara o `on_link` no `pointer_up` dele, e o `Ui::pointer_up` chama depois o `click` do alvo; os dois vão para a fila de eventos, nessa ordem;
  - o botão que desce (`on_pointer_down`) zera a marca: um `on_link` sem o clique depois (o toque longo) não a deixa presa.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-41 (o cursor do `Markdown` fora do *link*); o título passou a IR-01…IR-41.
- **`app/rust/tests/mensagens_do_chat.rs`:** os dois testes novos, a foto e o serviço de *links* falso (abaixo).
- O visual é o do `Markdown` com o tema: a cor do *link* é a `primary` do tema, que no projeto é a `primaria` (`#007DFF`), a mesma do web e da tabela do Markdown do `docs/design/cores.md`. Nenhum estilo novo.

## Como foi verificado
- **`conversa-modelo`, 4 testes novos** (15 no `texto`):
  - `os_links_do_web`: os do `parseLinks` e do `formatarUrl` do web (`tests/unit/formatters.test.ts`);
  - `os_links_do_kotlin_e_as_mencoes`: os do `ChatTest.kt`, o do `parseTextSegments` do web e a menção no meio de um endereço;
  - `o_comeco_e_o_fim_do_link`: sem nada depois do começo, outros esquemas, `HTTPS://` em maiúsculas (o regex do web não pega), o começo no meio da palavra, cada caractere que termina o *link*, o Unicode que fica nele, a pontuação do fim uma de cada vez e dois *links* seguidos;
  - `so_http_e_https_abrem_no_navegador`: `javascript:` (também com maiúsculas), `file:`, `mention:`, `mailto:`, `data:`, `vbscript:`, `www.` sem o esquema, o esquema sozinho e o espaço antes não abrem; o destino que a bolha monta sempre abre.
- **`app/rust/src/telas/chat/mod.rs`:**
  - `o_link_vira_trecho_da_bolha_e_link_do_markdown`, novo: os trechos e o Markdown exato;
  - o teste W1 (`o_texto_da_mensagem_aparece_como_foi_escrito_nunca_como_html_nem_formatacao`) passou a aceitar os *links*, mas só os da regra: lê o Markdown da bolha com o leitor do `Markdown` do Aylis e confere os destinos, na ordem e exatos, e que todos são menção ou abrem no navegador. Casos novos: o `javascript:` solto, entre `<` e `>` e como *link* do Markdown (nenhum vira *link*); o endereço com `_`, `(`, `*`, `~`, `` ` ``, `[`, `]`, `\` e `&amp;`; os parênteses; o recuo; a menção colada no endereço; o caractere de controle.
- **`app/rust/tests/mensagens_do_chat.rs`, `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https`, novo** (com a tela, sem janela, com o servidor e o socket falsos; o serviço de *links* da plataforma trocado por um falso que só anota o endereço, nenhum navegador abre):
  - cada *link* desenhado inteiro, na cor primária e sublinhado, nos dois lados da conversa, e o resto do texto na cor da bolha;
  - o clique em cada um abre o destino (`https://a.com/x_(y)`, `https://www.b.com` e `http://c.com/d`);
  - o clique no `javascript:alert(1)` e no `[abrir](javascript:z)` não abre nada, e o `on_link` com `javascript:`, `file:`, `mention:` ou vazio também não.
- **`app/rust/tests/mensagens_do_chat.rs`, `na_oculta_revelada_o_link_abre_e_nao_oculta`, novo:** as duas ocultas (a de outra pessoa e a própria), cada uma revelada pelo clique. O clique no *link* abre o destino e a bolha continua revelada; um `on_link` sem o clique depois não deixa a marca presa; o clique no texto fora do *link* oculta e não abre nada. O teste da 3.6 (`ocultar_em_outro_lugar_troca_a_bolha_pelo_ws_3_e_o_clique_revela`) passou sem mudança.
- **A foto** (`fotos_dos_links`, ignorado; `target/fotos/chat-links.png`), mandada ao responsável: o *link* dos dois lados, o `www.`, o ponto final fora do *link*, o parêntese da Wikipédia dentro dele, o *link* comprido quebrando na bolha e o `javascript:` como texto.
- **20 provocações pegas** (21 rodadas: a 6 rodou com o teste do modelo e com o do app), cada uma desfeita, com a data atualizada e o hash conferido:
  1. sem o `www.`;
  2. a pontuação do fim nunca sai;
  3. o `)` sempre sai;
  4. o `\s` só ASCII (o da JVM);
  5. o `www.` sem o `https://` (pego pelo teste do app);
  6. qualquer esquema abre (pego pelo teste do modelo e, de novo, pelo do app);
  7. o esquema sozinho abre;
  8. o começo sozinho é *link*;
  9. o `separar_texto` sem os *links* (pego pelo teste da bolha);
  10. o destino sem escapar;
  11. o destino sem o `<` e o `>` (pego pelo caso do caractere de controle);
  12. o destino da bolha igual ao texto;
  13. o `on_link` sem conferir o esquema;
  14. o *link* sem largura na medida da bolha (o *link* quebra e não sai inteiro);
  15. o handler da própria que não abre;
  16. o form sem o `on_link` da própria;
  17. o clique no *link* da oculta revelada que também oculta;
  18. o texto revelado da própria sem o mouse;
  19. o clique no texto revelado que não oculta;
  20. a marca que não zera no botão que desce.
- **`ferramentas/verificar.ps1`:** tudo certo (196 s): 744 testes passaram (eram 737; 4 do modelo, 1 da bolha e 2 da tela), nenhum falhou, 9 ignorados (as fotos, a dos *links* nova) e os 3 `adiado` de sempre; formatação, *clippy*, a checagem de produção e o `cargo deny` sem nada.

## Decisões
- **A cor do *link*: a `primaria`, como o web** (o `text-primary-500` da bolha de outra pessoa) e a tabela do Markdown do `cores.md`. O Kotlin usa o papel `Link` (`#0000EE`) na bolha; o web vem primeiro.
- **Diferenças do web:**
  - o *link* fica sempre sublinhado (no web, o da bolha de outra pessoa só ao passar o mouse): o `Markdown` do Aylis não tem o estado do mouse por trecho;
  - na própria mensagem, a cor é a mesma da de outra pessoa (o web usa o `text-enviada-destaque`, feito para a bolha azul-escura dele; aqui a bolha própria é a `bolha_propria`, clara, como no Kotlin);
  - sobre o texto revelado da oculta, o cursor é o do `Markdown`: a mão só no *link*, a seta no resto. No web, e aqui antes da 3.16, a bolha inteira tem o cursor de clique (`"cursor": "pointer"` no form). O `Markdown` escolhe o cursor sozinho no `pointer_move` (IR-41, nova no doc 09).
- **A oculta revelada no app, sem IR:** o `Markdown` não passa o clique à bolha (o `Ui::pointer_up` chama o `click` só do alvo), então o texto revelado ganhou o próprio `on_click`, que faz o mesmo que o da bolha. A marca do *link* separa os dois cliques.
- **`abre_no_navegador` no `conversa-modelo` e conferido no `on_link`:** a bolha só monta *links* `http`/`https`, e a conferência vale para o que chegar por outro caminho.

## Pendências / próximos passos
- **IR-41** (o cursor do `Markdown` fora do *link*), no doc 09, para a Etapa 9.
- **Próximo:** a 3.17 (digitando e gravando).

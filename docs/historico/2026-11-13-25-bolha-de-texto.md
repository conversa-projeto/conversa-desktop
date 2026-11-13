# 2026-11-13 · 25 · Etapa 3.5: a bolha de texto com o `Markdown` (W1)

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.5 (as bolhas no app, o texto nunca como HTML e o teste do `<b>`); FC-303; MSG-07; W1 (doc 08); IR-03
- **Branch:** `iron`
- **Commits:** `e5faa61` (a bolha, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A primeira metade da 3.5 (registro `2026-11-13-24`) trouxe a `classificar_mensagem` no `conversa-modelo`. Faltava o app:
- o texto **selecionável**, com quebra e trechos clicáveis (IR-03);
- o texto da mensagem sempre como texto, **nunca como HTML** (W1);
- o teste de que um `<b>` aparece literal.

A bolha da 3.3 era um `Label` sem seleção. A IR-03 (registro `2026-11-13-17`) preparou o `Markdown` do Aylis para a bolha:
- `auto_size` (a altura pelo texto, sem rolar por dentro);
- `selectable`;
- `spans` com o `on_span_click`, para as menções.

## O que foi feito
- **`crates/conversa-modelo/src/texto.rs`:** `TrechoDeTexto` e `separar_mencoes`, a parte das menções do `parseLinks` do web (os *links* chegam com a 3.16).
  - A leitura é a mesma do `trocar_mencoes` das prévias, agora num percurso só (`percorrer_mencoes`).
  - O resultado é o do regex do web: em `@[@[Ana](7)`, o nome é `@[Ana`.
  - Um id que não cabe num `i64` não é menção.
- **`app/rust/src/telas/chat/mod.rs`:**
  - `Trecho`: o texto, a menção ou o marcador.
  - `linhas_da_bolha`: cada parte (2.6, 3.4) começa numa linha, e o texto quebra onde a mensagem quebra (`\r\n` e `\r` inclusive).
  - `markdown_da_bolha`, o texto do `Markdown`:
    - cada caractere de pontuação ASCII vai com a barra (`\<`, `\*`, `\#`, `\[`, `\&`…). O CommonMark aceita a barra antes de qualquer um, e assim nada vira HTML, formatação, título, lista, citação, tabela, código, entidade ou *link*;
    - a menção vira `[@Nome](mention:id)`, o trecho do `spans`;
    - o marcador vai em itálico, como no Kotlin;
    - cada linha termina com a quebra forçada (`\` no fim);
    - o recuo (espaço; tab = 4) e a linha vazia viram o espaço que não quebra (U+00A0). Sem ele, o Markdown tiraria o recuo e partiria o parágrafo.
- **`app/forms/chat/chat.json`:** os dois rótulos da bolha (`lblTextoOutro`, `lblTextoPropria`) viraram `Markdown` (`mdTextoOutro`, `mdTextoPropria`):
  - `auto_size`, `padding` 0, `selectable` e `spans: "mention"`;
  - `tab_stop` desligado: o clique dá o foco para o Ctrl+C, mas o Tab não para em cada bolha;
  - a cor de texto de cada lado.
- **O código gerado:** `aylis-tool generate`, com `app/code-sync.json` e `app/rust/generated/*`. O gerador pôs a *feature* `markdown` do `aylis` no `app/rust/Cargo.toml` (o `aylis-markdown` traz só o `pulldown-cmark`, MIT). Depois, `cargo fmt -p conversa`.
- **`app/rust/src/telas/chat/ligacao.rs`:** o `preencher_a_bolha` põe o Markdown na bolha. A largura continua calculada aqui (o `Markdown` não tem largura automática), agora trecho a trecho:
  - na fonte do corpo, como o `Markdown` mede (`fonte_do_markdown`): a fonte resolvida, no tamanho próprio ou no `default` do tema, na escala de texto;
  - a menção em seminegrito;
  - o marcador em itálico.

## Como foi verificado
- **`conversa-modelo`:** `separa_o_texto_e_as_mencoes` (68 testes).
- **`telas::chat`:**
  - `as_linhas_da_bolha_quebram_onde_a_mensagem_quebra_com_as_mencoes`;
  - `o_markdown_da_bolha_escapa_a_pontuacao_e_monta_mencao_marcador_e_quebras`;
  - `o_texto_da_mensagem_aparece_como_foi_escrito_nunca_como_html_nem_formatacao` (W1). 13 textos maldosos passam pelo próprio leitor do `Markdown` do Aylis (`aylis::markdown::parse`):
    - HTML com `<script>` e `<img onerror>`;
    - negrito, itálico, riscado e código;
    - títulos `#` e sublinhados, listas, tarefas e citações;
    - tabela, cercas de código, recuo de 4 espaços e tab;
    - *links*, imagens, autolink e referência;
    - entidades e barras;
    - linhas vazias e `***`, menções com HTML no nome, espaços no fim da linha.
  - Cada um dá **um parágrafo só**, sem formatação, sem imagem e só com os *links* `mention:`, com o texto de cada linha como foi escrito.
- **`app/rust/tests/mensagens_do_chat.rs`:**
  - novo, `as_bolhas_mostram_o_texto_como_foi_escrito`: três mensagens fixas no servidor falso, desenhadas com o texto nativo.
    - O `<b>negrito?</b>`, o `**não**`, o `#` e o recuo saem literais e sem formatação.
    - A menção sai como `@Maria…` em seminegrito, e o marcador "Imagem" em itálico, com a legenda normal.
    - A bolha de uma linha (a menção de nome comprido) não quebra: tem metade da altura da de duas.
  - No teste da rolagem, **a roda sobre o texto de uma bolha rola a lista**. Com o `auto_size`, o `Markdown` não rola por dentro e não fica com a roda.
  - Os dois testes da 3.3 continuam passando, com a bolha lida pelo `Markdown`.
- **5 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - sem escapar a pontuação;
  - sem a quebra forçada;
  - o marcador sem itálico;
  - o recuo sem o espaço fixo;
  - a menção medida sem o seminegrito.
  
  A última passou na primeira rodada: com "@Bruno Lima", o seminegrito dá só ~2 px a mais na Inter, dentro da folga da largura. A mensagem do teste passou a ter um nome comprido, e a provocação foi pega.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (179 s), junto com a classificação (registro `2026-11-13-24`).
  - Passaram 679 testes, 12 a mais que os 667 da 3.4, e ficaram 5 ignorados (os do servidor de desenvolvimento).
  - O `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok". O `Cargo.lock` ganhou o `pulldown-cmark`.

## Decisões
- **O texto escapado num `Markdown`, e não um leitor só de texto:**
  - é o mesmo controle que vai desenhar o Markdown renderizado (7.14) e os *links* (3.16);
  - escapar toda a pontuação ASCII é simples e fechado: o teste lê o resultado com o mesmo leitor do controle.
- **O marcador em itálico**, como o Kotlin: na bolha, ele não se confunde com o texto da pessoa.
- **A menção com o visual padrão do `Markdown`** (a cor do link, seminegrito, fundo leve). O visual do web (`MencaoLink.vue`), o cartão e o clique, que abre a direta, ficam para a 7.11. Na bolha própria, o web usa a cor do texto dela com 20% de fundo; aqui isso pede um estilo `Markdown.<variante>.mention` no tema e uma cor nova na paleta.
- **A classificação no app chega com cada bolha:** hoje todas as mensagens usam a bolha de texto. A da oculta vem na 3.6, a da chamada na 3.7, a dos emojis na 3.20, a da postagem na 3.18, e a do código e a do Markdown na 7.14.
- **`tab_stop` desligado:** o web não para nas bolhas com o Tab.

## Pendências / próximos passos
- **7.10 (Copiar):** o recuo copiado sai com o espaço que não quebra (U+00A0), e não com o espaço comum.
- **7.11:** o visual da menção (o da bolha própria inclusive) e o `on_span_click`.
- O `aylis-tool` instalado ainda não conhece o `selectable` e o `spans`: o acesso tipado gerado não tem esses dois. O form os tem, e o Aylis da worktree os lê. Nada a fazer enquanto o app não precisar mudá-los pelo código.
- Próximo: 3.6, a mensagem oculta.

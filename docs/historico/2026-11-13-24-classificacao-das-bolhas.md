# 2026-11-13 · 24 · Etapa 3.5: classificação das bolhas (o modelo)

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.5 (a classificação e os testes portados), 3.20 (a detecção dos emojis); FC-303, FC-313; MSG-07, MSG-14
- **Branch:** `iron`
- **Commits:** `0185713` (a classificação, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A 3.5 pede a `classificar_mensagem` no `conversa-modelo`, com a prioridade do web (W `utils/classificarMensagem.ts`; K `core/model` `Chat.kt` + `ChatTest.kt`), e as bolhas no app. Este registro é a primeira metade: a regra pura e os testes. As bolhas vêm no próximo bloco.

A classificação usa a detecção das mensagens só de emojis, que o `TODO.md` deixava para a 3.20. Ela entra agora, porque sem ela a ordem da classificação não fecha.

## O que foi feito
- **`crates/conversa-modelo/src/chat.rs` (novo; `pub mod chat` no `lib.rs`):**
  - `TipoExibicao`: `Oculta`, `Chamada`, `Postagem`, `Imagem`, `Enquete`, `Figurinha`, `Localizacao`, `Codigo`, `Emoji`, `ComReferencia`, `TextoCurto` e `Padrao`.
  - `classificar_mensagem`, na ordem do web:
    - a oculta;
    - a chamada (o tipo 6 sozinho);
    - a postagem, com qualquer conteúdo;
    - a imagem sozinha e sem citação;
    - a votação sozinha, **mesmo com citação**;
    - a figurinha e a localização sozinhas e sem citação. A localização é do web; o Kotlin não a separa;
    - o código: um texto sozinho, sem citação, só com blocos de código (os espaços em volta não contam), pelo `tem_bloco_de_codigo` e o `separar_blocos_de_codigo` do `texto.rs`;
    - os emojis: o mesmo texto, só com emojis;
    - a citação: só quando a citada existe (`referencia.mensagem`), como o `obterReferenciaPrincipal` do web;
    - o texto curto: sem quebra de linha e até `LIMITE_TEXTO_CURTO` (60);
    - o padrão.
  - O limite de 60 conta **unidades UTF-16** (`encode_utf16`), o `length` do JavaScript. Um caractere fora do plano básico, como o 𝔸, vale 2, igual ao web e ao Kotlin.
  - `eh_so_emoji`, a regra do web (`isMensagemSoEmoji`, em `formatters.ts`):
    - o texto aparado não pode ser vazio;
    - cada caractere é um pictograma (`Extended_Pictographic`) ou um emoji de apresentação (`Emoji_Presentation`), o U+FE0F, o ZWJ, um tom de pele ou um espaço;
    - e há ao menos um emoji.
  - As propriedades vêm do `icu_properties` (o `CodePointSetData`), que o `lista.rs` já usava. O Kotlin usa faixas de *code points* porque o regex do Android não aceita essas propriedades.

## Como foi verificado
- **`cargo test -p conversa-modelo`:** 67 testes, 7 deles novos em `chat::testes`, portados do `ChatTest.kt`, mais os casos do web que o Kotlin não tem:
  - `oculta_vem_antes_de_qualquer_outro_tipo`;
  - `chamada_imagem_figurinha_enquete_e_localizacao`;
  - `com_referencia_…_viram_citacao_mas_enquete_nao`, com a citada que não existe mais dando o padrão;
  - `postagem_vem_depois_de_oculta_e_chamada_…`;
  - `codigo_sozinho_e_codigo_com_texto_em_volta`;
  - `so_emojis`:
    - são emojis: 👍🏽, a família com ZWJ, ❤️ e 🇧🇷;
    - não são: "oi 😀", "123", só espaços, "#", 1️⃣ e só FE0F com ZWJ;
    - com citação, não é a bolha grande;
  - `texto_curto_ate_60_61_…`: 60 e 61; a quebra de linha; a imagem com legenda; 𝔸 ×30 e ×31; sem conteúdo; o tipo desconhecido.
- **3 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - contar por `chars()` em vez de UTF-16;
  - a votação com citação deixar de ser votação;
  - `eh_so_emoji` sem exigir um emoji. Ela passou na primeira rodada; o caso "só FE0F com ZWJ" entrou e a pegou.
- **`cargo clippy -p conversa-modelo --all-targets -- -D warnings`** e **`cargo fmt --check`** limpos.

## Decisões
- **A `Localizacao` como tipo próprio, como o web:** o web é a primeira referência. A bolha dela fica com o marcador "Localização" até o mapa (Etapa 8).
- **A detecção dos emojis pelas propriedades do Unicode, e não pelas faixas do Kotlin:** o resultado é o do web, e as tabelas acompanham a versão do ICU.
- **A detecção entra com a 3.5:** a 3.20 fica só com a bolha grande, sem fundo.

## Pendências / próximos passos
- O próximo bloco da 3.5 é o app: a bolha com o `Markdown` da IR-03, texto selecionável e o texto sempre como texto (W1), com o teste do `<b>` literal.

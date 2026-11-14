# 2026-11-13 · 42 · Etapa 3.20: a bolha só de emojis

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.20 (a bolha); FC-313; MSG-14; IR-45 (nova)
- **Branch:** `iron`
- **Commits:** `c0e8e2e`

## Contexto
A detecção da mensagem só de emojis veio com a 3.5 (`0185713`): o `conversa_modelo::chat::eh_so_emoji`, com a regra do web pelas propriedades do Unicode, e o `TipoExibicao::Emoji` do `classificar_mensagem`. Faltava a bolha. Até aqui, a mensagem só de emojis aparecia na bolha de texto.

O web (`BolhaEmoji.vue`) mostra o texto grande (`text-4xl`, 36 px, `leading-tight`), sem o fundo da bolha. A hora vai embaixo, numa pílula da cor da bolha do lado (o `MensagemStatus` com a variante `emoji`: `rounded-full px-2 py-0.5`, `bg-recebida` ou o degradê da enviada). Tudo fica do lado de quem mandou. O status da minha fica fora da bolha, como nas outras. O Kotlin (`BolhaEmoji`, no `Bolhas.kt`) faz o mesmo com 40 sp e a hora sem a pílula. Aqui segue o web.

## O que foi feito
- **`app/forms/chat/chat.json`:** as duas bolhas novas na linha da lista, uma de cada lado, como as outras:
  - o `pnlEmojiOutro`, logo depois da bolha de texto do outro, no `pnlMensagem`;
  - o `pnlEmojiPropria`, logo depois da minha, no `lytLinhaPropria`, que tem a coluna do status.
  - Cada uma é um `Panel` sem fundo (`transparent`) com:
    - o texto num `Label` de 36, com a linha de 1,25 vez o tamanho (o `leading-tight`), na família "Segoe UI Emoji" (o contorno da IR-45, nas decisões), que quebra na largura máxima da bolha;
    - a pílula da hora (`pnlHoraEmoji*`), de 18 de altura, com o raio 9 e o fundo da bolha do lado (`bolha_outro`, `bolha_propria`);
    - a hora em 11, em `hora_bolha`, como nas outras bolhas. A pílula fica do lado de quem mandou.
  - Sem cor nova.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - o `preencher_a_bolha` mostra a de emojis quando o `classificar_mensagem` diz `Emoji`, e a bolha de texto nos outros textos. A bolha à mostra sai do tipo (chamada, oculta, emojis ou texto) e do lado;
  - o `bolhas_da_linha`: a lista dos oito modelos de bolha, num lugar só. Antes, o `preencher_a_bolha` e o cartão da postagem tinham cada um a sua. Agora a bolha mostra só a sua, e o cartão esconde todas, inclusive as novas (a linha da lista é reaproveitada);
  - o `preencher_o_emoji` põe o texto e a hora. A pílula fica na largura da hora, e a bolha na largura do texto, até a máxima. Um emoji em 36 tem uns 48 de largura, e a pílula da hora uns 45: a bolha mais estreita já leva a pílula.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-45 (o cabeçalho, a linha da tabela, a seção e a lista da etapa 9).
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`.

## Como foi verificado
- **`app/rust/tests/emojis_no_chat.rs` (novo):** a direta com quatro mensagens: "😀👍" do Bruno, "❤️" minha, "Oi 😀" do Bruno e "🇧🇷🎉🎉" minha.
  - **`a_mensagem_so_de_emojis_fica_grande_sem_fundo_e_com_a_hora_na_pilula`:**
    - a do Bruno mostra só a bolha de emojis, do lado esquerdo;
    - o texto fica numa linha de 45 (36 × 1,25), desenhado na "Segoe UI Emoji" em 36, e o ❤️ também;
    - a hora (`hh:mm`) fica embaixo, numa pílula à esquerda, justa na hora medida (mais os 8 + 8 dos lados);
    - a bolha é estreita e leva a pílula inteira;
    - nenhum fundo é pintado no lugar da bolha, e um é pintado no lugar da pílula (o desenho gravado pelo `RecordingCanvas`);
    - a minha fica do lado direito, com a pílula à direita, a bolha do tamanho da pílula pelo menos, e o ícone do status à direita da bolha;
    - o "Oi 😀" fica na bolha de texto;
    - a bandeira com o emoji repetido também é de emojis.
  - **`fotos_dos_emojis`** (ignorado; roda com `--ignored`): a foto `target/fotos/chat-emojis.png`.
- **As fotos:** a primeira mostrou o ❤️ preto (a IR-45); a segunda, com a família de emoji, o coração vermelho. O 🇧🇷 sai como "BR", como no Chrome do Windows. A foto foi mandada ao responsável.
- **Os testes do app:** todos passaram.
  - Na primeira volta depois da mudança das bolhas, o `as_bolhas_mostram_o_texto_como_foi_escrito` (`mensagens_do_chat.rs`, a conferência da altura de uma linha e de duas) falhou uma vez.
  - Depois passou 5 vezes sozinho e 2 vezes com os outros. Ele mede o texto de bolhas que não mudaram, e a mudança só trocou a bolha à mostra; ficou como intermitente.
- **Provocações: 13, e 12 pegas** (cada arquivo restaurado e o hash conferido no fim). As pegas:
  - a só de emojis na bolha de texto;
  - a bolha do outro fora da lista das bolhas (nem compila: a lista tem 8);
  - a bolha com fundo;
  - a pílula sem fundo;
  - a pílula na largura do form;
  - a bolha na largura da pílula;
  - sem a fonte de emoji;
  - o texto no tamanho comum;
  - sem a altura de linha do web;
  - a pílula da minha à esquerda;
  - sem a hora;
  - sem o texto.
  - Passou uma: a bolha na largura do texto, sem o maior entre ele e a pílula. O emoji é sempre mais largo que a pílula, e o maior saiu.
- **`ferramentas/verificar.ps1`:** duas rodadas no código final.
  - Nas duas, a formatação, o clippy e a produção sem `unwrap` passaram.
  - Na 1ª, os testes pararam num teste de dados que este bloco não toca: o `focar_a_janela_recarrega_a_lista_mas_nao_duas_vezes_seguidas` (`conversa-dados`, `tempo_real_da_lista.rs`). Ele estourou o prazo de 5 s esperando a lista; sozinho, passou 5 vezes seguidas.
  - A 2ª foi cortada na etapa dos testes (a sessão caiu). Os testes do workspace rodam de novo depois do commit, e o resultado vai no commit das marcas.
- **`cargo test --workspace` depois do commit:** 773 passaram (eram 772), 13 ignorados (eram 12, o das fotos), nenhum falhou.
  - Antes, o link de dois exemplos (`lista_de_conversas`, `toast_de_teste`) parou no `LNK1285` (o `.pdb` corrompido, deixado pelo link cortado com a sessão). Os `.pdb` dos exemplos foram apagados e refeitos pelo link, como o `LNK1201` das armadilhas do `CLAUDE.md`.

## Decisões
- **O texto num `Label`, e não no `Markdown` das outras bolhas:** só emojis não têm formatação nem *link*. Copiar o texto vem pelo menu (7.10).
- **A pílula da hora com o fundo cheio da bolha do lado:** o web usa o degradê da enviada. Aqui as bolhas não têm degradê. É a mesma cor de fundo da bolha minha.
- **A família "Segoe UI Emoji" no texto da bolha (contorno da IR-45):** na primeira foto, o ❤️ saiu preto. Ele é o U+2764 seguido do FE0F, que pede a forma colorida. O Direct2D do Aylis deixa a troca de fonte com o DirectWrite, que escolhe pelo caractere e não olha o FE0F: o coração vinha da fonte de símbolos. Com a família da fonte de emoji do Windows no `Label`, ele sai vermelho (a segunda foto). No Linux e no macOS, sem essa fonte, vale a troca de fonte do sistema. O texto das outras bolhas (o "Oi ❤️") continua com o coração preto até a IR-45.
- **A bandeira sai como letras no Windows:** o 🇧🇷 aparece como "BR", porque a "Segoe UI Emoji" não tem bandeiras. O Chrome e o Edge no Windows mostram igual. Não é falha do app.

## Pendências / próximos passos
- **O `as_bolhas_mostram_o_texto_como_foi_escrito` intermitente:** se falhar de novo, guardar a mensagem (as duas alturas) e procurar a causa.
- **IR-45:** o FE0F escolher a fonte de emoji no `aylis-d2d`. Feito isso, a família sai da bolha de emojis, e o ❤️ do texto das outras bolhas fica colorido.
- **Próximo:** a 3.21 (as pastas de mensagens).

## App legado (remendos opcionais)
_(nada)_

# 2026-11-13 · 31 · O campo de mensagem e a bolha que falhou (tela)

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.9 (a bolha que falhou e o motivo da recusa; o campo de mensagem); FC-307, ENV-01; IR-06 (o `Memo` com `auto_size`, `max_height` e `submit_on_enter`, registro `2026-11-13-19`)
- **Branch:** `iron`
- **Commits:** (preencher) (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A segunda parte da 3.9, a tela. A primeira (registro `2026-11-13-30`) deixou no núcleo a otimista, a fila e o `PUT /mensagem`. Faltavam:
- o campo para escrever e mandar;
- a bolha da minha que não foi: "Não enviada", com "Reenviar" e "Apagar";
- o motivo do 403 acima do campo.

Referências:
- o web: `components/MessageInput.vue` (o campo, o botão de enviar dentro dele, o `erro` acima) e `composables/useScrollManager.ts` (a lista vai até a minha);
- o Kotlin: `feature/chat` `CampoMensagem.kt` e `Bolhas.kt` (o "Não enviada" com os dois `TextButton` na cor de erro, embaixo da bolha).

Tudo o que se vê está no form (`app/forms/chat/chat.json`) e no tema (`app/themes/conversa-claro.json`). O código só decide o que aparece e manda.

## O que foi feito

### O form (`app/forms/chat/chat.json`)
- **`pnlCampo`**, embaixo da lista, com `auto_size` (cresce com o campo), no `fundo`:
  - `bnrErroCampo`, a faixa de erro (estilo `danger`, com o "x"), escondida. Mostra o motivo da recusa;
  - `lytBarraCampo`, com o `memMensagem` e o botão por cima dele:
    - `memMensagem`: o `Memo` do Aylis com `placeholder` "Digite uma mensagem", `wrap`, `want_tabs` (o Tab põe 4 espaços), `submit_on_enter` (Enter e Ctrl+Enter mandam, Shift+Enter quebra a linha), `auto_size` com `max_height` 160;
    - `lytEnviar` (`align: contents`, por cima do campo) → `lytColunaEnviar` (40 de largura, à direita) → `btnEnviar`, o círculo de 32 com o ícone `send`, embaixo à direita, como no web. As duas camadas deixam o ponteiro passar (`hit_test: false`, que no `Layout` do Aylis já é o padrão; no form fica escrito, como nas outras camadas), então o clique fora do botão chega ao campo.
- **`lytFalhaPropria`**, na linha da bolha, logo abaixo da minha, escondida: "Não enviada" (`erro`, 12) com "Reenviar" (estilo `pilula`) e "Apagar" (estilo `perigo`).

### O tema (`app/themes/conversa-claro.json`)
- `Memo.campo_mensagem`: a pílula do campo (`superficie`, borda `divisor`, raio 20, a borda `primaria` com o foco). O espaço da direita (44) é do botão, para o texto não passar por baixo dele.
- `Button.enviar`: o círculo `primaria` com o ícone `sobre_primaria`, mais claro no *hover* e no clique.
- Nenhuma cor nova: só nomes da paleta.

### Os textos (`app/locales/pt-BR.json`)
"Digite uma mensagem", "Enviar", "Não enviada", "Reenviar", "Enviar a mensagem de novo", "Apagar", "Apagar a mensagem que não foi enviada" e "Não foi possível enviar a mensagem.".

### O código
- **`telas/chat/mod.rs`, o ViewModel:**
  - `enviar_texto(texto)` põe o texto num canal. Uma tarefa por chat passa ao `EnvioMensagens::enviar_texto`, **na ordem** em que a pessoa mandou; um erro que não seja o vazio vira `EventoDoChat::NaoEnviada(None)`;
  - outra tarefa ouve as `recusas()` do envio e manda as desta conversa como `NaoEnviada(Some(motivo))`;
  - `reenviar(id)` e `apagar(id)` (só com id negativo) chamam o `reenviar`/`descartar` do envio, fora da thread da tela.
- **`telas/chat/ligacao.rs`:**
  - `enviar`: o texto só de espaços não vai. O envio, a limpeza do campo, o botão escondido e a faixa fechada vão para depois do handler (`ui.poster().post`). Mexer no campo dentro do `on_submit` dele adiava o evento (o aviso "evento … adiado"). Uma guarda confere que o campo ainda tem o mesmo texto: o segundo Enter na mesma volta não manda duas vezes;
  - `campo_mudou`: o botão aparece com texto e some sem ele (espaços não contam);
  - `NaoEnviada` mostra a faixa com o motivo do servidor ou "Não foi possível enviar a mensagem.";
  - `preencher_a_falha`: a linha "Não enviada" na minha que falhou, com os cliques ligados ao `reenviar`/`apagar` daquela mensagem;
  - a lista vai até o fim quando a última que chegou é minha, mesmo com a pessoa mais acima (o `eMinha` do web). A regra olha o remetente, não o id negativo: com o servidor rápido, a tela recebe a real direto, sem ver a otimista (achado pelo teste da rolagem, que falhava 2 vezes em 3 com a regra da otimista).
- **`forms/chat/chat.rs`:** os handlers `memMensagem_change`, `memMensagem_submit` e `btnEnviar_click`, que só chamam a ligação.
- **O gerado** (`app/code-sync.json`, `app/rust/generated/`) refeito pelo `aylis-tool generate`.

## Como foi verificado
- **`app/rust/tests/envio_no_chat.rs` (novo)**, com o núcleo de verdade e um servidor falso que aceita, demora ou recusa com 403:
  - `o_enter_envia_a_minha_aparece_antes_da_resposta_e_fica_a_real_uma_vez`:
    - só espaços: sem botão, e o Enter não manda;
    - o Shift+Enter quebra a linha, o campo cresce, e a lista continua acima dele;
    - o Enter limpa o campo, que volta à altura de uma linha;
    - a otimista aparece antes da resposta (`[1, -1]`) e fica a real (`[1, 500]`), com um PUT só, com o texto de duas linhas;
  - `o_botao_manda_e_o_clique_ao_lado_dele_chega_ao_campo`: o clique no campo, ao lado do botão, dá o foco ao campo; o botão fica dentro do campo, embaixo à direita, e manda; dois Enter seguidos mandam uma vez;
  - `a_recusada_mostra_o_motivo_e_a_bolha_oferece_reenviar_e_apagar`: a faixa com o motivo do servidor; "Não enviada" logo abaixo da bolha; o "Reenviar" com o servidor aceitando manda; o envio seguinte fecha a faixa; o "Apagar" tira a mensagem sem PUT;
  - `enviar_com_a_lista_mais_acima_vai_ate_a_minha`: 40 mensagens, a pessoa sobe até o começo, manda, e a lista vai até a minha;
  - `fotos_do_envio` (ignorado), a foto `chat-envio.png`.
  - Os quatro passaram 5 vezes seguidas, sem o aviso "adiado".
- **9 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  1. o form sem o `submit_on_enter` (o Enter não manda);
  2. a camada do botão pegando o clique (`hit_test: true` no `lytEnviar`): o clique ao lado do botão não chega ao campo. A primeira versão desta provocação só tirava o `hit_test: false` e passou, porque esse já é o padrão do `Layout`;
  3. sem a guarda do texto igual (dois Enter mandam duas);
  4. a falha que nunca aparece (sem o "Não enviada" na recusada);
  5. a falha que sempre aparece (a que está saindo ganha o "Não enviada");
  6. a recusa que não chega à tela (sem a faixa);
  7. o botão que aparece só com espaços;
  8. a faixa que fica depois do envio seguinte;
  9. a lista que não vai até a minha.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (143 s).
  - Passaram 706 testes: os 702 da 30 e os 4 novos. Ficaram 7 ignorados: os 6 de antes e o das fotos do envio.
  - Os avisos "adiado" são os 3 de antes, de outros forms.
  - A primeira rodada parou no *clippy* (`let_and_return` num auxiliar do teste), corrigido.
- **As fotos** (`target/fotos/chat-envio.png`, `chat-direta.png`, `chat-grupo.png`) refeitas com o campo e conferidas; mandadas ao responsável.

## Decisões
- **O botão de enviar fica dentro do campo**, embaixo à direita, como no web. O Kotlin põe o botão fora; o desktop segue o web.
- **O relógio da otimista fica com a 3.11** (o status de entrega). Por ora a otimista é a bolha comum, e a que falhou ganha o "Não enviada".
- **A lista rola pelo remetente**, como o web: a minha que chega de outro aparelho também leva ao fim.

## Pendências / próximos passos
- Próximo: a 3.10 (marcar como visualizada).

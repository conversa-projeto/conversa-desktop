# 2026-11-13 · 41 · Etapa 3.19: o teclado do chat

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.19 (as três linhas); FC-320; ENV-12; doc 03 §7.1
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
O doc 03 §7.1 diz o que o web faz com o teclado fora do campo de mensagem:
- **a letra fora de um campo** (`aoTeclarForaDoCampo`, no `MessageInput.vue`, que ouve o `keydown` no documento, depois do controle): a tecla de um caractere digitada fora de um campo de texto põe o foco no campo de mensagem, com o cursor no fim, e entra nele. O foco muda no próprio `keydown`.
  - Fica de fora o evento já tratado (`defaultPrevented`), a composição (IME), a tecla Meta, o Ctrl ou o Alt sem o AltGr, o foco num campo e o Espaço num botão ou num *link*.
  - Fica de fora também o campo coberto por um modal, conferido pelo `elementFromPoint` no meio dele.
- **a troca de conversa e o "Responder"**: o campo recebe o foco (`App.vue`, o `focarInput`).

O FC-320 junta a isso o Esc que fecha os painéis. Hoje o painel do desktop é o "Dados do grupo" (2.14), à direita da conversa. O "Responder" já punha o foco no campo desde a 3.18.

## O que foi feito
- **`app/forms/principal.json`:** o `on_key_down` da janela (`form_key_down`). No Aylis, a tecla que o controle com foco não usou sobe pelos pais até a janela, como o `keydown` que chega ao documento no web sem o `defaultPrevented`. O chat é um form embutido nela, e a tecla de dentro dele sobe também.
- **`app/rust/src/forms/principal.rs`:** o `form_key_down` chama o `levar_a_tecla_ao_campo` do chat.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - o `levar_a_tecla_ao_campo`, a regra do web:
    - a tecla é um caractere: `Key::Char` ou o Espaço. O Espaço do botão, da linha da lista, da aba e da caixa de marcar não sobe: eles o usam (o "Espaço num botão ou num *link*" do web);
    - fica de fora o atalho, Ctrl ou Alt sem o outro, e a tecla Windows. O AltGr chega como Ctrl+Alt e dá texto, como o @: é a mesma regra da plataforma para mandar o texto;
    - fica de fora o foco num campo de texto (o `wants_text_input` do Aylis);
    - então o foco vai para o campo, e o cursor vai para o fim (`Memo::select`). O caractere, que a plataforma entrega logo depois do `key_down` (o `text_input`), entra no campo. O campo que não recebe o foco fica de fora: o escondido (com outra seção à mostra) e o desabilitado. O menu aberto e o diálogo modal ficam com a tecla antes, e ela não chega à janela;
    - a composição do IME não passa pelo `key_down`: o texto vem pronto, para quem tem o foco;
  - o `abrir` põe o foco no campo, também na conversa que já estava aberta. O foco vai depois do evento que abriu (`post`): o Espaço da linha da lista abre a conversa no `key_down`, e o espaço que a plataforma entrega logo depois ia parar no campo (o teste novo pegou);
  - o `focar_o_campo`.
- **`app/forms/dados_do_grupo/dados_do_grupo.json`:** o X do painel é o `cancel_button` do form. O Esc que ninguém usou clica nele (o `key_down_unhandled` do Aylis). O menu aberto fica com o Esc antes, e a lista do @, quando o campo a tiver (7.11), também.
- **`app/rust/src/forms/dados_do_grupo/dados_do_grupo.rs`:** o X (e o Esc) fecha o painel e devolve o foco ao campo do chat aberto.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`.

## Como foi verificado
- **`app/rust/tests/teclado_do_chat.rs` (novo, 2):**
  - **`com_o_foco_fora_de_um_campo_a_letra_vai_para_o_campo_no_fim`** (o aceite do FC-320):
    - abrir a conversa põe o foco no campo;
    - com o foco na linha da lista e o cursor no começo de "Oi", o "a" vai para o campo, no fim ("Oia", o cursor em 3), com o foco;
    - o @ com o AltGr vai;
    - o Ctrl+A fica com a linha;
    - o Espaço na linha é dela (abre a conversa), e o campo não ganha o espaço;
    - na busca da lista, o "x" é dela;
    - com a seção Atividades à mostra, a letra fica;
    - com o menu da conversa aberto, a letra fica, e o Esc fecha o menu;
    - de volta à linha, o "!" vai;
    - o Backspace na linha fica nela;
    - sem um controle com foco, o Espaço vai para o campo.
  - **`o_esc_fecha_o_painel_do_grupo_depois_do_menu_e_o_foco_volta_ao_campo`:**
    - com o painel e o menu abertos, o Esc fecha o menu, e o painel fica;
    - no nome do grupo, o Esc fecha o painel, e o foco volta ao campo;
    - sem o painel, o Esc no campo não faz nada.
- **Os testes do app:** todos passaram. Nenhum outro dependia do foco depois de abrir a conversa.
- **Provocações:** duas rodadas, cada uma com o arquivo restaurado e o hash conferido no fim.
  - **A 1ª, com o `key_preview`: 13, e 10 pegas.** Passaram três:
    - sem o `key_preview`: a tecla subia até a janela do mesmo jeito;
    - sem o `suppress_key`: o controle de antes não fazia nada com a letra;
    - qualquer tecla levando ao campo: nenhum teste apertava, fora de um campo, uma tecla que não fosse caractere.
    - O que mudou: o `key_preview` e o `suppress_key` saíram (a tecla sobe, como no web), e o teste ganhou o Backspace na linha.
  - **A 2ª, com a tecla subindo: 13, e 12 pegas.** As pegas:
    - a janela sem o `on_key_down`;
    - o AltGr contado como atalho;
    - o Ctrl não contado como atalho;
    - o Espaço que não vai;
    - a letra tirada do campo de texto com foco;
    - o cursor que não vai para o fim;
    - a linha que não diz que usou o Espaço;
    - abrir sem pôr o foco no campo;
    - o foco no campo durante o Espaço que abriu;
    - o X do painel sem o `cancel_button`;
    - o foco que não volta ao campo depois do painel;
    - qualquer tecla levando ao campo.
    - Passou uma: tirar a conferência do campo coberto (o `hit_test`). Ela saiu (veja as decisões).
- **`ferramentas/verificar.ps1`:** passou (168 s): a formatação, o clippy, a produção sem `unwrap`, os testes (772 passaram, eram 770; 12 ignorados; nenhum falhou) e o `cargo deny`.

## Decisões
- **A tecla que sobe até a janela, e não o `key_preview`:** a primeira versão ligava o `key_preview` da janela, que vê a tecla antes do controle com foco, e engolia a tecla levada ao campo (`suppress_key`). As provocações mostraram que nada disso fazia falta: sem o `key_preview` os testes passavam. É também o jeito do web, que só pega o `keydown` que ninguém tratou. Assim, o controle que usa uma letra (uma lista com busca pela letra, um dia) fica com ela, e não há o que engolir.
- **O Espaço como caractere, como no web:** o web deixa de fora o Espaço no botão e no *link*. Aqui, os controles que usam o Espaço (o botão, a linha da lista, a aba, a caixa de marcar) dizem que o usaram, e ele não sobe.
- **O Esc pelo `cancel_button` do form:** o botão de cancelar só recebe o Esc que ninguém usou. O menu aberto fica com o Esc antes, e depois a lista do @ também. Fica declarado no form.
- **O Esc fecha só o painel do grupo.** Nem o web nem o Kotlin fecham a faixa "Respondendo à postagem" com o Esc: ela fecha pelo ×.
- **Sem conferir se o campo está coberto:** o web confere pelo `elementFromPoint` no meio do campo, porque o modal de lá não segura o `keydown`. A primeira versão fazia o mesmo com o `hit_test` do Aylis. Com a tecla subindo, as provocações mostraram que a conferência não fazia nada: o menu aberto fica com a tecla, e o `set_focus` recusa o campo escondido na outra seção. Saiu.

## Pendências / próximos passos
- **A lista do @ no campo** (7.11, ENV-05): o Esc dela vem antes do `cancel_button`. Conferir quando ela chegar.
- **Próximo:** a 3.20 (a bolha de emojis).

## App legado (remendos opcionais)
_(nada)_

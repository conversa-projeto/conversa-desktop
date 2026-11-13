# 2026-11-13 · 10 · Etapa 2.23: o emoji do grupo

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-217; TODO 2.23; CON-15, GER-07
- **Branch:** `iron`
- **Commits:** `fc18240` (o código, os testes e os docs); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
É o 23º item da Etapa 2 (a 2.22 ficou com a 2.21, registro `2026-11-13-09`). O emoji do grupo já aparecia no lugar da inicial na lista (2.6) e no painel do grupo (2.14), e o WS 40 já trazia o que o outro lado mudasse (2.7); faltava escolher e tirar. O servidor troca a imagem e o emoji pelo mesmo `PATCH /conversa {id, avatar_anexo_id, emoji}`: um tira o outro, e os dois `null` tiram tudo (doc 01).

Referências:
- **Web:** `components/PainelGrupo.vue` (o avatar com "Imagem", "Emoji" e "Remover" ao lado; o seletor embaixo; escolher manda na hora, com "Salvando..."; a falha mostra a mensagem do servidor e o sucesso não mostra nada) e `components/CreateGroupModal.vue` (o mesmo avatar, com o "G" sem nome; o escolhido vai depois de criar).
- **Kotlin:** `core/data` `AvatarDoGrupo.kt` (os dois campos do pedido) e `feature/conversas` `EscolhaAvatarGrupo.kt`; na criação, o avatar vai depois dos membros, e a falha só dele não desfaz o grupo.

## O que foi feito
- **O núcleo** (`crates/conversa-dados/src/conversas.rs`):
  - `AvatarDoGrupo` (`Imagem(anexo_id)` ou `Emoji`), exportado pelo `lib.rs`, e o pedido com os dois campos: o escolhido com o valor e o outro `null`; sem nenhum, os dois `null`;
  - `alterar_avatar_do_grupo(conversa_id, avatar)`: o `PATCH /conversa` e a lista de novo (a recarga que falha não desfaz: a próxima traz); a recusa volta ao chamador, com uma linha `INFO` no registro (o id do grupo e o erro, sem o emoji);
  - `criar_grupo` e `completar_grupo` recebem o avatar: ele vai depois de todos os membros e antes da recarga. Com o grupo pela metade (S8), espera o "Tentar de novo"; se só ele falha, o grupo fica pronto, com uma linha `WARN`.
- **O painel do grupo** (`app/forms/dados_do_grupo/dados_do_grupo.json`, `app/rust/src/telas/dados_do_grupo/`, `app/rust/src/forms/dados_do_grupo/dados_do_grupo.rs`):
  - o avatar à esquerda, com "Emoji", "Remover" (só com a imagem ou o emoji; o estilo `perigo`) e "Salvando..." ao lado; o seletor (o `EmojiPicker` do Aylis) embaixo, escondido;
  - o ViewModel: `alternar_emoji`, `escolher_emoji` (o em branco não conta) e `remover_avatar`, um pedido por vez; durante o pedido, o seletor fecha, a mensagem antiga sai, os botões travam e o "Salvando..." aparece; a falha mostra a mensagem do servidor (`mensagens::erro_api`), o sucesso não mostra nada (web);
  - o `GrupoNaTela` ganha o `tem_avatar` (o emoji, sem contar o em branco, ou a imagem);
  - o foco: o seletor recebe o foco ao abrir (as letras vão para a busca dele); se ele fecha com o foco, o foco volta ao "Emoji" assim que o botão destrava (o travado não recebe o foco), se ninguém o tiver pegado antes. O painel fica embutido na janela: o foco é o da raiz (`ui.root_of`), e o "volta quando destravar" fica no `Ui` (`FocoNoEmoji`), como o `PainelAberto`.
- **O "Criar grupo"** (`app/forms/criar_grupo/criar_grupo.json`, `app/rust/src/telas/criar_grupo/`, `app/rust/src/forms/criar_grupo/criar_grupo.rs`):
  - o avatar no alto, com a inicial do nome (ou o "G", sem nome), "Emoji" e "Remover"; o seletor embaixo; a janela cresce de 540 para 620;
  - o ViewModel guarda o emoji e o manda com o "Criar" (e no "Tentar de novo"); o "Criar" fecha o seletor; durante a criação, nada muda o emoji;
  - o Esc com o seletor aberto fecha só o seletor; o foco volta ao "Emoji".
- **Os textos** "Emoji" e "Remover" em `app/locales/pt-BR.json`; o código gerado refeito pelo `aylis-tool generate` (com o `EmojiPicker.rs` novo em `app/rust/generated/components/classes/`).
- **Os docs:** o FC-217 no doc 06 ("Como ficou"; e o "Falta" do FC-211) e o CON-15 no doc 05 (🟡 2.23).

## Como foi verificado
- O núcleo, com o servidor falso:
  - `crates/conversa-dados/tests/criar_grupo.rs` (4): o emoji vai depois dos membros, com a imagem `null`; o grupo pela metade não manda o emoji, e o "completar" manda depois dos que faltavam; se só o emoji falha, o grupo fica pronto e a lista vem de novo;
  - `crates/conversa-dados/tests/dados_do_grupo.rs` (6): o emoji, a imagem e o "Remover" com os dois campos, e a lista de novo; o 403 volta ao chamador.
- O app, sem janela, com o núcleo de verdade:
  - `app/rust/tests/criar_grupo.rs` (4): o "G" sem nome e a inicial com nome; o emoji em branco não conta; o Esc fecha só o seletor, e o foco volta ao "Emoji"; escolher fecha o seletor e põe o emoji; o "Remover" tira; o "Criar" manda o emoji depois dos membros, e a lista mostra o grupo com ele. O grupo pela metade: o "Criar" com o seletor aberto fecha o seletor, o emoji não vai, e o "Tentar de novo" o manda depois dos que faltavam;
  - `app/rust/tests/dados_do_grupo.rs` (6): o seletor abre com o foco; o emoji em branco não conta; escolher manda na hora (a imagem `null`), com "Salvando..." e o "Emoji" travado; o emoji aparece no painel e na lista; destravado, o foco volta ao "Emoji"; o "Remover" manda os dois `null` e volta a inicial; o 403 mostra a mensagem do servidor, e a nova tentativa a tira já no pedido.
  - Os testes de unidade das duas telas (8): o `tem_avatar` com a imagem ou o emoji, sem contar o em branco; o "G" e a inicial do nome sem os espaços.
- **As provocações** (`provocar223.js`, no rascunho da sessão): 44, todas pegas por um teste (nenhuma por erro de compilação), com o fonte de volta (data nova e hash conferido) a cada uma. Antes delas, os testes ganharam os passos do emoji em branco, do "Criar" com o seletor aberto e do "Tentar de novo" com o emoji, que nenhum teste via; e a "mensagem velha que fica" passou na primeira rodada: o teste do painel ganhou a nova tentativa depois do 403, e ela foi pega na segunda.
  - **no núcleo (11):** o emoji que não tira a imagem; a imagem que não tira o emoji; o "Remover" sem os `null`; o avatar de outro grupo; a criação sem o avatar; o avatar antes dos membros; a falha do avatar que não recarrega; o "completar" sem o avatar; o "criar" sem o avatar; a troca que não recarrega; a recusa que vira sucesso;
  - **no "Criar grupo" (14):** o emoji que não vai; o "Tentar de novo" sem o emoji; escolher que não fecha o seletor; o emoji em branco que conta; o "Remover" que não tira; o "Criar" que não fecha o seletor; o "G" que vira outra letra; o nome do avatar com os espaços; o Esc que fecha a janela com o seletor aberto; o seletor sem o handler; o emoji que não aparece; o "Remover" sempre escondido; o seletor sem o foco; o foco que não volta;
  - **no painel do grupo (19):** o emoji em branco que conta; a imagem sem o "Remover"; escolher que não fecha o seletor; a mensagem velha que fica; o erro sem mensagem; o "Salvando..." que não some; o "Remover" que manda um emoji; o emoji em branco que vai; o seletor que não abre; o seletor sem o handler; o emoji que não aparece; o "Remover" sempre à mostra; o "Salvando..." escondido; o "Emoji" destravado durante o pedido; o seletor sem o foco; o foco que não volta; o foco procurado no form, e não na janela; o "volta quando destravar" esquecido; o "Remover" do form com outro texto (pego também pelo catálogo, `textos_e_cores`).
- Antes das provocações, um `cargo clean` (o disco tinha 9,9 GB livres; depois, 11,7 GB; no fim delas, 9,9 GB).
- `ferramentas\verificar.ps1`: tudo certo em 355 s (a formatação, o *clippy*, a produção sem `unwrap`, os 633 testes do workspace com os do app e o `cargo deny`). Antes, outro `cargo clean` (de 9,9 GB livres para 11,7 GB; no fim, 7,2 GB).

## Decisões
- **O emoji vai na hora, no painel**, como o web: sem "Salvar" à parte; os botões travam até a resposta.
- **Na criação, o avatar vai depois dos membros**, como o Kotlin: o grupo fica pronto mesmo se só ele falhar (o aviso vai ao registro, e a pessoa troca pelo painel). Com o grupo pela metade, ele espera o "Tentar de novo".
- **O Esc fecha primeiro o seletor** no "Criar grupo": a pessoa não perde o que já preencheu.
- **O foco volta ao "Emoji"** quando o seletor fecha com ele, também depois do "Salvando...": sem isso, o foco ficaria num controle escondido, e o teclado pararia.

## Pendências / próximos passos
- A imagem: o "Imagem", com o recorte de 256 px em JPEG e só anexo próprio e concluído (S19), espera o envio de anexo (FC-400, Etapa 4: "Voltar à 2.23"); a foto nos avatares (`avatar_url`) entra com os downloads da Etapa 4, como a das outras listas.
- A lista do `EmojiPicker` igual à do web é a IR-13 (7.28).
- 👤 A conferência com o web: trocar o emoji no desktop e ver no web (e o WS 40 do web mudando o desktop), com o servidor de desenvolvimento, no fecho da Etapa 2 (2.31).

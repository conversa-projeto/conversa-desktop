# 2026-11-27 · 05 · As fotos nos avatares da lista, do cabeçalho do chat e da barra

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2); cita "Mensagens (etapa 3)" (o cabeçalho do chat, 3.2) e "Anexos e mídia (etapa 4)" (os downloads da 4.5 e a miniatura da 4.7)
- **Tipo:** código | teste
- **Itens:** **CON-01** (a lista), **CON-09** (o cabeçalho do chat), **CON-15** (a imagem ou o emoji do grupo); `TODO.md` 2.6 (linha nova), 2.23, 3.2; FC-204, FC-217, FC-300; W `ChatSidebar.vue` (`avatarConversa`, `avatarContato`), `ChatHeader.vue`, `NavBar.vue` (`auth.avatarUrl`)
- **Branch:** `iron`
- **Commits:** nenhum ainda (por ordem do responsável, escrito **sem build e sem commit**; a sessão principal compila, testa e commita tudo junto)

## Contexto
Na lista de conversas, o desktop mostrava só a inicial ou o emoji, nunca a foto da pessoa (direta) nem a imagem do grupo; o web mostra (`<img :src="avatarConversa(conversa)">`). A imagem do grupo já aparecia no painel do grupo (4.7), mas não na lista nem no cabeçalho do chat. O `set_foto` do `AvatarConversa` não era chamado em `telas/conversas/` (os comentários "A foto chega na Etapa 4"), nem no cabeçalho do chat; o meu avatar da barra (`avtPerfil`) só recebia o nome desde o registro `2026-11-27-04`.

De onde vem a foto (doc 01 §11.2): o `avatar_url` de `GET /conversas` é, na direta, o avatar do outro membro e, no grupo, a imagem do grupo (`conversa.avatar_anexo_id`), assinado por 600 s; o `GET /usuario/contatos` não traz avatar (§6). A minha vem do `avatar_identificador` da sessão.

## O que foi feito
- `app/rust/src/telas/fotos.rs` (novo): as fotos dos avatares fora dos painéis, na memória do `Ui` pelo identificador (as 128 mais recentes, `FOTOS_GUARDADAS`), com o estado carregando, pronta ou falhou. `fotos::foto(ui, identificador)` devolve a pronta ou pede uma vez só, pelo mesmo caminho do painel do grupo e do perfil de outro usuário: o `miniaturas::carregar` (os downloads e o cache da 4.5 no runtime do `tokio`, a imagem preparada no `spawn_blocking` com o `LADO_DO_AVATAR`, a volta pelo `Poster`). O identificador é validado (`e_identificador_valido`) antes de qualquer pedido ou caminho de arquivo. Quando chega, `foto_chegou` avisa a lista, o cabeçalho e a barra (postado, para não mexer nas linhas de dentro de um preenchimento). A que falha (o 404, o arquivo que não é imagem) fica marcada e não é pedida de novo até sair da memória: sem isso, cada preenchimento de linha pediria outra vez.
- `app/rust/src/telas/mod.rs`: o módulo `fotos`.
- `app/rust/src/telas/conversas/mod.rs`: o `ItemConversa.foto` e o `ItemContato.foto`, o identificador do `avatar_url` pelo `identificador_da_imagem` do painel do grupo (só lido, não alterado); teste de unidade `a_foto_do_item_e_o_identificador_validado_do_avatar_url` (direta, grupo com emoji e imagem, nomes inválidos, sem `avatar_url`).
- `app/rust/src/telas/conversas/ligacao.rs`: o `preencher_item` e o `preencher_contato` põem a foto (ou `None`) **sempre**: a cópia reaproveitada pela `VirtualList` ficaria com a da conversa de antes. `foto_chegou` põe a foto nas linhas à vista que a usam. O emoji do grupo continua no `AvatarConversa`: sem a foto, o emoji; sem o emoji, a inicial (CON-15, como o web).
- `app/rust/src/telas/chat/mod.rs` e `ligacao.rs`: o `CabecalhoDoChat.foto` (o mesmo identificador do `avatar_url` da conversa); o `mostrar` põe a foto no `avtChat` a cada estado, e o `foto_chegou` só aos cabeçalhos de que ela ainda é (`FotoDoCabecalho`, pelo form de cada chat: vale também para as janelas separadas da 9.6, que outro agente escreve ao mesmo tempo no mesmo arquivo; o chat fechado sai da lista).
- `app/rust/src/telas/principal/ligacao.rs`: a minha foto no `avtPerfil` (o `Avatar` do Aylis, `set_picture`) pelo `avatar_identificador` da sessão, de novo a cada troca dela (a foto nova do Perfil muda o identificador); `minha_foto_na_barra` para os testes (o `Avatar` do Aylis não diz se tem a foto).
- `app/rust/tests/fotos_nos_avatares.rs` (novo, sem janela, com o servidor, os downloads e o socket falsos; as imagens são PNGs de uma cor só feitos no teste, com o SHA-256 como identificador):
  - `a_lista_mostra_a_foto_da_direta_a_imagem_do_grupo_e_o_emoji_sem_imagem` (CON-01, CON-15): um pedido por foto, no cache dos anexos;
  - `a_linha_reaproveitada_nao_fica_com_a_foto_de_outra_conversa`: a busca põe a "Casa" (emoji) e o "Projeto" (inicial) na primeira linha, que era a da direta com foto; de volta, a foto vem da memória;
  - `a_foto_que_nao_baixa_deixa_a_inicial_e_o_identificador_invalido_nao_pede_nada`;
  - `o_cabecalho_do_chat_mostra_a_foto_da_direta_a_imagem_e_o_emoji_do_grupo` (CON-09, CON-15): direta → grupo com imagem → grupo com emoji (sem a foto de antes) → direta;
  - `a_minha_foto_vai_para_o_avatar_da_barra` e `sem_a_minha_foto_a_barra_fica_com_a_inicial`.
- `TODO.md`: a linha nova da 2.6 (em aberto até compilar e testar) e a nota na 2.23.
- `docs/apresentacao/gerador/estado-desktop.json`: CON-01, CON-09 e CON-15 em `t` ("feito sem build"); a página regerada (`node docs/apresentacao/gerador/gen.js`).

## Como foi verificado
- **Ainda não compilado nem testado** (ordem do responsável: nada de `cargo build`, `test` ou `clippy` nesta sessão). O primeiro `cargo check -p conversa --tests` (antes da ordem, com o `target-ensaio`) parou num erro de outro agente no mesmo checkout (`telas/toasts/servico.rs`, `PedidoDeToast` sem `acoes_pelo_link` e `link`), antes de chegar a estes arquivos.
- `rustfmt --edition 2024 --check` limpo nos arquivos daqui.
- **Falta, na sessão principal:** `cargo test -p conversa --lib conversas` e `--test fotos_nos_avatares --test lista_de_conversas --test dados_do_grupo --test perfil_de_outro_usuario --test componentes --test presenca --test textos_e_cores`; o `cargo clippy -p conversa --all-targets -- -D warnings`; o `cargo fmt --check -p conversa`; e as provocações, cada uma com o teste que deve falhar (restaurar e atualizar a data do arquivo depois):
  1. no `preencher_item`, só `set_foto` quando é `Some` → falha `a_linha_reaproveitada_...` (a "Casa" com a foto do Bruno);
  2. no `preencher_item`, sem o `set_foto` → falha `a_lista_mostra_...`;
  3. no `fotos::foto`, tirar a marca de falha (remover a entrada no `Falhou`) → falha `a_foto_que_nao_baixa_...` (pedido repetido);
  4. no `fotos::foto`, sem o `e_identificador_valido` (com o `identificador_da_imagem` também sem validar) → falha o teste de unidade e o do identificador inválido;
  5. no `mostrar` do chat, sem o `set_foto` → falha `o_cabecalho_...`; só `Some` → falha o passo da "Casa";
  6. no `mostrar_minha_foto`, sem o `por_a_minha_foto` → falha `a_minha_foto_vai_para_o_avatar_da_barra`.

## Decisões
- Um cache próprio das fotos de avatar (`telas/fotos.rs`) em vez das `Miniaturas` do chat: as miniaturas são pela origem do anexo, com o lado da bolha e o aviso às bolhas do chat; o avatar quer o lado do avatar e avisa outras telas. O download e o cache em disco são os mesmos.
- A foto que falhou não volta sozinha (até sair da memória): mesmo jeito das miniaturas ("até o chat abrir de novo"), e evita um laço de pedidos a cada preenchimento.
- O painel do grupo (`telas/dados_do_grupo`) não foi alterado (outro agente trabalha nele, CON-08): só o `identificador_da_imagem` é usado dele.

## Pendências / próximos passos
- Compilar, rodar os testes e as provocações, commitar e preencher **Commits** (sessão principal).
- O contato da "Nova conversa" sem foto: o servidor não manda avatar nos contatos (doc 01 §6) e só aparece contato sem direta, então o fallback do web (`conversaDireta?.avatar_url`) não acha nada; o campo já está ligado para quando vier. O web põe a minha foto no meu próprio contato (`avatarContato`); aqui isso não foi feito.
- O `avtPerfil` é o `Avatar` do Aylis (duas iniciais e as cores dele); a foto entrou pelo `set_picture`. Trocar pelo `AvatarConversa` é outro assunto.

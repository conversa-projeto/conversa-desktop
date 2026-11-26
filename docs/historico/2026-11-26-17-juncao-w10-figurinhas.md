# 2026-11-26 · 17 · A junção da w10 da rajada (o pacote Noto e as figurinhas, 7.12 e 7.13)

- **Fluxo:** Repositório e build; cita "Ações sobre mensagens (etapa 7)" (o registro `2026-11-24-80`) e "Aylis (antes Iron)" (a IR-123 nova, sem mudança no Aylis)
- **Tipo:** build | correção | teste
- **Itens:** `TODO.md` 7.12 e 7.13 (as marcas continuam com o `93ccd9e` e o `e83bbf5`); IR-104 e IR-123 (doc 09)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w10`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A décima das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`).

## O que foi feito
- **Revisão** (4 commits, 77 arquivos): as 55 animações do pacote Noto do web em `app/assets/figurinhas/noto/` (3,7 MB, iguais às do web; CC BY 4.0, com o crédito no `LICENSE-noto.txt` e no seletor, "Animated Noto Emoji © Google, CC BY 4.0"), o catálogo (`conversa-modelo` `figurinhas.rs`), a bolha da figurinha em 160 px com a hora numa pílula, o seletor `frmFigurinhas` (6 colunas) pelo "+" do campo, o envio como o conteúdo tipo 7 sozinho (`conversa-dados` `envio.rs`), a animação parada no meio com os "Efeitos de animação" do Windows desligados (`conversa-sistema` `animacoes.rs`, IR-104) e a *feature* `vector` do Aylis no `app/rust/Cargo.toml` (o `Lottie`), com os testes. Nada solto; as animações são necessárias (o pacote do web) e a licença pede só o crédito, que está lá.
- **Os choques com a w04 a w06** (de sentido, juntados à mão):
  - `crates/conversa-dados/src/envio.rs`: o git intercalou duas funções novas (a resposta no privado, w05, e a figurinha, w10). Ficou a versão da `iron` e a `enviar_figurinha` da w10 inteira, antes do `progresso`;
  - `app/rust/src/telas/chat/ligacao.rs`: o "+" do campo com os quatro itens, na ordem Arquivo, Câmera, Figurinha e Postagem (a postagem por último, como no `AnexoPopup.vue`; no web a figurinha fica numa aba do seletor de emojis, que o campo ainda não tem), pelo `EstadoDoChat` da w04; e o fim da sessão fecha as janelas das agendadas (w06) e o seletor de figurinhas (w10);
  - `app/forms/chat/chat.json` (o item "Figurinha" antes do "Postagem"), o `.aylisproj` (o `frmAgendar`, o `frmAgendadas` e o `frmFigurinhas`) e o detalhe da IR-104 no doc 09.
- **A adaptação à 0.12:**
  - o `scroll_bar: true` da lista do `figurinhas.json` virou `"always"` (pelo *script* de junção);
  - **o seletor procurava as peças da célula pelo nome em texto** (`ui.find_in(celula, "pnlFigurinha")`), e na cópia da linha da 0.12 a raiz (o `pnlFigurinha`) não leva o nome do modelo (o `clone_node` dá nome só aos filhos): nenhuma célula era preenchida. Agora o `on_bind` passa os modelos do form (`self.pnlFigurinha`, `self.lotFigurinha`) e a tela usa o `VirtualList::part`, como o resto do app (e como pede a regra do acesso tipado). O teste também.
- **A figurinha da bolha com 96 px de largura:** na cópia da linha da `lstMensagens`, o `Lottie` sai com a largura do padrão (96) e a altura do modelo (160). Não foi achado no Aylis onde a largura se perde: fica a IR-123 nova no doc 09, com a evidência, e o contorno na bolha (`telas::chat::figurinhas::preencher_a_bolha` põe a largura e a altura a cada preenchimento).
- **O teste da w04 com a figurinha:** com tudo permitido, a direta agora tem a "Figurinha" no "+", que abre o menu em vez de ir direto ao diálogo. O `na_direta_e_sem_a_permissao_o_mais_nao_tem_postagem` (`app/rust/tests/postagem_nova.rs`) passa a dar as permissões sem a de figurinha, e confere que a "Figurinha" não aparece sem ela.
- **O teste que faltava:** a provocação que deixava passar uma figurinha fora do catálogo **não foi pega** (nenhum teste chamava o `enviar_figurinha`). Teste novo no `crates/conversa-dados/tests/postagem_nova.rs` (o mesmo servidor falso do envio): `a_figurinha_so_do_catalogo_vai_como_tipo_7_sozinha` (a desconhecida e o `../../segredo` não saem; a do catálogo vai como `[{"ordem": 1, "tipo": 7, "conteudo": "noto/fogo"}]`).

## Como foi verificado
- `cargo build -p conversa --tests`, o clippy com `-D warnings`, o de produção sem `unwrap`/`expect`/`panic` e o `cargo fmt --check` limpos.
- `figurinhas_no_chat`, `figurinhas_noto`, `camera_no_chat`, `postagem_nova` (o do app e o do `conversa-dados`), `mensagens_do_chat`, `responder_no_privado`, `ocultar`, os de unidade do app (209) e os do `conversa-dados`, do `conversa-modelo` e do `conversa-sistema` passam.
- **Provocações:** a figurinha fora do catálogo (pega só pelo teste novo, acima) e a bolha sem o contorno do tamanho (o `a_figurinha_sozinha_anima_em_160_sem_fundo_com_a_hora_na_pilula` falha); desfeitas, passam.

## Pendências / próximos passos
- A IR-123 com o autor do Aylis (isolar num teste do `aylis-core`).
- A aba "Figurinhas" no seletor de emojis do campo (o botão "Emoji", 7.28), quando ele existir; aí o "Figurinha" sai do "+".

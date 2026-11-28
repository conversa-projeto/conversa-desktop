# 2026-11-28 · 51 · Campo rico, fase 2: as peças no cursor do campo do chat e o envio na ordem

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** FC-415, FC-416, FC-526, FC-519; ENV-21, ENV-28, ENV-23, ENV-04; TODO 4.17, 7.1, 7.31; IR-30
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
Com a IR-30 pronta na `aylis-conversa` (registro `2026-11-28-50`), o campo do chat troca a faixa de anexos e a do código, acima do campo, pelas peças no meio do texto, como o `MessageInput.vue` do web (o Tiptap, o `editor/pecas.ts`): a peça entra no cursor, se apaga como um caractere, entra na seleção, tem o desfazer e o refazer, e os conteúdos saem na ordem do campo (o `blocosDoDocumento`).

## O que foi feito
- **O form** (`app/forms/chat/chat.json`): as duas faixas (`lytCodigosDoCampo`/`lstCodigosDoCampo` e `lytAnexosDoCampo`/`lstAnexosDoCampo`, `VirtualList`s) saem; no lugar, o `lytModelosDoCampo` escondido com os modelos das peças: o `pnlAnexoDoCampo` (216 × 52: a miniatura ou o ícone, o nome, o tamanho e o "Remover"), o `pnlCodigoDoCampo` (288 × 96: a linguagem, as linhas, a prévia, "Editar código" e "Remover código") e o novo `pnlFigurinhaDoCampo` (72 × 72, com o `Lottie`). Os painéis deixam o mouse passar (`hit_test: false`): o clique na peça é do campo (seleciona; o arrasto muda de lugar), menos nos botões. O handler `lstAnexosDoCampo_bind` saiu.
- **As peças** (`app/rust/src/telas/chat/pecas.rs`, novo): cada peça é uma cópia do modelo, filha do `memMensagem`, posta no cursor pelo `Memo::insert_object` (a IR-30), com a chave (`arquivo:<caminho>`, `codigo:<n>`, `figurinha:<n>`). O campo põe a cópia no lugar; ela sai quando o campo esvazia (o envio) ou o chat fecha. O "Remover" tira a peça do texto (o Ctrl+Z a devolve).
  - os arquivos continuam chegando pelo estado do ViewModel (o diálogo, o soltar, o colar, o rascunho): o novo vira uma peça no cursor (`acompanhar_os_arquivos`), o que já é peça troca a miniatura, o que sai do estado sai do texto, e o escolhido de novo depois do "Remover" volta no cursor;
  - o código (`codigo_no_campo.rs`): o "Inserir na mensagem" põe a peça no cursor, o "Editar código" abre a janela pela chave da peça e o "Salvar" a troca no lugar (`trocar_codigo`);
  - a figurinha (`figurinhas.rs`): com algo no campo, a escolhida entra nele, no cursor; com o campo vazio, vai na hora, sozinha (W: "Figurinha e gravação com o campo vazio são enviadas na hora").
- **O envio** (`ligacao::mandar`, `pecas::partes_do_envio`): o documento do campo em partes, na ordem: cada trecho de texto como o `fecharTexto` do web (o atalho de emoji do fim vira emoji, as menções vão como `@[Nome](id)`, as linhas sem os espaços do fim, sem as linhas vazias das pontas; o vazio sai), cada arquivo, o código como um texto ``` só dele e a figurinha. O ViewModel ganhou o `enviar_o_campo(partes, quando)`: o `ParaEnviar` leva as `partes`, e a fila manda pelo `EnvioMensagens::enviar_em_partes` novo do `conversa-dados` (cada parte um conteúdo, a `ordem` de 1 a n; a resposta de postagem, a citação, a postagem nova e a agendada como antes; o "Responder no privado" leva o texto e os arquivos do campo). Só um trecho de texto vai pelo caminho de sempre. Os arquivos do estado que saíram do texto não vão.
  - `crates/conversa-dados/src/envio.rs`: o `ParteDoEnvio` (`Texto`, `Arquivo`, `Figurinha`) e o `enviar_em_partes`; o `por_na_fila_agendada` passou a montar as partes (o texto antes dos arquivos, ou depois, na legenda) e a ir pelo mesmo caminho, com a mesma numeração de antes.
- **O botão de enviar** (`ligacao::campo_mudou`): aparece com texto ou com alguma peça no campo; o texto conta sem os caracteres das peças (`texto_sem_pecas`).
- **O rascunho com as peças** (`rascunho.rs`, `crates/conversa-modelo/src/campo_rico.rs`, novo): o texto do rascunho leva cada peça marcada no lugar dela (`U+FFFC{json}U+FFFC`: o arquivo pelo caminho, o código com a linguagem, a figurinha), e a lista de arquivos do rascunho sai das marcas (só os que estão no campo, na ordem). Na volta, os trechos e o código e a figurinha entram no lugar deles; o arquivo entra como uma marca sem desenho até chegar do disco pelo estado, e então ganha o cartão; o que não voltou (sumiu, o tipo sem a permissão) sai do campo (o evento novo `ArquivosDoRascunhoVoltaram`). Cada peça que volta avisa o `on_change`, que não vira o "digitando" (`avisos_do_rascunho`). O rascunho antigo, sem marcas, volta como antes (o texto, e os arquivos no cursor).
- **O enviar com o Enter, o Shift+Enter, o colar** (a imagem e o arquivo viram peças no cursor), **a menção** (a lista de sugestões de sempre; o `@` logo depois de uma peça também pede) e **o emoji no cursor** seguem como estavam.

## Como foi verificado
- Testes novos, sem janela, com o servidor falso, conferindo os conteúdos e a ordem do `PUT /mensagem`:
  - `app/rust/tests/envio_de_anexos.rs`, `o_campo_rico_manda_os_conteudos_na_ordem_do_campo`: o texto, a foto no cursor, mais texto, o código, a figurinha e o PDF; o Backspace tira o PDF e o Ctrl+Z o devolve; o `PUT /mensagem` com os 6 conteúdos na ordem (texto, imagem, texto, texto do código, figurinha tipo 7, arquivo);
  - `app/rust/tests/rascunho.rs`, `as_pecas_do_campo_ficam_no_rascunho_e_voltam_no_lugar_delas`: o código e a figurinha no meio do texto ficam marcados no banco e voltam no lugar, sem o "digitando";
  - `crates/conversa-dados/tests/envio_com_anexos.rs`, `as_partes_do_campo_rico_vao_na_ordem_do_campo` (a otimista e o `PUT /mensagem`, o texto vazio entre as peças que sai, a figurinha fora do catálogo que sai);
  - `crates/conversa-modelo/src/campo_rico.rs`: os 3 testes do trecho e das marcas do rascunho.
- Testes ajustados ao campo rico (esperavam a faixa): `inserir_codigo.rs` (a peça no campo; o texto e o código em dois conteúdos, na ordem do campo), `envio_de_anexos.rs` (os cartões pelas peças, a peça dentro do campo, o texto no começo), `arrastar_e_soltar.rs`, `colar.rs`, `rascunho.rs` (o arquivo marcado no fim do texto), `responder.rs` e `registro_do_chat.rs`.
- Provocação: a fila que ignora as partes (`partes.filter(|_| … && false)`, tudo junto num texto só e sem os arquivos do campo) é pega pelo `o_campo_rico_manda_os_conteudos_na_ordem_do_campo`. No caminho, os testes pegaram três erros de verdade: o código com o texto ia num conteúdo só (a mensagem com só textos não ia em partes), o arquivo escolhido de novo depois do "Remover" não voltava e o "Enviar" não aparecia com só os arquivos colados (o estado olhava o campo antes de pôr as peças).
- `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`; `aylis-tool generate app/Conversa.aylisproj` (o 0.12.0 instalado) e `cargo fmt -p conversa`.

## Decisões
- **As peças são cópias de modelos do form** (`ui.clone_component`), e não controles montados no código: o desenho fica no form, como pede o `CLAUDE.md`. O caminho de uma parte do modelo até a cópia é o dos índices dos filhos (`pecas::parte_da_copia`, como o `VirtualList::part`).
- **Os arquivos seguem no estado do ViewModel** (o mesmo caminho do diálogo, do soltar, do colar e do rascunho, com a recusa e a miniatura), e o campo é quem diz o que vai e em que ordem.
- **O rascunho guarda as peças no próprio texto**, marcadas, sem mudar a tabela do banco: o rascunho antigo continua valendo.
- O "Responder no privado" com peças leva o texto e os arquivos do campo (a figurinha não tem lugar nesse caminho do envio).

## Pendências / próximos passos
- 👤 conferir no app de verdade e no web que a mensagem com as peças chega na ordem.
- O arquivo solto sobre o campo entra no cursor, não no ponto do mouse (a IR-55: o Aylis não sabe onde o mouse está no arrasto do sistema).
- A fase 3 (arrastar a peça para mudar a ordem): registro `2026-11-28-52`.

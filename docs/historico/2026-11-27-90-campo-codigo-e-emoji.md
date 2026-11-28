# 2026-11-27 · 90 · A janela "Inserir código", a peça de código no campo, o colar longo e o "Emoji" do campo

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** FC-515, FC-526, FC-418, FC-412 / TODO 7.29, 7.31, 7.28 e 4.15 / ENV-10, ENV-28, ENV-09, ENV-03 / IR-13, IR-30, IR-60
- **Branch:** `iron`
- **Commits:** (sem build) — nada commitado; falta compilar e testar (a sessão principal compila, testa e commita)

## Contexto
O responsável pediu para fechar os pendentes do campo de mensagem do desktop: a janela "Inserir código" (ENV-10), o código como peça no campo (ENV-28), o texto longo colado que abre a janela (ENV-09) e o botão "Emoji" no campo (ENV-03). Sem build, sem commit e no checkout principal, com outros agentes mexendo no mesmo chat (a confirmação de leitura no "+", os blocos de código, a janela separada): as edições nos arquivos divididos são pequenas e localizadas. Referência: o web (`CodigoModal.vue`, `editor/pecas.ts`, `editor/PecaCodigo.vue`, o `MessageInput.vue`).

## O que foi feito
- **O modelo** (`crates/conversa-modelo`):
  - `codigo_no_campo.rs` (novo): a lista de linguagens do web (`LINGUAGENS_DO_EDITOR`, a detectada a mais no fim), o realce do editor por linguagem (o texto, o Markdown, o Mermaid e as tabelas sem realce, como o CodeMirror), o `bloco_de_codigo` do web (a cerca maior que as crases de dentro), a `CodigoNoCampo` (o total de linhas e a prévia de quatro linhas com o "…") e o `juntar_ao_texto` do envio; 5 testes;
  - `parece_codigo.rs`: a `Colagem::Longo { linguagem, codigo }` para o texto com mais de 10 linhas (W `sugerirCodigo`: o `markdown` com uma linha de crases dentro, o `texto` no desenho ASCII, senão a linguagem provável; o código sem as quebras do fim); o teste do longo trocado e um teste novo;
  - `lib.rs`: o `pub mod codigo_no_campo`.
- **A janela** (`app/forms/chat/inserir_codigo.json`, novo, e o `frmInserirCodigo` no `Conversa.aylisproj`; `app/rust/src/forms/chat/inserir_codigo.rs`): o título, o ×, a linguagem (`ComboBox`, com os itens postos pelo código), o editor (o `Memo` com o `syntax`, os números das linhas, o Tab e a fonte Consolas; o placeholder do web) e "Cancelar", "Inserir na mensagem" e "Enviar", desligados sem código. Editando, "Editar código" e só o "Salvar". O Esc é o "Cancelar"; o Ctrl+Enter é o "Inserir na mensagem" (no web, o `Mod-Enter` do CodeMirror chama o `inserir`, não o enviar; o TODO dizia "Ctrl+Enter envia": ficou o do web).
- **As regras** (`app/rust/src/telas/chat/codigo.rs`, novo):
  - "+" › "Código" (`mniCodigo` no `pmnMais`, depois da "Câmera", como no web) abre a janela vazia;
  - "Enviar": o bloco vai sozinho, na hora, pelo `ChatViewModel::enviar_codigo` (novo, em `telas/chat/mod.rs`: o `enviar_texto`, ou a resposta à postagem ou à citada da faixa, e a confirmação da faixa, como a figurinha); o campo, os anexos e as peças ficam;
  - "Inserir na mensagem": a peça na faixa nova acima do campo (`lytCodigosDoCampo`/`lstCodigosDoCampo` no `chat.json`, em cima da dos anexos), com o ícone, "python · 5 linhas", a prévia em Consolas, "Editar código" e "Remover código"; as peças ficam no `Ui`, por chat (a principal e as janelas separadas);
  - no envio (`ligacao::mandar`), cada peça vira um bloco ``` numa linha só dela, depois do texto (`juntar_e_esvaziar`), e a faixa esvazia; a peça sozinha já mostra o enviar e vai sem texto (o `campo_mudou`, o `mandar` e o `mostrar` contam com ela). O agendar leva as peças do mesmo jeito;
  - o chat que fecha (`soltar_o_chat`) tira as peças, fecha o seletor de emoji e a janela aberta por ele.
- **O colar longo** (`telas/chat/colar.rs`): a `Colagem::Longo` abre a janela já preenchida, com a linguagem; o "Cancelar" cola o texto como veio (o `inserir_como_veio`, novo, com o `@[Nome](id)` virando `@Nome`, como no colar comum). A tabela continua antes de tudo e entra direto, como no web.
- **O "+" sempre abre o menu** (`ligacao::abrir_o_mais`): o "Código" não tem permissão própria e está sempre nele, como no web; com só o "Arquivo", o "+" já não vai direto ao diálogo.
- **O "Emoji" do campo** (`lytColunaEmoji`/`btnEmojiDoCampo` no `lytEnviar`, à esquerda do agendar, como no web; o `popEmojiDoCampo` com o `pkrEmojiDoCampo` na raiz do form): abre acima do botão, com os "Recentes" da conta (`seletor_de_emojis::preparar`); o escolhido entra no cursor do campo pelo caminho do digitado (`Ui::text_input`, o contorno da IR-60), o seletor fecha e o foco volta; a bandeira não entra (IR-13); o Esc fecha. Sem a permissão `emoji`, o botão some (a coluna fica). O padding da direita do campo cresceu 40 nos quatro estilos `campo_mensagem*` (`themes/conversa-claro.json`).
- **Os textos** no `locales/pt-BR.json` (os do web).
- **Os testes** (escritos, não rodados):
  - `app/rust/tests/inserir_codigo.rs` (novo, 5): o "Enviar" com o corpo do `PUT /mensagem` (um conteúdo de texto só com o ` ```python `), o campo que fica e o realce que acompanha; o Esc e o "Cancelar" sem nada; a peça (o rótulo, a prévia, o Ctrl+Enter, o "Editar código" com o "Salvar", o "Remover código", o envio com o texto e o bloco depois, a faixa que esvazia, a peça sozinha); o colar longo (a janela preenchida com a linguagem provável, o "Cancelar" que cola como veio, o "Inserir na mensagem"); o "Emoji" no cursor, a bandeira recusada, os recentes e o Esc;
  - `app/rust/tests/colar.rs`: o longo abre a janela, e o "Cancelar" cola sem as quebras do fim;
  - `app/rust/tests/camera_no_chat.rs` e `postagem_nova.rs`: o "+" com só o "Arquivo" abre o menu (com o "Código"), e o "Arquivo" dele o diálogo.
- `aylis-tool generate app/Conversa.aylisproj` rodado (os componentes novos, o `frmInserirCodigo` e os ícones `code` e `edit` no `material.txt`); sem `cargo fmt`.

## O que difere do web
- **A peça não fica no meio do texto:** o campo do desktop é o simplificado (FC-416; o campo rico é a IR-30, pedido 21 ao Aylis). As peças ficam numa faixa acima do campo, na ordem em que entraram, e vão **depois do texto**, cada uma como um bloco ``` numa linha só dela, **no mesmo conteúdo de texto** (o web manda um conteúdo por bloco, na ordem do campo). A bolha do web e a daqui separam o bloco do texto do mesmo jeito.
- O editor é o `Memo` do Aylis com o realce dele (sem o JavaScript separado do TypeScript, sem o `pascal` do CodeMirror no tema; o Markdown, o Mermaid e as tabelas sem realce, como no web).
- A janela do texto longo abre com a linguagem das marcas do `linguagem_provavel` (o web usa o `highlightAuto` do highlight.js quando nenhuma marca decide).
- O seletor de emoji não tem a aba "Figurinhas" (a figurinha está no "+", 7.13) e ainda mostra o grupo das bandeiras (IR-13, pedido 11).
- As peças não entram no rascunho da conversa (7.18): trocar de conversa as perde.

## Como foi verificado
- **Nada compilado nem rodado** (pedido do responsável): falta `cargo build`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt -p conversa` e o `verificar.ps1`.
- **Provocações a fazer** depois de os testes passarem (cada uma deve fazer algum teste falhar):
  1. `bloco_de_codigo` sem a cerca maior (sempre ```` ``` ````) → `o_bloco_do_web_com_a_cerca_maior_que_as_crases_de_dentro`;
  2. `previa` sem o "…" → `a_previa_com_as_quatro_primeiras_linhas_e_o_total` e o cartão em `inserir_codigo.rs`;
  3. `juntar_ao_texto` com o bloco antes do texto, ou sem a quebra entre eles → `as_pecas_vao_como_blocos_proprios_depois_do_texto` e o corpo do PUT;
  4. `juntar_e_esvaziar` sem esvaziar → "a faixa esvazia";
  5. o `com_codigo` fora do `ligacao::mandar` → "Só a peça, sem texto, também vai";
  6. o `codigo::no_campo` fora do `campo_mudou` → "a peça sozinha já é algo para enviar";
  7. o `enviar_codigo` levando o texto do campo (o `vm.enviar`) → "o campo fica" e "o bloco sozinho";
  8. o `Origem::Editando` empurrando no fim em vez de trocar → "a peça trocou no lugar dela";
  9. `remover_a_peca` sem o `mostrar_as_pecas` → o cartão que fica;
  10. a `Colagem::Longo` voltando a `Colagem::Texto` → `o_texto_longo_abre_a_janela_com_a_linguagem_do_web`, `colar.rs` e `inserir_codigo.rs`;
  11. o "Cancelar" do colado sem o `inserir_como_veio` → "o texto como veio";
  12. o `conferir` sem desligar os botões → "sem código, desligados";
  13. o `trocou_a_linguagem` sem o `set_syntax` → "o realce acompanha";
  14. o Esc da janela sem o `set_modal_result` → "o Esc fecha";
  15. o `inserir_o_emoji` com o `set_text` no fim em vez do `text_input` → "no cursor";
  16. o `usou` aceitando a bandeira → "a bandeira não entra";
  17. o "Código" escondido no `abrir_o_mais` (ou o atalho do diálogo de volta) → `camera_no_chat.rs` e `postagem_nova.rs`.
- **Com alguém olhando (👤):** o bloco enviado pelo "Enviar" e pela peça chega no web como código, com a linguagem (TODO 7.31, "Teste"); a janela, a faixa das peças e o seletor de emoji no lugar (a foto de tela, `CONVERSA_FOTOS`); o padding novo do campo não deixa o texto embaixo do botão "Emoji".

## Decisões
- O "+" passa a abrir sempre o menu, como o web: o "Código" não tem permissão. Os dois testes que esperavam o diálogo direto foram ajustados. A visibilidade do "+" ficou como estava (sem nenhum tipo de anexo, postagem, votação ou confirmação, o "+" some, e o "Código" com ele): seguir o web aqui mexe no GER-09 e no estilo do campo; fica para a decisão do responsável.
- As peças ficam no `Ui`, por chat, como a encaminhada do "Responder no privado" (`privado.rs`), e não no `Controle` do ViewModel: o envio as junta ao texto na tela, e o `mod.rs`, que outro agente mexe agora, só ganhou o `enviar_codigo`.
- O botão "Emoji" sem a permissão some, mas a coluna dele fica: o campo não muda de estilo (seriam mais quatro estilos no tema).

## Pendências / próximos passos
- Compilar, rodar a bateria e as provocações; commitar e pôr o hash aqui, no `indice.md` e no `TODO.md`.
- As peças no rascunho (7.18).
- O "+" à mostra sem nenhuma permissão de anexo (o "Código" sozinho), como no web: decisão do responsável.
- O campo rico com as peças no meio do texto: FC-416 e IR-30 (pedido 21 ao Aylis).
- O grupo das bandeiras no seletor: IR-13 (pedido 11 ao Aylis).

# 2026-11-09 · 18 · Etapa 1.6: paleta, textos e componentes base

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.6; FC-104; GER-01, GER-03, GER-07; IR-31 (nova)
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
A 1.6 entrega o que toda tela vai usar, com as regras de cor e de texto conferidas por teste:
- a paleta do projeto completa;
- o catálogo de textos (`locales/pt-BR.json`);
- o avatar, a confirmação, a faixa de aviso e os estados Carregando/Vazio/Erro.

As referências são o web (`DialogoConfirmacao.vue`, `App.vue`, `ChatSidebar.vue`) e o Kotlin (`core/ui`: `Avatar.kt`, `Dialogos.kt`, `AvisosGlobais.kt`, `Estados.kt`).

## O que foi feito
- **Paleta** (`app/Conversa.ironproj`, pelo `set_project_setting` do MCP):
  - `ausente` (`#FFB300`, provisório, o do Android) e `presence_away` → `ausente`;
  - `danger_soft` → `erro/10` no claro e `erro/16` no escuro, o `erro` com transparência (sem cor nova), nas proporções do tema do Iron;
  - `docs/design/cores.md`: §7.2, §7.7 e §7.8, e as perguntas 18 (a cor do ausente) e 19 (o fundo do avatar igual ao do app, abaixo).
- **`app/rust/src/componentes/`** (arquivos novos):
  - `avatar.rs`, a classe `AvatarConversa`, registrada no `Ui` por `componentes::registrar` (no `montar` do `lib.rs`) e criada pelo código (`ui.create`), porque o catálogo da IDE só conhece as classes do Iron:
    - a inicial é o primeiro grafema (`unicode-segmentation`), maiúsculo; um emoji com tom de pele, família ou bandeira entra inteiro; o emoji do grupo fica no lugar da inicial; sem nome, "?";
    - a foto cobre o círculo (corta as sobras); se não se lê, volta para a inicial (`foto_falhou`);
    - as cores são `avatar_fundo` e `avatar_letra`, ou as próprias do controle;
    - a bolinha de presença tem o anel da superfície: `online`, `ausente`, `erro` (ocupado) ou `icone_discreto` (desconectado);
  - `dialogos.rs`: `confirmar` e `avisar`, sobre o form `frmConfirmacao`:
    - título, mensagem e os dois botões com texto trocável;
    - a variante perigo deixa o botão vermelho e põe o foco no "Cancelar";
    - o Esc e o X cancelam, o Enter aciona o botão com foco;
    - a altura acompanha a mensagem;
    - um diálogo novo responde "não" ao que estava aberto;
  - `faixa.rs`: a faixa de aviso no `Banner` do Iron (`Tom::Erro`/`Aviso`/`Informacao`). Fica até o ×, e uma mensagem nova toma o lugar da anterior, como no web;
  - `estado.rs`: o `PainelDeEstado`, um `frmEstado` embutido na tela (`create_in`), com `carregando`, `vazio`, `erro` ("Tentar de novo" quando a tela sabe tentar) e `mostrar(EstadoDaTela)`, que esconde o painel quando há conteúdo.
- **Forms novos**, criados pela IDE (MCP `iron-sessao`), com o código pelo `edit_code`:
  - `frmConfirmacao` (`forms/confirmacao.json`): fundo `superficie` (o cartão branco do web), "Cancelar" `flat` em `texto_secundario` e "OK" `accent`; `key_preview` com o `form_key_down` do Esc;
  - `frmEstado` (`forms/estado.json`): o `ProgressCircle` girando com o texto, e dois `EmptyState` (vazio e erro). Fundo `transparent`, para o cartão da tela aparecer por baixo;
  - `frmComponentes` (`forms/componentes.json`), a vitrine: os 7 avatares, os botões dos diálogos e da faixa, a resposta e os quatro estados num cartão. Nenhum menu leva a ela.
- **`app/locales/pt-BR.json`**: os 47 textos das telas de hoje, cada um com o valor igual ao texto. A lista é a mesma que a IDE junta no "Atualizar traduções" (propriedades de texto dos forms e `tr("...")` do código), mais os itens do menu da bandeja.
- **`app/rust/examples/vitrine.rs`**: abre a vitrine numa janela de verdade, clica nos botões pedidos (`--estado`, `--faixa`, `--dialogo`) e fecha sozinha (`--fechar-em`). Com a feature `dev` e o `IRON_SNAPSHOT`, grava a captura.
- **Testes:**
  - `app/rust/tests/componentes.rs` (8), com a vitrine sem janela:
    - avatares pintados num canvas que grava: a letra e o emoji, as cores da paleta, a bolinha de cada presença, a foto estragada voltando para a inicial e uma foto que se lê cobrindo o círculo;
    - a confirmação perigosa (textos, botão vermelho, foco no "Cancelar", fundo branco), o Esc e o Enter;
    - a comum com os textos trocados e o foco no confirmar;
    - o diálogo novo que responde "não" ao anterior;
    - o aviso só com "OK" (botão e Esc);
    - a faixa: aparece, uma nova toma o lugar, e o × clicado onde foi desenhado esconde e avisa a tela;
    - os estados, com o "Tentar de novo" clicado onde foi desenhado, e o `mostrar` com cada `EstadoDaTela`;
    - fechar libera a vitrine e os avatares;
  - `app/rust/tests/textos_e_cores.rs` (3): todo texto da interface está no catálogo com valor, e não sobra chave; nenhum setter de texto com literal; nenhum `#hex` nos forms e nenhum `Color::rgb`/`from_hex`/`"#…"` no código do app;
  - `tests/janela_principal.rs`: as cores novas na paleta (`presence_online`, `presence_away`, `danger_soft`);
  - `avatar.rs`: os testes do grafema (acento, tom de pele, família, bandeira, coração com seletor, nome vazio).
- **Dependências:** `unicode-segmentation` 1 no app (MIT/Apache); `regex` e `serde_json` (já no *workspace*) nos testes do app.
- **Gerado pela IDE:** as classes `Banner`, `EmptyState`, `Layout` e `ProgressCircle`, os três forms, o `mod.rs` e o `code-sync.json` ("Gerar código" depois dos ajustes, junção refeita e `rustfmt` do `generated/mod.rs`).
- **Docs:**
  - doc 09: a **IR-31** (P3), o que faltou no Iron para os componentes base, com os contornos já feitos no app;
  - doc 06 FC-104: como ficou;
  - `CLAUDE.md`: IR-01–IR-31;
  - `TODO.md`: a 1.6 marcada, os *hashes* da 1.5 (`b9c262c`) e a linha do estado.
- **Registro `2026-11-09-17`:** o campo "Commits".

## Como foi verificado
- `cargo test -p conversa`: 29 testes (6 de unidade, 8 da vitrine, 4 da janela principal, 5 da ponte, 3 da tela de exemplo e 3 de textos e cores).
- **Captura** (`IRON_SNAPSHOT`, exemplo `vitrine` com a feature `dev`). A primeira mostrou três problemas que o teste sem janela não via:
  - o `frmEstado` embutido pintava o fundo cinza dele por cima do cartão;
  - o diálogo era cinza com o "Cancelar" de borda, e o web usa um cartão branco com o "Cancelar" discreto;
  - a janela não fechava sozinha com o diálogo aberto (o exemplo agora cancela o diálogo antes).

  Depois dos ajustes, a captura mostra o cartão branco do estado, o diálogo branco (pixel `#FFFFFF` conferido) com o foco no "Cancelar", a faixa vermelha com o ×, e os avatares com a letra, os emojis, a foto do ícone e as bolinhas. O teste da vitrine passou a conferir o fundo branco do diálogo.
- `ferramentas/verificar.ps1`: os quatro passos ok (formatação, *clippy* `-D warnings`, testes e `cargo deny`), saída 0. O `unicode-segmentation` passou no `cargo deny` (MIT/Apache).

## Decisões
- **Classe e forms do app, e não os componentes do Iron, para avatar, confirmação e faixa.** O que falta no Iron foi para a IR-31 (P3). Nada foi mudado no Iron, então os testes do Iron não rodaram (regra combinada).
- **O canvas que grava não lê PNG nem guarda o texto no modo `core`.** O teste da vitrine põe o modo de texto `native` e uma foto RGBA. O desenho de verdade (modo `core`, PNG) é conferido pela captura.
- **O catálogo de textos é a lista do Iron**, e não uma lista nossa: `iron::project::i18n::texts`, a mesma do "Atualizar traduções" da IDE. O valor é o próprio texto acentuado: o pt-BR é a língua de origem. Os textos do web entram com as telas, do doc 03 §6.
- **Cliques do teste no lugar do desenho.** O × da faixa e o "Tentar de novo" são achados nas operações gravadas (o ícone mais à direita na cor discreta, o texto do botão) e clicados ali, como a pessoa faria, sem chamar o handler direto.

## Problemas no caminho
- O `rustfmt` do `generated/mod.rs` também formata os fontes dos forms (o `#[path]` leva até eles), e o `src/forms/componentes.rs` estava aberto na IDE. O editor foi igualado ao disco pelo `edit_code` (mesmo texto) antes de salvar. Nas próximas vezes, formatar os fontes abertos na IDE antes, pelo `edit_code`.
- O "Gerar código" trocou de novo a junção `app/.iron/sdk` para o SDK instalado; refeita para a `iron-conversa` (armadilha já no `CLAUDE.md`).
- O `fill` de um `Layout` não pinta nada (ele não tem fundo próprio). A faixa branca dos avatares na vitrine foi desfeita.
- O primeiro *clippy* pediu o `if let … && …` (`collapsible_if`) no Esc do `frmConfirmacao`; corrigido pelo `edit_code` e "Gerar código" de novo.

## Pendências / próximos passos
- `cores.md` §9, pergunta 19: o `AvatarFundo` é o mesmo `#F5F5F5` do fundo do app, e o círculo some quando o avatar fica direto no fundo (como no FMX; o web usa cinza). Decidir com a lista de conversas (Etapa 3).
- IR-31 (P3, etapa 9): os componentes do Iron no jeito do app; o `menu_items` da bandeja fora das traduções.
- 1.7: TLS correto.

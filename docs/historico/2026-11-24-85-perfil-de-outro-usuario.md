# 2026-11-24 · 85 · Etapa 8.8: o perfil de outra pessoa

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.8; FC-803 (AUT-10, AUT-11); 2.28 (o "Usuário desde"); 2.20 (a permissão `chamada_audio`); CON-16 (o bot)
- **Branch:** `rajada/2026-11-24-1-w15` (da base `rajada/2026-11-24-base`, `3235f83`; rajada 1, agente w15)
- **Commits:** `7d19f37` (o código, os testes, os textos e este registro) e o seguinte (as marcas do `TODO.md` e este campo)

## Contexto
O avatar do cabeçalho da direta não fazia nada ("o perfil da pessoa chega na Etapa 8"). O web abre o `UserInfoModal.vue` (a foto ou a inicial, o nome, "Email", "Telefone" e "Usuário desde", e o "Ver anexos" que leva à página dos anexos da conversa); o Kotlin tem a `FolhaPerfilUsuario` (`core/ui` `PerfilUsuario.kt`), com o "Ligar" (só com a permissão `chamada_audio` e nunca para bot) e a `FichaUsuario`/`fichaDaConversa` do `core/model` `Perfil.kt`, como o `resolverUsuarioDaConversa` do web. O contato já guarda o `criado_em` desde a 1.10 (2.28).

Rajada sem build: nada aqui foi compilado nem rodado. O agente do build compila, roda os testes e tira as fotos.

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/perfil_usuario.rs`, novo; a linha `pub mod perfil_usuario;` no `lib.rs`, depois do `perfil`):
  - `FichaUsuario` (≈ K `FichaUsuario`; W `UsuarioPopup`): o id, o nome, o e-mail e o telefone (`None` quando vazios ou só com espaços), a foto, o bot e o `criado_em`;
  - `ficha_da_conversa` (≈ K `fichaDaConversa`; W `resolverUsuarioDaConversa`): só na direta; os dados do contato do `destinatario_id`, com a foto do contato ou, sem ela, a da conversa (os contatos não trazem foto, doc 01 §5.1); sem o contato, o título e a foto da conversa (o id do outro, ou o da conversa);
  - `data_do_cadastro`: o `dd/mm/aaaa` fixo no fuso de cada instante (nunca o da localidade do Windows).
- **O form `frmPerfilUsuario`** (`app/forms/perfil_usuario/perfil_usuario.json`, novo; no `app/Conversa.aylisproj` sem criação automática, logo depois do `frmPerfil`): uma janela modal de 300 de largura, na `superficie`, com o × (`btnFecharPerfilUsuario`, `modal_result` `cancel`), o lugar do avatar de 160 (`lytFotoUsuario`, no meio do `lytAvatarUsuario`), o nome (`lblNomeUsuario`, 18 semibold, no meio), o quadro dos dados (`pnlDadosUsuario`, borda `divisor`, raio 12, `auto_size`) com as três linhas (`lytEmailUsuario`, `lytTelefoneUsuario`, `lytDesdeUsuario`: o rótulo 11 semibold no `texto_terciario` e o valor 14) e os divisores (`pnlDivisorEmailUsuario`, `pnlDivisorTelefoneUsuario`), e a faixa dos botões (`lytBotoesUsuario`): o "Ligar" (`btnLigarUsuario`, ícone `phone`, `modal_result` `yes`) e o "Ver anexos" (`btnVerAnexosUsuario`, `accent`, ícone `attach`, `modal_result` `ok`, escondido). Nada no tema: as cores e as bordas são as da paleta, no próprio form (como o quadro da mensagem do encaminhar).
- **A tela** (`app/rust/src/telas/perfil_usuario/`, novo; `pub mod perfil_usuario;` no `telas/mod.rs`):
  - `mod.rs`: o `PerfilNaTela` (os textos prontos: "Não informado" no que falta, o "Usuário desde" só com a data, o "Ligar" com a permissão e sem bot, o "Ver anexos" pela constante `COM_OS_ANEXOS_DA_CONVERSA`, hoje `false`);
  - `ligacao.rs`: `abrir` (a conversa da lista, os contatos e as permissões de agora; o `AvatarConversa` posto pelo código no `lytFotoUsuario`, com a inicial até a foto chegar pelos downloads e a miniatura de 256, como no Perfil; o foco no ×, para um Enter sem pensar não ligar; a altura da janela acompanha as linhas e os botões à mostra, `altura_da_janela`), `abrir_da_direta` (o handler do chat, com o núcleo do app), `aberta` e `fechar`. O fechar da janela decide pelo `ModalResult` do botão: `yes` liga na direta pelo `telas::chamada::ligar_na_conversa` (o mesmo do "Chamada de voz" do cabeçalho, 6.6), depois do fechar; `ok` (o "Ver anexos") só registra, até a 8.15; o resto só fecha.
  - `app/rust/src/forms/perfil_usuario/perfil_usuario.rs` (novo): o `Data` vazio e o `form_key_down` (com `key_preview`): o Esc fecha, depois do handler, como o encaminhar.
- **O chat** (compartilhado, o mínimo):
  - `app/rust/src/forms/chat/chat.rs`, `pnlAvatar_click`: na direta, `perfil_usuario::ligacao::abrir_da_direta`; no grupo, o "Dados do grupo" de sempre;
  - `app/rust/src/telas/chat/ligacao.rs`: o avatar com o cursor de mão também na direta (sem dica, como o web); o `fechar` do chat fecha o perfil aberto (uma linha, depois do encaminhar): a janela é modal e ficaria por cima do login no fim da sessão.
- **`app/locales/pt-BR.json`:** "Ligar", "Não informado", "O perfil não abriu.", "Telefone", "Usuário desde" e "Ver anexos", em ordem.

## Como foi verificado
Nada compilado nem rodado (rajada sem build). Só o `rustfmt --edition 2024` (a edição do *workspace*: as cadeias de `let` não passam na 2021) nos arquivos novos, sem erro de sintaxe, e o `--check` nos compartilhados que mudaram (sem diferença). Os JSON (o form, o `.aylisproj` e o catálogo) conferidos com o `node`; o catálogo segue em ordem.

Os testes escritos (para o agente do build rodar):
- **`conversa-modelo` (`perfil_usuario.rs`, 5):** a direta com os dados do contato e a foto da conversa; a foto do contato vence a da conversa, e o bot vem do contato; sem o contato, o perfil vem da conversa (e o id da conversa sem o outro); o grupo não tem perfil; a data do cadastro no fuso (em Brasília, a madrugada em UTC é o dia anterior).
- **`app/rust/src/telas/perfil_usuario/mod.rs` (3):** os textos do web com "Não informado"; sem a data, sem "Usuário desde"; o "Ligar" só com a permissão e nunca para bot.
- **`app/rust/tests/perfil_de_outro_usuario.rs` (novo, 4 sem janela e as fotos):** com o banco em memória e o servidor e o socket falsos (o "Ligar" vai ao servidor falso e o toque é o `LacoFalso`: nada toca e nenhuma chamada de verdade):
  - `o_avatar_da_direta_abre_o_perfil_com_os_dados_do_contato` (**o teste da linha "abrir pelo avatar na direta"**): a janela modal, o foco no ×, a inicial, o nome, o e-mail, o "Não informado" no terciário, o "15/03/2025", o "Ligar" à mostra e o "Ver anexos" escondido, a altura; outro abrir não abre outra; o Esc fecha sem ligar e o chat fica;
  - `o_ligar_do_perfil_fecha_a_janela_e_liga_na_direta`: o × fecha sem ligar; o "Ligar" fecha e manda o `PUT /chamada/iniciar {"tipo":1,"usuarios":[{"id":8},{"id":7}],"conversa_id":42}`;
  - `com_bot_ou_sem_a_permissao_nao_ha_ligar_e_sem_a_data_nao_ha_usuario_desde`: o bot sem a data e a conta sem a `chamada_audio`: sem "Ligar", sem a faixa dos botões, a linha do "Usuário desde" conforme a data, a altura menor;
  - `o_grupo_nao_abre_o_perfil_e_o_fim_da_sessao_fecha_a_janela`: o avatar do grupo abre o painel do grupo e não o perfil; o `abrir` no grupo dá `None`; o "Sair da conta" fecha o chat e a janela, e o login recebe o mouse;
  - `fotos_do_perfil_de_outro_usuario` (ignorado).
- **`app/rust/tests/chat.rs`:** o `a_direta_mostra_a_presenca_quem_digita_e_o_teclado_abre` esperava o cursor "default" e o clique sem nada; agora espera o cursor de mão, o perfil aberto pelo clique (que o teste fecha antes de seguir) e, como antes, o painel do grupo fechado.
- **Provocações:** não feitas (rajada sem build).

## Para o agente do build
- **O que o gerador vai criar:** o `frmPerfilUsuario` (`forms/perfil_usuario/perfil_usuario.json`, o módulo `perfil_usuario_perfil_usuario` em `generated/`), com os componentes `lytFecharPerfilUsuario`, `btnFecharPerfilUsuario`, `lytAvatarUsuario`, `lytFotoUsuario`, `lblNomeUsuario`, `pnlDadosUsuario`, `lytEmailUsuario`, `lblRotuloEmailUsuario`, `lblEmailUsuario`, `pnlDivisorEmailUsuario`, `lytTelefoneUsuario`, `lblRotuloTelefoneUsuario`, `lblTelefoneUsuario`, `pnlDivisorTelefoneUsuario`, `lytDesdeUsuario`, `lblRotuloDesdeUsuario`, `lblDesdeUsuario`, `lytBotoesUsuario`, `btnVerAnexosUsuario` e `btnLigarUsuario`; o handler `form_key_down`. Nenhum componente novo no `chat.json`.
- **APIs de que não tenho certeza:**
  - o `ModalResult` vindo do `modal_result` do botão no `ui.click` dos testes (o "Ligar" com `yes`); se o `yes` não chegar ao `on_close`, trocar por um handler `btnLigarUsuario_click` que guarde a ação no `Data` e feche pelo `Poster` (como o `form_key_down` do encaminhar);
  - o `ui.focused(form)` com o foco num `Button` (o ×): se o botão não aceitar o foco, tirar a linha do teste e deixar a janela sem foco, nunca pôr o foco no "Ligar";
  - o `Form::set_height` numa janela modal antes do `show_modal` e o `form.height(ui)` dos testes (a altura do cliente, como no `dialogos.rs`); o `auto_size` do `pnlDadosUsuario` com uma linha escondida (como os quadros do Perfil);
  - o `Label::text_color(ui)` devolvendo o nome da paleta (como no `sugestoes_de_pastas.rs`).
- **Conflitos prováveis na junção:** `app/Conversa.aylisproj` (o form novo depois do `frmPerfil`), `app/rust/src/telas/mod.rs` (a linha depois do `pastas`), `crates/conversa-modelo/src/lib.rs` (a linha depois do `perfil`), `app/locales/pt-BR.json`, `app/rust/src/forms/chat/chat.rs` (`pnlAvatar_click`), `app/rust/src/telas/chat/ligacao.rs` (o cursor do avatar e o `fechar`) e `app/rust/tests/chat.rs` (o trecho do avatar da direta).
- **Se a 8.15 (os anexos da conversa) entrou na mesma rajada:** ligar o "Ver anexos" no braço `ModalResult::Ok` do `ao_fechar` (`telas/perfil_usuario/ligacao.rs`), pôr `COM_OS_ANEXOS_DA_CONVERSA` em `true` (ou tirar a constante) e acertar a asserção "o Ver anexos espera a 8.15" do teste.
- **Testes a rodar:** `cargo test -p conversa-modelo perfil_usuario`; `cargo test -p conversa --lib perfil_usuario`; `cargo test -p conversa --test perfil_de_outro_usuario`; `cargo test -p conversa --test chat`; o `textos_e_cores` (os seis textos novos).
- **Fotos a tirar e olhar:** `cargo test -p conversa --test perfil_de_outro_usuario fotos -- --ignored` grava `target/fotos/perfil-de-outro-completo.png`, `perfil-de-outro-bot-sem-data.png` e as duas `-na-janela.png`. Conferir: o avatar redondo no meio, o nome sem corte, o quadro com as linhas e os divisores, a borda inteira (a altura calculada bate com o `auto_size`?), o "Ligar" na largura toda.

## Decisões
- **Uma janela modal própria** (o `UserInfoModal` do web é um modal por cima de tudo), e não um painel à direita como o "Dados do grupo": o perfil é só leitura e curto.
- **O "Ligar" do Kotlin** (o web não tem), com as mesmas regras do cabeçalho: a permissão `chamada_audio` e nunca para bot. Liga pelo mesmo caminho do "Chamada de voz".
- **O "Ver anexos" fica no form, escondido**, até a tela dos anexos da conversa (8.15): o lugar e o caminho estão prontos.
- **"Não informado" no terciário**, como o Kotlin (o web deixa na cor do texto).
- **O foco começa no ×**: o Enter fecha e nunca liga por engano.

## Pendências / próximos passos
- **"Ver anexos"** ⛔ a 8.15 (a tela dos anexos da conversa).
- O perfil também pelo avatar dos participantes do grupo e pelo nome na bolha: o web não abre por lá; fica fora desta linha.

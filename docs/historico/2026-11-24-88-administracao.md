# 2026-11-24 · 88 · Etapas 8.18 e 8.19: as Pessoas (usuários) e a telefonia de cada pessoa

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.18 (FC-815, CFG-11…14) e 8.19 (FC-817, SIP-06); 2.20 (as permissões `permissoes` e `sip`); S40 (as senhas do ramal não voltam). Reservados e **não usados**: IR-120, IR-121, S83.
- **Branch:** `rajada/2026-11-24-1-w18` (de `3235f83`; rajada 1, agente w18)
- **Commits:** `f3d97fe` (o código das duas, 8.18 e 8.19, juntas: o mesmo form e o mesmo ViewModel; com este registro) e o seguinte (as marcas do `TODO.md` e este campo)

## Contexto
A aba Pessoas › Usuários das Configurações (8.2) estava com o "Em desenvolvimento". No web ela é uma tela só (`ConfiguracaoUsuarios.vue`): o "Novo usuário" (pessoa ou bot, `PUT /usuario/novo`) e, embaixo, a lista das pessoas com o painel de cada uma (`ConfiguracaoAcessos.vue`), com as abas Acessos e Telefonia (SIP) (`ConfiguracaoSipUsuario.vue`, `GET`/`PUT`/`DELETE /sip/usuario`). O Kotlin não tem estas telas.

O pedido era a parte central: a lista e a edição das pessoas, com a telefonia de cada uma (8.19). Bots, Ferramentas e Conhecimento (o resto da 8.18) e o painel de acessos (8.12) ficaram para depois.

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/administracao.rs`, novo): `NovoUsuario` (o `completo` do web: a pessoa com nome, login, e-mail e senha de 4 a 72; o bot com nome, instruções até 8000 e a IA configurada; o `falta_a_ia` do aviso), `RamalNoFormulario` (os campos do web, ativo por padrão) e `problema_do_ramal` (o `problemaRamal` do web e do servidor, na mesma ordem, sem regex: ramal, usuário de autenticação, senha do ramal novo, domínio, WebSocket, TURN e usuário do TURN). O `Debug` dos dois esconde as senhas.
- **A rede** (`crates/conversa-rede`):
  - DTOs em `dto/sistema.rs` (depois do `PermissaoUsuarioDto` e do `SipDto`): `NovoUsuarioRequisicao` (sem a lista de permissões quando é o padrão: a vazia criaria a conta sem nenhuma, pegadinha 104; a senha como `Segredo`), `NovoUsuarioDto`, `SipUsuarioDto` (a visão do administrador: **sem campo de senha**, só `tem_senha`/`tem_senha_turn`; o `tem_ramal` do web) e `SalvarSipUsuarioRequisicao` (os opcionais `null`, as senhas `Segredo`);
  - rotas em `api.rs`, numa seção nova "Administração de pessoas" logo depois do `recursos`: `permissoes` (`GET /permissoes`), `cadastrar_usuario_novo`, `sip_do_usuario`, `salvar_sip_do_usuario`, `excluir_sip_do_usuario`;
  - *fixtures* `sip-usuario.json`, `sip-usuario-vazio.json` e `usuario-novo.json`, na tabela do `tests/desserializacao.rs`, com dois testes novos.
- **Os dados** (`crates/conversa-dados/src/administracao.rs`, novo): o `AdministracaoRepositorio` (as pessoas, criar, o ramal, salvar e excluir) e os pedidos puros `pedido_do_novo_usuario` e `pedido_do_ramal` (as senhas vazias vão `null` e mantêm as salvas; sem servidor TURN, nem usuário nem senha dele). No registro, só o id e o tipo; nada de senha. A resposta do `PUT /sip/usuario` sem ramal é `RespostaInvalida` (o "O ramal não foi salvo." do web).
- **A tela** (`app/rust/src/telas/administracao/`, novo; o form `app/forms/administracao/usuarios.json`, o `frmUsuarios`, com os handlers em `app/rust/src/forms/administracao/usuarios.rs`):
  - o `UsuariosViewModel` lê a lista a cada vez que a aba aparece (e no "Atualizar"), com o login, o "Usuário desde dd/mm/aaaa" (no fuso local) e o espaço usado; o bot com o selo "Bot" e sem o login;
  - "Novo usuário": o formulário do web (o "É um bot de IA" troca login, e-mail e senha pelas instruções; o aviso da IA desligada; o "Criar" só com tudo preenchido); cria com o padrão de permissões do servidor e diz "Conta de X criada (login y)." ou "Bot X criado.", e a lista lê de novo;
  - a pessoa aberta (o clique, o Enter ou o Espaço na linha) mostra, com a permissão `sip`, a "Telefonia (SIP)": ramal, senha, domínio, WebSocket, usuário de autenticação, nome de exibição, o TURN do PABX (servidor, usuário, senha) e "Ramal ativo"; "Criar ramal"/"Salvar ramal" conferem como o web antes de mandar; "Excluir ramal" confirma (a variante perigo do `frmConfirmacao`);
  - **as senhas nunca voltam à tela** (S40): os campos de senha ficam sempre vazios, com "Salva (vazio mantém)" quando há uma; depois de salvar, o campo esvazia; o form sai quando a aba sai (e com a seção), e as senhas digitadas não ficam num campo escondido;
  - sem a `sip`, o texto de que a telefonia pede a permissão, e o ramal nem é pedido.
- **As Configurações** (`app/rust/src/telas/configuracoes/mod.rs` e `ligacao.rs`, `app/forms/configuracoes/configuracoes.json`): a aba Usuários tem a tela dela (o `lytAbaUsuarios` com o `pnlUsuariosEmbutido`, logo depois do `lytAbaRegistro`), e o `frmUsuarios` entra quando ela aparece e sai quando ela sai (também no `sair_da_secao`). O teste das Configurações (`app/rust/tests/configuracoes.rs`) passou a esperar "usuários" no lugar do "em desenvolvimento".
- **`app/Conversa.aylisproj`:** o `frmUsuarios`, logo depois do `frmPerfil`.
- **`app/locales/pt-BR.json`:** os textos do web (o formulário, as mensagens do ramal, os avisos), em ordem.
- Nada no tema: só estilos que já existiam (`secao_configuracoes`, `accent`, `perigo`, `chave`, `item_lista`) e as cores da paleta (`danger_soft`, `success_soft`, `item_selecionado`).

## Como foi verificado
**Sem build** (rajada 1: ninguém compila). Só o `rustfmt` nos arquivos `.rs` mexidos e o `JSON.parse` dos forms e do `.aylisproj`. Os testes foram escritos e não rodaram:
- `conversa-modelo`: `administracao::testes` (5: o novo completo da pessoa e do bot, as senhas fora do `Debug`, a ordem das conferências do ramal, o ramal salvo com a senha vazia);
- `conversa-rede`: `dto::sistema::testes::as_senhas_da_administracao_nao_aparecem_no_debug_e_o_padrao_nao_vai`; `tests/desserializacao.rs` (`sip_do_usuario_na_visao_do_administrador_sem_as_senhas`, `usuario_novo_criado_pelo_administrador` e a tabela das *fixtures*);
- `conversa-dados`: `administracao::testes` (2: os pedidos) e `tests/administracao.rs` (4, com o servidor falso: as pessoas, o novo sem a lista, o ramal e o `{}`, salvar e excluir);
- `app`: `telas::administracao::testes` (3) e `tests/usuarios.rs` (5 sem janela e as fotos, ignoradas: `fotos_das_pessoas`).

Provocações: não feitas (rajada sem build).

## Decisões
- **O padrão de permissões do servidor** no "Novo usuário": a escolha dos acessos na criação (as caixas do web) fica com o painel de acessos da 8.12; o servidor dá o mesmo que o web marca por padrão (a pessoa com todas as de uso, o bot com o básico). Por isso a lista `permissoes` não vai (a vazia criaria a conta sem nenhuma).
- **Sem a foto** no "Novo usuário" por enquanto (o web sobe o avatar só ao criar): fica com a nota na linha.
- **Os textos de erro** vêm do servidor quando ele escreve para a pessoa (`texto_do_servidor`), senão os padrões do web ("Erro ao criar o usuário", "Erro ao salvar o ramal"...).
- O ramal mexido no próprio administrador não refaz o registro SIP deste app (o `atualizarProprio` do web): a telefonia do desktop é a Etapa 9.

## Pendências
- 8.18: Bots, Ferramentas e Conhecimento (as telas e os DTOs de `/bots`, `/bot*`, `/ferramentas*`, `/conhecimento/*`); a foto no "Novo usuário"; o **Teste** com a conta administradora (👤).
- 8.12: o painel de acessos da pessoa (as caixas das permissões) entra no `frmUsuarios`, ao lado da telefonia.
- 8.19: o **Teste** continua ⛔ (a aba Voip é o FC-900, Etapa 9).

## Para o agente do build
- **Gerar o código** (`aylis-tool generate app/Conversa.aylisproj`): o form novo `frmUsuarios` (`forms/administracao/usuarios.json`) e os componentes novos `lytAbaUsuarios` e `pnlUsuariosEmbutido` no `frmConfiguracoes`. Handlers do `frmUsuarios`: `btnNovoUsuario_click`, `btnAtualizarUsuarios_click`, `btnCancelarNovo_click`, `btnCriarUsuario_click`, `swtBotNovo_change`, `edtNovo_change` (os quatro `Edit` e o `Memo` do novo), `btnSalvarRamal_click`, `btnExcluirRamal_click`, `lstUsuarios_bind`.
- **APIs de que não tenho certeza:** o `on_change` do `Memo` com o mesmo handler dos `Edit`; o `set_placeholder` do `Edit` gerado; o `ScrollBox` (`scrRamal`) com `set_visible`; o `"checked": true` no JSON do `Switch`; o `Estado::atual()` das permissões (`nucleo.permissoes().de_uso().atual()`); o `VirtualList::item` com a linha à mostra no teste (a janela de 1280×860).
- **Testes a rodar:** `cargo test -p conversa-modelo administracao`, `cargo test -p conversa-rede --test desserializacao` e `--lib`, `cargo test -p conversa-dados --test administracao` e `--lib administracao`, `cargo test -p conversa --test usuarios`, `--test configuracoes` e `--lib administracao`.
- **Fotos:** `cargo test -p conversa --test usuarios fotos -- --ignored` (`pessoas.png`, `pessoas-ramal.png`, `pessoas-ramal-recusado.png`, `pessoas-novo-usuario.png`, `pessoas-novo-bot.png`); também a `configuracoes-usuarios.png` do teste das Configurações (agora sem o "Em desenvolvimento"). Conferir: a lista de 320 de largura com o painel ao lado; o formulário do ramal em duas colunas cabendo no painel (o `ScrollBox` rola o resto).
- **Arquivos em comum:** `api.rs` (seção nova depois do `recursos`), `dto/sistema.rs`, `tests/desserializacao.rs` (a tabela e dois testes depois do `sip_vazio_do_dono_e_com_o_turn_do_pabx`), os `lib.rs` do modelo e dos dados (a linha do módulo em ordem), `telas/mod.rs`, `configuracoes.json`, `configuracoes/ligacao.rs` e `mod.rs`, `tests/configuracoes.rs`, `Conversa.aylisproj` e `pt-BR.json`. Se outro agente da rajada também criar a rota `GET /permissoes` (8.11/8.12), fica uma só (`permissoes`).

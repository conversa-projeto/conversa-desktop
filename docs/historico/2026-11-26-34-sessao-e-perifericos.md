# 2026-11-26 · 34 · Chamadas e dispositivos › Sessão e periféricos e › Permissões do Windows

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** TODO 8.20 (FC-818, CFG-03, DSK-30), 8.9 (FC-806, CFG-04), 6.14 (a escolha lembrada), 8.2 (a sub-aba nova); IR-128, IR-129
- **Branch:** `lote/2026-11-26-r8-b`
- **Commits:** (preencher)

## Contexto
A aba Chamadas e dispositivos › Sessão e periféricos estava com o "Em desenvolvimento" (8.2). O web tem, no menu Dispositivos, duas sub-abas: "Sessão e periféricos" e "Permissões do navegador". Aqui, a segunda é a **Permissões do Windows**, no mesmo menu (a 8.9). Os crates são o `2026-11-26-33`.

## O que foi feito
- `app/forms/configuracoes/dispositivos.json` (novo, `frmDispositivos` no `.aylisproj`): a tela inteira no form, com as duas partes:
  - **Sessão atual** ("Informações do computador autenticado neste momento.", o "Ativo"), com "Dispositivo", "Modelo", "Sistema" e "Plataforma": os valores do `PATCH /dispositivo` (2.3, `conversa_sistema::computador::descricao().nos_limites()`).
  - **Dispositivos de mídia** com o "Atualizar lista" ("Atualizando..." enquanto lê) e uma `VirtualList`: por tipo, o título, o "Padrão do Windows" ("A primeira câmera do Windows" na câmera), os periféricos com a etiqueta "Padrão" (azul) ou "Comunicação" (cinza) e o ✓ com a borda azul no escolhido; o tipo vazio diz "Nenhum…"; o escolhido desligado fica com a borda tracejada e "(desligado: vale o padrão até ele voltar)", sem clique.
  - **Permissões do Windows** (o texto do web): Microfone, Câmera e Notificações, cada um com o selo do web ("Concedida", "Negada", "Indisponível"), a chave do Windows que bloqueia ("Bloqueada porque os aplicativos da área de trabalho não podem acessar.") e o "Abrir no Windows"; o "Conferir de novo" ("Verificando permissões...").
- `app/themes/conversa-claro.json`: `Panel.campo_da_sessao`, `Panel.periferico`, `Panel.periferico_escolhido`, `Panel.periferico_ausente`, `Badge.padrao`, `Badge.comunicacao`, `Badge.permitida`, `Badge.negada`, `Badge.nao_conferida`, só com os nomes da paleta.
- `app/forms/configuracoes/configuracoes.json`: a sub-aba `btnAbaPermissoes` ("Permissões do Windows", depois da "Sessão e periféricos") e o `lytAbaDispositivos` com o `pnlDispositivosEmbutido`.
- `app/rust/src/telas/configuracoes/mod.rs`: a `Aba::Permissoes` (sempre à mostra, "Notificações, microfone e câmera"); as duas abas com tela. `ligacao.rs`: o form embutido a cada vez que uma delas aparece, com a parte dela, e solto quando sai (também com a seção).
- `app/rust/src/telas/configuracoes/dispositivos/` (novo): o `ListaDosPerifericos` (o `PerifericosDoSistema` junta o `aylis-media` e os papéis do Windows; o `SemPerifericos` é o do app sem o `main`), os textos e os estilos; o `ligacao.rs` lê a lista e as permissões fora da thread da tela (a leitura velha não entra), preenche as linhas pelo `VirtualList::part` (o acesso tipado), e o clique, o Espaço e o Enter escolhem pelo `Nucleo::perifericos`. Os handlers no `src/forms/configuracoes/dispositivos.rs`.
- `app/rust/src/telas/permissoes.rs` (novo): o leitor no `Ui`, a última leitura (fora da tela, pelo `spawn_blocking`), o aviso e o `abrir_a_pagina` (o `AppLink::open_url` do Aylis, o `ShellExecute` do `ms-settings:`). O uso dele no momento de gravar, chamar e no toast é o `2026-11-26-35`.
- **A escolha aplicada**: `app/rust/src/lib.rs` (o `usar_os_aparelhos_do_sistema` põe o `ConfigDaGravacao::escolhido`, com o `MicrofoneEscolhido` e o `Nucleo::perifericos`, a lista do sistema e o leitor das permissões); `telas/chat/gravacao.rs` (o `escolhido`); `telas/camera/ligacao.rs` (a foto abre na câmera escolhida, se ligada). Os sons já tocam na saída escolhida (o `saida_dos_sons`, 5.2). A chamada fica para a 6.14 (o lote A faz a mídia).
- `app/locales/pt-BR.json`: os textos novos, acentuados (os do web com os acentos: "Sessão atual", "Padrão", "Comunicação", "Concedida"...).
- `app/rust/tests/configuracoes.rs`: a sub-aba nova no passeio, nas fotos e no menu sem permissões (que agora mostra as duas sub-abas que não pedem permissão).

## Como foi verificado
- `app/rust/tests/dispositivos.rs` (3 sem janela e as fotos), com a lista falsa, as `PermissoesFalsas` e os links falsos (nada lista os aparelhos de quem roda, nada lê a Privacidade do Windows, nada abre o microfone):
  - `a_sessao_atual_e_a_lista_com_as_etiquetas_do_web`;
  - `escolher_o_microfone_guarda_vale_na_gravacao_e_o_desligado_vai_no_padrao` (o clique e o Enter escolhem, o ✓ e o estilo, a gravação abre o escolhido e, desligado, o padrão; a linha do desligado; o "Padrão do Windows"; as preferências);
  - `as_permissoes_mostram_o_estado_e_cada_botao_abre_a_pagina_do_windows`.
- `configuracoes.rs` e os testes de unidade de `telas::configuracoes`.
- Provocações: ver o registro `2026-11-26-36`. Fotos: idem.

## Decisões
- As duas sub-abas num form só, como o Sistema e a Inteligência artificial (8.17): a mesma classe de tela, cada uma com a parte dela.
- A lista lê de novo a cada vez que a aba aparece (os periféricos mudam fora do app) e no "Atualizar lista"; o web lê ao abrir as Configurações.

## Pendências / próximos passos
- ⚠️ 👤 escolher outro microfone e ouvir a gravação e a chamada (alguém fala e ouve): o responsável.
- 6.14: a escolha na chamada, quando a mídia real existir.

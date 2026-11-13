# 2026-11-13 · 08 · Etapa 2.20: as permissões de uso

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-814; TODO 2.20; GER-09
- **Branch:** `iron`
- **Commits:** `79cce5e` (o código, os testes e os docs); as marcas no `TODO.md` e este campo no commit seguinte

## Contexto
É o 20º item da Etapa 2. O servidor tem permissões por pessoa (doc 01 §13.1): as de uso (anexos, reagir, responder, criar grupo, chamadas…) e as de administração. Ele confere cada uma na rota e responde 403 "Você não tem permissão para: …"; o web e o Kotlin, além disso, escondem ou travam o que a pessoa não pode. Até aqui o desktop não lia as permissões: tudo aparecia, e só o 403 avisava (a mensagem do servidor já aparece desde a 1.12, pelo `ErroApi`).

Referências:
- **Web:** `auth.pode` e `utils/permissoesUso.ts` (tudo pode enquanto não carregou; a mensagem dos anexos barrados).
- **Kotlin:** `core/model` `PermissoesDeUso.kt` (+ teste), o `CodigoPermissao` do `Sistema.kt`, o `SistemaRepositorio.permissoesDeUso` (lê ao entrar e ao voltar à frente) e o `core/ui` `PermissoesDeUsoLocal.kt`.
- **Contrato:** `GET /usuario/permissoes` (doc 01 §4, linha 47; a chamada já existia no `conversa-rede`, `ConversaApi::minhas_permissoes`).

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/permissoes.rs`, novo):
  - `codigo`: os códigos do servidor, um `const` por permissão;
  - `PermissoesDeUso`: `None` enquanto não carregou (tudo pode); `carregadas`, `carregou`, `pode` e `algum_anexo`;
  - `codigo_do_anexo`: a permissão que um anexo pede, como o servidor confere no `PUT /mensagem` (imagem; áudio e a gravação; figurinha; vídeo pelo `mime` ou pela extensão do `EXTENSOES_VIDEO` do servidor; senão, arquivo), e `anexos_barrados`, sem repetir e na ordem do web, para a mensagem da Etapa 4.
- **A leitura** (`crates/conversa-dados/src/permissoes.rs`, novo, `PermissoesRepositorio`):
  - o `de_uso()` é um `Estado<PermissoesDeUso>`;
  - uma tarefa lê no começo de cada sessão e a cada volta da janela escondida. A sessão nova (ou o fim dela) volta ao padrão antes de ler: outra conta não herda;
  - a sessão que muda no meio da leitura larga a leitura (`select!` com o `changed()` do usuário na frente): a conta seguinte não espera a resposta, nem o prazo, da anterior, e as da anterior não chegam depois;
  - sem resposta, fica o que já se sabia (a linha `WARN` vai ao registro), e a próxima volta da janela tenta de novo;
  - a volta da janela chega por um contador (`janela_voltou`), e não pelo "à mostra" da `SituacaoDoApp`: o esconder e o mostrar seguidos chegariam juntos ao `watch` como um "à mostra" só, e a volta se perderia (o primeiro rascunho fazia assim, e os dois testes da volta pegaram).
- **O núcleo** (`crates/conversa-dados/src/nucleo.rs`):
  - o `ConfigDoNucleo::ler_as_permissoes`, ligado no `do_sistema` (o app) e desligado no padrão (os testes que não são desta leitura: o servidor falso entrega a resposta da fila a uma rota que o `despachar` não atende, e um pedido a mais tiraria a resposta de outro);
  - o `Nucleo::permissoes()`;
  - o `definir_janela_visivel(true)` de uma janela que estava escondida avisa o repositório.
- **A lista** (`app/rust/src/telas/conversas/ligacao.rs`): uma ponte do `de_uso()` esconde o "Novo grupo" (`btnNovoGrupo`) sem a `grupo`, como o web.
- **Os docs:** o GER-09 no doc 05 (🟡 2.20) e o FC-814 no doc 06 ("Como ficou").

## Como foi verificado
- O modelo, 3 testes (os casos do `PermissoesDeUsoTest.kt`): antes de carregar tudo pode e, carregadas, só as da lista (vazia: nada); o código de cada anexo (a extensão em maiúsculas, o `mime` de vídeo sem extensão, "mp4" sem ponto é arquivo); os barrados sem repetir, na ordem do web.
- `crates/conversa-dados/tests/permissoes.rs` (novo), 4 testes pelo núcleo com o servidor falso:
  - sem sessão, nada é pedido e tudo pode; a sessão lê as dela; o "Sair da conta" volta ao padrão, e a conta seguinte lê as dela;
  - a janela que já estava à mostra não lê; escondida, não lê; a que volta lê, e o que mudou vale; com o servidor fora (500), fica o que já se sabia;
  - a leitura presa da conta anterior (o servidor segura o corpo por 3 s) não segura a da seguinte, e as dela não voltam no fim do prazo;
  - com a leitura desligada, nenhum pedido.
- `app/rust/tests/permissoes_de_uso.rs` (novo), sem janela, com o núcleo de verdade: sem a `grupo`, o "Novo grupo" some; o administrador libera, a janela escondida volta, e ele aparece. O 403 de uma criação forçada já estava provado em `criar_grupo.rs` (`sem_a_permissao_a_mensagem_do_servidor_e_o_esc_fecha`).
- Os testes da bandeja (núcleo e app), da minha presença e da criação de grupo, que passam pelo `definir_janela_visivel`.
- **As provocações** (`provocar220.js`, no rascunho da sessão): 20, todas pegas por um teste (nenhuma por erro de compilação), com o fonte de volta (data nova e hash conferido) a cada uma:
  - **no modelo (8):** antes de carregar nada pode; carregadas, tudo pode; nunca carregou; o "algum anexo" que pede todos; a extensão em maiúsculas; o `mime` de vídeo ignorado; a gravação como arquivo; os barrados fora da ordem do web;
  - **no repositório (5):** a sessão trocada que não larga a leitura; a que segue para a espera sem ler a nova; a sessão nova que herda as da anterior; a volta que não lê; a falta de resposta que apaga o que se sabia;
  - **no núcleo (4):** a volta que não avisa; a janela já à mostra que lê de novo; a escondida que lê; a leitura desligada que lê;
  - **na lista (3):** o "Novo grupo" sempre à mostra; o código errado (`reagir`); a ponte que não liga.
- `ferramentas\verificar.ps1`: tudo certo em 353 s (a formatação, o *clippy*, a produção sem `unwrap`, os 617 testes do workspace com os do app e o `cargo deny`). Antes, um `cargo clean` (o disco tinha 9,8 GB livres; depois, 11,7 GB; no fim do `verificar`, 7,2 GB). Mais cedo na mesma etapa, outro `cargo clean` com 3,6 GB livres (8,3 GiB de `target/`).

## Decisões
- **Tudo pode enquanto não carregou**, como o web e o Kotlin: o servidor confere de qualquer jeito, e esconder tudo até a resposta faria a tela piscar a cada sessão.
- **Ler de novo quando a janela volta** (e não a cada foco): é o "voltar à frente" do Kotlin no desktop. O foco de uma janela que já estava à mostra não muda nada; a janela que passou um tempo na bandeja ou minimizada pode ter perdido uma mudança do administrador. As Configurações (Etapa 8) leem de novo ao abrir e depois de conceder ou retirar.
- **A leitura ligada por configuração**, e não sempre, como o `aparelho` do `PATCH /dispositivo` (2.3): um pedido automático novo tiraria dos testes que não são dele as respostas da fila do servidor falso.
- **A conferência fica com cada tela**: o TODO pede "em cada tela que nascer depois desta". Nesta etapa só a lista tem uma ação com permissão (o "Novo grupo"); os anexos, as respostas, as reações e as chamadas conferem quando as telas delas nascerem.

## Pendências / próximos passos
- ⚠️ 👤 O aceite no servidor de desenvolvimento: copiar a `permissao_usuario`, tirar uma permissão de uma conta de teste, ver o botão sumir e o 403 numa ação forçada, e restaurar no `psql` (mexe no banco compartilhado).
- A conferência de cada ação nas telas das Etapas 3 a 8 (anexos e a mensagem dos barrados na 4, chamadas na 6, perfil e Configurações na 8); o perfil que manda só as chaves que mudaram (Etapa 8).

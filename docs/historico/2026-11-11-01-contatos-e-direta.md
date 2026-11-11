# 2026-11-11 · 01 · Etapa 2.8: contatos e conversa direta

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-210; TODO 2.8; CON-06, CON-11; S8
- **Branch:** `iron`
- **Commits:** (preencher); as marcas do TODO no commit seguinte

## Contexto
É o oitavo item da Etapa 2: o que a "Nova conversa" (2.9) e o @ vão usar.
- **Os contatos:** a cópia local de `GET /usuario/contatos` já existia (1.15), mas só para a ressincronização e o WS 66. Nenhuma tela a lia.
- **A conversa direta:** o servidor não procura a direta que já existe ao criar (S8). Ele cria a conversa e põe os membros em pedidos separados, e uma falha no meio deixa a conversa pela metade.

Referências:
- **Kotlin (`reescrita`):**
  - `core/data` `ContatosRepositorio.kt` (`observarOutros`, `observarEu`);
  - `ConversasRepositorio.kt` (`obterOuCriarDireta`) e os casos da direta no `ConversasRepositorioTest.kt`;
  - `core/model` `ListaConversas.kt` (`diretaCom`).
- **Web:** `stores/chat.ts` (`obterOuCriarConversaDireta`): procura a direta, cria com `descricao ''`, põe a pessoa e o contato e recarrega.
- **Contrato:** doc 01 §11.3 (`PUT /conversa`), §11.4 (`PUT /conversa/usuario`); doc 08 S8.

## O que foi feito
- **`conversa-rede`** (`api.rs`):
  - `criar_conversa` (`PUT /conversa`);
  - `incluir_membro` (`PUT /conversa/usuario`). Quem já é membro recebe a linha que existe, sem erro.
- **`conversa-modelo`** (`lista.rs`): `direta_com`, a direta com o contato (`tipo` 1 e o `destinatario_id` dele). A arquivada também conta: abrir a direta com a pessoa não cria outra.
- **`conversa-dados`:**
  - `contatos.rs`: o `ContatosRepositorio` segue o banco, como as conversas da 2.6. Cada escrita na tabela `contato` relê a lista, que sai de dois jeitos:
    - os **outros** (`assinar_outros`, `outros`), sem o próprio usuário e por nome;
    - o **próprio** (`eu`), para o "Usuário desde" do Perfil.
  - `sincronizacao.rs`: uma tarefa relê os contatos do banco ao começar e a cada troca de sessão. Assim, outra conta no mesmo banco não aparece como contato de si mesma.
  - `conversas.rs`, o `obter_ou_criar_direta(contato)`:
    - a direta que já está na lista volta sem nada ir ao servidor;
    - senão, ele cria a conversa (`descricao ""`, `tipo` 1), põe a pessoa e o contato, nessa ordem, e recarrega a lista;
    - se a criação falha, volta `ErroDaDireta::Api` e nada fica no servidor;
    - se um dos membros não entra, volta `ErroDaDireta::Incompleta { conversa_id, erro }` (S8). A conversa criada fica guardada por contato, e a próxima tentativa só põe os membros nela, sem criar outra;
    - sem sessão, volta `ErroDaDireta::SemSessao`;
    - o fim da sessão esquece as incompletas.
  - `mapeadores.rs`: `entidade_para_contato`.
  - `nucleo.rs`: `Nucleo::contatos()`, que existe com o banco. O usuário da sessão é criado antes das conversas, que o usam.

## Como foi verificado
- `crates/conversa-modelo/src/lista.rs`, 1 teste: a direta é a do destinatário, mesmo arquivada; o grupo e a direta de outro contato não contam.
- `crates/conversa-dados/tests/contatos_e_direta.rs` (novo), 5 testes, com o banco e o servidor falso:
  - **os contatos:** vêm do banco sem o próprio usuário, e o próprio sai pelo `eu`. Outra conta entra: o próprio passa a ser o novo. Sair da conta esvazia a lista;
  - **a direta que existe:** volta sem nenhum pedido;
  - **a direta nova:** os pedidos saem na ordem (o `PUT /conversa` com `{"descricao":"","tipo":1}`, a pessoa, o contato e o `GET /conversas`), e a direta entra na lista com o nome do contato. Abrir de novo não cria outra;
  - **a falha no segundo `PUT`** (a conexão cai no do contato): volta incompleta com a conversa 99, sem recarga. A nova tentativa só põe os dois membros na 99, sem outro `PUT /conversa`;
  - **a falha ao criar:** nada de membros, e a próxima tentativa cria do começo. Sem sessão, nada sai.
- Provocações (`provocar28.js` no rascunho da sessão), cada uma desfeita com a data nova. As 6 foram pegas:
  - a direta sem procurar a existente;
  - o contato antes da pessoa;
  - sem guardar a incompleta;
  - sem recarregar depois de criar;
  - os contatos com o próprio usuário;
  - sem reler os contatos na troca de sessão.
- `ferramentas\verificar.ps1`: tudo certo (formatação, *clippy*, produção sem `unwrap`, 510 testes, `cargo deny`).

## Decisões
- **Os contatos só existem com o banco**, como no Kotlin, onde eles vêm do DAO. Sem banco, `Nucleo::contatos()` é `None`, e a "Nova conversa" (2.9) fica sem a lista.
- **A direta incompleta é terminada, e não refeita.** O web e o Kotlin só devolvem o erro, e a próxima tentativa cria outra conversa (a primeira fica órfã no servidor). Aqui, a conversa criada fica guardada (só na memória, até o fim da sessão), e a nova tentativa põe os membros nela. O `PUT /conversa/usuario` de quem já é membro não dá erro, então repetir a pessoa não atrapalha.
- **O aviso na tela vem com a "Nova conversa" (2.9)**, que é quem abre a direta. O núcleo já diz qual foi a falha (`ErroDaDireta`), e o texto do erro da API sai pelo `mensagens::erro_api` do app.

## Pendências / próximos passos
- 2.9: a "Nova conversa", com o aviso da direta incompleta e o "Tentar de novo".
- S8 (servidor): `PUT /conversa/direta {usuario_id}`, que devolveria a existente ou criaria de uma vez.

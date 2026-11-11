# 2026-11-11 · 02 · Etapa 2.9: o "Pesquisar..." e a "Nova conversa"

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-206; TODO 2.9; CON-02; S8 (o aviso da direta da 2.8)
- **Branch:** `iron`
- **Commits:** (preencher); as marcas do TODO no commit seguinte

## Contexto
É o nono item da Etapa 2. A lista (2.6) já mostrava as conversas e as seções. Faltava procurar nela e começar a conversa com quem ainda não tem direta. A 2.8 deixou o núcleo pronto (os contatos e o `obter_ou_criar_direta`), mas sem a tela e sem o aviso da direta pela metade.

Referências:
- **Web** (`components/ChatSidebar.vue`), a primeira:
  - o "Pesquisar..." no topo da lista;
  - com termo, todas as conversas numa lista só, sem as seções, e a arquivada com a etiqueta "Arquivada" (`itensLista`, `conversasFiltradas`);
  - a "Nova conversa" só com termo: os contatos sem direta que combinam pelo nome, login ou e-mail (`contatosSemConversa`), com a bolinha de presença;
  - o clique no contato limpa a busca e abre a direta (`selecionarContatoNovaConversa`).
- **Kotlin (`reescrita`):**
  - `core/model` `ListaConversas.kt`: `normalizarBusca` (NFD, sem as marcas Mn, minúsculas), `conversaCombina` (o título e a prévia de texto) e `contatoCombina`; os casos do `ListaConversasTest.kt`;
  - `feature/conversas` `ConversasViewModel.kt` (o termo, a lista com termo) e `NovaConversa.kt` (o `abrindo`, o erro como evento).
- **Contrato:** doc 03 CON-02 e CON-06; doc 08 S8 (o contorno: mostrar a falha e oferecer "tentar de novo").

## O que foi feito
- **`conversa-modelo`** (`lista.rs`):
  - `normalizar_busca`: sem as pontas, a NFD e sem a categoria Mn (o acento, o til, a cedilha), em minúsculas. "Conceição" e "CONCEICAO" ficam iguais;
  - `conversa_combina` e `contato_combina`, como no Kotlin;
  - `buscar(conversas, contatos, termo)`: com termo, as conversas que combinam na ordem da lista (as arquivadas e as da ligação junto) e os contatos sem direta que combinam; com o termo em branco, `None`, e a lista volta às seções.
  - Dependências: o `icu_normalizer` e o `icu_properties`, que já vinham pelo `url` (o `idna`), com os dados embutidos. O `Cargo.lock` só ganhou as ligações, sem pacote novo.
- **App, a tela** (`forms/conversas/conversas.json`, tudo no form):
  - `lytBusca` com o `edtBusca` ("Pesquisar...", estilo `busca` do tema: o fundo, a borda `divisor`, raio 16 e a borda `primaria` com o foco);
  - na linha da conversa, o `pnlArquivada` com o `lblArquivada` ("Arquivada", em maiúsculas pelo `text_case`, como o web), entre o grupo e o alfinete;
  - o `pnlSecaoNova` ("Nova conversa" e o traço, que não recolhe) e o `pnlContato` (o avatar, que o código põe como o da conversa, e o nome).
  - Tema (`themes/conversa-claro.json`): o `Edit.busca`. Textos: os do form e os do aviso no `locales/pt-BR.json`.
- **App, o ViewModel** (`telas/conversas/mod.rs`):
  - o termo no `ControleDaLista` (`definir_termo`) e os contatos do `ContatosRepositorio` nas entradas da lista (sem o banco, nenhum);
  - `montar_linhas`: com termo, a lista da `buscar`, a etiqueta nas arquivadas e, se houver contato, o cabeçalho e os contatos (`LinhaDaLista::NovaConversa` e `Contato`, com a presença);
  - `montar_estado`: sem conversas, a busca que acha um contato mostra a lista (a conta nova começa a conversar por ela);
  - `abrir_contato`: uma direta por vez (`abrindo`, como o Kotlin), pelo `obter_ou_criar_direta`. O fim sai como evento: `DiretaAberta` ou `FalhaNaDireta` (o nome, o texto do erro e se ficou pela metade). Sem sessão, nada.
- **App, a ligação** (`telas/conversas/ligacao.rs`):
  - cada linha mostra só o painel do tipo dela, e as alturas vêm do form (`Alturas`: a do item, a da seção, a da "Nova conversa" e a do contato);
  - o clique no contato limpa o "Pesquisar..." e abre a direta;
  - o aviso da falha: "Não foi possível abrir a conversa", com o erro e, na incompleta, "A conversa com {nome} foi criada, mas não ficou pronta."; o "Tentar de novo" chama o `abrir_contato` de novo, que termina a mesma conversa (2.8).
- `forms/conversas.rs`: o `edtBusca_change`. `app/rust/Cargo.toml`: o `conversa-banco` nas dependências de teste.

## Como foi verificado
- `crates/conversa-modelo/src/lista.rs`, 4 testes novos:
  - a normalização (os acentos compostos e os decompostos, o emoji, as pontas);
  - os dois do Kotlin (o filtro por título e prévia; o do contato por nome, login e e-mail), mais a menção resumida e a imagem fora da prévia;
  - a `buscar`: a fixada primeiro, a arquivada e a da ligação junto, o contato com direta de fora e o termo em branco.
- `app/rust/src/telas/conversas/mod.rs`, 2 testes novos: a lista com termo (a etiqueta, a "Nova conversa" com a presença, sem cabeçalho quando nenhum contato combina, a volta às seções) e o estado (a conta sem conversas acha o contato; a busca sem resultado deixa a lista vazia).
- `app/rust/tests/busca_e_nova_conversa.rs` (novo), 3 testes sem janela, com o banco em memória e o servidor falso:
  - **o filtro:** "PROJÉTO" acha o "Projeto" e a Carla pelo e-mail; "conceicao" acha a Conceição; a arquivada aparece com a etiqueta; o Bruno, que tem a direta, não entra na "Nova conversa"; "ana" acha a prévia "oi @Ana" e nunca a própria conta; sem resultado, a lista vazia; os espaços voltam às seções;
  - **o clique:** limpa a busca, cria a direta (a pessoa e o contato, nessa ordem) e ela entra na lista; depois, a busca acha a conversa e não o contato;
  - **a direta pela metade:** a conexão cai no `PUT` da Carla; o aviso aparece com o título, o nome e o "Tentar de novo", e a lista não muda; o "Tentar de novo" põe os dois na mesma conversa, sem outro `PUT /conversa`.
- Provocações (`provocar29.js` no rascunho da sessão), cada uma desfeita com a data nova. As 8 foram pegas:
  - a busca sem tirar os acentos (os testes da regra e o da tela);
  - o contato que já tem a direta na "Nova conversa";
  - sem a etiqueta "Arquivada";
  - o cabeçalho "Nova conversa" sem nenhum contato;
  - o termo ignorado pelo ViewModel;
  - o clique no contato sem limpar a busca;
  - o "Tentar de novo" que não tenta;
  - a direta pela metade sem o aviso.
- `ferramentas\verificar.ps1`: tudo certo (a formatação, o *clippy*, a produção sem `unwrap`, 519 testes e o `cargo deny`).

## Decisões
- **A "Nova conversa" só aparece com termo, como no web.** No Kotlin ela é uma tela própria, com todos os contatos; aqui ela fica no fim da lista, como no web. A tela de "Nova conversa" sem termo não existe no web.
- **A busca ignora os acentos, como o Kotlin.** O web só ignora as maiúsculas ("conceicao" não acha "Conceição" lá). É uma diferença a favor de quem digita sem acento.
- **A prévia procurada é a que a linha mostra** (a do Kotlin): a menção resumida ("@Ana"), sem o texto cru (`@[Ana](7)`) e sem as palavras "imagem" e "figurinha" que o servidor manda no lugar do texto. O web procura no texto cru.
- **O aviso da falha é um diálogo com "Tentar de novo".** O web engole o erro, e o Kotlin mostra o texto num aviso passageiro. O doc 08 (S8) pede mostrar a falha e oferecer a nova tentativa, e a da 2.8 termina a mesma conversa.
- **Abrir a conversa criada é da Etapa 3** (3.2, FC-300): até lá, a direta aparece na lista, e o `EventoDaLista::DiretaAberta` não faz nada na tela.
- **Sem o botão "Pesquisar em todos os chats" e sem o "Novo grupo"** ao lado do campo: a pesquisa em todas as conversas é da Etapa 7 (FC-505) e o grupo é da 2.13.

## Pendências / próximos passos
- 2.10: "Fixar"/"Desafixar" e o arraste das fixadas (sem arraste com termo no filtro).
- 3.2: abrir a direta que a "Nova conversa" criou.
- O teste à mão no servidor de desenvolvimento, com contas de verdade, fica com o responsável (👤).

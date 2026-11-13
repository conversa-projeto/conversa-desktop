# 2026-11-13 · 09 · Etapa 2.21: o "visto por último" e o "nesta conversa"

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-216 (e a parte do modelo do FC-226); TODO 2.21; PRE-03
- **Branch:** `iron`
- **Commits:** `99625b8` (o código, os testes e os docs); as marcas no `TODO.md` (2.21 e a primeira linha da 2.22) e este campo no commit seguinte

## Contexto
É o 21º item da Etapa 2. A presença dos contatos (2.15) já tinha o estado e o `visto_em`; faltavam o texto do "visto por último" e quem está com cada conversa aberta. O servidor junta o WS 63 de cada aparelho: devolve quem está com a conversa aberta no `GET /conversa/presentes?conversa=N` e avisa cada mudança pelo WS 63 (`conversa_id`, `usuario_id`, `aberta`) a quem é da conversa (doc 01 §6).

Referências:
- **Web:** `stores/chat.ts` (`presentesPorConversa`, `carregarPresentes` ao trocar a conversa ativa, `tratarPresencaConversa`, `estaNaConversa`), `components/ChatHeader.vue` (o subtítulo; com o visto no "nesta conversa" da pessoa ausente, `17c49a4`) e `components/PainelGrupo.vue` (" · nesta conversa" nos participantes).
- **Kotlin:** `core/model` `Presenca.kt` (`subtituloPresenca`, `VistoPorUltimo`) e `PresencaTest.kt`; `core/data` `PresencaRepositorio.kt` (`carregarPresentes`, o 63 e o fim da sessão) e o `PresencaRepositorioTest.kt`; a chamada `presentesConversa` do `ConversaApi.kt`.

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/presenca.rs`):
  - `SubtituloPresenca` (`NestaConversa`, `AtivoAgora`, `Ausente`, `Visto`, `Nenhum`) e `VistoPorUltimo` (`Hoje`, `Ontem`, `Em`, com a hora `HH:MM` e a data `dd/MM`, ou `dd/MM/aaaa` de outro ano);
  - `subtitulo_presenca(presenca, nesta_conversa, agora, fuso)`, na ordem do web: o "nesta conversa" vem antes do estado e leva o visto só com a pessoa ausente; o ausente leva o visto quando se sabe; o offline mostra só o visto;
  - o fuso vem de quem chama, por instante (`fuso: impl Fn(OffsetDateTime) -> UtcOffset`; no app, o `conversa_registro::fuso_local`): o visto vai no deslocamento do dia em que foi, e o "hoje" no de agora. O crate `time` não tem a base de fusos, e um deslocamento só erraria a hora de um visto do outro lado do horário de verão.
- **A rede** (`crates/conversa-rede/src/api.rs`): `ConversaApi::presentes(conversa_id)`, o `GET /conversa/presentes?conversa=N`.
- **O núcleo** (`crates/conversa-dados/src/presenca.rs`, `PresencaRepositorio`):
  - `presentes()`: um `Estado` com quem está com cada conversa aberta;
  - `carregar_presentes(conversa_id)`: pede ao servidor e passa a seguir a conversa; o meu id sai (é outro aparelho meu); a resposta que chega depois de a sessão mudar não fica; a falha deixa o que havia (a linha `INFO` vai ao registro, com o id da conversa);
  - `ao_ver_na_conversa`: cada WS 63 acrescenta ou tira a pessoa (o meu não conta), também das conversas que não foram pedidas, como o web;
  - a cada conexão do socket (`ressincronizar`, `crates/conversa-dados/src/sincronizacao.rs`), `recarregar_presentes` pede de novo as conversas seguidas e tira as que só o 63 trouxe: sem o socket, os avisos do meio se perderam;
  - o fim da sessão apaga tudo.
- **O painel do grupo** (`app/rust/src/telas/dados_do_grupo/`):
  - o form ganha o `lblNestaConversa` ("nesta conversa", a cor `primaria`, à direita da linha do participante; `app/forms/dados_do_grupo/dados_do_grupo.json`, texto em `app/locales/pt-BR.json`);
  - o ViewModel segue os presentes do grupo e pede a lista ao abrir; a linha mostra o aviso em quem está com o grupo aberto, nunca em mim.
- **O servidor falso** (`crates/conversa-testes/src/servidor_http.rs`): a `sincronizacao_vazia` responde também `/api/conversa/presentes` com `[]`, para a reconexão dos testes que não são desta parte não tirar a resposta de outro pedido da fila.
- **Os docs:** o PRE-03 no doc 05 (🟡 2.21) e o FC-216 no doc 06 ("Como ficou").

## Como foi verificado
- O modelo, 5 testes novos (9 no módulo): os casos do `PresencaTest.kt` (a ordem, o visto no ausente e no "nesta conversa" da pessoa ausente, só "nesta conversa" com a pessoa ativa, hoje, ontem, a data do mesmo ano e a de outro); o horário de verão (um visto do dia em que o deslocamento era outro sai na hora daquele dia); o fim da noite (às 22 h de São Paulo, já o dia seguinte em UTC, o visto da manhã ainda é "hoje"); sem presença e com a conversa aberta, só "nesta conversa".
- `crates/conversa-dados/tests/presentes.rs` (novo), 4 testes pelo núcleo com o servidor falso:
  - o começo vem da API e cada 63 muda, sem contar o meu;
  - a reconexão pede de novo as conversas pedidas e tira as que só o 63 trouxe;
  - a falha deixa o que havia, e o fim da sessão apaga;
  - a resposta de uma sessão que acabou no meio não fica.
- `app/rust/tests/presenca.rs`, sem janela, com o núcleo de verdade (`quem_esta_com_o_grupo_aberto_aparece_nesta_conversa`): o painel pede os presentes do grupo uma vez e mostra "nesta conversa" em quem está, nunca em mim; o 63 de um troca a lista; o de outra conversa não muda nada; o socket que cai e volta pede de novo e mostra a lista nova. Os testes de unidade do painel (`telas::dados_do_grupo`) e os de presença e sincronização do núcleo.
- **As provocações** (`provocar221.js`, no rascunho da sessão): 33, todas pegas por um teste (nenhuma por erro de compilação), com o fonte de volta (data nova e hash conferido) a cada uma:
  - **no modelo (11):** o "nesta conversa" sem o visto do ausente; com o visto do ativo; depois do estado; o ausente sem o visto; o offline sem o visto; o visto no fuso de agora; o visto em UTC; o "hoje" em UTC (pego pelo caso do fim da noite, escrito para ela); o ontem que vira data; a data sempre sem o ano; a hora sem os zeros;
  - **no núcleo (12):** o meu id nos presentes; a resposta da sessão que acabou que fica; a falha que apaga; a conversa pedida que não fica seguida; a reconexão que não tira as do 63; a reconexão que não pede; o meu 63 que conta; o 63 que só acrescenta; o 63 ignorado; a ressincronização sem os presentes; o fim da sessão que não apaga; o fim da sessão que segue pedindo;
  - **na rede (2):** a rota errada; a conversa no parâmetro errado;
  - **no app (8):** o "nesta conversa" no meu; em ninguém; o painel que não pede; o que não segue os presentes; os presentes de outra conversa; o aviso sempre escondido; sempre à mostra; o form com outro texto.
- Antes das provocações, um `cargo clean` (o disco tinha 6,0 GB livres; depois, 12 GB; no fim delas, 10 GB).
- `ferramentas\verificar.ps1`: tudo certo em 353 s (a formatação, o *clippy*, a produção sem `unwrap`, os 627 testes do workspace com os do app e o `cargo deny`). Antes, outro `cargo clean` (de 10 GB livres para 11,7 GB; no fim, 7,2 GB).

## Decisões
- **O "nesta conversa" à direita da linha**, e não depois do nome como no web: o painel é estreito, e o nome longo é cortado com reticências; o aviso no fim do nome sumiria junto.
- **Pedir de novo a cada conexão**: o web e o Kotlin só pedem ao abrir a conversa. O desktop fica muito tempo aberto (e o socket cai na regra D14, 2.17); o que mudou com o socket fechado não chegaria.
- **O meu id fora**: o servidor conta os meus outros aparelhos com a conversa aberta, e o "nesta conversa" é dos outros.
- **O fuso por instante**, e não um deslocamento único: a hora do visto é a do relógio daquele dia.

## Pendências / próximos passos
- O subtítulo no cabeçalho do chat, com os textos ("ativo agora", "ausente · visto por último …", "nesta conversa · visto por último …"): Etapa 3 (3.2). O teste do FC-226 com o web fica no fecho da Etapa 3.
- 👤 A conferência com o web: abrir o grupo no web e ver o "nesta conversa" no painel do desktop.
- A 2.22 (FC-226): a parte do modelo ("ausente · visto por último …" e "nesta conversa · visto por último …" com a pessoa ausente) já está aqui, e a linha dela no TODO é marcada com este commit. O texto da Privacidade ("…ausente quando ele está escondido ou parado há 30 segundos…") entra com a aba (Etapa 8, TODO "Ligar o que esperava esta tela"): o catálogo não guarda texto que nenhuma tela usa (`app/rust/tests/textos_e_cores.rs`).

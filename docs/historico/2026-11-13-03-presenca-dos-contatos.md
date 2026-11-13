# 2026-11-13 · 03 · Etapa 2.15: a presença dos contatos

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-213; TODO 2.15 (e a "bolinha nos participantes" da 2.14); PRE-01, PRE-02 (o próprio status)
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
É o 15º item da Etapa 2: a bolinha da presença. A 1.15 já relia o `GET /contatos/presenca` a cada conexão, e a lista, a "Nova conversa" e o `AvatarConversa` já sabiam desenhar a bolinha (2.6, 2.9). Faltavam o WS 60, ligar a presença às telas e o meu próprio status na barra.

Referências:
- **Web**, a primeira (`IndicadorPresenca.vue`, `NavBar.vue`, `PainelGrupo.vue`, `stores/chat.ts`):
  - **as cores:** verde para ativo, amarela para ausente; o offline não tem bolinha. Só o próprio avatar da barra mostra o offline, em cinza (`com-offline`, `bg-surface-400`);
  - **onde:** a direta da lista, o cabeçalho, a "Nova conversa", **todos** os participantes do painel do grupo (eu também) e o avatar da barra;
  - **a dica do meu avatar:** "Para os outros você aparece ativo", "... ausente" ou "... offline";
  - **o `onclose` do socket** (`769bd7d`) apaga o meu estado: sem conexão, a barra mostra offline.
- **Kotlin (`reescrita`)** (`core/data` `presenca/PresencaRepositorio.kt` e o teste; `core/model` `Presenca.kt`):
  - **o WS 60:** o `estado` do servidor e, sem ele (servidor antigo), o `online` vira ativo ou offline;
  - **o `visto_em`** só vem quando muda: sem ele, fica o que já se sabia;
  - **a lista** a cada conexão guarda o meu estado (ela não o traz).
- **O servidor** (doc 01 §15): o WS 60 `{usuario_id, online, estado, visto_em}` só vai a quem tem conversa direta com a pessoa, e o meu chega logo depois do login no socket.

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/presenca.rs`): o `PresencaContato::do_status(estado, online, visto_em, anterior)`, a regra do Kotlin para o WS 60.
- **O núcleo** (`crates/conversa-dados`):
  - `presenca.rs`: o `ao_receber_status` (o WS 60; o `visto_em` que não é data conta como se não tivesse vindo) e o `esquecer_o_meu`;
  - `sincronizacao.rs`: o braço do `StatusUsuario` no `tratar_evento`. O laço do estado do socket chama o `esquecer_o_meu` quando ele não está `Conectado`. O 60 do novo login só vem depois do `Conectado`, porque o cliente marca o `Conectado` antes de mandar o login;
  - o comentário dos eventos que faltam: o 63 é da 2.21, e o 4 e o 5 da 3.17.
- **A lista** (`app/rust/src/telas/conversas/mod.rs`):
  - o `Presenca::de` (a bolinha da presença do núcleo) e o `com_a_presenca`, que junta a presença aos sinais da tela. O offline não entra, e o que a tela pôs à mão vale (o exemplo da vitrine);
  - o ViewModel assina a presença da sincronização (sem o banco, não há). A direta e os contatos da "Nova conversa" já mostravam a bolinha dos sinais.
- **O painel do grupo** (`app/rust/src/telas/dados_do_grupo/`):
  - o `MembroNaTela.presenca`, com o `montar_estado` recebendo a presença;
  - o `juntar` assina a presença;
  - o `preencher_participante` põe a bolinha no avatar, pelo `presenca_do_avatar` da lista, que ficou `pub(crate)`.
- **O comum das telas** (`app/rust/src/telas/mod.rs`): o `mudanca_de`, a próxima mudança de um canal que pode não existir. A lista e o painel usam para os contatos e a presença, no lugar de uma cópia em cada um. O comentário do lugar dos handlers (`src/forms/<tela>/<form>.rs`, desde a migração) foi acertado.
- **A barra** (`app/rust/src/telas/principal/ligacao.rs`):
  - o `seguir_a_sessao` assina a presença e mostra a minha no `avtPerfil` (`online`, `away` ou `offline`);
  - a dica do `btnConfiguracoes` ganha a segunda linha "Para os outros você aparece ..." (o avatar não recebe o mouse; quem tem a dica é o botão por baixo).
- **O visual no form e no tema:**
  - o `"presence": "offline"` no `avtPerfil` do `forms/principal.json` (o avatar começa cinza);
  - o papel `presence_offline` → `icone_discreto` no tema do `Conversa.aylisproj`, registrado no `docs/design/cores.md` (o mesmo cinza que o `AvatarConversa` já usava para o offline).
- **Os textos** no `locales/pt-BR.json`: os três "Para os outros você aparece ..." do web.
- **O código gerado** de novo pelo `aylis-tool generate` (só as marcas de tempo; nenhum componente novo) e `cargo fmt -p conversa`.

## Como foi verificado
- `crates/conversa-dados/tests/presenca.rs` (novo), 3 testes com o socket falso e o servidor falso (só o `GET /contatos/presenca`):
  - a lista da conexão (ativo, offline com o visto, ausente). O meu 60 fica depois de reler a lista. O 60 de cada caso: ativo sem o visto (fica o de antes), offline com o visto novo, o servidor antigo (só o `online`) e o `visto_em` que não é data;
  - sem o socket, o meu estado some e o dos outros fica; o socket que volta sozinho e o 60 trazem o meu de novo;
  - o fim da sessão apaga a presença.
- 2 testes do modelo (o estado e o `online`; o visto que só muda quando vem) e 1 da lista (`a_presenca_do_nucleo_vira_bolinha_sem_o_offline`); o do painel (`o_estado_marca_voce_a_bolinha_...`) passou a conferir a bolinha.
- `app/rust/tests/presenca.rs` (novo), sem janela, com o banco em memória:
  - a lista da conexão acende o Bruno de verde na direta, e o grupo fica sem bolinha;
  - antes do meu 60, a barra está offline com a dica; o meu 60 ativo, depois o ausente ("away" e "... ausente") e de novo o ativo;
  - o Bruno ausente pelo 60 e a Carla amarela na "Nova conversa";
  - no painel do grupo: eu verde, o Bruno e a Carla amarelos;
  - o Bruno offline fica sem bolinha na lista e no painel, sem mudar a quantidade de participantes;
  - o socket que cai deixa o meu offline na barra e no painel; o que volta sozinho traz o Bruno pela lista nova, e o meu fica offline até o 60.
- O tema (`janela_principal.rs`: `presence_offline` = `#808080`) e o avatar que começa offline (`navegacao.rs`).
- `cargo test -p conversa`: todos passam.
- **As provocações** (`provocar215.js`, no rascunho da sessão): 24, **todas pegas**, cada fonte de volta conferido pelo *hash* e com a data nova:
  - o modelo (3): o 60 sem o estado, o `online` trocado, o visto que não veio apagando o de antes;
  - o repositório (4): o 60 que não grava, o visto do 60 que não é lido, a lista que apaga o meu, o `esquecer_o_meu` que não esquece;
  - a sincronização (2): a queda que não esquece o meu, o 60 que não chega ao repositório;
  - a lista (5): o ausente sem bolinha, a presença que vence o posto à mão, o ausente que vira ativo, a lista sem a presença do núcleo, a presença que não acorda a lista;
  - o comum das telas (1): o `mudanca_de` que nunca chega;
  - o painel do grupo (3): o participante sem bolinha, a presença que não acorda o painel, a linha sem a bolinha;
  - a barra (4): o avatar que não muda, a dica sem a segunda linha, o ausente em verde, a barra sem a sincronização;
  - o tema e o form (2): sem o cinza do offline, o avatar que começa sem bolinha.
- `ferramentas\verificar.ps1`: limpo (a formatação, o *clippy*, a produção sem `unwrap`, os 85 binários de teste e o `cargo deny`), depois de um `cargo clean`: as provocações deixaram o `target\debug\deps` com 8 GB e o disco com 3,9 GB livres.

## Decisões
- **O offline só na barra:** como o web. Na lista, nos contatos e no painel, o offline é a falta da bolinha.
- **Sem o socket, o meu estado some** (o `onclose` do web). O dos outros fica até a lista da próxima conexão: o servidor manda o 60 de quem sai, mas o que aconteceu com o socket fora só vem na lista.
- **A dica no botão:** o `avtPerfil` não recebe o mouse (o clique é do `btnConfiguracoes`). A dica do botão fica com duas linhas, "Configurações" e o status, e o Aylis quebra a linha na dica.
- **A bolinha em mim no painel do grupo:** como o web, que mostra a presença de todos os participantes.
- **O que a tela põe à mão vence a presença do núcleo:** só o exemplo da vitrine usa (`definir_sinais`); com o núcleo, a presença vem dele.

## Pendências / próximos passos
- A bolinha do cabeçalho do chat (Etapa 3).
- O "visto por último" e o "nesta conversa" (2.21, FC-216).
- A minha presença pelo WS 63 (2.16): até lá, o servidor me vê ativo enquanto o socket está aberto.
- 👤 A conferência com o web: uma conta ativa, parada 30 s e fechada (a linha **Teste:** da 2.15).

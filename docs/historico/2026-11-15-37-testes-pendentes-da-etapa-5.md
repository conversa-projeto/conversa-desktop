# 2026-11-15 · 37 · Etapa 5.11: os testes pendentes da Etapa 5

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita "Sessão e conta" (2.4), "Lista de conversas" (2.11), "Desktop × celular" (2.17) e "Chat" (3.13)
- **Tipo:** teste
- **Itens:**
  - `TODO.md` 5.11, a linha "Fazer os **Testes** pendentes";
  - as linhas de origem: 2.4 (o teste dos toasts depois de sair), 2.11 (a conferência 👤 da arquivada), 2.17 (a notificação local do *polling*) e 3.13 (o clique no toast);
  - FC-603, FC-605, FC-609, FC-208, FC-314; NOT-01, NOT-03; DSK-35.
- **Branch:** `lote/2026-11-15-r5-a` (lote A da rodada 5; o quarto agente junta na `iron`)
- **Commits:** `ffa7d41` (os testes, este registro e a linha no índice); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A Etapa 5 deixou, em outras etapas, quatro testes que esperavam o toast e o som: a arquivada sem toast nem som (2.11), o clique no toast que abre a conversa (3.13), a notificação local do *polling* da regra D14 (2.17) e os toasts depois do "Sair da conta" (2.4). A rodada 4 deixou os falsos para isso: o toast falso do `conversa-sistema` (o `ToastsDoSistema` no lugar do serviço do Aylis), a `SaidaFalsa` dos sons (com o `Sons::com_o_nao_perturbe`) e o `RelogioControlado`. O núcleo já tinha a regra de cada um com teste; faltava o caminho inteiro, do servidor falso ao toast e ao som na tela, sem nenhuma ação real.

## O que foi feito
Três testes sem janela novos em `app/rust/tests/toasts.rs` (o app inteiro pelo `conversa::app_com`, o servidor HTTP e o socket falsos, os toasts falsos na central, os sons na `SaidaFalsa`), e o quarto citado:

- **2.11, a arquivada:** `a_arquivada_nao_da_toast_nem_som_e_arquivar_tira_o_toast_da_conversa`:
  - a mensagem nova na arquivada da *fixture* (a 43) é buscada (o `GET /mensagens` dela chega ao servidor), e nem toast nem som;
  - a arquivada e a direta no mesmo lote: um toast e um som, só os da direta;
  - a direta arquivada depois (a lista recarregada diz, aqui ou em outro aparelho): o toast dela sai da central, o form é solto, e a mensagem nova nela também fica sem toast nem som.
- **2.17, o *polling* da regra D14:** `com_o_socket_fechado_pela_regra_d14_o_polling_traz_o_toast_e_o_som_e_o_nao_perturbe_cala`:
  - a janela na bandeja (o X) e a sessão do Windows bloqueada (o `SistemaFalso`): o socket fecha, e o *polling* (ali a cada 200 ms; no app, 30 s) traz a mensagem pelo `/mensagens/novas`, com o toast e um som;
  - as buscas seguintes com o mesmo lote não repetem nem o toast nem o som;
  - com o "não perturbe" (até as 15:00, no relógio controlado), a do *polling* chega calada; no fim do prazo, a próxima sai sozinha, com o som, e o socket continua fechado.
- **2.4, o "Sair da conta":** `depois_do_sair_da_conta_nenhum_toast_chega_e_os_abertos_somem`:
  - dois toasts abertos; o "Sair da conta" pelo botão das Configurações, como a pessoa faz;
  - os dois saem da central, os forms são soltos;
  - depois, o WS 2 na conexão que fechou e o lote novo no servidor: nada é buscado, nenhum toast, nenhum som, nenhum form de toast.
- **3.13, o clique:** o teste já existia, da rodada 4: `o_clique_abre_a_conversa_e_com_ela_aberta_e_focada_nao_ha_toast` (o toque no corpo do toast falso abre a direta no Chat com a mensagem do toast já carregada, o toast sai da central e o form é solto). Os outros caminhos do clique também: `com_a_janela_na_bandeja_o_clique_e_o_responder_trazem_a_janela_e_o_marcar_como_lida_nao` e `o_toast_e_o_link_de_uma_conversa_fora_da_lista_trazem_a_janela_e_nao_abrem_nada`.

Os ajudantes novos no próprio teste: o `nucleo_na_conta_ajustado` (a configuração do núcleo mudada pelo teste: o relógio e o tempo do *polling*), o `lista_com_arquivadas`, o `Servidor::arquivar_na_lista`, o `Servidor::buscas_das_novas`, o `chegou_sem_aviso` (o lote chegou e a busca da conversa voltou: o núcleo e a tela já decidiram) e o `socket_em`. Nenhum código de produção mudou.

### Os que já existiam no núcleo (citados)
- 2.11: `conversa-dados/tests/avisos.rs` `a_mensagem_na_arquivada_nao_avisa_e_a_de_outra_conversa_avisa` e `arquivar_fecha_o_aviso_aberto`; `conversa-dados/tests/toasts.rs` `a_minha_a_da_conversa_aberta_e_focada_e_a_da_arquivada_nao_tem_toast` e `o_toast_fecha_ao_arquivar_e_ao_abrir_a_conversa`;
- 2.17: `conversa-dados/tests/toasts.rs` `com_o_socket_fechado_pela_regra_d14_o_toast_vem_pela_atualizacao`; a regra em `conversa-dados/tests/regra_d14.rs`;
- 2.4: `conversa-dados/tests/toasts.rs` `sair_da_conta_fecha_todos_e_o_toast_a_caminho_nao_sai` e `o_401_fecha_todos_os_toasts`; no app, `toasts.rs` `a_conversa_lida_e_o_fim_da_sessao_tiram_os_toasts_e_soltam_os_forms`;
- a chave da mensagem já avisada: `conversa-dados/tests/toasts.rs` `a_chave_e_o_mensagem_id_e_a_mesma_mensagem_nao_repete_o_toast`.

### O que continua 👤
- 2.11: alguém confere na janela de verdade que a arquivada não dá toast nem som (o toast do Windows e o alto-falante);
- 3.13: o clique no toast de verdade da central do Windows (⚠️);
- 2.17: o push no celular do responsável com o desktop bloqueado ou parado há 10 min (⚠️, critério 5; linha 9 e 10 da matriz `docs/testes/desktop.md`).

## Como foi verificado
- `cargo test -p conversa --test toasts`: 14 passam (os 11 da rodada 4 e os 3 novos).
- `cargo test -p conversa` (a bateria do app, no fim do bloco): 392 passam, 0 falham.
- `cargo fmt -p conversa --check`; `cargo clippy -p conversa --all-targets -- -D warnings`; a regra de produção (`--lib --bins` com `-D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::todo -D clippy::unimplemented`): limpos.
- Nenhuma ação real: o toast é o falso da central (o `ToastsDoSistema`), o som vai à `SaidaFalsa`, a sessão bloqueada é o `SistemaFalso`, o servidor e o socket são falsos.

### Provocações
**12 de 12 pegas**: 7 pelos testes novos do app; as 5 que passaram no app são a segunda camada de uma regra que tem duas, e cada uma é pega pelo teste da camada dela (provocadas de novo contra ele):

| # | Troca | Pega por |
|---|---|---|
| 1 | a regra dos avisos sem a arquivada (`conversa_modelo::aviso`, o filtro do `Mostrar`) | `a_arquivada_nao_da_toast_nem_som_…` ("a arquivada não toca") |
| 2 | o `emitir` do `ToastsDeMensagem` sem conferir a arquivada (a segunda camada) | passou no app (a regra dos avisos não deixa a arquivada chegar); pega no núcleo por `a_resposta_minha_na_conversa_aberta_ou_na_arquivada_nao_tem_toast` (a resposta a postagem não passa pelos avisos) |
| 3 | as duas camadas da arquivada juntas | `a_arquivada_nao_da_toast_nem_som_…` ("a arquivada não tem toast") |
| 4 | o `ToastAberto` sem fechar a arquivada (a lista) | passou no app e no núcleo (o `Aviso::Fechar` da arquivada fecha também); pega no modelo por `toast::testes::fecha_ao_arquivar_e_ao_sair_da_lista` |
| 5 | o `Aviso::Fechar` sem a arquivada | passou no app (o `ToastAberto` fecha pela lista); pega no núcleo por `avisos.rs` `arquivar_fecha_o_aviso_aberto` |
| 6 | os dois fechamentos da arquivada juntos | `a_arquivada_nao_da_toast_nem_som_…` (o toast fica na central) |
| 7 | o *polling* da regra D14 que não busca | `com_o_socket_fechado_pela_regra_d14_…` (o toast não vem) |
| 8 | a chave da mensagem avisada com `>` no lugar de `>=` (o mesmo lote repetiria) | passou no app (a regra dos avisos só manda `Mostrar` quando a não lida muda); pega no núcleo por `a_chave_e_o_mensagem_id_e_a_mesma_mensagem_nao_repete_o_toast` e `a_resposta_de_outra_pessoa_numa_postagem_tem_toast_com_o_nome_dela` |
| 9 | o toast sem perguntar ao "não perturbe" | `com_o_socket_fechado_pela_regra_d14_…` ("calado: sem toast") |
| 10 | o `Encerramento` sem o `fechar_todos` dos toasts | passou no app (a tela dos toasts também solta tudo no fim da sessão); pega no núcleo por `sair_da_conta_fecha_todos_e_o_toast_a_caminho_nao_sai` |
| 11 | a tela sem tirar os toasts da central no `FecharTodos` | `depois_do_sair_da_conta_nenhum_toast_chega_e_os_abertos_somem` |
| 12 | o toast a caminho que sai depois do fim da sessão (a marca) | no núcleo, `sair_da_conta_fecha_todos_e_o_toast_a_caminho_nao_sai` |

Os scripts: `a5-provocar.ps1` com as listas `a5-prov-bloco1*.json` (no *scratchpad* do lote), pelo `provocar-varios.ps1`; todos disseram "restaurado", e o `git status` voltou limpo.

## Decisões
- O *polling* da regra D14 no teste roda a cada 200 ms (o `ConfigDaConexao::atualizar_a_cada`), e não 30 s: é o mesmo caminho, só mais rápido; o relógio controlado é o do "não perturbe".
- A arquivada chega pela lista do servidor (`arquivada_em`), e não pelo menu: o caminho do menu já tem teste (`app/rust/tests/arquivar.rs`), e a lista é também o que acontece quando se arquiva em outro aparelho.

## Pendências / próximos passos
- As partes 👤 acima, na matriz manual (`docs/testes/desktop.md`) e nas próprias linhas do `TODO.md`.

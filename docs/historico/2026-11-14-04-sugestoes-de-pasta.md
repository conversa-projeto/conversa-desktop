# 2026-11-14 · 04 · Etapa 3.23: as sugestões de pasta pela IA

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.23 (e o "Voltar à 3.23" da 4.12); FC-225; CON-18; S21; S42
- **Branch:** `lote/2026-11-14-a`
- **Commits:** (preencher)

## Contexto
No painel "Pastas" da conversa direta (3.21), o web pede à IA que sugira a pasta das mensagens recentes que ainda não estão em pasta (`PainelPastas.vue`, `stores/pastas.ts`; no Kotlin, `PastasViewModel.sugerirPastas`):
- o `POST /pastas/sugerir` leva a conversa e as mensagens que a pessoa já dispensou (`ignorar`);
- enquanto a análise está `processando`, o `GET /pastas/sugestao?id=…` a cada 2 s;
- cada sugestão tem o ✓ (põe na pasta) e o ✕ (dispensa, e a próxima análise não a traz de volta), e há o "Aceitar todas". Nada entra numa pasta sem a pessoa confirmar.

A seção só aparece com a IA ligada no servidor. Isso esperava os recursos do servidor (4.12, registro `2026-11-14-03`), que agora dão o `Nucleo::recursos()`.

## O que foi feito
- **`crates/conversa-modelo/src/pasta.rs`:**
  - `INTERVALO_CONSULTA_SUGESTOES` (2 s) e `LIMITE_SUGESTOES_IGNORADAS` (2000), os do web;
  - `juntar_ignoradas`: as de antes e as novas, sem repetir, com as últimas 2000 (o `[...new Set(...)].slice(-2000)` do web).
- **`crates/conversa-rede/src/api.rs`** (seção "Pastas de mensagens"): o `pedir_sugestoes_pastas` (`POST pastas/sugerir`) e o `sugestoes_pastas` (`GET pastas/sugestao`). Os DTOs já existiam.
- **`crates/conversa-dados/src/pastas.rs`:**
  - `sugerir`: o pedido com as ignoradas da pessoa na conversa e, enquanto `processando`, a consulta de novo depois do intervalo. Cada resposta vai à tela na ordem; a falha também, e encerra. O registro leva só o estado, o número de analisadas e o de sugestões, sem o texto das mensagens;
  - `sugestoes_ignoradas` e `ignorar_sugestoes`: a lista no `sync_estado` (veja "Decisões"). O `ignorar` é um de cada vez (uma trava), para dois ✕ seguidos não perderem um ao outro, e grava pelo `no_banco_da_conta`: a conta que saiu no meio não grava;
  - `chave_das_ignoradas`, pública (`lib.rs`).
- **`app/forms/pastas/pastas.json`:** o `pnlSugestoes` no pé do painel, escondido sem a IA:
  - o título "Sugestões da IA", o botão "Sugerir pastas" (ícone `fluent:sparkle`; "Analisando..." e apagado enquanto a análise roda) e o texto do estado;
  - a lista das pendentes (`lstSugestoes`, uma `VirtualList` com `measure_items`). Cada cartão tem o autor, a prévia do texto, o ícone na cor da pasta, o nome da pasta, o ✕ e o ✓;
  - o "Aceitar todas (N)", com mais de uma.
  - O divisor da esquerda do painel (`pnlDivisorPainel`) passou de `left` para `most_left`: o painel de baixo cortava o divisor.
- **`app/themes/conversa-claro.json`:** os estilos `Button.sugerir_pastas`, `Panel.sugestao_pasta`, `Button.aceitar_sugestao`, `Button.ignorar_sugestao` e `Button.aceitar_todas` (as cores no `docs/design/cores.md`).
- **`app/locales/pt-BR.json`:** os 11 textos, os do web.
- **`app/assets/icons/fluent.txt`:** o `sparkle`, que o gerador acrescentou para o ícone do botão.
- **`app/rust/src/telas/pastas/mod.rs`:**
  - as regras: quando a seção aparece (IA ligada, a lista lida e alguma pasta, como o web), os textos do botão, do estado e do "Aceitar todas", a prévia da sugestão e as pendentes (as de pasta que ainda existe, com o nome e a cor de agora);
  - no ViewModel: `sugerir`, `aceitar`, `aceitar_todas` (uma chamada por pasta, na ordem em que aparecem), `ignorar`. Os dois aceitar esperam um ao outro (`aceitando`); a recusa do servidor vira o aviso "Não foi possível pôr na pasta", e o "Aceitar todas" para na primeira recusa, como o web;
  - a análise é do painel: fechar o painel, ou trocar de conversa, aborta a consulta.
- **`app/rust/src/telas/pastas/ligacao.rs`:** mostra a seção, preenche o cartão (o texto inteiro na dica, o ✓ apagado enquanto põe na pasta) e acerta a altura da lista pela medida dos cartões, até 264 px.
- **`app/rust/src/forms/pastas/pastas.rs`:** os handlers `btnSugerirPastas_click`, `lstSugestoes_bind` e `btnAceitarTodas_click`.
- **Gerados:** `app/code-sync.json` e `app/rust/generated/` (o `aylis-tool generate`, depois o `cargo fmt -p conversa`).

## Como foi verificado
- **`crates/conversa-dados/tests/sugestoes_de_pastas.rs`** (novo, 3), com um servidor falso que segue um roteiro:
  - `a_analise_leva_as_ignoradas_e_e_consultada_depois_da_pausa_ate_ficar_pronta`;
  - `a_recusa_a_analise_perdida_e_o_erro_da_ia_encerram_com_o_texto_do_servidor`;
  - `as_ignoradas_ficam_por_pessoa_e_conversa_com_as_ultimas_2000_e_saem_com_a_conta`: o lixo no banco, 20 ✕ ao mesmo tempo e o `apagar_tudo`.
- **`conversa-modelo`:** `as_ignoradas_se_juntam_sem_repetir_e_ficam_as_ultimas_2000`.
- **`app/rust/src/telas/pastas/mod.rs`** (3 novos): as pendentes com o nome e a cor de agora, a prévia e os textos do web.
- **`app/rust/tests/sugestoes_de_pastas.rs`** (novo, 3 sem janela e as fotos), com os recursos e as pastas num servidor falso:
  - `a_secao_so_aparece_com_a_ia_ligada_no_servidor_e_com_alguma_pasta`;
  - `sugerir_analisa_ate_ficar_pronta_e_o_aceitar_o_ignorar_e_o_aceitar_todas_seguem_o_web`: o botão apagado durante a análise, o ✓ e o "Aceitar todas" esperando o `PUT` lento (o ✕ não), o ✕ levado à análise seguinte;
  - `a_recusa_aparece_em_vermelho_o_que_nao_entra_vira_o_aviso_e_fechar_o_painel_larga_a_analise`: o "Aceitar todas" que para na primeira recusa, e o painel fechado que não consulta mais;
  - `fotos_das_sugestoes` (ignorado): a lista com os cartões e o botão durante a análise, olhadas.
- **Provocações: 16 de 16 pegas** (`provocar-lote.ps1`, cada uma restaurada e conferida pelo hash):
  - nos dados: o pedido sem as ignoradas; sem a pausa entre as consultas; a consulta só com erro; a chave sem a pessoa; o ✕ sem a trava; o ✕ que esquece as de antes;
  - no modelo: as ignoradas repetidas; as primeiras 2000 no lugar das últimas;
  - no app: a seção sem a IA ligada; o ✕ que não guarda; o "Aceitar todas" que segue depois da recusa; fechar sem largar a análise; o ✓ que não espera; "Nenhuma sugestão pendente." sem olhar as analisadas; o "Sugerir pastas" ligado durante a análise; a prévia de 1000.
- `cargo test -p conversa` (todos), `-p conversa-dados`, `-p conversa-modelo`, `-p conversa-rede`; os dois *clippy*; `cargo fmt --check`. Cada comando do cargo com os fontes tocados antes (o `target` é comum aos lotes).
- **Intermitentes, de antes deste bloco:**
  - o `mensagens_do_chat.rs` falhou em 3 de 8 voltas, cada vez num teste (`as_bolhas_mostram_o_texto_como_foi_escrito`, já anotado no registro `2026-11-13-42`; `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https`). Com as marcas das pastas desligadas no chat (a 3.22, só para conferir), falhou em 3 de 10, também no `a_chamada_tem_a_bolha_com_o_tipo_a_situacao_e_os_participantes`. A 3.23 não mexe no chat;
  - o `sair_da_conta_esvazia_a_lista_e_a_proxima_sessao_comeca_carregando` (`conversa-dados/tests/conversas.rs`) estourou o prazo uma vez, com a máquina ocupada, e passou nas 3 voltas seguintes.

## Decisões
- **As ignoradas ficam no `sync_estado`**, sem migração:
  - a chave é `sugestoes_ignoradas.<usuário>.<conversa>`, e o valor uma lista JSON de ids, com as últimas 2000;
  - a lista estragada vale como vazia;
  - o "Sair da conta" apaga tudo (o `apagar_tudo` limpa o `sync_estado`), e a conta seguinte começa sem ignoradas.

  O web guarda no `localStorage` (`conversa.sugestoesIgnoradas.<usuário>.<conversa>`) e o Kotlin nas preferências: as duas ficam só no aparelho, como aqui. O `sync_estado` já é o lugar das chaves pequenas do app. É o contorno da S42 (as dispensadas só no cliente): por pessoa e conversa, só as pendentes de pasta que ainda existe, sem repetir o `POST` para "atualizar" e só na conversa direta (o painel só abre nela). O que foi dispensado no web continua voltando aqui, e o contrário também, até o servidor guardar.
- **A análise é do painel:** fechar o painel larga a consulta, como o `limparSugestoes` do web. O servidor guarda a análise só na memória, por 30 min (S21). A análise perdida (o 404 no meio da consulta, com a API reiniciada) encerra com o texto do servidor, e o "Sugerir pastas" pede de novo.
- **O autor numa linha só dele, em negrito.** O web põe o autor em negrito dentro do texto. Aqui seria preciso montar marcação com o texto da mensagem; o texto da mensagem fica sempre como texto.
- **A prévia corta em 100 caracteres**, no último espaço e sem a pontuação do fim, com "…". O web usa o `line-clamp` de 3 linhas, que o Aylis não tem num `Label`. O texto inteiro fica na dica.
- **A lista mede os cartões** e cresce até 264 px, depois rola. A altura de cada cartão muda com o texto.
- Sem IR nova: a IR-49, reservada para este lote, não foi usada.

## Pendências / próximos passos
- **Teste da 3.23** 👤: com um servidor de IA de verdade, sugerir e aceitar (fica para o responsável). O caminho está testado com os *fakes*.
- **Os intermitentes do `mensagens_do_chat.rs`:** os três medem ou procuram o texto desenhado das bolhas logo depois de elas aparecerem. Procurar a causa (a largura da lista que ainda muda, como no registro `2026-11-13-22`?).
- Guardar as ignoradas no servidor (S42) e a análise numa tabela, com o aviso da conclusão pelo WebSocket (S21), quando o servidor tiver.

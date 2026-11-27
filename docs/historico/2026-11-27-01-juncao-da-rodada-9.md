# 2026-11-27 · 01 · A junção da rodada 9 (Qualidade e Jump List, votação, controles e janela da chamada)

- **Fluxo:** Repositório e build; cita "Atividades, pesquisa, perfil e configurações (etapa 8)" e "Extras e distribuição (etapa 9)" (lote C, registros `2026-11-26-50` a `-52`), "Ações sobre mensagens (etapa 7)" (lote A, `-42` a `-44`) e "Chamadas (etapa 6)" (lote B, `-46` a `-48`)
- **Tipo:** build | teste
- **Itens:** `TODO.md` 8.14, 9.10 (C), 7.15, 7.16 (A), 6.15, 6.17 (B): as marcas `✔` continuam com os commits dos lotes; IR-136 a IR-147 (doc 09)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); os lotes `lote/2026-11-26-r9-a`, `-r9-b` e `-r9-c`, saídos da `iron` em `6eb12b2`
- **Commits:** `c4cf308` (o merge do C), `2017d22` (o merge do A), o merge do B com este registro

## Contexto
Na noite de 2026-11-26, os três agentes da rodada 9 foram parados pelo desligamento da máquina, pedido pelo responsável: o C tinha terminado; o A e o B estavam na bateria final, com o código commitado e os documentos do fecho (as marcas no `TODO.md`, os hashes e o registro das provocações e da bateria) ainda sem commit. Na retomada (2026-11-27), o responsável pediu: "Finalize elas, se não estiverem prontas, e faça a junção até chegar a iron".

## O que foi feito
- **Lote C** (`c4cf308`): pronto. A falha que a bateria do lote acusou no `instancia_unica` (o executável que abre e repassa demorava mais de 5 s com a máquina carregada pelos três lotes) não se repetiu com a máquina calma: os três testes passaram três vezes seguidas. Juntado sem choque.
- **Lote A**, fechado no `3df0eda`: o registro `-44` tinha as provocações, as fotos e a bateria por preencher. As fotos foram refeitas (cinco, em `target\fotos-r9-a`), e as provocações também, três. Uma delas **não era pega** (o "Encerrar votação" que encerra mesmo com o "Cancelar" da confirmação): o `encerrar_pede_a_confirmacao_e_a_encerrada_tem_o_cadeado_e_o_trofeu` (`app/rust/tests/votacao_no_chat.rs`) ganhou esse caso, e com ele a provocação é pega. Juntado em `2017d22`, com choque só nos nomes do `code-sync.json` (os da Qualidade, do C, e os da votação) e nos gerados.
- **Lote B**, fechado no `7416acc`: as 25 provocações (todas pegas) e as fotos já estavam no registro `-48`; faltava a bateria. Os testes da chamada (`controles_da_chamada`, `chamada_recebida`, `iniciar_chamada`, `atalhos`, o `conversa-chamada`) passam. Juntado neste commit: os choques no `material.txt` (os ícones novos do B: microfone, mudo, abrir em tela cheia), no `pt-BR.json` e no `code-sync.json`, todos de linhas novas dos dois lados, juntadas sem repetir e em ordem; os gerados refeitos.

## Como foi verificado
- O build, os dois clippy e o `cargo fmt --check` limpos depois de cada merge; o `textos_e_cores` passa.
- `cargo test --workspace --no-fail-fast` com os três lotes: 247 binários passam; um teste falhou, o `a_faixa_aparece_na_principal_durante_a_chamada_traz_a_janela_e_some_no_fim` (`app/rust/tests/controles_da_chamada.rs`, do lote B), com a máquina ocupada pela limpeza dos `target` dos lotes rodando junto. Sozinho, passou três de três; mas ele conferia a faixa "voltar para a chamada" logo depois de atender, sem esperar o estado do gerenciador chegar à tela pela fila: agora espera (o `esperar` do próprio arquivo). Os 12 testes do arquivo passam.

## Pendências / próximos passos
- A mídia real no app (o `+crt-static`, decisão do responsável), o NSIS para o instalador, a assinatura e as patentes do H.264 (registro `2026-11-26-41`).
- Os testes ⚠️/👤 dos lotes (votar e criar votação vistos no web, dois monitores, alguém clicando na Jump List, ouvir a qualidade numa chamada real).
- O checkout principal (`conversa-desktop`) atualizado com o `pull` depois deste push.
- **O disco:** os `target` dos três lotes passavam de 256 GB (81,5, 76,8 e 98 GB) e foram limpos com o `cargo clean` (sobraram 510 GB livres); o `%USERPROFILE%\.aylis\target`, comum também aos outros projetos da máquina, tem 251 GB e não foi mexido.

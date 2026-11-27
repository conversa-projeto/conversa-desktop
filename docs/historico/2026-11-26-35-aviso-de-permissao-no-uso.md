# 2026-11-26 · 35 · O aviso da permissão do Windows no momento do uso

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** TODO 8.9 (FC-806, CFG-04, NOT-06; doc 03 §7.9); 4.9 (gravar), 4.24 (a foto), 6.x (chamar), 5.3 (o toast); IR-129
- **Branch:** `lote/2026-11-26-r8-b`
- **Commits:** (preencher)

## Contexto
A segunda linha da 8.9: quando o Windows bloqueia, o app avisa na hora em que a pessoa usa, em vez do "Não foi possível iniciar a gravação" (que não diz o porquê) ou do toast que some calado. O leitor e a tela são os registros `2026-11-26-33` e `-34`.

## O que foi feito
- `app/rust/src/telas/permissoes.rs`: o `avisar_se_bloqueado(ui, uso)` pergunta à última leitura (sem esperar o Windows) e, bloqueado, abre o diálogo do app (`componentes::dialogos`): "O Windows está bloqueando o microfone" (ou a câmera, ou "As notificações do Conversa estão desligadas"), com a chave do Windows que bloqueia, "Abrir no Windows" (a página `ms-settings:` da permissão) e "Agora não"; ao fechar, lê de novo (a pessoa pode ter desbloqueado). O do toast sai **uma vez por abertura do app**.
- A leitura (fora da tela) vai: quando o app liga o leitor (o `main`), quando o chat abre (com a das câmeras, `telas/chat/ligacao.rs`), quando a janela principal ganha o foco (`forms/principal.rs`, o `form_activate`: a volta das Configurações do Windows), a cada toast e depois de cada aviso.
- Os usos:
  - **gravar** (`telas/chat/barra_de_gravacao.rs`): bloqueado, o microfone nem abre, e o aviso no lugar da barra;
  - **a foto** (`telas/chat/ligacao.rs`, o "Câmera" do "+"): a câmera não liga;
  - **chamar** (`telas/chamada/mod.rs`, o `ligar_na_conversa` e o `ligar_para`): a de voz pelo microfone; a de vídeo pelo microfone e pela câmera; a chamada não começa;
  - **o toast** (`telas/toasts/ligacao.rs`): o aviso (uma vez), e o toast vai do mesmo jeito (o Windows o descarta; uma leitura errada não cala ninguém).

## Como foi verificado
- `app/rust/tests/gravacao_no_chat.rs`, `com_o_microfone_bloqueado_no_windows_gravar_avisa_e_abre_a_pagina_certa`, com as `PermissoesFalsas` (o microfone bloqueado nos apps da área de trabalho): apertar e soltar o "Gravar áudio" não abre o microfone falso, o aviso tem o título, a chave do Windows e o "Abrir no Windows", que abre o `ms-settings:privacy-microphone` (os links falsos); ao fechar, o aviso lê de novo (ainda bloqueado); desbloqueado no leitor e com a janela de volta ao foco (o `on_activate`), a leitura nova chega e o próximo apertar grava.
- **O teste com o microfone bloqueado de verdade no Windows fica com o responsável** (a linha **Teste:** da 8.9 fica `[ ]`): nenhum teste muda a configuração do Windows.
- Provocações: ver o registro `2026-11-26-36`.

## Decisões
- O aviso pergunta à última leitura, não ao Windows na hora: o handler da tela não espera disco nem registro (o `CLAUDE.md`, "Threads"). A leitura está sempre fresca nos usos: o chat que abre lê.
- Na chamada recebida, o aviso não entra: atender é o `GerenciadorChamadas` (6.x, a mídia do lote A), e o aviso dele vem com a mídia real.

## Pendências / próximos passos
- 👤 com o microfone bloqueado no Windows, gravar mostra o aviso e o botão abre a página certa (o responsável bloqueia e desbloqueia).
- O aviso ao atender, com a mídia real (6.14).

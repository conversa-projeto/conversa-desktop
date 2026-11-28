# 2026-11-28 · 14 · O contador da barra de tarefas com a descrição para o Narrador

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (o contorno da IR-61, sem mexer no Aylis)
- **Tipo:** código
- **Itens:** DSK-15, TODO 5.6, FC-616, IR-61, pedido 13 do `docs/aylis/pedidos-ao-aylis.md`
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O contador de não lidas no botão da janela na barra de tarefas já existia (o `badge` do `tskBarra`, 5.6), mas o Aylis passa o próprio texto do selo como a descrição do `ITaskbarList3::SetOverlayIcon` (`aylis-platform-winit/src/win32.rs`, o `apply`): o Narrador lia "3" (ou "99+"), e o DSK-15 pede "3 mensagens não lidas". No doc 09, a IR-61 dizia "sem contorno": chamar o `SetOverlayIcon` pelo app brigaria com o do Aylis.

Lendo o `apply` e o `Taskbars::sync` da `aylis-conversa`: o Aylis só refaz o selo quando o `badge` ou o `badge_color` mudam e quando um botão nasce na barra (o `BUTTON_CREATED` limpa o `applied` de **todas** as janelas). Fora disso, não toca nele. Então dá para pôr o do app por cima, logo depois do dele.

## O que foi feito
- `crates/conversa-sistema/src/selo.rs` (novo): o *trait* `SeloDaBarra` (`definir(hwnd, Some((ícone, descrição)) | None)`), o `do_sistema` (o `SetOverlayIcon` do `ITaskbarList3`, fino, com o `HICON` dos pixels e o `DestroyIcon` depois) e o `desenhar` (o mesmo desenho do `badge::draw` do Aylis: o círculo do tamanho do ícone de 32 e até dois algarismos 3x5 em branco). Nenhuma *feature* nova do `windows`.
- `crates/conversa-sistema/src/miniatura.rs`: o `hicon` dos pixels passou a `pub(crate)`, para o selo usar o mesmo; `lib.rs`: o `pub mod selo`.
- `app/rust/src/telas/principal/barra_de_tarefas.rs`: a regra do texto (`descricao_do_selo`: "1 mensagem não lida", "N mensagens não lidas" com o número do selo, "99+ mensagens não lidas" acima de 99, nada sem não lidas); o `usar_o_selo`, o `mostrar_o_selo` (chamado pelo `ligacao::mostrar_as_nao_lidas`, junto do `badge`), o `refazer_o_selo` e o `aplicar_o_selo` (o ícone na cor do `badge_color` do `tskBarra`, com a frase); o `gancho_do_windows` (o `TaskbarButtonCreated` da principal, pelo `on_message`). O selo daqui vai por um `set_timeout` de 150 ms (`ESPERA_DO_SELO_MS`): o Aylis põe o dele no `about_to_wait` da mesma volta, e o daqui fica por cima.
- `app/rust/src/telas/chamada/miniatura.rs`: o `botao_criado` da janela da chamada também refaz o selo da principal (o Aylis refaz os selos de todas as janelas quando o botão da chamada nasce).
- `app/rust/src/telas/configuracoes/tema/ligacao.rs`: a paleta nova (o `aplicar_as_cores`) refaz o selo (a cor do do Aylis mudou, e ele o refaz).
- `app/rust/src/main.rs`: liga o do sistema com o `hwnd` do Aylis e o gancho.
- `app/locales/pt-BR.json`: "1 mensagem não lida" e "{0} mensagens não lidas".
- `app/rust/tests/barra_de_tarefas.rs`: o `SeloFalso` no `o_contador_bate_com_a_soma_da_lista`: 5, "99+", 1 e zero (o selo sai), com o ícone igual ao desenho do contador na cor do `tskBarra`.
- Docs: a linha 13 do `docs/aylis/pedidos-ao-aylis.md` com o contorno; a IR-61 no doc 09 (a tabela e a seção); o DSK-15 no doc 05; a linha da 5.6 no `TODO.md`; o DSK-15 em `estado-desktop.json`.

## Como foi verificado
- No target `target-contador`: `cargo build -p conversa` passa; `cargo test -p conversa-sistema --lib` 68 ok (3 novos do `selo`: o ícone vazio sem texto, o círculo na cor com os cantos transparentes e os 11 pixels do "3" em 3x3, o "99+" igual ao "99" e o ponto sem algarismo); `--test barra_de_tarefas` 3 ok; `--test bandeja` 3 ok; `--test chamada_recebida` 19 ok; `--lib` 291 de 292: o que falha é o `telas::chamada::miniatura::testes::na_de_audio_o_microfone_e_o_sair_e_a_camera_escondida` (a câmera aparece na chamada de áudio), da área da chamada que outro agente mexia ao mesmo tempo, fora deste assunto.
- `cargo clippy -p conversa-sistema --lib -- -D warnings` passa (o `chunks_exact(4)` do `hicon` da miniatura, que o *clippy* desta máquina recusa, virou `as_chunks::<4>()`); o do `conversa` para num `redundant closure` em `telas/chat/midia.rs:254`, de outro agente. `rustfmt --check` nos arquivos deste registro.
- **Provocação:** o "1 mensagem não lida" trocado para valer com 2 (`nao_lidas == 2`): falharam o `a_descricao_do_selo_diz_quantas_nao_lidas` (lib) e o `o_contador_bate_com_a_soma_da_lista` (na linha do "1 mensagem não lida"); desfeita, com a data do arquivo atualizada, e os dois passam de novo.
- 👤 **O Narrador (para o responsável):** com o app aberto e não lidas em outra conta: 1) ligar o Narrador (Ctrl+Win+Enter); 2) Win+T e as setas até o botão do Conversa na barra; 3) o Narrador deve dizer "Conversa", o número de janelas e "3 mensagens não lidas" (e "1 mensagem não lida" com uma só; "99+ mensagens não lidas" acima de 99); 4) o selo vermelho com o número continua igual ao de antes; 5) abrir uma chamada (o botão da chamada nasce) e voltar ao botão da principal: a frase continua; 6) trocar o tema pronto nas Configurações: a frase continua.

## Decisões
- O `badge` do `tskBarra` segue com o número: se o selo daqui falhar (ou não vier a tempo), fica o do Aylis, com o número, como antes. Sem ele, o Aylis tiraria o selo (`SetOverlayIcon` nulo) a cada botão novo na barra, e a janela ficaria sem contador até a próxima mudança.
- O ícone é o mesmo desenho do Aylis (copiado para o `conversa-sistema`): os dois selos se alternam sem a pessoa ver diferença. Se o Aylis mudar o desenho, os dois se separam (a IR-61 de verdade resolve).
- A espera de 150 ms em vez de um `post`: o `process_posted` roda tudo o que foi postado na mesma volta, antes do `Taskbars::sync` (no `about_to_wait`); o `set_timeout` cai numa volta seguinte.

## Pendências / próximos passos
- Outra janela que nasça na barra (a conversa separada, o visualizador, a câmera) faz o Aylis devolver o número à principal até o próximo número mudar: só a principal e a chamada têm o gancho do `TaskbarButtonCreated`.
- A troca entre claro e escuro só refaz se a paleta mudar pelo `aplicar_as_cores`.
- A IR-61 no Aylis (o `badge_description`): com ela, o contorno sai e o `tskBarra` recebe a frase.

# 2026-11-15 · 38 · Etapa 5.11: as matrizes do desktop e o app parado

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita "Qualidade, segurança e publicação" (Q.4, Q.5) e "Aylis (antes Iron)" (a IR-68, sem mudança no Aylis)
- **Tipo:** documentação, correção e teste
- **Itens:**
  - `TODO.md` 5.11, a linha "Começar as matrizes manuais do desktop (FC-957, Q.4) e do consumo parado (FC-959, Q.5)";
  - Q.4: a primeira linha (criar o `docs/testes/desktop.md`) e a da "instalação limpa" (⛔ FC-909); Q.5: a primeira linha (a conferência no código);
  - FC-957, FC-959; doc 07 §8 (critérios 4, 5 e 7); IR-68 (nova).
- **Branch:** `lote/2026-11-15-r5-a` (lote A da rodada 5; o quarto agente junta na `iron`)
- **Commits:** `8952ebc` (o código, os testes, a matriz, o doc 09, este registro e a linha no índice); as marcas no `TODO.md` e este campo no seguinte

## Contexto
O fecho da Etapa 5 começa as duas matrizes da seção "Qualidade": a dos testes manuais do desktop (Q.4, FC-957), que tem de estar preenchida antes do corte (7.6), e a do consumo com o app parado (Q.5, FC-959): o app fica o dia todo na bandeja, e nada pode rodar com a janela escondida, fora o *polling* da regra D14 e o `tmrNaoPerturbe` com o modo ligado. O pedido: criar a matriz com as colunas vazias (o preenchimento é 👤), conferir no código, um por um, os temporizadores e as animações com a janela escondida, corrigir o que roda à toa, com teste, e deixar a medida de 8 h 👤.

## O que foi feito

### Q.4: a matriz manual (`docs/testes/desktop.md`)
- As 15 linhas da Q.4 (o FC-957), cada uma com o que conferir, o critério do doc 07 §8 e a linha do `TODO.md`, o teste automático que já cobre a lógica, e as colunas **Data**, **Quem** e **Resultado** vazias: Windows 10 e 11; as escalas de 100, 125, 150 e 200%; vários monitores; suspender, bloquear e parado há 10 min (a regra D14, com o celular); servidor fora; troca de rede; instalação limpa; Explorer reiniciado; duas instâncias.
- A linha 13 ("instalação limpa") fica ⛔ FC-909 (o instalador da Etapa 9), registrada como **pendente** na própria matriz.
- O como preencher: a data, quem, ✅/❌/⚠️ com a nota e a versão; avisar antes do que parece ação real (o Explorer, o `docker stop api`, a mensagem para outra conta); a linha que falha vira FC.

### Q.5: a conferência, um por um

Procurados com `grep` os `Timer` e as animações dos forms (`"class": "Timer"`, `ActivityIndicator`, `anm*`), os `set_interval`/`set_enabled` do app e os `sleep`/`interval` do `tokio` no código de produção dos crates.

| O que | Onde | Com a janela escondida, antes | Agora | Teste |
|---|---|---|---|---|
| `tmrNaoPerturbe` (30 s) | `principal.json`, `telas/principal/nao_perturbe.rs` | só com o modo ligado (o fim do prazo põe o menu da bandeja em dia, IR-64) | igual: **permitido** | `app/rust/tests/nao_perturbe.rs` (o `o_menu` confere o tique ligado só com o modo), `com_o_modo_ligado_pelo_menu_o_app_cala_e_ao_acabar_o_prazo_volta_sozinho` |
| Os toasts | `telas/toasts/` | nenhum temporizador nem animação: o `Notification` em silêncio, e o fechar segue os avisos do núcleo | nada a fazer | — |
| O *polling* da regra D14 (30 s, `/mensagens/novas`, `/chamadas/pendentes`, `/atividades/novas`) | `conversa-dados/src/conexao.rs` | só com o socket fechado pela regra | igual: **permitido** | `conversa-dados/tests/regra_d14.rs`; `app/rust/tests/toasts.rs` `com_o_socket_fechado_pela_regra_d14_…` (registro `-37`) |
| `tmrAudio` (o player, 200 ms) | `chat.json`, `telas/chat/audio.rs` | só tocando, abrindo ou baixando; desliga sozinho no fim | igual: o áudio que a pessoa mandou tocar segue com a janela escondida (como no web e no Kotlin), e o tique é o que acha o fim e toca o seguinte (4.20) | `audio_no_chat.rs` `o_do_bruno_baixa_toca_e_deixa_de_ser_verde_com_um_post_so` ("parado, o tmrAudio fica desligado"), `pausa_continua_e_so_o_audio_do_player_busca` ("pausado, o tmrAudio desliga") |
| `tmrGravacao` (100 ms) e o pulso `anmPontoGravacao` | `chat/gravacao.json`, `telas/chat/barra_de_gravacao.rs` | **rodava**: a 100 ms com a barra aberta, também pausada; escondida, a gravação seguia, com o microfone aberto, o pulso e o `POST /conversa/gravando` a cada 2,5 s, por horas | **corrigido**: escondida, a gravação pausa (o microfone fecha, o pulso para) e o aviso de gravando e a prévia param (o `ON_STOP` do Kotlin, `ChatTela.kt`, pausa também); a volta retoma só o aviso (a barra continua aberta). Pausada e sem a prévia, o tique desliga, com a janela à mostra ou não | `gravacao_no_chat.rs` `a_janela_escondida_pausa_a_gravacao_e_o_aviso_e_a_volta_retoma_so_o_aviso` e `pausada_o_tique_da_barra_so_anda_com_a_previa_tocando` |
| `tmrPdf` (200 ms) | `visualizador_pdf.json` | **rodava**: a barra olhava o `DocViewer` com o PDF aberto, escondida também | **corrigido**: desliga escondida e volta com a janela | `visualizador_pdf.rs` `a_janela_escondida_para_a_barra_do_pdf_e_a_volta_a_religa` |
| `tmrVideo` (200 ms) e o vídeo | `visualizador_video.json` | **rodava**: a barra a 200 ms, e o vídeo seguia tocando (decodificando) sem ninguém ver | **corrigido**: o vídeo pausa e a barra desliga; a volta religa a barra, e o vídeo fica pausado onde parou | `video_no_chat.rs` `a_janela_escondida_pausa_o_video_e_a_barra_e_a_volta_religa_so_a_barra` |
| A câmera ao vivo (`CameraView`, 4.24) | `camera.json`, `telas/camera/ligacao.rs` | **rodava**: a webcam ligada, com a janela escondida | **corrigido**: a câmera ao vivo fecha (nada vai; só o clique liga de novo); a prévia de uma foto tirada fica, com a legenda | `camera_no_chat.rs` `a_janela_escondida_fecha_a_camera_ao_vivo_e_a_previa_fica` |
| O pulso `anmPulsoAtividade`, os `ActivityIndicator` do digitando e do gravando (o chat, o chip e a lista) | `chat.json`, `conversas.json` | só com a atividade de outra pessoa, que expira em 4 s sem o evento seguinte (`expiracao_da_atividade`) | igual: passageiros. O que o Aylis faz com eles escondidos é a **IR-68** (abaixo) | — |
| As figurinhas e as animações fora da tela (a outra parte da linha da Q.5) | `telas/chat/mod.rs` (`Marcador::Figurinha`) | até a Etapa 7, a figurinha é só o marcador "Figurinha" (texto): nada anima. As duas `FloatAnimation` do app são o `anmPulsoAtividade` e o `anmPontoGravacao` (acima) | nada a fazer agora; a figurinha animada da Etapa 7 entra com a mesma regra (parada fora da tela e com a janela escondida), anotada na linha da Q.5 | — |
| As rodas de carregando (`actAnteriores`, `actBaixandoAudio*`, `actTranscrevendo*`, a do visualizador de imagens) | `chat.json`, `visualizador.json` | só com o pedido em andamento | igual: passageiras | — |
| A recarga da lista (2 min, 2.7) | `conversa-dados/src/recarga.rs` | o relógio **tiquetaqueava** escondido (só não pedia), e a primeira recarga depois da volta saía no tique seguinte do relógio velho | **corrigido**: escondida, a tarefa espera a janela voltar (um `watch`), sem relógio; a volta começa um período novo | `conversa-dados/tests/tempo_real_da_lista.rs` `escondida_o_relogio_da_recarga_para_e_a_volta_comeca_um_periodo_novo` (e o `a_recarga_periodica_so_sai_com_sessao_e_a_janela_visivel`, de antes) |
| O vencimento do token (30 s) | `conversa-dados/src/fim.rs` | uma conta com o relógio, sem rede nem tela | igual, **justificado**: o token que vence escondido encerra a sessão (fecha os toasts, para o *polling*); uma espera até o vencimento erraria depois da suspensão (o relógio do `tokio` para com o computador) | `conversa-dados/tests/fim_da_sessao.rs` |
| O *ping* do socket | `conversa-rede/src/tempo_real/cliente.rs` | só com o socket aberto | igual: dentro da regra D14 (escondida e em uso, o socket fica; bloqueada, suspensa ou parada há 10 min, ele fecha) | `conversa-rede` (os do tempo real) |
| A medida da entrada (10 min sem uso) | `conversa-dados/src/uso.rs` | espera até o próximo limite | igual: é a regra D14 | `conversa-dados/tests/regra_d14.rs` |
| O *polling* de 8 s fora do ar (2.18) | `conversa-dados/src/conexao.rs` | só com o socket caído **fora** da regra D14 (o servidor fora) | igual, **justificado**: é o do web, e só existe com o servidor fora | `conversa-dados/tests/sem_tempo_real.rs` |
| A transcrição (3 s) e as sugestões de pasta | `conversa-dados/src/transcricoes.rs`, `pastas.rs` | só com um pedido em andamento, até a resposta | igual: passageiros | `transcricoes.rs`, `sugestoes_de_pastas.rs` |
| A fila de envio, a sincronização, os recursos, o digitando e a presença | `conversa-dados/src/envio.rs`, `sincronizacao.rs`, `recursos.rs`, `digitando.rs`, `presenca.rs` | só com algo pendente (a nova tentativa depois da falha, o digitando enquanto se digita, a expiração do evento que chegou) | igual: passageiros | os de cada um |
| Os sons | `conversa-midia/src/sons.rs` | uma thread por som, só enquanto toca | igual | `conversa-midia/tests/sons.rs` |

**O ponto central** é o novo `app/rust/src/telas/janela_escondida.rs`: o `definir(ui, visivel)` é chamado junto com o `Nucleo::definir_janela_visivel` nos cinco lugares em que a janela esconde ou volta (o X da bandeja, o `trazer_para_frente`, o `on_minimize`, o `on_restore` e o `--minimizado` da 5.7). Escondida, ele desliga o `tmrPdf` e o `tmrVideo` (e guarda os que desligou), pausa o vídeo, pausa a gravação (`barra_de_gravacao::janela_escondida` e `ControleGravacao::janela_escondida`) e fecha a câmera ao vivo (`camera::ligacao::janela_escondida`); a volta religa os temporizadores que ele desligou e retoma o aviso de gravando. Chamar duas vezes com o mesmo valor não muda nada (minimizar e depois mandar para a bandeja não perde o que a primeira parou).

### A IR-68 (doc 09): a janela escondida não para o que é da tela
Lido no código da `aylis-conversa`, sem medir: o `Ui::is_animating` conta as animações e o último pedido de quadro (`frame_requests`) dos forms que não estão à mostra, e o `about_to_wait` do `aylis-platform-winit`, com algo a pintar, fica no `request_redraw` com `ControlFlow::Wait`, sem o prazo dos temporizadores. Na minimizada, o `redraw` volta antes do `tick` (a área é zero): o `Timer` atrasa até o próximo evento. Na escondida, se o Windows entregar a pintura, a janela invisível pinta no ritmo do monitor. O contorno é o desta linha: o app para o que ele liga, e o que fica é passageiro. Detalhe e proposta no doc 09.

## Como foi verificado
- Os testes novos: 5 sem janela no app (os 4 `a_janela_escondida_…` da tabela e o `pausada_o_tique_…`) e 1 no núcleo; os arquivos inteiros de cada um passam (`gravacao_no_chat`, `camera_no_chat`, `video_no_chat`, `visualizador_pdf` e `tempo_real_da_lista`).
- `cargo test -p conversa-dados` e `cargo test -p conversa` (a bateria do app, no fim do bloco): **310 passaram no núcleo e 397 no app, 0 falharam** (eram 392 no app antes do bloco).
- `cargo fmt --check` nos dois crates; `cargo clippy -p conversa -p conversa-dados --all-targets -- -D warnings`; a regra de produção (`--lib --bins` com `-D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::todo -D clippy::unimplemented`): limpos.
- Nenhuma ação real: o microfone, o player, a câmera e o vídeo são os falsos dos testes de cada um.

### Provocações
Cada uma troca um trecho do código, roda o teste que devia pegá-la e devolve o arquivo (o `provocar-varios.ps1`, com o `git diff` limpo no fim). **15 de 15 pegas**, todas por asserção (nenhuma por não compilar):

| # | A troca | Onde | O teste que pegou |
|---|---|---|---|
| 1 | escondida, a gravação não pausa | `gravacao.rs` | `a_janela_escondida_pausa_a_gravacao_e_o_aviso_…` |
| 2 | escondida, o aviso de gravando não para | `gravacao.rs` | o mesmo |
| 3 | a volta não retoma o aviso | `gravacao.rs` | o mesmo |
| 4 | o tique da barra sempre ligado com a barra aberta (o de antes) | `barra_de_gravacao.rs` | `pausada_o_tique_da_barra_so_anda_com_a_previa_tocando` |
| 5 | o tique sem contar a prévia tocando | `barra_de_gravacao.rs` | o mesmo |
| 6 | escondida, o `tmrPdf` não para | `janela_escondida.rs` | `a_janela_escondida_para_a_barra_do_pdf_e_a_volta_a_religa` |
| 7 | escondida, o vídeo não pausa | `janela_escondida.rs` | `a_janela_escondida_pausa_o_video_e_a_barra_…` |
| 8 | a volta não religa os temporizadores | `janela_escondida.rs` | o mesmo |
| 9 | sem a conferência do "já escondida" (minimizar e depois a bandeja perde o que a primeira parou) | `janela_escondida.rs` | `a_janela_escondida_para_a_barra_do_pdf_…` |
| 10 | a câmera fecha também com a prévia da foto | `camera/ligacao.rs` | `a_janela_escondida_fecha_a_camera_ao_vivo_e_a_previa_fica` |
| 11 | a câmera ao vivo não fecha | `camera/ligacao.rs` | o mesmo |
| 12 | o X da bandeja não avisa a janela escondida | `principal/ligacao.rs` | o mesmo (o teste esconde pela bandeja) |
| 13 | o minimizar não avisa a janela escondida | `forms/principal.rs` | `a_janela_escondida_pausa_a_gravacao_…` (o teste esconde pelo minimizar) |
| 14 | a volta não começa um período novo da recarga | `recarga.rs` | `escondida_o_relogio_da_recarga_para_e_a_volta_comeca_um_periodo_novo` |
| 15 | escondida, a tarefa da recarga não espera (pede de novo) | `recarga.rs` | o mesmo e o `a_recarga_periodica_so_sai_com_sessao_e_a_janela_visivel` |

Os testes escondem a janela por caminhos diferentes (o minimizar no da gravação e no do vídeo, o X da bandeja no da câmera, os dois em seguida no do PDF), para que cada um dos lugares que chamam o `definir` tenha quem o pegue. O `trazer_para_frente` e o `on_restore` voltam a janela em todos.

## Decisões
- **O áudio continua tocando escondido**, com o `tmrAudio` (só enquanto toca): foi a pessoa que mandou tocar, e o web e o Kotlin seguem tocando em segundo plano; a sequência da 4.20 depende do tique. Ele desliga sozinho no fim.
- **A gravação pausa, não é descartada**, como o `ON_STOP` do Kotlin: o que foi gravado fica, e a volta mostra a barra pausada. O aviso de gravando para escondido (o web e o Kotlin o mantêm na pausa, mas no desktop a janela pode ficar horas na bandeja, e o outro lado veria "gravando…" o tempo todo) e volta com a janela.
- **O vídeo pausa e fica pausado** na volta (a pessoa continua quando quiser); a **câmera ao vivo fecha** (a câmera só liga pelo clique: religá-la na volta seria ligá-la sem ação explícita).
- O vencimento do token continua a cada 30 s (acima); as animações passageiras ficam com a IR-68.

## Pendências / próximos passos
- Q.4: o preenchimento da matriz (⚠️ 👤, com o responsável) e a linha da instalação limpa (⛔ FC-909, Etapa 9).
- Q.5: a medida de 8 h na bandeja com `Get-Process` (👤, combinar o horário com o responsável), de preferência com alguém digitando na conversa aberta durante a medida (a IR-68).
- A IR-68 no Aylis (P2), quando o autor do Aylis puder.

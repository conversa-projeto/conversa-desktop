# 2026-11-27 · B0 · Compartilhar a tela: iniciar a chamada com a tela e compartilhar no meio dela

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.31 (FC-902), CHA-02 ("Iniciar compartilhando a tela"), CHA-15 ("Compartilhar a tela (com o áudio do sistema)"); toca a 6.35 (a regra "nenhuma captura sem o clique")
- **Branch:** `iron`
- **Commits:** (sem build) — sem commit nem push, a pedido do responsável; a sessão principal compila, testa e commita

## Contexto
Rodada dos pendentes do desktop, com as chamadas como prioridade. O web (`stores/call.ts`) tem os dois caminhos:
- **CHA-02:** o botão "Compartilhar tela" do cabeçalho do chat (`ChatHeader.vue`, `start-call` com `comTela`, só com as permissões `chamada_video` e `compartilhar_tela`): o seletor do navegador abre **antes** de ligar; escolhida a tela, a chamada de vídeo começa com o microfone e a tela no lugar da câmera (a câmera não abre); fechado o seletor, nada é chamado. O aviso `{acao:"tela", ativa:true}` sai quando a chamada ganha o id (o `watch` do `chamada.id`);
- **CHA-15:** a pílula "Compartilhar tela" da janela da chamada (`compartilharTela`, só na chamada de vídeo): o `{acao:"escolhendo", ativa:true}` aos outros ao abrir o seletor, o `false` se fechar sem escolher, o `{acao:"tela", ativa:true}` ao começar e o `false` ao parar; o "Vendo sua tela:" com ✓ em quem mandou `{acao:"vendo", alvo: eu}` e "(conectando...)" nos outros; quem entra depois recebe o `tela` de novo; o som do computador opcional (o `systemAudio` do navegador).

Doc 01 §9.9 e §9.11: a tela vai **no lugar da câmera**, na mesma publicação WHIP; o servidor não confere o `compartilhar_tela` (só o cliente esconde o botão).

## O que foi feito
**Na máquina de estados (`crates/conversa-chamada`):**
- `src/estado.rs`: o `TipoDeFonte` (monitor ou janela), a `FonteDeTela` (o `id` da captura e o título, que fica fora do registro), a `EscolhaDeTela` (as fontes, o `procurando` e o `ao_ligar` do CHA-02); no `EstadoChamada`, a `escolha_de_tela`, o `som_da_tela` e o `vendo_minha_tela` (eu entro em `telas` quando compartilho, como já se esperava na janela); o `AvisoChamada::TelaIndisponivel`; o resumo do registro diz "a escolha da tela aberta aqui" e "com o som do computador", sem os títulos;
- `src/pecas.rs`: a *trait* `CapturaDeTela` (`fontes`, `iniciar`, `parar`, `ausente`, `captura_o_som`) e o `MidiaChamada::tela(ligada)` (a imagem no lugar da câmera; o padrão recusa);
- `src/ausente.rs`: a `CapturaAusente` (o app de hoje: o "Compartilhar tela" fica travado e escondido no chat);
- `src/falsos.rs`: a `CapturaFalsa` (um monitor e uma janela; anota `captura: fontes`, `captura: iniciar janela 501 som=true`, `captura: parar`; o portão das fontes, a falha e o ausente); a `MidiaFalsa` anota `midia: tela true|false`; o `SinaisFalsos` anota também o `ativa` (`sinal: 20 tela ativa=true`);
- `src/gerenciador.rs`: a `captura` na `PecasDaChamada` e na `AparelhosDaChamada`; os comandos `ligar_com_tela`, `abrir_escolha_de_tela`, `escolher_tela`, `cancelar_escolha_de_tela`, `parar_tela`, `pode_compartilhar_tela` e `pode_compartilhar_o_som`. As regras:
  - a escolha só abre pelo comando (o clique) e só **lista** as fontes; a vez da escolha impede que as fontes que chegam depois de cancelar a reabram; só uma das fontes oferecidas é aceita;
  - CHA-02: sem chamada, sem sinal; escolhida, a captura começa, e o `ligar` de vídeo abre só o microfone (`abrir_local(false)`), põe a tela no lugar da câmera e manda o `tela ativa:true` logo depois de a chamada ganhar o id; a recusa do servidor (ou o microfone que falta) para a captura; com outra chamada, o "Já existe uma chamada em andamento";
  - CHA-15: só na chamada de vídeo ativa e sem já compartilhar; `escolhendo true` ao abrir, `false` ao cancelar ou se a captura falhar; escolhida, `tela true` e a tela no lugar da câmera; o `vendo` com `alvo` = eu marca quem já vê; o 54 de quem entra manda o `tela true` de novo; o 55 tira a pessoa do `vendo_minha_tela`; parar manda o `tela false`, volta a câmera e limpa o estado;
  - o fim da chamada (o `encerrar` e o `terminar`) para a captura, uma vez;
- `src/ligar.rs`: o `Ligar::ligar_com_tela` (as mesmas pessoas do vídeo: a direta, o grupo pelos membros, nunca com bot);
- `src/webrtc.rs`: a `CapturaWebRtc`, a ponte da `CapturaDaTela` do `conversa-webrtc` para a `CapturaDeTela`;
- `src/lib.rs`: as exportações.

**A captura de verdade (`crates/conversa-webrtc`, atrás da feature `nativa`, desligada):**
- `src/tela.rs`: a *trait* `CapturaDaTela` com a `FonteDaCaptura` (sempre compilada, como o `Motor`);
- `src/tela_nativa.rs`: a `CapturaLiveKit` sobre o `desktop_capturer` da libwebrtc 0.4.0 (já no `Cargo.lock`, nada baixado): a lista por um capturador de monitores e um de janelas; a captura numa thread própria (`conversa-tela`), 15 quadros por segundo, o BGRA convertido em I420 (`yuv_helper::argb_to_i420`) numa `NativeVideoSource` de *screencast*; o erro permanente (a janela fechou) para a captura. O som do computador não vai: a 0.4.0 não tem o *loopback* do WASAPI (o `captura_o_som` diz `false`, e a escolha nem mostra a caixa).

**A tela (`app/`):**
- `forms/chamada/escolher_tela.json` (novo, `frmEscolherTela`, no `Conversa.aylisproj`) e `rust/src/forms/chamada/escolher_tela.rs`: a escolha modal, "Escolha o que compartilhar", a lista (`VirtualList`) com o ícone, o nome e "Tela inteira"/"Janela", o "Procurando as telas e as janelas...", o "Nenhuma tela ou janela para compartilhar.", a caixa "Compartilhar também o som do computador" (só quando a captura leva o som) e o "Cancelar"/×/Esc;
- `rust/src/telas/chamada/escolha.rs` (novo): abre e fecha a janela pelo `EstadoChamada::escolha_de_tela`; o clique, o Enter e o Espaço numa linha escolhem; fechar sem escolher cancela; a escolha fechada pelo gerenciador fecha a janela;
- `rust/src/telas/chamada/mod.rs`: o `usar_o_gerenciador_com_a_captura` (o `usar_o_gerenciador` segue com a `CapturaAusente`), o `ligar_com_tela_na_conversa`, o `pode_compartilhar_tela` e o texto "Não foi possível compartilhar a tela";
- `rust/src/telas/chamada/chamando.rs` e `forms/chamada/chamando.json`: a pílula da tela abre a escolha na chamada de vídeo ativa e, compartilhando, para (também enquanto chama, no CHA-02), com a dica "Parar de compartilhar a tela"; sem a captura, travada; o `lblVendoSuaTela` no meio da janela, o indicador permanente: "Compartilhando a tela" sem ninguém conectado, e "Vendo sua tela: Bruno Lima ✓, Conceição Dias (conectando...)";
- `forms/chat/chat.json`, `rust/src/forms/chat/chat.rs`, `rust/src/telas/chat/mod.rs` e `ligacao.rs`: o botão "Compartilhar tela" do cabeçalho (à direita do de vídeo, como no web), com `chamada_video` e `compartilhar_tela` e nunca com bot, e só com a captura no app;
- `locales/pt-BR.json`: os textos novos;
- `aylis-tool generate app/Conversa.aylisproj` rodado (sem compilar). Ele acrescentou ao `rust/src/forms/chamada/chamando.rs` cópias vazias de cinco *handlers* que o agente do chat da chamada (6.21) já tinha escrito ali (`form_activate`, `form_deactivate`, `btnChatDaChamada_click`, `btnFecharChatDaChamada_click`, `memPrimeiraDaChamada_submit`); as cópias vazias foram tiradas (com elas, os nomes repetiriam), e as dele ficaram como estavam.

## Como foi verificado
**Sem build** (pedido do responsável): nada foi compilado nem rodado. A sessão principal compila e roda a bateria.

Os testes escritos e não rodados:
- `crates/conversa-chamada/tests/tela.rs` (16): iniciar compartilhando abre a escolha e nada mais (nenhuma rota, nenhum sinal, nenhum microfone, só `captura: fontes`); cancelar a do chat não chama nem envia nada (e escolher depois não faz nada); escolher no chat liga o vídeo com a tela (a câmera não abre, a captura antes do `iniciar`, o `tela ativa:true` depois); o servidor que recusa para a captura; com outra chamada, o aviso; sem captura, o aviso e nada listado; na chamada, o `escolhendo` e depois o `tela`, com o som; cancelar na chamada só desfaz o `escolhendo`; a captura que falha desfaz o `escolhendo` e avisa; a fonte que não estava na escolha é recusada; as fontes que chegam depois de cancelar não reabrem; na chamada de áudio, não abre; o `vendo` marca quem vê, e parar desliga (e parar de novo não faz nada); quem entra depois recebe o `tela`; o fim da chamada para a captura uma vez; **nenhuma captura sem o clique** (uma chamada inteira com a tela do outro, o `vendo`, um `escolher` perdido e o desligar);
- `app/rust/tests/compartilhar_a_tela.rs` (3, sem janela): a pílula abre a escolha com as fontes e o "Cancelar" não captura; escolher a janela compartilha, a pílula fica azul com o "Vendo sua tela: Bruno Lima (conectando...)" e de novo para; sem a captura no app, a pílula fica travada;
- unidade: `telas::chamada::chamando` (a pílula só no vídeo e para também chamando; o texto do "Vendo sua tela:"), `telas::chamada::escolha` (o nome vazio vira o tipo; o ícone), `telas::chat` (o botão do cabeçalho segue o vídeo, o `compartilhar_tela` e o bot).

As provocações a fazer (cada uma tem de derrubar um teste):
1. no `abrir_escolha`, mandar o `escolhendo` também no CHA-02 → `iniciar_compartilhando_abre_a_escolha_e_nada_mais`;
2. chamar o `captura.iniciar` ao abrir a escolha → os testes do "só listou" e `nenhuma_captura_sem_o_clique`;
3. tirar o `if !escolha.fontes.contains(&fonte)` → `a_fonte_que_nao_estava_na_escolha_e_recusada`;
4. tirar a vez da escolha do `escolha_viva` → `as_fontes_que_chegam_depois_de_cancelar_nao_reabrem_a_escolha`;
5. no `ligar`, abrir a câmera também com a tela (`com_camera = tipo == Video`) → `escolher_no_chat_liga_o_video_ja_com_a_tela_e_avisa`;
6. tirar o `parar_captura` do `encerrar` → `a_chamada_com_a_tela_que_o_servidor_recusa_para_a_captura` e `o_fim_da_chamada_para_a_captura`;
7. tirar o `enviar_sinal_da_tela(.., "escolhendo", false)` do cancelar → `cancelar_na_chamada_so_desfaz_o_escolhendo`;
8. tirar o reenvio do `tela` no `entrou` → `quem_entra_depois_sabe_da_minha_tela`;
9. aceitar o `vendo` com o `alvo` de outra pessoa → `vendo_sua_tela_marca_quem_ja_ve_e_parar_desliga`;
10. tirar a trava da `CapturaAusente` no `chamando::preencher` → `sem_a_captura_no_app_a_pilula_fica_travada`;
11. deixar a pílula ativa na chamada de áudio → `na_chamada_de_audio_o_compartilhar_nao_abre` (no núcleo) e o teste de unidade das pílulas;
12. mostrar o botão do cabeçalho sem a permissão `compartilhar_tela` → `ligar_segue_as_permissoes_e_nunca_com_bot`.

O teste de verdade (👤, com o responsável; não foi feito, e nenhuma chamada real foi feita): só depois de ligar a mídia (a feature `nativa`, que espera a decisão do `+crt-static`) e a `CapturaLiveKit` à publicação:
1. no `main.rs`, montar a `MidiaWebRtc` com o `MotorLiveKit`, a `CapturaLiveKit` e a `CapturaWebRtc` (com o `usar_o_gerenciador_com_a_captura`), e ligar a `fonte_de_video` da captura à trilha de vídeo publicada (o `MidiaChamada::tela` da `MidiaWebRtc`);
2. a conta de teste A no desktop e a B no web (servidor de desenvolvimento), numa conversa direta;
3. no desktop, "Compartilhar tela" no cabeçalho do chat: a escolha abre; "Cancelar": o web não toca;
4. de novo, escolher um monitor: o web toca uma chamada de vídeo; ao atender, vê a tela do desktop, e o desktop mostra "Vendo sua tela: B ✓";
5. no desktop, a pílula da tela: o web volta a ver a câmera (ou nada, sem câmera); de novo, escolher uma janela: o web mostra "A está escolhendo a tela..." enquanto a escolha está aberta e depois a janela;
6. fechar a janela compartilhada: a captura para sozinha (ver as pendências) e o web deixa de ver;
7. desligar: o desktop para a captura (o registro diz "a captura da tela parou");
8. conferir as cores da imagem no web (o BGRA da libwebrtc convertido pelo `argb_to_i420`: se o azul e o vermelho vierem trocados, é o `abgr_to_i420`).

## Decisões
- A escolha é do app (o `frmEscolherTela`), não do sistema: a libwebrtc 0.4.0 só lista as fontes, e o Aylis não tem o seletor (pedido 22 em `docs/aylis/pedidos-ao-aylis.md`). Sem miniaturas por enquanto.
- A captura de verdade é o `desktop_capturer` da libwebrtc (o que o TODO 6.31 pedia), no `conversa-webrtc` atrás da `nativa`: nada novo a baixar, e o `windows` crate não precisou de *features* novas.
- A pílula e o botão do chat só destravam com a captura no app: com a `CapturaAusente` (o app de hoje, sem a mídia), mandar o `tela ativa:true` sem imagem enganaria os outros.
- Só na chamada de vídeo, como o web. O som do computador fica no núcleo e na tela, mas só aparece quando a captura o leva.
- O ícone das linhas usa os que o app já tem (`screen_share` e `open_in_new`).

## Pendências / próximos passos
- Ligar a `CapturaLiveKit` à publicação: o `MidiaChamada::tela` da `MidiaWebRtc` (trocar a trilha de vídeo do `RtpSender` pela da `fonte_de_video`, ou publicar de novo com ela quando a publicação só tem o áudio, e avisar o `PUT /chamada/video`, como o web) e o `main.rs` (depende da decisão do `+crt-static`).
- A tela que acaba sozinha (a janela compartilhada fechou): a `CapturaLiveKit` para a captura, mas ainda não avisa o gerenciador (falta um `ao_acabar` na `CapturaDeTela`, como o `onended` do web).
- A prioridade Nitidez/Fluidez (FC-807) na captura (hoje 15 quadros por segundo fixos) e o som do computador (o *loopback* do WASAPI; pedido 22).
- O ponteiro do web sobre a minha tela (o 6.31 "o ponteiro do web aparece no desktop") é da 6.27.

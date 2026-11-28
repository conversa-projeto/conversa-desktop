# 2026-11-27 · E0 · Etapas 6.14 e 6.17: o áudio dos outros independe da janela, e os botões da miniatura

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.14 (FC-713) e 6.17 (FC-717); CHA-23, CHA-13; IR-80 (contorno no app)
- **Branch:** `iron`
- **Commits:** (sem build e sem commit: a sessão principal compila, testa e commita)

## Contexto
Pedido do responsável, na rodada dos pendentes do desktop, com as chamadas como prioridade:
- **CHA-23** ("Áudio remoto estável, independe da janela"): o áudio de quem está na chamada não pode depender da janela da chamada aberta, à mostra ou focada. O web passou o áudio remoto para elementos da *store* (`audiosRemotos`, `stores/call.ts`), porque as tags das janelas, recriadas ao trocar de modo, deixavam o áudio sumir;
- **CHA-13** ("Janela flutuante e faixa 'voltar para a chamada'"): a janela e a faixa já estavam prontas (registro `2026-11-26-47`); faltavam os botões na miniatura da barra de tarefas (microfone, câmera e desligar), presos na IR-80.

Regras da rodada: sem build, sem commit, sem worktree, sem a feature `nativa`, sem chamada de verdade; outros agentes no mesmo checkout (o compartilhar a tela, o chat da chamada e a tela da chamada), então só edições pequenas e localizadas.

## Como o áudio recebido toca hoje (o que foi visto)
- No desktop, o áudio recebido **já toca fora da tela**: a `MidiaWebRtc` (`conversa-webrtc`) assina cada participante (WHEP), e a trilha de áudio de cada assinatura sai pelo ADM da libwebrtc (o `MotorLiveKit`, `nativa.rs`: a fábrica única com a reprodução ligada), no processo. A tela só recebe o estado (`TrilhasDaChamada`) e o vídeo. A janela da chamada não é uma entrada do gerenciador: minimizá-la, escondê-la ou pôr a principal na bandeja não chega à mídia.
- O que faltava: o **som dos outros** (o `MidiaChamada::som`, que a 6.15 já pedia pela pílula "Som" e a 6.23 usa no preparo da recebida) não fazia nada na `MidiaWebRtc`, e o áudio de mensagem (4.8) não parava ao entrar numa chamada (o `chat::audio::parar` existia, sem ninguém chamar).

## O que foi feito

### CHA-23: o som dos outros na mídia, e a regra no núcleo
- **O `Conexao::som`** (`crates/conversa-webrtc/src/motor.rs`): liga ou desliga o som recebido de uma conexão, também a trilha que chegar depois. O padrão não faz nada (a publicação não recebe som).
- **A `MidiaWebRtc::som`** e **`som_ligado`** (`crates/conversa-webrtc/src/midia.rs`):
  - o `som_desligado` no estado da sessão: vale para as assinaturas de agora e para as que vierem (quem entra depois, a refeita pelo ICE que falhou ou pelo prazo);
  - a conexão nova da assinatura recebe o som antes da resposta (a trilha já nasce como está), e de novo se um `som` veio no meio;
  - o `encerrar` volta ao ligado (o estado da sessão volta ao padrão): a próxima chamada não nasce muda.
- **O `MotorLiveKit`** (`crates/conversa-webrtc/src/nativa.rs`, só com a `nativa`): o `set_enabled` das trilhas de áudio dos receptores (`pc.receivers()`); a trilha que o `on_track` trouxer depois pega o valor guardado (um `AtomicBool` por conexão). Desligada, a libwebrtc põe o volume da saída daquela trilha em zero, como o `track.enabled` do navegador.
- **A ponte** (`crates/conversa-chamada/src/webrtc.rs`): o `MidiaChamada::som` da `MidiaWebRtc` vai ao `MidiaWebRtc::som`. O contrato do `som` (`pecas.rs`) diz agora que o som recebido toca na mídia, no núcleo, e nunca depende da janela da chamada.
- **O falso** (`crates/conversa-webrtc/src/falsos.rs`): a `ConexaoFalsa` guarda o último `som` (`som_ligado()`).
- **O áudio de mensagem para ao entrar** (a outra metade da linha da 6.14):
  - no gerenciador (`gerenciador.rs`): o `ao_entrar_na_chamada(aviso)` e o tipo `AoEntrarNaChamada`; o `definir` avisa uma vez, quando o estado passa a "em chamada" (`EstadoChamada::em_chamada`: liguei, ou atendi). Tocando, recusar e perder não avisam;
  - no app (`app/rust/src/telas/chamada/mod.rs`): o aviso posta o `chat::audio::parar` na tela (para o player e acerta os botões de todos os chats abertos, os das janelas separadas também).
- **A pré-conexão (6.23)** continua desligada na `MidiaWebRtc` (`pre_conexao()` em `false`): o `som` agora existe, mas falta o aviso do primeiro áudio (`audio_remoto_chegou`, `primeiro_audio_remoto`), que precisa das estatísticas ou do `onunmute` da trilha na libwebrtc de verdade.

### CHA-13: os botões da miniatura (o contorno da IR-80)
- **O Windows, fino** (`crates/conversa-sistema/src/miniatura.rs`, novo; o mesmo jeito do `piscar.rs`):
  - o *trait* `BarraDaMiniatura` (`definir`, `botao_recriado`, `esquecer`) e o `do_sistema()`: o `ITaskbarList3` (`CoCreateInstance` do `TaskbarList`, `HrInit`), o `ThumbBarAddButtons` na primeira vez e o `ThumbBarUpdateButtons` depois, com os ícones em `HICON` (o recurso de ícone montado dos pixels, como o `hicon_from_rgba` do Aylis), guardados até a próxima troca e soltos no `esquecer`;
  - os `BotaoDaMiniatura` com o número, o ícone em RGBA, a dica, o `visivel` (`THBF_HIDDEN`) e o `ativo` (`THBF_DISABLED`), pelo `sinais(visivel, ativo)`;
  - o `e_o_botao_criado(mensagem)`: a mensagem registrada `TaskbarButtonCreated`.
  - **Sem *feature* nova do `windows`:** o `Win32_UI_Shell` (o `ITaskbarList3`, o `THUMBBUTTON`), o `Win32_System_Com` e o `Win32_UI_WindowsAndMessaging` (o `HICON`, o `CreateIconFromResourceEx`, o `RegisterWindowMessageW`) já estavam no `Cargo.toml` do `conversa-sistema` (conferido no `windows` 0.62.2 do `Cargo.lock`: o `ThumbBarAddButtons` só pede o `Win32_UI_WindowsAndMessaging`). Só o comentário do `Cargo.toml` mudou.
- **A regra, testável sem o Windows** (`app/rust/src/telas/chamada/miniatura.rs`, novo):
  - o `botoes(estado, eu)`: sempre os três, na ordem e com os números do `on_button` do `tskChamando` (0 o microfone, 1 a câmera, 2 sair). O microfone e a câmera seguem as pílulas da janela (`chamando::pilulas`): o ícone com o estado (`mic-fill`/`mic_off-fill`, `videocam-fill`/`videocam_off-fill`), a cor `chamada_encerrar` desligado e `chamada_icone_botao` ligado, travado quando a pílula está travada; a câmera vai escondida na chamada de áudio (o Windows não aceita botões novos depois dos primeiros). O sair (`call_end-fill`, vermelho) é o botão vermelho da janela ("Cancelar" enquanto chama, "Sair da chamada" depois), travado no "Encerrando...";
  - o `desenhar(icone, cor, lado)`: o ícone do catálogo do app (o `material.txt`, pelo `ui.icon`) em pixels RGBA de 32 × 32, pelo preenchimento não zero do caminho (o mesmo cálculo do `Path::contains` do Aylis) com 4 × 4 amostras por pixel; desenhado uma vez por nome e cor;
  - a ligação: o `usar_a_miniatura(ui, barra, hwnd, gancho)` (o `main` liga o do sistema com o `aylis::platform::win::hwnd` e o `gancho_do_windows()`); o `aplicar(ui, form, estado)`, chamado no fim do `chamando::preencher` (cada estado com a janela aberta), que só manda ao Windows o que mudou; o `botao_criado(ui, form)`, quando o botão da janela nasce na barra (a janela apareceu, ou o Explorer reiniciou); e o `esquecer(ui, form)`, no `chamando::fechar`, antes de soltar a janela.
  - **O gancho** (`gancho_do_windows`, só no Windows): o `aylis::platform::win::on_message` da janela da chamada ouve o `TaskbarButtonCreated` e posta o `botao_criado`. Ele entra no primeiro `preencher`, antes do `show`, para não perder a mensagem; sai no `esquecer` (`remove_message_hook`).
  - **O clique** chega pela mensagem da janela (`WM_COMMAND` com o `THBN_CLICKED`), que a *subclass* do Aylis (`win32.rs`) já entrega ao `on_button` do `Taskbar` do form pelo número do botão: o `tskChamando_button` do form leva ao `chamando::na_miniatura`, como antes. Por isso o app não trata o `WM_COMMAND` no gancho (o clique chegaria duas vezes), e o `buttons` do `tskChamando` fica vazio (o Aylis não põe os dele, e o `ThumbBarAddButtons` vai uma vez só).
- **O `main.rs`:** o `usar_a_miniatura` com o do sistema, depois do piscar.
- Os forms não mudaram (nada de `aylis-tool generate`).

## Como foi verificado
- **Não foi**, por pedido do responsável: nada de `cargo build`, `test`, `check`, `clippy` nem `fmt`. A sessão principal compila, formata (`cargo fmt -p conversa -p conversa-chamada -p conversa-webrtc -p conversa-sistema`) e roda a bateria no fim.
- **Os testes escritos (não rodados):**
  - `crates/conversa-webrtc/tests/midia.rs`, +2: o som desligado cala a assinatura de agora, a de quem entra depois e a refeita pelo ICE, sem mexer na publicação, e volta em todas; o `encerrar` volta o som ao ligado, e a assinatura da chamada seguinte nasce com som;
  - `crates/conversa-chamada/tests/audio_remoto.rs`, novo, 6 no tempo pausado: na ativa, cinco voltas do monitor só mantêm a assinatura (nada cala, solta, encerra ou fecha janela); o som desligado não volta quando alguém entra (o 54 assina, sem `som`); o fim encerra a mídia antes de fechar a janela; atender avisa a entrada uma vez (tocando, não; sair, não); ligar avisa, e a próxima chamada avisa de novo; recusar e a perdida dos 45 s não avisam;
  - `crates/conversa-sistema/src/miniatura.rs`, 3 de unidade: os sinais (`THBF_HIDDEN`, `THBF_DISABLED`, e iguais aos do `windows`), e uma mensagem qualquer não é a do botão criado;
  - `app/rust/src/telas/chamada/miniatura.rs`, 7 de unidade: a de áudio com a câmera escondida; o mudo troca o ícone, a cor e a dica do microfone; a de vídeo com a câmera seguindo a câmera; chamando, o sair cancela, e encerrando tudo trava; sempre os três na mesma ordem; o desenho cheio no meio e transparente nos cantos, com a borda no pixel certo; e a borda no meio do pixel sai meio transparente;
  - `app/rust/tests/controles_da_chamada.rs`, +3 (com a `BarraFalsa` e um `hwnd` de mentira): a miniatura com os três botões, os ícones desenhados e as dicas, o mudo pelo próprio botão da miniatura trocando o ícone, o mesmo estado que não vai de novo, o botão recriado que põe tudo de novo, e o fim que esquece a janela; na de áudio, a câmera escondida e os três na lista; e **CHA-23 na tela:** minimizar a janela da chamada, o "×" dela e a principal escondida na bandeja não mexem na mídia (nada de `som`, `desconectar`, `encerrar`), a chamada segue ativa e com som.
  - O teste antigo `os_botoes_da_miniatura_sao_o_microfone_a_camera_e_sair` continua valendo (o `buttons` do Aylis vazio; só o comentário mudou).

### Provocações a fazer (depois de compilar)
Cada uma deve derrubar pelo menos um teste. Desfazer com a data atualizada (as armadilhas do `CLAUDE.md`).
1. Na `MidiaWebRtc::som`, não guardar o `som_desligado`: cai "quem entra depois já nasce calado".
2. No `conectar_assinatura`, tirar o `conexao.som(som_antes)`: caem a de quem entra depois e a refeita.
3. No `encerrar` da `MidiaWebRtc`, manter o `som_desligado` da sessão anterior: cai "encerrar volta o som ao ligado".
4. Na `MidiaWebRtc::som`, mandar o som também à publicação: cai "a publicação não recebe som".
5. No `definir` do gerenciador, avisar a entrada a cada estado em chamada (sem o `!controle.em_chamada`): cai "uma vez por chamada".
6. Avisar também na fase `Recebendo`: cai "tocando, o áudio de mensagem segue" e a da recusa.
7. No `sincronizar_agora` do gerenciador, chamar `self.midia.som(true)` depois do `sincronizar` da mídia: cai "o som desligado não volta sozinho" (o `som` aparece).
8. Na regra da miniatura, tirar a câmera da lista na de áudio (em vez de escondê-la): caem "sempre os três" e a de áudio da tela.
9. Trocar a cor do microfone desligado para a neutra: cai "o mudo troca o ícone e a cor".
10. Deixar o sair ativo no `Encerrando`: cai "encerrando tudo trava".
11. No `aplicar`, tirar a conferência do `postos`: cai "nada mudou, nada vai".
12. No `botao_criado`, não zerar o `postos`: cai o "recriado" seguido do "definir".
13. No `chamando::fechar`, tirar o `miniatura::esquecer`: cai "a janela esquecida".
14. No `desenhar`, trocar o `!= 0` das voltas por `> 0`: confere se algum ícone do teste cai (o quadrado do teste é desenhado num sentido só; se não cair, anotar que a regra não zero só aparece nos ícones com furo, como o `mic_off`).
15. No `desenhar`, uma amostra só por pixel: cai "a borda no meio do pixel sai meio transparente".
16. Na tela, fazer o `chamando::minimizar` chamar o `alternar_som` (a janela mexendo no áudio): cai a de CHA-23 do `controles_da_chamada.rs`.

### O teste de verdade (👤, para o responsável)
**A miniatura** (não depende da mídia; com a `MidiaAusente` de hoje, o microfone e a câmera ficam travados até a ativa, e o "Sair" funciona):
1. Ligar do desktop para o web (uma conta de teste em cada; avisar antes: toca como chamada real).
2. Com a janela da chamada aberta, passar o mouse no botão dela na barra de tarefas: na miniatura, os botões do microfone e de sair (na de vídeo, também o da câmera), com os ícones do app e as dicas ("Microfone ligado", "Cancelar"/"Sair da chamada").
3. Atendido no web: o "Sair" da miniatura sai da chamada (o web vê a saída).
4. Na de vídeo, com a mídia ligada: o microfone da miniatura muda o mudo (o ícone fica vermelho, `mic_off`), a câmera desliga e liga.
5. No "Encerrando...", os botões apagados.
6. Reiniciar o Explorer (Gerenciador de Tarefas › Windows Explorer › Reiniciar) no meio da chamada: os botões voltam na miniatura.
7. Em 150 % e 200 % de escala: os ícones nítidos o bastante; no tema claro e no escuro do Windows, visíveis (ver as decisões).

**O áudio independente da janela** (depende da mídia ligada: a feature `nativa`, o `+crt-static` decidido e a `MidiaWebRtc` no `main.rs`):
1. Numa chamada de áudio com o web, falando do web sem parar (uma música perto do microfone).
2. Minimizar a janela da chamada pelo cabeçalho; depois o Alt+F4 nela; depois fechar a principal para a bandeja; depois focar outro app em tela cheia: o som do web não falha em nenhum momento.
3. Voltar pela faixa "Voltar para a chamada": o som segue igual.
4. A pílula "Som" desligada: o web some do alto-falante (e continua me ouvindo); alguém novo entra na chamada (um terceiro no web): também mudo; "Som" ligado: os dois voltam.
5. Tocando um áudio de mensagem num chat, ligar (ou atender): o áudio de mensagem para na hora; tocando uma recebida, o áudio de mensagem segue até atender.

## Decisões
- **O som dos outros na mídia, não no gerenciador:** o gerenciador diz "som ligado/desligado" uma vez, e a `MidiaWebRtc` guarda e aplica em toda assinatura, também nas que nascem depois. Assim o gerenciador não precisa repetir o `som` a cada `sincronizar`, e a regra fica num lugar só (o `saidaAudioMutada` do web, aplicado a cada `tocarAudioRemoto`).
- **O `set_enabled` da trilha recebida** para calar (e não o volume do ADM inteiro): cala só a chamada, e os sons do app (o toque, o aguardando, as mensagens) continuam pela saída deles.
- **O clique pelo `on_button` do Aylis**, e não por um gancho próprio do `WM_COMMAND`: a *subclass* do Aylis já põe o clique na fila antes dos ganchos do app; tratar de novo daria dois cliques.
- **Os ícones desenhados no app**, de 32 × 32, pelo caminho do catálogo: o `Taskbar` do Aylis só lê PNG do disco (a IR-80), e o `ui.render_rgba` pede um controle no form (mexer no `chamando.json`, que outro agente edita). O desenho próprio é pequeno e testável sem janela.
- **As cores pelo tema do app** (`chamada_icone_botao` e `chamada_encerrar`), e não pelo tema da barra do Windows: a miniatura segue o tema do sistema (`SystemUsesLightTheme`), que pode ser outro. Com o app no claro e o Windows no escuro, o ícone ligado sai preto sobre o fundo escuro da miniatura. Fica no 👤 7; se aparecer, o recuo é ler o `SystemUsesLightTheme` no `conversa-sistema` (como o `tema_do_windows`) e escolher a variante pela barra.
- **A câmera escondida, não fora da lista**, na chamada de áudio: o Windows só aceita os botões da primeira vez; quando a de áudio virar vídeo (6.18), o botão aparece sem precisar acrescentar.

## Pendências / próximos passos
- Compilar, formatar, rodar a bateria e as provocações acima; depois, o commit com o hash aqui.
- **O que depende da mídia ligada:** o efeito do `som` na libwebrtc de verdade (o `MotorLiveKit`), o áudio que não falha com a janela minimizada ou na bandeja (o 👤 acima) e, para a 6.23, o aviso do primeiro áudio (`audio_remoto_chegou`, `primeiro_audio_remoto`) antes de ligar o `pre_conexao()`.
- **A 6.14 continua aberta** nas outras linhas: a saída escolhida e o dispositivo de comunicação padrão na libwebrtc (o ADM), reagir ao fone conectado/desconectado e a escolha lembrada ligada na mídia real.
- **IR-80** continua no Aylis (o ícone do catálogo ou dos recursos, o botão escondido e travado); o contorno está no `docs/aylis/pedidos-ao-aylis.md` (linha 12) e um pedido novo para desenhar um ícone em pixels sem controle (linha 24). Quando o Aylis tiver a IR-80, o `telas::chamada::miniatura` passa a pôr os botões no `buttons` do `tskChamando`, e o `conversa-sistema::miniatura` sai.

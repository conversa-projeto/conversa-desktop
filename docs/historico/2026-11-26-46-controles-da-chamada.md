# 2026-11-26 · 46 · Etapa 6.15: os controles da chamada

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.15 (FC-714, CHA-11; FC-951 na parte da janela da chamada); toca a 6.14 (o som dos outros) e a 8.10 (dois atalhos novos na tabela do Sobre); IR-140 e IR-141 🆕
- **Branch:** `lote/2026-11-26-r9-b` (saída da `iron` em `6eb12b2`)
- **Commits:** `94c65b0` (o hash entrou no registro `2026-11-26-48`)

## Contexto
A chamada em curso não tinha tela própria: a janela de "chamando" da 6.6 (`frmChamando`) só dizia a fase, para quem e o tipo, com o botão vermelho. O TODO 6.15 pede o cabeçalho ("Chamando..."/"Em chamada"/"Encerrando...", a duração `mm:ss`, o tipo e as pessoas), as pílulas com estado (microfone, câmera e som vermelhos quando desligados; tela, chat e ponteiro azuis quando ligados), os atalhos e o teclado e o Narrador. Referências: o K `feature/chamada` `TelaChamada.kt` (o `Cabecalho`, o `formatarDuracao` e o `TelaChamadaTest.kt`, o `BotaoAlternar` com o `chamadaEncerrar` nos desligados), o W `CallWindow.vue` e o `CallControlButton.vue`. O web trocou as cores por uma chave verde/cinza em `eaa8bac` (doc 03 CHA-11); o desktop segue o TODO e o Kotlin, com as cores.

## O que foi feito
- **A janela da chamada** é o `frmChamando` (o mesmo form da 6.6, para não mexer no que já liga, toca e fecha por ele; o nome ficou), agora 420×350 sobre o `chamada_fundo` (`app/forms/chamada/chamando.json`):
  - **o cabeçalho** (`pnlCabecalhoChamada`, no `chamada_barra_inferior`): o ponto da fase (`Panel.ponto_chamando`, o `ausente` âmbar, e `Panel.ponto_em_chamada`, o `online` verde), o `lblEstadoChamando`, a duração (`lblDuracaoChamada`, só na ativa) e dois selos (`Label.selo_da_chamada`): "Áudio"/"Vídeo" e "1 pessoa"/"N pessoas" (quem "Entrou" nos dados, ao menos eu: o `peers.size + 1` do web). Os rótulos encaixam à esquerda com o `auto_size` (dentro de um `FlowLayout` o `Label` solto fica com a largura desenhada: o `auto_width` dele recusa, e a primeira foto saiu torta);
  - **o meio:** o ícone do tipo, os nomes (`lblParaQuem`) e "Somente Áudio"/"Vídeo + Áudio" (`lblTipoChamando`, como antes);
  - **a barra das pílulas** (`pnlControlesChamada`, um `FlowLayout` centrado): `btnMicrofone`, `btnCamera`, `btnSom`, `btnTela`, `btnChatDaChamada`, `btnPonteiro` e o `btnDesligar` (o `lblDesligar` saiu: o nome do botão vai no `accessible_name`, e a dica leva o atalho);
  - o `tmrDuracaoChamada` (1 s, ligado só na ativa) atualiza a duração.
- **A regra das pílulas** em `app/rust/src/telas/chamada/chamando.rs` (`pilulas(estado, eu)`, sem tela, com os testes de unidade): o que aparece, o que pode apertar, a cor (`CorDaPilula`: neutra, vermelha, azul), o ícone e o nome para o Narrador:
  - **microfone** sempre; **câmera** na de vídeo (ou com a câmera aberta); **som** sempre. Ligados, neutros (`Button.pilula`, o `chamada_botao`); desligados, **vermelhos** (`Button.pilula_desligada`, o `chamada_encerrar` da paleta, o mesmo do Kotlin), com o ícone cortado (`mic_off`, `videocam_off`, `volume_off`);
  - **sem a mídia local** (a `MidiaAusente` do app até a 6.4, ou quem atendeu só assistindo), o microfone e a câmera ficam vermelhos; na ativa, viram o "Ativar microfone"/"Ativar câmera" do Kotlin (o `ativar_transmissao` do gerenciador; com a ausente, o aviso "Não foi possível acessar o microfone");
  - **tela, chat e ponteiro** só na ativa (o ponteiro só com a tela de outro, como o web), **azuis ligados** (`Button.pilula_ligada`, a `primaria`), neutros desligados. Ficam **travados** até os itens deles (6.30, 6.21, 6.27): a cor já segue o estado (a minha tela no `telas` do gerenciador fica azul);
  - no "Encerrando...", nada aperta.
- **O som dos outros** (`crates/conversa-chamada`): o `EstadoChamada::som_ligado` (ligado em toda chamada nova; "som mudo" no resumo do registro), o `GerenciadorChamadas::alternar_som` (com chamada, mesmo sem a mídia local) e o `MidiaChamada::som`, com o padrão sem efeito: a `MidiaWebRtc` ainda não cala as trilhas recebidas (a 6.14 faz o mudo da saída junto da saída escolhida); a `MidiaFalsa` anota no diário.
- **Os atalhos** da janela (`conversa-modelo` `atalhos.rs`, o `AtalhoDaChamada`; os do Teams): **Ctrl+Shift+O** liga e desliga a câmera e **Ctrl+Shift+H** sai (ou cancela). Valem só com a janela da chamada em foco (o `key_preview` e o `form_key_down` do form), para ninguém desligar sem querer de outra janela; o Ctrl+Shift+M da 8.10 continua de qualquer janela e não se repete aqui. As duas linhas novas na tabela do Sobre (`app/forms/configuracoes/configuracoes.json`, `lytAtalhoCameraNaChamada` e `lytAtalhoSairDaChamada`).
- **Teclado e Narrador:**
  - o `tab_order` da janela da chamada passa pelas pílulas e chega ao botão vermelho (as travadas ficam de fora); o Enter e o Espaço apertam;
  - a recebida (`recebida.json`) ganhou o `tab_order` ("Atender" primeiro) e o `accessible_name` do "Atender" e do "Recusar" (os botões só com ícone não tinham nome para o Narrador: o `access.rs` do Aylis lê o texto, não a dica);
  - cada pílula leva o nome com o estado ("Microfone desligado", "Compartilhando a tela"), posto pelo código com o `tr`. O `Button` do Aylis só diz "alternar" ao Narrador quando está marcado (**IR-140** 🆕), e o `accessible_name` escrito no JSON não passa pelo catálogo (**IR-141** 🆕).
- **Textos** no `app/locales/pt-BR.json` (23 novos) e **estilos** no `app/themes/conversa-claro.json` (os quatro botões, os dois pontos e o selo), só com nomes da paleta.

## Como foi verificado
- `app/rust/tests/controles_da_chamada.rs` (novo; 7 sem janela e as fotos), com o gerenciador do núcleo, a mídia falsa e o servidor e o socket falsos (nenhuma chamada de verdade):
  - `atendida_a_janela_mostra_o_cabecalho_a_duracao_e_as_pilulas`: "Em chamada", o ponto verde, "Áudio", as pessoas, a duração `mm:ss` com o relógio ligado e as pílulas da chamada de áudio;
  - `o_microfone_e_o_som_ficam_vermelhos_desligados_e_voltam`: o clique muda o gerenciador, a mídia (o diário) e a pílula (o estilo, o nome e o ícone);
  - `a_tela_fica_azul_compartilhando_e_o_ponteiro_aparece_com_a_tela_de_outro` (com a câmera vermelha e o `hh:mm:ss` de mais de uma hora);
  - **`atender_e_desligar_so_pelo_teclado`**: o Tab chega ao "Atender" da recebida no primeiro toque, o Enter atende; na janela da chamada, o Tab chega ao botão vermelho em até três toques, e o Enter manda o `sair`;
  - `na_janela_da_chamada_o_ctrl_shift_o_muda_a_camera_e_o_ctrl_shift_h_sai` (com o Ctrl+Shift+M vindo da janela da chamada) e `o_ctrl_shift_h_na_janela_principal_nao_desliga`;
  - `as_cores_das_pilulas_sao_as_da_paleta` (os estilos do tema).
- Testes de unidade: 6 no `telas::chamada::chamando` (os do `TelaChamadaTest.kt` para a duração e as regras das pílulas), 1 no `conversa-modelo` (`atalhos.rs`) e 1 no `conversa-chamada` (`tests/gerenciador.rs`, o som); `iniciar_chamada.rs` acompanha o botão sem o rótulo; `atalhos.rs` confere as duas linhas novas do Sobre.
- As fotos (`--ignored`), em `target/fotos-r9-b`: `chamada-chamando.png`, `chamada-mudo-e-sem-som.png`, `chamada-video-minha-tela.png`, `chamada-video-tela-do-outro-sem-camera.png`, `chamada-encerrando.png`.
- Os dois *clippy*, o `cargo fmt --check` e os testes do `conversa`, do `conversa-chamada` e do `conversa-modelo`; as provocações e a bateria inteira estão no registro `2026-11-26-48`.

## Decisões
- **O mesmo form**, não um novo: o `frmChamando` já é a janela da chamada que liguei e da atendida (6.6, 6.8), com a bandeja e a miniatura da 6.12; trocar o nome mexeria em tudo isso sem ganho.
- **As cores do TODO e do Kotlin, não a chave do web** (`eaa8bac`): vermelho desligado e azul ligado são o que o TODO e o FC-714 pedem; a chave verde/cinza fica anotada no doc 03.
- **As travadas aparecem**: tela, chat e ponteiro ficam à mostra e travados na ativa até os itens deles, como o "Ligar novamente" ficou até a 6.6; a regra das cores já vale.
- **Os atalhos da câmera e do sair só na janela da chamada**: sair com uma tecla de qualquer janela é fácil de apertar sem querer; o mudo, que não perde nada, segue global.

## Pendências / próximos passos
- O som dos outros na `MidiaWebRtc` (as trilhas recebidas caladas) fica com a 6.14.
- A tela (6.30), o chat (6.21) e o ponteiro (6.27) ligam as pílulas que já estão no form.
- IR-140 e IR-141 no doc 09 (o nome com o estado é o contorno).
- O teste com o Narrador de verdade é da 9.x (IR-26), 👤.

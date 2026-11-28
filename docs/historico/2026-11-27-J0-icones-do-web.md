# 2026-11-27 · J0 · Os ícones do web (Heroicons) no desktop

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8), junto das cores do web (`2026-11-27-I0`); cita o fluxo "Aylis (antes Iron)"
- **Tipo:** código
- **Itens:** paridade visual com o web (doc 03 §6); IR-143 (pacote de ícones de traço, feito na `aylis-conversa`, sem commit); pedido 29 do `docs/aylis/pedidos-ao-aylis.md`
- **Branch:** `iron` (Aylis: `aylis-conversa`, sem commit)
- **Commits:** `7628aec` (app); Aylis: sem commit

## Contexto
O responsável pediu os mesmos ícones do web. O `conversa-web` não usa biblioteca: os ícones são os SVG do **Heroicons** escritos nos `.vue` (o outline de 24 com traço de 1,5, quase sempre; o mini de 20 e o solid de 24, preenchidos, em alguns lugares). O desktop usava subconjuntos do Material Symbols e do Fluent.

## O que foi feito
- **Aylis (`aylis-conversa`, sem commit), IR-143:** o pacote `aylis-icons` só tinha caminhos preenchidos. Agora (`crates/aylis-core/src/icons.rs`):
  - o cabeçalho `# stroke: 1.5` faz do pacote um pacote de contorno: os caminhos vão para o `Icon.stroke` e são traçados com essa espessura (no `viewBox`), com pontas e junções redondas; a linha aceita uma terceira coluna com a espessura daquele ícone (`nome<TAB>d<TAB>2`, para os que o web desenha com `stroke-width="2"`);
  - o `Icon` ganhou o `stroke_width` (0 = o padrão de antes, `size / 12`), usado no `draw`;
  - o cabeçalho `# fill-rule: evenodd` preenche com a regra par-ímpar (o `Path::even_odd`), a dos furos do Heroicons mini e solid;
  - o `subset` mantém as duas linhas; dois testes de unidade no próprio arquivo (`icons::tests`).
- **Os pacotes do app**, montados dos `.vue` do web desta máquina (nada baixado), com a licença MIT da Tailwind Labs:
  - `app/assets/icons/heroicons.txt`: 57 ícones outline (`# stroke: 1.5`): `seta-voltar`, `lupa`, `telefone`, `video`, `video-desligado`, `tela`, `pasta-aberta`, `pessoas`, `brilhos`, `fechar` (e `fechar-forte`, `fechar-grosso`), `mais` (e `mais-forte`), `emoji`, `microfone`, `microfone-desligado`, `relogio`, `enviar`, `chat`, `sino`, `clipe`, `sair`, `recolher-menu`, `chevron-direita`, `chevron-esquerda`, `ajustes`, `nova-janela`, `alfinete`, `alto-falante`, `alto-falante-mudo`, `adicionar-pessoa`, `cursor`, `balao`, `baloes`, `expandir`, `recolher`, `modo-unica`, `modo-destaque`, `modo-grade` (os `<rect>` do `CallWindow.vue` convertidos em caminho), `telefone-desligar`, `olho`, `olho-cortado`, `check`, `check-circulo`, `lixeira`, `trocar-camera`, `nuvem-enviar`, `megafone`, `baixar`, `seta-direita`, `aumentar`, `diminuir`, `usuarios`, `ferramenta`…;
  - `app/assets/icons/heroicons-solid.txt`: 5 (`tocar`, `pausar`, `parar`, `enviar`, `pasta`);
  - `app/assets/icons/heroicons-mini.txt`: 15 (`fechar`, `chevron-baixo`, `chevron-direita`, `reticencias`, `pessoas`, `responder`, `usuario`, `copiar`, `emoji`, `seta-baixo`, `seta-efetuada`, `seta-recebida`, `lapis`, `aviso`, `check`).
- **Na miniatura da barra de tarefas** (`telas/chamada/miniatura.rs`): o app pinta o ícone em pixels só pelo preenchimento (pedido 24), então o `icone_preenchido` troca os ícones de traço das pílulas pelos preenchidos do Material na miniatura.
- **Trocas nos forms (140 citações em 34 forms, onde o web mostra o ícone equivalente):**
  - barra da esquerda (`principal.json`): 9 (Chat, Atividades, Chamadas, Anexos, ocultar/mostrar menu, sair, voltar para a chamada, o aviso sem tempo real);
  - lista de conversas (`conversas.json`): 8; pesquisa em todos: 1 no form e 1 no código;
  - chat (`chat/chat.json`, depois do commit do registro `2026-11-27-H0`): 32 (o cabeçalho: pesquisar, pastas, resumir, participantes, tela, vídeo, voz; o campo: anexar, enviar, gravar, agendar, agendadas, emoji, os quatro "não…", a postagem, a confirmação, o código; o menu da mensagem: abrir, responder, no privado, encaminhar, copiar, pedir confirmação, ocultar, mais emojis; as setas de ir ao final);
  - os outros forms do chat (seleção, resumo, pesquisa na conversa, agendadas, agendar, encaminhar, inserir código, figurinhas, prazo, quem precisa confirmar, gravação, soltar arquivos, nova votação): 30;
  - chamada (`chamando`, `recebida`, `adicionar`, `escolher_tela`): 23; histórico de chamadas: 3; câmera: 3;
  - pastas e pasta aberta: 12; dados do grupo, perfil de outro usuário: 6; anexos: 2; atividades: 1; configurações: 1; visualizadores (imagem, office, pdf, vídeo): 9.
- **No código:** `telas/chamada/chamando.rs` (as pílulas e o expandir; a pílula da tela com o mesmo ícone compartilhando ou não, como o web), `telas/chamada/mod.rs`, `telas/chamadas/mod.rs` (a seta do web: para dentro na recebida e na perdida, que se distingue pela cor), e os ícones do vazio em `chamadas`, `atividades`, `pasta_aberta` e `pesquisa`.
- Os testes que conferem o nome do ícone seguiram (`arrastar_e_soltar`, `chamada_recebida`, `iniciar_chamada`, `controles_da_chamada`, `historico_de_chamadas`) e o teste novo `app/rust/tests/icones_do_web.rs`: todo caminho dos três pacotes é lido pelo Aylis (um caminho recusado sumiria calado do `register_icon_pack`), o outline é traço e os outros preenchidos com `evenodd`, e todo `heroicons*:` citado nos forms e no código existe no pacote.
- O "Gerar código" tirou do `material.txt` e do `fluent.txt` os ícones que ninguém mais cita; voltaram ao `material.txt` os cinco que só o código da miniatura cita (`mic-fill`, `mic_off-fill`, `videocam-fill`, `videocam_off-fill`, `call_end-fill`).

## Como foi verificado
- `cargo test -p aylis-core --lib icons::` na `aylis-conversa` (com o `target-conversa`).
- `aylis-tool generate app/Conversa.aylisproj`, `cargo fmt -p conversa`, `cargo build -p conversa` e os testes acima com o `CARGO_TARGET_DIR=%USERPROFILE%\.aylis\target-icones` (o app aberto trava o target comum).
- `cargo build -p conversa`: passa, sem aviso de ícone que falta.
- Passam: `icones_do_web` (novo), `arrastar_e_soltar`, `chamada_recebida`, `iniciar_chamada`, `historico_de_chamadas`, `componentes`, `mensagens_do_chat`, `acoes_da_mensagem`, `envio_no_chat`, `pastas_no_chat` e os testes de unidade (287 de 288).
- **Falham sem relação com os ícones** (o estado da árvore antes desta mudança): no `controles_da_chamada`, três testes que esperam a câmera escondida na chamada de áudio (o `chamando::pilulas` mostra o "Ativar vídeo" na de áudio ativa) e o teste de unidade `na_de_audio_o_microfone_e_o_sair_e_a_camera_escondida`, pelo mesmo motivo; no `textos_e_cores`, seis textos do catálogo sem uso ("Código na mensagem", "Destaque", "Detalhe do status", "Grade", "Mensagem para o chat da chamada", "Tela única").
- O botão da miniatura com o ícone desenhado (`a_miniatura_mostra_os_tres_botoes_com_os_icones_e_segue_o_mudo`) falhou com os ícones de traço e passou depois do `icone_preenchido` da miniatura.
- Fotos (`--ignored`, `CONVERSA_FOTOS`): `fotos_do_chat`, `fotos_dos_controles` e `fotos_das_pastas` mostram a barra da esquerda, a lista, o cabeçalho do chat, o campo, as pílulas da chamada e o painel das pastas com os desenhos do web. A primeira rodada mostrou o vídeo, o clipe e o "ocultar menu" tortos: um `m` relativo do começo do caminho virou `M` sem o `l` dos pares seguintes; corrigido no gerador dos pacotes.

## Decisões
- Três pacotes, e não um, porque o `viewBox` e o jeito de pintar são do pacote (24 traço, 24 preenchido, 20 preenchido), como no web.
- Os nomes em português, pelo papel (`lupa`, `telefone`, `clipe`); o sufixo `-forte`/`-grosso` é o mesmo desenho com o traço de 2/2,5 que o web usa naquele lugar.
- **Ficaram como estavam (sem par no web, ou fora do alcance):**
  - os botões da miniatura da barra de tarefas: o Material preenchido (acima);
  - os ícones por tipo de arquivo (pdf, documento, vídeo, áudio, imagem quebrada) do chat, dos anexos e dos arquivos: o web mostra um "documento" só, sem o tipo;
  - os da bolha das mensagens (status ✓, enviando, oculta, chamada, postagem) e os que o código do chat troca (tocar/pausar do áudio, do vídeo e da gravação): `telas/chat/` é de outro trabalho em curso;
  - minimizar e manter por cima da chamada, a escolha da tela (monitor/janela), o menu de anexar (`mni*`), o abrir no programa do sistema dos visualizadores, o tocar/som do visualizador de vídeo, o criar grupo (imagem/emoji), o sair do grupo, os `EmptyState` genéricos (`componentes/estado.json`), o `chevron-right` dos acessos e o `circle` dos dispositivos.

## Pendências / próximos passos
- Commit da IR-143 na `aylis-conversa`, com a bateria "antes do commit" do Aylis.
- Os ícones da bolha e dos tocadores, quando o trabalho em `telas/chat/` terminar.

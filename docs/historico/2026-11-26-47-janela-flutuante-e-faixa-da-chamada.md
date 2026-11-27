# 2026-11-26 · 47 · Etapa 6.17: a janela flutuante e o "voltar para a chamada"

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.17 (FC-717, CHA-13; doc 03 §7.6); toca a 6.12 (os botões da miniatura) e a IR-80 (conferida: continua)
- **Branch:** `lote/2026-11-26-r9-b`
- **Commits:** `ec6db6a` (o hash entrou no registro `2026-11-26-48`)

## Contexto
Com os controles da 6.15 (registro `2026-11-26-46`), a janela da chamada (`frmChamando`) ainda era um diálogo com a borda do sistema no meio da tela. O TODO 6.17 pede o form próprio sem borda, no topo (opcional), arrastável pelo cabeçalho e redimensionável (mínimo 320×240; 420×350 no canto superior direito), minimizar e expandir; a faixa "voltar para a chamada" na janela principal (K `BannerChamada.kt`, o `ComBannerDaChamada`; W `components/CallBar.vue`); e os botões da miniatura da barra de tarefas (mudo, câmera, sair), se o Aylis 0.12 deixar (IR-80).

## O que foi feito
- **A janela flutuante** (`app/forms/chamada/chamando.json`):
  - `border_style` `custom` (sem a barra do sistema; as bordas continuam redimensionando, como a `TitleBar` do Aylis espera), `position` `top_right` (o canto da área útil do monitor, sem a barra de tarefas), 420×350, `min_width` 320 e `min_height` 240 (o `set_min_inner_size` da janela), `topmost`;
  - **o cabeçalho arrasta**: o `on_pointer_down` do `pnlCabecalhoChamada` pede o `WindowCommand::StartDrag` (os rótulos deixam o clique passar), e o duplo clique, o `ToggleMaximize`, como a barra do sistema (`telas::chamada::chamando::no_cabecalho`); o cursor de mover;
  - **três botões no cabeçalho** (`Button.cabecalho_da_chamada`): o alfinete (`btnFixarChamada`: tira e põe o `topmost`, com o ícone e o nome trocados, "Manter por cima"/"Deixar de manter por cima"), "Minimizar" (`btnMinimizarChamada`, a barra de tarefas; o Alt+F4 faz o mesmo, como o "×" de antes) e "Expandir" (`btnExpandirChamada`, o `ToggleMaximize`; o `on_resize` do form troca para "Restaurar" quando expandida). Entram no `tab_order` depois do botão vermelho;
  - **a vista `estreita`** (menos de 400 de largura): somem o selo das pessoas e o ícone do meio, e as pílulas encolhem (38, o vermelho 48, o espaço 4) para caberem numa linha no mínimo de 320;
  - nada disso desliga: só o botão vermelho, o Ctrl+Shift+H, a bandeja e a miniatura.
- **A faixa "Voltar para a chamada"** no alto da principal (`app/forms/principal.json`, o `pnlFaixaDaChamada` acima da faixa "sem tempo real", no `chamada_atender`, a cor da "faixa da chamada minimizada" do `docs/design/cores.md`): o botão `btnVoltarParaAChamada` (`Button.faixa_da_chamada`, texto `sobre_primaria`) e a duração à direita (`lblDuracaoNaFaixa`, só na ativa). Aparece em `Chamando`, `Conectando` e `Ativa` (as fases do Kotlin), some no fim. O clique (ou o Enter com o foco nela) mostra a janela da chamada (minimizada, volta: `WindowCommand::Show`) e a traz para a frente com o foco (`bring_to_front`). O nome para o Narrador leva a duração ("Voltar para a chamada (01:05)"). A lógica em `app/rust/src/telas/chamada/faixa.rs`, ligada na ponte do gerenciador (`telas/chamada/mod.rs`); o relógio de 1 s da janela da chamada atualiza as duas durações; o handler no `app/rust/src/forms/principal.rs`.
- **Os botões da miniatura**: o `on_button` do `tskChamando` vai ao `chamando::na_miniatura`, na ordem do TODO: 0 o microfone, 1 a câmera, 2 sair (os mesmos comandos das pílulas e do botão vermelho; antes, o 0 era o sair, da 6.12). **A IR-80 continua** no Aylis 0.12 da `aylis-conversa` (`4792104e`): o `taskbar.rs` lê o ícone de cada botão com `std::fs::read` (só um arquivo no disco; nem o `material:` nem os recursos do app) e não esconde nem trava botão. Sem ícone, seria um quadrado vazio: o `buttons` fica vazio, e os botões não aparecem.
- Textos novos no `pt-BR.json` (7) e os dois estilos no `conversa-claro.json`, só com a paleta.

## Como foi verificado
- `app/rust/tests/controles_da_chamada.rs`, mais 5 sem janela (com a mídia falsa e o servidor falso):
  - `a_janela_e_sem_borda_no_canto_superior_direito_por_cima_e_com_o_minimo_de_320_por_240`;
  - `arrastar_pelo_cabecalho_move_a_janela_e_o_duplo_clique_expande` (o `StartDrag` no cabeçalho, nenhum no meio);
  - `os_botoes_do_cabecalho_minimizam_expandem_e_tiram_de_cima_sem_desligar` (o `Minimize`, o `ToggleMaximize`, o `topmost` e o `UpdateLevel`; nenhum `sair`);
  - `a_faixa_aparece_na_principal_durante_a_chamada_traz_a_janela_e_some_no_fim` (o texto, a duração, o nome com a duração, o `Show` e o "vir para a frente" da janela minimizada; o fim tira a faixa);
  - `os_botoes_da_miniatura_sao_o_microfone_a_camera_e_sair`.
- `iniciar_chamada.rs`: o `o_botao_da_miniatura_cancela_pelo_mesmo_comando` com a ordem nova (o 0 e o 1 não desligam; o 2 cancela).
- As fotos (`--ignored`), em `target/fotos-r9-b`: as cinco da 6.15 já sem a borda e com o cabeçalho novo, `chamada-no-minimo.png` (320×240, a vista estreita) e `chamada-faixa-na-principal.png`.
- Os dois *clippy* e o `cargo fmt --check`; as provocações e a bateria no registro `2026-11-26-48`.

## Decisões
- **O cabeçalho próprio, não a `TitleBar` do Aylis**: a `TitleBar` desenha o título do form depois dos filhos e o vermelho do "×" com cores fixas; um `Panel` com o `on_pointer_down` faz o mesmo arrasto (o `StartDrag`, como ela) com os nomes da paleta.
- **Por cima ligado de começo, com o alfinete**: o doc 03 §7.6 fala da flutuante "sempre por cima" e "opcional"; o alfinete deixa a pessoa tirar. A escolha não é lembrada (cada chamada começa por cima).
- **Expandir é maximizar**: no desktop a janela é do sistema; "Expandir" ocupa a tela (o `ToggleMaximize`), e "Minimizar" vai para a barra de tarefas (doc 03 §7.6: "Minimizar = minimizar a janela do sistema").
- **A faixa nas fases do Kotlin** (sem o "Encerrando..."), com a duração do web; o "Abrir chamada" do web para a de vídeo é esta mesma faixa.

## Pendências / próximos passos
- Os botões da miniatura à mostra esperam a IR-80 (o ícone do catálogo ou dos recursos no `Taskbar`, e o esconder/travar).
- **Teste ⚠️ 👤** (fica `[ ]`): arrastar a janela para outro monitor e fechar a principal para a bandeja sem derrubar a chamada pedem dois monitores e alguém olhando. Nos testes sem janela, o `StartDrag` sai do cabeçalho e a janela da chamada não tem dona (a principal escondida não a leva).

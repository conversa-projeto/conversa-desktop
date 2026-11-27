# 2026-11-26 · 48 · O fecho do lote B da rodada 9 (TODO 6.15, 6.17): provocações, fotos e bateria

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** documentação
- **Itens:** TODO 6.15, 6.17
- **Branch:** `lote/2026-11-26-r9-b`
- **Commits:** `94c65b0` (6.15, registro `2026-11-26-46`), `ec6db6a` (6.17, registro `2026-11-26-47`) e este

## Contexto
O fecho dos dois commits do lote: as provocações de cada teste novo de regra, as fotos sem janela, a bateria inteira e os hashes no `TODO.md` e nos registros 46 e 47.

## O que foi feito
- **Provocações: 25 de 25 pegas** (cada uma estraga uma regra, roda só o teste dela e restaura o arquivo, conferido pelo hash e com a data atualizada):
  - `conversa-chamada` e `conversa-modelo`: o som sem ir à mídia (P01), o som alternando sem chamada (P02), a chamada nova sem som (P03), o Ctrl+H sem o Shift saindo (P04);
  - as pílulas (`chamando.rs`): o desligado neutro (P05; a primeira rodada não aplicou, porque o `rustfmt` quebra o `if` em linhas, e foi feita à parte), o ligado sem o azul (P06), a duração sem as horas (P07), zero pessoas (P08), o ponteiro sem a tela de outro (P09), o microfone sem a mídia apertando chamando (P10), o Ctrl+Shift+H mudando a câmera (P11), o clique do microfone indo ao som (P14), a pílula sem o nome com o estado (P15), o relógio da duração desligado (P16), o Ctrl+Shift+H valendo na principal (P25);
  - os forms e o tema: a recebida sem o `tab_order` (P12) e o "Atender" sem nome (P13), a janela com a borda do sistema (P18), o mínimo de 300 (P19), o vermelho trocado pela cor principal (P24);
  - a janela e a faixa (6.17): o cabeçalho minimizando em vez de arrastar (P17), o alfinete que não tira de cima (P20), a faixa que não some no fim (P21) e a que não mostra a janela minimizada (P22), a miniatura com o sair no primeiro botão (P23).
- **Fotos** (`$env:CONVERSA_FOTOS='...\target\fotos-r9-b'`, `cargo test -p conversa --test controles_da_chamada fotos -- --ignored`): `chamada-chamando.png`, `chamada-mudo-e-sem-som.png`, `chamada-video-minha-tela.png`, `chamada-video-tela-do-outro-sem-camera.png`, `chamada-encerrando.png`, `chamada-no-minimo.png` e `chamada-faixa-na-principal.png`.
- Os hashes da 6.15 e da 6.17 no `TODO.md` e nos registros 46 e 47.

## Como foi verificado
- A sessão do agente parou no desligamento da máquina antes do fim da bateria; na retomada (2026-11-27): `controles_da_chamada`, `chamada_recebida`, `iniciar_chamada`, `atalhos` e o `conversa-chamada` passam. A bateria inteira (`cargo test --workspace --no-fail-fast`) rodou na junção da rodada 9 (registro `2026-11-27-01`), com o lote A junto.

## Decisões
- Nenhuma nova (as dos registros 46 e 47).

## Pendências / próximos passos
- 6.17: os botões da miniatura à mostra (⛔ IR-80) e o teste com dois monitores (⚠️ 👤).
- 6.14: o som dos outros na `MidiaWebRtc`.
- IR-140 e IR-141 no Aylis (a `aylis-conversa` não foi mexida).

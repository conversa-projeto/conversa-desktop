# 2026-11-15 · 57 · Etapa 3.8: o "Hoje" depois da meia-noite

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.8 (a quarta linha); FC-306; MSG-02
- **Branch:** `lote/2026-11-15-r6-c` (da `iron`, `4995569`; rodada 6, lote C)
- **Commits:** `c9be2e4`; a marca do `TODO.md` e este campo, no commit seguinte

## Contexto
Os separadores de dia do chat ("Hoje", "Ontem", "sáb., 14/11/2026"; 3.8, registro `2026-11-13-28`) eram calculados com a hora do sistema quando a linha era feita. Com o chat aberto na virada do dia, as linhas à mostra ficavam com o rótulo do dia anterior (o "Hoje" de ontem) até a lista refazê-las. O web refaz os rótulos a cada desenho (`MessageList.vue`), e o Kotlin recalcula o "hoje" a cada composição (`ChatTela.kt`); aqui a lista só refaz uma linha quando ela muda ou aparece.

## O que foi feito
- **`app/rust/src/telas/chat/virada.rs`** (novo):
  - `espera_ate_a_virada`: os milissegundos até o começo do dia seguinte no fuso local, com um segundo de folga, entre 1 s e um dia de 25 horas. Com o horário de verão no caminho, vale a meia-noite do fuso novo quando ela existe (na volta, ela vem uma hora depois); na ida à meia-noite, ela não existe, e o dia começa na hora da mudança;
  - o relógio da tela, no `Ui` (`usar_o_relogio`, `agora`, `hoje`): o do sistema e, nos testes, o `RelogioControlado`;
  - `ligar`: o `tmrVirada` refaz os rótulos no disparo e já arma; o disparo adiantado (o relógio ainda no dia anterior) só arma de novo;
  - o dia dos rótulos à mostra fica no `Ui`: no disparo e na volta da janela, a lista refaz as linhas (`VirtualList::refresh`) só se o dia mudou;
  - `janela_escondida` e `janela_voltou`: o temporizador para com a janela escondida e arma de novo na volta; o chat aberto com a janela escondida (um `conversa://` com o app na bandeja) também só arma na volta.
- **`app/forms/chat/chat.json`:** o `tmrVirada` (um `Timer` de um disparo, desligado; o código arma), no fim do form, depois do `itcMensagens`. É componente novo, nada mudou de nome nem de lugar. O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (e `cargo fmt -p conversa` depois). O `code-sync.json` leva também o *hash* novo do `itcMensagens_intercept`, que a 7.10 mudou (`8872b0b`) sem gerar de novo.
- **`app/rust/src/telas/chat/ligacao.rs`:** o `abrir` liga o `tmrVirada` (`virada::ligar`, depois dos menus da mensagem), e o rótulo do dia da linha usa o `virada::hoje` (antes, a hora do sistema direto).
- **`app/rust/src/telas/janela_escondida.rs`:** o `esconder` para o `tmrVirada` (`chat::virada::janela_escondida`), e o `mostrar` refaz os rótulos se o dia mudou e arma de novo (`chat::virada::janela_voltou`); a documentação do módulo diz isso.
- **`app/rust/src/telas/chat/mod.rs`:** o `pub mod virada;`, no fim da lista dos módulos.
- **`app/rust/tests/virada_do_dia.rs`** (novo): o teste sem janela, com o banco em memória, o servidor e o socket falsos e o `RelogioControlado` na tela; as fotos, à parte (`--ignored`).

## Como foi verificado
- **De unidade** (`virada.rs`): a espera até a meia-noite local com a folga (23:59:30 em Brasília dá 31 s; meio-dia, 12 h; a meia-noite exata, a próxima; em UTC, outra hora); o horário de verão (a ida à meia-noite, que não existe: 2 h; a volta, que repete a hora: 3 h; a mudança à tarde: a meia-noite do fuso novo); e os limites (entre 1 s e 25 h, a espera mais curta).
- **Sem janela** (`app/rust/tests/virada_do_dia.rs`, `o_rotulo_do_dia_vira_na_meia_noite_e_na_volta_da_janela`), com o `RelogioControlado` às 23:59:30 do domingo e as mensagens ao meio-dia do sábado e do domingo (no fuso da máquina), e o tempo do `Ui` adiantado pelo `advance`:
  - antes da meia-noite, "Ontem" e "Hoje", e o `tmrVirada` armado para 31 s;
  - o disparo adiantado (o relógio às 23:59:50) não muda nada e arma para o resto (11 s);
  - na meia-noite, "sáb., 14/11/2026" e "Ontem", e ele arma para a próxima (mais de 23 h);
  - com a janela escondida, ele para, e o dia que vira (o relógio na terça, o `Ui` 25 h adiante) não muda nada; na volta, "sáb., 14/11/2026" e "dom., 15/11/2026", e ele arma de novo; a volta no mesmo dia deixa os rótulos e arma de novo;
  - o chat aberto de novo com a janela escondida fica parado até a volta.
- **14 provocações, 14 pegas** (`provocar-lote.ps1`, cada uma desfeita e conferida):
  - pelos de unidade: a meia-noite do fuso novo tomada na ida do horário de verão, a espera sem a folga e o dia seguinte trocado pelo de hoje;
  - pelo sem janela: a lista refeita só quando não havia dia, a lista nunca refeita, o `tmrVirada` não armado ao abrir, armado com a janela escondida, não parado ao esconder (no `virada.rs` e no `janela_escondida.rs`), a volta sem refazer, o rótulo pela hora do sistema, o `ligar` fora da abertura do chat, o relógio da tela trocado pelo do sistema e a espera fixa.
- **As fotos** (`fotos_da_virada`, ignorado; `CONVERSA_FOTOS`, `C:\Users\danie\Desktop\GIT\conversa-projeto\conversa-desktop\target\fotos`, olhadas uma a uma): `virada-antes.png` (às 23:59:30: "Ontem" e "Hoje"; é o que o código antigo mostrava depois da meia-noite, até a lista refazer) e `virada-depois.png` (às 00:00:01: "sáb., 14/11/2026", com a pílula mais larga, e "Ontem"). A mudança não mexe na faixa do "Responder", na barra da gravação nem nos menus do campo e do "+" (o temporizador não aparece; a pílula do dia já existia).
- `cargo fmt -p conversa`, os dois `cargo clippy -p conversa` (`--all-targets -- -D warnings` e a regra de produção) e `cargo test -p conversa --no-fail-fast`: 471 passaram, 0 falharam, 41 ignorados, com os *doctests*. O *clippy* pegou o `std::mem::replace` com `Some` (`mem_replace_option_with_some`; agora `Option::replace`), depois das provocações, sem mudar o que o código faz.

## Decisões
- **Um temporizador só, de um disparo, para a próxima meia-noite**, e não um relógio a cada minuto: não há relógio da tela que já rode (o `tmrNaoPerturbe` só roda com o modo ligado, e o `tmrAudio` só com o áudio tocando). Com a janela escondida, ele para; a volta confere o dia.
- **Um segundo de folga** depois da meia-noite: o temporizador do sistema pode adiantar alguns milissegundos, e o disparo adiantado só arma para o resto (não refaz à toa).
- **A lista refaz só as linhas à mostra** (`VirtualList::refresh`): as outras ganham o rótulo do dia novo quando aparecem, como já era.
- **O relógio da tela** é o mesmo `Relogio` do `conversa-modelo` que o núcleo usa, guardado no `Ui`; os testes põem o controlado sem esperar a meia-noite de verdade.

## Pendências / próximos passos
- 👤 **Teste:** comparação visual com o web (a quinta linha da 3.8; capturas dos dois).
- A pasta aberta (3.22, `telas/pasta_aberta/ligacao.rs`) tem os mesmos separadores e o mesmo cálculo do "hoje", e a lista das conversas mostra "Ontem" na hora da última mensagem (`telas/conversas/mod.rs`, `agora_local`): os dois também ficam com o dia anterior até refazerem as linhas. Ficam para quando alguém mexer neles (podem usar o mesmo `virada::hoje` e um temporizador como este).
- A suspensão do computador: o temporizador conta pelo tempo do `Ui`; se o computador dormir na meia-noite, os rótulos viram quando ele disparar ou quando a janela voltar.

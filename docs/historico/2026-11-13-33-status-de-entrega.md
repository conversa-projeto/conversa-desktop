# 2026-11-13 · 33 · Etapa 3.11: o status de entrega

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.11 (as três linhas); FC-309, MSG-08, MSG-10; S27 (anotada)
- **Branch:** `iron`
- **Commits:** (preencher) (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A 3.11 põe o status de entrega nas minhas mensagens. O web (`MessageBubble.vue`) desenha, fora da bolha e à direita dela, um ícone de 14 px, com 4 de vão e 4 acima do fim da bolha:
- `enviando`: o relógio, cinza (`surface-600`);
- `visualizada`: ✓✓ na cor primária;
- `recebida`: ✓✓ cinza;
- o resto: ✓ cinza.

Só nas minhas com id positivo. A de chamada não tem status, mas guarda o lugar (`w-3.5`), para as bolhas ficarem alinhadas.

O Kotlin (`statusEntrega`, `IconeStatus`) tem a mesma ordem, mais duas coisas:
- a que falhou (o ícone de erro, vermelho);
- a otimista (id negativo) com o relógio.

A TODO pede o relógio também na otimista.

A segunda linha (o WS 3 → `GET /mensagem/status`, só nas minhas, com o `excluida_em`) já estava no núcleo desde a sincronização (`sincronizacao.rs`, `atualizar_status`, com o teste `ws3_atualiza_o_status_so_nas_minhas_mensagens_e_o_oculto_em_todas`). A tela acompanha o banco: a linha que muda é preenchida de novo.

## O que foi feito

### `conversa-modelo`
- **`chat.rs`:** `StatusEntrega` (`Enviando`, `Falhou`, `Enviada`, `Entregue`, `Lida`) e `status_entrega(mensagem)`, na ordem do Kotlin:
  - a que falhou;
  - a que sai (o `enviando` ou o id negativo);
  - a vista;
  - a recebida;
  - a enviada.

  A vista vence a recebida.

### O app
- **`forms/chat/chat.json`** (o visual todo no form):
  - as três bolhas minhas (a de texto, a oculta e a de chamada) passam para dentro de um `Layout` novo, o `lytLinhaPropria` (`auto_size`), sem mudar nada nelas;
  - nele, à direita, a coluna do status `lytStatusPropria`: `most_right`, 14 de largura e 4 de vão à esquerda. O `most_right` encaixa antes das de cima, e a bolha (`self_align: end`) termina antes da coluna;
  - na coluna, os cinco ícones, embaixo (`align: bottom`, 14 de altura, 4 acima do fim) e escondidos. Cada um tem o desenho, a cor da paleta e o nome acessível do Kotlin:

    | Ícone | Desenho | Cor | Nome acessível |
    |---|---|---|---|
    | `icoEnviando` | `material:schedule` | `status_entregue` | "Enviando" |
    | `icoEnviada` | `material:check` | `status_entregue` | "Enviada" |
    | `icoEntregue` | `material:done_all` | `status_entregue` | "Entregue" |
    | `icoLida` | `material:done_all` | `status_lida` | "Lida" |
    | `icoFalhou` | `material:error` | `erro` | "Não enviada" |

    São os do Kotlin (`AccessTime`, `Check`, `DoneAll`, `ErrorOutline`), do pacote Material Symbols do Aylis. As cores são as da paleta: `status_entregue` e `status_lida` já estavam no `.aylisproj`, do doc `cores.md` §7.8.
- **`assets/icons/material.txt`** (novo): o gerador põe nele só os 4 desenhos usados, com a licença (Apache-2.0, Google).
- **`telas/chat/mod.rs`:** `ColunaDoStatus` e `coluna_do_status(mensagem, minha, de_chamada)`:
  - `Nenhuma` na de outra pessoa;
  - `Vazia` na minha de chamada;
  - o ícone do status nas outras minhas, a oculta também, como no web.
- **`telas/chat/ligacao.rs`, `preencher_o_status`:**
  - mostra a linha própria só na minha e deixa à mostra só o ícone do status;
  - devolve a largura da coluna, que sai da largura máxima da bolha. As duas juntas ficam nos 75% da linha (o `max-w` do web vale para a bolha com o status).
- **O gerado** (`app/code-sync.json`, `app/rust/generated/`) refeito pelo `aylis-tool generate`.

## Como foi verificado
- **`conversa-modelo`, `o_status_de_entrega_na_ordem_do_kotlin`:** os casos do `ChatTest.kt` e a ordem entre os campos.
- **Teste de unidade** (`telas/chat/mod.rs`), `a_coluna_do_status_so_nas_minhas_e_vazia_na_de_chamada`: a de outra pessoa, a de chamada, a oculta e a otimista.
- **`app/rust/tests/status_no_chat.rs` (novo)**, com a janela, o núcleo de verdade e os servidores falsos, `o_icone_segue_o_status_e_o_ws3_troca_na_hora` (**o Teste: "ler no web muda o ícone no desktop"**):
  - cada linha mostra o seu: ✓, ✓✓ cinza e ✓✓ azul; a do Bruno sem a coluna; a de chamada com a coluna vazia; a oculta com o ✓✓ cinza; um ícone por linha;
  - pelo desenho: o ✓ e o ✓✓ recebido na cor `status_entregue`, o visto na `status_lida`, e o ✓✓ com mais traço que o ✓;
  - a de chamada e a oculta alinhadas com a de texto;
  - 4 entre a bolha e a coluna, o ícone de 14, embaixo, 4 acima do fim da bolha;
  - a longa vai até os 75% da linha menos a coluna;
  - o servidor marca a 1 e a 2 como vistas e o socket manda o WS 3: os ícones viram ✓✓ azul;
  - a que sai mostra o relógio (cinza) até a resposta, e depois o ✓;
  - a recusada (403) mostra o ícone de erro em vermelho, com o "Não enviada".
  - Passou 3 vezes seguidas.
- **As fotos** (`fotos_do_chat` e `fotos_do_envio`, ignorados):
  - a direta das fotos tem agora as três situações (✓, ✓✓ cinza, ✓✓ azul) e a chamada alinhada;
  - a do envio tem a que ainda sai, com o relógio (`Modo::Parado` no servidor falso, que não responde).
- **16 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - na regra do modelo (3), pegas pelo teste do modelo:
    1. a recebida vence a vista;
    2. o id negativo não conta como a que sai;
    3. a que sai vence a que falhou;
  - na regra da coluna (2):
    4. a de chamada com ícone;
    5. a de outra pessoa com a coluna;
  - na ligação (5):
    6. a linha própria sempre à mostra;
    7. a coluna não sai da largura máxima;
    8. todos os ícones à mostra;
    9. a chamada não chega à regra;
    10. a linha que mudou não é preenchida de novo (o WS 3 não troca o ícone);
  - no form (6):
    11. a coluna `right` em vez de `most_right` (encaixa depois das de cima);
    12. a vista em cinza;
    13. a recebida com o ✓;
    14. o ícone sem a folga de baixo;
    15. o erro em cinza;
    16. o relógio azul.
- **`ferramentas/verificar.ps1`:** passou inteiro (a formatação, o *clippy*, a produção sem `unwrap`, os testes e o `cargo deny`):
  - 716 testes passaram (eram 713: os três novos), nenhum falhou e 7 ignorados (as fotos e os de servidor de verdade);
  - os 3 avisos de adiado de sempre.

## Decisões
- **O visual fica no form.** Os cinco ícones estão no JSON, cada um com o desenho e a cor dele; o código só escolhe qual aparece. Sem `paint` próprio.
- **A otimista leva o relógio, e a que falhou, o erro** (o Kotlin; o web não mostra nada na otimista). O erro fica junto do "Não enviada" da 3.9.
- **A coluna é do tamanho do web** (14 + 4) e sai da largura máxima da bolha: a minha mais larga fica 18 mais estreita que a do outro, como no web.
- **Bots (S27):** num grupo com bot, o ✓✓ "recebida por todos" nunca chega (o bot não marca `recebida`). Não há contorno na tela: o status é o agregado do servidor. A lista de confirmação sem bots já está no modelo (`lista_de_confirmacao`, TODO 2.27) e entra na tela com a confirmação (Etapa 7).

## Pendências / próximos passos
- **O detalhe do status** (MSG-09, FC-513), ao parar o mouse no ícone, fica na 7.23 (P2). O ícone ainda não recebe o mouse (`hit_test` desligado).
- **Próximo:** a 3.12 (as respostas de postagem não prendem o contador).

# 2026-11-10 · 16 · Etapa 2.7: lista em tempo real

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-205; TODO 2.7; CON-13; S43. Iron: IR-35 (nova, P3)
- **Branch:** `iron`
- **Commits:** (preencher); as marcas do TODO no commit seguinte

## Contexto
É o sétimo item da Etapa 2. A lista da 2.6 já seguia o banco local, mas nada a atualizava depois da primeira carga. Faltavam três coisas:
- **o socket**: o `RealtimeClient` (1.14) existia, mas ninguém o ligava com a sessão;
- **a sincronização** (`SyncManager`, 1.15) não estava no núcleo: os eventos do socket não chegavam ao banco;
- **o contorno da S43** (doc 08): o servidor não avisa as outras conexões da própria conta (a leitura, o envio, o `PATCH` da conversa), e fixar, arquivar e sair da conversa não geram evento nenhum.

Referências:
- **Kotlin (`reescrita`):** `core/data` `ConversasRepositorio.kt` e `SyncManager.kt`; `sessao/CicloSessao.kt` (o `IniciadorSessao`) e a parte da sessão da `ConexaoTempoReal.kt`.
- **Web:** `stores/chat.ts` (o WS 40 relê a lista); o 61 só mexe nas atividades, no web e no Kotlin.
- **Contrato:** doc 01 §6 (o login do socket, os tipos 2, 3 e 40), doc 07 §3.2 (a `ConexaoTempoReal`), doc 08 S43.

## O que foi feito
- **`conversa-dados`:**
  - `ciclo.rs`, o ciclo da sessão, agora sempre ligado (antes só existia com o aparelho, para o `PATCH /dispositivo` da 2.3). A cada mudança da sessão:
    - **o socket**: liga com o token da sessão nova e desliga quando ela acaba. Outro token reabre a conexão, porque o servidor não aceita outro login na mesma conexão. Salvar de novo a mesma sessão não reabre;
    - **o usuário da sessão** (`Nucleo::usuario()`), que a sincronização e a presença usam;
    - **o `PATCH /dispositivo`**, como na 2.3, só quando o `main` dá o aparelho.
  - `recarga.rs` (novo), a `RecargaDaLista` (o contorno da S43), que faz o `GET /conversas` sem aviso na tela:
    - **ao focar a janela** (`Nucleo::janela_focada`), se a última recarga tem mais de 10 s. A hora fica marcada antes de a recarga sair: trocar de janela várias vezes seguidas não repete o pedido;
    - **a cada 2 min** com a janela à mostra (`Nucleo::definir_janela_visivel`, que começa à mostra; a bandeja, 2.19, a esconde). O computador suspenso não acumula recargas para a volta;
    - só com sessão, uma de cada vez. O erro só vai ao registro, e a lista de antes fica;
    - os tempos ficam no `ConfigDaRecarga` (`ConfigDoNucleo::recarga`), para os testes.
  - `nucleo.rs`:
    - com o banco, o núcleo monta e inicia o `SyncManager` (`Nucleo::sincronizacao()`), com os tempos do `ConfigDoNucleo::sincronizacao`;
    - a ressincronização a cada conexão traz a lista, e o WS 2 (as mensagens novas, com o *debounce*), o 3 (o status) e o 40 (a conversa atualizada) a trazem de novo. A lista segue o banco (2.6): quem não veio sai dela;
    - os eventos do sistema (1.18) passam a sincronização ao `reagir_ao_sistema`: o desbloqueio com o socket aberto ressincroniza.
  - `fim.rs`: o fim da sessão limpa também o que a sincronização guarda só na memória (a presença, as atividades, as chamadas pendentes).
- **`conversa-testes`:** o `sincronizacao_vazia`, as respostas vazias das seis rotas da ressincronização, para o despachante dos testes que não são dela. Sem ele, os pedidos da ressincronização tomariam as respostas da fila preparadas para outro pedido.
- **App:**
  - `forms/principal.json`: o `on_activate` do `frmPrincipal` (`form_activate`). O visual não mudou;
  - `forms/principal.rs`: o `form_activate` chama o `Nucleo::janela_focada`. O núcleo decide, longe da thread da tela;
  - "Gerar código" pela IDE (MCP `iron-sessao`), com o projeto fechado antes e depois; a junção `app/.iron/sdk` refeita para a `iron-conversa` e o `cargo fmt` depois.
- **Testes que já existiam:** `conversa-dados/tests/fim_da_sessao.rs`. O socket agora liga sozinho no login:
  - os testes conferem que o login do socket leva o token da sessão;
  - o despachante responde à ressincronização;
  - "nada vai ao servidor ao sair" passa a contar só as escritas (o login), porque a ressincronização faz leituras.
- **Doc 09:** a IR-35, o `Form` que não diz se a janela está minimizada (P3, com o contorno).

## Como foi verificado
- `crates/conversa-dados/tests/tempo_real_da_lista.rs` (novo), 4 testes, com o socket falso e o servidor falso:
  - **o socket segue a sessão:** sem sessão, fechado; o login abre com o token dele, e o usuário aparece; a mesma sessão salva de novo não reabre; outro token fecha a conexão antiga e abre outra; sair da conta desliga, e o socket não volta;
  - **a sessão guardada** liga o socket ao abrir. Com o banco, a ressincronização traz a lista, e o WS 40 a traz de novo: a conversa renomeada muda, e a que não veio sai. Sair da conta esvazia a lista;
  - **o foco:** sem sessão, nada; com ela, o foco traz a lista; dois focos seguidos não repetem o pedido; passado o mínimo, o foco traz a lista nova;
  - **a periódica:** sem sessão, nada; com ela, de tanto em tanto; com a janela escondida, para; à mostra de novo, volta.
- `app/rust/tests/lista_de_conversas.rs`, 1 teste novo sem janela: mostrar a janela não recarrega; o `on_activate` traz a lista nova (a conversa renomeada, as outras fora) sem o painel de estado; dois focos seguidos não pedem a lista outra vez.
- Os testes que já existiam no `conversa-dados` e no app passaram.
- Provocações (`provocar27.js` e `provocar27b.js` no rascunho da sessão), cada uma desfeita com a data nova. As 6 foram pegas:
  - o ciclo sem ligar o socket (2 testes);
  - o núcleo sem a sincronização;
  - o foco sem o tempo mínimo;
  - a periódica com a janela escondida;
  - a recarga sem conferir a sessão;
  - o `form_activate` sem chamar o núcleo.
- `ferramentas\verificar.ps1`: passou inteiro (a formatação, o *clippy*, a produção sem `unwrap`, os 504 testes e o `cargo deny`).

## Decisões
- **O socket é do ciclo da sessão**, sempre ligado, e não só com o aparelho. O fim da sessão (2.4) continua fechando o socket antes de tudo; o ciclo, ao ver a sessão sumir, fecha de novo, sem efeito.
- **A sincronização só existe com o banco.** Ela escreve no banco, e a lista o segue. Sem banco (os testes que não são dela, ou o banco que não abriu), o socket liga, mas os eventos não mudam a lista; o foco e a periódica continuam.
- **O WS 61 não recarrega a lista**: no web e no Kotlin, ele só mexe nas atividades. O desktop segue os dois.
- **O envio e a leitura** atualizam a lista quando existirem (Etapa 3): eles passam pelo banco, e a lista o segue.
- **O digitando e o gravando** chegam com os WS 4 e 5 na 3.17 (FC-312), e não na 2.7, como o registro `2026-11-10-15` dizia. A tela já os mostra (`definir_sinais`).
- **A faixa "Conexão em tempo real indisponível"**, a atualização a cada 8 s sem o socket e a regra D14 (fechar o socket ao bloquear e ao suspender) são da 2.17.
- **Minimizada, a recarga periódica continua** (IR-35): o Iron não diz quando a janela minimiza. Custa um `GET /conversas` a cada 2 min.
- **Ao abrir com a sessão guardada, a lista vem até três vezes**: a carga da tela, a ressincronização da conexão e, se a janela ganhar o foco depois, o foco. São leituras pequenas, e juntá-las pediria ligar a tela, a sincronização e a recarga, sem ganho que se veja.

## Pendências / próximos passos
- ⚠️👤 **As conferências com o servidor de desenvolvimento**, que mandam mensagem a outra conta de teste:
  - mensagem e leitura feitas no web aparecem na lista do desktop em até 2 s, com o socket aberto;
  - fixar no web aparece no desktop ao focar a janela.
- IR-35 (P3): parar a recarga periódica com a janela minimizada, quando o Iron disser.
- 2.17: a faixa sem tempo real, a atualização de 8 s e a D14. 2.19: a bandeja chama o `definir_janela_visivel(false)`.

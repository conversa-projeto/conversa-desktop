# 2026-11-15 · 29 · Etapa 5.8: o protocolo `conversa://`

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (o contorno da IR-17 em uso, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 5.8 (e a nota na 5.1); FC-617; CON-12; DSK-28; IR-17 (o contorno); IR-16 (a instância única da 1.17); FC-958 (os argumentos validados, Q.2)
- **Branch:** `lote/2026-11-15-r4-b`
- **Commits:** `5c3716b` (o código, o registro, o índice e o doc 09); o seguinte marca o `TODO.md` e preenche este campo

## Contexto
O DSK-28 pede o link `conversa://conversa/<id>?mensagem=<id>` abrindo a conversa no desktop, com o app aberto ou fechado (o CON-12 do web é o `abrirConversaPorId` do `App.vue`, que o clique na notificação e as Atividades usam). O Aylis não registra o protocolo (a IR-17); o contorno do doc 09 §2 é a chave em `HKCU\Software\Classes` pelo app. A instância única da 1.17 já repassava os argumentos da segunda instância à primeira (o `WM_COPYDATA`, IR-16), e a 5.7 passou a lê-los (`ArgumentosDoApp`).

O link vem de fora (uma página, um e-mail, outro programa): o pedido do lote quer **só ids numéricos**, nada aberto por entrada ruim e nada dela no registro.

## O que foi feito
- **`crates/conversa-sistema/src/protocolo.rs` (novo):**
  - `ler_link(texto)`: `NaoE` (não começa com `conversa:`), `Recusado` ou `Link(LinkDoConversa { conversa_id, mensagem_id })`. Só o formato exato: o esquema e o lugar `conversa` sem diferenciar maiúsculas (como os esquemas e os nomes de lugar), o `//`, um id e o `?mensagem=<id>` opcional. Cada id só com dígitos ASCII (o `parse` do Rust aceitaria o `+`), sem zero na frente (o `0` também fica de fora) e dentro do `i64` (o vazio e o enorme, o `parse` recusa). O resto é recusado: o `..`, as barras, o `%2F` (nada é decodificado), o parâmetro a mais ou outro, o `#`, o texto depois do id;
  - a chave do Windows: `registrar(chaves, exe)` grava o "(Padrão)" `URL:Conversa`, o `URL Protocol` vazio, o `DefaultIcon` (`"<exe>",0`) e, por último, o `shell\open\command` (`"<exe>" "%1"`: o link chega inteiro, como um argumento só); `situacao(chaves, exe, existe)` diz `Ausente`, `DesteExecutavel`, `DeOutroExecutavel` ou `Quebrado`; `registrar_se_preciso` grava só no `Ausente` e no `Quebrado`.
- **`crates/conversa-sistema/src/argumentos.rs`:** o `ArgumentosDoApp` ganhou o `link` (só quando há **um** link bom e nenhum recusado) e os `recusados` (os links fora do formato, e os dois links juntos); com um link (bom ou recusado), o `--minimizado` não vale.
- **`crates/conversa-sistema/src/iniciar_com_o_windows.rs`:** o `caminho_que_serve` e o `mesmo_comando` (o comando do protocolo usa os mesmos). **`lib.rs`:** o `pub mod protocolo` no fim e a linha na lista.
- **`app/rust/src/telas/principal/links.rs` (novo):** o link abre a conversa ao lado da lista, na seção Chat (o `chat::ligacao::abrir` da 3.13, o mesmo do clique na linha), **só se ela está na lista da conta** (a arquivada também). Antes de a lista da sessão carregar, o link fica guardado (um, o mais novo) e abre quando ela chega (`ao_carregar`, pela ponte do `seguir_a_sessao`). O `mensagem_id` é do FC-505 (Etapa 7).
- **`app/rust/src/telas/principal/inicio.rs`:** no começo, o link fica guardado e o recusado só se conta no registro; o `trazer_a_janela` diz não ao link recusado.
- **`app/rust/src/telas/principal/ligacao.rs`:** o `abrir_de_novo` lê o link: o bom traz a janela e abre a conversa (o `links::pedir`), o recusado não faz nada; no registro, só quantos argumentos, se há link e quantos recusados. O `seguir_a_sessao` segue a lista carregada para o link guardado. **`mod.rs`:** o `pub mod links`.
- **`app/rust/src/main.rs`:** o `registrar_o_protocolo`, num `spawn_blocking` do runtime (o registro do Windows é disco), antes do Aylis; a instância de teste (o `CONVERSA_INSTANCIA` do build de desenvolvimento) não mexe na chave. No registro do app, só a situação (o caminho do executável tem o nome do usuário).

## Como foi verificado
- **`crates/conversa-sistema` (10 novos, sem escrever no registro do Windows):**
  - *o link bom dá a conversa e a mensagem* (com e sem o `?mensagem=`, em maiúsculas, o `i64::MAX`);
  - *as entradas ruins são recusadas*: 51, com as do pedido (o id vazio, negativo, com letras, enorme, o `..`, o `%2F`, o lugar errado, o parâmetro a mais, o texto depois do id) e as vizinhas (o `0`, o `+12`, o `012`, os dígitos que não são ASCII, o `0x1F`, o `1e3`, o `\0`, o `\n`, o `#`, o `;`, a barra a mais, o `?` vazio ou repetido, o `MENSAGEM=`, o `%3D`, um id de 5000 dígitos);
  - *outro esquema não é link do Conversa* (`http`, `https`, `file`, `conversas:`, `javascript:`, o espaço antes);
  - *o executável do comando gravado* (com e sem aspas);
  - *o registro tem o protocolo, o ícone e o comando com o link entre aspas*, só na chave do Conversa;
  - *só registra quando falta ou está quebrado*: ausente grava; o deste executável não grava de novo (com o registro recusando, nada falha); o de outro executável que existe fica; o de um que não existe é trocado; sem o `URL Protocol` conta como ausente; o caminho em minúsculas é o mesmo;
  - *o caminho que não serve não vai ao registro* e *a recusa do registro volta como erro*;
  - `argumentos.rs`: *um link bom abre e tira o `--minimizado`*; *com um recusado ou dois links, nada abre*.
- **`app/rust/tests/protocolo_conversa.rs` (novo, 4, sem janela):**
  - *o link de outra instância traz a janela e abre a conversa*: com a janela na bandeja e outra seção, o link da direta pede o `Show`, volta ao Chat e abre a 42; o do grupo e o da arquivada (em maiúsculas) trocam a conversa; o de uma conversa fora da lista traz a janela e não abre nada nem troca a seção;
  - *o link do começo espera a lista da sessão*: com a lista do servidor falso demorando 600 ms e o `--minimizado` junto, a janela abre, nada abre antes da lista, e o grupo abre quando ela chega;
  - *os links ruins de outra instância não abrem nada*: as 19 entradas ruins, os dois links juntos, o bom com o ruim e o ruim com o `--minimizado`: nenhum pedido à janela (ela fica na bandeja), a seção e a conversa ficam; o de outro esquema é abrir o Conversa de novo (a janela vem, nada abre);
  - *os links ruins do começo não abrem nada*: a janela abre como sempre, a lista carrega e nenhuma conversa abre.
- **`app/rust/tests/protocolo_registro.rs` (novo, 1, num binário só dele):** com o registro de **todas** as threads capturado sem a redação, os links com uma "sentinela" (no parâmetro, no id, depois do id, no `..`, no `%2F`, no lugar, no outro esquema) e os ids dos links bons (o da conversa fora da lista e as mensagens) não aparecem em linha nenhuma, no começo e repassados; a captura vê a recusa e o link fora da lista (só as contagens).
- Os vizinhos: `iniciar_com_o_windows` (3), `bandeja` (3) e `base_da_janela` (7) continuam verdes.
- **A bateria:** `cargo fmt`, os dois `clippy` (`--all-targets -D warnings` e o de produção sem `unwrap`/`expect`/`panic`) do `conversa-sistema` e do `conversa`, e os testes: verdes.
- **Provocações: 15 de 15 pegas** (`provocar-lote.ps1`, cada uma desfeita e conferida): o esquema com a caixa; o `//` trocado por "quantas barras houver"; o lugar sem conferência; os ids sem a conferência dos dígitos (o `+12`) e sem a do zero na frente; o `?mensagem=` ignorado; o registro só no ausente (sem o quebrado); o `%1` sem aspas; os dois links aceitos; o `--minimizado` com o link; o recusado trazendo a janela; a conversa fora da lista aberta; o link de outra instância sempre guardado (nunca abre com a lista já carregada); o `seguir_a_sessao` sem a lista carregada (o link do começo nunca abre); os argumentos crus no registro do `abrir_de_novo` (o `protocolo_registro` pega a sentinela).
- **Duas guardas tiradas antes das provocações:** o limite do tamanho do link e o `id > 0` não mudavam resultado nenhum (o `parse` recusa o enorme e o vazio, e o zero na frente já tira o `0`): nenhuma provocação os pegaria.
- **Sem foto:** nada muda no desenho.
- 👤 **O Teste da linha** (`start conversa://conversa/12?mensagem=345` com o app aberto e com ele fechado) é do responsável: chama o shell de verdade e grava a chave no registro do Windows (o app grava ao abrir).

## Decisões
- **Só o formato exato, sem decodificar nada:** o `%2F` e qualquer `%` ficam de fora (um id é só dígitos), e o link não passa por um *parser* de URL (que aceitaria e normalizaria demais). O esquema e o lugar sem diferenciar maiúsculas, como pede a RFC 3986.
- **O link recusado não faz nada** (nem a janela vem): não é o pedido de abrir o Conversa, é um link quebrado ou forjado. No começo do app a janela abre como sempre (o app foi aberto).
- **Um link só:** dois links, ou um bom com um recusado, não abrem nenhum (qual seria?).
- **O link vale mais que o `--minimizado`:** quem clicou num link quer ver o app.
- **Só abre a conversa da lista da conta:** o id vem de fora; o servidor recusaria a de outra pessoa, mas o chat abriria vazio, com erro. A conversa fora da lista traz a janela (o pedido é bom) e não abre nada. O web abre qualquer id (`selecionarConversa`), mas lá o id vem da própria página.
- **O link do começo espera a lista da sessão** (a primeira carga, com ou sem sucesso: a cópia local conta); sem sessão, espera o login. Um só fica guardado, o mais novo.
- **A chave só é gravada quando falta ou está quebrada** (a opção B): o app não toma o protocolo de outro executável que existe (a instalação do instalador, Etapa 9, ou outra cópia); o build de desenvolvimento grava o dele quando não há outro. A instância de teste não mexe.
- **Os ids do link não vão ao registro do app:** só se há link, quantos recusados e se veio com mensagem.

## Pendências / próximos passos
- **5.8 Teste 👤:** o `start conversa://conversa/12?mensagem=345` com o app aberto e com ele fechado (abre a conversa; a mensagem é do FC-505).
- **FC-505 (Etapa 7):** o salto à mensagem do `?mensagem=` (a linha "Ligar o `?mensagem=` da 3.13 e do `conversa://`").
- **Etapa 9:** a mesma chave no instalador (FC-909); com ela, o app deixa a do instalador como está.
- **IR-17:** com o registro do protocolo no Aylis (e a entrega pela instância única), o app troca o `conversa-sistema` por ele.
- **5.11:** a linha de segurança (FC-958, Q.2) cita os argumentos do `conversa://` validados: os testes acima são a evidência.
- **Para quem junta as branches:** o `conversa-sistema` ganhou o `pub mod protocolo` no fim do `lib.rs` (depois dos três da 5.7); o `main.rs` ganhou o `registrar_o_protocolo` (depois do `ouvir_o_sistema`); o `principal/ligacao.rs` mudou o `abrir_de_novo` e ganhou uma assinatura no `seguir_a_sessao`; o `principal/mod.rs` ganhou o `pub mod links`.

# 2026-11-10 · 05 · Etapa 1.16: nenhuma E/S na thread da tela

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.16; FC-114; DSK-29; doc 07 D7, §3.8 e o critério 3 do §8
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O FMX esperava a rede na thread da tela (FMX #24): com o servidor lento, a janela congelava. A nova base nasceu com a regra (doc 07 D7): rede e disco no runtime do `tokio`, a volta à tela só pelo `Poster::post_to`, e nenhum handler espera rede. A 1.16 confere a regra, põe a checagem de `unwrap`/`expect` no script de verificação e prova com um servidor que não responde.

## O que foi feito
- **A conferência do app** (`app/rust/src`):
  - os handlers só chamam o ViewModel;
  - o "Testar conexão" e o "Salvar" do assistente rodam no `rt.spawn`, e a gravação das preferências roda no `spawn_blocking`;
  - a leitura do registro (o `frmExemplo`) também roda no `spawn_blocking`;
  - o registro grava numa thread só dele.

  O único disco da thread principal é o do começo, antes de o Iron abrir a janela: a pasta do registro, as preferências (o servidor salvo) e, no desenvolvimento, os forms lidos da pasta do projeto. Nada foi mudado.
- **`ferramentas/verificar.ps1`:** um passo novo, "Produção sem unwrap, expect nem panic". É o *clippy* só nas bibliotecas e nos executáveis (os testes ficam de fora sozinhos), com `-D clippy::unwrap_used`, `expect_used`, `panic`, `todo` e `unimplemented`. Ele achou:
  - os dois `expect` dos padrões constantes do `Sigilo` (`conversa-registro/src/sigilo.rs`), invariantes já comentadas. Ganharam o `#[allow(clippy::expect_used, reason = "invariante: …")]`, o jeito de marcar daqui em diante;
  - o `conversa-testes`, que é código de teste (o pânico é a falha do teste). Ele entra no *build* de produção porque a ferramenta `capturar-fixtures` depende dele, e ganhou um `#![allow(…)]` no crate, com o motivo.
- **`conversa-testes/src/servidor_lento.rs` (novo):** o `ServidorLento`. Ele aceita a conexão, lê e não responde nada por `DEMORA_DO_SERVIDOR_LENTO` (30 s), nem o *handshake* do TLS. Serve para `http` e para `https`, e conta as conexões, para o teste saber que o pedido está mesmo esperando. Tem um teste.
- **`app/rust/tests/servidor_lento.rs` (novo, 2 testes sem janela):** o assistente testando `127.0.0.1:<porta do servidor lento>` (vira `https`).
  - O clique volta em menos de 200 ms, e a tela mostra "Testando..." com o campo e os botões desligados.
  - Com o pedido parado na rede, 20 vezes: uma tarefa do tokio posta um pedido à tela, que precisa rodar em até 200 ms, e cada volta do laço da tela precisa ser curta. Depois o prazo do teste (10 s) vence, e aparece "O servidor não respondeu a tempo." com os botões de volta.
  - Fechar no meio (o Esc) fecha na hora, e a resposta que chega depois vai para um form que não existe mais, sem quebrar nada.
- **`app/rust/Cargo.toml`:** o `conversa-testes` nas dependências de teste (as regras de dependência deixam).
- **`CLAUDE.md`:** o passo novo do `verificar.ps1` e como marcar uma invariante.

## Como foi verificado
- Os testes novos passam: o maior atraso de um pedido postado com a rede esperando foi de 5,6 ms, que é o intervalo do próprio laço do teste.
- **Provocados:**
  - o "Testar conexão" com `block_on` no lugar do `spawn` (o handler esperando a rede): o teste falhou com "o clique esperou a rede: 10.0057863s";
  - um `unwrap()` posto no `no_banco.rs`: o passo de produção recusou ("used `unwrap()` on a `Result` value").

  Restaurados da cópia com data nova, e o *hash* conferido igual ao original.
- `ferramentas/verificar.ps1`: "Tudo certo" (57 s, com o passo novo). `cargo test --workspace`: 363 passaram, 5 ignorados.

## Decisões
- **A checagem de `unwrap`/`expect` é do *clippy*, não de *grep*:** o *grep* não separa o código de teste do de produção, nem a invariante marcada. O *clippy* só nos alvos de produção deixa os testes de fora sem configuração, e o `allow` com `reason` documenta a invariante onde ela está.
- **O servidor lento é TCP puro, sem resposta, em vez de um atraso no `ServidorHttpFalso`:** o app só testa `https` (a validação de certificado nunca é desligada), e o servidor falso é `http`. Um servidor que não completa o *handshake* prende o pedido do app de verdade, pelo TLS de verdade.
- **O disco do começo fica na thread principal:** são arquivos pequenos (as preferências, a pasta do registro), lidos uma vez antes de a janela existir. Não há tela para congelar ainda.

## Pendências / próximos passos
- **A conferência à mão (👤, TODO 1.16):** alguém abre o app e, no assistente, digita um endereço que não responde, como `10.255.255.1` (não roteável: o pedido fica esperando até o prazo de 10 s). Clica em "Testar conexão" e, enquanto aparece "Testando...", arrasta a janela, muda o tamanho e clica nela. A janela deve acompanhar sem travar.
- A mesma regra vale para cada tela nova: o teste de tela de cada etapa usa o `ServidorLento` quando a tela tem rede (login na Etapa 2, por exemplo).

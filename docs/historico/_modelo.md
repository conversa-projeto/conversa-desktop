# AAAA-MM-DD · NN · Título curto da alteração

- **Fluxo:** (um dos fluxos do `indice.md`)
- **Tipo:** código | documentação | configuração | build | decisão | correção
- **Itens:** FC-xxx / seções do `TODO.md` / IDs de funcionalidade (ex.: MSG-07, DSK-03) / pendências do Iron (IR-nn) e do servidor (Sn)
- **Branch:** (ex.: `iron`; no Iron, `iron-conversa`)
- **Commits:** `abc1234` (preencher depois do commit, se for o caso)

## Contexto
Por que a alteração foi feita (pedido, bug, mudança no servidor/web…).

## O que foi feito
- Lista objetiva do que mudou, com arquivos (`crates/conversa-rede/src/realtime.rs`, `app/forms/chat.json`…).

## Como foi verificado
- `cargo test --workspace`, `cargo clippy … -D warnings`, `cargo fmt --check`, testes de tela sem janela, teste manual (contra o servidor de desenvolvimento, com o outro lado no web), `IRON_SNAPSHOT`/prints. Mudança no Iron: a bateria "antes do commit" do Iron (doc 09 §1).

## Decisões
- Escolhas feitas e o motivo (se for estrutural, criar também um ADR em `docs/adr/`).

## Pendências / próximos passos
- O que ficou para depois.

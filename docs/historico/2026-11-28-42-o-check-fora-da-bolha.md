# 2026-11-28 · 42 · O ✓ da mensagem enviada volta às cores de antes

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** correção
- **Branch:** `iron`
- **Commits:** o deste registro

## Contexto
No registro `2026-11-28-01` a hora e o ✓ da bolha enviada ganharam cores claras (`texto_bolha_propria` e `/65`), para aparecerem sobre o azul. O fechamento (`2026-11-28-40`) viu que a coluna do ✓ (`lytStatusPropria`) fica **ao lado** da bolha, sobre o fundo do chat, como no web: em branco, ela sumia no tema claro.

## O que foi feito
- `app/forms/chat/chat.json`: os quatro ícones do ✓ (`icoEnviando`, `icoEnviada`, `icoEntregue`, `icoLida`) de volta a `status_entregue` (cinza) e `status_lida` (azul). A hora dentro da bolha, a do emoji e da figurinha (pastilha azul), a da oculta e a da chamada continuam com `hora_bolha_propria`.
- `app/Conversa.aylisproj`: saem os nomes `status_entregue_propria` e `status_lida_propria`, sem uso.
- `app/rust/tests/status_no_chat.rs`: o teste volta às cores do ✓.

## Como foi verificado
- `cargo test -p conversa --test status_no_chat`: passa.

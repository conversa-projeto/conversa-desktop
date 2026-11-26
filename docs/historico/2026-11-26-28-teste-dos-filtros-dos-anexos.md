# 2026-11-26 · 28 · O teste dos filtros dos anexos que falhava às vezes

- **Fluxo:** Qualidade, segurança e publicação; cita "Atividades, pesquisa, perfil e configurações (etapa 8)" (a 8.26, registro `2026-11-26-26`)
- **Tipo:** teste | correção
- **Itens:** `TODO.md` 8.26 (o teste dela)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`)
- **Commits:** o deste registro

## Contexto
Na bateria da junção da w18 (registro `2026-11-26-27`), o `os_filtros_pedem_de_novo_e_as_imagens_ficam_em_grade` (`app/rust/tests/anexos_das_conversas.rs`, da w20) falhou, e sozinho falhava mais ou menos uma vez em três.

## O que foi feito
- O teste clica em "Enviados" e logo em "Imagens": são dois pedidos ao servidor ao mesmo tempo, que chegam ao servidor falso em qualquer ordem. A tela mostra o resultado do último clique (a foto na grade, que o teste já espera), mas o teste exigia que o último pedido registrado fosse o das imagens enviadas. Agora ele confere que esse pedido foi feito (está entre os registrados), sem depender da ordem de chegada. O código do app não mudou.

## Como foi verificado
- O teste passou seis vezes seguidas sozinho; o clippy com `-D warnings` e o `cargo fmt --check` limpos.

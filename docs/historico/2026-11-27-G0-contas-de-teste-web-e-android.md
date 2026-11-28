# 2026-11-27 · G0 · As contas de teste do web e do Android no servidor de desenvolvimento

- **Fluxo:** Repositório e build
- **Tipo:** configuração
- **Itens:** —
- **Branch:** `iron`
- **Commits:** o deste registro

## Contexto
O responsável pediu o web no ar e três usuários para testar à mão: um no Windows, um no web e um no Android.

## O que foi feito
- O web de desenvolvimento no ar em `https://localhost`: o contêiner `dev` subido (`docker compose -f .devcontainer\docker-compose.yml up -d`, no `../conversa`) e o Vite iniciado, como no `bin\iniciar-desenvolvimento.bat` (as dependências já estavam instaladas; nada baixado).
- As contas `teste.web` (id 3) e `teste.android` (id 4), pelo cadastro (`PUT /api/usuario`), com senhas geradas ao acaso, na tabela do `docs/desenvolvimento/servidor-de-dev.md`. A do Windows é a `teste.windows.a`.

## Como foi verificado
- `https://localhost` responde 200; o `POST /api/login` das duas contas novas responde 200.

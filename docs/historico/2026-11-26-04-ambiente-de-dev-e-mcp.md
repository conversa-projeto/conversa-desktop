# 2026-11-26 · 04 · O servidor de desenvolvimento nesta máquina e o MCP do Aylis

- **Fluxo:** Repositório e build
- **Tipo:** configuração | documentação
- **Itens:** `docs/desenvolvimento/servidor-de-dev.md` §2 e §3
- **Branch:** `iron`
- **Commits:** o deste registro (campo preenchido no commit seguinte)

## Contexto
Na máquina nova (registro `2026-11-26-01`), o Docker estava ligado, mas sem nenhum container nem volume do Conversa, sem o certificado e sem a CA do mkcert. O responsável pediu "Sim, preparar tudo": a CA no usuário, os containers e as contas de teste do desktop pelo cadastro. Pediu também para "utilizar o MCP do Aylis corretamente".

## O que foi feito
- **Certificado:** os passos do `../conversa/bin/setup-cert.bat`, um a um (o script pede o IP e para nas pausas): o `mkcert.exe` v1.4.4 da release oficial (SHA-256 `d2660b50…631398`, o publicado), o `mkcert -install` (a CA nas raízes confiáveis do usuário, confirmada pelo responsável no aviso do Windows) e o certificado de `localhost`, `127.0.0.1` e `192.168.2.5` em `../conversa/bin/cert/` (fora do Git, pelo `.gitignore` de lá), válido até 26/02/2029.
- **Containers:** `docker compose up -d --build` (o `bin/desenvolvimento.bat`): `nginx`, `api`, `postgres`, `garage`, `qdrant`, `mediamtx`, `coturn`. Depois os passos do `bin/iniciar-desenvolvimento.bat`: o container `dev`, o `bun install` do `conversa` e do `conversa-web` e o Vite.
- **Contas de teste:** `teste.windows.a` e `teste.windows.b` pelo `PUT /api/usuario` (o cadastro estava aberto), com senhas geradas ao acaso e anotadas na §3 do `servidor-de-dev.md` (o banco é novo: as `teste.android.*` não existem nesta máquina).
- **MCP do Aylis:** o `.mcp.json` deste repositório (o servidor `aylis`, `aylis-tool mcp` pelo `PATH`), a pedido do responsável. Nesta sessão, quem ligou o MCP foi o registro no escopo do usuário (`~/.claude.json`, o `claude mcp add --scope user aylis -- …\aylis-tool mcp` da documentação do Aylis); o `.mcp.json` vale quando o Claude Code abre o `conversa-desktop` como raiz. O projeto foi aberto pela ponte (`open_project`) numa IDE nova, sem mexer na IDE do Tabernáculo de outra sessão.

## Como foi verificado
- `curl --ssl-no-revoke https://localhost/api/usuario/permissoes` → 401 `{"error":"Token não informado"}`, com a cadeia validada (sem `-k`).
- `https://localhost/` → 200 (o web pelo Vite).
- `GET /api/cadastro` → `{"aberto":true}`; as duas contas criadas (ids 1 e 2) e o `POST /api/login` de cada uma devolve o token.
- `mcp__aylis__open_project` e `check` do `app/Conversa.aylisproj` pela IDE (registro `2026-11-26-02`).

## Decisões
- O `.mcp.json` chama o `aylis-tool` pelo `PATH` (a instalação põe a pasta nele), sem o caminho desta máquina.
- As senhas das contas de teste ficam no doc de desenvolvimento, como as do Android ficam no doc do emulador: só valem no servidor local.

## Pendências / próximos passos
- A IDE instalada é a 0.12.0 pura: o designer não abre os forms com as propriedades das IRs. Para mexer neles pela IDE, a IDE compilada da `aylis-conversa`.

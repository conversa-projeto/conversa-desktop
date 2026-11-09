# 2026-11-09 · 15 · Etapa 1.3: o script de verificação e como um agente vê a janela

- **Fluxo:** Qualidade, segurança e publicação (cita também: Fundação, etapa 1)
- **Tipo:** build
- **Itens:** `TODO.md` 1.3; FC-102; doc 07 D20
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
A 1.3 junta num comando só as quatro conferências do `CLAUDE.md` ("Build e testes"), para rodar antes de cada commit e, depois, no CI.

## O que foi feito
- `ferramentas/verificar.ps1` (UTF-8 com BOM e CRLF, como os outros `.ps1`):
  - roda `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `cargo deny check`;
  - segue até o fim mesmo depois de uma falha, para mostrar tudo o que falhou; `-Parar` para no primeiro erro;
  - sai com 1 se algum passo falhou e mostra o tempo de cada um;
  - não começa com menos de 1 GB livre e avisa abaixo de 10 GB (regra do disco).
- `CLAUDE.md`, "Build e testes": a linha do script.
- `TODO.md`: na 1.3, o script, o registro de como ver a janela e o teste marcados; os hashes da 1.2 (`b9fb252`).
- Registros `2026-11-09-13` e `-14`: o campo "Commits" preenchido.

## Como um agente vê a janela nos testes manuais
- **Imagem:** a captura do `IRON_SNAPSHOT` no build `dev`. O `ui_snapshot` do `McpServer` é a IR-28, adiada (registro `2026-11-09-14`).
- **A tela do app rodando:** com a IDE do Iron aberta pelo MCP `iron-sessao`, o `app_command` com `{"cmd": "tree"}` lê os componentes, e `{"cmd": "click", …}` age neles.
- **Por que o `iron-sessao`:** o servidor `iron` do Claude Desktop é uma ponte só para todas as conversas e já trocou o projeto da IDE de outra sessão. O `iron-sessao` é registrado no Claude Code só para este projeto e abre uma IDE por conversa.

## Como foi verificado
- **Limpo:** os quatro passos ok, saída 0 (6 s com o `target/` pronto).
- **Teste falhando**, provocado no `conversa-modelo` (`assert_eq!(1 + 1, 3)`): o passo de testes falhou (código 101), e o script saiu com 1.
- **Variável sem uso**, provocada no mesmo arquivo:
  - o *clippy* falhou, e o script saiu com 1;
  - o passo de testes passou só com o aviso, o que mostra que o *clippy* é quem pega esse caso.
- As duas provocações foram desfeitas com `git checkout --` do arquivo; `git status` limpo e os testes do `conversa-modelo` passando.

## Decisões
- O nome fica `verificar.ps1`: o TODO deixava "nome a decidir".
- O CI no GitHub Actions continua ⛔: precisa da `iron-conversa` acessível ao CI (FC-003; doc 06 "Dúvidas" 13).

## Pendências / próximos passos
- 1.4: o `conversa-registro`.

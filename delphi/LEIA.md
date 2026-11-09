# `delphi/` — a nova base Delphi, congelada

Este é o código da **nova base Delphi 12 / FireMonkey** escrita em outubro de 2026 (auditoria `docs/auditoria-2026-10/`). Ela foi substituída pela base **Rust + Iron** ([ADR 0003](../docs/adr/0003-rust-iron.md)) e fica aqui **só para consulta**: ver como algo de Windows foi resolvido.

- **Não entra no build** do projeto e **nenhum código daqui entra na base nova**.
- **Não corrigir nem evoluir.** O estado original está na tag `delphi-nova-base-final` (`b1f5283`) e na branch `nova-base` do remoto `fmx` (`conversa-windows-fmx`).
- Movido com `git mv` em 2026-11-09 (registro `docs/historico/2026-11-09-03-delphi-congelado.md`); o `git log --follow` mostra a história de cada arquivo.

## O que tem aqui

| Pasta | Conteúdo |
|---|---|
| `app/` | o projeto `Conversa.dproj`/`.dpr` |
| `core/` | contrato (JSON, mapeadores), domínio, eventos, infraestrutura (HTTP, log, Windows) |
| `ui/` | a tela principal, textos e cores |
| `testes/` | os testes DUnitX (`ConversaTestes.dproj`) |
| `build/` | `compilar.cmd` e `testar.cmd` |
| `ferramentas/verificar-uses/` | o conferidor de `uses` em Node |

Ficaram fora daqui: o app de abril em `../legado/` (branch `legado/abril-2026`, tag `legado-v1-final`), as *fixtures* em `../testes/fixtures/` (o Rust usa), o `../ferramentas/prototipo-ws/` e os *stashes* em `../docs/legado/stashes/`.

## Se precisar compilar

Os caminhos relativos foram mantidos (as pastas mudaram juntas). Rode **de dentro de `delphi/`**:

- `build\compilar.cmd [Debug|Release]` e `build\testar.cmd` (exigem Delphi 12 com compilação por linha de comando; na edição Community, só pelo IDE: `docs/desenvolvimento/servidor-de-dev.md` §6.2). A saída vai para `delphi/bin/`.
- `node ferramentas/verificar-uses/verificar.mjs`.
- Os testes acham as *fixtures* subindo as pastas a partir do `.exe` até achar `testes\fixtures` (a da raiz do repositório).

Os documentos de outubro e da auditoria de novembro citam esses arquivos pelos caminhos antigos (`core/…`, `app/…`, `ui/…`, `testes/*.pas`, `build/…`): eles estão aqui, com `delphi/` na frente.

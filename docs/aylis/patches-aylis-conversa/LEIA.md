# Os commits da `aylis-conversa` em patches

A worktree `aylis-conversa` do Aylis (`C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa`, branch `aylis-conversa`) não sai desta máquina pelo Git do Aylis (o push no `e-rust/aylis` é do autor do Aylis). Para o desenvolvedor do Aylis receber o trabalho e para ele não se perder, os commits vão aqui, gerados com `git format-patch e231c750..c11f0253` em 2026-11-30.

- **Base:** `e231c750` ("A Landing regenerada pelo publish da 0.12.0", 2026-11-25), a `main` do Aylis em 0.12.0.
- **Ponta:** `c11f0253`, da branch `aylis-conversa`.
- **São 8 patches, em ordem.** Os dois commits de junção da branch ("Junta a IR-03…" e "Junta a IR-06…") não viram patch: o conteúdo deles já está nos commits que eles juntaram.

| # | Patch | IR |
|---|---|---|
| 1 | `0001-…VirtualList-ancorada-no-fim…` | IR-01, IR-02 |
| 2 | `0002-…Markdown-como-texto-da-bolha…` | IR-03 |
| 3 | `0003-A-lista-do-chat-medindo-cada-bolha…` | IR-02 + IR-03 (teste) |
| 4 | `0004-…Memo-como-campo-de-mensagem…` | IR-06 |
| 5 | `0005-…rótulos-o-catálogo-e-a-documentação…` | IR-01, IR-02, IR-03, IR-06 |
| 6 | `0006-…objetos-no-meio-do-texto-do-Memo…` | IR-30 |
| 7 | `0007-…teste-do-cursor-na-ponta-do-objeto…` | IR-30 |
| 8 | `0008-…blocos-de-código-Mermaid-cores…` | IR-86, IR-87, IR-10, IR-142, IR-143 |

**Para aplicar** (num clone do Aylis):
```
git switch -c aylis-conversa e231c750
git am caminho/para/patches-aylis-conversa/*.patch
```
Sobre a `main` de hoje, ver a seção da junção em [`../alteracoes-na-aylis-conversa.md`](../alteracoes-na-aylis-conversa.md), que lista os conflitos possíveis.

O detalhe de cada alteração (arquivo por arquivo, API, compatibilidade, testes) está em [`../alteracoes-na-aylis-conversa.md`](../alteracoes-na-aylis-conversa.md).

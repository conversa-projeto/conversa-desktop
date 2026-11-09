# Conversa — cliente desktop (Rust + Iron)

Cliente desktop do **Conversa**, um serviço de mensagens instantâneas aberto: conversas diretas e em grupo, anexos, chamadas de áudio e vídeo, notificações e integração com o sistema (bandeja, barra de tarefas, iniciar com o sistema). Fala com o servidor [`conversa`](https://github.com/conversa-projeto/conversa) (Bun + Elysia) e busca paridade com o cliente web [`conversa-web`](https://github.com/conversa-projeto/conversa-web), que é a referência de comportamento.

> ⚠️ Este repositório é só o cliente. Ele precisa de um servidor Conversa.

## Estado atual: nova base em Rust + Iron (branch `iron`)

- **Outubro de 2026:** uma auditoria concluiu que o app de abril (Delphi FMX, escrito para o antigo servidor Delphi) não funciona mais com o servidor atual, e começou uma nova base Delphi ([ADR 0001](docs/adr/0001-nova-base.md)).
- **Novembro de 2026:** a base passou a ser **Rust**, com a interface no framework **Iron**, **Windows primeiro** (Linux e macOS depois, pelo mesmo código). A arquitetura segue a do app Android em Kotlin; o comportamento segue o web e o Kotlin ([ADR 0003](docs/adr/0003-rust-iron.md)). Todo o Delphi fica congelado, só para consulta.

Links:
- **Comece por:** [`docs/auditoria-2026-11/00-LEIAME.md`](docs/auditoria-2026-11/00-LEIAME.md)
- **O que fazer, passo a passo:** [`TODO.md`](TODO.md)
- **O que já foi feito:** [`docs/historico/indice.md`](docs/historico/indice.md)
- **Contrato do servidor (fonte da verdade):** [`docs/auditoria-2026-11/01-contrato-servidor-atual.md`](docs/auditoria-2026-11/01-contrato-servidor-atual.md)
- **Arquitetura:** [`docs/auditoria-2026-11/07-plano-nova-base.md`](docs/auditoria-2026-11/07-plano-nova-base.md)
- **Regras para quem trabalha no repositório (pessoas e agentes de IA):** [`CLAUDE.md`](CLAUDE.md)
- **Delphi (congelado):** a nova base Delphi em [`delphi/`](delphi/LEIA.md) (tag `delphi-nova-base-final`); o app de abril em `legado/`, na branch `legado/abril-2026` e na tag `legado-v1-final`. **Não distribuir o app de abril a novos usuários.**

## Como compilar

> O código Rust nasce na Etapa 0 do [`TODO.md`](TODO.md). Até lá, este repositório tem só a documentação e o Delphi congelado (`delphi/` e `legado/`).

Requisitos:
- **Rust estável** (`rustup`), alvo `x86_64-pc-windows-msvc`, com as *Build Tools* do Visual Studio (MSVC).
- **Windows 10 (1809+) ou 11, 64 bits.**
- O **Iron** numa pasta irmã: a worktree `iron-conversa` (branch `iron-conversa`) do repositório do Iron, ao lado da pasta deste projeto (ver [`CLAUDE.md`](CLAUDE.md), "Iron").
- Em tempo de execução: WebView2 Runtime e Media Foundation (já vêm no Windows 10/11 atualizado; nas edições "N", o *Media Feature Pack*).

Comandos, na raiz:

```bash
cargo build --release
cargo test --workspace
```

Detalhes, o certificado de desenvolvimento e os limites de teste: [`docs/desenvolvimento/servidor-de-dev.md`](docs/desenvolvimento/servidor-de-dev.md).

## Servidor de desenvolvimento

O servidor de desenvolvimento roda em contêineres (repositório `conversa`) e responde em **`https://localhost`**, com certificado do **mkcert**. Todos os caminhos ficam no mesmo endereço:

| Caminho | Uso |
|---|---|
| `/api/` | REST |
| `/ws/` | WebSocket (a barra final é obrigatória; `/ws` responde 301) |
| `/webrtc/` | MediaMTX: WHIP/WHEP |
| `/storage/` | anexos (URLs assinadas do MinIO) |

- No app, o "Endereço do servidor" é só `https://localhost` (sem `/api`); os outros caminhos são derivados dele.
- Para o Windows confiar no certificado, a CA do mkcert precisa estar no repositório de certificados do usuário (`mkcert -install`). **Nunca** desligue a validação de certificado no código.
- Contas de teste, o cliente web como "outro lado" e os limites de teste: [`docs/desenvolvimento/servidor-de-dev.md`](docs/desenvolvimento/servidor-de-dev.md).

## Documentação

| Pasta | Conteúdo |
|---|---|
| `docs/auditoria-2026-11/` | Auditoria para a base Rust + Iron: contrato do servidor, mudanças desde outubro, inventário do web, auditoria do Iron, matriz de paridade, fila de trabalho, plano da nova base, pendências do servidor e do Iron |
| `docs/historico/` | Registro de **toda** alteração, separado por fluxo |
| `docs/adr/` | Decisões de arquitetura (0003 e 0004 valem; 0001 e 0002 eram da base Delphi) |
| `docs/design/cores.md` | Paleta de cores (este app é a fonte das cores do projeto) |
| `docs/contrato/openapi.json` | Contrato publicado pelo servidor (OpenAPI) |
| `docs/desenvolvimento/` | Servidor de desenvolvimento, build e limites de teste |
| `docs/auditoria-2026-10/` | Auditoria de outubro (base Delphi; substituída, só histórico) |
| `docs/legado/` | Documentação e *stashes* do app de abril (só referência histórica) |

## Ecossistema

- [Servidor](https://github.com/conversa-projeto/conversa) — Bun + Elysia, Postgres, MinIO, MediaMTX, coturn
- [Cliente web](https://github.com/conversa-projeto/conversa-web) — Vue (referência de comportamento)
- [Cliente Android](https://github.com/conversa-projeto/conversa-android-kotlin) — Kotlin (modelo de arquitetura do desktop)
- [Cliente desktop](https://github.com/conversa-projeto/conversa-desktop) — este repositório (Rust + Iron)
- [Cliente Windows em Delphi FMX](https://github.com/conversa-projeto/conversa-windows-fmx) — congelado, só referência (de onde veio a história deste repositório)

## 💻 Quem contribui

<a href="https://github.com/conversa-projeto/conversa/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=conversa-projeto/conversa" />
</a>

## Licença

`Conversa` é um software gratuito e de código aberto licenciado sob a [MIT License](./LICENSE).

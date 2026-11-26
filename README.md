# Conversa — cliente desktop (Rust + Aylis)

Cliente desktop do **Conversa**, um serviço de mensagens instantâneas aberto: conversas diretas e em grupo, anexos, chamadas de áudio e vídeo, notificações e integração com o sistema (bandeja, barra de tarefas, iniciar com o sistema). Fala com o servidor [`conversa`](https://github.com/conversa-projeto/conversa) (Bun + Elysia) e busca paridade com o cliente web [`conversa-web`](https://github.com/conversa-projeto/conversa-web), que é a referência de comportamento.

> ⚠️ Este repositório é só o cliente. Ele precisa de um servidor Conversa.

## Estado atual: nova base em Rust + Aylis (branch `iron`)

- **Outubro de 2026:** uma auditoria concluiu que o app de abril (Delphi FMX, escrito para o antigo servidor Delphi) não funciona mais com o servidor atual, e começou uma nova base Delphi ([ADR 0001](docs/adr/0001-nova-base.md)).
- **Novembro de 2026:** a base passou a ser **Rust**, com a interface no framework **Iron**, **Windows primeiro** (Linux e macOS depois, pelo mesmo código). A arquitetura segue a do app Android em Kotlin; o comportamento segue o web e o Kotlin ([ADR 0003](docs/adr/0003-rust-iron.md)). Todo o Delphi fica congelado, só para consulta.
- **13 de novembro de 2026:** o Iron passou a se chamar **Aylis** (`github.com/e-rust/aylis`), e o app foi migrado para ele ([ADR 0005](docs/adr/0005-iron-virou-aylis.md)). A branch deste repositório continua `iron`.

Links:
- **Comece por:** [`docs/auditoria-2026-11/00-LEIAME.md`](docs/auditoria-2026-11/00-LEIAME.md)
- **O que fazer, passo a passo:** [`TODO.md`](TODO.md)
- **O que já foi feito:** [`docs/historico/indice.md`](docs/historico/indice.md)
- **Contrato do servidor (fonte da verdade):** [`docs/auditoria-2026-11/01-contrato-servidor-atual.md`](docs/auditoria-2026-11/01-contrato-servidor-atual.md)
- **Arquitetura:** [`docs/auditoria-2026-11/07-plano-nova-base.md`](docs/auditoria-2026-11/07-plano-nova-base.md)
- **Regras para quem trabalha no repositório (pessoas e agentes de IA):** [`CLAUDE.md`](CLAUDE.md)
- **Delphi (congelado):** a nova base Delphi em [`delphi/`](delphi/LEIA.md) (tag `delphi-nova-base-final`); o app de abril em `legado/`, na branch `legado/abril-2026` e na tag `legado-v1-final`. **Não distribuir o app de abril a novos usuários.**

## Como compilar

> Etapa 0 do [`TODO.md`](TODO.md): por enquanto, o app é a janela principal vazia com o tema e o ícone de bandeja (protótipo P1).

Requisitos:
- **Windows 10 (1809+) ou 11, 64 bits.**
- **Rust** pelo `rustup`, com as *Build Tools* do Visual Studio (MSVC, "Desenvolvimento para desktop com C++"). A versão fica no [`rust-toolchain.toml`](rust-toolchain.toml) (1.99.0): o `rustup` a instala na primeira chamada do `cargo`.
- O **Aylis**: a worktree `aylis-conversa` (branch `aylis-conversa`) do repositório do Aylis, em `C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa` nesta máquina (ver [`CLAUDE.md`](CLAUDE.md), "Aylis"). O app chega a ela por `app/.aylis/sdk`, uma junção que fica fora do git. O `"sdk": ".aylis/sdk"` do `app/Conversa.aylisproj` faz o gerador escrever esse caminho no `Cargo.toml` sem trocar a junção.
- **Disco:** uns 7 GB livres para o `target/` (debug, release, clippy e a feature `dev` somavam 6,2 GB em 2026-11-09). Abaixo de ~1 GB livre no C:, pare; `cargo clean` no fim de uma sessão longa.
- Em tempo de execução: WebView2 Runtime e Media Foundation (já vêm no Windows 10/11 atualizado; nas edições "N", o *Media Feature Pack*).

Primeira vez num clone limpo (PowerShell):

```powershell
# 1. A worktree do Aylis (uma vez por máquina; o repositório do Aylis em C:\Users\daniel-araujo\GIT\e-rust\aylis).
git -C C:\Users\daniel-araujo\GIT\e-rust\aylis worktree add ..\aylis-conversa -b aylis-conversa main

# 2. Na raiz deste repositório: a junção app/.aylis/sdk até ela, e o app/rust/generated/ de novo.
New-Item -ItemType Junction -Path app\.aylis\sdk -Target C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa
& "$env:LOCALAPPDATA\Programs\aylis\aylis-tool.exe" generate app\Conversa.aylisproj
cargo fmt -p conversa
```

O `aylis-tool` instalado com a IDE serve enquanto for da mesma versão da worktree (o `GENERATOR_VERSION` e o catálogo iguais); senão, o da própria worktree (`cargo build --release -p aylis-tools --manifest-path C:\Users\daniel-araujo\GIT\e-rust\aylis-conversa\Cargo.toml`).

Comandos, na raiz (os mesmos do [`CLAUDE.md`](CLAUDE.md), "Build e testes"):

```powershell
cargo build                                            # debug: target\debug\conversa.exe
cargo build --release                                  # target\release\conversa.exe (~10 MB)
cargo test --workspace                                 # inclui os testes de tela sem janela (app() do Aylis)
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check                                      # sem --all: o --all passaria pelo Aylis
cargo deny check                                       # licenças, avisos de segurança e origens das dependências
```

- Rodar o app: `cargo run -p conversa`. Com a IDE do Aylis (inspetor, *hot reload*): `aylis-tool run app\Conversa.aylisproj`.
- Depois de mudar um form ou rodar `aylis-tool generate` (ou "Gerar código" na IDE): `cargo fmt -p conversa`, e conferir que a linha do `aylis` no `app/rust/Cargo.toml` continua apontando para `../.aylis/sdk`.
- O servidor de desenvolvimento usa o certificado do **mkcert**: a CA dele precisa estar no repositório de certificados do usuário (`mkcert -install`, ou `certutil -user -addstore Root rootCA.pem` em outro PC). **Nunca** desligue a validação de certificado.

Detalhes, tempos de build, as contas de teste e os limites de teste: [`docs/desenvolvimento/servidor-de-dev.md`](docs/desenvolvimento/servidor-de-dev.md).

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
| `docs/auditoria-2026-11/` | Auditoria para a base Rust + Iron (hoje Aylis): contrato do servidor, mudanças desde outubro, inventário do web, auditoria do Iron, matriz de paridade, fila de trabalho, plano da nova base, pendências do servidor e do Iron/Aylis |
| `docs/historico/` | Registro de **toda** alteração, separado por fluxo |
| `docs/adr/` | Decisões de arquitetura (0003, 0004 e 0005 valem; 0001 e 0002 eram da base Delphi) |
| `docs/design/cores.md` | Paleta de cores (este app é a fonte das cores do projeto) |
| `docs/contrato/openapi.json` | Contrato publicado pelo servidor (OpenAPI) |
| `docs/desenvolvimento/` | Servidor de desenvolvimento, build e limites de teste |
| `docs/auditoria-2026-10/` | Auditoria de outubro (base Delphi; substituída, só histórico) |
| `docs/legado/` | Documentação e *stashes* do app de abril (só referência histórica) |

## Ecossistema

- [Servidor](https://github.com/conversa-projeto/conversa) — Bun + Elysia, Postgres, MinIO, MediaMTX, coturn
- [Cliente web](https://github.com/conversa-projeto/conversa-web) — Vue (referência de comportamento)
- [Cliente Android](https://github.com/conversa-projeto/conversa-android-kotlin) — Kotlin (modelo de arquitetura do desktop)
- [Cliente desktop](https://github.com/conversa-projeto/conversa-desktop) — este repositório (Rust + Aylis)
- [Cliente Windows em Delphi FMX](https://github.com/conversa-projeto/conversa-windows-fmx) — congelado, só referência (de onde veio a história deste repositório)

## 💻 Quem contribui

<a href="https://github.com/conversa-projeto/conversa/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=conversa-projeto/conversa" />
</a>

## Licença

`Conversa` é um software gratuito e de código aberto licenciado sob a [MIT License](./LICENSE).

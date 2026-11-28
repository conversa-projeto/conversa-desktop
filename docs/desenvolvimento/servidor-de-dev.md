# Rodar o cliente desktop contra o servidor de desenvolvimento

Como compilar o cliente desktop (Rust + Iron) e testá-lo de ponta a ponta contra o servidor local (`../conversa`), com o outro lado no cliente web.

> **Atualizado em 2026-11-08** para a base Rust + Iron (ADR 0003) e em **2026-11-09** com os protótipos P1 e P2 da Etapa 0. As partes do Delphi (o app de abril em `legado/` e a nova base Delphi congelada) ficaram nas §5 e §6.2, só para consulta.

## 1. O servidor de desenvolvimento

- Sobe com `conversa/bin/iniciar-desenvolvimento.bat` (Docker: `api`, `nginx`, `postgres`, `minio`, `mediamtx`, `coturn`; o web de desenvolvimento roda no container `dev`).
- Ponto de entrada único: **`https://localhost`** (nginx na porta **443**; antes era 4430):
  - `/api/` → API (Bun + Elysia, `127.0.0.1:8080` por dentro);
  - `/ws/` → WebSocket (com a barra final; `/ws` recebe 301, que um cliente WebSocket não segue);
  - `/storage/` → MinIO (URLs assinadas);
  - `/webrtc/` → MediaMTX (WHIP/WHEP);
  - TURN fora do nginx: `turn:localhost:3478?transport=tcp` (só TCP).
- Conferir: `GET https://localhost/api/usuario/permissoes` sem token → **401** com `{"error":"Token não informado"}`.
- **Use sempre o nginx** (não a API direto em `:8080`): sem ele faltam o `X-Forwarded-Proto` e o `Host` público, e as URLs do MinIO e do TURN saem erradas (doc 01, D15).

## 2. Certificado (TLS)

- O certificado do nginx de desenvolvimento é do **mkcert** (`conversa/bin/setup-cert.bat`), com os nomes `localhost`, `127.0.0.1` e o IP digitado no *script*.
- **Nesta máquina a CA do mkcert já está instalada** no repositório "Autoridades de Certificação Raiz Confiáveis" do **usuário atual** (conferido com `certutil -user -store Root` em 2026-10-08).
  - **Cliente Rust:** `reqwest` e `tokio-tungstenite` com `rustls` (provedor `ring`) e o verificador do sistema (`rustls-platform-verifier` 0.7), que no Windows consulta esse mesmo repositório do usuário. **Conferido no protótipo P2 em 2026-11-09** (`ferramentas/prototipo-rede/`): login e `wss://localhost/ws/` com o certificado do mkcert **sem desligar nada**; `https://[::1]` e o nome da máquina recusados (`NotValidForName`). O verificador confere a revogação só do certificado final e ignora "revogação desconhecida" (`rustls-platform-verifier` `src/verification/windows.rs:162-164, 459-466`), por isso não tropeça na falta de lista de revogação do mkcert, como o `curl` tropeça. Também conferido na janela do app: `cargo run -p conversa --example rede_na_janela` (401 sem token, no título).
  - O `curl` do Git Bash usa o SChannel (o mesmo repositório), mas **confere revogação**, e o mkcert não publica lista de revogação. Por isso o `curl` falha com `CRYPT_E_NO_REVOCATION_CHECK (0x80092012)`. Use `curl --ssl-no-revoke https://localhost/...`, que continua validando a cadeia (nunca `-k`).
  - Delphi (congelado, só consulta): o WinHTTP do `THTTPClient` e o WebSocket da nova base Delphi usam esse repositório e não conferem revogação; o Indy/OpenSSL do app de abril não usa o repositório e não valida o certificado (doc 04 #5 da auditoria de outubro).
- Em outro PC: copiar o `rootCA.pem` (pasta de `mkcert -CAROOT` da máquina do servidor) e importar no repositório do usuário: `certutil -user -addstore Root rootCA.pem`. **Nunca** desligar a validação de certificado no código.
- **Sem copiar o `rootCA.pem` (desde 2026-11-28, registro `2026-11-28-60`):** o app aceita sozinho o certificado de um servidor de **rede local** (`localhost`, `10/8`, `172.16/12`, `192.168/16`, `127/8`, `::1`, `fc00::/7`, nomes `.local`, `.lan`, `.test`, `.home.arpa`), como o `https://10.0.5.78/`, e **fixa a impressão SHA-256** dele nas preferências (`%APPDATA%\Conversa\preferencias.json`, `certificados_fixados`); o registro do app avisa com o host e a impressão. Em outro host, o "Testar conexão"/"Salvar" pergunta "Confiar neste certificado?" com a impressão. Se o certificado do servidor for trocado (outro `setup-cert.bat`), o app recusa e oferece "Esquecer este certificado" (Configurações › Servidor). Vencido continua recusado. Os testes do app (`cargo test`) continuam recusando o autoassinado pelo `Tls::do_sistema()`.

## 3. Contas de teste

O banco de desenvolvimento (`conversa_dev`) tem as contas descartáveis criadas para os testes do Android: `teste.android.a`, `teste.android.b` e `teste.android.c` (as senhas estão em `../conversa-android-kotlin/docs/desenvolvimento/emulador.md`). Elas só existem no servidor local. As contas próprias do desktop, criadas pelo cadastro (`PUT /api/usuario`) em 2026-11-26, no banco novo desta máquina (C:\Users\daniel-araujo; as `teste.android.*` não existem nele). Senhas geradas ao acaso, só para o servidor local:

| Login | Nome | E-mail | Senha |
|---|---|---|---|
| `teste.windows.a` | Teste Windows A | `teste.windows.a@conversa.test` | `6GO6aFObd3SBzci4` |
| `teste.windows.b` | Teste Windows B | `teste.windows.b@conversa.test` | `4CIuIiWQZcIs0ZHn` |
| `teste.web` | Teste Web | `teste.web@conversa.test` | `mvKf8YaZnjZ3cS7U` |
| `teste.android` | Teste Android | `teste.android@conversa.test` | `fbbWGuaVD28AJFrb` |

São as duas primeiras do banco (ids 1 e 2). Banco apagado (volume `conversa-postgres`)? Criar de novo pelo cadastro e atualizar esta tabela.

## 4. O outro lado: o cliente web

Para conversar com o desktop e testar chamadas, o outro usuário fica no web, num Chrome de **perfil descartável** (fora do perfil da pessoa), com câmera e microfone falsos:

```
chrome.exe --user-data-dir=<pasta temporária> --use-fake-device-for-media-stream --use-fake-ui-for-media-stream https://localhost/
```

O guia completo (inclusive como comandar o web por *scripts* pelo DevTools Protocol) está em `../conversa-android-kotlin/docs/desenvolvimento/emulador.md`, seção "Chamadas".

## 5. O app de abril (legado, Delphi) contra o servidor de desenvolvimento

> Congelado (ADR 0003): só para consulta. O app foi escrito para o servidor Delphi. Para rodá-lo hoje:

1. **Compilar em Win64** no IDE (a plataforma padrão do `.dproj` é Win32, e as DLLs de mídia são x64).
2. **Montar a pasta `legado/bin/`** (na branch `legado/abril-2026`, é `bin/`; nada disso está no Git):
   - `pion_whep.dll`: `legado/conversa-webrtc/bin/` (ou compilar: `legado/conversa-webrtc/pion/DOC_COMPILACAO.md`, Go + GCC 64 bits) → copiar para `legado/bin/`;
   - FFmpeg 8.x *win64 shared* (`avcodec-62`, `avutil-60`, `swresample-6`, `swscale-9`) → `legado/bin/` (**atenção:** o build atual é GPLv3; ver ADR 0002);
   - `sk4d.dll` **x64**: `C:\Program Files (x86)\Embarcadero\Studio\23.0\bin64\sk4d.dll` (o `legado/bin/sk4d.dll` versionado é x86);
   - `legado/bin/tema/default.pss` (o app não abre sem ele; o caminho é relativo ao diretório atual).
3. **Endereço:** na primeira execução, o campo "Host" deve ser **`https://localhost/api/`** (com `/api/`). O `conversa.json` de desenvolvimento antigo aponta para `https://localhost:4430/api/`, que não existe mais.
4. **WebSocket:** com `https`, o Indy precisa de `libeay32.dll` e `ssleay32.dll` (OpenSSL 1.0.2 x64) ao lado do exe — **não estão na máquina**. Sem elas, o app abre e faz login, mas fica **sem tempo real**. Alternativa só para teste: o *proxy* sem TLS do Android (`node ../conversa-android-kotlin/ferramentas/proxy-dev.mjs`, porta 8081, repassa `/api/`, `/ws/`, `/storage/` e `/webrtc/`) e o "Host" `http://localhost:8081/api/` — aí o WebSocket vai em `ws://` e não precisa de OpenSSL.
5. **Chamadas:** não funcionam contra o servidor atual (sem TURN; doc 04 #12) e **transmitem a tela inteira** (doc 04 #1). Não testar chamadas com o app atual em ambiente com dados reais.

### 5.1 DLLs presentes nesta máquina (conferidas em 2026-10-09)

Nenhuma é versionada, exceto o `legado/bin/sk4d.dll` x86, que já estava no Git. Arquitetura lida do cabeçalho PE; nenhuma foi executada.

| Arquivo | Onde | Arq. | Tamanho (bytes) | Versão | SHA-256 |
|---|---|---|---|---|---|
| `pion_whep.dll` | `legado/bin/` (cópia de `legado/conversa-webrtc/bin/`) | x64 | 19.480.956 | — | `195c9ce6de36965dde5b1342ba0e6523d68886575dc585267c0bf839c7c7ee6d` |
| `avcodec-62.dll` | `legado/bin/` | x64 | 97.576.448 | 62.29.101 | `33ba2e735252b5bfcd30e5c2da326cfde78ee86092fdc12d621814c24421c724` |
| `avutil-60.dll` | `legado/bin/` | x64 | 2.930.688 | 60.29.100 | `b3b174c399856c59ca7354292098bd77842f5fdb643ab0fcd19f2b97053b43ab` |
| `swresample-6.dll` | `legado/bin/` | x64 | 722.944 | 6.4.100 | `59ed65b2c16fcf2d4b6b851384b79a2c2c55fa0aa51fb723446c4c2a3cdcc882` |
| `swscale-9.dll` | `legado/bin/` | x64 | 12.537.344 | 9.7.100 | `9cc8a26e3951ba60859ad29455fa7abb3eb624293f369410a8e6a0be63c7b252` |
| `sk4d.dll` | `legado/bin/` (versionado) | **x86** | 18.961.920 | — | `6fec995537fb76b6da424229394a80bdf6e4d415b76121c372aa4ca4b6643fca` |
| `sk4d.dll` | `Studio\23.0\bin64\` | x64 | 19.870.192 | — | `67f7a4e0bcae89dd9f6d8416281f85cc9ddd6a77de83d6cb7100e8ab4ee024e3` |

A `legado/bin/` **não foi montada em Win64** na Etapa 0: o app atual fica congelado (ADR 0001), e o teste dele depende do build no IDE e de clicar na janela (§7).

## 6. Compilar

### 6.1 Cliente desktop (Rust + Iron)

- **Rust 1.99.0** estável, alvo `x86_64-pc-windows-msvc` (fixado no `rust-toolchain.toml`; o Iron pede 1.88). O Iron fica na worktree `C:\Users\danie\Desktop\GIT\iron-conversa` (branch `iron-conversa`); o app chega a ela pela junção `app/.iron/sdk` (criada pelo `iron-tool generate`; passo a passo no README, "Como compilar").
- O `iron-tool` vem da própria worktree (`cargo build --release -p iron-tools --manifest-path C:\Users\danie\Desktop\GIT\iron-conversa\Cargo.toml`; `target\release\iron-tool.exe` dela): ele aponta a junção para a pasta de onde foi compilado. Não há `iron-tool` no `PATH`.
- Build do exemplo `OlaNome` do Iron nesta máquina, do zero: **2 min 16 s**, `target/` com **1,4 GB**, exe de 12,6 MB em debug (`docs/auditoria-2026-11/apoio/I4-build-e-webrtc-externo.md` §1).
- **Protótipo P1 (2026-11-09):** `cargo build -p conversa` do zero em **119 s**; `cargo build --release` em **97 s**; exe de **11,8 MB** em debug e **10,2 MB** em release (10.740.736 bytes, sem LTO nem `strip`); o `target/` com debug, release, clippy e a feature `dev` somou **6,2 GB**.
- Comandos (na raiz do *workspace*): `cargo build`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` (sem `--all`, que passaria pelo Iron), `cargo deny check`; o app com a IDE do Iron: `iron-tool run app/Conversa.ironproj`; instalador: `iron-tool publish app/Conversa.ironproj --installer`.
- O `cargo test --workspace` **não** roda os testes do Iron: o `exclude = ["app/.iron"]` do `Cargo.toml` da raiz tira os crates da junção do *workspace* (sem ele, o cargo os tomava por membros).
- Para mexer no próprio Iron (doc 09 §1), a bateria do Iron pede também `rustup target add wasm32-unknown-unknown` e `cargo install cargo-ndk` — **instalados em 2026-11-09**, junto com o alvo `x86_64-linux-android` (o `cargo ndk -t x86_64` precisa dele); `cargo-ndk` 4.1.2. O NDK `30.0.16248370` está em `%LOCALAPPDATA%\Android\Sdk\ndk`; a variável `ANDROID_NDK_HOME` **não** está definida no Windows: defina-a na sessão do shell que roda a bateria (`$env:ANDROID_NDK_HOME = "$env:LOCALAPPDATA\Android\Sdk\ndk\30.0.16248370"`).
- **Disco:** antes de builds longos, conferir o espaço livre do C: (`(Get-PSDrive C).Free`) e parar abaixo de ~1 GB; `cargo clean` no fim.

### 6.2 Delphi (congelado)

- O código da nova base Delphi está em `delphi/` desde 2026-11-09 (`delphi/LEIA.md`): os scripts e o `verificar-uses` rodam **de dentro de `delphi/`** (`build\compilar.cmd`, `node ferramentas/verificar-uses/verificar.mjs`).
- **Delphi 12.1 Athens, edição Community** nesta máquina (registro: `Edition = Starter`): **compila só pelo IDE**. `msbuild`, `dcc32` e `dcc64` respondem "This version of the product does not support command line compiling" — e **o MSBuild sai com código 0** mesmo assim. Os `dcc32.exe`/`dcc64.exe` da pasta `bin` são *stubs* de 23 KB.
- O `DelphiLSP.exe` (diagnósticos do *Error Insight*) também não serve fora do IDE nesta edição: testado em 2026-10-09 com um cliente LSP mínimo, respondeu "A valid license was not found. Please contact Embarcadero Support." e não publicou diagnósticos.
- **Decisão (ADR 0001, 2026-10-09):** o código é escrito e revisado sem compilar (APIs conferidas no fonte do Delphi; `uses` conferidos por `delphi/ferramentas/verificar-uses`), e o responsável compila no IDE ("build geral") e devolve os erros.
- Com licença Professional ou superior:
  ```
  cmd /c "call ""C:\Program Files (x86)\Embarcadero\Studio\23.0\bin\rsvars.bat"" && msbuild Conversa.dproj /t:Build /p:Config=Debug /p:Platform=Win64"
  ```
  Conferir **o exe gerado e o log** (data do exe, ausência de `error`/`Fatal`), não só o código de saída.
- O `.dproj` atual tem um *PreBuild* `taskkill /f /t /im Conversa.exe`, que **fecha qualquer Conversa aberto na máquina** a cada build.
- Antes de builds longos, conferir o espaço livre do C: (`(Get-PSDrive C).Free`); a pasta do repositório já ocupa ~876 MB de saídas e restos de build.

## 7. Limites de teste nesta máquina

- **Cliente Rust + Iron:** o agente opera o app de três jeitos, sem clicar na tela (`docs/auditoria-2026-11/apoio/I1-iron-modelo-de-app-e-sistema.md` §6):
  - testes de tela **sem janela** (`app()` do Iron no `cargo test`): achar componentes, mudar propriedades, disparar eventos;
  - roteiros (`iron-tool script <projeto> roteiro.json --output estado.json`) e o `McpServer` com `expose_ui` (árvore, clicar, digitar, ler dados) com o app rodando;
  - `IRON_SNAPSHOT` para ver a tela em PNG (a ferramenta `ui_snapshot` no `McpServer` é a IR-28).
- O que continua com a pessoa: ouvir (eco, toque), falar no microfone, olhar a câmera, a Central de Notificações e o Narrador.
- **Base Delphi (congelada):** o agente não clicava na janela e a lógica dependia de testes DUnitX que não compilavam aqui (§6.2).

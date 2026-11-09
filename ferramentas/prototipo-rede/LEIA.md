# Protótipo P2: rede e tempo real (Rust)

Etapa 0.6 do `TODO.md` (FC-118; doc 07 D10 e D11). Programa **descartável**: prova que `reqwest` e `tokio-tungstenite` sobre o mesmo `rustls`, com o verificador do sistema (`rustls-platform-verifier`), falam com o servidor de desenvolvimento como o cliente desktop vai falar. O que ele provou vai para o `conversa-rede` na Etapa 1 (1.7, 1.8 e 1.14).

## Como rodar

```powershell
$env:CONVERSA_LOGIN = 'teste.android.a'          # contas: docs/desenvolvimento/servidor-de-dev.md §3
$env:CONVERSA_SENHA = '<senha da conta de teste>'
cargo run -p prototipo-rede -- --minutos 10      # --sem-ping: sem ping próprio
```

- `CONVERSA_SERVIDOR` (padrão `https://localhost`, sem `:443`) e `CONVERSA_DISPOSITIVO_ID` (para reaproveitar o dispositivo; sem ele, cada login cria um no servidor) são opcionais.
- O programa escreve **só o tipo e o tamanho** de cada evento e o tamanho do token: nunca o token, a senha nem o conteúdo.
- Para ver a mensagem chegar, mande uma mensagem para esse usuário pelo web (outra conta). Para testar a queda, `docker restart api`. Ctrl+C encerra (manda o quadro de fechamento).

## O que ele faz

1. Instala o `ring` como provedor de criptografia do processo (o mesmo que o Iron já usa; nada de `aws-lc-rs`).
2. Controle da validação: `GET /api/usuario/permissoes` no servidor (precisa dar 401 em JSON) e em dois nomes que chegam ao mesmo nginx mas **não estão** no certificado do mkcert (`https://[::1]` e o nome da máquina), que precisam ser recusados.
3. `POST /api/login` (`login`, `senha`, `dispositivo_id`); confere o `Content-Type` antes de ler o JSON (o 503 do limite de login é HTML do nginx, pegadinha 122).
4. WebSocket: TCP → `rustls` (o `ClientConfig` do verificador do sistema, **sem ALPN**: o *upgrade* é HTTP/1.1) → `client_async_with_config("wss://<host>/ws/")`, com a barra final. Manda `{"tipo":1,"token":…}` com o `tipo` como número; o "login aceito" é o primeiro WS 60 com `usuario_id` = eu (doc 01 §6.2); depois manda `{"tipo":63,"ativo":true,"conversa_id":null}` como o web.
5. Ping próprio a cada 20 s (D11), *flush* do pong depois de cada ping do servidor, e reconexão com `min(30 s, 1 s × 2^n)` + até 25 % de *jitter*, zerada a cada login aceito. WS 0 (token recusado): fecha e reloga pelo REST **uma vez só** (o limite de 10 logins/min vale para a rede inteira no desenvolvimento).

## Resultado (2026-11-09, servidor de desenvolvimento em `https://localhost`, `teste.android.a`)

Duas execuções ao mesmo tempo, com o mesmo usuário: uma com ping próprio e outra com `--sem-ping`, 10 min cada.

| Prova | Resultado |
|---|---|
| Login REST com o certificado do mkcert, sem desligar nada | `HTTP 200` em ~1,55 s (o bcrypt do servidor); token de 172 caracteres; `GET /api/usuario/permissoes` sem token → 401 |
| A validação está ligada | `https://[::1]` e `https://<nome da máquina>` recusados com `invalid peer certificate: NotValidForName` |
| Revogação (o que derruba o `curl` do Windows) | o verificador do sistema confere a revogação **só do certificado final** (`CERT_CHAIN_REVOCATION_CHECK_END_CERT`) e **ignora "revogação desconhecida"** (`CERT_CHAIN_POLICY_IGNORE_ALL_REV_UNKNOWN_FLAGS`, `rustls-platform-verifier` 0.7.1, `src/verification/windows.rs:162-164, 459-466`). O mkcert não publica lista de revogação: a conexão passa com a cadeia e o nome validados, e um certificado **revogado de fato** continua recusado. Melhor que o WinHTTP do Delphi (que não confere nada) e sem o `--ssl-no-revoke` do `curl` |
| WebSocket `wss://localhost/ws/` | `HTTP 101` em 5–17 ms; login do socket aceito pelo WS 60 em 0–11 ms. Na primeira conexão do usuário o WS 60 chegou **duas vezes**; na segunda (mesmo usuário, 3 s depois), uma (como diz o doc 01 §6.2) |
| WS 2 | mensagem da `teste.android.c` pela API → **WS 2 (93 bytes)** nas duas conexões na hora |
| Ocioso | **com ping próprio**: 29 pongs em 10 min (RTT máx. 3 ms) e o servidor não mandou nenhum ping. **Sem ping próprio**: o servidor mandou **pings de 0 bytes** (pegadinha 120 confirmada) a cada **101–104 s** de silêncio; o pong automático do `tungstenite` os respondeu e a conexão ficou viva por mais de 6 min sem tráfego da aplicação |
| `docker restart api` | as duas conexões caíram na hora com `Connection reset without closing handshake`; uma reconectou na 1ª tentativa (1,2 s), a outra levou **502** do nginx na 1ª (API subindo) e conectou na 2ª (2,4 s depois); os dois logins do socket aceitos de novo |

## O que isso define para o `conversa-rede`

- **TLS:** `rustls` com o `ring` e o **`rustls-platform-verifier`** (decisão registrada no histórico `2026-11-09-06`): confia na CA do mkcert instalada no repositório do usuário, confere nome e cadeia pelo Windows e trata a revogação como o navegador. O `rustls-native-certs` só leria as raízes e deixaria a revogação de fora.
- **Um `ClientConfig` só** para REST e WebSocket (aqui eram dois: o do `reqwest` e o do WebSocket); no WebSocket, sem ALPN.
- **Ping próprio a cada 20 s** (D11) mantém a conexão sem depender do ping de 104 s do servidor; e o pong aos pings vazios do servidor sai sozinho (só é preciso continuar lendo o socket ou dar *flush*).
- **502 do nginx no *handshake*** é falha temporária: entra no *backoff* como qualquer outra.
- `reqwest` 0.13 sem as *features* padrão (`rustls-no-provider` + `json`), `tokio-tungstenite` 0.30 só com `handshake` (o TLS é montado pelo app): sem `aws-lc-rs`, sem OpenSSL, sem `webpki-roots`.

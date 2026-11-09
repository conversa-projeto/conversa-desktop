# 2026-11-09 · 07 · Protótipo P2: rede e tempo real em Rust

- **Fluxo:** Planejamento e documentação (cita também: Fundação, Etapa 1.7, 1.8 e 1.14)
- **Tipo:** código | decisão
- **Itens:** `TODO.md` 0.6; FC-118; doc 07 D10 e D11; doc 01 §2.1, §6, pegadinhas 120–122
- **Branch:** `iron`
- **Commits:** `37137d5`; o último item da 0.6 (a volta à janela por `post_to`) no registro 08

## Contexto
Antes de escrever o `conversa-rede`, provar contra o servidor de desenvolvimento que `reqwest` e `tokio-tungstenite` sobre o mesmo `rustls` aceitam o certificado do mkcert **sem desligar nenhuma validação**, recebem os eventos e sobrevivem a ociosidade e queda da API. O protótipo do Delphi (`ferramentas/prototipo-ws/`, 2026-10-09) fez o mesmo com o WinHTTP.

## O que foi feito
- `ferramentas/prototipo-rede/` (membro do *workspace*, descartável): `Cargo.toml`, `src/main.rs` e `LEIA.md` (como rodar, o que faz, resultado e o que define para o `conversa-rede`).
- Dependências: `rustls` 0.23.46 com `ring`, `rustls-platform-verifier` 0.7.1, `tokio-rustls` 0.26, `reqwest` 0.13.5 (`rustls-no-provider` + `json`, sem as *features* padrão que trazem o `aws-lc-rs`), `tokio-tungstenite` 0.30 (só `handshake`; o TLS é montado pelo programa), `tokio` 1.54, `serde_json`, `futures-util`, `url`.
- ⚠️ Avisado no chat antes: uma mensagem de texto da `teste.android.c` para a `teste.android.a` pela API (só no servidor local) e o `docker restart api`.

## Como foi verificado
Duas execuções de 10 min ao mesmo tempo com `teste.android.a` (uma com ping próprio a cada 20 s, outra com `--sem-ping`); detalhes na tabela do `LEIA.md`:
- **Login com o mkcert:** `HTTP 200` em ~1,55 s, token de 172 caracteres (só o tamanho foi escrito); `https://[::1]` e `https://<nome da máquina>` recusados com `NotValidForName` (a validação está ligada).
- **Revogação:** o `rustls-platform-verifier` no Windows confere a revogação só do certificado final e ignora "revogação desconhecida" (`src/verification/windows.rs:162-164, 459-466`): o mkcert passa sem `--ssl-no-revoke` e um certificado revogado de fato continua recusado.
- **WebSocket:** `HTTP 101` em 5–17 ms, login do socket aceito pelo WS 60 do próprio usuário em 0–11 ms (duas vezes na primeira conexão do usuário, uma na segunda).
- **WS 2:** 93 bytes nas duas conexões, na hora.
- **Ocioso:** com ping próprio, 29 pongs (RTT máx. 3 ms) e nenhum ping do servidor; sem ping próprio, o servidor mandou **pings de 0 bytes a cada 101–104 s** de silêncio (pegadinha 120 confirmada: era "não confirmado no código") e o pong automático manteve a conexão por mais de 6 min sem tráfego da aplicação.
- **`docker restart api`:** queda na hora (`Connection reset without closing handshake`); reconexão em 1,2 s, ou 502 do nginx na 1ª tentativa e conexão na 2ª, 2,4 s depois.
- `cargo clippy --workspace --all-targets -- -D warnings` e `cargo fmt --all --check` limpos.

## Decisões
- **Verificador: `rustls-platform-verifier`**, não o `rustls-native-certs` (TODO 0.6): usa a cadeia, o nome e a revogação do próprio Windows (inclusive a CA do mkcert instalada no repositório do usuário e as CAs de empresa), enquanto o `native-certs` só leria as raízes e deixaria a revogação de fora. É também o que o `reqwest` 0.13 já usa.
- **Criptografia: `ring`** (o mesmo do Iron), não o `aws-lc-rs` padrão do `reqwest` 0.13: um provedor só no processo, sem C extra no build.
- **Ping próprio a cada 20 s** (D11) mantido: não depende dos 104 s do servidor e descobre antes uma conexão morta.
- **Um `ClientConfig` só** para REST e WebSocket no `conversa-rede`; no WebSocket, sem ALPN.

## Pendências / próximos passos
- Levar um resultado da rede à janela do P1 por `Poster::post_to` (último item da 0.6, depende do P1). ✔ feito no registro `2026-11-09-08` (`app/rust/examples/rede_na_janela.rs`).
- O pong e o *flush* ficam como regra do `RealtimeClient` (Etapa 1.14).

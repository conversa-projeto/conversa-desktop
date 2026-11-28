# 2026-11-28 · 60 · A confiança no certificado do servidor pela fixação da impressão (a rede local sozinha, os outros com "Confiar")

- **Fluxo:** Qualidade, segurança e publicação (toca a Fundação: TLS 1.7 e o servidor 1.13)
- **Tipo:** decisão | código | documentação
- **Itens:** FC-105, FC-106, DSK-01, DSK-02; TODO 1.7 e 1.13
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O responsável usa um servidor de desenvolvimento em `https://10.0.5.78/`, com o certificado do mkcert. O app recusava com "O certificado de 10.0.5.78 não foi emitido por uma autoridade em que este computador confia" e pedia para copiar o `rootCA.pem`. Ele pediu que fosse automático:

> "Pode colocar 100% eu estou em ambiente de desenvolvimento"

No mesmo dia, um ajuste: não é só a rede local, a rede dele é confiável. Para os outros hosts, a tela do servidor pergunta "Confiar neste certificado?" com o host e a impressão.

O `CLAUDE.md` dizia "nunca desligar a validação de certificado". A solução **não desliga a validação**: é *trust on first use* com a fixação da impressão SHA-256 do certificado folha.

## O que foi feito
- `crates/conversa-rede/src/certificado_local.rs` (novo): o `VerificadorComFixacaoLocal`, um `ServerCertVerifier` que pergunta primeiro ao verificador do sistema (`rustls-platform-verifier`). O que ele aceita passa como antes. Na recusa dele:
  - **host de rede local** (`localhost`; `10/8`, `172.16/12`, `192.168/16`, `127/8`, `::1`, `fc00::/7`; os nomes `.local`, `.lan`, `.test`, `.home.arpa`) **e** recusa por autoridade desconhecida ou por nome que não bate: sem impressão guardada, aceita, guarda o SHA-256 e avisa no registro (o host e a impressão); a mesma impressão, aceita; outra, recusa (`CertificadoLocalMudou`);
  - **outro host** e recusa **só** por autoridade desconhecida: sem impressão guardada, recusa com o `CertificadoAConfirmar` (o host e a impressão), e a tela pergunta; com a impressão confiada, a mesma regra (a mesma passa, outra recusa);
  - qualquer outra recusa (vencido, ainda não válido, revogado, uso errado, assinatura, codificação; o nome que não bate fora da rede local) fica como antes.
  - A validade do certificado folha é lida do DER e conferida aqui também (vencido recusa mesmo quando o sistema reclamou primeiro da autoridade). A assinatura do *handshake* continua com o `rustls` (os `verify_tls1*_signature` vão ao verificador do sistema).
  - `config_com_fixacao_local`: o único `dangerous()` do *workspace*.
- `crates/conversa-rede/src/tls.rs`: o `Tls::com_certificado_local(guardadas)`; os motivos `CertificadoLocalMudou` e `ConfiarNoCertificado`; o `CertificadoRecusado::impressao`. O `Tls::do_sistema()` fica (os testes da recusa).
- `crates/conversa-rede/Cargo.toml`: o `sha2` (já no *workspace*).
- `crates/conversa-sessao/src/preferencias.rs`: `certificados_fixados` (host → impressão), nas preferências do computador.
- `crates/conversa-dados/src/certificados.rs` (novo): o `ImpressoesNasPreferencias`; o `Nucleo` monta o TLS com ele (sem as preferências, na memória) e expõe `certificados()`. Um TLS só para a API, o WebSocket, os anexos (`/storage/`), o WHIP/WHEP (`/webrtc/`, pelo mesmo `ClienteHttp`) e o "Testar conexão". O TURN não usa TLS no desenvolvimento.
- `app/rust/src/telas/servidor/` e `app/rust/src/forms/servidor/servidor.rs`: o ViewModel avisa `ConfiarNoCertificado` (o diálogo "Confiar neste certificado?", com "Confiar" e "Cancelar"; com "Confiar", fixa e repete o teste ou o salvar) e `CertificadoMudou` (o diálogo com "Esquecer este certificado", que esquece e testa de novo). O OK do teste mostra a impressão fixada. Vale no assistente e na aba Configurações › Servidor (o mesmo form). Sem mudança no form.
- `app/rust/src/mensagens.rs` e `app/locales/pt-BR.json`: os textos novos.
- `crates/conversa-rede/tests/certificado_sempre_validado.rs`: a exceção do `certificado_local.rs`, que continua sem o "aceitar tudo" e tem de delegar ao verificador do sistema.
- `CLAUDE.md` ("Segurança") e `docs/desenvolvimento/servidor-de-dev.md` §2.

## Como foi verificado
- Testes do `src/certificado_local.rs` (com o verificador do sistema falso e os certificados do `rcgen`): host local desconhecido aceita e guarda; a mesma impressão aceita; outra recusa; o "Esquecer" volta ao começo; host público desconhecido recusa e pede a confirmação (o "Cancelar" deixa recusado); o "Confiar" fixa e aceita, e a mudança depois recusa; as outras recusas ficam; vencido e ainda não válido recusam no host local; os hosts locais e os que não são; a validade lida do DER (UTCTime e GeneralizedTime); a impressão.
- `crates/conversa-rede/tests/certificado_local.rs`, com servidores TLS de verdade em `127.0.0.1` e o verificador do Windows de verdade: o "Testar conexão" e o REST aceitam o local e guardam; outro certificado no mesmo host recusa até o "Esquecer"; o WebSocket aceita e recusa o que mudou; o host público pede a confirmação, e o "Confiar" fixa e aceita.
- `crates/conversa-dados/src/certificados.rs`: guarda, relê do arquivo e esquece por host.
- `app/rust/src/telas/servidor/mod.rs`: o "Confiar" fixa e aceita (e o "Salvar" segue), o "Cancelar" deixa recusado; o certificado que mudou oferece o "Esquecer".
- Provocação: trocar o `Some(guardada) if guardada == recebida` por `if !guardada.is_empty()` (aceitar qualquer guardada) faz falhar 3 testes (`esquecer_volta_ao_comeco`, `a_mesma_impressao_aceita_e_outra_recusa`, `host_publico_confiar_fixa_e_aceita_e_a_mudanca_recusa`); desfeita, com o hash conferido e a data atualizada, e os 84 + 5 voltam a passar.
- Os testes do `conversa-rede`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo fmt --check`.

## Decisões
- *Trust on first use* com fixação, e não "aceitar tudo": a primeira conexão na rede local confia, as seguintes exigem o mesmo certificado. Fora da rede local, a primeira só com a confirmação da pessoa.
- Fora da rede local, só a autoridade desconhecida pode ser confiada: o nome que não bate continua recusado (um certificado válido de outro site).
- A impressão é do certificado folha inteiro (o DER), como o navegador mostra; trocar o certificado do servidor pede o "Esquecer".

## Pendências / próximos passos
- Um botão fixo "Esquecer este certificado" no form do servidor (hoje ele aparece no diálogo do certificado que mudou), pela IDE do Aylis.

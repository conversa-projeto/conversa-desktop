# 2026-11-09 · 25 · Etapa 1.13: endereço do servidor

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.13; FC-105; DSK-01; doc 07 §3.1; WIN-01
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
O app ainda não sabia aonde se conectar: o `ClienteHttp` da 1.8 recebia o endereço da API de fora, e o núcleo da 1.6 não tinha servidor nem preferências. As referências:
- **Kotlin:**
  - `core/network` `ServerConfig.kt` + `ServerConfigTest.kt`;
  - `core/data` `ServidorRepositorio.kt`;
  - `feature/auth` `ServidorViewModel.kt` e a tela do servidor.
- **Web:** usa o endereço da própria página, então não tem tela de servidor.

A regra de segurança do projeto pesa aqui: a validação de certificado nunca é desligada.

## O que foi feito
- **`conversa-rede/src/servidor.rs` (novo):**
  - **`ServerConfig::a_partir_de`:**
    - as regras do Kotlin:
      - sem esquema, `https://`;
      - só http(s), com host;
      - tira o `api` do fim, a *query* e o fragmento;
      - mantém o subcaminho;
      - a porta padrão sai;
    - recusa ainda o espaço no meio e o usuário/senha no endereço, que iriam parar nas preferências e no registro.
  - **A derivação:** `api()` (`<base>/api/`), `ws()` (`wss://` ou `ws://`, com `/ws/` e a barra final) e `webrtc()`, feitas uma vez ao montar.
    - Os quatro endereços ficam num `Arc`, para o tipo ser barato de clonar e pequeno nos `enum` (*clippy* `large_enum_variant`).
    - A igualdade, o `Display` e o `Debug` são pela base.
  - **`testar_servidor`:** `GET usuario/permissoes` sem token (rota pública para o cliente: um 401 aqui não avisa a sessão expirada), com prazo de 10 s. Os resultados (`ResultadoDoTeste`):
    - **`Conversa`:** só o 401 com o campo `error`;
    - **`NaoEConversa`:** HTML, `{erro}`, 200, 404, 301, 500;
    - **`Indisponivel`:** 502, 503 e 504;
    - **`Certificado`:** com o motivo da 1.7;
    - **`SemResposta`:** prazo vencido;
    - **`HostNaoEncontrado`:** o nome não resolve no DNS. A consulta é feita só depois que a conexão falhou, para não atrasar o caso normal;
    - **`SemConexao`:** o nome existe, mas a conexão não abre;
    - **`SemTls`:** o `http://` nem é testado.
- **`conversa-rede/src/api.rs`:** `ConversaApi::recursos()` (`GET /recursos`, autenticada) com o `RecursosDto` da 1.10, para o FC-419.
- **Testes do `conversa-rede`:**
  - o servidor autoassinado da 1.7 saiu de `tests/tls.rs` para `tests/comum/autoassinado.rs`, para servir aos dois testes;
  - **`tests/servidor.rs`:**
    - o certificado autoassinado é recusado com o motivo;
    - o `http://` não manda nada;
    - o `recursos` vai com o token;
    - o ignorado `o_servidor_de_desenvolvimento_e_o_conversa` (`CONVERSA_SERVIDOR`, padrão `https://localhost`).
- **`conversa-dados/src/servidor.rs` (novo):** o `ServidorRepositorio`, a fonte única do endereço.
  - `carregar` lê o `endereco_servidor` das preferências da 1.12. Um endereço que não se lê mais conta como nenhum.
  - `atual()` e `assinar()` são um `watch`.
  - `endereco_da_api()` é a função que o `ClienteHttp` chama a cada requisição.
  - `salvar` grava a base normalizada nas preferências antes de trocar na memória. Se a gravação falhar, nada muda. Ele devolve `TrocaDeServidor::{Mesmo, Primeiro, Outro { anterior }}`.
- **`conversa-dados/src/nucleo.rs`:**
  - `ConfigDoNucleo { registro, preferencias, http }`, com `do_sistema(registro)`. Se as preferências não abrem, o app segue só na memória, e o motivo vai ao registro.
  - `Nucleo::montar` agora devolve `Result` (`ErroDoNucleo::{Tls, Http}`) e monta o servidor, o TLS do sistema, o token e **um** `ClienteHttp` com a `ConversaApi`.
  - Acessores `servidor()`, `http()`, `api()`, `sessao()` e `definir_token()`.
  - O `main.rs` sai com erro, no registro, se o núcleo não montar.
- **`conversa-dados/tests/servidor.rs` (novo):**
  - `trocar_o_servidor_reconfigura_rest_websocket_e_midia_sem_reiniciar`;
  - `o_endereco_salvo_volta_ao_montar_o_nucleo_de_novo`.
- **App:**
  - **`app/rust/src/telas/servidor.rs` (novo):** o `ServidorViewModel` (≈ Kotlin), com `EstadoDoServidor`, `AvisoDoServidor` e `EventoDoServidor::Salvo`.
    - Mostra o endereço como será usado.
    - "Testar conexão" só mostra o resultado.
    - "Salvar" testa antes e só grava o `Conversa`.
    - Uma operação por vez.
    - O testador é injetável (`com_testador`), para testar o salvar sem um servidor HTTPS confiável.
  - **`app/forms/servidor.json` (novo, feito no designer pelo MCP da IDE):** o `frmServidor`, com o título, a explicação, o campo com *placeholder*, o endereço normalizado, "Salvar" e "Testar conexão", e o aviso.
  - **`app/rust/src/forms/servidor.rs`:** os eventos, `mostrar` pela `Ponte` e `abrir_assistente` (modal).
    - Enter salva e Esc cancela.
    - O aviso aparece na cor `erro` ou `texto_primario`.
  - **`app/forms/principal.json` + `forms/principal.rs`:** o `on_show` abre o assistente uma vez quando não há servidor. Fechar sem salvar fecha o app.
  - **`app/rust/src/mensagens.rs`:** `aviso_do_servidor` com os textos da tela do Kotlin. O certificado usa a mensagem e o guia da 1.7.
  - **`app/locales/pt-BR.json`:** os 17 textos novos.
  - Gerado pela IDE: `Conversa.ironproj`, `code-sync.json` e `app/rust/generated/*`.
- **`app/rust/tests/assistente_do_servidor.rs` (novo, sem janela, 4):**
  - sem servidor, a principal abre o assistente, e o Esc fecha o app;
  - com o servidor salvo, ele não abre;
  - o endereço inválido e o `http://` dão o aviso e nada é salvo;
  - uma porta fechada dá "Não foi possível conectar…" na cor de erro.

## Como foi verificado
- **`ferramentas\verificar.ps1`:** "Tudo certo".
  - Formatação, *clippy* `-D warnings` e `cargo deny` passam.
  - 301 testes, eram 263: 38 novos e 1 ignorado.
- **Contra o servidor de desenvolvimento:** `o_servidor_de_desenvolvimento_e_o_conversa` (`--ignored`) passou. O `https://localhost`, com a CA do mkcert, deu `Conversa`.
- **Provocações** (todas desfeitas, conferidas com `cmp`):
  - **sem o `ws.set_scheme`:** 5 testes da derivação falham;
  - **qualquer 401 aceito como Conversa:** falha `o_que_nao_e_o_401_com_error_nao_e_o_conversa`;
  - **o endereço da API congelado na montagem:** falha `trocar_o_servidor_reconfigura_rest_websocket_e_midia_sem_reiniciar`.

## Decisões
- **`http://` não é testado nem salvo (`SemTls`).** O Kotlin aceita o `http://` e confia no certificado na primeira vez. Aqui não, pela regra do projeto: sem *fallback* para HTTP e sem desligar a validação.
  - O `ServerConfig` continua derivando o `ws://`, que é a regra do `ServerConfigTest.kt`.
  - No desenvolvimento, vale a CA do mkcert instalada.
- **Usuário e senha no endereço são recusados.** A senha iria parar nas preferências e no registro.
- **`HostNaoEncontrado` pela consulta ao DNS só depois da falha.** O `reqwest` não separa "nome não existe" de "conexão recusada".
- **Fechar o assistente sem salvar fecha o app.** Sem o servidor, nada funciona; no Kotlin, voltar da primeira tela sai.
- **"Trocar de servidor = sair da conta" fica para a 2.4.** Ainda não há conta para sair. O `salvar` já devolve `Outro { anterior }`, e a linha está no TODO 2.4.
- **O assistente é um form do designer**, com os eventos no `forms/servidor.rs`. A lógica fica no ViewModel, testado sem tela.

## Ocorrências
- **O "Gerar código" da IDE trocou a junção `app/.iron/sdk` duas vezes** para o SDK da instalação. Foi refeita para a `iron-conversa` (`rmdir` + `mklink /J`), como no registro `2026-11-09-17`.
- **O `cargo fmt` mudou arquivos abertos na IDE.** O buffer foi acertado pelo `edit_code` com o mesmo texto.
- **O disco chegou a 8,3 GB livres** (abaixo de 10 GB). O `cargo clean` liberou 6,4 GiB, e ficaram ~15 GB.

## Pendências / próximos passos
- **1.14:** o `RealtimeClient` lê o `ws()` do `ServidorRepositorio` e reconecta na troca (a linha de teste nova na 1.14).
- **2.4:** chamar o "Sair da conta" no `TrocaDeServidor::Outro`.
- **Etapa 6:** a mídia lê o `webrtc()` a cada chamada.
- **FC-804 (Etapa 8):** a aba "Servidor" das configurações, com o mesmo ViewModel.

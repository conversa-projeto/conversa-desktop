# 2026-11-09 · 20 · Etapa 1.8: cliente HTTP e `ConversaApi`

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.8 e 1.2 (o *fake* da `ConversaApi`); FC-107; doc 07 D10
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
A 1.8 põe sobre o TLS da 1.7 o cliente HTTP que todo o núcleo vai usar: o REST, o WHIP/WHEP, os downloads e os uploads. As referências são o Kotlin:
- `RedeModulo.kt`: um `OkHttpClient`, 15 s para conectar e 30 s por leitura;
- `Interceptadores.kt`: a base trocada a cada requisição e o token só na API;
- `RegistroHttp.kt`: uma linha por requisição, sem segredos;
- `RedeTest.kt`: os casos contra o `MockWebServer`.

A classificação do erro para a tela (`ErroApi`, o 401 que encerra a sessão, o "Servidor indisponível") é a 1.9. Aqui o cliente devolve o que aconteceu, com o corpo da resposta de erro para a 1.9 ler.

## O que foi feito
- **`crates/conversa-rede/src/http/`** (novo):
  - `cliente.rs`:
    - **`ConfigHttp`:** 15 s para conectar e 30 s por leitura (os do Kotlin). A conexão ociosa fica 50 s, abaixo dos 65 s do `keepalive_timeout` do nginx do servidor. A repetição espera 250 ms e depois 1 s. O agente é `ConversaDesktop/0.1.0 (app de mensagens do Conversa)`.
    - **`EnderecoDaApi` e `FonteDoToken`:** *traits*, também implementadas por funções. A base da API (`<base>/api/`) e o token são lidos a cada requisição. A 1.13 (`ServerConfig`) e a 1.12 (sessão) ligam as de verdade.
    - **`ClienteHttp::novo`:** monta sobre o `Tls::cliente_http`. Só HTTP/1.1 (sem a feature `http2`, e o TLS não tem ALPN) e sem seguir redirecionamento.
    - **`enviar`:** devolve a `Resposta` 2xx com o corpo por ler. `json` e `sem_resposta` leem o corpo inteiro.
    - **Camada de endereço:** o caminho da rota (`"usuario/permissoes"`) vai na base de agora. Um caminho com `/` no começo, `..`, `?`, `#` ou `\` é recusado, e a base sem a barra final também. A *query* é codificada pelo cliente.
    - **Camada de token:** `Authorization: Bearer` (marcado como sensível) só quando o endereço é da API do servidor configurado (mesmo esquema, servidor e porta, com o caminho embaixo do da API) e a rota não é `publica()`. Um `Authorization` posto por fora é recusado (`RequisicaoInvalida`).
    - **Camada de repetição:** só GET e HEAD, só quando a conexão falhou antes da resposta (`FalhaHttp::Conexao`). Não repete no prazo esgotado, no certificado recusado nem em status nenhum.
    - **`Requisicao`:** `api`/`url`, `consulta`, `json` (UTF-8, `application/json; charset=utf-8`), `corpo` (o SDP do WHIP), `corpo_em_partes` (*stream*, com o `Content-Length`, que o PUT assinado do MinIO exige), `publica`, `prazo` e `cabecalho`. O `Debug` mostra o endereço resumido e só os nomes da *query*, sem o corpo.
    - **`Resposta`:** `status`, `cabecalho`, `tamanho`, `parte` (o corpo aos pedaços), `bytes`, `texto` e `json`. A linha do registro sai quando ela acaba (lida ou largada), com o tempo total e o que chegou, como o `callEnd` do OkHttp.
  - `falha.rs`:
    - `FalhaHttp`: `SemServidor`, `RequisicaoInvalida`, `Status(RespostaDeErro)`, `Prazo`, `Certificado` (o da 1.7), `Conexao` e `RespostaInvalida`;
    - o erro do `reqwest` é classificado **sem a URL** (`without_url`), que pode ter a assinatura de um anexo ou o texto de uma pesquisa;
    - o erro do JSON sai **sem os textos que vieram** (`sem_valores`): o `serde_json` cita o valor que não serviu, e ele pode ser o texto de uma mensagem;
    - `RespostaDeErro` traz `status`, `tipo` e `corpo` (até 64 kB), mais `campo_error()` (o `{error}` do doc 01 §3) e `eh_html()` (a página do nginx). O `Debug` não mostra o corpo.
  - `registro.rs`:
    - `resumo_da_url`: o esquema, o servidor, a porta e o caminho; da *query*, os nomes e só os valores numéricos, listas de números e `true`/`false` (o resto vira `…`); sem o usuário e a senha da URL;
    - `tamanho`: "2,3 kB";
    - a linha: `GET https://…/api/usuario/permissoes → 200 em 12 ms · recebeu 34 B`, com a tentativa, a falha da leitura e "de novo em 250 ms" quando é o caso. O nível sobe com o problema: 2xx em `debug`, 4xx em `info`, 5xx e falha em `warn`.
  - `consulta.rs`: a codificação da *query*. O que não é letra ASCII, dígito ou `-._~` vira `%XX` do UTF-8, e o espaço vira `%20`, e não `+`.
- **`crates/conversa-rede/src/token.rs`** (novo): o `Token` da sessão, sem o valor no `Debug` e sem `Display`; o texto só pelo `valor()`.
- **`crates/conversa-rede/src/dto/`** (novo):
  - `LoginRequisicao`, `LoginResposta`, `DispositivoDto`, `CadastroDto`, `CadastroRequisicao` e `UsuarioDto`, com os nomes do JSON;
  - a senha fora do `Debug`, e o `dispositivo_id`/`telefone` ausente não vai no JSON;
  - os conversores tolerantes, as datas e as *fixtures* são da 1.10.
- **`crates/conversa-rede/src/api.rs`** (novo):
  - `ConversaApi` (`login`, `cadastro`, `cadastrar`, `minhas_permissoes`), sobre o `ClienteHttp`;
  - o login que vem sem token é `RespostaInvalida` (AUT-01, como no Kotlin).
- **`crates/conversa-rede/src/tls.rs`:** o `descrever` (as causas numa linha) passou a ser usado pelo `http`.
- **`crates/conversa-testes/`:**
  - **`servidor_http.rs` (novo), o `ServidorHttpFalso`, ≈ `MockWebServer`.** É o *fake* da `ConversaApi` da linha da 1.2:
    - HTTP/1.1 em `127.0.0.1`, uma requisição por conexão;
    - responde a fila de `RespostaFalsa` (`json`, `html`, `com_corpo`, `vazia`, `com_atraso`, `fechar_sem_responder`, `cabecalho`);
    - guarda cada `RequisicaoRecebida` (método, alvo cru, cabeçalhos e corpo, com `Content-Length` ou `chunked`), e `esperar(n)` espera a enésima;
    - sem resposta na fila, responde 500 com um texto que diz isso.
  - **`registro_capturado.rs` (novo), o `RegistroCapturado`:** o `tracing` da thread do teste em texto, com a mensagem e todos os campos, **sem** a redação do `conversa-registro`. Se o código vazasse o token, o `Sigilo` esconderia parte, e o teste não veria. `do_alvo` separa as linhas do app das das bibliotecas.
- **`crates/conversa-rede/tests/http.rs`** (novo): 21 testes contra o servidor falso, mais 1 com `--ignored` (abaixo).
- **Dependências:**
  - no *workspace*: `bytes`, `futures-core`, `futures-util` e `serde` (com o `derive`);
  - no `conversa-rede`: elas, o `serde_json` e a feature `stream` do `reqwest`, que traz o `tokio-util`;
  - no `conversa-testes`: o `tokio`, o `tracing` e o `tracing-subscriber`;
  - o `conversa-rede` usa o `conversa-testes` só nos testes, o que a regra de dependência aceita (como no `conversa-registro`).

## Como foi verificado
- `cargo test -p conversa-rede`: 22 testes de unidade (o `Token`, os DTOs, a *query*, a falha, o resumo da URL e a montagem do endereço), 21 de integração do HTTP, os da 1.7 e o da regra de dependência. Os 21 de integração:
  - sucesso, com o token e o agente;
  - sem sessão, sem `Authorization`;
  - o token fora do storage, do WHIP e de outro servidor;
  - o `Authorization` por fora, recusado;
  - trocar o servidor;
  - sem servidor configurado;
  - a *query* e o corpo com acentos e emoji de ida e volta (o UTF-8 cru, sem `\u`);
  - o login público e o 401 dele;
  - o login com e sem token;
  - o 401 do token;
  - o 403 com o `{error}`;
  - o HTML 502 e o 503 (o POST não se repete);
  - o prazo;
  - o JSON inválido sem os textos;
  - o redirecionamento não seguido;
  - o GET repetido e o POST não;
  - o servidor fora do ar;
  - o download e o upload em partes, de 1 MB;
  - o registro.
- **O registro:** uma linha por requisição, nos níveis certos. Em todas as linhas capturadas, as do `hyper_util` inclusive, não aparecem:
  - o token e o `Bearer`;
  - o `Authorization`;
  - a senha do login;
  - o texto do JSON inválido;
  - o texto pesquisado;
  - a assinatura e a credencial da URL do anexo.
- **Provocado:**
  - um campo do registro com o token: o teste do registro falhou no token;
  - o token mandado a qualquer endereço: falharam o do storage e o do upload. Os dois foram desfeitos, e o `grep` conferiu.
- **Servidor de desenvolvimento** (com `--ignored`), pelo TLS de verdade e só com rotas que não mudam nada (sem login: o limite de login do nginx vale para a rede inteira):
  - `GET /cadastro` respondeu "aberto";
  - as permissões sem token deram 401 com "Token não informado";
  - com um token falso, 401 com "Token inválido ou expirado".
- `cargo test -p conversa-testes`: os testes do servidor falso (decodificação e uma requisição de verdade) e do registro capturado.
- `ferramentas/verificar.ps1`: "Tudo certo", com os quatro passos ok (formatação, *clippy* `-D warnings`, 137 testes e `cargo deny`). O `cargo deny` passou com os crates novos (`tokio-util`, `futures-*`, `serde`, `bytes`: MIT/Apache); os avisos de licença não encontrada são os de antes.

## Decisões
- **O cliente devolve o fato, e a 1.9 classifica.** O `FalhaHttp::Status` traz o corpo (até 64 kB), e o `campo_error`/`eh_html` já ajudam. O `ErroApi`, com o evento de sessão expirada e as mensagens da tela, é o FC-109, como no Kotlin (`ErroApi.kt` separado dos interceptadores).
- **Repetição só de GET e HEAD.** No HTTP, PUT e DELETE são idempotentes, mas neste servidor o `PUT /mensagem` e o `PUT /usuario` criam. Repetir só quando a conexão falhou antes da resposta: o prazo dobraria o tempo de espera, e um status já é a resposta.
- **Sem seguir redirecionamento.** A API não redireciona, e um 301 (o `http://` na 443, o `/ws` sem a barra) é endereço errado, que a tela "Servidor" (1.13) mostra. Assim o token nunca segue para outro lugar.
- **A *query* com `%20`.** Os módulos do servidor não estão fora do Docker para conferir como o Elysia lê o `+`, e o `%20` todo servidor lê como espaço.
- **O registro sai quando a resposta acaba**, e não nos cabeçalhos: a linha tem o tamanho do que chegou e o tempo total, inclusive num download lido aos pedaços. O `reqwest` não conta as etapas da conexão (DNS, TCP, TLS) como o `EventListener` do OkHttp: fica só o tempo total, e o certificado recusado tem a linha da 1.7.
- **O teste do registro conta sem a redação.** O `RegistroCapturado` é uma camada crua do `tracing`, e não o `conversa-registro`: o que precisa ser provado é que o cliente não manda o segredo, e não que o `Sigilo` o esconde.
- **Os serviços de mapa** (o Kotlin registra só o nome deles) entram com a localização (tipo 9), quando o app chamar algum.

## Problemas no caminho
- O `hyper_util` também registra no `tracing` (a conexão, em `trace` e `debug`). O teste do registro passou a contar só as linhas do `conversa_rede` (`do_alvo`) e a procurar os proibidos em todas. Nenhuma linha do `hyper_util` tinha cabeçalho ou token.
- No Windows, conectar numa porta local sem ninguém escutando leva uns 2 s para ser recusado (o sistema tenta o SYN de novo), e o prazo de leitura do `reqwest` conta desde o envio, com a conexão inclusive. Com 1 s, o teste do servidor fora do ar via prazo, e não falta de conexão. O teste ganhou prazo próprio, e a documentação do `ConfigHttp::leitura` diz isso: o prazo de leitura fica acima do de conexão.
- Na primeira provocação, o teste do registro caiu pela contagem de linhas antes de procurar o token. A procura dos proibidos veio para antes da contagem, e a provocação passou a cair nela.
- Disco: 4,9 GB livres no começo, abaixo dos 10 GB da regra. `cargo clean` no `conversa-desktop` (8,5 GB) e na `iron-conversa` (0,96 GB) antes de começar; 26 GB livres no fim. A limpeza levou também o `iron-tool.exe` da `iron-conversa` (`target\release`): o "Gerar código" da IDE não depende dele, e ele se compila de novo quando for preciso pela linha de comando.

## Pendências / próximos passos
- 1.9: o `ErroApi` sobre o `FalhaHttp`: o 401 de rota não pública vira a sessão expirada, e o socket fecha antes de tudo; HTML 502/504, 503 e 429; 403 de permissão de uso.
- 1.10: os DTOs restantes, os conversores tolerantes e as datas (`criado_em` do `UsuarioDto`), com as *fixtures*.
- 1.12 e 1.13: as `FonteDoToken` e `EnderecoDaApi` de verdade (a sessão cifrada e o `ServerConfig`).
- 1.14: o *fake* do socket no `conversa-testes`.
- Etapa 4 (anexos): o upload pelo `corpo_em_partes` com um arquivo (o `ReaderStream` do `tokio-util`) e o download para o disco pelo `parte`.

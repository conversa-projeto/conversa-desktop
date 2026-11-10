# 2026-11-10 · 12 · Etapa 2.3: dispositivo

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-201; TODO 2.3; AUT-04; DSK-40
- **Branch:** `iron`
- **Commits:** `6fb7e11` (o núcleo, o sistema, os testes e os docs); as marcas do TODO no commit seguinte

## Contexto
É o terceiro item da Etapa 2. A cada início de sessão, o app diz ao servidor que aparelho é este: o nome do computador, o modelo, a versão do sistema e a plataforma. A linha aparece assim na lista de aparelhos da conta, e não como "desconhecido", que é o que o login cria. O desktop não usa FCM, então o `PATCH` não leva o `token_fcm`.

Referências:
- doc 01 §7.3: `PATCH /dispositivo {id, …}`, só o dono altera; os limites das colunas (`nome` e `modelo` com 50, `versao_so` e `plataforma` com 15). Acima deles, o servidor responde 500;
- Kotlin (`reescrita`):
  - o `IniciadorSessao` (`core/data` `sessao/CicloSessao.kt`) chama o `registrarDispositivo` a cada conta nova;
  - o `registrarDispositivo` (`AutenticacaoRepositorio.kt`) não faz nada sem o `dispositivoId`, corta com o `take` e só registra a falha.

## O que foi feito
- **`conversa-modelo`** (`src/dispositivo.rs`, novo): a `DescricaoDoAparelho` e os limites das colunas (`LIMITE_NOME`, `LIMITE_MODELO`, `LIMITE_VERSAO_SO`, `LIMITE_PLATAFORMA`), com o `MODELO_DESKTOP`.
  - O `nos_limites` corta cada campo contando caracteres, como o `varchar` do Postgres, e não bytes; ele não parte um caractere ao meio.
  - O corte tira os espaços das pontas, inclusive o que sobra no fim depois de cortar.
  - A descrição mora aqui e não no `conversa-sistema` porque o `conversa-dados` não pode depender dele (doc 07 §2). O `main` monta a descrição e a entrega ao núcleo.
- **`conversa-sistema`** (`src/computador.rs`, novo): `descricao()` e `plataforma()`.
  - **Nome:** o do computador na rede (`GetComputerNameExW` com o `ComputerNameDnsHostname`, que guarda as maiúsculas e minúsculas). Se a API falhar, vale a variável `COMPUTERNAME`.
  - **Versão:** a do `RtlGetVersion`, só os números (`10.0.22621`). Ela não depende do manifesto do executável, e o `GetVersionEx` mente sem ele. Para isso entrou a *feature* `Wdk_System_SystemServices` do crate `windows`.
  - **Plataforma:** `Windows` (`macOS` e `Linux` ficam prontos para depois).
- **`conversa-rede`** (`src/api.rs`): a rota `alterar_dispositivo` (`PATCH /dispositivo`, autenticada), sobre o `AlterarDispositivoRequisicao` e o `DispositivoDto`, que já existiam.
- **`conversa-dados`:**
  - `AutenticacaoRepositorio::registrar_dispositivo(aparelho)`:
    - sem sessão, ou sem o `dispositivo_id` (servidor que não o devolve), não manda nada;
    - corta nos limites e manda os quatro campos, mas não o campo vazio (o servidor trocaria o que tem pelo vazio);
    - a falha volta ao chamador e vai ao registro com o resumo do erro.
  - O ciclo da sessão (`src/ciclo.rs`, novo; ≈ K `IniciadorSessao`): uma tarefa no runtime do núcleo que ouve a sessão e chama o `registrar_dispositivo` a cada sessão nova.
    - "Sessão nova" quer dizer outra conta ou outro dispositivo: um token novo da mesma conta no mesmo aparelho não repete o `PATCH`.
    - Vale tanto para a sessão do login quanto para a guardada que volta ao abrir o app.
    - A falha só vai ao registro, sem repetir; a próxima sessão tenta de novo.
  - `ConfigDoNucleo.aparelho`: com ele, o `Nucleo::montar` liga o ciclo, e o `Drop` do núcleo aborta a tarefa (como a do sistema). Sem ele (os testes que não são do ciclo), nada muda: nenhuma requisição a mais nos testes antigos.
- **App** (`app/rust/src/main.rs`): o `main` passa ao núcleo o `conversa_sistema::computador::descricao()`.
- **Testes:**
  - `crates/conversa-modelo/src/dispositivo.rs`, 2 testes: o corte contando caracteres e o vazio;
  - `crates/conversa-sistema/src/computador.rs`, 1 teste: este computador, com o nome não vazio, `Desktop`, `Windows` e a versão `10.0.N` com 3 números, dentro do limite;
  - `crates/conversa-dados/tests/dispositivo.rs`, 5 testes novos:
    - o login manda o corpo inteiro: `{id, nome, modelo, versao_so, plataforma}` sem o `token_fcm`, com o `Bearer` da sessão. Sem sessão, nada vai. O token novo da mesma conta não repete o `PATCH`;
    - abrir o app com a sessão guardada manda o `PATCH` sem um login novo;
    - o corte nos limites: o nome com 50 "Á" de 60, e o `Windows 11 Pro 10.0.22621` que vira `Windows 11 Pro`; o campo vazio não vai;
    - o login sem o `dispositivo` na resposta não manda nada;
    - o 500 no `PATCH` não mexe na sessão, não se repete sozinho, e o token segue nas requisições.
- **Docs:** doc 06 (FC-201, "Como ficou"); doc 05 (AUT-04 🟡); `TODO.md` (2.3; e, na 2.7, a linha do socket ligado pelo ciclo da sessão).

## Como foi verificado
- `cargo test -p conversa-dados --test dispositivo`: os 5 passam.
- Provocações, cada uma desfeita em seguida com a data atualizada (`touch`):
  - sem o `nos_limites()` no `registrar_dispositivo`, o teste do corte falha;
  - sem a deduplicação do ciclo (`if true`), o primeiro teste falha (2 `PATCH` em vez de 1).
- `ferramentas\verificar.ps1` inteiro (formatação, *clippy*, sem `unwrap`/`expect`/`panic` em produção, testes, `cargo deny`).
- O servidor de desenvolvimento não foi usado: tudo roda no servidor falso do `conversa-testes`.

## Decisões
- **O socket do tempo real fica fora do ciclo nesta etapa.**
  - O FC-200 dizia "o socket e o `PATCH /dispositivo` ficam para o ciclo da sessão (2.3)", mas o socket vai para a 2.7 (lista em tempo real), que é a primeira tela que o usa.
  - Ligar o socket a cada sessão, sem a regra D14 (2.17), deixaria o desktop sempre conectado, "e o celular sem push" (doc 07 D14).
  - Quem decide quando conectar é a `ConexaoTempoReal` (doc 07 §3.2: a sessão, a regra D14, a chamada ativa), ligada pelo ciclo da sessão (`ciclo.rs`). A linha está na 2.7 do `TODO.md`.
- **Plataforma `Windows`**, como no `TODO.md` e no doc 03 §7.12 (o Kotlin manda `android`, em minúsculas).
- **O campo vazio não vai.** O Kotlin manda sempre os quatro. Aqui, um nome que não saiu do sistema não apaga o que o servidor já tem.
- **Sem repetir o `PATCH` que falhou** (como no Kotlin): ele só descreve o aparelho, e o app funciona sem ele.

## Pendências / próximos passos
- 👤 Conferir a linha do dispositivo no banco de desenvolvimento: entrar no app com uma conta de teste e olhar a tabela `dispositivo` (`nome`, `modelo` `Desktop`, `versao_so`, `plataforma` `Windows`). Precisa da senha da conta de teste, que fica só com o responsável.
- O ciclo ganha o socket na 2.7 e a saída da conta na 2.4.

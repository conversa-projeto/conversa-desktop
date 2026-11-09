# 2026-11-09 · 16 · Etapa 1.4: o crate `conversa-registro`, com o Sigilo e o panic

- **Fluxo:** Fundação (etapa 1) (cita também: Qualidade, segurança e publicação)
- **Tipo:** código
- **Itens:** `TODO.md` 1.4; FC-953 (parte P0); DSK-21; começo do FC-958 (segurança)
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
O registro vem antes do cliente HTTP (FC-107), que registra cada requisição. O modelo é o `:core:registro` do Kotlin (branch `reescrita`):
- `ArquivosDoRegistro.kt`, `Sigilo.kt`, `ResumoDoErro.kt`;
- `Registro.kt` e a `ArvoreDoRegistro` do Timber, que aqui viram uma camada do `tracing`.

O `CLAUDE.md` pede: "nunca registrar em log token, senha ou conteúdo de mensagem (redação no `conversa-registro`)". A tela "Registro do app" é P1 e fica para a Etapa 8.

## O que foi feito
- **`Cargo.toml` da raiz:** em `[workspace.dependencies]`, entram:
  - `regex` 1, `tempfile` 3, `tracing` 0.1;
  - `tracing-subscriber` 0.3 sem as *features* padrão, só `registry` e `std`. A formatação e o filtro são os do próprio crate, para tudo passar pelo `Sigilo`.
- **`crates/conversa-registro/Cargo.toml`:** `time` com `formatting`, `parsing`, `macros` e `local-offset`; `tempfile` e `conversa-testes` só nos testes.
- **`src/arquivos.rs`, `ArquivosDoRegistro`:**
  - um arquivo por dia, `AAAA-MM-DD.log`, que passa para `AAAA-MM-DD.2.log` ao chegar a 5 MB;
  - guarda 7 dias contando hoje e até 60 MB no total. Passou do teto, sai o mais antigo, nunca o aberto;
  - o dia é o do fuso local, e o relógio é o `Relogio` do `conversa-modelo`;
  - `ultimas_linhas`, `apagar_tudo`, `lista` e `tamanho_total` são para a tela da Etapa 8;
  - só lê nomes do próprio registro;
  - `escrever_sem_esperar(linhas, prazo)` é o caminho do *panic*, que desiste se o arquivo não ficar livre.
- **`src/sigilo.rs`, `Sigilo`:**
  - esconde os segredos em uso, de 6 caracteres ou mais (o token, depois a credencial do TURN), o `Bearer …` e o valor de chaves sensíveis (`token=`, `"senha":`, `X-Amz-Signature=`, `authorization:`…);
  - o `Debug` mostra só quantos segredos guarda;
  - `Sigiloso(valor)` sai sempre como `***`.
- **`src/linha.rs`:** a linha do Kotlin, `AAAA-MM-DD HH:MM:SS.mmm ±HH:MM N/área [thread] mensagem`, com os níveis V/D/I/W/E/A. `agrupar_entradas` junta a pilha à entrada de cima (para a tela).
- **`src/resumo.rs`, `resumo_do_erro`:**
  - formato `Tipo: mensagem ← causa ← causa`, até 4 níveis, 300 caracteres cada, sem quebra de linha;
  - `resumo_do_erro_dyn` serve para `Box<dyn Error>`.
- **`src/registro.rs`, `Registro`:**
  - **fila:** as linhas entram numa fila de até 20 000. Uma thread `registro` grava em lotes de 500; com a fila cheia, descarta e depois avisa quantas foram;
  - **`iniciar()`:** a pasta é `%LOCALAPPDATA%\Conversa\registro`. Põe a camada como assinante do processo e liga a captura de *panic*. No build de desenvolvimento, as mesmas linhas também saem no terminal, já com o `Sigilo`;
  - **`novo()`:** cria um registro sem tocar no processo, para os testes;
  - **`descarregar()`:** espera o lote em gravação, grava o resto e fecha o arquivo;
  - **`capturar_panicos()`:**
    - grava na hora, na thread do *panic*, `Erro não tratado (panic) em <arquivo>:<linha>: <mensagem>` e a pilha (`Backtrace::force_capture`), na área `falha`, nível A;
    - depois chama o tratamento anterior (a mensagem padrão no terminal);
    - não espera a thread do registro e desiste do arquivo em 1 s (`PRAZO_DO_PANICO`).
- **`src/camada.rs`, `CamadaDoRegistro`:**
  - a camada do `tracing`. Dos crates `conversa*`, guarda do `DEBUG` para cima; das bibliotecas, do `INFO` para cima;
  - a área é o alvo sem o `conversa_` (`rede::http`);
  - os campos com nome sensível saem `***`: texto, conteúdo, corpo/body, senha/password, token, authorization, credencial, segredo/secret, sdp. Vale também com prefixo (`turn_credential`, `ice_sdp`).
- **`src/lib.rs`:** a convenção do que entra no registro e do que nunca entra (a linha "O que entra no registro" da 1.4).
- **Testes de integração:**
  - `tests/redacao.rs`: um token (guardado no `Sigilo`, como fará a sessão), uma senha num JSON, um texto de mensagem num campo e num `Sigiloso`, um `Bearer`, uma URL assinada e o token solto numa mensagem. Lê os arquivos do disco e confere que nenhum aparece, e que `conversa_id=8` e `X-Amz-Expires=600` continuam lá;
  - `tests/panico.rs`: um *panic* provocado numa thread `tela`. Confere a mensagem, o lugar, a pilha com a função que entrou em pânico, e que o token guardado não aparece.
- **`TODO.md`:**
  - na 1.4, as quatro linhas e os dois testes marcados;
  - na 1.3, o hash `26b0481`;
  - a linha do estado no topo.
- **Registro `2026-11-09-15`:** o campo "Commits" preenchido.

## Como foi verificado
- `cargo test -p conversa-registro` passa. São 27 testes no crate: os do Kotlin portados, mais o fuso local, a camada e o arquivo preso. Mais o de redação e o de *panic*.
- **Teste de redação provocado** duas vezes, com os arquivos desfeitos e comparados byte a byte depois:
  - sem guardar o token no `Sigilo`, ele falha com "o token vazou no registro";
  - sem esconder os campos sensíveis, ele falha com "o texto vazou no registro".
- `ferramentas/verificar.ps1`: os quatro passos ok, saída 0. O `cargo deny` aceita as dependências novas: `tracing-subscriber` e `sharded-slab` (MIT), `thread_local` e `num_threads` (MIT ou Apache-2.0).
- O primeiro teste da camada falhou por um erro do próprio teste: "aviso da biblioteca" contém "da biblioteca". A mensagem que deve ficar de fora virou "ruído do hyper".

## Decisões
- **`tracing` em vez de um *logger* próprio:** é o que o `reqwest`, o `tokio` e o `rustls` usam, e uma camada só pega as bibliotecas também.
  - O `tracing-subscriber` vai sem o `fmt` e sem o `env-filter`: a linha e o filtro são os do registro.
  - O filtro é fixo: `DEBUG` do app e `INFO` das bibliotecas, como o Kotlin, que registra do `DEBUG` para cima.
- **Os campos de nome sensível saem `***` seja qual for o valor.** Isso é mais forte que o Kotlin, que só tem o `Sigilo` na mensagem. No `tracing`, o campo tem nome, e um `texto = …` registrado por engano não vaza.
- **O resumo do erro leva o nome do tipo só no erro de fora:** o Rust não guarda o tipo das causas em tempo de execução. Um erro que se descreve melhor faz isso no `Display`, por exemplo o status HTTP do `ErroApi` (1.9).
- **O *panic* desiste do arquivo em 1 s.** Um *panic* de dentro de uma gravação tem a trava na mão. Esperar por ela pararia o app em vez de deixá-lo cair. A mensagem padrão no terminal sai de qualquer jeito.
- **O zip para enviar o registro**, que o Kotlin tem, fica com a tela "Registro do app" (Etapa 8).

## Pendências / próximos passos
- O `main` do app chama `Registro::iniciar()` antes do Iron e do tokio, e `descarregar()` no fim (1.5).
- A sessão guarda o token no `Sigilo` ao entrar e o tira ao sair (1.12). A chamada faz o mesmo com a credencial do TURN (Etapa 6).
- O cliente HTTP registra método, rota, status e tempo (1.8).
- 1.5: a composição e a ponte do núcleo para o Iron.

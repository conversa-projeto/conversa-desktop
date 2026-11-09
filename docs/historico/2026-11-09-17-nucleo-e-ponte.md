# 2026-11-09 · 17 · Etapa 1.5: o núcleo, a ponte para o Iron e a tela de exemplo

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** código
- **Itens:** `TODO.md` 1.5; FC-103; doc 07 D7, D8 e §3.8; DSK-29
- **Branch:** `iron`
- **Commits:** _(preencher)_

## Contexto
A 1.5 é o desenho que toda tela vai seguir:
- o `tokio` nas threads dele, criado antes do Iron;
- um núcleo que mostra o que sabe por canais;
- uma ponte por form, que entrega à tela por `Poster::post_to`;
- um ViewModel por tela, com handlers sem E/S.

O modelo é o Kotlin: o `UiState` e o `EventosUnicos` do `core/ui`, e os `StateFlow`/`SharedFlow` dos repositórios.

## O que foi feito
- **`crates/conversa-dados`:**
  - `src/canais.rs`:
    - `Estado<T>` (≈ `MutableStateFlow`) guarda o valor mesmo sem ninguém assinando. O `send` do `watch` descartaria a mudança, então usa `send_if_modified`, e um valor igual não avisa;
    - `Eventos<T>` (≈ `SharedFlow`) é um `broadcast` com 64 na fila. Quem ficar para trás perde os mais antigos e fica sabendo quantos.
  - `src/nucleo.rs`: `Nucleo::montar(rt, ConfigDoNucleo)`. Por enquanto tem o runtime e o registro (o `Sigilo` dele recebe o token na 1.12). O resto entra na etapa dele, e os clones são o mesmo núcleo.
  - Dependências: `conversa-registro` e `tokio` (`rt` e `sync`). Na raiz, `tokio` 1.54 sem *features*: cada crate pede as dele.
- **`app/rust/src/telas/`**, arquivos novos que a IDE não tinha abertos:
  - `mod.rs`:
    - a regra de toda tela, na documentação do módulo;
    - o núcleo guardado no `Ui` (`ui.extension`, um por `Ui`, não um global do processo) e lido por `telas::nucleo(ui)`.
  - `estado.rs`: `EstadoDaTela<T>`, com `Carregando`, `Conteudo { dados, atualizando }`, `Vazio` e `Erro(texto)`. `da_lista` (≈ `comoUiState`) e `recarregando` mantêm o conteúdo na tela enquanto atualiza.
  - `ponte.rs`, a `Ponte`, no `Data` do form:
    - `estado`/`estado_no_form` assinam um `watch`. Entregam o valor de agora e cada mudança, com no máximo uma entrega na fila da tela, que lê o valor mais novo na hora de rodar;
    - `eventos`/`eventos_no_form` assinam um `broadcast` e entregam todos, na ordem. Se a tela ficar para trás, registram quantos perdeu;
    - o `Drop` aborta as tarefas;
    - o `_no_form` chama um método da instância aberta (`ui.with_form`).
  - `exemplo.rs`, o `ExemploViewModel`:
    - lê as últimas 200 linhas do registro do app num `spawn_blocking`;
    - publica o resultado num `Estado<EstadoDaTela<Vec<String>>>`;
    - `recarregar()` volta na hora.
- **`frmExemplo`**, criado pela IDE (MCP `iron-sessao`: `new_form`, `set_layout`, `save`, `generate_code`):
  - `forms/exemplo.json`: `pnlTopo` com o `lblEstado` e o `btnRecarregar`, e o `memLinhas` (um `Memo` somente leitura; o `ListBox` separa os itens por `;`, e uma linha do registro pode ter `;`). Não é criado no início, e nenhum menu leva a ele;
  - `src/forms/exemplo.rs`, pelo `edit_code`:
    - o `form_show` monta o ViewModel e a ponte (sem núcleo, mostra o erro);
    - o `form_close` chama `ui.free`;
    - o "Recarregar" só chama o ViewModel;
    - `mostrar` põe o estado na tela, com os textos pelo `ui.tr`/`iron::tr_with`.
- **`Conversa.ironproj`:** a IDE regravou o arquivo no formato dela (cada cor num bloco, o `font` no topo). Comparado como JSON, é igual ao anterior, fora o form novo.
- **`code-sync.json`:** depois dos handlers escritos, um segundo "Gerar código" registrou os *hashes* deles (`seen: 1`). Depois dele, a junção foi refeita de novo e o `generated/mod.rs` passou pelo `rustfmt`.
- **`src/lib.rs`**, pelo `edit_code`: `app_com(nucleo)`, que põe o núcleo no `Ui` antes do `register`. O `app()` fica sem núcleo, para os testes de tela.
- **`src/main.rs`**, pelo `edit_code`, na ordem do doc 07 D7:
  - o `Registro::iniciar` (sem ele, segue avisando no terminal);
  - o `tokio` *multi-thread* (threads `tokio`), o `Nucleo` e o Iron;
  - no fim, `shutdown_timeout(2 s)` e `descarregar`;
  - o erro do app vai para o registro com o `resumo_do_erro`, e a saída é o `ExitCode`.
- **`app/rust/Cargo.toml`:**
  - `conversa-dados`, `conversa-registro`, `tokio` (`rt-multi-thread`, `sync`) e `tracing`;
  - nos testes, o `tokio` do exemplo `rede_na_janela` pelo *workspace* e o `tempfile`.
- **Testes:**
  - `app/rust/tests/ponte.rs` (5):
    - o valor de agora e a mudança;
    - mil mudanças com a tela parada dão no máximo duas entregas, e a primeira já com o valor mais novo;
    - eventos todos na ordem;
    - soltar a ponte zera as tarefas do `tokio` e os assinantes dos canais;
    - a entrega para um form liberado é descartada sem *panic*.
  - `app/rust/tests/tela_de_exemplo.rs` (3):
    - a tela mostra "2 linhas" e as linhas;
    - com uma linha nova no registro e o "Recarregar", "3 linhas";
    - fechar libera o form e zera as tarefas;
    - abrir de novo cria outra instância;
    - sem o núcleo, a tela avisa;
    - registro vazio mostra o vazio.
  - Mais os testes do `EstadoDaTela`, do `Estado`, dos `Eventos` e do `Nucleo`.
- **Docs:**
  - doc 07 §3.8: o esboço corrigido (abaixo);
  - doc 06 FC-103: o aceite;
  - `TODO.md`: a 1.5 marcada, os hashes da 1.4 (`4f98e4c`) e a linha do estado;
  - `CLAUDE.md`, "Armadilhas": a junção e o `LNK1201`.
- **Registro `2026-11-09-16`:** o campo "Commits".

## Como foi verificado
- `cargo test -p conversa-dados` (6) e `cargo test -p conversa` (14).
- **Provocado**, com o `ponte.rs` desfeito byte a byte depois:
  - **sem o `Drop` abortar:** o `soltar_a_ponte_…` falha com "tarefas vivas: 2";
  - **sem o limite de uma entrega na fila:** 359 entregas para mil mudanças;
  - **o teste da tela não pega a primeira provocação.** No exemplo, o estado é do ViewModel, que cai com o form junto com a ponte, e o canal fechado já encerra a tarefa. Quem prova o `abort` é o teste da ponte, em que o estado vive mais que ela, como vão viver os estados do núcleo (lista de conversas, conexão).
- `ferramentas/verificar.ps1`: os quatro passos ok, saída 0.
- **O executável de verdade** (`target\debug\conversa.exe`):
  - a janela "Conversa" abriu e o `CloseMainWindow` (o X) fechou;
  - o `%LOCALAPPDATA%\Conversa\registro\2026-11-09.log`, que não existia, ficou com "registro do app iniciado" e "o app fechou". Isso confirma a ordem do fim: Iron, `tokio`, `descarregar`.

## Decisões
- **O `post_to` não diz se descartou, e o `close` não libera.** O esboço do doc 07 contava com `post_to` devolvendo falso, mas o do Iron não devolve nada (`iron-core/src/tasks.rs:25`). E o `close` só esconde (`forms.rs:262-266`): quem tira a instância é o `free` (`instances.rs`, `forget_instances`).
  - A ponte vive no `Data` e para no `Drop`.
  - O form que deve parar ao fechar chama `ui.free` no `on_close`.
  - O principal, que fecha para a bandeja (Etapa 2.19), continua recebendo.
  - Não precisa de IR: o desenho com o `Drop` é mais seguro que parar na entrega, porque uma tela parada, sem mudança, também solta a tarefa.
- **Uma entrega na fila por assinatura**, com o valor lido na hora de rodar: uma rajada de mudanças (a lista de conversas no começo da sincronização) não enche a fila da tela.
- **O núcleo no `Ui` (`ui.extension`), não um global.** Os forms nascem pelo Iron com `Data::default()` e não recebem nada no construtor. O `extension` é o estado por `Ui` que o próprio Iron usa.
- **A tela de exemplo mostra o registro do app**, uma coisa real, com E/S de verdade, em vez de dados inventados. A tela "Registro do app" da Etapa 8 parte dela.
- **Os arquivos do projeto aberto na IDE** (`lib.rs`, `main.rs`, `forms/exemplo.rs`, o form) mudaram pelo MCP. Os novos (`telas/`, `tests/`), que a IDE nunca abriu, e o `Cargo.toml`, que ela não mantém aberto, foram pelas ferramentas de arquivo. A formatação dos dois abertos foi pelo `edit_code`; a dos outros, pelo `rustfmt`.

## Problemas no caminho
- **A junção `app/.iron/sdk` apontava para o SDK da IDE instalada** (`AppData\Local\Programs\iron\iron`), e não para a `iron-conversa`, desde as 12:52. É o `ensure_sdk_link` do "Gerar código" da IDE. O SDK instalado tem o código do `db6f961`, então nada compilou errado. A junção foi refeita com `rmdir`/`mklink /J` depois do `generate_code`, e ficou conferida no fim. A `iron-conversa` continua limpa no `db6f961`.
- **`LNK1201` no `zerovec-derive`:** um `.pdb` de 0 byte das 12:56, deixado por um link interrompido, provavelmente pelo `rust-analyzer` da IDE no mesmo `target/`. Apagado só aquele arquivo, o build passou.
- **O primeiro *clippy*** pediu o `Default` do `EstadoDaTela` por `derive` (`#[default]`).

## Pendências / próximos passos
- 1.6: o design (paleta, `locales/pt-BR.json`, avatar, diálogo, faixa de aviso e os estados), com a tela de exemplo de todos os componentes. Os textos do `frmExemplo` entram no `locales`.
- O X do principal ainda fecha o app: fechar para a bandeja é a 2.19.

# 2026-11-10 · 10 · Uma pasta por tela no app

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código (organização, sem mudar comportamento) e decisão
- **Itens:** TODO 2.1 (linha nova); doc 07 §2 (a árvore do `app/`)
- **Branch:** `iron`
- **Commits:** `9d25972`; a marca do TODO no commit seguinte

## Contexto
O responsável pediu: "Não esqueça de separar os fontes em pastas... Converse com a sessão Tabernáculo, refatoração rust... Ela acabou de realizar uma definição assim... Faça como ela".

A sessão "Tabernáculo - Refatoração com Framework Iron" definiu, com o aval do responsável, uma pasta por aba do console:
- os `.json` dos forms em `forms/<aba>/`;
- o `rust/src/forms/` fixo, porque o Iron exige;
- o código da aba em `rust/src/abas/<aba>/`, com `mod.rs` e `ligacao.rs` (o que antes morava no form da casca).

Li a conversa dela e mandei a ela as perguntas sobre o que já tinha provado com a IDE. Ela respondeu depois do commit `b544242` (worktree `refatoracao-iron`), com a Bíblia já movida:
- a árvore é a da proposta;
- com o projeto fechado, `git mv` dos `.json` e só o `file` de cada form no `.ironproj`;
- a IDE aberta salvou na subpasta e não criou nada em `forms/`;
- o "Gerar código" não mudou o código, só os carimbos `generated/components/{sources,recorded}`;
- cuidados: o "Novo form" sempre cria em `forms/`, e o nome do `.json` é o nome do módulo, por isso único no projeto todo;
- o empacotador e o `used_classes` descem nas subpastas.

Bate com o que conferi aqui, no código do Iron (`iron-conversa`) e com a IDE.

## O que foi feito
- **Os forms**, cada um na pasta da tela, com o `file` acertado no `app/Conversa.ironproj`:
  - `forms/servidor/servidor.json`;
  - `forms/exemplo/exemplo.json`;
  - `forms/componentes/componentes.json`, `confirmacao.json` e `estado.json` (a vitrine e os forms dos componentes base);
  - o `forms/principal.json` fica na raiz: é a casca, como o `console.json` do Tabernáculo.
- **As telas**, uma pasta cada:
  - `telas/principal/mod.rs`, `telas/servidor/mod.rs` e `telas/exemplo/mod.rs` (os antigos `telas/<tela>.rs`): as regras e o ViewModel;
  - cada uma ganhou o `ligacao.rs`, com o que mexe nos componentes do form e saiu do `src/forms/<form>.rs`:
    - **principal:** `mostrar_secao`, `secao_atual`, `mostrar_atividades`, o novo `secao_do_botao`, `trazer_para_frente`, `abrir_de_novo` e os itens do menu da bandeja (`MENU_ABRIR`, `MENU_SAIR`);
    - **servidor:** `abrir_assistente` e o `mostrar`/`ao_evento` do `FrmServidor` (num `impl` à parte);
    - **exemplo:** o `mostrar` do `FrmExemplo`.
- **`src/forms/principal.rs`, `servidor.rs` e `exemplo.rs`** ficaram só com o `Data` e os handlers.
- Os testes (`navegacao`, `base_da_janela`, `janela_principal`, `assistente_do_servidor`, `servidor_lento`), o exemplo `janela_principal` e o `main.rs` passaram a usar os caminhos novos (`telas::principal::ligacao`, `telas::servidor::ligacao`).
- Comentários com os caminhos novos dos forms (`componentes/dialogos.rs`, `estado.rs`, `mod.rs`). O `telas/mod.rs` agora explica a organização.
- Docs:
  - `CLAUDE.md`, em "Convenções": a regra "uma pasta por tela" e a do visual no form (decisão da 2.1);
  - doc 07 §2: a árvore do `app/`, com o `themes/`;
  - `TODO.md`: a linha nova na 2.1.

## Como foi verificado
- **O Iron com forms em subpastas**, lido no código da `iron-conversa`:
  - o pacote do app publicado (`iron_build::pack`) junta as pastas inteiras, com o caminho relativo;
  - a lista de classes usadas (`used_classes`) também percorre as subpastas;
  - o `.rs` de cada form é sempre `src/forms/<nome do .json>.rs` (`codegen::module_name`).
- **Com a IDE** (MCP `iron-sessao`):
  - o projeto abriu com os caminhos novos;
  - o `frmServidor` abriu no designer com os 9 componentes;
  - o "Salvar" gravou em `forms/servidor/servidor.json`, sem mudar o conteúdo;
  - o "Gerar código" não mudou nada no código gerado (depois do `cargo fmt`) e manteve os handlers. Só trocaram os carimbos (`generated/components/{sources,recorded}`) e o `code-sync.json`, que anotou os handlers do `frmPrincipal` cujo corpo mudou;
  - a junção `app/.iron/sdk` foi trocada outra vez pela IDE e devolvida à `iron-conversa`.
- `cargo test -p conversa`: os 79 testes passam como antes, nenhum mudou de comportamento.
- **Provocação:** com o `file` do `frmServidor` de volta para `forms/servidor.json`, três testes do `assistente_do_servidor` falharam porque o form não abre. Desfeita (com a data atualizada), passou.
- `ferramentas/verificar.ps1` (formatação, *clippy*, produção sem `unwrap`/`expect`/`panic`, testes e `cargo deny`): tudo certo.

## Decisões
- **`telas/`, não `abas/`:** no Conversa, as telas já moravam em `telas/`, com o comum delas (`ponte`, `estado`). Cada tela ganha a sua pasta, com o mesmo par do Tabernáculo:
  - `mod.rs`: as regras e o ViewModel, sem mexer nos componentes;
  - `ligacao.rs`: o que mexe no form.
- **A seção é uma tela.** Cada seção da janela principal (Chat, Atividades, Chamadas, Anexos, Configurações) nasce na etapa dela com a sua pasta (`forms/chat/`, `telas/chat/`…). Os frames dela (a linha da lista, o balão) ficam ali também, como o `fraCartao` da Bíblia no Tabernáculo.
- **Os forms dos componentes base** ficam juntos em `forms/componentes/`, com a vitrine (`frmComponentes`). O código deles já estava em `src/componentes/`.
- **O nome do `.json` não muda ao mover**, porque o Iron tira dele o nome do módulo (`generated::servidor`). Pelo mesmo motivo, ele não pode se repetir entre as pastas.
- **O "Novo form" da IDE cria na raiz de `forms/`** (`codegen::suggested_file`). O form novo vai para a pasta da tela com o projeto fechado, acertando o `file` no `.ironproj`, como ficou no `CLAUDE.md`.

## Pendências / próximos passos
- **Uma diferença de propósito em relação ao Tabernáculo:** lá, o `mod.rs` da aba também cria os frames e liga os gestos, e o `ligacao.rs` é o que saiu do form da casca. Aqui, o `mod.rs` fica sem o Iron (o ViewModel, doc 07 D6), e tudo o que mexe no form vai para o `ligacao.rs`. Quando uma tela daqui tiver frames, quem os cria é o `ligacao.rs` dela.
- Os testes seguem numa pasta só (`app/rust/tests/`): cada arquivo é um binário do cargo, e o nome já diz a tela.

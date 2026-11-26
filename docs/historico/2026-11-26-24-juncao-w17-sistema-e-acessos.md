# 2026-11-26 · 24 · A junção da w17 da rajada (Sistema, Acessos e Inteligência artificial, 8.11, 8.12 e 8.17)

- **Fluxo:** Repositório e build; cita "Atividades, pesquisa, perfil e configurações (etapa 8)" (o registro `2026-11-24-87`)
- **Tipo:** build | correção | teste
- **Itens:** `TODO.md` 8.11, 8.12 e 8.17 (as marcas continuam com o `6c3b6f8` e o `5115556`)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w17`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A 17ª das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`).

## O que foi feito
- **Revisão** (4 commits, 26 arquivos): a aba Sistema das Configurações (os parâmetros que valem para todos, o cadastro aberto, as gravações, o push, com o "Salvar" e os tokens que nunca voltam à tela) e a sub-aba Inteligência artificial (o servidor, o modelo, os embeddings, o transcritor e o "Testar"), no form `frmSistema`; Pessoas › Usuários com as permissões de cada pessoa (o `frmAcessos`), as próprias permissões travadas; o repositório `conversa-dados` `administracao.rs`, as regras (`conversa-modelo` `acessos.rs` e `parametros.rs`) e as rotas e os DTOs do `conversa-rede`, com os testes. Nada solto; os tokens vão pelo `Segredo` (fora do registro).
- **Os choques:** o `.aylisproj` (o `frmSistema` e o `frmAcessos` depois do `frmPerfilUsuario`), os módulos do modelo, o comentário e a lista das abas prontas do `telas/configuracoes/mod.rs` (o Sobre, da w16, e o Sistema, a IA e os Usuários, da w17) e 14 trechos do `pt-BR.json`, todos de chaves novas dos dois lados: juntados sem repetir (o "Vazio" e o "imagens" estavam nos dois) e em ordem.
- **A adaptação à 0.12:** o `scroll_bar: true` do `acessos.json` virou `"always"` (pelo *script* de junção); o `Align::Client` dos dois forms embutidos, as cores da situação pelo `ColorRef::token` (seis lugares no `telas/configuracoes/sistema/ligacao.rs`) e o `sizes` da lista dos acessos como números (`Vec<f64>`, o `map(altura)`).
- **O teste que a w17 não atualizou:** o `app/rust/tests/configuracoes.rs` esperava o Sistema e as Pessoas com o "Em desenvolvimento". O ajudante `conteudo` passou a conhecer o `lytAbaSistema` e o `lytAbaUsuarios`; o Sistema mostra as sub-abas "Sistema" e "Inteligência artificial" e o conteúdo dele, e as Pessoas os usuários.

## Como foi verificado
- `cargo build -p conversa --tests`, o clippy com `-D warnings` (pegou um `f64::from` num `f64`) e o `cargo fmt --check` limpos.
- `sistema_e_acessos`, `configuracoes`, `atalhos`, `privacidade`, `perfil`, `tema`, o `administracao` do `conversa-dados` e os do `conversa-modelo` (305) e do `conversa-rede` passam.
- **Provocações:** os dias das gravações sem o máximo (o `os_dias_das_gravacoes_de_zero_ao_maximo` falha), o "Remover" vencendo o token digitado (o `os_segredos_so_vao_digitados_e_o_remover_manda_vazio` falha) e a permissão de outra pessoa travada como se fosse a própria (o `as_proprias_marcadas_ficam_travadas` falha); desfeitas, passam.

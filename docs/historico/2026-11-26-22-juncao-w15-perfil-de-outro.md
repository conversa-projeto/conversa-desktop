# 2026-11-26 · 22 · A junção da w15 da rajada (o perfil de outra pessoa, 8.8)

- **Fluxo:** Repositório e build; cita "Atividades, pesquisa, perfil e configurações (etapa 8)" (o registro `2026-11-24-85`)
- **Tipo:** build | teste
- **Itens:** `TODO.md` 8.8 (a marca continua com o `7d19f37`)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w15`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A 15ª das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`), a primeira do terceiro grupo.

## O que foi feito
- **Revisão** (2 commits, 15 arquivos): o perfil da pessoa pelo avatar da direta (o form `frmPerfilUsuario`: a foto, o nome, o "E-mail" e o "Telefone" com o "Não informado", o "Usuário desde", o "Ver anexos" e o "Ligar", sem ligar para bot), a ficha montada da conversa e dos contatos (`conversa-modelo` `perfil_usuario.rs`), com os testes. Nada solto.
- **Os choques:** os textos, os módulos das telas (o `perfil_usuario` ao lado do `pesquisa`, w13), o fim da sessão do chat (fecha também o perfil, depois das agendadas e das figurinhas) e o cursor do avatar do cabeçalho: agora a mão nos dois (o grupo abre os dados do grupo, a direta o perfil), como `CursorShape::Pointer`, com o `chat.rs` acertado.
- **A adaptação à 0.12:** as cores do "E-mail" e do "Telefone" pelo `ColorRef::token`; no teste, o cursor como `CursorShape` e as cores pelo nome da paleta (`ui.color_name(id, "text_color")`).

## Como foi verificado
- `cargo build -p conversa --tests`, o clippy com `-D warnings`, o de produção sem `unwrap`/`expect`/`panic` e o `cargo fmt --check` limpos.
- `perfil_de_outro_usuario`, `chat` e `dados_do_grupo` passam (a bateria inteira fica para o fim do grupo, com o `--no-fail-fast`).
- **Provocações:** a ficha de pessoa também no grupo (o `o_grupo_nao_tem_perfil_de_pessoa` falha) e a data do cadastro sem o fuso local (o `a_data_do_cadastro_e_dia_mes_e_ano_no_fuso_local` falha); desfeitas, passam.

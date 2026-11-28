# 2026-11-27 · 06 · Remover outro participante do grupo (S15)

- **Fluxo:** Sincronização com servidor e web (e Sessão, conversas, contatos e presença, etapa 2)
- **Tipo:** código (servidor, web e desktop) e documentação
- **Itens:** CON-08, FC-212, TODO 2.14, S15
- **Branch:** `iron` (desktop); `main` no `conversa` e no `conversa-web`
- **Commits:** nenhum, por pedido do responsável (sem build, sem commit e sem push em nenhum repositório). A sessão principal compila, testa, provoca e commita.

## Contexto
Ninguém conseguia tirar **outra** pessoa de um grupo: o web mostrava o "Remover" nos outros e o servidor recusava sempre com 403 (S15), e o Android e o desktop nem ofereciam a opção. A regra já estava no próprio servidor: o comentário de `src/autorizacao.ts` dizia "Admin de grupo via conversa.criado_por fica para depois", o doc 08 pedia "deixar `conversa.criado_por` remover membros", e as votações já tratam o `conversa.criado_por` como o dono do grupo, que encerra qualquer votação (`src/enquetes.ts`, `dono_grupo`). Por isso a regra foi implementada sem ser inventada, e sem migração.

## O que foi feito

### Servidor (`conversa`, sem commit)
- `src/autorizacao.ts`: `validarRemocaoConversaUsuario` aceita o próprio vínculo (a saída, como antes) e, num grupo (tipo 2), o de outra pessoa quando quem pede é o `conversa.criado_por` **e ainda é membro**. O vínculo que não existe ou de quem não está na conversa continua "Acesso negado!"; o de outro sem ter criado o grupo, e qualquer outro na conversa direta, é 403 "Só quem criou o grupo remove outros participantes.". Devolve o vínculo (conversa e usuário).
- `src/conversas.ts`: o `excluirMembro` manda o **WS 40** aos que ficam (`usuario_id` = quem pediu) e, na remoção, também a quem foi removido (antes, a saída não avisava ninguém). O `GET /conversa/usuarios` traz `criador` em cada membro (`coalesce(c.criado_por = cu.usuario_id, false)`).
- `tests/conversas.test.ts`: quem criou remove, e o removido deixa de enviar; quem não criou não remove, com o motivo; na direta, nem quem criou; quem criou e saiu não remove; o `criador` marcado na lista, e ninguém depois que ele sai. `tests/websocket.test.ts`: o removido e quem fica recebem o 40.
- Os testes não rodam no Windows (sem Bun na máquina): rodaram **antes da regra nova de não compilar**, num contêiner da imagem `conversa-api-dev` na rede `conversa_default`, com o `src`, o `tests`, as `migracoes` e o `bunfig.toml` montados e o banco `conversa_teste`. `conversas` e `websocket`: 45 de 45 (com a primeira versão, que mandava o `criado_por` no `/conversas`; o teste do `criador` nos membros entrou depois e não rodou). As provocações também rodaram: sem a conferência do criador, "quem não criou não remove" falhou; sem o aviso a quem foi removido, o teste do 40 falhou; restaurado, passou. A bateria inteira no contêiner: 25 falhas, as mesmas sem a mudança (os anexos e a transcrição, que usam o nginx em `https://localhost`, que não existe dentro do contêiner).
- O contêiner `api` de desenvolvimento lê o `src` da pasta do Windows e reinicia sozinho a cada arquivo salvo (`bin/recarregar-api.ts`): **não foi reiniciado à mão**.

### Web (`conversa-web`, sem commit)
- `src/components/PainelGrupo.vue`: o "Remover" só aparece para quem criou o grupo (`souCriador`, pelo `criador` do participante que sou eu).
- `src/stores/chat.ts` e `src/services/conversaApi.ts`: o `criador?` no tipo dos participantes.
- `tests/unit/modais.test.ts`: o `montarPainel` com o criador (por padrão, eu); quem não criou não vê o "Remover".
- `CLAUDE.md`: o painel do grupo diz quem remove.

### Desktop (`iron`, sem commit)
- `crates/conversa-rede`: o `criador` no `MembroDto` (`#[serde(default)]`: o servidor de antes não manda), o comentário do `remover_vinculo`; `testes/fixtures/membros.json` com o `criador` na Ana, e o teste de desserialização.
- `crates/conversa-dados/src/conversas.rs`: `membros_e_criador` (os membros e quem criou, se ainda está) e `remover_membro` (o `DELETE` do vínculo de outro, sem mexer na lista); o `membros` continua, pelo `membros_e_criador`. `crates/conversa-dados/tests/dados_do_grupo.rs`: o criador vem marcado e o `remover_membro` manda o vínculo, sem recarregar a lista; o 403 do vínculo de outro pelo `remover_membro`.
- `app/rust/src/telas/dados_do_grupo/mod.rs`: o `criador` e o `removendo` no `Formulario`; o `BotaoRemover` (escondido, livre, removendo, travado) e o `vinculo_id` em cada `MembroNaTela`; `pode_remover` (eu criei, e não é a minha linha); o `remover(vinculo)` na thread do `tokio` (um por vez, só um participante da lista, só para quem criou), com "Participante removido com sucesso." e os participantes de novo, ou o erro do servidor como as outras falhas do painel; a volta à tela pela `Ponte` (o `Poster::post_to`). Teste do ViewModel `so_quem_criou_o_grupo_ve_o_remover_nos_outros_um_por_vez`.
- `app/rust/src/telas/dados_do_grupo/ligacao.rs`: o "Remover" de cada linha (visível, travado, "Remover"/"Removendo..."), ligado a cada preenchimento como o da linha do contato; `confirmar_a_remocao` pelo `frmConfirmacao` (`componentes::dialogos`), com o botão vermelho; a mensagem de sucesso.
- `app/forms/dados_do_grupo/dados_do_grupo.json`: o `btnRemoverParticipante` (estilo `perigo`, escondido) à direita da linha do participante. O `generated/` do form já tinha sido refeito pelo `aylis-tool generate` (de outro agente, no mesmo checkout); o arquivo do form em `generated/` foi formatado com o `rustfmt`.
- `app/rust/src/forms/dados_do_grupo/dados_do_grupo.rs`: o `lstMembros_bind` passa o form.
- `app/locales/pt-BR.json`: "Participante removido com sucesso." e "Removendo..." (os do web), "Remover participante" e "{0} deixa de receber as mensagens deste grupo e só volta se alguém adicionar de novo." (a confirmação, que o web não tem).
- `app/rust/tests/dados_do_grupo.rs`: o servidor falso marca o `criador` e aceita o `DELETE` de outro só com a Ana criadora (com `recusar_remocao`, o 403 com o motivo; com o `lento`, a resposta demora); os testes `quem_criou_o_grupo_remove_outro_participante_com_confirmacao` (sem o "Remover" quando o Bruno criou; com a Ana, só no Bruno; a confirmação e o "Cancelar"; a recusa com o motivo; a remoção pelo vínculo 308, o painel e o grupo ficam) e `remover_e_um_por_vez_com_removendo_na_linha`.
- Docs: 01 (rotas 18 e 20, o WS 40 e o §11.4), 02 (o que mudou), 05 (CON-08), 08 (S15) e o `TODO.md` (2.14 e S15), com 🆕.

## Como foi verificado
- **Nada compilado nem testado no desktop e no web**, por pedido do responsável (a sessão principal compila e testa tudo no fim). Só o `rustfmt` nos arquivos do assunto.
- Falta rodar: `cargo test -p conversa --test dados_do_grupo`, `cargo test -p conversa-dados --test dados_do_grupo`, `cargo test -p conversa-rede --test desserializacao`, os testes do ViewModel (`cargo test -p conversa --lib dados_do_grupo`), o `textos_e_cores`, o `cargo clippy -p conversa --all-targets -- -D warnings` e o `cargo fmt --check -p conversa`; no web, `bun run typecheck` e `bun run test`; no servidor, `tests/conversas.test.ts` (o teste do `criador`).
- **Provocações a fazer** (quebrar, ver falhar, restaurar e atualizar a data do arquivo):
  1. `pode_remover` sem conferir o criador (`eu.is_some_and(|eu| usuario_id != eu)`): falham o teste do ViewModel e o `quem_criou_o_grupo_remove_outro_participante_com_confirmacao` (o "Remover" aparece com o Bruno criador);
  2. o `remover` sem a trava (`if f.removendo.is_some() { return; }` fora): falha o `remover_e_um_por_vez_com_removendo_na_linha` (o segundo `DELETE` sai);
  3. o `remover_membro` com o `usuario_id` no lugar do vínculo: falham os dois testes do vínculo (308 e 303);
  4. o `criador` sem o `#[serde(default)]`: falha a desserialização do `membros.json` (o Bruno sem o campo).
- **Contra o servidor de desenvolvimento:** não testado (o código do desktop não foi compilado).

## Decisões
- **A regra:** quem criou o grupo (`conversa.criado_por`), enquanto é membro. Não houve regra a inventar: o código, o doc 08 e as votações já apontavam o criador como o dono do grupo.
- **Onde vem quem criou:** no `GET /conversa/usuarios`, como `criador` de cada membro, e não no `/conversas`. Assim o desktop não muda o `Conversa` (que o banco local guarda e que aparece em telas de outro agente), e quem criou e saiu some sozinho da marcação.
- **A confirmação no desktop:** o web tira na hora; aqui, como o "Sair do grupo", o `frmConfirmacao`, porque remover alguém não se desfaz daqui.
- **O aviso:** o tipo 40, o mesmo de quando alguém entra: os clientes já recarregam a lista e os participantes com ele, e quem foi removido vê o grupo sumir.
- **Nada falta no Aylis:** o botão na linha da `VirtualList` liga o clique a cada preenchimento, como a linha do contato já fazia; nenhuma linha nova em `docs/aylis/pedidos-ao-aylis.md`.

## Pendências / próximos passos
- Compilar, testar e provocar (acima); commitar o desktop e fazer o push da `iron`.
- O responsável decidir os commits do `conversa` e do `conversa-web`.
- O grupo antigo com `criado_por` nulo e o grupo cujo criador saiu ficam sem quem remova os outros. Preencher o `criado_por` antigo é migração com dados existentes: não foi feita, fica para o responsável decidir.
- 👤 Conferir com o web: quem criou remove pelo desktop, e a pessoa some da lista do web; quem não criou não vê o "Remover".

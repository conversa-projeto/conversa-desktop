# 2026-11-28 · 10 · O "+" do campo fica sem nenhuma permissão, só com o "Código"

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código | decisão
- **Itens:** GER-09, ENV-10 / TODO 7.29 / FC-814
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
No registro `2026-11-27-90` ficou para o responsável: no desktop, o "+" do campo sumia quando a pessoa não tinha nenhuma permissão de anexo, postagem, votação ou confirmação, e levava junto o "Código" (7.29), que não depende de permissão. No web o botão "Anexar" do `MessageInput.vue` não tem `v-if`: fica sempre, e o `AnexoPopup.vue` mostra cada item segundo a sua permissão. O responsável decidiu **seguir o web**.

## O que foi feito
- `app/rust/src/telas/chat/ligacao.rs`: saiu o `mostrar_o_anexar` (o `btnAnexar` escondido sem permissão, com o estilo `CampoMensagemSemAnexar`) e a chamada dele no `mostrar`; o "+" fica como o form o põe, sempre à mostra. O `abrir_o_mais` continua decidindo cada item (o "Arquivo" pela `pode_anexar`, a "Câmera", a "Figurinha", a "Votação", a "Postagem" e a "Confirmar leitura" pelas suas; o "Código" sempre). O comentário do `abrir_o_mais` conta a mudança.
- `app/rust/src/telas/chat/mod.rs`: o comentário do `pode_anexar` (agora só o "Arquivo" do "+").
- Os testes:
  - `app/rust/tests/envio_de_anexos.rs`: o `sem_a_permissao_o_tipo_fica_de_fora_com_o_aviso_e_sem_nenhuma_o_anexar_some` virou `..._e_sem_nenhuma_o_mais_fica_com_o_codigo`: só com a `reagir`, o "+" fica, o menu tem só o "Código" e o campo segue no estilo `CampoMensagem`; com a `arquivo` de volta, o menu tem "Arquivo" e "Código". Os ajudantes novos `itens_do_mais` (abre o "+" e lista os itens à mostra) e `esperar_o_mais` (as permissões chegam ao chat pela ponte);
  - `app/rust/tests/votacao_no_chat.rs`: o `na_direta_e_sem_a_permissao_o_mais_nao_tem_votacao` ainda esperava, na direta, o "+" direto no diálogo (de antes da 7.29): agora o menu, sem a "Votação" e com o "Código";
  - `camera_no_chat.rs` e `postagem_nova.rs` já esperavam o menu com o "Código" (registro `2026-11-27-90`) e o "+" à mostra nos casos com permissão: sem mudança.

## Como foi verificado
- `cargo build -p conversa` passa (target próprio, `target-mais`); os testes `envio_de_anexos` (6), `votacao_no_chat` (9), `postagem_nova` (3), `camera_no_chat` (8), `inserir_codigo` (5), `confirmacao_no_envio` (4), `gravacao_no_chat` (10) e `permissoes_de_uso` (1) passam; `rustfmt --check` nos arquivos tocados. O `cargo clippy -p conversa --all-targets -- -D warnings` não chegou ao app: parou no `crates/conversa-sistema/src/miniatura.rs:147` (`chunks_exact` com tamanho constante), mudança de outro agente em andamento no mesmo checkout.
- **Provocação:** de volta o `btnAnexar.set_visible` com a condição antiga no `mostrar` → o `..._o_mais_fica_com_o_codigo` falha (`envio_de_anexos.rs:985`, "o \"+\" fica sem nenhuma permissão"); desfeita, passa.
- O `inserir_codigo.rs` (já commitado) não compilava: importava `telas::chat::codigo`, que virou `codigo_no_campo`. Corrigido o `use` (`codigo_no_campo as codigo`); os 5 passam.

## O que difere do web
- Nada no "+". O estilo `CampoMensagemSemAnexar` (e o `...ComAgendar`) do tema ficou sem uso pelo app: o `agendadas::estilo_do_campo` ainda o conhece, e o tema não foi mexido (outros agentes no mesmo checkout).

## Decisões
- Seguir o web (decisão do responsável, 2026-11-28): o "+" fica sempre; cada item, pela sua permissão.

## Pendências / próximos passos
- Tirar os estilos `campo_mensagem_sem_anexar*` do tema e o ramo do `estilo_do_campo`, numa rodada sem outros agentes no tema.

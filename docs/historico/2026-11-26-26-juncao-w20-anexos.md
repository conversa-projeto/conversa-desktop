# 2026-11-26 · 26 · A junção da w20 da rajada (os anexos de todas as conversas, 8.26; os do grupo, 8.15)

- **Fluxo:** Repositório e build; cita "Atividades, pesquisa, perfil e configurações (etapa 8)" (o registro `2026-11-24-90`)
- **Tipo:** build | teste
- **Itens:** `TODO.md` 8.26, 8.15 e os anexos do grupo da 2.14 (as marcas continuam com o `78ab961` e o `7d779dc`)
- **Branch:** `iron`, pela worktree de junção `conversa-desktop-r7-a` (branch `juncao/2026-11-26-rajada`); a branch é a `rajada/2026-11-24-1-w20`, saída da `rajada/2026-11-24-base`
- **Commits:** o merge deste registro

## Contexto
A última das 20 branches da rajada **sem build** de 2026-11-24 (o contexto no registro `2026-11-26-08`), que fecha o terceiro grupo. A w18 segue de fora (registro `2026-11-26-25`).

## O que foi feito
- **Revisão** (4 commits, 21 arquivos): a seção Anexos da principal com os anexos de todas as conversas (o form `frmAnexos`: os filtros, as imagens em grade e o resto em lista, o nome da conversa de cada um, a página seguinte perto do fim, o "Tentar de novo"), o "Ver anexos" do painel do grupo abrindo a seção já no grupo, o repositório (`conversa-dados` `galeria.rs`), as regras (`conversa-modelo` `anexos_da_conversa.rs`) e a rota e o DTO do `conversa-rede`, com os testes. Nada solto.
- **Os choques:** o `.aylisproj` (o `frmAnexos`), os textos (chaves novas dos dois lados, juntadas sem repetir e em ordem), os módulos do modelo e a troca de seção da principal (`telas/principal/ligacao.rs`: as Atividades, da w12, e os Anexos, da w20, cada uma com o seu `if`, e o fim da sessão fechando as duas). O `principal.json` juntou sem choque, e o `tmrNaoPerturbe` que a 0.12 tirou não voltou.
- **A adaptação à 0.12:** o `scroll_bar: true` do `anexos.json` virou `"always"` (pelo *script* de junção); o `Align::Client` e o `sizes` da lista como números.

## Como foi verificado
- `cargo build -p conversa --tests`, o clippy com `-D warnings`, o de produção sem `unwrap`/`expect`/`panic` e o `cargo fmt --check` limpos.
- `anexos_das_conversas`, `dados_do_grupo`, `textos_e_cores`, `atividades`, o `galeria` do `conversa-dados` e os do `conversa-modelo` e do `conversa-rede` passam; o `cargo test --workspace --no-fail-fast` do fim do grupo foi interrompido (pedido do responsável para parar) e rodado na retomada, sobre o `b9e3c71`: os 230 binários de teste passam, nenhuma falha.
- **Provocações:** o filtro "Enviados" com a chave dos recebidos (o teste do modelo e o `os_filtros_pedem_de_novo_e_as_imagens_ficam_em_grade` falham) e a grade fora das imagens (cinco testes do `anexos_das_conversas` falham); desfeitas, passam.

## Pendências / próximos passos (onde a junção parou, 2026-11-26)
- **A w18** (`rajada/2026-11-24-1-w18`, Pessoas e telefonia, 8.18 e 8.19) não entrou: ela e a w17 fizeram, cada uma, a aba Pessoas › Usuários com um form próprio (o `frmUsuarios` e o `frmAcessos`), e no web é uma tela só (o "Novo usuário" em cima, a lista com as permissões e o ramal de cada pessoa no painel dela). Decisão do responsável na retomada: uma tela só, como o web (a lista da w17, com o "Novo usuário" da w18 em cima e o ramal no painel de cada pessoa); o repositório dela também tem o mesmo nome do da w17 (`AdministracaoRepositorio`) e a mesma rota (`GET /permissoes`).
- **O checkout principal** (`conversa-desktop`, a `iron` local) ficou no `dc2d5dc`, atrás do `origin/iron`, porque a IDE do Aylis tem o projeto aberto nele: com o projeto fechado, `git pull --ff-only`.
- **A limpeza**, só com autorização: as worktrees `conversa-desktop-r7-a` (a de junção), `-r7-b` e `-r7-c` (vazias) e as `aylis-ir01/03/06` (já juntadas); as branches `lote/2026-11-26-r7-*` e `juncao/2026-11-26-rajada`; as `lote/2026-11-22-r7-*` e as `rajada/2026-11-24-*` do `origin`, já juntadas (menos a w18).
- **Instáveis sob carga, a investigar:** o `focar_a_janela_recarrega_a_lista_mas_nao_duas_vezes_seguidas` e o `trocar_de_conversa_e_voltar_mantem_o_rascunho_e_o_envio_o_apaga`.
- A IR-123 (a largura do `Lottie` na cópia da linha) com o autor do Aylis.
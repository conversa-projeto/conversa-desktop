# 2026-11-24 · 90 · Etapas 8.15 e 8.26: os anexos das conversas

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.15 e 8.26 (e a parte "Anexos do grupo" da 2.14); FC-809, FC-424; ANX-13; S45 (conferido)
- **Branch:** `rajada/2026-11-24-1-w20` (rajada 1, agente w20; sem build)
- **Commits:** `78ab961` (8.26: a galeria, a seção e os testes), `daa8911` (marcas da 8.26), `7d779dc` (8.15: o "Ver anexos" do grupo)

## Contexto
O servidor tem a galeria `GET /anexos` (doc 01 §8.5): `conversa` (0 = todas as da pessoa), `autor`, `direcao` (vazia, `enviados`, `recebidos`), `tipos` (CSV de 2 a 5), `antes` (o `anexo_id` da página de antes) e `limite`, do mais novo ao mais antigo. Cada item traz o `identificador`, o nome, o tamanho, a data, o tipo, a mensagem, a conversa (com a `conversa_descricao` do grupo) e quem mandou.

O web tem a aba Anexos na barra (`AnexosPage.vue`): de todas as conversas, com o nome da conversa em cada item, e a busca que escolhe uma conversa (o chip com o "×"). A lista (`AnexosLista.vue`) tem os filtros "Todos / Enviados / Recebidos" e "Todos / Imagens / Arquivos / Áudios / Gravações", as imagens em grade, as páginas de 60 e o "Abrir mensagem" e o "Baixar". O painel do grupo do web embute a mesma lista. O Kotlin tem a tela da conversa (`AnexosDaConversaTela.kt`, `AnexosDaConversaViewModel.kt`, `AnexosDaConversa.kt`).

O pedido desta rajada: **uma tela só, num form próprio, que serve às duas** (filtrada por uma conversa ou de todas), e o identificador validado antes de virar caminho.

## O que foi feito
- **`crates/conversa-modelo/src/anexos_da_conversa.rs` (novo):** `DirecaoAnexos` (a chave da rota), `FiltroAnexos` (o CSV dos tipos; "Imagens" em grade), `LIMITE_ANEXOS` (60), o `AnexoDaConversa` (com o `IdentificadorDeAnexo` **validado**, a `extensao_do_arquivo` e o `nome_da_conversa`: a descrição que veio, ou o título da lista da conta), a `ConsultaDeAnexos`, a `data_do_anexo` (hoje só `HH:mm`, senão `dd/mm/aa`, o `formatarDataCurta` do web), o `acabou_a_pagina`, as `colunas_da_grade` (3 a 6, uma a cada 140 px), as `linhas_da_grade` e o `detalhe_do_anexo` (tamanho · data · conversa).
- **`crates/conversa-rede/src/dto/anexo.rs`:** o `AnexoItemDto::para_modelo` (o DTO já existia): `None` para o identificador fora de `^[0-9a-f]{64}$` (S45) e para o tipo que não é anexo; a URL assinada não vai ao modelo (o download pede a dele).
- **`crates/conversa-rede/src/api.rs`:** a rota `anexos(&ConsultaDeAnexos)`, na seção "Anexos: baixar", logo depois do `url_do_anexo`, com os seis parâmetros como o web (`autor` sempre 0, `limite` 60).
- **`crates/conversa-dados/src/galeria.rs` (novo):** o `GaleriaRepositorio::ler` devolve a `PaginaDaGaleria` (os itens válidos, o `fim` e o `proximo_antes`). O fim e o `antes` vêm do que o **servidor** mandou: o item recusado não encerra a paginação antes da hora.
- **`app/forms/anexos/anexos.json` (novo, `frmAnexos`, no `.aylisproj`):** o cabeçalho com o título "Anexos" e o chip da conversa escolhida (`pnlConversaAnexos`, `lblConversaAnexos`, `btnLimparConversa`), os botões da direção (`btnDirecaoTodos`, `btnEnviados`, `btnRecebidos`) e do tipo (`btnTiposTodos`, `btnImagens`, `btnArquivos`, `btnAudios`, `btnGravacoes`, no estilo `filtro_historico` que já existia), o painel de estado (`pnlEstadoAnexos`) e a `lstAnexos`. O modelo da linha tem o item da lista (`pnlItemAnexo`: a miniatura ou o ícone do tipo, o nome, o detalhe, quem mandou, o "Abrir mensagem" e o "Baixar") e a fileira da grade (`lytGradeAnexo`, com as células `pnlCelulaAnexo1` a `6`). O tema não mudou.
- **`app/rust/src/telas/anexos/` (novo):**
  - `mod.rs`: o `GaleriaViewModel` (carregar, escolher a conversa, mudar a direção e o tipo, carregar mais), com a geração que descarta a resposta velha (a de antes de um filtro novo) e o "não pede outra com uma leitura da primeira página em andamento"; a próxima página que falha fica parada até um filtro novo ou a volta à seção (o `p.erro` do Kotlin); o `ao_abrir` de cada tipo e os textos do web ("Sem nome", "Nenhum anexo encontrado", "Conversa #N").
  - `ligacao.rs`: embute o `frmAnexos` na página `tabAnexos` na primeira vez da sessão e lê de novo a cada volta; o `mostrar_da_conversa` do "Ver anexos"; o fim da sessão tira o form. A grade tem as colunas pela largura da página; as miniaturas vêm do cache pelo identificador validado (o `miniaturas::carregar` do chat) e ficam no `Data` do form (até 240). Com a "mídia só ao clicar" (4.22), a galeria não baixa nada.
  - O clique: a imagem abre no visualizador, com as imagens da lista à volta; o PDF, o HTML e os do Office abrem como o "Abrir" do chat (4.18, 4.21, 4.25); o vídeo e o áudio abrem a conversa na mensagem (eles tocam na bolha); o resto baixa. O "Abrir mensagem" usa o `salto::abrir_na_mensagem` (7.8), e o "Baixar", o `arquivos::ligacao::baixar` (4.10).
- **`app/rust/src/forms/anexos/anexos.rs` (novo):** o `Data` e os handlers (os filtros, o "×", o `lstAnexos_bind`, que pede a próxima página nas últimas 8 linhas).
- **A seção Anexos (8.26):** o `principal.json` perdeu o "Em desenvolvimento" da `tabAnexos` (`estAnexos`), e o `mostrar_secao` chama a galeria; o `fechar_a_lista` a tira.
- **O painel do grupo (8.15, a parte ⛔ da 2.14):** o botão "Ver anexos" (`lytVerAnexos`, `btnVerAnexos`, em cima do "Sair do grupo") abre a seção Anexos já no grupo. **Decisão:** o web embute a lista no painel; aqui o painel é estreito e já tem os participantes no espaço livre, e a tela única (o pedido) fica na seção, com o chip da conversa e o "×" que volta a todas, como o "Ver anexos" do perfil do web.
- **Textos:** os novos no `app/locales/pt-BR.json`, em ordem.

## Como foi verificado
**Nada foi compilado nem rodado** (rajada sem build). Só o `rustfmt` (edição 2024, a do workspace) passou nos arquivos `.rs` mexidos, e os JSON foram lidos pelo `node` (o catálogo de textos continua em ordem).

Testes escritos (para o agente do build rodar):
- `conversa-modelo` (`anexos_da_conversa.rs`, 7): o CSV dos tipos e a chave da direção, a data curta (com o fuso), o fim da página e o `antes`, o nome da conversa, a extensão, a grade, o detalhe.
- `app/rust/src/telas/anexos/mod.rs` (3): o clique de cada tipo, os textos, quando pode pedir mais.
- `crates/conversa-dados/tests/galeria.rs` (3, servidor falso): os seis parâmetros e o token; o identificador `../../fora-do-cache` fica de fora mas conta para o fim e para o `antes`; a próxima página pelo último e a curta como fim; o 403 com o texto do servidor.
- `app/rust/tests/anexos_das_conversas.rs` (5 sem janela + 1 ignorado de fotos): **a lista mostra anexos de duas conversas diferentes**, com o nome de cada uma (a direta pelo nome da lista, o grupo pela descrição); os filtros pedem de novo e as imagens ficam em grade; o "Ver anexos" do grupo abre a seção na conversa com um pedido só, e o "×" volta a todas; a próxima página perto do fim, pelo último `anexo_id`, e nenhuma depois da curta; a falha com o "Tentar de novo" e o fim da sessão. As fotos: `fotos_dos_anexos` (`anexos-todos.png`, `anexos-imagens.png`, `anexos-do-grupo.png`, `anexos-vazio.png`).

Provocações: não feitas (rajada sem build).

## Para o agente do build
- **Gerar o código** (`aylis-tool generate`): o form novo `frmAnexos` (`forms/anexos/anexos.json`, já no `.aylisproj`), o botão `btnVerAnexos` (e o `lytVerAnexos`) no `frmDadosDoGrupo`, e o `estAnexos` que saiu do `frmPrincipal`. Os handlers novos: `btnLimparConversa_click`, `btnDirecaoTodos_click`, `btnEnviados_click`, `btnRecebidos_click`, `btnTiposTodos_click`, `btnImagens_click`, `btnArquivos_click`, `btnAudios_click`, `btnGravacoes_click`, `lstAnexos_bind` e `btnVerAnexos_click`.
- **APIs de que não tenho certeza:**
  - o componente `Image` do form no código: uso `ui.get_mut::<ImageView>(id)` e `set_picture`, como as miniaturas do chat;
  - o `Panel::set_width(ui, f64)` nas células e o `VirtualList::set_sizes` com uma altura só repetida (`"72;72;…"`);
  - o `ComponentId` dentro da closure do `miniaturas::carregar` (pede `Send`), e o `ui.poster().post` com a `ImagemPronta` dentro;
  - o `aylis::tr_with("Conversa #{0}", &[&conversa])` com um `i64`;
  - no teste, `serde_json::Value == i64` e o `VirtualList::scroll_to_item` para levar a lista ao fim.
- **Testes a rodar:** `cargo test -p conversa-modelo anexos_da_conversa`, `cargo test -p conversa-dados --test galeria`, `cargo test -p conversa --lib telas::anexos`, `cargo test -p conversa --test anexos_das_conversas`, e os que podem sentir a seção: `navegacao`, `protocolo_conversa`, `dados_do_grupo`, `textos_e_cores` e o `desserializacao` do `conversa-rede`.
- **Fotos:** `cargo test -p conversa --test anexos_das_conversas fotos -- --ignored` (olhar a grade: a célula quadrada, sem corte; o chip da conversa ao lado do título).
- **A grade** calcula as colunas quando o estado chega (pela largura do form); a janela que muda de largura depois só muda na próxima leitura (um filtro, a volta à seção).

## Pendências
- **8.15 "Teste: a grade bate com a do web (capturas dos dois)":** 👤 a comparação das fotos com o web é do responsável. Os testes portados estão no `conversa-dados` e no app.
- **A escolha da conversa pela busca** ("Buscar contato ou grupo..." do web) não entrou: a conversa escolhida vem do "Ver anexos" do grupo. Fica para depois, se o responsável quiser (não é linha do `TODO.md`).
- **O "Ver anexos" do perfil de outra pessoa** é da 8.8 (que pode chamar o `anexos::ligacao::mostrar_da_conversa` com a direta).
- O web mostra o player do áudio na própria linha; aqui o áudio e o vídeo abrem a conversa na mensagem (onde tocam).

# 2026-11-15 · 16 · Etapa 4.21: o HTML isolado, aberto fora do app

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.21 e a linha nova da marca da internet em `cache\abertos` (a pendência da junção da rodada 2); FC-413; ANX-07 (doc 03 §7.12); a 4.10 (o "Abrir" e a marca da internet), a 4.11 (o `copia_para_abrir`) e a 4.18 (a cópia do visualizador de PDF)
- **Branch:** `lote/2026-11-15-r3-b`
- **Commits:** `044ba64` (o HTML e a marca); a marca no `TODO.md` no commit seguinte

## Contexto
O web abre o `.html`/`.htm` anexado no `VisualizadorHtml.vue`: um `iframe srcdoc` com `sandbox="allow-scripts"` sem o `allow-same-origin` e com o `referrerpolicy=no-referrer`, numa origem isolada, sem acesso ao token, aos cookies nem à janela do app. Tem o "Carregando HTML...", o "Não foi possível abrir o HTML. Tente baixar o arquivo.", o script das âncoras `#...` (no `srcdoc`, elas abririam o Conversa dentro do quadro) e o "Ver fonte"/"Ver página".

O doc 03 §7.12 dá ao desktop duas saídas: o navegador padrão a partir de um arquivo temporário, ou uma visualização web embutida isolada. O Aylis não tem visualização web (doc 04), e a linha da 4.21 pede o navegador. Até aqui, o "Abrir" do HTML e dos do Office (4.10) salvava o arquivo na `Downloads\Conversa` e o abria de lá.

A junção da rodada 2 deixou uma pendência para este lote: a cópia em `cache\abertos` que vai para o programa do sistema (a do visualizador de PDF, e a do "Abrir" do HTML e do Office) tinha de levar o mesmo `Zone.Identifier` com `ZoneId=3` que o "Baixar" da 4.10 põe, sem a URL assinada (registro `2026-11-15-02`). O vídeo da 4.11 já usava o `copia_para_abrir`, com a marca.

## O que foi feito
- **O "Abrir" do HTML (`app/rust/src/telas/arquivos/ligacao.rs`):**
  - o `abrir(ui, identificador, nome, tipo)` baixa pelo cache (fora da tela, se ainda não está), faz a cópia para abrir (`copia_para_abrir`: `cache\abertos\<identificador>\<nome>`, com a marca da internet) e a entrega ao programa do sistema (`AppLink::open_app`): o HTML abre no navegador padrão, num `file://`;
  - o programa recebe só o caminho do arquivo: nada do endereço do servidor, da URL assinada nem do token, e o app não tem cookies; o navegador dá ao `file://` uma origem só dele, como o `iframe` sem o `allow-same-origin` do web;
  - o nome é o do `nome_para_abrir` com a extensão do conteúdo (o campo novo `extensao` do `ArquivoDaBolha`, em `telas/chat/midia.rs`): a cópia sempre termina na extensão do tipo. O `relatorio.hta` (o que o Windows roda) com a extensão `html` abre como `relatorio.hta.html`, no navegador, e por isso o "Abrir" não pede a confirmação do tipo perigoso; o `.htm` continua `.htm`;
  - nada vai para a pasta do "Baixar"; o segundo "Abrir" usa a mesma cópia, sem baixar de novo;
  - o anexo que não vem é o "Não foi possível baixar" da 4.10; o programa do sistema que não abre é o aviso "Não foi possível abrir" com o texto do visualizador do web (`texto_de_nao_abriu`, em `telas/arquivos/mod.rs`): "Não foi possível abrir o HTML. Tente baixar o arquivo." no HTML e "Não foi possível abrir o arquivo. Tente baixar." nos do Office;
  - os do Office (`.docx`, `.xlsx`, `.pptx`) passam pelo mesmo caminho até a 4.25. O `Depois::Abrir` (salvar na pasta e abrir) saiu: o `salvar` só serve ao "Baixar" e ao "Salvar como…".
- **A marca da internet em `cache\abertos` (a pendência da junção):** o visualizador de PDF (`telas/visualizador_pdf/ligacao.rs`) faz a cópia pelo `copia_para_abrir`, como o vídeo e o HTML: o "Abrir no programa do sistema" dele entrega o arquivo com o `ZoneId=3`, sem o `HostUrl`. O cache continua sem a marca.
- **`app/locales/pt-BR.json`:** "Não foi possível abrir o HTML. Tente baixar o arquivo." e "Não foi possível abrir o arquivo. Tente baixar." (os do web).
- **Não se aplica no desktop:** o "Ver fonte"/"Ver página" (o navegador tem o dele, o Ctrl+U) e o script das âncoras (no `file://`, as âncoras `#...` rolam na própria página). O "Carregando HTML..." não tem lugar: o HTML não tem janela no app, e o download segue fora da tela, como o do "Baixar".

## Como foi verificado
- **`app/rust/tests/html_isolado.rs` (novo, 3 sem janela),** com o banco em memória, o cache numa pasta temporária e o servidor, o armazenamento, o socket e o programa do sistema falsos (o `ProgramaFalso` anota o `open_app` e o `open_url` e não abre nada: nenhum navegador abre):
  - `o_html_abre_no_navegador_pela_copia_temporaria_sem_o_token_nem_o_endereco`: mostrar a linha não baixa; o "Abrir" entrega ao programa só o caminho absoluto da cópia em `cache\abertos`, com os bytes do anexo e o `Zone.Identifier` com `[ZoneTransfer]` e `ZoneId=3`, sem `Url` nem `http`; o cache sem a marca; o argumento sem o token do `login.json`, sem `://`, `?`, `X-Amz`, `Authorization` nem `Bearer`, e o arquivo sem o token; nenhum `open_url`; sem aviso nem confirmação; a pasta do "Baixar" nem existe; o segundo "Abrir" entrega a mesma cópia, com um download só;
  - `o_nome_que_roda_algo_abre_como_html_sem_a_confirmacao_e_o_htm_fica_htm`: o `relatorio.hta` com a extensão `html` abre como `relatorio.hta.html`, com a marca e sem a confirmação; o `antigo.htm` abre como `antigo.htm`;
  - `o_que_nao_baixa_e_o_navegador_que_nao_abre_avisam_e_o_invalido_fica_sem_o_abrir`: o anexo que o servidor não tem é o "Não foi possível baixar" com "Anexo não encontrado", sem nada aberto; o navegador que recusa é o "Não foi possível abrir" com o texto do web, e a cópia fica pronta, com a marca; o identificador que não casa fica sem o "Abrir" e sem pedido.
- **`app/rust/tests/baixar_arquivos.rs`:** o teste do "Abrir" do `.docx` passou a `o_abrir_entrega_a_copia_para_abrir_ao_programa_do_sistema_sem_aviso`: a cópia em `cache\abertos` com a marca, nada na pasta do "Baixar", o texto do web na recusa e um download só.
- **`app/rust/tests/visualizador_pdf.rs`:** a cópia do visualizador de PDF com a marca (`ZoneId=3`, sem `Url`) e o cache sem ela.
- **`telas/arquivos/mod.rs` (1 de unidade):** o texto do que não abre, por tipo.
- `cargo test -p conversa --no-fail-fast`: 307 passam, 26 ignorados (as fotos e o que espera o servidor de desenvolvimento) e 1 falha fora do assunto, intermitente: o `as_bolhas_mostram_o_texto_como_foi_escrito` do `mensagens_do_chat` (a bolha de duas linhas medida com uma, com a máquina carregada pelos outros lotes), que passou 3 de 3 sozinho e 3 de 3 com o binário dele. `cargo fmt --check`, `cargo clippy -p conversa --all-targets -- -D warnings` e o *clippy* de produção sem `unwrap`/`expect`/`panic` limpos.
- **Provocações: 12 de 12 pegas** (o `html_isolado`, o `baixar_arquivos` e o `visualizador_pdf`): o nome sem a extensão do tipo; a cópia sem a marca (no `copia_para_abrir`, e pelo `com_o_nome` direto no HTML e no visualizador de PDF); o texto do Office no HTML e o texto do HTML trocado; o caminho antigo do aviso da pasta `Downloads` na recusa; o HTML no visualizador de PDF; a extensão do conteúdo vazia; a falha do download sem aviso; o "Abrir" no identificador inválido; o `open_url` no lugar do `open_app`. Três trechos com acento não foram achados na primeira passada (o PowerShell 5.1 leu o script como ANSI) e rodaram de novo num script com BOM.
- Sem foto: nada mudou no visual (a linha do arquivo é a da 4.10; o aviso é o diálogo de sempre).

## Decisões
- **O navegador padrão, não uma visualização embutida:** o Aylis não tem visualização web, e o navegador já isola o `file://`. O que o arquivo carrega da internet (imagens, scripts) é o que qualquer HTML baixado carrega; o navegador não lê os outros arquivos do cache pelo `file://` (cada arquivo é a sua origem).
- **A cópia temporária do cache, não a pasta `Downloads`:** "a partir de um arquivo temporário", como pede o doc 03; ela sai com o anexo (a cota) e no fim da sessão. Quem quer guardar usa o "Baixar".
- **A extensão do tipo, sempre:** o tipo da linha vem do campo `extensao` (ou do nome), e o nome pode ser outro; a cópia com a extensão do tipo nunca abre como programa, e o "Abrir" fica sem a confirmação.

## Pendências / próximos passos
- A 4.25 troca o "Abrir" do `.docx` e do `.xlsx` pelo `DocViewer` do app; o `.pptx` continua por este caminho.
- O navegador de verdade abrindo o arquivo fica para a conferência da Etapa 4 (4.26, a segurança: "HTML sem token"); nenhum teste o abre.

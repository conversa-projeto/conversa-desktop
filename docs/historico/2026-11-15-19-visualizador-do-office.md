# 2026-11-15 · 19 · Etapa 4.25: o visualizador do Office

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.25; FC-427; ANX-16 (doc 03); E6 e doc 04 §3.3 (o `DocViewer` do Aylis); a 4.10 (o "Abrir"), a 4.18 (o visualizador de PDF, registro `2026-11-15-09`) e a 4.21 (a cópia para abrir)
- **Branch:** `lote/2026-11-15-r3-b`
- **Commits:** `64b64d2` (o visualizador do Office); a marca no `TODO.md` no commit seguinte

## Contexto
O web abre o `.docx`, o `.xlsx` e o `.pptx` no `VisualizadorOffice.vue`, por cima da tela inteira: a barra com o nome, a página ou o slide (no Word e no PowerPoint), o zoom, o "Baixar" e o "Fechar (Esc)"; "Baixando arquivo..." e "Preparando o documento..." enquanto lê; "Não foi possível abrir o arquivo. Tente baixar." quando não lê.

O `DocViewer` do Aylis (a *feature* `docview`, que entrou na 4.18) lê as planilhas (XLSX, XLS, ODS, CSV, com as abas embaixo) e o texto do DOCX e do ODT (parágrafos, títulos e tabelas, sem imagens); o PPTX ele não lê. A linha pede o `DocViewer` para as planilhas e o texto, e o programa do sistema para o PPTX e o resto (E6). Até aqui, o "Abrir" dos três ia ao programa do sistema pela cópia para abrir da 4.21.

## O que foi feito
- **`app/forms/visualizador_office/visualizador_office.json` (o `frmVisualizadorOffice` novo, `auto_create: false`, registrado no `Conversa.aylisproj`),** no molde do de PDF:
  - o fundo `fundo_visualizador_midia`;
  - a barra (`pnlTopoOffice`, 48 px, `menu_lateral`) com o nome (`lblNomeOffice`), o "Baixar", o "Abrir no programa do sistema" (`material:open_in_new`) e o "Fechar (Esc)", nos estilos do tema da 4.18;
  - o `DocViewer` (`docOffice`, escondido até ler) e a pílula do estado (`pnlEstadoOffice`, "Preparando o documento..." ou o erro).
- **`app/rust/src/telas/visualizador_office/mod.rs` (novo):** o `abre_no_app` (o `.docx` e o `.xlsx`) e os textos do web.
- **`app/rust/src/telas/visualizador_office/ligacao.rs` (novo):**
  - **a entrada, `abrir(ui, nucleo, arquivo, nome, nome_da_copia, ao_baixar)`**: o visualizador dentro da janela principal, por cima de tudo (`align: contents`), um de cada vez, com o foco no "Fechar"; a cópia para abrir (`copia_para_abrir`, em `cache\abertos`, com a extensão do tipo e a marca da internet) sai num `spawn_blocking` e volta por `post_to`; o `DocViewer` a lê (ele escolhe o formato pela extensão);
  - o `abriu` (o `on_load`) mostra o documento e põe o foco nele; o `nao_abriu` (o `on_error`, ou a cópia que não saiu) mostra o texto do web, e o "Abrir" fica: o programa do sistema pode ler o que o `DocViewer` não lê;
  - o "Abrir no programa do sistema" é o `abrir_a_copia` da 4.21 (o `AppLink::open_app`; a recusa é o aviso com o texto do web);
  - o `fechar` devolve o foco a quem o tinha.
- **`app/rust/src/forms/visualizador_office/visualizador_office.rs` (novo):** o `Data` (o `ao_baixar` e a cópia) e os handlers; o Esc fecha, e as letras e o espaço que o `DocViewer` não usou ficam (não vão ao campo do chat, por baixo).
- **`app/rust/src/telas/arquivos/ligacao.rs`:** o "Abrir" do `.docx` e do `.xlsx` vai ao `abrir_o_documento` (o download pelo cache, fora da tela, e o visualizador, com o "Baixar" da linha); o do `.pptx` continua na cópia para abrir no programa do sistema; o `abrir_a_copia` passou a `pub(crate)`.
- **`app/rust/src/telas/principal/ligacao.rs`:** o fim da sessão fecha também este visualizador.
- **`app/rust/src/telas/mod.rs`** (o `pub mod visualizador_office`) e **`app/rust/src/telas/chat/midia.rs`** (só a documentação do `TipoDoArquivo::abre`).
- **`app/locales/pt-BR.json`:** "Preparando o documento..." (o do web).
- **O gerado (`aylis-tool generate`):** `app/code-sync.json` e `app/rust/generated/` (o form).
- **`docs/design/cores.md`:** a entrada da 4.25 (as cores do de PDF; sem cor nova).
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-59 (o `DocViewer` mostra do Office só o conteúdo cru: o texto do DOCX sem imagens, formatação nem páginas; os valores da planilha sem formatação; o PPTX não), com o contorno.
- **`app/rust/tests/baixar_arquivos.rs`:** o teste do "Abrir" do `.docx` (da 4.21, que ia ao programa do sistema) passou a `o_abrir_do_docx_mostra_o_visualizador_do_office_e_o_abrir_dele_entrega_a_copia`: o visualizador lê a cópia para abrir (o `.docx` desse teste é só o começo de um ZIP: o texto do web), e o "Abrir" dele entrega a cópia ao programa do sistema, sem aviso e sem nada na pasta; o programa que não abre é o aviso.

## Como foi verificado
- **`app/rust/tests/visualizador_office.rs` (novo, 2 sem janela e 1 foto),** com o banco em memória, o cache e a pasta do "Baixar" numa pasta temporária, o servidor, o armazenamento, o socket e o programa do sistema falsos (o abridor falso guarda o caminho e não abre nada). Os arquivos do Office são feitos no teste, num ZIP sem compressão (o CRC-32 à mão, sem dependência nova): a planilha mínima que o `calamine` lê (as abas "Vendas" e "Resumo") e o `word/document.xml` do texto:
  - `a_planilha_e_o_texto_abrem_no_app_pela_copia_para_abrir`: o `.xlsx` abre no visualizador por cima da janela, com as duas abas e sem erro, lido da cópia para abrir (`cache\abertos`, com o `Zone.Identifier` `ZoneId=3` e sem a URL); a pílula some, a barra tem o nome (com a dica), o "Baixar", o "Abrir" e o "Fechar", e o foco vai ao documento; nada vai ao programa do sistema nem à pasta do "Baixar", e o anexo baixa uma vez; as letras e o espaço não chegam ao campo do chat; o Esc fecha e devolve o foco ao campo. O `.docx` abre no mesmo visualizador (o texto, sem abas); o "Abrir" entrega a cópia ao programa do sistema, sem aviso; o "Baixar" é o da linha (a pasta, a marca e o aviso, do cache); o "Fechar" fecha; o fim da sessão fecha o que estiver aberto;
  - `o_pptx_vai_ao_programa_do_sistema_e_o_estragado_mostra_o_texto_do_web`: o `.pptx` vai ao programa do sistema pela cópia para abrir (com a marca), sem o visualizador nem aviso; o `.xlsx` estragado mostra "Não foi possível abrir o arquivo. Tente baixar.", sem o documento, com o "Abrir" (o programa do sistema pode ler) e o foco no "Fechar"; o programa que não abre é o aviso com o mesmo texto; o que saiu do cache mostra o mesmo texto, sem o "Abrir" (não há cópia) e, sem quem baixe, sem o "Baixar";
  - `fotos_do_visualizador_do_office` (ignorado): `target/fotos/visualizador-office-planilha.png` e `target/fotos/visualizador-office-texto.png`, conferidas: a barra do de PDF com o nome à esquerda e os três botões à direita; a planilha com o cabeçalho das colunas, os números das linhas e as abas embaixo (a escolhida com a borda da `primaria`); o texto com o título, os parágrafos e a tabela.
- **`telas/visualizador_office` (2 testes de unidade):** só o `.docx` e o `.xlsx` abrem no app (o `.pptx`, o PDF, o HTML, o `.odt`, o `.doc`, o `.xls`, o vazio e a extensão maiúscula não); os textos são os do web.
- `cargo test -p conversa --no-fail-fast`: 318 passam, 28 ignorados (as fotos e o que espera o servidor de desenvolvimento), nenhum falha (o `baixar_arquivos`, o `html_isolado` e o `visualizador_pdf` inclusive). `cargo fmt --check`, o `cargo clippy -p conversa --all-targets -- -D warnings` e o *clippy* de produção sem `unwrap`/`expect`/`panic` limpos.
- **Provocações: 15 de 15 pegas:**
  - nas regras: o `.xlsx` trocado pelo `.xls` no `abre_no_app`;
  - no despacho: o "Abrir" que nunca vai ao visualizador; o visualizador sem o "Baixar" da linha;
  - no visualizador: o nome sem a dica; o "Abrir" escondido com a cópia pronta; a pílula que não some ao abrir; o foco que não vai ao documento; o texto de "preparando" no lugar do erro; o `DocViewer` lendo o arquivo do cache (sem a cópia, sem a extensão nem a marca); o "Abrir" com o texto do PDF; a cópia que não sai e não mostra o erro (pega pelo caso do que saiu do cache, escrito nesta rodada); o foco que não volta ao fechar (pego pela volta ao campo, escrita nesta rodada);
  - no form: as letras que passam ao campo do chat (pego pelas letras, escrito nesta rodada); o Esc que não fecha;
  - na sessão: o fim da sessão que não fecha o visualizador.

## Decisões
- **Um form próprio, como o `VisualizadorOffice.vue` do web**, no molde do de PDF, sem a página e sem os botões do zoom: o `DocViewer` não pagina o texto (IR-59), as planilhas têm as abas dele (o web também deixa o Excel com os controles dele), e o zoom é a roda com o Ctrl do próprio `DocViewer`. O web pagina o Word e o PowerPoint (o `@silurus/ooxml`) e tem o zoom em botões.
- **Só o `.docx` e o `.xlsx` no app:** dos três do Office que têm o "Abrir" (o `formatoOffice` do web), são os que o `DocViewer` lê. O `.pptx` vai ao programa do sistema, pela cópia para abrir da 4.21 (E6). Os outros (o `.odt`, o `.xls`, o `.doc`) não têm o "Abrir", como no web.
- **O "Baixando arquivo..." do web** não tem lugar: o download segue fora da tela, como o do PDF, e o visualizador abre com o arquivo no cache.
- **O erro do `DocViewer` não aparece:** ele traz o caminho, com o nome do anexo (IR-53); a tela mostra o texto do web e o registro só diz que não abriu.

## Pendências / próximos passos
- A IR-59: o DOCX com imagens, formatação e páginas (com a página na barra, como no PDF), a planilha com a formatação, e o `.pptx` no visualizador.
- Os botões do zoom do Word (o web tem o −, o número e o +): o `DocViewer` tem a propriedade `zoom`, mas não avisa quando a roda com o Ctrl a muda (como no PDF, IR-49); entram junto com as páginas da IR-59.

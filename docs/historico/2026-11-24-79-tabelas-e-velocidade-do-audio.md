# 2026-11-24 · 79 · Etapas 7.32 e 9.8: tabelas CSV e TSV e velocidade do áudio

- **Fluxo:** Ações sobre mensagens (etapa 7); também Extras e distribuição (etapa 9), pela 9.8
- **Tipo:** código
- **Itens:** `TODO.md` 7.32 (FC-529, MSG-26) e 9.8 (FC-422, ANX-18; IR-09)
- **Branch:** `rajada/2026-11-24-1-w09` (da `rajada/2026-11-24-base`, `3235f83`; rajada 1, agente w09)
- **Commits:** 7.32: `fa1b02d` (o código, os testes e este registro); as marcas no `TODO.md` no seguinte

## Contexto
**7.32.** O web mostra o bloco ```` ```csv ```` / ```` ```tsv ```` como tabela (o "terceiro visual" do bloco de código, ao lado do Markdown e do Mermaid), com o "Copiar" copiando os dados originais, e o texto colado que é uma tabela (do Excel, do Sheets, um CSV) entra no campo já como esse bloco (`utils/tabelaCsv.ts`, `MessageInput.vue` `aoColarNoChat`, `MessageContent.vue`). O Kotlin porta as mesmas regras (`core/model` `TabelaCsv.kt`) e desenha a grade direto, sem passar por Markdown. Aqui, o colar (4.15) já cercava o código, mas a tabela entrava como texto.

## O que foi feito
### 7.32 Tabelas CSV e TSV
- **`crates/conversa-modelo/src/tabela_csv.rs`** (novo; `pub mod tabela_csv` no `lib.rs`): o porte do `tabelaCsv.ts` / `TabelaCsv.kt`, sem `regex`:
  - `eh_linguagem_tabela` (`csv`/`tsv`, sem diferença de maiúsculas);
  - `ler_tabela` (as aspas do CSV, a aspa dobrada, a quebra dentro das aspas; o `\r\n` e o `\r` sozinho terminam a linha; a linha só de espaços sai);
  - `separador_csv` (o `;` do Excel em português ou a vírgula; no empate, o que der mais colunas na primeira linha);
  - `eh_numero_de_tabela` (o `[-+]?(R\$\s*)?\d[\d.,\s]*%?` do web, com os espaços não separáveis do Kotlin);
  - `montar_tabela` → `TabelaDeDados` (cabeçalho, corpo completado, colunas à direita), como o Kotlin;
  - `tabela_para_markdown` (GFM, como o web), para o `Markdown` do Aylis, que já desenha tabelas (`aylis-markdown`, `Options::ENABLE_TABLES`). Diferenças do web, de propósito: a pontuação ASCII vai toda escapada (a mesma regra da bolha, W1; o CommonMark aceita a barra antes de qualquer uma) e a quebra dentro da célula vira espaço (o web põe `<br>`, mas o `Markdown` do Aylis deixa o HTML de fora e as duas linhas se colariam);
  - `parece_tabela` → `TabelaColada` (duas linhas ou mais com as mesmas colunas, no mínimo duas; o tab primeiro; com `;`/vírgula, nada de cerca de crases, de cara de código nem de célula começando com espaço).
- **`crates/conversa-modelo/src/parece_codigo.rs`:** o `colagem_de_texto` olha a tabela **antes** do longo e do código (a ordem do web): a tabela colada entra como o bloco ```` ```tsv ```` / ```` ```csv ```` (a cerca do `cerca_de_codigo`, numa linha própria se o campo já tem texto), mesmo com mais de 10 linhas. O web põe a peça de código no campo (não abre a janela "Inserir código"); aqui o campo é o simplificado (FC-416), e o bloco cercado é a peça. O `colar.rs` do chat não mudou (só o comentário): ele já põe o `Colagem::Codigo` no campo.

## Como foi verificado
- **Sem build** (rajada 1: ninguém compila; o agente do build compila depois). Só o `rustfmt --edition 2024` nos arquivos escritos.
- Testes escritos (sem rodar):
  - `tabela_csv.rs` (`testes`): os casos do `TabelaCsvTest.kt` e do `tabelaCsv.test.ts`, um a um (`separa_linhas_e_celulas_e_ignora_linhas_vazias`, `respeita_aspas_aspas_duplas_e_quebra_de_linha_dentro_delas`, `separador_do_csv_ponto_e_virgula_do_excel_ou_virgula`, `cabecalho_linhas_curtas_completadas_e_numeros_a_direita`, `numeros_reais_e_porcentagem_ficam_a_direita`, `a_tabela_em_markdown_tem_o_cabecalho_o_alinhamento_e_as_linhas_completadas`, `os_caracteres_de_markdown_aparecem_como_sao`, `texto_com_tabs_copiado_do_excel_vira_tsv_e_csv_com_ponto_e_virgula_ou_virgula`, `nao_pega_frases_uma_linha_so_colunas_diferentes_nem_codigo`, `linguagem_de_tabela`), com casos a mais (a linha só de espaços, o `\r` sozinho, a aspa no meio, o empate do separador, as pontas aparadas, o CRLF dentro da célula);
  - `parece_codigo.rs`: `a_tabela_colada_vai_cercada_com_tsv_ou_csv_antes_do_codigo_e_do_longo` (o Excel com CRLF, o CSV no campo com texto, a longa, a frase com vírgula). Os testes de antes do colar continuam valendo (nenhum texto deles é tabela: conferido à mão).
- Provocações: não feitas (rajada sem build).

## Decisões
- O desenho da tabela vai pelo `Markdown` do Aylis (o caminho do web), não por uma grade própria (o do Kotlin): o `Markdown` já desenha tabela GFM com o alinhamento, e o bloco ```` ```md ```` da 7.14 vai usar o mesmo controle. O `montar_tabela` fica para quem quiser a grade (o `DataGrid`) ou o "Copiar" por colunas.

## Pendências / próximos passos
- **7.32, linha 2 (o visual na bolha):** fica `[ ]` ⛔ até a 7.14 (o bloco de código na bolha: o cabeçalho com a linguagem, o "Copiar" e o "Expandir"; hoje a bolha mostra o texto inteiro escapado, sem blocos). Com ela, o bloco `csv`/`tsv` ganha o "Visualizar" com o `Markdown` do `tabela_para_markdown`, a rolagem horizontal e o "Copiar" com o `conteudo` original. A colagem da mesma linha está feita.

## Para o agente do build
- **Compilar:** `conversa-modelo` (o módulo novo e o `parece_codigo.rs`) e o `conversa` (só comentário no `colar.rs`).
- **APIs de que não tenho certeza:** `str::strip_prefix(['-', '+'])` (o `Pattern` de `[char; N]`); o `then(|| …)` que move a `String` no `parece_tabela`.
- **Testes a rodar:** `cargo test -p conversa-modelo tabela_csv parece_codigo`; e o `app/rust/tests/colar.rs` (o texto dele não é tabela, mas a ordem da colagem mudou).
- **Fotos:** nenhuma tela nova na 7.32.

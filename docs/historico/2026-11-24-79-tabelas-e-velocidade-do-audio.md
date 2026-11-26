# 2026-11-24 · 79 · Etapas 7.32 e 9.8: tabelas CSV e TSV e velocidade do áudio

- **Fluxo:** Ações sobre mensagens (etapa 7); também Extras e distribuição (etapa 9), pela 9.8
- **Tipo:** código
- **Itens:** `TODO.md` 7.32 (FC-529, MSG-26) e 9.8 (FC-422, ANX-18; IR-09)
- **Branch:** `rajada/2026-11-24-1-w09` (da `rajada/2026-11-24-base`, `3235f83`; rajada 1, agente w09)
- **Commits:** 7.32: `fa1b02d` (o código, os testes e este registro) e `d1e4c0c` (as marcas no `TODO.md`); 9.8: `7d20e84` (o código, os testes, o doc 09 e este registro) e as marcas no `TODO.md` no seguinte

## Contexto
**7.32.** O web mostra o bloco ```` ```csv ```` / ```` ```tsv ```` como tabela (o "terceiro visual" do bloco de código, ao lado do Markdown e do Mermaid), com o "Copiar" copiando os dados originais, e o texto colado que é uma tabela (do Excel, do Sheets, um CSV) entra no campo já como esse bloco (`utils/tabelaCsv.ts`, `MessageInput.vue` `aoColarNoChat`, `MessageContent.vue`). O Kotlin porta as mesmas regras (`core/model` `TabelaCsv.kt`) e desenha a grade direto, sem passar por Markdown. Aqui, o colar (4.15) já cercava o código, mas a tabela entrava como texto.

**9.8.** O web tem o botão de velocidade em cada player de áudio (`AudioPlayerGravacao.vue`, `AudioPlayerArquivo.vue`): 1x → 1,5x → 2x → 3x → 1x, a mesma para todos os áudios, guardada no `localStorage` (`conversa.velocidadeAudio`), pelo `playbackRate` do navegador, que preserva o tom. O `AudioPlayer` do Aylis não tem velocidade (IR-09, doc 09).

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

### 9.8 Velocidade do áudio
- **`crates/conversa-modelo/src/audio.rs`:** `VELOCIDADES_DO_AUDIO` (1; 1,5; 2; 3), `velocidade_valida` (a guardada só vale se é do botão; senão 1x), `proxima_velocidade` e `rotulo_da_velocidade` ("1,5x", com a vírgula, como o `rotuloVelocidade` do web).
- **`crates/conversa-sessao/src/preferencias.rs`:** `Preferencias::velocidade_do_audio` (`Option<f64>`, `serde(default)`), logo depois da `saida_dos_sons`: "no aparelho" = as preferências deste computador, para todas as contas (como o `localStorage` do web).
- **`crates/conversa-dados/src/nucleo.rs`:** `Nucleo::velocidade_do_audio()` e `definir_velocidade_do_audio(v)`, o mesmo jeito da mídia só ao clicar (4.22): vale na hora (os bits do `f64` num `AtomicU64`), grava fora da thread de quem chama com o valor de quando grava, e a que não é do botão vira 1x. Os caminhos completos (`std::sync::atomic::AtomicU64`, `conversa_modelo::audio::velocidade_valida`) para não mexer nos `use` do arquivo, que é de muitos.
- **`crates/conversa-midia`:**
  - `velocidade.rs` (novo): a `FonteAcelerada` (o contorno da IR-09) e a `VelocidadeCompartilhada`. WSOLA: janelas de 30 ms (Hann periódica, metade sobreposta), a próxima tirada a cada `passo × velocidade` e escolhida, até ±10 ms, pela maior correlação (em mono, um quadro sim, um não) com a continuação natural da anterior; em 1x, a fonte passa direto; a volta a 1x solta o que já foi lido a partir da emenda (a cauda da última janela mais a subida que faltava dão a própria amostra); a busca recomeça; o fim solta a cauda e acaba;
  - `player.rs`: o `Tocador::definir_velocidade` (padrão: nada); o `AbridorDoSistema` põe a `FonteAcelerada` na frente da fonte; o `TocadorDoSistema` converte a posição do `AudioPlayer` (o que saiu no alto-falante) para o tempo do arquivo (a base da última busca mais o tocado vezes a velocidade) e, na troca, busca o ponto de agora; o `PlayerAudio::definir_velocidade`/`velocidade`: vale para o que toca e para os que abrirem depois;
  - `falso.rs`: o `AbridorFalso::velocidade()` e o `avancar` na velocidade (em 2x, o arquivo anda o dobro do relógio do teste).
- **App:**
  - `app/forms/chat/chat.json`: os botões `btnVelocidadeOutro` e `btnVelocidadePropria` ("1x", dica "Velocidade", à direita da onda, 34 px, estilo `velocidade_audio`), no `lytTocadorOutro`/`lytTocadorPropria` do modelo do áudio, entre a roda e a onda (nada renomeado nem reordenado);
  - `app/themes/conversa-claro.json`: o estilo `Button.velocidade_audio` (a pílula cinza do web: `item_pressionado`, texto `texto_secundario`, fonte `transcricao` de 11), logo depois do `tocar_audio_nao_ouvido`;
  - `app/rust/src/telas/chat/audio.rs`: a peça `velocidade` nas `PecasDoAudio`; o `mostrar_a_situacao` põe o rótulo da velocidade de agora; o clique (`ui.on`, como o do tocar) chama o `trocar_a_velocidade` (a próxima no núcleo, no player, e o `atualizar` refaz os botões à vista); o `player(ui)` acerta a velocidade do núcleo a cada uso (o primeiro áudio da abertura já toca na guardada);
  - `app/locales/pt-BR.json`: "Velocidade".

## Como foi verificado
- **Sem build** (rajada 1: ninguém compila; o agente do build compila depois). Só o `rustfmt --edition 2024` nos arquivos escritos.
- Testes escritos (sem rodar):
  - `tabela_csv.rs` (`testes`): os casos do `TabelaCsvTest.kt` e do `tabelaCsv.test.ts`, um a um (`separa_linhas_e_celulas_e_ignora_linhas_vazias`, `respeita_aspas_aspas_duplas_e_quebra_de_linha_dentro_delas`, `separador_do_csv_ponto_e_virgula_do_excel_ou_virgula`, `cabecalho_linhas_curtas_completadas_e_numeros_a_direita`, `numeros_reais_e_porcentagem_ficam_a_direita`, `a_tabela_em_markdown_tem_o_cabecalho_o_alinhamento_e_as_linhas_completadas`, `os_caracteres_de_markdown_aparecem_como_sao`, `texto_com_tabs_copiado_do_excel_vira_tsv_e_csv_com_ponto_e_virgula_ou_virgula`, `nao_pega_frases_uma_linha_so_colunas_diferentes_nem_codigo`, `linguagem_de_tabela`), com casos a mais (a linha só de espaços, o `\r` sozinho, a aspa no meio, o empate do separador, as pontas aparadas, o CRLF dentro da célula);
  - `parece_codigo.rs`: `a_tabela_colada_vai_cercada_com_tsv_ou_csv_antes_do_codigo_e_do_longo` (o Excel com CRLF, o CSV no campo com texto, a longa, a frase com vírgula). Os testes de antes do colar continuam valendo (nenhum texto deles é tabela: conferido à mão).
  - 9.8: `audio.rs` do modelo (`a_velocidade_passa_de_1x_a_3x_e_volta_e_o_rotulo_tem_a_virgula`); `velocidade.rs` do `conversa-midia` (`em_1x_a_fonte_passa_direto`; `em_2x_o_som_dura_a_metade_com_o_mesmo_tom`, que conta as passagens por zero de um seno de 440 Hz: o tom continua 440 Hz, e não 880; `em_1_5x_e_3x_dura_o_que_deve_em_estereo`; `a_busca_recomeca_e_a_troca_de_velocidade_vale_na_proxima_leitura`; `a_velocidade_estranha_vira_1x_e_a_grande_fica_em_4x`); `crates/conversa-midia/tests/player.rs` (`a_velocidade_vale_para_o_que_toca_e_para_os_proximos`); `crates/conversa-dados/tests/velocidade_do_audio.rs` (novo: `a_velocidade_vale_na_hora_e_sobrevive_a_reabrir`, `a_velocidade_estranha_vira_1x_e_sem_preferencias_vale_ate_fechar`); `app/rust/tests/audio_no_chat.rs` (`a_velocidade_passa_de_1x_a_3x_vale_para_todos_e_fica_guardada`: os rótulos dos três áudios à vista, o que toca troca na hora, o tempo anda na velocidade, o próximo abre na de agora, e a escolha chega ao `preferencias.json`).
- Provocações: não feitas (rajada sem build).

## Decisões
- O desenho da tabela vai pelo `Markdown` do Aylis (o caminho do web), não por uma grade própria (o do Kotlin): o `Markdown` já desenha tabela GFM com o alinhamento, e o bloco ```` ```md ```` da 7.14 vai usar o mesmo controle. O `montar_tabela` fica para quem quiser a grade (o `DataGrid`) ou o "Copiar" por colunas.

- 9.8: o tom preservado vem de um WSOLA próprio no `conversa-midia` (sem dependência nova), e não de uma biblioteca: as de *time-stretch* em Rust são poucas, e as boas (o Rubber Band) são GPL. Fica até a IR-09 entrar no Aylis. A troca no meio do áudio busca o ponto de agora (a conta da posição recomeça nele), o que corta ~250 ms da fila: aceitável para um clique.
- 9.8: a velocidade mora no núcleo (nas preferências do computador), e não no `sync_estado` da conta: o web a guarda no navegador, para todas as contas.

## Pendências / próximos passos
- **7.32, linha 2 (o visual na bolha):** fica `[ ]` ⛔ até a 7.14 (o bloco de código na bolha: o cabeçalho com a linguagem, o "Copiar" e o "Expandir"; hoje a bolha mostra o texto inteiro escapado, sem blocos). Com ela, o bloco `csv`/`tsv` ganha o "Visualizar" com o `Markdown` do `tabela_para_markdown`, a rolagem horizontal e o "Copiar" com o `conteudo` original. A colagem da mesma linha está feita.

## Para o agente do build
- **Compilar:** `conversa-modelo` (o módulo novo e o `parece_codigo.rs`) e o `conversa` (só comentário no `colar.rs`).
- **APIs de que não tenho certeza:** `str::strip_prefix(['-', '+'])` (o `Pattern` de `[char; N]`); o `then(|| …)` que move a `String` no `parece_tabela`.
- **Testes a rodar:** `cargo test -p conversa-modelo tabela_csv parece_codigo`; e o `app/rust/tests/colar.rs` (o texto dele não é tabela, mas a ordem da colagem mudou).
- **Fotos:** nenhuma tela nova na 7.32.

### 9.8
- **Compilar:** `conversa-modelo`, `conversa-sessao`, `conversa-dados`, `conversa-midia` e o `conversa`, depois de gerar o código do `chat.json` (os botões `btnVelocidadeOutro` e `btnVelocidadePropria` entram no `FrmChatComponents`).
- **APIs de que não tenho certeza:** a `font_weight: "semibold"` e as `margins` no `Button` (outros `Button` do form usam); o `aylis_media::AudioSource` como objeto (`Box<dyn AudioSource>`, sem `Send`, criado dentro do `AudioOpener`); a `AudioPlayer::position()` logo depois de uma `seek` (até a thread do áudio pegar a busca, ela soma o tocado de antes: uns milissegundos de posição errada); o `Vec::drain(..n)` sem usar o retorno.
- **Testes a rodar:** `cargo test -p conversa-modelo audio`, `-p conversa-midia` (o `velocidade.rs` e o `tests/player.rs`), `-p conversa-dados --test velocidade_do_audio`, `-p conversa --test audio_no_chat`. O `em_2x_o_som_dura_a_metade_com_o_mesmo_tom` e o de 1,5x/3x têm folga de 50 ms na duração e 3% no tom; se falharem por pouco, olhar a busca (`BUSCA_S`) antes de afrouxar.
- **Fotos:** o `fotos_dos_audios` (ignorado, `audio_no_chat.rs`) já desenha os players: rodar e conferir o botão "1x" à direita da onda (a largura da onda diminui 36 px; ver se a pílula ficou centrada e legível nos dois lados da bolha).
- **Ouvir (👤):** a voz em 2x e 3x sem o tom de esquilo é a linha **Teste:** da 9.8, que fica para uma pessoa.

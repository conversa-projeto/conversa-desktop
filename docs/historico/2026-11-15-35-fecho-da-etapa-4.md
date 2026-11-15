# 2026-11-15 · 35 · Etapa 4.26: fecho da Etapa 4 (F3)

- **Fluxo:** Anexos e mídia (etapa 4); cita "Aylis (antes Iron)" (os contornos da 4.1, sem mudança no Aylis)
- **Tipo:** correção, teste e documentação
- **Itens:**
  - `TODO.md` 4.26 (as cinco linhas) e as duas linhas da 4.1 que não são trabalho no Aylis (o espaço no C: e os contornos);
  - Q.2 (segurança da F3) e Q.3; FC-958, FC-951, FC-950; S45; DSK-31;
  - IR-04, IR-07, IR-08, IR-11 e IR-12 (os contornos em uso);
  - doc 05 ("Desktop hoje" da F3) e doc 07 §7 (entrega da F3).
- **Branch:** `lote/2026-11-15-r4-c` (lote C da rodada 4; o quarto agente junta na `iron`)
- **Commits:** `166465f` (a correção do áudio, os testes, o doc 05 e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A Etapa 4 (anexos e mídia, a F3 do doc 07) termina com as rodadas 2, 3 e 4. A 4.26 pede o fecho: a segurança da etapa com o teste de cada ponto, a acessibilidade, a cobertura, o doc 05 e a entrega da F3. O pedido desta rodada juntou no mesmo bloco as duas linhas da 4.1 que não são trabalho no Aylis: conferir o espaço no C: e conferir, para cada IR da etapa sem commit no Aylis, o contorno em uso.

## O que foi feito

### A 4.1: o espaço no C:
O disco foi conferido no começo de cada bloco desta rodada (`df -h /c`), com o target comum dos três lotes:
- caiu a 9,5 GB e a 8,8 GB no bloco 2: só os executáveis de teste com mais de uma hora saíram de `target\debug\deps` (a exceção das regras dos lotes), 116 deles, e o disco voltou a 16 GB;
- no bloco 5 chegou a **347 MB** livres (o target comum passou de 41 a 49 GB com os três lotes compilando), sem executável velho para apagar: nenhum cargo deste lote rodou até o disco voltar a 20 GB (a limpeza dos outros lotes); no fim das provocações do bloco 5 esteve em 9,8 GB e voltou a 18 GB sem nada apagado daqui;
- nenhum `cargo clean`, nenhum target próprio.

### A 4.1: os contornos das IR sem commit no Aylis
Nenhuma das cinco IR da etapa tem commit autorizado no Aylis. Cada uma tem um contorno em uso, conferido no código e nos testes:

| IR | Contorno do doc 09 §2 | O que o app usa | Onde e com que testes |
|---|---|---|---|
| IR-11 (GIF e WebP animados) | o primeiro quadro | o mesmo: a miniatura do GIF é o primeiro quadro; o WebP vai como está, com o tamanho do cabeçalho | `crates/conversa-dados/src/imagens.rs` (4.7): `do_gif_animado_fica_o_primeiro_quadro`, `copiar_o_gif_da_o_primeiro_quadro_e_o_gif_inteiro`, `o_webp_vai_como_esta_com_o_tamanho_do_cabecalho` |
| IR-12 (visualizador de imagens) | abrir no programa do sistema | **outro, melhor**: um form do próprio app, o `frmVisualizador` (a galeria da conversa, o zoom no ponto do ponteiro, o arrasto, ←/→, a legenda, o Esc, o "Copiar imagem"); faltam a pinça e o girar | `app/rust/src/telas/visualizador/` (4.7, 4.23): `imagens_no_chat.rs` `o_visualizador_abre_na_imagem_com_a_galeria_sem_as_ocultas_e_as_teclas_e_o_mouse`, `copiar_imagem_pelo_ctrl_c_pelo_botao_e_pelo_menu_poe_a_imagem_inteira_na_area`, `fechar_pelo_botao_e_abrir_na_imagem_da_bolha_com_texto` (registros `2026-11-15-01`, `-18` e `-32`) |
| IR-08 (gravar comprimido) | WAV, ~11 MB por minuto | o mesmo: o WAV mono, gravado em trechos (pausar fecha o trecho; o contorno da IR-56 também), juntados no envio | `crates/conversa-midia/src/gravador.rs` (4.9): `juntar_os_trechos_poe_em_ordem_em_mono_e_soma_as_duracoes`, `ler_wav_recusa_o_que_nao_e_pcm_de_16_bits`, `o_microfone_so_fica_aberto_enquanto_o_trecho_grava`; `gravacao_no_chat.rs` `segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso` (registro `2026-11-15-12`) |
| IR-07 (WebM e Opus) | a `FonteOpus` do P4 no `AudioPlayer::open`, sem o `MediaPlayer` | o mesmo no áudio (4.8): a `FonteOpus` toca o WebM e o Ogg do navegador; no vídeo (4.11), o `SomDoWebm` dá ao vídeo VP9 o som Opus pela `FonteOpus` (o contorno também da IR-58); o VP9 depende das extensões de vídeo do Windows, com o aviso claro | `crates/conversa-midia/src/fonte_opus.rs`: `o_webm_do_navegador_abre_com_a_duracao_contada_pelos_pacotes`, `o_ogg_do_firefox_tambem`, `a_busca_cai_no_ponto_e_voltar_ao_comeco_repete_a_primeira_leitura`, `o_nome_trocado_abre_pelo_outro_e_o_que_nao_e_audio_falha`; `crates/conversa-midia/tests/video.rs` `o_som_do_webm_vem_da_fonte_opus_e_o_video_do_decodificador_de_baixo` e `o_webm_sem_o_codec_e_o_aviso_claro_e_o_que_nao_e_video_nao_abre` (registros `2026-11-15-03` e `-15`) |
| IR-04 (área de transferência) | não tinha | o `conversa-sistema` lê a área do Windows no colar do campo (os arquivos, a imagem e o texto; 4.15) e escreve nela no "Copiar imagem" do visualizador (o "PNG", o `CF_DIBV5`, o `CF_DIB` e o "HTML Format"; 4.7). Os testes do app só usam a `AreaFalsa` | `crates/conversa-sistema/src/area_de_transferencia.rs` (8 de unidade, os formatos do DIB) e `copiar_imagem.rs` (4, o DIB que volta pelo colar e o HTML); `app/rust/tests/colar.rs` `colar_arquivos_e_a_captura_de_tela_os_poe_na_faixa_na_ordem_sem_enviar`; `imagens_no_chat.rs` `copiar_imagem_pelo_ctrl_c_pelo_botao_e_pelo_menu_poe_a_imagem_inteira_na_area` (registros `2026-11-15-20` e `-32`) |

As outras linhas da 4.1 (o trabalho de cada IR no Aylis, o teste da IR-07 no `MediaPlayer` e a bateria do Aylis) não são deste lote e ficam como estão.

### O achado do fecho: o áudio do servidor com um caminho local
Ao procurar cada lugar em que um identificador do servidor vira caminho de arquivo, o `alternar` do player (`app/rust/src/telas/chat/audio.rs`) tocava direto o caminho de qualquer conteúdo de áudio começado por `local:`, sem olhar de quem era a mensagem. O `local:<caminho>` é como a minha otimista (a mensagem ainda saindo, com o id local negativo) aponta o arquivo que escolhi; a imagem, o arquivo e o vídeo já só aceitavam o `local:` da otimista (o `origem_do_conteudo` da `midia.rs`). Um servidor (ou alguém que gravasse o conteúdo direto no banco do servidor) podia mandar um áudio com `local:\\máquina\pasta\som.webm`: o clique no *play* abriria um caminho de rede, e o Windows mandaria o login da pessoa a outra máquina (o NTLM), sem nenhum aviso.

A correção:
- o `arquivo_local(audio)`: só a mensagem com o id negativo e o caminho não vazio toca um arquivo do computador. O resto vai ao download, que recusa o identificador sem pedido nenhum, e a faixa diz "Não foi possível tocar este áudio." (o mesmo do identificador que não casa);
- a sequência (o áudio que termina e toca o seguinte, 4.20) passa pelo mesmo `alternar`;
- o teste de unidade `telas::chat::audio::testes::so_a_minha_ainda_saindo_toca_um_arquivo_do_computador` e o `audio_no_chat.rs` `o_audio_do_servidor_com_um_caminho_local_nao_abre_arquivo_do_computador` (um arquivo que existe no computador e um caminho de rede, mandados pelo servidor falso: nada abre, nada é pedido, a faixa avisa e o botão volta). A otimista continua tocando o arquivo dela (`a_minha_gravacao_ainda_saindo_toca_o_arquivo_dela`).

### Segurança da F3 (Q.2)

| Ponto | Testes que provam |
|---|---|
| Identificador de anexo validado (`^[0-9a-f]{64}$`, S45; 4.5) antes de virar caminho, cache ou URL | **O tipo:** `conversa_modelo::caminho_de_anexo` `so_o_sha256_em_hexadecimal_minusculo_e_aceito`; o cache só guarda e procura pelo `IdentificadorDeAnexo` validado. **O download:** `conversa-dados/tests/downloads.rs` `o_identificador_que_nao_e_sha256_e_recusado_sem_pedido_e_sem_arquivo`. **Na tela:** `telas::chat::midia` `so_o_identificador_valido_e_o_local_da_otimista_tem_origem` (a imagem, o arquivo e o vídeo); `baixar_arquivos.rs` `a_linha_do_arquivo_tem_o_icone_o_nome_e_os_botoes_e_o_invalido_fica_sem_eles`; `html_isolado.rs` `o_que_nao_baixa_e_o_navegador_que_nao_abre_avisam_e_o_invalido_fica_sem_o_abrir`; `dados_do_grupo.rs` `o_avatar_url_sem_identificador_valido_nao_pede_nada`; **o áudio (novo):** `so_a_minha_ainda_saindo_toca_um_arquivo_do_computador` e `o_audio_do_servidor_com_um_caminho_local_nao_abre_arquivo_do_computador`. **O nome do servidor** que vira nome de arquivo passa pelo `nome_de_arquivo_seguro`: `cache_de_anexos` `com_o_nome_e_o_anexo_com_o_nome_saneado_fora_da_cota_e_sai_no_limpar`, `conversa-sistema` `a_copia_vai_para_a_pasta_com_o_nome_seguro_e_o_cache_fica`, `telas::arquivos` `o_nome_para_abrir_e_saneado_e_termina_na_extensao_do_tipo` |
| SHA-256 conferido no download | `downloads.rs` `baixa_para_o_cache_com_o_sha256_conferido_e_sem_o_token_na_url_assinada`, `o_arquivo_corrompido_no_download_nao_entra_no_cache`, `a_conexao_que_cai_no_download_nao_deixa_arquivo`; no envio, o SHA-256 conferido antes do último pedaço (`conversa-dados/tests/anexos.rs` `o_arquivo_novo_sobe_pelo_sha256_sem_o_token_e_confirma`) |
| Mark-of-the-Web (4.10) e a cópia de `cache\abertos` (rodada 3) | **O "Baixar" e o "Salvar como":** `conversa-sistema` `a_copia_vai_para_a_pasta_com_o_nome_seguro_e_o_cache_fica` (agora com a marca igual a `[ZoneTransfer]`/`ZoneId=3` e nada mais) e `o_salvar_como_troca_o_arquivo_escolhido_e_marca`; `baixar_arquivos.rs` `o_baixar_copia_do_cache_para_a_pasta_com_a_marca_da_internet_e_o_aviso_abre_o_arquivo_e_a_pasta` e `o_salvar_como_grava_onde_a_pessoa_escolheu_e_o_anexo_que_o_servidor_nao_tem_avisa` (agora também sem a URL assinada na marca). **A cópia para abrir:** `html_isolado.rs` `o_html_abre_no_navegador_pela_copia_temporaria_sem_o_token_nem_o_endereco`, `visualizador_office.rs` `a_planilha_e_o_texto_abrem_no_app_pela_copia_para_abrir` e `o_pptx_vai_ao_programa_do_sistema_e_o_estragado_mostra_o_texto_do_web`, `visualizador_pdf.rs` `um_pdf_de_tres_paginas_abre_e_navega_e_o_esc_devolve_o_campo`, `video_no_chat.rs` `o_video_vai_na_bolha_com_o_primeiro_quadro_e_toca_no_visualizador` (todas com a zona 3 e sem endereço); o cache sem a marca |
| `Authorization` fora da URL assinada (4.2) | `conversa-rede/tests/http.rs` `token_so_vai_para_a_api_do_servidor_nunca_para_o_storage_nem_para_outro_servidor`, `o_authorization_nao_entra_por_fora_da_camada`, `sem_sessao_nao_manda_authorization`, `nao_segue_redirecionamento`, `download_e_upload_em_partes`; `conversa-dados/tests/anexos.rs` `o_arquivo_novo_sobe_pelo_sha256_sem_o_token_e_confirma`; `downloads.rs` `baixa_para_o_cache_com_o_sha256_conferido_e_sem_o_token_na_url_assinada` |
| Microfone e câmera só por ação explícita (4.9, 4.24) | **Sem o `main`, o app não tem nenhum:** `telas::chat::gravacao` `sem_o_main_o_app_nao_tem_microfone`, `telas::camera` `sem_o_main_o_app_nao_tem_camera`. **O microfone:** `gravacao_no_chat.rs` `segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso`, `o_clique_curto_trava_e_a_barra_pausa_ouve_continua_e_envia_os_trechos_juntos`, `descartar_nao_manda_nada_e_apaga_os_trechos`, `fechar_o_chat_gravando_fecha_o_microfone_e_nada_vai`, `o_microfone_que_nao_abre_avisa_na_faixa_e_nao_fica_gravando`, `o_botao_so_aparece_com_o_campo_vazio_e_a_permissao_de_audio`; `gravador.rs` `o_microfone_so_fica_aberto_enquanto_o_trecho_grava`. **A câmera:** `camera_no_chat.rs` `o_mais_tem_arquivo_e_camera_e_a_camera_so_liga_pelo_clique`, `a_foto_vai_em_jpeg_com_a_legenda_depois_numa_mensagem_so`, `refazer_apaga_a_foto_e_liga_de_novo_e_o_esc_fecha_sem_mandar_nada`, `fechar_o_chat_fecha_a_camera_desligada`, `sem_a_permissao_de_imagem_ou_sem_camera_o_mais_abre_direto_o_dialogo` |
| HTML anexado sem token (4.21) | `html_isolado.rs` `o_html_abre_no_navegador_pela_copia_temporaria_sem_o_token_nem_o_endereco` e `o_nome_que_roda_algo_abre_como_html_sem_a_confirmacao_e_o_htm_fica_htm`; no envio, `anexos.rs` `o_html_vai_como_octet_stream_e_o_grande_demais_nem_e_lido` |
| Produção sem `unwrap`, `expect` nem `panic`; `cargo deny` | o `verificar.ps1` inteiro (abaixo) |

**Onde um identificador do servidor vira caminho** (procurado com `grep` por `join(`, `PathBuf::from(`, `Path::new(` e `cache` no código de produção do app e dos crates):
- o cache de anexos: o caminho do anexo, o temporário e a pasta do aberto com o nome saem só do `IdentificadorDeAnexo` (o tipo validado); o nome do anexo vai pelo `nome_de_arquivo_seguro`; a cópia com o nome recusa o arquivo de fora do cache;
- o "Baixar" e o "Salvar como" (`conversa-sistema` `salvar_copia`): o nome pelo `nome_de_arquivo_seguro`, o destino escolhido pela pessoa;
- a imagem, o arquivo e o vídeo da bolha: o `origem_do_conteudo` (o identificador validado ou o `local:` da otimista);
- **o áudio**: agora pelo `arquivo_local` (acima); antes, o `local:` de qualquer mensagem;
- a transcrição não pede a do `local:`; a gravação, a câmera e as coladas gravam com nomes do próprio app (o instante), dentro do cache.

### Entrega da F3 (doc 07 §7)

| O que a F3 entrega | Evidência |
|---|---|
| Enviar e receber imagens | o envio: `envio_de_anexos.rs` e `conversa-dados/tests/anexos.rs` (4.2, 4.3; `04344ab`, `83a3f2b`); a bolha e a miniatura: `imagens_no_chat.rs` `a_imagem_sozinha_vira_a_bolha_de_imagem_com_a_hora_por_cima_e_a_com_texto_fica_embaixo_dele` e `a_minha_otimista_mostra_o_arquivo_do_computador_sem_download` (4.7, `6b3b3ac`) |
| Áudios (gravação tipo 5) | o player: `audio_no_chat.rs` (4.8, 4.20; `759d4ec`, `b447c26`, `8ef3573`); a gravação: `gravacao_no_chat.rs` (4.9, `a40b0f0`); a duração e a onda: `conversa-midia` e o envio (4.19, `0ba03b6`) |
| Vídeos | `video_no_chat.rs` e `conversa-midia/tests/video.rs` (4.11, `d4a12bb`) |
| Arquivos | `baixar_arquivos.rs` (4.10, `6df9055`) e `envio_de_anexos.rs` |
| Visualizador | `imagens_no_chat.rs` (4.7, 4.23; `6b3b3ac`, `e65c877`, `b95350a`) |
| PDF | `visualizador_pdf.rs` (4.18, `65a9838`, `d8d371c`) |
| Transcrição | `audio_no_chat.rs` (`transcrever_desliga_o_botao_mostra_a_roda_e_o_texto_chega_embaixo_do_audio` e os da transcrição; 4.13, `a36b7e6`) e `conversa-dados/tests/transcricoes.rs` |
| Arrastar e soltar | `arrastar_e_soltar.rs` (4.14, `31fd744`) |
| Colar | `colar.rs` (4.15, `249e34f`) |
| O script da 1.3 limpo | `ferramentas/verificar.ps1` nesta branch, com a correção do áudio: "Tudo certo" (a formatação, os dois *clippy*, os testes do *workspace* e o `cargo deny`; abaixo) |

Os 👤 da entrega: as imagens, os áudios, os vídeos e os arquivos trocados com o web de verdade no servidor de desenvolvimento (a gravação do desktop tocada no web e no Android, 4.9; o MP4 e o WebM do web tocando, 4.11; a onda no web, 4.19); o "Copiar imagem" colado no Paint, no Word e no web (4.7); a captura de tela de verdade no colar (4.15); a pinça num *touchpad* (4.23); o HTML aberto no navegador de verdade (4.21).

### Acessibilidade (Q.3)
Fica `[ ]`: anexar e abrir um anexo com o Narrador precisa de alguém ouvindo (👤).

### Cobertura (Q.1)
É do quarto agente desta rodada (o `cobertura.ps1`, que usa um target próprio): não rodou aqui.

### Doc 05
- As 20 linhas da F3 revistas, com o commit e os testes na célula:
  - ✅ o ANX-03, o ANX-09, o ANX-14 e o ANX-19 (nada falta);
  - 🟡 as outras 15, com o que falta (o 👤 com o web, a IR do Aylis com o contorno ou a parte de outra etapa);
  - ⬜ o ENV-21 (o campo com peças: o FC-416 espera a decisão, e a IR-30 é da Etapa 7).
- Também o ANX-15 (✅: a miniatura na faixa e a prévia da câmera) e as linhas que a Etapa 4 adiantou: o MSG-07, o MSG-16, o ENV-16, o CON-15, o AUT-05 e o GER-09 (continuam 🟡, com a parte da etapa), o ENV-09 e o GER-08 (🟡: o código colado e os recursos do servidor), o DSK-17 e o DSK-31 (🟡).
- O cabeçalho do doc (a data e o commit do desktop) e a §5.8 recontados por *script*:
  - §2: 11 ✅, 62 🟡, 1 ➖ e 104 ⬜ (as 20 da F3: 4 ✅, 15 🟡, 1 ⬜);
  - §4: 2 ✅, 23 🟡 e 16 ⬜.

## Como foi verificado
- **Os testes do bloco:** `cargo fmt -p conversa -p conversa-sistema`; `cargo clippy -p conversa-sistema -p conversa --all-targets -- -D warnings` e a regra de produção (`--lib --bins` com `unwrap_used`, `expect_used`, `panic`, `todo` e `unimplemented`): limpos; `cargo test -p conversa --test audio_no_chat` (18 passaram, 6 fotos ignoradas), o de unidade do áudio, o `conversa-sistema` e o `baixar_arquivos`.
- **O `verificar.ps1`** (`powershell -NoProfile -ExecutionPolicy Bypass -File ferramentas\verificar.ps1`, no target comum, com os `.rs` tocados antes): **"Tudo certo (349 s)"**. O `cargo fmt --check`, o `clippy --workspace --all-targets -D warnings` e a regra de produção limpos; `cargo test --workspace`: **1138 passaram, 0 falharam**, 37 ignorados (as fotos e os do servidor de verdade), em 147 binários; `cargo deny check`: *advisories*, *bans*, *licenses* e *sources* ok. O disco ficou em 8,0 GB livres no fim (os três lotes no mesmo target), sem executável de teste com mais de uma hora para apagar: nenhum cargo mais deste lote depois disso.
- **Provocações: 6 de 6 pegas** (o `provocar-lote.ps1`, cada uma desfeita):

| # | Troca | Teste | Resultado |
|---|---|---|---|
| 1 | o `arquivo_local` sem olhar o id (o defeito de volta) | `audio_no_chat` | pega (o do servidor com caminho local) |
| 2 | o `local:` vazio aceito (`\|\|` no lugar do `&&`) | o de unidade do áudio | pega |
| 3 | o id positivo no lugar do negativo | `audio_no_chat` | pega (2 testes: o do servidor e o da minha gravação saindo) |
| 4 | o `alternar` com o `strip_prefix` antigo, sem o `arquivo_local` | `audio_no_chat` | pega |
| 5 | a marca da internet com um `HostUrl` a mais | o de unidade do `conversa-sistema` | pega |
| 6 | a mesma, no "Baixar" do app | `baixar_arquivos` | pega (5 testes) |
- **Os nomes dos testes citados** neste registro e no doc 05 foram conferidos nos fontes.

## Decisões
- **O áudio segue a regra da imagem:** o `local:` só vale na otimista (o id negativo). O resto vai ao download, que recusa sem pedir nada; não há aviso novo.
- **A marca da internet conferida inteira** no teste de unidade do `conversa-sistema` (igual a `[ZoneTransfer]`/`ZoneId=3`): é a única que o app grava, e o teste pega qualquer coisa a mais (o endereço do anexo, por exemplo).
- **A linha da entrega da F3 vai marcada**, como o pedido desta rodada mandou ("marque a linha só se o que dá para fazer sem pessoa estiver feito e a parte 👤 estiver dita na própria linha"): a evidência de cada parte e o `verificar.ps1` limpo têm o ✔, e o 👤 com o web está dito nela. As da F1 e da F2 ficaram `[ ]` com o mesmo tipo de nota.
- **O `verificar.ps1` rodou aqui**, como o pedido desta rodada mandou para a linha da entrega ("rode o script da 1.3"), no target comum. O quarto agente roda de novo depois da junção.

## Pendências / próximos passos
- **O id local negativo é a única marca da otimista.** O `origem_do_conteudo` e o `arquivo_local` aceitam o `local:` da mensagem com o id negativo, e nada no mapeamento recusa a mensagem do servidor com o id negativo (o `conversa-rede` e o `conversa-dados` passam o id como vem). Um servidor que mandasse uma mensagem com o id negativo e o `local:` passaria. Fechar no mapeamento (a mensagem do servidor com o id ≤ 0 fora) ou com uma marca da otimista no modelo, numa rodada que possa mexer no `conversa-rede` e no `conversa-dados`.
- **O corte de 1 GiB no download** (o `Content-Length` grande demais e o corpo que passa do limite, `downloads.rs` do `conversa-dados`) não tem teste; o do envio tem (`anexos.rs` `o_html_vai_como_octet_stream_e_o_grande_demais_nem_e_lido`). Não é um dos pontos da Q.2, mas vale um teste com o servidor falso mentindo o tamanho.
- **👤 com o responsável:** a acessibilidade com o Narrador (Q.3) e os 👤 da entrega (acima).
- **Para o quarto agente:** a cobertura (Q.1) e o `verificar.ps1` na `iron` juntada.

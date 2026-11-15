# 2026-11-15 · 11 · A junção dos lotes da rodada 2 de 2026-11-15

- **Fluxo:** Repositório e build; cita os fluxos "Mensagens (etapa 3)" (o fecho e a cobertura da F2), "Anexos e mídia (etapa 4)", "Qualidade, segurança e publicação" (Q.1) e "Aylis (antes Iron)" (o doc 09, sem mudança no Aylis)
- **Tipo:** build | correção | teste
- **Itens:** `TODO.md` 3.24, 4.2, 4.7, 4.8, 4.10, 4.13, 4.14, 4.18, 4.19 e 4.20 (juntados: as marcas `✔` continuam com os commits dos lotes); a ligação do "Abrir" do PDF (4.10 × 4.18); a cobertura do fecho da Etapa 3 (FC-950, Q.1); a geração na medida do áudio (FC-958, Q.2); IR-49, IR-51, IR-52 e IR-53 (doc 09)
- **Branch:** `iron` (as branches `lote/2026-11-15-c`, `-a` e `-b`, saídas do `048d7c2`)
- **Commits:** `fa8e24c` (merge do lote C), `a0091bb` (merge do lote A), `3afa1ce` (merge do lote B), `d6d6ea9` (as correções da junção), o commit seguinte (as marcas no `TODO.md` e este campo)

## Contexto
Na rodada 2 de 2026-11-15, três agentes programaram ao mesmo tempo, cada um na sua worktree e na sua branch, todas saídas da `iron` em `048d7c2`:
- **lote C** (`lote/2026-11-15-c`, 8 commits): 3.24, 4.14, 4.18 e as ligações da 4.2 (o fecho da Etapa 3, o arrastar e soltar, o visualizador de PDF, a URL de leitura e o limite único de 1 GiB; registros `2026-11-15-07` a `-10`);
- **lote A** (`lote/2026-11-15-a`, 4 commits): 4.7 e 4.10 (as imagens no chat, o visualizador, o "Baixar", o "Salvar como" e o "Abrir"; registros `-01` e `-02`);
- **lote B** (`lote/2026-11-15-b`, 8 commits): 4.8, 4.13, 4.19 e 4.20 (os áudios no chat, a transcrição, a duração e a onda, a sequência; registros `-03` a `-06`).

Um quarto agente juntou as três na `iron`, nesta ordem, cada uma com `git merge --no-ff` (sem rebase, squash nem cherry-pick: os hashes das marcas `✔` do `TODO.md` continuam valendo), fez a ligação do PDF que a junção pedia, corrigiu um defeito que só existia com os dois lados juntos, rodou a verificação completa, mediu a cobertura, tirou as fotos e fez o push.

## O que foi feito
- **Os três merges** (a escolha de lado de cada choque também está na mensagem de cada um):
  - `fa8e24c` lote C: sem choque.
  - `a0091bb` lote A, choques com o C, os dois lados guardados:
    - o `app/Conversa.aylisproj` (os quatro forms novos: `frmSoltarArquivos` e `frmVisualizadorPdf` do C, `frmVisualizador` e `frmArquivoSalvo` do A) e o `app/assets/icons/material.txt` (o `cloud_upload` do C e o `description` do A);
    - o `app/code-sync.json` (junção de três vias por *script*, os componentes na ordem) e o `app/locales/pt-BR.json` (junção de três vias, em ordem alfabética, sem chave repetida);
    - o tema (os estilos do PDF do C e os do visualizador e da linha do arquivo do A);
    - os módulos do `telas/mod.rs` (`visualizador` e `visualizador_pdf`), do `telas/chat/mod.rs` e as importações do `telas/chat/ligacao.rs`.
    - O `TODO.md`, o `indice.md`, o `conversa-dados` e o `caminho_de_anexo` juntaram sem choque.
  - `3afa1ce` lote B, choques com o C e o A, tudo guardado:
    - **`conversa-dados`:** o `AnexosRepositorio::new(api, downloads, medidor)` (os downloads do C e o medidor do B), com o `Nucleo::montar` montando os downloads antes e passando os dois; o `subir_os_anexos` com a otimista do B e a geração do C; os testes novos dos dois lados em `tests/envio_com_anexos.rs`;
    - **`telas/chat/ligacao.rs`:** a bolha padrão com os áudios em cima, o texto sem os áudios e, depois dele, as imagens e os arquivos do A, cada tipo só no lugar dele (o `audio::sem_os_audios`, novo, tira os áudios antes do `midia::bolha_com_midia`); o `abrir` do chat com o `tmrAudio` do B e a zona de soltar do C (`soltar::por_o_chat_embaixo`);
    - **`main.rs`:** a pasta do "Baixar" (A) e o medidor dos áudios (B) no `ConfigDoNucleo`;
    - o `code-sync.json` (de novo por três vias), o `docs/design/cores.md` (os "Usados em" do C e do B) e o `indice.md` (a seção da etapa 4 na ordem do `TODO.md`: 4.2, as ligações dos anexos do C, 4.3 … 4.20).
    - O `chat.json` (256 componentes: os modelos do áudio do B como primeiro filho de cada bolha e o `tmrAudio` no fim, as peças e a linha do arquivo do A), o `pt-BR.json` (363 chaves), o tema, o `TODO.md` e os `Cargo.toml` juntaram sem choque. Os JSON foram conferidos por *script*: válidos, sem nome de componente nem chave repetida, o `pt-BR.json` em ordem.
  - Depois do A e do B, o `app/rust/generated/` foi refeito pelo `aylis-tool generate app/Conversa.aylisproj` e pelo `cargo fmt -p conversa`; o `fluent.txt` só trocou o fim de linha e foi restaurado. O `app/rust/Cargo.toml` continua com o Aylis em `../.aylis/sdk`, com as *features* `docview`, `markdown` e `tray`.
- **A geração na medida do áudio (defeito que só existia com o B e o C juntos):**
  - o B (4.19) mede cada áudio no envio, fora do runtime (o `spawn_blocking` do `MedidorDeAudio`), e grava a duração e a onda na mensagem; o C (3.24) fez a fila de envio anotar a geração do banco e gravar só pelo `no_banco_da_conta`, para nada da conta que saiu ir parar na seguinte;
  - juntos, o `dados_do_audio` gravava sem a geração, e o `subir_os_anexos` seguia depois da medida: se a conta saísse com o áudio sendo medido e a seguinte reaproveitasse o mesmo `id_local`, a duração e a onda da Ana iam para a mensagem do Bruno, e o arquivo dela subia com a sessão dele;
  - agora o `dados_do_audio` recebe a geração e grava pelo `no_banco_da_conta` ("a duração e a onda do áudio"), e o `subir_os_anexos` confere a geração logo depois da medida (`Decisao::Parar` se mudou) (`crates/conversa-dados/src/envio.rs`);
  - o teste `a_medida_do_audio_da_conta_que_saiu_nao_grava_na_mensagem_da_seguinte` (`crates/conversa-dados/tests/envio_com_anexos.rs`, com o `MedidorLento`, que segura a medida até o teste soltar): a Ana manda um áudio, sai durante a medida, o Bruno entra e manda um texto com o mesmo `id_local`; solta a medida, e só a mensagem do Bruno vai, sem a duração e sem nenhum `PUT /anexo`. 2 de 2 provocações pegas (gravar pelo `no_banco` sem a geração; desligar a conferência depois da medida).
  - O `AnexosRepositorio::new`, que o merge deixou fora do estilo do `rustfmt`, foi formatado.
- **A ligação do PDF (4.10 × 4.18, pedida pela junção):** o "Abrir" da linha do PDF não salva mais na pasta nem abre no programa do sistema: o `telas::arquivos::ligacao::abrir_o_pdf` pega o arquivo do cache (`nucleo.downloads().baixar`, no runtime, fora da tela) e chama o `visualizador_pdf::ligacao::abrir` com o "Baixar" da própria linha (4.10) como `ao_baixar`. O que não baixa mostra o "Não foi possível baixar" de sempre (`avisar_a_falha`, agora comum ao "Baixar" e ao "Abrir"). O HTML e os do Office continuam salvando na pasta e abrindo no programa do sistema. Os comentários do `telas/arquivos/mod.rs` e do `TipoDoArquivo::abre` acompanham.
  - `app/rust/tests/baixar_arquivos.rs`: o teste novo `o_abrir_do_pdf_mostra_o_visualizador_do_app_com_o_baixar_da_linha` (o visualizador com o nome do anexo e o "Baixar" à mostra; nada na pasta, nada aberto no sistema, nenhum aviso e um download só; o "Baixar" do visualizador salva com a marca da internet, mostra o aviso e não baixa de novo); o `o_abrir_salva_na_pasta_e_abre_no_programa_do_sistema_sem_aviso` passou a usar o `.docx`. 3 de 3 provocações pegas (o PDF tratado como HTML; o visualizador sem o "Baixar"; o "Baixar" que não faz nada).
- **A bolha com tudo (o teste e a foto da junção):** nenhum lote via o texto, o áudio, a imagem e o arquivo na mesma bolha. O `app/rust/tests/audio_no_chat.rs` ganhou a mensagem com os quatro (do Bruno e minha), a imagem guardada no armazenamento falso (`Servidor::guardar`) e o teste `a_bolha_com_texto_audio_imagem_e_arquivo_mostra_cada_um_no_seu_lugar`: um player só, o da gravação; o texto sem o "Anexo ou chamada" nem o "Imagem" nem os nomes; duas peças, a imagem só com o painel da foto e o arquivo só com o da linha; a hora da bolha; tudo um embaixo do outro, sem cobrir, dentro da bolha; e nenhum áudio baixado antes do *play*. 4 de 4 provocações pegas, uma depois de reforçar o teste (sem o `sem_os_audios`, o marcador "Anexo ou chamada" ia para o texto, e a primeira versão só procurava os nomes; o `so_audio` sem o `so_de_audio`; a bolha com áudio sem as peças do A, como era no B; a hora ao lado em vez de embaixo).
- **As fotos novas** (testes ignorados no mesmo arquivo): `fotos_da_sequencia` (o primeiro áudio terminou e o seguinte da mensagem toca: `chat-audio-sequencia.png`, a da 4.20, que faltava) e `fotos_da_bolha_com_tudo` (`chat-bolha-com-tudo.png` e `chat-bolha-com-tudo-outro.png`).
- **Doc 09:** as quatro pendências do `DocViewer` que o lote C anotou sem número (a faixa dele tinha acabado; registro `2026-11-15-09`) ganharam as IR livres, no formato das outras, na tabela e no detalhe, e entraram na lista da etapa 9:
  - **IR-49** (P3): o `DocViewer` não avisa a rolagem nem o zoom; contorno pronto, o `tmrPdf` de 200 ms;
  - **IR-51** (P3): a pílula "X / Y" do canto não some, e ela e o fundo atrás das páginas têm cores escritas no código, fora do tema; sem contorno (o `docs/design/cores.md` passa a citá-la);
  - **IR-52** (P2): o `load` do PDF lê o arquivo e as medidas das páginas na thread da tela; contorno parcial (a cópia com o nome fora da tela e o "Carregando PDF..." antes);
  - **IR-53** (P3): o erro do `DocViewer` traz o caminho do arquivo, sem tipo; contorno pronto (o app não mostra nem registra o texto dele).
  - O `telas/visualizador_pdf/ligacao.rs` cita as três que têm contorno lá.

## Como foi verificado
- `ferramentas/verificar.ps1` na `iron` juntada (o `find … -exec touch` antes de cada comando cargo):
  - com a correção da geração e a ligação do PDF: formatação, *clippy* com `-D warnings` e o de produção ok; `cargo test --workspace` com **1002 passaram, 0 falharam, 28 ignorados**, em 134 binários; `cargo deny check` ok (`advisories ok, bans ok, licenses ok, sources ok`); 290 s;
  - de novo no fim, com a bolha com tudo e as fotos novas: tudo ok, com **1003 passaram, 0 falharam, 30 ignorados** (os 2 ignorados novos são as fotos `fotos_da_sequencia` e `fotos_da_bolha_com_tudo`), em 134 binários; 255 s. A rodada 1 tinha terminado com 894, 0 e 21.
  - Nenhum intermitente falhou (`mensagens_do_chat`, `menu_oculto`, `conversas`, o dos *links* e os *doctests* passaram de primeira nas duas rodadas). Nenhum prazo foi mudado.
- Os testes de cada correção sozinhos: `envio_com_anexos` (10 passaram), `baixar_arquivos` (7 passaram, 1 ignorado, a foto) e o da bolha com tudo, com as provocações acima (`provocar-lote.ps1`, que restaura o fonte e confere o hash).
- **Cobertura do núcleo** (`ferramentas/cobertura.ps1 -Limpar`, os 7 crates do núcleo com os testes de unidade e os de `tests/`, sem os `--ignored`; o `target\cobertura` apagado no fim), na `iron` juntada com as correções: **94,3% das linhas** (17 499, 995 sem passar), **93,0% das regiões** (29 844, 2 093 sem passar) e 93,7% das funções (2 546, 160); os testes instrumentados com 667 passaram, 0 falharam e 5 ignorados. É a medida do fecho da Etapa 3 (F2, doc 07 §7: Etapa 3 = F2), já com o que a rodada adiantou da Etapa 4. A meta do Q.1 é ≥ 70% no núcleo; a Etapa 2 tinha fechado em 93,9% das linhas. Os mais baixos: `conversa-rede` `tempo_real/evento.rs` (70,7% das regiões, 68,5% das linhas), `conversa-sessao` `preferencias.rs` (74,8% e 79,3%) e `conversa-registro` `registro.rs` (75,1% e 80,9%); e dois pequenos do `conversa-dados`, o `audio.rs` (13 regiões, 23,1%: o `ConfigDoAudio` e o seu `Debug`) e o `no_banco.rs` (40 regiões, 70,0%). Os dois arquivos que a junção mexeu ficaram altos: `envio.rs` 94,7% das regiões e 95,6% das linhas, `anexos.rs` 92,5% e 94,0%.
- **As fotos** (`target/fotos/`, refeitas na `iron` juntada e olhadas uma por uma):
  - A: `imagens-no-chat.png`, `visualizador.png`, `visualizador-com-legenda.png`, `bolha-de-arquivo.png`, `arquivo-salvo.png`, `arquivo-perigoso.png`;
  - B: `chat-audio-parado.png`, `chat-audio-tocando.png`, `chat-audio-transcricao.png`, `chat-audio-onda.png` e a nova `chat-audio-sequencia.png`;
  - C: `soltar-arquivos.png`, `visualizador-pdf.png` e, para o fecho da F2, `chat-direta.png` e `chat-grupo.png` (`mensagens_do_chat.rs`, `fotos_do_chat`);
  - a da junção da rodada 1, `pastas-e-envio.png`, e as novas da junção, `chat-bolha-com-tudo.png` e `chat-bolha-com-tudo-outro.png`.
  - Nada cortado, sobreposto nem fora do lugar pela junção: o chat dentro da `zonConversa` do C aparece igual nas fotos do A e do B; na bolha com tudo, o player, o "Transcrever", o texto, a imagem, a linha do arquivo e a hora ficam um embaixo do outro, cada um com o seu. Nenhuma correção visual foi precisa.

## Decisões
- Os gerados não foram juntados à mão: cada merge ficou com um lado, e o gerador refez tudo depois.
- A ordem na bolha com áudio é a do B (os áudios em cima, como o `BolhaPadrao.vue`), e as peças do A ficam embaixo do texto, como estavam na bolha sem áudio.
- O PDF abre no visualizador com o arquivo do cache, sem passar pela pasta: o "Baixar" e o "Abrir no programa do sistema" do visualizador fazem o resto (como o web, que só baixa quando a pessoa pede).

## Pendências / próximos passos
- **A cópia do `abertos`** (o "Abrir no programa do sistema" do visualizador de PDF) vai sem a marca da internet (registro `2026-11-15-09`); vale conferir junto com o HTML e os do Office (4.21 e 4.25, rodada 3).
- **As IR do `DocViewer`** (IR-49, IR-51, IR-52 e IR-53) esperam o Aylis; a IR-52 (P2) é a que pesa: o PDF grande prende a tela enquanto é lido.
- **A hora repetida** na bolha de áudio com texto (a do player e a da bolha, do desenho da 4.8) e a ordem (os áudios em cima de um texto que vem antes deles) ficam para a comparação visual com o web (👤).
- **Os 👤 dos lotes** continuam nas linhas deles: o áudio de verdade no web (4.8, 4.13, 4.19), o Narrador (3.24), os de cada item da Etapa 3 com o web, o GIF animado (IR-11) e o "Copiar imagem" (IR-04).
- **A 4.23** (o zoom no ponto do ponteiro) foi feita para a roda pelo lote A, sem marcar as linhas de lá: conferir e marcar (rodada 3, lote B).
- **A `FotoPosta` do painel do grupo** pelos downloads e pelo cache da 4.5 continua aberta (rodada 3, lote A).

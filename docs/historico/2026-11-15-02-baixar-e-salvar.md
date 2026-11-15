# 2026-11-15 · 02 · Etapa 4.10: baixar e salvar os arquivos

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.10; FC-407; ANX-09; DSK-31; doc 07 §3.5; S4 e S45 (o identificador e a URL assinada); a "Teste:" da 4.10
- **Branch:** `lote/2026-11-15-a` (rodada 2 dos lotes, a partir do `iron` em `048d7c2`)
- **Commits:** `6df9055` (o código e este registro); as marcas no `TODO.md` no commit seguinte

## Contexto
Até aqui o arquivo (tipo 3) aparecia na bolha como o marcador provisório ("Arquivo"), sem jeito de baixar. O web mostra a linha do arquivo com o ícone, o nome e o botão de baixar (`MessageList.vue`, `baixarAnexo`), e o "Abrir" do PDF, do HTML e dos do Office (`useAttachments.ts`, `abrirAnexo`); a falha é o "Não foi possível baixar". O Kotlin salva na pasta pública de downloads (`DownloadsRepositorio.kt`, `LinhaArquivo`, os eventos `Salvo` e `DownloadFalhou`, com o "Salvo em Downloads" e o "Abrir"). O doc 07 §3.5 pede a pasta `Downloads\Conversa`, a cópia do cache (nunca mover) e o Mark-of-the-Web.

O download e o cache (4.5 e 4.6) já existiam, e a bolha padrão já tinha o lugar das peças de mídia (4.7). Este bloco traz a linha do arquivo, a cópia para o disco e os avisos.

## O que foi feito
- **`crates/conversa-modelo/src/caminho_de_anexo.rs`:**
  - `EXTENSOES_PERIGOSAS` e `extensao_perigosa(nome)`: a lista de "alto risco" do Gerenciador de Anexos do Windows, mais os do PowerShell, os pacotes (`msi`, `msix`, `appx`), as imagens de disco (`iso`, `img`, `vhd`, `vhdx`) e as bibliotecas (`dll`, `sys`, `cpl`). Vale a última parte do caminho e a extensão depois do último ponto, sem caixa;
  - `nome_sem_repetir(nome, vez)`: `relatorio (1).pdf`, `copia.tar (2).gz`, `LEIAME (3)`, `.config (1)`, como o Explorer.
- **`crates/conversa-sistema/src/arquivos.rs` (novo):**
  - `pasta_de_downloads()` (no Windows, a pasta conhecida `FOLDERID_Downloads`, pelo `SHGetKnownFolderPath`, que segue a pasta que a pessoa mudou de lugar; fora dele, `$HOME/Downloads`) e `pasta_do_conversa()` (`Downloads\Conversa`);
  - `salvar_copia(origem, pasta, nome)`: cria a pasta, sanitiza o nome (`nome_de_arquivo_seguro`, 4.5), abre o destino com `create_new` (nunca escreve por cima de outro arquivo) e, se o nome já existe, tenta `nome (1)`, `nome (2)`… O arquivo que já está lá com o mesmo conteúdo é reaproveitado (o segundo "Baixar" não faz cópia nova). A cópia que falha no meio é apagada;
  - `salvar_copia_em(origem, destino)`: o do "Salvar como" (o diálogo do sistema já perguntou se substitui), por um temporário `<nome>.<n>.parcial` na mesma pasta, trocado pelo `rename` no fim: o arquivo de antes só sai quando a cópia terminou;
  - **a marca da internet:** o *stream* `Zone.Identifier` com `[ZoneTransfer]` e `ZoneId=3`, sem o `HostUrl` (a URL assinada do armazenamento vazaria, S4). A marca que não pega (o disco sem *streams*, como o FAT de um *pendrive*) não desfaz a cópia e fica no registro só com o tipo do erro, como no navegador. `marca_da_internet(caminho)` lê a marca (os testes).
- **`crates/conversa-dados/src/nucleo.rs`:** `ConfigDoNucleo::pasta_de_downloads` e `Nucleo::pasta_de_downloads()`. O `conversa-dados` não usa o `conversa-sistema` (doc 07 §2): o `main.rs` passa a `pasta_do_conversa()`, e os testes passam uma pasta temporária (ou nenhuma) e nunca escrevem na `Downloads` de verdade.
- **`app/rust/src/telas/chat/midia.rs`:** o arquivo virou peça da bolha (`PecaDaBolha::Arquivo`, `ArquivoDaBolha`), como a imagem da 4.7: o nome que veio (ou "Arquivo"), o identificador **só se for válido e do servidor** (o `local:` da minha otimista e o identificador que não casa ficam sem os botões) e o tipo (`TipoDoArquivo`: PDF, HTML, Office, vídeo e o resto, pela `extensao` do conteúdo ou pelo nome). Só o PDF, o HTML e os do Office (`docx`, `xlsx`, `pptx`) têm o "Abrir", como o `abrirAnexo` do web. O vídeo (tipo 3 com a extensão de vídeo) fica nesta linha até a 4.11.
- **A linha no `app/forms/chat/chat.json`:** `pnlArquivoOutro`/`pnlArquivoPropria` dentro da peça modelo (`lytPeca…`), ao lado da `pnlFoto…`: o ícone do tipo, o nome (cortado com reticências, inteiro na dica), o "Abrir" (texto), o "Baixar" (`download`) e o "Salvar como…" (`save_as`), estes dois com a dica. O `dlgSalvarComo` (`SaveDialog`, título "Salvar como") é do chat. **`app/themes/conversa-claro.json`:** `Panel.arquivo_outro`, `Panel.arquivo_propria` e `Button.acao_do_arquivo`.
- **`app/rust/src/telas/chat/miniaturas.rs`:** o `preencher_as_pecas` mostra a foto ou a linha em cada cópia da peça e chama o `arquivos::ligacao::preencher_a_linha`. A largura da linha entra na da bolha (no mínimo 220, como o `min-w` do web).
- **`app/rust/src/telas/arquivos/` (novo):**
  - `mod.rs`, as regras e os textos: `ErroAoSalvar` (a pasta que não há, o download, a gravação), o `texto_do_erro` de cada falha para a pessoa (o do servidor quando ele manda, como o "Anexo não encontrado"; nunca o motivo técnico), o `mensagem_do_salvo`, o `oferece_abrir`, a `confirmacao_do_perigoso` e o `icone_do_arquivo`;
  - `ligacao.rs`: a linha, os três caminhos e os avisos.
    - **Baixar:** o anexo pelo cache (`nucleo.downloads().baixar`, que baixa se ainda não está, com o SHA-256 conferido), a cópia para a `Downloads\Conversa` fora da tela (`spawn_blocking`) e o aviso "Arquivo salvo";
    - **Salvar como…:** o diálogo do sistema com o nome sanitizado, na pasta do Conversa; a escolha recebe a cópia e o aviso;
    - **Abrir:** a cópia na `Downloads\Conversa`, aberta no programa do sistema (`AppLink::open_app`), sem aviso. O sistema que recusa vira o aviso "Não foi possível abrir" ("O arquivo foi salvo, mas o computador não o abriu. Abra pela pasta Downloads."), sem o caminho no registro;
    - **o tipo perigoso** pede confirmação antes (no "Baixar", no "Abrir" e no "Salvar como…"): "Baixar este arquivo?", com o botão vermelho "Baixar" e o foco no "Cancelar". A pergunta usa o nome sanitizado, que mostra o `.exe` escondido por um caractere de direção do texto;
    - **a falha** é o "Não foi possível baixar" do web, com o motivo; sem a pasta `Downloads`, o aviso vem antes de baixar.
- **O aviso "Arquivo salvo"** (`app/forms/arquivos/arquivo_salvo.json`, `frmArquivoSalvo`, novo; `app/rust/src/forms/arquivos/arquivo_salvo.rs`): modal, como o diálogo de confirmação, com o nome com que ficou e a pasta, o "Abrir" (com o foco), o "Abrir pasta" e o "Fechar"; o Esc fecha. O tipo perigoso não tem o "Abrir" (o foco fica no "Abrir pasta"). Um aviso novo fecha o anterior.
- **`app/locales/pt-BR.json`:** os 19 textos novos. **`app/assets/icons/material.txt`:** o gerador acrescentou o `description`, o `download` e o `save_as`.
- **`app/Conversa.aylisproj`:** o `frmArquivoSalvo`. O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (com a classe `SaveDialog`, usada pela primeira vez).

## Como foi verificado
- **De unidade:**
  - `caminho_de_anexo.rs` (2 novos): a extensão perigosa (a caixa, o caminho, o ponto no fim, sem extensão); o nome que não repete;
  - `conversa-sistema/src/arquivos.rs` (5): a cópia com o nome seguro e a marca, com o cache sem a marca; o número e o reaproveitamento do igual; o "Salvar como" que troca o arquivo de antes e marca, sem o `.parcial`; a falha que não deixa arquivo; a `Conversa` dentro da `Downloads`;
  - `telas/chat/midia.rs` (1 novo, 1 ajustado): o tipo pela extensão e os botões só com o identificador válido;
  - `telas/arquivos/mod.rs` (3): cada falha com o seu texto, sem o motivo técnico; o aviso com o nome e a pasta, e o perigoso sem o "Abrir"; o ícone de cada tipo.
- **`app/rust/tests/baixar_arquivos.rs` (novo, 6 sem janela e as fotos):** a direta com o Bruno, o banco em memória, o cache e a pasta do "Baixar" numa pasta temporária e o servidor, o armazenamento, o diálogo de arquivo, o programa do sistema e o socket falsos.
  - **`a_linha_do_arquivo_tem_o_icone_o_nome_e_os_botoes_e_o_invalido_fica_sem_eles`:** o PDF com o ícone, o nome, a dica e os três botões; o `.zip` sem o "Abrir"; o `../../Windows/win.ini` sem botões e sem pedido; a minha com texto, com a linha embaixo dele, dentro da bolha; mostrar a linha não baixa nada.
  - **`o_baixar_copia_do_cache_para_a_pasta_com_a_marca_da_internet_e_o_aviso_abre_o_arquivo_e_a_pasta`:** o arquivo na pasta com os bytes do original e o `Zone.Identifier` com `ZoneId=3`, sem o temporário; **o cache continua com o original, sem a marca**; o aviso com o nome, a pasta e o foco no "Abrir"; o "Abrir" abre o arquivo; o segundo "Baixar" reaproveita o mesmo arquivo, sem outro download; o "Abrir pasta" abre a pasta; o Esc fecha sem abrir nada.
  - **`o_tipo_perigoso_pede_confirmacao_antes_e_o_aviso_nao_oferece_o_abrir`:** o `.exe` sem o "Abrir" na linha; a confirmação com o texto e o botão vermelho; o "Cancelar" não baixa nem grava; o "Baixar" grava com a marca, e o aviso fica só com o "Abrir pasta" (com o foco); o "Salvar como…" do perigoso também pergunta antes do diálogo.
  - **`o_salvar_como_grava_onde_a_pessoa_escolheu_e_o_anexo_que_o_servidor_nao_tem_avisa`:** o diálogo de salvar com o título, o nome e a pasta do Conversa; o cancelar não baixa; a escolha recebe a cópia com a marca, e a pasta do Conversa fica de fora; o `contrato: final.docx` chega ao diálogo como `contrato_ final.docx`; o anexo que o servidor não tem (404) dá o "Não foi possível baixar" com o "Anexo não encontrado" e nada na pasta.
  - **`o_abrir_salva_na_pasta_e_abre_no_programa_do_sistema_sem_aviso`:** o PDF salvo com a marca e aberto, sem aviso; o sistema que recusa dá o aviso, e o arquivo fica salvo com o nome sanitizado.
  - **`sem_a_pasta_downloads_o_baixar_avisa_e_nao_baixa`.**
  - **`fotos_dos_arquivos`** (ignorado; roda com `--ignored`): `target/fotos/bolha-de-arquivo.png`, `arquivo-salvo.png` e `arquivo-perigoso.png`, olhadas. O "Baixar" da foto grava em `target/fotos/baixados`.
- **A linha "Teste:" da 4.10, à mão, no Windows:** depois das fotos, `Get-Item target\fotos\baixados\relatorio.pdf -Stream *` mostrou o `:$DATA` (4096) e o `Zone.Identifier` (26), e o `Get-Content -Stream Zone.Identifier` mostrou `[ZoneTransfer]` e `ZoneId=3`. O cache continuar com o original está nos testes acima (os bytes e a falta da marca).
- **Provocações: 15, e 15 pegas** (cada arquivo restaurado e o hash conferido; 13 pelo teste de tela, 2 pelos de unidade):
  - a lista dos perigosos ao contrário;
  - o número depois da extensão (`relatorio.pdf (1)`);
  - o igual sem reaproveitar (o segundo "Baixar" fazia `relatorio (1).pdf`);
  - o `create_new` trocado por escrever por cima;
  - a zona 0 em vez da 3;
  - a marca que não é posta;
  - o "Abrir" em todo tipo;
  - os botões no identificador inválido;
  - o perigoso sem a confirmação;
  - o "Abrir" no aviso do perigoso;
  - o "Abrir pasta" abrindo o arquivo;
  - o "Abrir" da linha mostrando o aviso em vez de abrir;
  - o nome sem sanitizar no "Salvar como";
  - o `.zip` com o "Abrir";
  - o foco no "Abrir" escondido do aviso do perigoso.
- Os testes do `conversa`, do `conversa-dados`, do `conversa-sistema`, do `conversa-modelo` e do `conversa-testes` passaram (681 numa volta com os *doctests*). Na primeira volta, o *doctest* do `conversa-sistema` não compilou porque o `.rlib` do `conversa-modelo` no `target` comum tinha sido refeito por outro lote, sem o `nome_sem_repetir`; passou na volta seguinte. Numa volta, o `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https` (`mensagens_do_chat.rs`) falhou, a falha intermitente já anotada no registro `2026-11-14-04`; passou nas 4 voltas seguintes. O `cargo fmt`, o `clippy -D warnings` (com `--all-targets`) e o da produção sem `unwrap`/`expect`/`panic` ficaram limpos nos quatro crates mexidos.

## Decisões
- **O "Abrir" copia para a `Downloads\Conversa` e abre de lá**, como o Kotlin (que abre o que salvou). Abrir o arquivo do cache deixaria o programa do sistema mexer nele (e o cache sai pela cota, 4.6); a cópia ganha a marca da internet, e o programa do sistema (o leitor de PDF, o Office) abre no modo protegido. O conteúdo igual reaproveita o arquivo, sem `relatorio (1).pdf` a cada clique.
- **O aviso "Arquivo salvo" é um diálogo do app** (como a confirmação dos componentes), com o "Abrir" e o "Abrir pasta". O web não tem aviso (o navegador mostra o download); o Kotlin tem o *snackbar* "Salvo em Downloads" com o "Abrir". O app ainda não tem *toast*: o diálogo dá os dois botões e o Esc.
- **O "Abrir pasta" abre a pasta** (`AppLink::open_app` com o caminho dela), sem selecionar o arquivo: o Aylis não tem o "mostrar no Explorer" (`SHOpenFolderAndSelectItems`), e o caso não pede IR nova.
- **O "Salvar como…" é um botão da linha** (com o ícone e a dica), porque o app ainda não tem menu de contexto na bolha. O Kotlin usa o "Salvar como" do sistema só no Android 9 (sem a `Downloads\Conversa` pelo `MediaStore`); o web deixa o navegador perguntar.
- **O tipo perigoso** segue a lista do Gerenciador de Anexos do Windows e pergunta antes de salvar; depois de salvo, só o "Abrir pasta" (o Explorer pergunta de novo, pela marca).
- **A marca sem o `HostUrl` nem o `ReferrerUrl`:** a URL assinada do armazenamento não sai do app (S4). `ZoneId=3` basta para o SmartScreen e o modo protegido do Office.
- **O visualizador de imagens não ganhou o "Baixar":** o web também não tem; fica para quando a pessoa pedir.
- **O PDF (4.18, lote C):** o "Abrir" do PDF passa pelo programa do sistema por enquanto. O lugar de trocar é o `telas::arquivos::ligacao::abrir` (o comentário dele diz como: o arquivo do cache, `nucleo.downloads().baixar`, no visualizador do app).

## Pendências / próximos passos
- **O PDF no visualizador do app (4.18):** ligar no `telas::arquivos::ligacao::abrir`.
- **O vídeo (4.11):** o tipo 3 com a extensão de vídeo fica na linha do arquivo até lá.
- **O arrastar do chat para uma pasta (IR-27)** usa o mesmo `salvar_copia` (a linha da etapa 9 diz "mesma regra da 4.10").
- **O "mostrar no Explorer"** (selecionar o arquivo na pasta) seria uma IR do Aylis, se alguém pedir.

## App legado (remendos opcionais)
_(nada)_

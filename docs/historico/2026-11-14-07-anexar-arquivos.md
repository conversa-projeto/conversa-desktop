# 2026-11-14 · 07 · Etapa 4.3: anexar arquivos

- **Fluxo:** Anexos e mídia (etapa 4); cita o fluxo "Aylis (antes Iron)" (a IR-50 nova, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 4.3; FC-401; ANX-01 (no web, hoje parte do ENV-21), MSG-22, GER-09; IR-50 (nova)
- **Branch:** `lote/2026-11-14-b`
- **Commits:** _(a preencher)_

## Contexto
A 4.2 deixou a fila de envio pronta para arquivos (`EnvioMensagens::enviar_com_anexos`), mas nada na tela escolhia um arquivo. A 4.3 põe o "Anexar" no campo do chat: o diálogo de arquivos com vários de uma vez, a faixa dos escolhidos acima do campo (na ordem, com a miniatura da imagem e o "Remover") e o envio junto com o texto.

O web trocou a fila de anexos (ANX-01, `useFilaArquivos.ts`) pelo campo rico (ENV-21: os anexos viram peças do editor Tiptap, que se arrastam para mudar a ordem). O campo rico é o FC-415, que depende da decisão do FC-416. Até lá, o desktop segue o Kotlin (`feature/chat` `Anexos.kt`, a `FilaAnexos`): a faixa acima do campo, e a ordem da antiga fila do web, o texto primeiro e os arquivos depois.

## O que foi feito
- **O campo do chat (`app/forms/chat/chat.json`):**
  - o `dlgAnexos` (`OpenDialog`, "Anexar arquivos", `multiple`, qualquer arquivo);
  - à esquerda do campo, o `btnAnexar` (o ícone "plus" e a dica "Anexar", como o "+" do web; o clipe já é o "Anexos" do trilho). Ele só aparece com algum tipo de anexo permitido (GER-09), e sem ele o texto começa mais perto da borda: o estilo `campo_mensagem_sem_anexar`;
  - a faixa `lytAnexosDoCampo`, entre a faixa "Respondendo à postagem" e o campo: um `VirtualList` horizontal com um cartão de 216 px por arquivo. O cartão traz a miniatura (ou o ícone do tipo: imagem, áudio, vídeo, PDF ou o arquivo genérico), o nome cortado com "...", o tamanho como o web o escreve ("3.5 KB", "2.0 MB") e o X "Remover <nome>". Sem arquivo, a faixa fica escondida.
- **As regras e o ViewModel (`app/rust/src/telas/chat/mod.rs`):**
  - o `escolher_os_anexos`, como o `adicionarAnexos` do Kotlin e o `inserirArquivos` do web. Os escolhidos entram no fim da faixa, na ordem do diálogo, menos três casos:
    - o tipo sem a permissão (os códigos do `anexos_barrados`, na ordem fixa do Kotlin: imagens, vídeos, áudios, arquivos; o `inserirArquivos` do web de hoje os lista na ordem em que aparecem);
    - o que passa de 1 GB (`LIMITE_DO_ANEXO`, o primeiro dá o nome);
    - o que já está na faixa ou veio duas vezes, pelo caminho (o `distinctBy { uri }`);
  - o `caminhos_do_dialogo`: o contorno da IR-50 (ver abaixo);
  - o `anexar_do_dialogo`: uma tarefa (`por_na_faixa`) descreve os arquivos fora da tela (`AnexoLocal::descrever`, da 4.4), põe na faixa os que entram e manda o motivo dos que ficaram de fora (`EventoDoChat::AnexosRecusados`). O arquivo que não abre fica de fora, com um aviso no registro sem o caminho. As miniaturas vêm depois, noutra tarefa de disco, e só entram se o arquivo ainda estiver na faixa;
  - o `remover_anexo` (pelo caminho);
  - o `enviar` (antes `enviar_texto`): o texto e os arquivos da faixa vão juntos para a fila. A faixa e a postagem respondida saem do estado de uma vez (o arquivo escolhido nesse meio-tempo fica para a próxima mensagem). Só arquivos, sem texto, também vai; sem texto e sem arquivo, nada acontece;
  - o `EstadoDoChat` ganhou os `anexos` da faixa e o `pode_anexar` (`algum_anexo()` das permissões de uso).
- **A tela (`app/rust/src/telas/chat/ligacao.rs`, `forms/chat/chat.rs`):**
  - o `mostrar_os_anexos` guarda os arquivos no `Data` do form e refaz os cartões só quando a lista muda; o `preencher_o_anexo` (o `on_bind` da lista) preenche cada cartão;
  - o `mostrar_o_anexar` mostra ou esconde o "Anexar" e troca o estilo do campo;
  - o `texto_da_recusa` vai na faixa de erro do campo: "Você não tem permissão para enviar imagens, vídeos." e, depois, "<nome> passa de 1 GB e não pode ser enviado.";
  - o botão de enviar aparece também com o campo vazio e arquivos na faixa (o `campo_mudou` recebe `com_anexos`), e o Enter com o campo vazio manda só os arquivos;
  - o `btnAnexar_click` abre o diálogo, o `dlgAnexos_select` entrega os caminhos ao ViewModel e o `lstAnexosDoCampo_bind` preenche o cartão.
- **`crates/conversa-dados`:**
  - `anexos.rs`: o `miniatura_do_anexo`, o quadrado do meio da imagem (girado pelo EXIF) em 88 px, o dobro dos 44 px da tela, em JPEG 80%. É só para o tipo imagem até 32 MB (`LIMITE_DA_MINIATURA`). A imagem que não abre fica com o ícone, com um aviso de depuração no registro. O recorte da imagem do grupo (`preparar_a_imagem_do_grupo`) passou a usar a mesma função (`quadrado_em_jpeg`);
  - `envio.rs`: o `responder_postagem_com_anexos`. A resposta a uma postagem também leva arquivos (MSG-22, "resposta com qualquer conteúdo"); o chat usa o `enviar_com_anexos` ou esta;
  - `lib.rs`: as exportações novas.
- **`crates/conversa-modelo/src/tipo_de_anexo.rs`:** o `formatar_tamanho`, como o `formatarTamanho` do web (`utils/formatters.ts`: B; KB, MB e GB com uma casa).
- **`app/themes/conversa-claro.json`:** o `Memo.campo_mensagem` com 44 px à esquerda (a coluna do "Anexar") e o `Memo.campo_mensagem_sem_anexar` novo, com o espaço de antes.
- **`app/locales/pt-BR.json`:** 9 textos novos ("Anexar", "Anexar arquivos", "Remover {0}", o da permissão, os quatro nomes dos tipos e o do arquivo grande), 295 ao todo.
- **O gerado (`aylis-tool generate`):** `app/code-sync.json`, `app/rust/generated/` e `app/assets/icons/material.txt` (os ícones `image`, `audio_file`, `play_circle`, `picture_as_pdf` e `draft`).
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-50 nova (P3). O `OpenDialog` com `multiple` junta os caminhos com `;` no `on_select` e no `file_name`, e o `;` vale em nome de arquivo e de pasta. O contorno no app é o `caminhos_do_dialogo`: separa no `;` e devolve ao caminho de antes o pedaço que não é absoluto. O diálogo do sistema dá caminhos absolutos, e um nome não tem `:` no Windows nem `/` nos outros, então um pedaço absoluto sempre começa outro caminho. A separação não vai ao disco. Nada mudou no Aylis.

## Como foi verificado
- **`app/rust/tests/envio_de_anexos.rs` (3 novos, sem janela, com um diálogo falso pelo `FileDialogService` e arquivos numa pasta temporária):**
  - *os escolhidos entram na faixa na ordem e vão com o texto:*
    - o diálogo pede vários arquivos, sem filtro, com o título "Anexar arquivos";
    - a faixa fica acima do campo, com a miniatura da foto e os ícones do PDF e do vídeo, os tamanhos e o enviar à vista;
    - o "Remover" tira o PDF; escolher de novo o PDF e a foto põe só o PDF, no fim; cancelar o diálogo não muda nada;
    - no `PUT /mensagem`, o texto primeiro e os três arquivos na ordem da faixa (cada um subiu uma vez), e o campo e a faixa esvaziam;
  - *só arquivos vão pelo Enter com o campo vazio, e o Enter vazio não manda nada;*
  - *sem a permissão, o tipo fica de fora com o aviso e, sem nenhuma, o "Anexar" some:*
    - com só a permissão `arquivo`, a foto e o vídeo ficam de fora com "Você não tem permissão para enviar imagens, vídeos.", e só o PDF entra;
    - sem nenhum tipo, o "Anexar" some e o campo troca de estilo; com uma, volta;
    - o texto do arquivo grande vem depois do das permissões.
- **`conversa-dados/tests/envio_com_anexos.rs` (1 novo):** a resposta a uma postagem leva os arquivos depois do texto e fica embaixo dela (a otimista nas respostas, não no fluxo; o `postagem_id` no `PUT /mensagem`).
- **Unidade:**
  - `telas/chat` (3): a escolha na ordem, sem repetir e sem o grande (o de 1 GB exato entra); o tipo sem a permissão fora, com os códigos na ordem fixa; os caminhos do diálogo separados no caminho absoluto, com `;` no nome da pasta e do arquivo;
  - `conversa-dados` (1): a miniatura é o quadrado do meio (o verde do meio de um PNG 300×100) em 88×88, e a grande demais, a que não é imagem (o mesmo PNG como arquivo) e a imagem que não abre ficam sem;
  - `conversa-modelo` (1): o tamanho como o web o escreve.
- **Foto** (teste ignorado `foto_dos_anexos_no_campo`): `target/fotos/anexos-no-campo.png`, a faixa com a foto, o PDF e o vídeo e um texto no campo. Olhada: o clipe do "Anexar" repetia o ícone do "Anexos" do trilho e virou o "plus" do web.
- `cargo test --workspace` (todos os `.rs` da worktree tocados antes de cada comando de cargo: o target é comum aos lotes): 840 passaram, nenhum falhou, 18 ignorados. `cargo fmt --check` e os dois *clippy* (o `--all-targets -D warnings` e o de produção sem `unwrap`/`expect`/`panic`) no `conversa`, `conversa-dados` e `conversa-modelo`: limpos.
- **Provocações: 15 de 15 pegas** (cada arquivo restaurado e o hash conferido):
  - nas regras: sem o filtro da permissão; o limite com `>=` (o de 1 GB exato ficaria de fora); sem tirar o repetido; os caminhos do diálogo sempre partidos no `;`; a miniatura de qualquer tipo;
  - no envio: a faixa que não esvazia ao enviar; só arquivos, sem texto, não vai; a mensagem sem os arquivos; a resposta à postagem sem o `postagem_id`;
  - na tela: o "Remover" que não tira; a miniatura que não chega; o enviar escondido com só arquivos; o "Anexar" sempre à vista; o PDF com o ícone genérico; o vídeo com o nome "arquivos" na recusa.
- **O que fica para o web (👤):** a linha "Teste:" (três arquivos chegam no web na ordem) pede o servidor de desenvolvimento e o web. Com o *fake*, os três chegam ao `PUT /mensagem` na ordem, com o texto primeiro.

## Decisões
- **A faixa acima do campo, como o Kotlin, até o FC-416 e o FC-415 (TODO 4.16 e 4.17):** o campo rico do web (os anexos como peças do editor, com a ordem pelo arraste) espera a decisão do FC-416 e a IR-30. A ordem do envio é a da linha da 4.3, a da antiga fila do web e a do envio do Kotlin: o texto primeiro, os arquivos depois, na ordem da faixa. O "simplificado" do FC-416 enviaria [anexos…, texto]: se for o escolhido, a troca é no `por_na_fila` da fila (4.2). Os encaminhados (7.9) e a figurinha (7.13) entram nos lugares deles quando chegarem.
- **O erro num upload cancela a mensagem inteira** pela fila da 4.2 (o primeiro arquivo que não vai decide; teste `o_arquivo_que_sumiu_derruba_a_mensagem_inteira`): a 4.3 não acrescenta caminho nenhum por fora da fila.
- **O "Anexar" é o "plus"** (o "+" do web, com a dica "Anexar"): o clipe já é o "Anexos" do trilho, e dois ícones iguais com ações diferentes confundiam.
- **A miniatura é do arquivo do computador**, feita fora da tela e depois que o cartão aparece: a faixa não espera a imagem grande abrir, e a imagem de mais de 32 MB fica com o ícone (abrir uma foto enorme só para 44 px não vale a memória).
- **O que fica de fora não para o resto:** os permitidos entram, e a faixa de erro diz o motivo dos outros (como o Kotlin e o `inserirArquivos` do `MessageInput.vue`).
- **Sem o teste do arquivo de mais de 1 GB na tela:** criar um arquivo desse tamanho gastaria o disco; a regra fica nos testes de unidade (o de 1 GB exato entra, o de um byte a mais fica de fora) e no texto do `texto_da_recusa`.

## Pendências / próximos passos
- **IR-50** no Aylis (P3): com a lista entregue como lista, o app tira o `caminhos_do_dialogo`.
- **Para quem junta as branches:**
  - lote A (a bolha): o `formatar_tamanho` está no `conversa_modelo::tipo_de_anexo`, e o `icone_do_anexo` no `telas/chat/ligacao.rs`. Se a bolha do arquivo também escrever o tamanho ou escolher o ícone pelo tipo, usar estes em vez de outra cópia;
  - o `chat.json`, o `forms/chat/chat.rs` (o `Data.anexos` e três handlers), o `telas/chat` (o `EstadoDoChat` e o `enviar`, que era `enviar_texto`), o tema (`Memo.campo_mensagem`) e o `pt-BR.json` também são mexidos pelos outros lotes. O gerado (`app/rust/generated/`, `app/code-sync.json`, `material.txt`) deve ser refeito pelo `aylis-tool generate` depois da junção, não juntado à mão;
  - lote C (downloads e cache): a miniatura da faixa é só do arquivo local e não passa pelo `CacheDeAnexos`. A otimista continua com o `local:` + o caminho no conteúdo (da 4.2), e quem baixa precisa do `IdentificadorDeAnexo::validar` antes do `caminho_de_anexo`;
  - doc 09: a linha e a seção da IR-50 vão depois das da IR-47 e podem bater com as IR dos outros lotes (a faixa do lote B é a IR-50 e a IR-51).
- **O arrastar e soltar (FC-410) e o colar (FC-412)** dependem desta: entram pelo mesmo `escolher_os_anexos`.

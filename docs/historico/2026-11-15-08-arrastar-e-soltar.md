# 2026-11-15 · 08 · Etapa 4.14: arrastar e soltar arquivos

- **Fluxo:** Anexos e mídia (etapa 4); cita o fluxo "Aylis (antes Iron)" (as IR-54 e IR-55 novas, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 4.14; FC-410; GER-04, DSK-17 (doc 03 §7.2); IR-54 e IR-55 (novas); FC-416 (o campo simplificado)
- **Branch:** `lote/2026-11-15-c`
- **Commits:** (preencher)

## Contexto
O web mostra, com arquivos do sistema passando por cima da conversa, a camada "Solte para enviar o arquivo" sobre o `<main>`: o fundo azul com 20% e, no meio, o cartão de borda tracejada com a nuvem de envio (`App.vue`; a contagem do `dragenter`/`dragleave` no `composables/useDragAndDrop.ts`). Soltos, os arquivos entram no campo e esperam o enviar (`handleFilesDropped` → `adicionarArquivosExternos`); sem a conversa ativa, nada. Solto sobre o próprio campo, o arquivo entra no ponto do mouse (`aoSoltarNoCampo`, o `posAtCoords` do editor). A segunda frase do cartão do web ("Imagens mostrarao uma previa antes de enviar") é antiga e fica de fora, como pede a linha da 4.14.

No desktop, o campo é o simplificado (a faixa de anexos acima do campo, da 4.3, até o FC-416): os arquivos soltos vão para a faixa, pelo mesmo caminho dos escolhidos no "Anexar".

O Aylis só entrega o arquivo do sistema às folhas `FileInput` e `FileDropZone` (IR-54) e não sabe onde o mouse está durante o arrasto (IR-55).

## O que foi feito
- **A zona (`app/forms/principal.json`):** a `zonConversa`, uma `FileDropZone` no `lytConversa`, depois do "Selecione uma conversa." (`client`, escondida, `hit_test: false`, `cursor: default`, `multiple`, `title` vazio), com o `on_change`, o `on_file_enter` e o `on_file_leave`. O `chat.json` não mudou.
- **A camada (`app/forms/chat/soltar_arquivos.json`, o `frmSoltarArquivos` novo, registrado no `Conversa.aylisproj` com `auto_create: false`):** o form com o fundo `primaria/20` e, no meio, o `pnlCartaoSoltar` (360×188, `padding` 32) com o círculo do ícone (`pnlIconeSoltar`, 80 px, o `material:cloud_upload` em `primaria`) e o texto "Solte para enviar o arquivo" (20, seminegrito, `texto_titulo`), 16 px abaixo do círculo: o `p-8`, o `gap-4`, o `p-4` do círculo e o `h-12` do ícone do web.
- **O tema (`app/themes/conversa-claro.json`):** o `Panel.camada_soltar` (o `superficie`, a borda tracejada de 2 px em `primaria`, o raio 12 e a sombra `lg`) e o `Panel.icone_soltar` (o `primaria/10`, redondo).
- **`app/locales/pt-BR.json`:** "Solte para enviar o arquivo".
- **`app/rust/src/telas/chat/soltar.rs` (novo):**
  - o `preparar` põe a camada na zona, escondida, na primeira conversa aberta (guardada no `Ui`, o `CamadaDeSoltar`);
  - o `por_o_chat_embaixo` põe o chat recém-criado como o primeiro dos filhos da zona (pintado antes da camada);
  - o `mostrar_a_camada` mostra ou esconde a camada;
  - o `soltar` esvazia o `files` da zona (`set_prop_quiet`: ela só avisa quando a lista muda, e o mesmo arquivo solto de novo não chegaria) e entrega os caminhos ao ViewModel do chat aberto.
- **`app/rust/src/telas/chat/ligacao.rs`:** o `abrir` cria o chat dentro da zona (antes, no `lytConversa`), embaixo da camada, e mostra a zona com o chat; o `fechar` esconde a zona (sem conversa, soltar não faz nada).
- **`app/rust/src/telas/chat/mod.rs`:** o `anexar_soltos` do `ChatViewModel`, que manda os caminhos juntados com `;` para a mesma fila do `anexar_do_dialogo`. A tarefa `por_na_faixa` (4.3) os separa (`caminhos_do_dialogo`, o contorno da IR-50), descreve, aplica as permissões, o limite e o repetido e põe no fim da faixa, na ordem de chegada.
- **`app/rust/src/forms/principal.rs`:** os handlers `zonConversa_change`, `zonConversa_file_enter` e `zonConversa_file_leave`.
- **`app/rust/src/forms/chat/soltar_arquivos.rs` (novo, do gerador):** o form da camada, sem eventos.
- **O gerado (`aylis-tool generate`):** `app/code-sync.json`, `app/rust/generated/` (a classe `FileDropZone` e o form novo) e `app/assets/icons/material.txt` (o `cloud_upload`).
- **`app/rust/tests/chat.rs`:** o `chats` conta os chats dentro da zona e confere que nenhum fica fora dela.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** as IR-54 (P3) e IR-55 (P2), na tabela, no detalhe e na ordem (Etapa 9). Nada mudou no Aylis.

## Como foi verificado
- **`app/rust/tests/arrastar_e_soltar.rs` (novo, 2 testes e a foto, sem janela, com os servidores falsos e os arquivos numa pasta temporária).** O arrasto é o que a plataforma do Aylis faz com os eventos do winit: um `files_hover` por arquivo que passa por cima e, ao soltar, um `files_hover(None)` e um `drop_files` por arquivo.
  - *soltar três arquivos sobre a conversa mostra a camada e os põe na faixa na ordem, sem enviar:*
    - o chat fica dentro da zona, embaixo da camada escondida, e ocupa a zona;
    - passando por cima das mensagens, a camada aparece e cobre o chat, com o cartão no meio, o ícone e o texto do web, e só ele (sem a frase da prévia);
    - saindo sem soltar, a camada some, e nada entra;
    - soltos, a camada some, e a foto, o PDF e o texto (com `;` no nome) entram na faixa na ordem;
    - nenhum `PUT /mensagem` nem `PUT /anexo`; o campo segue vazio, com o enviar à mostra;
    - o PDF tirado da faixa e solto de novo volta, no fim;
  - *solto fora da conversa entra sem a camada, e sem conversa nada:*
    - sem conversa aberta, a zona fica escondida, e ninguém aceita o arquivo;
    - com a conversa aberta e o mouse parado na lista das conversas (a posição velha, IR-55), a camada não aparece, mas a foto entra;
    - na seção Atividades, soltar não faz nada;
    - com a conversa fechada, a zona some de novo, e soltar não faz nada.
- **Foto** (teste ignorado `foto_da_camada_de_soltar`): `target/fotos/soltar-arquivos.png`. Olhada: a camada azul sobre o chat inteiro (cabeçalho, mensagens e campo), o cartão branco no meio com a borda tracejada azul, a sombra, o círculo azul-claro com a nuvem e o texto. A lista das conversas fica de fora, como o `<main>` do web. O web ainda desfoca o fundo (`backdrop-blur-sm`); aqui, não.
- `cargo test -p conversa` (todos os `.rs` da worktree tocados antes de cada comando de cargo): todos passaram. Numa das voltas, o `as_bolhas_mostram_o_texto_como_foi_escrito` (`mensagens_do_chat.rs`) falhou e passou nas três seguintes: o intermitente já anotado nos registros `2026-11-13-42` e `2026-11-14-04`. `cargo fmt --check` e os dois *clippy* do `conversa`: limpos.
- **Provocações: 13 de 13 pegas** (uma de cada vez, cada arquivo restaurado e conferido):
  - na zona: o `files` que não esvazia (o PDF não volta); a zona que não aparece com o chat; a que fica com o chat fechado; a zona à mostra sem conversa (no `principal.json`);
  - na camada: o `on_file_enter` que não a mostra; o `on_file_leave` que não a esconde; o chat por cima dela; a camada que nasce à mostra; outro texto no cartão (no `soltar_arquivos.json`);
  - no caminho até a faixa: o `on_change` da zona que não solta; o solto que não chega ao ViewModel; o nome com `;` partido (sem a regra do caminho absoluto);
  - no `chat.rs`: o chat criado fora da zona.
- **O que fica para a pessoa (👤):** a linha "Teste:" (arrastar três arquivos do Explorer de verdade) pede alguém arrastando. A ordem com que o Explorer manda os arquivos é a dele (a seleção); o app os põe na ordem em que chegam.

## Decisões
- **A zona como contêiner do chat (contorno da IR-54):** a camada fica num form próprio (`frmSoltarArquivos`), sem mexer no `chat.json`. A `FileDropZone` desenha a moldura dela, que o chat cobre por inteiro (o `fundo` do `frmChat`).
- **A camada só sobre a conversa, e o arquivo aceito em toda a seção (contorno da IR-55):** sem a posição real, a camada só aparece quando a última posição do mouse na janela cai sobre o chat. O arquivo solto em outro ponto da seção das conversas chega à zona pela procura de reserva do `Ui::drop_files` (só os controles à mostra: em outra seção, nada). A outra saída, a camada em toda a janela, mostraria a camada até quando o arquivo vai cair na lista das conversas.
- **"No ponto do mouse" fica ⛔:** o campo do desktop é o simplificado, com a faixa (FC-416), e o Aylis não diz onde o mouse está (IR-55). Volta com o campo completo (FC-415/FC-416) e a IR-55.
- **O mesmo caminho do "Anexar":** os soltos passam pela mesma fila e pelas mesmas regras (as permissões, o limite de 1 GB, o repetido e o motivo na faixa de erro), na ordem de chegada.

## Pendências / próximos passos
- **IR-54** (P3) e **IR-55** (P2) no Aylis: com o evento de arquivo num contêiner e a posição real, o app tira a `zonConversa`, e a camada acompanha o mouse.
- **4.14 "no ponto do mouse":** com o campo completo (FC-415/FC-416).
- **Para quem junta as branches:** a `zonConversa` no `principal.json` (o chat agora nasce dentro dela) e o `frmSoltarArquivos` no `Conversa.aylisproj`. Um teste que procure o chat nos filhos do `lytConversa` precisa procurar na zona (como o `chats` do `chat.rs`).

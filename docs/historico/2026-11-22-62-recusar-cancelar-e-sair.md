# 2026-11-22 · 62 · Etapas 6.8 e 6.12: o recusar de um pedido só, o cancelar e o sair

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código, testes e documentação
- **Itens:** `TODO.md` 6.8 (a linha do "Recusar") e 6.12; FC-707, FC-711; CHA-05, CHA-09; IR-80 🆕
- **Branch:** `lote/2026-11-22-r7-a`
- **Commits:** `8e50d7c` (o `wip` da queda da sessão: o código, os testes e o registro começado); `1a18b45` (a provocação desfeita, as provocações e o fim do bloco); as marcas no `TODO.md` no commit seguinte

## Contexto
**6.8, o recusar.** O gerenciador (6.2) já recusava uma vez só: o `recusar` só age com a chamada tocando, e o `recusar_agora` fecha a chamada antes de avisar o servidor. A janela da recebida e o toast (6.7, registro `2026-11-15-49`) chegam ao mesmo `recusar`. O pedido da rodada 7: provar com testes que dois cliques (ou a janela e o toast juntos) fazem um pedido só.

O *fallback* do "Atender" (vídeo e áudio → só áudio → só recepção) depende da mídia, e o ADR 0004 continua proposto: fica dito na linha, sem marcar.

**6.12, cancelar e sair.** O `desligar` do gerenciador já era o comando único:
- chamando → `POST /chamada/cancelar`;
- tocando → `recusar`;
- conectando ou na chamada → `POST /chamada/sair`;
- no meio, o "Encerrando...".

A janela de "chamando" da 6.6 (registro `2026-11-22-61`) já chamava o `desligar` pelo botão vermelho. Faltavam a bandeja e os botões da miniatura da barra de tarefas.

As referências: o web (`stores/call.ts`, o `cancelarChamada` e o `sairChamada`; o botão de desligar do `CallWindow.vue`) e o Kotlin (`GerenciadorChamadas.kt`, o `desligar`). Nenhum dos dois tem bandeja nem miniatura: são do desktop (doc 03 §7.6, doc 06 FC-711).

## O que foi feito

### A bandeja e a miniatura na janela de "chamando"
- **`app/forms/chamada/chamando.json`:** no fim dos filhos, sem mexer nos de antes:
  - o `Taskbar` `tskChamando`, com o `on_button`;
  - o `PopupMenu` `pmnChamando`, com o `mniDesligarNaBandeja` ("Cancelar a chamada") e a divisória `mniSeparadorDaChamada`.

  O `aylis-tool generate` refez o `generated/` e o `code-sync.json`.
- **`app/rust/src/telas/chamada/chamando.rs`:**
  - **Abrir:** ao abrir, o `por_na_bandeja` leva o item e a divisória para o alto do `pmnBandeja` da principal (`set_parent` e `set_child_index`). O `principal.json` não muda.
  - **O clique:** é ligado pelo `ui.on` ao comando único. O `on_click` no JSON não serviria: o handler procuraria a instância pelo form de agora, a principal, como na IR-73.
  - **Os textos:** o `preencher` dá ao item o texto da fase (`texto_na_bandeja`: "Cancelar a chamada" enquanto chama, "Sair da chamada" depois). No "Encerrando..." o item fica travado, como o botão.
  - **Fechar:** o `fechar` solta o form e os dois itens de uma vez (`free_many`), e o menu da bandeja volta ao de sempre.
- **`app/rust/src/forms/chamada/chamando.rs`:** o `tskChamando_button`. O botão 0 é o botão vermelho: posta o mesmo `telas::chamada::desligar`.
- **`app/locales/pt-BR.json`:** "Cancelar a chamada".

### A miniatura: IR-80
Conferi o Aylis só lendo, na `aylis-conversa`:
- **O que existe:** a barra de botões da miniatura existe (o `ITaskbarList3` em `aylis-platform-winit/src/win32.rs`, pelo `buttons` do `Taskbar`, com o `on_button`).
- **O ícone:** cada botão lê o ícone do disco (`std::fs::read`). Não lê dos recursos do app (o `TrayIcon` lê) nem do catálogo (`material:`).
- **Esconder e travar:** um botão posto nunca some nem trava.

Então o `tskChamando` fica com o `buttons` vazio e o `on_button` já no comando: sem o ícone, o botão seria um quadrado vazio. A IR-80 está no doc 09, com a proposta e o "pronto quando".

### Os testes
- **`app/rust/tests/chamada_recebida.rs` (6.8, +3):**
  - dois cliques no "Recusar" da janela;
  - dois toques no "Recusar" do toast;
  - a janela e o toast juntos.

  Cada um faz **um** `POST /chamada/recusar {"id":20}`, e nada de `entrar`.
- **`app/rust/tests/iniciar_chamada.rs` (6.12, +6):** a cena ganhou o socket conectado (o 54 do Bruno), os dados da chamada trocáveis e o atraso nas ações.
  - **O "Cancelar" da janela**, com dois cliques: um `POST /chamada/cancelar {"id":10}`; o `chamando.mp3` para (`Parou` no laço falso), e a janela é solta.
  - **A bandeja:** o "Cancelar a chamada" e a divisória no alto do menu, com o resto como estava. O clique do item cancela, e no fim o menu volta ao de antes, sem o item.
  - **A miniatura:** o `on_button` do botão 0 cancela, e o do 1 não faz nada. O `buttons` está vazio (IR-80).
  - **O "×":** a janela vai para a barra de tarefas (`WindowCommand::Minimize`). A chamada continua tocando, e nada vai ao servidor.
  - **O "Encerrando...":** com o servidor lento (800 ms), o botão e o item da bandeja ficam travados, e o toque já parou.
  - **Na ativa** (o Bruno atende; o 54 e os dados com ele "Entrou"):
    - "Em chamada", e "Sair da chamada" no botão e na bandeja;
    - o `chamando.mp3` para;
    - o botão manda **um** `POST /chamada/sair {"id":10}`;
    - o histórico aberto lê de novo, uma vez, depois da espera (a junção da rodada 6).

## Como foi verificado
- `cargo fmt`; os dois `clippy` do `conversa` (`--all-targets -D warnings` e a regra de produção).
- `cargo test -p conversa --test iniciar_chamada --test chamada_recebida --test textos_e_cores`: 13, 17 e 3 passam.
- `cargo test -p conversa-chamada -p conversa` no fim do bloco.
- **Provocações: 12 de 12 pegas** (`provocar-lote.ps1`, cada uma restaurada):
  1. o `recusar_agora` manda dois `recusar`;
  2. sem o "Encerrando..." (o `definir(encerrando)` some);
  3. na ativa, o `desligar` cancela em vez de sair;
  4. o item da bandeja sem o clique;
  5. o item no fim do menu da bandeja;
  6. o `fechar` solta só o form, e os itens ficam na bandeja;
  7. o item da bandeja sempre ligado;
  8. o botão e o item sempre ligados (`pode = true`);
  9. o "Sair da chamada" na bandeja enquanto chama;
  10. qualquer botão da miniatura desliga;
  11. o "×" não minimiza;
  12. nada vai para a bandeja.
- A sessão caiu no meio da 10 (2026-11-22): o `wip` `8e50d7c` levou o `EventArgs::Value(_)` da provocação. Achado na conferência do `wip` e desfeito neste commit; a 10, a 11 e a 12 rodaram de novo.
- ⚠️ 👤 **Não feito (toca como chamada real):** cancelar no desktop e ver o toque parar no web; sair pela miniatura com outra conta na chamada. A linha fica `[ ]`.

## Decisões
- **A linha do "Recusar" (6.8) não precisou de código.** O gerenciador já fazia um pedido só; os testes provam o caminho inteiro da tela: o clique, o `post`, o gerenciador e o servidor falso.
- **O item da bandeja é do form da janela e só mora no menu da principal enquanto ela está aberta.** Assim o `principal.json` (de todos os lotes) não muda, e o item não fica à mostra sem chamada. A outra saída seria criar o item pelo código (`ui.create`), que as regras deixam para o último caso.
- **O item vai no alto do menu**, antes do "Abrir Conversa": numa chamada, é o que se procura primeiro.
- **A miniatura fica ligada e sem botão (IR-80)**, em vez de um botão sem ícone.

## Pendências / próximos passos
- **IR-80:** o ícone dos botões da miniatura pelos recursos e pelo catálogo, e o esconder e o travar. Com ela, o app põe o `buttons` do `tskChamando` e trava o botão no "Encerrando...". A 6.17 pede mais três botões (mudo, câmera, sair).
- **6.8:** o *fallback* da mídia e o teste dele ficam para a 6.4 e o ADR 0004.
- **O ⚠️ 👤 da 6.12:** avisar o responsável antes.
- **O "Sair do Conversa" com uma chamada (DSK-04)** ainda não sai dela, porque não é linha deste lote. O comando único já está pronto para isso (`telas::chamada::desligar`).
- **Para quem junta as branches:**
  - o `chamando.json` ganhou dois componentes no fim;
  - o `pmnBandeja` da principal recebe dois itens em tempo de execução, nas posições 0 e 1, enquanto a janela de "chamando" está aberta. Quem conta os itens da bandeja nos testes conta sem chamada;
  - o `pt-BR.json` ganhou "Cancelar a chamada".

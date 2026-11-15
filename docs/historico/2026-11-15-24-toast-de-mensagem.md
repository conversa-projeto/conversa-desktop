# 2026-11-15 · 24 · Etapa 5.3: o toast de mensagem, um por conversa e em silêncio

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (o contorno da IR-19 para o silêncio e a IR-62 nova, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 5.3 (e a linha do silêncio da 5.2, a parte ⛔ da 2.17 e o Teste da 3.13); FC-603, FC-314; NOT-01, NOT-02; IR-19 (o contorno do silêncio), IR-62 (nova); S3, S47 (a chave por `mensagem_id`)
- **Branch:** `lote/2026-11-15-r4-a`
- **Commits:** `3755148` (o código, o doc 09, este registro e o índice); as marcas do `TODO.md` no commit seguinte

## Contexto
O web mostra a notificação do navegador na mensagem nova de outra pessoa (`stores/chat.ts`): o título é o nome de quem mandou (ou "Nova mensagem"), o corpo é o resumo da mensagem pelo tipo, o ícone é a foto do contato (ou a da conversa, ou o logo), o `tag` é a conversa (a nova troca a anterior) e vai com `silent: true`, porque o som é do app (`utils/sound.ts`). O Kotlin faz o mesmo (`notificacoes/NotificadorMensagens.kt`). A regra de quem notifica já estava no núcleo desde a 2.11 (`AvisosDeMensagem`: nem a minha, nem a da conversa aberta com a janela focada, nem a arquivada), e o som de mensagem saiu na 5.2. Na 5.2 o toast em silêncio ficou ⛔ pela IR-19: o Aylis não põe o `<audio silent="true"/>` no XML do toast.

O WS 2 não diz a conversa nem a mensagem (S3, S47): o núcleo pergunta ao `/mensagens/novas` e busca as mensagens de cada conversa pelo `GET /mensagens` (a sincronização da 1.15). O toast sai depois disso, com a mensagem já no banco local.

## O que foi feito
- **`crates/conversa-modelo/src/toast.rs` (novo; `lib.rs` com o `pub mod`):** o que o toast diz, sem tela:
  - o `ResumoDoToast` pelo tipo do primeiro conteúdo (o de menor `ordem`), como o `resumoMensagem` do web: o texto em uma linha (as menções como `@Nome` e o bloco de código como "Código (linguagem)", pelo resumo da lista), "Imagem", "Gravação de áudio", "Áudio", "Figurinha", "Votação", "Localização" e "Arquivo" (também a chamada e o tipo desconhecido);
  - o `CorpoDoToast` (a mensagem, ou a resposta a uma postagem, 5.9), o `ToastDeMensagem` (a conversa, a mensagem, o título, o corpo, a hora e a foto) e o `identificador_do_avatar` (o fim do caminho da URL assinada, validado como o dos anexos, `^[0-9a-f]{64}$`, para o cache);
  - o `ToastAberto` e o `MotivoDoFechamento`, para a 5.5.
- **`crates/conversa-dados/src/toasts.rs` (novo; `lib.rs` com o `mod` e o `pub use`):** o `ToastsDeMensagem`, ligado pelo núcleo (`nucleo.rs`: a peça criada com o banco e a sincronização, as tarefas guardadas, o `toasts()`):
  - segue os `Aviso` do `AvisosDeMensagem` (assinados antes de a sincronização começar): no `Mostrar`, para cada conversa, a não lida de outra pessoa mais nova (`Banco::nao_lidas_de_outros`, sem as ocultas), com o nome completo do contato (senão o `remetente` da mensagem), a foto do contato (senão a da conversa) baixada pelo cache de anexos com o SHA-256 conferido, em até 3 s (`ESPERA_DO_AVATAR`; depois, vai o ícone do app), e a hora da mensagem;
  - a chave é o `mensagem_id`: a mensagem já avisada na conversa (ou uma mais velha) não tem toast de novo (o WS 2 repetido, a sincronização que volta); a mensagem já lida também não (o contador da conversa zerado com a última mensagem depois dela);
  - antes de sair, confere de novo a conversa aberta com a janela focada e a arquivada (podem ter mudado enquanto a foto baixava) e se a conversa não fechou o toast nesse meio-tempo (uma marca por conversa);
  - o `Aviso::Fechar` (a conversa arquivada) e o `fechar` (o clique) tiram o toast da conversa (`AvisoDeToast::Fechar`);
  - nada do título nem do corpo no registro: só os ids.
- **`crates/conversa-dados/src/avisos.rs`:** o `em_foco()` (a conversa aberta com a janela focada, agora).
- **`crates/conversa-sistema/src/toast.rs` (novo; `lib.rs` com o comentário e o `pub mod`; `Cargo.toml` com as *features* `Data_Xml_Dom`, `Foundation`, `UI_Notifications` e `Win32_System_Registry` do `windows`):** o toast do Windows com o som do app (o contorno da IR-19):
  - o `PedidoDeToast` (o AUMID, o nome do app, o título, o corpo, a imagem, a etiqueta, as ações, o silêncio, o fixo e o progresso) e o *trait* `ToastsDoSistema` (`mostrar` com o `ao_tocar` e `esconder`);
  - o `xml_do_toast`: o mesmo XML do `notify.rs` do Aylis (o `launch`, o texto escapado, a imagem redonda ao lado ou grande, os botões) e o `<audio silent="true"/>` no silencioso;
  - no Windows, o `ToastsDoWindows` (WinRT): o AUMID no `HKCU\Software\Classes\AppUserModelId` na primeira vez (como o Aylis), a imagem copiada para o temporário com a extensão do tipo de verdade (o cache de anexos guarda sem extensão, e o toast só lê PNG, JPEG e GIF pela extensão; o WebP fica de fora), o `Tag` com a etiqueta (a mesma troca o anterior), o `Activated` no `ao_tocar` e o `Hide` no `esconder`.
- **`app/forms/toasts/toast.json` (novo; `app/Conversa.aylisproj` com o form, `auto_create: false`):** o `frmToast`, só com o `Notification` `ntfMensagem` (o `app_name` "Conversa", o `app_id` "Conversa.Desktop", a prioridade baixa e o `on_click`), fora da barra de tarefas. O gerado (`aylis-tool generate` e `cargo fmt -p conversa`): o `generated/components/forms/toasts_toast.rs`, o `code-sync.json` e os índices do gerador.
- **`app/rust/src/forms/toasts/toast.rs` (novo):** o `Data` com a conversa e o `ntfMensagem_click`, que posta o `ao_clicar`.
- **`app/rust/src/telas/toasts/` (novo; `telas/mod.rs` com o `pub mod`):**
  - `mod.rs`: o número do toast (a conversa mais 1000, acima dos avisos da janela), o título ("Bruno Lima · 14:05", com a hora local; sem o nome, "Nova mensagem"), o corpo (os textos do resumo) e o `deve_mostrar`, o ponto único antes de o toast sair, onde o "não perturbe" (5.10, o lote B) liga;
  - `ligacao.rs`: um `frmToast` por conversa (a IR-62: o clique não diz qual toast foi), com o título, o corpo, a foto (se o arquivo existe) e o número postos antes do `Notification::show`; o fechar faz o `cancel` e solta o form; o clique fecha o toast, traz a janela, mostra o Chat e abre a conversa pelo `chat::ligacao::abrir`, que recarrega a aberta (3.13) e foca o campo; sem o serviço de notificações do sistema, nada sai (o Aylis mostraria o texto dentro da janela);
  - `servico.rs`: o `ToastsEmSilencio`, o serviço de notificações do app no lugar do do Aylis (o `SystemNotification` vira o `PedidoDeToast`; a prioridade baixa vai em silêncio; o toque volta ao componente pelo `Poster`, no `on_click` ou no `on_action`), e o `usar_os_toasts_do_sistema`.
- **`app/rust/src/telas/principal/ligacao.rs`:** no `seguir_a_sessao`, a ponte dos avisos de toast do núcleo, depois da dos avisos.
- **`app/rust/src/main.rs`:** o `usar_os_toasts_do_sistema` antes de o app abrir (o Aylis só põe o serviço dele quando não há nenhum).
- **`app/locales/pt-BR.json`:** "Gravação de áudio", "Grupo", "Nova mensagem", "Usuário {0}", "Votação" e "{0} respondeu a uma postagem" (os da resposta a postagem entram com o corpo, que já os monta; o toast dela é da 5.9).
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** na IR-19, o contorno do silêncio (a tabela e o detalhe, com o "pronto quando"); a **IR-62** nova (a tabela, o detalhe e a ordem, na Etapa 5).

## Como foi verificado
- **`crates/conversa-modelo/src/toast.rs` (7):** o resumo de cada tipo, o texto com a menção e o código, o conteúdo de menor `ordem`, o identificador da foto (o que não é SHA-256 fica de fora) e três do `ToastAberto` (para a 5.5).
- **`crates/conversa-dados/tests/toasts.rs` (novo, 6, com o banco em memória e o servidor e o socket falsos):**
  - *um toast por conversa:* um lote com duas conversas dá dois toasts, com o nome completo do contato ("Bruno Lima", não o "Bruno" da mensagem; quem não está nos contatos, o nome da mensagem), o resumo ("oi @Ana Souza", "Imagem") e a hora da mensagem; a nova da mesma conversa dá outro toast dela (a tela troca pelo número);
  - *a chave é o `mensagem_id`:* um lote novo da conversa com uma mensagem que já chega apagada avisa de novo, e a não lida mais nova à mostra, que já teve toast, não tem outro;
  - *quem não notifica:* a minha, a da conversa aberta com a janela focada e a da arquivada não têm toast (a de outra conversa, no mesmo lote, tem);
  - *a foto:* a do contato vai no toast pelo cache de anexos (o arquivo com o PNG do servidor falso), e quem não tem foto vai sem;
  - *a conversa aberta enquanto a foto baixa:* com a foto demorando 800 ms, a pessoa abre a conversa (com a janela focada) antes de ela chegar, e o toast não sai;
  - *a regra D14:* com o socket fechado (a sessão bloqueada), a mensagem chega pela atualização de 200 ms do teste e tem toast, e as buscas seguintes não o repetem.
- **`crates/conversa-sistema/src/toast.rs` (5):** o XML de cada pedido (o texto escapado, a imagem redonda e a grande, os botões, o fixo e o `<audio silent="true"/>` só no silencioso) e a extensão da imagem pelos primeiros bytes. Nenhum mostra toast.
- **`app/rust/src/telas/toasts/mod.rs` (3):** o número do toast (e o que não cabe), o título com e sem o nome e o corpo de cada resumo e da resposta a postagem.
- **`app/rust/tests/toasts.rs` (novo, 3, sem janela, com o `ToastsDoSistema` falso no lugar do Windows):**
  - *em silêncio, um por conversa:* pelo caminho de verdade (o WS 2, a sincronização, os avisos e a ponte da tela), o pedido sai com o AUMID "Conversa.Desktop", o nome "Conversa", "Bruno Lima · HH:mm", "Mensagem 301", o número 1042 e o silêncio, sem botões; a outra conversa dá o 1044; a nova da direta troca o 1042 (continuam dois, nenhum escondido); um `frmToast` por conversa;
  - *o clique abre a conversa:* o toque no corpo (o `ao_tocar` guardado pelo falso) abre a direta no Chat (a conversa aberta no núcleo e no `frmChat`), tira o toast (o `esconder` do 1042) e solta o form; com ela aberta e a janela focada, a mensagem nova dela não tem toast, e a da outra conversa tem;
  - *sem o serviço do sistema, nada sai:* o núcleo pede o toast, e nenhum `frmToast` aparece.
- **A bateria:** `cargo fmt`, os dois `clippy` (`--all-targets -D warnings` e o de produção sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented`) do `conversa-modelo`, do `conversa-dados`, do `conversa-sistema` e do `conversa`, e os testes: o `cargo test -p conversa-modelo -p conversa-dados -p conversa-sistema` (tudo verde; numa rodada o *doctest* do `conversa-dados` deu "can't find crate for `conversa_sessao`", da pasta `target` em comum com outro lote, e passou sozinho logo depois) e o `cargo test -p conversa` inteiro (61 binários, 362 testes, nenhuma falha; os 31 ignorados são as fotos e os de máquina).
- **Provocações (13 de 13 pegas, `provocar-lote.ps1`, cada uma restaurada):** no `conversa-modelo`, o conteúdo de maior `ordem` e a imagem como "Arquivo"; no `conversa-dados`, a chave que deixa passar a mesma mensagem (`>` no lugar de `>=`), o toast sem o nome do contato, o toast sem a foto e a conferência da conversa aberta e focada tirada do `emitir` (esta passou na primeira rodada: a regra dos avisos já barra a mensagem da conversa na tela, e a conferência de novo só conta quando a conversa abre enquanto a foto baixa; o teste *a conversa aberta enquanto a foto baixa* entrou e a pegou); no app, o mesmo número para todos os toasts, o toast com o som do Windows, o clique que não fecha o toast, o toast dentro da janela sem o serviço, o clique que vira ação e o form do toast que não é solto; no `conversa-sistema`, o XML sem o `<audio silent="true"/>`.
- **Sem foto:** o toast é desenhado pelo Windows, fora do form (o `frmToast` não aparece: só leva o `Notification`); nada mudou no desenho da janela.
- **Nenhum teste mostra toast nem toca som:** o `do_sistema()` só roda no `main`; os testes usam o falso (ou nenhum serviço).

## Decisões
- **O silêncio pelo serviço do app (o contorno da IR-19):** o serviço de notificações do Aylis é trocável, e o Aylis só põe o dele quando não há nenhum. O app põe o dele, com o mesmo XML e o `<audio silent="true"/>`; o `Notification` continua sendo quem mostra. Assim a linha do silêncio da 5.2 sai do ⛔.
- **Um form por conversa (o contorno da IR-62):** o `on_click` do `Notification` não diz qual toast foi tocado; com um form por conversa, o `Data` diz.
- **O toast só sai com o serviço do sistema:** sem ele (os testes de tela que não o põem), o `Notification` mostraria o texto dentro da janela, e isso não é o toast.
- **A hora vai no título** ("Bruno Lima · 14:05"): o toast do Windows mostra a hora de chegada no canto, mas o pedido pede o `HH:mm` da mensagem (a que chega pela sincronização pode ser de antes).
- **A foto espera até 3 s:** depois, o toast vai com o ícone do app, como o web sem foto.
- **A conferência de novo antes de sair:** a foto pode demorar, e a conversa pode ter sido aberta, arquivada ou lida nesse meio-tempo.

## Pendências / próximos passos
- **5.3 Testes ⚠️ 👤:** os dois com o toast de verdade (o web mandando, o som uma vez, o nome "Conversa", o "não perturbe" e a tela cheia do Windows) e a foto no toast de verdade (o recorte redondo) ficam para o responsável.
- **3.13 Teste ⚠️ 👤:** o clique num toast de verdade; o mesmo caminho, com o falso, está no `app/rust/tests/toasts.rs`.
- **IR-19:** com o `<audio silent="true"/>` no Aylis, o app tira o `usar_os_toasts_do_sistema` e o `toast.rs`.
- **IR-62 🆕:** com o toque dizendo o toast, o app fica com um `Notification` só.
- **5.10 (o lote B):** o "não perturbe" liga no `telas::toasts::deve_mostrar`.
- **Para quem junta as branches:** o `.aylisproj` ganhou o `frmToast` no fim da lista (o gerado vem junto: rodar o `aylis-tool generate` de novo depois de juntar os forms); o `principal/ligacao.rs` ganhou a ponte dos toasts no `seguir_a_sessao`, depois da dos avisos; o `main.rs` ganhou o `usar_os_toasts_do_sistema`; o `telas/mod.rs` ganhou o `pub mod toasts`; o `conversa-sistema`, o `conversa-dados` e o `conversa-modelo` ganharam um `mod` cada no `lib.rs` (e o `conversa-dados`, o `pub use`); o `nucleo.rs` ganhou o campo `toasts`.

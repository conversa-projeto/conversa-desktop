# 2026-11-27 · 07 · O clique no toast abre a conversa também com o app fechado (ativação por protocolo)

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (a IR-19, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** CON-12; `TODO.md` 5.1 (a IR-19) e 5.8 (duas linhas novas); IR-19 (a ativação com o app fechado), IR-17 e IR-16 (o protocolo e a instância única, já em uso); NOT-02
- **Branch:** `iron`
- **Commits:** nenhum ainda (pedido do responsável: a sessão principal compila, testa e commita tudo junto)

## Contexto
O clique no toast do Windows abria a conversa só com o app aberto ou na bandeja: o toast saía com o `launch="clique"` e o `activationType="foreground"`, que chega ao app pelo `Activated` do WinRT. Com o app fechado, o toast fica na Central de Notificações e o clique se perde: o app desktop sem pacote (o AUMID no `HKCU`) só é acordado pelo `foreground`/`background` com um ativador COM (a IR-19, "ativação com o app fechado").

O app já tinha o resto do caminho: o protocolo `conversa://` registrado no `HKCU` (5.8, o contorno da IR-17), o `conversa://conversa/<id>` lido com os ids validados (`ler_link`), o link do começo guardado até a lista chegar e a instância única que repassa os argumentos (1.17).

## O que foi feito
- **`crates/conversa-sistema/src/toast.rs`:** o `PedidoDeToast` ganha o `link` (o endereço que o corpo abre) e o `acoes_pelo_link` (os botões que abrem o mesmo endereço). Com o link, o `<toast>` sai com `launch="<link>" activationType="protocol"` e os botões do `acoes_pelo_link` com `arguments="<link>" activationType="protocol"`; os outros botões continuam no `foreground`; sem o link, tudo como antes (`launch="clique"`). O link vai escapado como o resto do XML. Dois testes novos do XML.
- **`crates/conversa-sistema/src/protocolo.rs`:** o `link_da_conversa(id)` monta o `conversa://conversa/<id>` (o mesmo que o `ler_link` aceita; `None` para o id ≤ 0), com o teste de ida e volta.
- **`app/rust/src/telas/toasts/mod.rs`:** o `conversa_do_toast(numero)`, o contrário do `id_da_notificacao` (só os números acima de 1000 são de conversa: os avisos da janela, 1 e 2, e a chamada, 3, ficam sem link), com o teste.
- **`app/rust/src/telas/toasts/servico.rs`:** o `pedido_de` põe o link e o "Responder" no `acoes_pelo_link` no toast de conversa; o `entregar` ignora o toque que chega pelo `Activated` com um argumento do `conversa:` (se o Windows também o mandar, a conversa não abre duas vezes: quem abre é o link).
- **`app/rust/src/telas/principal/links.rs`:** o link fecha o toast da conversa antes de abrir (como o `ao_clicar` do toast), também quando a conversa já estava aberta ou não é da conta. Fora do `ligacao.rs`.
- **`app/rust/src/telas/toasts/ligacao.rs`:** só o comentário do módulo (o `ao_clicar` fica para o toque que ainda vier pelo `Activated` com o `clique`).
- **`app/rust/tests/toasts.rs`:** o pedido esperado tem o link e o `acoes_pelo_link`; o clique no corpo e o "Responder" passam a ir como o Windows os entrega (o `tocar_pelo_protocolo`: o `Activated` com o link, que não faz nada, e o link repassado pelo `abrir_de_novo`), nos seis testes que clicavam; no do clique, o `Activated` com o link sozinho não abre nada e deixa o toast. O "Marcar como lida" continua pelo `Activated`.
- **`app/rust/tests/protocolo_conversa.rs`:** `o_endereco_do_toast_com_o_app_fechado_abre_a_conversa_na_partida`: o endereço do pedido do toast 1044 (`conversa://conversa/44`, com o "Responder" no link; os números 1, 2 e 3 sem link) vai ao começo do app como o `main` faria, e o grupo abre quando a lista lenta chega, com a janela à mostra.
- **Docs:** doc 09 (a IR-19: o que o app resolveu e o que sobra, com o tamanho do ativador COM no Aylis); `TODO.md` (a nota na IR-19 da 5.1 e duas linhas na 5.8, uma de código e uma 👤); o CON-12 em `t` no `docs/apresentacao/gerador/estado-desktop.json` e a página `docs/apresentacao/recursos.html` gerada de novo (`node docs/apresentacao/gerador/gen.js`).

## O que a Microsoft diz (conferido pelo que se conhece da documentação, sem baixar nada)
- **O toast do app sem pacote aceita a ativação por protocolo:** o `activationType="protocol"` no `<toast>` e no `<action>` (o *schema* do conteúdo do toast) abre o endereço do `launch`/`arguments` pelo Shell, com o tratador do esquema registrado; para o app desktop sem pacote, é o caminho indicado quando não há o ativador COM (o `foreground` e o `background` só chegam com o app fechado pelo ativador registrado no `CustomActivator` do AUMID).
- **Com o app aberto, o clique vira um processo novo:** o Shell executa o `"<exe>" "%1"` do `HKCU\Software\Classes\conversa`, como qualquer link. O app não depende de o `Activated` vir ou não junto: se vier com o link, é ignorado. O processo novo acha a primeira instância (1.17), repassa o link (com o `AllowSetForegroundWindow`, para a janela poder vir para a frente) e sai antes do núcleo e da janela: uma janela só, e o clique não se perde (se a primeira não atender, a segunda sai com erro, sem abrir outra).

## As ações com o app aberto e com ele fechado
| Toque | App aberto ou na bandeja | App fechado |
|---|---|---|
| Corpo do toast | o link pelo protocolo → instância única → a janela vem e a conversa abre (o toast fecha) | o app começa com o link → a conversa abre quando a lista chega |
| "Responder" | o mesmo do corpo (o campo de mensagem focado) | o mesmo do corpo |
| "Marcar como lida" | o `Activated` (o `foreground`): as não lidas vão ao `POST /mensagem/visualizar`, sem abrir a janela | **nada**: sem o ativador COM, o Windows não tem quem chamar; o toast some e a conversa fica não lida (IR-19) |
| Toast da chamada ("Atender", "Recusar") e avisos da janela | sem mudança (`foreground`) | sem mudança (a chamada só existe com o app aberto) |

## Como foi verificado
- **Não foi compilado nem testado aqui:** no meio do trabalho, o responsável pediu que nada fosse compilado nem commitado pelos agentes; a sessão principal compila e testa tudo junto. O `cargo fmt --check -p conversa -p conversa-sistema` (que não compila) não mostra diferença nos arquivos desta mudança.
- **Para a sessão principal rodar:**
  - `cargo test -p conversa-sistema --lib toast protocolo` (os dois novos do XML e o do `link_da_conversa`);
  - `cargo test -p conversa --lib toasts` (o `conversa_do_toast`);
  - `cargo test -p conversa --test toasts --test protocolo_conversa --test registro_dos_toasts`;
  - `cargo clippy -p conversa -p conversa-sistema --all-targets -- -D warnings`.
- **As provocações propostas** (quebrar, ver falhar, restaurar e atualizar a data do arquivo):
  1. `toast.rs`: o `launch` sem o `activationType="protocol"` → falham os dois testes novos do XML;
  2. `toast.rs`: o "Responder" com o `id` em vez do link no `arguments` → falha o `com_o_link_o_corpo_…`;
  3. `toast.rs`: o link sem o `escapar` → falha o `o_link_vai_escapado_…`;
  4. `servico.rs`: o `pedido_de` sem o link → falham o `o_toast_sai_em_silencio_…` e o `o_endereco_do_toast_…`;
  5. `servico.rs`: o `entregar` sem o desvio do `conversa:` → **esperado: os testes passam**, porque o link no `on_action` cai no "botão de toast desconhecido" do `ligacao.rs` e também não abre nada; o desvio só tira esse aviso falso do registro (anotar o resultado; não é uma provocação que falha);
  6. `links.rs`: sem o `toasts.fechar` → falha o `o_toast_e_o_link_de_uma_conversa_fora_da_lista_…` (o toast fica na central);
  7. `toasts/mod.rs`: o `conversa_do_toast` com `>= 0` → falha o teste dele (o 1000 vira conversa 0).

## Decisões
- **Só no app, sem o Aylis:** o protocolo já existe e a instância única já repassa; o ativador COM fica só para o que precisa de rodar sem janela (o "Marcar como lida" com o app fechado).
- **O link pelo número do toast:** o serviço é o do Aylis (só vê o `SystemNotification`), e o número da conversa já é a regra do app (`id_da_notificacao`, 1000 + id; a chamada documenta os de baixo). Nada de estado a mais entre a tela e o serviço.
- **Só a conversa, sem o `?mensagem=`:** o clique do toast abria a conversa recarregando, sem saltar; continua assim.
- **O "Marcar como lida" continua no `foreground`:** pelo protocolo, ele abriria a janela (o contrário do que o botão promete); fechado, o toque se perde até o ativador COM.
- **O `ao_clicar` fica:** o toque pelo `Activated` com o `clique` (um toast sem link) continua tratado.

## Pendências / próximos passos
- Compilar, rodar os testes acima e as provocações, e commitar (sessão principal); depois, o hash aqui e no `TODO.md`.
- **👤 O teste de verdade (o responsável; mostra toasts e abre o app):**
  1. Com o app aberto na conta A, mandar pelo web (conta B) uma mensagem numa conversa com a A, com a janela do Conversa sem o foco: o toast aparece.
  2. Clicar no corpo do toast: a janela vem e a conversa abre; conferir que **não** abriu uma segunda janela nem um segundo ícone na bandeja.
  3. Fechar a janela no X (bandeja), mandar outra mensagem, clicar em "Responder": a janela volta com a conversa e o campo focado.
  4. Mandar outra, clicar em "Marcar como lida" com o app aberto: a janela fica onde está e a conversa fica lida no web.
  5. Mandar outra mensagem, sair pelo "Sair do Conversa" da bandeja (o processo fecha; conferir no Gerenciador de Tarefas) e abrir a Central de Notificações (Win+N): o toast continua lá. Clicar no corpo: o Conversa abre e, depois de carregar a lista, abre a conversa.
  6. Repetir o 5 com o "Responder": o mesmo.
  7. Repetir o 5 com o "Marcar como lida": esperado **nada** (o toast some, o app não abre, a conversa fica não lida); anotar o que acontecer.
  8. Se o Windows mostrar um aviso de "abrir este link?" ou de escolher um app para o `conversa:`, anotar: o protocolo precisa estar registrado (o app grava a chave ao abrir, 5.8).
- O ativador COM no Aylis (o "Marcar como lida" com o app fechado e a resposta digitada no toast): a IR-19 no doc 09, para o responsável decidir.

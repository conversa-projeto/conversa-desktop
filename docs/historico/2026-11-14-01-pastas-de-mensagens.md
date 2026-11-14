# 2026-11-14 · 01 · Etapa 3.21: as pastas de mensagens

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.21; FC-223; CON-17; S31, S32, S33; IR-46 e IR-47 (novas)
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
A conversa direta tem pastas de mensagens (doc 01 §10.17). Cada pessoa cria as suas, com nome e cor, e pode compartilhar uma com a outra pessoa da conversa. As rotas são estas:
- `GET /pastas?conversa=` lê as pastas;
- `PUT /pasta` cria;
- `PATCH /pasta` muda o nome, a cor ou o compartilhamento;
- `DELETE /pasta?id=` exclui.

O WS 67 avisa que uma pasta da conversa mudou.

O web tem o painel à direita do chat (`PainelPastas.vue`, aberto pelo botão de pasta do cabeçalho) e a loja `stores/pastas.ts`. O Kotlin tem o `PastasRepositorio` e o `Pastas.kt`. Este bloco traz as pastas e o painel.

A pasta aberta, as bolinhas nas bolhas e o "Tirar da pasta" ficam para a 3.22. As sugestões da IA ficam para a 3.23.

## O que foi feito
- **`crates/conversa-rede/src/api.rs`:** as quatro rotas (`pastas`, `criar_pasta`, `alterar_pasta`, `excluir_pasta`), com os DTOs que já existiam (`PastaDto`, `CriarPastaRequisicao`, `AlterarPastaRequisicao`). O `PATCH` manda só o que muda.
- **`crates/conversa-modelo/src/pasta.rs`:**
  - os limites do servidor: 60 caracteres no nome, 50 pastas por pessoa em cada conversa;
  - as oito cores do web em `CORES_PASTA`: a do tema (`""`) e sete do Tailwind;
  - o `rgb_da_cor`: só `#rrggbb` vale cor, o resto é a do tema;
  - o `ordenar_pastas`: pelo nome sem maiúsculas nem acentos, e depois pelo id;
  - o `Pasta::e_minha` e o `nome_para_enviar` (sem os espaços das pontas, e o vazio não vai).
- **`crates/conversa-dados/src/pastas.rs` (novo):** o `PastasRepositorio`, no `SyncManager` e no `Nucleo` (`nucleo.pastas()`).
  - Guarda as pastas lidas, por conversa, num `Estado` (o `watch` das telas).
  - Ler põe a lista em ordem. Criar, renomear, mudar a cor, compartilhar e excluir mudam a lista com a resposta do servidor.
  - A recusa do servidor volta como erro, com o texto dele, e a lista não muda.
  - O WS 67 relê a lista inteira da conversa, sem aplicar o que o aviso diz (S32). Só relê a conversa já lida.
  - A ressincronização relê as conversas lidas.
  - O fim da sessão esquece tudo. Uma geração descarta a resposta pedida antes dele.
- **O painel "Pastas"** (`app/forms/pastas/pastas.json`, `frmPastas`, novo; `app/rust/src/forms/pastas/pastas.rs`; `app/rust/src/telas/pastas/`):
  - **o botão:** o "Pastas de mensagens" (`btnPastas`, no `chat.json`) só aparece na direta. Ele abre e fecha o painel à direita da conversa e fica marcado (`checkable`) enquanto o painel está aberto.
  - **os painéis à direita:** um de cada vez. O das pastas e o do grupo dão lugar um ao outro.
  - **ao trocar de conversa:** entre duas diretas, o painel fica, com as pastas da outra. No grupo, ele fecha. O fim da sessão também fecha.
  - **a lista:** as pastas em ordem, com o ícone na cor da pasta (sem cor, a `primaria`), o nome, as pessoas na compartilhada e o número de mensagens.
    - A dica da pasta da outra pessoa diz de quem ela é. A do ícone de pessoas diz "Compartilhada com…" ou "Compartilhada por…".
    - Sem pastas, aparece o texto do web.
    - Enquanto carrega, e quando dá erro, o painel de estado (com o "Tentar de novo").
  - **a pasta nova:** o "+" abre o campo do nome no topo. O Enter e a saída do foco criam (o `blur` do web). O Esc e o nome vazio não criam.
  - **o menu da minha pasta:** o "⋯" aparece no lugar do número quando o mouse passa na minha linha. Ele abre o menu (um `Popover`) com:
    - **Renomear:** o nome vira campo, com tudo selecionado. O Enter e a saída do foco mandam o nome novo; o Esc desiste; o mesmo nome não vai.
    - **Compartilhar com {nome} / Deixar de compartilhar:** um rótulo que corta com reticências, com o texto inteiro na dica.
    - **as oito cores:** um anel marca a atual.
    - **Excluir:** pede confirmação de perigo. Na compartilhada, a confirmação diz que a pasta sai também da outra pessoa.
  - **a recusa do servidor:** vira o aviso do web, com o título da ação ("Não foi possível criar a pasta"…) e o texto do servidor.
- **`app/themes/conversa-claro.json`:**
  - o `checked` do `Button.acao_do_chat`;
  - os estilos novos `Panel.linha_pasta`, `Panel.cor_pasta`, `Button.item_menu`, `Button.item_menu_perigo` e `Panel.item_menu`.
- **`app/locales/pt-BR.json`:** os 24 textos novos.
- **`docs/design/cores.md`:** o uso das cores. A cor da pasta é dado do servidor, não do tema.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-46 e a IR-47.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (com a classe `Popover`), e o `app/assets/icons/fluent.txt` ganhou os ícones novos.

## Como foi verificado
- **`crates/conversa-modelo` (3 novos):**
  - a ordem pelo nome sem maiúsculas nem acentos, e pelo id;
  - a cor só no formato `#rrggbb`;
  - só o dono muda, e o nome vai sem os espaços das pontas.
- **`crates/conversa-dados/tests/pastas.rs` (novo, 4):** com um servidor falso que responde como o `src/pastas.ts` (a ordem trocada, os limites, o 400, o 403, o 404):
  - ler, criar, renomear, colorir, compartilhar e excluir mudam a lista em ordem, e cada pedido manda só o que muda;
  - a recusa traz o texto do servidor e não muda a lista;
  - o 67 relê a lista inteira só da conversa lida, e a ressincronização também;
  - o fim da sessão esquece as pastas, e a resposta pedida antes dele não volta.
- **`app/rust/src/telas/pastas/mod.rs`:** os textos do web para a minha pasta e para a da outra pessoa.
- **`app/rust/tests/pastas_no_chat.rs` (novo, 4 sem janela e as fotos):** a direta com o Bruno e a direta com a Carla (posta na lista do teste), com o servidor falso das pastas e o socket falso.
  - **`o_botao_so_na_direta_abre_o_painel_com_as_pastas_em_ordem_e_fecha`:**
    - o botão some no grupo e aparece na direta;
    - o clique abre o painel e marca o botão;
    - a ordem: "agenda", "Receitas", "Trabalho". A pasta do Bruno que ele não compartilhou não aparece;
    - as cores no ícone e as dicas;
    - o botão de novo fecha o painel e desmarca, e o X também;
    - um painel à direita de cada vez: o do grupo tira o das pastas (e a marca), e o das pastas tira o do grupo.
  - **`a_nova_pasta_vai_pelo_enter_e_pela_saida_do_foco_e_o_esc_desiste`:**
    - o texto da lista vazia;
    - o campo com o foco;
    - o Esc não cria e não fecha o painel, e o foco volta ao "+";
    - o nome só de espaços não cria;
    - o Enter e a saída do foco criam sem os espaços, com os corpos do `PUT` conferidos;
    - o 400 do limite vira o aviso, só com o "OK".
  - **`o_menu_da_minha_pasta_renomeia_muda_a_cor_compartilha_e_exclui_com_confirmacao`:**
    - o "⋯" só com o mouse na minha linha. Na do Bruno, o número fica;
    - o menu mostra o compartilhar com o nome do Bruno e o anel na vermelha. Com o menu aberto, o "⋯" fica;
    - o Renomear, o Esc, o Enter e a saída do foco;
    - a cor do tema e a azul;
    - o compartilhar, com a dica nova e o "Deixar de compartilhar";
    - o Esc fecha só o menu;
    - a exclusão com a confirmação: primeiro o "Cancelar", depois o "Excluir";
    - os seis pedidos conferidos.
  - **`entre_diretas_o_painel_fica_o_ws67_rele_e_o_grupo_e_o_fim_da_sessao_fecham`:**
    - na outra direta, o painel fica e o botão do chat novo vem marcado;
    - o WS 67 da Carla relê a lista, e a pasta dela aparece com a dica;
    - o grupo fecha o painel;
    - de volta à direta, o painel não volta sozinho;
    - o "Sair da conta" fecha o painel.
  - **`fotos_das_pastas`** (ignorado; roda com `--ignored`): `target/fotos/pastas.png` e `target/fotos/pastas-menu.png`, mandadas ao responsável.
  - Os 4 passaram 5 vezes seguidas.
- **Provocações: 24, e 23 pegas** (cada arquivo restaurado e o hash conferido). As pegas, na tela:
  - o botão no grupo;
  - o botão sem a marca;
  - a outra direta fechando o painel;
  - o ícone sem a cor da pasta;
  - a compartilhada sem as pessoas;
  - o "⋯" sempre à mostra;
  - o Esc criando a pasta;
  - a cor errada no pedido;
  - o menu sem o anel;
  - o "Cancelar" excluindo;
  - o "⋯" que não volta depois de renomear;
  - o renomear que não manda;
  - o fim da sessão sem fechar o painel;
  - o painel do grupo sem tirar o das pastas;
  - sem o contorno da IR-46;
  - os textos do compartilhar trocados;
  - as dicas da minha e da outra trocadas;
  - o menu sem saber a pasta;
  - o menu fechado sem voltar ao form (a IR-47).
- As pegas, nos dados:
  - a lista sem a ordem;
  - o 67 lendo qualquer conversa;
  - a ressincronização sem as pastas;
  - o fim da sessão guardando as pastas.
- Passou uma: o `guardar_o_menu` sem o `set_visible(false)`. O `close` já esconde, e a volta para o form tira o menu do `place_followers`. A linha fica como defesa: se um layout reabrir o menu antes do `on_close`, ele não fica à mostra dentro do form.
- **As fotos:** a primeira do menu mostrou o "Compartilhar com Bruno Lima" maior que o menu, e o `Button` não corta o texto. O item virou um `Panel` com um `Label` que corta com reticências (decisões).
- **`ferramentas/verificar.ps1`:** tudo certo (356 s): a formatação, o clippy, a produção sem `unwrap`, o `cargo deny` e os testes: 785 passaram (eram 773), 14 ignorados (eram 13, o das fotos), nenhum falhou.
- **A linha "Teste:" (criar no desktop aparece no web, a pasta compartilhada)** fica 👤 para o responsável, com o servidor de desenvolvimento e uma conta de teste. O caminho está testado com os *fakes*: o `PUT` com o corpo do web, e o WS 67 relendo a lista.

## Decisões
- **A cor da pasta é dado, não tema:** o servidor guarda o texto da cor, e o web usa sete cores do Tailwind. Elas ficam no `conversa-modelo` (`CORES_PASTA`), e o código as aplica no ícone e nas bolinhas. A paleta do projeto não ganha cor nova. A cor fora de `#rrggbb` vale a do tema, como no web.
- **O menu da pasta é um `Popover` do form:** ao abrir, o Aylis o leva para a raiz da janela. Os cliques dele não chegam mais aos handlers do `frmPastas` e são ligados pelo código (`ligar_o_menu`), uma vez por painel.
- **A linha liga o que ela faz a cada preenchimento:** as linhas da `VirtualList` são cópias do modelo e não levam as closures. O `ui.on` troca o handler, não acumula.
- **IR-46 (contorno):** o Esc no nome da pasta nova fechava o painel.
  - O `on_exit` do campo dispara dentro do `on_key_down` do mesmo form (esconder o campo tira o foco dele). O Aylis o guarda para depois e adia junto a pergunta da tecla. O `handled` se perde, e o Esc chegava ao X.
  - O handler da tecla agora só responde, e o resto vai para depois dele (`terminar_a_criacao`).
- **IR-47 (contorno):** o menu fechado reabria no próximo layout. O `Popover` continua preso ao "⋯" depois de fechar. Fechado, o menu volta para dentro do form (`guardar_o_menu`).
- **Depois de renomear, o "⋯" volta se o mouse ficou na linha:** sem entrar de novo, a linha não avisa. O teste achou o "⋯" escondido com o ponteiro em cima.
- **O compartilhar num `Panel` com `Label`, e não num `Button`:** o texto leva o nome da outra pessoa e pode não caber no menu. O `Button` não corta o texto, e o `Label` corta com reticências. A dica tem o texto inteiro. O web quebra a linha; aqui fica numa linha só.
- **O clique na linha (abrir a pasta) fica para a 3.22**, com a tela da pasta.

## Pendências / próximos passos
- **IR-46 e IR-47:** quando o Aylis corrigir, sair os dois contornos (o `terminar_a_criacao` pode voltar para dentro do handler, e o `guardar_o_menu` sai).
- **👤 a linha "Teste:"** com o web.
- **Próximo:** a 3.22 (a pasta aberta e as marcas nas bolhas).

## App legado (remendos opcionais)
_(nada)_

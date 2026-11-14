# 2026-11-14 · 02 · Etapa 3.22: a pasta aberta e as marcas nas bolhas

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.22; FC-318; MSG-23, MSG-24; S31, S32, S33; IR-48 (nova)
- **Branch:** `lote/2026-11-14-a` (do `iron` em `285b183`)
- **Commits:** `245761c` (o código, os testes e este registro); as marcas do `TODO.md` no commit seguinte

## Contexto
A 3.21 trouxe as pastas da conversa direta e o painel delas. Faltavam duas coisas:
- **as marcas**: as bolinhas na cor da pasta nas mensagens que estão numa pasta (MSG-23; W `MessageBubble.vue` e o `pastasDaMensagem` do `MessageList.vue`; K `MarcasDePasta`);
- **a pasta aberta**: a lista das mensagens da pasta, com "Ver na conversa" e "Tirar da pasta" (MSG-24; W `ChatDaPasta.vue`; K `Pastas.kt`).

O contrato (doc 01 §10.17):
- cada `MensagemResposta` traz `pastas: int[]`, as pastas que eu enxergo em que ela está;
- `GET /pasta/mensagens?id=&antes=` traz até 50, da mais antiga para a mais nova, com as ocultas, e **não** marca recebida;
- `PUT /pasta/mensagens` põe e `DELETE /pasta/mensagens` tira (o `DELETE` com corpo JSON, S33), até 500 de cada vez;
- o WS 67 diz a pasta, as mensagens e a ação (`incluir`/`tirar`).

## O que foi feito
- **`crates/conversa-rede/src/api.rs`** (seção "Pastas de mensagens"): `mensagens_da_pasta`, `por_na_pasta` e `tirar_da_pasta`, com os DTOs que já existiam.
- **`crates/conversa-modelo/src/pasta.rs`:**
  - os limites: 50 por página (`MENSAGENS_POR_PAGINA_DA_PASTA`), 500 por pedido (`LIMITE_MENSAGENS_POR_VEZ`) e 3 bolinhas por bolha (`MARCAS_NA_BOLHA`);
  - o `pastas_depois`: as pastas de uma mensagem depois de pôr ou tirar, em ordem e sem repetir (W `marcarNasBolhas`; K `pastasDepois`);
  - o `marcas_da_mensagem`: as pastas da mensagem que estão na lista da conversa, na ordem da mensagem, até 3. A que não está na lista (excluída, ou que deixou de ser compartilhada) não aparece.
- **`crates/conversa-dados/src/pastas.rs`** (o `PastasRepositorio` da 3.21, agora com o banco):
  - as marcas ficam no banco, na coluna `mensagem.pastas` (já existia), como no Room do Kotlin;
  - `por` e `tirar` mandam os pedidos de 500 em 500 (o `por` só com os ids > 0, sem repetir), mudam as marcas na hora, releem a lista (o número de cada pasta é o do servidor) e avisam a pasta aberta (`mensagens_mudaram`);
  - `mensagens`: a página da pasta, sem gravar nada no banco;
  - o WS 67 (`ao_aviso`) relê a lista da conversa lida e aplica às marcas o que o aviso diz, como o web e o Kotlin. O contorno da S32 não é preciso para as marcas: no `incluir`, os ids foram validados pelo servidor; no `tirar`, tirar a marca de quem não estava não muda nada;
  - ler a lista e excluir tiram das mensagens as marcas das pastas que sumiram;
  - a resposta que chega depois do fim da sessão não marca nada nem relê a lista (a geração da sessão, além da do banco).
- **`crates/conversa-dados/src/sincronizacao.rs`:** o `PastasRepositorio` com o banco; o WS 67 leva a pasta, as mensagens e a ação ao `ao_aviso`.
- **As bolinhas** (`app/rust/src/telas/chat/marcas.rs`, novo; `app/forms/chat/chat.json`):
  - só na direta. O chat lê as pastas da conversa ao abrir (o `usarConversa` do web) e acompanha a lista: outra cor, outro nome e a pasta que sumiu refazem as linhas à vista;
  - **na minha**, até três bolinhas atrás do ✓ do status, sobrepostas e mais claras (70%), com a dica "Na pasta Trabalho, agenda". É o `lytPastasPropria`, um `FlowLayout` dentro da coluna do status, com margens negativas: a linha não muda de altura. A de chamada, que não tem o ✓, mostra as bolinhas no mesmo lugar;
  - **na de outra pessoa**, depois da bolha, embaixo, lado a lado (80%), com a dica "Pasta Trabalho"; o clique abre a pasta. É o `lytPastasOutro`, um `FlowLayout` na linha, também sem altura. A largura da bolha só se sabe ao preenchê-la: o código põe a margem esquerda das bolinhas depois dela (a largura + 4);
  - a cor da pasta vai como `#RRGGBBAA` (o `cor_da_marca`), porque a cor gravada em tempo de execução não aceita o `#hex/NN` (**IR-48**, nova). A pasta sem cor fica com `primaria/70` e `primaria/80`, que acompanham o tema;
  - o cartão da postagem não tem bolinhas.
- **A pasta aberta** (`app/forms/pasta_aberta/pasta_aberta.json`, `frmPastaAberta`, novo; `app/rust/src/forms/pasta_aberta/pasta_aberta.rs`; `app/rust/src/telas/pasta_aberta/`, novos):
  - **onde:** o form embutido no chat aberto, por cima das mensagens e do campo, abaixo do cabeçalho do chat (como no web). Uma pasta de cada vez; abrir outra troca. A outra conversa, o fim da sessão e a pasta excluída (no painel ou em outro lugar) fecham;
  - **como abre:** pelo clique (ou o Enter, ou o Espaço) na linha do painel, que fica marcada (`Panel.linha_pasta_aberta`) enquanto a pasta está aberta, e pela bolinha da bolha de outra pessoa;
  - **o topo:** "Voltar ao chat" (com a dica "Voltar ao chat (Esc)"), o ícone na cor da pasta, o nome e a contagem ("· 1 mensagem", "· 55 mensagens", "· N mensagens · compartilhada");
  - **a lista:** as 50 mais recentes, da mais antiga para a mais nova, a última embaixo. Perto do topo, as anteriores (`antes` = a mais antiga), sem a tela pular. Menos de 50 é o começo da pasta. A pasta vazia mostra o texto do web; a falha, o painel de estado com o "Tentar de novo". As mensagens da pasta não vão ao banco e não são marcadas como recebidas nem vistas;
  - **a bolha:** a do chat simplificada: o texto em `Markdown` escapado, a hora ao lado no que cabe numa linha, o separador de dia e o espaço quando muda quem mandou. A oculta aparece como "Mensagem oculta" (o marcador do chat); a chamada, com o título dela. Ainda sem o status, as reações e os anexos;
  - **selecionar:** o Ctrl + clique (ou o "Selecionar" do menu) seleciona e tira da seleção. A selecionada fica com o fundo e a borda do web (`bg-primary-500/25 ring-primary-500/60`), só na mensagem, sem o separador de dia. A pílula no topo diz "N selecionadas", com o "Tirar da pasta" e o × ("Limpar seleção (Esc)");
  - **o menu da mensagem** (clique direito): "Ver na conversa", "Selecionar" (só na que não está selecionada) e "Tirar da pasta". Sem o "Pedir confirmação" e o "Ocultar" (a pasta não é o chat), e sem o "Responder", que o desktop ainda não tem;
  - **tirar:** uma (pelo menu) ou as selecionadas (pela pílula), num `DELETE` com o corpo JSON. A lista e a contagem mudam com a resposta. A recusa vira o aviso "Não foi possível tirar da pasta", com o texto do servidor;
  - **"Ver na conversa":** a pasta fecha e o chat mostra a mensagem no meio da lista, se ela já está carregada. A que ainda não foi carregada espera o salto da 7.8 (linha nova no `TODO.md`); até lá, a pasta só fecha;
  - **o teclado:** o foco vai à lista ao abrir (a lista pode ter o foco, sem parar no Tab). O Esc limpa a seleção e, sem seleção, volta ao chat, com o foco no campo de mensagem. As letras param na pasta e não vão ao campo do chat, que está por baixo.
- **O painel "Pastas"** (`app/rust/src/telas/pastas/ligacao.rs`): o clique, o Enter e o Espaço na linha abrem a pasta, e a aberta fica marcada.
- **`app/themes/conversa-claro.json`:** os estilos novos `Panel.linha_pasta_aberta`, `Panel.marca_pasta`, `Panel.mensagem_da_pasta`, `Panel.mensagem_da_pasta_selecionada`, `Panel.pilula_da_selecao`, `Button.voltar_ao_chat` e `Button.tirar_da_pasta`.
- **`app/locales/pt-BR.json`:** os 17 textos novos, os do web.
- **`app/Conversa.aylisproj`:** o `frmPastaAberta`.
- **`docs/design/cores.md`:** o uso das cores, sem cor nova.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-48.
- **`TODO.md`:** a linha nova na 7.8 ("Ver na conversa" com a mensagem que o chat não carregou).
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (com a classe `FlowLayout` e o form novo).

## Como foi verificado
- **`crates/conversa-modelo`** (2 novos): `pastas_depois` em ordem, sem repetir, e o tirar que não estava; `marcas_da_mensagem` na ordem da mensagem, até 3, sem a que sumiu.
- **`crates/conversa-dados/tests/pastas.rs`** (4 novos, com o servidor falso do `src/pastas.ts`):
  - `por_e_tirar_vao_de_500_em_500_mudam_as_marcas_releem_a_lista_e_avisam_a_pasta_aberta`: 1200 mensagens em 3 pedidos (500, 500, 200), só os ids > 0, as marcas no banco em ordem, a lista relida e o aviso; o `DELETE` com o corpo JSON;
  - `as_mensagens_da_pasta_vem_de_50_em_50_da_mais_antiga_para_a_mais_nova_com_as_ocultas`;
  - `o_67_poe_e_tira_as_marcas_e_ler_a_lista_e_excluir_tiram_as_das_pastas_que_sumiram`;
  - `a_resposta_que_chega_depois_do_sair_da_conta_nao_marca_nada` (achou um defeito: o `por` que respondia depois do fim da sessão relia a lista; agora a geração da sessão barra).
- **`app/rust/src/telas/pasta_aberta/mod.rs`** (2): os textos do topo e da pílula, e as anteriores que entram antes, sem repetir.
- **`app/rust/tests/pasta_aberta.rs`** (novo, 3 sem janela e as fotos), com o banco em memória, o socket falso e um servidor falso das pastas e das mensagens delas:
  - `as_bolinhas_mostram_ate_tres_pastas_na_cor_delas_e_acompanham_a_cor_e_o_ws67`: as cores e as dicas de cada lado, a pasta que eu não vejo fora, a bolinha logo depois da bolha e dentro da linha, a cor nova, o WS 67 pondo e tirando, e o clique na bolinha abrindo a pasta;
  - `a_pasta_abre_pela_linha_traz_50_por_vez_com_as_ocultas_e_o_esc_e_a_outra_conversa_fecham`: o topo, a linha marcada no painel, por cima do campo, as 50 e depois as 5 anteriores (`antes=1003`), a oculta, nada marcado como visto nem gravado no banco, as letras paradas, o Esc com o foco no campo, o "Voltar ao chat", a compartilhada, outra pasta no lugar e a outra conversa fechando;
  - `tirar_da_pasta_um_pelo_menu_e_as_selecionadas_pela_pilula_ver_na_conversa_e_a_pasta_excluida`: o Ctrl + clique, o clique sem o Ctrl, o Esc limpando a seleção, a pílula tirando duas com o corpo JSON, o menu (tirar uma, "Selecionar", o item escondido na selecionada), a recusa no aviso, o "Ver na conversa" e a pasta excluída fechando;
  - `fotos_da_pasta_aberta` (ignorado): as bolinhas, a pasta aberta e a seleção, olhadas.
- **Provocações: 14 de 14 pegas** (`provocar-lote.ps1`, cada uma restaurada e conferida pelo hash): até 4 bolinhas; o `incluir` trocado no `pastas_depois`; os ids negativos no `PUT`; sem a geração da sessão no `depois_de_mudar`; o `incluir`/`tirar` do WS 67 trocados; o alfa sem arredondar; as bolinhas sem a largura da bolha; a contagem de 1; o fim com 50; as anteriores repetidas; o Esc que sempre volta; o clique sem o Ctrl que seleciona; o "Selecionar" sempre no menu; a linha da pasta aberta sem a marca.
- `cargo test -p conversa` (todos), `cargo test -p conversa-dados`, `-p conversa-modelo`, `-p conversa-rede`; os dois *clippy* (o `-D warnings` com `--all-targets` e o sem `unwrap`/`expect`/`panic` nas bibliotecas e nos executáveis); `cargo fmt --check`. Cada comando do cargo com os fontes tocados antes (o `target` é comum aos lotes).

## Decisões
- **As bolinhas sem mexer no modelo da linha do chat:** os dois `FlowLayout` com margens negativas (sem altura) e a margem da de outra pessoa calculada no código. Assim o resto do `chat.json` não muda (outros lotes mexem nele). Não é falta do Aylis: a linha não sabe a largura da bolha, que o código calcula.
- **A minha mostra as bolinhas atrás do ✓**, sobrepostas, como o Kotlin; o web as põe lado a lado e clicáveis também na minha. Fica a diferença.
- **A pasta aberta por cima do chat**, como o web, num form embutido: o campo do chat fica por baixo, e a pasta segura as letras.
- **A bolha simplificada** até o chat ter tudo (status, reações, anexos): a pasta mostra o texto, a hora, a oculta e a chamada.
- **O foco na lista, e não no "Voltar ao chat":** o clique numa mensagem punha o foco nas seções da janela (a lista não podia ter o foco), e o Esc não chegava à pasta; o botão com o foco mostrava o anel do teclado ao abrir.

## Pendências / próximos passos
- **Teste com o web** (👤): pôr na pasta no web marca a bolha no desktop (WS 67). O caminho está testado com os *fakes*.
- "Ver na conversa" com a mensagem que o chat não carregou: 7.8.
- Pôr na pasta pelo desktop (arrastar e selecionar no chat): 7.27.
- IR-48: quando o Aylis aceitar o `#hex/NN` em tempo de execução, o `cor_da_marca` pode voltar a ele.

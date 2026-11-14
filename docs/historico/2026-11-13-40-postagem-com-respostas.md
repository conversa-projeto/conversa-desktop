# 2026-11-13 · 40 · Etapa 3.18: a postagem com as respostas

- **Fluxo:** Mensagens (etapa 3); também "Aylis (antes Iron)" (a IR-44, nova, no doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 3.18 (as três linhas; o **Teste:** com o web fica para o responsável); FC-317; MSG-22, MSG-07; IR-44 (nova, doc 09)
- **Branch:** `iron`
- **Commits:** `59712ea` (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A postagem é uma mensagem com o resumo `postagem` (doc 01 §10.15):
- o `respostas` e o `nao_lidas` não contam as respostas ocultas;
- o `ultimas` traz as últimas respostas, com as ocultas.

As respostas não entram no fluxo do chat. Duas rotas cuidam delas:
- o `GET /postagem/respostas?id=` dá as 100 mais recentes, da mais antiga à mais nova, com as ocultas;
- o `PUT /mensagem` aceita o `postagem_id` e cria a resposta.

A 3.12 já mostrava a postagem como uma bolha comum, e o "visualizar" das respostas à mostra já existia (FC-316).

O cartão do web (`components/BolhaPostagem.vue`) tem, de cima para baixo:
- o cabeçalho "Postagem · <remetente>" e o título;
- o texto e a hora;
- a contagem ("Nenhuma resposta ainda", "1 resposta", "N respostas") e o selo "1 nova" ou "N novas";
- as `ultimas`, ou todas com o "Ver todas as N" (que vira "Mostrar menos"; o `alternarTodas` busca de novo a cada abertura);
- o botão "Responder à postagem", que vira "Respondendo no campo de mensagem", com a borda e o texto na cor primária, enquanto a resposta é a dele.

O "Responder" põe, acima do campo, a faixa "Respondendo à postagem de <remetente>" com o resumo e o ×.

O Kotlin (`feature/chat`, `BolhaPostagem.kt`, `EnvioMensagens`, `observarRespostasLocais`) faz o mesmo. A minha resposta ainda na fila (enviando, ou que falhou) fica embaixo da postagem, e não no fluxo, até o servidor aceitar. Aceita, a postagem é relida, e a resposta aparece nas últimas.

## O que foi feito
- **`crates/conversa-rede/src/api.rs`:** o `respostas_da_postagem` (`GET /postagem/respostas?id=`).
- **`crates/conversa-banco/src/envios.rs`:** o `trocar_a_resposta`. Numa transação só, a otimista e a linha dela na fila saem, e a postagem relida, se veio, entra. O cartão nunca fica sem a resposta e com a postagem velha ao mesmo tempo.
- **`crates/conversa-dados/src/envio.rs`:**
  - o `responder_postagem` (o `enviar_texto` com o `postagem_id`, os dois pelo `por_o_texto`): a otimista guarda o `postagem_id`, e o corpo do `PUT` o leva;
  - aceita a resposta, o `trocar_a_resposta` relê a postagem (`GET /mensagens` pelo id dela, a mesma conversa) e troca. Sem a postagem (a rede, ou ela sumiu), a otimista sai do mesmo jeito: a resposta está no servidor, e a próxima releitura a traz;
  - o registro diz "na fila: resposta de postagem", com os ids e sem o conteúdo.
- **`crates/conversa-dados/src/mensagens.rs`:**
  - o `RespostasLocais` e o `assinar_respostas` da `Observacao`: as minhas respostas na fila, relidas do banco junto com a lista e publicadas antes dela;
  - o `respostas_da_postagem` (o "Ver todas"), que não grava no banco e deixa de fora a resposta de outra postagem ou de outra conversa.
- **O cartão no form (`app/forms/chat/chat.json`, tudo no JSON):**
  - o `pnlPostagem` na largura da linha: o fundo `superficie`, a borda `divisor`, o raio 12;
  - o cabeçalho tem o ícone `campaign`, o "POSTAGEM" na `primaria`, o autor e o título;
  - depois vêm o divisor, o texto (o `Markdown` com as menções e os *links* da 3.16) e a hora;
  - embaixo, as respostas, no fundo `fundo`: a contagem, o selo `pnlNovasPostagem`, o `btnVerTodasPostagem` e a linha modelo `lytRespostaPostagem`, escondida. A linha tem o lugar do avatar, o nome, a hora, o relógio de enviando, o texto, o "Mensagem apagada" e a linha "Não enviada" com "Reenviar" e "Apagar";
  - no fim, o `btnResponderPostagem`.
  - A faixa `pnlRespondendoPostagem` fica acima do campo: a barra `primaria` à esquerda, o "Respondendo à postagem de …", o resumo e o ×.
- **`app/themes/conversa-claro.json`:** o estilo `Button.responder_postagem`, com o contorno `divisor` e o texto `texto_secundario`. No *hover*, apertado ou marcado, o contorno e o texto ficam na `primaria`, como no web.
- **`app/rust/src/telas/chat/mod.rs`:**
  - o `RespostaAPostagem` (a faixa: o id, o remetente e o resumo, que é o título, ou o texto resumido, ou "Imagem", "Áudio" ou "Arquivo"), só para a postagem que já está no servidor;
  - o `respostas_do_cartao`: as `ultimas`, ou todas com o cartão aberto, e depois as minhas na fila daquela postagem. Ele diz também se o "Ver todas" aparece;
  - o `EstadoDasPostagens` (os cartões abertos, as respostas buscadas, as minhas na fila e a respondida) diz quais postagens mudaram, para a tela repreencher só aquelas linhas;
  - o ViewModel ganhou o `responder_postagem`, o `nao_responder_postagem`, o `abrir_as_respostas` e o `buscar_as_respostas`. A busca é uma por postagem e por resumo (a contagem e a última): quando o resumo muda (chegou resposta), o cartão aberto busca de novo;
  - o `enviar_texto` manda como resposta quando há uma postagem respondida, e a faixa sai.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - o `preencher_o_cartao`: esconde as bolhas comuns e preenche o cartão;
  - as linhas das respostas são cópias da linha modelo do form (`copias_das_respostas`): as que sobram ficam escondidas, e a peça de cada cópia se acha pelo caminho no modelo;
  - o `preencher_a_resposta`: "Você" nas minhas, o relógio enquanto sai, "Mensagem apagada" na oculta e a linha "Não enviada" com "Reenviar" e "Apagar", que chamam o `reenviar` e o `apagar` da fila;
  - o "Responder" marca o botão (`checkable` no form, `set_checked` pelo código) e põe o foco no campo, e o "Ver todas" abre e fecha o cartão;
  - o `mostrar_a_faixa_da_postagem` mostra a faixa acima do campo;
  - o avatar de cada resposta é o mesmo componente do avatar do cabeçalho, criado no lugar dele no modelo, com o fundo `superficie` (o `avatar_fundo` é a mesma cor do `fundo` da área das respostas, e o círculo sumia).
- **`app/rust/src/forms/chat/chat.rs`:** o `postagens` no `Data`; o `on_bind` busca as respostas de um cartão aberto; os handlers dos *links* do texto e da resposta e o do ×.
- **`app/locales/pt-BR.json`:** os textos do cartão e da faixa, os do web.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`, e acrescentou os ícones `campaign`, `close` e `reply` ao `app/assets/icons/material.txt`.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-44 (a cópia de um controle que nunca passou pelo layout leva o tamanho padrão do layout); o título passou a IR-01…IR-44.

## Como foi verificado
- **`conversa-banco`, `tests/banco.rs`, `a_resposta_enviada_sai_da_fila_e_a_postagem_relida_entra` (novo):** a otimista e a linha da fila saem, e a postagem relida entra.
- **`conversa-dados`, `tests/envio.rs`, `a_resposta_de_postagem_fica_embaixo_dela_e_sai_da_fila_com_a_postagem_relida` (novo):**
  - só espaços dão `Vazia`;
  - a resposta aparece nas `assinar_respostas`, com o `postagem_id` e enviando, e não na lista;
  - aceita, a lista é a postagem relida (1 resposta, com a minha nas `ultimas`), e as respostas na fila ficam vazias;
  - o corpo do `PUT` leva o `postagem_id`.
- **`app`, de unidade (4, novos):**
  - `a_faixa_da_resposta_mostra_o_titulo_ou_o_resumo_e_so_vale_para_a_postagem_do_servidor`;
  - `o_cartao_mostra_as_ultimas_ou_todas_e_depois_as_minhas_na_fila`;
  - `o_estado_dos_cartoes_diz_quais_postagens_mudaram`;
  - `as_respostas_sao_buscadas_de_novo_quando_o_resumo_muda`.
- **`app/rust/tests/respostas_da_postagem.rs` (novo):** o servidor HTTP falso tem a postagem 200 com 4 respostas, uma oculta. Ele aceita, demora, recusa (403) ou fica parado.
  - **`o_cartao_mostra_a_postagem_e_o_ver_todas_traz_todas_as_respostas`:**
    - o cartão fica no lugar da bolha, na largura da linha;
    - "· Bruno", "Aviso", "3 respostas" (sem a oculta), "1 nova" e "Ver todas as 3", com as 2 últimas;
    - nada é buscado com o cartão fechado;
    - o "Ver todas" traz as 4, com a oculta como "Mensagem apagada", numa busca só, e o "Responder" fica embaixo delas;
    - o "Mostrar menos" volta às 2, e abrir de novo busca de novo.
  - **`responder_poe_a_faixa_e_a_resposta_fica_embaixo_da_postagem_fora_do_fluxo`:**
    - a faixa acima do campo diz "Respondendo à postagem de Bruno" e "Aviso", o botão fica marcado ("Respondendo no campo de mensagem"), e o foco vai ao campo;
    - mandada, a faixa sai, e a minha fica embaixo da postagem com o relógio, fora do fluxo;
    - o `PUT` leva o `postagem_id`;
    - aceita, a postagem relida diz "4 respostas" e mostra a minha entre as 2 últimas, sem o relógio;
    - depois do ×, a próxima vai ao fluxo, sem o `postagem_id`.
  - **`a_resposta_recusada_fica_com_nao_enviada_reenviar_e_apagar`:**
    - na recusada, o motivo aparece acima do campo e a minha fica com "Não enviada" embaixo da postagem, sem repetir;
    - o "Reenviar" vai de novo e, aceita, aparece nas últimas;
    - o "Apagar" tira a outra recusada sem mandar nada, e nada entra no fluxo.
  - **`com_o_ver_todas_aberto_so_a_resposta_nova_busca_de_novo`** (a postagem e mais 30 mensagens no fluxo):
    - com o "Ver todas" aberto, a resposta de outra postagem, que o servidor falso manda de propósito, fica de fora;
    - a linha da postagem sai da vista (o fim da lista) e volta aberta, sem outra busca;
    - o Bruno responde, e o WS 64 relê a postagem: o cartão aberto busca uma vez e mostra as 5, com a nova, e "4 respostas".
- **As fotos** (ignorada; `fotos_da_postagem`, `target/fotos/chat-postagem.png` e `chat-postagem-respostas.png`), mandadas ao responsável:
  - o cartão com as 2 últimas e o selo;
  - o cartão aberto com a oculta, a minha saindo, o botão marcado e a faixa acima do campo.
- **Provocações:** 32. Cada uma foi desfeita, com a data atualizada e o hash conferido.
  - **Pegas de primeira (26):**
    - a faixa para a minha ainda saindo; o título em branco valendo;
    - todas com o cartão fechado; as minhas de outra postagem; o "Ver todas" sempre à mostra;
    - a respondida de antes sem mudar; a chave da busca sem o resumo;
    - abrir de novo sem buscar de novo; a resposta sem a postagem; a faixa que não sai depois de mandar;
    - o nome acima do cartão; sem a "Mensagem apagada"; sem o relógio; sem a linha "Não enviada"; o "Reenviar" que apaga; a minha sem o "Você";
    - o "Responder" nunca marcado; o foco que não vai ao campo; as cópias que sobram à mostra; o "Ver todas" sem repreencher; a faixa que não aparece; o × sem efeito;
    - a aceita entrando no fluxo; o `PUT` sem o `postagem_id`; a postagem relida que não entra no banco; as minhas na fila sem chegar à tela.
  - **As que passaram, e o que mudou:**
    - "duas filas vazias contam como outra": dá o mesmo, porque fila vazia não tem postagem. A condição saiu do `trocar_as_respostas`;
    - a lista que sai do "Ver todas" sem contar: o caso entrou no teste de unidade;
    - a busca a cada preenchimento, o cartão aberto sem buscar quando o resumo muda e o "Ver todas" com a resposta de outra postagem: o teste novo `com_o_ver_todas_aberto_so_a_resposta_nova_busca_de_novo`, e o servidor falso passou a mandar uma resposta de outra postagem. As três foram pegas na segunda rodada;
    - a chave só pela contagem passou no teste de tela (a contagem também mudou) e foi pega pelo teste de unidade.
- **`ferramentas/verificar.ps1`:** tudo certo (196 s).
  - Os testes: 770 passaram (eram 760; os 4 de tela, os 4 de unidade, o do envio e o do banco), nenhum falhou, 12 ignorados (as fotos, com as da postagem) e os 3 `adiado` de sempre.
  - A formatação, o *clippy*, a checagem de produção e o `cargo deny` passaram sem nada. Na primeira rodada, a formatação dos crates de dados faltava: corrigida com o `cargo fmt`.

## Decisões
- **As respostas são cópias da linha modelo do form:** cada linha (o avatar, o nome, a hora, o texto, a falha) fica desenhada no JSON, e o código só copia e preenche (o visual no form, 2026-11-10). Uma lista dentro da linha da `VirtualList` não teria ganho.
- **As minhas na fila ficam embaixo da postagem, como no Kotlin.** O web só as mostra depois de aceitas. Aqui a fila é local, e a resposta que falhou precisa do "Reenviar" e do "Apagar" em algum lugar.
- **A postagem relida no lugar da otimista, numa transação** (`trocar_a_resposta`), como o `trocarPelaReal` do Kotlin.
- **O lugar do avatar da resposta é solto** (`align: none`, 24×24 em left 0, top 6). Com o encaixe em cima, a cópia saía com 100 de largura (IR-44).
- **O avatar das respostas tem o fundo `superficie`:** o `avatar_fundo` da paleta é a cor do `fundo`, e o fundo da área das respostas é o `fundo`.
- **O botão marcado:** o estado `checked` do tema só pinta com o `checkable` (no form). O clique marca, e o `preencher_o_cartao` desmarca quando a resposta deixa de ser a daquele cartão.
- **A foto com a cor de chegada:** a transição de cor do tema começa na primeira pintura depois da mudança, e o relógio do `Headless` só anda pelo `advance`. Por isso, a foto pinta uma vez, adianta o relógio e pinta de novo. Na janela, a transição anda a cada quadro.

## Pendências / próximos passos
- 👤 **Teste:** responder no desktop e ver a resposta embaixo da postagem no web, com o servidor de desenvolvimento e uma conta de teste.
- **IR-44** no doc 09, para a Etapa 9.
- **Próximo:** a 3.19 (o teclado do chat).

## App legado (remendos opcionais)
_(nada)_

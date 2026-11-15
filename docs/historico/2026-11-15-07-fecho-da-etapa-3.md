# 2026-11-15 · 07 · Etapa 3.24: fecho da Etapa 3 (F2)

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** correção, teste e documentação
- **Itens:**
  - `TODO.md` 3.24, com o **Teste** pendente da 2.22 (FC-226);
  - Q.2 (segurança da F2) e Q.3 (a parte do teclado); FC-958, FC-951; W1 (doc 08);
  - doc 05 ("Desktop hoje" da F2) e doc 07 §7 (entrega da F2).
- **Branch:** `lote/2026-11-15-c` (lote C da rodada 2; o quarto agente junta na `iron`)
- **Commits:** `4b2ac41` (a correção da fila, os testes, o doc 05 e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A Etapa 3 é a F2 do doc 07: o chat com a lista virtual, a paginação, o envio otimista, o status, a oculta, a bolha de chamada, os *links*, o digitando e as respostas de postagem. As 3.1 a 3.23 estão feitas; os 👤 de cada uma ficam com o responsável.

O fecho segue o da Etapa 2 (registro `2026-11-13-15`) e pede:
- o **Teste** da 2.22, que esperava o cabeçalho do chat;
- a lista de segurança da fase, com os testes que a provam (Q.2), inclusive o registro de uma sessão com envio e recebimento e a geração do banco em tudo o que grava resposta do servidor (registro `2026-11-13-14`);
- o doc 05 com o que a etapa entrega, com evidência;
- o teste de entrega da F2.

A cobertura (Q.1, a linha "Testes" da 3.24) é do quarto agente desta rodada, que roda o `cobertura.ps1` e o `verificar.ps1` na `iron` depois da junção: aqui ela não foi medida.

## O que foi feito

### O achado do fecho: a fila de envio depois do "Sair da conta"
Ao conferir a geração do banco em tudo o que grava resposta do servidor, a fila de envio tinha um buraco:
- A passada da fila anotava a geração de cada linha, mas só para a troca pela real e para a resposta de postagem.
- Depois de um arquivo subir, o identificador ia para a fila pelo `no_banco` comum (`atualizar_payload`). O mesmo valia para a tentativa (`contar_tentativa`) e para o "falhou" (`marcar_envio`).
- O "Sair da conta" apaga o banco, e o banco vazio recomeça as ids locais do -1. A otimista da conta seguinte pega a **mesma** id da que estava subindo.

Com isso, quando o arquivo da conta que saiu terminava de subir:
- o pacote dela (o texto e o identificador do arquivo) era gravado por cima da linha da fila da conta seguinte;
- e a mensagem dela ia no `PUT /mensagem` com o **token da outra conta**.

O teste novo reproduziu o caso antes da correção: as duas mensagens chegaram ao servidor falso.

A correção, em `crates/conversa-dados/src/envio.rs`:
- **A geração da passada:** anotada uma vez, antes de ler a fila (`processar_pendentes`).
- **A passada para quando a conta sai** (`a_conta_saiu`), em três pontos:
  - antes de cada linha;
  - depois de subir os arquivos (o arquivo grande leva minutos);
  - no erro (`depois_do_erro`), que então não conta nem marca nada.
- **Só na conta da passada** (`no_banco_da_conta`): o identificador do arquivo que subiu (`subir_os_anexos`), a tentativa (`contar_falha`) e o "falhou" (`marcar_falhou`). Da outra conta, nada grava, e a passada para (`Decisao::Parar`).
- **A barra do envio** (o `progresso`) só anda com a conta de pé.
- **A barra some no fim da sessão:** `EnvioMensagens::limpar_o_progresso`, chamada pelo `Encerramento::encerrar` (`fim.rs`) logo depois de apagar o banco. O `Encerramento` agora leva o envio (`nucleo.rs`). Antes, a barra do arquivo da conta que saiu ficava na otimista da conta seguinte, com a mesma id, até o arquivo terminar de subir.

O teste é o `a_conta_que_sai_com_o_arquivo_subindo_nao_mexe_na_fila_da_seguinte` (`crates/conversa-dados/tests/envio_com_anexos.rs`):
- a Ana manda uma mensagem com um arquivo, e o `PUT /anexo` demora;
- a Ana sai, e a barra dela some na hora;
- o Bruno entra e escreve na mesma conversa, com a mesma id local;
- a barra não aparece na mensagem dele (um vigia anota cada mudança da barra);
- só a mensagem do Bruno vai ao servidor, como ele escreveu, e fica com o id real, sem "falhou".

### O Teste da 2.22 (FC-226)
`app/rust/tests/chat.rs`, `o_ausente_com_a_conversa_aberta_mostra_quando_foi_visto`: a direta aberta e os eventos do socket falso, em ordem.

| Evento | O cabeçalho |
|---|---|
| WS 60 do Bruno, ausente, com o `visto_em` de agora | "ausente · visto por último hoje às HH:MM" |
| WS 63, o Bruno com a direta aberta | "nesta conversa · visto por último hoje às HH:MM", em destaque (o `lblNestaConversa`), e a bolinha amarela |
| WS 60 do Bruno, ativo | só "nesta conversa" |

A hora é a do fuso desta máquina (`conversa_registro::fuso_local`), como o app mostra. A conferência com o B parado 30 s num web de verdade fica 👤 na linha da 2.22.

### O registro de uma sessão com envio e recebimento
`app/rust/tests/registro_do_chat.rs` (binário próprio, um teste só): `o_texto_das_mensagens_o_nome_do_arquivo_a_senha_e_o_token_ficam_fora_do_registro`.
- **A sessão inteira, sem janela de verdade:**
  - o login com a senha;
  - o chat aberto;
  - um arquivo pelo "Anexar", que sobe pelo armazenamento falso;
  - o texto pelo Enter;
  - a mensagem do Bruno que chega pelo WS 2 e aparece no chat.
- **A captura:** o registro de **todas** as threads, sem a redação do `conversa-registro`. A rede, o banco e a fila registram nas threads do runtime do núcleo, que a captura de antes (só a thread do teste) não via. Para isso, o `RegistroCapturado::instalar_em_todas_as_threads` (`crates/conversa-testes/src/registro_capturado.rs`, com o `set_global_default`).
- **A prova de que a captura pegou a sessão:** as linhas "mandando a fila de envio" e "mensagem enviada", que saem das threads do runtime.
- **O que não aparece em linha nenhuma:**
  - o texto enviado e o recebido;
  - a prévia do WS 2 (o campo `mensagem` dele);
  - o nome do arquivo;
  - a senha;
  - o token do `login.json`.

### Segurança da F2 (Q.2)

| Regra | Testes que provam |
|---|---|
| Texto de mensagem sempre como texto, nunca como HTML (3.5, W1) | `telas::chat` `o_texto_da_mensagem_aparece_como_foi_escrito_nunca_como_html_nem_formatacao`: 13 textos maldosos lidos pelo leitor do próprio `Markdown` dão um parágrafo só, sem formatação. `app/rust/tests/mensagens_do_chat.rs` `as_bolhas_mostram_o_texto_como_foi_escrito`: o `<b>` desenhado literal. 5 provocações pegas na 3.5 (registro `2026-11-13-25`) |
| Só `http` e `https` abrem no navegador (3.16) | `conversa_modelo::texto` `so_http_e_https_abrem_no_navegador`. Com o serviço de *links* falso: `mensagens_do_chat.rs` `os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https` (o `javascript:` não abre) e `na_oculta_revelada_o_link_abre_e_nao_oculta`. 20 provocações pegas na 3.16 (registro `2026-11-13-38`) |
| Conteúdo de mensagem fora do registro | o novo `app/rust/tests/registro_do_chat.rs`, com a sessão inteira e o registro de todas as threads (5 provocações pegas, abaixo). O teste da F0 continua (`conversa-rede/tests/registro.rs`, `no_registro_nao_vai_o_token_nem_o_conteudo`). O resumo dos eventos do socket nunca leva o título nem o texto da mensagem nova (`EventoSocket::resumo`) |
| A resposta do servidor só grava na conta de quando foi pedida (a geração do banco, registro `2026-11-13-14`) | **As mensagens da conversa aberta:** `conversa-dados/tests/mensagens.rs` `a_resposta_que_chega_depois_de_a_conta_sair_nao_e_gravada`. **A sincronização:** `sincronizacao.rs` `o_que_estava_no_ar_quando_a_conta_saiu_nao_volta_ao_banco`. **A fila de envio:** `envio.rs` `a_resposta_depois_de_a_conta_sair_nao_volta_ao_banco` (a troca pela real) e o novo `envio_com_anexos.rs` `a_conta_que_sai_com_o_arquivo_subindo_nao_mexe_na_fila_da_seguinte` (o arquivo, a tentativa, o "falhou" e a barra). **As vistas:** `vistas.rs` e `postagens_vistas.rs` `a_que_falhou_vai_de_novo_e_a_conta_que_saiu_nao_grava`. **As pastas:** `pastas.rs` `a_resposta_que_chega_depois_do_sair_da_conta_nao_marca_nada`. **As sugestões ignoradas** saem com a conta: `sugestoes_de_pastas.rs` `as_ignoradas_ficam_por_pessoa_e_conversa_com_as_ultimas_2000_e_saem_com_a_conta`. O rascunho ainda não existe (7.18): ele entra com a mesma regra |
| Produção sem `unwrap`, `expect` nem `panic` fora das invariantes comentadas | a regra de produção do `clippy` nos crates mexidos aqui (`conversa-dados`, `conversa-testes` e `conversa`); a do *workspace* inteiro vai no `verificar.ps1` do quarto agente |
| `cargo deny` limpo | no `verificar.ps1` do quarto agente, depois da junção (este fecho não muda dependência) |

Nesta etapa nenhum identificador do servidor vira caminho de arquivo. O identificador de anexo validado (`^[0-9a-f]{64}$`, FC-403) é da 4.5. Ainda não se aplicam na F2:
- o Mark-of-the-Web (FC-407, 4.10);
- a captura de vídeo e de tela só por ação explícita (6.18, 6.31).

### Entrega da F2 (doc 07 §7)

| O que a F2 entrega | Evidência |
|---|---|
| Chat com lista virtual | a `lstMensagens` da IR-01 (`anchor: end`) com a altura pela IR-02 (3.1, 3.3; `cce229d`, `c1234c0`): `app/rust/tests/mensagens_do_chat.rs` (`abrir_traz_as_recentes_no_fim_e_rolar_ate_o_comeco_nao_pula`, 1.000 mensagens). O cabeçalho (3.2, `1610c93`): `app/rust/tests/chat.rs`. 👤 rolar uma conversa de verdade com mais de 1.000 (3.3) |
| Paginação correta | `conversa-dados/tests/mensagens.rs` (as recentes, as anteriores até o começo, as seguintes depois de um salto) e o mesmo teste da tela (a do topo no mesmo pixel a cada carga) |
| Envio otimista | `conversa-dados/tests/envio.rs` (a otimista antes da rede, sem rede sai quando volta, a fila que ficou sai na abertura seguinte, o 403 com o motivo) e `app/rust/tests/envio_no_chat.rs` ("Não enviada", "Reenviar", "Apagar"). No fecho, a conta que sai no meio do envio (`envio_com_anexos.rs`) |
| Status | `app/rust/tests/status_no_chat.rs` (`o_icone_segue_o_status_e_o_ws3_troca_na_hora`) e `conversa-dados/tests/sincronizacao.rs` (`ws3_atualiza_o_status_so_nas_minhas_mensagens_e_o_oculto_em_todas`); as vistas: `vistas_no_chat.rs` (`so_com_a_janela_ativa_marca_e_o_contador_desce`). 👤 a leitura num web de verdade (3.11) |
| Oculta | `mensagens_do_chat.rs` (`ocultar_em_outro_lugar_troca_a_bolha_pelo_ws_3_e_o_clique_revela`) |
| Bolha de chamada | `conversa-rede/tests/desserializacao.rs` (as datas sem fuso) e `mensagens_do_chat.rs` (`a_chamada_tem_a_bolha_com_o_tipo_a_situacao_e_os_participantes`). 👤 a comparação visual com o web (3.7) |
| *Links* | `conversa_modelo::texto` (os testes do web e do Kotlin) e `mensagens_do_chat.rs` (`os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https`) |
| Digitando | `conversa-dados/src/digitando.rs` e `tests/digitando.rs` (o relógio parado), `app/rust/tests/chat.rs` (`a_direta_mostra_a_presenca_quem_digita_e_o_teclado_abre`) e `envio_no_chat.rs` (`digitar_avisa_os_outros_no_maximo_a_cada_dois_segundos_e_meio`) |
| Respostas de postagem | o contador: `app/rust/tests/postagem_no_chat.rs` (`abrir_o_grupo_com_resposta_de_postagem_nao_lida_zera_o_contador`) e `conversa-dados/tests/postagens_vistas.rs`; o cartão e o responder: `respostas_da_postagem.rs`. 👤 a resposta do desktop embaixo da postagem no web (3.18) |
| O script da 1.3 limpo | é a verificação do quarto agente (`verificar.ps1` na `iron`, depois da junção dos três lotes): ver "Como foi verificado" |

Também são da etapa, adiantados da F4:
- as pastas, as marcas nas bolhas e a pasta aberta (3.21, 3.22);
- as sugestões de pasta pela IA (3.23);
- o marcador da votação (3.14);
- a bolha só de emojis (3.20);
- o teclado do chat (3.19).

### Acessibilidade (Q.3)
A parte do teclado está nos testes sem janela:
- abrir a conversa pelo Enter e pelo Espaço na linha: `chat.rs`;
- escrever e mandar: o Enter envia, o Shift+Enter quebra (`envio_no_chat.rs`), e a letra digitada fora do campo vai para ele (`teclado_do_chat.rs`);
- revelar a oculta pelo Enter e pelo Espaço: `mensagens_do_chat.rs`;
- o Esc que fecha o painel do grupo, com o foco de volta ao campo: `teclado_do_chat.rs`.

O Narrador fica 👤 (alguém ouve).

### Doc 05
- As 20 linhas da F2 revistas, com o commit e os testes na célula:
  - ✅ o MSG-14, o ENV-01 e o ENV-12 (nada falta);
  - 🟡 as outras 15, com o que falta (o 👤 com o web, a parte de outra etapa ou a IR com contorno);
  - ⬜ o MSG-21 e o ENV-24, que o `TODO.md` pôs na 7.19 (FC-521).
- Também revistas as linhas que a Etapa 3 adiantou: o CON-17 e o CON-18, o MSG-20, o MSG-23 e o MSG-24 e o ENV-16 (só o receber), todos 🟡, e o PRE-03, que ganhou o cabeçalho.
- O cabeçalho do doc (a data e o commit do desktop) e a §5.8 recontados por *script*:
  - §2: 6 ✅, 46 🟡, 1 ➖ e 125 ⬜;
  - §4 sem mudança: 2 ✅, 21 🟡 e 18 ⬜.
- O que a Etapa 4 já fez fica para o fecho dela.

### `TODO.md` (no commit seguinte, com o hash)
- A 3.24:
  - o Teste da 2.22, a segurança e o doc 05 marcados;
  - a acessibilidade com o teclado e o 👤 do Narrador;
  - a entrega da F2 com a parte feita, os 👤 e o script da 1.3 do quarto agente;
  - a linha da cobertura sem mudança.
- A linha **Teste** da 2.22 continua aberta, com o 👤 do web e o caminho testado.

## Como foi verificado
- **Os testes:**
  - `cargo test -p conversa-dados -p conversa-testes -p conversa`: 519 passam, nenhum falha, 17 ignorados (as fotos e os do servidor de desenvolvimento). Os *doctests* do app falharam uma vez por "can't find crate" (o target comum mudando no meio, com outro lote compilando) e passaram sozinhos;
  - `cargo fmt`;
  - `cargo clippy -p conversa-dados -p conversa-testes -p conversa --all-targets -- -D warnings`;
  - a regra de produção (`--lib --bins` com `unwrap_used`, `expect_used`, `panic`, `todo` e `unimplemented`).
  - O `verificar.ps1` inteiro e a cobertura são do quarto agente.
- **O teste da fila provocado sem a correção:** desligados ao mesmo tempo o `a_conta_saiu` e a conferência do `DeOutraConta`, as duas mensagens chegam ao servidor ("nada da Ana foi com o token do Bruno").
- **12 de 13 provocações pegas**, cada uma desfeita, com a data atualizada e o *hash* conferido. As de mais de uma troca rodaram com uma variação do `provocar-lote.ps1` que troca vários trechos de uma vez (no scratchpad, `provocar-varios.ps1`).

| # | Troca | Teste | Resultado |
|---|---|---|---|
| 1 | sem o `a_conta_saiu` e sem a conferência do `DeOutraConta` (`envio.rs`) | `envio_com_anexos` | pega (as duas foram) |
| 2 | o identificador do arquivo gravado na geração de agora, não na da passada | `envio_com_anexos` | pega (a linha do Bruno com o pacote da Ana) |
| 3 | o "nesta conversa" sem o visto (`presenca.rs`) | `chat` | pega |
| 4 | o texto do "nesta conversa" sem o visto (`ligacao.rs`) | `chat` | pega |
| 5 | o visto também com a pessoa ativa | `chat` | pega |
| 6 | o corpo da mensagem no "mensagem enviada" | `registro_do_chat` | pega |
| 7 | o texto do WS 2 no resumo do evento (`evento.rs`) | `registro_do_chat` | pega |
| 8 | o nome do arquivo no "o SHA-256 do anexo" (`anexos.rs`) | `registro_do_chat` | pega |
| 9 | as mensagens do servidor (`?lista`) num `debug!` da sincronização | `registro_do_chat` | pega |
| 10 | a senha no "login" (`autenticacao.rs`) | `registro_do_chat` | pega |
| 11 | sem o `limpar_o_progresso` do fim da sessão (`fim.rs`) | `envio_com_anexos` | pega (a barra da Ana ficou) |
| 12 | a barra anda com a conta que saiu (`if true`) | `envio_com_anexos` | pega (a barra apareceu na do Bruno) |
| 13 | só a conferência do `DeOutraConta` desligada | `envio_com_anexos` | passou |

A 13 passou porque a defesa é em duas camadas: sem gravar o identificador, a conferência depois do arquivo (`a_conta_saiu`) para a passada antes do `PUT /mensagem`, e nada muda. A 1 desliga as duas camadas e é pega.
- **Os nomes dos testes citados** neste registro e no doc 05 foram conferidos nos fontes.

## Decisões
- **A passada para quando a conta sai, em vez de seguir com a linha da outra conta:** a passada seguinte, da conta nova, lê a fila dela desde o começo; nada da passada velha serve à conta nova.
- **A barra some no fim da sessão, pelo `Encerramento`**, e não por um vigia da sessão dentro do envio: o fim da sessão já é o lugar que apaga os dados da conta (o banco, o cache, a lista, a sincronização).
- **A captura de todas as threads num binário próprio, com um teste só:** o assinante global é um só por processo, e um teste sem captura no mesmo binário podia marcar um ponto de registro como "ninguém ouve" (a armadilha do `CLAUDE.md`).
- **O nome do arquivo conta como conteúdo da mensagem:** ele vai na mensagem (o `PUT /anexo` e a bolha), então fica fora do registro como o texto.
- **Só três linhas da F2 viraram ✅ no doc 05:** as outras esperam um 👤 ou a parte de outra etapa, e a §6 só aceita ✅ com a evidência inteira.

## Pendências / próximos passos
- **👤 com o responsável:**
  - o B parado 30 s no web e o cabeçalho do A (2.22);
  - o Narrador (Q.3);
  - os 👤 de cada item da etapa: 3.2, 3.3, 3.7, 3.8, 3.15, 3.18, 3.21, 3.22 e 3.23.
- **Para o quarto agente:**
  - a cobertura (Q.1, a linha "Testes" da 3.24);
  - o `verificar.ps1` na `iron` depois da junção (o script da 1.3 e o `cargo deny`).
- **⛔ que continuam:**
  - o toast da 3.13 (Etapa 5);
  - o "Hoje" refeito na virada do dia (3.8);
  - as IR com contorno (IR-39 a IR-48).
- **O "Sair do grupo"** remove a conversa do banco depois do `DELETE` pelo `no_banco` comum (`conversas.rs`, `sair_do_grupo`). Se a conta sai com o pedido no ar e a seguinte participa do mesmo grupo, ele some da lista dela até o próximo `GET /conversas`. É uma remoção, que a recarga desfaz, e fica fora das linhas da 3.24. Passar ao `no_banco_da_conta` junto com a próxima mudança no `sair_do_grupo`.

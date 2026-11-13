# 2026-11-13 · 30 · O envio de texto: a otimista e a fila (dados)

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.9 (o `EnvioMensagens`, o `PUT /mensagem` com a troca do id, os dois **Teste:**); FC-307, ENV-01; S50 (nova, doc 08)
- **Branch:** `iron`
- **Commits:** (a preencher) (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A 3.9 é o envio de texto. Ela foi dividida em duas partes:
- **esta, a parte dos dados:** a mensagem otimista, a fila persistente, o `PUT /mensagem` e a troca pela real;
- **a seguinte, a tela:** o campo de mensagem, a bolha que falhou com "Reenviar"/"Apagar" e o motivo da recusa.

Referências:
- o Kotlin, `core/data` `mensagens/EnvioMensagens.kt`;
- o doc 07 §3.4;
- o contrato no doc 01 §10.3.

O contrato do `PUT /mensagem`:
- a resposta é a linha crua (`id`, `usuario_id`, `conversa_id`, `inserida`, `visivel_em`…), sem os conteúdos;
- o 403 traz o texto da permissão;
- o WS 2 vai só aos **outros** membros: quem envia atualiza a própria lista das conversas.

## O que foi feito

### `conversa-rede`
- **`api.rs`:** `enviar_mensagem(&EnviarMensagemRequisicao) -> MensagemCriadaDto`, o `PUT /mensagem` autenticado. O cliente HTTP só repete GET e HEAD, então o PUT nunca sai duas vezes por ele.
- **`dto/mensagem.rs`:** as requisições do envio (`EnviarMensagemRequisicao`, `ConteudoEnvioDto`, `ReferenciaEnvioDto`, `PostagemEnvioDto`) passam a ler também (`Deserialize`), porque é o corpo que a fila guarda no banco.

### `conversa-banco`
- **`envios.rs`**, as operações da fila, cada uma numa transação, com o aviso de mudança (`Mensagem`, `EnvioPendente`) no fim:
  - `por_na_fila(otimista, envio)`: dá o próximo id negativo (`min(MIN(id), 0) - 1`) à mensagem, aos conteúdos, às reações e à linha da fila, e grava as duas;
  - `trocar_pela_real(id_local, real)`: apaga a linha da fila e a otimista e grava a real, **de uma vez**, para a lista nunca mostrar as duas;
  - `reenviar(id_local)`: zera as tentativas e volta a mensagem para "saindo";
  - `descartar_envio(id_local)`: tira a linha da fila e a mensagem.
- **`mensagens.rs`:**
  - `gravar_completas`, o miolo do `salvar_completas`, para a troca gravar a real dentro da mesma transação;
  - a ordem do chat passa a `ORDER BY id < 0, dataEfetiva, abs(id)`. As otimistas ficam no fim, e entre elas a mais nova (o id mais negativo) vem depois. Com `id` puro, duas otimistas no mesmo segundo saíam ao contrário (`[10, -2, -1]`).

### `conversa-dados`
- **`envio.rs` (novo), o `EnvioMensagens`:**
  - `enviar_texto(conversa_id, texto)`:
    - tira os espaços das pontas e recusa o vazio (`ErroEnvio::Vazia`);
    - monta a otimista: minha, com o primeiro nome como `remetente` (como o servidor manda), a hora do relógio do núcleo e "saindo";
    - grava a otimista com a linha da fila e acorda a tarefa;
    - devolve o id local;
  - `reenviar(id)`, `descartar(id)` e `recusas()`. As recusas são um `Eventos<RecusaEnvio>` com a conversa e o motivo do 403, para a tela.
- **A tarefa da fila** vive com o núcleo:
  - só manda com a sessão de pé;
  - acorda com uma mensagem nova, com a sessão que começa, quando o socket conecta (como o Kotlin, que manda a fila ao conectar sem esperar o WorkManager) e no tempo de espera;
  - a espera começa em 10 s e dobra até 5 min (`ConfigDoEnvio`; o Kotlin usa o recuo exponencial de 10 s do WorkManager);
  - manda na ordem e para na primeira que precisa esperar: as de trás não passam na frente.
- **O que cada erro faz** (`decidir`):

  | Erro | O que faz |
  |---|---|
  | sem conexão, certificado, servidor não configurado | espera, sem contar tentativa |
  | sessão expirada | para (o fim da sessão cuida) |
  | servidor indisponível, 429, 5xx | conta; na 5ª (`MAX_TENTATIVAS`, como o Kotlin) marca "falhou" |
  | outro 4xx | desiste na hora e marca "falhou"; com o 403, manda o motivo pelas recusas |
  | resposta ilegível, erro interno | desiste sem repetir: o servidor pode já ter gravado |

- **A troca pela real:**
  - pega a mensagem pelo `GET /mensagens?mensagemreferencia=<id>&previas=0&seguintes=0` (só ela, com os conteúdos);
  - se ela não vier, usa a otimista com o id e as datas do servidor;
  - grava pelo `no_banco_da_conta`, com a geração de antes do PUT: a resposta que chega depois de a conta sair não volta ao banco;
  - depois de enviar, atualiza a lista das conversas, porque o servidor não manda o WS 2 a quem envia.
- **O registro** leva só ids, tentativas e tempos, nunca o texto.
- **`nucleo.rs`:** o núcleo com banco monta o `EnvioMensagens` (`Nucleo::envio()`) e põe a tarefa com o usuário da sessão e o estado do tempo real. `ConfigDoNucleo.envio` traz os tempos. **`lib.rs`** exporta os tipos.

## Como foi verificado
- **Os testes novos:**
  - `conversa-banco` (`tests/banco.rs`), `a_fila_poe_a_otimista_com_a_linha_e_troca_pela_real_de_uma_vez`: os ids -1 e -2, o aviso de mudança, a ordem `[10, -1, -2]`, a linha repetida que desfaz também a otimista, a troca, o reenviar e o apagar;
  - `conversa-dados`, os testes de unidade de `envio.rs`: o que cada erro faz, o primeiro nome e o pacote da fila, que volta igual do JSON;
  - `conversa-dados`, `tests/envio.rs` (7), com um servidor falso que aceita, demora, fecha sem responder ou responde com erro:
    - `a_otimista_aparece_antes_da_rede_e_vira_a_real_sem_ficar_as_duas`: o vazio recusado, a otimista antes da resposta, a lista nunca com as duas, o corpo do PUT, a lista das conversas pedida, um PUT só;
    - `sem_rede_espera_e_sai_quando_o_servidor_volta_uma_vez_e_na_ordem` (**o Teste: "enviar com a API fora → sai sozinha quando ela volta, sem duplicar"**): várias voltas sem contar tentativa, e as duas saem uma vez cada, na ordem;
    - `o_socket_que_conecta_manda_a_fila_sem_esperar_o_relogio`: com a espera do relógio em 60 s, o socket que conecta manda a fila na hora;
    - `o_servidor_fora_desiste_na_quinta_e_reenviar_manda_de_novo`: cinco 502 e "falhou"; o reenviar manda de novo, e sem a real do `GET` fica a otimista com o id e a data do servidor;
    - `o_403_desiste_na_hora_com_o_motivo_e_apagar_tira_da_fila`: uma tentativa, o motivo nas recusas, o apagar;
    - `a_fila_que_ficou_sai_na_abertura_seguinte` (**o Teste: "fechar o app com uma pendente → sai ao reabrir"**): um banco em arquivo e dois núcleos, um depois do outro;
    - `a_resposta_depois_de_a_conta_sair_nao_volta_ao_banco`.
- **Dois defeitos de teste achados no caminho:**
  - uma referência ao corpo gravado segurava o cadeado do servidor falso até o fim do teste e travava o `puts()` seguinte. Agora é uma cópia, com o comentário;
  - no teste do socket, a conexão falsa era descartada no fim da linha do `liberar()`, e o servidor falso fechava o socket logo depois de conectar. Agora ela fica viva até o fim.
- **10 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  1. sem rede contando tentativa (as tentativas da fila deixam de ser `[0, 0]`);
  2. a troca sem apagar a otimista ("a otimista e a real juntas: [101, -1]");
  3. o 403 sem o motivo (a recusa não chega);
  4. desistir na 6ª, não na 5ª;
  5. a tarefa sem acordar com a sessão (a fila que ficou não sai);
  6. a troca com a geração de depois do PUT (a resposta volta ao banco da conta que saiu);
  7. a ordem por `id`, não por `abs(id)` (as duas otimistas ao contrário);
  8. o texto sem tirar os espaços;
  9. sem atualizar a lista das conversas depois de enviar;
  10. a tarefa sem acordar com o socket.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (172 s).
  - Passaram 702 testes: os 691 da 29 e os 11 novos (1 do banco, 3 de unidade e 7 de ponta a ponta). Ficaram os mesmos 6 ignorados.
  - Os avisos "adiado" são os 3 de antes, de outros forms.
- O teste do socket passou 12 vezes seguidas sozinho, e o binário do envio inteiro, 3 vezes.

## Decisões
- **A resposta ilegível não repete.** O servidor pode ter gravado e a resposta se perdido no caminho. Repetir duplicaria a mensagem; desistir deixa o "Reenviar" com a pessoa, que vê se ela chegou.
- **A espera máxima é de 5 min, não as horas do WorkManager.** O desktop fica ligado e conectado, e a fila também acorda quando o socket conecta. Os 5 min só cobrem o servidor que volta sem o socket cair.
- **A tela não chama a rede.** Ela só grava a otimista (`enviar_texto` vai ao banco pelo `no_banco`), e a tarefa manda. A recusa chega à tela por evento.

## Pendências / próximos passos
- **A resposta que se perde depois de o servidor gravar** (prazo esgotado, conexão caída no meio) leva a mensagem para a espera, e ela sai de novo: duplica. O `PUT /mensagem` não tem chave de idempotência, e o Kotlin tem o mesmo caso. Virou a **S50** do doc 08 (nova neste registro), com o pedido de um identificador do cliente no envio.
- Próximo: a 3.9 na tela (o campo de mensagem pela IR-06, a bolha que falhou com "Reenviar"/"Apagar" e o motivo da recusa).

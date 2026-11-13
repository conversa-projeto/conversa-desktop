# 2026-11-13 · 23 · Etapa 3.4: modelo de mensagem completo

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.4; FC-302; doc 01 §10.2
- **Branch:** `iron`
- **Commits:** `bc82507` (os marcadores, o teste e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A 3.4 pede a `Mensagem` completa no `conversa-modelo` (≈ K `core/model` `Mensagem.kt` e `core/network` `MensagemDtos.kt`) e testes com as *fixtures*, inclusive os tipos 6 a 9 e um desconhecido.

**O modelo já estava pronto desde a 1.10** (`e8115c8`, registro `2026-11-09-22`, "DTOs, mapeadores e *fixtures* do contrato"):
- `crates/conversa-modelo/src/mensagem.rs` tem:
  - o `remetente` (só o primeiro nome);
  - o `recebida`, o `visualizada` e o `reproduzida` booleanos;
  - o `excluida_em` e o `visivel_em`;
  - a `ReferenciaMensagem` recursiva (até 5 níveis, com a `MensagemResumida`);
  - as `reacoes` com os usuários, a `postagem` com as últimas respostas, a `confirmacao`, as `pastas` e o `postagem_id`;
  - os conteúdos 1 a 9 com `transcricao_status`, `transcricao`, `chat_chamada_id`, `duracao` e `intensidade`; o tipo que o app não conhece vira `TipoConteudo::Desconhecido`.
- Os testes estão em `crates/conversa-rede/tests/desserializacao.rs`, com o `mensagens.json` e o `mensagens-atuais.json`:
  - `mensagens`: a resposta, a encaminhada e a oculta na cadeia, as reações, a oculta, a agendada e os tipos 7, 8 e 9;
  - `resumo_da_chamada_no_conteudo_tipo_6_com_datas_sem_fuso`;
  - `postagem_com_as_ultimas_respostas_e_confirmacao_com_lista`;
  - `localizacao_audio_chat_da_ligacao_e_pastas`: os tipos 9, 5, 6 e um desconhecido.
- A volta pelo banco (o `entidade_para_mensagem`) veio com a 3.3 (registro `2026-11-13-21`).

O que faltava era a outra metade da terceira linha: **o tipo desconhecido vira marcador, nunca bolha vazia**, e a figurinha e a localização mostram o nome até as etapas delas. A bolha provisória da 3.3 mostrava só os textos ou, sem eles, o marcador do primeiro conteúdo. A localização e o tipo desconhecido caíam no "Anexo ou chamada".

## O que foi feito
- **`app/rust/src/telas/chat/mod.rs`:** o `TextoDaBolha` da 3.3 deu lugar às partes da bolha.
  - `ParteDaBolha` é o texto de um conteúdo ou um `Marcador`.
  - `Marcador` tem: `Oculta`, `Imagem`, `AnexoOuChamada` (arquivo, áudio e chamada), `Figurinha`, `Votacao`, `Localizacao` e `Desconhecido`.
  - `partes_da_bolha` faz uma parte por conteúdo, na ordem deles. O texto vai aparado, e o vazio fica de fora. A oculta mostra só o marcador dela. Sem nada a mostrar, a bolha recebe o marcador do desconhecido.
- **`app/rust/src/telas/chat/ligacao.rs`:** `texto_da_bolha` junta as partes, uma por linha, e `texto_do_marcador` dá o texto de cada marcador.
  - Os da prévia da lista (2.6): "Mensagem oculta", "Imagem", "Anexo ou chamada", "Figurinha" e "📊 Votação".
  - "Localização".
  - "Conteúdo que esta versão ainda não mostra", o texto do Kotlin (`Bolhas.kt`, `conteudo_desconhecido`).
- **Os textos (`app/locales/pt-BR.json`):** "Localização" e "Conteúdo que esta versão ainda não mostra".

## Como foi verificado
- **`telas::chat`:**
  - `a_bolha_provisoria_mostra_o_texto_ou_um_marcador_nunca_vazia`, refeito: uma parte por conteúdo na ordem, sem os vazios, e o `<b>` como texto; o marcador de cada um dos 9 tipos e do desconhecido; a mensagem sem conteúdo e a só com espaços dão o marcador do desconhecido; a oculta não mostra o texto.
  - `as_mensagens_das_fixtures_nunca_dao_bolha_vazia`, novo: as mensagens do `mensagens.json` e do `mensagens-atuais.json`, que têm os tipos 6 a 9 e um desconhecido, nunca dão bolha vazia. A oculta, a de votação, localização e figurinha, e a de localização, gravação, chamada e desconhecido dão os marcadores certos.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (139 s), junto com a correção da largura da bolha (registro `2026-11-13-22`). Passaram 667 testes, os 666 da 3.3 e o das *fixtures*, e ficaram 5 ignorados. O `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".

## Decisões
- **Uma parte por conteúdo, e não só o texto:** a imagem com legenda mostra "Imagem" e a legenda embaixo, e a bolha não esconde que há um anexo.
- **Os marcadores sem o itálico do Kotlin:** a bolha provisória é um `Label` só, sem *markup* (W1). O Kotlin escreve o marcador em itálico. Aqui o texto do marcador é o mesmo da prévia da lista. A 3.5 traz as bolhas por tipo.
- **O anexo e a chamada continuam com "Anexo ou chamada"**, o texto da prévia da lista, até as bolhas deles (3.7 e Etapa 4). Assim não entram textos de uma etapa só.

## Pendências / próximos passos
- A figurinha (Etapa 7), a votação (Etapa 7), a localização com o mapa (Etapa 8), as bolhas de anexo (Etapa 4) e a de chamada (3.7).
- Próximo: 3.5, a classificação das bolhas (`classificar_mensagem` no `conversa-modelo`, na prioridade do web) e as bolhas no app.

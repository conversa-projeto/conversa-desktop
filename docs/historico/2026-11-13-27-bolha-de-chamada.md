# 2026-11-13 · 27 · Etapa 3.7: a bolha de chamada

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.7 (o parser, a bolha e o teste); FC-305; MSG-13
- **Branch:** `iron`
- **Commits:** a preencher (a bolha, o teste e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
Até a 3.6, a mensagem de chamada (conteúdo tipo 6) aparecia na bolha de texto só com o marcador "Anexo ou chamada", em itálico. O web (`components/BolhaChamada.vue`) e o Kotlin (`BolhaChamada`, em `feature/chat/Bolhas.kt`) dão a ela uma bolha própria:
- um ícone do tipo (vídeo ou telefone) num círculo, na cor da situação: verde na encerrada, vermelho na recusada ou perdida, cinza nas outras;
- o título ("Chamada de vídeo", "Chamada de áudio em grupo"...);
- fora do grupo, o nome de quem ligou com a duração (`mm:ss`) ou o status, em vermelho quando a chamada falhou;
- no grupo, uma linha por participante, com a duração dele ou o status.

O parser do JSON tipo 6, com as datas sem fuso do doc 01 §9.8, já existia desde a 1.10 (`e8115c8`): o `ler_chamada_da_mensagem` do `conversa-rede`, testado no `desserializacao.rs` e no `mapeadores.rs`.

## O que foi feito
- **`crates/conversa-modelo/src/chat.rs`:** `formatar_duracao`, a duração em `mm:ss` como no web (`formatarDuracao`), com os minutos passando de 59 (62:05), o negativo como zero e o "--:--" sem duração.
- **`app/rust/src/telas/chat/mod.rs`:** `bolha_de_chamada`, o que a bolha mostra, sem tela:
  - o tipo e se é em grupo (mais de dois participantes);
  - a situação: encerrada (status 4), falhou (2 ou 5) ou outra;
  - fora do grupo, a duração quando passou de zero (o `dados.duracao &&` do web); sem ela, o status: "Recusada" (2), "Perdida" (5), "Cancelada" (6) ou nada;
  - no grupo, cada participante com a duração sempre que veio, mesmo zero; sem ela, "Perdida" (1), "Recusou" (2), "Desconectou" (5) ou nada;
  - o JSON inválido vira a chamada de áudio vazia, como no Kotlin.

  E `nome_e_detalhe`, que junta o nome e o detalhe com " · " e devolve só o nome sem o detalhe.
- **`app/themes/conversa-claro.json`:** os estilos da bolha, sem cor nova (`docs/design/cores.md` §7.8):
  - o círculo do ícone (`Panel.icone_chamada*`) na cor da situação com 15% (`chamada_recebida/15`, `chamada_perdida/15`, `icone_discreto/15`), como o `corIcone.copy(alpha = 0.15f)` do Kotlin;
  - o ícone (`Icon.chamada*`) na cor da situação;
  - o detalhe (`Label.detalhe_chamada*`) em `hora_bolha`, ou em `chamada_perdida` quando falhou.
- **`app/forms/chat/chat.json`:** no modelo da linha da `lstMensagens`, a bolha de chamada de cada lado (`pnlChamadaOutro`, `pnlChamadaPropria`), com:
  - o cabeçalho: o círculo de 32 com o ícone, e os textos ao lado (o título em peso médio; o detalhe em 12);
  - a linha dos participantes (`lblParticipantesChamada*`), recuada 40 para ficar sob os textos.
- **`app/locales/pt-BR.json`:** os títulos e os status, os textos do web acentuados como no Kotlin ("Chamada de áudio", "Recusada", "Perdida", "Cancelada", "Recusou", "Desconectou"...).
- **O código gerado:** `aylis-tool generate`, com `app/code-sync.json` e `app/rust/generated/*`; depois, `cargo fmt -p conversa`.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - o `preencher_a_bolha` escolhe uma das seis bolhas (texto, oculta e chamada, de cada lado);
  - `preencher_a_chamada` põe os estilos da situação, o ícone, o título, o detalhe (escondido no grupo) e as linhas dos participantes, e devolve a largura do conteúdo: o círculo, o vão e o maior dos textos; no grupo, também a linha mais larga;
  - a bolha de chamada fica entre 220 e 320 de largura (o `minWidth` e o `maxWidth` do web);
  - **correção da 3.6:** a largura do ícone vem da largura do form (`largura_por_fora`), não do `bounds`. A linha que acabou de ser preenchida ainda não passou pelo layout, e o `bounds` do ícone é o padrão de 100. A oculta fechada saía mais larga que o rótulo, e a chamada, com 68 a mais.

## Como foi verificado
- **`conversa-modelo`, `a_duracao_em_minutos_e_segundos_como_o_web`:** 0, 65, 125, 3725, -3 e sem duração.
- **`telas::chat`, `a_bolha_de_chamada_tem_o_tipo_a_situacao_e_o_detalhe_do_web`:** o tipo, o grupo, a situação e o detalhe de cada status, dentro e fora do grupo, a duração zero e o JSON inválido.
- **`app/rust/tests/mensagens_do_chat.rs`, `a_chamada_tem_a_bolha_com_o_tipo_a_situacao_e_os_participantes`:** três mensagens fixas no servidor falso:
  - uma chamada de vídeo encerrada, do Bruno;
  - uma de áudio perdida, minha;
  - uma de vídeo em grupo, do Bruno.

  O teste confere:
  - cada bolha do lado de quem ligou, sem a bolha de texto;
  - o título em peso médio;
  - "Bruno · 02:05" em `hora_bolha`, e "Ana · Perdida" em `chamada_perdida`;
  - no grupo, as linhas "Ana · 01:00", "Bruno · Perdida" e "Maria Eduarda Albuquerque · Recusou", sem o detalhe de quem ligou;
  - o círculo e o ícone em `chamada_recebida` na encerrada e em `chamada_perdida` na perdida (o fundo com 15%);
  - cada texto cabe, sem quebrar, e não passa da borda da bolha;
  - as diretas com 220, o mínimo, e a do grupo crescendo até a linha mais larga mais o padding, sem sobra.
- **O teste da 3.6** (`ocultar_em_outro_lugar_...`) passou a conferir também que a oculta fechada não sobra além do rótulo e do padding.
- **9 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  - o detalhe da falhada em `hora_bolha`, no tema;
  - o ícone da falhada no estilo neutro;
  - a largura sem os participantes;
  - o `bounds` de volta, no teste da chamada e no da oculta;
  - sem os limites de 220 e 320;
  - o detalhe à mostra no grupo;
  - o círculo da falhada em `icone_discreto/15`, no tema;
  - o título sem o peso médio, no form.

  A da largura sem os participantes passou na primeira rodada. O cabeçalho já chegava ao teto de 320 porque somava o `bounds` padrão do ícone (100), e não os 32 dele. Com a largura do form, a provocação foi pega, e o teste passou a conferir a sobra.
- **`ferramentas/verificar.ps1`:** "Tudo certo" (169 s).
  - Passaram 683 testes, 3 a mais que os 680 da 3.6, e ficaram 5 ignorados (os do servidor de desenvolvimento).
  - O `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".

## Decisões
- **As linhas dos participantes como no Kotlin:** "Nome · 01:00" em texto, uma por linha. O web põe um ícone por status em cada participante; o texto do Kotlin diz o mesmo sem desenho próprio.
- **Sem o " · " quando não há detalhe** (status sem texto e sem duração): o web e o Kotlin deixam o "Bruno · " solto.
- **As mesmas cores dos dois lados:** o web troca as cores na bolha própria; o Kotlin usa as mesmas, que passam no contraste nos dois fundos.
- **O círculo com a cor da situação a 15%** pelo `/15` da paleta, derivado, sem cor nova.
- **Sem clique, por enquanto:** o "Ligar de novo" é da Etapa 6 (a linha de "Chamada de voz"/"Chamada de vídeo" no cabeçalho e na bolha), e o "Ver chat da chamada", da 6.29 (FC-727).
- **O parser já estava feito** (1.10, `e8115c8`). O `ResumoDaChamadaTest.kt` que o `TODO.md` cita é o do resumo do histórico de chamadas; o parser da mensagem é testado no `desserializacao.rs` com as datas do §9.8.

## Pendências / próximos passos
- **3.8 (hora e remetente)** e **3.11 (status de entrega):** a hora, o nome no grupo e os vistos na bolha de chamada, como nas outras.
- **A comparação visual com o web** (as capturas dos dois) fica com o responsável, como as das outras bolhas.
- **O aviso "evento adiado" no teste de rolagem** (`abrir_traz_as_recentes_no_fim_e_rolar_ate_o_comeco_nao_pula`): 14 avisos da `lstMensagens`, que já apareciam na verificação da 3.5. Não é desta etapa; anotado no `TODO.md` (3.3) para ver de onde vêm.
- Próximo: 3.8, os separadores e o remetente.

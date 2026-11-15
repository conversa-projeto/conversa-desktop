# 2026-11-15 · 06 · Etapa 4.20: os áudios em sequência

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.20; FC-425; ANX-19
- **Branch:** `lote/2026-11-15-b` (lote B da rodada 2, a partir do `iron` em `048d7c2`)
- **Commits:** `b447c26` (o código, os testes e este registro); as marcas no `TODO.md` no commit seguinte

## Contexto
No web, o áudio que toca até o fim chama o próximo (`useAudioPlayer.ts`, `tocarProximo`): o seguinte da mesma mensagem ou, na mensagem logo abaixo, o primeiro dela, de quem for. Sem áudio nessa mensagem, a sequência para. O Kotlin tem a mesma regra no `AudiosEmSequencia.kt` (`proximoAudio`), com o `AudiosEmSequenciaTest.kt`.

No desktop, os áudios tocavam um por vez (4.8, registro `2026-11-15-03`), e o aviso de fim do `PlayerAudio` (`AvisoDoPlayer::Terminou`) já chegava ao tique do `tmrAudio`, sem uso (o comentário "o próximo da sequência é da 4.20").

## O que foi feito
- **`crates/conversa-modelo/src/audio.rs`:** o `proximo_audio` (K `proximoAudio`), sobre o `audios_da` da 4.8 (os tipos 4 e 5, na ordem dos conteúdos; a oculta sem nenhum). A mensagem que não está na lista não tem próximo. Os dois testes do `AudiosEmSequenciaTest.kt`, com mais alguns casos: o primeiro **áudio** da de baixo vem depois do texto dela, e a sequência segue nela; a mensagem que não está na lista não começa do topo.
- **`app/rust/src/telas/chat/audio.rs`:** o `Terminou` do áudio desta conversa chama o `tocar_o_proximo`. Ele acha o próximo na lista do chat (`FrmChat.data.mensagens`, a mais antiga primeiro) e o toca pelo mesmo caminho do clique (`alternar`): baixa com a roda, toca e marca como ouvido o de outra pessoa. O aviso chega no tique, até 200 ms depois do fim. Se nesse meio tempo a pessoa pediu outro áudio (baixando, ou tocando ou pausado nele), tocou o mesmo de novo ou o player parou (a conversa fechou, o pedido falhou), a sequência não passa na frente.
- **`app/rust/tests/audio_no_chat.rs`:**
  - o fim do `um_por_vez_e_no_fim_o_tempo_volta_ao_total_que_o_player_achou` (4.8) agora vê o de baixo tocar e o segundo tocado de novo sem baixar outra vez (o fim da sequência, com o `tmrAudio` desligado, passou para os testes desta etapa);
  - o `transcrever_desliga_o_botao...` (4.13) espera o pedido chegar ao servidor falso: o botão desliga no clique, antes do `PUT`, e a conferência logo depois falhou uma vez numa rodada inteira.

## Como foi verificado
- `cargo fmt`; `cargo clippy -p conversa -p conversa-modelo --all-targets -- -D warnings` e a regra de produção (sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented` em `--lib --bins`): limpos.
- `cargo test -p conversa-modelo -p conversa`: todos passam (o `audio_no_chat` dez vezes seguidas, sem falha).
- Testes novos:
  - `conversa-modelo`: o seguinte da mesma mensagem vem antes da de baixo (passando pelo texto do meio), e depois o primeiro áudio da de baixo, minha inclusive; para quando a de baixo não tem áudio, está oculta ou a mensagem não está na lista;
  - `app/rust/tests/audio_no_chat.rs`:
    - `o_audio_que_termina_toca_o_seguinte_da_mensagem_e_depois_o_de_baixo`: dois áudios na mesma mensagem (com um texto no meio), depois o da de baixo, que baixa e passa a ouvido (o `POST /mensagem/reproduzir`, e o botão deixa o verde); a mensagem só de texto para a sequência, e o meu áudio, mais abaixo, não toca; parado, o `tmrAudio` desliga;
    - `a_sequencia_nao_passa_na_frente_do_audio_pedido_no_meio`: o áudio pedido antes do tique (ainda baixando) toca, e o de baixo não;
    - `a_sequencia_nao_passa_na_frente_do_mesmo_tocado_de_novo_nem_do_outro_pausado`: o mesmo tocado de novo continua, e o outro pausado fica pausado.
- **Provocações:** 13 de 13 pegas, cada uma restaurada (o hash conferido):
  - no `proximo_audio`: o mesmo áudio de novo (`>=` na ordem); pular o resto da mensagem; pular a mensagem de baixo; o último áudio da de baixo em vez do primeiro; o primeiro conteúdo da de baixo, áudio ou não (e a oculta); a mensagem fora da lista começando do topo;
  - na tela: o `Terminou` sem o próximo; a guarda inteira desligada; sem o "baixando"; sem o "tocando"; sem a chave do player; o meu e o de outra pessoa trocados (o ouvido); o próximo calculado da ordem 0.
  - Antes delas, a guarda tinha também o "abrindo", e a chave diferente só contava com uma chave no player. O "abrindo" não tinha caso que as outras não cobrissem e saiu; a chave agora tem de ser a do áudio que terminou (o player parado, sem chave, também segura a sequência), e o terceiro teste da tela pega cada parte.

## Decisões
- **A sequência passa pelo `alternar`**, o caminho do clique: o próximo baixa (com a roda e o erro na faixa), toca e marca o ouvido do mesmo jeito, sem um segundo caminho.
- **A guarda do aviso atrasado** é do desktop: o web e o Kotlin tocam o próximo no próprio evento de fim, e aqui o aviso espera o tique. A pessoa que pediu outro áudio nesse meio tempo tem a vez.
- **A lista do chat é a que está carregada:** a mensagem de baixo sempre está nela (as páginas carregam as mais antigas), e a mensagem que saiu da lista (apagada) não tem próximo.

## Pendências / próximos passos
- Nenhuma desta etapa.

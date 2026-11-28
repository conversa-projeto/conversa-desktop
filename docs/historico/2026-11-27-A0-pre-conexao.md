# 2026-11-27 · A0 · Etapa 6.23: a chamada já conectada enquanto toca (pré-conexão)

- **Fluxo:** Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 6.23, FC-729, CHA-27; E3 (doc 07 §6), S48 (doc 08)
- **Branch:** `iron`
- **Commits:** (sem build e sem commit: a sessão principal compila, testa e commita)

## Contexto
O web (`d244fc8`, `30035bb`, `17c49a4`; doc 03 §5.10) prepara a chamada enquanto ela toca: quem recebe pré-assina quem já está, abre a mídia, publica com as trilhas desligadas e, no clique, só liga as trilhas; quem está na chamada assina quem ainda não atendeu, tentando até a transmissão aparecer; e, ao entrar sem som de ninguém ainda, toca o `aguardando.mp3` até o primeiro áudio ou 10 s. O desktop atendia já publicando (FC-729, `f2e2b10`), mas não preparava nada durante o toque.

A regra entra **no gerenciador** (a máquina de estados) e na sinalização dele com a mídia (o WHIP/WHEP do MediaMTX, doc 01 §9.9, pela *trait* `MidiaChamada`), com o mesmo contrato do web: nada novo no socket nem nas rotas, e o servidor me vê "Pendente" até o `POST /chamada/entrar`. Pedido do responsável: sem build, sem commit, sem a feature `nativa` e sem chamada de verdade.

## O que foi feito
- **A capacidade da mídia** (`crates/conversa-chamada/src/pecas.rs`): três métodos novos na `MidiaChamada`, com padrão (nenhuma implementação existente quebra):
  - `pre_conexao()`: a mídia prepara a chamada enquanto toca. Padrão `false`;
  - `audio_remoto_chegou()`: já chegou som de alguém (o `audioRemotoChegou` do web);
  - `primeiro_audio_remoto()`: termina no primeiro áudio recebido (o `onunmute`). O padrão nunca termina.
  - O `publicar` diz agora no contrato que não publica de novo com a mesma publicação no ar ou a caminho (S48; a `MidiaWebRtc` já fazia assim).
  - O `Toque::Aguardando` (o `aguardando.mp3`).
- **O estado** (`estado.rs`): `aguardando_conexao` no `EstadoChamada` (o `aguardandoConexao` do web), com "; aguardando a conexão" no resumo do registro.
- **O gerenciador** (`gerenciador.rs`), tudo atrás do `pre_conexao()`:
  - **Tocando** (`recebida` → `preparar_recebimento`):
    - pré-assina, com o som dos outros desligado (`som(false)`), quem está "Entrou";
    - abre **só o microfone** (`abrir_local(false)`), com a trilha desligada (`microfone(false)`): a câmera nunca abre antes do clique (E3);
    - publica mudo.
    - O preparo nasce junto com o toque, num `watch` de etapas (`EtapaDoPreparo`: abrindo, publicando, pronto com ou sem publicação no ar), guardado no `Controle` e solto com o trabalho da chamada.
  - **Atender:**
    - espera o preparo abrir o microfone;
    - liga as trilhas, sem renegociar: `microfone(true)` (a voz sai no clique) e o som dos outros de volta (`som(som_ligado)`);
    - numa de vídeo sem "só assistir", só agora abre a câmera e republica com ela (`ativar_video(true)`).
    - A publicação do toque a caminho é esperada (o `entrar` continua esperando no máximo `ESPERA_PUBLICAR_ANTES`). A que falhou é refeita, e a que ficou no ar não é repetida (o web, l. 1196–1210).
    - Sem o preparo, o caminho de antes, sem mudança.
  - **Desfazer:** a recusa, os 45 s sem atender, o 52 de quem ligou, o 54 com o meu id (atendida em outro aparelho, S48) e a pessoa longe já passavam pelo `encerrar`, que faz o `DELETE` e o `encerrar` da mídia. O `cancelar_trabalho` agora solta o preparo também, e o atender que esperava por ele desiste.
  - **Quem está na chamada** (`quem_assinar`, `pre_assinar`): chamando e ativa, assina também quem está "Pendente" (o `watch` dos usuários do web):
    - logo depois do `iniciar`;
    - de novo a cada volta do monitor de 4 s, até a transmissão aparecer (chamando, o monitor passa a sincronizar; a `MidiaWebRtc` refaz a assinatura que falhou);
    - quem recusou ou saiu é solto.
  - **O som de espera** (`esperar_a_conexao`, `ESPERA_CONEXAO` = 10 s):
    - quando: ao atender, depois do `entrar`, e no 54 de quem atendeu a minha (só no 54, como o web);
    - sem som de ninguém ainda, liga o `aguardando_conexao` até o primeiro áudio ou os 10 s;
    - o `definir` toca o `Toque::Aguardando` com a chamada ativa e o `aguardando_conexao` (o `estado === 'ativa' && aguardandoConexao` do `useCallPopup`).
- **A `MidiaWebRtc`** (`webrtc.rs`):
  - `pre_conexao()` explícito em `false`, com o motivo. Ela ainda não cala as trilhas recebidas (o `som`, 6.14/6.15) nem avisa o primeiro áudio.
  - Ligar sem isso faria a voz de quem ligou sair antes do clique, e o som de espera tocaria os 10 s inteiros.
  - Com as duas, a linha vira `true`, e a regra não muda.
  - A `MidiaAusente` fica no padrão (`false`): o app de hoje não muda em nada.
- **O som** (`crates/conversa-midia/src/toques.rs`, `crates/conversa-chamada/src/toque.rs`):
  - o `SomEmLaco::Aguardando`;
  - no `LacoDoSistema`, os bytes vêm de `com_aguardando(bytes)`. Sem eles, o som de espera não sai (e o que tocava para), com uma linha de depuração;
  - o `ToqueDoComputador` toca o aguardando também no "só piscar" do "Não perturbe", como o "chamando".
- **O `aguardando.mp3`:**
  - não está em `app/assets/sons/` (lá estão o `toque.mp3`, o `chamando.mp3` e o `notification.mp3`);
  - o do web (`conversa-web/public/aguardando.mp3`, ~270 KB depois do `17c49a4`) **não foi copiado**, como pedido;
  - o `main.rs` não mudou: o `LacoDoSistema::new` segue sem ele.
  - Para ligar, ver as pendências.
- **Os falsos** (`falsos.rs`):
  - o `ConfigDaMidiaFalsa::pre_conexao` (desligado por padrão: os testes de antes não mudam);
  - o `MidiaFalsa::chegou_audio()` e o aviso do primeiro áudio, que o `encerrar` zera;
  - o `ToqueFalso` anota "tocar aguardando".
- **Os testes** (escritos, **não rodados**):
  - `crates/conversa-chamada/tests/pre_conexao.rs`, com 22 testes no tempo pausado:
    - **tocando:** pré-assina mudo, abre só o microfone desligado e publica sem avisar o servidor; a de vídeo não abre a câmera; sem ninguém na chamada não pré-assina, e sem microfone não publica;
    - **atender:** liga as trilhas antes do `entrar` sem publicar de novo; a de vídeo abre a câmera só no clique; "só assistir" nunca abre a câmera; espera a publicação do toque a caminho sem segurar o `entrar` mais que 2 s; refaz a que falhou;
    - **desfazer:** a recusa, a recusa com a publicação a caminho (nada fica de pé), os 45 s, a desistência de quem ligou (52), a atendida em outro aparelho (54 com o meu id, uma publicação só) e a pessoa longe;
    - **quem liga:** pré-assina quem toca e tenta de novo a cada volta do monitor; solta quem recusou;
    - **o aguardando:** ao atender, até 10 s; para no primeiro áudio; com o áudio já chegando, nem toca; quem ligou ouve no 54; desligar cala;
    - **sem a pré-conexão:** nada muda.
  - `tests/toque.rs`: o aguardando toca o `SomEmLaco::Aguardando`, também no "só piscar".

## Como foi verificado
- **Não foi**, por pedido do responsável: nada de `cargo build`, `test`, `check`, `clippy` nem `fmt` (outros agentes mexem no mesmo checkout, e um deles na 6.31, nos mesmos arquivos do `conversa-chamada`). A sessão principal compila, formata e roda a bateria no fim.
- Os testes de antes não deveriam mudar: com o `pre_conexao` desligado (o padrão da `MidiaFalsa`, da `MidiaAusente` e da `MidiaWebRtc`), o gerenciador faz exatamente o que fazia. Os únicos `match` exaustivos sobre o `Toque` e o `SomEmLaco` (`falsos.rs`, `toque.rs`, `toques.rs`) ganharam o caso novo. O `EstadoChamada` ganhou um campo, e todas as montagens dele fora do crate usam `..EstadoChamada::default()` (conferido com `grep`).

### Provocações a fazer (depois de compilar)
Cada uma deve derrubar pelo menos um teste do `pre_conexao.rs` (ou do `toque.rs`). Desfazer com a data atualizada (as armadilhas do `CLAUDE.md`).
1. No `preparar_recebimento`, trocar `abrir_local(false)` por `abrir_local(true)`: cai "a de vídeo não abre a câmera".
2. Tirar o `self.midia.microfone(false)` do preparo: cai "tocando pré-assina mudo…".
3. Tirar o `self.midia.som(false)` do preparo: cai o mesmo.
4. Tirar o `self.midia.microfone(true)` do atender preparado: cai "liga as trilhas antes do `entrar`".
5. No atender preparado, não chamar o `ativar_video`: cai "a de vídeo abre a câmera só no clique".
6. No atender preparado, chamar o `ativar_video` mesmo com `so_assistir`: cai "só assistir nunca abre a câmera".
7. No `publicou_no_preparo`, devolver sempre `false`: caem "sem publicar de novo" e "uma publicação só".
8. Devolver sempre `true`: cai "refaz a que falhou".
9. Tirar o `controle.preparo = None` do `cancelar_trabalho` e o `if interno.vivo(g)` da publicação do atender: confere se a recusa com a publicação a caminho continua sem nada de pé (se não cair, anotar que é defesa em profundidade).
10. No `quem_assinar`, tirar o `Pendente`: caem as duas de quem liga.
11. No monitor, tirar o braço `Chamando if pre_conexao`: cai "tenta de novo a cada volta do monitor".
12. No `esperar_a_conexao`, tirar a conferência do `audio_remoto_chegou`: cai "com o áudio já chegando, nem toca".
13. Trocar o `ESPERA_CONEXAO` por 20 s: cai "até 10 s" (e o de quem ligou).
14. Tirar o `timeout` e esperar só o primeiro áudio: cai "até 10 s".
15. Tirar o `esperar_a_conexao` do `entrou` (o 54 de quem atendeu a minha): cai "quem ligou ouve no 54".
16. No `definir`, tocar o aguardando sem olhar a fase `Ativa`: cai "desligar cala" (no `Encerrando`).
17. No `recebida`, ligar o preparo sem olhar o `pre_conexao()`: cai "sem a pré-conexão nada muda", e caem também testes antigos do `gerenciador.rs` (as linhas da mídia).
18. No `ToqueDoComputador`, tocar o `SomEmLaco::Chamando` para o `Toque::Aguardando`: cai o teste novo do `toque.rs`.

### O teste de verdade (👤, para o responsável)
Depende da mídia ligada: a feature `nativa`, o `+crt-static` decidido, a `MidiaWebRtc` no `main.rs`, o `som` e o aviso do primeiro áudio nela, e o `pre_conexao()` em `true`. Com duas contas no servidor de desenvolvimento:
1. O web liga para o desktop.
   - Enquanto toca, no registro do desktop: a publicação muda (`WHIP call-<id>-u-<desktop>`), a pré-assinatura de quem ligou e nenhuma linha de câmera.
   - A luz da webcam **não** acende.
   - Nada da voz do web sai no alto-falante do desktop antes do clique.
2. Atender no desktop.
   - A voz sai na hora.
   - O `aguardando.mp3` do web (do lado de quem ligou) dura perto do medido no Kotlin (1,24 s), ou menos.
3. O desktop liga para o web; o web atende.
   - O `aguardando.mp3` do desktop toca até a voz do web chegar (ou 10 s, se o web entrar sem microfone).
4. **S48:** a mesma conta no web e no desktop, os dois tocando; atender no web.
   - Quem ligou continua ouvindo (a publicação do web não cai pela do desktop).
   - No desktop, a chamada some sem publicar mais nada.
   - Repetir atendendo **logo** depois de começar a tocar (a corrida com a publicação muda do desktop ainda a caminho).
5. Recusar no desktop e deixar passar os 45 s: no MediaMTX, a publicação do desktop some (o `DELETE`).

## Decisões
- **Só o microfone enquanto toca** (E3, doc 07 §6): o web abre a câmera também, e a luz da webcam acende antes de atender. Aqui a câmera só abre no clique, e a chamada de vídeo republica com ela (`ativar_video`). Fica um instante a mais até o vídeo aparecer do outro lado, em troca de nunca filmar sem ação explícita (as regras de segurança do `CLAUDE.md`).
- **Publicar mudo enquanto toca**, como o web e como a 6.23 do `TODO.md` ("publicar só o áudio, mudo, antes do entrar"), apesar da S48. O contorno da S48 já estava no gerenciador (o 54 com o meu id encerra e faz o `DELETE`), e o `encerrar` da mídia aborta a publicação a caminho. A corrida que sobra (a publicação muda do desktop chegando depois da do aparelho que atendeu) é a mesma do web e fica no teste 👤 4. Se ela aparecer, o recuo é desligar só a publicação do preparo (pré-assinar e publicar no clique, o "mínimo" do doc 03 §7.12), sem mexer no resto da regra.
- **A regra atrás de uma capacidade da mídia** (`pre_conexao()`), e não de uma opção do app: quem sabe calar as trilhas recebidas e avisar o primeiro áudio é a mídia. Assim o app de hoje (`MidiaAusente`) não muda, a regra é testável com o falso, e a `MidiaWebRtc` liga com uma linha quando tiver as duas coisas.
- **O som de espera só com a pré-conexão:** sem o aviso do primeiro áudio, ele tocaria os 10 s inteiros toda vez.
- **O `aguardando.mp3` não foi baixado nem copiado:** o caminho é o dos sons do app (`app/assets/sons/`), e o `LacoDoSistema` toca nada no lugar dele, em vez de outro som.

## Pendências / próximos passos
- **O `aguardando.mp3`** (o responsável):
  - pôr o arquivo em `app/assets/sons/aguardando.mp3`, o mesmo do web depois do `17c49a4`, ou outro com licença conferida;
  - no `app/rust/src/main.rs`, acrescentar `const SOM_DE_AGUARDANDO: &[u8] = include_bytes!("../../assets/sons/aguardando.mp3");`;
  - e trocar o `LacoDoSistema::new(TOQUE_DA_CHAMADA, SOM_DE_CHAMANDO)` por `LacoDoSistema::new(TOQUE_DA_CHAMADA, SOM_DE_CHAMANDO).com_aguardando(SOM_DE_AGUARDANDO)`.
- **A mídia** (dependem da mídia ligada):
  - na `MidiaWebRtc`: o `som` (calar as trilhas recebidas, 6.14/6.15), o `audio_remoto_chegou` e o `primeiro_audio_remoto` (o primeiro pacote de áudio de qualquer assinatura), o `encerrar` voltando o som a ligado, e então o `pre_conexao()` em `true`;
  - conferir também:
    - o `ativar_video` com a publicação do toque **ainda a caminho**: a `MidiaWebRtc` não republica enquanto `publicando`, e a câmera pode ficar fora da publicação;
    - a pré-assinatura de quem toca não pode virar quadro na tela da chamada antes de a pessoa entrar (o web guarda fora dos `peers`).
- Compilar, formatar (`cargo fmt -p conversa-chamada -p conversa-midia`), rodar a bateria e as provocações acima; depois, o commit com o hash aqui.
- Os testes 👤 acima (a linha **Teste:** da 6.23).

## Depois, na sessão principal (2026-11-27)
- **O `aguardando.mp3` embutido,** com a autorização do responsável ("Pode, deixe embutido no app, como recurso"): o do web (`conversa-web/public/aguardando.mp3`, do `17c49a4`, 274 262 bytes, o mesmo hash) em `app/assets/sons/aguardando.mp3`. No `app/rust/src/main.rs`, o `SOM_DE_AGUARDANDO` (`include_bytes!`) e o `LacoDoSistema::new(TOQUE_DA_CHAMADA, SOM_DE_CHAMANDO).com_aguardando(SOM_DE_AGUARDANDO)`, sem build.

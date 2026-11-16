# 2026-11-15 · 54 · Etapas 7.7 e 7.25: a citação recursiva e a encaminhada de encaminhada

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.7 e 7.25; FC-504; FC-520; MSG-19
- **Branch:** `lote/2026-11-15-r6-c` (da `iron`, `4995569`; rodada 6, lote C)
- **Commits:** o código foi no `cccc06a` ("wip: rodada 6, lote C pausado…", o commit da pausa do disco cheio, feito pelo coordenador com a worktree como estava), e este registro, no `22dcc31` (o `wip` da sessão que caiu às 19h35); a verificação que fecha o bloco, no `c98794a` (o commit do bloco, para onde aponta o ✔ do `TODO.md`)

## Contexto
O web mostra a citação com o conteúdo inteiro da citada (`BolhaReferencia.vue`, recursivo): o título (quem mandou e a hora; na encaminhada, "Encaminhado de <nome>"), a citação de dentro (até 5 níveis, `utils/messageReferences.ts`), o texto e os anexos (a imagem, o vídeo, o arquivo). A encaminhada leva uma cópia dos conteúdos da original, e a bolha não repete embaixo o que a citação já mostra (`semCopiasDaReferencia`, web `7322e83`). O Kotlin faz o mesmo (`separarConteudosDaCitacao`, `niveisDaCitacao` no `core/model/Chat.kt`; a `Citacao` do `Bolhas.kt`) e, na encaminhada de encaminhada (FC-520), tira de cada nível a cópia do nível de baixo. A citada oculta mostra só "Mensagem oculta", sem o conteúdo (`ResumoCitacao.Oculta`).

Até a 7.4 (registro `2026-11-15-46`), o desktop mostrava um nível só, com o resumo da citada (o texto ou o tipo do anexo), e a encaminhada mostrava os conteúdos duas vezes: o resumo na citação e a cópia inteira na bolha.

## O que foi feito
- **`crates/conversa-modelo/src/chat.rs`:**
  - `MAXIMO_NIVEIS_CITACAO` (5), `ConteudosComCitacao` e `separar_conteudos_da_citacao`: os da citação e os próprios da mensagem. Na encaminhada, os próprios ficam sem a cópia da original (`sem_copias_da_referencia`). Se a citada não tem conteúdo, a citação usa os próprios;
  - `NivelDaCitacao` e `niveis_da_citacao`: os níveis de cima para baixo, até 5. A citada oculta fica sem conteúdo e sem o nível de baixo. Na encaminhada com um nível embaixo, o nível sai sem a cópia do de baixo (FC-520);
  - a regra do id ≤ 0: a citada sem o id do servidor para a cadeia e não separa nada.
- **`crates/conversa-rede/src/dto/mapeadores.rs`:** o `ReferenciaDto::para_modelo` deixa de fora a citada com o id ≤ 0, em qualquer nível (o `local:` do servidor nunca abre por uma citação).
- **O form do chat (`app/forms/chat/chat.json`)**, nos dois lados (`Outro` e `Propria`):
  - dentro da `pnlCitacaoX`, o `pnlCitacao2X` (depois do título) e o `lytAnexosCitacaoX` (depois do texto);
  - de 2 a 5, o `pnlCitacaoNX`: o título, o nível de baixo (menos no 5), o texto e o lugar das peças (`lytAnexosCitacaoNX`). Cada nível tem a borda à esquerda, com os estilos `citacao_outro`/`citacao_propria` da 7.4 e as cores do texto da bolha;
  - são só componentes novos: nada que existia mudou de nome. Os dois filhos novos entram entre os filhos da citação, no meu form.
- **`app/rust/src/telas/chat/citacao.rs`** (refeito):
  - `preencher` mostra cada nível com o título (`titulo_da_citacao`, agora com o remetente e a hora do nível) e as linhas do texto (`linhas_do_nivel`: os textos inteiros; o áudio, a figurinha, a votação e a localização pelo nome do tipo). A oculta mostra "Mensagem oculta" em itálico, sem conteúdo;
  - as peças (imagem, vídeo e arquivo) vêm pelas `miniaturas`, na largura que sobra em cada nível;
  - a largura da citação é a do nível mais largo, até o que cabe na bolha;
  - `mensagens_dos_niveis` e `como_mensagem` (o nível como mensagem, com o id da citada) servem às miniaturas e ao visualizador.
- **`app/rust/src/telas/chat/miniaturas.rs`:**
  - `preencher_as_pecas_da_citacao` põe as peças de um nível no lugar dele (a cópia da `lytPeca` da linha);
  - o clique numa imagem da citação abre o visualizador na galeria da conversa ou, se a citada não está nela, numa galeria só da citada;
  - `usa_a_chave` olha também as imagens dos níveis da citação: a miniatura baixada refaz a linha.
- **`app/rust/src/telas/chat/ligacao.rs`:** o `preencher_a_bolha` mostra embaixo só os próprios da mensagem (a 7.25 na bolha). Sem próprios, a bolha tem só a citação e a hora.
- **`docs/design/cores.md`:** a linha "Usados em 2026-11-15 (TODO 7.7)" (sem cor nova).
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`.

## Como foi verificado
- **`crates/conversa-modelo/src/chat.rs`:**
  - portados do Kotlin (`ChatTest`, `separarConteudosDaCitacao`):
    - `resposta_a_citacao_mostra_a_citada_e_embaixo_vai_tudo_o_que_e_meu`;
    - `encaminhada_nao_repete_embaixo_o_que_ja_esta_na_citacao_so_o_acrescentado`;
    - `encaminhada_de_encaminhada_na_citacao_a_copia_da_citacao_de_baixo_nao_se_repete`;
    - `encaminhada_com_a_citada_sem_conteudo_usa_os_proprios_na_citacao`;
    - `sem_citacao_tudo_e_proprio`;
  - novos:
    - `a_citacao_vai_ate_5_niveis_de_cima_para_baixo`;
    - `a_citada_oculta_mostra_so_a_marca_sem_o_conteudo_nem_o_nivel_de_baixo`;
    - `na_citacao_aninhada_a_encaminhada_nao_repete_o_que_o_nivel_de_baixo_mostra`;
    - `a_cadeia_para_na_citada_com_o_id_local_e_ela_nao_separa_nada`.
- **`crates/conversa-rede/src/dto/mapeadores.rs`:** `a_citada_com_o_id_menor_ou_igual_a_0_fica_de_fora_em_qualquer_nivel`.
- **`app/rust/src/telas/chat/citacao.rs`**, de unidade: o título com a hora e o "Encaminhado de", o texto da citação, `o_nivel_tem_os_textos_e_o_tipo_do_resto_e_as_pecas_ficam_fora`, `so_cita_com_a_citada_presente_e_do_servidor` e `o_nivel_vira_mensagem_com_o_id_da_citada`.
- **`app/rust/tests/citacao_recursiva.rs`** (novo, 6 sem janela e as fotos), com o servidor, os downloads, os anexos, o socket e o microfone falsos:
  - `a_resposta_a_uma_resposta_mostra_os_2_niveis_um_dentro_do_outro`: os títulos e os textos dos dois níveis, um dentro do outro, dentro da bolha;
  - `a_cadeia_vai_ate_5_niveis_com_o_encaminhado_de_e_sem_repetir_o_de_baixo`: a cadeia de 6 mostra 5 níveis, com o "Encaminhado de <nome>". Cada encaminhada fica sem a cópia do nível de baixo, e a bolha não repete o que a citação mostra;
  - `a_citada_oculta_mostra_so_a_marca_em_qualquer_nivel`: a oculta no nível 1, no 3 e no 5 mostra só "Mensagem oculta" em itálico, sem conteúdo e sem os níveis de baixo;
  - `a_imagem_encaminhada_fica_na_citacao_e_nao_se_repete_na_bolha`: a panorâmica de 1600 × 300 aparece dentro da citação, mais larga que 300, e não se repete embaixo;
  - `a_imagem_da_citada_chega_na_resposta_e_o_clique_abre_o_visualizador`: a miniatura baixada aparece na citação, e o clique abre o visualizador na imagem da citada;
  - `a_citada_com_o_id_local_fica_de_fora_e_o_local_nao_abre`: o servidor manda uma citada com o id -5 e o `local:` de um arquivo. A citação não aparece e nada se abre.
- **As fotos**, antes e depois (`fotos_da_citacao_recursiva`, ignorado; `CONVERSA_FOTOS_PREFIXO=citacao-antes` ou `citacao-depois`), em `target/fotos/`, olhadas uma a uma:
  - antes:
    - `citacao-antes-2-e-5-niveis.png` e `citacao-antes-5-niveis.png`: um nível só, com o resumo;
    - `citacao-antes-encaminhada-com-imagem.png`: a imagem embaixo, e a citação só com "Imagem";
    - também `-ocultas`, `-menu`, `-faixa-do-responder`, `-menu-do-campo`, `-menu-do-mais` e `-gravando`;
  - depois:
    - `citacao-depois-2-e-5-niveis.png` e `citacao-depois-5-niveis.png`: os níveis um dentro do outro, cada um com o título, o "Encaminhado de …" e a borda;
    - `citacao-depois-ocultas.png`: "Mensagem oculta" em itálico no nível 1, no 3 e no 5;
    - `citacao-depois-encaminhada-com-imagem.png`: a imagem dentro da citação, uma vez só;
    - `citacao-depois-menu.png`: o menu de ações sobre a bolha com a citação;
    - `citacao-depois-faixa-do-responder.png` e `citacao-depois-gravando.png`: a faixa do responder e a barra da gravação não cobrem as citações e não se cobrem;
    - `citacao-depois-menu-do-campo.png` e `citacao-depois-menu-do-mais.png`: os menus abrem por cima, como antes.
- `cargo fmt`, os dois `cargo clippy` (`--all-targets -- -D warnings` e a regra de produção) de `conversa-modelo`, `conversa-rede` e `conversa` sem aviso, depois da pausa. `cargo test -p conversa-modelo -p conversa-rede` passa inteiro, e o `cargo test -p conversa --no-fail-fast` passa em todos os binários menos um: o `textos_e_cores` acusa os textos da janela de encaminhar (`telas/chat/encaminhar.rs`), que o `wip` levou junto, ainda fora do catálogo. É o começo do bloco 7.9, que põe os textos no `pt-BR.json`; nada da citação. Na primeira passada, o `permissoes_de_uso` caiu e os *doctests* não compilaram (o `E0432` do `conversa_modelo::chat`, o `target` comum com outro lote compilando ao mesmo tempo); de novo, sozinhos, os dois passaram.
- **Provocações: 14 de 14 pegas** (cada uma desfeita pelo script), todas de primeira:
  - o limite de níveis um a mais;
  - a encaminhada de encaminhada sem tirar a cópia do nível de baixo;
  - a oculta com o conteúdo;
  - a citada com o id local no nível 1;
  - os próprios com a cópia da citação;
  - o mapeador sem o filtro do id ≤ 0 (de novo, com `-Para '.filter(|_| true)'`: o `-Para` vazio some quando o PowerShell chama outro PowerShell);
  - a oculta sem o itálico;
  - só o primeiro nível à mostra;
  - as peças do nível na largura da bolha inteira;
  - a bolha sem próprios mostrando as peças;
  - a bolha com a cópia embaixo;
  - as peças fora do lugar do nível;
  - a miniatura da citação sem refazer a linha;
  - o clique sem a galeria da citada.

## Decisões
- **Os níveis mostram o texto inteiro.** Cada nível tem as linhas de texto e as peças da imagem, do vídeo e do arquivo, as mesmas da bolha. O áudio, a figurinha, a votação e a localização aparecem pelo nome do tipo, sem o player e sem o mapa: o web mostra o player do áudio, e isso fica para quando a citação ganhar o clique (7.8).
- **O 6º nível é cortado**, como no web e no Kotlin.
- **A oculta, em qualquer nível**, mostra só "Mensagem oculta" e corta os níveis de baixo: a cadeia de uma oculta não aparece.
- **A citada com o id ≤ 0 para a cadeia** em três lugares: no mapeador, no modelo e no `citada_por` da tela. O `local:` que viesse do servidor nunca vira peça, nem abre o visualizador.
- **Sem próprios** (a encaminhada pura), a bolha tem só a citação e a hora.
- **O clique na citação leva à mensagem** só na 7.8. Hoje o clique só abre as imagens da citação.
- **Nada de `paint` próprio:** tudo no form, com as classes do Aylis e os estilos do tema.

## Pendências / próximos passos
- 7.8: o clique na citação leva até a citada, e o player do áudio na citação.
- ⚠️ 👤 Comparação visual com o web (a 3.8 e a 7.7) com as contas de teste.

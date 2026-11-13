# 2026-11-13 · 39 · Etapa 3.17: digitando e gravando

- **Fluxo:** Mensagens (etapa 3); também "Sessão, conversas, contatos e presença" (a 2.29, o gravando na lista)
- **Tipo:** código
- **Itens:** `TODO.md` 3.17 (as quatro linhas e a linha nova do que fica acima do campo) e 2.29 (as duas linhas, sem o ⛔); FC-312, FC-224; ENV-15, ENV-16, CON-01; IR-42 e IR-43 (novas, doc 09)
- **Branch:** `iron`
- **Commits:** `bc19756` (o código, os testes e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
O servidor manda o WS 4 (`{"tipo":4,"conversa_id","usuario_id"}`, alguém digitando) e o WS 5 (gravando áudio) a quem está na conversa, a cada `POST /conversa/digitando {id}` e `POST /conversa/gravando {id}` (doc 01 §15.3; o 403 para quem não participa; a resposta é `{}`). Não existe aviso de "parei": quem recebe faz o aviso valer um tempo.

No web (`stores/chat.ts`):
- o `enviarDigitando` manda no máximo um aviso a cada 2,5 s (`DIGITANDO_DEBOUNCE_MS`), e o último pedido com a janela aberta sai quando ela fecha (adiado, não perdido);
- a mensagem que vai limpa a janela (`limparDigitandoConversaAtiva`);
- o `tratarDigitando` faz cada aviso valer 4 s, e o aviso seguinte da mesma pessoa recomeça a conta (o bot avisa a cada 3 s enquanto pensa);
- a mensagem nova da conversa tira quem digitava;
- o `digitandoNaConversaAtiva` dá os nomes (o do contato ou "Usuário #id"), sem o meu.

Na tela do web:
- o `ChatHeader.vue` troca o subtítulo pelo texto da atividade, com os pontinhos ("Digitando...", "Fulano está digitando...", "Fulano e Beltrano estão digitando...", "… e outras N pessoas …"), e o gravando vence, em vermelho;
- o `ChatSidebar.vue` põe os pontinhos na linha da conversa, e o gravando vence (a 2.29);
- o `MessageInput.vue` mostra, acima do campo, uma linha na borda de cima dele (azul ou vermelha, pulsando, sumindo nas pontas) e, com o chat no fim (`usuarioNoFimDoChat`, até 56 px dele), um chip com os pontinhos e o mesmo texto do cabeçalho.

O Kotlin faz o mesmo no `ChatViewModel.aoDigitar` (o aviso), no `PresencaRepositorio.marcar` (a expiração) e no `atividadeDaConversa` (os textos), mas só no cabeçalho e na lista.

O desktop já mostrava o subtítulo e os pontinhos (3.2, 2.6), esperando os eventos.

## O que foi feito
- **`crates/conversa-rede/src/api.rs`:** `avisar_digitando` e `avisar_gravando` (`POST /conversa/digitando` e `/conversa/gravando` com o `IdDto`, a resposta ignorada), sem nova tentativa.
- **`crates/conversa-dados/src/digitando.rs` (novo), `AvisoDeDigitando`:**
  - no máximo um aviso a cada `INTERVALO_DOS_AVISOS` (2,5 s): o primeiro sai na hora e abre uma janela numerada, e o pedido com ela aberta fica pendente e sai quando ela fecha, abrindo outra;
  - o `reiniciar` (a mensagem que foi) fecha a janela sem mandar o pendente, e o próximo aviso sai na hora;
  - as tarefas seguram só um `Weak`: solto o aviso, a janela fecha sem mandar nada;
  - o `da_conversa` manda o `POST` no *runtime*, fora da thread da tela, e a falha fica no registro em `debug` (sem conteúdo).
- **`crates/conversa-dados/src/presenca.rs`:**
  - o `marcar` (o WS 4 ou o 5) põe a pessoa no mapa de quem digita ou de quem grava, e cada aviso tem a expiração dele (4 s, a `expiracao_da_atividade` da `ConfigSincronizacao`), numerada: o aviso seguinte da mesma pessoa troca a expiração, e a velha que acordar não apaga o novo;
  - o meu (de outro aparelho) não conta;
  - o `limpar_digitando` (mensagem nova na conversa) e o `limpar` (fim da sessão) cancelam as expirações junto com os mapas.
- **`crates/conversa-dados/src/sincronizacao.rs`:** o WS 4 e o 5 vão ao `marcar`.
- **`app/rust/src/telas/conversas/mod.rs`:** a lista junta quem digita e quem grava aos sinais da linha (`com_a_atividade`); o gravando vence na linha (a 2.29), como já fazia o `definir_sinais`.
- **`app/rust/src/telas/chat/mod.rs`:**
  - o `ChatViewModel` segue os dois mapas da presença: o `atividade_na_conversa` dá quem digita e quem grava na conversa aberta, sem mim, pelo nome em ordem de nome (sem acento nem maiúscula), ou "Usuário #id";
  - o `nomes_de_quem_digita` dá o nome de cada um: o do contato e, de quem não é contato, o do participante; o nome em branco não conta;
  - o `ao_digitar` (o campo mudou) avisa os outros quando há algo além de espaços, e o `enviar_texto` reinicia os avisos antes de mandar;
  - saiu o `definir_atividade` (o lugar que a 3.2 deixou para a 3.17), e o `Controle` ficou só com os participantes;
  - a constante `NO_FIM` (56 px, o `usuarioNoFimDoChat` do web).
- **`app/rust/src/forms/chat/chat.rs`:** o `memMensagem_change` chama o `ao_digitar` com o texto do campo.
- **Acima do campo, como no web (`app/forms/chat/chat.json`, tudo no form):**
  - no alto do `pnlCampo`, a faixa `lytAtividadeAcima` (20 px, sempre lá, como os 24 px de baixo da lista do web, para o chip não cobrir a última bolha). Dentro dela fica o chip `pnlChipAtividade`: o fundo `bolha_outro` (o `surface-300` do web), o raio 8, os pontinhos (`actChipDigitando` na `primaria`, `actChipGravando` na `gravando_audio`) e o texto em 10 px na `texto_secundario`;
  - sobre o campo, a `lytLinhaAtividade`, com as linhas `lytLinhaDigitando` e `lytLinhaGravando`. Cada linha tem 2 px na borda de cima do campo e três `Rectangle`: as pontas em gradiente da cor a 0% até a cor a 60% (`primaria/0` → `primaria/60`), e o meio a 60%. É o `mask-image` do web;
  - a `FloatAnimation` `anmPulsoAtividade` (a opacidade de 0,4 a 1 em 1 s e de volta, em laço: o `glow-pulse` do web);
  - o `pnlCampo` ficou com o padding de cima 2 e a altura 72.
- **`app/rust/src/telas/chat/ligacao.rs`:**
  - o `mostrar_a_atividade_no_campo` (chamado com o subtítulo) mostra a linha e escolhe a cor e os pontinhos. Ele liga o pulso quando a linha aparece e o para quando ela some, porque a animação em laço pintaria à toa com a linha escondida;
  - o `ajustar_o_chip` (também a cada olhada na rolagem) mostra o chip só com a linha e o chat no fim, na largura do texto: o padding, os pontinhos com a margem e o `preferred_size` do texto, até a largura da faixa (IR-42).
- **`app/locales/pt-BR.json`:** "Usuário #{0}".
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (as classes `Rectangle` e `FloatAnimation` entraram no código gerado).
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** a IR-42 (contêiner na largura dos filhos) e a IR-43 (sombra do tema com a cor da paleta); o título passou a IR-01…IR-43.

## Como foi verificado
- **`conversa-dados`, `src/digitando.rs` (4, com o relógio do tokio parado):**
  - um aviso por janela, e o último adiado sai;
  - digitando sem parar, um aviso a cada 2,5 s, e nenhum depois de parar;
  - a mensagem que vai descarta o pendente, e o seguinte sai na hora (a janela nova vale até o fim dela);
  - solto, o pendente não sai.
- **`conversa-dados`, `tests/digitando.rs` (7, novo):**
  - com o relógio parado, cinco testes:
    - cada aviso vale 4 s, e o seguinte recomeça (o bot a cada 3 s);
    - cada pessoa, conversa e tipo expira por si, e o meu não conta;
    - a mensagem nova limpa a conversa, e a expiração velha não apaga o aviso novo;
    - o fim da sessão limpa, e a expiração de antes não apaga o aviso de depois;
    - o aviso repetido não avisa a tela de novo;
  - com o socket e o servidor HTTP falsos, dois testes:
    - os WS 4 e 5 chegam à presença, e o meu não;
    - o `POST /conversa/digitando` leva `{"id":42}` com o *token*, e o segundo sai depois da janela.
- **`app`, de unidade (3, novos):**
  - `quem_digita_e_quem_grava_viram_os_pontinhos_da_conversa` (a lista);
  - `quem_digita_e_quem_grava_pelo_nome_sem_mim_e_na_ordem_do_nome` (sem mim, a ordem sem acento, o "Usuário #id" do nome em branco e do desconhecido);
  - `quem_digita_e_quem_grava_pelo_nome_do_contato_ou_do_participante` (o contato vence, o participante de quem não é contato, o contato sem nome não apaga).
- **`app/rust/tests/chat.rs`, o teste da direta:**
  - o WS 4 do Bruno (o meu, de outro aparelho, não conta) dá o "Digitando..." no cabeçalho e os pontinhos na linha da lista;
  - acima do campo, a linha azul e o chip com o mesmo texto, na largura do texto. O pulso anda no relógio da tela: 0,4 no começo e entre 0,5 e 0,9 meio segundo depois;
  - o WS 5 vence, em vermelho, nos três lugares, com a dica "Gravando áudio..." na lista;
  - os 4 s passam: a presença volta, e tudo some, com o pulso parado;
  - no grupo, "Bruno Lima e Carla Ávila estão digitando..." (a Carla é contato e não participa) e "Usuário #77 está gravando áudio...", também no chip.
- **`app/rust/tests/envio_no_chat.rs`, `digitar_avisa_os_outros_no_maximo_a_cada_dois_segundos_e_meio`, novo:**
  - só espaços e o campo que esvazia não avisam;
  - três teclas seguidas dão um aviso, e o segundo vem depois de 2 s;
  - o Enter manda, e o campo limpo não avisa;
  - a tecla seguinte avisa na hora, menos de 2 s depois do anterior;
  - todos com `{"id":42}`.
- **`app/rust/tests/ultimas_no_chat.rs`, `o_chip_de_quem_digita_so_aparece_com_a_lista_no_fim`, novo:**
  - no fim, a linha e o chip;
  - lá em cima, só a linha;
  - o "Ir para o final" traz o chip de volta;
  - a 40 px do fim ele fica, e a 120 px some.
- **As fotos** (ignoradas; `fotos_do_digitando`, `target/fotos/chat-digitando.png`, e `fotos_do_gravando`, `chat-gravando.png`, novas), mandadas ao responsável:
  - o grupo com o Bruno digitando: o cabeçalho, os pontinhos azuis na linha do grupo, o chip e a linha azul acima do campo, e os pontinhos vermelhos na linha da direta;
  - a direta com o Bruno gravando, tudo em vermelho.
- **Provocações:** 30 pegas em 32 rodadas (abaixo), cada uma desfeita, com a data atualizada e o hash conferido.
  - **Do aviso:**
    1. o pendente perdido;
    2. sem a janela;
    3. o `reiniciar` sem fechar a janela;
    4. a rota de gravando;
    5. o corpo com outro id;
    6. o `enviar_texto` sem reiniciar;
    7. só espaços avisando;
    8. o handler do campo sem avisar.
  - **Da expiração:**
    1. sem expiração;
    2. o aviso seguinte sem recomeçar a conta;
    3. o meu contando.
  - **Do socket:**
    1. o WS 4 sem chegar à presença;
    2. o WS 5 virando digitando.
  - **Da lista:**
    1. sem o gravando;
    2. o conjunto vazio contando.
  - **Dos nomes:**
    1. na ordem do id;
    2. a ordem sem tirar acento e maiúscula;
    3. o nome em branco no lugar do "Usuário #id";
    4. eu aparecendo;
    5. o participante vencendo o contato;
    6. o contato sem nome apagando o participante.
  - **Do chat:** não vê quem digita.
  - **Acima do campo:**
    1. a linha sem aparecer;
    2. a linha de quem grava sem o vermelho;
    3. o pulso sem começar;
    4. o pulso sem parar;
    5. o chip fora da largura do texto;
    6. o chip longe do fim;
    7. a rolagem sem acertar o chip;
    8. os pontinhos do chip parados.
  - **As que passaram** (o resultado de cada rodada está em "Decisões"):
    - zerar o pendente no `reiniciar` não tem efeito, porque o próximo `abrir` já zera: a linha saiu;
    - o participante vencendo o contato: nenhum teste separava os dois, e o teste novo dos nomes pegou a segunda rodada. A primeira mexia na junção que estava dentro do `juntar`.
- **`ferramentas/verificar.ps1`:** tudo certo (208 s): 760 testes passaram (eram 744; 4 do *throttle*, 7 da expiração, 3 de unidade do app e 2 da tela), nenhum falhou, 11 ignorados (as fotos, com as novas do digitando e do gravando) e os 3 `adiado` de sempre; formatação, *clippy*, a checagem de produção e o `cargo deny` sem nada.

## Decisões
- **O chip e a linha acima do campo entraram nesta etapa:**
  - o web os tem, e o TODO só falava do cabeçalho e da lista. A linha nova da 3.17 no `TODO.md` registra isso;
  - o Kotlin só tem o cabeçalho e a lista, mas o web vem primeiro.
- **A faixa do chip é fixa (20 px no alto do `pnlCampo`):**
  - a `VirtualList` não tem padding embaixo, e o chip por cima da lista cobria a última bolha (a primeira foto mostrou);
  - o web deixa sempre 24 px embaixo da lista (`pb-6`), e o chip cabe neles. A faixa faz o mesmo papel, sem a lista pular quando alguém começa a digitar.
- **A linha sem o brilho:**
  - o `box-shadow` do web precisaria de uma sombra do tema com a cor da paleta, que o Aylis não aceita (IR-43);
  - ficaram a cor, o sumir nas pontas (três `Rectangle`, com as pontas de 96 px; o web usa 15% da largura) e o pulso.
- **Os nomes em ordem de nome, e não na de chegada como o web e o Kotlin:**
  - os conjuntos não guardam a ordem, e a ordem de nome não troca ninguém de lugar a cada aviso;
  - o web usa só o nome do contato; aqui, de quem não é contato, vale o nome do participante (no grupo, a pessoa que não é contato aparece pelo nome, e não por "Usuário #id").
- **A lista (2.29) como o web:** os pontinhos vermelhos, com a dica "Gravando áudio..." na linha. O Kotlin troca a prévia pelo texto; o web, não.
- **O aviso de gravando** (`avisar_gravando`) fica pronto para a gravação de áudio (Etapa 4, 4.6), que o usará com o mesmo `AvisoDeDigitando::novo`.
- **A falha do aviso fica sem efeito** (como o web): o próximo aviso tenta de novo, e o registro leva só o id da conversa e o erro, em `debug`.
- **O `AvisoDeDigitando` no `conversa-dados`:** a regra do tempo fica fora da tela e é testada com o relógio parado; a tela só chama o `ao_digitar`.
- **O pulso ligado e desligado pelo código:** a `FloatAnimation` em laço com o gatilho `appear` andaria para sempre, também com a linha escondida. O form diz como pulsa, e o código só diz quando.

## Pendências / próximos passos
- **O gravando:** o aviso sai com a gravação de áudio (4.6). Até lá, o desktop só recebe o WS 5.
- **O rascunho** (quando voltar, Etapa 3/7): o `set_text` do código também dispara o `on_change` do `memMensagem`. Restaurar um rascunho avisaria "digitando", então o restaurar precisa passar sem o aviso.
- **IR-42 e IR-43** no doc 09, para a Etapa 9.
- 👤 Teste com o servidor de desenvolvimento e o web: digitar no web mostra o desktop, e o contrário.
- **Próximo:** a 3.18 (a bolha da postagem com as respostas).

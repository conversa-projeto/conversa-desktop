# 2026-11-13 · 15 · Etapa 2.31: fecho da Etapa 2 (F1)

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** documentação e teste
- **Itens:** `TODO.md` 2.31, Q.1 (os testes do Kotlin da etapa e a cobertura), Q.2 (a lista da F1 e o `cargo deny`) e Q.3 (a parte do teclado); FC-950, FC-958; doc 05 ("Desktop hoje"); doc 07 §7 (entrega da F1) e §8 critério 10
- **Branch:** `iron`
- **Commits:** `51b9974` (a correção achada no fecho, antes dele: `f2e71ab`, registro `2026-11-13-14`)

## Contexto
A Etapa 2 é a F1 do doc 07: servidor e login, a lista de conversas viva (fixar, arquivar, presença, digitando), contatos, grupos, o "Sair" e a regra D14. As 2.1 a 2.30 estão feitas. Ficam de fora só:
- as partes que esperam outra etapa, ⛔ nas linhas delas (o cabeçalho do chat, o FC-312, o FC-400);
- os testes 👤, que dependem do responsável.

O fecho segue o da Etapa 1 (registro `2026-11-10-08`) e pede:
- os testes do Kotlin portados e a cobertura medida (Q.1);
- a lista de segurança da fase, com os testes que a provam (Q.2);
- o doc 05 com o que a etapa entrega, com evidência (doc 07 §8, critério 10);
- o teste de entrega da F1 (doc 07 §7).

## O que foi feito
- **`crates/conversa-dados/tests/login.rs`:** o teste `o_login_sem_o_token_nao_entra_nem_guarda_nada`, o caso do Kotlin que faltava ("login sem token é resposta inválida e não salva nada").
  - O 200 com o token vazio e o 200 sem token voltam `RespostaInvalida`, sem sessão, sem o cofre e sem o último login.
  - A recusa do token vazio já existia no `ConversaApi::login` (`conversa-rede/tests/erro_api.rs`); faltava provar que nada fica no núcleo.
- **Doc 05:**
  - o GER-05 sai do ⬜ (🟡, o menu da linha da 2.12);
  - o GER-01 ganha o que a Etapa 2 ligou (os erros em linha das telas e o "Tentar de novo" da lista);
  - o DSK-37 fica ⬜ com o ⛔ da aba das Configurações;
  - o cabeçalho e a §5.8 recontados.
- **Doc 06:** o "Como ficou na F1" do FC-950 e do FC-958 (os dois seguem abertos, porque são contínuos).
- **O achado do fecho:** o primeiro `verificar` deste fecho falhou uma vez no teste da dica da bandeja (`app/rust/tests/bandeja.rs`). A causa era uma falha de segurança da F1: a resposta de um pedido que estava no ar quando a conta saiu voltava ao banco e à tela. Foi corrigida antes deste fecho, no registro `2026-11-13-14` (`f2e71ab`), com a geração dos dados da conta no banco.
- **`TODO.md`** (no commit seguinte, com o hash):
  - a 2.31: a segurança e o doc 05 marcados; a acessibilidade e a entrega da F1 com a parte feita e os 👤 abertos;
  - as linhas contínuas da Q.1 e da Q.2 com a nota da Etapa 2.

### Testes do Kotlin portados (Q.1)
Os arquivos de teste do Kotlin (branch `reescrita`, `eeaa568`) dos itens desta etapa, com o lugar de cada um no desktop:

| Kotlin | Testes | No desktop |
|---|---|---|
| `core/data` `AutenticacaoRepositorioTest` | 10 | `conversa-dados/tests/login.rs` (8), `cadastro.rs` (4), `dispositivo.rs` (5) e `login_registro.rs` (1). O "sair limpa o token de push" é o `sair_da_conta_fecha_o_socket_e_apaga_tudo_menos_o_dispositivo` (`fim_da_sessao.rs`): sem FCM no desktop, nada vai ao servidor |
| `core/data` `ConversasRepositorioTest` | 9 | `conversa-dados/tests/conversas.rs` (7), `fixadas.rs` (6), `arquivar.rs` (5), `contatos_e_direta.rs` (5) e `criar_grupo.rs` (4) |
| `core/data` `PresencaRepositorioTest` | 6 | `conversa-dados/tests/presenca.rs` (3), `presentes.rs` (4), `minha_presenca.rs` (2) e `uso::testes` (7). Os dois do digitando (a expiração de 4 s e a mensagem nova que limpa) são da 3.17 |
| `core/data` `IniciadorSessaoTest` | 4 | `conversa-dados/tests/fim_da_sessao.rs` (o 401 para, os outros erros mantêm a sessão), `tempo_real_da_lista.rs` e `eventos_do_sistema.rs` (sem sessão, nada abre). A nova tentativa depois de uma falha é a do cliente HTTP, a recarga de 2 min e o "Tentar de novo" da lista (`lista_de_conversas.rs`). A fila de envio a cada reconexão é da Etapa 3 |
| `core/data` `ConexaoTempoRealTest` | 3 | `conversa-dados/tests/sem_tempo_real.rs` (4) e, para o "segundo plano", a regra D14 (`regra_d14.rs`, 6) |
| `core/data` `SistemaRepositorioTest` | 4 | os 2 das permissões: `conversa-dados/tests/permissoes.rs` (4). Os parâmetros e os acessos são da Etapa 8 |
| `core/model` `ListaConversasTest` | 12 | `conversa-modelo` `lista::testes` (14), `texto::testes` (6) e `conversa::testes` (o título). Os 2 do rascunho são da 7.18 |
| `core/model` `PresencaTest` | 5 | `conversa-modelo` `presenca::testes` (9) |
| `core/model` `PermissoesDeUsoTest` | 3 | `conversa-modelo` `permissoes::testes` (3) |
| `feature/auth` `LoginViewModelTest` | 7 | o app: `telas::login` (4) e `tests/tela_de_login.rs` (7) |
| `feature/auth` `CadastroViewModelTest` | 4 | `telas::cadastro` (3), `conversa-modelo` `cadastro::testes` (2) e `tests/tela_de_cadastro.rs` (4) |
| `feature/auth` `ServidorViewModelTest` | 11 | `telas::servidor` (4), `tests/assistente_do_servidor.rs` (4) e `conversa-dados` `servidor::testes` (6). Não valem aqui os 2 do certificado próprio (o desktop nunca aceita certificado, 1.7) e os 3 da volta ao `http` (o desktop só fala `https`) |
| `feature/conversas` `ConversasViewModelTest` | 9 | `telas::conversas` (7), `tests/lista_de_conversas.rs` (5), `busca_e_nova_conversa.rs` (3) e `fixar_e_arrastar.rs` (3). O do rascunho é da 7.18 |
| `feature/conversas` `CriarGrupoViewModelTest` | 5 | `telas::criar_grupo` (4) e `tests/criar_grupo.rs` (4). A imagem do grupo espera o FC-400 (a parte do emoji está feita) |
| `feature/conversas` `BarraConversasTest` | 6 | não se aplica: é a barra do Android, com a lupa que abre o campo. O desktop tem o campo do web, sempre à mostra (2.9) |

São 14 dos 15 arquivos portados, cada um sem as partes que esperam outra etapa. Os testes de tela do desktop passam dos do Kotlin porque o desktop tem o que o celular não tem: a janela, o teclado, a bandeja e a regra D14. Os outros arquivos do Kotlin são de outras etapas (o `ChatTest` da 3, o `SistemaTest` e o `PesquisaTest` da 8).

### Cobertura do núcleo (Q.1, meta ≥ 70%)

| Crate | Linhas | Sem cobrir | Linhas | Regiões | Funções | Linhas na F0 |
|---|---|---|---|---|---|---|
| `conversa-banco` | 1161 | 39 | 96,6% | 87,3% | 97,1% | 97,3% |
| `conversa-dados` | 3305 | 190 | 94,3% | 93,8% | 95,6% | 91,3% |
| `conversa-modelo` | 1729 | 37 | 97,9% | 97,7% | 98,4% | 95,3% |
| `conversa-rede` | 3132 | 207 | 93,4% | 91,8% | 92,9% | 93,4% |
| `conversa-registro` | 945 | 69 | 92,7% | 91,2% | 89,7% | 93,3% |
| `conversa-sessao` | 444 | 42 | 90,5% | 88,1% | 88,0% | 91,6% |
| `conversa-sistema` | 798 | 122 | 84,7% | 85,6% | 77,9% | 85,8% |
| **Total** (com o `regras-de-dependencia.rs` de cada crate) | **11514** | **706** | **93,9%** | **92,1%** | **93,6%** | **92,5%** |

Abaixo de 80% nas linhas:
- `conversa-dados` `no_banco.rs` (62,5%), como na F0;
- `conversa-rede` `tempo_real/evento.rs` (68,5%): os tipos de evento das próximas etapas;
- `conversa-registro` `registro.rs` (77,9%): as falhas ao abrir a pasta;
- `conversa-sessao` `preferencias.rs` (79,3%);
- `conversa-sistema` `computador.rs` (73,6%): os caminhos de erro do Windows.

O `nucleo.rs`, que estava com 73,5% na F0, foi a 85,3%.

A medida é de antes da correção do `f2e71ab` (registro `2026-11-13-14`). Ela acrescenta o `no_banco_da_conta` e a geração do banco, com os quatro testes que os cobrem.

O `llvm-cov` avisou de 226 funções com dados que não casam ("mismatched data"). É o aviso de quando a mesma função chega de executáveis diferentes com instrumentação diferente. A conta dessas funções pode sair um pouco diferente da real, mas o total continua longe da meta.

### Segurança da F1 (Q.2)

| Regra | Testes que provam |
|---|---|
| A senha fora do registro (2.2, 2.5) | `conversa-dados/tests/login_registro.rs` `o_registro_nao_tem_a_senha`: o `tracing` inteiro, antes da redação, no login e no cadastro, aceitos e recusados (e sem o e-mail do cadastro) |
| A senha fora do disco, e o token só cifrado (2.2) | `conversa-dados/tests/login.rs` `entrar_guarda_o_token_o_dispositivo_e_o_login_digitado`: nem a senha nem o token em texto no `preferencias.json` e no `sessao.dat`. O mesmo pela tela em `app/rust/tests/tela_de_login.rs` `entrar_mostra_entrando_e_passa_a_conta`. A recusa e o login sem token não guardam nada (`a_recusa_nao_guarda_nada`, `o_login_sem_o_token_nao_entra_nem_guarda_nada`). O cadastro não entra nem guarda a sessão (`cadastro.rs`, `cadastrar_manda_os_campos_limpos_e_nos_limites_sem_token_e_nao_entra`). Nenhuma função da sessão recebe a senha (`conversa-sessao` `regras::nenhuma_funcao_recebe_a_senha`, da F0) |
| O 401 fecha o socket antes de tudo (2.4, FC-109) | `conversa-dados/tests/tempo_real.rs` `o_401_do_rest_fecha_o_socket_antes_de_o_erro_voltar`; `fim_da_sessao.rs` `o_401_fecha_o_socket_acaba_a_sessao_e_apaga_os_dados_da_conta`; `regra_d14.rs` `o_fim_da_sessao_com_o_socket_fechado_para_a_busca_e_nada_reabre`; na tela, `app/rust/tests/fim_da_sessao.rs` `o_401_volta_ao_login_com_o_aviso_de_sessao_expirada` (um `POST /login` só: nunca entra sozinho de novo) |
| Os dados da conta saem com ela (2.4; W2) | `conversa-dados/tests/fim_da_sessao.rs`: `sair_da_conta_fecha_o_socket_e_apaga_tudo_menos_o_dispositivo` e `trocar_para_outro_servidor_sai_da_conta_e_o_mesmo_nao`. Também `conversas.rs` (`sair_da_conta_esvazia_a_lista_e_a_proxima_sessao_comeca_carregando`), `presenca.rs` (`o_fim_da_sessao_apaga_a_presenca`) e `presentes.rs` (`a_falha_deixa_o_que_havia_e_o_fim_da_sessao_apaga`). O texto das mensagens não fica no arquivo do banco nem no WAL (`conversa-banco/tests/banco.rs`, `o_arquivo_reaberto_continua_com_os_dados`). A resposta que estava no ar quando a conta saiu não volta ao disco nem à tela (achado neste fecho e corrigido antes dele, registro `2026-11-13-14`, `f2e71ab`): `conversa-banco/tests/banco.rs` (`a_gravacao_de_uma_geracao_anterior_ao_apagar_tudo_nao_entra`, `o_apagar_tudo_espera_a_gravacao_conferida_e_apaga_depois`), `conversas.rs` (`a_carga_no_ar_quando_a_sessao_acaba_nao_volta_ao_banco`) e `sincronizacao.rs` (`o_que_estava_no_ar_quando_a_conta_saiu_nao_volta_ao_banco`) |
| Só a conversa aberta no 63, e `null` escondida ou bloqueada (2.16; S22) | `conversa-dados/tests/minha_presenca.rs`. Em `pelo_nucleo_a_janela_a_conversa_o_bloqueio_e_o_tempo_parado`: a conversa só aberta e à mostra; `null` minimizada e com a sessão bloqueada. Em `a_minha_presenca_vai_depois_do_login_so_quando_muda_e_de_novo_a_cada_login`: escondida, trocar de conversa não manda nada, e o fim da sessão não manda mais. As regras: `conversa-modelo` `presenca::testes::a_minha_presenca_pela_janela_pela_sessao_e_pelo_parado` e `conversa-dados` `uso::testes`. Quem chama o `definir_conversa_aberta` é a tela da conversa (Etapa 3) |
| Nada do socket no registro | o teste da F0 continua (`conversa-rede/tests/registro.rs`, `no_registro_nao_vai_o_token_nem_o_conteudo`); os eventos novos da etapa (60, 63, 66) não levam conteúdo de mensagem |
| Produção sem `unwrap`, `expect` nem `panic` fora das invariantes comentadas | o passo de produção do `verificar.ps1` |
| `cargo deny` limpo | "advisories ok, bans ok, licenses ok, sources ok" (no `verificar.ps1` deste fecho) |

Nesta etapa nenhum identificador do servidor vira caminho de arquivo: o banco é um arquivo só (`conversa.db`, `conversa-banco` `o_caminho_padrao_e_o_localappdata`). O identificador de anexo validado (FC-403) é a 4.5.

Ainda não se aplicam na F1:
- o Mark-of-the-Web (FC-407, 4.10);
- a captura de vídeo e tela só por ação explícita (6.18, 6.31);
- a DLL da libwebrtc por caminho completo (6.5).

### Entrega da F1 (doc 07 §7)

| O que a F1 entrega | Evidência |
|---|---|
| Servidor | o assistente da 1.13 e a troca sem reiniciar: `app/rust/tests/assistente_do_servidor.rs` (4) e `servidor_lento.rs` (2); `conversa-dados/tests/servidor.rs` (`trocar_o_servidor_reconfigura_rest_websocket_e_midia_sem_reiniciar`) e `fim_da_sessao.rs` (`trocar_para_outro_servidor_sai_da_conta_e_o_mesmo_nao`) |
| Login, com o cadastro, o dispositivo e a sessão que acaba | `conversa-dados/tests/login.rs` (8), `cadastro.rs` (4), `dispositivo.rs` (5) e `fim_da_sessao.rs` (6); `app/rust/tests/tela_de_login.rs` (7), `tela_de_cadastro.rs` (4) e `fim_da_sessao.rs` (3). 👤 com o servidor de desenvolvimento: o login, o cadastro novo e o repetido, o cadastro fechado e o token invalidado (2.31, linhas 1 e 2) |
| Lista de conversas viva | `conversa-dados/tests/conversas.rs` (7), `sincronizacao.rs` (21) e `tempo_real_da_lista.rs` (4); `app/rust/tests/lista_de_conversas.rs` (5), `busca_e_nova_conversa.rs` (3) e `menu_da_conversa.rs` (2); as regras no `conversa-modelo` (`lista`, 14; `texto`, 6). 👤 a mensagem e a leitura do web em até 2 s (2.7) |
| · fixar | `conversa-dados/tests/fixadas.rs` (6) e `app/rust/tests/fixar_e_arrastar.rs` (3). 👤 conferir no web (2.31, linha 3) |
| · arquivar | `conversa-dados/tests/arquivar.rs` (5) e `avisos.rs` (3); `app/rust/tests/arquivar.rs` (2) |
| · presença | `conversa-dados/tests/presenca.rs` (3), `presentes.rs` (4) e `minha_presenca.rs` (2); `conversa-modelo` `presenca` (9); `app/rust/tests/presenca.rs` (2) e `minha_presenca.rs` (1). 👤 com outra conta no web (2.15, 2.16) |
| · digitando | a linha mostra os pontinhos, e o gravando vence (`telas::conversas`, `o_item_leva_o_grupo_o_alfinete_o_contador_e_os_sinais`). Os WS 4 e 5, com a expiração de 4 s, são da 3.17: o doc 07 põe o digitando também na entrega da F2 |
| Contatos | `conversa-dados/tests/contatos_e_direta.rs` (5); o WS 66 em `sincronizacao.rs` (`o_66_rele_os_contatos_na_hora_e_de_novo_um_pouco_depois_uma_vez_so`); a "Nova conversa" em `busca_e_nova_conversa.rs` |
| Grupos | `conversa-dados/tests/criar_grupo.rs` (4), `dados_do_grupo.rs` (6) e `permissoes.rs` (4); `app/rust/tests/criar_grupo.rs` (4), `dados_do_grupo.rs` (6) e `permissoes_de_uso.rs` (1). ⛔ a imagem do grupo (FC-400) e abrir o grupo criado (3.2); 👤 conferir no web (2.13, 2.14, 2.23) |
| "Sair" | o "Sair da conta": `conversa-dados/tests/fim_da_sessao.rs` (`sair_da_conta_fecha_o_socket_e_apaga_tudo_menos_o_dispositivo`), `app/rust/tests/fim_da_sessao.rs` (`sair_da_conta_nas_configuracoes_volta_ao_login_sem_aviso`) e `lista_de_conversas.rs` (`sair_da_conta_tira_a_lista`). O "Sair do Conversa" pela bandeja: `app/rust/tests/bandeja.rs` (3) e `conversa-dados/tests/bandeja.rs` (4) |
| Regra D14 | `conversa-dados/tests/regra_d14.rs` (6), `eventos_do_sistema.rs` (8) e `sem_tempo_real.rs` (4); `conversa-dados` `uso::testes` (7); `app/rust/tests/eventos_do_sistema.rs` (1) e `sem_tempo_real.rs` (1). 👤 o push no celular com o desktop bloqueado ou parado (2.4, 2.17) |
| O script da 1.3 limpo | `verificar.ps1`: ver "Como foi verificado" |

Também são da etapa:
- a janela principal com a navegação (`app/rust/tests/navegacao.rs`, 7);
- a barra que se oculta (`menu_oculto.rs`);
- a faixa do tempo real (2.18);
- as permissões de uso (2.20).

### Acessibilidade (Q.3)
A parte do teclado está nos testes sem janela:
- o login: `tela_de_login.rs`, `o_enter_no_usuario_passa_a_senha_e_na_senha_entra`;
- as seções: `navegacao.rs`, `o_teclado_escolhe_a_secao`;
- o menu da linha: `menu_da_conversa.rs`, `shift_f10_na_linha_com_o_foco_abre_o_menu_e_esc_fecha`;
- a barra oculta, com o anel só pelo teclado: `menu_oculto.rs`;
- os diálogos: `componentes.rs`, o Esc e o Enter.

O Narrador fica 👤 (alguém ouve). A tecla Menu espera o IR-36, e o foco de volta na linha depois do menu, o IR-37.

## Como foi verificado
- **`verificar.ps1`:**
  - **A primeira rodada** falhou no `a_dica_da_bandeja_diz_quantas_nao_lidas_e_volta_ao_nome_sem_sessao`: a dica ficou "Conversa — 3 mensagens não lidas" depois do "Sair da conta". O teste passava sozinho. A causa e a correção estão no registro `2026-11-13-14`.
  - **Depois da correção:** "Tudo certo" (150 s), com este fecho junto (o teste novo do login). Passaram 645 testes, com 5 ignorados (os do servidor de desenvolvimento), e o `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok". O teste da bandeja passou mais 15 vezes seguidas.
- **`cobertura.ps1 -Limpar`:** saída 0, 49 executáveis de teste, e o `target\cobertura` apagado no fim (o disco ficou com 20,6 GB livres).
- **O teste novo provocado:** sem a conferência do token vazio no `ConversaApi::login` (`if false`), o login com o token vazio entrou e o teste falhou. O fonte voltou com o mesmo *hash* e a data atualizada.
- **Kotlin:** a contagem dos `@Test` de cada arquivo conferida na `reescrita` (`eeaa568`).
- **Doc 05:** recontado por *script* a partir das tabelas:
  - a §2 com as 178 linhas (3 ✅, 25 🟡, 1 ➖ e 149 ⬜);
  - a §4 com os 41 DSK (2 ✅, 21 🟡 e 18 ⬜);
  - nenhuma linha da F1 ainda com ⬜, além do DSK-37 (⛔).
- **Os nomes dos testes citados** neste registro e nos docs 05 e 06 foram conferidos nos fontes.

## Decisões
- **Nada contra o servidor de desenvolvimento neste fecho.** O login, o cadastro, o token invalidado e as conferências com o web pedem uma conta de teste e mexem no servidor compartilhado com outras sessões. Ficam 👤 nas linhas 1 a 3 da 2.31. Todo o resto está provado com o servidor e o socket falsos.
- **Nenhuma linha da F1 virou ✅ no doc 05.** Cada uma espera um 👤 ou a tela de outra etapa, e a §6 só aceita ✅ com a evidência inteira.
- **O `BarraConversasTest` não se porta.** A barra com a lupa é do celular; o desktop segue o web.
- **O digitando entra em duas partes:** a linha da lista mostra os sinais na F1, e os eventos chegam com o chat (3.17, F2), como os dois itens do doc 07 §7 pedem.

## Pendências / próximos passos
- **👤 com o responsável:**
  - as linhas 1 a 3 da 2.31 (o 401, o cadastro e as fixadas com o servidor de desenvolvimento e o web, e o push no celular);
  - o Narrador (Q.3);
  - os 👤 de cada item da etapa: 2.3, 2.6, 2.7, 2.11, 2.12, 2.13, 2.14, 2.15, 2.16, 2.17, 2.18, 2.19, 2.20, 2.23, 2.25, 2.26, 2.27 e 2.28.
- **⛔ que continuam:**
  - a captura `lista-erro` (2.6);
  - a tecla Menu (IR-36);
  - o que espera a tela da conversa (2.12, 2.13, 2.14, 2.15, 2.21, 2.22, 2.27);
  - o "Não perturbe" na bandeja (2.19, Etapa 5) e as várias janelas (2.16, Etapa 9);
  - o FC-312 (2.29) e o FC-400 (2.23);
  - o aviso da regra D14 e o texto da Privacidade (Etapa 8);
  - a regra D14 sai com o S2/S18 do servidor.
- **Etapa 3:** começa pela 3.1. A cobertura e a lista de segurança voltam no fecho dela.

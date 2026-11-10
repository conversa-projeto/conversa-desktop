# 2026-11-10 · 08 · Etapa 1.19: fecho da Etapa 1 (F0)

- **Fluxo:** Fundação (etapa 1)
- **Tipo:** documentação e ferramenta (a medida da cobertura)
- **Itens:** `TODO.md` 1.19, Q.1 (a ferramenta de cobertura e a medida da Etapa 1) e Q.2 (a lista da F0 e o `cargo deny`); FC-950, FC-958; doc 05 ("Desktop hoje"); doc 07 §7 (entrega da F0) e §8 critério 10
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
A Etapa 1 é a F0 do doc 07: o *workspace* com o app Iron vazio, o registro, a sessão, a rede, o tempo real, o banco e os testes. As 1.1 a 1.18 estão feitas; os testes 👤 que dependem do responsável ficaram ⛔ nas linhas deles. O fecho pede:
- os testes do Kotlin portados e a cobertura do núcleo medida (Q.1);
- a lista de segurança da fase, com os testes que a provam (Q.2);
- o doc 05 com o que a etapa entrega, com evidência (doc 07 §8, critério 10);
- o teste de entrega da F0 (doc 07 §7).

## O que foi feito
- **`ferramentas/cobertura.ps1`** (novo): mede a cobertura sem instalar nada.
  - **Como:** a instrumentação do próprio rustc (`-C instrument-coverage`) e o `llvm-profdata`/`llvm-cov` do LLVM que já estava no computador (`C:\Program Files\LLVM`, 23.1.5). O rustc 1.99 usa o LLVM 23.1.1, e o formato dos perfis só se lê com a mesma versão maior; o script confere isso antes. O LLVM do NDK do Android é o 21 e não serve.
  - **O que mede:** os 7 crates do núcleo com código (`conversa-modelo`, `-registro`, `-rede`, `-banco`, `-sessao`, `-dados`, `-sistema`), pelos testes de unidade e os de `tests/`. Ficam de fora o app (a tela), o `conversa-testes` (apoio de teste), os `--ignored` (o servidor de desenvolvimento) e os crates ainda vazios (`conversa-chamada`, `-midia`, `-webrtc`).
  - **Onde:** um `target\cobertura` próprio (2,1 GB, porque o build instrumentado não serve ao normal); o `-Limpar` apaga no fim.
  - **Os acertos das primeiras rodadas:**
    - o arquivo precisa do BOM (o PowerShell 5.1 lê sem BOM como ANSI);
    - o `"$Var:"` vira unidade de disco (`${Var}`);
    - com o `Stop`, o PowerShell 5.1 toma o stderr redirecionado do cargo por erro;
    - os 457 perfis (um por processo; os testes que abrem o próprio executável somam muitos) passaram do limite da linha de comando e vão numa lista (`--input-files`);
    - os fontes do Rust chegam com o caminho misturado (`lib\rustlib/src`), e o filtro aceita as duas barras.
- **Doc 05:**
  - a coluna "Desktop hoje" ganhou a evidência na célula (o commit e o teste);
  - as duas tabelas dos DSK (§4.1 e §4.2) ganharam a coluna, que antes era só "⬜ em todos";
  - o cabeçalho (Bases, Desktop) e a §5.8 foram recontados.
- **Doc 06:** o "Como ficou na F0" do FC-950 e do FC-958 (os dois seguem abertos, porque são contínuos).
- **`TODO.md`:** a 1.19 marcada, e as linhas contínuas da Q.1 e da Q.2 com a nota da Etapa 1.

### Testes do Kotlin portados (Q.1)
Os arquivos de teste do Kotlin (branch `reescrita`, `35fd51d`) dos itens desta etapa, com o lugar de cada um no desktop:

| Kotlin | Testes | No desktop |
|---|---|---|
| `core/registro` `ArquivosDoRegistroTest` | 8 | `conversa-registro` `arquivos::testes` |
| `core/registro` `LinhaDoRegistroTest` | 5 | `conversa-registro` `linha::testes` |
| `core/network` `RedeTest` | 14 | `conversa-rede/tests/http.rs` (20) e `erro_api.rs` (8) |
| `core/network` `RegistroHttpTest` | 6 | `conversa-rede`: `http::registro::testes` (o endereço, a URL assinada e os tamanhos), `erro::testes` (o erro com o status) e `tests/registro.rs` (o socket sem conteúdo). Fica de fora "serviços de mapa só pelo nome", que vai com o mapa (Etapa 7) |
| `core/network` `ServerConfigTest` | 8 | `conversa-rede` `servidor::testes` e `tests/servidor.rs` (4) |
| `core/network` `DesserializacaoTest` | 22 | `conversa-rede/tests/desserializacao.rs` (26) |
| `core/network` `ConversaJsonTest` | 1 | `conversa-rede` `json::testes` (as datas do servidor) |
| `core/network` `EventoSocketParserTest` | 11 | `conversa-rede/tests/evento_socket.rs` (12) |
| `core/network` `RealtimeClientTest` | 6 | `conversa-rede/tests/tempo_real.rs` (16) |
| `core/network` `ConfiancaServidorTest` | 4 | `conversa-rede/tests/tls.rs` e `certificado_sempre_validado.rs`. A parte de "aceitar o certificado exato" não vale aqui: o desktop nunca aceita certificado (decisão da 1.7) |
| `core/datastore` `SessaoStoreTest` | 3 | `conversa-sessao/tests/sessao.rs` (10) |
| `core/database` `BancoTest` | 3 | `conversa-banco/tests/banco.rs` (21) |
| `core/data` `SyncManagerTest` | 9 | `conversa-dados/tests/sincronizacao.rs` (19) |
| `core/database` `MigracoesTest` | 2 | ⛔ até haver a segunda versão do esquema (TODO 1.11) |
| `core/data` `PresencaRepositorioTest` | 6 | Etapa 2. A ressincronização já grava a presença (`sincronizacao.rs`); o resto (mandar a minha, ausente, digitando) é do repositório |
| `core/data` `AtividadesRepositorioTest` | 4 | Etapa 8. A ressincronização já grava as atividades; abrir, concluir e paginar são do repositório |

Os 13 primeiros estão portados. Os testes do desktop passam dos do Kotlin porque cobrem o que o Windows pede: o *ping*, o 401, as gerações do socket, a troca de servidor, a DPAPI e a gravação interrompida.

### Cobertura do núcleo (Q.1, meta ≥ 70%)

| Crate | Linhas | Sem cobrir | Linhas | Regiões | Funções |
|---|---|---|---|---|---|
| `conversa-banco` | 1112 | 30 | 97,3% | 87,8% | 97,0% |
| `conversa-dados` | 1133 | 99 | 91,3% | 91,7% | 91,7% |
| `conversa-modelo` | 449 | 21 | 95,3% | 95,9% | 94,6% |
| `conversa-rede` | 3017 | 199 | 93,4% | 91,9% | 92,5% |
| `conversa-registro` | 896 | 60 | 93,3% | 91,8% | 89,4% |
| `conversa-sessao` | 392 | 33 | 91,6% | 89,5% | 87,1% |
| `conversa-sistema` | 677 | 96 | 85,8% | 87,1% | 77,5% |
| **Total** (com o `regras-de-dependencia.rs` de cada crate) | **8019** | **600** | **92,5%** | **90,2%** | **91,8%** |

Abaixo de 80% nas linhas:
- `conversa-dados` `no_banco.rs` (62,5%) e `nucleo.rs` (73,5%): o que só a Etapa 2 usa;
- `conversa-rede` `tempo_real/evento.rs` (68,5%): os tipos de evento das próximas etapas;
- `conversa-registro` `registro.rs` (77,9%): as falhas ao abrir a pasta;
- `conversa-sessao` `preferencias.rs` (78,5%).

No `conversa-sistema`, o que sobra são os caminhos de erro do Windows (um aviso que não liga), que os testes não provocam.

### Segurança da F0 (Q.2)

| Regra | Testes que provam |
|---|---|
| Nada de token, senha ou conteúdo de mensagem no registro (1.4, FC-953) | `conversa-registro`: `tests/redacao.rs` (`token_senha_e_texto_de_mensagem_nao_aparecem_no_arquivo`), `sigilo::testes::nao_vaza_token_senha_nem_assinatura`, `camada::testes::campos_de_nome_sensivel_saem_escondidos`. `conversa-rede/tests/registro.rs`: `o_registro_tem_uma_linha_por_requisicao_sem_token_nem_corpo`, `o_erro_cru_do_banco_vai_ao_registro_sem_os_valores_e_nao_a_tela`, `os_textos_da_pessoa_nao_vao_ao_registro_de_novo` e, no tempo real, `no_registro_nao_vai_o_token_nem_o_conteudo` (o texto da mensagem, o emoji da reação, o tipo novo e o chat da chamada fora do arquivo) |
| Validação do certificado sempre ligada (1.7, FC-106) | `conversa-rede/tests/certificado_sempre_validado.rs` (`nenhum_jeito_de_aceitar_qualquer_certificado`, que procura nos fontes qualquer jeito de desligar); `tests/tls.rs` (`o_rest_recusa_o_certificado_autoassinado`, `o_websocket_recusa_o_certificado_autoassinado`); `tests/servidor.rs` (`certificado_autoassinado_e_recusado_com_o_motivo`); `tests/tempo_real.rs` (`o_abridor_do_app_so_abre_wss_e_valida_o_certificado`) |
| O token só para a `/api/` do servidor (1.8) | `conversa-rede/tests/http.rs`: `token_so_vai_para_a_api_do_servidor_nunca_para_o_storage_nem_para_outro_servidor`, `o_authorization_nao_entra_por_fora_da_camada`, `nao_segue_redirecionamento` |
| Só o token, com a DPAPI, e nunca a senha (1.12, FC-111) | `conversa-sessao`: `regras::nenhuma_funcao_recebe_a_senha`, `cifrador::testes` (`a_dpapi_cifra_e_decifra`, `outra_entropia_ou_um_byte_trocado_nao_decifra`), `tests/sessao.rs` (`grava_cifrado_e_le_de_volta_igual`, `com_a_dpapi_fechar_e_abrir_mantem_a_sessao`, `o_debug_do_store_nao_mostra_a_sessao`) |
| O que chega de fora é validado | `conversa-sistema`: o pedido da outra instância (`WM_COPYDATA`) em `instancia::testes::recusa_o_pedido_grande_demais_quebrado_ou_com_nulo` e `tests/instancia.rs` (`o_pedido_de_fora_sem_a_marca_grande_ou_quebrado_e_recusado`, `argumentos_demais_nao_saem`); o bloqueio de outra sessão ignorado (`tests/eventos.rs`, `bloquear_e_desbloquear_chegam_uma_vez_e_so_os_desta_sessao`). O `CONVERSA_INSTANCIA` (o nome da instância dos testes) só vale no build de depuração |
| Produção sem `unwrap`, `expect` nem `panic` fora das invariantes comentadas | o passo de produção do `verificar.ps1` (*clippy* nas bibliotecas e nos executáveis) |
| `cargo deny` limpo | "advisories ok, bans ok, licenses ok, sources ok" (no `verificar.ps1` de hoje) |

Ainda não se aplicam na F0: o identificador de anexo validado (FC-403, 4.5), o Mark-of-the-Web (FC-407, 4.10), a captura de vídeo e tela só por ação explícita (6.18, 6.31) e a DLL da libwebrtc por caminho completo (6.5).

### Entrega da F0 (doc 07 §7)

| O que a F0 entrega | Evidência |
|---|---|
| O app abre com tema, janela e bandeja | Aberto de verdade (`target\debug\conversa.exe`, hoje). Abriram a janela principal "Conversa", o ícone da bandeja (a janela `tray_icon_app`), o assistente do servidor por cima (sem servidor salvo) e a janela dos eventos do sistema. O registro mostrou "núcleo montado com_servidor=false" e "eventos do sistema ligados". Fechar o assistente pelo X fechou o app ("o assistente do servidor fechou sem salvar: o app fecha", "eventos do sistema desligados", "o app fechou"), com a saída 0. Sem janela: `app/rust/tests/janela_principal.rs` (`a_janela_principal_tem_o_titulo_e_a_bandeja`, `as_cores_do_tema_vem_da_paleta_do_conversa`, `sair_pela_bandeja_fecha_a_janela_principal`), `base_da_janela.rs` e `assistente_do_servidor.rs` |
| Registro com redação | a linha da segurança acima; `conversa-registro/tests/panico.rs` (o *panic* com a pilha) |
| Preferências | `conversa-sessao/tests/sessao.rs`: `preferencias_gravam_e_voltam`, `chaves_desconhecidas_ficam_e_arquivo_ilegivel_volta_ao_padrao` |
| Sessão com a DPAPI | a linha da segurança acima |
| `ConversaApi` tipada | `conversa-rede/tests/http.rs`, `erro_api.rs` e `desserializacao.rs` (as *fixtures* do contrato), contra o `ServidorHttpFalso` do `conversa-testes` (o *fake* da `ConversaApi`) |
| `RealtimeClient` conectando, com reconexão | `conversa-rede/tests/tempo_real.rs` (`conecta_em_wss_manda_o_login_e_repassa_os_eventos`, `reconecta_sozinho_quando_o_servidor_fecha_ou_a_conexao_cai`, `a_espera_entre_as_tentativas_cresce_e_volta_ao_comeco_depois_de_conectar`, `manda_ping_a_cada_20_s_e_o_pong_que_nao_volta_derruba_a_conexao`); a reconexão na hora pelos eventos do sistema (1.18) |
| SQLite | `conversa-banco/tests/banco.rs` (21, inclusive `o_arquivo_reaberto_continua_com_os_dados` e `o_banco_vai_entre_threads`) |
| O script da 1.3 limpo | `verificar.ps1`: "Tudo certo" (71 s) |

## Como foi verificado
- `verificar.ps1`: "Tudo certo" (71 s). Passaram 409 testes, com 5 ignorados (os do servidor de desenvolvimento), e o `cargo deny` deu "advisories ok, bans ok, licenses ok, sources ok".
- **`cobertura.ps1`**, duas rodadas completas com o `-Limpar`: saída 0, 28 executáveis de teste e o `target\cobertura` apagado no fim. Os números da tabela são da segunda rodada.
- **Kotlin:** a contagem dos `@Test` de cada arquivo conferida na `reescrita` (`35fd51d`).
- **Doc 05:** as 178 linhas da §2, sem ID repetido (a conferência da §6); os 41 DSK com a coluna nova (8 colunas em todas as linhas).
- **O app aberto de verdade** (a tabela da entrega): um *script* do PowerShell listou as janelas do processo e mandou o `WM_CLOSE` à de cima.
  - A primeira tentativa fechou pela janela principal (`CloseMainWindow`), que estava desabilitada debaixo do assistente: o app não fechou e foi encerrado à força.
  - É o comportamento esperado de uma janela modal, não um defeito.

## Decisões
- **A ferramenta de cobertura (Q.1):** o LLVM que já estava instalado, sem o `cargo-llvm-cov` (instalar uma ferramenta pede a autorização do responsável). O preço é casar a versão maior do LLVM com a do rustc: trocar o Rust de versão (o `rust-toolchain.toml`) pode pedir outro LLVM, e o script avisa.
- **O "Desktop hoje" dos DSK:** a coluna existe agora nas duas tabelas, pela regra da §6 (item 1), que já pedia rever os DSK da fase. ✅ só com o teste que prova; o resto ficou 🟡, com o que falta escrito na célula. O DSK-25 (a barra do sistema) ficou 🟡 porque não há teste, só a decisão da 1.17.
- **A meta de 70%** vale para o núcleo inteiro, e não por arquivo: os arquivos abaixo de 80% são, quase todos, código que a Etapa 2 vai usar.

## Pendências / próximos passos
- **👤 com o responsável:** os testes manuais da 1.16, 1.17 e 1.18 (dois monitores, o toast com o nome, o Win+L, suspender, a rede e ficar parado) e a DPAPI em outra conta do Windows. Seguem ⛔ nas linhas deles, e as linhas do doc 05 que dependem deles ficaram 🟡.
- **⛔ que continuam:** o 1.9 de ponta a ponta e a migração da 1.11 (o `MigracoesTest`).
- **Etapa 2:** começa pela 2.1. A cobertura e a lista de segurança voltam no fecho dela (2.31).

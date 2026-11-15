# 2026-11-15 · 40 · Etapa 5.11: fecho da Etapa 5 (F5)

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita "Qualidade, segurança e publicação" (Q.2, Q.3) e "Planejamento e documentação" (o doc 05)
- **Tipo:** teste e documentação
- **Itens:**
  - `TODO.md` 5.11: as linhas "Segurança (FC-958, Q.2)", "Acessibilidade (FC-951, Q.3)" (fica `[ ]`, 👤), "Doc 05" e "**Teste:** entrega da F5"; a Q.2 (a lista de cada fase e o `cargo deny` no fecho);
  - FC-958, FC-951; NOT-01 a NOT-04, CON-12, MSG-04, CON-04, AUT-05; DSK-03, DSK-05 a DSK-09, DSK-11, DSK-15, DSK-28, DSK-36 e DSK-39.
- **Branch:** `lote/2026-11-15-r5-a` (lote A da rodada 5; o quarto agente junta na `iron`)
- **Commits:** `a1eda36` (o teste, o doc 05, este registro e a linha no índice); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A Etapa 5 (F5) fez as linhas 5.2 a 5.10 nas rodadas 3 e 4 (registros `2026-11-15-21` a `-30`, com a junção no `-36`), e o lote A da rodada 5 fez os testes pendentes (`-37`), as matrizes (`-38`) e as sobras da rodada 4 (`-39`). Faltavam as linhas do fecho: a segurança (Q.2), a acessibilidade (👤), o doc 05 e o teste da entrega (doc 07 §7).

## O que foi feito

### Segurança da F5 (Q.2)

| Ponto | Testes que provam |
|---|---|
| Os argumentos do `conversa://` validados: só ids numéricos (5.8) | **A leitura** (`conversa-sistema` `protocolo.rs`): `o_link_bom_da_a_conversa_e_a_mensagem`, `as_entradas_ruins_sao_recusadas` (o id vazio, o negativo, o zero, o com sinal ou zero na frente, as letras, os dígitos que não são ASCII, o enorme, o `..`, o `%2F`, o parâmetro a mais, o texto depois do id) e `outro_esquema_nao_e_link_do_conversa`; **os argumentos do processo** (`argumentos.rs`): `um_link_bom_abre_e_tira_o_minimizado` e `com_um_recusado_ou_dois_links_nada_abre`; **no app:** `protocolo_conversa.rs` (`os_links_ruins_de_outra_instancia_nao_abrem_nada`, `os_links_ruins_do_comeco_nao_abrem_nada`, `o_link_de_outra_instancia_traz_a_janela_e_abre_a_conversa`, `o_link_do_comeco_espera_a_lista_da_sessao`) e `protocolo_registro.rs` (`o_link_de_fora_nao_vai_ao_registro`: o link recusado não vai ao registro do app); a conversa fora da lista da conta não abre, pelo toast nem pelo link (`toasts.rs` `o_toast_e_o_link_de_uma_conversa_fora_da_lista_trazem_a_janela_e_nao_abrem_nada`) |
| Nenhum conteúdo de mensagem no registro dos toasts (o texto e o nome de quem mandou) | **Novo:** `app/rust/tests/registro_dos_toasts.rs` `o_texto_das_mensagens_e_o_nome_de_quem_mandou_ficam_fora_do_registro_dos_toasts` (abaixo); a tela e o núcleo já registravam só os ids (`telas/toasts/ligacao.rs`, `telas/toasts/mod.rs`, `conversa-dados/src/toasts.rs`), e o `conversa-sistema` `toast.rs` não registra nada |
| O AUMID no `HKCU` só pelo `main`; o `app()` e os testes usam o falso | o caminho, procurado por `grep` (abaixo); `toasts.rs` `sem_o_servico_do_sistema_nada_sai` (o `app_com` sem o serviço do `main`: nenhum toast nem form); os testes dos toasts põem o `ToastsDoSistema` falso no `ToastsEmSilencio` |
| As chaves do `HKCU` do protocolo (5.8) e do iniciar com o Windows (5.7) só pelo `main` | o `chaves_do_usuario::do_sistema()` só é chamado no `main.rs` (o `registrar_o_protocolo`, que pula a instância de teste); o valor do iniciar com o Windows ainda não tem quem o grave no app (quem liga e desliga é a tela da Etapa 8); os testes usam o falso das chaves (`protocolo.rs` `so_registra_quando_falta_ou_esta_quebrado`, `o_caminho_que_nao_serve_nao_vai_ao_registro`; `iniciar_com_o_windows.rs` `ligar_e_desligar`, `o_valor_gravado_tem_o_caminho_entre_aspas_e_o_minimizado`) |
| Produção sem `unwrap`, `expect` nem `panic`; `cargo deny` | o `verificar.ps1` inteiro (abaixo) |

**O teste do registro dos toasts** (binário próprio, com um teste só, porque o assinante do `tracing` é global; começa pela captura, como o `registro_do_chat.rs`). O `RegistroCapturado::instalar_em_todas_as_threads` pega todos os níveis de todas as threads (a tela, o runtime do núcleo, a rede), sem a redação do `conversa-registro`. Com o servidor e o socket falsos, o banco em memória e o `ToastsDoSistema` falso (nenhum toast de verdade; o teste não liga o som), o teste passa por:
- **mostrar** (5.3): a mensagem do Bruno pelo WS 2, com o título e o corpo do toast conferidos (o nome e o texto vão ao toast);
- **trocar**: a nova da mesma conversa troca o toast dela, e a de outra conversa abre outro;
- **fechar** (5.5): a conversa lida em outro aparelho (a lista recarregada);
- **as ações** (5.4): "Marcar como lida" (o `POST /mensagem/visualizar`), "Responder" do app (abre a conversa) e o "Responder" com o texto do núcleo (o `ToastsDeMensagem::responder`, que o app usa quando a IR-19 der o campo do toast: o texto vai pela fila de envio e chega no `PUT /mensagem`);
- **a resposta a uma postagem** (5.9, o WS 64), com o nome no corpo do toast;
- **o calado pelo "não perturbe"** (5.10): a mensagem e a resposta a uma postagem, com o modo ligado, não saem;
- **o fim da sessão**: o "Sair da conta" tira o toast aberto.

E confere:
- cada caminho deixou a linha dele no registro, só com os ids ("toast de mensagem", "o toast apareceu", "o toast fecha", "o botão do toast marca a conversa como lida", "o toast marcou a conversa como lida", "clique no toast", "a resposta do toast foi para a fila de envio", "resposta de postagem", "o não perturbe cala o toast", "os toasts da conta fecham");
- nenhuma linha tem o texto das mensagens, a prévia do WS 2, o sobrenome de quem mandou (o "Quixotesco" do contato, da mensagem e do título do WS 2, que só ele tem), o texto da resposta nem a senha.

**Onde o AUMID vai ao `HKCU`** (procurado por `grep` por `AppUserModelId`, `toast::do_sistema`, `usar_os_toasts_do_sistema` e `marcar_aumid` no app e nos crates):
- o `HKCU\Software\Classes\AppUserModelId\Conversa.Desktop` (o `DisplayName`) é gravado só pelo `imp::ToastsDoWindows` do `conversa-sistema` (`toast.rs`, o `registrar`, no primeiro toast), que só nasce no `toast::do_sistema()`;
- o `toast::do_sistema()` só é chamado no `telas::toasts::servico::usar_os_toasts_do_sistema`, e este só no `main.rs` (depois do `app_com`); o `app()` e o `app_com` não instalam serviço nenhum do sistema (`lib.rs`, o `montar`);
- o serviço de notificações do próprio Aylis (o `notify.rs` da `aylis-platform-winit`, que também grava o nome) só existe com a janela de verdade rodando: os testes sem janela não o têm (o `sem_o_servico_do_sistema_nada_sai`). O exemplo `toast_de_teste` (o 👤 da 1.17, rodado à mão) é o único outro caminho, de propósito;
- o `marcar_aumid` (`processo.rs`) é só o `SetCurrentProcessExplicitAppUserModelID` do processo, sem o registro do Windows: o `main.rs`, o exemplo e dois testes (`base_da_janela.rs` e `conversa-sistema/tests/instancia.rs`) o chamam.

### Entrega da F5 (doc 07 §7)

| O que a F5 entrega | Evidência |
|---|---|
| Toasts com resposta | o toast, um por conversa e em silêncio (5.3, `3755148`), as ações "Marcar como lida" e "Responder" (5.4, `d8337f5`; o "Responder" abre a conversa: o texto digitado no toast é ⛔ IR-19), o fechar (5.5, `f5c95ea`) e a resposta a uma postagem (5.9, `475d4fc`): `conversa-dados/tests/toasts.rs` (15) e `app/rust/tests/toasts.rs` (14, com os 3 dos testes pendentes, `ffa7d41`) |
| Sons | 5.2 (`bbdb225`): `conversa-midia/tests/sons.rs` (3), `app/rust/tests/sons_e_foco.rs`; o som e o toast juntos em `toasts.rs` (a junção, `0ff64b9`) |
| "Não perturbe" | 5.10 (`d99d6d6`) e a junção (`0ff64b9`): `app/rust/tests/nao_perturbe.rs` (4), `conversa-midia/tests/nao_perturbe.rs`, os do `conversa-modelo` e do `conversa-sessao`, e em `toasts.rs` o modo do app e o Windows falso calando o toast e o som |
| Contador | 5.6 (`db0dd59`): `app/rust/tests/barra_de_tarefas.rs` `o_contador_bate_com_a_soma_da_lista` (o `tskBarra` e o selo da bandeja); zerado no fim da sessão (`toasts.rs` `a_conversa_lida_e_o_fim_da_sessao_tiram_os_toasts_e_soltam_os_forms`) |
| Piscar | 5.6 (`db0dd59`): `barra_de_tarefas.rs` `a_mensagem_nova_sem_o_foco_pisca_e_a_chamada_pisca_ate_parar` e `sem_o_piscar_ligado_nada_pisca_nem_cai` (o `PiscarFalso`) |
| Iniciar com o Windows | 5.7 (`8612946`): os 5 de unidade do `iniciar_com_o_windows.rs` (o falso das chaves) e `app/rust/tests/iniciar_com_o_windows.rs` (3) |
| Instância única com *deep link* | a instância única da 1.17 (`45b089c`: `instancia_unica.rs`, `conversa-sistema/tests/instancia.rs`) e o link do `conversa://` (5.8, `5c3716b`): `protocolo_conversa.rs` `o_link_de_outra_instancia_traz_a_janela_e_abre_a_conversa` e `o_link_do_comeco_espera_a_lista_da_sessao` |
| O script da 1.3 limpo | `ferramentas/verificar.ps1` nesta branch, com o teste novo: "Tudo certo" (a formatação, os dois *clippy*, os testes do *workspace* e o `cargo deny`; abaixo) |

Os 👤 da entrega, com o web e o Windows de verdade: o toast mandado pelo web, com as ações, o fechar e a resposta a uma postagem, olhado na central (5.3, 5.4, 5.5 e 5.9); o nome "Conversa" e o comportamento com o "não perturbe" e a tela cheia do Windows de verdade (5.3, o teste herdado do FMX); ouvir os sons com as mensagens do web (5.2); a conferência à mão do "não perturbe" (5.10); o piscar que para ao focar (5.6); reiniciar o Windows com o iniciar ligado (5.7); o `start conversa://conversa/12?mensagem=345` (5.8). E o ⛔: o texto digitado no "Responder" e o clique com o app fechado (IR-19, 5.1).

### Acessibilidade (Q.3)
Fica `[ ]`: o contador da barra de tarefas e os toasts lidos pelo Narrador precisam de alguém ouvindo (👤). A descrição acessível do contador espera a IR-61 (5.6).

### Cobertura (Q.1)
É do quarto agente desta rodada (o `cobertura.ps1`, que usa um target próprio): não rodou aqui.

### Doc 05
- As linhas da F5 revistas, com o commit e os testes na célula:
  - 🟡 as quatro da §2 (NOT-01 a NOT-04), com o que falta (o 👤 com o web e o toast de verdade; a IR-19 e a IR-23);
  - 🟡 os sete DSK da F5 (DSK-05, DSK-06, DSK-07, DSK-08, DSK-11, DSK-15 e DSK-28), com o 👤, a parte das Configurações (Etapa 8) ou do instalador (Etapa 9) e as IR com contorno.
- As linhas que a etapa completou:
  - o MSG-04 ficou ✅: só esperava o toast fechar ao zerar (5.5);
  - o CON-12 (F2/F5), o AUT-05 e o CON-04 ganharam a parte da Etapa 5 e continuam 🟡;
  - o DSK-03 deixou de dizer que faltam o "Não perturbe" e o selo; o DSK-09, o DSK-36 e o DSK-39 ganharam a parte da etapa.
- O cabeçalho do doc (a data e o commit do desktop) e a §5.8 recontados por *script*:
  - §2: 12 ✅, 65 🟡, 1 ➖ e 100 ⬜;
  - §4: 2 ✅, 30 🟡 e 9 ⬜.
- Os nomes dos testes citados no doc 05 e neste registro foram conferidos nos fontes por *script* (o `fn <nome>` de cada um).

### Q.2 no `TODO.md`
A linha do **Teste** da Q.2 (a lista de cada fase no histórico) ganha a F5 e a F3, que o fecho da Etapa 4 registrou (registro `2026-11-15-35`, "Segurança da F3", `166465f`) e não marcou ali; a do `cargo deny` no fecho de cada etapa ganha a Etapa 4 (o `verificar.ps1` do mesmo registro) e a Etapa 5 (o deste).

## Como foi verificado
- **O teste novo:** `cargo test -p conversa --test registro_dos_toasts`: 1 passou (7,5 s).
- **Provocações: 10 de 10 pegas**, todas pela asserção do registro (o `provocar-varios.ps1`, com os `.rs` tocados antes e o arquivo devolvido no fim). Cada uma põe no registro um pedaço que não pode ir, num ponto por onde o teste passa:

| # | A troca | Onde |
|---|---|---|
| 1 | o corpo do toast no "o toast apareceu" (a tela) | `telas/toasts/ligacao.rs` |
| 2 | o título (o nome de quem mandou) no "toast de mensagem" (o núcleo) | `conversa-dados/src/toasts.rs` |
| 3 | o corpo no "o não perturbe cala o toast" (só o caminho calado) | `telas/toasts/mod.rs` |
| 4 | o texto do "Responder" no "a resposta do toast foi para a fila de envio" | `conversa-dados/src/toasts.rs` |
| 5 | o corpo da resposta a uma postagem no "resposta de postagem" (o `debug`) | `conversa-dados/src/toasts.rs` |
| 6 | o título no serviço do app, antes do `ToastsDoSistema` | `telas/toasts/servico.rs` |
| 7 | a prévia do WS 2 no resumo do evento (o "recebido: …" do socket) | `conversa-rede/src/tempo_real/evento.rs` |
| 8 | o título do WS 2 (o nome) no mesmo resumo | `conversa-rede/src/tempo_real/evento.rs` |
| 9 | o texto do "Responder" no "na fila: mensagem de texto" | `conversa-dados/src/envio.rs` |
| 10 | o corpo no "o toast não sai agora" (a tela, no caminho calado) | `telas/toasts/ligacao.rs` |

- **O `verificar.ps1`** (`powershell -NoProfile -ExecutionPolicy Bypass -File ferramentas\verificar.ps1`, no target comum, com os `.rs` tocados antes): **"Tudo certo (378 s)"**. O `cargo fmt --check`, o `clippy --workspace --all-targets -D warnings` e a regra de produção limpos; `cargo test --workspace`: **1237 passaram, 0 falharam**, 38 ignorados (as fotos e os do servidor de verdade), em 155 binários; `cargo deny check`: *advisories*, *bans*, *licenses* e *sources* ok. O disco ficou em 13 GB livres.
- Nenhuma ação real: os toasts são o `ToastsDoSistema` falso, o servidor e o socket são os falsos, o teste não liga o som, e nada escreve no registro do Windows.

## Decisões
- **O "Responder" com o texto do núcleo entra no teste**, mesmo sem uso no app até a IR-19: é o único caminho do toast que leva o texto da pessoa, e ele já está pronto (5.4).
- **O MSG-04 ✅:** a célula só esperava o toast fechar ao zerar, e a 5.5 fez, com teste.
- **A linha da entrega da F5 vai marcada**, como a da F3 (registro `2026-11-15-35`): a evidência de cada parte e o `verificar.ps1` limpo têm o ✔, e o 👤 e o ⛔ ficam ditos nela.

## Pendências / próximos passos
- **👤 com o responsável:** os da entrega (acima), a acessibilidade com o Narrador (Q.3) e as decisões da junção da rodada 4 (a linha 👤 da 5.11, registro `2026-11-15-39`).
- **⛔ as IR da 5.1** (IR-19, IR-20, IR-21, IR-17) esperam o commit autorizado no Aylis; os contornos estão em uso.
- **Para o quarto agente:** a cobertura (Q.1) e o `verificar.ps1` na `iron` juntada.

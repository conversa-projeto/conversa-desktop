# 2026-11-22 · 66 · Etapa 8.16: a Privacidade

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.16; FC-810 (CFG-09); 2.20 (a permissão `privacidade`); 2.22 (o quadro "Status"); IR-83 (nova)
- **Branch:** `lote/2026-11-22-r7-b` (da `iron`, `c6d325e`; rodada 7, lote B)
- **Commits:** `5e927dc` (o código, salvo no wip da pausa de 2026-11-23), `f0cde1e` (depois da verificação: o registro, o índice e a IR-83 no doc 09) e o seguinte (as marcas do `TODO.md` e este campo)

## Contexto
A aba Conta › Privacidade das Configurações (8.2) tinha só o quadro "Status" da 2.22, com o texto de quando os contatos veem você ativo ou ausente. As três chaves da privacidade da conta faltavam.

- **O web** (`components/ConfiguracaoPrivacidade.vue`): lê o `GET /usuario/privacidade` ao montar; cada chave muda na hora e manda o `PATCH /usuario {id, <a chave>}` só com ela; recusado, a chave volta e o erro aparece; com "Aparecer offline" ligado, as outras duas ficam travadas; sem a permissão `privacidade`, as três travam, com o aviso.
- **O Kotlin** (`feature/config` `PrivacidadeTela.kt`, com o `PrivacidadeViewModel` e o `PrivacidadeViewModelTest.kt`; o `Privacidade` no `core/model` `Presenca.kt`): o mesmo, com o texto do status mais longo ("Valem para todos os seus aparelhos e mudam na hora.").
- **O servidor** confere a permissão `privacidade` por chave do corpo do `PATCH /usuario` (pegadinha 76 do doc 01) e avisa os outros aparelhos da conta. A rota `privacidade` e as chaves do `AlterarUsuarioRequisicao` já existiam no `conversa-rede` (8.7).

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/privacidade.rs`, novo; ≈ K `Privacidade` do `Presenca.kt`): `Privacidade` (as três chaves, com o padrão do servidor: o visto e a conversa à mostra, sem aparecer offline), `OpcaoPrivacidade` (as três, na ordem da tela), o `valor`, o `com` (a mesma com uma chave mudada) e o `pode_mudar` (o `disabled` do web: a permissão, sem um salvar no meio e, aparecendo offline, só o próprio "Aparecer offline").
- **Os dados** (`crates/conversa-dados/src/perfil.rs`, no `PerfilRepositorio`): `privacidade()` (o `GET /usuario/privacidade`; o que falta vem com o padrão do servidor, pelo DTO) e `alterar_privacidade(opcao, valor)` (o `PATCH /usuario {id, <a chave>}` só com ela). No registro, só a chave e o valor (nada da conta).
- **A tela** (`app/rust/src/telas/configuracoes/privacidade/mod.rs` e `ligacao.rs`, novos):
  - o `PrivacidadeViewModel` (≈ K `PrivacidadeViewModel`): "Carregando..." até a resposta; o toque muda a chave na hora (otimista), trava as três até a resposta e, recusado, volta a de antes com o erro do servidor (ou o padrão do web, "Erro ao salvar a privacidade"); a leitura que falha mostra o erro (ou "Erro ao carregar a privacidade");
  - **lida a cada vez que a aba aparece**, como o `onMounted` do web: o ViewModel nasce com a aba e cai quando ela sai (a outra aba, a outra seção da barra, o fim da sessão), e a volta lê de novo o que outro aparelho mudou;
  - as chaves seguem o jeito das Configurações: o `Data` guarda o valor que a tela pôs nelas (`nas_chaves`), e o `on_change` que volta do `set_checked` pelo código (o Aylis faz como a VCL) não vai ao servidor;
  - o toque mostra o estado novo na hora (a chave e as três travadas), sem esperar a ponte; a chave travada que muda mesmo assim (o `click` pelo código passa por cima do `enabled`, como o `Click` da VCL) volta sem mandar nada;
  - a permissão `privacidade` (2.20) do núcleo: sem ela, as três travam, com o aviso do web.
- **O form** (`app/forms/configuracoes/configuracoes.json`, no `pnlStatusPrivacidade`, depois do texto do status): o aviso sem a permissão, o "Carregando...", as três chaves (`Switch`, com o `swtPrivacidade_change`) com a descrição de cada uma embaixo, e o aviso do erro (a cor `erro`). O texto do status ganhou a frase do Kotlin ("Valem para todos os seus aparelhos e mudam na hora."), porque agora as chaves estão embaixo dele.
- **As Configurações** (`app/rust/src/telas/configuracoes/ligacao.rs` e `app/rust/src/forms/configuracoes/configuracoes.rs`): o `mostrar_a_aba` abre a Privacidade quando ela aparece e a fecha nas outras; o `sair_da_secao` a fecha também; o handler `swtPrivacidade_change` acha a opção da chave e passa ao `tocar_na_privacidade`.
- **`app/locales/pt-BR.json`:** os textos do web (as três chaves, as três descrições, o aviso sem a permissão e os dois erros); o texto do status trocado pelo novo.
- **A chave travada apagada (IR-83, nova):** o `Switch` do tema "Windows 11" não tem o estado `disabled`, e as fotos mostraram as chaves travadas iguais às soltas. O contorno é a variante `Switch.chave` no fim do `app/themes/conversa-claro.json` (só o `disabled` com a `opacity` 0.4, o valor dos outros controles do Windows 11), com o `"style": "chave"` nas três chaves e no "Iniciar com o Windows" (5.7, que trava enquanto o Windows confere ou muda o `Run`); o escuro leva o estilo pelo `montar_o_escuro` (IR-82). A IR-83 está no doc 09.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/`.

## Como foi verificado
- **`conversa-modelo` (`privacidade.rs`, 2):** o padrão é o do servidor e o `com` muda só a chave dada; o `pode_mudar`: com a permissão, todas mudam; sem ela, nenhuma; salvando, nenhuma; aparecendo offline, só o próprio "Aparecer offline".
- **`conversa-dados/tests/perfil.rs` (2 novos e o `sem_sessao_nada_sai` com a privacidade):** o `GET /usuario/privacidade` com o visto escondido, a conversa sem valor e o offline nulo vira o visto escondido, a conversa à mostra e sem aparecer offline (o padrão do servidor no que falta); cada toque manda o `PATCH /usuario` só com a chave dele (`{"id":7,"aparecer_offline":true}`, `{"id":7,"mostrar_visto_em":true}`, `{"id":7,"mostrar_na_conversa":false}`), e nada fica na sessão; o 403 volta com o texto do servidor; sem a sessão, nada sai.
- **`app/rust/tests/privacidade.rs` (novo, 4 sem janela e as fotos):** com o banco em memória, o socket falso e um servidor falso que guarda a privacidade como o banco do servidor (nenhuma conta de verdade muda):
  - `le_as_chaves_e_muda_so_a_tocada_e_o_offline_trava_as_outras`: o texto do status novo; o "Carregando..." até a resposta lenta; as chaves da *fixture*, soltas, e pôr o valor nelas pelo código não manda nada; o "Mostrar o visto por último" manda só ele; o "Aparecer offline" vale na hora e trava as três enquanto o pedido vai, e depois as outras duas ficam travadas; desligado, soltam; nada vai de novo com a resposta;
  - `o_servidor_que_recusa_volta_a_chave_e_mostra_o_erro`: o 403 volta a chave, mostra o erro do servidor como veio e solta as chaves; a volta não manda nada; o próximo toque aceito tira o erro;
  - `sem_a_permissao_as_chaves_travam_com_o_aviso_do_web`: o aviso do web, as três travadas e apagadas (a variante `chave` nas quatro chaves das Configurações e a `opacity` menor que 1 da travada; IR-83); o clique pelo código, que passa por cima do `enabled`, volta a chave sem mandar nada;
  - `sair_da_aba_ou_da_secao_e_voltar_le_de_novo`: o outro aparelho muda o visto, e a volta à aba mostra o de agora (a segunda leitura); a seção que sai (o Chat da barra) e volta (o Ctrl+,) lê de novo (a terceira);
  - `fotos_da_privacidade` (ignorado; roda com `--ignored`).
- **A primeira volta do teste da tela** achou duas coisas, corrigidas: as chaves só travavam quando a ponte trazia o estado (o toque agora mostra o estado novo na hora), e o clique pelo código numa chave travada ia ao ViewModel (agora volta, sem mandar nada).
- **`app/rust/tests/configuracoes.rs` e `textos_e_cores.rs`:** passam com a aba e os textos novos (o texto do status antigo saiu do catálogo, e o novo o contém).
- **Provocações: 15, e 15 pegas** (cada arquivo restaurado e o hash conferido): o "Aparecer offline" que não trava as outras duas (pego no modelo); o "Mostrar o visto" que vai como a conversa e a leitura que ignora o visto do servidor (pegas nos dados); a recusa que não volta a chave; o pedido indo sem travar as chaves; a leitura que não chega às chaves; o valor posto pela tela que não fica no `Data` (os toques não vão); o aviso sem a permissão escondido; a chave solta sem o `pode_mudar`; o erro escondido; o "Carregando..." escondido; a chave travada que muda pelo código e vai ao servidor; a aba que sai sem largar a Privacidade e a seção que sai sem largá-la (a volta não lê de novo); o handler das chaves que não chega à tela. Rodadas em três levas (`-So`), cada uma esperada até o fim antes da outra; nenhuma troca vazia nem com aspas.
- **Fotos** (`target/fotos`, olhadas): `privacidade.png` (as três chaves da *fixture*, com a descrição de cada uma embaixo e o texto novo do status), `privacidade-offline.png` (o "Aparecer offline" ligado e as outras duas apagadas), `privacidade-recusada.png` (a chave de volta e o erro do servidor em vermelho) e `privacidade-sem-permissao.png` (o aviso do web e as três apagadas). A primeira volta das fotos mostrou as chaves travadas iguais às soltas: é a IR-83 (o `Switch` do Windows 11 sem o `disabled`), contornada com a variante `Switch.chave` do tema do app.
- **A bateria do bloco** (com o Perfil e o Tema, na mesma árvore): `cargo test -p conversa` inteiro com 530 passaram, 0 falharam e 48 ignorados (as fotos e os que pedem `--ignored`), com os doctests; os crates (`conversa-modelo`, `conversa-dados`, `conversa-sistema`, `conversa-testes`) com 621 passaram, 0 falharam e 1 ignorado; `clippy` nos dois modos limpo no `conversa`, no `conversa-modelo` e no `conversa-dados`; `cargo fmt --check` sem diferença.

## Decisões
- **O `PATCH` só com a chave tocada**, como o web e o Kotlin (e a pegadinha 76): o servidor confere a permissão de cada chave do corpo.
- **Otimista, com a volta na recusa**, como o web: a chave muda na hora; as três travam enquanto o pedido vai, para dois toques não se cruzarem.
- **O ViewModel cai com a aba**, como o Perfil: a volta lê de novo (outro aparelho pode ter mudado), e nada fica ouvindo com a aba escondida.
- **A IR-83 contornada no tema do app**, e não com um `paint` próprio nem com a cor posta pelo código: a variante é só o estado que falta no Aylis, e sai quando ele tiver.
- **O texto do status do Kotlin**, mais longo que o do web: com as chaves embaixo, a frase diz que elas valem para todos os aparelhos e na hora.

## Pendências / próximos passos
- **👤 (fica para o responsável), com o servidor de desenvolvimento e duas contas de teste:** com "Aparecer offline" ligado no desktop, o web vê o desktop offline. O caminho está testado com os *fakes* (o `PATCH /usuario {id, aparecer_offline: true}` e a volta da chave na recusa).

## App legado (remendos opcionais)
_(nada)_

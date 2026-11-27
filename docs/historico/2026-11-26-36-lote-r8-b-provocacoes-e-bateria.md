# 2026-11-26 · 36 · Lote B da rodada 8: as provocações, as fotos e a bateria

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** documentação | correção
- **Itens:** TODO 8.20, 8.9, 6.14
- **Branch:** `lote/2026-11-26-r8-b`
- **Commits:** `86b9f73` (registro `-33`), `5942bfd` (`-34`), `55d36b4` (`-35`); este registro e as marcas do `TODO.md` no commit seguinte

## Contexto
O fecho do lote B da rodada 8 (8.20 e 8.9): as provocações dos testes novos, as fotos da tela sem janela e a bateria inteira.

## O que foi feito
- `TODO.md`: a segunda linha da 8.9 (o aviso no uso, `55d36b4`) e a linha **Teste:** dela, que fica `[ ]` (o microfone bloqueado de verdade é do responsável).
- Os hashes nos registros `2026-11-26-33` a `-35`.
- `app/locales/pt-BR.json`: os três exemplos do ramal que faltavam no catálogo (a falha da bateria, abaixo).

## Como foi verificado
- **Provocações (10, todas pegas)**: cada uma quebra o código, o teste falha, e o arquivo volta da cópia com a data atualizada (a armadilha do `CLAUDE.md`):
  1. a etiqueta "Comunicação" antes da "Padrão" (`conversa_modelo::perifericos`): `a_lista_marca_os_papeis_do_windows_com_a_etiqueta_do_web`;
  2. a cascata com a chave dos apps antes da do computador: `a_primeira_chave_negada_de_cima_para_baixo_bloqueia`;
  3. o `para_abrir` abrindo o escolhido mesmo desligado: `o_escolhido_que_sumiu_abre_o_padrao_sem_perder_a_escolha`;
  4. o repositório sem gravar nas preferências: `a_escolha_vale_na_hora_e_volta_na_proxima_abertura`;
  5. o `MicrofoneEscolhido` sem cair no padrão quando o escolhido recusa: `o_microfone_escolhido_grava_e_o_que_sumiu_ou_recusa_da_lugar_ao_padrao`;
  6. o leitor sem a chave dos apps da área de trabalho: `sem_as_chaves_tudo_pode_e_cada_chave_negada_bloqueia_o_aparelho_dela`;
  7. o "Gravar áudio" sem perguntar à permissão: `com_o_microfone_bloqueado_no_windows_gravar_avisa_e_abre_a_pagina_certa`;
  8. o "Abrir no Windows" da câmera abrindo a página das notificações: `as_permissoes_mostram_o_estado_e_cada_botao_abre_a_pagina_do_windows`;
  9. o clique que escolhe sem refazer a lista: `escolher_o_microfone_guarda_vale_na_gravacao_e_o_desligado_vai_no_padrao`;
  10. a janela focada sem ler as permissões de novo: `com_o_microfone_bloqueado_no_windows_gravar_avisa_e_abre_a_pagina_certa` (a primeira versão do teste lia só ao fechar o aviso, antes de a pessoa mudar o Windows: o foco da janela entrou por causa dela).
- Na rodada das provocações, o teste do repositório falhou uma vez sem provocação ("a última ganha"): duas gravações ao mesmo tempo. A trava entrou no `PerifericosRepositorio` (registro `-33`), e o teste passou 25 vezes seguidas.
- **Fotos** (`--ignored`, `CONVERSA_FOTOS=target\fotos-r8-b`): `dispositivos-sessao.png` (a Sessão atual e a lista com o "Fone USB" escolhido) e `dispositivos-permissoes.png` (o microfone negado nos apps da área de trabalho, a câmera concedida, as notificações desligadas para o app).
- **Antes de cada commit**: `cargo clippy --workspace --all-targets -- -D warnings`, o *clippy* de produção (`unwrap`/`expect`/`panic`/`todo`/`unimplemented`) e `cargo fmt --check`, limpos.
- **A bateria** (`cargo test --workspace --no-fail-fast`, no `55d36b4`, com o `CARGO_TARGET_DIR` da worktree): 235 binários, **2024 passaram, 1 falhou, 74 ignorados** (as fotos e os de rede de verdade). A falha é de antes deste lote: `textos_e_cores::todo_texto_da_interface_esta_no_catalogo` acusa os três exemplos do ramal no `acessos.json` (os `placeholder` "wss://voip.empresa.com:8089/ws", "voip.empresa.com" e "turns:voip.empresa.com:443", da junção da w18, `9f5fee1`), que não estavam no catálogo. Os três entraram no `app/locales/pt-BR.json` neste commit, e o teste passa (3 de 3); a bateria não foi rodada de novo inteira (só o catálogo mudou).

## Pendências / próximos passos
- ⚠️ 👤 8.20: escolher outro microfone e ouvir a gravação e a chamada.
- 👤 8.9: com o microfone bloqueado no Windows, gravar mostra o aviso e o botão abre a página certa.
- 6.14: a escolha na chamada com a mídia real (lote A).

# 2026-11-28 · 12 · A reação vista na tela conclui a atividade

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** TODO 8.4, ATV-05, FC-800 (o chat da 3.10)
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
A atividade de reação fica pendente até a pessoa ver a própria mensagem reagida na tela (W
`useScrollManager.ts`, `validarMensagensCompletamenteVisiveis`, o `reacoesVistas`; `CLAUDE.md` do
web, "Atividades"). O núcleo já tinha o `AtividadesRepositorio::concluir_reacoes_vistas` (registro
`2026-11-24-82`, `7b04bd3`): uma vez por quantidade de reações, a que falhou de novo, em pedaços de
200. Faltava o chat avisar.

## O que foi feito
- `app/rust/src/telas/chat/mod.rs`: as regras `algo_a_mostra` (algum pedaço da linha na lista; W
  `box.bottom > limite.top && box.top < limite.bottom`), `reacoes_de_outros` (W `deOutros`: a soma
  das quantidades sem a minha) e `reacao_a_avisar` (a minha, já no servidor, com reação de outros:
  o id e a quantidade); o `ChatViewModel::avisar_reacoes_vistas`, que manda ao repositório das
  atividades fora da thread da tela. Testes das três regras.
- `app/rust/src/telas/chat/ligacao.rs`: o `marcar_as_vistas` (a olhada da 3.10) junta as minhas à
  mostra com reação de outros e avisa, na mesma condição da leitura: `telas::olhando_para` (a
  janela com o foco, não minimizada, o chat à mostra) e a lista já posicionada.
- Como o web:
  - **quando:** a cada olhada (linha nova à vista, a roda, a lista que chegou ou mudou, a janela
    que voltou), com qualquer pedaço da linha à mostra (a leitura pede o fim à mostra; a reação
    não, como no web);
  - **quantas vezes:** uma por mensagem e quantidade de reações de outros (a chave
    `id:deOutros` do web; no desktop, o conjunto do repositório); uma reação nova avisa de novo;
    a que falhou volta a ir;
  - **só com a janela focada:** o `document.hasFocus()` do web é o `olhando_para`.
- `app/rust/tests/reacoes_vistas_no_chat.rs`: teste sem janela com o servidor e o socket falsos,
  conferindo o corpo do `POST /atividades/reacoes-vistas` (`{"mensagens":[…]}`, só essa chave).

## Como foi verificado
- `cargo build -p conversa` (target próprio `%USERPROFILE%\.aylis\target-atividade`) passa.
- `app/rust/tests/reacoes_vistas_no_chat.rs` (1 teste, sem janela, o servidor e o socket falsos):
  sem o foco nada vai; com o foco vai `{"mensagens":[40]}` (só a minha com reação de outros, não a
  minha sem reação, nem a com só a minha reação, nem a do Bruno); a mesma não vai de novo; uma
  reação nova sem o foco espera e vai com o foco; a 20, cortada embaixo, vai.
- Os da área: `vistas_no_chat` (2), `atividades` (5), `reacoes_no_chat`, `postagem_no_chat`,
  `ultimas_no_chat`, os 134 do `telas::chat` (com os 2 novos das regras) e o
  `conversa-dados --test atividades` (5): todos passam.
- **Provocações:**
  1. sem o `olhando_para` no `marcar_as_vistas`: falha com "sem o foco, nada vai" (`[[40]]`);
  2. a reação exigindo o fim à mostra (como a leitura): falha no "a 20 vai";
  3. o `reacao_a_avisar` aceitando zero reações de outros: o teste **passa**, porque o
     repositório também filtra (`reacoes > 0`); fica a cargo do teste de unidade
     `so_a_minha_no_servidor_com_reacao_de_outros_avisa`. Desfeitas pelo editor (o arquivo com a
     data nova) e o teste de novo verde.
- `cargo fmt --check` sem diferença nos arquivos desta mudança. O *clippy* não foi rodado.

## Decisões
- A conta "uma vez" fica no repositório (já testada no `conversa-dados`); o chat manda o que viu a
  cada olhada, e o repositório filtra antes de ir à rede.

## Pendências / próximos passos
- 👤 com o web e o servidor de desenvolvimento: reagir pelo web a uma mensagem da Ana, ver a
  atividade pendente no desktop e abrir a conversa com a mensagem à mostra: a atividade perde a
  marca (o WS 61 relê a lista).

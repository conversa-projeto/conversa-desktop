# 2026-11-13 · 02 · Etapa 2.14: as provocações do painel do grupo

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** teste
- **Itens:** FC-212; TODO 2.14 (a linha **Teste:**); CON-08
- **Branch:** `iron`
- **Commits:** `7e3877e`; a marca do TODO no commit seguinte

## Contexto
O commit da 2.14 (`ef4577b`, registro `2026-11-11-08`) foi de uma pausa: as provocações e o `ferramentas\verificar.ps1` ficaram para a volta. Ao voltar, o app não compilava (o Iron tinha virado o Aylis), e a migração veio antes (registro `2026-11-13-01`, `0a2a3d7`), com o `verificar.ps1` limpo (570 testes). Faltavam as provocações.

## O que foi feito
- **As 29 provocações** do `provocar214.js` (no rascunho da sessão), depois da migração: cada uma troca um trecho do código, roda os testes que deveriam pegá-la e devolve o arquivo (conferido pelo hash, com a data nova).
- **Uma provocação acertada:** o "painel do grupo que saiu fica" usava o `ComponentId.0`, que o Aylis não mostra mais. Ela passou a `std::hint::black_box(false) && aberto(ui)`.
- **O script tenta de novo no `LNK1104`:** o executável do teste, preso logo depois da rodada anterior (o antivírus olhando), fazia o link falhar. Duas provocações tinham "falhado" assim, sem rodar teste nenhum. O script espera 10 s e tenta até 4 vezes.
- **O teste novo do "refazer os participantes"** (`app/rust/tests/dados_do_grupo.rs`, no `adicionar_pessoas_...`): o Davi sai e a Eva entra pelo outro lado, e o WS 40 traz os mesmos 5. Antes, tirar o `VirtualList::refresh` dos participantes não quebrava nada: todos os casos mudavam a quantidade, e a lista já se refazia por ela.
- **Uma provocação nova, combinada:** sem o `fechar` do fim da sessão **e** sem o `Sumiu`. A do `fechar` sozinho não é pega, e é esperado: no fim da sessão a lista das conversas esvazia, e o `Sumiu` do grupo também fecha o painel. O `fechar` do `fechar_a_lista` fica como garantia (o painel não depende de o núcleo limpar a lista antes).

## Como foi verificado
- **30 provocações**, 29 pegas:
  - o modelo (2), a rede (1) e o núcleo (4);
  - o ViewModel (10);
  - a ligação (9, com o "refazer os participantes" pego pelo teste novo);
  - o form (1) e o menu da conversa (1);
  - a combinada do fim da sessão, pega pelo `o_grupo_que_sai_da_lista_...` e pelo `a_primeira_carga_que_falha_...`.
- **A que não é pega:** o `fechar` do fim da sessão sozinho, coberto pelo `Sumiu` (ver acima).
- `cargo test -p conversa --test dados_do_grupo`: os 5 passam.
- `rustfmt --check` no teste e `cargo clippy -p conversa --test dados_do_grupo -- -D warnings`: nada.
- O `verificar.ps1` já tinha passado depois da migração (registro `2026-11-13-01`), com o código da 2.14. Depois daqui só o teste mudou.

## Decisões
- **O `fechar` do fim da sessão fica,** mesmo sem um teste que o pegue sozinho: o painel não pode ficar com os dados da conta anterior se a lista não esvaziar (o núcleo sem o banco, por exemplo).

## Pendências / próximos passos
- A 2.15 (a presença): a bolinha nos participantes, que fecha a outra linha da 2.14.
- 👤 Os testes à mão com o web (a linha da 2.14).

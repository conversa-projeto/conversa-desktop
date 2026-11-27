# 2026-11-26 · 52 · Lote C da rodada 9: as provocações, as fotos e a bateria

- **Fluxo:** Extras e distribuição (etapa 9); cita Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** documentação
- **Itens:** TODO 8.14 (FC-807), 9.10 (FC-908, DSK-28)
- **Branch:** `lote/2026-11-26-r9-c`
- **Commits:** `5ed13bf` (8.14, registro `2026-11-26-50`), `2a23d25` (9.10, registro `2026-11-26-51`); este fecho

## Contexto
O fecho do lote: o que cada teste novo de regra pega (a provocação), as fotos sem janela e a bateria inteira. Preenche os hashes dos registros `-50` e `-51` e do `TODO.md`.

## Provocações (8, todas pegas)
Cada uma num arquivo só, desfeita da cópia no scratchpad, com a data atualizada e conferida com o `cmp`.
1. `MidiaWebRtc::aplicar_config` sem levar os limites ao envio → falham `a_qualidade_nova_vale_na_hora_no_envio_e_o_estereo_na_proxima_oferta` (`conversa-webrtc`) e `a_midia_segue_a_qualidade_escolhida_tambem_durante_a_chamada` (`conversa-chamada`).
2. `ConfigChamada::de_texto` esquecendo a `tela=` → falha `vai_e_volta_pelo_texto`.
3. O repositório avisando e gravando a mesma configuração → falha `a_qualidade_vale_na_hora_avisa_quem_assina_e_volta_na_proxima_abertura` (o "nem avisa").
4. A aba Qualidade sem pintar a escolha → falham os dois testes de `app/rust/tests/qualidade_das_chamadas.rs`.
5. O `abrir_de_novo` sem pedir a "Nova conversa" → falha `a_nova_conversa_com_o_app_aberto_traz_a_janela_com_o_pesquisar`.
6. O `main` sem sair no `--sair` → `o_sair_da_jump_list_sem_o_app_aberto_nao_abre_nada` falha (o executável abre o app e o teste o derruba no prazo de 30 s).
7. O `ArgumentosDoApp` sem reconhecer o `--sair` → falham os dois testes novos do `argumentos.rs`.
8. A ponte da janela principal sem o `jump_list::ao_carregar` → falha `a_nova_conversa_antes_da_lista_espera_ela_chegar`.

## Fotos
- `target/fotos-r9-c/qualidade-padrao.png` e `qualidade-musica.png` (`cargo test -p conversa --test qualidade_das_chamadas fotos -- --ignored`, com o `CONVERSA_FOTOS`). A Jump List não tem foto: é do Windows.

## Bateria
- `cargo test --workspace --no-fail-fast` depois do `2a23d25`: **2099 passaram, 5 falharam, 76 ignorados**.
- As 5 que falharam, de novo sozinhas:
  - `rascunho.rs` (`a_troca_de_conversa_na_espera_grava_o_rascunho`, `trocar_de_conversa_e_voltar_mantem_o_rascunho_e_o_envio_o_apaga`) e `conversa-dados/tests/conversas.rs` (`sair_da_conta_esvazia_a_lista_e_a_proxima_sessao_comeca_carregando`): os instáveis conhecidos de tempo; sozinhos, passaram duas vezes.
  - `instancia_unica.rs` (`abrir_duas_vezes_repassa_a_primeira_e_sai_sem_montar_o_nucleo` e o novo `o_sair_da_jump_list_sem_o_app_aberto_nao_abre_nada`): os dois abrem o executável de verdade e cobram menos de 5 s. Com a máquina carregada (os outros lotes compilando ao mesmo tempo) o processo levou 5,15 a 5,32 s. Em série (`--test-threads=1`), o novo passou três vezes de três; o antigo (o repasse, que roda **antes** do código novo no `main`) falhou nas três com 5,2 a 5,3 s, e passou nas rodadas anteriores desta sessão com a máquina mais calma. Fica anotado como instável de tempo da máquina, não da mudança; a conferir no agente do build da junção.
- `cargo fmt --check`, os dois `clippy` e o `cargo deny check` limpos antes de cada commit. O `Cargo.lock` não mudou (sem `avisos-de-terceiros`).

## Pendências
- 👤 Clicar na Jump List de verdade (9.10) e ouvir a diferença de qualidade numa chamada real (8.14).
- O `instancia_unica.rs` na junção, com a máquina calma.

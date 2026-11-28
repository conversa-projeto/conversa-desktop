# 2026-11-28 · 13 · A chave do modo conexão lenta nas Configurações

- **Fluxo:** Anexos e mídia (etapa 4); toca as Configurações (etapa 8)
- **Tipo:** código
- **Itens:** MSG-18, TODO 4.22 (a linha da chave nas Configurações), FC-414, FC-804
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O "baixar mídia só ao clicar" (4.22) estava pronto no núcleo desde o `9efb8eb` (a preferência `midia_so_ao_clicar` do `PreferenciasStore` e o `Nucleo::definir_midia_so_ao_clicar`), mas só dava para ligar pelo `preferencias.json`: faltava a chave nas Configurações (pedido MSG-18 da rodada de 2026-11-28).

**O web não tem essa chave.** O "modo conexão lenta" do web é automático: o `useConexao.ts` lê o `navigator.connection.effectiveType` (lenta só com `slow-2g`/`2g`) e o `MessageContent.vue` (`deveBloquear`/`liberar`) segura a imagem e o vídeo; nenhuma aba do `ProfileSettingsModal.vue` tem a opção, e o Kotlin também decide sozinho (`rede/EconomiaDados.kt`). O doc 03 §7.10 já dizia que no desktop a regra vira opção manual. Por isso não há aba do web que corresponda nem texto do web para a chave.

## O que foi feito
- `app/forms/configuracoes/configuracoes.json`: no quadro "Dados deste computador" da aba Servidor (o do "Limpar cache", que fala dos anexos baixados neste computador), a chave `swtMidiaSoAoClicar` ("Baixar imagens e vídeos só ao clicar", estilo `chave`) e o texto `lblMidiaSoAoClicar` embaixo, com os rótulos que a bolha mostra ("Clique para abrir"/"Clique para carregar", os do web com "Clique" no lugar de "Toque", §7.10).
- `app/locales/pt-BR.json`: os dois textos novos.
- `app/rust/src/telas/configuracoes/ligacao.rs`: a aba Servidor, ao aparecer, põe na chave o `Nucleo::midia_so_ao_clicar` (`mostrar_a_midia_so_ao_clicar`); o `tocar_na_midia_so_ao_clicar` passa a troca ao `Nucleo::definir_midia_so_ao_clicar` (vale na hora no chat; o núcleo grava nas preferências fora da thread da tela). O `on_change` que o `set_checked` devolve com o mesmo valor não chega ao núcleo.
- `app/rust/src/forms/configuracoes/configuracoes.rs`: o handler `swtMidiaSoAoClicar_change`.
- Os gerados (`aylis-tool generate`, `cargo fmt -p conversa`): `app/code-sync.json` e `app/rust/generated/`.
- `app/rust/tests/midia_so_ao_clicar.rs`: o teste `a_chave_das_configuracoes_liga_a_midia_so_ao_clicar_e_fica_gravada`.

## Como foi verificado
- O teste novo, sem janela, com o núcleo começando desligado: Ctrl+, › Servidor; a chave à mostra com o texto e desligada; o clique liga no núcleo e o `preferencias.json` passa a ter `midia_so_ao_clicar: true`; no chat, a imagem sozinha mostra "Clique para abrir" e nada baixa; outro núcleo aberto com o mesmo arquivo começa ligado (a próxima abertura); a aba, aberta de novo, mostra a chave ligada, e o clique desliga no núcleo e no arquivo.
- No target próprio (`target-lenta`): `cargo build -p conversa` passa; `cargo test -p conversa --test midia_so_ao_clicar` (4 de 4, a foto `--ignored` de fora), `--test configuracoes` (13 de 13) e `--test dados_do_grupo` (4 de 4); `cargo test -p conversa-dados --test midia_so_ao_clicar` (2 de 2); `cargo clippy -p conversa --all-targets -- -D warnings` e `cargo fmt -p conversa --check` (ver abaixo).
- **Provocações (2 de 2 pegas):** (1) o `tocar_na_midia_so_ao_clicar` sem chamar o `definir_midia_so_ao_clicar`: o teste cai em "a chave liga no núcleo"; (2) a aba pondo sempre `false` na chave: cai em "ligada, como o núcleo". Desfeitas pelo editor (a data do fonte nova) e o teste passou de novo.

## Decisões
- **A aba:** Servidor › "Dados deste computador", ao lado do "Limpar cache". Sem a chave no web, nenhuma aba de lá corresponde. A preferência é deste computador e trata dos anexos baixados, como o cache. A outra candidata era Chamadas e dispositivos › Sessão e periféricos (no web, a detecção vem do aparelho), mas ali só ficam a sessão e os periféricos das chamadas.
- **O texto:** o web não tem o texto da chave. O rótulo diz o que a chave faz, e a explicação usa o nome do recurso ("Modo conexão lenta", doc 03 MSG-18) e os rótulos da bolha.

## Pendências / próximos passos
- Detectar a rede tarifada do Windows (opcional, §7.10) continua sem fazer.
- 👤 Conferir na janela de verdade: Configurações › Servidor, ligar a chave, abrir uma conversa com imagem recebida e ver o "Clique para abrir"; fechar e abrir o app e ver a chave ligada.

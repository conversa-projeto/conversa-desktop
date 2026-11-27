# 2026-11-26 · 33 · Os periféricos escolhidos e as permissões do Windows no núcleo

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** TODO 8.20 (FC-818, CFG-03, DSK-30), 8.9 (FC-806, CFG-04, NOT-06), 6.14 (FC-713, a escolha lembrada); IR-128, IR-129
- **Branch:** `lote/2026-11-26-r8-b` (lote B da rodada 8, saída da `iron` em `3b9428c`)
- **Commits:** (preencher)

## Contexto
A 8.20 pede a lista de microfones, saídas e câmeras com as etiquetas "Padrão" e "Comunicação" do web e a **escolha lembrada** (o web só lista), aplicada na gravação e deixada pronta para a chamada; a 8.9 pede o estado das permissões do Windows. Este registro é a parte dos crates (sem tela): o modelo, as preferências, o repositório, a abertura do microfone escolhido e a leitura do Windows. A tela é o `2026-11-26-34`; o aviso no uso, o `2026-11-26-35`.

O que o Aylis 0.12 já lista (conferido antes de ir ao Windows): `aylis_media::capture::input_devices()` (só os nomes, com o *loopback* das saídas junto), `aylis_media::output_devices()` (com a padrão pelo `is_default`) e `aylis_media::cameras()` (o identificador e o nome). Faltam o microfone padrão e os de comunicação (IR-128) e o estado de permissão (IR-129).

## O que foi feito
- `crates/conversa-modelo/src/perifericos.rs` (novo): `TipoDePeriferico`, `Periferico` com a `Etiqueta` do web (a "Padrão" vence a "Comunicação"), `PapeisDoWindows`, `montar_a_lista` (sem nome repetido nem vazio; a primeira câmera é a padrão; sem o papel do Windows, a saída padrão do Aylis), `PerifericosEscolhidos` (o nome do microfone e da saída, o identificador da câmera; `None` é o padrão) com o `para_abrir` (o escolhido desligado abre o padrão **sem perder a escolha**) e as `linhas_da_lista` da tela (título, "Padrão do Windows", os periféricos, o "Nenhum" e o escolhido ausente).
- `crates/conversa-modelo/src/permissoes_do_windows.rs` (novo): a cascata das três chaves do `ConsentStore` (o computador, os apps, os apps da área de trabalho: a primeira `Deny` bloqueia; a que falta, não), o `AcessoAsNotificacoes`, o `bloqueio` de cada `Uso` (gravar, fotografar, chamar com áudio ou vídeo, notificar) e as páginas `ms-settings:` (`privacy-microphone`, `privacy-webcam`, `notifications`). Era o "a conferir" da linha da 8.9: o Conversa é app de área de trabalho, e vale a terceira chave depois das outras duas.
- `crates/conversa-sessao/src/preferencias.rs`: `microfone_escolhido` e `camera_escolhida` (novos, com `serde(default)`); a saída é o `saida_dos_sons` que os sons (5.2) já usam; `perifericos()` e `guardar_perifericos()`.
- `crates/conversa-dados/src/perifericos.rs` (novo) e `nucleo.rs`: o `PerifericosRepositorio` no `Nucleo::perifericos()`, como o zoom (vale na hora; o disco fora da thread de quem escolhe, com a escolha de quando grava; o registro só com o tipo), e **uma gravação de cada vez** (uma trava em volta da leitura e da escrita): sem ela, duas escolhas seguidas gravadas ao mesmo tempo podiam deixar a velha por cima (achado na rodada das provocações: o teste `a_escolha_vale_na_hora_e_volta_na_proxima_abertura` falhou uma vez em "a última ganha"; com a trava, 25 seguidas sem falha). É a interface da chamada (6.14): o `conversa-chamada`, que é o dono da mídia, lê o `escolhidos()` e abre o `para_abrir`; o `conversa-webrtc` não precisa saber das preferências (nada nele mudou).
- `crates/conversa-midia/src/gravador.rs` e `gravador_falso.rs`: o *trait* `EntradasDeAudio` (listar e abrir pelo nome; o `MicrofoneDoSistema` o implementa pelo `AudioInput::open(nome)`), o `MicrofoneEscolhido` (a cada trecho, o escolhido ligado; senão, ou se ele recusar, o padrão) e as `EntradasFalsas` dos testes. `src/perifericos.rs` (novo): o que o `aylis-media` lista (`listar_do_sistema`, sem o *loopback*: `sem_loopback`).
- `crates/conversa-sistema/src/perifericos.rs` (novo; o contorno da IR-128): o microfone e a saída padrão (`eConsole`) e de comunicação (`eCommunications`) pelo `IMMDeviceEnumerator`, com o `PKEY_Device_FriendlyName` (o mesmo nome do `cpal` do `aylis-media`: `DEVPKEY_Device_FriendlyName` no `cpal-0.18.2`). Só lê; o COM é iniciado e desfeito na thread que chama. As *features* novas do `windows` no `Cargo.toml`.
- `crates/conversa-sistema/src/permissoes.rs` (novo; o contorno da IR-129): o `LeitorDasPermissoes`, o `PermissoesPeloRegistro` sobre um `RegistroDasPermissoes` (o `RegistroDoWindows` lê o `HKEY_LOCAL_MACHINE` e o `HKEY_CURRENT_USER`, e o `ToastNotifier::Setting` do AppUserModelID), as notificações pelo `ToastEnabled` do Windows, o `Enabled` do app e, sem nada disso, o WinRT (a política da empresa). **Só lê.**
- `crates/conversa-testes/src/permissoes_falsas.rs` (novo): as `PermissoesFalsas` do app nos testes.
- `docs/auditoria-2026-11/09-pendencias-iron.md`: IR-128 e IR-129 (a tabela, a seção e a ordem sugerida).

## Como foi verificado
- `conversa-modelo`: 6 testes novos (a lista com as etiquetas, a saída sem o papel do Windows, o escolhido que sumiu, as linhas, a cascata, o bloqueio de cada uso).
- `conversa-dados/tests/perifericos.rs` (2): a escolha vale na hora, chega ao arquivo (a saída no `saida_dos_sons`, as outras chaves ficam), volta na próxima abertura, a última ganha, o padrão é `null`.
- `conversa-midia`: `o_microfone_escolhido_grava_e_o_que_sumiu_ou_recusa_da_lugar_ao_padrao` e `o_som_das_saidas_nao_e_um_microfone`.
- `conversa-sistema`: as permissões com o registro na memória (2) e as leituras de verdade só lendo (o que não existe é `None`; os papéis não caem).
- Provocações: ver o registro `2026-11-26-36`.

## Decisões
- A saída escolhida é uma só (a dos sons, dos áudios e da chamada), no `saida_dos_sons` que já existia: a pessoa escolhe "onde o Conversa toca".
- O escolhido desligado não é apagado: vale o padrão até ele voltar (o fone Bluetooth que liga e desliga).
- As permissões ficam no `conversa-sistema` (só ele fala com o Windows), e a regra da cascata no `conversa-modelo`.

## Pendências / próximos passos
- A 6.14 liga o `Nucleo::perifericos()` na chamada quando a mídia real existir (lote A: 6.3 a 6.5).
- IR-128 e IR-129 no Aylis (o autor).

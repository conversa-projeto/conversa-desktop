# 2026-11-26 · 50 · A qualidade das chamadas (Chamadas e dispositivos › Qualidade)

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8); toca também Chamadas (etapa 6)
- **Tipo:** código
- **Itens:** TODO 8.14 (FC-807, CFG-06, CHA-20); 6.5 (o `SdpOpus`, a `MidiaWebRtc`)
- **Branch:** `lote/2026-11-26-r9-c`
- **Commits:** (este commit; o hash vai no registro `2026-11-26-52`)

## Contexto
A aba Chamadas e dispositivos › Qualidade estava com o "Em desenvolvimento" desde a 8.2. A mídia real (`MidiaWebRtc`, o Opus de 32/64/128 kbps no `RtpSender` e o estéreo na oferta) já existia atrás da feature `nativa` (registros `2026-11-26-29` a `-32`), com uma `ConfigDaMidia` fixa no `new` e os padrões do Kotlin (do celular). Faltavam o modelo guardado, a tela e a ligação da escolha com a mídia, valendo na hora durante a chamada (o `aplicarConfigAoVivo` do web).

## O que foi feito
- **O modelo** (`crates/conversa-modelo/src/config_chamada.rs`; K `ConfigChamada.kt`, W `useConfigChamada.ts`): `QualidadeAudio` (32/64/128 kbps, o estéreo da "Música"), `ResolucaoVideo` (360p/720p/1080p), `QUADROS_POR_SEGUNDO` (15/24/30), `BandaVideo` (automática/0,5/3 Mbps), `PrioridadeTela` (nitidez até 15 quadros, fluidez até 30) e a `ConfigChamada`, com os padrões do web **no computador** (720p a 24 quadros; o Kotlin usa os do celular). O texto guardado é o do Kotlin (`ruido=1;eco=1;…`) com a `tela=` a mais; o que falta ou não se reconhece fica no padrão. `mudancas_desde` diz o que uma troca pede à chamada em andamento (os limites do envio, o microfone, a câmera, o estéreo na próxima).
- **O `conversa-webrtc`** (`src/config.rs`): a `ConfigDaMidia` passou a ser a `ConfigChamada` do modelo (um `type`; os nomes dos campos são os de antes, a `MotorLiveKit` não mudou). A `MidiaWebRtc` (`src/midia.rs`) guarda a qualidade num `Mutex` e ganhou o `config()` e o `aplicar_config(nova)`: os tetos (o bitrate do Opus, os quadros e a banda) vão na hora ao `aplicar_limites` da publicação no ar, sem refazer a conexão; o estéreo vai na oferta, então na próxima publicação (o web diz o mesmo); o microfone e a câmera abertos ficam (a trilha do ADM da 0.4.0 liga o eco, o ruído e o ganho juntos; a câmera é da 6.18). A *trait* `MidiaChamada` **não mudou**.
- **O repositório** (`crates/conversa-dados/src/qualidade_das_chamadas.rs`, `Nucleo::qualidade_das_chamadas`): lê o `Preferencias::config_chamada` (o campo já existia), vale na hora, avisa quem assina (o `Estado`/`watch`), não grava nem avisa a mesma e grava fora da thread de quem muda (a última ganha, como os periféricos).
- **A ponte com a mídia** (`crates/conversa-chamada/src/webrtc.rs`, `seguir_a_qualidade`): aplica a de agora e cada troca do repositório na `MidiaWebRtc`. O `main.rs` segue com a `MidiaAusente` (registro `2026-11-26-31`: o `+crt-static` do executável ainda não foi decidido); quem trocar a mídia chama isto com o repositório do núcleo.
- **A aba** (`app/forms/configuracoes/configuracoes.json`, o `lytAbaQualidade`, toda no form com o `ScrollBox`): o texto do web ("neste computador" no lugar de "neste navegador") com o "Restaurar padrão"; "Áudio" com as três chaves e as descrições do web e o seletor "Normal/Alta/Música" com a descrição; "Vídeo da câmera" com a resolução, os quadros e o limite de banda ("O Conversa ajusta conforme a conexão." no lugar do "navegador"); "Compartilhamento de tela" com a prioridade. As regras dos seletores em `app/rust/src/telas/configuracoes/qualidade/mod.rs`, a pintura e a escolha no `ligacao.rs`, os handlers `swtQualidade_change`, `segQualidade_change` e `btnRestaurarQualidade_click` em `app/rust/src/forms/configuracoes/configuracoes.rs`; a aba saiu do "Em desenvolvimento" (`Aba::tem_tela`). O `on_change` que volta do `set_checked`/`set_item_index` monta a mesma configuração, e o repositório não grava a mesma. Os textos em `app/locales/pt-BR.json` (34 novos).
- `aylis-tool generate` (o `code-sync.json` e o `generated/`); os `icons/*.txt` que o gerador mexeu voltaram ao da `iron` (não são deste assunto).

## Como foi verificado
- `conversa-modelo` (`config_chamada::testes`, 5): os padrões, as tabelas do web, o vai e volta pelo texto, o que fica no padrão (inclusive o texto do Kotlin sem a `tela=`) e as mudanças que cada troca pede.
- `conversa-webrtc` (`tests/midia.rs`, `a_qualidade_nova_vale_na_hora_no_envio_e_o_estereo_na_proxima_oferta`): com o motor falso, "Alta" chega a 64 kbps na **mesma** publicação; "Música" a 128 kbps, e a oferta seguinte sai com `estereo: true` (o `com_opus_estereo` do `sdp.rs`, já testado com o SDP do `SdpOpusTest.kt`). **O bitrate não vai no SDP** (nem no web): vai no `RtpSender` (`aplicar_limites`); o que vai no SDP é o estéreo, e é isso que o teste do SDP confere.
- `conversa-chamada` (`tests/midia_webrtc.rs`, `a_midia_segue_a_qualidade_escolhida_tambem_durante_a_chamada`): o `seguir_a_qualidade` leva a escolhida antes da publicação e a troca no meio da chamada (32 kbps e 0,5 Mbps na hora).
- `conversa-dados` (`tests/qualidade_das_chamadas.rs`, 2): vale na hora, avisa quem assina, grava no texto do Kotlin, volta na próxima abertura, o "Restaurar padrão", o texto de outra versão e sem preferências.
- App (`app/rust/tests/qualidade_das_chamadas.rs`, 2 sem janela): a aba com o padrão e as descrições; cada seletor (pelo teclado) e a chave trocam na hora, a descrição acompanha, a escolha vai ao arquivo e a aba mostra a guardada ao voltar; o "Restaurar padrão"; a guardada aparece na próxima abertura. `tests/configuracoes.rs` mostra a aba (não mais o "Em desenvolvimento"); `textos_e_cores.rs` limpo.
- Fotos (`fotos_da_qualidade`, `--ignored`): `target/fotos-r9-c/qualidade-padrao.png` e `qualidade-musica.png`.
- Provocações (4, todas pegas): o `aplicar_config` sem levar os limites ao envio (falham o teste da mídia e o da ponte); o texto esquecendo a `tela=` (falha o vai e volta); o repositório avisando e gravando a mesma (falha o "nem avisa"); a aba sem pintar a escolha (falham os dois testes da tela). Cada arquivo voltou da cópia, com a data atualizada.
- `cargo fmt --check`, os dois `clippy` e o `cargo deny check` limpos. A feature `nativa` não foi compilada aqui (os campos que a `MotorLiveKit` lê não mudaram de nome nem de tipo).

## Decisões
- Os padrões do computador são os do web no desktop (720p a 24), e não os do Kotlin (celular), como o próprio web decide pelo aparelho.
- A `ConfigDaMidia` virou um apelido da `ConfigChamada`: um tipo só, sem conversão entre o modelo e a mídia, e o código da `nativa` igual.
- A prioridade da tela está no modelo, na aba e nos limites (a troca pede `aplicar_limites`), mas a `MotorLiveKit` só usa os quadros da câmera: o compartilhamento de tela ainda não existe no desktop (Etapa 6); quando vier, o `aplicar_limites` escolhe os 15/30 quadros pela prioridade, como o `aplicarParametrosEnvio` do web.
- O tratamento do microfone (o eco, o ruído, o ganho) fica guardado e vai ao `abrir_microfone`, mas a trilha do ADM da libwebrtc 0.4.0 não os separa (registro `2026-11-26-31`); reabrir o microfone no meio da chamada fica para quando separar.

## Pendências / próximos passos
- Trocar a `MidiaAusente` pela `MidiaWebRtc` no `main.rs` (com o `seguir_a_qualidade`) quando o `+crt-static` for decidido.
- 👤 Ouvir a diferença de 32 para 128 kbps numa chamada real (com o web do outro lado) fica com o responsável.

# 2026-11-24 · 89 · Etapas 8.22 e 9.12: os temas prontos, as cores dos balões e as cores da pessoa

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8); a 9.12 é da etapa 9
- **Tipo:** código
- **Itens:** `TODO.md` 8.22 (FC-821, CFG-10) e 9.12 (FC-904, CFG-05); IR-122 (nova)
- **Branch:** `rajada/2026-11-24-1-w19` (da `rajada/2026-11-24-base`, `3235f83`; rajada 1, agente w19)
- **Commits:** 8.22: `ac86343` (o código, os testes, a IR-122 e este registro) e `8fc20e8` (as marcas do `TODO.md` e este campo); 9.12: `4bee606` (o código, os testes e este registro) e o seguinte (as marcas do `TODO.md` e este campo)

## Contexto
A aba Aparência › Tema das Configurações já tinha o seletor "Claro / Escuro / Seguir o Windows" (8.13, registro `2026-11-22-65`): o escuro é o claro do projeto com as cores escuras da paleta, trocado pelo `Ui::set_shared_theme` em todas as janelas.

- **O web** tem, na mesma tela (`ConfiguracaoCores.vue`), os temas prontos "Padrão", "Teams", "WhatsApp" e "Messenger" (`utils/temasPredefinidos.ts`: a escala da cor principal, os fundos e os balões de cada um, no claro e no escuro) e, embaixo, as cores editadas à mão por grupo (`composables/useCoresPersonalizadas.ts`), por cima do tema pronto; escolher um tema apaga as editadas.
- **O Kotlin** não tem temas prontos nem cores editadas.
- **O Aylis** troca a paleta do projeto em execução (`Ui::set_palette`): a paleta entra no tema em uso e nos que forem postos depois, e as cores escritas com nome nos componentes são recalculadas.

## O que foi feito

### 8.22 · Os temas prontos e as cores dos balões
- **O modelo** (`crates/conversa-modelo/src/temas_prontos.rs`, novo; ≈ W `temasPredefinidos.ts`): os quatro temas com os valores do web (a escala 50…900 da cor principal, os fundos `base` e 50…400, e os balões `--bolha-enviada`, `--bolha-enviada-texto` e `--bolha-recebida`), a chave guardada (a do web; a desconhecida é o "Padrão") e o `cores_do_tema(tema, escuro)`, que diz em qual token do `docs/design/cores.md` (§7.8) cada cor entra:
  - o tom 500 (o `#007FFF` do web, que é a `primaria` daqui) na `primaria`, no `badge_nao_lidas` e no `icone_acao`; o `item_selecionado` no tom 50 (claro) ou 900 (escuro);
  - o balão enviado (`bolha_propria`): o do tema; sem ele, o tom 100 no claro (o balão daqui é claro com o texto escuro, como o do WhatsApp) e o 600 no escuro (o do web); o texto dele só quando o tema tem um;
  - os fundos, quando o tema os tem: o `base` na `superficie` e no `topo`, o 100 no `fundo` (a área das mensagens), o 200 no `menu_lateral`, o 300 no `divisor`;
  - o balão recebido (`bolha_outro`): o do tema; sem ele, com os fundos, o 300 no claro e o 200 no escuro (o `--bolha-recebida` do web).
  O "Padrão" não põe nada (a paleta do `cores.md`). Os textos ficam os do Conversa, como no web. O degradê do Messenger (`--gradiente-enviada`) não entra.
- **As preferências** (`crates/conversa-sessao/src/preferencias.rs`): o campo `tema_pronto` (com o `serde(default)`; sem migração de banco).
- **Os dados** (`crates/conversa-dados/src/aparencia.rs`): o `AparenciaRepositorio` lê o `tema_pronto` guardado e grava a escolha fora da thread da tela, com o valor de quando grava (como o tema da 8.13).
- **As janelas** (`app/rust/src/telas/configuracoes/tema/`):
  - `mod.rs`: o `paleta_com_as_cores` (a paleta do projeto com os valores claro e escuro trocados nos tokens dados; um token que a paleta não tem fica de fora, nenhuma cor nova) e o `na_ordem_de_aplicar` (o contorno da **IR-122**: quem cita outro nome da paleta vem depois dele);
  - `ligacao.rs`: a paleta do projeto guardada no `preparar` (antes de qualquer cor por cima); o `aplicar_as_cores` põe a paleta com o tema pronto pelo `Ui::set_palette`, de uma vez em todas as janelas (o `Ui` é um só: a principal, o chat, as Configurações, os visualizadores, a chamada recebida); o outro modo (claro ou escuro) recebe a paleta quando entrar (`set_shared_theme`); o tema pronto guardado vale antes de a primeira janela aparecer;
  - o `escolher_o_tema_pronto` guarda e aplica; o `tema_pronto_escolhido` (sem o núcleo, o "Padrão").
- **O quadro das cores** (`app/forms/configuracoes/cores.json`, o frame novo `frmCores`, declarado no `.aylisproj` logo depois do `frmPerfil`): embutido no `pnlCoresEmbutido` (novo, no `lytAbaTema` do `configuracoes.json`, logo depois do quadro "Tema"), com o quadro "Temas prontos" (o texto do web, o seletor `segTemaPronto` "Padrão;Teams;WhatsApp;Messenger" e a amostra dos balões, `pnlAmostraTemaPronto`, com um balão recebido e um enviado nas cores de agora, escritas com nome). Os handlers em `app/rust/src/forms/configuracoes/cores.rs` (o `segTemaPronto_change` ignora o valor que a tela pôs, como o `segTema_change`); a ligação em `app/rust/src/telas/configuracoes/cores/` (embute na primeira vez que a aba aparece e pinta a cada vez, e de novo quando o tema ou as cores mudam).
- **`app/locales/pt-BR.json`:** "Temas prontos", "Padrão", "Mensagem enviada", "Mensagem recebida" e o texto do quadro (o do web).
- **`docs/design/cores.md` §7.8:** a nota dos temas prontos (cores de dados, sem token novo).
- **IR-122** no doc 09 (com o contorno).

### 9.12 · As cores editadas pela pessoa
- **O modelo** (`crates/conversa-modelo/src/cores_personalizadas.rs`, novo; ≈ W `useCoresPersonalizadas.ts`): os quatro grupos editáveis (`GRUPOS_DE_CORES`: "Cor principal", "Superfícies e textos", "Balões das mensagens", "Avisos"), cada um com os tokens do `cores.md` e o uso de cada um; o `cor_valida` (só `#rrggbb`, guardada em minúsculas); o `CoresPersonalizadas` (as editadas por modo, `claro` e `escuro`, com o `definir`, o `restaurar` de um grupo ou de todas, o `editada` e o `grupo_editado`). Um token fora dos grupos ou uma cor inválida não entra (nem a guardada à mão no arquivo).
- **As preferências:** o campo `cores_personalizadas` (`{"claro": {token: cor}, "escuro": {...}}`, com o `serde(default)`; sem migração de banco).
- **Os dados** (`aparencia.rs`): o `AparenciaRepositorio` lê as editadas, o `definir_cor` e o `restaurar_cores` valem na hora e gravam fora da thread da tela; o `definir_tema_pronto` apaga as editadas (como o web).
- **As janelas** (`tema/ligacao.rs`): o `aplicar_as_cores` põe as editadas do modo por cima das do tema pronto, na mesma `set_palette` (todas as janelas); o `definir_cor` e o `restaurar_cores` são no modo de agora (`modo_de_agora`: o escuro do tema em uso); trocar entre claro e escuro mostra as do outro modo.
- **O quadro das cores** (`cores.json`): o quadro "Cores" embaixo dos temas prontos, com o texto do modo que se edita e o "Restaurar todas" (só ativo com alguma editada), e os quatro grupos (`pnlGrupoPrincipal`, `pnlGrupoSuperficies`, `pnlGrupoBaloes`, `pnlGrupoAvisos`), cada um com o título, a descrição, o "Restaurar grupo" (só à mostra com uma cor do grupo editada) e uma linha por token: um `ColorEdit` (`cor<Token>`, 17 no todo, com a cor escrita pelo nome do token, que o `Ui` recalcula quando a paleta muda) e o uso. Os handlers (`cores.rs`): o `corPersonalizada_change` (os 17; a cor igual à de agora, que volta da tela, não vale), o `btnRestaurarGrupo_click` (os quatro) e o `btnRestaurarCores_click`; a ligação (`cores/ligacao.rs`) liga cada campo e botão ao token e ao grupo e pinta o texto, os botões e os campos.
- **`app/locales/pt-BR.json`:** 30 textos (os títulos, as descrições e os usos dos grupos, os dois textos do modo, "Cores", "Restaurar grupo", "Restaurar todas").

## Como foi verificado
**Rajada sem build:** nada foi compilado nem rodado nesta branch (regra da rajada 1); só o `rustfmt` nos arquivos escritos. Os testes abaixo foram escritos para o agente do build rodar.

- **`conversa-modelo` (`temas_prontos.rs`, 5 de unidade):** o "Padrão" não põe nada; a chave desconhecida é o "Padrão" e a ordem do seletor é a do web; os balões do WhatsApp claro são os do web (e no escuro, os da escala e dos fundos, sem o texto próprio); sem os fundos, o tema só troca a cor principal e o balão enviado (o Teams claro), e os recebidos próprios do Teams e do Messenger escuros; toda cor é um hex de seis dígitos.
- **`conversa-dados/tests/aparencia.rs` (1 novo):** o tema pronto vale na hora, vai ao arquivo com a chave do web e volta na próxima abertura; a chave desconhecida é o "Padrão".
- **`app/rust/src/telas/configuracoes/tema/mod.rs` (2 novos):** as cores por cima trocam só o modo delas e não criam token; quem cita outro nome vem depois dele, e a paleta nova aplicada sobre um tema que já tem a de antes leva o `primary` e o `danger_soft` junto (a IR-122).
- **`app/rust/tests/temas_prontos.rs` (novo, 2 sem janela e as fotos):** com o banco em memória, o socket e o servidor falsos:
  - `o_tema_pronto_troca_as_cores_de_todas_as_janelas_e_o_padrao_volta`: o quadro entra na aba Tema no "Padrão"; o "WhatsApp" (as setas no seletor) troca a `primaria` e o papel `primary`, os balões e o fundo, e toda cor com nome da principal, do chat, das Configurações, do quadro e da chamada recebida fica com o valor de agora (e muda); a amostra do balão enviado; a escolha vai às preferências; a chamada que abre depois nasce com as cores; o escuro leva as cores escuras do mesmo tema; o "Padrão" volta tudo ao de antes;
  - `o_tema_pronto_guardado_vale_ao_abrir_e_sem_o_nucleo_e_o_padrao`: o Teams escuro guardado vale antes de a janela aparecer, e a aba abre no Teams;
  - `fotos_dos_temas_prontos` (ignorado): o chat e a aba no WhatsApp claro e no Messenger escuro.
- **9.12, `conversa-modelo` (`cores_personalizadas.rs`, 4 de unidade):** só os tokens dos grupos são editáveis e a cor válida é só `#rrggbb`; definir, restaurar por modo e por grupo, e a mesma cor não muda nada; a guardada com token ou cor inválida fica de fora e o resto volta igual; todo token aparece uma vez só (que cada um exista na paleta, o teste do app confere pelo campo no quadro).
- **9.12, `conversa-dados/tests/aparencia.rs` (1 novo):** `as_cores_editadas_valem_por_tema_e_o_tema_pronto_as_apaga`: a editada vale no modo dela, vai ao arquivo e volta na próxima abertura; restaurar o grupo e todas; o tema pronto apaga.
- **9.12, `app/rust/tests/temas_prontos.rs` (1 novo):** `uma_cor_editada_vale_em_todas_as_janelas_e_restaurar_volta`: todo token do modelo tem o campo no quadro; o balão enviado rosa no claro vale na hora em todas as janelas (a principal, o chat, as Configurações e a chamada recebida), mostra o "Restaurar grupo" dos balões e vai ao arquivo; a cor de agora de novo não grava; no escuro ela não vale e volta com o claro; o "Restaurar grupo" volta à paleta; o tema pronto apaga as editadas; o "Restaurar todas" volta ao fundo do WhatsApp.
- **Provocações:** não feitas (rajada sem build).

## Decisões
- **As cores dos temas prontos são dados do web**, como as cores das pastas (3.21), escolhidas pela pessoa: elas entram por cima dos tokens que já existem, sem token novo nem mudança na paleta do app (a regra 2 do `cores.md` vale para a paleta). O "Padrão" é a paleta como está.
- **O balão enviado no claro é o tom 100** (claro, com o texto escuro), e não o 600 do web (escuro, com o texto branco): o balão daqui é o do FMX e do Kotlin, e a hora (`hora_bolha`, preto a 50%) é a mesma nos dois balões. O WhatsApp já é assim no web (`#d9fdd3` com o texto escuro). No escuro, o 600, como no web.
- **O seletor** é um `SegmentedControl` (o mesmo do "Tema"), com a amostra dos balões embaixo, no lugar dos cinco cartões com as amostras do web.
- **Um frame próprio** para o quadro das cores: o `configuracoes.json` ganha só o painel onde ele entra.
- **9.12: as editadas são por modo** (claro e escuro), no modo de agora, como no web (que guarda as do tema em uso); o quadro diz qual modo edita. Os grupos são os tokens do `cores.md` que a pessoa vê (17), e não as variáveis CSS do web; os papéis do Aylis (`primary` e os outros) seguem sozinhos, porque citam os tokens.
- **9.12: o campo é o `ColorEdit` do Aylis** (com o seletor de cor dele), um por token, em vez dos `<input type="color">` do web; a cor dele é escrita pelo nome do token, sem cor solta no form.

## Pendências / próximos passos
- **Para o agente do build:**
  - o gerador cria o `FrmCores` (o frame `forms/configuracoes/cores.json`) e o componente `pnlCoresEmbutido` no `FrmConfiguracoesComponents`;
  - 9.12: o gerador cria no `FrmCoresComponents` os 17 `ColorEdit` (`corPrimaria`…`corOnline`), os botões `btnRestaurarCores`, `btnRestaurarPrincipal`, `btnRestaurarSuperficies`, `btnRestaurarBaloes` e `btnRestaurarAvisos` e o `lblEditandoCores`; conferir o wrapper gerado do `ColorEdit` (`set_color`, `Copy`), o `on_change` dele com `EventArgs::Value(PropValue::String)` (e se ele avisa também a cor posta pelo código, como o teste supõe), e o `Button` gerado no `use crate::generated::Button` da ligação;
  - APIs usadas sem compilar: `aylis::core::palette::{Palette, PaletteColor}`, `Ui::palette`, `Ui::set_palette`, `Theme::apply_palette`, `Color::from_hex`, `Color::with_opacity`; o `SegmentedControl` com as setas (como no teste da 8.13);
  - rodar: `cargo test -p conversa-modelo -- temas_prontos cores_personalizadas`, `cargo test -p conversa-dados --test aparencia`, `cargo test -p conversa --lib tema`, `cargo test -p conversa --test temas_prontos` e `--test tema` e `--test configuracoes` (a aba Tema ganhou o frame);
  - fotos: `cargo test -p conversa --test temas_prontos fotos -- --ignored` (`tema-pronto-whatsapp-claro-chat.png`, `-aba.png`, `tema-pronto-messenger-escuro-chat.png`, `-aba.png`): conferir a amostra dos balões e o seletor.
- **👤 (fica para o responsável):** "trocar o tema pronto muda todas as janelas abertas" e "uma cor mudada vale em todas as janelas" estão nos testes sem janela; olhar nas janelas de verdade (e o seletor de cor do `ColorEdit`).

## App legado (remendos opcionais)
_(nada)_

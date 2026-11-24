# 2026-11-24 · 86 · Etapas 8.10 e 8.21: os atalhos de teclado e o zoom da interface

- **Fluxo:** Configurações e extras (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.10 e 8.21; FC-819, FC-820; DSK-12, DSK-27, DSK-33; IR-116 e IR-117 (novas)
- **Branch:** `rajada/2026-11-24-1-w16` (rajada 1, agente w16)
- **Commits:** `059f827` (8.10); `1595383` (8.21); marcas: `7fd3a27` e o seguinte

## Contexto
O web não tem atalhos globais (doc 03 §7.1): os do DSK-12 são melhoria do desktop. A lista é a do `TODO.md`: Ctrl+F (na conversa), Ctrl+Shift+F (em todos), Ctrl+K/Ctrl+N (nova conversa), Ctrl+Shift+N (novo grupo), Alt+↑/↓ ou Ctrl+Tab (trocar de conversa), Ctrl+, (configurações, já da 8.2), Esc (fechar) e Ctrl+Shift+M (mudo na chamada), com a tabela no "Sobre". A referência do Kotlin no `TODO.md` (`core/model` `Atalhos.kt`) é dos atalhos de **emoji** (7.11): não serve aqui.

O zoom (DSK-27) já existe no Aylis desde o 0.2.0-beta.5: `Ui::set_zoom` (o app inteiro, de 25% a 500%) e `Ui::set_zoom_keys` (o Ctrl+`+`/`=`/`-`/`0` e o Ctrl+roda na plataforma, de 10 em 10%). A plataforma refaz o tamanho lógico dos forms com o zoom novo e deixa a janela do mesmo tamanho (`sync_form_size`). Falta só guardar o valor.

Os formatos de data (DSK-33) já são fixos desde a 3.8 (`formatar_dia`, `hora_no_fuso` e os outros do `conversa-modelo`).

**Rajada sem build:** nada foi compilado nem rodado; só o `rustfmt` nos arquivos.

## O que foi feito
- **`crates/conversa-modelo/src/atalhos.rs` (novo):** o `Atalho` (os oito da lista, sem o Esc e o zoom), a `Combinacao` (a `Tecla` e os `Modificadores`, sem o Aylis), o `Atalho::da_combinacao` (o Ctrl com o Alt é o AltGr e nunca é atalho; a tecla do Windows também não) e a `conversa_vizinha` (a de baixo ou a de cima na lista à mostra, dando a volta nas pontas; sem a aberta, a primeira ou a última). Com os testes.
- **`crates/conversa-modelo/src/zoom.rs` (novo):** os limites do app (50% a 300%; o padrão 100%), o `percentual_do_fator` (arredonda o erro dos passos de 0,1 em `f32`), o `fator_do_percentual`, o `zoom_guardado` e o `fora_dos_limites`. Com os testes.
- **`crates/conversa-sessao/src/preferencias.rs`:** o campo `zoom: Option<u16>` (`#[serde(default)]`; `None` = o normal), logo depois do `tema`. Sem migração do banco (não autorizada): o zoom fica nas preferências, como o tema.
- **`crates/conversa-dados/src/zoom.rs` (novo):** o `ZoomRepositorio` (como o `AparenciaRepositorio` da 8.13): lê o guardado, vale na hora, grava fora da thread de quem muda com o valor de quando grava, não grava o mesmo de novo, e o 100% vai ao arquivo como `null`. No `Nucleo` (`nucleo.zoom()`), logo depois do `aparencia`.
- **`app/rust/src/telas/principal/atalhos.rs` (novo):** a tecla do Aylis vira a `Combinacao`; o `tratar` diz se o atalho vale agora (a janela principal em foco, fora do login, e o que ele abre existe) e posta a ação; o `executar`:
  - Ctrl+K/Ctrl+N: a seção Chat e o foco no "Pesquisar..." da lista (a "Nova conversa" do web é a busca, CON-02);
  - Ctrl+Shift+N: o clique no "Novo grupo" da lista (some sem a permissão `grupo`);
  - Ctrl+Tab/Alt+↓ e Ctrl+Shift+Tab/Alt+↑: a conversa vizinha da aberta, lida do `Data` do `frmConversas` (as linhas à mostra, com a busca), aberta pelo `chat::ligacao::abrir`;
  - Ctrl+F: o clique na lupa do cabeçalho do chat (`btnPesquisar`), só com ela ligada: a pesquisa na conversa é a 8.6, que liga a lupa; o atalho já cai nela;
  - Ctrl+Shift+M: o `alternar_microfone` do gerenciador, só com chamada, de qualquer janela;
  - Ctrl+Shift+F: ⛔ a pesquisa em todos os chats é a 8.5 (a tecla segue, e não entra na tabela).
- **`app/forms/principal.json`:** o `appAtalhos` (`ApplicationEvents`, `on_key_down`), que recebe as teclas de todas as janelas **antes** do controle com foco (o `Memo` do campo usa o Alt+↑/↓), e o `tmrZoom` (`Timer`, 1 s, ligado), os dois depois do `tmrNaoPerturbe`.
- **`app/rust/src/forms/principal.rs`:** o `appAtalhos_key_down` (responde `handled` e deixa a ação no `poster`, o padrão do IR-46) e o `tmrZoom_timer`. O Ctrl+, continua no `form_key_down` (8.2); o Esc continua com cada menu, painel e janela (o `cancel_button` ou o `on_key_down` deles, das etapas de cada um).
- **`app/rust/src/telas/mod.rs`:** o `janela_ativa` (a leitura do que o `definir_janela_ativa` da 3.10 guarda).
- **`app/rust/src/telas/principal/zoom.rs` (novo):** o `preparar` (antes da primeira janela, no `montar` do `lib.rs`: liga o `set_zoom_keys` e põe o zoom guardado) e o `conferir` (o tique do `tmrZoom`: o zoom fora dos limites volta ao limite, e o de agora vai ao `ZoomRepositorio`).
- **`app/forms/configuracoes/configuracoes.json`:** o `lytAbaSobre` (depois do `lytAbaRegistro`), com o `scrAbaSobre` e o quadro `pnlAtalhos` ("Atalhos de teclado", o texto e uma linha por atalho: a tecla em negrito, `lblTecla*`, e a ação, `lblAcao*`); na `ligacao` das Configurações, o `lytAbaSobre` à mostra na aba Sobre, e o `Aba::Sobre` com tela (sem o "Em desenvolvimento"). A versão do app, a outra metade do Sobre, fica para a etapa dela.
- **`app/locales/pt-BR.json`:** os textos novos da tabela.
- **`docs/auditoria-2026-11/09-pendencias-iron.md`:** IR-116 e IR-117.

## Como foi verificado
**Nada rodou (rajada sem build).** Os testes escritos:
- `conversa-modelo`: `atalhos` (4: cada combinação da lista, as que seguem para o campo, o mudo de qualquer janela, a vizinha com a volta nas pontas) e `zoom` (2: o arredondamento e os limites);
- `crates/conversa-dados/tests/zoom.rs` (3): vale na hora e volta na próxima abertura; a última mudança ganha e o normal sai do arquivo; o fora dos limites volta ao limite sem mexer nas outras chaves; sem as preferências;
- `app/rust/tests/atalhos.rs` (5 sem janela + as fotos, ignorado): Ctrl+K/N e Ctrl+Shift+N; Ctrl+Tab, Ctrl+Shift+Tab e Alt+↑/↓ com a volta nas pontas, também com o foco no campo de mensagem; Ctrl+F só com a lupa ligada; sem o foco na janela, nada vale, e o mudo pede chamada; a tabela do Sobre;
- `app/rust/tests/zoom.rs` (4): o 150% sobrevive a reabrir e a janela não muda de tamanho; os limites; sem o núcleo; nenhum fonte lê a localidade do sistema e os formatos são os do pt-BR;
- `app/rust/tests/configuracoes.rs`: o Sobre agora mostra a tabela (era o "Em desenvolvimento").

Provocações: não feitas (rajada sem build).

## Decisões
- **Atalhos no `ApplicationEvents`.** O `form_key_down` da janela só recebe a tecla que ninguém usou; o `Memo` do campo usa as setas mesmo com o Alt, e a lista também. O `ApplicationEvents` recebe antes, e o app só engole o que é atalho e vale agora. O Ctrl+, ficou onde estava (os testes da 8.2 passam por ele).
- **De que janela** (IR-117): só com a principal em foco, pelo que o app já guarda. O mudo vale de qualquer janela (a da chamada também).
- **Trocar de conversa dá a volta** nas pontas (como o Ctrl+Tab dos navegadores), nas duas teclas, na ordem da lista à mostra (com a busca, só as achadas). Segurar a tecla segue trocando; as outras ações valem uma vez por toque.
- **A "Nova conversa"** é o "Pesquisar..." da lista, como no web.
- **Os limites do zoom do app** (50% a 300%) são mais estreitos que os do Aylis (25% a 500%): abaixo, o texto do chat some; acima, a janela mínima não cabe nada. O que passa volta ao limite no tique.
- **Sem aba de zoom nas Configurações:** o `TODO.md` não pede, e as teclas e a tabela do Sobre bastam.

## Para o agente do build
- **Componentes novos que o gerador cria:**
  - `frmPrincipal`: `tmrZoom` (`Timer`) e `appAtalhos` (`ApplicationEvents`; a classe ainda não aparece no `generated/components/classes/`: o gerador deve criar o `ApplicationEvents.rs`); handlers `tmrZoom_timer` e `appAtalhos_key_down`;
  - `frmConfiguracoes`: `lytAbaSobre`, `scrAbaSobre`, `pnlAtalhos`, `lblTituloAtalhos`, `lblTextoAtalhos` e, para Pesquisar, NovaConversa, NovoGrupo, Proxima, Anterior, Configuracoes, Fechar, Mudo, MaisZoom, MenosZoom e ZoomNormal: `lytAtalho*`, `lblTecla*`, `lblAcao*`.
- **APIs de que não tenho certeza:**
  - o handler do `on_key_down` do `ApplicationEvents` como método do form (`appAtalhos_key_down(&mut self, ui, sender, args)`), como na documentação do Aylis (`ApplicationEvents.md`);
  - `Ui::zoom`, `Ui::set_zoom`, `Ui::set_zoom_keys`, `Ui::zoom_keys` (lidos no `aylis-core` `ui.rs` da `aylis-conversa`);
  - `Ui::focused(janela)`, `Ui::click`, `Ui::set_focus`, `Ui::is_open` nos testes;
  - `percentual as u16` no `conversa-modelo::zoom` (dentro dos limites; o clippy padrão não reclama do `as`);
  - o `time::macros::date!` no `tests/zoom.rs` (o `datetime!` já é usado em outros testes);
  - se o `ui.key_down` dos testes passa pelo `ApplicationEvents` (o `Stage::App` do `key_down_from` diz que sim) e se a lupa ligada pelo teste (`btnPesquisar.set_enabled`) não é desligada de novo pelo chat.
- **Testes a rodar:** `cargo test -p conversa-modelo atalhos zoom`; `cargo test -p conversa-dados --test zoom`; `cargo test -p conversa --test atalhos --test zoom --test configuracoes`; a suíte inteira (o `appAtalhos` recebe as teclas de todos os testes de tela: conferir que nenhum teste que aperta Ctrl+K/N/F/Tab ou Alt+setas mudou).
- **Fotos a tirar:** `cargo test -p conversa --test atalhos fotos -- --ignored` (`target/fotos/atalhos-chat-100.png`, `atalhos-chat-150.png`, `atalhos-sobre.png`) e o `fotos_das_configuracoes` (a `configuracoes-sobre.png` agora com a tabela). Conferir se a coluna das teclas (240) cabe o "Ctrl+− ou Ctrl+roda para baixo" em negrito.
- **Choques prováveis:** o `principal.json` (depois do `tmrNaoPerturbe`), o `principal.rs` (depois do `form_key_down` e do `tmrNaoPerturbe_timer`), o `configuracoes.json` (depois do `lytAbaRegistro`), o `telas/configuracoes/mod.rs` (`tem_tela`), a `ligacao.rs` das Configurações, o array `layouts` do `tests/configuracoes.rs`, o `pt-BR.json`, o `nucleo.rs` (depois do `aparencia`), as `Preferencias` (depois do `tema`) e o doc 09.

## Pendências / próximos passos
- Ctrl+Shift+F: ⛔ espera a 8.5 (a pesquisa em todos os chats). Quando ela existir: trocar o `Atalho::PesquisarEmTodos => false` do `vale_agora` e o braço vazio do `executar` pela abertura dela, e pôr a linha na tabela do Sobre.
- Ctrl+F: funciona assim que a 8.6 ligar a lupa do chat (`btnPesquisar`).
- O teste do mudo com uma chamada de verdade (o `MidiaAusente` dos testes não tem microfone: o `alternar_microfone` não muda nada sem a mídia); fica para quando houver uma mídia falsa com microfone (6.4).
- IR-116 e IR-117 no Aylis.
